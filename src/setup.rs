// SPDX-License-Identifier: MIT
// Original C file: src/setup.c
// Translated to Rust
// Date: 2026-01-31

//! io_uring setup and initialization functions
//!
//! This module handles the setup, initialization, and teardown of io_uring
//! instances, including memory mapping, buffer ring setup, and resource management.

#![allow(dead_code)]

use core::ffi::c_void;
use core::ptr;
use libc::{c_int, ssize_t};

use crate::include::*;
use crate::arch::syscall_defs::*;
use crate::syscall_h::{PTR_ERR, IS_ERR};
use crate::int_flags::*;

// Import get_page_size from the appropriate architecture module
#[cfg(target_arch = "x86_64")]
use crate::arch::x86::lib::get_page_size;

#[cfg(target_arch = "aarch64")]
use crate::arch::aarch64::lib::get_page_size;

#[cfg(target_arch = "riscv64")]
use crate::arch::riscv64::lib::get_page_size;

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "riscv64")))]
use crate::arch::generic::lib::get_page_size;

// Constants
const KERN_MAX_ENTRIES: u32 = 32768;
const KERN_MAX_CQ_ENTRIES: u32 = 2 * KERN_MAX_ENTRIES;
const KRING_SIZE: usize = 64;

/// Find last set bit (equivalent to C __fls)
#[inline]
fn __fls(x: i32) -> i32 {
    if x == 0 {
        return 0;
    }
    // __builtin_clz counts leading zeros
    // For a 32-bit int, total bits = 32
    // FLS = total_bits - leading_zeros
    8 * core::mem::size_of::<i32>() as i32 - x.leading_zeros() as i32
}

/// Round up to next power of 2
#[inline]
fn roundup_pow2(depth: u32) -> u32 {
    1u32 << __fls((depth - 1) as i32)
}

/// Calculate SQ and CQ entry counts based on requested entries
///
/// # Safety
/// Caller must ensure p is a valid pointer
unsafe fn get_sq_cq_entries(
    entries: u32,
    p: *mut io_uring_params,
    sq: *mut u32,
    cq: *mut u32,
) -> c_int {
    let mut entries = entries;
    let mut cq_entries: u32;

    if entries == 0 {
        return -libc::EINVAL;
    }

    if entries > KERN_MAX_ENTRIES {
        if ((*p).flags & IORING_SETUP_CLAMP) == 0 {
            return -libc::EINVAL;
        }
        entries = KERN_MAX_ENTRIES;
    }

    entries = roundup_pow2(entries);

    if ((*p).flags & IORING_SETUP_CQSIZE) != 0 {
        if (*p).cq_entries == 0 {
            return -libc::EINVAL;
        }
        cq_entries = (*p).cq_entries;
        if cq_entries > KERN_MAX_CQ_ENTRIES {
            if ((*p).flags & IORING_SETUP_CLAMP) == 0 {
                return -libc::EINVAL;
            }
            cq_entries = KERN_MAX_CQ_ENTRIES;
        }
        cq_entries = roundup_pow2(cq_entries);
        if cq_entries < entries {
            return -libc::EINVAL;
        }
    } else {
        cq_entries = 2 * entries;
    }

    *sq = entries;
    *cq = cq_entries;
    0
}

/// Calculate size of SQE array based on parameters
#[inline]
unsafe fn params_sqes_size(p: *const io_uring_params, sqes: u32) -> usize {
    let sqes = sqes << io_uring_sqe_shift_from_flags((*p).flags);
    (sqes as usize) * core::mem::size_of::<io_uring_sqe>()
}

/// Calculate size of CQE array based on parameters
#[inline]
unsafe fn params_cq_size(p: *const io_uring_params, cqes: u32) -> usize {
    let cqes = cqes << io_uring_cqe_shift_from_flags((*p).flags);
    (cqes as usize) * core::mem::size_of::<io_uring_cqe>()
}

