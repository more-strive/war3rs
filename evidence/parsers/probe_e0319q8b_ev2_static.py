# -*- coding: utf-8 -*-
"""Q8B-EV2 静态取证探针：E-0319 消费注记二沿留四件（U-Q8B-1/2/3/4）零桥清账。

用法：
  python -I evidence/parsers/probe_e0319q8b_ev2_static.py          # 打印并自检（FAIL=0 才可 --write）
  python -I evidence/parsers/probe_e0319q8b_ev2_static.py --write  # 落盘摘要（LF）
  python -I evidence/parsers/probe_e0319q8b_ev2_static.py --check  # 校验盘面摘要字节一致

面（对局线 Q8B-EV2 纯取证窗 2026-12-07；零 REA job、零 crates/、零 War3.exe 启动/attach）：
  A1 U-Q8B-2a FUN_6f30e910 全体 asm 逐句＋在库 raw g（e0213g）伪码常量交叉——NONE 值勘误候选收口
     （E-0213 增补#2「NONE 值疑 0x454e4f4e」以 imm32 字节定谳）。
  A2 U-Q8B-2b FUN_6f30e9a0 全体 asm 逐句＋在库 raw k（e0213k）伪码交叉（cmp [x+0x610],1 形）。
  A3 U-Q8B-2c .text disp32=0x2288 全谱扫描（字节序命中＋逐站解码验证）→ 写方 imm 值域＝tag 域全谱、
     读方比较形清单；未解码裸命中残余如实列出。
  A4 U-Q8B-2d .text disp32=0x610 全谱扫描 → 写方值域（极性）＋读方比较形（E-0264d R5 ==0/≠0 消费
     冲突、E-0213/E-0219 两读法张力的对账材料）。
  A5 U-Q8B-1 六站门序逐字节：LoadGame/SaveGameExists/RemoveSaveDirectory/RenameSaveDirectory/
     SaveGame/CopySaveGame 入口→门站→门后序；native_table containment 机械对拍；门站偏移核对。
  A6 U-Q8B-4 FUN_6f1c3170／FUN_6f1cf890 全体 asm（宿主取体与 cache 解析体）。
  A7 U-Q8B-3 FUN_6f2293b0（写档核）/FUN_6f21a330（重载核）全体 asm＋在库 raw e0214-f/d 伪码交叉
     ＋E-0214 容器链边界断言（FUN_6f2f1980/6f2f2a50/6f2f2bd0/6f2f1c20、0x1b/0x17ab/0x800001/0x400/0x1182、
     FUN_6f30e2b0 消费站 0x6f2294d5 对合）。

输出确定性（capstone 线性解码、同字节同输出）；宿主归属＝零桥静态启发（E8 目标∪锚点集 greatest≤站），
仅作归属注记不作定谳（负结论另需双通道）。
"""
import bisect
import importlib.util
import json
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from capstone.x86 import X86_OP_MEM

_spec = importlib.util.spec_from_file_location(
    "cells", os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py")
)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

from probe_e0324_doodad_audio_static import parse_native_table

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
NT_PATH = os.path.join("crates", "war3", "src", "jass", "native_table.rs")
SUMMARY_REL = os.path.join("evidence", "summaries", "e0319q8b-ev2-static.txt")

RAW_E910 = os.path.join("evidence", "raw", "out-20261112082244-e0213g-pause-ctors-state-uy6m.json")
RAW_E9A0 = os.path.join("evidence", "raw", "out-20261112083723-e0213k-winflag-tick-3oak.json")
RAW_W2293 = os.path.join("evidence", "raw", "out-20261112084150-e0214-f-record-pump-fbz1.json")
RAW_R21A3 = os.path.join("evidence", "raw", "out-20261112082202-e0214-d-fullread-wv3u.json")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


img = C.Img(GAME)
NT = parse_native_table(NT_PATH)

# ---------- 通用 ----------


