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
| 3 | Several sensors, in-memory state: `POST /api/readings`, `GET /api/sensors`, `GET /api/sensors/{id}/latest` | `Vec`, `HashMap`, shared state `Arc<Mutex<_>>`, axum `State` and `Path` extractors, `Deserialize` | 🔶 next |
| 4 | Split into modules (`routes/`, `models.rs`) | `mod`, `pub`, file layout | ✅ done early (session 3) |
| 5 | Mock sensors as background tasks (kitchen, bedroom, outside, cpu…) | `tokio::spawn`, intervals, `trait Sensor`, generics, `rand` | |
| 6 | Error handling: replace `unwrap`, proper HTTP errors | `Result`, `?`, custom error enum, `impl IntoResponse`, `thiserror` | |
| 7 | SQLite persistence for historical data | sqlx, migrations, async DB, timestamps (`chrono`/`time`) | |
| 8 | Queries: history, min/max/avg over a window (`?window=1h`) | `Query` extractor, iterators, `Option` | |
| 9 | Angular UI: list sensors, latest values, history chart | CORS (`tower-http`), API design | |
| 10 | Live feed over WebSocket/SSE, alert rules (thresholds) | channels (`mpsc`/`broadcast`), enums + `match` | |
| 11 | Split into a Cargo workspace (crates above) + tests | crates, visibility, unit/integration tests | |
| 12 | Logging/config | `tracing`, env config | |
| ⭐ | Pico W real sensor / deploy server to a Pi | embedded `no_std`, embassy, cross-compiling | stretch |

## Current state (end of session 3, 2026-12-05)

Stages 1, 2 and 4 are **done** (stage 4 was done before stage 3, because the user wanted structure
early). Stage 3: **3a done**, 3b next.

```
src/
├── main.rs            # mod models; mod routes;  router(), bind, serve
├── models.rs          # mod reading;  pub use reading::Reading;
├── models/reading.rs  # Reading: derive(Debug, Serialize, Deserialize), rename_all = "camelCase",
│                      #   private fields sensor_id: String, unit_location: Option<String>, value: f64
│                      #   pub fn new(sensor: &str, value: f64) (unit_location: None)
├── routes.rs          # mod health; mod sensors;  pub fn router(): merge(health_routes()), nest("/api/sensors", sensor_routes())
└── routes/
    ├── health.rs      # GET /health (returns a Reading; suggested: "ok"), GET /ping
    └── sensors.rs     # GET /latest, POST / (create_readings: Json<Reading> → prints, returns "alrity")
api.rest               # REST Client requests (health, ping, POST /api/sensors)
```

- axum has the `macros` feature enabled (`#[axum::debug_handler]` on `create_readings`).
- The POST stays at `POST /api/sensors` for now (user's choice). Revisit with `Path` in 3c
  (`/api/sensors/{id}/readings` is an option).

Small open review points:
- `main.rs`: `Router::new().merge(router())` can be just `router()` (then `use axum::Router` goes too)
- `routes.rs`: the comment at the top only mentions `sensors.rs`
- `reading.rs`: typo in the comment ("internale snake_Case")
- `health()` returns a `Reading`; a plain `"ok"` would be more honest
- The "break it" tests from 3a (no Content-Type, invalid JSON, wrong type, missing/extra field): not
  confirmed done

Tooling: VS Code debugging with CodeLLDB, `.vscode/launch.json` with `preLaunchTask: "cargo build"`
(`.vscode/tasks.json`) so ⇧⌘F5 rebuilds. rust-analyzer runs clippy on save. REST Client with `api.rest`.

User style: named, type-annotated result variables (for breakpoints). Don't flag them.

Session notes live in `docs/`: one file per session, plus topic notes that grow across sessions
(`visibility.md`, `modules.md`, `serde.md`, `axum-handlers.md`). Add to the topic notes when new questions
on those come up.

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
- Combining route modules: one `pub fn router()` in `routes.rs`, `merge` (same level) vs `nest` (prefix)
- Private fields + `pub fn new`; `derive` works with private fields (generated in the same module)
- VS Code: CodeLLDB, `preLaunchTask` for rebuild on restart
- **Extractors**: handler parameters (`Json<T>` in), destructuring `Json(reading)`; pass the handler
  function, don't call it; calling an `async fn` returns a `Future`
- "not a `Handler`" (E0277) debugging, `#[axum::debug_handler]`, cargo features (`-F macros`)
- `Deserialize`, `for<'de> Deserialize<'de>` / `DeserializeOwned` → owned `String` fields
- `Option<T>` (`Some`/`None`, no null), serde: missing → `None`, `skip_serializing_if`; `match`,
  `if let`, `unwrap_or`, `.map` previewed
- Naming conventions (`snake_case`, `PascalCase`, `SCREAMING_SNAKE_CASE`), `#[serde(rename_all = "camelCase")]`

## Next step: stage 3b

0. Optional quick fixes from the review points above.
1. **3b:** store readings in shared in-memory state: `HashMap<String, Reading>` (latest per sensor, keyed
   by `sensor_id`) in `Arc<Mutex<_>>`, `.with_state()`, `State` extractor, extractor order (`Json` last).
   Probably a new `state.rs`. Concepts: `Arc` (shared ownership across tasks), `Mutex` (one writer at a
   time), why axum needs `Clone` state, `Router<S>` type change with `.with_state()` (ties back to "why
   `route` takes `self`"). Using `reading.sensor_id` as the key from another module hits the private
   fields: `pub` fields vs getters.
2. **3c:** `GET /api/sensors` (list) and `GET /api/sensors/{id}/latest` with `Path`, `Option` → 404.
   Revisit the POST URL (`/api/sensors/{id}/readings`?).
