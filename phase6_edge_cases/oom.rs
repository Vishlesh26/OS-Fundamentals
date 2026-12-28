//! Phase 6 - Out of memory (OOM): the kernel kills a process that exceeds its limit
//!
//! Run in a memory-limited container (see oom.Dockerfile for all commands):
//!   docker build -f phase6_edge_cases/oom.Dockerfile -t oom-experiment .
//!   docker run --name oom-test --memory=200m --memory-swap=200m oom-experiment
//!
//! IDEA
//!   Allocate 10 MiB per second, up to 500 MiB, inside a container limited to 200 MiB.
//!
//! WHAT TO LOOK FOR
//!   - Output stops near 190-200 MiB: the process never prints "Allocation completed".
//!   - Exit code 137 = 128 + 9: it was killed with SIGKILL, which cannot be caught.
//!   - `docker inspect` shows OOMKilled=true; the kernel log says
//!     "Memory cgroup out of memory: Killed process ...".
//!
//! WHY
//!   The container is a memory CGROUP with a hard limit. With no swap allowed, the
//!   kernel cannot free memory, so its OOM killer picks a process in that cgroup and kills it.
//!   vec![1u8; ...] writes every page, so all of it really counts as used RAM
//!   (vec![0u8; ...] would get lazy zero pages - see demand paging, experiment 10).

use std::process;
use std::thread;
use std::time::Duration;

fn main() {
    println!("PID: {}", process::id());

    let mut allocations = Vec::new();

    for i in 1..=50 {
        let data = vec![1u8; 10 * 1024 * 1024];

        allocations.push(data);

        println!("Allocated: {} MiB", i * 10);

        thread::sleep(Duration::from_secs(1));
    }

    println!("Allocation completed");

    thread::sleep(Duration::from_secs(30));
}