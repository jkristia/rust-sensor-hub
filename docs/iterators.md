# Iterators

A topic note, added to as more questions come up. First written in session 5 (2026-12-09), for
`MemoryStore::all()`. More to come in stage 8 (min/max/avg over a window).

---

## 1. From a map to a `Vec`

```rust
map.values()      // iterator of &Reading   (borrows into the map)
   .cloned()      // iterator of Reading    (clones each one)
   .collect()     // gathers them into a collection; the type comes from the return type (Vec<Reading>)
```

TS equivalent: roughly `[...map.values()].map(r => structuredClone(r))`.

- Rust iterators are **lazy**. Each adapter (`cloned`, `map`, `filter`…) is a small struct that wraps
  the previous step. Nothing runs until something pulls values through, here `collect()`.
- `collect()` can build many collection types (`Vec`, `HashMap`, `String`…). It picks the one the
  context asks for, here the function's return type `Vec<Reading>`. Without context you write
  `collect::<Vec<_>>()` (the "turbofish").

### Why clone, not return references?

The references would point into the map, which is behind the `MutexGuard`. When `all()` returns, the
guard is dropped and the lock released, so the references would outlive the lock. The compiler doesn't
allow that. Owned copies are safe. → [shared-state.md](shared-state.md), section 8.

---

## 2. Reading the error: "`Cloned<…>` is not an iterator"

Before `Reading` derived `Clone`:

```
error[E0599]: `Cloned<std::collections::hash_map::Values<'_, String, Reading>>` is not an iterator
  --> src/storage/memory.rs:34:31
   |
34 |         map.values().cloned().collect()
   |                               ^^^^^^^ `Cloned<…>` is not an iterator
   = note: the following trait bounds were not satisfied:
           `Cloned<std::collections::hash_map::Values<'_, String, Reading>>: Iterator`
```

The word "Clone" isn't in it. How to decode it:

1. `.cloned()` returns an adapter struct, `Cloned<Values<…>>`.
2. std implements `Iterator` for `Cloned` **conditionally**, roughly:

   ```rust
   impl<'a, I, T: Clone> Iterator for Cloned<I>
   where
       I: Iterator<Item = &'a T>,
   ```

   "Only if the items can be cloned." `Reading` wasn't `Clone`, so the impl didn't apply.
3. `collect` is an `Iterator` method. No `Iterator` impl → no `collect` → **E0599** ("no method found").

**Lesson:** "X is not an iterator" / "doesn't implement trait Y" for a type that obviously should means a
conditional impl wasn't met. Look one level down, at a type parameter. Fix: `#[derive(Clone)]` on
`Reading`.
