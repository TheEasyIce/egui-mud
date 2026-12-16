# Progress

## Current phase
P0 — Pre-flight and workspace skeleton. P0-1 ✅, P0-2 ✅, P0-3a in progress.

## Done
- P0-1: workspace skeleton, root config, 9 lib crates + 2 binaries, CI file, docs.
- P0-2: GitHub CLI authenticated, repo `TheEasyIce/egui-mud` created and pushed on `main`, crates.io secret set.

## Decisions
- egui family pinned to 0.37.x (`[V]`).
- Rust 1.95, edition 2024.
- `egui-mud-macros` is `proc-macro = true`.
- `gallery` and `icon-gen` are `publish = false` binaries.
- `Cargo.lock` committed.
- Repo URL is now `https://github.com/TheEasyIce/egui-mud`.

## Open questions / pending actions
- **crates.io secret value**: currently set to literal `"YOUR_CRATES_IO_TOKEN"` — must be replaced with a real token before P12.
- **Name availability**: `cargo search egui-mud` output still not confirmed.
- **CI trigger**: first `gh run list` returned “no runs found” — diagnose.
- **eframe 0.37 App trait** (`update` vs `ui`) is `[VERIFY]` — settled by P0-3b hello-world.

## Next steps
- P0-3a (this step): repo hygiene + CI diagnosis + name confirmation.
- P0-3b: scratch eframe hello-world.
- P1: enums + palette + golden test.
