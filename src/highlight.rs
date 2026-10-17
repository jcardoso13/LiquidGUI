//! Syntax highlighting for the editor panes.
//!
//! Both highlighters produce an [`egui::text::LayoutJob`] which the code
//! editor feeds into `TextEdit` through its layouter hook.

use eframe::egui::{text::LayoutJob, Color32, FontId};

use crate::theme::Palette;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Json,
    Liquid,
    Plain,
}

pub fn highlight(text: &str, lang: Lang, pal: &Palette, font: &FontId) -> LayoutJob {
    let mut job = LayoutJob::default();
    match lang {
        Lang::Plain => job.append(text, 0.0, pal.text_format(font, pal.text)),
        Lang::Json => {
            let cx = Chars::new(text);
            highlight_json(&cx, pal, font, &mut job);
        }
        Lang::Liquid => highlight_liquid(text, pal, font, &mut job),
    }
    job
}

// ---------------------------------------------------------------------------
// char-index helpers (safe for multi-byte text)
// ---------------------------------------------------------------------------

struct Chars<'a> {
    src: &'a str,
    chars: Vec<char>,
    /// Byte offset of each char, plus a final entry for the end of the string.
    offsets: Vec<usize>,
}

impl<'a> Chars<'a> {
    fn new(src: &'a str) -> Self {
        let mut chars = Vec::new();
        let mut offsets = Vec::new();
        for (byte, ch) in src.char_indices() {
            offsets.push(byte);
            chars.push(ch);
        }
        offsets.push(src.len());
        Chars { src, chars, offsets }
    }

    fn len(&self) -> usize {
        self.chars.len()
    }

    fn get(&self, i: usize) -> char {
        self.chars.get(i).copied().unwrap_or('\0')
    }

    fn slice(&self, from: usize, to: usize) -> &'a str {
        let from = self.offsets.get(from).copied().unwrap_or(self.src.len());
        let to = self.offsets.get(to).copied().unwrap_or(self.src.len());
        &self.src[from..to.max(from)]
    }
}

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------

fn push(job: &mut LayoutJob, text: &str, pal: &Palette, font: &FontId, color: Color32) {
    job.append(text, 0.0, pal.text_format(font, color));
}

fn push_op(job: &mut LayoutJob, text: &str, pal: &Palette, font: &FontId) {
    push(job, text, pal, font, pal.syn_operator);
}

