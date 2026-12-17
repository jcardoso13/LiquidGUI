//! NTT DATA-inspired design tokens, GPUI Component theme synchronization,
//! and syntax highlight palettes for dark and light modes.

use std::sync::Arc;

use gpui::{App, Hsla, SharedString, px, rgb, rgba};
use gpui_component::highlighter::{FontStyle, FontWeightContent, HighlightTheme, ThemeStyle};
use gpui_component::{Theme, ThemeMode};

/// Construct an opaque `Hsla` from a 24-bit `0xRRGGBB` hex literal.
#[inline]
pub fn hex(v: u32) -> Hsla {
    rgb(v).into()
}

/// Construct a translucent `Hsla` from a 32-bit `0xRRGGBBAA` hex literal.
#[inline]
pub fn hexa(v: u32) -> Hsla {
    rgba(v).into()
}

/// NTT DATA-inspired surface, brand, semantic, and syntax color palette.
#[derive(Clone, Copy, Debug)]
pub struct NttPalette {
    pub dark: bool,

    // Brand signature colors
    pub brand_navy: Hsla,
    pub brand_blue: Hsla,
    pub brand_blue_hover: Hsla,
    pub brand_blue_active: Hsla,
    pub brand_sky: Hsla,
    pub brand_amber: Hsla,
    pub brand_amber_soft: Hsla,
    pub brand_amber_ink: Hsla,

    // Architectural surfaces
    pub canvas: Hsla,
    pub chrome: Hsla,
    pub surface: Hsla,
    pub surface_elevated: Hsla,
    pub surface_hover: Hsla,
    pub editor_bg: Hsla,
    pub editor_gutter: Hsla,
    pub editor_active_line: Hsla,
    pub border: Hsla,
    pub border_strong: Hsla,

    // Content / ink hierarchy
    pub text: Hsla,
    pub text_secondary: Hsla,
    pub text_muted: Hsla,
    pub on_primary: Hsla,
    pub accent_soft: Hsla,
    pub on_accent_soft: Hsla,

    // Semantic feedback
    pub success: Hsla,
    pub success_bg: Hsla,
    pub warning: Hsla,
    pub warning_bg: Hsla,
    pub error: Hsla,
    pub error_bg: Hsla,
    pub error_border: Hsla,
    pub on_error: Hsla,
    pub info: Hsla,
    pub info_bg: Hsla,

    // Syntax colors
    pub syn_comment: Hsla,
    pub syn_string: Hsla,
    pub syn_number: Hsla,
    pub syn_keyword: Hsla,
    pub syn_tag: Hsla,
    pub syn_filter: Hsla,
    pub syn_property: Hsla,
    pub syn_operator: Hsla,
    pub syn_punct: Hsla,
    pub syn_delim: Hsla,
    pub syn_html_tag: Hsla,
    pub syn_html_attr: Hsla,
}

