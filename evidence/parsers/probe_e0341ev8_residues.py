# -*- coding: utf-8 -*-
"""MENU-EV28（E-0341 增补 EV8）探针：EV7 新沿留 (a)-(h) 八件续取证。

零桥 capstone + PE 直读 + 在档 raw 消费（ev27-b/ev28-a/ev28-b/ev28-c 系）。
运行：python -I evidence/parsers/probe_e0341ev8_residues.py --write|--check
摘要：evidence/summaries/e0341ev8-residues.txt（--write/--check 双跑逐字节同哈希）。
"""
import hashlib
import importlib.util
import io
import json
import os
import re
import struct
import sys

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", newline="\n")

_spec = importlib.util.spec_from_file_location(
    "cells", os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py"))
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)
import capstone

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev8-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

RAWS = {
    "ev27a": "out-20261212154514-ev27-a-residues-jsmk.json",
    "ev27b": "out-20261212155131-ev27-b-followups-pm84.json",
    "a": "out-20261212164349-ev28-a-n8mo.json",
    "b": "out-20261212164638-ev28-b-k0xz.json",
    "c": "out-20261212165145-ev28-c-i251.json",
}

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit("[{}] {}{}".format("PASS" if cond else "FAIL", name, ("  " + detail) if detail else ""))


def hexs(b):
    return " ".join("%02x" % c for c in b)


def rb(va, n):
    o = img.va2off(va)
    return img.data[o:o + n]


def raw_nr(key):
    d = json.load(open(os.path.join("evidence", "raw", RAWS[key]), encoding="utf-8"))
    out = []
    for r in d["results"]:
        sc = r.get("result", {}).get("structuredContent", {})
        out.append((r.get("call", {}), sc))
    return out


def bodies_from(sc_list):
    for call, sc in sc_list:
        if call.get("tool") == "batch_decompile":
            for it in sc.get("normalized_result", {}).get("items", []):
                yield it["address"], it.get("pseudocode") or ""


def callers_from(sc_list, proc):
    for call, sc in sc_list:
        if call.get("tool") == "procedure_callers" and call.get("args", {}).get("procedure") == proc:
            return sc.get("normalized_result")
    return None


def info_from(sc_list, proc):
    for call, sc in sc_list:
        if call.get("tool") == "procedure_info" and call.get("args", {}).get("procedure") == proc:
            return sc.get("normalized_result")
    return None


def rcp_from(sc_list, addr):
    for call, sc in sc_list:
        if call.get("tool") == "resolve_containing_procedure" and call.get("args", {}).get("address") == addr:
            return sc.get("normalized_result")
    return None


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

SC_A = raw_nr("a")
SC_B = raw_nr("b")
SC_C = raw_nr("c")
SC_27B = raw_nr("ev27b")
BODIES = {}
for src in (SC_A, SC_B, SC_C, SC_27B):
    for addr, text in bodies_from(src):
        BODIES.setdefault(addr, text)


def next_anchor(va):
    """va 所在函数体界＝[前锚, 后锚)；返回后锚（>=va 的最小锚）。"""
    import bisect
    offs = sorted(img.anchors)
    o = img.va2off(va)
    i = bisect.bisect_right(offs, o)
    return img.off2va(offs[i]) if i < len(offs) else img.tva + img.tn


def disasm_win(va, n):
    out = []
    o = img.va2off(va)
    code = img.data[o:o + n]
    for ins in md.disasm(code, va):
        out.append(ins)
    return out


def disasm_func(va):
    end = next_anchor(va)
    return disasm_win(va, end - va)


def ins_text(ins):
    return "%s %s" % (ins.mnemonic, ins.op_str)


def call_targets_in(ins_list):
    tg = []
    for ins in ins_list:
        if ins.mnemonic == "call" and ins.op_str.startswith("0x"):
            tg.append(int(ins.op_str, 16))
    return tg

