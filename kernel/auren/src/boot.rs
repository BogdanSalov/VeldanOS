//! Kernel-owned boot inventory. No firmware pointers or platform-specific types.
use crate::graphics::{Geometry, PixelFormat};
use core::sync::atomic::{AtomicPtr, Ordering};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Origin {
    pub record: u32,
    pub coverage_kind: u16,
    pub completeness: u16,
    pub provenance_kind: u16,
    pub source: u32,
    pub scope_base: u64,
    pub scope_length: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct Resource {
    pub id: u64,
    pub origin: Origin,
    pub critical: bool,
    pub kind: u16,
    pub locator: u16,
    pub space: u16,
    pub unit: u16,
    pub base: u64,
    pub length: u64,
    pub class: u16,
    pub ownership: u16,
    pub owner_kind: u16,
    pub owner: u64,
    pub scope: u32,
    pub access: u32,
    pub sharing: u16,
    pub lifetime: u16,
    pub release_event: u16,
    pub flags: u32,
    pub alignment: u64,
    pub granularity: u64,
    // Variable-length metadata lives in Auren's immutable boot snapshot.
    pub attributes: &'static [u8],
    pub relationships: &'static [u8],
}

pub const READ: u32 = 1;
pub const WRITE: u32 = 2;
pub const MAP: u32 = 8;
pub const ALLOCATE: u32 = 16;

impl Resource {
    pub fn permits(&self, rights: u32) -> bool {
        self.access & rights == rights
    }
    fn transferred_memory(&self) -> bool {
        self.kind == 1
            && self.locator == 1
            && self.unit == 1
            && self.ownership == 2
            && self.owner_kind == 5
            && self.owner == 0
            && self.scope == 0
            && self.release_event == 0
            && self.permits(READ | WRITE | MAP)
    }
    pub fn allocatable(&self, frame_size: u64) -> bool {
        frame_size.is_power_of_two()
            && self.transferred_memory()
            && self.space == 1
            && self.class == 1
            && self.sharing == 0
            && self.lifetime == 2
            && self.permits(ALLOCATE)
            && self.relationships.is_empty()
            && self.base.is_multiple_of(frame_size)
            && self.length.is_multiple_of(frame_size)
    }
}

/// The only RAM information exposed to legacy consumers.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RamRange {
    pub base: u64,
    pub length: u64,
}

#[derive(Clone, Copy)]
pub struct Display {
    pub resource: u64,
    pub offset: u64,
    pub geometry: Geometry,
    pub format: PixelFormat,
}

#[derive(Debug, Eq, PartialEq)]
pub enum BootError {
    Capacity,
    Duplicate,
    InvalidRange,
    NoRam,
    InvalidDisplay,
    AlreadyPublished,
}

pub struct ResourceRegistry<const N: usize> {
    entries: [Option<Resource>; N],
    count: usize,
    ram: [RamRange; N],
    ram_count: usize,
}
impl<const N: usize> ResourceRegistry<N> {
    pub fn iter(&self) -> impl Iterator<Item = &Resource> {
        self.entries[..self.count].iter().flatten()
    }
    pub fn get(&self, id: u64) -> Option<&Resource> {
        self.iter().find(|r| r.id == id)
    }
    pub fn ram(&self) -> &[RamRange] {
        &self.ram[..self.ram_count]
    }
}

