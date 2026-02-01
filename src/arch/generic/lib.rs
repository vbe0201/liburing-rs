// SPDX-License-Identifier: MIT
// Original C file: src/arch/generic/lib.h
// Translated to Rust
// Date: 2026-01-31

//! Generic architecture library helpers
//!
//! This module provides helper functions for memory management and
//! system information that are architecture-independent.

/// Get the system page size
///
/// Returns the page size in bytes. If sysconf fails, defaults to 4096.
///
/// # Safety
/// Safe to call from any context
#[inline]
pub unsafe fn get_page_size() -> isize {
    let page_size = libc::sysconf(libc::_SC_PAGESIZE);
    if page_size < 0 {
        4096
    } else {
        page_size
    }
}
