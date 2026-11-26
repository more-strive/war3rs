#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44e-zero.py v1 — 世界渲染 w44⑤ 取证窗零桥公共件（E-0300 增补八）。

给 e0300-w44e-matrix-probe.py 用的只读件：复用 probe_e0250e_cells.py 的 Img（PE 映射、INT3 锚点、
func_range 函数边界规则、导入跳板解析），补五样：
  body()/dump_body()  函数体转录＋注解（call/jmp 直达目标、绝对地址操作数落到数据节时附原始字节与 f32/int/串解释）
  xref_index()        全 .text 字节级 E8/E9 rel32 一次扫描，按目标归并（调用站真假的裁定在 site_entry）
  site_entry()        调用站所属函数入口下界（最近 48 个锚点里对齐者＋entry_label 边界规则）
  stream_to()         自 site 之前最早的、线性解码恰好落在 site 指令边界上的起点起的指令流（取寄存器实参用）
  ghidra_asm()/compare_asm()  从在档 raw 取 procedure_assembly 的 normalized_result，与 capstone 转录逐指令比对
函数边界一律沿 probe_e0250e_cells.py 的规则（「ret/无条件 jmp 且其后无函数内直接转移目标」或 INT3 填充）；
只读盘面文件；不碰共享桥；不启动/不 attach 任何进程。输出确定性（同文件同输出）。
"""
import bisect
import hashlib
import importlib.util
import json
import re
import struct
from pathlib import Path

from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_OP_REG

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DLL = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
GAMEDLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW = ROOT / "evidence" / "raw"

_spec = importlib.util.spec_from_file_location("cells", HERE / "probe_e0250e_cells.py")
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)


def sha256_file(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def load_img():
    img = C.Img(str(DLL))
    if img.sha256 != GAMEDLL_SHA:
        raise SystemExit("Game.dll sha256 MISMATCH: %s" % img.sha256)
    return img


def sec_of(img, va):
    for name, sva, vsize, raw, rsize, chars in img.secs:
        if sva <= va < sva + max(vsize, rsize):
            return name
    return None


def word(img, va):
    o = img.va2off(va)
    return None if o is None else struct.unpack_from("<I", img.data, o)[0]


def bits(v):
    return struct.unpack("<I", struct.pack("<f", v))[0]


def f_of(b):
    return struct.unpack("<f", struct.pack("<I", b))[0]


def f32(x):
    """双精度值舍入到 f32（单次运算的无穷精确结果再舍入一次）。"""
    return struct.unpack("<f", struct.pack("<f", x))[0]


def cstr(img, va, maxlen=96):
    o = img.va2off(va)
    if o is None:
        return None
    b = img.data[o:o + maxlen].split(b"\0")[0]
    if not b or any(c < 0x20 or c > 0x7e for c in b):
        return None
    return b.decode("ascii")


def describe_ref(img, va):
    """绝对地址 va 落在有原始字节的节里时给出 4 字节与解释；是 C 串就给串。"""
    if img.va2off(va) is None:
        return "no-raw-bytes"
    name = sec_of(img, va)
    s = cstr(img, va)
    if s is not None and len(s) >= 2:
        return "%s str=%r" % (name, s)
    w = word(img, va)
    return "%s u32=0x%08x f32=%r int=%d" % (name, w, f_of(w), struct.unpack("<i", struct.pack("<I", w))[0])


def body(img, entry):
    """函数体：自入口按指令线性解码到 func_range 末（INT3 填充/解码中断/首个无后继内跳的 ret|jmp）。
    返回 dict(entry, end, ins=[capstone 指令(detail)], bytes_sha, size, pad_after)。"""
    end_off = img.func_end_off(entry)
    end_va = img.off2va(end_off)
    ins = []
    for g in img.iter_func(entry, 200000, detail=True):
        if g.address >= end_va:
            break
        ins.append(g)
    o0, o1 = img.va2off(entry), end_off
    blob = img.data[o0:o1]
    pad = 0
    while o1 + pad < len(img.data) and img.data[o1 + pad] == 0xCC:
        pad += 1
    return {"entry": entry, "end": end_va, "ins": ins, "bytes_sha": hashlib.sha256(blob).hexdigest(),
            "size": len(blob), "pad_after": pad}


def line_of(img, g):
    """单条指令的注解文本＋引用到的绝对地址列表（数据节内的绝对地址）。"""
    note = ""
    refs = []
    if g.mnemonic in ("call", "jmp"):
        note = "   ; ->%s" % img.call_target(g)
    for op in g.operands:
        va = None
        if op.type == X86_OP_MEM and op.mem.base == 0 and op.mem.index == 0 and op.mem.disp:
            va = op.mem.disp & 0xFFFFFFFF
        elif op.type == X86_OP_IMM and g.imm_size == 4:
            va = op.imm & 0xFFFFFFFF
        if va is not None and img.va2off(va) is not None and not img.in_text(va):
            refs.append(va)
    for va in refs:
        note += "   ; [0x%08x] %s" % (va, describe_ref(img, va))
    return "0x%08x: %-7s %s%s" % (g.address, g.mnemonic, g.op_str, note), refs


def dump_body(img, entry, out):
    b = body(img, entry)
    out("==== 函数体 0x%08x..0x%08x（%d 字节，%d 条；体字节 sha256=%s；末尾 INT3 填充 %d 字节）"
        % (b["entry"], b["end"], b["size"], len(b["ins"]), b["bytes_sha"][:16], b["pad_after"]))
    refs = []
    for g in b["ins"]:
        t, r = line_of(img, g)
        refs += r
        out(t)
    return b, refs


def xref_index(img, targets):
    """字节级 E8/E9 rel32 → {target: [(va, 'call'|'jmp')]}；targets 为集合。"""
    tb = img.data[img.traw:img.traw + img.tn]
    res = {t: [] for t in targets}
    for op, kind in ((b"\xe8", "call"), (b"\xe9", "jmp")):
        i = tb.find(op)
        while i >= 0:
            if i + 5 <= len(tb):
                tgt = img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]
                if tgt in res:
                    res[tgt].append((img.tva + i, kind))
            i = tb.find(op, i + 1)
    for t in res:
        res[t].sort()
    return res


def site_entry(img, off, max_anchors=48):
    """调用站（文件偏移）所属函数入口下界。取最近 max_anchors 个锚点里**最远**的那个「自它线性解码落在 site 且
    该处指令为 5 字节 call/jmp」的锚点（指令内部的 CC 字节会造成假锚点，离 site 越近的越可能是假的；最远者
    自同步最早，其后的函数边界最可信），再取 entry_label（边界规则＋INT3 前邻指令起点）。
    返回 (entry_va|None, how)；这是下界启发式，非权威。"""
    hva = img.off2va(off)
    k_hi = bisect.bisect_right(img.anchors, off) - 1
    k = max(0, k_hi - max_anchors + 1)
    while k <= k_hi:
        a = img.anchors[k]
        starts, failed = img.sweep(a, off + 1)
        if not failed and hva in starts:
            g = img.decode(hva)
            if g is not None and g.mnemonic in ("call", "jmp") and g.size == 5:
                return img.entry_label(a, hva), "anchor"
        k += 1
    return None, "unaligned"


def func_entry_of(img, va, max_anchors=48):
    """任意指令地址（VA）所属函数入口下界（通用形，不要求该处是 call/jmp）：最近 max_anchors 个锚点里最远的
    对齐者，再取 entry_label。返回 entry_va|None。启发式下界，非权威。"""
    off = img.va2off(va)
    k_hi = bisect.bisect_right(img.anchors, off) - 1
    k = max(0, k_hi - max_anchors + 1)
    while k <= k_hi:
        a = img.anchors[k]
        starts, failed = img.sweep(a, off + 1)
        if not failed and va in starts:
            return img.entry_label(a, va)
        k += 1
    return None


def last_reg_write(img, stream, reg, out, tail=7):
    """在 site 之前的指令流里回溯最近一次以 reg 为目的寄存器的指令，输出它与其后的指令（最多 tail 条），
    并返回其后 call 的条数（>0 时该寄存器值可能已被被调改写，不可靠）。"""
    idx = None
    for i in range(len(stream) - 1, -1, -1):
        g = stream[i]
        if g.operands and g.operands[0].type == X86_OP_REG and g.reg_name(g.operands[0].reg) == reg \
                and g.mnemonic not in ("cmp", "test", "push"):
            idx = i
            break
    if idx is None:
        out("      （对齐流内未见写 %s 的指令）" % reg)
        return None
    ncalls = sum(1 for g in stream[idx + 1:] if g.mnemonic == "call")
    for j in range(max(0, idx - (tail - 1)), len(stream)):
        g = stream[j]
        out("      0x%08x: %-7s %s%s%s" % (
            g.address, g.mnemonic, g.op_str, "   ←最近写 %s" % reg if j == idx else "",
            "   ; ->%s" % img.call_target(g) if g.mnemonic in ("call", "jmp") else ""))
    return ncalls


def stream_to(img, off, maxback=0x200):
    """自 site 之前最早的、线性解码恰好落在 site 指令边界上的起点起，到 site（不含）的指令流。
    起点自远及近尝试；解码中遇 INT3 字节作为指令起点、解码失败或越过 site 即作废。返回 (start_va|None, [ins])。"""
    for s in range(max(img.traw, off - maxback), off):
        pos = s
        out = []
        ok = True
        while pos < off:
            if img.data[pos] == 0xCC:
                ok = False
                break
            g = img.decode(img.off2va(pos))
            if g is None or pos + g.size > off:
                ok = False
                break
            out.append(g)
            pos += g.size
        if ok:
            return img.off2va(s), out
    return None, []


# ---------------- Ghidra 汇编跨通道互证 ----------------

_JCC = [{"je", "jz"}, {"jne", "jnz"}, {"jb", "jc", "jnae"}, {"jae", "jnc", "jnb"}, {"ja", "jnbe"},
        {"jbe", "jna"}, {"jl", "jnge"}, {"jge", "jnl"}, {"jg", "jnle"}, {"jle", "jng"}]
_CANON = {}
for _grp in _JCC + [{"cmove", "cmovz"}, {"cmovne", "cmovnz"}, {"cmovb", "cmovc", "cmovnae"}, {"cmovae", "cmovnc", "cmovnb"},
                    {"cmova", "cmovnbe"}, {"cmovbe", "cmovna"}, {"cmovl", "cmovnge"}, {"cmovge", "cmovnl"},
                    {"cmovg", "cmovnle"}, {"cmovle", "cmovng"}]:
    for _m in _grp:
        _CANON[_m] = sorted(_grp)[0]
_NUM = re.compile(r"-?0x[0-9a-f]+|-?\d+")
_BRACKET = re.compile(r"\[([^\]]*)\]")
_BR_NUM = re.compile(r"([+\-]?)(-?0x[0-9a-f]+|-?\d+)")


def _norm_text(mn, ops):
    """Ghidra 汇编行与 capstone 行的排版归一：助记符别名、大小写与空格、比例 1、零位移、段前缀/绝对地址的
    尺寸前缀、x87 的 float ptr、括号内按无符号印出的大位移（Ghidra [ebp+4294967008]=capstone [ebp-288]），
    最后数字统一成十进制。"""
    o = ops.lower().replace(" ", "")
    o = re.sub(r"\w+ptrfs:\[", "fs:[", o)
    o = re.sub(r"\w+ptr\[(?=[0-9])", "[", o)
    o = re.sub(r"\w*float\w*ptr", "dwordptr", o)

    def fix_br(mm):
        def fix_num(nm):
            sign, v = nm.group(1), int(nm.group(2), 0)
            if v >= 0x80000000:
                v -= 1 << 32
                return str(v) if sign == "+" else sign + str(abs(v))
            return nm.group(0)
        return "[" + _BR_NUM.sub(fix_num, mm.group(1)) + "]"
    o = _BRACKET.sub(fix_br, o)
    o = o.replace("+-", "-")          # Ghidra 把负位移印成 [ebp + -0xc]
    o = _NUM.sub(lambda mm: str(int(mm.group(0), 0)), o)   # 数字统一十进制（0x0 → 0）
    o = re.sub(r"\*1(?![0-9])", "", o)   # 比例 1（Ghidra 印 ebx*1）
    o = re.sub(r"\+0\]", "]", o)         # 零位移（Ghidra 印 +0x0）
    return _CANON.get(mn, mn) + " " + o


_GH_LINE = re.compile(r"^(0x[0-9a-f]+): (\S+)(?: (.*))?$")
_LISTING_LINE = re.compile(r"^0x[0-9a-f]+: [A-Z]{2,}(\s|$)")
_TEXT_CACHE = {}


def _walk_pseudo(o, acc):
    """batch 形：任意深度处的 {address, pseudocode} 条目（键名叫 pseudocode，内容可为 C 伪码或大写汇编列表）。"""
    if isinstance(o, dict):
        a, pc = o.get("address"), o.get("pseudocode")
        if isinstance(a, str) and isinstance(pc, str) and pc.strip():
            acc.append((a, pc))
        for v in o.values():
            _walk_pseudo(v, acc)
    elif isinstance(o, list):
        for v in o:
            _walk_pseudo(v, acc)


def text_kind(text):
    """在档体文本的形态：'pseudo'=C 伪码；'listing'=大写汇编列表（'0xADDR: CALL 0x…' 逐行）。"""
    return "listing" if _LISTING_LINE.match(text.strip().split("\n", 1)[0]) else "pseudo"


def is_import_thunk(img, tgt):
    """tgt 处是 `jmp dword ptr [IAT]` 导入跳板（两侧的调用都按「导入」排除，不参与 FUN_ 序列比对）。"""
    ti = img.decode(tgt, 8)
    return ti is not None and ti.mnemonic == "jmp" and ti.op_str.startswith("dword ptr [0x")


def ghidra_texts(files, addr):
    """该地址在档的全部体文本（batch_decompile 条目，或单体 procedure_pseudo_code 的 normalized_result 串），
    同文件内同文本去重。isError/空=未取得。返回 [(file_name, file_sha256, kind, text)] 按文件名序。
    kind: 'pseudo' C 伪码 / 'listing' 大写汇编列表。"""
    a = ("0x%08x" % addr) if isinstance(addr, int) else str(addr).lower()
    res = []
    for fp in files:
        key = str(fp)
        if key not in _TEXT_CACHE:
            items = []
            try:
                d = json.loads(Path(fp).read_text(encoding="utf-8"))
            except Exception:
                d = {}
            for r in d.get("results", []) or []:
                if r.get("isError"):
                    continue
                call = r.get("call") or {}
                args = call.get("args") or {}
                for c in (r.get("result") or {}).get("content", []) or []:
                    try:
                        p = json.loads(c.get("text", ""))
                    except Exception:
                        continue
                    if not isinstance(p, dict):
                        continue
                    norm = p.get("normalized_result")
                    if isinstance(norm, str) and norm.strip():
                        params = p.get("parameters") or {}
                        tgt = str(args.get("procedure") or args.get("address") or params.get("procedure") or params.get("address") or "")
                        if tgt:
                            items.append((tgt, norm))
                    elif norm is not None:
                        _walk_pseudo(norm, items)
                    else:
                        _walk_pseudo(p, items)
            _TEXT_CACHE[key] = items
        seen = set()
        for pa, text in _TEXT_CACHE[key]:
            if str(pa).lower() != a or text in seen:
                continue
            seen.add(text)
            res.append((Path(fp).name, sha256_file(fp), text_kind(text), text))
    return res


def ghidra_asm(files, addr):
    """在给定 raw 文件里找 tool=procedure_assembly 且 procedure==addr 的 normalized_result。
    返回 [(file_name, file_sha256, text)]；isError/空=未取得。"""
    res = []
    a = ("0x%08x" % addr) if isinstance(addr, int) else str(addr).lower()
    for fp in files:
        try:
            d = json.loads(Path(fp).read_text(encoding="utf-8"))
        except Exception:
            continue
        for r in d.get("results", []) or []:
            if r.get("isError"):
                continue
            call = r.get("call") or {}
            if call.get("tool") != "procedure_assembly":
                continue
            args = call.get("args") or {}
            if str(args.get("procedure", "")).lower() != a:
                continue
            for c in (r.get("result") or {}).get("content", []) or []:
                try:
                    p = json.loads(c.get("text", ""))
                except Exception:
                    continue
                norm = p.get("normalized_result") if isinstance(p, dict) else None
                if isinstance(norm, str) and norm.strip():
                    res.append((Path(fp).name, sha256_file(fp), norm))
    return res


def compare_asm(cap_ins, gh_text):
    """capstone 指令列表 vs Ghidra 汇编文本。返回 dict：两边地址集合是否相同、各自条数、是否被 capstone
    函数末截断（capstone 末地址 < Ghidra 独有段起点——func_range 对只经跳转表到达的尾段的已知局限）、
    共同地址上的归一差异、两边独有地址。ok=（边界全同 或 仅截断）且共同地址上零差异。"""
    gl = {}
    for ln in gh_text.split("\n"):
        m = _GH_LINE.match(ln.strip())
        if m:
            gl[int(m.group(1), 16)] = _norm_text(m.group(2).lower(), m.group(3) or "")
    cl = {g.address: _norm_text(g.mnemonic, g.op_str) for g in cap_ins}
    only_c = sorted(set(cl) - set(gl))
    only_g = sorted(set(gl) - set(cl))
    diffs = [(a, cl[a], gl[a]) for a in sorted(set(cl) & set(gl)) if cl[a] != gl[a]]
    same_set = set(cl) == set(gl)

    def _is_padding(addr):
        """capstone 独有且为对齐填充形（lea r,[r] / nop / xchg ax,ax / int3）——Ghidra 的函数汇编省略不可达填充。"""
        g = next(x for x in cap_ins if x.address == addr)
        return (g.mnemonic == "lea" and re.fullmatch(r"(\w+), \[\1\]", g.op_str) is not None) \
            or g.mnemonic in ("nop", "int3") or (g.mnemonic == "xchg" and g.op_str in ("ax, ax", "eax, eax"))
    padding_only = (not same_set) and (not only_g) and all(_is_padding(a) for a in only_c)
    truncated = (not same_set) and (not only_c) and bool(only_g) and max(cl) < min(only_g)
    return {"same_set": same_set, "n_cap": len(cl), "n_gh": len(gl), "diffs": diffs, "truncated": truncated,
            "padding_only": padding_only, "only_cap": only_c, "only_gh": only_g,
            "ok": (same_set or truncated or padding_only) and not diffs}
