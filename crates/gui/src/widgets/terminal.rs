use std::io::{Read, Write};
use std::thread;

use crossbeam_channel::{bounded, Receiver};
use egui::{Key, Rect, Sense, Ui, Vec2};
use portable_pty::{CommandBuilder, NativePtySystem, PtySize, PtySystem};

use crate::theme::Theme;

const DEFAULT_COLS: u16 = 120;
const DEFAULT_ROWS: u16 = 30;

#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub ch: char,
    pub fg: egui::Color32,
    pub bg: egui::Color32,
    pub bold: bool,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            ch: ' ',
            fg: egui::Color32::from_rgb(204, 204, 204),
            bg: egui::Color32::TRANSPARENT,
            bold: false,
        }
    }
}

#[derive(Clone)]
pub struct TerminalLine {
    pub cells: Vec<Cell>,
}

impl TerminalLine {
    fn new(cols: usize) -> Self {
        Self {
            cells: vec![Cell::default(); cols],
        }
    }
}

struct AnsiState {
    fg: egui::Color32,
    bg: egui::Color32,
    bold: bool,
    params: Vec<u32>,
    in_esc: bool,
    in_csi: bool,
}

impl Default for AnsiState {
    fn default() -> Self {
        Self {
            fg: egui::Color32::from_rgb(204, 204, 204),
            bg: egui::Color32::TRANSPARENT,
            bold: false,
            params: Vec::new(),
            in_esc: false,
            in_csi: false,
        }
    }
}

pub struct TerminalState {
    pub lines: Vec<TerminalLine>,
    pub cursor_row: usize,
    pub cursor_col: usize,
    pub scroll_offset: usize,
    cols: usize,
    rows: usize,
    ansi: AnsiState,
}

impl TerminalState {
    fn new(cols: usize, rows: usize) -> Self {
        let mut lines = Vec::with_capacity(rows * 2);
        for _ in 0..rows {
            lines.push(TerminalLine::new(cols));
        }
        Self {
            lines,
            cursor_row: 0,
            cursor_col: 0,
            scroll_offset: 0,
            cols,
            rows,
            ansi: AnsiState::default(),
        }
    }

    fn ensure_lines(&mut self) {
        while self.lines.len() <= self.cursor_row {
            self.lines.push(TerminalLine::new(self.cols));
        }
    }

    fn scroll_up(&mut self, count: usize) {
        for _ in 0..count {
            self.lines.remove(0);
            self.lines.push(TerminalLine::new(self.cols));
        }
        if self.scroll_offset > 0 {
            self.scroll_offset = self.scroll_offset.saturating_sub(1);
        }
    }

