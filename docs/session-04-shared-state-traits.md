# Session 4: shared state, the store trait and `Router<S>` (2026-12-06)

Stage 3b: an in-memory store shared by all requests. Along the way: `Arc`/`Mutex`, lock guards, a
`ReadingStore` trait (so SQLite can replace the memory store later), `AppState`, and the two compiler
errors that explain axum state (`Router<S>` and `Send`/`Sync`). The session ended with a working
`GET /api/sensors` that returns the store's count.

Most explanations live in topic notes, which grow across sessions:
[shared-state.md](shared-state.md) (new), [traits.md](traits.md) (new),
[axum-handlers.md](axum-handlers.md) (sections 5–8 added) and [modules.md](modules.md) (storage vs state,
siblings, file names).

The questions I asked, and the answers.

---

## 1. Custom error responses instead of axum's defaults?

After the "break it" tests from 3a: will we replace axum's plain-text 400/415/422 responses?

Yes, in **stage 6**. Two ways: wrap the extractor in `Result<Json<Reading>, JsonRejection>` and `match`
(small), or an `ApiError` enum with `impl IntoResponse` and a custom extractor (proper).
→ [axum-handlers.md](axum-handlers.md), section 5.

**Decision:** do the proper version right after 3c. Then there's a second error case (404 for an unknown
sensor id) and the enum has a reason to exist.

---

## 2. Is `AppState` the app config? Will it become the SQLite query? Where does it go?

Two different things, and only one of them becomes SQLite:

- **Storage** (`src/storage/`) owns the data and the access to it. Memory now, SQLite later.
- **`AppState`** (`src/state.rs`) only carries the store (and later other shared things) to the
  handlers.

I wanted a folder like `access/` with a DB connection to go through. Agreed, named `storage/` to match the
planned crate. → [modules.md](modules.md), section 1.

---

## 3. How do I mark a field private?

You don't: no `private` keyword, fields without `pub` are private. Private means **"only inside this
module (and its children)"**, not "only inside this type". Here the module happens to be the file
`memory.rs`. → [visibility.md](visibility.md).

---

## 4. Is `count()` safe? Is `x` the lock?

```rust
let x = self.readings.lock();
x.unwrap().len()
```

Safe, yes. But `x` is the `LockResult`. `unwrap()` gives the **`MutexGuard`**, and the guard is the lock.
`.len()` works on the guard through `Deref`. `unwrap()` only panics if the mutex is poisoned.
→ [shared-state.md](shared-state.md), section 2.

Naming: variables are `snake_case` (`lock_guard`, not `lockGuard`), and name the guard, not the
`Result`, so a breakpoint shows the right thing.

---

## 5. The guard is held until the end of the scope: deadlocks? `with lock do:`?