/// Unmap io_uring ring memory
///
/// # Safety
/// Caller must ensure sq and cq pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_unmap_rings(
    sq: *mut io_uring_sq,
    cq: *mut io_uring_cq,
) {
    if (*sq).ring_sz != 0 {
        __sys_munmap((*sq).ring_ptr, (*sq).ring_sz);
    }
    if !(*cq).ring_ptr.is_null() && (*cq).ring_sz != 0 && (*cq).ring_ptr != (*sq).ring_ptr {
        __sys_munmap((*cq).ring_ptr, (*cq).ring_sz);
    }
}

/// Setup ring structure pointers based on kernel offsets
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_setup_ring_pointers(
    p: *mut io_uring_params,
    sq: *mut io_uring_sq,
    cq: *mut io_uring_cq,
) {
    // Setup SQ pointers
    (*sq).khead = ((*sq).ring_ptr as usize + (*p).sq_off.head as usize) as *mut u32;
    (*sq).ktail = ((*sq).ring_ptr as usize + (*p).sq_off.tail as usize) as *mut u32;
    (*sq).kring_mask = ((*sq).ring_ptr as usize + (*p).sq_off.ring_mask as usize) as *mut u32;
    (*sq).kring_entries = ((*sq).ring_ptr as usize + (*p).sq_off.ring_entries as usize) as *mut u32;
    (*sq).kflags = ((*sq).ring_ptr as usize + (*p).sq_off.flags as usize) as *mut u32;
    (*sq).kdropped = ((*sq).ring_ptr as usize + (*p).sq_off.dropped as usize) as *mut u32;

    if ((*p).flags & IORING_SETUP_NO_SQARRAY) == 0 {
        (*sq).array = ((*sq).ring_ptr as usize + (*p).sq_off.array as usize) as *mut u32;
    }

    // Setup CQ pointers
    (*cq).khead = ((*cq).ring_ptr as usize + (*p).cq_off.head as usize) as *mut u32;
    (*cq).ktail = ((*cq).ring_ptr as usize + (*p).cq_off.tail as usize) as *mut u32;
    (*cq).kring_mask = ((*cq).ring_ptr as usize + (*p).cq_off.ring_mask as usize) as *mut u32;
    (*cq).kring_entries = ((*cq).ring_ptr as usize + (*p).cq_off.ring_entries as usize) as *mut u32;
    (*cq).koverflow = ((*cq).ring_ptr as usize + (*p).cq_off.overflow as usize) as *mut u32;
    (*cq).cqes = ((*cq).ring_ptr as usize + (*p).cq_off.cqes as usize) as *mut io_uring_cqe;

    if (*p).cq_off.flags != 0 {
        (*cq).kflags = ((*cq).ring_ptr as usize + (*p).cq_off.flags as usize) as *mut u32;
    }

    // Copy cached values
    (*sq).ring_mask = *(*sq).kring_mask;
    (*sq).ring_entries = *(*sq).kring_entries;
    (*cq).ring_mask = *(*cq).kring_mask;
    (*cq).ring_entries = *(*cq).kring_entries;
}

