// SPDX-License-Identifier: MIT
// Original C file: src/queue.c
// Translated to Rust
// Date: 2026-01-31

//! io_uring queue operations
//!
//! This module handles submission and completion queue operations,
//! including submitting SQEs and retrieving CQEs.

#![allow(dead_code)]

use core::ffi::c_void;
use core::ptr;
use libc::{c_int, sigset_t};

use crate::arch::syscall_defs::*;
use crate::include::liburing::barrier::*;
use crate::include::liburing::io_uring::*;
use crate::include::*;
use crate::int_flags::*;

// Constant for liburing internal timeout marker
pub const LIBURING_UDATA_TIMEOUT: u64 = u64::MAX;

// _NSIG is typically 65 on Linux, /8 gives us 8 bytes for sigset
const NSIG_DIV_8: usize = 8;

/// Internal data structure for get_cqe operations
#[repr(C)]
struct GetData {
    submit: u32,
    wait_nr: u32,
    get_flags: u32,
    sz: c_int,
    has_ts: bool,
    arg: *mut c_void,
}

/// Check if SQ ring needs kernel enter
#[inline]
unsafe fn sq_ring_needs_enter(ring: *mut io_uring, submit: u32, flags: *mut u32) -> bool {
    if submit == 0 {
        return false;
    }

    if ((*ring).flags & IORING_SETUP_SQPOLL) == 0 {
        return true;
    }

    // Ensure the kernel can see the store to the SQ tail before we read
    // the flags.
    io_uring_smp_mb();

    if uring_unlikely((io_uring_read_once_u32((*ring).sq.kflags) & IORING_SQ_NEED_WAKEUP) != 0) {
        *flags |= IORING_ENTER_SQ_WAKEUP;
        return true;
    }

    false
}

/// Check if CQ ring needs flush
#[inline]
unsafe fn cq_ring_needs_flush(ring: *const io_uring) -> bool {
    (io_uring_read_once_u32((*ring).sq.kflags) & (IORING_SQ_CQ_OVERFLOW | IORING_SQ_TASKRUN)) != 0
}

/// Check if CQ ring needs kernel enter
#[inline]
unsafe fn cq_ring_needs_enter(ring: *const io_uring) -> bool {
    (((*ring).int_flags & INT_FLAG_CQ_ENTER) != 0) || cq_ring_needs_flush(ring)
}

/// Branch prediction hint: unlikely
#[inline(always)]
fn uring_unlikely(cond: bool) -> bool {
    #[cfg(feature = "nightly")]
    {
        core::intrinsics::unlikely(cond)
    }
    #[cfg(not(feature = "nightly"))]
    {
        cond
    }
}

// Import inline functions from include/mod.rs
use crate::include::{
    __io_uring_peek_cqe,
    io_uring_cq_ready,
    io_uring_get_sqe,
};

unsafe fn io_uring_prep_timeout(
    _sqe: *mut io_uring_sqe,
    _ts: *mut __kernel_timespec,
    _wait_nr: u32,
    _flags: u32,
) {
    // Stub
}

unsafe fn liburing_sanitize_ring(_ring: *mut io_uring) {
    // Stub - will be implemented in sanitize module
}

/// Internal CQE retrieval function
unsafe fn _io_uring_get_cqe(
    ring: *mut io_uring,
    cqe_ptr: *mut *mut io_uring_cqe,
    data: *mut GetData,
) -> c_int {
    let mut cqe: *mut io_uring_cqe = ptr::null_mut();
    let mut looped = false;
    let mut err = 0;

    loop {
        let mut need_enter = false;
        let mut flags = ring_enter_flags(ring) as u32;
        let mut nr_available: u32 = 0;
        let mut ret: c_int;

        ret = __io_uring_peek_cqe(ring, &mut cqe, &mut nr_available);
        if ret != 0 {
            if err == 0 {
                err = ret;
            }
            break;
        }

        if cqe.is_null() && (*data).wait_nr == 0 && (*data).submit == 0 {
            // If we already looped once, we already entered
            // the kernel. Since there's nothing to submit or
            // wait for, don't keep retrying.
            if looped || !cq_ring_needs_enter(ring) {
                if err == 0 {
                    err = -libc::EAGAIN;
                }
                break;
            }
            need_enter = true;
        }

        if (*data).wait_nr > nr_available || need_enter {
            flags |= IORING_ENTER_GETEVENTS | (*data).get_flags;
            need_enter = true;
        }

        if sq_ring_needs_enter(ring, (*data).submit, &mut flags) {
            need_enter = true;
        }

        if !need_enter {
            break;
        }

        if looped && (*data).has_ts {
            let arg = (*data).arg as *mut io_uring_getevents_arg;
            if cqe.is_null() && !(*arg).ts == 0 && err == 0 {
                err = -libc::ETIME;
            }
            break;
        }

        ret = __sys_io_uring_enter2(
            (*ring).enter_ring_fd as u32,
            (*data).submit,
            (*data).wait_nr,
            flags,
            (*data).arg,
            (*data).sz as usize,
        );

        if ret < 0 {
            if err == 0 {
                err = ret;
            }
            break;
        }

        (*data).submit = (*data).submit.saturating_sub(ret as u32);
        if !cqe.is_null() {
            break;
        }

        if !looped {
            looped = true;
            err = ret;
        }
    }

    *cqe_ptr = cqe;
    err
}

