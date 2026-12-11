use std::fmt::Debug;
use std::hash::Hash;
use std::time::Duration;

use eframe::egui;

pub(crate) fn copy_button(
    ui: &mut egui::Ui,
    id_source: impl Hash + Debug,
    text: &str,
    label: &str,
) -> egui::Response {
    let feedback_id = ui.make_persistent_id(id_source);
    let now = ui.input(|input| input.time);
    let copied_until = ui
        .data(|data| data.get_temp::<f64>(feedback_id))
        .unwrap_or_default();
    let copied = now < copied_until;

    let response = ui.add_enabled(
        !copied,
        egui::Button::new(if copied { "Copied" } else { label }),
    );
    if response.clicked() {
        ui.ctx().copy_text(text.to_owned());
        ui.data_mut(|data| {
            let _key = data.insert_temp(feedback_id, now + 2.0);
        });
        ui.ctx().request_repaint_after(Duration::from_secs(2));
    }
    response
}
