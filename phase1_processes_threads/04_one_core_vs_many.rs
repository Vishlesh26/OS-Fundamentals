//! Phase 1 - Experiment 4: Eight CPU-heavy threads on ONE core, then on EIGHT cores
//!
//! Run inside WSL:   cargo run --release --bin p1-04-one-vs-many-cores
//! Tip: watch `htop` in a second terminal while it runs.
//!
//! IDEA
//!   Every thread does the same amount of pure calculation.
//!   Run A: all 8 threads are pinned (CPU affinity) to core 0.
//!   Run B: thread i is pinned to core i.
//!
//! WHAT TO LOOK FOR
//!   Run A (concurrency / time-sharing): all threads finish at about the SAME late time.
//!         They did not run one after another. The scheduler gave each a small time slice
//!         in turn, so all of them made progress slowly.
//!   Run B (parallelism): every thread finishes early, several times faster in total.
//!   In htop: run A shows one core at 100%, run B shows eight cores at 100%.
//!
//!   Why not exactly 8x? `lscpu` may show "Thread(s) per core: 2" (hyper-threading):
//!   then 8 logical CPUs are really 4 physical cores, each shared by 2 threads, so
//!   about 3-4x is the real limit. CPUs also slow their clock when all cores are busy.
//!
//! CONCURRENCY  = many tasks in progress at once (they may take turns on one core)
//! PARALLELISM  = many tasks executing at the same instant (needs several cores)

use os_common::{allowed_cpus, busy_work, current_cpu, pin_current_thread_to};
use std::thread;
use std::time::{Duration, Instant};

const THREADS: usize = 8;
const WORK: u64 = 200_000_000; // amount of calculation per thread

fn run(title: &str, core_for_thread: impl Fn(usize) -> usize) -> Duration {
    println!("\n=== {title} ===");
    let start = Instant::now();
    let mut handles = Vec::new();

    for i in 0..THREADS {
        let core = core_for_thread(i);
        handles.push(thread::spawn(move || {
            pin_current_thread_to(core).expect("could not pin thread"); // CPU affinity
            busy_work(WORK);
            println!(
                "  thread {i} (pinned to core {core}, now on core {}) finished at {:>6.2?}",
                current_cpu(),
                start.elapsed()
            );
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }
    let total = start.elapsed();
    println!("  total time: {total:.2?}");
    total
}

fn main() {
    let cores = allowed_cpus();
    println!("This machine lets us use {} cores: {:?}", cores.len(), cores);

    let one_core = run("Run A: 8 threads all on core 0", |_| cores[0]);
    let many_cores = run("Run B: 8 threads spread over the cores", |i| cores[i % cores.len()]);

    println!(
        "\nSpeed-up from spreading the threads: {:.1}x (8 logical CPUs; check `lscpu` for physical cores)",
        one_core.as_secs_f64() / many_cores.as_secs_f64()
    );
}
