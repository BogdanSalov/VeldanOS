#!/usr/bin/env python3
"""Capture QEMU's display and check the kernel's yellow test rectangle."""
import json
import socket
import sys

socket_path, image_path = sys.argv[1:]
with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as connection:
    connection.settimeout(10)
    connection.connect(socket_path)
    stream = connection.makefile("rwb", buffering=0)
    greeting = json.loads(stream.readline())
    if "QMP" not in greeting:
        raise SystemExit("QMP greeting missing")
    for command in (
        {"execute": "qmp_capabilities"},
        {"execute": "screendump", "arguments": {"filename": image_path}},
    ):
        stream.write(json.dumps(command).encode() + b"\n")
        while True:
            response = json.loads(stream.readline())
            if "error" in response:
                raise SystemExit(f"QMP failed: {response['error']}")
            if "return" in response:
                break

with open(image_path, "rb") as image:
    if image.readline().strip() != b"P6":
        raise SystemExit("Unsupported framebuffer capture format")
    dimensions = image.readline()
    while dimensions.startswith(b"#"):
        dimensions = image.readline()
    width, height = map(int, dimensions.split())
    if int(image.readline()) != 255 or width < 128 or height < 64:
        raise SystemExit("Unexpected framebuffer dimensions")
    pixels = image.read()
    if len(pixels) != width * height * 3:
        raise SystemExit("Incomplete framebuffer capture")
    for x, y in ((0, 0), (32, 16), (127, 63)):
        offset = (y * width + x) * 3
        if pixels[offset:offset + 3] != b"\xff\xff\x00":
            raise SystemExit(f"Unexpected pixel at {x},{y}: {pixels[offset:offset + 3].hex()}")
    if height >= 88 and width >= 8:
        for x, y, expected in ((0, 81, b"\x00\x00\x00"), (2, 81, b"\xff\xff\xff")):
            offset = (y * width + x) * 3
            if pixels[offset:offset + 3] != expected:
                raise SystemExit(f"Unexpected console pixel at {x},{y}: {pixels[offset:offset + 3].hex()}")
print("QEMU display contains the kernel framebuffer rectangle and console")
