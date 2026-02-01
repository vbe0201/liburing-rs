// SPDX-License-Identifier: MIT
// Original C file: src/syscall.h
// Translated to Rust
// Date: 2026-01-31

//! Syscall helper functions
//!
//! This module provides helper functions for error handling in syscall
//! wrappers, following the kernel-style ERR_PTR convention.

use core::ffi::c_void;

/// Convert an error number to an error pointer
///
/// This follows the Linux kernel convention of encoding errors as
/// pointers in the range [-4095, -1].
///
/// # Arguments
/// * `n` - Error number (typically negative errno)
///
/// # Safety
/// The returned pointer should never be dereferenced
#[inline]
pub unsafe fn ERR_PTR(n: isize) -> *mut c_void {
    n as *mut c_void
}

/// Extract error number from an error pointer
///
/// # Arguments
/// * `ptr` - Error pointer (should be IS_ERR(ptr) == true)
///
/// # Safety
/// Caller should verify IS_ERR(ptr) before calling this
#[inline]
pub unsafe fn PTR_ERR(ptr: *const c_void) -> i32 {
    ptr as i32
}

/// Check if a pointer is actually an encoded error
///
/// In the kernel convention, pointers in the range [-4095, -1]
/// represent errors rather than valid addresses.
///
/// # Arguments
/// * `ptr` - Pointer to check
///
/// # Safety
/// This function is safe to call on any pointer
#[inline]
pub unsafe fn IS_ERR(ptr: *const c_void) -> bool {
    // uring_unlikely is a hint for branch prediction
    // In the kernel, error pointers are values >= (unsigned long)-4095UL
    uring_unlikely((ptr as usize) >= ((-4095isize) as usize))
}

/// Branch prediction hint: unlikely
///
/// This is a hint to the compiler that the condition is unlikely to be true.
/// Maps to the C macro uring_unlikely.
#[inline(always)]
fn uring_unlikely(cond: bool) -> bool {
    // In Rust, we can use core::intrinsics::unlikely in nightly,
    // but for stable we just return the condition as-is.
    // The compiler's optimizer is generally good at branch prediction.
    #[cfg(feature = "nightly")]
    {
        core::intrinsics::unlikely(cond)
    }
    #[cfg(not(feature = "nightly"))]
    {
        cond
    }
}
