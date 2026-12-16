//! MudBlazor `ZIndex` mirror: stacking order for the overlay surfaces.

/// Z-index constants matching MudBlazor's `ZIndex` class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZIndex {
    /// Drawer layer.
    pub drawer: u32,
    /// App bar layer.
    pub appbar: u32,
    /// Dialog layer.
    pub dialog: u32,
    /// Popover layer.
    pub popover: u32,
    /// Snackbar layer.
    pub snackbar: u32,
    /// Tooltip layer.
    pub tooltip: u32,
}

impl Default for ZIndex {
    /// MudBlazor defaults: 1100, 1300, 1400, 1500, 1600, 1700.
    fn default() -> Self {
        Self {
            drawer: 1100,
            appbar: 1300,
            dialog: 1400,
            popover: 1500,
            snackbar: 1600,
            tooltip: 1700,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strictly_increasing() {
        let z = ZIndex::default();
        assert!(z.drawer < z.appbar);
        assert!(z.appbar < z.dialog);
        assert!(z.dialog < z.popover);
        assert!(z.popover < z.snackbar);
        assert!(z.snackbar < z.tooltip);
    }
}
