# -*- coding: utf-8 -*-
# R258 探针（RENDER-CX6B0-EV·probe_render_cx6b0_ev.py）：R257 沿留③主面取证（cx_6b0 0x6f1576b0 own-body 逐句语义·锁域窗·取证窗）
# ＝查库先行＝六出向 callee own-body 全既档＝引用即闭面：init块A 0x6f157ed0（R248 注记二十一 B②'：76B/19 ret_cc4 rets[75]
#   孪生·门 0x6fbe0c4c→检查体 0x6f157790→memset A 表 0x6fbe0c70 256×0x14→自索引写环→旗置 1·R245 注记十七③ sha join）＋
#   h850 0x6f157850（R248 B①：A 单元 entry 表写入体 161B/52 ret_cc15 rets[121,158]·全 SEQ 在 R248 PIN）＋
#   Leave 尾块 0x6f1581a0（R249 注记二十二 B①：13B/3＝push [0x6fbe0c50]→call [0x6f94e284]→ret）＋
#   s_77e0 0x6f1577e0（R257：KERNEL32!EnterCriticalSection IAT 转发垫 8B/3·caller census 321）＋
#   f70 0x6f157f70（R249 B②：entry[+0x10] 高位 0x80000000 旗置位体 19B/5 ret_cc13 孪生）＋IAT 0x6f94e264（R243/R248 机读）
# ＝本窗新读法机械对拍＝①cx_6b0 零 jcc 全线性＋ret 8＋四 E8 站逐句归容（站∈各自 callee 既档 census）②h850 传参映射
#   （edx=tid→[ebp-4]→entry[+4]·[ebp+8]=1→neg/sbb→bit30 打包·arg1 raw→entry[+0xc] 站 0x6f15789b·arg2&0x3fffffff|bit30
#   →entry[+0x10] 站 0x6f15785b·entry[+8]/旗A 自由链推进·[node+0]←idx·返回 eax=edi=idx·旗A==0 支 trace+过期扫描返 0）
#   ③f70 je 靶=自身 ret（idx==0 纯短路·eax 入参透传）④差分 orb_7e0（前段逐位同构·寄存器角色 esi/edi 镜像·后段
#   0x6f158910 域外转发＋败支回退 vs 直连 EnterCriticalSection 零分支）＝R248 B① 位形打包站读法精化勘正（历史节原文
#   不回改·本节机读为准）＋R257 沿留②引用即闭核（0x6f1587e0 逐句＝R249 B② 承载＋R249 PIN h_7e0 全 SEQ）
# ＝join 基准＝R248 PIN（cx_6b0/i_ed0/h850）＋R249 PIN（f_7f70/x_1a0/h_7e0）＋R257 PIN（cx_6b0/s_77e0/iat）ast 直读零手抄
# ＝零桥 capstone＋PE 直读；--write 双跑＋--check 复跑同哈希；零 War3.exe 启动/attach/运行期探针；零视觉判读；全量未跑〔多窗口令〕。
import argparse
import ast
import hashlib
import io
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(6):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-cx6b0-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"

TEXT = next(s for s in secs if s[0] == ".text")
_TVA, _TVSZ, _TROFF, _TRSZ = TEXT[1], TEXT[2], TEXT[3], TEXT[4]
_T0 = _TVA - base
_BLOB = data[_TROFF:_TROFF + _TRSZ]

JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")
PROLOGUES = (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("6aff68"),
             bytes.fromhex("8bff8b"), bytes.fromhex("568bf1"), bytes.fromhex("538bd9"),
             bytes.fromhex("568bf9"), bytes.fromhex("578bf9"))

PASS = 0
FAIL = 0


def hx(v):
    return "0x%08x" % v


