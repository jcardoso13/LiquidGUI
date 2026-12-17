//! LiquidGUI GPUI Workbench — NTT DATA-inspired desktop IDE for Liquid templates.
//!
//! Supports three live workspace layouts (3-pane Pipeline, 2-pane Dual Split,
//! and Focused Tabs), real-time debounced rendering via `fluid-rs`, custom
//! JSON/Liquid+HTML syntax highlighting & code folding, in-app file dialogs,
//! interactive Liquid reference, and persistent session state.

use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui::{
    AnyElement, App, AppContext as _, ClipboardItem, Context, Entity, ExternalPaths, FocusHandle,
    Focusable, FontWeight, InteractiveElement as _, IntoElement, KeyBinding, ParentElement as _,
    Render, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Task,
    WeakEntity, Window, actions, div, linear_color_stop, linear_gradient, px,
    transparent_black,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::{Editor, EditorState, Input, InputEvent, InputState};
use gpui_component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_component::resizable::{h_resizable, resizable_panel};
use gpui_component::switch::Switch;
use gpui_component::{Icon, IconName, Sizable as _, TitleBar, WindowExt as _};
use gpui_kit_assets::IconName as ExtraIcon;
use serde::{Deserialize, Serialize};

use crate::assets::brand_emblem;
use crate::editor::{insert_snippet_in_editor, new_code_editor};
use crate::file_dialog::{DialogKind, FileDialogEvent, FileDialogView};
use crate::help::{
    HelpReferenceView, InsertSnippetEvent, render_about_content, render_shortcuts_content,
};
use crate::highlight::Lang;
use crate::output_format::{
    CsvDelimiter, CsvPrettyStyle, IndentStyle, OutputFormat, OutputPrettyOptions, format_output,
    mode_badge,
};
use crate::persistence::{self, Persisted};
use crate::render::{self, RenderError, Stage, json_summary};
use crate::samples::{SAMPLES, Sample, WELCOME};
use crate::theme::{self, NttPalette};

// ---------------------------------------------------------------------------
// Actions & Keybindings
// ---------------------------------------------------------------------------

actions!(
    liquid_gui,
    [
        NewTemplate,
        OpenTemplate,
        OpenInput,
        SaveTemplate,
        SaveTemplateAs,
        SaveInputAs,
        SaveOutputAs,
        RenderNow,
        FormatJson,
        CopyOutput,
        SelectAllActive,
        ClearActivePane,
        ToggleWrap,
        ToggleAutoRender,
        TogglePrettyPrint,
        ToggleTheme,
        CycleLayout,
        FocusInput,
        FocusTemplate,
        FocusOutput,
        NextTab,
        ZoomIn,
        ZoomOut,
        ZoomReset,
        OpenSettings,
        OpenReference,
        OpenShortcuts,
        OpenAbout,
        QuitApp,
    ]
);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-n", NewTemplate, None),
        KeyBinding::new("ctrl-o", OpenTemplate, None),
        KeyBinding::new("ctrl-shift-o", OpenInput, None),
        KeyBinding::new("ctrl-s", SaveTemplate, None),
        KeyBinding::new("ctrl-shift-s", SaveTemplateAs, None),
        KeyBinding::new("ctrl-enter", RenderNow, None),
        KeyBinding::new("ctrl-space", FormatJson, None),
        KeyBinding::new("ctrl-shift-f", FormatJson, None),
        KeyBinding::new("ctrl-shift-c", CopyOutput, None),
        KeyBinding::new("ctrl-shift-p", TogglePrettyPrint, None),
        KeyBinding::new("ctrl-=", ZoomIn, None),
        KeyBinding::new("ctrl-+", ZoomIn, None),
        KeyBinding::new("ctrl--", ZoomOut, None),
        KeyBinding::new("ctrl-0", ZoomReset, None),
        KeyBinding::new("ctrl-1", FocusInput, None),
        KeyBinding::new("ctrl-2", FocusTemplate, None),
        KeyBinding::new("ctrl-3", FocusOutput, None),
        KeyBinding::new("ctrl-tab", NextTab, None),
        KeyBinding::new("ctrl-shift-l", CycleLayout, None),
        KeyBinding::new("ctrl-shift-t", ToggleTheme, None),
        KeyBinding::new("ctrl-,", OpenSettings, None),
        KeyBinding::new("f1", OpenReference, None),
        KeyBinding::new("ctrl-q", QuitApp, None),
    ]);
}

