mod tables;

/// Install the boot processor's early exception delivery mechanism.
/// Must be called once, with external interrupts disabled, after validating UBS.
pub unsafe fn install_early_events() {
    unsafe { tables::install() }
}
