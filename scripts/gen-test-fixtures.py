#!/usr/bin/env python3
"""KalaBoot test fixtures — synthetic ISO 9660 / disk images (no real ISO download).

Mirrors the layout of `kalaboot-core/src/iso.rs::test_iso::build_test_iso`
(PVD sector 16, El Torito boot record 17, terminator 18, catalog 19,
root dir 20) so the on-disk fixtures exercise exactly the same parser
paths as the in-memory unit-test ISO.

Usage:
    python3 scripts/gen-test-fixtures.py [--out DIR]
Default output: crates/kalaboot-core/tests/fixtures/
Writes a MANIFEST.json with SHA-256 of every fixture.

Fixtures:
  windows-uefi-bios.iso  Windows markers + El Torito x86 + efi/boot/bootx64.efi
  linux-uefi-only.iso    El Torito EFI platform (0xEF), no Windows markers
  non-bootable.iso       Valid PVD, no El Torito record, no boot files
  bad-magic.iso          64 KiB of zeroes (not an ISO)
  truncated.iso          5 bytes ("CD001")
  blank-1m.img           1 MiB zeroed image (GPT/MBR write target for tests)
"""

import argparse
import hashlib
import json
import os
import struct
import sys

SECTOR = 2048


def dir_record(name: bytes, extent: int, size: int, is_dir: bool) -> bytes:
    length = 33 + len(name) + (1 if len(name) % 2 == 0 else 0)
    rec = bytearray(length)
    rec[0] = length
    rec[2:6] = struct.pack("<I", extent)
    rec[6:10] = struct.pack(">I", extent)
    rec[10:14] = struct.pack("<I", size)
    rec[14:18] = struct.pack(">I", size)
    rec[25] = 0x02 if is_dir else 0x00
    rec[32] = len(name)
    rec[33:33 + len(name)] = name
    return bytes(rec)


def write_dir(iso: bytearray, sector: int, records) -> None:
    off = sector * SECTOR
    dot = dir_record(b"\x00", sector, SECTOR, True)
    dotdot = dir_record(b"\x01", sector, SECTOR, True)
    for rec in [dot, dotdot, *records]:
        iso[off:off + len(rec)] = rec
        off += len(rec)


def pvd(iso: bytearray, root_extent: int, root_size: int, vol_id: bytes) -> None:
    p = memoryview(iso)[16 * SECTOR:17 * SECTOR]
    p[0] = 1
    p[1:6] = b"CD001"
    p[6] = 1
    p[8:24] = b"KALABOOT-TEST   "
    p[40:40 + len(vol_id)] = vol_id
    root = dir_record(b"\x00", root_extent, root_size, True)
    p[156:156 + len(root)] = root


def boot_record(iso: bytearray, catalog_lba: int) -> None:
    b = memoryview(iso)[17 * SECTOR:18 * SECTOR]
    b[0] = 0
    b[1:6] = b"CD001"
    b[6] = 1
    b[7:30] = b"EL TORITO SPECIFICATION"
    b[0x47:0x4B] = struct.pack("<I", catalog_lba)


def terminator(iso: bytearray) -> None:
    t = memoryview(iso)[18 * SECTOR:19 * SECTOR]
    t[0] = 255
    t[1:6] = b"CD001"


def boot_catalog(iso: bytearray, platform: int, bootable: bool = True) -> None:
    c = memoryview(iso)[19 * SECTOR:20 * SECTOR]
    c[0] = 0x01  # validation entry
    c[1] = platform  # 0x00 x86, 0xEF EFI
    c[28] = 0x55
    c[29] = 0xAA
    c[32] = 0x88 if bootable else 0x00  # default entry: bootable
    c[33] = 0x00  # no emulation


def windows_iso() -> bytes:
    iso = bytearray(26 * SECTOR)
    pvd(iso, 20, SECTOR, b"TESTVOL")
    boot_record(iso, 19)
    terminator(iso)
    boot_catalog(iso, 0x00)  # x86 BIOS
    write_dir(iso, 20, [
        dir_record(b"SETUP.EXE;1", 21, 4, False),
        dir_record(b"SOURCES", 22, SECTOR, True),
        dir_record(b"EFI", 23, SECTOR, True),
    ])
    write_dir(iso, 22, [dir_record(b"INSTALL.WIM;1", 25, 8, False)])
    write_dir(iso, 23, [dir_record(b"BOOT", 24, SECTOR, True)])
    write_dir(iso, 24, [dir_record(b"BOOTX64.EFI;1", 25, 8, False)])
    return bytes(iso)


def linux_uefi_iso() -> bytes:
    iso = bytearray(26 * SECTOR)
    pvd(iso, 20, SECTOR, b"LINUXTEST")
    boot_record(iso, 19)
    terminator(iso)
    boot_catalog(iso, 0xEF)  # EFI platform — BIOS must be False
    write_dir(iso, 20, [
        dir_record(b"EFI", 23, SECTOR, True),
        dir_record(b"README.TXT;1", 21, 4, False),
    ])
    write_dir(iso, 23, [dir_record(b"BOOT", 24, SECTOR, True)])
    write_dir(iso, 24, [dir_record(b"BOOTX64.EFI;1", 25, 8, False)])
    return bytes(iso)


def non_bootable_iso() -> bytes:
    iso = bytearray(26 * SECTOR)
    pvd(iso, 20, SECTOR, b"NOBOOT")
    terminator(iso)  # sector 17 is the terminator; no El Torito record
    write_dir(iso, 20, [dir_record(b"README.TXT;1", 21, 4, False)])
    return bytes(iso)


FIXTURES = [
    ("windows-uefi-bios.iso", windows_iso),
    ("linux-uefi-only.iso", linux_uefi_iso),
    ("non-bootable.iso", non_bootable_iso),
    ("bad-magic.iso", lambda: bytes(64 * 1024)),
    ("truncated.iso", lambda: b"CD001"),
    ("blank-1m.img", lambda: bytes(1024 * 1024)),
]


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", default="crates/kalaboot-core/tests/fixtures")
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    manifest = []
    for name, build in FIXTURES:
        data = build()
        path = os.path.join(args.out, name)
        with open(path, "wb") as f:
            f.write(data)
        digest = hashlib.sha256(data).hexdigest()
        manifest.append({"file": name, "bytes": len(data), "sha256": digest})
        print(f"{name}: {len(data)} bytes sha256={digest}")
    with open(os.path.join(args.out, "MANIFEST.json"), "w") as f:
        json.dump({"generated_by": "scripts/gen-test-fixtures.py",
                   "note": "Synthetic fixtures only — no real ISO was downloaded.",
                   "fixtures": manifest}, f, indent=2)
    print(f"Wrote {len(manifest)} fixtures to {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