def e8_sites_global(target):
    d = img.data
    out = []
    pos = img.traw
    end = img.traw + img.tn - 5
    while True:
        pos = d.find(b"\xe8", pos, end)
        if pos < 0:
            break
        va = img.tva + (pos - img.traw)
        rel = struct.unpack_from("<i", rb(va + 1, 4), 0)[0]
        if va + 5 + rel == target:
            out.append(va)
        pos += 1
    return out


def func_call_sites(fn, target):
    """函数体界内字节级 E8 扫描（线性 disasm 会脱轨，字节级回退）；返回站列表。"""
    end = next_anchor(fn)
    d = img.data
    out = []
    o0 = img.va2off(fn)
    o1 = img.va2off(end) if end else o0 + 0x800
    pos = o0
    while True:
        pos = d.find(b"\xe8", pos, o1 - 5)
        if pos < 0:
            break
        va = img.off2va(pos)
        rel = struct.unpack_from("<i", d, pos + 1)[0]
        if va + 5 + rel == target:
            out.append(va)
        pos += 1
    return out


def pushed(ins_list, n):
    for i in ins_list:
        if i.mnemonic == "push":
            try:
                if int(i.op_str, 0) == n:
                    return True
            except ValueError:
                pass
    return False


def thunk_ordinal(va):
    b = rb(va, 6)
    if b[:2] == b"\xff\x25":
        disp = struct.unpack_from("<I", b, 2)[0]
        return img.iat.get(disp)
    return None


def container_of(va):
    import bisect
    offs = sorted(img.anchors)
    o = img.va2off(va)
    i = bisect.bisect_right(offs, o) - 1
    return img.off2va(offs[i]) if i >= 0 else None


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

SC_A = raw_nr("a")
SC_B = raw_nr("b")
SC_C = raw_nr("c")
SC_27A = raw_nr("ev27a")
SC_27B = raw_nr("ev27b")
BODIES = {}
for src in (SC_A, SC_B, SC_C, SC_27A, SC_27B):
    for addr, text in bodies_from(src):
        BODIES.setdefault(addr, text)


def next_anchor(va):
    import bisect
    offs = sorted(img.anchors)
    o = img.va2off(va)
    i = bisect.bisect_right(offs, o)
    return img.off2va(offs[i]) if i < len(offs) else img.tva + img.tn


def disasm_win(va, n):
    o = img.va2off(va)
    return list(md.disasm(img.data[o:o + n], va))


def disasm_func(va):
    end = next_anchor(va)
    return disasm_win(va, end - va)


def ins_text(ins):
    return "%s %s" % (ins.mnemonic, ins.op_str)


def call_targets_in(ins_list):
    tg = []
    for ins in ins_list:
        if ins.mnemonic == "call" and ins.op_str.startswith("0x"):
            tg.append(int(ins.op_str, 16))
    return tg


def imm32_census(target):
    d = img.data
    pat = struct.pack("<I", target)
    out = []
    pos = img.traw
    end = img.traw + img.tn - 4
    while True:
        pos = d.find(pat, pos, end)
        if pos < 0:
            break
        va = img.tva + (pos - img.traw)
        best = None
        for back in range(7, 0, -1):
            st = pos - back
            if st < img.traw:
                continue
            try:
                ins = next(md.disasm(d[st:st + 16], img.tva + (st - img.traw)))
            except StopIteration:
                continue
            if ins.address + ins.size == va + 4 and hex(target) in ins.op_str:
                best = ins
                break
        if best is not None and best.mnemonic in ("mov", "push", "cmp", "lea"):
            out.append((best.address, ins_text(best)))
        pos += 1
    return out


# ============ §0 身份与 raw subject ============
emit("== MENU-EV28（E-0341 增补 EV8）探针：EV7 沿留 (a)-(h) 八件 ==")
emit("game sha256 = %s" % img.sha256[:16] + "…")
check("S0.game-sha", img.sha256 == GAME_DLL_SHA256, "Game.dll digest 钉")
for k in sorted(RAWS):
    ok = True
    n_checked = 0
    for call, sc in raw_nr(k):
        if not isinstance(sc, dict) or "subject" not in sc:
            continue
        n_checked += 1
        if sc.get("subject", {}).get("digest", {}).get("sha256") != GAME_DLL_SHA256:
            ok = False
    check("S0.raw-subject-" + k, ok and n_checked > 0,
          "%s %d 个 structuredContent subject sha256 钉" % (RAWS[k], n_checked))