/// Memory map io_uring rings
///
/// # Safety
/// Caller must ensure all pointers are valid and fd is a valid io_uring fd
#[no_mangle]
pub unsafe extern "C" fn io_uring_mmap(
    fd: c_int,
    p: *mut io_uring_params,
    sq: *mut io_uring_sq,
    cq: *mut io_uring_cq,
) -> c_int {
    let sqes_sz: usize;
    let ret: c_int;

    (*sq).ring_sz = (*p).sq_off.array as usize +
                    ((*p).sq_entries as usize) * core::mem::size_of::<u32>();
    (*cq).ring_sz = (*p).cq_off.cqes as usize +
                    params_cq_size(p, (*p).cq_entries);

    if ((*p).features & IORING_FEAT_SINGLE_MMAP) != 0 {
        if (*cq).ring_sz > (*sq).ring_sz {
            (*sq).ring_sz = (*cq).ring_sz;
        }
        (*cq).ring_sz = (*sq).ring_sz;
    }

    (*sq).ring_ptr = __sys_mmap(
        ptr::null_mut(),
        (*sq).ring_sz,
        libc::PROT_READ | libc::PROT_WRITE,
        libc::MAP_SHARED | libc::MAP_POPULATE,
        fd,
        IORING_OFF_SQ_RING as i64,
    );

    if IS_ERR((*sq).ring_ptr) {
        return PTR_ERR((*sq).ring_ptr);
    }

    if ((*p).features & IORING_FEAT_SINGLE_MMAP) != 0 {
        (*cq).ring_ptr = (*sq).ring_ptr;
    } else {
        (*cq).ring_ptr = __sys_mmap(
            ptr::null_mut(),
            (*cq).ring_sz,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_SHARED | libc::MAP_POPULATE,
            fd,
            IORING_OFF_CQ_RING as i64,
        );

        if IS_ERR((*cq).ring_ptr) {
            ret = PTR_ERR((*cq).ring_ptr);
            (*cq).ring_ptr = ptr::null_mut();
            io_uring_unmap_rings(sq, cq);
            return ret;
        }
    }

    sqes_sz = params_sqes_size(p, (*p).sq_entries);
    (*sq).sqes_sz = sqes_sz as u32;
    if ((*sq).sqes_sz as usize) != sqes_sz {
        ret = -libc::EINVAL;
        io_uring_unmap_rings(sq, cq);
        return ret;
    }

    (*sq).sqes = __sys_mmap(
        ptr::null_mut(),
        (*sq).sqes_sz as usize,
        libc::PROT_READ | libc::PROT_WRITE,
        libc::MAP_SHARED | libc::MAP_POPULATE,
        fd,
        IORING_OFF_SQES as i64,
    ) as *mut io_uring_sqe;

    if IS_ERR((*sq).sqes as *const c_void) {
        ret = PTR_ERR((*sq).sqes as *const c_void);
        io_uring_unmap_rings(sq, cq);
        return ret;
    }

    io_uring_setup_ring_pointers(p, sq, cq);
    0
}

/// Map existing io_uring file descriptor for use
///
/// # Safety
/// Caller must ensure fd is valid and pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_queue_mmap(
    fd: c_int,
    p: *mut io_uring_params,
    ring: *mut io_uring,
) -> c_int {
    ptr::write_bytes(ring, 0, 1); // memset(ring, 0, sizeof(*ring))
    io_uring_mmap(fd, p, &mut (*ring).sq, &mut (*ring).cq)
}

/// Get the size of the SQEs array for the ring
#[inline]
unsafe fn io_uring_sqes_size(ring: *const io_uring) -> usize {
    ((*ring).sq.ring_entries << io_uring_sqe_shift(ring)) as usize *
        core::mem::size_of::<io_uring_sqe>()
}

/// Ensure mmap'd rings aren't available to child after fork
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_ring_dontfork(ring: *mut io_uring) -> c_int {
    let mut len: usize;
    let mut ret: c_int;

    if (*ring).sq.ring_ptr.is_null() || (*ring).sq.sqes.is_null() ||
       (*ring).cq.ring_ptr.is_null() {
        return -libc::EINVAL;
    }

    len = io_uring_sqes_size(ring);
    ret = __sys_madvise((*ring).sq.sqes as *mut c_void, len, libc::MADV_DONTFORK);
    if ret < 0 {
        return ret;
    }

    len = (*ring).sq.ring_sz;
    ret = __sys_madvise((*ring).sq.ring_ptr, len, libc::MADV_DONTFORK);
    if ret < 0 {
        return ret;
    }

    if (*ring).cq.ring_ptr != (*ring).sq.ring_ptr {
        len = (*ring).cq.ring_sz;
        ret = __sys_madvise((*ring).cq.ring_ptr, len, libc::MADV_DONTFORK);
        if ret < 0 {
            return ret;
        }
    }

    0
}

