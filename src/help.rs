//! Help dialogs: interactive Liquid reference (including CloudLiquid extra filters),
//! keyboard shortcuts, and NTT DATA-branded About card.

use gpui::{
    AnyElement, AppContext as _, Context, Entity, EventEmitter, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, SharedString, StatefulInteractiveElement as _,
    Styled as _, Subscription, Window, div, px, rgb,
};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::kbd::Kbd;
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::{Icon, IconName, Sizable as _};

use crate::assets::brand_emblem;
use crate::theme::NttPalette;

/// Emitted when the user clicks a tag or filter chip in the Liquid Reference dialog.
#[derive(Clone, Debug)]
pub struct InsertSnippetEvent {
    pub snippet: String,
    pub caret_offset: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RefCategory {
    All,
    Tags,
    Syntax,
    Filters,
    ExtraFilters,
}

impl RefCategory {
    const ALL: [Self; 5] = [
        Self::All,
        Self::Tags,
        Self::Syntax,
        Self::Filters,
        Self::ExtraFilters,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Tags => "Output & Tags",
            Self::Syntax => "Semantics",
            Self::Filters => "Built-in Filters",
            Self::ExtraFilters => "Extra DataFilters",
        }
    }
}

struct TagRow {
    code: &'static str,
    snippet: &'static str,
    caret: usize,
    desc: &'static str,
}

const TAGS: &[TagRow] = &[
    TagRow {
        code: "{{ expression }}",
        snippet: "{{  }}",
        caret: 3,
        desc: "Output a value; expressions support filters, math and comparisons.",
    },
    TagRow {
        code: "{% assign x = y %}",
        snippet: "{% assign  =  %}",
        caret: 10,
        desc: "Bind an expression to a variable.",
    },
    TagRow {
        code: "{% capture x %}…{% endcapture %}",
        snippet: "{% capture buf %}\n\n{% endcapture %}",
        caret: 18,
        desc: "Capture a block of rendered output into a variable.",
    },
    TagRow {
        code: "{% if %} / {% unless %}",
        snippet: "{% if  %}\n\n{% endif %}",
        caret: 6,
        desc: "Conditional blocks (also: elsif / else / endunless).",
    },
    TagRow {
        code: "{% for x in xs %}…{% endfor %}",
        snippet: "{% for item in  %}\n  {{ item }}\n{% endfor %}",
        caret: 15,
        desc: "Loop over arrays, strings and hashes; exposes forloop / parentloop.",
    },
    TagRow {
        code: "{% for … limit: n offset: n reversed %}",
        snippet: "{% for item in  limit: 5 reversed %}\n  {{ item }}\n{% endfor %}",
        caret: 15,
        desc: "Loop modifiers (offset: continue resumes a previous loop).",
    },
    TagRow {
        code: "{% break %} / {% continue %}",
        snippet: "{% break %}",
        caret: 11,
        desc: "Leave a loop early or skip to the next iteration.",
    },
    TagRow {
        code: "{% case x %}{% when y %}…{% endcase %}",
        snippet: "{% case  %}\n  {% when '' %}\n  {% else %}\n{% endcase %}",
        caret: 8,
        desc: "Multi-way branch with optional {% else %}.",
    },
    TagRow {
        code: "{% cycle 'a', 'b' %}",
        snippet: "{% cycle 'odd', 'even' %}",
        caret: 10,
        desc: "Rotate through a list of values on each loop iteration.",
    },
    TagRow {
        code: "{% tablerow x in xs cols: n %}",
        snippet: "{% tablerow item in  cols: 3 %}\n  {{ item }}\n{% endtablerow %}",
        caret: 20,
        desc: "Render items as table cells; exposes tablerowloop.",
    },
    TagRow {
        code: "{% ifchanged %}…{% endifchanged %}",
        snippet: "{% ifchanged %}\n  \n{% endifchanged %}",
        caret: 18,
        desc: "Render the block only when its content changed since last iteration.",
    },
    TagRow {
        code: "{% increment c %} / {% decrement c %}",
        snippet: "{% increment counter %}",
        caret: 13,
        desc: "Maintain a counter in a separate namespace from assign.",
    },
    TagRow {
        code: "{% include 'partial' %}",
        snippet: "{% include '' %}",
        caret: 12,
        desc: "Inline a template relative to the include root (shares current scope).",
    },
    TagRow {
        code: "{% render 'partial' with x as y %}",
        snippet: "{% render '' %}",
        caret: 11,
        desc: "Inline a template in an isolated scope.",
    },
    TagRow {
        code: "{% raw %}…{% endraw %}",
        snippet: "{% raw %}{% endraw %}",
        caret: 9,
        desc: "Output Liquid markup literally without evaluating it.",
    },
    TagRow {
        code: "{% comment %}…{% endcomment %}",
        snippet: "{% comment %}\n\n{% endcomment %}",
        caret: 14,
        desc: "Discard a block of text completely from rendered output.",
    },
    TagRow {
        code: "{%- … -%} / {{- … -}}",
        snippet: "{{-  -}}",
        caret: 4,
        desc: "Trim surrounding whitespace around a tag or output.",
    },
];

