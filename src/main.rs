#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod binding;
mod descriptor;
mod device;
mod keycodes;
mod profile;
mod protocol;
mod ui;

use eframe::egui;

const WINDOW_SIZE: [f32; 2] = [1080.0, 700.0];
const MIN_WINDOW_SIZE: [f32; 2] = [480.0, 560.0];

fn main() -> eframe::Result {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("macro-keyboard-rs")
            .with_inner_size(WINDOW_SIZE)
            .with_min_inner_size(MIN_WINDOW_SIZE),
        ..Default::default()
    };
    eframe::run_native(
        "Macro Keyboard",
        options,
        Box::new(|cc| {
            ui::theme::apply(&cc.egui_ctx);
            let ctx = cc.egui_ctx.clone();
            let link = device::spawn(move || ctx.request_repaint());
            Ok(Box::new(app::App::open(link, profile::default_path())))
        }),
    )
}
