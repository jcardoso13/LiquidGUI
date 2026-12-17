//! Output format selection (`TXT`, `CSV`, `JSON`, `XML`) and pretty-printing.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::highlight::Lang;

/// Supported rendered output formats in the Output pane.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug, Default)]
pub enum OutputFormat {
    #[default]
    Txt,
    Csv,
    Json,
    Xml,
}

impl OutputFormat {
    pub const ALL: [Self; 4] = [Self::Txt, Self::Csv, Self::Json, Self::Xml];

    pub fn label(self) -> &'static str {
        match self {
            Self::Txt => "TXT",
            Self::Csv => "CSV",
            Self::Json => "JSON",
            Self::Xml => "XML",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Txt => "Plain text",
            Self::Csv => "Delimited values",
            Self::Json => "JSON document",
            Self::Xml => "XML document",
        }
    }

    pub fn default_filename(self) -> &'static str {
        match self {
            Self::Txt => "output.txt",
            Self::Csv => "output.csv",
            Self::Json => "output.json",
            Self::Xml => "output.xml",
        }
    }

    pub fn lang(self) -> Lang {
        match self {
            Self::Txt => Lang::Plain,
            Self::Csv => Lang::Csv,
            Self::Json => Lang::Json,
            Self::Xml => Lang::Xml,
        }
    }

    pub fn supports_folding(self) -> bool {
        matches!(self, Self::Json | Self::Xml)
    }
}

/// Indentation unit for structured pretty-printers (JSON and XML).
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug, Default)]
pub enum IndentStyle {
    #[default]
    Spaces2,
    Spaces4,
    Tab,
}

impl IndentStyle {
    pub const ALL: [Self; 3] = [Self::Spaces2, Self::Spaces4, Self::Tab];

    pub fn label(self) -> &'static str {
        match self {
            Self::Spaces2 => "2 spaces",
            Self::Spaces4 => "4 spaces",
            Self::Tab => "Tab",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Spaces2 => "2sp",
            Self::Spaces4 => "4sp",
            Self::Tab => "tab",
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            Self::Spaces2 => "  ",
            Self::Spaces4 => "    ",
            Self::Tab => "\t",
        }
    }
}

/// Visual presentation when pretty-printing CSV output.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug, Default)]
pub enum CsvPrettyStyle {
    #[default]
    Table,
    AlignedCsv,
}

impl CsvPrettyStyle {
    pub const ALL: [Self; 2] = [Self::Table, Self::AlignedCsv];

    pub fn label(self) -> &'static str {
        match self {
            Self::Table => "Aligned table (|)",
            Self::AlignedCsv => "Aligned CSV",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Table => "Table",
            Self::AlignedCsv => "Aligned",
        }
    }
}

/// Delimiter strategy for CSV parsing and pretty-printing.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug, Default)]
pub enum CsvDelimiter {
    #[default]
    Auto,
    Comma,
    Semicolon,
    Tab,
}

impl CsvDelimiter {
    pub const ALL: [Self; 4] = [Self::Auto, Self::Comma, Self::Semicolon, Self::Tab];

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto-detect",
            Self::Comma => "Comma (,)",
            Self::Semicolon => "Semicolon (;)",
            Self::Tab => "Tab (\\t)",
        }
    }
}

/// User-configurable pretty-print options persisted across sessions.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct OutputPrettyOptions {
    pub enabled: bool,
    pub indent: IndentStyle,
    pub json_sort_keys: bool,
    pub xml_self_close_empty: bool,
    pub csv_style: CsvPrettyStyle,
    pub csv_delimiter: CsvDelimiter,
    pub txt_collapse_blank_lines: bool,
}

impl Default for OutputPrettyOptions {
    fn default() -> Self {
        Self {
            enabled: true,
            indent: IndentStyle::Spaces2,
            json_sort_keys: false,
            xml_self_close_empty: true,
            csv_style: CsvPrettyStyle::Table,
            csv_delimiter: CsvDelimiter::Auto,
            txt_collapse_blank_lines: true,
        }
    }
}

