# Visibility: `pub`, private and modules

A topic note, added to as more questions come up. First written in session 3 (2026-12-05).

---

## 1. Does an `impl` block have public/private accessors?

Yes. Visibility in Rust works **per item**, and the default is **private**. The `impl` block itself has no
visibility. Each method in it gets its own:

```rust
impl Router {
    pub fn route(self, ...) -> Self { ... }   // public: usable outside the crate
    fn add_internal(&mut self, ...) { ... }   // private (the default)
}
```

### Private means private to the module, not the type

In C#/TS, `private` means "only inside this class". Rust has no classes, so privacy is based on
**modules** instead:

> A private item is visible inside the module where it's defined, and inside that module's child modules.

A module is (roughly) a file. With everything in `main.rs`, which is one module, private items are visible
everywhere in it. That's why `pub` hasn't been needed yet.

The closest TS comparison isn't `private`. It's **not exporting something from a file**. A function
without `export` can be used anywhere in its own file but nowhere else. Rust's default works the same way.

### The levels

| Keyword | Visible to |
|---|---|
| *(nothing)* | this module and its children |
| `pub(super)` | the parent module |
| `pub(crate)` | the whole crate (your project), but not to anyone using it as a library |
| `pub` | everyone |

There's no `protected`, because Rust has no inheritance.

### Structs and fields

The struct and each of its fields each have their own visibility:

```rust
pub struct Reading {
    pub sensor: String,   // readable/writable from other modules
    value: f64,           // private: only this module can touch it
}
```

If any field is private, other modules **can't build the struct with a literal** (`Reading { ... }`).
They have to call a constructor you provide, like `Reading::new(...)`. That's Rust's way of enforcing
invariants, much like a private field with a public constructor in C#.

### Exception: trait implementations

Methods in an `impl SomeTrait for Type` block **don't** get `pub`. They're as visible as the trait itself:

```rust
impl Serialize for Reading {
    fn serialize(...) { ... }   // no pub: writing `pub` here is a compile error
}
```

### Summary

- Everything is private by default: functions, methods, structs, fields.
- Private = visible in the same module (file) and its children, not "same type".
- `pub` opens it to everyone; `pub(crate)` opens it to your own project only.
- Trait impl methods take the trait's visibility. Don't write `pub` on them.
- This starts to matter once the code is split into modules (`sensors.rs`, `db.rs`). That's when the
  compiler will start asking for `pub`.

---

## 2. Do `Reading`'s fields need `pub` when used from another module?

No, not in this project so far. After the split, `Reading` lives in `models::reading`, and
`routes::sensors` and `routes::health` use it:

```rust
// models/reading.rs
#[derive(Debug, Serialize)]
pub struct Reading {      // pub: other modules can name the type
    sensor: String,       // private
    value: f64,           // private
}

impl Reading {
    pub fn new(sensor: &str, value: f64) -> Self { ... }   // pub: the way in
}
```

- **`Reading::new` is `pub`**, so other modules create a `Reading` through it. They can't write
  `Reading { sensor: ..., value: ... }` themselves, because the fields are private.
- **`#[derive(Serialize)]` still works** with private fields: the generated `impl Serialize for Reading`
  is placed in the **same module** as the struct, and private means "private to the module", so it can
  read the fields. The JSON output still has both fields.
- `pub struct` alone doesn't make the fields public. Each field has its own visibility.

Only make visible what the compiler requires. When other modules need to **read** `reading.sensor`
(for example to use it as a `HashMap` key), the choice is `pub` fields or getter methods.

---

## 3. Private field: `pub` or a getter? (session 5)

`memory.rs` needs `sensor_id` as the map key. Both choices are idiomatic:

- **`pub` field:** normal for plain data types (DTOs, configs, JSON shapes) where any combination of
  values is valid. Rust has no properties, so a public field doesn't lock you in the way it would in C#.
  Downside: once all fields are `pub`, anyone can build a `Reading { ... }` literal and skip `new`.
- **Getter:** when the type has rules to protect ("never empty") or shouldn't change after creation.
  Convention: named after the field, **no `get_` prefix**, returning a borrow:
  `pub fn sensor_id(&self) -> &str`. A field and a method can share a name; call it as
  `reading.sensor_id()`. Only add getters for fields you actually need outside.

**Chosen:** a getter, to keep the private-fields-plus-`new` design. Why it returns `&str` and not
`String`: [ownership-borrowing.md](ownership-borrowing.md), section 2.

### "method `sensor_id` is never used", but I call it

The call was inside `MemoryStore::insert`, and nothing called `insert` yet. Dead-code analysis starts at
`main` and follows calls. Unreachable code makes everything only *it* uses unreachable too. Wiring
`insert` into the handler fixed both warnings.

`pub` doesn't silence this in a **binary** crate (`main.rs`): nobody outside the crate can call it, so the
compiler checks every use. In a **library** crate, `pub` items are never reported as unused (a dependent
crate might use them). That difference shows up in stage 11 (workspace).
