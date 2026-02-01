// SPDX-License-Identifier: MIT
// RISC-V 64-bit syscall implementation
// Rust translation of src/arch/riscv64/syscall.h
// Translated: 2026-01-31

//! RISC-V 64-bit syscall implementations using inline assembly
//!
//! This module provides direct syscall wrappers for RISC-V 64-bit architecture.
//! Syscalls are made using the `ecall` instruction with arguments
//! passed in registers according to the RISC-V syscall ABI:
//!
//! - Syscall number: a7
//! - Arguments 1-6: a0, a1, a2, a3, a4, a5
//! - Return value: a0

use core::arch::asm;

/// Perform a syscall with 0 arguments
///
/// # Safety
/// Must be called with valid syscall number
#[inline(always)]
pub unsafe fn __do_syscall0(nr: i64) -> i64 {
    let ret: i64;
    asm!(
        "ecall",
        in("a7") nr,
        lateout("a0") ret,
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
        "ecall",
        in("a7") nr,
        inlateout("a0") arg1 => ret,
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
        "ecall",
        in("a7") nr,
        inlateout("a0") arg1 => ret,
        in("a1") arg2,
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
        "ecall",
        in("a7") nr,
        inlateout("a0") arg1 => ret,
        in("a1") arg2,
        in("a2") arg3,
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
        "ecall",
        in("a7") nr,
        inlateout("a0") arg1 => ret,
        in("a1") arg2,
        in("a2") arg3,
        in("a3") arg4,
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
        "ecall",
        in("a7") nr,
        inlateout("a0") arg1 => ret,
        in("a1") arg2,
        in("a2") arg3,
        in("a3") arg4,
        in("a4") arg5,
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
        "ecall",
        in("a7") nr,
        inlateout("a0") arg1 => ret,
        in("a1") arg2,
        in("a2") arg3,
        in("a3") arg4,
        in("a4") arg5,
        in("a5") arg6,
        options(nostack, preserves_flags)
    );
    ret
}
