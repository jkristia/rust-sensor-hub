# Traits: defining, implementing, `dyn`

A topic note, added to as more questions come up. First written in session 4 (2026-12-06), when the
`ReadingStore` trait was added. (`derive` and "traits ≈ interfaces" first came up in session 2.)

---

## 1. Defining and implementing a trait

```rust
// storage/storage_trait.rs
pub trait ReadingStore: Send + Sync {
    fn count(&self) -> i64;
}

// storage/memory.rs
impl ReadingStore for MemoryStore {
    fn count(&self) -> i64 { … }     // no `pub`: trait methods are as visible as the trait
}
```

- Unlike C#, the `impl` is **separate from the struct**. A type can implement any number of traits, each
  in its own `impl … for …` block.
- No `pub` on trait methods: anyone who can see the trait can call them.
- Usually, to **call** a trait method, the trait must be in scope (`use crate::storage::ReadingStore;`).
  Exception: on a trait object (`dyn ReadingStore`) the methods work without the import.

---

## 2. `Default`

```rust
trait Default {
    fn default() -> Self;
}
```

"This type has a sensible starting value." Rust never zero-initializes anything implicitly. `Default` is
the opt-in, explicit way to say "here's the empty/zero version". ≈ a parameterless constructor, but named
and never called behind your back.

`#[derive(Default)]` generates roughly:

```rust
impl Default for MemoryStore {
    fn default() -> Self {
        MemoryStore { readings: Default::default() }   // default() on each field
    }
}
```

It works its way down: `Arc::default()` → `Arc::new(T::default())`, `Mutex::default()` →
`Mutex::new(T::default())`, `HashMap::default()` → empty. So `MemoryStore::default()` gives an empty map
in a `Mutex` with zero code. The derive only compiles if **every field** implements `Default`.

- Built-in defaults: `0`, `false`, `""`, `None`, empty `Vec`/`HashMap`.
- `unwrap_or_default()` on `Option`/`Result`.
- Struct update syntax: `Config { port: 8080, ..Default::default() }`.
- Convention: a `new()` with no arguments should come with `Default` (clippy: `new_without_default`).

`AppState` can't derive `Default`: its field is `Arc<dyn ReadingStore>`, and `default()` would have to
pick a concrete store. So it has `AppState::new(store)` instead.

---

## 3. `dyn Trait`: trait objects

`Arc<dyn ReadingStore>` = "some type that implements `ReadingStore`, decided at runtime".

- Its size isn't known at compile time, so it's always behind a pointer (`Arc`, `Box`, `&`).
- Method calls go through a vtable, like calls through a C# interface reference.
- `Arc<MemoryStore>` converts to `Arc<dyn ReadingStore>` **automatically** when the target type asks for
  it ("forget the concrete type, keep only the trait"), like assigning an object to an interface-typed
  variable in C#.

### The composition root

`app()` picks the implementation:

```rust
let store = Arc::new(MemoryStore::default());
let state = AppState::new(store);
```

≈ `providers: [{ provide: ReadingStore, useClass: MemoryStore }]` in Angular, but just a line of code.
Swapping in a SQLite store later changes only this line.

### `dyn` vs generics

The alternative is generics: `AppState<S: ReadingStore>`. That's resolved at compile time (no vtable),
but the type parameter spreads into every handler signature
(`State<AppState<S>>` + bounds). For "pick one implementation at startup", `dyn` is simpler.

---

## 4. Supertraits: requiring other traits

```rust
trait Printable: Debug { … }               // "to implement Printable, you must also implement Debug"
pub trait ReadingStore: Send + Sync { … }  // every store must be thread-safe
```

≈ `interface IFoo : IDisposable` in C#. Combine several with `+`.

For `ReadingStore` this was required so that `Arc<dyn ReadingStore>` can live in axum state. The full
story is in [shared-state.md](shared-state.md), section 6.

---

## 5. Later: async methods (stage 7)

sqlx is async, so the SQLite store's methods will be `async fn`. Rust supports `async fn` in traits, but
a trait with async methods **can't be used as `dyn Trait`**. The usual fix is the `async-trait` crate
(one attribute: `#[async_trait]`).

Decision in session 4: keep the trait **sync** for now, make it async when SQLite arrives. The change is
mechanical: `#[async_trait]`, `async` on the signatures, `.await` at the call sites.

---

## 6. `Display`, not a method called `to_string` (session 6)

Clippy (`inherent_to_string`):

> implementation of inherent method `to_string(&self) -> String` for type `SensorId`.
> implement trait `Display` for type `SensorId` instead

Not an error, and not an "invalid override": Rust has no overriding. Methods in `impl SensorId { … }`
are **inherent** methods. They compile, and they even win over trait methods with the same name.

- C# overrides `ToString()`, TS defines `toString()`. Rust's version is **implementing `Display`**: it's
  what `{}` uses in `format!` / `println!` (as `Debug` is what `{:?}` uses).