def check(cond, label):
    global PASS, FAIL
    if cond:
        PASS += 1
    else:
        FAIL += 1
        print("CHECK-FAIL:", label)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def walk(start, cap=40000):
    seq = []
    va = start
    jmax = 0
    rets = []
    while True:
        b = rb(va, 16)
        if not b or len(b) < 1:
            return seq, va, "oob", jmax, rets
        if b[0] == 0xCC:
            return seq, va, "hit_cc", jmax, rets
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode", jmax, rets
        seq.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        nxt = va + ins.size
        if ins.mnemonic in JCC and ins.op_str.startswith("0x"):
            jmax = max(jmax, int(ins.op_str, 16))
        if ins.mnemonic == "ret" or (ins.mnemonic == "jmp" and ins.op_str.startswith("0x")):
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xEB:
                va = nxt
                continue
            nb = rb(nxt, 1)
            cc = 0
            while nb == bytes([0xCC]):
                cc += 1
                nb = rb(nxt + cc, 1)
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xE9:
                t = int(ins.op_str, 16)
                external = not (start <= t < nxt)
                if cc >= 1:
                    return seq, nxt, "jmp_tail_cc%d" % cc, jmax, rets
                if external and all(int(o, 16) < nxt for a, h, m, o in
                                    [(x[0] + start, x[1], x[2], x[3]) for x in seq]
                                    if m in JCC and o.startswith("0x")):
                    return seq, nxt, "jmp_tail_seamless", jmax, rets
                va = nxt
                continue
            rets.append(ins.address - start)
            if jmax > ins.address:
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc, jmax, rets
            nb3 = rb(nxt, 3) or b""
            if nb3[:3] in PROLOGUES:
                return seq, nxt, "ret_seamless_prologue", jmax, rets
            return seq, nxt, "ret_true_pad", jmax, rets
        va = nxt
        if len(seq) > cap:
            return seq, va, "too_long", jmax, rets


def fmt_seq(seq):
    return NL.join("%x|%s|%s|%s" % (o, h, m, s) for o, h, m, s in seq)


def rel_census(op, target):
    hits = []
    i = 0
    n = len(_BLOB)
    while i + 5 <= n:
        if _BLOB[i] == op:
            rel = struct.unpack_from("<i", _BLOB, i + 1)[0]
            if _T0 + i + 5 + rel == target - base:
                hits.append(base + _T0 + i)
        i += 1
    return hits


def dw_file_census(value):
    pat = struct.pack("<I", value)
    hits = []
    i = 0
    while True:
        j = data.find(pat, i)
        if j < 0:
            break
        hits.append(j)
        i = j + 1
    return hits


def r32(va):
    b = rb(va, 4)
    return struct.unpack("<I", b)[0] if len(b) == 4 else None


def import_slots():
    e_lfanew = struct.unpack_from("<I", data, 0x3c)[0]
    dd = struct.unpack_from("<I", data, e_lfanew + 0x18 + 0x60 + 8)[0]
    res = {}
    desc_rva = dd
    while True:
        d = rb(base + desc_rva, 20)
        if len(d) < 20 or d[:12] == b"\0" * 12:
            break
        oft, _ts, _fc, name_rva, ft = struct.unpack("<IIIII", d)
        dllb = rb(base + name_rva, 48)
        dll = dllb[:dllb.find(b"\0")].decode("ascii", "replace")
        if oft == 0:
            oft = ft
        k = 0
        while True:
            v = r32(base + oft + 4 * k)
            if not v:
                break
            if v & 0x80000000:
                nm = "#%d" % (v & 0xffff)
            else:
                sb = rb(base + v + 2, 64)
                nm = sb[:sb.find(b"\0")].decode("ascii", "replace")
            res[base + ft + 4 * k] = "%s!%s" % (dll, nm)
            k += 1
        desc_rva += 20
    return res


def load_pin(fn):
    src = io.open(os.path.join(HERE, fn), encoding="utf-8").read()
    for node in ast.walk(ast.parse(src)):
        if (isinstance(node, ast.Assign) and len(node.targets) == 1
                and isinstance(node.targets[0], ast.Name) and node.targets[0].id == "PIN"):
            return ast.literal_eval(node.value)
    raise SystemExit("PIN not found: " + fn)


