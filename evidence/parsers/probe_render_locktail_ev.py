# -*- coding: utf-8 -*-
# R254 探针（RENDER-LOCKTAIL-EV·probe_render_locktail_ev.py）：R253 沿留②主面＋沿留①余量面取证（锁域第三层体逐支·取证窗）
# ＝查库先行＝主面既档（R244 q2lease：lock_enter_L2 0x6f158610 0xffe00000 掩码门／事件表 0x6fbdbc2c／SetEvent 0x6f94e158／
#   exit_L2 0x6f1586d0 caller 2 站／转发体 0x6f1584e0／0x6f1585b0 30B/8 ret_cc2／nop 垫 0x6f155800；
#   R245 q2lease2：CAS-A 0x6f157a20 caller 3 站第三站 0x6f158734 未归容；R252：0x6fb684cc 写方 {1,2500}∈0x6f1580a0；
#   R253：0x6f158710 148B/55 ret_cc12 rets[87,147] 线性流体 shape＋0x6f158783∈710 归容＋勘正候选『0x6f158784 或为 jcc 直跳
#   入口（线性吞并）』）＝本轮＝0x6f158710 体逐支读法（own-body 全 SEQ＋逐支语义＋caller/callee 谱闭环）＋0x6f158784 双入口裁定
# ＝裁定＝0x6f158784 入口四通道全零（E8/E9/jcc/dw 全镜像）＋非指令边界＋假墙源头＝off 0x71 mov esi,[0x6fb684cc] 的 imm32
#   首字节 0xCC 落 va 0x6f158783（「最近 cc 墙」回扫截断点）＝**归容器假墙伪宿主**（勘正候选成立且机制实锤：非 jcc 入口·
#   非线性吞并第二入口·R244『32B 小体宿主』勘正候选成立·R244 面零代修）＝exit_L2 caller 第二站真身 0x6f158799∈0x6f158710
# ＝caller 谱闭环＝0x6f158710 E8 恰 1 站 0x6f158926∈0x6f158920（15B/6 ret_cc1 cdecl 壳 edx=[ebp+8] 透传·全 SEQ 本窗机读）
#   ＝私有 callee 双件 {0x6f1585d0 14B/6 ret_cc2（E8+E9 两通道全来自 0x6f158710）·0x6f157fb0 50B/28 ret_cc30（E8 恰 1）}
# ＝零桥 capstone＋PE 直读；PIN=builder（.local locktail-ev-r254/{recon1,recon2,gen_probe1}）自 Game.dll 机械读数注入零手抄；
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-locktail-ev.txt")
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


