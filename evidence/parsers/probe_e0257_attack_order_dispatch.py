"""Read the E-0257 attack-order handoff from the hash-pinned classic Game.dll."""

import argparse
import hashlib
from pathlib import Path
import struct
import sys

import capstone


ROOT = Path(__file__).resolve().parents[2]
INSTALL = ROOT / "testdata/WarcraftIIIFrozenThrone"
SUMMARY = ROOT / "evidence/summaries/e0257-attack-order-dispatch.txt"
IDENTITIES = {
    "War3.exe": "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2",
    "Game.dll": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
}


class Image:
    def __init__(self, data):
        self.data = data
        pe, = struct.unpack_from("<I", data, 0x3c)
        count, = struct.unpack_from("<H", data, pe + 6)
        size, = struct.unpack_from("<H", data, pe + 20)
        base, = struct.unpack_from("<I", data, pe + 52)
        table = pe + 24 + size
        self.sections = []
        for index in range(count):
            virtual_size, rva, raw_size, offset = struct.unpack_from(
                "<4I", data, table + 40 * index + 8
            )
            self.sections.append((base + rva, min(virtual_size, raw_size), offset))

    def read(self, address, length):
        for start, size, offset in self.sections:
            if start <= address and address + length <= start + size:
                begin = offset + address - start
                return self.data[begin:begin + length]
        raise ValueError(f"VA {address:#x} + {length:#x} outside file-backed sections")

    def dword(self, address):
        return struct.unpack("<I", self.read(address, 4))[0]


SLOTS = (
    ("attack event", 0x6f9addbc, 0x0c, 0x6f47cec0),
    ("attack order family", 0x6f9addbc, 0x21c, 0x6f47b920),
    ("attack point acceptance", 0x6f9addbc, 0x25c, 0x6f481720),
    ("attack queue predicate", 0x6f9addbc, 0x268, 0x6f3fc090),
    ("attack acceptance body", 0x6f9addbc, 0x300, 0x6f478ce0),
    ("move event", 0x6fa34fd8, 0x0c, 0x6f5e02f0),
    ("order target type", 0x6fa4b1e8, 0x1c, 0x6f66acd0),
    ("order target factory", 0x6fa4b1d8, 0x00, 0x6f663240),
)

# Each row gives the first ID, byte selectors, jump entries and the expected branch starts.
DISPATCH = (
    (0xd0002, 0x6f47d13c, 0x6f47d128, {
        0xd000f: 0x6f47ceee, 0xd0010: 0x6f47cefd, 0xd0011: 0x6f47cf0c,
    }),
    (0xd0148, 0x6f47d1c8, 0x6f47d150, {
        0xd014a: 0x6f47cffc, 0xd0166: 0x6f47d026, 0xd0168: 0x6f47cf65,
        0xd0196: 0x6f47d043, 0xd01a5: 0x6f47d061, 0xd01c1: 0x6f47d08d,
    }),
    (0xd0161, 0x6f5e0704, 0x6f5e068c, {
        0xd016b: 0x6f5e0499, 0xd016e: 0x6f5e04d2, 0xd016f: 0x6f5e040c,
        0xd0170: 0x6f5e0436,
    }),
)

