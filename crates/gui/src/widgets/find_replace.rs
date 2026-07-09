use egui::{Key, Ui};

use elitra_core::Buffer;

use crate::theme::Theme;

#[derive(Debug, Default)]
pub struct FindReplace {
    pub open: bool,
    pub query: String,
    pub replace: String,
    pub case_sensitive: bool,
    pub use_regex: bool,
    pub match_count: usize,
    pub current_match: usize,
}

impl FindReplace {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        buffer: &mut Buffer,
        theme: &Theme,
    ) {
        if !self.open {
            return;
        }

        egui::Window::new("Find & Replace")
            .resizable(true)
            .collapsible(false)
            .title_bar(true)
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 50.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label("Find:");
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut self.query)
                            .desired_width(250.0)
                            .hint_text("Search..."),
                    );

                    if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        self.find_next(buffer);
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("Replace:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.replace)
                            .desired_width(250.0)
                            .hint_text("Replace with..."),
                    );
                });

                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.case_sensitive, "Case sensitive");
                    ui.checkbox(&mut self.use_regex, "Regex");
                });

                ui.separator();

                ui.horizontal(|ui| {
                    if ui.button("Find Next").clicked() {
                        self.find_next(buffer);
                    }
                    if ui.button("Find Previous").clicked() {
                        self.find_previous(buffer);
                    }
                    ui.separator();
                    if ui.button("Replace").clicked() {
                        self.replace_current(buffer);
                    }
                    if ui.button("Replace All").clicked() {
                        self.replace_all(buffer);
                    }
                    ui.separator();
                    if ui.button("Close").clicked() {
                        self.open = false;
                    }
                });

                if self.match_count > 0 {
                    ui.label(
                        egui::RichText::new(format!(
                            "Match {}/{}",
                            self.current_match, self.match_count
                        ))
                        .color(theme.text_dim)
                        .small(),
                    );
                } else if !self.query.is_empty() {
                    ui.label(
                        egui::RichText::new("No matches found")
                            .color(theme.text_dim)
                            .small(),
                    );
                }
            });
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
        if self.open {
            self.match_count = 0;
            self.current_match = 0;
        }
    }

    fn find_next(&mut self, buffer: &mut Buffer) {
        if self.query.is_empty() {
            return;
        }

        let text = buffer.document.text();
        let text_chars: Vec<char> = text.chars().collect();
        let text_len = text_chars.len();

        let query_chars: Vec<char> = self.query.chars().collect();
        let query_len = query_chars.len();

        if query_len == 0 || query_len > text_len {
            self.match_count = 0;
            self.current_match = 0;
            return;
        }

        let current_char_offset = buffer.cursor.column
            + buffer.document.lines[..buffer.cursor.line]
                .iter()
                .map(|l| l.chars().count() + 1)
                .sum::<usize>();

        let mut found = None;

        for i in current_char_offset..=text_len.saturating_sub(query_len) {
            if self.matches_at(&text_chars, i, &query_chars) {
                found = Some(i);
                break;
            }
        }

        if found.is_none() {
            for i in 0..=text_len.saturating_sub(query_len) {
                if self.matches_at(&text_chars, i, &query_chars) {
                    found = Some(i);
                    break;
                }
            }
        }

        if let Some(char_pos) = found {
            self.match_count = self.count_matches(&text_chars, &query_chars);
            self.current_match = self.find_match_number(&text_chars, &query_chars, char_pos);
            let (line, col) = Self::char_pos_to_line_col(&buffer.document, char_pos);
            buffer.cursor.line = line;
            buffer.cursor.column = col;
        }
    }

    fn find_previous(&mut self, buffer: &mut Buffer) {
        if self.query.is_empty() {
            return;
        }

        let text = buffer.document.text();
        let text_chars: Vec<char> = text.chars().collect();
        let text_len = text_chars.len();

        let query_chars: Vec<char> = self.query.chars().collect();
        let query_len = query_chars.len();

        if query_len == 0 || query_len > text_len {
            return;
        }

        let current_char_offset = buffer.cursor.column
            + buffer.document.lines[..buffer.cursor.line]
                .iter()
                .map(|l| l.chars().count() + 1)
                .sum::<usize>();

        let mut found = None;

        for i in (0..=current_char_offset.saturating_sub(query_len)).rev() {
            if self.matches_at(&text_chars, i, &query_chars) {
                found = Some(i);
                break;
            }
        }

        if found.is_none() {
            for i in (0..=text_len.saturating_sub(query_len)).rev() {
                if self.matches_at(&text_chars, i, &query_chars) {
                    found = Some(i);
                    break;
                }
            }
        }

        if let Some(char_pos) = found {
            self.match_count = self.count_matches(&text_chars, &query_chars);
            let (line, col) = Self::char_pos_to_line_col(&buffer.document, char_pos);
            buffer.cursor.line = line;
            buffer.cursor.column = col;
        }
    }

    fn matches_at(&self, text_chars: &[char], pos: usize, query_chars: &[char]) -> bool {
        if pos + query_chars.len() > text_chars.len() {
            return false;
        }
        if self.case_sensitive {
            text_chars[pos..pos + query_chars.len()] == *query_chars
        } else {
            text_chars[pos..pos + query_chars.len()]
                .iter()
                .zip(query_chars.iter())
                .all(|(a, b)| a.to_lowercase().eq(b.to_lowercase()))
        }
    }

    fn replace_current(&mut self, buffer: &mut Buffer) {
        if self.query.is_empty() {
            return;
        }

        let text = buffer.document.text();
        let text_chars: Vec<char> = text.chars().collect();
        let query_chars: Vec<char> = self.query.chars().collect();
        let replace_chars: Vec<char> = self.replace.chars().collect();

        let current_char_offset = buffer.cursor.column
            + buffer.document.lines[..buffer.cursor.line]
                .iter()
                .map(|l| l.chars().count() + 1)
                .sum::<usize>();

        if self.matches_at(&text_chars, current_char_offset, &query_chars) {
            buffer.history.push_snapshot(buffer.document.clone());

            let line = buffer.cursor.line;
            let col = buffer.cursor.column;
            let query_char_len = query_chars.len();

            if let Some(line_str) = buffer.document.lines.get_mut(line) {
                let line_chars: Vec<char> = line_str.chars().collect();
                if col + query_char_len <= line_chars.len() {
                    let new_line: String = line_chars[..col]
                        .iter()
                        .chain(replace_chars.iter())
                        .chain(line_chars[col + query_char_len..].iter())
                        .collect();
                    *line_str = new_line;
                    buffer.cursor.column += replace_chars.len();
                    buffer.is_modified = true;
                }
            }
        }
    }

    fn replace_all(&mut self, buffer: &mut Buffer) {
        if self.query.is_empty() {
            return;
        }

        buffer.history.push_snapshot(buffer.document.clone());

        let text = buffer.document.text();
        let text_chars: Vec<char> = text.chars().collect();
        let query_chars: Vec<char> = self.query.chars().collect();
        let replace_chars: Vec<char> = self.replace.chars().collect();

        let mut result = Vec::new();
        let mut i = 0;

        while i < text_chars.len() {
            if i + query_chars.len() <= text_chars.len()
                && self.matches_at(&text_chars, i, &query_chars)
            {
                result.extend_from_slice(&replace_chars);
                i += query_chars.len();
            } else {
                result.push(text_chars[i]);
                i += 1;
            }
        }

        let new_text: String = result.into_iter().collect();
        buffer.document.load(&new_text);
        buffer.is_modified = true;
        self.match_count = 0;
        self.current_match = 0;
    }

    fn count_matches(&self, text_chars: &[char], query_chars: &[char]) -> usize {
        if query_chars.is_empty() || query_chars.len() > text_chars.len() {
            return 0;
        }
        let mut count = 0;
        for i in 0..=text_chars.len() - query_chars.len() {
            if self.matches_at(text_chars, i, query_chars) {
                count += 1;
            }
        }
        count
    }

    fn find_match_number(&self, text_chars: &[char], query_chars: &[char], target: usize) -> usize {
        let mut num = 0;
        for i in 0..=text_chars.len().saturating_sub(query_chars.len()) {
            if self.matches_at(text_chars, i, query_chars) {
                num += 1;
                if i == target {
                    return num;
                }
            }
        }
        num
    }

    fn char_pos_to_line_col(doc: &elitra_core::Document, char_pos: usize) -> (usize, usize) {
        let mut remaining = char_pos;
        for (line_idx, line) in doc.lines.iter().enumerate() {
            let line_chars = line.chars().count();
            if remaining <= line_chars {
                return (line_idx, remaining);
            }
            remaining -= line_chars + 1;
        }
        let last = doc.lines.len().saturating_sub(1);
        (last, doc.lines.get(last).map(|l| l.chars().count()).unwrap_or(0))
    }
}
