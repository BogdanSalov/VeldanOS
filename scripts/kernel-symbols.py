"""Populate the reserved read-only section of the installed x86_64 kernel."""
import struct
import subprocess
import sys


def populate(path):
    sections = subprocess.check_output(["objdump", "-h", path]).splitlines()
    section, = (row.split() for row in sections if row.split()[1:2] == [b".panic_symbols"])
    size, base, _, offset = (int(value, 16) for value in section[2:6])
    symbols = []
    for line in subprocess.check_output(["nm", "-n", path]).splitlines():
        fields = line.split(maxsplit=2)
        if len(fields) == 3 and fields[1] in (b"T", b"t"):
            symbols.append((int(fields[0], 16), fields[2]))
    if not symbols or symbols != sorted(symbols, key=lambda pair: pair[0]):
        raise ValueError("missing or unsorted kernel text symbols")

    # ksyms_count, alignment padding, ksym_t entries, then NUL-terminated names.
    entries = bytearray(struct.pack("<I4x", len(symbols)))
    strings = bytearray()
    start = base + len(entries) + 16 * len(symbols)
    for address, name in symbols:
        entries.extend(struct.pack("<QQ", address, start + len(strings)))
        strings.extend(name + b"\0")
    if len(entries) + len(strings) > size:
        raise ValueError("kernel symbol table exceeds reserved space")
    with open(path, "r+b") as kernel:
        kernel.seek(offset)
        if kernel.read(size) != bytes(size):
            raise ValueError("expected an empty panic symbol section")
        kernel.seek(offset)
        kernel.write(entries + strings)
    print(f"Installed {len(symbols)} kernel symbols")


if __name__ == "__main__":
    populate(sys.argv[1])
