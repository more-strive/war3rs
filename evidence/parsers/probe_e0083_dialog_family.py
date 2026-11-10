#!/usr/bin/env python3
"""E-0083: glue 通用对话框族静态面——RTTI 反向链全定位（零桥）。

matrix.md 行 50/51 收口第一刀：
  1. 族内每类 类名串 -> TypeDescriptor -> COL(CompleteObjectLocator) -> vtable 反向链，
     槽位计数（连续 .text 代码指针）；多 COL（多继承基类）全部列出；
  2. InstanceGenerator/TInstanceAllocator 两层包装对（E-0052 体系同款）同链定位；
  3. vtable 写入点扫描（.text 内 LE dword 命中——构造/thunk 引用候选，桥步 resolve）；
  4. E-0012 锚 0x6f97c508 六指针表直读复核 + CDialogWar3.cpp PDB 串 0x6f978170 引用扫描
     （CDialogWar3 无 RTTI，断言串是唯一构造入口锚）。

输出：evidence/summaries/e0083-dialog-family.txt（确定性，无时间戳，UTF-8/LF）。
"""

import hashlib
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0083-dialog-family.txt"
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# E-0002 RTTI 全量清单（e0002-rtti-all-classes.txt 行号在注记）
CORE_CLASSES = [
    # 脚本对话框族（JASS 对局内可触发 UI）
    "CScriptDialogWar3", "CDialogButton", "CTimerDialogWar3",
    "CDialogEvent", "CScriptDialogClickEvent",
    "CDialogButtonEventReg", "CDialogEventReg",
    "CDialogButtonClickEventData", "CDialogClickEventData",
    # 网络命令族（点击对话框 -> 网络命令）
    "CNetCommandDialogClick", "CNetCommandDialogButtonClick",
    # 任务/联盟族
    "CQuest", "CQuestItem", "CQuestManager", "CQuestNode", "CAlliances",
    "CAllianceEventReg",
    # 挂起/无响应/结束族
    "CSuspendDialog", "CSuspendIndicator", "CUnresponsiveDialog",
    "CUnresponsiveIndicator", "CSuspendPlayerSlot",
    "CGameOverMenu", "CGameResultDialog",
    # 聊天/日志对局内对话框族
    "CChatDialog", "CLogDialog", "CChatEditBar", "CChatEditBox", "CChatMode",
]
# InstanceGenerator/TInstanceAllocator 包装对（E-0052 两层构造体系特征）
WRAP_CLASSES = [
    "CDialogButton", "CScriptDialogWar3", "CTimerDialogWar3",
    "CQuest", "CQuestItem", "CQuestManager",
    "CAlliances", "CAllianceEventReg", "CDialogButtonEventReg", "CDialogEventReg",
]

E0012_TABLE = 0x6F97C508   # 六指针表（表尾 0x6f97c520 应为 CDialogWar3.h 串）
E0012_STR_TAIL = 0x6F97C520
CDIALOGWAR3_PDB = 0x6F978170  # CDialogWar3.cpp PDB 串（E-0002 glue-strings 行 24）

ASSERTS = []


def ck(cond, label):
    ASSERTS.append((bool(cond), label))
    if not cond:
        print("[ASSERT FAIL] %s" % label, file=sys.stderr)


# ---------- PE 装载（E-0052 同构） ----------
blob = GAME.read_bytes()
ck(hashlib.sha256(blob).hexdigest() == GAME_SHA256, "Game.dll sha256 baseline")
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
ck([s[0] for s in SECS] == [".text", ".rdata", ".data", "_RDATA", ".rsrc", ".reloc"],
   "section table 6 sections (E-0028/E-0035/E-0050)")
TEXT = next(s for s in SECS if s[0] == ".text")
RDATA = next(s for s in SECS if s[0] == ".rdata")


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


def cstr(va, cap=200):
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
    """sec 内指向 value 的所有 dword 位置（返回 VA 列表）。"""
    lo, hi = sec[3], sec[3] + sec[4]
    return [off_va(o) for o in find_all(struct.pack("<I", value), lo, hi)]


def vtable_slot_count(vt):
    n = 0
    while True:
        d = struct.unpack_from("<I", read(vt + 4 * n, 4), 0)[0] if len(read(vt + 4 * n, 4)) == 4 else 0
        if d == 0 or not in_text(d):
            return n
        n += 1


# ---------- 1. RTTI 反向链 ----------
DATA = next(s for s in SECS if s[0] == ".data")
RTTI_SECS = (RDATA, DATA)  # COL/vtable[-1] 引用两段都扫（名字串/TD 恒落 .data）


def find_ref_dword_wide(value):
    out = []
    for sec in RTTI_SECS:
        out += find_ref_dword(value, sec)
    return out


