//! Application image assets: bundled Lucide icons + the LiquidGUI droplet logo.

use std::borrow::Cow;

use gpui::{AssetSource, IntoElement, Result, SharedString, Styled as _, img, px};

/// Asset path of the LiquidGUI brand logo (droplet between braces).
pub const BRAND_LOGO_PNG: &str = "brand/liquid-gui.png";

/// Embedded bytes of the brand logo PNG (256x256 RGBA, also shipped as the
/// packaging icon in `packaging/liquid-gui.png`).
pub const BRAND_LOGO_BYTES: &[u8] = include_bytes!("../assets/brand/liquid-gui.png");

/// Renders the LiquidGUI brand logo at the given size.
pub fn brand_emblem(size_px: f32) -> impl IntoElement {
    img(BRAND_LOGO_PNG).size(px(size_px))
}

gpui_kit_assets::icon_assets!(
    ExtraIcons,
    [
        Braces,
        Code,
        Columns2,
        Columns3,
        Download,
        FileCode,
        FilePlus,
        House,
        Keyboard,
        Save,
        SlidersHorizontal,
        Sparkles,
        Terminal,
        WandSparkles,
        ZoomIn,
        ZoomOut,
        RotateCcw,
    ]
);

pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match path {
            BRAND_LOGO_PNG => return Ok(Some(Cow::Borrowed(BRAND_LOGO_BYTES))),
            _ => {}
        }
        if let Some(bytes) = ExtraIcons.load(path)? {
            return Ok(Some(bytes));
        }
        gpui_kit_assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = gpui_kit_assets::Assets.list(path)?;
        paths.extend(ExtraIcons.list(path)?);
        if path.is_empty() || path == "brand" {
            paths.push(BRAND_LOGO_PNG.into());
        }
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}
