//! Phase 5 - Experiment 14b: the same 1,000 connections with Tokio async tasks
//!
//! Run inside WSL:   cargo run --release --bin p5-02-tokio-1000
//!
//! IDEA
//!   Exactly the same echo server and clients as 14a, line for line, but written with
//!   async/await. Each connection is a Tokio TASK, not an OS thread. Tokio runs all
//!   tasks on a few worker threads (one per CPU core).
//!   When a task would wait (read, sleep), it does not block a thread. It hands the thread
//!   back to Tokio, which runs another task. The kernel tells Tokio (via epoll) when a
//!   socket is ready, and Tokio resumes that task.
//!
//! WHAT TO LOOK FOR (compare with 14a)
//!   - Total time is still about 1 second: same concurrency.
//!   - OS threads alive: only about (number of cores + 1) instead of about 2,000.
//!   - Much less virtual memory and less peak RAM: a task is a small object
//!     (a few hundred bytes), not a thread with its own stack.
//!
//! The differences from 14a: `async fn`, `.await`, tokio::spawn instead of thread::spawn,
//! and tokio::time::sleep instead of thread::sleep.

use os_common::{proc_status_kb, raise_fd_limit, set_listen_backlog, thread_count};
use std::os::fd::AsRawFd;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const CONNECTIONS: usize = 1000;

#[tokio::main] // starts the Tokio runtime with one worker thread per core
async fn main() {
    println!("max open files raised to {}", raise_fd_limit());

    // ---------------- server ----------------
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    set_listen_backlog(listener.as_raw_fd(), 4096); // same as 14a

    tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            tokio::spawn(async move {
                // one TASK per connection
                let mut buffer = [0u8; 64];
                let n = stream.read(&mut buffer).await.unwrap(); // waits WITHOUT blocking a thread
                tokio::time::sleep(Duration::from_secs(1)).await; // slow work, thread is free meanwhile
                stream.write_all(&buffer[..n]).await.unwrap();
            });
        }
    });

    // ---------------- clients ----------------
    let start = Instant::now();
    let mut clients = Vec::new();
    for i in 0..CONNECTIONS {
        clients.push(tokio::spawn(async move {
            let mut stream = TcpStream::connect(address).await.unwrap();
            stream.write_all(format!("hello {i}").as_bytes()).await.unwrap();
            let mut buffer = [0u8; 64];
            stream.read(&mut buffer).await.unwrap()
        }));
    }

    tokio::time::sleep(Duration::from_millis(500)).await;
    let threads_while_busy = thread_count();
    let virtual_mb = proc_status_kb("VmSize") / 1024;

    let mut answered = 0;
    for client in clients {
        if client.await.unwrap() > 0 {
            answered += 1;
        }
    }

    println!("TOKIO ASYNC version");
    println!("  connections answered : {answered} / {CONNECTIONS}");
    println!("  total time           : {:.2?}", start.elapsed());
    println!("  OS threads alive     : {threads_while_busy}");
    println!("  virtual memory       : {virtual_mb} MB");
    println!("  peak physical RAM    : {} MB", proc_status_kb("VmHWM") / 1024);
}
