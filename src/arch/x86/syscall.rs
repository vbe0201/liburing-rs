// SPDX-License-Identifier: MIT
// x86_64 syscall implementation
// Rust translation of src/arch/x86/syscall.h
// Translated: 2026-01-31

//! x86_64-specific syscall implementations using inline assembly
//!
//! This module provides direct syscall wrappers for x86_64 architecture.
//! Syscalls are made using the `syscall` instruction with arguments
//! passed in registers according to the x86_64 syscall ABI:
//!
//! - Syscall number: %rax
//! - Arguments 1-6: %rdi, %rsi, %rdx, %r10, %r8, %r9
//! - Return value: %rax
//! - Clobbered: %rcx, %r11, memory

use core::arch::asm;

/// Perform a syscall with 0 arguments
///
/// # Safety
/// Must be called with valid syscall number
#[inline(always)]
pub unsafe fn __do_syscall0(nr: i64) -> i64 {
    let ret: i64;
    asm!(
        "syscall",
        in("rax") nr,
        lateout("rax") ret,
        lateout("rcx") _,
        lateout("r11") _,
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
        "syscall",
        in("rax") nr,
        in("rdi") arg1,
        lateout("rax") ret,
        lateout("rcx") _,
        lateout("r11") _,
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
        "syscall",
        in("rax") nr,
        in("rdi") arg1,
        in("rsi") arg2,
        lateout("rax") ret,
        lateout("rcx") _,
        lateout("r11") _,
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
        "syscall",
        in("rax") nr,
        in("rdi") arg1,
        in("rsi") arg2,
        in("rdx") arg3,
        lateout("rax") ret,
        lateout("rcx") _,
        lateout("r11") _,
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
        "syscall",
        in("rax") nr,
        in("rdi") arg1,
        in("rsi") arg2,
        in("rdx") arg3,
        in("r10") arg4,
        lateout("rax") ret,
        lateout("rcx") _,
        lateout("r11") _,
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
        "syscall",
        in("rax") nr,
        in("rdi") arg1,
        in("rsi") arg2,
        in("rdx") arg3,
        in("r10") arg4,
        in("r8") arg5,
        lateout("rax") ret,
        lateout("rcx") _,
        lateout("r11") _,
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
        "syscall",
        in("rax") nr,
        in("rdi") arg1,
        in("rsi") arg2,
        in("rdx") arg3,
        in("r10") arg4,
        in("r8") arg5,
        in("r9") arg6,
        lateout("rax") ret,
        lateout("rcx") _,
        lateout("r11") _,
        options(nostack, preserves_flags)
    );
    ret
}
