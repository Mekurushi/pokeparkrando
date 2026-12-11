use eframe::egui;

use super::theme;

#[derive(Clone, Copy)]
pub(crate) enum StatusTone {
    Neutral,
    Accent,
    Success,
    Error,
}

pub(crate) fn status_label(ui: &mut egui::Ui, text: &str, tone: StatusTone) -> egui::Response {
    let palette = theme::palette(ui.visuals().dark_mode);
    let color = match tone {
        StatusTone::Neutral => palette.secondary_text,
        StatusTone::Accent => palette.accent_text,
        StatusTone::Success => palette.success_text,
        StatusTone::Error => palette.error_text,
    };
    let text = egui::RichText::new(text).color(color);
    match tone {
        StatusTone::Neutral => ui.label(text),
        StatusTone::Accent | StatusTone::Success | StatusTone::Error => ui.strong(text),
    }
}
