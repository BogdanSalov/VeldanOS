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
  build       Incrementally build the UEFI loader and the Auren kernel.
  image       Create a GPT disk with a FAT32 EFI System Partition and install files.
  run         Launch the disk image in QEMU with OVMF UEFI firmware.
  smoke       Build and verify that Auren accepts the handoff under QEMU.
  all         Run build, then create an image.
  clean       Remove generated build output.

Environment:
  AUREN_ELF   Override the linked Auren kernel ELF (default: build/kernel/AUREN.ELF).
  DISK_IMAGE  Output disk image path.
  BUILD_DIR   Build output directory.
  OVMF_CODE   OVMF code firmware image.
  OVMF_VARS   OVMF writable variables template.
  QEMU        QEMU executable (default: qemu-system-x86_64).
  QEMU_HEADLESS  Set to 1 to disable the graphical display.
  VELDAN_QEMU_FRAMEBUFFER  Set to 1 only for QEMU Q35/OVMF with standard VGA.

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

build() {
  need rustup
  need rustc
  need cargo
  mkdir -p "$BUILD_DIR/uefi" "$BUILD_DIR/kernel"

  echo "Using Rust compiler: $(rustc --version)"
  echo "Using Cargo: $(cargo --version)"
  rustup target add "$UEFI_TARGET" "$KERNEL_TARGET"

  # Cargo fingerprints dependencies and source files; unchanged crates are
  # reused automatically. Use --release for optimized artifacts.
  local -a loader_features=()
  if [[ "${VELDAN_QEMU_FRAMEBUFFER:-0}" == 1 ]]; then
    loader_features=(--features qemu-framebuffer)
  fi
  cargo build --locked --release --target "$UEFI_TARGET" -p veldan-uefi-x86_64 "${loader_features[@]}"
  install -m 0644 "target/$UEFI_TARGET/release/BOOTX64.efi" "$EFI_ARTIFACT"

  local -a kernel_features=()
  if [[ -n "${VELDAN_SYSTEM:-}" ]]; then
    make -s -C myos -j8 build/runtime.o apps
    kernel_features=(--features "$VELDAN_SYSTEM")
  fi
  cargo build --locked --release --target "$KERNEL_TARGET" -p auren --bin auren "${kernel_features[@]}"
  install -m 0644 "target/$KERNEL_TARGET/release/auren" "$KERNEL_ARTIFACT"
  if [[ -n "${VELDAN_SYSTEM:-}" ]]; then
    python3 scripts/kernel-symbols.py "$KERNEL_ARTIFACT"
  fi
  echo "UEFI loader: $EFI_ARTIFACT"
  echo "Auren kernel: $KERNEL_ARTIFACT"
}