const SYNTAX: &[(&str, &str)] = &[
    (
        "Root Data Model",
        "Every top-level JSON key is a root variable, and the whole document is also available as `data`.",
    ),
    (
        "Dot & Index Access",
        "user.name, product.title — also array[i] and hash['key'].",
    ),
    (
        "Truthiness",
        "Only nil, undefined, and false are falsy (0, \"\", blank, and empty are truthy).",
    ),
    (
        "Comparisons",
        "== != < <= > >= contains — 1 == \"1\" is false; 1.0 == 1 is true.",
    ),
    (
        "Logic & Ranges",
        "and / or (never short-circuit), not; (1..5) builds an inclusive range.",
    ),
    (
        "HTML Escaping",
        "Output is HTML-encoded by default in Fluid/Fluid-rs; pipe through | raw to opt out.",
    ),
];

const FILTER_GROUPS: &[(&str, &[&str])] = &[
    (
        "String",
        &[
            "append",
            "capitalize",
            "downcase",
            "upcase",
            "escape",
            "escape_once",
            "handle",
            "handleize",
            "lstrip",
            "rstrip",
            "strip",
            "strip_html",
            "strip_newlines",
            "newline_to_br",
            "prepend",
            "remove",
            "remove_first",
            "remove_last",
            "replace",
            "replace_first",
            "replace_last",
            "slice",
            "split",
            "truncate",
            "truncatewords",
            "url_decode",
            "url_encode",
            "base64_encode",
            "base64_decode",
            "base64_url_safe_encode",
            "base64_url_safe_decode",
        ],
    ),
    (
        "Array",
        &[
            "compact",
            "concat",
            "find",
            "find_index",
            "first",
            "has",
            "join",
            "last",
            "map",
            "reject",
            "reverse",
            "size",
            "sort",
            "sort_natural",
            "sum",
            "uniq",
            "where",
        ],
    ),
    (
        "Number",
        &[
            "abs",
            "at_least",
            "at_most",
            "ceil",
            "divided_by",
            "floor",
            "minus",
            "modulo",
            "plus",
            "round",
            "times",
            "format_number",
        ],
    ),
    ("Date & Time", &["date", "format_date", "time_zone"]),
    (
        "Object & Crypto",
        &[
            "default",
            "json",
            "raw",
            "format_string",
            "md5",
            "sha1",
            "sha256",
            "hmac_sha1",
            "hmac_sha256",
        ],
    ),
];

/// Optional CloudLiquid DataFilters set toggled in Settings.
const EXTRA_FILTERS: &[&str] = &[
    "padleft",
    "padright",
    "secret",
    "json_no_brackets",
    "xml",
    "is_null_or_empty",
    "liquidcontains",
    "datatype",
    "convert_to_number",
    "string",
    "is_loop",
    "clear_nulls",
    "create_object",
    "create_list",
    "add_to_list",
    "remove_from_list",
    "remove_property",
    "add_property",
    "set_property",
    "coalesce",
    "format_date_time",
    "log",
];

pub struct HelpReferenceView {
    search_input: Entity<InputState>,
    category: RefCategory,
    dark: bool,
    _sub: Subscription,
}

impl EventEmitter<InsertSnippetEvent> for HelpReferenceView {}

impl HelpReferenceView {
    pub fn new(dark: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Search tags, filters, CloudLiquid helpers, or syntax...")
        });
        let _sub = cx.subscribe(&search_input, |_this, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        });
        Self {
            search_input,
            category: RefCategory::All,
            dark,
            _sub,
        }
    }

    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        self.dark = dark;
        cx.notify();
    }
}

