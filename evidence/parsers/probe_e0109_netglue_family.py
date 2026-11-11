#!/usr/bin/env python3
"""E-0109: 网上对战房间屏静态面——RTTI 正向链全定位（零桥）。

matrix.md 行 51 收口第一刀：
  1. 面内每类 类名串 -> TypeDescriptor -> COL -> vtable 反向链，槽位计数 + 槽地址表
     （两屏/消息基类/数据类全槽 dump；事件类若有 COL 一并列出）；
  2. InstanceGenerator/TInstanceAllocator 两层包装对（E-0052/E-0084 体系同款）；
  3. NetGlue/NetMessageGlue 编译单元锚串普查（.rdata/.data 全扫）+ .text 引用点
     （断言串引用=编译单元函数归属锚，E-0002 CMainMenu.cpp 同法）；
  4. E-0076 槽15 GAMESETUP_WAR3 Net 串族直查（s___AUSLOT_GAMESETUP_WAR3_000{1,2,3}_Net_）
     —— 侧证两屏与存档线哈希注册族的衔接点。
  5. --with-bridge：桥步 raw（e109a resolve / e109b bodies）解析段（收口时启用，
     摘要最终形态；双跑同哈希验收）。

用法：python probe_e0109_netglue_family.py [--with-bridge]
输出：evidence/summaries/e0109-netglue-family.txt（确定性，UTF-8/LF）
"""

import argparse
import hashlib
import json
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0109-netglue-family.txt"
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

ASSERTS = []


def ck(cond, label):
    ASSERTS.append((bool(cond), label))
    if not cond:
        print("[ASSERT FAIL] %s" % label, file=sys.stderr)


# ---------- PE 装载（E-0083 同构） ----------
blob = GAME.read_bytes()
pe = struct.unpack_from("<I", blob, 0x3C)[0]
nsec = struct.unpack_from("<H", blob, pe + 6)[0]
opt = pe + 24
image_base = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
SECS = []
for i in range(nsec):
    off = sec_tab + i * 40
    name = blob[off:off + 8].rstrip(b"\0").decode("latin1")
    vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", blob, off + 8)
    SECS.append((name, image_base + vaddr, vsize, raddr, rsize))
TEXT = next(s for s in SECS if s[0] == ".text")
RDATA = next(s for s in SECS if s[0] == ".rdata")
DATA = next(s for s in SECS if s[0] == ".data")
RTTI_SECS = (RDATA, DATA)


def va_off(va):
    for name, sva, vsz, ra, rs in SECS:
        if sva <= va < sva + max(vsz, rs):
            return ra + (va - sva)
    return None


def off_va(off):
    for name, sva, vsz, ra, rs in SECS:
        if ra <= off < ra + rs:
            return sva + (off - ra)
    return None


def read(va, n):
    o = va_off(va)
    return blob[o:o + n] if o is not None else b""


def cstr(va, cap=220):
    o = va_off(va)
    if o is None:
        return None
    end = blob.find(b"\0", o, o + cap)
    return blob[o:end if end >= 0 else o + cap].decode("latin1", "replace")


def in_text(va):
    return TEXT[1] <= va < TEXT[1] + TEXT[2]


def find_all(pat, lo_off, hi_off):
    out = []
    i = blob.find(pat, lo_off, hi_off)
    while i != -1:
        out.append(i)
        i = blob.find(pat, i + 1, hi_off)
    return out


def find_ref_dword(value, sec):
    lo, hi = sec[3], sec[3] + sec[4]
    return [off_va(o) for o in find_all(struct.pack("<I", value), lo, hi)]


def find_ref_dword_wide(value):
    out = []
    for sec in RTTI_SECS:
        out += find_ref_dword(value, sec)
    return out


def vtable_slot_count(vt):
    n = 0
    while True:
        b = read(vt + 4 * n, 4)
        if len(b) != 4:
            return n
        d = struct.unpack_from("<I", b, 0)[0]
        if d == 0 or not in_text(d):
            return n
        n += 1


