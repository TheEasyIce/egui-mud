//! Mirror of MudBlazor's `Size` enum.

/// Component size, matching MudBlazor's `Size` enum.
///
/// MudBlazor 8.13.0: `Small = 0`, `Medium = 1`, `Large = 2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Size {
    /// Smallest size.
    Small,
    /// Medium (default) size.
    Medium,
    /// Largest size.
    Large,
}

impl Size {
    /// All variants in MudBlazor's declaration order.
    pub const ALL: &'static [Size] = &[Size::Small, Size::Medium, Size::Large];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_matches_mudblazor() {
        assert_eq!(Size::ALL.len(), 3);
    }

    #[test]
    fn order_matches_enum_values() {
        assert_eq!(Size::ALL[0], Size::Small);
        assert_eq!(Size::ALL[1], Size::Medium);
        assert_eq!(Size::ALL[2], Size::Large);
    }
}
