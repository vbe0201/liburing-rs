// Copyright: SPDX-License-Identifier: MIT
// Main liburing.h translation
// Phase 1.2: Public library types

#![allow(non_camel_case_types)]
#![allow(dead_code)]

use core::ffi::c_void;

// Re-export kernel UAPI types
pub mod liburing;
pub use liburing::io_uring::{
    io_uring_op::*,
    io_uring_msg_ring_flags::*,
    io_uring_socket_op::*,
    *
};

// Forward declarations for kernel types
// futex_waitv is defined in the kernel, we use an opaque struct for the forward declaration
#[repr(C)]
pub struct futex_waitv {
    _private: [u8; 0],
}

// Block layer uring cmd opcodes (from Linux kernel uapi/linux/blkdev.h)
pub const BLOCK_URING_CMD_DISCARD: u32 = 0x00;

/// Library interface to io_uring - Submission Queue
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_sq {
    pub khead: *mut u32,
    pub ktail: *mut u32,
    /// Deprecated: use `ring_mask` instead of `*kring_mask`
    pub kring_mask: *mut u32,
    /// Deprecated: use `ring_entries` instead of `*kring_entries`
    pub kring_entries: *mut u32,
    pub kflags: *mut u32,
    pub kdropped: *mut u32,
    pub array: *mut u32,
    pub sqes: *mut io_uring_sqe,

    pub sqe_head: u32,
    pub sqe_tail: u32,

    pub ring_sz: usize,
    pub ring_ptr: *mut c_void,

    pub ring_mask: u32,
    pub ring_entries: u32,

    pub sqes_sz: u32,
    pub pad: u32,
}

/// Library interface to io_uring - Completion Queue
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_cq {
    pub khead: *mut u32,
    pub ktail: *mut u32,
    /// Deprecated: use `ring_mask` instead of `*kring_mask`
    pub kring_mask: *mut u32,
    /// Deprecated: use `ring_entries` instead of `*kring_entries`
    pub kring_entries: *mut u32,
    pub kflags: *mut u32,
    pub koverflow: *mut u32,
    pub cqes: *mut io_uring_cqe,

    pub ring_sz: usize,
    pub ring_ptr: *mut c_void,

    pub ring_mask: u32,
    pub ring_entries: u32,

    pub pad: [u32; 2],
}

/// Main io_uring structure
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring {
    pub sq: io_uring_sq,
    pub cq: io_uring_cq,
    pub flags: u32,
    pub ring_fd: i32,

    pub features: u32,
    pub enter_ring_fd: i32,
    pub int_flags: __u8,
    pub pad: [__u8; 3],
    pub pad2: u32,
}

/// Zero-copy receive queue
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_zcrx_rq {
    pub khead: *mut __u32,
    pub ktail: *mut __u32,
    pub rq_tail: __u32,
    pub ring_entries: u32,

    pub rqes: *mut io_uring_zcrx_rqe,
    pub ring_ptr: *mut c_void,
}

// Helper functions needed by setup and queue modules

/// Get CQE shift based on ring flags (0 for normal, 1 for CQE32)
///
/// # Safety
/// Safe to call from any context
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_cqe_shift_from_flags(flags: u32) -> u32 {
    if (flags & IORING_SETUP_CQE32) != 0 {
        1
    } else {
        0
    }
}

/// Get CQE shift for the ring (0 for normal, 1 for CQE32)
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_cqe_shift(ring: *const io_uring) -> u32 {
    io_uring_cqe_shift_from_flags((*ring).flags)
}

/// Get SQE shift based on ring flags (0 for normal, 1 for SQE128)
///
/// # Safety
/// Safe to call from any context
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_sqe_shift_from_flags(flags: u32) -> u32 {
    if (flags & IORING_SETUP_SQE128) != 0 {
        1
    } else {
        0
    }
}

/// Get SQE shift for the ring (0 for normal, 1 for SQE128)
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_sqe_shift(ring: *const io_uring) -> u32 {
    io_uring_sqe_shift_from_flags((*ring).flags)
}

/// Initialize a buffer ring
///
/// # Safety
/// Caller must ensure br pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_buf_ring_init(br: *mut io_uring_buf_ring) {
    (*br).__bindgen_anon_1.__bindgen_anon_1.tail = 0;
}

// ============================================================================
// Phase 4: Public Header Functions
// ============================================================================

// ----------------------------------------------------------------------------
// Section 4.8: Utility Functions
// ----------------------------------------------------------------------------

use crate::include::liburing::barrier::*;
use core::ffi::{c_char, c_int};

/// Convert a pointer to __u64
///
/// # Safety
/// Safe to call from any context
#[inline]
#[no_mangle]
pub unsafe extern "C" fn uring_ptr_to_u64(ptr: *const c_void) -> __u64 {
    ptr as usize as __u64
}

/// Convert poll mask for endianness
///
/// # Safety
/// Safe to call from any context
#[inline]
#[no_mangle]
pub unsafe extern "C" fn __io_uring_prep_poll_mask(poll_mask: u32) -> u32 {
    #[cfg(target_endian = "big")]
    {
        // __swahw32 swaps half-words (16-bit units)
        ((poll_mask & 0x0000FFFF) << 16) | ((poll_mask & 0xFFFF0000) >> 16)
    }
    #[cfg(not(target_endian = "big"))]
    {
        poll_mask
    }
}

/// Check if an opcode is supported
///
/// # Safety
/// Caller must ensure p points to a valid probe structure
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_opcode_supported(p: *const io_uring_probe, op: c_int) -> c_int {
    if op as u8 > (*p).last_op {
        return 0;
    }
    let ops_ptr =
        (p as *const u8).add(core::mem::size_of::<io_uring_probe>()) as *const io_uring_probe_op;
    let op_entry = ops_ptr.add(op as usize);
    if ((*op_entry).flags as u32 & IO_URING_OP_SUPPORTED) != 0 {
        1
    } else {
        0
    }
}

// ----------------------------------------------------------------------------
// Section 4.2: Data Accessors
// ----------------------------------------------------------------------------

/// Associate pointer data with the sqe
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_sqe_set_data(sqe: *mut io_uring_sqe, data: *mut c_void) {
    (*sqe).user_data = data as usize as u64;
}

/// Retrieve data pointer from cqe
///
/// # Safety
/// Caller must ensure cqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_cqe_get_data(cqe: *const io_uring_cqe) -> *mut c_void {
    (*cqe).user_data as usize as *mut c_void
}

/// Assign a 64-bit value to this sqe
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_sqe_set_data64(sqe: *mut io_uring_sqe, data: __u64) {
    (*sqe).user_data = data;
}

/// Get 64-bit user data from cqe
///
/// # Safety
/// Caller must ensure cqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_cqe_get_data64(cqe: *const io_uring_cqe) -> __u64 {
    (*cqe).user_data
}

/// Set SQE flags
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_sqe_set_flags(sqe: *mut io_uring_sqe, flags: u32) {
    (*sqe).flags = flags as __u8;
}

/// Set buffer group ID
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_sqe_set_buf_group(sqe: *mut io_uring_sqe, bgid: c_int) {
    (*sqe).__bindgen_anon_4.buf_group = bgid as __u16;
}

/// Set target fixed file (internal helper)
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn __io_uring_set_target_fixed_file(sqe: *mut io_uring_sqe, file_index: u32) {
    // 0 means no fixed files, indexes should be encoded as "index + 1"
    (*sqe).__bindgen_anon_5.file_index = file_index + 1;
}

/// Initialize an SQE to zeroes
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_initialize_sqe(sqe: *mut io_uring_sqe) {
    (*sqe).flags = 0;
    (*sqe).ioprio = 0;
    (*sqe).__bindgen_anon_3.rw_flags = 0;
    (*sqe).__bindgen_anon_4.buf_index = 0;
    (*sqe).personality = 0;
    (*sqe).__bindgen_anon_5.file_index = 0;
    (*sqe).__bindgen_anon_6.__bindgen_anon_1.addr3 = 0;
    (*sqe).__bindgen_anon_6.__bindgen_anon_1.__pad2[0] = 0;
}

// ----------------------------------------------------------------------------
// Section 4.4: CQE Iteration
// ----------------------------------------------------------------------------

/// CQE iterator structure
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_cqe_iter {
    pub cqes: *mut io_uring_cqe,
    pub mask: u32,
    pub shift: u32,
    pub head: u32,
    pub tail: u32,
}

/// Initialize a CQE iterator
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_cqe_iter_init(ring: *const io_uring) -> io_uring_cqe_iter {
    let cq = &(*ring).cq;
    io_uring_cqe_iter {
        cqes: cq.cqes,
        mask: cq.ring_mask,
        shift: io_uring_cqe_shift(ring),
        head: *cq.khead,
        // Acquire ordering ensures tail is loaded before any CQEs
        tail: io_uring_smp_load_acquire(cq.ktail),
    }
}

