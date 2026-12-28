//! Phase 6 - Broken pipe: what happens when one end of a pipe goes away?
//!
//! Run inside WSL:   cargo run --bin p6-05-broken-pipe
//!
//! PART 1 - the reader exits early (normally)
//!   `head -n 3` reads 3 lines and exits, but the parent keeps writing.
//!   -> the next write() fails with "Broken pipe" (EPIPE, OS error 32).
//!
//! PART 2 - the reader crashes before reading the last messages
//!   The reader reads 3 messages, then stops reading (busy or stuck). The parent writes
//!   5 more and every write() returns Ok, because the bytes only go into the kernel's
//!   pipe buffer (64 KiB). Then the reader is killed. The buffered messages are thrown
//!   away, and the next write fails with Broken pipe.
//!   LESSON: write() returning Ok means "the kernel accepted it", NOT "the reader got it".
//!   To know that a message arrived, the reader must send back an acknowledgement.
//!
//! PART 3 - why our program survives a broken pipe, and C programs often don't
//!   Writing to a pipe with no reader also sends the signal SIGPIPE, whose default action
//!   is to KILL the process. Rust programs ignore SIGPIPE at startup, so they get an error
//!   instead. A child that restores the default action is killed by signal 13.
//!   (In a shell this shows up as exit code 141 = 128 + 13:
//!    `yes | head -n 1; echo ${PIPESTATUS[0]}`)
//!
//! PART 4 - the other direction: the WRITER crashes
//!   The reader simply sees end-of-file, exactly as if the writer had finished normally.
//!   There is no error. Only the writer's exit status shows that it crashed.
//!   LESSON: a protocol needs an explicit "END" message to tell "finished" from "crashed".

use std::io::{BufRead, BufReader, Write};
use std::os::fd::AsRawFd;
use std::process::{self, Command, Stdio};
use std::thread;
use std::time::Duration;

/// How many bytes are sitting in the pipe buffer, written but not yet read.
fn unread_bytes(pipe: &impl AsRawFd) -> i32 {
    let mut bytes: libc::c_int = 0;
    unsafe { libc::ioctl(pipe.as_raw_fd(), libc::FIONREAD, &mut bytes) };
    bytes
}

fn part1_reader_exits_early() {
    println!("=== PART 1: reader exits early (head -n 3) ===");

    let mut child = Command::new("head")
        .args(["-n", "3"])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();

    println!("Child PID: {}", child.id());

    let mut pipe = child.stdin.take().unwrap();

    for i in 1..=20 {
        let message = format!("Message {}\n", i);

        match pipe.write_all(message.as_bytes()) {
            Ok(_) => {
                println!("Parent sent: {}", i);
            }

            Err(error) => {
                println!("Write failed: {}", error);
                println!("Error kind: {:?}", error.kind());
                println!("OS error: {:?}", error.raw_os_error());

                break;
            }
        }

        thread::sleep(Duration::from_millis(300));
    }

    drop(pipe);

    let status = child.wait().unwrap();

    println!("Child exit status: {}", status);
    println!("Parent is still alive");
}

fn part2_reader_crashes() {
    println!("\n=== PART 2: reader crashes before reading the last messages ===");

    // The reader reads 3 lines, then stops reading, as if busy or stuck.
    // `exec` makes `sleep` replace the shell, so killing the child really closes the pipe.
    let mut child = Command::new("sh")
        .args(["-c", "for i in 1 2 3; do read line; echo \"    [reader] got: $line\"; done; exec sleep 30"])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();

    let mut pipe = child.stdin.take().unwrap();

    for i in 1..=8 {
        pipe.write_all(format!("Message {i}\n").as_bytes()).unwrap();
        println!("Parent sent: {i}   (write returned Ok)");
        thread::sleep(Duration::from_millis(300));
    }

    println!("Bytes written but never read, still in the pipe buffer: {}", unread_bytes(&pipe));
    println!("Reader crashes now (SIGKILL)...");
    child.kill().unwrap();
    println!("Reader exit status: {}", child.wait().unwrap());

    match pipe.write_all(b"Message 9\n") {
        Ok(_) => println!("Parent sent: 9 (unexpected)"),
        Err(error) => println!("Parent tried to send 9: {error}"),
    }
    println!("-> Messages 4-8 were 'sent' successfully, but the reader never got them.");
}

fn part3_default_sigpipe() {
    println!("\n=== PART 3: with the DEFAULT SIGPIPE action, the writer is killed ===");

    let (reader, mut writer) = std::io::pipe().unwrap();
    drop(reader); // no reader at all: any write to this pipe is a broken pipe

    let pid = unsafe { libc::fork() };
    if pid == 0 {
        // ===== CHILD =====
        unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) }; // undo Rust's "ignore SIGPIPE"
        println!("[child ] SIGPIPE is back to its default; writing to a pipe with no reader...");
        let _ = writer.write_all(b"hello");
        println!("[child ] this line is never printed");
        process::exit(0);
    }

    // ===== PARENT =====
    drop(writer);
    let mut status: libc::c_int = 0;
    unsafe { libc::waitpid(pid, &mut status, 0) };
    if libc::WIFSIGNALED(status) {
        println!("[parent] child was KILLED by signal {} (SIGPIPE is {})", libc::WTERMSIG(status), libc::SIGPIPE);
    } else {
        println!("[parent] child exited normally with code {}", libc::WEXITSTATUS(status));
    }
    println!("-> In parts 1-2 we only got an error, and stayed alive, because Rust ignores SIGPIPE.");
}

fn part4_writer_crashes() {
    println!("\n=== PART 4: the WRITER crashes, the reader just sees end-of-file ===");

    let mut child = Command::new("sh")
        .args(["-c", "echo 'Message 1'; echo 'Message 2'; kill -9 $$; echo 'Message 3'"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();

    let reader = BufReader::new(child.stdout.take().unwrap());
    for line in reader.lines() {
        println!("Parent received: {}", line.unwrap());
    }
    println!("Parent reached end-of-file (no error, looks like a normal finish)");
    println!("Writer exit status: {}   <- only this shows it crashed", child.wait().unwrap());
}

fn main() {
    println!("Parent PID: {}\n", process::id());
    part1_reader_exits_early();
    part2_reader_crashes();
    part3_default_sigpipe();
    part4_writer_crashes();
}
