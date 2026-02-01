// SPDX-License-Identifier: (GPL-2.0 WITH Linux-syscall-note) OR MIT
// Header file for the io_uring interface.
//
// Copyright (C) 2019 Jens Axboe
// Copyright (C) 2019 Christoph Hellwig
// Rust translation: Phase 1.1

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]

// Type imports - using libc for standard types

// Kernel type definitions
pub type __u8 = u8;
pub type __u16 = u16;
pub type __u32 = u32;
pub type __u64 = u64;
pub type __s32 = i32;
pub type __s64 = i64;

// Kernel rwf flags type
pub type __kernel_rwf_t = u32;

// Aligned u64 type
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __aligned_u64 {
    pub value: __u64,
}

impl From<__u64> for __aligned_u64 {
    fn from(value: __u64) -> Self {
        __aligned_u64 { value }
    }
}

impl From<__aligned_u64> for __u64 {
    fn from(aligned: __aligned_u64) -> Self {
        aligned.value
    }
}

// Kernel timespec
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __kernel_timespec {
    pub tv_sec: i64,
    pub tv_nsec: i64,
}

/// IO submission data structure (Submission Queue Entry)
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_sqe {
    /// type of operation for this sqe
    pub opcode: __u8,
    /// IOSQE_ flags
    pub flags: __u8,
    /// ioprio for the request
    pub ioprio: __u16,
    /// file descriptor to do IO on
    pub fd: __s32,
    pub __bindgen_anon_1: io_uring_sqe__bindgen_ty_1,
    pub __bindgen_anon_2: io_uring_sqe__bindgen_ty_2,
    /// buffer size or number of iovecs
    pub len: __u32,
    pub __bindgen_anon_3: io_uring_sqe__bindgen_ty_3,
    /// data to be passed back at completion time
    pub user_data: __u64,
    /// pack this to avoid bogus arm OABI complaints
    pub __bindgen_anon_4: io_uring_sqe__bindgen_ty_4,
    /// personality to use, if used
    pub personality: __u16,
    pub __bindgen_anon_5: io_uring_sqe__bindgen_ty_5,
    pub __bindgen_anon_6: io_uring_sqe__bindgen_ty_6,
}