/// Result of applying an [`OutputFormat`] and [`OutputPrettyOptions`] to raw rendered output.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormattedOutput {
    pub text: String,
    pub warning: Option<String>,
    pub detail: Option<String>,
}

/// Formats `raw` according to `format` and `opts`.
///
/// If parsing fails (for example, `Json` or `Xml` is selected while the rendered
/// template output is not valid JSON/XML), this gracefully returns `raw` intact
/// alongside a non-fatal `warning`.
pub fn format_output(
    raw: &str,
    format: OutputFormat,
    opts: &OutputPrettyOptions,
) -> FormattedOutput {
    if raw.trim().is_empty() {
        return FormattedOutput {
            text: if opts.enabled && matches!(format, OutputFormat::Txt) {
                String::new()
            } else {
                raw.to_string()
            },
            warning: None,
            detail: None,
        };
    }

    match format {
        OutputFormat::Txt => format_txt(raw, opts),
        OutputFormat::Json => format_json(raw, opts),
        OutputFormat::Xml => format_xml(raw, opts),
        OutputFormat::Csv => format_csv(raw, opts),
    }
}

/// Short telemetry label for the Output pane metadata strip.
pub fn mode_badge(format: OutputFormat, opts: &OutputPrettyOptions) -> String {
    if !opts.enabled {
        return format!("{} · Raw", format.label());
    }
    match format {
        OutputFormat::Txt => "TXT · Pretty".to_string(),
        OutputFormat::Csv => format!("CSV · {}", opts.csv_style.short_label()),
        OutputFormat::Json => {
            if opts.json_sort_keys {
                format!("JSON · Pretty ({}, A-Z)", opts.indent.short_label())
            } else {
                format!("JSON · Pretty ({})", opts.indent.short_label())
            }
        }
        OutputFormat::Xml => format!("XML · Pretty ({})", opts.indent.short_label()),
    }
}

// ---------------------------------------------------------------------------
// TXT
// ---------------------------------------------------------------------------

fn format_txt(raw: &str, opts: &OutputPrettyOptions) -> FormattedOutput {
    if !opts.enabled {
        return FormattedOutput {
            text: raw.to_string(),
            warning: None,
            detail: None,
        };
    }

    let normalized = raw.replace("\r\n", "\n");
    let mut lines: Vec<&str> = normalized.lines().map(|l| l.trim_end()).collect();

    while lines.first().is_some_and(|l| l.is_empty()) {
        lines.remove(0);
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }

    let out = if opts.txt_collapse_blank_lines {
        let mut collapsed = Vec::with_capacity(lines.len());
        let mut prev_blank = false;
        for line in lines {
            let blank = line.is_empty();
            if blank && prev_blank {
                continue;
            }
            collapsed.push(line);
            prev_blank = blank;
        }
        collapsed.join("\n")
    } else {
        lines.join("\n")
    };

    FormattedOutput {
        text: out,
        warning: None,
        detail: None,
    }
}

// ---------------------------------------------------------------------------
// JSON
// ---------------------------------------------------------------------------

fn format_json(raw: &str, opts: &OutputPrettyOptions) -> FormattedOutput {
    let parsed: Result<Value, _> = serde_json::from_str(raw);
    match parsed {
        Ok(mut value) => {
            if !opts.enabled {
                return FormattedOutput {
                    text: raw.to_string(),
                    warning: None,
                    detail: None,
                };
            }
            if opts.json_sort_keys {
                value = sort_json_keys(value);
            }
            let formatter =
                serde_json::ser::PrettyFormatter::with_indent(opts.indent.unit().as_bytes());
            let mut buf = Vec::with_capacity(raw.len() + 64);
            let mut ser = serde_json::Serializer::with_formatter(&mut buf, formatter);
            match value.serialize(&mut ser) {
                Ok(()) => FormattedOutput {
                    text: String::from_utf8(buf).unwrap_or_else(|_| raw.to_string()),
                    warning: None,
                    detail: None,
                },
                Err(e) => FormattedOutput {
                    text: raw.to_string(),
                    warning: Some(format!("JSON format failed: {e}")),
                    detail: None,
                },
            }
        }
        Err(e) => FormattedOutput {
            text: raw.to_string(),
            warning: Some(format!(
                "Invalid JSON (line {} col {}) — showing raw",
                e.line(),
                e.column()
            )),
            detail: None,
        },
    }
}

