#![no_std]

//! Loader primitives for the x86_64 UEFI producer.
//! Wire-format encoding remains separate while the UBS ABI is a design draft.

pub mod elf;
pub mod elf_loader;
pub mod kernel_file;
pub mod paging;
pub mod ubs;
