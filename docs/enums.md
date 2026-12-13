# Enums

A topic note and quick reference, added to as more questions come up. First written in session 8
(2026-12-13), just before the `ApiError` enum. `Option` and `Result` are enums too; they have their own
note: [option-result.md](option-result.md).

---

## 1. What a Rust enum is

A type whose value is **exactly one of a fixed set of variants**, and each variant can **carry its own
data**.

| | Rust `enum` | Closest TS / C# |
| --- | --- | --- |
| Plain list of names | `enum Unit { Celsius, Percent }` | TS `enum` / union of string literals; C# `enum` |
| Variants with data | `enum Shape { Circle(f64), Rect { w: f64, h: f64 } }` | TS **discriminated union**; C# a record hierarchy |

The big difference from C#: a C# `enum` is just a named integer, and `(Unit)42` is a valid value.
A Rust enum can **only** hold one of its variants. There's no "other" value to check for.

The big difference from TS: in TS you write the `kind` field yourself and narrow on it. In Rust the
compiler keeps the tag, and `match` does the narrowing.

---

## 2. The three variant shapes

```rust
enum Event {
    Started,                              // unit variant: no data
    Reading(SensorId, f64),               // tuple variant: positional fields
    Moved { from: String, to: String },   // struct variant: named fields
}

let a = Event::Started;
let b = Event::Reading(id, 21.5);
let c = Event::Moved { from: "kitchen".into(), to: "hall".into() };
```

The variant name is namespaced by the enum: `Event::Started`, not `Started`. (`Some`, `None`, `Ok`,
`Err` work without the prefix only because the prelude imports them.)

A tuple variant name is also a function, just like a tuple struct (`Event::Reading` is a
`fn(SensorId, f64) -> Event`). That's why `.map(Some)` or `.map(Json)` works.

---

## 3. Getting the data out: `match`

```rust
fn describe(e: &Event) -> String {
    match e {
        Event::Started => "started".to_string(),
        Event::Reading(id, value) => format!("{id:?} = {value}"),
        Event::Moved { from, to } => format!("{from} → {to}"),
    }
}
```

- **Exhaustive:** leave a variant out and it's a compile error (E0004). Add a variant later and the
  compiler lists every `match` you need to update. This is the main reason to use enums.
- `_ => …` catches "everything else", but it also switches that check off. Use it sparingly.
- `match` is an expression: every arm returns a value of the same type.
- Matching on `&Event` gives you **references** to the fields (`id: &SensorId`). Matching on an owned
  `Event` (e.g. `match self` in a method taking `self`) **moves** the fields out.

Shorter forms, when you care about one variant:

```rust
if let Event::Reading(_, value) = e { println!("{value}"); }

let Event::Reading(id, _) = e else { return; };   // let … else

matches!(e, Event::Started)                        // -> bool, handy in tests and filters
matches!(e, Event::Reading(_, v) if *v > 30.0)     // with a guard
```

Patterns can combine variants (`A | B => …`) and add guards (`X(v) if v > 0.0 => …`).

---

## 4. Methods and traits on enums

An enum gets `impl` blocks and `derive`, exactly like a struct:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unit { Celsius, Percent, Watt }

impl Unit {
    fn symbol(&self) -> &'static str {
        match self {
            Unit::Celsius => "°C",
            Unit::Percent => "%",
            Unit::Watt => "W",
        }
    }
}

Unit::Celsius.symbol();   // "°C"
```

The pattern "`match self` inside a method, return something different per variant" is the usual way to
give each variant its own behavior. It's what you'd do with a `switch` on `kind` in TS, or with
overridden methods on subclasses in C#. Implementing a trait (`Display`, `IntoResponse`, …) for an
enum looks the same: one `match self` in the trait method.

Inside the `impl`, `Self::Celsius` works as a shorter `Unit::Celsius`.

---

## 5. Enums in JSON (serde)

Derive `Serialize`/`Deserialize` as usual. The default representation:

| Variant | JSON |
| --- | --- |
| `Unit::Celsius` | `"Celsius"` |
| `Event::Reading(id, 21.5)` | `{ "Reading": ["kitchen", 21.5] }` |
| `Event::Moved { from, to }` | `{ "Moved": { "from": "…", "to": "…" } }` |

Common attributes:

```rust
#[serde(rename_all = "camelCase")]        // "celsius" instead of "Celsius"
#[serde(tag = "type")]                    // TS-style: { "type": "Moved", "from": "…", "to": "…" }
#[serde(tag = "type", content = "data")]  // { "type": "Reading", "data": [...] }
#[serde(untagged)]                        // no tag: serde tries each variant in turn
```

`#[serde(tag = "type")]` gives exactly the discriminated-union shape an Angular client would write as a
TS type.

---

## 6. Enums as error types

The idiomatic error type is an enum with one variant per thing that can go wrong:

```rust
enum SensorIdError { Empty, TooLong(usize), InvalidChars }
```

compared with a `String` error:
- The caller can **`match`** on the kind of error instead of comparing message text.
- Tests use `matches!(err, SensorIdError::TooLong(_))`, which doesn't break when a message changes.
- Each variant carries exactly the data its message needs.
- The message itself comes from implementing `Display` (by hand, or generated by `thiserror`).

`ApiError` (stage 6) is the same idea at the HTTP edge: each variant decides its status code and its
JSON body.

---

## 7. Small facts

- **Size:** an enum is as big as its largest variant, plus a tag. `Option<&T>` and `Option<Box<T>>` are
  special: no tag, because `None` uses the null pointer that a reference can never be.
- **Plain enums as numbers:** `Unit::Watt as i32` works for enums without data. You can set values:
  `enum Level { Low = 1, High = 10 }`. The other direction (number → enum) isn't automatic; write a
  `TryFrom<i32>` or a `match`.
- **No inheritance:** you can't extend an enum from outside. To add a variant, edit the enum, and the
  compiler finds every `match` to update. Enum = closed set; trait = open set (anyone can implement it).
  That's also why `StatusCode` is a struct, not an enum ([axum-handlers.md](axum-handlers.md)).
- **Generic enums:** `enum Option<T>`, `enum Result<T, E>`. Your own can be generic too.