fn sort_json_keys(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut entries: Vec<(String, Value)> = map
                .into_iter()
                .map(|(k, v)| (k, sort_json_keys(v)))
                .collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            let mut sorted = Map::with_capacity(entries.len());
            for (k, v) in entries {
                sorted.insert(k, v);
            }
            Value::Object(sorted)
        }
        Value::Array(arr) => Value::Array(arr.into_iter().map(sort_json_keys).collect()),
        other => other,
    }
}

// ---------------------------------------------------------------------------
// XML
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
enum XmlToken {
    Decl(String),
    Doctype(String),
    Comment(String),
    CData(String),
    StartTag { name: String, raw: String },
    EmptyTag { raw: String },
    EndTag { name: String },
    Text(String),
}

fn format_xml(raw: &str, opts: &OutputPrettyOptions) -> FormattedOutput {
    let tokens = match tokenize_xml(raw) {
        Ok(t) => t,
        Err(msg) => {
            return FormattedOutput {
                text: raw.to_string(),
                warning: Some(format!("{msg} — showing raw")),
                detail: None,
            };
        }
    };

    if let Err(msg) = validate_xml(&tokens) {
        return FormattedOutput {
            text: raw.to_string(),
            warning: Some(format!("{msg} — showing raw")),
            detail: None,
        };
    }

    if !opts.enabled {
        return FormattedOutput {
            text: raw.to_string(),
            warning: None,
            detail: None,
        };
    }

    let unit = opts.indent.unit();
    let mut lines: Vec<String> = Vec::new();
    let mut depth: usize = 0;
    let mut i = 0;

    while i < tokens.len() {
        match &tokens[i] {
            XmlToken::Decl(s) | XmlToken::Doctype(s) | XmlToken::Comment(s) => {
                lines.push(format!("{}{}", unit.repeat(depth), s.trim()));
                i += 1;
            }
            XmlToken::CData(s) => {
                lines.push(format!("{}{}", unit.repeat(depth), s));
                i += 1;
            }
            XmlToken::EmptyTag { raw: tag } => {
                lines.push(format!("{}{}", unit.repeat(depth), normalize_tag(tag)));
                i += 1;
            }
            XmlToken::StartTag { name, raw: tag } => {
                // Case 1: <tag></tag> or <tag>   </tag>
                if let Some(end_idx) = next_if_empty_close(&tokens, i, name) {
                    let norm = normalize_tag(tag);
                    if opts.xml_self_close_empty {
                        let self_closed = to_self_closing(&norm);
                        lines.push(format!("{}{}", unit.repeat(depth), self_closed));
                    } else {
                        lines.push(format!("{}{}</{}>", unit.repeat(depth), norm, name));
                    }
                    i = end_idx + 1;
                    continue;
                }

                // Case 2: <tag>inline text</tag> or <tag><![CDATA[inline]]></tag>
                if i + 2 < tokens.len() {
                    if let XmlToken::EndTag { name: end_name } = &tokens[i + 2] {
                        if end_name == name {
                            match &tokens[i + 1] {
                                XmlToken::Text(txt) if !txt.contains('\n') => {
                                    let trimmed = txt.trim();
                                    lines.push(format!(
                                        "{}{}{}</{}>",
                                        unit.repeat(depth),
                                        normalize_tag(tag),
                                        trimmed,
                                        name
                                    ));
                                    i += 3;
                                    continue;
                                }
                                XmlToken::CData(cd) if !cd.contains('\n') => {
                                    lines.push(format!(
                                        "{}{}{}</{}>",
                                        unit.repeat(depth),
                                        normalize_tag(tag),
                                        cd,
                                        name
                                    ));
                                    i += 3;
                                    continue;
                                }
                                _ => {}
                            }
                        }
                    }
                }

                lines.push(format!("{}{}", unit.repeat(depth), normalize_tag(tag)));
                depth += 1;
                i += 1;
            }
            XmlToken::EndTag { name } => {
                depth = depth.saturating_sub(1);
                lines.push(format!("{}</{}>", unit.repeat(depth), name));
                i += 1;
            }
            XmlToken::Text(txt) => {
                let trimmed = txt.trim();
                if !trimmed.is_empty() {
                    for line in trimmed.lines() {
                        let t = line.trim();
                        if !t.is_empty() {
                            lines.push(format!("{}{}", unit.repeat(depth), t));
                        }
                    }
                }
                i += 1;
            }
        }
    }

    FormattedOutput {
        text: lines.join("\n"),
        warning: None,
        detail: None,
    }
}

