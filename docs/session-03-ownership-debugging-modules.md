# Session 3: ownership, `self`, debugging and the module split (2026-12-05)

Ownership and `self` in methods, setting up the VS Code debugger, `Debug` and printing, writing
`Reading::new`, and splitting `main.rs` into modules.

Several topics from this session have their own notes, which grow across sessions:
[visibility.md](visibility.md), [modules.md](modules.md), [serde.md](serde.md) and
[axum-handlers.md](axum-handlers.md).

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

---

## 5. Debugger setup: CodeLLDB or LLDB DAP?

**CodeLLDB** (`vadimcn.vscode-lldb`) is the standard choice for Rust:

- it understands Cargo, so it can build before debugging and find the binary
- it ships with Rust formatters: `String`, `Vec`, `HashMap` show their contents in the Variables panel
- rust-analyzer's "▶ Debug" links above `main` use it

LLDB DAP is LLVM's own extension. It works, but it's more bare-bones for Rust.

### Restart should rebuild

CodeLLDB's `"cargo"` block in `launch.json` builds once, when the configuration is first resolved, so
⇧⌘F5 relaunched the old binary. The fix: a separate build task that runs before every launch.

```jsonc
// .vscode/tasks.json
{ "label": "cargo build", "type": "shell", "command": "cargo",
  "args": ["build", "--bin=sensor-hub"], "problemMatcher": ["$rustc"] }

// .vscode/launch.json
{ "type": "lldb", "request": "launch", "name": "Debug sensor-hub",
  "preLaunchTask": "cargo build",
  "program": "${workspaceFolder}/target/debug/sensor-hub" }
```

Workflow: edit, save, ⇧⌘F5. The server stops, rebuilds and starts again, and breakpoints keep working.

- Only one process can hold port 3000: the debugger **or** `cargo run`, not both.
- Breakpoints in `async fn` work as usual. Stepping *out* of a handler lands in tokio/axum internals, so
  press F5 to continue instead.

### No `nodemon` + auto-attach

Node can restart on save and re-attach the debugger automatically (`"restart": true`). CodeLLDB has no
equivalent. `bacon run` (or the older `cargo watch -x run`) rebuilds and restarts on save, but without
the debugger. With a debugger, Rust's loop is "save, then restart with one key".

---

## 6. `#[derive(Debug)]` goes on the type, not the function

`derive` generates a trait implementation **for a type** (struct or enum). A function isn't a type, so
it can't derive anything. Add `Debug` to the existing list on the struct:

```rust
#[derive(Debug, Serialize)]
struct Reading { ... }
```

`{:?}` in `println!("{:?}", result)` means "format with the `Debug` trait", so `Reading` must implement
it, just as `Json(result)` needs `Serialize`. Without it:

```
error[E0277]: `Reading` doesn't implement `Debug`
```

E0277 means "this type doesn't implement a required trait". It's common, for example when an axum
handler's return type doesn't implement `IntoResponse`.

`String` and `f64` print without anything extra because the standard library implements `Debug` for
them. A derived `Debug` calls `Debug` on each field in turn.

- `{:#?}` pretty-prints.
- `dbg!(expr)` prints file, line, expression and value to stderr, then **returns** the value, so it can
  wrap an expression in place: `Json(dbg!(Reading { ... }))`. For temporary checks only.

---

## 7. `print!` printed nothing

Rust's stdout is **line-buffered**: text is collected in memory and sent to the terminal when a newline
appears (or on flush, or when the buffer is full). Each terminal write is a system call, so batching is
faster.

- `println!` adds `\n`, so the line goes out right away.
- `print!` adds nothing, so the text waits in the buffer.

In a short program the buffer is flushed on exit. A server never exits, so the text waits until something
else prints a newline.

To print without a newline, flush yourself:

```rust
use std::io::Write;   // brings the `flush` method into scope

print!("working...");
std::io::stdout().flush().unwrap();
```

`use std::io::Write` is needed because `flush` is a method of the `Write` **trait**, and trait methods are
only callable when the trait is in scope.

`eprintln!` / `eprint!` write to **stderr**, which isn't buffered. Convention: stdout for program output,
stderr for logs and diagnostics. Later this is replaced by `tracing`.

TS comparison: `console.log` ≈ `println!`, `process.stdout.write("x")` ≈ `print!`.

---

## 8. Is a named result variable free?

```rust
let result: Reading = Reading { ... };   // a line to set a breakpoint on
Json(result)
```

Yes, in practice:

- **Release build:** the optimizer removes the variable completely. Same machine code as
  `Json(Reading { ... })`.
- **Debug build:** `result` gets a stack slot, and moving it into `Json` copies 32 bytes (the `String`'s
  ptr/len/capacity + the `f64`). The heap text isn't copied. A few nanoseconds.
- **The `: Reading` annotation** exists only at compile time and produces no code.

Debuggers don't show return values well, so a named variable is the practical way to inspect them. This
is my preferred style.

---

## 9. Writing `Reading::new`

