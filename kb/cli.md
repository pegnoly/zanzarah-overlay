# `overlay-cli`

Path: `cli/`

Minimal standalone CLI binary depending on `overlay-shared` and `serde_json`.

## Current behavior

- `cli/src/main.rs` creates `OverlayConfig::default()` and prints it as pretty JSON to stdout.
- Serialization failures are printed to stderr and exit with status code 1.
- There is no argument parser or configuration file loading yet.

## Commands

Run from the repository root:

```sh
cargo run -p overlay-cli
cargo build -p overlay-cli
```

The binary is written to the workspace `target/debug/` directory.