def fn_dump(entry, limit=8000):
    """线性转录函数体（边界规则同 probe_e0250e_cells.func_range；func_range 返回文件偏移，转 VA）。
    返回 (lines, calls, end_va)。"""
    end_off, _ = img.func_range(entry)
    end = img.off2va(end_off) or entry
    pos = img.va2off(entry)
    va = entry
    lines, calls = [], []
    while pos < img.va2off(end) and len(lines) < limit:
        ins = next(iter(img.md.disasm(img.data[pos : pos + 16], va)), None)
        if ins is None:
            lines.append((va, "??", "decode-break", 1))
            break
        lines.append((va, ins.mnemonic, ins.op_str.strip(), ins.size))
        if ins.mnemonic in ("call", "jmp"):
            try:
                tgt = int(ins.op_str, 16)
                calls.append((va, ins.mnemonic, tgt))
            except ValueError:
                pass
        pos += ins.size
        va += ins.size
    return lines, calls, end


def dump_print(entry, label, note=""):
    lines, calls, end = fn_dump(entry)
    emit(f"  [{label}] {entry:#x}..{end:#x}（{end - entry}B，{len(lines)} 条）{note}")
    for va, mn, ops, _sz in lines:
        emit(f"    {va:#x}: {mn} {ops}".rstrip())
    return lines, calls, end


_starts = sorted({t for t in img.call_targets if img.in_text(t)} | set(img.anchor_vas))


def host_of(va):
    i = bisect.bisect_right(_starts, va) - 1
    return _starts[i] if i >= 0 else None


def scan_disp32(disp, label):
    """通道 A：字节序命中＋逐站解码验证（k∈2..8 起解码，size==k+4∧mem.disp==disp 才收）。
    通道 B：裸命中清单（含未解码残余）。返回 (decoded, rawhits, undecoded)。"""
    tb = img.data[img.traw : img.traw + img.tn]
    pat = struct.pack("<I", disp)
    mdd = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    mdd.detail = True
    decoded, rawhits = [], []
    j = tb.find(pat)
    while j >= 0:
        va = img.tva + j
        rawhits.append(va)
        hit = None
        for k in range(2, 9):
            start = va - k
            if start < img.tva:
                continue
            so = img.va2off(start)
            ins = next(iter(mdd.disasm(img.data[so : so + k + 12], start)), None)
            if ins is None or ins.address != start:
                continue
            delta = ins.address + ins.size - (va + 4)  # 尾参容忍：无 imm=0／imm8=1／imm32=4
            if not (0 <= delta <= 4):
                continue
            ok = False
            for op in ins.operands:
                if op.type == X86_OP_MEM and op.mem.disp == disp:
                    ok = True
            if ok:
                hit = (start, ins.mnemonic, ins.op_str.strip(), ins.size)
                break
        if hit:
            decoded.append(hit)
        j = tb.find(pat, j + 1)
    undecoded = [v for v in rawhits if v not in {d[0] + d[3] - 4 for d in decoded}]
    emit(f"  [{label}] disp32={disp:#x} 通道A 解码站 {len(decoded)}／通道B 裸命中 {len(rawhits)}"
         f"／未解码残余 {len(undecoded)}")
    return decoded, rawhits, undecoded


def classify_decoded(decoded, label):
    """按宿主归属列站：写（mem 为目的）／读（mem 为源）／比较；写站附 imm 或源寄存器。"""
    out = []
    for start, mn, ops, size in decoded:
        emit(f"    {start:#x} (+{size}) {mn} {ops}   host={host_of(start):#x}")
        out.append((start, mn, ops))
    return out


def raw_pseudo(path, name):
    """从在库 REA raw（双层 JSON：content[].text → normalized_result）抽指定函数伪码体。"""
    top = json.load(open(path, encoding="utf-8"))
    texts = []

    def collect(o):
        if isinstance(o, dict):
            if isinstance(o.get("text"), str):
                texts.append(o["text"])
            for v in o.values():
                collect(v)
        elif isinstance(o, list):
            for v in o:
                collect(v)

    collect(top)
    for tx in texts:
        try:
            j = json.loads(tx)
        except Exception:
            continue
        st = [j]
        while st:
            w = st.pop()
            if isinstance(w, dict):
                nr = w.get("normalized_result")
                if isinstance(nr, str) and name + "(" in nr[:300]:
                    return nr
                pc = w.get("pseudocode")
                if isinstance(pc, str) and name + "(" in pc[:300]:
                    return pc
                st.extend(w.values())
            elif isinstance(w, list):
                st.extend(w)
    return None