fn next_if_empty_close(tokens: &[XmlToken], start: usize, name: &str) -> Option<usize> {
    if let Some(XmlToken::EndTag { name: end }) = tokens.get(start + 1) {
        if end == name {
            return Some(start + 1);
        }
    }
    if let (Some(XmlToken::Text(t)), Some(XmlToken::EndTag { name: end })) =
        (tokens.get(start + 1), tokens.get(start + 2))
    {
        if end == name && t.trim().is_empty() {
            return Some(start + 2);
        }
    }
    None
}

fn normalize_tag(raw: &str) -> String {
    // Collapse internal line breaks / runs of whitespace outside quoted attributes.
    let mut out = String::with_capacity(raw.len());
    let mut in_quote: Option<char> = None;
    let mut pending_space = false;

    for ch in raw.chars() {
        if let Some(q) = in_quote {
            out.push(ch);
            if ch == q {
                in_quote = None;
            }
            continue;
        }
        if ch == '"' || ch == '\'' {
            if pending_space {
                out.push(' ');
                pending_space = false;
            }
            in_quote = Some(ch);
            out.push(ch);
        } else if ch.is_whitespace() {
            pending_space = true;
        } else {
            if pending_space && ch != '>' && !(ch == '/' && raw.ends_with("/>")) {
                out.push(' ');
            }
            pending_space = false;
            out.push(ch);
        }
    }
    out
}

fn to_self_closing(normalized_start_tag: &str) -> String {
    if let Some(prefix) = normalized_start_tag.strip_suffix('>') {
        format!("{}/>", prefix.trim_end())
    } else {
        normalized_start_tag.to_string()
    }
}

