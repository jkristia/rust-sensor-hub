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
| 2 | JSON: `Reading` struct, `GET /api/sensors/latest`, route grouping with `nest` | structs, serde derive, `String` vs `&str`, `Json<T>`, `merge`/`nest` | ⏭ next |
| 3 | Several sensors, in-memory state: `POST /api/readings`, `GET /api/sensors`, `GET /api/sensors/{id}/latest` | `Vec`, `HashMap`, shared state `Arc<Mutex<_>>`, axum `State` and `Path` extractors, `Deserialize` | |
| 4 | Split into modules (`routes/`, `models.rs`) | `mod`, `pub`, file layout | |
| 5 | Mock sensors as background tasks (kitchen, bedroom, outside, cpu…) | `tokio::spawn`, intervals, `trait Sensor`, generics, `rand` | |
| 6 | Error handling: replace `unwrap`, proper HTTP errors | `Result`, `?`, custom error enum, `impl IntoResponse`, `thiserror` | |
| 7 | SQLite persistence for historical data | sqlx, migrations, async DB, timestamps (`chrono`/`time`) | |
| 8 | Queries: history, min/max/avg over a window (`?window=1h`) | `Query` extractor, iterators, `Option` | |
| 9 | Angular UI: list sensors, latest values, history chart | CORS (`tower-http`), API design | |
| 10 | Live feed over WebSocket/SSE, alert rules (thresholds) | channels (`mpsc`/`broadcast`), enums + `match` | |
| 11 | Split into a Cargo workspace (crates above) + tests | crates, visibility, unit/integration tests | |
| 12 | Logging/config | `tracing`, env config | |
| ⭐ | Pico W real sensor / deploy server to a Pi | embedded `no_std`, embassy, cross-compiling | stretch |

## Current state (end of session 1, 2026-12-04)

`src/main.rs` has `GET /` → `"yo yo"` and `GET /ping` → `"pong"`, using chained `.route()` calls, on
`localhost:3000`. Dependencies are axum 0.8 and tokio (full). serde **not** added yet.

### Concepts covered so far
- cargo basics (`cargo new`, `cargo add`, `cargo run`), `Cargo.toml` ≈ `package.json`
- `#[tokio::main]`, `async`/`.await`, `.unwrap()` (temporary)
- Implicit return (last expression without `;`)
- `&'static str` (just touched on, will come back)
- **Ownership / move** (error E0382): `Router::route(self, ...) -> Self` consumes the router.
  The fix is chaining or shadowing (`let app = app.route(...)`). `mut` doesn't help here.
  `self` vs `&self` vs `&mut self`.
- Route grouping with `.merge()` and `.nest()`: explained, not yet written

## Next step: stage 2 (already given to the user)

1. `cargo add serde --features derive`
2. Define `#[derive(Serialize)] struct Reading { sensor: String, value: f64 }`
3. Make a `sensor_routes() -> Router` function and `.nest("/api/sensors", sensor_routes())`
4. Add `GET /latest` returning `Json<Reading>` with made-up values (`"kitchen"`, `21.5`)
5. `curl http://localhost:3000/api/sensors/latest` → `{"sensor":"kitchen","value":21.5}`

Expected stumbling block: `"kitchen"` is `&str`, the field is `String`, so use `.to_string()` / `String::from`.
Good moment to explain owned vs borrowed text properly.

After that, review the user's code, then move on to stage 3.