// FIXME: This should come from system configuration
static mut HUGE_PAGE_SIZE: usize = 2 * 1024 * 1024;

/// Allocate huge page memory for io_uring
///
/// Returns number of bytes used in buffer, or negative error code
///
/// # Safety
/// Caller must ensure all pointers are valid
unsafe fn io_uring_alloc_huge(
    entries: u32,
    p: *mut io_uring_params,
    sq: *mut io_uring_sq,
    cq: *mut io_uring_cq,
    buf: *mut c_void,
    buf_size: usize,
) -> c_int {
    let page_size = get_page_size() as usize;
    let mut sq_entries: u32 = 0;
    let mut cq_entries: u32 = 0;
    let mut sqes_size: usize = 0;
    let mut ring_mem: usize;
    let mut sqes_mem: usize;
    let mut mem_used: usize;
    let _ptr: *mut c_void;
    let ret: c_int;

    ret = get_sq_cq_entries(entries, p, &mut sq_entries, &mut cq_entries);
    if ret != 0 {
        return ret;
    }

    sqes_mem = params_sqes_size(p, sq_entries);
    if ((*p).flags & IORING_SETUP_NO_SQARRAY) == 0 {
        sqes_mem += (sq_entries as usize) * core::mem::size_of::<u32>();
    }
    sqes_mem = (sqes_mem + page_size - 1) & !(page_size - 1);

    ring_mem = KRING_SIZE;
    ring_mem += params_cq_size(p, cq_entries);
    mem_used = sqes_mem + ring_mem;
    mem_used = (mem_used + page_size - 1) & !(page_size - 1);

    // Check if we would overrun a huge page
    if buf.is_null() && (sqes_mem > HUGE_PAGE_SIZE || ring_mem > HUGE_PAGE_SIZE) {
        return -libc::ENOMEM;
    }

    let ptr = if !buf.is_null() {
        if mem_used > buf_size {
            return -libc::ENOMEM;
        }
        buf
    } else {
        let map_hugetlb = if sqes_mem <= page_size {
            0
        } else {
            libc::MAP_HUGETLB
        };

        let buf_size = if sqes_mem <= page_size {
            page_size
        } else {
            HUGE_PAGE_SIZE
        };

        sqes_size = buf_size;

        let p = __sys_mmap(
            ptr::null_mut(),
            sqes_size,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_SHARED | libc::MAP_ANONYMOUS | map_hugetlb,
            -1,
            0,
        );

        if IS_ERR(p) {
            return PTR_ERR(p);
        }
        p
    };

    (*sq).sqes = ptr as *mut io_uring_sqe;
    (*sq).sqes_sz = sqes_size as u32;

    if mem_used <= buf_size {
        (*sq).ring_ptr = (ptr as usize + sqes_mem) as *mut c_void;
        // Clear ring sizes, we have just one mmap() to undo
        (*cq).ring_sz = 0;
        (*sq).ring_sz = 0;
    } else {
        let map_hugetlb = if ring_mem <= page_size {
            0
        } else {
            libc::MAP_HUGETLB
        };

        let buf_size = if ring_mem <= page_size {
            page_size
        } else {
            HUGE_PAGE_SIZE
        };

        let p = __sys_mmap(
            ptr::null_mut(),
            buf_size,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_SHARED | libc::MAP_ANONYMOUS | map_hugetlb,
            -1,
            0,
        );

        if IS_ERR(p) {
            if sqes_size != 0 {
                __sys_munmap((*sq).sqes as *mut c_void, sqes_size);
            }
            return PTR_ERR(p);
        }

        (*sq).ring_ptr = p;
        (*sq).ring_sz = buf_size;
        (*cq).ring_sz = 0;
    }

    (*cq).ring_ptr = (*sq).ring_ptr;
    (*p).sq_off.user_addr = (*sq).sqes as u64;
    (*p).cq_off.user_addr = (*sq).ring_ptr as u64;

    mem_used as c_int
}

