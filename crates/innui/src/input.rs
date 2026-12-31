use std::{ops::Range, rc::Rc};

use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, Element, ElementId, ElementInputHandler,
    Entity, EntityInputHandler, FocusHandle, Focusable, GlobalElementId, InspectorElementId,
    IntoElement, KeyBinding, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    PaintQuad, ParentElement, Pixels, Point, Render, SharedString, Style, Styled, TextRun,
    UTF16Selection, UnderlineStyle, Window, WrappedLine, actions, div, fill, point, prelude::*, px,
    relative, size, svg,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::{
    theme::Theme,
    widgets::icon,
};

actions!(
    text_input,
    [
        Backspace,
        Delete,
        DeleteWordLeft,
        DeleteLineLeft,
        Left,
        Right,
        Up,
        Down,
        WordLeft,
        WordRight,
        SelectLeft,
        SelectRight,
        SelectUp,
        SelectDown,
        SelectWordLeft,
        SelectWordRight,
        SelectAll,
        Home,
        End,
        SelectHome,
        SelectEnd,
        Paste,
        Cut,
        Copy,
    ]
);

const CONTEXT: &str = "TextInput";

pub fn bind(cx: &mut App) {
    let mut bindings = vec![
        KeyBinding::new("backspace", Backspace, Some(CONTEXT)),
        KeyBinding::new("shift-backspace", Backspace, Some(CONTEXT)),
        KeyBinding::new("delete", Delete, Some(CONTEXT)),
        KeyBinding::new("left", Left, Some(CONTEXT)),
        KeyBinding::new("right", Right, Some(CONTEXT)),
        KeyBinding::new("up", Up, Some(CONTEXT)),
        KeyBinding::new("down", Down, Some(CONTEXT)),
        KeyBinding::new("shift-left", SelectLeft, Some(CONTEXT)),
        KeyBinding::new("shift-right", SelectRight, Some(CONTEXT)),
        KeyBinding::new("shift-up", SelectUp, Some(CONTEXT)),
        KeyBinding::new("shift-down", SelectDown, Some(CONTEXT)),
        KeyBinding::new("home", Home, Some(CONTEXT)),
        KeyBinding::new("end", End, Some(CONTEXT)),
        KeyBinding::new("shift-home", SelectHome, Some(CONTEXT)),
        KeyBinding::new("shift-end", SelectEnd, Some(CONTEXT)),
        KeyBinding::new("alt-left", WordLeft, Some(CONTEXT)),
        KeyBinding::new("alt-right", WordRight, Some(CONTEXT)),
        KeyBinding::new("alt-shift-left", SelectWordLeft, Some(CONTEXT)),
        KeyBinding::new("alt-shift-right", SelectWordRight, Some(CONTEXT)),
        KeyBinding::new("alt-backspace", DeleteWordLeft, Some(CONTEXT)),
        KeyBinding::new("ctrl-left", WordLeft, Some(CONTEXT)),
        KeyBinding::new("ctrl-right", WordRight, Some(CONTEXT)),
        KeyBinding::new("ctrl-shift-left", SelectWordLeft, Some(CONTEXT)),
        KeyBinding::new("ctrl-shift-right", SelectWordRight, Some(CONTEXT)),
        KeyBinding::new("ctrl-backspace", DeleteWordLeft, Some(CONTEXT)),
    ];
    bindings.extend([
        KeyBinding::new("cmd-a", SelectAll, Some(CONTEXT)),
        KeyBinding::new("cmd-c", Copy, Some(CONTEXT)),
        KeyBinding::new("cmd-x", Cut, Some(CONTEXT)),
        KeyBinding::new("ctrl-a", SelectAll, Some(CONTEXT)),
        KeyBinding::new("ctrl-c", Copy, Some(CONTEXT)),
        KeyBinding::new("ctrl-x", Cut, Some(CONTEXT)),
    ]);
    // Browsers only hand over the clipboard without asking when the paste shortcut is left to them.
    if !cfg!(target_family = "wasm") {
        bindings.extend([
            KeyBinding::new("cmd-v", Paste, Some(CONTEXT)),
            KeyBinding::new("ctrl-v", Paste, Some(CONTEXT)),
        ]);
    }
    bindings.extend([
        KeyBinding::new("cmd-left", Home, Some(CONTEXT)),
        KeyBinding::new("cmd-right", End, Some(CONTEXT)),
        KeyBinding::new("cmd-shift-left", SelectHome, Some(CONTEXT)),
        KeyBinding::new("cmd-shift-right", SelectEnd, Some(CONTEXT)),
        KeyBinding::new("cmd-backspace", DeleteLineLeft, Some(CONTEXT)),
    ]);
    cx.bind_keys(bindings);
}

