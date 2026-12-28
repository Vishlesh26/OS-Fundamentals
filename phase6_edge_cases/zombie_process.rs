//! Phase 6 - Zombie process: a child that has exited but was not reaped yet
//!
//! Run inside WSL:   cargo run --bin p6-01-zombie
//! Watch it from a second WSL terminal (during the 60 s wait):
//!   ps -o pid,ppid,stat,cmd -C sleep
//!
//! IDEA
//!   The parent starts `sleep 2`, then sleeps 60 s WITHOUT calling wait().
//!
//! WHAT TO LOOK FOR
//!   t = 0-2 s  : child running            -> STAT S
//!   t = 2-60 s : child finished, not reaped -> STAT Z, shown as "[sleep] <defunct>"
//!   t = 60 s   : parent calls wait()       -> the zombie disappears
//!
//! WHY
//!   When a process exits, the kernel frees its memory but keeps a small entry in the
//!   process table (PID + exit status) until the parent collects it with wait().
//!   That leftover entry is the zombie.
//!
//! TRY
//!   kill -9 <child pid>  -> nothing happens: a zombie is already dead
//!   kill -9 <parent pid> -> the zombie is adopted by init (PID 1, or a "subreaper"
//!                           such as WSL's /init), which reaps it at once

use std::process::{self, Command};
use std::thread;
use std::time::Duration;

fn main() {
    println!("Parent PID: {}", process::id());

    let mut child = Command::new("sleep")
        .arg("2")
        .spawn()
        .expect("Failed to create child");

    println!("Child PID: {}", child.id());

    println!("Parent will wait for 60 seconds");

    thread::sleep(Duration::from_secs(60));

    println!("Collecting child exit status");

    let status = child.wait().unwrap();

    println!("Child exit status: {}", status);

    thread::sleep(Duration::from_secs(30));
}
