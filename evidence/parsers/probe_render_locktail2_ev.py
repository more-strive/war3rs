# -*- coding: utf-8 -*-
# R256 探针（RENDER-LOCKTAIL2-EV·probe_render_locktail2_ev.py）：R254 沿留①主面取证（0x6f158920 壳上游 caller 谱·锁域窗·取证窗）
# ＝查库先行＝主面空洞成立＝0x6f158920 全库仅 R254 注记二十九 census 侧记（＝0x6f158710 的唯一 caller 宿主自身 15B/6 cdecl 壳），
#   其上游进入通道全库零命中＝本窗钉出；join 基准＝R254 host_920（15B/6 ret_cc1 sha 7cf8aa84…）＋R248 committed probe
#   bodies:h850b（189B/69 ret_cc3 rets[155,186] sha 8b7a7d49…·caller E8=0 既档）＋R248 aux 带界 {0x6f1581b0 13B/3·0x6f157f90 19B/5}；
#   e0291 既档 TryEnter 命中＝TryEnterCriticalSection 兼容垫域（0x6f174d40·R250/R253 面）非本面＝正名零冲突
# ＝主面定谳＝0x6f158920 上游五通道 census＝E8 恰 1 站 0x6f1588cf∈0x6f158850（h850b·off 0x7f）｜E9/jcc/dw_text/dw_file
#   全零＝单一调用方·纯代码通道；宿主 0x6f158850 own-body 全 SEQ join R248 逐位恒等＝语义定谳（新读法·新串钉
#   0x6f962fd0 TryEnter(%c) already owned 串）＝CDebugOsRWLock::TryEnter 域宿主（B 单元 TryEnter 族·与 R248 h700
#   Enter 串 0x6f962f98 成对＝双单元对称语义正名）＝主径单遍零回边（jcc 3 支全前向）；二级谱＝h850b 入向
#   E8/E9/jcc/dw_text/dw_file 五通道全零＝上游链静态止于 h850b＝虚表槽间接驱动（活宿主·静态零进入通道）
# ＝零桥 capstone＋PE 直读；PIN=builder（.local render-locktail2-ev-r256/{recon1,recon2,gen_probe2}）自 Game.dll 机械读数
#   注入零手抄；--write 双跑＋--check 复跑同哈希；零 War3.exe 启动/attach/运行期探针；零视觉判读；全量未跑〔多窗口令〕。
import argparse
import hashlib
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-locktail2-ev.txt")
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


def dw_text_census(value):
    pat = struct.pack("<I", value)
    hits = []
    i = 0
    n = len(_BLOB)
    while True:
        j = _BLOB.find(pat, i)
        if j < 0:
            break
        hits.append(base + _T0 + j)
        i = j + 1
    return hits


def dw_wholefile(value):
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


def seq_off(seq_text, pred):
    for line in seq_text.split(NL):
        o, hh, m, op = line.split("|", 3)
        if pred(hh, m, op):
            return int(o, 16)
    return None


