# Testing

A topic note, added to as more questions come up. First written in session 7 (2026-12-12), with the
first unit tests (for `SensorId`).

---

## 1. A test is a function with `#[test]`

```rust
#[test]
fn new_rejects_empty() {
    let err = SensorId::new("").unwrap_err();
    assert!(err.contains("empty"), "unexpected error: {err}");
}
```

- A test **passes if it returns** and **fails if it panics**. `assert!`, `assert_eq!`, `unwrap()` and
  `expect()` all fail a test by panicking.
- `assert!(cond, "msg {x}")` and `assert_eq!(a, b, "msg")` take an optional format message, printed on
  failure. `assert_eq!` also prints both values, so they need `Debug`.
- `unwrap_err()` is the mirror of `unwrap()`: it gives you the `Err` value and panics on `Ok`.
- Run with `cargo test`. `cargo test sensor_id` runs only tests whose path contains `sensor_id`.
- Tests run **in parallel on several threads**, in no fixed order. Don't let them depend on each other.

---

## 2. Where tests go

Rust has two kinds:

| Kind | Where | Sees |
| --- | --- | --- |
| **Unit tests** | a `#[cfg(test)] mod tests` that is a child of the module under test | everything, private items included |
| **Integration tests** | top-level `tests/*.rs`, each compiled as its own crate | only the crate's `pub` API, and only if there is a `lib.rs` |

`#[cfg(test)]` means "only compile this for `cargo test`". The tests are not in the server binary.

**The common convention** is unit tests inline at the bottom of the source file. **This project's
choice** (session 7) is a sibling file instead, like Angular's `foo.spec.ts`:

```
src/models/
├── sensor_id.rs
└── sensor_id.test.rs
```

At the bottom of `sensor_id.rs`:

```rust
#[cfg(test)]
#[path = "sensor_id.test.rs"]   // load the module from this file instead of sensor_id/tests.rs
mod tests;
```

And at the top of `sensor_id.test.rs`:

```rust
use super::*;   // the parent module: SensorId, and its private field .0
```

- `#[path]` is relative to the folder of the file that declares the module.
- The module is still called `tests`, so the file name doesn't need to be a valid identifier.
- `cargo test`, clippy, rustfmt and rust-analyzer all follow `#[path]`.

Layouts considered and rejected: inline (a 400-line file becomes 1500 lines), `sensor_id/tests.rs`
(a folder per source file), and `tests/` (needs a lib/main split, public API only, and feels like
Python). `tests/` is still the place for HTTP-level tests later, after a lib/main split.

---

## 3. Testing serde

`serde_json` is a **dev-dependency** (`cargo add --dev serde_json`): compiled for tests only. axum uses
it internally, but your own code can only call crates listed in your `Cargo.toml`.

```rust
let id: SensorId = serde_json::from_str(r#""kitchen-1""#).unwrap();       // type from the annotation
let err = serde_json::from_str::<SensorId>(r#""bad id""#).unwrap_err();   // turbofish instead
assert_eq!(serde_json::to_string(&id).unwrap(), r#""kitchen-1""#);
```

- `r#"..."#` is a **raw string**: no escaping needed, so the JSON quotes can be written as they are.
- `from_str::<SensorId>` is the turbofish. It picks the target type when there's no `let x: T` to infer
  it from.
- The error from `#[serde(try_from = "String")]` contains your own message, so
  `err.to_string().contains("invalid characters")` works.

---

## 4. No `beforeEach` / `afterEach` / `beforeAll`

There are no hooks, because tests run in parallel with no ordering. Use plain Rust instead:

| Jasmine | Rust |
| --- | --- |
| `beforeEach` | a helper function, called at the top of each test: `let id = kitchen();` |
| `afterEach` | a `Drop` guard: cleanup runs when the test ends, even if it panics (RAII, like C# `using`) |
| `beforeAll` | `static X: LazyLock<T> = LazyLock::new(\|\| ...)`: built once on first use, shared, must be thread-safe |
| `afterAll` | nothing built in. Statics are never dropped. |

The `rstest` crate adds `#[fixture]` (injected setup) and `#[case(...)]` (one test per input, each
shown separately in Test Explorer). Useful later for table tests.

Async tests (handlers, database) use `#[tokio::test]` instead of `#[test]`.

---

## 5. VS Code: Test Explorer and debugging

In `.vscode/settings.json`:

```json
"rust-analyzer.testExplorer": true,
"rust-analyzer.debug.engine": "vadimcn.vscode-lldb"
```

- `testExplorer` is off by default. After turning it on, reload the window.
- `debug.engine` pins CodeLLDB. `lldb-dap` is also installed, and "auto" could pick it instead.
- **Debug runs one test at a time** (rust-analyzer's rule). Right-click a single test → Debug Test, or
  use the "Debug" code lens above the `#[test]`.
- The older "Test Explorer UI" extension and its adapter converter aren't needed. Disable them if tests
  show up twice.
