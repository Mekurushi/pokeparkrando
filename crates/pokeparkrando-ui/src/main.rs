#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui;
use rfd::{MessageDialog, MessageLevel};

mod app;
mod close_guard;
mod error;
mod patcher;
mod ui;
mod updater;
mod workspace;

use app::PokeparkRandoApp;

const APP_ID: &str = "pokeparkrando";
const APP_TITLE: &str = concat!(
    "Pokepark Archipelago Patcher Version ",
    env!("CARGO_PKG_VERSION")
);
const ICON: &[u8] = include_bytes!("../../../assets/icon.png");

fn main() {
    if let Err(error) = run() {
        let _shown = MessageDialog::new()
            .set_level(MessageLevel::Error)
            .set_title("Pokepark Archipelago Patcher could not start")
            .set_description(format!("The application could not start:\n\n{error}"))
            .show();
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let icon = eframe::icon_data::from_png_bytes(ICON)?;
    let options = eframe::NativeOptions {
        centered: true,
        viewport: egui::ViewportBuilder::default()
            .with_app_id(APP_ID)
            .with_title(APP_TITLE)
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        APP_TITLE,
        options,
        Box::new(|context| Ok(Box::new(PokeparkRandoApp::new(context)))),
    )?;
    Ok(())
}