pub struct BootContext<const N: usize = 1024> {
    registry: ResourceRegistry<N>,
    display: Option<Display>,
    rsdp: Option<[u8; 36]>,
}
impl<const N: usize> Default for BootContext<N> {
    fn default() -> Self {
        Self::empty()
    }
}
impl<const N: usize> BootContext<N> {
    pub const fn empty() -> Self {
        Self {
            registry: ResourceRegistry {
                entries: [None; N],
                count: 0,
                ram: [RamRange { base: 0, length: 0 }; N],
                ram_count: 0,
            },
            display: None,
            rsdp: None,
        }
    }
    pub fn registry(&self) -> &ResourceRegistry<N> {
        &self.registry
    }
    pub fn rsdp(&self) -> Option<&[u8; 36]> {
        self.rsdp.as_ref()
    }
    pub fn display(&self) -> Option<(Display, u64, usize)> {
        let d = self.display?;
        let r = self.registry.get(d.resource)?;
        let base = r.base.checked_add(d.offset)?;
        let length = usize::try_from(r.length.checked_sub(d.offset)?).ok()?;
        if !r.critical
            || !r.transferred_memory()
            || r.space != 3
            || !matches!(r.lifetime, 1 | 2)
            || base == 0
            || !base.is_multiple_of(4)
            || d.geometry.required_bytes()? > length
        {
            return None;
        }
        d.format.encode(255, 255, 255)?;
        Some((d, base, length))
    }
    /// Build in place before publication. Failed imports expose no partial inventory.
    pub fn initialize(
        &mut self,
        resources: impl Iterator<Item = Resource>,
        display: Option<Display>,
        rsdp: Option<[u8; 36]>,
        frame_size: u64,
    ) -> Result<(), BootError> {
        if self.registry.count != 0 {
            return Err(BootError::AlreadyPublished);
        }
        let result = self.import(resources, display, rsdp, frame_size);
        if result.is_err() {
            self.registry.count = 0;
            self.registry.ram_count = 0;
            self.display = None;
            self.rsdp = None;
        }
        result
    }
    fn import(
        &mut self,
        resources: impl Iterator<Item = Resource>,
        display: Option<Display>,
        rsdp: Option<[u8; 36]>,
        frame_size: u64,
    ) -> Result<(), BootError> {
        let registry = &mut self.registry;
        for r in resources {
            if registry.count == N {
                return Err(BootError::Capacity);
            }
            if r.id == 0 || registry.get(r.id).is_some() {
                return Err(BootError::Duplicate);
            }
            if r.locator == 1
                && (r.length == 0
                    || r.base.checked_add(r.length).is_none()
                    || r.origin.coverage_kind == 0)
            {
                return Err(BootError::InvalidRange);
            }
            if r.allocatable(frame_size) {
                // All endpoints were checked above. Keep the boot stack bounded.
                if registry.ram().iter().any(|prior| {
                    r.base < prior.base + prior.length && prior.base < r.base + r.length
                }) {
                    return Err(BootError::InvalidRange);
                }
                registry.ram[registry.ram_count] = RamRange {
                    base: r.base,
                    length: r.length,
                };
                registry.ram_count += 1;
            }
            registry.entries[registry.count] = Some(r);
            registry.count += 1;
        }
        if registry.ram_count == 0 {
            return Err(BootError::NoRam);
        }
        self.display = display;
        if display.is_some() && self.display().is_none() {
            return Err(BootError::InvalidDisplay);
        }
        self.rsdp = rsdp;
        Ok(())
    }
}

static CURRENT: AtomicPtr<BootContext> = AtomicPtr::new(core::ptr::null_mut());