// Import functions from register.rs
use crate::register::{
    io_uring_register_probe,
    io_uring_register_buf_ring,
    io_uring_unregister_buf_ring,
    io_uring_unregister_ring_fd,
};

/// Internal queue initialization with parameters and optional memory buffer
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn __io_uring_queue_init_params(
    entries: u32,
    ring: *mut io_uring,
    p: *mut io_uring_params,
    buf: *mut c_void,
    buf_size: usize,
) -> c_int {
    let fd: c_int;
    let mut ret: c_int = 0;
    let sq_array: *mut u32;
    let sq_entries: u32;
    let mut index: u32;

    ptr::write_bytes(ring, 0, 1); // memset(ring, 0, sizeof(*ring))

    // The kernel does this check already, but checking it here allows us
    // to avoid handling it below.
    if ((*p).flags & IORING_SETUP_REGISTERED_FD_ONLY) != 0 &&
       ((*p).flags & IORING_SETUP_NO_MMAP) == 0 {
        return -libc::EINVAL;
    }

    if ((*p).flags & IORING_SETUP_NO_MMAP) != 0 {
        ret = io_uring_alloc_huge(entries, p, &mut (*ring).sq, &mut (*ring).cq,
                                  buf, buf_size);
        if ret < 0 {
            return ret;
        }
        if !buf.is_null() {
            (*ring).int_flags |= INT_FLAG_APP_MEM;
        }
    }

    fd = __sys_io_uring_setup(entries, p);
    if fd < 0 {
        if ((*p).flags & IORING_SETUP_NO_MMAP) != 0 &&
           ((*ring).int_flags & INT_FLAG_APP_MEM) == 0 {
            __sys_munmap((*ring).sq.sqes as *mut c_void, (*ring).sq.sqes_sz as usize);
            io_uring_unmap_rings(&mut (*ring).sq, &mut (*ring).cq);
        }
        return fd;
    }

    if ((*p).flags & IORING_SETUP_NO_MMAP) == 0 {
        ret = io_uring_queue_mmap(fd, p, ring);
        if ret != 0 {
            __sys_close(fd);
            return ret;
        }
    } else {
        io_uring_setup_ring_pointers(p, &mut (*ring).sq, &mut (*ring).cq);
    }

    // Directly map SQ slots to SQEs
    sq_entries = (*ring).sq.ring_entries;

    if ((*p).flags & IORING_SETUP_NO_SQARRAY) == 0 {
        sq_array = (*ring).sq.array;
        index = 0;
        while index < sq_entries {
            *sq_array.offset(index as isize) = index;
            index += 1;
        }
    }

    (*ring).features = (*p).features;
    (*ring).flags = (*p).flags;
    (*ring).enter_ring_fd = fd;

    if ((*p).flags & IORING_SETUP_REGISTERED_FD_ONLY) != 0 {
        (*ring).ring_fd = -1;
        (*ring).int_flags |= INT_FLAG_REG_RING | INT_FLAG_REG_REG_RING;
    } else {
        (*ring).ring_fd = fd;
    }

    // IOPOLL always needs to enter, except if SQPOLL is set as well.
    // Use an internal flag to check for this.
    if ((*ring).flags & (IORING_SETUP_IOPOLL | IORING_SETUP_SQPOLL)) == IORING_SETUP_IOPOLL {
        (*ring).int_flags |= INT_FLAG_CQ_ENTER;
    }

    ret
}

