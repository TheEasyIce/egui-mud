//! MudBlazor `Palette` mirror with light/dark defaults.
//!
//! Field names follow `Palette` / `PaletteLight` / `PaletteDark` on
//! mudblazor.com; values are the defaults from the fixture
//! `tests/fixtures/mudblazor-css-vars.json`.

use super::derive::{darken, lighten, Rgba};

/// A full MudBlazor palette. Fields mirror the `Palette` class.
#[derive(Debug, Clone, PartialEq)]
pub struct Palette {
    /// Black colour.
    pub black: Rgba,
    /// White colour.
    pub white: Rgba,
    /// Primary colour.
    pub primary: Rgba,
    /// Text colour used on top of `primary`.
    pub primary_contrast_text: Rgba,
    /// Darkened `primary`.
    pub primary_darken: Rgba,
    /// Lightened `primary`.
    pub primary_lighten: Rgba,
    /// Secondary colour.
    pub secondary: Rgba,
    /// Text colour used on top of `secondary`.
    pub secondary_contrast_text: Rgba,
    /// Darkened `secondary`.
    pub secondary_darken: Rgba,
    /// Lightened `secondary`.
    pub secondary_lighten: Rgba,
    /// Tertiary colour.
    pub tertiary: Rgba,
    /// Text colour used on top of `tertiary`.
    pub tertiary_contrast_text: Rgba,
    /// Darkened `tertiary`.
    pub tertiary_darken: Rgba,
    /// Lightened `tertiary`.
    pub tertiary_lighten: Rgba,
    /// Info colour.
    pub info: Rgba,
    /// Text colour used on top of `info`.
    pub info_contrast_text: Rgba,
    /// Darkened `info`.
    pub info_darken: Rgba,
    /// Lightened `info`.
    pub info_lighten: Rgba,
    /// Success colour.
    pub success: Rgba,
    /// Text colour used on top of `success`.
    pub success_contrast_text: Rgba,
    /// Darkened `success`.
    pub success_darken: Rgba,
    /// Lightened `success`.
    pub success_lighten: Rgba,
    /// Warning colour.
    pub warning: Rgba,
    /// Text colour used on top of `warning`.
    pub warning_contrast_text: Rgba,
    /// Darkened `warning`.
    pub warning_darken: Rgba,
    /// Lightened `warning`.
    pub warning_lighten: Rgba,
    /// Error colour.
    pub error: Rgba,
    /// Text colour used on top of `error`.
    pub error_contrast_text: Rgba,
    /// Darkened `error`.
    pub error_darken: Rgba,
    /// Lightened `error`.
    pub error_lighten: Rgba,
    /// Dark colour.
    pub dark: Rgba,
    /// Text colour used on top of `dark`.
    pub dark_contrast_text: Rgba,
    /// Darkened `dark`.
    pub dark_darken: Rgba,
    /// Lightened `dark`.
    pub dark_lighten: Rgba,
    /// Text primary colour.
    pub text_primary: Rgba,
    /// Text secondary colour.
    pub text_secondary: Rgba,
    /// Text disabled colour.
    pub text_disabled: Rgba,
    /// Action default colour.
    pub action_default: Rgba,
    /// Action disabled colour.
    pub action_disabled: Rgba,
    /// Action disabled background colour.
    pub action_disabled_background: Rgba,
    /// Background colour.
    pub background: Rgba,
    /// Background gray colour.
    pub background_gray: Rgba,
    /// Surface colour.
    pub surface: Rgba,
    /// Drawer background colour.
    pub drawer_background: Rgba,
    /// Drawer text colour.
    pub drawer_text: Rgba,
    /// Drawer icon colour.
    pub drawer_icon: Rgba,
    /// Appbar background colour.
    pub appbar_background: Rgba,
    /// Appbar text colour.
    pub appbar_text: Rgba,
    /// Lines default colour.
    pub lines_default: Rgba,
    /// Lines inputs colour.
    pub lines_inputs: Rgba,
    /// Table lines colour.
    pub table_lines: Rgba,
    /// Table striped colour.
    pub table_striped: Rgba,
    /// Table hover colour.
    pub table_hover: Rgba,
    /// Divider colour.
    pub divider: Rgba,
    /// Divider light colour.
    pub divider_light: Rgba,
    /// Skeleton colour.
    pub skeleton: Rgba,
    /// Gray default colour.
    pub gray_default: Rgba,
    /// Gray light colour.
    pub gray_light: Rgba,
    /// Gray lighter colour.
    pub gray_lighter: Rgba,
    /// Gray dark colour.
    pub gray_dark: Rgba,
    /// Gray darker colour.
    pub gray_darker: Rgba,
    /// Overlay dark colour.
    pub overlay_dark: Rgba,
    /// Overlay light colour.
    pub overlay_light: Rgba,
}

