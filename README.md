# sensor-hub

A project for learning Rust. I'm building it one small step at a time.

## The goal

A home sensor hub:

- a **Rust REST backend** (axum + tokio) that collects sensor readings
- **mock sensors** running as background tasks
- **SQLite** storage for history
- an **Angular UI** with current values, charts and, later, a live feed
- stretch goal: a real temperature sensor on a **Raspberry Pi Pico W**, posting readings over Wi-Fi

The full roadmap is in [PLAN.md](PLAN.md).

## Who does what

- **Me (a human):** I write all the code. Every line, typo and questionable variable name (`xya`) is mine.
- **Claude (the AI):** my tutor. It explains concepts, translates compiler errors into plain language,
  suggests the next small step and reviews what I wrote, but it doesn't write the Rust for me. It's
  endlessly patient, even the fourth time I ask about ownership.

The questions I asked along the way, and the answers, are in [docs/](docs/README.md).

## Running it

```sh
cargo run
# then: curl http://localhost:3000/ping
```

Or open [api.rest](api.rest) with the VS Code REST Client extension.
