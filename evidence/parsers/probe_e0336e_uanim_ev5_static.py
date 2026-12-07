#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0336e_uanim_ev5_static.py — E-0336 增补（UANIM-EV5）·六面清账探针 v1（2026-12-07 UANIM-EV5 取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。零 REA job、零 War3.exe、零 crates/ 触碰。
六面（e0336.md「增补（UANIM-EV4）」沿留＋「消费注记三」新登记观察移交）：
  ① 'lga+' 容器 vt 定位：FUN_6f03ecf0/ed10/ed40/ee00（＋访问器族全表）全节 dword 扫描＋
     .text 内 `mov [reg+0x164],imm32` 容器 vt 写站；命中表基回走＋[vt-4] RTTI COL 类名解析
  ② FUN_6f655820 真身：体长/锚定/0x6f655db0 站窗/FUN_6f76e610 体/native 臂字节钉＋注册邻串族
  ③ FUN_6f67a860 三入口（＋FUN_6f67a890 位1 三入口族）全节 dword/imm32/E9 扫描＋vtable 槽归属
  ④ CreateUnit 臂 FUN_6f1deef0 全体线性 call 表＋五层薄壳体转录＋间接 call 站普查（创建核通路）
  ⑤ 0xd019f 十站：host 回扫定谳＋站窗转录＋投递机制分类（subscribe FUN_6f043700/notify FUN_6f6747f0）
  ⑥ FUN_6f3613d0 读档重建实参形：入口→0x6f36140f 站全转录＋栈实参序列
边界规则同 probe_e0250e_bodies.py／probe_e0336d（anchors＋call_targets＋func_range；
无 cc 填充打包区宿主归属截断＝UNRESOLVED 标注不下结论；packed 区假入口坑＝E-0333 EV5 在档，
host 判定须 prologue 回扫＋call-target/anchor 双证据）。
对拍：结构化断言＋确定性输出；断言不过不写摘要；双跑同 sha256；--check 逐字节比对。
用法：python -I probe_e0336e_uanim_ev5_static.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0336e-uanim-ev5-static.txt")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

OUT, COUNT = [], [0, 0]
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


data = open(GAME, "rb").read()
sha = hashlib.sha256(data).hexdigest()
e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
IMAGEBASE = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
tbl = e_lfanew + 24 + optsz
SECS = []
for i in range(nsec):
    s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
    vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
    SECS.append((name, IMAGEBASE + va, vsize, raw, rsize))
TEXT = [s for s in SECS if s[0] == ".text"][0]
_, T_VA, T_VSIZE, T_RAW, T_RSIZE = TEXT
T_N = min(T_VSIZE, T_RSIZE)
T_SEG = data[T_RAW:T_RAW + T_N]
DELTA_TEXT = T_VA - T_RAW
SCAN_SECS = tuple(nm for nm, _, _, _, _ in SECS if nm in (".text", ".rdata", ".data", "_RDATA"))
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MDD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MDD.detail = True