# ---------- 面内类清单（E-0002 RTTI 全录行 1300-1345 段） ----------
TOP_CLASSES = [
    "CNetGlueGameSetup", "CNetGlueTeamGameSetup",
    "CBattleNetGlueData", "CNetMessageGlueBase",
    "CNetMessageGluePlayerSelectTeam", "CNetMessageGluePlayerSelectColor",
    "CNetMessageGluePlayerSelectRacePref", "CNetMessageGluePlayerSelectHandicap",
    "CNetMessageGlueChat", "CTestGameSetup",
]
EVENTS = {
    "CNetGlueGameSetup": [
        "CEventChangeGameSetup", "CEventChangeAddPlayer", "CEventDistFileProgress",
        "CEventDistFileComplete", "CEventDistFilesOutstanding", "CEventDistFileAuth",
        "CEventChangeRemovePlayer", "CEventChangeStatusControl", "CEventChangeTeam",
        "CEventMoveSlot", "CEventChangeColor", "CEventChangeRacePref",
        "CEventChangeHandicap",
    ],
    "CNetGlueTeamGameSetup": [
        "CEventChangeGameSetup", "CEventChangeAddPlayer",
        "CEventChangeRemovePlayer", "CEventChangeRacePref",
    ],
}
NESTED_COUNT = sum(len(v) for v in EVENTS.values())
STRUCT_NET = "SLOT@TEAMGAMESETUP_WAR3_0001@Net"
STRUCTS_GAMESETUP = ["SLOT@GAMESETUP_WAR3_0001@Net",
                     "SLOT@GAMESETUP_WAR3_0002@Net",
                     "SLOT@GAMESETUP_WAR3_0003@Net"]
WRAP_CLASSES = ["CNetGlueGameSetup", "CNetGlueTeamGameSetup",
                "CNetMessageGlueBase", "CTestGameSetup"]
ANCHOR_SUBSTRINGS = [b"NetGlue", b"NetMessageGlue", b"GAMESETUP_WAR3"]


def locate_full(pattern_body):
    """pattern_body: 完整 mangled 尾（不含 .?A? 前缀，含 @@ 终止），如
    b"CNetGlueGameSetup@@\0" 或 b"CEventMoveSlot@CNetGlueGameSetup@@\0"。"""
    res = {"hits": []}
    for prefix in (b".?AV", b".?AU"):
        pat = prefix + pattern_body
        for off in find_all(pat, DATA[3], DATA[3] + DATA[4]):
            nv = off_va(off)
            td = nv - 8
            td_vft = struct.unpack_from("<I", read(td, 4), 0)[0] if len(read(td, 4)) == 4 else 0
            cols = []
            for ref in find_ref_dword_wide(td):
                col = ref - 12
                sig = struct.unpack_from("<I", read(col, 4), 0)[0] if len(read(col, 4)) == 4 else 1
                if sig != 0:
                    continue
                obj_off = struct.unpack_from("<I", read(col + 4, 4), 0)[0]
                pcd = struct.unpack_from("<I", read(col + 8, 4), 0)[0]
                for vref in find_ref_dword_wide(col):
                    vt = vref + 4
                    slots = []
                    n = vtable_slot_count(vt)
                    for i in range(n):
                        slots.append(struct.unpack_from("<I", read(vt + 4 * i, 4), 0)[0])
                    cols.append({"col": col, "offset": obj_off, "cdOffset": pcd,
                                 "vt": vt, "nslots": n, "slots": slots})
            text_refs = []
            for c in cols:
                text_refs += find_ref_dword(c["vt"], TEXT)
            res["hits"].append({"prefix": prefix.decode(), "name_va": nv, "td": td,
                                "td_vft": td_vft, "cols": cols,
                                "text_refs": sorted(set(text_refs))})
    return res


lines = []
lines.append("E-0109 探针摘要（probe_e0109_netglue_family.py v1，零桥本地提取）")
lines.append("目标: Game.dll sha256 %s" % GAME_SHA256)
ck(hashlib.sha256(blob).hexdigest() == GAME_SHA256, "Game.dll sha256 baseline")
ck([s[0] for s in SECS] == [".text", ".rdata", ".data", "_RDATA", ".rsrc", ".reloc"],
   "section table 6 sections")

td_vft_values = set()

