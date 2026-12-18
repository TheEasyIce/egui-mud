//! The egui-mud facade: re-exports `egui` and ported MudBlazor components.

pub use egui;

#[cfg(feature = "components")]
pub use egui_mud_core::{IntoContent, MudButton, MudButtonProps};