def locate_class(mangled_tail):
    """mangled_tail: 形如 b"CScriptDialogWar3@@\x00"，前缀 .?AV/.?AU 由调用方拼。
    名字串/TypeDescriptor 落 .data（MSVC TD 可写）；COL 与 vtable[-1] 扫 .rdata+.data。
    返回 dict：{hits:[{prefix, name_va, td, td_vft, cols, text_refs}]}"""
    res = {"hits": []}
    for prefix in (b".?AV", b".?AU"):
        pat = prefix + mangled_tail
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
                    cols.append({"col": col, "offset": obj_off, "cdOffset": pcd,
                                 "vt": vt, "slots": vtable_slot_count(vt)})
            text_refs = []
            for c in cols:
                text_refs += find_ref_dword(c["vt"], TEXT)
            res["hits"].append({"prefix": prefix.decode(), "name_va": nv, "td": td,
                                "td_vft": td_vft, "cols": cols,
                                "text_refs": sorted(set(text_refs))})
    return res


td_vft_values = set()
lines = []
lines.append("E-0083 探针摘要（probe_e0083_dialog_family.py v1，零桥本地提取）")
lines.append("目标: Game.dll sha256 %s" % GAME_SHA256)
lines.append("")
lines.append("== 1. 核心对话框族 RTTI 反向链（类名串->TD->COL->vtable） ==")
for name in CORE_CLASSES:
    r = locate_class(name.encode() + b"@@\x00")
    if not r["hits"]:
        lines.append("%-26s !! 无 RTTI 命中（名字串零出现）" % name)
        continue
    for h in r["hits"]:
        td_vft_values.add(h["td_vft"])
        if h["cols"]:
            for c in h["cols"]:
                lines.append("%-26s %s TD 0x%08x -> COL 0x%08x off=0x%x vt 0x%08x（%d 槽） text_refs=%s" % (
                    name, h["prefix"], h["td"], c["col"], c["offset"], c["vt"], c["slots"],
                    " ".join("0x%08x" % t for t in h["text_refs"]) or "-"))
        else:
            lines.append("%-26s %s TD 0x%08x -> 无 COL（TD 无 COL 引用：非多态根/仅被嵌套引用） text_refs=-" % (
                name, h["prefix"], h["td"]))

lines.append("")
lines.append("== 2. InstanceGenerator/TInstanceAllocator 包装对（E-0052 两层体系同款） ==")
for name in WRAP_CLASSES:
    for tmpl in ("?$InstanceGenerator@V", "?$TInstanceAllocator@V"):
        r = locate_class((tmpl + name + "@@@@\x00").encode())
        for h in r["hits"]:
            td_vft_values.add(h["td_vft"])
            tag = tmpl.strip("?").strip("$")
            if h["cols"]:
                for c in h["cols"]:
                    lines.append("%s<%s> vt 0x%08x（%d 槽） COL 0x%08x off=0x%x text_refs=%s" % (
                        tag, name, c["vt"], c["slots"], c["col"], c["offset"],
                        " ".join("0x%08x" % t for t in h["text_refs"]) or "-"))
            else:
                lines.append("%s<%s> TD 0x%08x 无 COL" % (tag, name, h["td"]))

lines.append("")
lines.append("== 3. E-0012 锚 0x6f97c508 六指针表直读复核 ==")
tbl = [struct.unpack_from("<I", read(E0012_TABLE + 4 * i, 4), 0)[0] for i in range(6)]
for i, v in enumerate(tbl):
    lines.append("  slot[%d] 0x%08x %s" % (i, v, "(.text)" if in_text(v) else "(非 .text!)"))
tail_str = cstr(E0012_STR_TAIL)
lines.append("  表尾 0x%08x 串 = %r" % (E0012_STR_TAIL, tail_str))
# 表自身被谁引用（vtable[-1] 判据：0x6f97c504 dword 指向 COL？）
pre = struct.unpack_from("<I", read(E0012_TABLE - 4, 4), 0)[0]
lines.append("  vt-4 处 dword = 0x%08x" % pre)
if RDATA[1] <= pre < RDATA[1] + RDATA[2]:
    sig = struct.unpack_from("<I", read(pre, 4), 0)[0]
    obj_off = struct.unpack_from("<I", read(pre + 4, 4), 0)[0]
    ptd = struct.unpack_from("<I", read(pre + 12, 4), 0)[0]
    nm = cstr(ptd + 8) if ptd else None
    lines.append("  -> COL 解析: sig=0x%x off=0x%x pTD=0x%08x 类名=%r %s" % (
        sig, obj_off, ptd, nm,
        "（有效 COL：0x6f97c508 实为带 RTTI 的 vtable）" if sig == 0 and nm else ""))

lines.append("")
lines.append("== 4. CDialogWar3.cpp PDB 串 0x6f978170 引用扫描（构造入口锚） ==")
pdb_refs = find_ref_dword(CDIALOGWAR3_PDB, TEXT)
lines.append("  .text 引用点 = %s" % (" ".join("0x%08x" % t for t in pdb_refs) or "零命中"))

# ---------- 5. 桥步结果解析（e83a resolve + e83b bodies） ----------
import json

RAW_A = Path(__file__).resolve().parents[1] / "raw" / "out-20261110142901-e83a-resolve-wtae.json"
RAW_B = Path(__file__).resolve().parents[1] / "raw" / "out-20261110143015-e83b-bodies-n1gl.json"