impl NttPalette {
    /// "Deep Future" dark palette anchored on NTT DATA Black Pearl (`#070F26`),
    /// NTT Future Blue (`#0574BF`), Sky Cyan (`#38BDF8`), and NTT Amber (`#FFC400`).
    pub fn dark() -> Self {
        Self {
            dark: true,

            brand_navy: hex(0x070F26),
            brand_blue: hex(0x0574BF),
            brand_blue_hover: hex(0x1489D6),
            brand_blue_active: hex(0x035D9B),
            brand_sky: hex(0x38BDF8),
            brand_amber: hex(0xFFC400),
            brand_amber_soft: hexa(0xFFC40024),
            brand_amber_ink: hex(0xFFD54F),

            canvas: hex(0x070F26),
            chrome: hex(0x0B1533),
            surface: hex(0x101C3F),
            surface_elevated: hex(0x162552),
            surface_hover: hex(0x1C2F66),
            editor_bg: hex(0x09122B),
            editor_gutter: hex(0x0B1533),
            editor_active_line: hexa(0x1D357055),
            border: hex(0x1D2F5E),
            border_strong: hex(0x2B4485),

            text: hex(0xF1F5FC),
            text_secondary: hex(0xA6B8DC),
            text_muted: hex(0x667CA8),
            on_primary: hex(0xFFFFFF),
            accent_soft: hexa(0x0574BF38),
            on_accent_soft: hex(0xA8DCFF),

            success: hex(0x2DD4A0),
            success_bg: hexa(0x10B98124),
            warning: hex(0xFFC400),
            warning_bg: hexa(0xFFC40022),
            error: hex(0xF87171),
            error_bg: hex(0x2E1424),
            error_border: hex(0x991B3A),
            on_error: hex(0xFEE2E2),
            info: hex(0x38BDF8),
            info_bg: hexa(0x0574BF26),

            syn_comment: hex(0x6077A6),
            syn_string: hex(0x6EE7B7),
            syn_number: hex(0xFFC400),
            syn_keyword: hex(0x7FB3FF),
            syn_tag: hex(0x38BDF8),
            syn_filter: hex(0x67E8F9),
            syn_property: hex(0xE8EEF9),
            syn_operator: hex(0x93C5FD),
            syn_punct: hex(0x8CA3CE),
            syn_delim: hex(0xE8B93A),
            syn_html_tag: hex(0xF48FB1),
            syn_html_attr: hex(0xFBBF24),
        }
    }

    /// "Crisp Architecture" light palette anchored on NTT DATA Ice White (`#F4F7FC`),
    /// Pure White cards (`#FFFFFF`), Black Pearl ink (`#070F26`), Future Blue (`#0574BF`),
    /// and NTT Amber (`#FFC400`).
    pub fn light() -> Self {
        Self {
            dark: false,

            brand_navy: hex(0x070F26),
            brand_blue: hex(0x0574BF),
            brand_blue_hover: hex(0x0460A0),
            brand_blue_active: hex(0x034D82),
            brand_sky: hex(0x0284C7),
            brand_amber: hex(0xFFC400),
            brand_amber_soft: hexa(0xFFC4002E),
            brand_amber_ink: hex(0x9A6B00),

            canvas: hex(0xF3F6FB),
            chrome: hex(0xFFFFFF),
            surface: hex(0xFFFFFF),
            surface_elevated: hex(0xEAF0F9),
            surface_hover: hex(0xDDE7F5),
            editor_bg: hex(0xFFFFFF),
            editor_gutter: hex(0xF8FAFD),
            editor_active_line: hexa(0x0574BF12),
            border: hex(0xD2DDF0),
            border_strong: hex(0xB3C6E6),

            text: hex(0x070F26),
            text_secondary: hex(0x3B4E73),
            text_muted: hex(0x6E81A5),
            on_primary: hex(0xFFFFFF),
            accent_soft: hexa(0x0574BF1C),
            on_accent_soft: hex(0x045691),

            success: hex(0x0E8A5F),
            success_bg: hex(0xE6F7F0),
            warning: hex(0x9A6B00),
            warning_bg: hex(0xFFF7DB),
            error: hex(0xC82333),
            error_bg: hex(0xFDECEC),
            error_border: hex(0xF5B5BC),
            on_error: hex(0x7F1D1D),
            info: hex(0x0574BF),
            info_bg: hex(0xE8F3FC),

            syn_comment: hex(0x7486A8),
            syn_string: hex(0x0E7C55),
            syn_number: hex(0xB45309),
            syn_keyword: hex(0x0574BF),
            syn_tag: hex(0x00529B),
            syn_filter: hex(0x0277BD),
            syn_property: hex(0x070F26),
            syn_operator: hex(0x1D4ED8),
            syn_punct: hex(0x4C5F84),
            syn_delim: hex(0xB07A00),
            syn_html_tag: hex(0xB91C5C),
            syn_html_attr: hex(0x9A6400),
        }
    }

    pub fn for_mode(dark: bool) -> Self {
        if dark {
            Self::dark()
        } else {
            Self::light()
        }
    }
}

