//! Bounded validation for the initial loader and Auren path.
use super::{
    mrid::CoverageEntry,
    rdr::{ResourceDescription, validate_artifact_release_sets},
    record::RecordView,
    root::{RootValidateError, validate_chp_handoff_full},
};

pub const MAX_HANDOFF_BYTES: usize = 256 * 1024;
const MAX_RECORDS: usize = 1024;
const MAX_COVERAGE: usize = 512;

pub struct InitialValidationScratch<'a> {
    views: [Option<RecordView<'a>>; MAX_RECORDS],
    coverage: [CoverageEntry; MAX_COVERAGE],
    resources: [ResourceDescription<'a>; MAX_RECORDS],
    states: [u8; MAX_RECORDS],
    nodes: [usize; MAX_RECORDS],
    edges: [usize; MAX_RECORDS],
}

#[derive(Debug)]
pub enum InitialValidationError {
    Size,
    Chp(RootValidateError),
    UnsupportedArtifact,
}

const EMPTY_COVERAGE: CoverageEntry = CoverageEntry {
    address_space_id: 0,
    coverage_kind: 0,
    completeness: 0,
    provenance_kind: 0,
    scope_base: 0,
    scope_length: 0,
    provenance_source_id: 0,
};
const EMPTY_RESOURCE: ResourceDescription<'static> = ResourceDescription {
    instance_id: 0,
    critical: false,
    resource_id: 0,
    resource_kind: 0,
    locator_kind: 0,
    address_space_id: 0,
    unit_id: 0,
    locator_base: 0,
    locator_length: 0,
    classification: 0,
    ownership_state: 0,
    access_flags: 0,
    sharing_policy: 0,
    lifetime_class: 0,
    release_event: 0,
    owner_kind: 0,
    owner_id: 0,
    consumer_scope_id: 0,
    resource_flags: 0,
    alignment: 0,
    granularity: 0,
    attributes: &[],
    relationships: &[],
};

impl<'a> InitialValidationScratch<'a> {
    /// Initialize validation storage without a temporary stack copy.
    ///
    /// # Safety
    ///
    /// The pointer must be aligned, valid for writes, and exclusively owned.
    pub unsafe fn initialize(storage: *mut Self) {
        use core::ptr::addr_of_mut;
        unsafe {
            let views = addr_of_mut!((*storage).views).cast::<Option<RecordView<'a>>>();
            let resources = addr_of_mut!((*storage).resources).cast::<ResourceDescription<'a>>();
            let coverage = addr_of_mut!((*storage).coverage).cast::<CoverageEntry>();
            for index in 0..MAX_RECORDS {
                views.add(index).write(None);
                resources.add(index).write(EMPTY_RESOURCE);
            }
            for index in 0..MAX_COVERAGE {
                coverage.add(index).write(EMPTY_COVERAGE);
            }
            addr_of_mut!((*storage).states).write_bytes(0, 1);
            addr_of_mut!((*storage).nodes).write_bytes(0, 1);
            addr_of_mut!((*storage).edges).write_bytes(0, 1);
        }
    }

    /// Returns a framebuffer only after a successful validation. Callers must
    /// still establish mapping, authority and the selected platform contract.
    pub fn framebuffer(&self) -> Option<(super::platform::Framebuffer, ResourceDescription<'a>)> {
        let view = self
            .views
            .iter()
            .flatten()
            .find(|view| view.type_id == super::platform::FRAMEBUFFER_TYPE)?;
        let framebuffer = super::platform::Framebuffer::decode(*view).ok()?;
        let resource = self
            .resources
            .iter()
            .find(|resource| resource.resource_id == framebuffer.resource)?;
        Some((framebuffer, *resource))
    }

    pub fn validate(&mut self, handoff: &'a [u8]) -> Result<&'a [u8], InitialValidationError> {
        if handoff.len() > MAX_HANDOFF_BYTES {
            return Err(InitialValidationError::Size);
        }
        let count = validate_chp_handoff_full(
            handoff,
            &mut self.views,
            &mut self.coverage,
            &mut self.resources,
            &mut self.states,
            &mut self.nodes,
            &mut self.edges,
        )
        .map_err(InitialValidationError::Chp)?;

        let mut epd = None;
        let mut resource_count = 0;
        for record in self.views[..count].iter().flatten() {
            match record.type_id {
                2 => epd = Some(record.record),
                5 => resource_count += 1,
                // The initial kernel has no boot modules or retained ELF copy.
                6 if record.record[96..98] != [0, 0] => {
                    return Err(InitialValidationError::UnsupportedArtifact);
                }
                7 => return Err(InitialValidationError::UnsupportedArtifact),
                _ => {}
            }
        }
        validate_artifact_release_sets(&self.resources[..resource_count], &[])
            .map_err(|error| InitialValidationError::Chp(RootValidateError::Rdr(error)))?;
        epd.ok_or(InitialValidationError::UnsupportedArtifact)
    }
}