P248 = load_pin("probe_render_leasedeep_ev.py")
P249 = load_pin("probe_render_leasedeep2_ev.py")
P257 = load_pin("probe_render_lockvt_ev.py")

B248 = P248["bodies"]
B249 = P249["bodies"]
B257 = P257["bodies"]
CX = B248["cx_6b0"]
CX257 = B257["cx_6b0"]
IED0 = B248["i_ed0"]
H850 = B248["h850"]
X1A0 = B249["x_1a0"]
F7F70 = B249["f_7f70"]
H7E0 = B249["h_7e0"]
S77E0 = B257["s_77e0"]

# 逐句语义锚表（读法文档面·活走查对拍拦手抄；offset|hex|mnemonic|op 逐位）
ANCHORS_6B0 = [
    (0x05, "8bf9", "mov", "edi, ecx"),
    (0x0d, "8bf0", "mov", "esi, eax"),
    (0x14, "ff750c", "push", "dword ptr [ebp + 0xc]"),
    (0x17, "8d4f18", "lea", "ecx, [edi + 0x18]"),
    (0x1a, "8bd6", "mov", "edx, esi"),
    (0x1c, "ff7508", "push", "dword ptr [ebp + 8]"),
    (0x1f, "6a01", "push", "1"),
    (0x26, "8bf0", "mov", "esi, eax"),
    (0x2d, "8bcf", "mov", "ecx, edi"),
    (0x34, "8bce", "mov", "ecx, esi"),
    (0x3e, "c20800", "ret", "8"),
]
ANCHORS_H850 = [
    (0x06, "8b3d7020be6f", "mov", "edi, dword ptr [0x6fbe2070]"),
    (0x0e, "8955fc", "mov", "dword ptr [ebp - 4], edx"),
    (0x13, "7467", "je", "0x6f1578cc"),
    (0x27, "8904b5700cbe6f", "mov", "dword ptr [esi*4 + 0x6fbe0c70], eax"),
    (0x33, "8904b5740cbe6f", "mov", "dword ptr [esi*4 + 0x6fbe0c74], eax"),
    (0x3a, "81e1ffffff3f", "and", "ecx, 0x3fffffff"),
    (0x43, "81e200000040", "and", "edx, 0x40000000"),
    (0x49, "0bd1", "or", "edx, ecx"),
    (0x4b, "8904b57c0cbe6f", "mov", "dword ptr [esi*4 + 0x6fbe0c7c], eax"),
    (0x5b, "8914b5800cbe6f", "mov", "dword ptr [esi*4 + 0x6fbe0c80], edx"),
    (0x62, "890d7020be6f", "mov", "dword ptr [0x6fbe2070], ecx"),
    (0x68, "8b0b", "mov", "ecx, dword ptr [ebx]"),
    (0x72, "893b", "mov", "dword ptr [ebx], edi"),
    (0x79, "c20c00", "ret", "0xc"),
]


def seq_map(seq):
    return dict((x[0], (x[1], x[2], x[3])) for x in seq)


def anchor_check(seq, anchors, tag):
    m = seq_map(seq)
    for off, hh, mn, op in anchors:
        got = m.get(off)
        check(got is not None and got[0] == hh and got[1] == mn and got[2] == op,
              "%s anchor %x" % (tag, off))


def body_join(pin_entry, tag):
    seq, iend, kind, _jm, rets = walk(pin_entry["start"])
    size = iend - pin_entry["start"]
    check(size == pin_entry["size"], "%s size" % tag)
    check(len(seq) == pin_entry["insns"], "%s insns" % tag)
    check(kind == pin_entry["kind"], "%s kind" % tag)
    check(rets == pin_entry["rets"], "%s rets" % tag)
    check(hashlib.sha256(rb(pin_entry["start"], size)).hexdigest() == pin_entry["sha"], "%s sha" % tag)
    check(fmt_seq(seq) == pin_entry["seq"], "%s seq" % tag)
    return seq