PIN = {
 "bodies": {
  "b_8710": {
   "start": 1863681808,
   "size": 148,
   "insns": 55,
   "kind": "ret_cc12",
   "rets": [
    87,
    147
   ],
   "sha": "d596d34ff6c02f8e461e208d5e67dfdaffea538e3b91a2b5abe1b79f27522ff9",
   "seq": "0|53|push|ebx\n1|8bd9|mov|ebx, ecx\n3|85d2|test|edx, edx\n5|7406|je|0x6f15871d\n7|5b|pop|ebx\n8|e9b3feffff|jmp|0x6f1585d0\nd|56|push|esi\ne|57|push|edi\nf|e8acfeffff|call|0x6f1585d0\n14|8d7b08|lea|edi, [ebx + 8]\n17|85c0|test|eax, eax\n19|7446|je|0x6f158771\n1b|6a02|push|2\n1d|8bd7|mov|edx, edi\n1f|b901000000|mov|ecx, 1\n24|e8e7f2ffff|call|0x6f157a20\n29|8bf0|mov|esi, eax\n2b|250000e0ff|and|eax, 0xffe00000\n30|3bf0|cmp|esi, eax\n32|7524|jne|0x6f158768\n34|8bcf|mov|ecx, edi\n36|e8c5a4ffff|call|0x6f152c10\n3b|85f6|test|esi, esi\n3d|7410|je|0x6f15875f\n3f|c1ee15|shr|esi, 0x15\n42|ff34b52cbcbd6f|push|dword ptr [esi*4 + 0x6fbdbc2c]\n49|ff1558e1946f|call|dword ptr [0x6f94e158]\n4f|5f|pop|edi\n50|5e|pop|esi\n51|b801000000|mov|eax, 1\n56|5b|pop|ebx\n57|c3|ret|\n58|8bcb|mov|ecx, ebx\n5a|e841feffff|call|0x6f1585b0\n5f|eb10|jmp|0x6f158781\n61|ba02000000|mov|edx, 2\n66|8bcf|mov|ecx, edi\n68|e833f8ffff|call|0x6f157fb0\n6d|85c0|test|eax, eax\n6f|741d|je|0x6f15879e\n71|8b35cc84b66f|mov|esi, dword ptr [0x6fb684cc]\n77|8b07|mov|eax, dword ptr [edi]\n79|a801|test|al, 1\n7b|75d2|jne|0x6f15875f\n7d|e86ed0ffff|call|0x6f155800\n82|4e|dec|esi\n83|75f2|jne|0x6f158787\n85|33d2|xor|edx, edx\n87|8bcb|mov|ecx, ebx\n89|e832ffffff|call|0x6f1586d0\n8e|5f|pop|edi\n8f|5e|pop|esi\n90|33c0|xor|eax, eax\n92|5b|pop|ebx\n93|c3|ret|",
   "__desc__": "148B/55 ret_cc12 rets[87,147]"
  },
  "b_920": {
   "start": 1863682336,
   "size": 15,
   "insns": 6,
   "kind": "ret_cc1",
   "rets": [
    12
   ],
   "sha": "7cf8aa847f0eb19be3b06efd59cd5012648c27b8879ab16dadc7302f984d9b57",
   "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|8b5508|mov|edx, dword ptr [ebp + 8]\n6|e8e5fdffff|call|0x6f158710\nb|5d|pop|ebp\nc|c20400|ret|4"
  },
  "b_5d0": {
   "start": 1863681488,
   "size": 14,
   "insns": 6,
   "kind": "ret_cc2",
   "rets": [
    13
   ],
   "sha": "30b0b9c1273f20fb7c701b2c24f8674a0c1e44dc12c0603755326aa0d3028f19",
   "seq": "0|33d2|xor|edx, edx\n2|e819a5ffff|call|0x6f152af0\n7|f7d8|neg|eax\n9|1bc0|sbb|eax, eax\nb|f7d8|neg|eax\nd|c3|ret|"
  },
  "b_fb0": {
   "start": 1863679920,
   "size": 50,
   "insns": 28,
   "kind": "ret_cc30",
   "rets": [
    42,
    49
   ],
   "sha": "47a4d7db562cc4b850a698536402c6bfb59a6f9b2bc1900cffc73786b00d3df0",
   "seq": "0|53|push|ebx\n1|56|push|esi\n2|57|push|edi\n3|8bf9|mov|edi, ecx\n5|8bda|mov|ebx, edx\n7|8b37|mov|esi, dword ptr [edi]\n9|85f6|test|esi, esi\nb|7418|je|0x6f157fd5\nd|8d4900|lea|ecx, [ecx]\n10|56|push|esi\n11|8d141e|lea|edx, [esi + ebx]\n14|8bcf|mov|ecx, edi\n16|e8a5aaffff|call|0x6f152a70\n1b|3bf0|cmp|esi, eax\n1d|740c|je|0x6f157fdb\n1f|8b37|mov|esi, dword ptr [edi]\n21|85f6|test|esi, esi\n23|75eb|jne|0x6f157fc0\n25|5f|pop|edi\n26|5e|pop|esi\n27|33c0|xor|eax, eax\n29|5b|pop|ebx\n2a|c3|ret|\n2b|5f|pop|edi\n2c|8d041e|lea|eax, [esi + ebx]\n2f|5e|pop|esi\n30|5b|pop|ebx\n31|c3|ret|"
  }
 },
 "aux": {
  "b_5b0": {
   "start": 1863681456,
   "size": 30,
   "insns": 8,
   "kind": "ret_cc2",
   "rets": [
    29
   ],
   "sha": "519e4b37ee6ae2d7159c5859528915f0ab0323fdca70c10ad3a244708ccdb771",
   "seq": "0|c70101000000|mov|dword ptr [ecx], 1\n6|8b4104|mov|eax, dword ptr [ecx + 4]\n9|85c0|test|eax, eax\nb|7410|je|0x6f1585cd\nd|c1e815|shr|eax, 0x15\n10|ff34852cacbd6f|push|dword ptr [eax*4 + 0x6fbdac2c]\n17|ff1558e1946f|call|dword ptr [0x6f94e158]\n1d|c3|ret|",
   "__desc__": "30B/8 ret_cc2"
  },
  "fake_784": {
   "start": 1863681924,
   "size": 32,
   "insns": 13,
   "kind": "ret_cc12",
   "rets": [
    31
   ],
   "sha": "4d839ec4b1c6466ec8cb2e786c4e0363b14f5ce6c108e06a2d9ab2d5fe9e3ffc",
   "seq": "0|84b66f8b07a8|test|byte ptr [esi - 0x57f87491], dh\n6|0175d2|add|dword ptr [ebp - 0x2e], esi\n9|e86ed0ffff|call|0x6f155800\ne|4e|dec|esi\nf|75f2|jne|0x6f158787\n11|33d2|xor|edx, edx\n13|8bcb|mov|ecx, ebx\n15|e832ffffff|call|0x6f1586d0\n1a|5f|pop|edi\n1b|5e|pop|esi\n1c|33c0|xor|eax, eax\n1e|5b|pop|ebx\n1f|c3|ret|",
   "__desc__": "32B/13 ret_cc12 rets[31] 伪流"
  }
 },
 "census": {
  "e8_710": [
   1863682342
  ],
  "e8_6d0": [
   1863681126,
   1863681945
  ],
  "e8_a20": [
   1863681307,
   1863681579,
   1863681844
  ],
  "e8_5d0": [
   1863681823
  ],
  "e9_5d0": [
   1863681816
  ],
  "e8_fb0": [
   1863681912
  ],
  "e8_5b0": [
   1863681898
  ],
  "e9_5b0": [
   1863681752,
   1863681789
  ]
 },
 "needle": {
  "fake_cc_va": "0x6f158783",
  "fake_entry": "0x6f158784",
  "mov_station": "0x6f158781",
  "caller_station": 1863682342,
  "jmp_5d0_station": 1863681816,
  "call_5d0_station": 1863681823,
  "call_fb0_station": 1863681912,
  "call_5b0_station": 1863681898,
  "cas_station": 1863681844,
  "exit_station": 1863681945,
  "spin_imm_station": 1863681923,
  "spin_loop_va": 1863681927,
  "pad_station": 1863681933,
  "setev_station": 1863681881,
  "inc_station": 1863681862,
  "ret1_va": 1863681895,
  "ret2_va": 1863681955,
  "je_fb0_target": 1863681905,
  "seq_lines": {
   "cas_24": "24|e8e7f2ffff|call|0x6f157a20",
   "exit_89": "89|e832ffffff|call|0x6f1586d0",
   "mov_71": "71|8b35cc84b66f|mov|esi, dword ptr [0x6fb684cc]",
   "setev_49": "49|ff1558e1946f|call|dword ptr [0x6f94e158]",
   "pad_7d": "7d|e86ed0ffff|call|0x6f155800",
   "jmp_08": "8|e9b3feffff|jmp|0x6f1585d0"
  },
  "jumps": [
   {
    "off": 5,
    "mn": "je",
    "to": 1863681821
   },
   {
    "off": 8,
    "mn": "jmp",
    "to": 1863681488
   },
   {
    "off": 25,
    "mn": "je",
    "to": 1863681905
   },
   {
    "off": 50,
    "mn": "jne",
    "to": 1863681896
   },
   {
    "off": 61,
    "mn": "je",
    "to": 1863681887
   },
   {
    "off": 95,
    "mn": "jmp",
    "to": 1863681921
   },
   {
    "off": 111,
    "mn": "je",
    "to": 1863681950
   },
   {
    "off": 123,
    "mn": "jne",
    "to": 1863681887
   },
   {
    "off": 131,
    "mn": "jne",
    "to": 1863681927
   }
  ],
  "fake_first_mnem": "test"
 },
 "iat": {
  "0x6f94e158": "KERNEL32.dll!SetEvent",
  "0x6f94e25c": "KERNEL32.dll!ResetEvent",
  "0x6f94e260": "KERNEL32.dll!WaitForSingleObject"
 }
}

