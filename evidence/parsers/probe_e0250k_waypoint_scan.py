"""E-0250 航点扫描静态取证 v1。只读 Game.dll，不执行其中的指令。"""

import argparse
from pathlib import Path
import struct
import sys

import capstone

# python -I 不把脚本目录放入 sys.path。
sys.path.insert(0, str(Path(__file__).resolve().parent))
from probe_e0250e_cells import Img


GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# 半开区间。四个方向分派体止于表前，表项单独解码。
BODIES = (
    (0x6F0F5CC0, 0x6F0F5D66),
    (0x6F0F5F20, 0x6F0F6093),
    (0x6F0F6260, 0x6F0F63E1),
    (0x6F0F65C0, 0x6F0F6761),
    (0x6F0F5390, 0x6F0F53CE),
    (0x6F0F5420, 0x6F0F545B),
    (0x6F0F5590, 0x6F0F55CB),
    (0x6F0F4830, 0x6F0F4860),
    (0x6F0F4CB0, 0x6F0F4D3A),
    (0x6F053660, 0x6F053A02),
    (0x6F112890, 0x6F112A44),
    (0x6F1125B0, 0x6F1125DC),
    (0x6F1137C0, 0x6F11386F),
    (0x6F1139E0, 0x6F113A43),
    (0x6F114090, 0x6F1140C3),
    (0x6F114340, 0x6F114424),
    (0x6F1147C0, 0x6F114807),
    (0x6F114840, 0x6F114851),
    (0x6F1149D0, 0x6F114A4F),
    (0x6F114AB0, 0x6F114BF1),
    (0x6F114CE0, 0x6F114D3C),
    (0x6F114F30, 0x6F114F4F),
    (0x6F114FC0, 0x6F114FE1),
    (0x6F115120, 0x6F1151A2),
    (0x6F11D7B0, 0x6F11D7BB),
)

TABLES = (
    (0x6F112A44, 4),
    (0x6F0F5D68, 5),
    (0x6F0F6094, 12),
    (0x6F0F63E4, 12),
    (0x6F0F6764, 12),
)

BRANCH_SITES = {
    0x6F1137ED: ("comiss", "xmm0, dword ptr [ebp - 4]"),
    0x6F1137F1: ("jae", "0x6f113803"),
    0x6F1143AE: ("add", "eax, -8"),
    0x6F1143FA: ("je", "0x6f114407"),
    0x6F112A23: ("cmp", "dword ptr [edi + 0x1c], eax"),
    0x6F112A26: ("sete", "al"),
    0x6F114B2C: ("je", "0x6f114bc7"),
    0x6F114BA9: ("jae", "0x6f114bdd"),
    0x6F114BC2: ("call", "0x6f1147c0"),
    0x6F114BE3: ("call", "0x6f1147c0"),
}


def read_at(img, address, size):
    offset = img.va2off(address)
    last = img.va2off(address + size - 1)
    if offset is None or last != offset + size - 1:
        raise ValueError(f"0x{address:08x} does not map to {size} file bytes")
    return img.data[offset:offset + size]


def report(img):
    if img.sha256 != GAME_SHA256:
        raise ValueError(f"unexpected Game.dll SHA-256: {img.sha256}")
    lines = [
        f"probe_e0250k_waypoint_scan v1; Capstone {capstone.__version__}",
        f"Game.dll SHA-256 {img.sha256}",
    ]
    instructions = {}
    for start, end in BODIES:
        body = list(img.md.disasm(read_at(img, start, end - start), start))
        if not body or body[-1].address + body[-1].size != end:
            raise ValueError(f"incomplete decode of 0x{start:08x}..0x{end:08x}")
        lines.extend(("", f"[0x{start:08x}, 0x{end:08x}) {len(body)} instructions"))
        for ins in body:
            instructions[ins.address] = (ins.mnemonic, ins.op_str)
            lines.append(f"0x{ins.address:08x}: {ins.mnemonic:8s} {ins.op_str}".rstrip())

    for address, expected in BRANCH_SITES.items():
        if instructions.get(address) != expected:
            raise ValueError(f"unexpected instruction at 0x{address:08x}")

    lines.extend(("", "Jump tables"))
    for address, count in TABLES:
        entries = struct.unpack(f"<{count}I", read_at(img, address, count * 4))
        if any(target not in instructions for target in entries):
            raise ValueError(f"table 0x{address:08x} targets an undecoded instruction")
        lines.append(f"0x{address:08x}: " + " ".join(f"0x{target:08x}" for target in entries))
    slots = read_at(img, 0x6F0F5D7C, 10)
    if max(slots) >= 5:
        raise ValueError("invalid tier-zero jump-table index")
    lines.append("0x6f0f5d7c: " + " ".join(map(str, slots)))

    lines.extend(("", "File-backed constants"))
    for address in (0x6FB593E8, 0x6FB593F0, 0x6FB59418):
        raw = read_at(img, address, 4)
        bits = int.from_bytes(raw, "little")
        value, = struct.unpack("<f", raw)
        lines.append(f"0x{address:08x}: 0x{bits:08x} ({value:.9g})")
    intervals = struct.unpack("<2I", read_at(img, 0x6F9612EC, 8))
    lines.append(f"0x6f9612ec: frame intervals {intervals}")
    return ("\n".join(lines) + "\n").encode("utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("dll", type=Path)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--write", type=Path)
    mode.add_argument("--check", type=Path)
    args = parser.parse_args()
    result = report(Img(args.dll))
    if args.write:
        args.write.write_bytes(result)
    elif args.check.read_bytes() != result:
        parser.exit(1, "waypoint scan evidence differs from regenerated output\n")
    print(f"{len(BODIES)} bodies, {len(TABLES)} jump tables, {len(BRANCH_SITES)} branch sites verified")


if __name__ == "__main__":
    main()
