# Rustpad

**Rustpad** is an _efficient_ and _minimal_ open-source collaborative text
editor based on the operational transformation algorithm. It lets users
collaborate in real time while writing code in their browser. Rustpad can be
self-hosted as a single executable with optional SQLite persistence.

The server is written in Rust using the
[warp](https://github.com/seanmonstar/warp) web server framework and the
[operational-transform](https://github.com/spebern/operational-transform-rs)
library. We use [wasm-bindgen](https://github.com/rustwasm/wasm-bindgen) to
compile text operation logic to WebAssembly code, which runs in the browser. The
frontend is written in TypeScript using [React](https://reactjs.org/) and
interfaces with [Monaco](https://github.com/microsoft/monaco-editor), the text
editor that powers VS Code.

Architecturally, client-side code communicates via WebSocket with a central
server that stores in-memory data structures. This makes the editor very fast,
allows us to avoid provisioning a database, and makes testing much easier. By
default, documents are lost when the server restarts or after 24 hours of
inactivity. With SQLite persistence enabled, Rustpad reloads saved documents
when someone opens them again.

## Development setup

To run this application, you need to install Rust, `wasm-pack`, and Node.js.
Then, build the WebAssembly portion of the app:

```
wasm-pack build rustpad-wasm
```

When that is complete, you can install dependencies for the frontend React
application:

```
npm install
```

Next, compile and run the backend web server:

```
cargo run
```

While the backend is running, open another shell and run the following command
to start the frontend portion.

```
npm run dev
```

Open the local URL printed by Vite (usually `http://localhost:5173`) in your
browser. The page updates as you edit the frontend.

## Testing

To run integration tests for the server, use the standard `cargo test` command.
For the WebAssembly component, you can run tests in a headless browser with

```
wasm-pack test --chrome --headless rustpad-wasm
```

## Configuration

Although the default behavior of Rustpad is to store documents solely in memory
and collect garbage after 24 hours of inactivity, this can be configured by
setting the appropriate variables. The application server looks for the
following environment variables on startup:

- `EXPIRY_DAYS`: An integer corresponding to the number of days that inactive
  documents are kept in memory before being garbage collected by the server
  (default 1 day).
- `SQLITE_URI`: A SQLite connection string used for persistence. If provided,
  Rustpad will snapshot document contents to a local file, which enables them to
  be retained between server restarts and after their in-memory data structures
  expire. (When deploying a Docker container, this should point to the path of a
  mounted volume.)
- `PORT`: Which local port to listen for HTTP connections on (defaults to 3030).
- `BIND_ADDR`: IP address to listen on (defaults to `0.0.0.0`).
- `RUST_LOG`: Directives that control application logging, see the
  [env_logger](https://docs.rs/env_logger/#enabling-logging) docs for more
  information.

## Deployment

### Standalone binary

From the repository root, build the browser assets:

```sh
wasm-pack build rustpad-wasm -- --locked
npm ci
npm run check
npm run build
```

Then compile the server for the platform where it will run.

**For the current platform**, run:

```sh
cargo build --locked --release -p rustpad-server
```

The executable is `target/release/rustpad-server`.

**For x86-64 Linux from macOS**, install Zig and `cargo-zigbuild`, then run:

```sh
rustup target add x86_64-unknown-linux-musl
cargo zigbuild --locked --release -p rustpad-server --target x86_64-unknown-linux-musl
```

The resulting executable is `target/x86_64-unknown-linux-musl/release/rustpad-server`.

Copy the executable to the deployment host and run it from any directory.
It contains the editor, language workers, and WebAssembly.

All code is licensed under the <a href="LICENSE">MIT license</a>.
