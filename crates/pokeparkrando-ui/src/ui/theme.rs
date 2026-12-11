use eframe::egui;

pub(super) struct ThemePalette {
    primary: egui::Color32,
    pub(super) secondary: egui::Color32,
    pub(super) accent: egui::Color32,
    pub(super) success: egui::Color32,
    warning: egui::Color32,
    pub(super) error: egui::Color32,
    hyperlink: egui::Color32,
}

pub(crate) fn configure_theme(context: &egui::Context) {
    context.all_styles_mut(|style| apply_palette(&mut style.visuals));
}

pub(super) fn palette(dark_mode: bool) -> ThemePalette {
    if dark_mode {
        ThemePalette {
            primary: egui::Color32::from_gray(170),
            secondary: egui::Color32::from_gray(135),
            accent: egui::Color32::from_rgb(110, 170, 235),
            success: egui::Color32::from_rgb(120, 200, 130),
            warning: egui::Color32::from_rgb(255, 160, 40),
            error: egui::Color32::from_rgb(255, 90, 90),
            hyperlink: egui::Color32::from_rgb(110, 170, 235),
        }
    } else {
        ThemePalette {
            primary: egui::Color32::from_gray(80),
            secondary: egui::Color32::from_gray(105),
            accent: egui::Color32::from_rgb(0, 90, 158),
            success: egui::Color32::from_rgb(30, 110, 50),
            warning: egui::Color32::from_rgb(140, 75, 0),
            error: egui::Color32::from_rgb(180, 0, 0),
            hyperlink: egui::Color32::from_rgb(0, 90, 158),
        }
    }
}

fn apply_palette(visuals: &mut egui::Visuals) {
    let palette = palette(visuals.dark_mode);
    visuals.widgets.noninteractive.fg_stroke.color = palette.primary;
    visuals.weak_text_color = Some(palette.secondary);
    visuals.hyperlink_color = palette.hyperlink;
    visuals.warn_fg_color = palette.warning;
    visuals.error_fg_color = palette.error;
}
