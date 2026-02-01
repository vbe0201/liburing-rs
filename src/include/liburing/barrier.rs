// SPDX-License-Identifier: MIT
// Memory barrier primitives for io_uring
// Rust translation of barrier.h

/*
From the kernel documentation file refcount-vs-atomic.rst:

A RELEASE memory ordering guarantees that all prior loads and
stores (all po-earlier instructions) on the same CPU are completed
before the operation. It also guarantees that all po-earlier
stores on the same CPU and all propagated stores from other CPUs
must propagate to all other CPUs before the release operation
(A-cumulative property). This is implemented using smp_store_release.

An ACQUIRE memory ordering guarantees that all post loads and
stores (all po-later instructions) on the same CPU are
completed after the acquire operation. It also guarantees that all
po-later stores on the same CPU must propagate to all other CPUs
after the acquire operation executes. This is implemented using
smp_acquire__after_ctrl_dep.
*/

use core::sync::atomic::{fence, Ordering, AtomicU32, AtomicU16, AtomicU64};

/// Write a value once with relaxed memory ordering
#[inline(always)]
pub unsafe fn io_uring_write_once_u32(var: *mut u32, val: u32) {
    let atomic = &*(var as *const AtomicU32);
    atomic.store(val, Ordering::Relaxed);
}

/// Write a value once with relaxed memory ordering (u16)
#[inline(always)]
pub unsafe fn io_uring_write_once_u16(var: *mut u16, val: u16) {
    let atomic = &*(var as *const AtomicU16);
    atomic.store(val, Ordering::Relaxed);
}

/// Write a value once with relaxed memory ordering (u64)
#[inline(always)]
pub unsafe fn io_uring_write_once_u64(var: *mut u64, val: u64) {
    let atomic = &*(var as *const AtomicU64);
    atomic.store(val, Ordering::Relaxed);
}

/// Read a value once with relaxed memory ordering
#[inline(always)]
pub unsafe fn io_uring_read_once_u32(var: *const u32) -> u32 {
    let atomic = &*(var as *const AtomicU32);
    atomic.load(Ordering::Relaxed)
}

/// Read a value once with relaxed memory ordering (u16)
#[inline(always)]
pub unsafe fn io_uring_read_once_u16(var: *const u16) -> u16 {
    let atomic = &*(var as *const AtomicU16);
    atomic.load(Ordering::Relaxed)
}

/// Read a value once with relaxed memory ordering (u64)
#[inline(always)]
pub unsafe fn io_uring_read_once_u64(var: *const u64) -> u64 {
    let atomic = &*(var as *const AtomicU64);
    atomic.load(Ordering::Relaxed)
}

/// Store with release memory ordering
#[inline(always)]
pub unsafe fn io_uring_smp_store_release_u32(p: *mut u32, v: u32) {
    let atomic = &*(p as *const AtomicU32);
    atomic.store(v, Ordering::Release);
}

/// Store with release memory ordering (u16)
#[inline(always)]
pub unsafe fn io_uring_smp_store_release_u16(p: *mut u16, v: u16) {
    let atomic = &*(p as *const AtomicU16);
    atomic.store(v, Ordering::Release);
}

/// Store with release memory ordering (u64)
#[inline(always)]
pub unsafe fn io_uring_smp_store_release_u64(p: *mut u64, v: u64) {
    let atomic = &*(p as *const AtomicU64);
    atomic.store(v, Ordering::Release);
}

/// Load with acquire memory ordering
#[inline(always)]
pub unsafe fn io_uring_smp_load_acquire_u32(p: *const u32) -> u32 {
    let atomic = &*(p as *const AtomicU32);
    atomic.load(Ordering::Acquire)
}

/// Load with acquire memory ordering (u16)
#[inline(always)]
pub unsafe fn io_uring_smp_load_acquire_u16(p: *const u16) -> u16 {
    let atomic = &*(p as *const AtomicU16);
    atomic.load(Ordering::Acquire)
}

/// Load with acquire memory ordering (u64)
#[inline(always)]
pub unsafe fn io_uring_smp_load_acquire_u64(p: *const u64) -> u64 {
    let atomic = &*(p as *const AtomicU64);
    atomic.load(Ordering::Acquire)
}

/// Full memory barrier (sequential consistency)
#[inline(always)]
pub fn io_uring_smp_mb() {
    fence(Ordering::SeqCst);
}

// Generic wrappers that dispatch to type-specific functions
// These match the C macro-based API

#[inline(always)]
pub unsafe fn io_uring_smp_store_release(p: *mut u32, v: u32) {
    io_uring_smp_store_release_u32(p, v);
}

#[inline(always)]
pub unsafe fn io_uring_smp_load_acquire(p: *const u32) -> u32 {
    io_uring_smp_load_acquire_u32(p)
}
