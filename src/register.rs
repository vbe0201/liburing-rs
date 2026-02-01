// SPDX-License-Identifier: MIT
// Original C file: src/register.c
// Translated to Rust
// Date: 2026-01-31

//! io_uring registration operations
//!
//! This module handles registration operations for buffers, files, eventfds,
//! and other resources with the io_uring instance.

#![allow(dead_code)]

use core::ffi::c_void;
use core::ptr;
use libc::{c_int, cpu_set_t, iovec};

use crate::arch::syscall_defs::*;
use crate::include::liburing::io_uring::{io_uring_register_op::*, *};
use crate::include::*;
use crate::int_flags::*;
use crate::setup::{io_uring_mmap, io_uring_unmap_rings};

// Forward declarations for sanitize functions that will be in sanitize module
unsafe fn liburing_sanitize_address(_arg: *const c_void) {
    // Stub - will be implemented in sanitize module
}

unsafe fn liburing_sanitize_iovecs(_iovecs: *const iovec, _nr: u32) {
    // Stub - will be implemented in sanitize module
}

/// Internal registration helper
#[inline]
unsafe fn do_register(
    ring: *mut io_uring,
    opcode: io_uring_register_op,
    arg: *const c_void,
    nr_args: u32,
) -> c_int {
    let fd: i32;

    liburing_sanitize_address(arg);

    let mut opcode = opcode as u32;
    if ((*ring).int_flags & INT_FLAG_REG_REG_RING) != 0 {
        opcode |= IORING_REGISTER_USE_REGISTERED_RING;
        fd = (*ring).enter_ring_fd;
    } else {
        fd = (*ring).ring_fd;
    }

    __sys_io_uring_register(fd as u32, opcode, arg, nr_args)
}

/// Update registered buffers with tags
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_buffers_update_tag(
    ring: *mut io_uring,
    off: u32,
    iovecs: *const iovec,
    tags: *const __u64,
    nr: u32,
) -> c_int {
    liburing_sanitize_iovecs(iovecs, nr);

    let up = io_uring_rsrc_update2 {
        offset: off,
        data: __aligned_u64 {
            value: iovecs as u64,
        },
        tags: __aligned_u64 { value: tags as u64 },
        nr,
        resv: 0,
        resv2: 0,
    };

    do_register(
        ring,
        IORING_REGISTER_BUFFERS_UPDATE,
        &up as *const _ as *const c_void,
        core::mem::size_of::<io_uring_rsrc_update2>() as u32,
    )
}

/// Register buffers with tags
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_buffers_tags(
    ring: *mut io_uring,
    iovecs: *const iovec,
    tags: *const __u64,
    nr: u32,
) -> c_int {
    liburing_sanitize_iovecs(iovecs, nr);

    let reg = io_uring_rsrc_register {
        nr,
        flags: 0,
        resv2: 0,
        data: __aligned_u64 {
            value: iovecs as u64,
        },
        tags: __aligned_u64 { value: tags as u64 },
    };

    do_register(
        ring,
        IORING_REGISTER_BUFFERS2,
        &reg as *const _ as *const c_void,
        core::mem::size_of::<io_uring_rsrc_register>() as u32,
    )
}

/// Register sparse buffers
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_buffers_sparse(ring: *mut io_uring, nr: u32) -> c_int {
    let reg = io_uring_rsrc_register {
        flags: IORING_RSRC_REGISTER_SPARSE as u32,
        nr,
        resv2: 0,
        data: __aligned_u64 { value: 0 },
        tags: __aligned_u64 { value: 0 },
    };

    do_register(
        ring,
        IORING_REGISTER_BUFFERS2,
        &reg as *const _ as *const c_void,
        core::mem::size_of::<io_uring_rsrc_register>() as u32,
    )
}

/// Register buffers for I/O
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_buffers(
    ring: *mut io_uring,
    iovecs: *const iovec,
    nr_iovecs: u32,
) -> c_int {
    liburing_sanitize_iovecs(iovecs, nr_iovecs);
    do_register(
        ring,
        IORING_REGISTER_BUFFERS,
        iovecs as *const c_void,
        nr_iovecs,
    )
}

/// Unregister buffers
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_unregister_buffers(ring: *mut io_uring) -> c_int {
    do_register(ring, IORING_UNREGISTER_BUFFERS, ptr::null(), 0)
}

