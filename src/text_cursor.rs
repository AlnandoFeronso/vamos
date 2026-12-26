pub struct TextCursor {
    pub x: u64,
    pub y: u64,
}

impl TextCursor {
    pub fn new() -> Self {
        Self { x: (0), y: (0) }
    }
    pub fn from(_x: u64, _y: u64) -> Self {
        Self { x: (_x), y: (_y) }
    }

    pub fn move_to(&mut self, x: u64, y: u64) {
        self.x = x;
        self.y = y;
    }

    pub fn move_left(&mut self) {
        if self.x != 0 {
            self.x -= 1;
        }
    }

    pub fn move_right(&mut self) {
        self.x += 1;
    }

    pub fn move_up(&mut self) {
        if self.y != 0 {
            self.y -= 1;
        }
    }

    pub fn move_donw(&mut self) {
        self.y += 1;
    }
}
