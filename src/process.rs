use windows::{
    self,
    Win32::{
        Foundation::{CloseHandle, HANDLE},
        System::Threading::{
            OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION, PROCESS_VM_READ,
            PROCESS_VM_WRITE,
        },
    },
};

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

pub fn open(pid: u32) -> anyhow::Result<Process> {
    let access =
        PROCESS_QUERY_INFORMATION | PROCESS_VM_OPERATION | PROCESS_VM_WRITE | PROCESS_VM_READ;

    // SAFETY: only pass plain values (no pointers), and a bad PID or denied
    // access comes back as an Err.
    let handle = unsafe { OpenProcess(access, false, pid) }?;

    Ok(Process { handle, pid })
}
