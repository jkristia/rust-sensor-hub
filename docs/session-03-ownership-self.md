# Session 3: ownership and `self` in methods (2026-12-05)

Why chaining `Router::new().route(...).route(...)` works, but calling `app.route(...)` on separate lines
doesn't.

The questions I asked, and the answers.

---

## 1. Why does chaining work, but separate lines don't?

This works:

```rust
let app = Router::new()
    .route("/", get(hello))
    .route("/ping", get(pong));
```

This doesn't:

```rust
let app = Router::new();
app.route("/", get(hello));     // app MOVES into route(). The returned router is thrown away
app.route("/ping", get(pong));  // ❌ error[E0382]: use of moved value: `app`
```

It comes down to the signature of `Router::route`:

```rust
pub fn route(self, path: &str, method_router: MethodRouter<S>) -> Self
//           ^^^^                                                 ^^^^
//   takes the router BY VALUE (moves it)          returns a NEW router
```

The first parameter is `self`, not `&self` or `&mut self`.

### The three kinds of `self`

| Signature | Meaning | TS/C# analogy |
|---|---|---|
| `&self` | "Let me look at you." Read-only borrow, caller keeps it | a getter |
| `&mut self` | "Let me change you in place." Caller keeps it, now modified | `array.push(x)` |
| `self` | "Give yourself to me." The value **moves** into the method, and the caller no longer has it | (no real equivalent) |

### Why chaining works

```rust
let app = Router::new()          // Router #1
    .route("/", get(hello))      // #1 moves in, Router #2 comes out
    .route("/ping", get(pong));  // #2 moves in, Router #3 comes out
// app = Router #3
```

Each `.route()` uses up the value before it and hands back a new one. Nobody needs the old one after that.

### Why the separate-lines version fails

Two separate things go wrong:

1. **Line 2:** `app` is moved into `route()`. The router it returns, which has the route in it, isn't
   assigned to anything, so it's dropped. (The compiler warns about this via `#[must_use]`.)
2. **Line 3:** `app` no longer holds anything because it was moved on line 2. The compiler won't let you
   use it.

In TS, `app` would still point to the old object, which is like calling `str.trim()` and ignoring the
result. In Rust, the old value doesn't exist any more.

### How to write it on separate lines

Take the returned value:

```rust
// Option A: shadowing (very common in Rust)
let app = Router::new();
let app = app.route("/", get(hello));
let app = app.route("/ping", get(pong));

// Option B: mut variable, reassigned
let mut app = Router::new();
app = app.route("/", get(hello));
app = app.route("/ping", get(pong));
```

Option B is handy when routes are added conditionally: `if debug { app = app.route(...) }`.

`mut` alone isn't enough. `let mut app` followed by a bare `app.route(...)` still fails. `mut` only lets
you **reassign** the variable. It doesn't change the fact that `route` consumes `self`.

### Why axum takes `self` and not `&mut self`

- **Nothing is copied:** the router's internals are reused, not cloned.
- **The type can change.** This is the real reason. `.with_state(db)` turns a `Router<AppState>` into a
  `Router<()>`. A `&mut self` method can't change the type of the thing it points to, but a method that
  consumes `self` and returns a new value can.
- **It forces you to use the result.** You can't accidentally forget to keep the updated router.

This is the standard Rust builder pattern: `self -> Self` is everywhere in the ecosystem.

**Tip:** hover over a method in VS Code (or ⌘-click it) and look at the first parameter. `self`, `&self`
or `&mut self` tells you right away whether you need to capture the return value.

---

## 2. What does "app MOVES into route" actually mean?

### A method call is a function call

These two lines do exactly the same thing:

```rust
app.route("/", get(hello));
Router::route(app, "/", get(hello));   // the same call, written out
```

`self` is just the first parameter, and `app` is what you pass into it. So the question is: what happens
when you pass a value to a function?

### Passing a value hands over ownership

In TS, passing an object to a function **shares** it. Both sides have a reference to the same object:

```ts
const app = new Router();
route(app, "/");      // the function gets a reference
route(app, "/ping");  // fine: you still have your reference too
```

