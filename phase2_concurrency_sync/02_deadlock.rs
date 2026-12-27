//! Phase 2 - Experiment 2: Create a deadlock, then prevent it with a lock order
//!
//! Run inside WSL:   cargo run --bin p2-02-deadlock
//!
//! STORY
//!   Two bank accounts, A and B, each protected by its own Mutex.
//!   Thread 1 moves money A -> B: it locks A, then B.
//!   Thread 2 moves money B -> A: it locks B, then A.
//!
//! THE DEADLOCK
//!   Thread 1 holds A and waits for B. Thread 2 holds B and waits for A.
//!   Each one waits for the other forever. This is CIRCULAR WAITING, so nobody can move.
//!   The program detects that no thread finished within 2 seconds and reports the deadlock.
//!
//! THE FIX (lock ordering)
//!   Every thread locks the accounts in the SAME order (always A first, then B),
//!   whichever direction the money moves. Then a circle of waiting cannot form.

use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

type Account = Arc<Mutex<i64>>;

/// Lock `first`, then `second`, then move `amount` from the first account to the second.
/// (A negative amount moves money the other way.)
fn transfer_thread(
    name: &'static str,
    first: (&'static str, Account),
    second: (&'static str, Account),
    amount: i64,
) -> JoinHandle<()> {
    thread::spawn(move || {
        let (first_name, first_account) = first;
        let (second_name, second_account) = second;

        let mut a = first_account.lock().unwrap();
        println!("  {name}: locked {first_name}, now waiting for {second_name}...");

        thread::sleep(Duration::from_millis(100)); // give the other thread time to lock its first account

        let mut b = second_account.lock().unwrap();
        println!("  {name}: locked {second_name} too, transferring money");
        *a -= amount;
        *b += amount;
        println!("  {name}: done");
    })
}

/// Wait up to `limit` for all threads to finish. Returns false if they are stuck.
fn all_finished_within(handles: &[JoinHandle<()>], limit: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() < limit {
        if handles.iter().all(|h| h.is_finished()) {
            return true;
        }
        thread::sleep(Duration::from_millis(50));
    }
    false
}

fn main() {
    // ---------------- Part 1: deadlock ----------------
    println!("=== Part 1: opposite lock order (A->B and B->A) ===");
    let account_a: Account = Arc::new(Mutex::new(100));
    let account_b: Account = Arc::new(Mutex::new(100));

    let handles = vec![
        transfer_thread("thread 1 (A->B)", ("A", account_a.clone()), ("B", account_b.clone()), 10),
        transfer_thread("thread 2 (B->A)", ("B", account_b.clone()), ("A", account_a.clone()), 10),
    ];

    if all_finished_within(&handles, Duration::from_secs(2)) {
        println!("  -> finished (no deadlock this time)\n");
    } else {
        println!("  -> DEADLOCK: after 2 seconds both threads are still waiting for each other.\n");
        // We cannot unlock or kill a stuck thread. We leave them stuck; they disappear
        // when the program exits.
    }

    // ---------------- Part 2: fixed ----------------
    println!("=== Part 2: same lock order for everyone (always A first, then B) ===");
    let account_a: Account = Arc::new(Mutex::new(100));
    let account_b: Account = Arc::new(Mutex::new(100));

    let handles = vec![
        transfer_thread("thread 1 (A->B)", ("A", account_a.clone()), ("B", account_b.clone()), 10),
        // Money still moves B -> A (amount -10), but we LOCK in the order A, then B.
        transfer_thread("thread 2 (B->A)", ("A", account_a.clone()), ("B", account_b.clone()), -10),
    ];

    if all_finished_within(&handles, Duration::from_secs(2)) {
        println!("  -> both threads finished: no deadlock.");
        println!(
            "  balances: A = {}, B = {} (each moved 10 the other way, so both are back to 100)",
            *account_a.lock().unwrap(),
            *account_b.lock().unwrap()
        );
    } else {
        println!("  -> still stuck (unexpected)");
    }

    // Exiting the process also ends the two threads still stuck in part 1.
    std::process::exit(0);
}
