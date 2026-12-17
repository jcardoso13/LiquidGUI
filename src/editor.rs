//! GPUI code-editor construction and snippet/cursor utilities.

use gpui::{App, AppContext as _, Entity, Window};
use gpui_component::input::EditorState;

use crate::highlight::{Lang, highlighter_factory};

/// Build a configured GPUI `EditorState` wired to LiquidGUI's custom syntax highlighter.
pub fn new_code_editor(
    lang: Lang,
    initial_value: &str,
    placeholder: &str,
    wrap: bool,
    readonly: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<EditorState> {
    let initial = initial_value.to_string();
    let placeholder = placeholder.to_string();
    cx.new(|cx| {
        let mut state = EditorState::new(window, cx)
            .language(lang.as_str())
            .line_number(true)
            .folding(matches!(lang, Lang::Json | Lang::Liquid | Lang::Xml))
            .soft_wrap(wrap)
            .searchable(true)
            .indent_with_tab(true)
            .auto_close(lang == Lang::Json)
            .placeholder(placeholder);
        state.set_highlighter_factory(highlighter_factory(), cx);
        state.set_value(initial, window, cx);
        if readonly {
            state.set_readonly(true, cx);
        }
        state
    })
}

/// Insert `snippet` at the editor's current byte cursor and place the caret
/// `caret_offset_chars` characters after the insertion point.
pub fn insert_snippet_in_editor(
    editor: &Entity<EditorState>,
    snippet: &str,
    caret_offset_chars: usize,
    window: &mut Window,
    cx: &mut App,
) {
    let snippet = snippet.to_string();
    editor.update(cx, |state, cx| {
        let range = state.selected_range();
        let insert_byte = range.start;
        state.insert(snippet.clone(), window, cx);

        let caret_bytes: usize = snippet
            .chars()
            .take(caret_offset_chars)
            .map(char::len_utf8)
            .sum();
        let target = insert_byte + caret_bytes;
        state.set_selected_range(target..target, cx);
        state.focus(window, cx);
    });
}