fn tokenize_xml(src: &str) -> Result<Vec<XmlToken>, String> {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut i = 0;
    let mut tokens = Vec::new();

    while i < n {
        if bytes[i] == b'<' {
            if src[i..].starts_with("<!--") {
                let end = src[i + 4..]
                    .find("-->")
                    .ok_or_else(|| "Unclosed XML comment".to_string())?;
                let stop = i + 4 + end + 3;
                tokens.push(XmlToken::Comment(src[i..stop].to_string()));
                i = stop;
            } else if src[i..].starts_with("<![CDATA[") {
                let end = src[i + 9..]
                    .find("]]>")
                    .ok_or_else(|| "Unclosed CDATA section".to_string())?;
                let stop = i + 9 + end + 3;
                tokens.push(XmlToken::CData(src[i..stop].to_string()));
                i = stop;
            } else if src[i..].starts_with("<?") {
                let end = src[i + 2..]
                    .find("?>")
                    .ok_or_else(|| "Unclosed XML processing instruction".to_string())?;
                let stop = i + 2 + end + 2;
                tokens.push(XmlToken::Decl(src[i..stop].to_string()));
                i = stop;
            } else if src[i..].starts_with("<!") {
                let stop = find_doctype_end(src, i)
                    .ok_or_else(|| "Unclosed XML declaration".to_string())?;
                tokens.push(XmlToken::Doctype(src[i..stop].to_string()));
                i = stop;
            } else if src[i..].starts_with("</") {
                let end = src[i + 2..]
                    .find('>')
                    .ok_or_else(|| "Unclosed XML end tag".to_string())?;
                let name = src[i + 2..i + 2 + end].trim();
                if name.is_empty() || !is_xml_name(name) {
                    return Err(format!("Invalid XML end tag `</{name}>`"));
                }
                tokens.push(XmlToken::EndTag {
                    name: name.to_string(),
                });
                i = i + 2 + end + 1;
            } else {
                let stop = find_tag_end(src, i)
                    .ok_or_else(|| "Unclosed XML start tag".to_string())?;
                let raw_tag = &src[i..stop];
                let inner = &raw_tag[1..raw_tag.len() - 1];
                let self_closing = inner.trim_end().ends_with('/');
                let inner_no_slash = if self_closing {
                    inner.trim_end().trim_end_matches('/').trim_end()
                } else {
                    inner
                };
                let name = inner_no_slash
                    .split(|c: char| c.is_whitespace())
                    .next()
                    .unwrap_or("");
                if name.is_empty() || !is_xml_name(name) {
                    return Err(format!("Invalid XML tag `<{name}>`"));
                }
                if self_closing {
                    tokens.push(XmlToken::EmptyTag {
                        raw: raw_tag.to_string(),
                    });
                } else {
                    tokens.push(XmlToken::StartTag {
                        name: name.to_string(),
                        raw: raw_tag.to_string(),
                    });
                }
                i = stop;
            }
        } else {
            let start = i;
            while i < n && bytes[i] != b'<' {
                i += 1;
            }
            tokens.push(XmlToken::Text(src[start..i].to_string()));
        }
    }

    Ok(tokens)
}

fn find_tag_end(src: &str, start: usize) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut i = start + 1;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == q {
                quote = None;
            }
        } else if b == b'"' || b == b'\'' {
            quote = Some(b);
        } else if b == b'>' {
            return Some(i + 1);
        } else if b == b'<' {
            return None;
        }
        i += 1;
    }
    None
}

fn find_doctype_end(src: &str, start: usize) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut i = start + 2;
    let mut bracket_depth = 0usize;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == q {
                quote = None;
            }
        } else {
            match b {
                b'"' | b'\'' => quote = Some(b),
                b'[' => bracket_depth += 1,
                b']' => bracket_depth = bracket_depth.saturating_sub(1),
                b'>' if bracket_depth == 0 => return Some(i + 1),
                _ => {}
            }
        }
        i += 1;
    }
    None
}

fn is_xml_name(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_alphabetic() || first == '_' || first == ':') {
        return false;
    }
    chars.all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':'))
}