BODY_ORDER = [
    ("b_8710", "0x6f158710 索引锁第三层体（R253 shape join·本窗逐支）"),
    ("b_920", "0x6f158920 caller 壳 15B/6（本窗新钉）"),
    ("b_5d0", "0x6f1585d0 私有 callee 14B/6（本窗新钉）"),
    ("b_fb0", "0x6f157fb0 私有 callee 50B/28（本窗新钉）"),
]

AUX_ORDER = [
    ("b_5b0", "0x6f1585b0 置旗转发体（R244 复钉 30B/8 ret_cc2）"),
    ("fake_784", "0x6f158784 伪宿主复现（R244 形 32B/13 ret_cc12·伪流）"),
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
    C = P["census"]
    check(rel_census(0xE8, 0x6F158710) == C["e8_710"], "census E8 0x6f158710 == [0x6f158926]")
    check(rel_census(0xE9, 0x6F158710) == [], "census E9 0x6f158710 == []")
    check(jcc_census(0x6F158710) == [], "census jcc 0x6f158710 == []")
    check(dw_text_census(0x6F158710) == [], "census dw_text 0x6f158710 == []")
    check(dw_wholefile(0x6F158710) == [], "census dw_file 0x6f158710 == []")
    check(rel_census(0xE8, 0x6F158784) == [], "census E8 0x6f158784 == [] (fake)")
    check(rel_census(0xE9, 0x6F158784) == [], "census E9 0x6f158784 == [] (fake)")
    check(jcc_census(0x6F158784) == [], "census jcc 0x6f158784 == [] (fake)")
    check(dw_text_census(0x6F158784) == [], "census dw_text 0x6f158784 == [] (fake)")
    check(dw_wholefile(0x6F158784) == [], "census dw_file 0x6f158784 == [] (fake)")
    check(rel_census(0xE8, 0x6F1586D0) == C["e8_6d0"], "census E8 exit_L2 == [0x6f158466, 0x6f158799]")
    check(rel_census(0xE8, 0x6F157A20) == C["e8_a20"], "census E8 CAS-A == 3 stations (R245 join)")
    check(rel_census(0xE8, 0x6F1585D0) == C["e8_5d0"], "census E8 0x6f1585d0 private")
    check(rel_census(0xE9, 0x6F1585D0) == C["e9_5d0"], "census E9 0x6f1585d0 private")
    check(rel_census(0xE8, 0x6F157FB0) == C["e8_fb0"], "census E8 0x6f157fb0 private")
    check(rel_census(0xE8, 0x6F1585B0) == C["e8_5b0"], "census E8 0x6f1585b0")
    check(rel_census(0xE9, 0x6F1585B0) == C["e9_5b0"], "census E9 0x6f1585b0 (R244 join)")
    N = P["needle"]
    check(data[va2off(secs, int(N["fake_cc_va"], 16))] == 0xCC, "needle imm32 low byte 0xCC at %s" % N["fake_cc_va"])
    seqt = fmt_seq(walk(0x6F158710)[0])
    starts = [0x6F158710 + int(l.split("|")[0], 16) for l in seqt.split(NL)]
    check(int(N["fake_entry"], 16) not in starts, "needle 0x6f158784 NOT an insn boundary")
    check(int(N["mov_station"], 16) in starts, "needle 0x6f158781 IS an insn boundary")
    for key, expect in N["seq_lines"].items():
        check(NL + expect + NL in NL + seqt + NL, "needle seq line %s" % key)
    seq710 = walk(0x6F158710)[0]
    got_jumps = [{"off": o, "mn": mn, "to": int(t, 16)}
                 for o, _h, mn, t in seq710 if mn in JCC and t.startswith("0x")]
    check(got_jumps == N["jumps"], "needle jumps table %d branches" % len(N["jumps"]))
    fake_seq = walk(0x6F158784)[0]
    check(fake_seq[0][2] == N["fake_first_mnem"], "needle fake first mnem==test (imm32 mid-byte decode)")
    slots = import_slots()
    for k, v in P["iat"].items():
        check(slots[int(k, 16)] == v, "iat %s" % k)


def hx(v):
    return "0x%08x" % v


def render_summary():
    P = PIN
    N = P["needle"]
    L = []
    A = L.append
    A("R254 RENDER-LOCKTAIL-EV＝render 台账 R254＝R253 沿留②主面兑现＋沿留①余量面裁定（锁域第三层体逐支读法＋伪宿主裁定·取证窗·零桥 capstone＋PE 直读·零新 REA job〔查库先行＝主面既档：R244 q2lease lock 域 25 体清单＋enter_L2 0xffe00000 掩码门／事件表 0x6fbdbc2c／SetEvent 0x6f94e158／exit_L2 caller 2 站／0x6f1585b0 30B/8；R245 CAS-A caller 3 站第三站 0x6f158734 未归容；R252 0x6fb684cc 写方；R253 0x6f158710 148B/55 shape＋0x6f158783 归容＋勘正候选；0x6f1585d0/0x6f157fb0 全库零命中＝空洞成立〕）＝验证＝evidence/parsers/probe_render_locktail_ev.py --write 双跑＋--check 复跑同哈希（sha256 见命令行输出·4 体全 SEQ＋aux 2 形＋census 17 通道＋needle 9 行＋jumps 全表）＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零 crates＝全量未跑〔多窗口令〕。")
    A("主面＝**0x6f158710 体逐支读法（R253 沿留②闭合）＝own-body 全 SEQ " + P["bodies"]["b_8710"]["__desc__"] + "＝R253 既档 sha+seq 逐位恒等 join（本窗独立复跑）**＝**索引锁第三层『获取确认＋前持有者唤醒＋自旋等就绪位』体**逐支：**支A（off 0..0xc）edx 门**＝push ebx·ebx=ecx(this)·test edx,edx·edx==0→pop ebx＋`jmp 0x6f1585d0`（站 " + hx(N["jmp_5d0_station"]) + "·E9 尾跳）；**支B（off 0xd..0x57）主支**＝push esi/edi→`call 0x6f1585d0`（站 " + hx(N["call_5d0_station"]) + "）→edi=[ebx+8]（锁字槽 this+8）→eax==0（je " + hx(N["je_fb0_target"]) + "）→支D｜eax!=0→push 2·edx=edi·ecx=1→**call CAS-A 0x6f157a20（站 " + hx(N["cas_station"]) + "＝R245 caller 3 站第三站归容补全∈0x6f158710）**→esi=eax(old)→`and eax,0xffe00000` 高位掩码（**enter_L2 同构门·R244 join**）→cmp/jne→支C｜高位零→`call 0x6f152c10` InterlockedIncrement（站 " + hx(N["inc_station"]) + "·[edi] 计数）→test esi,esi·esi==0→成功尾｜esi!=0→`shr esi,0x15`→`push [esi*4+0x6fbdbc2c]` 事件表→**call [0x6f94e158] SetEvent（站 " + hx(N["setev_station"]) + "·IAT 既档 join）＝前持有者唤醒**→成功尾（off 0x4f pop edi/esi·eax=1·pop ebx·**ret rets[87]=" + hx(N["ret1_va"]) + "**）；**支C（off 0x58..0x5e）高位形支**＝ecx=ebx→`call 0x6f1585b0` 置旗转发体（站 " + hx(N["call_5b0_station"]) + "·R244 既档 [ecx]=1＋SetEvent 形）→`jmp 0x6f158781`（off 0x5f）进支E；**支D（off 0x61..0x70）取槽支**＝edx=2·ecx=edi→`call 0x6f157fb0`（站 " + hx(N["call_fb0_station"]) + "·新 callee）→eax==0（je）→失败尾｜fall→支E；**支E（off 0x71..0x8d）自旋等待环**＝`mov esi,[0x6fb684cc]`（**站 " + hx(N["spin_imm_station"]) + "＝R253 第 7 读方站 join·R252 写方 {1,2500}·imm32 首字节 0xCC＝伪墙源头**）→环头 " + hx(N["spin_loop_va"]) + "（off 0x77）：eax=[edi] 读锁字·test al,1·bit0==1→成功尾返 1｜==0→`call 0x6f155800` nop 自旋垫（站 " + hx(N["pad_station"]) + "）→dec esi·jne 环头→耗尽→xor edx,edx·ecx=ebx→**call exit_L2 0x6f1586d0（站 " + hx(N["exit_station"]) + "＝R244 caller 2 站第二站真身）**→失败尾；**失败尾（off 0x8e..0x93）**＝pop edi/esi·xor eax,eax·pop ebx·**ret rets[147]=" + hx(N["ret2_va"]) + "**＝**jumps 全表 9 支机读在 PIN（支结构带界）**＝语义归判（引用既档不发明）＝与 enter_L2 0x6f158610 四件同构同域 {0xffe00000 掩码门｜事件表 0x6fbdbc2c｜SetEvent IAT｜0x6f152c10 计数}＝锁域第三层（enter_L2 下游获取确认层·调用形态 CAS-A(ecx=1,edx=this+8,addend=2)）。")
    A("caller/callee 谱闭环＝**0x6f158710 caller E8 恰 1 站 " + hx(N["caller_station"]) + "∈0x6f158920（15B/6 ret_cc1 rets[12] 全 SEQ 本窗机读＝cdecl 壳 mov edx,[ebp+8] 栈参透传→call 0x6f158710→pop ebp·ret 4）**＝E9/jcc/dw 全零＝单一调用方；**私有 callee 双件**＝0x6f1585d0 **14B/6 ret_cc2 rets[13]**（E8 恰 1 站 " + hx(N["call_5d0_station"]) + "＋E9 恰 1 站 " + hx(N["jmp_5d0_station"]) + "＝**两通道全来自 0x6f158710·私有**）＋0x6f157fb0 **50B/28 ret_cc30 rets[42,49]**（E8 恰 1 站 " + hx(N["call_fb0_station"]) + "＝私有）；0x6f1585b0 30B/8 ret_cc2（R244 复钉·本窗 E8 恰 1 站 " + hx(N["call_5b0_station"]) + "∈8710＋E9 恰 2 站 {0x6f1586d8/0x6f1586fd}∈exit_L2＝**R244『失败支 jmp 0x6f1585b0 恰 2 站』逐位 join**）。")
    A("余量面＝**0x6f158784 双入口裁定（R253 沿留①闭合·勘正候选成立且机制实锤收窄）＝归容器假墙伪宿主（非入口）**＝①入口四通道全零 {E8=0｜E9=0｜jcc(rel8 70-7F/EB＋rel32 0F80-8F 逐字节滑窗)=0｜.text dw=0｜全文件 dw=0}＝全镜像零进入通道＝非双入口·**R253 勘正候选注记『或为 jcc 直跳进入入口（线性吞并形）』就此收窄为否**；②0x6f158784 ∉ 0x6f158710 的 55 条指令边界集＝非指令边界；③**假墙机械源头＝off 0x71 `mov esi,[0x6fb684cc]`（站 0x6f158781 真指令边界）的 imm32 首字节恰 0xCC 落 va 0x6f158783＝「最近 cc 墙」回扫在此截断→伪宿主切分**；④**R244 形机械复现＝walk(0x6f158784)=" + P["aux"]["fake_784"]["__desc__"] + "（伪流首条 `test byte ptr [esi-0x57f87491], dh`＝opcode 0x84 起始于 imm32 中间字节·decode 巧合可走 32B 至同 ret）**＝R244『0x6f158784 32B 小体』勘正候选成立（真身＝0x6f158710 唯一体·R244 面零代修·双事实并列转勘正成立）；⑤波及面补钉＝0x6f155800 nop 垫 caller 6 站第 6 站 0x6f15878d 同被假墙归容（真身∈0x6f158710 off 0x7d）＝**exit_L2 caller 第二站真身 " + hx(N["exit_station"]) + "（off 0x89）·R244『恰 2 站』计数复钉 {0x6f158466∈壳 0x6f158460·0x6f158799}**。")
    A("census 表（.text 逐字节 E8/E9/jcc 滑窗＋dw）＝E8 {0x6f158710:1 站 " + hx(N["caller_station"]) + "｜0x6f158784:0｜0x6f1585d0:1｜0x6f157fb0:1｜0x6f1585b0:1｜0x6f1586d0:2｜0x6f157a20:3｜0x6f157b00:2（0x6f15858d∈0x6f1584e0·0x6f1586f1∈exit_L2＝R245 join）}＝E9 {0x6f158710:0｜0x6f158784:0｜0x6f1585d0:1｜0x6f1585b0:2}＝jcc 全目标零＝dw 全目标零（0x6f158710/0x6f158784 均无 imm32 引用＝纯代码通道）。")
    A("IAT 名面＝" + "；".join("%s=%s" % (k, v) for k, v in sorted(P["iat"].items())) + "＝0x6f94e158（支B 前持有者唤醒 SetEvent·R244 既档 join）。")
    A("对账＝调度派工令受理（render 线取证窗·前身＝RENDER-LOCKDEEP-EV 世系 sess_39f37ea2 三棒 R251/R252/R253 已落库收班·ListSessions 现读无现役窗＝非判死防复活撞车）＝开工 fetch HEAD==origin/main==14d2f6646＝台账末节现读第253轮＝取 R254＝「第254轮」台账零占用＝件名谱 locktail ls-files 零占用＝沿留③④⑤⑥⑦（承原样/域窗/他机）不自取＝查库＝主面 R253 shape 既档＋R244/R245 站既档（join 口径如实登记）＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件（sdbhost20 两 M＝render 他窗·audio-hitcc M＝audio 他窗·q2sub ??＝死窗残留）零触碰零卷入＝e0291.md 同档异列不涉（本窗唯一增补·BLOBFILE 显式 --base 落库前重 fetch）＝crates/ 零触碰＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零新 REA job。")
    A("沿留移交（R255 起·按需域窗）＝①0x6f158920 壳上游 caller 谱（谁调壳·域窗按需）②0x6f1585d0/0x6f157fb0 两私有 callee 逐支读法（本窗 shape 带界·域窗按需）③CAS-A caller 站 0x6f15851b 宿主 R245 正向 join（0x6f1584e0）与本窗归容器读数 0x6f1584f2 差异并存登记（归容器局限·域窗按需裁定）④R244/R253 摘要件勘正注记回写（本窗裁定已入 e0291 增补节·旧摘要零代修）⑤四既档宿主 callee 谱余件/互斥名参域/链头站谱余件/NetProvider 宿主域（承原样）⑥'Engine %x' 真宿主 0x6f05f710 逐支（归 EvtSched 域窗）⑦运行期件（池生命周期时序·[0x6fbe3a28]/[0x6fbe3a2c] 实际值·他机承原样）＝**R253 沿留①②就此闭合（体逐支读法＋伪宿主裁定实锤）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R254 节「R253 沿留①②就此闭合」句核落库＝提交后收班。")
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
