# axum handlers and extractors

A topic note, added to as more questions come up. First written in session 3 (2026-12-05).

How route groups are combined (`merge` vs `nest`, `routes.rs`) is in [modules.md](modules.md),
section 8.

---

## 1. Extractors: the parameters are the configuration

In axum, **a handler's parameters say what it needs from the request**. axum fills them in before
calling it:

```rust
#[axum::debug_handler]
async fn create_readings(Json(reading): Json<Reading>) -> &'static str {
    println!("create_readings {:?}", reading);
    "alrity"
}
```

- `Json<Reading>` as a **parameter**: parse the request body as JSON into a `Reading`. The same type
  as a **return value** works the other way (Rust → JSON).
- `Json(reading)` in the parameter is **destructuring**: it unwraps the wrapper and gives `reading`
  directly, like `function f({ body }: Req)` in TS.
- C# comparison: ASP.NET's `[FromBody] Reading reading`, except the type alone decides where the data
  comes from.

| Extractor | Gets | When |
|---|---|---|
| `Json<T>` | the request body, parsed (`T: Deserialize`) | session 3 |
| `State<T>` | shared app data (section 6) | session 4 |
| `Path<T>` | `{id}` in the URL | stage 3c |
| `Query<T>` | `?window=1h` | stage 8 |

---

## 2. Pass the function, don't call it

```rust
.route("/", post(create_readings(json)))   // ❌ calls the function right now
.route("/", post(create_readings))         // ✅ passes the function
```

`post(...)` wants **the handler function itself**, so axum can call it *later*, once per request, with
values it extracts from that request. While the router is being built, there's no request yet. You don't
supply arguments: axum works them out from the parameter types.

Same as in TS:

```ts
button.addEventListener("click", handleClick);    // ✅ pass the function
button.addEventListener("click", handleClick());  // ❌ calls it now, passes the result
```

The errors that came out of the wrong version:

- `E0425: cannot find value 'json'`: there's no variable `json`. The compiler's suggestion (`Json`) was
  a red herring.
- `E0277: the trait Handler<_, _> is not implemented for impl Future<Output = &'static str>`: calling
  an `async fn` doesn't run it. It returns a **`Future`** (≈ a `Promise` that hasn't started), and a
  future isn't a handler.

---

## 3. "not a `Handler`": how to debug

```
error[E0277]: the trait bound `fn(Json<_>) -> _ {create_readings}: Handler<_, _>` is not satisfied
  = note: Consider using `#[axum::debug_handler]` to improve the error message
```

Meaning: "this function doesn't qualify as an axum handler". It qualifies only when:

1. **every parameter** is an extractor axum can build. `Json<T>` needs `T: Deserialize`.
2. **the return type** implements `IntoResponse`. `&'static str`, `String` and `Json<T>` (with
   `T: Serialize`) do.

The compiler only sees the last link in the chain ("not a `Handler`"), so the message is vague. In
session 3 the real cause was that `Reading` didn't derive `Deserialize`.

### `#[axum::debug_handler]`

An attribute macro that checks each parameter and the return type separately and reports the real
cause. Put it directly above the **handler function** (not on the `.route(...)` line):

```rust
#[axum::debug_handler]
async fn create_readings(Json(reading): Json<Reading>) -> &'static str { ... }
```

It needs axum's `macros` feature, once:

```sh
cargo add axum -F macros
# Cargo.toml: axum = { version = "0.8.9", features = ["macros"] }
```

No runtime cost. Keep it on while developing, or remove it once the handler compiles.

---

## 4. REST: which URL for "add a reading"?

| URL | Meaning |
|---|---|
| `POST /api/sensors` | normally "create a sensor" |
| `POST /api/readings` | add a reading (sensor id in the body) |
| `POST /api/sensors/{id}/readings` | add a reading *to* sensor `{id}` (needs `Path`, stage 3c) |

For now the project uses `POST /api/sensors` (route `"/"` in `sensor_routes()`). Revisit when `Path`
arrives.

---

## 5. Testing with an `.http` / `.rest` file

`api.rest` in the project root holds requests for the VS Code REST Client extension:

```http
@host = http://localhost:3000

###
POST {{host}}/api/sensors
Content-Type: application/json

{ "sensorId": "kitchen", "value": 21.5, "unitLocation": "west wing" }
```

Ways to break it, to see axum's automatic rejections (no validation code written): remove the
`Content-Type` header, send invalid JSON, a wrong type (`"value":"hot"`), a missing field, an extra field.

What axum returns (plain text body):

| What you sent | Status |
|---|---|
| no `Content-Type: application/json` | 415 Unsupported Media Type |
| invalid JSON syntax | 400 Bad Request |
| valid JSON, wrong shape (missing field, wrong type) | 422 Unprocessable Entity |
| extra field | accepted: serde ignores it (`#[serde(deny_unknown_fields)]` would reject it) |

