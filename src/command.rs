use anyhow::Context;

const CREDITS: &str = include_str!("../CREDITS.txt");

pub enum Command {
    License,
    Attach(AttachTarget),
    Help,
    Quit,
    Read(usize),
    Set { addr: usize, val: i32 },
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
        Some("set") => {
            let Some(address) = parts.next() else {
                anyhow::bail!("set must be called with an address");
            };
            let addr = parse_address(address)?;

            let Some(value) = parts.next() else {
                anyhow::bail!("set must be called with a value");
            };
            let val = value.parse::<i32>()?;

            Ok(Command::Set { addr, val })
        }
        Some("read") => {
            let Some(part) = parts.next() else {
                anyhow::bail!("read must be called with an address");
            };
            let addr = parse_address(part)?;

            Ok(Command::Read(addr))
        }
        Some("attach") => {
            let next = parts.collect::<Vec<_>>().join(" ");

            if next.is_empty() {
                anyhow::bail!("attach must be called with a PID or EXE name");
            }

            let process = match next.parse::<u32>() {
                Ok(p) => AttachTarget::Pid(p),
                Err(_) => AttachTarget::Name(next.to_string()),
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
      read <addr>            Read an i32 from the attached process
      set <addr> <value>     Write an i32 to the attached process
      licenses               Show license info and credits
      help                   Show this help
      quit                   Exit siliconium

    Examples:
      attach target.exe
      attach 1234
      read 0x1f4a2b3c4d0
      set 0x1f4a2b3c4d0 9001
    "
}

fn parse_address(text: &str) -> anyhow::Result<usize> {
    let addr_s = text.strip_prefix("0x").context("Must start with 0x")?;
    let addr = usize::from_str_radix(addr_s, 16)?;

    Ok(addr)
}