PIN = {"sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a", "bodies": {"b_920": {"start": 1863682336, "size": 15, "insns": 6, "kind": "ret_cc1", "rets": [12], "sha": "7cf8aa847f0eb19be3b06efd59cd5012648c27b8879ab16dadc7302f984d9b57", "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|8b5508|mov|edx, dword ptr [ebp + 8]\n6|e8e5fdffff|call|0x6f158710\nb|5d|pop|ebp\nc|c20400|ret|4"}, "h_850b": {"start": 1863682128, "size": 189, "insns": 69, "kind": "ret_cc3", "rets": [155, 186], "sha": "8b7a7d496a721efb7df837dd984e88f3fc1325495d1fcbec1c86930eafece834", "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|51|push|ecx\n4|53|push|ebx\n5|56|push|esi\n6|8bf1|mov|esi, ecx\n8|57|push|edi\n9|8975fc|mov|dword ptr [ebp - 4], esi\nc|ff1564e2946f|call|dword ptr [0x6f94e264]\n12|8bd8|mov|ebx, eax\n14|e8b7f6ffff|call|0x6f157f20\n19|8d7e0c|lea|edi, [esi + 0xc]\n1c|8bd3|mov|edx, ebx\n1e|8b7508|mov|esi, dword ptr [ebp + 8]\n21|8bcf|mov|ecx, edi\n23|56|push|esi\n24|e827f2ffff|call|0x6f157aa0\n29|85c0|test|eax, eax\n2b|7436|je|0x6f1588b3\n2d|b957000000|mov|ecx, 0x57\n32|85f6|test|esi, esi\n34|b852000000|mov|eax, 0x52\n39|0f45c1|cmovne|eax, ecx\n3c|50|push|eax\n3d|ff75fc|push|dword ptr [ebp - 4]\n40|ff7510|push|dword ptr [ebp + 0x10]\n43|ff750c|push|dword ptr [ebp + 0xc]\n46|68d02f966f|push|0x6f962fd0\n4b|e85098efff|call|0x6f0520f0\n50|83c414|add|esp, 0x14\n53|8bcf|mov|ecx, edi\n55|e886f5ffff|call|0x6f157e30\n5a|c7451000000000|mov|dword ptr [ebp + 0x10], 0\n61|eb13|jmp|0x6f1588c6\n63|ff7510|push|dword ptr [ebp + 0x10]\n66|8bd3|mov|edx, ebx\n68|8bcf|mov|ecx, edi\n6a|ff750c|push|dword ptr [ebp + 0xc]\n6d|56|push|esi\n6e|e83df0ffff|call|0x6f157900\n73|894510|mov|dword ptr [ebp + 0x10], eax\n76|e8e5f8ffff|call|0x6f1581b0\n7b|8b4dfc|mov|ecx, dword ptr [ebp - 4]\n7e|56|push|esi\n7f|e84c000000|call|0x6f158920\n84|85c0|test|eax, eax\n86|7416|je|0x6f1588ee\n88|8b4d10|mov|ecx, dword ptr [ebp + 0x10]\n8b|e8b0f6ffff|call|0x6f157f90\n90|5f|pop|edi\n91|5e|pop|esi\n92|b801000000|mov|eax, 1\n97|5b|pop|ebx\n98|8be5|mov|esp, ebp\n9a|5d|pop|ebp\n9b|c20c00|ret|0xc\n9e|e82df6ffff|call|0x6f157f20\na3|56|push|esi\na4|8bd3|mov|edx, ebx\na6|8bcf|mov|ecx, edi\na8|e823f3ffff|call|0x6f157c20\nad|e8aef8ffff|call|0x6f1581b0\nb2|5f|pop|edi\nb3|5e|pop|esi\nb4|33c0|xor|eax, eax\nb6|5b|pop|ebx\nb7|8be5|mov|esp, ebp\nb9|5d|pop|ebp\nba|c20c00|ret|0xc"}}, "aux": {"b_81b0": {"start": 1863680432, "size": 13, "insns": 3, "kind": "ret_cc3", "rets": [12], "sha": "48aeb9af29c480494a32f1c3d41f4d3b57d2cbf9e550e4f79b14b06b891b1326"}, "b_f90": {"start": 1863679888, "size": 19, "insns": 5, "kind": "ret_cc13", "rets": [18], "sha": "cac1fff67b992ada92987007bed7b9d33da870aa4a02e40957f1eb57bc9e43c0"}}, "census": {"e8_920": [1863682255], "e9_920": [], "e8_710_r254": [1863682342]}, "in_850b": {"e8": [], "e9": [], "jcc": [], "dwt": [], "dwf": []}, "needle": {"r254_sha_920": "7cf8aa847f0eb19be3b06efd59cd5012648c27b8879ab16dadc7302f984d9b57", "r248_sha_850b": "8b7a7d496a721efb7df837dd984e88f3fc1325495d1fcbec1c86930eafece834", "r248_aux": {"0x6f1581b0": {"size": 13, "insns": 3, "kind": "ret_cc3", "rets": [12]}, "0x6f157f90": {"size": 19, "insns": 5, "kind": "ret_cc13", "rets": [18]}}}, "iat": {"0x6f94e264": "KERNEL32.dll!GetCurrentThreadId"}, "fmt": {"fd0": "%s(%u) : CDebugOsRWLock:%08x:TryEnter(%c) already owned\n", "f98": "%s(%u) : CDebugOsRWLock:%08x:Enter(%c) already owned\n"}, "jumps": [{"off": 20, "st": 1863682148, "mn": "call", "to": 1863679776}, {"off": 36, "st": 1863682164, "mn": "call", "to": 1863678624}, {"off": 43, "st": 1863682171, "mn": "je", "to": 1863682227}, {"off": 75, "st": 1863682203, "mn": "call", "to": 1862607088}, {"off": 85, "st": 1863682213, "mn": "call", "to": 1863679536}, {"off": 97, "st": 1863682225, "mn": "jmp", "to": 1863682246}, {"off": 110, "st": 1863682238, "mn": "call", "to": 1863678208}, {"off": 118, "st": 1863682246, "mn": "call", "to": 1863680432}, {"off": 127, "st": 1863682255, "mn": "call", "to": 1863682336}, {"off": 134, "st": 1863682262, "mn": "je", "to": 1863682286}, {"off": 139, "st": 1863682267, "mn": "call", "to": 1863679888}, {"off": 158, "st": 1863682286, "mn": "call", "to": 1863679776}, {"off": 168, "st": 1863682296, "mn": "call", "to": 1863679008}, {"off": 173, "st": 1863682301, "mn": "call", "to": 1863680432}]}

