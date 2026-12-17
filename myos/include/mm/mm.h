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


#ifndef MM_H
#define MM_H

#include <types.h>

#define BLOCKS_LEN 4096

/*
 * Memory layout (x86_64)
 *
 * 0x0000000000000000 - 0x0000000002FFFFFF  kernel: identity mapped, never given out by the pmm
 *     0x2000000 - kernel image including the initial heap
 * 0x0000000003000000 - 0x00007FFFFFFFFFFF  user programs (one address space per process)
 * 0xFFFF800000000000 - 0xFFFF800FFFFFFFFF  direct map of the first 64GB of physical memory
 *                                          (page tables, frames, framebuffer)
 *
 * The kernel's own page tables identity map the first 4GB with holes around the kernel (see Auren arch/x86_64/memory/bootstrap.rs).
 */
#define KERNEL_SPACE_END    0x3000000
#define USER_SPACE_START    KERNEL_SPACE_END
#define USER_SPACE_END      0x0000800000000000ULL
#define HHDM_BASE           0xFFFF800000000000ULL
#define HHDM_SIZE           0x1000000000ULL

typedef uint64_t mm_addr_t;     // physical address
typedef uint64_t vmm_addr_t;    // virtual address

// Physical address -> pointer through the direct map
#define PHYS_TO_VIRT(p) ((void *) ((uint64_t) (p) + HHDM_BASE))

// Kernel pointer (identity map or direct map) -> physical address
static inline mm_addr_t virt_to_phys(void *v) {
    uint64_t a = (uint64_t) v;
    return (a >= HHDM_BASE) ? a - HHDM_BASE : a;
}

// Auren physical memory compatibility ABI
void pmm_init(void);
void *pmm_malloc();
void *pmm_malloc_contiguous(uint32_t blocks);
void *pmm_malloc_contiguous_below(uint32_t blocks, uint64_t max_addr);
void pmm_free(void *frame);       // drops a reference of a shared block
int pmm_ref(void *frame);         // copy-on-write: one more owner (0: can't share)
int pmm_shared(void *frame);
uint32_t get_mem_size();
uint32_t get_used_blocks();
uint32_t get_max_blocks();

void load_pdbr(mm_addr_t addr);
mm_addr_t get_pdbr();
void flush_tlb(vmm_addr_t addr);
uint64_t get_cr0();
uint64_t get_cr2();

#endif
