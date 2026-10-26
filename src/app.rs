//! The LiquidGUI application: menus, the three editor tabs, the status bar
//! and the auxiliary windows (Settings, Reference, Shortcuts, About).

use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, text::CCursor, text::CCursorRange, text_edit::TextEditState, Color32, Context, FontId,
    Frame, Id, Key, Layout, Modifiers, RichText, Sense, TextBuffer, TextEdit, Ui, ViewportCommand,
};
use serde::{Deserialize, Serialize};

use crate::editor::{insert_snippet, Editor};
use crate::file_dialog::{DialogOutcome, FileDialog, FileFilter};
use crate::highlight::Lang;
use crate::render::{self, json_summary, RenderError, Stage};
use crate::samples::{Sample, SAMPLES, WELCOME};
use crate::theme::{self, Palette};

fn id_input() -> Id {
    Id::new("editor/input")
}

fn id_template() -> Id {
    Id::new("editor/template")
}

// ---------------------------------------------------------------------------
// settings
// ---------------------------------------------------------------------------

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub strict_variables: bool,
    pub strict_filters: bool,
    pub allow_liquid_tag: bool,
    pub allow_parentheses: bool,
    pub allow_trailing_question_mark: bool,
    pub auto_render: bool,
    /// Register the extra `DataFilters` set (padleft, xml, format_date_time, …).
    pub extra_filters: bool,
    /// Engine step limit; 0 means unlimited.
    pub max_steps: usize,
    /// Folder used to resolve `include` / `render`; empty = the template's folder.
    pub include_root: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            strict_variables: false,
            strict_filters: false,
            allow_liquid_tag: false,
            allow_parentheses: false,
            allow_trailing_question_mark: false,
            auto_render: true,
            extra_filters: true,
            max_steps: 0,
            include_root: String::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// app state
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Tab {
    Input,
    Template,
    Output,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StatusKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DialogKind {
    OpenTemplate,
    OpenInput,
    SaveTemplate,
    SaveInput,
    SaveOutput,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Persisted {
    template: String,
    input: String,
    template_path: Option<PathBuf>,
    input_path: Option<PathBuf>,
    output_path: Option<PathBuf>,
    recent: Vec<PathBuf>,
    settings: Settings,
    theme_dark: bool,
    font_scale: f32,
    wrap: bool,
    tab: Tab,
}

impl Default for Persisted {
    fn default() -> Self {
        Persisted {
            template: String::new(),
            input: String::new(),
            template_path: None,
            input_path: None,
            output_path: None,
            recent: Vec::new(),
            settings: Settings::default(),
            theme_dark: true,
            font_scale: 1.0,
            wrap: true,
            tab: Tab::Template,
        }
    }
}

pub struct App {
    template: String,
    input: String,
    output: String,
    template_path: Option<PathBuf>,
    input_path: Option<PathBuf>,
    output_path: Option<PathBuf>,
    recent: Vec<PathBuf>,

    settings: Settings,
    theme_dark: bool,
    font_scale: f32,
    wrap: bool,
    tab: Tab,

    // transient UI state
    dialog: Option<(DialogKind, FileDialog)>,
    show_settings: bool,
    show_reference: bool,
    show_shortcuts: bool,
    show_about: bool,

    render_error: Option<RenderError>,
    render_ms: f32,
    dirty: bool,
    last_edit: Option<Instant>,
    status: Option<(StatusKind, String)>,

    template_saved_hash: u64,
    input_saved_hash: u64,

    cursor_line: usize,
    cursor_col: usize,
    cursor_index: usize,
    buffer_len: usize,

    title_cache: String,
    theme_applied: Option<(bool, f32)>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let persisted: Persisted = cc
            .storage
            .and_then(|s| eframe::get_value(s, eframe::APP_KEY))
            .unwrap_or_default();

        let mut app = App {
            template: persisted.template,
            input: persisted.input,
            output: String::new(),
            template_path: persisted.template_path,
            input_path: persisted.input_path,
            output_path: persisted.output_path,
            recent: persisted.recent,
            settings: persisted.settings,
            theme_dark: persisted.theme_dark,
            font_scale: persisted.font_scale.clamp(0.5, 3.0),
            wrap: persisted.wrap,
            tab: persisted.tab,
            dialog: None,
            show_settings: false,
            show_reference: false,
            show_shortcuts: false,
            show_about: false,
            render_error: None,
            render_ms: 0.0,
            dirty: true,
            last_edit: None,
            status: None,
            template_saved_hash: 0,
            input_saved_hash: 0,
            cursor_line: 1,
            cursor_col: 1,
            cursor_index: 0,
            buffer_len: 0,
            title_cache: String::new(),
            theme_applied: None,
        };

        if app.template.trim().is_empty() && app.input.trim().is_empty() {
            app.load_sample(&WELCOME);
        }

        // Files given on the command line: JSON opens as input, anything else
        // as a template.
        for arg in std::env::args().skip(1) {
            let path = PathBuf::from(&arg);
            let is_json = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("json"))
                .unwrap_or(false);
            if is_json {
                app.open_input_file(path);
            } else {
                app.open_template_file(path);
            }
        }

        app.template_saved_hash = hash_str(&app.template);
        app.input_saved_hash = hash_str(&app.input);
        app
    }

    fn pal(&self) -> Palette {
        if self.theme_dark {
            Palette::dark()
        } else {
            Palette::light()
        }
    }

    // -- persistence ------------------------------------------------------

    fn persisted(&self) -> Persisted {
        Persisted {
            template: self.template.clone(),
            input: self.input.clone(),
            template_path: self.template_path.clone(),
            input_path: self.input_path.clone(),
            output_path: self.output_path.clone(),
            recent: self.recent.clone(),
            settings: self.settings.clone(),
            theme_dark: self.theme_dark,
            font_scale: self.font_scale,
            wrap: self.wrap,
            tab: self.tab,
        }
    }

    fn apply_theme(&mut self, ctx: &Context) {
        let key = (self.theme_dark, self.font_scale);
        let pal = self.pal();
        let want = if self.theme_dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        };
        // The active theme can flip under us (egui follows the system theme by
        // default), so verify every frame and re-install when out of sync.
        let theme_matches = matches!(
            (ctx.theme(), self.theme_dark),
            (egui::Theme::Dark, true) | (egui::Theme::Light, false)
        );
        let visuals_match = ctx.style_of(want).visuals.panel_fill == pal.panel;
        if self.theme_applied == Some(key) && theme_matches && visuals_match {
            return;
        }
        self.theme_applied = Some(key);
        ctx.set_theme(want);
        ctx.set_visuals_of(egui::Theme::Dark, theme::visuals(&Palette::dark(), true));
        ctx.set_visuals_of(egui::Theme::Light, theme::visuals(&Palette::light(), false));
        theme::apply_fonts(ctx, self.font_scale);
    }

    // -- documents --------------------------------------------------------

    fn mark_dirty(&mut self) {
        self.dirty = true;
        self.last_edit = Some(Instant::now());
    }

    fn template_dirty(&self) -> bool {
        hash_str(&self.template) != self.template_saved_hash
    }

    fn input_dirty(&self) -> bool {
        hash_str(&self.input) != self.input_saved_hash
    }

    fn set_status(&mut self, kind: StatusKind, message: impl Into<String>) {
        self.status = Some((kind, message.into()));
    }

    fn add_recent(&mut self, path: PathBuf) {
        self.recent.retain(|p| p != &path);
        self.recent.insert(0, path);
        self.recent.truncate(10);
    }

    fn include_root(&self) -> Option<PathBuf> {
        let configured = self.settings.include_root.trim();
        if !configured.is_empty() {
            return Some(PathBuf::from(configured));
        }
        self.template_path
            .as_ref()
            .and_then(|p| p.parent().map(Path::to_path_buf))
    }

    fn load_sample(&mut self, sample: &Sample) {
        self.template = sample.template.to_string();
        self.input = sample.json.to_string();
        self.template_path = None;
        self.input_path = None;
        self.mark_dirty();
        self.set_status(
            StatusKind::Info,
            format!("Loaded example “{}”", sample.name),
        );
    }

    fn open_template_file(&mut self, path: PathBuf) {
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                self.template = text;
                self.template_path = Some(path.clone());
                self.template_saved_hash = hash_str(&self.template);
                self.add_recent(path.clone());
                self.mark_dirty();
                self.set_status(StatusKind::Success, format!("Opened {}", path.display()));
            }
            Err(e) => self.set_status(
                StatusKind::Error,
                format!("Cannot open {}: {e}", path.display()),
            ),
        }
    }

    fn open_input_file(&mut self, path: PathBuf) {
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                self.input = text;
                self.input_path = Some(path.clone());
                self.input_saved_hash = hash_str(&self.input);
                self.add_recent(path.clone());
                self.mark_dirty();
                self.set_status(StatusKind::Success, format!("Opened {}", path.display()));
            }
            Err(e) => self.set_status(
                StatusKind::Error,
                format!("Cannot open {}: {e}", path.display()),
            ),
        }
    }

    fn write_file(&mut self, path: &Path, contents: &str, what: &str) {
        match std::fs::write(path, contents) {
            Ok(()) => {
                self.add_recent(path.to_path_buf());
                self.set_status(
                    StatusKind::Success,
                    format!("Saved {what} to {}", path.display()),
                );
            }
            Err(e) => self.set_status(
                StatusKind::Error,
                format!("Cannot save {}: {e}", path.display()),
            ),
        }
    }

    fn format_json(&mut self) {
        match serde_json::from_str::<serde_json::Value>(&self.input) {
            Ok(value) => match serde_json::to_string_pretty(&value) {
                Ok(text) => {
                    self.input = text;
                    self.mark_dirty();
                    self.set_status(StatusKind::Success, "JSON formatted");
                }
                Err(e) => self.set_status(StatusKind::Error, format!("Cannot format: {e}")),
            },
            Err(e) => self.set_status(StatusKind::Error, format!("Invalid JSON: {e}")),
        }
    }

    fn insert_at_cursor(&mut self, ctx: &Context, snippet: &str, caret_offset: usize) {
        let (text, id) = match self.tab {
            Tab::Input => (&mut self.input, id_input()),
            Tab::Template => (&mut self.template, id_template()),
            Tab::Output => return,
        };
        let caret = insert_snippet(text, self.cursor_index, snippet, caret_offset);
        self.cursor_index = caret;
        self.mark_dirty();
        focus_editor(ctx, id, caret);
    }

    fn select_all_active(&mut self, ctx: &Context) {
        let (text, id) = match self.tab {
            Tab::Input => (&self.input, id_input()),
            Tab::Template => (&self.template, id_template()),
            Tab::Output => (&self.output, Id::new("editor/output")),
        };
        select_all(ctx, id, text);
    }

    // -- rendering --------------------------------------------------------

    fn render_now(&mut self) {
        let outcome = render::render(
            &self.template,
            &self.input,
            &self.settings,
            self.include_root(),
        );
        self.output = outcome.output;
        self.render_error = outcome.error;
        self.render_ms = outcome.elapsed.as_secs_f32() * 1000.0;
        self.dirty = false;
    }

    fn maybe_render(&mut self, ctx: &Context) {
        if !self.dirty {
            return;
        }
        if !self.settings.auto_render {
            return;
        }
        let debounced = self
            .last_edit
            .map(|t| t.elapsed() >= Duration::from_millis(150))
            .unwrap_or(true);
        if debounced {
            self.render_now();
        } else {
            ctx.request_repaint_after(Duration::from_millis(60));
        }
    }

    // -- dialogs ----------------------------------------------------------

    fn open_dialog(&mut self, kind: DialogKind, dialog: FileDialog) {
        self.dialog = Some((kind, dialog));
    }

    fn handle_dialog(&mut self, ctx: &Context, pal: &Palette) {
        let Some((kind, dialog)) = self.dialog.as_mut() else {
            return;
        };
        let kind = *kind;
        let outcome = dialog.show(ctx, pal);
        match outcome {
            DialogOutcome::Pending => return,
            DialogOutcome::Cancelled => {
                self.dialog = None;
                return;
            }
            DialogOutcome::Accepted(path) => {
                self.dialog = None;
                match kind {
                    DialogKind::OpenTemplate => self.open_template_file(path),
                    DialogKind::OpenInput => self.open_input_file(path),
                    DialogKind::SaveTemplate => {
                        self.template_path = Some(path.clone());
                        let text = self.template.clone();
                        self.write_file(&path, &text, "template");
                        self.template_saved_hash = hash_str(&text);
                    }
                    DialogKind::SaveInput => {
                        self.input_path = Some(path.clone());
                        let text = self.input.clone();
                        self.write_file(&path, &text, "input");
                        self.input_saved_hash = hash_str(&text);
                    }
                    DialogKind::SaveOutput => {
                        self.output_path = Some(path.clone());
                        let text = self.output.clone();
                        self.write_file(&path, &text, "output");
                    }
                }
            }
        }
    }

    fn handle_dropped_files(&mut self, ctx: &Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if dropped.is_empty() {
            return;
        }
        for file in dropped {
            let path = file.path().to_path_buf();
            if path.as_os_str().is_empty() {
                self.set_status(
                    StatusKind::Warning,
                    "Only real files can be dropped onto the window",
                );
                continue;
            }
            let is_json = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("json"))
                .unwrap_or(false);
            if is_json {
                self.open_input_file(path);
            } else {
                self.open_template_file(path);
            }
        }
    }

    // -- shortcuts --------------------------------------------------------

    fn handle_shortcuts(&mut self, ui: &mut Ui) {
        if self.dialog.is_some() {
            return;
        }
        let command = Modifiers::COMMAND;
        let command_shift = Modifiers {
            shift: true,
            ..Modifiers::COMMAND
        };

        let take =
            |ui: &mut Ui, mods: Modifiers, key: Key| ui.input_mut(|i| i.consume_key(mods, key));

        if take(ui, command_shift, Key::S) {
            self.save_template_as_dialog();
        } else if take(ui, command, Key::S) {
            self.save_template();
        } else if take(ui, command_shift, Key::O) {
            self.open_input_dialog();
        } else if take(ui, command, Key::O) {
            self.open_template_dialog();
        } else if take(ui, command, Key::N) {
            self.template.clear();
            self.template_path = None;
            self.mark_dirty();
            self.set_status(StatusKind::Info, "New template");
        } else if take(ui, command, Key::Enter) {
            self.render_now();
            self.tab = Tab::Output;
            self.set_status(StatusKind::Success, "Rendered");
        } else if take(ui, command, Key::Space) {
            self.format_json();
        } else if take(ui, command, Key::Equals) || take(ui, command, Key::Plus) {
            self.font_scale = (self.font_scale + 0.1).min(3.0);
        } else if take(ui, command, Key::Minus) {
            self.font_scale = (self.font_scale - 0.1).max(0.5);
        } else if take(ui, command, Key::Num0) {
            self.font_scale = 1.0;
        } else if take(ui, command, Key::Tab) {
            self.tab = match self.tab {
                Tab::Input => Tab::Template,
                Tab::Template => Tab::Output,
                Tab::Output => Tab::Input,
            };
            self.on_tab_selected();
        }
    }

    fn on_tab_selected(&mut self) {
        if self.tab == Tab::Output && self.dirty {
            self.render_now();
        }
    }

    // -- file actions -----------------------------------------------------

    fn save_template(&mut self) {
        match self.template_path.clone() {
            Some(path) => {
                let text = self.template.clone();
                self.write_file(&path, &text, "template");
                self.template_saved_hash = hash_str(&text);
            }
            None => self.save_template_as_dialog(),
        }
    }

    fn save_template_as_dialog(&mut self) {
        let name = self
            .template_path
            .as_ref()
            .map(|p| {
                p.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "template.liquid".into())
            })
            .unwrap_or_else(|| "template.liquid".into());
        let dialog = FileDialog::save("Save template as…", template_filter(), &name)
            .with_dir(self.default_dir());
        self.open_dialog(DialogKind::SaveTemplate, dialog);
    }

    fn open_template_dialog(&mut self) {
        let dialog = FileDialog::open("Open a template file", template_filter())
            .with_dir(self.default_dir());
        self.open_dialog(DialogKind::OpenTemplate, dialog);
    }

    fn open_input_dialog(&mut self) {
        let dialog =
            FileDialog::open("Open a JSON input file", json_filter()).with_dir(self.default_dir());
        self.open_dialog(DialogKind::OpenInput, dialog);
    }

    fn save_input_dialog(&mut self) {
        let name = self
            .input_path
            .as_ref()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
            .unwrap_or_else(|| "input.json".into());
        let dialog = FileDialog::save("Save JSON input as…", json_filter(), &name)
            .with_dir(self.default_dir());
        self.open_dialog(DialogKind::SaveInput, dialog);
    }

    fn save_output_dialog(&mut self) {
        let name = self
            .output_path
            .as_ref()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
            .unwrap_or_else(|| "output.txt".into());
        let dialog = FileDialog::save(
            "Save rendered output as…",
            FileFilter::new(
                "Text / HTML",
                &["txt", "html", "md", "liquid", "csv", "xml"],
            ),
            &name,
        )
        .with_dir(self.default_dir());
        self.open_dialog(DialogKind::SaveOutput, dialog);
    }

    fn default_dir(&self) -> PathBuf {
        self.template_path
            .as_ref()
            .or(self.input_path.as_ref())
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("/"))
    }

    // -- app bar and menus -------------------------------------------------

    fn app_bar(&mut self, ui: &mut Ui, pal: &Palette) {
        ui.horizontal(|ui| {
            Frame::new()
                .fill(pal.accent_soft)
                .corner_radius(12.0)
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.label(RichText::new("{ }").strong().color(pal.on_accent_soft));
                });
            ui.vertical(|ui| {
                ui.label(RichText::new("LiquidGUI").size(20.0).strong());
                ui.label(
                    RichText::new("Liquid template workbench")
                        .small()
                        .color(pal.dim),
                );
            });
            ui.add_space(8.0);
            ui.separator();
            self.menu_bar(ui);

            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if filled_button(ui, pal, "▶  Render")
                    .on_hover_text("Render now (Ctrl+Enter)")
                    .clicked()
                {
                    self.render_now();
                    self.tab = Tab::Output;
                    self.set_status(StatusKind::Success, "Rendered successfully");
                }
                let theme_label = if self.theme_dark { "☀" } else { "☾" };
                if text_button(ui, pal, theme_label)
                    .on_hover_text(if self.theme_dark {
                        "Switch to light theme"
                    } else {
                        "Switch to dark theme"
                    })
                    .clicked()
                {
                    self.theme_dark = !self.theme_dark;
                    self.theme_applied = None;
                }
            });
        });
    }

    fn menu_bar(&mut self, ui: &mut Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            self.file_menu(ui);
            self.edit_menu(ui);
            self.view_menu(ui);
            self.help_menu(ui);
        });
    }

    fn file_menu(&mut self, ui: &mut Ui) {
        ui.menu_button("File", |ui| {
            if menu_item(ui, "New Template", "Ctrl+N").clicked() {
                self.template.clear();
                self.template_path = None;
                self.mark_dirty();
                self.set_status(StatusKind::Info, "New template");
            }
            if menu_item(ui, "Open Template…", "Ctrl+O").clicked() {
                self.open_template_dialog();
            }
            if menu_item(ui, "Open Input JSON…", "Ctrl+Shift+O").clicked() {
                self.open_input_dialog();
            }
            ui.separator();
            if menu_item(ui, "Save Template", "Ctrl+S").clicked() {
                self.save_template();
            }
            if menu_item(ui, "Save Template As…", "Ctrl+Shift+S").clicked() {
                self.save_template_as_dialog();
            }
            if menu_item(ui, "Save Input JSON…", "").clicked() {
                self.save_input_dialog();
            }
            if menu_item(ui, "Save Output As…", "").clicked() {
                self.save_output_dialog();
            }
            ui.separator();

            ui.menu_button("Import Example", |ui| {
                for sample in SAMPLES {
                    if menu_item(ui, sample.name, "")
                        .on_hover_text(sample.description)
                        .clicked()
                    {
                        self.load_sample(sample);
                    }
                }
                if menu_item(ui, WELCOME.name, "")
                    .on_hover_text(WELCOME.description)
                    .clicked()
                {
                    self.load_sample(&WELCOME);
                }
            });

            let recent = self.recent.clone();
            ui.add_enabled_ui(!recent.is_empty(), |ui| {
                ui.menu_button("Recent Files", |ui| {
                    for path in &recent {
                        let label = path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| path.display().to_string());
                        if menu_item(ui, &label, "").clicked() {
                            let is_json = path
                                .extension()
                                .and_then(|e| e.to_str())
                                .map(|e| e.eq_ignore_ascii_case("json"))
                                .unwrap_or(false);
                            if is_json {
                                self.open_input_file(path.clone());
                            } else {
                                self.open_template_file(path.clone());
                            }
                        }
                    }
                    ui.separator();
                    if ui.button("Clear list").clicked() {
                        self.recent.clear();
                    }
                });
            });

            ui.separator();
            if menu_item(ui, "Exit", "").clicked() {
                ui.ctx().send_viewport_cmd(ViewportCommand::Close);
            }
        });
    }

    fn edit_menu(&mut self, ui: &mut Ui) {
        ui.menu_button("Edit", |ui| {
            if menu_item(ui, "Select All", "Ctrl+A").clicked() {
                let ctx = ui.ctx().clone();
                self.select_all_active(&ctx);
            }
            let clear_label = match self.tab {
                Tab::Input => "Clear JSON Input",
                Tab::Template => "Clear Template",
                Tab::Output => "Clear Output",
            };
            if menu_item(ui, clear_label, "").clicked() {
                match self.tab {
                    Tab::Input => self.input.clear(),
                    Tab::Template => self.template.clear(),
                    Tab::Output => self.output.clear(),
                }
                self.mark_dirty();
            }
            ui.separator();
            if menu_item(ui, "Format JSON", "Ctrl+Space").clicked() {
                self.format_json();
            }
            ui.separator();
            ui.menu_button("Insert Snippet", |ui| {
                for (label, snippet, caret) in SNIPPETS {
                    if menu_item(ui, label, "").clicked() {
                        let ctx = ui.ctx().clone();
                        self.insert_at_cursor(&ctx, snippet, *caret);
                    }
                }
            });
            ui.separator();
            if menu_item(ui, "Copy Output to Clipboard", "").clicked() {
                ui.ctx().copy_text(self.output.clone());
                self.set_status(StatusKind::Success, "Output copied to clipboard");
            }
        });
    }

    fn view_menu(&mut self, ui: &mut Ui) {
        ui.menu_button("View", |ui| {
            if ui.checkbox(&mut self.wrap, "Word wrap").changed() {
                // no-op; state is used by the editors
            }
            ui.menu_button("Theme", |ui| {
                let mut changed = ui.radio_value(&mut self.theme_dark, true, "Dark").changed();
                changed = ui
                    .radio_value(&mut self.theme_dark, false, "Light")
                    .changed()
                    || changed;
                if changed {
                    self.theme_applied = None;
                }
            });
            ui.menu_button("Zoom", |ui| {
                if menu_item(ui, "Increase", "Ctrl+=").clicked() {
                    self.font_scale = (self.font_scale + 0.1).min(3.0);
                }
                if menu_item(ui, "Decrease", "Ctrl+-").clicked() {
                    self.font_scale = (self.font_scale - 0.1).max(0.5);
                }
                if menu_item(ui, "Reset", "Ctrl+0").clicked() {
                    self.font_scale = 1.0;
                }
                ui.separator();
                ui.label(RichText::new(format!("{:.0}%", self.font_scale * 100.0)).weak());
            });
            ui.separator();
            ui.checkbox(&mut self.settings.auto_render, "Auto-render on edit");
            if menu_item(ui, "Render Now", "Ctrl+Enter").clicked() {
                self.render_now();
                self.tab = Tab::Output;
                self.set_status(StatusKind::Success, "Rendered");
            }
            ui.separator();
            if menu_item(ui, "Settings…", "").clicked() {
                self.show_settings = true;
            }
        });
    }

    fn help_menu(&mut self, ui: &mut Ui) {
        ui.menu_button("Help", |ui| {
            if menu_item(ui, "Liquid Reference", "").clicked() {
                self.show_reference = true;
            }
            if menu_item(ui, "Keyboard Shortcuts", "").clicked() {
                self.show_shortcuts = true;
            }
            ui.separator();
            if menu_item(ui, "About LiquidGUI", "").clicked() {
                self.show_about = true;
            }
        });
    }

    // -- tab bar ----------------------------------------------------------

    fn tab_bar(&mut self, ui: &mut Ui, pal: &Palette) {
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            let input_dirty = self.input_dirty();
            let template_dirty = self.template_dirty();
            if tab_button(
                ui,
                pal,
                "{}",
                "Input JSON",
                self.tab == Tab::Input,
                input_dirty,
            )
            .clicked()
            {
                self.tab = Tab::Input;
                self.on_tab_selected();
            }
            if tab_button(
                ui,
                pal,
                "{{ }}",
                "Template",
                self.tab == Tab::Template,
                template_dirty,
            )
            .clicked()
            {
                self.tab = Tab::Template;
                self.on_tab_selected();
            }
            if tab_button(ui, pal, "▶", "Output", self.tab == Tab::Output, false).clicked() {
                self.tab = Tab::Output;
                self.on_tab_selected();
            }

            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(10.0);
                match &self.render_error {
                    Some(error) => {
                        let _ = ui.label(
                            RichText::new(format!("⚠ {}", error.stage.label()))
                                .color(pal.error)
                                .strong(),
                        );
                    }
                    None => {
                        let _ = ui.label(
                            RichText::new(format!(
                                "rendered in {:.2} ms · {:.1} kB",
                                self.render_ms,
                                self.output.len() as f32 / 1000.0
                            ))
                            .color(pal.faint)
                            .small(),
                        );
                    }
                }
            });
        });
    }

    // -- toolbar ----------------------------------------------------------

    fn toolbar(&mut self, ui: &mut Ui, pal: &Palette) {
        Frame::new()
            .fill(pal.panel_alt)
            .corner_radius(16.0)
            .inner_margin(egui::Margin::symmetric(16, 10))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let (step, title, subtitle) = match self.tab {
                        Tab::Input => (
                            "STEP 1",
                            "Data model",
                            "JSON values become Liquid variables",
                        ),
                        Tab::Template => ("STEP 2", "Template", "Compose your Liquid document"),
                        Tab::Output => (
                            "STEP 3",
                            "Rendered output",
                            "Preview the result as you type",
                        ),
                    };
                    ui.vertical(|ui| {
                        ui.label(RichText::new(step).small().strong().color(pal.accent));
                        ui.label(RichText::new(title).size(17.0).strong());
                        ui.label(RichText::new(subtitle).small().color(pal.dim));
                    });
                    ui.add_space(12.0);
                    ui.separator();
                    match self.tab {
                        Tab::Input => {
                            if tonal_button(ui, pal, "Format JSON").clicked() {
                                self.format_json();
                            }
                            if text_button(ui, pal, "Open…").clicked() {
                                self.open_input_dialog();
                            }
                            if text_button(ui, pal, "Save As…").clicked() {
                                self.save_input_dialog();
                            }
                            let summary = match json_summary(&self.input) {
                                Ok(text) => RichText::new(format!("✓ {text}")).color(pal.success),
                                Err(text) => RichText::new(format!("✗ {text}")).color(pal.error),
                            };
                            let _ = ui.label(summary).on_hover_text("JSON model status");
                        }
                        Tab::Template => {
                            if tonal_button(ui, pal, "Insert output")
                                .on_hover_text("Insert a Liquid output at the cursor")
                                .clicked()
                            {
                                let ctx = ui.ctx().clone();
                                self.insert_at_cursor(&ctx, "{{  }}", 3);
                            }
                            if text_button(ui, pal, "Open…").clicked() {
                                self.open_template_dialog();
                            }
                            if text_button(ui, pal, "Save As…").clicked() {
                                self.save_template_as_dialog();
                            }
                            let root = self
                                .include_root()
                                .map(|p| p.display().to_string())
                                .unwrap_or_else(|| "template folder".into());
                            let _ = ui
                                .label(
                                    RichText::new(format!("Includes: {root}"))
                                        .color(pal.faint)
                                        .small(),
                                )
                                .on_hover_text("Folder used to resolve include / render tags");
                        }
                        Tab::Output => {
                            if filled_button(ui, pal, "▶  Render").clicked() {
                                self.render_now();
                                self.set_status(StatusKind::Success, "Rendered successfully");
                            }
                            if tonal_button(ui, pal, "Copy")
                                .on_hover_text("Copy the rendered output to the clipboard")
                                .clicked()
                            {
                                ui.ctx().copy_text(self.output.clone());
                                self.set_status(StatusKind::Success, "Output copied to clipboard");
                            }
                            if text_button(ui, pal, "Save As…").clicked() {
                                self.save_output_dialog();
                            }
                            let _ = ui.label(
                                RichText::new(format!(
                                    "{} characters · {:.2} ms",
                                    self.output.chars().count(),
                                    self.render_ms
                                ))
                                .color(pal.faint)
                                .small(),
                            );
                        }
                    }
                });
            });
        ui.add_space(12.0);
    }

    // -- editors ----------------------------------------------------------

    fn editor_area(&mut self, ui: &mut Ui, pal: &Palette) {
        self.toolbar(ui, pal);
        let font = theme::editor_font(self.font_scale);

        Frame::new()
            .fill(pal.editor_bg)
            .stroke(egui::Stroke::new(1.0, pal.border))
            .corner_radius(16.0)
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| match self.tab {
                Tab::Input => {
                    let info = Editor {
                        id: id_input(),
                        text: &mut self.input,
                        lang: Lang::Json,
                        pal,
                        font: &font,
                        wrap: self.wrap,
                        hint: "Paste your JSON model here — its top-level keys become variables.",
                    }
                    .show(ui);
                    self.track_cursor(info.changed, info.line, info.col, info.cursor, info.len);
                }
                Tab::Template => {
                    let info = Editor {
                        id: id_template(),
                        text: &mut self.template,
                        lang: Lang::Liquid,
                        pal,
                        font: &font,
                        wrap: self.wrap,
                        hint: "Write your Liquid template here — e.g. Hello {{ name }}!",
                    }
                    .show(ui);
                    self.track_cursor(info.changed, info.line, info.col, info.cursor, info.len);
                }
                Tab::Output => {
                    if let Some(error) = self.render_error.clone() {
                        self.error_card(ui, pal, &error);
                        ui.add_space(6.0);
                    }
                    let wrap = self.wrap;
                    let mut text: &str = self.output.as_str();
                    let pal2 = pal.clone();
                    let font2 = font.clone();
                    let mut layouter = move |ui: &Ui, string: &dyn TextBuffer, wrap_width: f32| {
                        let mut job = crate::highlight::highlight(
                            string.as_str(),
                            Lang::Plain,
                            &pal2,
                            &font2,
                        );
                        job.wrap.max_width = if wrap { wrap_width } else { f32::INFINITY };
                        ui.fonts_mut(|f| f.layout_job(job))
                    };
                    ui.style_mut().wrap_mode = Some(if wrap {
                        egui::TextWrapMode::Wrap
                    } else {
                        egui::TextWrapMode::Extend
                    });
                    let line_h = ui.fonts_mut(|f| f.row_height(&font))
                        + ui.spacing().extra_text_line_spacing;
                    let avail_h = ui.available_size_before_wrap().y;
                    let rows = (((avail_h - 10.0) / line_h).floor() as usize).max(8);
                    egui::ScrollArea::vertical()
                        .id_salt("output_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let _ = TextEdit::multiline(&mut text)
                                .id(Id::new("editor/output"))
                                .code_editor()
                                .desired_width(f32::INFINITY)
                                .desired_rows(rows)
                                .hint_text("The rendered output appears here.")
                                .frame(Frame::NONE)
                                .layouter(&mut layouter)
                                .show(ui);
                        });
                }
            });
    }

    fn track_cursor(&mut self, changed: bool, line: usize, col: usize, index: usize, len: usize) {
        self.cursor_line = line;
        self.cursor_col = col;
        self.cursor_index = index;
        self.buffer_len = len;
        if changed {
            self.mark_dirty();
        }
    }

    fn error_card(&self, ui: &mut Ui, pal: &Palette, error: &RenderError) {
        Frame::new()
            .fill(pal.error_bg)
            .corner_radius(12.0)
            .inner_margin(egui::Margin::same(16))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("⚠").color(pal.on_error).size(20.0));
                    ui.label(
                        RichText::new(error.stage.label())
                            .strong()
                            .color(pal.on_error),
                    );
                    ui.label(
                        RichText::new(stage_hint(error.stage))
                            .small()
                            .color(pal.on_error),
                    );
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(&error.message)
                        .monospace()
                        .color(pal.on_error),
                );
            });
    }

    // -- status bar -------------------------------------------------------

    fn status_bar(&mut self, ui: &mut Ui, pal: &Palette) {
        Frame::new()
            .fill(pal.panel_alt)
            .corner_radius(16.0)
            .inner_margin(egui::Margin::symmetric(16, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    match &self.status {
                        Some((kind, message)) => {
                            let (glyph, color, chip) = match kind {
                                StatusKind::Info => ("ℹ", pal.dim, pal.panel),
                                StatusKind::Success => ("✓", pal.success, pal.success_bg),
                                StatusKind::Warning => ("⚠", pal.warning, pal.panel),
                                StatusKind::Error => ("✗", pal.error, pal.error_bg),
                            };
                            let message = message.clone();
                            Frame::new()
                                .fill(chip)
                                .corner_radius(6.0)
                                .inner_margin(egui::Margin::symmetric(8, 3))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(glyph).color(color));
                                        ui.label(RichText::new(message).color(color));
                                    });
                                });
                        }
                        None => {
                            ui.label(
                                RichText::new("Ready — edit the JSON input or the template")
                                    .color(pal.faint),
                            );
                        }
                    }

                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        if text_button(ui, pal, "Settings")
                            .on_hover_text("Open rendering settings")
                            .clicked()
                        {
                            self.show_settings = true;
                        }
                        ui.separator();
                        ui.label(
                            RichText::new(format!(
                                "Ln {}, Col {} · {} chars",
                                self.cursor_line, self.cursor_col, self.buffer_len
                            ))
                            .color(pal.dim)
                            .small(),
                        );
                        ui.separator();
                        ui.label(
                            RichText::new(format!("{:.0}% zoom", self.font_scale * 100.0))
                                .color(pal.dim)
                                .small(),
                        );
                    });
                });
            });
    }

    // -- windows ----------------------------------------------------------

    fn windows(&mut self, ctx: &Context, pal: &Palette) {
        let mut open = self.show_settings;
        if open {
            let win = egui::Window::new("Settings")
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_width(620.0)
                .default_height(660.0)
                .min_size(egui::vec2(560.0, 560.0))
                .max_size(egui::vec2(680.0, 760.0))
                .default_pos(center_pos(ctx, 620.0, 660.0))
                .scroll(egui::Vec2b::new(false, true))
                .pivot(egui::Align2::LEFT_TOP);
            win.show(ctx, |ui| self.settings_ui(ui, pal));
        }
        self.show_settings = open;

        let mut open = self.show_reference;
        if open {
            egui::Window::new("Liquid Reference")
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_width(740.0)
                .default_height(640.0)
                .min_size(egui::vec2(660.0, 480.0))
                .max_size(egui::vec2(800.0, 800.0))
                .default_pos(center_pos(ctx, 740.0, 640.0))
                .pivot(egui::Align2::LEFT_TOP)
                .scroll(egui::Vec2b::new(false, true))
                .show(ctx, |ui| crate::help::reference(ui, pal));
        }
        self.show_reference = open;

        let mut open = self.show_shortcuts;
        if open {
            egui::Window::new("Keyboard Shortcuts")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .min_size(egui::vec2(520.0, 320.0))
                .max_size(egui::vec2(600.0, 620.0))
                .default_pos(center_pos(ctx, 560.0, 520.0))
                .pivot(egui::Align2::LEFT_TOP)
                .show(ctx, |ui| crate::help::shortcuts(ui, pal));
        }
        self.show_shortcuts = open;

        let mut open = self.show_about;
        if open {
            egui::Window::new("About LiquidGUI")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .min_size(egui::vec2(420.0, 300.0))
                .max_size(egui::vec2(520.0, 420.0))
                .default_pos(center_pos(ctx, 470.0, 360.0))
                .pivot(egui::Align2::LEFT_TOP)
                .show(ctx, |ui| crate::help::about(ui, pal));
        }
        self.show_about = open;
    }

    fn settings_ui(&mut self, ui: &mut Ui, pal: &Palette) {
        ui.label(RichText::new("Rendering").strong().color(pal.accent));
        ui.add_space(4.0);
        setting_row(
            ui,
            pal,
            &mut self.settings.strict_variables,
            "Strict variables",
            "Fail when a variable cannot be found",
        );
        setting_row(
            ui,
            pal,
            &mut self.settings.strict_filters,
            "Strict filters",
            "Fail when a filter cannot be found",
        );
        setting_row(
            ui,
            pal,
            &mut self.settings.extra_filters,
            "Extra data filters",
            "Enable padleft, xml, format_date_time, coalesce and more",
        );
        setting_row(
            ui,
            pal,
            &mut self.settings.auto_render,
            "Auto-render",
            "Update the output while you type",
        );
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label("Execution step limit");
                ui.label(
                    RichText::new("Use 0 for unlimited steps")
                        .small()
                        .color(pal.dim),
                );
            });
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(egui::DragValue::new(&mut self.settings.max_steps).speed(1000));
            });
        });
        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);

        ui.label(RichText::new("Parser").strong().color(pal.accent));
        ui.add_space(4.0);
        setting_row(
            ui,
            pal,
            &mut self.settings.allow_liquid_tag,
            "Liquid multi-line tags",
            "Allow the {% liquid %} syntax",
        );
        setting_row(
            ui,
            pal,
            &mut self.settings.allow_parentheses,
            "Parenthesized expressions",
            "Allow grouping in Liquid expressions",
        );
        setting_row(
            ui,
            pal,
            &mut self.settings.allow_trailing_question_mark,
            "Trailing question marks",
            "Allow question marks at the end of identifiers",
        );
        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);

        ui.label(RichText::new("Templates").strong().color(pal.accent));
        ui.add_space(4.0);
        ui.label("Include / render root");
        let response = ui.add(
            TextEdit::singleline(&mut self.settings.include_root)
                .font(egui::TextStyle::Monospace)
                .hint_text("Template's folder")
                .desired_width(f32::INFINITY),
        );
        response.on_hover_text("Leave empty to resolve includes from the template's folder");
        if outlined_button(ui, pal, "Use template folder")
            .on_hover_text("Clear the override so the template's own folder is used")
            .clicked()
        {
            self.settings.include_root.clear();
        }
        ui.add_space(12.0);

        ui.horizontal(|ui| {
            if outlined_button(ui, pal, "Reset defaults").clicked() {
                self.settings = Settings::default();
                self.theme_applied = None;
            }
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if filled_button(ui, pal, "Done").clicked() {
                    self.show_settings = false;
                }
            });
        });
    }

    // -- title ------------------------------------------------------------

    fn sync_title(&mut self, ctx: &Context) {
        let name = self
            .template_path
            .as_ref()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
            .unwrap_or_else(|| "untitled.liquid".to_string());
        let dirty = self.template_dirty() || self.input_dirty();
        let title = format!("{name}{} — LiquidGUI", if dirty { " •" } else { "" });
        if self.title_cache != title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title_cache = title;
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.apply_theme(ui.ctx());
        let pal = self.pal();

        self.handle_dropped_files(ui.ctx());
        self.handle_shortcuts(ui);
        self.maybe_render(ui.ctx());

        egui::Panel::top("app_bar").show(ui, |ui| {
            Frame::new()
                .fill(pal.panel)
                .inner_margin(egui::Margin::symmetric(16, 10))
                .show(ui, |ui| self.app_bar(ui, &pal));
        });
        egui::Panel::top("tab_bar").show(ui, |ui| {
            Frame::new()
                .fill(pal.panel)
                .inner_margin(egui::Margin::symmetric(16, 8))
                .show(ui, |ui| self.tab_bar(ui, &pal));
        });
        egui::Panel::bottom("status_bar").show(ui, |ui| {
            Frame::new()
                .fill(pal.panel)
                .inner_margin(egui::Margin::symmetric(16, 10))
                .show(ui, |ui| self.status_bar(ui, &pal));
        });
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(pal.panel)
                    .inner_margin(egui::Margin::symmetric(16, 0)),
            )
            .show(ui, |ui| {
                self.editor_area(ui, &pal);
            });

        self.windows(ui.ctx(), &pal);
        self.handle_dialog(ui.ctx(), &pal);
        self.sync_title(ui.ctx());
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.persisted());
    }
}

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------