lines.append("")
lines.append("== 1. 顶层类 RTTI 反向链 ==")
for name in TOP_CLASSES:
    r = locate_full(name.encode() + b"@@\x00")
    ck(bool(r["hits"]), "类 %s 名字串命中" % name)
    if not r["hits"]:
        lines.append("%-34s !! 无 RTTI 命中" % name)
        continue
    for h in r["hits"]:
        td_vft_values.add(h["td_vft"])
        if h["cols"]:
            for c in h["cols"]:
                lines.append("%-34s %s TD 0x%08x -> COL 0x%08x off=0x%x vt 0x%08x（%d 槽） text_refs=%s" % (
                    name, h["prefix"], h["td"], c["col"], c["offset"], c["vt"], c["nslots"],
                    " ".join("0x%08x" % t for t in h["text_refs"]) or "-"))
                for i, f in enumerate(c["slots"][:64]):
                    lines.append("    +%02x  0x%08x" % (4 * i, f))
                if c["nslots"] > 64:
                    lines.append("    …（其余 %d 槽略）" % (c["nslots"] - 64))
        else:
            lines.append("%-34s %s TD 0x%08x -> 无 COL（非多态根/纯数据结构）" % (name, h["prefix"], h["td"]))

lines.append("")
lines.append("== 2. 嵌套事件类 RTTI（%d 类） ==" % NESTED_COUNT)
evt_hits = 0
for outer, evs in EVENTS.items():
    for ev in evs:
        r = locate_full(("%s@%s@@\x00" % (ev, outer)).encode())
        ck(bool(r["hits"]), "事件类 %s@%s 名字串命中" % (ev, outer))
        if not r["hits"]:
            lines.append("%-30s@%-22s !! 无命中" % (ev, outer))
            continue
        evt_hits += 1
        for h in r["hits"]:
            td_vft_values.add(h["td_vft"])
            if h["cols"]:
                for c in h["cols"]:
                    lines.append("%-30s@%-22s TD 0x%08x COL 0x%08x off=0x%x vt 0x%08x（%d 槽） text_refs=%s" % (
                        ev, outer, h["td"], c["col"], c["offset"], c["vt"], c["nslots"],
                        " ".join("0x%08x" % t for t in h["text_refs"]) or "-"))
                    for i, f in enumerate(c["slots"][:64]):
                        lines.append("    +%02x  0x%08x" % (4 * i, f))
            else:
                lines.append("%-30s@%-22s TD 0x%08x 无 COL" % (ev, outer, h["td"]))
ck(evt_hits == NESTED_COUNT, "事件类 %d/%d 全命中" % (evt_hits, NESTED_COUNT))

lines.append("")
lines.append("== 3. Net 结构（SLOT@TEAMGAMESETUP_WAR3_0001@Net，E-0076 槽15 衔接） ==")
r = locate_full((STRUCT_NET + "@@\x00").encode())
ck(bool(r["hits"]), "结构 %s 名字串命中" % STRUCT_NET)
for h in r["hits"]:
    td_vft_values.add(h["td_vft"])
    if h["cols"]:
        for c in h["cols"]:
            lines.append("%-32s TD 0x%08x COL 0x%08x off=0x%x vt 0x%08x（%d 槽）" % (
                STRUCT_NET, h["td"], c["col"], c["offset"], c["vt"], c["nslots"]))
    else:
        lines.append("%-32s TD 0x%08x 无 COL（纯数据结构，符合 U 型）" % (STRUCT_NET, h["td"]))

lines.append("")
lines.append("== 3b. GAMESETUP_WAR3_000{1,2,3}@Net 结构（E-0076 槽15 s___AUSLOT 族 RTTI 实体） ==")
for sname in STRUCTS_GAMESETUP:
    r = locate_full((sname + "@@\x00").encode())
    ck(bool(r["hits"]), "结构 %s 名字串命中" % sname)
    for h in r["hits"]:
        td_vft_values.add(h["td_vft"])
        if h["cols"]:
            for c in h["cols"]:
                lines.append("%-30s TD 0x%08x COL 0x%08x off=0x%x vt 0x%08x（%d 槽）" % (
                    sname, h["td"], c["col"], c["offset"], c["vt"], c["nslots"]))
        else:
            lines.append("%-30s TD 0x%08x 无 COL（纯数据结构）" % (sname, h["td"]))

