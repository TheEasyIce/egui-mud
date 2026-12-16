# Progress

## Current phase
P0 — Pre-flight and workspace skeleton. P0-1 done; P0-2 in progress.

## Done
- P0-1: Workspace skeleton with nine placeholder library crates, `gallery` and `icon-gen` binaries, root config (`Cargo.toml`, `rust-toolchain.toml`, `deny.toml`, `rustfmt.toml`, `clippy.toml`), `LICENSE-MIT`, `NOTICE`, `README.md`, `PROGRESS.md`, `SEARCH_LOG.md`, `docs/verified-apis.md`, `.github/workflows/ci.yml`. `cargo check` clean.

## Decisions
- Pin egui family to 0.37.x (per blueprint §1 and §8.1).
- Rust 1.95, edition 2024 (egui 0.37.0 MSRV, `[V]`).
- `egui-mud-macros` is `proc-macro = true` from P0 onward (per blueprint §8.2).
- `gallery` and `icon-gen` are `publish = false` binaries.
- `Cargo.lock` is committed (heavy transitive deps in `icon-gen` later).

## Open questions
- Confirm `cargo search egui-mud` shows no exact match (output missing from P0-1 paste).
- Replace placeholder `repository`/`homepage` URL in root `Cargo.toml` after GitHub repo is created.
- Confirm `egui-mud-macros` proc-macro change compiles cleanly.

## Next step
P0-3: scratch eframe hello-world on the local machine (§15 item 2) and paste back.
