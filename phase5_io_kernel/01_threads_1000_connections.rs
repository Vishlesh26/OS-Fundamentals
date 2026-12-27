//! Phase 5 - Experiment 14a: 1,000 connections with one OS thread each
//!
//! Run inside WSL:   cargo run --release --bin p5-01-threads-1000
//! Then compare with: cargo run --release --bin p5-02-tokio-1000
//!
//! IDEA
//!   An echo server and 1,000 clients in one program, talking over real TCP sockets.
//!   Each client sends a message. The server waits 1 second (pretending to talk to a slow
//!   database) and sends the message back.
//!   Here everything uses BLOCKING I/O, so each connection needs its own OS thread:
//!     1,000 server threads + 1,000 client threads.
//!
//! WHAT TO LOOK FOR (then compare with the Tokio version)
//!   - Total time is about 1 second: all 1,000 waits overlap.
//!   - OS threads alive: about 2,000.
//!   - VmSize (virtual memory) is several GB: each thread reserves its own stack.
//!   - VmHWM (peak physical RAM) is noticeably higher than in the Tokio version.
//!   A blocked thread sleeps cheaply, but each one still costs a kernel task, a stack and
//!   scheduler work.

use os_common::{proc_status_kb, raise_fd_limit, set_listen_backlog, thread_count};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::AsRawFd;
use std::thread;
use std::time::{Duration, Instant};

const CONNECTIONS: usize = 1000;

fn main() {
    // Every socket is a file descriptor; 1,000 connections need about 2,000 of them.
    println!("max open files raised to {}", raise_fd_limit());

    // ---------------- server ----------------
    let listener = TcpListener::bind("127.0.0.1:0").unwrap(); // port 0 = pick any free port
    let address = listener.local_addr().unwrap();
    set_listen_backlog(listener.as_raw_fd(), 4096); // room for all 1,000 waiting connections

    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            thread::spawn(move || {
                // one thread per connection
                let mut buffer = [0u8; 64];
                let n = stream.read(&mut buffer).unwrap(); // BLOCKS until the client sends
                thread::sleep(Duration::from_secs(1)); // slow work: this thread just sleeps
                stream.write_all(&buffer[..n]).unwrap(); // echo it back
            });
        }
    });

    // ---------------- clients ----------------
    let start = Instant::now();
    let mut clients = Vec::new();
    for i in 0..CONNECTIONS {
        clients.push(thread::spawn(move || {
            let mut stream = TcpStream::connect(address).unwrap();
            stream.write_all(format!("hello {i}").as_bytes()).unwrap();
            let mut buffer = [0u8; 64];
            stream.read(&mut buffer).unwrap() // BLOCKS until the echo arrives
        }));
    }

    // Measure while all connections are waiting on the server.
    thread::sleep(Duration::from_millis(500));
    let threads_while_busy = thread_count();
    let virtual_mb = proc_status_kb("VmSize") / 1024;

    let mut answered = 0;
    for client in clients {
        if client.join().unwrap() > 0 {
            answered += 1;
        }
    }

    println!("OS THREADS version");
    println!("  connections answered : {answered} / {CONNECTIONS}");
    println!("  total time           : {:.2?}", start.elapsed());
    println!("  OS threads alive     : {threads_while_busy}");
    println!("  virtual memory       : {virtual_mb} MB");
    println!("  peak physical RAM    : {} MB", proc_status_kb("VmHWM") / 1024);
}
