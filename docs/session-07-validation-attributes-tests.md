# Session 7: `SensorId` validation, attributes, and the first unit tests (2026-12-12)

Stage 6, step B: `SensorId::new` gets its rules, deserializing goes through the same rules
(`TryFrom` + `#[serde(try_from = "String")]`), and the first unit tests are added, runnable and
debuggable from VS Code's Test Explorer.

Most explanations live in topic notes:
[strings.md](strings.md) (new), [testing.md](testing.md) (new),
[serde.md](serde.md) (section 5) and [newtypes.md](newtypes.md) (section 7).

**Decisions:**
- Sensor id rules: `A-Z`, `a-z`, `0-9`, `-`, `_`; 1 to 50 characters (`SensorId::MAX_LEN`). Uppercase
  is allowed, so `Kitchen` and `kitchen` are different sensors.
- An invalid id in a POST body → **422** from axum's `Json` extractor. The handler doesn't change.
- Unit tests go in a **sibling file**, `sensor_id.test.rs`, loaded with `#[path]`. Not inline, not in a
  folder per source file, not in `tests/`.

The questions I asked, and the answers.

---

## 1. Only allow `[a-zA-z0-9_-]`. Do I need a regex?

No. `sensor_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')`. `all` is Rust's
`.every()`, and it stops at the first `false`.

- Use the `ascii_` version. `is_alphanumeric()` also accepts Unicode letters like `æ`.
- `A-z` in a regex is a classic typo. It also matches `[ \ ] ^ _ `` ` because they sit between `Z` and
  `a` in ASCII.
- Check the `&str` first and allocate the `String` at the end, once the id is known to be valid.

→ [strings.md](strings.md), section 6.

---

## 2. `return Err("id is empty")`: do I really have to say `.to_string()`?

Yes, something has to convert. The function returns `Result<SensorId, String>`, and a literal is a
`&'static str`. Turning it into a `String` allocates and copies, and Rust never does that silently.
Shortest: `"id is empty".into()`. The target type comes from the signature. This goes away later, when
the error becomes an enum (`thiserror`).

→ [strings.md](strings.md), section 1.

---

## 3. How do you define a const like `MAX_LEN`?

```rust
impl SensorId {
    pub const MAX_LEN: usize = 50;
}
```

`SCREAMING_SNAKE_CASE`, type annotation required, value known at compile time and inlined. Inside the
`impl` it's an **associated const**, like a C# `public const` on a class: `Self::MAX_LEN` inside,
`SensorId::MAX_LEN` outside. A module-level `const` works too, but this keeps the limit on the type it
belongs to.

---

## 4. Why `usize` and not `u32`?

`.len()` returns `usize`, and Rust has **no implicit numeric conversion**, not even safe widening.
With `u32`, every `id.len() > Self::MAX_LEN` needs `as usize`. `usize` is pointer-sized and used for
everything that counts or indexes memory. Fixed-size types (`u32`, `i64`) are for boundaries: file
formats, protocols, database columns.

---

## 5. How do I format a string again? `format("…{id.len()}")`

Two problems:
- `format!` is a **macro** and needs the `!`.
- Inline `{}` names take **identifiers only**. `{id}` works; `{id.len()}` and `{Self::MAX_LEN}` don't.
  Pass expressions as arguments: `format!("id len {} exceeds maxlen {}", id.len(), Self::MAX_LEN)`.

Also: `Err(...);` inside an `if` needs `return`. Without it the value is created, thrown away, and the
function continues.

→ [strings.md](strings.md), section 2.

---

## 6. Invalid ids still get through the POST. Reject them in deserializing, or in `create_reading`?

In deserializing. The derived `Deserialize` creates a `SensorId` without calling `new`, which breaks
"holding a `SensorId` proves it's valid". A check in the handler would have to be repeated in every
future handler. Fixing the type closes the hole everywhere:

```rust
#[serde(try_from = "String")]
pub struct SensorId(String);

impl TryFrom<String> for SensorId {
    type Error = String;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        SensorId::new(&value)
    }
}
```

`TryFrom` is std's "conversion that can fail" (like a static `TryParse`). `new` already returns the
same type as `try_from`, so its result is the whole body. axum's `Json` extractor turns the failure into
a 422 with the message, before the handler runs.

→ [serde.md](serde.md), section 5.

---

## 7. What is `todo!()`?

A placeholder that compiles: it **panics** with "not yet implemented" when reached, like
`throw new NotImplementedException()`. It compiles anywhere because its type is `!` (never), which
stands in for any type, like `never` in TS. Related: `unimplemented!()` ("deliberately not supported"),
`unreachable!()` ("can't happen, a bug if it does").

---

## 8. `cannot find value 'id' in this scope`, and it suggests `use std::process::id`?

