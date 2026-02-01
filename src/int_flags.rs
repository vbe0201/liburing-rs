// SPDX-License-Identifier: MIT
// Internal flags for io_uring
// Rust translation of int_flags.h

use crate::include::{IORING_ENTER_REGISTERED_RING, IORING_ENTER_NO_IOWAIT, io_uring};

pub const INT_FLAGS_MASK: u32 = IORING_ENTER_REGISTERED_RING | IORING_ENTER_NO_IOWAIT;

// Internal flag constants
pub const INT_FLAG_REG_RING: u8 = IORING_ENTER_REGISTERED_RING as u8;
pub const INT_FLAG_NO_IOWAIT: u8 = IORING_ENTER_NO_IOWAIT as u8;
pub const INT_FLAG_REG_REG_RING: u8 = 1;
pub const INT_FLAG_APP_MEM: u8 = 2;
pub const INT_FLAG_CQ_ENTER: u8 = 4;

/// Get the enter flags from the ring's internal flags
#[inline(always)]
pub unsafe fn ring_enter_flags(ring: *const io_uring) -> u32 {
    let int_flags = (*ring).int_flags as u32;
    (int_flags & INT_FLAGS_MASK) as u32
}
