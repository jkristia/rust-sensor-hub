# Modules: `mod`, `use` and project structure

A topic note, added to as more questions come up. First written in session 3 (2026-12-05), when
`main.rs` was split into modules.

---

## 1. The structure

```
src/
├── main.rs            # entry point only: declare modules, build the app, bind, serve
├── models.rs          # mod reading;  pub use reading::Reading;
├── models/
│   └── reading.rs     # Reading + derive + impl Reading
├── routes.rs          # mod health; mod sensors;  pub fn app() -> Router
└── routes/
    ├── health.rs      # GET /health, GET /ping  (server liveness, at the root)
    └── sensors.rs     # /api/sensors/...
```

`main.rs` has no handlers: it declares `mod models; mod routes;`, calls `routes::app()`, binds and
serves.

Added in session 4:

```
├── state.rs           # AppState { store: Arc<dyn ReadingStore> }: wiring only
├── storage.rs         # mod memory; mod storage_trait;  pub use …MemoryStore, …ReadingStore
└── storage/
    ├── storage_trait.rs   # pub trait ReadingStore: Send + Sync
    └── memory.rs          # MemoryStore (Mutex<HashMap<String, Reading>>), impl ReadingStore
```

Planned additions, each file with one job:

```
├── error.rs           # ApiError + IntoResponse (stage 6)
└── storage/sqlite.rs  # SqliteStore, impl ReadingStore (stage 7)
```

### Storage vs state: two layers (session 4)

- **Storage** (`storage/`) owns the data and how to read/write it: a `HashMap` behind a `Mutex` today,
  SQL tomorrow. ≈ a C# repository, or an Angular service wrapping `HttpClient` so components never see
  HTTP. Handlers never see `Mutex` or SQL.
- **State** (`state.rs`) is the bag of shared things axum hands to every handler: the store now, later
  maybe config or a broadcast channel. ≈ the `providers` in `app.config.ts`. It doesn't query anything.

Named `storage` (not `access`/`db`) to match the planned `storage` crate. In stage 11 it can move out
with almost no changes. `state.rs` sits at the root next to `main.rs`/`routes.rs` because it's app wiring.

The code is organized by **layer** (`models/`, `routes/`), not by **feature** (`sensors/` with
model + routes + storage). It's the same choice as Angular feature modules versus "all services in one
folder". Layers are simpler for now and match the planned crates later (`domain`, `api`, `storage`).

---

## 2. Modules are declared, not discovered

In TS, a file becomes a module just by existing, and you `import` it by path. In Rust, **the compiler only
compiles files that are explicitly declared** with `mod`:

```rust
// main.rs
mod models;   // "there is a module `models`" → the compiler loads src/models.rs
mod routes;   // → loads src/routes.rs
```

```rust
// routes.rs
mod health;   // → loads src/routes/health.rs
mod sensors;  // → loads src/routes/sensors.rs
```

This builds a **module tree** rooted at `main.rs` (the *crate root*). A file that isn't declared isn't
compiled at all, so nothing complains about errors in it.

**Symptom:** a file has no squiggles while you're editing it → check for a missing `mod` line.

### Example error: `use` without `mod`

```
error[E0432]: unresolved import `crate::models`
 --> src/main.rs:1:12
  |
1 | use crate::models::Reading;
  |            ^^^^^^ could not find `models` in the crate root
```

`src/models.rs` existed on disk, but `main.rs` had no `mod models;`, so `crate::models` didn't exist.
The fix is to add `mod models;` to `main.rs`.

---

## 2b. How `mod x;` finds its file

Rust **never searches the project**. Every `mod` line maps to one exact path:

> `mod x;` looks for `x.rs` inside **the folder named after the current module**.
> The crate root (`main.rs`) is the exception: its "folder" is `src/` itself.

| Declaration | Written in | Current module | Looks in folder | Loads |
|---|---|---|---|---|
| `mod routes;` | `src/main.rs` | crate root | `src/` | `src/routes.rs` |
| `mod sensors;` | `src/routes.rs` | `routes` | `src/routes/` | `src/routes/sensors.rs` |
| `mod health;` | `src/routes.rs` | `routes` | `src/routes/` | `src/routes/health.rs` |
| `mod models;` | `src/main.rs` | crate root | `src/` | `src/models.rs` |
| `mod reading;` | `src/models.rs` | `models` | `src/models/` | `src/models/reading.rs` |

A `sensors.rs` anywhere else (for example `src/sensors.rs`) is ignored by `mod sensors;` in
`routes.rs`, because it's in the wrong place.

The **file path mirrors the module path**, so nothing is guessed:

```
crate::routes::sensors   ⇔   src/routes/sensors.rs
crate::models::reading   ⇔   src/models/reading.rs
```

### A folder is needed only when a module has children

The folder is where a module keeps its **child modules**:

- `routes.rs` declares `mod sensors;` → needs `src/routes/`.
- `routes/health.rs` and `models/reading.rs` declare no `mod` lines → they're leaves, with no folder.

