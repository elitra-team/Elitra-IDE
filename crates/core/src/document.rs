use serde::{Deserialize, Serialize};

use crate::cursor::Cursor;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub lines: Vec<String>,
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    pub fn new() -> Self {
        Self {
            lines: vec![String::new()],
        }
    }

    pub fn load(&mut self, content: &str) {
        self.lines = content.lines().map(String::from).collect();
        if self.lines.is_empty() {
            self.lines.push(String::new());
        }
    }

    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn insert_char(&mut self, cursor: Cursor, c: char) {
        if let Some(line) = self.lines.get_mut(cursor.line) {
            let col = cursor.column.min(line.chars().count());
            let byte_pos = line.char_indices().nth(col).map(|(i, _)| i).unwrap_or(line.len());
            line.insert(byte_pos, c);
        }
    }

    pub fn delete_char(&mut self, line: usize, column: usize) {
        if let Some(line_str) = self.lines.get_mut(line) {
            if column > 0 && column <= line_str.chars().count() {
                let byte_pos = line_str.char_indices().nth(column - 1).map(|(i, _)| i);
                if let Some(pos) = byte_pos {
                    line_str.remove(pos);
                }
            }
        }
    }

    pub fn join_lines(&mut self, line: usize) {
        if line > 0 && line < self.lines.len() {
            let current = self.lines.remove(line);
            self.lines[line - 1].push_str(&current);
        }
    }

    pub fn join_lines_len(&self, line: usize) -> usize {
        if line > 0 && line < self.lines.len() {
            self.lines[line - 1].chars().count()
        } else {
            0
        }
    }

    pub fn insert_newline(&mut self, cursor: Cursor) {
        if cursor.line < self.lines.len() {
            let col = cursor.column.min(self.lines[cursor.line].chars().count());
            let byte_pos = self.lines[cursor.line]
                .char_indices()
                .nth(col)
                .map(|(i, _)| i)
                .unwrap_or(self.lines[cursor.line].len());
            let rest = self.lines[cursor.line][byte_pos..].to_string();
            self.lines[cursor.line].truncate(byte_pos);
            self.lines.insert(cursor.line + 1, rest);
        }
    }

    pub fn line_char_count(&self, line: usize) -> usize {
        self.lines.get(line).map(|l| l.chars().count()).unwrap_or(0)
    }

    pub fn char_count(&self) -> usize {
        self.lines.iter().map(|l| l.chars().count()).sum::<usize>() + self.lines.len().saturating_sub(1)
    }

    pub fn find_matching_bracket(&self, line: usize, column: usize) -> Option<(usize, usize)> {
        let current_line = self.lines.get(line)?;
        let ch = current_line.chars().nth(column)?;

        let (open, close) = match ch {
            '(' => ('(', ')'),
            ')' => ('(', ')'),
            '[' => ('[', ']'),
            ']' => ('[', ']'),
            '{' => ('{', '}'),
            '}' => ('{', '}'),
            _ => return None,
        };

        let is_open = ch == open;
        let mut depth = 0i32;

        let lines_iter = if is_open {
            (line..self.lines.len()).collect::<Vec<_>>()
        } else {
            (0..=line).rev().collect::<Vec<_>>()
        };

        for &li in &lines_iter {
            let line_text = &self.lines[li];
            let chars: Vec<char> = line_text.chars().collect();

            let (start, end, step) = if is_open {
                if li == line { (column as isize + 1, chars.len() as isize, 1isize) } else { (0, chars.len() as isize, 1isize) }
            } else {
                if li == line { (column as isize - 1, -1isize, -1isize) } else { (chars.len() as isize - 1, -1isize, -1isize) }
            };

            let mut i = start;
            while i != end {
                match chars.get(i as usize) {
                    Some(&c) if c == open => depth += 1,
                    Some(&c) if c == close => {
                        depth -= 1;
                        if depth == 0 {
                            return Some((li, i as usize));
                        }
                    }
                    _ => {}
                }
                i += step;
            }
        }
        None
    }
}