/// Get next CQE from iterator
///
/// # Safety
/// Caller must ensure iter and cqe pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_cqe_iter_next(
    iter: *mut io_uring_cqe_iter,
    cqe: *mut *mut io_uring_cqe,
) -> bool {
    if (*iter).head == (*iter).tail {
        return false;
    }

    let idx = ((*iter).head & (*iter).mask) << (*iter).shift;
    *cqe = (*iter).cqes.add(idx as usize);
    (*iter).head = (*iter).head.wrapping_add(1);

    if ((**cqe).flags & IORING_CQE_F_32) != 0 {
        (*iter).head = (*iter).head.wrapping_add(1);
    }
    true
}

/// Get the number of CQEs this entry represents (1 or 2)
///
/// # Safety
/// Caller must ensure cqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_cqe_nr(cqe: *const io_uring_cqe) -> u32 {
    1u32 << (if ((*cqe).flags & IORING_CQE_F_32) != 0 {
        1
    } else {
        0
    })
}

/// Advance CQ by nr entries
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_cq_advance(ring: *mut io_uring, nr: u32) {
    if nr != 0 {
        let cq = &mut (*ring).cq;
        // Ensure that the kernel only sees the new value of the head
        // index after the CQEs have been read
        io_uring_smp_store_release(cq.khead, *cq.khead + nr);
    }
}

/// Mark a CQE as seen
///
/// # Safety
/// Caller must ensure ring and cqe pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_cqe_seen(ring: *mut io_uring, cqe: *mut io_uring_cqe) {
    if !cqe.is_null() {
        io_uring_cq_advance(ring, io_uring_cqe_nr(cqe));
    }
}

/// Constant for timeout user data
pub const LIBURING_UDATA_TIMEOUT: __u64 = u64::MAX;

/// Check if a CQE should be skipped
///
/// # Safety
/// Caller must ensure ring, cqe, and err pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_skip_cqe(
    ring: *mut io_uring,
    cqe: *mut io_uring_cqe,
    err: *mut c_int,
) -> bool {
    let mut should_skip = false;

    if ((*cqe).flags & IORING_CQE_F_SKIP) != 0 {
        should_skip = true;
    } else if ((*ring).features & IORING_FEAT_EXT_ARG) == 0 {
        if (*cqe).user_data == LIBURING_UDATA_TIMEOUT {
            if (*cqe).res < 0 {
                *err = (*cqe).res;
            }
            should_skip = true;
        }
    }

    if should_skip {
        io_uring_cq_advance(ring, io_uring_cqe_nr(cqe));
        return *err == 0;
    }

    false
}

/// Internal CQE peek helper
///
/// # Safety
/// Caller must ensure ring and cqe_ptr pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn __io_uring_peek_cqe(
    ring: *mut io_uring,
    cqe_ptr: *mut *mut io_uring_cqe,
    nr_available: *mut u32,
) -> c_int {
    let mut err = 0;
    let mask = (*ring).cq.ring_mask;
    let shift = io_uring_cqe_shift(ring);

    loop {
        let tail = io_uring_smp_load_acquire((*ring).cq.ktail);
        // A load_acquire on the head prevents reordering with the cqe load below
        let head = io_uring_smp_load_acquire((*ring).cq.khead);

        let available = tail.wrapping_sub(head);
        if available == 0 {
            *cqe_ptr = core::ptr::null_mut();
            if !nr_available.is_null() {
                *nr_available = 0;
            }
            break;
        }

        let idx = (head & mask) << shift;
        let cqe = (*ring).cq.cqes.add(idx as usize);

        if !io_uring_skip_cqe(ring, cqe, &mut err) {
            *cqe_ptr = cqe;
            if !nr_available.is_null() {
                *nr_available = available;
            }
            break;
        }
    }

    err
}

/// Peek at a CQE without waiting
///
/// # Safety
/// Caller must ensure ring and cqe_ptr pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_peek_cqe(
    ring: *mut io_uring,
    cqe_ptr: *mut *mut io_uring_cqe,
) -> c_int {
    if __io_uring_peek_cqe(ring, cqe_ptr, core::ptr::null_mut()) == 0 && !(*cqe_ptr).is_null() {
        return 0;
    }

    crate::queue::io_uring_wait_cqe_nr(ring, cqe_ptr, 0)
}

/// Wait for a CQE
///
/// # Safety
/// Caller must ensure ring and cqe_ptr pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_wait_cqe(
    ring: *mut io_uring,
    cqe_ptr: *mut *mut io_uring_cqe,
) -> c_int {
    if __io_uring_peek_cqe(ring, cqe_ptr, core::ptr::null_mut()) == 0 && !(*cqe_ptr).is_null() {
        return 0;
    }

    crate::queue::io_uring_wait_cqe_nr(ring, cqe_ptr, 1)
}

// ----------------------------------------------------------------------------
// Section 4.3: Ring State Functions
// ----------------------------------------------------------------------------

/// Load SQ head with appropriate memory ordering
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_load_sq_head(ring: *const io_uring) -> u32 {
    // Without acquire ordering, we could overwrite a SQE before the kernel
    // finished reading it. We don't need the acquire ordering for
    // non-SQPOLL since then we drive updates.
    if ((*ring).flags & IORING_SETUP_SQPOLL) != 0 {
        io_uring_smp_load_acquire((*ring).sq.khead)
    } else {
        *(*ring).sq.khead
    }
}

/// Get number of unconsumed/unsubmitted SQEs
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_sq_ready(ring: *const io_uring) -> u32 {
    // Always use real head, to avoid losing sync for short submit
    (*ring)
        .sq
        .sqe_tail
        .wrapping_sub(io_uring_load_sq_head(ring))
}

/// Get space left in SQ ring
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_sq_space_left(ring: *const io_uring) -> u32 {
    (*ring).sq.ring_entries - io_uring_sq_ready(ring)
}

/// Wait for space in SQ ring (SQPOLL only)
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_sqring_wait(ring: *mut io_uring) -> c_int {
    if ((*ring).flags & IORING_SETUP_SQPOLL) == 0 {
        return 0;
    }
    if io_uring_sq_space_left(ring) != 0 {
        return 0;
    }

    crate::queue::__io_uring_sqring_wait(ring)
}

/// Get number of unconsumed CQEs
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_cq_ready(ring: *const io_uring) -> u32 {
    io_uring_smp_load_acquire((*ring).cq.ktail).wrapping_sub(*(*ring).cq.khead)
}

/// Check if CQ has overflow entries
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_cq_has_overflow(ring: *const io_uring) -> bool {
    (io_uring_read_once_u32((*ring).sq.kflags) & IORING_SQ_CQ_OVERFLOW) != 0
}

/// Check if eventfd notification is enabled
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_cq_eventfd_enabled(ring: *const io_uring) -> bool {
    if (*ring).cq.kflags.is_null() {
        return true;
    }

    (*(*ring).cq.kflags & IORING_CQ_EVENTFD_DISABLED) == 0
}

/// Toggle eventfd notification
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_cq_eventfd_toggle(ring: *mut io_uring, enabled: bool) -> c_int {
    if enabled == io_uring_cq_eventfd_enabled(ring) {
        return 0;
    }

    if (*ring).cq.kflags.is_null() {
        return -(libc::EOPNOTSUPP as c_int);
    }

    let mut flags = *(*ring).cq.kflags;

    if enabled {
        flags &= !IORING_CQ_EVENTFD_DISABLED;
    } else {
        flags |= IORING_CQ_EVENTFD_DISABLED;
    }

    io_uring_write_once_u32((*ring).cq.kflags, flags);

    0
}

// ----------------------------------------------------------------------------
// Section 4.5: SQE Retrieval
// ----------------------------------------------------------------------------

/// Get an SQE (internal version)
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn _io_uring_get_sqe(ring: *mut io_uring) -> *mut io_uring_sqe {
    let sq = &mut (*ring).sq;
    let head = io_uring_load_sq_head(ring);
    let tail = sq.sqe_tail;

    if tail.wrapping_sub(head) >= sq.ring_entries {
        return core::ptr::null_mut();
    }

    let idx = (tail & sq.ring_mask) << io_uring_sqe_shift(ring);
    let sqe = sq.sqes.add(idx as usize);
    sq.sqe_tail = tail.wrapping_add(1);
    io_uring_initialize_sqe(sqe);
    sqe
}

/// Get an SQE (public version)
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_get_sqe(ring: *mut io_uring) -> *mut io_uring_sqe {
    _io_uring_get_sqe(ring)
}