/// Union at offset 0x08: off/addr2/cmd_op
#[repr(C)]
#[derive(Copy, Clone)]
pub union io_uring_sqe__bindgen_ty_1 {
    /// offset into file
    pub off: __u64,
    pub addr2: __u64,
    pub __bindgen_anon_1: io_uring_sqe__bindgen_ty_1__bindgen_ty_1,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_sqe__bindgen_ty_1__bindgen_ty_1 {
    pub cmd_op: __u32,
    pub __pad1: __u32,
}

/// Union at offset 0x10: addr/splice_off_in/level+optname
#[repr(C)]
#[derive(Copy, Clone)]
pub union io_uring_sqe__bindgen_ty_2 {
    /// pointer to buffer or iovecs
    pub addr: __u64,
    pub splice_off_in: __u64,
    pub __bindgen_anon_1: io_uring_sqe__bindgen_ty_2__bindgen_ty_1,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_sqe__bindgen_ty_2__bindgen_ty_1 {
    pub level: __u32,
    pub optname: __u32,
}

/// Union at offset 0x1C: various flags
#[repr(C)]
#[derive(Copy, Clone)]
pub union io_uring_sqe__bindgen_ty_3 {
    pub rw_flags: __kernel_rwf_t,
    pub fsync_flags: __u32,
    /// compatibility
    pub poll_events: __u16,
    /// word-reversed for BE
    pub poll32_events: __u32,
    pub sync_range_flags: __u32,
    pub msg_flags: __u32,
    pub timeout_flags: __u32,
    pub accept_flags: __u32,
    pub cancel_flags: __u32,
    pub open_flags: __u32,
    pub statx_flags: __u32,
    pub fadvise_advice: __u32,
    pub splice_flags: __u32,
    pub rename_flags: __u32,
    pub unlink_flags: __u32,
    pub hardlink_flags: __u32,
    pub xattr_flags: __u32,
    pub msg_ring_flags: __u32,
    pub uring_cmd_flags: __u32,
    pub waitid_flags: __u32,
    pub futex_flags: __u32,
    pub install_fd_flags: __u32,
    pub nop_flags: __u32,
    pub pipe_flags: __u32,
}

/// Union for buf_index/buf_group
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub union io_uring_sqe__bindgen_ty_4 {
    /// index into fixed buffers, if used
    pub buf_index: __u16,
    /// for grouped buffer selection
    pub buf_group: __u16,
}

/// Union for splice_fd_in/file_index/zcrx_ifq_idx/optlen/addr_len
#[repr(C)]
#[derive(Copy, Clone)]
pub union io_uring_sqe__bindgen_ty_5 {
    pub splice_fd_in: __s32,
    pub file_index: __u32,
    pub zcrx_ifq_idx: __u32,
    pub optlen: __u32,
    pub __bindgen_anon_1: io_uring_sqe__bindgen_ty_5__bindgen_ty_1,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_sqe__bindgen_ty_5__bindgen_ty_1 {
    pub addr_len: __u16,
    pub __pad3: [__u16; 1],
}

/// Union for addr3/attr_ptr+attr_type_mask/optval/cmd
#[repr(C)]
#[derive(Copy, Clone)]
pub union io_uring_sqe__bindgen_ty_6 {
    pub __bindgen_anon_1: io_uring_sqe__bindgen_ty_6__bindgen_ty_1,
    pub __bindgen_anon_2: io_uring_sqe__bindgen_ty_6__bindgen_ty_2,
    pub optval: __u64,
    /// If the ring is initialized with IORING_SETUP_SQE128, then
    /// this field is used for 80 bytes of arbitrary command data
    pub cmd: [__u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_sqe__bindgen_ty_6__bindgen_ty_1 {
    pub addr3: __u64,
    pub __pad2: [__u64; 1],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_sqe__bindgen_ty_6__bindgen_ty_2 {
    /// pointer to attribute information
    pub attr_ptr: __u64,
    /// bit mask of attributes
    pub attr_type_mask: __u64,
}

/// sqe->attr_type_mask flags
pub const IORING_RW_ATTR_FLAG_PI: u32 = 1 << 0;

/// PI attribute information
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_attr_pi {
    pub flags: __u16,
    pub app_tag: __u16,
    pub len: __u32,
    pub addr: __u64,
    pub seed: __u64,
    pub rsvd: __u64,
}

/// If sqe->file_index is set to this for opcodes that instantiate a new
/// direct descriptor (like openat/openat2/accept), then io_uring will allocate
/// an available direct descriptor instead of having the application pass one
/// in. The picked direct descriptor will be returned in cqe->res, or -ENFILE
/// if the space is full.
pub const IORING_FILE_INDEX_ALLOC: u32 = !0u32;

#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum io_uring_sqe_flags_bit {
    IOSQE_FIXED_FILE_BIT = 0,
    IOSQE_IO_DRAIN_BIT = 1,
    IOSQE_IO_LINK_BIT = 2,
    IOSQE_IO_HARDLINK_BIT = 3,
    IOSQE_ASYNC_BIT = 4,
    IOSQE_BUFFER_SELECT_BIT = 5,
    IOSQE_CQE_SKIP_SUCCESS_BIT = 6,
}

/// sqe->flags - use fixed fileset
pub const IOSQE_FIXED_FILE: u32 = 1 << 0;
/// issue after inflight IO
pub const IOSQE_IO_DRAIN: u32 = 1 << 1;
/// links next sqe
pub const IOSQE_IO_LINK: u32 = 1 << 2;
/// like LINK, but stronger
pub const IOSQE_IO_HARDLINK: u32 = 1 << 3;
/// always go async
pub const IOSQE_ASYNC: u32 = 1 << 4;
/// select buffer from sqe->buf_group
pub const IOSQE_BUFFER_SELECT: u32 = 1 << 5;
/// don't post CQE if request succeeded
pub const IOSQE_CQE_SKIP_SUCCESS: u32 = 1 << 6;

/// io_uring_setup() flags
/// io_context is polled
pub const IORING_SETUP_IOPOLL: u32 = 1 << 0;
/// SQ poll thread
pub const IORING_SETUP_SQPOLL: u32 = 1 << 1;
/// sq_thread_cpu is valid
pub const IORING_SETUP_SQ_AFF: u32 = 1 << 2;
/// app defines CQ size
pub const IORING_SETUP_CQSIZE: u32 = 1 << 3;
/// clamp SQ/CQ ring sizes
pub const IORING_SETUP_CLAMP: u32 = 1 << 4;
/// attach to existing wq
pub const IORING_SETUP_ATTACH_WQ: u32 = 1 << 5;
/// start with ring disabled
pub const IORING_SETUP_R_DISABLED: u32 = 1 << 6;
/// continue submit on error
pub const IORING_SETUP_SUBMIT_ALL: u32 = 1 << 7;
/// Cooperative task running. When requests complete, they often require
/// forcing the submitter to transition to the kernel to complete. If this
/// flag is set, work will be done when the task transitions anyway, rather
/// than force an inter-processor interrupt reschedule. This avoids interrupting
/// a task running in userspace, and saves an IPI.
pub const IORING_SETUP_COOP_TASKRUN: u32 = 1 << 8;
/// If COOP_TASKRUN is set, get notified if task work is available for
/// running and a kernel transition would be needed to run it. This sets
/// IORING_SQ_TASKRUN in the sq ring flags. Not valid with COOP_TASKRUN.
pub const IORING_SETUP_TASKRUN_FLAG: u32 = 1 << 9;
/// SQEs are 128 byte
pub const IORING_SETUP_SQE128: u32 = 1 << 10;
/// CQEs are 32 byte
pub const IORING_SETUP_CQE32: u32 = 1 << 11;
/// Only one task is allowed to submit requests
pub const IORING_SETUP_SINGLE_ISSUER: u32 = 1 << 12;
/// Defer running task work to get events.
/// Rather than running bits of task work whenever the task transitions
/// try to do it just before it is needed.
pub const IORING_SETUP_DEFER_TASKRUN: u32 = 1 << 13;
/// Application provides the memory for the rings
pub const IORING_SETUP_NO_MMAP: u32 = 1 << 14;
/// Register the ring fd in itself for use with
/// IORING_REGISTER_USE_REGISTERED_RING; return a registered fd index rather
/// than an fd.
pub const IORING_SETUP_REGISTERED_FD_ONLY: u32 = 1 << 15;
/// Removes indirection through the SQ index array.
pub const IORING_SETUP_NO_SQARRAY: u32 = 1 << 16;
/// Use hybrid poll in iopoll process
pub const IORING_SETUP_HYBRID_IOPOLL: u32 = 1 << 17;
/// Allow both 16b and 32b CQEs. If a 32b CQE is posted, it will have
/// IORING_CQE_F_32 set in cqe->flags.
pub const IORING_SETUP_CQE_MIXED: u32 = 1 << 18;
/// Allow both 64b and 128b SQEs. If a 128b SQE is posted, it will use a 128b
/// opcode.
pub const IORING_SETUP_SQE_MIXED: u32 = 1 << 19;
/// When set, io_uring ignores SQ head and tail and fetches SQEs to submit
/// starting from index 0 instead from the index stored in the head pointer.
/// IOW, the user should place all SQE at the beginning of the SQ memory
/// before issuing a submission syscall.
///
/// It requires IORING_SETUP_NO_SQARRAY and is incompatible with
/// IORING_SETUP_SQPOLL. The user must also never change the SQ head and tail
/// values and keep it set to 0. Any other value is undefined behaviour.
pub const IORING_SETUP_SQ_REWIND: u32 = 1 << 20;

#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum io_uring_op {
    IORING_OP_NOP = 0,
    IORING_OP_READV = 1,
    IORING_OP_WRITEV = 2,
    IORING_OP_FSYNC = 3,
    IORING_OP_READ_FIXED = 4,
    IORING_OP_WRITE_FIXED = 5,
    IORING_OP_POLL_ADD = 6,
    IORING_OP_POLL_REMOVE = 7,
    IORING_OP_SYNC_FILE_RANGE = 8,
    IORING_OP_SENDMSG = 9,
    IORING_OP_RECVMSG = 10,
    IORING_OP_TIMEOUT = 11,
    IORING_OP_TIMEOUT_REMOVE = 12,
    IORING_OP_ACCEPT = 13,
    IORING_OP_ASYNC_CANCEL = 14,
    IORING_OP_LINK_TIMEOUT = 15,
    IORING_OP_CONNECT = 16,
    IORING_OP_FALLOCATE = 17,
    IORING_OP_OPENAT = 18,
    IORING_OP_CLOSE = 19,
    IORING_OP_FILES_UPDATE = 20,
    IORING_OP_STATX = 21,
    IORING_OP_READ = 22,
    IORING_OP_WRITE = 23,
    IORING_OP_FADVISE = 24,
    IORING_OP_MADVISE = 25,
    IORING_OP_SEND = 26,
    IORING_OP_RECV = 27,
    IORING_OP_OPENAT2 = 28,
    IORING_OP_EPOLL_CTL = 29,
    IORING_OP_SPLICE = 30,
    IORING_OP_PROVIDE_BUFFERS = 31,
    IORING_OP_REMOVE_BUFFERS = 32,
    IORING_OP_TEE = 33,
    IORING_OP_SHUTDOWN = 34,
    IORING_OP_RENAMEAT = 35,
    IORING_OP_UNLINKAT = 36,
    IORING_OP_MKDIRAT = 37,
    IORING_OP_SYMLINKAT = 38,
    IORING_OP_LINKAT = 39,
    IORING_OP_MSG_RING = 40,
    IORING_OP_FSETXATTR = 41,
    IORING_OP_SETXATTR = 42,
    IORING_OP_FGETXATTR = 43,
    IORING_OP_GETXATTR = 44,
    IORING_OP_SOCKET = 45,
    IORING_OP_URING_CMD = 46,
    IORING_OP_SEND_ZC = 47,
    IORING_OP_SENDMSG_ZC = 48,
    IORING_OP_READ_MULTISHOT = 49,
    IORING_OP_WAITID = 50,
    IORING_OP_FUTEX_WAIT = 51,
    IORING_OP_FUTEX_WAKE = 52,
    IORING_OP_FUTEX_WAITV = 53,
    IORING_OP_FIXED_FD_INSTALL = 54,
    IORING_OP_FTRUNCATE = 55,
    IORING_OP_BIND = 56,
    IORING_OP_LISTEN = 57,
    IORING_OP_RECV_ZC = 58,
    IORING_OP_EPOLL_WAIT = 59,
    IORING_OP_READV_FIXED = 60,
    IORING_OP_WRITEV_FIXED = 61,
    IORING_OP_PIPE = 62,
    IORING_OP_NOP128 = 63,
    IORING_OP_URING_CMD128 = 64,
    /// this goes last, obviously
    IORING_OP_LAST = 65,
}

/// sqe->uring_cmd_flags top 8bits aren't available for userspace
/// IORING_URING_CMD_FIXED use registered buffer; pass this flag
/// along with setting sqe->buf_index.
pub const IORING_URING_CMD_FIXED: u32 = 1 << 0;
pub const IORING_URING_CMD_MASK: u32 = IORING_URING_CMD_FIXED;

/// sqe->fsync_flags
pub const IORING_FSYNC_DATASYNC: u32 = 1 << 0;

/// sqe->timeout_flags
pub const IORING_TIMEOUT_ABS: u32 = 1 << 0;
pub const IORING_TIMEOUT_UPDATE: u32 = 1 << 1;
pub const IORING_TIMEOUT_BOOTTIME: u32 = 1 << 2;
pub const IORING_TIMEOUT_REALTIME: u32 = 1 << 3;
pub const IORING_LINK_TIMEOUT_UPDATE: u32 = 1 << 4;
pub const IORING_TIMEOUT_ETIME_SUCCESS: u32 = 1 << 5;
pub const IORING_TIMEOUT_MULTISHOT: u32 = 1 << 6;
pub const IORING_TIMEOUT_CLOCK_MASK: u32 = IORING_TIMEOUT_BOOTTIME | IORING_TIMEOUT_REALTIME;
pub const IORING_TIMEOUT_UPDATE_MASK: u32 = IORING_TIMEOUT_UPDATE | IORING_LINK_TIMEOUT_UPDATE;

/// sqe->splice_flags - extends splice(2) flags
/// the last bit of __u32
pub const SPLICE_F_FD_IN_FIXED: u32 = 1 << 31;

/// POLL_ADD flags. Note that since sqe->poll_events is the flag space, the
/// command flags for POLL_ADD are stored in sqe->len.
///
/// IORING_POLL_ADD_MULTI Multishot poll. Sets IORING_CQE_F_MORE if
/// the poll handler will continue to report CQEs on behalf of the same SQE.
///
/// IORING_POLL_UPDATE Update existing poll request, matching
/// sqe->addr as the old user_data field.
///
/// IORING_POLL_LEVEL Level triggered poll.
pub const IORING_POLL_ADD_MULTI: u32 = 1 << 0;
pub const IORING_POLL_UPDATE_EVENTS: u32 = 1 << 1;
pub const IORING_POLL_UPDATE_USER_DATA: u32 = 1 << 2;
pub const IORING_POLL_ADD_LEVEL: u32 = 1 << 3;

/// ASYNC_CANCEL flags.
///
/// IORING_ASYNC_CANCEL_ALL Cancel all requests that match the given key
/// IORING_ASYNC_CANCEL_FD Key off 'fd' for cancelation rather than the
/// request 'user_data'
/// IORING_ASYNC_CANCEL_ANY Match any request
/// IORING_ASYNC_CANCEL_FD_FIXED 'fd' passed in is a fixed descriptor
/// IORING_ASYNC_CANCEL_USERDATA Match on user_data, default for no other key
/// IORING_ASYNC_CANCEL_OP Match request based on opcode
pub const IORING_ASYNC_CANCEL_ALL: u32 = 1 << 0;
pub const IORING_ASYNC_CANCEL_FD: u32 = 1 << 1;
pub const IORING_ASYNC_CANCEL_ANY: u32 = 1 << 2;
pub const IORING_ASYNC_CANCEL_FD_FIXED: u32 = 1 << 3;
pub const IORING_ASYNC_CANCEL_USERDATA: u32 = 1 << 4;
pub const IORING_ASYNC_CANCEL_OP: u32 = 1 << 5;

/// send/sendmsg and recv/recvmsg flags (sqe->ioprio)
pub const IORING_RECVSEND_POLL_FIRST: u32 = 1 << 0;
pub const IORING_RECV_MULTISHOT: u32 = 1 << 1;
pub const IORING_RECVSEND_FIXED_BUF: u32 = 1 << 2;
pub const IORING_SEND_ZC_REPORT_USAGE: u32 = 1 << 3;
pub const IORING_RECVSEND_BUNDLE: u32 = 1 << 4;
pub const IORING_SEND_VECTORIZED: u32 = 1 << 5;

/// cqe.res for IORING_CQE_F_NOTIF if
/// IORING_SEND_ZC_REPORT_USAGE was requested
///
/// It should be treated as a flag, all other
/// bits of cqe.res should be treated as reserved!
pub const IORING_NOTIF_USAGE_ZC_COPIED: u32 = 1 << 31;

/// accept flags stored in sqe->ioprio
pub const IORING_ACCEPT_MULTISHOT: u32 = 1 << 0;
pub const IORING_ACCEPT_DONTWAIT: u32 = 1 << 1;
pub const IORING_ACCEPT_POLL_FIRST: u32 = 1 << 2;

/// IORING_OP_MSG_RING command types, stored in sqe->addr
#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum io_uring_msg_ring_flags {
    /// pass sqe->len as 'res' and off as user_data
    IORING_MSG_DATA = 0,
    /// send a registered fd to another ring
    IORING_MSG_SEND_FD = 1,
}

/// IORING_OP_MSG_RING flags (sqe->msg_ring_flags)
///
/// IORING_MSG_RING_CQE_SKIP Don't post a CQE to the target ring. Not
/// applicable for IORING_MSG_DATA, obviously.
pub const IORING_MSG_RING_CQE_SKIP: u32 = 1 << 0;
/// Pass through the flags from sqe->file_index to cqe->flags
pub const IORING_MSG_RING_FLAGS_PASS: u32 = 1 << 1;

/// IORING_OP_FIXED_FD_INSTALL flags (sqe->install_fd_flags)
///
/// IORING_FIXED_FD_NO_CLOEXEC Don't mark the fd as O_CLOEXEC
pub const IORING_FIXED_FD_NO_CLOEXEC: u32 = 1 << 0;

/// IORING_OP_NOP flags (sqe->nop_flags)
///
/// IORING_NOP_INJECT_RESULT Inject result from sqe->result
pub const IORING_NOP_INJECT_RESULT: u32 = 1 << 0;
pub const IORING_NOP_CQE32: u32 = 1 << 5;

/// IO completion data structure (Completion Queue Entry)
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_cqe {
    /// sqe->user_data value passed back
    pub user_data: __u64,
    /// result code for this event
    pub res: __s32,
    pub flags: __u32,
    /// If the ring is initialized with IORING_SETUP_CQE32, then this field
    /// contains 16-bytes of padding, doubling the size of the CQE.
    pub big_cqe: [__u64; 0],
}

/// cqe->flags
///
/// IORING_CQE_F_BUFFER If set, the upper 16 bits are the buffer ID
/// IORING_CQE_F_MORE If set, parent SQE will generate more CQE entries
/// IORING_CQE_F_SOCK_NONEMPTY If set, more data to read after socket recv
/// IORING_CQE_F_NOTIF Set for notification CQEs. Can be used to distinct
/// them from sends.
/// IORING_CQE_F_BUF_MORE If set, the buffer ID set in the completion will get
/// more completions. In other words, the buffer is being
/// partially consumed, and will be used by the kernel for
/// more completions. This is only set for buffers used via
/// the incremental buffer consumption, as provided by
/// a ring buffer setup with IOU_PBUF_RING_INC. For any
/// other provided buffer type, all completions with a
/// buffer passed back is automatically returned to the
/// application.
/// IORING_CQE_F_SKIP If set, then the application/liburing must ignore this
/// CQE. It's only purpose is to fill a gap in the ring,
/// if a large CQE is attempted posted when the ring has
/// just a single small CQE worth of space left before
/// wrapping.
/// IORING_CQE_F_32 If set, this is a 32b/big-cqe posting. Use with rings
/// setup in a mixed CQE mode, where both 16b and 32b
/// CQEs may be posted to the CQ ring.
pub const IORING_CQE_F_BUFFER: u32 = 1 << 0;
pub const IORING_CQE_F_MORE: u32 = 1 << 1;
pub const IORING_CQE_F_SOCK_NONEMPTY: u32 = 1 << 2;
pub const IORING_CQE_F_NOTIF: u32 = 1 << 3;
pub const IORING_CQE_F_BUF_MORE: u32 = 1 << 4;
pub const IORING_CQE_F_SKIP: u32 = 1 << 5;
pub const IORING_CQE_F_32: u32 = 1 << 15;

pub const IORING_CQE_BUFFER_SHIFT: u32 = 16;

/// Magic offsets for the application to mmap the data it needs
pub const IORING_OFF_SQ_RING: u64 = 0;
pub const IORING_OFF_CQ_RING: u64 = 0x8000000;
pub const IORING_OFF_SQES: u64 = 0x10000000;
pub const IORING_OFF_PBUF_RING: u64 = 0x80000000;
pub const IORING_OFF_PBUF_SHIFT: u64 = 16;
pub const IORING_OFF_MMAP_MASK: u64 = 0xf8000000;

/// Filled with the offset for mmap(2)
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_sqring_offsets {
    pub head: __u32,
    pub tail: __u32,
    pub ring_mask: __u32,
    pub ring_entries: __u32,
    pub flags: __u32,
    pub dropped: __u32,
    pub array: __u32,
    pub resv1: __u32,
    pub user_addr: __u64,
}

/// sq_ring->flags
/// needs io_uring_enter wakeup
pub const IORING_SQ_NEED_WAKEUP: u32 = 1 << 0;
/// CQ ring is overflown
pub const IORING_SQ_CQ_OVERFLOW: u32 = 1 << 1;
/// task should enter the kernel
pub const IORING_SQ_TASKRUN: u32 = 1 << 2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_cqring_offsets {
    pub head: __u32,
    pub tail: __u32,
    pub ring_mask: __u32,
    pub ring_entries: __u32,
    pub overflow: __u32,
    pub cqes: __u32,
    pub flags: __u32,
    pub resv1: __u32,
    pub user_addr: __u64,
}

/// cq_ring->flags
/// disable eventfd notifications
pub const IORING_CQ_EVENTFD_DISABLED: u32 = 1 << 0;

/// io_uring_enter(2) flags
pub const IORING_ENTER_GETEVENTS: u32 = 1 << 0;
pub const IORING_ENTER_SQ_WAKEUP: u32 = 1 << 1;
pub const IORING_ENTER_SQ_WAIT: u32 = 1 << 2;
pub const IORING_ENTER_EXT_ARG: u32 = 1 << 3;
pub const IORING_ENTER_REGISTERED_RING: u32 = 1 << 4;
pub const IORING_ENTER_ABS_TIMER: u32 = 1 << 5;
pub const IORING_ENTER_EXT_ARG_REG: u32 = 1 << 6;
pub const IORING_ENTER_NO_IOWAIT: u32 = 1 << 7;

/// Passed in for io_uring_setup(2). Copied back with updated info on success
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_params {
    pub sq_entries: __u32,
    pub cq_entries: __u32,
    pub flags: __u32,
    pub sq_thread_cpu: __u32,
    pub sq_thread_idle: __u32,
    pub features: __u32,
    pub wq_fd: __u32,
    pub resv: [__u32; 3],
    pub sq_off: io_sqring_offsets,
    pub cq_off: io_cqring_offsets,
}

/// io_uring_params->features flags
pub const IORING_FEAT_SINGLE_MMAP: u32 = 1 << 0;
pub const IORING_FEAT_NODROP: u32 = 1 << 1;
pub const IORING_FEAT_SUBMIT_STABLE: u32 = 1 << 2;
pub const IORING_FEAT_RW_CUR_POS: u32 = 1 << 3;
pub const IORING_FEAT_CUR_PERSONALITY: u32 = 1 << 4;
pub const IORING_FEAT_FAST_POLL: u32 = 1 << 5;
pub const IORING_FEAT_POLL_32BITS: u32 = 1 << 6;
pub const IORING_FEAT_SQPOLL_NONFIXED: u32 = 1 << 7;
pub const IORING_FEAT_EXT_ARG: u32 = 1 << 8;
pub const IORING_FEAT_NATIVE_WORKERS: u32 = 1 << 9;
pub const IORING_FEAT_RSRC_TAGS: u32 = 1 << 10;
pub const IORING_FEAT_CQE_SKIP: u32 = 1 << 11;
pub const IORING_FEAT_LINKED_FILE: u32 = 1 << 12;
pub const IORING_FEAT_REG_REG_RING: u32 = 1 << 13;
pub const IORING_FEAT_RECVSEND_BUNDLE: u32 = 1 << 14;
pub const IORING_FEAT_MIN_TIMEOUT: u32 = 1 << 15;
pub const IORING_FEAT_RW_ATTR: u32 = 1 << 16;
pub const IORING_FEAT_NO_IOWAIT: u32 = 1 << 17;

/// io_uring_register(2) opcodes and arguments
#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum io_uring_register_op {
    IORING_REGISTER_BUFFERS = 0,
    IORING_UNREGISTER_BUFFERS = 1,
    IORING_REGISTER_FILES = 2,
    IORING_UNREGISTER_FILES = 3,
    IORING_REGISTER_EVENTFD = 4,
    IORING_UNREGISTER_EVENTFD = 5,
    IORING_REGISTER_FILES_UPDATE = 6,
    IORING_REGISTER_EVENTFD_ASYNC = 7,
    IORING_REGISTER_PROBE = 8,
    IORING_REGISTER_PERSONALITY = 9,
    IORING_UNREGISTER_PERSONALITY = 10,
    IORING_REGISTER_RESTRICTIONS = 11,
    IORING_REGISTER_ENABLE_RINGS = 12,
    /// extended with tagging
    IORING_REGISTER_FILES2 = 13,
    IORING_REGISTER_FILES_UPDATE2 = 14,
    IORING_REGISTER_BUFFERS2 = 15,
    IORING_REGISTER_BUFFERS_UPDATE = 16,
    /// set/clear io-wq thread affinities
    IORING_REGISTER_IOWQ_AFF = 17,
    IORING_UNREGISTER_IOWQ_AFF = 18,
    /// set/get max number of io-wq workers
    IORING_REGISTER_IOWQ_MAX_WORKERS = 19,
    /// register/unregister io_uring fd with the ring
    IORING_REGISTER_RING_FDS = 20,
    IORING_UNREGISTER_RING_FDS = 21,
    /// register ring based provide buffer group
    IORING_REGISTER_PBUF_RING = 22,
    IORING_UNREGISTER_PBUF_RING = 23,
    /// sync cancelation API
    IORING_REGISTER_SYNC_CANCEL = 24,
    /// register a range of fixed file slots for automatic slot allocation
    IORING_REGISTER_FILE_ALLOC_RANGE = 25,
    /// return status information for a buffer group
    IORING_REGISTER_PBUF_STATUS = 26,
    /// set/clear busy poll settings
    IORING_REGISTER_NAPI = 27,
    IORING_UNREGISTER_NAPI = 28,
    IORING_REGISTER_CLOCK = 29,
    /// clone registered buffers from source ring to current ring
    IORING_REGISTER_CLONE_BUFFERS = 30,
    /// send MSG_RING without having a ring
    IORING_REGISTER_SEND_MSG_RING = 31,
    /// register a netdev hw rx queue for zerocopy
    IORING_REGISTER_ZCRX_IFQ = 32,
    /// resize CQ ring
    IORING_REGISTER_RESIZE_RINGS = 33,
    IORING_REGISTER_MEM_REGION = 34,
    /// query various aspects of io_uring, see linux/io_uring/query.h
    IORING_REGISTER_QUERY = 35,
    /// this goes last
    IORING_REGISTER_LAST = 36,
}

/// flag added to the opcode to use a registered ring fd
pub const IORING_REGISTER_USE_REGISTERED_RING: u32 = 1u32 << 31;

/// io-wq worker categories
#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum io_wq_type {
    IO_WQ_BOUND = 0,
    IO_WQ_UNBOUND = 1,
}

/// deprecated, see struct io_uring_rsrc_update
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_files_update {
    pub offset: __u32,
    pub resv: __u32,
    /// __s32 *
    pub fds: __aligned_u64,
}

/// Memory region types
pub const IORING_MEM_REGION_TYPE_USER: u32 = 1;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_region_desc {
    pub user_addr: __u64,
    pub size: __u64,
    pub flags: __u32,
    pub id: __u32,
    pub mmap_offset: __u64,
    pub __resv: [__u64; 4],
}

/// expose the region as registered wait arguments
pub const IORING_MEM_REGION_REG_WAIT_ARG: u32 = 1;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_mem_region_reg {
    /// struct io_uring_region_desc *
    pub region_uptr: __u64,
    pub flags: __u64,
    pub __resv: [__u64; 2],
}

/// Register a fully sparse file space, rather than pass in an array of all
/// -1 file descriptors.
pub const IORING_RSRC_REGISTER_SPARSE: u32 = 1 << 0;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_rsrc_register {
    pub nr: __u32,
    pub flags: __u32,
    pub resv2: __u64,
    pub data: __aligned_u64,
    pub tags: __aligned_u64,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_rsrc_update {
    pub offset: __u32,
    pub resv: __u32,
    pub data: __aligned_u64,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_rsrc_update2 {
    pub offset: __u32,
    pub resv: __u32,
    pub data: __aligned_u64,
    pub tags: __aligned_u64,
    pub nr: __u32,
    pub resv2: __u32,
}

/// Skip updating fd indexes set to this value in the fd table
pub const IORING_REGISTER_FILES_SKIP: i32 = -2;

pub const IO_URING_OP_SUPPORTED: u32 = 1 << 0;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_probe_op {
    pub op: __u8,
    pub resv: __u8,
    /// IO_URING_OP_* flags
    pub flags: __u16,
    pub resv2: __u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_probe {
    /// last opcode supported
    pub last_op: __u8,
    /// length of ops[] array below
    pub ops_len: __u8,
    pub resv: __u16,
    pub resv2: [__u32; 3],
    pub ops: [io_uring_probe_op; 0],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_restriction {
    pub opcode: __u16,
    pub __bindgen_anon_1: io_uring_restriction__bindgen_ty_1,
    pub resv: __u8,
    pub resv2: [__u32; 3],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union io_uring_restriction__bindgen_ty_1 {
    /// IORING_RESTRICTION_REGISTER_OP
    pub register_op: __u8,
    /// IORING_RESTRICTION_SQE_OP
    pub sqe_op: __u8,
    /// IORING_RESTRICTION_SQE_FLAGS_*
    pub sqe_flags: __u8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_clock_register {
    pub clockid: __u32,
    pub __resv: [__u32; 3],
}

pub const IORING_REGISTER_SRC_REGISTERED: u32 = 1 << 0;
pub const IORING_REGISTER_DST_REPLACE: u32 = 1 << 1;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_clone_buffers {
    pub src_fd: __u32,
    pub flags: __u32,
    pub src_off: __u32,
    pub dst_off: __u32,
    pub nr: __u32,
    pub pad: [__u32; 3],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_buf {
    pub addr: __u64,
    pub len: __u32,
    pub bid: __u16,
    pub resv: __u16,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_buf_ring {
    pub __bindgen_anon_1: io_uring_buf_ring__bindgen_ty_1,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union io_uring_buf_ring__bindgen_ty_1 {
    pub __bindgen_anon_1: io_uring_buf_ring__bindgen_ty_1__bindgen_ty_1,
    pub bufs: [io_uring_buf; 0],
}

/// To avoid spilling into more pages than we need to, the
/// ring tail is overlaid with the io_uring_buf->resv field.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_buf_ring__bindgen_ty_1__bindgen_ty_1 {
    pub resv1: __u64,
    pub resv2: __u32,
    pub resv3: __u16,
    pub tail: __u16,
}

/// Flags for IORING_REGISTER_PBUF_RING.
///
/// IOU_PBUF_RING_MMAP: If set, kernel will allocate the memory for the ring.
/// The application must not set a ring_addr in struct
/// io_uring_buf_reg, instead it must subsequently call
/// mmap(2) with the offset set as:
/// IORING_OFF_PBUF_RING | (bgid << IORING_OFF_PBUF_SHIFT)
/// to get a virtual mapping for the ring.
/// IOU_PBUF_RING_INC: If set, buffers consumed from this buffer ring can be
/// consumed incrementally. Normally one (or more) buffers
/// are fully consumed. With incremental consumptions, it's
/// feasible to register big ranges of buffers, and each
/// use of it will consume only as much as it needs. This
/// requires that both the kernel and application keep
/// track of where the current read/recv index is at.
#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum io_uring_register_pbuf_ring_flags {
    IOU_PBUF_RING_MMAP = 1,
    IOU_PBUF_RING_INC = 2,
}

/// argument for IORING_(UN)REGISTER_PBUF_RING
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_buf_reg {
    pub ring_addr: __u64,
    pub ring_entries: __u32,
    pub bgid: __u16,
    pub flags: __u16,
    pub resv: [__u64; 3],
}

/// argument for IORING_REGISTER_PBUF_STATUS
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_buf_status {
    /// input
    pub buf_group: __u32,
    /// output
    pub head: __u32,
    pub resv: [__u32; 8],
}

/// argument for IORING_(UN)REGISTER_NAPI
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_napi {
    pub busy_poll_to: __u32,
    pub prefer_busy_poll: __u8,
    pub pad: [__u8; 3],
    pub resv: __u64,
}

/// io_uring_restriction->opcode values
#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum io_uring_register_restriction_op {
    /// Allow an io_uring_register(2) opcode
    IORING_RESTRICTION_REGISTER_OP = 0,
    /// Allow an sqe opcode
    IORING_RESTRICTION_SQE_OP = 1,
    /// Allow sqe flags
    IORING_RESTRICTION_SQE_FLAGS_ALLOWED = 2,
    /// Require sqe flags (these flags must be set on each submission)
    IORING_RESTRICTION_SQE_FLAGS_REQUIRED = 3,
    IORING_RESTRICTION_LAST = 4,
}

pub const IORING_REG_WAIT_TS: u32 = 1 << 0;

/// Argument for io_uring_enter(2) with
/// IORING_GETEVENTS | IORING_ENTER_EXT_ARG_REG set, where the actual argument
/// is an index into a previously registered fixed wait region described by
/// the below structure.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_reg_wait {
    pub ts: __kernel_timespec,
    pub min_wait_usec: __u32,
    pub flags: __u32,
    pub sigmask: __u64,
    pub sigmask_sz: __u32,
    pub pad: [__u32; 3],
    pub pad2: [__u64; 2],
}

/// Argument for io_uring_enter(2) with IORING_GETEVENTS | IORING_ENTER_EXT_ARG
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_getevents_arg {
    pub sigmask: __u64,
    pub sigmask_sz: __u32,
    pub min_wait_usec: __u32,
    pub ts: __u64,
}

/// Argument for IORING_REGISTER_SYNC_CANCEL
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_sync_cancel_reg {
    pub addr: __u64,
    pub fd: __s32,
    pub flags: __u32,
    pub timeout: __kernel_timespec,
    pub opcode: __u8,
    pub pad: [__u8; 7],
    pub pad2: [__u64; 3],
}

/// Argument for IORING_REGISTER_FILE_ALLOC_RANGE
/// The range is specified as [off, off + len)
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_file_index_range {
    pub off: __u32,
    pub len: __u32,
    pub resv: __u64,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_recvmsg_out {
    pub namelen: __u32,
    pub controllen: __u32,
    pub payloadlen: __u32,
    pub flags: __u32,
}

/// Argument for IORING_OP_URING_CMD when file is a socket
#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum io_uring_socket_op {
    SOCKET_URING_OP_SIOCINQ = 0,
    SOCKET_URING_OP_SIOCOUTQ = 1,
    SOCKET_URING_OP_GETSOCKOPT = 2,
    SOCKET_URING_OP_SETSOCKOPT = 3,
    SOCKET_URING_OP_TX_TIMESTAMP = 4,
    SOCKET_URING_OP_GETSOCKNAME = 5,
}

/// SOCKET_URING_OP_TX_TIMESTAMP definitions
pub const IORING_TIMESTAMP_HW_SHIFT: u32 = 16;
/// The cqe->flags bit from which the timestamp type is stored
pub const IORING_TIMESTAMP_TYPE_SHIFT: u32 = IORING_TIMESTAMP_HW_SHIFT + 1;
/// The cqe->flags flag signifying whether it's a hardware timestamp
pub const IORING_CQE_F_TSTAMP_HW: u32 = 1u32 << IORING_TIMESTAMP_HW_SHIFT;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_timespec {
    pub tv_sec: __u64,
    pub tv_nsec: __u64,
}

/// Zero copy receive refill queue entry
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_zcrx_rqe {
    pub off: __u64,
    pub len: __u32,
    pub __pad: __u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_zcrx_cqe {
    pub off: __u64,
    pub __pad: __u64,
}

/// The bit from which area id is encoded into offsets
pub const IORING_ZCRX_AREA_SHIFT: u32 = 48;
pub const IORING_ZCRX_AREA_MASK: u64 = !((1u64 << IORING_ZCRX_AREA_SHIFT) - 1);

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_zcrx_offsets {
    pub head: __u32,
    pub tail: __u32,
    pub rqes: __u32,
    pub __resv2: __u32,
    pub __resv: [__u64; 2],
}

#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum io_uring_zcrx_area_flags {
    IORING_ZCRX_AREA_DMABUF = 1,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_zcrx_area_reg {
    pub addr: __u64,
    pub len: __u64,
    pub rq_area_token: __u64,
    pub flags: __u32,
    pub dmabuf_fd: __u32,
    pub __resv2: [__u64; 2],
}

/// Argument for IORING_REGISTER_ZCRX_IFQ
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_uring_zcrx_ifq_reg {
    pub if_idx: __u32,
    pub if_rxq: __u32,
    pub rq_entries: __u32,
    pub flags: __u32,
    /// pointer to struct io_uring_zcrx_area_reg
    pub area_ptr: __u64,
    /// struct io_uring_region_desc *
    pub region_ptr: __u64,
    pub offsets: io_uring_zcrx_offsets,
    pub zcrx_id: __u32,
    pub __resv2: __u32,
    pub __resv: [__u64; 3],
}
