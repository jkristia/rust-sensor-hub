# Sensor Hub: Learning Plan

A Rust learning project. **The user writes the code; Claude guides.**
The user is new to Rust but an experienced developer (knows Angular, builder patterns, etc.).

## What we're building

A home sensor / metrics hub:

- A **Rust REST backend** (axum + tokio) that receives sensor readings and answers questions about them
- **Mock sensors** (several at once, as background tasks) that generate readings
- **SQLite** storage for historical data (sqlx)
- An **Angular UI** that shows current and historical readings, later with a live feed
- **Stretch goal:** a real sensor on a Raspberry Pi Pico W (embedded Rust with embassy, using the built-in
  temperature sensor) that posts readings to the server over HTTP. The server itself can also run on any
  Linux Pi (Zero 2 W / 3 / 4 / 5).

Approach: start in a single `main.rs` and split into modules, then crates, **only when it starts to hurt**,
so the reason for each layer is visible.

### Target end structure (Cargo workspace)

```
sensor-hub/
├── Cargo.toml          # workspace
├── crates/
│   ├── api/            # HTTP: routes, handlers, JSON, errors
│   ├── domain/         # pure types and logic (Reading, Sensor trait, aggregations)
│   ├── storage/        # sqlx / SQLite, migrations
│   ├── simulator/      # mock sensors
│   └── cli/            # optional client tool
├── migrations/
├── tests/
└── ui/                 # Angular app
```

## Roadmap

| # | Stage | Rust concepts | Status |
|---|-------|---------------|--------|
| 1 | Hello world: `GET /` and `GET /ping` return text | cargo, axum basics, async, `unwrap`, `&'static str` | ✅ done |
| 2 | JSON: `Reading` struct, `GET /api/sensors/latest`, route grouping with `nest` | structs, serde derive, `String` vs `&str`, `Json<T>`, `merge`/`nest` | ✅ done |
| 3 | Several sensors, in-memory state: `POST /api/readings`, `GET /api/sensors`, `GET /api/sensors/{id}/latest` | `Vec`, `HashMap`, shared state `Arc<Mutex<_>>`, axum `State` and `Path` extractors, `Deserialize`, traits + `dyn` | 🔶 3a, 3b done (store wired, count only) |
| 4 | Split into modules (`routes/`, `models.rs`) | `mod`, `pub`, file layout | ✅ done early (session 3) |
| 5 | Mock sensors as background tasks (kitchen, bedroom, outside, cpu…) | `tokio::spawn`, intervals, `trait Sensor`, generics, `rand` | |
| 6 | Error handling: replace `unwrap`, proper HTTP errors, custom JSON rejections | `Result`, `?`, custom error enum, `impl IntoResponse`, `thiserror`, `FromRequest` | do right after 3c (user wants it) |
| 7 | SQLite persistence for historical data | sqlx, migrations, async DB, timestamps (`chrono`/`time`) | |
| 8 | Queries: history, min/max/avg over a window (`?window=1h`) | `Query` extractor, iterators, `Option` | |
| 9 | Angular UI: list sensors, latest values, history chart | CORS (`tower-http`), API design | |
| 10 | Live feed over WebSocket/SSE, alert rules (thresholds) | channels (`mpsc`/`broadcast`), enums + `match` | |
| 11 | Split into a Cargo workspace (crates above) + tests | crates, visibility, unit/integration tests | |
| 12 | Logging/config | `tracing`, env config | |
| ⭐ | Pico W real sensor / deploy server to a Pi | embedded `no_std`, embassy, cross-compiling | stretch |

## Current state (end of session 4, 2026-12-06)

Stages 1, 2 and 4 are **done**. Stage 3: **3a and 3b done** (store exists and is wired in; only `count`
so far). Next is filling the store (see "Next step").

```
src/
├── main.rs            # mod models; mod routes; mod state; mod storage;  routes::app(), bind, serve
├── models.rs          # mod reading;  pub use reading::Reading;
├── models/reading.rs  # Reading: derive(Debug, Serialize, Deserialize), rename_all = "camelCase",
│                      #   private fields sensor_id: String, unit_location: Option<String>, value: f64
│                      #   pub fn new(sensor: &str, value: f64)
├── state.rs           # #[derive(Clone)] AppState { pub store: Arc<dyn ReadingStore> }, AppState::new(store)
├── storage.rs         # mod memory; mod storage_trait;  pub use MemoryStore, ReadingStore
├── storage/
│   ├── storage_trait.rs  # pub trait ReadingStore: Send + Sync { fn count(&self) -> i64; }
│   └── memory.rs         # MemoryStore { readings: Arc<Mutex<HashMap<String, Reading>>> }
│                         #   derive(Debug, Clone, Default); impl ReadingStore (scoped lock, try_from)
├── routes.rs          # app(): builds AppState(Arc::new(MemoryStore::default())), merge/nest, .with_state
└── routes/
    ├── health.rs      # -> Router<AppState>; GET /health (returns a Reading), GET /ping
    └── sensors.rs     # -> Router<AppState>; GET /latest (dummy), GET / (get_readings: count),
                       #   POST / (create_readings: prints, returns "alrity", doesn't store yet)
api.rest               # REST Client requests
```

