# Session notes

Questions asked while learning, and the explanations. One file per session.

- [Session 2: structs, serde and strings](session-02-structs-serde-strings.md): `derive`, struct literals,
  integer types, `Reading::new`, `String` vs `&str`, reading a mismatched-types error
- [Session 3: ownership, `self`, debugging and the module split](session-03-ownership-debugging-modules.md):
  why `.route()` chaining works but separate calls don't, moves vs borrows, `self` / `&self` / `&mut self`,
  CodeLLDB + rebuild on restart, `derive(Debug)` and E0277, `print!` buffering, `Reading::new`, clippy,
  first `POST` handler
- [Session 4: shared state, the store trait and `Router<S>`](session-04-shared-state-traits.md):
  storage vs state, `Arc`/`Mutex`/lock guards, deadlocks and scoped locks, `Default`, the `ReadingStore`
  trait and `dyn`, `Router<S>` and `.with_state`, `Send`/`Sync`, `usize` vs `i64`, inline format args
- [Session 5: borrowing, filling the store, and listing readings](session-05-borrowing-store-list.md):
  getter vs `pub` field, returning `&str`, why the map key needs a clone, `let mut guard`, `unwrap` vs
  `expect`, dead-code warnings, what a POST returns, `StatusCode` as a newtype, first iterator, moves vs
  clones

## Topic notes

Notes on one topic, added to across sessions as new questions come up.

- [Visibility: `pub`, private and modules](visibility.md): private by default, module-based privacy,
  `pub(crate)`, private struct fields, trait impl methods, getter vs `pub` field, dead code in binaries
- [Modules: `mod`, `use` and project structure](modules.md): declared not discovered, `mod` once in the
  parent vs `use` anywhere, siblings via the parent, `crate::`/`super::`, `routes.rs` vs `mod.rs`, file
  names, re-exports (`models.rs` ≈ `index.ts`), combining route modules (`merge` vs `nest`), storage vs state
- [serde: JSON in and out](serde.md): `Serialize`/`Deserialize`, `for<'de>` and why `String`,
  `Option<T>` for optional fields, `snake_case` vs `rename_all = "camelCase"`
- [axum handlers and extractors](axum-handlers.md): extractors as parameters, pass the function don't call
  it, debugging "not a `Handler`" with `#[axum::debug_handler]`, REST URLs, `api.rest`, default rejections
  and custom errors (plan), `AppState`/`State<T>`/`Router<S>`, several methods on one path, return types,
  what a POST returns, `StatusCode` as a newtype
- [Shared state: `Arc`, `Mutex`, `Send` and `Sync`](shared-state.md): why `Arc<Mutex<_>>`, lock guards,
  scoped locks, deadlocks, interior mutability, auto traits, where the `Arc` lives, `let mut guard`,
  `unwrap` vs `expect`
- [Traits](traits.md): defining and implementing, `Default`, `dyn Trait` and the composition root,
  supertraits (`Send + Sync`), async traits later
- [Ownership and borrowing](ownership-borrowing.md): borrows as checked pointers, lifetime elision,
  why getters return `&str`, `as_`/`to_`/`into_`, when a clone is needed (storing vs reading), moves are
  cheap and deep copies are visible
- [Iterators](iterators.md): `values().cloned().collect()`, laziness, reading "`Cloned<…>` is not an
  iterator"
