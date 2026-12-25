// This is a demo program for siliconium to attach to

use std::process;

fn main() {
    let pid = process::id();
    let mut num = Box::new(100_i32);
    let mut input = String::new();

    let pointer: *mut i32 = &raw mut *num;
    loop {
        // SAFETY: `pointer` came from `num`, a Box that stays alive for the whole loop,
        // so it's aligned and points to an initialized i32. Nothing else in this program
        // accesses it.
        let current = unsafe { pointer.read_volatile() };
        println!(
            "PID: {pid}, value: {current}, addr: {:p} (enter to increment; ctrl + c to quit)",
            pointer
        );
        std::io::stdin()
            .read_line(&mut input)
            .expect("Failed to read from stdin");

        // SAFETY: Same as the above
        let current = unsafe { pointer.read_volatile() };

        // SAFETY: same as the read above. `num` is also `mut`, so writing is allowed.
        unsafe { pointer.write_volatile(current + 1) };

        input = String::new();
    }
}