BODY_ORDER = [
    ("b_920", "0x6f158920 cdecl 壳 15B/6（R254 host_920 join）"),
    ("h_850b", "0x6f158850 h850b 189B/69（R248 bodies:h850b join）"),
]

AUX_ORDER = [
    ("b_81b0", "0x6f1581b0 垫 13B/3（R248 aux join·own-body 承域窗余件）"),
    ("b_f90", "0x6f157f90 19B/5（R248 aux join·own-body 承域窗余件）"),
]


def jcc_census(target):
    hits = []
    n = len(_BLOB)
    for i in range(n):
        b0 = _BLOB[i]
        if 0x70 <= b0 <= 0x7F or b0 == 0xEB:
            if i + 2 <= n:
                rel = struct.unpack_from("<b", _BLOB, i + 1)[0]
                if _T0 + i + 2 + rel == target - base:
                    hits.append({"st": base + _T0 + i, "form": "rel8_%02x" % b0})
        elif b0 == 0x0F and i + 6 <= n and 0x80 <= _BLOB[i + 1] <= 0x8F:
            rel = struct.unpack_from("<i", _BLOB, i + 2)[0]
            if _T0 + i + 6 + rel == target - base:
                hits.append({"st": base + _T0 + i, "form": "rel32_0f%02x" % _BLOB[i + 1]})
    return hits


def cstr(va, cap=160):
    b = rb(va, cap)
    z = b.find(b"\0")
    return b[:z if z >= 0 else cap].decode("ascii", "replace")


