//! Pure-Rust syntax highlighting and code-folding for the GPUI code editors.
//!
//! Produces exact UTF-8 byte spans for JSON, Liquid (including inline HTML,
//! comments, raw blocks, and whitespace-control dashes), and plain text, and
//! plugs directly into `gpui-component`'s [`InputHighlighter`] seam.

use std::ops::Range;
use std::rc::Rc;

use gpui::{Context, HighlightStyle, SharedString, Window};
use gpui_component::input::{
    EditorState, FoldRange, HighlightStyleResolver, InputEdit, InputHighlighter,
    InputHighlighterFactory,
};
use ropey::Rope;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Json,
    Liquid,
    Xml,
    Csv,
    Plain,
}

impl Lang {
    pub fn as_str(&self) -> &'static str {
        match self {
            Lang::Json => "json",
            Lang::Liquid => "liquid",
            Lang::Xml => "xml",
            Lang::Csv => "csv",
            Lang::Plain => "plain",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "json" => Some(Lang::Json),
            "liquid" => Some(Lang::Liquid),
            "xml" => Some(Lang::Xml),
            "csv" => Some(Lang::Csv),
            "plain" | "text" | "txt" => Some(Lang::Plain),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TokenKind {
    Plain,
    Comment,
    String,
    Number,
    Keyword,
    Tag,
    Filter,
    Property,
    Operator,
    Punct,
    Delim,
    HtmlTag,
    HtmlAttr,
}

impl TokenKind {
    /// Semantic scope name resolved against `gpui_component::highlighter::SyntaxColors`.
    pub fn scope_name(&self) -> Option<&'static str> {
        match self {
            TokenKind::Plain => None,
            TokenKind::Comment => Some("comment"),
            TokenKind::String => Some("string"),
            TokenKind::Number => Some("number"),
            TokenKind::Keyword => Some("keyword"),
            TokenKind::Tag => Some("tag"),
            TokenKind::Filter => Some("function"),
            TokenKind::Property => Some("property"),
            TokenKind::Operator => Some("operator"),
            TokenKind::Punct => Some("punctuation"),
            TokenKind::Delim => Some("punctuation.delimiter"),
            TokenKind::HtmlTag => Some("type"),
            TokenKind::HtmlAttr => Some("attribute"),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Span {
    pub range: Range<usize>,
    pub kind: TokenKind,
}

/// Tokenize `text` into ordered, contiguous, non-overlapping byte spans
/// covering `0..text.len()`.
pub fn tokenize(text: &str, lang: Lang) -> Vec<Span> {
    if text.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    match lang {
        Lang::Plain => push_span(&mut out, 0..text.len(), TokenKind::Plain),
        Lang::Json => {
            let cx = Chars::new(text, 0);
            highlight_json(&cx, &mut out);
        }
        Lang::Liquid => highlight_liquid(text, 0, &mut out),
        Lang::Xml => highlight_xml(text, &mut out),
        Lang::Csv => highlight_csv(text, &mut out),
    }
    out
}

/// Create the custom `InputHighlighterFactory` wired into every GPUI `EditorState`.
pub fn highlighter_factory() -> InputHighlighterFactory {
    Rc::new(|language: &str| {
        Lang::from_name(language)
            .map(|lang| Box::new(LiquidInputHighlighter::new(lang)) as Box<dyn InputHighlighter>)
    })
}

pub struct LiquidInputHighlighter {
    lang: Lang,
    spans: Vec<Span>,
}

impl LiquidInputHighlighter {
    pub fn new(lang: Lang) -> Self {
        Self {
            lang,
            spans: Vec::new(),
        }
    }
}

impl InputHighlighter for LiquidInputHighlighter {
    fn language(&self) -> SharedString {
        self.lang.as_str().into()
    }

    fn update(
        &mut self,
        _edit: Option<InputEdit>,
        text: &Rope,
        _folding: bool,
        _window: &mut Window,
        _cx: &mut Context<EditorState>,
    ) {
        let src = text.to_string();
        self.spans = tokenize(&src, self.lang);
    }

    fn update_batch(
        &mut self,
        edits: &[(InputEdit, Rope)],
        folding: bool,
        window: &mut Window,
        cx: &mut Context<EditorState>,
    ) {
        if let Some((edit, text)) = edits.last() {
            self.update(Some(*edit), text, folding, window, cx);
        }
    }

    fn styles(
        &self,
        range: &Range<usize>,
        resolver: &dyn HighlightStyleResolver,
    ) -> Vec<(Range<usize>, HighlightStyle)> {
        if range.is_empty() {
            return Vec::new();
        }
        if self.spans.is_empty() {
            return vec![(range.clone(), HighlightStyle::default())];
        }

        // Binary search to the first span whose end is > range.start.
        let start_idx = self.spans.partition_point(|s| s.range.end <= range.start);
        let mut out = Vec::new();
        let mut cursor = range.start;

        for span in &self.spans[start_idx..] {
            if span.range.start >= range.end {
                break;
            }
            let s = span.range.start.max(range.start);
            let e = span.range.end.min(range.end);
            if s > cursor {
                out.push((cursor..s, HighlightStyle::default()));
            }
            if e > s {
                let style = span
                    .kind
                    .scope_name()
                    .and_then(|name| resolver.style(name))
                    .unwrap_or_default();
                out.push((s..e, style));
                cursor = e;
            }
        }

        if cursor < range.end {
            out.push((cursor..range.end, HighlightStyle::default()));
        }
        out
    }

    fn fold_ranges(&self, text: &Rope) -> Vec<FoldRange> {
        let src = text.to_string();
        compute_fold_ranges(&src, self.lang)
    }
}

/// Compute multi-line fold candidates for JSON objects/arrays, XML elements, and Liquid block tags.
pub fn compute_fold_ranges(src: &str, lang: Lang) -> Vec<FoldRange> {
    match lang {
        Lang::Plain | Lang::Csv => Vec::new(),
        Lang::Json => json_fold_ranges(src),
        Lang::Liquid => liquid_fold_ranges(src),
        Lang::Xml => xml_fold_ranges(src),
    }
}

fn json_fold_ranges(src: &str) -> Vec<FoldRange> {
    let mut stack: Vec<(char, usize)> = Vec::new();
    let mut folds = Vec::new();
    let mut in_string = false;
    let mut escape = false;
    let mut line = 0usize;

    for ch in src.chars() {
        if ch == '\n' {
            line += 1;
            escape = false;
            continue;
        }
        if in_string {
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' | '[' => stack.push((ch, line)),
            '}' | ']' => {
                let expected = if ch == '}' { '{' } else { '[' };
                if let Some((open, start_line)) = stack.last().copied() {
                    if open == expected {
                        stack.pop();
                        if line > start_line {
                            folds.push(FoldRange {
                                start_line,
                                end_line: line,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    folds.sort_by_key(|f| (f.start_line, f.end_line));
    folds
}

fn liquid_fold_ranges(src: &str) -> Vec<FoldRange> {
    let mut stack: Vec<(&'static str, usize)> = Vec::new();
    let mut folds = Vec::new();
    let mut line = 0usize;
    let mut rest = src;

    while let Some(idx) = rest.find("{%") {
        line += rest[..idx].bytes().filter(|&b| b == b'\n').count();
        let Some(close_rel) = rest[idx..].find("%}") else {
            break;
        };
        let tag_end = idx + close_rel + 2;
        let inner = rest[idx + 2..idx + close_rel]
            .trim()
            .trim_matches('-')
            .trim();
        let word = inner.split_whitespace().next().unwrap_or("");
        match word {
            "if" => stack.push(("endif", line)),
            "unless" => stack.push(("endunless", line)),
            "for" => stack.push(("endfor", line)),
            "case" => stack.push(("endcase", line)),
            "capture" => stack.push(("endcapture", line)),
            "comment" => stack.push(("endcomment", line)),
            "raw" => stack.push(("endraw", line)),
            "tablerow" => stack.push(("endtablerow", line)),
            "ifchanged" => stack.push(("endifchanged", line)),
            "endif" | "endunless" | "endfor" | "endcase" | "endcapture" | "endcomment"
            | "endraw" | "endtablerow" | "endifchanged" => {
                if let Some(pos) = stack.iter().rposition(|(end, _)| *end == word) {
                    let (_, start_line) = stack.remove(pos);
                    if line > start_line {
                        folds.push(FoldRange {
                            start_line,
                            end_line: line,
                        });
                    }
                }
            }
            _ => {}
        }
        line += rest[idx..tag_end].bytes().filter(|&b| b == b'\n').count();
        rest = &rest[tag_end..];
    }

    folds.sort_by_key(|f| (f.start_line, f.end_line));
    folds
}

// ---------------------------------------------------------------------------
// char-index helpers (safe for multi-byte UTF-8 text)
// ---------------------------------------------------------------------------

struct Chars<'a> {
    src: &'a str,
    base_offset: usize,
    chars: Vec<char>,
    /// Byte offset of each char relative to `src`, plus a final entry for `src.len()`.
    offsets: Vec<usize>,
}

impl<'a> Chars<'a> {
    fn new(src: &'a str, base_offset: usize) -> Self {
        let mut chars = Vec::new();
        let mut offsets = Vec::new();
        for (byte, ch) in src.char_indices() {
            offsets.push(byte);
            chars.push(ch);
        }
        offsets.push(src.len());
        Chars {
            src,
            base_offset,
            chars,
            offsets,
        }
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

    fn byte_range(&self, from: usize, to: usize) -> Range<usize> {
        let a = self.offsets.get(from).copied().unwrap_or(self.src.len());
        let b = self.offsets.get(to).copied().unwrap_or(self.src.len()).max(a);
        (self.base_offset + a)..(self.base_offset + b)
    }
}

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------

fn push_span(out: &mut Vec<Span>, range: Range<usize>, kind: TokenKind) {
    if range.is_empty() {
        return;
    }
    if let Some(last) = out.last_mut() {
        if last.kind == kind && last.range.end == range.start {
            last.range.end = range.end;
            return;
        }
    }
    out.push(Span { range, kind });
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

fn highlight_json(cx: &Chars, out: &mut Vec<Span>) {
    let n = cx.len();
    let mut i = 0usize;
    while i < n {
        let c = cx.get(i);
        if c.is_whitespace() {
            let start = i;
            while i < n && cx.get(i).is_whitespace() {
                i += 1;
            }
            push_span(out, cx.byte_range(start, i), TokenKind::Plain);
        } else if c == '"' {
            // string — a key if the next non-space char is ':'
            let start = i;
            i += 1;
            while i < n {
                if cx.get(i) == '\\' {
                    i = (i + 2).min(n);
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
            let kind = if is_key {
                TokenKind::Filter
            } else {
                TokenKind::String
            };
            push_span(out, cx.byte_range(start, i), kind);
        } else if c == '-' || c.is_ascii_digit() {
            let start = i;
            while i < n
                && (cx.get(i).is_ascii_digit()
                    || matches!(cx.get(i), '-' | '+' | '.' | 'e' | 'E'))
            {
                i += 1;
            }
            push_span(out, cx.byte_range(start, i), TokenKind::Number);
        } else if c.is_ascii_alphabetic() {
            let start = i;
            while i < n && cx.get(i).is_ascii_alphabetic() {
                i += 1;
            }
            let word = cx.slice(start, i);
            let kind = match word {
                "true" | "false" | "null" => TokenKind::Keyword,
                _ => TokenKind::Property,
            };
            push_span(out, cx.byte_range(start, i), kind);
        } else {
            let kind = match c {
                '{' | '}' | '[' | ']' => TokenKind::Punct,
                ':' | ',' => TokenKind::Operator,
                _ => TokenKind::Plain,
            };
            push_span(out, cx.byte_range(i, i + 1), kind);
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Liquid
// ---------------------------------------------------------------------------

fn highlight_liquid(src: &str, mut base: usize, out: &mut Vec<Span>) {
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
            highlight_markup(rest, base, out);
            break;
        };

        if idx > 0 {
            highlight_markup(&rest[..idx], base, out);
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
                .split_whitespace()
                .next()
                .unwrap_or("");
            let end_tag = match word {
                "comment" => Some(("endcomment", true)),
                "doc" => Some(("enddoc", true)),
                "raw" => Some(("endraw", false)),
                _ => None,
            };
            if let Some((end_tag, is_comment)) = end_tag {
                let block_end =
                    find_block_end(rest, idx + 2, end_tag).unwrap_or(rest.len());
                let kind = if is_comment {
                    TokenKind::Comment
                } else {
                    TokenKind::Plain
                };
                push_span(out, (base + idx)..(base + block_end), kind);
                base += block_end;
                rest = &rest[block_end..];
                continue;
            }
        }

        let Some(close_rel) = rest[idx..].find(close_pat) else {
            // Unterminated construct: colour the remainder as an expression.
            push_span(
                out,
                (base + idx)..(base + idx + open_len),
                TokenKind::Delim,
            );
            highlight_expr(
                &rest[idx + open_len..],
                base + idx + open_len,
                !is_output,
                out,
            );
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

        push_span(
            out,
            (base + idx)..(base + idx + open_len),
            TokenKind::Delim,
        );
        highlight_expr(inner, base + idx + open_len, !is_output, out);
        push_span(
            out,
            (base + inner_end)..(base + inner_end + close_len),
            TokenKind::Delim,
        );

        let advance = inner_end + close_len;
        base += advance;
        rest = &rest[advance..];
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
    "true", "false", "nil", "null", "blank", "empty", "and", "or", "not", "contains", "in", "by",
    "as", "with", "reversed", "limit", "offset", "cols",
];

const TAG_NAMES: &[&str] = &[
    "if", "unless", "elsif", "else", "endif", "endunless", "for", "endfor", "case", "when",
    "endcase", "assign", "capture", "endcapture", "cycle", "ifchanged", "endifchanged", "include",
    "render", "raw", "endraw", "comment", "endcomment", "doc", "enddoc", "increment", "decrement",
    "tablerow", "endtablerow", "break", "continue", "echo", "liquid",
];

/// Highlight the inside of `{{ ... }}` / `{% ... %}`.
fn highlight_expr(src: &str, base: usize, is_tag: bool, out: &mut Vec<Span>) {
    let cx = Chars::new(src, base);
    let n = cx.len();
    let mut i = 0usize;
    let mut first_word = true;
    let mut is_liquid_block = false;
    let mut after_pipe = false;

    while i < n {
        let c = cx.get(i);
        if c.is_whitespace() {
            let start = i;
            let mut saw_newline = false;
            while i < n && cx.get(i).is_whitespace() {
                if cx.get(i) == '\n' || cx.get(i) == '\r' {
                    saw_newline = true;
                }
                i += 1;
            }
            push_span(out, cx.byte_range(start, i), TokenKind::Plain);
            if is_liquid_block && saw_newline {
                first_word = true;
                after_pipe = false;
            }
        } else if is_liquid_block && first_word && c == '#' {
            let start = i;
            while i < n && cx.get(i) != '\n' && cx.get(i) != '\r' {
                i += 1;
            }
            push_span(out, cx.byte_range(start, i), TokenKind::Comment);
            first_word = false;
        } else if c == '"' || c == '\'' {
            let quote = c;
            let start = i;
            i += 1;
            while i < n {
                if cx.get(i) == '\\' {
                    i = (i + 2).min(n);
                    continue;
                }
                if cx.get(i) == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            push_span(out, cx.byte_range(start, i), TokenKind::String);
            after_pipe = false;
            first_word = false;
        } else if c.is_ascii_digit() {
            let start = i;
            while i < n && (cx.get(i).is_ascii_digit() || cx.get(i) == '.') {
                i += 1;
            }
            push_span(out, cx.byte_range(start, i), TokenKind::Number);
            after_pipe = false;
            first_word = false;
        } else if is_ident_start(c) {
            let start = i;
            while i < n && is_ident(cx.get(i)) {
                i += 1;
            }
            let word = cx.slice(start, i);
            let kind = if after_pipe {
                TokenKind::Filter
            } else if is_tag && first_word && TAG_NAMES.contains(&word) {
                if !is_liquid_block && word == "liquid" {
                    is_liquid_block = true;
                }
                TokenKind::Tag
            } else if EXPR_KEYWORDS.contains(&word) {
                TokenKind::Keyword
            } else {
                TokenKind::Property
            };
            push_span(out, cx.byte_range(start, i), kind);
            after_pipe = false;
            first_word = false;
        } else if c == '|' {
            push_span(out, cx.byte_range(i, i + 1), TokenKind::Operator);
            after_pipe = true;
            first_word = false;
            i += 1;
        } else if (c == '=' || c == '!' || c == '>' || c == '<') && cx.get(i + 1) == '=' {
            push_span(out, cx.byte_range(i, i + 2), TokenKind::Operator);
            first_word = false;
            i += 2;
        } else {
            let kind = match c {
                '>' | '<' => TokenKind::Operator,
                '[' | ']' | '(' | ')' | '.' | ',' | ':' | '?' | '-' | '+' | '*' | '/' | '%'
                | '=' => TokenKind::Punct,
                '#' => TokenKind::Comment,
                _ => TokenKind::Plain,
            };
            push_span(out, cx.byte_range(i, i + 1), kind);
            first_word = false;
            i += 1;
        }
    }
}

/// Highlight a plain-text run that may contain HTML markup.
fn highlight_markup(src: &str, base: usize, out: &mut Vec<Span>) {
    let cx = Chars::new(src, base);
    let n = cx.len();
    let mut i = 0usize;
    let mut plain_start = 0usize;

    while i < n {
        if cx.get(i) == '<' {
            // comment?
            if cx.slice(i, n.min(i + 4)) == "<!--" {
                push_span(out, cx.byte_range(plain_start, i), TokenKind::Plain);
                let byte_start = cx.offsets[i];
                let end_byte = src[byte_start..]
                    .find("-->")
                    .map(|p| byte_start + p + 3)
                    .unwrap_or(src.len());
                let end = char_index_of_byte(&cx, end_byte);
                push_span(out, cx.byte_range(i, end), TokenKind::Comment);
                i = end;
                plain_start = i;
                continue;
            }
            // tag?
            let next = cx.get(i + 1);
            if is_ident_start(next) || next == '/' || next == '!' {
                push_span(out, cx.byte_range(plain_start, i), TokenKind::Plain);
                i = highlight_markup_tag(&cx, i, out);
                plain_start = i;
                continue;
            }
        }
        i += 1;
    }
    push_span(out, cx.byte_range(plain_start, n), TokenKind::Plain);
}

fn char_index_of_byte(cx: &Chars, byte: usize) -> usize {
    cx.offsets
        .iter()
        .position(|&off| off >= byte)
        .unwrap_or(cx.len())
}

/// Highlight `<tag attr="value">` starting at char index `start`.
fn highlight_markup_tag(cx: &Chars, start: usize, out: &mut Vec<Span>) -> usize {
    let n = cx.len();
    let mut i = start;

    push_span(out, cx.byte_range(i, i + 1), TokenKind::Delim);
    i += 1;
    if cx.get(i) == '/' || cx.get(i) == '!' {
        push_span(out, cx.byte_range(i, i + 1), TokenKind::Delim);
        i += 1;
    }

    // tag name
    let name_start = i;
    while i < n && (cx.get(i).is_ascii_alphanumeric() || matches!(cx.get(i), '-' | ':')) {
        i += 1;
    }
    if i > name_start {
        push_span(out, cx.byte_range(name_start, i), TokenKind::HtmlTag);
    }

    // attributes until '>'
    while i < n {
        let c = cx.get(i);
        if c == '>' {
            push_span(out, cx.byte_range(i, i + 1), TokenKind::Delim);
            i += 1;
            break;
        }
        if c.is_whitespace() {
            let s = i;
            while i < n && cx.get(i).is_whitespace() {
                i += 1;
            }
            push_span(out, cx.byte_range(s, i), TokenKind::Plain);
            continue;
        }
        if c == '/' {
            push_span(out, cx.byte_range(i, i + 1), TokenKind::Delim);
            i += 1;
            continue;
        }
        if c == '=' {
            push_span(out, cx.byte_range(i, i + 1), TokenKind::Operator);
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
            push_span(out, cx.byte_range(s, i), TokenKind::String);
            continue;
        }
        if is_ident_start(c) {
            let s = i;
            while i < n && (is_ident(cx.get(i)) || matches!(cx.get(i), ':' | '.')) {
                i += 1;
            }
            push_span(out, cx.byte_range(s, i), TokenKind::HtmlAttr);
            continue;
        }
        push_span(out, cx.byte_range(i, i + 1), TokenKind::Plain);
        i += 1;
    }
    i
}

/// Highlight XML documents: declarations, comments, CDATA, tags, attributes, and entities.
fn highlight_xml(src: &str, out: &mut Vec<Span>) {
    let cx = Chars::new(src, 0);
    let n = cx.len();
    let mut i = 0usize;
    let mut plain_start = 0usize;

    while i < n {
        let c = cx.get(i);
        if c == '<' {
            let byte_i = cx.offsets[i];
            if src[byte_i..].starts_with("<!--") {
                push_span(out, cx.byte_range(plain_start, i), TokenKind::Plain);
                let end_byte = src[byte_i + 4..]
                    .find("-->")
                    .map(|p| byte_i + 4 + p + 3)
                    .unwrap_or(src.len());
                let end = char_index_of_byte(&cx, end_byte);
                push_span(out, cx.byte_range(i, end), TokenKind::Comment);
                i = end;
                plain_start = i;
                continue;
            }
            if src[byte_i..].starts_with("<![CDATA[") {
                push_span(out, cx.byte_range(plain_start, i), TokenKind::Plain);
                let open_end = char_index_of_byte(&cx, byte_i + 9);
                push_span(out, cx.byte_range(i, open_end), TokenKind::Delim);
                if let Some(close_rel) = src[byte_i + 9..].find("]]>") {
                    let body_end = char_index_of_byte(&cx, byte_i + 9 + close_rel);
                    let close_end = char_index_of_byte(&cx, byte_i + 9 + close_rel + 3);
                    push_span(out, cx.byte_range(open_end, body_end), TokenKind::String);
                    push_span(out, cx.byte_range(body_end, close_end), TokenKind::Delim);
                    i = close_end;
                } else {
                    push_span(out, cx.byte_range(open_end, n), TokenKind::String);
                    i = n;
                }
                plain_start = i;
                continue;
            }
            if src[byte_i..].starts_with("<?") {
                push_span(out, cx.byte_range(plain_start, i), TokenKind::Plain);
                i = highlight_xml_pi(&cx, i, out);
                plain_start = i;
                continue;
            }
            let next = cx.get(i + 1);
            if next.is_alphabetic() || matches!(next, '/' | '!' | '_' | ':') {
                push_span(out, cx.byte_range(plain_start, i), TokenKind::Plain);
                i = highlight_markup_tag(&cx, i, out);
                plain_start = i;
                continue;
            }
        } else if c == '&' {
            let mut j = i + 1;
            while j < n && j - i <= 12 {
                let ch = cx.get(j);
                if ch == ';' {
                    if j > i + 1 {
                        push_span(out, cx.byte_range(plain_start, i), TokenKind::Plain);
                        push_span(out, cx.byte_range(i, j + 1), TokenKind::Keyword);
                        i = j + 1;
                        plain_start = i;
                    }
                    break;
                }
                if !(ch.is_ascii_alphanumeric() || ch == '#') {
                    break;
                }
                j += 1;
            }
            if plain_start == i {
                continue;
            }
        }
        i += 1;
    }

    push_span(out, cx.byte_range(plain_start, n), TokenKind::Plain);
}

fn highlight_xml_pi(cx: &Chars, start: usize, out: &mut Vec<Span>) -> usize {
    let n = cx.len();
    let mut i = start;
    push_span(out, cx.byte_range(i, (i + 2).min(n)), TokenKind::Delim);
    i = (i + 2).min(n);

    let name_start = i;
    while i < n && (cx.get(i).is_ascii_alphanumeric() || matches!(cx.get(i), '-' | '_' | ':')) {
        i += 1;
    }
    if i > name_start {
        push_span(out, cx.byte_range(name_start, i), TokenKind::Keyword);
    }

    while i < n {
        if cx.get(i) == '?' && cx.get(i + 1) == '>' {
            push_span(out, cx.byte_range(i, i + 2), TokenKind::Delim);
            return i + 2;
        }
        let c = cx.get(i);
        if c.is_whitespace() {
            let s = i;
            while i < n && cx.get(i).is_whitespace() {
                i += 1;
            }
            push_span(out, cx.byte_range(s, i), TokenKind::Plain);
        } else if c == '=' {
            push_span(out, cx.byte_range(i, i + 1), TokenKind::Operator);
            i += 1;
        } else if c == '"' || c == '\'' {
            let quote = c;
            let s = i;
            i += 1;
            while i < n && cx.get(i) != quote {
                i += 1;
            }
            if i < n {
                i += 1;
            }
            push_span(out, cx.byte_range(s, i), TokenKind::String);
        } else if is_ident_start(c) {
            let s = i;
            while i < n && (is_ident(cx.get(i)) || matches!(cx.get(i), ':' | '.')) {
                i += 1;
            }
            push_span(out, cx.byte_range(s, i), TokenKind::HtmlAttr);
        } else {
            push_span(out, cx.byte_range(i, i + 1), TokenKind::Plain);
            i += 1;
        }
    }
    i
}

fn xml_fold_ranges(src: &str) -> Vec<FoldRange> {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut i = 0usize;
    let mut line = 0usize;
    let mut stack: Vec<(String, usize)> = Vec::new();
    let mut folds = Vec::new();

    while i < n {
        let b = bytes[i];
        if b == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if b != b'<' {
            i += 1;
            continue;
        }

        if src[i..].starts_with("<!--") {
            let end = src[i + 4..].find("-->").map(|p| i + 4 + p + 3).unwrap_or(n);
            line += src[i..end].bytes().filter(|&x| x == b'\n').count();
            i = end;
            continue;
        }
        if src[i..].starts_with("<![CDATA[") {
            let end = src[i + 9..].find("]]>").map(|p| i + 9 + p + 3).unwrap_or(n);
            line += src[i..end].bytes().filter(|&x| x == b'\n').count();
            i = end;
            continue;
        }
        if src[i..].starts_with("<?") {
            let end = src[i + 2..].find("?>").map(|p| i + 2 + p + 2).unwrap_or(n);
            line += src[i..end].bytes().filter(|&x| x == b'\n').count();
            i = end;
            continue;
        }
        if src[i..].starts_with("<!") {
            let end = src[i + 2..].find('>').map(|p| i + 2 + p + 1).unwrap_or(n);
            line += src[i..end].bytes().filter(|&x| x == b'\n').count();
            i = end;
            continue;
        }

        let start_line = line;
        // Scan until '>' respecting quotes.
        let mut j = i + 1;
        let mut quote: Option<u8> = None;
        while j < n {
            let ch = bytes[j];
            if ch == b'\n' {
                line += 1;
            }
            if let Some(q) = quote {
                if ch == q {
                    quote = None;
                }
            } else if ch == b'"' || ch == b'\'' {
                quote = Some(ch);
            } else if ch == b'>' {
                j += 1;
                break;
            }
            j += 1;
        }

        let tag = &src[i..j];
        if let Some(rest) = tag.strip_prefix("</").and_then(|s| s.strip_suffix('>')) {
            let name = rest.trim();
            if let Some(pos) = stack.iter().rposition(|(open, _)| open == name) {
                let (_, open_line) = stack.remove(pos);
                if line > open_line {
                    folds.push(FoldRange {
                        start_line: open_line,
                        end_line: line,
                    });
                }
            }
        } else if let Some(inner) = tag.strip_prefix('<').and_then(|s| s.strip_suffix('>')) {
            let self_closing = inner.trim_end().ends_with('/');
            if !self_closing {
                let name = inner
                    .split(|c: char| c.is_whitespace())
                    .next()
                    .unwrap_or("");
                if !name.is_empty() {
                    stack.push((name.to_string(), start_line));
                }
            }
        }
        i = j;
    }

    folds.sort_by_key(|f| (f.start_line, f.end_line));
    folds
}

/// Highlight CSV (and pretty-printed pipe-aligned CSV tables).
fn highlight_csv(src: &str, out: &mut Vec<Span>) {
    // Check whether this is an aligned table produced by CsvPrettyStyle::Table.
    let mut line_slices = src.split_inclusive('\n');
    let first_line = line_slices.next();
    let second_line = line_slices.next();
    let is_pipe_table = first_line.is_some()
        && second_line.is_some_and(|l| {
            let trimmed = l.trim_end_matches(['\r', '\n']);
            !trimmed.is_empty()
                && trimmed.contains("-+-")
                && trimmed.bytes().all(|b| b == b'-' || b == b'+')
        });

    if is_pipe_table {
        highlight_csv_table(src, out);
        return;
    }

    let delim = crate::output_format::detect_csv_delimiter_char(src);
    let mut offset = 0usize;
    let mut row_idx = 0usize;
    let mut chars = src.char_indices().peekable();

    while let Some((start, ch)) = chars.next() {
        if ch == '"' {
            let mut end = src.len();
            while let Some((ni, nc)) = chars.next() {
                if nc == '"' {
                    if let Some(&(_, '"')) = chars.peek() {
                        chars.next();
                    } else {
                        end = ni + nc.len_utf8();
                        break;
                    }
                }
            }
            let kind = if row_idx == 0 {
                TokenKind::Tag
            } else {
                TokenKind::String
            };
            push_span(out, start..end, kind);
            offset = end;
        } else if ch == delim {
            let end = start + ch.len_utf8();
            push_span(out, start..end, TokenKind::Operator);
            offset = end;
        } else if ch == '\r' || ch == '\n' {
            let mut end = start + ch.len_utf8();
            if ch == '\r' {
                if let Some(&(ni, '\n')) = chars.peek() {
                    chars.next();
                    end = ni + 1;
                }
            }
            push_span(out, start..end, TokenKind::Plain);
            offset = end;
            row_idx += 1;
        } else {
            let mut end = start + ch.len_utf8();
            while let Some(&(ni, nc)) = chars.peek() {
                if nc == delim || nc == '\r' || nc == '\n' || nc == '"' {
                    break;
                }
                chars.next();
                end = ni + nc.len_utf8();
            }
            let cell = &src[start..end];
            let kind = if row_idx == 0 {
                TokenKind::Tag
            } else {
                classify_csv_cell(cell)
            };
            push_span(out, start..end, kind);
            offset = end;
        }
    }

    if offset < src.len() {
        push_span(out, offset..src.len(), TokenKind::Plain);
    }
}

fn highlight_csv_table(src: &str, out: &mut Vec<Span>) {
    let mut offset = 0usize;
    for (line_idx, raw_line) in src.split_inclusive('\n').enumerate() {
        let content_len = raw_line.trim_end_matches(['\r', '\n']).len();
        let line_start = offset;
        let content = &raw_line[..content_len];

        if line_idx == 1 {
            push_span(out, line_start..line_start + content_len, TokenKind::Delim);
        } else {
            let mut cursor = 0usize;
            for (idx, ch) in content.char_indices() {
                if ch == '|' {
                    if idx > cursor {
                        let cell = &content[cursor..idx];
                        let kind = if line_idx == 0 {
                            TokenKind::Tag
                        } else {
                            classify_csv_cell(cell)
                        };
                        push_span(out, line_start + cursor..line_start + idx, kind);
                    }
                    push_span(
                        out,
                        line_start + idx..line_start + idx + 1,
                        TokenKind::Operator,
                    );
                    cursor = idx + 1;
                }
            }
            if cursor < content_len {
                let cell = &content[cursor..content_len];
                let kind = if line_idx == 0 {
                    TokenKind::Tag
                } else {
                    classify_csv_cell(cell)
                };
                push_span(
                    out,
                    line_start + cursor..line_start + content_len,
                    kind,
                );
            }
        }

        if content_len < raw_line.len() {
            push_span(
                out,
                line_start + content_len..line_start + raw_line.len(),
                TokenKind::Plain,
            );
        }
        offset += raw_line.len();
    }
}

fn classify_csv_cell(cell: &str) -> TokenKind {
    let t = cell.trim();
    if t.is_empty() {
        return TokenKind::Plain;
    }
    if matches!(
        t.to_ascii_lowercase().as_str(),
        "true" | "false" | "null" | "nil"
    ) {
        return TokenKind::Keyword;
    }
    let stripped = t
        .trim_start_matches(['$', '€', '£', '¥'])
        .trim_end_matches('%');
    if !stripped.is_empty() && stripped.replace(',', "").parse::<f64>().is_ok() {
        return TokenKind::Number;
    }
    TokenKind::Plain
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reconstruct(text: &str, spans: &[Span]) -> String {
        let mut cursor = 0;
        let mut out = String::new();
        for span in spans {
            assert_eq!(span.range.start, cursor, "gap or overlap in spans");
            assert!(span.range.end > span.range.start, "empty span");
            out.push_str(&text[span.range.clone()]);
            cursor = span.range.end;
        }
        assert_eq!(cursor, text.len(), "spans did not reach end of text");
        out
    }

    #[test]
    fn spans_preserve_source_text() {
        let samples = [
            "Try it: edit the JSON, or write {% raw %}{{ \"liquid\" | upcase }}{% endraw %}\n     -> {{ \"liquid\" | upcase }}\n",
            "{% comment %}hidden{% endcomment %}visible {{ x | filter: \"y\" }}",
            "<p class=\"x\">Hello {{ name }}</p><!-- note -->{% if a > 1 %}z{% endif %}",
            "{{ 2 == 3 }} and {% for i in (1..3) %}{{ i }}{% endfor %}",
            "{% if %}", // unterminated construct
            "plain text only",
            "ünïcödé {{ emoji }} {{ 'ünïcödé' }}",
            r#"{"key": "val", "num": -42.5e1, "bool": true, "nil": null}"#,
            "<?xml version=\"1.0\"?>\n<!-- hi -->\n<root id=\"1\"><item>A &amp; B</item><![CDATA[x]]></root>",
            "sku,name,price,active\nKB-01,\"Mech, Key\",129.0,true\nMS-07,Mouse,59.5,false\n",
            "sku   | name            | price\n------+-----------------+------\nKB-01 | Mechanical, Pro | 129.0\n",
        ];
        for text in samples {
            for lang in [Lang::Liquid, Lang::Json, Lang::Xml, Lang::Csv, Lang::Plain] {
                let spans = tokenize(text, lang);
                assert_eq!(
                    reconstruct(text, &spans),
                    text,
                    "reconstructed text differs for lang {lang:?}: {text:?}"
                );
            }
        }
    }

    #[test]
    fn xml_fold_ranges_match_nested_elements() {
        let xml = "<?xml version=\"1.0\"?>\n<order>\n  <items>\n    <item/>\n  </items>\n</order>";
        let folds = compute_fold_ranges(xml, Lang::Xml);
        assert_eq!(
            folds,
            vec![
                FoldRange {
                    start_line: 1,
                    end_line: 5
                },
                FoldRange {
                    start_line: 2,
                    end_line: 4
                },
            ]
        );
    }

    #[test]
    fn comments_and_dashes() {
        // {%- comment -%} … {%- endcomment -%} must be comment-coloured.
        let text = "a {%- comment -%}hidden{%- endcomment -%} b";
        let spans = tokenize(text, Lang::Liquid);
        assert_eq!(reconstruct(text, &spans), text);
        let block = "{%- comment -%}hidden{%- endcomment -%}";
        let start = text.find(block).unwrap();
        for s in &spans {
            if s.range.start < start + block.len() && s.range.end > start {
                assert_eq!(s.kind, TokenKind::Comment, "comment block token kind");
            }
        }

        // {{- x -}} keeps the dashes in the delimiters.
        let text = "p {{- x -}} q";
        let spans = tokenize(text, Lang::Liquid);
        assert_eq!(reconstruct(text, &spans), text);
        let mut joined = String::new();
        for s in &spans {
            if s.kind == TokenKind::Delim {
                joined.push_str(&text[s.range.clone()]);
            }
        }
        assert_eq!(joined, "{{--}}", "dashes belong to the delimiters");
    }

    #[test]
    fn raw_blocks_stay_plain() {
        let text = "a {% raw %}{{ x }}{% endraw %} b";
        let spans = tokenize(text, Lang::Liquid);
        assert_eq!(reconstruct(text, &spans), text);

        let block_start = text.find("{% raw %}").unwrap();
        let block_end = text.find("{% endraw %}").unwrap() + "{% endraw %}".len();
        let mut covered = 0;
        for s in &spans {
            if s.range.start < block_end && s.range.end > block_start {
                assert_eq!(s.kind, TokenKind::Plain, "raw block must stay plain");
                covered += s.range.end.min(block_end) - s.range.start.max(block_start);
            }
        }
        assert_eq!(
            covered,
            block_end - block_start,
            "raw block must be fully covered"
        );
    }

    #[test]
    fn fold_ranges_detect_json_and_liquid_blocks() {
        let json = "{\n  \"items\": [\n    1,\n    2\n  ]\n}";
        let j_folds = compute_fold_ranges(json, Lang::Json);
        assert_eq!(j_folds.len(), 2);
        assert_eq!(j_folds[0].start_line, 0);
        assert_eq!(j_folds[0].end_line, 5);
        assert_eq!(j_folds[1].start_line, 1);
        assert_eq!(j_folds[1].end_line, 4);

        let liq = "{% if ok %}\n  {% for x in xs %}\n    {{ x }}\n  {% endfor %}\n{% endif %}";
        let l_folds = compute_fold_ranges(liq, Lang::Liquid);
        assert_eq!(l_folds.len(), 2);
        assert_eq!(l_folds[0].start_line, 0);
        assert_eq!(l_folds[0].end_line, 4);
        assert_eq!(l_folds[1].start_line, 1);
        assert_eq!(l_folds[1].end_line, 3);
    }
}

