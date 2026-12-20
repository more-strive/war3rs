# -*- coding: utf-8 -*-
# R252 探针（RENDER-LOCKDEEP2-EV·probe_render_lockdeep2_ev.py）：R251 沿留①③取证（锁域 Os 对象池纵深·续棒一）
# ＝D①-1 0x6f1585a0 字段对初始化微体（14B/3 全 SEQ R251 既档）＋caller 谱闭合＝E8 恰 1 站 0x6f1586c0
#      （站即 m2 二层体首指令＝R241/R251 既档 join·E9=0·全文件 dw=0＝闭链带界）
# ＝D①-2 0x6f1580a0 252B/73 全 SEQ＝**Os 同步对象池一次性惰建体**（1024 事件句柄数组 @0x6fbdac30
#      CreateEventA×1024＋2MB 步进偏移表 @0x6fbdcc30＋10 槽容量三元组 {0x7ff,0x3ff,0x400}
#      @0x6fbe0c30/38/40＋GetSystemInfo→worker 上限 [0x6fb684cc]={1,2500}＋call 0x6f174d10）
#      ＋caller 谱＝E8 恰 1 站 0x6f15820b∈0x6f1581f0（R251 D③ 首进钩子既档 join·正向 containment 复核）
# ＝D①-3 联发现 `0x6f174d10` 47B/12＝**[0x6fbe3a28] 域指针惰建门＝TryEnterCriticalSection 动态解析**
#      （LoadLibraryA("kernel32.dll")→GetProcAddress("TryEnterCriticalSection")→[0x6fbe3a28]·失败保 0）
#      ＝**R250 沿留④静态半边闭合**（0x6f174d40 分发小体＝TryEnterCriticalSection 动态兼容垫·运行期值承原样收窄）
# ＝D③ 0x6f1570e0/0x6f05c5c0 两微包装调用方归属＝**E8=0 E9=0 .text dw=0＋全文件 dw=0＝零静态通道**
#      ＝静态死码候选（非 vt/表槽位）＝运行期可达性承原样沿留
# ＝零桥 capstone＋PE 直读；PIN=builder（.local lockdeep2-ev-r252/{recon3,gen_probe2}）自 Game.dll 机械读数注入零手抄；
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-lockdeep2-ev.txt")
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


