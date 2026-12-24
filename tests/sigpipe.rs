//! The wake-ups must not raise SIGPIPE when the read end is already gone.
//!
//! This lives in its own test binary, because it restores the default SIGPIPE disposition (the
//! Rust runtime ignores SIGPIPE by default) and a failure kills the whole process.
#![cfg(any(
    target_os = "android",
    target_os = "freebsd",
    target_os = "linux",
    target_os = "netbsd",
    target_os = "openbsd",
    target_vendor = "apple",
))]

extern crate signal_hook;

use std::os::unix::net::UnixStream;

use signal_hook::consts::{SIGUSR1, SIGUSR2};
use signal_hook::iterator::Signals;
use signal_hook::low_level::{pipe, raise};

fn default_sigpipe() {
    unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
}

#[test]
fn close_after_reader_dropped() {
    default_sigpipe();
    let signals = Signals::new([SIGUSR2]).unwrap();
    let handle = signals.handle();
    drop(signals);
    // The read end of the self-pipe is closed now, so the wake-up send fails with EPIPE.
    handle.close();
    assert!(handle.is_closed());
}

#[test]
fn signal_after_reader_dropped() {
    default_sigpipe();
    let (read, write) = UnixStream::pair().unwrap();
    let id = pipe::register(SIGUSR1, write).unwrap();
    drop(read);
    raise(SIGUSR1).unwrap();
    assert!(signal_hook::low_level::unregister(id));
}
