# Phase 5 — I/O, Kernel and System Calls

| # | Experiment | Run | Output |
|---|---|---|---|
| 14a | [1,000 connections with OS threads](01_threads_1000_connections.rs) | `cargo run --release --bin p5-01-threads-1000` | [output](../outputs/p5-01-threads-1000.txt) |
| 14b | [Same 1,000 connections with Tokio tasks](02_tokio_1000_connections.rs) | `cargo run --release --bin p5-02-tokio-1000` | [output](../outputs/p5-02-tokio-1000.txt) |
| 15 | [System calls, page cache, buffered vs fsync writes](03_file_io.rs) | `cargo run --release --bin p5-03-file-io` | [output](../outputs/p5-03-file-io.txt) |

Concepts: blocking I/O, async execution, runtime scheduling, resource efficiency,
system calls, kernel mode, page cache, durability.

See the system calls of experiment 15 (needs `sudo apt install strace`):

```bash
cargo build --release --bin p5-03-file-io
strace -c ${CARGO_TARGET_DIR:-target}/release/p5-03-file-io            # count of each syscall
strace -o trace.txt -e trace=openat,read,write,fsync,close ${CARGO_TARGET_DIR:-target}/release/p5-03-file-io
head -50 trace.txt                                                    # individual calls
```
