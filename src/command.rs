// "command arg arg"

use rustyline::At;

const CREDITS: &str = include_str!("../CREDITS.txt");

pub enum Command {
    License,
    Attach(AttachTarget),
    Help,
    Quit,
}

pub enum AttachTarget {
    Pid(u32),
    Name(String),
}

pub fn parse(line: &str) -> anyhow::Result<Command> {
    let mut parts = line.split_whitespace();

    match parts.next() {
        Some("licenses") => Ok(Command::License),
        Some("help") => Ok(Command::Help),
        Some("quit") => Ok(Command::Quit),
        Some("attach") => {
            let next = match parts.next() {
                Some(w) => w,
                None => anyhow::bail!("attach needs an arg (pid or executable name)"),
            };

            let process = match next.parse::<u32>() {
                Ok(p) => AttachTarget::Pid(p),
                Err(_) => AttachTarget::Name((next.to_string())),
            };

            Ok(Command::Attach(process))
        }

        Some(u) => anyhow::bail!("no such command: {u}"),
        None => anyhow::bail!("no command"), // main should already cover this
    }
}

pub fn licenses() -> &'static str {
    CREDITS
}

pub fn help() -> &'static str {
    "
    *imagine there's a snazzy banner here*

    Commands:
      attach <name or pid>   Attach to a running process
      licenses               Show license info and credits
      help                   Show this help
      quit                   Exit siliconium

    Examples:
      attach target.exe
      attach 1234
    "
}
