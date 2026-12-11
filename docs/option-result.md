# `Option` and `Result`: getting the value out

A topic note, added to as more questions come up. First written in session 6 (2026-12-10), for
`GET /api/sensors/{id}/latest` and the fallible `SensorId::new`. More in stage 6 (`?` and a custom
error type).

---

## 1. Two enums instead of `null` and exceptions

```rust
enum Option<T>    { Some(T), None }      // "maybe a value"       ≈ T | undefined
enum Result<T, E> { Ok(T),   Err(E) }    // "a value or an error" ≈ a discriminated union
```

- No `null`: a value that might be missing is an `Option`. The compiler won't let you use the `T`
  without handling `None`.
- No exceptions: a function that can fail returns a `Result`. The caller can't get the `T` without
  handling `Err`. In C#, a caller can forget a `catch`. Here, forgetting is a compile error.

In this project: `store.get(&id)` returns `Option<Reading>` (the sensor might not exist).
`SensorId::new(s)` returns `Result<SensorId, String>` (the string might not be a valid id).

---

## 2. Checking is not unpacking

```rust
if opt.is_none() {
    return Err(StatusCode::NOT_FOUND);
}
let value = opt.unwrap();   // works, but...
```

TypeScript narrows the type after `if (!x) return`. **Rust doesn't.** After the `if`, `opt` is still an
`Option`, and the compiler doesn't connect the check to the `unwrap()`. If someone later moves the `if`,
the `unwrap()` can panic. Same for `result.is_err()`: you're left with a `Result` you still can't use
as a `SensorId` (E0308: expected `&SensorId`, found `&Result<SensorId, String>`).

To get the value out, use a **pattern** (sections 3–5) or a method (section 7).

---

## 3. `match`

```rust
match reading {
    Some(r) => Ok(Json(r)),
    None    => Err(StatusCode::NOT_FOUND),
}
```

- Each arm is a pattern. `Some(r)` binds the value to `r`. `Some(_)` matches but throws the value away.
- Must be **exhaustive**: leave out `None` and it doesn't compile.

### `match` is an expression

"How does it know it's the return value without `return`?" Two rules together:

1. `match` **produces a value**, like a C# 8 switch expression (`x switch { … }`) or a ternary. A TS
   `switch` is a statement. So all arms must have the **same type**.
2. A block's value is its **last expression without `;`** (the implicit return from session 1). A
   function body is a block, so a `match` at the end, without `;`, is the return value.

```rust
match opt { ... }    // last expression → the return value
match opt { ... };   // statement → value thrown away → E0308: expected `Result<…>`, found `()`
```

`()` ("unit") is Rust's "no value", ≈ `void`. `if`/`else` is an expression too, which is why Rust has no
ternary: `let x = if a { 1 } else { 2 };`.

### Guard style with the error: `match` + `return`

```rust
let sensor_id = match SensorId::new(&id) {
    Ok(valid) => valid,                        // the match evaluates to the SensorId
    Err(e) => {
        println!("invalid sensor id: {e}");    // e: String, the error message
        return Err(StatusCode::BAD_REQUEST);   // leaves the function
    }
};
// sensor_id: SensorId from here on
```

How does an arm that only returns fit "all arms have the same type"? `return` has the type `!`
("never"): it never produces a value, so it fits anywhere.

---

## 4. `if let`

```rust
if let Some(value) = opt {
    // value: T, only exists in this block
} else {
    // no value
}
```

A `match` with one interesting arm. Narrowing, but scoped to the block.

---

## 5. `let … else`: guard clauses

```rust
let Ok(sensor_id) = SensorId::new(&id) else {
    return Err(StatusCode::BAD_REQUEST);
};
// sensor_id: SensorId from here to the end of the function
```

≈ Swift's `guard let … else { return }` (it was modeled on it, Rust 1.65, 2022).

- Read `let Ok(x) = v` as "**try to match** this shape". If `v` is `Ok`, the inner value is bound to
  `x`. If not, the `else` runs.
- A plain `let x = v;` always matches. A pattern like `Ok(x)` might not, so the `else` is required.
- The `else` **must diverge** (`return`, `panic!`, `break`, `continue`). Otherwise `x` wouldn't exist
  afterwards. Forgetting `return`:
  ```
  error[E0308]: `else` clause of `let...else` does not diverge
     expected `!`, found `Result<_, StatusCode>`
  ```
  `Err(...)` alone is just the block's value. Add `return`.
- The `else` block **can't see the error**. When you need it, use `match` (section 3).

| Syntax | If the pattern doesn't match |
|---|---|
| `let Ok(x) = v else { return … };` | the `else` runs, and must leave |
| `if let Ok(x) = v { … } else { … }` | the `else` branch runs, then the code continues |
| `match v { Ok(x) => …, Err(e) => … }` | another arm runs |

---

## 6. Which one is "the Rust way"?

All idiomatic, picked by the shape of the code:

| Situation | Typical choice |
|---|---|
| Short conversion (`Option` → `Result`), nothing else | a method chain (section 7) |
| Bail out early, then more work with the value | `let … else` |
| Need the error value | `match` |
| Both branches do real work, or many variants | `match` (or `if let … else`) |

---

## 7. Methods: converting without a pattern

```rust
opt.ok_or(StatusCode::NOT_FOUND)   // Option<T> → Result<T, StatusCode>: Some(x) → Ok(x), None → Err(..)
   .map(Json)                       // Result<T, E> → Result<Json<T>, E>: wraps only the Ok value
```

- `.map(f)` runs `f` only on the value (`Some`/`Ok`), ≈ `x?.foo()` in TS. `Json` works as `f` because a
  tuple struct's name is also a function ([newtypes.md](newtypes.md), section 2).
- `.map_err(f)` is the same for the error side.
- `.is_some_and(|c| …)`: "there is a value, and it passes this test".

### `clone()` vs `cloned()`

On an `Option<&Reading>` (what `HashMap::get` returns):

| Call | Clones | Result |
|---|---|---|
| `.clone()` | the `Option` itself, i.e. the **pointer** | `Option<&Reading>` (still a borrow) |
| `.cloned()` | what the pointer **points to** | `Option<Reading>` (a new owned value) |

`-ed` names mean "do it to the contents": `Option::cloned()` / `Iterator::cloned()` (`&T` → `T` via
`clone`), `copied()` (same, for `Copy` types like `f64`). `None.cloned()` is `None`: nothing cloned,
nothing allocated. It's shorthand for `opt.map(|r| r.clone())`, and clippy suggests `cloned()` if you
write that.

### Preview: `?` (stage 6)

```rust
let sensor_id = SensorId::new(&id).map_err(|_| StatusCode::BAD_REQUEST)?;
```

`?` = "if `Err`, return it from this function now; if `Ok`, give me the value". It needs the function
to return a `Result` with a compatible error type. With an `ApiError` type and `From` conversions, the
`map_err` goes away: `SensorId::new(&id)?`.

---

## 8. `unwrap` / `expect`: when panicking is right

`expect("msg")` panics on `None`/`Err`. Fine when a failure would be **a bug in your code**, not bad
input:

```rust
let id = SensorId::new("health").expect("literal id is valid");   // a hard-coded literal
self.readings.lock().expect("readings lock poisoned");           // a poisoned lock
```

Never on data from a request: return an error status instead.
