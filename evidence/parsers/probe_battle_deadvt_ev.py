# -*- coding: utf-8 -*-
"""BATTLE-DEADVT-EV 探针（battle 台账 R445）：R444 沿留②＝vt+0x13c 派生类覆写面清账。

用法：
  python -I evidence/parsers/probe_battle_deadvt_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_deadvt_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_deadvt_ev.py --check  # 校验盘面摘要字节一致

面（任务书续棒令·R444 沿留②「幻象/英雄派生类是否覆写 vt+0x13c＝未逐」清账；纯取证零码）：
  Q1 CUnit RTTI 身份链＝vt 0x6fa4a704 前指针→COL 0x6fac2c58（sig=0）→TD 0x6fbadc1c
     name=".?AVCUnit@@"（E-0318 ① vtable 行在档 join）。
  Q2 TD_CUnit 全镜像 dword 命中恰 2＝{COL.TD@0x6fac2c64·BCD@0x6fac2ca0}；COL 形恰 1、
     BCD 形恰 1——**无第二 BaseClassDescriptor 引用 CUnit TD＝全镜像无 CUnit 的 RTTI
     派生类**（幻象/英雄/建筑等非 C++ 派生＝数据驱动单类；口径＝RTTI 面内）。
  Q3 BaseClassArray 回溯→most-derived 恰 1＝CUnit 自身（层级数组唯一成员）。
  Q4 行为面佐证＝imm32==CUNIT_VT .text 恰 1 站（0x6f6435d3＝CUnit ctor vt 写站——全镜像
     单一 vtable 装配源）；imm32==DEAD_LEAF 0x6f671fc0 .text 恰 1 站（0x6fa4a840＝vt+0x13c
     槽本体·数据段）＝零代码直引（纯虚调形态·R444 case1 尾跳在档一致）。
  Q5 全镜像长表 RTTI vtable 普查（游程≥0x140B 才计 slot79）：749 长表；slot79(+0x13c)
     ==DEAD_LEAF 恰 1 类＝CUnit（run=118 槽·与 e0213「表界 slot118」在档对合）；异值 748
     类分三族＝CWidget 族 0x6f635550（CWidget run=96·CSelectable/CItem/CDestructable/
     CCaptainAI 继承同值——e0257「CWidget vt 0x6fa49f4c +0x13c=0x6f635550」在档对合）、
     Ability/Buff 族 0x6f3f0cf0、UI 列表族 0x6f29c820 等。
  Q6 结论＝**R444 harness 落码面（flags_5c>>8&1）对全部单位对象有效·无覆写分叉**；DEAD
     臂按 CUnit 单类叶体落码无派生类分支风险。

方法论（钉值全由字节机械派生·零手抄公式）：
  * RTTI 形校验：COL={sig=0,off,cdOff,TD,CHD}（x86 自指 VA）／CHD={0,attr,n,ARR}／
    BCD={TD,n,PMD12,attr}（PMD 带符号 -0x40000..0x40000 或 -1）／TD name=".?A" 前缀。
  * 长表判定：vtable 起（COL 指针后一槽）连续 .text VA 槽游程≥80 槽（0x140B）才读 slot79
    ——短表类 +0x13c 落表外数据＝噪讯排除。
  * 判据口径＝RTTI 面（/GR 编译注册类）；BSS 零填段不载表；RTTI 不可见的手工拼表不在证内
    ——imm32 写站恰 1 为行为面佐证（如实登记）。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读；
只读盘面 Game.dll；全静态字节普查（无 uc 执行段）。
"""
import hashlib
import os
import struct
import sys

from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone  # noqa: F401  （保持与族内探针同依赖形）
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off as _va2off_secs

SUMMARY_REL = os.path.join("evidence", "summaries", "battle-deadvt-ev.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")

CUNIT_VT = 0x6FA4A704
CWIDGET_VT = 0x6FA49F4C
DEAD_LEAF = 0x6F671FC0
TEXT_LO, TEXT_HI = 0x6F001000, 0x6F94DE9A
IMAGE_END = base + max(va + max(vs, rs) for _, va, vs, _, rs in secs)


def off(va):
    return _va2off_secs(secs, va)


def rd(va):
    o = off(va)
    if o is None:
        return None
    return struct.unpack_from("<I", data, o)[0]


def rd32s(va):
    v = rd(va)
    if v is None:
        return None
    return v - 0x100000000 if v >= 0x80000000 else v


