//! Phase 6 - Interrupted file write: what survives when a process is killed mid-write?
//!
//! Run inside WSL:   cargo run --bin p6-04-interrupted-write
//!
//! HOW TO TEST
//!   1. Start the program. It writes one record per second to data.txt.
//!   2. After a few records, kill it from a second WSL terminal:
//!        kill -9 <PID>        (SIGKILL: no clean-up at all, like a crash)
//!      or press Ctrl+C in its own terminal (SIGINT).
//!   3. Look at the file:
//!        cat data.txt
//!
//! WHAT TO LOOK FOR
//!   Every record printed as "Written record: N" is in data.txt, even after kill -9.
//!
//! WHY
//!   write_all() makes a write() system call that copies the bytes into the kernel's
//!   page cache. From then on the data belongs to the KERNEL, not to our process.
//!   Killing the process cannot take it back, and the kernel writes it to disk later.
//!   What WOULD lose data:
//!     - a power cut or kernel crash before the kernel writes the page cache to disk
//!       (only fsync() protects against that, see phase 5 experiment 15)
//!     - data still sitting in a user-space buffer such as BufWriter, which never
//!       reached write() at all (try it: wrap the file in BufWriter::new(...) and kill it)

use std::fs::File;
use std::io::Write;
use std::process;
use std::thread;
use std::time::Duration;

fn main() {
    println!("PID: {}", process::id());

    let mut file = File::create("data.txt").unwrap();

    for i in 1..=100 {
        let data = format!("Record number: {}\n", i);

        file.write_all(data.as_bytes()).unwrap(); // one write() system call per record

        println!("Written record: {}", i);

        thread::sleep(Duration::from_secs(1));
    }

    println!("File writing completed");
}