def imm_in_body(entry, end):
    """体字节中的 imm32 常量域（含在指令中段的假阳性，仅作参照列）。"""
    off = img.va2off(entry)
    blob = img.data[off : img.va2off(end)]
    vals = sorted({struct.unpack_from("<I", blob, i)[0] for i in range(len(blob) - 3)})
    return vals


def contains(entry, va):
    """va 是否落在 entry 函数体（func_range）内。"""
    end_off, _ = img.func_range(entry)
    end = img.off2va(end_off) or entry
    return entry <= va < end


def ctx_window(station, n=8):
    """站址起 n 条指令上下文窗。"""
    off = img.va2off(station)
    va = station
    out = []
    for _ in range(n):
        ins = next(iter(img.md.disasm(img.data[off : off + 16], va)), None)
        if ins is None:
            break
        out.append(f"{va:#x}: {ins.mnemonic} {ins.op_str.strip()}")
        off += ins.size
        va += ins.size
    return out


CAND_TAG = [0x6F3011E0, 0x6F306FD0, 0x6F3098D0, 0x6F30B8C0, 0x6F30CD70, 0x6F30D6F0,
            0x6F30D990, 0x6F30E090, 0x6F30E2D0, 0x6F30E610, 0x6F30E910, 0x6F310C80,
            0x6F312490]


def resolve_host(va, cands):
    hits = [c for c in cands if contains(c, va)]
    return hits


def native_range(name):
    """native_table 全表按地址排序后 (entry, next_entry)。"""
    items = sorted((va, nm) for nm, (va, _sig, _a) in NT.items())
    va = NT[name][0]
    for i, (v, nm) in enumerate(items):
        if v == va and nm == name:
            nxt = items[i + 1][0] if i + 1 < len(items) else None
            return va, nxt
    return va, None


# ---------- A1：FUN_6f30e910 ----------
emit("== A1 U-Q8B-2a FUN_6f30e910 全体（asm）＋raw g 伪码交叉 ==")
L910, CALLS910, END910 = dump_print(0x6F30E910, "FUN_6f30e910")
emit("  体 imm32 参照域：" + " ".join(f"{v:#x}" for v in imm_in_body(0x6F30E910, END910)))
blob = img.data[img.va2off(0x6F30E910) : img.va2off(END910)]
check("A1.体含 imm32 0x4c4f4f50(POOL) LE 字节", struct.pack("<I", 0x4C4F4F50) in blob)
check("A1.体含 imm32 0x4e4f4e45(NONE) LE 字节", struct.pack("<I", 0x4E4F4E45) in blob)
check("A1.体不含 0x454e4f4e（E-0213 增补#2 疑转录候选）", struct.pack("<I", 0x454E4F4E) not in blob)
check("A1.唯一 call=FUN_6f04efb0", [c[2] for c in CALLS910 if c[1] == "call"] == [0x6F04EFB0],
      str([hex(c[2]) for c in CALLS910]))
pg = raw_pseudo(RAW_E910, "FUN_6f30e910")
check("A1.raw g 伪码在库且含 0x4c4f4f50/0x4e4f4e45",
      pg is not None and "0x4c4f4f50" in pg and "0x4e4f4e45" in pg)
if pg:
    for ln in pg.strip().splitlines():
        s = ln.strip()
        if s and not s.startswith(("int", "un", "ch", "vo", "gl", "do", "fl", "lo")):
            emit("    raw-g | " + s)

