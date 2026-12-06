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