const SNIPPETS: &[(&str, &str, usize)] = &[
    ("{{ value }}", "{{  }}", 3),
    ("{{ value | filter }}", "{{  |  }}", 3),
    ("{{- value -}}", "{{-  -}}", 4),
    ("{% if … %} … {% endif %}", "{% if  %}\n\n{% endif %}", 6),
    (
        "{% for item in list %} … {% endfor %}",
        "{% for  in  %}\n\n{% endfor %}",
        7,
    ),
    ("{% assign x = value %}", "{% assign  =  %}", 10),
    (
        "{% comment %} … {% endcomment %}",
        "{% comment %}\n\n{% endcomment %}",
        13,
    ),
    (
        "{% case %} / {% when %}",
        "{% case  %}\n  {% when  %}\n  {% else %}\n{% endcase %}",
        8,
    ),
];

fn filled_button(ui: &mut Ui, pal: &Palette, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(pal.on_accent).strong())
            .fill(pal.accent)
            .stroke(egui::Stroke::NONE)
            .corner_radius(20.0)
            .min_size(egui::vec2(0.0, 40.0)),
    )
}

fn tonal_button(ui: &mut Ui, pal: &Palette, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(pal.on_accent_soft))
            .fill(pal.accent_soft)
            .stroke(egui::Stroke::NONE)
            .corner_radius(20.0)
            .min_size(egui::vec2(0.0, 40.0)),
    )
}

