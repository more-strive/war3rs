# probe_e0223_backdrop_uv_errata.py — E-0223 边框九宫 UV 轴序／片元映射／CornerSize 独立字段零桥勘误探针
# 目标：
#   1. Game.dll sha256 校验（e04d1716...）
#   2. CBackdropFrame 构造 (0x6f0a4700): +0x1b8=0.025f(CornerSize 默认), +0x1bc=0.0f(BackgroundSize 默认)
#   3. CBackdropFrame::SetupFromFDF (0x6f0932b0):
#      - +0x110 bit1 -> +0x1b8 (BackdropCornerSize)
#      - +0x110 bit2 -> +0x1bc (BackdropBackgroundSize)
#      - +0x124..+0x130 -> +0x1d4/+0x1c8/+0x1cc/+0x1d0 (Insets: Right/Top/Bottom/Left)
#      - +0x188 -> +0x1c0 (HalfSides), +0x190 -> +0x1c4 (Mirrored)
#   4. CornerFlags 表 0x6f959db0 (8 项 x 8B): UL=0x10/UR=0x20/BL=0x40/BR=0x80/T=0x04/B=0x08/L=0x01/R=0x02
#   5. FUN_6f0a4cd0 (CBackdropFrame 槽57) 全 9 片位门与 EdgeFile/SplitFile 四角 UV 常量核验
#   6. war3.mpq StandardButtonBackdropTemplate 字面 + GlueScreen-Button1-BackdropBorder.blp (256x32) 8 横排条带核验
import hashlib
import os
import pathlib
import struct
import sys
from capstone import CS_ARCH_X86, CS_MODE_32, Cs

REPO = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "evidence" / "parsers"))
from probe_e0042_uidref import Mpq

GAME_DLL = REPO / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
WAR3_MPQ = REPO / "testdata" / "WarcraftIIIFrozenThrone" / "war3.mpq"
EXPECT_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

checks = 0


def check(cond, msg):
    global checks
    if not cond:
        raise AssertionError(f"FAIL: {msg}")
    checks += 1
    print(f"PASS [{checks:02d}] {msg}")


def parse_pe(data):
    pe_off = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe_off + 6)[0]
    opt_sz = struct.unpack_from("<H", data, pe_off + 20)[0]
    image_base = struct.unpack_from("<I", data, pe_off + 24 + 28)[0]
    sec_off = pe_off + 24 + opt_sz
    secs = []
    for i in range(nsec):
        o = sec_off + i * 40
        vsz, vaddr, rsz, rptr = struct.unpack_from("<IIII", data, o + 8)
        secs.append((image_base + vaddr, vsz, rptr, rsz))

    def va2off(va):
        for v, vsz, rptr, rsz in secs:
            if v <= va < v + rsz:
                return rptr + (va - v)
        raise ValueError(f"VA out of raw sections: 0x{va:08x}")

    return va2off


