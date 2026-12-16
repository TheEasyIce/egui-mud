# Contributing

## Toolchain

Rust 1.95 (pinned in `rust-toolchain.toml`, matching `egui` 0.37.0's `rust-version`).

```sh
rustup toolchain install 1.95
rustup component add rustfmt clippy --toolchain 1.95
```

## System dependencies

| OS | Status |
| --- | --- |
| Linux (Fedora, native wgpu renderer) | **Confirmed 2026-12-16: none needed.** A scratch `eframe = "0.37"` hello-world built and ran with no extra system packages on Fedora. The `libxcb-*`/`libxkbcommon`/`libssl-dev` list below is kept defensively for other/minimal Linux images and may apply only to the opt-in `glow` renderer path -- re-verify before removing it from CI. |
| Linux (general / CI) | `libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev` (not yet confirmed necessary with the default wgpu renderer) |
| macOS | Xcode command-line tools (not yet verified on this project) |
| Windows | MSVC build tools + Windows SDK (not yet verified on this project) |

Library crates that depend only on `egui` need none of this; only `examples/gallery`
and snapshot tests might.

## Verified API signatures

See `docs/verified-apis.md` for `[VERIFY]` items from the blueprint that have been
confirmed against a real compiler, with the exact signature found.