// ---------------------------------------------------------------------------
// Settings & Workspace Enums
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
    /// Register the extra CloudLiquid `DataFilters` set (padleft, xml, format_date_time, …).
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
            allow_liquid_tag: true,
            allow_parentheses: false,
            allow_trailing_question_mark: false,
            auto_render: true,
            extra_filters: true,
            max_steps: 0,
            include_root: String::new(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Tab {
    Input,
    Template,
    Output,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum LayoutMode {
    /// All three steps visible simultaneously in resizable columns: Input → Template → Output.
    Pipeline,
    /// Left pane toggles between Input JSON & Template; right pane streams live Output.
    Dual,
    /// Classic full-width single-pane tab switcher.
    Tabs,
}

impl LayoutMode {
    pub fn label(self) -> &'static str {
        match self {
            LayoutMode::Pipeline => "Pipeline",
            LayoutMode::Dual => "Dual",
            LayoutMode::Tabs => "Tabs",
        }
    }

    pub fn next(self) -> Self {
        match self {
            LayoutMode::Pipeline => LayoutMode::Dual,
            LayoutMode::Dual => LayoutMode::Tabs,
            LayoutMode::Tabs => LayoutMode::Pipeline,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StatusKind {
    Info,
    Success,
    Warning,
    Error,
}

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

// ---------------------------------------------------------------------------
// Root Workbench Entity
// ---------------------------------------------------------------------------

pub struct LiquidApp {
    focus_handle: FocusHandle,

    // Three GPUI code editors
    input_editor: Entity<EditorState>,
    template_editor: Entity<EditorState>,
    output_editor: Entity<EditorState>,

    // Cached plain text mirrors (kept in sync with editors for fast rendering & persistence)
    input_text: String,
    template_text: String,
    /// Exact raw output returned by the Liquid engine before output pretty-printing.
    raw_output_text: String,
    /// Currently displayed output text (pretty-printed when enabled and valid, else raw).
    output_text: String,

    template_path: Option<PathBuf>,
    input_path: Option<PathBuf>,
    output_path: Option<PathBuf>,
    recent: Vec<PathBuf>,

    settings: Settings,
    output_format: OutputFormat,
    output_pretty: OutputPrettyOptions,
    output_format_warning: Option<String>,
    output_format_detail: Option<String>,
    theme_dark: bool,
    font_scale: f32,
    wrap: bool,
    tab: Tab,
    /// Left-hand tab active in `LayoutMode::Dual` (`Tab::Input` or `Tab::Template`).
    dual_left: Tab,
    layout: LayoutMode,

    // Render state
    render_error: Option<RenderError>,
    render_ms: f32,
    dirty: bool,
    status: Option<(StatusKind, String)>,
    copied_flash: bool,

    // Dirty-file tracking
    template_saved_hash: u64,
    input_saved_hash: u64,

    // Async debounce tasks
    render_task: Option<Task<()>>,
    save_task: Option<Task<()>>,
    copy_flash_task: Option<Task<()>>,

    // Reusable dialog views & subscriptions
    help_ref_view: Option<Entity<HelpReferenceView>>,
    _subs: Vec<Subscription>,
}

impl Focusable for LiquidApp {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl LiquidApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut persisted = persistence::load();
        if persisted.template.trim().is_empty() && persisted.input.trim().is_empty() {
            persisted.template = WELCOME.template.to_string();
            persisted.input = WELCOME.json.to_string();
            persisted.output_format = WELCOME.output_format;
        }
        persisted.font_scale = persisted.font_scale.clamp(0.6, 2.5);

        // Apply saved NTT DATA theme & zoom immediately.
        theme::apply_theme(persisted.theme_dark, persisted.font_scale, cx);

        let input_editor = new_code_editor(
            Lang::Json,
            &persisted.input,
            "Paste your JSON model here — top-level keys become Liquid variables...",
            persisted.wrap,
            false,
            window,
            cx,
        );
        let template_editor = new_code_editor(
            Lang::Liquid,
            &persisted.template,
            "Write your Liquid template here — e.g. Hello {{ name }}!",
            persisted.wrap,
            false,
            window,
            cx,
        );
        let output_editor = new_code_editor(
            persisted.output_format.lang(),
            "",
            "Rendered output appears here automatically...",
            persisted.wrap,
            true,
            window,
            cx,
        );

        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(
            &input_editor,
            window,
            |this, state, ev: &InputEvent, window, cx| match ev {
                InputEvent::Change => {
                    this.input_text = state.read(cx).value().to_string();
                    this.tab = Tab::Input;
                    this.dual_left = Tab::Input;
                    this.on_content_edited(window, cx);
                }
                InputEvent::Focus => {
                    this.tab = Tab::Input;
                    this.dual_left = Tab::Input;
                    cx.notify();
                }
                _ => {}
            },
        ));
        subs.push(cx.subscribe_in(
            &template_editor,
            window,
            |this, state, ev: &InputEvent, window, cx| match ev {
                InputEvent::Change => {
                    this.template_text = state.read(cx).value().to_string();
                    this.tab = Tab::Template;
                    this.dual_left = Tab::Template;
                    this.on_content_edited(window, cx);
                }
                InputEvent::Focus => {
                    this.tab = Tab::Template;
                    this.dual_left = Tab::Template;
                    cx.notify();
                }
                _ => {}
            },
        ));
        subs.push(cx.subscribe_in(
            &output_editor,
            window,
            |this, _state, ev: &InputEvent, _window, cx| {
                if matches!(ev, InputEvent::Focus) {
                    this.tab = Tab::Output;
                    cx.notify();
                }
            },
        ));

        let dual_left = match persisted.tab {
            Tab::Input => Tab::Input,
            _ => Tab::Template,
        };

        let mut app = Self {
            focus_handle: cx.focus_handle(),
            input_editor,
            template_editor,
            output_editor,
            input_text: persisted.input,
            template_text: persisted.template,
            raw_output_text: String::new(),
            output_text: String::new(),
            template_path: persisted.template_path,
            input_path: persisted.input_path,
            output_path: persisted.output_path,
            recent: persisted.recent,
            settings: persisted.settings,
            output_format: persisted.output_format,
            output_pretty: persisted.output_pretty,
            output_format_warning: None,
            output_format_detail: None,
            theme_dark: persisted.theme_dark,
            font_scale: persisted.font_scale,
            wrap: persisted.wrap,
            tab: persisted.tab,
            dual_left,
            layout: persisted.layout,
            render_error: None,
            render_ms: 0.0,
            dirty: true,
            status: None,
            copied_flash: false,
            template_saved_hash: 0,
            input_saved_hash: 0,
            render_task: None,
            save_task: None,
            copy_flash_task: None,
            help_ref_view: None,
            _subs: subs,
        };

        // Open CLI files if passed: `.json` -> Input, anything else -> Template.
        let cli_args: Vec<String> = std::env::args().skip(1).collect();
        for arg in cli_args {
            let path = PathBuf::from(&arg);
            if path.is_file() {
                app.open_dropped_path(path, window, cx);
            }
        }

        app.template_saved_hash = hash_str(&app.template_text);
        app.input_saved_hash = hash_str(&app.input_text);
        app.render_now(window, cx);
        app.sync_window_title(window);
        app
    }

    // -----------------------------------------------------------------------
    // Persistence & Title Sync
    // -----------------------------------------------------------------------

    fn snapshot_persisted(&self) -> Persisted {
        Persisted {
            template: self.template_text.clone(),
            input: self.input_text.clone(),
            template_path: self.template_path.clone(),
            input_path: self.input_path.clone(),
            output_path: self.output_path.clone(),
            recent: self.recent.clone(),
            settings: self.settings.clone(),
            output_format: self.output_format,
            output_pretty: self.output_pretty.clone(),
            theme_dark: self.theme_dark,
            font_scale: self.font_scale,
            wrap: self.wrap,
            tab: self.tab,
            layout: self.layout,
        }
    }

    pub fn persist_now(&self) {
        persistence::save(&self.snapshot_persisted());
    }

    fn schedule_persist(&mut self, cx: &mut Context<Self>) {
        self.save_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(600))
                .await;
            let _ = this.update(cx, |this, _| {
                this.persist_now();
            });
        }));
    }

    fn sync_window_title(&self, window: &mut Window) {
        let name = self
            .template_path
            .as_ref()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
            .unwrap_or_else(|| "untitled.liquid".to_string());
        let dirty = self.template_dirty() || self.input_dirty();
        let title = format!("{name}{} — LiquidGUI", if dirty { " •" } else { "" });
        window.set_window_title(&title);
    }

    // -----------------------------------------------------------------------
    // Core Document Operations & Debounced Rendering
    // -----------------------------------------------------------------------

    fn template_dirty(&self) -> bool {
        hash_str(&self.template_text) != self.template_saved_hash
    }

    fn input_dirty(&self) -> bool {
        hash_str(&self.input_text) != self.input_saved_hash
    }

    fn set_status(&mut self, kind: StatusKind, message: impl Into<String>, cx: &mut Context<Self>) {
        self.status = Some((kind, message.into()));
        cx.notify();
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

    fn default_dir(&self) -> PathBuf {
        self.template_path
            .as_ref()
            .or(self.input_path.as_ref())
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(crate::file_dialog::default_dir)
    }

    fn on_content_edited(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dirty = true;
        self.sync_window_title(window);
        self.schedule_persist(cx);

        if self.settings.auto_render {
            self.render_task = Some(cx.spawn_in(window, async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(120))
                    .await;
                let _ = this.update_in(cx, |this, window, cx| {
                    if this.dirty && this.settings.auto_render {
                        this.render_now(window, cx);
                    }
                });
            }));
        }
        cx.notify();
    }

    fn render_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let outcome = render::render(
            &self.template_text,
            &self.input_text,
            &self.settings,
            self.include_root(),
        );
        self.raw_output_text = outcome.output;
        self.render_error = outcome.error;
        self.render_ms = outcome.elapsed.as_secs_f32() * 1000.0;
        self.dirty = false;

        self.refresh_output_display(false, window, cx);
    }

    fn refresh_output_display(
        &mut self,
        sync_highlighter: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.render_error.is_some() {
            self.output_text = self.raw_output_text.clone();
            self.output_format_warning = None;
            self.output_format_detail = None;
        } else {
            let formatted = format_output(
                &self.raw_output_text,
                self.output_format,
                &self.output_pretty,
            );
            self.output_text = formatted.text;
            self.output_format_warning = formatted.warning;
            self.output_format_detail = formatted.detail;
        }

        let lang = self.output_format.lang();
        let folding = self.output_format.supports_folding();
        let out = self.output_text.clone();
        self.output_editor.update(cx, |state, cx| {
            state.set_readonly(false, cx);
            if sync_highlighter {
                state.set_folding(folding, window, cx);
                state.set_highlighter(lang.as_str(), cx);
            }
            state.set_value(out, window, cx);
            state.set_readonly(true, cx);
        });
        cx.notify();
    }

    fn set_output_format(
        &mut self,
        format: OutputFormat,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.output_format == format {
            return;
        }
        self.output_format = format;
        self.refresh_output_display(true, window, cx);
        self.schedule_persist(cx);
        self.set_status(
            StatusKind::Info,
            format!("Output format: {}", format.label()),
            cx,
        );
    }

    fn update_output_pretty(
        &mut self,
        mutate: impl FnOnce(&mut OutputPrettyOptions),
        status: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        mutate(&mut self.output_pretty);
        self.refresh_output_display(false, window, cx);
        self.schedule_persist(cx);
        if let Some(msg) = status {
            self.set_status(StatusKind::Info, msg, cx);
        }
    }

    fn load_sample(&mut self, sample: &Sample, window: &mut Window, cx: &mut Context<Self>) {
        self.template_text = sample.template.to_string();
        self.input_text = sample.json.to_string();
        self.template_path = None;
        self.input_path = None;
        self.output_path = None;
        let format_changed = self.output_format != sample.output_format;
        self.output_format = sample.output_format;

        let mut enabled_flags = Vec::new();
        if sample.needs_liquid_tag && !self.settings.allow_liquid_tag {
            self.settings.allow_liquid_tag = true;
            enabled_flags.push("{% liquid %}");
        }
        if sample.needs_extra_filters && !self.settings.extra_filters {
            self.settings.extra_filters = true;
            enabled_flags.push("Extra DataFilters");
        }

        let tmpl = self.template_text.clone();
        let inp = self.input_text.clone();
        self.template_editor
            .update(cx, |s, cx| s.set_value(tmpl, window, cx));
        self.input_editor
            .update(cx, |s, cx| s.set_value(inp, window, cx));
        if format_changed {
            let lang = self.output_format.lang();
            let folding = self.output_format.supports_folding();
            self.output_editor.update(cx, |state, cx| {
                state.set_folding(folding, window, cx);
                state.set_highlighter(lang.as_str(), cx);
            });
        }

        self.template_saved_hash = hash_str(&self.template_text);
        self.input_saved_hash = hash_str(&self.input_text);
        self.render_now(window, cx);
        self.sync_window_title(window);
        self.schedule_persist(cx);
        let msg = if enabled_flags.is_empty() {
            format!(
                "Loaded example “{}” ({})",
                sample.name,
                sample.output_format.label()
            )
        } else {
            format!(
                "Loaded example “{}” ({}, enabled {})",
                sample.name,
                sample.output_format.label(),
                enabled_flags.join(" & ")
            )
        };
        self.set_status(StatusKind::Info, msg, cx);
    }

    fn open_template_file(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                self.template_text = text.clone();
                self.template_path = Some(path.clone());
                self.template_saved_hash = hash_str(&self.template_text);
                self.template_editor
                    .update(cx, |s, cx| s.set_value(text, window, cx));
                self.add_recent(path.clone());
                self.render_now(window, cx);
                self.sync_window_title(window);
                self.schedule_persist(cx);
                self.set_status(StatusKind::Success, format!("Opened {}", path.display()), cx);
            }
            Err(e) => self.set_status(
                StatusKind::Error,
                format!("Cannot open {}: {e}", path.display()),
                cx,
            ),
        }
    }

    fn open_input_file(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                self.input_text = text.clone();
                self.input_path = Some(path.clone());
                self.input_saved_hash = hash_str(&self.input_text);
                self.input_editor
                    .update(cx, |s, cx| s.set_value(text, window, cx));
                self.add_recent(path.clone());
                self.render_now(window, cx);
                self.sync_window_title(window);
                self.schedule_persist(cx);
                self.set_status(StatusKind::Success, format!("Opened {}", path.display()), cx);
            }
            Err(e) => self.set_status(
                StatusKind::Error,
                format!("Cannot open {}: {e}", path.display()),
                cx,
            ),
        }
    }

    fn open_dropped_path(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let is_json = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("json"))
            .unwrap_or(false);
        if is_json {
            self.open_input_file(path, window, cx);
        } else {
            self.open_template_file(path, window, cx);
        }
    }

    fn write_file(&mut self, path: &Path, contents: &str, what: &str, cx: &mut Context<Self>) -> bool {
        match std::fs::write(path, contents) {
            Ok(()) => {
                self.add_recent(path.to_path_buf());
                self.schedule_persist(cx);
                self.set_status(
                    StatusKind::Success,
                    format!("Saved {what} to {}", path.display()),
                    cx,
                );
                true
            }
            Err(e) => {
                self.set_status(
                    StatusKind::Error,
                    format!("Cannot save {}: {e}", path.display()),
                    cx,
                );
                false
            }
        }
    }

    fn format_json(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match serde_json::from_str::<serde_json::Value>(&self.input_text) {
            Ok(value) => match serde_json::to_string_pretty(&value) {
                Ok(pretty) => {
                    self.input_text = pretty.clone();
                    self.input_editor
                        .update(cx, |s, cx| s.set_value(pretty, window, cx));
                    self.on_content_edited(window, cx);
                    self.set_status(StatusKind::Success, "JSON formatted", cx);
                }
                Err(e) => self.set_status(StatusKind::Error, format!("Cannot format: {e}"), cx),
            },
            Err(e) => self.set_status(StatusKind::Error, format!("Invalid JSON: {e}"), cx),
        }
    }

    fn copy_output(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.output_text.clone()));
        self.copied_flash = true;
        self.set_status(StatusKind::Success, "Output copied to clipboard", cx);
        self.copy_flash_task = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1600))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.copied_flash = false;
                cx.notify();
            });
        }));
    }

    fn insert_template_snippet(
        &mut self,
        snippet: &str,
        caret: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.layout == LayoutMode::Tabs {
            self.tab = Tab::Template;
        } else if self.layout == LayoutMode::Dual {
            self.dual_left = Tab::Template;
            self.tab = Tab::Template;
        }
        insert_snippet_in_editor(&self.template_editor, snippet, caret, window, cx);
        self.template_text = self.template_editor.read(cx).value().to_string();
        self.on_content_edited(window, cx);
    }

    fn set_wrap(&mut self, wrap: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.wrap = wrap;
        self.input_editor
            .update(cx, |s, cx| s.set_soft_wrap(wrap, window, cx));
        self.template_editor
            .update(cx, |s, cx| s.set_soft_wrap(wrap, window, cx));
        self.output_editor
            .update(cx, |s, cx| s.set_soft_wrap(wrap, window, cx));
        self.schedule_persist(cx);
        cx.notify();
    }

    fn set_theme(&mut self, dark: bool, cx: &mut Context<Self>) {
        if self.theme_dark == dark {
            return;
        }
        self.theme_dark = dark;
        theme::apply_theme(self.theme_dark, self.font_scale, cx);
        if let Some(ref_view) = &self.help_ref_view {
            ref_view.update(cx, |v, cx| v.set_dark(dark, cx));
        }
        self.schedule_persist(cx);
        cx.notify();
    }

    fn set_zoom(&mut self, scale: f32, cx: &mut Context<Self>) {
        let clamped = scale.clamp(0.6, 2.5);
        self.font_scale = (clamped * 10.0).round() / 10.0;
        theme::apply_theme(self.theme_dark, self.font_scale, cx);
        self.schedule_persist(cx);
        cx.notify();
    }

    fn set_layout(&mut self, layout: LayoutMode, cx: &mut Context<Self>) {
        self.layout = layout;
        self.schedule_persist(cx);
        cx.notify();
    }

    fn focus_pane(&mut self, target: Tab, window: &mut Window, cx: &mut Context<Self>) {
        self.tab = target;
        if target != Tab::Output {
            self.dual_left = target;
        }
        if target == Tab::Output && self.dirty {
            self.render_now(window, cx);
        }
        let editor = match target {
            Tab::Input => &self.input_editor,
            Tab::Template => &self.template_editor,
            Tab::Output => &self.output_editor,
        };
        editor.update(cx, |s, cx| s.focus(window, cx));
        cx.notify();
    }

    // -----------------------------------------------------------------------
    // Modals: File Dialog, Settings, Reference, Shortcuts, About
    // -----------------------------------------------------------------------

    fn open_file_dialog(&mut self, kind: DialogKind, window: &mut Window, cx: &mut Context<Self>) {
        let initial_dir = self.default_dir();
        let initial_name = match kind {
            DialogKind::SaveTemplate => self
                .template_path
                .as_ref()
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())),
            DialogKind::SaveInput => self
                .input_path
                .as_ref()
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())),
            DialogKind::SaveOutput => self
                .output_path
                .as_ref()
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                .or_else(|| Some(self.output_format.default_filename().to_string())),
            _ => None,
        };

        let dark = self.theme_dark;
        let view = cx.new(|cx| FileDialogView::new(kind, initial_dir, initial_name, dark, window, cx));

        let sub = cx.subscribe_in(&view, window, |this, _, ev: &FileDialogEvent, window, cx| {
            match ev {
                FileDialogEvent::Cancelled => {
                    window.close_dialog(cx);
                }
                FileDialogEvent::Confirmed { kind, path } => {
                    window.close_dialog(cx);
                    match kind {
                        DialogKind::OpenTemplate => this.open_template_file(path.clone(), window, cx),
                        DialogKind::OpenInput => this.open_input_file(path.clone(), window, cx),
                        DialogKind::SaveTemplate => {
                            let text = this.template_text.clone();
                            if this.write_file(path, &text, "template", cx) {
                                this.template_path = Some(path.clone());
                                this.template_saved_hash = hash_str(&text);
                                this.sync_window_title(window);
                            }
                        }
                        DialogKind::SaveInput => {
                            let text = this.input_text.clone();
                            if this.write_file(path, &text, "JSON input", cx) {
                                this.input_path = Some(path.clone());
                                this.input_saved_hash = hash_str(&text);
                                this.sync_window_title(window);
                            }
                        }
                        DialogKind::SaveOutput => {
                            let text = this.output_text.clone();
                            if this.write_file(path, &text, "rendered output", cx) {
                                this.output_path = Some(path.clone());
                            }
                        }
                    }
                }
            }
        });
        self._subs.push(sub);

        let title = kind.title();
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .title(title)
                .w(px(620.0))
                .centered()
                .overlay_closable(true)
                .keyboard(true)
                .child(view.clone())
        });
    }

    fn open_settings_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let app_weak = cx.entity().downgrade();
        let initial = self.settings.clone();
        let dark = self.theme_dark;
        let view = cx.new(|cx| SettingsDialogView::new(app_weak, initial, dark, window, cx));

        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .title("Liquid Engine & Workbench Settings")
                .w(px(580.0))
                .centered()
                .overlay_closable(true)
                .keyboard(true)
                .child(view.clone())
        });
    }

    fn open_reference_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = self.theme_dark;
        let view = match &self.help_ref_view {
            Some(existing) => {
                existing.update(cx, |v, cx| v.set_dark(dark, cx));
                existing.clone()
            }
            None => {
                let v = cx.new(|cx| HelpReferenceView::new(dark, window, cx));
                let sub = cx.subscribe_in(
                    &v,
                    window,
                    |this, _, ev: &InsertSnippetEvent, window, cx| {
                        window.close_dialog(cx);
                        this.insert_template_snippet(&ev.snippet, ev.caret_offset, window, cx);
                        this.set_status(StatusKind::Info, "Inserted snippet into template", cx);
                    },
                );
                self._subs.push(sub);
                self.help_ref_view = Some(v.clone());
                v
            }
        };

        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .title("Liquid Reference")
                .w(px(720.0))
                .centered()
                .overlay_closable(true)
                .keyboard(true)
                .child(view.clone())
        });
    }

    fn open_shortcuts_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pal = NttPalette::for_mode(self.theme_dark);
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .title("Keyboard Shortcuts")
                .w(px(540.0))
                .centered()
                .overlay_closable(true)
                .keyboard(true)
                .child(render_shortcuts_content(&pal))
        });
    }

    fn open_about_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pal = NttPalette::for_mode(self.theme_dark);
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .title("About LiquidGUI")
                .w(px(480.0))
                .centered()
                .overlay_closable(true)
                .keyboard(true)
                .child(render_about_content(&pal))
        });
    }

    fn save_template_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.template_path.clone() {
            Some(path) => {
                let text = self.template_text.clone();
                if self.write_file(&path, &text, "template", cx) {
                    self.template_saved_hash = hash_str(&text);
                    self.sync_window_title(window);
                }
            }
            None => self.open_file_dialog(DialogKind::SaveTemplate, window, cx),
        }
    }

    // -----------------------------------------------------------------------
    // UI Sections: Brand Bar, TitleBar, Menus, Panes, Status Bar
    // -----------------------------------------------------------------------

    fn render_brand_rule(&self, pal: &NttPalette) -> AnyElement {
        div()
            .w_full()
            .h(px(3.0))
            .flex_shrink_0()
            .bg(linear_gradient(
                90.0,
                linear_color_stop(pal.brand_blue, 0.0),
                linear_color_stop(pal.brand_sky, 0.72),
            ))
            .child(
                // Right-end NTT DATA amber signal accent segment
                div()
                    .w(px(96.0))
                    .h_full()
                    .ml_auto()
                    .bg(linear_gradient(
                        90.0,
                        linear_color_stop(pal.brand_sky, 0.0),
                        linear_color_stop(pal.brand_amber, 1.0),
                    )),
            )
            .into_any_element()
    }

    fn render_title_bar(
        &self,
        pal: &NttPalette,
        compact: bool,
        ultra_compact: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app_weak = cx.entity().downgrade();
        let focus = self.focus_handle.clone();
        let recent = self.recent.clone();
        let wrap = self.wrap;
        let auto_render = self.settings.auto_render;
        let dark = self.theme_dark;
        let layout = self.layout;
        let font_scale = self.font_scale;
        let active_tab = self.tab;

        let doc_name = self
            .template_path
            .as_ref()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "untitled.liquid".to_string());
        let is_dirty = self.template_dirty() || self.input_dirty();

        let render_btn = {
            let b = Button::new("tb-render")
                .primary()
                .small()
                .icon(IconName::Play)
                .tooltip("Render template now (Ctrl+Enter)")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.render_now(window, cx);
                    if this.layout == LayoutMode::Tabs {
                        this.tab = Tab::Output;
                    }
                    this.set_status(StatusKind::Success, "Rendered successfully", cx);
                }));
            if ultra_compact { b } else { b.label("Render") }
        };

        TitleBar::new()
            .h(px(44.0))
            .bg(pal.chrome)
            .border_b_1()
            .border_color(pal.border)
            .on_close_window({
                let w = app_weak.clone();
                move |_, _, cx| {
                    let _ = w.update(cx, |this, _| this.persist_now());
                }
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .min_w_0()
                    .overflow_hidden()
                    .gap(px(if ultra_compact { 6.0 } else { 10.0 }))
                    // Left: Brand identity + dropdown menus
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .min_w_0()
                            .gap(px(if ultra_compact { 4.0 } else { 6.0 }))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(7.0))
                                    .pr(px(2.0))
                                    .flex_shrink_0()
                                    .child(brand_emblem(22.0, pal.brand_blue, pal.brand_amber))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(6.0))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(pal.text)
                                                    .whitespace_nowrap()
                                                    .child("LiquidGUI"),
                                            )
                                            .children((!compact).then(|| {
                                                div()
                                                    .px(px(6.0))
                                                    .py(px(1.0))
                                                    .rounded(px(4.0))
                                                    .bg(pal.accent_soft)
                                                    .text_color(pal.on_accent_soft)
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .child("STUDIO")
                                            })),
                                    ),
                            )
                            // Vertical hairline divider
                            .child(div().w(px(1.0)).h(px(18.0)).flex_shrink_0().bg(pal.border))
                            // File menu
                            .child(self.menu_file_button(app_weak.clone(), focus.clone(), recent))
                            // Edit menu
                            .child(self.menu_edit_button(app_weak.clone(), focus.clone(), active_tab))
                            // View menu
                            .child(self.menu_view_button(
                                app_weak.clone(),
                                focus.clone(),
                                wrap,
                                auto_render,
                                self.output_format,
                                self.output_pretty.enabled,
                                dark,
                                layout,
                                font_scale,
                            ))
                            // Help menu
                            .child(self.menu_help_button(focus.clone()))
                            // Active document pill (shown at generous desktop widths)
                            .children((!compact).then(|| {
                                div()
                                    .ml(px(4.0))
                                    .px(px(8.0))
                                    .py(px(2.0))
                                    .rounded(px(999.0))
                                    .bg(pal.surface_elevated)
                                    .border_1()
                                    .border_color(pal.border)
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_family("monospace")
                                            .text_color(pal.text_secondary)
                                            .whitespace_nowrap()
                                            .child(doc_name),
                                    )
                                    .children(is_dirty.then(|| {
                                        div()
                                            .w(px(6.0))
                                            .h(px(6.0))
                                            .rounded(px(999.0))
                                            .bg(pal.brand_amber)
                                    }))
                            })),
                    )
                    // Right: Layout segmented switcher + Examples + Theme + Settings + Primary Render CTA
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_shrink_0()
                            .gap(px(if ultra_compact { 4.0 } else { 6.0 }))
                            .pr(px(4.0))
                            .child(self.render_layout_switcher(pal, ultra_compact, cx))
                            .children(
                                (!ultra_compact)
                                    .then(|| self.examples_quick_button(app_weak.clone(), compact)),
                            )
                            .child(
                                Button::new("tb-theme")
                                    .ghost()
                                    .small()
                                    .icon(if dark { IconName::Sun } else { IconName::Moon })
                                    .tooltip(if dark {
                                        "Switch to NTT DATA Crisp Architecture (Light)"
                                    } else {
                                        "Switch to NTT DATA Deep Future (Dark)"
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.set_theme(!this.theme_dark, cx);
                                    })),
                            )
                            .child(
                                Button::new("tb-settings")
                                    .ghost()
                                    .small()
                                    .icon(IconName::Settings2)
                                    .tooltip("Engine & Parser Settings (Ctrl+,)")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.open_settings_dialog(window, cx);
                                    })),
                            )
                            .child(render_btn),
                    ),
            )
    }

    fn render_layout_switcher(
        &self,
        pal: &NttPalette,
        icon_only: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let modes = [
            (LayoutMode::Pipeline, ExtraIcon::Columns3, "3-Pane Pipeline (Input → Template → Output)"),
            (LayoutMode::Dual, ExtraIcon::Columns2, "2-Pane Dual Split (Editor → Live Output)"),
            (LayoutMode::Tabs, ExtraIcon::Code, "Focused Single-Pane Tabs"),
        ];

        div()
            .flex()
            .items_center()
            .p(px(2.0))
            .rounded(px(8.0))
            .bg(pal.surface_elevated)
            .border_1()
            .border_color(pal.border)
            .gap(px(2.0))
            .children(modes.into_iter().map(|(mode, icon, tip)| {
                let active = self.layout == mode;
                div()
                    .id(SharedString::from(format!("layout-btn-{}", mode.label())))
                    .px(px(if icon_only { 6.0 } else { 8.0 }))
                    .py(px(3.0))
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .bg(if active {
                        pal.brand_blue
                    } else {
                        transparent_black()
                    })
                    .text_color(if active {
                        pal.on_primary
                    } else {
                        pal.text_secondary
                    })
                    .hover(|s| {
                        s.bg(if active {
                            pal.brand_blue_hover
                        } else {
                            pal.surface_hover
                        })
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_layout(mode, cx);
                    }))
                    .child(Icon::new(icon).xsmall())
                    .children((!icon_only).then(|| {
                        div()
                            .text_xs()
                            .font_weight(if active {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .child(mode.label())
                    }))
                    .tooltip(move |window, cx| {
                        gpui_component::tooltip::Tooltip::new(tip).build(window, cx)
                    })
            }))
            .into_any_element()
    }

    fn examples_quick_button(
        &self,
        app_weak: WeakEntity<Self>,
        compact: bool,
    ) -> impl IntoElement {
        let btn = Button::new("tb-examples")
            .ghost()
            .small()
            .icon(ExtraIcon::Sparkles)
            .tooltip("Load bundled example workspace");
        let btn = if compact {
            btn
        } else {
            btn.label("Examples").dropdown_caret(true)
        };
        btn.dropdown_menu(move |mut menu, _, _| {
            menu = menu.label("Bundled Templates");
            for sample in SAMPLES {
                let w = app_weak.clone();
                let label = format!("{} — {}", sample.name, sample.description);
                menu = menu.item(
                    PopupMenuItem::new(label)
                        .icon(ExtraIcon::FileCode)
                        .on_click(move |_, window, cx| {
                            let _ = w.update(cx, |this, cx| {
                                this.load_sample(sample, window, cx);
                            });
                        }),
                );
            }
            let w = app_weak.clone();
            let welcome_label = format!("{} — {}", WELCOME.name, WELCOME.description);
            menu.separator().item(
                PopupMenuItem::new(welcome_label)
                    .icon(ExtraIcon::Sparkles)
                    .on_click(move |_, window, cx| {
                        let _ = w.update(cx, |this, cx| {
                            this.load_sample(&WELCOME, window, cx);
                        });
                    }),
            )
        })
    }

    fn menu_file_button(
        &self,
        app_weak: WeakEntity<Self>,
        focus: FocusHandle,
        recent: Vec<PathBuf>,
    ) -> impl IntoElement {
        Button::new("menu-file")
            .ghost()
            .small()
            .label("File")
            .dropdown_menu(move |menu, window, cx| {
                let w_samples = app_weak.clone();
                let w_recent = app_weak.clone();
                let recent_clone = recent.clone();

                let mut m = menu
                    .action_context(focus.clone())
                    .menu_with_icon("New Template", ExtraIcon::FilePlus, Box::new(NewTemplate))
                    .menu_with_icon(
                        "Open Template…",
                        IconName::FolderOpen,
                        Box::new(OpenTemplate),
                    )
                    .menu_with_icon(
                        "Open Input JSON…",
                        ExtraIcon::Braces,
                        Box::new(OpenInput),
                    )
                    .separator()
                    .menu_with_icon("Save Template", ExtraIcon::Save, Box::new(SaveTemplate))
                    .menu_with_icon(
                        "Save Template As…",
                        ExtraIcon::Save,
                        Box::new(SaveTemplateAs),
                    )
                    .menu_with_icon(
                        "Save Input JSON…",
                        ExtraIcon::Download,
                        Box::new(SaveInputAs),
                    )
                    .menu_with_icon(
                        "Save Output As…",
                        ExtraIcon::Download,
                        Box::new(SaveOutputAs),
                    )
                    .separator()
                    .submenu_with_icon(
                        Some(Icon::new(ExtraIcon::Sparkles)),
                        "Import Example",
                        window,
                        cx,
                        move |mut sub, _, _| {
                            for sample in SAMPLES {
                                let w = w_samples.clone();
                                let label = format!("{} — {}", sample.name, sample.description);
                                sub = sub.item(
                                    PopupMenuItem::new(label)
                                        .icon(ExtraIcon::FileCode)
                                        .on_click(move |_, window, cx| {
                                            let _ = w.update(cx, |this, cx| {
                                                this.load_sample(sample, window, cx);
                                            });
                                        }),
                                );
                            }
                            let w = w_samples.clone();
                            let welcome_label =
                                format!("{} — {}", WELCOME.name, WELCOME.description);
                            sub.separator().item(
                                PopupMenuItem::new(welcome_label)
                                    .icon(ExtraIcon::Sparkles)
                                    .on_click(move |_, window, cx| {
                                        let _ = w.update(cx, |this, cx| {
                                            this.load_sample(&WELCOME, window, cx);
                                        });
                                    }),
                            )
                        },
                    );

                if recent_clone.is_empty() {
                    m = m.item(
                        PopupMenuItem::new("Recent Files")
                            .icon(IconName::FileText)
                            .disabled(true),
                    );
                } else {
                    m = m.submenu_with_icon(
                        Some(Icon::new(IconName::FileText)),
                        "Recent Files",
                        window,
                        cx,
                        move |mut sub, _, _| {
                            for path in &recent_clone {
                                let label = path
                                    .file_name()
                                    .map(|n| n.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| path.display().to_string());
                                let p = path.clone();
                                let w = w_recent.clone();
                                sub = sub.item(PopupMenuItem::new(label).on_click(
                                    move |_, window, cx| {
                                        let _ = w.update(cx, |this, cx| {
                                            this.open_dropped_path(p.clone(), window, cx);
                                        });
                                    },
                                ));
                            }
                            let w = w_recent.clone();
                            sub.separator().item(
                                PopupMenuItem::new("Clear Recent List")
                                    .icon(IconName::Delete)
                                    .on_click(move |_, _, cx| {
                                        let _ = w.update(cx, |this, cx| {
                                            this.recent.clear();
                                            this.schedule_persist(cx);
                                            cx.notify();
                                        });
                                    }),
                            )
                        },
                    );
                }

                m.separator()
                    .menu_with_icon("Exit", IconName::Close, Box::new(QuitApp))
            })
    }

    fn menu_edit_button(
        &self,
        app_weak: WeakEntity<Self>,
        focus: FocusHandle,
        active_tab: Tab,
    ) -> impl IntoElement {
        let clear_label = match active_tab {
            Tab::Input => "Clear JSON Input",
            Tab::Template => "Clear Liquid Template",
            Tab::Output => "Clear Output",
        };
        Button::new("menu-edit")
            .ghost()
            .small()
            .label("Edit")
            .dropdown_menu(move |menu, window, cx| {
                let w_snip = app_weak.clone();
                menu.action_context(focus.clone())
                    .menu_with_icon("Select All", IconName::Square, Box::new(SelectAllActive))
                    .menu_with_icon(clear_label, IconName::Delete, Box::new(ClearActivePane))
                    .separator()
                    .menu_with_icon(
                        "Format JSON",
                        ExtraIcon::WandSparkles,
                        Box::new(FormatJson),
                    )
                    .separator()
                    .submenu_with_icon(
                        Some(Icon::new(ExtraIcon::Code)),
                        "Insert Liquid Snippet",
                        window,
                        cx,
                        move |mut sub, _, _| {
                            for &(label, snippet, caret) in SNIPPETS {
                                let w = w_snip.clone();
                                sub = sub.item(PopupMenuItem::new(label).on_click(
                                    move |_, window, cx| {
                                        let _ = w.update(cx, |this, cx| {
                                            this.insert_template_snippet(
                                                snippet, caret, window, cx,
                                            );
                                        });
                                    },
                                ));
                            }
                            sub
                        },
                    )
                    .separator()
                    .menu_with_icon(
                        "Copy Output to Clipboard",
                        IconName::Copy,
                        Box::new(CopyOutput),
                    )
            })
    }

    #[allow(clippy::too_many_arguments)]
    fn menu_view_button(
        &self,
        app_weak: WeakEntity<Self>,
        focus: FocusHandle,
        wrap: bool,
        auto_render: bool,
        output_format: OutputFormat,
        pretty_enabled: bool,
        dark: bool,
        layout: LayoutMode,
        font_scale: f32,
    ) -> impl IntoElement {
        Button::new("menu-view")
            .ghost()
            .small()
            .label("View")
            .dropdown_menu(move |menu, window, cx| {
                let w_layout = app_weak.clone();
                let w_format = app_weak.clone();
                let w_theme = app_weak.clone();
                let focus_zoom = focus.clone();
                let zoom_label = format!("Current zoom: {:.0}%", font_scale * 100.0);

                menu.action_context(focus.clone())
                    .submenu_with_icon(
                        Some(Icon::new(ExtraIcon::Columns3)),
                        "Workspace Layout",
                        window,
                        cx,
                        move |sub, _, _| {
                            let w1 = w_layout.clone();
                            let w2 = w_layout.clone();
                            let w3 = w_layout.clone();
                            sub.item(
                                PopupMenuItem::new("Pipeline (3-Pane Split)")
                                    .checked(layout == LayoutMode::Pipeline)
                                    .on_click(move |_, _, cx| {
                                        let _ = w1.update(cx, |this, cx| {
                                            this.set_layout(LayoutMode::Pipeline, cx);
                                        });
                                    }),
                            )
                            .item(
                                PopupMenuItem::new("Dual Split (Editor + Output)")
                                    .checked(layout == LayoutMode::Dual)
                                    .on_click(move |_, _, cx| {
                                        let _ = w2.update(cx, |this, cx| {
                                            this.set_layout(LayoutMode::Dual, cx);
                                        });
                                    }),
                            )
                            .item(
                                PopupMenuItem::new("Focused Tabs (Single Pane)")
                                    .checked(layout == LayoutMode::Tabs)
                                    .on_click(move |_, _, cx| {
                                        let _ = w3.update(cx, |this, cx| {
                                            this.set_layout(LayoutMode::Tabs, cx);
                                        });
                                    }),
                            )
                        },
                    )
                    .submenu_with_icon(
                        Some(Icon::new(ExtraIcon::Code)),
                        "Output Format",
                        window,
                        cx,
                        move |mut sub, _, _| {
                            for fmt in OutputFormat::ALL {
                                let w = w_format.clone();
                                let label = format!("{} — {}", fmt.label(), fmt.description());
                                sub = sub.item(
                                    PopupMenuItem::new(label)
                                        .checked(output_format == fmt)
                                        .on_click(move |_, window, cx| {
                                            let _ = w.update(cx, |this, cx| {
                                                this.set_output_format(fmt, window, cx);
                                            });
                                        }),
                                );
                            }
                            sub
                        },
                    )
                    .menu_with_check(
                        "Pretty-Print Output",
                        pretty_enabled,
                        Box::new(TogglePrettyPrint),
                    )
                    .menu_with_check("Word Wrap", wrap, Box::new(ToggleWrap))
                    .submenu_with_icon(
                        Some(Icon::new(if dark { IconName::Moon } else { IconName::Sun })),
                        "Theme",
                        window,
                        cx,
                        move |sub, _, _| {
                            let w1 = w_theme.clone();
                            let w2 = w_theme.clone();
                            sub.item(
                                PopupMenuItem::new(theme::theme_name(true))
                                    .checked(dark)
                                    .on_click(move |_, _, cx| {
                                        let _ = w1.update(cx, |this, cx| this.set_theme(true, cx));
                                    }),
                            )
                            .item(
                                PopupMenuItem::new(theme::theme_name(false))
                                    .checked(!dark)
                                    .on_click(move |_, _, cx| {
                                        let _ = w2.update(cx, |this, cx| this.set_theme(false, cx));
                                    }),
                            )
                        },
                    )
                    .submenu_with_icon(
                        Some(Icon::new(ExtraIcon::ZoomIn)),
                        "Zoom",
                        window,
                        cx,
                        move |sub, _, _| {
                            sub.action_context(focus_zoom.clone())
                                .menu_with_icon("Increase", ExtraIcon::ZoomIn, Box::new(ZoomIn))
                                .menu_with_icon("Decrease", ExtraIcon::ZoomOut, Box::new(ZoomOut))
                                .menu_with_icon("Reset (100%)", ExtraIcon::RotateCcw, Box::new(ZoomReset))
                                .separator()
                                .label(zoom_label.clone())
                        },
                    )
                    .separator()
                    .menu_with_check(
                        "Auto-render on Edit",
                        auto_render,
                        Box::new(ToggleAutoRender),
                    )
                    .menu_with_icon("Render Now", IconName::Play, Box::new(RenderNow))
                    .separator()
                    .menu_with_icon("Settings…", IconName::Settings2, Box::new(OpenSettings))
            })
    }

    fn menu_help_button(&self, focus: FocusHandle) -> impl IntoElement {
        Button::new("menu-help")
            .ghost()
            .small()
            .label("Help")
            .dropdown_menu(move |menu, _, _| {
                menu.action_context(focus.clone())
                    .menu_with_icon(
                        "Liquid Reference",
                        IconName::BookOpen,
                        Box::new(OpenReference),
                    )
                    .menu_with_icon(
                        "Keyboard Shortcuts",
                        ExtraIcon::Keyboard,
                        Box::new(OpenShortcuts),
                    )
                    .separator()
                    .menu_with_icon("About LiquidGUI", IconName::Info, Box::new(OpenAbout))
            })
    }

    // -----------------------------------------------------------------------
    // Editor Pane Cards
    // -----------------------------------------------------------------------

    fn render_input_pane(
        &self,
        pal: &NttPalette,
        ultra_compact: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let active = self.tab == Tab::Input;
        let dirty = self.input_dirty();
        let file_label = self
            .input_path
            .as_ref()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "data.json".to_string());

        let (summary_color, summary_text) = match json_summary(&self.input_text) {
            Ok(summary) => (pal.success, format!("✓ {summary}")),
            Err(err) => (pal.error, format!("✗ {err}")),
        };

        let meta_bar = div()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .gap(px(8.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(summary_color)
                    .child(summary_text),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_xs()
                    .font_family("monospace")
                    .text_color(pal.text_muted)
                    .child(file_label),
            )
            .into_any_element();

        let fmt_btn = {
            let b = Button::new("pane-in-fmt")
                .ghost()
                .xsmall()
                .icon(ExtraIcon::WandSparkles)
                .tooltip("Pretty-print JSON (Ctrl+Space)")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.format_json(window, cx);
                }));
            if ultra_compact { b } else { b.label("Format") }
        };

        self.pane_shell(
            pal,
            "01",
            "INPUT JSON",
            pal.brand_sky,
            active,
            dirty,
            meta_bar,
            div()
                .flex()
                .items_center()
                .gap(px(2.0))
                .child(fmt_btn)
                .child(
                    Button::new("pane-in-open")
                        .ghost()
                        .xsmall()
                        .icon(IconName::FolderOpen)
                        .tooltip("Open JSON input file (Ctrl+Shift+O)")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_file_dialog(DialogKind::OpenInput, window, cx);
                        })),
                )
                .child(
                    Button::new("pane-in-save")
                        .ghost()
                        .xsmall()
                        .icon(ExtraIcon::Save)
                        .tooltip("Save JSON input as…")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_file_dialog(DialogKind::SaveInput, window, cx);
                        })),
                )
                .into_any_element(),
            Editor::new(&self.input_editor)
                .appearance(false)
                .bordered(false)
                .h_full()
                .w_full()
                .into_any_element(),
        )
    }

    fn render_template_pane(
        &self,
        pal: &NttPalette,
        ultra_compact: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let active = self.tab == Tab::Template;
        let dirty = self.template_dirty();
        let file_label = self
            .template_path
            .as_ref()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "untitled.liquid".to_string());
        let app_weak = cx.entity().downgrade();

        let mut flags: Vec<&'static str> = Vec::new();
        if self.settings.extra_filters {
            flags.push("CloudLiquid");
        }
        if self.settings.strict_variables || self.settings.strict_filters {
            flags.push("Strict");
        }
        let flag_text = if flags.is_empty() {
            "Fluid / Fluid-rs".to_string()
        } else {
            flags.join(" · ")
        };

        let meta_bar = div()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .gap(px(8.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_xs()
                    .font_family("monospace")
                    .text_color(pal.text_secondary)
                    .child(if dirty {
                        format!("{file_label} · modified")
                    } else {
                        file_label
                    }),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .px(px(6.0))
                    .py(px(1.0))
                    .rounded(px(4.0))
                    .bg(pal.accent_soft)
                    .text_color(pal.on_accent_soft)
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .child(flag_text),
            )
            .into_any_element();

        let snip_btn = {
            let b = Button::new("pane-tpl-snips")
                .ghost()
                .xsmall()
                .icon(ExtraIcon::Code)
                .tooltip("Insert Liquid snippet");
            let b = if ultra_compact {
                b
            } else {
                b.label("Snippets").dropdown_caret(true)
            };
            b.dropdown_menu(move |mut menu, _, _| {
                menu = menu.label("Insert Snippet");
                for &(label, snip, caret) in SNIPPETS {
                    let w = app_weak.clone();
                    menu = menu.item(PopupMenuItem::new(label).on_click(
                        move |_, window, cx| {
                            let _ = w.update(cx, |this, cx| {
                                this.insert_template_snippet(snip, caret, window, cx);
                            });
                        },
                    ));
                }
                menu
            })
        };

        self.pane_shell(
            pal,
            "02",
            "LIQUID TEMPLATE",
            pal.brand_blue,
            active,
            dirty,
            meta_bar,
            div()
                .flex()
                .items_center()
                .gap(px(2.0))
                .children((!ultra_compact).then(|| {
                    Button::new("pane-tpl-out")
                        .ghost()
                        .xsmall()
                        .label("{{ }}")
                        .tooltip("Insert Liquid output expression")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.insert_template_snippet("{{  }}", 3, window, cx);
                        }))
                }))
                .child(snip_btn)
                .child(
                    Button::new("pane-tpl-open")
                        .ghost()
                        .xsmall()
                        .icon(IconName::FolderOpen)
                        .tooltip("Open Liquid template (Ctrl+O)")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_file_dialog(DialogKind::OpenTemplate, window, cx);
                        })),
                )
                .child(
                    Button::new("pane-tpl-save")
                        .ghost()
                        .xsmall()
                        .icon(ExtraIcon::Save)
                        .tooltip("Save Liquid template (Ctrl+S)")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.save_template_action(window, cx);
                        })),
                )
                .into_any_element(),
            Editor::new(&self.template_editor)
                .appearance(false)
                .bordered(false)
                .h_full()
                .w_full()
                .into_any_element(),
        )
    }

    fn render_output_pane(
        &self,
        pal: &NttPalette,
        ultra_compact: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let active = self.tab == Tab::Output;
        let has_err = self.render_error.is_some();
        let has_fmt_warn = !has_err && self.output_format_warning.is_some();
        let accent = if has_err {
            pal.error
        } else {
            pal.brand_amber
        };

        let line_count = self.output_text.lines().count();
        let badge_text = mode_badge(self.output_format, &self.output_pretty);
        let badge_chip = div()
            .flex_shrink_0()
            .px(px(6.0))
            .py(px(1.0))
            .rounded(px(4.0))
            .font_family("monospace")
            .text_xs()
            .bg(if self.output_pretty.enabled {
                pal.accent_soft
            } else {
                pal.surface
            })
            .text_color(if self.output_pretty.enabled {
                pal.on_accent_soft
            } else {
                pal.text_muted
            })
            .child(badge_text);

        let meta_bar = match &self.render_error {
            Some(err) => div()
                .flex()
                .items_center()
                .justify_between()
                .w_full()
                .gap(px(8.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.error)
                        .child(format!("⚠ {}", err.stage.label())),
                )
                .child(badge_chip)
                .into_any_element(),
            None => {
                let mut metrics = format!(
                    "✓ {:.2} ms · {} · {} ln",
                    self.render_ms,
                    format_bytes(self.output_text.len()),
                    line_count,
                );
                if let Some(detail) = &self.output_format_detail {
                    metrics.push_str(&format!(" · {detail}"));
                }
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_xs()
                            .font_family("monospace")
                            .text_color(if has_fmt_warn {
                                pal.brand_amber_ink
                            } else {
                                pal.brand_sky
                            })
                            .child(metrics),
                    )
                    .child(badge_chip)
                    .into_any_element()
            }
        };

        let app_weak = cx.entity().downgrade();
        let cur_format = self.output_format;
        let cur_pretty = self.output_pretty.clone();

        let format_btn = {
            let w_fmt = app_weak.clone();
            Button::new("pane-out-format")
                .outline()
                .xsmall()
                .label(cur_format.label())
                .dropdown_caret(true)
                .tooltip("Output format (TXT / CSV / JSON / XML)")
                .dropdown_menu(move |mut menu, _, _| {
                    menu = menu.label("Output Format");
                    for fmt in OutputFormat::ALL {
                        let w = w_fmt.clone();
                        let label = format!("{} — {}", fmt.label(), fmt.description());
                        menu = menu.item(
                            PopupMenuItem::new(label)
                                .checked(cur_format == fmt)
                                .on_click(move |_, window, cx| {
                                    let _ = w.update(cx, |this, cx| {
                                        this.set_output_format(fmt, window, cx);
                                    });
                                }),
                        );
                    }
                    menu
                })
        };

        let pretty_enabled = cur_pretty.enabled;
        let pretty_toggle = div()
            .id("pane-out-pretty")
            .h(px(22.0))
            .px(px(7.0))
            .rounded(px(6.0))
            .cursor_pointer()
            .flex()
            .items_center()
            .gap(px(4.0))
            .bg(if pretty_enabled {
                pal.accent_soft
            } else {
                pal.surface
            })
            .border_1()
            .border_color(if pretty_enabled {
                pal.brand_blue
            } else {
                pal.border
            })
            .text_color(if pretty_enabled {
                pal.on_accent_soft
            } else {
                pal.text_secondary
            })
            .hover(|s| {
                s.bg(if pretty_enabled {
                    pal.accent_soft
                } else {
                    pal.surface_hover
                })
                .border_color(pal.brand_blue)
            })
            .on_click(cx.listener(|this, _, window, cx| {
                let next = !this.output_pretty.enabled;
                let msg = format!(
                    "{} pretty-print {}",
                    this.output_format.label(),
                    if next { "enabled" } else { "disabled (raw)" }
                );
                this.update_output_pretty(|o| o.enabled = next, Some(msg), window, cx);
            }))
            .child(Icon::new(ExtraIcon::WandSparkles).xsmall())
            .children((!ultra_compact).then(|| {
                div()
                    .text_xs()
                    .font_weight(if pretty_enabled {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .child("Pretty")
            }))
            .tooltip(move |window, cx| {
                let tip = format!(
                    "{} pretty-print for {} (Ctrl+Shift+P)",
                    if pretty_enabled { "Disable" } else { "Enable" },
                    cur_format.label()
                );
                gpui_component::tooltip::Tooltip::new(tip).build(window, cx)
            });

        let pretty_opts_btn = {
            let w_opts = app_weak.clone();
            let opts = cur_pretty;
            Button::new("pane-out-pretty-opts")
                .ghost()
                .xsmall()
                .icon(ExtraIcon::SlidersHorizontal)
                .tooltip("Pretty-print options")
                .dropdown_menu(move |mut menu, window, cx| {
                    let w_en = w_opts.clone();
                    let next_en = !opts.enabled;
                    menu = menu
                        .label("Pretty-Print Options")
                        .item(
                            PopupMenuItem::new("Enable Pretty-Print")
                                .checked(opts.enabled)
                                .on_click(move |_, window, cx| {
                                    let _ = w_en.update(cx, |this, cx| {
                                        this.update_output_pretty(
                                            |o| o.enabled = next_en,
                                            Some(format!(
                                                "Pretty-print {}",
                                                if next_en { "enabled" } else { "disabled" }
                                            )),
                                            window,
                                            cx,
                                        );
                                    });
                                }),
                        )
                        .separator()
                        .label("Indentation (JSON / XML)");

                    for indent in IndentStyle::ALL {
                        let w = w_opts.clone();
                        menu = menu.item(
                            PopupMenuItem::new(indent.label())
                                .checked(opts.indent == indent)
                                .on_click(move |_, window, cx| {
                                    let _ = w.update(cx, |this, cx| {
                                        this.update_output_pretty(
                                            |o| {
                                                o.indent = indent;
                                                o.enabled = true;
                                            },
                                            Some(format!("Indent: {}", indent.label())),
                                            window,
                                            cx,
                                        );
                                    });
                                }),
                        );
                    }

                    let w_sort = w_opts.clone();
                    let next_sort = !opts.json_sort_keys;
                    let w_xml = w_opts.clone();
                    let next_xml = !opts.xml_self_close_empty;
                    menu = menu
                        .separator()
                        .label("JSON Options")
                        .item(
                            PopupMenuItem::new("Sort object keys (A–Z)")
                                .checked(opts.json_sort_keys)
                                .on_click(move |_, window, cx| {
                                    let _ = w_sort.update(cx, |this, cx| {
                                        this.update_output_pretty(
                                            |o| {
                                                o.json_sort_keys = next_sort;
                                                o.enabled = true;
                                            },
                                            Some(format!(
                                                "JSON key sorting {}",
                                                if next_sort { "on" } else { "off" }
                                            )),
                                            window,
                                            cx,
                                        );
                                    });
                                }),
                        )
                        .separator()
                        .label("XML Options")
                        .item(
                            PopupMenuItem::new("Self-close empty tags (<tag/>)")
                                .checked(opts.xml_self_close_empty)
                                .on_click(move |_, window, cx| {
                                    let _ = w_xml.update(cx, |this, cx| {
                                        this.update_output_pretty(
                                            |o| {
                                                o.xml_self_close_empty = next_xml;
                                                o.enabled = true;
                                            },
                                            Some(format!(
                                                "XML self-close empty tags {}",
                                                if next_xml { "on" } else { "off" }
                                            )),
                                            window,
                                            cx,
                                        );
                                    });
                                }),
                        )
                        .separator()
                        .label("CSV Options");

                    for style in CsvPrettyStyle::ALL {
                        let w = w_opts.clone();
                        menu = menu.item(
                            PopupMenuItem::new(style.label())
                                .checked(opts.csv_style == style)
                                .on_click(move |_, window, cx| {
                                    let _ = w.update(cx, |this, cx| {
                                        this.update_output_pretty(
                                            |o| {
                                                o.csv_style = style;
                                                o.enabled = true;
                                            },
                                            Some(format!("CSV style: {}", style.label())),
                                            window,
                                            cx,
                                        );
                                    });
                                }),
                        );
                    }

                    let w_delim = w_opts.clone();
                    let cur_delim = opts.csv_delimiter;
                    menu = menu.submenu("CSV Delimiter", window, cx, move |mut sub, _, _| {
                        for delim in CsvDelimiter::ALL {
                            let w = w_delim.clone();
                            sub = sub.item(
                                PopupMenuItem::new(delim.label())
                                    .checked(cur_delim == delim)
                                    .on_click(move |_, window, cx| {
                                        let _ = w.update(cx, |this, cx| {
                                            this.update_output_pretty(
                                                |o| o.csv_delimiter = delim,
                                                Some(format!("CSV delimiter: {}", delim.label())),
                                                window,
                                                cx,
                                            );
                                        });
                                    }),
                            );
                        }
                        sub
                    });

                    let w_txt = w_opts.clone();
                    let next_txt = !opts.txt_collapse_blank_lines;
                    menu.separator()
                        .label("TXT Options")
                        .item(
                            PopupMenuItem::new("Collapse consecutive blank lines")
                                .checked(opts.txt_collapse_blank_lines)
                                .on_click(move |_, window, cx| {
                                    let _ = w_txt.update(cx, |this, cx| {
                                        this.update_output_pretty(
                                            |o| {
                                                o.txt_collapse_blank_lines = next_txt;
                                                o.enabled = true;
                                            },
                                            Some(format!(
                                                "TXT blank-line collapse {}",
                                                if next_txt { "on" } else { "off" }
                                            )),
                                            window,
                                            cx,
                                        );
                                    });
                                }),
                        )
                })
        };

        let copy_btn = {
            let b = Button::new("pane-out-copy")
                .ghost()
                .xsmall()
                .icon(if self.copied_flash {
                    IconName::Check
                } else {
                    IconName::Copy
                })
                .tooltip("Copy rendered output (Ctrl+Shift+C)")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.copy_output(window, cx);
                }));
            if ultra_compact {
                b
            } else {
                b.label(if self.copied_flash { "Copied" } else { "Copy" })
            }
        };

        let body = div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .children(
                self.render_error
                    .as_ref()
                    .map(|err| self.render_error_banner(pal, err)),
            )
            .children(
                (!has_err)
                    .then_some(self.output_format_warning.as_ref())
                    .flatten()
                    .map(|warn| self.render_format_warning_banner(pal, warn, cx)),
            )
            .child(
                div().flex_1().min_h_0().w_full().child(
                    Editor::new(&self.output_editor)
                        .readonly(true)
                        .appearance(false)
                        .bordered(false)
                        .h_full()
                        .w_full(),
                ),
            )
            .into_any_element();

        self.pane_shell(
            pal,
            "03",
            "RENDERED OUTPUT",
            accent,
            active,
            false,
            meta_bar,
            div()
                .flex()
                .items_center()
                .gap(px(3.0))
                .child(format_btn)
                .child(pretty_toggle)
                .child(pretty_opts_btn)
                .child(copy_btn)
                .child(
                    Button::new("pane-out-save")
                        .ghost()
                        .xsmall()
                        .icon(ExtraIcon::Download)
                        .tooltip("Save rendered output as…")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_file_dialog(DialogKind::SaveOutput, window, cx);
                        })),
                )
                .into_any_element(),
            body,
        )
    }

    fn render_format_warning_banner(
        &self,
        pal: &NttPalette,
        warning: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex_shrink_0()
            .px(px(10.0))
            .py(px(6.0))
            .bg(pal.warning_bg)
            .border_b_1()
            .border_color(pal.border)
            .border_l(px(3.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        Icon::new(IconName::TriangleAlert)
                            .xsmall()
                            .text_color(pal.brand_amber_ink),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(pal.brand_amber_ink)
                            .child(warning.to_string()),
                    ),
            )
            .children((self.output_format != OutputFormat::Txt).then(|| {
                Button::new("fmt-warn-txt")
                    .ghost()
                    .xsmall()
                    .label("Use TXT")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.set_output_format(OutputFormat::Txt, window, cx);
                    }))
            }))
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn pane_shell(
        &self,
        pal: &NttPalette,
        step: &'static str,
        title: &'static str,
        accent: gpui::Hsla,
        active: bool,
        dirty: bool,
        meta_bar: AnyElement,
        actions: AnyElement,
        content: AnyElement,
    ) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .min_w_0()
            .min_h_0()
            .rounded(px(10.0))
            .bg(pal.editor_bg)
            .border_1()
            .border_color(if active { accent } else { pal.border })
            .overflow_hidden()
            // Top thin active accent line
            .child(
                div()
                    .w_full()
                    .h(px(2.0))
                    .flex_shrink_0()
                    .bg(if active { accent } else { transparent_black() }),
            )
            // Pane header strip
            .child(
                div()
                    .h(px(36.0))
                    .flex_shrink_0()
                    .px(px(10.0))
                    .bg(pal.surface)
                    .border_b_1()
                    .border_color(pal.border.opacity(0.55))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(6.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.0))
                            .min_w_0()
                            .overflow_hidden()
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .px(px(5.0))
                                    .py(px(1.0))
                                    .rounded(px(4.0))
                                    .bg(accent.opacity(0.18))
                                    .text_color(accent)
                                    .font_family("monospace")
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .child(step),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(pal.text)
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .child(title),
                            )
                            .children(dirty.then(|| {
                                div()
                                    .w(px(6.0))
                                    .h(px(6.0))
                                    .flex_shrink_0()
                                    .rounded(px(999.0))
                                    .bg(pal.brand_amber)
                            })),
                    )
                    .child(div().flex_shrink_0().child(actions)),
            )
            // Telemetry metadata sub-bar
            .child(
                div()
                    .h(px(26.0))
                    .flex_shrink_0()
                    .px(px(10.0))
                    .bg(pal.surface_elevated)
                    .border_b_1()
                    .border_color(pal.border)
                    .flex()
                    .items_center()
                    .child(meta_bar),
            )
            // Editor body
            .child(div().flex_1().min_h_0().w_full().child(content))
            .into_any_element()
    }

    fn render_error_banner(&self, pal: &NttPalette, err: &RenderError) -> AnyElement {
        div()
            .flex_shrink_0()
            .m(px(10.0))
            .p(px(12.0))
            .rounded(px(8.0))
            .bg(pal.error_bg)
            .border_1()
            .border_color(pal.error_border)
            .flex()
            .flex_col()
            .gap(px(5.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        Icon::new(IconName::TriangleAlert)
                            .small()
                            .text_color(pal.error),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(pal.on_error)
                            .child(err.stage.label()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(pal.on_error.opacity(0.8))
                            .child(stage_hint(err.stage)),
                    ),
            )
            .child(
                div()
                    .font_family("monospace")
                    .text_xs()
                    .text_color(pal.on_error)
                    .child(err.message.clone()),
            )
            .into_any_element()
    }

    // -----------------------------------------------------------------------
    // Workspace Layouts
    // -----------------------------------------------------------------------

    fn render_workspace(
        &self,
        pal: &NttPalette,
        ultra_compact: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match self.layout {
            LayoutMode::Pipeline => div()
                .flex_1()
                .min_h_0()
                .w_full()
                .p(px(10.0))
                .child(
                    h_resizable("pipeline-split")
                        .child(
                            resizable_panel()
                                .size_range(px(160.0)..px(1800.0))
                                .child(
                                    div()
                                        .size_full()
                                        .pr(px(4.0))
                                        .child(self.render_input_pane(pal, ultra_compact, cx)),
                                ),
                        )
                        .child(
                            resizable_panel()
                                .size_range(px(180.0)..px(1800.0))
                                .child(
                                    div()
                                        .size_full()
                                        .px(px(4.0))
                                        .child(self.render_template_pane(pal, ultra_compact, cx)),
                                ),
                        )
                        .child(
                            resizable_panel()
                                .size_range(px(160.0)..px(1800.0))
                                .child(
                                    div()
                                        .size_full()
                                        .pl(px(4.0))
                                        .child(self.render_output_pane(pal, ultra_compact, cx)),
                                ),
                        ),
                )
                .into_any_element(),

            LayoutMode::Dual => {
                let left_is_input = self.dual_left == Tab::Input;
                let left_tabs = div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .pb(px(8.0))
                    .child(self.tab_pill(
                        pal,
                        "dual-tab-in",
                        "01",
                        "Input JSON",
                        left_is_input,
                        self.input_dirty(),
                        cx.listener(|this, _, window, cx| {
                            this.focus_pane(Tab::Input, window, cx);
                        }),
                    ))
                    .child(self.tab_pill(
                        pal,
                        "dual-tab-tpl",
                        "02",
                        "Liquid Template",
                        !left_is_input,
                        self.template_dirty(),
                        cx.listener(|this, _, window, cx| {
                            this.focus_pane(Tab::Template, window, cx);
                        }),
                    ));

                let left_pane = div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .pr(px(5.0))
                    .child(left_tabs)
                    .child(div().flex_1().min_h_0().child(if left_is_input {
                        self.render_input_pane(pal, false, cx)
                    } else {
                        self.render_template_pane(pal, false, cx)
                    }));

                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .p(px(10.0))
                    .child(
                        h_resizable("dual-split")
                            .child(
                                resizable_panel()
                                    .size_range(px(200.0)..px(1800.0))
                                    .child(left_pane),
                            )
                            .child(
                                resizable_panel()
                                    .size_range(px(200.0)..px(1800.0))
                                    .child(
                                        div()
                                            .size_full()
                                            .pl(px(5.0))
                                            .child(self.render_output_pane(pal, false, cx)),
                                    ),
                            ),
                    )
                    .into_any_element()
            }

            LayoutMode::Tabs => {
                let tab_strip = div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(12.0))
                    .pt(px(10.0))
                    .pb(px(4.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(self.tab_pill(
                                pal,
                                "tab-in",
                                "01",
                                "Input JSON",
                                self.tab == Tab::Input,
                                self.input_dirty(),
                                cx.listener(|this, _, window, cx| {
                                    this.focus_pane(Tab::Input, window, cx);
                                }),
                            ))
                            .child(self.tab_pill(
                                pal,
                                "tab-tpl",
                                "02",
                                "Liquid Template",
                                self.tab == Tab::Template,
                                self.template_dirty(),
                                cx.listener(|this, _, window, cx| {
                                    this.focus_pane(Tab::Template, window, cx);
                                }),
                            ))
                            .child(self.tab_pill(
                                pal,
                                "tab-out",
                                "03",
                                "Rendered Output",
                                self.tab == Tab::Output,
                                false,
                                cx.listener(|this, _, window, cx| {
                                    this.focus_pane(Tab::Output, window, cx);
                                }),
                            )),
                    );

                let active_card = match self.tab {
                    Tab::Input => self.render_input_pane(pal, false, cx),
                    Tab::Template => self.render_template_pane(pal, false, cx),
                    Tab::Output => self.render_output_pane(pal, false, cx),
                };

                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .child(tab_strip)
                    .child(div().flex_1().min_h_0().p(px(10.0)).child(active_card))
                    .into_any_element()
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn tab_pill(
        &self,
        pal: &NttPalette,
        id: &'static str,
        step: &'static str,
        label: &'static str,
        active: bool,
        dirty: bool,
        on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> AnyElement {
        div()
            .id(id)
            .px(px(12.0))
            .py(px(6.0))
            .rounded(px(8.0))
            .cursor_pointer()
            .flex()
            .items_center()
            .gap(px(7.0))
            .bg(if active {
                pal.accent_soft
            } else {
                pal.surface
            })
            .border_1()
            .border_color(if active { pal.brand_blue } else { pal.border })
            .hover(|s| {
                s.bg(if active {
                    pal.accent_soft
                } else {
                    pal.surface_hover
                })
            })
            .on_click(on_click)
            .child(
                div()
                    .font_family("monospace")
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .text_color(if active {
                        pal.brand_sky
                    } else {
                        pal.text_muted
                    })
                    .child(step),
            )
            .child(
                div()
                    .text_xs()
                    .font_weight(if active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(if active {
                        pal.on_accent_soft
                    } else {
                        pal.text_secondary
                    })
                    .child(label),
            )
            .children(dirty.then(|| {
                div()
                    .w(px(6.0))
                    .h(px(6.0))
                    .rounded(px(999.0))
                    .bg(pal.brand_amber)
            }))
            .into_any_element()
    }

    // -----------------------------------------------------------------------
    // Status Bar
    // -----------------------------------------------------------------------

    fn render_status_bar(
        &self,
        pal: &NttPalette,
        compact: bool,
        ultra_compact: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let active_editor = match self.tab {
            Tab::Input => &self.input_editor,
            Tab::Template => &self.template_editor,
            Tab::Output => &self.output_editor,
        };
        let (line, col, chars) = {
            let st = active_editor.read(cx);
            let pos = st.cursor_position();
            let count = st.text().len_chars();
            (pos.line + 1, pos.character + 1, count)
        };

        let ready_text = if ultra_compact {
            "Ready · drop .json / .liquid"
        } else {
            "Ready — drop .json or .liquid files anywhere on the window"
        };

        let status_chip = match &self.status {
            Some((kind, msg)) => {
                let (icon, fg, bg) = match kind {
                    StatusKind::Info => (IconName::Info, pal.brand_sky, pal.info_bg),
                    StatusKind::Success => (IconName::CircleCheck, pal.success, pal.success_bg),
                    StatusKind::Warning => {
                        (IconName::TriangleAlert, pal.brand_amber_ink, pal.warning_bg)
                    }
                    StatusKind::Error => (IconName::CircleAlert, pal.error, pal.error_bg),
                };
                div()
                    .px(px(8.0))
                    .py(px(2.0))
                    .rounded(px(6.0))
                    .bg(bg)
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .overflow_hidden()
                    .child(Icon::new(icon).xsmall().text_color(fg))
                    .child(
                        div()
                            .text_xs()
                            .text_color(fg)
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .child(msg.clone()),
                    )
            }
            None => div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .min_w_0()
                .overflow_hidden()
                .child(
                    div()
                        .w(px(6.0))
                        .h(px(6.0))
                        .flex_shrink_0()
                        .rounded(px(999.0))
                        .bg(if self.render_error.is_some() {
                            pal.error
                        } else {
                            pal.success
                        }),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(pal.text_muted)
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(ready_text),
                ),
        };

        let inc_root = self
            .include_root()
            .map(|p| {
                p.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| p.display().to_string())
            })
            .unwrap_or_else(|| "template folder".to_string());

        div()
            .h(px(30.0))
            .flex_shrink_0()
            .px(px(12.0))
            .bg(pal.chrome)
            .border_t_1()
            .border_color(pal.border)
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            // Left telemetry
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_1()
                    .gap(px(10.0))
                    .min_w_0()
                    .overflow_hidden()
                    .child(status_chip)
                    .children((!compact).then(|| {
                        div()
                            .flex_shrink_0()
                            .text_xs()
                            .text_color(pal.text_muted)
                            .whitespace_nowrap()
                            .child(format!("Includes: {inc_root}"))
                    })),
            )
            // Right telemetry & quick toggles
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(if ultra_compact { 7.0 } else { 10.0 }))
                    .flex_shrink_0()
                    // Auto-render clickable pill
                    .child(
                        div()
                            .id("sb-auto-render")
                            .px(px(7.0))
                            .py(px(1.0))
                            .rounded(px(4.0))
                            .cursor_pointer()
                            .bg(if self.settings.auto_render {
                                pal.success_bg
                            } else {
                                pal.surface_elevated
                            })
                            .text_color(if self.settings.auto_render {
                                pal.success
                            } else {
                                pal.text_muted
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.settings.auto_render = !this.settings.auto_render;
                                if this.settings.auto_render && this.dirty {
                                    this.render_now(window, cx);
                                }
                                this.schedule_persist(cx);
                                cx.notify();
                            }))
                            .child(if self.settings.auto_render {
                                "● Live Render"
                            } else {
                                "○ Manual"
                            }),
                    )
                    // Word wrap clickable toggle
                    .child(
                        div()
                            .id("sb-wrap")
                            .text_xs()
                            .cursor_pointer()
                            .text_color(if self.wrap {
                                pal.brand_sky
                            } else {
                                pal.text_muted
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.set_wrap(!this.wrap, window, cx);
                            }))
                            .child(if self.wrap { "Wrap: On" } else { "Wrap: Off" }),
                    )
                    .child(div().w(px(1.0)).h(px(12.0)).bg(pal.border))
                    // Cursor position
                    .child(
                        div()
                            .font_family("monospace")
                            .text_xs()
                            .text_color(pal.text_secondary)
                            .child(if ultra_compact {
                                format!("Ln {line}, Col {col}")
                            } else {
                                format!("Ln {line}, Col {col} · {chars} chars")
                            }),
                    )
                    .child(div().w(px(1.0)).h(px(12.0)).bg(pal.border))
                    // Zoom reset clickable
                    .child(
                        div()
                            .id("sb-zoom")
                            .font_family("monospace")
                            .text_xs()
                            .cursor_pointer()
                            .text_color(pal.text_secondary)
                            .hover(|s| s.text_color(pal.brand_sky))
                            .on_click(cx.listener(|this, _, _, cx| this.set_zoom(1.0, cx)))
                            .child(format!("{:.0}%", self.font_scale * 100.0)),
                    ),
            )
            .into_any_element()
    }
}

