use std::fs::File;
use std::io::prelude::*;
use std::process::{Command, Output};

pub fn read(file_path: &str) -> std::io::Result<String> {
    let mut file = File::open(file_path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

pub fn write(file_path: &str, content: &str) -> std::io::Result<()> {
    let mut buffer = File::create(file_path)?;
    buffer.write_all(content.as_bytes())?;
    Ok(())
}

pub fn bash(command: &str) -> std::io::Result<Output> {
    let output: Result<Output, std::io::Error> =
        Command::new("bash").arg("-c").arg(command).output();
    output
}
