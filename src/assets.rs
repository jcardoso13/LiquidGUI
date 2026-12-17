//! Application SVG assets: bundled Lucide icons + NTT DATA-inspired LiquidGUI emblem.

use std::borrow::Cow;

use gpui::{AssetSource, Hsla, IntoElement, ParentElement as _, Result, SharedString, Styled as _, div, px, svg};

/// Path to the primary blue dynamic-loop layer of the LiquidGUI brand mark.
pub const BRAND_LOOP_SVG: &str = "brand/liquid-loop.svg";
/// Path to the amber accent node layer of the LiquidGUI brand mark.
pub const BRAND_NODE_SVG: &str = "brand/liquid-node.svg";

/// Renders the two-layer NTT DATA-inspired Dynamic Loop brand emblem.
pub fn brand_emblem(size_px: f32, loop_color: Hsla, node_color: Hsla) -> impl IntoElement {
    div()
        .relative()
        .size(px(size_px))
        .flex_shrink_0()
        .child(
            svg()
                .path(BRAND_LOOP_SVG)
                .size(px(size_px))
                .text_color(loop_color),
        )
        .child(
            svg()
                .path(BRAND_NODE_SVG)
                .absolute()
                .top_0()
                .left_0()
                .size(px(size_px))
                .text_color(node_color),
        )
}

/// An original geometric mark inspired by flowing data loops and Liquid braces.
const BRAND_LOOP_BYTES: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" fill="none">
  <path d="M46.5 18.5C41.8 11.6 33.4 8.2 24.8 10.6C14.7 13.4 8.8 23.9 11.6 34C14.4 44.1 24.9 50 35 47.2C43.2 44.9 48.8 37.8 49.4 29.6" stroke="currentColor" stroke-width="5.2" stroke-linecap="round"/>
  <path d="M23.5 34.5C21.2 29.8 23.1 24.1 27.8 21.8C32.5 19.5 38.2 21.4 40.5 26.1C42.2 29.6 41.5 33.8 39 36.6C35.2 40.8 28.6 40.6 25.1 36.4" stroke="currentColor" stroke-width="4.2" stroke-linecap="round"/>
  <path d="M18 46.5C23.5 52.8 32.8 55.4 41.4 52.2C47.7 49.8 52.4 44.7 54.4 38.5" stroke="currentColor" stroke-width="3.6" stroke-linecap="round"/>
</svg>"#;

/// Amber signal node positioned at the crest of the loop.
const BRAND_NODE_BYTES: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" fill="none">
  <circle cx="48.5" cy="19.5" r="5.5" fill="currentColor"/>
</svg>"#;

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
            BRAND_LOOP_SVG => return Ok(Some(Cow::Borrowed(BRAND_LOOP_BYTES))),
            BRAND_NODE_SVG => return Ok(Some(Cow::Borrowed(BRAND_NODE_BYTES))),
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
            paths.push(BRAND_LOOP_SVG.into());
            paths.push(BRAND_NODE_SVG.into());
        }
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}
