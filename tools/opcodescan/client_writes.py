#!/usr/bin/env python3
"""Looks every client zone opcode up in the game's executable as the game writes it, after a patch.

    python3 tools/opcodescan/client_writes.py <ffxiv_dx11.exe> resources/data/opcodes.yml resources/data/fork_opcodes.yml

The client builds most packets it sends with `mov dword [rsp+x], <opcode>` and, a few instructions on,
`mov qword [rsp+x+8], <size + 16>` (the size with the IPC header; by rbp in some functions). So an opcode in the files that the executable
writes only with another size is another packet's number, and its own packet is somewhere else: on 7.58h1
(2026.11.25) that was four of upstream's (UpdatePositionHandlerInstance, ApplyFieldMarkerPreset, EventYieldHandler16
and 32), and a fifth, CreateLocalLinkshellRequest, was written nowhere though 2026.11.03 wrote it
(docs/src/fork/opcodes.md, "Finding them on 7.58h1"). The fingerprints find most of these too, but only for
packets they could match; this needs nothing but the executable and the two files.

Prints the packets written with another size (wrong, or their size is), then the ones written nowhere this way (built
differently, or unknown: PingSync and five others on 7.58h1). Exits 1 when any is written with another size.
With `--near <opcode>` it lists the opcode writes around that one's, in order, for lining a function up against the
same function in another version's executable. Nothing of the game is kept or printed but numbers.
"""
import re
import struct
import sys

import yaml


# The opcode's write and, after it, the size's: on the stack by rsp (8-bit offset) or by rbp (8- or 32-bit offset).
FORMS = (
    (rb"\xc7\x44\x24(.)(..)\x00\x00", rb"\x48\xc7\x44\x24", 1),
    (rb"\xc7\x45(.)(..)\x00\x00", rb"\x48\xc7\x45", 1),
    (rb"\xc7\x85(....)(..)\x00\x00", rb"\x48\xc7\x85", 4),
)


def writes(data: bytes) -> dict[int, list[tuple[int, int]]]:
    """{opcode: [(file offset, data size)]} for every opcode-then-size write."""
    found: dict[int, list[tuple[int, int]]] = {}
    for opcode_write, size_write, width in FORMS:
        for match in re.finditer(opcode_write, data, re.S):
            opcode = struct.unpack("<H", match.group(2))[0]
            if not 100 <= opcode < 1000:
                continue
            if width == 1:
                slot = bytes([(match.group(1)[0] + 8) & 0xFF])
            else:
                slot = struct.pack("<i", struct.unpack("<i", match.group(1))[0] + 8)
            start = match.start()
            size = re.search(size_write + re.escape(slot) + rb"(....)", data[start + 7 : start + 64], re.S)
            if not size:
                continue
            size = struct.unpack("<I", size.group(1))[0]
            if 16 < size < 0x2000 and size % 8 == 0:
                found.setdefault(opcode, []).append((start, size - 16))
    return found


def client_opcodes(upstream: dict, fork: dict) -> dict[str, tuple[int, int]]:
    """{name: (opcode, size)}: upstream's client zone packets with the fork's corrections, and the fork's own."""
    packets = {entry["name"]: (entry["opcode"], entry["size"]) for entry in upstream["ClientZoneIpcType"]}
    for entry in fork.get("ClientZoneIpcType", []):
        if entry.get("opcode") is None:
            continue
        if "corrects" in entry:
            if packets.get(entry["name"], (None,))[0] == entry["corrects"]:
                packets[entry["name"]] = (entry["opcode"], entry["size"])
        else:
            packets[entry["name"]] = (entry["opcode"], entry["size"])
    return packets


# Packets the client writes longer than upstream's size for them, on 2026.11.03 and 2026.11.25 alike (so the opcode
# is theirs and upstream's size is short): reported, but not an error.
LONGER_THAN_UPSTREAM_SAYS = {
    "CreateLocalLinkshellRequest": 48,
    "CrossRealmListingsRequest1": 80,
    "CrossRealmListingsRequest2": 64,
}


def padded(size: int) -> int:
    return (size + 7) // 8 * 8


def main() -> int:
    args = [arg for arg in sys.argv[1:] if not arg.startswith("--")]
    if len(args) < 3:
        print(__doc__)
        return 2
    data = open(args[0], "rb").read()
    found = writes(data)
    if "--near" in sys.argv:
        opcode = int(sys.argv[sys.argv.index("--near") + 1])
        sites = sorted((offset, op, size) for op, places in found.items() for offset, size in places)
        for place, _ in found.get(opcode, []):
            for offset, op, size in sites:
                if abs(offset - place) < 0x1000:
                    print(f"0x{offset:x} {op} ({size} bytes)")
        return 0
    packets = client_opcodes(yaml.safe_load(open(args[1])), yaml.safe_load(open(args[2])))
    other, longer, nowhere = [], [], []
    for name, (opcode, size) in sorted(packets.items()):
        sizes = sorted({written for _, written in found.get(opcode, [])})
        if not sizes:
            nowhere.append((name, opcode, size))
        elif padded(size) not in sizes:
            known = [LONGER_THAN_UPSTREAM_SAYS[name]] == sizes if name in LONGER_THAN_UPSTREAM_SAYS else False
            (longer if known else other).append((name, opcode, size, sizes))
    written = len(packets) - len(other) - len(longer) - len(nowhere)
    print(f"{len(packets)} client packets: {written} written with their size")
    for name, opcode, size, sizes in longer:
        print(f"  {name}: {opcode} is written with {sizes[0]} bytes (the files say {size}; known, as on 11.03)")
    for name, opcode, size, sizes in other:
        print(f"  {name}: {opcode} is written with {sizes} bytes, not {size}")
    print(f"{len(nowhere)} written nowhere this way:")
    for name, opcode, size in nowhere:
        print(f"  {name}: {opcode} ({size} bytes)")
    return 1 if other else 0


if __name__ == "__main__":
    sys.exit(main())
