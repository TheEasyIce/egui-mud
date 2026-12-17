//! MudBlazor `Typography` mirror: 14 text styles corresponding to the
//! Material Design type scale used by MudBlazor's default theme.

use crate::enums::Typo;

/// A single text style: size, weight, letter spacing, line height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyle {
    /// Font size in logical pixels.
    pub font_size: f32,
    /// Font weight (100..=900).
    pub font_weight: u16,
    /// Letter spacing in logical pixels.
    pub letter_spacing: f32,
    /// Line height as a multiplier of `font_size`.
    pub line_height: f32,
}

/// MudBlazor `Typography` defaults: one `TextStyle` per `Typo` variant.
#[derive(Debug, Clone, PartialEq)]
pub struct Typography {
    /// Default body text style.
    pub default: TextStyle,
    /// `Typo::H1`.
    pub h1: TextStyle,
    /// `Typo::H2`.
    pub h2: TextStyle,
    /// `Typo::H3`.
    pub h3: TextStyle,
    /// `Typo::H4`.
    pub h4: TextStyle,
    /// `Typo::H5`.
    pub h5: TextStyle,
    /// `Typo::H6`.
    pub h6: TextStyle,
    /// `Typo::Subtitle1`.
    pub subtitle1: TextStyle,
    /// `Typo::Subtitle2`.
    pub subtitle2: TextStyle,
    /// `Typo::Body1`.
    pub body1: TextStyle,
    /// `Typo::Body2`.
    pub body2: TextStyle,
    /// `Typo::Button`.
    pub button: TextStyle,
    /// `Typo::Caption`.
    pub caption: TextStyle,
    /// `Typo::Overline`.
    pub overline: TextStyle,
}

impl Typography {
    /// Look up the text style for a `Typo` variant.
    ///
    /// `Typo::Inherit` resolves to `default`.
    pub fn for_typo(&self, typo: Typo) -> &TextStyle {
        match typo {
            Typo::Body1 => &self.body1,
            Typo::Body2 => &self.body2,
            Typo::Button => &self.button,
            Typo::Caption => &self.caption,
            Typo::H1 => &self.h1,
            Typo::H2 => &self.h2,
            Typo::H3 => &self.h3,
            Typo::H4 => &self.h4,
            Typo::H5 => &self.h5,
            Typo::H6 => &self.h6,
            Typo::Inherit => &self.default,
            Typo::Overline => &self.overline,
            Typo::Subtitle1 => &self.subtitle1,
            Typo::Subtitle2 => &self.subtitle2,
        }
    }
}

impl Default for Typography {
    /// MudBlazor default typography (Material Design type scale).
    fn default() -> Self {
        Self {
            default: TextStyle {
                font_size: 14.0,
                font_weight: 400,
                letter_spacing: 0.50,
                line_height: 1.43,
            },
            h1: TextStyle {
                font_size: 96.0,
                font_weight: 300,
                letter_spacing: -1.50,
                line_height: 1.167,
            },
            h2: TextStyle {
                font_size: 60.0,
                font_weight: 300,
                letter_spacing: -0.50,
                line_height: 1.20,
            },
            h3: TextStyle {
                font_size: 48.0,
                font_weight: 400,
                letter_spacing: 0.00,
                line_height: 1.167,
            },
            h4: TextStyle {
                font_size: 34.0,
                font_weight: 400,
                letter_spacing: 0.25,
                line_height: 1.235,
            },
            h5: TextStyle {
                font_size: 24.0,
                font_weight: 400,
                letter_spacing: 0.00,
                line_height: 1.334,
            },
            h6: TextStyle {
                font_size: 20.0,
                font_weight: 500,
                letter_spacing: 0.15,
                line_height: 1.60,
            },
            subtitle1: TextStyle {
                font_size: 16.0,
                font_weight: 400,
                letter_spacing: 0.15,
                line_height: 1.75,
            },
            subtitle2: TextStyle {
                font_size: 14.0,
                font_weight: 500,
                letter_spacing: 0.10,
                line_height: 1.57,
            },
            body1: TextStyle {
                font_size: 16.0,
                font_weight: 400,
                letter_spacing: 0.50,
                line_height: 1.50,
            },
            body2: TextStyle {
                font_size: 14.0,
                font_weight: 400,
                letter_spacing: 0.25,
                line_height: 1.43,
            },
            button: TextStyle {
                font_size: 14.0,
                font_weight: 500,
                letter_spacing: 0.40,
                line_height: 1.75,
            },
            caption: TextStyle {
                font_size: 12.0,
                font_weight: 400,
                letter_spacing: 0.40,
                line_height: 1.66,
            },
            overline: TextStyle {
                font_size: 12.0,
                font_weight: 400,
                letter_spacing: 1.00,
                line_height: 2.66,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn for_typo_covers_every_variant() {
        let t = Typography::default();
        for &typo in Typo::ALL {
            let style = t.for_typo(typo);
            assert!(style.font_size > 0.0, "typo {typo:?} has non-positive size");
            assert!(style.font_weight >= 100, "typo {typo:?} has invalid weight");
        }
    }

    #[test]
    fn inherit_resolves_to_default() {
        let t = Typography::default();
        assert_eq!(t.for_typo(Typo::Inherit), &t.default);
    }
}
