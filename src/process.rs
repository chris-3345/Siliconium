use windows::{
    self,
    Win32::{
        Foundation::{CloseHandle, HANDLE},
        System::{
            Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory},
            Memory::{MEMORY_BASIC_INFORMATION, VirtualQueryEx},
            Threading::{
                OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION, PROCESS_VM_READ,
                PROCESS_VM_WRITE,
            },
        },
    },
};

use sysinfo;

use std::os::raw::c_void;

pub struct Process {
    handle: HANDLE,
    pid: u32,
}

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: handle came from a successful OpenProcess. It's private and never
        // copied out of this struct, and drop runs once so it's only closed here.
        let _ = unsafe { CloseHandle(self.handle) };
    }
}

impl Process {
    pub fn query(&self, addr: usize) -> Option<MEMORY_BASIC_INFORMATION> {
        let mut buffer = MEMORY_BASIC_INFORMATION::default();
        let pointer: *mut MEMORY_BASIC_INFORMATION = &raw mut buffer;

        // SAFETY: buffer is writable, outlives the call, and is exactly as long as the
        // size we pass. addr is only looked up in the target process, so a bad one
        // makes the call return 0, which we check below.
        let result = unsafe {
            VirtualQueryEx(
                self.handle,
                Some(addr as *const c_void),
                pointer,
                size_of::<MEMORY_BASIC_INFORMATION>(),
            )
        };

        if result == 0 {
            return None;
        }

        Some(buffer)
    }
    pub fn read_i32(&self, addr: usize) -> anyhow::Result<i32> {
        let mut buffer = [0u8; 4];

        // SAFETY: buffer is writable, outlives the call, and is exactly as long as the
        // size we pass. addr is only looked up in the target process, so a bad one
        // comes back as an Err.
        let _ = unsafe {
            ReadProcessMemory(
                self.handle,
                addr as *const c_void,
                buffer.as_mut_ptr().cast::<c_void>(),
                buffer.len(),
                None,
            )
        }?;

        Ok(i32::from_le_bytes(buffer))
    }

    pub fn write_i32(&self, addr: usize, val: i32) -> anyhow::Result<()> {
        let buffer = val.to_le_bytes();

        // SAFETY: buffer is initialized, outlives the call, and is exactly as long as the
        // size we pass. Windows only reads from it. addr is only looked up in the target
        // process, which is never this one, so a bad one can't corrupt our memory.
        let _ = unsafe {
            WriteProcessMemory(
                self.handle,
                addr as *const c_void,
                buffer.as_ptr().cast::<c_void>(),
                buffer.len(),
                None,
            )
        }?;

        Ok(())
    }
}

pub fn open(pid: u32) -> anyhow::Result<Process> {
    let access =
        PROCESS_QUERY_INFORMATION | PROCESS_VM_OPERATION | PROCESS_VM_WRITE | PROCESS_VM_READ;

    // SAFETY: only pass plain values (no pointers), and a bad PID or denied
    // access comes back as an Err.
    let handle = unsafe { OpenProcess(access, false, pid) }?;

    Ok(Process { handle, pid })
}

pub fn find_by_name(name: &str) -> anyhow::Result<Vec<u32>> {
    let mut sys = sysinfo::System::new()?;
    let mut pids: Vec<u32> = Vec::new();

    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    for (pid, proc) in sys.processes() {
        if proc.name().eq_ignore_ascii_case(name) {
            pids.push(pid.as_u32());
        }
    }

    Ok(pids)
}