/// Update registered files with tags
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_files_update_tag(
    ring: *mut io_uring,
    off: u32,
    files: *const c_int,
    tags: *const __u64,
    nr_files: u32,
) -> c_int {
    liburing_sanitize_address(files as *const c_void);
    liburing_sanitize_address(tags as *const c_void);

    let up = io_uring_rsrc_update2 {
        offset: off,
        data: __aligned_u64 {
            value: files as u64,
        },
        tags: __aligned_u64 { value: tags as u64 },
        nr: nr_files,
        resv: 0,
        resv2: 0,
    };

    do_register(
        ring,
        IORING_REGISTER_FILES_UPDATE2,
        &up as *const _ as *const c_void,
        core::mem::size_of::<io_uring_rsrc_update2>() as u32,
    )
}

/// Update registered files
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_files_update(
    ring: *mut io_uring,
    off: u32,
    files: *const c_int,
    nr_files: u32,
) -> c_int {
    liburing_sanitize_address(files as *const c_void);

    let up = io_uring_rsrc_update {
        offset: off,
        resv: 0,
        data: __aligned_u64 {
            value: files as u64,
        },
    };

    do_register(
        ring,
        IORING_REGISTER_FILES_UPDATE,
        &up as *const _ as *const c_void,
        nr_files,
    )
}

/// Increase RLIMIT_NOFILE if needed
unsafe fn increase_rlimit_nofile(nr: u32) -> c_int {
    let mut rlim: libc::rlimit = core::mem::zeroed();
    let ret = __sys_getrlimit(libc::RLIMIT_NOFILE.try_into().unwrap(), &mut rlim);
    if ret < 0 {
        return ret;
    }

    if rlim.rlim_cur < nr as u64 {
        rlim.rlim_cur += nr as u64;
        __sys_setrlimit(libc::RLIMIT_NOFILE.try_into().unwrap(), &rlim);
    }

    0
}

/// Register sparse files
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_files_sparse(ring: *mut io_uring, nr: u32) -> c_int {
    let reg = io_uring_rsrc_register {
        flags: IORING_RSRC_REGISTER_SPARSE as u32,
        nr,
        resv2: 0,
        data: __aligned_u64 { value: 0 },
        tags: __aligned_u64 { value: 0 },
    };

    let mut did_increase = false;
    let mut ret: c_int;

    loop {
        ret = do_register(
            ring,
            IORING_REGISTER_FILES2,
            &reg as *const _ as *const c_void,
            core::mem::size_of::<io_uring_rsrc_register>() as u32,
        );

        if ret >= 0 {
            break;
        }

        if ret == -libc::EMFILE && !did_increase {
            did_increase = true;
            increase_rlimit_nofile(nr);
            continue;
        }

        break;
    }

    ret
}

/// Register files with tags
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_files_tags(
    ring: *mut io_uring,
    files: *const c_int,
    tags: *const __u64,
    nr: u32,
) -> c_int {
    liburing_sanitize_address(files as *const c_void);
    liburing_sanitize_address(tags as *const c_void);

    let reg = io_uring_rsrc_register {
        nr,
        flags: 0,
        resv2: 0,
        data: __aligned_u64 {
            value: files as u64,
        },
        tags: __aligned_u64 { value: tags as u64 },
    };

    let mut did_increase = false;
    let mut ret: c_int;

    loop {
        ret = do_register(
            ring,
            IORING_REGISTER_FILES2,
            &reg as *const _ as *const c_void,
            core::mem::size_of::<io_uring_rsrc_register>() as u32,
        );

        if ret >= 0 {
            break;
        }

        if ret == -libc::EMFILE && !did_increase {
            did_increase = true;
            increase_rlimit_nofile(nr);
            continue;
        }

        break;
    }

    ret
}

/// Register files for I/O
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_files(
    ring: *mut io_uring,
    files: *const c_int,
    nr_files: u32,
) -> c_int {
    liburing_sanitize_address(files as *const c_void);

    let mut did_increase = false;
    let mut ret: c_int;

    loop {
        ret = do_register(
            ring,
            IORING_REGISTER_FILES,
            files as *const c_void,
            nr_files,
        );

        if ret >= 0 {
            break;
        }

        if ret == -libc::EMFILE && !did_increase {
            did_increase = true;
            increase_rlimit_nofile(nr_files);
            continue;
        }

        break;
    }

    ret
}

/// Unregister files
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_unregister_files(ring: *mut io_uring) -> c_int {
    do_register(ring, IORING_UNREGISTER_FILES, ptr::null(), 0)
}

