// SPDX-License-Identifier: MIT
// Original C file: src/arch/aarch64/lib.h
// Translated to Rust
// Date: 2026-01-31

//! aarch64 architecture library helpers
//!
//! This module provides helper functions for memory management and
//! system information that are specific to the aarch64 architecture.

use core::sync::atomic::{AtomicIsize, Ordering};
use crate::arch::syscall_defs::*;

// Cache value for page size
static PAGE_SIZE_CACHE: AtomicIsize = AtomicIsize::new(0);

/// Get the system page size by reading /proc/self/auxv
///
/// Returns the page size in bytes. If reading fails, defaults to 4096.
///
/// # Safety
/// Uses syscalls to read /proc/self/auxv
unsafe fn __get_page_size() -> isize {
    const AT_PAGESZ: u64 = 6; // ELF AT_PAGESZ constant
    let mut buf: [u64; 2] = [0; 2];
    let mut ret: isize = 4096;

    let fd = __sys_open(
        b"/proc/self/auxv\0".as_ptr() as *const i8,
        libc::O_RDONLY,
        0,
    );
    if fd < 0 {
        return ret;
    }

    loop {
        let x = __sys_read(
            fd as u32,
            buf.as_mut_ptr() as *mut libc::c_void,
            core::mem::size_of_val(&buf) as u32,
        );
        if x < core::mem::size_of_val(&buf) as isize {
            break;
        }

        if buf[0] == AT_PAGESZ {
            ret = buf[1] as isize;
            break;
        }
    }

    __sys_close(fd as u32);
    ret
}

/// Get the system page size
///
/// Returns the page size in bytes, cached after the first call.
///
/// # Safety
/// Safe to call from any context
#[inline]
pub unsafe fn get_page_size() -> isize {
    let cached = PAGE_SIZE_CACHE.load(Ordering::Relaxed);
    if cached != 0 {
        return cached;
    }

    let page_size = __get_page_size();
    PAGE_SIZE_CACHE.store(page_size, Ordering::Relaxed);
    page_size
}
