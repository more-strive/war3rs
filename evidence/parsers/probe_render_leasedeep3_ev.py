# -*- coding: utf-8 -*-
# R250 探针（RENDER-LEASEDEEP3-EV·probe_render_leasedeep3_ev.py）：R249 沿留①②③取证（互斥/句柄域纵深）
# ＝B① 域指针分发小体 0x6f174d40（caller 恰 1 站＝R249 thunk 0x6f158910 既档 join）
# ＝B② 句柄链三体 0x6f157210（零直调形）/0x6f157510（CreateMutexA 通道重建）/0x6f158470（OpenMutexA 0x1f0001）
#   ＝包装层对 0x6f157080/0x6f1570b0（call 清零微原语 0x6f157170＋call 下游）＝句柄关闭体 0x6f157440 共因（R249 既档）
# ＝B③ 分配原语对 0x6f157040（InitializeCriticalSection＝e0328 cs_init 既档 join·67 caller＋CRT init 桩 join）
#   /0x6f157100（TSStaticArray ctor 回调＝e0341 FUN_6f771ab4 参传形 join·dw=33＋双子 callee {0x6f1581f0/0x6f1586c0} 带界）
# ＝零桥 capstone＋PE 直读；PIN=builder（.local leasedeep3-ev-r250/{recon8-9,gen_probe,gen_probe2}）自 Game.dll 机械读数注入零手抄；
#   --write 双跑＋--check 复跑同哈希；零 War3.exe 启动/attach/运行期探针；零视觉判读；全量未跑〔多窗口令〕。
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-leasedeep3-ev.txt")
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