/// Register eventfd for notifications
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_eventfd(ring: *mut io_uring, event_fd: c_int) -> c_int {
    do_register(
        ring,
        IORING_REGISTER_EVENTFD,
        &event_fd as *const _ as *const c_void,
        1,
    )
}

/// Unregister eventfd
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_unregister_eventfd(ring: *mut io_uring) -> c_int {
    do_register(ring, IORING_UNREGISTER_EVENTFD, ptr::null(), 0)
}

/// Register async eventfd
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_eventfd_async(
    ring: *mut io_uring,
    event_fd: c_int,
) -> c_int {
    do_register(
        ring,
        IORING_REGISTER_EVENTFD_ASYNC,
        &event_fd as *const _ as *const c_void,
        1,
    )
}

/// Register probe for operation support
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_probe(
    ring: *mut io_uring,
    p: *mut io_uring_probe,
    nr_ops: u32,
) -> c_int {
    do_register(ring, IORING_REGISTER_PROBE, p as *const c_void, nr_ops)
}

/// Register personality (credentials)
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_personality(ring: *mut io_uring) -> c_int {
    do_register(ring, IORING_REGISTER_PERSONALITY, ptr::null(), 0)
}

/// Unregister personality
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_unregister_personality(ring: *mut io_uring, id: c_int) -> c_int {
    do_register(ring, IORING_UNREGISTER_PERSONALITY, ptr::null(), id as u32)
}

/// Register restrictions
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_restrictions(
    ring: *mut io_uring,
    res: *mut io_uring_restriction,
    nr_res: u32,
) -> c_int {
    do_register(
        ring,
        IORING_REGISTER_RESTRICTIONS,
        res as *const c_void,
        nr_res,
    )
}

/// Enable rings
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_enable_rings(ring: *mut io_uring) -> c_int {
    do_register(ring, IORING_REGISTER_ENABLE_RINGS, ptr::null(), 0)
}

/// Register IO worker affinity
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_iowq_aff(
    ring: *mut io_uring,
    cpusz: usize,
    mask: *const cpu_set_t,
) -> c_int {
    if cpusz >= (1u32 << 31) as usize {
        return -libc::EINVAL;
    }

    do_register(
        ring,
        IORING_REGISTER_IOWQ_AFF,
        mask as *const c_void,
        cpusz as u32,
    )
}

/// Unregister IO worker affinity
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_unregister_iowq_aff(ring: *mut io_uring) -> c_int {
    do_register(ring, IORING_UNREGISTER_IOWQ_AFF, ptr::null(), 0)
}

/// Register max IO workers
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_iowq_max_workers(
    ring: *mut io_uring,
    val: *mut u32,
) -> c_int {
    do_register(
        ring,
        IORING_REGISTER_IOWQ_MAX_WORKERS,
        val as *const c_void,
        2,
    )
}

/// Register ring file descriptor
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_ring_fd(ring: *mut io_uring) -> c_int {
    let up = io_uring_rsrc_update {
        data: __aligned_u64 {
            value: (*ring).ring_fd as u64,
        },
        offset: u32::MAX,
        resv: 0,
    };

    if ((*ring).int_flags & INT_FLAG_REG_RING) != 0 {
        return -libc::EEXIST;
    }

    let ret = do_register(
        ring,
        IORING_REGISTER_RING_FDS,
        &up as *const _ as *const c_void,
        1,
    );

    if ret == 1 {
        (*ring).enter_ring_fd = up.offset as i32;
        (*ring).int_flags |= INT_FLAG_REG_RING;
        if ((*ring).features & IORING_FEAT_REG_REG_RING) != 0 {
            (*ring).int_flags |= INT_FLAG_REG_REG_RING;
        }
    }

    ret
}

/// Unregister ring file descriptor
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_unregister_ring_fd(ring: *mut io_uring) -> c_int {
    let up = io_uring_rsrc_update {
        offset: (*ring).enter_ring_fd as u32,
        resv: 0,
        data: __aligned_u64 { value: 0 },
    };

    if ((*ring).int_flags & INT_FLAG_REG_RING) == 0 {
        return -libc::EINVAL;
    }

    let ret = do_register(
        ring,
        IORING_UNREGISTER_RING_FDS,
        &up as *const _ as *const c_void,
        1,
    );

    if ret == 1 {
        (*ring).enter_ring_fd = (*ring).ring_fd;
        (*ring).int_flags &= !(INT_FLAG_REG_RING | INT_FLAG_REG_REG_RING);
    }

    ret
}

