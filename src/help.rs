//! Help content: the language reference, the shortcut list and the About box.

use eframe::egui::{self, RichText, Ui};

use crate::theme::Palette;

pub const SHORTCUTS: &[(&str, &str)] = &[
    ("Ctrl+N", "New template"),
    ("Ctrl+O", "Open a template file"),
    ("Ctrl+Shift+O", "Open a JSON input file"),
    ("Ctrl+S", "Save the template"),
    ("Ctrl+Shift+S", "Save the template as…"),
    ("Ctrl+Enter", "Render now"),
    ("Ctrl+Space", "Format the JSON input"),
    ("Ctrl+=", "Increase the font size"),
    ("Ctrl+-", "Decrease the font size"),
    ("Ctrl+0", "Reset the font size"),
    ("Ctrl+Tab", "Switch to the next tab"),
    ("Ctrl+Z / Ctrl+Y", "Undo / redo inside the focused editor"),
    ("Ctrl+A", "Select all in the focused editor"),
    ("Ctrl+C / Ctrl+X / Ctrl+V", "Copy / cut / paste in the focused editor"),
    ("Esc", "Close the open dialog or window"),
];

const TAGS: &[(&str, &str)] = &[
    ("{{ expression }}", "Output a value; expressions support filters, math and comparisons"),
    ("{% assign x = y %}", "Bind an expression to a variable"),
    ("{% capture x %}…{% endcapture %}", "Capture a block of output into a variable"),
    ("{% if %} / {% unless %}", "Conditional blocks (also: elsif / else / endunless)"),
    ("{% for x in xs %}…{% endfor %}", "Loop over arrays, strings and hashes; exposes forloop / parentloop"),
    ("{% for … limit: n offset: n reversed %}", "Loop modifiers (offset: continue resumes a previous loop)"),
    ("{% break %} / {% continue %}", "Leave a loop early / skip to the next iteration"),
    ("{% case x %}{% when y %}…{% endcase %}", "Multi-way branch with optional {% else %}"),
    ("{% cycle 'a', 'b' %}", "Rotate through a list of values on each iteration"),
    ("{% tablerow x in xs cols: n %}…{% endtablerow %}", "Render items as table cells; exposes tablerowloop"),
    ("{% ifchanged %}…{% endifchanged %}", "Render the block only when its content changed"),
    ("{% increment counter %} / {% decrement counter %}", "Maintain a counter in a separate namespace"),
    ("{% include 'partial' %}", "Inline a template (shares the current scope)"),
    ("{% render 'partial' with x as y %}", "Inline a template in an isolated scope"),
    ("{% raw %}…{% endraw %}", "Output Liquid markup literally"),
    ("{% comment %}…{% endcomment %}", "Discard a block of text"),
    ("{%- … -%} / {{- … -}}", "Trim whitespace around a tag or output"),
];

const SYNTAX: &[(&str, &str)] = &[
    ("Dot access", "user.name, product.title — also array[i] and hash['key']"),
    ("Truthiness", "only nil, undefined and false are falsy (0 and \"\" are truthy!)"),
    ("Comparisons", "== != < <= > >= contains — 1 == \"1\" is false; 1.0 == 1 is true"),
    ("Logic", "and / or (they never short-circuit), not"),
    ("Ranges", "(1..5) builds an inclusive range"),
    ("Whitespace control", "{%- -%} and {{- -}} trim surrounding text"),
    ("Escaping", "output is HTML-encoded by default; use | raw to opt out"),
];

/// The extra `DataFilters` port (CloudLiquid), toggled in Settings.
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

const FILTER_GROUPS: &[(&str, &[&str])] = &[
    (
        "String",
        &[
            "append", "capitalize", "downcase", "upcase", "escape", "escape_once", "handle",
            "handleize", "lstrip", "rstrip", "strip", "strip_html", "strip_newlines",
            "newline_to_br", "prepend", "remove", "remove_first", "remove_last", "replace",
            "replace_first", "replace_last", "slice", "split", "truncate", "truncatewords",
            "url_decode", "url_encode", "base64_encode", "base64_decode",
            "base64_url_safe_encode", "base64_url_safe_decode",
        ],
    ),
    (
        "Array",
        &[
            "compact", "concat", "find", "find_index", "first", "has", "join", "last", "map",
            "reject", "reverse", "size", "sort", "sort_natural", "sum", "uniq", "where",
        ],
    ),
    (
        "Number",
        &[
            "abs", "at_least", "at_most", "ceil", "divided_by", "floor", "minus", "modulo",
            "plus", "round", "times", "format_number",
        ],
    ),
    (
        "Date & time",
        &["date", "format_date", "time_zone"],
    ),
    (
        "Object & misc",
        &[
            "default", "json", "raw", "format_string", "md5", "sha1", "sha256", "hmac_sha1",
            "hmac_sha256",
        ],
    ),
];

