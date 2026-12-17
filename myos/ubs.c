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

extern uintptr_t auren_prepare_root(void);
static uint64_t gdt[] = {0, 0x00af9b000000ffffULL, 0x00cf93000000ffffULL};
static char stack[65536] __attribute__((aligned(16)));

void ubs_start(const char *mode, const auren_ram_t *ram, uint32_t count) {
    get_boot_info()->mmap = ram;
    get_boot_info()->mmap_count = count;
    // Only static, bounded build-profile strings cross this interface.
    strncpy(get_boot_info()->cmdline, mode, sizeof(get_boot_info()->cmdline) - 1);
    uintptr_t root = auren_prepare_root();
    struct __attribute__((packed)) { uint16_t limit; uint64_t base; } gdtr =
        {sizeof(gdt)-1, (uintptr_t)gdt};
    asm volatile("lgdt %0; mov $16, %%ax; mov %%ax, %%ss; mov %%ax, %%ds; mov %%ax, %%es;"
                 "mov %%cr0, %%rax; and $-13, %%rax; or $2, %%rax; mov %%rax, %%cr0;"
                 "mov %%cr4, %%rax; or $0x610, %%rax; mov %%rax, %%cr4; fninit;"
                 "mov %1, %%rsp; mov %2, %%cr3; xor %%ebp, %%ebp; call kmain; ud2"
                 : : "m"(gdtr), "r"(stack+sizeof(stack)), "r"(root) : "rax","memory");
    __builtin_unreachable();
}

void ubs_acpi(const uint8_t *rsdp) {
    boot_info_t *info = get_boot_info();
    memcpy(info->rsdp, rsdp, 36);
    info->rsdp_len = 36;
}
