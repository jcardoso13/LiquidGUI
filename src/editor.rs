//! The code editor widget used by the three main panes.

use std::sync::Arc;

use eframe::egui::{
    self, text::LayoutJob, FontId, Galley, Id, TextBuffer, TextEdit, TextWrapMode, Ui,
};

use crate::highlight::{highlight, Lang};
use crate::theme::Palette;

pub struct EditorInfo {
    pub changed: bool,
    /// Cursor position as a char index.
    pub cursor: usize,
    /// 1-based cursor line.
    pub line: usize,
    /// 1-based cursor column.
    pub col: usize,
    /// Number of chars in the buffer.
    pub len: usize,
}

pub struct Editor<'a> {
    pub id: Id,
    pub text: &'a mut String,
    pub lang: Lang,
    pub pal: &'a Palette,
    pub font: &'a FontId,
    pub wrap: bool,
    pub hint: &'a str,
}

impl Editor<'_> {
    pub fn show(self, ui: &mut Ui) -> EditorInfo {
        let Editor {
            id,
            text,
            lang,
            pal,
            font,
            wrap,
            hint,
        } = self;

        let line_h = ui.fonts_mut(|f| f.row_height(font)) + ui.spacing().extra_text_line_spacing;
        let avail_h = ui.available_size_before_wrap().y;
        let rows = (((avail_h - 10.0) / line_h).floor() as usize).max(3);

        ui.style_mut().wrap_mode = Some(if wrap {
            TextWrapMode::Wrap
        } else {
            TextWrapMode::Extend
        });

        // In no-wrap mode long lines must extend the scroll area horizontally,
        // so measure the unwrapped galley and give the text a min width.
        let measured = if wrap {
            None
        } else {
            let mut job = highlight(text, lang, pal, font);
            job.wrap.max_width = f32::INFINITY;
            Some(ui.fonts_mut(|f| f.layout_job(job)).rect.width() + 24.0)
        };

        let pal = pal.clone();
        let font = font.clone();
        let mut layouter =
            move |ui: &Ui, string: &dyn TextBuffer, wrap_width: f32| -> Arc<Galley> {
                let mut job: LayoutJob = highlight(string.as_str(), lang, &pal, &font);
                job.wrap.max_width = if wrap { wrap_width } else { f32::INFINITY };
                job.keep_trailing_whitespace = true;
                ui.fonts_mut(|f| f.layout_job(job))
            };

        let scroll = if wrap {
            egui::ScrollArea::vertical().id_salt(id)
        } else {
            egui::ScrollArea::both().id_salt(id)
        };

        let info = scroll
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if let Some(width) = measured {
                    ui.set_min_width(ui.available_width().max(width));
                }
                let out = TextEdit::multiline(&mut *text)
                    .id(id)
                    .code_editor()
                    .desired_width(f32::INFINITY)
                    .desired_rows(rows)
                    .hint_text(hint)
                    .frame(egui::Frame::NONE)
                    .layouter(&mut layouter)
                    .show(ui);

                let (cursor, line, col) = match out.cursor_range {
                    Some(range) => {
                        let idx = range.primary.index.0;
                        let (line, col) = line_col(text, idx);
                        (idx, line, col)
                    }
                    None => (0, 1, 1),
                };

                EditorInfo {
                    changed: out.response.response.changed(),
                    cursor,
                    line,
                    col,
                    len: text.chars().count(),
                }
            })
            .inner;

        info
    }
}

/// 1-based line/column of a char index.
pub fn line_col(text: &str, cursor: usize) -> (usize, usize) {
    let mut line = 1;
    let mut col = 1;
    for (i, ch) in text.chars().enumerate() {
        if i >= cursor {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

/// Insert `snippet` at the cursor, returning the new caret char index.
pub fn insert_snippet(
    text: &mut String,
    cursor: usize,
    snippet: &str,
    caret_offset: usize,
) -> usize {
    let idx = cursor.min(text.chars().count());
    let byte = text
        .char_indices()
        .nth(idx)
        .map(|(b, _)| b)
        .unwrap_or(text.len());
    text.insert_str(byte, snippet);
    idx + caret_offset
}