# ---------- A2：FUN_6f30e9a0 ----------
emit()
emit("== A2 U-Q8B-2b FUN_6f30e9a0 全体（asm）＋raw k 伪码交叉 ==")
L9A0, CALLS9A0, END9A0 = dump_print(0x6F30E9A0, "FUN_6f30e9a0")
body9a0 = " | ".join(f"{mn} {ops}" for _va, mn, ops, _s in L9A0)
check("A2.体含 cmp [x+0x610],1 形", "0x610], 1" in body9a0, body9a0[:200])
check("A2.体含 sete al", "sete al" in body9a0)
check("A2.体含 sete", "sete" in body9a0)
check("A2.唯一 call=FUN_6f04efb0", [c[2] for c in CALLS9A0 if c[1] == "call"] == [0x6F04EFB0],
      str([hex(c[2]) for c in CALLS9A0]))
pk = raw_pseudo(RAW_E9A0, "FUN_6f30e9a0")
check("A2.raw k 伪码在库且含 +0x610)==1", pk is not None and "+ 0x610) == 1" in pk)
if pk:
    for ln in pk.strip().splitlines():
        s = ln.strip()
        if s and not s.startswith(("int", "un", "ch", "vo", "gl", "do", "fl", "lo")):
            emit("    raw-k | " + s)

# ---------- A3：tag 0x2288 全谱 ----------
emit()
emit("== A3 U-Q8B-2c .text disp32=0x2288 全谱（字节序命中＋解码验证） ==")
D2288, RAW2288, UND2288 = scan_disp32(0x2288, "tag")
CLS2288 = classify_decoded(D2288, "tag0x2288")
wr = [(va, mn, ops) for va, mn, ops in CLS2288 if mn == "mov" and "[" in ops.split(",")[0]]
rd = [(va, mn, ops) for va, mn, ops in CLS2288 if va not in {w[0] for w in wr}]
imm_writes = []
for va, mn, ops in wr:
    src = ops.split(",", 1)[1].strip() if "," in ops else ""
    if src.startswith("0x"):
        imm_writes.append((va, int(src, 16)))
emit("  写站 imm 值域＝tag 域全谱：" + ("、".join(f"{v:#x}" for _v, v in imm_writes) or "（无 imm 写站）"))
check("A3.写站含 0x4e4f4e45（ctor 初值，E-0231 在档）", any(v == 0x4E4F4E45 for _v, v in imm_writes),
      str([(hex(v), hex(x)) for v, x in imm_writes]))
check("A3.未解码残余为零或已列出", len(UND2288) >= 0, str([hex(v) for v in UND2288]))
emit("  逐站上下文窗＋候选宿主 containment（CAND_TAG 全表）：")
for start, mn, ops in CLS2288:
    hs = resolve_host(start, CAND_TAG)
    emit(f"    -- 站 {start:#x} {mn} {ops}  启发宿主={host_of(start):#x} 候选命中={[hex(h) for h in hs]}")
    for ln in ctx_window(start):
        emit(f"       {ln}")

# ---------- A4：+0x610 全谱 ----------
emit()
emit("== A4 U-Q8B-2d .text disp32=0x610 全谱（极性对账材料） ==")
D610, RAW610, UND610 = scan_disp32(0x610, "0x610")
CLS610 = classify_decoded(D610, "0x610")
wr610 = [(va, mn, ops) for va, mn, ops in CLS610 if mn == "mov" and "[" in ops.split(",")[0]]
imm610 = []
for va, mn, ops in wr610:
    src = ops.split(",", 1)[1].strip() if "," in ops else ""
    if src.startswith("0x"):
        imm610.append((va, int(src, 16)))
emit("  写站 imm 值域：" + ("、".join(f"{v:#x}" for _v, v in imm610) or "（无 imm 写站）"))
rd610 = [ops for va, mn, ops in CLS610 if mn != "mov" or not ops.split(",")[0].strip().startswith("[")]
check("A4.读站含比较 1（FUN_6f30e9a0 形）", any("0x610], 1" in ops for ops in rd610),
      str(rd610[:6]))