fn outlined_button(ui: &mut Ui, pal: &Palette, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(pal.accent))
            .fill(Color32::TRANSPARENT)
            .stroke(egui::Stroke::new(1.0, pal.border))
            .corner_radius(20.0)
            .min_size(egui::vec2(0.0, 40.0)),
    )
}

fn text_button(ui: &mut Ui, pal: &Palette, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(pal.accent))
            .fill(Color32::TRANSPARENT)
            .stroke(egui::Stroke::NONE)
            .corner_radius(20.0)
            .min_size(egui::vec2(0.0, 40.0)),
    )
}

fn setting_row(ui: &mut Ui, pal: &Palette, value: &mut bool, title: &str, description: &str) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(title);
            ui.label(RichText::new(description).small().color(pal.dim));
        });
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            material_switch(ui, pal, value, title);
        });
    });
    ui.add_space(4.0);
}

/// Material 3 switch: a 52×32 track with a smaller off-state thumb.
fn material_switch(ui: &mut Ui, pal: &Palette, value: &mut bool, label: &str) {
    let (rect, mut response) = ui.allocate_exact_size(egui::vec2(52.0, 32.0), Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    let track = if *value { pal.accent } else { pal.surface_high };
    let thumb = if *value { pal.on_accent } else { pal.faint };
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 16.0, track);
    if !*value {
        painter.rect_stroke(
            rect,
            16.0,
            egui::Stroke::new(2.0, pal.faint),
            egui::StrokeKind::Inside,
        );
    }
    let radius = if *value { 12.0 } else { 8.0 };
    let x = if *value {
        rect.right() - 16.0
    } else {
        rect.left() + 16.0
    };
    painter.circle_filled(egui::pos2(x, rect.center().y), radius, thumb);
    response.on_hover_text(label);
}

