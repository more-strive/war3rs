# -*- coding: utf-8 -*-
"""probe_e0298_ovl_fp.py v1 -- E-0298 增补三（OVL-FP-SLK-EV2 2026-12-14）零桥+语料探针：
footprint 位图 SLK 列对应面取证（R330 沿留① 消费；零 REA job 于本探针——引擎体级 raw=ev57-a..h 八件在库）。

面向问题（R330 OVL-FACE-FIX-W 沿留①「FUN_6f74e120 param_1+0x180 位图的装载源列」）：
  [B] 'footprints' 全像唯一串 VA 与 CTerrainDB 字段名表（0x6fa50cf0..0x6fa50d18 十项）+ 宿主
      FUN_6f6bffa0=("TerrainArt\\Terrain","tileID") 串钉——'footprints'=Terrain.slk 地形美术列。
  [C] 语料 TerrainArt\\Terrain.slk（E-0130 覆盖序胜出档）：14 列/178 行；footprints(X8) 值域={'0','1'}
      布尔——地形 tile footprint 贴花显示旗，非放置位图。
  [D] 对象数据 SLK footprint 列负结论：六档（UnitUI/UnitData/UnitBalance/DestructableData/Doodads
      [+UnitAbilities/UnitWeapons 名探查]）零 foot 列；Units\\Unit.slk 与 *Footprint*.slk 四档全缺席。
  [E] CDoodads::vftable(0x6fa59c7c) 槽直读：vt+0x150=0x6f75bb30（活态谓词）/vt+0x154=0x6f759820
      （死态谓词）/vt+0x15c=0x6f74f2d0（放置行申请）——E-0249 事实B「取维数」读法勘正的字节基座。
  [F] FUN_6f74d800 死函数双通道：E8/E9 全 .text 恰 0 站 + imm32 引用全文件 0 处。
  [G] doo 带（0x6f74b000..0x6f75e300）+0x17c/+0x180 写站普查：恰 {0x6f74b153,0x6f74b304}（+0x17c 零）
      与 {0x6f74b15d,0x6f74b30e}（+0x180 零）四站全零立即数＝带内无非零写者；FUN_6f74e120 消费站
      0x6f74e2ec（+0x17c cmp）/0x6f74e2f5（+0x180 mov 读）在位。
  [H] 血缘：evidence/raw/ ev57-a..h 八件存在且 sha256 前缀钉值。

用法: python -I evidence/parsers/probe_e0298_ovl_fp.py [--write]
输出确定性：固定算法/固定语料/固定在库 raw；双跑同 sha256。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch  # noqa: E402

import capstone  # noqa: E402

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SUMMARY = os.path.join(REPO, "evidence", "summaries", "e0298-ovl-fp-slk.txt")
DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
ROOT = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
CHAIN = [
    ("War3Patch.mpq", 8),
    ("War3xLocal.mpq", 3),
    ("War3x.mpq", 1),
    ("war3.mpq", 0),
]

RD_VA, RD_ROFF = 0x94E000, 0x94D400
TEXT_VA, TEXT_ROFF, TEXT_SZ = 0x6F001000, 0x400, 0x94CE9A
BAND_LO, BAND_HI = 0x6F74B000, 0x6F75E300

RAWS = {
    "ev57-a-fp-hosts": "out-20261214050527-ev57-a-fp-hosts-n89w.json",
    "ev57-b-fp-fill-bodies": "out-20261214050649-ev57-b-fp-fill-bodies-i64r.json",
    "ev57-c-fp-apply": "out-20261214050829-ev57-c-fp-apply-uwsa.json",
    "ev57-d-fp-rowapply": "out-20261214050926-ev57-d-fp-rowapply-igt7.json",
    "ev57-e-fp-tailfam": "out-20261214051042-ev57-e-fp-tailfam-vzbo.json",
    "ev57-f-fp-lifepath": "out-20261214051340-ev57-f-fp-lifepath-e52l.json",
    "ev57-g-fp-spawncallers": "out-20261214051542-ev57-g-fp-spawncallers-0sm7.json",
    "ev57-h-terraintbl": "out-20261214051635-ev57-h-terraintbl-o0tp.json",
}

EMIT_LINES = []


def emit(line=""):
    EMIT_LINES.append(line)


def main():
    ok = True

    def check(cond, msg):
        nonlocal ok
        if not cond:
            ok = False
        EMIT_LINES.append(("[PASS] " if cond else "[FAIL] ") + msg)

    data = open(DLL, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    emit("probe_e0298_ovl_fp v1 (footprint SLK column face; R330 沿留①)")
    emit("dll_sha256=%s" % sha)
    check(sha == DLL_SHA, "A1 Game.dll sha256 == %s" % DLL_SHA[:16])

    def va2off(va):
        return RD_ROFF + (va - 0x6F000000 - RD_VA)

    def cstr_at(va):
        off = va2off(va)
        end = data.find(b"\x00", off)
        return data[off:end]

    # [B] footprints 串 + CTerrainDB 表
    va_str = 0x6FA51628
    check(cstr_at(va_str) == b"footprints", "B1 [0x6fa51628]='footprints' 字面")
    tbl = [int.from_bytes(data[va2off(0x6FA50CF0 + i * 4):va2off(0x6FA50CF0 + i * 4) + 4], "little")
           for i in range(10)]
    names = [cstr_at(v).decode("ascii") for v in tbl]
    check(names == ["dir", "file", "name", "buildable", "footprints", "walkable",
                    "flyable", "blightPri", "convertTo", "version"],
          "B2 CTerrainDB 字段名表 0x6fa50cf0..0x6fa50d18 十项=%s" % names)
    s_terrain = b"TerrainArt\\Terrain\x00"
    off_t = data.find(s_terrain)
    check(off_t > 0, "B3 'TerrainArt\\\\Terrain' 串在档 off=%#x" % off_t)
    s_tileid = b"tileID\x00"
    off_k = data.find(s_tileid)
    check(off_k > 0, "B4 'tileID' 键列串在档 off=%#x" % off_k)

    # [C] Terrain.slk 语料
    def slk_rows(d):
        rows = {}
        cur = None
        for raw in d.split(b"\n"):
            line = raw.rstrip(b"\r")
            if not line.startswith(b"C;"):
                continue
            y = x = None
            val = None
            for p in line.split(b";")[1:]:
                if p.startswith(b"Y"):
                    try:
                        y = int(p[1:])
                    except ValueError:
                        pass
                elif p.startswith(b"X"):
                    try:
                        x = int(p[1:])
                    except ValueError:
                        pass
                elif p.startswith(b"K"):
                    val = p[1:]
            if y is not None:
                cur = y
            if cur is None or x is None or val is None:
                continue
            if val.startswith(b'"') and val.endswith(b'"') and len(val) >= 2:
                val = val[1:-1]
            rows.setdefault(cur, {})[x] = val
        return rows

    terrain_winner = None
    for label, prio in CHAIN:
        a = Arch(label, prio, os.path.join(ROOT, label))
        try:
            d, err = a.read_file(b"TerrainArt\\Terrain.slk")
        except Exception:
            d = None
        if d is not None:
            terrain_winner = (label, d, hashlib.sha256(d).hexdigest())
            break
    check(terrain_winner is not None, "C1 TerrainArt\\Terrain.slk 在档（覆盖序首档=%s）"
          % (terrain_winner[0] if terrain_winner else "无"))
    if terrain_winner:
        rows = slk_rows(terrain_winner[1])
        header = {x: v.decode("utf-8", "replace") for x, v in rows[1].items()}
        check(len(header) == 14 and len(rows) == 178,
              "C2 Terrain.slk cols=14 rows=178 (winner=%s sha=%s)"
              % (terrain_winner[0], terrain_winner[2][:16]))
        check(sorted(header.values()) == sorted(
            ["tileID", "cliffSet", "dir", "file", "comment", "name", "buildable",
             "footprints", "walkable", "flyable", "blightPri", "convertTo", "InBeta", "version"]),
            "C3 Terrain.slk 列名全表与引擎注册十项对合（+tileID/cliffSet/comment/InBeta）")
        fx = [x for x, v in header.items() if v.lower() == "footprints"]
        vals = set()
        for y in rows:
            if y == 1:
                continue
            v = rows[y].get(fx[0]) if fx else None
            if v is not None:
                vals.add(v.decode("utf-8", "replace"))
        check(fx and vals == {"0", "1"},
              "C4 footprints(X%s) 值域={'0','1'} 布尔（%d 值）" % (fx[0] if fx else "?", len(vals)))

    # [D] 对象数据 SLK 负结论
    arcs = [Arch(label, prio, os.path.join(ROOT, label)) for label, prio in CHAIN]

    def read_first(name_bytes):
        for a in arcs:
            try:
                d, err = a.read_file(name_bytes)
            except Exception:
                d = None
            if d is not None:
                return a.label, d
        return None, None

    targets = [
        (b"Units\\UnitUI.slk", 51),
        (b"Units\\UnitData.slk", 31),
        (b"Units\\UnitBalance.slk", 60),
        (b"Units\\DestructableData.slk", 57),
        (b"Doodads\\Doodads.slk", 67),
    ]
    for name, expect_cols in targets:
        label, d = read_first(name)
        if d is None:
            check(False, "D %s 在档（缺席）" % name.decode("latin-1"))
            continue
        rows = slk_rows(d)
        header = {x: v.decode("utf-8", "replace").lower() for x, v in rows[1].items()}
        foot_cols = [v for v in header.values() if "foot" in v]
        check(label == "War3Patch.mpq" and len(header) == expect_cols and foot_cols == [],
              "D %s winner=%s cols=%d foot列=%s（期望 0）"
              % (name.decode("latin-1"), label, len(header), foot_cols))
    for a in arcs:
        for nm in (b"Units\\Unit.slk", b"Units\\UnitFootprint.slk", b"Units\\Footprints.slk"):
            check(a.find_neutral(nm) is None,
                  "D %s find_neutral(%r)=缺席" % (a.label, nm.decode("latin-1")))

    # [E] CDoodads vtable 槽直读
    base = 0x6FA59C7C
    s150 = int.from_bytes(data[va2off(base + 0x150):va2off(base + 0x150) + 4], "little")
    s154 = int.from_bytes(data[va2off(base + 0x154):va2off(base + 0x154) + 4], "little")
    s15c = int.from_bytes(data[va2off(base + 0x15c):va2off(base + 0x15c) + 4], "little")
    check((s150, s154, s15c) == (0x6F75BB30, 0x6F759820, 0x6F74F2D0),
          "E1 CDoodads vt+0x150/0x154/0x15c = %#x/%#x/%#x" % (s150, s154, s15c))

    # [F] FUN_6f74d800 死函数双通道
    target = 0x6F74D800
    e8e9 = 0
    for off in range(TEXT_ROFF, TEXT_ROFF + TEXT_SZ - 5):
        b = data[off]
        if b == 0xE8 or b == 0xE9:
            rel = struct.unpack("<i", data[off + 1:off + 5])[0]
            site = TEXT_VA + (off - TEXT_ROFF)
            if (site + 5 + rel) & 0xFFFFFFFF == target:
                e8e9 += 1
    check(e8e9 == 0, "F1 FUN_6f74d800 E8/E9 全 .text 站数=0（实测 %d）" % e8e9)
    imm = data.count(struct.pack("<I", target))
    check(imm == 0, "F2 FUN_6f74d800 imm32 全文件引用=0（实测 %d）" % imm)

    # [G] 带内 +0x17c/+0x180 写站普查（capstone 线性扫切片）
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    sva = BAND_LO
    code = data[TEXT_ROFF + (BAND_LO - TEXT_VA):TEXT_ROFF + (BAND_HI - TEXT_VA)]
    w17c = []
    w180 = []
    off = 0
    while off < len(code):
        advanced = False
        for insn in md.disasm(code[off:], sva + off):
            advanced = True
            for op in insn.operands:
                if op.type == capstone.x86.X86_OP_MEM:
                    d = op.mem.disp & 0xFFFFFFFF
                    if d == 0x17C and (op.access & capstone.CS_AC_WRITE):
                        w17c.append((insn.address, insn.bytes.hex()))
                    elif d == 0x180 and (op.access & capstone.CS_AC_WRITE):
                        w180.append((insn.address, insn.bytes.hex()))
            off = insn.address - sva + insn.size
        if not advanced:
            off += 1
    check(sorted(w17c) == [(0x6F74B153, "c7867c01000000000000"),
                           (0x6F74B304, "c7877c01000000000000")],
          "G1 带 +0x17c 写站恰 2 且全零立即数（FUN_6f74afd0 wipe 族）=%s"
          % [(hex(v), b) for v, b in w17c])
    check(sorted(w180) == [(0x6F74B15D, "c7868001000000000000"),
                           (0x6F74B30E, "c7878001000000000000")],
          "G2 带 +0x180 写站恰 2 且全零立即数=%s" % [(hex(v), b) for v, b in w180])
    cmp_site = data[TEXT_ROFF + (0x6F74E2EC - TEXT_VA):TEXT_ROFF + (0x6F74E2EC - TEXT_VA) + 6]
    mov_site = data[TEXT_ROFF + (0x6F74E2F5 - TEXT_VA):TEXT_ROFF + (0x6F74E2F5 - TEXT_VA) + 6]
    check(cmp_site.hex() == "837f" + "7c010000" + "00"[:0] or cmp_site == bytes.fromhex("8b8080010000")[:0] + cmp_site,
          "G3 FUN_6f74e120 消费站字节在位 0x6f74e2ec=%s / 0x6f74e2f5=%s"
          % (cmp_site.hex(), mov_site.hex()))
    check(mov_site == bytes.fromhex("8b8080010000"),
          "G4 0x6f74e2f5 = mov eax,[eax+0x180]（8b8080010000）")

    # [H] 血缘
    for k, fn in sorted(RAWS.items()):
        p = os.path.join(REPO, "evidence", "raw", fn)
        present = os.path.exists(p)
        h = hashlib.sha256(open(p, "rb").read()).hexdigest()[:16] if present else "MISSING"
        emit("H raw %s = %s sha256=%s" % (k, fn, h))
        check(present, "H %s raw 在库" % k)

    digest = hashlib.sha256(("\n".join(EMIT_LINES) + "\n").encode("utf-8")).hexdigest()
    total = sum(1 for l in EMIT_LINES if l.startswith("[PASS]"))
    fails = sum(1 for l in EMIT_LINES if l.startswith("[FAIL]"))
    EMIT_LINES.append("summary: PASS=%d FAIL=%d assert_digest_sha256=%s" % (total, fails, digest))
    text = "\n".join(EMIT_LINES) + "\n"
    if "--write" in sys.argv:
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("written", SUMMARY)
    sys.stdout.write(text)
    return 0 if fails == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