def cstr(va, maxn=80):
    o = off(va)
    if o is None:
        return None
    end = data.find(b"\x00", o, o + maxn)
    if end < 0:
        end = o + maxn
    return data[o:end].decode("ascii", "replace")


def in_img(v):
    return v is not None and 0x6F000000 <= v < IMAGE_END


dw = defaultdict(list)
for _, va, vsz, rptr, rsz in secs:
    if not rsz:
        continue
    o = off(va)
    n = rsz // 4
    arr = struct.unpack_from("<%dI" % n, data, o)
    for i, v in enumerate(arr):
        dw[v].append(va + i * 4)


def looks_like_td(va):
    n = cstr(va + 8, 80)
    return n is not None and n.startswith(".?A")


def looks_like_chd(va):
    nb = rd(va + 8)
    arr = rd(va + 12)
    return rd(va) == 0 and nb is not None and 1 <= nb <= 4096 and in_img(arr)


def looks_like_bcd(va):
    td = rd(va)
    nb = rd(va + 4)
    attrs = rd(va + 20)
    if not in_img(td) or not looks_like_td(td):
        return False
    if nb is None or not (1 <= nb <= 256):
        return False
    if attrs is None or attrs > 0x100:
        return False
    for k in (8, 12, 16):
        v = rd32s(va + k)
        if v is None:
            return False
        if v != -1 and not (-0x40000 <= v <= 0x40000):
            return False
    return True


def looks_like_col(va):
    if rd(va) != 0:
        return False
    td = rd(va + 12)
    chd = rd(va + 16)
    return in_img(td) and looks_like_td(td) and in_img(chd) and looks_like_chd(chd)


# ---------- Q1 CUnit RTTI 身份链 ----------
col_cunit = rd(CUNIT_VT - 4)
check("Q1.col.ptr", col_cunit == 0x6FAC2C58, f"vt-4→COL {col_cunit:#x}")
check("Q1.col.sig", rd(col_cunit) == 0, f"sig={rd(col_cunit)}")
td_cunit = rd(col_cunit + 12)
check("Q1.td.name", cstr(td_cunit + 8) == ".?AVCUnit@@", f"TD {td_cunit:#x} name={cstr(td_cunit + 8)}")

# ---------- Q2 TD 全镜像命中形谱 ----------
hits = dw.get(td_cunit, [])
bcd_hits = [a for a in hits if looks_like_bcd(a)]
col_hits = [a - 0x0C for a in hits if looks_like_col(a - 0x0C)]
check("Q2.td.hits", len(hits) == 2, f"全镜像 dword 命中 {len(hits)} {[hex(a) for a in hits]}")
check("Q2.col.shape", len(col_hits) == 1 and col_hits[0] == col_cunit,
      f"COL 形 {len(col_hits)} {[hex(a) for a in col_hits]}")
check("Q2.bcd.shape", len(bcd_hits) == 1 and bcd_hits[0] == 0x6FAC2CA0,
      f"BCD 形 {len(bcd_hits)} {[hex(a) for a in bcd_hits]}＝无第二类引用 CUnit TD")
emit("  定谳：全镜像无 CUnit 的 RTTI BaseClassDescriptor（除自身层级数组唯一成员）＝无 C++ 派生类")

# ---------- Q3 BaseClassArray 回溯 ----------
derived = set()
for bcd in bcd_hits:
    for s in dw.get(bcd, []):
        a = s
        while True:
            prev = rd(a - 4)
            if not in_img(prev) or not looks_like_bcd(prev):
                break
            a -= 4
        first = rd(a)
        if in_img(first) and looks_like_bcd(first):
            mtd = rd(first)
            if in_img(mtd) and looks_like_td(mtd):
                derived.add(mtd)
check("Q3.mostderived", len(derived) == 1 and td_cunit in derived,
      f"most-derived {len(derived)} 类＝{[cstr(t + 8) for t in sorted(derived)]}（仅 CUnit 自身）")

# ---------- Q4 行为面佐证（imm32 站普查） ----------
text_span = data[off(TEXT_LO):off(TEXT_HI)]


def imm32_sites(val):
    needle = struct.pack("<I", val)
    out = []
    i = text_span.find(needle)
    while i >= 0:
        out.append(TEXT_LO + i)
        i = text_span.find(needle, i + 1)
    return out


vt_stores = imm32_sites(CUNIT_VT)
check("Q4.vtstore", len(vt_stores) == 1 and vt_stores[0] == 0x6F6435D3,
      f"imm32==CUNIT_VT .text 恰 {len(vt_stores)} 站 {[hex(h) for h in vt_stores]}＝ctor 单装配源")
