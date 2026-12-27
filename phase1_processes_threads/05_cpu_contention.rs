//! Phase 1 - Experiment 5: All cores busy, then another CPU-hungry process arrives
//!
//! Run inside WSL:   cargo run --release --bin p1-05-cpu-contention
//! Tip: watch `htop` in a second terminal. You will see the "hog" process appear and go away.
//!
//! IDEA
//!   Our process starts one busy thread per core, so every core is 100% used.
//!   Each second we print how much work our threads did and how many times the kernel
//!   forced them off the CPU ("involuntary context switches").
//!   After 3 seconds we start a second process, the "hog", with its own busy threads.
//!   After 3 more seconds we kill it.
//!
//! WHAT TO LOOK FOR
//!   - Before the hog: lots of work per second, few involuntary switches.
//!   - With the hog:   our work per second roughly HALVES and involuntary switches jump.
//!     There are now more runnable threads than cores. Extra threads wait in the
//!     scheduler's READY QUEUE, and the kernel PREEMPTS a running thread when its time
//!     slice ends so a waiting one can run. Each such swap is a CONTEXT SWITCH.
//!   - After the hog is killed: back to the original speed.

use os_common::{busy_work, num_cpus, thread_status_field, gettid};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

/// The "hog": this same program started with the argument `hog`.
fn run_as_hog() {
    for _ in 0..num_cpus() {
        thread::spawn(|| loop {
            busy_work(1_000_000);
        });
    }
    // Safety net: even if nobody kills us, stop after 30 seconds.
    thread::sleep(Duration::from_secs(30));
}

/// Total involuntary context switches of our worker threads (read from /proc).
fn involuntary_switches(tids: &[i32]) -> u64 {
    tids.iter()
        .filter_map(|&tid| thread_status_field(tid, "nonvoluntary_ctxt_switches"))
        .filter_map(|value| value.parse::<u64>().ok())
        .sum()
}

fn measure(label: &str, seconds: u32, work_done: &AtomicU64, tids: &[i32]) {
    for _ in 0..seconds {
        let work_before = work_done.load(Ordering::Relaxed);
        let switches_before = involuntary_switches(tids);
        thread::sleep(Duration::from_secs(1));
        let work = work_done.load(Ordering::Relaxed) - work_before;
        let switches = involuntary_switches(tids) - switches_before;
        println!("{label:<22} work units/s: {work:>6}   involuntary context switches/s: {switches:>6}");
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("hog") {
        run_as_hog();
        return;
    }

    let cores = num_cpus();
    println!("Starting {cores} busy threads, one per core.\n");

    let work_done = Arc::new(AtomicU64::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let (tid_sender, tid_receiver) = mpsc::channel();

    let mut workers = Vec::new();
    for _ in 0..cores {
        let work_done = Arc::clone(&work_done);
        let stop = Arc::clone(&stop);
        let tid_sender = tid_sender.clone();
        workers.push(thread::spawn(move || {
            tid_sender.send(gettid()).unwrap(); // tell main our thread id
            while !stop.load(Ordering::Relaxed) {
                busy_work(1_000_000);
                work_done.fetch_add(1, Ordering::Relaxed); // one "work unit" done
            }
        }));
    }
    // Receive exactly one tid from each worker.
    let tids: Vec<i32> = (0..cores).map(|_| tid_receiver.recv().unwrap()).collect();

    measure("Only our process", 3, &work_done, &tids);

    // Start the hog: run this same program again with the argument "hog".
    let mut hog = Command::new(std::env::current_exe().unwrap())
        .arg("hog")
        .spawn()
        .expect("could not start hog");
    println!("\n--- started hog process (pid {}) with {cores} busy threads ---\n", hog.id());

    measure("Hog is competing", 3, &work_done, &tids);

    hog.kill().unwrap(); // send SIGKILL
    hog.wait().unwrap(); // reap it, so no zombie is left
    println!("\n--- killed hog process ---\n");

    measure("Hog gone", 3, &work_done, &tids);

    stop.store(true, Ordering::Relaxed);
    for worker in workers {
        worker.join().unwrap();
    }
}