In Rust, every value has **exactly one owner**. The variable `app` owns the Router. Passing `app` to a
parameter typed `self` (or any plain type, not `&`) **gives the Router away**. The function becomes the new
owner, and `app` is an empty name the compiler won't let you use.

Like handing someone a physical object instead of showing them a photo of it:

```rust
let app = Router::new();          // you're holding the router
Router::route(app, "/", ...);     // you hand it over. Your hands are empty
Router::route(app, "/ping", ...); // ❌ "hand over the router"? You don't have it any more
```

That's what "use of moved value" means: you're using `app`, but its value was moved away on an earlier line.

### The same rule without axum

```rust
fn consume(s: String) { println!("{s}"); }   // takes ownership

let name = String::from("abc");
consume(name);   // name MOVES into consume
consume(name);   // ❌ error[E0382]: use of moved value: `name`
```

Compare with a function that only **borrows** (`&`):

```rust
fn look(s: &String) { println!("{s}"); }     // just borrows

let name = String::from("abc");
look(&name);   // lend it, get it back
look(&name);   // ✅ fine, you still own it
```

`route(self, ...)` works like `consume`: it takes, it doesn't borrow.

### Ownership comes back out through the return value

Inside `route`, axum takes the router it now owns, adds the route, and **returns** it:

```rust
let app = Router::new();
let app2 = app.route("/", get(hello));   // router goes in via `app`, comes out as `app2`
// `app`  → empty, can't use
// `app2` → owns the router (now with "/" in it)
```

In the broken version the return value isn't caught, so the router (with the route) is dropped, and
`app` is still empty for the second call.

Chaining works because each call's return value goes straight into the next call:

```rust
Router::new()            // router created
    .route("/", ...)     // goes in, comes out
    .route("/ping", ...) // goes in, comes out → assigned to app
```

### "Moved" is compile-time only

Nothing happens at runtime. The router isn't erased or copied anywhere special. It's a **compile-time
bookkeeping rule**: after the move, the compiler marks `app` as unusable. That's how Rust knows exactly who
is responsible for freeing memory, without a garbage collector.

**Exercise:** write the `consume(name)` twice example, read the full error (it points to *where* the value
was moved), then change `consume` to take `&String` and watch the error go away.

---

## 3. So is it `impl route(self: Router, ...)`?

Almost. `impl` isn't put on the function. It's a **block** that the methods live inside:

```rust
impl Router {
    pub fn route(self, path: &str, method_router: MethodRouter) -> Self {
        // ...
    }
}
```

Inside an `impl Router` block:

- `Self` (capital S) is an alias for the type, here `Router`.
- `self` (lowercase) is the first parameter, and it's shorthand:

| You write | It means |
|---|---|
| `self` | `self: Self` → `self: Router` (takes ownership) |
| `&self` | `self: &Self` → `self: &Router` (borrows) |
| `&mut self` | `self: &mut Self` → `self: &mut Router` (borrows mutably) |

The long form `fn route(self: Self, ...)` also compiles. Nobody writes it, but it shows that `self` really
is just a typed parameter.

(Real axum is `impl<S> Router<S>`, with a generic for app state that comes up with `.with_state()`. Same
idea.)

**C# comparison:** very close to an extension method:

```csharp
public static Router Route(this Router self, string path, ...)
```

`this Router self` is a normal first parameter you can call with dot syntax. The difference is that in C#
`self` is a shared reference, while in Rust plain `self` means the value is **moved in**.

---

## 4. Summary: there are no classes

- A **`struct`** holds only data.
- An **`impl` block** attaches functions to that type.
- **`app.route(x)`** is just nicer syntax for `Router::route(app, x)`.

There's no "object with methods inside it". You pass a value to a function, and the normal ownership rules
apply, the same as for any other argument.

A method call only moves the value when the method takes plain `self`. For `&self` and `&mut self`, Rust
**borrows automatically** with dot syntax:

```rust
let v = vec![1, 2, 3];
v.len();   // len(&self): really Vec::len(&v), auto-borrowed, v still yours
v.len();   // ✅ fine
```

Always check the signature:

- `self`: the value is moved in, so capture what comes back.
- `&self` / `&mut self`: borrowed, so you keep your variable.
