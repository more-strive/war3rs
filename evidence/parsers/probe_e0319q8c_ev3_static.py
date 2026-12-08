# -*- coding: utf-8 -*-
"""Q8B-EV3 静态取证探针：E-0319 增补（Q8B-EV2，R155）沿留五件零桥定谳（BNet 动态 tag 他机项维持登记除外）。

用法：
  python -I evidence/parsers/probe_e0319q8c_ev3_static.py          # 打印并自检（FAIL=0 才可 --write）
  python -I evidence/parsers/probe_e0319q8c_ev3_static.py --write  # 落盘摘要（LF）
  python -I evidence/parsers/probe_e0319q8c_ev3_static.py --check  # 校验盘面摘要字节一致

面（对局线 Q8B-EV3 纯取证窗 2026-12-08；零 REA job、零 crates/、零 War3.exe 启动/attach、零运行期探针）：
  B1 重载核旧格式支 A：FUN_6f214680 全体（thiscall ctx, "Campaigns.w3v", 1）＋调用者三通道。
  B2 重载核旧格式支 B：FUN_6f206980 全体（thiscall &store, edx=FUN_6f214680 返回值）＋调用者三通道。
  B3 重载核 param_1 臂体：FUN_6f21ae40 全体（thiscall &ctx+0x3c, 0）＋调用者三通道。
  B4 惰建被调体：FUN_6f1c12d0 全体（thiscall &slot[host+0x400], 0,0,0）＋调用者三通道。
  B5 +0x610 读站体 A：FUN_6f312490 全体（E-0213 发送门溢出处理；0x2288 tag 读站 0x6f312490）＋调用者三通道。
  B6 +0x610 读站体 B：FUN_6f310c80 全体（泵链三比较 0x6f310d69/d9c/dc9）＋调用者三通道。
  B7 U-Q8B-2 间接寻址（寄存器算址）+0x610 写站扫描＝收口/证否：
     通道a imm32 算址域 backward-decode（add/sub/mov-reg/B8+r/C7 值存域分类）＋同寄存器前向 sink 走查；
     通道b lea disp32=0x610 六站（EV2 A4 在档）下游 sink 走查；
     通道c direct disp32=0x610 全谱复读（对 EV2 A4 基线表机械等值）。
  B8 U-Q8B-1 六站门后尾段逐句定性：六站体＋FUN_6f1c3170／FUN_6f21a330 重derivation 对 EV2 摘要 A5/A6/A7
     listing 机械等值（HEAD 保真）＋逐站尾向量/路径检查参元组/门极性/拒面计数性机械钉。

输出确定性（capstone 线性解码、同字节同输出）；宿主归属＝零桥静态启发（E8 目标∪锚点集 greatest≤站），
仅作归属注记不作定谳（负结论另需双通道）。会话带定义沿 EV2：站址 //0x10000==0x6f30。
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
from capstone.x86 import X86_OP_MEM, X86_OP_IMM, X86_OP_REG

_spec = importlib.util.spec_from_file_location(
    "cells", os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py")
)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

from probe_e0324_doodad_audio_static import parse_native_table

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0319q8c-ev3-static.txt")
EV2_SUMMARY = os.path.join("evidence", "summaries", "e0319q8b-ev2-static.txt")
EV2_SHA256 = "0dd3b7c4b8a1b160ff40a3008b1702609347f005a7e3f5878b0c0735dff27801"

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


img = C.Img(GAME)

# ---------- 通用（机制同 probe_e0319q8b_ev2_static.py） ----------


def fn_dump(entry, limit=8000):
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


def contains(entry, va):
    end_off, _ = img.func_range(entry)
    end = img.off2va(end_off) or entry
    return entry <= va < end


def scan_disp32(disp, label):
    """通道 A：字节序命中＋逐站解码验证（k∈2..9，尾参容忍同 EV2）。通道 B：裸命中清单。"""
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
        for k in range(2, 10):
            start = va - k
            if start < img.tva:
                continue
            so = img.va2off(start)
            ins = next(iter(mdd.disasm(img.data[so : so + k + 12], start)), None)
            if ins is None or ins.address != start:
                continue
            delta = ins.address + ins.size - (va + 4)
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


def scan_imm32(imm, label):
    """imm32 算址域 backward-decode：指令以 imm 为立即数操作数（add/sub/mov/cmp/c7/imul…）。"""
    tb = img.data[img.traw : img.traw + img.tn]
    pat = struct.pack("<I", imm)
    mdd = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    mdd.detail = True
    decoded, rawhits = [], []
    j = tb.find(pat)
    while j >= 0:
        va = img.tva + j
        rawhits.append(va)
        hit = None
        for k in range(1, 4):
            start = va - k
            if start < img.tva:
                continue
            so = img.va2off(start)
            ins = next(iter(mdd.disasm(img.data[so : so + k + 12], start)), None)
            if ins is None or ins.address != start:
                continue
            if ins.address + ins.size != va + 4:
                continue
            ok = False
            for op in ins.operands:
                if op.type == X86_OP_IMM and op.imm == imm:
                    ok = True
            if ok:
                hit = (start, ins.mnemonic, ins.op_str.strip(), ins.size)
                break
        if hit:
            decoded.append(hit)
        j = tb.find(pat, j + 1)
    undecoded = [v for v in rawhits if v not in {d[0] + d[3] - 4 for d in decoded}]
    emit(f"  [{label}] imm32={imm:#x} 通道A 解码站 {len(decoded)}／通道B 裸命中 {len(rawhits)}"
         f"／未解码残余 {len(undecoded)}")
    return decoded, rawhits, undecoded


def call_sites(target):
    """三通道调用者：E8 直调（backward-decode 对齐验证）／E9 尾跳（同法）／全节 imm32（按节列）。

    返回 (e8_sites, e9_sites, imm_hits=[(sec, va)])。E8/E9 只收「自 va-k 解码恰为 call/jmp 且
    目标==target」的对齐站（e8 内字节假阳性排除）。"""
    tb = img.data[img.traw : img.traw + img.tn]
    mdd = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    e8, e9 = [], []
    for i in range(len(tb) - 5):
        b = tb[i]
        if b != 0xE8 and b != 0xE9:
            continue
        va = img.tva + i
        rel = struct.unpack_from("<i", tb, i + 1)[0]
        if va + 5 + rel != target:
            continue
        ok = False
        for k in range(1, 11):
            st = va - k
            if st < img.tva:
                continue
            ins = next(iter(mdd.disasm(img.data[img.va2off(st) : img.va2off(st) + k + 8], st)), None)
            if ins is not None and ins.address == st and ins.address + ins.size == va:
                ok = True  # 前一指令恰止于 va ⇒ E8/E9 为真指令起点
                break
        if ok:
            ins2 = next(iter(mdd.disasm(img.data[img.va2off(va) : img.va2off(va) + 8], va)), None)
            if ins2 is not None and ins2.mnemonic == ("call" if b == 0xE8 else "jmp"):
                try:
                    if int(ins2.op_str, 16) == target:
                        (e8 if b == 0xE8 else e9).append(va)
                except ValueError:
                    pass
    imm_hits = []
    for s in img.secs:
        name, sva, vsize, raw, rsize, chars = s
        blob = img.data[raw : raw + rsize]
        j = blob.find(struct.pack("<I", target))
        while j >= 0:
            imm_hits.append((name, img.off2va(raw + j)))
            j = blob.find(struct.pack("<I", target), j + 1)
    return e8, e9, imm_hits


def caller_report(entry, label):
    emit(f"  {label} 调用者三通道：")
    e8, e9, imm = call_sites(entry)
    emit(f"    E8 直调 {len(e8)} 站：" + " ".join(f"{v:#x}(host={hx(host_of(v))})" for v in e8))
    emit(f"    E9 尾跳 {len(e9)} 站：" + " ".join(f"{v:#x}(host={hx(host_of(v))})" for v in e9))
    per = {}
    for name, va in imm:
        per[name] = per.get(name, 0) + 1
    emit(f"    全节 imm32 {len(imm)} 处（按节 {' '.join(f'{k}:{v}' for k, v in sorted(per.items()))}）："
         + " ".join(f"{va:#x}" for _n, va in imm))
    return e8, e9, imm


_MDD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
_MDD.detail = True


def reg_forward_window(site_va, site_size, seed_regs, maxins=24):
    """自 site 指令之后线性前视（≤maxins 条，tracked 集空/ret 止）：tracked 寄存器集合的 sink 报告。

    sink＝以 tracked 寄存器为基址（index==0）的内存读/写（W/R）；含 reg 的 call/push 实参
    （CALL/PUSH）；mov r2,reg 与 lea r2,[reg]（disp==0）记复制并继续；其余写 reg 即失踪。
    返回 [(va, mn, ops, tag)]。"""
    tracked = set(seed_regs)
    off = img.va2off(site_va + site_size)
    va = site_va + site_size
    out = []
    for _ in range(maxins):
        ins = next(iter(_MDD.disasm(img.data[off : off + 16], va)), None)
        if ins is None:
            break
        mn, ops = ins.mnemonic, ins.op_str.strip()
        tag = ""
        mem_write = False
        for op in ins.operands:
            if op.type == X86_OP_MEM and op.mem.index == 0 \
               and ins.reg_name(op.mem.base) in tracked:
                if op.access & capstone.CS_AC_WRITE:
                    mem_write = True
        if mem_bases_any(ins, tracked):
            tag = "W" if mem_write else "R"
        if mn in ("call", "push") and any(r in ops for r in tracked):
            tag = (tag + "+" if tag else "") + mn.upper()
        out.append((va, mn, ops, tag))
        if mn == "jmp":
            break
        rd, wr = ins.regs_access()
        wnames = {ins.reg_name(r) for r in wr}
        added, killed = set(), set()
        if mn == "mov" and len(ins.operands) == 2 and ins.operands[0].type == X86_OP_REG \
           and ins.operands[1].type == X86_OP_REG:
            dstn = ins.reg_name(ins.operands[0].reg)
            srcn = ins.reg_name(ins.operands[1].reg)
            if srcn in tracked:
                added.add(dstn)
        elif mn == "lea" and len(ins.operands) == 2 and ins.operands[0].type == X86_OP_REG \
                and ins.operands[1].type == X86_OP_MEM and ins.operands[1].mem.index == 0 \
                and ins.operands[1].mem.disp == 0:
            dstn = ins.reg_name(ins.operands[0].reg)
            basen = ins.reg_name(ins.operands[1].mem.base)
            if basen in tracked:
                added.add(dstn)
        for r in tracked:
            if r in wnames and r not in added:
                killed.add(r)
        tracked |= added
        tracked -= killed
        if not tracked or mn == "ret":
            break
        off += ins.size
        va += ins.size
    return out


def mem_bases_any(ins, tracked):
    for op in ins.operands:
        if op.type == X86_OP_MEM and op.mem.index == 0 \
           and ins.reg_name(op.mem.base) in tracked:
            return True
    return False


def window_emit(win):
    for va, mn, ops, tag in win:
        emit(f"       {va:#x}: {mn} {ops}" + (f"   [{tag}]" if tag else ""))


# ---------- EV2 摘要 listing 解析（A5/A6/A7 保真基） ----------


def parse_ev2_blocks(path):
    """解析 EV2 摘要中全部「  [name] 0x..（…条）」指令块：按连续 run 收集，同名取最后一个 run
    （A5 六站为「全文转录＋行序/PASS＋干净复转录」同头双段形，末 run＝干净段）。

    返回 {name: [ "mn ops", ...]}。"""
    blocks = {}
    state = {"cur": None, "run": []}

    def flush():
        if state["cur"] is not None and state["run"]:
            blocks[state["cur"]] = state["run"]
        state["run"] = []

    for ln in open(path, encoding="utf-8").read().splitlines():
        if ln.startswith("  [") and "] 0x" in ln and "条）" in ln:
            flush()
            state["cur"] = ln[3 : ln.index("]")]
            continue
        if state["cur"] is not None:
            if ln.startswith("    0x") and ": " in ln:
                state["run"].append(ln.split(": ", 1)[1].rstrip())
            else:
                flush()
    flush()
    return blocks


EV2 = parse_ev2_blocks(EV2_SUMMARY)


def ev2_fidelity(entry, name, label):
    """重derivation 体与 EV2 在档 listing 机械等值（逐行 mnemonic+ops 全等）。"""
    lines, calls, end = fn_dump(entry)
    mine = [f"{mn} {ops}".rstrip() for _va, mn, ops, _s in lines]
    theirs = [s.rstrip() for s in EV2.get(name, [])]
    emit(f"  [{label}] {name} 保真：本跑 {len(mine)} 条 vs EV2 {name} 在档 {len(theirs)} 条")
    check(f"{label} 体与 EV2 listing 机械等值（HEAD 保真）",
          mine == theirs and len(mine) > 0,
          f"行数 {len(mine)}=={len(theirs)}" if mine == theirs else
          f"首异行={next((i for i, (a, b) in enumerate(zip(mine, theirs)) if a != b), 'len')}")
    return lines, calls, end


def has_run(txt, seq):
    """txt 中存在与 seq 完全一致的连续行窗。"""
    n = len(seq)
    return any(txt[i : i + n] == seq for i in range(len(txt) - n + 1))


def hx(v):
    return f"{v:#x}" if v is not None else "?"


# ---------- B1：FUN_6f214680（旧格式支 A） ----------
emit("== B1 重载核旧格式支 A：FUN_6f214680 全体（thiscall ctx, \"Campaigns.w3v\", 1） ==")
import hashlib
_ev2_sha = hashlib.sha256(open(EV2_SUMMARY, "rb").read()).hexdigest()
check("B0.EV2 摘要 sha256 机械钉（盘面文件实测==R155 登记值）", _ev2_sha == EV2_SHA256, _ev2_sha)
check("B0.Game.dll sha256 机械钉", img.sha256 == GAME_DLL_SHA256, img.sha256)
L14680, CALL14680, END14680 = dump_print(0x6F214680, "FUN_6f214680")
emit("  call 目标：" + " ".join(f"{t:#x}" for _v, m, t in CALL14680 if m == "call"))
caller_report(0x6F214680, "FUN_6f214680")

# ---------- B2：FUN_6f206980（旧格式支 B） ----------
emit()
emit("== B2 重载核旧格式支 B：FUN_6f206980 全体（thiscall &store, edx=A 返回值） ==")
L206980, CALL206980, END206980 = dump_print(0x6F206980, "FUN_6f206980")
emit("  call 目标：" + " ".join(f"{t:#x}" for _v, m, t in CALL206980 if m == "call"))
caller_report(0x6F206980, "FUN_6f206980")

# ---------- B3：FUN_6f21ae40（param_1 臂体） ----------
emit()
emit("== B3 重载核 param_1 臂体：FUN_6f21ae40 全体（thiscall &ctx+0x3c, 0） ==")
L21AE40, CALL21AE40, END21AE40 = dump_print(0x6F21AE40, "FUN_6f21ae40")
emit("  call 目标：" + " ".join(f"{t:#x}" for _v, m, t in CALL21AE40 if m == "call"))
caller_report(0x6F21AE40, "FUN_6f21ae40")

# ---------- B4：FUN_6f1c12d0（惰建被调体） ----------
emit()
emit("== B4 惰建被调体：FUN_6f1c12d0 全体（thiscall &slot[host+0x400], 0,0,0） ==")
L1C12D0, CALL1C12D0, END1C12D0 = dump_print(0x6F1C12D0, "FUN_6f1c12d0")
emit("  call 目标：" + " ".join(f"{t:#x}" for _v, m, t in CALL1C12D0 if m == "call"))
caller_report(0x6F1C12D0, "FUN_6f1c12d0")

# ---------- B5：FUN_6f312490（+0x610 读站体 A／E-0213 发送门溢出处理） ----------
emit()
emit("== B5 +0x610 读站体 A：FUN_6f312490 全体（E-0213 发送门溢出处理；A3 在档 0x2288 tag 读站=本体） ==")
L12490, CALL12490, END12490 = dump_print(0x6F312490, "FUN_6f312490")
b12490 = " | ".join(f"{mn} {ops}" for _va, mn, ops, _s in L12490)
check("B5.体含 [ecx+0x2288] tag 读站（EV2 A3 站 0x6f312490）", "0x2288" in b12490, b12490[:200])
emit("  call 目标：" + " ".join(f"{t:#x}" for _v, m, t in CALL12490 if m == "call"))
caller_report(0x6F312490, "FUN_6f312490")

# ---------- B6：FUN_6f310c80（+0x610 读站体 B／泵链三比较） ----------
emit()
emit("== B6 +0x610 读站体 B：FUN_6f310c80 全体（EV2 A4 泵链三比较 0x6f310d69/d9c/dc9） ==")
L10C80, CALL10C80, END10C80 = dump_print(0x6F310C80, "FUN_6f310c80")
b10c80 = " | ".join(f"{mn} {ops}" for _va, mn, ops, _s in L10C80)
for st, frag in ((0x6F310D69, "cmp dword ptr [esi + 0x610], 1"),
                 (0x6F310D9C, "cmp dword ptr [esi + 0x610], 0"),
                 (0x6F310DC9, "cmp edi, dword ptr [esi + 0x610]")):
    check(f"B6.泵链三比较站 {st:#x} 在体且形一致", f"{st:#x}: {frag}" in
          " ".join(f"{va:#x}: {mn} {ops}" for va, mn, ops, _s in L10C80))
check("B6.体含 0x2288 tag 读站（EV2 A3 站 0x6f310d86）", "0x2288" in b10c80)
emit("  call 目标：" + " ".join(f"{t:#x}" for _v, m, t in CALL10C80 if m == "call"))
caller_report(0x6F310C80, "FUN_6f310c80")

# ---------- B7：间接寻址 +0x610 写站扫描 ----------
emit()
emit("== B7 U-Q8B-2 间接寻址（寄存器算址）+0x610 写站扫描＝收口/证否（R155 负结论限 direct disp32 域） ==")
emit("  通道c direct disp32=0x610 全谱复读（对 EV2 A4 基线机械等值）：")
D610, RAW610, UND610 = scan_disp32(0x610, "0x610-direct")
check("B7.direct 域解码站数=58（EV2 A4 基线）", len(D610) == 58, f"{len(D610)}")


def in_sess(va):
    """会话带＝CNetSession 函数域 0x6f300000..0x6f320000（EV2 A4 代码级 //0x10000==0x6f30 把
    0x6f31xxxx 复位站划带外；本窗按函数域定义收口，EV2 prose 五站全入域）。"""
    return 0x6F300000 <= va < 0x6F320000


wr610 = [(va, mn, ops, sz) for va, mn, ops, sz in D610
         if mn == "mov" and "[" in ops.split(",")[0].strip()]
sess_wr = [va for va, _mn, _ops, _sz in wr610 if in_sess(va)]
check("B7.direct 域会话带写站集=EV2 prose 五站（ctor/walk×2/latch/复位，imm 值域 {0×4,1×1}；"
      "EV2 prose「{0×5,1×1}」差一格＝勘误候选）",
      sess_wr == [0x6F3014FC, 0x6F309B3C, 0x6F309BCA, 0x6F309C07, 0x6F312194],
      str([hex(v) for v in sess_wr]))
lea610 = [(va, mn, ops, sz) for va, mn, ops, sz in D610 if mn == "lea"]
check("B7.lea disp32=0x610 站集=EV2 A4 六站（全带外）",
      sorted(v for v, _m, _o, _s in lea610)
      == sorted([0x6F36047B, 0x6F361519, 0x6F364A0E, 0x6F364A2D, 0x6F366D75, 0x6F7B9E99]),
      str([hex(v) for v, _m, _o, _s in lea610]))
emit("  通道a imm32 算址域 backward-decode（add/sub/mov/cmp/值存 c7 分类）：")
I610, IRAW610, IUND610 = scan_imm32(0x610, "0x610-imm")
disp_positions = set()
for d0, _mn, _ops, dsize in D610:
    ins = next(iter(_MDD.disasm(img.data[img.va2off(d0) : img.va2off(d0) + 16], d0)), None)
    trail = ins is not None and ins.operands and ins.operands[-1].type == X86_OP_IMM \
        and ins.operands[-1].size == 4
    disp_positions.add(d0 + dsize - 4 - (4 if trail else 0))
imm_starts = {d[0] + d[3] - 4 for d in I610}
strays = sorted(set(IUND610) - disp_positions)
overlap = sorted(disp_positions & imm_starts)
emit("  杂散残余全列（非 disp 位、非 imm 解码站的裸命中，全带外）：")
for v in strays:
    emit(f"    {v:#x}  host={hx(host_of(v))}")
emit(f"  imm 站与 disp 位字节重叠 {len(overlap)} 处（misaligned 双解＝伪站候选，须对齐验证）：")
for v in overlap:
    emit(f"    {v:#x}")
_sweep_cache = {}


def aligned_starts(host):
    if host not in _sweep_cache:
        starts = set()
        if host is not None:
            end_off, _ = img.func_range(host)
            end = img.off2va(end_off) or host
            va = host
            while va < end:
                ins = next(iter(_MDD.disasm(img.data[img.va2off(va) : img.va2off(va) + 16], va)),
                           None)
                if ins is None:
                    break
                starts.add(va)
                va += ins.size
        _sweep_cache[host] = starts
    return _sweep_cache[host]


def local_aligned(site):
    """局部重同步对齐验证：回溯 ≤64B 内最近 rel32 验证过的 call/jmp 边界，自其后前向线性解码；
    恰达 site 起点＝对齐。返回 True/False/None（无边界可借＝未定，交宿主 sweep 判）。"""
    for back in range(1, 65):
        st = site - back
        if st < img.tva:
            break
        if img.data[img.va2off(st)] not in (0xE8, 0xE9):
            continue
        okstart = False
        for k in range(1, 11):
            s2 = st - k
            if s2 < img.tva:
                break
            ins = next(iter(_MDD.disasm(img.data[img.va2off(s2) : img.va2off(s2) + k + 8], s2)),
                       None)
            if ins is not None and ins.address == s2 and ins.address + ins.size == st:
                okstart = True  # 前一指令恰止于 st ⇒ E8/E9 为真指令起点
                break
        if not okstart:
            continue
        va = st + 5
        while va <= site:
            ins = next(iter(_MDD.disasm(img.data[img.va2off(va) : img.va2off(va) + 16], va)),
                       None)
            if ins is None:
                return False
            if va == site:
                return True
            va += ins.size
        return False
    return None


ARITH = ("add", "sub", "adc", "sbb")
sess_indirect_w = []
for start, mn, ops, size in I610:
    band = "会话" if in_sess(start) else "带外"
    dst = ops.split(",")[0].strip() if "," in ops else ""
    kind = ("算址" if mn in ARITH else
            ("值存" if mn == "mov" and "[" in dst else
             ("mov-reg" if mn == "mov" else "非算址")))
    _local = local_aligned(start)
    aligned = True if _local is True else (
        start in aligned_starts(host_of(start)) if _local is None else False)
    emit(f"    -- [{band}]{'' if aligned else ' [ghost 非指令边界＝misaligned 伪站]'} {kind} 站 "
         f"{start:#x} {mn} {ops}  host={hx(host_of(start))}"
         + (f"  对齐={'局部重同步' if _local is True else '宿主 sweep' if _local is None else 'ghost'}"))
    if not aligned:
        continue
    if mn in ARITH and dst in ("eax", "ebx", "ecx", "edx", "esi", "edi"):
        win = reg_forward_window(start, size, {dst})
        window_emit(win)
        if in_sess(start) and any(t.startswith("W") for _v, _m, _o, t in win):
            sess_indirect_w.append(start)
    elif mn in ARITH:
        emit(f"       （栈帧算址 {dst}，不计入指针算址域）")
emit("  通道b lea disp32=0x610 六站下游 sink 走查（EV2 A4 在档站复走）：")
for start, mn, ops, size in lea610:
    dst = ops.split(",")[0].strip()
    band = "会话" if in_sess(start) else "带外"
    emit(f"    -- [{band}] lea 站 {start:#x} {mn} {ops}  host={hx(host_of(start))}")
    win = reg_forward_window(start, size, {dst})
    window_emit(win)
    if in_sess(start) and any(t.startswith("W") for _v, _m, _o, t in win):
        sess_indirect_w.append(start)
check("B7.会话带间接寻址 +0x610 写站=0（通道a 对齐算址域＋通道b lea 下游收口；W sink 零命中）",
      len(sess_indirect_w) == 0,
      str([hex(v) for v in sess_indirect_w]) or "负结论带界：imm32 单常量域；加减链拆分变形=固有界")

# ---------- B8：六站门后尾段逐句定性＋EV2 A5/A6/A7 保真 ----------
emit()
emit("== B8 U-Q8B-1 六站门后尾段逐句定性（listing 保真机械对拍＋尾向量/参元组/极性/拒面计数性） ==")
GATE_HEX = "0x6f1da950"
STATIONS = [
    ("LoadGame", 0x6F1F0630, 0x6F1F064E, "je 0x6f1f0691",
     [0x6F1DA950, 0x6F0516F0, 0x6F1E2580, 0x6F1C9BF0, 0x6F771125]),
    ("SaveGameExists", 0x6F1F37C0, 0x6F1F37D7, "jne 0x6f1f37ef",
     [0x6F1DA950, 0x6F771125, 0x6F1FBA20, 0x6F1E2580, 0x6F156850, 0x6F771125]),
    ("RemoveSaveDirectory", 0x6F1F2E10, 0x6F1F2E27, "jne 0x6f1f2e41",
     [0x6F1DA950, 0x6F771125, 0x6F1FBA20, 0x6F1E2580, 0x6F156DC0, 0x6F771125]),
    ("RenameSaveDirectory", 0x6F1F3010, 0x6F1F302B, "jne 0x6f1f3046",
     [0x6F1DA950, 0x6F771125, 0x6F1FBA20, 0x6F1FBA20, 0x6F1E2580, 0x6F1E2580,
      0x6F156E00, 0x6F771125]),
    ("SaveGame", 0x6F1F36D0, 0x6F1F36E7, "je 0x6f1f377e",
     [0x6F1DA950, 0x6F0516F0, 0x6F81915A, 0x6F81915A, 0x6F1E2580, 0x6F1CABF0,
      0x6F1C2EF0, 0x6F27BE80, 0x6F771125]),
    ("CopySaveGame", 0x6F1DB9F0, 0x6F1DBA0B, "je 0x6f1dbb21",
     [0x6F1DA950, 0x6F1E5D90, 0x6F1FBA20, 0x6F1FBA20, 0x6F1E2580, 0x6F156850, 0x6F1E2580,
      0x6F120634, 0x6F154230, 0x6F156550, 0x6F156430, 0x6F156410, 0x6F771125, 0x6F771125]),
]
PATHCHK = 0x6F1E2580


def arg_pushes_before(lines, idx):
    """call 行 idx 前紧邻实参压栈序列（push 收集；lea/mov 寄存器准备行跳过；其余止）。"""
    args = []
    j = idx - 1
    while j >= 0:
        _va, mn, ops, _s = lines[j]
        dst = ops.split(",")[0].strip() if "," in ops else ""
        if mn == "push":
            args.append(ops)
        elif mn in ("lea", "mov") and dst in ("eax", "ebx", "ecx", "edx", "esi", "edi"):
            pass
        else:
            break
        j -= 1
    return args


def line_window(lines, start_mn, stop_mn):
    """[start_mn 起, stop_mn 止含] 的 mnemonic+ops 行窗。"""
    txt = [f"{mn} {ops}".rstrip() for _va, mn, ops, _s in lines]
    i = next((k for k, t in enumerate(txt) if t == start_mn), None)
    if i is None:
        return None
    j = next((k for k in range(i, len(txt)) if txt[k] == stop_mn), None)
    return txt[i : j + 1] if j is not None else None


for name, entry, gate_va, gate_jcc, exp_calls in STATIONS:
    lines, calls, end = fn_dump(entry)
    ev2_fidelity(entry, name, f"B8.{name}")
    call_seq = [t for _va, m, t in calls if m == "call"]
    check(f"B8.{name} call 序全等（门→…→security）", call_seq == exp_calls,
          f"{[hex(t) for t in call_seq]}" if call_seq != exp_calls else f"{len(call_seq)} 站")
    txt = [f"{mn} {ops}".rstrip() for _va, mn, ops, _s in lines]
    gi = next(k for k, t in enumerate(txt) if t == f"call {GATE_HEX}")
    emit(f"  -- {name} {entry:#x} 门站 {gate_va:#x}（+{gate_va - entry:#x}）")
    check(f"B8.{name} 门后两行=test eax, eax＋{gate_jcc}",
          txt[gi + 1 : gi + 3] == ["test eax, eax", gate_jcc], " | ".join(txt[gi + 1 : gi + 3]))
    pi = next((k for k, t in enumerate(txt) if t.startswith(f"call {PATHCHK:#x}")), None)
    if pi is not None and name != "SaveGame":
        args = arg_pushes_before(lines, pi)
        emit(f"     路径检查参元组（push 序）：{args}")
        check(f"B8.{name} 路径检查参元组", len(args) == 4,
              " ".join(args))
    for ci in range(gi + 1, len(txt)):
        if txt[ci].startswith("call ") and txt[ci] != f"call {GATE_HEX}":
            tgt = txt[ci].split()[1]
            ai = next((k for k, (_va, mn, _o, _s) in enumerate(lines)
                       if f"{mn} {_o}".rstrip() == txt[ci]), None)
            args = arg_pushes_before(lines, ai) if ai is not None else []
            emit(f"     尾站 {ci}: {txt[ci]}  args(push 序)={args}")
    emit()

# SaveGame 专项（危险串预检/空串站/重入锁/置锁后死支沿注）
LS, CALLS_, ENDS_ = fn_dump(0x6F1F36D0)
txtS = [f"{mn} {ops}".rstrip() for _va, mn, ops, _s in LS]
check("B8.SaveGame 空串站（test esi→je＋cmp byte ptr [esi], 0→je 连续行窗）",
      has_run(txtS, ["test esi, esi", "je 0x6f1f377e", "cmp byte ptr [esi], 0", "je 0x6f1f377e"]),
      str(txtS[txtS.index("test esi, esi") : txtS.index("test esi, esi") + 4]))
w_danger = line_window(LS, "mov edx, 0x6f962f38", "call 0x6f81915a")
check("B8.SaveGame 危险串预检一实参 edx=0x6f962f38（'..'）", w_danger is not None
      and w_danger == ["mov edx, 0x6f962f38", "mov ecx, esi", "call 0x6f81915a"], str(w_danger))
w_danger2 = line_window(LS, "mov edx, 0x6f9670d0", "call 0x6f81915a")
check("B8.SaveGame 危险串预检二实参 edx=0x6f9670d0（':'）", w_danger2 is not None
      and w_danger2 == ["mov edx, 0x6f9670d0", "mov ecx, esi", "call 0x6f81915a"], str(w_danger2))
check("B8.SaveGame 重入锁 cmp [edi+0x3e4],0＋jne 出口", "cmp dword ptr [edi + 0x3e4], eax" in txtS
      and "jne 0x6f1f377d" in txtS)
check("B8.SaveGame 置锁站 mov dword ptr [edi + 0x3e4], 1", "mov dword ptr [edi + 0x3e4], 1" in txtS)
check("B8.SaveGame 锁无复位（0x3e4←0 零站＝锁泄漏面沿注不建模）",
      not any(t == "mov dword ptr [edi + 0x3e4], 0" for t in txtS))
w_lock = line_window(LS, "push eax", "call 0x6f1e2580")
check("B8.SaveGame 置锁后路径检查窗（push eax×3＋0x104＋锁写＋ecx=esi→死支沿注）",
      w_lock == ["push eax", "push eax", "push eax", "push 0x104",
                 "lea edx, [ebp - 0x108]", "mov dword ptr [edi + 0x3e4], 1",
                 "mov ecx, esi", "call 0x6f1e2580"], str(w_lock))

# SaveGameExists 专项（路径检查返回值弃置）
LE, _c, _e = fn_dump(0x6F1F37C0)
txtE = [f"{mn} {ops}".rstrip() for _va, mn, ops, _s in LE]
piE = next(k for k, t in enumerate(txtE) if t.startswith(f"call {PATHCHK:#x}"))
fiE = next(k for k, t in enumerate(txtE) if t.startswith("call 0x6f156850"))
check("B8.SaveGameExists 路径检查返回值弃置（pathchk→156850 间无 test eax）",
      fiE - piE == 2 and txtE[piE + 1] == "lea ecx, [ebp - 0x108]",
      " | ".join(txtE[piE : fiE]))
argsE = arg_pushes_before(LE, piE)
check("B8.SaveGameExists 路径检查参元组=(0x104,0,0,1)",
      argsE == ["0x104", "0", "0", "1"], str(argsE))

# RemoveSaveDirectory 专项
LR_, _c, _e = fn_dump(0x6F1F2E10)
txtR = [f"{mn} {ops}".rstrip() for _va, mn, ops, _s in LR_]
piR = next(k for k, t in enumerate(txtR) if t.startswith(f"call {PATHCHK:#x}"))
argsR = arg_pushes_before(LR_, piR)
check("B8.RemoveSaveDirectory 路径检查参元组=(0x104,1,1,1)＋失败 je 0x6f1f2e30（xor eax,eax ret 0 形）",
      argsR == ["0x104", "1", "1", "1"] and txtR[piR + 2] == "je 0x6f1f2e30", str(argsR))
ciR = next(k for k, t in enumerate(txtR) if t.startswith("call 0x6f156dc0"))
check("B8.RemoveSaveDirectory 提交=FUN_6f156dc0(edx=1)",
      txtR[ciR - 2] == "mov edx, 1", " | ".join(txtR[ciR - 2 : ciR]))

# RenameSaveDirectory 专项
LN, _c, _e = fn_dump(0x6F1F3010)
txtN = [f"{mn} {ops}".rstrip() for _va, mn, ops, _s in LN]
piN = [k for k, t in enumerate(txtN) if t.startswith(f"call {PATHCHK:#x}")]
argsN1 = arg_pushes_before(LN, piN[0])
argsN2 = arg_pushes_before(LN, piN[1])
check("B8.RenameSaveDirectory 两路径检查参元组=(0x104,1,1,1)/(0x104,1,0,1)＋双双 je 0x6f1f3034",
      argsN1 == ["0x104", "1", "1", "1"] and argsN2 == ["0x104", "1", "0", "1"]
      and txtN[piN[0] + 2] == "je 0x6f1f3034" and txtN[piN[1] + 2] == "je 0x6f1f3034",
      f"{argsN1} / {argsN2}")

# CopySaveGame 专项（事件窗/计数门/计数站先于路径检查/已计数拒面五支）
LC, _c, _e = fn_dump(0x6F1DB9F0)
txtC = [f"{mn} {ops}".rstrip() for _va, mn, ops, _s in LC]
for frag in ("call 0x6f1e5d90", "add eax, 0x80200", "cmp eax, 0x80303", "cmp eax, 0x80300",
             "cmp eax, 0x10", "jge 0x6f1dbb21", "inc eax", "mov dword ptr [ecx + 0x3e8], eax"):
    check(f"B8.CopySaveGame 在体行 {frag}", frag in txtC)
cnt_i = next(k for k, t in enumerate(txtC) if t == "mov dword ptr [ecx + 0x3e8], eax")
post_rejects = [t for t in txtC[cnt_i:] if t.startswith("je 0x6f1dbb21")]
check("B8.CopySaveGame 计数站后拒面五支（路径检查×2＋156850＋156430＋156410→全已计数）",
      len(post_rejects) == 5, f"{len(post_rejects)} 支")
pre_rejects = [t for t in txtC[:cnt_i] if t.startswith(("je 0x6f1dbb21", "jne 0x6f1dbb21",
                                                        "jge 0x6f1dbb21"))]
check("B8.CopySaveGame 计数站前拒面三支（门/game-over 窗/计数门）＝不计数", len(pre_rejects) == 3,
      str(pre_rejects))
piC = [k for k, t in enumerate(txtC) if t.startswith(f"call {PATHCHK:#x}")]
argsC = [arg_pushes_before(LC, k) for k in piC]
check("B8.CopySaveGame 两路径检查参元组=(0x104,0,0,1)×2",
      argsC == [["0x104", "0", "0", "1"], ["0x104", "0", "0", "1"]], str(argsC))

# 重载核旧格式支/param_1 臂窗（EV2 A7 注册窗机械等值）
ev2_fidelity(0x6F1C3170, "FUN_6f1c3170", "B8.FUN_6f1c3170")
LRK, _c, _e = fn_dump(0x6F21A330)
ev2_fidelity(0x6F21A330, "FUN_6f21a330", "B8.FUN_6f21a330")
w_old = line_window(LRK, "cmp dword ptr [ebp - 0x46c], 0x1182", "jmp 0x6f21a532")
check("B8.重载核 0x1182 版本门旧格式支窗逐句（FUN_6f214680→FUN_6f206980→FUN_6f2293b0 重写）",
      w_old == ["cmp dword ptr [ebp - 0x46c], 0x1182", "jae 0x6f21a500", "push 1",
                "push 0x6f9670ec", "mov ecx, edi", "call 0x6f214680", "test eax, eax",
                "je 0x6f21a530", "mov edx, eax", "lea ecx, [ebp - 0x45c]", "call 0x6f206980",
                "mov ecx, edi", "call 0x6f2293b0", "mov esi, 1", "jmp 0x6f21a532"],
      str(w_old))
w_p1 = ["test esi, esi", "je 0x6f21a4c7", "push 0", "lea ecx, [edi + 0x3c]",
        "call 0x6f21ae40", "mov dword ptr [edi + 0x64], 0"]
check("B8.重载核 param_1 臂窗逐句（FUN_6f21ae40(&ctx+0x3c, 0)＋[ctx+0x64]=0）",
      has_run([f"{mn} {ops}".rstrip() for _va, mn, ops, _s in LRK], w_p1),
      str(w_p1))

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
