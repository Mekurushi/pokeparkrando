use eframe::egui;

pub(super) struct ThemePalette {
    primary_text: egui::Color32,
    pub(super) secondary_text: egui::Color32,
    pub(super) accent_text: egui::Color32,
    pub(super) success_text: egui::Color32,
    warning_text: egui::Color32,
    pub(super) error_text: egui::Color32,
    hyperlink_text: egui::Color32,
}

pub(crate) fn configure_theme(context: &egui::Context) {
    context.all_styles_mut(|style| apply_palette(&mut style.visuals));
}

pub(super) fn palette(dark_mode: bool) -> ThemePalette {
    if dark_mode {
        ThemePalette {
            primary_text: egui::Color32::from_gray(170),
            secondary_text: egui::Color32::from_gray(135),
            accent_text: egui::Color32::from_rgb(110, 170, 235),
            success_text: egui::Color32::from_rgb(120, 200, 130),
            warning_text: egui::Color32::from_rgb(255, 160, 40),
            error_text: egui::Color32::from_rgb(255, 90, 90),
            hyperlink_text: egui::Color32::from_rgb(110, 170, 235),
        }
    } else {
        ThemePalette {
            primary_text: egui::Color32::from_gray(80),
            secondary_text: egui::Color32::from_gray(105),
            accent_text: egui::Color32::from_rgb(0, 90, 158),
            success_text: egui::Color32::from_rgb(30, 110, 50),
            warning_text: egui::Color32::from_rgb(140, 75, 0),
            error_text: egui::Color32::from_rgb(180, 0, 0),
            hyperlink_text: egui::Color32::from_rgb(0, 90, 158),
        }
    }
}

fn apply_palette(visuals: &mut egui::Visuals) {
    let palette = palette(visuals.dark_mode);
    visuals.widgets.noninteractive.fg_stroke.color = palette.primary_text;
    visuals.weak_text_color = Some(palette.secondary_text);
    visuals.hyperlink_color = palette.hyperlink_text;
    visuals.warn_fg_color = palette.warning_text;
    visuals.error_fg_color = palette.error_text;
}
