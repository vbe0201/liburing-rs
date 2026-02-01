// SPDX-License-Identifier: MIT
// Generic syscall implementation using libc
// Rust translation of src/arch/generic/syscall.h
// Translated: 2026-01-31

//! Generic syscall implementations using libc::syscall
//!
//! This module provides syscall wrappers for architectures that don't
//! have native inline assembly implementations. It falls back to using
//! the libc syscall function.

/// Perform a syscall with 0 arguments
///
/// # Safety
/// Must be called with valid syscall number
#[inline(always)]
pub unsafe fn __do_syscall0(nr: i64) -> i64 {
    libc::syscall(nr)
}

/// Perform a syscall with 1 argument
///
/// # Safety
/// Must be called with valid syscall number and argument
#[inline(always)]
pub unsafe fn __do_syscall1(nr: i64, arg1: i64) -> i64 {
    libc::syscall(nr, arg1)
}

/// Perform a syscall with 2 arguments
///
/// # Safety
/// Must be called with valid syscall number and arguments
#[inline(always)]
pub unsafe fn __do_syscall2(nr: i64, arg1: i64, arg2: i64) -> i64 {
    libc::syscall(nr, arg1, arg2)
}

/// Perform a syscall with 3 arguments
///
/// # Safety
/// Must be called with valid syscall number and arguments
#[inline(always)]
pub unsafe fn __do_syscall3(nr: i64, arg1: i64, arg2: i64, arg3: i64) -> i64 {
    libc::syscall(nr, arg1, arg2, arg3)
}

/// Perform a syscall with 4 arguments
///
/// # Safety
/// Must be called with valid syscall number and arguments
#[inline(always)]
pub unsafe fn __do_syscall4(nr: i64, arg1: i64, arg2: i64, arg3: i64, arg4: i64) -> i64 {
    libc::syscall(nr, arg1, arg2, arg3, arg4)
}

/// Perform a syscall with 5 arguments
///
/// # Safety
/// Must be called with valid syscall number and arguments
#[inline(always)]
pub unsafe fn __do_syscall5(nr: i64, arg1: i64, arg2: i64, arg3: i64, arg4: i64, arg5: i64) -> i64 {
    libc::syscall(nr, arg1, arg2, arg3, arg4, arg5)
}

/// Perform a syscall with 6 arguments
///
/// # Safety
/// Must be called with valid syscall number and arguments
#[inline(always)]
pub unsafe fn __do_syscall6(
    nr: i64,
    arg1: i64,
    arg2: i64,
    arg3: i64,
    arg4: i64,
    arg5: i64,
    arg6: i64,
) -> i64 {
    libc::syscall(nr, arg1, arg2, arg3, arg4, arg5, arg6)
}
