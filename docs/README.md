# Session notes

Questions asked while learning, and the explanations. One file per session.

- [Session 2: structs, serde and strings](session-02-structs-serde-strings.md): `derive`, struct literals,
  integer types, `Reading::new`, `String` vs `&str`, reading a mismatched-types error
- [Session 3: ownership, `self`, debugging and the module split](session-03-ownership-debugging-modules.md):
  why `.route()` chaining works but separate calls don't, moves vs borrows, `self` / `&self` / `&mut self`,
  CodeLLDB + rebuild on restart, `derive(Debug)` and E0277, `print!` buffering, `Reading::new`, clippy

## Topic notes

Notes on one topic, added to across sessions as new questions come up.

- [Visibility: `pub`, private and modules](visibility.md): private by default, module-based privacy,
  `pub(crate)`, private struct fields, trait impl methods
- [Modules: `mod`, `use` and project structure](modules.md): declared not discovered, `mod` once in the
  parent vs `use` anywhere, `crate::`/`super::`, `routes.rs` vs `mod.rs`, re-exports (`models.rs` ≈ `index.ts`),
  combining route modules (`merge` vs `nest`)
