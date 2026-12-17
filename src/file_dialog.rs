//! Pure-Rust in-app Open / Save file browser dialog built with GPUI.
//!
//! Keeps file picking self-contained (zero portal/GTK/COM dependencies) with
//! folder navigation, tilde expansion, quick search, extension/hidden filters,
//! double-click confirm, and overwrite protection.

use std::fs;
use std::path::{Path, PathBuf};

use gpui::{
    AppContext as _, Context, Entity, EventEmitter, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _,
    Subscription, Window, div, px,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::{Disableable as _, Icon, IconName, Sizable as _};
use gpui_kit_assets::IconName as ExtraIcon;

use crate::theme::NttPalette;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DialogKind {
    OpenTemplate,
    OpenInput,
    SaveTemplate,
    SaveInput,
    SaveOutput,
}

impl DialogKind {
    pub fn is_save(self) -> bool {
        matches!(
            self,
            Self::SaveTemplate | Self::SaveInput | Self::SaveOutput
        )
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::OpenTemplate => "Open Liquid Template",
            Self::OpenInput => "Open JSON Input",
            Self::SaveTemplate => "Save Liquid Template",
            Self::SaveInput => "Save JSON Input",
            Self::SaveOutput => "Save Rendered Output",
        }
    }

    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::OpenTemplate | Self::SaveTemplate => &["liquid", "html", "htm", "txt", "md"],
            Self::OpenInput | Self::SaveInput => &["json"],
            Self::SaveOutput => &["txt", "html", "md", "json", "csv", "xml"],
        }
    }

    pub fn default_filename(self) -> &'static str {
        match self {
            Self::OpenTemplate | Self::SaveTemplate => "template.liquid",
            Self::OpenInput | Self::SaveInput => "input.json",
            Self::SaveOutput => "output.txt",
        }
    }
}

#[derive(Clone, Debug)]
pub enum FileDialogEvent {
    Confirmed { kind: DialogKind, path: PathBuf },
    Cancelled,
}

#[derive(Clone)]
struct DirEntryRow {
    name: String,
    path: PathBuf,
    is_dir: bool,
    size: u64,
}

pub struct FileDialogView {
    kind: DialogKind,
    dir: PathBuf,
    entries: Vec<DirEntryRow>,
    selected: Option<PathBuf>,
    filter_by_ext: bool,
    show_hidden: bool,
    confirm_overwrite: bool,
    error: Option<String>,
    dark: bool,
    dir_input: Entity<InputState>,
    filename_input: Entity<InputState>,
    search_input: Entity<InputState>,
    _subs: Vec<Subscription>,
}

impl EventEmitter<FileDialogEvent> for FileDialogView {}