### Custom error responses (stage 6; `ApiError` started in session 8, see section 11)

Two ways, discussed in session 4:

1. **Small version:** wrap the extractor in `Result`, and axum hands you the rejection instead of
   answering itself:
   ```rust
   async fn create_readings(payload: Result<Json<Reading>, JsonRejection>) -> Response
   ```
   Then `match` on `Ok(Json(reading))` / `Err(rejection)`. The two branches return different types, which
   pushes you to `impl IntoResponse` / `.into_response()`.
2. **Proper version:** an `ApiError` enum with `impl IntoResponse for ApiError` (one JSON error shape
   for everything), `From` conversions so `?` works, and a custom extractor
   (`#[derive(FromRequest)]` with `rejection(ApiError)`) so handlers don't need the `Result` wrapper.

Decision: do the proper version after 3c, when there's a second error case (404 for an unknown sensor id),
so the enum has more than one variant.

---

## 6. Shared state: `AppState`, `.with_state()`, `State<T>`

axum handlers are plain functions: they can't reach a global or inject a service. Instead, you give the
router **one value** (the state), and any handler that asks for `State<T>` gets a clone of it. Because
there's one slot, everything shared goes in one struct:

```rust
// state.rs
#[derive(Clone)]
pub struct AppState {
    pub store: Arc<dyn ReadingStore>,
}
```

≈ the `providers` in Angular's `app.config.ts`; `State<AppState>` in a parameter ≈ `inject(...)`.
`AppState` does nothing itself: no logic, no locking. It carries the store to the handlers.

```
app()            builds it:  AppState::new(Arc::new(MemoryStore::default()))
                 hands it to axum:  .with_state(state)
                        │
each request     axum clones AppState  (= clones the Arc = the same MemoryStore)
                        │
handler          State(state): State<AppState>   →   state.store.count()
                                                          │
MemoryStore      locks the Mutex, reads the HashMap  ◀────┘
```

- The state must be `Clone` (cloned per request) and `Send + Sync + 'static` (shared across threads).
  Cloning is cheap because it's only an `Arc`. See [shared-state.md](shared-state.md).
- **Extractor order:** `State` (and `Path`, `Query`) first, **`Json` last**, because `Json` consumes the
  request body. `async fn create(State(state): State<AppState>, Json(r): Json<Reading>)`.
- A **type on a field only describes the slot**, it doesn't fill it. `pub store: Arc<dyn ReadingStore>`
  doesn't create an `Arc`: whoever builds the `AppState` does (`Arc::new(...)`), just as
  `store: Map<…>` in a TS interface doesn't create a `Map`.

### `Router<S>`: the error that explains it

```
error[E0308]: mismatched types
 --> src/routes.rs:21:21
   |
21 |         .with_state(state)
   |          ---------- ^^^^^ expected `()`, found `AppState`
```

`Router` is generic: **`Router<S>` = "a router whose handlers still need state of type `S`"**. Plain
`Router` means `Router<()>` (a default type parameter, like `class Router<S = void>`): "needs no state".

`health_routes()` and `sensor_routes()` returned `Router` (= `Router<()>`). `merge`/`nest` require all
pieces to agree on `S`, so the combined router was `Router<()>`, and `with_state` takes **the state the
router is missing**: `()`.

Fix: every sub-router returns `Router<AppState>`, even `health_routes()`, which doesn't use the state
(all pieces must agree). `app()` still returns plain `Router`, because `with_state` turns
`Router<AppState>` ("missing an AppState") into `Router<()>` ("complete"), and `axum::serve` only takes a
complete router.

Why: forgetting `.with_state(...)` is a **compile error**, where Angular gives a runtime
`NullInjectorError`. And `with_state` takes `self` and returns a *different type*, which a method that
changes a value in place can't do (ties back to session 3, "why `route` takes `self`").

---

## 7. Several methods on one path

```rust
.route("/", get(get_readings).post(create_readings))
```

`get(...)` returns a `MethodRouter`, and `.post(...)` is a **method** on it, not the free function
`routing::post`. So after this change the `use axum::routing::post` import is unused. (Two separate
`.route("/", …)` lines with different methods would be merged too; chaining is the usual style.)

---

## 8. What a handler can return

The return type must implement `IntoResponse`. A bare number doesn't: axum can't guess text vs JSON or
the content type.

| Return type | Body | Content-Type |
|---|---|---|
| `&'static str` / `String` | `5` | `text/plain` |
| `Json<i64>` → `Json(len)` | `5` | `application/json` |
| `Json<SomeStruct>` | `{"count":5}` | `application/json` |

