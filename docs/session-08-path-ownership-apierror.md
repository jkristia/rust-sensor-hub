# Session 8: `Path<SensorId>`, passing by value, and the first `ApiError` (2026-12-13)

Stage 6 continued: the URL id is validated by the `Path` extractor, `Reading::new` takes an owned
`SensorId`, and the first custom error type, `ApiError`, turns "sensor not found" into a 404 with a
JSON body.

Most explanations live in topic notes:
[enums.md](enums.md) (new), [ownership-borrowing.md](ownership-borrowing.md) (section 6),
[axum-handlers.md](axum-handlers.md) (section 11), [traits.md](traits.md) (sections 6, 8 and 9),
[newtypes.md](newtypes.md) (sections 5 and 8).

**Decisions:**
- An invalid id in the URL → **400** from axum's `Path` rejection (plain text for now).
- Error responses have one JSON shape: `{ "error": "…" }` (`ErrorBody`).
- `ApiError` lives in `src/errors.rs`, at the top level, because it's for the whole crate.
- `SensorNotFound` carries the `SensorId` (not `Option<SensorId>`): wherever it's returned, the id is
  known.

The questions I asked, and the answers.

---

## 1. What does `Path<SensorId>` change?

`Path` deserializes URL segments with serde, like `Json` does the body. `SensorId` has
`#[serde(try_from = "String")]`, so `Path<SensorId>` runs `SensorId::new`. The hand-written
`match SensorId::new(&id)` is gone; an invalid id gets a 400 before the handler runs.
→ [newtypes.md](newtypes.md), section 8.

---

## 2. By changing `&SensorId` to `SensorId`, am I saying I'll keep the value?

Close: by value means "give it to me, I take ownership". Keeping it is the usual reason, but the
function could also consume or drop it. The caller can't use it afterwards (E0382). `&T` = "I'll look",
`&mut T` = "I'll change it and give it back". `Copy` types like `f64` are the exception: just copied.

Rule: only reads → `&T`; stores → `T`, and the caller clones only if it still needs a copy.
→ [ownership-borrowing.md](ownership-borrowing.md), section 6.

---

## 3. Does passing by value copy the whole struct, or is it a reference?

Neither. A move copies the struct's **own bytes** (24 for a `String`: ptr, len, cap) and makes the old
variable unusable. The heap data isn't touched. So the cost is the size of the struct itself; only big
inline data (large arrays) is expensive, and `Box` fixes that. A clone is the deep copy.
→ [ownership-borrowing.md](ownership-borrowing.md), section 6.

---

## 4. "A small `#[derive(Serialize)]` struct for the body": what does that mean?

The JSON the client gets on an error, `{ "error": "sensor not found" }`. `Json<T>` needs
`T: Serialize`, so define a struct whose JSON is that shape: `struct ErrorBody { error: String }`.
`ApiError` = what went wrong; `ErrorBody` = how it looks on the wire. A struct rather than
`serde_json::json!`, because `serde_json` is only a dev-dependency.

---

## 5. How is `into_response` used? How does axum know my custom string?

axum doesn't know it. Every handler return type must implement `IntoResponse`; axum calls
`.into_response()` on it. For `Result<T, E>`, axum's impl calls `T`'s on `Ok` and `E`'s on `Err`. So
returning `Err(ApiError::SensorNotFound(id))` ends up in **your** method, and your `match` picks the
status and message. Body: `match self` → `(status, message)`, then
`(status, Json(ErrorBody { … })).into_response()`, because that tuple already implements the trait.
→ [axum-handlers.md](axum-handlers.md), section 11.

---

## 6. So `Err(...)` calls `into_response`, and `match self` calls a callback?

No calls in either place. `Err(...)` only wraps a value; the handler returns it, and axum calls
`into_response` later. `match self` checks which variant `self` is and runs that arm. The arm is the
code that runs for that variant, but it's an inline branch (like a `case`), not a function: it can use
the surrounding variables, `return`, and its value is the `match`'s value.

---

## 7. Can the variant carry the id? `SensorNotFound(Option<SensorId>)`

Yes, variants carry data. But the id is always known where the error is returned, so
`SensorNotFound(SensorId)` is simpler. (With `Option`, the arms would be `SensorNotFound(Some(id))`
and `SensorNotFound(None)`: patterns nest.) Changes in `into_response`: the pattern binds the data
(`SensorNotFound(id)`, otherwise E0532), the message becomes a `String` (from `format!`), and
`SensorId` needs `Display`. → [enums.md](enums.md).

---

## 8. E0308: expected `&str`, found `String`

The `format!` arm returns a `String`, but the `let` was annotated `(StatusCode, &str)`. The `^^^` points
at the value that broke the promise; the promise was made on the line above. With E0308, look for what
**declared** the expected type. And a `&str` couldn't point at the formatted string anyway: it's a
temporary, dropped at the end of the arm. Fix: `(StatusCode, String)`, and move `message` into
`ErrorBody` (no `.to_string()`).

---

## 9. E0277: `SensorId` doesn't implement `Display`

`{}` means "format with `Display`". `Debug` can be derived; `Display` can't, because only you know how
the type should look to a user. Implemented in `sensor_id.rs` (`write!(f, "{}", self.0)`), which also
gives `.to_string()`. → [traits.md](traits.md), section 6.

---

## 10. One `impl` block per trait? Can one block call a method in another?

Yes to both. Each trait's methods go in that trait's `impl` block; your own methods in
`impl SensorId`. The blocks aren't scopes: all methods belong to the type, so any block can call any
other (`try_from` calls `new`). What limits access from other modules is `pub` and having the trait in
scope. → [traits.md](traits.md), section 8.

---

## Code at the end of the session

`src/errors.rs`:

```rust
#[derive(Serialize)]
struct ErrorBody { error: String }

pub enum ApiError { SensorNotFound(SensorId) }

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message): (StatusCode, String) = match self {
            ApiError::SensorNotFound(id) => (StatusCode::NOT_FOUND, format!("Sensor '{}' not found", id)),
        };
        let body = ErrorBody { error: message };
        (status, Json(body)).into_response()
    }
}
```

`routes/sensors.rs`: `Path(sensor_id): Path<SensorId>`, returns `Result<Json<Reading>, ApiError>`,
`None => Err(ApiError::SensorNotFound(sensor_id))`. `models/reading.rs`:
`Reading::new(sensor_id: SensorId, value: f64)`. `models/sensor_id.rs`: `impl fmt::Display`.

Review:
- Compiles without warnings. The 404 now has a JSON body with the id in it.
- `sensor_id` moves into the error after `get(&sensor_id)` has finished with its borrow, so no clone.
- Nit: `format!("Sensor '{id}' not found")` (inline arg) is what clippy prefers.
- Nit: the tuple-struct comment in `sensor_id.rs` could be a `///` doc comment, so it shows on hover.
