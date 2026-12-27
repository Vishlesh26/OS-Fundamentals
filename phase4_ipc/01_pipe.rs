//! Phase 4 - Experiment 1: Two processes talk through a pipe
//!
//! Run inside WSL:   cargo run --bin p4-01-pipe
//!
//! IDEA
//!   A pipe is a one-way channel managed by the kernel: bytes written into one end
//!   come out of the other end. We create a pipe, then fork.
//!   The parent writes 5 messages, one every 0.5 s. The child reads and prints them.
//!
//! WHAT TO LOOK FOR
//!   - The child prints each message about 0.5 s after the previous one. Its read()
//!     BLOCKS (sleeps) until the parent writes something.
//!   - The processes share no memory (see experiment 1). Every byte goes through the KERNEL:
//!     write() copies it from the parent into a kernel buffer, and read() copies it from
//!     that buffer into the child. That is kernel-mediated message passing.
//!   - When the parent closes its write end, the child's read returns "end of file"
//!     and its loop ends.
//!
//! IMPORTANT DETAIL
//!   After fork BOTH processes hold both ends of the pipe. Each side must close the end
//!   it does not use. If the child kept its own write end open, it would never see
//!   "end of file", because some writer still exists.

use std::io::{BufRead, BufReader, Write};
use std::process;
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    // std::io::pipe() calls the pipe() system call: (read end, write end)
    let (reader, mut writer) = std::io::pipe().expect("could not create pipe");

    let pid = unsafe { libc::fork() };

    if pid == 0 {
        // ===== CHILD: the reader =====
        drop(writer); // close the end we don't use

        let start = Instant::now();
        println!("[child  pid {}] waiting for messages...", process::id());
        for line in BufReader::new(reader).lines() {
            let message = line.unwrap();
            println!("[child  pid {}] at {:>5.2?} received: {message}", process::id(), start.elapsed());
        }
        println!("[child  pid {}] pipe closed by parent (end of file), exiting", process::id());
        process::exit(0);
    }

    // ===== PARENT: the writer =====
    drop(reader); // close the end we don't use

    for i in 1..=5 {
        let message = format!("message {i} from parent pid {}\n", process::id());
        print!("[parent pid {}] sending:  {message}", process::id());
        writer.write_all(message.as_bytes()).unwrap(); // one write() system call
        thread::sleep(Duration::from_millis(500));
    }

    drop(writer); // close the write end -> child sees end of file
    os_common::wait_child(pid);
    println!("[parent] child finished");
}
