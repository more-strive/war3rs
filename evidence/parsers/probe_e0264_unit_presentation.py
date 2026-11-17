#!/usr/bin/env python
"""E-0264 单位呈现链（选圈/血条/队色/影子/尸体腐化）零桥字节锚探针。

锚源=13 份共享热桥 raw（evidence/raw/out-20261117*e0264-*.json）+ 本地 PE 直读 +
E-0130 生效覆盖序清单语料面。python -I 双跑同哈希（stdout sha256 一致）。
零行为代码；全部断言来自 raw 已录事实。
"""
import hashlib
import re
import struct
import sys

DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EFFECTIVE = "evidence/summaries/e0130-mpq-effective.txt"
DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
BASE = 0x6F000000
SECS = [(".text", 0x1000, 0x94CE9A, 0x400), (".rdata", 0x94E000, 0x20A400, 0x94D400),
        (".data", 0xB59000, 0x5F000, 0xB57800)]

PASS = 0
FAIL = []

def check(name, cond, detail=""):
    global PASS
    if cond:
        PASS += 1
    else:
        FAIL.append(f"{name}: {detail}")

def va2off(va):
    rva = va - BASE
    for _n, sva, vsz, roff in SECS:
        if sva <= rva < sva + vsz:
            return roff + (rva - sva)
    return None

def dwords(buf, va, n):
    return list(struct.unpack_from("<%dI" % n, buf, va2off(va)))