impl FileDialogView {
    pub fn new(
        kind: DialogKind,
        initial_dir: PathBuf,
        initial_name: Option<String>,
        dark: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let dir = if initial_dir.is_dir() {
            initial_dir
        } else {
            default_dir()
        };

        let default_name = if kind.is_save() {
            initial_name.unwrap_or_else(|| kind.default_filename().to_string())
        } else {
            initial_name.unwrap_or_default()
        };

        let dir_str = dir.display().to_string();
        let dir_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("Folder path (Enter to navigate)");
            s.set_value(dir_str, window, cx);
            s
        });

        let filename_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("Filename...");
            if !default_name.is_empty() {
                s.set_value(default_name, window, cx);
            }
            s
        });

        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Quick filter files in this folder...")
        });

        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(
            &dir_input,
            window,
            |this, state, ev: &InputEvent, window, cx| {
                if matches!(ev, InputEvent::PressEnter { .. }) {
                    let typed = state.read(cx).value().to_string();
                    let candidate = PathBuf::from(expand_tilde(typed.trim()));
                    if candidate.is_dir() {
                        this.navigate(candidate, window, cx);
                    } else {
                        this.error = Some(format!("Not a folder: {}", candidate.display()));
                        cx.notify();
                    }
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &filename_input,
            window,
            |this, _, ev: &InputEvent, window, cx| match ev {
                InputEvent::PressEnter { .. } => this.confirm(false, window, cx),
                InputEvent::Change => {
                    this.error = None;
                    this.confirm_overwrite = false;
                    cx.notify();
                }
                _ => {}
            },
        ));
        subs.push(cx.subscribe(&search_input, |_this, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        }));

        let mut view = Self {
            kind,
            dir,
            entries: Vec::new(),
            selected: None,
            filter_by_ext: !kind.is_save(),
            show_hidden: false,
            confirm_overwrite: false,
            error: None,
            dark,
            dir_input,
            filename_input,
            search_input,
            _subs: subs,
        };
        view.refresh_entries();
        view
    }

    fn refresh_entries(&mut self) {
        self.entries.clear();
        self.error = None;

        let rd = match fs::read_dir(&self.dir) {
            Ok(rd) => rd,
            Err(err) => {
                self.error = Some(format!("Cannot read folder: {err}"));
                return;
            }
        };

        let exts = self.kind.extensions();
        for entry in rd.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if !self.show_hidden && name.starts_with('.') {
                continue;
            }
            let meta = entry.metadata().ok();
            let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
            if !is_dir && self.filter_by_ext {
                let matches = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| exts.iter().any(|x| e.eq_ignore_ascii_case(x)))
                    .unwrap_or(false);
                if !matches {
                    continue;
                }
            }
            let size = meta.map(|m| m.len()).unwrap_or(0);
            self.entries.push(DirEntryRow {
                name,
                path,
                is_dir,
                size,
            });
        }

        self.entries.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
        });
    }

    fn navigate(&mut self, dir: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if dir.is_dir() {
            self.dir = dir;
            self.selected = None;
            self.confirm_overwrite = false;
            self.error = None;
            let text = self.dir.display().to_string();
            self.dir_input
                .update(cx, |s, cx| s.set_value(text, window, cx));
            self.search_input
                .update(cx, |s, cx| s.set_value("", window, cx));
            self.refresh_entries();
            cx.notify();
        }
    }

    fn go_up(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(parent) = self.dir.parent().map(Path::to_path_buf) {
            self.navigate(parent, window, cx);
        }
    }

    fn go_home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.navigate(home_dir(), window, cx);
    }

    fn confirm(&mut self, force_overwrite: bool, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.filename_input.read(cx).value().trim().to_string();
        let path = if !name.is_empty() {
            let expanded = PathBuf::from(expand_tilde(&name));
            if expanded.is_absolute() {
                expanded
            } else {
                self.dir.join(expanded)
            }
        } else if let Some(sel) = &self.selected {
            sel.clone()
        } else {
            self.error = Some("Select a file or enter a filename.".into());
            cx.notify();
            return;
        };

        if path.is_dir() {
            self.navigate(path, window, cx);
            return;
        }

        if !self.kind.is_save() && !path.is_file() {
            self.error = Some(format!("File does not exist: {}", path.display()));
            cx.notify();
            return;
        }

        if self.kind.is_save() && path.exists() && !force_overwrite && !self.confirm_overwrite {
            self.confirm_overwrite = true;
            cx.notify();
            return;
        }

        cx.emit(FileDialogEvent::Confirmed {
            kind: self.kind,
            path,
        });
    }
}

