//! The authoring API's single `.show(ui, content)` content parameter.
//!
//! One method accepts either text or a closure: `MudButton.show(ui, "Save")`
//! or `MudButton.show(ui, |ui| { .. })`. This is the coherence probe from
//! blueprint §18/P2-1, left unresolved by the spike: a blanket
//! `impl<F: FnOnce(&mut Ui) -> R> IntoContent for F` must coexist with
//! concrete impls for `&str`/`String`/`&String`/`Cow<str>`. `FnOnce` is
//! `#[fundamental]` in the standard library, which is *expected*, not
//! guaranteed, to make the coherence checker accept this.
//!
//! STATUS: unverified until this compiles. If it fails with E0119
//! (conflicting implementations), the fallback -- already proven to work in
//! the P2 spike -- is a wrapper type `Content<'a, T>` with two constructors
//! instead of this blanket impl. Report the exact error back if it fails;
//! the fallback is a small, contained swap.

use std::borrow::Cow;

use egui::{Response, Ui};

/// Anything that can be the content of a component: text, or a closure that
/// draws arbitrary content and returns a value.
pub trait IntoContent {
    /// What showing this content produces: `Response` for text; `R` for a
    /// closure returning `R` (a component wraps that in `InnerResponse<R>`
    /// itself where it needs both a frame response and `R`).
    type Output;

    /// Draw this content into `ui`.
    fn into_content(self, ui: &mut Ui) -> Self::Output;
}

impl IntoContent for &str {
    type Output = Response;
    fn into_content(self, ui: &mut Ui) -> Response {
        ui.label(self)
    }
}

impl IntoContent for String {
    type Output = Response;
    fn into_content(self, ui: &mut Ui) -> Response {
        ui.label(self)
    }
}

impl IntoContent for &String {
    type Output = Response;
    fn into_content(self, ui: &mut Ui) -> Response {
        ui.label(self.as_str())
    }
}

impl<'a> IntoContent for Cow<'a, str> {
    type Output = Response;
    fn into_content(self, ui: &mut Ui) -> Response {
        ui.label(self.as_ref())
    }
}

impl<F, R> IntoContent for F
where
    F: FnOnce(&mut Ui) -> R,
{
    type Output = R;
    fn into_content(self, ui: &mut Ui) -> R {
        self(ui)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// If this function compiles, the coherence probe passed: the blanket
    /// closure impl coexists with the concrete text impls. This is the
    /// actual experiment -- a type error here (E0119) means fall back to
    /// the wrapper-type approach.
    fn accepts_any_content<C: IntoContent>(_: C) {}

    #[test]
    fn all_content_kinds_satisfy_the_bound() {
        accepts_any_content("a str");
        accepts_any_content(String::from("a String"));
        let owned = String::from("a &String");
        accepts_any_content(&owned);
        accepts_any_content(Cow::Borrowed("a Cow"));
        accepts_any_content(|_ui: &mut Ui| 42usize);
    }

    #[test]
    fn text_content_renders_a_label() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let resp = "hello".into_content(ui);
            assert!(ui.is_rect_visible(resp.rect));
        });
        output.textures_delta.clear();
    }

    #[test]
    fn closure_content_returns_its_value() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let v = (|ui: &mut Ui| {
                ui.label("hi");
                42usize
            })
            .into_content(ui);
            assert_eq!(v, 42);
        });
        output.textures_delta.clear();
    }
}
