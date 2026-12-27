//! Phase 1 - Experiment 3: Creation time of 100 processes vs 100 threads
//!
//! Run inside WSL:   cargo run --release --bin p1-03-creation-time
//! (use --release for any timing experiment)
//!
//! IDEA
//!   Create 100 processes (fork) and 100 threads (thread::spawn). Each one does nothing
//!   and ends at once. We time "create + wait until it is gone" for both.
//!
//! WHAT TO LOOK FOR
//!   1. Round 1: for a tiny parent process, fork is already cheap. Threads are cheaper or
//!      about the same; the exact gap depends on your machine.
//!   2. Round 2: once the parent uses 1 GiB, fork becomes MUCH slower (often 50-100x a
//!      thread), while thread creation does not change at all.
//!
//! WHY
//!   A new process needs its own address space: the kernel copies the parent's page tables,
//!   file descriptor table and more. The more memory the parent uses, the more page tables
//!   there are to copy.
//!   A new thread shares everything with its process. It only needs a stack and a kernel
//!   task entry.

use os_common::{reserve_memory, wait_child};
use std::process;
use std::thread;
use std::time::{Duration, Instant};

const COUNT: usize = 100;

fn create_processes() -> Duration {
    let start = Instant::now();
    let mut children = Vec::new();

    for _ in 0..COUNT {
        let pid = unsafe { libc::fork() };
        if pid == -1 {
            panic!("fork failed");
        }
        if pid == 0 {
            process::exit(0); // child: do nothing, exit immediately
        }
        children.push(pid); // parent: remember the child
    }

    for pid in children {
        wait_child(pid); // wait until each child is completely gone
    }
    start.elapsed()
}

fn create_threads() -> Duration {
    let start = Instant::now();
    let mut handles = Vec::new();

    for _ in 0..COUNT {
        handles.push(thread::spawn(|| {
            // do nothing, return immediately
        }));
    }

    for handle in handles {
        handle.join().unwrap(); // wait until each thread is gone
    }
    start.elapsed()
}

fn compare(title: &str) {
    let processes = create_processes();
    let threads = create_threads();
    println!("{title}");
    println!("  {COUNT} processes: {:>10.2?}  ({:>6.1} us each)", processes, processes.as_secs_f64() * 1e6 / COUNT as f64);
    println!("  {COUNT} threads  : {:>10.2?}  ({:>6.1} us each)", threads, threads.as_secs_f64() * 1e6 / COUNT as f64);
    println!("  -> a process costs about {:.1}x a thread\n", processes.as_secs_f64() / threads.as_secs_f64());
}

fn main() {
    // Warm-up: the very first fork/spawn pays one-time costs (loading code, setting up
    // the allocator), so we do one silent round first and ignore it.
    create_processes();
    create_threads();

    compare("Round 1: small parent process");

    // Make the parent "heavy": 1 GiB of memory, every page written so it is really in RAM.
    let big = reserve_memory(1024 * 1024 * 1024, false);
    big.fill(1);
    compare("Round 2: parent now uses 1 GiB of RAM");
}