def main():
    data = GAME_DLL.read_bytes()
    sha = hashlib.sha256(data).hexdigest()
    check(sha == EXPECT_GAME_SHA, f"Game.dll sha256={sha}")
    va2off = parse_pe(data)
    md = Cs(CS_ARCH_X86, CS_MODE_32)

    def insn_at(va):
        o = va2off(va)
        return next(md.disasm(data[o : o + 16], va))

    def f32_at(va):
        return struct.unpack_from("<f", data, va2off(va))[0]

    def cstr_at(va):
        o = va2off(va)
        return data[o : data.index(b"\0", o)].decode("ascii")

    # 1. CBackdropFrame ctor defaults (0x6f0a4726 / 0x6f0a4730)
    i_cs = insn_at(0x6F0A4726)
    i_bs = insn_at(0x6F0A4730)
    check(
        i_cs.mnemonic == "mov" and "esi + 0x1b8" in i_cs.op_str and "0x3ccccccd" in i_cs.op_str,
        f"ctor +0x1b8 default = 0.025f (0x3ccccccd): {i_cs.mnemonic} {i_cs.op_str}",
    )
    check(
        i_bs.mnemonic == "mov" and "esi + 0x1bc" in i_bs.op_str and i_bs.op_str.endswith(", 0"),
        f"ctor +0x1bc default = 0.0f: {i_bs.mnemonic} {i_bs.op_str}",
    )

    # 2. SetupFromFDF (0x6f0932b0): Insets, HalfSides, Mirrored, CornerSize, BackgroundSize
    setup_checks = [
        (0x6F0935EC, "ebx + 0x1d0", "eax", "insets[3] (+0x130) -> +0x1d0 (Left)"),
        (0x6F0935F2, "ebx + 0x1d4", "xmm0", "insets[0] (+0x124) -> +0x1d4 (Right)"),
        (0x6F0935FA, "ebx + 0x1c8", "xmm1", "insets[1] (+0x128) -> +0x1c8 (Top)"),
        (0x6F093602, "ebx + 0x1cc", "xmm2", "insets[2] (+0x12c) -> +0x1cc (Bottom)"),
        (0x6F09361A, "ebx + 0x1c0", "eax", "HalfSides (+0x188) -> +0x1c0"),
        (0x6F093626, "ebx + 0x1c4", "eax", "Mirrored (+0x190) -> +0x1c4"),
        (0x6F093636, "edi + 0x110", "1", "BackdropSize mask bit1 (CornerSize)"),
        (0x6F093645, "ebx + 0x1b8", "eax", "CornerSize (+0x11c) -> +0x1b8"),
        (0x6F093655, "edi + 0x110", "2", "BackdropSize mask bit2 (BackgroundSize)"),
        (0x6F093664, "ebx + 0x1bc", "eax", "BackgroundSize (+0x120) -> +0x1bc"),
    ]
    for va, dst_tok, src_tok, desc in setup_checks:
        ins = insn_at(va)
        check(
            dst_tok in ins.op_str and src_tok in ins.op_str,
            f"SetupFromFDF 0x{va:08x} {desc}: {ins.mnemonic} {ins.op_str}",
        )

    # 3. CornerFlags table 0x6f959db0 (8 entries x 8B)
    expect_flags = [
        ("UL", 0x10),
        ("UR", 0x20),
        ("BL", 0x40),
        ("BR", 0x80),
        ("T", 0x04),
        ("B", 0x08),
        ("L", 0x01),
        ("R", 0x02),
    ]
    for idx, (ename, ebit) in enumerate(expect_flags):
        ptr, bit = struct.unpack_from("<II", data, va2off(0x6F959DB0 + idx * 8))
        name = cstr_at(ptr)
        check(
            name == ename and bit == ebit,
            f"CornerFlags[{idx}] @0x{0x6F959DB0 + idx * 8:08x}: {name!r} -> 0x{bit:02x}",
        )

    # 4. FUN_6f0a4cd0 bit gates & UV band constants
    gates = [
        (0x6F0A50BF, "0x10", "UL corner"),
        (0x6F0A52D5, "0x20", "UR corner"),
        (0x6F0A54ED, "0x40", "BL corner"),
        (0x6F0A5715, "0x80", "BR corner"),
        (0x6F0A593D, "1", "L edge"),
        (0x6F0A5B21, "2", "R edge"),
        (0x6F0A5D10, "4", "T edge"),
        (0x6F0A5F73, "8", "B edge"),
    ]
    for va, bit_s, label in gates:
        ins = insn_at(va)
        check(
            ins.mnemonic == "test" and "edi + 0x1b0" in ins.op_str and ins.op_str.endswith(f", {bit_s}"),
            f"FUN_6f0a4cd0 gate 0x{va:08x} {label}: {ins.mnemonic} {ins.op_str}",
        )

    # Check CornerSize fallback & border repeat divisor (+0x1b8) and 0.95 factor
    check("edi + 0x1bc" in insn_at(0x6F0A4DDB).op_str, "bg tile reads +0x1bc (BackgroundSize)")
    check("edi + 0x1b8" in insn_at(0x6F0A4DF9).op_str, "bg tile falls back to +0x1b8 when 0")
    check("edi + 0x1b8" in insn_at(0x6F0A4E2E).op_str, "border repeat M_x/M_y divides by +0x1b8 (CornerSize)")
    check(abs(f32_at(0x6F95AD94) - 0.95) < 1e-6, f"L/R inset factor @0x6f95ad94 = {f32_at(0x6F95AD94)}")
    check(abs(f32_at(0x6F95AD90) - 0.125) < 1e-7, f"strip width @0x6f95ad90 = {f32_at(0x6F95AD90)}")
    check(abs(f32_at(0x6F9517A0) - 0.25) < 1e-7, f"R strip hi @0x6f9517a0 = {f32_at(0x6F9517A0)}")

    # Check T edge (bit 4) rotated UVs: v0=(0.375,M_x), v1=(0.375,0), v2=(0.25,0), v3=(0.25,M_x)
    check("0x3ec00000" in insn_at(0x6F0A5D32).op_str, "T edge v0.u = 0.375 (0x3ec00000)")
    check("0x3ec00000" in insn_at(0x6F0A5D56).op_str, "T edge v1.u = 0.375 (0x3ec00000)")
    check("0x3e800000" in insn_at(0x6F0A5D7C).op_str, "T edge v2.u = 0.250 (0x3e800000)")
    check("0x3e800000" in insn_at(0x6F0A5D9F).op_str, "T edge v3.u = 0.250 (0x3e800000)")

    # Check B edge (bit 8) rotated UVs: v0=(0.500,M_x), v1=(0.500,0), v2=(0.375,0), v3=(0.375,M_x)
    check("0x3f000000" in insn_at(0x6F0A5F95).op_str, "B edge v0.u = 0.500 (0x3f000000)")
    check("0x3f000000" in insn_at(0x6F0A5FB9).op_str, "B edge v1.u = 0.500 (0x3f000000)")
    check("0x3ec00000" in insn_at(0x6F0A5FDF).op_str, "B edge v2.u = 0.375 (0x3ec00000)")
    check("0x3ec00000" in insn_at(0x6F0A6002).op_str, "B edge v3.u = 0.375 (0x3ec00000)")

    # Check 4 corners u-bands: UL=[0.5,0.625], UR=[0.625,0.75], BL=[0.75,0.875], BR=[0.875,1.0]
    check("0x3f000000" in insn_at(0x6F0A50E0).op_str and "0x3f200000" in insn_at(0x6F0A5106).op_str, "UL u=[0.5,0.625]")
    check("0x3f200000" in insn_at(0x6F0A52EB).op_str and "0x3f400000" in insn_at(0x6F0A5311).op_str, "UR u=[0.625,0.75]")
    check("0x3f400000" in insn_at(0x6F0A550D).op_str and "0x3f600000" in insn_at(0x6F0A5529).op_str, "BL u=[0.75,0.875]")
    check("0x3f600000" in insn_at(0x6F0A5735).op_str and "0x3f800000" in insn_at(0x6F0A5751).op_str, "BR u=[0.875,1.0]")

    # 5. war3.mpq asset verification
    arc = Mpq(str(WAR3_MPQ))
    st = arc.read(r"UI\FrameDef\Glue\StandardTemplates.fdf").decode("utf-8", errors="replace")
    i0 = st.index('Frame "BACKDROP" "StandardButtonBackdropTemplate"')
    blk = st[i0 : st.index("}", i0) + 1]
    check("BackdropCornerSize  0.016" in blk, "StandardButtonBackdropTemplate CornerSize=0.016")
    check("BackdropBackgroundSize  0.032" in blk, "StandardButtonBackdropTemplate BackgroundSize=0.032")

    blp = arc.read(r"UI\Widgets\Glues\GlueScreen-Button1-BackdropBorder.blp")
    magic, comp, flags, w, h, ptype, psub = struct.unpack_from("<4sIIIIII", blp, 0)
    check(magic == b"BLP1" and w == 256 and h == 32, f"BackdropBorder.blp dims={w}x{h} (8 horizontal 32x32 strips)")
    mip_offs = struct.unpack_from("<16I", blp, 28)
    mip_lens = struct.unpack_from("<16I", blp, 28 + 64)
    off0, len0 = mip_offs[0], mip_lens[0]
    alphas = blp[off0 + w * h : off0 + len0]
    # Corner strips 4..7 have rounded alpha=0 cutouts in UL/UR/BL/BR corners respectively
    def corner_alpha(strip, cx, cy):
        return alphas[cy * w + strip * 32 + cx]

    check(corner_alpha(4, 0, 0) == 0 and corner_alpha(4, 31, 31) == 255, "strip[4] is UL (transparent TL corner)")
    check(corner_alpha(5, 31, 0) == 0 and corner_alpha(5, 0, 31) == 255, "strip[5] is UR (transparent TR corner)")
    check(corner_alpha(6, 0, 31) == 0 and corner_alpha(6, 31, 0) == 255, "strip[6] is BL (transparent BL corner)")
    check(corner_alpha(7, 31, 31) == 0 and corner_alpha(7, 0, 0) == 255, "strip[7] is BR (transparent BR corner)")

    print(f"ALL-PASS checks={checks}")


if __name__ == "__main__":
    main()
