#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0108 F-CTRL glue 控件族静态契约——确定性探针（零桥本地解码 + 共享桥 6 raw 消费）。

输入：
  - Game.dll 本地活档解码（RTTI 链/槽表/派生表/基构造体 vtable 写入点，probe_e0083 同构）
  - evidence/raw/out-…-e108a..f（共享桥 6 job：resolve×39 + batch_decompile×3(7/34/26/34 体) + xrefs×8）
断言：结构/字节/伪码摘录逐条断言；摘要确定性重生成（UTF-8/LF，无时间戳，双跑同哈希）。
输出：evidence/summaries/e0108-ctrl-family.txt
"""
import hashlib
import json
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
RAW = ROOT / "evidence" / "raw"
OUT = ROOT / "evidence" / "summaries" / "e0108-ctrl-family.txt"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAWS = [
    "out-20261111084657-e108a-ctors-9jfy.json",
    "out-20261111084751-e108b-bodies-8rg4.json",
    "out-20261111084900-e108c-btnfam-ay3a.json",
    "out-20261111084901-e108d-popupedit-yqlf.json",
    "out-20261111085048-e108e-creators-avyp.json",
    "out-20261111085142-e108f-creator-owners-d0m4.json",
]
checks = []


def ck(name, cond):
    checks.append((bool(cond), name))


# ---------------- PE 本地解码（probe_e0083 同构） ----------------
blob = GAME.read_bytes()
ck("Game.dll sha256", hashlib.sha256(blob).hexdigest() == GAME_SHA)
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


def va_off(va):
    for _, sva, vsz, ra, rs in SECS:
        if sva <= va < sva + max(vsz, rs):
            return ra + (va - sva)
    return None


def off_va(o):
    for _, sva, vsz, ra, rs in SECS:
        if ra <= o < ra + rs:
            return sva + (o - ra)
    return None


def read(va, n):
    o = va_off(va)
    return blob[o:o + n] if o is not None else b""


def in_text(va):
    return TEXT[1] <= va < TEXT[1] + TEXT[2]


def find_all(pat, lo, hi):
    out = []
    i = blob.find(pat, lo, hi)
    while i != -1:
        out.append(i)
        i = blob.find(pat, i + 1, hi)
    return out


def refs(value, sec):
    lo, hi = sec[3], sec[3] + sec[4]
    return [off_va(o) for o in find_all(struct.pack("<I", value), lo, hi)]


def refs_wide(value):
    out = []
    for sec in (RDATA, DATA):
        out += refs(value, sec)
    return sorted(out)


def refs_text(value):
    return sorted(set(refs(value, TEXT)))


def vt_slots(vt):
    n = 0
    while True:
        b = read(vt + 4 * n, 4)
        if len(b) < 4:
            return n
        d = struct.unpack_from("<I", b, 0)[0]
        if d == 0 or not in_text(d):
            return n
        n += 1


def vt_read(vt, n):
    return [struct.unpack_from("<I", read(vt + 4 * i, 4), 0)[0] for i in range(n)]


def locate(name):
    """类名 -> (td, [(col, offset, vt, slots)], text_refs)；TD/COL/vt-4 三级字节链验证。"""
    res = []
    for prefix in (b".?AV", b".?AU"):
        pat = prefix + name.encode() + b"@@\x00"
        for o in find_all(pat, DATA[3], DATA[3] + DATA[4]):
            nv = off_va(o)
            td = nv - 8
            cols = []
            for ref in refs_wide(td):
                col = ref - 12
                if len(read(col, 4)) < 4 or struct.unpack_from("<I", read(col, 4), 0)[0] != 0:
                    continue
                obj_off = struct.unpack_from("<I", read(col + 4, 4), 0)[0]
                for vref in refs_wide(col):
                    cols.append((col, obj_off, vref + 4, vt_slots(vref + 4)))
            trefs = []
            for c in cols:
                trefs += refs_text(c[2])
            res.append({"td": td, "cols": cols, "text_refs": sorted(set(trefs))})
    return res


VT = {}
COLS = {}
TREFS = {}
for nm in ["CGlueButtonWar3", "CGlueTextButtonWar3", "CGlueCheckBoxWar3",
           "CGluePopupMenuWar3", "CGlueEditBoxWar3", "CGlueToolTipWar3",
           "CSimpleGlueFrame", "CScreenFrame",
           "CControl", "CFrame", "CSimpleFrame", "CListBoxWar3", "CGlueMgr"]:
    hits = locate(nm)
    ck("rtti-hit:" + nm, len(hits) >= 1 and bool(hits[0]["cols"]))
    h = hits[0]
    TREFS[nm] = h["text_refs"]
    for col, o, vt, slots in h["cols"]:
        COLS.setdefault(nm, []).append((col, o, vt, slots))
        if o == 0 and nm not in VT:
            VT[nm] = (vt, slots)

EXPECT_MAIN = {
    "CGlueButtonWar3": (0x6F975D40, 68), "CGlueTextButtonWar3": (0x6F975E7C, 68),
    "CGlueCheckBoxWar3": (0x6F977A44, 68), "CGluePopupMenuWar3": (0x6F975FB8, 68),
    "CGlueEditBoxWar3": (0x6F9760F4, 69), "CGlueToolTipWar3": (0x6F9773B8, 58),
    "CSimpleGlueFrame": (0x6F95CE64, 27), "CScreenFrame": (0x6F95D2E4, 57),
    "CControl": (0x6F95CBF4, 68), "CFrame": (0x6F95A760, 57),
    "CSimpleFrame": (0x6F95C8A4, 27), "CListBoxWar3": (0x6F976390, 95),
    "CGlueMgr": (0x6F97C3F8, 57),
}
for nm, (vt, n) in EXPECT_MAIN.items():
    ck("main-vt:%s" % nm, VT.get(nm) == (vt, n))

EXPECT_SEC = {  # 次表（offset 0xb4，9 槽）
    "CGlueButtonWar3": 0x6F975E54, "CGlueTextButtonWar3": 0x6F975F90,
    "CGlueCheckBoxWar3": 0x6F977B58, "CGluePopupMenuWar3": 0x6F9760CC,
    "CGlueEditBoxWar3": 0x6F97620C, "CGlueToolTipWar3": 0x6F9774A4,
    "CScreenFrame": 0x6F95D3CC, "CControl": 0x6F95CD08, "CFrame": 0x6F95A848,
}
for nm, vt in EXPECT_SEC.items():
    got = [c for c in COLS.get(nm, []) if c[1] == 0xB4]
    ck("sec-vt:%s" % nm, bool(got) and got[0][2] == vt and got[0][3] == 9)

# 写入点（vtable 在 .text 的 dword 引用=构造/析构候选）
EXPECT_TREFS = {
    "CGlueButtonWar3": [0x6F288714, 0x6F288720, 0x6F28993B, 0x6F289945],
    "CGlueTextButtonWar3": [0x6F288814, 0x6F288820, 0x6F289A3B, 0x6F289A45],
    "CGlueCheckBoxWar3": [0x6F288754, 0x6F288760, 0x6F28997B, 0x6F289985],
    "CGluePopupMenuWar3": [0x6F2887D4, 0x6F2887E0, 0x6F2899FB, 0x6F289A05],
    "CGlueEditBoxWar3": [0x6F288796, 0x6F2887A2, 0x6F2899BB, 0x6F2899C5],
    "CGlueToolTipWar3": [0x6F28888C, 0x6F288892, 0x6F289A9B, 0x6F289AA5],
    "CSimpleGlueFrame": [0x6F0C176C, 0x6F0C17FB],
    "CScreenFrame": [0x6F0C9C28, 0x6F0C9C32, 0x6F0C9D4B, 0x6F0C9D55],
}
for nm, expect in EXPECT_TREFS.items():
    ck("text-refs:%s" % nm, TREFS.get(nm) == expect)

# 基线槽值（活档直读等价，E-0101/E-0074 已登八槽）
cc_vt, cc_n = VT["CControl"]
CC = vt_read(cc_vt, cc_n)
ck("ccontrol-slot2", CC[2] == 0x6F056AF0)
ck("ccontrol-slot7", CC[7] == 0x6F09D000)
ck("ccontrol-slot60", CC[60] == 0x6F0BEFD0)
ck("ccontrol-slot61", CC[61] == 0x6F0BF010)
ck("ccontrol-slot66", CC[66] == 0x6F0BF4F0)
CF = vt_read(*VT["CFrame"])
CSF = vt_read(*VT["CSimpleFrame"])
SCR = vt_read(*VT["CScreenFrame"])

# 覆写集（对正确父表）
def diff(cls, parent_slots, pn):
    vt, n = VT[cls]
    sl = vt_read(vt, n)
    m = min(n, len(parent_slots))
    d = [i for i in range(m) if sl[i] != parent_slots[i]]
    ext = list(range(len(parent_slots), n))
    return sl, d, ext

BUT = diff("CGlueButtonWar3", CC, "CControl")[1:]
ck("ovr-Button", BUT == ([1, 3, 10, 34, 35, 59, 62, 63, 66], []))
TB = diff("CGlueTextButtonWar3", CC, "CControl")[1:]
ck("ovr-TextButton", TB == ([1, 3, 10, 34, 35, 59, 60, 62, 63, 66], []))
CB = diff("CGlueCheckBoxWar3", CC, "CControl")[1:]
ck("ovr-CheckBox", CB == ([1, 3, 27, 34, 35, 59, 62, 63, 66], []))
PM = diff("CGluePopupMenuWar3", CC, "CControl")[1:]
ck("ovr-PopupMenu", PM == ([1, 3, 14, 21, 26, 27, 34, 35, 50, 60, 66], []))
EB = diff("CGlueEditBoxWar3", CC, "CControl")[1:]
ck("ovr-EditBox", EB == ([1, 3, 11, 14, 15, 16, 20, 21, 22, 24, 25, 26, 27, 34, 35,
                          39, 40, 43, 44, 49, 60, 66], [68]))
TT = diff("CGlueToolTipWar3", CF, "CFrame")[1:]
ck("ovr-ToolTip", TT == ([1, 25], [57]))
SG = diff("CSimpleGlueFrame", CSF, "CSimpleFrame")[1:]
ck("ovr-SimpleGlueFrame", SG == ([0, 2, 5, 14, 20, 21, 23, 24, 25, 26], []))
SCR_d = [i for i in range(57) if SCR[i] != CF[i]]
ck("ovr-ScreenFrame", SCR_d == [1, 11, 27, 28, 29])
MGR = vt_read(*VT["CGlueMgr"])
MGR_d = [i for i in range(57) if MGR[i] != SCR[i]]
ck("ovr-GlueMgr-vs-ScreenFrame", MGR_d == [1, 11, 12])
# ToolTip 槽值与 CFrame 逐槽对合（非 CControl 直系的字节证据）
tip_sl = vt_read(*VT["CGlueToolTipWar3"])
same_cf = sum(1 for i in range(57) if tip_sl[i] == CF[i])
same_cc = sum(1 for i in range(57) if tip_sl[i] == CC[i])
ck("tooltip-follows-CFrame", same_cf == 55 and same_cc == 35)

# 派生表（E-0030 数据面复读）
def cstr(va, cap=64):
    o = va_off(va)
    if o is None:
        return None
    e = blob.find(b"\0", o, o + cap)
    return blob[o:e if e >= 0 else o + cap].decode("latin1", "replace")

DERIVED = []
for i in range(7):
    va = 0x6F9517E8 + i * 0x10
    w = struct.unpack("<4I", read(va, 0x10))
    DERIVED.append((cstr(w[0]), cstr(w[1]), w[2], w[3]))
ck("derived-row0", DERIVED[0] == ("GLUEBUTTON", "BUTTON", 0x6F025F10, 0))
ck("derived-row1", DERIVED[1] == ("GLUETEXTBUTTON", "TEXTBUTTON", 0x6F025F90, 0))
ck("derived-row2", DERIVED[2] == ("GLUECHECKBOX", "CHECKBOX", 0x6F026010, 0))
ck("derived-row3", DERIVED[3] == ("GLUEPOPUPMENU", "POPUPMENU", 0x6F026090, 0))
ck("derived-row4", DERIVED[4] == ("GLUEEDITBOX", "EDITBOX", 0x6F026110, 0))
ck("derived-row5", DERIVED[5] == ("SLASHCHATBOX", "EDITBOX", 0x6F025E00, 0))
ck("derived-row6", DERIVED[6] == ("TIMERTEXT", "TEXT", 0x6F025E90, 0))
ck("derived-base-strings", [d[1] for d in DERIVED[:5]] ==
   ["BUTTON", "TEXTBUTTON", "CHECKBOX", "POPUPMENU", "EDITBOX"])

# 基构造体 vtable 写入点 -> 基类 RTTI 名（零桥字节链）
def col_name_of_vt(vt):
    col = struct.unpack_from("<I", read(vt - 4, 4), 0)[0]
    if len(read(col, 4)) < 4 or struct.unpack_from("<I", read(col, 4), 0)[0] != 0:
        return None
    td = struct.unpack_from("<I", read(col + 12, 4), 0)[0]
    return cstr(td + 8, 48)

BASE_BASES = {
    0x6F0AAAC0: "CButtonFrame", 0x6F0B2010: "CTextButtonFrame",
    0x6F0AC180: "CCheckBox", 0x6F0B37D0: "CPopupMenu",
    0x6F0AE290: "CEditBox", 0x6F0B8C00: "CSimpleFrame",
}
BASE_CLASS_NAMES = {}
rdata_scan = {}
_rlo, _rhi = RDATA[1], RDATA[1] + max(RDATA[2], RDATA[4])
_dlo, _dhi = DATA[1], DATA[1] + max(DATA[2], DATA[4])
for o in range(RDATA[3], RDATA[3] + RDATA[4] - 4, 4):
    va = off_va(o)
    col = struct.unpack_from("<I", blob, o)[0]
    if not ((_rlo <= col < _rhi) or (_dlo <= col < _dhi)):
        continue
    co = va_off(col)
    if co is None or struct.unpack_from("<I", blob, co)[0] != 0:
        continue
    td = struct.unpack_from("<I", blob, co + 12)[0]
    to = va_off(td)
    if to is None:
        continue
    nm = blob[to + 8:to + 8 + 40]
    if nm.startswith(b".?AV"):
        rdata_scan[va + 4] = nm.split(b"@@")[0][4:].decode("latin1")
for fn, want in BASE_BASES.items():
    found = None
    for vt, nm in rdata_scan.items():
        if nm != want:
            continue
        for site in refs_text(vt):
            if fn <= site < fn + 0x140:
                found = vt
                break
        if found:
            break
    BASE_CLASS_NAMES[fn] = found
    ck("base-class:%s" % want, found is not None)

# ---------------- raw 消费 ----------------
def load(fname):
    d = json.loads((RAW / fname).read_text(encoding="utf-8"))
    txt = d["results"][0]["result"]["content"][0]["text"]
    inner = json.loads(txt)
    subj = inner["subject"]["digest"]["sha256"]
    return inner, subj

def load_each(fname):
    """results[] 逐项（resolve/xrefs 多调用 job）。"""
    d = json.loads((RAW / fname).read_text(encoding="utf-8"))
    out = []
    for r in d["results"]:
        inner = json.loads(r["result"]["content"][0]["text"])
        out.append(inner)
    return out

RAWSHA = {}
BODIES = {}
for f in RAWS[1:4]:
    inner, subj = load(f)
    RAWSHA[f] = (inner, subj)
    ck("subject:%s" % f, subj == GAME_SHA)
    for it in inner["normalized_result"]["items"]:
        BODIES[it["address"]] = it
        ck("body-ok:%s" % it["address"],
           it["status"] == "ok" and bool((it.get("pseudocode") or "").strip()))

RESOLVES = load_each(RAWS[0])
ck("subject:%s" % RAWS[0], RESOLVES[0]["subject"]["digest"]["sha256"] == GAME_SHA)
SITE2FN = {}
for inner in RESOLVES:
    nr = inner["normalized_result"]
    if not isinstance(nr, dict) or "query_address" not in nr:
        continue
    q, p = nr["query_address"], nr.get("procedure", {})
    ck("resolve-found:%s" % q, nr.get("found") is True)
    SITE2FN[int(q, 16)] = (p.get("address"), p.get("name"))
ck("resolve-count", len(SITE2FN) == 30)
EXPECT_SITES = {
    0x6F288714: "0x6f288700", 0x6F288720: "0x6f288700",
    0x6F28993B: "0x6f289930", 0x6F289945: "0x6f289930",
    0x6F288814: "0x6f288800", 0x6F288820: "0x6f288800",
    0x6F289A3B: "0x6f289a30", 0x6F289A45: "0x6f289a30",
    0x6F288754: "0x6f288740", 0x6F288760: "0x6f288740",
    0x6F28997B: "0x6f289970", 0x6F289985: "0x6f289970",
    0x6F2887D4: "0x6f2887c0", 0x6F2887E0: "0x6f2887c0",
    0x6F2899FB: "0x6f2899f0", 0x6F289A05: "0x6f2899f0",
    0x6F288796: "0x6f288780", 0x6F2887A2: "0x6f288780",
    0x6F2899BB: "0x6f2899b0", 0x6F2899C5: "0x6f2899b0",
    0x6F28888C: "0x6f288840", 0x6F288892: "0x6f288840",
    0x6F289A9B: "0x6f289a70", 0x6F289AA5: "0x6f289a70",
    0x6F0C176C: "0x6f0c1730", 0x6F0C17FB: "0x6f0c17d0",
    0x6F0C9C28: "0x6f0c9bf0", 0x6F0C9C32: "0x6f0c9bf0",
    0x6F0C9D4B: "0x6f0c9d20", 0x6F0C9D55: "0x6f0c9d20",
}
for site, fn in EXPECT_SITES.items():
    got = SITE2FN.get(site)
    ck("site-owner:%06x" % site, bool(got) and got[0] == fn)

FAC_INNER = RESOLVES[-1]
ck("subject:e108a-factories", FAC_INNER["subject"]["digest"]["sha256"] == GAME_SHA)
FACS = {}
for it in FAC_INNER["normalized_result"]["items"]:
    pc = it.get("pseudocode") or ""
    m = re.search(r"Ordinal_401\(0x([0-9a-fA-F]+),", pc)
    h = re.search(r"Glue/([A-Za-z0-9_]+\.h)", pc)
    calls = re.findall(r"(FUN_6f28[0-9a-f]{4})\(", pc)
    FACS[it["address"]] = (m.group(1) if m else None, h.group(1) if h else None, calls)
ck("fac-GLUEBUTTON", FACS.get("0x6f025f10") == ("1e8", "CGlueButtonWar3.h", ["FUN_6f288700"]))
ck("fac-GLUETEXTBUTTON", FACS.get("0x6f025f90") == ("1fc", "CGlueTextButtonWar3.h", ["FUN_6f288800"]))
ck("fac-GLUECHECKBOX", FACS.get("0x6f026010") == ("1f0", "CGlueCheckBoxWar3.h", ["FUN_6f288740"]))
ck("fac-GLUEPOPUPMENU", FACS.get("0x6f026090") == ("1fc", "CGluePopupMenuWar3.h", ["FUN_6f2887c0"]))
ck("fac-GLUEEDITBOX", FACS.get("0x6f026110") == ("278", "CGlueEditBoxWar3.h", ["FUN_6f288780"]))
ck("fac-SLASHCHATBOX", FACS.get("0x6f025e00") == ("2a4", "CSlashChatBox.h", ["FUN_6f288fa0"]))
ck("fac-TIMERTEXT", FACS.get("0x6f025e90") == ("278", "CTimerTextFrame.h", ["FUN_6f289140"]))

def has(addr, *subs):
    pc = (BODIES[addr].get("pseudocode") or "") if addr in BODIES else ""
    return all(s in pc for s in subs)

def lacks(addr, s):
    pc = (BODIES[addr].get("pseudocode") or "") if addr in BODIES else ""
    return s not in pc

# 构造/析构面
ck("ctor-Button", has("0x6f288700", "FUN_6f0aaac0(param_1,0,0)", "CGlueButtonWar3::vftable",
                      "in_ECX[0x2d] = CGlueButtonWar3::vftable;", "in_ECX[0x79] = 0;"))
ck("ctor-TextButton", has("0x6f288800", "FUN_6f0b2010(param_1,0,0)", "CGlueTextButtonWar3::vftable",
                          "in_ECX[0x7e] = 0;"))
ck("ctor-CheckBox", has("0x6f288740", "FUN_6f0ac180(param_1,0,0)", "CGlueCheckBoxWar3::vftable",
                        "in_ECX[0x7b] = 0;"))
ck("ctor-PopupMenu", has("0x6f2887c0", "FUN_6f0b37d0(param_1,0,0)", "CGluePopupMenuWar3::vftable",
                         "in_ECX[0x7e] = 0;"))
ck("ctor-EditBox", has("0x6f288780", "FUN_6f0ae290(param_1,0,0,0)", "CGlueEditBoxWar3::vftable",
                       "in_ECX[0x9d] = 0;"))
ck("ctor-ToolTip", has("0x6f288840", "FUN_6f0a0b80(param_1,0,0x251c)", "CGlueToolTipWar3::vftable",
                       "bnet-tooltip-background.blp", "bnet-tooltip-border.blp",
                       "Ordinal_401(0x1dc", "CGlueToolTipWar3.cpp", "FUN_6f0a4700(in_ECX,0,0)",
                       "in_ECX[0x5b] = uVar4;", "in_ECX[0x5c] = uVar4;",
                       "FUN_6f02a2f0(0)", "FUN_6f09ce60", "FUN_6f0bd750(puVar1,1)",
                       "FUN_6f0bd8a0(0,puVar1,0,0x3bc49ba6,0xbbc49ba6,1)"))
ck("ctor-SGF", has("0x6f0c1730", "FUN_6f0b8c00(param_1)", "CSimpleGlueFrame::vftable",
                   "in_ECX[0x49] = param_2;", "+ 0xb4) + 0x14))", "FUN_6f0bd750((int *)(param_2 + 0xb4),1)"))
ck("ctor-ScreenFrame", has("0x6f0c9bf0", "FUN_6f0a0b80(0,0,0)", "CScreenFrame::vftable",
                           "in_ECX[0x5a] = 0;", "in_ECX[0x5b] = 0;",
                           "FUN_6f771ab4(piVar4,4,4,&LAB_6f0c9f00,&LAB_6f0c9d00)"))
ck("dtor-Button", has("0x6f289930", "Ordinal_403(in_ECX[0x79],\"delete\",0xffffffff,0)", "FUN_6f0a9190()"))
ck("dtor-TextButton", has("0x6f289a30", "Ordinal_403(in_ECX[0x7e]", "FUN_6f0b2110()"))
ck("dtor-CheckBox", has("0x6f289970", "Ordinal_403(in_ECX[0x7b]", "FUN_6f0a9190()"))
ck("dtor-PopupMenu", has("0x6f2899f0", "Ordinal_403(in_ECX[0x7e]", "FUN_6f0b3aa0()"))
ck("dtor-EditBox", has("0x6f2899b0", "Ordinal_403(in_ECX[0x9d]", "FUN_6f0a9190()"))
ck("dtor-ToolTip", has("0x6f289a70", "DAT_6fbe5360", "FUN_6f0a0f00()"))
ck("dtor-SGF", has("0x6f0c17d0", "in_ECX[0x49] + 0xd8))(1", "FUN_6f0b8f30()"))
ck("dtor-ScreenFrame", has("0x6f0c9d20", "_eh_vector_destructor_iterator_(in_ECX + 0x5c,4,4",
                           "in_ECX[0x5a];", "in_ECX[0x5b];", "FUN_6f0a0f00()"))
ck("basector-ButtonFrame", has("0x6f0aaac0", "CButtonFrame::vftable", "FUN_6f0bddc0(param_1,param_2,param_3)",
                               "FUN_6f056af0(0x40060064,0x40060064,in_ECX)"))

# Button/CheckBox slot3（事件合成鼠标事件链）
ck("slot3-Button", has("0x6f0aac60", "0x40060064", "0x40090069", "0x201", "CMouseEvent::vftable",
                       "+ 0xec))", "FUN_6f0be3a0(1)", "FUN_6f09b470(param_1)"))
ck("slot3-CheckBox", has("0x6f0ac500", "0x40060064", "0x40090069", "CMouseEvent::vftable",
                         "+ 0xec))", "FUN_6f09b470(param_1)") and lacks("0x6f0ac500", "FUN_6f0be3a0"))
ck("slot3-PopupMenu", has("0x6f0b3c40", "0x40090064", "0x40090065", "0x40090066", "0x40090067",
                          "0x4009006a", "0x40130064", "FUN_6f0b3f80()", "FUN_6f0b3240()",
                          "FUN_6f0b36e0", "+ 0x1c))(1)", "FUN_6f09c6f0()", "+ 0x88))()", "+ 0x8c))()"))
ck("slot3-EditBox", has("0x6f0af340", "0x40090069", "0x400b0068", "FUN_6f09cca0(1,0,0)",
                        "+ 0x1fc) = *(undefined4 *)(param_1 + 0x24);", "FUN_6f0b0fc0()"))

# slot34/35 tooltip 挂接（5 控件串字段偏移）
ck("slot34-Button", has("0x6f297190", "FUN_6f0beac0()", "+ 0x1e4)", "FUN_6f29f460()"))
ck("slot34-TextButton", has("0x6f297250", "+ 0x1f8)", "FUN_6f29f460()"))
ck("slot34-CheckBox", has("0x6f2971c0", "+ 0x1ec)", "FUN_6f29f460()"))
ck("slot34-PopupMenu", has("0x6f297220", "+ 0x1f8)", "FUN_6f29f460()"))
ck("slot34-EditBox", has("0x6f2971f0", "+ 0x274)", "FUN_6f29f460()"))
for a in ("0x6f2973c0", "0x6f297400", "0x6f2973d0", "0x6f2973f0", "0x6f2973e0"):
    ck("slot35:%s" % a, has(a, "FUN_6f0beb10()", "FUN_6f292290()"))
ck("slot59-Button", has("0x6f296000", "FUN_6f33b500()", "return 1;"))
ck("slot59-TextButton", has("0x6f296030", "FUN_6f33b500()"))
ck("slot59-CheckBox", has("0x6f296010", "FUN_6f33bc20()", "FUN_6f0ac4b0(param_1)"))
ck("slot62-Button", has("0x6f0aab80", "DAT_6fbb9eb8", "FUN_6f18e390()", "+ 0xfc))"))
ck("slot62-CheckBox", has("0x6f0ac2f0", "DAT_6fbb9ebc", "+ 0xfc))"))
ck("slot63-Button", has("0x6f0aad60", "FUN_6f0bf210(param_1)", "DAT_6f95b2f4", "FUN_6f18e490"))
ck("slot63-CheckBox", has("0x6f0ac630", "s_Checked_6f95b848", "DAT_6f95b84c"))
ck("slot66-Button", has("0x6f0aadd0", "FUN_6f0bf4f0()", "FUN_6f0a3300()", "FUN_6f186590(uVar2,0)"))
ck("slot66-CheckBox", has("0x6f0ac700", "FUN_6f0bf4f0()", "+ 0x1e4)", "+ 0x1e8)",
                          "+ 0xd0))()", "+ 0xd4))()", "local_14[0] = 0x66;", "FUN_6f186590(iVar1,0)"))
ck("slot66-TextButton", has("0x6f0b2480", "FUN_6f0bf4f0()", "+ 0x1e4) + 0x108))"))
ck("slot60-TextButton", has("0x6f0b22d0", "FUN_6f0befd0(param_1)", "(param_1 & 4)",
                            "+ 0x10c))(uVar3)", "FUN_6f0be2d0(2)", "FUN_6f0bf2f0(2)"))
ck("slot60-PopupMenu", has("0x6f0b3f20", "FUN_6f0befd0(param_1)", "+ 0x1ec)", "+ 0x1e4)",
                           "+ 0x1e8)", "+ 0x10c))"))
ck("slot66-PopupMenu", has("0x6f0b4230", "FUN_6f0bf4f0()", "+ 0x1e8) + 0xd0))()", "+ 0x1e8) + 0xd4))()"))
ck("slot27-PopupMenu", has("0x6f0b3df0", "FUN_6f0ca010()", "FUN_6f0ca0f0(1,1)", "+ 500)",
                           "FUN_6f0c9b40", "FUN_6f09d2b0(in_ECX,0,0)", "FUN_6f0beb60()"))
ck("slot27-CheckBox", has("0x6f0ac5e0", "FUN_6f0be360(2)", "FUN_6f0bf2f0(2)", "DAT_6fbb9d98 == in_ECX",
                          "FUN_6f09cca0(0,0,0)", "FUN_6f0a3540()"))

# EditBox 键盘/IME/文本面
ck("slot21-EditBox", has("0x6f0af7b0", "case 0x43:", "case 0x58:", "case 0x56:", "0x200", "0x201",
                         "0x202", "0x204", "0x206", "0x209", "0x20a", "0x20b", "+ 0x108))()",
                         "FUN_6f0576f0()", "FUN_6f0af170()", "FUN_6f0aeb40()", "in_ECX[0x8d]", "in_ECX[0x8e]"))
ck("slot24-EditBox-IME", has("0x6f0af490", "ImmGetContext", "ImmGetCompositionStringA(pHVar2,0x800",
                             "ImmGetCompositionStringA(pHVar2,8", "MultiByteToWideChar",
                             "ImmReleaseContext", "0x281", "0x282", "in_ECX[0x96]", "in_ECX[0x97]"))
ck("slot68-EditBox-IME", has("0x6f0b1120", "ImmGetOpenStatus", "ImmGetConversionStatus", "GetACP()",
                             "case 0x3a4:", "case 0x3a8:", "case 0x3b5:", "case 0x3b6:",
                             "+ 0x20c)", "+ 0x208) = local_8 & 1;", "+ 0x260) + 0xd4))()"))
ck("slot27-EditBox", has("0x6f0af400", "Ordinal_403(*(int *)(in_ECX + 0x1e4),\"CEditBox.cpp\",0x5b5,0)"))
ck("slot66-EditBox", has("0x6f0b0a70", "\"CEditBox.cpp\",0x271", "\"CEditBox.cpp\",0x28d",
                         "\"CEditBox.cpp\",0x2f5", "FUN_6f17fb90", "FUN_6f0bd8a0(3,",
                         "FUN_6f0bd8a0(5,", "FUN_6f0bd8a0(6,in_ECX + 0x2d", "in_ECX[0x79]", "in_ECX[0x87]",
                         "in_ECX[0x8b]", "in_ECX[0x94] + 0xb4", "(iVar2 + 0x168) = local_24;"))
ck("slot43-EditBox", has("0x6f0afb20", "FUN_6f0b0260(1)", "FUN_6f0af1e0()", "+ 0x110))()",
                         "in_ECX[0x81] == 0", "in_ECX[0x98] + 0xd0))()"))
ck("slot11-EditBox", has("0x6f0afbe0", "+ 0x244)", "+ 0x240)", "+ 0x248)", "600)", "+ 0x2c) & 3"))

# ToolTip 行为面
ck("slot25-ToolTip", has("0x6f297bd0", "FUN_6f09baf0()", "+ 0x174) != 0", "+ 0x168) + 0x10))",
                         "0.8", "0.6", "FUN_6f0bcb50(1)", "FUN_6f0bd8a0(uVar3,", "+ 0xb4) + 0x18))",
                         "+ 0xb4) + 0x1c))"))
ck("slot57-ToolTip", has("0x6f2a17b0", "FUN_6f0a99e0(local_208,0x200,0)", "FUN_6f17fb90",
                         "local_20c = 0.22;", "FUN_6f0bd960", "in_ECX[0x5b] + 0xb4) + 0x1c))()",
                         "in_ECX[0x5d] = 1;", "+ 0x2c) & 3) == 0", "+ 100))()", "FUN_6f771125()"))
ck("slot1-ToolTip", has("0x6f28ac50", "FUN_6f289a70()"))

# SGF 委托面（owner=+0x124）
ck("sgf-slot0", has("0x6f0c1890", "FUN_6f0b99c0(param_1)", "+ 0x124) + 0xc) & 2) == 0",
                    "FUN_6f0b95d0(2,0xffffffff)", "FUN_6f0b9570(2)"))
ck("sgf-slot2", has("0x6f0c19c0", "FUN_6f0bd7e0(param_1)", "+ 0x124) + 0xb4) + 0x14))(param_1)"))
ck("sgf-slot5", has("0x6f0c1930", "CMouseEvent::vftable", "+ 0x124)", "+ 0x28))(&local_48,local_14)"))
for a in ("0x6f0c1910", "0x6f0c1920"):
    ck("sgf-forward:%s" % a, has(a, "+ 0x124) +"))
ck("sgf-slot20", has("0x6f0c1910", "+ 0x124) + 0x38))()"))
ck("sgf-slot21", has("0x6f0c1920", "+ 0x124) + 0x3c))()"))
ck("sgf-slot23", has("0x6f0c1870", "+ 0x124) + 0x2c) & 3) == 0", "+ 0xd0))()", "return 1;"))
ck("sgf-slot24", has("0x6f0c1a00", "+ 0x90) != 0", "+ 0x6c) == 0", "+ 0x94) != 0", "+ 0xd4))()"))

# CScreenFrame 面
ck("csf-slot11", has("0x6f0ca3c0", "FUN_6f0a2300(param_1,param_2,param_3)", "FUN_6f0566d0(0x40160064)",
                     "_DAT_6fb6652c = param_1;", "_DAT_6fb66524 = 0x40160064;",
                     "(*in_ECX + 0x10))(&PTR_vftable_6fb6651c)"))
ck("csf-slot27", has("0x6f0ca340", "FUN_6f0a1f40()", "DAT_6fbba11c == in_ECX", "DAT_6fbba11c = 0;",
                     "+ 0x168)", "+ 0x16c)", "+ 0x170)"))
ck("csf-slot28", has("0x6f0ca310", "DAT_6fbba11c = in_ECX;", "FUN_6f0bd630(0)"))
ck("csf-slot29", has("0x6f0ca330", "DAT_6fbba11c = 0;"))

# e108e xrefs + e108f 归属
XR = load_each(RAWS[4])
ck("subject:%s" % RAWS[4], XR[0]["subject"]["digest"]["sha256"] == GAME_SHA)
NAMES_XR = ["Button", "CheckBox", "EditBox", "PopupMenu", "TextButton", "ToolTip", "SGF", "CScreenFrame"]
XREFS = {}
for inner, nm in zip(XR, NAMES_XR):
    nr = inner["normalized_result"]
    XREFS[nm] = [str(x) for x in nr] if isinstance(nr, list) else []
ck("xref-Button", XREFS["Button"] == ["0x6f025f5f", "0x6f2938eb"])
ck("xref-CheckBox", XREFS["CheckBox"] == ["0x6f02605f"])
ck("xref-EditBox", XREFS["EditBox"] == ["0x6f02615f"])
ck("xref-PopupMenu", XREFS["PopupMenu"] == ["0x6f0260df"])
ck("xref-TextButton", XREFS["TextButton"] == ["0x6f025fdf"])
ck("xref-ToolTip", XREFS["ToolTip"] == ["0x6f29f4cc"])
ck("xref-SGF", XREFS["SGF"] == ["0x6f095d7c", "0x6f39018b", "0x6f3902bb", "0x6f393627"])
ck("xref-ScreenFrame", XREFS["CScreenFrame"] == ["0x6f0c9feb", "0x6f2a78f4", "0x6f349fd5"])

OW = load_each(RAWS[5])
ck("subject:%s" % RAWS[5], OW[0]["subject"]["digest"]["sha256"] == GAME_SHA)
OWN = {}
for inner in OW:
    nr = inner["normalized_result"]
    if not isinstance(nr, dict) or "query_address" not in nr:
        continue
    OWN[nr["query_address"]] = (nr.get("procedure", {}).get("address"), nr.get("found"))
ck("owner-count", len(OWN) == 9)
for q, fn in [("0x6f2938eb", "0x6f293890"), ("0x6f29f4cc", "0x6f29f460"),
              ("0x6f095d7c", "0x6f095cb0"), ("0x6f39018b", "0x6f3900a0"),
              ("0x6f3902bb", "0x6f3901d0"), ("0x6f393627", "0x6f393530"),
              ("0x6f0c9feb", "0x6f0c9fa0"), ("0x6f2a78f4", "0x6f2a78c0"),
              ("0x6f349fd5", "0x6f349fa0")]:
    ck("owner:%s" % q, OWN.get(q) == (fn, True))

# ---------------- 摘要生成 ----------------
def fns(*addrs):
    return " ".join(BODIES[a]["procedure"]["name"] for a in addrs if a in BODIES)

raw_hash_lines = []
for f in RAWS:
    h = hashlib.sha256((RAW / f).read_bytes()).hexdigest()
    raw_hash_lines.append("  %s  sha256 %s" % (f, h))

VT_LINE = {}
for nm in ["CGlueButtonWar3", "CGlueTextButtonWar3", "CGlueCheckBoxWar3",
           "CGluePopupMenuWar3", "CGlueEditBoxWar3", "CGlueToolTipWar3",
           "CSimpleGlueFrame", "CScreenFrame"]:
    vt, n = VT[nm]
    sec = [c for c in COLS[nm] if c[1] == 0xB4]
    VT_LINE[nm] = ("主 vt 0x%08x（%d 槽）次 vt 0x%08x（0xb4 处 9 槽）" % (vt, n, sec[0][2])
        if sec else "主 vt 0x%08x（%d 槽）无次表（单继承 CSimpleFrame 形）" % (vt, n))

OVR_LINE = {
    "CGlueButtonWar3": "覆写槽 {1,3,10,34,35,59,62,63,66}",
    "CGlueTextButtonWar3": "覆写槽 {1,3,10,34,35,59,60,62,63,66}",
    "CGlueCheckBoxWar3": "覆写槽 {1,3,27,34,35,59,62,63,66}",
    "CGluePopupMenuWar3": "覆写槽 {1,3,14,21,26,27,34,35,50,60,66}",
    "CGlueEditBoxWar3": "覆写槽 {1,3,11,14,15,16,20,21,22,24,25,26,27,34,35,39,40,43,44,49,60,66}+扩展槽68",
    "CGlueToolTipWar3": "对 CFrame 覆写槽 {1,25}+扩展槽57（非 CControl 直系：0..56 槽 55/57 与 CFrame 逐槽同值）",
    "CSimpleGlueFrame": "对 CSimpleFrame 覆写槽 {0,2,5,14,20,21,23,24,25,26}",
    "CScreenFrame": "对 CFrame 覆写槽 {1,11,27,28,29}",
}

L = []
L.append("E-0108 F-CTRL glue 控件族静态契约（probe_e0108_ctrl_family.py 产出，零桥本地解码 + 共享桥 6 raw）")
L.append("目标: Game.dll sha256 %s" % GAME_SHA)
L.append("")
L.append("== 0. 输入 raw（spool 原名入库，哈希探针实算） ==")
L.extend(raw_hash_lines)
L.append("")
GLUE_ROW = {"CGlueButtonWar3": 0, "CGlueTextButtonWar3": 1, "CGlueCheckBoxWar3": 2,
            "CGluePopupMenuWar3": 3, "CGlueEditBoxWar3": 4}
L.append("== 1. 家族总表（零桥 RTTI 反向链 TD->COL->vt，三级字节链验证） ==")
L.append("类                     对象大小  主表/次表                          父类(字节链)      创建路径")
sz = {"CGlueButtonWar3": "0x1e8", "CGlueTextButtonWar3": "0x1fc", "CGlueCheckBoxWar3": "0x1f0",
      "CGluePopupMenuWar3": "0x1fc", "CGlueEditBoxWar3": "0x278", "CGlueToolTipWar3": "未独立分配(嵌入 CPlayerSlot)",
      "CSimpleGlueFrame": "未在本刀工厂/调用面(创建方 FUN_6f095cb0/6f3900a0/6f3901d0/6f393530)",
      "CScreenFrame": "作为 CGlueMgr 基类子对象(创建方 FUN_6f2a78c0=CGlueMgr ctor/6f0c9fa0/6f349fa0)"}
par = {"CGlueButtonWar3": "CButtonFrame", "CGlueTextButtonWar3": "CTextButtonFrame",
       "CGlueCheckBoxWar3": "CCheckBox", "CGluePopupMenuWar3": "CPopupMenu",
       "CGlueEditBoxWar3": "CEditBox", "CGlueToolTipWar3": "CFrame",
       "CSimpleGlueFrame": "CSimpleFrame", "CScreenFrame": "CFrame"}
mk = {"CGlueButtonWar3": "工厂 0x6f025f10+第二创建点 FUN_6f293890",
      "CGlueTextButtonWar3": "工厂 0x6f025f10 区 0x6f025f90（唯一调用点）",
      "CGlueCheckBoxWar3": "工厂 0x6f026010（唯一）", "CGluePopupMenuWar3": "工厂 0x6f026090（唯一）",
      "CGlueEditBoxWar3": "工厂 0x6f026110（唯一）", "CGlueToolTipWar3": "FUN_6f29f460（含 ctor 唯一调用点 0x6f29f4cc）",
      "CSimpleGlueFrame": "FUN_6f095cb0/6f3900a0/6f3901d0/6f393530", "CScreenFrame": "FUN_6f2a78c0/6f0c9fa0/6f349fa0"}
for nm in ["CGlueButtonWar3", "CGlueTextButtonWar3", "CGlueCheckBoxWar3",
           "CGluePopupMenuWar3", "CGlueEditBoxWar3", "CGlueToolTipWar3",
           "CSimpleGlueFrame", "CScreenFrame"]:
    L.append("%-20s %-9s %s" % (nm, sz[nm], VT_LINE[nm]))
    ri = GLUE_ROW.get(nm)
    src = ("派生表 row%d 工厂 0x%08x" % (ri, DERIVED[ri][2]) if ri is not None
           else "创建点: %s" % mk[nm])
    L.append("%-20s 父类=%s（基构造体体内写 %s::vftable，字节链 TD/COL 验证）；%s；%s"
             % ("", par[nm], par[nm], src, OVR_LINE[nm]))
L.append("")
L.append("== 2. 派生表 0x6f9517e8（FDF 类型 -> GLUE 变体工厂，行 {名串,基名串,工厂,0}×0x10） ==")
for i, (n0, n1, fac, z) in enumerate(DERIVED):
    L.append("row%d @0x%08x: %-14s <- %-10s 工厂 0x%08x（尾=%d）" % (i, 0x6F9517E8 + i * 0x10, n0, n1, fac, z))
L.append("工厂体形态（e108a 伪码）：Ordinal_401(大小,\"…Glue/<类名>.h\",行,0,cookie) 分配 -> 构造调用")
L.append("  GLUEBUTTON=0x1e8/CGlueButtonWar3.h:0x22->FUN_6f288700；GLUETEXTBUTTON=0x1fc/CGlueTextButtonWar3.h:0x22->FUN_6f288800；")
L.append("  GLUECHECKBOX=0x1f0/CGlueCheckBoxWar3.h:0x20->FUN_6f288740；GLUEPOPUPMENU=0x1fc/CGluePopupMenuWar3.h:0x1f->FUN_6f2887c0；")
L.append("  GLUEEDITBOX=0x278/CGlueEditBoxWar3.h:0x1f->FUN_6f288780；邻行 SLASHCHATBOX=0x2a4/CSlashChatBox.h->FUN_6f288fa0、TIMERTEXT=0x278/CTimerTextFrame.h->FUN_6f289140。")
L.append("创建路径闭合（e108e/f）：CheckBox/EditBox/PopupMenu/TextButton ctor 全库唯一调用点=各自工厂内；")
L.append("  Button 第二创建点 0x6f2938eb∈FUN_6f293890；ToolTip ctor 唯一调用点 0x6f29f4cc∈FUN_6f29f460；")
L.append("  SGF 4 调用点∈FUN_6f095cb0/6f3900a0/6f3901d0/6f393530；CScreenFrame 3 调用点∈FUN_6f0c9fa0/6f2a78c0(CGlueMgr ctor)/6f349fa0。")
L.append("")
L.append("== 3. 构造/析构契约（e108b 伪码摘录级） ==")
L.append("[Button] ctor FUN_6f288700: `FUN_6f0aaac0(param_1,0,0); *in_ECX=CGlueButtonWar3::vftable; in_ECX[0x2d]=…vftable(+0xb4); in_ECX[0x79]=0(+0x1e4 尾清)`")
L.append("  dtor FUN_6f289930: 复写双 vt + `Ordinal_403(in_ECX[0x79],\"delete\",…)` 释放 +0x1e4 堆成员 + FUN_6f0a9190 基清理")
L.append("[TextButton] ctor FUN_6f288800: 基 FUN_6f0b2010(0,0)，尾清 +0x1f8；dtor FUN_6f289a30 同构 + FUN_6f0b2110")
L.append("[CheckBox] ctor FUN_6f288740: 基 FUN_6f0ac180(0,0)，尾清 +0x1ec；dtor FUN_6f289970 + FUN_6f0a9190")
L.append("[PopupMenu] ctor FUN_6f2887c0: 基 FUN_6f0b37d0(0,0)，尾清 +0x1f8；dtor FUN_6f2899f0 + FUN_6f0b3aa0")
L.append("[EditBox] ctor FUN_6f288780: 基 FUN_6f0ae290(0,0,0)，尾清 +0x274；dtor FUN_6f2899b0 + FUN_6f0a9190")
L.append("[ToolTip] ctor FUN_6f288840: 基 `FUN_6f0a0b80(param_1,0,0x251c)`（CFrame ctor 第三参=声音槽 0x251c，E-0055 槽表首值）；")
L.append("  +0x168=0/+0x178=1；`Ordinal_401(0x1dc,\"…CGlueToolTipWar3.cpp\",0x28)` 分配 -> FUN_6f0a4700（CBackdropFrame ctor）存 +0x170；")
L.append("  FUN_6f0a9560(0) 存 +0x16c（文本件）；`FUN_6f0a62a0(\"UI\\\\widgets\\\\BattleNet\\\\bnet-tooltip-background.blp\",0xff,1,\"…bnet-tooltip-border.blp\",1)`；")
L.append("  背景件 +0x1b8=0x3c03126f(0.01f)/+0x1c8..0x1d4=0x3af9096c(0.0012f)/+0x1d8=1；偏好读 FUN_6f02a2f0(0)->FUN_6f324ad0->FUN_6f09ce60 字号；")
L.append("  装配 FUN_6f0bd750(+0xb4,1)+FUN_6f0bd8a0(0,+0xb4,0,0x3bc49ba6,-0xbc…,1)。dtor FUN_6f289a70: 释放全局 DAT_6fbe5360（活动 tooltip 引用计数件）+ CFrame dtor FUN_6f0a0f00")
L.append("[SGF] ctor FUN_6f0c1730(this,owner): 基 FUN_6f0b8c00；单 vt 写 +0（无 0xb4 次=CSimpleFrame 形）；+0x124=owner；")
L.append("  owner(+0xb4 件)->vt+0x14 虚调 + FUN_6f0bd750(owner+0xb4,1)。dtor FUN_6f0c17d0: `owner->vt+0xd8)(1)`（槽54 卸载通知）+ CSimpleFrame dtor FUN_6f0b8f30")
L.append("[CScreenFrame] ctor FUN_6f0c9bf0: 基 `FUN_6f0a0b80(0,0,0)`（声音槽 0=无）；双 vt 写 +0/+0xb4；+0x168/+0x16c=0；")
L.append("  `FUN_6f771ab4(this+0x170,4,4,&LAB_6f0c9f00,&LAB_6f0c9d00)`=4×4B 声音句柄数组（+0x170..+0x17c）带 ctor/dtor thunk；+0xc/+0x10 旗标 |=1。")
L.append("  dtor FUN_6f0c9d20: `_eh_vector_destructor_iterator_(this+0x5c,4,4,…)`（即 +0x170 数组）+ 释放 +0x16c/+0x168 + FUN_6f0a0f00")
L.append("[基类链字节证] 基构造体体内 vtable 写入（本地 .rdata RTTI 扫描，site∈[ctor,ctor+0x140]）：")
for fn, want in BASE_BASES.items():
    L.append("  FUN_%07x 体内写 %s::vftable（vt 0x%08x）" % (fn, want, BASE_CLASS_NAMES[fn]))
L.append("  且 FUN_6f0aaac0 体：`FUN_6f0bddc0(param_1,param_2,param_3); *in_ECX=CButtonFrame::vftable; … FUN_6f056af0(0x40060064,0x40060064,in_ECX)`")
L.append("  —— CButtonFrame ctor 即以类别键 0x40060064 把 self 注册进控件观察者表（槽2 原语 FUN_6f056af0，E-0101/E-0115 同体）。")
L.append("")
L.append("== 4. vtable 槽位语义表（覆写槽；基值=活档父表直读） ==")
SLOT_SEM = [
 ("CGlueButtonWar3", [
  (1, "0x6f28ab60", "删 dtor 壳->FUN_6f289930"),
  (3, "0x6f0aac60", "事件分发：键 0x40060064 且 param+0x10∈{0x20,0x201} 或键 0x40090069 -> 栈上组 CMouseEvent{0,0,0xffffffff,…,0.5f,0.5f} -> 虚调 vt+0xec(槽59)；FUN_6f0be3a0(1) 状态写；其余键 -> 基 FUN_6f09b470"),
  (10, "0x6f297d80", "尾跳基 FUN_6f0a35b0"),
  (34, "0x6f297190", "按下：基 FUN_6f0beac0；tooltip 串(+0x1e4)非空 -> FUN_6f29f460 起 tooltip"),
  (35, "0x6f2973c0", "抬起：基 FUN_6f0beb10 + FUN_6f292290（tooltip 撤）"),
  (59, "0x6f296000", "点击音 FUN_6f33b500（E-0064 同址）+ 返 1"),
  (62, "0x6f0aab80", "懒取共享贴图 DAT_6fbb9eb8=FUN_6f18e390() -> vt+0xfc(槽63) 安装"),
  (63, "0x6f0aad60", "基 FUN_6f0bf210 + 名表 DAT_6f95b2f4 逐项 FUN_6f18e490 装状态贴图"),
  (66, "0x6f0aadd0", "基 FUN_6f0bf4f0（E-0101 可见性传播）；FUN_6f0a3300() 门 -> 位测 4/1/2/0x10 得态 1|2 -> FUN_6f186590(态,0)"),
 ]),
 ("CGlueTextButtonWar3", [
  (1, "0x6f28ac20", "删 dtor 壳->FUN_6f289a30"),
  (3, "0x6f0aac60", "同 Button（共享同址）"),
  (10, "0x6f297d90", "尾跳基 FUN_6f0a35b0"),
  (34, "0x6f297250", "按下+tooltip 串(+0x1f8) -> FUN_6f29f460"),
  (35, "0x6f297400", "抬起 + FUN_6f292290"),
  (59, "0x6f296030", "点击音 FUN_6f33b500 + 返 1"),
  (60, "0x6f0b22d0", "通知槽60 覆写：基 FUN_6f0befd0(delta)；delta&4 -> 由 +0x1e4 背景件 +0x208/+0x20c 与自身 +0x1e8/+0x1ec 重排 FUN_6f0a9fe0(x,y)；(+0x1e4 件)->vt+0x10c(槽67) 子项传播；位 2 -> FUN_6f0be2d0/FUN_6f0bf2f0"),
  (62, "0x6f0aab80", "同 Button 懒取（共享同址 DAT_6fbb9eb8）"),
  (63, "0x6f0aad60", "同 Button 名表（共享同址）"),
  (66, "0x6f0b2480", "基 FUN_6f0bf4f0 -> (+0x1e4 件)->vt+0x108(槽66) 上冒"),
 ]),
 ("CGlueCheckBoxWar3", [
  (1, "0x6f28ab90", "删 dtor 壳->FUN_6f289970"),
  (3, "0x6f0ac500", "同 Button 形（0x40060064/0x40090069 -> 槽59）但无 FUN_6f0be3a0 且 param 仅 0x20"),
  (27, "0x6f0ac5e0", "thunk：FUN_6f0be360(2)->FUN_6f0bf2f0(2)；焦点全局 DAT_6fbb9d98==this -> FUN_6f09cca0(0,0,0) 失焦；FUN_6f0a3540"),
  (34, "0x6f2971c0", "按下+tooltip 串(+0x1ec) -> FUN_6f29f460"),
  (35, "0x6f2973d0", "抬起 + FUN_6f292290"),
  (59, "0x6f296010", "复选音 FUN_6f33bc20 + FUN_6f0ac4b0(param)"),
  (62, "0x6f0ac2f0", "懒取共享贴图 DAT_6fbb9ebc（与 Button 各自缓存）-> 槽63"),
  (63, "0x6f0ac630", "基 + 名表 DAT_6f95b848（锚串 s_Checked）逐项 FUN_6f18e490"),
  (66, "0x6f0ac700", "基 FUN_6f0bf4f0；FUN_6f0a3300() 门：可见位选 +0x1e4(未选)/+0x1e8(已选) 子件 vt+0xd0(槽52 隐)/+0xd4(槽53 显)；否则声名组 {0x66|0x67,0x65|0x68,0x64} -> FUN_6f186590(n,0)"),
 ]),
 ("CGluePopupMenuWar3", [
  (1, "0x6f28abf0", "删 dtor 壳->FUN_6f2899f0"),
  (3, "0x6f0b3c40", "分发键族 {0x40090064,0x40090065,0x40090066,0x40090067,0x4009006a,0x40130064}；门=(内嵌件 this[0x7b]+0xb0)&3；0x40090066 param0/非0 -> vt+0x8c(槽35)/vt+0x88(槽34)；0x40090065 -> FUN_6f0b3240 选中号 -> FUN_6f0b36e0(idx)+FUN_6f0b3f80(收起)；激活路 vt+0x1c(槽7)(1)+FUN_6f09c6f0"),
  (14, "0x6f0b3e60", "命中：内嵌件(+0x1ec)+0xb0&3 门 + FUN_6f0bd460(光标点) -> 选中 FUN_6f0b36e0；FUN_6f0b3f80；返 1"),
  (21, "0x6f0b3e50", "取消：FUN_6f0b3f80 收起，返 1"),
  (26, "0x6f0b3e40", "基 FUN_6f0beba0 + FUN_6f0b3f80"),
  (27, "0x6f0b3df0", "FUN_6f0ca010 门 -> FUN_6f0ca0f0(1,1)（CScreenFrame 声音槽获取，E-0055）；this+0x1f4==0 -> FUN_6f0c9b40(+0x1ec 件)+FUN_6f09d2b0(this,0,0)；基 FUN_6f0beb60"),
  (34, "0x6f297220", "按下+tooltip 串(+0x1f8) -> FUN_6f29f460"),
  (35, "0x6f2973f0", "抬起 + FUN_6f292290"),
  (50, "0x6f0b3c30", "常返 1"),
  (60, "0x6f0b3f20", "基 FUN_6f0befd0；三子件 +0x1ec/+0x1e4/+0x1e8 逐个 vt+0x10c(槽67) 传播可见位"),
  (66, "0x6f0b4230", "FUN_6f0be360(1)==0 -> FUN_6f0b3f80+(+0x1e8 件)vt+0xd0+基；否则 (+0x1e8 件)+0x2c&3 -> vt+0xd4；基 FUN_6f0bf4f0"),
 ]),
 ("CGlueEditBoxWar3", [
  (1, "0x6f28abc0", "删 dtor 壳->FUN_6f2899b0"),
  (3, "0x6f0af340", "键 0x40090069 且可见位 1 -> FUN_6f09cca0(1,0,0)（焦点移交族，E-0061）+FUN_6f0b0260(1)+FUN_6f0af1e0（光标）；键 0x400b0068 -> this+0x1fc=事件+0x24（载荷直存）+FUN_6f0b0fc0"),
  (11, "0x6f0afbe0", "渲染前光标闪烁：基 FUN_6f0a3680；+0x248 使能 -> +0x244+=dt 对 +0x240 周期回卷；子件(this+600=+0x258)按 +0x2c&3 vt+0xd0/d4"),
  (14, "0x6f0afa70", "基 FUN_6f0bec20 + FUN_6f0b0260(1)；+0x1f8/+0x1fc=事件+0x24"),
  (15, "0x6f0afac0", "基 FUN_6f0bedf0；+0x1fc=事件+0x24；+0x200=0；光标子件(+600)vt+0xd4 显；+0x244=0；+0x248=(0<+0x240)"),
  (16, "0x6f0afab0", "尾跳基 FUN_6f0bedb0"),
  (20, "0x6f0af3b0", "可见位 0x40 -> 全选 FUN_6f0aebd0(+0x234,+0x238-+0x234,1,0)+FUN_6f0af1c0；FUN_6f0b0060(事件+0x10)=逐字符入"),
  (21, "0x6f0af7b0", "键盘主处理：非激活返 1；0x200 -> FUN_6f0aecb0+vt+0x108(槽66)；Ctrl+C/X(0x43/58/63/78) 经 FUN_6f0576f0 剪贴板 -> 复制/剪切（FUN_6f0aeb40 清选区+FUN_6f0aebd0 删段）；Ctrl+V(0x56/76) -> FUN_6f0af170 粘贴；0x201 -> FUN_6f0aec80；0x202/0x209 -> FUN_6f0aeeb0 移动；0x204/0x206 -> FUN_6f0af000；0x20a/0x20b -> FUN_6f0aef30"),
  (22, "0x6f0afa20", "尾跳 vt+0x54（槽21）"),
  (24, "0x6f0af490", "OS 消息泵：0x10f(WM_IME_COMPOSITION) ImmGetContext/ImmGetCompositionStringA(0x800 结果串/8 组串)+MultiByteToWideChar(事件+0x1c 代码页) 逐 wchar FUN_6f0b0060；0x51 -> vt+0x110(槽68)；0x10d/0x10e -> 光标子件 +0x258/+0x25c 显隐组；0x281 -> +0x83=事件+0x14+vt+0x110；0x282 -> 子件组显隐"),
  (25, "0x6f0afb80", "基 FUN_6f09baf0 + FUN_6f0ae8e0(0) + FUN_6f0aeda0"),
  (26, "0x6f0af440", "基 FUN_6f0beba0 + 子件 +0x264/+0x268/+0x26c vt+0xd0 隐 + FUN_6f0aa130(&DAT_6f950d90 空串) + FUN_6f153280"),
  (27, "0x6f0af400", "基 FUN_6f0beb60 + FUN_6f153280 + `Ordinal_403(+0x1e4,\"CEditBox.cpp\",0x5b5,0)` 释放堆文本缓冲"),
  (34, "0x6f2971f0", "按下+tooltip 串(+0x274) -> FUN_6f29f460"),
  (35, "0x6f2973e0", "抬起 + FUN_6f292290"),
  (39, "0x6f0afa30", "基 FUN_6f0bec10 + FUN_6f0b0260(1)"),
  (40, "0x6f0afa50", "基 FUN_6f0bec10 + FUN_6f0b0260(0)"),
  (43, "0x6f0afb20", "基 FUN_6f0beed0 + FUN_6f0b0260(1)+FUN_6f0af1e0+FUN_6f153280+vt+0x110(槽68)（=扩展槽自用）；+0x81==0 -> +0x98 子件隐"),
  (44, "0x6f0afba0", "FUN_6f153280 + +0x260 子件隐 + 基 FUN_6f0befa0 + FUN_6f0af1c0 清选区 + FUN_6f0b0260(0)"),
  (49, "0x6f0aeb30", "常返 1"),
  (60, "0x6f0afc90", "基 FUN_6f0befd0；可见位 1/0x20 -> (+0x254 件)vt+0x10c+vt+0x108；delta&0x40 -> +0x270 子件 vt+0xd4/d0"),
  (66, "0x6f0b0a70", "文本布局主体（CEditBox.cpp:0x271/0x28d/0x2f5）：FUN_6f17fb90 测宽 + FUN_6f0bd8a0 锚装配×6（锚 3/3/3/5/6 对 +0x94 件 +0xb4 与 +0x2d）；选区滚动算术（+0x79/+0x7a 文本，+0x85/+0x86/+0x87 光标，+0x8b 滚动态，+0x8d/+0x8e 选区端），钳入 +0x94 件 +0x168..+0x17c 视口 float"),
  (68, "0x6f0b1120", "扩展槽=IME 指示：FUN_6f0be360(1) 门；ImmGetContext(FUN_6f14d670 hwnd)+ImmGetOpenStatus；+0x20c 且开 -> ImmGetConversionStatus -> +0x208=mode&1；GetACP() 分支 {0x3a4(932 JP)->DAT_6f95bca0, 0x3a8(936 GB)/0x3b6(950 TW)->DAT_6f95bcb4, 0x3b5(949 KR)->DAT_6f95bcac} -> FUN_6f0aa130 设串 + +0x260 子件显"),
 ]),
 ("CGlueToolTipWar3", [
  (1, "0x6f28ac50", "删 dtor 壳->FUN_6f289a70"),
  (25, "0x6f297bd0", "重定位：基 FUN_6f09baf0；+0x174!=0 -> 清零；(+0x168 文本件)vt+0x10 量边界；次表(+0xb4)vt+0x18/+0x1c 取宽高；0.8/0.6 视口钳 -> 锚对(2/6) FUN_6f0bd8a0 + FUN_6f0bcb50(1)+FUN_6f0bd630×3"),
  (57, "0x6f2a17b0", "扩展槽=设串/显形：FUN_6f0a99e0(栈512) + FUN_6f0999d0/FUN_6f0999b0 + Ordinal_506 + FUN_6f17fb90 测宽；宽钳 0.22 -> FUN_6f0bd960；(+0x16c 件次表)vt+0x1c 高 -> 宽/高 +0.012 内边距；+0x174=1（可见）；(+0x2c&3)==0 -> vt+100(槽25) 重定位；FUN_6f771125 cookie"),
 ]),
 ("CSimpleGlueFrame", [
  (0, "0x6f0c1890", "基 FUN_6f0b99c0；owner(+0x124)+0xc&2 -> FUN_6f0b95d0(2,-1)/FUN_6f0b9570(2)（裁剪开关委托 owner 状态）"),
  (1, "0x6f0c1840", "删 dtor 壳->FUN_6f0c17d0"),
  (2, "0x6f0c19c0", "基 FUN_6f0bd7e0 + owner(+0xb4 件)->vt+0x14（事件注册委托到 owner）"),
  (5, "0x6f0c1930", "栈组 CMouseEvent 拷贝（事件 +4..+0x30 共 12 dword）-> owner->vt+0x28(槽10) 转发"),
  (14, "0x6f0c1910", "owner->vt+0x38(槽14) 尾跳转发"),
  (15, "0x6f0c1920", "owner->vt+0x3c(槽15) 尾跳转发"),
  (20, "0x6f0c18d0", "owner->vt+0x88(槽34) 尾跳转发"),
  (21, "0x6f0c18e0", "owner->vt+0x8c(槽35) 转发 + FUN_6f099990/FUN_6f09cd50"),
  (23, "0x6f0c1870", "(owner+0x2c)&3==0 -> owner->vt+0xd0(槽52)；返 1"),
  (24, "0x6f0c1a00", "this+0x90!=0 且（+0x6c==0 或 (+0x6c)->+0x94!=0）：(owner+0x2c)&3 -> owner->vt+0xd4(槽53)；返 1/0"),
 ]),
 ("CScreenFrame", [
  (1, "0x6f0c9f10", "删 dtor 壳->FUN_6f0c9d20"),
  (11, "0x6f0ca3c0", "基 FUN_6f0a2300 成功后：FUN_6f0566d0(0x40160064) 观察者查询（新类别键）-> _DAT_6fb66524=键/_DAT_6fb6652c=参 + (&PTR_vftable_6fb6651c)->vt+0x10 派发（屏前渲染事件面）"),
  (27, "0x6f0ca340", "基 FUN_6f0a1f40；DAT_6fbba11c==this -> 清全局（当前屏全局写清，E-0059 对合）；释放 +0x168/+0x16c 引用件 + 4 句柄组 +0x170（E-0064「声音句柄组释放」同址）"),
  (28, "0x6f0ca310", "DAT_6fbba11c = this（当前屏登记）+ FUN_6f0bd630(0)"),
  (29, "0x6f0ca330", "DAT_6fbba11c = 0（当前屏清）"),
 ]),
]
L.append("控件槽表锚：主 vt 0x%08x 起 %d 槽（本刀零桥直读，与 E-0101 活档八槽 2/7/19/60/61/66/67 全对合）" % (cc_vt, cc_n))
for cls, rows in SLOT_SEM:
    vt, n = VT[cls]
    L.append("[%s] 主 vt 0x%08x（%d 槽）" % (cls, vt, n))
    for idx, addr, sem in rows:
        base = CC[idx] if idx < cc_n else None
        bs = ("基=0x%08x " % base) if base else ""
        L.append("  槽%-3d -> 0x%08x  %s| %s" % (idx, int(addr, 16), bs, sem))
L.append("")
L.append("== 5. 行为横切面 ==")
L.append("[tooltip 挂接] 5 控件 slot34 按下统一：基按下 + 自身 tooltip 串指针（Button +0x1e4/TextButton +0x1f8/CheckBox +0x1ec/PopupMenu +0x1f8/EditBox +0x274）非空 -> FUN_6f29f460()；slot35 抬起 -> FUN_6f292290()。")
L.append("  FUN_6f29f460=全库唯一直接构造 CGlueToolTipWar3 的函数（ctor 调用点 0x6f29f4cc 唯一 xref）；ToolTip dtor 释放全局活动 tooltip DAT_6fbe5360。")
L.append("[点击音链] slot3 合成 CMouseEvent -> vt+0xec(槽59)：Button/TextButton=FUN_6f33b500（E-0064 点击音同址）、CheckBox=FUN_6f33bc20+FUN_6f0ac4b0。")
L.append("[事件类别键全集（本刀新增）] 0x40060064（CButtonFrame ctor 注册，FUN_6f056af0 键1=键2）、0x40090069（Button/CheckBox/EditBox slot3 激活族）、0x400b0068（EditBox 载荷通道）、0x40090064/65/66/67/6a+0x40130064（PopupMenu 菜单族）、0x40160064（CScreenFrame 槽11 屏前渲染，FUN_6f0566d0 查询->静态事件件 0x6fb6651c 组派发）。")
L.append("  与 E-0102 类别键家族（0x40090064/0x400c0064/0x4009006b/0x400a00c8）并集，编形均 0x40XX00YY。")
L.append("[当前屏全局] DAT_6fbba11c：CScreenFrame 槽28 登记=self、槽29/槽27 清（slot27 且 this==全局才清）；E-0059「当前屏全局写清」落位到具名全局。")
L.append("[焦点族] CheckBox 槽27 拆除时 DAT_6fbb9d98==this -> FUN_6f09cca0(0,0,0) 失焦（E-0061 全局同址）；EditBox slot3 激活 FUN_6f09cca0(1,0,0)。")
L.append("[IME 面] EditBox：槽24=OS 消息泵（0x10f IME 组字/结果串经 ImmGetCompositionStringA+MultiByteToWideChar 逐 wchar 入 FUN_6f0b0060；0x281/0x282 IME 上下文显隐光标子件 +0x258/+0x25c）；槽68（本类扩展槽）=GetACP 码页 {932,936,949,950} 选状态串++0x260 指示件显隐；槽21=Ctrl+C/X/V 剪贴板+0x200/0x201/0x202/0x204/0x206/0x209/0x20a/0x20b 编辑键表。")
L.append("[SGF 委托] CSimpleGlueFrame=owner(+0x124) 薄代理：槽2 事件注册、槽5 鼠标（栈组 CMouseEvent->owner->vt+0x28）、槽14/15/20/21 尾跳、槽23/24 可见位门((owner+0x2c)&3) 槽52/53、dtor 通知 owner->vt+0xd8(1)（槽54 卸载）。")
L.append("")
L.append("== 6. 与既有证据对合 ==")
L.append("E-0002（源文件名串/RTTI TD 清单，本刀 TD 全命中）；E-0030（派生表 0x6f9517e8 七行+工厂区 0x6f025e00-0x6f026110，本刀逐行复读一致并补「工厂->ctor->类」闭环）；")
L.append("E-0052（CButtonFrame/CCheckBox/CPopupMenu RTTI 正向链互证；其「无包装 8 型」中 TEXTBUTTON/EDITBOX 的运行时类由本刀补 = CTextButtonFrame 0x6f95bf60/CEditBox 0x6f95bcbc）；")
L.append("E-0074（CControl 主 vt 0x6f95cbf4、CListBoxWar3 0x6f976390、槽60/61 语义——本刀活档直读同值）；E-0101（槽2 注册体 FUN_6f056af0/槽3 基 0x6f09b470/槽66 基 FUN_6f0bf4f0、CButtonFrame ctor 的 0x40060064 注册对即其事实① 机制在按钮基类的自注册形态）；")
L.append("E-0064（FUN_6f33b500 点击音/FUN_6f0a0b80 CFrame ctor/CScreenFrame 声音句柄组 0x6f0ca340/CGlueToolTipWar3∈CPlayerSlot——ToolTip ctor 唯一调用方 FUN_6f29f460 即 tooltip 挂接助手，CPlayerSlot 装配面沿 E-0064）；")
L.append("E-0055（声音槽表 DAT_6f95d420={0x251c,…}：ToolTip ctor 第三参 0x251c=表首值；FUN_6f0ca0f0 由 PopupMenu 槽27 直接消费）；E-0061（DAT_6fbb9d98 焦点全局）；E-0015/E-0070（0x40060064 魔法常对=本刀 CButtonFrame ctor 注册键）。")
L.append("")
L.append("== 7. 挂接面（屏级，引用既有登记） ==")
L.append("FDF 通道：类型 GLUEBUTTON/GLUETEXTBUTTON/GLUECHECKBOX/GLUEPOPUPMENU/GLUEEDITBOX 经主表基型+派生表兜底（E-0030/E-0053 事实⑥）落到本刀 8 类；")
L.append("运行时事件通道：屏槽55 loader（FUN_6f2922d0 族 13 成员，E-0102 事实②）-> FUN_6f09ef40 查名 + FUN_6f7c0920 集挂 + FUN_6f0bf020(事件号,屏,1) -> 控件槽2（AUObserverEventReg，E-0101 事实②/E-0115 节点布局）；")
L.append("控件 fire：槽4/5 链（E-0102 事实⑤ FUN_6f056300/FUN_6f056340）-> 屏槽3 观察者回调（E-0101 事实③；屏级 case 语义 E-0114/E-0116 线）。")
L.append("本刀控件类自身不再经槽55 注册对（注册发生在屏装载器，控件是被注册端=观察者表宿主）。")
L.append("")
L.append("== 8. 适用范围与未决 ==")
L.append("适用：静态结构/构造字段布局/vtable 槽位/调用形状/字面量表/活档字节；不含运行时行为。")
L.append("未决：① ToolTip/SGF/CScreenFrame 对象大小未独立分配（ToolTip 嵌入 CPlayerSlot、CScreenFrame 为 CGlueMgr 基子对象——大小归宿主类刀）；")
L.append("  ② TextButton/CheckBox/PopupMenu/EditBox 基类（CTextButtonFrame 等）槽位语义未逐体（本刀只证类名链+覆写集）；")
L.append("  ③ PopupMenu 内嵌三子件 +0x1e4/+0x1e8/+0x1ec 与 EditBox 子件组 +0x254..+0x270 的构造侧赋值（本刀 ctor 只有尾清，装配在基类 ctor）；")
L.append("  ④ CScreenFrame 槽11 新类别键 0x40160064 的观察者注册方（谁以该键注册）未查；⑤ EditBox +0x400b0068 载荷通道上游发送方未查；")
L.append("  ⑥ FUN_6f29f460/FUN_6f292290 内部体（tooltip 生存期管理）未展开；⑦ Button 第二创建点 FUN_6f293890 的业务身份未定名。")
L.append("")
L.append("断言: %d/%d PASS" % (sum(1 for ok, _ in checks if ok), len(checks)))
if not all(ok for ok, _ in checks):
    for ok, nm in checks:
        if not ok:
            sys.stderr.write("[ASSERT FAIL] %s\n" % nm)
    sys.exit(1)
OUT.write_text("\n".join(L) + "\n", encoding="utf-8", newline="\n")
print("OK %d/%d -> %s" % (sum(1 for ok, _ in checks if ok), len(checks), OUT))
