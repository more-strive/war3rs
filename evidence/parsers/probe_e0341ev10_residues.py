# -*- coding: utf-8 -*-
"""MENU-EV30（E-0341 增补 EV10）探针：EV9 新沿留 (a)-(g)+(viii) 续取证。

零桥 capstone + PE 直读 + 在档 raw 消费（ev30-a/ev30-b/ev30-c 本窗新投 + ev29-a join）。
运行：python -I evidence/parsers/probe_e0341ev10_residues.py --write|--check
摘要：evidence/summaries/e0341ev10-residues.txt（--write/--check 双跑逐字节同哈希）。
"""
import hashlib
import importlib.util
import io
import json
import os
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
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev10-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

RAWS = {
    "ev30a": "out-20261212192815-ev30-a-bodies-5my2.json",
    "ev30b": "out-20261212192818-ev30-b-wrappercallers-defp.json",
    "ev30c": "out-20261212193334-ev30-c-kindcallers-bq96.json",
    "ev29a": "out-20261212180708-ev29-a-9cko.json",
}

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit("[{}] {}{}".format("PASS" if cond else "FAIL", name, ("  " + detail) if detail else ""))


def rb(va, n):
    o = img.va2off(va)
    return img.data[o:o + n]


def raw_sc(key):
    d = json.load(open(os.path.join("evidence", "raw", RAWS[key]), encoding="utf-8"))
    return [(r.get("call", {}), r.get("result", {}).get("structuredContent", {}))
            for r in d["results"]]


def body_pseudocode(sc_list, proc):
    for call, sc in sc_list:
        if call.get("tool") == "batch_decompile":
            for it in sc.get("normalized_result", {}).get("items", []):
                if it["address"].lower() == proc.lower():
                    return it.get("pseudocode") or ""
    return None


def callers_list(sc_list, proc):
    for call, sc in sc_list:
        if call.get("tool") == "procedure_callers" and call.get("args", {}).get("procedure") == proc:
            nr = sc.get("normalized_result")
            if isinstance(nr, list):
                return [c.get("address") if isinstance(c, dict) else str(c) for c in nr]
            if isinstance(nr, dict):
                return nr.get("callers", [])
    return None


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

SC_30A = raw_sc("ev30a")
SC_30B = raw_sc("ev30b")
SC_30C = raw_sc("ev30c")
SC_29A = raw_sc("ev29a")

E8 = b"\xe8"
E9 = b"\xe9"


def call_site_census(target):
    """E8 call＋E9 jmp 双码 raw 普查（ev9 先例形：字节位＋rel32 目标匹配即站）。"""
    d = img.data
    raw = []
    pos = img.traw
    end = img.traw + img.tn - 5
    while True:
        hit = -1
        for op in (E8, E9):
            p = d.find(op, pos, end)
            if p >= 0 and (hit < 0 or p < hit):
                hit = p
        if hit < 0:
            break
        pos = hit
        va = img.tva + (pos - img.traw)
        rel = struct.unpack_from("<i", d[pos + 1:pos + 5], 0)[0]
        if va + 5 + rel == target:
            raw.append(va)
        pos += 1
    return raw, [(v, rb(v, 1)[0]) for v in raw]


def disasm_at(file_off, n, va_base):
    """文件偏移窗线性解码。"""
    return list(md.disasm(img.data[file_off:file_off + n], va_base))


def imm32_census(target, whole_file=False):
    """imm32 普查（.text 或全文件；.text 命中回窗反汇编验证）。"""
    d = img.data
    pat = struct.pack("<I", target)
    lo, hi = (0, len(d)) if whole_file else (img.traw, img.traw + img.tn - 4)
    out = []
    pos = lo
    while True:
        pos = d.find(pat, pos, hi - 4)
        if pos < 0:
            break
        va = img.tva + (pos - img.traw)
        if whole_file and not (img.traw <= pos < img.traw + img.tn):
            out.append((None, "imm32", "fileoff:0x%x" % pos))
            pos += 1
            continue
        best = None
        for back in range(1, 8):
            st_fo = pos - back
            if st_fo < img.traw:
                continue
            try:
                ins = next(iter(disasm_at(st_fo, 16, img.tva + (st_fo - img.traw))))
            except StopIteration:
                continue
            if ins.address + ins.size == va + 4 and hex(target) in ins.op_str:
                best = (ins.address, ins.mnemonic, ins.op_str)
                break
        if best:
            out.append(best)
        pos += 1
    return out


