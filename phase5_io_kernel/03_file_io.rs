//! Phase 5 - Experiment 15: System calls, the page cache, and buffered vs synced writes
//!
//! Run inside WSL:   cargo run --release --bin p5-03-file-io
//!
//! To SEE the system calls (part A), install strace (`sudo apt install strace`), then:
//!   cargo build --release --bin p5-03-file-io
//!   strace -c ${CARGO_TARGET_DIR:-target}/release/p5-03-file-io
//!       -> a table counting every system call the program made
//!   strace -o trace.txt -e trace=openat,read,write,fsync,close ${CARGO_TARGET_DIR:-target}/release/p5-03-file-io
//!   head -50 trace.txt
//!       -> each call with its arguments. Our "PART A" prints show up as write(1, ...) too.
//!
//! PART A - system calls and kernel mode
//!   A program cannot touch files, the screen or the network itself. It asks the kernel
//!   with a SYSTEM CALL (openat, read, write, close...). The CPU switches to KERNEL MODE,
//!   the kernel does the work, then switches back to USER MODE.
//!   We send the same 1,000,000 bytes to /dev/null twice:
//!     (1) one write() system call per byte  -> 1,000,000 trips into the kernel
//!     (2) through a BufWriter               -> only ~120 write() calls of 8 KB
//!   and compare the CPU time spent in kernel mode. Fewer system calls = far less kernel time.
//!
//! PART B - the page cache (repeated reads)
//!   Linux keeps recently used file data in spare RAM, the PAGE CACHE. We write a 256 MB
//!   file, evict it from the cache, then read it 3 times. The first read comes from the disk
//!   and is slow. Later reads come from RAM and are much faster. "Cached" in /proc/meminfo
//!   grows by about the file size.
//!   (On WSL2 the "disk" is a virtual disk file that Windows may also cache, so the first
//!   read can be faster than on a real Linux machine.)
//!
//! PART C - buffered vs unbuffered vs synchronised writes
//!   unbuffered : one write() system call per line    -> many kernel entries, slowish
//!   BufWriter  : collects 8 KB in user memory first  -> few system calls, fastest
//!   + fsync    : forces each line onto the disk      -> slowest, but DURABLE
//!   write() only copies data into the page cache. If the power fails before the kernel
//!   writes it to disk, the data is lost. fsync waits until the disk has it.

use os_common::{cpu_times, lab_file, meminfo_kb};
use std::fs::{self, File};
use std::io::{BufWriter, Read, Write};
use std::os::fd::AsRawFd;
use std::time::{Duration, Instant};

fn part_a_system_calls() {
    println!("=== PART A: system calls and kernel mode (1,000,000 bytes to /dev/null) ===");
    const BYTES: usize = 1_000_000;

    // (1) one system call per byte
    let mut dev_null = File::create("/dev/null").unwrap();
    let (user0, kernel0) = cpu_times();
    let start = Instant::now();
    for _ in 0..BYTES {
        dev_null.write_all(b"x").unwrap(); // each call = one trip into the kernel
    }
    let one_by_one = start.elapsed();
    let (user1, kernel1) = cpu_times();

    // (2) same bytes, collected in an 8 KB buffer first
    let mut buffered = BufWriter::new(File::create("/dev/null").unwrap());
    let start = Instant::now();
    for _ in 0..BYTES {
        buffered.write_all(b"x").unwrap(); // usually just copies into the buffer, no system call
    }
    buffered.flush().unwrap();
    let in_buffer = start.elapsed();
    let (user2, kernel2) = cpu_times();

    println!("  {:<28} {:>10} {:>14} {:>16}", "method", "time", "user-mode CPU", "kernel-mode CPU");
    println!("  {:<28} {:>10.2?} {:>14.2?} {:>16.2?}", "1,000,000 write() calls", one_by_one, user1 - user0, kernel1 - kernel0);
    println!("  {:<28} {:>10.2?} {:>14.2?} {:>16.2?}", "BufWriter (~120 calls)", in_buffer, user2 - user1, kernel2 - kernel1);
    println!();
}

fn read_whole_file(path: &std::path::Path) -> Duration {
    let start = Instant::now();
    let mut file = File::open(path).unwrap();
    let mut buffer = vec![0u8; 1024 * 1024];
    while file.read(&mut buffer).unwrap() > 0 {}
    start.elapsed()
}

fn part_b_page_cache() {
    println!("=== PART B: page cache (reading the same 256 MB file 3 times) ===");
    let path = lab_file("os_lab_page_cache.bin");
    let size_mb = 256;

    // Write the file and make sure it is on disk.
    let mut file = File::create(&path).unwrap();
    let chunk = vec![42u8; 1024 * 1024];
    for _ in 0..size_mb {
        file.write_all(&chunk).unwrap();
    }
    file.sync_all().unwrap();
    // Ask the kernel to drop this file from the page cache, so the next read is "cold".
    unsafe { libc::posix_fadvise(file.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED) };
    drop(file);

    for round in 1..=3 {
        let cached_before = meminfo_kb("Cached") / 1024;
        let took = read_whole_file(&path);
        let cached_after = meminfo_kb("Cached") / 1024;
        println!(
            "  read {round}: {took:>9.2?}  ({:>6.0} MB/s)   page cache grew by {:>4} MB",
            size_mb as f64 / took.as_secs_f64(),
            cached_after as i64 - cached_before as i64
        );
    }
    fs::remove_file(&path).unwrap();
    println!();
}

fn part_c_writes() {
    println!("=== PART C: unbuffered vs buffered vs synchronised writes ===");
    let path = lab_file("os_lab_writes.txt");
    let line = b"2026-12-27 12:00:00 INFO order 12345 processed\n";
    let lines = 20_000;
    let synced_lines = 200; // fsync is slow, so we do fewer

    // 1. unbuffered: one system call per line
    let mut file = File::create(&path).unwrap();
    let start = Instant::now();
    for _ in 0..lines {
        file.write_all(line).unwrap();
    }
    let unbuffered = start.elapsed();

    // 2. buffered: BufWriter gathers lines in memory, writes 8 KB at a time
    let mut file = BufWriter::new(File::create(&path).unwrap());
    let start = Instant::now();
    for _ in 0..lines {
        file.write_all(line).unwrap();
    }
    file.flush().unwrap();
    let buffered = start.elapsed();

    // 3. synchronised: write + fsync after every line
    let mut file = File::create(&path).unwrap();
    let start = Instant::now();
    for _ in 0..synced_lines {
        file.write_all(line).unwrap();
        file.sync_data().unwrap(); // wait until the disk really has it
    }
    let synced = start.elapsed();

    let per_line = |total: Duration, n: usize| total.as_secs_f64() * 1e6 / n as f64;
    println!("  {:<24} {:>7} {:>11} {:>14}   {}", "method", "lines", "total", "per line", "survives power loss?");
    println!("  {:<24} {:>7} {:>11.2?} {:>11.2} us   no (until flushed by kernel)", "unbuffered write()", lines, unbuffered, per_line(unbuffered, lines));
    println!("  {:<24} {:>7} {:>11.2?} {:>11.2} us   no (until flushed by kernel)", "BufWriter", lines, buffered, per_line(buffered, lines));
    println!("  {:<24} {:>7} {:>11.2?} {:>11.2} us   yes", "write + fsync each line", synced_lines, synced, per_line(synced, synced_lines));

    fs::remove_file(&path).unwrap();
}

fn main() {
    part_a_system_calls();
    part_b_page_cache();
    part_c_writes();
}
