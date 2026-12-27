//! Phase 1 - Experiment 1: Process isolation
//!
//! Run inside WSL:   cargo run --bin p1-01-isolation
//!
//! IDEA
//!   The parent creates two variables, then creates two child processes with fork().
//!   Each child changes the SAME variables to its own values.
//!   Question: does the parent, or the other child, see those changes?
//!
//! WHAT TO LOOK FOR
//!   1. Every process prints the SAME addresses for the variables...
//!   2. ...but each process sees DIFFERENT values at those addresses.
//!   3. Child 2 still sees the original values even after child 1 changed its copy.
//!   4. The parent's values never change.
//!
//! WHY
//!   Each process has its own private *virtual address space*. An address such as
//!   0x7ffc12345678 only means something inside one process. The OS maps it to
//!   different physical RAM for each process, so they cannot touch each other's memory.

use std::process;
use std::thread;
use std::time::Duration;

fn main() {
    // Two variables: `number` lives on the stack, the contents of `scores` live on the heap.
    let mut number: i32 = 10;
    let mut scores: Vec<i32> = vec![1, 2, 3];

    println!("[parent  pid {}] number = {number}, scores = {scores:?}", process::id());
    println!("    address of number = {:p}, address of scores data = {:p}\n", &number, scores.as_ptr());

    for child_id in 1..=2 {
        // fork() makes a copy of this whole running process.
        // It returns TWICE:  0 inside the new child,  the child's PID inside the parent.
        let pid = unsafe { libc::fork() };

        if pid == 0 {
            // ===== Only the CHILD runs this block =====

            // Child 2 waits a little, so child 1 has definitely changed ITS values already.
            if child_id == 2 {
                thread::sleep(Duration::from_millis(200));
            }

            println!("[child {child_id} pid {}] sees before change: number = {number}, scores = {scores:?}", process::id());

            // Change the variables (child 1 writes 1001, child 2 writes 1002).
            number = 1000 + child_id;
            scores[0] = 1000 + child_id;

            println!("[child {child_id} pid {}] after change:       number = {number}, scores = {scores:?}", process::id());
            println!("    address of number = {:p}, address of scores data = {:p}\n", &number, scores.as_ptr());

            // The child MUST stop here. Otherwise it would continue the `for` loop
            // and create children of its own!
            process::exit(0);
        }

        // ===== Only the PARENT gets here =====
        println!("[parent] created child {child_id} with pid {pid}");
    }

    // Wait until both children have finished (each wait() waits for one child).
    for _ in 0..2 {
        unsafe { libc::wait(std::ptr::null_mut()) };
    }

    println!("\n[parent  pid {}] after both children finished: number = {number}, scores = {scores:?}", process::id());
    println!("    address of number = {:p}, address of scores data = {:p}", &number, scores.as_ptr());
    println!("\n-> Same addresses in all 3 processes, but each one has its own private copy.");
}