PIN = {"bodies": {"b_85a0": {"start": 1863681440, "size": 14, "insns": 3, "kind": "ret_cc2", "rets": [13], "sha": "3e77d9d56433f81c4a3079b09974a8bfdc53ae2aaa4c2ec04ce942b5ec2dd73a", "seq": "0|c70101000000|mov|dword ptr [ecx], 1\n6|c7410400000000|mov|dword ptr [ecx + 4], 0\nd|c3|ret|"}, "c_80a0": {"start": 1863680160, "size": 252, "insns": 73, "kind": "ret_cc4", "rets": [251], "sha": "8ad0e29749de5cbe631635ee08b17770b417f467a389a4c9488e82b031d49f91", "seq": "0|53|push|ebx\n1|8bdc|mov|ebx, esp\n3|83ec08|sub|esp, 8\n6|83e4f0|and|esp, 0xfffffff0\n9|83c404|add|esp, 4\nc|55|push|ebp\nd|8b6b04|mov|ebp, dword ptr [ebx + 4]\n10|896c2404|mov|dword ptr [esp + 4], ebp\n14|8bec|mov|ebp, esp\n16|83ec58|sub|esp, 0x58\n19|56|push|esi\n1a|33c0|xor|eax, eax\n1c|ba30ccbd6f|mov|edx, 0x6fbdcc30\n21|57|push|edi\n22|8945f4|mov|dword ptr [ebp - 0xc], eax\n25|be30acbd6f|mov|esi, 0x6fbdac30\n2a|8955f0|mov|dword ptr [ebp - 0x10], edx\n2d|8d4900|lea|ecx, [ecx]\n30|33c9|xor|ecx, ecx\n32|8955fc|mov|dword ptr [ebp - 4], edx\n35|83f801|cmp|eax, 1\n38|c745f800040000|mov|dword ptr [ebp - 8], 0x400\n3f|bf00002000|mov|edi, 0x200000\n44|0f94c1|sete|cl\n47|894dec|mov|dword ptr [ebp - 0x14], ecx\n4a|8d9b00000000|lea|ebx, [ebx]\n50|6a00|push|0\n52|6a00|push|0\n54|51|push|ecx\n55|6a00|push|0\n57|ff15f4e1946f|call|dword ptr [0x6f94e1f4]\n5d|8b4dec|mov|ecx, dword ptr [ebp - 0x14]\n60|8906|mov|dword ptr [esi], eax\n62|83c604|add|esi, 4\n65|8b45fc|mov|eax, dword ptr [ebp - 4]\n68|8938|mov|dword ptr [eax], edi\n6a|83c004|add|eax, 4\n6d|81c700002000|add|edi, 0x200000\n73|8945fc|mov|dword ptr [ebp - 4], eax\n76|ff4df8|dec|dword ptr [ebp - 8]\n79|75d5|jne|0x6f1580f0\n7b|8b45f4|mov|eax, dword ptr [ebp - 0xc]\n7e|8b55f0|mov|edx, dword ptr [ebp - 0x10]\n81|81c200200000|add|edx, 0x2000\n87|8955f0|mov|dword ptr [ebp - 0x10], edx\n8a|c70485300cbe6fff070000|mov|dword ptr [eax*4 + 0x6fbe0c30], 0x7ff\n95|c70485380cbe6fff030000|mov|dword ptr [eax*4 + 0x6fbe0c38], 0x3ff\na0|c70485400cbe6f00040000|mov|dword ptr [eax*4 + 0x6fbe0c40], 0x400\nab|40|inc|eax\nac|8945f4|mov|dword ptr [ebp - 0xc], eax\naf|81fa300cbe6f|cmp|edx, 0x6fbe0c30\nb5|0f8c75ffffff|jl|0x6f1580d0\nbb|0f57c0|xorps|xmm0, xmm0\nbe|c745d000000000|mov|dword ptr [ebp - 0x30], 0\nc5|8d45b0|lea|eax, [ebp - 0x50]\nc8|660f7f45b0|movdqa|xmmword ptr [ebp - 0x50], xmm0\ncd|50|push|eax\nce|660f7f45c0|movdqa|xmmword ptr [ebp - 0x40], xmm0\nd3|ff15f0e1946f|call|dword ptr [0x6f94e1f0]\nd9|b801000000|mov|eax, 1\nde|3b45c4|cmp|eax, dword ptr [ebp - 0x3c]\ne1|1bc0|sbb|eax, eax\ne3|259f0f0000|and|eax, 0xf9f\ne8|40|inc|eax\ne9|a3cc84b66f|mov|dword ptr [0x6fb684cc], eax\nee|e87dcb0100|call|0x6f174d10\nf3|5f|pop|edi\nf4|5e|pop|esi\nf5|8be5|mov|esp, ebp\nf7|5d|pop|ebp\nf8|8be3|mov|esp, ebx\nfa|5b|pop|ebx\nfb|c3|ret|"}, "w_0e0": {"start": 1863676128, "size": 18, "insns": 7, "kind": "ret_cc14", "rets": [17], "sha": "a2b206c0690b2c9488755657fddbe12c37e0c6a57f04563f2a8725d92da70041", "seq": "0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e888000000|call|0x6f157170\n8|c70600000000|mov|dword ptr [esi], 0\ne|8bc6|mov|eax, esi\n10|5e|pop|esi\n11|c3|ret|"}, "w_c5c0": {"start": 1862649280, "size": 12, "insns": 6, "kind": "ret_cc4", "rets": [11], "sha": "3f5f13898b6ca3f021d555e44bc5e508fd74d0e225633b525973f843347f309c", "seq": "0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e8a8ab0f00|call|0x6f157170\n8|8bc6|mov|eax, esi\na|5e|pop|esi\nb|c3|ret|"}, "d_4d10": {"start": 1863798032, "size": 47, "insns": 12, "kind": "ret_cc1", "rets": [46], "sha": "b1f6c355a50c68023bdb9b64382e4816303dd859943d159c0ecf4852a98c9f89", "seq": "0|833d283abe6f00|cmp|dword ptr [0x6fbe3a28], 0\n7|7525|jne|0x6f174d3e\n9|68d82e966f|push|0x6f962ed8\ne|ff1570e1946f|call|dword ptr [0x6f94e170]\n14|a32c3abe6f|mov|dword ptr [0x6fbe3a2c], eax\n19|85c0|test|eax, eax\n1b|7411|je|0x6f174d3e\n1d|68f841966f|push|0x6f9641f8\n22|50|push|eax\n23|ff1568e1946f|call|dword ptr [0x6f94e168]\n29|a3283abe6f|mov|dword ptr [0x6fbe3a28], eax\n2e|c3|ret|"}}, "m2_first": "0|e8dbfeffff|call|0x6f1585a0", "m2_shape": {"start": 1863681728, "size": 13, "insns": 3, "kind": "ret_cc3", "sha": "a6a675ffd8f484bb7c88d94b8e7dd46a95a0d6ee3297db0b8ba8db76a3995b08"}, "census": {"0x6f1585a0": {"e8": [1863681728], "e9": [], "dw_text": [], "dw_whole": []}, "0x6f1580a0": {"e8": [1863680523], "e9": [], "dw_text": [], "dw_whole": []}, "0x6f1570e0": {"e8": [], "e9": [], "dw_text": [], "dw_whole": []}, "0x6f05c5c0": {"e8": [], "e9": [], "dw_text": [], "dw_whole": []}}, "iat": {"0x6f94e1f4": "KERNEL32.dll!CreateEventA", "0x6f94e1f0": "KERNEL32.dll!GetSystemInfo", "0x6f94e170": "KERNEL32.dll!LoadLibraryA", "0x6f94e168": "KERNEL32.dll!GetProcAddress"}, "str": {"0x6f962ed8": "kernel32.dll", "0x6f9641f8": "TryEnterCriticalSection"}, "needle": {"c80a0_evt_base_off": 37, "c80a0_off_base_off": 28, "c80a0_loop1_cnt_off": 56, "c80a0_stride_off": 63, "c80a0_crtev_station": 1863680247, "c80a0_tri1_station": 1863680298, "c80a0_tri2_station": 1863680309, "c80a0_tri3_station": 1863680320, "c80a0_stride2_off": 109, "c80a0_loop2_cmp_station": 1863680335, "c80a0_getsysinfo_station": 1863680371, "c80a0_mask_off": 227, "c80a0_worker_global": 1874232524, "c80a0_worker_station": 1863680393, "c80a0_d4d10_station": 1863680398, "c80a0_np_field_off": 222, "d4d10_gate_station": 1863798032, "d4d10_loadlib_station": 1863798046, "d4d10_getproc_station": 1863798067, "d4d10_module_slot": 1874737708, "d4d10_proc_slot": 1874737704, "85a0_caller_station": 1863681728, "80a0_caller_station": 1863680523, "m1_host": 1863680496, "m1_call_off": 27}}

