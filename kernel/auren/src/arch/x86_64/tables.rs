//! Boot CPU descriptor state. Storage remains owned by the kernel for its lifetime.
use core::arch::{asm, global_asm};
use veldan_uefi_x86_64::descriptor_tables::{EarlyDescriptorTables, StackRange};

global_asm!(include_str!("exceptions.S"));
unsafe extern "C" {
    static auren_exception_table: [usize; 32];
}

#[repr(C, align(16))]
struct Stack([u8; 16384]);
static mut STACKS: [Stack; 4] = [const { Stack([0; 16384]) }; 4];
static mut TABLES: core::mem::MaybeUninit<EarlyDescriptorTables> = core::mem::MaybeUninit::uninit();

#[repr(C, packed)]
struct TablePointer {
    limit: u16,
    base: u64,
}

pub unsafe fn install() {
    let tables = core::ptr::addr_of_mut!(TABLES).cast::<EarlyDescriptorTables>();
    let tss = unsafe { core::ptr::addr_of_mut!((*tables).tss) as u64 };
    let stack_base = core::ptr::addr_of_mut!(STACKS).cast::<Stack>();
    let stacks = core::array::from_fn(|i| StackRange {
        base: unsafe { stack_base.add(i) } as u64,
        length: 16384,
    });
    // RSP0 is not used until privilege transitions are implemented.
    // The builder checks overlap, so RSP0 uses its own kernel-owned storage.
    static mut RSP0: Stack = Stack([0; 16384]);
    let entry = StackRange {
        base: core::ptr::addr_of_mut!(RSP0) as u64,
        length: 16384,
    };
    let handlers = unsafe { auren_exception_table.map(|v| v as u64) };
    let value = EarlyDescriptorTables::build(tss, entry, stacks, handlers)
        .expect("early descriptor tables");
    unsafe { tables.write(value) };
    let gdtr = TablePointer {
        limit: 31,
        base: unsafe { core::ptr::addr_of!((*tables).gdt) as u64 },
    };
    let idtr = TablePointer {
        limit: 511,
        base: unsafe { core::ptr::addr_of!((*tables).idt) as u64 },
    };
    // The code selector remains 0x08, matching the UBS entry profile. Install
    // GDT and TSS before IDT; the inherited IDT remains usable throughout.
    unsafe {
        asm!("lgdt [{}]", "mov ax, 0x10", "ltr ax", "lidt [{}]", in(reg) &gdtr, in(reg) &idtr, out("ax") _, options(nostack));
    }
}

#[unsafe(no_mangle)]
extern "C" fn auren_exception_fatal(vector: u64) -> ! {
    crate::events::fatal(crate::events::FatalEvent {
        source: "x86_64 exception",
        identifier: vector,
    })
}