/// Get CQE with submission and wait parameters
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn __io_uring_get_cqe(
    ring: *mut io_uring,
    cqe_ptr: *mut *mut io_uring_cqe,
    submit: u32,
    wait_nr: u32,
    sigmask: *mut sigset_t,
) -> c_int {
    let mut data = GetData {
        submit,
        wait_nr,
        get_flags: 0,
        sz: NSIG_DIV_8 as c_int,
        has_ts: false,
        arg: sigmask as *mut c_void,
    };

    _io_uring_get_cqe(ring, cqe_ptr, &mut data)
}

/// Wait for a number of completion queue events
///
/// # Safety
/// Caller must ensure all pointers are valid
//#[inline]
#[no_mangle]
pub unsafe extern "C" fn io_uring_wait_cqe_nr(
    ring: *mut io_uring,
    cqe_ptr: *mut *mut io_uring_cqe,
    wait_nr: u32,
) -> c_int {
    __io_uring_get_cqe(ring, cqe_ptr, 0, wait_nr, ptr::null_mut())
}

/// Get events from completion queue
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_get_events(ring: *mut io_uring) -> c_int {
    let flags = (IORING_ENTER_GETEVENTS | ring_enter_flags(ring)) as u32;
    __sys_io_uring_enter((*ring).enter_ring_fd as u32, 0, 0, flags, ptr::null_mut())
}

/// Internal peek batch CQEs
unsafe fn io_uring_peek_batch_cqe_(
    ring: *mut io_uring,
    cqes: *mut *mut io_uring_cqe,
    count: *mut u32,
) -> bool {
    let ready = io_uring_cq_ready(ring);
    if ready == 0 {
        return false;
    }

    let shift = io_uring_cqe_shift(ring);
    let mut head = io_uring_read_once_u32((*ring).cq.khead);
    let mask = (*ring).cq.ring_mask;

    if ready < *count {
        *count = ready;
    }

    let last = head + *count;
    let mut cqes_ptr = cqes;

    while head != last {
        *cqes_ptr = &mut *(*ring).cq.cqes.offset(((head & mask) << shift) as isize);
        cqes_ptr = cqes_ptr.offset(1);
        head += 1;
    }

    true
}

/// Peek batch of CQEs
///
/// # Safety
/// Caller must ensure all pointers are valid and cqes array has sufficient size
#[no_mangle]
pub unsafe extern "C" fn io_uring_peek_batch_cqe(
    ring: *mut io_uring,
    cqes: *mut *mut io_uring_cqe,
    mut count: u32,
) -> u32 {
    if io_uring_peek_batch_cqe_(ring, cqes, &mut count) {
        return count;
    }

    if !cq_ring_needs_flush(ring) {
        return 0;
    }

    io_uring_get_events(ring);
    if !io_uring_peek_batch_cqe_(ring, cqes, &mut count) {
        return 0;
    }

    count
}

/// Flush SQ to kernel
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn __io_uring_flush_sq(ring: *mut io_uring) -> u32 {
    let sq = &mut (*ring).sq;
    let tail = sq.sqe_tail;

    // With IORING_SETUP_SQ_REWIND, the kernel ignores the SQ head / tail
    // and submits entries from the beginning of the queue.
    if ((*ring).flags & IORING_SETUP_SQ_REWIND) != 0 {
        sq.sqe_tail = 0;
        return tail;
    }

    if sq.sqe_head != tail {
        sq.sqe_head = tail;
        // Ensure kernel sees the SQE updates before the tail update.
        if ((*ring).flags & IORING_SETUP_SQPOLL) == 0 {
            io_uring_write_once_u32(sq.ktail, tail);
        } else {
            io_uring_smp_store_release_u32(sq.ktail, tail);
        }
    }

    // This load needs to be atomic, since sq->khead is written concurrently
    // by the kernel.
    tail - io_uring_read_once_u32(sq.khead)
}

