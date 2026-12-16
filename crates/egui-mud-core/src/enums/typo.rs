//! Mirror of MudBlazor's `Typo` enum (typography scale).

/// Typography style, matching MudBlazor's `Typo` enum.
///
/// MudBlazor `Typo` fields (as listed on the API page):
/// `body1`, `body2`, `button`, `caption`, `h1`, `h2`, `h3`, `h4`, `h5`, `h6`,
/// `inherit`, `overline`, `subtitle1`, `subtitle2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Typo {
    /// Body text, large.
    Body1,
    /// Body text, small.
    Body2,
    /// Button label.
    Button,
    /// Caption text.
    Caption,
    /// Heading 1.
    H1,
    /// Heading 2.
    H2,
    /// Heading 3.
    H3,
    /// Heading 4.
    H4,
    /// Heading 5.
    H5,
    /// Heading 6.
    H6,
    /// Inherit the surrounding typography.
    Inherit,
    /// Overline text.
    Overline,
    /// Subtitle, large.
    Subtitle1,
    /// Subtitle, small.
    Subtitle2,
}

impl Typo {
    /// All variants in MudBlazor's alphabetical declaration order.
    pub const ALL: &'static [Typo] = &[
        Typo::Body1,
        Typo::Body2,
        Typo::Button,
        Typo::Caption,
        Typo::H1,
        Typo::H2,
        Typo::H3,
        Typo::H4,
        Typo::H5,
        Typo::H6,
        Typo::Inherit,
        Typo::Overline,
        Typo::Subtitle1,
        Typo::Subtitle2,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_matches_mudblazor() {
        // 14 typo fields listed on mudblazor.com/api/Typo.
        assert_eq!(Typo::ALL.len(), 14);
    }

    #[test]
    fn headings_are_present() {
        for h in [Typo::H1, Typo::H2, Typo::H3, Typo::H4, Typo::H5, Typo::H6] {
            assert!(Typo::ALL.contains(&h));
        }
    }

    #[test]
    fn body_and_subtitle_variants_are_present() {
        assert!(Typo::ALL.contains(&Typo::Body1));
        assert!(Typo::ALL.contains(&Typo::Body2));
        assert!(Typo::ALL.contains(&Typo::Subtitle1));
        assert!(Typo::ALL.contains(&Typo::Subtitle2));
    }

    #[test]
    fn button_caption_inherit_overline_are_present() {
        assert!(Typo::ALL.contains(&Typo::Button));
        assert!(Typo::ALL.contains(&Typo::Caption));
        assert!(Typo::ALL.contains(&Typo::Inherit));
        assert!(Typo::ALL.contains(&Typo::Overline));
    }
}
