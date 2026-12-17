//! Mirror of MudBlazor's `Color` enum, component-level variants.

/// Component colour token, matching MudBlazor's `Color` enum.
///
/// Variant order and discriminants follow MudBlazor's C# declaration:
/// `Default = 0`, `Primary = 1`, `Secondary = 2`, `Tertiary = 3`, `Info = 4`,
/// `Success = 5`, `Warning = 6`, `Error = 7`, `Dark = 8`, `Transparent = 9`,
/// `Inherit = 10`, `Surface = 11`. (An earlier version of this file had 10
/// variants, missing `Dark`/`Transparent`, sourced from a search snippet that
/// only listed the commonly-used subset; confirmed against the generated API
/// reference 2026-12-17.)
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
    /// The palette's info colour.
    Info,
    /// The palette's success colour.
    Success,
    /// The palette's warning colour.
    Warning,
    /// The palette's error colour.
    Error,
    /// The palette's dark colour.
    Dark,
    /// Fully transparent.
    Transparent,
    /// Inherit the surrounding text colour.
    Inherit,
    /// The palette's surface colour.
    Surface,
}

impl Color {
    /// All variants, in MudBlazor's declaration order.
    pub const ALL: &'static [Color] = &[
        Color::Default,
        Color::Primary,
        Color::Secondary,
        Color::Tertiary,
        Color::Info,
        Color::Success,
        Color::Warning,
        Color::Error,
        Color::Dark,
        Color::Transparent,
        Color::Inherit,
        Color::Surface,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_matches_mudblazor() {
        // MudBlazor `Color` enum: 12 variants (confirmed against the
        // generated API reference; see the module doc comment above).
        assert_eq!(Color::ALL.len(), 12);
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
    fn declaration_order_matches_mudblazor_discriminants() {
        assert_eq!(Color::ALL[1], Color::Primary);
        assert_eq!(Color::ALL[2], Color::Secondary);
        assert_eq!(Color::ALL[3], Color::Tertiary);
        assert_eq!(Color::ALL[4], Color::Info);
        assert_eq!(Color::ALL[5], Color::Success);
        assert_eq!(Color::ALL[6], Color::Warning);
        assert_eq!(Color::ALL[7], Color::Error);
        assert_eq!(Color::ALL[8], Color::Dark);
        assert_eq!(Color::ALL[9], Color::Transparent);
        assert_eq!(Color::ALL[10], Color::Inherit);
        assert_eq!(Color::ALL[11], Color::Surface);
    }
}