/// Wait for CQEs with timeout (new method using EXT_ARG)
unsafe fn io_uring_wait_cqes_new(
    ring: *mut io_uring,
    cqe_ptr: *mut *mut io_uring_cqe,
    wait_nr: u32,
    ts: *mut __kernel_timespec,
    min_wait_usec: u32,
    sigmask: *mut sigset_t,
) -> c_int {
    let mut arg = io_uring_getevents_arg {
        sigmask: sigmask as u64,
        sigmask_sz: NSIG_DIV_8 as u32,
        ts: ts as u64,
        min_wait_usec: if min_wait_usec != 0 && ((*ring).features & IORING_FEAT_MIN_TIMEOUT) != 0 {
            min_wait_usec
        } else {
            0
        },
    };

    let mut data = GetData {
        submit: 0,
        wait_nr,
        get_flags: IORING_ENTER_EXT_ARG,
        sz: core::mem::size_of::<io_uring_getevents_arg>() as c_int,
        has_ts: !ts.is_null(),
        arg: &mut arg as *mut _ as *mut c_void,
    };

    _io_uring_get_cqe(ring, cqe_ptr, &mut data)
}

/// Submit timeout SQE
unsafe fn __io_uring_submit_timeout(
    ring: *mut io_uring,
    wait_nr: u32,
    ts: *mut __kernel_timespec,
) -> c_int {
    let mut sqe = io_uring_get_sqe(ring);
    if sqe.is_null() {
        let ret = io_uring_submit(ring);
        if ret < 0 {
            return ret;
        }
        sqe = io_uring_get_sqe(ring);
        if sqe.is_null() {
            return -libc::EAGAIN;
        }
    }

    io_uring_prep_timeout(sqe, ts, wait_nr, 0);
    (*sqe).user_data = LIBURING_UDATA_TIMEOUT;
    __io_uring_flush_sq(ring) as c_int
}

/// Wait for CQEs with timeout
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_wait_cqes(
    ring: *mut io_uring,
    cqe_ptr: *mut *mut io_uring_cqe,
    wait_nr: u32,
    ts: *mut __kernel_timespec,
    sigmask: *mut sigset_t,
) -> c_int {
    let mut to_submit = 0;

    if !ts.is_null() {
        if ((*ring).features & IORING_FEAT_EXT_ARG) != 0 {
            return io_uring_wait_cqes_new(ring, cqe_ptr, wait_nr, ts, 0, sigmask);
        }
        to_submit = __io_uring_submit_timeout(ring, wait_nr, ts);
        if to_submit < 0 {
            return to_submit;
        }
    }

    __io_uring_get_cqe(ring, cqe_ptr, to_submit as u32, wait_nr, sigmask)
}

/// Wait for CQEs with minimum timeout
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_wait_cqes_min_timeout(
    ring: *mut io_uring,
    cqe_ptr: *mut *mut io_uring_cqe,
    wait_nr: u32,
    ts: *mut __kernel_timespec,
    min_wait_usec: u32,
    sigmask: *mut sigset_t,
) -> c_int {
    io_uring_wait_cqes_new(ring, cqe_ptr, wait_nr, ts, min_wait_usec, sigmask)
}

/// Submit and wait with registered wait region
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_submit_and_wait_reg(
    ring: *mut io_uring,
    cqe_ptr: *mut *mut io_uring_cqe,
    wait_nr: u32,
    reg_index: c_int,
) -> c_int {
    let offset = (reg_index as usize) * core::mem::size_of::<io_uring_reg_wait>();

    let mut data = GetData {
        submit: __io_uring_flush_sq(ring),
        wait_nr,
        get_flags: IORING_ENTER_EXT_ARG | IORING_ENTER_EXT_ARG_REG,
        sz: core::mem::size_of::<io_uring_reg_wait>() as c_int,
        has_ts: true,
        arg: offset as *mut c_void,
    };

    if ((*ring).features & IORING_FEAT_EXT_ARG) == 0 {
        return -libc::EINVAL;
    }

    _io_uring_get_cqe(ring, cqe_ptr, &mut data)
}