/// Get a 128-byte SQE
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_get_sqe128(ring: *mut io_uring) -> *mut io_uring_sqe {
    let sq = &mut (*ring).sq;

    if ((*ring).flags & IORING_SETUP_SQE128) != 0 {
        return io_uring_get_sqe(ring);
    }
    if ((*ring).flags & IORING_SETUP_SQE_MIXED) == 0 {
        return core::ptr::null_mut();
    }

    let mut tail = sq.sqe_tail;
    let head = io_uring_load_sq_head(ring);

    if ((tail + 1) & sq.ring_mask) == 0 {
        if (tail + 2).wrapping_sub(head) >= sq.ring_entries {
            return core::ptr::null_mut();
        }

        let sqe = _io_uring_get_sqe(ring);
        io_uring_prep_nop(sqe);
        (*sqe).flags |= IOSQE_CQE_SKIP_SUCCESS as u8;
        tail = sq.sqe_tail;
    } else if (tail + 1).wrapping_sub(head) >= sq.ring_entries {
        return core::ptr::null_mut();
    }

    let sqe = sq.sqes.add((tail & sq.ring_mask) as usize);
    sq.sqe_tail = tail.wrapping_add(2);
    io_uring_initialize_sqe(sqe);
    sqe
}

// ----------------------------------------------------------------------------
// Section 4.6: Buffer Ring Helpers
// ----------------------------------------------------------------------------

/// Get buffer ring mask
///
/// # Safety
/// Safe to call from any context
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_buf_ring_mask(ring_entries: __u32) -> c_int {
    (ring_entries - 1) as c_int
}

/// Add a buffer to the buffer ring
///
/// # Safety
/// Caller must ensure br pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_buf_ring_add(
    br: *mut io_uring_buf_ring,
    addr: *mut c_void,
    len: u32,
    bid: u16,
    mask: c_int,
    buf_offset: c_int,
) {
    let idx = (((*br).__bindgen_anon_1.__bindgen_anon_1.tail as c_int + buf_offset) & mask) as usize;
    let buf = &mut (*br).__bindgen_anon_1.bufs.as_mut_ptr().add(idx);

    (**buf).addr = addr as usize as u64;
    (**buf).len = len;
    (**buf).bid = bid;
}

/// Advance buffer ring tail
///
/// # Safety
/// Caller must ensure br pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_buf_ring_advance(br: *mut io_uring_buf_ring, count: c_int) {
    let new_tail = (*br).__bindgen_anon_1.__bindgen_anon_1.tail.wrapping_add(count as u16);
    io_uring_smp_store_release_u16(&mut (*br).__bindgen_anon_1.__bindgen_anon_1.tail, new_tail);
}

/// Advance both buffer ring and CQ (internal)
///
/// # Safety
/// Caller must ensure ring and br pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn __io_uring_buf_ring_cq_advance(
    ring: *mut io_uring,
    br: *mut io_uring_buf_ring,
    cq_count: c_int,
    buf_count: c_int,
) {
    io_uring_buf_ring_advance(br, buf_count);
    io_uring_cq_advance(ring, cq_count as u32);
}

/// Advance both buffer ring and CQ
///
/// # Safety
/// Caller must ensure ring and br pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_buf_ring_cq_advance(
    ring: *mut io_uring,
    br: *mut io_uring_buf_ring,
    count: c_int,
) {
    __io_uring_buf_ring_cq_advance(ring, br, count, count);
}

/// Get number of available buffers in buffer ring
///
/// # Safety
/// Caller must ensure ring and br pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_buf_ring_available(
    ring: *mut io_uring,
    br: *mut io_uring_buf_ring,
    bgid: u16,
) -> c_int {
    let mut head: u16 = 0;
    let ret = crate::register::io_uring_buf_ring_head(ring, bgid as c_int, &mut head);
    if ret != 0 {
        return ret;
    }

    ((*br).__bindgen_anon_1.__bindgen_anon_1.tail.wrapping_sub(head)) as c_int
}

// ----------------------------------------------------------------------------
// Section 4.7: Recvmsg Helpers
// ----------------------------------------------------------------------------

use libc::{cmsghdr, msghdr, sockaddr};

/// Validate recvmsg output
///
/// # Safety
/// Caller must ensure buf and msgh pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_recvmsg_validate(
    buf: *mut c_void,
    buf_len: c_int,
    msgh: *mut msghdr,
) -> *mut io_uring_recvmsg_out {
    let header =
        (*msgh).msg_controllen as usize + (*msgh).msg_namelen as usize + core::mem::size_of::<io_uring_recvmsg_out>();
    if buf_len < 0 || (buf_len as usize) < header {
        return core::ptr::null_mut();
    }
    buf as *mut io_uring_recvmsg_out
}

/// Get name pointer from recvmsg output
///
/// # Safety
/// Caller must ensure o pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_recvmsg_name(o: *mut io_uring_recvmsg_out) -> *mut c_void {
    o.add(1) as *mut c_void
}

/// Get first cmsg header from recvmsg output
///
/// # Safety
/// Caller must ensure o and msgh pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_recvmsg_cmsg_firsthdr(
    o: *mut io_uring_recvmsg_out,
    msgh: *mut msghdr,
) -> *mut cmsghdr {
    if (*o).controllen < core::mem::size_of::<cmsghdr>() as u32 {
        return core::ptr::null_mut();
    }

    let name_ptr = io_uring_recvmsg_name(o) as *mut u8;
    name_ptr.add((*msgh).msg_namelen as usize) as *mut cmsghdr
}

/// Get next cmsg header from recvmsg output
///
/// # Safety
/// Caller must ensure o, msgh, and cmsg pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_recvmsg_cmsg_nexthdr(
    o: *mut io_uring_recvmsg_out,
    msgh: *mut msghdr,
    cmsg: *mut cmsghdr,
) -> *mut cmsghdr {
    if (*cmsg).cmsg_len < core::mem::size_of::<cmsghdr>() {
        return core::ptr::null_mut();
    }

    let first_hdr = io_uring_recvmsg_cmsg_firsthdr(o, msgh) as *mut u8;
    let end = first_hdr.add((*o).controllen as usize);

    // CMSG_ALIGN macro equivalent
    let align_cmsg_len = ((*cmsg).cmsg_len + core::mem::size_of::<usize>() - 1)
        & !(core::mem::size_of::<usize>() - 1);
    let next_cmsg = (cmsg as *mut u8).add(align_cmsg_len) as *mut cmsghdr;

    if (next_cmsg.add(1) as *mut u8) > end {
        return core::ptr::null_mut();
    }

    let next_align_len = ((*next_cmsg).cmsg_len + core::mem::size_of::<usize>() - 1)
        & !(core::mem::size_of::<usize>() - 1);
    if ((next_cmsg as *mut u8).add(next_align_len)) > end {
        return core::ptr::null_mut();
    }

    next_cmsg
}

/// Get payload pointer from recvmsg output
///
/// # Safety
/// Caller must ensure o and msgh pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_recvmsg_payload(
    o: *mut io_uring_recvmsg_out,
    msgh: *mut msghdr,
) -> *mut c_void {
    let name_ptr = io_uring_recvmsg_name(o) as *mut u8;
    name_ptr.add((*msgh).msg_namelen as usize + (*msgh).msg_controllen) as *mut c_void
}

/// Get payload length from recvmsg output
///
/// # Safety
/// Caller must ensure o and msgh pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_recvmsg_payload_length(
    o: *mut io_uring_recvmsg_out,
    buf_len: c_int,
    msgh: *mut msghdr,
) -> u32 {
    let payload_start = io_uring_recvmsg_payload(o, msgh) as usize;
    let payload_end = (o as usize) + buf_len as usize;
    (payload_end - payload_start) as u32
}

// ----------------------------------------------------------------------------
// Section 4.1: SQE Preparation Helpers
// ----------------------------------------------------------------------------

use libc::{iovec, mode_t, off_t, siginfo_t, socklen_t};

/// Linux open_how structure for openat2
#[repr(C)]
#[derive(Copy, Clone)]
pub struct open_how {
    pub flags: __u64,
    pub mode: __u64,
    pub resolve: __u64,
}

/// Base prep helper for read/write operations
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_rw(
    op: c_int,
    sqe: *mut io_uring_sqe,
    fd: c_int,
    addr: *const c_void,
    len: u32,
    offset: __u64,
) {
    (*sqe).opcode = op as __u8;
    (*sqe).fd = fd;
    (*sqe).__bindgen_anon_1.off = offset;
    (*sqe).__bindgen_anon_2.addr = addr as usize as u64;
    (*sqe).len = len;
}

/// Prep splice operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_splice(
    sqe: *mut io_uring_sqe,
    fd_in: c_int,
    off_in: i64,
    fd_out: c_int,
    off_out: i64,
    nbytes: u32,
    splice_flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_SPLICE as c_int,
        sqe,
        fd_out,
        core::ptr::null(),
        nbytes,
        off_out as __u64,
    );
    (*sqe).__bindgen_anon_2.splice_off_in = off_in as __u64;
    (*sqe).__bindgen_anon_5.splice_fd_in = fd_in;
    (*sqe).__bindgen_anon_3.splice_flags = splice_flags;
}

/// Prep tee operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_tee(
    sqe: *mut io_uring_sqe,
    fd_in: c_int,
    fd_out: c_int,
    nbytes: u32,
    splice_flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_TEE as c_int,
        sqe,
        fd_out,
        core::ptr::null(),
        nbytes,
        0,
    );
    (*sqe).__bindgen_anon_2.splice_off_in = 0;
    (*sqe).__bindgen_anon_5.splice_fd_in = fd_in;
    (*sqe).__bindgen_anon_3.splice_flags = splice_flags;
}

