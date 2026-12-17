//! Common early event reporting, independent of the delivery mechanism.

/// A fatal processor event. The raw identifier is meaningful to its source.
pub struct FatalEvent {
    pub source: &'static str,
    pub identifier: u64,
}

/// Early events cannot be resumed; later dispatchers may implement recovery.
pub fn fatal(event: FatalEvent) -> ! {
    crate::entry::report_event(event.source, event.identifier)
}