/// Close ring file descriptor
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_close_ring_fd(ring: *mut io_uring) -> c_int {
    if ((*ring).features & IORING_FEAT_REG_REG_RING) == 0 {
        return -libc::EOPNOTSUPP;
    }
    if ((*ring).int_flags & INT_FLAG_REG_RING) == 0 {
        return -libc::EINVAL;
    }
    if (*ring).ring_fd == -1 {
        return -libc::EBADF;
    }

    __sys_close((*ring).ring_fd);
    (*ring).ring_fd = -1;
    1
}

/// Register buffer ring
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_buf_ring(
    ring: *mut io_uring,
    reg: *mut io_uring_buf_reg,
    flags: u32,
) -> c_int {
    (*reg).flags |= flags as u16;
    do_register(ring, IORING_REGISTER_PBUF_RING, reg as *const c_void, 1)
}

/// Unregister buffer ring
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_unregister_buf_ring(ring: *mut io_uring, bgid: c_int) -> c_int {
    let reg = io_uring_buf_reg {
        ring_addr: 0,
        ring_entries: 0,
        bgid: bgid as u16,
        flags: 0,
        resv: [0; 3],
    };

    do_register(
        ring,
        IORING_UNREGISTER_PBUF_RING,
        &reg as *const _ as *const c_void,
        1,
    )
}

/// Get buffer ring head position
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_buf_ring_head(
    ring: *mut io_uring,
    buf_group: c_int,
    head: *mut u16,
) -> c_int {
    liburing_sanitize_address(head as *const c_void);

    let buf_status = io_uring_buf_status {
        buf_group: buf_group as u32,
        head: 0,
        resv: [0; 8],
    };

    let ret = do_register(
        ring,
        IORING_REGISTER_PBUF_STATUS,
        &buf_status as *const _ as *const c_void,
        1,
    );

    if ret != 0 {
        return ret;
    }

    *head = buf_status.head as u16;
    0
}

/// Register sync cancel
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_sync_cancel(
    ring: *mut io_uring,
    reg: *mut io_uring_sync_cancel_reg,
) -> c_int {
    do_register(ring, IORING_REGISTER_SYNC_CANCEL, reg as *const c_void, 1)
}

/// Register sync message
///
/// # Safety
/// Caller must ensure sqe pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_sync_msg(sqe: *mut io_uring_sqe) -> c_int {
    __sys_io_uring_register(
        u32::MAX,
        IORING_REGISTER_SEND_MSG_RING as u32,
        sqe as *const c_void,
        1,
    )
}

/// Register file allocation range
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_file_alloc_range(
    ring: *mut io_uring,
    off: u32,
    len: u32,
) -> c_int {
    let range = io_uring_file_index_range { off, len, resv: 0 };

    do_register(
        ring,
        IORING_REGISTER_FILE_ALLOC_RANGE,
        &range as *const _ as *const c_void,
        0,
    )
}

/// Register NAPI
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_napi(
    ring: *mut io_uring,
    napi: *mut io_uring_napi,
) -> c_int {
    do_register(ring, IORING_REGISTER_NAPI, napi as *const c_void, 1)
}

/// Unregister NAPI
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_unregister_napi(
    ring: *mut io_uring,
    napi: *mut io_uring_napi,
) -> c_int {
    do_register(ring, IORING_UNREGISTER_NAPI, napi as *const c_void, 1)
}

/// Register clock
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_clock(
    ring: *mut io_uring,
    arg: *mut io_uring_clock_register,
) -> c_int {
    do_register(ring, IORING_REGISTER_CLOCK, arg as *const c_void, 0)
}

/// Internal clone buffers with offset
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn __io_uring_clone_buffers_offset(
    dst: *mut io_uring,
    src: *mut io_uring,
    dst_off: u32,
    src_off: u32,
    nr: u32,
    mut flags: u32,
) -> c_int {
    let src_fd = if (flags & IORING_REGISTER_SRC_REGISTERED) != 0
        && ((*src).int_flags & INT_FLAG_REG_REG_RING) != 0
    {
        (*src).enter_ring_fd
    } else {
        flags &= !IORING_REGISTER_SRC_REGISTERED;
        (*src).ring_fd
    };

    let buf = io_uring_clone_buffers {
        src_fd: src_fd as u32,
        flags,
        src_off,
        dst_off,
        nr,
        pad: [0; 3],
    };

    do_register(
        dst,
        IORING_REGISTER_CLONE_BUFFERS,
        &buf as *const _ as *const c_void,
        1,
    )
}

