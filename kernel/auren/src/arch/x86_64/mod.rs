mod tables;

/// Install the boot processor's early exception delivery mechanism.
/// Must be called once, with external interrupts disabled, after validating UBS.
pub unsafe fn install_early_events() {
    unsafe { tables::install() }
}

pub(crate) mod entry;
#[cfg(feature = "system")]
pub(crate) mod memory;
#[cfg(feature = "system")]
pub(crate) mod platform;