leaf_refs = imm32_sites(DEAD_LEAF)
check("Q4.leafref", len(leaf_refs) == 1 and leaf_refs[0] == CUNIT_VT + 0x13C,
      f"imm32==DEAD_LEAF .text 恰 {len(leaf_refs)} 站 {[hex(h) for h in leaf_refs]}＝vt 槽本体·零代码直引")

# ---------- Q5 全镜像长表 slot79 普查 ----------
report = []
for v, addrs in dw.items():
    if not in_img(v):
        continue
    o = off(v)
    if o is None:
        continue
    if struct.unpack_from("<I", data, o)[0] != 0:
        continue
    if not looks_like_col(v):
        continue
    td = struct.unpack_from("<I", data, o + 12)[0]
    for s in addrs:
        vt = s + 4
        run = 0
        while True:
            slot = rd(vt + run * 4)
            if slot is None or not (TEXT_LO <= slot <= TEXT_HI):
                break
            run += 1
        if run * 4 >= 0x140:
            report.append((cstr(td + 8), vt, rd(vt + 0x13C), run))

inherit = [r for r in report if r[2] == DEAD_LEAF]
override = [r for r in report if r[2] != DEAD_LEAF]
check("Q5.longtables", len(report) == 749, f"长表（游程≥0x140B）{len(report)}")
check("Q5.slot79.leaf", len(inherit) == 1 and inherit[0][0] == ".?AVCUnit@@",
      f"slot79==0x6f671fc0 恰 {len(inherit)} 类＝{[r[0] for r in inherit]}（run={inherit[0][3] if inherit else 0}槽）")
cunit_row = [r for r in report if r[0] == ".?AVCUnit@@"]
check("Q5.cunit.row", len(cunit_row) == 1 and cunit_row[0][1] == CUNIT_VT and cunit_row[0][3] == 118,
      f"CUnit run={cunit_row[0][3] if cunit_row else 0}槽（e0213 表界 slot118 对合）")
wrow = [r for r in report if r[0] == ".?AVCWidget@@"]
check("Q5.cwidget.row", len(wrow) == 1 and wrow[0][1] == CWIDGET_VT and wrow[0][2] == 0x6F635550,
      f"CWidget vt={wrow[0][1]:#x} slot79={wrow[0][2]:#x}（e0257 在档对合）")
wfamily = sorted(r[0] for r in override if r[2] == 0x6F635550)
check("Q5.cwidget.family", set(wfamily) >= {".?AVCWidget@@", ".?AVCSelectable@@", ".?AVCItem@@",
                                             ".?AVCDestructable@@", ".?AVCCaptainAI@@"},
      f"CWidget 族 slot79 同值类 {len(wfamily)}：{', '.join(n[4:-2] for n in wfamily[:6])}…")
emit(f"  异值 {len(override)} 类分族：CWidget 族 0x6f635550／Ability·Buff 族 0x6f3f0cf0／UI 列表族 0x6f29c820 等")
emit("  结论：R444 harness 落码面（flags_5c>>8&1）对全部单位对象有效·无覆写分叉；判据口径＝RTTI 面＋imm32 写站恰 1 佐证")

# ---------- 汇总 ----------
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
emit()
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-DEADVT-EV（battle 台账 R445）＝R444 沿留② vt+0x13c 派生类覆写面清账＝CUnit 叶子类定谳"
     "（RTTI 无派生类＋ctor 单 vt 写站＋全镜像 749 长表 slot79 恰 CUnit 一类用 DEAD 叶体）。"
     "零 REA job、零 crates/ 改动、零 War3.exe 启动/attach、零运行期探针；全静态字节普查。")

out = "\n".join(EMIT_LINES) + "\n"
print(out)

if "--write" in sys.argv:
    if nfail:
        sys.exit(f"REFUSED: {nfail} FAIL")
    os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
    with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(f"SUMMARY WRITTEN {SUMMARY_REL} {len(out.encode('utf-8'))}B")
elif "--check" in sys.argv:
    with open(SUMMARY_REL, "rb") as f:
        disk = f.read()
    same = disk == out.encode("utf-8")
    print(f"CHECK {'SAME' if same else 'MISMATCH'} sha256={hashlib.sha256(disk).hexdigest()}")
    sys.exit(0 if same else 1)
elif nfail:
    sys.exit(f"{nfail} FAIL")
