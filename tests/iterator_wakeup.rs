#![cfg(all(unix, feature = "iterator"))]

use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

use signal_hook::consts::SIGUSR1;
use signal_hook::iterator::backend::SignalDelivery;
use signal_hook::iterator::exfiltrator::SignalOnly;
use signal_hook::low_level::raise;

#[test]
fn iterator_writes_wakeups_when_send_is_unavailable() -> io::Result<()> {
    // send() cannot write to a pipe. A nonblocking reader lets us check each
    // wake-up byte directly, without a second thread or a timeout.
    let mut fds = [0; 2];
    if unsafe { libc::pipe(fds.as_mut_ptr()) } == -1 {
        return Err(io::Error::last_os_error());
    }
    let read = unsafe { File::from_raw_fd(fds[0]) };
    let write = unsafe { OwnedFd::from_raw_fd(fds[1]) };
    if unsafe { libc::fcntl(read.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK) } == -1 {
        return Err(io::Error::last_os_error());
    }
    let mut delivery = SignalDelivery::with_pipe(read, write, SignalOnly, [SIGUSR1])?;

    raise(SIGUSR1)?;
    delivery
        .get_read_mut()
        .read_exact(&mut [0])
        .expect("signal did not write a wake-up byte");

    delivery.handle().close();
    delivery
        .get_read_mut()
        .read_exact(&mut [0])
        .expect("close did not write a wake-up byte");
    Ok(())
}