emit()

# ============ §1 (a) 分派壳族全谱 ============
emit("== §1 (a) 分派壳族（acquire 6f84f9f0 + deliver 6f850ab0 双普查）==")
SHELL_ACQ = e8_sites_global(0x6f84f9f0)
SHELL_DLV = e8_sites_global(0x6f850ab0)
acq_ctrs = sorted({container_of(v) for v in SHELL_ACQ})
dlv_ctrs = sorted({container_of(v) for v in SHELL_DLV})
check("S1.shell-band", set(dlv_ctrs) == set(acq_ctrs) - {0x6f83f8e0},
      "壳族带 %d 容器（deliver 普查）＝acquire %d 容器 − {0x6f83f8e0 单 acquire 面}；带区间 [0x6f84b9e0, 0x6f84df80]" % (
          len(dlv_ctrs), len(acq_ctrs)))
KNOWN_SHELLS = {0x6f84cee0: (0x17, 0x6f83f090), 0x6f84dea0: (0x22, 0x6f83f350),
                0x6f84df80: (0x23, 0x6f83f380), 0x6f84b9e0: (0xe, 0x6f83ed40),
                0x6f84bac0: (0xf, None), 0x6f84bf20: (0x2b, None)}
for sh in sorted(KNOWN_SHELLS):
    check("S1.shell-in-family-%x" % sh, sh in dlv_ctrs, "壳 %x ∈ 壳族带" % sh)
PACK = {}
for sh in sorted(KNOWN_SHELLS):
    ins = disasm_func(sh)
    tg = [t for t in call_targets_in(ins) if 0x6f830000 <= t < 0x6f840000]
    PACK[sh] = tg[0] if tg else None
check("S1.packer-6f84cee0", PACK[0x6f84cee0] == 0x6f83f090, "壳 6f84cee0 打包器 = 6f83f090")
check("S1.packer-6f84dea0", PACK[0x6f84dea0] == 0x6f83f350, "壳 6f84dea0 打包器 = 6f83f350")
check("S1.packer-6f84df80", PACK[0x6f84df80] == 0x6f83f380, "壳 6f84df80 打包器 = 6f83f380")
check("S1.packer-6f84b9e0", PACK[0x6f84b9e0] == 0x6f83ed40, "壳 6f84b9e0 打包器 = 6f83ed40")
emit("壳族打包器映射（零桥 disasm，%d 壳）：" % len(dlv_ctrs))
for sh in dlv_ctrs:
    ins = disasm_func(sh)
    tg = [t for t in call_targets_in(ins) if 0x6f830000 <= t < 0x6f840000]
    emit("  shell 0x%x -> packer %s" % (sh, hex(tg[0]) if tg else None))
emit("0x6f83f8e0 面：acquire 有站 deliver 零站（非壳族；登记不扩面）")
emit()

# ============ §2 (b) cb2 op 0x0d 链 ============
emit("== §2 (b) op 0x0d 链体级：6f861c30→6f850fb0→6f84dea0(0x22,{u8,bytes}) ==")
b_61c30 = BODIES.get("0x6f861c30", "")
check("S2.61c30-join", ("FUN_6f850fb0" in b_61c30) and ("FUN_6f853e30" in b_61c30),
      "FUN_6f861c30 伪码 ev27-a join：FUN_6f853e30 解析→game id 门→walk 匹配→FUN_6f850fb0(blob,count)")
