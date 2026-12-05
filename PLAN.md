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
early). Stage 3 is next.

```
src/
├── main.rs            # mod models; mod routes;  router(), bind, serve
├── models.rs          # mod reading;  pub use reading::Reading;
├── models/reading.rs  # #[derive(Debug, Serialize)] pub struct Reading (private fields), pub fn new(&str, f64)
├── routes.rs          # mod health; mod sensors;  pub fn router(): merge(health_routes()), nest("/api/sensors", sensor_routes())
└── routes/
    ├── health.rs      # GET /health (returns a Reading, suggested: "ok"), GET /ping
    └── sensors.rs     # GET /latest → /api/sensors/latest
```

Open review points at the end of session 3:
- `main.rs`: unused `routing::get` import, and `Router::new().merge(router())` can be just `router()`
- `routes.rs`: the comment at the top only mentions `sensors.rs`
- `GET /` (hello) was removed with the split: intentional?
- `health()` returns a `Reading`; a plain `"ok"` would be more honest

Tooling: VS Code debugging with CodeLLDB, `.vscode/launch.json` with `preLaunchTask: "cargo build"`
(`.vscode/tasks.json`) so ⇧⌘F5 rebuilds. rust-analyzer runs clippy on save.

User style: named, type-annotated result variables (for breakpoints). Don't flag them.

Session notes live in `docs/`: one file per session, plus topic notes (`docs/visibility.md`,
`docs/modules.md`) that grow across sessions. Add to the topic notes when new questions on those come up.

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

## Next step: stage 3

Broken into small steps:

0. Fix the open review points above (quick).
1. **3a:** `POST /api/readings` that accepts a JSON `Reading` body and just prints it. Concepts:
   extractors (handler parameters), `Json<T>` as input, `#[derive(Deserialize)]`, why `String` fields
   (owned data outlives the request buffer), axum's automatic 400/415/422 on bad input, curl with `-X POST`.
   Where does `/api/readings` go? Probably a new `routes/readings.rs`, merged or nested in `router()`.
   Note: `Deserialize` works with private fields too (same reason as `Serialize`).
2. **3b:** store readings in shared in-memory state: `HashMap<String, Reading>` (latest per sensor) in
   `Arc<Mutex<_>>`, `.with_state()`, `State` extractor, extractor order (`Json` last).
   Probably a new `state.rs`. Using `reading.sensor` as the map key from another module will hit the
   private fields: a good moment for `pub` fields vs getters.
3. **3c:** `GET /api/sensors` (list) and `GET /api/sensors/{id}/latest` with `Path`, `Option` → 404.
