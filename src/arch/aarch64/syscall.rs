// SPDX-License-Identifier: MIT
// AArch64 syscall implementation
// Rust translation of src/arch/aarch64/syscall.h
// Translated: 2026-01-31

//! AArch64-specific syscall implementations using inline assembly
//!
//! This module provides direct syscall wrappers for AArch64 architecture.
//! Syscalls are made using the `svc #0` instruction with arguments
//! passed in registers according to the AArch64 syscall ABI:
//!
//! - Syscall number: x8
//! - Arguments 1-6: x0, x1, x2, x3, x4, x5
//! - Return value: x0

use core::arch::asm;

/// Perform a syscall with 0 arguments
///
/// # Safety
/// Must be called with valid syscall number
#[inline(always)]
pub unsafe fn __do_syscall0(nr: i64) -> i64 {
    let ret: i64;
    asm!(
        "svc #0",
        in("x8") nr,
        lateout("x0") ret,
        options(nostack, preserves_flags)
    );
    ret
}

/// Perform a syscall with 1 argument
///
/// # Safety
/// Must be called with valid syscall number and argument
#[inline(always)]
pub unsafe fn __do_syscall1(nr: i64, arg1: i64) -> i64 {
    let ret: i64;
    asm!(
        "svc #0",
        in("x8") nr,
        inlateout("x0") arg1 => ret,
        options(nostack, preserves_flags)
    );
    ret
}

/// Perform a syscall with 2 arguments
///
/// # Safety
/// Must be called with valid syscall number and arguments
#[inline(always)]
pub unsafe fn __do_syscall2(nr: i64, arg1: i64, arg2: i64) -> i64 {
    let ret: i64;
    asm!(
        "svc #0",
        in("x8") nr,
        inlateout("x0") arg1 => ret,
        in("x1") arg2,
        options(nostack, preserves_flags)
    );
    ret
}

/// Perform a syscall with 3 arguments
///
/// # Safety
/// Must be called with valid syscall number and arguments
#[inline(always)]
pub unsafe fn __do_syscall3(nr: i64, arg1: i64, arg2: i64, arg3: i64) -> i64 {
    let ret: i64;
    asm!(
        "svc #0",
        in("x8") nr,
        inlateout("x0") arg1 => ret,
        in("x1") arg2,
        in("x2") arg3,
        options(nostack, preserves_flags)
    );
    ret
}

/// Perform a syscall with 4 arguments
///
/// # Safety
/// Must be called with valid syscall number and arguments
#[inline(always)]
pub unsafe fn __do_syscall4(nr: i64, arg1: i64, arg2: i64, arg3: i64, arg4: i64) -> i64 {
    let ret: i64;
    asm!(
        "svc #0",
        in("x8") nr,
        inlateout("x0") arg1 => ret,
        in("x1") arg2,
        in("x2") arg3,
        in("x3") arg4,
        options(nostack, preserves_flags)
    );
    ret
}

/// Perform a syscall with 5 arguments
///
/// # Safety
/// Must be called with valid syscall number and arguments
#[inline(always)]
pub unsafe fn __do_syscall5(nr: i64, arg1: i64, arg2: i64, arg3: i64, arg4: i64, arg5: i64) -> i64 {
    let ret: i64;
    asm!(
        "svc #0",
        in("x8") nr,
        inlateout("x0") arg1 => ret,
        in("x1") arg2,
        in("x2") arg3,
        in("x3") arg4,
        in("x4") arg5,
        options(nostack, preserves_flags)
    );
    ret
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
    let ret: i64;
    asm!(
        "svc #0",
        in("x8") nr,
        inlateout("x0") arg1 => ret,
        in("x1") arg2,
        in("x2") arg3,
        in("x3") arg4,
        in("x4") arg5,
        in("x5") arg6,
        options(nostack, preserves_flags)
    );
    ret
}