For the Angular UI, `Json` is better: `HttpClient` parses it as a number, where `text/plain` needs
`responseType: 'text'`. A struct (`{"count": 5}`) is the most extensible.

**Gotcha seen in session 4:** `Json(len).to_string()` with return type `String` compiles, but returns
**text**, not JSON. `Json<T>` implements `Deref` to `T`, so `.to_string()` goes through to the `i64`, and
the `Json` wrapper does nothing. To return JSON, the return type itself must be `Json<i64>`.

### More return types (session 5)

| Return type | Response |
|---|---|
| `&'static str` / `String` | text body, `text/plain` |
| `Vec<u8>` | raw bytes, `application/octet-stream` |
| `StatusCode` | status only, empty body |
| `(StatusCode, Json<T>)` | status + JSON body (tuples implement `IntoResponse`) |
| `Json<T>` | serializes `T` with serde, `application/json` (when `T: Serialize`) |

axum doesn't serialize to JSON by default (unlike ASP.NET or NestJS). The return type says what goes on
the wire.

**E0277: `Vec<Reading>: IntoResponse` is not satisfied.** Returning `Vec<Reading>` directly. The `help:`
line ("implemented for `Vec<u8>`") is a red herring: that's raw bytes. Fix: return `Json<Vec<Reading>>`.
`Vec<T>` is `Serialize` when `T` is, so it works.

---

## 9. What should a POST return?

The **status code** says whether it worked. No `{ ok: true }` in the body: clients check
`response.status`, and Angular's `HttpClient` sends errors to the error callback.

| Response | When |
|---|---|
| **201 Created** + the created resource | Most common. The client sees what was stored, including server-added fields (ids, timestamps). |
| **201 Created**, no body | Nothing new to tell the client. |
| **204 No Content** | "Done, nothing to return." |

A body with details is mostly for **errors** (`{ "error": "...", ... }` with a 4xx/5xx), which stage 6
builds. Returning `""` sends 200 with an empty `text/plain` body: works, but not what clients expect.

Current choice: `create_reading` returns `StatusCode::CREATED`. To echo the reading as well, return
`(StatusCode::CREATED, Json(...))` with a clone made before `insert` moves it.

### `StatusCode` is a struct, not an enum

In `http/src/status.rs`:

```rust
pub struct StatusCode(NonZeroU16);     // a struct wrapping a number (the newtype pattern)
```

A `macro_rules! status_codes` macro generates one **associated constant** per code from a list like
`(201, CREATED, "Created");`, roughly `pub const CREATED: StatusCode = StatusCode(201);` (≈ C#
`public static readonly`). It looks like an enum variant because both use `::`.

- **Why not an enum?** An enum is a closed set. HTTP allows any code from 100 to 999, including custom
  ones: `StatusCode::from_u16(299)` (returns a `Result`).
- **Newtype pattern:** a one-field struct gives a plain `u16` its own type, so a random number can't be
  passed where a status code is expected.
- **`macro_rules!`** is compile-time code generation by matching tokens (simpler than `derive`).
  `println!`, `vec!`, `dbg!` are all macros. The `!` marks a macro call.

---

## 10. Path parameters and returning a 404 (session 6)

`GET /api/sensors/{id}/latest`:

```rust
.route("/{id}/latest", get(get_latest_reading))   // axum 0.8: {id}, not :id

async fn get_latest_reading(
    State(state): State<AppState>,
    Path(id): Path<String>,                       // axum::extract::Path
) -> Result<Json<Reading>, StatusCode> {
    …
}
```

- `Path(id): Path<String>` destructures like `Json(reading)`. With a single value, the name in `{id}`
  doesn't have to match the variable: values are taken in order. (With a struct, names matter.)
- `Path` doesn't read the body, so it can go anywhere in the parameter list. Only `Json` must be last.
- **Types use angle brackets:** `Json(Reading)` in a return type is a parse error ("expected `,`").
  Parentheses are value syntax (construct or destructure); generics are `Json<Reading>`.

### `Option` isn't a response, `Result` is

axum doesn't implement `IntoResponse` for `Option`: it won't guess that `None` means 404. `Result<T, E>`
is a response when both sides are:

- `Ok(Json(reading))` → **200** with JSON
- `Err(StatusCode::NOT_FOUND)` → **404**, empty body

Converting the store's `Option<Reading>`: `match` (`Some(r) => Ok(Json(r))`, `None => Err(…)`), or
`.ok_or(StatusCode::NOT_FOUND).map(Json)`. See [option-result.md](option-result.md).

An invalid id (once `SensorId` validates) → **400 Bad Request**: "your request is malformed", as opposed
to "that sensor doesn't exist". 404 would also be defensible, but hides the difference.

`StatusCode` can't carry a message, so errors had empty bodies. Session 8: the 404 now comes from
`ApiError` with a JSON body (section 11), and the 400 comes from `Path<SensorId>` itself
([newtypes.md](newtypes.md), section 8).

