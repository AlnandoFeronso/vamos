use std::{
    fs::File,
    io,
    io::{BufRead, BufReader},
    str::FromStr,
};

use crate::text_cursor::*;

pub struct TextBuffer {
    pub data: Vec<String>,
    pub file_name: String,
    pub file: Option<File>,
    pub x: u64,
    pub y: u64,
    pub has_changed: bool,
}

impl TextBuffer {
    pub fn new() -> Self {
        Self {
            data: vec![String::new(); 1],
            file_name: String::from("[No Name]"),
            file: None,
            x: 0,
            y: 0,
            has_changed: false,
        }
    }

    pub fn from_path(path: &str) -> io::Result<Self> {
        let file = match File::open(path) {
            Ok(f) => f,
            Err(_) => File::create(path)?,
        };
        let reader = BufReader::new(&file);

        let mut lines: Vec<String> = reader.lines().collect::<Result<_, _>>()?;

        if lines.is_empty() {
            lines.push(String::new());
        }

        Ok(Self {
            data: lines,
            file_name: String::from_str(path).unwrap(),
            file: Some(file),
            x: 0,
            y: 0,
            has_changed: false,
        })
    }

    //TODO: be able to write to files
}