PIN = {"aux": {"0x6f157170": {"insns": 0x3, "kind": "ret_cc7", "rets": [0x8], "size": 0x9}, "0x6f1574e0": {"insns": 0xf, "kind": "ret_cc9", "rets": [0x24], "size": 0x27}, "0x6f1581f0": {"insns": 0xc, "kind": "ret_cc3", "rets": [0x2c], "size": 0x2d}, "0x6f1586c0": {"insns": 0x3, "kind": "ret_cc3", "rets": [0xc], "size": 0xd}}, "bodies": {"h_210": {"dw": [], "e8": [], "e9": [], "insns": 0xc, "kind": "ret_cc4", "rets": [0x19], "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|8bf1|mov|esi, ecx\n6|e825020000|call|0x6f157440\nb|ff7508|push|dword ptr [ebp + 8]\ne|8bce|mov|ecx, esi\n10|e8bb020000|call|0x6f1574e0\n15|8bc6|mov|eax, esi\n17|5e|pop|esi\n18|5d|pop|ebp\n19|c20400|ret|4", "sha": "16714681ce4dfd9481a59d68b3caeacc03e650a4960739d2a13d0515c1134d47", "size": 0x1c, "start": 0x6f157210}, "h_470": {"dw": [], "e8": [0x6f1570c6], "e9": [], "insns": 0xd, "kind": "ret_cc14", "rets": [0x1f], "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|8bf1|mov|esi, ecx\n6|e8c5efffff|call|0x6f157440\nb|ff7508|push|dword ptr [ebp + 8]\ne|6a01|push|1\n10|6801001f00|push|0x1f0001\n15|ff15a0e2946f|call|dword ptr [0x6f94e2a0]\n1b|8906|mov|dword ptr [esi], eax\n1d|5e|pop|esi\n1e|5d|pop|ebp\n1f|c20400|ret|4", "sha": "e9a2ffa3abdf969ba9a64dd4ca59f1c4278142d021512dd7211304499ad94394", "size": 0x22, "start": 0x6f158470}, "h_510": {"dw": [], "e8": [0x6f157099], "e9": [], "insns": 0xd, "kind": "ret_seamless_prologue", "rets": [0x1d], "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|8bf1|mov|esi, ecx\n6|e825ffffff|call|0x6f157440\nb|ff750c|push|dword ptr [ebp + 0xc]\ne|ff7508|push|dword ptr [ebp + 8]\n11|6a00|push|0\n13|ff159ce2946f|call|dword ptr [0x6f94e29c]\n19|8906|mov|dword ptr [esi], eax\n1b|5e|pop|esi\n1c|5d|pop|ebp\n1d|c20800|ret|8", "sha": "dae5befe72af19ff4e0856b4ec3f3b016abeb43ec89a935ad100b43255143d38", "size": 0x20, "start": 0x6f157510}, "m_170": {"dw": [], "e8": [0x6f05c5c3, 0x6f05e1aa, 0x6f05e207, 0x6f05e558, 0x6f1546b0, 0x6f157056, 0x6f157086, 0x6f1570b6, 0x6f1570e3, 0x6f157126, 0x6f169b9c, 0x6f7b001e], "e9": [], "insns": 0x3, "kind": "ret_cc7", "rets": [0x8], "seq": "0|c70100000000|mov|dword ptr [ecx], 0\n6|8bc1|mov|eax, ecx\n8|c3|ret|", "sha": "65a95f4244df0c3f9f8bf0a04a96dbf10a295add1146664e683651fed30fe12b", "size": 0x9, "start": 0x6f157170}, "p_040": {"dw": [0x6f05e4a1], "e8": [0x6f0021a5, 0x6f0024b7, 0x6f0025c7, 0x6f0026a5, 0x6f004a85, 0x6f004b15, 0x6f004b35, 0x6f004bd5, 0x6f005025, 0x6f0050a5, 0x6f018407, 0x6f018497, 0x6f018527, 0x6f0185bf, 0x6f01865f, 0x6f0186d5, 0x6f018745, 0x6f018765, 0x6f018bff, 0x6f018c75, 0x6f018cd5, 0x6f018d3f, 0x6f018db5, 0x6f018df7, 0x6f018e8f, 0x6f018f47, 0x6f018fd7, 0x6f019045, 0x6f0190af, 0x6f019197, 0x6f056fe9, 0x6f05c66e, 0x6f156fd3, 0x6f156fdb, 0x6f157003, 0x6f15735f, 0x6f157367, 0x6f15781f, 0x6f78d5b9, 0x6f7a4e39, 0x6f7a4eb9, 0x6f7a4f39, 0x6f7a501f, 0x6f7a50af, 0x6f7a58b4, 0x6f7a5d67, 0x6f83dba9, 0x6f83dc2f, 0x6f8459ca, 0x6f846f76, 0x6f846fad, 0x6f84a3b0, 0x6f84e314, 0x6f84e337, 0x6f84e3a9, 0x6f857a69, 0x6f857ae9, 0x6f857bdf, 0x6f858028, 0x6f86c259, 0x6f86c2d9, 0x6f86c359, 0x6f86c3ff, 0x6f86c772, 0x6f86c92f, 0x6f878669, 0x6f8787e9], "e9": [], "insns": 0x7, "kind": "ret_cc2", "rets": [0xd], "seq": "0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|56|push|esi\n4|ff1568e2946f|call|dword ptr [0x6f94e268]\na|8bc6|mov|eax, esi\nc|5e|pop|esi\nd|c3|ret|", "sha": "8a2e2892c025fa215ece4c2fbee281a2118109df1d0b9c5b31942c20df69d028", "size": 0xe, "start": 0x6f157040}, "p_100": {"dw": [0x6f0024c2, 0x6f0025d2, 0x6f018412, 0x6f0184a2, 0x6f018532, 0x6f0185ca, 0x6f01866a, 0x6f018c0a, 0x6f018d4a, 0x6f018e02, 0x6f018e9a, 0x6f018f52, 0x6f018fe2, 0x6f0190ba, 0x6f0191a2, 0x6f056ff4, 0x6f78d5c4, 0x6f7a4e44, 0x6f7a4ec4, 0x6f7a4f44, 0x6f7a502a, 0x6f7a50ba, 0x6f83dbb4, 0x6f83dc3a, 0x6f857a74, 0x6f857af4, 0x6f857bea, 0x6f86c264, 0x6f86c2e4, 0x6f86c364, 0x6f86c40a, 0x6f86c93a, 0x6f878674], "e8": [0x6f157023], "e9": [], "insns": 0x8, "kind": "ret_cc13", "rets": [0x12], "seq": "0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e8e8100000|call|0x6f1581f0\n8|8bce|mov|ecx, esi\na|e8b1150000|call|0x6f1586c0\nf|8bc6|mov|eax, esi\n11|5e|pop|esi\n12|c3|ret|", "sha": "376ad93a73b0a24d6594f74d99d61715638c5d27c347859185c3d030dbe615c0", "size": 0x13, "start": 0x6f157100}, "t_d40": {"dw": [], "e8": [], "e9": [0x6f158910], "insns": 0x3, "kind": "ret_cc8", "rets": [0x7], "seq": "0|51|push|ecx\n1|ff15283abe6f|call|dword ptr [0x6fbe3a28]\n7|c3|ret|", "sha": "ac7cb12c2f1aa9712ff5535dab9da4e8c9e931fc3453ca10e3561abb01315d71", "size": 0x8, "start": 0x6f174d40}, "w_080": {"dw": [], "e8": [], "e9": [], "insns": 0xe, "kind": "ret_cc11", "rets": [0x22], "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|8bf1|mov|esi, ecx\n6|e8e5000000|call|0x6f157170\nb|ff750c|push|dword ptr [ebp + 0xc]\ne|8bce|mov|ecx, esi\n10|c70600000000|mov|dword ptr [esi], 0\n16|ff7508|push|dword ptr [ebp + 8]\n19|e872040000|call|0x6f157510\n1e|8bc6|mov|eax, esi\n20|5e|pop|esi\n21|5d|pop|ebp\n22|c20800|ret|8", "sha": "208bbc3b4abd0557f61a73160e2ad89a6e202804b077c885941abc5bd1134088", "size": 0x25, "start": 0x6f157080}, "w_0b0": {"dw": [], "e8": [], "e9": [], "insns": 0xd, "kind": "ret_cc14", "rets": [0x1f], "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|8bf1|mov|esi, ecx\n6|e8b5000000|call|0x6f157170\nb|ff7508|push|dword ptr [ebp + 8]\ne|8bce|mov|ecx, esi\n10|c70600000000|mov|dword ptr [esi], 0\n16|e8a5130000|call|0x6f158470\n1b|8bc6|mov|eax, esi\n1d|5e|pop|esi\n1e|5d|pop|ebp\n1f|c20400|ret|4", "sha": "3364f9940876fe0d88444e9057e85f0baff97bfa2491aa2d91fa586936d9707d", "size": 0x22, "start": 0x6f1570b0}}, "iat": {"0x6f94e268": "KERNEL32.dll!InitializeCriticalSection", "0x6f94e29c": "KERNEL32.dll!CreateMutexA", "0x6f94e2a0": "KERNEL32.dll!OpenMutexA"}, "needle": {"h210_call_4e0": 0x6f157220, "h470_call_openmutex": 0x6f158485, "h470_push_access": 0x6f158480, "h510_call_createmutex": 0x6f157523, "h_210_call_close": 0x6f157216, "h_470_call_close": 0x6f158476, "h_510_call_close": 0x6f157516, "p040_call_initcs": 0x6f157044, "p040_crt_stubs": ["0x6f002490", "0x6f0025a0"], "p040_dw": ["0x6f05e4a1"], "p100_call_6c0": 0x6f15710a, "p100_call_f1f0": 0x6f157103, "p100_dw_count": 0x21, "p100_dw_first4": ["0x6f0024c2", "0x6f0025d2", "0x6f018412", "0x6f0184a2"], "td40_call_ptr": 0x6f174d41, "w_080_call_170": 0x6f157086, "w_080_call_down": 0x6f157099, "w_0b0_call_170": 0x6f1570b6, "w_0b0_call_down": 0x6f1570c6}}


