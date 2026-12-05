# Session 2: structs, serde and strings (2026-12-04)

Stage 2 of the roadmap: return JSON from `GET /api/sensors/latest`.

The questions I asked, and the answers.

---

## 1. What does `#[derive(Serialize)]` do?

Start with **traits**. A trait is roughly a C#/TS **interface**: a named set of methods a type can
implement. `Serialize` is a trait from serde that means "this type can turn itself into JSON (or YAML, ...)".

You could implement it by hand:

```rust
impl Serialize for Reading {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // write each field out, one by one...
    }
}
```

`#[derive(Serialize)]` asks the compiler to **generate that `impl` block for you**, based on the fields.
The generated code is ordinary Rust, compiled along with yours.

| | TS decorator | Rust `derive` |
|---|---|---|
| When it runs | at runtime, when the class is defined | at compile time |
| What it does | wraps or changes the class, or adds metadata | **generates new code** (an `impl` block) |
| Cost | some runtime overhead | none: the result is the same as hand-written code |
| If something's wrong | runtime error | compile error |

The closest C# comparison is a **source generator**, not an attribute.

Common derives:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
```

- `Debug`: lets you print with `println!("{:?}", x)` (or `{:#?}` for pretty output)
- `Clone`: adds `.clone()` for an explicit deep copy
- `Serialize` / `Deserialize`: to and from JSON (via serde)

A derive only works if **every field** also implements that trait.

---

## 2. How do I put a struct in a variable instead of returning it directly?

The type name goes **before the braces**. Rust has no anonymous object literals, so a bare `{ ... }` is a
block of code, not an object.

```rust
let result = Reading { sensor: "abc".to_string(), value: 1.23 };
println!("{:?}", result);   // needs #[derive(Debug)] on Reading
Json(result)                // last line, no semicolon = return value
```

- The `: Reading` annotation is optional; the compiler infers it from the literal.
- `println!` only **borrows** `result`, so you can still use it after.
- `Json(result)` **moves** `result`, so you can't use `result` after that line.
  Same ownership rule as `Router::route(self)` in stage 1.

---

## 3. How do I declare an int? `let x = int 2`?

No `int` type, and the type never goes in front of the value:

```rust
let x = 2;          // inferred; defaults to i32
let x: i32 = 2;     // annotation after the name, like TS (most common)
let x = 2i32;       // suffix on the literal (also 2_i32, 2u8, 1.5f32)
```

| Signed | Unsigned | Notes |
|---|---|---|
| `i8` `i16` `i32` `i64` `i128` | `u8` `u16` `u32` `u64` `u128` | number = bit width |
| `isize` | `usize` | pointer-sized (64-bit on a Mac) |

- **`i32`**: the general default
- **`usize`**: lengths and indexes (`vec.len()` returns `usize`)
- floats: **`f64`** (default) and `f32`

Inference uses **later usage** too (`let x = 2; let y: u8 = x;` makes `x` a `u8`).
Rust **never converts between number types silently**. Use `x as i64` or `i64::from(x)`.

---

## 4. So `let x: i32 = 2` works, but `let x: Reading = {}` doesn't?

The **annotation** works the same for both. The **value** after the `=` differs:

```rust
let x: i32     = 2;
let r: Reading = Reading { sensor: "abc".to_string(), value: 1.23 };
//     ^^^^^^^   ^^^^^^^ the struct name must be here
```

TS lets the annotation shape an object literal; Rust doesn't. Number literals are built into the language,
so `2` needs no type name.

Naming: types are `PascalCase` (`Reading`), variables and functions are `snake_case`.

---

## 5. Is `Reading { ... }` the same as `new Reading({})`?

Close. It's like setting all the fields directly **with no constructor running**:

- **No constructor.** It just fills in the fields.
- **Every field is required.** No defaults, no `undefined`/`null`. A missing field is error E0063.
- **The convention for a "constructor"** is an ordinary function called `new`:

```rust
impl Reading {
    fn new(sensor: &str, value: f64) -> Self {
        Self { sensor: sensor.to_string(), value }
    }
}

let r = Reading::new("kitchen", 21.5);
```

`new` isn't a keyword, just a convention (`String::new()`, `Vec::new()`). `Reading::new` is like a static method.

---

## 6. Error: `mismatched types: expected String, found &str`

```
Error: mismatched types
expected `String`, found `&str`
main.rs(37, 22): try using a conversion method: `.to_string()`
```

How to read it:

- **expected `String`**: what the struct field is declared as
- **found `&str`**: what I gave it (`"abc"` is a string literal, always `&'static str`)
- **try `.to_string()`**: the compiler's suggested fix. Read the error to the end; Rust often includes the fix.

Why Rust won't convert it for you: turning a `&str` into a `String` means **allocating heap memory and
copying the bytes**. Rust never allocates silently. TS/C# do the same copy behind your back.

Fixes (all equivalent): `"abc".to_string()`, `String::from("abc")`, `"abc".into()`.

---

## 7. Where does the text actually live? (`&str` vs `String`)

```
program binary (read-only)         heap
┌──────────────┐                   ┌──────────────┐
│ ... "abc" ...│  ← &str points    │ "abc"        │ ← String owns this
└──────────────┘    here           └──────────────┘
```

- `"abc"` in source code is baked into the compiled program as read-only bytes. The literal gives you
  a **reference** to those bytes: a `&str`. "The text is over there, I'm only looking at it."
- A `String` is **its own heap buffer**, owned by whoever holds it, freed when the owner goes away,
  and able to grow.

Why `Reading` uses `String`: each reading owns its own copy of the name. In stage 3 readings arrive
as JSON in a request buffer that is thrown away after the request. A `&str` pointing into it would be left
dangling.

C# analogy: `ReadOnlySpan<char>` (a view into memory) vs `string` (an owned object). TS has nothing
like it; the runtime hides it.

**Rule of thumb: text that a struct stores is a `String`. A literal needs `.to_string()` to become one.**

---

## 8. So `"abc"` is a pointer to a constant char array?

Yes, with two refinements:

1. **It's a pointer plus a length** (a "fat pointer"). Rust strings aren't null-terminated like in C.
   That's also why a `&str` can point at *part* of a string with no copy:
   ```rust
   let s = "kitchen";
   let part = &s[0..3];   // "kit": same bytes, new pointer + length 3
   ```
2. **`&` is a reference, not a raw pointer.** The compiler guarantees it is never null and never points
   at freed memory. `'static` in `&'static str` means "valid for the whole program", which is true
   because the bytes live in the binary.

The bytes are always **valid UTF-8**, so `str` is "a UTF-8 byte array", not a char array.

---

## 9. So `.to_string()` returns a new copy of the bytes?

Yes: it allocates heap memory, copies `a b c` into it, and returns a `String` that owns them.

A `String` itself is small, just three numbers:

```
Reading
┌──────────────────────────────┐
│ sensor: String               │
│   ptr ───────────────────────┼──► heap: [a, b, c]
│   len = 3                    │
│   capacity = 3               │
│ value: 1.23                  │
└──────────────────────────────┘
```

| | Fields | Meaning |
|---|---|---|
| `&str` | ptr + len | "I'm looking at bytes someone else owns" |
| `String` | ptr + len + capacity | "I own these heap bytes and free them when I'm dropped" |

When the `Reading` is dropped, its `String` is dropped, and the heap buffer is freed automatically.
No garbage collector, no manual `free`. This is the core of Rust's memory model.

---

## Where the code ended

`src/main.rs` compiles: `Reading` with `#[derive(Serialize)]`, `sensor_routes()` with `GET /latest`
returning `Json(result)`, nested under `/api/sensor`.

Left over for next time: see "Next step" in `PLAN.md`.
