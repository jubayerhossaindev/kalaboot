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
  truncated-after-pvd.iso  Valid PVD (17 sectors) then EOF — sector 17 unreadable
  no-boot-catalog.iso    El Torito boot record points at sector 19, but that
                         sector is zeroed: no boot-catalog validation entry
  gpt-overlap.img        256 KiB GPT image; ESP 34..200 and Basic Data
                         150..300 overlap on LBAs 150..200 (must be refused
                         by write_gpt_partitions, surfaced by parse_gpt_entries)
  zip-oversized-header.zip  Valid stored ZIP, one 5-byte entry, but the
                         central directory claims 100,000,000 uncompressed
                         bytes (> 64 MiB MAX_ZIP_ENTRY_BYTES): zip-bomb header
  blank-1m.img           1 MiB zeroed image (GPT/MBR write target for tests)
"""

import argparse
import hashlib
import json
import os
import struct
import sys
import zlib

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


def truncated_after_pvd_iso() -> bytes:
    # Valid PVD (sectors 0..16) then EOF: the descriptor scan in
    # analyse_iso cannot read sector 17, so it must fail IsoParse
    # instead of panicking. Distinct from truncated.iso (5 bytes,
    # rejected before any sector is read).
    return windows_iso()[:17 * SECTOR]


def no_boot_catalog_iso() -> bytes:
    # El Torito boot record (sector 17) still points at catalog LBA 19,
    # but sector 19 is zeroed: no validation entry (byte 0 != 0x01).
    # Distinct from non-bootable.iso, which has no boot record at all.
    iso = bytearray(windows_iso())
    iso[19 * SECTOR:20 * SECTOR] = bytes(SECTOR)
    return bytes(iso)


# --- GPT image with overlapping partitions (512-byte sectors) ---
GPT_SECTOR = 512
GPT_TOTAL_SECTORS = 512  # 256 KiB image; last usable LBA = 512-1-32 = 479
ESP_GUID_LE = bytes([
    0x28, 0x73, 0x2A, 0xC1, 0x1F, 0xF8, 0xD2, 0x11,
    0xBA, 0x4B, 0x00, 0xA0, 0xC9, 0x3E, 0xC9, 0x3B,
])  # C12A7328-F81F-11D2-BA4B-00A0C93EC93B
MSDATA_GUID_LE = bytes([
    0xA2, 0xA0, 0xD0, 0xEB, 0xE5, 0xB9, 0x33, 0x44,
    0x87, 0xC0, 0x68, 0xB6, 0xB7, 0x26, 0x99, 0xC7,
])  # EBD0A0A2-B9E5-4433-87C0-68B6B72699C7


def _gpt_entry(type_guid: bytes, unique: bytes, first: int, last: int, name: str) -> bytes:
    e = bytearray(128)
    e[0:16] = type_guid
    e[16:32] = unique
    e[32:40] = struct.pack("<Q", first)
    e[40:48] = struct.pack("<Q", last)
    e[48:56] = struct.pack("<Q", 0)  # attributes
    utf16 = name.encode("utf-16-le")[:72]
    e[56:56 + len(utf16)] = utf16
    return bytes(e)


def _gpt_header(my_lba: int, alt_lba: int, entries_lba: int, entries_crc: int) -> bytes:
    h = bytearray(GPT_SECTOR)
    h[0:8] = b"EFI PART"
    h[8:12] = struct.pack("<I", 0x00010000)  # revision 1.0
    h[12:16] = struct.pack("<I", 92)  # header size
    # h[16:20] header CRC32 — filled in below (zero while computing).
    h[24:28] = struct.pack("<I", 0)
    h[32:40] = struct.pack("<Q", my_lba)
    h[40:48] = struct.pack("<Q", alt_lba)
    h[48:56] = struct.pack("<Q", 34)  # first usable LBA
    h[56:64] = struct.pack("<Q", GPT_TOTAL_SECTORS - 1 - 32)  # last usable
    h[64:80] = bytes.fromhex("4b414c41424f4f542d4750542d303031")  # DISK_GUID
    h[80:88] = struct.pack("<Q", entries_lba)
    h[88:92] = struct.pack("<I", 128)  # number of entries
    h[92:96] = struct.pack("<I", 128)  # entry size
    h[96:100] = struct.pack("<I", entries_crc)
    crc = zlib.crc32(bytes(h[:92])) & 0xFFFFFFFF
    h[16:20] = struct.pack("<I", crc)
    return bytes(h)


def gpt_overlap_img() -> bytes:
    img = bytearray(GPT_TOTAL_SECTORS * GPT_SECTOR)
    # Protective MBR: 0xEE entry + 0x55AA.
    img[446 + 4] = 0xEE
    img[446 + 8:446 + 12] = struct.pack("<I", 1)
    img[446 + 12:446 + 16] = struct.pack("<I", GPT_TOTAL_SECTORS - 1)
    img[510] = 0x55
    img[511] = 0xAA
    # Two entries that overlap on LBAs 150..200 — both inside the
    # usable range 34..479, so the overlap (not a range error) is the
    # defect under test.
    entries = bytearray(128 * 128)
    entries[0:128] = _gpt_entry(ESP_GUID_LE, bytes(range(1, 17)), 34, 200, "ESP")
    entries[128:256] = _gpt_entry(
        MSDATA_GUID_LE, bytes(range(17, 33)), 150, 300, "DATA")
    entries_crc = zlib.crc32(bytes(entries)) & 0xFFFFFFFF
    last = GPT_TOTAL_SECTORS - 1
    img[1 * GPT_SECTOR:2 * GPT_SECTOR] = _gpt_header(1, last, 2, entries_crc)
    img[2 * GPT_SECTOR:34 * GPT_SECTOR] = entries
    img[(last - 32) * GPT_SECTOR:(last) * GPT_SECTOR] = entries
    img[last * GPT_SECTOR:(last + 1) * GPT_SECTOR] = _gpt_header(
        last, 1, last - 32, entries_crc)
    return bytes(img)


def zip_oversized_header() -> bytes:
    # One real stored entry ("hello.txt", 5 bytes, correct CRC) whose
    # central-directory record lies about its uncompressed size:
    # 100,000,000 bytes, above zip::MAX_ZIP_ENTRY_BYTES (64 MiB).
    # The local header stays honest (5 bytes) so the lie is visible
    # only in the central directory — the parser must refuse the
    # extraction (ZipError::TooLarge) before allocating/decoding.
    name = b"hello.txt"
    data = b"hello"
    crc = zlib.crc32(data) & 0xFFFFFFFF
    claimed = 100_000_000
    out = bytearray()
    out += struct.pack("<I", 0x04034B50)  # local file header
    out += struct.pack("<HHHHHIIIHH",
                       20, 0, 0, 0, 0, crc, len(data), len(data),
                       len(name), 0)
    out += name + data
    cd_offset = len(out)
    out += struct.pack("<I", 0x02014B50)  # central directory header
    out += struct.pack("<HHHHHHIIIHHHHHII",
                       20, 20, 0, 0, 0, 0, crc, len(data), claimed,
                       len(name), 0, 0, 0, 0, 0, 0)
    out += name
    out += struct.pack("<I", 0x06054B50)  # end of central directory
    out += struct.pack("<HHHHIIH",
                       0, 0, 1, 1, len(name) + 46, cd_offset, 0)
    return bytes(out)


FIXTURES = [
    ("windows-uefi-bios.iso", windows_iso),
    ("linux-uefi-only.iso", linux_uefi_iso),
    ("non-bootable.iso", non_bootable_iso),
    ("bad-magic.iso", lambda: bytes(64 * 1024)),
    ("truncated.iso", lambda: b"CD001"),
    ("truncated-after-pvd.iso", truncated_after_pvd_iso),
    ("no-boot-catalog.iso", no_boot_catalog_iso),
    ("gpt-overlap.img", gpt_overlap_img),
    ("zip-oversized-header.zip", zip_oversized_header),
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