def main():
    data = open(DLL, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    check("dll-sha256", sha == DLL_SHA256, sha)

    # ---- A. CUnit vtable（0x6fa4a704，E-0247 增补钉值）呈现域槽 ----
    vt = 0x6FA4A704
    got = dwords(data, vt + 0x80, 24)  # +0x80..+0x11c
    want = {
        0x80: 0x6F67C4D0, 0x84: 0x6F66ABB0, 0x88: 0x6F653150, 0x8C: 0x6F67BB90,
        0x90: 0x6F675E90, 0x94: 0x6F635780, 0x98: 0x6F6356E0, 0x9C: 0x6F634EF0,
        0xA0: 0x6F67A8C0, 0xA4: 0x6F6360B0, 0xA8: 0x6F471940, 0xAC: 0x6F672C20,
        0xB0: 0x6F6803F0, 0xB4: 0x6F67FF40, 0xB8: 0x6F668DA0, 0xBC: 0x6F668660,
        0xC0: 0x6F67C080, 0xC4: 0x6F67BBD0, 0xC8: 0x6F67B550, 0xCC: 0x6F67B020,
        0xD0: 0x6F633E60, 0xD4: 0x6F666F20, 0xD8: 0x6F635DE0,
    }
    for off, val in want.items():
        check(f"vt+{off:#x}", got[(off - 0x80) // 4] == val,
              f"got {got[(off - 0x80) // 4]:#x} want {val:#x}")
    tail = dwords(data, vt + 0xF8, 6)  # +0xf8..+0x10c
    check("vt+0xfc", tail[1] == 0x6F6516E0, hex(tail[1]))
    check("vt+0x108", tail[4] == 0x6F67A1D0, hex(tail[4]))
    check("vt+0x10c", tail[5] == 0x6F666B70, hex(tail[5]))

    # ---- B. unitshadows 偏好施加体 FUN_6f76f6c0 双支字节（set/clear ctx+0x970 位 0x100）----
    head = data[va2off(0x6F76F6C0):va2off(0x6F76F6C0) + 0x50]
    check("unitshadows-or-0x100", bytes.fromhex("818870090000" + "00010000") in head, head.hex())
    check("unitshadows-and-clear", bytes.fromhex("81a070090000" + "fffeffff") in head, head.hex())
    check("unitshadows-push-0x100", head.count(bytes.fromhex("6800010000")) == 2, "")

    # ---- C. CreateCorpse native 行（名串+handler 0x6f1ddab0）----
    row = data[va2off(0x6F1EB80C):va2off(0x6F1EB80C) + 40]
    check("createcorpse-name-ba", bytes.fromhex("bae89e966f") in row, row.hex())
    check("createcorpse-handler-b9", bytes.fromhex("b9b0da1d6f") in row, row.hex())

    # ---- D. 串锚（job A/C/J/I 在档地址）----
    anchors = {
        0x6F989524: b"SelectionCircle\x00",
        0x6F98B1E8: b"TeamColors\x00",
        0x6F98B1F4: b"TeamColor\x00",
        0x6F98B208: b"TeamGlow\x00",
        0x6F98B200: b"%s%02u\x00",
        0x6FA51A18: b"teamColor\x00",
        0x6FA51A24: b"customTeamColor\x00",
        0x6FA5919C: b"ReplaceableTextures\\Shadows\\\x00",
        0x6FA4AA70: b"BoneDecayTime\x00",
        0x6FA4AA80: b"StructureDecayTime\x00",
        0x6FA4AA94: b"DecayTime\x00",
        0x6F969EE8: b"CreateCorpse\x00",
        0x6FB8D470: b".?AVCSelectionCircleTokenizer@@",
    }
    for va, want_b in anchors.items():
        got_b = data[va2off(va):va2off(va) + len(want_b)]
        check(f"str@{va:#x}", got_b == want_b, repr(got_b))

    # ---- E. CSelectionCircleTokenizer TD 基引用（COL.pTypeDescriptor 域 0x6fa864f4/0x6fa86514）----
    td_le = struct.pack("<I", 0x6FB8D468)
    for va in (0x6FA864F4, 0x6FA86514):
        check(f"tdref@{va:#x}", data[va2off(va):va2off(va) + 4] == td_le,
              data[va2off(va):va2off(va) + 4].hex())

    # ---- F. 零桥扫描：0x6f0be360 调用站/0x20 实参站/世界带负观察 ----
    tstart, tsz, troff = SECS[0][1], SECS[0][2], SECS[0][3]
    body = data[troff:troff + tsz]
    call_sites, push20 = [], []
    for j in range(len(body) - 5):
        if body[j] == 0xE8:
            rel = struct.unpack_from("<i", body, j + 1)[0]
            site = BASE + tstart + j
            if site + 5 + rel == 0x6F0BE360:
                call_sites.append(site)
                if b"\x6a\x20" in body[max(j - 8, 0):j][-6:]:
                    push20.append(site)
    check("pred-calls-402", len(call_sites) == 402, len(call_sites))
    check("pred-push20-188", len(push20) == 188, len(push20))
    glue = [s for s in push20
            if (0x6F090000 <= s < 0x6F0C0000) or (0x6F280000 <= s < 0x6F3C0000)]
    check("pred-push20-all-glue", len(glue) == len(push20), len(glue))
    world20 = [s for s in push20 if s not in set(glue)]
    check("pred-worldband-zero", len(world20) == 0, [hex(s) for s in world20])

    d1d8 = []
    i = body.find(bytes.fromhex("d8010000"))
    while i >= 0:
        d1d8.append(BASE + tstart + i)
        i = body.find(bytes.fromhex("d8010000"), i + 1)
    f_calls = []
    for j in range(len(body) - 5):
        if body[j] == 0xE8:
            rel = struct.unpack_from("<i", body, j + 1)[0]
            site = BASE + tstart + j
            if site + 5 + rel == 0x6F34F3A0:
                f_calls.append(site)
    check("f34f3a0-calls-479", len(f_calls) == 479, len(f_calls))
    near = [h for h in d1d8 if any(abs(h - c) < 0x600 for c in f_calls)]
    check("d1d8-near-31", len(near) == 31, len(near))
    for site in (0x6F21CE9F, 0x6F234839):
        check(f"d1d8-world@{site:#x}", site in near, "absent")

    # ---- G. 语料面（E-0130 生效覆盖序清单）----
    txt = open(EFFECTIVE, encoding="utf-8", errors="replace").read()
    tc = sorted(set(int(m.group(1)) for m in re.finditer(r"TeamColor\\TeamColor(\d+)\.blp", txt)))
    tg = sorted(set(int(m.group(1)) for m in re.finditer(r"TeamGlow\\TeamGlow(\d+)\.blp", txt)))
    sel = sorted(set(re.findall(r"Selection\\(SelectionCircle\w+)\.blp", txt)))
    shadows = len(re.findall(r"ReplaceableTextures\\Shadows\\", txt))
    check("corpus-teamcolor-16", tc == list(range(16)), tc)
    check("corpus-teamglow-16", tg == list(range(16)), tg)
    check("corpus-selcircle-6", sel == ["SelectionCircleLarge", "SelectionCircleLargeDotted",
                                        "SelectionCircleMed", "SelectionCircleMedDotted",
                                        "SelectionCircleSmall", "SelectionCircleSmallDotted"], sel)
    check("corpus-shadows-85", shadows == 85, shadows)
    check("corpus-selcircle-mdx", "UI\\Feedback\\selectioncircle\\selectioncircle.mdx" in txt, "")
    check("corpus-hpbar-9", len(re.findall(r"HPBarConsole", txt)) == 9, "")
    check("corpus-manabar-9", len(re.findall(r"ManaBarConsole", txt)) == 9, "")

    print(f"PASS={PASS} FAIL={len(FAIL)}")
    for f in FAIL:
        print("FAIL:", f)
    out = f"e0264|{DLL_SHA256[:16]}|pass={PASS}|fail={len(FAIL)}"
    print("DIGEST-LINE:", hashlib.sha256(out.encode()).hexdigest())
    return 0 if not FAIL else 1

if __name__ == "__main__":
    sys.exit(main())
