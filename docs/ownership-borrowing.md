# Ownership and borrowing: moves, borrows and clones

A topic note, added to as more questions come up. First written in session 5 (2026-12-09), when the
store got `insert` and `all`. The first ownership error (E0382, `Router::route` consuming `self`) is in
[session 3](session-03-ownership-debugging-modules.md). `String` vs `&str` is in
[session 2](session-02-structs-serde-strings.md).

---

## 1. What a borrow is: a checked pointer

```rust
pub fn sensor_id(&self) -> &str {
    &self.sensor_id
}
```

This returns a **pointer into the `Reading`**, not a copy. Compared with a plain C pointer, Rust adds:

- **Pointer + length.** `&str` is a "fat pointer" (ptr + len), so it knows where the text ends. No null
  terminator.
- **Read-only.** `&` is a shared borrow. Changing the data needs `&mut`.
- **Checked lifetime.** The compiler proves the pointer can't outlive what it points to, so it can never
  dangle.

At runtime it's just a pointer and a length, the same cost as in C.

### "Only valid while the owner is alive"

The `&str` points at the heap buffer of the `Reading`'s `String`. When the `Reading` is dropped, that
buffer is freed. TypeScript avoids the problem with a GC (anything referenced stays alive). C/C++ lets it
happen (use-after-free). Rust refuses to compile it:

```rust
let id: &str;
{
    let r = Reading::new("kitchen", 1.0);
    id = r.sensor_id();     // id points into r
}                           // r is dropped here, its String buffer is freed
println!("{id}");           // error E0597: `r` does not live long enough
```

"Alive" also means **not moved**. After `r` is moved somewhere (into a map, into a function), borrows
taken from `r` are no longer valid either.

### Hidden in the signature: lifetime elision and deref coercion

- **Lifetime elision.** `fn sensor_id(&self) -> &str` is really
  `fn sensor_id<'a>(&'a self) -> &'a str`: "the returned borrow lives no longer than `self`". For a method
  that takes `&self` and returns a reference, Rust fills in that link, so you don't write `'a`.
- **Deref coercion.** `&self.sensor_id` is a `&String`, but the function returns `&str`. Rust converts
  automatically, because `String` derefs to `str`. Returning `&str` is the convention: more general, and it
  doesn't expose that the field is stored as a `String`.

### Doc comments

`///` is a doc comment (≈ JSDoc `/** */`, C# `///`). rust-analyzer shows it on hover, `cargo doc` turns it
into documentation. Plain `//` is for comments that only matter inside the code.

---

## 2. Why a getter returns `&str`, not `String`

"I always need to clone it anyway, so why not return a `String`?"

Because most callers only **look** at the value:

```rust
println!("{}", r.sensor_id());              // print it
if r.sensor_id() == "kitchen" { ... }       // compare it
map.get(r.sensor_id())                      // look it up (HashMap<String, _> accepts &str for get)
```

None of these need their own `String`. A getter returning `String` would allocate for every one of them,
with no way out. With `&str`, borrowing is free, and the one caller that needs ownership adds
`.to_string()`. The cost is also visible at the call site: when you see `.to_string()` or `.clone()`, you
know an allocation happens there.

### Naming tells you the cost

| Prefix | Meaning | Example |
|---|---|---|
| (field name) / `as_` | cheap borrow | `sensor_id() -> &str`, `String::as_str()` |
| `to_` | makes a copy (allocates) | `to_string()`, `to_vec()` |
| `into_` | consumes `self`, moves it out with no copy | `into_bytes()`, `into_inner()` |

---

## 3. When you need a clone: storing, not reading

"Is it only because I assign it to a local that I need to clone?" No. A local borrow is fine:

```rust
let id = sensor.sensor_id();   // id: &str, points into `sensor`
println!("{id}");              // fine, no clone
```

The clone is needed because of where the value **goes**. A `HashMap<String, Reading>` **owns** its keys,
so `insert` wants a `String`. Passing the borrow gives two errors:

```rust
let id = sensor.sensor_id();
map.insert(id, sensor);
```

1. **E0308, mismatched types**: expected `String`, found `&str`.
2. **E0505**, "cannot move out of `sensor` because it is borrowed": `id` points *into* `sensor`, and
   `sensor` is moved into the map in the same call.

With a `pub` field it's E0382 instead: `let id = sensor.sensor_id;` **moves** the `String` out, `sensor`
is "partially moved", and can't be inserted afterwards.

**The rule:**

- **Reading** a value (print, compare, look up) → a borrow is enough.
- **Storing** it somewhere that lives on its own (map, struct field, `Vec`, return value) → that place
  must own it: move it there, or make a copy.

The reading itself owns its `sensor_id`, and it goes into the map too. Two owners → two strings → copy
the key **first**, then move the reading:

```rust
let id = sensor.sensor_id().to_string();   // owned copy for the key
map.insert(id, sensor);                    // reading moved into the map
```

---

## 4. Moves are cheap, and deep copies are always visible

"Am I cloning all readings twice: once out of the store and again for the JSON?"

```rust
Json(state.store.all())
```

No, once:

- `all()` returns a `Vec<Reading>`: that's the one clone (`.cloned()` inside the store).
- `Json(...)` **moves** the `Vec`. A `Vec` is three words (ptr, len, capacity), like `String`. Moving it
  copies those 24 bytes and invalidates the old variable. The readings on the heap don't move.
- axum then **serializes**: serde borrows the readings and writes JSON bytes. That's a conversion, not a
  clone.

**Rule of thumb:** deep copies happen only where you write them: `.clone()`, `.cloned()`,
`.to_string()`, `.to_vec()`. Everything else is a move or a borrow. No hidden copy constructors like C++.

If cloning ever got expensive (thousands of readings, large structs), the map could hold `Arc<Reading>`:
cloning an `Arc` only bumps a counter. Not worth it for the memory store.

### Moved values can't be used again

```rust
state.store.insert(reading);
(StatusCode::CREATED, Json(reading))   // E0382: use of moved value
```

`insert(reading)` moved the reading into the store. To return it as well, clone it before the insert
(needs `#[derive(Clone)]`).

---

## 5. Returning a reference from behind a lock (session 6)

"In `get`, do I have to return a clone, or can I return the pointer from `map.get(id)`?" A clone.

```
self.readings : Mutex<HashMap<SensorId, Reading>>   ← lives as long as the store
map           : MutexGuard<…>                       ← local variable, holds the lock
reading       : Option<&Reading>                    ← pointer into the map, borrowed THROUGH map
```

The `Reading` lives in the store and outlives the function. But the **permission** to look at it comes
from the guard, a local. When `get` returns, the guard drops and the lock is released. Another request
can then `insert` and replace (free) that reading, or make the map grow and move every entry. The
returned `&Reading` would dangle.

Rust rejects it: **E0515**, "cannot return value referencing local variable `map`". In C#/TS this would
be a race you'd find in production.

**The rule:** a reference can't outlive what it borrows from, and here that's the guard, not the data.

Fix: `map.get(id).cloned()` turns `Option<&Reading>` into `Option<Reading>`
([option-result.md](option-result.md), section 7). Returning `map.get(id)` as it is, with an
`Option<Reading>` return type, is E0308 (expected `Option<Reading>`, found `Option<&Reading>`).

---

## 6. Parameters: `&T`, `&mut T` or `T`? (session 8)

The signature is a contract the compiler checks:

| Signature | Meaning | After the call, the caller… |
| --- | --- | --- |
| `fn f(x: &T)` | "I'll look at it" | still has it |
| `fn f(x: &mut T)` | "I'll change it, then give it back" | still has it (changed) |
| `fn f(x: T)` | "It's mine now" | **no longer has it** (moved; using it is E0382) |

By value means **taking ownership**: the function may store it (`Reading::new`), turn it into
something else (`into_…` methods), or just drop it. The caller can't tell which, only that it's gone.
In TS, `(id: SensorId)` says nothing about whether the function keeps the object.

- Only reads it → `&T`.
- Stores or consumes it → `T`. The caller writes `.clone()` only if it still needs its own copy, so
  the cost is visible where it happens. `&T` + `.clone()` inside would clone **every** time.
- Same as methods: `Router::route(self, …)` consumes the router; `.clone(&self)` only looks.
- **`Copy` types** (`f64`, `i32`, `bool`, `char`) are "by value" too, but passing them copies plain
  bits and the caller keeps its own. Moves matter only for types that own something (`String`, `Vec`,
  `SensorId`).

### What a move actually copies

A move is a **shallow copy of the value's own bytes** (a `memcpy`), after which the old variable is
dead. Not a deep copy, and not a reference.

```
before:  caller's id        [ptr | len | cap] ──► heap: "kitchen"
after:   reading.sensor_id  [ptr | len | cap] ──► same heap buffer
         caller's id        (unusable: the compiler won't let you touch it)
```

- `SensorId(String)`: 24 bytes copied; the heap text isn't touched. One owner, so one free.
- The cost is the size of the **struct itself**: `String`/`Vec`/`Box`/`HashMap` are a few words
  whatever they hold. A big **inline** array (`[u8; 100_000]`) really is copied; the optimizer usually
  removes that, but if it matters, `Box<T>` makes the move one pointer.
- vs a reference: a borrow ties the user to the owner's lifetime; a move transfers ownership with no
  lifetime attached. That's why storing needs ownership (section 3).