impl Render for FileDialogView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = NttPalette::for_mode(self.dark);
        let query = self
            .search_input
            .read(cx)
            .value()
            .to_string()
            .to_ascii_lowercase();

        let visible: Vec<DirEntryRow> = self
            .entries
            .iter()
            .filter(|e| query.is_empty() || e.name.to_ascii_lowercase().contains(&query))
            .cloned()
            .collect();

        let ext_label = self
            .kind
            .extensions()
            .iter()
            .map(|e| format!(".{e}"))
            .collect::<Vec<_>>()
            .join(" ");

        let confirm_label = if self.kind.is_save() {
            "Save File"
        } else {
            "Open File"
        };
        let has_parent = self.dir.parent().is_some();

        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            // Folder navigation bar
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        Button::new("fd-up")
                            .ghost()
                            .small()
                            .icon(IconName::ArrowUp)
                            .tooltip("Parent folder")
                            .disabled(!has_parent)
                            .on_click(cx.listener(|this, _, window, cx| this.go_up(window, cx))),
                    )
                    .child(
                        Button::new("fd-home")
                            .ghost()
                            .small()
                            .icon(ExtraIcon::House)
                            .tooltip("Home folder")
                            .on_click(cx.listener(|this, _, window, cx| this.go_home(window, cx))),
                    )
                    .child(div().flex_1().min_w_0().child(Input::new(&self.dir_input).small())),
            )
            // Quick filter + toggle pills
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div().flex_1().child(
                            Input::new(&self.search_input)
                                .small()
                                .prefix(Icon::new(IconName::Search).xsmall())
                                .cleanable(true),
                        ),
                    )
                    .child(
                        div()
                            .id("fd-filter-ext")
                            .px(px(9.0))
                            .py(px(4.0))
                            .rounded(px(6.0))
                            .text_xs()
                            .cursor_pointer()
                            .bg(if self.filter_by_ext {
                                pal.accent_soft
                            } else {
                                pal.surface_elevated
                            })
                            .text_color(if self.filter_by_ext {
                                pal.on_accent_soft
                            } else {
                                pal.text_muted
                            })
                            .border_1()
                            .border_color(if self.filter_by_ext {
                                pal.brand_blue
                            } else {
                                pal.border
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.filter_by_ext = !this.filter_by_ext;
                                this.refresh_entries();
                                cx.notify();
                            }))
                            .child(if self.filter_by_ext {
                                ext_label
                            } else {
                                "All files".into()
                            }),
                    )
                    .child(
                        div()
                            .id("fd-hidden")
                            .px(px(9.0))
                            .py(px(4.0))
                            .rounded(px(6.0))
                            .text_xs()
                            .cursor_pointer()
                            .bg(if self.show_hidden {
                                pal.accent_soft
                            } else {
                                pal.surface_elevated
                            })
                            .text_color(if self.show_hidden {
                                pal.on_accent_soft
                            } else {
                                pal.text_muted
                            })
                            .border_1()
                            .border_color(if self.show_hidden {
                                pal.brand_blue
                            } else {
                                pal.border
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_hidden = !this.show_hidden;
                                this.refresh_entries();
                                cx.notify();
                            }))
                            .child("Hidden"),
                    ),
            )
            // File list
            .child(
                div()
                    .id("fd-entries")
                    .h(px(280.0))
                    .rounded(px(8.0))
                    .bg(pal.editor_bg)
                    .border_1()
                    .border_color(pal.border)
                    .p(px(4.0))
                    .overflow_y_scrollbar()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .children(if visible.is_empty() {
                        vec![
                            div()
                                .py(px(32.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_xs()
                                .text_color(pal.text_muted)
                                .child("No matching files in this folder.")
                                .into_any_element(),
                        ]
                    } else {
                        visible
                            .into_iter()
                            .enumerate()
                            .map(|(i, row)| {
                                let is_selected = self.selected.as_ref() == Some(&row.path);
                                let path_click = row.path.clone();
                                let name_click = row.name.clone();
                                let is_dir = row.is_dir;

                                div()
                                    .id(SharedString::from(format!("fd-row-{i}")))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(10.0))
                                    .px(px(9.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .cursor_pointer()
                                    .bg(if is_selected {
                                        pal.accent_soft
                                    } else {
                                        gpui::transparent_black()
                                    })
                                    .hover(|s| {
                                        s.bg(if is_selected {
                                            pal.accent_soft
                                        } else {
                                            pal.surface_hover
                                        })
                                    })
                                    .on_click(cx.listener(
                                        move |this, ev: &gpui::ClickEvent, window, cx| {
                                            this.confirm_overwrite = false;
                                            if is_dir {
                                                if ev.click_count() >= 2 {
                                                    this.navigate(path_click.clone(), window, cx);
                                                } else {
                                                    this.selected = Some(path_click.clone());
                                                    cx.notify();
                                                }
                                            } else {
                                                this.selected = Some(path_click.clone());
                                                this.filename_input.update(cx, |s, cx| {
                                                    s.set_value(name_click.clone(), window, cx);
                                                });
                                                if ev.click_count() >= 2 {
                                                    this.confirm(false, window, cx);
                                                } else {
                                                    cx.notify();
                                                }
                                            }
                                        },
                                    ))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(8.0))
                                            .min_w_0()
                                            .child(
                                                Icon::new(if row.is_dir {
                                                    IconName::Folder
                                                } else {
                                                    IconName::FileText
                                                })
                                                .small()
                                                .text_color(if row.is_dir {
                                                    pal.brand_amber_ink
                                                } else {
                                                    pal.brand_sky
                                                }),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(if is_selected {
                                                        pal.on_accent_soft
                                                    } else {
                                                        pal.text
                                                    })
                                                    .font_weight(if row.is_dir {
                                                        gpui::FontWeight::MEDIUM
                                                    } else {
                                                        gpui::FontWeight::NORMAL
                                                    })
                                                    .overflow_hidden()
                                                    .whitespace_nowrap()
                                                    .child(row.name),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_family("monospace")
                                            .text_color(pal.text_muted)
                                            .flex_shrink_0()
                                            .child(if row.is_dir {
                                                "Folder".to_string()
                                            } else {
                                                human_size(row.size)
                                            }),
                                    )
                                    .into_any_element()
                            })
                            .collect()
                    }),
            )
            // Filename input
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(pal.text_secondary)
                            .child("File:"),
                    )
                    .child(div().flex_1().child(Input::new(&self.filename_input).small())),
            )
            // Overwrite warning banner
            .children(self.confirm_overwrite.then(|| {
                div()
                    .px(px(10.0))
                    .py(px(7.0))
                    .rounded(px(6.0))
                    .bg(pal.warning_bg)
                    .border_1()
                    .border_color(pal.brand_amber)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(pal.brand_amber_ink)
                            .child("File already exists — overwrite it?"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                Button::new("fd-ow-cancel")
                                    .ghost()
                                    .xsmall()
                                    .label("No")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.confirm_overwrite = false;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("fd-ow-yes")
                                    .primary()
                                    .xsmall()
                                    .label("Yes, Overwrite")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.confirm(true, window, cx);
                                    })),
                            ),
                    )
            }))
            // Inline error banner
            .children(self.error.clone().map(|err| {
                div()
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(pal.error_bg)
                    .border_1()
                    .border_color(pal.error_border)
                    .text_xs()
                    .text_color(pal.on_error)
                    .child(err)
            }))
            // Footer actions
            .child(
                div()
                    .pt(px(2.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .text_color(pal.text_muted)
                            .child("Double-click to enter folders or select files."),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                Button::new("fd-cancel")
                                    .ghost()
                                    .label("Cancel")
                                    .on_click(cx.listener(|_this, _, _, cx| {
                                        cx.emit(FileDialogEvent::Cancelled);
                                    })),
                            )
                            .child(
                                Button::new("fd-confirm")
                                    .primary()
                                    .label(confirm_label)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.confirm(false, window, cx);
                                    })),
                            ),
                    ),
            )
    }
}

pub fn default_dir() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| home_dir())
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn expand_tilde(path: &str) -> String {
    if path == "~" {
        return home_dir().display().to_string();
    }
    if let Some(rest) = path.strip_prefix("~/") {
        return home_dir().join(rest).display().to_string();
    }
    path.to_string()
}

fn human_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    if bytes < 1024 {
        format!("{bytes} B")
    } else if (bytes as f64) < MB {
        format!("{:.1} KB", bytes as f64 / KB)
    } else {
        format!("{:.1} MB", bytes as f64 / MB)
    }
}

