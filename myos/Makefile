# Adapted for the VeldanOS UBS build from BogdanSalov/myos.
# Project root = the folder of this Makefile (independent of the shell's PWD).
ROOT := $(patsubst %/,%,$(dir $(abspath $(firstword $(MAKEFILE_LIST)))))
ARCH ?= x86_64
ifneq ($(ARCH),x86_64)
$(error Unsupported ARCH='$(ARCH)'. This build currently supports x86_64 only.)
endif
CROSS_COMPILE ?=
BUILD := build
CONFIG_DIR := $(BUILD)/config/x86_64
CONFIG_MK := $(CONFIG_DIR)/config.mk
ifneq ($(MAKECMDGOALS),clean)
CONFIGURE_OK := $(shell sh tools/configure.sh --arch x86_64 --cross-compile "$(CROSS_COMPILE)" --output-dir "$(CONFIG_DIR)" >/dev/null && echo yes)
ifeq ($(CONFIGURE_OK),)
$(error x86_64 toolchain configuration failed; see tools/configure.sh output)
endif
-include $(CONFIG_MK)
endif
.DEFAULT_GOAL := all


AS := $(ARCH_AS)
CC := $(ARCH_CC)
LD := $(ARCH_LD)
AR := $(ARCH_AR)
NM := $(ARCH_NM)

# Common C flags (kernel and programs)
BASE_CFLAGS := -Wall -Wextra -g -std=gnu99 -ffreestanding -fno-builtin -nostdlib \
	$(ARCH_CFLAGS) $(ARCH_CONFIG_CPPFLAGS) -fno-pie -fno-pic -fno-stack-protector \
	-fno-common -fno-asynchronous-unwind-tables -MMD -MP -Werror

# Kernel: -mno-red-zone because interrupts use the kernel stack below rsp
#   -mgeneral-regs-only    the kernel never touches the FPU/SSE registers: they belong to
#                          the running program (the scheduler saves them, hal/fpu.h)
KERNEL_CFLAGS := $(BASE_CFLAGS) $(ARCH_KERNEL_CFLAGS) -fno-omit-frame-pointer -D__MYOS_KERNEL__ -I $(ROOT)/include
# include/lib first: <net/route.h> in a program is the user header, not the kernel one.
# libsys/include: <libsys.h>, MyOS's own API (handles and kernel objects)
USER_CFLAGS := $(BASE_CFLAGS) -I $(ROOT)/include/lib -I $(ROOT)/include -I $(ROOT)/libsys/include
ASFLAGS := $(ARCH_ASFLAGS)
LDFLAGS := $(ARCH_LDFLAGS)

# --- Kernel -------------------------------------------------------------------

