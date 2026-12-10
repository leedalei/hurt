use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone)]
pub struct TextEditor {
    pub lines: Vec<String>,
    pub cursor_row: usize,
    pub cursor_col: usize,
    pub scroll_row: usize,
    pub dirty: bool,
}

impl TextEditor {
    pub fn from_text(text: &str) -> Self {
        let mut lines: Vec<String> = text.lines().map(ToString::to_string).collect();
        if lines.is_empty() {
            lines.push(String::new());
        }
        Self {
            lines,
            cursor_row: 0,
            cursor_col: 0,
            scroll_row: 0,
            dirty: false,
        }
    }

    pub fn to_text(&self) -> String {
        let mut joined = self.lines.join("\n");
        if !joined.ends_with('\n') {
            joined.push('\n');
        }
        joined
    }

    pub fn handle_key(&mut self, event: KeyEvent) {
        match (event.code, event.modifiers) {
            (KeyCode::Up, _) if self.cursor_row > 0 => {
                self.cursor_row -= 1;
                self.clamp_col();
            }
            (KeyCode::Down, _) if self.cursor_row + 1 < self.lines.len() => {
                self.cursor_row += 1;
                self.clamp_col();
            }
            (KeyCode::Left, _) => {
                if self.cursor_col > 0 {
                    self.cursor_col -= 1;
                } else if self.cursor_row > 0 {
                    self.cursor_row -= 1;
                    self.cursor_col = self.current_line_len();
                }
            }
            (KeyCode::Right, _) => {
                let line_len = self.current_line_len();
                if self.cursor_col < line_len {
                    self.cursor_col += 1;
                } else if self.cursor_row + 1 < self.lines.len() {
                    self.cursor_row += 1;
                    self.cursor_col = 0;
                }
            }
            (KeyCode::Home, _) | (KeyCode::Char('a'), KeyModifiers::CONTROL) => {
                self.cursor_col = 0;
            }
            (KeyCode::End, _) | (KeyCode::Char('e'), KeyModifiers::CONTROL) => {
                self.cursor_col = self.current_line_len();
            }
            (KeyCode::PageUp, _) => {
                self.cursor_row = self.cursor_row.saturating_sub(12);
                self.clamp_col();
            }
            (KeyCode::PageDown, _) => {
                self.cursor_row = (self.cursor_row + 12).min(self.lines.len().saturating_sub(1));
                self.clamp_col();
            }
            (KeyCode::Enter, _) => {
                let byte_idx = self.char_to_byte_idx(self.cursor_row, self.cursor_col);
                let rest = self.lines[self.cursor_row].split_off(byte_idx);
                self.cursor_row += 1;
                self.lines.insert(self.cursor_row, rest);
                self.cursor_col = 0;
                self.dirty = true;
            }
            (KeyCode::Tab, _) => {
                self.insert_str("  ");
            }
            (KeyCode::Backspace, _) => {
                if self.cursor_col > 0 {
                    let start = self.char_to_byte_idx(self.cursor_row, self.cursor_col - 1);
                    let end = self.char_to_byte_idx(self.cursor_row, self.cursor_col);
                    self.lines[self.cursor_row].replace_range(start..end, "");
                    self.cursor_col -= 1;
                    self.dirty = true;
                } else if self.cursor_row > 0 {
                    let current = self.lines.remove(self.cursor_row);
                    self.cursor_row -= 1;
                    let prev_len = self.current_line_len();
                    self.lines[self.cursor_row].push_str(&current);
                    self.cursor_col = prev_len;
                    self.dirty = true;
                }
            }
            (KeyCode::Delete, _) => {
                let line_len = self.current_line_len();
                if self.cursor_col < line_len {
                    let start = self.char_to_byte_idx(self.cursor_row, self.cursor_col);
                    let end = self.char_to_byte_idx(self.cursor_row, self.cursor_col + 1);
                    self.lines[self.cursor_row].replace_range(start..end, "");
                    self.dirty = true;
                } else if self.cursor_row + 1 < self.lines.len() {
                    let next = self.lines.remove(self.cursor_row + 1);
                    self.lines[self.cursor_row].push_str(&next);
                    self.dirty = true;
                }
            }
            (KeyCode::Char('k'), KeyModifiers::CONTROL) => {
                let byte_idx = self.char_to_byte_idx(self.cursor_row, self.cursor_col);
                self.lines[self.cursor_row].truncate(byte_idx);
                self.dirty = true;
            }
            (KeyCode::Char(ch), modifiers)
                if !modifiers.contains(KeyModifiers::CONTROL)
                    && !modifiers.contains(KeyModifiers::ALT) =>
            {
                let byte_idx = self.char_to_byte_idx(self.cursor_row, self.cursor_col);
                self.lines[self.cursor_row].insert(byte_idx, ch);
                self.cursor_col += 1;
                self.dirty = true;
            }
            _ => {}
        }
    }

    pub fn insert_str(&mut self, text: &str) {
        for ch in text.chars() {
            if ch == '\n' {
                let byte_idx = self.char_to_byte_idx(self.cursor_row, self.cursor_col);
                let rest = self.lines[self.cursor_row].split_off(byte_idx);
                self.cursor_row += 1;
                self.lines.insert(self.cursor_row, rest);
                self.cursor_col = 0;
            } else {
                let byte_idx = self.char_to_byte_idx(self.cursor_row, self.cursor_col);
                self.lines[self.cursor_row].insert(byte_idx, ch);
                self.cursor_col += 1;
            }
        }
        self.dirty = true;
    }

    pub fn ensure_cursor_visible(&mut self, viewport_height: usize) {
        let height = viewport_height.max(1);
        if self.cursor_row < self.scroll_row {
            self.scroll_row = self.cursor_row;
        } else if self.cursor_row >= self.scroll_row + height {
            self.scroll_row = self.cursor_row + 1 - height;
        }
    }

    fn current_line_len(&self) -> usize {
        self.lines[self.cursor_row].chars().count()
    }

    fn clamp_col(&mut self) {
        let len = self.current_line_len();
        if self.cursor_col > len {
            self.cursor_col = len;
        }
    }

    fn char_to_byte_idx(&self, row: usize, col: usize) -> usize {
        self.lines[row]
            .char_indices()
            .nth(col)
            .map(|(idx, _)| idx)
            .unwrap_or_else(|| self.lines[row].len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_utf8_chinese_editing_safely() {
        let mut ed = TextEditor::from_text("# 接口测试\nGET http://localhost:8080\n");
        ed.cursor_row = 0;
        ed.cursor_col = 4; // after "# 接口"
        ed.handle_key(KeyEvent::new(KeyCode::Char('新'), KeyModifiers::NONE));
        assert_eq!(ed.lines[0], "# 接口新测试");
        ed.handle_key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
        assert_eq!(ed.lines[0], "# 接口测试");
        ed.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(ed.lines[0], "# 接口");
        assert_eq!(ed.lines[1], "测试");
    }
}
