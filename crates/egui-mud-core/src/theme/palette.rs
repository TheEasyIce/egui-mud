//! MudBlazor `Palette` mirror with light/dark defaults.
//!
//! Field names follow `Palette` / `PaletteLight` / `PaletteDark` on
//! mudblazor.com; values are the defaults from the fixture
//! `tests/fixtures/mudblazor-css-vars.json`.

use super::derive::Rgba;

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
            black: Rgba::rgb(39, 44, 52),    // fixture
            white: Rgba::rgb(255, 255, 255), // fixture
            primary,
            primary_contrast_text: Rgba::rgb(255, 255, 255),
            primary_darken: Rgba::rgb(62, 44, 221), // fixture
            primary_lighten: Rgba::rgb(118, 106, 231), // fixture
            secondary,
            secondary_contrast_text: Rgba::rgb(255, 255, 255),
            secondary_darken: Rgba::rgb(255, 31, 105), // fixture
            secondary_lighten: Rgba::rgb(255, 102, 153), // fixture
            tertiary,
            tertiary_contrast_text: Rgba::rgb(255, 255, 255),
            tertiary_darken: Rgba::rgb(25, 169, 140), // fixture
            tertiary_lighten: Rgba::rgb(42, 223, 187), // fixture
            info,
            info_contrast_text: Rgba::rgb(255, 255, 255),
            info_darken: Rgba::rgb(12, 128, 223),  // fixture
            info_lighten: Rgba::rgb(71, 167, 245), // fixture
            success,
            success_contrast_text: Rgba::rgb(255, 255, 255),
            success_darken: Rgba::rgb(0, 163, 68),  // fixture
            success_lighten: Rgba::rgb(0, 235, 98), // fixture
            warning,
            warning_contrast_text: Rgba::rgb(255, 255, 255),
            warning_darken: Rgba::rgb(214, 129, 0), // fixture
            warning_lighten: Rgba::rgb(255, 167, 36), // fixture
            error,
            error_contrast_text: Rgba::rgb(255, 255, 255),
            error_darken: Rgba::rgb(242, 28, 13),  // fixture
            error_lighten: Rgba::rgb(246, 96, 85), // fixture
            dark,
            dark_contrast_text: Rgba::rgb(255, 255, 255),
            dark_darken: Rgba::rgb(46, 46, 46),       // fixture
            dark_lighten: Rgba::rgb(87, 87, 87),      // fixture
            text_primary: Rgba::rgb(66, 66, 66),      // fixture
            text_secondary: Rgba::rgba(0, 0, 0, 137), // fixture
            text_disabled: Rgba::rgba(0, 0, 0, 96),   // fixture
            action_default: Rgba::rgba(0, 0, 0, 137), // fixture
            action_disabled: Rgba::rgba(0, 0, 0, 66), // fixture
            action_disabled_background: Rgba::rgba(0, 0, 0, 30), // fixture
            background: Rgba::rgb(255, 255, 255),     // fixture
            background_gray: Rgba::rgb(245, 245, 245), // fixture
            surface: Rgba::rgb(255, 255, 255),        // fixture
            drawer_background: Rgba::rgb(255, 255, 255), // fixture
            drawer_text: Rgba::rgb(66, 66, 66),       // fixture
            drawer_icon: Rgba::rgb(97, 97, 97),       // fixture
            appbar_background: Rgba::rgb(89, 74, 226), // fixture
            appbar_text: Rgba::rgb(255, 255, 255),    // fixture
            lines_default: Rgba::rgba(0, 0, 0, 30),   // fixture
            lines_inputs: Rgba::rgb(189, 189, 189),   // fixture
            table_lines: Rgba::rgb(224, 224, 224),    // fixture
            table_striped: Rgba::rgba(0, 0, 0, 5),    // fixture
            table_hover: Rgba::rgba(0, 0, 0, 10),     // fixture
            divider: Rgba::rgb(224, 224, 224),        // fixture
            divider_light: Rgba::rgba(0, 0, 0, 15),   // fixture
            skeleton: Rgba::rgba(0, 0, 0, 28),        // fixture
            gray_default: Rgba::rgb(158, 158, 158),   // fixture
            gray_light: Rgba::rgb(189, 189, 189),     // fixture
            gray_lighter: Rgba::rgb(224, 224, 224),   // fixture
            gray_dark: Rgba::rgb(117, 117, 117),      // fixture
            gray_darker: Rgba::rgb(97, 97, 97),       // fixture
            overlay_dark: Rgba::rgba(33, 33, 33, 127), // fixture
            overlay_light: Rgba::rgba(255, 255, 255, 127), // fixture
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
            black: Rgba::rgb(39, 39, 47),    // fixture
            white: Rgba::rgb(255, 255, 255), // fixture
            primary,
            primary_contrast_text: Rgba::rgb(255, 255, 255),
            primary_darken: Rgba::rgb(90, 75, 226), // fixture
            primary_lighten: Rgba::rgb(151, 141, 236), // fixture
            secondary: Rgba::rgb(255, 64, 129),     // fixture
            secondary_contrast_text: Rgba::rgb(255, 255, 255),
            secondary_darken: Rgba::rgb(255, 31, 105), // fixture
            secondary_lighten: Rgba::rgb(255, 102, 153), // fixture
            tertiary: Rgba::rgb(30, 200, 165),         // fixture
            tertiary_contrast_text: Rgba::rgb(255, 255, 255),
            tertiary_darken: Rgba::rgb(25, 169, 140), // fixture
            tertiary_lighten: Rgba::rgb(42, 223, 187), // fixture
            info,
            info_contrast_text: Rgba::rgb(255, 255, 255),
            info_darken: Rgba::rgb(10, 133, 255),  // fixture
            info_lighten: Rgba::rgb(92, 173, 255), // fixture
            success,
            success_contrast_text: Rgba::rgb(255, 255, 255),
            success_darken: Rgba::rgb(9, 154, 108), // fixture
            success_lighten: Rgba::rgb(13, 222, 156), // fixture
            warning,
            warning_contrast_text: Rgba::rgb(255, 255, 255),
            warning_darken: Rgba::rgb(214, 143, 0), // fixture
            warning_lighten: Rgba::rgb(255, 182, 36), // fixture
            error,
            error_contrast_text: Rgba::rgb(255, 255, 255),
            error_darken: Rgba::rgb(244, 47, 70),    // fixture
            error_lighten: Rgba::rgb(248, 119, 134), // fixture
            dark,
            dark_contrast_text: Rgba::rgb(255, 255, 255),
            dark_darken: Rgba::rgb(23, 23, 28),  // fixture
            dark_lighten: Rgba::rgb(56, 56, 67), // fixture
            text_primary: Rgba::rgba(255, 255, 255, 178), // fixture
            text_secondary: Rgba::rgba(255, 255, 255, 127), // fixture
            text_disabled: Rgba::rgba(255, 255, 255, 51), // fixture
            action_default: Rgba::rgb(173, 173, 177), // fixture
            action_disabled: Rgba::rgba(255, 255, 255, 66), // fixture
            action_disabled_background: Rgba::rgba(255, 255, 255, 30), // fixture
            background: Rgba::rgb(50, 51, 61),   // fixture
            background_gray: Rgba::rgb(39, 39, 47), // fixture
            surface: Rgba::rgb(55, 55, 64),      // fixture
            drawer_background: Rgba::rgb(39, 39, 47), // fixture
            drawer_text: Rgba::rgba(255, 255, 255, 127), // fixture
            drawer_icon: Rgba::rgba(255, 255, 255, 127), // fixture
            appbar_background: Rgba::rgb(39, 39, 47), // fixture
            appbar_text: Rgba::rgba(255, 255, 255, 178), // fixture
            lines_default: Rgba::rgba(255, 255, 255, 30), // fixture
            lines_inputs: Rgba::rgba(255, 255, 255, 76), // fixture
            table_lines: Rgba::rgba(255, 255, 255, 30), // fixture
            table_striped: Rgba::rgba(255, 255, 255, 51), // fixture
            table_hover: Rgba::rgba(255, 255, 255, 10), // fixture
            divider: Rgba::rgba(255, 255, 255, 30), // fixture
            divider_light: Rgba::rgba(255, 255, 255, 15), // fixture
            skeleton: Rgba::rgba(255, 255, 255, 28), // fixture
            gray_default: Rgba::rgb(158, 158, 158), // fixture
            gray_light: Rgba::rgb(189, 189, 189), // fixture
            gray_lighter: Rgba::rgb(224, 224, 224), // fixture
            gray_dark: Rgba::rgb(117, 117, 117), // fixture
            gray_darker: Rgba::rgb(97, 97, 97),  // fixture
            overlay_dark: Rgba::rgba(33, 33, 33, 127), // fixture
            overlay_light: Rgba::rgba(255, 255, 255, 127), // fixture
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