/// Prep readv operation
///
/// # Safety
/// Caller must ensure sqe and iovecs pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_readv(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    iovecs: *const iovec,
    nr_vecs: u32,
    offset: __u64,
) {
    io_uring_prep_rw(
        IORING_OP_READV as c_int,
        sqe,
        fd,
        iovecs as *const c_void,
        nr_vecs,
        offset,
    );
}

/// Prep readv2 operation with flags
///
/// # Safety
/// Caller must ensure sqe and iovecs pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_readv2(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    iovecs: *const iovec,
    nr_vecs: u32,
    offset: __u64,
    flags: c_int,
) {
    io_uring_prep_readv(sqe, fd, iovecs, nr_vecs, offset);
    (*sqe).__bindgen_anon_3.rw_flags = flags as u32;
}

/// Prep read_fixed operation
///
/// # Safety
/// Caller must ensure sqe and buf pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_read_fixed(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    buf: *mut c_void,
    nbytes: u32,
    offset: __u64,
    buf_index: c_int,
) {
    io_uring_prep_rw(
        IORING_OP_READ_FIXED as c_int,
        sqe,
        fd,
        buf as *const c_void,
        nbytes,
        offset,
    );
    (*sqe).__bindgen_anon_4.buf_index = buf_index as __u16;
}

/// Prep readv_fixed operation
///
/// # Safety
/// Caller must ensure sqe and iovecs pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_readv_fixed(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    iovecs: *const iovec,
    nr_vecs: u32,
    offset: __u64,
    flags: c_int,
    buf_index: c_int,
) {
    io_uring_prep_readv2(sqe, fd, iovecs, nr_vecs, offset, flags);
    (*sqe).opcode = IORING_OP_READV_FIXED as __u8;
    (*sqe).__bindgen_anon_4.buf_index = buf_index as __u16;
}

/// Prep writev operation
///
/// # Safety
/// Caller must ensure sqe and iovecs pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_writev(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    iovecs: *const iovec,
    nr_vecs: u32,
    offset: __u64,
) {
    io_uring_prep_rw(
        IORING_OP_WRITEV as c_int,
        sqe,
        fd,
        iovecs as *const c_void,
        nr_vecs,
        offset,
    );
}

/// Prep writev2 operation with flags
///
/// # Safety
/// Caller must ensure sqe and iovecs pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_writev2(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    iovecs: *const iovec,
    nr_vecs: u32,
    offset: __u64,
    flags: c_int,
) {
    io_uring_prep_writev(sqe, fd, iovecs, nr_vecs, offset);
    (*sqe).__bindgen_anon_3.rw_flags = flags as u32;
}

/// Prep write_fixed operation
///
/// # Safety
/// Caller must ensure sqe and buf pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_write_fixed(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    buf: *const c_void,
    nbytes: u32,
    offset: __u64,
    buf_index: c_int,
) {
    io_uring_prep_rw(IORING_OP_WRITE_FIXED as c_int, sqe, fd, buf, nbytes, offset);
    (*sqe).__bindgen_anon_4.buf_index = buf_index as __u16;
}

/// Prep writev_fixed operation
///
/// # Safety
/// Caller must ensure sqe and iovecs pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_writev_fixed(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    iovecs: *const iovec,
    nr_vecs: u32,
    offset: __u64,
    flags: c_int,
    buf_index: c_int,
) {
    io_uring_prep_writev2(sqe, fd, iovecs, nr_vecs, offset, flags);
    (*sqe).opcode = IORING_OP_WRITEV_FIXED as __u8;
    (*sqe).__bindgen_anon_4.buf_index = buf_index as __u16;
}

/// Prep recvmsg operation
///
/// # Safety
/// Caller must ensure sqe and msg pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_recvmsg(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    msg: *mut msghdr,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_RECVMSG as c_int,
        sqe,
        fd,
        msg as *const c_void,
        1,
        0,
    );
    (*sqe).__bindgen_anon_3.msg_flags = flags;
}

/// Prep recvmsg_multishot operation
///
/// # Safety
/// Caller must ensure sqe and msg pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_recvmsg_multishot(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    msg: *mut msghdr,
    flags: u32,
) {
    io_uring_prep_recvmsg(sqe, fd, msg, flags);
    (*sqe).ioprio |= IORING_RECV_MULTISHOT as __u16;
}

/// Prep sendmsg operation
///
/// # Safety
/// Caller must ensure sqe and msg pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_sendmsg(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    msg: *const msghdr,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_SENDMSG as c_int,
        sqe,
        fd,
        msg as *const c_void,
        1,
        0,
    );
    (*sqe).__bindgen_anon_3.msg_flags = flags;
}

/// Prep poll_add operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_poll_add(sqe: *mut io_uring_sqe, fd: c_int, poll_mask: u32) {
    io_uring_prep_rw(
        IORING_OP_POLL_ADD as c_int,
        sqe,
        fd,
        core::ptr::null(),
        0,
        0,
    );
    (*sqe).__bindgen_anon_3.poll32_events = __io_uring_prep_poll_mask(poll_mask);
}

/// Prep poll_multishot operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_poll_multishot(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    poll_mask: u32,
) {
    io_uring_prep_poll_add(sqe, fd, poll_mask);
    (*sqe).len = IORING_POLL_ADD_MULTI;
}

/// Prep poll_remove operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_poll_remove(sqe: *mut io_uring_sqe, user_data: __u64) {
    io_uring_prep_rw(
        IORING_OP_POLL_REMOVE as c_int,
        sqe,
        -1,
        core::ptr::null(),
        0,
        0,
    );
    (*sqe).__bindgen_anon_2.addr = user_data;
}

/// Prep poll_update operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_poll_update(
    sqe: *mut io_uring_sqe,
    old_user_data: __u64,
    new_user_data: __u64,
    poll_mask: u32,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_POLL_REMOVE as c_int,
        sqe,
        -1,
        core::ptr::null(),
        flags,
        new_user_data,
    );
    (*sqe).__bindgen_anon_2.addr = old_user_data;
    (*sqe).__bindgen_anon_3.poll32_events = __io_uring_prep_poll_mask(poll_mask);
}

/// Prep fsync operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_fsync(sqe: *mut io_uring_sqe, fd: c_int, fsync_flags: u32) {
    io_uring_prep_rw(IORING_OP_FSYNC as c_int, sqe, fd, core::ptr::null(), 0, 0);
    (*sqe).__bindgen_anon_3.fsync_flags = fsync_flags;
}

/// Prep nop operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_nop(sqe: *mut io_uring_sqe) {
    io_uring_prep_rw(IORING_OP_NOP as c_int, sqe, -1, core::ptr::null(), 0, 0);
}

/// Prep nop128 operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_nop128(sqe: *mut io_uring_sqe) {
    io_uring_prep_rw(IORING_OP_NOP128 as c_int, sqe, -1, core::ptr::null(), 0, 0);
}

/// Prep timeout operation
///
/// # Safety
/// Caller must ensure sqe and ts pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_timeout(
    sqe: *mut io_uring_sqe,
    ts: *const __kernel_timespec,
    count: u32,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_TIMEOUT as c_int,
        sqe,
        -1,
        ts as *const c_void,
        1,
        count as __u64,
    );
    (*sqe).__bindgen_anon_3.timeout_flags = flags;
}

/// Prep timeout_remove operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_timeout_remove(
    sqe: *mut io_uring_sqe,
    user_data: __u64,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_TIMEOUT_REMOVE as c_int,
        sqe,
        -1,
        core::ptr::null(),
        0,
        0,
    );
    (*sqe).__bindgen_anon_2.addr = user_data;
    (*sqe).__bindgen_anon_3.timeout_flags = flags;
}

/// Prep timeout_update operation
///
/// # Safety
/// Caller must ensure sqe and ts pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_timeout_update(
    sqe: *mut io_uring_sqe,
    ts: *const __kernel_timespec,
    user_data: __u64,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_TIMEOUT_REMOVE as c_int,
        sqe,
        -1,
        core::ptr::null(),
        0,
        ts as usize as __u64,
    );
    (*sqe).__bindgen_anon_2.addr = user_data;
    (*sqe).__bindgen_anon_3.timeout_flags = flags | IORING_TIMEOUT_UPDATE;
}

/// Prep accept operation
///
/// # Safety
/// Caller must ensure sqe, addr, and addrlen pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_accept(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    addr: *mut sockaddr,
    addrlen: *mut socklen_t,
    flags: c_int,
) {
    io_uring_prep_rw(
        IORING_OP_ACCEPT as c_int,
        sqe,
        fd,
        addr as *const c_void,
        0,
        uring_ptr_to_u64(addrlen as *const c_void),
    );
    (*sqe).__bindgen_anon_3.accept_flags = flags as __u32;
}