tg_e30 = [t for t in func_call_sites(0x6f853e30, 0x6f8665d0)]
check("S2.parser-e30-reader", bool(tg_e30), "FUN_6f853e30 读体 = FUN_6f8665d0（162B ev27-a info join）")
tg_ee0 = func_call_sites(0x6f853ee0, 0x6f8665e0)
check("S2.parser-ee0-reader", bool(tg_ee0), "FUN_6f853ee0 读体 = FUN_6f8665e0（兄弟读体成对）")
dea0_callers_rea = callers_from(SC_A, "0x6f84dea0")
dea0_st = e8_sites_global(0x6f84dea0)
dea0_ctrs = sorted({container_of(v) for v in dea0_st})
check("S2.6f84dea0-dual", dea0_callers_rea == ["0x6f850fb0"] and dea0_ctrs == [0x6f850fb0],
      "REA callers = {6f850fb0} ↔ E8 全 .text %d 站容器 = {6f850fb0} 双通道闭" % len(dea0_st))
ins_fb0 = disasm_func(0x6f850fb0)
has_22 = pushed(ins_fb0, 0x22)
check("S2.6a22-pin", has_22 and 0x6f84dea0 in call_targets_in(ins_fb0),
      "FUN_6f850fb0：push 0x22 + E8→6f84dea0（载荷 &{u8 count, bytes[count]}＝伪码 local_6c/local_6b[99] 栈邻接）")
emit()

# ============ §3 (c) ACK 归并体＝e0325 未决① 消费 ============
emit("== §3 (c) FUN_6f870250 ACK 归并体＝Router_cb 0x27 臂语境 ==")
info_70250 = info_from(SC_A, "0x6f870250")
rng = [(r["start"], r["end"]) for r in info_70250["body"]["ranges"]]
check("S3.70250-extent", rng == [("0x6f870250", "0x6f8702b9"), ("0x6f8702c0", "0x6f870316"),
                                 ("0x6f870320", "0x6f87082c"), ("0x6f870830", "0x6f870865")],
      "extent 4 段 [0x6f870250,0x6f870865) ev28-a info raw join")
st_70250 = e8_sites_global(0x6f870250)
rea_70250 = sorted(int(x, 16) for x in (callers_from(SC_A, "0x6f870250") or []))
rcp_map = sorted({int(rcp_from(SC_A, hex(v))["procedure"]["address"], 16) for v in st_70250})
check("S3.70250-dual", rea_70250 == [0x6f873f70, 0x6f8742b0] and rcp_map == [0x6f873f70, 0x6f8742b0],
      "REA callers {6f873f70,6f8742b0} ↔ E8 %d 站 RCP 归容器同集双通道闭（站 %s；体非连续 chunk 域＝锚点容器法不适用，RCP 为准）" % (
          len(st_70250), ",".join(hex(v) for v in st_70250)))
rcp_41197 = rcp_from(SC_A, "0x6f874197")
rcp_436d = rcp_from(SC_A, "0x6f87436d")
rcp_437b = rcp_from(SC_A, "0x6f87437b")
check("S3.rcp-stations",
      rcp_41197["procedure"]["address"] == "0x6f873f70" and
      rcp_436d["procedure"]["address"] == "0x6f8742b0" and
      rcp_437b["procedure"]["address"] == "0x6f8742b0",
      "RCP：0x6f874197∈FUN_6f873f70（Router_cb 0x27 臂＝e0325 L157 join）·0x6f87436d/37b∈FUN_6f8742b0（离开清扫臂）")
def span_call_sites(lo, hi, target):
    d = img.data
    out = []
    pos = img.va2off(lo)
    o1 = img.va2off(hi)
    while True:
        pos = d.find(b"\xe8", pos, o1 - 5)
        if pos < 0:
            break
        va = img.off2va(pos)
        rel = struct.unpack_from("<i", d, pos + 1)[0]
        if va + 5 + rel == target:
            out.append(va)
        pos += 1
    return out
check("S3.3f70-parse", bool(span_call_sites(0x6f873f70, 0x6f8742b0, 0x6f866610)) and
      bool(span_call_sites(0x6f873f70, 0x6f8742b0, 0x6f870250)),
      "FUN_6f873f70 全 span 字节级：解析族 FUN_6f866610（count∈[2,0x61] 门）+ 头插即队头触发 FUN_6f870250（体级 ev28-b join；体非连续＝span 扫描）")
