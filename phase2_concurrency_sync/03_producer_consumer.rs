//! Phase 2 - Experiment 3: Producer-consumer with a bounded queue
//!
//! Run inside WSL:   cargo run --bin p2-03-producer-consumer
//!
//! IDEA
//!   A producer thread puts items into a queue that holds at most 3 items.
//!   A consumer thread takes them out.
//!   - Queue FULL  -> the producer BLOCKS (sleeps) until there is space.
//!   - Queue EMPTY -> the consumer BLOCKS until an item arrives.
//!
//! WHAT TO LOOK FOR
//!   Part A (fast producer, slow consumer): the queue fills up and the producer keeps
//!     waiting. This is BACKPRESSURE: the slow side automatically slows down the fast side,
//!     and memory use cannot grow without limit.
//!   Part B (slow producer, fast consumer): the queue keeps going empty and the consumer
//!     keeps waiting.
//!
//! HOW BLOCKING WORKS: condition variables (Condvar)
//!   condvar.wait(lock) = "release the lock and sleep until someone calls notify".
//!   It re-takes the lock before returning. We always wait inside a `while` loop and
//!   re-check the condition after waking up.

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

struct BoundedQueue {
    items: Mutex<VecDeque<u32>>,
    not_full: Condvar,  // signalled when an item is removed
    not_empty: Condvar, // signalled when an item is added
    capacity: usize,
}

impl BoundedQueue {
    fn new(capacity: usize) -> Self {
        BoundedQueue {
            items: Mutex::new(VecDeque::new()),
            not_full: Condvar::new(),
            not_empty: Condvar::new(),
            capacity,
        }
    }

    fn push(&self, item: u32) {
        let mut items = self.items.lock().unwrap();
        while items.len() == self.capacity {
            println!("    producer: queue FULL {:?} -> waiting", items);
            items = self.not_full.wait(items).unwrap(); // sleep, lock released meanwhile
        }
        items.push_back(item);
        println!("producer: put  {item:>2}   queue = {:?}", items);
        self.not_empty.notify_one(); // wake the consumer if it is waiting
    }

    fn pop(&self) -> u32 {
        let mut items = self.items.lock().unwrap();
        while items.is_empty() {
            println!("    consumer: queue EMPTY -> waiting");
            items = self.not_empty.wait(items).unwrap();
        }
        let item = items.pop_front().unwrap();
        println!("consumer: took {item:>2}   queue = {:?}", items);
        self.not_full.notify_one(); // wake the producer if it is waiting
        item
    }
}

fn run(title: &str, producer_delay_ms: u64, consumer_delay_ms: u64) {
    println!("\n=== {title} ===");
    const ITEMS: u32 = 8;
    let queue = Arc::new(BoundedQueue::new(3));

    let producer_queue = Arc::clone(&queue);
    let producer = thread::spawn(move || {
        for item in 1..=ITEMS {
            thread::sleep(Duration::from_millis(producer_delay_ms)); // time to "make" an item
            producer_queue.push(item);
        }
    });

    let consumer_queue = Arc::clone(&queue);
    let consumer = thread::spawn(move || {
        // The consumer knows how many items will come, so it stops after the last one.
        for _ in 1..=ITEMS {
            consumer_queue.pop();
            thread::sleep(Duration::from_millis(consumer_delay_ms)); // time to "process" it
        }
    });

    producer.join().unwrap();
    consumer.join().unwrap();
}

fn main() {
    run("Part A: fast producer, slow consumer (backpressure)", 10, 200);
    run("Part B: slow producer, fast consumer", 200, 10);
}
