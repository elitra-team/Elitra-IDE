use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::cursor::Cursor;
use crate::document::Document;
use crate::history::History;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Buffer {
    pub path: Option<PathBuf>,
    pub document: Document,
    pub cursor: Cursor,
    pub selection: Option<(Cursor, Cursor)>,
    #[serde(skip)]
    pub history: History,
    pub is_modified: bool,
    pub is_new: bool,
}

impl Default for Buffer {
    fn default() -> Self {
        Self::new()
    }
}

impl Buffer {
    pub fn new() -> Self {
        Self {
            path: None,
            document: Document::new(),
            cursor: Cursor::default(),
            selection: None,
            history: History::new(),
            is_modified: false,
            is_new: true,
        }
    }

    pub fn from_path(path: PathBuf) -> std::io::Result<Self> {
        let content = std::fs::read_to_string(&path)?;
        let mut document = Document::new();
        document.load(&content);
        Ok(Self {
            path: Some(path),
            document,
            cursor: Cursor::default(),
            selection: None,
            history: History::new(),
            is_modified: false,
            is_new: false,
        })
    }

    pub fn save(&mut self) -> std::io::Result<()> {
        if let Some(path) = &self.path {
            std::fs::write(path, self.document.text())?;
            self.is_modified = false;
        }
        Ok(())
    }

    pub fn has_selection(&self) -> bool {
        self.selection.is_some()
    }

    pub fn selection_range(&self) -> Option<(Cursor, Cursor)> {
        self.selection.map(|(a, h)| {
            if Self::cursor_before(&a, &h) { (a, h) } else { (h, a) }
        })
    }

    fn cursor_before(a: &Cursor, b: &Cursor) -> bool {
        a.line < b.line || (a.line == b.line && a.column <= b.column)
    }

    fn selection_to_range(sel: &(Cursor, Cursor)) -> ((usize, usize), (usize, usize)) {
        let (start, end) = if Self::cursor_before(&sel.0, &sel.1) {
            (sel.0, sel.1)
        } else {
            (sel.1, sel.0)
        };
        ((start.line, start.column), (end.line, end.column))
    }

    pub fn delete_selection(&mut self) {
        if let Some(sel) = self.selection.take() {
            self.history.push_snapshot(self.document.clone());
            let ((start_line, start_col), (end_line, end_col)) = Self::selection_to_range(&sel);

            if start_line == end_line {
                if let Some(line) = self.document.lines.get_mut(start_line) {
                    let chars: Vec<char> = line.chars().collect();
                    let new_line: String = chars[..start_col]
                        .iter()
                        .chain(chars[end_col..].iter())
                        .collect();
                    *line = new_line;
                }
            } else {
                let end_line_str = self.document.lines.get(end_line)
                    .map(|l| {
                        let chars: Vec<char> = l.chars().collect();
                        if end_col < chars.len() {
                            chars[end_col..].iter().collect::<String>()
                        } else {
                            String::new()
                        }
                    })
                    .unwrap_or_default();

                if let Some(line) = self.document.lines.get_mut(start_line) {
                    let chars: Vec<char> = line.chars().collect();
                    let prefix: String = chars[..start_col].iter().collect();
                    *line = prefix + &end_line_str;
                }

                let lines_to_remove = end_line - start_line;
                for _ in 0..lines_to_remove {
                    if start_line + 1 < self.document.lines.len() {
                        self.document.lines.remove(start_line + 1);
                    }
                }
            }

            self.cursor.line = start_line;
            self.cursor.column = start_col;
            self.is_modified = true;
        }
    }

    pub fn copy_selection(&self) -> Option<String> {
        self.selection_range().map(|(start, end)| {
            let sl = start.line;
            let sc = start.column;
            let el = end.line;
            let ec = end.column;
            if sl == el {
                self.document.lines.get(sl)
                    .map(|line| {
                        let chars: Vec<char> = line.chars().collect();
                        chars[sc..ec].iter().collect()
                    })
                    .unwrap_or_default()
            } else {
                let mut result = String::new();
                for i in sl..=el {
                    if let Some(line) = self.document.lines.get(i) {
                        let chars: Vec<char> = line.chars().collect();
                        if i == sl {
                            result.extend(chars[sc..].iter());
                        } else if i == el {
                            result.push('\n');
                            result.extend(chars[..ec].iter());
                        } else {
                            result.push('\n');
                            result.extend(chars.iter());
                        }
                    }
                }
                result
            }
        })
    }

    pub fn cut_selection(&mut self) -> Option<String> {
        let text = self.copy_selection();
        if text.is_some() {
            self.delete_selection();
        }
        text
    }

