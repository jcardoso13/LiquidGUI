//! A small in-app file browser used for every Open / Save action.
//!
//! Keeping the dialog inside the app (instead of a native one) means the GUI
//! has no platform-specific dependencies and looks identical everywhere.

use std::path::{Path, PathBuf};

use eframe::egui::{self, Context, Frame, Id, Key, RichText, TextEdit};

use crate::theme::Palette;

#[derive(Clone)]
pub struct FileFilter {
    pub name: String,
    pub exts: Vec<String>,
}

impl FileFilter {
    pub fn new(name: &str, exts: &[&str]) -> Self {
        FileFilter {
            name: name.to_string(),
            exts: exts.iter().map(|e| e.to_string()).collect(),
        }
    }

    pub fn matches(&self, path: &Path) -> bool {
        if self.exts.is_empty() {
            return true;
        }
        match path.extension().and_then(|e| e.to_str()) {
            Some(ext) => self
                .exts
                .iter()
                .any(|e| e.eq_ignore_ascii_case(ext)),
            None => false,
        }
    }

    pub fn label(&self) -> String {
        if self.exts.is_empty() {
            return "All files".to_string();
        }
        let exts: Vec<String> = self.exts.iter().map(|e| format!("*.{e}")).collect();
        format!("{} ({})", self.name, exts.join(", "))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DialogMode {
    Open,
    Save,
}

pub enum DialogOutcome {
    Pending,
    Cancelled,
    Accepted(PathBuf),
}

struct Entry {
    name: String,
    path: PathBuf,
    is_dir: bool,
}

pub struct FileDialog {
    pub title: String,
    mode: DialogMode,
    dir: PathBuf,
    dir_input: String,
    name_input: String,
    filter: FileFilter,
    entries: Vec<Entry>,
    entries_for: Option<PathBuf>,
    selected: Option<PathBuf>,
    show_hidden: bool,
    all_files: bool,
    error: Option<String>,
    confirm_overwrite: bool,
    focus_pending: bool,
    pending_accept: Option<PathBuf>,
}

impl FileDialog {
    pub fn open(title: &str, filter: FileFilter) -> Self {
        let mut dialog = FileDialog::new(title, DialogMode::Open, filter);
        dialog.focus_pending = false;
        dialog
    }

    pub fn save(title: &str, filter: FileFilter, default_name: &str) -> Self {
        let mut dialog = FileDialog::new(title, DialogMode::Save, filter);
        dialog.name_input = default_name.to_string();
        dialog.focus_pending = true;
        dialog
    }

    fn new(title: &str, mode: DialogMode, filter: FileFilter) -> Self {
        let dir = std::env::current_dir().unwrap_or_else(|_| home_dir());
        FileDialog {
            title: title.to_string(),
            mode,
            dir_input: dir.display().to_string(),
            dir,
            name_input: String::new(),
            filter,
            entries: Vec::new(),
            entries_for: None,
            selected: None,
            show_hidden: false,
            all_files: false,
            error: None,
            confirm_overwrite: false,
            focus_pending: false,
            pending_accept: None,
        }
    }

    pub fn with_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        let dir = dir.into();
        self.dir_input = dir.display().to_string();
        self.dir = dir;
        self
    }

    pub fn show(&mut self, ctx: &Context, pal: &Palette) -> DialogOutcome {
        self.scan_if_needed();
        if self.focus_pending {
            self.focus_pending = false;
            ctx.memory_mut(|m| m.request_focus(Id::new("file_dialog_name")));
        }

        let mut outcome = DialogOutcome::Pending;

        let response = egui::Modal::new(Id::new("liquid_gui_file_dialog"))
            .frame(
                Frame::new()
                    .fill(pal.panel)
                    .stroke(egui::Stroke::new(1.0, pal.border))
                    .corner_radius(12.0)
                    .inner_margin(egui::Margin::same(18))
                    .shadow(egui::Shadow::NONE),
            )
            .show(ctx, |ui| {
                ui.set_width(620.0);

                ui.horizontal(|ui| {
                    ui.label(RichText::new(&self.title).strong().size(17.0));
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            ui.label(
                                RichText::new(self.filter.label())
                                    .small()
                                    .color(pal.dim),
                            );
                        },
                    );
                });
                ui.add_space(6.0);

                // ---- navigation row -----------------------------------
                ui.horizontal(|ui| {
                    let up = ui
                        .add_enabled(
                            self.dir.parent().is_some(),
                            egui::Button::new("↑ Up").min_size(egui::vec2(60.0, 0.0)),
                        )
                        .on_hover_text("Go to the parent folder");
                    if up.clicked() {
                        if let Some(parent) = self.dir.parent() {
                            self.navigate(parent.to_path_buf());
                        }
                    }
                    if ui.button("Home").clicked() {
                        self.navigate(home_dir());
                    }

                    let response = ui.add(
                        TextEdit::singleline(&mut self.dir_input)
                            .font(egui::TextStyle::Monospace)
                            .hint_text("type a folder path and press Enter"),
                    );
                    if response.lost_focus()
                        && ui.input(|i| i.key_pressed(Key::Enter))
                    {
                        self.navigate(PathBuf::from(expand_tilde(&self.dir_input)));
                    }
                });
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.show_hidden, "Show hidden files");
                    ui.checkbox(&mut self.all_files, "All files");
                });
                ui.add_space(4.0);

                // ---- file list ----------------------------------------
                egui::Frame::new()
                    .fill(pal.editor_bg)
                    .stroke(egui::Stroke::new(1.0, pal.border))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("file_list")
                            .max_height(300.0)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                let mut open_dir: Option<PathBuf> = None;
                                for entry in &self.entries {
                                    let is_selected =
                                        self.selected.as_ref() == Some(&entry.path);
                                    let text = if entry.is_dir {
                                        RichText::new(format!("▸ {}", entry.name))
                                            .color(pal.accent)
                                            .strong()
                                    } else {
                                        RichText::new(format!("  {}", entry.name))
                                            .color(pal.text)
                                    };
                                    let response = ui.selectable_label(is_selected, text);
                                    if response.clicked() {
                                        self.selected = Some(entry.path.clone());
                                        self.confirm_overwrite = false;
                                        if self.mode == DialogMode::Save {
                                            self.name_input = entry.name.clone();
                                        }
                                    }
                                    if response.double_clicked() {
                                        if entry.is_dir {
                                            open_dir = Some(entry.path.clone());
                                        } else {
                                            outcome = DialogOutcome::Accepted(entry.path.clone());
                                        }
                                    }
                                }
                                if let Some(dir) = open_dir {
                                    self.navigate(dir);
                                }
                                if self.entries.is_empty() {
                                    ui.label(
                                        RichText::new("(empty folder)")
                                            .color(pal.faint)
                                            .italics(),
                                    );
                                }
                            });
                    });

                ui.add_space(6.0);

                // ---- name field (save mode) ---------------------------
                if self.mode == DialogMode::Save {
                    ui.horizontal(|ui| {
                        ui.label("File name:");
                        let response = ui.add(
                            TextEdit::singleline(&mut self.name_input)
                                .id(Id::new("file_dialog_name"))
                                .font(egui::TextStyle::Monospace)
                                .hint_text("output-name.txt")
                                .desired_width(f32::INFINITY),
                        );
                        if response.lost_focus()
                            && ui.input(|i| i.key_pressed(Key::Enter))
                        {
                            self.try_accept();
                        }
                    });
                    ui.add_space(4.0);
                }

                if let Some(error) = &self.error {
                    ui.label(RichText::new(error).color(pal.error));
                    ui.add_space(4.0);
                }

                if self.confirm_overwrite {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("File exists — overwrite it?")
                                .color(pal.warning),
                        );
                        if ui.button("Yes, overwrite").clicked() {
                            let path = self.current_target();
                            outcome = DialogOutcome::Accepted(path);
                        }
                        if ui.button("Cancel").clicked() {
                            self.confirm_overwrite = false;
                        }
                    });
                    ui.add_space(4.0);
                }

                // ---- action row ---------------------------------------
                ui.horizontal(|ui| {
                    let accept_label =
                        if self.mode == DialogMode::Save { "Save" } else { "Open" };
                    if ui.button("Cancel").clicked() {
                        outcome = DialogOutcome::Cancelled;
                    }
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            let accept = ui.add(
                                egui::Button::new(accept_label)
                                    .min_size(egui::vec2(90.0, 0.0)),
                            );
                            if accept.clicked() {
                                self.try_accept();
                            }
                        },
                    );
                });
            });

        // Acceptance wins; otherwise backdrop click / Escape cancels.
        if let Some(path) = self.pending_accept.take() {
            outcome = DialogOutcome::Accepted(path);
        } else if matches!(outcome, DialogOutcome::Pending)
            && (response.backdrop_response.clicked()
                || ctx.input(|i| i.key_pressed(Key::Escape)))
        {
            outcome = DialogOutcome::Cancelled;
        }

        outcome
    }

    fn try_accept(&mut self) {
        self.error = None;
        match self.mode {
            DialogMode::Open => match &self.selected {
                Some(path) if path.is_file() => {
                    self.pending_accept = Some(path.clone());
                }
                Some(_) => {
                    self.error = Some("Select a file, not a folder".to_string());
                }
                None => {
                    self.error = Some("Select a file to open".to_string());
                }
            },
            DialogMode::Save => {
                let name = self.name_input.trim().to_string();
                if name.is_empty() {
                    self.error = Some("Enter a file name".to_string());
                    return;
                }
                let path = self.dir.join(&name);
                if path.is_dir() {
                    self.error = Some("That is a folder".to_string());
                    return;
                }
                if path.exists() && !self.confirm_overwrite {
                    self.confirm_overwrite = true;
                    return;
                }
                self.pending_accept = Some(path);
            }
        }
    }

    fn current_target(&self) -> PathBuf {
        self.dir.join(self.name_input.trim())
    }

    fn navigate(&mut self, dir: PathBuf) {
        self.dir = dir;
        self.dir_input = self.dir.display().to_string();
        self.selected = None;
        self.error = None;
        self.confirm_overwrite = false;
        self.entries_for = None;
    }

    fn scan_if_needed(&mut self) {
        if self.entries_for.as_ref() == Some(&self.dir) {
            return;
        }
        self.entries_for = Some(self.dir.clone());
        self.entries.clear();

        let Ok(read_dir) = std::fs::read_dir(&self.dir) else {
            self.error = Some(format!("Cannot read folder {}", self.dir.display()));
            return;
        };

        let mut dirs = Vec::new();
        let mut files = Vec::new();
        for entry in read_dir.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !self.show_hidden && name.starts_with('.') {
                continue;
            }
            let path = entry.path();
            let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
            if !is_dir && !self.all_files && !self.filter.matches(&path) {
                continue;
            }
            let item = Entry { name, path, is_dir };
            if is_dir {
                dirs.push(item);
            } else {
                files.push(item);
            }
        }
        let by_name = |a: &Entry, b: &Entry| {
            a.name.to_lowercase().cmp(&b.name.to_lowercase())
        };
        dirs.sort_by(by_name);
        files.sort_by(by_name);
        self.entries = dirs;
        self.entries.extend(files);
    }
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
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