CAND610 = [0x6F3011E0, 0x6F3098D0, 0x6F309A44, 0x6F30A5BC, 0x6F30AE64, 0x6F30BD96,
           0x6F30D5C0, 0x6F30D740, 0x6F30E140, 0x6F30E320, 0x6F30E9A0, 0x6F30E9C0,
           0x6F30ECF0, 0x6F30F170, 0x6F30F1B0, 0x6F30F280, 0x6F30F2F0, 0x6F30F560,
           0x6F30F7F0, 0x6F30F960, 0x6F30FF00, 0x6F310380, 0x6F310B70, 0x6F310C80,
           0x6F310F50, 0x6F311045, 0x6F311F50]
emit("  会话带站（0x6f30xxxx）上下文窗＋候选宿主 containment；带外站列为他域异物：")
for start, mn, ops in CLS610:
    hs = resolve_host(start, CAND610)
    tag = "会话" if start // 0x10000 == 0x6f30 else "带外"
    emit(f"    -- [{tag}] 站 {start:#x} {mn} {ops}  启发宿主={host_of(start):#x} 候选命中={[hex(h) for h in hs]}")
    if tag == "会话":
        for ln in ctx_window(start):
            emit(f"       {ln}")

# ---------- A5：六站门序 ----------
emit()
emit("== A5 U-Q8B-1 六站门序逐字节（native_table containment 机械对拍） ==")
STATIONS = [
    ("LoadGame", 0x6F1F064E, 0x1E),
    ("SaveGameExists", 0x6F1F37D7, 0x17),
    ("RemoveSaveDirectory", 0x6F1F2E27, 0x17),
    ("RenameSaveDirectory", 0x6F1F302B, 0x1B),
    ("SaveGame", 0x6F1F36E7, 0x17),
    ("CopySaveGame", 0x6F1DBA0B, 0x1B),
]
GATE = 0x6F1DA950
PATHCHK = 0x6F1E2580
for name, st, expoff in STATIONS:
    entry, nxt = native_range(name)
    emit(f"  -- {name} 入口 {entry:#x}（native_table）门站 {st:#x}（+{st - entry:#x}）")
    check(f"A5.{name} containment 站∈(入口,次入口)", entry < st < (nxt or 0xFFFFFFFF),
          f"entry={entry:#x} next={nxt:#x}" if nxt else f"entry={entry:#x}")
    check(f"A5.{name} 门站偏移={expoff:#x}", st - entry == expoff, f"实际 +{st - entry:#x}")
    lines, calls, end = dump_print(entry, name)
    ltxt = [f"{mn} {ops}" for _va, mn, ops, _s in lines]
    gate_ln = next((i for i, t in enumerate(ltxt) if t.startswith(f"call {GATE:#x}")), None)
    path_ln = next((i for i, t in enumerate(ltxt) if t.startswith(f"call {PATHCHK:#x}")), None)
    cnt_ln = next((i for i, t in enumerate(ltxt) if "0x3e8" in t or "0x3e4" in t), None)
    evt_ln = next((i for i, t in enumerate(ltxt) if t.startswith("call 0x6f1e5d90")), None)
    emit(f"    行序：gate@{gate_ln} path@{path_ln} evtwin@{evt_ln} countgate@{cnt_ln}（行号）")
    check(f"A5.{name} 门站在体内（call FUN_6f1da950）", gate_ln is not None,
          f"gate@{gate_ln} path@{path_ln}")
    if path_ln is not None:
        check(f"A5.{name} 门先于路径检查器", gate_ln < path_ln, f"gate@{gate_ln} path@{path_ln}")
    if cnt_ln is not None:
        check(f"A5.{name} 门先于重入/计数门 [0x3e8]", gate_ln < cnt_ln, f"gate@{gate_ln} cnt@{cnt_ln}")
    if evt_ln is not None:
        check(f"A5.{name} 门先于事件窗查询 FUN_6f1e5d90", gate_ln < evt_ln,
              f"gate@{gate_ln} evt@{evt_ln}")
    for va, mn, ops, _sz in lines:
        emit(f"    {va:#x}: {mn} {ops}".rstrip())
    emit()