pub fn publish(context: &'static BootContext) -> Result<(), BootError> {
    if context.registry.ram().is_empty() {
        return Err(BootError::NoRam);
    }
    CURRENT
        .compare_exchange(
            core::ptr::null_mut(),
            core::ptr::from_ref(context).cast_mut(),
            Ordering::Release,
            Ordering::Relaxed,
        )
        .map(|_| ())
        .map_err(|_| BootError::AlreadyPublished)
}
pub fn current() -> Option<&'static BootContext> {
    // Published exactly once, immutable for the lifetime of the kernel.
    unsafe { CURRENT.load(Ordering::Acquire).as_ref() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ram(id: u64) -> Resource {
        Resource {
            id,
            origin: Origin {
                record: id as u32,
                coverage_kind: 2,
                completeness: 2,
                provenance_kind: 1,
                source: 42,
                scope_base: 0,
                scope_length: 0x100000,
            },
            critical: true,
            kind: 1,
            locator: 1,
            space: 1,
            unit: 1,
            base: id * 4096,
            length: 4096,
            class: 1,
            ownership: 2,
            owner_kind: 5,
            owner: 0,
            scope: 0,
            access: READ | WRITE | MAP | ALLOCATE,
            sharing: 0,
            lifetime: 2,
            release_event: 0,
            flags: 0,
            alignment: 4096,
            granularity: 4096,
            attributes: &[8, 9],
            relationships: &[],
        }
    }

    #[test]
    fn retains_metadata_without_granting_conditional_ram() {
        let mut context = BootContext::<3>::empty();
        let pending = Resource {
            lifetime: 3,
            release_event: 1,
            relationships: &[1; 24],
            ..ram(2)
        };
        let ro = Resource {
            access: READ,
            ..ram(3)
        };
        context
            .initialize([ram(1), pending, ro].into_iter(), None, Some([7; 36]), 4096)
            .unwrap();
        assert_eq!(
            context.registry().ram(),
            &[RamRange {
                base: 4096,
                length: 4096
            }]
        );
        let resource = context.registry().get(2).unwrap();
        assert_eq!(resource.origin, pending.origin);
        assert_eq!((resource.lifetime, resource.release_event), (3, 1));
        assert_eq!(resource.attributes, pending.attributes);
        assert_eq!(resource.relationships, pending.relationships);
        assert_eq!(context.rsdp(), Some(&[7; 36]));
        assert!(!context.registry().get(3).unwrap().permits(WRITE));
        assert_eq!(
            context.initialize([ram(2)].into_iter(), None, None, 4096),
            Err(BootError::AlreadyPublished)
        );
    }

    #[test]
    fn ram_grants_respect_selected_frame_size() {
        let mut ctx = BootContext::<1>::empty();
        assert_eq!(
            ctx.initialize([ram(1)].into_iter(), None, None, 16384),
            Err(BootError::NoRam)
        );
        let large = Resource {
            base: 16384,
            length: 16384,
            ..ram(1)
        };
        ctx.initialize([large].into_iter(), None, None, 16384)
            .unwrap();
        assert_eq!(ctx.registry().ram()[0].length, 16384);
    }

    #[test]
    fn each_authority_constraint_is_required() {
        for r in [
            Resource { owner: 1, ..ram(1) },
            Resource {
                ownership: 1,
                ..ram(1)
            },
            Resource {
                sharing: 1,
                ..ram(1)
            },
            Resource { scope: 1, ..ram(1) },
            Resource {
                release_event: 4,
                ..ram(1)
            },
            Resource {
                lifetime: 1,
                ..ram(1)
            },
            Resource {
                access: READ | WRITE | MAP,
                ..ram(1)
            },
            Resource {
                relationships: &[1; 24],
                ..ram(1)
            },
            Resource { base: 1, ..ram(1) },
            Resource { space: 3, ..ram(1) },
        ] {
            assert_eq!(
                BootContext::<1>::empty().initialize([r].into_iter(), None, None, 4096),
                Err(BootError::NoRam)
            );
        }
    }

    #[test]
    fn failed_import_is_atomic() {
        let mut context = BootContext::<2>::empty();
        for (bad, error) in [
            (ram(1), BootError::Duplicate),
            (
                Resource {
                    base: 4096,
                    ..ram(2)
                },
                BootError::InvalidRange,
            ),
            (
                Resource {
                    base: u64::MAX - 4095,
                    ..ram(2)
                },
                BootError::InvalidRange,
            ),
        ] {
            assert_eq!(
                context.initialize([ram(1), bad].into_iter(), None, None, 4096),
                Err(error)
            );
            assert_eq!(context.registry().iter().count(), 0);
            assert!(context.registry().ram().is_empty());
        }
        assert_eq!(
            context.initialize([ram(1), ram(2), ram(3)].into_iter(), None, None, 4096),
            Err(BootError::Capacity)
        );
        context
            .initialize([ram(1), ram(2)].into_iter(), None, None, 4096)
            .unwrap();
        assert_eq!(context.registry().ram().len(), 2);
    }

    #[test]
    fn display_requires_resource_bounds_and_write_access() {
        let mut context = BootContext::<2>::empty();
        let aperture = Resource {
            space: 3,
            access: READ | WRITE | MAP,
            ..ram(2)
        };
        let display = Display {
            resource: 2,
            offset: 0,
            geometry: Geometry {
                width: 32,
                height: 32,
                stride: 128,
            },
            format: PixelFormat {
                red: 0xff0000,
                green: 0xff00,
                blue: 0xff,
            },
        };
        for (r, d) in [
            (
                aperture,
                Display {
                    offset: 4,
                    ..display
                },
            ),
            (
                Resource {
                    access: READ | MAP,
                    ..aperture
                },
                display,
            ),
            (
                aperture,
                Display {
                    resource: 3,
                    ..display
                },
            ),
        ] {
            assert_eq!(
                context.initialize([ram(1), r].into_iter(), Some(d), None, 4096),
                Err(BootError::InvalidDisplay)
            );
            assert!(context.registry().ram().is_empty());
        }
        context
            .initialize([ram(1), aperture].into_iter(), Some(display), None, 4096)
            .unwrap();
        let (_, base, len) = context.display().unwrap();
        assert_eq!((base, len), (8192, 4096));
        assert_eq!(context.registry().ram().len(), 1);
    }
}