fn validate_xml(tokens: &[XmlToken]) -> Result<(), String> {
    let mut stack: Vec<&str> = Vec::new();
    let mut root_elements = 0usize;

    for tok in tokens {
        match tok {
            XmlToken::StartTag { name, .. } => {
                if stack.is_empty() {
                    root_elements += 1;
                }
                stack.push(name.as_str());
            }
            XmlToken::EmptyTag { .. } => {
                if stack.is_empty() {
                    root_elements += 1;
                }
            }
            XmlToken::EndTag { name } => match stack.pop() {
                Some(open) if open == name => {}
                Some(open) => {
                    return Err(format!("Mismatched XML tag: expected `</{open}>`, found `</{name}>`"));
                }
                None => {
                    return Err(format!("Unexpected XML closing tag `</{name}>`"));
                }
            },
            XmlToken::Text(t) if stack.is_empty() && !t.trim().is_empty() => {
                return Err("Unexpected text outside XML root element".to_string());
            }
            _ => {}
        }
    }

    if let Some(open) = stack.last() {
        return Err(format!("Unclosed XML tag `<{open}>`"));
    }
    if root_elements == 0 {
        return Err("No XML elements found".to_string());
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// CSV
// ---------------------------------------------------------------------------

fn format_csv(raw: &str, opts: &OutputPrettyOptions) -> FormattedOutput {
    let delim = resolve_csv_delimiter(raw, opts.csv_delimiter);
    let rows = parse_csv(raw, delim);

    let max_cols = rows.iter().map(Vec::len).max().unwrap_or(0);
    let detail = if rows.is_empty() || max_cols == 0 {
        None
    } else {
        Some(format!("{} rows × {} cols", rows.len(), max_cols))
    };

    let jagged = rows.len() > 1 && rows.iter().any(|r| r.len() != max_cols);
    let warning = jagged.then(|| {
        format!(
            "Inconsistent CSV column count (up to {max_cols} cols)"
        )
    });

    if !opts.enabled || rows.is_empty() || max_cols == 0 {
        return FormattedOutput {
            text: raw.to_string(),
            warning,
            detail,
        };
    }

    let text = match opts.csv_style {
        CsvPrettyStyle::Table => render_csv_table(&rows, max_cols),
        CsvPrettyStyle::AlignedCsv => render_csv_aligned(&rows, max_cols, delim),
    };

    FormattedOutput {
        text,
        warning,
        detail,
    }
}

pub fn detect_csv_delimiter_char(raw: &str) -> char {
    let sample_lines: Vec<&str> = raw
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(12)
        .collect();
    if sample_lines.is_empty() {
        return ',';
    }

    let candidates = [',', ';', '\t'];
    let mut best = ',';
    let mut best_score = 0usize;

    for cand in candidates {
        let counts: Vec<usize> = sample_lines
            .iter()
            .map(|line| count_unquoted(line, cand))
            .collect();
        let total: usize = counts.iter().sum();
        if total == 0 {
            continue;
        }
        let first = counts[0];
        let consistent = counts.iter().filter(|&&c| c == first && c > 0).count();
        let score = consistent * 100 + total;
        if score > best_score {
            best_score = score;
            best = cand;
        }
    }

    best
}

fn resolve_csv_delimiter(raw: &str, mode: CsvDelimiter) -> char {
    match mode {
        CsvDelimiter::Auto => detect_csv_delimiter_char(raw),
        CsvDelimiter::Comma => ',',
        CsvDelimiter::Semicolon => ';',
        CsvDelimiter::Tab => '\t',
    }
}

fn count_unquoted(line: &str, target: char) -> usize {
    let mut in_quotes = false;
    let mut count = 0usize;
    for ch in line.chars() {
        if ch == '"' {
            in_quotes = !in_quotes;
        } else if !in_quotes && ch == target {
            count += 1;
        }
    }
    count
}

fn parse_csv(src: &str, delim: char) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut chars = src.chars().peekable();
    let mut in_quotes = false;
    let mut field_started = false;

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
        } else if ch == '"' && !field_started {
            in_quotes = true;
            field_started = true;
        } else if ch == delim {
            row.push(std::mem::take(&mut field));
            field_started = false;
        } else if ch == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(std::mem::take(&mut field));
            rows.push(std::mem::take(&mut row));
            field_started = false;
        } else if ch == '\n' {
            row.push(std::mem::take(&mut field));
            rows.push(std::mem::take(&mut row));
            field_started = false;
        } else {
            field.push(ch);
            field_started = true;
        }
    }

    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }

    // Drop trailing completely empty rows from final newlines.
    while rows
        .last()
        .is_some_and(|r| r.len() == 1 && r[0].trim().is_empty())
    {
        rows.pop();
    }

    rows
}