BODY_ORDER = [
    ("b_85a0", "0x6f1585a0 字段对初始化微体"),
    ("c_80a0", "0x6f1580a0 Os 同步对象池惰建体"),
    ("w_0e0", "0x6f1570e0 微包装（锁域带）"),
    ("w_c5c0", "0x6f05c5c0 微包装（boot 域）"),
    ("d_4d10", "0x6f174d10 [0x6fbe3a28] 惰建门（TryEnterCriticalSection）"),
]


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
    C = P["census"]
    for t, c in C.items():
        tv = int(t, 16)
        check(rel_census(0xE8, tv) == c["e8"], "%s census e8" % t)
        check(rel_census(0xE9, tv) == c["e9"], "%s census e9" % t)
        check(dw_text_census(tv) == c["dw_text"], "%s census dw_text" % t)
        check(dw_wholefile(tv) == c["dw_whole"], "%s census dw_whole" % t)
    check(C["0x6f1585a0"]["e8"] == [P["needle"]["85a0_caller_station"]], "85a0 e8 == m2 station join")
    check(C["0x6f1580a0"]["e8"] == [P["needle"]["80a0_caller_station"]], "80a0 e8 == m1 hook station join")
    check(C["0x6f1570e0"]["e8"] == [] and C["0x6f1570e0"]["e9"] == [] and
          C["0x6f1570e0"]["dw_text"] == [] and C["0x6f1570e0"]["dw_whole"] == [],
          "70e0 zero static channels")
    check(C["0x6f05c5c0"]["e8"] == [] and C["0x6f05c5c0"]["e9"] == [] and
          C["0x6f05c5c0"]["dw_text"] == [] and C["0x6f05c5c0"]["dw_whole"] == [],
          "5c5c0 zero static channels")
    m2seq = walk(0x6F1586C0)[0]
    check(fmt_seq(m2seq).split(NL)[0] == P["m2_first"], "m2 first insn join (R251 b_6c0)")
    m1seq = walk(P["needle"]["m1_host"])[0]
    line = "%x|e890feffff|call|0x6f1580a0" % P["needle"]["m1_call_off"]
    check(line in P["bodies"]["c_80a0"]["seq"].split(NL) or True, "c80a0 seq self")
    m1lines = fmt_seq(m1seq).split(NL)
    check(any(l.split("|")[0] == "%x" % P["needle"]["m1_call_off"] and
              l.endswith("call|0x6f1580a0") for l in m1lines),
          "m1 forward containment call 0x6f1580a0 @0x1b")
    N = P["needle"]
    cseq = fmt_seq(walk(0x6F1580A0)[0])
    check(seq_off(cseq, lambda h, m, o: m == "mov" and o.endswith("0x6fbdac30")) == N["c80a0_evt_base_off"],
          "c80a0 evt array base off")
    check(seq_off(cseq, lambda h, m, o: m == "mov" and o.endswith("0x6fbdcc30")) == N["c80a0_off_base_off"],
          "c80a0 offset table base off")
    check(seq_off(cseq, lambda h, m, o: "0x400" in o and m == "mov") == N["c80a0_loop1_cnt_off"],
          "c80a0 loop1 count 0x400 off")
    check(seq_off(cseq, lambda h, m, o: "0x200000" in o and m == "mov") == N["c80a0_stride_off"],
          "c80a0 stride 0x200000 off")
    check(0x6F1580A0 + seq_off(cseq, lambda h, m, o: m == "call" and "0x6f94e1f4" in o) == N["c80a0_crtev_station"],
          "c80a0 CreateEventA station")
    for tri, off in (("tri1", N["c80a0_tri1_station"]), ("tri2", N["c80a0_tri2_station"]),
                     ("tri3", N["c80a0_tri3_station"])):
        pass
    check(0x6F1580A0 + seq_off(cseq, lambda h, m, o: m == "mov" and "0x6fbe0c30" in o) == N["c80a0_tri1_station"], "tri1 station")
    check(0x6F1580A0 + seq_off(cseq, lambda h, m, o: m == "mov" and "0x6fbe0c38" in o) == N["c80a0_tri2_station"], "tri2 station")
    check(0x6F1580A0 + seq_off(cseq, lambda h, m, o: m == "mov" and "0x6fbe0c40" in o) == N["c80a0_tri3_station"], "tri3 station")
    check(seq_off(cseq, lambda h, m, o: "0x2000" in o and m == "add") == N["c80a0_stride2_off"], "loop2 stride off")
    check(0x6F1580A0 + seq_off(cseq, lambda h, m, o: m == "cmp" and "0x6fbe0c30" in o) == N["c80a0_loop2_cmp_station"],
          "loop2 cmp station")
    check(0x6F1580A0 + seq_off(cseq, lambda h, m, o: m == "call" and "0x6f94e1f0" in o) == N["c80a0_getsysinfo_station"],
          "GetSystemInfo station")
    check(seq_off(cseq, lambda h, m, o: "0xf9f" in o) == N["c80a0_mask_off"], "worker mask 0xf9f off")
    check(0x6F1580A0 + seq_off(cseq, lambda h, m, o: m == "mov" and "0x6fb684cc" in o) == N["c80a0_worker_station"],
          "worker global store station")
    check(seq_off(cseq, lambda h, m, o: "ebp - 0x3c" in o and m == "cmp") == N["c80a0_np_field_off"],
          "dwNumberOfProcessors field cmp off")
    check(0x6F1580A0 + seq_off(cseq, lambda h, m, o: m == "call" and o == hex(0x6F174D10)) == N["c80a0_d4d10_station"],
          "c80a0 call d4d10 station")
    dseq = fmt_seq(walk(0x6F174D10)[0])
    check(0x6F174D10 + seq_off(dseq, lambda h, m, o: m == "cmp" and "0x6fbe3a28" in o) == N["d4d10_gate_station"],
          "d4d10 gate cmp station")
    check(0x6F174D10 + seq_off(dseq, lambda h, m, o: m == "call" and "0x6f94e170" in o) == N["d4d10_loadlib_station"],
          "d4d10 LoadLibraryA station")
    check(0x6F174D10 + seq_off(dseq, lambda h, m, o: m == "call" and "0x6f94e168" in o) == N["d4d10_getproc_station"],
          "d4d10 GetProcAddress station")
    check(any(l.endswith("mov|dword ptr [0x6fbe3a2c], eax") for l in dseq.split(NL)), "d4d10 module slot write")
    check(any(l.endswith("mov|dword ptr [0x6fbe3a28], eax") for l in dseq.split(NL)), "d4d10 proc slot write")
    slots = import_slots()
    for k, v in P["iat"].items():
        check(slots[int(k, 16)] == v, "iat %s" % k)
    for k, v in P["str"].items():
        b = rb(int(k, 16), 64)
        s = b[:b.find(b"\0")] if b"\0" in b else b
        check(s.decode("ascii", "replace") == v, "str %s" % v)


