#[cfg(target_arch = "x86_64")]
pub mod x86_64;

// The selected backend implements the operations used by shared runtime code.
#[cfg(all(target_arch = "x86_64", feature = "system"))]
pub(crate) use x86_64::platform;
