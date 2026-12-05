# axum handlers and extractors

A topic note, added to as more questions come up. First written in session 3 (2026-12-05).

How route groups are combined (`merge` vs `nest`, `routes.rs`) is in [modules.md](modules.md),
section 8.

---

## 1. Extractors: the parameters are the configuration

In axum, **a handler's parameters say what it needs from the request**. axum fills them in before
calling it:

```rust
#[axum::debug_handler]
async fn create_readings(Json(reading): Json<Reading>) -> &'static str {
    println!("create_readings {:?}", reading);
    "alrity"
}
```

- `Json<Reading>` as a **parameter**: parse the request body as JSON into a `Reading`. The same type
  as a **return value** works the other way (Rust → JSON).
- `Json(reading)` in the parameter is **destructuring**: it unwraps the wrapper and gives `reading`
  directly, like `function f({ body }: Req)` in TS.
- C# comparison: ASP.NET's `[FromBody] Reading reading`, except the type alone decides where the data
  comes from.

| Extractor | Gets | When |
|---|---|---|
| `Json<T>` | the request body, parsed (`T: Deserialize`) | session 3 |
| `State<T>` | shared app data | stage 3b |
| `Path<T>` | `{id}` in the URL | stage 3c |
| `Query<T>` | `?window=1h` | stage 8 |

---

## 2. Pass the function, don't call it

```rust
.route("/", post(create_readings(json)))   // ❌ calls the function right now
.route("/", post(create_readings))         // ✅ passes the function
```

`post(...)` wants **the handler function itself**, so axum can call it *later*, once per request, with
values it extracts from that request. While the router is being built, there's no request yet. You don't
supply arguments: axum works them out from the parameter types.

Same as in TS:

```ts
button.addEventListener("click", handleClick);    // ✅ pass the function
button.addEventListener("click", handleClick());  // ❌ calls it now, passes the result
```

The errors that came out of the wrong version:

- `E0425: cannot find value 'json'`: there's no variable `json`. The compiler's suggestion (`Json`) was
  a red herring.
- `E0277: the trait Handler<_, _> is not implemented for impl Future<Output = &'static str>`: calling
  an `async fn` doesn't run it. It returns a **`Future`** (≈ a `Promise` that hasn't started), and a
  future isn't a handler.

---

## 3. "not a `Handler`": how to debug

```
error[E0277]: the trait bound `fn(Json<_>) -> _ {create_readings}: Handler<_, _>` is not satisfied
  = note: Consider using `#[axum::debug_handler]` to improve the error message
```

Meaning: "this function doesn't qualify as an axum handler". It qualifies only when:

1. **every parameter** is an extractor axum can build. `Json<T>` needs `T: Deserialize`.
2. **the return type** implements `IntoResponse`. `&'static str`, `String` and `Json<T>` (with
   `T: Serialize`) do.

The compiler only sees the last link in the chain ("not a `Handler`"), so the message is vague. In
session 3 the real cause was that `Reading` didn't derive `Deserialize`.

### `#[axum::debug_handler]`

An attribute macro that checks each parameter and the return type separately and reports the real
cause. Put it directly above the **handler function** (not on the `.route(...)` line):

```rust
#[axum::debug_handler]
async fn create_readings(Json(reading): Json<Reading>) -> &'static str { ... }
```

It needs axum's `macros` feature, once:

```sh
cargo add axum -F macros
# Cargo.toml: axum = { version = "0.8.9", features = ["macros"] }
```

No runtime cost. Keep it on while developing, or remove it once the handler compiles.

---

## 4. REST: which URL for "add a reading"?

| URL | Meaning |
|---|---|
| `POST /api/sensors` | normally "create a sensor" |
| `POST /api/readings` | add a reading (sensor id in the body) |
| `POST /api/sensors/{id}/readings` | add a reading *to* sensor `{id}` (needs `Path`, stage 3c) |

For now the project uses `POST /api/sensors` (route `"/"` in `sensor_routes()`). Revisit when `Path`
arrives.

---

## 5. Testing with an `.http` / `.rest` file

`api.rest` in the project root holds requests for the VS Code REST Client extension:

```http
@host = http://localhost:3000

###
POST {{host}}/api/sensors
Content-Type: application/json

{ "sensorId": "kitchen", "value": 21.5, "unitLocation": "west wing" }
```

Ways to break it, to see axum's automatic rejections (no validation code written): remove the
`Content-Type` header, send invalid JSON, a wrong type (`"value":"hot"`), a missing field, an extra field.
