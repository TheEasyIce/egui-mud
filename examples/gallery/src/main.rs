//! Gallery: a growing set of example pages, one per component. Also the
//! wasm demo (see the `wasm` CI job).

use egui_mud::MudButton;

fn main() -> eframe::Result {
    eframe::run_native(
        "egui-mud gallery",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(GalleryApp::default()))),
    )
}

#[derive(Default)]
struct GalleryApp {
    clicks: u32,
}

impl eframe::App for GalleryApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.heading("egui-mud gallery");
        ui.label("MudButton");
        if MudButton.show(ui, "Click me").clicked() {
            self.clicks += 1;
        }
        ui.label(format!("Clicks: {}", self.clicks));
    }
}
