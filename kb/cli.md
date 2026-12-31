# `overlay-cli`

Path: `cli/`

Data-import CLI that parses Zanzarah game resources into the SQLite database and icon bitmaps consumed by the desktop overlay. It depends on `overlay-shared`, `serde`, `serde_json`, `tokio`, `sea-orm`, `thiserror`, plus parsing/encoding crates (`binary-reader`, `bmp`, `base64`, `encoding_rs`, `itertools`, `hex`).

## Current behavior (`cli/src/main.rs`)

- Reads `cli-config.json` from the executable directory (`std::env::current_exe()?.parent()`). `Config` contains `directory` (game install path), `name_plugins`, `desc_plugins`, and optional `items`.
- Loads parsed scripts from the hardcoded path `D:\zanzarah-scripts.json` and location entries from `<exe dir>\locations.json`.
- Runs `ParseProcessor` (in `cli/src/parser/`):
  - `parse_texts` reads game text resources into the processor's lookup tables.
  - `parse_wizforms` reads wizform definitions, applies name/description plugins, extracts 40x40 icons from `Resources\Bitmaps\WIZ000T.BMP`, and writes `<exe dir>\icons\{number}.bmp`. Returns `Vec<WizformDTO>`.
  - `parse_locations` resolves location data and links wizforms; script/item parsing helpers also exist (`parse_scripts`, item icon code is currently commented out).
- Connects to `<exe dir>\overlay-data\db.db` with SQLite `mode=rwc` and bulk-inserts wizforms via `DbConnector::insert_wizforms_bulk`, using a `WizformsOnConflictBuilder` upsert `ON CONFLICT` clause cached per `OnConflictType`.
- Parsing plugins (`parser/plugins.rs`): `NamePluginType` (`SymbolResolver(SymbolRemover)`, `NullDetector(NullCharDetector)`) and `DescPluginType` (`DescCleaner`), applied to extracted names/descriptions.

## Commands

Run from the repository root:

```sh
cargo run -p overlay-cli
cargo build -p overlay-cli
```

The binary is written to the workspace `target/debug/` directory. Running it requires `cli-config.json`, `locations.json`, `D:\zanzarah-scripts.json`, and the game resources to exist at the expected paths.