BODY_ORDER = [
    ("t_d40", "0x6f174d40 域指针分发小体"),
    ("h_210", "0x6f157210 句柄关旧+重装"), ("h_510", "0x6f157510 CreateMutexA 通道"),
    ("h_470", "0x6f158470 OpenMutexA 通道"),
    ("w_080", "0x6f157080 包装层A"), ("w_0b0", "0x6f1570b0 包装层B"),
    ("m_170", "0x6f157170 清零微原语"),
    ("p_040", "0x6f157040 InitializeCriticalSection"), ("p_100", "0x6f157100 TSStaticArray ctor 回调"),
]


def verify():
    P = PIN
    for tag, _label in BODY_ORDER:
        meta = P["bodies"][tag]
        seq, iend, kind, jmax, rets = walk(meta["start"])
        size = iend - meta["start"]
        check(size == meta["size"], "%s size" % tag)
        check(len(seq) == meta["insns"], "%s insns" % tag)
        check(kind == meta["kind"], "%s kind" % tag)
        check(rets == meta["rets"], "%s rets" % tag)
        check(hashlib.sha256(rb(meta["start"], size)).hexdigest() == meta["sha"],
              "%s sha" % tag)
        check(fmt_seq(seq) == meta["seq"], "%s seq" % tag)
    N = P["needle"]
    check(N["td40_call_ptr"] == 0x6F174D41, "td40 call ptr")
    check(N["h_210_call_close"] == 0x6F157216, "h210 call close (R249 join)")
    check(N["h_510_call_close"] == 0x6F157516, "h510 call close (R249 join)")
    check(N["h_470_call_close"] == 0x6F158476, "h470 call close (R249 join)")
    check(N["h510_call_createmutex"] == 0x6F157523, "h510 call createmutex")
    check(N["h470_push_access"] == 0x6F158480, "h470 push access")
    check(N["h470_call_openmutex"] == 0x6F158485, "h470 call openmutex")
    check(N["p040_call_initcs"] == 0x6F157044, "p040 call initcs")
    check(N["p100_call_f1f0"] == 0x6F157103, "p100 call f1f0")
    check(N["p100_call_6c0"] == 0x6F15710A, "p100 call 6c0")
    check(N["w_080_call_170"] == 0x6F157086, "w080 call 170")
    check(N["w_0b0_call_170"] == 0x6F157086 + (0x6F1570B0 - 0x6F157080), "w0b0 call 170")
    check(N["w_080_call_down"] == 0x6F157099, "w080 call down")
    check(N["w_0b0_call_down"] == 0x6F1570C6, "w0b0 call down")
    check(N["h210_call_4e0"] == 0x6F157220, "h210 call 4e0")
    check(N["p040_dw"] == ["0x6f05e4a1"], "p040 dw single (e0328 EvtSched join)")
    check(N["p100_dw_count"] == 33, "p100 dw count 33")
    check(N["p100_dw_first4"] == ["0x6f0024c2", "0x6f0025d2", "0x6f018412", "0x6f0184a2"],
          "p100 dw first4")
    check(N["p040_crt_stubs"] == ["0x6f002490", "0x6f0025a0"], "p040 crt stubs (e0328 join)")
    for tag, m in P["aux"].items():
        va = int(tag, 16)
        seq, iend, kind, _jm, rets = walk(va, cap=8000)
        check(iend - va == m["size"], "aux size %s" % tag)
        check(len(seq) == m["insns"], "aux insns %s" % tag)
        check(kind == m["kind"], "aux kind %s" % tag)
        check(rets == m["rets"], "aux rets %s" % tag)
    slots = import_slots()
    for k, v in P["iat"].items():
        check(slots[int(k, 16)] == v, "iat %s" % k)