impl Render for HelpReferenceView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = NttPalette::for_mode(self.dark);
        let query = self
            .search_input
            .read(cx)
            .value()
            .to_string()
            .to_ascii_lowercase();

        let pills = div().flex().items_center().gap(px(6.0)).flex_wrap().children(
            RefCategory::ALL.into_iter().map(|cat| {
                let active = self.category == cat;
                div()
                    .id(SharedString::from(format!("ref-cat-{}", cat.label())))
                    .px(px(10.0))
                    .py(px(4.0))
                    .rounded(px(999.0))
                    .text_xs()
                    .font_weight(if active {
                        gpui::FontWeight::SEMIBOLD
                    } else {
                        gpui::FontWeight::MEDIUM
                    })
                    .bg(if active {
                        pal.brand_blue
                    } else {
                        pal.surface_elevated
                    })
                    .text_color(if active {
                        pal.on_primary
                    } else {
                        pal.text_secondary
                    })
                    .border_1()
                    .border_color(if active { pal.brand_blue } else { pal.border })
                    .cursor_pointer()
                    .hover(|s| {
                        s.bg(if active {
                            pal.brand_blue_hover
                        } else {
                            pal.surface_hover
                        })
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.category = cat;
                        cx.notify();
                    }))
                    .child(cat.label())
            }),
        );

        let mut sections: Vec<AnyElement> = Vec::new();
        let show_cat = |cat: RefCategory| self.category == RefCategory::All || self.category == cat;
        let matches_q = |s: &str| query.is_empty() || s.to_ascii_lowercase().contains(&query);

        // 1. Output & Tags
        if show_cat(RefCategory::Tags) {
            let matching_tags: Vec<(usize, &TagRow)> = TAGS
                .iter()
                .enumerate()
                .filter(|(_, t)| matches_q(t.code) || matches_q(t.desc))
                .collect();
            if !matching_tags.is_empty() {
                sections.push(section_heading(&pal, "Output & Tags", false));
                for (i, row) in matching_tags {
                    let snip = row.snippet.to_string();
                    let caret = row.caret;
                    sections.push(
                        div()
                            .id(SharedString::from(format!("ref-tag-{i}")))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(12.0))
                            .px(px(10.0))
                            .py(px(7.0))
                            .rounded(px(8.0))
                            .bg(pal.surface_elevated)
                            .border_1()
                            .border_color(pal.border)
                            .cursor_pointer()
                            .hover(|s| s.bg(pal.surface_hover).border_color(pal.brand_blue))
                            .on_click(cx.listener(move |_, _, _, cx| {
                                cx.emit(InsertSnippetEvent {
                                    snippet: snip.clone(),
                                    caret_offset: caret,
                                });
                            }))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .font_family("monospace")
                                            .text_xs()
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(pal.syn_tag)
                                            .child(row.code),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(pal.text_secondary)
                                            .child(row.desc),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .text_xs()
                                    .text_color(pal.brand_sky)
                                    .flex_shrink_0()
                                    .child(Icon::new(IconName::Plus).xsmall())
                                    .child("Insert"),
                            )
                            .into_any_element(),
                    );
                }
            }
        }

        // 2. Expressions & Semantics
        if show_cat(RefCategory::Syntax) {
            let matching: Vec<&(&str, &str)> = SYNTAX
                .iter()
                .filter(|(k, v)| matches_q(k) || matches_q(v))
                .collect();
            if !matching.is_empty() {
                sections.push(section_heading(
                    &pal,
                    "Expressions & Fluid Semantics",
                    !sections.is_empty(),
                ));
                for (title, desc) in matching {
                    sections.push(
                        div()
                            .px(px(10.0))
                            .py(px(7.0))
                            .rounded(px(8.0))
                            .bg(pal.surface_elevated)
                            .border_1()
                            .border_color(pal.border)
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.text)
                                    .child(*title),
                            )
                            .child(div().text_xs().text_color(pal.text_secondary).child(*desc))
                            .into_any_element(),
                    );
                }
            }
        }

        // 3. Built-in Filter Groups
        if show_cat(RefCategory::Filters) {
            let mut group_els: Vec<AnyElement> = Vec::new();
            for (g_idx, (group, filters)) in FILTER_GROUPS.iter().enumerate() {
                let matching: Vec<&&str> = filters
                    .iter()
                    .filter(|f| matches_q(f) || matches_q(group))
                    .collect();
                if matching.is_empty() {
                    continue;
                }
                group_els.push(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .pt(px(4.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(pal.text)
                                .child(*group),
                        )
                        .child(div().flex().items_center().flex_wrap().gap(px(6.0)).children(
                            matching.into_iter().enumerate().map(|(f_idx, &fname)| {
                                let snip = format!(" | {fname}");
                                let caret = snip.len();
                                div()
                                    .id(SharedString::from(format!("ref-flt-{g_idx}-{f_idx}")))
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(px(6.0))
                                    .bg(pal.accent_soft)
                                    .border_1()
                                    .border_color(pal.border)
                                    .font_family("monospace")
                                    .text_xs()
                                    .text_color(pal.syn_filter)
                                    .cursor_pointer()
                                    .hover(|s| s.border_color(pal.brand_blue).bg(pal.surface_hover))
                                    .on_click(cx.listener(move |_, _, _, cx| {
                                        cx.emit(InsertSnippetEvent {
                                            snippet: snip.clone(),
                                            caret_offset: caret,
                                        });
                                    }))
                                    .child(fname)
                            }),
                        ))
                        .into_any_element(),
                );
            }
            if !group_els.is_empty() {
                sections.push(section_heading(
                    &pal,
                    "Built-in Filters  (click any chip to insert)",
                    !sections.is_empty(),
                ));
                sections.push(
                    div()
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .bg(pal.editor_bg)
                        .border_1()
                        .border_color(pal.border)
                        .font_family("monospace")
                        .text_xs()
                        .text_color(pal.syn_filter)
                        .child("{{ price | divided_by: 100.0 | round: 2 }}")
                        .into_any_element(),
                );
                sections.extend(group_els);
            }
        }

        // 4. Extra CloudLiquid DataFilters
        if show_cat(RefCategory::ExtraFilters) {
            let matching: Vec<&&str> = EXTRA_FILTERS
                .iter()
                .filter(|f| matches_q(f) || matches_q("cloudliquid datafilters extra"))
                .collect();
            if !matching.is_empty() {
                sections.push(section_heading(
                    &pal,
                    "Extra DataFilters (CloudLiquid — toggled in Settings)",
                    !sections.is_empty(),
                ));
                sections.push(
                    div()
                        .text_xs()
                        .text_color(pal.text_secondary)
                        .child("Padding, environment secrets, JSON/XML conversion, type checks, list & object builders, coalesce, and culture-aware date formatting.")
                        .into_any_element(),
                );
                sections.push(
                    div()
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .bg(pal.editor_bg)
                        .border_1()
                        .border_color(pal.border)
                        .font_family("monospace")
                        .text_xs()
                        .text_color(pal.brand_amber_ink)
                        .child("{{ value | format_date_time: \"D\", \"pt-PT\" }}")
                        .into_any_element(),
                );
                sections.push(
                    div()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .gap(px(6.0))
                        .children(matching.into_iter().enumerate().map(|(i, &fname)| {
                            let snip = format!(" | {fname}");
                            let caret = snip.len();
                            div()
                                .id(SharedString::from(format!("ref-extra-{i}")))
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(6.0))
                                .bg(pal.brand_amber_soft)
                                .border_1()
                                .border_color(pal.border)
                                .font_family("monospace")
                                .text_xs()
                                .text_color(pal.brand_amber_ink)
                                .cursor_pointer()
                                .hover(|s| s.border_color(pal.brand_amber))
                                .on_click(cx.listener(move |_, _, _, cx| {
                                    cx.emit(InsertSnippetEvent {
                                        snippet: snip.clone(),
                                        caret_offset: caret,
                                    });
                                }))
                                .child(fname)
                        }))
                        .into_any_element(),
                );
            }
        }

        if sections.is_empty() {
            sections.push(
                div()
                    .py(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .text_color(pal.text_muted)
                    .child("No Liquid tags or filters match your search.")
                    .into_any_element(),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .text_xs()
                    .text_color(pal.text_secondary)
                    .child("Powered by Fluid-rs (Rust port of Fluid). Click any tag row or filter chip to insert it at your cursor in the Template editor."),
            )
            .child(
                Input::new(&self.search_input)
                    .prefix(Icon::new(IconName::Search).small())
                    .cleanable(true),
            )
            .child(pills)
            .child(
                div()
                    .id("help-ref-scroll")
                    .h(px(400.0))
                    .overflow_y_scrollbar()
                    .pr(px(6.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .children(sections),
            )
    }
}

fn section_heading(pal: &NttPalette, title: &str, top_pad: bool) -> AnyElement {
    div()
        .pt(if top_pad { px(12.0) } else { px(2.0) })
        .pb(px(2.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .w(px(3.0))
                .h(px(12.0))
                .rounded(px(2.0))
                .bg(pal.brand_amber),
        )
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(pal.brand_sky)
                .child(title.to_ascii_uppercase()),
        )
        .into_any_element()
}

/// Keyboard shortcuts reference content for the Shortcuts modal dialog.
pub fn render_shortcuts_content(pal: &NttPalette) -> AnyElement {
    let groups: &[(&str, &[(&str, &str)])] = &[
        (
            "Rendering & Workspace",
            &[
                ("Ctrl+Enter", "Render template now"),
                ("Ctrl+1 / 2 / 3", "Focus Input JSON / Template / Output"),
                ("Ctrl+Tab", "Cycle active tab or pane"),
                ("Ctrl+Shift+L", "Cycle layout (Pipeline / Dual / Tabs)"),
                ("Ctrl+Shift+T", "Toggle Dark / Light NTT DATA theme"),
                ("Ctrl+Shift+C", "Copy rendered output to clipboard"),
            ],
        ),
        (
            "Files & Formatting",
            &[
                ("Ctrl+N", "New blank template"),
                ("Ctrl+O / Ctrl+Shift+O", "Open template / Open JSON input"),
                ("Ctrl+S / Ctrl+Shift+S", "Save template / Save template as…"),
                ("Ctrl+Space", "Pretty-print JSON input"),
                ("Ctrl+Shift+P", "Toggle output pretty-printing"),
            ],
        ),
        (
            "Editor & View",
            &[
                ("Ctrl+F", "Find & replace inside focused editor"),
                ("Ctrl+Z / Ctrl+Shift+Z", "Undo / Redo"),
                ("Ctrl+= / Ctrl+- / Ctrl+0", "Zoom in / out / reset font size"),
                ("Ctrl+,", "Open Settings"),
                ("F1", "Open Liquid Reference"),
            ],
        ),
    ];

    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .children(groups.iter().map(|(heading, rows)| {
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(section_heading(pal, heading, false))
                .child(
                    div()
                        .rounded(px(8.0))
                        .bg(pal.surface_elevated)
                        .border_1()
                        .border_color(pal.border)
                        .flex()
                        .flex_col()
                        .children(rows.iter().enumerate().map(|(i, (key, desc))| {
                            let row = div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .px(px(12.0))
                                .py(px(6.0))
                                .child(div().text_xs().text_color(pal.text).child(*desc))
                                .child(Kbd::label(*key));
                            if i > 0 {
                                row.border_t_1().border_color(pal.border)
                            } else {
                                row
                            }
                        })),
                )
        }))
        .into_any_element()
}

/// NTT DATA-inspired About dialog content.
pub fn render_about_content(pal: &NttPalette) -> AnyElement {
    let spec_row = |label: &'static str, value: &'static str| {
        div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(12.0))
            .py(px(7.0))
            .child(div().text_xs().text_color(pal.text_muted).child(label))
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(pal.text)
                    .child(value),
            )
    };

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .rounded(px(12.0))
                .bg(pal.brand_navy)
                .border_1()
                .border_color(pal.border_strong)
                .p(px(18.0))
                .flex()
                .items_center()
                .gap(px(16.0))
                .child(brand_emblem(48.0, pal.brand_blue, pal.brand_amber))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .text_lg()
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(rgb(0xFFFFFF))
                                        .child("LiquidGUI"),
                                )
                                .child(
                                    div()
                                        .px(px(7.0))
                                        .py(px(2.0))
                                        .rounded(px(999.0))
                                        .bg(pal.brand_amber)
                                        .text_color(pal.brand_navy)
                                        .text_xs()
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .child(format!("v{}", env!("CARGO_PKG_VERSION"))),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(0xA6B8DC))
                                .child("JSON input · Liquid template · live rendered output"),
                        ),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(pal.text_secondary)
                .child("A GPU-accelerated desktop workbench for authoring Shopify/Fluid Liquid templates against JSON data, styled with an NTT DATA-inspired visual language."),
        )
        .child(
            div()
                .rounded(px(8.0))
                .bg(pal.surface_elevated)
                .border_1()
                .border_color(pal.border)
                .flex()
                .flex_col()
                .child(spec_row("Engine", "Fluid-rs — Rust port of Fluid (.NET Liquid)"))
                .child(
                    div()
                        .border_t_1()
                        .border_color(pal.border)
                        .child(spec_row("UI Runtime", "GPUI + gpui-component (GPU accelerated)")),
                )
                .child(
                    div()
                        .border_t_1()
                        .border_color(pal.border)
                        .child(spec_row("Design System", "NTT DATA Deep Future / Crisp Architecture")),
                )
                .child(
                    div()
                        .border_t_1()
                        .border_color(pal.border)
                        .child(spec_row("License", "MIT · github.com/jcardoso13/opencodelab")),
                ),
        )
        .into_any_element()
}

