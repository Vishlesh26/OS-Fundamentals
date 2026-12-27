//! Phase 3 - Experiment 3: fork() and copy-on-write
//!
//! Run inside WSL:   cargo run --release --bin p3-03-copy-on-write
//!
//! IDEA
//!   The parent fills 256 MiB with the value 7. Then it forks.
//!   Does fork copy all 256 MiB? Let's measure inside the child:
//!     Shared_Dirty  = RAM pages this process still SHARES with another process
//!     Private_Dirty = RAM pages that belong only to this process
//!     page faults   = how often the kernel had to step in
//!
//! WHAT TO LOOK FOR
//!   1. Right after fork the child's 256 MB is almost all SHARED, so nothing was copied.
//!      fork only copied the page tables, so both processes point at the same RAM pages,
//!      now marked read-only.
//!   2. The child writes to half of the memory: about 32768 page faults (one per 4 KiB page),
//!      and ~128 MB moves from Shared to Private. On each first write the kernel
//!      COPIES that one page and gives the child its own copy. This is COPY-ON-WRITE.
//!   3. Writing the same half again: ~0 faults and much faster, since the copies exist now.
//!   4. The parent still sees 7: the child's writes went to its own copies (isolation).

use os_common::{minor_page_faults, page_size, reserve_memory, smaps_kb, wait_child};
use std::process;
use std::time::Instant;

const SIZE: usize = 256 * 1024 * 1024; // 256 MiB

fn report(who: &str, step: &str) {
    println!(
        "[{who}] {step:<36} Shared_Dirty {:>4} MB   Private_Dirty {:>4} MB",
        smaps_kb("Shared_Dirty") / 1024,
        smaps_kb("Private_Dirty") / 1024
    );
}

/// Write one byte into each page of `memory`. Returns (page faults caused, time taken).
fn write_pages(memory: &mut [u8], value: u8) -> (i64, std::time::Duration) {
    let page = page_size();
    let faults_before = minor_page_faults();
    let start = Instant::now();
    for offset in (0..memory.len()).step_by(page) {
        memory[offset] = value;
    }
    (minor_page_faults() - faults_before, start.elapsed())
}

fn main() {
    let memory = reserve_memory(SIZE, false);
    memory.fill(7); // really put all 256 MiB into RAM
    report("parent", "filled 256 MiB with 7, before fork");
    println!();

    let pid = unsafe { libc::fork() };

    if pid == 0 {
        // ===== CHILD =====
        report("child ", "right after fork");

        let half = SIZE / 2;
        let (faults, took) = write_pages(&mut memory[..half], 9);
        report("child ", "after writing to the first half");
        println!("          first write : {faults:>6} page faults, {took:.2?}  <- pages being copied");

        let (faults, took) = write_pages(&mut memory[..half], 10);
        println!("          second write: {faults:>6} page faults, {took:.2?}  <- copies already exist");

        println!("[child ] memory[0] = {}", memory[0]);
        process::exit(0);
    }

    // ===== PARENT =====
    wait_child(pid);
    println!("\n[parent] after the child finished: memory[0] = {} (still 7: the child changed only its own copy)", memory[0]);
}
