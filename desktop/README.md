# Zanzarah Overlay Desktop

Tauri v2 + React + TypeScript + Vite + Tailwind CSS v4 + shadcn/ui frontend for Zanzarah Overlay.

See [../kb/desktop.md](../kb/desktop.md) for architecture and configuration details.

## Commands

Run from this directory:

```sh
npm install
npm run tauri dev    # full desktop app
npm run tauri build  # production desktop bundle
npm run build        # typecheck and build frontend only
```

Run workspace Rust checks from the repository root:

```sh
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
