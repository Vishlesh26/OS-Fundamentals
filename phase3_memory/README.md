# Phase 3 — Memory Management

| # | Experiment | Run | Output |
|---|---|---|---|
| 9 | [Stack and heap addresses](01_stack_vs_heap.rs) | `cargo run --release --bin p3-01-stack-heap` | [output](../outputs/p3-01-stack-heap.txt) |
| 10 | [Reserve virtual memory, touch pages gradually](02_demand_paging.rs) | `cargo run --release --bin p3-02-demand-paging` | [output](../outputs/p3-02-demand-paging.txt) |
| 11 | [fork() and copy-on-write](03_copy_on_write.rs) | `cargo run --release --bin p3-03-copy-on-write` | [output](../outputs/p3-03-copy-on-write.txt) |

Concepts: stack frames, heap allocation, memory regions (`/proc/self/maps`), virtual vs
physical memory, lazy allocation, demand paging, page faults, copy-on-write.