fn render_csv_table(rows: &[Vec<String>], max_cols: usize) -> String {
    let normalized: Vec<Vec<String>> = rows
        .iter()
        .map(|row| {
            let mut cells: Vec<String> = row
                .iter()
                .map(|c| c.trim().replace("\r\n", " ↵ ").replace('\n', " ↵ "))
                .collect();
            cells.resize(max_cols, String::new());
            cells
        })
        .collect();

    let mut widths = vec![0usize; max_cols];
    for row in &normalized {
        for (c, cell) in row.iter().enumerate() {
            widths[c] = widths[c].max(cell.chars().count());
        }
    }

    // Right-align columns where every non-empty data row (excluding header) is numeric.
    let mut numeric_col = vec![false; max_cols];
    if normalized.len() > 1 {
        for c in 0..max_cols {
            let mut seen_any = false;
            let mut all_num = true;
            for row in normalized.iter().skip(1) {
                let v = row[c].trim();
                if v.is_empty() {
                    continue;
                }
                seen_any = true;
                if !is_numeric_cell(v) {
                    all_num = false;
                    break;
                }
            }
            numeric_col[c] = seen_any && all_num;
        }
    }

    let mut out_lines = Vec::with_capacity(normalized.len() + 1);
    for (r_idx, row) in normalized.iter().enumerate() {
        let mut line = String::new();
        for (c, cell) in row.iter().enumerate() {
            if c > 0 {
                line.push_str(" | ");
            }
            let len = cell.chars().count();
            let pad = widths[c].saturating_sub(len);
            if r_idx > 0 && numeric_col[c] {
                for _ in 0..pad {
                    line.push(' ');
                }
                line.push_str(cell);
            } else {
                line.push_str(cell);
                if c + 1 < max_cols {
                    for _ in 0..pad {
                        line.push(' ');
                    }
                }
            }
        }
        out_lines.push(line);

        if r_idx == 0 && normalized.len() > 1 {
            let mut sep = String::new();
            for (c, &w) in widths.iter().enumerate() {
                if c > 0 {
                    sep.push_str("-+-");
                }
                for _ in 0..w.max(1) {
                    sep.push('-');
                }
            }
            out_lines.push(sep);
        }
    }

    out_lines.join("\n")
}

fn render_csv_aligned(rows: &[Vec<String>], max_cols: usize, delim: char) -> String {
    let encoded: Vec<Vec<String>> = rows
        .iter()
        .map(|row| {
            let mut cells: Vec<String> = row
                .iter()
                .map(|c| encode_csv_field(c.trim(), delim))
                .collect();
            cells.resize(max_cols, String::new());
            cells
        })
        .collect();

    let mut widths = vec![0usize; max_cols];
    for row in &encoded {
        for (c, cell) in row.iter().enumerate() {
            widths[c] = widths[c].max(cell.chars().count());
        }
    }

    let sep = if delim == '\t' {
        "\t".to_string()
    } else {
        format!("{delim} ")
    };

    let mut out_lines = Vec::with_capacity(encoded.len());
    for row in &encoded {
        let mut line = String::new();
        for (c, cell) in row.iter().enumerate() {
            if c > 0 {
                line.push_str(&sep);
            }
            line.push_str(cell);
            if c + 1 < max_cols {
                let pad = widths[c].saturating_sub(cell.chars().count());
                for _ in 0..pad {
                    line.push(' ');
                }
            }
        }
        out_lines.push(line);
    }
    out_lines.join("\n")
}

fn encode_csv_field(cell: &str, delim: char) -> String {
    if cell.contains(delim) || cell.contains('"') || cell.contains('\n') || cell.contains('\r') {
        format!("\"{}\"", cell.replace('"', "\"\""))
    } else {
        cell.to_string()
    }
}

