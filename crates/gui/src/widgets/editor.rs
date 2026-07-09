use egui::{Key, Rect, Ui, Vec2};

use elitra_core::{Buffer, Cursor, SyntaxHighlighter};
use elitra_core::syntax::TokenKind;

use crate::theme::Theme;

pub struct EditorState {
    pub scroll_offset: f32,
    pub highlighter: SyntaxHighlighter,
    pub font_size: f32,
    pub line_height: f32,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            scroll_offset: 0.0,
            highlighter: SyntaxHighlighter::new(),
            font_size: 14.0,
            line_height: 20.0,
        }
    }
}

pub struct EditorWidget;

impl EditorWidget {
    pub fn show(ui: &mut Ui, buffer: &mut Buffer, theme: &Theme, state: &mut EditorState) {
        let font_size = state.font_size;
        let line_height = state.line_height;
        let gutter_width = 60.0_f32;
        let char_width = font_size * 0.6_f32;

        let lang = buffer
            .path
            .as_ref()
            .and_then(|p| p.extension())
            .and_then(|e| e.to_str())
            .map(|e| state.highlighter.lang_for_extension(e))
            .unwrap_or("rust");

        let response = ui.allocate_response(
            ui.available_size(),
            egui::Sense::click_and_drag(),
        );

        if response.clicked() {
            buffer.clear_selection();
            ui.ctx().request_repaint();
        }

        let kb = ui.ctx().input(|i| {
            let mut actions = Vec::new();
            let has_modifiers = i.modifiers.command || i.modifiers.shift || i.modifiers.alt;

            for event in &i.events {
                match event {
                    egui::Event::Text(text) => {
                        if !has_modifiers {
                            for c in text.chars() {
                                if !c.is_control() || c == '\t' {
                                    actions.push(EditorAction::InsertChar(c));
                                }
                            }
                        }
                    }
                    egui::Event::Copy => actions.push(EditorAction::Copy),
                    egui::Event::Cut => actions.push(EditorAction::Cut),
                    egui::Event::Paste(text) => actions.push(EditorAction::Paste(text.clone())),
                    egui::Event::Key { key, pressed, modifiers, .. } => {
                        if *pressed {
                            let ctrl = modifiers.command;
                            let shift = modifiers.shift;

                            match key {
                                Key::Backspace => actions.push(EditorAction::Backspace),
                                Key::Delete => actions.push(EditorAction::Delete),
                                Key::Enter => actions.push(EditorAction::Newline),
                                Key::Tab => actions.push(EditorAction::InsertChar('\t')),
                                Key::ArrowLeft => {
                                    if shift { actions.push(EditorAction::SelectLeft); }
                                    else { actions.push(EditorAction::MoveLeft); }
                                }
                                Key::ArrowRight => {
                                    if shift { actions.push(EditorAction::SelectRight); }
                                    else { actions.push(EditorAction::MoveRight); }
                                }
                                Key::ArrowUp => {
                                    if shift { actions.push(EditorAction::SelectUp); }
                                    else { actions.push(EditorAction::MoveUp); }
                                }
                                Key::ArrowDown => {
                                    if shift { actions.push(EditorAction::SelectDown); }
                                    else { actions.push(EditorAction::MoveDown); }
                                }
                                Key::Home => {
                                    if shift { actions.push(EditorAction::SelectHome); }
                                    else { actions.push(EditorAction::Home); }
                                }
                                Key::End => {
                                    if shift { actions.push(EditorAction::SelectEnd); }
                                    else { actions.push(EditorAction::End); }
                                }
                                Key::Z if ctrl && !shift => actions.push(EditorAction::Undo),
                                Key::Z if ctrl && shift => actions.push(EditorAction::Redo),
                                Key::Y if ctrl => actions.push(EditorAction::Redo),
                                Key::A if ctrl => actions.push(EditorAction::SelectAll),
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
            }
            actions
        });

        for action in kb {
            Self::apply_action(buffer, action, ui);
        }

        let area_rect = response.rect;

        let gutter_rect = Rect::from_min_max(
            area_rect.min,
            egui::pos2(area_rect.left() + gutter_width, area_rect.max.y),
        );
        let code_rect = Rect::from_min_max(
            egui::pos2(area_rect.left() + gutter_width, area_rect.min.y),
            area_rect.max,
        );

        ui.painter().rect_filled(area_rect, 0.0, theme.editor_bg);
        ui.painter().rect_filled(gutter_rect, 0.0, theme.gutter_bg);

        ui.painter().line_segment(
            [
                egui::pos2(gutter_rect.right(), gutter_rect.top()),
                egui::pos2(gutter_rect.right(), gutter_rect.bottom()),
            ],
            egui::Stroke::new(1.0_f32, theme.border_light),
        );

        let line_count = buffer.document.line_count();
        let total_height = line_count as f32 * line_height;
        let visible_start = (state.scroll_offset / line_height).floor() as usize;
        let visible_end = ((state.scroll_offset + area_rect.height()) / line_height).ceil() as usize + 1;
        let visible_end = visible_end.min(line_count);

        let scroll_delta = ui.ctx().input(|i| {
            i.events.iter().find_map(|e| {
                if let egui::Event::MouseWheel { delta, .. } = e {
                    Some(*delta)
                } else {
                    None
                }
            })
        });

        if let Some(delta) = scroll_delta {
            state.scroll_offset = (state.scroll_offset - delta.y * 30.0)
                .max(0.0)
                .min((total_height - area_rect.height()).max(0.0));
            ui.ctx().request_repaint();
        }

        let sel_range = buffer.selection_range();
        let has_focus = ui.memory(|m| m.focused().is_some()) || response.has_focus();

        if has_focus {
            let cursor_y = buffer.cursor.line as f32 * line_height - state.scroll_offset;
            if cursor_y >= -line_height && cursor_y <= area_rect.height() {
                let cursor_rect = Rect::from_min_size(
                    egui::pos2(code_rect.left(), area_rect.top() + cursor_y),
                    Vec2::new(code_rect.width(), line_height),
                );
                ui.painter().rect_filled(cursor_rect, 2.0, theme.current_line);
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        egui::pos2(code_rect.left(), area_rect.top() + cursor_y),
                        Vec2::new(2.0, line_height),
                    ),
                    0.0,
                    egui::Color32::from_rgba_premultiplied(
                        theme.accent.r(), theme.accent.g(), theme.accent.b(), 60,
                    ),
                );
            }
        }

        for i in visible_start..visible_end {
            let line = &buffer.document.lines[i];
            let y = area_rect.top() + i as f32 * line_height - state.scroll_offset;

            let is_current_line = i == buffer.cursor.line;
            let line_num_color = if is_current_line {
                theme.line_number_active
            } else {
                theme.line_number
            };

            let line_num = format!("{:>4}", i + 1);
            ui.painter().text(
                egui::pos2(gutter_rect.right() - 8.0, y + line_height * 0.5),
                egui::Align2::RIGHT_CENTER,
                &line_num,
                egui::FontId::monospace(font_size),
                line_num_color,
            );

            if is_current_line {
                let dot_rect = Rect::from_center_size(
                    egui::pos2(gutter_rect.left() + 7.0, y + line_height * 0.5),
                    Vec2::splat(5.0),
                );
                ui.painter().circle_filled(dot_rect.center(), 2.5, theme.accent);
            }

            if let Some((start, end)) = sel_range {
                let sl = start.line;
                let sc = start.column;
                let el = end.line;
                let ec = end.column;
                if i >= sl && i <= el {
                    let sel_start_col = if i == sl { sc } else { 0 };
                    let sel_end_col = if i == el { ec } else { line.chars().count() };

                    if sel_start_col < sel_end_col {
                        let x1 = Self::col_to_x(sel_start_col, line, 0.0, char_width, code_rect.left());
                        let x2 = Self::col_to_x(sel_end_col, line, 0.0, char_width, code_rect.left());
                        let sel_rect = Rect::from_min_max(
                            egui::pos2(x1, y),
                            egui::pos2(x2, y + line_height),
                        );
                        ui.painter().rect_filled(sel_rect, 0.0, theme.selection_bg);
                    }
                }
            }

            let line_rect = Rect::from_min_max(
                egui::pos2(code_rect.left(), y),
                egui::pos2(area_rect.right(), y + line_height),
            );
            if ui.rect_contains_pointer(line_rect) && ui.input(|i| i.pointer.any_click()) {
                let click_pos = ui.input(|i| i.pointer.interact_pos().unwrap_or_default());
                let col_float = (click_pos.x - code_rect.left()) / char_width;
                let col = col_float.round() as usize;
                let max_col = line.chars().count();
                let col = col.min(max_col);
                buffer.cursor.line = i;
                buffer.cursor.column = col;
                ui.ctx().request_repaint();
            }

            let tokens = state.highlighter.highlight(lang, line);
            let mut x_offset = 0.0_f32;

            for token in &tokens {
                let line_chars: Vec<char> = line.chars().collect();
                let start = token.start.min(line_chars.len());
                let end = token.end.min(line_chars.len());
                if start >= end {
                    continue;
                }
                let text: String = line_chars[start..end].iter().collect();
                if text.is_empty() {
                    continue;
                }

                let color = if is_current_line && start < buffer.cursor.column && end > buffer.cursor.column {
                    theme.cursor
                } else {
                    Self::token_color(token.kind, theme)
                };

                ui.painter().text(
                    egui::pos2(code_rect.left() + x_offset, y + line_height * 0.5),
                    egui::Align2::LEFT_CENTER,
                    &text,
                    egui::FontId::monospace(font_size),
                    color,
                );
                x_offset += text.chars().map(|c| {
                    if c == '\t' { 4.0_f32 } else { 1.0_f32 }
                }).sum::<f32>() * char_width;
            }

            if is_current_line && has_focus {
                let cursor_screen_x = Self::col_to_x(
                    buffer.cursor.column, line, 0.0, char_width, code_rect.left()
                );

                let cursor_rect = Rect::from_min_size(
                    egui::pos2(cursor_screen_x, y + 2.0),
                    Vec2::new(2.5, line_height - 4.0),
                );
                ui.painter().rect_filled(cursor_rect, 1.0, theme.cursor);

                if let Some((match_line, match_col)) = buffer.document.find_matching_bracket(buffer.cursor.line, buffer.cursor.column) {
                    if let Some(match_line_text) = buffer.document.lines.get(match_line) {
                        let match_x = Self::col_to_x(match_col, match_line_text, 0.0, char_width, code_rect.left());
                        let match_y = match_line as f32 * line_height - state.scroll_offset;
                        if match_y >= -line_height && match_y <= area_rect.height() {
                            let ch = match_line_text.chars().nth(match_col).unwrap_or(' ');
                            let text = ch.to_string();
                            let match_rect = Rect::from_min_size(
                                egui::pos2(match_x - 1.0, area_rect.top() + match_y + 1.0),
                                Vec2::new(char_width + 2.0, line_height - 2.0),
                            );
                            ui.painter().rect_filled(match_rect, 2.0, theme.matching_bracket);
                            ui.painter().text(
                                egui::pos2(match_x, area_rect.top() + match_y + line_height * 0.5),
                                egui::Align2::LEFT_CENTER,
                                &text,
                                egui::FontId::monospace(font_size),
                                theme.editor_bg,
                            );
                        }
                    }
                }
            }
        }

        let cursor_line_f = buffer.cursor.line as f32;
        let cursor_y_in_view = cursor_line_f * line_height - state.scroll_offset;
        if cursor_y_in_view < 0.0 {
            state.scroll_offset = cursor_line_f * line_height;
        } else if cursor_y_in_view + line_height > area_rect.height() {
            state.scroll_offset = cursor_line_f * line_height - area_rect.height() + line_height * 2.0;
        }
    }

    fn col_to_x(col: usize, line: &str, gutter_width: f32, char_width: f32, left: f32) -> f32 {
        let before: String = line.chars().take(col).collect();
        let offset: f32 = before.chars().map(|c| {
            if c == '\t' { 4.0_f32 } else { 1.0_f32 }
        }).sum::<f32>() * char_width;
        left + gutter_width + offset
    }

    fn apply_action(buffer: &mut Buffer, action: EditorAction, ui: &Ui) {
        match action {
            EditorAction::InsertChar(c) => buffer.insert_char(c),
            EditorAction::Backspace => buffer.delete_char(),
            EditorAction::Delete => buffer.delete_forward(),
            EditorAction::Newline => buffer.newline(),
            EditorAction::MoveLeft => { buffer.clear_selection(); buffer.cursor.move_left(&buffer.document); }
            EditorAction::MoveRight => { buffer.clear_selection(); buffer.cursor.move_right(&buffer.document); }
            EditorAction::MoveUp => { buffer.clear_selection(); buffer.cursor.move_up(&buffer.document); }
            EditorAction::MoveDown => { buffer.clear_selection(); buffer.cursor.move_down(&buffer.document); }
            EditorAction::Home => { buffer.clear_selection(); buffer.cursor.home(); }
            EditorAction::End => { buffer.clear_selection(); buffer.cursor.end(&buffer.document); }
            EditorAction::SelectLeft => { buffer.start_selection(); buffer.cursor.move_left(&buffer.document); buffer.update_selection(); }
            EditorAction::SelectRight => { buffer.start_selection(); buffer.cursor.move_right(&buffer.document); buffer.update_selection(); }
            EditorAction::SelectUp => { buffer.start_selection(); buffer.cursor.move_up(&buffer.document); buffer.update_selection(); }
            EditorAction::SelectDown => { buffer.start_selection(); buffer.cursor.move_down(&buffer.document); buffer.update_selection(); }
            EditorAction::SelectHome => { buffer.start_selection(); buffer.cursor.home(); buffer.update_selection(); }
            EditorAction::SelectEnd => { buffer.start_selection(); buffer.cursor.end(&buffer.document); buffer.update_selection(); }
            EditorAction::Undo => {
                buffer.clear_selection();
                let current = buffer.document.clone();
                if let Some(snapshot) = buffer.history.undo(&current) {
                    buffer.document = snapshot;
                    buffer.is_modified = true;
                }
            }
            EditorAction::Redo => {
                buffer.clear_selection();
                let current = buffer.document.clone();
                if let Some(snapshot) = buffer.history.redo(&current) {
                    buffer.document = snapshot;
                    buffer.is_modified = true;
                }
            }
            EditorAction::SelectAll => {
                let last_line = buffer.document.line_count().saturating_sub(1);
                let anchor = Cursor::new(0, 0);
                let head = Cursor::new(last_line, buffer.document.line_char_count(last_line));
                buffer.selection = Some((anchor, head));
                buffer.cursor = head;
            }
            EditorAction::Copy => {
                if let Some(text) = buffer.copy_selection() {
                    ui.ctx().copy_text(text);
                }
            }
            EditorAction::Cut => {
                if let Some(text) = buffer.cut_selection() {
                    ui.ctx().copy_text(text);
                }
            }
            EditorAction::Paste(text) => {
                if !text.is_empty() {
                    buffer.paste(&text);
                }
            }
        }
    }

    fn token_color(kind: TokenKind, theme: &Theme) -> egui::Color32 {
        match kind {
            TokenKind::Keyword => theme.syntax_keyword,
            TokenKind::Type => theme.syntax_type,
            TokenKind::String => theme.syntax_string,
            TokenKind::Comment => theme.syntax_comment,
            TokenKind::Number => theme.syntax_number,
            TokenKind::Function => theme.syntax_function,
            TokenKind::Lifetime => theme.syntax_lifetime,
            TokenKind::Attribute => theme.syntax_attribute,
            TokenKind::Operator => theme.syntax_operator,
            TokenKind::Punctuation => theme.syntax_punctuation,
            TokenKind::Identifier | TokenKind::Whitespace => theme.text,
        }
    }
}

enum EditorAction {
    InsertChar(char),
    Backspace,
    Delete,
    Newline,
    MoveLeft,
    MoveRight,
    MoveUp,
    MoveDown,
    Home,
    End,
    SelectLeft,
    SelectRight,
    SelectUp,
    SelectDown,
    SelectHome,
    SelectEnd,
    Undo,
    Redo,
    SelectAll,
    Copy,
    Cut,
    Paste(String),
}
