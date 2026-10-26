//! Material 3 color roles, egui visuals and type scaling.

use eframe::egui::{
    Color32, Context, CornerRadius, FontFamily, FontId, Stroke, Style, TextFormat, TextStyle,
    Visuals,
};

/// Application colors expressed as Material 3-inspired surface, content and
/// semantic roles. Syntax colors live here as well so both themes stay coherent.
#[derive(Clone)]
pub struct Palette {
    // Surface and content roles.
    pub panel: Color32,
    pub panel_alt: Color32,
    pub surface_high: Color32,
    pub editor_bg: Color32,
    pub border: Color32,
    pub hover: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub accent_soft: Color32,
    pub on_accent_soft: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub error: Color32,
    pub error_bg: Color32,
    pub on_error: Color32,
    pub success_bg: Color32,
    // Syntax roles.
    pub syn_comment: Color32,
    pub syn_string: Color32,
    pub syn_number: Color32,
    pub syn_keyword: Color32,
    pub syn_tag: Color32,
    pub syn_filter: Color32,
    pub syn_property: Color32,
    pub syn_operator: Color32,
    pub syn_punct: Color32,
    pub syn_delim: Color32,
    pub syn_html_tag: Color32,
    pub syn_html_attr: Color32,
}

impl Palette {
    /// Material 3 baseline dark scheme with tuned syntax colors.
    pub fn dark() -> Self {
        Palette {
            panel: Color32::from_rgb(0x14, 0x12, 0x18),
            panel_alt: Color32::from_rgb(0x21, 0x1F, 0x26),
            surface_high: Color32::from_rgb(0x2B, 0x29, 0x30),
            editor_bg: Color32::from_rgb(0x1D, 0x1B, 0x20),
            border: Color32::from_rgb(0x49, 0x45, 0x4F),
            hover: Color32::from_rgb(0x36, 0x34, 0x3B),
            text: Color32::from_rgb(0xE6, 0xE0, 0xE9),
            dim: Color32::from_rgb(0xCA, 0xC4, 0xD0),
            faint: Color32::from_rgb(0x93, 0x8F, 0x99),
            accent: Color32::from_rgb(0xD0, 0xBC, 0xFF),
            on_accent: Color32::from_rgb(0x38, 0x1E, 0x72),
            accent_soft: Color32::from_rgb(0x4F, 0x37, 0x8B),
            on_accent_soft: Color32::from_rgb(0xEA, 0xDD, 0xFF),
            success: Color32::from_rgb(0x9D, 0xD6, 0xB0),
            warning: Color32::from_rgb(0xF0, 0xC5, 0x6C),
            error: Color32::from_rgb(0xF2, 0xB8, 0xB5),
            error_bg: Color32::from_rgb(0x8C, 0x1D, 0x18),
            on_error: Color32::from_rgb(0xF9, 0xDE, 0xDC),
            success_bg: Color32::from_rgb(0x1F, 0x3A, 0x2B),
            syn_comment: Color32::from_rgb(0x93, 0x8F, 0x99),
            syn_string: Color32::from_rgb(0xB5, 0xD6, 0xA7),
            syn_number: Color32::from_rgb(0xEF, 0xB8, 0x8C),
            syn_keyword: Color32::from_rgb(0xD0, 0xBC, 0xFF),
            syn_tag: Color32::from_rgb(0xA8, 0xC7, 0xFA),
            syn_filter: Color32::from_rgb(0x80, 0xD5, 0xE4),
            syn_property: Color32::from_rgb(0xE6, 0xE0, 0xE9),
            syn_operator: Color32::from_rgb(0xCF, 0xBD, 0xFE),
            syn_punct: Color32::from_rgb(0xCA, 0xC4, 0xD0),
            syn_delim: Color32::from_rgb(0x93, 0x8F, 0x99),
            syn_html_tag: Color32::from_rgb(0xEF, 0xB8, 0xC8),
            syn_html_attr: Color32::from_rgb(0xEF, 0xB8, 0x8C),
        }
    }