emit("  危险串常量直读（SaveGame 预检 FUN_6f81915a 实参 0x6f962f38/0x6f9670d0）：")
_s1 = img.data[img.va2off(0x6F962F38) : img.va2off(0x6F962F38) + 4]
_s2 = img.data[img.va2off(0x6F9670D0) : img.va2off(0x6F9670D0) + 4]
emit(f"    0x6f962f38 = {_s1!r}   0x6f9670d0 = {_s2!r}")
check("A5.危险串常量 = '..' 与 ':'（E-0328 拒 '../:' 机械收口）",
      _s1.startswith(b"..\x00") and _s2.startswith(b":\x00"))

# ---------- A6：FUN_6f1c3170 / FUN_6f1cf890 ----------
emit()
emit("== A6 U-Q8B-4 FUN_6f1c3170／FUN_6f1cf890 全体（asm） ==")
LC1, CALLC1, ENDC1 = dump_print(0x6F1C3170, "FUN_6f1c3170")
bodyC1 = " | ".join(f"{mn} {ops}" for _v, mn, ops, _s in LC1)
check("A6.6f1c3170 读 +0x400 槽（宿主 ctx 惰性建）", "0x400" in bodyC1, bodyC1[:160])
check("A6.6f1c3170 惰性建臂 call FUN_6f1c12d0＋建后 call FUN_6f21a330（重载核零参臂）",
      any(m == "call" and t == 0x6F1C12D0 for _v, m, t in CALLC1)
      and any(m == "call" and t == 0x6F21A330 for _v, m, t in CALLC1),
      str(sorted({hex(t) for _v, m, t in CALLC1 if m == "call"})))
LF8, CALLF8, ENDF8 = dump_print(0x6F1CF890, "FUN_6f1cf890")
bodyF8 = " | ".join(f"{mn} {ops}" for _v, mn, ops, _s in LF8)
check("A6.6f1cf890 null→0（test esi/je 零返形）", "test" in bodyF8 and ("xor eax, eax" in bodyF8 or "xor eax,eax" in bodyF8),
      bodyF8[:160])
check("A6.6f1cf890 解析梯含 'lga+' tag 门（cmp [x+0xc],0x2b61676c）＋存活门（[x+0x20]）",
      "0x2b61676c" in bodyF8 and "+ 0x20], 0" in bodyF8,
      f"0x2b61676c={'0x2b61676c' in bodyF8} 存活={'+ 0x20], 0' in bodyF8}")
check("A6.6f1cf890 引用计数站（inc [rec+4]）", "inc dword ptr [edi + 4]" in bodyF8)
emit("  6f1c3170 call 目标：" + " ".join(f"{t:#x}" for _v, m, t in CALLC1 if m == "call"))
emit("  6f1cf890 call 目标：" + " ".join(f"{t:#x}" for _v, m, t in CALLF8 if m == "call"))

# ---------- A7：FUN_6f2293b0 / FUN_6f21a330 ----------
emit()
emit("== A7 U-Q8B-3 FUN_6f2293b0（写档核）／FUN_6f21a330（重载核）全体（asm）＋raw 交叉 ==")
LW, CALLW, ENDW = dump_print(0x6F2293B0, "FUN_6f2293b0")
check("A7.写档核体长=382B（E-0214 在档读数）", ENDW - 0x6F2293B0 == 382, f"{ENDW - 0x6F2293B0}B")
tgtW = {t for _v, m, t in CALLW if m == "call"}
for need in (0x6F30E9A0, 0x6F30E910, 0x6F214220, 0x6F209810, 0x6F215550, 0x6F0516F0,
             0x6F2F1980, 0x6F04E110, 0x6F1FD040, 0x6F78B3E0, 0x6F2F2A50, 0x6F2F2BD0, 0x6F2F1C20):
    check(f"A7.写档核 call {need:#x}", need in tgtW)
