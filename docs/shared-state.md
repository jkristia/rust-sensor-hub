# Shared state: `Arc`, `Mutex`, `Send` and `Sync`

A topic note, added to as more questions come up. First written in session 4 (2026-12-06), when the
in-memory store was added.

How the state gets into handlers (`AppState`, `.with_state`, `State<T>`) is in
[axum-handlers.md](axum-handlers.md), section 6. The `ReadingStore` trait is in [traits.md](traits.md).

---

## 1. Why `Arc<Mutex<HashMap<…>>>`?

In TS you'd write `const readings = new Map()` at module level and use it from every handler. That works
because the GC keeps the object alive, and Node runs one thread, so two handlers never touch it at the
same time.

Rust has neither, so it needs two things:

| Question | Answer | What it is |
|---|---|---|
| **Who owns it?** Every value has one owner, but many request tasks need the same map | **`Arc<T>`** | shared ownership. Cloning an `Arc` doesn't copy the data: it adds 1 to a counter and gives another pointer to the same value. Freed when the last `Arc` is dropped. ≈ C++ `shared_ptr` |
| **Who may change it?** tokio runs handlers on several threads at once | **`Mutex<T>`** | one at a time. `.lock()` returns a guard that acts as `&mut T`. Released when the guard is dropped |

- `Arc` = **A**tomically **R**eference **C**ounted. What's thread-safe is the **counter**, not access
  to the data. An `Arc` alone only gives shared *read* access.
- Use `std::sync::Mutex`, not `tokio::sync::Mutex`, as long as the lock is never held across an
  `.await`. (See section 6.)

---

## 2. `lock()`, `unwrap()` and the guard

```rust
self.readings                 // Mutex<HashMap<String, Reading>>
self.readings.lock()          // LockResult<MutexGuard<'_, HashMap<String, Reading>>>
                              //   = Result<MutexGuard<…>, PoisonError<…>>
....lock().unwrap()           // MutexGuard<'_, HashMap<String, Reading>>
....lock().unwrap().len()     // usize
```

- `lock()` returns a **`Result`**, not the lock. `unwrap()` gives the **`MutexGuard`**, and the guard
  *is* the lock: held while the guard exists, released when it's dropped. There's no `unlock()`.
