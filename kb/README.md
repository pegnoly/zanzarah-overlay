# Zanzarah Overlay — Project Overview

Zanzarah Overlay is a single Cargo workspace containing three Rust projects. The CLI and the desktop app are separate build targets, and both reuse the shared library crate for the common data model (including SeaORM entities for the SQLite database). The CLI parses Zanzarah game resources into `overlay-data/db.db` and extracted wizform icons; the desktop app reads that database and renders an in-game overlay.

## Workspace layout

| Path | Package | Kind | Purpose |
| --- | --- | --- | --- |
| `shared/` | `overlay-shared` | library | Common serializable data structures and SeaORM models used by the CLI and desktop backend. |
| `cli/` | `overlay-cli` | binary | Data-import CLI that parses game resources, extracts icons, and populates the SQLite database. |
| `desktop/src-tauri/` | `overlay-desktop` | Tauri app backend | Rust backend for the desktop application. |
| `desktop/` | `overlay-desktop` (npm) | React + TypeScript frontend | Vite frontend with Tailwind CSS v4 and shadcn/ui. |

## Dependency graph

- `overlay-cli` depends on `overlay-shared`.
- `overlay-desktop` depends on `overlay-shared`.
- `overlay-cli` and `overlay-desktop` do not depend on each other.
- `overlay-shared` has no dependency on Tauri, the CLI, or the desktop app.

## Build model

- The workspace root owns `Cargo.toml`, `Cargo.lock`, and the shared `target/` directory.
- The CLI builds independently with `cargo build -p overlay-cli` or `cargo run -p overlay-cli`.
- The desktop app builds independently through the Tauri CLI from `desktop/` (`npm run tauri build`), which builds the Vite frontend and the `overlay-desktop` Rust crate.
- All three Rust packages can be verified together from the root with `cargo check --workspace`, `cargo test --workspace`, and `cargo clippy --workspace --all-targets -- -D warnings`.
- The release optimization profile for the Tauri build is defined once in the root `Cargo.toml`; Cargo ignores `[profile.*]` sections in member manifests.

## Toolchain

- Rust stable, edition 2024, pinned to channel `stable` in `rust-toolchain.toml`. Do not use nightly.
- Tauri v2 (`cargo tauri` CLI and `@tauri-apps/cli`), React 19, TypeScript, Vite, React Router v6, TanStack Query, Tailwind CSS v4, shadcn/ui (`radix-nova` style), and SeaORM + SQLite for data storage.
- npm is the package manager for the desktop frontend (`desktop/package-lock.json`).

## Detailed project docs

- [shared](shared.md)
- [cli](cli.md)
- [desktop](desktop.md)
