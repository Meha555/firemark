#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod command;
mod preview;
mod ui;

use app::FiremarkApp;
use eframe::egui;

const ICON: &[u8] = include_bytes!("../../assets/img/firemark.png");

fn load_icon() -> egui::IconData {
    let img = image::load_from_memory(ICON)
        .expect("embedded icon must be a valid image")
        .to_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 760.0])
            .with_min_inner_size([640.0, 480.0])
            .with_icon(load_icon()),
        ..Default::default()
    };
    eframe::run_native(
        "firemark GUI",
        options,
        Box::new(|_cc| Ok(Box::new(FiremarkApp::default()))),
    )
}
