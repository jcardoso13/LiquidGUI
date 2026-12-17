//! LiquidGUI — GPU-accelerated desktop workbench for the Liquid template
//! language, powered by Fluid-rs and GPUI with NTT DATA-inspired design.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod editor;
mod file_dialog;
mod help;
mod highlight;
mod output_format;
mod persistence;
mod render;
mod samples;
mod theme;

use std::sync::Arc;

use gpui::{App, AppContext as _, Bounds, WindowBounds, px, size};
use gpui_component::{Root, TitleBar};

use crate::app::LiquidApp;
use crate::assets::{AppAssets, BRAND_LOGO_BYTES};

fn main() {
    gpui_platform::application()
        .with_assets(AppAssets)
        .run(|cx: &mut App| {
            gpui_component::init(cx);
            app::bind_keys(cx);

            let bounds = Bounds::centered(None, size(px(1440.0), px(900.0)), cx);
            let mut options = TitleBar::window_options();
            options.window_bounds = Some(WindowBounds::Windowed(bounds));
            options.window_min_size = Some(size(px(900.0), px(580.0)));
            options.app_id = Some("liquid-gui".into());
            options.icon = image::load_from_memory(BRAND_LOGO_BYTES)
                .ok()
                .map(|img| Arc::new(img.to_rgba8()));

            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            let open = cx.open_window(options, |window, cx| {
                let view = cx.new(|cx| LiquidApp::new(window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            });
            cx.spawn(async move |cx| {
                if let Err(err) = open.await {
                    eprintln!("failed to open LiquidGUI window: {err:#}");
                    cx.update(|cx| cx.quit());
                    return;
                }
                cx.update(|cx| cx.activate(true));
            })
            .detach();
        });
}

