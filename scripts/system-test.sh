#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
case "$1" in
  autotest) marker='^0 tests failed' ;;
  guitest) marker='GUI-E2E: PASS' ;;
  desktop) marker='DESKTOP-E2E: PASS' ;;
  *) exit 2 ;;
esac
export BUILD_DIR="$PWD/build/$1" VELDAN_SYSTEM="$1" VELDAN_QEMU_FRAMEBUFFER=1
export QEMU_HEADLESS=1 QEMU_CPUS="${QEMU_CPUS:-4}"
bash scripts/veldan.sh all
log="$BUILD_DIR/serial.log"
if ! timeout "${TEST_TIMEOUT:-300}" bash scripts/veldan.sh run >"$log" 2>&1 ||
   ! grep -q 'AUREN: UBS accepted' "$log" ||
   ! grep -q 'AUREN: boot context published' "$log" ||
   ! grep -q "$marker" "$log" ||
   ! grep -q '^init: power off' "$log" ||
   grep -Eq 'PANIC|BUG:|E2E: FAIL|AUREN: fatal' "$log" ||
   { (( QEMU_CPUS > 1 )) && ! grep -q "^SMP: $QEMU_CPUS of $QEMU_CPUS CPUs running" "$log"; }; then
    tail -40 "$log"
    echo "See $log" >&2
    exit 1
fi
grep -E 'SMP: .*CPUs running|tests failed|E2E: PASS|^init: power off' "$log"