/// Prep accept_direct operation
///
/// # Safety
/// Caller must ensure sqe, addr, and addrlen pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_accept_direct(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    addr: *mut sockaddr,
    addrlen: *mut socklen_t,
    flags: c_int,
    mut file_index: u32,
) {
    io_uring_prep_accept(sqe, fd, addr, addrlen, flags);
    // Offset by 1 for allocation
    if file_index == IORING_FILE_INDEX_ALLOC {
        file_index -= 1;
    }
    __io_uring_set_target_fixed_file(sqe, file_index);
}

/// Prep multishot_accept operation
///
/// # Safety
/// Caller must ensure sqe, addr, and addrlen pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_multishot_accept(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    addr: *mut sockaddr,
    addrlen: *mut socklen_t,
    flags: c_int,
) {
    io_uring_prep_accept(sqe, fd, addr, addrlen, flags);
    (*sqe).ioprio |= IORING_ACCEPT_MULTISHOT as __u16;
}

/// Prep multishot_accept_direct operation
///
/// # Safety
/// Caller must ensure sqe, addr, and addrlen pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_multishot_accept_direct(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    addr: *mut sockaddr,
    addrlen: *mut socklen_t,
    flags: c_int,
) {
    io_uring_prep_multishot_accept(sqe, fd, addr, addrlen, flags);
    __io_uring_set_target_fixed_file(sqe, IORING_FILE_INDEX_ALLOC - 1);
}

/// Prep cancel64 operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_cancel64(
    sqe: *mut io_uring_sqe,
    user_data: __u64,
    flags: c_int,
) {
    io_uring_prep_rw(
        IORING_OP_ASYNC_CANCEL as c_int,
        sqe,
        -1,
        core::ptr::null(),
        0,
        0,
    );
    (*sqe).__bindgen_anon_2.addr = user_data;
    (*sqe).__bindgen_anon_3.cancel_flags = flags as __u32;
}

/// Prep cancel operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_cancel(
    sqe: *mut io_uring_sqe,
    user_data: *const c_void,
    flags: c_int,
) {
    io_uring_prep_cancel64(sqe, user_data as usize as __u64, flags);
}

/// Prep cancel_fd operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_cancel_fd(sqe: *mut io_uring_sqe, fd: c_int, flags: u32) {
    io_uring_prep_rw(
        IORING_OP_ASYNC_CANCEL as c_int,
        sqe,
        fd,
        core::ptr::null(),
        0,
        0,
    );
    (*sqe).__bindgen_anon_3.cancel_flags = flags | IORING_ASYNC_CANCEL_FD;
}

/// Prep link_timeout operation
///
/// # Safety
/// Caller must ensure sqe and ts pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_link_timeout(
    sqe: *mut io_uring_sqe,
    ts: *const __kernel_timespec,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_LINK_TIMEOUT as c_int,
        sqe,
        -1,
        ts as *const c_void,
        1,
        0,
    );
    (*sqe).__bindgen_anon_3.timeout_flags = flags;
}

/// Prep connect operation
///
/// # Safety
/// Caller must ensure sqe and addr pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_connect(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    addr: *const sockaddr,
    addrlen: socklen_t,
) {
    io_uring_prep_rw(
        IORING_OP_CONNECT as c_int,
        sqe,
        fd,
        addr as *const c_void,
        0,
        addrlen as __u64,
    );
}

/// Prep bind operation
///
/// # Safety
/// Caller must ensure sqe and addr pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_bind(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    addr: *const sockaddr,
    addrlen: socklen_t,
) {
    io_uring_prep_rw(
        IORING_OP_BIND as c_int,
        sqe,
        fd,
        addr as *const c_void,
        0,
        addrlen as __u64,
    );
}

/// Prep listen operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_listen(sqe: *mut io_uring_sqe, fd: c_int, backlog: c_int) {
    io_uring_prep_rw(
        IORING_OP_LISTEN as c_int,
        sqe,
        fd,
        core::ptr::null(),
        backlog as u32,
        0,
    );
}

/// Prep epoll_wait operation
///
/// # Safety
/// Caller must ensure sqe and events pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_epoll_wait(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    events: *mut libc::epoll_event,
    maxevents: c_int,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_EPOLL_WAIT as c_int,
        sqe,
        fd,
        events as *const c_void,
        maxevents as u32,
        0,
    );
    (*sqe).__bindgen_anon_3.rw_flags = flags as u32;
}

/// Prep epoll_ctl operation
///
/// # Safety
/// Caller must ensure sqe and ev pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_epoll_ctl(
    sqe: *mut io_uring_sqe,
    epfd: c_int,
    fd: c_int,
    op: c_int,
    ev: *const libc::epoll_event,
) {
    io_uring_prep_rw(
        IORING_OP_EPOLL_CTL as c_int,
        sqe,
        epfd,
        ev as *const c_void,
        op as u32,
        fd as __u64,
    );
}

/// Prep files_update operation
///
/// # Safety
/// Caller must ensure sqe and fds pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_files_update(
    sqe: *mut io_uring_sqe,
    fds: *mut c_int,
    nr_fds: u32,
    offset: c_int,
) {
    io_uring_prep_rw(
        IORING_OP_FILES_UPDATE as c_int,
        sqe,
        -1,
        fds as *const c_void,
        nr_fds,
        offset as __u64,
    );
}

/// Prep fallocate operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_fallocate(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    mode: c_int,
    offset: __u64,
    len: __u64,
) {
    io_uring_prep_rw(
        IORING_OP_FALLOCATE as c_int,
        sqe,
        fd,
        core::ptr::null(),
        mode as u32,
        offset,
    );
    (*sqe).__bindgen_anon_2.addr = len;
}

/// Prep openat operation
///
/// # Safety
/// Caller must ensure sqe and path pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_openat(
    sqe: *mut io_uring_sqe,
    dfd: c_int,
    path: *const c_char,
    flags: c_int,
    mode: mode_t,
) {
    io_uring_prep_rw(
        IORING_OP_OPENAT as c_int,
        sqe,
        dfd,
        path as *const c_void,
        mode,
        0,
    );
    (*sqe).__bindgen_anon_3.open_flags = flags as __u32;
}

/// Prep openat_direct operation
///
/// # Safety
/// Caller must ensure sqe and path pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_openat_direct(
    sqe: *mut io_uring_sqe,
    dfd: c_int,
    path: *const c_char,
    flags: c_int,
    mode: mode_t,
    mut file_index: u32,
) {
    io_uring_prep_openat(sqe, dfd, path, flags, mode);
    // Offset by 1 for allocation
    if file_index == IORING_FILE_INDEX_ALLOC {
        file_index -= 1;
    }
    __io_uring_set_target_fixed_file(sqe, file_index);
}

/// Prep open operation
///
/// # Safety
/// Caller must ensure sqe and path pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_open(
    sqe: *mut io_uring_sqe,
    path: *const c_char,
    flags: c_int,
    mode: mode_t,
) {
    io_uring_prep_openat(sqe, libc::AT_FDCWD, path, flags, mode);
}

/// Prep open_direct operation
///
/// # Safety
/// Caller must ensure sqe and path pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_open_direct(
    sqe: *mut io_uring_sqe,
    path: *const c_char,
    flags: c_int,
    mode: mode_t,
    file_index: u32,
) {
    io_uring_prep_openat_direct(sqe, libc::AT_FDCWD, path, flags, mode, file_index);
}

/// Prep openat2 operation
///
/// # Safety
/// Caller must ensure sqe, path, and how pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_openat2(
    sqe: *mut io_uring_sqe,
    dfd: c_int,
    path: *const c_char,
    how: *const open_how,
) {
    io_uring_prep_rw(
        IORING_OP_OPENAT2 as c_int,
        sqe,
        dfd,
        path as *const c_void,
        core::mem::size_of::<open_how>() as u32,
        how as usize as __u64,
    );
}

/// Prep openat2_direct operation
///
/// # Safety
/// Caller must ensure sqe, path, and how pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_openat2_direct(
    sqe: *mut io_uring_sqe,
    dfd: c_int,
    path: *const c_char,
    how: *const open_how,
    mut file_index: u32,
) {
    io_uring_prep_openat2(sqe, dfd, path, how);
    // Offset by 1 for allocation
    if file_index == IORING_FILE_INDEX_ALLOC {
        file_index -= 1;
    }
    __io_uring_set_target_fixed_file(sqe, file_index);
}

/// Prep close operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_close(sqe: *mut io_uring_sqe, fd: c_int) {
    io_uring_prep_rw(IORING_OP_CLOSE as c_int, sqe, fd, core::ptr::null(), 0, 0);
}

/// Prep close_direct operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_close_direct(sqe: *mut io_uring_sqe, file_index: u32) {
    io_uring_prep_close(sqe, 0);
    __io_uring_set_target_fixed_file(sqe, file_index);
}

