use std::fs::File;
use std::io::prelude::*;
use std::process::{Command, Output};

pub const TOOLSLIST: &'static str = r#"[{
                        "type": "function",
                        "function": {
                            "name": "read",
                            "description": "Read and return the contents of a file",
                            "parameters": {
                            "type": "object",
                            "properties": {
                                "file_path": {
                                "type": "string",
                                "description": "The path to the file to read"
                                }
                            },
                            "required": ["file_path"]
                                }
                            }
                        },
                        {
                        "type": "function",
                        "function": {
                            "name": "write",
                            "description": "Write content to a file",
                            "parameters": {
                                "type": "object",
                                "required": ["file_path", "content"],
                                "properties": {
                                    "file_path": {
                                    "type": "string",
                                    "description": "The path of the file to write to"
                                    },
                                    "content": {
                                    "type": "string",
                                    "description": "The content to write to the file"
                                    }
                                }
                            }
                        }
                        },
                        {
                        "type": "function",
                        "function": {
                            "name": "bash",
                            "description": "Execute a shell command",
                            "parameters": {
                                "type": "object",
                                "required": ["command"],
                                "properties": {
                                    "command": {
                                    "type": "string",
                                    "description": "The command to execute"
                                    }
                                }
                            }
                        }
                        },
                        {
                        "type": "function",
                        "function": {
                            "name": "skill",
                            "description": "Load a skill's instructions into the conversation",
                            "parameters": {
                                "type": "object",
                                "required": ["name"],
                                "properties": {
                                "name": { "type": "string", "description": "The name of the skill to use" },
                                "args": { "type": "string", "description": "Optional arguments for the skill" }
                                }
                            }
                        }
                        }
]"#;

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