def load_norm(raw_path, per_call=False):
    d = json.loads(raw_path.read_text(encoding="utf-8"))
    out = []
    for r in d["results"]:
        txt = r["result"]["content"][0]["text"]
        out.append((r["call"], json.loads(txt).get("normalized_result", {})))
    return out


# 5a. resolve 映射（text_ref -> 归属函数）
res_a = load_norm(RAW_A)
found = {}
notin = []
for call, nr in res_a:
    if nr.get("found"):
        found[call["args"]["address"]] = nr["procedure"]["address"]
    else:
        notin.append(call["args"]["address"])
ck(len(found) == 60 and len(notin) == 13, "e83a resolve 60 found / 13 not_in_procedure")

lines.append("")
lines.append("== 5. 桥步 e83a：vtable 写入点归属（60 found / 13 not_in_procedure） ==")
for ref in sorted(found):
    lines.append("  ref 0x%08x -> %s" % (int(ref, 16), found[ref]))
lines.append("  not_in_procedure（Ghidra 无函数定义带）: %s" %
             " ".join(sorted(notin)))

# 5b. 反编译关键行提取
res_b = load_norm(RAW_B)
items = res_b[0][1]["items"]
ck(len(items) == 50 and all(i.get("status") == "ok" for i in items), "e83b 50/50 ok")

import re

lines.append("")
lines.append("== 6. 桥步 e83b：50 函数伪码关键行（分配断言/基类构造/断言文件串） ==")
vt_of = {}  # 归属函数 -> [(vtable, 类名)]（由第 1/2 节 text_refs 反查）
for name in CORE_CLASSES:
    r = locate_class(name.encode() + b"@@\x00")
    for h in r["hits"]:
        for c in h["cols"]:
            for t in h["text_refs"]:
                vt_of.setdefault(t, []).append((c["vt"], name))
lines.append("  归属函数         | vtable 符号写入（含基类/内嵌） | 关键调用 | Ordinal_401 分配断言")
for it in sorted(items, key=lambda x: int(x["address"], 16)):
    ps = it.get("pseudocode") or ""
    va = it["address"]
    vt_syms = sorted(set(re.findall(r'(\w+)::vftable', ps)))
    # 次表/内嵌偏移：in_ECX[0xNN] = X::vftable 形态
    embed = sorted(set(re.findall(r'in_ECX\[(0x[0-9a-f]+|\d+)\] = (\w+)::vftable', ps)))
    embed_s = "; ".join("+0x%x=%s" % (int(a, 0) * 4, b) for a, b in embed)
    calls = sorted(set(re.findall(r'(FUN_6f[0-9a-f]+)\(', ps)) - {"FUN_" + va[2:].lower(), "FUN_" + va[2:]})
    calls = [c for c in calls if c.lower() != "fun_" + va[2:].lower()][:10]
    allocs = re.findall(r'Ordinal_401\((0x[0-9a-f]+|\d+),"([^"]+)",(0x[0-9a-f]+|\d+),', ps)
    alloc_s = "; ".join("%s %s:%s" % (a[0], a[1], a[2]) for a in allocs) or "-"
    lines.append("  %s | %s%s | %s | %s" % (va, " ".join(vt_syms) or "-",
                                            ("（内嵌偏移 " + embed_s + "）") if embed_s else "",
                                            " ".join(calls) or "-", alloc_s))

lines.append("")
lines.append("== 6b. 基类层补充定位（e83b 伪码符号链暴露的宿主族） ==")
BASE_CLASSES = ["CAgent", "CVariableEventReg", "RCString", "Integer", "FloatMini"]
for name in BASE_CLASSES:
    r = locate_class(name.encode() + b"@@\x00")
    for h in r["hits"]:
        td_vft_values.add(h["td_vft"])
        if h["cols"]:
            for c in h["cols"]:
                if len(h["text_refs"]) > 16:
                    refs_s = "（%d 处引用点——基类巨型引用面，全列无摘录价值）" % len(h["text_refs"])
                else:
                    refs_s = " ".join("0x%08x" % t for t in h["text_refs"]) or "-"
                lines.append("%-20s %s TD 0x%08x -> COL 0x%08x off=0x%x vt 0x%08x（%d 槽） text_refs=%s" % (
                    name, h["prefix"], h["td"], c["col"], c["offset"], c["vt"], c["slots"], refs_s))
        else:
            lines.append("%-20s %s TD 0x%08x 无 COL" % (name, h["prefix"], h["td"]))

lines.append("")
lines.append("== 7. 断言汇总 ==")
ck(len(td_vft_values) == 1, "全部 TypeDescriptor+0 vftable 指针同值（MSVC type_info 单点）: %s" %
   " ".join("0x%08x" % v for v in sorted(td_vft_values)))
for name in CORE_CLASSES:
    r = locate_class(name.encode() + b"@@\x00")
    ck(bool(r["hits"]), "类 %s 名字串命中" % name)

OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
passed = sum(1 for ok, _ in ASSERTS if ok)
print("ASSERTS %d/%d" % (passed, len(ASSERTS)))
print("WROTE %s" % OUT)