    pub fn paste(&mut self, text: &str) {
        if self.selection.is_some() {
            self.delete_selection();
        }
        self.history.push_snapshot(self.document.clone());

        let lines: Vec<&str> = text.split('\n').collect();
        if lines.is_empty() {
            return;
        }

        let cur_line = self.cursor.line;
        let cur_col = self.cursor.column;

        if lines.len() == 1 {
            if let Some(line) = self.document.lines.get_mut(cur_line) {
                let byte_pos = line.char_indices().nth(cur_col).map(|(i, _)| i).unwrap_or(line.len());
                line.insert_str(byte_pos, lines[0]);
                self.cursor.column += lines[0].chars().count();
            }
        } else {
            let after: String = self.document.lines.get(cur_line)
                .map(|l| l.chars().skip(cur_col).collect())
                .unwrap_or_default();

            if let Some(line) = self.document.lines.get_mut(cur_line) {
                let byte_pos = line.char_indices().nth(cur_col).map(|(i, _)| i).unwrap_or(line.len());
                line.truncate(byte_pos);
                line.push_str(lines[0]);
            }

            for (i, line_text) in lines[1..].iter().enumerate() {
                let insert_idx = cur_line + 1 + i;
                if i == lines.len() - 2 {
                    let mut new_line = line_text.to_string();
                    new_line.push_str(&after);
                    self.document.lines.insert(insert_idx, new_line);
                } else {
                    self.document.lines.insert(insert_idx, line_text.to_string());
                }
            }

            self.cursor.line = cur_line + lines.len() - 1;
            self.cursor.column = lines.last().map(|l| l.chars().count()).unwrap_or(0);
        }

        self.is_modified = true;
    }

    pub fn clear_selection(&mut self) {
        self.selection = None;
    }

    pub fn start_selection(&mut self) {
        if self.selection.is_none() {
            self.selection = Some((self.cursor, self.cursor));
        }
    }

    pub fn update_selection(&mut self) {
        if let Some(ref mut sel) = self.selection {
            sel.1 = self.cursor;
        }
    }

    pub fn insert_char(&mut self, c: char) {
        if self.selection.is_some() {
            self.delete_selection();
        }
        self.history.push_snapshot(self.document.clone());

        let close = match c {
            '(' => Some(')'),
            '[' => Some(']'),
            '{' => Some('}'),
            '"' => Some('"'),
            '\'' => Some('\''),
            _ => None,
        };

        self.document.insert_char(self.cursor, c);
        self.cursor.column += 1;

        if let Some(close_char) = close {
            self.document.insert_char(self.cursor, close_char);
            self.cursor.column -= 1;
        }

        self.is_modified = true;
    }

    pub fn delete_char(&mut self) {
        if self.selection.is_some() {
            self.delete_selection();
            return;
        }
        if self.cursor.column > 0 {
            self.history.push_snapshot(self.document.clone());
            self.document.delete_char(self.cursor.line, self.cursor.column);
            self.cursor.column -= 1;
            self.is_modified = true;
        } else if self.cursor.line > 0 {
            self.history.push_snapshot(self.document.clone());
            let prev_line_len = self.document.join_lines_len(self.cursor.line);
            self.document.join_lines(self.cursor.line);
            self.cursor.line -= 1;
            self.cursor.column = prev_line_len;
            self.is_modified = true;
        }
    }

    pub fn delete_forward(&mut self) {
        if self.selection.is_some() {
            self.delete_selection();
            return;
        }
        let line_len = self.document.line_char_count(self.cursor.line);
        if self.cursor.column < line_len {
            self.history.push_snapshot(self.document.clone());
            self.document.delete_char(self.cursor.line, self.cursor.column + 1);
            self.is_modified = true;
        } else if self.cursor.line + 1 < self.document.line_count() {
            self.history.push_snapshot(self.document.clone());
            self.document.join_lines(self.cursor.line + 1);
            self.is_modified = true;
        }
    }

    pub fn newline(&mut self) {
        if self.selection.is_some() {
            self.delete_selection();
        }

        let indent: String = self.document.lines.get(self.cursor.line)
            .map(|line| {
                line.chars().take_while(|c| c.is_whitespace()).collect()
            })
            .unwrap_or_default();

        let last_char = self.document.lines.get(self.cursor.line)
            .and_then(|line| {
                let chars: Vec<char> = line.chars().collect();
                if self.cursor.column > 0 && self.cursor.column <= chars.len() {
                    Some(chars[self.cursor.column - 1])
                } else {
                    None
                }
            });

        self.history.push_snapshot(self.document.clone());
        self.document.insert_newline(self.cursor);
        self.cursor.line += 1;

        if let Some(ch) = last_char {
            match ch {
                '{' | '[' | '(' => {
                    let extra_indent = "    ";
                    let new_indent = format!("{}{}", indent, extra_indent);
                    if let Some(line) = self.document.lines.get_mut(self.cursor.line) {
                        line.insert_str(0, &new_indent);
                    }
                    self.cursor.column = new_indent.chars().count();
                }
                _ => {
                    if let Some(line) = self.document.lines.get_mut(self.cursor.line) {
                        line.insert_str(0, &indent);
                    }
                    self.cursor.column = indent.chars().count();
                }
            }
        } else {
            if let Some(line) = self.document.lines.get_mut(self.cursor.line) {
                line.insert_str(0, &indent);
            }
            self.cursor.column = indent.chars().count();
        }

        self.is_modified = true;
    }

    pub fn cursor_offset(&self) -> usize {
        self.cursor.offset(&self.document)
    }
}