A module that declares children needs a folder with the same name. One without children is just its
`.rs` file.

### Two possible places per `mod`

`mod x;` accepts either `x.rs` (newer style) or `x/mod.rs` (older style). If **both** exist, the
compiler stops with an error about the ambiguity (E0761).

### Renaming a module

The module's name decides both its file **and** its folder. Renaming `routes` to `xyz` takes three
changes:

1. `routes.rs` → `xyz.rs`
2. the `routes/` folder → `xyz/`
3. `mod routes;` → `mod xyz;` in `main.rs`, plus any `use crate::routes::...` paths

If you rename only the file, `mod sensors;` inside `xyz.rs` looks in `src/xyz/` and fails:

```
error[E0583]: file not found for module `sensors`
  = help: to create the module `sensors`, create file "src/xyz/sensors.rs" or "src/xyz/sensors/mod.rs"
```

The compiler lists the exact paths it tried, which is a handy way to check the rule.

- With the `mod.rs` style it's one rename (`routes/mod.rs` → `xyz/mod.rs`), a small advantage of that
  style.
- rust-analyzer can do it for you: press **F2** on the module name in `mod routes;`, and it renames the
  file and folder and updates the paths.
- Escape hatch: `#[path = "..."]` on a `mod` declaration points it to any file. It exists for odd cases
  like generated code. Don't use it for normal structure.

---

## 3. `mod` vs `use`

| | `mod models;` | `use crate::models::Reading;` |
|---|---|---|
| What | declares the module exists, loads the file | a shortcut to something already declared |
| Where | only in the **parent** (for top-level modules: `main.rs`) | in any file that uses it |
| How often | **once** in the whole project | once per file that needs it |
| Required? | yes, or the module doesn't exist | no, you can write the full path instead |

**The rule: every module is declared exactly once, by its parent.**

- `main.rs` declares only the top level: `mod models;`, `mod routes;`.
- `models.rs` declares its own child: `mod reading;`.
- `routes.rs` declares its own children: `mod health;`, `mod sensors;`.
- Everything else only uses `use`.

In `main.rs`, after `mod models;`, the name `models` is in scope, so `models::Reading::new(...)` works
without any `use`. The `use` just shortens it to `Reading`.

In TS terms, `mod` has no equivalent (the file system *is* the tree); `use` ≈ `import`.

### Not at the root: in the parent (session 4)

"So even files in the same folder still need to be declared at the root module?" No, in the **parent
module**. Each module declares its own children:

```
main.rs          mod storage;          ← main declares storage
└── storage.rs   mod memory;           ← storage declares its children
    │            mod storage_trait;
    ├── storage/memory.rs
    └── storage/storage_trait.rs
```

`main.rs` doesn't know (and shouldn't) what's inside `storage`. Being in the same folder doesn't connect
`memory.rs` and `storage_trait.rs` either: they're **siblings**, and they reach each other through the
parent, `super::ReadingStore` ("up one level to `storage`, then `ReadingStore`") or
`crate::storage::ReadingStore`.

TS comparison: as if every folder had an `index.ts`, and a file only became part of the build if its
folder's `index.ts` mentioned it.

**Symptom seen in session 4:** a new `storage_trait.rs` existed, but VS Code wouldn't offer it as an
import. `storage.rs` had no `mod storage_trait;`, so the compiler never read the file. Once the `mod`
line is there, the quick fix offers the import.

### Mistake to avoid: `mod` to "import"

```rust
// routes/sensors.rs
mod models;   // ❌ wrong
```

`mod` means "I have a **child** module named models". The compiler would look for
`src/routes/sensors/models.rs`. Even if that file existed, it would be a **second, separate** module
with its own `Reading`, a different type from `crate::models::Reading`. Use `use` instead:

```rust
// routes/sensors.rs
use crate::models::Reading;   // ✅
```

### The finished tree

```
main.rs          mod models;  mod routes;
├── models.rs        mod reading;  pub use reading::Reading;
│   └── reading.rs
└── routes.rs        mod health;  mod sensors;  pub fn app()
    ├── health.rs
    └── sensors.rs   use crate::models::Reading;   ← only a `use`
```

---

## 4. Paths in `use`

| Path | Meaning | TS analogy |
|---|---|---|
| `crate::models::Reading` | absolute, from the crate root. Works the same from any file | absolute import / path alias |
| `super::...` | the parent module | `../` |
| `self::...` | the current module | `./` |

Default to `crate::`.

---

## 5. `routes.rs` + `routes/` vs `routes/mod.rs`

Two ways to lay out a module with children:

- **`routes.rs` next to a `routes/` folder.** The newer style, and the one used in this project.
- **`routes/mod.rs`.** The older style (≈ `index.ts`). Still works and is common in existing code.

Both do the same thing. The newer style avoids having many editor tabs all called `mod.rs`. Choose one
style and use it everywhere.