- Yes, deadlocks are as possible as anywhere. Rust prevents data races, not deadlocks. And
  `std::sync::Mutex` is **not reentrant** (unlike C# `lock`): locking twice on the same thread deadlocks.
- `with lock do:` in Rust is a **block**: the guard is dropped at `}`. Or `drop(guard)`.
- "For a longer process, add a `lockedXyz` function?" Yes, the standard pattern with a type-safe twist:
  public methods lock, private helpers take `&mut HashMap<…>` (the locked data), so they *can't* lock
  again.

→ [shared-state.md](shared-state.md), sections 3 and 4.

---

## 6. Review of the scoped `count()`

Correct: the lock is held only for `guard.len()`, and only a `usize` leaves the block. Comment fixes:
"Arc: thread-safe pointer" → what's thread-safe is the **reference count**, not access to the data.

---

## 7. What does `Default` do?

A trait with `fn default() -> Self`: "this type has a sensible starting value". `#[derive(Default)]` calls
`default()` on every field, so `MemoryStore::default()` = empty map, in a `Mutex`, with no code.
→ [traits.md](traits.md), section 2.

---

## 8. Add a trait now, so we can switch to a DB store later

Done: `pub trait ReadingStore`, implemented by `MemoryStore`, held in `AppState` as
`Arc<dyn ReadingStore>`.

- **Sync now, async in stage 7.** sqlx is async, and async trait methods can't be used with `dyn`
  without the `async-trait` crate. One concept at a time.
- **`dyn` instead of generics**, so `AppState<S>` doesn't spread through every handler.
- `app()` is where the implementation is chosen (≈ Angular `providers`).

→ [traits.md](traits.md), sections 1, 3 and 5.

---

## 9. The trait in `storage/storage-trait.rs`? (I keep `.interface.ts` files)

Fine to put it in its own file, but: no hyphens in module names (`storage_trait.rs`), and Rust names files
after their content, not their kind. Avoid `storage/storage.rs` (clippy `module_inception`).
→ [modules.md](modules.md), section 5b.

---

## 10. Why doesn't VS Code see the new file for the import?

`storage.rs` had no `mod storage_trait;`: the compiler never read the file. And `memory.rs` needs a `use`
for the trait. "So even files in the same folder must be declared at the root?" Not the root: the
**parent** (`storage.rs`). Siblings reach each other through the parent (`super::…`).
→ [modules.md](modules.md), section 3.

---

## 11. Why remove the inner `Arc` and `Clone` from `MemoryStore`?

Because `AppState` now holds `Arc<dyn ReadingStore>`, and **that** `Arc` does the sharing. An inner `Arc`
would mean two reference counts and two allocations for nothing, and `Clone` would be a misleading
promise. → [shared-state.md](shared-state.md), section 7.

(Still to do in the code: the inner `Arc` and `Clone` are still there.)

---

## 12. What goes into `state.rs`?

One small struct, `AppState { pub store: Arc<dyn ReadingStore> }`, deriving `Clone`. No logic. axum has
one state slot, so everything shared goes in it. → [axum-handlers.md](axum-handlers.md), section 6, with
the flow diagram.

I added `AppState::new(store)` as a "constructor", which reads better, and the call site doesn't change
when fields are added.

---

## 13. "I need `Arc::new`, but the field already has type `Arc`?"

A type on a field only **describes the slot**, it doesn't fill it, same as `store: Map<…>` in a TS
interface doesn't create a `Map`. So there are two values, nested:

```rust
let store = Arc::new(MemoryStore::default());   // the Arc, with the store inside
let state = AppState::new(store);               // the AppState, holding the Arc
```

`Arc<MemoryStore>` turns into `Arc<dyn ReadingStore>` automatically, because `MemoryStore` implements the
trait. → [traits.md](traits.md), section 3.

The `_` in `_state` silences the "unused variable" warning, handy while building step by step.

---

## 14. Error: `expected (), found AppState` on `.with_state(state)`

`Router<S>` means "router whose handlers still need state `S`". Plain `Router` = `Router<()>`. The
sub-routers returned `Router`, so `with_state` expected `()`. Fix: sub-routers return
`Router<AppState>` (including `health_routes`), `app()` keeps returning `Router`.
→ [axum-handlers.md](axum-handlers.md), section 6.

---

## 15. Error: `dyn ReadingStore cannot be sent between threads safely`

`Send`/`Sync` are auto traits. `dyn` hides the concrete type, so the compiler can't know the store is
thread-safe. The trait has to promise it: `pub trait ReadingStore: Send + Sync`.
→ [shared-state.md](shared-state.md), section 6, and [traits.md](traits.md), section 4.

---

## 16. `GET /` returning the count: "why is `State` unknown?"

- `State` needs an import: `use axum::extract::State;`. Nothing is global.
- `get(get_readings).post(create_readings)` chains two methods on one path. `.post` here is a method
  on `MethodRouter`, so the `routing::post` import became unused.
- `state.lock()` → no: `state` is the `AppState`. Call `state.store.count()`. The locking is hidden in
  the store.

→ [axum-handlers.md](axum-handlers.md), section 7.

---

## 17. Why `usize` and not `i32`? Then `i64`?

`usize` is what every collection length and index is in Rust: unsigned and pointer-sized (64 bits on a
Mac, 32 bits on a 32-bit Pi OS). Right for sizes **in memory**.

For the trait, a fixed-width type is better: the value leaves memory (JSON, database), and SQLite's
`COUNT(*)` comes back as an `i64` (SQLite has no unsigned integers). So the trait returns `i64`.

Converting: `len as i64` (fine when overflow can't happen; `as` silently truncates) or
`i64::try_from(len).unwrap()` (checked). I used `try_from`.

---

## 18. `"xyz {len}"` instead of `"xyz {:?}", len`?

Yes, **inline format args**: `println!("len {len}")`, `{len:?}` for Debug, `{value:.2}` for 2 decimals.
Works in `println!`, `format!`, `eprintln!`, `panic!`, `write!`. Only plain variable names, not
expressions (`{reading.value}` and `{state.store.count()}` don't work). Clippy suggests it
(`uninlined_format_args`).

---

## 19. "I can't return `i64`, so it must be a `String`?"

A bare number doesn't implement `IntoResponse` (text or JSON?). `String` works (`text/plain`), but
`Json(len)` with return type `Json<i64>` is just as short and gives the Angular UI a real JSON number.
→ [axum-handlers.md](axum-handlers.md), section 8.

**Review note on the final code:** `get_readings` returns `Json(len).to_string()` with return type
`String`. That compiles because `Json<T>` derefs to `T`, so `.to_string()` is the `i64`'s. The response
is **text**, and the `Json` wrapper does nothing. For JSON, make the return type `Json<i64>` and return
`Json(len)`.
