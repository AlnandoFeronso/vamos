use crate::text_buffer::*;
use crate::text_cursor::*;

use crossterm::{
    event::{Event, poll, read},
    style::Print,
    terminal::{disable_raw_mode, enable_raw_mode, size},
    *,
};

use std::{
    alloc::Layout,
    collections, env,
    fs::File,
    io::{BufRead, BufReader},
    time::Duration,
};
pub fn handle_event(buffer: &mut TextBuffer, cursor: &mut TextCursor) -> std::io::Result<bool> {
    if poll(Duration::from_millis(500))? {
        match read()? {
            Event::FocusGained => println!("FocusGained"),
            Event::FocusLost => println!("FocusLost"),
            Event::Key(event) => return Ok(true),
            Event::Paste(data) => println!("Pasted {:?}", data),
            Event::Mouse(event) => println!("{:?}", event),
            Event::Resize(width, height) => println!("New size {}x{}", width, height),
        }
    } else {
    }
    Ok(false)
}

fn handle_keys(buffer: &mut TextBuffer, cursor: &mut TextCursor) -> std::io::Result<bool> {
    Ok(false)
}