/// Try to initialize with NO_SQARRAY, fallback if not supported
unsafe fn io_uring_queue_init_try_nosqarr(
    entries: u32,
    ring: *mut io_uring,
    p: *mut io_uring_params,
    buf: *mut c_void,
    buf_size: usize,
) -> c_int {
    let flags = (*p).flags;
    let ret: c_int;

    (*p).flags |= IORING_SETUP_NO_SQARRAY;
    ret = __io_uring_queue_init_params(entries, ring, p, buf, buf_size);

    // Don't fallback if explicitly asked for NOSQARRAY
    if ret != -libc::EINVAL || (flags & IORING_SETUP_NO_SQARRAY) != 0 {
        return ret;
    }

    (*p).flags = flags;
    __io_uring_queue_init_params(entries, ring, p, buf, buf_size)
}

/// Initialize io_uring with pre-allocated memory
///
/// # Safety
/// Caller must ensure all pointers are valid and buf has sufficient size
#[no_mangle]
pub unsafe extern "C" fn io_uring_queue_init_mem(
    entries: u32,
    ring: *mut io_uring,
    p: *mut io_uring_params,
    buf: *mut c_void,
    buf_size: usize,
) -> c_int {
    // Should already be set...
    (*p).flags |= IORING_SETUP_NO_MMAP;
    io_uring_queue_init_try_nosqarr(entries, ring, p, buf, buf_size)
}

/// Initialize io_uring with parameters
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_queue_init_params(
    entries: u32,
    ring: *mut io_uring,
    p: *mut io_uring_params,
) -> c_int {
    let ret = io_uring_queue_init_try_nosqarr(entries, ring, p, ptr::null_mut(), 0);
    if ret >= 0 { 0 } else { ret }
}

/// Initialize io_uring with default parameters
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_queue_init(
    entries: u32,
    ring: *mut io_uring,
    flags: u32,
) -> c_int {
    let mut p: io_uring_params = core::mem::zeroed();
    p.flags = flags;
    io_uring_queue_init_params(entries, ring, &mut p)
}

/// Clean up and exit io_uring instance
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_queue_exit(ring: *mut io_uring) {
    let sq = &mut (*ring).sq;
    let cq = &mut (*ring).cq;

    if ((*ring).int_flags & INT_FLAG_APP_MEM) == 0 {
        __sys_munmap(sq.sqes as *mut c_void, sq.sqes_sz as usize);
        io_uring_unmap_rings(sq, cq);
    }

    // Not strictly required, but frees up the slot we used now rather
    // than at process exit time.
    if ((*ring).int_flags & INT_FLAG_REG_RING) != 0 {
        io_uring_unregister_ring_fd(ring);
    }

    if (*ring).ring_fd != -1 {
        __sys_close((*ring).ring_fd);
    }
}

/// Get probe for a specific ring
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_get_probe_ring(
    ring: *mut io_uring,
) -> *mut io_uring_probe {
    let probe: *mut io_uring_probe;
    let len: usize;
    let r: c_int;

    len = core::mem::size_of::<io_uring_probe>() +
          256 * core::mem::size_of::<io_uring_probe_op>();
    probe = libc::malloc(len) as *mut io_uring_probe;
    if probe.is_null() {
        return ptr::null_mut();
    }
    ptr::write_bytes(probe as *mut u8, 0, len);

    r = io_uring_register_probe(ring, probe, 256);
    if r >= 0 {
        return probe;
    }

    libc::free(probe as *mut c_void);
    ptr::null_mut()
}

/// Get probe by creating temporary ring
///
/// # Safety
/// This function allocates memory that must be freed with io_uring_free_probe
#[no_mangle]
pub unsafe extern "C" fn io_uring_get_probe() -> *mut io_uring_probe {
    let mut ring: io_uring = core::mem::zeroed();
    let probe: *mut io_uring_probe;
    let r: c_int;

    r = io_uring_queue_init(2, &mut ring, 0);
    if r < 0 {
        return ptr::null_mut();
    }

    probe = io_uring_get_probe_ring(&mut ring);
    io_uring_queue_exit(&mut ring);
    probe
}

