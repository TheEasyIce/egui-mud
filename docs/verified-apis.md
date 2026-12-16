# Verified API signatures

This file records docs.rs signatures that the implementation will rely on.
Each entry must be populated with a pasted signature and a source URL before
the corresponding code is written.

## egui 0.37.x
- `eframe::App` — (pending: paste trait signature)
- `egui::Visuals` — (pending: paste struct fields)
- `egui::Context` style setters — (pending)
- `egui::containers::Panel` / `show_inside` — (pending)
- `egui::Image::from_bytes` / `fit_to_exact_size` / `tint` — (pending)
- `egui::Response::widget_info` — (pending)

## egui_extras 0.37.x
- `DatePickerButton` — (pending)

## egui_kittest 0.37.x
- `Harness::new_ui` / `get_by_label` — (pending)
