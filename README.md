# OS-Fundamentals

All the OS fundamental experiments, tested: short, beginner-friendly Rust programs that make
operating-system behaviour **visible**: processes, threads, scheduling, synchronisation,
memory, IPC, I/O and what happens when things go wrong. Each program prints numbers
that prove one concept. Every file starts with a comment explaining the idea and what to look for.

Runs on **Linux** (tested on WSL2 / Ubuntu). The experiments use Linux features:
`fork()`, `/proc`, `sched_setaffinity`, `mmap`, cgroups.

## Setup (once, inside WSL / Linux)

```bash
sudo apt update && sudo apt install -y build-essential htop strace
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
# on WSL: keep build output on the Linux disk, building under /mnt/c is slow
echo 'export CARGO_TARGET_DIR=~/os-target' >> ~/.bashrc && source ~/.bashrc
```

Docker is only needed for the OOM experiment (#18).

## Get the code and run

```bash
git clone https://github.com/Vishlesh26/OS-Fundamentals.git
cd OS-Fundamentals
cargo run --release --bin p1-01-isolation        # one experiment
bash run_all.sh                                  # phases 1-5 + broken pipe, saved to outputs/
bash phase6_edge_cases/record_phase6.sh          # phase 6 scenarios (ps snapshots, kill -9, docker)
```

## Phases 1-5: core experiments

| # | Orig. no. | Experiment | Concept | What the output proves | Code | Output |
|---|---|---|---|---|---|---|
| 1 | 3 | Two processes modify identical variables | Process isolation, virtual address space | All 3 processes print the **same address** for `number`, yet see 10, 1001 and 1002 | [code](phase1_processes_threads/01_process_isolation.rs) | [output](outputs/p1-01-isolation.txt) |
| 2 | 5 | Two threads modify a shared variable safely | Threads share memory (`Arc<Mutex>`) | Same PID, different TIDs, same address; final counter exactly 200000 | [code](phase1_processes_threads/02_shared_thread_variable.rs) | [output](outputs/p1-02-shared-thread.txt) |
| 3 | 6 | Create 100 processes vs 100 threads | Creation overhead | Small parent: process ≈ **3×** a thread. Parent using 1 GiB: process ≈ **76×** a thread | [code](phase1_processes_threads/03_creation_time.rs) | [output](outputs/p1-03-creation-time.txt) |
| 4 | 18 & 19 | 8 CPU-heavy threads on 1 core, then on 8 cores | Concurrency vs parallelism, time-sharing, CPU affinity | One core: all 8 finish **together** at ~1.45 s (time slices). Spread out: ~0.52 s, 2.5× faster (4 physical cores) | [code](phase1_processes_threads/04_one_core_vs_many.rs) | [output](outputs/p1-04-one-vs-many-cores.txt) |
| 5 | 20 | All cores busy, then another CPU-hungry process | Preemption, ready queue, context switching | Work/s drops ~3000 → ~1500 while involuntary context switches/s jump ~100 → ~850 | [code](phase1_processes_threads/05_cpu_contention.rs) | [output](outputs/p1-05-cpu-contention.txt) |
| 6 | 8 & 10 | Race condition, then fix with a mutex | Race condition, critical section | Broken: 10/10 withdrawals approved, "bank created 900 out of nothing". Fixed: 5/10, balance 0 | [code](phase2_concurrency_sync/01_race_condition.rs) | [output](outputs/p2-01-race-condition.txt) |
| 7 | 11 & 12 | Deadlock, then fix it | Circular wait, lock ordering | Opposite lock order: both threads stuck after 2 s. Same order: both finish | [code](phase2_concurrency_sync/02_deadlock.rs) | [output](outputs/p2-02-deadlock.txt) |
| 8 | 16 | Producer-consumer with a bounded queue | Condition variables, blocking, backpressure | `queue FULL -> waiting` (fast producer) and `queue EMPTY -> waiting` (fast consumer) | [code](phase2_concurrency_sync/03_producer_consumer.rs) | [output](outputs/p2-03-producer-consumer.txt) |
| 9 | 25 | Stack and heap addresses | Memory layout, stack frames | `Box`/small `Vec` in `[heap]`, locals in `[stack]`, each recursive call 80 bytes **lower**; code and literals read-only | [code](phase3_memory/01_stack_vs_heap.rs) | [output](outputs/p3-01-stack-heap.txt) |
| 10 | 27 & 28 | Reserve virtual memory, touch pages gradually | Lazy allocation, demand paging, page faults | `mmap` 512 MB: VmSize +512 MB, RAM +0. Each 32768 pages touched = ~32768 page faults and +128 MB RAM | [code](phase3_memory/02_demand_paging.rs) | [output](outputs/p3-02-demand-paging.txt) |
| 11 | 29 | fork() then modify inherited memory | Copy-on-write | After fork: 256 MB **shared**, 0 private. Writing half: 32771 faults, 128 MB becomes private. Parent still sees 7 | [code](phase3_memory/03_copy_on_write.rs) | [output](outputs/p3-03-copy-on-write.txt) |
| 12 | 33 | Two processes talk through a pipe | Kernel-mediated IPC, blocking read | Child receives at 0 s, 0.5 s, 1.0 s… (blocked in `read` meanwhile), then end-of-file | [code](phase4_ipc/01_pipe.rs) | [output](outputs/p4-01-pipe.txt) |
| 13 | 36 | Two processes share memory | Shared physical pages | Normal variable: parent still sees 0. Shared memory: parent sees 99; counter = 2,000,000 | [code](phase4_ipc/02_shared_memory.rs) | [output](outputs/p4-02-shared-memory.txt) |
| 14 | 41 & 42 | 1,000 connections: OS threads vs Tokio tasks | Blocking vs async I/O, runtime scheduling | Both ≈1.1–1.2 s. Threads: **2002 threads**, 8 GB virtual, 21 MB RAM. Tokio: **9 threads**, 0.5 GB virtual, 4 MB RAM | [threads](phase5_io_kernel/01_threads_1000_connections.rs) / [tokio](phase5_io_kernel/02_tokio_1000_connections.rs) | [threads](outputs/p5-01-threads-1000.txt) / [tokio](outputs/p5-02-tokio-1000.txt) |
| 15 | 45–47 | File I/O: syscalls, repeated reads, buffered vs fsync | System calls, kernel mode, page cache, durability | 1M `write()` calls = 70 ms kernel CPU vs 0.6 ms buffered. Cold read 530 MB/s vs cached ~9.7 GB/s. fsync ≈ 2.2 ms per line vs 0.01 µs buffered | [code](phase5_io_kernel/03_file_io.rs) | [output](outputs/p5-03-file-io.txt) |

## Phase 6: edge cases (when things go wrong)

| # | Experiment | Concept | What the output proves | Code | Output |
|---|---|---|---|---|---|
| 16 | Zombie process | Exit status, `wait()`, reaping | Child shows `Z+ [sleep] <defunct>` until the parent calls `wait()`. `kill -9` on the zombie does nothing; killing the parent lets init reap it | [code](phase6_edge_cases/zombie_process.rs) | [output](outputs/p6-01-zombie.txt) |
| 17 | Orphan process | Re-parenting, init / subreaper | After the parent exits, `sleep 120` keeps running and its PPID changes to WSL's `/init` | [code](phase6_edge_cases/orphan_process.rs) | [output](outputs/p6-02-orphan.txt) |
| 18 | Out of memory in a 200 MiB container | cgroups, OOM killer, SIGKILL | Stops at 190 MiB, exit code **137**, `OOMKilled=true`, kernel: `Memory cgroup out of memory: Killed process` | [code](phase6_edge_cases/oom.rs) / [Dockerfile](phase6_edge_cases/oom.Dockerfile) | [output](outputs/p6-03-oom.txt) |
| 19 | Process killed in the middle of writing a file | Page cache ownership | After `kill -9`, all 5 records already written are in `data.txt` | [code](phase6_edge_cases/interrupted_write.rs) | [output](outputs/p6-04-interrupted-write.txt) |
| 20 | Broken pipe: reader exits, reader crashes, writer crashes | EPIPE, SIGPIPE, end-of-file | `Broken pipe (os error 32)`; 50 bytes "sent" OK but never read when the reader crashed; default SIGPIPE kills a writer (signal 13); a crashed writer looks like a normal EOF | [code](phase6_edge_cases/broken_pipe.rs) | [output](outputs/p6-05-broken-pipe.txt) |

## About the recorded outputs

- Recorded natively on WSL2 (Ubuntu, kernel 6.18) on an Intel i7-1185G7 (4 cores / 8 threads).
  Each file's header shows the machine. **Timings will differ on your machine; the patterns should not.**
- `run_all.sh` records phases 1-5 and the broken-pipe experiment.
  `phase6_edge_cases/record_phase6.sh` records the phase 6 scenarios that need a second terminal:
  it takes `ps` snapshots, sends `kill -9` and runs Docker, and writes every command (`$ ...`)
  with its real output.
- Not in the text files: `htop` during experiments 4 and 5, and `strace` for experiment 15
  (commands in its source comments).

## Layout

```
OS-Fundamentals/
├── Cargo.toml            one package for all experiments (bins listed explicitly)
├── common/lib.rs         small shared helpers (read /proc, pin to a core, mmap ...)
├── phase1_processes_threads/   experiments 1-5
├── phase2_concurrency_sync/    experiments 6-8
├── phase3_memory/              experiments 9-11
├── phase4_ipc/                 experiments 12-13
├── phase5_io_kernel/           experiments 14-15
├── phase6_edge_cases/          experiments 16-20 (+ oom.Dockerfile, record_phase6.sh)
├── outputs/              recorded output of every experiment
└── run_all.sh            runs phases 1-5 + broken pipe and refreshes outputs/
```

## Phases

1. [Processes, Threads and Scheduling](phase1_processes_threads/) (experiments 1-5)
2. [Concurrency and Synchronization](phase2_concurrency_sync/) (experiments 6-8)
3. [Memory Management](phase3_memory/) (experiments 9-11)
4. [Interprocess Communication](phase4_ipc/) (experiments 12-13)
5. [I/O, Kernel and System Calls](phase5_io_kernel/) (experiments 14-15)
6. [Edge Cases](phase6_edge_cases/) (experiments 16-20)
