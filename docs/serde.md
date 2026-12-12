# serde: JSON in and out

A topic note, added to as more questions come up. First written in session 3 (2026-12-05).

The model as of session 3:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]   // JSON in camelCase, Rust in snake_case
pub struct Reading {
    sensor_id: String,               // JSON: "sensorId"
    unit_location: Option<String>,   // JSON: "unitLocation", may be missing
    value: f64,
}
```

---

## 1. `Serialize` and `Deserialize`

| Trait | Direction | Needed for |
|---|---|---|
| `Serialize` | Rust → JSON | returning `Json<Reading>` from a handler |
| `Deserialize` | JSON → Rust | taking `Json<Reading>` as a handler parameter |

Both come from the `serde` crate (with its `derive` feature) and are derived the same way. A type that
only goes out needs only `Serialize`; one that comes in needs `Deserialize`.

Both work with **private fields**: the generated `impl` is placed in the same module as the struct, so
it can read and write them (see [visibility.md](visibility.md), section 2).

Without `Deserialize`, axum says the handler isn't a `Handler` (see
[axum-handlers.md](axum-handlers.md), section 3). With `#[axum::debug_handler]` the real cause shows:

```
help: the trait `for<'de> Deserialize<'de>` is not implemented for `Reading`
```

---

## 2. `for<'de> Deserialize<'de>`: why the fields are `String`, not `&str`

- `'de` is a **lifetime**: how long the input data (the request body buffer) lives.
- `Deserialize<'de>` means "can be built from input that lives for `'de`". That allows a type to
  *borrow* from the input, for example a `&'de str` field pointing into the buffer.
- `for<'de>` means "**for any** input lifetime, however short". axum requires it because the request
  buffer is dropped right after extraction. So the type must not borrow from it: it has to **own** all
  its data.

`String` copies the text out of the buffer into its own heap memory, so `Reading` stays valid after the
buffer is gone. With `sensor: &str`, the derive would work, but the type wouldn't satisfy `for<'de>`.

serde's shorthand for this is `DeserializeOwned` (= `for<'de> Deserialize<'de>`).

---

## 3. Optional fields: `Option<T>`

Rust has no `null`. "Maybe there's no value" is the standard library enum `Option`:

```rust
enum Option<T> {
    Some(T),   // there is a value
    None,      // there isn't
}
```

| TS | Rust |
|---|---|
| `unit?: string` / `string \| null` | `unit: Option<String>` |
| `"C"` | `Some("C".to_string())` |
| `undefined` / `null` | `None` |

An `Option<f64>` can't be used as an `f64`: `value + 1.0` doesn't compile. The `None` case must be
handled first, so there's no "cannot read property of undefined" at runtime.

### What serde does, with no extra code

- **In:** a missing field becomes `None`, and `null` also becomes `None`.
- **Out:** `None` is written as `null`. To leave the field out entirely:

  ```rust
  #[serde(skip_serializing_if = "Option::is_none")]
  unit_location: Option<String>,
  ```

### Using an `Option` (preview)

```rust
match reading.value {
    Some(v) => println!("value: {v}"),
    None    => println!("no value"),
}

if let Some(v) = reading.value { ... }       // only care about Some

let v = reading.value.unwrap_or(0.0);        // default if None

let unit: Option<String> = unit.map(|u| u.to_string());   // ≈ TS `?.`: transform if Some, keep None
```

**Design note:** a reading without a `value` makes no sense, so `value` stays required (`f64`). The
optional field is `unit_location`.

---

## 4. Naming: `snake_case` in Rust, `camelCase` in JSON

Rust's naming conventions (the compiler warns if you break them):

| Kind | Style | Example |
|---|---|---|
| fields, variables, functions, methods, modules, files | `snake_case` | `sensor_id`, `sensor_routes`, `reading.rs` |
| types, traits, enum variants | `PascalCase` | `Reading`, `Serialize`, `Some` |
| constants, statics | `SCREAMING_SNAKE_CASE` | `MAX_READINGS` |

A field named `sensorId` gives: *"structure field `sensorId` should have a snake case name"*.

JSON for an Angular UI is usually camelCase. Keep `snake_case` in Rust and rename in the JSON:

```rust
#[serde(rename_all = "camelCase")]   // on the struct: applies to all fields
pub struct Reading {
    sensor_id: String,               // "sensorId"
    ...
}
```

- Works in **both directions**: incoming JSON must use `"sensorId"`, outgoing JSON has `"sensorId"`.
- Per-field exception: `#[serde(rename = "id")]`.
- After renaming, old JSON (`"sensor"`) fails with a "missing field" error.

---

## 5. Newtypes in JSON (session 6)

### A struct with a named field is a JSON object

```rust
#[derive(Serialize, Deserialize)]
pub struct SensorId { id: String }
```

serde follows the shape of the type, so `Reading` now expects `{ "sensorId": { "id": "kitchen" } }`.
Posting `"sensorId": "kitchen"` fails with **422**, roughly *"invalid type: string "kitchen", expected
struct SensorId"*. Serializing gives the nested object too.

Fix, either of:

- `#[serde(transparent)]`: "(de)serialize as my single field".
- **Or a tuple struct**, `pub struct SensorId(String);` (chosen). serde calls a one-field tuple struct a
  "newtype struct", and serde_json writes it as just the inner value.

### The catch: derived `Deserialize` skips your constructor

A derived `Deserialize` builds the struct **directly from its fields**. It never calls
`SensorId::new`. The derive is generated inside the module, so the private field doesn't stop it. So
with only the fix above, `"sensorId": "Living Room!!"` is accepted without a check.

### Deserialize through validation (done in session 7)

```rust
impl TryFrom<String> for SensorId { … }   // "conversion that can fail", ≈ a static TryParse; calls new

#[derive(Serialize, Deserialize, …)]
#[serde(try_from = "String")]               // deserialize a String, then run it through try_from
pub struct SensorId(String);
```

```
JSON "kitchen" ──serde──▶ String ──SensorId::try_from──▶ Ok(SensorId)  → handler runs
                                                     └──▶ Err(msg)      → 422, handler never runs
```

Serializing stays the derived newtype behavior (a plain string). `into = "String"` (with
`impl From<SensorId> for String`) would be the matching attribute for the serialize side, but it isn't
needed for a tuple struct.

Then every path to a `Reading` has a valid id: serde builds `Reading` field by field (it doesn't call
`Reading::new`), and its `sensor_id` field goes through `SensorId`'s validating `Deserialize`. The
`Path` extractor also uses serde, so `Path<SensorId>` would validate the URL too.

In practice (session 7): POSTing `"sensorId": "bad id"` returns **422**, and the body contains the
message from `SensorId::new`. `try_from` is one line, `SensorId::new(&value)`, because `new` already
returns `Result<SensorId, String>`. The error type must implement `Display` for serde; `String` does.
Unit tests for both directions: [testing.md](testing.md), section 3.

`#[serde(...)]` is a **derive helper attribute**: inert data that the `Deserialize` derive macro reads
at compile time. → [session 7](session-07-validation-attributes-tests.md), question 9.