impl Render for LiquidApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = NttPalette::for_mode(self.theme_dark);
        let viewport_w = window.viewport_size().width;
        let compact = viewport_w < px(1140.0);
        let ultra_compact = viewport_w < px(860.0);

        div()
            .id("liquid-gui-root")
            .track_focus(&self.focus_handle)
            .key_context("LiquidGui")
            .size_full()
            .flex()
            .flex_col()
            .bg(pal.canvas)
            .text_color(pal.text)
            // Drag & drop `.json` / `.liquid` files onto window
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                for p in paths.paths() {
                    if p.is_file() {
                        this.open_dropped_path(p.clone(), window, cx);
                    }
                }
            }))
            // Action handlers
            .on_action(cx.listener(|this, _: &NewTemplate, window, cx| {
                this.template_text.clear();
                this.template_path = None;
                this.output_path = None;
                this.template_editor
                    .update(cx, |s, cx| s.set_value("", window, cx));
                this.on_content_edited(window, cx);
                this.set_status(StatusKind::Info, "New blank template", cx);
            }))
            .on_action(cx.listener(|this, _: &OpenTemplate, window, cx| {
                this.open_file_dialog(DialogKind::OpenTemplate, window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenInput, window, cx| {
                this.open_file_dialog(DialogKind::OpenInput, window, cx);
            }))
            .on_action(cx.listener(|this, _: &SaveTemplate, window, cx| {
                this.save_template_action(window, cx);
            }))
            .on_action(cx.listener(|this, _: &SaveTemplateAs, window, cx| {
                this.open_file_dialog(DialogKind::SaveTemplate, window, cx);
            }))
            .on_action(cx.listener(|this, _: &SaveInputAs, window, cx| {
                this.open_file_dialog(DialogKind::SaveInput, window, cx);
            }))
            .on_action(cx.listener(|this, _: &SaveOutputAs, window, cx| {
                this.open_file_dialog(DialogKind::SaveOutput, window, cx);
            }))
            .on_action(cx.listener(|this, _: &RenderNow, window, cx| {
                this.render_now(window, cx);
                if this.layout == LayoutMode::Tabs {
                    this.tab = Tab::Output;
                }
                this.set_status(StatusKind::Success, "Rendered", cx);
            }))
            .on_action(cx.listener(|this, _: &FormatJson, window, cx| {
                this.format_json(window, cx);
            }))
            .on_action(cx.listener(|this, _: &CopyOutput, window, cx| {
                this.copy_output(window, cx);
            }))
            .on_action(cx.listener(|this, _: &SelectAllActive, window, cx| {
                let ed = match this.tab {
                    Tab::Input => &this.input_editor,
                    Tab::Template => &this.template_editor,
                    Tab::Output => &this.output_editor,
                };
                ed.update(cx, |s, cx| {
                    s.focus(window, cx);
                    s.select_all(window, cx);
                });
            }))
            .on_action(cx.listener(|this, _: &ClearActivePane, window, cx| {
                match this.tab {
                    Tab::Input => {
                        this.input_text.clear();
                        this.input_editor
                            .update(cx, |s, cx| s.set_value("", window, cx));
                    }
                    Tab::Template => {
                        this.template_text.clear();
                        this.template_editor
                            .update(cx, |s, cx| s.set_value("", window, cx));
                    }
                    Tab::Output => {
                        this.raw_output_text.clear();
                        this.output_text.clear();
                        this.output_format_warning = None;
                        this.output_format_detail = None;
                        this.output_editor.update(cx, |s, cx| {
                            s.set_readonly(false, cx);
                            s.set_value("", window, cx);
                            s.set_readonly(true, cx);
                        });
                    }
                }
                this.on_content_edited(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleWrap, window, cx| {
                this.set_wrap(!this.wrap, window, cx);
            }))
            .on_action(cx.listener(|this, _: &TogglePrettyPrint, window, cx| {
                let next = !this.output_pretty.enabled;
                let msg = format!(
                    "{} pretty-print {}",
                    this.output_format.label(),
                    if next { "enabled" } else { "disabled (raw)" }
                );
                this.update_output_pretty(|o| o.enabled = next, Some(msg), window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleAutoRender, window, cx| {
                this.settings.auto_render = !this.settings.auto_render;
                if this.settings.auto_render {
                    if this.dirty {
                        this.render_now(window, cx);
                    }
                    this.set_status(StatusKind::Info, "Auto-render enabled", cx);
                } else {
                    this.set_status(
                        StatusKind::Warning,
                        "Auto-render paused — press Ctrl+Enter to render",
                        cx,
                    );
                }
                this.schedule_persist(cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleTheme, _, cx| {
                this.set_theme(!this.theme_dark, cx);
            }))
            .on_action(cx.listener(|this, _: &CycleLayout, _, cx| {
                let next = this.layout.next();
                this.set_layout(next, cx);
            }))
            .on_action(cx.listener(|this, _: &FocusInput, window, cx| {
                this.focus_pane(Tab::Input, window, cx);
            }))
            .on_action(cx.listener(|this, _: &FocusTemplate, window, cx| {
                this.focus_pane(Tab::Template, window, cx);
            }))
            .on_action(cx.listener(|this, _: &FocusOutput, window, cx| {
                this.focus_pane(Tab::Output, window, cx);
            }))
            .on_action(cx.listener(|this, _: &NextTab, window, cx| {
                let next = match this.tab {
                    Tab::Input => Tab::Template,
                    Tab::Template => Tab::Output,
                    Tab::Output => Tab::Input,
                };
                this.focus_pane(next, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ZoomIn, _, cx| {
                this.set_zoom(this.font_scale + 0.1, cx);
            }))
            .on_action(cx.listener(|this, _: &ZoomOut, _, cx| {
                this.set_zoom(this.font_scale - 0.1, cx);
            }))
            .on_action(cx.listener(|this, _: &ZoomReset, _, cx| {
                this.set_zoom(1.0, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenSettings, window, cx| {
                this.open_settings_dialog(window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenReference, window, cx| {
                this.open_reference_dialog(window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenShortcuts, window, cx| {
                this.open_shortcuts_dialog(window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenAbout, window, cx| {
                this.open_about_dialog(window, cx);
            }))
            .on_action(cx.listener(|this, _: &QuitApp, _, cx| {
                this.persist_now();
                cx.quit();
            }))
            // Layout structure
            .child(self.render_brand_rule(&pal))
            .child(self.render_title_bar(&pal, compact, ultra_compact, cx))
            .child(self.render_workspace(&pal, ultra_compact, cx))
            .child(self.render_status_bar(&pal, compact, ultra_compact, cx))
    }
}

// ---------------------------------------------------------------------------
// Live Settings Dialog View
// ---------------------------------------------------------------------------

struct SettingsDialogView {
    app: WeakEntity<LiquidApp>,
    settings: Settings,
    dark: bool,
    steps_input: Entity<InputState>,
    include_input: Entity<InputState>,
    _subs: Vec<Subscription>,
}

impl SettingsDialogView {
    fn new(
        app: WeakEntity<LiquidApp>,
        settings: Settings,
        dark: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let steps_str = settings.max_steps.to_string();
        let steps_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("0 = unlimited");
            s.set_value(steps_str, window, cx);
            s
        });
        let inc_str = settings.include_root.clone();
        let include_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("Leave empty to use template folder");
            if !inc_str.is_empty() {
                s.set_value(inc_str, window, cx);
            }
            s
        });

        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(
            &steps_input,
            window,
            |this, state, ev: &InputEvent, window, cx| {
                if matches!(ev, InputEvent::Change) {
                    let raw = state.read(cx).value().trim().to_string();
                    this.settings.max_steps = raw.parse::<usize>().unwrap_or(0);
                    this.push_to_app(window, cx);
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &include_input,
            window,
            |this, state, ev: &InputEvent, window, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.settings.include_root = state.read(cx).value().to_string();
                    this.push_to_app(window, cx);
                }
            },
        ));

        Self {
            app,
            settings,
            dark,
            steps_input,
            include_input,
            _subs: subs,
        }
    }

    fn push_to_app(&self, window: &mut Window, cx: &mut Context<Self>) {
        let s = self.settings.clone();
        let _ = self.app.update(cx, |app, cx| {
            app.settings = s;
            app.dirty = true;
            app.render_now(window, cx);
            app.schedule_persist(cx);
        });
        cx.notify();
    }

    #[allow(clippy::too_many_arguments)]
    fn toggle_row(
        &self,
        pal: &NttPalette,
        id: &'static str,
        title: &'static str,
        desc: &'static str,
        checked: bool,
        on_change: impl Fn(&mut Self, bool, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .px(px(12.0))
            .py(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(pal.text)
                            .child(title),
                    )
                    .child(div().text_xs().text_color(pal.text_muted).child(desc)),
            )
            .child(
                Switch::new(id)
                    .checked(checked)
                    .color(pal.brand_blue)
                    .on_change(cx.listener(move |this, val: &bool, window, cx| {
                        on_change(this, *val, window, cx);
                        this.push_to_app(window, cx);
                    })),
            )
            .into_any_element()
    }
}

impl Render for SettingsDialogView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = NttPalette::for_mode(self.dark);

        let group_title = |label: &'static str| {
            div()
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
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.brand_sky)
                        .child(label),
                )
        };

        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            // Rendering section
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(group_title("RENDERING"))
                    .child(
                        div()
                            .rounded(px(8.0))
                            .bg(pal.surface_elevated)
                            .border_1()
                            .border_color(pal.border)
                            .flex()
                            .flex_col()
                            .child(self.toggle_row(
                                &pal,
                                "set-strict-vars",
                                "Strict variables",
                                "Fail when a referenced variable cannot be found",
                                self.settings.strict_variables,
                                |this, v, _, _| this.settings.strict_variables = v,
                                cx,
                            ))
                            .child(
                                div().border_t_1().border_color(pal.border).child(
                                    self.toggle_row(
                                        &pal,
                                        "set-strict-filters",
                                        "Strict filters",
                                        "Fail when an unknown filter is invoked",
                                        self.settings.strict_filters,
                                        |this, v, _, _| this.settings.strict_filters = v,
                                        cx,
                                    ),
                                ),
                            )
                            .child(
                                div().border_t_1().border_color(pal.border).child(
                                    self.toggle_row(
                                        &pal,
                                        "set-extra-filters",
                                        "Extra DataFilters (CloudLiquid)",
                                        "Enable padleft, xml, format_date_time, coalesce and more",
                                        self.settings.extra_filters,
                                        |this, v, _, _| this.settings.extra_filters = v,
                                        cx,
                                    ),
                                ),
                            )
                            .child(
                                div().border_t_1().border_color(pal.border).child(
                                    self.toggle_row(
                                        &pal,
                                        "set-auto-render",
                                        "Auto-render on edit",
                                        "Continuously re-render output as you type",
                                        self.settings.auto_render,
                                        |this, v, _, _| this.settings.auto_render = v,
                                        cx,
                                    ),
                                ),
                            )
                            .child(
                                div()
                                    .border_t_1()
                                    .border_color(pal.border)
                                    .px(px(12.0))
                                    .py(px(8.0))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(12.0))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(pal.text)
                                                    .child("Execution step limit"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(pal.text_muted)
                                                    .child("Use 0 for unlimited steps"),
                                            ),
                                    )
                                    .child(div().w(px(120.0)).child(Input::new(&self.steps_input).small())),
                            ),
                    ),
            )
            // Parser section
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(group_title("PARSER EXTENSIONS"))
                    .child(
                        div()
                            .rounded(px(8.0))
                            .bg(pal.surface_elevated)
                            .border_1()
                            .border_color(pal.border)
                            .flex()
                            .flex_col()
                            .child(self.toggle_row(
                                &pal,
                                "set-liquid-tag",
                                "Liquid multi-line tags",
                                "Allow the {% liquid %} multi-statement tag syntax",
                                self.settings.allow_liquid_tag,
                                |this, v, _, _| this.settings.allow_liquid_tag = v,
                                cx,
                            ))
                            .child(
                                div().border_t_1().border_color(pal.border).child(
                                    self.toggle_row(
                                        &pal,
                                        "set-parens",
                                        "Parenthesized expressions",
                                        "Allow grouping parentheses in Liquid expressions",
                                        self.settings.allow_parentheses,
                                        |this, v, _, _| this.settings.allow_parentheses = v,
                                        cx,
                                    ),
                                ),
                            )
                            .child(
                                div().border_t_1().border_color(pal.border).child(
                                    self.toggle_row(
                                        &pal,
                                        "set-qmark",
                                        "Trailing question marks",
                                        "Allow '?' at the end of identifier names",
                                        self.settings.allow_trailing_question_mark,
                                        |this, v, _, _| {
                                            this.settings.allow_trailing_question_mark = v
                                        },
                                        cx,
                                    ),
                                ),
                            ),
                    ),
            )
            // Include root section
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(group_title("TEMPLATE INCLUDES"))
                    .child(
                        div()
                            .rounded(px(8.0))
                            .bg(pal.surface_elevated)
                            .border_1()
                            .border_color(pal.border)
                            .p(px(12.0))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(pal.text_secondary)
                                    .child("Root folder for {% include %} and {% render %} tags (blank = template folder):"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(div().flex_1().child(Input::new(&self.include_input).small()))
                                    .child(
                                        Button::new("set-clear-inc")
                                            .ghost()
                                            .small()
                                            .label("Use Template Folder")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.settings.include_root.clear();
                                                this.include_input.update(cx, |s, cx| {
                                                    s.set_value("", window, cx);
                                                });
                                                this.push_to_app(window, cx);
                                            })),
                                    ),
                            ),
                    ),
            )
            // Footer
            .child(
                div()
                    .pt(px(4.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        Button::new("set-reset")
                            .ghost()
                            .label("Reset Defaults")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.settings = Settings::default();
                                this.steps_input
                                    .update(cx, |s, cx| s.set_value("0", window, cx));
                                this.include_input
                                    .update(cx, |s, cx| s.set_value("", window, cx));
                                this.push_to_app(window, cx);
                            })),
                    )
                    .child(
                        Button::new("set-done")
                            .primary()
                            .label("Done")
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    ),
            )
    }
}

// ---------------------------------------------------------------------------
// Utilities
// ---------------------------------------------------------------------------

fn hash_str(s: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut hasher);
    hasher.finish()
}

fn format_bytes(bytes: usize) -> String {
    if bytes < 1000 {
        format!("{bytes} B")
    } else {
        format!("{:.1} kB", bytes as f32 / 1000.0)
    }
}

fn stage_hint(stage: Stage) -> &'static str {
    match stage {
        Stage::Json => "— check the Input JSON pane",
        Stage::Template => "— check the Liquid Template pane",
        Stage::Render => "— template parsed, but evaluation failed",
    }
}