def e8_stations(seq, start):
    out = []
    for off, hh, mn, op in seq:
        if mn == "call" and len(hh) == 10 and hh[:2] == "e8":
            rel = struct.unpack("<i", bytes.fromhex(hh[2:]))[0]
            tgt = start + off + 5 + rel
            out.append((start + off, tgt))
    return out


def jcc_list(seq):
    return [x for x in seq if x[2] in JCC]


def verify():
    # ①主角 cx_6b0：双 PIN join（R248 首钉＋R257 复钉）＋活走查恒等
    seq, iend, kind, _jm, rets = walk(CX["start"])
    size = iend - CX["start"]
    check(size == CX["size"], "cx_6b0 size")
    check(len(seq) == CX["insns"], "cx_6b0 insns")
    check(kind == CX["kind"], "cx_6b0 kind")
    check(rets == CX["rets"], "cx_6b0 rets")
    check(hashlib.sha256(rb(CX["start"], size)).hexdigest() == CX["sha"], "cx_6b0 sha")
    check(fmt_seq(seq) == CX["seq"], "cx_6b0 seq (R248 join)")
    for k in ("size", "insns", "kind", "rets", "sha", "seq"):
        check(CX257[k] == CX[k], "cx_6b0 R257 join %s" % k)
    check(jcc_list(seq) == [], "cx_6b0 zero jcc (linear)")
    anchor_check(seq, ANCHORS_6B0, "cx_6b0")
    # ②五 E8 站逐句归容＝站∈各自 callee 既档 census·靶=其 start（77e0 站 0x2f 特判＝R257 census 321 计数面）
    stations = e8_stations(seq, CX["start"])
    check(len(stations) == 5, "cx_6b0 E8 station count == 5")
    cal = {IED0["start"]: ("i_ed0", IED0["e8"]),
           H850["start"]: ("h850", H850["e8"]),
           X1A0["start"]: ("x_1a0", X1A0["e8"]),
           F7F70["start"]: ("f70", F7F70["e8"])}
    seen = []
    for st, tgt in stations:
        if tgt == S77E0["start"]:
            check(st == CX["start"] + 0x2f, "cx_6b0 station 0x2f -> s_77e0")
            seen.append(st)
            continue
        hit = cal.get(tgt)
        check(hit is not None, "cx_6b0 E8 %s target %s archived callee" % (hx(st), hx(tgt)))
        if hit:
            check(st in hit[1], "cx_6b0 station %s in %s census" % (hx(st), hit[0]))
            seen.append(st)
    check(sorted(seen) == sorted([CX["start"] + 0x0f, CX["start"] + 0x21,
                                  CX["start"] + 0x28, CX["start"] + 0x2f,
                                  CX["start"] + 0x36]),
          "cx_6b0 station offsets {0f,21,28,2f,36}")
    # ③孤置 join 复钉（R257 既档·PIN 三通道）
    check(rel_census(0xE8, CX["start"]) == [], "cx_6b0 inbound E8 == []")
    check(rel_census(0xE9, CX["start"]) == [], "cx_6b0 inbound E9 == []")
    check(dw_file_census(CX["start"]) == [], "cx_6b0 inbound dw_file == []")
    # ④callee 体 join＋活走查恒等
    s_ed0 = body_join(IED0, "i_ed0")
    h0 = IED0["seq"].split(NL)[0].split("|")
    m0 = seq_map(s_ed0).get(0)
    check(m0 is not None and m0[0] == h0[1] and m0[1] == "mov" and "0x6fbe0c4c" in m0[2],
          "i_ed0 head b9 门 0x6fbe0c4c")
    s_h850 = body_join(H850, "h850")
    anchor_check(s_h850, ANCHORS_H850, "h850")
    s_x1a0 = body_join(X1A0, "x_1a0")
    mx = seq_map(s_x1a0)
    check(mx.get(0) == ("ff35500cbe6f", "push", "dword ptr [0x6fbe0c50]"), "x_1a0 push global CS")
    check(mx.get(6) == ("ff1584e2946f", "call", "dword ptr [0x6f94e284]"), "x_1a0 LeaveCriticalSection")
    s_f70 = body_join(F7F70, "f70")
    mf = seq_map(s_f70)
    check(mf.get(2, ("", "", ""))[1] == "je", "f70 je present")
    if mf.get(2, ("", "", ""))[1] == "je":
        je_t = int(mf[2][2].split(", ")[-1], 16)
        check(je_t == F7F70["start"] + 0x12, "f70 je target == own ret (idx==0 short)")
    check(mf.get(4, ("", "", ""))[1] == "lea", "f70 lea idx*5")
    check("0x80000000" in (mf.get(7, ("", "", ""))[2] or ""), "f70 or bit31 0x80000000")
    s_77e0 = body_join(S77E0, "s_77e0")
    ms = seq_map(s_77e0)
    check(ms.get(0) == ("51", "push", "ecx"), "s_77e0 push ecx")
    check(ms.get(1, ("", "", ""))[1] == "call" and "0x6f94e280" in ms[1][2], "s_77e0 call EnterCS IAT")
    check(rel_census(0xE8, S77E0["start"]) and len(rel_census(0xE8, S77E0["start"])) == 321,
          "s_77e0 caller census == 321 (R257 join)")
    s_7e0 = body_join(H7E0, "h_7e0")
    # ⑤差分 orb_7e0：前段同构四 callee 同链＋后段 0x6f158910/db70＋jcc>0（6b0=0 对偶）
    t7 = [t for _st, t in e8_stations(s_7e0, H7E0["start"])]
    for t in (IED0["start"], H850["start"], X1A0["start"], F7F70["start"]):
        check(t in t7, "h_7e0 shares callee %s" % hx(t))
    check(0x6F158910 in t7, "h_7e0 calls 0x6f158910 fwd thunk")
    check(B248["db70"]["start"] in t7, "h_7e0 calls db70 处置宿主")
    check(len(jcc_list(s_7e0)) >= 1, "h_7e0 jcc >= 1 (branchy)")
    hexes7 = [x[1] for x in s_7e0]
    check("b801000000" in hexes7, "h_7e0 mov eax,1 (success ret)")
    check("33c0" in hexes7, "h_7e0 xor eax,eax (fail ret)")
    # ⑥census join 复钉（PIN 既档值×活扫逐位）
    check(rel_census(0xE8, IED0["start"]) == IED0["e8"], "i_ed0 census join (7 站)")
    check(rel_census(0xE8, H850["start"]) == H850["e8"], "h850 census join (2 站)")
    check(rel_census(0xE8, X1A0["start"]) == X1A0["e8"], "x_1a0 census join (4 站)")
    check(rel_census(0xE8, F7F70["start"]) == F7F70["e8"], "f70 census join (2 站)")
    # ⑦IAT 名面机读
    slots = import_slots()
    for k, v in (("0x6f94e264", "KERNEL32.dll!GetCurrentThreadId"),
                 ("0x6f94e280", "KERNEL32.dll!EnterCriticalSection"),
                 ("0x6f94e284", "KERNEL32.dll!LeaveCriticalSection"),
                 ("0x6f94e1d8", "KERNEL32.dll!GetTickCount")):
        check(slots[int(k, 16)] == v, "iat %s" % k)