    fn process_byte(&mut self, byte: u8) {
            if byte == 0x1b {
                self.ansi.in_esc = true;
                return;
            }

            if self.ansi.in_esc {
                if byte == b'[' {
                    self.ansi.in_csi = true;
                    self.ansi.in_esc = false;
                    self.ansi.params.clear();
                    return;
                }
                self.ansi.in_esc = false;
                return;
            }

            if self.ansi.in_csi {
                if byte >= 0x30 && byte <= 0x3f {
                    if byte == b';' {
                        self.ansi.params.push(0);
                    } else {
                        if self.ansi.params.is_empty() {
                            self.ansi.params.push(0);
                        }
                        let last = self.ansi.params.last_mut().unwrap();
                        *last = *last * 10 + (byte - b'0') as u32;
                    }
                    return;
                }

                self.ansi.in_csi = false;

                match byte {
                    b'm' => {
                        self.apply_sgr();
                    }
                    b'A' => {
                        let n = self.ansi.params.first().copied().unwrap_or(1) as usize;
                        self.cursor_row = self.cursor_row.saturating_sub(n);
                    }
                    b'B' => {
                        let n = self.ansi.params.first().copied().unwrap_or(1) as usize;
                        self.cursor_row = (self.cursor_row + n).min(self.lines.len().saturating_sub(1));
                    }
                    b'C' => {
                        let n = self.ansi.params.first().copied().unwrap_or(1) as usize;
                        self.cursor_col = (self.cursor_col + n).min(self.cols.saturating_sub(1));
                    }
                    b'D' => {
                        let n = self.ansi.params.first().copied().unwrap_or(1) as usize;
                        self.cursor_col = self.cursor_col.saturating_sub(n);
                    }
                    b'H' | b'f' => {
                        let row = self.ansi.params.first().copied().unwrap_or(1) as usize;
                        let col = self.ansi.params.get(1).copied().unwrap_or(1) as usize;
                        self.cursor_row = row.saturating_sub(1).min(self.lines.len().saturating_sub(1));
                        self.cursor_col = col.saturating_sub(1).min(self.cols.saturating_sub(1));
                    }
                    b'J' => {
                        let mode = self.ansi.params.first().copied().unwrap_or(0);
                        match mode {
                            0 => {
                                if let Some(line) = self.lines.get_mut(self.cursor_row) {
                                    for i in self.cursor_col..line.cells.len() {
                                        line.cells[i] = Cell::default();
                                    }
                                }
                                for i in (self.cursor_row + 1)..self.lines.len() {
                                    self.lines[i] = TerminalLine::new(self.cols);
                                }
                            }
                            2 => {
                                for line in &mut self.lines {
                                    *line = TerminalLine::new(self.cols);
                                }
                                self.cursor_row = 0;
                                self.cursor_col = 0;
                            }
                            _ => {}
                        }
                    }
                    b'K' => {
                        let mode = self.ansi.params.first().copied().unwrap_or(0);
                        if let Some(line) = self.lines.get_mut(self.cursor_row) {
                            match mode {
                                0 => {
                                    for i in self.cursor_col..line.cells.len() {
                                        line.cells[i] = Cell::default();
                                    }
                                }
                                2 => {
                                    *line = TerminalLine::new(self.cols);
                                }
                                _ => {}
                            }
                        }
                    }
                    b'L' => {
                        let n = self.ansi.params.first().copied().unwrap_or(1) as usize;
                        for _ in 0..n {
                            self.lines.insert(self.cursor_row, TerminalLine::new(self.cols));
                        }
                        while self.lines.len() > self.rows + 100 {
                            self.lines.remove(0);
                        }
                    }
                    b'M' => {
                        let n = self.ansi.params.first().copied().unwrap_or(1) as usize;
                        for _ in 0..n {
                            if self.cursor_row < self.lines.len() {
                                self.lines.remove(self.cursor_row);
                            }
                        }
                        while self.lines.len() < self.rows {
                            self.lines.push(TerminalLine::new(self.cols));
                        }
                    }
                    b'P' => {
                        let n = self.ansi.params.first().copied().unwrap_or(1) as usize;
                        if let Some(line) = self.lines.get_mut(self.cursor_row) {
                            let start = self.cursor_col;
                            let end = (start + n).min(line.cells.len());
                            if end > start {
                                line.cells.drain(start..end);
                                while line.cells.len() < self.cols {
                                    line.cells.push(Cell::default());
                                }
                            }
                        }
                    }
                    b'X' => {
                        let n = self.ansi.params.first().copied().unwrap_or(1) as usize;
                        if let Some(line) = self.lines.get_mut(self.cursor_row) {
                            for i in self.cursor_col..(self.cursor_col + n).min(line.cells.len()) {
                                line.cells[i] = Cell::default();
                            }
                        }
                    }
                    b'd' => {
                        let row = self.ansi.params.first().copied().unwrap_or(1) as usize;
                        self.cursor_row = row.saturating_sub(1).min(self.lines.len().saturating_sub(1));
                    }
                    b'r' => {
                        self.cursor_row = 0;
                        self.cursor_col = 0;
                    }
                    _ => {}
                }
                return;
            }

            match byte {
                b'\n' | b'\x0b' | b'\x0c' => {
                    self.cursor_row += 1;
                    if self.cursor_row >= self.lines.len() {
                        self.scroll_up(1);
                        self.cursor_row = self.rows.saturating_sub(1);
                    }
                }
                b'\r' => {
                    self.cursor_col = 0;
                }
                b'\t' => {
                    self.cursor_col = ((self.cursor_col / 8) + 1) * 8;
                    if self.cursor_col >= self.cols {
                        self.cursor_col = 0;
                        self.cursor_row += 1;
                        if self.cursor_row >= self.lines.len() {
                            self.scroll_up(1);
                            self.cursor_row = self.rows.saturating_sub(1);
                        }
                    }
                }
                b'\x08' => {
                    self.cursor_col = self.cursor_col.saturating_sub(1);
                }
                b'\x07' => {}
                _ => {
                    if byte >= 0x20 {
                        self.ensure_lines();
                        if let Some(line) = self.lines.get_mut(self.cursor_row) {
                            if self.cursor_col < line.cells.len() {
                                line.cells[self.cursor_col] = Cell {
                                    ch: byte as char,
                                    fg: self.ansi.fg,
                                    bg: self.ansi.bg,
                                    bold: self.ansi.bold,
                                };
                            }
                        }
                        self.cursor_col += 1;
                        if self.cursor_col >= self.cols {
                            self.cursor_col = 0;
                            self.cursor_row += 1;
                            if self.cursor_row >= self.lines.len() {
                                self.scroll_up(1);
                                self.cursor_row = self.rows.saturating_sub(1);
                            }
                        }
                    }
                }
            }
    }

