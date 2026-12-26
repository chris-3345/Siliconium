mod command;
mod process;
mod session;

use crate::{command::Command, session::Session};

use anyhow;
use rustyline::{DefaultEditor, error::ReadlineError};

fn main() -> anyhow::Result<()> {
    let mut editor = DefaultEditor::new()?;
    let mut session = Session::new();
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
            Command::Read(addr) => match session.read(addr) {
                Ok(r) => println!("{r}"),
                Err(e) => eprintln!("Couldn't read. Error: {e}"),
            },
            Command::Attach(target) => {
                if let Err(e) = session.attach(&target) {
                    eprintln!("Couldn't attach! Error: {e}");
                }
            }
            Command::Set { addr, val } => match session.set(addr, val) {
                Ok(w) => println!("Set {addr:#x} to {val} (in memory: {w})"),
                Err(e) => eprintln!("Error: {e:#}"),
            },
            Command::Help => println!("{}", command::help()),
            Command::Quit => break,
        }
    }
    Ok(())
}