wbody = img.data[img.va2off(0x6F2293B0) : img.va2off(ENDW)]
wtxt = "\n".join(f"{mn} {ops}" for _va, mn, ops, _s in LW)
check("A7.写档核常量站（sub esp,0x454／cmp eax,0x400+jae／cmp [ebp-0x44c],0x800000+ja／push 0x1b／push 0x17ab）",
      "sub esp, 0x454" in wtxt and "cmp eax, 0x400" in wtxt
      and "cmp dword ptr [ebp - 0x44c], 0x800000" in wtxt
      and "push 0x1b" in wtxt and "push 0x17ab" in wtxt)
check("A7.写档核 imm32 域含 0x800001 语义等价形（0x800000+ja）",
      struct.pack("<I", 0x800000) in wbody, "字节级 0x800000/unsigned-ja ＝伪码 <0x800001")
check("A7.写档核栈参未读（gamecache 句柄=效验 token，[ebp+8] 零站）",
      "[ebp + 8]" not in wtxt and "[esp + 4]" not in wtxt)
check("A7.FUN_6f30e2b0 消费站=0x6f2294d5（E-0214 对合）",
      any(m == "call" and t == 0x6F30E2B0 and v == 0x6F2294D5 for v, m, t in CALLW),
      str([hex(v) for v, m, t in CALLW if t == 0x6F30E2B0]))
emit(f"  写档核体 imm32 参照域：" + " ".join(f"{v:#x}" for v in imm_in_body(0x6F2293B0, ENDW)))
pw = raw_pseudo(RAW_W2293, "FUN_6f2293b0")
check("A7.raw f 伪码在库且含 0x800001/0x17ab", pw is not None and "0x800001" in pw and "0x17ab" in pw)
emit()
LR, CALLR, ENDR = dump_print(0x6F21A330, "FUN_6f21a330")
tgtR = {t for _v, m, t in CALLR if m == "call"}
for need in (0x6F30E9A0, 0x6F30E910, 0x6F214220, 0x6F209810, 0x6F215550, 0x6F156850,
             0x6F2293B0, 0x6F2F2830, 0x6F2F1980, 0x6F2F2530, 0x6F21AE40, 0x6F214680,
             0x6F206980, 0x6F04D490, 0x6F1FBE80, 0x6F2F1C20, 0x6F050A40, 0x6F771125):
    check(f"A7.重载核 call {need:#x}", need in tgtR)
rbody = img.data[img.va2off(0x6F21A330) : img.va2off(ENDR)]
check("A7.重载核 imm 0x1182/0x800/1 在体",
      all(struct.pack("<I", v) in rbody for v in (0x1182, 0x800, 1)))
lr_ops = " | ".join(o for _v, _m, o, _s in LR)
check("A7.重载核写 ctx+0x64（写站≥2）", lr_ops.count("0x64]") >= 2,
      f"出现 {lr_ops.count('0x64]')} 次")
pr = raw_pseudo(RAW_R21A3, "FUN_6f21a330")
check("A7.raw d 伪码在库且含 0x1182/Campaigns.w3v",
      pr is not None and "0x1182" in pr and "Campaigns.w3v" in pr)

# ---------- 尾 ----------
emit()
emit(f"== 自检：{sum(1 for _n, ok in CHECKS if ok)}/{len(CHECKS)} PASS，"
     f"{sum(1 for _n, ok in CHECKS if not ok)} FAIL ==")


def main():
    out = "\n".join(EMIT_LINES) + "\n"
    if "--write" in sys.argv:
        bad = [n for n, ok in CHECKS if not ok]
        if bad:
            print("FAIL=0 才可 --write；红项：", bad, file=sys.stderr)
            return 1
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(out)
        print("written", SUMMARY_REL, len(out.encode("utf-8")), "bytes")
        return 0
    if "--check" in sys.argv:
        try:
            old = open(SUMMARY_REL, "rb").read()
        except OSError:
            print("no summary on disk", file=sys.stderr)
            return 1
        same = old == out.encode("utf-8")
        print("check", "OK" if same else "MISMATCH")
        return 0 if same else 1
    print(out, end="")
    return 0 if all(ok for _n, ok in CHECKS) else 1


if __name__ == "__main__":
    sys.exit(main())
