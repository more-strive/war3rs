# probe_e0303_texs_wrap.py — MDX TEXS.flags -> GL wrap 旗标映射零桥探针
# 核验：
#   1. Game.dll sha256 校验（e04d1716...）
#   2. FUN_6f13c250（CModel TEXS 装载器 0x6f13ccee 调用）：
#      - test byte ptr [ecx + 0x108], 1 -> or dword ptr [edx], 4 (WrapWidth -> S/U REPEAT)
#      - test byte ptr [ecx + 0x108], 2 -> or dword ptr [edx], 8 (WrapHeight -> T/V REPEAT)
#   3. 0x6f13e375..0x6f13e3c6 次级 TEXS 装载站同式 ((flags&1) | ((flags>>1)&1)<<1) << 2
#   4. TopLeftPanel-Expansion.mdx（War3x.mpq）GEOS[6]：x=[0.0020,0.1192], y=[-0.0040,0.0855],
#      u=[0,1], v=[0,1], mat=6 -> TEXS[3] Textures\GlueScreen-Panel-GearRail.blp (flags=0x0)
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
WAR3X_MPQ = REPO / "testdata" / "WarcraftIIIFrozenThrone" / "War3x.mpq"
EXPECT_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

checks = 0


def check(cond, msg):
    global checks
    if not cond:
        raise AssertionError(f"FAIL: {msg}")
    checks += 1
    print(f"PASS [{checks:02d}] {msg}")


def main():
    data = GAME_DLL.read_bytes()
    sha = hashlib.sha256(data).hexdigest()
    check(sha == EXPECT_GAME_SHA, f"Game.dll sha256={sha}")
    pe_off = struct.unpack_from("<I", data, 0x3C)[0]
    opt_sz = struct.unpack_from("<H", data, pe_off + 20)[0]
    image_base = struct.unpack_from("<I", data, pe_off + 24 + 28)[0]
    vsz, vaddr, rsz, rptr = struct.unpack_from("<IIII", data, pe_off + 24 + opt_sz + 8)
    t_va = image_base + vaddr

    def va2off(va):
        return rptr + (va - t_va)

    md = Cs(CS_ARCH_X86, CS_MODE_32)

    def insn(va):
        return next(md.disasm(data[va2off(va) : va2off(va) + 16], va))

    # 1. FUN_6f13c250
    i1 = insn(0x6F13C250)
    i2 = insn(0x6F13C259)
    i3 = insn(0x6F13C25C)
    i4 = insn(0x6F13C265)
    check(i1.mnemonic == "test" and "ecx + 0x108" in i1.op_str and i1.op_str.endswith(", 1"), f"0x6f13c250: {i1.mnemonic} {i1.op_str}")
    check(i2.mnemonic == "or" and "edx" in i2.op_str and i2.op_str.endswith(", 4"), f"0x6f13c259: {i2.mnemonic} {i2.op_str}")
    check(i3.mnemonic == "test" and "ecx + 0x108" in i3.op_str and i3.op_str.endswith(", 2"), f"0x6f13c25c: {i3.mnemonic} {i3.op_str}")
    check(i4.mnemonic == "or" and "edx" in i4.op_str and i4.op_str.endswith(", 8"), f"0x6f13c265: {i4.mnemonic} {i4.op_str}")

    # 2. Secondary TEXS loader 0x6f13e392..0x6f13e3b5
    check("0x108" in insn(0x6F13E392).op_str, "0x6f13e392 reads TEXS+0x108")
    check(insn(0x6F13E3A0).mnemonic == "shr" and "1" in insn(0x6F13E3A0).op_str, "0x6f13e3a0 shifts bit1 WrapHeight")
    check(insn(0x6F13E3B2).mnemonic == "shl" and "2" in insn(0x6F13E3B2).op_str, "0x6f13e3b2 shifts (WrapH<<1|WrapW)<<2 -> bits 2,3")

    # 3. TopLeftPanel-Expansion.mdx asset verification
    arc = Mpq(str(WAR3X_MPQ))
    d = arc.read(r"UI\Glues\SpriteLayers\Expansion\TopLeftPanel-Expansion.mdx")
    texs = []
    mtls6_tid = None
    geos6_mat = None
    pos = 4
    while pos + 8 <= len(d):
        tag = d[pos : pos + 4]
        sz = struct.unpack_from("<I", d, pos + 4)[0]
        body = d[pos + 8 : pos + 8 + sz]
        if tag == b"TEXS":
            for i in range(sz // 268):
                o = i * 268
                fn = body[o + 4 : o + 264].split(b"\0")[0].decode("ascii", "replace")
                flags = struct.unpack_from("<I", body, o + 264)[0]
                texs.append((fn, flags))
        elif tag == b"MTLS":
            mp = 0
            mi = 0
            while mp < len(body):
                msz = struct.unpack_from("<I", body, mp)[0]
                mb = body[mp + 4 : mp + msz]
                if mi == 6:
                    lo = mb.index(b"LAYS")
                    _, _, tid = struct.unpack_from("<III", mb, lo + 12)
                    mtls6_tid = tid
                mi += 1
                mp += msz
        elif tag == b"GEOS":
            gp = 0
            gi = 0
            while gp < len(body):
                gsz = struct.unpack_from("<I", body, gp)[0]
                gb = body[gp + 4 : gp + gsz]
                if gi == 6:
                    p2 = 0
                    while p2 + 8 <= len(gb):
                        t2 = gb[p2 : p2 + 4]
                        cnt = struct.unpack_from("<I", gb, p2 + 4)[0]
                        if t2 in (b"VRTX", b"NRMS"):
                            p2 += 8 + cnt * 12
                        elif t2 in (b"PTYP", b"PCNT", b"MTGC"):
                            p2 += 8 + cnt * 4
                        elif t2 == b"PVTX":
                            p2 += 8 + cnt * 2
                        elif t2 == b"GNDX":
                            p2 += 8 + cnt
                        elif t2 == b"MATS":
                            geos6_mat = struct.unpack_from("<I", gb, p2 + 8 + cnt * 4)[0]
                            break
                        else:
                            break
                gi += 1
                gp += gsz
        pos += 8 + sz

    check(geos6_mat == 6, f"TopLeftPanel GEOS[6] material_id={geos6_mat}")
    check(mtls6_tid == 3, f"TopLeftPanel MTLS[6] layer0 texture_id={mtls6_tid}")
    check(
        texs[3][0] == r"Textures\GlueScreen-Panel-GearRail.blp" and texs[3][1] == 0,
        f"TEXS[3]={texs[3]} (flags=0 -> CLAMP_U/CLAMP_V)",
    )
    check(texs[1][0] == texs[2][0] and texs[1][1] == 0 and texs[2][1] == 3, "TEXS[1](flags=0) and TEXS[2](flags=3) share Rail path with distinct wrap flags")
    print(f"ALL-PASS checks={checks}")


if __name__ == "__main__":
    main()
