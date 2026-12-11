# Session 6: `Option`, `Result`, and the `SensorId` newtype (2026-12-10)

Stage 3c: `GET /api/sensors/{id}/latest` returns one sensor's latest reading, or 404. Then a design
change: the sensor id becomes its own type, `SensorId`, so it can be validated in one place. This
commit has the type and the plumbing, **without the validation rules yet**.

Most explanations live in topic notes:
[option-result.md](option-result.md) (new), [newtypes.md](newtypes.md) (new),
[traits.md](traits.md) (sections 6–7), [serde.md](serde.md) (section 5),
[ownership-borrowing.md](ownership-borrowing.md) (section 5) and
[axum-handlers.md](axum-handlers.md) (section 10).

**Design decisions:**
- Sensor ids are **client-chosen, validated slugs** (`kitchen`, `cpu-temp`). Server-assigned ids come
  later, for readings (SQLite, stage 7).
- "Parse, don't validate": a `SensorId` newtype whose constructor returns a `Result`. Holding one proves
  the id is valid.
- `Reading::new` takes a `SensorId` (already validated) instead of a `&str`, so it can't fail.
- An invalid id in the URL → **400**, an unknown sensor → **404**.
- Done along the way: `count()` deleted from the trait; the dummy `GET /latest` route removed.

The questions I asked, and the answers.

---

## 1. Can `get` return the pointer from `map.get(id)`, or do I need a clone?

A clone. The reference is borrowed **through the lock guard**, a local. When `get` returns, the lock is
released, and another request could replace or move that reading. Rust refuses (E0515).
`map.get(id).cloned()` gives an owned `Option<Reading>`.
→ [ownership-borrowing.md](ownership-borrowing.md), section 5.

---

## 2. `clone()` vs `cloned()`? And does it work when it's `None`?

On an `Option<&Reading>`, `.clone()` copies the **pointer** (still `Option<&Reading>`), `.cloned()`
clones **what it points to** (`Option<Reading>`). `-ed` = "do it to the contents". `None` stays `None`,
nothing is cloned. → [option-result.md](option-result.md), section 7.

---

## 3. How do I add the `{id}` route and return a reading or a status code?

`Path(id): Path<String>` extractor, return `Result<Json<Reading>, StatusCode>`: `Ok` → 200 + JSON,
`Err(NOT_FOUND)` → 404. `Option` isn't `IntoResponse` (axum won't guess that `None` means 404).
`Json(Reading)` in a type is a parse error: types use `<>`.
→ [axum-handlers.md](axum-handlers.md), section 10.

---

## 4. Instead of `match`, can I use a normal `if`?

`is_none()` + `unwrap()` works but isn't idiomatic: Rust doesn't narrow types after a check.
`if let Some(x) = opt { … }` unpacks in a block. `let Some(x) = opt else { return … };` is a guard
clause. → [option-result.md](option-result.md), sections 2, 4 and 5.

---

## 5. `let … else` looks like Swift's `guard`. Which one is the "correct" Rust way?

It was modeled on Swift's `guard let`. All are idiomatic: a method chain for short conversions,
`let … else` for early exits, `match` when you need the error or both branches do work.
→ [option-result.md](option-result.md), section 6.

---

## 6. With `match`, how does it know it's the return value without `return`?

