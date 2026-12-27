//! Phase 3 - Experiment 2: Reserve virtual memory, then touch it page by page
//!
//! Run inside WSL:   cargo run --release --bin p3-02-demand-paging
//!
//! IDEA
//!   1. Ask the OS for 512 MiB with mmap(). This only RESERVES address space.
//!   2. Touch (write one byte to) a quarter of the pages at a time.
//!   3. After each step print:
//!        VmSize       = virtual memory reserved by the process
//!        VmRSS        = physical RAM actually used ("resident set size")
//!        page faults  = how many times the kernel had to step in and supply a page
//!
//! WHAT TO LOOK FOR
//!   - After mmap: VmSize jumps by 512 MB, but VmRSS hardly moves.
//!     LAZY ALLOCATION: the OS promised the memory but has not given any RAM yet.
//!   - Each quarter touched: VmRSS grows by ~128 MB, and page faults grow by about the
//!     number of pages touched (one fault per 4 KiB page). This is DEMAND PAGING:
//!     the first access to a page causes a PAGE FAULT, and the kernel then maps a free
//!     physical page into place.
//!   - Touching everything again: almost no new faults, because the pages are already in RAM.
//!   - After munmap: both VmSize and VmRSS drop back.

use os_common::{free_memory, minor_page_faults, page_size, proc_status_kb, reserve_memory};
use std::time::Instant;

const SIZE: usize = 512 * 1024 * 1024; // 512 MiB

fn report(step: &str) {
    println!(
        "{step:<34} VmSize {:>5} MB   VmRSS {:>4} MB   page faults so far {:>7}",
        proc_status_kb("VmSize") / 1024,
        proc_status_kb("VmRSS") / 1024,
        minor_page_faults()
    );
}

fn main() {
    let page = page_size();
    let pages = SIZE / page;
    println!("page size = {page} bytes, so 512 MiB = {pages} pages\n");

    report("start");

    let memory = reserve_memory(SIZE, false);
    report("after reserving 512 MiB (mmap)");
    println!();

    for quarter in 1..=4 {
        let first_page = (quarter - 1) * pages / 4;
        let last_page = quarter * pages / 4;

        let faults_before = minor_page_faults();
        let start = Instant::now();
        for p in first_page..last_page {
            memory[p * page] = 1; // touch ONE byte in each page
        }
        let took = start.elapsed();
        let new_faults = minor_page_faults() - faults_before;

        report(&format!("after touching {}% of the pages", quarter * 25));
        println!(
            "    -> touched {} pages, caused {new_faults} page faults, took {took:.2?}",
            last_page - first_page
        );
    }

    println!();
    let faults_before = minor_page_faults();
    let start = Instant::now();
    for p in 0..pages {
        memory[p * page] = 2; // touch every page a second time
    }
    report("after touching ALL pages again");
    println!(
        "    -> {} new page faults, took {:.2?} (pages were already in RAM)",
        minor_page_faults() - faults_before,
        start.elapsed()
    );

    free_memory(memory);
    report("after giving it back (munmap)");
}
