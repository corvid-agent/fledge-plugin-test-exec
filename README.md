# fledge-plugin-test-exec

WASM plugin that tests the `exec` capability for [fledge](https://github.com/CorvidLabs/fledge).

Verifies that WASM plugins can execute host commands via `fledge::exec` when granted `exec = true`, and that other capabilities (filesystem, network, process spawn) remain blocked.

## Install & Run

```bash
fledge plugins install CorvidLabs/fledge-plugin-test-exec
fledge plugins run test-exec
```

## Requirements

- [fledge](https://github.com/CorvidLabs/fledge) with WASM runtime support
- `wasm32-wasip1` Rust target: `rustup target add wasm32-wasip1`