def verify():
    P = PIN
    for tag, _label in BODY_ORDER:
        m = P["bodies"][tag]
        seq, iend, kind, _jm, rets = walk(m["start"])
        size = iend - m["start"]
        check(size == m["size"], "%s size" % tag)
        check(len(seq) == m["insns"], "%s insns" % tag)
        check(kind == m["kind"], "%s kind" % tag)
        check(rets == m["rets"], "%s rets" % tag)
        check(hashlib.sha256(rb(m["start"], size)).hexdigest() == m["sha"], "%s sha" % tag)
        check(fmt_seq(seq) == m["seq"], "%s seq" % tag)
    for tag, _label in AUX_ORDER:
        m = P["aux"][tag]
        seq, iend, kind, _jm, rets = walk(m["start"])
        check(iend - m["start"] == m["size"], "%s size" % tag)
        check(len(seq) == m["insns"], "%s insns" % tag)
        check(kind == m["kind"], "%s kind" % tag)
        check(rets == m["rets"], "%s rets" % tag)
        check(hashlib.sha256(rb(m["start"], m["size"])).hexdigest() == m["sha"], "%s sha" % tag)
    N = P["needle"]
    check(P["bodies"]["b_920"]["sha"] == N["r254_sha_920"], "join R254 pin2 host_920 sha IDENTICAL")
    check(P["bodies"]["h_850b"]["sha"] == N["r248_sha_850b"], "join R248 bodies:h850b sha IDENTICAL")
    for va, e in N["r248_aux"].items():
        m = P["aux"]["b_81b0" if "81b0" in va else "b_f90"]
        check(m["size"] == e["size"] and m["insns"] == e["insns"] and m["kind"] == e["kind"]
              and m["rets"] == e["rets"], "join R248 aux %s" % va)
    C = P["census"]
    check(rel_census(0xE8, 0x6F158920) == C["e8_920"], "census E8 0x6f158920 == [0x6f1588cf]")
    check(rel_census(0xE9, 0x6F158920) == C["e9_920"], "census E9 0x6f158920 == []")
    check(jcc_census(0x6F158920) == [], "census jcc 0x6f158920 == []")
    check(dw_text_census(0x6F158920) == [], "census dw_text 0x6f158920 == []")
    check(dw_wholefile(0x6F158920) == [], "census dw_file 0x6f158920 == []")
    check(rel_census(0xE8, 0x6F158710) == C["e8_710_r254"], "census E8 0x6f158710 == [0x6f158926] (R254 join)")
    I = P["in_850b"]
    check(rel_census(0xE8, 0x6F158850) == I["e8"], "in-census E8 0x6f158850 == [] (R248 join)")
    check(rel_census(0xE9, 0x6F158850) == I["e9"], "in-census E9 0x6f158850 == []")
    check(jcc_census(0x6F158850) == I["jcc"], "in-census jcc 0x6f158850 == []")
    check(dw_text_census(0x6F158850) == I["dwt"], "in-census dw_text 0x6f158850 == []")
    check(dw_wholefile(0x6F158850) == I["dwf"], "in-census dw_file 0x6f158850 == []")
    seqt = fmt_seq(walk(0x6F158850)[0])
    check(NL + "7f|e84c000000|call|0x6f158920" + NL in NL + seqt + NL, "needle call_920 station off 0x7f")
    check(NL + "14|e8b7f6ffff|call|0x6f157f20" + NL in NL + seqt + NL, "needle initB st 0x6f158864")
    check(NL + "9e|e82df6ffff|call|0x6f157f20" + NL in NL + seqt + NL, "needle initB st 0x6f1588ee")
    check(NL + "6e|e83df0ffff|call|0x6f157900" + NL in NL + seqt + NL, "needle h900 st 0x6f1588be")
    check(NL + "46|68d02f966f|push|0x6f962fd0" + NL in NL + seqt + NL, "needle assert push 0x6f962fd0 st 0x6f158896")
    check(NL + "4b|e85098efff|call|0x6f0520f0" + NL in NL + seqt + NL, "needle assert call st 0x6f15889b (R248 join)")
    check(NL + "24|e827f2ffff|call|0x6f157aa0" + NL in NL + seqt + NL, "needle reader2 st 0x6f158874")
    check(NL + "55|e886f5ffff|call|0x6f157e30" + NL in NL + seqt + NL, "needle expireB st 0x6f1588a5")
    check(NL + "8b|e8b0f6ffff|call|0x6f157f90" + NL in NL + seqt + NL, "needle f90 st 0x6f1588db")
    check(NL + "a8|e823f3ffff|call|0x6f157c20" + NL in NL + seqt + NL, "needle c20 st 0x6f1588f8")
    check(NL + "76|e8e5f8ffff|call|0x6f1581b0" + NL in NL + seqt + NL, "needle 81b0 st 0x6f1588c6")
    got_jumps = [{"off": o, "st": 0x6F158850 + o, "mn": mn, "to": int(t, 16)}
                 for o, _h, mn, t in walk(0x6F158850)[0] if (mn in JCC or mn == "call") and t.startswith("0x")]
    check(got_jumps == P["jumps"], "needle jumps table %d entries" % len(P["jumps"]))
    jcc_only = [j for j in P["jumps"] if j["mn"] in JCC]
    check(len(jcc_only) == 3 and all(j["st"] < j["to"] for j in jcc_only), "needle jcc 3 branches all-forward (zero back-edge)")
    check(cstr(0x6F962FD0) == P["fmt"]["fd0"], "needle fmt 0x6f962fd0 TryEnter string readback")
    check(cstr(0x6F962F98) == P["fmt"]["f98"], "needle fmt 0x6f962f98 Enter string readback (R248 join)")
    check("TryEnter(%c)" in P["fmt"]["fd0"] and "Enter(%c)" in P["fmt"]["f98"], "needle fmt pair R/W slot")
    slots = import_slots()
    for k, v in P["iat"].items():
        check(slots[int(k, 16)] == v, "iat %s" % k)