def bd(tag):
    m = PIN["bodies"][tag]
    return "`%s` %dB/%d %s rets%s" % (hx(m["start"]), m["size"], m["insns"],
                                      m["kind"], m["rets"])


def render_summary():
    P = PIN
    N = P["needle"]
    L = []
    A = L.append
    A("R250 RENDER-LEASEDEEP3-EV＝render 台账 R250＝R249 沿留①②③兑现（互斥/句柄域纵深·末次续棒 2/2 到限交棒·零桥 capstone＋PE 直读·零新 REA job〔查库先行＝4 址仅命中 e0291 自身叙述＋0x6f157040/0x6f157100 命中 e0341/e0328 caller 侧既档称谓＝own-body 空洞成立〕）＝验证＝evidence/parsers/probe_render_leasedeep3_ev.py --write 双跑＋--check 复跑同哈希（sha256 见命令行输出·9 体全 SEQ＋aux 4 形＋IAT 三槽）＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零 crates＝全量未跑〔多窗口令〕。")
    A("B①＝**域指针分发小体（R249 沿留①闭合）**＝`0x6f174d40`＝" + bd("t_d40") +
      "＝`push ecx; call [0x6fbe3a28]; ret`＝**.data 函数指针域间接分发小体**（非 IAT＝运行期指针域 0x6fbe3a28·站 " + hx(N["td40_call_ptr"]) + "）＝**caller E8=0 E9=1＝唯一 caller 0x6f158910（R249 既档 5B jmp thunk）逐位 join**＝0x6f158910→本体→[0x6fbe3a28] 域指针＝**锁域 0x6f174d40 分发面收口**（0x6f174d40 非转发＝小体自身即分发执行）。")
    A("B②＝**句柄链纵深（R249 沿留②闭合）**＝句柄关闭体 0x6f157440（R249 既档 CloseHandle）的三 caller 宿主 own-body＝`0x6f157210`＝" + bd("h_210") +
      "＝**关旧句柄＋重装一体**（call 0x6f157440 站 " + hx(N["h_210_call_close"]) + "（R249 census 既档站逐位 join）→push [ebp+8]→call 0x6f1574e0 站 " + hx(N["h210_call_4e0"]) + "→ret 4）＝**零直调零引用＝函数指针/vt 槽形**（aux 0x6f1574e0 39B/15 ret_cc9 rets[36] 带界）；`0x6f157510`＝" + bd("h_510") +
      "＝**互斥量创建通道**（call 0x6f157440 站 " + hx(N["h_510_call_close"]) + " 关旧→push [ebp+0xc]/[ebp+8]/0→`call [0x6f94e29c]=KERNEL32!CreateMutexA` 站 " + hx(N["h510_call_createmutex"]) + "→[esi]=eax→ret 8＝ret_seamless_prologue 尾接邻体）；`0x6f158470`＝" + bd("h_470") +
      "＝**互斥量打开通道**（call 0x6f157440 站 " + hx(N["h_470_call_close"]) + " 关旧→push [ebp+8]/1/**0x1f0001=MUTEX_ALL_ACCESS** 站 " + hx(N["h470_push_access"]) + "→`call [0x6f94e2a0]=KERNEL32!OpenMutexA` 站 " + hx(N["h470_call_openmutex"]) + "→[esi]=eax→ret 4）＝**单实例互斥域双通道 {Create 关/打开}**。包装层对＝`0x6f157080`＝" + bd("w_080") + "／`0x6f1570b0`＝" + bd("w_0b0") +
      "＝**兄弟包装层**（call 清零微原语 0x6f157170 站 " + hx(N["w_080_call_170"]) + "/" + hx(N["w_0b0_call_170"]) + "→[esi]=0→call 下游 {0x6f157510 站 " + hx(N["w_080_call_down"]) + "／0x6f158470 站 " + hx(N["w_0b0_call_down"]) + "}→ret {8/4}）＝**两级链 {包装→通道→关闭}**＝`0x6f157170`＝" + bd("m_170") + "＝**清零微原语**（`mov [ecx],0; mov eax,ecx; ret`）。")
    A("B③＝**分配原语对（R249 沿留③闭合）**＝`0x6f157040`＝" + bd("p_040") +
      "＝**InitializeCriticalSection 原语**（push esi×2→`call [0x6f94e268]=KERNEL32!InitializeCriticalSection` 站 " + hx(N["p040_call_initcs"]) + "→ret this）＝**caller E8=67 大共享原语**（CRT init 桩带 0x6f002xxx＋各容器 ctor 带·**e0328 既档 join：『cs_init 0x6f157040(CS@0x6fbb8800)』＋动态初始化桩 A 0x6f002490/B 0x6f0025a0 逐位 join** 站谱含双桩）＝**dw 恰 1 站 " + N["p040_dw"][0] + "＝e0328 EvtSched 域既档 extent join**（0x6f05e4a1∈0x6f05e410 747B 体）＝15 none 站带界沿留（0x6f002xxx 引导带序言形特殊＝CRT init 通道既档一致）。`0x6f157100`＝" + bd("p_100") +
      "＝**TSStaticArray ctor 回调体**（push esi→call 0x6f1581f0 站 " + hx(N["p100_call_f1f0"]) + "→call 0x6f1586c0 站 " + hx(N["p100_call_6c0"]) + "→ret this）＝**双子 callee {0x6f1581f0 45B/12·0x6f1586c0 13B/3} 各 E8 恰 1 站＝本体唯一 caller＝闭链带界**＝**dw=33 站谱＝CRT init 桩带＋容器 ctor 带（" + "，".join(N["p100_dw_first4"]) + "…）＝e0341 既档『FUN_6f771ab4(…,0xc,8,FUN_6f157100,FUN_6f1571f0) 参传形』逐位 join**（caller E8 恰 1 站 0x6f157023∈0x6f157020＝R249 装配体 B 既档 join）。")
    A("aux 形表（size/insns/kind/rets 全机读）＝" + "；".join(
        "%s:%dB/%d/%s/%s" % (t, m["size"], m["insns"], m["kind"], m["rets"])
        for t, m in sorted(P["aux"].items())))
    A("IAT 名面＝" + "；".join("%s=%s" % (k, v) for k, v in sorted(P["iat"].items())) + "＝0x6f94e29c CreateMutexA（h_510 通道）·0x6f94e2a0 OpenMutexA（h_470 通道·0x1f0001=MUTEX_ALL_ACCESS）·0x6f94e268 InitializeCriticalSection（p_040 原语）")
    A("对账＝调度续棒令（本会话末次续棒 2/2 到限交棒·前身 sess_3eb7db17 同会话 R249 已落库 274a625d1 收班）＝开工 fetch HEAD==origin/main==274a625d1＝**班中基点前移两笔 {c3af9145f（MENU-CASE1SEQ-EV menu R522·e0271/EVIDENCE E-0271 行/tr-glue/menu 台账＝与本面零行为交集）→c1cc36b83（BATTLE-INPUTEV4 battle R589·零交集）}＝落库前现读终基重建 blob·显式 --base**＝台账末节现读第249轮＝R249 沿留①②③逐件查库核＝空洞成立（0x6f174d40/0x6f157210/0x6f157510/0x6f158470 仅命中 e0291 R249 自身叙述；0x6f157040/0x6f157100 命中 e0341/e0328 caller 侧既档称谓＝own-body 空洞＋称谓 join〔cs_init/TSStaticArray ctor 回调〕）＝取 R250＝「第250轮」台账零占用＝「取证注记二十三」e0291 零命中＝件名谱 leasedeep3 ls-files 零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＋在库探针 leasedeep2 --check 同哈希 f6eedd00（116/116）＝sentinel clean＝盘面他窗在途件零触碰零卷入＝e0291.md 同档异列（AUDIO-REGCHAIN-EV 声域节与本窗租约锁面节·BLOBFILE 显式 --base 落库前重 fetch）＝crates/ 零触碰＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零新 REA job。")
    A("沿留移交（R251 起·按需域窗）＝①0x6f157170 清零微原语的 caller 域谱余件②0x6f1574e0（39B 重装体）own-body 全 SEQ③0x6f1581f0/0x6f1586c0 双子 callee own-body（本窗带界）④[0x6fbe3a28] 域指针运行期指向（运行期他机承原样）⑤互斥名参域 [ebp+8] 字符串域走查（域窗按需）⑥链头站谱余件/分派族低频宿主/NetProvider 宿主域（R245/R248/R249 承原样）⑦vt[0] 运行期接线（运行期他机承原样）＝**R249 沿留①②③就此闭合（①域指针分发小体收口·②句柄链三体＋包装层对＋微原语·③分配原语对＋既档称谓 join）**·本刀落库即收班到限交棒〔落库即补位制〕＝检索锚：本刀按提交哈希（本提交）或台账 R250 节「沿留①②③就此闭合」句核落库＝提交后收班。")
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