    /// Material 3 baseline light scheme.
    pub fn light() -> Self {
        Palette {
            panel: Color32::from_rgb(0xFE, 0xF7, 0xFF),
            panel_alt: Color32::from_rgb(0xF3, 0xED, 0xF7),
            surface_high: Color32::from_rgb(0xEC, 0xE6, 0xF0),
            editor_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            border: Color32::from_rgb(0xCA, 0xC4, 0xD0),
            hover: Color32::from_rgb(0xE6, 0xE0, 0xE9),
            text: Color32::from_rgb(0x1D, 0x1B, 0x20),
            dim: Color32::from_rgb(0x49, 0x45, 0x4F),
            faint: Color32::from_rgb(0x79, 0x74, 0x7E),
            accent: Color32::from_rgb(0x67, 0x50, 0xA4),
            on_accent: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            accent_soft: Color32::from_rgb(0xEA, 0xDD, 0xFF),
            on_accent_soft: Color32::from_rgb(0x21, 0x00, 0x5D),
            success: Color32::from_rgb(0x28, 0x63, 0x3B),
            warning: Color32::from_rgb(0x7D, 0x57, 0x00),
            error: Color32::from_rgb(0xB3, 0x26, 0x1E),
            error_bg: Color32::from_rgb(0xF9, 0xDE, 0xDC),
            on_error: Color32::from_rgb(0x41, 0x0E, 0x0B),
            success_bg: Color32::from_rgb(0xD8, 0xEE, 0xDE),
            syn_comment: Color32::from_rgb(0x79, 0x74, 0x7E),
            syn_string: Color32::from_rgb(0x38, 0x6A, 0x20),
            syn_number: Color32::from_rgb(0x8B, 0x4A, 0x24),
            syn_keyword: Color32::from_rgb(0x67, 0x50, 0xA4),
            syn_tag: Color32::from_rgb(0x35, 0x5D, 0xA8),
            syn_filter: Color32::from_rgb(0x00, 0x63, 0x71),
            syn_property: Color32::from_rgb(0x1D, 0x1B, 0x20),
            syn_operator: Color32::from_rgb(0x67, 0x50, 0xA4),
            syn_punct: Color32::from_rgb(0x49, 0x45, 0x4F),
            syn_delim: Color32::from_rgb(0x79, 0x74, 0x7E),
            syn_html_tag: Color32::from_rgb(0x9A, 0x25, 0x4D),
            syn_html_attr: Color32::from_rgb(0x8B, 0x4A, 0x24),
        }
    }

    pub fn text_format(&self, font: &FontId, color: Color32) -> TextFormat {
        TextFormat {
            font_id: font.clone(),
            color,
            ..Default::default()
        }
    }

    pub fn comment_format(&self, font: &FontId) -> TextFormat {
        TextFormat {
            font_id: font.clone(),
            color: self.syn_comment,
            italics: true,
            ..Default::default()
        }
    }
}

/// The Material visual scheme applied to the egui context.
pub fn visuals(pal: &Palette, dark: bool) -> Visuals {
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    v.panel_fill = pal.panel;
    v.window_fill = pal.panel_alt;
    v.extreme_bg_color = pal.editor_bg;
    v.faint_bg_color = pal.panel_alt;
    v.override_text_color = Some(pal.text);
    v.hyperlink_color = pal.accent;
    v.window_stroke = Stroke::new(1.0, pal.border);

    v.selection.bg_fill = pal.accent_soft;
    v.selection.stroke = Stroke::new(1.0, pal.accent);

    v.widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, pal.dim);
    v.widgets.noninteractive.bg_stroke = Stroke::NONE;
    v.widgets.noninteractive.corner_radius = CornerRadius::same(12);

    v.widgets.inactive.bg_fill = pal.panel_alt;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text);
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.inactive.corner_radius = CornerRadius::same(12);

    v.widgets.hovered.bg_fill = pal.hover;
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, pal.text);
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.hovered.corner_radius = CornerRadius::same(12);

    v.widgets.active.bg_fill = pal.accent_soft;
    v.widgets.active.fg_stroke = Stroke::new(1.0, pal.on_accent_soft);
    v.widgets.active.bg_stroke = Stroke::NONE;
    v.widgets.active.corner_radius = CornerRadius::same(12);

    v
}

/// Material type scale and comfortable component metrics for a given zoom.
pub fn apply_fonts(ctx: &Context, scale: f32) {
    ctx.all_styles_mut(|style: &mut Style| {
        style.text_styles = [
            (
                TextStyle::Heading,
                FontId::new(22.0 * scale, FontFamily::Proportional),
            ),
            (
                TextStyle::Body,
                FontId::new(14.0 * scale, FontFamily::Proportional),
            ),
            (
                TextStyle::Button,
                FontId::new(14.0 * scale, FontFamily::Proportional),
            ),
            (
                TextStyle::Small,
                FontId::new(12.0 * scale, FontFamily::Proportional),
            ),
            (
                TextStyle::Monospace,
                FontId::new(14.0 * scale, FontFamily::Monospace),
            ),
        ]
        .into();
        style.spacing.item_spacing = eframe::egui::vec2(8.0, 8.0);
        style.spacing.button_padding = eframe::egui::vec2(12.0, 8.0);
        style.spacing.menu_margin = eframe::egui::Margin::same(8);
    });
}

/// Font used by the three code editors.
pub fn editor_font(scale: f32) -> FontId {
    FontId::new(14.0 * scale, FontFamily::Monospace)
}
