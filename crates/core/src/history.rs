use crate::document::Document;

const MAX_HISTORY: usize = 256;

#[derive(Debug, Clone)]
pub struct History {
    undo_stack: Vec<Document>,
    redo_stack: Vec<Document>,
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}

impl History {
    pub fn new() -> Self {
        Self {
            undo_stack: Vec::with_capacity(MAX_HISTORY),
            redo_stack: Vec::with_capacity(64),
        }
    }

    pub fn push_snapshot(&mut self, document: Document) {
        if self.undo_stack.len() >= MAX_HISTORY {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(document);
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, current: &Document) -> Option<Document> {
        self.undo_stack.pop().map(|snapshot| {
            self.redo_stack.push(current.clone());
            snapshot
        })
    }

    pub fn redo(&mut self, current: &Document) -> Option<Document> {
        self.redo_stack.pop().map(|snapshot| {
            self.undo_stack.push(current.clone());
            snapshot
        })
    }
}