    fn apply_sgr(&mut self) {
        if self.ansi.params.is_empty() {
            self.ansi.fg = egui::Color32::from_rgb(204, 204, 204);
            self.ansi.bg = egui::Color32::TRANSPARENT;
            self.ansi.bold = false;
            return;
        }

        let mut i = 0;
        while i < self.ansi.params.len() {
            match self.ansi.params[i] {
                0 => {
                    self.ansi.fg = egui::Color32::from_rgb(204, 204, 204);
                    self.ansi.bg = egui::Color32::TRANSPARENT;
                    self.ansi.bold = false;
                }
                1 => self.ansi.bold = true,
                22 => self.ansi.bold = false,
                30..=37 => {
                    self.ansi.fg = ansi_color(self.ansi.params[i] - 30, self.ansi.bold);
                }
                38 => {
                    i += 1;
                    if i < self.ansi.params.len() && self.ansi.params[i] == 5 {
                        i += 1;
                        if i < self.ansi.params.len() {
                            self.ansi.fg = ansi_256_color(self.ansi.params[i]);
                        }
                    } else if i < self.ansi.params.len() && self.ansi.params[i] == 2 {
                        i += 3;
                        if i < self.ansi.params.len() {
                            let r = self.ansi.params[i - 2] as u8;
                            let g = self.ansi.params[i - 1] as u8;
                            let b = self.ansi.params[i] as u8;
                            self.ansi.fg = egui::Color32::from_rgb(r, g, b);
                        }
                    }
                }
                39 => self.ansi.fg = egui::Color32::from_rgb(204, 204, 204),
                40..=47 => {
                    self.ansi.bg = ansi_color(self.ansi.params[i] - 40, false);
                }
                48 => {
                    i += 1;
                    if i < self.ansi.params.len() && self.ansi.params[i] == 5 {
                        i += 1;
                        if i < self.ansi.params.len() {
                            self.ansi.bg = ansi_256_color(self.ansi.params[i]);
                        }
                    } else if i < self.ansi.params.len() && self.ansi.params[i] == 2 {
                        i += 3;
                        if i < self.ansi.params.len() {
                            let r = self.ansi.params[i - 2] as u8;
                            let g = self.ansi.params[i - 1] as u8;
                            let b = self.ansi.params[i] as u8;
                            self.ansi.bg = egui::Color32::from_rgb(r, g, b);
                        }
                    }
                }
                49 => self.ansi.bg = egui::Color32::TRANSPARENT,
                _ => {}
            }
            i += 1;
        }
    }
}

fn ansi_color(n: u32, bold: bool) -> egui::Color32 {
    let (r, g, b) = match n {
        0 => (0, 0, 0),
        1 => (170, 0, 0),
        2 => (0, 170, 0),
        3 => (170, 85, 0),
        4 => (0, 0, 170),
        5 => (170, 0, 170),
        6 => (0, 170, 170),
        7 => (170, 170, 170),
        _ => (204, 204, 204),
    };
    let factor = if bold { 1.5 } else { 1.0 };
    egui::Color32::from_rgb(
        (r as f32 * factor).min(255.0) as u8,
        (g as f32 * factor).min(255.0) as u8,
        (b as f32 * factor).min(255.0) as u8,
    )
}