# Expected bytes start and end at instruction boundaries. The output disassembles each pin.
PINS = (
    ("native point gate", 0x6f1e9501, "e81a714900"),
    ("native target-order constructor and submit", 0x6f1e9546,
     "6a0057508b45106a0050e8eb5049008b4d0850e892964700"),
    ("target order allocator constructor call", 0x6f663291, "e83afefdff"),
    ("target order vtable", 0x6f643103, "c706e8b1a46f"),
    ("target order extension clear", 0x6f64312c, "c7466800000000"),
    ("target order type tag", 0x6f667390, "b87464726fc3"),
    ("target order initialization", 0x6f67e701, "e82adcfeff"),
    ("target order point initialization", 0x6f66c349, "e8a2fdffff8b4d1485c9742d"),
    ("target order null widget pair", 0x6f66c382, "c7465cffffffffc74658ffffffff"),
    ("resolve null widget pair", 0x6f669616, "8b415c83c158230183f8ff750433db"),
    ("extension gate", 0x6f667293, "8b516883ec2085d2750833c08be55dc20400"),
    ("attack main branch", 0x6f47ceef, "e85c030000"),
    ("read widget", 0x6f47d2cd, "e81ec31e00"),
    ("point branch when widget is null", 0x6f47d462, "8b45f085c00f84a6010000"),
    ("widget attack validation", 0x6f47d474, "e837bdffff85c00f858a020000"),
    ("widget move range floor", 0x6f47d4cf,
     "e81cd9fffff30f1005fc79be6f8d4d080f2f4508b8fc79be6f0f46c18bcf8b00894508"),
    ("widget mode override", 0x6f47d514,
     "85c07516ff75f08b4dece8fddbffff8bc8e8f6151f0085c07408a17894b56f894508"),
    ("widget move range floor initializer", 0x6f00b580, "ba20000000b9fc79be6fe901860400"),
    ("widget move dispatch", 0x6f47d58c, "e8ef791f00"),
    ("widget conditional notification", 0x6f47d591, "85ff750c6863010d008bcbe84f721f00"),
    ("widget attack dispatch", 0x6f47d5b2, "e8c9791f00"),
    ("point order mode and initial event", 0x6f47d613,
     "6a008bcbe8547a1f00680f000d006866010d008bcbe823761f00"),
    ("point XY", 0x6f47d645, "8b46508bce8945088b46488945e4"),
    ("point dispatch", 0x6f47d668, "686b010d00e87e731f00"),
    ("point conditional mode", 0x6f47d6ab, "f6435c04b807000000b9010000000f45c150"),
    ("point move handler args", 0x6f5e0499, "6a016a0052e89d1f0000"),
    ("extended move handler args", 0x6f5e04d2, "6a006a0152e8641f0000"),
    ("move widget handler args", 0x6f5e040c, "6a006a006a0052e8781d0000"),
    ("ordinary point movement and notifications", 0x6f5e2677,
     "6898010d006896010d008d45ec508d45f0508d8f64010000e8fcc0a5ff"),
    ("widget attack handler", 0x6f47cf66, "e8753e0000"),
    ("widget attack retained target", 0x6f480e49, "89466c8b4218894670"),
    ("widget attack selected weapon", 0x6f480ed4, "8986b8020000"),
    ("widget movement notification", 0x6f480ef5, "6896010d00"),
    ("widget alternate continuation", 0x6f480f10, "e8ebeaffff"),
    ("widget movement notification handler", 0x6f47d043, "6a01e896ebffff"),
    ("widget continuation validation", 0x6f47bc1b, "e890d5ffff"),
    ("widget attack start", 0x6f47bc70, "e8dbbdffff"),
    ("acquisition idle interval initializer", 0x6f00b456,
     "8d4dfcba02000000e82d87040050ba010000008d4df8e81f8704008bd0b9d879be6fe873760400"),
    ("acquisition retained interval initializer", 0x6f00b490, "ba01000000b9dc79be6fe9f1860400"),
    ("acquisition startup interval scale", 0x6f47bd3c,
     "8b477083c40c23476cbad879be6f83f8ffb9dc79be6f0f44caba020000008b018d4d0889450ce809a21f00"
     "508d550c8d4dfce86d6abdff"),
    ("acquisition timer initial key", 0x6f47bd78, "68c1010d00"),
    ("acquisition timer initial scheduling", 0x6f47bd87, "e87479bcff"),
    ("acquisition timer handler", 0x6f47d08d, "e82e98ffff"),
    ("acquisition target state interval", 0x6f476907, "8b4670bad879be6f23466cb9dc79be6f83f8ff6a000f44ca"),
    ("acquisition timer re-arm", 0x6f476922, "68c1010d008b018d8e94020000"),
    ("acquisition timer owner gate", 0x6f476949, "f74020000200000f8445010000"),
    ("acquisition timer suspended gate", 0x6f476956, "83be20020000000f8f38010000"),
    ("acquisition primary search", 0x6f47697c, "e86ffcffff8bd885db7525"),
    ("acquisition miss without retained handle", 0x6f476987, "3945ec75078bcee81d7b0000"),
    ("acquisition fallback search", 0x6f476995, "e856390000"),
    ("acquisition candidate preparation", 0x6f4769ac, "8bcee85d7b0000"),
    ("acquisition candidate progression", 0x6f4769ce, "e8ed020000"),
    ("acquisition range native field", 0x6f666a3c, "8b894402000089085dc20400"),
    ("acquisition range selection", 0x6f47b772,
     "8d45fc8bcf50e813f7fffff30f1045f80f2f45fc76116a006a018bcbe86d611d0085c00f4475fc8b45088930"),
    ("acquisition score record inputs", 0x6f476738,
     "f74720008000008945c48b45fc8945cc8b45f88945d08b45088975c88945d4"),
    ("acquisition callback selection", 0x6f476809,
     "8b75f8b98065476f506a118d459c85f650b85065476f0f45c150e838a81e00"),
    ("acquisition primary result guard", 0x6f47688f,
     "837d08005e751b8b45cc0b45d00f8488fdffff8b45f085c074083bd00f8479fdffff5f8bc25b"),
    ("acquisition candidate eligibility check", 0x6f476419, "33c03947380f94c05053e8981e000085c00f840f010000"),
    ("acquisition default score caller", 0x6f4764b5, "ff77348bceff773053e88d9a00008bca895508"),
    ("acquisition high and low score comparison", 0x6f4764c8,
     "837f2c0089450c745f8b77348b57303bf1776472043bd0775e3bd0754b3bf17547"),
    ("acquisition equidistance comparison and winner", 0x6f476525,
     "f30f1045fc0f2f45f8730f8b450c8947308b4508894734895f2c"),
    ("fallback spatial enumeration", 0x6f47a3b3, "e8a86c1e00"),
)


