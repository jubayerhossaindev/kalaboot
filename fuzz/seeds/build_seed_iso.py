#!/usr/bin/env python3
"""Build the seed ISO for fuzz/corpus/iso_parser/valid-windows-like.iso.

Mirrors the synthetic Windows-like ISO in
crates/kalaboot-core/src/iso.rs (tests::build_test_iso): PVD at sector
16, El Torito boot record at 17, terminator at 18, boot catalog at 19,
root dir at 20 with SETUP.EXE, SOURCES/INSTALL.WIM and
EFI/BOOT/BOOTX64.EFI. Only a seed — the fuzzer mutates from here.

Usage: python3 seeds/build_seed_iso.py
"""

import struct
from pathlib import Path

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


def main() -> None:
    iso = bytearray(25 * SECTOR)

    pvd = memoryview(iso)[16 * SECTOR:17 * SECTOR]
    pvd[0] = 1
    pvd[1:6] = b"CD001"
    pvd[6] = 1
    pvd[8:24] = b"KALABOOT-TEST   "
    pvd[40:47] = b"TESTVOL"
    root = dir_record(b"\x00", 20, SECTOR, True)
    pvd[156:156 + len(root)] = root

    brvd = memoryview(iso)[17 * SECTOR:18 * SECTOR]
    brvd[0] = 0
    brvd[1:6] = b"CD001"
    brvd[6] = 1
    brvd[7:30] = b"EL TORITO SPECIFICATION"
    brvd[0x47:0x4B] = struct.pack("<I", 19)

    iso[18 * SECTOR] = 255
    iso[18 * SECTOR + 1:18 * SECTOR + 6] = b"CD001"

    cat = memoryview(iso)[19 * SECTOR:20 * SECTOR]
    cat[0] = 0x01
    cat[1] = 0x00
    cat[28] = 0x55
    cat[29] = 0xAA
    cat[32] = 0x88

    write_dir(iso, 20, [
        dir_record(b"SETUP.EXE;1", 21, 4, False),
        dir_record(b"SOURCES", 22, SECTOR, True),
        dir_record(b"EFI", 23, SECTOR, True),
    ])
    write_dir(iso, 22, [dir_record(b"INSTALL.WIM;1", 25, 8, False)])
    write_dir(iso, 23, [dir_record(b"BOOT", 24, SECTOR, True)])
    write_dir(iso, 24, [dir_record(b"BOOTX64.EFI;1", 25, 8, False)])

    out = Path(__file__).resolve().parent.parent / "corpus" / "iso_parser" / "valid-windows-like.iso"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(bytes(iso))
    print(f"wrote {out} ({len(iso)} bytes)")


if __name__ == "__main__":
    main()