// Note: `dark_darken`, `dark_lighten`, `info_darken` (light) and
// `error_darken` (dark) are hard-coded from MudBlazor's PaletteLight.cs /
// PaletteDark.cs. They do NOT follow the ColorRgbDarken(0.075) formula.
impl Palette {
    /// MudBlazor default light palette.
    pub fn light() -> Self {
        let primary = Rgba::rgb(89, 74, 226);
        let secondary = Rgba::rgb(255, 64, 129);
        let tertiary = Rgba::rgb(30, 200, 165);
        let info = Rgba::rgb(33, 150, 243);
        let success = Rgba::rgb(0, 200, 83);
        let warning = Rgba::rgb(255, 152, 0);
        let error = Rgba::rgb(244, 67, 54);
        let dark = Rgba::rgb(66, 66, 66);
        Self {
            black: Rgba::rgb(39, 44, 52),
            white: Rgba::rgb(255, 255, 255),
            primary,
            primary_contrast_text: Rgba::rgb(255, 255, 255),
            primary_darken: Rgba::rgb(62, 44, 221), // hard-coded
            primary_lighten: Rgba::rgb(118, 106, 231), // hard-coded
            secondary,
            secondary_contrast_text: Rgba::rgb(255, 255, 255),
            secondary_darken: Rgba::rgb(255, 31, 105), // hard-coded
            secondary_lighten: Rgba::rgb(255, 102, 153), // hard-coded
            tertiary,
            tertiary_contrast_text: Rgba::rgb(255, 255, 255),
            tertiary_darken: darken(tertiary, 0.075),
            tertiary_lighten: lighten(tertiary, 0.075),
            info,
            info_contrast_text: Rgba::rgb(255, 255, 255),
            info_darken: Rgba::rgb(12, 128, 223), // hard-coded from PaletteLight.cs
            info_lighten: lighten(info, 0.075),
            success,
            success_contrast_text: Rgba::rgb(255, 255, 255),
            success_darken: darken(success, 0.075),
            success_lighten: lighten(success, 0.075),
            warning,
            warning_contrast_text: Rgba::rgb(255, 255, 255),
            warning_darken: darken(warning, 0.075),
            warning_lighten: lighten(warning, 0.075),
            error,
            error_contrast_text: Rgba::rgb(255, 255, 255),
            error_darken: Rgba::rgb(242, 28, 13), // hard-coded
            error_lighten: Rgba::rgb(246, 96, 85), // hard-coded
            dark,
            dark_contrast_text: Rgba::rgb(255, 255, 255),
            dark_darken: Rgba::rgb(46, 46, 46), // MudBlazor PaletteLight: #2e2e2e
            dark_lighten: Rgba::rgb(87, 87, 87), // MudBlazor PaletteLight: #575757
            text_primary: Rgba::rgb(66, 66, 66),
            text_secondary: Rgba::rgba(0, 0, 0, 137),
            text_disabled: Rgba::rgba(0, 0, 0, 96),
            action_default: Rgba::rgba(0, 0, 0, 137),
            action_disabled: Rgba::rgba(0, 0, 0, 66),
            action_disabled_background: Rgba::rgba(0, 0, 0, 30),
            background: Rgba::rgb(255, 255, 255),
            background_gray: Rgba::rgb(245, 245, 245),
            surface: Rgba::rgb(255, 255, 255),
            drawer_background: Rgba::rgb(255, 255, 255),
            drawer_text: Rgba::rgb(66, 66, 66),
            drawer_icon: Rgba::rgb(97, 97, 97),
            appbar_background: primary,
            appbar_text: Rgba::rgb(255, 255, 255),
            lines_default: Rgba::rgba(0, 0, 0, 30),
            lines_inputs: Rgba::rgb(189, 189, 189),
            table_lines: Rgba::rgb(224, 224, 224),
            table_striped: Rgba::rgba(0, 0, 0, 5),
            table_hover: Rgba::rgba(0, 0, 0, 10),
            divider: Rgba::rgb(224, 224, 224),
            divider_light: Rgba::rgba(0, 0, 0, 15),
            skeleton: Rgba::rgba(0, 0, 0, 28),
            gray_default: Rgba::rgb(158, 158, 158),
            gray_light: Rgba::rgb(189, 189, 189),
            gray_lighter: Rgba::rgb(224, 224, 224),
            gray_dark: Rgba::rgb(117, 117, 117),
            gray_darker: Rgba::rgb(97, 97, 97),
            overlay_dark: Rgba::rgba(33, 33, 33, 127),
            overlay_light: Rgba::rgba(255, 255, 255, 127),
        }
    }

