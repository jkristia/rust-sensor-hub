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
| 3 | Several sensors, in-memory state: `POST /api/readings`, `GET /api/sensors`, `GET /api/sensors/{id}/latest` | `Vec`, `HashMap`, shared state `Arc<Mutex<_>>`, axum `State` and `Path` extractors, `Deserialize`, traits + `dyn` | 🔶 3a, 3b done; 3c next |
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

## Current state (end of session 5, 2026-12-10)

Stages 1, 2 and 4 are **done**. Stage 3: **3a and 3b done**. The store keeps the **latest reading per
sensor** (`HashMap<String, Reading>` keyed by `sensor_id`; posting the same sensor again replaces it).
`POST /api/sensors` stores a reading and returns 201, `GET /api/sensors` returns the list as JSON.
Next is 3c (see "Next step").

```
src/
├── main.rs            # mod models; mod routes; mod state; mod storage;  routes::app(), bind, serve
├── models.rs          # mod reading;  pub use reading::Reading;
├── models/reading.rs  # Reading: derive(Debug, Serialize, Deserialize, Clone), rename_all = "camelCase",
│                      #   private fields sensor_id: String, unit_location: Option<String>, value: f64
│                      #   pub fn new(sensor: &str, value: f64), pub fn sensor_id(&self) -> &str
├── state.rs           # #[derive(Clone)] AppState { pub store: Arc<dyn ReadingStore> }, AppState::new(store)
├── storage.rs         # mod memory; mod storage_trait;  pub use MemoryStore, ReadingStore
├── storage/
│   ├── storage_trait.rs  # pub trait ReadingStore: Send + Sync { count, insert(&self, Reading), all -> Vec<Reading> }
│   └── memory.rs         # MemoryStore { readings: Mutex<HashMap<String, Reading>> }, derive(Debug, Default)
│                         #   insert: key = sensor_id().to_string() before the move; all: values().cloned().collect()
├── routes.rs          # app(): builds AppState(Arc::new(MemoryStore::default())), merge/nest, .with_state
└── routes/
    ├── health.rs      # -> Router<AppState>; GET /health (returns a Reading), GET /ping
    └── sensors.rs     # -> Router<AppState>; GET /latest (dummy), GET / (get_all_readings -> Json<Vec<Reading>>),
                       #   POST / (create_reading: State + Json, store.insert, -> StatusCode::CREATED)
api.rest               # REST Client requests (seed kitchen, livingroom; list)
```

Open points / clean-ups (mention at the start of next session):
- `count()` is unused now (dead-code warning). User left a comment "keep count even if not used". Delete
  it, or use it later (e.g. a status endpoint).
- Locks use `.unwrap()`. `.expect("readings lock poisoned")` is the idiomatic version (explained, optional).
- `GET /api/sensors/latest` is still the dummy handler. 3c replaces it with `/{id}/latest`.
- `health()` returns a `Reading`. The user plans a proper status struct for it later.
- Done since session 4: inner `Arc` and `Clone` removed from `MemoryStore`; the `Json(len).to_string()`
  gotcha is gone (returns `Json<Vec<Reading>>`).
- Stage 6 (custom errors / JSON rejections) right after 3c: user asked for it.

Tooling: VS Code debugging with CodeLLDB, `.vscode/launch.json` with `preLaunchTask: "cargo build"`
(`.vscode/tasks.json`) so ⇧⌘F5 rebuilds. rust-analyzer runs clippy on save. REST Client with `api.rest`.

User style: named, type-annotated result variables (for breakpoints). Don't flag them. Likes explicit
"constructors" (`AppState::new`). Break multi-file changes into one-change-at-a-time steps with the
expected compile result after each (worked well in session 5). Asks "why" a lot, especially about cost
(copies, allocations): answer with what happens in memory.

Session notes live in `docs/`: one file per session, plus topic notes that grow across sessions
(`visibility.md`, `modules.md`, `serde.md`, `axum-handlers.md`, `shared-state.md`, `traits.md`,
`ownership-borrowing.md`, `iterators.md`). Add to the topic notes when new questions on those come up.
The user treats `docs/` as running notes and doesn't read them in between; a clean-up/restructure will be
requested at some point.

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
- **Getters vs `pub` fields** (session 5): no `get_` prefix, return a borrow (`&str`); `pub` fields fine
  for DTOs; `///` doc comments
- **Borrows** (see `docs/ownership-borrowing.md`): `&str` = checked pointer (ptr + len, read-only,
  lifetime-checked); E0597 (does not live long enough); lifetime elision; deref coercion `&String` → `&str`;
  `as_`/`to_`/`into_` naming
- **Storing needs ownership**: map owns its keys → clone the key before moving the value in (E0308,
  E0505, partial move E0382); reading → borrow, storing → own
- Moves are cheap (`Vec`/`String` = 3 words); deep copies only where written (`.clone()`, `.cloned()`,
  `.to_string()`); `Arc<T>` to make clones cheap
- `let mut` ≈ TS `let`; E0596; `Deref` vs `DerefMut` on the guard; temporaries dropped at `;`
- `unwrap` docs on hover vs real warnings; `expect("…")` for locks; poisoning
- Dead-code analysis follows reachability from `main`; `pub` doesn't count in a binary crate
- **Return types**: `StatusCode`, `(StatusCode, Json<T>)`, `Vec<u8>`; `Vec<Reading>` isn't
  `IntoResponse` (E0277); POST → 201/204, status says success, error bodies later
- `StatusCode` = newtype struct + associated consts generated by `macro_rules!`; why not an enum
- **Iterators** (see `docs/iterators.md`): `values().cloned().collect()`, lazy adapters, `collect` from
  the return type; E0599 "`Cloned<…>` is not an iterator" = conditional impl not met → `derive(Clone)`

## Next step: 3c, `GET /api/sensors/{id}/latest`

Steps and concepts (one change at a time, expected compile result after each):
1. Trait: `fn latest(&self, sensor_id: &str) -> Option<Reading>` (or `get`). Borrowed `&str` param: the
   lookup only reads (ties back to the session 5 getter discussion). `HashMap::get` accepts `&str` for a
   `String` key.
2. `memory.rs`: `map.get(id)` returns `Option<&Reading>` → `.cloned()` → `Option<Reading>`
   (`Option` has `cloned()` too, same reason as `all()`).
3. Route `/{id}/latest` (axum 0.8 `{id}` syntax), handler with `Path(id): Path<String>` (State first).
   Remove the dummy `/latest` route.
4. Return type: `Option<Json<Reading>>` doesn't give a 404 by itself → `Result<Json<Reading>, StatusCode>`
   with `match` / `.ok_or(StatusCode::NOT_FOUND)` / `.map(Json)`. First `Result` in a handler, natural
   lead-in to stage 6.
5. Revisit the POST URL (`/api/sensors/{id}/readings`?) and whether to echo the created reading
   (`(StatusCode::CREATED, Json(...))`, clone before insert).
6. Decide on `count()` (delete or use).

Then **stage 6** (errors: `ApiError` enum, `impl IntoResponse`, custom JSON rejections, `thiserror`).