- The standard library has a **blanket impl**: every `T: Display` gets `ToString` for free. That's where
  `"abc".to_string()` and `42.to_string()` come from.
- A hand-written `to_string` gives neither `println!("{id}")` nor the standard meaning readers expect.

```rust
use std::fmt;

impl fmt::Display for SensorId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)   // like format!, but writes into f
    }
}
```

Added in session 8, when `ApiError`'s message needed the id (`format!("Sensor '{id}' not found")`).
Before that, using `{}` on a `SensorId` was **E0277**, "`SensorId` doesn't implement
`std::fmt::Display`": the `--` marks the `{}` that needs the trait, the `^^` the value that lacks it.
`Debug` can be derived (developer output, obvious shape); `Display` can't, because only you know how
the type should look to a user.

---

## 7. `PartialEq`, `Eq` and `Hash`: what a `HashMap` key needs (session 6)

Changing the map to `HashMap<SensorId, Reading>`:

```
error[E0599]: the method `insert` exists for struct `MutexGuard<'_, HashMap<SensorId, Reading>>`,
              but its trait bounds were not satisfied
 4 | pub struct SensorId {
   | ------------------- doesn't satisfy `SensorId: Eq` or `SensorId: Hash`
```

"The method exists, but its trait bounds weren't met" = a **conditional impl**, as with
`Cloned<…>` in session 5 ([iterators.md](iterators.md), section 2). `HashMap`'s methods live in:

```rust
impl<K: Eq + Hash, V> HashMap<K, V> { pub fn insert(…) … pub fn get(…) … }
```

Declaring the type is fine. Its methods only exist for keys that are `Eq + Hash`.

- **`Hash`** turns the key into a number, which picks the bucket.
- **`Eq`** confirms the key in that bucket is really yours (different keys can share a hash).
- ≈ C#'s `GetHashCode()` + `Equals()`. TS `Map` compares object keys by **reference** (which is why TS
  code uses string keys). Rust compares by **value**, as these traits define.

Fix: `#[derive(PartialEq, Eq, Hash)]` on `SensorId`.

- `PartialEq` supplies `==`. `Eq` is a marker on top: "`a == a` is always true". `f64` can't promise
  that (`NaN != NaN`), so it's only `PartialEq`, and so is `Reading` (it has an `f64` field).
- Derive, don't hand-write: the derived versions compare and hash field by field, so they agree. A
  hash map relies on "if `a == b`, then `hash(a) == hash(b)`".

---

## 8. One `impl` block per trait, and blocks aren't scopes (session 8)

`sensor_id.rs` now has three blocks for one type:

```rust
impl SensorId { pub const MAX_LEN … pub fn new(…) … }   // inherent: your own methods
impl TryFrom<String> for SensorId { fn try_from(…) … }  // only TryFrom's items
impl fmt::Display for SensorId { fn fmt(…) … }          // only Display's items
```

- A trait's methods go in **that trait's** `impl` block. Inherent methods go in `impl SensorId`, and
  you may have several of those.
- The blocks are **not scopes**. Every method belongs to the type, so any block can call any other
  (`try_from` calls `SensorId::new`). Order in the file doesn't matter. ≈ a C# `partial class` split
  by interface.
- What limits access from **other modules** is visibility: inherent methods need `pub`; trait methods
  need the trait **in scope** (`use std::io::Write` for `flush()`; prelude traits like `Display`,
  `Clone`, `TryFrom` are always in scope).
- An `impl` block can live in any module of the crate, but keeping it next to the type is the norm.

## 9. Implementing a library's trait: `IntoResponse` for `ApiError` (session 8)

The first time implementing a trait someone else **calls**. axum only knows `ApiError: IntoResponse`,
so it can call `.into_response()`; what's inside is yours. → [axum-handlers.md](axum-handlers.md),
section 11.

---

## 10. `From`: conversions between types (session 9)

`impl From<A> for B` = "I know how to build a `B` from an `A`":

```rust
impl From<PathRejection> for ApiError {
    fn from(value: PathRejection) -> Self {
        Self::PathRejected(value)       // a variant name works like a function
    }
}
```

≈ a typed conversion operator in C#, but it **never runs silently**. It only runs where you call it:

- `ApiError::from(rejection)`
- `rejection.into()`: you get `Into` for free from `From` (blanket impl), with the target type
  inferred. Implement `From`, call either.
- `?` on a `Result<_, A>` in a function returning `Result<_, B>` calls `B::from` on the error
  (step 4 of stage 6).
- A library that requires `From`, such as axum's `#[from_request(rejection(ApiError))]`, which
  converts the extractor's rejection ([axum-handlers.md](axum-handlers.md), section 12).

`From` can't fail. A conversion that can fail is `TryFrom` (with `type Error`), as on `SensorId`
([newtypes.md](newtypes.md)).
