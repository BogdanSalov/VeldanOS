use auren::{
    boot::{self, BootContext, Display, Origin, Resource},
    graphics::{self, Geometry, PixelFormat},
};
use core::{
    arch::{asm, global_asm},
    panic::PanicInfo,
    slice,
};
use veldan_uefi_x86_64::{
    machine_state::MachineStateSnapshot,
    ubs::{
        initial::{InitialValidationScratch, MAX_HANDOFF_BYTES},
        root::{ROOT_HEADER_SIZE, ROOT_MAGIC},
    },
};

#[cfg(feature = "system")]
unsafe extern "C" {
    fn ubs_acpi(rsdp: *const u8);
    fn ubs_display(base: u64, width: u32, height: u32, stride: u32, r: u32, g: u32, b: u32);
    fn ubs_start(mode: *const core::ffi::c_char, ram: *const boot::RamRange, count: u32) -> !;
}

// Written only on the boot CPU, then permanently shared read-only.
static mut SNAPSHOT: [u8; MAX_HANDOFF_BYTES] = [0; MAX_HANDOFF_BYTES];
static mut CONTEXT: BootContext = BootContext::empty();

global_asm!(
    ".section .text.entry,\"ax\"",
    ".globl _start",
    "_start:",
    "mov rsi, rsp",
    "pushfq",
    "pop rdx",
    "lea rcx, [rip + _start]",
    "call auren_entry",
    "ud2",
);

fn serial(bytes: &[u8]) {
    for &byte in bytes {
        for _ in 0..100_000 {
            let ready: u8;
            unsafe {
                asm!("in al, dx", in("dx") 0x3fdu16, out("al") ready, options(nomem, nostack, preserves_flags));
            }
            if ready & 0x20 != 0 {
                unsafe {
                    asm!("out dx, al", in("dx") 0x3f8u16, in("al") byte, options(nomem, nostack, preserves_flags));
                }
                break;
            }
        }
    }
}

pub(crate) fn report_event(source: &str, identifier: u64) -> ! {
    serial(b"AUREN: fatal ");
    serial(source.as_bytes());
    serial(b" vector=0x");
    for shift in (0..16).rev() {
        let digit = ((identifier >> (shift * 4)) & 15) as u8;
        serial(&[b"0123456789abcdef"[digit as usize]]);
    }
    serial(b"\r\n");
    halt()
}

fn halt() -> ! {
    loop {
        unsafe {
            asm!("cli; hlt", options(nomem, nostack));
        }
    }
}

#[panic_handler]
fn panic(_: &PanicInfo<'_>) -> ! {
    serial(b"AUREN: panic\r\n");
    halt()
}

#[unsafe(no_mangle)]
extern "sysv64" fn auren_entry(root: u64, rsp: u64, rflags: u64, rip: u64) -> ! {
    serial(b"AUREN: entered\r\n");
    if validate(root, rsp, rflags, rip) {
        serial(b"AUREN: UBS accepted\r\n");
        unsafe { crate::arch::x86_64::install_early_events() };
        serial(b"AUREN: exception tables installed\r\n");
        #[cfg(feature = "system")]
        {
            let mode = if cfg!(feature = "autotest") {
                c"autotest"
            } else if cfg!(feature = "guitest") {
                c"guitest"
            } else if cfg!(feature = "desktop") {
                c"desktop-test"
            } else if cfg!(feature = "single") {
                c"single"
            } else {
                c""
            };
            let Some(context) = boot::current() else {
                halt()
            };
            if let Some(rsdp) = context.rsdp() {
                unsafe { ubs_acpi(rsdp.as_ptr()) }
            }
            if let Some((display, base, _)) = context.display() {
                let g = display.geometry;
                let f = display.format;
                unsafe { ubs_display(base, g.width, g.height, g.stride, f.red, f.green, f.blue) }
            }
            let ram = context.registry().ram();
            unsafe { ubs_start(mode.as_ptr(), ram.as_ptr(), ram.len() as u32) }
        }
    } else {
        serial(b"AUREN: UBS rejected\r\n");
    }
    halt()
}

