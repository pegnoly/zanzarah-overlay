# `overlay-shared`

Path: `shared/`

Library crate containing the data model and configuration shared by the CLI and the Tauri desktop backend. It has no dependency on Tauri, CLI parsing/windowing, or UI code.

## Dependencies

`serde`, `serde_repr`, `serde_json`, `sea-orm` (SQLite/serde_json), `thiserror`, `restructed`, and `strum` (derive). Workspace-level versions live in the root `Cargo.toml`.

## Public API

Exposed through `overlay_shared::prelude` (models) and `overlay_shared::error`.

### Configuration

- `OverlayConfig` — overlay settings with `enabled: bool`, `opacity: f32`, and `hotkey: String`.
  - Implements `Default`: `enabled = true`, `opacity = 0.85`, `hotkey = "Ctrl+Shift+O"`.
  - Derives `Debug`, `Clone`, `PartialEq`, `Serialize`, and `Deserialize`.
  - Uses `#[serde(default)]` so partial JSON input falls back to field defaults.
  - `summary(&self) -> String` returns a human-readable one-line description.

### Wizform model (`models/wizform.rs`)

- `WizformElementType` — `#[repr(i32)]` enum (`None = -1`, `NeutralOne = 0`, `Nature = 1` through `Custom5 = 18`; `Nature` is `Default`).
  - Serde uses `serde_repr`, so values cross Tauri IPC as integers matching the Rust discriminants.
  - SeaORM active enum stored as SQLite `Integer`; derives `EnumIter`, `FromRepr`.
- `Model` / `WizformModel` — SeaORM entity for table `wizforms` with fields `id, element, magics, number, hp, speed, defense, attack, evolution_form, evolution_name, previous_form, previous_form_name, evolution_level, exp_modifier, enabled, description, name`.
  - Uses `restructed::Models` with `#[view(WizformDTO, omit(id), ...)]`, which generates `WizformEntity`, `WizformActiveModel`, `WizformColumn`, `WizformDTO`, etc. for database and parser code.

### Magic model (`models/magic.rs`)

- `MagicElementType` — `#[repr(i32)]` enum (`None = 0` through `Error = 14`, `None` default), stored as SQLite `Integer`. Serde uses default externally tagged variant-name strings (`"Nature"`, etc.).
- `MagicSlotModel` (`first_element`, `second_element`, `third_element`), `Magic` (level plus active/passive slots), and `Magics` (`types: Vec<Magic>`). These derive `FromJsonQueryResult` so SeaORM can map them from JSON columns.

### Other

- `models/text.rs` currently exists but is empty.
- `error::CommonError` — shared `thiserror` error enum wrapping `serde_json::Error`, `std::io::Error`, and `sea_orm::error::DbErr`.

## Responsibilities and boundaries

- Add types here only when they are shared by more than one consumer or belong to the common data model.
- Keep the crate independent of Tauri, CLI parsing, windowing, and UI concerns.
- Types that cross the Tauri IPC boundary must remain `Serialize` and `Deserialize`; keep the TypeScript enums/interfaces in `desktop/src/types/models.ts` in sync.
- Add unit tests in `shared/src/lib.rs` for serialization and behavior changes.