pub fn reference(ui: &mut Ui, pal: &Palette) {
    // Clamp the content width from the first frame: unbounded content makes
    // the window size itself to unwrapped text and breaks the layout.
    ui.set_min_width(640.0);
    ui.set_max_width(660.0);
    egui::ScrollArea::vertical()
        .id_salt("help_reference")
        .max_height(520.0)
        .auto_shrink([false, false])
        .show(ui, |ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.label(
            RichText::new("Liquid at a glance")
                .heading()
                .color(pal.text),
        );
        ui.add(
            egui::Label::new(
                RichText::new(
                    "LiquidGUI renders templates with LiquidRust, a Rust port of Fluid \
                     (the .NET Liquid implementation). The JSON input object is the data \
                     model: every top-level key is a variable, and the whole document is \
                     also available as `data`.",
                )
                .color(pal.dim),
            )
            .wrap(),
        );
        ui.add_space(8.0);

            section(ui, pal, "Output & tags");
            for (code, desc) in TAGS {
                row(ui, pal, code, desc);
            }

            section(ui, pal, "Expressions & semantics");
            for (code, desc) in SYNTAX {
                row(ui, pal, code, desc);
            }

            section(ui, pal, "Filters");
            ui.add(
                egui::Label::new(
                    RichText::new(
                        "Pipe a value through filters: {{ price | divided_by: 100.0 | round: 2 }}",
                    )
                    .color(pal.dim),
                )
                .wrap(),
            );
            ui.add_space(4.0);
            for (group, filters) in FILTER_GROUPS {
                ui.add_space(6.0);
                ui.label(RichText::new(*group).strong().color(pal.accent));
                ui.horizontal_wrapped(|ui| {
                    for filter in *filters {
                        egui::Frame::new()
                            .fill(pal.panel_alt)
                            .corner_radius(6.0)
                            .inner_margin(egui::Margin::symmetric(6, 2))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(*filter)
                                        .monospace()
                                        .color(pal.syn_filter)
                                        .size(12.5),
                                );
                            });
                    }
                });
            }

            section(ui, pal, "Extra data filters");
            ui.add(
                egui::Label::new(
                    RichText::new(
                        "Optional CloudLiquid `DataFilters` set (enable/disable in Settings): \
                         string padding, environment secrets, JSON/XML conversion, type \
                         introspection, list and object builders, coalesce and culture-aware \
                         date formatting (`format_date_time: \"D\", \"pt-PT\"`).",
                    )
                    .color(pal.dim),
                )
                .wrap(),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for filter in EXTRA_FILTERS {
                    egui::Frame::new()
                        .fill(pal.panel_alt)
                        .corner_radius(6.0)
                        .inner_margin(egui::Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(*filter)
                                    .monospace()
                                    .color(pal.warning)
                                    .size(12.5),
                            );
                        });
                }
            });

            section(ui, pal, "Tips");
            bullet(ui, pal, "Ctrl+Enter renders immediately when auto-render is off.");
            bullet(
                ui,
                pal,
                "`include` / `render` resolve files relative to the template's folder \
                 (change it in Settings).",
            );
            bullet(
                ui,
                pal,
                "Only nil, undefined and false are falsy — 0, \"\", blank and empty are truthy.",
            );
        });
        });
}

pub fn shortcuts(ui: &mut Ui, pal: &Palette) {
    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
        egui::Grid::new("shortcut_grid")
            .num_columns(2)
            .spacing([24.0, 8.0])
            .show(ui, |ui| {
                for (keys, action) in SHORTCUTS {
                    ui.label(RichText::new(*keys).monospace().color(pal.accent));
                    ui.label(RichText::new(*action).color(pal.text));
                    ui.end_row();
                }
            });
        ui.add_space(8.0);
        ui.add(
            egui::Label::new(
                RichText::new(
                    "Editors: Tab inserts spaces, Ctrl+Z / Ctrl+Y undo and redo, \
                     and the usual clipboard shortcuts work on selections.",
                )
                .color(pal.dim),
            )
            .wrap(),
        );
    });
}

pub fn about(ui: &mut Ui, pal: &Palette) {
    ui.vertical_centered(|ui| {
        ui.add_space(6.0);
        ui.label(RichText::new("LiquidGUI").heading().size(28.0).color(pal.accent));
        ui.label(
            RichText::new(format!("version {}", env!("CARGO_PKG_VERSION")))
                .color(pal.dim),
        );
        ui.add_space(10.0);
        ui.label(
            RichText::new(
                "A desktop workbench for the Liquid template language:\n\
                 JSON input · Liquid template · live rendered output.",
            )
            .color(pal.text),
        );
        ui.add_space(10.0);
        ui.label(RichText::new("Powered by").color(pal.dim));
        ui.label(
            RichText::new("LiquidRust — Rust port of Fluid (.NET Liquid)")
                .monospace()
                .color(pal.syn_filter),
        );
        ui.add_space(10.0);
        ui.label(
            RichText::new("MIT licensed · built with egui / eframe")
                .small()
                .color(pal.faint),
        );
        ui.add_space(6.0);
    });
}

fn section(ui: &mut Ui, pal: &Palette, title: &str) {
    ui.add_space(12.0);
    ui.label(RichText::new(title).strong().size(16.0).color(pal.accent));
    ui.separator();
}

/// One reference row: a mono code snippet followed by its description.
fn row(ui: &mut Ui, pal: &Palette, code: &str, desc: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.add(egui::Label::new(RichText::new(code).monospace().color(pal.syn_tag)).wrap());
        ui.add(egui::Label::new(RichText::new(desc).color(pal.dim)).wrap());
    });
    ui.add_space(2.0);
}

fn bullet(ui: &mut Ui, pal: &Palette, text: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("•").color(pal.accent));
        ui.add(egui::Label::new(RichText::new(text).color(pal.dim)).wrap());
    });
}