fn validate(root: u64, rsp: u64, rflags: u64, rip: u64) -> bool {
    // The entry ABI guarantees a readable root mapping. Check the fixed
    // header before using its bounded length to parse the remainder.
    if root == 0 || root & 7 != 0 || root >= (1 << 47) - MAX_HANDOFF_BYTES as u64 {
        return false;
    }
    let header = unsafe { slice::from_raw_parts(root as *const u8, ROOT_HEADER_SIZE) };
    let length = u64::from_le_bytes(header[16..24].try_into().unwrap()) as usize;
    if header[..8] != ROOT_MAGIC || !(ROOT_HEADER_SIZE..=MAX_HANDOFF_BYTES).contains(&length) {
        return false;
    }
    // The EPD binds the root address to the original loader mapping.
    let handoff = unsafe { slice::from_raw_parts(root as *const u8, length) };
    let mut scratch = core::mem::MaybeUninit::<InitialValidationScratch<'_>>::uninit();
    let scratch = unsafe {
        InitialValidationScratch::initialize(scratch.as_mut_ptr());
        scratch.assume_init_mut()
    };
    let Ok(epd) = scratch.validate(handoff) else {
        return false;
    };
    let read = |offset| u64::from_le_bytes(epd[offset..offset + 8].try_into().unwrap());
    let read16 = |offset| u16::from_le_bytes(epd[offset..offset + 2].try_into().unwrap());
    let state = unsafe { MachineStateSnapshot::capture() };
    let entry_valid = read(64) == root
        && read(76) == rip
        && read(88) == rsp
        && read(192) == rflags
        && read(160) == state.cr0
        && read(168) == state.cr3
        && read(176) == state.cr4
        && read(184) == state.efer
        && read(200) == { state.gdtr.base }
        && read(208) == { state.idtr.base }
        && read16(216) == { state.gdtr.limit }
        && read16(218) == { state.idtr.limit }
        && read16(220) == state.cs
        && read16(222) == state.ss
        && read16(224) == state.ds
        && read16(226) == state.es
        && read16(228) == state.fs
        && read16(230) == state.gs
        && read16(232) == state.tr
        && read(250) == state.pat
        && state.ldtr == 0
        && state.fs_base == 0
        && state.gs_base == 0
        && state.kernel_gs_base == 0
        && state.dr0 | state.dr1 | state.dr2 | state.dr3 == 0
        && state.dr6 & 0xe00f == 0
        && state.dr7 & !(1 << 10) == 0;
    if !entry_valid {
        return false;
    }
    // Only variable-length fields need backing storage after the CR3 switch.
    // Validated RDRs are disjoint, so their combined payload fits MAX_HANDOFF_BYTES.
    let mut storage: &'static mut [u8] = unsafe { &mut *core::ptr::addr_of_mut!(SNAPSHOT) };
    let mut retain = |bytes: &[u8]| -> &'static [u8] {
        let (field, tail) = core::mem::take(&mut storage).split_at_mut(bytes.len());
        field.copy_from_slice(bytes);
        storage = tail;
        field
    };
    let resources = scratch.resources().iter().map(|r| {
        let coverage = scratch.origin(r);
        Resource {
            id: r.resource_id,
            origin: Origin {
                record: r.instance_id,
                coverage_kind: coverage.map_or(0, |c| c.coverage_kind),
                completeness: coverage.map_or(0, |c| c.completeness),
                provenance_kind: coverage.map_or(0, |c| c.provenance_kind),
                source: coverage.map_or(0, |c| c.provenance_source_id),
                scope_base: coverage.map_or(0, |c| c.scope_base),
                scope_length: coverage.map_or(0, |c| c.scope_length),
            },
            critical: r.critical,
            kind: r.resource_kind,
            locator: r.locator_kind,
            space: r.address_space_id,
            unit: r.unit_id,
            base: r.locator_base,
            length: r.locator_length,
            class: r.classification,
            ownership: r.ownership_state,
            owner_kind: r.owner_kind,
            owner: r.owner_id,
            scope: r.consumer_scope_id,
            access: r.access_flags,
            sharing: r.sharing_policy,
            lifetime: r.lifetime_class,
            release_event: r.release_event,
            flags: r.resource_flags,
            alignment: r.alignment,
            granularity: r.granularity,
            attributes: retain(r.attributes),
            relationships: retain(r.relationships),
        }
    });
    let display = scratch.framebuffer().map(|(fb, _)| Display {
        resource: fb.resource,
        offset: fb.offset,
        geometry: Geometry {
            width: fb.width,
            height: fb.height,
            stride: fb.stride,
        },
        format: PixelFormat {
            red: fb.red,
            green: fb.green,
            blue: fb.blue,
        },
    });
    let context = unsafe { &mut *core::ptr::addr_of_mut!(CONTEXT) };
    if context
        .initialize(resources, display, scratch.rsdp(), 4096)
        .is_err()
    {
        return false;
    }
    serial(b"AUREN: physical memory accounted\r\n");
    if let Some((display, base, length)) = context.display() {
        let geometry = display.geometry;
        let format = display.format;
        let Some(pixel) = format.encode(255, 255, 0) else {
            return false;
        };
        if !unsafe { graphics::fill_rect(base as *mut u8, length, geometry, 128, 64, pixel) } {
            return false;
        }
        // The console lives only during this boot-stage write; framebuffer
        // authority and mapping remain governed by the selected UBS binding.
        if geometry.height >= 88 && geometry.width >= 8 {
            let Some(white) = format.encode(255, 255, 255) else {
                return false;
            };
            let Some(mut console) = (unsafe {
                graphics::EarlyConsole::new(base as *mut u8, length, geometry, 80, white, 0)
            }) else {
                return false;
            };
            let _ = console.write("AUREN UBS");
            serial(b"AUREN: framebuffer console drawn\r\n");
        }
        serial(b"AUREN: framebuffer drawn\r\n");
    }
    if boot::publish(context).is_err() {
        return false;
    }
    serial(b"AUREN: boot context published\r\n");
    true
}