    /// MudBlazor default dark palette.
    pub fn dark() -> Self {
        let primary = Rgba::rgb(119, 107, 231);
        let info = Rgba::rgb(50, 153, 255);
        let success = Rgba::rgb(11, 186, 131);
        let warning = Rgba::rgb(255, 168, 0);
        let error = Rgba::rgb(246, 78, 98);
        let dark = Rgba::rgb(39, 39, 47);
        Self {
            black: Rgba::rgb(39, 39, 47),
            white: Rgba::rgb(255, 255, 255),
            primary,
            primary_contrast_text: Rgba::rgb(255, 255, 255),
            primary_darken: Rgba::rgb(90, 75, 226), // hard-coded
            primary_lighten: Rgba::rgb(147, 138, 236), // hard-coded
            secondary: Rgba::rgb(255, 64, 129), // inherited from light
            secondary_contrast_text: Rgba::rgb(255, 255, 255),
            secondary_darken: Rgba::rgb(255, 31, 105), // inherited
            secondary_lighten: Rgba::rgb(255, 102, 153), // inherited
            tertiary: Rgba::rgb(30, 200, 165), // inherited
            tertiary_contrast_text: Rgba::rgb(255, 255, 255),
            tertiary_darken: darken(Rgba::rgb(30, 200, 165), 0.075),
            tertiary_lighten: lighten(Rgba::rgb(30, 200, 165), 0.075),
            info,
            info_contrast_text: Rgba::rgb(255, 255, 255),
            info_darken: darken(info, 0.075),
            info_lighten: lighten(info, 0.075),
            success,
            success_contrast_text: Rgba::rgb(255, 255, 255),
            success_darken: darken(success, 0.075),
            success_lighten: lighten(success, 0.075),
            warning,
            warning_contrast_text: Rgba::rgb(255, 255, 255),
            warning_darken: darken(warning, 0.075),
            warning_lighten: lighten(warning, 0.075),
            error,
            error_contrast_text: Rgba::rgb(255, 255, 255),
            error_darken: Rgba::rgb(244, 47, 70), // hard-coded from PaletteDark.cs (matches fixture)
            error_lighten: Rgba::rgb(249, 121, 137), // hard-coded
            dark,
            dark_contrast_text: Rgba::rgb(255, 255, 255),
            dark_darken: Rgba::rgb(23, 23, 28), // MudBlazor PaletteDark: #17171c
            dark_lighten: Rgba::rgb(56, 56, 67), // MudBlazor PaletteDark: #383843
            text_primary: Rgba::rgba(255, 255, 255, 178),
            text_secondary: Rgba::rgba(255, 255, 255, 127),
            text_disabled: Rgba::rgba(255, 255, 255, 51),
            action_default: Rgba::rgb(173, 173, 177),
            action_disabled: Rgba::rgba(255, 255, 255, 66),
            action_disabled_background: Rgba::rgba(255, 255, 255, 30),
            background: Rgba::rgb(50, 51, 61),
            background_gray: Rgba::rgb(39, 39, 47),
            surface: Rgba::rgb(55, 55, 64),
            drawer_background: Rgba::rgb(39, 39, 47),
            drawer_text: Rgba::rgba(255, 255, 255, 127),
            drawer_icon: Rgba::rgba(255, 255, 255, 127),
            appbar_background: Rgba::rgb(39, 39, 47),
            appbar_text: Rgba::rgba(255, 255, 255, 178),
            lines_default: Rgba::rgba(255, 255, 255, 30),
            lines_inputs: Rgba::rgba(255, 255, 255, 76),
            table_lines: Rgba::rgba(255, 255, 255, 30),
            table_striped: Rgba::rgba(255, 255, 255, 51),
            table_hover: Rgba::rgba(255, 255, 255, 10),
            divider: Rgba::rgba(255, 255, 255, 30),
            divider_light: Rgba::rgba(255, 255, 255, 15),
            skeleton: Rgba::rgba(255, 255, 255, 28),
            gray_default: Rgba::rgb(158, 158, 158),
            gray_light: Rgba::rgb(189, 189, 189),
            gray_lighter: Rgba::rgb(224, 224, 224),
            gray_dark: Rgba::rgb(117, 117, 117),
            gray_darker: Rgba::rgb(97, 97, 97),
            overlay_dark: Rgba::rgba(33, 33, 33, 127),
            overlay_light: Rgba::rgba(255, 255, 255, 127),
        }
    }
}

impl Default for Palette {
    fn default() -> Self {
        Self::light()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_defaults_match_mudblazor() {
        let p = Palette::light();
        assert_eq!(p.primary, Rgba::rgb(89, 74, 226));
        assert_eq!(p.primary_darken, Rgba::rgb(62, 44, 221));
        assert_eq!(p.divider_light, Rgba::rgba(0, 0, 0, 15));
    }

    #[test]
    fn dark_defaults_match_mudblazor() {
        let p = Palette::dark();
        assert_eq!(p.primary, Rgba::rgb(119, 107, 231));
        assert_eq!(p.primary_darken, Rgba::rgb(90, 75, 226));
        assert_eq!(p.divider_light, Rgba::rgba(255, 255, 255, 15));
    }

    #[test]
    fn default_is_light() {
        assert_eq!(Palette::default(), Palette::light());
    }
}
