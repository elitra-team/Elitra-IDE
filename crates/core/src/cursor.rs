use serde::{Deserialize, Serialize};

use crate::document::Document;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cursor {
    pub line: usize,
    pub column: usize,
}

impl Default for Cursor {
    fn default() -> Self {
        Self { line: 0, column: 0 }
    }
}

impl Cursor {
    pub fn new(line: usize, column: usize) -> Self {
        Self { line, column }
    }

    pub fn offset(&self, doc: &Document) -> usize {
        let mut offset = 0;
        for i in 0..self.line.min(doc.lines.len()) {
            offset += doc.lines[i].chars().count() + 1;
        }
        offset + self.column
    }

    pub fn move_left(&mut self, doc: &Document) {
        if self.column > 0 {
            self.column -= 1;
        } else if self.line > 0 {
            self.line -= 1;
            self.column = doc.lines.get(self.line).map(|l| l.chars().count()).unwrap_or(0);
        }
    }

    pub fn move_right(&mut self, doc: &Document) {
        let line_len = doc.lines.get(self.line).map(|l| l.chars().count()).unwrap_or(0);
        if self.column < line_len {
            self.column += 1;
        } else if self.line + 1 < doc.lines.len() {
            self.line += 1;
            self.column = 0;
        }
    }

    pub fn move_up(&mut self, doc: &Document) {
        if self.line > 0 {
            self.line -= 1;
            let line_len = doc.lines.get(self.line).map(|l| l.chars().count()).unwrap_or(0);
            self.column = self.column.min(line_len);
        }
    }

    pub fn move_down(&mut self, doc: &Document) {
        if self.line + 1 < doc.lines.len() {
            self.line += 1;
            let line_len = doc.lines.get(self.line).map(|l| l.chars().count()).unwrap_or(0);
            self.column = self.column.min(line_len);
        }
    }

    pub fn home(&mut self) {
        self.column = 0;
    }

    pub fn end(&mut self, doc: &Document) {
        self.column = doc.lines.get(self.line).map(|l| l.chars().count()).unwrap_or(0);
    }
}

pub fn offset_to_position(doc: &Document, offset: usize) -> (usize, usize) {
    let mut current = 0;
    for (line_idx, line) in doc.lines.iter().enumerate() {
        let line_chars = line.chars().count();
        if current + line_chars >= offset {
            return (line_idx, offset - current);
        }
        current += line_chars + 1;
    }
    let last_line = doc.lines.len().saturating_sub(1);
    (last_line, doc.lines.get(last_line).map(|l| l.chars().count()).unwrap_or(0))
}
