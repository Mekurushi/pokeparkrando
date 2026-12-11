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
        StatusTone::Neutral => palette.secondary,
        StatusTone::Accent => palette.accent,
        StatusTone::Success => palette.success,
        StatusTone::Error => palette.error,
    };
    let text = egui::RichText::new(text).color(color);
    match tone {
        StatusTone::Neutral => ui.label(text),
        StatusTone::Accent | StatusTone::Success | StatusTone::Error => ui.strong(text),
    }
}