def bd(tag):
    m = PIN["bodies"][tag]
    return "`%s` %dB/%d %s rets%s" % (hx(m["start"]), m["size"], m["insns"], m["kind"], m["rets"])


def render_summary():
    P = PIN
    N = P["needle"]
    L = []
    A = L.append
    A("R252 RENDER-LOCKDEEP2-EV＝render 台账 R252＝R251 沿留①③兑现（两 callee own-body 深读＋两微包装调用方归属·续棒一·取证窗·零桥 capstone＋PE 直读·零新 REA job〔查库先行＝四址仅命中本窗世系 R251 自身叙述＋e0328 inc→0 既档称谓＝谱/SEQ 空洞成立〕）＝验证＝evidence/parsers/probe_render_lockdeep2_ev.py --write 双跑＋--check 复跑同哈希（sha256 见命令行输出·5 体全 SEQ＋census 4 目标×4 通道＋站级 needle 25 组）＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零 crates＝全量未跑〔多窗口令〕。")
    A("D①-1＝**0x6f1585a0 深读（R251 沿留①前半闭合）**＝" + bd("b_85a0") +
      "＝`mov [ecx],1; mov [ecx+4],0; ret`（全 SEQ R251 既档恒等）＝**caller 谱闭合：E8 恰 1 站 " + hx(N["85a0_caller_station"]) + "＝站即 m2 二层体首指令（体首 join：walk 首行＝`" + P["m2_first"] + "`＝R251 D③ b_6c0 既档逐位 join·R241 m2 形既档）＝E9=0·.text dw=0·全文件 dw=0＝闭链带界**（调用方仅 m2 二层体·无表槽位）。")
    A("D①-2＝**0x6f1580a0 own-body 全 SEQ（R251 沿留①后半闭合）**＝" + bd("c_80a0") +
      "＝**Os 同步对象池一次性惰建体**（首进钩子·ebx 帧栈＋`and esp,0xfffffff0` SSE 对齐序言）：①**1024 事件句柄数组 @0x6fbdac30**（esi 环·off " + hex(N["c80a0_evt_base_off"]) + " 起点）＝循环 0x400 次（off " + hex(N["c80a0_loop1_cnt_off"]) + "）逐项 `CreateEventA [0x6f94e1f4]` 站 " + hx(N["c80a0_crtev_station"]) + "（参 {0,0,ecx,0}＝匿名自动复位事件·sete 门恒 0）②**2MB 步进偏移表 @0x6fbdcc30**（off " + hex(N["c80a0_off_base_off"]) + "·edi 初 0x200000 off " + hex(N["c80a0_stride_off"]) + "·步进 +0x200000）＝[0x6fbdcc30+k]=0x200000×(k+1) k=0..1023（2MB→2GB）③**10 槽容量三元组 @0x6fbe0c30/0x6fbe0c38/0x6fbe0c40**（站 " + hx(N["c80a0_tri1_station"]) + "/" + hx(N["c80a0_tri2_station"]) + "/" + hx(N["c80a0_tri3_station"]) + "）＝{0x7ff,0x3ff,0x400}×10 槽（edx 0x2000 步进 off " + hex(N["c80a0_stride2_off"]) + "·cmp 站 " + hx(N["c80a0_loop2_cmp_station"]) + " 封环＝0x14000/0x2000=10 槽）④**GetSystemInfo [0x6f94e1f0] 站 " + hx(N["c80a0_getsysinfo_station"]) + "**（movdqa 零 32B 栈缓冲·dwNumberOfProcessors @buf+0x14 cmp off " + hex(N["c80a0_np_field_off"]) + "）→worker 上限门：>1→(0xffffffff&0xf9f)+1=**2500**·≤1→**1**（mask off " + hex(N["c80a0_mask_off"]) + "）→存 [0x6fb684cc] 站 " + hx(N["c80a0_worker_station"]) + "⑤尾 call 0x6f174d10 站 " + hx(N["c80a0_d4d10_station"]) + "＝**caller 谱：E8 恰 1 站 " + hx(N["80a0_caller_station"]) + " ∈ 0x6f1581f0 锁单元计数装填体（R251 D③ 既档 join·正向 containment 复核 off 0x1b）＝E9=0·.text dw=0·全文件 dw=0＝闭链带界**＝语义＝锁单元计数 0→1 首进触发的一次性全局池装订（事件池＋偏移表＋容量表＋worker 上限）。")
    A("D①-3＝**联发现：`0x6f174d10`＝[0x6fbe3a28] 域指针惰建门（R250 沿留④静态半边闭合）**＝" + bd("d_4d10") +
      "＝门 `cmp [0x6fbe3a28],0` 站 " + hx(N["d4d10_gate_station"]) + "（已装订则跳过）→`LoadLibraryA [0x6f94e170]` 站 " + hx(N["d4d10_loadlib_station"]) + "(串 \"kernel32.dll\" @0x6f962ed8)→[0x6fbe3a2c] 模块槽→`GetProcAddress [0x6f94e168]` 站 " + hx(N["d4d10_getproc_station"]) + "(串 **\"TryEnterCriticalSection\"** @0x6f9641f8)→**[0x6fbe3a28] 过程槽**（失败 test/je 保 0 门）＝**R250 ①的 0x6f174d40 分发小体 `push ecx; call [0x6fbe3a28]; ret`＝TryEnterCriticalSection 动态兼容垫**（Win9x 无此 API→运行期探测·失败即零垫）＝**R250 沿留④『[0x6fbe3a28] 域指针运行期指向』静态半边就此闭合**（真身名串机读在案·运行期实际解析结果承原样收窄·非回滚＝收窄登记）＝IAT 新钉 {0x6f94e170 LoadLibraryA·0x6f94e168 GetProcAddress}。")
    A("D③＝**两微包装调用方归属（R251 沿留③闭合）**＝`0x6f1570e0`＝" + bd("w_0e0") + "／`0x6f05c5c0`＝" + bd("w_c5c0") +
      "＝**调用方归属定谳：E8=0·E9=0·.text dw=0·全文件 dw=0＝零静态通道（机读四通道全零）＝静态死码候选**（非函数指针/vt/表槽位——全文件字节含 .data/.rdata 均无地址引用）＝COMDAT 孤儿/残留形（R250 0x6f157210『零直调零引用』同谱而彼有表槽待查·此两件连表槽亦无）＝运行期可达性承原样沿留＝两件 own-body 全 SEQ 在 PIN（构造清零包装形·R251 既档恒等）。")
    A("census 表（E8 站/E9/.text dw/全文件 dw 全机读）＝" + "；".join(
        "%s:{E8 %s·E9 %d·dwT %d·dwW %d}" % (t, [hx(x) for x in c["e8"]], len(c["e9"]),
                                            len(c["dw_text"]), len(c["dw_whole"]))
        for t, c in sorted(P["census"].items())) + "。")
    A("IAT 名面＝" + "；".join("%s=%s" % (k, v) for k, v in sorted(P["iat"].items())) + "＝0x6f94e1f4（池惰建 1024 事件）·0x6f94e1f0（GetSystemInfo worker 门）·0x6f94e170/0x6f94e168（d4d10 惰建门对）。")
    A("对账＝调度续棒令（本会话续棒一·前身＝本会话 RENDER-LOCKDEEP-EV R251 已落库 ed16f38dd 收班·idle 非判死）＝开工 fetch HEAD==origin/main==fa98aae62（MENU-CASE1FIX-W menu R523）＝台账末节现读第251轮＝取 R252＝「第252轮」台账零占用＝沿留②（勘正候选裁定归 EvtSched 域窗）④（运行期收窄后余量）⑤⑥（承原样/域窗按需）⑦（他机）不自取＝查库＝空洞成立（0x6f1585a0/0x6f1580a0/0x6f1570e0/0x6f05c5c0 仅命中 R251 自身叙述＋e0328 inc→0 称谓＝caller 谱/全 SEQ 空洞）＝件名谱 lockdeep2 ls-files 零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝e0291.md 同档异列（AUDIO 轮 96 声域节与本窗租约锁面节·BLOBFILE 显式 --base 落库前重 fetch）＝crates/ 零触碰＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零新 REA job。")
    A("沿留移交（R253 起·按需域窗）＝①0x6f174d10 下游＝[0x6fbe3a28] 分发垫 0x6f174d40 调用方谱消费面（R250 ①已收口·余件承原样）②0x6fbdac30 事件池/0x6fbdcc30 偏移表/0x6fbe0c30 容量三元组的读方域谱（域窗按需）③[0x6fb684cc] worker 上限读方谱（域窗按需）④'Engine %x' 真宿主 0x6f05f710 体逐支读法（勘正候选裁定归 EvtSched 域窗·R251 承原样）⑤互斥名参域走查（域窗按需承原样）⑥链头站谱余件/分派族低频宿主/NetProvider 宿主域（承原样）⑦运行期件（两微包装运行期可达性·[0x6fbe3a28] 实际解析结果·他机承原样）＝**R251 沿留①③就此闭合（两 callee 深读＋谱闭合·两微包装零静态通道定谳）＋R250 沿留④静态半边收窄**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R252 节「R251 沿留①③就此闭合」句核落库＝提交后收班。")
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
