# fledge-plugin-test-exec

WASM test plugin for the [fledge](https://github.com/CorvidLabs/fledge) `exec` capability.

## What it tests

Verifies that WASM plugins can execute host commands through the `fledge::exec` host import when granted `exec = true` in `plugin.toml`. Runs the following test cases:

- **Basic exec** -- `echo` returns correct stdout
- **Exit codes** -- `true` returns 0, `false` returns non-zero
- **Stderr capture** -- stderr output is included in the response
- **Multiline output** -- multi-line command output is preserved
- **Pipes and shell features** -- pipe chains and shell arithmetic work
- **Negative tests** -- filesystem, network, and direct process spawn are all blocked (only `exec` is granted)

## Capability exercised

```toml
[capabilities]
exec = true
store = false
metadata = false
filesystem = "none"
network = false
```

## Install and run

```bash
fledge plugins install corvid-agent/fledge-plugin-test-exec
fledge plugins run test-exec
```

## Build from source

```bash
rustup target add wasm32-wasip1
cargo build --target wasm32-wasip1 --release
```

The compiled WASM binary is written to `target/wasm32-wasip1/release/test-exec.wasm`.
