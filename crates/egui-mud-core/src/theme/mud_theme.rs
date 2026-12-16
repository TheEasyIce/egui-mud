//! Top-level `MudTheme` container.

use super::layout_properties::LayoutProperties;
use super::palette::Palette;
use super::shadows::Shadows;
use super::typography::Typography;
use super::z_index::ZIndex;

/// The top-level MudBlazor theme container.
///
/// Fields mirror `MudTheme` in `MudBlazor/Themes/Models/MudTheme.cs`:
/// `PaletteLight`, `PaletteDark`, `Typography`, `LayoutProperties`,
/// `Shadows`, `ZIndex`.
#[derive(Debug, Clone, PartialEq)]
pub struct MudTheme {
    /// Light palette defaults.
    pub palette_light: Palette,
    /// Dark palette defaults.
    pub palette_dark: Palette,
    /// Typography scale.
    pub typography: Typography,
    /// Layout metrics.
    pub layout_properties: LayoutProperties,
    /// Shadow table for elevations 0..=24.
    pub shadows: Shadows,
    /// Z-index constants.
    pub z_index: ZIndex,
}

impl Default for MudTheme {
    /// MudBlazor default theme.
    fn default() -> Self {
        Self {
            palette_light: Palette::light(),
            palette_dark: Palette::dark(),
            typography: Typography::default(),
            layout_properties: LayoutProperties::default(),
            shadows: Shadows::default(),
            z_index: ZIndex::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_theme_constructs() {
        let t = MudTheme::default();
        assert_eq!(t.palette_light, Palette::light());
        assert_eq!(t.palette_dark, Palette::dark());
    }

    #[test]
    fn palette_light_and_dark_differ_on_primary() {
        let t = MudTheme::default();
        assert_ne!(t.palette_light.primary, t.palette_dark.primary);
    }
}
