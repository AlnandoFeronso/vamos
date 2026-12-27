use crate::text_buffer::*;
use crate::text_cursor::*;

const STATUS_BAR_HEIGHT: u16 = 2;
const LNUM_BAR_WIDTH: u16 = 4;

use crossterm::execute;
use crossterm::{
    event::{Event, poll, read},
    queue,
    style::Print,
    terminal,
    terminal::{disable_raw_mode, enable_raw_mode, size},
};
use std::io::{Stdout, Write, stdout};

pub fn init(stdout: &mut Stdout) -> std::io::Result<()> {
    enable_raw_mode()?;
    queue!(stdout, terminal::Clear(terminal::ClearType::All))?;
    stdout.flush()?;
    Ok(())
}

pub fn close(stdout: &mut Stdout) -> std::io::Result<()> {
    execute!(stdout, terminal::Clear(terminal::ClearType::All))?;
    disable_raw_mode()?;
    Ok(())
}

pub fn render(
    buffer: &TextBuffer,
    tcursor: &TextCursor,
    stdout: &mut Stdout,
) -> std::io::Result<()> {
    render_text_buffer(buffer, stdout);
    render_status_bar(buffer, tcursor, stdout);
    render_line_num(buffer, tcursor, stdout);
    queue!(
        stdout,
        crossterm::cursor::MoveTo(tcursor.x as u16 + LNUM_BAR_WIDTH, tcursor.y as u16)
    );
    stdout.flush()?;
    Ok(())
}

fn render_line_num(
    buffer: &TextBuffer,
    tcursor: &TextCursor,
    stdout: &mut Stdout,
) -> std::io::Result<()> {
    let (mut cols, mut rows) = size()?;
    rows -= STATUS_BAR_HEIGHT;
    for screen_row in 0..rows {
        queue!(
            stdout,
            crossterm::cursor::MoveTo(0, screen_row),
            Print(format!("{}", 1 + buffer.y + screen_row as u64))
        )?;
    }
    Ok(())
}

fn render_status_bar(
    buffer: &TextBuffer,
    tcursor: &TextCursor,
    stdout: &mut Stdout,
) -> std::io::Result<()> {
    let (mut cols, mut rows) = size()?;

    //print cursor position
    queue!(
        stdout,
        crossterm::cursor::MoveTo(LNUM_BAR_WIDTH, rows - STATUS_BAR_HEIGHT)
    )?;
    queue!(stdout, Print(format!("Cursor {}:{}", tcursor.y, tcursor.x)))?;
    queue!(
        stdout,
        crossterm::cursor::MoveTo(LNUM_BAR_WIDTH, rows - STATUS_BAR_HEIGHT + 1)
    )?;
    queue!(stdout, Print(&buffer.file_name))?;
    Ok(())
}

fn render_text_buffer(buffer: &TextBuffer, stdout: &mut Stdout) -> std::io::Result<()> {
    let (mut cols, mut rows) = size()?;
    cols -= LNUM_BAR_WIDTH;
    rows -= STATUS_BAR_HEIGHT;
    for screen_row in 0..rows {
        let file_row_idx = buffer.y as usize + screen_row as usize;

        queue!(
            stdout,
            crossterm::cursor::MoveTo(LNUM_BAR_WIDTH, screen_row)
        )?;

        if let Some(line) = buffer.data.get(file_row_idx) {
            let visible_slice: String = line
                .chars()
                .skip(buffer.x as usize)
                .take(cols as usize)
                .collect();

            queue!(stdout, Print(&visible_slice))?;
        }

        queue!(stdout, terminal::Clear(terminal::ClearType::UntilNewLine))?;
    }

    Ok(())
}
