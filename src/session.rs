use crate::command::AttachTarget;
use crate::process;

use anyhow::Context;

pub struct Session {
    process: Option<process::Process>,
}

impl Session {
    pub fn new() -> Session {
        Session { process: None }
    }

    pub fn attach(&mut self, target: &AttachTarget) -> anyhow::Result<()> {
        match target {
            AttachTarget::Pid(p) => {
                if *p == std::process::id() {
                    anyhow::bail!("Cannot target this instance of Siliconium");
                }

                let proc = process::open(*p)?;
                self.process = Some(proc);
                println!("Attached to PID: {p}");
                Ok(())
            }

            AttachTarget::Name(n) => {
                let pids = process::find_by_name(n)?;

                match pids.as_slice() {
                    [] => anyhow::bail!("No matches for name {n}"),
                    // This recursion is OK because it can only go one layer deep (giving it a PID and not a name)
                    [single] => self.attach(&AttachTarget::Pid(*single)),
                    multiple => anyhow::bail!(
                        "Many PIDs found for {n}! Found these (pick one and rerun): {multiple:?}"
                    ),
                }
            }
        }
    }

    pub fn read(&self, addr: usize) -> anyhow::Result<i32> {
        let Some(proc) = &self.process else {
            anyhow::bail!("not attached to a process");
        };

        proc.read_i32(addr)
    }

    pub fn set(&self, addr: usize, val: i32) -> anyhow::Result<i32> {
        let Some(proc) = &self.process else {
            anyhow::bail!("not attached to a process");
        };

        proc.write_i32(addr, val).context(format!(
            "couldn't write value {val} to process at address {addr:#x}",
        ))?;

        proc.read_i32(addr)
            .context("wrote value, but couldn't read it")
    }
}
