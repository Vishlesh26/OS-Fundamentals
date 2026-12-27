//! Shared helpers for all OS practicals. Use from any practical with:
//!     use os_common::*;

#[cfg(not(target_os = "linux"))]
compile_error!(
    "These OS practicals use Linux-only APIs (fork, /proc, sched_setaffinity). \
     Build and run them inside WSL2, not from Windows PowerShell."
);

use std::fs;
use std::io;

// ---------------------------------------------------------------- ids

/// Process id of the caller.
pub fn pid() -> u32 {
    std::process::id()
}

/// Parent process id of the caller.
pub fn ppid() -> u32 {
    std::os::unix::process::parent_id()
}

/// Kernel thread id (TID) of the calling thread.
/// For the main thread TID == PID. Every thread has its own entry in /proc/<pid>/task/<tid>.
pub fn gettid() -> i32 {
    unsafe { libc::syscall(libc::SYS_gettid) as i32 }
}

// ---------------------------------------------------------------- processes

/// Block until child `pid` terminates (reaps it, so no zombie is left).
/// Returns its exit code, or -1 if it was killed by a signal.
pub fn wait_child(pid: libc::pid_t) -> i32 {
    let mut status: libc::c_int = 0;
    let r = unsafe { libc::waitpid(pid, &mut status, 0) };
    if r == -1 {
        panic!("waitpid({pid}) failed: {}", io::Error::last_os_error());
    }
    if libc::WIFEXITED(status) {
        libc::WEXITSTATUS(status)
    } else {
        -1
    }
}

// ---------------------------------------------------------------- /proc

/// Value of one field of /proc/self/task/<tid>/status, e.g. "State" -> "S (sleeping)".
/// Returns None if the thread no longer exists.
pub fn thread_status_field(tid: i32, field: &str) -> Option<String> {
    let text = fs::read_to_string(format!("/proc/self/task/{tid}/status")).ok()?;
    let prefix = format!("{field}:");
    text.lines()
        .find_map(|l| l.strip_prefix(prefix.as_str()))
        .map(|v| v.trim().to_string())
}

/// Scheduler state of a thread: "R (running)", "S (sleeping)", "D (disk sleep)", ...
/// None = thread has exited (its /proc entry is gone).
pub fn thread_state(tid: i32) -> Option<String> {
    thread_status_field(tid, "State")
}

/// Kernel function the thread is currently waiting in (e.g. "futex_wait_queue",
/// "hrtimer_nanosleep"). "0" or empty means it is not waiting (running/runnable).
pub fn thread_wchan(tid: i32) -> Option<String> {
    fs::read_to_string(format!("/proc/self/task/{tid}/wchan"))
        .ok()
        .map(|s| s.trim().to_string())
}

/// Number of threads currently in this process (entries in /proc/self/task).
pub fn thread_count() -> usize {
    fs::read_dir("/proc/self/task").map(|d| d.count()).unwrap_or(0)
}

// ---------------------------------------------------------------- CPUs

/// Logical CPUs the OS reports as usable by this process.
pub fn num_cpus() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}

/// CPU core the calling thread is running on *right now*.
pub fn current_cpu() -> i32 {
    unsafe { libc::sched_getcpu() }
}

/// CPUs the calling thread is allowed to run on (its affinity mask).
pub fn allowed_cpus() -> Vec<usize> {
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        if libc::sched_getaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &mut set) != 0 {
            panic!("sched_getaffinity failed: {}", io::Error::last_os_error());
        }
        (0..libc::CPU_SETSIZE as usize)
            .filter(|&c| libc::CPU_ISSET(c, &set))
            .collect()
    }
}

/// Pure CPU work: no memory, no I/O, no system calls. Used to keep a core busy.
pub fn busy_work(iterations: u64) -> u64 {
    let mut x: u64 = 0;
    for i in 0..iterations {
        // black_box stops the compiler from optimising the loop away
        x = std::hint::black_box(x.wrapping_mul(6364136223846793005).wrapping_add(i));
    }
    x
}

/// Pin the *calling thread* to a single CPU core.
/// (pid 0 in sched_setaffinity = "the calling thread", not the whole process.)
pub fn pin_current_thread_to(cpu: usize) -> io::Result<()> {
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        libc::CPU_SET(cpu, &mut set);
        if libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &set) != 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- memory

/// Size of one memory page in bytes (4096 on normal x86-64 Linux).
pub fn page_size() -> usize {
    unsafe { libc::sysconf(libc::_SC_PAGESIZE) as usize }
}

