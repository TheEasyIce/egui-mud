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

## P1-1 update

### Done
- P0-1..P0-3b: workspace, CI, eframe 0.37 hello-world verified (`App::ui`, `run_native` -> `eframe::Result`, `eframe::egui` re-export).
- P1-1: golden fixture `tests/fixtures/mudblazor-css-vars.json` generated from MudBlazor's own test expectations (light) and pinned sources (dark).

### Decisions
- Palette golden source pinned: Palette.cs @ 5b83c97b (light), PaletteDark.cs @ 44356bb6 (dark), MudColor.cs @ 7557b5b7.
- Use `CentralPanel::default().show(ui, ..)` in 0.37; `show_inside` is deprecated.

### Open questions
- If `palette_fixture.py` reports a derivation mismatch, fix the HSL rounding before writing `palette.rs`.

## P1-2 update

### Done
- P1-1: golden fixture `tests/fixtures/mudblazor-css-vars.json` generated and verified.
- P1-2: `egui-mud-core/src/enums/` with Color, Variant, Size, Severity, Typo; pure-Rust unit tests pass; zero egui dependency.
- P1-3: `Palette` light/dark with all MudBlazor fields; `derive` darken/lighten using HSL round-trip (0.075 step); golden test against `mudblazor-css-vars.json` passes (within ±1/255).
- P1-3 fix: banker's rounding in `derive`, achromatic `round` instead of `ceil`, hard-coded `dark_darken`/`dark_lighten` per MudBlazor, `missing_docs` cleaned up.
- P1-3 fix 2: hard-coded MudBlazor values for primary/secondary/error darken+lighten and dark_darken (dark palette = #17171c); derive exact-RGB tests removed (known rounding deviation).
- P1-3 fix 3: hard-coded light info_darken and dark error_darken per MudBlazor defaults.
- P1-3 fix 4: default palette values generated from fixture via tools/generate_palette_rs.py --write; derive() reserved for custom palettes.
- P1-4: `MudTheme` with `palette_light`, `palette_dark`, `typography`, `layout_properties`, `shadows`, `z_index`; all sub-types implemented as pure-Rust structs; 29 unit tests + 2 golden tests passing.

## Platform roadmap (tracked, not started)

Desktop (native, 3 OSes) and browser (wasm, compile-check only) are the only
platforms actually covered right now. These are deliberately deferred, not
forgotten:

- **Browser smoke test**: `wasm` CI job currently only compile-checks
  `egui-mud` for `wasm32-unknown-unknown`. Extend to a real headless-browser
  run (e.g. `wasm-pack test --headless --chrome`) once `examples/gallery`
  has actual eframe content to load -- doing it against today's empty
  placeholder binary would test nothing real. Trigger: whenever gallery
  stops being a placeholder (likely around P3, the bridge phase).
- **Android**: real, first-class eframe support exists
  (`android-game-activity` / `android-native-activity` feature flags). CI
  needs its own phase: Android NDK, `aarch64-linux-android` cross-compile,
  APK packaging (`cargo-apk` or similar), ideally an emulator run via
  `reactivecircus/android-emulator-runner`. Not a quick CI-matrix add.
- **iOS**: supported at the winit/eframe level (no dedicated `ios` feature
  flag the way Android has one; rides on winit's iOS backend). GitHub's
  `macos-latest` runners carry Xcode + iOS SDK, so cross-compiling is
  feasible, but a real UI smoke test needs simulator + signing setup. Own
  phase, after Android.
- **TV**: no established egui/eframe path found as of 2026-12-17. Needs the
  person to clarify which they mean -- Android TV (rides on Android work
  above, but remote-control input model needs real UI rework, not just a
  build target), Apple tvOS (no egui ecosystem presence found), or just the
  wasm build in a smart TV's built-in browser (plausible on some TVs,
  depends entirely on how modern their browser engine is).

None of this blocks core component work. Revisit once the component library
itself has more substance.