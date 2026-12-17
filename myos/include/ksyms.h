#ifndef KSYMS_H
#define KSYMS_H

#include <types.h>

// Kernel symbol table, made at build time from AUREN.ELF (scripts/kernel-symbols.py)
typedef struct ksym {
    uint64_t addr;
    const char *name;
} ksym_t;

extern const ksym_t ksyms[];     // sorted by address
extern const int ksyms_count;

#endif
