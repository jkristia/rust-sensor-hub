# Newtypes: `SensorId` and "parse, don't validate"

A topic note, added to as more questions come up. First written in session 6 (2026-12-10), when the
`SensorId` type was added. (`StatusCode` as a newtype came up in session 5: see
[axum-handlers.md](axum-handlers.md), section 9.)

---

## 1. Why a type for an id?

The sensor id was a plain `String`: `"living room!"` was accepted, and would need percent-encoding in
URLs. Design decision in session 6:

| Thing | Who knows the id? | Choice |
|---|---|---|
| **Sensor** | the device (a Pico configured as `kitchen`) | client-chosen, **validated slug** |
| **Reading** | nobody until it's stored | server-assigned (SQLite autoincrement, stage 7) |

Server-assigned sensor ids would mean registering every device first and remembering the id.
Readable slugs are common: MQTT topics, Prometheus labels, Home Assistant entity ids.

### Parse, don't validate

The TS/C# habit: check the string in the handler, then keep passing a `string` around. Nothing stops
another code path from skipping the check.

The Rust habit: a **newtype** with a private field, and a constructor that checks the rules:

```rust
pub struct SensorId(String);   // private field: the only way in is through `new`

impl SensorId {
    pub fn new(sensor_id: &str) -> Result<SensorId, String> { … }
}
```

**Holding a `SensorId` proves the id is valid.** Check once, at the boundary, and the type carries the
guarantee everywhere else: in `Reading`, as the map key, in `get(&self, id: &SensorId)`.

---

## 2. Tuple structs

```rust
pub struct SensorId(String);   // fields have positions, not names
```

| | Named fields | Tuple struct |
|---|---|---|
| Declare | `struct SensorId { id: String }` | `struct SensorId(String);` |
| Construct | `SensorId { id: s }` | `SensorId(s)` |
| Access | `x.id` | `x.0` |
| Destructure | `let SensorId { id } = x;` | `let SensorId(s) = x;` |

Building one with the wrong syntax (`SensorId { id }` on a tuple struct) gives two diagnostics for the
same line:

- **E0560**, "struct has no field named `id`", with the hint *"is a tuple struct, use the appropriate
  syntax: `SensorId(/* String */)`"*.
- **E0063** (rust-analyzer), "missing structure fields: `0`": the field's name is its position.

**You've been using tuple structs all along:** `pub struct Json<T>(pub T);`. `Json(reading)` in a
parameter destructures one, `Json(r)` in a match arm constructs one, and `.map(Json)` works because a
tuple struct's name is also a function (`fn(T) -> Json<T>`). `Path(id)` and `State(state)` are the same.

---

## 3. Getting the string out: `as_str()`, and rarely

`reading.sensor_id().id()` stutters. The convention for a string newtype is `as_str(&self) -> &str`
(like `String::as_str()`): "as a string slice", a cheap borrow (the `as_` prefix, see
[ownership-borrowing.md](ownership-borrowing.md), section 2).

More important: **pass the `SensorId` around, not the string.** `Reading::sensor_id()` returns
`&SensorId`, the map is `HashMap<SensorId, Reading>`, the lookup takes `&SensorId`. The raw `&str` only
appears at the edges (validation, printing, serde).

For printing, implement `Display`, not a method called `to_string`
([traits.md](traits.md), section 6).

---

## 4. As a `HashMap` key

`HashMap` methods only exist when the key is `Eq + Hash`, so `SensorId` derives
`PartialEq, Eq, Hash` ([traits.md](traits.md), section 7).

Inserting still needs a clone of the key: the map owns its key, and the `Reading` owns its own
`sensor_id`. Two owners, two copies. Same rule as before (session 5), now written as `.clone()` instead
of `.to_string()`:

```rust
let id = sensor.sensor_id().clone();   // owned key, made before the move
map.insert(id, sensor);
```

If cloning ever mattered, `SensorId` could wrap an `Arc<str>`, so `clone()` only bumps a counter. Only
`sensor_id.rs` would change, because the field is private.

---

## 5. `Reading::new` takes a `SensorId`, not a `&str`

Option 1: `Reading::new(sensor: &str, …) -> Result<Reading, String>`, with `SensorId::new(sensor)?`
inside. Every caller then handles a failure.

Option 2 (chosen): `Reading::new` takes a `SensorId`. It asks for an id that has **already been
validated**, so it can't fail. Validation happens once, where a string first becomes a `SensorId`.

`health()` is the only caller. It currently returns `Result<Json<Reading>, StatusCode>` and maps an
invalid id to 500. The alternative is `SensorId::new("health").expect("literal id is valid")`: a
hard-coded literal that fails is a bug in your code, so a panic is fine.

Idiomatic polish (done in session 8): a value you **store** is taken owned,
`new(sensor_id: SensorId, …)`, and moved into the field (field shorthand `sensor_id,`), instead of
`&SensorId` + `.clone()`. The caller decides whether to clone. `health()` passes its id by value,
because it doesn't use it afterwards. → [ownership-borrowing.md](ownership-borrowing.md), section 6.

---

## 6. serde and the newtype

What JSON a newtype gives, and how to make deserialization go through validation:
[serde.md](serde.md), section 5.

---

## 7. The rules (session 7)

`A-Z`, `a-z`, `0-9`, `-`, `_`; 1 to `SensorId::MAX_LEN` (50) characters. Uppercase is allowed, so
`Kitchen` and `kitchen` are different sensors.

```rust
impl SensorId {
    pub const MAX_LEN: usize = 50;   // associated const
    pub fn new(sensor_id: &str) -> Result<SensorId, String> {
        // one early `return Err(...)` per rule, checked on the &str
        // chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        // allocate only at the end: Ok(SensorId(sensor_id.to_string()))
    }
}
```

Deserializing goes through the same rules with `TryFrom<String>` and `#[serde(try_from = "String")]`,
so there's no way to get an invalid `SensorId`, from code or from JSON. → [serde.md](serde.md),
section 5. Tests: `src/models/sensor_id.test.rs`, [testing.md](testing.md).

---

## 8. `Path<SensorId>` and `Display` (session 8)

**The URL is validated by the type too.** axum's `Path` extractor deserializes URL segments with serde,
like `Json` does the body. Because `SensorId` has `#[serde(try_from = "String")]`, `Path<SensorId>`
runs `SensorId::new`:

```rust
async fn get_latest_reading(
    State(state): State<AppState>,
    Path(sensor_id): Path<SensorId>,      // was Path<String> + a match on SensorId::new
) -> Result<Json<Reading>, ApiError> { … }
```

An invalid id never reaches the handler: axum answers **400** itself, with the `SensorId::new` message
as a plain-text body. If the handler runs, it holds a valid `SensorId`. Parse, don't validate, at the
edge. (≈ an Angular route resolver that hands the component a checked, typed value.)

**`Display` was added**, because an error message now prints the id (`format!("Sensor '{id}' not
found")`). `{id:?}` would print `SensorId("kitchen")`. It also gives `id.to_string()` for free.
→ [traits.md](traits.md), sections 6 and 8.
