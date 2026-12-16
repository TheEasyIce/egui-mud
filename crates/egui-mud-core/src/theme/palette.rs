//! MudBlazor `Palette` mirror with light/dark defaults.
//!
//! Field names follow `Palette` / `PaletteLight` / `PaletteDark` on
//! mudblazor.com; values are the defaults from the fixture
//! `tests/fixtures/mudblazor-css-vars.json`.

use super::derive::{darken, lighten, Rgba};

/// A full MudBlazor palette. Fields mirror the `Palette` class.
#[derive(Debug, Clone, PartialEq)]
pub struct Palette {
    pub black: Rgba,
    pub white: Rgba,
    pub primary: Rgba,
    pub primary_contrast_text: Rgba,
    pub primary_darken: Rgba,
    pub primary_lighten: Rgba,
    pub secondary: Rgba,
    pub secondary_contrast_text: Rgba,
    pub secondary_darken: Rgba,
    pub secondary_lighten: Rgba,
    pub tertiary: Rgba,
    pub tertiary_contrast_text: Rgba,
    pub tertiary_darken: Rgba,
    pub tertiary_lighten: Rgba,
    pub info: Rgba,
    pub info_contrast_text: Rgba,
    pub info_darken: Rgba,
    pub info_lighten: Rgba,
    pub success: Rgba,
    pub success_contrast_text: Rgba,
    pub success_darken: Rgba,
    pub success_lighten: Rgba,
    pub warning: Rgba,
    pub warning_contrast_text: Rgba,
    pub warning_darken: Rgba,
    pub warning_lighten: Rgba,
    pub error: Rgba,
    pub error_contrast_text: Rgba,
    pub error_darken: Rgba,
    pub error_lighten: Rgba,
    pub dark: Rgba,
    pub dark_contrast_text: Rgba,
    pub dark_darken: Rgba,
    pub dark_lighten: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_disabled: Rgba,
    pub action_default: Rgba,
    pub action_disabled: Rgba,
    pub action_disabled_background: Rgba,
    pub background: Rgba,
    pub background_gray: Rgba,
    pub surface: Rgba,
    pub drawer_background: Rgba,
    pub drawer_text: Rgba,
    pub drawer_icon: Rgba,
    pub appbar_background: Rgba,
    pub appbar_text: Rgba,
    pub lines_default: Rgba,
    pub lines_inputs: Rgba,
    pub table_lines: Rgba,
    pub table_striped: Rgba,
    pub table_hover: Rgba,
    pub divider: Rgba,
    pub divider_light: Rgba,
    pub skeleton: Rgba,
    pub gray_default: Rgba,
    pub gray_light: Rgba,
    pub gray_lighter: Rgba,
    pub gray_dark: Rgba,
    pub gray_darker: Rgba,
    pub overlay_dark: Rgba,
    pub overlay_light: Rgba,
}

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
            primary_darken: darken(primary, 0.075),
            primary_lighten: lighten(primary, 0.075),
            secondary,
            secondary_contrast_text: Rgba::rgb(255, 255, 255),
            secondary_darken: darken(secondary, 0.075),
            secondary_lighten: lighten(secondary, 0.075),
            tertiary,
            tertiary_contrast_text: Rgba::rgb(255, 255, 255),
            tertiary_darken: darken(tertiary, 0.075),
            tertiary_lighten: lighten(tertiary, 0.075),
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
            error_darken: darken(error, 0.075),
            error_lighten: lighten(error, 0.075),
            dark,
            dark_contrast_text: Rgba::rgb(255, 255, 255),
            dark_darken: darken(dark, 0.075),
            dark_lighten: lighten(dark, 0.075),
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
            primary_darken: darken(primary, 0.075),
            primary_lighten: lighten(primary, 0.075),
            secondary: Rgba::rgb(255, 64, 129), // inherited from light
            secondary_contrast_text: Rgba::rgb(255, 255, 255),
            secondary_darken: darken(Rgba::rgb(255, 64, 129), 0.075),
            secondary_lighten: lighten(Rgba::rgb(255, 64, 129), 0.075),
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
            error_darken: darken(error, 0.075),
            error_lighten: lighten(error, 0.075),
            dark,
            dark_contrast_text: Rgba::rgb(255, 255, 255),
            dark_darken: darken(dark, 0.075),
            dark_lighten: lighten(dark, 0.075),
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