/// Prep read operation
///
/// # Safety
/// Caller must ensure sqe and buf pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_read(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    buf: *mut c_void,
    nbytes: u32,
    offset: __u64,
) {
    io_uring_prep_rw(
        IORING_OP_READ as c_int,
        sqe,
        fd,
        buf as *const c_void,
        nbytes,
        offset,
    );
}

/// Prep read_multishot operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_read_multishot(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    nbytes: u32,
    offset: __u64,
    buf_group: c_int,
) {
    io_uring_prep_rw(
        IORING_OP_READ_MULTISHOT as c_int,
        sqe,
        fd,
        core::ptr::null(),
        nbytes,
        offset,
    );
    (*sqe).__bindgen_anon_4.buf_group = buf_group as __u16;
    (*sqe).flags = IOSQE_BUFFER_SELECT as __u8;
}

/// Prep write operation
///
/// # Safety
/// Caller must ensure sqe and buf pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_write(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    buf: *const c_void,
    nbytes: u32,
    offset: __u64,
) {
    io_uring_prep_rw(IORING_OP_WRITE as c_int, sqe, fd, buf, nbytes, offset);
}

/// Prep statx operation
///
/// # Safety
/// Caller must ensure sqe, path, and statxbuf pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_statx(
    sqe: *mut io_uring_sqe,
    dfd: c_int,
    path: *const c_char,
    flags: c_int,
    mask: u32,
    statxbuf: *mut libc::statx,
) {
    io_uring_prep_rw(
        IORING_OP_STATX as c_int,
        sqe,
        dfd,
        path as *const c_void,
        mask,
        uring_ptr_to_u64(statxbuf as *const c_void),
    );
    (*sqe).__bindgen_anon_3.statx_flags = flags as __u32;
}

/// Prep fadvise operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_fadvise(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    offset: __u64,
    len: __u32,
    advice: c_int,
) {
    io_uring_prep_rw(
        IORING_OP_FADVISE as c_int,
        sqe,
        fd,
        core::ptr::null(),
        len,
        offset,
    );
    (*sqe).__bindgen_anon_3.fadvise_advice = advice as __u32;
}

/// Prep madvise operation
///
/// # Safety
/// Caller must ensure sqe and addr pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_madvise(
    sqe: *mut io_uring_sqe,
    addr: *mut c_void,
    length: __u32,
    advice: c_int,
) {
    io_uring_prep_rw(
        IORING_OP_MADVISE as c_int,
        sqe,
        -1,
        addr as *const c_void,
        length,
        0,
    );
    (*sqe).__bindgen_anon_3.fadvise_advice = advice as __u32;
}

/// Prep fadvise64 operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_fadvise64(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    offset: __u64,
    len: off_t,
    advice: c_int,
) {
    io_uring_prep_rw(
        IORING_OP_FADVISE as c_int,
        sqe,
        fd,
        core::ptr::null(),
        0,
        offset,
    );
    (*sqe).__bindgen_anon_2.addr = len as u64;
    (*sqe).__bindgen_anon_3.fadvise_advice = advice as __u32;
}

/// Prep madvise64 operation
///
/// # Safety
/// Caller must ensure sqe and addr pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_madvise64(
    sqe: *mut io_uring_sqe,
    addr: *mut c_void,
    length: off_t,
    advice: c_int,
) {
    io_uring_prep_rw(
        IORING_OP_MADVISE as c_int,
        sqe,
        -1,
        addr as *const c_void,
        0,
        length as u64,
    );
    (*sqe).__bindgen_anon_3.fadvise_advice = advice as __u32;
}

/// Prep send operation
///
/// # Safety
/// Caller must ensure sqe and buf pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_send(
    sqe: *mut io_uring_sqe,
    sockfd: c_int,
    buf: *const c_void,
    len: usize,
    flags: c_int,
) {
    io_uring_prep_rw(IORING_OP_SEND as c_int, sqe, sockfd, buf, len as u32, 0);
    (*sqe).__bindgen_anon_3.msg_flags = flags as __u32;
}

/// Prep send_bundle operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_send_bundle(
    sqe: *mut io_uring_sqe,
    sockfd: c_int,
    len: usize,
    flags: c_int,
) {
    io_uring_prep_send(sqe, sockfd, core::ptr::null(), len, flags);
    (*sqe).ioprio |= IORING_RECVSEND_BUNDLE as __u16;
}

/// Prep send_set_addr operation
///
/// # Safety
/// Caller must ensure sqe and dest_addr pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_send_set_addr(
    sqe: *mut io_uring_sqe,
    dest_addr: *const sockaddr,
    addr_len: __u16,
) {
    (*sqe).__bindgen_anon_1.addr2 = dest_addr as usize as u64;
    (*sqe).__bindgen_anon_5.__bindgen_anon_1.addr_len = addr_len;
}

/// Prep sendto operation
///
/// # Safety
/// Caller must ensure sqe, buf, and addr pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_sendto(
    sqe: *mut io_uring_sqe,
    sockfd: c_int,
    buf: *const c_void,
    len: usize,
    flags: c_int,
    addr: *const sockaddr,
    addrlen: socklen_t,
) {
    io_uring_prep_send(sqe, sockfd, buf, len, flags);
    io_uring_prep_send_set_addr(sqe, addr, addrlen as __u16);
}

/// Prep send_zc operation
///
/// # Safety
/// Caller must ensure sqe and buf pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_send_zc(
    sqe: *mut io_uring_sqe,
    sockfd: c_int,
    buf: *const c_void,
    len: usize,
    flags: c_int,
    zc_flags: u32,
) {
    io_uring_prep_rw(IORING_OP_SEND_ZC as c_int, sqe, sockfd, buf, len as u32, 0);
    (*sqe).__bindgen_anon_3.msg_flags = flags as __u32;
    (*sqe).ioprio = zc_flags as __u16;
}

/// Prep send_zc_fixed operation
///
/// # Safety
/// Caller must ensure sqe and buf pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_send_zc_fixed(
    sqe: *mut io_uring_sqe,
    sockfd: c_int,
    buf: *const c_void,
    len: usize,
    flags: c_int,
    zc_flags: u32,
    buf_index: u32,
) {
    io_uring_prep_send_zc(sqe, sockfd, buf, len, flags, zc_flags);
    (*sqe).ioprio |= IORING_RECVSEND_FIXED_BUF as __u16;
    (*sqe).__bindgen_anon_4.buf_index = buf_index as __u16;
}

/// Prep sendmsg_zc operation
///
/// # Safety
/// Caller must ensure sqe and msg pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_sendmsg_zc(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    msg: *const msghdr,
    flags: u32,
) {
    io_uring_prep_sendmsg(sqe, fd, msg, flags);
    (*sqe).opcode = IORING_OP_SENDMSG_ZC as __u8;
}

/// Prep sendmsg_zc_fixed operation
///
/// # Safety
/// Caller must ensure sqe and msg pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_sendmsg_zc_fixed(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    msg: *const msghdr,
    flags: u32,
    buf_index: u32,
) {
    io_uring_prep_sendmsg_zc(sqe, fd, msg, flags);
    (*sqe).ioprio |= IORING_RECVSEND_FIXED_BUF as __u16;
    (*sqe).__bindgen_anon_4.buf_index = buf_index as __u16;
}

/// Prep recv operation
///
/// # Safety
/// Caller must ensure sqe and buf pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_recv(
    sqe: *mut io_uring_sqe,
    sockfd: c_int,
    buf: *mut c_void,
    len: usize,
    flags: c_int,
) {
    io_uring_prep_rw(
        IORING_OP_RECV as c_int,
        sqe,
        sockfd,
        buf as *const c_void,
        len as u32,
        0,
    );
    (*sqe).__bindgen_anon_3.msg_flags = flags as __u32;
}

/// Prep recv_multishot operation
///
/// # Safety
/// Caller must ensure sqe and buf pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_recv_multishot(
    sqe: *mut io_uring_sqe,
    sockfd: c_int,
    buf: *mut c_void,
    len: usize,
    flags: c_int,
) {
    io_uring_prep_recv(sqe, sockfd, buf, len, flags);
    (*sqe).ioprio |= IORING_RECV_MULTISHOT as __u16;
}

/// Prep provide_buffers operation
///
/// # Safety
/// Caller must ensure sqe and addr pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_provide_buffers(
    sqe: *mut io_uring_sqe,
    addr: *mut c_void,
    len: c_int,
    nr: c_int,
    bgid: c_int,
    bid: c_int,
) {
    io_uring_prep_rw(
        IORING_OP_PROVIDE_BUFFERS as c_int,
        sqe,
        nr,
        addr as *const c_void,
        len as u32,
        bid as __u64,
    );
    (*sqe).__bindgen_anon_4.buf_group = bgid as __u16;
}

/// Prep remove_buffers operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_remove_buffers(
    sqe: *mut io_uring_sqe,
    nr: c_int,
    bgid: c_int,
) {
    io_uring_prep_rw(
        IORING_OP_REMOVE_BUFFERS as c_int,
        sqe,
        nr,
        core::ptr::null(),
        0,
        0,
    );
    (*sqe).__bindgen_anon_4.buf_group = bgid as __u16;
}