lines.append("")
lines.append("== 4. InstanceGenerator/TInstanceAllocator 包装对 ==")
for name in WRAP_CLASSES:
    for tmpl in ("?$InstanceGenerator@V", "?$TInstanceAllocator@V"):
        r = locate_full((tmpl + name + "@@@@\x00").encode())
        for h in r["hits"]:
            td_vft_values.add(h["td_vft"])
            tag = tmpl.strip("?").strip("$")
            if h["cols"]:
                for c in h["cols"]:
                    lines.append("%s<%s> vt 0x%08x（%d 槽） COL 0x%08x off=0x%x text_refs=%s" % (
                        tag, name, c["vt"], c["nslots"], c["col"], c["offset"],
                        " ".join("0x%08x" % t for t in h["text_refs"]) or "-"))
            else:
                lines.append("%s<%s> TD 0x%08x 无 COL" % (tag, name, h["td"]))

lines.append("")
lines.append("== 5. 编译单元锚串普查（.rdata+.data 含 NetGlue/NetMessageGlue/GAMESETUP_WAR3 子串） ==")
anchor_hits = {}
for sec in RTTI_SECS:
    for sub in ANCHOR_SUBSTRINGS:
        start = sec[3]
        while True:
            i = blob.find(sub, start, sec[3] + sec[4])
            if i < 0:
                break
            # 回退找串头（可打印起点）
            h = i
            while h > sec[3] and 0x20 <= blob[h - 1] < 0x7f:
                h -= 1
            va = off_va(h)
            s = cstr(va)
            if va is not None and s and va not in anchor_hits:
                anchor_hits[va] = s
            start = i + 1
for va in sorted(anchor_hits):
    refs = find_ref_dword(va, TEXT)
    lines.append("  0x%08x %r text_refs=%s" % (va, anchor_hits[va],
                " ".join("0x%08x" % t for t in refs) or "-"))

ck(len(td_vft_values) == 1, "全部 TypeDescriptor+0 vftable 指针同值（MSVC type_info 单点）: %s" %
   " ".join("0x%08x" % v for v in sorted(td_vft_values)))

# ---------- 6. 桥步解析（--with-bridge，收口形态） ----------
if "--with-bridge" in sys.argv:
    raw_dir = Path(__file__).resolve().parents[1] / "raw"
    # 钉名：E-0111 窗的 textsrc/textset raw 同用 e109* 投递前缀，glob 会串味
    MY_RAW_NAMES = [
        "out-20261111065254-e109a-resolve-3qei.json",
        "out-20261111065747-e109b-family-az1s.json",
        "out-20261111065749-e109c-netcore-s6wt.json",
        "out-20261111080403-e109d-holes-j4um.json",
        "out-20261111082041-e109e-msgdisp-xeub.json",
        "out-20261111082259-e109f-recv-sznu.json",
    ]
    raws = [raw_dir / n for n in MY_RAW_NAMES]
    ck(all(p.exists() for p in raws), "桥步 raw 六件（resolve/family/netcore/holes/msgdisp/recv）")
    lines.append("")
    lines.append("== 6. 桥步 raw 血缘 ==")
    import collections
    agg = collections.defaultdict(list)
    for p in raws:
        d = json.loads(p.read_text(encoding="utf-8"))
        lines.append("  raw %s sha256 %s" % (p.name, hashlib.sha256(p.read_bytes()).hexdigest()))
        for r2 in d.get("results", []):
            call = r2["call"]
            txt = r2["result"]["content"][0]["text"]
            nr = json.loads(txt).get("normalized_result", {})
            if call["tool"] == "resolve_containing_procedure":
                a = call["args"]["address"]
                if nr.get("found"):
                    agg[nr["procedure"]["address"]].append(a)
                else:
                    lines.append("  resolve %s -> not_in_procedure" % a)
            elif call["tool"] == "batch_decompile":
                items = nr.get("items", [])
                ok = sum(1 for i in items if i.get("status") == "ok")
                lines.append("  batch_decompile %d/%d ok" % (ok, len(items)))
                ck(ok == len(items), "batch_decompile 全 ok")
    lines.append("")
    lines.append("== 6b. vtable 写入点归属聚合（宿主函数 <- 引用点） ==")
    for p in sorted(agg, key=lambda x: int(x, 16)):
        lines.append("  %s <- %s" % (p, " ".join(sorted(agg[p]))))

OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
passed = sum(1 for ok, _ in ASSERTS if ok)
print("ASSERTS %d/%d" % (passed, len(ASSERTS)))
for ok, label in ASSERTS:
    if not ok:
        print("  FAIL: %s" % label)
print("WROTE %s" % OUT)