Open points / clean-ups (mention at the start of next session):
- `MemoryStore` still has the inner `Arc` and derives `Clone`. Redundant now that `AppState` holds
  `Arc<dyn ReadingStore>` (explained, user hasn't changed it yet).
- `get_readings` returns `Json(len).to_string()` as `String` → sends text, not JSON (Deref gotcha).
  Should be `-> Json<…>`. Will change anyway when it returns the list.
- `health()` returns a `Reading`. The user plans a proper status struct for it later.
- The user did the "break it" tests from 3a. ✅
- Stage 6 (custom errors / JSON rejections) right after 3c: user asked for it.

Tooling: VS Code debugging with CodeLLDB, `.vscode/launch.json` with `preLaunchTask: "cargo build"`
(`.vscode/tasks.json`) so ⇧⌘F5 rebuilds. rust-analyzer runs clippy on save. REST Client with `api.rest`.

User style: named, type-annotated result variables (for breakpoints). Don't flag them. Likes explicit
"constructors" (`AppState::new`). Session 4 was frustrating at the wiring step (too many changes at once):
break multi-file changes into one-change-at-a-time steps with the expected result after each.

Session notes live in `docs/`: one file per session, plus topic notes that grow across sessions
(`visibility.md`, `modules.md`, `serde.md`, `axum-handlers.md`, `shared-state.md`, `traits.md`). Add to
the topic notes when new questions on those come up. The user treats `docs/` as running notes and doesn't
read them in between; a clean-up/restructure will be requested at some point.

### Concepts covered so far
- cargo basics (`cargo new`, `cargo add`, `cargo run`), `Cargo.toml` ≈ `package.json`
- `#[tokio::main]`, `async`/`.await`, `.unwrap()` (temporary)
- Implicit return (last expression without `;`)
- **Ownership / move** (error E0382): `Router::route(self, ...) -> Self` consumes the router.
  The fix is chaining or shadowing (`let app = app.route(...)`). `mut` doesn't help here.
  `self` vs `&self` vs `&mut self`.
- Route grouping with `.merge()` and `.nest()` (`nest` now used)
- **Traits** ≈ interfaces; **`derive`** = compile-time code generation of an `impl` (≈ C# source generator,
  not a TS decorator). `Debug`, `Clone`, `Serialize`, `Deserialize`
- **Struct literals**: `Reading { ... }`, type name required, all fields required, no constructor.
  `impl Reading { fn new(...) -> Self }` convention (explained, not written)
- **Integer types** (`i32`, `u8`, `usize`, `f64`...), type annotation vs literal suffix, inference from
  later usage, no implicit numeric conversion (`as`, `From`)
- **`String` vs `&str`** (error E0308): literal = `&'static str` = fat pointer (ptr + len) into the binary;
  `String` = owned heap buffer (ptr + len + capacity), freed on drop. `.to_string()` allocates + copies.
  The user understands this well now.
- Borrow vs move in practice: `println!` borrows, `Json(result)` moves
- `Debug` + `{:?}` / `{:#?}`, `dbg!`; E0277 (trait not implemented); derive goes on types, not functions
- `print!` vs `println!`: stdout is line-buffered; `flush` needs `use std::io::Write` (trait in scope);
  `eprintln!` → stderr
- **No classes**: `struct` = data, `impl` = functions; `x.method()` = `Type::method(x)`; `self` is
  shorthand for `self: Self`; associated functions (no `self`) ≈ C# static; `self` is a keyword
- **Visibility**: private by default, privacy is per module (not per type), `pub`, `pub(crate)`,
  private fields force a constructor (see `docs/visibility.md`)
- Implicit return vs `return` (early exits only), clippy (`needless_return`, `let_and_return`)
- **Modules** (see `docs/modules.md`): declared with `mod`, not discovered; `mod` once in the parent vs
  `use` anywhere; `mod x;` resolves to the folder named after the current module; `routes.rs` + `routes/`
  vs `mod.rs`; re-exports (`pub use`) ≈ barrel `index.ts`; E0432, E0583, E0252
- Combining route modules: one `pub fn app()` in `routes.rs`, `merge` (same level) vs `nest` (prefix)
- Private fields + `pub fn new`; `derive` works with private fields (generated in the same module)
- VS Code: CodeLLDB, `preLaunchTask` for rebuild on restart
- **Extractors**: handler parameters (`Json<T>` in), destructuring `Json(reading)`; pass the handler
  function, don't call it; calling an `async fn` returns a `Future`
- "not a `Handler`" (E0277) debugging, `#[axum::debug_handler]`, cargo features (`-F macros`)
- `Deserialize`, `for<'de> Deserialize<'de>` / `DeserializeOwned` → owned `String` fields
- `Option<T>` (`Some`/`None`, no null), serde: missing → `None`, `skip_serializing_if`; `match`,
  `if let`, `unwrap_or`, `.map` previewed
- Naming conventions (`snake_case`, `PascalCase`, `SCREAMING_SNAKE_CASE`), `#[serde(rename_all = "camelCase")]`
- **Storage vs state** (session 4): `storage/` owns data + access (≈ repository / Angular service);
  `AppState` only carries shared things to handlers (≈ `providers`)
- **`Arc` / `Mutex`** (see `docs/shared-state.md`): shared ownership + one-at-a-time access; `lock()` →
  `LockResult` → `unwrap()` → `MutexGuard` (RAII, `Deref`); poisoning; scoped locks with a block; std
  `Mutex` not reentrant (deadlock); helpers take `&mut HashMap` instead of locking; interior mutability
  (`&self` methods that write); don't double-wrap in `Arc`
- **`Send` / `Sync`** auto traits; `dyn` hides them → supertrait `trait ReadingStore: Send + Sync`
- **Traits** (see `docs/traits.md`): `trait` + `impl Trait for Type`, no `pub` on trait methods,
  `Default` (derive works down the fields), `dyn Trait` behind `Arc`, automatic `Arc<T>` → `Arc<dyn Trait>`,
  composition root in `app()`, `dyn` vs generics; async traits deferred to stage 7 (`async-trait`)
- **axum state** (see `docs/axum-handlers.md` §6): `Router<S>` = "still needs state S", `Router` =
  `Router<()>`, `.with_state()` changes the type, all merged/nested routers must agree on `S`;
  extractor order (`Json` last); `extract::State` import; `get(a).post(b)`
- `IntoResponse`: numbers don't implement it; `String` vs `Json<i64>`; `Json(x).to_string()` gotcha (Deref)
- `usize` (in-memory sizes) vs fixed-width `i64` at boundaries; `as` vs `i64::try_from`
- Inline format args `{len}`, `{len:?}` (plain identifiers only); `_name` silences unused warnings
- File/module names: `snake_case`, no hyphens, named after content, siblings via the parent (`super::`)



## Next step: fill the store (rest of stage 3b), then 3c

User's goal for next session: **post multiple readings and return the list of readings from
`get_readings`** (`GET /api/sensors`).

Design question to settle first (ask the user):
- Does "the list" mean the **latest reading per sensor** (keep `HashMap<String, Reading>`, list =
  `.values()`) or **every reading posted** (history: `Vec<Reading>`, or `HashMap<String, Vec<Reading>>`)?
  History is closer to stage 7 (SQLite), latest-per-sensor matches `GET /api/sensors/{id}/latest`.
- "Post multiple": one request with an array (`Json<Vec<Reading>>`) or many single posts? Both are easy.

Steps and concepts:
1. Trait: `fn insert(&self, reading: Reading)` (interior mutability, `&self`) and
   `fn all(&self) -> Vec<Reading>` (or `list`).
2. Keying by `sensor_id` from `memory.rs` hits the private field → `pub fn sensor_id(&self) -> &str`
   getter vs `pub` field. Borrow-then-move: get/clone the key **before** moving `reading` into the map.
3. Returning readings from behind the lock: can't return references into locked data (the guard is
   dropped) → return owned values → `#[derive(Clone)]` on `Reading`, `.values().cloned().collect()`
   (first iterators).
4. `create_readings` gets `State` (first, `Json` last), calls `insert`. `get_readings` returns
   `Json<Vec<Reading>>`.
5. Clean-ups above (inner `Arc`, `Json` gotcha).

Then **3c:** `GET /api/sensors/{id}/latest` with `Path`, `Option` → 404, revisit the POST URL
(`/api/sensors/{id}/readings`?). Then **stage 6** (errors).