- **Why `.len()` works on a guard:** `MutexGuard` implements `Deref`/`DerefMut`, so method calls go
  through to the `HashMap` inside. The same mechanism lets you call methods on an `Arc<T>` as if it
  were a `T` (that's how `.lock()` reaches the `Mutex` inside an `Arc`).
- **When can `unwrap()` panic?** Only if the mutex is **poisoned**: another thread panicked while
  holding the lock, so the data might be half-updated. That's rare and arguably a bug anyway, so
  `.unwrap()` here is normal, even in production code.
- `lock()` **blocks** the thread until the lock is free. Fine when locks are held for microseconds.

If you want a variable to put a breakpoint on, name the **guard**, not the `Result`:

```rust
let guard: MutexGuard<HashMap<String, Reading>> = self.readings.lock().unwrap();
guard.len()
```

---

## 3. How long is the lock held? Scoped locks

The guard is RAII: the lock is held **until the guard goes out of scope**.

- As a temporary (`self.readings.lock().unwrap().len()`): until the end of the statement.
- In a variable: until the end of the enclosing block.

Rust's version of Python's `with lock:` or C#'s `lock (obj) { }` is just a **block**:

```rust
let count = {
    let guard = self.readings.lock().unwrap();
    guard.len()
};  // guard dropped here → lock released
// slow work here runs without the lock
```

Or release it early with `drop(guard);`.

---

## 4. Deadlocks, and longer operations under one lock

Rust prevents **data races** at compile time, **not deadlocks**.

`std::sync::Mutex` is **not reentrant**: if the same thread locks it twice, it deadlocks (the docs say
"might deadlock or panic"). So a method that holds the lock must not call another method that locks
again. (C#'s `lock` *is* reentrant, so this is different.)

**Pattern for a longer operation:** public methods lock, private helpers take the already-locked data as
a parameter:

```rust
pub fn some_operation(&self) {
    let mut guard = self.readings.lock().unwrap();
    helper_a(&mut guard);   // &mut MutexGuard → &mut HashMap via Deref
    helper_b(&mut guard);
}   // released once

fn helper_a(readings: &mut HashMap<String, Reading>) { … }   // never sees the Mutex, so it can't lock it
```

The helper's signature says "the lock must already be held". No naming convention needed.

**Pattern for slow work:** lock, copy out what you need, unlock, do the slow work, lock again to write
the result. Keeps the lock short. With SQLite later, transactions take over this job.

A third option, once closures come up: a private `with_readings(|map| …)` helper that locks, runs the
closure, unlocks. Literally "with lock do:".

Keeping the locking inside `MemoryStore` means no handler can hold a lock too long or forget about it.

---

## 5. Interior mutability: changing data through `&self`

The store's methods take `&self`, not `&mut self`, even the ones that write:

```rust
fn insert(&self, reading: Reading)   // &self!
```

Every request has its own clone of the `Arc`, all pointing at the same store, so nobody has exclusive
(`&mut`) access. The `Mutex` makes it OK to change data through a shared `&self`: it checks exclusive
access at **runtime** (by locking) instead of at compile time. Rust calls this **interior
mutability**. It's why handlers never need `mut` on the state.

(The single-threaded versions are `Cell`/`RefCell`. They're not thread-safe, so they're not `Sync`.)

---

## 6. `Send` and `Sync`: thread safety in the type system

Two traits nobody implements by hand. The compiler implements them **automatically** ("auto traits"):

- **`Send`**: safe to **move** to another thread.
- **`Sync`**: safe to **share** (`&T`) between threads.

A struct gets them if all its fields have them. Most types do. Exceptions: `Rc` (non-atomic `Arc`),
`RefCell` (non-locking `Mutex`). `Mutex<T>` makes data `Sync`. `Arc<T>` is `Send + Sync` only if the
`T` inside is.

A `std::sync::MutexGuard` is **not `Send`**, so holding one across an `.await` in an axum handler is a
compile error. That's why the std `Mutex` is safe to use in async code as long as it compiles.

### The error we hit (session 4)

```
error[E0277]: `(dyn ReadingStore + 'static)` cannot be sent between threads safely
  --> src/routes/sensors.rs:6:5
   |
 6 |     Router::new()
   |     ^^^^^^^^^^^^^ `(dyn ReadingStore + 'static)` cannot be sent between threads safely
   = help: the trait `Send` is not implemented for `(dyn ReadingStore + 'static)`
   = note: required for `Arc<(dyn ReadingStore + 'static)>` to implement `Send`
note: required because it appears within the type `AppState`
```

Read the chain bottom-up:

1. `Router::new()` requires the state to be `Send + Sync` (every worker thread gets a clone).
2. `AppState` is `Send` only if its field is…
3. `Arc<dyn ReadingStore>` is `Send` only if the thing inside is `Send + Sync`…
4. `dyn ReadingStore`: **unknown**. `dyn` erases the concrete type, so the compiler only knows what the
   trait promises, and the trait promised nothing about threads. Someone could implement it for a type
   containing an `Rc`.

With `Arc<MemoryStore>` it would have compiled: the compiler can look inside `MemoryStore`.

**Fix:** make thread safety part of the trait's contract with a **supertrait**
([traits.md](traits.md), section 4):

```rust
pub trait ReadingStore: Send + Sync { … }
```

Now every `impl ReadingStore for X` is checked: a store that used `RefCell` would fail to compile at the
`impl`. "Fearless concurrency": a data race becomes a compile error.

(`+ 'static` in the message means "contains no borrowed references". A `dyn Trait` in a `Box` or
`Arc` defaults to it.)

---

## 7. Where the `Arc` lives: don't wrap twice

Before the trait, `AppState` held a `MemoryStore` directly, and `MemoryStore` had the `Arc` inside
(`Arc<Mutex<HashMap>>`) and derived `Clone`. Cloning the store = cloning the `Arc`. The store *was* the
shared handle.

With the trait, `AppState` holds `Arc<dyn ReadingStore>`. **That** `Arc` is the shared handle, so an
inner one is redundant:

```
AppState ──Arc──▶ MemoryStore ──Arc──▶ Mutex<HashMap>    (two ref counts, two allocations, two hops)
AppState ──Arc──▶ MemoryStore { Mutex<HashMap> }         (one of each)
```

- The **store** says "I'm safe to use from several threads" (the `Mutex`).
- The **owner** decides *how* to share it (the `Arc` in `AppState`).

`Clone` on the store then becomes a misleading promise and can go. `Default` stays, because that's how
`app()` builds it.

---

## 8. Writing through the guard, `unwrap` vs `expect`, and getting data out (session 5)

### "`unwrap` is discouraged"?

Hovering `unwrap()` shows: *"Because this function may panic, its use is generally discouraged…"*. That's
the **std documentation** of `Result::unwrap`, shown by rust-analyzer. It's not a warning about your code
(a warning would be a squiggle and appear in the Problems panel).

For a mutex lock, panicking is the right reaction: poisoning means another thread already crashed
mid-update, and there's no sensible recovery inside `insert`. The options:

| Option | Code | When |
|---|---|---|
| `unwrap()` | `self.readings.lock().unwrap()` | Fine for locks. Generic panic message. |
| `expect("…")` | `self.readings.lock().expect("readings lock poisoned")` | Same, but says *what* failed. The idiomatic choice. |
| Recover | `self.readings.lock().unwrap_or_else(\|e\| e.into_inner())` | Ignore the poisoning, use the data anyway. Rarely worth it. |

The advice *does* apply to recoverable errors (bad input, missing sensor, DB failure): those become
`Result` + `?` in stage 6.

### E0596: `let mut guard`

```
error[E0596]: cannot borrow `guard` as mutable, as it is not declared as mutable
28 |         guard.insert(id, sensor);
```

- `HashMap::insert` takes `&mut self`. Getting `&mut HashMap` through the guard needs `&mut guard`, and a
  variable can only be borrowed mutably if it's declared `let mut`.
- The guard implements **`Deref`** (→ `&HashMap`, enough for `len()`, `get()`, `values()`) and
  **`DerefMut`** (→ `&mut HashMap`, needs `&mut guard`). That's why `count()` worked without `mut`.
- The `mut` goes on the **local guard**, not on the store: `insert` still takes `&self`. The `Mutex` turns
  shared access into exclusive access (interior mutability, section 5).
- TS comparison: Rust's `let` ≈ TS `const`, and `let mut` ≈ TS `let`.
- The one-liner `self.readings.lock().unwrap().insert(id, sensor);` needs no `mut`: the guard is an
  unnamed temporary, and it's dropped at the `;`, so the lock is released there (a scoped lock without
  a block).

### Returning data from behind the lock

`all()` can't return references into the map: they'd outlive the guard (and the lock). It returns owned
copies instead: `map.values().cloned().collect()`, which needs `#[derive(Clone)]` on `Reading`.
→ [iterators.md](iterators.md).
