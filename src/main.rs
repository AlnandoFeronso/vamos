mod input_manager;
mod renderer;
mod text_buffer;
mod text_cursor;

use input_manager::*;
use renderer::*;
use std::env;
use std::io::{Stdout, Write, stdout};
use text_buffer::*;
use text_cursor::*;

fn init_app(stdout: &mut Stdout) -> std::io::Result<(TextBuffer)> {
    let buffer = match env::args().nth(1) {
        None => TextBuffer::new(),
        Some(path) => TextBuffer::from_path(path.as_str())?,
    };
    renderer::init(stdout)?;
    Ok(buffer)
}

fn main() -> std::io::Result<()> {
    let mut stdout = stdout();
    let mut buffer = init_app(&mut stdout)?;
    let mut cursor = TextCursor::new();
    loop {
        render(&buffer, &cursor, &mut stdout)?;
        if handle_event(&mut buffer, &mut cursor).unwrap() {
            break;
        }
    }
    renderer::close()?;
    Ok(())
}