`match` is an expression (like a C# switch expression), and a block's value is its last expression
without `;`. A `;` after the `match` makes it return `()` (E0308).
→ [option-result.md](option-result.md), section 3.

---

## 7. The id should be assigned, or at least validated on insert

Sensors identify themselves (a Pico posts as `kitchen`), so: **validated slug** for sensors, assigned
ids for readings later. Rust way: a newtype, "parse, don't validate".
→ [newtypes.md](newtypes.md), section 1.

---

## 8. Clippy: "implementation of inherent method `to_string`… implement `Display` instead"

Not an error, and Rust has no overriding. `to_string()` normally comes from `Display` via a blanket
impl. Implement `Display` and you get `to_string()` and `{}` formatting together.
→ [traits.md](traits.md), section 6.

---

## 9. I wanted an `id()` getter, but `sensor_id().id()` looks wrong

Convention: `as_str()`. And newtypes are usually tuple structs (`SensorId(String)`, `self.0`). More
important: pass the `SensorId` around, so you rarely need the string at all.
→ [newtypes.md](newtypes.md), sections 2 and 3.

---

## 10. With `SensorId` as the map key, do I need a clone in `insert`?

Yes, but it was already there: `.to_string()` was the clone. The map owns its key, the reading owns its
own id: two owners, two copies. → [newtypes.md](newtypes.md), section 4.

---

## 11. E0599: `insert` exists, but "doesn't satisfy `SensorId: Eq` or `SensorId: Hash`"

A conditional impl: `HashMap`'s methods need `K: Eq + Hash`. `Hash` picks the bucket, `Eq` confirms
the match (≈ `GetHashCode` + `Equals`). Fix: `#[derive(PartialEq, Eq, Hash)]`.
→ [traits.md](traits.md), section 7.

---

## 12. Now JSON (de)serialization fails in `create_reading`

A struct with a named field is a JSON object: serde expected `{"sensorId": {"id": "kitchen"}}`.
A tuple struct serializes as just its inner value. Catch: a derived `Deserialize` skips `new`, so
validation needs `#[serde(try_from = "String")]`. → [serde.md](serde.md), section 5.

---

## 13. E0063 "missing structure fields: `0`" / E0560

`SensorId { id }` is named-field syntax; a tuple struct is built with `SensorId(id)`. Its field is
named by position, `0`. `Json`, `Path` and `State` are tuple structs too.
→ [newtypes.md](newtypes.md), section 2.

---

## 14. `if sensor_id.is_err() { // now what }`

Checking doesn't unpack: `sensor_id` is still a `Result`. Guard style:

```rust
let Ok(sensor_id) = SensorId::new(&id) else {
    return Err(StatusCode::BAD_REQUEST);
};
```

→ [option-result.md](option-result.md), section 5.

---

## 15. So `let Ok(..) = value` is "try", when it's a `Result` with a value?

Yes: "try to match this shape". `Ok` → bind the value; `Err` → the `else` runs. That's why the `else`
is required. → [option-result.md](option-result.md), section 5.

---

## 16. How do I get to the error string in the `else` block?

You can't, the `else` has no binding. Use `match` with `Ok(v) => v` and `Err(e) => { …; return … }`.
`return` has type `!`, so it fits any arm. → [option-result.md](option-result.md), section 3.

---

## 17. Does `Reading::new` need to return a `Result` too?

Not necessarily. Chosen: `Reading::new` takes a `SensorId`, which is already validated, so it can't
fail. The caller (`health()`) deals with creating the id.
→ [newtypes.md](newtypes.md), section 5.

"So once a `Reading` is deserialized, its id is valid (or deserialization failed)?" Yes, once
`try_from` is in place (B4). Until then, the derived `Deserialize` still bypasses `new`.

---

## 18. E0308: "`else` clause of `let...else` does not diverge" in `health()`

Missing `return`: `Err(...)` alone is just the block's value. Then `health()` must return a `Result`
(chosen), or use `expect` on the literal. → [option-result.md](option-result.md), section 5.

---

## Code at the end of the session

```rust
// models/sensor_id.rs
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SensorId(String);

impl SensorId {
    pub fn new(sensor_id: &str) -> Result<SensorId, String> {
        let id = sensor_id.to_string();
        // validate id (next step)
        Ok(SensorId(id))
    }
}

// models/reading.rs
pub fn new(sensor: &SensorId, value: f64) -> Self { /* sensor_id: sensor.clone() */ }
pub fn sensor_id(&self) -> &SensorId { &self.sensor_id }

// storage_trait.rs
pub trait ReadingStore: Send + Sync {
    fn insert(&self, sensor: Reading);
    fn all(&self) -> Vec<Reading>;
    fn get(&self, id: &SensorId) -> Option<Reading>;
}

// memory.rs: readings: Mutex<HashMap<SensorId, Reading>>
fn get(&self, id: &SensorId) -> Option<Reading> {
    let result = self.readings.lock();
    let map = result.unwrap();
    let reading = map.get(id);
    reading.cloned()
}

// routes/sensors.rs
.route("/{id}/latest", get(get_latest_reading))

async fn get_latest_reading(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Reading>, StatusCode> {
    let sensor_id = match SensorId::new(&id) {
        Ok(_id) => _id,
        Err(e) => {
            println!("invalid sensor id: {e}");
            return Err(StatusCode::BAD_REQUEST);
        }
    };
    let reading = state.store.get(&sensor_id);
    match reading {
        Some(r) => Ok(Json(r)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

// routes/health.rs
async fn health() -> Result<Json<Reading>, StatusCode> {
    let Ok(id) = SensorId::new("yes i am alive") else {
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    };
    let result: Reading = Reading::new(&id, 1.234);
    Ok(Json(result))
}
```

Review:
- `Ok(_id) => _id`: a leading `_` means "intentionally unused", but it is used. Give it a plain name
  (`Ok(valid) => valid`).
- `Reading::new(&SensorId)` + `.clone()` works. More idiomatic for a value you store: take it owned,
  `new(sensor_id: SensorId, …)`, and move it in.
- `"yes i am alive"` will fail once the rules are in (spaces) → `/health` returns 500. Use `"health"`.
- Still open: `expect("readings lock poisoned")` instead of `unwrap()` on the locks.
