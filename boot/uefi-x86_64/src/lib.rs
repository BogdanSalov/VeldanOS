#![no_std]

//! Loader primitives for the x86_64 UEFI producer.
//! Wire-format encoding remains separate while the UBS ABI is a design draft.

pub mod elf;
pub mod elf_loader;
pub mod descriptor_tables;
pub mod exception_handlers;
pub mod kernel_file;
pub mod loader_image;
pub mod memory_map;
pub mod memory_inventory;
pub mod machine_state;
pub mod paging;
pub mod ubs;
pub mod transition_resources;
pub mod transition_mapping;
