// SPDX-License-Identifier: MIT
// Original C file: src/syscall.c
// Translated to Rust
// Date: 2026-01-31

//! Public syscall wrappers for io_uring
//!
//! This module provides the public wrappers around the architecture-specific
//! syscall implementations.

use core::ffi::c_void;
use crate::arch::syscall_defs::*;
use crate::include::liburing::io_uring::*;

/// Enter the io_uring instance
///
/// # Arguments
/// * `fd` - File descriptor for the io_uring instance
/// * `to_submit` - Number of SQEs to submit
/// * `min_complete` - Minimum number of completions to wait for
/// * `flags` - Flags for the enter operation
/// * `sig` - Signal mask (can be null)
///
/// # Safety
/// Caller must ensure fd is valid and sig pointer (if not null) is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_enter(
    fd: u32,
    to_submit: u32,
    min_complete: u32,
    flags: u32,
    sig: *mut libc::sigset_t,
) -> i32 {
    __sys_io_uring_enter(fd, to_submit, min_complete, flags, sig)
}

/// Extended enter syscall for io_uring
///
/// # Arguments
/// * `fd` - File descriptor for the io_uring instance
/// * `to_submit` - Number of SQEs to submit
/// * `min_complete` - Minimum number of completions to wait for
/// * `flags` - Flags for the enter operation
/// * `arg` - Additional arguments (depends on flags)
/// * `sz` - Size of arg structure
///
/// # Safety
/// Caller must ensure fd is valid and arg pointer (if not null) is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_enter2(
    fd: u32,
    to_submit: u32,
    min_complete: u32,
    flags: u32,
    arg: *mut c_void,
    sz: usize,
) -> i32 {
    __sys_io_uring_enter2(fd, to_submit, min_complete, flags, arg, sz)
}

/// Setup a new io_uring instance
///
/// # Arguments
/// * `entries` - Number of entries in the submission queue
/// * `p` - Pointer to io_uring_params structure
///
/// # Safety
/// Caller must ensure p is a valid pointer to io_uring_params
#[no_mangle]
pub unsafe extern "C" fn io_uring_setup(
    entries: u32,
    p: *mut io_uring_params,
) -> i32 {
    __sys_io_uring_setup(entries, p)
}

/// Register resources with an io_uring instance
///
/// # Arguments
/// * `fd` - File descriptor for the io_uring instance
/// * `opcode` - Registration operation code
/// * `arg` - Operation-specific argument
/// * `nr_args` - Number of arguments
///
/// # Safety
/// Caller must ensure fd is valid and arg pointer is valid for the given opcode
#[no_mangle]
pub unsafe extern "C" fn io_uring_register(
    fd: u32,
    opcode: u32,
    arg: *const c_void,
    nr_args: u32,
) -> i32 {
    __sys_io_uring_register(fd, opcode, arg, nr_args)
}