/// Ask the OS for `bytes` of *virtual* memory with mmap().
/// No physical RAM is used until a page is first touched (demand paging).
///
/// shared = false -> private memory: after fork the child gets copy-on-write copies.
/// shared = true  -> shared memory: after fork parent and child use the SAME physical pages.
pub fn reserve_memory(bytes: usize, shared: bool) -> &'static mut [u8] {
    let visibility = if shared { libc::MAP_SHARED } else { libc::MAP_PRIVATE };
    unsafe {
        let ptr = libc::mmap(
            std::ptr::null_mut(),
            bytes,
            libc::PROT_READ | libc::PROT_WRITE,
            visibility | libc::MAP_ANONYMOUS,
            -1,
            0,
        );
        if ptr == libc::MAP_FAILED {
            panic!("mmap failed: {}", io::Error::last_os_error());
        }
        // Use normal 4 KiB pages, not 2 MiB "huge pages", so page counts are easy to follow.
        libc::madvise(ptr, bytes, libc::MADV_NOHUGEPAGE);
        std::slice::from_raw_parts_mut(ptr as *mut u8, bytes)
    }
}

/// Give memory from reserve_memory back to the OS (munmap).
pub fn free_memory(memory: &'static mut [u8]) {
    unsafe {
        libc::munmap(memory.as_mut_ptr() as *mut libc::c_void, memory.len());
    }
}

fn resource_usage() -> libc::rusage {
    unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut usage);
        usage
    }
}

/// Number of minor page faults so far: the kernel had to map a page into RAM
/// (first touch of a page, or a copy-on-write copy) without reading the disk.
pub fn minor_page_faults() -> i64 {
    resource_usage().ru_minflt as i64
}

/// CPU time used so far by this process: (user mode, kernel mode).
/// Kernel-mode time is time spent inside system calls.
pub fn cpu_times() -> (std::time::Duration, std::time::Duration) {
    let u = resource_usage();
    let to_duration = |t: libc::timeval| {
        std::time::Duration::from_secs(t.tv_sec as u64) + std::time::Duration::from_micros(t.tv_usec as u64)
    };
    (to_duration(u.ru_utime), to_duration(u.ru_stime))
}

/// Read a "Key:   1234 kB" line from a /proc file and return the number (in kB).
fn read_kb(path: &str, key: &str) -> u64 {
    let text = fs::read_to_string(path).unwrap_or_default();
    let prefix = format!("{key}:");
    text.lines()
        .find_map(|l| l.strip_prefix(prefix.as_str()))
        .and_then(|v| v.split_whitespace().next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

/// Field from /proc/self/status in kB, e.g. "VmRSS" (RAM in use), "VmSize" (virtual size).
pub fn proc_status_kb(key: &str) -> u64 {
    read_kb("/proc/self/status", key)
}

/// Field from /proc/self/smaps_rollup in kB, e.g. "Private_Dirty", "Shared_Dirty".
pub fn smaps_kb(key: &str) -> u64 {
    read_kb("/proc/self/smaps_rollup", key)
}

/// Field from /proc/meminfo in kB, e.g. "Cached" (page cache size).
pub fn meminfo_kb(key: &str) -> u64 {
    read_kb("/proc/meminfo", key)
}

// ---------------------------------------------------------------- files & limits

/// Path for a scratch file in your Linux home folder (e.g. /home/you/os_lab_test.bin).
/// We avoid /mnt/c: that is the Windows disk, reached over a network-like bridge,
/// so caching and fsync behave very differently from a real Linux filesystem.
pub fn lab_file(name: &str) -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    std::path::PathBuf::from(home).join(name)
}

/// Raise the "max open files" limit as high as allowed and return the new limit.
/// Every socket is a file descriptor and the default soft limit is often 1024.
pub fn raise_fd_limit() -> u64 {
    unsafe {
        let mut limit: libc::rlimit = std::mem::zeroed();
        libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit);
        limit.rlim_cur = limit.rlim_max;
        libc::setrlimit(libc::RLIMIT_NOFILE, &limit);
        libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit);
        limit.rlim_cur as u64
    }
}

/// Make the kernel's queue of "connected but not yet accept()ed" sockets bigger.
/// The standard library uses a small queue (128). When 1,000 clients connect at once the
/// queue overflows, the kernel drops connection requests, and clients retry only after
/// 1 second. Calling listen() again on a listening socket just updates the queue size.
pub fn set_listen_backlog(socket_fd: std::os::fd::RawFd, backlog: i32) {
    unsafe {
        libc::listen(socket_fd, backlog);
    }
}
