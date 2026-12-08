use eframe::egui;

#[derive(Clone, Copy)]
pub(crate) enum StatusTone {
    Neutral,
    Accent,
    Success,
    Error,
}

struct StatusPalette {
    neutral: egui::Color32,
    accent: egui::Color32,
    success: egui::Color32,
    error: egui::Color32,
}

impl StatusPalette {
    fn from_visuals(visuals: &egui::Visuals) -> Self {
        let (accent, success) = if visuals.dark_mode {
            (
                egui::Color32::from_rgb(110, 170, 235),
                egui::Color32::from_rgb(120, 200, 130),
            )
        } else {
            (
                egui::Color32::from_rgb(0, 90, 158),
                egui::Color32::from_rgb(30, 110, 50),
            )
        };
        Self {
            neutral: visuals.weak_text_color(),
            accent,
            success,
            error: visuals.error_fg_color,
        }
    }
}

pub(crate) fn status_label(ui: &mut egui::Ui, text: &str, tone: StatusTone) -> egui::Response {
    let palette = StatusPalette::from_visuals(ui.visuals());
    let color = match tone {
        StatusTone::Neutral => palette.neutral,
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
