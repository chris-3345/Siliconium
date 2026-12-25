mod command;
mod session;

use crate::command::Command;

use anyhow;
use rustyline::{DefaultEditor, error::ReadlineError};

fn main() -> anyhow::Result<()> {
    let mut editor = DefaultEditor::new()?;
    loop {
        let line = match editor.readline("> ") {
            Ok(line) => line,
            Err(ReadlineError::Interrupted) => break,
            Err(ReadlineError::Eof) => break,
            Err(e) => {
                eprintln!("Error: {e}");
                break;
            }
        };

        if line.trim().is_empty() {
            continue;
        }

        editor.add_history_entry(&line)?;

        let cmd = match command::parse(&line) {
            Ok(command) => command,
            Err(e) => {
                eprintln!("Error: {e}");
                continue;
            }
        };

        match cmd {
            Command::License => println!("{}", command::licenses()),
            Command::Attach(target) => session::attach(&target),
            Command::Help => println!("{}", command::help()),
            Command::Quit => break,
        }
    }
    Ok(())
}
