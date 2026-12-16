//! Shadow definitions for elevations 0..=24.

use super::Rgba;

/// A single CSS-like box shadow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    /// Horizontal offset in logical pixels.
    pub offset_x: f32,
    /// Vertical offset in logical pixels.
    pub offset_y: f32,
    /// Blur radius in logical pixels.
    pub blur: f32,
    /// Spread radius in logical pixels.
    pub spread: f32,
    /// RGBA colour.
    pub color: Rgba,
}

/// Three-layer shadow for one elevation, matching Material Design's
/// umbra / penumbra / ambient structure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowLayer {
    /// Umbra: the darkest, tightest layer.
    pub umbra: Shadow,
    /// Penumbra: the middle layer.
    pub penumbra: Shadow,
    /// Ambient: the widest, softest layer.
    pub ambient: Shadow,
}

/// Placeholder shadow (all zeros, fully transparent).
pub const NO_SHADOW: Shadow = Shadow {
    offset_x: 0.0,
    offset_y: 0.0,
    blur: 0.0,
    spread: 0.0,
    color: Rgba::rgba(0, 0, 0, 0),
};

/// A shadow table for elevations 0..=24.
#[derive(Debug, Clone, PartialEq)]
pub struct Shadows {
    /// `elevation[i]` is the shadow for elevation `i` (0 = no shadow).
    pub elevation: [ShadowLayer; 25],
}

impl Default for Shadows {
    /// Placeholder table: every elevation is transparent.
    ///
    /// The real Material Design elevation shadows will be loaded from
    /// MudBlazor's `--mud-elevation-*` CSS variables during P3 (bridge).
    fn default() -> Self {
        let layer = ShadowLayer {
            umbra: NO_SHADOW,
            penumbra: NO_SHADOW,
            ambient: NO_SHADOW,
        };
        Self {
            elevation: [layer; 25],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_has_25_levels() {
        assert_eq!(Shadows::default().elevation.len(), 25);
    }

    #[test]
    fn elevation_zero_is_transparent() {
        let s = Shadows::default();
        assert_eq!(s.elevation[0].umbra.color.a, 0);
    }
}