fn ansi_256_color(n: u32) -> egui::Color32 {
    match n {
        0 => egui::Color32::from_rgb(0, 0, 0),
        1 => egui::Color32::from_rgb(128, 0, 0),
        2 => egui::Color32::from_rgb(0, 128, 0),
        3 => egui::Color32::from_rgb(128, 128, 0),
        4 => egui::Color32::from_rgb(0, 0, 128),
        5 => egui::Color32::from_rgb(128, 0, 128),
        6 => egui::Color32::from_rgb(0, 128, 128),
        7 => egui::Color32::from_rgb(192, 192, 192),
        8 => egui::Color32::from_rgb(128, 128, 128),
        9 => egui::Color32::from_rgb(255, 0, 0),
        10 => egui::Color32::from_rgb(0, 255, 0),
        11 => egui::Color32::from_rgb(255, 255, 0),
        12 => egui::Color32::from_rgb(0, 0, 255),
        13 => egui::Color32::from_rgb(255, 0, 255),
        14 => egui::Color32::from_rgb(0, 255, 255),
        15 => egui::Color32::from_rgb(255, 255, 255),
        16..=231 => {
            let idx = n - 16;
            let b = (idx % 6) as u8 * 51;
            let g = ((idx / 6) % 6) as u8 * 51;
            let r = (idx / 36) as u8 * 51;
            egui::Color32::from_rgb(r, g, b)
        }
        232..=255 => {
            let gray = ((n - 232) as u8 * 10) + 8;
            egui::Color32::from_rgb(gray, gray, gray)
        }
        _ => egui::Color32::from_rgb(204, 204, 204),
    }
}

#[allow(dead_code)]
pub struct TerminalBackend {
    writer: Option<Box<dyn Write + Send>>,
    reader_thread: Option<thread::JoinHandle<()>>,
    rx: Receiver<Vec<u8>>,
    child: Option<Box<dyn portable_pty::Child + Send>>,
}

impl TerminalBackend {
    pub fn spawn(cwd: &std::path::Path) -> Self {
        let pty_system = NativePtySystem::default();
        let size = PtySize {
            rows: DEFAULT_ROWS,
            cols: DEFAULT_COLS,
            pixel_width: 0,
            pixel_height: 0,
        };

        let pair = pty_system.openpty(size).unwrap();

        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());
        let mut cmd = CommandBuilder::new(&shell);
        cmd.cwd(cwd);

        let child = pair.slave.spawn_command(cmd).unwrap();
        let reader = pair.master.try_clone_reader().unwrap();
        let writer = pair.master.take_writer().unwrap();

        let (tx, rx) = bounded(64);

        let reader_thread = thread::spawn(move || {
            let mut reader = reader;
            let mut buf = [0u8; 4096];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        let data = buf[..n].to_vec();
                        if tx.send(data).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });

        Self {
            writer: Some(writer),
            reader_thread: Some(reader_thread),
            rx,
            child: Some(child),
        }
    }

    pub fn write_input(&mut self, data: &[u8]) {
        if let Some(writer) = &mut self.writer {
            let _ = writer.write_all(data);
            let _ = writer.flush();
        }
    }

    pub fn try_read_output(&self) -> Option<Vec<u8>> {
        self.rx.try_recv().ok()
    }

    pub fn resize(&self, cols: u16, rows: u16) {
        // We can't access the master pty here since it was moved.
        // Resize will be handled on next spawn.
        let _ = (cols, rows);
    }

    pub fn is_alive(&self) -> bool {
        self.child.is_some()
    }
}

pub struct TerminalWidget {
    pub state: TerminalState,
    pub backend: Option<TerminalBackend>,
    pub visible: bool,
    pub cwd: std::path::PathBuf,
}

impl TerminalWidget {
    pub fn new(cwd: std::path::PathBuf) -> Self {
        Self {
            state: TerminalState::new(DEFAULT_COLS as usize, DEFAULT_ROWS as usize),
            backend: None,
            visible: false,
            cwd,
        }
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
        if self.visible && self.backend.is_none() {
            self.spawn_shell();
        }
    }

    pub fn spawn_shell(&mut self) {
        self.backend = Some(TerminalBackend::spawn(&self.cwd));
        self.state = TerminalState::new(DEFAULT_COLS as usize, DEFAULT_ROWS as usize);
    }

