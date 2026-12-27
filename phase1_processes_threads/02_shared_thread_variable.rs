//! Phase 1 - Experiment 2: Two threads safely modify a shared variable
//!
//! Run inside WSL:   cargo run --bin p1-02-shared-thread
//!
//! IDEA
//!   This is the opposite of experiment 1. There, two processes each got a private copy.
//!   Here, two threads live inside ONE process and use ONE variable.
//!
//! WHAT TO LOOK FOR
//!   1. Both threads report the SAME pid (same process) but DIFFERENT tids (thread ids).
//!   2. Both threads see the counter at the SAME address, and it really is the same memory:
//!      thread 2 sees the value thread 1 left behind.
//!   3. The final value is exactly 200000, the sum of both threads' work.
//!
//! RUST PIECES USED
//!   Arc<T>   = "atomically reference counted". Lets several threads own the same value.
//!   Mutex<T> = only one thread at a time may hold the lock and touch the value inside.
//!   Without the Mutex, Rust would refuse to compile: it prevents unsafe sharing.

use os_common::gettid;
use std::process;
use std::sync::{Arc, Mutex};
use std::thread;

const ADDS_PER_THREAD: usize = 100_000;

fn main() {
    let counter = Arc::new(Mutex::new(0));

    println!("[main     pid {} tid {}] counter = 0, stored at {:p}", process::id(), gettid(), Arc::as_ptr(&counter));

    let mut handles = Vec::new();

    for id in 1..=2 {
        // Each thread gets its own Arc "handle", but they all point to the SAME counter.
        let counter = Arc::clone(&counter);

        let handle = thread::spawn(move || {
            let start_value = *counter.lock().unwrap();
            println!(
                "[thread {id} pid {} tid {}] counter at {:p}, value when I started = {start_value}",
                process::id(),
                gettid(),
                Arc::as_ptr(&counter)
            );

            for _ in 0..ADDS_PER_THREAD {
                let mut value = counter.lock().unwrap(); // wait for the lock
                *value += 1; // change the shared value
            } // lock is released here, when `value` goes out of scope

            println!("[thread {id}] finished my {ADDS_PER_THREAD} additions");
        });

        handles.push(handle);

        // Let thread 1 finish before thread 2 starts, so thread 2 clearly sees thread 1's work.
        if id == 1 {
            thread::sleep(std::time::Duration::from_millis(100));
        }
    }

    for handle in handles {
        handle.join().unwrap(); // wait for each thread to finish
    }

    println!("\n[main] final counter = {} (expected {})", *counter.lock().unwrap(), 2 * ADDS_PER_THREAD);
    println!("-> One address, one value, seen and changed by every thread in the process.");
}