check_kernel_elf() {
  local elf="$1"
  [[ -f "$elf" ]] || {
    echo "Kernel ELF not found: $elf" >&2
    echo "Run make build or set AUREN_ELF to an existing kernel." >&2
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

  if [[ -n "${VELDAN_SYSTEM:-}" ]]; then
    mcopy -s -i "$DISK_IMAGE@@1048576" myos/build/bin ::/apps
    mcopy -s -i "$DISK_IMAGE@@1048576" myos/config myos/assets ::/
    echo "Hello from MyOS disk" | mcopy -i "$DISK_IMAGE@@1048576" - ::/hello.txt
    mmd -i "$DISK_IMAGE@@1048576" ::/Documents
    echo "Welcome to VeldanOS" | mcopy -i "$DISK_IMAGE@@1048576" - "::/Documents/Read me first.txt"
    if [[ -d myos/build/system ]]; then
      mcopy -s -i "$DISK_IMAGE@@1048576" myos/build/system ::/
    fi
  fi
  echo "Created UEFI/GPT/FAT32 image: $DISK_IMAGE"
  echo "ESP contents:"
  echo "  /EFI/BOOT/BOOTX64.EFI"
  echo "  /EFI/VeldanOS/AUREN.ELF"
}

find_ovmf() {
  local code="${OVMF_CODE:-}"
  local vars="${OVMF_VARS:-}"

  if [[ -z "$code" ]]; then
    for candidate in /usr/share/OVMF/OVMF_CODE_4M.fd /usr/share/OVMF/OVMF_CODE.fd /usr/share/edk2/x64/OVMF_CODE.4m.fd /usr/share/edk2/ovmf/OVMF_CODE.fd; do
      if [[ -f "$candidate" ]]; then code="$candidate"; break; fi
    done
  fi
  if [[ -z "$vars" ]]; then
    for candidate in /usr/share/OVMF/OVMF_VARS_4M.fd /usr/share/OVMF/OVMF_VARS.fd /usr/share/edk2/x64/OVMF_VARS.4m.fd /usr/share/edk2/ovmf/OVMF_VARS.fd; do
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
  local -a display=()
  local -a monitor=()
  if [[ -n "${QEMU_QMP_SOCKET:-}" ]]; then
    monitor=(-qmp "unix:$QEMU_QMP_SOCKET,server=on,wait=off")
  fi
  if [[ "${QEMU_HEADLESS:-0}" == 1 ]]; then
    display=(-display none)
  fi
  mkdir -p "$BUILD_DIR"
  cp "${firmware[1]}" "$vars_copy"

  local -a devices=(-device virtio-blk-pci,drive=veldandisk -net none)
  if [[ -n "${VELDAN_SYSTEM:-}" ]]; then
    devices=(-device ide-hd,drive=veldandisk,bus=ide.0 -nic user,model=e1000)
  fi
  exec "${QEMU:-qemu-system-x86_64}" "${display[@]}" "${monitor[@]}" \
    -machine q35,accel="${QEMU_ACCEL:-tcg}" \
    -cpu qemu64 \
    -smp "${QEMU_CPUS:-1}" \
    -vga "${QEMU_VIDEO:-std}" \
    -m 512M \
    -drive if=pflash,format=raw,readonly=on,file="${firmware[0]}" \
    -drive if=pflash,format=raw,file="$vars_copy" \
    -drive if=none,id=veldandisk,format=raw,file="$DISK_IMAGE" \
    "${devices[@]}" \
    -serial stdio \
    -monitor none \
    -no-reboot
}

smoke() (
  local_dir=$(mktemp -d)
  emulator_pid=
  cleanup_smoke() {
    if [[ -n "$emulator_pid" ]]; then
      kill "$emulator_pid" 2>/dev/null || true
      wait "$emulator_pid" 2>/dev/null || true
    fi
    rm -rf -- "$local_dir"
  }
  trap cleanup_smoke EXIT
  export BUILD_DIR="$local_dir/build"
  export DISK_IMAGE="$local_dir/boot.img"
  export AUREN_ELF="$BUILD_DIR/kernel/AUREN.ELF"
  export QEMU_HEADLESS=1
  export VELDAN_QEMU_FRAMEBUFFER=1
  export QEMU_QMP_SOCKET="$local_dir/qmp.sock"
  KERNEL_ARTIFACT="$AUREN_ELF"
  EFI_ARTIFACT="$BUILD_DIR/uefi/BOOTX64.EFI"
  build
  make_image
  check_boot_marker() {
    local expected="$1"
    local rejected="$2"
    local result=1
    run_qemu >"$local_dir/serial.log" 2>&1 &
    emulator_pid=$!
    for ((attempt = 0; attempt < 300; attempt++)); do
      if grep -Fq "$rejected" "$local_dir/serial.log"; then
        break
      fi
      if grep -Fq "$expected" "$local_dir/serial.log"; then
        result=0
        break
      fi
      if ! kill -0 "$emulator_pid" 2>/dev/null; then
        break
      fi
      sleep 0.1
    done
    kill "$emulator_pid" 2>/dev/null || true
    wait "$emulator_pid" 2>/dev/null || true
    emulator_pid=
    cat "$local_dir/serial.log"
    if ((result != 0)); then
      echo "Expected boot message: $expected" >&2
    fi
    return "$result"
  }

  # Capture the display before terminating QEMU to verify the pixels reached
  # the emulated display, independently from the serial status message.
  run_qemu >"$local_dir/serial.log" 2>&1 &
  emulator_pid=$!
  for ((attempt = 0; attempt < 300; attempt++)); do
    if grep -Fq 'AUREN: UBS accepted' "$local_dir/serial.log"; then break; fi
    if ! kill -0 "$emulator_pid" 2>/dev/null; then break; fi
    sleep 0.1
  done
  if ! grep -Fq 'AUREN: framebuffer drawn' "$local_dir/serial.log" ||
     ! grep -Fq 'AUREN: UBS accepted' "$local_dir/serial.log"; then
    cat "$local_dir/serial.log" >&2
    return 1
  fi
  python3 scripts/check-framebuffer.py "$QEMU_QMP_SOCKET" "$local_dir/display.ppm"
  kill "$emulator_pid" 2>/dev/null || true
  wait "$emulator_pid" 2>/dev/null || true
  emulator_pid=
  cat "$local_dir/serial.log"
  # The feature also permits a headless machine with no graphics protocol.
  export QEMU_VIDEO=none
  check_boot_marker 'AUREN: UBS accepted' 'AUREN: framebuffer drawn' || return 1
  export QEMU_VIDEO=std
  # Exercise the actual firmware entry path with a file of the expected
  # minimum size whose ELF signature is invalid.
  truncate -s 64 "$local_dir/invalid.elf"
  mcopy -o -i "$DISK_IMAGE@@1048576" "$local_dir/invalid.elf" ::/EFI/VeldanOS/AUREN.ELF
  check_boot_marker 'VeldanOS preflight: LOAD_ERROR' 'AUREN: entered'
)

case "${1:-}" in
  build) build ;;
  image) make_image ;;
  run) run_qemu ;;
  smoke) smoke ;;
  all) build; make_image ;;
  clean) rm -rf "$BUILD_DIR" ;;
  -h|--help|help|"") usage ;;
  *) echo "Unknown command: $1" >&2; usage >&2; exit 2 ;;
esac