def hx(v):
    return "0x%08x" % v


def render_summary():
    P = PIN
    B = P["bodies"]
    L = []
    A = L.append
    A("R256 RENDER-LOCKTAIL2-EV＝render 台账 R256＝R254 沿留①兑现（0x6f158920 壳上游 caller 谱·锁域窗·取证窗·零桥 capstone＋PE 直读·零新 REA job〔查库先行＝主面空洞成立：0x6f158920 全库仅 R254 注记二十九 census 侧记＝0x6f158710 唯一 caller 宿主自身·其上游进入通道全库零命中＝本窗钉出；join 基准＝R254 host_920 15B/6 既档＋R248 bodies:h850b 189B/69 既档＋R248 aux 带界双件；e0291 TryEnter 既档命中＝TryEnterCriticalSection 兼容垫域异面非本面〕）＝验证＝evidence/parsers/probe_render_locktail2_ev.py --write 双跑＋--check 复跑同哈希（sha256 见命令行输出·2 体全 SEQ＋aux 2 形＋census 11 通道＋needle 站级 11 组＋串读 2＋jumps 全表）＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零 crates＝全量未跑〔多窗口令〕。")
    A("主面＝**0x6f158920 壳上游 caller 谱（R254 沿留①就此闭合）＝五通道 census＝E8 恰 1 站 " + hx(P["census"]["e8_920"][0]) + "∈0x6f158850（h850b·off 0x7f）｜E9=0｜jcc=0｜dw_text=0｜dw_file=0＝单一调用方·纯代码通道＝caller 谱闭（1 站 1 宿主零 unresolved）**＝壳 own-body 15B/6 ret_cc1 rets[12] sha join R254 pin2 host_920 逐位恒等（cdecl 壳 `mov edx,[ebp+8]` 栈参透传→call 0x6f158710→pop ebp·ret 4）＝E9/jcc/dw 全零复钉。")
    A("宿主＝**0x6f158850（R248 命名 h850b·B 单元对称件）own-body 全 SEQ " + str(B["h_850b"]["size"]) + "B/" + str(B["h_850b"]["insns"]) + " ret_cc3 rets" + str(B["h_850b"]["rets"]) + " sha " + B["h_850b"]["sha"][:16] + "…＝sha+seq join R248 probe bodies:h850b 逐位恒等**（R248 调用谱站 {0x6f158864/0x6f1588ee→init块B 0x6f157f20·0x6f1588be→h900 0x6f157900}＋调试桩站 0x6f15889b 逐位 join）＝**语义定谳（新读法·新串钉 0x6f962fd0）＝CDebugOsRWLock::TryEnter 域宿主（B 单元 TryEnter 族）**＝串机读 `'" + P["fmt"]["fd0"] + "'`（R248 只钉 SEQ 未读串·本窗读出）＝与 R248 h700 Enter 串 0x6f962f98 `'" + P["fmt"]["f98"] + "'` 成对＝**双单元对称语义正名：A 单元＝Enter 族｜B 单元＝TryEnter 族**（e0291 既档 TryEnter 命中＝TryEnterCriticalSection 兼容垫异面·正名零冲突）＝**主径单遍零回边（jcc 全表恰 3 支全前向）**。")
    A("h850b 逐句＝头 push ebp/ebp=esp/push ecx/ebx/esi→esi=ecx(this)·[ebp-4]=this→`call [0x6f94e264]` GetCurrentThreadId（IAT join）→ebx=tid→`call 0x6f157f20` init块B（站 0x6f158864·R248 join）→edi=this+0xc→edx=tid·esi=[ebp+8](arg0)·ecx=edi→push esi→`call 0x6f157aa0` 读者2（站 0x6f158874）→test eax·==0→je 0x6f1588b3 主径头｜!=0→**断言桩** {ecx=0x57('W')·test esi·eax=0x52('R')·cmovne eax,ecx＝**{0x52,0x57} R/W 位形 join R248**（arg0 门：零=读·非零=写）→push eax→push [ebp-4](this)→push [ebp+0x10](arg2)→push [ebp+0xc](arg1)→push 0x6f962fd0→`call 0x6f0520f0` 断言打印（站 0x6f15889b·R248 join）→add esp,0x14＝5 参清理}→ecx=edi→`call 0x6f157e30` 过期扫描体B（站 0x6f1588a5）→[ebp+0x10]=0→jmp 0x6f1588c6 并径＝**主径（单遍）** {0x6f1588b3: push [ebp+0x10]→edx=tid·ecx=edi→push [ebp+0xc]·push esi→`call 0x6f157900` 宿主B2（站 0x6f1588be·R248 join）→[ebp+0x10]=eax→`call 0x6f1581b0` 垫（站 0x6f1588c6·aux join R248 13B/3）→ecx=[ebp-4](this)→push esi→**`call 0x6f158920` 壳（站 0x6f1588cf·本窗主面＝第三层获取确认经 cdecl 壳）**→test eax·!=0→ecx=[ebp+0x10]→`call 0x6f157f90`（站 0x6f1588db·aux join R248 19B/5）→pop edi/esi·eax=1→ret 0xc（rets[155]=off 0x9b·TryEnter 成功返真）｜==0→je 0x6f1588ee 尾支：`call 0x6f157f20` init块B（站 0x6f1588ee·R248 join）→push esi·edx=tid·ecx=edi→`call 0x6f157c20` 处置宿主B（站 0x6f1588f8）→`call 0x6f1581b0` 垫→pop edi/esi·xor eax,eax→ret 0xc（rets[186]=off 0xba·TryEnter 失败返假）}＝**arg0 双角色机读＝RW 旗（断言桩 cmovne 门）＋壳/第三层透传参（920 `mov edx,[ebp+8]`→710 支A edx 门）**。")
    A("二级谱＝**h850b 入向 E8/E9/jcc/dw_text/dw_file 五通道全零＝0x6f158920 上游链静态止于 h850b＝虚表槽间接驱动（活宿主·静态零进入通道）**＝E8=0 即 R248 既档『caller E8=0＝虚表槽零直调形』逐位 join·E9/jcc/dw_text/dw_file 四通道本窗补钉＝谱闭登记（谁调壳终点答：**唯一静态调用方＝h850b TryEnter 主径 off 0x7f·h850b 自身无静态进入通道＝间接驱动沿留**）＝aux 双件 {0x6f1581b0 13B/3 ret_cc3 rets[12]·0x6f157f90 19B/5 ret_cc13 rets[18]} shape join R248 aux 逐位恒等（own-body 逐句＝R248 沿留①域窗余件承原样不取）＝IAT 面 0x6f94e264=KERNEL32.dll!GetCurrentThreadId（头站机读）＝0x6f0520f0 断言打印原语（R248 既档 join）。")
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
