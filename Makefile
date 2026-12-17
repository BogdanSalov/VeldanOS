.PHONY: all build image run smoke clean

all:
	bash scripts/veldan.sh all

build:
	bash scripts/veldan.sh build

image:
	bash scripts/veldan.sh image

run:
	bash scripts/veldan.sh run

smoke:
	bash scripts/veldan.sh smoke

clean:
	bash scripts/veldan.sh clean
	$(MAKE) -C myos clean

.PHONY: system run-system test-system test-gui test-desktop
system run-system: export BUILD_DIR := $(CURDIR)/build/system
system run-system: export VELDAN_SYSTEM := system
system run-system: export VELDAN_QEMU_FRAMEBUFFER := 1
system:
	bash scripts/veldan.sh all

run-system:
	bash scripts/veldan.sh run

test-system:
	bash scripts/system-test.sh autotest

test-gui:
	bash scripts/system-test.sh guitest

test-desktop:
	bash scripts/system-test.sh desktop

.PHONY: single-image test-net test-usb
single-image:
	BUILD_DIR="$(CURDIR)/build/single" VELDAN_SYSTEM=single VELDAN_QEMU_FRAMEBUFFER=1 bash scripts/veldan.sh all

test-net: single-image
	python3 myos/tests/net-test.py build/single/VeldanOS-x86_64-uefi.img

test-usb: single-image
	python3 myos/tests/usb-test.py build/single/VeldanOS-x86_64-uefi.img
	python3 myos/tests/usb-hid-test.py build/single/VeldanOS-x86_64-uefi.img