rea_42b0 = sorted(int(x, 16) for x in (callers_from(SC_B, "0x6f8742b0") or []))
check("S3.42b0-callers", rea_42b0 == [0x6f86ec40, 0x6f86f220, 0x6f875510],
      "FUN_6f8742b0 callers = 下载调度族 {6f86ec40,6f86f220} + 观察者退场尾体 6f875510（EV7 事实㊳ 6f85e620 尾调 join）")
ok_ef80 = any(func_call_sites(int(s0, 16), 0x6f86ef80) for s0, _ in rng)
check("S3.70250-6f86ef80", ok_ef80, "归并尾调 FUN_6f86ef80（2000ms 定时，e0325 L157 join）站级钉")
e8b = rb(0x6f8707cc, 5)
tgt = 0x6f8707cc + 5 + struct.unpack_from("<i", e8b, 1)[0]
check("S3.b760-station", e8b[0] == 0xE8 and tgt == 0x6f86b760,
      "E8→FUN_6f86b760 @0x6f8707cc（EV7 事实㊱ join；合并帧发送字节钉 %s）" % e8b.hex())
emit()

# ============ §4 (d)(e) 下载记录构造体＋[client+0x288] 链原语 ============
emit("== §4 (d)(e) FUN_6f85de40 ctor + FUN_6f85d7b0 链原语 ==")
info_de40 = info_from(SC_A, "0x6f85de40")
check("S4.de40-extent", info_de40["body"]["ranges"] == [{"start": "0x6f85de40", "end": "0x6f85de9e"}],
      "extent 95B ev28-a info join")
tag = rb(0x6fbb7328, 30)
check("S4.tag-bytes", tag.startswith(b".?AUFileInfo@NetClient@Net@@"),
      "0x6fbb7328 = RTTI 类型描述符名 .?AUFileInfo@NetClient@Net@@（Ordinal_401 池标签＝RTTI 实名；PE 直读）")
e8_401 = rb(0x6f85de5e, 5)
tgt401 = 0x6f85de5e + 5 + struct.unpack_from("<i", e8_401, 1)[0]
check("S4.de40-ord401", e8_401[0] == 0xE8 and tgt401 == 0x6f120628 and "#401" in (thunk_ordinal(tgt401) or ""),
      "ctor alloc call = Ordinal_401 thunk 0x6f120628（%s）；size := arg2+0x24c（add eax,0x24c @0x6f85de58 字节钉）" %
      thunk_ordinal(tgt401))
for fn, nm, pat in ((0x6f85b8f0, "vt slot19", b"\x8d\x8b\x80\x02\x00\x00"),
                    (0x6f85f970, "cb2 0x3d", b"\x8d\x8e\x80\x02\x00\x00")):
    win = rb(fn, 0x800)
    st = [i for i in disasm_func(fn) if i.mnemonic == "call" and i.op_str == "0x6f85de40"]
    check("S4.de40-callsite-%x" % fn, bool(st) and pat in win,
          "%s 调用站 %s＋lea ecx,[reg+0x280] 字节钉（box=this+0x280；0x24c 尺寸常量在 ctor 体 add eax,0x24c @0x6f85de58）" % (
              nm, [hex(i.address) for i in st]))
d7b0_rea = callers_from(SC_C, "0x6f85d7b0")
d7b0_st = e8_sites_global(0x6f85d7b0)
d7b0_ctrs = sorted({container_of(v) for v in d7b0_st})
check("S4.d7b0-dual", d7b0_rea == ["0x6f85de40"] and d7b0_ctrs == [0x6f85de40],
      "链原语 FUN_6f85d7b0 REA callers {6f85de40} ↔ E8 %d 站容器同集双通道闭（入链唯一入路=ctor 内尾）" % len(d7b0_st))
ins_bb90 = disasm_func(0x6f85bb90)
bb90_has_tag = any(struct.pack("<I", 0x6fbb7328) in i.bytes for i in ins_bb90)
check("S4.bb90-tag", bb90_has_tag,
      "FUN_6f85bb90（walk 逐节点处理器）＝析构：Ordinal_403(0x6fbb7328 RTTI 名) imm32 钉＋哨兵 unlink")
