// SPDX-License-Identifier: MIT
// Original C file: src/arch/x86/lib.h
// Translated to Rust
// Date: 2026-01-31

//! x86_64 architecture library helpers
//!
//! This module provides helper functions for memory management and
//! system information that are specific to the x86_64 architecture.

/// Get the system page size
///
/// On x86/x86_64, the page size is always 4096 bytes.
///
/// # Safety
/// Safe to call from any context
#[inline]
pub unsafe fn get_page_size() -> isize {
    4096
}
