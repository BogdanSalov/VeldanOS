#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

BUILD_DIR="${BUILD_DIR:-$ROOT/build}"
UEFI_TARGET="x86_64-unknown-uefi"
KERNEL_TARGET="x86_64-unknown-none"
EFI_ARTIFACT="$BUILD_DIR/uefi/BOOTX64.EFI"
KERNEL_ARTIFACT="$BUILD_DIR/kernel/AUREN.ELF"
DISK_IMAGE="${DISK_IMAGE:-$BUILD_DIR/VeldanOS-x86_64-uefi.img}"

usage() {
  cat <<'EOF'
VeldanOS build helper

Commands:
  build       Incrementally build the UEFI loader and check the Auren crate.
  image       Create a GPT disk with a FAT32 EFI System Partition and install files.
  run         Launch the disk image in QEMU with OVMF UEFI firmware.
  all         Run build, then create an image (requires a real AUREN.ELF).
  clean       Remove generated build output.

Environment:
  AUREN_ELF   Path to a separately linked Auren kernel ELF (default: build/kernel/AUREN.ELF).
  DISK_IMAGE  Output disk image path.
  BUILD_DIR   Build output directory.
  OVMF_CODE   OVMF code firmware image.
  OVMF_VARS   OVMF writable variables template.
  QEMU        QEMU executable (default: qemu-system-x86_64).

Examples:
  ./scripts/veldan.sh build
  AUREN_ELF=path/to/AUREN.ELF ./scripts/veldan.sh image
  ./scripts/veldan.sh run
EOF
}

need() {
  command -v "$1" >/dev/null 2>&1 || {
    echo "Missing required command: $1" >&2
    exit 127
  }
}

require_target_core() {
  local target="$1"
  local libdir
  libdir="$(rustc --print target-libdir --target "$target" 2>/dev/null || true)"
  if [[ -z "$libdir" || ! -d "$libdir" ]] || ! compgen -G "$libdir/libcore-*.rlib" >/dev/null; then
    echo "Missing Rust core library for target: $target" >&2
    echo "The active rustc does not have this target's Rust standard-library component." >&2
    if command -v dnf >/dev/null 2>&1; then
      case "$target" in
        x86_64-unknown-uefi)
          echo "On Fedora, install it with:" >&2
          echo "  sudo dnf install rust-std-static-x86_64-unknown-uefi" >&2
          ;;
        x86_64-unknown-none)
          echo "On Fedora, install it with:" >&2
          echo "  sudo dnf install rust-std-static-x86_64-unknown-none" >&2
          ;;
      esac
      echo "The Fedora target package must match the installed rustc version." >&2
    else
      echo "Install the target's Rust core/standard-library component matching this rustc toolchain." >&2
    fi
    echo "No rustup installation is required when using distribution-provided target packages." >&2
    exit 1
  fi
}

build() {
  need rustc
  need cargo
  mkdir -p "$BUILD_DIR/uefi" "$BUILD_DIR/kernel"

  echo "Using Rust compiler: $(rustc --version)"
  echo "Using Cargo: $(cargo --version)"
  require_target_core "$UEFI_TARGET"
  require_target_core "$KERNEL_TARGET"

  # Cargo fingerprints dependencies and source files; unchanged crates are
  # reused automatically. Use --release for optimized artifacts.
  cargo build --release --target "$UEFI_TARGET" -p veldan-uefi-x86_64
  install -m 0644 "target/$UEFI_TARGET/release/BOOTX64.efi" "$EFI_ARTIFACT"

  # Auren is currently a no_std library scaffold, not yet a linked kernel
  # executable. Compile/check it for the intended freestanding target, but do
  # not rename an rlib into AUREN.ELF or pretend it is bootable.
  cargo check -p auren --target "$KERNEL_TARGET"
  echo "UEFI loader: $EFI_ARTIFACT"
  echo "Auren: crate checked; linked AUREN.ELF is not available yet."
}

check_kernel_elf() {
  local elf="$1"
  [[ -f "$elf" ]] || {
    echo "Kernel ELF not found: $elf" >&2
    echo "Auren currently has no linked x86_64 kernel entry point. The image command requires a real AUREN.ELF; it will not fabricate one." >&2
    exit 2
  }
  need readelf
  readelf -h "$elf" | grep -Eq 'Class:[[:space:]]+ELF64' || {
    echo "Kernel must be ELF64." >&2; exit 2;
  }
  readelf -h "$elf" | grep -Eq 'Machine:[[:space:]]+Advanced Micro Devices X86-64' || {
    echo "Kernel ELF machine must be AMD x86-64." >&2; exit 2;
  }
}

