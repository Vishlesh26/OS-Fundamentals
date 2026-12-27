# Phase 1 — Processes, Threads and Scheduling

| # | Experiment | Run | Output |
|---|---|---|---|
| 1 | [Two processes modify identical variables](01_process_isolation.rs) | `cargo run --release --bin p1-01-isolation` | [output](../outputs/p1-01-isolation.txt) |
| 2 | [Two threads modify a shared variable safely](02_shared_thread_variable.rs) | `cargo run --release --bin p1-02-shared-thread` | [output](../outputs/p1-02-shared-thread.txt) |
| 3 | [Creation time: 100 processes vs 100 threads](03_creation_time.rs) | `cargo run --release --bin p1-03-creation-time` | [output](../outputs/p1-03-creation-time.txt) |
| 4 | [8 CPU-heavy threads on one core, then eight](04_one_core_vs_many.rs) | `cargo run --release --bin p1-04-one-vs-many-cores` | [output](../outputs/p1-04-one-vs-many-cores.txt) |
| 5 | [All cores busy + another CPU-hungry process](05_cpu_contention.rs) | `cargo run --release --bin p1-05-cpu-contention` | [output](../outputs/p1-05-cpu-contention.txt) |

Concepts: process isolation, virtual address space, shared memory between threads,
creation overhead, concurrency vs parallelism, CPU affinity, preemption, ready queue,
context switching.

Watch live in a second terminal: `htop` (experiments 4 and 5), `ps -ef --forest` (1).