/// Free probe structure
///
/// # Safety
/// Caller must ensure probe was allocated by io_uring_get_probe*
#[no_mangle]
pub unsafe extern "C" fn io_uring_free_probe(probe: *mut io_uring_probe) {
    libc::free(probe as *mut c_void);
}

/// Calculate total size of rings
unsafe fn rings_size(
    p: *mut io_uring_params,
    entries: u32,
    cq_entries: u32,
    page_size: isize,
) -> usize {
    let pages: usize;
    let sq_size: usize;
    let mut cq_size: usize;

    // CQ ring size is number of pages that we need for the
    // struct io_uring_cqe entries, which may be 16b (default) or
    // 32b if the ring is setup with IORING_SETUP_CQE32. We also need
    // room for the head/tail parts.
    cq_size = params_cq_size(p, cq_entries);
    cq_size += KRING_SIZE;
    cq_size = (cq_size + page_size as usize - 1) & !(page_size as usize - 1);
    pages = cq_size / page_size as usize;

    sq_size = params_sqes_size(p, entries);
    let sq_size = (sq_size + page_size as usize - 1) & !(page_size as usize - 1);
    (pages + sq_size / page_size as usize) * page_size as usize
}

/// Calculate memory size needed for ring with parameters
///
/// # Safety
/// Caller must ensure p pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_memory_size_params(
    entries: u32,
    p: *mut io_uring_params,
) -> ssize_t {
    let mut sq: u32 = 0;
    let mut cq: u32 = 0;
    let page_size: isize;
    let ret: ssize_t;
    let mut entries = entries;

    if entries == 0 {
        return -libc::EINVAL as ssize_t;
    }

    if entries > KERN_MAX_ENTRIES {
        if ((*p).flags & IORING_SETUP_CLAMP) == 0 {
            return -libc::EINVAL as ssize_t;
        }
        entries = KERN_MAX_ENTRIES;
    }

    ret = get_sq_cq_entries(entries, p, &mut sq, &mut cq) as ssize_t;
    if ret != 0 {
        return ret;
    }

    page_size = get_page_size();
    rings_size(p, sq, cq, page_size) as ssize_t
}

/// Calculate memory size needed for ring with flags
///
/// # Safety
/// This function is safe to call
#[no_mangle]
pub unsafe extern "C" fn io_uring_memory_size(
    entries: u32,
    ring_flags: u32,
) -> ssize_t {
    let mut p: io_uring_params = core::mem::zeroed();
    p.flags = ring_flags;
    io_uring_memory_size_params(entries, &mut p)
}

/// Calculate memlock size needed with parameters
///
/// # Safety
/// Caller must ensure p pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_mlock_size_params(
    entries: u32,
    p: *mut io_uring_params,
) -> ssize_t {
    let mut lp: io_uring_params = core::mem::zeroed();
    let mut ring: io_uring = core::mem::zeroed();
    let ret: ssize_t;

    // We only really use this inited ring to see if the kernel is newer
    // or not. Newer kernels don't require memlocked memory. If we fail,
    // it's most likely because it's an older kernel and we have no
    // available memlock space. Just continue on, lp.features will still
    // be zeroed at this point and we'll do the right thing.
    ret = io_uring_queue_init_params(entries, &mut ring, &mut lp) as ssize_t;
    if ret == 0 {
        io_uring_queue_exit(&mut ring);
    }

    // Native workers imply using cgroup memory accounting, and hence no
    // memlock memory is needed for the ring allocations.
    if (lp.features & IORING_FEAT_NATIVE_WORKERS) != 0 {
        return 0;
    }

    io_uring_memory_size_params(entries, p)
}

/// Calculate memlock size needed with flags
///
/// # Safety
/// This function is safe to call
#[no_mangle]
pub unsafe extern "C" fn io_uring_mlock_size(
    entries: u32,
    flags: u32,
) -> ssize_t {
    let mut p: io_uring_params = core::mem::zeroed();
    p.flags = flags;
    io_uring_mlock_size_params(entries, &mut p)
}