fn menu_item(ui: &mut Ui, label: &str, shortcut: &str) -> egui::Response {
    let mut button = egui::Button::new(RichText::new(label))
        .fill(Color32::TRANSPARENT)
        .stroke(egui::Stroke::NONE)
        .corner_radius(12.0);
    if !shortcut.is_empty() {
        button = button.shortcut_text(shortcut);
    }
    ui.add(button)
}

/// Deterministic on-screen position for a floating window of known size.
fn center_pos(ctx: &Context, width: f32, height: f32) -> egui::Pos2 {
    let rect = ctx.content_rect();
    egui::pos2(
        ((rect.width() - width) / 2.0).max(16.0),
        ((rect.height() - height) / 2.0).max(24.0),
    )
}

fn tab_button(
    ui: &mut Ui,
    pal: &Palette,
    glyph: &str,
    title: &str,
    active: bool,
    dirty: bool,
) -> egui::Response {
    let label = if dirty {
        format!("{glyph}  {title} •")
    } else {
        format!("{glyph}  {title}")
    };
    let color = if active { pal.on_accent_soft } else { pal.dim };
    let font = FontId::new(14.5, eframe::egui::FontFamily::Proportional);
    let galley = ui.fonts_mut(|f| {
        f.layout_job(egui::text::LayoutJob::simple(
            label,
            font,
            color,
            f32::INFINITY,
        ))
    });
    let size = galley.rect.size() + egui::vec2(32.0, 20.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let fill = if active {
        pal.accent_soft
    } else if response.hovered() {
        pal.hover
    } else {
        Color32::TRANSPARENT
    };
    let painter = ui.painter();
    painter.rect_filled(rect.shrink(2.0), 20.0, fill);
    if active {
        let bar = egui::Rect::from_center_size(
            egui::pos2(rect.center().x, rect.bottom() - 3.0),
            egui::vec2(32.0, 3.0),
        );
        painter.rect_filled(bar, 2.0, pal.accent);
    }
    painter.galley(
        rect.left_center() + egui::vec2(15.0, -galley.rect.height() / 2.0),
        galley,
        pal.text,
    );
    response
}

fn focus_editor(ctx: &Context, id: Id, cursor: usize) {
    let mut state = TextEditState::load(ctx, id).unwrap_or_default();
    let cursor = CCursor::new(cursor);
    state
        .cursor
        .set_char_range(Some(CCursorRange::two(cursor, cursor)));
    state.store(ctx, id);
    ctx.memory_mut(|m| m.request_focus(id));
}

fn select_all(ctx: &Context, id: Id, text: &str) {
    let mut state = TextEditState::load(ctx, id).unwrap_or_default();
    let end = text.chars().count();
    state
        .cursor
        .set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(end))));
    state.store(ctx, id);
    ctx.memory_mut(|m| m.request_focus(id));
}

fn hash_str(s: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut hasher);
    hasher.finish()
}

fn template_filter() -> FileFilter {
    FileFilter::new("Liquid templates", &["liquid", "html", "txt", "md"])
}

fn json_filter() -> FileFilter {
    FileFilter::new("JSON", &["json"])
}

fn stage_hint(stage: Stage) -> &'static str {
    match stage {
        Stage::Json => "— fix the JSON input tab",
        Stage::Template => "— fix the Template tab",
        Stage::Render => "— the template is valid but rendering failed",
    }
}