info_bc30 = info_from(SC_A, "0x6f85bc30")
check("S4.bc30-extent", info_bc30["body"]["ranges"] == [{"start": "0x6f85bc30", "end": "0x6f85bc75"}],
      "FUN_6f85bc30 extent 70B ev28-a info join")
check("S4.bc30-walk", bool(func_call_sites(0x6f85bc30, 0x6f85bb90)),
      "walk 体 E8→FUN_6f85bb90（[this+0x288] 起点负值终结 walk；raw 已转录 mov eax,[edi+0x288] @0x6f85bc3b）")
kw = {}
for addr, val in ((0x6f85babe, 1), (0x6f85fad1, 0)):
    b = rb(addr, 10)
    kw[addr] = (b[0:1] == b"\xc7" and b[2:6] == struct.pack("<I", 0x240) and b[6:10] == struct.pack("<I", val))
check("S4.kind-writes", kw[0x6f85babe] and kw[0x6f85fad1],
      "kind 写站复钉：0x6f85babe c7 disp 0x240 := 1（vt slot19 本机持有）·0x6f85fad1 := 0（cb2 0x3d MAPCHECK 初始）〔EV7 事实㊵ join〕")
emit()

# ============ §5 (f) op 0x0e sockaddr(16B) 语义＝读方 FUN_6f853ee0 转录 ============
emit("== §5 (f) FUN_6f853ee0 162B 全转录＋caller 站窗口 ==")
ins_ee0_full = disasm_func(0x6f853ee0)
for i in ins_ee0_full:
    emit("  %x: %-24s %s" % (i.address, i.mnemonic, i.op_str))
has_vt = any(struct.pack("<I", 0x6f95211c) in i.bytes for i in ins_ee0_full)
ind = [i for i in ins_ee0_full if i.mnemonic == "call" and not i.op_str.startswith("0x")]
check("S5.vtable-pin", has_vt and bool(ind),
      "栈帧流对象 vtable 0x6f95211c imm 钉＋间接调用 %d 站（拷出面）转录" % len(ind))
emit("间接调用站：%s" % " ; ".join("%x:%s" % (i.address, ins_text(i)) for i in ind))
st_ee0 = e8_sites_global(0x6f853ee0)
st_ee0_ctrs = sorted({container_of(v) for v in st_ee0})
check("S5.ee0-callers", st_ee0_ctrs == [0x6f861ce0],
      "FUN_6f853ee0 E8 全 .text %d 站容器 = {FUN_6f861ce0}（唯一读方）" % len(st_ee0))
ins_61ce0 = disasm_func(0x6f861ce0)
call_ee0 = [i for i in ins_61ce0 if i.mnemonic == "call" and i.op_str == "0x6f853ee0"]
pre = [i for i in ins_61ce0 if call_ee0 and i.address < call_ee0[0].address][-6:]
pre_txt = " ; ".join("%x:%s" % (i.address, ins_text(i)) for i in pre)
emit("FUN_6f861ce0 调用站前窗：%s" % pre_txt)
b_61000 = BODIES.get("0x6f851000", "")
ins_61000 = disasm_func(0x6f851000)
check("S5.61000-0x23", "FUN_6f84df80" in b_61000 and pushed(ins_61000, 0x23) and
      bool(func_call_sites(0x6f851000, 0x6f84df80)),
      "FUN_6f851000：push 0x23 + E8→6f84df80（pid 清单<2 支＝事件 0x23 抬升）")
emit()

# ============ §6 (g) cb1 名表域＝13 case 全表＋零直调＋中继骨 ============
emit("== §6 (g) cb1 分派器 FUN_6f85e440 名表域 ==")
b_e440 = BODIES.get("0x6f85e440", "")
pairs = re.findall(r"case (0x[0-9a-f]+|\d+):\s*uVar1 = (FUN_[0-9a-f]+)", b_e440)
amap = {}
for c, f in pairs:
    amap[int(c, 0)] = int(f.replace("FUN_", ""), 16)