def hx(v):
    return "0x%08x" % v


def render_summary():
    L = []
    A = L.append
    A("R258 RENDER-CX6B0-EV＝render 台账 R258＝R257 沿留③兑现（cx_6b0 0x6f1576b0 own-body 逐句语义·锁域窗取证窗·新窗〔前身 sess_4af68b6c LOCKVT 世系三棒 R255/R256/R257 已落库收班·零继承〕·零桥 capstone＋PE 直读·零新 REA job〔查库先行＝六出向 callee own-body 全既档引用即闭：init块A/h850/Leave 尾块/EnterCS 垫/f70/IAT＝R243 十四⑥＋R245 十七③＋R248 二十一 B①/B②'＋R249 二十二 B①/B②＋R257 既档〕）＝验证＝evidence/parsers/probe_render_cx6b0_ev.py --write 双跑＋--check 复跑同哈希（计数见命令行·主角双 PIN join＋逐句锚表活对拍＋四站归容＋五 callee 体恒等＋census join 复钉＋IAT 4 名）＝join 基准＝R248/R249/R257 三 committed PIN ast 直读零手抄＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零 crates＝全量未跑〔多窗口令〕。")
    A("主面＝**cx_6b0 own-body 逐句语义（本窗读法·R257/R248 双 PIN 既档 shape 65B/24 ret_cc15 rets[62] sha c4814bb373204628… join 恒等）＝A 单元「entry 写入→放全局 CS→拿对象 CS→高位旗置位」直连编排层·零 jcc 全线性·ret 8 双栈参**＝逐句 {0x05 edi=ecx（this 寄存器形）→0x07 tid=GetCurrentThreadId〔IAT 0x6f94e264 机读〕→0x0f call init块A 0x6f157ed0（站 0x6f1576bf∈init-A caller 谱 7 站既档·76B/19 惰初始化 A 表 0x6fbe0c70 256×0x14＝R249 B②' 既档）→0x14–0x1f 五实参形装配 {push arg2·lea ecx,[edi+0x18]＝A 单元子对象址（同装配体 0x6f157000 A 形 lea ecx,[esi+0x18] 同构）·mov edx,tid·push arg1·push 1}→0x21 call h850 0x6f157850（站 0x6f1576d1∈h850 E8 恰 2 站既档〔R248 PIN〕·A 单元 entry 写入体 161B/52 ret_cc15 rets[121,158]）→0x26 esi=返回值→0x28 call Leave 尾块 0x6f1581a0（站 0x6f1576d8∈x_1a0 E8 直调谱 4 站既档〔R249 PIN〕·13B/3＝push [0x6fbe0c50]→call [0x6f94e284]=LeaveCriticalSection 机读）→0x2d–0x2f mov ecx,edi→call 0x6f1577e0（KERNEL32!EnterCriticalSection IAT 转发垫 8B/3·caller census 321＝R257 既档）＝EnterCriticalSection(edi=this)→0x34–0x36 mov ecx,esi→call f70 0x6f157f70（站 0x6f1576e6∈f70 E8 恰 2 站 {0x6f1576e6∈6b0·0x6f15881d∈7e0}既档〔R249 PIN〕·entry[+0x10] 高位 0x80000000 旗置位体 19B/5 ret_cc13·je 靶=自身 ret＝idx==0 纯短路机读）→0x3b–0x3e 尾逆序＋ret 8＝返回值机读形＝idx==0 支 eax=h850 返 0 透传·idx≠0 支 eax=idx×5（f70 lea 尾值）·零显式返回值零分支}。")
    A("传参映射机读闭合（R248 PIN h850 全 SEQ 逐句对拍）＝{ecx→ebx＝A 节点指针·edx→[ebp-4]（站 0x6f15785e 8955fc）→entry[+4]=tid 写站 0x6f157883·[ebp+8]=1→neg(0x6f157875)→sbb→&0x40000000＝bit30 旗源·[ebp+0xc]=arg1 raw→entry[+0xc] 写站 0x6f15789b（0x4b）·[ebp+0x10]=arg2→&0x3fffffff→or→entry[+0x10]=bit30|arg2 低 30 位 写站 0x6f15785b（0x5b）·entry[+0]=GetTickCount tick 写站 0x6f157877（IAT 0x6f94e1d8 机读）·entry[+8]=旧 [node+0]（0x6a）→旗A [0x6fbe2070]←entry[+8]（0x62 自由链推进）·[node+0]←idx（0x72）＝R245 十七④『[+8]=自索引（init 写 1..254）』自由链消费形·返回 eax=edi=idx（0x59 8bc7）·旗A==0 支（je 0x6f1578cc）＝CDebugLock trace 桩 0x6f0520f0＋过期扫描体A 0x6f157d90（ecx=节点）＋返 0}＝**R248 B① 位形打包站读法精化勘正**＝既档句『[+0xc7c]=[ebp+0xc]&0x3fffffff|sbb 0x40000000 位形打包 站 0x6f15789b』→机读＝站 0x6f15789b 写 raw arg1→entry[+0xc]·位形打包落站 0x6f15785b→entry[+0x10]（『[+0x10]=时间戳』域＝h850 写 bit30|低 30 位＋f70 置 bit31 分层叠合机读）＝历史节原文不回改·本节机读为准。")
    A("差分与归容＝**orb_7e0 0x6f1587e0（R249 B② 既档 109B/41 ret_cc3 rets[75,106] sha 8f6b6bf6c2b07510…·全 SEQ 在 R249 PIN）＝前段逐位同构兄弟编排体**＝{tid→init块A→h850（同五实参形）→Leave 尾块}同链（寄存器角色 esi/edi 镜像＝7e0 esi=this/edi=tid·6b0 edi=this/esi=tid；idx 溢 7e0=[ebp+0xc] vs 6b0 寄存器持有）＝**后段分叉**＝7e0 走 0x6f158910（5B jmp 0x6f174d40 域外转发 thunk·R249 既档）＋test/je 败支 {重调 init块A 站 0x6f15882e＋db70 处置宿主＋Leave 尾块＋xor eax,eax 返 0}＋成支 f70→mov eax,1 返 1＝带败支回退形；6b0 走 EnterCriticalSection(edi) 直连（s_77e0 IAT 垫）＋f70→尾＝直连形（零测试零分支零显式返回值）＝**cx_6b0＝orb_7e0 去 0x6f158910 换 EnterCS 直连的兄弟编排体**（0x6f174d40 语义域外沿留承 R249 原样）＝**R257 沿留②引用即闭核＝0x6f1587e0 own-body 逐句＝R249 B② 既档承载＋R249 PIN h_7e0 全 SEQ 双在档＝就此闭合（本节差分即其消费）**＝孤置 join 复钉＝cx_6b0 入向 E8/E9/dw_file 三通道全零（R257/PIN 既档）＝arg1/arg2 来源不可知（入向零＝孤置根边界·UNPROVEN）。")
    A("沿留移交（R259 起·按需域窗）＝①惰建门 0x6f157790 own-body（Enter 形体级未档·m1/装配体/垫对域级 enter→Leave 配对形既档·锁域窗）②h850 内 node 链 [node+0]×entry[+8] 旗A 自由链交织全模型（站级机读本节在档·链结构域窗）③0x6f174d40 域外转发语义（R249 沿留承原样）④cx_6b0 孤置运行期可达性（死代码候选·承运行期他机·R257 沿留①承原样）⑤R257 沿留④⑤承原样＝**R257 沿留③就此闭合（cx_6b0 own-body 逐句语义落档）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R258 节「cx_6b0 逐句」句核落库。")
    return NL.join(L) + NL


def main():
    global PASS, FAIL
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    verify()

    text = render_summary()
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if args.write:
        with open(SUMMARY, "wb") as f:
            f.write(text.encode("utf-8"))
        print("write: %s sha256=%s (%d B)" % (SUMMARY, digest, len(text.encode("utf-8"))))
    elif args.check:
        with open(SUMMARY, "rb") as f:
            old = f.read()
        same = hashlib.sha256(old).hexdigest() == digest
        print("check: %s sha256=%s" % ("SAME" if same else "DIFF", digest[:16]))
        if not same:
            global FAIL
            FAIL += 1
    else:
        print("summary sha256=%s (%d B)" % (digest, len(text.encode("utf-8"))))
    print("%d/%d SELF-CHECK %s" % (PASS, PASS + FAIL,
                                   "ALL PASS" if FAIL == 0 else "FAILED"))
    sys.exit(0 if FAIL == 0 else 1)


if __name__ == "__main__":
    main()
