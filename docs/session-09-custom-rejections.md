# Session 9: `From<PathRejection>` and the `ApiPath` extractor (2026-12-14)

Stage 6 continued, a short session. An invalid id in the URL now returns a 400 with the JSON error body
(`{ "error": "…" }`) instead of axum's plain text. Two pieces: `impl From<PathRejection> for ApiError`,
and our own extractor `ApiPath<T>` that wraps `Path<T>` and uses `ApiError` as its rejection.

Most explanations live in topic notes:
[axum-handlers.md](axum-handlers.md) (section 12), [traits.md](traits.md) (section 10).

**Decisions:**
- The order of the plan changed: build the `Path` extractor first (to see the result), then `Json`.
- Extractors live in `src/extractors.rs`, top level like `errors.rs`.
- `ApiError::PathRejected` holds the `PathRejection` itself, not a copied status and message.

The questions I asked, and the answers.

---

## 1. What do I return in the `PathRejected` arm of `into_response`?

Not a new error. Every arm of the `match` must produce the type annotated on the `let`,
`(StatusCode, String)`. The `SensorNotFound` arm builds both parts itself; the rejection already has
both:

```rust
Self::PathRejected(rejection) => (rejection.status(), rejection.body_text()),
```

`body_text()` returns an owned `String`, which is what the tuple needs. The lines after the `match` are
unchanged: they wrap the message in `ErrorBody` and send JSON. Status and wording come from axum, the
shape is ours.

Inside `impl … for ApiError`, `Self::PathRejected` and `ApiError::PathRejected` mean the same thing.

`status()` vs a hard-coded `StatusCode::BAD_REQUEST`: most path rejections are the client's fault
(400), but not all. If the route's `{id}` doesn't match the handler's `Path` type, that's a server bug,
and axum reports it as 500. `status()` keeps those right.

---

## 2. What are we trying to achieve? What's the end goal?

**Every error response has the same JSON shape**, whatever caused it:

| Request | Status | Body before this session |
|---|---|---|
| `GET /api/sensors/nope/latest` (unknown sensor) | 404 | `{ "error": "Sensor 'nope' not found" }` (JSON) |
| `GET /api/sensors/Bad!Id/latest` (invalid id) | 400 | `Invalid URL: …` (plain text) |
| `POST /api/sensors` with `"sensorId": ""` | 422 | `Failed to deserialize the JSON body…` (plain text) |

Why: it's the contract for the Angular UI. With one shape, an `HttpInterceptor` can always read
`err.error.error`; with mixed shapes it has to check whether the body is JSON or text every time.

Why it takes several steps: the 404 is decided in **our handler**, so it can return `ApiError`. The 400
and 422 come from axum's `Path` and `Json` **extractors**, which run *before* the handler. When they
fail, axum sends its own response and the handler is never called, so the handler can't catch it. We
need a hook between "the extractor failed" and "send the response":

1. `From<PathRejection> for ApiError`: how to turn axum's failure into our error. On its own it does
   nothing; nothing calls it yet.
2. A custom extractor that wraps `Path` and uses that `From`. Use it in place of `Path`, and the 400 is
   JSON.
3. The same for `Json` (the 422).

≈ an Angular interceptor on a layer you don't own, mapping framework errors to the app's error model.
→ [traits.md](traits.md), section 10 for `From`.

---

## 3. The extractor: `ApiPath<T>`

```rust
#[derive(FromRequestParts)]
#[from_request(via(Path), rejection(ApiError))]
pub struct ApiPath<T>(pub T);
```

"Extract via `Path`; if that fails, convert the rejection into `ApiError` with `From`." The derive
generates the extractor; no logic of our own. It's a generic tuple struct, like `Path<T>` itself.

- `FromRequestParts`, not `FromRequest`: `Path` only reads the request's parts (URL, headers), which
  can be read many times. `Json` reads the body, which can be read once: that's `FromRequest`, and why
  `Json` must be the last handler parameter.
- `pub T`: the handler destructures `ApiPath(sensor_id)` in another module, so the field must be
  visible there too, not just the struct.

Handler: `ApiPath(sensor_id): ApiPath<SensorId>` in place of `Path(sensor_id): Path<SensorId>`.
→ [axum-handlers.md](axum-handlers.md), section 12.

---

## 4. So `rejection(ApiError)` → `From` → the match arm? Seems convoluted.

Yes, that's the chain, but it runs at two separate moments. `From` doesn't call the match arm.

What the derive writes (roughly; `cargo expand` shows the real code):

```rust
impl<T, S> FromRequestParts<S> for ApiPath<T> /* where Path<T>: FromRequestParts<S> … */ {
    type Rejection = ApiError;                                  // ← rejection(ApiError)
    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        match Path::<T>::from_request_parts(parts, state).await {   // ← via(Path)
            Ok(Path(value)) => Ok(ApiPath(value)),
            Err(rejection) => Err(ApiError::from(rejection)),        // ← your From
        }
    }
}
```

At runtime, for `GET /api/sensors/!livingroom/latest`:

1. axum runs `ApiPath`'s extractor, which runs `Path`, which fails with a `PathRejection`.
2. **Conversion:** `ApiError::from(rejection)` gives `ApiError::PathRejected(rejection)`. It's a
   plain value; nothing is sent yet.
3. Extraction failed, so the handler isn't called. axum takes the `Err(ApiError)` value and calls
   `into_response()` on it. A rejection type must be `IntoResponse` for this reason.
4. **Rendering:** your `match self` arm gives `(400, message)`, which becomes JSON.

Why it's split: each piece does one job. The derive does the plumbing. `From` turns *any* error into
an `ApiError` value. `into_response` is the *one* place that decides what an error looks like on the
wire. It's the same flow as `SensorNotFound`: the handler returns the value and axum renders it later.

It pays off as more errors are added. For `Json` you add a variant, a match arm, a `From`, and a
three-line struct. Step 4 (`?` in handlers) reuses the same `From` impls. ≈ ASP.NET: throw typed
exceptions anywhere, and one exception filter maps them to responses.

---

## Code at the end of the session

`src/extractors.rs` (new, `mod extractors;` in `main.rs`):

```rust
use axum::extract::{FromRequestParts, Path};
use crate::errors::ApiError;

#[derive(FromRequestParts)]
#[from_request(via(Path), rejection(ApiError))]
pub struct ApiPath<T>(pub T);
```

`src/errors.rs`:

```rust
pub enum ApiError {
    SensorNotFound(SensorId),
    PathRejected(PathRejection),
}
// in into_response:
Self::PathRejected(rejection) => (StatusCode::BAD_REQUEST, rejection.body_text()),

impl From<PathRejection> for ApiError {
    fn from(value: PathRejection) -> Self {
        ApiError::PathRejected(value)
    }
}
```

`routes/sensors.rs`: `ApiPath(sensor_id): ApiPath<SensorId>`; the `Path` import is gone.
`api.rest`: the last request uses `!livingroom` to trigger the 400.

Review:
- Compiles with no warnings, clippy clean.
- The two nits from session 8 are fixed (inline `{id}`, `///` on `SensorId`).
- Status is hard-coded to `BAD_REQUEST`; `rejection.status()` would keep axum's 500 for server-side
  path errors (see question 1). Small; your call.
- Nit: `ApiError::PathRejected(value)` in `from` could be `Self::PathRejected(value)`, like the
  `match` arms.
