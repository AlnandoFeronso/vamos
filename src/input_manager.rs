use crate::text_buffer::*;
use crate::text_cursor::*;

use crossterm::cursor;
use crossterm::event::*;

use std::{io, time::Duration};

#[derive(Debug, Eq, PartialEq)]
pub enum VamosEvent {
    CURSOR_UP,
    CURSOR_DOWN,
    CURSOR_LEFT,
    CURSOR_RIGHT,
    DELETE_CHAR_AT_CURSOR,
    INPUT_CHAR_AT_CURSOR(char),
    NONE,
    CLOSE_EDITOR,
    WRITE_FILE,
    RESIZE(u16, u16),
}

use VamosEvent::*;

// PARSE INPUT -> EVENT_T
// EVENT_T -> DO SOMETHING

pub fn handle_input(buffer: &mut TextBuffer, cursor: &mut TextCursor) -> io::Result<VamosEvent> {
    let ev = get_event()?;
    handle_event(buffer, cursor, &ev)?;
    Ok(ev)
}

pub fn get_event() -> io::Result<VamosEvent> {
    //TODO: CHECK IF 500 is okay
    if poll(Duration::from_millis(500))? {
        match read()? {
            Event::FocusGained => println!("FocusGained"),
            Event::FocusLost => println!("FocusLost"),
            Event::Key(event) => return Ok(get_event_from_keys(event)),
            Event::Paste(data) => println!("Pasted {:?}", data),
            Event::Mouse(event) => println!("{:?}", event),
            Event::Resize(width, height) => println!("New size {}x{}", width, height),
        }
    }

    Ok(NONE)
}
pub fn handle_event(
    buffer: &mut TextBuffer,
    cursor: &mut TextCursor,
    event: &VamosEvent,
) -> io::Result<VamosEvent> {
    match event {
        CURSOR_UP => cursor.move_up(buffer),
        CURSOR_DOWN => cursor.move_down(buffer),
        CURSOR_LEFT => cursor.move_left(buffer),
        CURSOR_RIGHT => cursor.move_right(buffer),
        _ => return Ok(NONE),
    }

    Ok(NONE)
}

fn get_event_from_keys(event: KeyEvent) -> VamosEvent {
    if event.kind != KeyEventKind::Press {
        return NONE;
    }

    match event.code {
        KeyCode::Char(c) => {
            if c == 'q' {
                return CLOSE_EDITOR;
            }
            INPUT_CHAR_AT_CURSOR(c)
        }
        KeyCode::Right => CURSOR_RIGHT,
        KeyCode::Up => CURSOR_UP,
        KeyCode::Down => CURSOR_DOWN,
        KeyCode::Left => CURSOR_LEFT,
        _ => NONE,
    }
}
