#!/usr/bin/env python3
"""Statically unpack the resource carrier in the identified Gaea 2.3.1.0 build.

Uses only Python's standard library and the existing OpenSSL command. Optional
BAML-to-XAML conversion uses an explicitly supplied ilspycmd executable. Neither
operation loads a target assembly into a CLR or invokes its initializers.

Raw vendor resources and decoded XAML should remain in an ignored local folder.
Example: python scripts/inspect-gaea-resources.py .local/gaea/portable/Gaea.dll \
    .local/gaea/visual --ilspycmd .local/gaea/tools/ilspycmd --extract-xaml
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
from pathlib import Path
import struct
import subprocess


EXPECTED_SHA256 = "80d1fdfaafdcfdc764205c4914cbc7ad5f665a3ee9c48194ca494c792042a0dd"
RESOURCE_EVIDENCE = "ev_c939b8b36bafc190520ef74f38b4b1cf2687ec581ef50a93520225e9a172d85e"
VISUAL_ENTRIES = (
    "areas/grapharea.baml", "ui/themes/styles/graph/", "ui/themes/colors/dark.baml",
    "ui/themes/size.default.baml", "ui/themes/size.compact.baml",
    "ui/themes/styles/_global.baml", "ui/themes/styles/menus.baml",
    "ui/themes/styles/toolbox.baml", "ui/controls/toolbox/toolbox.baml",
    "ui/themes/generic.baml",
)


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def compressed_uint(stream: io.BytesIO) -> int:
    result = 0
    for shift in range(0, 35, 7):
        raw = stream.read(1)
        if not raw:
            raise ValueError("truncated length")
        value = raw[0]
        result |= (value & 127) << shift
        if value < 128:
            return result
    raise ValueError("oversized length")


def net_string(stream: io.BytesIO) -> str:
    count = compressed_uint(stream)
    raw = stream.read(count)
    if len(raw) != count:
        raise ValueError("truncated string")
    return raw.decode("utf-8")


def pe_parts(data: bytes) -> tuple[bytes, bytes, int]:
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    if data[pe:pe + 4] != b"PE\0\0":
        raise ValueError("not a PE image")
    optional = pe + 24
    if struct.unpack_from("<H", data, optional)[0] != 0x20B:
        raise ValueError("expected the recorded PE32+ build")
    section_count = struct.unpack_from("<H", data, pe + 6)[0]
    section_start = optional + struct.unpack_from("<H", data, pe + 20)[0]

    def file_offset(rva: int) -> int:
        for index in range(section_count):
            address = section_start + index * 40
            virtual_size, virtual_start, raw_size, raw_start = struct.unpack_from("<IIII", data, address + 8)
            if virtual_start <= rva < virtual_start + max(virtual_size, raw_size):
                return raw_start + rva - virtual_start
        raise ValueError("RVA has no section mapping")

    cli_rva = struct.unpack_from("<I", data, optional + 112 + 14 * 8)[0]
    cli = file_offset(cli_rva)
    metadata = file_offset(struct.unpack_from("<I", data, cli + 8)[0])
    resource_rva, resource_size = struct.unpack_from("<II", data, cli + 24)
    resource_start = file_offset(resource_rva)
    version_size = struct.unpack_from("<I", data, metadata + 12)[0]
    stream_start = metadata + 16 + ((version_size + 3) // 4 * 4)
    stream_count = struct.unpack_from("<H", data, stream_start + 2)[0]
    stream_start += 4
    blobs = None
    for _ in range(stream_count):
        offset, length = struct.unpack_from("<II", data, stream_start)
        end = data.index(0, stream_start + 8)
        name = data[stream_start + 8:end].decode("ascii")
        stream_start = (end + 4) // 4 * 4
        if name == "#Blob":
            blobs = data[metadata + offset:metadata + offset + length]
    if blobs is None:
        raise ValueError("missing metadata blob heap")
    # The pinned build's Assembly row records PublicKey blob handle 1.
    # Decode an ECMA-335 two-byte blob length here, not a BinaryReader length.
    first = blobs[1]
    if first & 0xC0 != 0x80:
        raise ValueError("unexpected public-key blob length encoding")
    count = ((first & 0x3F) << 8) | blobs[2]
    return blobs[3:3 + count], data[resource_start:resource_start + resource_size], resource_start


def decode_envelope(payload: bytes, public_key: bytes) -> tuple[bytes, dict]:
    header_size = struct.unpack_from("<H", payload)[0]
    iv_size = payload[2 + header_size]
    iv = payload[3 + header_size:3 + header_size + iv_size]
    header = bytes(value ^ iv[index % iv_size] for index, value in enumerate(payload[2:2 + header_size]))
    reader = io.BytesIO(header)
    descriptor = net_string(reader)
    flags, algorithm, key_location, key_size = reader.read(4)
    literal_key = reader.read(key_size)
    key = public_key[key_location + 12:key_location + 12 + key_size] if key_location >= 64 else literal_key
    if flags != 2 or algorithm != 2:
        raise ValueError("this extractor handles only the measured AES-only resource carrier")
    encoded = payload[3 + header_size + iv_size:]
    result = subprocess.run(
        ["openssl", "enc", "-d", f"-aes-{key_size * 8}-cbc", "-K", key.hex(), "-iv", iv.hex()],
        input=encoded, capture_output=True, check=True,
    ).stdout
    return result, {"descriptor": descriptor, "flags": flags, "algorithm": "AES-CBC",
                    "key_bits": key_size * 8, "decoded_sha256": digest(result),
                    "decoded_byte_length": len(result)}


def numeric_table(data: bytes) -> dict:
    """Decode this build's four numeric arrays; retain original table order."""
    position = 0
    result = {}
    formats = [("int", 0x101C8665, "i", 0x60354D01),
               ("long", 0x0FB98EC5, "q", 0x0F0F85F3),
               ("float", 0x530F5717, "f", None),
               ("double", 0x2546FCFB, "d", None)]
    for name, length_mask, fmt, value_mask in formats:
        count = struct.unpack_from("<I", data, position)[0] ^ length_mask
        position += 4
        size = struct.calcsize(fmt)
        if count > 100000 or position + count * size > len(data):
            raise ValueError("invalid numeric table length")
        values = []
        for _ in range(count):
            value = struct.unpack_from("<" + fmt, data, position)[0]
            position += size
            values.append(value ^ value_mask if value_mask is not None else value)
        result[name] = list(reversed(values))
    if position != len(data):
        raise ValueError("unparsed numeric table suffix")
    return result


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("assembly", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--ilspycmd", type=Path)
    parser.add_argument("--extract-xaml", action="store_true")
    parser.add_argument("--numeric-constants", action="store_true")
    args = parser.parse_args()
    raw = args.assembly.read_bytes()
    if digest(raw) != EXPECTED_SHA256:
        parser.error("artifact identity differs from the measured Gaea 2.3.1.0 build")
    if (args.extract_xaml or args.numeric_constants) and not args.ilspycmd:
        parser.error("resource extraction requires an explicit --ilspycmd executable")
    if args.output.exists() and any(args.output.iterdir()):
        parser.error("output must be new or empty")
    args.output.mkdir(parents=True, exist_ok=True)
    public_key, resources, resource_start = pe_parts(raw)
    resource_length = struct.unpack_from("<I", resources)[0]
    payload = resources[4:4 + resource_length]
    decoded, envelope = decode_envelope(payload, public_key)
    reader = io.BytesIO(decoded)
    name_count = struct.unpack("<I", reader.read(4))[0] ^ 0x4B324564
    names = ["".join(chr(ord(char) ^ 0xE4A) for char in net_string(reader)) for _ in range(name_count)]
    image_size = struct.unpack("<I", reader.read(4))[0] ^ 0x691B212A
    image_offset = reader.tell()
    image = reader.read(image_size)
    if len(image) != image_size or not image.startswith(b"MZ"):
        raise ValueError("resource carrier did not contain the expected PE image")
    derived = args.output / "Gaea-resource-assembly.dll"
    derived.write_bytes(image)
    manifest = {
        "format": "gaea-visual-resource-provenance-v1",
        "target_executed": False,
        "source": {"path": str(args.assembly.resolve()), "sha256": digest(raw),
                   "rea_identity_evidence": RESOURCE_EVIDENCE},
        "resource": {"name": "pxrO", "file_offset": resource_start + 4,
                     "byte_length": len(payload), "sha256": digest(payload)},
        "envelope": envelope,
        "derived_image": {"path": str(derived.resolve()), "byte_length": len(image),
                          "sha256": digest(image), "offset_in_decoded_carrier": image_offset},
        "resource_names": names,
    }
    if args.ilspycmd:
        tool = str(args.ilspycmd.resolve())
        command = [tool, "--disable-updatecheck", "--list-resources", str(derived.resolve())]
        catalog = subprocess.run(command, capture_output=True, text=True, check=True).stdout.splitlines()
        manifest["catalog"] = catalog
        manifest["ilspy_version"] = subprocess.run([tool, "--version"], capture_output=True, text=True, check=True).stdout.strip()
        if args.numeric_constants:
            subprocess.run([tool, "--disable-updatecheck", "--resource", "UqUS", "-o", str(args.output.resolve()),
                            str(derived.resolve())], capture_output=True, text=True, check=True)
            encoded_numbers = (args.output / "UqUS").read_bytes()
            decoded_numbers, number_envelope = decode_envelope(encoded_numbers, public_key)
            numbers = numeric_table(decoded_numbers)
            (args.output / "numeric-constants.json").write_text(json.dumps(numbers, indent=2) + "\n")
            manifest["numeric_constants"] = {"resource_name": "UqUS", "source_sha256": digest(encoded_numbers),
                                              "envelope": number_envelope,
                                              "counts": {key: len(value) for key, value in numbers.items()}}
        if args.extract_xaml:
            extracted = []
            for entry in catalog:
                if not entry.endswith(".baml") or not any(marker in entry for marker in VISUAL_ENTRIES):
                    continue
                directory = args.output / "xaml" / Path(entry).parent
                directory.mkdir(parents=True, exist_ok=True)
                subprocess.run([tool, "--disable-updatecheck", "--resource", entry, "-o", str(directory.resolve()),
                                "-r", str(args.assembly.resolve().parent), str(derived.resolve())],
                               capture_output=True, text=True, check=True)
                path = directory / (Path(entry).stem + ".xaml")
                data = path.read_bytes()
                extracted.append({"entry": entry, "path": str(path.resolve()), "sha256": digest(data), "byte_length": len(data)})
            manifest["decoded_xaml"] = extracted
    (args.output / "resource-provenance.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(json.dumps({"output": str(args.output), "resource_names": names,
                      "derived_sha256": digest(image), "decoded_xaml_files": len(manifest.get("decoded_xaml", []))}))


if __name__ == "__main__":
    main()
