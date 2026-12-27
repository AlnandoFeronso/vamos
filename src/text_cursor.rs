use crate::text_buffer::TextBuffer;

#[derive(Clone)]
pub struct TextCursor {
    pub x: u64,
    pub y: u64,
    last_x: u64,
}

impl TextCursor {
    pub fn new() -> Self {
        Self {
            x: (0),
            y: (0),
            last_x: (0),
        }
    }
    pub fn from(_x: u64, _y: u64) -> Self {
        Self {
            x: (_x),
            y: (_y),
            last_x: (0),
        }
    }

    pub fn move_to(&mut self, x: u64, y: u64) {
        self.x = x;
        self.y = y;
    }

    pub fn move_left(&mut self, buffer: &mut TextBuffer) {
        let x = self.x;
        if self.x != 0 {
            self.x -= 1;
        }
        self.last_x = self.x;
        if self.fix_cursor(buffer) {
            self.x = x;
            self.last_x = self.x;
        }
    }

    pub fn move_right(&mut self, buffer: &mut TextBuffer) {
        let x = self.x;
        self.x += 1;
        self.last_x = self.x;
        if self.fix_cursor(buffer) {
            self.x = x;
            self.last_x = self.x;
        }
    }

    pub fn move_up(&mut self, buffer: &mut TextBuffer) {
        let y = self.y;
        if self.y != 0 {
            self.y -= 1;
        }
        if self.fix_cursor(buffer) {
            self.y = y;
        }
    }

    pub fn move_down(&mut self, buffer: &mut TextBuffer) {
        let y = self.y;
        self.y += 1;
        if self.fix_cursor(buffer) {
            self.y = y;
        }
    }

    fn fix_cursor(&mut self, buffer: &mut TextBuffer) -> bool {
        if self.y >= buffer.data.len() as u64 {
            return true;
        }
        let line_len = buffer.data[self.y as usize].len() as u64;
        if line_len <= self.x {
            self.x = line_len - 1;
        } else {
            self.x = self.last_x;
        }

        false
    }
}