/// Internal submit and wait with timeout
unsafe fn __io_uring_submit_and_wait_timeout(
    ring: *mut io_uring,
    cqe_ptr: *mut *mut io_uring_cqe,
    wait_nr: u32,
    ts: *mut __kernel_timespec,
    min_wait: u32,
    sigmask: *mut sigset_t,
) -> c_int {
    let to_submit: c_int;

    if !ts.is_null() {
        if ((*ring).features & IORING_FEAT_EXT_ARG) != 0 {
            let mut arg = io_uring_getevents_arg {
                sigmask: sigmask as u64,
                sigmask_sz: NSIG_DIV_8 as u32,
                min_wait_usec: min_wait,
                ts: ts as u64,
            };

            let mut data = GetData {
                submit: __io_uring_flush_sq(ring),
                wait_nr,
                get_flags: IORING_ENTER_EXT_ARG,
                sz: core::mem::size_of::<io_uring_getevents_arg>() as c_int,
                has_ts: !ts.is_null(),
                arg: &mut arg as *mut _ as *mut c_void,
            };

            return _io_uring_get_cqe(ring, cqe_ptr, &mut data);
        }

        to_submit = __io_uring_submit_timeout(ring, wait_nr, ts);
        if to_submit < 0 {
            return to_submit;
        }
    } else {
        to_submit = __io_uring_flush_sq(ring) as c_int;
    }

    __io_uring_get_cqe(ring, cqe_ptr, to_submit as u32, wait_nr, sigmask)
}

/// Submit and wait with minimum timeout
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_submit_and_wait_min_timeout(
    ring: *mut io_uring,
    cqe_ptr: *mut *mut io_uring_cqe,
    wait_nr: u32,
    ts: *mut __kernel_timespec,
    min_wait: u32,
    sigmask: *mut sigset_t,
) -> c_int {
    if ((*ring).features & IORING_FEAT_MIN_TIMEOUT) == 0 {
        return -libc::EINVAL;
    }
    __io_uring_submit_and_wait_timeout(ring, cqe_ptr, wait_nr, ts, min_wait, sigmask)
}

/// Submit and wait with timeout
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_submit_and_wait_timeout(
    ring: *mut io_uring,
    cqe_ptr: *mut *mut io_uring_cqe,
    wait_nr: u32,
    ts: *mut __kernel_timespec,
    sigmask: *mut sigset_t,
) -> c_int {
    __io_uring_submit_and_wait_timeout(ring, cqe_ptr, wait_nr, ts, 0, sigmask)
}

/// Wait for single CQE with timeout
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_wait_cqe_timeout(
    ring: *mut io_uring,
    cqe_ptr: *mut *mut io_uring_cqe,
    ts: *mut __kernel_timespec,
) -> c_int {
    io_uring_wait_cqes(ring, cqe_ptr, 1, ts, ptr::null_mut())
}

/// Internal submit function
unsafe fn __io_uring_submit(
    ring: *mut io_uring,
    submitted: u32,
    wait_nr: u32,
    getevents: bool,
) -> c_int {
    let cq_needs_enter = getevents || wait_nr != 0 || cq_ring_needs_enter(ring);
    let mut flags = ring_enter_flags(ring) as u32;
    let ret: c_int;

    liburing_sanitize_ring(ring);

    if sq_ring_needs_enter(ring, submitted, &mut flags) || cq_needs_enter {
        if cq_needs_enter {
            flags |= IORING_ENTER_GETEVENTS;
        }

        ret = __sys_io_uring_enter(
            (*ring).enter_ring_fd as u32,
            submitted,
            wait_nr,
            flags,
            ptr::null_mut(),
        );
    } else {
        ret = submitted as c_int;
    }

    ret
}

/// Internal submit and wait
unsafe fn __io_uring_submit_and_wait(ring: *mut io_uring, wait_nr: u32) -> c_int {
    __io_uring_submit(ring, __io_uring_flush_sq(ring), wait_nr, false)
}

/// Submit SQEs to kernel
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_submit(ring: *mut io_uring) -> c_int {
    __io_uring_submit_and_wait(ring, 0)
}

/// Submit SQEs and wait for completions
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_submit_and_wait(ring: *mut io_uring, wait_nr: u32) -> c_int {
    __io_uring_submit_and_wait(ring, wait_nr)
}

/// Submit and get events
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_submit_and_get_events(ring: *mut io_uring) -> c_int {
    __io_uring_submit(ring, __io_uring_flush_sq(ring), 0, true)
}

/// Wait for SQ space
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn __io_uring_sqring_wait(ring: *mut io_uring) -> c_int {
    let flags = (IORING_ENTER_SQ_WAIT | ring_enter_flags(ring)) as u32;
    __sys_io_uring_enter((*ring).enter_ring_fd as u32, 0, 0, flags, ptr::null_mut())
}
