//! Phase 2 - Experiment 1: A race condition, then the fix with a mutex
//!
//! Run inside WSL:   cargo run --bin p2-01-race-condition
//!
//! STORY
//!   A bank account holds 500. Ten customers (threads) each try to withdraw 100 at the
//!   same time. The correct result is 5 approved, 5 refused, final balance 0.
//!
//! THE BUG (a "logical" race condition)
//!   The broken version locks the account to READ the balance, unlocks, does some work,
//!   then locks again to WRITE the new balance. Between those two steps other threads read
//!   the same old balance, so every customer is approved and money appears from nowhere.
//!   The mutex is used, but around the wrong part of the code. The whole
//!   "check balance -> update balance" sequence must be protected together.
//!   That sequence is the CRITICAL SECTION.
//!
//! THE FIX
//!   Hold the lock for the whole critical section, from the check to the update.

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const START_BALANCE: i64 = 500;
const WITHDRAW: i64 = 100;
const CUSTOMERS: usize = 10;

fn withdraw_broken(account: &Mutex<i64>, amount: i64) -> bool {
    let balance = *account.lock().unwrap(); // read; lock is released at the end of this line
    if balance < amount {
        return false;
    }
    thread::sleep(Duration::from_millis(10)); // e.g. waiting for a fraud check
    *account.lock().unwrap() = balance - amount; // write, using the OLD balance we read!
    true
}

fn withdraw_fixed(account: &Mutex<i64>, amount: i64) -> bool {
    let mut balance = account.lock().unwrap(); // lock held until the end of the function
    if *balance < amount {
        return false;
    }
    thread::sleep(Duration::from_millis(10));
    *balance -= amount;
    true
} // lock released here

fn run(title: &str, withdraw: fn(&Mutex<i64>, i64) -> bool) {
    println!("=== {title} ===");
    let account = Arc::new(Mutex::new(START_BALANCE));
    let mut handles = Vec::new();

    for _ in 0..CUSTOMERS {
        let account = Arc::clone(&account);
        handles.push(thread::spawn(move || withdraw(&account, WITHDRAW)));
    }

    // join() gives back each thread's return value: true = approved
    let mut approved = 0;
    for handle in handles {
        if handle.join().unwrap() {
            approved += 1;
        }
    }
    let paid_out = approved * WITHDRAW;
    let balance = *account.lock().unwrap();

    println!("  approved withdrawals : {approved} of {CUSTOMERS}");
    println!("  money paid out       : {paid_out}");
    println!("  balance left         : {balance}");
    println!("  paid out + balance   : {}  (should be {START_BALANCE})", paid_out + balance);
    if paid_out + balance == START_BALANCE {
        println!("  -> correct\n");
    } else {
        println!("  -> WRONG: the bank created {} out of nothing\n", paid_out + balance - START_BALANCE);
    }
}

fn main() {
    run("Broken: lock only around each separate read and write", withdraw_broken);
    run("Fixed: lock held for the whole check-and-update", withdraw_fixed);
}
