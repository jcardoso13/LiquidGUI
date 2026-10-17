//! LiquidGUI — a desktop workbench for the Liquid template language,
//! powered by the LiquidRust engine.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod editor;
mod file_dialog;
mod help;
mod highlight;
mod render;
mod samples;
mod theme;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 880.0])
            .with_min_inner_size([920.0, 600.0])
            .with_title("LiquidGUI"),
        ..Default::default()
    };

    eframe::run_native(
        "LiquidGUI",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
