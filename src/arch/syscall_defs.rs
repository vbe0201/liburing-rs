// SPDX-License-Identifier: MIT
// Architecture syscall definitions
// Rust translation of arch/syscall-defs.h
// Phase 2: Syscall implementations using architecture-specific modules
// Translated: 2026-01-31

#![allow(non_upper_case_globals)]

use core::ffi::c_void;
use crate::include::io_uring_params;
use super::syscall::*;

// Syscall numbers - these are defined in the Linux kernel
// On most architectures, io_uring syscalls are:
// __NR_io_uring_setup = 425
// __NR_io_uring_enter = 426
// __NR_io_uring_register = 427

// We'll use libc constants where available, or define them directly
#[cfg(target_os = "linux")]
const __NR_io_uring_setup: i64 = 425;
#[cfg(target_os = "linux")]
const __NR_io_uring_enter: i64 = 426;
#[cfg(target_os = "linux")]
const __NR_io_uring_register: i64 = 427;

// Standard syscall numbers from libc
// These are available via libc::SYS_* constants

/// Open a file
///
/// # Safety
/// Must be called with valid pathname pointer
pub unsafe fn __sys_open(pathname: *const i8, flags: i32, mode: u32) -> i32 {
    #[cfg(target_os = "linux")]
    {
        __do_syscall3(
            libc::SYS_open as i64,
            pathname as i64,
            flags as i64,
            mode as i64,
        ) as i32
    }
    #[cfg(not(target_os = "linux"))]
    {
        libc::open(pathname, flags, mode)
    }
}

/// Read from a file descriptor
///
/// # Safety
/// Must be called with valid buffer pointer
pub unsafe fn __sys_read(fd: i32, buffer: *mut c_void, size: usize) -> isize {
    #[cfg(target_os = "linux")]
    {
        __do_syscall3(
            libc::SYS_read as i64,
            fd as i64,
            buffer as i64,
            size as i64,
        ) as isize
    }
    #[cfg(not(target_os = "linux"))]
    {
        libc::read(fd, buffer, size)
    }
}

/// Map memory
///
/// # Safety
/// Must be called with valid parameters
pub unsafe fn __sys_mmap(
    addr: *mut c_void,
    length: usize,
    prot: i32,
    flags: i32,
    fd: i32,
    offset: i64,
) -> *mut c_void {
    #[cfg(target_os = "linux")]
    {
        __do_syscall6(
            libc::SYS_mmap as i64,
            addr as i64,
            length as i64,
            prot as i64,
            flags as i64,
            fd as i64,
            offset,
        ) as *mut c_void
    }
    #[cfg(not(target_os = "linux"))]
    {
        libc::mmap(addr, length, prot, flags, fd, offset)
    }
}

/// Unmap memory
///
/// # Safety
/// Must be called with valid address
pub unsafe fn __sys_munmap(addr: *mut c_void, length: usize) -> i32 {
    #[cfg(target_os = "linux")]
    {
        __do_syscall2(
            libc::SYS_munmap as i64,
            addr as i64,
            length as i64,
        ) as i32
    }
    #[cfg(not(target_os = "linux"))]
    {
        libc::munmap(addr, length)
    }
}

/// Give advice about use of memory
///
/// # Safety
/// Must be called with valid address
pub unsafe fn __sys_madvise(addr: *mut c_void, length: usize, advice: i32) -> i32 {
    #[cfg(target_os = "linux")]
    {
        __do_syscall3(
            libc::SYS_madvise as i64,
            addr as i64,
            length as i64,
            advice as i64,
        ) as i32
    }
    #[cfg(not(target_os = "linux"))]
    {
        libc::madvise(addr, length, advice)
    }
}

/// Get resource limits
///
/// # Safety
/// Must be called with valid rlim pointer
pub unsafe fn __sys_getrlimit(resource: i32, rlim: *mut libc::rlimit) -> i32 {
    #[cfg(target_os = "linux")]
    {
        __do_syscall2(
            libc::SYS_getrlimit as i64,
            resource as i64,
            rlim as i64,
        ) as i32
    }
    #[cfg(not(target_os = "linux"))]
    {
        libc::getrlimit(resource, rlim)
    }
}

/// Set resource limits
///
/// # Safety
/// Must be called with valid rlim pointer
pub unsafe fn __sys_setrlimit(resource: i32, rlim: *const libc::rlimit) -> i32 {
    #[cfg(target_os = "linux")]
    {
        __do_syscall2(
            libc::SYS_setrlimit as i64,
            resource as i64,
            rlim as i64,
        ) as i32
    }
    #[cfg(not(target_os = "linux"))]
    {
        libc::setrlimit(resource, rlim)
    }
}

/// Close a file descriptor
pub unsafe fn __sys_close(fd: i32) -> i32 {
    #[cfg(target_os = "linux")]
    {
        __do_syscall1(libc::SYS_close as i64, fd as i64) as i32
    }
    #[cfg(not(target_os = "linux"))]
    {
        libc::close(fd)
    }
}

/// io_uring register syscall
///
/// # Safety
/// Must be called with valid arg pointer
pub unsafe fn __sys_io_uring_register(
    fd: u32,
    opcode: u32,
    arg: *const c_void,
    nr_args: u32,
) -> i32 {
    #[cfg(target_os = "linux")]
    {
        __do_syscall4(
            __NR_io_uring_register,
            fd as i64,
            opcode as i64,
            arg as i64,
            nr_args as i64,
        ) as i32
    }
    #[cfg(not(target_os = "linux"))]
    {
        // io_uring is Linux-only
        -libc::ENOSYS
    }
}

/// io_uring setup syscall
///
/// # Safety
/// Must be called with valid params pointer
pub unsafe fn __sys_io_uring_setup(entries: u32, p: *mut io_uring_params) -> i32 {
    #[cfg(target_os = "linux")]
    {
        __do_syscall2(
            __NR_io_uring_setup,
            entries as i64,
            p as i64,
        ) as i32
    }
    #[cfg(not(target_os = "linux"))]
    {
        // io_uring is Linux-only
        -libc::ENOSYS
    }
}

/// io_uring enter syscall (extended)
///
/// # Safety
/// Must be called with valid arg pointer
pub unsafe fn __sys_io_uring_enter2(
    fd: u32,
    to_submit: u32,
    min_complete: u32,
    flags: u32,
    arg: *mut c_void,
    sz: usize,
) -> i32 {
    #[cfg(target_os = "linux")]
    {
        __do_syscall6(
            __NR_io_uring_enter,
            fd as i64,
            to_submit as i64,
            min_complete as i64,
            flags as i64,
            arg as i64,
            sz as i64,
        ) as i32
    }
    #[cfg(not(target_os = "linux"))]
    {
        // io_uring is Linux-only
        -libc::ENOSYS
    }
}

/// io_uring enter syscall
///
/// # Safety
/// Must be called with valid sig pointer (can be null)
pub unsafe fn __sys_io_uring_enter(
    fd: u32,
    to_submit: u32,
    min_complete: u32,
    flags: u32,
    sig: *mut libc::sigset_t,
) -> i32 {
    // Implemented using __sys_io_uring_enter2
    // _NSIG / 8 is typically 8 on most platforms
    __sys_io_uring_enter2(fd, to_submit, min_complete, flags, sig as *mut c_void, 8)
}