```rust
impl Reading {
    pub fn new(sensor: &str, value: f64) -> Self {
        let reading: Reading = Reading {
            sensor: sensor.to_string(),
            value,               // shorthand for `value: value`, like TS object literals
        };
        reading
    }
}
```

- **No `self` parameter:** no `Reading` exists yet when `new` is called. A function in an `impl` block
  without `self` is an **associated function** ≈ C# `static`. Call it with `Reading::new(...)` (`::`,
  not `.`).
- `new` is a naming convention, not a keyword. Rust has no built-in constructors.
- Taking `&str` means callers can pass a literal directly: `Reading::new("abc", 1.23)`. With `String`
  they'd have to write `Reading::new("abc".to_string(), 1.23)`.

### `self` is a keyword

`let self: Reading = ...` doesn't compile:

```
error: expected identifier, found keyword `self`
```

Like `this` in C#/TS, `self` is reserved. It only means something as a method's first parameter. The
usual name for the variable is the type name in lowercase: `reading`.

### `return` at the end isn't idiomatic

`return reading;` on the last line works, but the usual style is the bare last expression `reading`
(no `return`, no `;`). `return` is kept for **early** exits. A breakpoint on the bare `reading` line
works the same.

---

## 10. `cargo clippy`

Clippy is Rust's official **linter** (≈ ESLint), included with Rust. It compiles like `cargo check`, then
runs hundreds of extra lints for non-idiomatic, needlessly complicated or likely-buggy code. Each warning
links to an explanation. `cargo clippy --fix` applies suggestions.

Tested on three variants of the same function:

```rust
fn annotated(v: f64) -> R { let x: R = R { v }; x }        // ✅ no warning
fn plain(v: f64)     -> R { let x = R { v }; x }           // ⚠️ let_and_return
fn ret(v: f64)       -> R { let x: R = R { v }; return x; } // ⚠️ needless_return
```

- `needless_return` warns about `return` on the last line.
- `let_and_return` warns about "bind to a variable, then return it", **unless the variable has a type
  annotation**: then clippy assumes it's there on purpose.

So the preferred style (named, annotated, returned as the last expression) passes clippy.

Make rust-analyzer run clippy on save, so warnings show as squiggles (`.vscode/settings.json`):

```json
"rust-analyzer.check.command": "clippy"
```

---

## 11. Splitting `main.rs` into modules

The module system got its own topic note: **[modules.md](modules.md)**. It covers `mod` vs `use`, how
`mod x;` finds its file, `routes.rs` vs `mod.rs`, re-exports (`models.rs` ≈ `index.ts`) and combining
route modules in `routes.rs`.

Points from this session that were specific to the routes:

- **Where a route ends up is decided by how `app()` (first named `router()`) combines the groups**, not by its file:
  `.merge(health_routes())` keeps `/health` at the root, `.nest("/api/sensors", ...)` would put it at
  `/api/sensors/health`.
- **Server health isn't sensor health.** `/health` and `/ping` answer "is the server up?" (used by load
  balancers, Docker, Kubernetes), so they stay at the root in `health.rs`. A status endpoint for one
  sensor (`/api/sensors/{id}/...`) belongs in `sensors.rs`.
- **Private fields still worked:** `Reading`'s fields stayed private, other modules use `pub fn new`,
  and `#[derive(Serialize)]` still works (see [visibility.md](visibility.md), section 2).

---

## 12. Step 3a: `POST` with a JSON body

The first handler that takes input. The full explanations are in the topic notes; these were the
questions.

**"Should the POST not be on `/api/sensors` when I added it to `sensor_routes`?"** Yes: `.route("/", ...)`
inside `sensor_routes()`, nested at `/api/sensors`, gives `POST /api/sensors`. Whether that's the best
REST URL is a separate question ([axum-handlers.md](axum-handlers.md), section 4).

**"What do I need to return, because it's complaining?"** The return type (`&'static str`) was fine. The
bug was `post(create_readings(json))`: calling the handler instead of passing it
([axum-handlers.md](axum-handlers.md), section 2).

**"the trait `Handler<_, _>` is not implemented… no idea."** `Json<Reading>` needs
`Reading: Deserialize`. axum only reports "not a handler"
([axum-handlers.md](axum-handlers.md), section 3).

**"Where do I add `#[axum::debug_handler]`?"** Directly above the handler function, after enabling
axum's `macros` feature ([axum-handlers.md](axum-handlers.md), section 3).

**"So I have to add `Deserialize`?"** Yes. And `for<'de> Deserialize<'de>` in the error is the reason the
fields are `String` and not `&str` ([serde.md](serde.md), section 2).

**"How do I make a field optional?"** `Option<T>`. serde turns a missing field into `None`
([serde.md](serde.md), section 3). A reading without a value doesn't make sense, so `value` stays
required and the optional field is `unit_location`.

**"Camel, Pascal or snake case for fields?"** `snake_case` in Rust, and `#[serde(rename_all = "camelCase")]`
for the JSON the Angular UI will see ([serde.md](serde.md), section 4).
