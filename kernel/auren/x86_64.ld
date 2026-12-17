ENTRY(_start)

PHDRS {
    text PT_LOAD FLAGS(5);
    rodata PT_LOAD FLAGS(4);
    data PT_LOAD FLAGS(6);
}

SECTIONS {
    . = 0x2000000;
    kernel_start = .;
    .text ALIGN(4096) : { KEEP(*(.text.entry)) *(.text .text.*) } :text
    kernel_text_end = .;
    .rodata ALIGN(4096) : { *(.rodata .rodata.*) } :rodata
    .panic_symbols ALIGN(32) : {
        KEEP(*(.panic_symbols))
    } :rodata
    PROVIDE(ksyms_count = ADDR(.panic_symbols));
    PROVIDE(ksyms = ADDR(.panic_symbols) + 8);
    .data ALIGN(4096) : { *(.data .data.*) *(.got .got.*) } :data
    .bss ALIGN(32768) (NOLOAD) : { *(.bss .bss.*) *(COMMON) } :data
    kernel_data_start = ADDR(.data);
    kernel_end = .;
    ASSERT(kernel_end <= 0x3000000, "kernel overlaps userspace")
    /DISCARD/ : { *(.eh_frame .eh_frame_hdr) *(.note .note.*) }
}