EXP = {1: 0x6f85f730, 7: 0x6f85f570, 0x15: 0x6f85ed10, 0x16: 0x6f85ebd0,
       0x34: 0x6f85f2d0, 0x35: 0x6f85f420, 0x36: 0x6f85f4d0, 0x37: 0x6f85efb0,
       0x38: 0x6f85f690, 0x39: 0x6f85f2f0, 0x43: 0x6f85e700, 0x44: 0x6f85ea30,
       0x45: 0x6f85eaf0}
check("S6.case-table", amap == EXP and len(pairs) == 13,
      "cb1 13 case 全表 ev27-b raw join（伪码正则机械对拍）")
e8_e440 = e8_sites_global(0x6f85e440)
rea_e440 = callers_from(SC_A, "0x6f85e440")
check("S6.e440-nodirect", e8_e440 == [] and rea_e440 == [],
      "零直调双通道闭：E8 全 .text 0 站 ↔ REA callers 空＝跳表/函数指针入路（ev4 Client_cb1 跳表 0x6f85e594 join）")
imm_e440 = imm32_census(0x6f85e440)
emit("FUN_6f85e440 imm32 站（函数指针面，%d 站）：" % len(imm_e440))
for a, t in imm_e440:
    emit("  0x%x: %s (container 0x%x)" % (a, t, container_of(a)))
for fn, op in ((0x6f856d30, 0x46), (0x6f854a30, 0x36), (0x6f854f70, 0x2c)):
    ins = disasm_win(fn, 0x200)
    hasbf = bool(func_call_sites(fn, 0x6f04ecb0))
    check("S6.relay-%x" % fn, pushed(ins, 0xf7) and pushed(ins, op) and hasbf,
          "中继骨：push 0xf7 + push 0x%x + 长度回填 FUN_6f04ecb0（H→C 0x%x wrap 发送壳）" % (op, op))
ins_49c0 = disasm_func(0x6f8649c0)
e8_gtc = rb(0x6f8649c6, 5)
tgt_gtc = 0x6f8649c6 + 5 + struct.unpack_from("<i", e8_gtc, 1)[0]
has16c = any("0x16c" in i.op_str for i in ins_49c0)
check("S6.49c0-deadline", has16c and e8_gtc[0] == 0xE8 and tgt_gtc == 0x6f154d30 and
      thunk_ordinal(tgt_gtc) is not None,
      "FUN_6f8649c0：call GetTickCount thunk 0x6f154d30（%s）+ cmove 1 + [ecx+0x16c] := now+edx 截止戳设定（+0x170 截止族兄弟 EV2③ join）" %
      (thunk_ordinal(tgt_gtc) or "?"))
tag1 = rb(0x6fbb739c, 48)
tag2 = rb(0x6fbb72fc, 48)
b_62340 = BODIES.get("0x6f862340", "")
b_5b610 = BODIES.get("0x6f85b610", "")
check("S6.handoff-tags", tag1.startswith(b".?AUPlayer@HandoffReady@NetClient@Net@@") and
      tag2.startswith(b".?AUHandoffReady@NetClient@Net@@"),
      "HandoffReady RTTI 实名两枚 PE 直读（0x6fbb739c=.?AUPlayer@HandoffReady@NetClient@Net@@＝链条目实名；0x6fbb72fc=.?AUHandoffReady@NetClient@Net@@＝节点实名）")
check("S6.handoff-join", ("_AUPlayer_HandoffReady_NetClien" in b_62340) and ("_AUHandoffReady_NetClient_Net_" in b_5b610),
      "FUN_6f862340（按 pid 尾换位摘除 0x38B 条目）＋FUN_6f85b610（节点释放）伪码 ev28-b join")
emit()

