//! Phase 6 - Orphan process: the parent exits while its child keeps running
//!
//! Run inside WSL:   cargo run --bin p6-02-orphan
//! Watch it from a second WSL terminal:
//!   ps -o pid,ppid,stat,cmd -C sleep
//!
//! IDEA
//!   The parent starts `sleep 120`, waits 20 s, then exits without waiting for the child.
//!
//! WHAT TO LOOK FOR
//!   Before t = 20 s : the child's PPID is our program.
//!   After  t = 20 s : the child is still running, but its PPID has changed to an
//!                     "adopting" process: PID 1 (systemd/init) or a subreaper.
//!
//! WHY
//!   Every process must have a parent. When a parent dies, the kernel re-parents its
//!   children to init (or the nearest "subreaper"). The adopter will wait() for them
//!   when they finish, so orphans never become permanent zombies.

use std::process::{self, Command};
use std::thread;
use std::time::Duration;

fn main() {
    println!("Parent PID: {}", process::id());

    let mut children = Vec::new();

    for i in 0..1 {
        let child = Command::new("sleep")
            .arg("120")
            .spawn()
            .unwrap();

        println!("Child {} PID: {}", i + 1, child.id());

        children.push(child);
    }

    thread::sleep(Duration::from_secs(20));

    println!("Parent terminating");
}