//! Mirror of MudBlazor's `Severity` enum.

/// Message severity for alerts, snackbars, and similar components.
///
/// MudBlazor 7.8.0: `Normal = 0`, `Info = 1`, `Success = 2`, `Warning = 3`,
/// `Error = 4`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Severity {
    /// Neutral message with no colour emphasis.
    Normal,
    /// Informational message.
    Info,
    /// Success message.
    Success,
    /// Warning message.
    Warning,
    /// Error message.
    Error,
}

impl Severity {
    /// All variants in MudBlazor's declaration order.
    pub const ALL: &'static [Severity] = &[
        Severity::Normal,
        Severity::Info,
        Severity::Success,
        Severity::Warning,
        Severity::Error,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_matches_mudblazor() {
        assert_eq!(Severity::ALL.len(), 5);
    }

    #[test]
    fn normal_is_zero() {
        assert_eq!(Severity::ALL[0], Severity::Normal);
    }

    #[test]
    fn order_matches_enum_values() {
        assert_eq!(Severity::ALL[1], Severity::Info);
        assert_eq!(Severity::ALL[2], Severity::Success);
        assert_eq!(Severity::ALL[3], Severity::Warning);
        assert_eq!(Severity::ALL[4], Severity::Error);
    }
}
