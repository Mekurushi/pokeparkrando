use std::path::Path;

use eframe::egui;

pub(crate) fn path_label(ui: &mut egui::Ui, path: &Path) -> egui::Response {
    let text = path.display().to_string();
    ui.add(
        egui::Label::new(egui::RichText::new(&text).monospace())
            .truncate()
            .selectable(true),
    )
    .on_hover_text(text)
}
