//! Mirror of MudBlazor's `Variant` enum.

/// Visual variant for buttons, alerts, inputs, and similar components.
///
/// MudBlazor's `Variant` has three variants: `Text`, `Filled`, `Outlined`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Variant {
    /// No background or border.
    Text,
    /// Solid filled interior.
    Filled,
    /// Outline around the edge.
    Outlined,
}

impl Variant {
    /// All variants.
    pub const ALL: &'static [Variant] = &[Variant::Text, Variant::Filled, Variant::Outlined];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_matches_mudblazor() {
        // MudBlazor 8.10.0 Variant enum: Text = 0, Filled = 1, Outlined = 2.
        assert_eq!(Variant::ALL.len(), 3);
    }

    #[test]
    fn text_is_default_position() {
        assert_eq!(Variant::ALL[0], Variant::Text);
        assert_eq!(Variant::ALL[1], Variant::Filled);
        assert_eq!(Variant::ALL[2], Variant::Outlined);
    }
}
