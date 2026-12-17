/*
 *  Copyright 2016 Davide Pianca
 *
 *  Licensed under the Apache License, Version 2.0 (the "License");
 *  you may not use this file except in compliance with the License.
 *  You may obtain a copy of the License at
 *
 *      http://www.apache.org/licenses/LICENSE-2.0
 *
 *  Unless required by applicable law or agreed to in writing, software
 *  distributed under the License is distributed on an "AS IS" BASIS,
 *  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 *  See the License for the specific language governing permissions and
 *  limitations under the License.
 */

#ifndef VELDAN_BOOT_INFO_H
#define VELDAN_BOOT_INFO_H

#include <types.h>

// Internal boot data populated by the UBS adapter in ubs.c.
#define BOOT_FRAMEBUFFER_RGB 1
#define BOOT_FRAMEBUFFER_TEXT 2

// Borrowed from Auren for the entire kernel lifetime. Only usable RAM.
typedef struct {
    uint64_t base;
    uint64_t length;
} auren_ram_t;
_Static_assert(sizeof(auren_ram_t) == 16, "Auren RAM ABI");

typedef struct boot_info {
    uint32_t mmap_count;
    const auren_ram_t *mmap;

    int has_framebuffer;
    uint64_t fb_addr;       // physical, can be above 4GB (UEFI GOP on real PCs)
    uint32_t fb_pitch;
    uint32_t fb_width;
    uint32_t fb_height;
    uint8_t fb_bpp;
    uint8_t fb_type;
    uint8_t fb_red_pos, fb_red_size;
    uint8_t fb_green_pos, fb_green_size;
    uint8_t fb_blue_pos, fb_blue_size;

    // ACPI: copy of the RSDP from UBS (on UEFI the BIOS areas have none)
    uint32_t rsdp_len;      // 0: none
    uint8_t rsdp[36];

    // Kernel command line, "" if none
    char cmdline[256];

    // The first module (GRUB module2: the archive of the programs, fs/initrd.c);
    // physical addresses, mod_end = mod_start: none. mod_count counts them all
    uint64_t mod_start;
    uint64_t mod_end;
    uint32_t mod_count;
} boot_info_t;


boot_info_t *get_boot_info();

/*
 * Value of "key=value" on the kernel command line into out (a "key" alone gives "").
 * Returns 1 if the key is there
 */
int cmdline_get(const char *key, char *out, int len);

#endif
