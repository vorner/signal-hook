//! Tests that the signal handler uses the alternate signal stack (`SA_ONSTACK`).
//!
//! As a separate integration level test, so it doesn't clash with other tests on the signals.

// These either don't have the flag or the libc crate doesn't provide sigaltstack there.
#![cfg(not(any(
    windows,
    target_os = "emscripten",
    target_os = "nto",
    target_os = "qnx"
)))]

extern crate libc;
extern crate signal_hook_registry;

use std::mem;
use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

use libc::{SIGUSR1, SIGUSR2};
use signal_hook_registry::register;

const STACK_SIZE: usize = 64 * 1024;

/// Replaces the alternate stack of the current thread, returns the previous one.
fn set_alt_stack(stack: &libc::stack_t) -> libc::stack_t {
    unsafe {
        let mut old = mem::zeroed();
        assert_eq!(0, libc::sigaltstack(stack, &mut old));
        old
    }
}

#[test]
fn flag_set() {
    let called = Arc::new(AtomicUsize::new(0));
    let action = {
        let called = Arc::clone(&called);
        move || {
            called.fetch_add(1, Ordering::Relaxed);
        }
    };

    unsafe {
        register(SIGUSR1, action).unwrap();

        let mut current: libc::sigaction = mem::zeroed();
        assert_eq!(0, libc::sigaction(SIGUSR1, ptr::null(), &mut current));
        // The types of these differ between platforms.
        assert_ne!(0, current.sa_flags as u64 & libc::SA_ONSTACK as u64);

        libc::raise(SIGUSR1);
    }

    assert_eq!(1, called.load(Ordering::Relaxed));
}

#[test]
fn runs_on_alt_stack() {
    // Address of a local variable inside the action, to know which stack it runs on.
    let address = Arc::new(AtomicUsize::new(0));
    let action = {
        let address = Arc::clone(&address);
        move || {
            let local = 0u8;
            address.store(&local as *const u8 as usize, Ordering::Relaxed);
        }
    };
    unsafe { register(SIGUSR2, action).unwrap() };

    thread::spawn(move || {
        let mut memory = vec![0u8; STACK_SIZE];
        let start = memory.as_mut_ptr() as usize;
        let on_alt_stack = |address: usize| address >= start && address < start + STACK_SIZE;

        let mut stack: libc::stack_t = unsafe { mem::zeroed() };
        stack.ss_sp = memory.as_mut_ptr() as *mut _;
        stack.ss_size = STACK_SIZE as _;
        let original = set_alt_stack(&stack);

        unsafe { libc::raise(SIGUSR2) };
        assert!(on_alt_stack(address.swap(0, Ordering::Relaxed)));

        // Without an alternate stack, it runs on the normal one.
        stack.ss_flags = libc::SS_DISABLE;
        set_alt_stack(&stack);

        unsafe { libc::raise(SIGUSR2) };
        let normal = address.swap(0, Ordering::Relaxed);
        assert_ne!(0, normal);
        assert!(!on_alt_stack(normal));

        // The standard library may have set one up for the thread, give it back.
        set_alt_stack(&original);
    })
    .join()
    .unwrap();
}
