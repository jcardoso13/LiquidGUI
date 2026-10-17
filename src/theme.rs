//! Application palette, egui visuals and font scaling.

use eframe::egui::{
    Color32, Context, FontFamily, FontId, Stroke, Style, TextFormat, TextStyle, Visuals,
};

/// Everything colored in the app lives here: chrome colors plus the syntax
/// colors used by the editor highlighters.
#[derive(Clone)]
pub struct Palette {
    // chrome
    pub panel: Color32,
    pub panel_alt: Color32,
    pub editor_bg: Color32,
    pub border: Color32,
    pub hover: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub error: Color32,
    pub error_bg: Color32,
    pub success_bg: Color32,
    // syntax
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
    /// Midnight-violet dark theme.
    pub fn dark() -> Self {
        Palette {
            panel: Color32::from_rgb(0x17, 0x1A, 0x23),
            panel_alt: Color32::from_rgb(0x1E, 0x22, 0x2E),
            editor_bg: Color32::from_rgb(0x11, 0x13, 0x1A),
            border: Color32::from_rgb(0x2A, 0x2F, 0x3E),
            hover: Color32::from_rgb(0x25, 0x2A, 0x38),
            text: Color32::from_rgb(0xE6, 0xE9, 0xF2),
            dim: Color32::from_rgb(0x9A, 0xA3, 0xB8),
            faint: Color32::from_rgb(0x5C, 0x64, 0x78),
            accent: Color32::from_rgb(0x8B, 0x7C, 0xF7),
            accent_soft: Color32::from_rgb(0x2C, 0x2A, 0x4E),
            success: Color32::from_rgb(0x5F, 0xD0, 0x8A),
            warning: Color32::from_rgb(0xF2, 0xC1, 0x4E),
            error: Color32::from_rgb(0xF2, 0x6D, 0x6D),
            error_bg: Color32::from_rgb(0x33, 0x1D, 0x24),
            success_bg: Color32::from_rgb(0x18, 0x2A, 0x22),
            syn_comment: Color32::from_rgb(0x5A, 0x64, 0x80),
            syn_string: Color32::from_rgb(0x9E, 0xCE, 0x6A),
            syn_number: Color32::from_rgb(0xFF, 0x9E, 0x64),
            syn_keyword: Color32::from_rgb(0xBB, 0x9A, 0xF7),
            syn_tag: Color32::from_rgb(0x7A, 0xA2, 0xF7),
            syn_filter: Color32::from_rgb(0x7D, 0xCF, 0xFF),
            syn_property: Color32::from_rgb(0xC0, 0xCA, 0xF5),
            syn_operator: Color32::from_rgb(0x89, 0xDD, 0xFF),
            syn_punct: Color32::from_rgb(0x8F, 0x98, 0xB0),
            syn_delim: Color32::from_rgb(0x6B, 0x74, 0x90),
            syn_html_tag: Color32::from_rgb(0xF7, 0x76, 0x8E),
            syn_html_attr: Color32::from_rgb(0xFF, 0x9E, 0x64),
        }
    }

    /// Soft paper-light theme.
    pub fn light() -> Self {
        Palette {
            panel: Color32::from_rgb(0xFC, 0xFC, 0xFE),
            panel_alt: Color32::from_rgb(0xF3, 0xF4, 0xFA),
            editor_bg: Color32::from_rgb(0xFA, 0xFA, 0xFD),
            border: Color32::from_rgb(0xD6, 0xDA, 0xE6),
            hover: Color32::from_rgb(0xE6, 0xE9, 0xF4),
            text: Color32::from_rgb(0x2A, 0x2E, 0x3B),
            dim: Color32::from_rgb(0x6B, 0x72, 0x80),
            faint: Color32::from_rgb(0x9C, 0xA3, 0xB3),
            accent: Color32::from_rgb(0x6C, 0x5C, 0xE7),
            accent_soft: Color32::from_rgb(0xE4, 0xE0, 0xFC),
            success: Color32::from_rgb(0x2E, 0x9E, 0x5B),
            warning: Color32::from_rgb(0xB8, 0x86, 0x0B),
            error: Color32::from_rgb(0xD6, 0x3C, 0x3C),
            error_bg: Color32::from_rgb(0xFC, 0xE8, 0xE8),
            success_bg: Color32::from_rgb(0xE4, 0xF5, 0xEA),
            syn_comment: Color32::from_rgb(0x98, 0xA2, 0xB3),
            syn_string: Color32::from_rgb(0x2E, 0x7D, 0x32),
            syn_number: Color32::from_rgb(0xC0, 0x56, 0x21),
            syn_keyword: Color32::from_rgb(0x6A, 0x3F, 0xCF),
            syn_tag: Color32::from_rgb(0x1D, 0x63, 0xC4),
            syn_filter: Color32::from_rgb(0x0E, 0x74, 0x90),
            syn_property: Color32::from_rgb(0x2A, 0x2E, 0x3B),
            syn_operator: Color32::from_rgb(0x82, 0x50, 0xDF),
            syn_punct: Color32::from_rgb(0x8A, 0x90, 0xA0),
            syn_delim: Color32::from_rgb(0xA0, 0xA6, 0xB6),
            syn_html_tag: Color32::from_rgb(0xC0, 0x26, 0x4B),
            syn_html_attr: Color32::from_rgb(0xB4, 0x53, 0x09),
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

/// The visual scheme applied to the egui context.
pub fn visuals(pal: &Palette, dark: bool) -> Visuals {
    let mut v = if dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = pal.panel;
    v.window_fill = pal.panel;
    v.extreme_bg_color = pal.editor_bg;
    v.faint_bg_color = pal.panel_alt;
    v.override_text_color = Some(pal.text);
    v.hyperlink_color = pal.accent;

    v.selection.bg_fill = pal.accent_soft;
    v.selection.stroke = Stroke::new(1.0, pal.accent);

    v.widgets.noninteractive.bg_fill = pal.panel;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, pal.dim);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, pal.border);

    v.widgets.inactive.bg_fill = pal.panel_alt;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.dim);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, pal.border);

    v.widgets.hovered.bg_fill = pal.hover;
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, pal.text);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, pal.accent);

    v.widgets.active.bg_fill = pal.accent_soft;
    v.widgets.active.fg_stroke = Stroke::new(1.0, pal.text);
    v.widgets.active.bg_stroke = Stroke::new(1.0, pal.accent);

    v
}

/// Text style sizes for a given zoom factor.
pub fn apply_fonts(ctx: &Context, scale: f32) {
    ctx.all_styles_mut(|style: &mut Style| {
        style.text_styles = [
            (TextStyle::Heading, FontId::new(21.0 * scale, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(15.0 * scale, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(14.5 * scale, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(11.5 * scale, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(14.0 * scale, FontFamily::Monospace)),
        ]
        .into();
    });
}

/// Font used by the three code editors.
pub fn editor_font(scale: f32) -> FontId {
    FontId::new(14.0 * scale, FontFamily::Monospace)
}
