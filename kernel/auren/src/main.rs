#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

#[cfg(not(target_os = "none"))]
fn main() {}

#[cfg(target_os = "none")]
mod arch;
#[cfg(all(target_os = "none", target_arch = "x86_64"))]
use arch::x86_64::entry;
#[cfg(target_os = "none")]
mod events;

#[cfg(all(target_os = "none", feature = "system"))]
mod runtime;
