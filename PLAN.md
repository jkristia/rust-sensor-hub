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
| 3 | Several sensors, in-memory state: `POST /api/readings`, `GET /api/sensors`, `GET /api/sensors/{id}/latest` | `Vec`, `HashMap`, shared state `Arc<Mutex<_>>`, axum `State` and `Path` extractors, `Deserialize`, traits + `dyn` | ✅ done (3c in session 6) |
| 4 | Split into modules (`routes/`, `models.rs`) | `mod`, `pub`, file layout | ✅ done early (session 3) |
| 5 | Mock sensors as background tasks (kitchen, bedroom, outside, cpu…) | `tokio::spawn`, intervals, `trait Sensor`, generics, `rand` | |
| 6 | Error handling: replace `unwrap`, proper HTTP errors, custom JSON rejections | `Result`, `?`, custom error enum, `impl IntoResponse`, `thiserror`, `FromRequest` | 🔶 started: `SensorId` validation (session 7), `Path<SensorId>` + first `ApiError` variant (session 8), `ApiPath` extractor → JSON 400 (session 9); `Json` rejection next |
| 7 | SQLite persistence for historical data | sqlx, migrations, async DB, timestamps (`chrono`/`time`) | |
| 8 | Queries: history, min/max/avg over a window (`?window=1h`) | `Query` extractor, iterators, `Option` | |
| 9 | Angular UI: list sensors, latest values, history chart | CORS (`tower-http`), API design | |
| 10 | Live feed over WebSocket/SSE, alert rules (thresholds) | channels (`mpsc`/`broadcast`), enums + `match` | |
| 11 | Split into a Cargo workspace (crates above) + tests | crates, visibility, unit/integration tests | unit tests started early (session 7) |
| 12 | Logging/config | `tracing`, env config | |
| ⭐ | Pico W real sensor / deploy server to a Pi | embedded `no_std`, embassy, cross-compiling | stretch |

## Current state (end of session 9, 2026-12-14)

Stages 1, 2, 3 and 4 are **done**. Stage 6 so far: **validated `SensorId`** (session 7: rules in
`SensorId::new`, `TryFrom<String>`, `#[serde(try_from = "String")]`, 10 unit tests), **`Path<SensorId>`**
(session 8: the URL id is validated by the extractor) and the **first `ApiError`** (session 8:
`SensorNotFound(SensorId)` → 404 with a JSON body `{ "error": "Sensor 'x' not found" }`) and the
**`ApiPath<T>` extractor** (session 9: wraps `Path`, rejection converted with
`From<PathRejection> for ApiError`, so an invalid URL id is a 400 with the JSON body).

The store keeps the **latest reading per sensor** (`HashMap<SensorId, Reading>`; posting the same sensor
again replaces it). `POST /api/sensors` → 201, **422 for an invalid `sensorId`** (axum's `Json`
rejection, plain text), `GET /api/sensors` → list, `GET /api/sensors/{id}/latest` → 200 + reading,
**404 + JSON** for an unknown sensor (`ApiError`), **400 + JSON** for an invalid id (`ApiPath` →
`ApiError::PathRejected`).

Design decisions (session 6): sensor ids are **client-chosen, validated slugs**; server-assigned ids
come later for readings (SQLite). "Parse, don't validate": holding a `SensorId` proves it's valid.
`Reading::new` takes an owned `SensorId`, so it can't fail and doesn't clone.
Session 8: one JSON error shape, `{ "error": "…" }` (`ErrorBody`); `ApiError` in `src/errors.rs`.
Session 9: the goal of the rest of stage 6, stated to the user: **every** error response uses that
shape (contract for the Angular UI). Extractors in `src/extractors.rs`.