---

## 11. `ApiError`: your own error type as a response (session 8)

`src/errors.rs`:

```rust
#[derive(Serialize)]
struct ErrorBody { error: String }          // the JSON shape: { "error": "…" }

pub enum ApiError { SensorNotFound(SensorId) }   // what went wrong

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message): (StatusCode, String) = match self {
            ApiError::SensorNotFound(id) => (StatusCode::NOT_FOUND, format!("Sensor '{id}' not found")),
        };
        (status, Json(ErrorBody { error: message })).into_response()
    }
}
```

Handler: `-> Result<Json<Reading>, ApiError>`, and `None => Err(ApiError::SensorNotFound(sensor_id))`.

**Two types, two jobs.** `ApiError` says *what* went wrong (handlers return it, variants can carry
internal data). `ErrorBody` is *how it looks on the wire* (only `into_response` uses it, so no `pub`, no
`Deserialize`). A struct with `derive(Serialize)` instead of `serde_json::json!`, because `serde_json`
is only a dev-dependency.

**Who calls `into_response`?** Not `Err(...)`: that just wraps a value. The flow:

```
handler returns  Err(ApiError::SensorNotFound(id))   ← a plain value
axum: result.into_response()                         ← axum calls this after the handler returns
  Result's impl: Ok(v) → v.into_response(), Err(e) → e.into_response()   ← your method
  your match self → (404, Json(ErrorBody { … }))
```

axum implements `IntoResponse` for `Result<T, E>` when both `T` and `E` do. It never looks inside
`ApiError`; the status and message are decided in your `match`. ≈ an ASP.NET exception filter, except
the mapping lives on the type.

**`match self`** checks which variant `self` is and runs that arm. An arm is an inline branch (like a
`case`), not a closure: it can use the surrounding variables and `return`, and its value becomes the
`match`'s value. With a data-carrying variant, the pattern must bind the data
(`SensorNotFound(id)`), or it's E0532. `match self` on an owned `self` moves `id` out.

**Errors hit on the way:**
- **E0308** "expected `&str`, found `String`" on the `format!` arm: the expectation came from the
  annotation `(StatusCode, &str)` on the `let`, not from that line. With E0308, look for what
  *declared* the expected type. A `&str` can't point at `format!`'s result anyway: it's a temporary
  dropped at the end of the arm. Fix: `(StatusCode, String)` and move `message` into `ErrorBody`.
- **E0277** "`SensorId` doesn't implement `Display`" for `{}`: implement `Display`
  ([traits.md](traits.md), section 6).
- `format!("{}", &id)`: the `&` isn't needed; format macros borrow their arguments.

Still plain text at the end of session 8: axum's own rejections (invalid id in the URL → 400, bad JSON
body → 415/400/422). The `Path` one is fixed in section 12.

---

## 12. Custom rejections: the `ApiPath` extractor (session 9)

**The problem.** `ApiError` covers errors the handler decides (404). But `Path` and `Json` fail
*before* the handler runs: axum sends its own plain-text rejection (400 / 422) and the handler is never
called. To get `{ "error": "…" }` there too, the extractor itself must produce `ApiError`.

**Step 1: convert the rejection.** Each extractor has a rejection type (`PathRejection`,
`JsonRejection`) with `.status()` and `.body_text()`. A variant holds it, and `From` builds the variant
([traits.md](traits.md), section 10):

```rust
pub enum ApiError {
    SensorNotFound(SensorId),
    PathRejected(PathRejection),
}
// into_response:
Self::PathRejected(rejection) => (rejection.status(), rejection.body_text()),
```

`status()` rather than a fixed 400: a route/type mismatch is a server bug and axum reports it as 500.

**Step 2: wrap the extractor** (`src/extractors.rs`, needs axum's `macros` feature):

```rust
#[derive(FromRequestParts)]
#[from_request(via(Path), rejection(ApiError))]
pub struct ApiPath<T>(pub T);
```

"Extract via `Path`; on failure, `ApiError::from(rejection)`." The derive writes the extractor. In the
handler: `ApiPath(sensor_id): ApiPath<SensorId>`. Both the struct and its field are `pub`, because the
handler destructures it in another module.

**Parts vs body.** axum splits a request into **parts** (method, URL, headers) and the **body**.

| Trait | Reads | Examples | Derive |
|---|---|---|---|
| `FromRequestParts` | parts, any number of times | `Path`, `Query`, `State` | `#[derive(FromRequestParts)]` |
| `FromRequest` | the body, once | `Json` | `#[derive(FromRequest)]` |

That's why a body extractor must be the **last** handler parameter, and why the `Json` wrapper will use
`FromRequest`.
