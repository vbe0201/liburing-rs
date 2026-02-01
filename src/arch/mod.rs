// SPDX-License-Identifier: MIT
// Architecture-specific module
// Syscall implementations are architecture-dependent

pub mod syscall_defs;

// Architecture-specific syscall implementations
// These modules provide the low-level __do_syscall0 through __do_syscall6 functions

#[cfg(target_arch = "x86_64")]
pub mod x86;

#[cfg(target_arch = "aarch64")]
pub mod aarch64;

#[cfg(target_arch = "riscv64")]
pub mod riscv64;

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "riscv64")))]
pub mod generic;

// Re-export the syscall module for the current architecture
#[cfg(target_arch = "x86_64")]
pub use x86::syscall;

#[cfg(target_arch = "aarch64")]
pub use aarch64::syscall;

#[cfg(target_arch = "riscv64")]
pub use riscv64::syscall;

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "riscv64")))]
pub use generic::syscall;
