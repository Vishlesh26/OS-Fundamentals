//! Phase 3 - Experiment 1: Where do variables live? Stack, heap and more
//!
//! Run inside WSL:   cargo run --bin p3-01-stack-heap
//!
//! IDEA
//!   Print the address of different kinds of data, then look each address up in
//!   /proc/self/maps, the kernel's list of memory regions of this process.
//!
//! WHAT TO LOOK FOR
//!   - Code and string literals  -> inside the program file, read-only ("r-xp" / "r--p")
//!   - static variables          -> inside the program file, writable ("rw-p")
//!   - local variables           -> [stack]
//!   - small Box / Vec           -> [heap]  (with the normal glibc build; a static musl
//!                                  build uses a different allocator and shows an
//!                                  anonymous region instead)
//!   - a big allocation (1 MiB)  -> its own anonymous region: big blocks get a separate
//!                                  mmap() instead of coming from the heap
//!   - a local in another thread -> another anonymous region: each thread has its own stack
//!   - recursion: each deeper call has a LOWER address. The stack grows DOWN,
//!     and every call adds a new STACK FRAME.

use std::fs;
use std::sync::atomic::AtomicI32;
use std::thread;

static GLOBAL_COUNTER: AtomicI32 = AtomicI32::new(0);

/// Find which line of /proc/self/maps contains `address`.
/// A maps line looks like:
///   7ffd3c1e2000-7ffd3c203000 rw-p 00000000 00:00 0      [stack]
///   (range)                   perms offset  dev  inode   name
fn region_of(address: usize) -> String {
    let maps = fs::read_to_string("/proc/self/maps").unwrap();
    for line in maps.lines() {
        let parts: Vec<&str> = line.splitn(6, ' ').collect();
        let (start, end) = parts[0].split_once('-').unwrap();
        let start = usize::from_str_radix(start, 16).unwrap();
        let end = usize::from_str_radix(end, 16).unwrap();
        if address >= start && address < end {
            let permissions = parts[1];
            let name = parts.get(5).map(|n| n.trim()).unwrap_or("");
            let name = match name {
                "" => "(anonymous region)",
                path => path.rsplit('/').next().unwrap(), // just the file name
            };
            return format!("{permissions}  {name}");
        }
    }
    "not found".to_string()
}

fn show(what: &str, address: usize) {
    println!("{what:<34} {address:#016x}   {}", region_of(address));
}

#[inline(never)]
fn recursion(depth: u32) {
    let local = depth; // one local variable per stack frame
    let address = &local as *const u32 as usize;
    show(&format!("local in recursion depth {depth}"), address);
    if depth < 3 {
        recursion(depth + 1);
    }
}

fn main() {
    println!("{:<34} {:<18} {}", "WHAT", "ADDRESS", "REGION (from /proc/self/maps)");

    // Code and constant data
    show("function main (code)", main as fn() as usize);
    show("string literal \"hello\"", "hello".as_ptr() as usize);
    show("static GLOBAL_COUNTER", &GLOBAL_COUNTER as *const AtomicI32 as usize);

    // Stack
    let local_number: i32 = 5;
    show("local variable in main", &local_number as *const i32 as usize);

    // Heap
    let box1 = Box::new(1u64);
    let box2 = Box::new(2u64);
    let small_vec = vec![0u8; 100];
    show("Box::new(1)", &*box1 as *const u64 as usize);
    show("Box::new(2)", &*box2 as *const u64 as usize);
    show("Vec of 100 bytes", small_vec.as_ptr() as usize);

    // Big allocation
    let big_vec = vec![0u8; 1024 * 1024];
    show("Vec of 1 MiB", big_vec.as_ptr() as usize);

    // Another thread's stack
    thread::spawn(|| {
        let thread_local_number: i32 = 7;
        show("local variable in a new thread", &thread_local_number as *const i32 as usize);
    })
    .join()
    .unwrap();

    // Stack frames during recursion
    println!();
    recursion(0);

    println!("\nTip: run `cat /proc/<pid>/maps` on any running process to see its full memory layout.");
}
