// SPDX-License-Identifier: MIT
// Original C file: src/version.c
// Translated to Rust
// Date: 2026-01-31

//! liburing version information
//!
//! This module provides version query functions for the liburing library.

use libc::c_int;

/// Major version number of the liburing library
pub const IO_URING_VERSION_MAJOR: c_int = 2;

/// Minor version number of the liburing library
pub const IO_URING_VERSION_MINOR: c_int = 14;

/// Get the major version number of the liburing library
///
/// # Safety
/// This function is safe to call from any context.
#[no_mangle]
pub unsafe extern "C" fn io_uring_major_version() -> c_int {
    IO_URING_VERSION_MAJOR
}

/// Get the minor version number of the liburing library
///
/// # Safety
/// This function is safe to call from any context.
#[no_mangle]
pub unsafe extern "C" fn io_uring_minor_version() -> c_int {
    IO_URING_VERSION_MINOR
}

/// Check if a given version is newer than the current library version
///
/// Returns true if the given major.minor version is NEWER than the
/// current library version (i.e., the library is too old for the
/// requested version).
///
/// # Arguments
/// * `major` - Major version to check
/// * `minor` - Minor version to check
///
/// # Safety
/// This function is safe to call from any context.
#[no_mangle]
pub unsafe extern "C" fn io_uring_check_version(major: c_int, minor: c_int) -> bool {
    major > io_uring_major_version()
        || (major == io_uring_major_version() && minor > io_uring_minor_version())
}
