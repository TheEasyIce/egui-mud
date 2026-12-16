//! Mirror of MudBlazor's `Color` enum, component-level variants.

/// Component colour token, matching MudBlazor's `Color` enum.
///
/// Variants follow the component-level list: `Default`, `Primary`, `Secondary`,
/// `Tertiary`, `Success`, `Warning`, `Error`, `Info`, `Surface`, `Inherit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    /// No explicit colour; the component uses its default styling.
    Default,
    /// The palette's primary colour.
    Primary,
    /// The palette's secondary colour.
    Secondary,
    /// The palette's tertiary colour.
    Tertiary,
    /// The palette's success colour.
    Success,
    /// The palette's warning colour.
    Warning,
    /// The palette's error colour.
    Error,
    /// The palette's info colour.
    Info,
    /// The palette's surface colour.
    Surface,
    /// Inherit the surrounding text colour.
    Inherit,
}

impl Color {
    /// All variants, useful for tests and icon/theme generation.
    pub const ALL: &'static [Color] = &[
        Color::Default,
        Color::Primary,
        Color::Secondary,
        Color::Tertiary,
        Color::Success,
        Color::Warning,
        Color::Error,
        Color::Info,
        Color::Surface,
        Color::Inherit,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_matches_mudblazor() {
        // MudBlazor 9.x component-level Color enum: 10 variants.
        assert_eq!(Color::ALL.len(), 10);
    }

    #[test]
    fn all_variants_are_distinct() {
        let mut seen = Vec::new();
        for &c in Color::ALL {
            assert!(!seen.contains(&c), "duplicate variant: {c:?}");
            seen.push(c);
        }
    }

    #[test]
    fn default_is_first() {
        assert_eq!(Color::ALL[0], Color::Default);
    }

    #[test]
    fn primary_secondary_tertiary_order() {
        // MudBlazor palette order: primary, secondary, tertiary.
        assert_eq!(Color::ALL[1], Color::Primary);
        assert_eq!(Color::ALL[2], Color::Secondary);
        assert_eq!(Color::ALL[3], Color::Tertiary);
    }
}