make_image() {
  need sgdisk
  need mformat
  need mmd
  need mcopy
  need readelf

  local elf="${AUREN_ELF:-$KERNEL_ARTIFACT}"
  check_kernel_elf "$elf"
  [[ -f "$EFI_ARTIFACT" ]] || {
    echo "UEFI application missing. Run: ./scripts/veldan.sh build" >&2
    exit 2
  }

  mkdir -p "$(dirname "$DISK_IMAGE")"
  rm -f "$DISK_IMAGE"
  truncate -s 512M "$DISK_IMAGE"

  # 1 MiB alignment; one GPT EFI System Partition occupying the rest.
  sgdisk --clear \
    --new=1:2048:0 \
    --typecode=1:EF00 \
    --change-name=1:Veldan-ESP \
    "$DISK_IMAGE"

  # mtools writes directly to the partition at byte offset 1 MiB;
  # no loop device, root privileges, or host filesystem mount is needed.
  mformat -i "$DISK_IMAGE@@1048576" -F -v VELDAN ::
  mmd -i "$DISK_IMAGE@@1048576" ::/EFI
  mmd -i "$DISK_IMAGE@@1048576" ::/EFI/BOOT
  mmd -i "$DISK_IMAGE@@1048576" ::/EFI/VeldanOS
  mcopy -i "$DISK_IMAGE@@1048576" "$EFI_ARTIFACT" ::/EFI/BOOT/BOOTX64.EFI
  mcopy -i "$DISK_IMAGE@@1048576" "$elf" ::/EFI/VeldanOS/AUREN.ELF

  echo "Created UEFI/GPT/FAT32 image: $DISK_IMAGE"
  echo "ESP contents:"
  echo "  /EFI/BOOT/BOOTX64.EFI"
  echo "  /EFI/VeldanOS/AUREN.ELF"
}

find_ovmf() {
  local code="${OVMF_CODE:-}"
  local vars="${OVMF_VARS:-}"

  if [[ -z "$code" ]]; then
    for candidate in /usr/share/OVMF/OVMF_CODE.fd /usr/share/edk2/x64/OVMF_CODE.4m.fd /usr/share/edk2/ovmf/OVMF_CODE.fd; do
      if [[ -f "$candidate" ]]; then code="$candidate"; break; fi
    done
  fi
  if [[ -z "$vars" ]]; then
    for candidate in /usr/share/OVMF/OVMF_VARS.fd /usr/share/edk2/x64/OVMF_VARS.4m.fd /usr/share/edk2/ovmf/OVMF_VARS.fd; do
      if [[ -f "$candidate" ]]; then vars="$candidate"; break; fi
    done
  fi
  [[ -f "$code" ]] || { echo "Set OVMF_CODE to an OVMF_CODE.fd firmware image." >&2; exit 2; }
  [[ -f "$vars" ]] || { echo "Set OVMF_VARS to an OVMF_VARS.fd template." >&2; exit 2; }
  printf '%s\n%s\n' "$code" "$vars"
}

run_qemu() {
  need "${QEMU:-qemu-system-x86_64}"
  [[ -f "$DISK_IMAGE" ]] || {
    echo "Disk image not found: $DISK_IMAGE. Run the image command first." >&2
    exit 2
  }

  firmware_output="$(find_ovmf)"
  mapfile -t firmware <<< "$firmware_output"
  local vars_copy="$BUILD_DIR/OVMF_VARS.run.fd"
  mkdir -p "$BUILD_DIR"
  cp "${firmware[1]}" "$vars_copy"

  "${QEMU:-qemu-system-x86_64}" \
    -machine q35,accel="${QEMU_ACCEL:-tcg}" \
    -cpu qemu64 \
    -m 512M \
    -drive if=pflash,format=raw,readonly=on,file="${firmware[0]}" \
    -drive if=pflash,format=raw,file="$vars_copy" \
    -drive if=none,id=veldandisk,format=raw,file="$DISK_IMAGE" \
    -device virtio-blk-pci,drive=veldandisk \
    -serial stdio \
    -monitor none \
    -net none \
    -no-reboot
}

case "${1:-}" in
  build) build ;;
  image) make_image ;;
  run) run_qemu ;;
  all) build; make_image ;;
  clean) rm -rf "$BUILD_DIR" ;;
  -h|--help|help|"") usage ;;
  *) echo "Unknown command: $1" >&2; usage >&2; exit 2 ;;
esac
