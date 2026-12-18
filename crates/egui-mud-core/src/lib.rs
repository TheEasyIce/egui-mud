//! Core types, enums, and theme for egui-mud.

pub mod components;
pub mod content;
pub mod enums;
pub mod theme;
pub use components::buttons::{MudButton, MudButtonProps};

pub use content::IntoContent;

pub use enums::{Color, Severity, Size, Typo, Variant};
pub use theme::{
    LayoutProperties, MudTheme, Palette, Rgba, Shadow, ShadowLayer, Shadows, TextStyle, Typography,
    ZIndex,
};