    pub fn show(&mut self, ui: &mut Ui, theme: &Theme) {
        if !self.visible {
            return;
        }

        if let Some(backend) = &self.backend {
            while let Some(data) = backend.try_read_output() {
                for &byte in &data {
                    self.state.process_byte(byte);
                }
            }
        }

        let font_size = 13.0;
        let char_width = font_size * 0.6;
        let line_height = font_size * 1.4;

        let available = ui.available_size();
        let visible_rows = (available.y / line_height) as usize;
        let cols = (available.x / char_width) as usize;

        if cols != self.state.cols || visible_rows != self.state.rows {
            self.state.cols = cols;
            self.state.rows = visible_rows;
        }

        let total_lines = self.state.lines.len();
        let max_scroll = total_lines.saturating_sub(visible_rows);
        self.state.scroll_offset = self.state.scroll_offset.min(max_scroll);

        let (response, painter) = ui.allocate_painter(
            Vec2::new(available.x, available.y.min(visible_rows as f32 * line_height)),
            Sense::click(),
        );

        let rect = response.rect;

        painter.rect_filled(rect, 0.0, theme.editor_bg);

        let start = self.state.scroll_offset;
        let end = (start + visible_rows).min(total_lines);

        for (idx, row) in (start..end).enumerate() {
            let y = rect.top() + idx as f32 * line_height;
            if let Some(line) = self.state.lines.get(row) {
                let mut x_offset = 0.0_f32;
                for cell in &line.cells {
                    if cell.ch != ' ' {
                        let color = if cell.bg != egui::Color32::TRANSPARENT {
                            painter.rect_filled(
                                Rect::from_min_size(
                                    egui::pos2(rect.left() + x_offset, y),
                                    Vec2::new(char_width, line_height),
                                ),
                                0.0,
                                cell.bg,
                            );
                            cell.fg
                        } else {
                            cell.fg
                        };

                        let text = cell.ch.to_string();
                        painter.text(
                            egui::pos2(rect.left() + x_offset, y),
                            egui::Align2::LEFT_TOP,
                            &text,
                            egui::FontId::monospace(font_size),
                            color,
                        );
                    }
                    x_offset += char_width;
                }
            }
        }

        if self.backend.is_some() && !self.state.lines.is_empty() {
            let cursor_y = self.state.cursor_row as f32 * line_height - self.state.scroll_offset as f32 * line_height;
            if cursor_y >= 0.0 && cursor_y < rect.height() {
                let cursor_x = self.state.cursor_col as f32 * char_width;
                let cursor_rect = Rect::from_min_size(
                    egui::pos2(rect.left() + cursor_x, rect.top() + cursor_y),
                    Vec2::new(char_width, line_height),
                );
                painter.rect_filled(cursor_rect, 0.0, theme.cursor);
            }
        }

        if response.has_focus() {
            let scroll = ui.input(|i| i.raw_scroll_delta.y);
            if scroll != 0.0 {
                let scroll_lines = (scroll / line_height) as i32;
                if scroll_lines > 0 {
                    self.state.scroll_offset = self.state.scroll_offset.saturating_sub(scroll_lines.unsigned_abs() as usize);
                } else {
                    let max_scroll = self.state.lines.len().saturating_sub(visible_rows);
                    self.state.scroll_offset = (self.state.scroll_offset + scroll_lines.unsigned_abs() as usize).min(max_scroll);
                }
            }

            ui.input(|i| {
                for event in &i.events {
                    match event {
                        egui::Event::Text(text) => {
                            if let Some(backend) = &mut self.backend {
                                backend.write_input(text.as_bytes());
                            }
                        }
                        egui::Event::Key { key, pressed, .. } => {
                            if *pressed {
                                let bytes = match key {
                                    Key::Enter => Some(b"\r".to_vec()),
                                    Key::Backspace => Some(b"\x08".to_vec()),
                                    Key::Delete => Some(b"\x1b[3~".to_vec()),
                                    Key::Tab => Some(b"\t".to_vec()),
                                    Key::Escape => Some(b"\x1b".to_vec()),
                                    Key::ArrowUp => Some(b"\x1b[A".to_vec()),
                                    Key::ArrowDown => Some(b"\x1b[B".to_vec()),
                                    Key::ArrowRight => Some(b"\x1b[C".to_vec()),
                                    Key::ArrowLeft => Some(b"\x1b[D".to_vec()),
                                    Key::Home => Some(b"\x1b[H".to_vec()),
                                    Key::End => Some(b"\x1b[F".to_vec()),
                                    Key::PageUp => Some(b"\x1b[5~".to_vec()),
                                    Key::PageDown => Some(b"\x1b[6~".to_vec()),
                                    _ => None,
                                };

                                if let Some(bytes) = bytes {
                                    if let Some(backend) = &mut self.backend {
                                        backend.write_input(&bytes);
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            });
        }

        ui.ctx().request_repaint();
    }
}
