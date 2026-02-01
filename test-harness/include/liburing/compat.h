/* SPDX-License-Identifier: MIT */
/*
 * Compatibility header stub for Rust liburing test harness.
 * Uses fallback definitions for all optional types to ensure
 * consistent behavior across different host systems.
 */
#ifndef LIBURING_COMPAT_H
#define LIBURING_COMPAT_H

#include <stdint.h>
#include <inttypes.h>

/* Fallback for __kernel_rwf_t - check if linux/fs.h defines it */
#if defined(__has_include) && __has_include(<linux/fs.h>)
#include <linux/fs.h>
#endif
#ifndef __kernel_rwf_t
typedef int __kernel_rwf_t;
#endif

/* Fallback for __kernel_timespec */
#if defined(__has_include)
#if __has_include(<linux/time_types.h>)
#include <linux/time_types.h>
#else
struct __kernel_timespec {
	int64_t		tv_sec;
	long long	tv_nsec;
};
#endif
#define UAPI_LINUX_IO_URING_H_SKIP_LINUX_TIME_TYPES_H 1
#else
struct __kernel_timespec {
	int64_t		tv_sec;
	long long	tv_nsec;
};
#define UAPI_LINUX_IO_URING_H_SKIP_LINUX_TIME_TYPES_H 1
#endif

/* Fallback for struct open_how */
#if defined(__has_include) && __has_include(<linux/openat2.h>)
#include <linux/openat2.h>
#else
struct open_how {
	uint64_t	flags;
	uint64_t	mode;
	uint64_t	resolve;
};
#endif

/* Futex types - include system header if available */
#ifndef FUTEX_32
#define FUTEX_32	2
#endif
#ifndef FUTEX_WAITV_MAX
#define FUTEX_WAITV_MAX	128
#endif

#if defined(__has_include) && __has_include(<linux/futex.h>)
#include <linux/futex.h>
/* linux/futex.h provides futex_waitv, no fallback needed */
#else
struct futex_waitv {
	uint64_t	val;
	uint64_t	uaddr;
	uint32_t	flags;
	uint32_t	__reserved;
};
#endif

/* idtype_t - include sys/wait.h which provides this on glibc systems */
#include <sys/wait.h>
/* sys/wait.h should provide idtype_t and P_ALL/P_PID/P_PGID on modern systems.
 * If not, we'd need a fallback, but most systems have this now. */

/* Fallback for BLOCK_URING_CMD_DISCARD */
#include <linux/ioctl.h>

#ifndef BLOCK_URING_CMD_DISCARD
#define BLOCK_URING_CMD_DISCARD			_IO(0x12, 0)
#endif

#endif /* LIBURING_COMPAT_H */
