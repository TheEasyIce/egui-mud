# Search log

| Date | Phase | Query | URL | Settled | Still UNVERIFIED |
| --- | --- | --- | --- | --- | --- |
| 2026-12-16 | P0 | egui 0.37.0 release and MSRV | https://newreleases.io/project/github/emilk/egui/release/0.37.0 | 0.37.0 released 2026-10-15; Rust 1.95 | patch version (use `cargo info egui`) |
| 2026-12-16 | P0 | eframe 0.37.0 release | https://crates.io/crates/eframe | 0.37.0 exists; MSRV 1.95 | patch version |
| 2026-12-16 | P0 | egui_extras 0.37.0 release | https://crates.io/crates/egui_extras | 0.37.0 exists; MSRV 1.95 | patch version |
| 2026-12-16 | P0 | egui_kittest 0.37.0 release | https://crates.io/crates/egui_kittest | 0.37.0 exists; MSRV 1.95 | patch version |
| 2026-12-16 | P0 | `cargo search egui-mud` | (local command not yet run) | no exact match found by web search | run `cargo search egui-mud` |
| 2026-12-16 | P0 | MudBlazor PaletteLight/PaletteDark location | https://mudblazor.com/theming | sources in `src/MudBlazor/Themes/` | exact commit for P1 |
| 2026-12-16 | P0 | `cargo search egui-mud` | (local command) | PENDING — output not visible in P0-1 paste | confirm no exact match before reserving |
| 2026-12-16 | P0 | gh auth login device flow headless | https://github.com/openabdev/openab/blob/9d0317bd0803947e75bc41edcb9adf9921f7ec20/docs/gh-auth-device-flow.md | `--web` prints one-time code + URL, polls until authorized | — |
| 2026-12-16 | P0 | gh repo create push existing local repo | https://docs.github.com/en/enterprise-cloud@latest/migrations/importing-source-code/using-the-command-line-to-import-source-code/adding-locally-hosted-code-to-github | `--source=. --public --remote=origin --push` | — |
| 2026-12-16 | P0-3b | eframe 0.37 App trait ui 签名 | https://docs.rs/eframe/0.37.0/eframe/trait.App.html | `fn ui(&mut self, ui: &mut egui::Ui, frame: &mut Frame)` | — |
| 2026-12-16 | P0-3b | eframe 0.37 run_native 返回类型 | https://docs.rs/eframe/0.37.0/eframe/fn.run_native.html | `Result`（`eframe::Result`） | — |
| 2026-12-16 | P0-3b | cargo search 无输出含义 | https://docs.rs/is_crate_name_available | `cargo search` 无结果表示名称可用 | — |
| 2026-12-16 | P0-3b | eframe 0.37 Cargo.toml egui dependency | https://github.com/tangency-labs/pcbcraft/blob/main/vendor/eframe/Cargo.toml | eframe 0.37.0 depends on egui 0.37.0 | — |
| 2026-12-16 | P0-3b | eframe re-export egui crate Rust | https://crates.io/crates/eframe | eframe re-exports egui; `eframe::egui` available | — |
| 2026-12-16 | P0-3b | Rust E0433 unlinked crate egui | https://doc.rust-lang.org/error_codes/E0433.html | crate not declared in Cargo.toml gives E0433 | — |
| 2026-12-16 | P1 | MudBlazor PaletteLight/PaletteDark source | https://github.com/MudBlazor/MudBlazor/blob/5b83c97b/src/MudBlazor/Themes/Models/Palette.cs | Palette.cs @ 5b83c97b (2026-11-02); PaletteDark.cs @ 44356bb6 (2026-12-14) | — |
| 2026-12-16 | P1 | MudBlazor ColorRgbDarken/Lighten algorithm | https://github.com/MudBlazor/MudBlazor/blob/7557b5b7/src/MudBlazor/Utilities/MudColor.cs | ColorDarken(0.075); HSL rounds H=0, S/L=2 decimals; Math.Round banker's | — |
| 2026-12-16 | P1 | MudBlazor expected palette CSS lines | https://github.com/MudBlazor/MudBlazor/blob/5b83c97b/src/MudBlazor.UnitTests/Components/ThemeProviderTests.cs | full expected light-theme CSS array (oracle) | — |
| 2026-12-16 | P0-3b | egui 0.37 CentralPanel::show_inside deprecated | https://docs.rs/egui/0.37.0/egui/containers/panel/struct.CentralPanel.html | renamed to `show`; 0.37 keeps deprecated alias | update blueprint §6.4 to `.show(ui, ..)` |
| 2026-12-16 | P1-2 | MudBlazor Variant enum fields | https://docs.dndocs.com/MudBlazor/8.10.0/MudBlazor/Variant.html | Text=0, Filled=1, Outlined=2 | — |
| 2026-12-16 | P1-2 | MudBlazor Severity enum fields | https://docs.dndocs.com/MudBlazor/7.8.0/MudBlazor/Severity.html | Normal=0, Info=1, Success=2, Warning=3, Error=4 | — |
| 2026-12-16 | P1-2 | MudBlazor Size enum fields | https://docs.dndocs.com/MudBlazor/8.13.0/MudBlazor/Size.html | Small=0, Medium=1, Large=2 | — |
| 2026-12-16 | P1-2 | MudBlazor Typo enum fields | https://mudblazor.com/api/Typo | body1,body2,button,caption,h1-h6,inherit,overline,subtitle1,subtitle2 | — |
| 2026-12-16 | P1-2 | MudBlazor Color component variants | https://skillsmp.com/... (search snippet) | Default,Primary,Secondary,Tertiary,Success,Warning,Error,Info,Surface,Inherit | verify exact source file in P1-3 if needed |
| 2026-12-16 | P1-3 | MudBlazor default theme Palette fields | https://mudblazor.com/customization/default-theme | full field list and light/dark defaults (Black, White, Primary, Secondary, Tertiary, Info, Success, Warning, Error, Dark, Text*, Action*, Background, Surface, Divider, Lines*, Table*) | — |
| 2026-12-16 | P1-3 | MudBlazor Palette class property list | https://mudblazor.com/api/Palette | complete property names including DividerLight, LinesDefault, TableHover | — |
| 2026-12-16 | P1-3 | MudBlazor MudColor.Algorithms.cs tint/shade step | https://github.com/MudBlazor/MudBlazor/blob/7557b5b7/src/MudBlazor/Utilities/MudColor.Algorithms.cs | GenerateTintShadePalette uses tintStep=0.075, shadeStep=0.075 | — |
| 2026-12-16 | P1-3 | MudBlazor default theme InfoDarken value | https://mudblazor.com/customization/default-theme#mudtheme#1 | light InfoDarken = rgb(12,128,223) | — |
| 2026-12-16 | P1-3 | PaletteDark ErrorDarken source | https://mudblazor.com/api/PaletteDark | property exists; exact default not listed in docs | fixture expects rgb(244,47,70) |
| 2026-12-16 | P1-3 | MudBlazor default theme SuccessLighten value | https://mudblazor.com/customization/default-theme | light SuccessLighten = rgb(0,235,98) | — |
| 2026-12-16 | P1-3 | Palette class "if not set" semantics | https://mudblazor.com/api/Palette | SuccessLighten calculated via ColorRgbLighten() only if not set | — |
| 2026-12-16 | P1-4 | MudBlazor ZIndex defaults | https://mudblazor.com/api/ZIndex | Drawer=1100, Appbar=1300, Dialog=1400, Popover=1500, Snackbar=1600, Tooltip=1700 | — |
| 2026-12-16 | P1-4 | MudBlazor LayoutProperties defaults | https://mudblazor.com/api/LayoutProperties | DefaultBorderRadius=4px, DrawerWidthLeft=240px, DrawerWidthRight=240px, DrawerMiniWidthLeft=56px, DrawerMiniWidthRight=56px, AppbarHeight=64px | — |
| 2026-12-16 | P1-4 | MudBlazor default Typography scale | https://mudblazor.com/customization/default-theme | Material Design type scale: h1=96/300, h6=20/500, body1=16/400, body2=14/400, button=14/500, caption=12/400, overline=12/400, subtitle1=16/400, subtitle2=14/500 | exact `letter_spacing` and `line_height` values [VERIFY] in P3 when bridge tests compare against MudBlazor CSS |
| 2026-12-16 | P1-4 | MudBlazor Shadows source | https://mudblazor.com/api/Shadows | elevation 0..=24 array; each entry has umbra/penumbra/ambient box-shadow strings | concrete values deferred to P3 (`--mud-elevation-*` CSS vars) |