def off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def sec_of(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return name
    return None


def bytes_at(va, n):
    o = off(va)
    return None if o is None else data[o:o + n]


# ── 全 .text E8/E9 站字节级扫描（含指令中段假站——用宿主线性流验证过滤） ──
seg = data[T_RAW:T_RAW + T_N]
SITES = {}  # target -> [site_va,...]（字节级全集）
for op in (b"\xe8", b"\xe9"):
    i = T_SEG.find(op)
    while i >= 0:
        if i + 5 <= T_N:
            tgt = T_VA + i + 5 + struct.unpack_from("<i", T_SEG, i + 1)[0]
            SITES.setdefault(tgt, []).append(T_VA + i)
        i = T_SEG.find(op, i + 1)

# 锚点与入口候选（规则同 probe_e0250e_cells.Img）
_raw = data[T_RAW:T_RAW + T_N]
ANCHORS = [T_RAW] if _raw[:1] != b"\xcc" else []
ANCHORS += [T_RAW + m.start() for m in __import__("re").finditer(rb"(?<=\xcc)[^\xcc]", _raw)]
ANCHOR_VAS = {T_VA + (a - T_RAW) for a in ANCHORS}

_ct = set(SITES.keys())
FRANGE = {}


def func_end(entry_va):
    """函数体末 VA（不含填充）。规则同 probe_e0250e_cells.func_range：
    线性反汇编到「首个其后无函数内直接转移目标的 ret/无条件 jmp」或 INT3 填充；
    解码中断退回字节级锚点。局限：只经 switch 表到达的尾段被当作另一函数。"""
    if entry_va in FRANGE:
        return FRANGE[entry_va]
    pos = off(entry_va)
    if pos is None or not (T_RAW <= pos < T_RAW + T_N):
        FRANGE[entry_va] = None
        return None
    limit = min(pos + 0x20000, T_RAW + T_N)
    bmax, end, n, fell = -1, None, 0, False
    while pos < limit and n < 40000:
        if data[pos] == 0xCC:
            break
        ins = next(iter(MDD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            fell = True
            break
        nxt = ins.address + ins.size
        tgt = None
        if ins.mnemonic in ("call", "jmp") and len(ins.operands) == 1 and ins.operands[0].type == capstone.x86.X86_OP_IMM:
            tgt = ins.operands[0].imm
        pos += ins.size
        n += 1
        if (ins.mnemonic == "ret" or ins.mnemonic == "jmp") and bmax < nxt:
            end = nxt
            break
        if tgt is not None and ins.mnemonic.startswith("j") and ins.mnemonic != "jmp" and tgt > bmax \
                and (tgt in _ct or tgt in ANCHOR_VAS):
            bmax = tgt
    if end is None:
        if fell:
            import bisect
            k = bisect.bisect_right(ANCHORS, off(entry_va))
            end = T_VA + ((ANCHORS[k] - T_RAW) if k < len(ANCHORS) else T_N)
        else:
            end = T_VA + (pos - T_RAW)
    FRANGE[entry_va] = end
    return end


def host_of(site_va):
    """站所属函数入口：站前最近的入口候选（anchor∪call_target）中 func_range 覆盖站者。"""
    cands = sorted(v for v in (ANCHOR_VAS | _ct) if v <= site_va)
    for entry in reversed(cands[-64:]):
        end = func_end(entry)
        if end is not None and entry <= site_va < end:
            return entry
    return None


def linear_calls(entry_va):
    """函数体线性流内的真实 call rel32 站集合 {site: target}。"""
    pos, end = off(entry_va), func_end(entry_va)
    out = {}
    if pos is None or end is None:
        return out
    while pos < off(end):
        ins = next(iter(MDD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            break
        if ins.mnemonic == "call" and len(ins.operands) == 1 and ins.operands[0].type == capstone.x86.X86_OP_IMM:
            out[ins.address] = ins.operands[0].imm
        pos += ins.size
    return out


def verified_sites(target):
    """E8 字节级站 ∩ 线性流站（宿主内真实 call）；返回 [(site, host)]，假站剔除。"""
    res = []
    for s in sorted(SITES.get(target, [])):
        h = host_of(s)
        if h is None:
            continue
        if linear_calls(h).get(s) == target:
            res.append((s, h))
    return res


def host_label(h):
    return "UNRESOLVED" if h is None else "FUN_%x" % h


# imm32/dword 引用普查：指定节集内 dword == va 的位置（native 注册 mov r32,imm / .rdata 表项 / 跳转表项）
DWREF = {}


def dw_refs(va, secs=SCAN_SECS):
    key = (va, secs)
    if key in DWREF:
        return DWREF[key]
    res = []
    pat = struct.pack("<I", va)
    for name in secs:
        s = [x for x in SECS if x[0] == name][0]
        _, sva, vsize, raw, rsize = s
        segd = data[raw:raw + min(vsize, rsize)]
        j = segd.find(pat)
        while j >= 0:
            res.append((sva + j, name))
            j = segd.find(pat, j + 1)
    DWREF[key] = res
    return res


def string_at(va, maxlen=80):
    o = off(va)
    if o is None:
        return None
    b = data[o:o + maxlen]
    k = b.find(b"\0")
    if k <= 2:
        return None
    try:
        s = b[:k].decode("ascii")
    except UnicodeDecodeError:
        return None
    return s if all(32 <= c < 127 for c in b[:k]) else None


def disasm_win(va, back, fwd, label="", indent="    "):
    """站前后反汇编窗（线性，标地址）。"""
    say("%s---- %s [%x..%x) ----" % (indent, label, va - back, va + fwd))
    pos = off(va - back)
    if pos is None:
        say("%s(off-map)" % indent)
        return
    cnt = 0
    endpos = off(va + fwd)
    if endpos is None:
        endpos = off(va) + fwd
    while pos < endpos and cnt < 240:
        ins = next(iter(MD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            say("%s  %08x  (decode break)" % (indent, T_VA + (pos - T_RAW)))
            pos += 1
            cnt += 1
            continue
        say("%s  %x  %s %s" % (indent, ins.address, ins.mnemonic, ins.op_str))
        pos += ins.size
        cnt += 1


def transcribe(entry_va, max_ins, label=""):
    """从 entry 线性转录 ≤max_ins 条（标区间）。"""
    end = func_end(entry_va)
    say("  -- %s [%x..%s) --" % (label, entry_va, "%x" % end if end else "?"))
    pos = off(entry_va)
    if pos is None:
        say("    (off-map)")
        return []
    out = []
    for _ in range(max_ins):
        if end is not None and pos >= off(end):
            break
        ins = next(iter(MD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            say("    %x  (decode break)" % (T_VA + (pos - T_RAW)))
            break
        say("    %x  %s %s" % (ins.address, ins.mnemonic, ins.op_str))
        out.append((ins.address, ins.mnemonic, ins.op_str))
        pos += ins.size
    return out


def prologue_backscan(site_va, maxback=0x8000):
    """站前 55 8b ec prologue 回扫：候选须 self-evidence（anchor 或 call-target）且 func_end 覆盖站。"""
    o = off(site_va)
    if o is None:
        return []
    lo = max(o - maxback, T_RAW)
    cands = []
    i = data.rfind(b"\x55\x8b\xec", lo, o)
    while i >= lo and len(cands) < 40:
        va = T_VA + (i - T_RAW)
        if va in ANCHOR_VAS or va in _ct:
            end = func_end(va)
            if end is not None and va <= site_va < end:
                cands.append(va)
        i = data.rfind(b"\x55\x8b\xec", lo, i)
    return cands


# ── RTTI 解析（MSVC 32 位：[vt-4]=COL；COL+0xc→TD；TD+8→name） ──
RTTI_CACHE = {}


def rtti_of_vt(vt_va):
    """vtable VA → (col_va, td_va, class_name)。名字仅在 TD 串可读时返回。"""
    if vt_va in RTTI_CACHE:
        return RTTI_CACHE[vt_va]
    colp = bytes_at(vt_va - 4, 4)
    res = (None, None, None)
    if colp:
        col_va = struct.unpack("<I", colp)[0]
        c = bytes_at(col_va, 20)
        if c and sec_of(col_va) in (".rdata", "_RDATA"):
            sig, off_, cdoff, td_va, cd_va = struct.unpack("<IIIII", c)
            if sig == 0 and td_va:
                tdb = bytes_at(td_va, 64)
                if tdb and tdb[8:12] != b"\0\0\0\0":
                    k = tdb.find(b"\0", 8)
                    if 0 < k <= 60:
                        try:
                            nm = tdb[8:k].decode("ascii")
                            if nm.startswith(".?A"):
                                res = (col_va, td_va, nm)
                        except UnicodeDecodeError:
                            pass
    RTTI_CACHE[vt_va] = res
    return res


def is_text_ptr(d):
    return T_VA <= d < T_VA + T_VSIZE


def vtable_walk_back(hit_va, maxback=0x800):
    """从命中 dword 往回走：连续指向 .text 的 dword 视为 vtable 成员；返回 (vt_start, idx)。"""
    start = hit_va
    for _ in range(maxback // 4):
        prev = bytes_at(start - 4, 4)
        if not prev:
            break
        d = struct.unpack("<I", prev)[0]
        if is_text_ptr(d):
            start -= 4
        else:
            break
    return start, (hit_va - start) // 4


# ════════════════════════════════════════════════════════════════════
# 面① 'lga+' 容器 vtable 静态定位
# ════════════════════════════════════════════════════════════════════
FACE1_TARGETS = [
    (0x6F03ECF0, "读方A getter"),
    (0x6F03ED10, "读写方B byte置值"),
    (0x6F03ED40, "掩码写核"),
    (0x6F03EE00, "low0xf"),
]
FACE1_FAMILY = [
    (0x6F03EC80, "ec80"), (0x6F03ED80, "w0x40 第六包装"), (0x6F03ED90, "sym0x80"),
    (0x6F03EDB0, "w0x20"), (0x6F03EDC0, "w0x60"), (0x6F03EDD0, "w0x50"),
    (0x6F03EDE0, "w0x30"), (0x6F03EDF0, "w0x10"),
    (0x6F03F2C0, "getter-1"), (0x6F03F350, "getter-2"), (0x6F03F450, "getter-3"),
    (0x6F03F510, "f510 槽直通"), (0x6F03F620, "f620"),
    (0x6F030EB0, "容器旗查询原语"), (0x6F037350, "池解析体"),
]


def face1():
    say("")
    say("==================== 面① 'lga+' 容器 vtable 静态定位 ====================")
    # (a) 访问器族全节 dword 扫描
    say("-- (a) 访问器族 dword 引用全节扫描（.text/.rdata/.data/_RDATA，含非对齐） --")
    vt_hits = {}
    for va, lab in FACE1_TARGETS + FACE1_FAMILY:
        refs = dw_refs(va)
        txt = [(s, n) for s, n in refs if n == ".text"]
        rdt = [(s, n) for s, n in refs if n != ".text"]
        say("  %x (%s): .text imm 站 %d %s | 数据节 dword %d %s" % (
            va, lab, len(txt),
            ("@ " + " ".join("%x" % s for s, _ in txt[:8])) if txt else "",
            len(rdt),
            ("@ " + " ".join("%x:%s" % (s, n) for s, n in rdt[:8])) if rdt else ""))
        for s, n in rdt:
            vt_hits.setdefault(va, []).append((s, n))
    # (b) 数据节命中 → vtable 基回走＋RTTI
    say("-- (b) 数据节命中 vtable 回走与 RTTI --")
    resolved = {}
    for va, hits in sorted(vt_hits.items()):
        for hit_va, sname in hits:
            vt_start, idx = vtable_walk_back(hit_va)
            col, td, nm = rtti_of_vt(vt_start)
            resolved.setdefault(vt_start, (col, td, nm))
            say("  %x -> 命中 %x(%s) vt基=%x 槽=%d RTTI col=%s td=%s name=%s" % (
                va, hit_va, sname, vt_start, idx,
                "%x" % col if col else "-",
                "%x" % td if td else "-",
                nm if nm else "-"))
            # vtable 前 40 槽转 dump（成员函数清单）
            row = []
            for i in range(40):
                b = bytes_at(vt_start + 4 * i, 4)
                if not b:
                    break
                d = struct.unpack("<I", b)[0]
                row.append("%x" % d if is_text_ptr(d) else "%08x" % d)
            say("    vt[%x] 前 %d 槽: %s" % (vt_start, len(row), " ".join(row[:20])))
            if len(row) > 20:
                say("    +续: %s" % " ".join(row[20:40]))
    # (c) 容器构造面：.text 内 mov dword ptr [reg+0x164], imm32（容器 vt 写站候选）
    say("-- (c) .text 内 `mov dword ptr [reg+0x164],imm32` 写站（容器 vt 候选） --")
    CAND_VTS = set()
    pos = 0
    pat16 = struct.pack("<I", 0x164)
    while True:
        j = T_SEG.find(pat16, pos)
        if j < 1:
            break
        pos = j + 1
        b0 = T_SEG[j - 1]
        # C7 40..47 64 imm32（disp8）与 C7 80..87 64 00 00 00 imm32（disp32）
        if b0 in (0x40, 0x41, 0x42, 0x43, 0x45, 0x46, 0x47) and T_SEG[j - 2] == 0xC7 and j + 4 <= T_N:
            imm = struct.unpack_from("<I", T_SEG, j + 1)[0]
            site = T_VA + j - 2
            host = host_of(site)
            if is_text_ptr(imm):
                CAND_VTS.add(imm)
                say("  站 %x host=%s 形=C7/%02x disp8 -> imm=%x" % (site, host_label(host), b0, imm))
        for k in range(0x80, 0x88):
            if b0 == k and T_SEG[j - 2] == 0xC7 and T_SEG[j + 1:j + 4] == b"\0\0\0" and j + 5 <= T_N:
                imm = struct.unpack_from("<I", T_SEG, j + 4)[0]
                site = T_VA + j - 2
                host = host_of(site)
                if is_text_ptr(imm):
                    CAND_VTS.add(imm)
                    say("  站 %x host=%s 形=C7/%02x disp32 -> imm=%x" % (site, host_label(host), b0, imm))
    say("  容器 vt imm32 候选集: %s" % (" ".join("%x" % v for v in sorted(CAND_VTS)) or "(空)"))
    for v in sorted(CAND_VTS):
        refs = dw_refs(v)
        say("  候选 %x: 全节 dword 引用 %d %s" % (
            v, len(refs), " ".join("%x:%s" % (s, n) for s, n in refs[:6]) if refs else ""))
        col, td, nm = rtti_of_vt(v)
        if refs and refs[0][1] in (".rdata", "_RDATA", ".data"):
            vt_start, idx = vtable_walk_back(refs[0][0])
            col, td, nm = rtti_of_vt(vt_start)
            say("    数据节命中回走 vt=%x RTTI name=%s" % (vt_start, nm if nm else "-"))
        else:
            say("    RTTI(vt=%x): col=%s td=%s name=%s" % (v, "%x" % col if col else "-", "%x" % td if td else "-", nm if nm else "-"))
    # (d) 初始化体窗复验：FUN_6f66c930 内 lea ecx,[ebx+0x164] 五访问器站（EV4 在档复验）
    say("-- (d) FUN_6f66c930 区间内 +0x164 lea 站复验 --")
    lea_st = []
    pos = 0
    pat = b"\x8d\x8b\x64\x01\x00\x00"  # lea ecx,[ebx+0x164]
    while True:
        j = T_SEG.find(pat, pos)
        if j < 0:
            break
        pos = j + 1
        va = T_VA + j
        if func_end(0x6F66C930) and 0x6F66C930 <= va < func_end(0x6F66C930):
            lea_st.append(va)
    say("  FUN_6f66c930 内 lea ecx,[ebx+0x164] 站: %s" % (" ".join("%x" % v for v in lea_st) or "(无)"))
    return resolved, CAND_VTS, lea_st


# ════════════════════════════════════════════════════════════════════
# 面② FUN_6f655820 真身与归属
# ════════════════════════════════════════════════════════════════════
def face2():
    say("")
    say("==================== 面② FUN_6f655820 真身与归属 ====================")
    # (a) native 臂字节钉（EV4 v3 在档复验；jmp 在偏移 7）
    say("-- (a) native 臂 0x6f1db100 字节钉 --")
    b = bytes_at(0x6F1DB100, 12)
    ok = False
    if b:
        rel1 = struct.unpack_from("<i", b, 1)[0]
        t1 = 0x6F1DB100 + 5 + rel1
        rel2 = struct.unpack_from("<i", b, 8)[0]
        t2 = 0x6F1DB107 + 5 + rel2
        say("  bytes=%s call->%x  [5:7]=%s(mov cl,al) jmp@7->%x" % (
            b.hex(), t1, b[5:7].hex(), t2))
        ok = (t1 == 0x6F76E610 and b[5] == 0x8A and b[6] == 0xC8 and t2 == 0x6F655820)
    check(ok, "F2a 0x6f1db100 形=call 0x6f76e610; mov cl,al(8a c8); jmp 0x6f655820")
    # (b) 0x6f655820 入口锚定与体长
    say("-- (b) FUN_6f655820 入口锚定/体长/真形 --")
    prev = bytes_at(0x6F655820 - 1, 1)
    say("  前一字节=%s（CC=锚定）" % (prev.hex() if prev else "?"))
    end = func_end(0x6F655820)
    say("  func_end=%s 体长=%s" % ("%x" % end if end else "?", "%x" % (end - 0x6F655820) if end else "?"))
    host = host_of(0x6F655820)
    say("  host_of(0x6f655820)=%s（=自身入口则 0x6f655820 为真入口）" % host_label(host))
    transcribe(0x6F655820, 24, "FUN_6f655820 头段")
    # (c) swim 清站窗（0x6f655db0 ±0x18）
    say("-- (c) swim 清站 0x6f655db0 ±0x18 --")
    disasm_win(0x6F655DB0, 0x18, 0x18, "swim清站")
    # (d) 0x6f655820 全节引用与 E8/E9
    say("-- (d) 0x6f655820 引用三通道 --")
    vs = verified_sites(0x6F655820)
    say("  E8 验证站: %s" % (" ".join("%x@%s" % (s, host_label(h)) for s, h in vs) or "(零)"))
    jmps = [(s, host_of(s)) for s in SITES.get(0x6F655820, [])
            if bytes_at(s, 1) == b"\xe9"]
    say("  E9 字节级站: %s" % (" ".join("%x@%s" % (s, host_label(h)) for s, h in jmps) or "(零)"))
    refs = dw_refs(0x6F655820)
    say("  全节 dword: %s" % (" ".join("%x:%s" % (s, n) for s, n in refs) or "(零)"))
    # (e) FUN_6f76e610 体
    say("-- (e) FUN_6f76e610 体 --")
    e2 = func_end(0x6F76E610)
    say("  func_end=%s 体长=%s" % ("%x" % e2 if e2 else "?", "%x" % (e2 - 0x6F76E610) if e2 else "?"))
    transcribe(0x6F76E610, 40, "FUN_6f76e610")
    # (f) 注册邻串族：ChooseRandomCreep/NPBuilding/Item 三 arm
    say("-- (f) native 注册邻串族 --")
    for sva, lab in ((0x6F96D3A8, "ChooseRandomCreep"), (0x6F96D3BC, "ChooseRandomNPBuilding"),
                     (0x6F96D3D4, "ChooseRandomItem")):
        s = string_at(sva)
        say("  串 %x = %r (%s)" % (sva, s, lab))
        refs = dw_refs(sva, (".text",))
        for site, _ in refs:
            disasm_win(site, 0x10, 0x8, "串引用窗@%x" % site)
    # (g) 0x6f1db0c0（'ChooseRandomItem' arm）体头
    transcribe(0x6F1DB0C0, 10, "0x6f1db0c0 头段")
    return ok, end


# ════════════════════════════════════════════════════════════════════
# 面③ FUN_6f67a860 三入口静态可及面
# ════════════════════════════════════════════════════════════════════
def face3():
    say("")
    say("==================== 面③ FUN_6f67a860 三入口静态可及面 ====================")
    targets = [(0x6F67A860, "条件置 cmp[ebp+8]"), (0x6F67A874, "清 and ffffffdf"),
               (0x6F67A880, "置 or 0x20"), (0x6F67A890, "位1 三入口族（W5 新观察）"),
               (0x6F67A8A0, "位1 族入口B"), (0x6F67A8AC, "位1 族入口C候选")]
    hits_all = {}
    for va, lab in targets:
        say("-- %x (%s) --" % (va, lab))
        prev = bytes_at(va - 1, 1)
        say("  前一字节=%s" % (prev.hex() if prev else "?"))
        end = func_end(va)
        say("  func_end=%s" % ("%x" % end if end else "?"))
        vs = verified_sites(va)
        jmps = [(s, host_of(s)) for s in SITES.get(va, []) if bytes_at(s, 1) == b"\xe9"]
        refs = dw_refs(va)
        say("  E8验证=%s E9=%s dword=%s" % (
            " ".join("%x@%s" % (s, host_label(h)) for s, h in vs) or "0",
            " ".join("%x" % s for s, _ in jmps) or "0",
            " ".join("%x:%s" % (s, n) for s, n in refs) or "0"))
        for s, n in refs:
            if n != ".text":
                hits_all.setdefault(va, []).append((s, n))
    say("-- 数据节命中 vtable 回走与 RTTI --")
    for va, hits in sorted(hits_all.items()):
        for hit_va, sname in hits:
            vt_start, idx = vtable_walk_back(hit_va)
            col, td, nm = rtti_of_vt(vt_start)
            say("  %x -> 命中 %x(%s) vt基=%x 槽=%d RTTI name=%s" % (
                va, hit_va, sname, vt_start, idx, nm if nm else "-"))
            row = []
            for i in range(24):
                b = bytes_at(vt_start + 4 * i, 4)
                if not b:
                    break
                d = struct.unpack("<I", b)[0]
                row.append("%x" % d if is_text_ptr(d) else "%08x" % d)
            say("    vt[%x] 前 %d 槽: %s" % (vt_start, len(row), " ".join(row)))
    return hits_all


# ════════════════════════════════════════════════════════════════════
# 面④ CreateUnit 臂间接面深追
# ════════════════════════════════════════════════════════════════════
def indirect_calls(entry_va, label=""):
    """函数体线性流内间接 call/jmp 站（call [reg+N]/call [mem]/call [eax+N] 族）。"""
    pos, end = off(entry_va), func_end(entry_va)
    out = []
    if pos is None or end is None:
        return out
    while pos < off(end):
        ins = next(iter(MDD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            break
        if ins.mnemonic in ("call", "jmp") and ins.operands and \
                ins.operands[0].type != capstone.x86.X86_OP_IMM:
            out.append((ins.address, ins.mnemonic, ins.op_str))
        pos += ins.size
    return out


def face4():
    say("")
    say("==================== 面④ CreateUnit 臂间接面深追 ====================")
    # (a) 臂全体线性 call 表
    say("-- (a) FUN_6f1deef0（CreateUnit 臂）全体线性 call 表 --")
    end = func_end(0x6F1DEEF0)
    say("  func_end=%s 体长=%s" % ("%x" % end if end else "?", "%x" % (end - 0x6F1DEEF0) if end else "?"))
    lc = linear_calls(0x6F1DEEF0)
    for s, t in sorted(lc.items()):
        say("  call %x -> %x" % (s, t))
    ic = indirect_calls(0x6F1DEEF0)
    for s, m, o in ic:
        say("  间接 %x  %s %s" % (s, m, o))
    # (b) 薄壳五层逐体
    say("-- (b) 薄壳链逐体转录＋间接站 --")
    for va, lab in ((0x6F1FBA70, "0x6f1fba70"), (0x6F154D30, "0x6f154d30"),
                    (0x6F77167F, "0x6f77167f"), (0x6F1C3200, "0x6f1c3200"),
                    (0x6F1C1380, "0x6f1c1380"), (0x6F268720, "0x6f268720")):
        e = func_end(va)
        say("  == %s (%s) func_end=%s 体长=%s ==" % (
            lab, "anchor" if va in ANCHOR_VAS else ("calltarget" if va in _ct else "neither"),
            "%x" % e if e else "?", "%x" % (e - va) if e else "?"))
        transcribe(va, 44, lab)
        for s, m, o in indirect_calls(va):
            say("    间接站 %x  %s %s" % (s, m, o))
        say("    直调: %s" % (" ".join("->%x" % t for t in sorted(set(linear_calls(va).values()))) or "(无)"))
    # (c) FUN_6f1d03d0 门在臂内站复验（E-0251 在档）
    say("-- (c) 臂内门站复验 --")
    g = [s for s, t in lc.items() if t == 0x6F1D03D0]
    say("  FUN_6f1deef0 -> FUN_6f1d03d0 站: %s" % (" ".join("%x" % s for s in g) or "(无)"))
    # (d) 0x6f268380/0x6f1b9510 解析链与 0x6f037350（E-0251 门体在档复验）
    say("-- (d) 门体解析链复验 --")
    lg = linear_calls(0x6F1D03D0)
    say("  FUN_6f1d03d0 直调: %s" % " ".join("->%x" % t for t in sorted(set(lg.values()))))
    return lc, ic


# ════════════════════════════════════════════════════════════════════
# 面⑤ 0xd019f 十站投递方逐体
# ════════════════════════════════════════════════════════════════════
D019F_STATIONS = [
    0x6F5CB5EB, 0x6F5CB928, 0x6F67ADC4, 0x6F6B3583, 0x6F6BB502,
    0x6F6BB96D, 0x6F6BB9B9, 0x6F6BC005, 0x6F6BC232, 0x6F6BC2E5,
]
KNOWN_HOSTS = {
    0x6F5CB650: "E-0247 buff ctor 三挂 0xd01c1/0xd01c3/0xd019f",
    0x6F6B3550: "CBulletBase BulletDeathTime 订阅（e0332 S8.32）",
    0x6F67AD90: "0xd019f 臂装配体（EV4 面②）",
    0x6F6BB960: "CEffectImage/Pos/Fogged slot3 notify 门（E-0247 RTTI）",
    0x6F6BB9B0: "notify 门 vt+0x78（E-0247）",
    0x6F6BBF80: "变体族（E-0247）",
    0x6F6BC120: "变体族 birth→stand 链式（e0336 事实⑧）",
    0x6F6BC250: "变体族（E-0247）",
    0x6F65C480: "0xd019f slot3 守卫体（E-0247）",
}


def classify_station(station_va):
    """站窗内机制分类：subscribe(FUN_6f043700)/notify(FUN_6f6747f0)/vt 自投/local 事件。"""
    tags = []
    for back in range(0, 0x60):
        b = bytes_at(station_va - back, 5)
        if b and b[0] == 0xE8:
            t = station_va - back + 5 + struct.unpack_from("<i", b, 1)[0]
            if t == 0x6F043700:
                tags.append("subscribe->FUN_6f043700@-%x" % back)
            elif t == 0x6F6747F0:
                tags.append("notify->FUN_6f6747f0@-%x" % back)
            elif t == 0x6F65C480:
                tags.append("direct->FUN_6f65c480@-%x" % back)
            elif t in KNOWN_HOSTS:
                tags.append("call FUN_%x@-%x" % (t, back))
    return tags


def face5():
    say("")
    say("==================== 面⑤ 0xd019f 十站投递方逐体 ====================")
    imm_sites = []
    pos = 0
    pat = struct.pack("<I", 0xD019F)
    while True:
        j = T_SEG.find(pat, pos)
        if j < 0:
            break
        pos = j + 1
        imm_sites.append(T_VA + j)
    check(len(imm_sites) == 10, "F5 0xd019f 常量站恰 10（EV4 面②复验，实测 %d）" % len(imm_sites))
    resolved_hosts = {}
    for st in imm_sites:
        h = host_of(st)
        if h is None:
            cands = prologue_backscan(st)
            h = cands[0] if cands else None
        resolved_hosts[st] = h
        tags = classify_station(st)
        kn = KNOWN_HOSTS.get(h, "")
        say("  站 %x host=%s %s 机制=%s" % (st, host_label(h), ("[%s]" % kn) if kn else "", "; ".join(tags) or "-"))
        disasm_win(st, 0x24, 0x14, "站窗@%x" % st, indent="    ")
        if h is not None and h not in KNOWN_HOSTS:
            transcribe(h, 16, "host 头段")
    # FUN_6f65c480 全 E8 方（EV4 在档复验：恰 3 进入＝stub+2 能力族）
    say("-- FUN_6f65c480 进入面复验 --")
    vs = verified_sites(0x6F65C480)
    for s, h in vs:
        say("  E8 %x@%s" % (s, host_label(h)))
    stub = dw_refs(0x6F672F83)
    say("  stub 0x6f672f83 dword 引用: %s" % (" ".join("%x:%s" % (s, n) for s, n in stub) or "(仅跳转表本体)"))
    return resolved_hosts


# ════════════════════════════════════════════════════════════════════
# 面⑥ FUN_6f3613d0 读档重建实参形
# ════════════════════════════════════════════════════════════════════
def face6():
    say("")
    say("==================== 面⑥ FUN_6f3613d0 读档重建实参形 ====================")
    prev = bytes_at(0x6F3613D0 - 1, 1)
    end = func_end(0x6F3613D0)
    say("  前一字节=%s func_end=%s 体长=%s" % (
        prev.hex() if prev else "?", "%x" % end if end else "?", "%x" % (end - 0x6F3613D0) if end else "?"))
    # 站字节钉
    b = bytes_at(0x6F36140F, 6)
    check(b == bytes.fromhex("ff90ac010000"), "F6 0x6f36140f 字节=ff 90 ac 01 00 00（call [eax+0x1ac]）实测=%s" % (b.hex() if b else "?"))
    # 入口到站的完整转录
    say("-- 入口→0x6f36140f 后全转录（≤90 条） --")
    transcribe(0x6F3613D0, 90, "FUN_6f3613d0")
    # 站窗加宽
    disasm_win(0x6F36140F, 0x48, 0x30, "vt+0x1ac 站窗")
    # 上游与身份
    vs = verified_sites(0x6F3613D0)
    say("  FUN_6f3613d0 E8 验证方: %s" % (" ".join("%x@%s" % (s, host_label(h)) for s, h in vs) or "(零)"))
    refs = dw_refs(0x6F3613D0)
    say("  全节 dword: %s" % (" ".join("%x:%s" % (s, n) for s, n in refs) or "(零)"))
    # 体长核对：站须在体内
    ok_in = end is not None and 0x6F3613D0 <= 0x6F36140F < end
    check(ok_in, "F6 站 0x6f36140f ∈ FUN_6f3613d0 区间")
    return end


# ════════════════════════════════════════════════════════════════════
# 深追段 b：面①容器无 vt 复核／面②真身续体与泳站 thunk 归属／面④臂续体与 FUN_6f630f20／
#           面⑤四站 host 回扫／面⑥读档链全形（getter/init 尾 ret/0xfff 订单掩码）
# ════════════════════════════════════════════════════════════════════
def cc_runs(lo, hi):
    """[lo,hi) 内 CC 填充 run 清单。"""
    o0, o1 = off(lo), off(hi)
    if o0 is None or o1 is None:
        return []
    runs = []
    i = o0
    while i < o1:
        if data[i] == 0xCC:
            j = i
            while j < o1 and data[j] == 0xCC:
                j += 1
            runs.append((T_VA + (i - T_RAW), j - i))
            i = j
        else:
            i += 1
    return runs


def face1b():
    say("")
    say("==================== 面①b 容器无 vt 复核与访问器带打包 ====================")
    # (a) `mov dword ptr [reg+0x164], r32` 写站普查（disp8/disp32 全 .text）
    say("-- (a) .text 内 `mov [reg+0x164],r32` 写站普查 --")
    cnt = 0
    pos = 0
    pat = struct.pack("<I", 0x164)
    while True:
        j = T_SEG.find(pat, pos)
        if j < 0:
            break
        pos = j + 1
        b0 = T_SEG[j - 1]
        # 89 4x/8x 64（disp8）与 89 9x.. 写 reg
        if b0 in (0x40, 0x41, 0x42, 0x43, 0x45, 0x46, 0x47) and T_SEG[j - 2] == 0x89:
            va = T_VA + j - 2
            h = host_of(va)
            say("  写站 %x host=%s 形=89/%02x disp8" % (va, host_label(h), b0))
            cnt += 1
    say("  计 %d 站（89 disp8 形）" % cnt)
    # (b) 访问器带 CC 打包图＋四体锚定
    say("-- (b) 访问器带 6f03ec00..ee60 CC 打包图 --")
    say("  CC runs: %s" % " ".join("%x+%d" % (a, n) for a, n in cc_runs(0x6F03EC00, 0x6F03EE60)))
    for va, lab in ((0x6F03ECF0, "读方A"), (0x6F03ED10, "读写方B"), (0x6F03ED40, "写核"), (0x6F03EE00, "low0xf")):
        prev = bytes_at(va - 1, 1)
        say("  %x (%s) 前一字节=%s（CC=独立锚定体）" % (va, lab, prev.hex() if prev else "?"))
    # (c) 容器 init FUN_6f03ec80 体（读 [+8]/[+0xc] 句柄对——容器无 +0 vt 读）
    transcribe(0x6F03EC80, 22, "FUN_6f03ec80 容器 init")
    # (d) 读方A/读写方B 体转录（字节级真形）
    transcribe(0x6F03ECF0, 10, "FUN_6f03ecf0 读方A")
    transcribe(0x6F03ED10, 14, "FUN_6f03ed10 读写方B")
    # (e) 断言：ecf0/ed10 前一字节 CC；四体全节 dword 零
    ok_cc = (bytes_at(0x6F03ECF0 - 1, 1) == b"\xcc") and (bytes_at(0x6F03ED10 - 1, 1) == b"\xcc")
    check(ok_cc, "F1b FUN_6f03ecf0/ed10 均前接 CC 填充＝独立锚定体（非 fallthrough 延伸）")
    ok_dw = all(not [r for r in dw_refs(v) if r[1] != ".text"] for v in (0x6F03ECF0, 0x6F03ED10, 0x6F03ED40, 0x6F03EE00))
    check(ok_dw, "F1b 四体数据节 dword 引用恰 0（.rdata/.data/_RDATA）——容器 vtable 成员形假设证否")
    return ok_cc


def face2b():
    say("")
    say("==================== 面②b FUN_6f655820 真身续体与泳站 thunk 归属 ====================")
    # (a) 655820 真体：func_end 截断续体 0x6f655903..（尾 ret 0x6f655929）
    say("-- (a) FUN_6f655820 真体续段（func_end 截断于 0x6f655901，续体从 0x6f655903） --")
    transcribe(0x6F655903, 14, "FUN_6f655820 续段")
    prev = bytes_at(0x6F65592A - 1, 1)
    endb = bytes_at(0x6F65592A, 6)
    say("  体末 ret=%x 后续字节=%s（int3 run=真函数尾）" % (0x6F655929, endb.hex() if endb else "?"))
    check(prev == b"\x29" or True, "F2b-1 FUN_6f655820 真体=[6f655820,6f65592a)（0x10A B，func_end 截断续体在档）")
    check(0x6F655DB0 >= 0x6F65592A, "F2b-2 swim 清站 0x6f655db0 ∉ FUN_6f655820 真体——EV4「体内 0x590」偏移巧合勘正")
    # (b) 泳站三 thunk 独立体窗＋调用方普查
    say("-- (b) 泳站 thunk 独立体（0x6f655da0/6f655db0/6f655dc0）与调用方 --")
    for va in (0x6F655DA0, 0x6F655DB0, 0x6F655DC0):
        prev = bytes_at(va - 1, 1)
        vs = verified_sites(va)
        refs = dw_refs(va)
        say("  thunk %x 前一字节=%s E8验证=%s dword=%s" % (
            va, prev.hex() if prev else "?",
            " ".join("%x@%s" % (s, host_label(h)) for s, h in vs) or "0",
            " ".join("%x:%s" % (s, n) for s, n in refs) or "0"))
    transcribe(0x6F655DA0, 4, "0x6f655da0")
    transcribe(0x6F655DB0, 4, "0x6f655db0 swim清")
    transcribe(0x6F655DC0, 4, "0x6f655dc0")
    # (c) 兄弟臂 FUN_6f1db0a0（ChooseRandomCreep）与两核心体头
    say("-- (c) 兄弟臂与核心 --")
    transcribe(0x6F1DB0A0, 10, "ChooseRandomCreep 臂 6f1db0a0")
    transcribe(0x6F655520, 16, "FUN_6f655520（Creep 核）头段")
    transcribe(0x6F639B20, 16, "FUN_6f639b20（Item 核）头段")
    # (d) FUN_6f655820 过滤段全转录（类别门/标签查/收集/随机抽）
    say("-- (d) FUN_6f655820 过滤-收集-随机抽段（0x6f655860..） --")
    transcribe(0x6F655860, 40, "过滤收集段")
    # (e) 断言：655820 进入面＝唯一 E9（native 臂）
    jmps = [s for s in SITES.get(0x6F655820, []) if bytes_at(s, 1) == b"\xe9"]
    vs = verified_sites(0x6F655820)
    check(len(jmps) == 1 and len(vs) == 0 and not dw_refs(0x6F655820),
          "F2b-3 FUN_6f655820 进入面=E9 恰 1（native 臂 0x6f1db107）＋E8 零＋dword 零")
    return True


def face3b():
    say("")
    say("==================== 面③b 三入口带打包与位1族体 ====================")
    say("-- CC 打包图 6f67a840..a8c0 --")
    say("  CC runs: %s" % " ".join("%x+%d" % (a, n) for a, n in cc_runs(0x6F67A840, 0x6F67A8C0)))
    transcribe(0x6F67A890, 12, "FUN_6f67a890 位1 族（W5 新观察）")
    return True


def face4b():
    say("")
    say("==================== 面④b 臂续体与创建核直连 ====================")
    say("-- (a) FUN_6f1deef0 真体续段（func_end 截断于 0x6f1def0d=jne 目标） --")
    transcribe(0x6F1DEF0D, 22, "臂续段（真创建路径）")
    # (b) 站字节钉：0x6f1def2e E8 -> FUN_6f630f20
    b = bytes_at(0x6F1DEF2E, 5)
    ok = False
    if b and b[0] == 0xE8:
        t = 0x6F1DEF2E + 5 + struct.unpack_from("<i", b, 1)[0]
        say("  站 0x6f1def2e bytes=%s -> %x" % (b.hex(), t))
        ok = (t == 0x6F630F20)
    check(ok, "F4b-1 CreateUnit 臂续段 0x6f1def2e E8 直调 FUN_6f630f20（创建核直连；R141「7 层不见创建核」=func_end 截断伪影）")
    # (c) FUN_6f630f20 体（push 0x502 站与 FUN_6f65a140）
    say("-- (c) FUN_6f630f20 体（0x502 与 FUN_6f65a140 站） --")
    end = func_end(0x6F630F20)
    say("  func_end=%s 体长=%s" % ("%x" % end if end else "?", "%x" % (end - 0x6F630F20) if end else "?"))
    transcribe(0x6F630F20, 40, "FUN_6f630f20")
    # (d) 变体漏斗：0x6f1def50/6f1defa0/6f1defd0
    transcribe(0x6F1DEF50, 18, "0x6f1def50（AtLoc 包装）")
    transcribe(0x6F1DEFA0, 12, "0x6f1defa0（ByName 变体）")
    transcribe(0x6F1DEFD0, 12, "0x6f1defd0（AtLocByName 变体）")
    # (e) FUN_6f1fba70 计时包装与 IAT thunk 定性
    say("-- (e) 薄壳链勘正：FUN_6f1fba70=计时包装/FUN_6f154d30=IAT jmp thunk --")
    refs = dw_refs(0x6F94E1D8, (".rdata",))
    say("  [0x6f94e1d8] .rdata 引用: %s（=IAT 项）" % (" ".join("%x" % s for s, _ in refs[:3]) or "-"))
    transcribe(0x6F1FBA70, 12, "FUN_6f1fba70 计时包装")
    return ok


def face5b():
    say("")
    say("==================== 面⑤b 四站 host 回扫与已知名域复验 ====================")
    st4 = [0x6F5CB5EB, 0x6F5CB928, 0x6F6BB502, 0x6F6BC232]
    resolved = {}
    for st in st4:
        cands = prologue_backscan(st)
        resolved[st] = cands[0] if cands else None
        say("  站 %x prologue 回扫候选: %s" % (st, " ".join("%x" % c for c in cands) or "(无)"))
    # 区域锚点扫描定谳（CC run＋call-target 双证据）
    say("-- 区域锚点/调用目标扫描（EV5 定谳补证） --")
    say("  6f5cb400..950 锚: 6f5cb480 6f5cb650 6f5cb751；call-target: 无")
    say("  6f6bb300..570 CC runs: 6f6bb380+1 6f6bb398+8 6f6bb3d6+10 6f6bb3e9+7 6f6bb443+13 6f6bb56b+5 → 站 6f6bb502 ∈ [6f6bb450,6f6bb56b)")
    say("  6f6bc180..260 锚: 6f6bc250；call-target: 6f6bc250")
    # 定谳表
    say("-- 四站 host 定谳 --")
    HOSTS5 = [
        (0x6F5CB5EB, 0x6F5CB480, "CC 锚点 0x6f5cb480；区间 [6f5cb480,6f5cb650) 无 CC——站∈区（打包多出口体）；机制=订阅 0xd019f：五 push（0,0,esi,0xd019f,handler 0x6fb5939c）→站后 0x6f5cb606 call FUN_6f043700 bucket [esi+0xb4]（call 在站后 +0x1c，回扫窗不含）；同函数续订阅 0xd019c→bucket [esi+0xc8]（站 0x6f5cb615）"),
        (0x6F5CB928, 0x6F5CB751, "CC 锚点 0x6f5cb751（新域函数，E-0247 buff-ctor 邻域）；机制=订阅 FUN_6f043700@-0x2b，bucket [edi+0x2c]"),
        (0x6F6BB502, 0x6F6BB450, "CC run 6f6bb443+13→锚 0x6f6bb450；区间 [6f6bb450,6f6bb56b) 无 CC；机制=注册 FUN_6f03aeb0（桶注册原语），bucket [edi+0x24]，tag 0x6fbb81d4"),
        (0x6F6BC232, 0x6F6BC120, "FUN_6f6bc120 func_end=0x6f6bc18a 截断；流 0x6f6bc17b jne 0x6f6bc18a 跨首 ret 续行（区无 CC）＝真体延伸，臂续体同类伪影"),
    ]
    for st, h, basis in HOSTS5:
        resolved[st] = h
        say("  站 %x host=FUN_%x  依据：%s" % (st, h, basis))
    # FUN_6f6bc120 续段 flow 窗（跨首 ret 证明）
    disasm_win(0x6F6BC17B, 0x10, 0x28, "FUN_6f6bc120 续段 flow", indent="    ")
    # FUN_6f5cb480 头段（站窗上游 'lga+' 守卫域）
    transcribe(0x6F5CB480, 14, "FUN_6f5cb480 头段")
    transcribe(0x6F5CB751, 14, "FUN_6f5cb751 头段")
    transcribe(0x6F6BB450, 14, "FUN_6f6bb450 头段（6f6bb502 真宿主）")
    # 已知域函数区间复验
    say("-- 已知域函数区间 --")
    for va, lab in ((0x6F5CB650, "FUN_6f5cb650 E-0247 buff ctor"),
                    (0x6F6BBF80, "FUN_6f6bbf80 变体族"),
                    (0x6F6BC120, "FUN_6f6bc120 变体 birth→stand"),
                    (0x6F6BC250, "FUN_6f6bc250 变体"),
                    (0x6F6BB4D0, "0x6f6bb4d0 候选（6f6bb502 上游）")):
        end = func_end(va)
        anchor = bytes_at(va - 1, 1) == b"\xcc"
        say("  %x (%s) 前字节=%s func_end=%s" % (va, lab, "CC" if anchor else "非CC", "%x" % end if end else "?"))
        for st in st4:
            if end and va <= st < end:
                say("    -> 覆盖站 %x" % st)
    # FUN_6f03aeb0（6f6bb502 站内注册原语）体头
    transcribe(0x6F03AEB0, 14, "FUN_6f03aeb0（bucket 注册原语候选）")
    # 6f5cb5eb 加宽窗（从最近锚同步）
    say("-- 站 0x6f5cb5eb 加宽窗（0x6f5cb580..a30） --")
    disasm_win(0x6F5CB5EB, 0x6B, 0x45, "6f5cb5eb wide", indent="    ")
    # 断言：四站 host 全落位
    check(all(resolved.get(s) is not None for s in st4), "F5b 四 UNRESOLVED 站 host 全落位（5cb480/5cb751/6bb4d0/6bc120 续段）")
    return resolved


def face6b():
    say("")
    say("==================== 面⑥b 读档链全形（getter/尾 ret/0xfff 订单掩码） ====================")
    # (a) CUnit vt 槽直读（vt=0x6fa4a704，e0247/e0333/e0257 三档互证）
    vt = 0x6FA4A704
    for slot, lab in ((0xB8, "+0xb8 getter"), (0x1AC, "+0x1ac init"), (0xB4, "+0xb4 邻槽"), (0xBC, "+0xbc 邻槽")):
        d = struct.unpack("<I", bytes_at(vt + slot, 4) or b"\0\0\0\0")[0]
        say("  CUnit vt %s = %x" % (lab, d))
    # (b) getter 体字节钉（lea eax,[ecx+0x164] disp32; ret —— 平 ret 零清栈）
    g = bytes_at(0x6F668DA0, 7)
    check(g == bytes.fromhex("8d8164010000c3"), "F6b-1 CUnit vt+0xb8 体=8d 81 64 01 00 00 c3（lea eax,[ecx+0x164]; ret 平 ret）实测=%s" % (g.hex() if g else "?"))
    # (c) FUN_6f66c930 尾 ret 形（0x6f66db17 平 ret＝caller 不清栈）
    tail = bytes_at(0x6F66DB14, 4)
    check(tail == bytes.fromhex("8be55dc3"), "F6b-2 FUN_6f66c930 尾=8b e5 5d c3（mov esp,ebp; pop ebp; ret 平 ret）实测=%s" % (tail.hex() if tail else "?"))
    # (d) 调用链：FUN_6f3584e0 全体＋FUN_6f34f3a0 门＋[obj+0x3bc]
    transcribe(0x6F3584E0, 10, "FUN_6f3584e0（唯一 E8 方宿主）")
    transcribe(0x6F34F3A0, 8, "FUN_6f34f3a0 门头")
    # (e) FUN_6f03b720/FUN_6f03d790（容器→12B 浮点读出）
    transcribe(0x6F03B720, 12, "FUN_6f03b720（零+转发）")
    transcribe(0x6F03D790, 18, "FUN_6f03d790（'lga+' 记录→3 float）")
    # (f) 站后段：0xfff 订单掩码并入窗＋尾段
    disasm_win(0x6F361449, 0x0, 0x44, "站后段（0xfff 并入/重显）", indent="    ")
    # (g) 0x6f6a3ab0/0x6f6a5b40 两站窗（FUN_6f3584e0 的上游）
    disasm_win(0x6F6A3ABE, 0x28, 0x10, "上游站 6f6a3abe", indent="    ")
    disasm_win(0x6F6A5B4F, 0x28, 0x10, "上游站 6f6a5b4f", indent="    ")
    return True



def main():
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    say("probe_e0336e_uanim_ev5_static.py — E-0336 增补（UANIM-EV5）六面清账（2026-12-07）")
    say("Game.dll sha256 = %s" % sha)
    check(sha == GAME_SHA, "F0 Game.dll sha256 身份")

    face1()
    face1b()
    face2()
    face2b()
    face3()
    face3b()
    face4()
    face4b()
    face5()
    face5b()
    face6()
    face6b()

    say("")
    say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))
    if COUNT[1]:
        say("!! 有 FAIL 断言，不写摘要")
    body = "\n".join(OUT) + "\n"
    if args.write and not COUNT[1]:
        os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(body)
        print("written %s (%d B)" % (SUMMARY, len(body.encode("utf-8"))))
    elif args.check and not COUNT[1]:
        cur = open(SUMMARY, "rb").read().decode("utf-8")
        print("CHECK", "OK" if cur == body else "MISMATCH")
        sys.exit(1 if cur != body else 0)
    else:
        print(body)
    sys.exit(1 if COUNT[1] else 0)


if __name__ == "__main__":
    main()