```
src/
├── main.rs            # mod errors; mod extractors; mod models; mod routes; mod state; mod storage;  routes::app(), bind, serve
├── errors.rs          # struct ErrorBody { error: String } (derive Serialize, private);
│                      #   pub enum ApiError { SensorNotFound(SensorId), PathRejected(PathRejection) };
│                      #   impl IntoResponse: match self → (StatusCode, String), (status, Json(body)).into_response()
│                      #   (PathRejected → (StatusCode::BAD_REQUEST, rejection.body_text()));
│                      #   impl From<PathRejection> for ApiError
├── extractors.rs      # #[derive(FromRequestParts)] #[from_request(via(Path), rejection(ApiError))]
│                      #   pub struct ApiPath<T>(pub T);
├── models.rs          # mod reading; mod sensor_id;  pub use Reading, SensorId
├── models/reading.rs  # Reading: derive(Debug, Serialize, Deserialize, Clone), rename_all = "camelCase",
│                      #   private fields sensor_id: SensorId, unit_location: Option<String>, value: f64
│                      #   pub fn new(sensor_id: SensorId, value: f64) (moves it in), pub fn sensor_id(&self) -> &SensorId
├── models/sensor_id.rs # pub struct SensorId(String): derive(Debug, Clone, Serialize, Deserialize,
│                      #   PartialEq, Eq, Hash), #[serde(try_from = "String")]; pub const MAX_LEN: usize = 50;
│                      #   pub fn new(&str) -> Result<SensorId, String> (empty / too long / invalid chars);
│                      #   impl TryFrom<String> (calls new); impl fmt::Display (self.0);
│                      #   #[cfg(test)] #[path = "sensor_id.test.rs"] mod tests;
├── models/sensor_id.test.rs # 10 unit tests: rules, MAX_LEN boundary, JSON in and out (serde_json dev-dep)
├── state.rs           # #[derive(Clone)] AppState { pub store: Arc<dyn ReadingStore> }, AppState::new(store)
├── storage.rs         # mod memory; mod storage_trait;  pub use MemoryStore, ReadingStore
├── storage/
│   ├── storage_trait.rs  # pub trait ReadingStore: Send + Sync { insert(&self, Reading), all -> Vec<Reading>,
│   │                     #   get(&self, &SensorId) -> Option<Reading> }
│   └── memory.rs         # MemoryStore { readings: Mutex<HashMap<SensorId, Reading>> }, derive(Debug, Default)
│                         #   insert: key = sensor_id().clone() before the move; get: map.get(id).cloned()
├── routes.rs          # app(): builds AppState(Arc::new(MemoryStore::default())), merge/nest, .with_state
└── routes/
    ├── health.rs      # GET /health -> Result<Json<Reading>, StatusCode> (let…else on SensorId::new("yes_i_am-alive"), 500), GET /ping
    └── sensors.rs     # GET / (get_all_readings), POST / (create_reading -> 201),
                       #   GET /{id}/latest (ApiPath<SensorId>, -> Result<Json<Reading>, ApiError>, None → SensorNotFound)
api.rest               # REST Client requests (seed kitchen, livingroom; list; `!livingroom` latest → 400)
```

