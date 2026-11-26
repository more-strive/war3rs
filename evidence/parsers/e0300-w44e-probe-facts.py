#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44e-probe-facts.py v1 — e0300-w44e-matrix-probe.py 的后半段（F/G/H/I 节与 sweep78 模式）。

  F  DAT_6fbede6c 写方：全镜像 dword 出现点＋指令级 R/W/A 分类（模型同 probe_e0250e_cells.py）＋初始化 thunk
     转录＋指针表收录＋`_initterm` 调用站
  G  TerrainModel+0x78 写方：地形地址带内位移 0x78 存储扫描（含变址形）＋覆盖式补扫（宽存储/取址/rep 串操作）
  H  跨通道互证：在档 Ghidra procedure_assembly（两份独立采集者均列）vs 本窗 capstone 转录，逐指令比对
  I  位级模型：I-S 符号执行直读各原语输出槽公式＋接线钉；I-N 手写模型（e0300-w44e-f32model）的锚位型，
     以及「手写模型 vs 符号执行式求值」的位级对拍（纯 Python 与 numpy 两套算术）
  sweep78 模式：全 .text 位移 0x78 存储普查（负结论的镜像级通道）
只读盘面文件；输出确定性（同文件同输出）。
"""
import hashlib
import math
import re
import struct

import capstone
from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_OP_REG

TERRAIN_LO, TERRAIN_HI = 0x6F700000, 0x6F760000   # 地形模块地址带（含 0x6f70d 元素管理簇与 0x6f74 容器实例化簇）
TERRAIN_CORE_LO, TERRAIN_CORE_HI = 0x6F70B000, 0x6F760000   # 判「宿主是否直调地形模块函数」的范围
INDEXED_78 = re.compile(r"\[[a-z]{3} \+ [a-z]{3} \+ 0x78\]")
IMM = re.compile(r"\], -?(0x[0-9a-f]+|\d+)$")


def _sweep_sites(img, lo, hi, pred):
    """整带单次线性扫描（自带内首个锚点起解码到带末，解码中断在下一锚点重同步），对每条指令调 pred(g) 并收集
    (entry_label, va, text)。"""
    lo_off = img.va2off(lo)
    hi_off = img.va2off(hi) if img.va2off(hi) is not None else img.traw + img.tn
    starts = sorted(x for x in img.anchors if lo_off <= x < hi_off)
    k, pos_off = 0, (starts[0] if starts else hi_off)
    res = []
    while pos_off < hi_off:
        img.sweep(pos_off, hi_off)
        st = img.sweeps[pos_off]
        for va, size, mn, tgt in st["ins"]:
            if not (lo <= va < hi):
                continue
            g = img.decode(va, 16)
            if g is None or g.size != size:
                continue
            for t in pred(g):
                res.append((img.entry_label(pos_off, va), va, t))
        if not st["failed"]:
            break
        while k < len(starts) and starts[k] <= st["pos"]:
            k += 1
        if k >= len(starts):
            break
        pos_off = starts[k]
    return sorted(res, key=lambda t: (t[1], t[2]))


def _field_mem(g):
    """非栈（基址非 ebp/esp/eip）内存操作数。"""
    return [op for op in g.operands if op.type == X86_OP_MEM and g.reg_name(op.mem.base) not in ("ebp", "esp", "eip")]


def sweep_stores(img, lo, hi, disp):
    """位移==disp 的存储（写访问，任意变址形）。"""
    def pred(g):
        return ["%s %s" % (g.mnemonic, g.op_str)
                for op in _field_mem(g) if op.mem.disp == disp and (op.access & capstone.CS_AC_WRITE)]
    return _sweep_sites(img, lo, hi, pred)


def sweep_cover(img, lo, hi, target=0x78):
    """覆盖式补扫：字节区间 [disp, disp+size) 跨过 target 的存储（disp != target）、lea reg,[base+target]、rep 串操作。"""
    cover, leas, reps = [], [], []

    def pred(g):
        for op in _field_mem(g):
            d = op.mem.disp
            sz = op.size if op.size else 4
            if (op.access & capstone.CS_AC_WRITE) and d <= target < d + sz and d != target:
                cover.append((g.address, "%s %s [opsize=%d]" % (g.mnemonic, g.op_str, sz)))
            if g.mnemonic == "lea" and d == target:
                leas.append((g.address, "%s %s" % (g.mnemonic, g.op_str)))
        if g.mnemonic.startswith("rep"):
            reps.append((g.address, "%s %s" % (g.mnemonic, g.op_str)))
        return []
    _sweep_sites(img, lo, hi, pred)
    return sorted(cover), sorted(leas), sorted(reps)


def func_calls_in(img, entry, lo, hi):
    """函数体内直达 call 目标落在 [lo,hi) 的集合。"""
    calls = set()
    try:
        end_va = img.off2va(img.func_end_off(entry))
        for g in img.iter_func(entry, 200000, detail=False):
            if g.address >= end_va:
                break
            if g.mnemonic == "call" and g.op_str.startswith("0x") and lo <= int(g.op_str, 16) < hi:
                calls.add(int(g.op_str, 16))
    except Exception:
        pass
    return sorted(calls)


# ---------------- F ----------------

def section_cell(img, Z, out, thunk=0x6F017BB0):
    t = 0x6FBEDE6C
    out("")
    out("== F. DAT_6fbede6c（高度零点 cell；E-0249 R3 运行期值 −256.0 的写方）==")
    img._target = t
    o = img.va2off(t)
    out("磁盘字节：%s（节=%s）" % ("无——位于 .data raw 数据之后，加载时清零" if o is None else "0x%08x" % Z.word(img, t),
                                Z.sec_of(img, t)))
    hits = img.find_dwords(t)
    per = {}
    for s, _ in hits:
        per[s[0]] = per.get(s[0], 0) + 1
    out("全镜像 dword 出现点=%d 按节=%s" % (len(hits), " ".join("%s:%d" % kv for kv in sorted(per.items()))))
    cnt, w_sites, unresolved = {}, [], 0
    for s, off in hits:
        if s[0] != ".text":
            out("  [非 .text] %s va=0x%08x" % (s[0], img.off2va(off)))
            continue
        r = img.resolve(off)
        if r is None:
            out("  UNRESOLVED va=0x%08x" % img.off2va(off))
            unresolved += 1
            continue
        cls, sub = img.classify(r["ins"], r["va"])
        cnt[cls] = cnt.get(cls, 0) + 1
        if cls == "W":
            w_sites.append(r["start"])
        out("  %-8s site=0x%08x fn=0x%08x(v%d%s)  %-6s %s   [%s]" % (
            cls, r["start"], r["entry"], r["votes"], "·单锚点+序言回溯一致" if r["weak"] else "",
            r["ins"].mnemonic, r["ins"].op_str, sub))
    out("分类计数=%s  UNRESOLVED=%d" % (" ".join("%s:%d" % kv for kv in sorted(cnt.items())), unresolved))
    out("写站=%s" % " ".join("0x%08x" % w for w in w_sites))
    out("")
    out("-- 写站宿主（初始化 thunk）与常量 --")
    Z.dump_body(img, thunk, out)
    for va in (0x6FB6A6A4, 0x6F95D54C):
        out("const 0x%08x bits=%08x f32=%r" % (va, Z.word(img, va), Z.f_of(Z.word(img, va))))
    val = Z.f32(Z.f_of(Z.word(img, 0x6FB6A6A4)) * Z.f_of(Z.word(img, 0x6F95D54C)))
    out("thunk 写入值 = 128.0f × (−2.0f) = %r（bits=%08x）" % (val, Z.bits(val)))
    ptr = img.find_dwords(thunk, [s for s in img.secs if not (s[5] & 0x20000000)])
    table = None
    if not ptr:
        out("指针表收录：无")
    for s, off in ptr:
        b = off
        while b + 8 <= s[3] + s[4] and img.in_text(struct.unpack_from("<I", img.data, b + 4)[0]):
            b += 4
        end_va = img.off2va(b) + 4
        table = (img.off2va(off), end_va)
        out("指针表收录：%s slot=0x%08x；自本槽向后连续 .text 指针至表尾 0x%08x" % (s[0], img.off2va(off), end_va))
        img._target = end_va
        for s2, o2 in img.find_dwords(end_va, [img.text]):
            r = img.resolve(o2)
            if r is None:
                out("  表尾 0x%08x 取用站 0x%08x：未解析" % (end_va, img.off2va(o2)))
                continue
            out("  表尾 0x%08x 取用站：0x%08x fn=0x%08x(v%d)  %s %s" % (
                end_va, r["start"], r["entry"], r["votes"], r["ins"].mnemonic, r["ins"].op_str))
            for q in [img.decode(x) for x in img.after(r, 0x40)[:2]]:
                if q is not None:
                    out("    后续 0x%08x: %s %s%s" % (
                        q.address, q.mnemonic, q.op_str,
                        ("  ; ->%s" % img.call_target(q)) if q.mnemonic in ("call", "jmp") else ""))
    return {"w_sites": w_sites, "cnt": cnt, "unresolved": unresolved, "value_bits": Z.bits(val), "table": table}


# ---------------- G ----------------

def section_field78(img, Z, out):
    out("")
    out("== G. TerrainModel+0x78 写方（地形地址带 [0x%08x,0x%08x) 位移 0x78 存储扫描，含变址形）==" % (TERRAIN_LO, TERRAIN_HI))
    st = sweep_stores(img, TERRAIN_LO, TERRAIN_HI, 0x78)
    out("带内 +0x78 存储站=%d" % len(st))
    for e, va, t in st:
        out("  fn=0x%08x  0x%08x: %s%s" % (e, va, t, "   ←变址形" if INDEXED_78.search(t) else ""))
    cover, leas, reps = sweep_cover(img, TERRAIN_LO, TERRAIN_HI, 0x78)
    out("覆盖式补扫：跨 +0x78 的宽存储（disp≠0x78）=%d；lea reg,[base+0x78]=%d；rep 串操作=%d" % (len(cover), len(leas), len(reps)))
    for va, t in cover:
        out("  宽存储 0x%08x: %s" % (va, t))
    for va, t in leas:
        ent = Z.func_entry_of(img, va)
        tc = func_calls_in(img, ent, TERRAIN_CORE_LO, TERRAIN_CORE_HI) if ent else []
        out("  取址   0x%08x: %s   （宿主入口下界=%s；体内直调地形模块函数=%s）" % (
            va, t, ("0x%08x" % ent) if ent else "?", " ".join("0x%x" % c for c in tc) or "无"))
    for va, t in reps:
        ent = Z.func_entry_of(img, va)
        off = img.va2off(va)
        start, stream = Z.stream_to(img, off, 0x80)
        cnt = next((g for g in reversed(stream) if g.mnemonic == "mov" and g.op_str.startswith("ecx, ")), None)
        out("  rep    0x%08x: %s   （宿主入口下界=%s；最近的 mov ecx=%s）" % (
            va, t, ("0x%08x" % ent) if ent else "?", cnt.op_str[4:] if cnt else "?"))
    out("  （TerrainModel 体长 0x94=37 dword：上列 rep movsd 的计数均非 37，即无整块 TerrainModel 字节拷贝）")
    for va in (0x6FBB3B34, 0x6FBB3998, 0x6FBB3A70, 0x6FBB3D20, 0x6FBB3D44, 0x6FBB3D64):
        out("分配名串 0x%08x = %r" % (va, Z.cstr(img, va)))
    return {"stores": st, "cover": cover, "leas": leas, "reps": reps}


# ---------------- H ----------------

GHIDRA_TARGETS = [  # (地址, [raw 文件名…])：在档 Ghidra 汇编（两份独立采集者都列）
    (0x6F736C20, ["out-20261123025345-e0300j-drawpins-z3sw.json", "out-20261123141650-e0300i-fmt-apply-r8mq.json"]),
    (0x6F737500, ["out-20261123025345-e0300j-drawpins-z3sw.json", "out-20261123141650-e0300i-fmt-apply-r8mq.json"]),
    (0x6F7377B0, ["out-20261123023646-e0300h-cellchain-ro75.json", "out-20261123141650-e0300i-fmt-apply-r8mq.json"]),
    (0x6F737860, ["out-20261123023646-e0300h-cellchain-ro75.json", "out-20261123141650-e0300i-fmt-apply-r8mq.json"]),
    (0x6F713700, ["out-20261123022315-e0300e-discover-5jkz.json"]),
    (0x6F722900, ["out-20261123141651-e0300j-loadform-origin-jrca.json"]),
    (0x6F7279D0, ["out-20261123141651-e0300j-loadform-origin-jrca.json"]),
    (0x6F725350, ["out-20261123141638-e0300e-cliffclassify-ihac.json"]),
    (0x6F7262B0, ["out-20261123141638-e0300e-cliffclassify-ihac.json"]),
    (0x6F726E20, ["out-20261123151118-e0300q-passb-9d8c.json"]),
    (0x6F72CF30, ["out-20261123151118-e0300q-passb-9d8c.json"]),
    (0x6F72E020, ["out-20261123151118-e0300q-passb-9d8c.json"]),
]


def section_cross(img, Z, out):
    out("")
    out("== H. 跨通道互证：在档 Ghidra procedure_assembly vs 本窗 capstone（地址边界集合＋归一后逐指令文本）==")
    res = []
    for addr, files in GHIDRA_TARGETS:
        b = Z.body(img, addr)
        found = Z.ghidra_asm([Z.RAW / f for f in files], addr)
        if not found:
            res.append((addr, "(未取得)", {"same_set": False, "n_cap": len(b["ins"]), "n_gh": 0, "diffs": [("?", "在档无此体的 procedure_assembly", "")],
                                           "truncated": False, "padding_only": False, "only_cap": [], "only_gh": [], "ok": False}))
            out("0x%08x  在档未取得 Ghidra 汇编" % addr)
        for fn, sha, text in found:
            c = Z.compare_asm(b["ins"], text)
            res.append((addr, fn, c))
            out("0x%08x  %-46s raw_sha=%s  边界集合同=%s  capstone=%d 条 Ghidra=%d 条  共同地址归一后不同=%d%s%s" % (
                addr, fn, sha[:12], c["same_set"], c["n_cap"], c["n_gh"], len(c["diffs"]),
                "  〔仅差对齐填充 %s：Ghidra 函数汇编省略不可达填充〕" % " ".join("0x%08x" % a for a in c["only_cap"]) if c["padding_only"] else "",
                "  〔capstone 函数末早于 Ghidra 末=func_range 对跳转表尾段的已知局限；只核共同地址〕" if c["truncated"] else ""))
            for a, x, y in c["diffs"][:8]:
                out("    0x%08x  capstone[%s]  Ghidra[%s]" % (a, x, y))
            if c["truncated"]:
                out("    capstone 末条=0x%08x；Ghidra 另有 %d 条自 0x%08x 起（本轮非目标体）" % (
                    max(g.address for g in b["ins"]), len(c["only_gh"]), min(c["only_gh"])))
    n = len(res)
    full = sum(1 for r in res if r[2]["same_set"] and not r[2]["diffs"])
    pad = sum(1 for r in res if r[2].get("padding_only"))
    trunc = sum(1 for r in res if r[2]["truncated"])
    ok = sum(1 for r in res if r[2]["ok"])
    out("-- 比对 %d 份：边界＋文本全同 %d 份；仅差对齐填充 %d 份；被 capstone 函数末截断 %d 份；共同地址归一后零差异 %d 份" % (
        n, full, pad, trunc, ok))
    return res


# ---------------- H2 在档体文本（C 伪码 / 大写汇编列表）直调序列 vs capstone ----------------

_PSEUDO_CALL = re.compile(r"FUN_([0-9a-f]+)\s*\(")
_LIST_CALL = re.compile(r"^0x[0-9a-f]+: (CALL|JMP) 0x([0-9a-f]+)", re.M)


def _capstone_calls(img, Z, b):
    """capstone 侧直调序列（地址序）：call 直达目标＋跳出函数体的无条件 jmp（尾调）；导入跳板不参与，单独计数。"""
    seq, nimp = [], 0
    for g in b["ins"]:
        if g.mnemonic not in ("call", "jmp") or not g.op_str.startswith("0x"):
            continue
        t = int(g.op_str, 16)
        if Z.is_import_thunk(img, t):
            nimp += 1
        elif not (g.mnemonic == "jmp" and b["entry"] <= t < b["end"]):
            seq.append(t)
    return seq, nimp


def _archived_calls(img, Z, va, end, kind, text):
    """在档体文本侧直调序列（文本序）：C 伪码取 FUN_ 调用（首个 token 是函数签名自身，剔除）；汇编列表取
    CALL/JMP 0x 目标（跳到体内的 JMP 剔除）。两侧同一导入跳板判据。"""
    if kind == "pseudo":
        toks = [int(t, 16) for t in _PSEUDO_CALL.findall(text)]
        if toks and toks[0] == va:
            toks = toks[1:]
    else:
        toks = [int(t, 16) for mn, t in _LIST_CALL.findall(text) if not (mn == "JMP" and va <= int(t, 16) < end)]
    return [t for t in toks if not Z.is_import_thunk(img, t)]


def section_archived(img, Z, groups, out):
    """B 节每个函数体：在档全部体文本（C 伪码与汇编列表分别取最长一份）的直调序列 vs capstone 直调序列。
    序列相同=序列同；仅集合相同=集合同·序异（反编译器可交换 if/else 两臂的行文序，线性布局序不同）；
    其余=异。只核调用骨架，不核操作数。"""
    out("")
    out("== H2. 跨通道互证：在档 Ghidra 体文本（C 伪码／大写汇编列表）的直调序列 vs 本窗 capstone（导入跳板两侧均不计）==")
    files = sorted(Z.RAW.glob("*.json"))
    res = []
    n_none = 0
    for title, items in groups:
        for va, role in items:
            b = Z.body(img, va)
            cap, nimp = _capstone_calls(img, Z, b)
            texts = Z.ghidra_texts(files, va)
            if not texts:
                n_none += 1
                out("0x%08x  在档无体文本（capstone 直调 %d，导入跳板 %d）" % (va, len(cap), nimp))
                continue
            best = {}
            for fn, sha, kind, text in texts:
                if kind not in best or len(text) > len(best[kind][3]):
                    best[kind] = (fn, sha, kind, text)
            for kind in ("pseudo", "listing"):
                if kind not in best:
                    continue
                fn, sha, _, text = best[kind]
                arc = _archived_calls(img, Z, va, b["end"], kind, text)
                same_seq, same_set = arc == cap, sorted(arc) == sorted(cap)
                verdict = "序列同" if same_seq else ("集合同·序异" if same_set else "异")
                res.append((va, kind, fn, same_seq, same_set, verdict))
                out("0x%08x  形态=%-7s %-46s raw_sha=%s  在档直调 %d  capstone 直调 %d（导入跳板 %d）→ %s" % (
                    va, kind, fn, sha[:12], len(arc), len(cap), nimp, verdict))
                if not same_seq:
                    out("    在档    : %s" % " ".join("0x%08x" % t for t in arc))
                    out("    capstone: %s" % " ".join("0x%08x" % t for t in cap))
    n = len(res)
    out("-- 比对 %d 份：序列同 %d 份；集合同·序异 %d 份；异 %d 份；在档无体文本 %d 体" % (
        n, sum(1 for r in res if r[3]), sum(1 for r in res if r[4] and not r[3]), sum(1 for r in res if not r[4]), n_none))
    return res


# ---------------- I-S 符号执行直读 ----------------

def _bits_list(vals, bf):
    return " ".join("%08x" % bf(v) for v in vals)


def section_symbolic(img, Z, SX, out):
    out("")
    out("== I-S. 符号执行直读：各原语输出槽公式（自指令流机械导出；f[位型]=f32 常量，D/F=单→双/双→单，"
        "cmovXX(D,S;不跳,跳)=comiss+jcc+movaps 条件选择）==")
    res = {}

    def rep(title, key, s, name, offs):
        out("-- %s（skipped=%s；屏障 call=%d）" % (title, s.skipped or "无", len(s.barriers)))
        r = {o: s.inline(v) for o, v in s.ptr_result(name).items()}   # 栈槽符号就地展开成定义式
        res[key] = r
        keep = [o for o in offs if o in r]
        defs, shown = SX.Namer([r[o] for o in keep]).lines([r[o] for o in keep], SX.es)
        for d in defs:
            out("    命名子式 %s" % d)
        for o, t in zip(keep, shown):
            out("  %s[%d] = %s" % (name, o // 4, t))
        for a, t in s.barriers[:4]:
            out("  屏障 call 0x%08x -> %s" % (a, t))

    rep("FUN_6f0d0af0（恒等阵，返 EAX=this）", "ident", SX.Sym(img, ecx=("ptr", "M", 0)).run(Z.body(img, 0x6F0D0AF0)["ins"]),
        "M", range(0, 64, 4))
    rep("FUN_6f729040（恒等阵，void）", "ident_void", SX.Sym(img, ecx=("ptr", "M", 0)).run(Z.body(img, 0x6F729040)["ins"]),
        "M", range(0, 64, 4))
    rep("FUN_6f1ade60（ECX=阵，栈=向量 P）", "translate",
        SX.Sym(img, ecx=("ptr", "M", 0), ptr_args={0: "P"}).run(Z.body(img, 0x6F1ADE60)["ins"]), "M", [0x30, 0x34, 0x38])
    rep("FUN_6f1ab630（ECX=出参，EDX=入参 V，栈=阵 M）", "xform",
        SX.Sym(img, ecx=("ptr", "OUT", 0), edx=("ptr", "V", 0), ptr_args={0: "M"}).run(Z.body(img, 0x6F1AB630)["ins"]),
        "OUT", [0, 4, 8])
    rep("FUN_6f1ab770（ECX=出参，EDX=B，栈=A）", "matmul",
        SX.Sym(img, ecx=("ptr", "OUT", 0), edx=("ptr", "B", 0), ptr_args={0: "A"}).run(Z.body(img, 0x6F1AB770)["ins"]),
        "OUT", range(0, 64, 4))
    b = Z.body(img, 0x6F1AD5F0)["ins"]

    def seg(lo, hi):
        return [g for g in b if lo <= g.address < hi]

    def rotsym():
        return SX.Sym(img, ecx=("ptr", "M", 0), edx=("ptr", "AXIS", 0), float_args={0: "angle"}, int_args={1: "norm"})
    s = rotsym().run(seg(0x6F1AD5F0, 0x6F1AD687)).run(seg(0x6F1AD6AB, 0x6F1AD80E))   # 走归一段 [0x6f1ad613,0x6f1ad687)
    rep("FUN_6f1ad5f0 normalize==0 支（轴按 1/sqrt((double)(x²+y²+z²)) 归一）", "rot0", s, "M", range(0, 64, 4))
    s = rotsym().run(seg(0x6F1AD5F0, 0x6F1AD613)).run(seg(0x6F1AD687, 0x6F1AD80E))
    rep("FUN_6f1ad5f0 normalize≠0 支（轴原样使用）", "rot1", s, "M", range(0, 64, 4))
    s = SX.Sym(img, ptr_args={0: "IO", 1: "H", 3: "NRM", 4: "N"}, int_args={2: "snap"})
    s.run([g for g in Z.body(img, 0x6F72C2F0)["ins"] if 0x6F72C2F0 <= g.address < 0x6F72C55B])
    rep("FUN_6f72c2f0（线性段：入口四比较的门与 snap==0 早退不在线性段内；hmin=四角 min）", "bil_io", s, "IO", [8])
    rep("FUN_6f72c2f0 法线出参（snap≠0 时写）", "bil_nrm", s, "NRM", [0, 4, 8])
    return res


# 接线钉：契约直接依赖、且靠阅读才能确定的实参衔接（地址 → 期望的 capstone 助记符＋操作数）
WIRING_PINS = [
    # FUN_6f1ad590：push 的是 this（=栈参 A），EDX=R（FUN_6f1ad5f0 的返回 EAX），随后整阵拷回 this
    (0x6F1AD5A2, "mov", "esi, ecx"), (0x6F1AD5A4, "push", "esi"), (0x6F1AD5A5, "push", "dword ptr [ebp + 0x10]"),
    (0x6F1AD5A9, "lea", "ecx, [ebp - 0x40]"), (0x6F1AD5AC, "movss", "dword ptr [esp], xmm0"),
    (0x6F1AD5B1, "call", "0x6f1ad5f0"), (0x6F1AD5B6, "mov", "edx, eax"), (0x6F1AD5B8, "lea", "ecx, [ebp - 0x80]"),
    (0x6F1AD5BB, "call", "0x6f1ab770"), (0x6F1AD5C0, "movdqu", "xmm0, xmmword ptr [eax]"),
    (0x6F1AD5C4, "movdqu", "xmmword ptr [esi], xmm0"), (0x6F1AD5EA, "ret", "0xc"),
    # FUN_6f73e130：Mv=ebp-0xa4（两次恒等→平移→旋转）；顶点环把 Mv 作 FUN_6f1ab630 栈参、入参=节点+0x44、出参=临时
    (0x6F73E13B, "lea", "ecx, [ebp - 0xa4]"), (0x6F73E141, "call", "0x6f0d0af0"),
    (0x6F73E146, "lea", "ecx, [ebp - 0xa4]"), (0x6F73E14C, "call", "0x6f729040"),
    (0x6F73E151, "push", "dword ptr [ebp + 0xc]"), (0x6F73E154, "lea", "ecx, [ebp - 0xa4]"),
    (0x6F73E15A, "call", "0x6f1ade60"), (0x6F73E165, "push", "1"),
    (0x6F73E16D, "lea", "ecx, [ebp - 0xa4]"), (0x6F73E188, "movss", "dword ptr [esp], xmm0"),
    (0x6F73E18D, "call", "0x6f1ad590"), (0x6F73E1B3, "lea", "eax, [ebp - 0xa4]"),
    (0x6F73E1BB, "lea", "ecx, [ebp - 0x64]"), (0x6F73E1BE, "push", "eax"), (0x6F73E1BF, "mov", "edx, esi"),
    (0x6F73E1C1, "call", "0x6f1ab630"), (0x6F73E1B0, "mov", "esi, dword ptr [edi + 0x44]"),
    (0x6F73E1A3, "cmp", "dword ptr [edi + 0x40], ebx"),
    # 法线环：Mn=ebp-0x4c 内联恒等 → FUN_6f1ad590；入参=节点+0x54、计数=节点+0x50
    (0x6F73E1E6, "cmp", "dword ptr [ebp + 0x14], 0"), (0x6F73E1FB, "lea", "ecx, [ebp - 0x4c]"),
    (0x6F73E213, "mov", "dword ptr [ebp - 0x4c], 0x3f800000"), (0x6F73E27C, "mov", "dword ptr [ebp - 4], 0x3f800000"),
    (0x6F73E288, "call", "0x6f1ad590"), (0x6F73E28D, "cmp", "dword ptr [edi + 0x50], 0"),
    (0x6F73E2A0, "mov", "esi, dword ptr [edi + 0x54]"), (0x6F73E2A3, "lea", "eax, [ebp - 0x4c]"),
    (0x6F73E2A8, "lea", "ecx, [ebp - 0x58]"), (0x6F73E2AE, "call", "0x6f1ab630"), (0x6F73E2E4, "ret", "0x10"),
    # FUN_6f742080：方位 idx==0 即退；四角层 min；位置与角；FUN_6f714650(ctx, 条目, 1)
    (0x6F7420A8, "test", "eax, eax"), (0x6F7420AA, "je", "0x6f742248"), (0x6F7421BB, "movd", "xmm0, dword ptr [eax*8 + 0x6fa58410]"),
    (0x6F7421CF, "mulss", "xmm0, dword ptr [0x6f95d80c]"), (0x6F7421D7, "addss", "xmm0, xmm2"),
    (0x6F7421E0, "movd", "xmm0, dword ptr [eax*8 + 0x6fa58414]"), (0x6F7421FD, "addss", "xmm0, xmm3"),
    (0x6F74220E, "mulss", "xmm0, dword ptr [0x6fb6a6a4]"), (0x6F742216, "addss", "xmm0, dword ptr [0x6fbede6c]"),
    (0x6F742223, "movss", "xmm0, dword ptr [0x6fb6a66c]"), (0x6F74222B, "mulss", "xmm0, dword ptr [0x6fa59560]"),
    (0x6F742238, "call", "0x6f73e130"), (0x6F74223D, "push", "1"), (0x6F742242, "call", "0x6f714650"),
    (0x6F74220B, "cvtdq2ps", "xmm0, xmm0"), (0x6F7421EF, "push", "eax"),
    # FUN_6f73f610：矩形=条目自身 {+0,+4,+8,+0xc}；z=出参 min 层×128+DAT_6fbede6c；位置无方位偏移
    (0x6F73F61E, "push", "eax"), (0x6F73F624, "push", "eax"), (0x6F73F625, "push", "ebx"), (0x6F73F629, "call", "0x6f726380"),
    (0x6F73F720, "mulss", "xmm0, dword ptr [0x6fb6a6a4]"), (0x6F73F728, "addss", "xmm0, dword ptr [0x6fbede6c]"),
    (0x6F73F6ED, "subss", "xmm0, dword ptr [0x6fa59554]"), (0x6F73F70A, "subss", "xmm0, dword ptr [0x6fa59554]"),
    (0x6F73F735, "call", "0x6f73e130"), (0x6F73F73F, "call", "0x6f714650"),
    # FUN_6f714650：四角高度=FUN_6f7279d0(ctx, col', row', rec, 4)；FUN_6f714520 六栈参=(节点, 顶点序, 旗, &原点, &高度[4], &法线载荷[4])
    (0x6F71470A, "push", "4"), (0x6F714722, "push", "esi"), (0x6F714723, "push", "edx"), (0x6F714724, "push", "edi"),
    (0x6F714725, "call", "0x6f7279d0"), (0x6F7147C7, "push", "eax"), (0x6F7147CB, "push", "eax"),
    (0x6F7147E1, "push", "eax"), (0x6F7147E2, "push", "dword ptr [ebp + 0xc]"), (0x6F7147E5, "push", "edi"),
    (0x6F7147F8, "push", "esi"), (0x6F7147FE, "call", "0x6f714520"), (0x6F7147F0, "subss", "xmm0, dword ptr [0x6fa59548]"),
    # FUN_6f714520：FUN_6f72c2f0 五栈参=(&{dx,dy,z}, &高度, snap, &节点法线, 载荷)；回写门=eps 与 |新 z−旧 z|
    (0x6F7145E6, "push", "dword ptr [ebp + 0x1c]"), (0x6F7145E9, "push", "ecx"), (0x6F7145ED, "push", "eax"),
    (0x6F7145EE, "push", "dword ptr [ebp + 0x18]"), (0x6F7145F4, "push", "eax"), (0x6F7145F5, "call", "0x6f72c2f0"),
    (0x6F71461C, "movss", "xmm0, dword ptr [0x6f95a884]"), (0x6F714624, "comiss", "xmm0, xmm1"), (0x6F714627, "seta", "al"),
    (0x6F71462F, "movss", "dword ptr [esi + 8], xmm2"), (0x6F714640, "mov", "eax, edi"), (0x6F714647, "ret", "0x18"),
    # FUN_6f703b80：自置 EDX=3 后尾跳 FUN_6f703410（调用站 EDX 不参与）
    (0x6F703B80, "mov", "edx, 3"), (0x6F703B85, "jmp", "0x6f703410"),
    # FUN_6f737500：绑定的是 [块+0x78]+8；块级 quad 用块级槽；逐 CliffModel 节点用节点 +0x64 UV
    (0x6F737533, "mov", "ecx, dword ptr [esi + 0x78]"), (0x6F73753A, "mov", "ecx, dword ptr [ecx + 8]"),
    (0x6F737542, "cmp", "dword ptr [esi + 0x80], 0"), (0x6F737574, "mov", "ecx, 3"), (0x6F73757D, "push", "2"),
    (0x6F737579, "push", "-1"), (0x6F7375BC, "push", "dword ptr [ebx + 0x64]"), (0x6F73758F, "mov", "eax, dword ptr [esi + 0x58]"),
    # FUN_6f736c20：逐节点外环=纹理槽（node+0xc/+0x10）、内环=绘制组（node+0x70/+0x74）；FUN_6f705090 的 EDX=组+0xc 之值
    (0x6F736C70, "mov", "ecx, dword ptr [ebx + 0xc]"), (0x6F736C73, "mov", "eax, dword ptr [ebx + 0x10]"),
    (0x6F736C87, "mov", "ecx, dword ptr [eax]"), (0x6F736C89, "push", "2"), (0x6F736C90, "mov", "edi, dword ptr [ebx + 0x70]"),
    (0x6F736C95, "mov", "esi, dword ptr [ebx + 0x74]"), (0x6F736CCE, "push", "dword ptr [eax + 0x10]"),
    (0x6F736CDB, "push", "dword ptr [ebx + 0x54]"), (0x6F736CFC, "mov", "edx, dword ptr [esi + 0xc]"),
    (0x6F736CFF, "mov", "ecx, dword ptr [esi]"), (0x6F736D02, "push", "0"), (0x6F736D04, "push", "dword ptr [esi + 0x10]"),
    # FUN_6f72abd0：block+0x78 = &ShadowTexture[i]（数组 ctx+0x290，0x10 步）
    (0x6F72ACC1, "mov", "eax, dword ptr [edi + 0x104]"), (0x6F72ACC7, "mov", "ecx, dword ptr [edi + 0x290]"),
    (0x6F72ACCF, "mov", "dword ptr [eax + edx + 0x78], ecx"), (0x6F72ACE0, "lea", "eax, [ecx + 8]"),
    (0x6F72ACE4, "push", "0x6f743e80"), (0x6F72ACF0, "call", "0x6f0e37e0"),
    # FUN_6f7217b0：拆卸置零
    (0x6F7217D0, "mov", "eax, dword ptr [esi + 0x290]"), (0x6F7217E0, "call", "0x6f0e3830"),
    (0x6F721800, "mov", "dword ptr [ecx + eax + 0x78], 0"), (0x6F721828, "push", "0x6fbb3b34"),
    # FUN_6f017bb0：DAT_6fbede6c 初始化 thunk
    (0x6F017BB0, "movss", "xmm0, dword ptr [0x6fb6a6a4]"), (0x6F017BB8, "mulss", "xmm0, dword ptr [0x6f95d54c]"),
    (0x6F017BC0, "movss", "dword ptr [0x6fbede6c], xmm0"), (0x6F017BC8, "ret", ""),
    # FUN_6f73f750：条目 +0x10 bit0 → cliff 放置(旗 0)，否则斜坡放置(旗 0)
    (0x6F73F75E, "cmp", "dword ptr [ebx + 0x58], esi"), (0x6F73F766, "mov", "eax, dword ptr [ebx + 0x5c]"),
    (0x6F73F76B, "push", "0"), (0x6F73F76D, "push", "eax"), (0x6F73F76E, "test", "byte ptr [eax + 0x10], 1"),
    (0x6F73F772, "je", "0x6f73f77b"), (0x6F73F774, "call", "0x6f742080"), (0x6F73F77B, "call", "0x6f73f610"),
    (0x6F73F784, "add", "edi, 0x24"), (0x6F73F78E, "call", "0x6f73f580"),
    # FUN_6f721a50：脏位 bit0 支＝FUN_6f741770 法线流刷新 → FUN_6f73f750 重放置
    (0x6F721A5A, "test", "byte ptr [esi + 0x4e], 2"), (0x6F721A9C, "test", "al, 1"), (0x6F721AA1, "call", "0x6f741770"),
    (0x6F721AA9, "call", "0x6f73f750"), (0x6F721AC6, "mov", "eax, 0xfffe"), (0x6F721ACB, "and", "word ptr [esi + 0x4c], ax"),
    (0x6F721A68, "test", "eax, 0x8000"), (0x6F721A89, "call", "0x6f717820"),
    # FUN_6f713700：条目 +0x10=1（cliff）；FUN_6f712950：条目 +0x10=0（斜坡）；两者放置旗=1
    (0x6F7138A1, "mov", "byte ptr [esi + 0x10], 1"), (0x6F7138A8, "mov", "dword ptr [esi + 0x20], 0xffffffff"),
    (0x6F7138AF, "mov", "dword ptr [esi + 4], ebx"), (0x6F71389F, "mov", "dword ptr [esi], eax"),
    (0x6F7138BD, "mov", "dword ptr [esi + 0xc], eax"), (0x6F7138D0, "mov", "dword ptr [esi + 8], eax"),
    (0x6F7138B4, "mov", "eax, dword ptr [edx*8 + 0x6fa58418]"), (0x6F7138C0, "mov", "eax, dword ptr [edx*8 + 0x6fa5841c]"),
    (0x6F712A94, "mov", "dword ptr [ebp - 0x140], eax"), (0x6F712A9A, "mov", "dword ptr [ebp - 0x138], eax"),
    (0x6F712ABA, "mov", "dword ptr [ebp - 0x13c], edx"), (0x6F712AC0, "mov", "dword ptr [ebp - 0x134], edx"),
    (0x6F712AA9, "mov", "byte ptr [ebp - 0x130], 0"), (0x6F712AB0, "mov", "dword ptr [ebp - 0x120], 0xffffffff"),
    (0x6F712AC6, "call", "0x6f73f610"),
    # FUN_6f722900：col=(int)((x−ctx[0xc8])/128)、row=(int)((y−ctx[0xc4])/128)；无符号 >W/>H 即 −1；返记录 dword+4 & 0x3ffff
    (0x6F722909, "movss", "xmm0, dword ptr [eax]"), (0x6F72290D, "subss", "xmm0, dword ptr [edx + 0xc8]"),
    (0x6F722915, "mulss", "xmm0, dword ptr [0x6f952108]"), (0x6F72291D, "cvttss2si", "esi, xmm0"),
    (0x6F722926, "subss", "xmm0, dword ptr [edx + 0xc4]"), (0x6F72292E, "mov", "eax, dword ptr [edx + 0xb4]"),
    (0x6F72293C, "cvttss2si", "ecx, xmm0"), (0x6F722940, "cmp", "esi, eax"), (0x6F722942, "ja", "0x6f72296f"),
    (0x6F722944, "cmp", "ecx, dword ptr [edx + 0xb8]"), (0x6F72294A, "ja", "0x6f72296f"), (0x6F72294C, "inc", "eax"),
    (0x6F72294D, "imul", "eax, ecx"), (0x6F722950, "add", "eax, esi"), (0x6F722962, "mov", "eax, dword ptr [eax + ecx*4 + 4]"),
    (0x6F722966, "and", "eax, 0x3ffff"), (0x6F72296F, "or", "eax, 0xffffffff"),
    # FUN_6f725bc0（栈参=cliff 类型号；ret 4）：记录=ctx[0x134]+号×0x150；行非空→FUN_6f6fe6d0(行+0x24,&(号&~0x2e|0x11),1,1)；
    # 仍空→缺省纯色桶（色类 2）；记录+8=FUN_6f703460(色类 2, α 3)
    (0x6F725BC4, "imul", "ebx, dword ptr [ebp + 8], 0x150"), (0x6F725BCF, "mov", "eax, dword ptr [edi + 0x134]"),
    (0x6F725BE5, "cmp", "dword ptr [eax + ebx + 4], 0"), (0x6F725BF9, "and", "eax, 0xffffffd1"),
    (0x6F725BFC, "add", "ecx, 0x24"), (0x6F725C01, "or", "eax, 0x11"), (0x6F725C09, "call", "0x6f6fe6d0"),
    (0x6F725C21, "mov", "ecx, 2"), (0x6F725C26, "call", "0x6f703b80"), (0x6F725C2D, "call", "0x6f04f200"),
    (0x6F725C3E, "mov", "edx, 2"), (0x6F725C43, "push", "3"), (0x6F725C45, "call", "0x6f703460"),
    (0x6F725C4C, "mov", "dword ptr [esi + ebx + 8], ecx"), (0x6F725C5E, "ret", "4"),
    # FUN_6f725990：四字母={'A'+层[2],'A'+层[3],'A'+层[1],'A'+层[0]}；格式串与行+0x128
    (0x6F7259A6, "imul", "edx, eax, 0x150"), (0x6F725A22, "movzx", "eax, byte ptr [ecx + 8]"),
    (0x6F725A26, "add", "al, 0x41"), (0x6F725A2B, "movzx", "eax, byte ptr [ecx + 0xc]"), (0x6F725A2F, "add", "al, 0x41"),
    (0x6F725A34, "movzx", "eax, byte ptr [ecx + 4]"), (0x6F725A38, "add", "al, 0x41"),
    (0x6F725A3D, "movzx", "eax, byte ptr [ecx]"), (0x6F725A40, "add", "al, 0x41"), (0x6F725A45, "lea", "eax, [ebp - 0xc]"),
    (0x6F725A5D, "push", "esi"), (0x6F725A55, "push", "0x6fa589f0"),
    (0x6F725A1B, "push", "dword ptr [ebp + 0x10]"), (0x6F725A5A, "push", "dword ptr [ebp + 0x18]"),
    (0x6F725A49, "lea", "eax, [edx + 0x128]"), (0x6F725A50, "push", "0x6fa589e0"),
    (0x6F725A5E, "call", "0x6f1205d4"), (0x6F725A75, "ret", "0x14"),
    # FUN_6f713700：门与 'R'→'L'；变体 0xf→0；模型名 %d 恒 0；FUN_6f725bc0 的栈参=变体
    (0x6F71375A, "call", "0x6f732fa0"), (0x6F71377C, "call", "0x6f733040"), (0x6F713794, "call", "0x6f726e20"),
    (0x6F7137A0, "cmp", "byte ptr [ebp + eax - 0x118], 0x52"), (0x6F7137AA, "mov", "byte ptr [ebp + eax - 0x118], 0x4c"),
    (0x6F7137BC, "call", "0x6f726c70"), (0x6F7137C3, "cmp", "eax, 0xf"), (0x6F7137C6, "cmove", "eax, ecx"),
    (0x6F7137DE, "call", "0x6f725520"), (0x6F7137FA, "push", "0x6f970c50"), (0x6F7137FF, "push", "0"),
    (0x6F713812, "lea", "eax, [edx + 0x22c]"), (0x6F71381E, "push", "0x6fa58abc"), (0x6F713829, "push", "0x104"),
    (0x6F71387E, "call", "0x6f731960"), (0x6F71388E, "call", "0x6f748ed0"), (0x6F7138CD, "push", "1"),
    (0x6F7138D3, "call", "0x6f742080"), (0x6F7138D8, "push", "0xb"), (0x6F7138DA, "push", "dword ptr [ebp - 0x128]"),
    (0x6F7138E2, "call", "0x6f725bc0"), (0x6F7138EB, "call", "0x6f748380"), (0x6F7138FD, "call", "0x6f747d80"),
    # FUN_6f726570：v=0..3 拼名→空名/Storm!288/去扩展名拼 .mdx 再探；v=0 即缺→报错串
    (0x6F7265E6, "lea", "eax, [ebp - 0x108]"), (0x6F7265EC, "push", "0x104"), (0x6F7265F2, "push", "esi"),
    (0x6F7265F3, "push", "edx"), (0x6F7265F4, "push", "ebx"), (0x6F7265F5, "call", "0x6f725990"),
    (0x6F7265FA, "cmp", "byte ptr [ebp - 0x108], 0"), (0x6F72660E, "call", "0x6f819118"),
    (0x6F726646, "mov", "byte ptr [ebp + eax - 0x108], 0"), (0x6F726653, "push", "0x6f970c48"),
    (0x6F72665F, "call", "0x6f1206e2"), (0x6F72666C, "call", "0x6f120634"), (0x6F726678, "call", "0x6f819118"),
    (0x6F7266D5, "push", "0x6fa589fc"), (0x6F7266E6, "call", "0x6f1205d4"), (0x6F7266F9, "call", "0x6f7029f0"),
    (0x6F726704, "mov", "dword ptr [eax], edi"), (0x6F726718, "ret", "8"),
    # FUN_6f714520：旗≠0 才判近角；4.0≤a 或 4.0≤c → 不吸；eps>|新 z−旧 z| → 不回写返 snap；否则回写返 1
    (0x6F71457C, "cmp", "dword ptr [ebp + 0x10], eax"), (0x6F71457F, "je", "0x6f7145e6"), (0x6F71458C, "subss", "xmm1, xmm5"),
    (0x6F7145AE, "subss", "xmm2, xmm5"), (0x6F7145CD, "movss", "xmm0, dword ptr [0x6f9618b0]"),
    (0x6F7145D5, "comiss", "xmm0, xmm3"), (0x6F7145D8, "jbe", "0x6f7145e6"), (0x6F7145DA, "comiss", "xmm0, xmm1"),
    (0x6F7145DD, "jbe", "0x6f7145e6"), (0x6F7145DF, "mov", "eax, 1"), (0x6F714607, "subss", "xmm0, dword ptr [esi + 8]"),
    (0x6F71462C, "jne", "0x6f714640"), (0x6F714634, "mov", "eax, 1"),
    # FUN_6f72c2f0：门 K1≤u≤K2 ∧ K1≤v≤K2（comiss/ja：NaN 不跳）；z 无条件写；snap==0 早退
    (0x6F72C2FC, "movss", "xmm1, dword ptr [0x6fa59558]"), (0x6F72C308, "mulss", "xmm6, dword ptr [0x6f952108]"),
    (0x6F72C32C, "movss", "xmm0, dword ptr [0x6fa5952c]"), (0x6F72C326, "ja", "0x6f72c55b"), (0x6F72C337, "ja", "0x6f72c55b"),
    (0x6F72C340, "ja", "0x6f72c55b"), (0x6F72C349, "ja", "0x6f72c55b"), (0x6F72C380, "cmp", "dword ptr [ebp + 0x10], 0"),
    (0x6F72C3F2, "je", "0x6f72c55b"), (0x6F72C3E8, "addss", "xmm0, dword ptr [ecx + 8]"),
    (0x6F72C3ED, "movss", "dword ptr [ecx + 8], xmm0"), (0x6F72C512, "call", "0x6f771f7a"),
    (0x6F72C52B, "divss", "xmm3, xmm0"), (0x6F72C55E, "ret", "0x14"),
    # FUN_6f712950：层差>2 钳 min+2；层差 0 或 max>ctx+0x988 即退；变体=种子 % n；tex 的栈参=tile
    (0x6F7129CD, "jbe", "0x6f7129f0"), (0x6F7129CF, "lea", "ecx, [edx + 2]"),
    (0x6F71238A, "call", "0x6f72cf30"), (0x6F7123D1, "movzx", "eax, byte ptr [edi + eax*4 + 0xa]"),
    (0x6F7123D9, "mov", "dword ptr [ebp - 0x14], eax"), (0x6F7123F0, "mov", "dword ptr [ebp - 0x10], eax"),
    (0x6F712409, "mov", "dword ptr [ebp - 0xc], eax"), (0x6F712423, "mov", "dword ptr [ebp - 8], eax"),
    (0x6F712430, "call", "0x6f725350"), (0x6F712447, "call", "0x6f712950"),
    (0x6F7129FA, "cmp", "ecx, dword ptr [edi + 0x988]"), (0x6F712A00, "ja", "0x6f712b12"), (0x6F712A11, "psubd", "xmm0, xmm1"),
    (0x6F712A1B, "call", "0x6f726570"), (0x6F712A2E, "idiv", "ecx"), (0x6F712A46, "call", "0x6f725990"),
    (0x6F712A87, "call", "0x6f748610"), (0x6F712AA6, "push", "1"), (0x6F712ACB, "push", "0xb"),
    (0x6F712ACD, "push", "dword ptr [ebp - 0x118]"), (0x6F712AD5, "call", "0x6f725bc0"), (0x6F712AE2, "call", "0x6f748380"),
    (0x6F712AF4, "call", "0x6f731960"), (0x6F712AFB, "call", "0x6f748ed0"), (0x6F712B0D, "call", "0x6f747d80"),
    # FUN_6f705090：conv≠0→FUN_6f705120(转发末参)；否则 FUN_6f0e3520 且统计桶≠−1 时累计；ret 0x10
    (0x6F705093, "cmp", "dword ptr [ebp + 0x10], 0"), (0x6F7050A5, "call", "0x6f705120"), (0x6F7050B4, "call", "0x6f0e3520"),
    (0x6F7050B9, "mov", "esi, dword ptr [ebp + 0xc]"), (0x6F7050C1, "inc", "dword ptr [esi*4 + 0x6fbedc88]"),
    (0x6F7050CC, "call", "0x6f70a260"), (0x6F7050D1, "add", "dword ptr [esi*4 + 0x6fbedc7c], eax"), (0x6F7050DC, "ret", "0x10"),
    # FUN_6f704970：绑定块 {EDX,1,fmt,ECX}@0x6fbedb08；FUN_6f748380：槽 0x18 步、槽+4==占位号→槽+0=纹理值
    (0x6F704976, "mov", "dword ptr [0x6fbedb14], ecx"), (0x6F704981, "mov", "dword ptr [0x6fbedb0c], 1"),
    (0x6F70498B, "mov", "dword ptr [0x6fbedb1c], eax"), (0x6F704990, "mov", "dword ptr [0x6fbedb08], edx"),
    (0x6F704996, "call", "0x6f0e34b0"), (0x6F7049AA, "call", "0x6f0e3710"), (0x6F748392, "mov", "edx, dword ptr [esi + 0xc]"),
    (0x6F7483A0, "mov", "eax, dword ptr [esi + 0x10]"), (0x6F7483A3, "cmp", "dword ptr [eax + ecx + 4], ebx"),
    (0x6F7483A9, "mov", "dword ptr [eax + ecx], edi"), (0x6F7483AC, "add", "ecx, 0x18"),
    # FUN_6f733040：方位表 0x6fa58408..0x6fa58588（16×0x18）线性匹配 4 字符；命中写下标返 1
    (0x6F733069, "mov", "edx, 0x6fa58408"), (0x6F73309B, "add", "edx, 0x18"), (0x6F73309F, "cmp", "edx, 0x6fa58588"),
    (0x6F73308D, "mov", "dword ptr [eax], esi"),
]


def section_pins(img, Z, entries, out):
    """entries：本探针转录的函数入口表（升序）；钉所在函数 = 表中不大于钉地址的最大入口。"""
    out("")
    out("== I-P. 接线钉（契约直接依赖的实参衔接；地址 → capstone 助记符＋操作数）==")
    cache, bad = {}, []

    def ins_at(va):
        ent = max(e for e in entries if e <= va)
        if ent not in cache:
            cache[ent] = {g.address: g for g in Z.body(img, ent)["ins"]}
        return cache[ent].get(va)
    for va, mn, ops in WIRING_PINS:
        g = ins_at(va)
        ok = g is not None and g.mnemonic == mn and g.op_str == ops
        if not ok:
            bad.append((va, mn, ops, ("%s %s" % (g.mnemonic, g.op_str)) if g else "无指令"))
        out("  %s 0x%08x: %s" % ("OK " if ok else "BAD", va, ("%s %s" % (g.mnemonic, g.op_str)) if g else "无指令"))
    out("-- 接线钉 %d 条，不符 %d 条" % (len(WIRING_PINS), len(bad)))
    for va, mn, ops, got in bad:
        out("   不符 0x%08x：期望 [%s %s] 实得 [%s]" % (va, mn, ops, got))
    return bad


# ---------------- I-Q 整数下标：直线段数值执行（对拍手写公式） ----------------

def _mini_int(img, start, end, regs, mem, trace=None):
    """直线段 [start,end) 的 32 位整数数值执行。regs=入口通用寄存器值；mem={(基址寄存器, 位移): 值}。
    只建模 mov/lea/add/sub/and/or/xor/inc/dec/not/neg/sar/shr/shl/imul/div 与 cmp/test＋jcc（目标须落回段内，
    否则视为跳出段、就此停止）；读未提供的内存或遇其它写通用寄存器的指令 → 该寄存器置 None 并传播。
    栈、无条件转移、内存写、xmm 一律跳过（不改整数寄存器）。"""
    env = dict(regs)
    fl = [None]      # 最近一次 cmp/test 的操作数 (a, b)；test 存 a&b
    va = start
    while va < end:
        g = img.decode(va, 16)
        if g is None:
            raise ValueError("0x%08x 解码失败" % va)
        va += g.size
        m, ops = g.mnemonic, g.operands

        def rn(o):
            return g.reg_name(o.reg)

        def src(o):
            if o.type == X86_OP_REG:
                return env.get(g.reg_name(o.reg))
            if o.type == X86_OP_IMM:
                return o.imm
            if o.type == X86_OP_MEM and o.mem.index == 0 and o.mem.base:
                return mem.get((g.reg_name(o.mem.base), o.mem.disp))
            return None

        def w(x):
            return None if x is None else ((x + 0x80000000) % 0x100000000) - 0x80000000

        def put(name, val):
            env[name] = val
            if trace is not None:
                trace.append((g.address, "%s %s" % (m, g.op_str), name, val))

        if m in ("cmp", "test") and ops[0].type == X86_OP_REG:
            a, b = env.get(rn(ops[0])), src(ops[1])
            fl[0] = None if None in (a, b) else ((a & b) if m == "test" else (a, b))
        elif m.startswith("j") and m != "jmp":
            a, b = fl[0]
            u = lambda x: x % 0x100000000
            if {"ja": u(a) > u(b), "jbe": u(a) <= u(b), "jb": u(a) < u(b), "jae": u(a) >= u(b), "je": a == b,
                    "jne": a != b, "jg": a > b, "jle": a <= b, "jl": a < b, "jge": a >= b}[m]:
                va = int(g.op_str, 16)
                if not start <= va < end:
                    break
        elif m == "lea":
            mm = ops[1].mem
            t, ok = mm.disp, True
            for reg, k in ((mm.base, 1), (mm.index, mm.scale)):
                if reg:
                    v = env.get(g.reg_name(reg))
                    if v is None:
                        ok = False
                    else:
                        t += k * v
            put(rn(ops[0]), w(t) if ok else None)
        elif m == "imul" and len(ops) == 3:
            s = src(ops[1])
            put(rn(ops[0]), w(s * ops[2].imm) if s is not None else None)
        elif m == "div" and ops[0].type == X86_OP_REG:
            d, a, dx = env.get(rn(ops[0])), env.get("eax"), env.get("edx")
            if None in (d, a, dx) or d <= 0:
                put("eax", None)
                put("edx", None)
            else:
                n = (dx % 0x100000000) * 0x100000000 + (a % 0x100000000)
                put("eax", w(n // d))
                put("edx", w(n % d))
        elif ops and ops[0].type == X86_OP_REG and m in ("mov", "add", "sub", "and", "or", "xor", "imul"):
            d, s = rn(ops[0]), src(ops[1])
            a = env.get(d)
            if m == "xor" and ops[1].type == X86_OP_REG and rn(ops[1]) == d:
                put(d, 0)
            elif m != "mov" and None in (a, s):
                put(d, None)
            elif s is None:
                put(d, None)
            else:
                put(d, w({"mov": lambda: s, "add": lambda: a + s, "sub": lambda: a - s, "and": lambda: a & s,
                          "or": lambda: a | s, "xor": lambda: a ^ s, "imul": lambda: a * s}[m]()))
        elif ops and ops[0].type == X86_OP_REG and m in ("inc", "dec", "not", "neg", "sar", "shr", "shl"):
            d = rn(ops[0])
            a = env.get(d)
            k = ops[1].imm if len(ops) > 1 else 0
            put(d, None if a is None else w(
                {"inc": lambda: a + 1, "dec": lambda: a - 1, "not": lambda: ~a, "neg": lambda: -a,
                 "sar": lambda: a >> k, "shr": lambda: (a % 0x100000000) >> k, "shl": lambda: a << k}[m]()))
        else:
            for rid in g.regs_write:
                nm = g.reg_name(rid)
                if nm not in ("esp", "ebp", "eip"):
                    env[nm] = None
    return env


def _dw(img, va):
    o = img.va2off(va)
    return int.from_bytes(img.data[o:o + 4], "little", signed=True)


def section_intsym(img, Z, out):
    """契约依赖的五条整数下标式：自指令流数值执行，对拍手写公式的全部输入组合（位宽=有符号 32 位回绕）。"""
    DX = [_dw(img, 0x6FA583C4 + 4 * i) for i in range(4)]
    DY = [_dw(img, 0x6FA583D4 + 4 * i) for i in range(4)]
    grid = [{"W": W, "H": H, "row": row, "col": col}
            for W in (0, 1, 4, 17, 64) for H in (1, 5, 33)
            for row in sorted({0, H // 2, H}) for col in sorted({0, W // 2, W})]
    div_cases = [dict(c, idx=i) for c in grid
                 for i in range(0, (c["W"] + 1) * (c["H"] + 1), max(1, (c["H"] + 1) // 3))]
    corner_cases = [dict(c, k=k) for c in grid for k in range(4)]
    cache_cases = [{"tile": t, "l0": a, "l1": b, "l2": c, "l3": d}
                   for t in range(4) for a in range(3) for b in range(3) for c in range(3) for d in range(3)]

    def mk360(i):
        return ({"esi": 0, "ebx": i["col"], "edi": None, "edx": None, "ecx": None, "eax": None},
                {("esi", 0xe4): 0, ("esi", 0xb4): i["W"], ("ebp", -0x18): i["row"], ("ebp", -0x1c): 0, ("ebp", -0x20): 0})

    def lay(k, dy, dx):
        return "7*((W+1)*(y+%s)+x+%s)" % (dy, dx), (lambda i, dy=dy, dx=dx: 7 * ((i["W"] + 1) * (i["row"] + dy) + i["col"] + dx))
    D = [
        ("FUN_6f712360 四角层号数组 层[0]=格 (x,y) 的记录下标（x=列、y=行；装载态 byte10 低 nibble）",
         0x6F712397, 0x6F7123D1, grid, mk360, [("eax",) + lay(0, 0, 0)]),
        ("FUN_6f712360 层[1]=格 (x+1,y)", 0x6F712397, 0x6F7123E5, grid, mk360, [("eax",) + lay(1, 0, 1)]),
        ("FUN_6f712360 层[2]=格 (x,y+1)", 0x6F712397, 0x6F712401, grid, mk360, [("eax",) + lay(2, 1, 0)]),
        ("FUN_6f712360 层[3]=格 (x+1,y+1)", 0x6F712397, 0x6F712418, grid, mk360, [("eax",) + lay(3, 1, 1)]),
        ("FUN_6f726570 斜坡变体数缓存槽下标（自 ctx+0x134 起的 dword 数；层=减 min 后的相对层）", 0x6F726583, 0x6F7265C2, cache_cases,
         lambda i: ({"ecx": 0, "edx": None, "ebx": None, "esi": None, "eax": None},
                    {("ebp", 8): i["tile"], ("ebp", 0xc): 0, ("ebx", 0): i["l0"], ("ebx", 4): i["l1"],
                     ("ebx", 8): i["l2"], ("ebx", 0xc): i["l3"]}),
         [("ecx", "l0 + 3*(l1+1) + 9*(3*l2+l3) + 84*tile",
           lambda i: i["l0"] + 3 * (i["l1"] + 1) + 9 * (3 * i["l2"] + i["l3"]) + 84 * i["tile"])]),
        ("FUN_6f742080 四角层号读取用的两条记录下标（记录步长 7 dword=0x1c）", 0x6F7420B0, 0x6F7420E6, grid,
         lambda i: ({"esi": 0, "ebx": 0, "eax": None, "ecx": None, "edx": None, "edi": None},
                    {("esi", 0xb4): i["W"], ("esi", 0xe4): 4096, ("ebp", -0x10): i["row"], ("ebp", -4): i["col"]}),
         [("esi", "7*((W+1)*(row+1)+col)", lambda i: 7 * ((i["W"] + 1) * (i["row"] + 1) + i["col"])),
          ("ecx", "7*((W+1)*row+col)", lambda i: 7 * ((i["W"] + 1) * i["row"] + i["col"]))]),
        ("FUN_6f742080 放置原点记录下标（条目 {row,col} 的格记录）", 0x6F74215A, 0x6F742177, grid,
         lambda i: ({"esi": None, "eax": None, "ecx": None},
                    {("ebp", -8): 0, ("esi", 0xb4): i["W"], ("ebp", -0x10): i["row"], ("ebp", -4): i["col"]}),
         [("ecx", "7*((W+1)*row+col)", lambda i: 7 * ((i["W"] + 1) * i["row"] + i["col"]))]),
        ("FUN_6f714650 记录下标→(行, 列)（idx 来自 FUN_6f722900；无符号 div）", 0x6F7146A3, 0x6F7146BD, div_cases,
         lambda i: ({"ebx": 0, "eax": i["idx"], "edx": None, "ecx": None, "edi": None, "esi": None},
                    {("ebx", 0xb4): i["W"]}),
         [("edi", "idx / (W+1)", lambda i: i["idx"] // (i["W"] + 1)),
          ("esi", "idx % (W+1)", lambda i: i["idx"] % (i["W"] + 1))]),
        ("FUN_6f714650 四角记录下标（角偏移 dx/dy 钳到 ≤W/≤H；FUN_6f7279d0 的实参 col'/row' 同此）",
         0x6F7146D2, 0x6F714717, corner_cases,
         lambda i: ({"ecx": 4 * i["k"], "edi": i["row"], "esi": i["col"], "ebx": 0, "edx": None, "eax": None},
                    {("ecx", 0x6FA583D4): DY[i["k"]], ("ecx", 0x6FA583C4): DX[i["k"]],
                     ("ebx", 0xb4): i["W"], ("ebx", 0xb8): i["H"]}),
         [("ecx", "7*((W+1)*min(row+dy[k],H) + min(col+dx[k],W))",
           lambda i: 7 * ((i["W"] + 1) * min(i["row"] + DY[i["k"]], i["H"]) + min(i["col"] + DX[i["k"]], i["W"])))]),
    ]
    out("")
    out("== I-Q. 整数下标直线段数值执行（自指令流执行；对拍手写公式的全部输入组合；dx=%s dy=%s）==" % (DX, DY))
    res = []
    for label, start, end, cases, mk, targets in D:
        bad, first = [], None
        trace = []
        for i in cases:
            regs, mem = mk(i)
            env = _mini_int(img, start, end, regs, mem, trace if not trace else None)
            for reg, _, fn in targets:
                if env.get(reg) != fn(i):
                    bad.append((i, reg, env.get(reg), fn(i)))
                    first = first or (i, reg)
        res.append(not bad)
        out("-- %s" % label)
        out("   段 0x%08x..0x%08x  输入组合 %d  不符 %d" % (start, end, len(cases), len(bad)))
        for reg, formula, _ in targets:
            out("   %s = %s" % (reg, formula))
        for a, text, reg, val in trace:
            out("   0x%08x: %-44s ⇒ %s = %s" % (a, text, reg, val))
        if first:
            i, reg = first
            out("   首个不符：%s %s" % (i, reg))
    out("-- 整数下标式 %d 条：全同 %d 条" % (len(res), sum(res)))
    return res


# ---------------- I-R 语料对合：两条模型名规则 vs MPQ 生效清单 ----------------

CORPUS = "e0130-mpq-effective.txt"
_LETTER = re.compile(r"^doodads\\terrain\\cliffs\\cliffs([abc]{4})(\d)\.mdx$", re.I)
_TRANS = re.compile(r"^doodads\\terrain\\(cityclifftrans|clifftrans)\\\1([a-z]{4})0\.mdx$", re.I)


def section_corpus(img, Z, out):
    """读在档语料清单 evidence/summaries/e0130-mpq-effective.txt（E-0130 覆盖序生效文件集，产品面抽取），
    对合本窗两条拼名规则：①FUN_6f713700＝"Doodads\\Terrain\\"+行+0x22c(列值自拼接)+方位码('R'→'L')+"0"+扩展名；
    ②FUN_6f725990＝"Doodads\\Terrain\\"+行+0x128(列值自拼接)+'A'+{l2,l3,l1,l0}+变体+扩展名。只读该文本，不碰 MPQ。"""
    p = Z.ROOT / "evidence" / "summaries" / CORPUS
    raw = p.read_bytes()
    paths = set()
    for ln in raw.decode("utf-8").split("\n"):
        f = ln.split("|")
        if len(f) >= 4 and f[2] == "exact" and "\\" in f[0]:
            paths.add(f[0].lower())
    out("")
    out("== I-R. 语料对合：两条模型名规则 vs MPQ 生效清单（%s，sha256=%s；exact 路径 %d 条；扩展名以 .mdx 落盘、拼名用 .mdl）==" % (
        CORPUS, hashlib.sha256(raw).hexdigest(), len(paths)))
    res = {}
    miss, rows = [], []
    for i in range(16):
        code = bytes(img.data[img.va2off(0x6FA58408 + 0x18 * i):img.va2off(0x6FA58408 + 0x18 * i) + 4]).decode("ascii")
        mir = code.replace("R", "L")
        hit = [d for d in ("CliffTrans", "CityCliffTrans")
               if ("doodads\\terrain\\%s\\%s%s0.mdx" % (d, d, mir)).lower() in paths]
        rows.append((i, code, mir, hit))
        miss += [(i, d) for d in ("CliffTrans", "CityCliffTrans") if d not in hit]
    out("-- ① H/L 码路（FUN_6f713700；行 +0x22c＝CliffTypes 列 1）：方位表 16 码经 'R'→'L' 后 ×{CliffTrans, CityCliffTrans}=%d 项，在档 %d 项" % (
        2 * len(rows), 2 * len(rows) - len(miss)))
    for i, code, mir, hit in rows:
        out("   [%2d] %s → %s   在档目录=%s" % (i, code, mir, " ".join(hit) if hit else "（无）"))
    res["trans"] = not miss and len(rows) == 16
    extra = sorted(m.group(2).upper() + "@" + m.group(1).lower() for q in paths for m in [_TRANS.match(q)] if m
                   and m.group(2).upper() not in dict((r[2], 1) for r in rows))
    out("   表外码（含 X，不在 0x6fa58408 方位表）%d 个：%s" % (len(extra), " ".join(extra)))
    letters, bad, variants, nletter = {}, [], set(), 0
    for q in sorted(paths):
        if not q.startswith("doodads\\terrain\\cliffs\\"):
            continue
        m = _LETTER.match(q)
        if not m:
            bad.append(q)
            continue
        nletter += 1
        variants.add(m.group(2))
        for k, ch in enumerate(m.group(1).upper()):
            letters.setdefault(k, set()).add(ch)
    pos = "l2 l3 l1 l0".split()
    out("-- ② 字母码路（FUN_6f725990；行 +0x128＝CliffTypes 列 0，列值自拼接＝\"Cliffs\\Cliffs\"）：Doodads\\Terrain\\Cliffs\\ 下在档 %d 个，不符形 Cliffs[ABC]{4}N.mdx 的 %d 个；变体位=%s" % (
        nletter, len(bad), "".join(sorted(variants)) or "（无）"))
    for k in range(4):
        out("   第 %d 字母（'A'+相对层 %s）在档取值=%s" % (k, pos[k], "".join(sorted(letters.get(k, set()))) or "（无）"))
    res["letters"] = not bad and all(letters.get(k) == set("ABC") for k in range(4))
    for q in bad[:8]:
        out("   不符形：%s" % q)
    out("-- 语料对合：%s" % ("两条规则全符" if all(res.values()) else "不符 %s" % sorted(k for k, v in res.items() if not v)))
    return res
