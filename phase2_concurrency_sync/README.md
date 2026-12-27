# Phase 2 — Concurrency and Synchronization

| # | Experiment | Run | Output |
|---|---|---|---|
| 6 | [Race condition, then fix with a mutex](01_race_condition.rs) | `cargo run --release --bin p2-01-race-condition` | [output](../outputs/p2-01-race-condition.txt) |
| 7 | [Deadlock, then fix with lock ordering](02_deadlock.rs) | `cargo run --release --bin p2-02-deadlock` | [output](../outputs/p2-02-deadlock.txt) |
| 8 | [Producer-consumer with a bounded queue](03_producer_consumer.rs) | `cargo run --release --bin p2-03-producer-consumer` | [output](../outputs/p2-03-producer-consumer.txt) |

Concepts: race conditions, critical sections, mutexes, circular waiting, lock ordering,
condition variables, blocking, backpressure.
