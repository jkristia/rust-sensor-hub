# Session 5: borrowing, filling the store, and listing readings (2026-12-09/10)

Rest of stage 3b: the store gets `insert` and `all`, `POST /api/sensors` stores the reading and returns
201, and `GET /api/sensors` returns the list as JSON. Along the way: getters and borrows, why the map key
needs a clone, `let mut guard`, the first iterator, and what a handler can return.

Most explanations live in topic notes:
[ownership-borrowing.md](ownership-borrowing.md) (new), [iterators.md](iterators.md) (new),
[shared-state.md](shared-state.md) (section 8), [axum-handlers.md](axum-handlers.md) (section 8
extended, section 9) and [visibility.md](visibility.md) (section 3).

**Design decision:** the store keeps the **latest reading per sensor** (`HashMap<String, Reading>`
keyed by `sensor_id`). Posting `kitchen` twice replaces the first. History comes with SQLite (stage 7).
Posting is one reading per request.

The questions I asked, and the answers.

---

## 1. `sensor_id` is private: make it `pub`, or a getter for each field?

Both are idiomatic. `pub` fields suit plain data types. A getter keeps invariants and the `new`
constructor. Getter convention: `fn sensor_id(&self) -> &str`, no `get_` prefix, only for fields you
need. **Chosen: getter.** → [visibility.md](visibility.md), section 3.

---

## 2. Why not always return a `String` from `sensor_id()`, since I clone it anyway?

Because most callers only read it (print, compare, look up), and those would all pay for an allocation.
`&str` lets the caller decide, and makes the copy visible where it happens. `as_` / `to_` / `into_`
naming tells you the cost. → [ownership-borrowing.md](ownership-borrowing.md), section 2.

---

## 3. So I only need to clone because I assign it to a local?

No, a local `&str` is fine. The clone is needed because the **map owns its keys**: `insert` wants a
`String`, and the borrow points into the reading that's being moved into the map (E0308 + E0505).
Reading → borrow. Storing → own it.
→ [ownership-borrowing.md](ownership-borrowing.md), section 3.

---

## 4. What's the right comment for the getter? "Returns a borrowed property"?

Close: Rust calls it a **field** (no properties). Use a `///` doc comment. Hidden in the signature:
lifetime elision (`&'a self -> &'a str`) and deref coercion (`&String` → `&str`).

"Only valid while the Reading is alive"? → the `&str` points into the `Reading`'s heap buffer, and the
compiler won't let it outlive (or survive a move of) the `Reading` (E0597).

"So, old school, it returns a pointer, not a copy?" Yes: a pointer + length, read-only, with a checked
lifetime. → [ownership-borrowing.md](ownership-borrowing.md), section 1.

---

## 5. `unwrap` is discouraged? How do I get to the HashMap?

`lock()` → `LockResult` → `unwrap()` → `MutexGuard`, which derefs to the `HashMap`. The "discouraged"
text is the std **documentation** shown on hover, not a warning. For locks `unwrap()` is accepted;
`expect("readings lock poisoned")` is the idiomatic version. → [shared-state.md](shared-state.md),
section 8.

---

## 6. E0596: "cannot borrow `guard` as mutable". Because I modify the HashMap?

Yes. `insert` needs `&mut HashMap`, which goes through `DerefMut` and needs `let mut guard`. The `mut`
is on the local guard, not on the store (`&self` stays: interior mutability).
→ [shared-state.md](shared-state.md), section 8.

---

## 7. "method `sensor_id` is never used", but I use it

It was called from `insert`, which nothing called yet. Dead code spreads: unreachable code makes what it
uses unreachable too. `pub` doesn't help in a binary crate. → [visibility.md](visibility.md), section 3.

---

## 8. What should `create_reading` return? A struct with `ok: bool`?

No: the HTTP status says it. Common: **201 Created** (with or without the created resource), or 204.
Bodies with details are for errors (stage 6). **Chosen: `StatusCode::CREATED`.** Returning the reading
too would need a clone, because `insert` moved it. → [axum-handlers.md](axum-handlers.md), section 9.

---

## 9. So `StatusCode` is a macro, not an enum?

Neither: a **struct** wrapping a `NonZeroU16` (newtype pattern), with one associated constant per code.
The `macro_rules!` only generates those constants. Not an enum because HTTP codes are an open set
(100–999). → [axum-handlers.md](axum-handlers.md), section 9.

---

## 10. E0599: "`Cloned<…>` is not an iterator"

`Cloned` is only an `Iterator` if the items are `Clone`, and `Reading` wasn't. No `Iterator` → no
`collect`. Fix: `#[derive(Clone)]` on `Reading`. Lesson: when a type "should" implement a trait but
doesn't, look for a conditional impl. → [iterators.md](iterators.md), section 2.

---

## 11. E0277: `Vec<Reading>: IntoResponse` is not satisfied

axum doesn't pick JSON for you. `Vec<u8>` (in the help line) is raw bytes, a red herring. Return
`Json<Vec<Reading>>`. → [axum-handlers.md](axum-handlers.md), section 8.

---

## 12. Am I cloning the readings twice (store, then JSON)?

No. One clone in `all()`. `Json(...)` **moves** the `Vec` (24 bytes: ptr, len, capacity), and
serialization only borrows. Deep copies only happen where you write `.clone()` / `.cloned()` /
`.to_string()`. → [ownership-borrowing.md](ownership-borrowing.md), section 4.

---

## Code at the end of the session

```rust
// storage_trait.rs
pub trait ReadingStore: Send + Sync {
    fn count(&self) -> i64;            // kept, unused for now (warning)
    fn insert(&self, sensor: Reading);
    fn all(&self) -> Vec<Reading>;
}

// memory.rs
fn insert(&self, sensor: Reading) {
    let id = sensor.sensor_id().to_string();   // owned key, made before the move
    let result = self.readings.lock();
    let mut map = result.unwrap();
    map.insert(id, sensor);
}
fn all(&self) -> Vec<Reading> {
    let result = self.readings.lock();
    let map = result.unwrap();
    map.values().cloned().collect()
}

// sensors.rs
async fn create_reading(State(state): State<AppState>, Json(reading): Json<Reading>) -> StatusCode {
    state.store.insert(reading);
    StatusCode::CREATED
}
async fn get_all_readings(State(state): State<AppState>) -> Json<Vec<Reading>> {
    Json(state.store.all())
}
```

Review: idiomatic. Key made before the move, lock scoped to the method, clone only at the boundary.
Possible polish: `expect("…")` instead of `unwrap()` on the locks.