def linear_disasm(start_va, maxbytes=0x1200):
    """入口线性反汇编；ret 后跟 cc/55 8b ec 停。"""
    off = img.va2off(start_va)
    ins = []
    for i in md.disasm(img.data[off:off + maxbytes], start_va):
        ins.append(i)
        if i.mnemonic == "ret":
            o = img.va2off(i.address)
            nxt = img.data[o + i.size:o + i.size + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def find_def(ins_list, reg, before_va):
    found = None
    for i in ins_list:
        if i.address >= before_va:
            break
        ops = i.op_str.split(",")[0].strip()
        if i.mnemonic in ("mov", "lea", "xor", "pop", "movzx") and ops == reg:
            found = i
    return found


emit("== MENU-EV30 E-0341 增补 EV10 残面探针（零桥 capstone＋PE 直读＋raw join）==")
emit("")

# §0 subject 哈希
h = hashlib.sha256(img.data).hexdigest()
check("S0.subject", h == GAME_DLL_SHA256, "Game.dll sha256=" + h[:16] + "…")

# §1 wrapper/宿主/发送体 E8+E9 双码普查（REA callers 对合）
emit("")
emit("== §1 E8+E9 双码普查（raw 形＝ev9 先例）==")
CENSUS = [
    ("0x6f850b20", "kind 0x12 wrapper（REA 空）", 0),
    ("0x6f850550", "kind 0x14 wrapper（REA 空）", 0),
    ("0x6f850a90", "kind 0x21 wrapper（REA 空）", 0),
    ("0x6f850a70", "kind 0x27 wrapper（REA={6f85a560}）", 1),
    ("0x6f85a1b0", "cb1 宿主（REA 空＝fn 指针注册）", 0),
    ("0x6f8640b0", "wire ACK 0x27 发送体（REA 空）", 0),
]
K27_SITE = None
for tgt, label, want in CENSUS:
    raw, ok = call_site_census(int(tgt, 16))
    kinds = sorted(set("%02x" % k for _, k in ok))
    check("S1.%s" % tgt[2:], len(ok) == want,
          "%s raw=%d sites=%s kind=%s" % (
              label, len(raw), [hex(a) for a, _ in ok], kinds))
    if tgt == "0x6f850a70" and len(ok) == 1:
        K27_SITE = ok[0][0]

# §2 imm32 注册面普查（.text＋全文件两档）
emit("")
emit("== §2 imm32 普查（fn 指针注册面；.text 验证形＋全文件原样形）==")
for tgt, label in [
    ("0x6f8640b0", "wire ACK 0x27 发送体"),
    ("0x6f85a1b0", "cb1 宿主"),
    ("0x6f863640", "cb2 宿主"),
    ("0x6f864be0", "第三通道宿主"),
    ("0x6f86f220", "NetRouter 宿主"),
]:
    sites = imm32_census(int(tgt, 16))
    whole = imm32_census(int(tgt, 16), whole_file=True)
    extra = [x for x in whole if x[0] is None]
    if tgt == "0x6f8640b0":
        ok2 = len(sites) == 0 and len(extra) >= 1
        det = "%s .text=%d 全文件额外=%d" % (label, len(sites), len(extra))
        for x in extra:
            det += "；off=0x%s" % x[2].split("0x")[1]
        check("S2.%s" % tgt[2:], ok2, det)
    else:
        check("S2.%s" % tgt[2:], len(sites) >= 1,
              "%s .text imm32 站=%d %s；全文件额外=%d" % (
                  label, len(sites), [(hex(a), m) for a, m, _ in sites], len(extra)))

# §3 FUN_6f85e700 站子码 esi 源（f 项）
emit("")
emit("== §3 FUN_6f85e700 esi 传值源（f 项）==")
ins700 = linear_disasm(0x6f85e700)
addrs = [i.address for i in ins700]
check("S3.station-in-body", 0x6f85e9a6 in addrs,
      "站 0x6f85e9a6 ∈ FUN_6f85e700 线性体（%d 条，窗末 %s）" % (
          len(ins700), hex(ins700[-1].address + ins700[-1].size) if ins700 else "?"))
st = [i for i in ins700 if i.address == 0x6f85e9a6]
pre = [i for i in ins700 if i.address < 0x6f85e9a6 and i.mnemonic == "push"]
if st:
    lastpush = pre[-1] if pre else None
    check("S3.station-shape",
          st[0].mnemonic == "call" and "0x6f850280" in st[0].op_str
          and lastpush is not None and lastpush.op_str == "esi",
          "站形=%s %s；站前最近 push=%s %s @%s" % (
              st[0].mnemonic, st[0].op_str,
              lastpush.mnemonic if lastpush else "?", lastpush.op_str if lastpush else "?",
              hex(lastpush.address) if lastpush else "?"))
    d = find_def(ins700, "esi", 0x6f85e9a6)
    check("S3.esi-def", d is not None,
          "esi 最近定义=%s %s @%s" % (d.mnemonic if d else "?", d.op_str if d else "?",
                                     hex(d.address) if d else "?"))
else:
    check("S3.station-shape", False, "站未线性解码到")
    check("S3.esi-def", False, "依赖站形")

# §4 parser 槽形＋caller 站（c 项逐槽对位＝勘正候选七）
emit("")
emit("== §4 cb1 parser 槽形逐槽对位（c 项）==")
ins36 = linear_disasm(0x6f8536a0, 0x200)
seq36 = "; ".join("%s %s" % (i.mnemonic, i.op_str) for i in ins36[:24])
check("S4.frame-slots",
      ("mov dword ptr [ebp - 0x20], ecx" in seq36
       and "mov dword ptr [ebp - 0x14], edx" in seq36
       and "mov dword ptr [ebp - 0x10], 0" in seq36
       and "mov edx, dword ptr [ebp + 8]" in seq36
       and "lea ecx, [ebp - 0x24]" in seq36),
      "帧槽形=%s" % seq36[:220])
tail36 = "; ".join("%s %s" % (i.mnemonic, i.op_str) for i in ins36 if i.address >= 0x6f8536fa)
check("S4.compare-slots",
      ("mov eax, dword ptr [ebp - 0x10]" in tail36
       and "cmp eax, dword ptr [ebp - 0x14]" in tail36
       and "sete" in tail36),
      "compare 形=%s" % tail36[:120])
raw4, ok4 = call_site_census(0x6f8536a0)
check("S4.36a0-callers", len(ok4) == 2,
      "6f8536a0 E8 站=%d %s" % (len(ok4), [hex(a) for a, _ in ok4]))
win_ec = disasm_at(img.va2off(0x6f85ec04), 0x10, 0x6f85ec04)
seq_ec = "; ".join("%s %s" % (i.mnemonic, i.op_str) for i in win_ec)
check("S4.site-ec0b-args",
      ("mov edx, dword ptr [ebp + 0x10]" in seq_ec
       and "lea eax, [ebp - 0x20]" in seq_ec and "push eax" in seq_ec),
      "站 0x6f85ec0b 站前窗=%s" % seq_ec)

# §5 (g) 站窗字节复核（四 push 序＋esi 源槽＋双 u16 读＋crc 门＋GetTickCount）
emit("")
emit("== §5 0x6f850df0 站窗字节复核（g 项）==")
ins28 = linear_disasm(0x6f8628a0, 0x1400)
win = [i for i in ins28 if 0x6f862c90 <= i.address <= 0x6f862cd3]
seq = "; ".join("%s %s" % (i.mnemonic, i.op_str) for i in win)
check("S5.push-order",
      all(s in seq for s in ("dword ptr [ebp - 0x438]", "dword ptr [ebp - 0x444]",
                             "push esi", "push eax")) and "0x6f850df0" in seq,
      "站窗=%s" % seq[:260])
mv = [i for i in win if i.mnemonic == "movzx" and i.op_str.startswith("esi")]
check("S5.esi-slot", bool(mv) and "[ebp - 0x41c]" in mv[0].op_str,
      "movzx esi 源=%s" % (mv[0].op_str if mv else "?"))
u16a = disasm_at(img.va2off(0x6f862938), 0x4c, 0x6f862938)
seqa = "; ".join("%s %s" % (i.mnemonic, i.op_str) for i in u16a)
crcwin = disasm_at(img.va2off(0x6f86299a), 0x22, 0x6f86299a)
seqc = "; ".join("%s %s" % (i.mnemonic, i.op_str) for i in crcwin)
gt = disasm_at(img.va2off(0x6f862a41), 0x18, 0x6f862a41)
seqg = "; ".join("%s %s" % (i.mnemonic, i.op_str) for i in gt)
check("S5.u16-reads",
      ("lea edx, [ebp - 0x41c]" in seqa and "call 0x6f866590" in seqa
       and "lea edx, [ebp - 0x418]" in seqa and "call 0x6f8665a0" in seqa),
      "帧流双 u16 读站=%s…" % seqa[:120])
check("S5.crc-gate",
      ("call 0x6f841200" in seqc
       and "cmp word ptr [ebp - 0x418], ax" in seqc
       and "mov dword ptr [ebp - 0x438], esi" in seqc
       and "mov dword ptr [ebp - 0x444], eax" in seqc),
      "crc32 门窗=%s" % seqc[:200])
check("S5.gettick-store",
      ("call 0x6f154d30" in seqg and "mov dword ptr [ebp - 0x418], eax" in seqg),
      "GetTickCount 经 FUN_6f154d30 @0x6f862a4b→[-0x418]（伪码 local_41c＝字节 [-0x418] 槽名漂移）=%s" % seqg)

# §6 kind 0x27 站窗（b 项：尾五连语境）
emit("")
emit("== §6 FUN_6f85a560 kind 0x27 站窗（b 项）==")
if K27_SITE:
    off = img.va2off(K27_SITE - 0x1a)
    win6 = disasm_at(off, 0x1f, K27_SITE - 0x1a)
    seq6 = "; ".join("%s %s" % (i.mnemonic, i.op_str) for i in win6)
    check("S6.k27-window", "0x6f850a70" in seq6 and "call 0x6f85bf40" in seq6,
          "站 @%s 窗=%s" % (hex(K27_SITE), seq6[:240]))
else:
    check("S6.k27-window", False, "依赖 §1 站点")

# §7 pump 四宿主 raw join（d 项）＋e/f/ack 体 join
emit("")
emit("== §7 raw join（ev30-a/ev29-a 伪码机械串检）==")
pc636 = body_pseudocode(SC_30A, "0x6f863640") or ""
check("S7.63640-cb2disp", "FUN_6f8455d0" in pc636 and "FUN_6f860ff0" in pc636,
      "6f863640 挂泵回调=FUN_6f860ff0（cb2 分派器）")
pc4be = body_pseudocode(SC_30A, "0x6f864be0") or ""
check("S7.4be0-3rd-disp", "FUN_6f8455d0" in pc4be and "FUN_6f8616d0" in pc4be
      and "FUN_6f861720" in pc4be,
      "6f864be0 挂泵回调=FUN_6f8616d0；case2=FUN_6f861720 退场清理")
pcf20 = body_pseudocode(SC_30A, "0x6f86f220") or ""
check("S7.f220-router", "FUN_6f8455d0" in pcf20 and "FUN_6f871f70" in pcf20
      and "NetRouter.cpp" in pcf20 and "FUN_6f8742b0" in pcf20,
      "6f86f220=NetRouter.cpp 宿主；挂泵回调=FUN_6f871f70；case2=FUN_6f8742b0")
pca1b = body_pseudocode(SC_29A, "0x6f85a21e") or ""
check("S7.a1b0-cb1disp", "FUN_6f85e440" in pca1b and "FUN_6f8455d0" in pca1b,
      "6f85a1b0（raw 内点键 0x6f85a21e）case1 挂泵回调=FUN_6f85e440（EV9 E9-⑤ join 维持）")
pcbc8 = body_pseudocode(SC_30A, "0x6f85bc80") or ""
check("S7.bc80-dlarm",
      "FUN_6f85c2b0" in pcbc8 and "FUN_6f8503c0" in pcbc8 and "FUN_6f84f0f0" in pcbc8
      and "FUN_6f850280" in pcbc8 and "+ 0x240) = 1" in pcbc8.replace("*(undefined4 *)", "*"),
      "6f85bc80=下载记录开档臂（查重→0x2b 事件→开档/分配→0x2d(子码1)→[+0x240]=1）")
pcdc3 = body_pseudocode(SC_30A, "0x6f85dc30") or ""
check("S7.dc30-lookup", "FUN_6f157840" in pcdc3 and "0xffffffff" in pcdc3,
      "6f85dc30=[ECX+0x34] 链查找（命中写存在旗/未命中写 -1）")
pce2e = body_pseudocode(SC_30A, "0x6f85e2e0") or ""
check("S7.e2e0-clearbit", "DAT_6fbf146c" in pce2e and "& 0xfe" in pce2e,
      "6f85e2e0=全局会话链查 [ECX+0x40] 命中清 [ECX+0x5c] bit0")
pcack = body_pseudocode(SC_30A, "0x6f8640b0") or ""
check("S7.ack-frame", "FUN_6f04dfa0" in pcack and "FUN_6f04e050" in pcack
      and "DAT_6fbf146c" in pcack,
      "6f8640b0=ACK 帧构造（0xf7/0x27 u8 写＋u32 size＋会话链 state>6 门）")

# §8 37 wrapper callers 普查 join（ev30-b，关键三行对合）
emit("")
emit("== §8 ev30-b callers 普查对合 ==")
c27 = callers_list(SC_30B, "0x6f850a70")
check("S8.k27-census", c27 == ["0x6f85a560"], "kind 0x27 callers=%s" % c27)
c2a = callers_list(SC_30B, "0x6f850a10")
check("S8.k2a-census", c2a is not None and "0x6f8628a0" in c2a,
      "kind 0x2a callers=%s（6f8628a0 与伪码 FUN_6f850a10 站 join）" % c2a)
zeros = [w for w in ["0x6f850b20", "0x6f850550", "0x6f850a90"] if callers_list(SC_30B, w) == []]
check("S8.zero-callers", len(zeros) == 3, "REA 零 caller wrapper=%s（§1 双码普查对合）" % zeros)

# 汇总
emit("")
passed = sum(1 for _, ok, _ in CHECKS if ok)
emit("== 汇总：%d/%d PASS ==" % (passed, len(CHECKS)))
if passed != len(CHECKS):
    for name, ok, _ in CHECKS:
        if not ok:
            emit("FAIL: %s" % name)

body = "\n".join(EMIT_LINES) + "\n"
if MODE == "--write":
    with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
        f.write(body)
    print("WROTE", SUMMARY_REL, len(body), "chars; sha256=", hashlib.sha256(body.encode()).hexdigest()[:16])
else:
    want = open(SUMMARY_REL, "rb").read().decode("utf-8")
    same = want == body
    print("CHECK", "SAME" if same else "DIFF", "sha256=", hashlib.sha256(body.encode()).hexdigest()[:16])
    sys.exit(0 if same else 1)
