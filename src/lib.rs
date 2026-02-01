// Copyright: SPDX-License-Identifier: MIT
// liburing-rs: Pure Rust translation of liburing
// Main library entry point

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![no_std]

extern crate libc;

// Re-export all public modules
pub mod arch;
pub mod include;
pub mod int_flags;

// Internal modules (will be added in later phases)
pub mod queue;
pub mod register;
pub mod setup;
pub mod syscall;
pub mod syscall_h;
pub mod version;
// pub mod sanitize_impl;
// pub mod nolibc;
// pub mod ffi;

// Re-export commonly used types
pub use include::liburing::io_uring::*;
pub use include::liburing::*;

// Panic handler for no_std
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
