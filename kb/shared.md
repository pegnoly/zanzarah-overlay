# `overlay-shared`

Path: `shared/`

Library crate containing data structures shared by the CLI and the Tauri desktop backend. It depends only on `serde` (plus `serde_json` for tests).

## Public API

- `OverlayConfig` — overlay settings with `enabled: bool`, `opacity: f32`, and `hotkey: String`.
  - Implements `Default`: `enabled = true`, `opacity = 0.85`, `hotkey = "Ctrl+Shift+O"`.
  - Derives `Debug`, `Clone`, `PartialEq`, `Serialize`, and `Deserialize`.
  - Uses `#[serde(default)]` so partial JSON input falls back to field defaults.
  - `summary(&self) -> String` returns a human-readable one-line description.

## Responsibilities and boundaries

- Add types here only when they are shared by more than one consumer or belong to the common data model.
- Keep the crate independent of Tauri, CLI parsing, windowing, and UI concerns.
- Types that cross the Tauri IPC boundary must remain `Serialize` and `Deserialize`.
- Add unit tests in `shared/src/lib.rs` for serialization and behavior changes.