Open points / clean-ups (mention at the start of next session):
- `errors.rs`: `PathRejected` hard-codes `StatusCode::BAD_REQUEST`; `rejection.status()` keeps axum's
  500 for server-side path errors (explained, user's call). `ApiError::PathRejected(value)` in `from` →
  `Self::` (nit). `Self::new` vs `SensorId::new` in `try_from` (nit).
- Ids are case-sensitive (`Kitchen` ≠ `kitchen`). Fine for now; revisit if it bites.
- `health()` still returns a `Reading`; a proper status struct is planned.
- Locks use `.unwrap()`. `.expect("readings lock poisoned")` is the idiomatic version (optional).
- `as_str()` on `SensorId`: explained, not added (not needed yet). `Display` added in session 8.
- Revisit the POST URL (`/api/sensors/{id}/readings`?) and echoing the created reading
  (`(StatusCode::CREATED, Json(...))`). Not decided.
- Server-assigned **reading** ids: with SQLite (stage 7).

Tooling: VS Code debugging with CodeLLDB, `.vscode/launch.json` with `preLaunchTask: "cargo build"`
(`.vscode/tasks.json`) so ⇧⌘F5 rebuilds. rust-analyzer runs clippy on save. REST Client with `api.rest`.
Tests (session 7): `rust-analyzer.testExplorer: true` and `rust-analyzer.debug.engine:
"vadimcn.vscode-lldb"` in `.vscode/settings.json`; Test Explorer runs tests, debugs one at a time.

**Test layout (user's decision, session 7):** unit tests in a sibling file `foo.test.rs`, wired with
`#[cfg(test)] #[path = "foo.test.rs"] mod tests;` at the bottom of `foo.rs`. The user rejected inline
tests, `foo/tests.rs` and a `tests/` folder. Don't re-argue it. HTTP-level tests may need a lib/main
split later; raise that only then.

User style: named, type-annotated result variables (for breakpoints). Don't flag them. Likes explicit
"constructors" (`AppState::new`). Break multi-file changes into one-change-at-a-time steps with the
expected compile result after each. **Don't offer many alternatives at once**: in session 6 a list of
options for one line ("now what?") caused confusion; when the user asks "how do I do X", give the one
recommended way first, alternatives after (or not at all). Asks "why" a lot; in session 6 said "right now
I don't care about cost, just trying to understand", so lead with the concept, cost only when asked.
Compares with Swift too (`guard let`). Session 7: asked about writing custom attributes (proc macros),
then said "keep that for much later". Don't bring it up again unprompted.

Session notes live in `docs/`: one file per session, plus topic notes that grow across sessions
(`visibility.md`, `modules.md`, `serde.md`, `axum-handlers.md`, `shared-state.md`, `traits.md`,
`ownership-borrowing.md`, `iterators.md`, `option-result.md`, `newtypes.md`, `strings.md`,
`testing.md`, `enums.md`). The user asked for `enums.md` as a reference "like `strings.md`" (session 8). Add to the topic notes
when new questions on those come up. The user treats `docs/` as running notes and doesn't read them in
between; a clean-up/restructure will be requested at some point.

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
- **Returning a reference from behind a lock** (session 6): borrowed through the guard → E0515 → clone
- **`Option` / `Result`** (see `docs/option-result.md`): checking (`is_none`/`is_err`) doesn't unpack;
  `match` (exhaustive, an expression, `;` → `()`), `if let`, `let … else` (Swift `guard`, must diverge,
  E0308 "does not diverge", no access to the error), `match` + `return` to get the error, `!` type;
  `clone()` vs `cloned()` on `Option<&T>`; `ok_or`, `.map(Json)`, `map_err`, `?` previewed; `expect` for
  literals
- **axum** `Path<String>` extractor, `{id}` routes, `Result<Json<T>, StatusCode>` (200/404/400),
  `Option` isn't `IntoResponse`; types use `<>` (`Json(Reading)` parse error)
- **Newtypes** (see `docs/newtypes.md`): parse, don't validate; tuple structs (`SensorId(id)`, `.0`,
  E0063/E0560); `Json`/`Path`/`State` are tuple structs, a tuple struct name is a function; `as_str()`
  naming; pass the newtype around
- **Traits** (session 6): inherent methods vs trait methods, clippy `inherent_to_string` → `Display`,
  blanket impl `Display` → `ToString`; `PartialEq` / `Eq` / `Hash` for map keys (E0599 conditional impl
  on `HashMap`), `Eq` vs `PartialEq` (`f64`, NaN)
- **serde newtypes** (see `docs/serde.md` §5): named field → JSON object (422), tuple struct → plain value,
  derived `Deserialize` skips the constructor, `#[serde(try_from = "String")]` (done in session 7)
- **Validation** (session 7): `chars().all(|c| …)`, `is_ascii_alphanumeric` vs `is_alphanumeric`,
  check the `&str` and allocate at the end; `.into()` for `&str` → `String` (no silent allocation)
- **Associated consts** (`pub const MAX_LEN: usize`, `Self::MAX_LEN`); `usize` vs `u32`, no implicit
  widening
- **`format!`**: macros need `!`, inline args take identifiers only, expressions as arguments; `return`
  needed for an early `Err(...)` (see `docs/strings.md`, a formatting/manipulation reference)
- **`TryFrom`** (`type Error`, `try_from`), reusing `new`'s `Result` as the body; 422 from the `Json`
  extractor
- `todo!()` / `unimplemented!()` / `unreachable!()`, the never type `!`
- E0425 with a misleading "consider importing" help (`std::process::id`)
- **Attributes**: built-in vs derive helper (`#[serde(...)]`) vs attribute macro (`#[tokio::main]`);
  derive = proc macro at compile time (≈ C# source generator, not a TS decorator); `#[...]` vs `#![...]`;
  `cargo expand`. Writing a proc macro (`syn`, `quote!`, `#[timed]` with a `Drop` guard): shown once,
  shelved
- **Unit tests** (see `docs/testing.md`): `#[test]`, `#[cfg(test)]`, `assert!`/`assert_eq!` with
  messages, `unwrap_err`, raw strings `r#"…"#`, turbofish `from_str::<T>`, dev-dependencies; unit vs
  integration tests; `#[path]` for a sibling test file; no Jasmine hooks (helper fn / `Drop` /
  `LazyLock`, `rstest`); `#[tokio::test]` previewed
- **Parameters by value** (session 8, see `docs/ownership-borrowing.md` §6): `&T` / `&mut T` / `T` as a
  contract; by value = take ownership; stores → owned, caller clones; `Copy` exception; a move is a
  shallow `memcpy` of the struct's own bytes, heap untouched; big inline data → `Box`
- **`Path<SensorId>`**: `Path` deserializes with serde, so `try_from` validation runs → axum's 400
- **Enums** (see `docs/enums.md`): data-carrying variants, exhaustive `match`, `match self` in a method,
  arms are branches not closures, binding variant data in a pattern (E0532), nested patterns
  (`X(Some(id))`), serde enum representations, enums as error types
- **`ApiError` + `impl IntoResponse`** (see `docs/axum-handlers.md` §11): implementing a library trait
  that axum calls; `Result<T, E>: IntoResponse` dispatches to `E::into_response`; `ErrorBody` struct for
  the JSON shape; `(StatusCode, Json<T>).into_response()`
- E0308 where the expectation comes from an annotation elsewhere; `&str` can't point at a temporary
  `format!` result; format macros borrow their args
- **`Display`** implemented (E0277 for `{}`), `write!`, free `to_string()`; one `impl` block per trait,
  blocks aren't scopes (≈ C# `partial class`)
- **Custom rejections** (session 9, see `docs/axum-handlers.md` §12): extractor failures bypass the
  handler; **`From`** (see `docs/traits.md` §10, `Into` for free, used by `?` and by axum); a variant
  holding the rejection, `.status()` / `.body_text()`; `#[derive(FromRequestParts)]` +
  `#[from_request(via(Path), rejection(ApiError))]`; generic tuple struct `ApiPath<T>(pub T)`;
  request **parts vs body** (`FromRequestParts` vs `FromRequest`, why `Json` is last)

## Next step: the rest of stage 6

One change at a time, expected compile result after each:
- **`Json` rejection (next):** a bad JSON body (415/400/422, e.g. `"sensorId": ""`) still returns plain
  text. Same pattern as `ApiPath` (done in session 9): a `JsonRejected(JsonRejection)` variant
  (`axum::extract::rejection::JsonRejection`), `impl From<JsonRejection> for ApiError`, then
  `ApiJson<T>(pub T)` with **`#[derive(FromRequest)]`** (body, not parts) +
  `#[from_request(via(Json), rejection(ApiError))]`, used in `create_reading`. One change at a time.
  Test with an invalid `sensorId` and with a missing `Content-Type` (415) in `api.rest`.
- **`?` in handlers:** with `From` impls, `?` converts errors into `ApiError`. A natural place: the store
  returning `Option` → `.ok_or(ApiError::SensorNotFound(…))?`.
- **`SensorIdError` enum** (`Empty | TooLong | InvalidChars`) instead of `String` errors, with `Display`;
  then `thiserror` to generate the `Display` impls. Tests `matches!` on variants instead of message text.
- Optional: `health()` returns a status struct instead of a `Reading`; a test for `Reading` JSON with an
  invalid `sensorId` (`reading.test.rs`).