fn theme_style(
    color: Hsla,
    font_style: Option<FontStyle>,
    font_weight: Option<FontWeightContent>,
) -> ThemeStyle {
    let mut style: ThemeStyle =
        serde_json::from_str("{}").expect("empty ThemeStyle deserializes");
    style.color = Some(color);
    style.font_style = font_style;
    style.font_weight = font_weight;
    style
}

fn build_highlight_theme(pal: &NttPalette) -> Arc<HighlightTheme> {
    let mut ht = if pal.dark {
        (*HighlightTheme::default_dark()).clone()
    } else {
        (*HighlightTheme::default_light()).clone()
    };
    ht.name = if pal.dark {
        "NTT DATA Deep Future".to_string()
    } else {
        "NTT DATA Crisp Architecture".to_string()
    };
    ht.appearance = if pal.dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };

    ht.style.editor_background = Some(pal.editor_bg);
    ht.style.editor_foreground = Some(pal.text);
    ht.style.editor_active_line = Some(pal.editor_active_line);
    ht.style.editor_line_number = Some(pal.text_muted);
    ht.style.editor_active_line_number = Some(pal.brand_amber_ink);
    ht.style.editor_gutter_background = Some(pal.editor_gutter);
    ht.style.editor_invisible = Some(pal.border);

    let s = &mut ht.style.syntax;
    s.comment = Some(theme_style(pal.syn_comment, Some(FontStyle::Italic), None));
    s.comment_doc = Some(theme_style(pal.syn_comment, Some(FontStyle::Italic), None));
    s.string = Some(theme_style(pal.syn_string, None, None));
    s.number = Some(theme_style(pal.syn_number, None, None));
    s.boolean = Some(theme_style(
        pal.syn_keyword,
        None,
        Some(FontWeightContent::Semibold),
    ));
    s.keyword = Some(theme_style(
        pal.syn_keyword,
        None,
        Some(FontWeightContent::Semibold),
    ));
    s.tag = Some(theme_style(
        pal.syn_tag,
        None,
        Some(FontWeightContent::Semibold),
    ));
    s.function = Some(theme_style(pal.syn_filter, None, None));
    s.property = Some(theme_style(pal.syn_property, None, None));
    s.variable = Some(theme_style(pal.syn_property, None, None));
    s.operator = Some(theme_style(pal.syn_operator, None, None));
    s.punctuation = Some(theme_style(pal.syn_punct, None, None));
    s.punctuation_bracket = Some(theme_style(pal.syn_punct, None, None));
    s.punctuation_delimiter = Some(theme_style(
        pal.syn_delim,
        None,
        Some(FontWeightContent::Medium),
    ));
    s.type_ = Some(theme_style(pal.syn_html_tag, None, None));
    s.attribute = Some(theme_style(pal.syn_html_attr, None, None));

    Arc::new(ht)
}