/// Prep shutdown operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_shutdown(sqe: *mut io_uring_sqe, fd: c_int, how: c_int) {
    io_uring_prep_rw(
        IORING_OP_SHUTDOWN as c_int,
        sqe,
        fd,
        core::ptr::null(),
        how as u32,
        0,
    );
}

/// Prep unlinkat operation
///
/// # Safety
/// Caller must ensure sqe and path pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_unlinkat(
    sqe: *mut io_uring_sqe,
    dfd: c_int,
    path: *const c_char,
    flags: c_int,
) {
    io_uring_prep_rw(
        IORING_OP_UNLINKAT as c_int,
        sqe,
        dfd,
        path as *const c_void,
        0,
        0,
    );
    (*sqe).__bindgen_anon_3.unlink_flags = flags as __u32;
}

/// Prep unlink operation
///
/// # Safety
/// Caller must ensure sqe and path pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_unlink(
    sqe: *mut io_uring_sqe,
    path: *const c_char,
    flags: c_int,
) {
    io_uring_prep_unlinkat(sqe, libc::AT_FDCWD, path, flags);
}

/// Prep renameat operation
///
/// # Safety
/// Caller must ensure sqe, oldpath, and newpath pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_renameat(
    sqe: *mut io_uring_sqe,
    olddfd: c_int,
    oldpath: *const c_char,
    newdfd: c_int,
    newpath: *const c_char,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_RENAMEAT as c_int,
        sqe,
        olddfd,
        oldpath as *const c_void,
        newdfd as u32,
        newpath as usize as __u64,
    );
    (*sqe).__bindgen_anon_3.rename_flags = flags;
}

/// Prep rename operation
///
/// # Safety
/// Caller must ensure sqe, oldpath, and newpath pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_rename(
    sqe: *mut io_uring_sqe,
    oldpath: *const c_char,
    newpath: *const c_char,
) {
    io_uring_prep_renameat(sqe, libc::AT_FDCWD, oldpath, libc::AT_FDCWD, newpath, 0);
}

/// Prep sync_file_range operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_sync_file_range(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    len: u32,
    offset: __u64,
    flags: c_int,
) {
    io_uring_prep_rw(
        IORING_OP_SYNC_FILE_RANGE as c_int,
        sqe,
        fd,
        core::ptr::null(),
        len,
        offset,
    );
    (*sqe).__bindgen_anon_3.sync_range_flags = flags as __u32;
}

/// Prep mkdirat operation
///
/// # Safety
/// Caller must ensure sqe and path pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_mkdirat(
    sqe: *mut io_uring_sqe,
    dfd: c_int,
    path: *const c_char,
    mode: mode_t,
) {
    io_uring_prep_rw(
        IORING_OP_MKDIRAT as c_int,
        sqe,
        dfd,
        path as *const c_void,
        mode,
        0,
    );
}

/// Prep mkdir operation
///
/// # Safety
/// Caller must ensure sqe and path pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_mkdir(
    sqe: *mut io_uring_sqe,
    path: *const c_char,
    mode: mode_t,
) {
    io_uring_prep_mkdirat(sqe, libc::AT_FDCWD, path, mode);
}

/// Prep symlinkat operation
///
/// # Safety
/// Caller must ensure sqe, target, and linkpath pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_symlinkat(
    sqe: *mut io_uring_sqe,
    target: *const c_char,
    newdirfd: c_int,
    linkpath: *const c_char,
) {
    io_uring_prep_rw(
        IORING_OP_SYMLINKAT as c_int,
        sqe,
        newdirfd,
        target as *const c_void,
        0,
        linkpath as usize as __u64,
    );
}

/// Prep symlink operation
///
/// # Safety
/// Caller must ensure sqe, target, and linkpath pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_symlink(
    sqe: *mut io_uring_sqe,
    target: *const c_char,
    linkpath: *const c_char,
) {
    io_uring_prep_symlinkat(sqe, target, libc::AT_FDCWD, linkpath);
}

/// Prep linkat operation
///
/// # Safety
/// Caller must ensure sqe, oldpath, and newpath pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_linkat(
    sqe: *mut io_uring_sqe,
    olddfd: c_int,
    oldpath: *const c_char,
    newdfd: c_int,
    newpath: *const c_char,
    flags: c_int,
) {
    io_uring_prep_rw(
        IORING_OP_LINKAT as c_int,
        sqe,
        olddfd,
        oldpath as *const c_void,
        newdfd as u32,
        newpath as usize as __u64,
    );
    (*sqe).__bindgen_anon_3.hardlink_flags = flags as __u32;
}

/// Prep link operation
///
/// # Safety
/// Caller must ensure sqe, oldpath, and newpath pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_link(
    sqe: *mut io_uring_sqe,
    oldpath: *const c_char,
    newpath: *const c_char,
    flags: c_int,
) {
    io_uring_prep_linkat(sqe, libc::AT_FDCWD, oldpath, libc::AT_FDCWD, newpath, flags);
}

/// Prep msg_ring operation with CQE flags
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_msg_ring_cqe_flags(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    len: u32,
    data: __u64,
    flags: u32,
    cqe_flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_MSG_RING as c_int,
        sqe,
        fd,
        core::ptr::null(),
        len,
        data,
    );
    (*sqe).__bindgen_anon_3.msg_ring_flags = IORING_MSG_RING_FLAGS_PASS | flags;
    (*sqe).__bindgen_anon_5.file_index = cqe_flags;
}

/// Prep msg_ring operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_msg_ring(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    len: u32,
    data: __u64,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_MSG_RING as c_int,
        sqe,
        fd,
        core::ptr::null(),
        len,
        data,
    );
    (*sqe).__bindgen_anon_3.msg_ring_flags = flags;
}

/// Prep msg_ring_fd operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_msg_ring_fd(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    source_fd: c_int,
    mut target_fd: c_int,
    data: __u64,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_MSG_RING as c_int,
        sqe,
        fd,
        IORING_MSG_SEND_FD as usize as *const c_void,
        0,
        data,
    );
    (*sqe).__bindgen_anon_6.__bindgen_anon_1.addr3 = source_fd as __u64;
    // Offset by 1 for allocation
    if target_fd as u32 == IORING_FILE_INDEX_ALLOC {
        target_fd -= 1;
    }
    __io_uring_set_target_fixed_file(sqe, target_fd as u32);
    (*sqe).__bindgen_anon_3.msg_ring_flags = flags;
}

/// Prep msg_ring_fd_alloc operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_msg_ring_fd_alloc(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    source_fd: c_int,
    data: __u64,
    flags: u32,
) {
    io_uring_prep_msg_ring_fd(
        sqe,
        fd,
        source_fd,
        IORING_FILE_INDEX_ALLOC as c_int,
        data,
        flags,
    );
}

/// Prep getxattr operation
///
/// # Safety
/// Caller must ensure sqe, name, value, and path pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_getxattr(
    sqe: *mut io_uring_sqe,
    name: *const c_char,
    value: *mut c_char,
    path: *const c_char,
    len: u32,
) {
    io_uring_prep_rw(
        IORING_OP_GETXATTR as c_int,
        sqe,
        0,
        name as *const c_void,
        len,
        value as usize as __u64,
    );
    (*sqe).__bindgen_anon_6.__bindgen_anon_1.addr3 = path as usize as __u64;
    (*sqe).__bindgen_anon_3.xattr_flags = 0;
}

/// Prep setxattr operation
///
/// # Safety
/// Caller must ensure sqe, name, value, and path pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_setxattr(
    sqe: *mut io_uring_sqe,
    name: *const c_char,
    value: *const c_char,
    path: *const c_char,
    flags: c_int,
    len: u32,
) {
    io_uring_prep_rw(
        IORING_OP_SETXATTR as c_int,
        sqe,
        0,
        name as *const c_void,
        len,
        value as usize as __u64,
    );
    (*sqe).__bindgen_anon_6.__bindgen_anon_1.addr3 = path as usize as __u64;
    (*sqe).__bindgen_anon_3.xattr_flags = flags as u32;
}

/// Prep fgetxattr operation
///
/// # Safety
/// Caller must ensure sqe, name, and value pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_fgetxattr(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    name: *const c_char,
    value: *mut c_char,
    len: u32,
) {
    io_uring_prep_rw(
        IORING_OP_FGETXATTR as c_int,
        sqe,
        fd,
        name as *const c_void,
        len,
        value as usize as __u64,
    );
    (*sqe).__bindgen_anon_3.xattr_flags = 0;
}

/// Prep fsetxattr operation
///
/// # Safety
/// Caller must ensure sqe, name, and value pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_fsetxattr(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    name: *const c_char,
    value: *const c_char,
    flags: c_int,
    len: u32,
) {
    io_uring_prep_rw(
        IORING_OP_FSETXATTR as c_int,
        sqe,
        fd,
        name as *const c_void,
        len,
        value as usize as __u64,
    );
    (*sqe).__bindgen_anon_3.xattr_flags = flags as u32;
}