/// Internal buffer ring setup (architecture-specific)
#[cfg(target_arch = "hppa")]
unsafe fn br_setup(
    ring: *mut io_uring,
    nentries: u32,
    bgid: c_int,
    flags: u32,
    err: *mut c_int,
) -> *mut io_uring_buf_ring {
    let br: *mut io_uring_buf_ring;
    let mut reg: io_uring_buf_reg = core::mem::zeroed();
    let ring_size: usize;
    let off: i64;
    let lret: c_int;

    reg.ring_entries = nentries;
    reg.bgid = bgid as u16;
    reg.flags = IOU_PBUF_RING_MMAP as u16;

    *err = 0;
    lret = io_uring_register_buf_ring(ring, &mut reg, flags);
    if lret != 0 {
        *err = lret;
        return ptr::null_mut();
    }

    off = (IORING_OFF_PBUF_RING as u64 | ((bgid as u64) << IORING_OFF_PBUF_SHIFT)) as i64;
    ring_size = (nentries as usize) * core::mem::size_of::<io_uring_buf>();
    br = __sys_mmap(
        ptr::null_mut(),
        ring_size,
        libc::PROT_READ | libc::PROT_WRITE,
        libc::MAP_SHARED | libc::MAP_POPULATE,
        (*ring).ring_fd,
        off,
    ) as *mut io_uring_buf_ring;

    if IS_ERR(br as *const c_void) {
        *err = PTR_ERR(br as *const c_void);
        io_uring_unregister_buf_ring(ring, bgid);
        return ptr::null_mut();
    }

    br
}

/// Internal buffer ring setup (default architecture)
#[cfg(not(target_arch = "hppa"))]
unsafe fn br_setup(
    ring: *mut io_uring,
    nentries: u32,
    bgid: c_int,
    flags: u32,
    err: *mut c_int,
) -> *mut io_uring_buf_ring {
    let br: *mut io_uring_buf_ring;
    let mut reg: io_uring_buf_reg = core::mem::zeroed();
    let ring_size: usize;
    let lret: c_int;

    ring_size = (nentries as usize) * core::mem::size_of::<io_uring_buf>();
    br = __sys_mmap(
        ptr::null_mut(),
        ring_size,
        libc::PROT_READ | libc::PROT_WRITE,
        libc::MAP_ANONYMOUS | libc::MAP_PRIVATE,
        -1,
        0,
    ) as *mut io_uring_buf_ring;

    if IS_ERR(br as *const c_void) {
        *err = PTR_ERR(br as *const c_void);
        return ptr::null_mut();
    }

    reg.ring_addr = br as u64;
    reg.ring_entries = nentries;
    reg.bgid = bgid as u16;

    *err = 0;
    lret = io_uring_register_buf_ring(ring, &mut reg, flags);
    if lret != 0 {
        __sys_munmap(br as *mut c_void, ring_size);
        *err = lret;
        return ptr::null_mut();
    }

    br
}

/// Setup a buffer ring
///
/// # Safety
/// Caller must ensure ring and err pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_setup_buf_ring(
    ring: *mut io_uring,
    nentries: u32,
    bgid: c_int,
    flags: u32,
    err: *mut c_int,
) -> *mut io_uring_buf_ring {
    let br = br_setup(ring, nentries, bgid, flags, err);
    if !br.is_null() {
        io_uring_buf_ring_init(br);
    }
    br
}

/// Free a buffer ring
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_free_buf_ring(
    ring: *mut io_uring,
    br: *mut io_uring_buf_ring,
    nentries: u32,
    bgid: c_int,
) -> c_int {
    let ret = io_uring_unregister_buf_ring(ring, bgid);
    if ret != 0 {
        return ret;
    }

    __sys_munmap(
        br as *mut c_void,
        (nentries as usize) * core::mem::size_of::<io_uring_buf>(),
    );
    0
}
