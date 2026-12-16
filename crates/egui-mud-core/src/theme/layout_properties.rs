//! MudBlazor `LayoutProperties` mirror.

/// Layout metrics used by `MudLayout`, `MudDrawer`, `MudAppBar`.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutProperties {
    /// Default border radius for cards, buttons, etc., in logical pixels.
    pub default_border_radius: f32,
    /// Drawer width on the left side, in logical pixels.
    pub drawer_width_left: f32,
    /// Drawer width on the right side, in logical pixels.
    pub drawer_width_right: f32,
    /// Mini drawer width on the left side, in logical pixels.
    pub drawer_mini_width_left: f32,
    /// Mini drawer width on the right side, in logical pixels.
    pub drawer_mini_width_right: f32,
    /// App bar height, in logical pixels.
    pub appbar_height: f32,
}

impl Default for LayoutProperties {
    /// MudBlazor defaults: 4px radius, 240px drawer widths, 56px mini drawer
    /// widths, 64px app bar height.
    fn default() -> Self {
        Self {
            default_border_radius: 4.0,
            drawer_width_left: 240.0,
            drawer_width_right: 240.0,
            drawer_mini_width_left: 56.0,
            drawer_mini_width_right: 56.0,
            appbar_height: 64.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_positive() {
        let l = LayoutProperties::default();
        assert!(l.default_border_radius > 0.0);
        assert!(l.drawer_width_left > 0.0);
        assert!(l.drawer_width_right > 0.0);
        assert!(l.appbar_height > 0.0);
    }

    #[test]
    fn mini_drawer_is_narrower_than_regular() {
        let l = LayoutProperties::default();
        assert!(l.drawer_mini_width_left < l.drawer_width_left);
        assert!(l.drawer_mini_width_right < l.drawer_width_right);
    }
}