/// Clone buffers with offset
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_clone_buffers_offset(
    dst: *mut io_uring,
    src: *mut io_uring,
    dst_off: u32,
    src_off: u32,
    nr: u32,
    flags: u32,
) -> c_int {
    __io_uring_clone_buffers_offset(
        dst,
        src,
        dst_off,
        src_off,
        nr,
        flags | IORING_REGISTER_SRC_REGISTERED,
    )
}

/// Clone buffers
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_clone_buffers(dst: *mut io_uring, src: *mut io_uring) -> c_int {
    __io_uring_clone_buffers_offset(dst, src, 0, 0, 0, IORING_REGISTER_SRC_REGISTERED)
}

/// Internal clone buffers
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn __io_uring_clone_buffers(
    dst: *mut io_uring,
    src: *mut io_uring,
    flags: u32,
) -> c_int {
    __io_uring_clone_buffers_offset(dst, src, 0, 0, 0, flags)
}

/// Register zero-copy receive IFQ
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_ifq(
    ring: *mut io_uring,
    reg: *mut io_uring_zcrx_ifq_reg,
) -> c_int {
    do_register(ring, IORING_REGISTER_ZCRX_IFQ, reg as *const c_void, 1)
}

/// Resize rings
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_resize_rings(
    ring: *mut io_uring,
    p: *mut io_uring_params,
) -> c_int {
    if ((*ring).flags & IORING_SETUP_NO_MMAP) != 0 {
        return -libc::EINVAL;
    }

    ptr::write_bytes(&mut (*p).sq_off, 0, 1);
    ptr::write_bytes(&mut (*p).cq_off, 0, 1);

    let ret = do_register(ring, IORING_REGISTER_RESIZE_RINGS, p as *const c_void, 1);
    if ret < 0 {
        (*p).flags = 0;
        return ret;
    }

    let sq_head = (*ring).sq.sqe_head;
    let sq_tail = (*ring).sq.sqe_tail;

    __sys_munmap((*ring).sq.sqes as *mut c_void, (*ring).sq.sqes_sz as usize);
    io_uring_unmap_rings(&mut (*ring).sq, &mut (*ring).cq);
    ptr::write_bytes(&mut (*ring).sq, 0, 1);
    ptr::write_bytes(&mut (*ring).cq, 0, 1);

    let ret = io_uring_mmap((*ring).ring_fd, p, &mut (*ring).sq, &mut (*ring).cq);
    if ret != 0 {
        (*p).flags = 0;
        return ret;
    }

    (*ring).sq.sqe_head = sq_head;
    (*ring).sq.sqe_tail = sq_tail;

    // Directly map SQ slots to SQEs
    if ((*p).flags & IORING_SETUP_NO_SQARRAY) == 0 {
        let mut index = 0u32;
        while index < (*p).sq_entries {
            *(*ring).sq.array.offset(index as isize) = index;
            index += 1;
        }
    }

    // Clear for next use
    (*p).flags = 0;
    0
}

/// Register wait region (not implemented)
///
/// # Safety
/// Not implemented - returns error
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_wait_reg(
    _ring: *mut io_uring,
    _reg: *mut io_uring_reg_wait,
    _nr: c_int,
) -> c_int {
    -libc::EINVAL
}

/// Register memory region
///
/// # Safety
/// Caller must ensure all pointers are valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_register_region(
    ring: *mut io_uring,
    reg: *mut io_uring_mem_region_reg,
) -> c_int {
    do_register(ring, IORING_REGISTER_MEM_REGION, reg as *const c_void, 1)
}

/// Set IO wait flag
///
/// # Safety
/// Caller must ensure ring pointer is valid
#[no_mangle]
pub unsafe extern "C" fn io_uring_set_iowait(ring: *mut io_uring, enable_iowait: bool) -> c_int {
    if ((*ring).features & IORING_FEAT_NO_IOWAIT) == 0 {
        return -libc::EOPNOTSUPP;
    }

    if enable_iowait {
        (*ring).int_flags &= !INT_FLAG_NO_IOWAIT;
    } else {
        (*ring).int_flags |= INT_FLAG_NO_IOWAIT;
    }

    0
}