---

## 5b. File names: `snake_case`, named after the content

- **No hyphens.** A file name becomes a module name, which must be an identifier: `storage-trait.rs`
  can't be declared (`mod storage-trait;` doesn't parse). Use `storage_trait.rs`.
- **No kind suffixes.** Rust has no `.interface.ts`/`.service.ts` convention. The idiomatic name is what's
  inside (`reading_store.rs` for the `ReadingStore` trait). This project uses `storage_trait.rs`, which
  works just as well.
- **Avoid `storage/storage.rs`.** Clippy flags a module with the same name as its parent
  (`module_inception`).
- Thanks to re-exports (section 7), the file name is internal: outside code writes
  `crate::storage::ReadingStore` whatever the file is called.

---

## 6. One type per file? No, a file is a module

C#/Java's convention is one class per file, with namespaces separate from the file layout. In Rust a
**file is a module**, and a module groups **related items**: several structs, their `impl` blocks, enums
and helper functions together. A struct and its `impl` belong in the same file.

Split a file when it gets too long or covers too many unrelated things, not by a rule.

---

## 7. Re-exports: `models.rs` ≈ `index.ts`

With `models/reading.rs`, the full path would be `crate::models::reading::Reading`. That says "reading"
twice and is long. The usual fix is a **re-export** in the parent:

```rust
// models.rs
mod reading;              // private module...
pub use reading::Reading; // ...but its type is re-exported here
```

Callers write `use crate::models::Reading;`, and the file layout is an internal detail.

### Similar to an Angular barrel file (`index.ts`)

- The entry point of the folder, and the place to decide what the outside world sees:
  `pub use` ≈ `export { Reading } from './reading'`.

### But different

- `models.rs` **must** exist and **must** declare its children (`mod reading;`). Without it,
  `reading.rs` isn't compiled. In TS `index.ts` is optional, and other files can import
  `./models/reading` directly.
- It **enforces** privacy: with `mod reading;` (no `pub`), **only** the re-exported items are reachable.
  Nobody outside can use `models::reading::...` directly. TS can't enforce that.
- `models.rs` can contain its own code alongside the declarations.
- `models/mod.rs` (the older style) plays exactly the same role.

---

## 8. Combining route modules in `routes.rs`

Each route file exposes one function that returns its own `Router`. `routes.rs` keeps the child modules
private and combines them into one public `app()`:

```rust
// routes.rs
mod health;
mod sensors;

use axum::Router;
use health::health_routes;
use sensors::sensor_routes;

pub fn app() -> Router {
    Router::new()
        .merge(health_routes())                 // paths stay as they are: /health, /ping
        .nest("/api/sensors", sensor_routes())  // paths get a prefix: /api/sensors/latest
}
```

```rust
// main.rs
let app = routes::app();
```

`main.rs` doesn't need to know which route groups exist or which prefix each one is mounted under.

### The returned router *is* the app

There's no global app object that routes get appended to. `Router::new()` in `app()` creates the router,
each `.merge`/`.nest` consumes it and returns an extended one (`self -> Self`), and the finished router is
moved out to `main`, which hands it to `axum::serve`. So `Router::new().merge(routes::app())` in `main.rs`
would merge the complete router into an empty one: correct, but pointless (like `[...[], ...routes]`).

Named `app()` rather than `router()` because that's what it means, and because integration tests later
call `app()` to get the full router without starting a server.

### `merge` vs `nest`

| | Effect | `/health` ends up at |
|---|---|---|
| `.merge(r)` | adds the routes **as they are**, at the same level | `/health` |
| `.nest("/api/sensors", r)` | adds the routes **under a prefix** | `/api/sensors/health` |

Where a route ends up is decided here, not by which file it's in.

### Adding a new route module

1. Create `src/routes/<name>.rs` with handlers and a `pub fn <name>_routes() -> Router`.
2. In `routes.rs`: `mod <name>;` plus `.merge(...)` or `.nest("/prefix", ...)` in `app()`.
3. Nothing changes in `main.rs`.

### Re-export or combine?

Re-exporting both functions under the same name fails:

```rust
pub use health::routes;
pub use sensors::routes;   // ❌ error[E0252]: the name `routes` is defined multiple times
```

A re-export puts the name directly into the `routes` module, and a module can't hold two items with the
same name. The options:

1. Unique names (`health_routes`, `sensor_routes`), which is what this project uses.
2. Rename while re-exporting: `pub use sensors::routes as sensor_routes;`
3. Don't re-export at all: call `health::routes()` and `sensors::routes()` inside `app()`. The
   prefix keeps them apart, and the child modules can be reached from `routes.rs` even though they're
   private.

**Rule of thumb:** re-export **types** other modules use (like `Reading` in `models.rs`). For route
groups, `main.rs` only needs one finished `Router`, not the pieces.

---

See also: [visibility.md](visibility.md) for `pub`, private by default, and why privacy is per module.