/// Prep socket operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_socket(
    sqe: *mut io_uring_sqe,
    domain: c_int,
    sock_type: c_int,
    protocol: c_int,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_SOCKET as c_int,
        sqe,
        domain,
        core::ptr::null(),
        protocol as u32,
        sock_type as __u64,
    );
    (*sqe).__bindgen_anon_3.rw_flags = flags as u32;
}

/// Prep socket_direct operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_socket_direct(
    sqe: *mut io_uring_sqe,
    domain: c_int,
    sock_type: c_int,
    protocol: c_int,
    mut file_index: u32,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_SOCKET as c_int,
        sqe,
        domain,
        core::ptr::null(),
        protocol as u32,
        sock_type as __u64,
    );
    (*sqe).__bindgen_anon_3.rw_flags = flags as u32;
    // Offset by 1 for allocation
    if file_index == IORING_FILE_INDEX_ALLOC {
        file_index -= 1;
    }
    __io_uring_set_target_fixed_file(sqe, file_index);
}

/// Prep socket_direct_alloc operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_socket_direct_alloc(
    sqe: *mut io_uring_sqe,
    domain: c_int,
    sock_type: c_int,
    protocol: c_int,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_SOCKET as c_int,
        sqe,
        domain,
        core::ptr::null(),
        protocol as u32,
        sock_type as __u64,
    );
    (*sqe).__bindgen_anon_3.rw_flags = flags as u32;
    __io_uring_set_target_fixed_file(sqe, IORING_FILE_INDEX_ALLOC - 1);
}

/// Prep uring_cmd (internal helper)
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn __io_uring_prep_uring_cmd(
    sqe: *mut io_uring_sqe,
    op: c_int,
    cmd_op: __u32,
    fd: c_int,
) {
    (*sqe).opcode = op as __u8;
    (*sqe).fd = fd;
    (*sqe).__bindgen_anon_1.__bindgen_anon_1.cmd_op = cmd_op;
    (*sqe).__bindgen_anon_1.__bindgen_anon_1.__pad1 = 0;
    (*sqe).__bindgen_anon_2.addr = 0;
    (*sqe).len = 0;
}

/// Prep uring_cmd operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_uring_cmd(sqe: *mut io_uring_sqe, cmd_op: c_int, fd: c_int) {
    __io_uring_prep_uring_cmd(sqe, IORING_OP_URING_CMD as c_int, cmd_op as __u32, fd);
}

/// Prep uring_cmd128 operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_uring_cmd128(
    sqe: *mut io_uring_sqe,
    cmd_op: c_int,
    fd: c_int,
) {
    __io_uring_prep_uring_cmd(sqe, IORING_OP_URING_CMD128 as c_int, cmd_op as __u32, fd);
}

/// Prep cmd_sock operation
///
/// # Safety
/// Caller must ensure sqe and optval pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_cmd_sock(
    sqe: *mut io_uring_sqe,
    cmd_op: c_int,
    fd: c_int,
    level: c_int,
    optname: c_int,
    optval: *mut c_void,
    optlen: c_int,
) {
    io_uring_prep_uring_cmd(sqe, cmd_op, fd);
    (*sqe).__bindgen_anon_6.optval = optval as usize as u64;
    (*sqe).__bindgen_anon_2.__bindgen_anon_1.optname = optname as u32;
    (*sqe).__bindgen_anon_5.optlen = optlen as u32;
    (*sqe).__bindgen_anon_2.__bindgen_anon_1.level = level as u32;
}

/// Prep cmd_getsockname operation
///
/// # Safety
/// Caller must ensure sqe, sockaddr, and sockaddr_len pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_cmd_getsockname(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    sockaddr: *mut libc::sockaddr,
    sockaddr_len: *mut socklen_t,
    peer: c_int,
) {
    io_uring_prep_uring_cmd(sqe, SOCKET_URING_OP_GETSOCKNAME as c_int, fd);
    (*sqe).__bindgen_anon_2.addr = sockaddr as usize as __u64;
    (*sqe).__bindgen_anon_6.__bindgen_anon_1.addr3 = sockaddr_len as usize as __u64;
    (*sqe).__bindgen_anon_5.optlen = peer as u32;
}

/// Prep waitid operation
///
/// # Safety
/// Caller must ensure sqe and infop pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_waitid(
    sqe: *mut io_uring_sqe,
    idtype: libc::idtype_t,
    id: libc::id_t,
    infop: *mut siginfo_t,
    options: c_int,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_WAITID as c_int,
        sqe,
        id as c_int,
        core::ptr::null(),
        idtype as u32,
        0,
    );
    (*sqe).__bindgen_anon_3.waitid_flags = flags;
    (*sqe).__bindgen_anon_5.file_index = options as u32;
    (*sqe).__bindgen_anon_1.addr2 = infop as usize as u64;
}

/// Prep futex_wake operation
///
/// # Safety
/// Caller must ensure sqe and futex pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_futex_wake(
    sqe: *mut io_uring_sqe,
    futex: *const u32,
    val: u64,
    mask: u64,
    futex_flags: u32,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_FUTEX_WAKE as c_int,
        sqe,
        futex_flags as c_int,
        futex as *const c_void,
        0,
        val,
    );
    (*sqe).__bindgen_anon_3.futex_flags = flags;
    (*sqe).__bindgen_anon_6.__bindgen_anon_1.addr3 = mask;
}

/// Prep futex_wait operation
///
/// # Safety
/// Caller must ensure sqe and futex pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_futex_wait(
    sqe: *mut io_uring_sqe,
    futex: *const u32,
    val: u64,
    mask: u64,
    futex_flags: u32,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_FUTEX_WAIT as c_int,
        sqe,
        futex_flags as c_int,
        futex as *const c_void,
        0,
        val,
    );
    (*sqe).__bindgen_anon_3.futex_flags = flags;
    (*sqe).__bindgen_anon_6.__bindgen_anon_1.addr3 = mask;
}

/// Prep futex_waitv operation
///
/// # Safety
/// Caller must ensure sqe and futex pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_futex_waitv(
    sqe: *mut io_uring_sqe,
    futex: *const futex_waitv,
    nr_futex: u32,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_FUTEX_WAITV as c_int,
        sqe,
        0,
        futex as *const c_void,
        nr_futex,
        0,
    );
    (*sqe).__bindgen_anon_3.futex_flags = flags;
}

/// Prep fixed_fd_install operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_fixed_fd_install(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    flags: u32,
) {
    io_uring_prep_rw(
        IORING_OP_FIXED_FD_INSTALL as c_int,
        sqe,
        fd,
        core::ptr::null(),
        0,
        0,
    );
    (*sqe).flags = IOSQE_FIXED_FILE as __u8;
    (*sqe).__bindgen_anon_3.install_fd_flags = flags;
}

/// Prep ftruncate operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[cfg(target_env = "gnu")]
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_ftruncate(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    len: libc::loff_t,
) {
    io_uring_prep_rw(
        IORING_OP_FTRUNCATE as c_int,
        sqe,
        fd,
        core::ptr::null(),
        0,
        len as __u64,
    );
}

/// Prep cmd_discard operation
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_cmd_discard(
    sqe: *mut io_uring_sqe,
    fd: c_int,
    offset: u64,
    nbytes: u64,
) {
    io_uring_prep_uring_cmd(sqe, BLOCK_URING_CMD_DISCARD as c_int, fd);
    (*sqe).__bindgen_anon_2.addr = offset;
    (*sqe).__bindgen_anon_6.__bindgen_anon_1.addr3 = nbytes;
}

/// Prep pipe operation
///
/// # Safety
/// Caller must ensure sqe and fds pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_pipe(
    sqe: *mut io_uring_sqe,
    fds: *mut c_int,
    pipe_flags: c_int,
) {
    io_uring_prep_rw(IORING_OP_PIPE as c_int, sqe, 0, fds as *const c_void, 0, 0);
    (*sqe).__bindgen_anon_3.pipe_flags = pipe_flags as __u32;
}

/// Prep pipe_direct operation
///
/// # Safety
/// Caller must ensure sqe and fds pointers are valid
#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_prep_pipe_direct(
    sqe: *mut io_uring_sqe,
    fds: *mut c_int,
    pipe_flags: c_int,
    mut file_index: u32,
) {
    io_uring_prep_pipe(sqe, fds, pipe_flags);
    // Offset by 1 for allocation
    if file_index == IORING_FILE_INDEX_ALLOC {
        file_index -= 1;
    }
    __io_uring_set_target_fixed_file(sqe, file_index);
}

// Helper macro implementations for volatile operations
macro_rules! io_uring_READ_ONCE {
    ($var:expr) => {
        core::ptr::read_volatile(&$var)
    };
}

macro_rules! io_uring_WRITE_ONCE {
    ($var:expr, $val:expr) => {
        core::ptr::write_volatile(&mut $var, $val)
    };
}
