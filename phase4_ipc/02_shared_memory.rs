//! Phase 4 - Experiment 2: Two processes talk through shared memory
//!
//! Run inside WSL:   cargo run --release --bin p4-02-shared-memory
//!
//! IDEA
//!   Before fork we create:
//!     - a NORMAL variable                        (private: copied on write after fork)
//!     - a SHARED memory region with mmap(MAP_SHARED) (the same physical page for both)
//!   The child writes 99 into both. Then both processes add 1 to a shared counter
//!   1,000,000 times each, at the same time.
//!
//! WHAT TO LOOK FOR
//!   - The parent still sees 0 in the normal variable (experiment 1 again),
//!     but sees 99 in the shared memory.
//!   - The shared counter ends at exactly 2,000,000: both processes changed the SAME memory.
//!
//! PIPE vs SHARED MEMORY
//!   Pipe: every byte is copied through the kernel (a system call per read and write).
//!   Shared memory: after setup the kernel is not involved at all. Processes read and
//!   write the same RAM directly, which is very fast. The catch is that YOU must
//!   synchronise them (we use atomic operations here, like Phase 2).

use os_common::{reserve_memory, wait_child};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

const ADDS: u64 = 1_000_000;

/// The layout of our shared memory region.
#[repr(C)]
struct SharedData {
    value: AtomicU64,
    counter: AtomicU64,
}

fn main() {
    // A page of shared memory. mmap gives zeroed memory, so both atomics start at 0.
    let memory = reserve_memory(std::mem::size_of::<SharedData>(), true);
    let shared: &SharedData = unsafe { &*(memory.as_mut_ptr() as *const SharedData) };

    let mut normal_value: u64 = 0;

    println!("[parent pid {}] before fork: normal_value = {normal_value}, shared.value = {}", process::id(), shared.value.load(Ordering::SeqCst));
    println!("    normal_value at {:p}, shared memory at {:p}\n", &normal_value, shared);

    let pid = unsafe { libc::fork() };

    if pid == 0 {
        // ===== CHILD =====
        normal_value = 99;
        shared.value.store(99, Ordering::SeqCst);
        println!("[child  pid {}] wrote 99 into both: normal_value = {normal_value}, shared.value = {}", process::id(), shared.value.load(Ordering::SeqCst));

        for _ in 0..ADDS {
            shared.counter.fetch_add(1, Ordering::SeqCst);
        }
        println!("[child  pid {}] finished adding {ADDS} to the shared counter", process::id());
        process::exit(0);
    }

    // ===== PARENT: add to the counter at the same time as the child =====
    for _ in 0..ADDS {
        shared.counter.fetch_add(1, Ordering::SeqCst);
    }
    println!("[parent pid {}] finished adding {ADDS} to the shared counter", process::id());

    wait_child(pid);

    println!("\n[parent] after the child finished:");
    println!("    normal_value   = {normal_value:>9}   <- private copy, child's write not visible");
    println!("    shared.value   = {:>9}   <- shared page, child's write IS visible", shared.value.load(Ordering::SeqCst));
    println!("    shared.counter = {:>9}   (expected {})", shared.counter.load(Ordering::SeqCst), 2 * ADDS);
}
