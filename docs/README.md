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
- [Session 6: `Option`, `Result`, and the `SensorId` newtype](session-06-option-result-sensorid.md):
  `GET /{id}/latest`, returning a reference from behind a lock, `clone` vs `cloned`, `match` / `if let` /
  `let … else`, `match` as an expression, validated slug ids, newtypes and tuple structs, `Display`,
  `Eq + Hash` for map keys, newtypes in JSON
- [Session 7: `SensorId` validation, attributes, and the first unit tests](session-07-validation-attributes-tests.md):
  validating with `chars().all`, `&str` → `String` with `.into()`, associated consts, `usize` vs `u32`,
  `format!` args, rejecting at deserialization with `TryFrom` + `#[serde(try_from)]`, `todo!()` and `!`,
  a misleading E0425 hint, attributes vs decorators, proc macros (shelved), unit tests + Test Explorer,
  test files next to the source with `#[path]`, no Jasmine hooks
- [Session 8: `Path<SensorId>`, passing by value, and the first `ApiError`](session-08-path-ownership-apierror.md):
  validating the URL with the extractor, `&T` vs `T` parameters, what a move copies, the JSON error
  body, how axum calls `into_response`, `match self` arms, data in variants, E0308 from an annotation,
  `Display` (E0277), one `impl` block per trait
- [Session 9: `From<PathRejection>` and the `ApiPath` extractor](session-09-custom-rejections.md):
  the end goal (one JSON error shape), why extractor errors bypass the handler, `From`, a match arm
  that returns the rejection's status and text, `#[derive(FromRequestParts)]`, parts vs body

## Topic notes

Notes on one topic, added to across sessions as new questions come up.

- [Visibility: `pub`, private and modules](visibility.md): private by default, module-based privacy,
  `pub(crate)`, private struct fields, trait impl methods, getter vs `pub` field, dead code in binaries
- [Modules: `mod`, `use` and project structure](modules.md): declared not discovered, `mod` once in the
  parent vs `use` anywhere, siblings via the parent, `crate::`/`super::`, `routes.rs` vs `mod.rs`, file
  names, re-exports (`models.rs` ≈ `index.ts`), combining route modules (`merge` vs `nest`), storage vs state
- [serde: JSON in and out](serde.md): `Serialize`/`Deserialize`, `for<'de>` and why `String`,
  `Option<T>` for optional fields, `snake_case` vs `rename_all = "camelCase"`, newtypes in JSON, derived
  `Deserialize` skips the constructor, `try_from`
- [axum handlers and extractors](axum-handlers.md): extractors as parameters, pass the function don't call
  it, debugging "not a `Handler`" with `#[axum::debug_handler]`, REST URLs, `api.rest`, default rejections
  and custom errors (plan), `AppState`/`State<T>`/`Router<S>`, several methods on one path, return types,
  what a POST returns, `StatusCode` as a newtype, `Path` params and returning a 404 with `Result`,
  `ApiError` + `IntoResponse` with a JSON body, custom rejections with an `ApiPath` extractor, parts vs body
- [Shared state: `Arc`, `Mutex`, `Send` and `Sync`](shared-state.md): why `Arc<Mutex<_>>`, lock guards,
  scoped locks, deadlocks, interior mutability, auto traits, where the `Arc` lives, `let mut guard`,
  `unwrap` vs `expect`
- [Traits](traits.md): defining and implementing, `Default`, `dyn Trait` and the composition root,
  supertraits (`Send + Sync`), async traits later, `Display` vs an inherent `to_string`, `PartialEq` /
  `Eq` / `Hash` for map keys, one `impl` block per trait (blocks aren't scopes), implementing
  `IntoResponse`, `From` / `Into` conversions
- [Ownership and borrowing](ownership-borrowing.md): borrows as checked pointers, lifetime elision,
  why getters return `&str`, `as_`/`to_`/`into_`, when a clone is needed (storing vs reading), moves are
  cheap and deep copies are visible, why a reference can't escape a lock guard, `&T` vs `&mut T` vs `T`
  parameters, what a move copies
- [Iterators](iterators.md): `values().cloned().collect()`, laziness, reading "`Cloned<…>` is not an
  iterator"
- [`Option` and `Result`](option-result.md): no null, no exceptions, checking isn't unpacking, `match` as
  an expression, `if let`, `let … else` (Swift's `guard`), which to use when, `ok_or` / `map`,
  `clone` vs `cloned`, `ok_or` + `?` (early return, why it beats nested `match`, not TS `?.`), when
  `expect` is fine
- [Strings: formatting and manipulation](strings.md): `&str` vs `String` and converting, `format!`
  placeholders and specs (width, precision, alignment, bases), inline args take identifiers only,
  `Display`, building strings, UTF-8 length/indexing/slicing, searching, splitting, trimming, replacing,
  case, iterating chars, parsing numbers, what allocates
- [Enums](enums.md): enums with data vs C# enums and TS discriminated unions, the three variant shapes,
  exhaustive `match`, `if let` / `let … else` / `matches!`, methods and traits on enums (`match self`),
  enums in JSON (`tag`, `rename_all`), enums as error types, size, `as` casts, closed vs open sets
- [Testing](testing.md): `#[test]` and asserts, unit vs integration tests, this project's
  `foo.test.rs` + `#[path]` layout, testing serde with `serde_json` (dev-dependency, raw strings,
  turbofish), Rust equivalents of Jasmine hooks, Test Explorer and debugging in VS Code
- [Newtypes: `SensorId`](newtypes.md): parse, don't validate, slug vs assigned ids, tuple structs,
  `as_str()`, as a map key, `Reading::new` takes a `SensorId`, the validation rules, `Path<SensorId>`,
  `Display`
