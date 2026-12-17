// VeldanOS x86_64 takeover. Adapted from MyOS bootloader/init.asm.
#include <boot_info.h>
#include <ksyms.h>
#include <mm/paging.h>
#include <mm/mm.h>
#include <lib/string.h>

// Reserve space for the final linked Rust and C symbols without moving text.
_Static_assert(sizeof(ksym_t) == 16, "unexpected panic symbol layout");
__attribute__((section(".panic_symbols"), used))
static const unsigned char panic_symbols[128 * 1024] = {0};
extern int kmain(void);

int ubs_ram(uint64_t base, uint64_t length) {
    boot_info_t *info = get_boot_info();
    if(info->mmap_count >= BOOT_MMAP_MAX)
        return 0;
    info->mmap[info->mmap_count++] = (boot_mmap_entry_t){
        20, base, base >> 32, length, length >> 32, 1
    };
    info->mem_upper += length >> 10;
    return 1;
}

void ubs_display(uint64_t base, uint32_t width, uint32_t height, uint32_t stride,
                 uint32_t red, uint32_t green, uint32_t blue) {
    boot_info_t *b = get_boot_info();
    // The inherited renderer accepts up to eight bits per RGB component.
    if(__builtin_popcount(red) > 8 || __builtin_popcount(green) > 8 ||
       __builtin_popcount(blue) > 8) return;
    b->has_framebuffer = 1;
    b->fb_type = BOOT_FRAMEBUFFER_RGB;
    b->fb_bpp = 32;
    b->fb_addr = base;
    b->fb_width = width;
    b->fb_height = height;
    b->fb_pitch = stride;
    b->fb_red_pos = __builtin_ctz(red);
    b->fb_green_pos = __builtin_ctz(green);
    b->fb_blue_pos = __builtin_ctz(blue);
    b->fb_red_size = __builtin_popcount(red);
    b->fb_green_size = __builtin_popcount(green);
    b->fb_blue_size = __builtin_popcount(blue);
}

typedef uint64_t table[512] __attribute__((aligned(4096)));
table boot_pml4;
static table identity, direct, directories[64];
static table kernel_pages[KERNEL_SPACE_END / 0x200000];
extern char kernel_start[], kernel_text_end[], kernel_data_start[], kernel_end[];

// All process roots share the same supervisor-only kernel mappings.
uint64_t kernel_pde(unsigned index) {
    return directories[0][index];
}

static void protect_kernel(void) {
    for(uintptr_t addr = (uintptr_t)kernel_start; addr < (uintptr_t)kernel_end; addr += 4096) {
        unsigned i = addr >> 21;
        unsigned j = (addr >> 12) & 511;
        uint64_t flags = PAGE_PRESENT;
        if(addr >= (uintptr_t)kernel_text_end) flags |= PAGE_NX;
        if(addr >= (uintptr_t)kernel_data_start) flags |= PAGE_RW;
        kernel_pages[i][j] = addr | flags;
        directories[0][i] = (uintptr_t)kernel_pages[i] | PAGE_PRESENT | PAGE_RW;
    }
}
static uint64_t gdt[] = {0, 0x00af9b000000ffffULL, 0x00cf93000000ffffULL};
static char stack[65536] __attribute__((aligned(16)));

void ubs_start(const char *mode) {
    // Only static, bounded build-profile strings cross this interface.
    strncpy(get_boot_info()->cmdline, mode, sizeof(get_boot_info()->cmdline) - 1);
    boot_pml4[0] = (uintptr_t)identity | 3;
    boot_pml4[256] = (uintptr_t)direct | 3;
    for(unsigned i=0; i<64; i++) {
        direct[i] = (uintptr_t)directories[i] | 3;
        if(i<4) identity[i] = direct[i];
        for(unsigned j=0; j<512; j++)
            directories[i][j] = ((uint64_t)i << 30) | (j << 21) | 0x83;
    }
    protect_kernel();
    struct __attribute__((packed)) { uint16_t limit; uint64_t base; } gdtr =
        {sizeof(gdt)-1, (uintptr_t)gdt};
    asm volatile("lgdt %0; mov $16, %%ax; mov %%ax, %%ss; mov %%ax, %%ds; mov %%ax, %%es;"
                 "mov %%cr0, %%rax; and $-13, %%rax; or $2, %%rax; mov %%rax, %%cr0;"
                 "mov %%cr4, %%rax; or $0x610, %%rax; mov %%rax, %%cr4; fninit;"
                 "mov %1, %%rsp; mov %2, %%cr3; xor %%ebp, %%ebp; call kmain; ud2"
                 : : "m"(gdtr), "r"(stack+sizeof(stack)), "r"(boot_pml4) : "rax","memory");
    __builtin_unreachable();
}

void ubs_acpi(const uint8_t *rsdp) {
    boot_info_t *info = get_boot_info();
    memcpy(info->rsdp, rsdp, 36);
    info->rsdp_len = 36;
}