# ============ §7 (h) 事件抬升形 0xe/0xf/0x2b＝provider join/断开状态机 ============
emit("== §7 (h) FUN_6f8501f0＝RaiseEvent(0xe,{u32,u16}) 非 wire 发送（域勘正） ==")
ins_01f0 = disasm_func(0x6f8501f0)
check("S7.01f0-form", pushed(ins_01f0, 0xe) and bool(func_call_sites(0x6f8501f0, 0x6f84b9e0)),
      "FUN_6f8501f0：{u32,u16} 栈打包→push &载荷→push 0xe→E8→6f84b9e0（EV7 事实㊱ join；shell(event_id,payload) 形 raw 钉；打包器 6f83ed40={u32,u16} §1 join）")
ins_72d0 = disasm_func(0x6f8472d0)
st_01f0 = [i for i in ins_72d0 if i.mnemonic == "call" and i.op_str == "0x6f8501f0"]
pre = [i for i in ins_72d0 if st_01f0 and i.address < st_01f0[0].address][-3:]
pre_txt = " ; ".join("%x:%s" % (i.address, ins_text(i)) for i in pre)
check("S7.72d0-case6", bool(st_01f0) and pushed(pre, 0) and pushed(pre, 2),
      "FUN_6f8472d0 case 6（state 清理臂）→ FUN_6f8501f0(2,0) 站窗：%s" % pre_txt)
ins_8250 = disasm_func(0x6f848250)
tg_8250 = call_targets_in(ins_8250)
check("S7.8250-0x29", pushed(ins_8250, 0x29) and 0x6f8501f0 in tg_8250 and 0x6f850220 in tg_8250,
      "FUN_6f848250：reason 0x29 双支（state6→RaiseEvent(0xe,{0x29,0})／state7→FUN_6f850220(0x29)）")
for fn in (0x6f848be0, 0x6f8491f0):
    b = rb(fn, 0x180)
    ok = (bool(span_call_sites(fn, fn + 0x180, 0x6f8501f0)) and struct.pack("<I", 0x7b4) in b
          and struct.pack("<I", 0x7c4) in b and struct.pack("<I", 0x7c5) in b)
    check("S7.join-arm-%x" % fn, ok,
          "join 臂：E8→6f8501f0（失败支 {fail_code,0}）+ sockaddr16 存站 disp 0x7b4（6f8491f0＝movdqu SSE 16B）+ name len 0x7c4 + name 0x7c5")
ins_0220 = disasm_func(0x6f850220)
tg_0220 = call_targets_in(ins_0220)
check("S7.0220-0xf", pushed(ins_0220, 0xf) and 0x6f84bac0 in tg_0220,
      "FUN_6f850220＝RaiseEvent(0xf,&arg) 薄壳（ev28-c raw join）")
ins_03c0 = disasm_func(0x6f8503c0)
tg_03c0 = call_targets_in(ins_03c0)
b_03c0 = BODIES.get("0x6f8503c0", "")
check("S7.03c0-0x2b", pushed(ins_03c0, 0x2b) and 0x6f84bf20 in tg_03c0 and "Ordinal_501" in b_03c0,
      "FUN_6f8503c0＝RaiseEvent(0x2b,{flag,idx,path[260],size}) 薄壳（Ordinal_501 0x104 拷贝 ev28-c join）")
emit("抬升家族＝壳族带 45 容器（§1 普查），kind 字面已知六枚 {0xe·0xf·0x17·0x22·0x23·0x2b}；39 壳 kind 待 caller 面扩查（登记不扩面）")
emit()

# ============ 汇总 ============
emit("== 汇总：%d/%d PASS ==" % (sum(1 for _, ok, _ in CHECKS if ok), len(CHECKS)))
fails = [n for n, ok, _ in CHECKS if not ok]
if fails:
    emit("FAIL 名单: " + ", ".join(fails))

payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
if MODE == "--write":
    with open(SUMMARY_REL, "wb") as f:
        f.write(payload)
    print("wrote", SUMMARY_REL, len(payload), "bytes sha256", hashlib.sha256(payload).hexdigest())
else:
    with open(SUMMARY_REL, "rb") as f:
        old = f.read()
    same = old == payload
    print("check", "SAME" if same else "DIFF", len(payload), "bytes sha256",
          hashlib.sha256(payload).hexdigest())
    if not same:
        sys.exit(1)