def render():
    lines = ["E-0257 R8 attack order dispatch. Static PE bytes, no process execution."]
    count = 0

    def check(label, actual, expected):
        nonlocal count
        if actual != expected:
            raise ValueError(f"{label}: got {actual!r}, expected {expected!r}")
        count += 1

    for name, expected in IDENTITIES.items():
        data = (INSTALL / name).read_bytes()
        sha = hashlib.sha256(data).hexdigest()
        check(name, sha, expected)
        lines.append(f"{name} sha256={sha}")
        if name == "Game.dll":
            image = Image(data)

    lines.extend(("", f"Capstone {capstone.__version__}", "", "Virtual slots"))
    for label, table, slot, expected in SLOTS:
        target = image.dword(table + slot)
        check(label, target, expected)
        lines.append(f"{table:#010x}+{slot:#05x} -> {target:#010x}  {label}")

    lines.extend(("", "Order and event selectors"))
    for first, selectors, jumps, expected_branches in DISPATCH:
        for order, expected in expected_branches.items():
            selector = image.read(selectors + order - first, 1)[0]
            target = image.dword(jumps + selector * 4)
            check(f"dispatch {order:#x}", target, expected)
            lines.append(f"{order:#07x} selector {selector:#04x} -> {target:#010x}")

    decoder = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    lines.extend(("", "Instruction anchors"))
    for label, address, expected in PINS:
        code = image.read(address, len(expected) // 2)
        check(label, code.hex(), expected)
        instructions = list(decoder.disasm(code, address))
        if sum(insn.size for insn in instructions) != len(code):
            raise ValueError(f"{label}: disassembly does not cover the byte range")
        lines.append(f"{label}:")
        for insn in instructions:
            lines.append(f"  {insn.address:08x}  {insn.bytes.hex():22}  {insn.mnemonic:7} {insn.op_str}".rstrip())

    lines.extend(("", f"PASS={count} FAIL=0", ""))
    return "\n".join(lines).encode("utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--write", action="store_true")
    mode.add_argument("--check", action="store_true")
    args = parser.parse_args()

    try:
        result = render()
        if args.write:
            SUMMARY.write_bytes(result)
        elif args.check:
            if SUMMARY.read_bytes() != result:
                raise ValueError(f"{SUMMARY.name} differs from the parsed bytes")
        else:
            sys.stdout.buffer.write(result)
            return 0
    except (OSError, ValueError) as error:
        print(error, file=sys.stderr)
        return 1

    print(result.splitlines()[-1].decode(), f"sha256={hashlib.sha256(result).hexdigest()}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