fn is_numeric_cell(s: &str) -> bool {
    let stripped = s
        .trim_start_matches(['$', '€', '£', '¥'])
        .trim_end_matches('%');
    if stripped.is_empty() {
        return false;
    }
    let clean = stripped.replace(',', "");
    clean.parse::<f64>().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_pretty_preserves_order_and_respects_indent_and_sort() {
        let raw = r#"{"z":1,"a":{"d":true,"b":[1,2]}}"#;
        let opts = OutputPrettyOptions {
            enabled: true,
            indent: IndentStyle::Spaces2,
            json_sort_keys: false,
            ..Default::default()
        };
        let out = format_output(raw, OutputFormat::Json, &opts);
        assert!(out.warning.is_none());
        assert!(out.text.find("\"z\"").unwrap() < out.text.find("\"a\"").unwrap());
        assert!(out.text.contains("\n  \"a\": {"));

        let sorted_opts = OutputPrettyOptions {
            indent: IndentStyle::Spaces4,
            json_sort_keys: true,
            ..opts
        };
        let sorted = format_output(raw, OutputFormat::Json, &sorted_opts);
        assert!(sorted.warning.is_none());
        assert!(sorted.text.find("\"a\"").unwrap() < sorted.text.find("\"z\"").unwrap());
        assert!(sorted.text.contains("\n    \"a\": {"));
    }

    #[test]
    fn invalid_json_falls_back_to_raw_with_warning() {
        let raw = "Hello plain text";
        let out = format_output(raw, OutputFormat::Json, &OutputPrettyOptions::default());
        assert_eq!(out.text, raw);
        assert!(out.warning.as_deref().unwrap_or("").contains("Invalid JSON"));
    }

    #[test]
    fn xml_pretty_indents_inline_leaves_and_self_closes_empty() {
        let raw = r#"<?xml version="1.0"?><order id="1"><customer>Ada</customer><notes></notes><items><item sku="A"/><item sku="B">Two</item></items></order>"#;
        let opts = OutputPrettyOptions {
            enabled: true,
            indent: IndentStyle::Spaces2,
            xml_self_close_empty: true,
            ..Default::default()
        };
        let out = format_output(raw, OutputFormat::Xml, &opts);
        assert!(out.warning.is_none(), "unexpected warning: {:?}", out.warning);
        let expected = concat!(
            "<?xml version=\"1.0\"?>\n",
            "<order id=\"1\">\n",
            "  <customer>Ada</customer>\n",
            "  <notes/>\n",
            "  <items>\n",
            "    <item sku=\"A\"/>\n",
            "    <item sku=\"B\">Two</item>\n",
            "  </items>\n",
            "</order>"
        );
        assert_eq!(out.text, expected);

        let keep_empty = OutputPrettyOptions {
            xml_self_close_empty: false,
            ..opts
        };
        let out2 = format_output(raw, OutputFormat::Xml, &keep_empty);
        assert!(out2.text.contains("  <notes></notes>"));
    }

    #[test]
    fn invalid_xml_falls_back_to_raw_with_warning() {
        let raw = "<root><child></other></root>";
        let out = format_output(raw, OutputFormat::Xml, &OutputPrettyOptions::default());
        assert_eq!(out.text, raw);
        assert!(out.warning.as_deref().unwrap_or("").contains("Mismatched"));
    }

    #[test]
    fn csv_pretty_formats_table_and_aligned_csv() {
        let raw = "sku,name,price\nKB-01,\"Mechanical, Pro\",129.0\nMS-07,Mouse,59.5\n";
        let table_opts = OutputPrettyOptions {
            enabled: true,
            csv_style: CsvPrettyStyle::Table,
            ..Default::default()
        };
        let table = format_output(raw, OutputFormat::Csv, &table_opts);
        assert!(table.warning.is_none());
        assert_eq!(table.detail.as_deref(), Some("3 rows × 3 cols"));
        assert!(table.text.contains("------+-----------------+------"));
        assert!(table.text.contains("KB-01 | Mechanical, Pro | 129.0"));
        assert!(table.text.contains("MS-07 | Mouse           |  59.5"));

        let aligned_opts = OutputPrettyOptions {
            csv_style: CsvPrettyStyle::AlignedCsv,
            ..table_opts
        };
        let aligned = format_output(raw, OutputFormat::Csv, &aligned_opts);
        assert!(aligned.text.contains("KB-01, \"Mechanical, Pro\", 129.0"));
        assert!(aligned.text.contains("MS-07, Mouse            , 59.5"));
    }

    #[test]
    fn txt_pretty_trims_and_collapses_blank_lines() {
        let raw = "\n\nHello   \n\n\nWorld\t\n\n";
        let out = format_output(raw, OutputFormat::Txt, &OutputPrettyOptions::default());
        assert_eq!(out.text, "Hello\n\nWorld");

        let raw_opts = OutputPrettyOptions {
            enabled: false,
            ..Default::default()
        };
        let raw_out = format_output(raw, OutputFormat::Txt, &raw_opts);
        assert_eq!(raw_out.text, raw);
    }
}