E0425. After moving `let id = sensor_id.to_string();` to the end, `id` didn't exist yet in the length
check. The `help` is a name-only guess: the compiler found something in std called `id` (the process
ID). When an E0425 suggestion imports something unrelated, the real problem is a misspelled or
out-of-scope variable.

---

## 9. What is `#[serde(try_from = "String")]` called? A decorator? What's the TS equivalent?

An **attribute**. This one is a **derive helper attribute**: inert data, read by
`#[derive(Deserialize)]`. That derive is a **procedural macro**, Rust code that runs **at compile time**
and generates the `impl Deserialize`. Nothing of it exists at runtime.

- **C#** is closest, even in syntax: `[JsonConverter(...)]`. System.Text.Json **source generators**
  are the exact counterpart: attributes read at compile time, code generated.
- **TS decorators** run at runtime. The nearest pattern is a metadata-only decorator read by a library
  (class-transformer's `@Transform`).

| Kind | Examples | What it does |
| --- | --- | --- |
| Built-in | `#[test]`, `#[allow(...)]`, `#[derive(...)]`, `#[path = "..."]` | The compiler understands it |
| Derive helper | `#[serde(...)]` | Inert data for a derive macro |
| Attribute macro | `#[tokio::main]`, `#[axum::debug_handler]` | Rewrites the item. The closest thing to a TS decorator. |

`#[...]` applies to the next item; `#![...]` at the top of a file applies to the whole module.
`cargo expand` (an extra tool) shows the code after macros have run.

---

## 10. Could I write my own attribute?

Yes, as a **procedural macro** in its own crate (`proc-macro = true`), using `syn` to parse the item
and `quote!` to emit new code. Example discussed: a `#[timed]` attribute macro that wraps a function
with a timer (using a `Drop` guard). **Shelved for much later.** For timing and logging, `tracing`'s
`#[instrument]` (planned) already does this.

---

## 11. Add unit tests for `SensorId`, including JSON, runnable and debuggable from Test Explorer

Claude added them (on request): 10 tests covering the rules, the `MAX_LEN` boundary, and JSON in both
directions. `serde_json` became a dev-dependency. `.vscode/settings.json` got
`rust-analyzer.testExplorer: true` and `rust-analyzer.debug.engine: "vadimcn.vscode-lldb"`. Debugging
works one test at a time.

→ [testing.md](testing.md), sections 1, 3 and 5.

---

## 12. Tests don't go in the source file. Is there a clean way?

The common Rust convention is inline `#[cfg(test)] mod tests { ... }` at the bottom of the file
(compiled out of the binary, can test private items). The alternatives: `foo/tests.rs` (one folder per
source file) or integration tests in `tests/` (public API only, needs a lib/main split).

I disliked all three. What I wanted, `sensor_id.test.rs` next to `sensor_id.rs`, **is possible**:

```rust
#[cfg(test)]
#[path = "sensor_id.test.rs"]
mod tests;
```

It's still a child module (`use super::*` works), and cargo test, clippy, rustfmt and rust-analyzer all
follow it.

→ [testing.md](testing.md), section 2.

---

## 13. Does Rust have Jasmine's `beforeAll` / `beforeEach` / `afterAll`?

No hooks: tests run in parallel, in no order. `beforeEach` → a helper function called at the top of
each test. `afterEach` → a `Drop` guard. `beforeAll` → a `LazyLock` static. `afterAll` → nothing built
in. The `rstest` crate adds fixtures and per-case tests.

→ [testing.md](testing.md), section 4.

---

## Final code

```rust
// models/sensor_id.rs
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(try_from = "String")]
pub struct SensorId(String);

impl SensorId {
    pub const MAX_LEN: usize = 50;
    pub fn new(sensor_id: &str) -> Result<SensorId, String> {
        if sensor_id.is_empty() {
            return Err("id is empty".into());
        }
        if sensor_id.len() > Self::MAX_LEN {
            return Err(format!("id len {} exceeds maxlen {}", sensor_id.len(), Self::MAX_LEN));
        }
        let valid = sensor_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
            return Err("id contains one or more invalid characters".into());
        }
        let id = sensor_id.to_string();
        Ok(SensorId(id))
    }
}

impl TryFrom<String> for SensorId {
    type Error = String;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        SensorId::new(&value)
    }
}

#[cfg(test)]
#[path = "sensor_id.test.rs"]
mod tests;
```

`routes/health.rs` now uses the id `"yes_i_am-alive"`.

Review:
- Validation and `TryFrom` are correct, clippy reports no warnings, and all 10 tests pass.
- The stale `// validate id` comment can go. The tuple-struct comment reads better above the
  attributes.
- Inside the `impl`, `Self::new(&value)` is slightly more common than `SensorId::new(&value)`.
- Not done yet: `Path<SensorId>` in `get_latest_reading` (removes the `match`).
