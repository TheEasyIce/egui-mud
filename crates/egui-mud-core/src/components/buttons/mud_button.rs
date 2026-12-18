//! `MudButton`: a clickable button. Mirrors MudBlazor's `MudButton`.
//!
//! This first cut uses egui's default widget chrome (fill/stroke/rounding
//! come straight from the ambient `Visuals`, the same source `egui::Button`
//! itself uses). MudBlazor-specific variant/colour styling (`Variant::Filled`
//! + `Color::Primary`, etc.) lands once the theme bridges to egui's
//! `Visuals` (P3).
//!
//! `content` accepts text or a closure (see `IntoContent`). `.show()` always
//! returns a real, click-sensed `Response` -- a closure's own return value
//! is currently discarded. That's a deliberate simplification, not a design
//! decision: it keeps `.clicked()` chaining directly off `.show()` for the
//! common (text) case without needing the full `Response`/`InnerResponse<R>`
//! split yet. Revisit once something actually needs a closure's return
//! value back out.

use egui::{AsIdSalt, IdSalt, Response, Sense, Ui};

use crate::content::IntoContent;

/// A clickable button. Call a builder method (or none) then `.show(ui, ..)`.
pub struct MudButton;

impl MudButton {
    /// Disable the button: it still renders, but does not respond to clicks.
    pub fn disabled(self, disabled: bool) -> MudButtonProps {
        MudButtonProps::default().disabled(disabled)
    }

    /// Give this button a stable id salt, scoped to its parent `Ui`. Only
    /// needed if egui's own position-based auto-id would collide, e.g.
    /// several otherwise-identical buttons created in a loop.
    pub fn key(self, key: impl AsIdSalt) -> MudButtonProps {
        MudButtonProps::default().key(key)
    }

    /// Render with egui's default button chrome. `content` is text or a
    /// closure; see `IntoContent`.
    pub fn show<C: IntoContent>(self, ui: &mut Ui, content: C) -> Response {
        MudButtonProps::default().show(ui, content)
    }
}

/// Configured `MudButton` state, returned by `MudButton`'s builder methods.
#[derive(Clone, Default)]
#[must_use = "call .show(ui, content) to render"]
pub struct MudButtonProps {
    disabled: bool,
    id_salt: Option<IdSalt>,
}

impl MudButtonProps {
    /// Disable the button: it still renders, but does not respond to clicks.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Give this button a stable id salt (see `MudButton::key`).
    pub fn key(mut self, key: impl AsIdSalt) -> Self {
        self.id_salt = Some(IdSalt::new(key));
        self
    }

    /// Render with egui's default button chrome. See the module doc comment
    /// for what happens to a closure's own return value.
    pub fn show<C: IntoContent>(self, ui: &mut Ui, content: C) -> Response {
        let id_salt = self.id_salt.unwrap_or_else(|| IdSalt::new("mud_button"));
        let id = ui.scope_id().with_salt(id_salt);
        let base = ui.visuals().widgets.inactive;

        let frame = egui::Frame::new()
            .corner_radius(base.corner_radius)
            .fill(base.weak_bg_fill)
            .stroke(base.bg_stroke);

        let frame_response = frame.show(ui, |ui| {
            content.into_content(ui);
        });

        let sense = if self.disabled {
            Sense::hover()
        } else {
            Sense::click()
        };
        ui.interact(frame_response.response.rect, id, sense)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabled_button_senses_clicks() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let response = MudButton.show(ui, "Save");
            assert!(response.sense.senses_click());
        });
        output.textures_delta.clear();
    }

    #[test]
    fn disabled_button_does_not_sense_clicks() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let response = MudButton.disabled(true).show(ui, "Save");
            assert!(!response.sense.senses_click());
        });
        output.textures_delta.clear();
    }

    #[test]
    fn closure_content_renders_without_panicking() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let _ = MudButton.show(ui, |ui: &mut Ui| {
                ui.label("Save");
            });
        });
        output.textures_delta.clear();
    }
}