/// Apply the NTT DATA theme and font zoom scale to GPUI Component's global `Theme`.
pub fn apply_theme(dark: bool, font_scale: f32, cx: &mut App) {
    let pal = NttPalette::for_mode(dark);
    let mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };

    // Start from the matching base mode so any unset secondary tokens stay coherent.
    Theme::change(mode, None, cx);

    let scale = font_scale.clamp(0.6, 2.5);
    let highlight_theme = build_highlight_theme(&pal);

    Theme::update(cx, |theme| {
        theme.mode = mode;
        theme.font_size = px(14.0 * scale);
        theme.mono_font_size = px(13.5 * scale);
        theme.radius = px(8.0);
        theme.radius_lg = px(12.0);
        theme.shadow = true;
        theme.highlight_theme = highlight_theme;

        let c = &mut theme.colors;
        c.background = pal.canvas;
        c.foreground = pal.text;
        c.muted = pal.surface_elevated;
        c.muted_foreground = pal.text_secondary;
        c.border = pal.border;
        c.input = pal.border_strong;
        c.ring = pal.brand_blue;

        c.primary = pal.brand_blue;
        c.primary_hover = pal.brand_blue_hover;
        c.primary_active = pal.brand_blue_active;
        c.primary_foreground = pal.on_primary;

        c.button_primary = pal.brand_blue;
        c.button_primary_hover = pal.brand_blue_hover;
        c.button_primary_active = pal.brand_blue_active;
        c.button_primary_foreground = pal.on_primary;

        c.secondary = pal.surface_elevated;
        c.secondary_hover = pal.surface_hover;
        c.secondary_active = pal.border_strong;
        c.secondary_foreground = pal.text;

        c.button_secondary = pal.surface_elevated;
        c.button_secondary_hover = pal.surface_hover;
        c.button_secondary_active = pal.border_strong;
        c.button_secondary_foreground = pal.text;

        c.button = pal.surface;
        c.button_hover = pal.surface_hover;
        c.button_active = pal.accent_soft;
        c.button_foreground = pal.text;

        c.accent = pal.surface_hover;
        c.accent_foreground = pal.text;

        c.popover = pal.surface;
        c.popover_foreground = pal.text;

        c.selection = if dark {
            hexa(0x0574BF66)
        } else {
            hexa(0x0574BF38)
        };
        c.caret = pal.brand_amber;

        c.title_bar = pal.chrome;
        c.title_bar_border = pal.border;
        c.status_bar = pal.chrome;
        c.status_bar_border = pal.border;
        c.window_border = pal.border_strong;
        c.overlay = if dark {
            hexa(0x030714B8)
        } else {
            hexa(0x070F2666)
        };

        c.group_box = pal.surface;
        c.group_box_foreground = pal.text;

        c.sidebar = pal.chrome;
        c.sidebar_foreground = pal.text;
        c.sidebar_border = pal.border;
        c.sidebar_accent = pal.surface_hover;
        c.sidebar_accent_foreground = pal.text;
        c.sidebar_primary = pal.brand_blue;
        c.sidebar_primary_foreground = pal.on_primary;

        c.tab_bar = pal.chrome;
        c.tab_bar_segmented = pal.surface_elevated;
        c.tab = pal.chrome;
        c.tab_foreground = pal.text_secondary;
        c.tab_active = pal.surface;
        c.tab_active_foreground = pal.text;

        c.list = pal.editor_bg;
        c.list_even = pal.surface;
        c.list_head = pal.chrome;
        c.list_hover = pal.surface_hover;
        c.list_active = pal.accent_soft;
        c.list_active_border = pal.brand_blue;
        c.list_highlight_foreground = pal.brand_sky;

        c.switch = pal.border_strong;
        c.switch_thumb = hex(0xFFFFFF);

        c.scrollbar = pal.editor_bg;
        c.scrollbar_thumb = if dark {
            hexa(0x667CA866)
        } else {
            hexa(0x6E81A555)
        };
        c.scrollbar_thumb_hover = if dark {
            hexa(0x38BDF899)
        } else {
            hexa(0x0574BF88)
        };

        c.link = pal.brand_sky;
        c.link_hover = pal.brand_blue_hover;
        c.link_active = pal.brand_blue_active;

        c.success = pal.success;
        c.success_foreground = hex(0xFFFFFF);
        c.warning = pal.warning;
        c.warning_foreground = pal.brand_navy;
        c.danger = pal.error;
        c.danger_foreground = hex(0xFFFFFF);
        c.info = pal.info;
        c.info_foreground = hex(0xFFFFFF);

        c.blue = pal.brand_blue;
        c.cyan = pal.brand_sky;
        c.yellow = pal.brand_amber;
        c.green = pal.success;
        c.red = pal.error;
    });
}

/// Label for the current theme mode shown in menus/tooltips.
pub fn theme_name(dark: bool) -> SharedString {
    if dark {
        "NTT DATA Deep Future (Dark)".into()
    } else {
        "NTT DATA Crisp Architecture (Light)".into()
    }
}

