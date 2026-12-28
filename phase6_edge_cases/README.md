# Phase 6 — Edge Cases

What the OS does when something goes wrong: a child is never reaped, a parent dies,
memory runs out, a process is killed mid-write, or the other end of a pipe disappears.

| # | Experiment | Run | Output |
|---|---|---|---|
| 16 | [Zombie process](zombie_process.rs) | `cargo run --release --bin p6-01-zombie` | [output](../outputs/p6-01-zombie.txt) |
| 17 | [Orphan process](orphan_process.rs) | `cargo run --release --bin p6-02-orphan` | [output](../outputs/p6-02-orphan.txt) |
| 18 | [Out of memory in a container](oom.rs) | see [oom.Dockerfile](oom.Dockerfile) | [output](../outputs/p6-03-oom.txt) |
| 19 | [Interrupted file write](interrupted_write.rs) | `cargo run --release --bin p6-04-interrupted-write` | [output](../outputs/p6-04-interrupted-write.txt) |
| 20 | [Broken pipe](broken_pipe.rs) | `cargo run --release --bin p6-05-broken-pipe` | [output](../outputs/p6-05-broken-pipe.txt) |

Concepts: zombie and orphan processes, `wait()` and reaping, re-parenting to init or a
subreaper, cgroup memory limits, the OOM killer, SIGKILL (exit code 137), the page cache
owning written data, EPIPE and SIGPIPE, end-of-file.

## Watching the scenarios yourself

Experiments 16, 17 and 19 are meant to be watched from a **second terminal** while they run:

```bash
ps -o pid,ppid,stat,cmd -C sleep     # 16, 17: see STAT Z / the PPID change
kill -9 <PID>                        # 19: kill the writer, then: cat data.txt
```

Experiment 18 runs inside Docker with a 200 MiB limit:

```bash
docker build -f phase6_edge_cases/oom.Dockerfile -t oom-experiment .
docker run --name oom-test --memory=200m --memory-swap=200m oom-experiment
docker inspect oom-test --format 'OOMKilled={{.State.OOMKilled}}'
docker rm oom-test
```

Or record all of them automatically (about 2.5 minutes):

```bash
bash phase6_edge_cases/record_phase6.sh
```