fn push_punct(job: &mut LayoutJob, text: &str, pal: &Palette, font: &FontId) {
    push(job, text, pal, font, pal.syn_punct);
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

// ---------------------------------------------------------------------------
// JSON
// ---------------------------------------------------------------------------

fn highlight_json(cx: &Chars, pal: &Palette, font: &FontId, job: &mut LayoutJob) {
    let n = cx.len();
    let mut i = 0usize;
    while i < n {
        let c = cx.get(i);
        if c.is_whitespace() {
            let start = i;
            while i < n && cx.get(i).is_whitespace() {
                i += 1;
            }
            push(job, cx.slice(start, i), pal, font, pal.text);
        } else if c == '"' {
            // string — a key if the next non-space char is ':'
            let start = i;
            i += 1;
            while i < n {
                if cx.get(i) == '\\' {
                    i += 2;
                    continue;
                }
                if cx.get(i) == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            let mut j = i;
            while j < n && cx.get(j).is_whitespace() {
                j += 1;
            }
            let is_key = j < n && cx.get(j) == ':';
            let color = if is_key { pal.syn_filter } else { pal.syn_string };
            push(job, cx.slice(start, i), pal, font, color);
        } else if c == '-' || c.is_ascii_digit() {
            let start = i;
            while i < n
                && (cx.get(i).is_ascii_digit()
                    || matches!(cx.get(i), '-' | '+' | '.' | 'e' | 'E'))
            {
                i += 1;
            }
            push(job, cx.slice(start, i), pal, font, pal.syn_number);
        } else if c.is_ascii_alphabetic() {
            let start = i;
            while i < n && cx.get(i).is_ascii_alphabetic() {
                i += 1;
            }
            let word = cx.slice(start, i);
            let color = match word {
                "true" | "false" | "null" => pal.syn_keyword,
                _ => pal.syn_property,
            };
            push(job, word, pal, font, color);
        } else {
            let text = c.to_string();
            match c {
                '{' | '}' | '[' | ']' => push_punct(job, &text, pal, font),
                ':' | ',' => push_op(job, &text, pal, font),
                _ => push(job, &text, pal, font, pal.text),
            }
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Liquid
// ---------------------------------------------------------------------------

fn highlight_liquid(src: &str, pal: &Palette, font: &FontId, job: &mut LayoutJob) {
    let mut rest = src;
    while !rest.is_empty() {
        let next_out = rest.find("{{");
        let next_tag = rest.find("{%");
        let next = match (next_out, next_tag) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };

        let Some(idx) = next else {
            highlight_markup(rest, pal, font, job);
            break;
        };

        if idx > 0 {
            highlight_markup(&rest[..idx], pal, font, job);
        }

        let is_output = rest[idx..].starts_with("{{");
        let close_pat = if is_output { "}}" } else { "%}" };

        // Opening delimiter, including an optional whitespace-control dash.
        let mut open_len = 2;
        if rest[idx + 2..].starts_with('-') {
            open_len = 3;
        }

        // comment / raw / doc blocks swallow everything up to their end tag.
        if !is_output {
            let inner_probe_end =
                rest[idx..].find(close_pat).map(|p| idx + p).unwrap_or(rest.len());
            let word = rest[idx + open_len..inner_probe_end]
                .trim()
                .trim_matches('-')
                .trim()
                .split_whitespace()
                .next()
                .unwrap_or("");
            let end_tag = match word {
                "comment" | "doc" => Some(("endcomment", true)),
                "raw" => Some(("endraw", false)),
                _ => None,
            };
            if let Some((end_tag, is_comment)) = end_tag {
                let block_end =
                    find_block_end(rest, idx + 2, end_tag).unwrap_or(rest.len());
                if is_comment {
                    job.append(&rest[idx..block_end], 0.0, pal.comment_format(font));
                } else {
                    push(job, &rest[idx..block_end], pal, font, pal.text);
                }
                rest = &rest[block_end..];
                continue;
            }
        }

        let Some(close_rel) = rest[idx..].find(close_pat) else {
            // Unterminated construct: colour the remainder as an expression.
            push(job, &rest[idx..idx + open_len], pal, font, pal.syn_delim);
            highlight_expr(&rest[idx + open_len..], !is_output, pal, font, job);
            break;
        };

        // Closing delimiter, including an optional whitespace-control dash.
        let mut inner_end = idx + close_rel;
        let mut close_len = 2;
        if inner_end > idx + open_len && rest[..inner_end].ends_with('-') {
            inner_end -= 1;
            close_len = 3;
        }
        let inner = &rest[idx + open_len..inner_end];

        push(job, &rest[idx..idx + open_len], pal, font, pal.syn_delim);
        highlight_expr(inner, !is_output, pal, font, job);
        push(job, &rest[inner_end..inner_end + close_len], pal, font, pal.syn_delim);
        rest = &rest[inner_end + close_len..];
    }
}

/// Find the end of a `{% comment %}`-style block: the end offset of the
/// matching `{% end_tag %}` construct starting the search at `from`.
fn find_block_end(rest: &str, from: usize, end_tag: &str) -> Option<usize> {
    let mut search = from;
    while let Some(rel) = rest[search..].find("{%") {
        let open = search + rel;
        let close = rest[open..].find("%}").map(|p| open + p + 2)?;
        let inner = rest[open + 2..close - 2].trim();
        let word = inner.trim_matches('-').trim();
        if word == end_tag || word.split_whitespace().next() == Some(end_tag) {
            return Some(close);
        }
        search = open + 2;
    }
    None
}

const EXPR_KEYWORDS: &[&str] = &[
    "true", "false", "nil", "blank", "empty", "and", "or", "not", "contains", "in", "by", "as",
    "with", "reversed", "limit", "offset", "cols",
];

const TAG_NAMES: &[&str] = &[
    "if", "unless", "elsif", "else", "endif", "endunless", "for", "endfor", "case", "when",
    "endcase", "assign", "capture", "endcapture", "cycle", "ifchanged", "endifchanged", "include",
    "render", "raw", "endraw", "comment", "endcomment", "doc", "enddoc", "increment", "decrement",
    "tablerow", "endtablerow", "break", "continue", "echo",
];

/// Highlight the inside of `{{ ... }}` / `{% ... %}`.
fn highlight_expr(src: &str, is_tag: bool, pal: &Palette, font: &FontId, job: &mut LayoutJob) {
    let cx = Chars::new(src);
    let n = cx.len();
    let mut i = 0usize;
    let mut first_word = true;
    let mut after_pipe = false;

    while i < n {
        let c = cx.get(i);
        if c.is_whitespace() {
            let start = i;
            while i < n && cx.get(i).is_whitespace() {
                i += 1;
            }
            push(job, cx.slice(start, i), pal, font, pal.text);
        } else if c == '"' || c == '\'' {
            let quote = c;
            let start = i;
            i += 1;
            while i < n {
                if cx.get(i) == '\\' {
                    i += 2;
                    continue;
                }
                if cx.get(i) == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            push(job, cx.slice(start, i), pal, font, pal.syn_string);
            after_pipe = false;
            first_word = false;
        } else if c.is_ascii_digit() {
            let start = i;
            while i < n && (cx.get(i).is_ascii_digit() || cx.get(i) == '.') {
                i += 1;
            }
            push(job, cx.slice(start, i), pal, font, pal.syn_number);
            after_pipe = false;
            first_word = false;
        } else if is_ident_start(c) {
            let start = i;
            while i < n && is_ident(cx.get(i)) {
                i += 1;
            }
            let word = cx.slice(start, i);
            let color = if after_pipe {
                pal.syn_filter
            } else if is_tag && first_word && TAG_NAMES.contains(&word) {
                pal.syn_tag
            } else if EXPR_KEYWORDS.contains(&word) {
                pal.syn_keyword
            } else {
                pal.syn_property
            };
            push(job, word, pal, font, color);
            after_pipe = false;
            first_word = false;
        } else if c == '|' {
            push_op(job, "|", pal, font);
            after_pipe = true;
            first_word = false;
            i += 1;
        } else if c == '=' && cx.get(i + 1) == '=' {
            push_op(job, "==", pal, font);
            i += 2;
        } else if c == '!' && cx.get(i + 1) == '=' {
            push_op(job, "!=", pal, font);
            i += 2;
        } else if (c == '>' || c == '<') && cx.get(i + 1) == '=' {
            push_op(job, cx.slice(i, i + 2), pal, font);
            i += 2;
        } else {
            let text = c.to_string();
            match c {
                '>' | '<' => push_op(job, &text, pal, font),
                '[' | ']' | '(' | ')' | '.' | ',' | ':' | '?' | '-' | '+' | '*' | '/' | '%'
                | '=' => push_punct(job, &text, pal, font),
                '#' => push(job, &text, pal, font, pal.syn_comment),
                _ => push(job, &text, pal, font, pal.text),
            }
            first_word = false;
            i += 1;
        }
    }
}

/// Highlight a plain-text run that may contain HTML markup.
fn highlight_markup(src: &str, pal: &Palette, font: &FontId, job: &mut LayoutJob) {
    let cx = Chars::new(src);
    let n = cx.len();
    let mut i = 0usize;
    let mut plain_start = 0usize;

    while i < n {
        if cx.get(i) == '<' {
            // comment?
            if cx.slice(i, n.min(i + 4)) == "<!--" {
                push(job, cx.slice(plain_start, i), pal, font, pal.text);
                let byte_start = cx.offsets[i];
                let end_byte = src[byte_start..]
                    .find("-->")
                    .map(|p| byte_start + p + 3)
                    .unwrap_or(src.len());
                let end = char_index_of_byte(&cx, end_byte);
                job.append(cx.slice(i, end), 0.0, pal.comment_format(font));
                i = end;
                plain_start = i;
                continue;
            }
            // tag?
            let next = cx.get(i + 1);
            if is_ident_start(next) || next == '/' || next == '!' {
                push(job, cx.slice(plain_start, i), pal, font, pal.text);
                i = highlight_markup_tag(&cx, i, pal, font, job);
                plain_start = i;
                continue;
            }
        }
        i += 1;
    }
    push(job, cx.slice(plain_start, n), pal, font, pal.text);
}

fn char_index_of_byte(cx: &Chars, byte: usize) -> usize {
    cx.offsets
        .iter()
        .position(|&off| off >= byte)
        .unwrap_or(cx.len())
}

/// Highlight `<tag attr="value">` starting at char index `start`.
fn highlight_markup_tag(
    cx: &Chars,
    start: usize,
    pal: &Palette,
    font: &FontId,
    job: &mut LayoutJob,
) -> usize {
    let n = cx.len();
    let mut i = start;

    push(job, "<", pal, font, pal.syn_delim);
    i += 1;
    if cx.get(i) == '/' || cx.get(i) == '!' {
        push(job, &cx.get(i).to_string(), pal, font, pal.syn_delim);
        i += 1;
    }

    // tag name
    let name_start = i;
    while i < n && (cx.get(i).is_ascii_alphanumeric() || matches!(cx.get(i), '-' | ':')) {
        i += 1;
    }
    if i > name_start {
        push(job, cx.slice(name_start, i), pal, font, pal.syn_html_tag);
    }

    // attributes until '>'
    while i < n {
        let c = cx.get(i);
        if c == '>' {
            push(job, ">", pal, font, pal.syn_delim);
            i += 1;
            break;
        }
        if c.is_whitespace() {
            let s = i;
            while i < n && cx.get(i).is_whitespace() {
                i += 1;
            }
            push(job, cx.slice(s, i), pal, font, pal.text);
            continue;
        }
        if c == '/' {
            push(job, "/", pal, font, pal.syn_delim);
            i += 1;
            continue;
        }
        if c == '=' {
            push_op(job, "=", pal, font);
            i += 1;
            continue;
        }
        if c == '"' || c == '\'' {
            let quote = c;
            let s = i;
            i += 1;
            while i < n && cx.get(i) != quote {
                i += 1;
            }
            if i < n {
                i += 1;
            }
            push(job, cx.slice(s, i), pal, font, pal.syn_string);
            continue;
        }
        if is_ident_start(c) {
            let s = i;
            while i < n && (is_ident(cx.get(i)) || matches!(cx.get(i), ':' | '.')) {
                i += 1;
            }
            push(job, cx.slice(s, i), pal, font, pal.syn_html_attr);
            continue;
        }
        push(job, &c.to_string(), pal, font, pal.text);
        i += 1;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Palette;

    #[test]
    fn job_text_matches_source() {
        let samples = [
            "Try it: edit the JSON, or write {% raw %}{{ \"liquid\" | upcase }}{% endraw %}\n     -> {{ \"liquid\" | upcase }}\n",
            "{% comment %}hidden{% endcomment %}visible {{ x | filter: \"y\" }}",
            "<p class=\"x\">Hello {{ name }}</p><!-- note -->{% if a > 1 %}z{% endif %}",
            "{{ 2 == 3 }} and {% for i in (1..3) %}{{ i }}{% endfor %}",
            "{% if %}", // unterminated construct
            "plain text only",
            "ünïcödé {{ emoji }} {{ 'ünïcödé' }}",
        ];
        let pal = Palette::dark();
        let font = FontId::new(14.0, eframe::egui::FontFamily::Monospace);
        for text in samples {
            for lang in [Lang::Liquid, Lang::Json, Lang::Plain] {
                let job = highlight(text, lang, &pal, &font);
                assert_eq!(
                    job.text, text,
                    "job text differs from source for lang {lang:?}: {text:?}"
                );
            }
        }
    }

    #[test]
    fn comments_and_dashes() {
        let pal = Palette::dark();
        let font = FontId::new(14.0, eframe::egui::FontFamily::Monospace);

        // {%- comment -%} … {%- endcomment -%} must be comment-coloured.
        let text = "a {%- comment -%}hidden{%- endcomment -%} b";
        let job = highlight(text, Lang::Liquid, &pal, &font);
        assert_eq!(job.text, text);
        let block = "{%- comment -%}hidden{%- endcomment -%}";
        let start = text.find(block).unwrap();
        for s in &job.sections {
            let (a, b) = (s.byte_range.start.0, s.byte_range.end.0);
            if a < start + block.len() && b > start {
                assert_eq!(s.format.color, pal.syn_comment, "comment block colour");
            }
        }

        // {{- x -}} keeps the dashes in the delimiters.
        let text = "p {{- x -}} q";
        let job = highlight(text, Lang::Liquid, &pal, &font);
        assert_eq!(job.text, text);
        let mut joined = String::new();
        for s in &job.sections {
            if s.format.color == pal.syn_delim {
                joined.push_str(&job.text[s.byte_range.start.0..s.byte_range.end.0]);
            }
        }
        // "{{-" and "-}}" — both dashes belong to their delimiters.
        assert_eq!(joined, "{{--}}", "dashes belong to the delimiters");
    }

    #[test]
    fn raw_blocks_stay_plain() {
        let text = "a {% raw %}{{ x }}{% endraw %} b";
        let pal = Palette::dark();
        let font = FontId::new(14.0, eframe::egui::FontFamily::Monospace);
        let job = highlight(text, Lang::Liquid, &pal, &font);
        assert_eq!(job.text, text);

        // Everything inside the raw block must use the plain text colour.
        let block_start = text.find("{% raw %}").unwrap();
        let block_end = text.find("{% endraw %}").unwrap() + "{% endraw %}".len();
        let mut covered = 0;
        for s in &job.sections {
            let (start, end) = (s.byte_range.start.0, s.byte_range.end.0);
            if start < block_end && end > block_start {
                assert_eq!(s.format.color, pal.text, "raw block must stay plain");
                covered += end.min(block_end) - start.max(block_start);
            }
        }
        assert_eq!(covered, block_end - block_start, "raw block must be fully covered");
    }
}