type Callback = Rc<dyn Fn(&mut Window, &mut App)>;

struct Shaped {
    lines: Vec<(usize, WrappedLine, Pixels, Pixels)>,
    line_height: Pixels,
}

pub struct TextInput {
    focus: FocusHandle,
    value: String,
    placeholder: SharedString,
    secret: bool,
    revealable: bool,
    selected: Range<usize>,
    reversed: bool,
    marked: Option<Range<usize>>,
    shaped: Option<Shaped>,
    bounds: Option<Bounds<Pixels>>,
    selecting: bool,
    scroll: Pixels,
    rows_seen: usize,
    on_submit: Option<Callback>,
    on_tab: Option<Rc<dyn Fn(bool, &mut Window, &mut App)>>,
    on_change: Option<Callback>,
    on_cancel: Option<Callback>,
    disabled: bool,
    leading: Option<&'static str>,
    height: f32,
    rows: usize,
    mono: bool,
    bare: bool,
    ringless: bool,
    outlined: bool,
    markdown: bool,
}

impl TextInput {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            value: String::new(),
            placeholder: SharedString::default(),
            secret: false,
            revealable: false,
            selected: 0..0,
            reversed: false,
            marked: None,
            shaped: None,
            bounds: None,
            selecting: false,
            scroll: px(0.),
            rows_seen: 1,
            on_submit: None,
            on_tab: None,
            on_change: None,
            on_cancel: None,
            disabled: false,
            leading: None,
            height: 44.0,
            rows: 1,
            mono: false,
            bare: false,
            ringless: false,
            outlined: false,
            markdown: false,
        }
    }

    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn leading(mut self, glyph: &'static str) -> Self {
        self.leading = Some(glyph);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self.rows_seen = self.rows;
        self
    }

    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    pub fn markdown(mut self) -> Self {
        self.markdown = true;
        self
    }

    /// Shows focus with the border alone, for fields inside something that clips them.
    pub fn ringless(mut self) -> Self {
        self.ringless = true;
        self
    }

    pub fn outlined(mut self) -> Self {
        self.outlined = true;
        self
    }

    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// Hides what's typed as dots, with a button to show it.
    pub fn secret(mut self) -> Self {
        self.secret = true;
        self.revealable = true;
        self
    }

    /// Hides or shows what's typed. Fields made with [`secret`](Self::secret) keep their button either way.
    pub fn set_secret(&mut self, secret: bool, cx: &mut Context<Self>) {
        if self.secret != secret {
            self.secret = secret;
            cx.notify();
        }
    }

    pub fn on_change(&mut self, change: impl Fn(&mut Window, &mut App) + 'static) {
        self.on_change = Some(Rc::new(change));
    }

    pub fn on_submit(&mut self, submit: impl Fn(&mut Window, &mut App) + 'static) {
        self.on_submit = Some(Rc::new(submit));
    }

    pub fn on_tab(&mut self, tab: impl Fn(bool, &mut Window, &mut App) + 'static) {
        self.on_tab = Some(Rc::new(tab));
    }

    pub fn on_cancel(&mut self, cancel: impl Fn(&mut Window, &mut App) + 'static) {
        self.on_cancel = Some(Rc::new(cancel));
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        let value = value.into();
        if value == self.value {
            return;
        }
        self.value = value;
        let end = self.value.len();
        self.selected = end..end;
        self.reversed = false;
        self.marked = None;
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.set_value("", cx);
        self.set_secret(self.revealable, cx);
    }

    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            cx.notify();
        }
    }

    fn multiline(&self) -> bool {
        self.rows > 1
    }

    fn cursor(&self) -> usize {
        if self.reversed {
            self.selected.start
        } else {
            self.selected.end
        }
    }

    fn changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.notify_text_input_changed(&self.focus);
        if let Some(change) = self.on_change.clone() {
            window.defer(cx, move |window, cx| change(window, cx));
        }
        cx.notify();
    }

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        self.selected = offset..offset;
        self.reversed = false;
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        if self.reversed {
            self.selected.start = offset;
        } else {
            self.selected.end = offset;
        }
        if self.selected.end < self.selected.start {
            self.reversed = !self.reversed;
            self.selected = self.selected.end..self.selected.start;
        }
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.value
            .grapheme_indices(true)
            .rev()
            .find_map(|(i, _)| (i < offset).then_some(i))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.value
            .grapheme_indices(true)
            .find_map(|(i, _)| (i > offset).then_some(i))
            .unwrap_or(self.value.len())
    }

    fn previous_word(&self, offset: usize) -> usize {
        if self.secret {
            return 0;
        }
        self.value
            .unicode_word_indices()
            .rev()
            .find_map(|(i, _)| (i < offset).then_some(i))
            .unwrap_or(0)
    }

    fn next_word(&self, offset: usize) -> usize {
        if self.secret {
            return self.value.len();
        }
        self.value
            .unicode_word_indices()
            .find_map(|(i, w)| (i + w.len() > offset).then_some(i + w.len()))
            .unwrap_or(self.value.len())
    }

    fn line_start(&self, offset: usize) -> usize {
        self.value[..offset].rfind('\n').map(|i| i + 1).unwrap_or(0)
    }

    fn line_end(&self, offset: usize) -> usize {
        self.value[offset..]
            .find('\n')
            .map(|i| offset + i)
            .unwrap_or(self.value.len())
    }

    fn display(&self) -> String {
        if self.secret {
            "\u{2022}".repeat(self.value.chars().count())
        } else {
            self.value.clone()
        }
    }

    fn to_display(&self, offset: usize) -> usize {
        if self.secret {
            self.value[..offset.min(self.value.len())].chars().count() * 3
        } else {
            offset
        }
    }

    fn from_display(&self, offset: usize) -> usize {
        if !self.secret {
            return offset.min(self.value.len());
        }
        self.value
            .char_indices()
            .nth(offset / 3)
            .map(|(i, _)| i)
            .unwrap_or(self.value.len())
    }

    fn position_of(&self, offset: usize) -> Option<Point<Pixels>> {
        let shaped = self.shaped.as_ref()?;
        let at = self.to_display(offset);
        for (start, line, y, height) in &shaped.lines {
            if at >= *start && at <= start + line.len() {
                let p = line.position_for_index(at - start, *height)?;
                return Some(point(p.x, p.y + *y));
            }
        }
        None
    }

    fn index_at(&self, position: Point<Pixels>) -> usize {
        let (Some(shaped), Some(bounds)) = (self.shaped.as_ref(), self.bounds) else {
            return 0;
        };
        let local = point(
            position.x - bounds.left() + self.scroll,
            position.y - bounds.top(),
        );
        if local.y < px(0.) {
            return 0;
        }
        for (i, (start, line, y, row)) in shaped.lines.iter().enumerate() {
            let height = *row * (line.wrap_boundaries().len() + 1) as f32;
            let last = i + 1 == shaped.lines.len();
            if local.y < *y + height || last {
                let within = point(
                    local.x.max(px(0.)),
                    (local.y - *y).min(height - px(1.)).max(px(0.)),
                );
                let index = match line.closest_index_for_position(within, *row) {
                    Ok(i) | Err(i) => i,
                };
                return self.from_display(start + index);
            }
        }
        self.value.len()
    }

    fn vertical(&self, delta: f32) -> Option<usize> {
        let shaped = self.shaped.as_ref()?;
        let at = self.position_of(self.cursor())?;
        let bounds = self.bounds?;
        let target = point(
            bounds.left() + at.x - self.scroll,
            bounds.top() + at.y + shaped.line_height * delta + shaped.line_height / 2.,
        );
        if target.y < bounds.top() {
            return Some(0);
        }
        Some(self.index_at(target))
    }

    fn replace(
        &mut self,
        range: Range<usize>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        let text: String = if self.multiline() {
            text.replace("\r\n", "\n").replace('\r', "\n")
        } else {
            text.replace(['\r', '\n'], " ")
        };
        let text = text.replace('\t', if self.multiline() { "    " } else { " " });
        let range = range.start.min(self.value.len())..range.end.min(self.value.len());
        self.value.replace_range(range.clone(), &text);
        let end = range.start + text.len();
        self.selected = end..end;
        self.reversed = false;
        self.marked = None;
        self.changed(window, cx);
    }

    fn delete_to(&mut self, offset: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected.is_empty() {
            self.select_to(offset, window, cx);
        }
        let range = self.selected.clone();
        self.replace(range, "", window, cx);
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        let to = self.previous_boundary(self.cursor());
        self.delete_to(to, window, cx);
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        let to = self.next_boundary(self.cursor());
        self.delete_to(to, window, cx);
    }

    fn delete_word_left(
        &mut self,
        _: &DeleteWordLeft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let to = self.previous_word(self.cursor());
        self.delete_to(to, window, cx);
    }

    fn delete_line_left(
        &mut self,
        _: &DeleteLineLeft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let to = self.line_start(self.cursor());
        self.delete_to(to, window, cx);
    }

    fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        let to = if self.selected.is_empty() {
            self.previous_boundary(self.cursor())
        } else {
            self.selected.start
        };
        self.move_to(to, window, cx);
    }

    fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        let to = if self.selected.is_empty() {
            self.next_boundary(self.cursor())
        } else {
            self.selected.end
        };
        self.move_to(to, window, cx);
    }

    fn up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        let to = if self.multiline() {
            self.vertical(-1.).unwrap_or(0)
        } else {
            0
        };
        self.move_to(to, window, cx);
    }

    fn down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        let to = if self.multiline() {
            self.vertical(1.).unwrap_or(self.value.len())
        } else {
            self.value.len()
        };
        self.move_to(to, window, cx);
    }

    fn word_left(&mut self, _: &WordLeft, window: &mut Window, cx: &mut Context<Self>) {
        let to = self.previous_word(self.cursor());
        self.move_to(to, window, cx);
    }

    fn word_right(&mut self, _: &WordRight, window: &mut Window, cx: &mut Context<Self>) {
        let to = self.next_word(self.cursor());
        self.move_to(to, window, cx);
    }

    fn select_left(&mut self, _: &SelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        let to = self.previous_boundary(self.cursor());
        self.select_to(to, window, cx);
    }

    fn select_right(&mut self, _: &SelectRight, window: &mut Window, cx: &mut Context<Self>) {
        let to = self.next_boundary(self.cursor());
        self.select_to(to, window, cx);
    }

    fn select_up(&mut self, _: &SelectUp, window: &mut Window, cx: &mut Context<Self>) {
        let to = if self.multiline() {
            self.vertical(-1.).unwrap_or(0)
        } else {
            0
        };
        self.select_to(to, window, cx);
    }

    fn select_down(&mut self, _: &SelectDown, window: &mut Window, cx: &mut Context<Self>) {
        let to = if self.multiline() {
            self.vertical(1.).unwrap_or(self.value.len())
        } else {
            self.value.len()
        };
        self.select_to(to, window, cx);
    }

    fn select_word_left(
        &mut self,
        _: &SelectWordLeft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let to = self.previous_word(self.cursor());
        self.select_to(to, window, cx);
    }

    fn select_word_right(
        &mut self,
        _: &SelectWordRight,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let to = self.next_word(self.cursor());
        self.select_to(to, window, cx);
    }

    fn select_all(&mut self, _: &SelectAll, window: &mut Window, cx: &mut Context<Self>) {
        self.selected = 0..self.value.len();
        self.reversed = false;
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn home(&mut self, _: &Home, window: &mut Window, cx: &mut Context<Self>) {
        let to = self.line_start(self.cursor());
        self.move_to(to, window, cx);
    }

    fn end(&mut self, _: &End, window: &mut Window, cx: &mut Context<Self>) {
        let to = self.line_end(self.cursor());
        self.move_to(to, window, cx);
    }

    fn select_home(&mut self, _: &SelectHome, window: &mut Window, cx: &mut Context<Self>) {
        let to = self.line_start(self.cursor());
        self.select_to(to, window, cx);
    }

    fn select_end(&mut self, _: &SelectEnd, window: &mut Window, cx: &mut Context<Self>) {
        let to = self.line_end(self.cursor());
        self.select_to(to, window, cx);
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let range = self.selected.clone();
            self.replace(range, &text, window, cx);
            return;
        }
        let read = cx.read_from_clipboard_async();
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Some(item)) = read.await else { return };
            let Some(text) = item.text() else { return };
            let _ = this.update_in(cx, |this, window, cx| {
                let range = this.selected.clone();
                this.replace(range, &text, window, cx);
            });
        })
        .detach();
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if !self.selected.is_empty() && !self.secret {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.value[self.selected.clone()].to_owned(),
            ));
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected.is_empty() && !self.secret {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.value[self.selected.clone()].to_owned(),
            ));
            let range = self.selected.clone();
            self.replace(range, "", window, cx);
        }
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let mods = keystroke.modifiers;
        match keystroke.key.as_str() {
            "enter" if self.multiline() && !mods.platform && !mods.control => {
                let range = self.selected.clone();
                self.replace(range, "\n", window, cx);
            }
            "enter" => {
                if let Some(submit) = self.on_submit.clone() {
                    window.defer(cx, move |window, cx| submit(window, cx));
                }
            }
            "tab" => {
                let back = mods.shift;
                match self.on_tab.clone() {
                    Some(tab) => window.defer(cx, move |window, cx| tab(back, window, cx)),
                    None if back => window.focus_prev(cx),
                    None => window.focus_next(cx),
                }
            }
            "escape" => match self.on_cancel.clone() {
                Some(cancel) => window.defer(cx, move |window, cx| cancel(window, cx)),
                None => return,
            },
            _ => return,
        }
        cx.stop_propagation();
    }

    fn mouse_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        self.selecting = true;
        let at = self.index_at(event.position);
        if event.click_count >= 3 {
            self.selected = self.line_start(at)..self.line_end(at);
            self.reversed = false;
            cx.notify();
        } else if event.click_count == 2 && !self.secret {
            let word = self
                .value
                .unicode_word_indices()
                .find(|(i, w)| *i <= at && at <= i + w.len())
                .map(|(i, w)| i..i + w.len());
            if let Some(word) = word {
                self.selected = word;
                self.reversed = false;
                cx.notify();
            }
        } else if event.modifiers.shift {
            self.select_to(at, window, cx);
        } else {
            self.move_to(at, window, cx);
        }
    }

    fn mouse_move(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.selecting && event.pressed_button == Some(MouseButton::Left) {
            let at = self.index_at(event.position);
            self.select_to(at, window, cx);
        }
    }

    fn utf16_to_offset(&self, offset: usize) -> usize {
        let mut utf8 = 0;
        let mut utf16 = 0;
        for ch in self.value.chars() {
            if utf16 >= offset {
                break;
            }
            utf16 += ch.len_utf16();
            utf8 += ch.len_utf8();
        }
        utf8
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        self.value[..offset.min(self.value.len())]
            .encode_utf16()
            .count()
    }

    fn range_from_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.utf16_to_offset(range.start)..self.utf16_to_offset(range.end)
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range);
        actual.replace(self.range_to_utf16(&range));
        Some(self.value[range].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected),
            reversed: self.reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected = self.range_from_utf16(&range);
        self.reversed = false;
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.value.encode_utf16().count())
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.as_ref().map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or(self.marked.clone())
            .unwrap_or(self.selected.clone());
        self.replace(range, text, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        let range = range
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or(self.marked.clone())
            .unwrap_or(self.selected.clone());
        self.value.replace_range(range.clone(), text);
        self.marked = (!text.is_empty()).then(|| range.start..range.start + text.len());
        let start16 = self.offset_to_utf16(range.start);
        let len16 = text.encode_utf16().count();
        self.selected = selected
            .map(|s| {
                self.range_from_utf16(&(start16 + s.start.min(len16)..start16 + s.end.min(len16)))
            })
            .unwrap_or_else(|| range.start + text.len()..range.start + text.len());
        self.reversed = false;
        self.changed(window, cx);
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.range_from_utf16(&range);
        let line_height = self.shaped.as_ref()?.line_height;
        let start = self.position_of(range.start)?;
        let end = self.position_of(range.end)?;
        Some(Bounds::from_corners(
            point(
                bounds.left() + start.x - self.scroll,
                bounds.top() + start.y,
            ),
            point(
                bounds.left() + end.x - self.scroll,
                bounds.top() + end.y + line_height,
            ),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.offset_to_utf16(self.index_at(point)))
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

struct Field {
    input: Entity<TextInput>,
}

struct Prepaint {
    shaped: Shaped,
    selection: Vec<PaintQuad>,
    cursor: Option<PaintQuad>,
    scroll: Pixels,
}

impl Element for Field {
    type RequestLayoutState = ();
    type PrepaintState = Prepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let rows = self.input.read(cx).rows_seen.max(1);
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = (window.line_height() * rows as f32).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Prepaint {
        let theme = *cx.global::<Theme>();
        let input = self.input.read(cx);
        let style = window.text_style();
        let empty = input.value.is_empty();
        let (text, color) = if empty {
            (input.placeholder.to_string(), theme.mist)
        } else {
            (input.display(), theme.foreground)
        };
        let base = TextRun {
            len: text.len(),
            font: style.font(),
            color: color.into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs = match input.marked.clone().filter(|_| !empty && !input.secret) {
            Some(marked) => vec![
                TextRun {
                    len: marked.start,
                    ..base.clone()
                },
                TextRun {
                    len: marked.end - marked.start,
                    underline: Some(UnderlineStyle {
                        color: Some(base.color),
                        thickness: px(1.),
                        wavy: false,
                    }),
                    ..base.clone()
                },
                TextRun {
                    len: text.len() - marked.end,
                    ..base.clone()
                },
            ]
            .into_iter()
            .filter(|r| r.len > 0)
            .collect(),
            None => vec![base],
        };
        let font_size = style.font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();
        let multiline = input.multiline();
        let wrap = multiline.then_some(bounds.size.width);
        let mut lines = Vec::new();
        let (mut start, mut y) = (0, px(0.));
        if input.markdown && !empty && !input.secret && input.marked.is_none() {
            let base_font = style.font();
            for (paragraph, styled) in text.split('\n').zip(crate::mdstyle::style(&text)) {
                let runs: Vec<TextRun> = styled
                    .runs
                    .iter()
                    .map(|(len, look)| TextRun {
                        len: *len,
                        font: gpui::Font {
                            family: if look.mono { crate::MONO.into() } else { base_font.family.clone() },
                            weight: if look.bold { gpui::FontWeight::BOLD } else { base_font.weight },
                            style: if look.italic { gpui::FontStyle::Italic } else { gpui::FontStyle::Normal },
                            ..base_font.clone()
                        },
                        color: match look.tone {
                            crate::mdstyle::Tone::Normal => theme.foreground,
                            crate::mdstyle::Tone::Muted => theme.mist,
                            crate::mdstyle::Tone::Link => theme.primary,
                        }
                        .into(),
                        background_color: None,
                        underline: look.underline.then(|| UnderlineStyle {
                            color: Some(theme.primary.into()),
                            thickness: px(1.),
                            wavy: false,
                        }),
                        strikethrough: look.strike.then(|| gpui::StrikethroughStyle {
                            color: Some(theme.foreground.into()),
                            thickness: px(1.),
                        }),
                    })
                    .collect();
                let row = if styled.scale > 1.0 { (font_size * styled.scale * 1.3).max(line_height) } else { line_height };
                let shaped = window
                    .text_system()
                    .shape_text(paragraph.to_owned().into(), font_size * styled.scale, &runs, wrap, None)
                    .unwrap_or_default();
                for line in shaped {
                    let count = line.wrap_boundaries().len() + 1;
                    let len = line.len();
                    lines.push((start, line, y, row));
                    start += len + 1;
                    y += row * count as f32;
                }
            }
        } else {
            let wrapped = window
                .text_system()
                .shape_text(text.clone().into(), font_size, &runs, wrap, None)
                .unwrap_or_default();
            for line in wrapped {
                let count = line.wrap_boundaries().len() + 1;
                let len = line.len();
                lines.push((start, line, y, line_height));
                start += len + 1;
                y += line_height * count as f32;
            }
        }
        let rows = (y / line_height).ceil().max(1.) as usize;
        let shaped = Shaped { lines, line_height };
        let focused = input.focus.is_focused(window);
        let selected = input.selected.clone();
        let cursor = input.cursor();
        let mut scroll = input.scroll;
        let input_rows = input.rows;
        let rows_seen = input.rows_seen;
        let display_of = |offset: usize| input.to_display(offset);
        let locate_row = |offset: usize| -> Option<(Point<Pixels>, Pixels)> {
            let at = display_of(offset);
            shaped
                .lines
                .iter()
                .find(|(s, l, _, _)| at >= *s && at <= s + l.len())
                .and_then(|(s, l, y, row)| {
                    l.position_for_index(at - s, *row)
                        .map(|p| (point(p.x, p.y + *y), *row))
                })
        };
        let locate = |offset: usize| locate_row(offset).map(|(p, _)| p);
        let row_of = |offset: usize| locate_row(offset).map_or(line_height, |(_, row)| row);
        let cursor_at = if empty {
            Some(point(px(0.), px(0.)))
        } else {
            locate(cursor)
        };
        if !multiline {
            if let Some(at) = cursor_at {
                let width = bounds.size.width - px(2.);
                if at.x - scroll > width {
                    scroll = at.x - width;
                } else if at.x < scroll {
                    scroll = at.x;
                }
            }
        } else {
            scroll = px(0.);
        }
        let mut selection = Vec::new();
        if focused && !selected.is_empty() && !empty {
            let (Some(a), Some(b)) = (locate(selected.start), locate(selected.end)) else {
                return Prepaint {
                    shaped,
                    selection,
                    cursor: None,
                    scroll,
                };
            };
            let tint = theme.primary.alpha(0.25);
            let left = bounds.left() - scroll;
            let (first_row, last_row) = (row_of(selected.start), row_of(selected.end));
            if a.y == b.y {
                selection.push(fill(
                    Bounds::from_corners(
                        point(left + a.x, bounds.top() + a.y),
                        point(left + b.x, bounds.top() + a.y + first_row),
                    ),
                    tint,
                ));
            } else {
                let right = bounds.left() + bounds.size.width;
                selection.push(fill(
                    Bounds::from_corners(
                        point(left + a.x, bounds.top() + a.y),
                        point(right, bounds.top() + a.y + first_row),
                    ),
                    tint,
                ));
                if b.y > a.y + first_row {
                    selection.push(fill(
                        Bounds::from_corners(
                            point(bounds.left(), bounds.top() + a.y + first_row),
                            point(right, bounds.top() + b.y),
                        ),
                        tint,
                    ));
                }
                selection.push(fill(
                    Bounds::from_corners(
                        point(bounds.left(), bounds.top() + b.y),
                        point(left + b.x, bounds.top() + b.y + last_row),
                    ),
                    tint,
                ));
            }
        }
        let caret_row = row_of(cursor);
        let caret = (focused && selected.is_empty())
            .then_some(cursor_at)
            .flatten()
            .map(|at| {
                fill(
                    Bounds::new(
                        point(bounds.left() - scroll + at.x, bounds.top() + at.y + px(2.)),
                        size(px(1.5), caret_row - px(4.)),
                    ),
                    theme.foreground,
                )
            });
        let wanted = rows.max(input_rows);
        if multiline && wanted != rows_seen {
            let entity = self.input.clone();
            window.on_next_frame(move |_, cx| {
                entity.update(cx, |input, cx| {
                    input.rows_seen = wanted;
                    cx.notify();
                })
            });
        }
        Prepaint {
            shaped,
            selection,
            cursor: caret,
            scroll,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        prepaint: &mut Prepaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus = self.input.read(cx).focus.clone();
        window.handle_input(
            &focus,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        let scroll = prepaint.scroll;
        window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
            for quad in prepaint.selection.drain(..) {
                window.paint_quad(quad);
            }
            for (_, line, y, row) in &prepaint.shaped.lines {
                let _ = line.paint(
                    point(bounds.left() - scroll, bounds.top() + *y),
                    *row,
                    gpui::TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }
            if let Some(cursor) = prepaint.cursor.take() {
                window.paint_quad(cursor);
            }
        });
        let shaped = std::mem::replace(
            &mut prepaint.shaped,
            Shaped {
                lines: Vec::new(),
                line_height: px(0.),
            },
        );
        self.input.update(cx, |input, _| {
            input.shaped = Some(shaped);
            input.bounds = Some(bounds);
            input.scroll = scroll;
        });
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let focused = self.focus.is_focused(window);
        let multiline = self.multiline();
        let line = 20.;
        let caps = (focused && !self.disabled && window.capslock().on).then(|| {
            svg()
                .path("icons/caps-lock.svg")
                .size(px(14.))
                .flex_none()
                .text_color(theme.mist)
        });
        let reveal = self.revealable.then(|| {
            div()
                .id("reveal")
                .debug_selector(|| "reveal".into())
                .flex()
                .flex_none()
                .size(px(28.))
                .mr(px(-8.))
                .items_center()
                .justify_center()
                .rounded_full()
                .cursor(CursorStyle::Arrow)
                .child(
                    icon(if self.secret { "eye" } else { "eye-slash" })
                        .size(px(14.))
                        .text_color(theme.mist),
                )
                .when(!self.disabled, |el| {
                    el.cursor_pointer()
                        .hover(move |s| s.bg(theme.raised))
                        .on_mouse_down(MouseButton::Left, |_, window, cx| {
                            window.prevent_default();
                            cx.stop_propagation();
                        })
                        .on_click(cx.listener(|this, _, _, cx| this.set_secret(!this.secret, cx)))
                })
        });
        div()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .tab_stop(true)
            .cursor(CursorStyle::IBeam)
            .on_key_down(cx.listener(Self::key))
            .on_modifiers_changed(cx.listener(|_, _, _, cx| cx.notify()))
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::delete_word_left))
            .on_action(cx.listener(Self::delete_line_left))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::word_left))
            .on_action(cx.listener(Self::word_right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_up))
            .on_action(cx.listener(Self::select_down))
            .on_action(cx.listener(Self::select_word_left))
            .on_action(cx.listener(Self::select_word_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::select_home))
            .on_action(cx.listener(Self::select_end))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::cut))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, _| {
                    this.selecting = false;
                    if this.focus.is_focused(window) {
                        window.request_virtual_keyboard();
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.selecting = false),
            )
            .on_mouse_move(cx.listener(Self::mouse_move))
            .flex()
            .w_full()
            .gap_2()
            .px_4()
            .border_1()
            .when(!self.outlined, |el| el.bg(theme.field))
            .border_color(match (focused, self.outlined) {
                (true, _) => theme.primary,
                (false, true) => theme.border,
                (false, false) => theme.line.alpha(0.),
            })
            .when(self.disabled, |el| el.opacity(0.5))
            .text_size(px(14.))
            .line_height(px(line))
            .text_color(theme.foreground)
            .when(self.mono, |el| el.font_family(crate::MONO))
            .when(!multiline, |el| {
                el.h(px(self.height))
                    .items_center()
                    .rounded_full()
                    .overflow_hidden()
            })
            .when(multiline, |el| {
                el.items_start()
                    .py_3()
                    .rounded(px(24.))
                    .min_h(px(self.rows as f32 * line + 26.))
            })
            .when(self.bare, |el| {
                el.border_0()
                    .bg(gpui::transparent_black())
                    .shadow(Vec::new())
                    .px_1()
            })
            .when_some(self.leading, |el, glyph| {
                el.child(icon(glyph).size(px(14.)).flex_none().text_color(theme.mist))
            })
            .when(focused && !self.ringless && !self.bare, |el| {
                el.relative().child(
                    div()
                        .absolute()
                        .inset_0()
                        .border(px(3.))
                        .border_color(theme.primary.alpha(0.5))
                        .when(multiline, |el| el.rounded(px(23.)))
                        .when(!multiline, |el| el.rounded_full()),
                )
            })
            .child(div().flex_1().min_w_0().child(Field { input: cx.entity() }))
            .when_some(caps, |el, caps| {
                if multiline {
                    el.relative().child(
                        div()
                            .absolute()
                            .top(px(6.))
                            .right(px(6.))
                            .p(px(3.))
                            .rounded_full()
                            .bg(theme.raised)
                            .debug_selector(|| "caps-lock".into())
                            .child(caps),
                    )
                } else {
                    el.child(div().flex_none().debug_selector(|| "caps-lock".into()).child(caps))
                }
            })
            .children(reveal)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Modifiers, TestAppContext, VisualTestContext};

    use super::*;

    fn open(cx: &mut TestAppContext, make: fn(TextInput) -> TextInput) -> (Entity<TextInput>, &mut VisualTestContext) {
        cx.update(|cx| {
            bind(cx);
            cx.set_global(Theme::new(crate::Accent::INNDIGO, true));
        });
        let (input, cx) = cx.add_window_view(|_, cx| make(TextInput::new(cx)));
        input.update_in(cx, |input, window, cx| {
            input.set_value("hunter2", cx);
            window.focus(&input.focus, cx);
        });
        cx.run_until_parked();
        (input, cx)
    }

    #[gpui::test]
    fn the_eye_shows_and_hides_a_secret_without_taking_focus(cx: &mut TestAppContext) {
        let (input, cx) = open(cx, |i| i.secret());
        assert!(!input.read_with(cx, |i, _| i.display()).contains("hunter2"));

        let eye = cx.debug_bounds("reveal").unwrap().center();
        cx.simulate_click(eye, Modifiers::none());
        assert_eq!(input.read_with(cx, |i, _| i.display()), "hunter2");
        input.update_in(cx, |i, window, _| {
            assert!(i.focus.is_focused(window));
            assert!(!i.selecting);
            assert_eq!(i.selected, 7..7);
        });

        cx.simulate_click(eye, Modifiers::none());
        assert!(!input.read_with(cx, |i, _| i.display()).contains("hunter2"));
    }

    #[gpui::test]
    fn clearing_a_shown_secret_hides_it_again(cx: &mut TestAppContext) {
        let (input, cx) = open(cx, |i| i.secret());
        input.update(cx, |i, cx| {
            i.set_secret(false, cx);
            i.clear(cx);
        });
        assert!(input.read_with(cx, |i, _| i.secret));
        input.update(cx, |i, cx| i.set_secret(false, cx));
        cx.run_until_parked();
        assert!(cx.debug_bounds("reveal").is_some());
    }

    #[gpui::test]
    fn caps_lock_shows_in_the_focused_field(cx: &mut TestAppContext) {
        for make in [|i: TextInput| i, |i: TextInput| i.secret(), |i: TextInput| i.rows(4)] {
            let (_, cx) = open(cx, make);
            assert!(cx.debug_bounds("caps-lock").is_none());
            cx.simulate_capslock_change(true);
            assert!(cx.debug_bounds("caps-lock").is_some());
            cx.update(|window, cx| window.blur(cx));
            cx.run_until_parked();
            assert!(cx.debug_bounds("caps-lock").is_none());
        }
    }
}