# lib/: only string.c is shared with the kernel, the rest is the C library of the programs.
# apps/: only programs. The system programs (CORE: init = pid 1, seatd, consoled) go to
# build/bin/core and /apps/core on the disks, the others to build/bin and /apps
KERNEL_C := main.c lib/string.c $(wildcard arch/$(ARCH)/*.c bootloader/*.c drivers/*.c drivers/*/*.c fs/*.c \
	hal/*.c mm/*.c net/*.c net/*/*.c proc/*.c)
KERNEL_ASM := $(wildcard bootloader/*.asm hal/*.asm)
KERNEL_OBJ := $(patsubst %.c,$(BUILD)/kernel/%.o,$(KERNEL_C)) \
	$(patsubst %.asm,$(BUILD)/kernel/%.asm.o,$(KERNEL_ASM))

# --- Programs -----------------------------------------------------------------

USER_LIB_C := $(filter-out lib/font_ot.c lib/font_render.c,$(wildcard lib/*.c)) lib/crt/crt0.c
FONTLIB := $(BUILD)/libfont/libfont.a
USER_LIB_OBJ := $(patsubst %.c,$(BUILD)/user/%.o,$(USER_LIB_C))

# libsys (libsys/): kernel objects behind handles with MX_* types and status codes.
# Needs no C library (own system call stubs, no errno), position independent: the
# one archive links into the in-tree programs and into musl ones (static, static-pie,
# dynamic PIE). abi-check.o compares its constants with the kernel's headers
LIBSYS := $(BUILD)/libsys/libsys.a
LIBSYS_C := $(wildcard libsys/src/*.c)
LIBSYS_OBJ := $(patsubst libsys/src/%.c,$(BUILD)/libsys/%.o,$(LIBSYS_C))
LIBSYS_CFLAGS := -std=gnu99 -O2 -g -Wall -Wextra -Werror $(ARCH_CFLAGS) $(ARCH_CONFIG_CPPFLAGS) -ffreestanding -fno-builtin \
	-fno-tree-loop-distribute-patterns -fPIE -fno-stack-protector -fno-common \
	-fno-asynchronous-unwind-tables -MMD -MP -I $(ROOT)/libsys/include

# Programs: build/bin/<name>, installed in /apps on the disks
BIN := $(BUILD)/bin
USER_LD := lib/user.ld
COREUTILS := ls cat write touch mkdir rm kill env sleep time date uptime proc meminfo cpuinfo echo grep wc head lspci acpi hexdump dmesg mount evtest ping ifconfig route nc host handles netstat wget
# Same program under another name (it can check argv[0])
ALIASES := read:cat delete:rm append:write cpuid:cpuinfo umount:mount
CORE := init seatd consoled appd fontd netd
PROGRAMS := $(addprefix core/,$(CORE)) sh demo editor mproc systest fbdemo compdemo compositor windemo term shell procmon guitest pngview fileman $(COREUTILS) $(foreach a,$(ALIASES),$(firstword $(subst :, ,$(a))))
APPS := $(addprefix $(BIN)/,$(PROGRAMS))

$(BIN)/core/init: $(BUILD)/user/apps/init/init.o
$(BIN)/sh: $(BUILD)/user/apps/sh/sh.o
$(BIN)/demo: $(BUILD)/user/apps/example/demo.o
$(BIN)/editor: $(BUILD)/user/apps/editor/editor.o
$(BIN)/mproc: $(BUILD)/user/apps/multiprocessing/mproc.o
$(BIN)/systest: $(BUILD)/user/apps/systest/systest.o $(BUILD)/user/apps/systest/threads.o $(BUILD)/user/apps/systest/kobjects.o $(BUILD)/user/apps/systest/tasks.o
$(BIN)/fbdemo: $(BUILD)/user/apps/fbdemo/fbdemo.o
$(BIN)/compdemo: $(BUILD)/user/apps/compdemo/compdemo.o
$(BIN)/compositor: $(BUILD)/user/apps/compositor/compositor.o $(BUILD)/user/apps/compositor/compositor_client.o $(BUILD)/user/apps/compositor/compositor_window.o $(BUILD)/user/apps/compositor/compositor_profile.o $(BUILD)/user/apps/compositor/compositor_scene.o $(BUILD)/user/apps/compositor/compositor_damage.o $(BUILD)/user/apps/compositor/compositor_render.o
$(BIN)/windemo: $(BUILD)/user/apps/windemo/windemo.o
$(BIN)/term: $(BUILD)/user/apps/term/term.o
$(BIN)/shell: $(BUILD)/user/apps/shell/shell.o
$(BIN)/procmon: $(BUILD)/user/apps/procmon/procmon.o
$(BIN)/guitest: $(BUILD)/user/apps/guitest/guitest.o
$(BIN)/pngview: $(BUILD)/user/apps/pngview/pngview.o
$(BIN)/fileman: $(BUILD)/user/apps/fileman/fileman.o
$(BIN)/core/seatd: $(BUILD)/user/apps/seatd/seatd.o
$(BIN)/core/consoled: $(BUILD)/user/apps/consoled/consoled.o
$(BIN)/core/appd: $(BUILD)/user/apps/appd/appd.o
$(BIN)/core/fontd: $(BUILD)/user/apps/fontd/fontd.o $(FONTLIB)
$(BIN)/core/netd: $(BUILD)/user/apps/netd/netd.o $(BUILD)/user/apps/netd/dhcp.o $(BUILD)/user/apps/netd/dns.o
$(foreach c,$(COREUTILS),$(eval $(BIN)/$(c): $(BUILD)/user/apps/coreutils/$(c).o))
$(foreach a,$(ALIASES),$(eval $(BIN)/$(firstword $(subst :, ,$(a))): $(BUILD)/user/apps/coreutils/$(lastword $(subst :, ,$(a))).o))

# Everything under config/ goes to /config on every disk, the USB drive and build/apps.tar
# (init.cfg, net/dns.cfg, applications/*.desktop for the start menu of shell...):
# a new file there needs no change here, make-disk.sh or tools/usb.sh
CONFIG_FILES := $(shell find config -type f)

# Everything under assets/ goes to /assets on every disk, the USB drive and build/apps.tar
# (wallpaper.png, icons, ...): a new file there needs no change here.
# make-disk.sh and tools/usb.sh take ASSETS_DIR from the environment (empty: no assets)
ASSETS_FILES := $(shell find assets -type f 2>/dev/null)
ASSETS_DIR   := $(if $(ASSETS_FILES),assets)
export ASSETS_DIR

# --- Targets ------------------------------------------------------------------

.PHONY: all apps clean
all: build/runtime.o apps
apps: $(APPS)

$(BUILD)/kernel/%.o: %.c
	@mkdir -p $(dir $@)
	$(CC) $(KERNEL_CFLAGS) -c $< -o $@

$(BUILD)/kernel/%.asm.o: %.asm
	@mkdir -p $(dir $@)
	$(AS) $(ASFLAGS) $< -o $@

$(BUILD)/user/%.o: %.c
	@mkdir -p $(dir $@)
	$(CC) $(USER_CFLAGS) -c $< -o $@

$(BUILD)/libsys/%.o: libsys/src/%.c
	@mkdir -p $(dir $@)
	$(CC) $(LIBSYS_CFLAGS) -c $< -o $@

# OpenType reader: link only into programs that explicitly need font parsing.
$(BUILD)/libfont/font_ot.o: lib/font_ot.c
	@mkdir -p $(dir $@)
	$(CC) $(USER_CFLAGS) -c $< -o $@

$(BUILD)/libfont/font_render.o: lib/font_render.c include/lib/font_render.h include/lib/font_ot.h
	@mkdir -p $(dir $@)
	$(CC) $(USER_CFLAGS) -c $< -o $@

$(FONTLIB): $(BUILD)/libfont/font_ot.o $(BUILD)/libfont/font_render.o
	@mkdir -p $(dir $@)
	$(AR) rcs $@ $^

$(BUILD)/libsys/abi-check.o: libsys/abi-check.c
	@mkdir -p $(dir $@)
	$(CC) $(USER_CFLAGS) -c $< -o $@

$(LIBSYS): $(LIBSYS_OBJ) $(BUILD)/libsys/abi-check.o
	@rm -f $@
	$(AR) rcs $@ $(LIBSYS_OBJ)

# -s: no debug information in the programs (smaller files on the disks).
# libsys.a after the objects: only the parts a program uses are linked
$(APPS): $(USER_LIB_OBJ) $(USER_LD) $(FONTLIB) $(LIBSYS)
	@mkdir -p $(dir $@)
	$(LD) $(LDFLAGS) -s -T $(USER_LD) -o $@ $(filter %.o,$^) $(filter %.a,$^) $(LIBSYS)

# --- musl (optional) ------------------------------------------------------------
#
# MUSL_DIR: a musl install dir, only include/ and lib/ are needed (tools/musl-build.sh
# makes one). Programs are compiled with gcc and a specs file made from it
# (tools/musl-specs.sh, like musl-gcc), so no musl-gcc is needed. Default: the first
# of these that exists; another one: make MUSL_DIR=/path (no spaces)
MUSL_DIR ?= $(firstword $(wildcard $(HOME)/musl/build))
MYOS_LDSO := /system/lib/ld-myos.so
MUSL_SPECS := $(BUILD)/musl/musl-gcc.specs
MUSL_LIBC := $(if $(MUSL_DIR),$(wildcard $(MUSL_DIR)/lib/libc.so))
MUSL_LIBC_A := $(if $(MUSL_DIR),$(wildcard $(MUSL_DIR)/lib/libc.a))
ifneq ($(wildcard $(MUSL_DIR)/include/stdio.h),)
MUSL_CC := $(CC) -specs $(MUSL_SPECS)
MUSL_DEP := $(MUSL_SPECS)
# Rewritten only when MUSL_DIR (or how the programs are linked) changes: the
# programs and the copy of libc.so are rebuilt then
$(MUSL_SPECS): tools/musl-specs.sh FORCE
	@mkdir -p $(dir $@)
	@{ sh tools/musl-specs.sh "$(MUSL_DIR)" $(MYOS_LDSO); echo "# $(DYN_RPATH)"; } > $@.tmp
	@if cmp -s $@.tmp $@; then rm $@.tmp; else mv $@.tmp $@; echo "musl: $(MUSL_DIR)"; fi
else
$(info musl: no musl in MUSL_DIR=$(MUSL_DIR) (include/stdio.h, lib/libc.so): dynamic programs and /system/lib skipped)
MUSL_LIBC :=
MUSL_LIBC_A :=
endif

# A test program built with musl (static and static-pie): with libc.a from MUSL_DIR,
# else musl-gcc from PATH (Debian/Ubuntu: musl-tools). systest runs it; without it,
# skipped. Programs linked with another C library must start at 8 MB or above
ifneq ($(MUSL_LIBC_A),)
MUSL_GCC := $(MUSL_CC)
else
MUSL_GCC := $(shell command -v musl-gcc 2>/dev/null)
MUSL_DEP :=
endif
# static-pie needs a libc.a of position independent code (and rcrt1.o): musl puts
# PIC objects into libc.a only when the compiler makes PIC by default (Debian/Ubuntu
# gcc does, Fedora's doesn't; tools/musl-build.sh passes -fPIE). Absolute 32-bit
# relocations in libc.a = not PIC: then musltest-pie is skipped
MUSL_PIE := $(BIN)/musltest-pie
ifneq ($(MUSL_LIBC_A),)
ifeq ($(wildcard $(MUSL_DIR)/lib/rcrt1.o),)
MUSL_PIE :=
else ifneq ($(shell readelf -rW "$(MUSL_LIBC_A)" 2>/dev/null | grep -m1 -E 'R_X86_64_32S? '),)
MUSL_PIE :=
endif
ifeq ($(MUSL_PIE),)
$(info musl: $(MUSL_LIBC_A) is not position independent code: musltest-pie skipped (rebuild musl with tools/musl-build.sh, or CFLAGS=-fPIE ./configure))
$(shell rm -f $(BIN)/musltest-pie)
endif
endif
ifneq ($(MUSL_GCC),)
MUSL_APPS := $(BIN)/musltest $(MUSL_PIE)
# After the rule above (it links with lib/user.ld): the disks below get them too
APPS += $(MUSL_APPS)
apps: $(MUSL_APPS)
endif
# libsys: -I libsys/include and the archive (musltest checks it from a musl program)
MUSL_LIBSYS := -I libsys/include
$(BIN)/musltest: apps/musltest/musltest.c $(MUSL_DEP) $(LIBSYS)
	@mkdir -p $(dir $@)
	$(MUSL_GCC) -static -O2 -Wall -Werror -s -Wl,-Ttext-segment=0x3000000 $(MUSL_LIBSYS) $< $(LIBSYS) -o $@
$(BIN)/musltest-pie: apps/musltest/musltest.c $(MUSL_DEP) $(LIBSYS)
	@mkdir -p $(dir $@)
	$(MUSL_GCC) -static-pie -fPIE -O2 -Wall -Werror -s $(MUSL_LIBSYS) $< $(LIBSYS) -o $@

# Dynamic linking: musl's libc.so is the C library and the dynamic linker at once.
# Only lib/libc.so goes to MyOS (the headers stay on this machine). build/system is
# /system on the disks, the USB drive and in build/apps.tar:
#   /system/lib/libc.so, /system/lib/ld-myos.so   the same file (ld-myos.so: PT_INTERP)
#   /system/lib/libdyntest.so, libdynplug.so     test libraries of apps/dyntest
# Without MUSL_DIR/lib/libc.so nothing of this is built and the disks have no /system
SYS := $(BUILD)/system
SYSTEM_FILES :=
ifneq ($(MUSL_LIBC),)
SYSTEM_FILES += $(SYS)/lib/libc.so $(SYS)/lib/ld-myos.so $(SYS)/lib/libdyntest.so $(SYS)/lib/libdynplug.so
APPS += $(BIN)/dyntest
apps: $(BIN)/dyntest $(SYSTEM_FILES)
# A libc.so not built by tools/musl-build.sh looks in /lib:/usr/local/lib:/usr/lib
# (its default path is compiled in): the test programs then carry /system/lib
# themselves (DT_RUNPATH)
ifeq ($(shell grep -qaF '/system/lib' "$(MUSL_LIBC)" && echo yes),)
DYN_RPATH := -Wl,-rpath,/system/lib
$(info musl: $(MUSL_LIBC) looks for libraries in /lib:/usr/lib, not /system/lib (see tools/musl-build.sh))
endif
endif
# For make-disk.sh and tools/usb.sh: the tree copied to /system (empty: none)
SYSTEM_DIR := $(if $(SYSTEM_FILES),$(SYS))
export SYSTEM_DIR

$(SYS)/lib/libc.so: $(MUSL_LIBC) $(MUSL_SPECS)
	@mkdir -p $(dir $@)
	cp -L "$<" $@
$(SYS)/lib/ld-myos.so: $(SYS)/lib/libc.so
	cp $< $@
$(SYS)/lib/libdyntest.so: apps/dyntest/libdyntest.c $(SYS)/lib/libc.so $(MUSL_SPECS)
	$(MUSL_CC) -shared -fPIC -O2 -Wall -Werror -s $< -o $@
$(SYS)/lib/libdynplug.so: apps/dyntest/libdynplug.c $(SYS)/lib/libdyntest.so $(MUSL_SPECS)
	$(MUSL_CC) -shared -fPIC -O2 -Wall -Werror -s $< -L$(SYS)/lib -ldyntest $(DYN_RPATH) -o $@
# PIE: loaded at 8 MB like a static-pie; PT_INTERP is MYOS_LDSO (the specs file)
$(BIN)/dyntest: apps/dyntest/dyntest.c $(SYS)/lib/libdyntest.so $(SYS)/lib/libdynplug.so $(MUSL_SPECS)
	@mkdir -p $(dir $@)
	$(MUSL_CC) -fPIE -pie -O2 -Wall -Werror -s $< -L$(SYS)/lib -ldyntest $(DYN_RPATH) -o $@


clean:
	rm -rf $(BUILD) kernel.bin

# Header dependencies generated by -MMD
-include $(shell find $(BUILD) -name '*.d' 2>/dev/null)


# Linked into Auren after UBS validation. No GRUB entry or wireless driver.
UBS_OBJ := $(KERNEL_OBJ) build/kernel/ubs.o
build/runtime.o: $(UBS_OBJ) Makefile
	$(LD) -r -o $@ $(UBS_OBJ) $(shell $(CC) -print-libgcc-file-name)
	objcopy --redefine-sym memcpy=myos_memcpy --redefine-sym memset=myos_memset --redefine-sym memmove=myos_memmove --redefine-sym memcmp=myos_memcmp $@
