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
    configure_graphics_backend();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 880.0])
            .with_min_inner_size([920.0, 600.0])
            .with_title("LiquidGUI"),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    eframe::run_native(
        "LiquidGUI",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}

/// WSLg commonly advertises a Wayland/EGL device that Mesa cannot initialize.
/// Select X11 and llvmpipe before winit creates its event loop. This must happen
/// in the executable as well as the package launcher so `cargo run` works too.
fn configure_graphics_backend() {
    if std::env::var_os("LIQUIDGUI_NATIVE_GL").is_some() {
        return;
    }

    let is_wsl = std::env::var_os("WSL_DISTRO_NAME").is_some()
        || std::fs::read_to_string("/proc/version")
            .map(|version| version.to_ascii_lowercase().contains("microsoft"))
            .unwrap_or(false);
    if !is_wsl {
        return;
    }

    std::env::remove_var("WAYLAND_DISPLAY");
    std::env::set_var("LIBGL_ALWAYS_SOFTWARE", "1");
    std::env::set_var("GALLIUM_DRIVER", "llvmpipe");
}
