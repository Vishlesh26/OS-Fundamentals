# Phase 4 — Interprocess Communication

| # | Experiment | Run | Output |
|---|---|---|---|
| 12 | [Two processes talk through a pipe](01_pipe.rs) | `cargo run --release --bin p4-01-pipe` | [output](../outputs/p4-01-pipe.txt) |
| 13 | [Two processes share memory](02_shared_memory.rs) | `cargo run --release --bin p4-02-shared-memory` | [output](../outputs/p4-02-shared-memory.txt) |

Concepts: kernel-mediated message passing, blocking reads, end-of-file, shared physical
pages, direct memory access between processes.
