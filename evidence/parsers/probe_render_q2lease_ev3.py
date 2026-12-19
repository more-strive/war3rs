# -*- coding: utf-8 -*-
# R247 探针（RENDER-LEASETASK-W2·probe_render_q2lease_ev3.py）：R245 沿留①–⑤承原样＋R246 新增面（租约域续深二）
# ＝B① ctx 查找对 0x6f7afb90 own-body＋四件既档引用互证（0x6f7afb30/0x6f7b8200/0x6f7b8230＝e0341 体级在档·0x6f155860＝e0117/e0231 sleep）
# ＝B② 注册对（0x6f7bbec0 卸载叶·0x6f7b0870 第三槽登记）
# ＝B③ ae980 分派族四件（0x6f7b9f70/0x6f7ba0b0/0x6f7ba140/0x6f7b81d0）＋通知面六靶精化（0x6f7b81d0 type7→0x6f79b980＝F5 族第六同族成员）
# ＝B④ F5 分发器五胞胎（0x6f79a120/0x6f79abb0/0x6f79a1f0/0x6f79a2c0/0x6f79afc0·207B/62 同形）＋0x6f7b0300 域写站
# ＝B⑤ filter 子链五件（0x6f7aefe0/0x6f7af3c0/0x6f7af570/0x6f7af4b0/0x6f7af500）
# ＝B⑥ 臂3 冲刷对（0x6f7bc660/0x6f7b9e80）＋双宿主成对站相隔 8B＋dtor 前置 0x6f1584c0
# ＝B⑦ 过期扫描体对全 SEQ（0x6f157d90/0x6f157e30）＋OsLock.cpp 尾段（CDebugLock 裸 ret 桩＋处置体）＋宿主谱
# ＝B⑧ 7410 链三体（0x6f78f4e0 序列化／0x6f04ea40 9B 转发 thunk→0x6f04e350／0x6f794a60 62 站共享提交）
# ＝B⑨ vt 0x6f95211c 六槽体（0x6f04df40/0x6f04de90/0x6f04dee0/0x6f04def0/0x6f02eda0/0x6f032c20）＋12 槽 e0214 join
# ＝B⑩ ba260/ba610 下游五体（0x6f79d600/0x6f885770/0x6f7bb250/0x6f7b93d0/0x6f7a30a0）＋0x6f154d30 既档 thunk join
# ＝零桥 capstone＋PE 直读；PIN=builder（.local gen_probe.py）自 Game.dll 机械读数注入零手抄；--write 双跑＋--check 复跑同哈希；
#   零 War3.exe 启动/attach/运行期探针；零视觉判读；全量未跑〔多窗口令〕。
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-q2lease-ev3.txt")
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
PRO_BACK = (b"\x55\x8b\xec", b"\x8b\xff\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9",
            b"\x56\x8b\xf9", b"\x57\x8b\xf9", b"\x6a\xff\x68", b"\x8b\xff\x8b")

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


def backscan(site):
    for back in range(1, 0x800):
        va = site - back
        if rb(va, 3) in PRO_BACK and rb(va - 1, 1) == b"\xcc":
            cands = [va]
            for back2 in range(back + 1, 0x800):
                v2 = site - back2
                if rb(v2, 3) in PRO_BACK:
                    cands.append(v2)
            for va in cands:
                seq, iend, kind, jmax, rets = walk(va, cap=8000)
                if va <= site < iend:
                    return va, iend, kind, len(seq)
            return None
    return None


def host_of2(site, maxback=0x800):
    cands = []
    for back in range(1, maxback):
        va = site - back
        if rb(va, 3) in PRO_BACK and rb(va - 1, 1) == b"\xcc":
            cands.append(va)
    for back in range(1, maxback):
        va = site - back
        if rb(va, 3) in PRO_BACK and rb(va - 1, 1) != b"\xcc":
            cands.append(va)
    seen = set()
    for va in cands:
        if va in seen:
            continue
        seen.add(va)
        try:
            seq, iend, kind, jmax, rets = walk(va, cap=8000)
        except Exception:
            continue
        if va <= site < iend:
            return va, iend, kind, len(seq)
    return None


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


def cstr(va, n=80):
    s = rb(va, n)
    z = s.find(b"\0")
    return s[:z].decode("utf-8", "replace") if z >= 0 else s.decode("utf-8", "replace")


PIN = {'g1_afb90': {'start': 1870330768, 'size': 148, 'insns': 63, 'kind': 'ret_cc12', 'rets': [94, 145], 'sha': '6e796d58d8cf9d6b11c60415af0aecda5e7a1f00ae5fd72f5c7143c4d55bbab1', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|51|push|ecx\n4|53|push|ebx\n5|8b5d08|mov|ebx, dword ptr [ebp + 8]\n8|8bc1|mov|eax, ecx\na|8945fc|mov|dword ptr [ebp - 4], eax\nd|56|push|esi\ne|57|push|edi\nf|8d7004|lea|esi, [eax + 4]\n12|85db|test|ebx, ebx\n14|7440|je|0x6f7afbe6\n16|8bfb|mov|edi, ebx\n18|83e703|and|edi, 3\n1b|6a00|push|0\n1d|8d4704|lea|eax, [edi + 4]\n20|8d0447|lea|eax, [edi + eax*2]\n23|8d0486|lea|eax, [esi + eax*4]\n26|8bc8|mov|ecx, eax\n28|894508|mov|dword ptr [ebp + 8], eax\n2b|e8807c9aff|call|0x6f157840\n30|8d047f|lea|eax, [edi + edi*2]\n33|8b748658|mov|esi, dword ptr [esi + eax*4 + 0x58]\n37|85f6|test|esi, esi\n39|7e11|jle|0x6f7afbdc\n3b|eb03|jmp|0x6f7afbd0\n3d|8d4900|lea|ecx, [ecx]\n40|395e0c|cmp|dword ptr [esi + 0xc], ebx\n43|741c|je|0x6f7afbf1\n45|8b7608|mov|esi, dword ptr [esi + 8]\n48|85f6|test|esi, esi\n4a|7ff4|jg|0x6f7afbd0\n4c|8b4d08|mov|ecx, dword ptr [ebp + 8]\n4f|6a00|push|0\n51|e87a889aff|call|0x6f158460\n56|5f|pop|edi\n57|5e|pop|esi\n58|33c0|xor|eax, eax\n5a|5b|pop|ebx\n5b|8be5|mov|esp, ebp\n5d|5d|pop|ebp\n5e|c20400|ret|4\n61|8d4e10|lea|ecx, [esi + 0x10]\n64|e817309aff|call|0x6f152c10\n69|83ffff|cmp|edi, -1\n6c|741b|je|0x6f7afc19\n6e|8b4dfc|mov|ecx, dword ptr [ebp - 4]\n71|83ff04|cmp|edi, 4\n74|1bc0|sbb|eax, eax\n76|83e703|and|edi, 3\n79|83c703|add|edi, 3\n7c|40|inc|eax\n7d|50|push|eax\n7e|8d047f|lea|eax, [edi + edi*2]\n81|8d0c81|lea|ecx, [ecx + eax*4]\n84|e847889aff|call|0x6f158460\n89|5f|pop|edi\n8a|8bc6|mov|eax, esi\n8c|5e|pop|esi\n8d|5b|pop|ebx\n8e|8be5|mov|esp, ebp\n90|5d|pop|ebp\n91|c20400|ret|4'}, 'g1_bbec0': {'start': 1870380736, 'size': 72, 'insns': 27, 'kind': 'ret_cc8', 'rets': [69], 'sha': 'cf2d39d443db2151f067d859bbfe162019a583780120e5751bc46d795d7d62f9', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|8b7508|mov|esi, dword ptr [ebp + 8]\n7|57|push|edi\n8|8b7e04|mov|edi, dword ptr [esi + 4]\nb|85ff|test|edi, edi\nd|742c|je|0x6f7bbefb\nf|8b4e08|mov|ecx, dword ptr [esi + 8]\n12|85c9|test|ecx, ecx\n14|7f04|jg|0x6f7bbeda\n16|f7d1|not|ecx\n18|eb08|jmp|0x6f7bbee2\n1a|8d4604|lea|eax, [esi + 4]\n1d|2b4704|sub|eax, dword ptr [edi + 4]\n20|03c8|add|ecx, eax\n22|8939|mov|dword ptr [ecx], edi\n24|8b4e04|mov|ecx, dword ptr [esi + 4]\n27|8b4608|mov|eax, dword ptr [esi + 8]\n2a|894104|mov|dword ptr [ecx + 4], eax\n2d|c7460400000000|mov|dword ptr [esi + 4], 0\n34|c7460800000000|mov|dword ptr [esi + 8], 0\n3b|5f|pop|edi\n3c|c7460c00000000|mov|dword ptr [esi + 0xc], 0\n43|5e|pop|esi\n44|5d|pop|ebp\n45|c20400|ret|4'}, 'g1_9f70': {'start': 1870372720, 'size': 88, 'insns': 23, 'kind': 'ret_cc8', 'rets': [87], 'sha': 'be130698d70f68bf3e3cac3b44757175821ed7df6c181622e357d90e8cbeae5f', 'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|8b8e94020000|mov|ecx, dword ptr [esi + 0x294]\n9|83f9ff|cmp|ecx, -1\nc|7422|je|0x6f7b9fa0\ne|e87dc499ff|call|0x6f156400\n13|8b869c020000|mov|eax, dword ptr [esi + 0x29c]\n19|c78694020000ffffffff|mov|dword ptr [esi + 0x294], 0xffffffff\n23|03463c|add|eax, dword ptr [esi + 0x3c]\n26|7508|jne|0x6f7b9fa0\n28|8d4e70|lea|ecx, [esi + 0x70]\n2b|e890c599ff|call|0x6f156530\n30|8b8698020000|mov|eax, dword ptr [esi + 0x298]\n36|85c0|test|eax, eax\n38|741c|je|0x6f7b9fc6\n3a|6a00|push|0\n3c|68441f0000|push|0x1f44\n41|68dcd3a56f|push|0x6fa5d3dc\n46|50|push|eax\n47|e8126696ff|call|0x6f1205ce\n4c|c7869802000000000000|mov|dword ptr [esi + 0x298], 0\n56|5e|pop|esi\n57|c3|ret|'}, 'g1_a0b0': {'start': 1870373040, 'size': 138, 'insns': 37, 'kind': 'ret_cc6', 'rets': [137], 'sha': '040c0323864bc012f3cd9135fe25af511bdc142b63e34b8674ac233ddc925b62', 'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|57|push|edi\n4|bf01000000|mov|edi, 1\n9|8b8e94020000|mov|ecx, dword ptr [esi + 0x294]\nf|83f9ff|cmp|ecx, -1\n12|7411|je|0x6f7ba0d5\n14|e837c399ff|call|0x6f156400\n19|c78694020000ffffffff|mov|dword ptr [esi + 0x294], 0xffffffff\n23|eb4c|jmp|0x6f7ba121\n25|f6462401|test|byte ptr [esi + 0x24], 1\n29|7420|je|0x6f7ba0fb\n2b|8b9698020000|mov|edx, dword ptr [esi + 0x298]\n31|8d8684010000|lea|eax, [esi + 0x184]\n37|50|push|eax\n38|ffb69c020000|push|dword ptr [esi + 0x29c]\n3e|8d8e8c010000|lea|ecx, [esi + 0x18c]\n44|e8372a0000|call|0x6f7bcb30\n49|8bf8|mov|edi, eax\n4b|f6462402|test|byte ptr [esi + 0x24], 2\n4f|7420|je|0x6f7ba121\n51|8b9698020000|mov|edx, dword ptr [esi + 0x298]\n57|8d8684010000|lea|eax, [esi + 0x184]\n5d|50|push|eax\n5e|ffb69c020000|push|dword ptr [esi + 0x29c]\n64|8d8e8c010000|lea|ecx, [esi + 0x18c]\n6a|e8312a0000|call|0x6f7bcb50\n6f|8bf8|mov|edi, eax\n71|33c0|xor|eax, eax\n73|85ff|test|edi, edi\n75|5f|pop|edi\n76|0f95c0|setne|al\n79|8d044507000000|lea|eax, [eax*2 + 7]\n80|894614|mov|dword ptr [esi + 0x14], eax\n83|b801000000|mov|eax, 1\n88|5e|pop|esi\n89|c3|ret|'}, 'g1_a140': {'start': 1870373184, 'size': 273, 'insns': 82, 'kind': 'ret_cc15', 'rets': [226, 272], 'sha': '65b4b4aac5be41bfb86321a4f833ae89e5c73a4bff49f3f2dd91935f2e21fa33', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|83ec08|sub|esp, 8\n6|53|push|ebx\n7|56|push|esi\n8|8bf1|mov|esi, ecx\na|57|push|edi\nb|8b8e78010000|mov|ecx, dword ptr [esi + 0x178]\n11|8bc1|mov|eax, ecx\n13|2b463c|sub|eax, dword ptr [esi + 0x3c]\n16|837e2402|cmp|dword ptr [esi + 0x24], 2\n1a|898690020000|mov|dword ptr [esi + 0x290], eax\n20|0f85bd000000|jne|0x6f7ba223\n26|683f3f3f3f|push|0x3f3f3f3f\n2b|6880000000|push|0x80\n30|6a04|push|4\n32|6a00|push|0\n34|8d8e8c010000|lea|ecx, [esi + 0x18c]\n3a|ba00000040|mov|edx, 0x40000000\n3f|e86cc399ff|call|0x6f1564f0\n44|898694020000|mov|dword ptr [esi + 0x294], eax\n4a|83f8ff|cmp|eax, -1\n4d|0f8487000000|je|0x6f7ba21a\n53|837e3c00|cmp|dword ptr [esi + 0x3c], 0\n57|0f849e000000|je|0x6f7ba23b\n5d|8d4df8|lea|ecx, [ebp - 8]\n60|33d2|xor|edx, edx\n62|51|push|ecx\n63|6a00|push|0\n65|8bc8|mov|ecx, eax\n67|e8f4ca99ff|call|0x6f156ca0\n6c|8d9684010000|lea|edx, [esi + 0x184]\n72|8d4df8|lea|ecx, [ebp - 8]\n75|e8e653ffff|call|0x6f7af5a0\n7a|85c0|test|eax, eax\n7c|7438|je|0x6f7ba1f6\n7e|8b8e94020000|mov|ecx, dword ptr [esi + 0x294]\n84|33db|xor|ebx, ebx\n86|8b7e3c|mov|edi, dword ptr [esi + 0x3c]\n89|e8b2ca99ff|call|0x6f156c80\n8e|3bda|cmp|ebx, edx\n90|7724|ja|0x6f7ba1f6\n92|7204|jb|0x6f7ba1d8\n94|3bf8|cmp|edi, eax\n96|771e|ja|0x6f7ba1f6\n98|3bbe78010000|cmp|edi, dword ptr [esi + 0x178]\n9e|7716|ja|0x6f7ba1f6\na0|8b8e94020000|mov|ecx, dword ptr [esi + 0x294]\na6|33d2|xor|edx, edx\na8|53|push|ebx\na9|57|push|edi\naa|e8a1cc99ff|call|0x6f156e90\naf|23c2|and|eax, edx\nb1|83f8ff|cmp|eax, -1\nb4|7545|jne|0x6f7ba23b\nb6|8b8e94020000|mov|ecx, dword ptr [esi + 0x294]\nbc|e8ffc199ff|call|0x6f156400\nc1|8d4e70|lea|ecx, [esi + 0x70]\nc4|c78694020000ffffffff|mov|dword ptr [esi + 0x294], 0xffffffff\nce|e81dc399ff|call|0x6f156530\nd3|c7461402000000|mov|dword ptr [esi + 0x14], 2\nda|5f|pop|edi\ndb|5e|pop|esi\ndc|33c0|xor|eax, eax\nde|5b|pop|ebx\ndf|8be5|mov|esp, ebp\ne1|5d|pop|ebp\ne2|c3|ret|\ne3|6a00|push|0\ne5|689d1f0000|push|0x1f9d\nea|68dcd3a56f|push|0x6fa5d3dc\nef|51|push|ecx\nf0|e8f36396ff|call|0x6f120628\nf5|898698020000|mov|dword ptr [esi + 0x298], eax\nfb|5f|pop|edi\nfc|c7869c02000000000000|mov|dword ptr [esi + 0x29c], 0\n106|b801000000|mov|eax, 1\n10b|5e|pop|esi\n10c|5b|pop|ebx\n10d|8be5|mov|esp, ebp\n10f|5d|pop|ebp\n110|c3|ret|'}, 'g1_81d0': {'start': 1870365136, 'size': 40, 'insns': 14, 'kind': 'ret_cc8', 'rets': [37], 'sha': '4dd10e5627a98c31544a020c3042100b55132682dcee9872a64afefe174a446b', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|83ec08|sub|esp, 8\n6|8b410c|mov|eax, dword ptr [ecx + 0xc]\n9|8d55f8|lea|edx, [ebp - 8]\nc|ff7158|push|dword ptr [ecx + 0x58]\nf|8945f8|mov|dword ptr [ebp - 8], eax\n12|b907000000|mov|ecx, 7\n17|8b4508|mov|eax, dword ptr [ebp + 8]\n1a|8945fc|mov|dword ptr [ebp - 4], eax\n1d|e88e37feff|call|0x6f79b980\n22|8be5|mov|esp, ebp\n24|5d|pop|ebp\n25|c20400|ret|4'}, 'g1_9e80': {'start': 1870372480, 'size': 59, 'insns': 21, 'kind': 'ret_cc5', 'rets': [56], 'sha': '508a84ae70b6085ab8235382c7f1afff4b83dd34164097c94dcf34cbf18ecf53', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|8b4508|mov|eax, dword ptr [ebp + 8]\n6|50|push|eax\n7|8b500c|mov|edx, dword ptr [eax + 0xc]\na|8d8108050000|lea|eax, [ecx + 0x508]\n10|81e200000080|and|edx, 0x80000000\n16|50|push|eax\n17|f7da|neg|edx\n19|8d8110060000|lea|eax, [ecx + 0x610]\n1f|50|push|eax\n20|1bd2|sbb|edx, edx\n22|6a00|push|0\n24|83e2fe|and|edx, 0xfffffffe\n27|6a00|push|0\n29|83c205|add|edx, 5\n2c|52|push|edx\n2d|6804000080|push|0x80000004\n32|e899feffff|call|0x6f7b9d50\n37|5d|pop|ebp\n38|c20400|ret|4'}, 'g1_0870': {'start': 1870334064, 'size': 273, 'insns': 96, 'kind': 'ret_cc15', 'rets': [270], 'sha': '3b504aeaf87b971250274f89b71615be5a4e56941c8bfa82e49b85094b74019e', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|8b4508|mov|eax, dword ptr [ebp + 8]\n6|83ec08|sub|esp, 8\n9|8b400c|mov|eax, dword ptr [eax + 0xc]\nc|57|push|edi\nd|8bf9|mov|edi, ecx\nf|85c0|test|eax, eax\n11|0f85f3000000|jne|0x6f7b097a\n17|e8546f9aff|call|0x6f1577e0\n1c|53|push|ebx\n1d|56|push|esi\n1e|8bff|mov|edi, edi\n20|ff4718|inc|dword ptr [edi + 0x18]\n23|8b5f18|mov|ebx, dword ptr [edi + 0x18]\n26|7509|jne|0x6f7b08a1\n28|c7471c01000000|mov|dword ptr [edi + 0x1c], 1\n2f|ebef|jmp|0x6f7b0890\n31|837f1c00|cmp|dword ptr [edi + 0x1c], 0\n35|7451|je|0x6f7b08f8\n37|8bf3|mov|esi, ebx\n39|83e603|and|esi, 3\n3c|6a00|push|0\n3e|8d4604|lea|eax, [esi + 4]\n41|8d0446|lea|eax, [esi + eax*2]\n44|8d0487|lea|eax, [edi + eax*4]\n47|8bc8|mov|ecx, eax\n49|8945f8|mov|dword ptr [ebp - 8], eax\n4c|e87f6f9aff|call|0x6f157840\n51|8d0476|lea|eax, [esi + esi*2]\n54|c745fc00000000|mov|dword ptr [ebp - 4], 0\n5b|8b448758|mov|eax, dword ptr [edi + eax*4 + 0x58]\n5f|85c0|test|eax, eax\n61|7e15|jle|0x6f7b08e8\n63|39580c|cmp|dword ptr [eax + 0xc], ebx\n66|7409|je|0x6f7b08e1\n68|8b4008|mov|eax, dword ptr [eax + 8]\n6b|85c0|test|eax, eax\n6d|7ff4|jg|0x6f7b08d3\n6f|eb07|jmp|0x6f7b08e8\n71|c745fc01000000|mov|dword ptr [ebp - 4], 1\n78|8b4df8|mov|ecx, dword ptr [ebp - 8]\n7b|6a00|push|0\n7d|e86e7b9aff|call|0x6f158460\n82|837dfc00|cmp|dword ptr [ebp - 4], 0\n86|7598|jne|0x6f7b0890\n88|8b7508|mov|esi, dword ptr [ebp + 8]\n8b|8bc3|mov|eax, ebx\n8d|83e003|and|eax, 3\n90|6a01|push|1\n92|895e0c|mov|dword ptr [esi + 0xc], ebx\n95|8d0440|lea|eax, [eax + eax*2]\n98|8d0487|lea|eax, [edi + eax*4]\n9b|8945f8|mov|dword ptr [ebp - 8], eax\n9e|83c020|add|eax, 0x20\na1|8bc8|mov|ecx, eax\na3|8945fc|mov|dword ptr [ebp - 4], eax\na6|e8256f9aff|call|0x6f157840\nab|8b5604|mov|edx, dword ptr [esi + 4]\nae|83c604|add|esi, 4\nb1|85d2|test|edx, edx\nb3|7429|je|0x6f7b094e\nb5|8b4e04|mov|ecx, dword ptr [esi + 4]\nb8|85c9|test|ecx, ecx\nba|7f04|jg|0x6f7b0930\nbc|f7d1|not|ecx\nbe|eb07|jmp|0x6f7b0937\nc0|8bc6|mov|eax, esi\nc2|2b4204|sub|eax, dword ptr [edx + 4]\nc5|03c8|add|ecx, eax\nc7|8911|mov|dword ptr [ecx], edx\nc9|8b0e|mov|ecx, dword ptr [esi]\ncb|8b4604|mov|eax, dword ptr [esi + 4]\nce|894104|mov|dword ptr [ecx + 4], eax\nd1|c70600000000|mov|dword ptr [esi], 0\nd7|c7460400000000|mov|dword ptr [esi + 4], 0\nde|8b4df8|mov|ecx, dword ptr [ebp - 8]\ne1|6a01|push|1\ne3|8b5154|mov|edx, dword ptr [ecx + 0x54]\ne6|8916|mov|dword ptr [esi], edx\ne8|8b4204|mov|eax, dword ptr [edx + 4]\neb|894604|mov|dword ptr [esi + 4], eax\nee|8b4508|mov|eax, dword ptr [ebp + 8]\nf1|894204|mov|dword ptr [edx + 4], eax\nf4|897154|mov|dword ptr [ecx + 0x54], esi\nf7|8b4dfc|mov|ecx, dword ptr [ebp - 4]\nfa|e8f17a9aff|call|0x6f158460\nff|8bcf|mov|ecx, edi\n101|e8ca7a9aff|call|0x6f158440\n106|5e|pop|esi\n107|8bc3|mov|eax, ebx\n109|5b|pop|ebx\n10a|5f|pop|edi\n10b|8be5|mov|esp, ebp\n10d|5d|pop|ebp\n10e|c20400|ret|4'}, 'g1_aefe0': {'start': 1870327776, 'size': 181, 'insns': 60, 'kind': 'ret_cc11', 'rets': [136, 178], 'sha': '228899c2e12f3472c8c278fa601d114f6cb226f1119830ccdd6245517d224eeb', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|83ec0c|sub|esp, 0xc\n6|8d45fc|lea|eax, [ebp - 4]\n9|33d2|xor|edx, edx\nb|53|push|ebx\nc|8b5d08|mov|ebx, dword ptr [ebp + 8]\nf|56|push|esi\n10|50|push|eax\n11|8d4508|lea|eax, [ebp + 8]\n14|50|push|eax\n15|8d45f4|lea|eax, [ebp - 0xc]\n18|8d7370|lea|esi, [ebx + 0x70]\n1b|50|push|eax\n1c|8bce|mov|ecx, esi\n1e|e86de60000|call|0x6f7bd670\n23|85c0|test|eax, eax\n25|747a|je|0x6f7af081\n27|8d4b40|lea|ecx, [ebx + 0x40]\n2a|8d55f4|lea|edx, [ebp - 0xc]\n2d|e85e599aff|call|0x6f154970\n32|85c0|test|eax, eax\n34|8b4508|mov|eax, dword ptr [ebp + 8]\n37|7552|jne|0x6f7af06b\n39|836324fe|and|dword ptr [ebx + 0x24], 0xfffffffe\n3d|b941000000|mov|ecx, 0x41\n42|898398020000|mov|dword ptr [ebx + 0x298], eax\n48|8b45fc|mov|eax, dword ptr [ebp - 4]\n4b|57|push|edi\n4c|89839c020000|mov|dword ptr [ebx + 0x29c], eax\n52|8dbb8c010000|lea|edi, [ebx + 0x18c]\n58|8b45f4|mov|eax, dword ptr [ebp - 0xc]\n5b|f3a5|rep movsd|dword ptr es:[edi], dword ptr [esi]\n5d|898384010000|mov|dword ptr [ebx + 0x184], eax\n63|8bcb|mov|ecx, ebx\n65|8b45f8|mov|eax, dword ptr [ebp - 8]\n68|898388010000|mov|dword ptr [ebx + 0x188], eax\n6e|e85db00000|call|0x6f7ba0b0\n73|5f|pop|edi\n74|5e|pop|esi\n75|c783a402000001000000|mov|dword ptr [ebx + 0x2a4], 1\n7f|b801000000|mov|eax, 1\n84|5b|pop|ebx\n85|8be5|mov|esp, ebp\n87|5d|pop|ebp\n88|c20400|ret|4\n8b|85c0|test|eax, eax\n8d|7412|je|0x6f7af081\n8f|6a00|push|0\n91|689a200000|push|0x209a\n96|68dcd3a56f|push|0x6fa5d3dc\n9b|50|push|eax\n9c|e84d1597ff|call|0x6f1205ce\na1|5e|pop|esi\na2|c783a402000000000000|mov|dword ptr [ebx + 0x2a4], 0\nac|33c0|xor|eax, eax\nae|5b|pop|ebx\naf|8be5|mov|esp, ebp\nb1|5d|pop|ebp\nb2|c20400|ret|4'}, 'g1_af3c0': {'start': 1870328768, 'size': 232, 'insns': 73, 'kind': 'ret_cc8', 'rets': [229], 'sha': '69749498e160764773764f40b54af5f067733c579772d4a4270e0d149cd6cd99', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|83ec2c|sub|esp, 0x2c\n6|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\nb|33c5|xor|eax, ebp\nd|8945fc|mov|dword ptr [ebp - 4], eax\n10|53|push|ebx\n11|8b5d08|mov|ebx, dword ptr [ebp + 8]\n14|56|push|esi\n15|57|push|edi\n16|8bf9|mov|edi, ecx\n18|895dd4|mov|dword ptr [ebp - 0x2c], ebx\n1b|33f6|xor|esi, esi\n1d|8d8fe4030000|lea|ecx, [edi + 0x3e4]\n23|e8f8839aff|call|0x6f1577e0\n28|83bffc03000002|cmp|dword ptr [edi + 0x3fc], 2\n2f|0f8c93000000|jl|0x6f7af488\n35|8b5b28|mov|ebx, dword ptr [ebx + 0x28]\n38|85db|test|ebx, ebx\n3a|744e|je|0x6f7af44a\n3c|8bb724060000|mov|esi, dword ptr [edi + 0x624]\n42|03f3|add|esi, ebx\n44|8b16|mov|edx, dword ptr [esi]\n46|85d2|test|edx, edx\n48|7429|je|0x6f7af433\n4a|8b4e04|mov|ecx, dword ptr [esi + 4]\n4d|85c9|test|ecx, ecx\n4f|7f04|jg|0x6f7af415\n51|f7d1|not|ecx\n53|eb07|jmp|0x6f7af41c\n55|8bc6|mov|eax, esi\n57|2b4204|sub|eax, dword ptr [edx + 4]\n5a|03c8|add|ecx, eax\n5c|8911|mov|dword ptr [ecx], edx\n5e|8b0e|mov|ecx, dword ptr [esi]\n60|8b4604|mov|eax, dword ptr [esi + 4]\n63|894104|mov|dword ptr [ecx + 4], eax\n66|c70600000000|mov|dword ptr [esi], 0\n6c|c7460400000000|mov|dword ptr [esi + 4], 0\n73|8b9728060000|mov|edx, dword ptr [edi + 0x628]\n79|8916|mov|dword ptr [esi], edx\n7b|8b4204|mov|eax, dword ptr [edx + 4]\n7e|894604|mov|dword ptr [esi + 4], eax\n81|895a04|mov|dword ptr [edx + 4], ebx\n84|89b728060000|mov|dword ptr [edi + 0x628], esi\n8a|8b8f14040000|mov|ecx, dword ptr [edi + 0x414]\n90|8d55dc|lea|edx, [ebp - 0x24]\n93|e838519bff|call|0x6f164590\n98|8d55d8|lea|edx, [ebp - 0x28]\n9b|8d4ddc|lea|ecx, [ebp - 0x24]\n9e|e89d4f9bff|call|0x6f164400\na3|8b75d4|mov|esi, dword ptr [ebp - 0x2c]\na6|8bc8|mov|ecx, eax\na8|8b55d8|mov|edx, dword ptr [ebp - 0x28]\nab|6a00|push|0\nad|6a00|push|0\naf|ff760c|push|dword ptr [esi + 0xc]\nb2|6880e97a6f|push|0x6f7ae980\nb7|e8f4549bff|call|0x6f164970\nbc|c7461403000000|mov|dword ptr [esi + 0x14], 3\nc3|be01000000|mov|esi, 1\nc8|8d8fe4030000|lea|ecx, [edi + 0x3e4]\nce|e8ad8f9aff|call|0x6f158440\nd3|8b4dfc|mov|ecx, dword ptr [ebp - 4]\nd6|8bc6|mov|eax, esi\nd8|5f|pop|edi\nd9|5e|pop|esi\nda|33cd|xor|ecx, ebp\ndc|5b|pop|ebx\ndd|e8831cfcff|call|0x6f771125\ne2|8be5|mov|esp, ebp\ne4|5d|pop|ebp\ne5|c20400|ret|4'}, 'g1_af570': {'start': 1870329200, 'size': 45, 'insns': 23, 'kind': 'ret_cc3', 'rets': [34, 42], 'sha': 'e0ff74f6fdb572481fd48764413138f2949b1af0843f86616df42a0b75050e72', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|8b7508|mov|esi, dword ptr [ebp + 8]\n7|57|push|edi\n8|56|push|esi\n9|8bf9|mov|edi, ecx\nb|e830ffffff|call|0x6f7af4b0\n10|85c0|test|eax, eax\n12|7511|jne|0x6f7af595\n14|56|push|esi\n15|8bcf|mov|ecx, edi\n17|e834feffff|call|0x6f7af3c0\n1c|ff461c|inc|dword ptr [esi + 0x1c]\n1f|5f|pop|edi\n20|5e|pop|esi\n21|5d|pop|ebp\n22|c20400|ret|4\n25|5f|pop|edi\n26|33c0|xor|eax, eax\n28|5e|pop|esi\n29|5d|pop|ebp\n2a|c20400|ret|4'}, 'g1_af4b0': {'start': 1870329008, 'size': 71, 'insns': 29, 'kind': 'ret_cc9', 'rets': [51, 68], 'sha': '8c7dfc394189d5a065f73102e183bbb70beb945e10392d9f6bb5609a65cc9c1d', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|57|push|edi\n5|8db9e4030000|lea|edi, [ecx + 0x3e4]\nb|8bcf|mov|ecx, edi\nd|e81e839aff|call|0x6f1577e0\n12|8b4508|mov|eax, dword ptr [ebp + 8]\n15|8b4028|mov|eax, dword ptr [eax + 0x28]\n18|85c0|test|eax, eax\n1a|741a|je|0x6f7af4e6\n1c|83781800|cmp|dword ptr [eax + 0x18], 0\n20|7414|je|0x6f7af4e6\n22|8bcf|mov|ecx, edi\n24|be01000000|mov|esi, 1\n29|e8628f9aff|call|0x6f158440\n2e|5f|pop|edi\n2f|8bc6|mov|eax, esi\n31|5e|pop|esi\n32|5d|pop|ebp\n33|c20400|ret|4\n36|8bcf|mov|ecx, edi\n38|33f6|xor|esi, esi\n3a|e8518f9aff|call|0x6f158440\n3f|5f|pop|edi\n40|8bc6|mov|eax, esi\n42|5e|pop|esi\n43|5d|pop|ebp\n44|c20400|ret|4'}, 'g1_af500': {'start': 1870329088, 'size': 107, 'insns': 47, 'kind': 'ret_cc5', 'rets': [52, 106], 'sha': '6bb8c7297b2769a5ee0fcd646f4288b54f2e80b77743c519a6902328600e5878', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|83ec08|sub|esp, 8\n6|53|push|ebx\n7|56|push|esi\n8|57|push|edi\n9|683f3f3f3f|push|0x3f3f3f3f\ne|6800000008|push|0x8000000\n13|6a03|push|3\n15|8bda|mov|ebx, edx\n17|33ff|xor|edi, edi\n19|6a03|push|3\n1b|ba00000080|mov|edx, 0x80000000\n20|e8cb6f9aff|call|0x6f1564f0\n25|8bf0|mov|esi, eax\n27|83feff|cmp|esi, -1\n2a|7509|jne|0x6f7af535\n2c|5f|pop|edi\n2d|5e|pop|esi\n2e|33c0|xor|eax, eax\n30|5b|pop|ebx\n31|8be5|mov|esp, ebp\n33|5d|pop|ebp\n34|c3|ret|\n35|8d45f8|lea|eax, [ebp - 8]\n38|33d2|xor|edx, edx\n3a|50|push|eax\n3b|6a00|push|0\n3d|8bce|mov|ecx, esi\n3f|e85c779aff|call|0x6f156ca0\n44|8bd3|mov|edx, ebx\n46|8d4df8|lea|ecx, [ebp - 8]\n49|e852000000|call|0x6f7af5a0\n4e|85c0|test|eax, eax\n50|7409|je|0x6f7af55b\n52|8bce|mov|ecx, esi\n54|e827779aff|call|0x6f156c80\n59|8bf8|mov|edi, eax\n5b|8bce|mov|ecx, esi\n5d|e89e6e9aff|call|0x6f156400\n62|8bc7|mov|eax, edi\n64|5f|pop|edi\n65|5e|pop|esi\n66|5b|pop|ebx\n67|8be5|mov|esp, ebp\n69|5d|pop|ebp\n6a|c3|ret|'}, 'g1_bc660': {'start': 1870382688, 'size': 72, 'insns': 30, 'kind': 'ret_cc8', 'rets': [69], 'sha': '41c39addef0f0228e86c5ffc18bee3675409548e3fb9180a486e0e49ebd7f69c', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|8b4508|mov|eax, dword ptr [ebp + 8]\n6|85c0|test|eax, eax\n8|7406|je|0x6f7bc670\na|8b11|mov|edx, dword ptr [ecx]\nc|03d0|add|edx, eax\ne|eb03|jmp|0x6f7bc673\n10|8d5104|lea|edx, [ecx + 4]\n13|56|push|esi\n14|8b32|mov|esi, dword ptr [edx]\n16|85f6|test|esi, esi\n18|7429|je|0x6f7bc6a3\n1a|8b4a04|mov|ecx, dword ptr [edx + 4]\n1d|85c9|test|ecx, ecx\n1f|7f04|jg|0x6f7bc685\n21|f7d1|not|ecx\n23|eb07|jmp|0x6f7bc68c\n25|8bc2|mov|eax, edx\n27|2b4604|sub|eax, dword ptr [esi + 4]\n2a|03c8|add|ecx, eax\n2c|8931|mov|dword ptr [ecx], esi\n2e|8b0a|mov|ecx, dword ptr [edx]\n30|8b4204|mov|eax, dword ptr [edx + 4]\n33|894104|mov|dword ptr [ecx + 4], eax\n36|c70200000000|mov|dword ptr [edx], 0\n3c|c7420400000000|mov|dword ptr [edx + 4], 0\n43|5e|pop|esi\n44|5d|pop|ebp\n45|c20400|ret|4'}, 'g1_584c0': {'start': 1863681216, 'size': 32, 'insns': 11, 'kind': 'ret_seamless_prologue', 'rets': [31], 'sha': '7142549cff1a6165f74144fd712d801cc7763c8f8d91ece9cfdde8dbd555a92f', 'seq': '0|c70100000000|mov|dword ptr [ecx], 0\n6|33d2|xor|edx, edx\n8|83c104|add|ecx, 4\nb|e820a6ffff|call|0x6f152af0\n10|85c0|test|eax, eax\n12|740b|je|0x6f1584df\n14|6a01|push|1\n16|8bd0|mov|edx, eax\n18|33c9|xor|ecx, ecx\n1a|e821fbffff|call|0x6f158000\n1f|c3|ret|'}, 'g2_d90': {'start': 1863679376, 'size': 147, 'insns': 56, 'kind': 'ret_cc13', 'rets': [124, 146], 'sha': 'e96a9fd2f1968751c52aba41d2e6e2059240b5456b12ed9a05ddeee89a3d0abe', 'seq': '0|53|push|ebx\n1|56|push|esi\n2|57|push|edi\n3|8bf9|mov|edi, ecx\n5|33f6|xor|esi, esi\n7|ff15d8e1946f|call|dword ptr [0x6f94e1d8]\nd|8b17|mov|edx, dword ptr [edi]\nf|8bd8|mov|ebx, eax\n11|85d2|test|edx, edx\n13|747a|je|0x6f157e1f\n15|81fa00010000|cmp|edx, 0x100\n1b|7360|jae|0x6f157e0d\n1d|8d0492|lea|eax, [edx + edx*4]\n20|8b0c85800cbe6f|mov|ecx, dword ptr [eax*4 + 0x6fbe0c80]\n27|8d3485700cbe6f|lea|esi, [eax*4 + 0x6fbe0c70]\n2e|8bc3|mov|eax, ebx\n30|2b06|sub|eax, dword ptr [esi]\n32|50|push|eax\n33|8bc1|mov|eax, ecx\n35|2500000080|and|eax, 0x80000000\n3a|f7d8|neg|eax\n3c|1bc0|sbb|eax, eax\n3e|83e00e|and|eax, 0xe\n41|83c046|add|eax, 0x46\n44|50|push|eax\n45|8bc1|mov|eax, ecx\n47|2500000040|and|eax, 0x40000000\n4c|f7d8|neg|eax\n4e|1bc0|sbb|eax, eax\n50|81e1ffffff3f|and|ecx, 0x3fffffff\n56|83e005|and|eax, 5\n59|83c052|add|eax, 0x52\n5c|50|push|eax\n5d|ff7604|push|dword ptr [esi + 4]\n60|57|push|edi\n61|51|push|ecx\n62|ff760c|push|dword ptr [esi + 0xc]\n65|684430966f|push|0x6f963044\n6a|e8f1a2efff|call|0x6f0520f0\n6f|8b5608|mov|edx, dword ptr [esi + 8]\n72|83c420|add|esp, 0x20\n75|85d2|test|edx, edx\n77|759c|jne|0x6f157da5\n79|5f|pop|edi\n7a|5e|pop|esi\n7b|5b|pop|ebx\n7c|c3|ret|\n7d|681b030000|push|0x31b\n82|68542f966f|push|0x6f962f54\n87|56|push|esi\n88|8bcf|mov|ecx, edi\n8a|e801040000|call|0x6f158220\n8f|5f|pop|edi\n90|5e|pop|esi\n91|5b|pop|ebx\n92|c3|ret|'}, 'g2_e30': {'start': 1863679536, 'size': 147, 'insns': 56, 'kind': 'ret_cc13', 'rets': [124, 146], 'sha': '39e9d0a77c4719da7cdd3b24633d157b45e2f3984c8ef19cd1828ef0a0de30dc', 'seq': '0|53|push|ebx\n1|56|push|esi\n2|57|push|edi\n3|8bf9|mov|edi, ecx\n5|33f6|xor|esi, esi\n7|ff15d8e1946f|call|dword ptr [0x6f94e1d8]\nd|8b17|mov|edx, dword ptr [edi]\nf|8bd8|mov|ebx, eax\n11|85d2|test|edx, edx\n13|747a|je|0x6f157ebf\n15|81fa00010000|cmp|edx, 0x100\n1b|7360|jae|0x6f157ead\n1d|8d0492|lea|eax, [edx + edx*4]\n20|8b0c85a820be6f|mov|ecx, dword ptr [eax*4 + 0x6fbe20a8]\n27|8d34859820be6f|lea|esi, [eax*4 + 0x6fbe2098]\n2e|8bc3|mov|eax, ebx\n30|2b06|sub|eax, dword ptr [esi]\n32|50|push|eax\n33|8bc1|mov|eax, ecx\n35|2500000080|and|eax, 0x80000000\n3a|f7d8|neg|eax\n3c|1bc0|sbb|eax, eax\n3e|83e00e|and|eax, 0xe\n41|83c046|add|eax, 0x46\n44|50|push|eax\n45|8bc1|mov|eax, ecx\n47|2500000040|and|eax, 0x40000000\n4c|f7d8|neg|eax\n4e|1bc0|sbb|eax, eax\n50|81e1ffffff3f|and|ecx, 0x3fffffff\n56|83e005|and|eax, 5\n59|83c052|add|eax, 0x52\n5c|50|push|eax\n5d|ff7604|push|dword ptr [esi + 4]\n60|57|push|edi\n61|51|push|ecx\n62|ff760c|push|dword ptr [esi + 0xc]\n65|684430966f|push|0x6f963044\n6a|e851a2efff|call|0x6f0520f0\n6f|8b5608|mov|edx, dword ptr [esi + 8]\n72|83c420|add|esp, 0x20\n75|85d2|test|edx, edx\n77|759c|jne|0x6f157e45\n79|5f|pop|edi\n7a|5e|pop|esi\n7b|5b|pop|ebx\n7c|c3|ret|\n7d|681b030000|push|0x31b\n82|68542f966f|push|0x6f962f54\n87|56|push|esi\n88|8bcf|mov|ecx, edi\n8a|e8a1030000|call|0x6f158260\n8f|5f|pop|edi\n90|5e|pop|esi\n91|5b|pop|ebx\n92|c3|ret|'}, 'g3_afb30': {'start': 1870330672, 'size': 95, 'insns': 42, 'kind': 'ret_cc1', 'rets': [65, 92], 'sha': '01ae864d9d370114ba369fe080cbd31f3e822b7b7157ec9262cf62de770e2bd9', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|53|push|ebx\n4|56|push|esi\n5|57|push|edi\n6|8b7d08|mov|edi, dword ptr [ebp + 8]\n9|8bd9|mov|ebx, ecx\nb|85ff|test|edi, edi\nd|742c|je|0x6f7afb6b\nf|8d4324|lea|eax, [ebx + 0x24]\n12|6a00|push|0\n14|8bc8|mov|ecx, eax\n16|894508|mov|dword ptr [ebp + 8], eax\n19|e8f27c9aff|call|0x6f157840\n1e|8b7338|mov|esi, dword ptr [ebx + 0x38]\n21|85f6|test|esi, esi\n23|7e0c|jle|0x6f7afb61\n25|397e0c|cmp|dword ptr [esi + 0xc], edi\n28|741a|je|0x6f7afb74\n2a|8b7608|mov|esi, dword ptr [esi + 8]\n2d|85f6|test|esi, esi\n2f|7ff4|jg|0x6f7afb55\n31|8b4d08|mov|ecx, dword ptr [ebp + 8]\n34|6a00|push|0\n36|e8f5889aff|call|0x6f158460\n3b|5f|pop|edi\n3c|5e|pop|esi\n3d|33c0|xor|eax, eax\n3f|5b|pop|ebx\n40|5d|pop|ebp\n41|c20400|ret|4\n44|8d4e10|lea|ecx, [esi + 0x10]\n47|e894309aff|call|0x6f152c10\n4c|6a00|push|0\n4e|8d4b24|lea|ecx, [ebx + 0x24]\n51|e8da889aff|call|0x6f158460\n56|5f|pop|edi\n57|8bc6|mov|eax, esi\n59|5e|pop|esi\n5a|5b|pop|ebx\n5b|5d|pop|ebp\n5c|c20400|ret|4'}, 'g3_8200': {'start': 1870365184, 'size': 48, 'insns': 14, 'kind': 'ret_seamless_prologue', 'rets': [47], 'sha': 'c9bc0ef8dc445fca50c8284bf60d40677b755ce944869d6a88041063cf1bdb24', 'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|57|push|edi\n4|8d8ee4030000|lea|ecx, [esi + 0x3e4]\na|e8d1f599ff|call|0x6f1577e0\nf|ff8e1c040000|dec|dword ptr [esi + 0x41c]\n15|8d8e20040000|lea|ecx, [esi + 0x420]\n1b|e890059aff|call|0x6f1587b0\n20|8d8ee4030000|lea|ecx, [esi + 0x3e4]\n26|e815029aff|call|0x6f158440\n2b|5f|pop|edi\n2c|33c0|xor|eax, eax\n2e|5e|pop|esi\n2f|c3|ret|'}, 'g3_8230': {'start': 1870365232, 'size': 343, 'insns': 83, 'kind': 'ret_cc9', 'rets': [340], 'sha': '0bc527c7fbbed1d3b9c9e8eecd69220a88f8195b766f1dc87a72637e28f8f6df', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|81ec38010000|sub|esp, 0x138\n9|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\ne|33c5|xor|eax, ebp\n10|8945fc|mov|dword ptr [ebp - 4], eax\n13|8b450c|mov|eax, dword ptr [ebp + 0xc]\n16|53|push|ebx\n17|8bd9|mov|ebx, ecx\n19|8985d0feffff|mov|dword ptr [ebp - 0x130], eax\n1f|8b4510|mov|eax, dword ptr [ebp + 0x10]\n22|56|push|esi\n23|57|push|edi\n24|8b7d08|mov|edi, dword ptr [ebp + 8]\n27|8d8be4030000|lea|ecx, [ebx + 0x3e4]\n2d|89bdccfeffff|mov|dword ptr [ebp - 0x134], edi\n33|33f6|xor|esi, esi\n35|8985c8feffff|mov|dword ptr [ebp - 0x138], eax\n3b|e870f599ff|call|0x6f1577e0\n40|39b324040000|cmp|dword ptr [ebx + 0x424], esi\n46|0f85da000000|jne|0x6f7b8356\n4c|8b85c8feffff|mov|eax, dword ptr [ebp - 0x138]\n52|898318040000|mov|dword ptr [ebx + 0x418], eax\n58|8d4810|lea|ecx, [eax + 0x10]\n5b|e880a999ff|call|0x6f152c10\n60|8bcf|mov|ecx, edi\n62|c7832404000001000000|mov|dword ptr [ebx + 0x424], 1\n6c|e82fc39aff|call|0x6f1645d0\n71|b201|mov|dl, 1\n73|898314040000|mov|dword ptr [ebx + 0x414], eax\n79|8bcf|mov|ecx, edi\n7b|e8f0210000|call|0x6f7ba4a0\n80|6a03|push|3\n82|8bcb|mov|ecx, ebx\n84|e85780ffff|call|0x6f7b0310\n89|8b4364|mov|eax, dword ptr [ebx + 0x64]\n8c|33d2|xor|edx, edx\n8e|8b8dd0feffff|mov|ecx, dword ptr [ebp - 0x130]\n94|8985d8feffff|mov|dword ptr [ebp - 0x128], eax\n9a|83c110|add|ecx, 0x10\n9d|8b4368|mov|eax, dword ptr [ebx + 0x68]\na0|8985dcfeffff|mov|dword ptr [ebp - 0x124], eax\na6|8b4370|mov|eax, dword ptr [ebx + 0x70]\na9|8985e0feffff|mov|dword ptr [ebp - 0x120], eax\naf|8b4374|mov|eax, dword ptr [ebx + 0x74]\nb2|c685fcfeffff00|mov|byte ptr [ebp - 0x104], 0\nb9|89b5d4feffff|mov|dword ptr [ebp - 0x12c], esi\nbf|8985e4feffff|mov|dword ptr [ebp - 0x11c], eax\nc5|e806c19aff|call|0x6f164400\nca|8985e8feffff|mov|dword ptr [ebp - 0x118], eax\nd0|8db388000000|lea|esi, [ebx + 0x88]\nd6|8b4378|mov|eax, dword ptr [ebx + 0x78]\nd9|8dbdfcfeffff|lea|edi, [ebp - 0x104]\ndf|8985ecfeffff|mov|dword ptr [ebp - 0x114], eax\ne5|b940000000|mov|ecx, 0x40\nea|8b437c|mov|eax, dword ptr [ebx + 0x7c]\ned|b250|mov|dl, 0x50\nef|8985f0feffff|mov|dword ptr [ebp - 0x110], eax\nf5|8b8380000000|mov|eax, dword ptr [ebx + 0x80]\nfb|8985f4feffff|mov|dword ptr [ebp - 0x10c], eax\n101|8b8384000000|mov|eax, dword ptr [ebx + 0x84]\n107|8985f8feffff|mov|dword ptr [ebp - 0x108], eax\n10d|8d85d4feffff|lea|eax, [ebp - 0x12c]\n113|f3a5|rep movsd|dword ptr es:[edi], dword ptr [esi]\n115|8b8dccfeffff|mov|ecx, dword ptr [ebp - 0x134]\n11b|50|push|eax\n11c|e86f54feff|call|0x6f79d7c0\n121|be01000000|mov|esi, 1\n126|ff8b1c040000|dec|dword ptr [ebx + 0x41c]\n12c|8d8b20040000|lea|ecx, [ebx + 0x420]\n132|e849049aff|call|0x6f1587b0\n137|8d8be4030000|lea|ecx, [ebx + 0x3e4]\n13d|e8ce009aff|call|0x6f158440\n142|8b4dfc|mov|ecx, dword ptr [ebp - 4]\n145|8bc6|mov|eax, esi\n147|5f|pop|edi\n148|5e|pop|esi\n149|33cd|xor|ecx, ebp\n14b|5b|pop|ebx\n14c|e8a48dfbff|call|0x6f771125\n151|8be5|mov|esp, ebp\n153|5d|pop|ebp\n154|c20c00|ret|0xc'}, 'g3_155860': {'start': 1863669856, 'size': 8, 'insns': 3, 'kind': 'ret_cc8', 'rets': [7], 'sha': '975fa92dc489c45881d47ff375494f75613f76b0dc9ae2f89ea891f72d622144', 'seq': '0|51|push|ecx\n1|ff1588e1946f|call|dword ptr [0x6f94e188]\n7|c3|ret|'}, 'g4_78f4e0': {'start': 1870197984, 'size': 62, 'insns': 23, 'kind': 'ret_cc2', 'rets': [61], 'sha': '4b0821f1b3dd6c5056f30b6913150e75389aa2e9f42a21cd910797e4dfbf4d69', 'seq': '0|56|push|esi\n1|8bf2|mov|esi, edx\n3|57|push|edi\n4|8bf9|mov|edi, ecx\n6|ff36|push|dword ptr [esi]\n8|e8e3ec8bff|call|0x6f04e1d0\nd|ff7604|push|dword ptr [esi + 4]\n10|8bcf|mov|ecx, edi\n12|e8d9ec8bff|call|0x6f04e1d0\n17|ff7608|push|dword ptr [esi + 8]\n1a|8bcf|mov|ecx, edi\n1c|e8cfec8bff|call|0x6f04e1d0\n21|8d460c|lea|eax, [esi + 0xc]\n24|8bcf|mov|ecx, edi\n26|50|push|eax\n27|e844f58bff|call|0x6f04ea50\n2c|ffb610010000|push|dword ptr [esi + 0x110]\n32|8bcf|mov|ecx, edi\n34|e897eb8bff|call|0x6f04e0b0\n39|8bc7|mov|eax, edi\n3b|5f|pop|edi\n3c|5e|pop|esi\n3d|c3|ret|'}, 'g4_04ea40': {'start': 1862593088, 'size': 9, 'insns': 4, 'kind': 'jmp_tail_cc7', 'rets': [], 'sha': '41dfea2d196ce53c2c5632aceea6a98df1ebfa1377f5e46b29d389381953b8c3', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|5d|pop|ebp\n4|e907f9ffff|jmp|0x6f04e350'}, 'g4_794a60': {'start': 1870219872, 'size': 102, 'insns': 39, 'kind': 'ret_cc10', 'rets': [99], 'sha': '6bbfebaed8c7fea299f357648f4ac762fa85e92f4b58567b026e5defe8c61c0a', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|83ec14|sub|esp, 0x14\n6|56|push|esi\n7|57|push|edi\n8|8bfa|mov|edi, edx\na|8bf1|mov|esi, ecx\nc|e8bf029cff|call|0x6f154d30\n11|8945ec|mov|dword ptr [ebp - 0x14], eax\n14|8975f0|mov|dword ptr [ebp - 0x10], esi\n17|c745f800000000|mov|dword ptr [ebp - 8], 0\n1e|c745f400000000|mov|dword ptr [ebp - 0xc], 0\n25|85ff|test|edi, edi\n27|7413|je|0x6f794a9c\n29|8b07|mov|eax, dword ptr [edi]\n2b|8d4dfc|lea|ecx, [ebp - 4]\n2e|51|push|ecx\n2f|8d4df8|lea|ecx, [ebp - 8]\n32|51|push|ecx\n33|8d4df4|lea|ecx, [ebp - 0xc]\n36|51|push|ecx\n37|8bcf|mov|ecx, edi\n39|ff5028|call|dword ptr [eax + 0x28]\n3c|8b4d08|mov|ecx, dword ptr [ebp + 8]\n3f|8d45ec|lea|eax, [ebp - 0x14]\n42|6a14|push|0x14\n44|50|push|eax\n45|ba19000000|mov|edx, 0x19\n4a|e8212e8cff|call|0x6f0578d0\n4f|5f|pop|edi\n50|5e|pop|esi\n51|85c0|test|eax, eax\n53|750b|jne|0x6f794ac0\n55|8b55fc|mov|edx, dword ptr [ebp - 4]\n58|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n5b|e890d1ffff|call|0x6f791c50\n60|8be5|mov|esp, ebp\n62|5d|pop|ebp\n63|c20400|ret|4'}, 'g5_df40': {'start': 1862590272, 'size': 3, 'insns': 1, 'kind': 'ret_cc13', 'rets': [0], 'sha': 'dbd1a662565b07272069f88faadf4327acaf51b7d14f236c84c0a9679d07cef3', 'seq': '0|c20c00|ret|0xc'}, 'g5_de90': {'start': 1862590096, 'size': 67, 'insns': 24, 'kind': 'ret_cc13', 'rets': [64], 'sha': 'cdb1b25564d4a65f69603d48f86290f6829eb28b4acb18aee83881dadbd7561f', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|8b7510|mov|esi, dword ptr [ebp + 0x10]\n7|57|push|edi\n8|8b7d08|mov|edi, dword ptr [ebp + 8]\nb|833e00|cmp|dword ptr [esi], 0\ne|7418|je|0x6f04deb8\n10|8b07|mov|eax, dword ptr [edi]\n12|85c0|test|eax, eax\n14|7412|je|0x6f04deb8\n16|6a00|push|0\n18|680a010000|push|0x10a\n1d|68382c956f|push|0x6f952c38\n22|50|push|eax\n23|e816270d00|call|0x6f1205ce\n28|8b450c|mov|eax, dword ptr [ebp + 0xc]\n2b|c70700000000|mov|dword ptr [edi], 0\n31|5f|pop|edi\n32|c70000000000|mov|dword ptr [eax], 0\n38|c70600000000|mov|dword ptr [esi], 0\n3e|5e|pop|esi\n3f|5d|pop|ebp\n40|c20c00|ret|0xc'}, 'g5_dee0': {'start': 1862590176, 'size': 5, 'insns': 2, 'kind': 'ret_cc11', 'rets': [2], 'sha': 'e123f60e9fc6e974d1381f2f15fb19e7960628cc8925d65e344c2f2bdc64f424', 'seq': '0|33c0|xor|eax, eax\n2|c21400|ret|0x14'}, 'g5_def0': {'start': 1862590192, 'size': 77, 'insns': 28, 'kind': 'ret_cc3', 'rets': [74], 'sha': 'da82890cb5ccc25c8e2b65448a336f062601e25b268aefabb7f01a9e7de7d4a8', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|8b4508|mov|eax, dword ptr [ebp + 8]\n6|8b550c|mov|edx, dword ptr [ebp + 0xc]\n9|05ff000000|add|eax, 0xff\ne|8b4d1c|mov|ecx, dword ptr [ebp + 0x1c]\n11|03d0|add|edx, eax\n13|8b4518|mov|eax, dword ptr [ebp + 0x18]\n16|81e200ffffff|and|edx, 0xffffff00\n1c|56|push|esi\n1d|8b7510|mov|esi, dword ptr [ebp + 0x10]\n20|85c9|test|ecx, ecx\n22|6a00|push|0\n24|8910|mov|dword ptr [eax], edx\n26|b81b010000|mov|eax, 0x11b\n2b|0f454520|cmovne|eax, dword ptr [ebp + 0x20]\n2f|50|push|eax\n30|b8382c956f|mov|eax, 0x6f952c38\n35|0f45c1|cmovne|eax, ecx\n38|50|push|eax\n39|52|push|edx\n3a|ff36|push|dword ptr [esi]\n3c|e8fd260d00|call|0x6f12062e\n41|8906|mov|dword ptr [esi], eax\n43|b801000000|mov|eax, 1\n48|5e|pop|esi\n49|5d|pop|ebp\n4a|c21c00|ret|0x1c'}, 'g5_eda0': {'start': 1862462880, 'size': 64, 'insns': 25, 'kind': 'ret_seamless_prologue', 'rets': [61], 'sha': 'b432a30d0e59077c39e80a79e51ff0f5f481616e77ae63fcf7555223b72042f0', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|8bf1|mov|esi, ecx\n6|837e0cff|cmp|dword ptr [esi + 0xc], -1\na|8d460c|lea|eax, [esi + 0xc]\nd|c7061c21956f|mov|dword ptr [esi], 0x6f95211c\n13|740f|je|0x6f02edc4\n15|50|push|eax\n16|8d4608|lea|eax, [esi + 8]\n19|50|push|eax\n1a|8d4604|lea|eax, [esi + 4]\n1d|50|push|eax\n1e|ff152021956f|call|dword ptr [0x6f952120]\n24|f6450801|test|byte ptr [ebp + 8], 1\n28|740f|je|0x6f02edd9\n2a|6a00|push|0\n2c|6aff|push|-1\n2e|68700b956f|push|0x6f950b70\n33|56|push|esi\n34|e8f5170f00|call|0x6f1205ce\n39|8bc6|mov|eax, esi\n3b|5e|pop|esi\n3c|5d|pop|ebp\n3d|c20400|ret|4'}, 'g5_2c20': {'start': 1862478880, 'size': 3, 'insns': 2, 'kind': 'ret_cc13', 'rets': [2], 'sha': '4bc724f3b1d0caf4fe369c18cba3102e6c4ea057f63fe1587e3973134a7f755e', 'seq': '0|33c0|xor|eax, eax\n2|c3|ret|'}, 'g6_9a120': {'start': 1870242080, 'size': 207, 'insns': 62, 'kind': 'ret_cc1', 'rets': [204], 'sha': 'cfac3cc3f73a3e4a3a2d63cd74a6846cf945f17d4ff9b6495dad7a20fe84a0aa', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|688863936f|push|0x6f936388\na|64a100000000|mov|eax, dword ptr fs:[0]\n10|50|push|eax\n11|83ec18|sub|esp, 0x18\n14|56|push|esi\n15|57|push|edi\n16|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n1b|33c5|xor|eax, ebp\n1d|50|push|eax\n1e|8d45f4|lea|eax, [ebp - 0xc]\n21|64a300000000|mov|dword ptr fs:[0], eax\n27|8bf2|mov|esi, edx\n29|8bf9|mov|edi, ecx\n2b|c745dc1c21956f|mov|dword ptr [ebp - 0x24], 0x6f95211c\n32|c745e000000000|mov|dword ptr [ebp - 0x20], 0\n39|c745e400000000|mov|dword ptr [ebp - 0x1c], 0\n40|c745e800000000|mov|dword ptr [ebp - 0x18], 0\n47|c745ec00000000|mov|dword ptr [ebp - 0x14], 0\n4e|c745f0ffffffff|mov|dword ptr [ebp - 0x10], 0xffffffff\n55|6afd|push|-3\n57|68a4d1a56f|push|0x6fa5d1a4\n5c|8d45e8|lea|eax, [ebp - 0x18]\n5f|c745fc00000000|mov|dword ptr [ebp - 4], 0\n66|50|push|eax\n67|8d45e4|lea|eax, [ebp - 0x1c]\n6a|50|push|eax\n6b|8d45e0|lea|eax, [ebp - 0x20]\n6e|50|push|eax\n6f|6a01|push|1\n71|6a00|push|0\n73|8d4ddc|lea|ecx, [ebp - 0x24]\n76|ff152821956f|call|dword ptr [0x6f952128]\n7c|8bd6|mov|edx, esi\n7e|8d4ddc|lea|ecx, [ebp - 0x24]\n81|e88a52ffff|call|0x6f78f430\n86|ff7508|push|dword ptr [ebp + 8]\n89|8d55dc|lea|edx, [ebp - 0x24]\n8c|8bcf|mov|ecx, edi\n8e|e8ada8ffff|call|0x6f794a60\n93|837de8ff|cmp|dword ptr [ebp - 0x18], -1\n97|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n9e|c745dc1c21956f|mov|dword ptr [ebp - 0x24], 0x6f95211c\na5|7415|je|0x6f79a1dc\na7|8d45e8|lea|eax, [ebp - 0x18]\naa|50|push|eax\nab|8d45e4|lea|eax, [ebp - 0x1c]\nae|50|push|eax\naf|8d45e0|lea|eax, [ebp - 0x20]\nb2|50|push|eax\nb3|8d4ddc|lea|ecx, [ebp - 0x24]\nb6|ff152021956f|call|dword ptr [0x6f952120]\nbc|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\nbf|64890d00000000|mov|dword ptr fs:[0], ecx\nc6|59|pop|ecx\nc7|5f|pop|edi\nc8|5e|pop|esi\nc9|8be5|mov|esp, ebp\ncb|5d|pop|ebp\ncc|c20400|ret|4'}, 'g6_9abb0': {'start': 1870244784, 'size': 207, 'insns': 62, 'kind': 'ret_cc1', 'rets': [204], 'sha': 'ffabf2e72f77f52ed7effbe5b0e660c06431d6b3ec6960e4e6e2f5a32e8626d3', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68f865936f|push|0x6f9365f8\na|64a100000000|mov|eax, dword ptr fs:[0]\n10|50|push|eax\n11|83ec18|sub|esp, 0x18\n14|56|push|esi\n15|57|push|edi\n16|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n1b|33c5|xor|eax, ebp\n1d|50|push|eax\n1e|8d45f4|lea|eax, [ebp - 0xc]\n21|64a300000000|mov|dword ptr fs:[0], eax\n27|8bf2|mov|esi, edx\n29|8bf9|mov|edi, ecx\n2b|c745dc1c21956f|mov|dword ptr [ebp - 0x24], 0x6f95211c\n32|c745e000000000|mov|dword ptr [ebp - 0x20], 0\n39|c745e400000000|mov|dword ptr [ebp - 0x1c], 0\n40|c745e800000000|mov|dword ptr [ebp - 0x18], 0\n47|c745ec00000000|mov|dword ptr [ebp - 0x14], 0\n4e|c745f0ffffffff|mov|dword ptr [ebp - 0x10], 0xffffffff\n55|6afd|push|-3\n57|68a4d1a56f|push|0x6fa5d1a4\n5c|8d45e8|lea|eax, [ebp - 0x18]\n5f|c745fc00000000|mov|dword ptr [ebp - 4], 0\n66|50|push|eax\n67|8d45e4|lea|eax, [ebp - 0x1c]\n6a|50|push|eax\n6b|8d45e0|lea|eax, [ebp - 0x20]\n6e|50|push|eax\n6f|6a01|push|1\n71|6a00|push|0\n73|8d4ddc|lea|ecx, [ebp - 0x24]\n76|ff152821956f|call|dword ptr [0x6f952128]\n7c|8bd6|mov|edx, esi\n7e|8d4ddc|lea|ecx, [ebp - 0x24]\n81|e81a4bffff|call|0x6f78f750\n86|ff7508|push|dword ptr [ebp + 8]\n89|8d55dc|lea|edx, [ebp - 0x24]\n8c|8bcf|mov|ecx, edi\n8e|e81d9effff|call|0x6f794a60\n93|837de8ff|cmp|dword ptr [ebp - 0x18], -1\n97|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n9e|c745dc1c21956f|mov|dword ptr [ebp - 0x24], 0x6f95211c\na5|7415|je|0x6f79ac6c\na7|8d45e8|lea|eax, [ebp - 0x18]\naa|50|push|eax\nab|8d45e4|lea|eax, [ebp - 0x1c]\nae|50|push|eax\naf|8d45e0|lea|eax, [ebp - 0x20]\nb2|50|push|eax\nb3|8d4ddc|lea|ecx, [ebp - 0x24]\nb6|ff152021956f|call|dword ptr [0x6f952120]\nbc|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\nbf|64890d00000000|mov|dword ptr fs:[0], ecx\nc6|59|pop|ecx\nc7|5f|pop|edi\nc8|5e|pop|esi\nc9|8be5|mov|esp, ebp\ncb|5d|pop|ebp\ncc|c20400|ret|4'}, 'g6_9a1f0': {'start': 1870242288, 'size': 207, 'insns': 62, 'kind': 'ret_cc1', 'rets': [204], 'sha': 'ded017a0d85c2b0ee2b26dd54d04e483d875a6341580404a88a43ea92bc05611', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68b863936f|push|0x6f9363b8\na|64a100000000|mov|eax, dword ptr fs:[0]\n10|50|push|eax\n11|83ec18|sub|esp, 0x18\n14|56|push|esi\n15|57|push|edi\n16|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n1b|33c5|xor|eax, ebp\n1d|50|push|eax\n1e|8d45f4|lea|eax, [ebp - 0xc]\n21|64a300000000|mov|dword ptr fs:[0], eax\n27|8bf2|mov|esi, edx\n29|8bf9|mov|edi, ecx\n2b|c745dc1c21956f|mov|dword ptr [ebp - 0x24], 0x6f95211c\n32|c745e000000000|mov|dword ptr [ebp - 0x20], 0\n39|c745e400000000|mov|dword ptr [ebp - 0x1c], 0\n40|c745e800000000|mov|dword ptr [ebp - 0x18], 0\n47|c745ec00000000|mov|dword ptr [ebp - 0x14], 0\n4e|c745f0ffffffff|mov|dword ptr [ebp - 0x10], 0xffffffff\n55|6afd|push|-3\n57|68a4d1a56f|push|0x6fa5d1a4\n5c|8d45e8|lea|eax, [ebp - 0x18]\n5f|c745fc00000000|mov|dword ptr [ebp - 4], 0\n66|50|push|eax\n67|8d45e4|lea|eax, [ebp - 0x1c]\n6a|50|push|eax\n6b|8d45e0|lea|eax, [ebp - 0x20]\n6e|50|push|eax\n6f|6a01|push|1\n71|6a00|push|0\n73|8d4ddc|lea|ecx, [ebp - 0x24]\n76|ff152821956f|call|dword ptr [0x6f952128]\n7c|8bd6|mov|edx, esi\n7e|8d4ddc|lea|ecx, [ebp - 0x24]\n81|e82a52ffff|call|0x6f78f4a0\n86|ff7508|push|dword ptr [ebp + 8]\n89|8d55dc|lea|edx, [ebp - 0x24]\n8c|8bcf|mov|ecx, edi\n8e|e8dda7ffff|call|0x6f794a60\n93|837de8ff|cmp|dword ptr [ebp - 0x18], -1\n97|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n9e|c745dc1c21956f|mov|dword ptr [ebp - 0x24], 0x6f95211c\na5|7415|je|0x6f79a2ac\na7|8d45e8|lea|eax, [ebp - 0x18]\naa|50|push|eax\nab|8d45e4|lea|eax, [ebp - 0x1c]\nae|50|push|eax\naf|8d45e0|lea|eax, [ebp - 0x20]\nb2|50|push|eax\nb3|8d4ddc|lea|ecx, [ebp - 0x24]\nb6|ff152021956f|call|dword ptr [0x6f952120]\nbc|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\nbf|64890d00000000|mov|dword ptr fs:[0], ecx\nc6|59|pop|ecx\nc7|5f|pop|edi\nc8|5e|pop|esi\nc9|8be5|mov|esp, ebp\ncb|5d|pop|ebp\ncc|c20400|ret|4'}, 'g6_9a2c0': {'start': 1870242496, 'size': 207, 'insns': 62, 'kind': 'ret_cc1', 'rets': [204], 'sha': '17c4676f70f3fdd8bee24b039c0bd8e38663b19c623437e3bdb3a5de8052b5a5', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68e863936f|push|0x6f9363e8\na|64a100000000|mov|eax, dword ptr fs:[0]\n10|50|push|eax\n11|83ec18|sub|esp, 0x18\n14|56|push|esi\n15|57|push|edi\n16|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n1b|33c5|xor|eax, ebp\n1d|50|push|eax\n1e|8d45f4|lea|eax, [ebp - 0xc]\n21|64a300000000|mov|dword ptr fs:[0], eax\n27|8bf2|mov|esi, edx\n29|8bf9|mov|edi, ecx\n2b|c745dc1c21956f|mov|dword ptr [ebp - 0x24], 0x6f95211c\n32|c745e000000000|mov|dword ptr [ebp - 0x20], 0\n39|c745e400000000|mov|dword ptr [ebp - 0x1c], 0\n40|c745e800000000|mov|dword ptr [ebp - 0x18], 0\n47|c745ec00000000|mov|dword ptr [ebp - 0x14], 0\n4e|c745f0ffffffff|mov|dword ptr [ebp - 0x10], 0xffffffff\n55|6afd|push|-3\n57|68a4d1a56f|push|0x6fa5d1a4\n5c|8d45e8|lea|eax, [ebp - 0x18]\n5f|c745fc00000000|mov|dword ptr [ebp - 4], 0\n66|50|push|eax\n67|8d45e4|lea|eax, [ebp - 0x1c]\n6a|50|push|eax\n6b|8d45e0|lea|eax, [ebp - 0x20]\n6e|50|push|eax\n6f|6a01|push|1\n71|6a00|push|0\n73|8d4ddc|lea|ecx, [ebp - 0x24]\n76|ff152821956f|call|dword ptr [0x6f952128]\n7c|8bd6|mov|edx, esi\n7e|8d4ddc|lea|ecx, [ebp - 0x24]\n81|e87a51ffff|call|0x6f78f4c0\n86|ff7508|push|dword ptr [ebp + 8]\n89|8d55dc|lea|edx, [ebp - 0x24]\n8c|8bcf|mov|ecx, edi\n8e|e80da7ffff|call|0x6f794a60\n93|837de8ff|cmp|dword ptr [ebp - 0x18], -1\n97|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n9e|c745dc1c21956f|mov|dword ptr [ebp - 0x24], 0x6f95211c\na5|7415|je|0x6f79a37c\na7|8d45e8|lea|eax, [ebp - 0x18]\naa|50|push|eax\nab|8d45e4|lea|eax, [ebp - 0x1c]\nae|50|push|eax\naf|8d45e0|lea|eax, [ebp - 0x20]\nb2|50|push|eax\nb3|8d4ddc|lea|ecx, [ebp - 0x24]\nb6|ff152021956f|call|dword ptr [0x6f952120]\nbc|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\nbf|64890d00000000|mov|dword ptr fs:[0], ecx\nc6|59|pop|ecx\nc7|5f|pop|edi\nc8|5e|pop|esi\nc9|8be5|mov|esp, ebp\ncb|5d|pop|ebp\ncc|c20400|ret|4'}, 'g6_9afc0': {'start': 1870245824, 'size': 207, 'insns': 62, 'kind': 'ret_cc1', 'rets': [204], 'sha': 'c9c54deee569bb7c436375c3514faf7720ef007de7d79ecace1d14a288584b1c', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68e866936f|push|0x6f9366e8\na|64a100000000|mov|eax, dword ptr fs:[0]\n10|50|push|eax\n11|83ec18|sub|esp, 0x18\n14|56|push|esi\n15|57|push|edi\n16|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n1b|33c5|xor|eax, ebp\n1d|50|push|eax\n1e|8d45f4|lea|eax, [ebp - 0xc]\n21|64a300000000|mov|dword ptr fs:[0], eax\n27|8bf2|mov|esi, edx\n29|8bf9|mov|edi, ecx\n2b|c745dc1c21956f|mov|dword ptr [ebp - 0x24], 0x6f95211c\n32|c745e000000000|mov|dword ptr [ebp - 0x20], 0\n39|c745e400000000|mov|dword ptr [ebp - 0x1c], 0\n40|c745e800000000|mov|dword ptr [ebp - 0x18], 0\n47|c745ec00000000|mov|dword ptr [ebp - 0x14], 0\n4e|c745f0ffffffff|mov|dword ptr [ebp - 0x10], 0xffffffff\n55|6afd|push|-3\n57|68a4d1a56f|push|0x6fa5d1a4\n5c|8d45e8|lea|eax, [ebp - 0x18]\n5f|c745fc00000000|mov|dword ptr [ebp - 4], 0\n66|50|push|eax\n67|8d45e4|lea|eax, [ebp - 0x1c]\n6a|50|push|eax\n6b|8d45e0|lea|eax, [ebp - 0x20]\n6e|50|push|eax\n6f|6a01|push|1\n71|6a00|push|0\n73|8d4ddc|lea|ecx, [ebp - 0x24]\n76|ff152821956f|call|dword ptr [0x6f952128]\n7c|8bd6|mov|edx, esi\n7e|8d4ddc|lea|ecx, [ebp - 0x24]\n81|e80a48ffff|call|0x6f78f850\n86|ff7508|push|dword ptr [ebp + 8]\n89|8d55dc|lea|edx, [ebp - 0x24]\n8c|8bcf|mov|ecx, edi\n8e|e80d9affff|call|0x6f794a60\n93|837de8ff|cmp|dword ptr [ebp - 0x18], -1\n97|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n9e|c745dc1c21956f|mov|dword ptr [ebp - 0x24], 0x6f95211c\na5|7415|je|0x6f79b07c\na7|8d45e8|lea|eax, [ebp - 0x18]\naa|50|push|eax\nab|8d45e4|lea|eax, [ebp - 0x1c]\nae|50|push|eax\naf|8d45e0|lea|eax, [ebp - 0x20]\nb2|50|push|eax\nb3|8d4ddc|lea|ecx, [ebp - 0x24]\nb6|ff152021956f|call|dword ptr [0x6f952120]\nbc|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\nbf|64890d00000000|mov|dword ptr fs:[0], ecx\nc6|59|pop|ecx\nc7|5f|pop|edi\nc8|5e|pop|esi\nc9|8be5|mov|esp, ebp\ncb|5d|pop|ebp\ncc|c20400|ret|4'}, 'g6_0300': {'start': 1870332672, 'size': 16, 'insns': 6, 'kind': 'ret_seamless_prologue', 'rets': [13], 'sha': '59260d336cecbf9b0c66e78b44d6dea7367d4883131658bfb3562c204d63f359', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|8b4508|mov|eax, dword ptr [ebp + 8]\n6|898110040000|mov|dword ptr [ecx + 0x410], eax\nc|5d|pop|ebp\nd|c20400|ret|4'}, 'g7_9d600': {'start': 1870255616, 'size': 436, 'insns': 101, 'kind': 'ret_cc12', 'rets': [433], 'sha': '50eb1e9915eb4825db18623a5b3beb3231e54e23e7d822b223d5fa9a9adebba6', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68216e936f|push|0x6f936e21\na|64a100000000|mov|eax, dword ptr fs:[0]\n10|50|push|eax\n11|81ecd8050000|sub|esp, 0x5d8\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n1c|33c5|xor|eax, ebp\n1e|8945f0|mov|dword ptr [ebp - 0x10], eax\n21|53|push|ebx\n22|56|push|esi\n23|57|push|edi\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n2e|8bf2|mov|esi, edx\n30|8bd9|mov|ebx, ecx\n32|8b7d08|mov|edi, dword ptr [ebp + 8]\n35|c78528faffff00000000|mov|dword ptr [ebp - 0x5d8], 0\n3f|c7852cfaffff00000000|mov|dword ptr [ebp - 0x5d4], 0\n49|c78530faffff00000000|mov|dword ptr [ebp - 0x5d0], 0\n53|c78534faffff00000000|mov|dword ptr [ebp - 0x5cc], 0\n5d|c78538faffffffffffff|mov|dword ptr [ebp - 0x5c8], 0xffffffff\n67|8d8530faffff|lea|eax, [ebp - 0x5d0]\n6d|c745fc00000000|mov|dword ptr [ebp - 4], 0\n74|50|push|eax\n75|8d852cfaffff|lea|eax, [ebp - 0x5d4]\n7b|c78524faffff1032976f|mov|dword ptr [ebp - 0x5dc], 0x6f973210\n85|50|push|eax\n86|8d8528faffff|lea|eax, [ebp - 0x5d8]\n8c|50|push|eax\n8d|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\n93|ff151032976f|call|dword ptr [0x6f973210]\n99|68ff000000|push|0xff\n9e|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\na4|c745fc01000000|mov|dword ptr [ebp - 4], 1\nab|e8f0088bff|call|0x6f04dfa0\nb0|56|push|esi\nb1|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\nb7|e8e4088bff|call|0x6f04dfa0\nbc|8bb534faffff|mov|esi, dword ptr [ebp - 0x5cc]\nc2|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\nc8|6a00|push|0\nca|e881098bff|call|0x6f04e050\ncf|8bd7|mov|edx, edi\nd1|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\nd7|e8e4c90000|call|0x6f7aa0c0\ndc|ffb534faffff|push|dword ptr [ebp - 0x5cc]\ne2|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\ne8|56|push|esi\ne9|e8c2158bff|call|0x6f04ecb0\nee|6a00|push|0\nf0|8d851cfaffff|lea|eax, [ebp - 0x5e4]\nf6|50|push|eax\nf7|8d8520faffff|lea|eax, [ebp - 0x5e0]\nfd|50|push|eax\nfe|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\n104|e827058bff|call|0x6f04dc30\n109|ffb51cfaffff|push|dword ptr [ebp - 0x5e4]\n10f|8b9520faffff|mov|edx, dword ptr [ebp - 0x5e0]\n115|8bcb|mov|ecx, ebx\n117|e8c4719cff|call|0x6f1648e0\n11c|c78524faffff1032976f|mov|dword ptr [ebp - 0x5dc], 0x6f973210\n126|8b8530faffff|mov|eax, dword ptr [ebp - 0x5d0]\n12c|c745fc02000000|mov|dword ptr [ebp - 4], 2\n133|83f8ff|cmp|eax, -1\n136|7427|je|0x6f79d75f\n138|8d8530faffff|lea|eax, [ebp - 0x5d0]\n13e|50|push|eax\n13f|8d852cfaffff|lea|eax, [ebp - 0x5d4]\n145|50|push|eax\n146|8d8528faffff|lea|eax, [ebp - 0x5d8]\n14c|50|push|eax\n14d|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\n153|ff151432976f|call|dword ptr [0x6f973214]\n159|8b8530faffff|mov|eax, dword ptr [ebp - 0x5d0]\n15f|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n166|c78524faffff1c21956f|mov|dword ptr [ebp - 0x5dc], 0x6f95211c\n170|83f8ff|cmp|eax, -1\n173|7421|je|0x6f79d796\n175|8d8530faffff|lea|eax, [ebp - 0x5d0]\n17b|50|push|eax\n17c|8d852cfaffff|lea|eax, [ebp - 0x5d4]\n182|50|push|eax\n183|8d8528faffff|lea|eax, [ebp - 0x5d8]\n189|50|push|eax\n18a|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\n190|ff152021956f|call|dword ptr [0x6f952120]\n196|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n199|64890d00000000|mov|dword ptr fs:[0], ecx\n1a0|59|pop|ecx\n1a1|5f|pop|edi\n1a2|5e|pop|esi\n1a3|5b|pop|ebx\n1a4|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n1a7|33cd|xor|ecx, ebp\n1a9|e87739fdff|call|0x6f771125\n1ae|8be5|mov|esp, ebp\n1b0|5d|pop|ebp\n1b1|c20400|ret|4'}, 'g7_885770': {'start': 1871206256, 'size': 65, 'insns': 22, 'kind': 'ret_cc15', 'rets': [62], 'sha': '82723972f17865911c0d4783226832888067fe0e460f73bee965ffd11679241f', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|685c82b76f|push|0x6fb7825c\n9|ff356c82b76f|push|dword ptr [0x6fb7826c]\nf|8bf1|mov|esi, ecx\n11|ff357082b76f|push|dword ptr [0x6fb78270]\n17|e8e4fbffff|call|0x6f885370\n1c|85c0|test|eax, eax\n1e|7414|je|0x6f8857a4\n20|8bce|mov|ecx, esi\n22|e8b9ffffff|call|0x6f885750\n27|ff750c|push|dword ptr [ebp + 0xc]\n2a|8bce|mov|ecx, esi\n2c|ff7508|push|dword ptr [ebp + 8]\n2f|e8fcfaffff|call|0x6f8852a0\n34|33c0|xor|eax, eax\n36|394604|cmp|dword ptr [esi + 4], eax\n39|5e|pop|esi\n3a|0f95c0|setne|al\n3d|5d|pop|ebp\n3e|c20800|ret|8'}, 'g7_bb250': {'start': 1870377552, 'size': 107, 'insns': 39, 'kind': 'ret_cc5', 'rets': [104], 'sha': '9f89ff97eb465b9ed2fddb3d58315b7dc8da9bda8439f497b65fb3ebc819d19d', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|83ec20|sub|esp, 0x20\n6|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\nb|33c5|xor|eax, ebp\nd|8945fc|mov|dword ptr [ebp - 4], eax\n10|8b4508|mov|eax, dword ptr [ebp + 8]\n13|56|push|esi\n14|57|push|edi\n15|8b7d0c|mov|edi, dword ptr [ebp + 0xc]\n18|8bf1|mov|esi, ecx\n1a|8945e4|mov|dword ptr [ebp - 0x1c], eax\n1d|8d45f0|lea|eax, [ebp - 0x10]\n20|50|push|eax\n21|8d45ec|lea|eax, [ebp - 0x14]\n24|8955e0|mov|dword ptr [ebp - 0x20], edx\n27|50|push|eax\n28|8d55e8|lea|edx, [ebp - 0x18]\n2b|e8409389ff|call|0x6f0545c0\n30|56|push|esi\n31|e85c5496ff|call|0x6f1206e2\n36|8907|mov|dword ptr [edi], eax\n38|8d4f10|lea|ecx, [edi + 0x10]\n3b|8b45e8|mov|eax, dword ptr [ebp - 0x18]\n3e|8d55e0|lea|edx, [ebp - 0x20]\n41|894704|mov|dword ptr [edi + 4], eax\n44|8b45ec|mov|eax, dword ptr [ebp - 0x14]\n47|894708|mov|dword ptr [edi + 8], eax\n4a|c7470c00000000|mov|dword ptr [edi + 0xc], 0\n51|e8da7ffeff|call|0x6f7a3280\n56|8b4dfc|mov|ecx, dword ptr [ebp - 4]\n59|8b45f0|mov|eax, dword ptr [ebp - 0x10]\n5c|33cd|xor|ecx, ebp\n5e|5f|pop|edi\n5f|5e|pop|esi\n60|e8705efbff|call|0x6f771125\n65|8be5|mov|esp, ebp\n67|5d|pop|ebp\n68|c20800|ret|8'}, 'g7_93d0': {'start': 1870369744, 'size': 144, 'insns': 56, 'kind': 'ret_seamless_prologue', 'rets': [141], 'sha': 'b1bf7a466408f8ed26cdfaf46a081f50487abd2483ad0e7b54e04fdd9178f196', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|8b4508|mov|eax, dword ptr [ebp + 8]\n6|53|push|ebx\n7|56|push|esi\n8|57|push|edi\n9|6a10|push|0x10\nb|6afe|push|-2\nd|8bf9|mov|edi, ecx\nf|8d34c0|lea|esi, [eax + eax*8]\n12|687c52bb6f|push|0x6fbb527c\n17|c1e602|shl|esi, 2\n1a|56|push|esi\n1b|8b5f08|mov|ebx, dword ptr [edi + 8]\n1e|53|push|ebx\n1f|8907|mov|dword ptr [edi], eax\n21|e8387296ff|call|0x6f12062e\n26|894708|mov|dword ptr [edi + 8], eax\n29|85c0|test|eax, eax\n2b|755c|jne|0x6f7b9459\n2d|50|push|eax\n2e|6afe|push|-2\n30|687c52bb6f|push|0x6fbb527c\n35|56|push|esi\n36|e81d7296ff|call|0x6f120628\n3b|894708|mov|dword ptr [edi + 8], eax\n3e|85db|test|ebx, ebx\n40|7447|je|0x6f7b9459\n42|8b7704|mov|esi, dword ptr [edi + 4]\n45|397508|cmp|dword ptr [ebp + 8], esi\n48|0f427508|cmovb|esi, dword ptr [ebp + 8]\n4c|85f6|test|esi, esi\n4e|742a|je|0x6f7b944a\n50|33d2|xor|edx, edx\n52|8b4708|mov|eax, dword ptr [edi + 8]\n55|03c2|add|eax, edx\n57|741b|je|0x6f7b9444\n59|f30f6f041a|movdqu|xmm0, xmmword ptr [edx + ebx]\n5e|f30f7f00|movdqu|xmmword ptr [eax], xmm0\n62|f30f6f441a10|movdqu|xmm0, xmmword ptr [edx + ebx + 0x10]\n68|f30f7f4010|movdqu|xmmword ptr [eax + 0x10], xmm0\n6d|8b4c1a20|mov|ecx, dword ptr [edx + ebx + 0x20]\n71|894820|mov|dword ptr [eax + 0x20], ecx\n74|83c224|add|edx, 0x24\n77|4e|dec|esi\n78|75d8|jne|0x6f7b9422\n7a|6a00|push|0\n7c|6afe|push|-2\n7e|687c52bb6f|push|0x6fbb527c\n83|53|push|ebx\n84|e8757196ff|call|0x6f1205ce\n89|5f|pop|edi\n8a|5e|pop|esi\n8b|5b|pop|ebx\n8c|5d|pop|ebp\n8d|c20400|ret|4'}, 'g7_30a0': {'start': 1870278816, 'size': 474, 'insns': 112, 'kind': 'ret_cc6', 'rets': [471], 'sha': 'fd930d03c71b94f7d0328fb268a4d87e0e518e14a0d0090d9db3fa7569b23a23', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68117e936f|push|0x6f937e11\na|64a100000000|mov|eax, dword ptr fs:[0]\n10|50|push|eax\n11|81ecd8050000|sub|esp, 0x5d8\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n1c|33c5|xor|eax, ebp\n1e|8945f0|mov|dword ptr [ebp - 0x10], eax\n21|53|push|ebx\n22|56|push|esi\n23|57|push|edi\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n2e|8bf2|mov|esi, edx\n30|8bd9|mov|ebx, ecx\n32|8b7d08|mov|edi, dword ptr [ebp + 8]\n35|c78528faffff00000000|mov|dword ptr [ebp - 0x5d8], 0\n3f|c7852cfaffff00000000|mov|dword ptr [ebp - 0x5d4], 0\n49|c78530faffff00000000|mov|dword ptr [ebp - 0x5d0], 0\n53|c78534faffff00000000|mov|dword ptr [ebp - 0x5cc], 0\n5d|c78538faffffffffffff|mov|dword ptr [ebp - 0x5c8], 0xffffffff\n67|8d8530faffff|lea|eax, [ebp - 0x5d0]\n6d|c745fc00000000|mov|dword ptr [ebp - 4], 0\n74|50|push|eax\n75|8d852cfaffff|lea|eax, [ebp - 0x5d4]\n7b|c78524faffff1032976f|mov|dword ptr [ebp - 0x5dc], 0x6f973210\n85|50|push|eax\n86|8d8528faffff|lea|eax, [ebp - 0x5d8]\n8c|50|push|eax\n8d|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\n93|ff151032976f|call|dword ptr [0x6f973210]\n99|68ff000000|push|0xff\n9e|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\na4|c745fc01000000|mov|dword ptr [ebp - 4], 1\nab|e850ae8aff|call|0x6f04dfa0\nb0|56|push|esi\nb1|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\nb7|e844ae8aff|call|0x6f04dfa0\nbc|8bb534faffff|mov|esi, dword ptr [ebp - 0x5cc]\nc2|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\nc8|6a00|push|0\nca|e8e1ae8aff|call|0x6f04e050\ncf|0fb707|movzx|eax, word ptr [edi]\nd2|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\nd8|50|push|eax\nd9|e8d2ae8aff|call|0x6f04e050\nde|0fb74702|movzx|eax, word ptr [edi + 2]\ne2|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\ne8|50|push|eax\ne9|e8c2ae8aff|call|0x6f04e050\nee|0fb74702|movzx|eax, word ptr [edi + 2]\nf2|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\nf8|50|push|eax\nf9|8d4704|lea|eax, [edi + 4]\nfc|50|push|eax\nfd|e8aeb18aff|call|0x6f04e350\n102|ffb534faffff|push|dword ptr [ebp - 0x5cc]\n108|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\n10e|56|push|esi\n10f|e8fcba8aff|call|0x6f04ecb0\n114|6a00|push|0\n116|8d851cfaffff|lea|eax, [ebp - 0x5e4]\n11c|50|push|eax\n11d|8d8520faffff|lea|eax, [ebp - 0x5e0]\n123|50|push|eax\n124|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\n12a|e861aa8aff|call|0x6f04dc30\n12f|ffb51cfaffff|push|dword ptr [ebp - 0x5e4]\n135|8b9520faffff|mov|edx, dword ptr [ebp - 0x5e0]\n13b|8bcb|mov|ecx, ebx\n13d|e8fe169cff|call|0x6f1648e0\n142|c78524faffff1032976f|mov|dword ptr [ebp - 0x5dc], 0x6f973210\n14c|8b8530faffff|mov|eax, dword ptr [ebp - 0x5d0]\n152|c745fc02000000|mov|dword ptr [ebp - 4], 2\n159|83f8ff|cmp|eax, -1\n15c|7427|je|0x6f7a3225\n15e|8d8530faffff|lea|eax, [ebp - 0x5d0]\n164|50|push|eax\n165|8d852cfaffff|lea|eax, [ebp - 0x5d4]\n16b|50|push|eax\n16c|8d8528faffff|lea|eax, [ebp - 0x5d8]\n172|50|push|eax\n173|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\n179|ff151432976f|call|dword ptr [0x6f973214]\n17f|8b8530faffff|mov|eax, dword ptr [ebp - 0x5d0]\n185|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n18c|c78524faffff1c21956f|mov|dword ptr [ebp - 0x5dc], 0x6f95211c\n196|83f8ff|cmp|eax, -1\n199|7421|je|0x6f7a325c\n19b|8d8530faffff|lea|eax, [ebp - 0x5d0]\n1a1|50|push|eax\n1a2|8d852cfaffff|lea|eax, [ebp - 0x5d4]\n1a8|50|push|eax\n1a9|8d8528faffff|lea|eax, [ebp - 0x5d8]\n1af|50|push|eax\n1b0|8d8d24faffff|lea|ecx, [ebp - 0x5dc]\n1b6|ff152021956f|call|dword ptr [0x6f952120]\n1bc|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n1bf|64890d00000000|mov|dword ptr fs:[0], ecx\n1c6|59|pop|ecx\n1c7|5f|pop|edi\n1c8|5e|pop|esi\n1c9|5b|pop|ebx\n1ca|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n1cd|33cd|xor|ecx, ebp\n1cf|e8b1defcff|call|0x6f771125\n1d4|8be5|mov|esp, ebp\n1d6|5d|pop|ebp\n1d7|c20400|ret|4'}, 'census': {'g1_afb90': {'e8': [1870326283, 1870326385, 1870326678, 1870326868], 'e9': []}, 'g1_bbec0': {'e8': [1870366980], 'e9': []}, 'g1_9f70': {'e8': [1870298502, 1870326710], 'e9': []}, 'g1_a0b0': {'e8': [1870327672, 1870327886], 'e9': []}, 'g1_a140': {'e8': [1870327431], 'e9': []}, 'g1_81d0': {'e8': [1870327631], 'e9': []}, 'g1_9e80': {'e8': [1870325097, 1870328603, 1870354661], 'e9': []}, 'g1_0870': {'e8': [1870372424], 'e9': []}, 'g1_aefe0': {'e8': [1870372432], 'e9': []}, 'g1_af3c0': {'e8': [1870329223, 1870372444], 'e9': []}, 'g1_af570': {'e8': [1870326337, 1870326814], 'e9': []}, 'g1_af4b0': {'e8': [1870326437, 1870329211], 'e9': []}, 'g1_af500': {'e8': [1870326484], 'e9': []}, 'g1_bc660': {'e8': [1870328595, 1870354653], 'e9': []}, 'g1_584c0': {'e8': [1863681507], 'e9': []}, 'g2_d90': {'e8': [1863678178, 1863679330, 1863680924], 'e9': []}, 'g2_e30': {'e8': [1863677777, 1863678354, 1863679362, 1863681038, 1863682213], 'e9': []}, 'g3_afb30': {'e8': [1870314789, 1870314855, 1870314928, 1870314987], 'e9': []}, 'g3_8200': {'e8': [1870314837], 'e9': []}, 'g3_8230': {'e8': [1870314910], 'e9': []}, 'g3_155860': {'e8': [1863200933, 1863660654, 1863678477, 1863680143, 1865587803, 1865593232, 1870950033], 'e9': []}, 'g4_78f4e0': {'e8': [1870361845], 'e9': []}, 'g4_04ea40': {'e8': [1864076969, 1864150427, 1865501737, 1865501899, 1865501963, 1870220072, 1870220269, 1870220393, 1870279841, 1870280219, 1870280363, 1870306954, 1870307172, 1870307252, 1870361869, 1870910937, 1870910985, 1870911033, 1870911081, 1870916374, 1870916624, 1870917625, 1870917702, 1870918505, 1870918565, 1870918918, 1870918995, 1870919075, 1870919193, 1870919302, 1870942281, 1870943799, 1870944158, 1870990988, 1870997252, 1871003793, 1871074947, 1871075449, 1871080145, 1871080241, 1871080553, 1871081065, 1871081321, 1871081638, 1871081737, 1871081796, 1871084116, 1871084468, 1871084820, 1871134443, 1871206407], 'e9': []}, 'g4_794a60': {'e8': [1870235982, 1870236190, 1870236398, 1870236606, 1870236814, 1870237022, 1870237230, 1870237438, 1870237646, 1870237854, 1870238062, 1870238270, 1870238478, 1870238686, 1870238894, 1870239102, 1870239310, 1870239518, 1870239726, 1870239934, 1870240142, 1870240350, 1870240558, 1870240766, 1870240974, 1870241182, 1870241390, 1870241598, 1870241806, 1870242014, 1870242222, 1870242430, 1870242638, 1870242846, 1870243054, 1870243262, 1870243470, 1870243678, 1870243886, 1870244094, 1870244302, 1870244510, 1870244718, 1870244926, 1870245134, 1870245342, 1870245550, 1870245758, 1870245966, 1870246174, 1870246382, 1870246590, 1870246798, 1870247006, 1870247214, 1870247422, 1870247630, 1870247838, 1870248046, 1870248254, 1870248462, 1870361894], 'e9': []}, 'g5_df40': {'e8': [], 'e9': []}, 'g5_de90': {'e8': [], 'e9': []}, 'g5_dee0': {'e8': [], 'e9': []}, 'g5_def0': {'e8': [], 'e9': []}, 'g5_eda0': {'e8': [], 'e9': []}, 'g5_2c20': {'e8': [], 'e9': []}, 'g6_9a120': {'e8': [1870361495], 'e9': []}, 'g6_9abb0': {'e8': [1870362939], 'e9': []}, 'g6_9a1f0': {'e8': [1870361549], 'e9': []}, 'g6_9a2c0': {'e8': [1870361597], 'e9': []}, 'g6_9afc0': {'e8': [1870363389], 'e9': []}, 'g6_0300': {'e8': [1870326012, 1870332703, 1870351880], 'e9': []}, 'g7_9d600': {'e8': [1870373915], 'e9': []}, 'g7_885770': {'e8': [1870373944, 1871056779], 'e9': []}, 'g7_bb250': {'e8': [1870327078, 1870373869], 'e9': []}, 'g7_93d0': {'e8': [1870373805, 1870376307], 'e9': []}, 'g7_30a0': {'e8': [1870374509], 'e9': []}, 'lease_exec_0f0a0': {'e8': [1870323847, 1870326349, 1870326832, 1870372456], 'e9': []}, 'x_04e350': {'e8': [1862593144, 1865363079, 1865478771, 1865485348, 1865488288, 1869634153, 1869634188, 1869849588, 1869986752, 1870279069, 1870286173, 1870306563, 1870309736, 1870309958, 1870384710, 1870384726, 1870384742, 1870384758, 1870918838, 1870918857, 1871078985, 1871079081, 1871082397], 'e9': [1862593092, 1869558212]}, 'x_79b980': {'e8': [1870365165], 'e9': []}, 'x_156400': {'e8': [1862571234, 1863675194, 1865358302, 1865360861, 1865361662, 1870329181, 1870372734, 1870373060, 1870373372, 1870384038, 1870384059, 1870387006, 1870985513], 'e9': []}, 'x_1648e0': {'e8': [1870249171, 1870249545, 1870250046, 1870250541, 1870250921, 1870251305, 1870251750, 1870252214, 1870252677, 1870253142, 1870253606, 1870254055, 1870254535, 1870254997, 1870255447, 1870255895, 1870256343, 1870256790, 1870257281, 1870257751, 1870258244, 1870258710, 1870259159, 1870259662, 1870260117, 1870260567, 1870261030, 1870261479, 1870261942, 1870262446, 1870262928, 1870263382, 1870263846, 1870264324, 1870264789, 1870265177, 1870265637, 1870266092, 1870266518, 1870266979, 1870267353, 1870267799, 1870268276, 1870268710, 1870269185, 1870269649, 1870270102, 1870270534, 1870270966, 1870271457, 1870271895, 1870272387, 1870272823, 1870273286, 1870273735, 1870274183, 1870274631, 1870275081, 1870275465, 1870275894, 1870276387, 1870276806, 1870277298, 1870277761, 1870278199, 1870278647, 1870279133, 1870326592, 1870327157, 1870374257, 1871003843, 1871004293, 1871004741, 1871005189, 1871005637, 1871006085, 1871006533, 1871006981, 1871007429, 1871007877, 1871008325, 1871008773, 1871009221, 1871009669, 1871010117, 1871010565, 1871011013, 1871011461, 1871011909, 1871012357, 1871012805, 1871013253, 1871013701, 1871014149, 1871014597, 1871015045, 1871015493, 1871053840, 1871067881, 1871068881, 1871069751, 1871075021, 1871088084, 1871088565, 1871089029, 1871089493, 1871089957, 1871090421, 1871090885, 1871091349, 1871091813, 1871092292, 1871092773, 1871093252, 1871093748, 1871094244, 1871094740, 1871095236, 1871095717, 1871096181, 1871096645, 1871097109, 1871097588, 1871098053, 1871098548, 1871099044, 1871099540, 1871100021, 1871118103, 1871127807, 1871132480, 1871136992, 1871137072, 1871137227, 1871137926], 'e9': []}, 'x_78f430': {'e8': [1870242209], 'e9': []}, 'x_78f4a0': {'e8': [1870242417], 'e9': []}, 'x_78f4c0': {'e8': [1870242625], 'e9': []}, 'x_78f750': {'e8': [1870244913], 'e9': []}, 'x_78f850': {'e8': [1870245953], 'e9': []}}, 'hosts': {'h_9e80_ae569': {'site': 1870325097, 'host': 1870324896, 'iend': 1870325327, 'kind': 'ret_cc1', 'insns': 138}, 'h_9f70_7d86': {'site': 1870298502, 'host': 1870298448, 'iend': 1870298594, 'kind': 'ret_cc14', 'insns': 49}, 'h_93d0_ad73': {'site': 1870376307, 'host': 1870376240, 'iend': 1870376321, 'kind': 'ret_cc15', 'insns': 32}, 'h_0300_4e08': {'site': 1870351880, 'host': 1870351776, 'iend': 1870351944, 'kind': 'ret_cc8', 'insns': 52}, 'h_d90_157751': {'site': 1863677777, 'host': 1863677696, 'iend': 1863677835, 'kind': 'ret_cc5', 'insns': 51}, 'h_d90_1578e2': {'site': 1863678178, 'host': 1863678032, 'iend': 1863678193, 'kind': 'ret_cc15', 'insns': 52}, 'h_e30_157992': {'site': 1863678354, 'host': 1863678208, 'iend': 1863678369, 'kind': 'ret_cc15', 'insns': 52}, 'h_d90_15839c': {'site': 1863680924, 'host': 1863680864, 'iend': 1863680948, 'kind': 'ret_cc12', 'insns': 31}, 'h_e30_15840e': {'site': 1863681038, 'host': 1863680960, 'iend': 1863681063, 'kind': 'ret_cc9', 'insns': 38}, 'h_e30_1588a5': {'site': 1863682213, 'host': 1863682128, 'iend': 1863682317, 'kind': 'ret_cc3', 'insns': 69}, 'h_bc660_af313': {'site': 1870328595, 'host': 1870327968, 'iend': 1870328726, 'kind': 'ret_true_pad', 'insns': 208}, 'h_bc660_58dd': {'site': 1870354653, 'host': 1870354512, 'iend': 1870354701, 'kind': 'ret_cc3', 'insns': 56}, 'h_9e80_af31b': {'site': 1870328603, 'host': 1870327968, 'iend': 1870328726, 'kind': 'ret_true_pad', 'insns': 208}, 'h_9e80_58e5': {'site': 1870354661, 'host': 1870354512, 'iend': 1870354701, 'kind': 'ret_cc3', 'insns': 56}}, 'vt12': [1862590272, 1862590096, 1862590176, 1862590192, 1862462880, 1862478880, 1862485168, 1862492800, 1862478224, 1862589488, 1862587088, 1873196320], 'iat': {1872028040: 'KERNEL32.dll!Sleep', 1872028120: 'KERNEL32.dll!GetTickCount'}, 'strings': {1872113492: 'W32\\OsLock.cpp', 1872113732: '%s(%u) : CDebugLock:%08x: tid:%03x %c %c t:%u\n', 1872038768: 'delete', 1873138084: 'BattleNet#Recycled#Event#Data', 1874547324: '.?AUAUTH_CHECK_CDKEY@BattleNet@@', 1873186480: 'Maiev.mod', 1873186844: 'WardenClient.cpp'}, 'unit_dw': {1874726000: [1863678074, 1863678880, 1863679418, 1863679718], 1874726016: [1863678126, 1863679411, 1863679866], 1874731160: [1863678250, 1863678646, 1863679056, 1863679578, 1863679798], 1874731176: [1863678302, 1863679571, 1863679898]}, 'aux': {'u_156400': {'start': 1863672832, 'size': 8, 'insns': 3, 'kind': 'ret_cc8', 'rets': [7]}, 'u_1564f0': {'start': 1863673072, 'size': 57, 'insns': 27, 'kind': 'ret_cc7', 'rets': [46, 54]}, 'u_156c80': {'start': 1863675008, 'size': 24, 'insns': 11, 'kind': 'ret_cc8', 'rets': [23]}, 'u_156ca0': {'start': 1863675040, 'size': 21, 'insns': 9, 'kind': 'ret_cc11', 'rets': [18]}, 'u_156e90': {'start': 1863675536, 'size': 75, 'insns': 31, 'kind': 'ret_cc5', 'rets': [60, 72]}, 'u_156530': {'start': 1863673136, 'size': 22, 'insns': 9, 'kind': 'ret_cc10', 'rets': [13, 21]}, 'u_af5a0': {'start': 1870329248, 'size': 78, 'insns': 34, 'kind': 'ret_cc2', 'rets': [77]}, 'u_bcb30': {'start': 1870383920, 'size': 31, 'insns': 11, 'kind': 'ret_cc1', 'rets': [28]}, 'u_bcb50': {'start': 1870383952, 'size': 140, 'insns': 59, 'kind': 'ret_cc4', 'rets': [102, 127, 137]}, 'u_79b980': {'start': 1870248320, 'size': 207, 'insns': 62, 'kind': 'ret_cc1', 'rets': [204]}, 'u_04e350': {'start': 1862591312, 'size': 255, 'insns': 113, 'kind': 'ret_cc1', 'rets': [47, 252]}, 'u_04e1d0': {'start': 1862590928, 'size': 81, 'insns': 38, 'kind': 'ret_cc15', 'rets': [78]}, 'u_04ea50': {'start': 1862593104, 'size': 53, 'insns': 27, 'kind': 'ret_cc11', 'rets': [26, 50]}, 'u_04e0b0': {'start': 1862590640, 'size': 81, 'insns': 38, 'kind': 'ret_cc15', 'rets': [78]}, 'u_04dfa0': {'start': 1862590368, 'size': 80, 'insns': 38, 'kind': 'ret_seamless_prologue', 'rets': [77]}, 'u_04e050': {'start': 1862590544, 'size': 83, 'insns': 38, 'kind': 'ret_cc13', 'rets': [80]}, 'u_04ecb0': {'start': 1862593712, 'size': 76, 'insns': 37, 'kind': 'ret_cc4', 'rets': [73]}, 'u_0520f0': {'start': 1862607088, 'size': 1, 'insns': 1, 'kind': 'ret_cc15', 'rets': [0]}, 'u_158220': {'start': 1863680544, 'size': 53, 'insns': 22, 'kind': 'ret_cc11', 'rets': [38, 50]}, 'u_158260': {'start': 1863680608, 'size': 53, 'insns': 22, 'kind': 'ret_cc11', 'rets': [38, 50]}, 'u_78f430': {'start': 1870197808, 'size': 100, 'insns': 34, 'kind': 'ret_cc12', 'rets': [99]}, 'u_78f4a0': {'start': 1870197920, 'size': 28, 'insns': 13, 'kind': 'ret_cc4', 'rets': [27]}, 'u_78f4c0': {'start': 1870197952, 'size': 28, 'insns': 13, 'kind': 'ret_cc4', 'rets': [27]}, 'u_78f750': {'start': 1870198608, 'size': 39, 'insns': 17, 'kind': 'ret_cc9', 'rets': [38]}, 'u_78f850': {'start': 1870198864, 'size': 28, 'insns': 13, 'kind': 'ret_cc4', 'rets': [27]}, 'u_79d7c0': {'start': 1870256064, 'size': 436, 'insns': 101, 'kind': 'ret_cc12', 'rets': [433]}, 'u_7aa0c0': {'start': 1870307520, 'size': 175, 'insns': 64, 'kind': 'ret_cc1', 'rets': [174]}, 'u_1648e0': {'start': 1863731424, 'size': 33, 'insns': 13, 'kind': 'ret_cc15', 'rets': [30]}, 'u_885370': {'start': 1871205232, 'size': 345, 'insns': 115, 'kind': 'ret_cc7', 'rets': [155, 342]}, 'u_885750': {'start': 1871206224, 'size': 26, 'insns': 10, 'kind': 'ret_cc6', 'rets': [25]}, 'u_8852a0': {'start': 1871205024, 'size': 61, 'insns': 27, 'kind': 'ret_cc3', 'rets': [58]}, 'u_0545c0': {'start': 1862616512, 'size': 203, 'insns': 67, 'kind': 'ret_cc5', 'rets': [200]}, 'u_7a3280': {'start': 1870279296, 'size': 364, 'insns': 84, 'kind': 'ret_cc4', 'rets': [363]}, 'u_791c50': {'start': 1870208080, 'size': 23, 'insns': 8, 'kind': 'ret_cc9', 'rets': [22]}, 'u_0578d0': {'start': 1862629584, 'size': 211, 'insns': 81, 'kind': 'ret_cc13', 'rets': [31, 110, 208]}, 'u_164400': {'start': 1863730176, 'size': 30, 'insns': 14, 'kind': 'ret_cc2', 'rets': [29]}, 'u_164590': {'start': 1863730576, 'size': 19, 'insns': 8, 'kind': 'ret_cc13', 'rets': [11, 18]}, 'u_164970': {'start': 1863731568, 'size': 38, 'insns': 15, 'kind': 'ret_cc10', 'rets': [35]}, 'u_154970': {'start': 1863666032, 'size': 27, 'insns': 12, 'kind': 'ret_cc5', 'rets': [13, 26]}, 'u_bd670': {'start': 1870386800, 'size': 104, 'insns': 37, 'kind': 'ret_cc8', 'rets': [101]}, 'u_5790': {'start': 1870354320, 'size': 177, 'insns': 57, 'kind': 'ret_cc15', 'rets': [65, 174]}, 'u_7d50': {'start': 1870298448, 'size': 146, 'insns': 49, 'kind': 'ret_cc14', 'rets': [145]}, 'u_bad30': {'start': 1870376240, 'size': 81, 'insns': 32, 'kind': 'ret_cc15', 'rets': [63, 78]}, 'u_4da0': {'start': 1870351776, 'size': 168, 'insns': 52, 'kind': 'ret_cc8', 'rets': [76, 165]}, 'u_ae4a0': {'start': 1870324896, 'size': 431, 'insns': 138, 'kind': 'ret_cc1', 'rets': [238, 368, 403, 428]}, 'u_5850': {'start': 1870354512, 'size': 189, 'insns': 56, 'kind': 'ret_cc3', 'rets': [65, 186]}, 'u_157700': {'start': 1863677696, 'size': 139, 'insns': 51, 'kind': 'ret_cc5', 'rets': [136]}, 'u_157850': {'start': 1863678032, 'size': 161, 'insns': 52, 'kind': 'ret_cc15', 'rets': [121, 158]}, 'u_158360': {'start': 1863680864, 'size': 84, 'insns': 31, 'kind': 'ret_cc12', 'rets': [81]}, 'u_157900': {'start': 1863678208, 'size': 161, 'insns': 52, 'kind': 'ret_cc15', 'rets': [121, 158]}, 'u_1583c0': {'start': 1863680960, 'size': 103, 'insns': 38, 'kind': 'ret_cc9', 'rets': [100]}, 'u_158850': {'start': 1863682128, 'size': 189, 'insns': 69, 'kind': 'ret_cc3', 'rets': [155, 186]}}}

BODY_ORDER = [
    ("g1_afb90", "0x6f7afb90 ctx 查找对b"), ("g1_bbec0", "0x6f7bbec0 卸载叶"),
    ("g1_9f70", "0x6f7b9f70 分派1"), ("g1_a0b0", "0x6f7ba0b0 分派2"),
    ("g1_a140", "0x6f7ba140 分派3"), ("g1_81d0", "0x6f7b81d0 分派4薄壳"),
    ("g1_9e80", "0x6f7b9e80 冲刷体"), ("g1_0870", "0x6f7b0870 第三槽登记"),
    ("g1_aefe0", "0x6f7aefe0 filter1"), ("g1_af3c0", "0x6f7af3c0 filter2"),
    ("g1_af570", "0x6f7af570 case3"), ("g1_af4b0", "0x6f7af4b0 case0 链"),
    ("g1_af500", "0x6f7af500 case0 续段"), ("g1_bc660", "0x6f7bc660 冲刷对a"),
    ("g1_584c0", "0x6f1584c0 dtor 前置"),
    ("g2_d90", "0x6f157d90 过期扫描A全SEQ"), ("g2_e30", "0x6f157e30 过期扫描B全SEQ"),
    ("g3_afb30", "0x6f7afb30 引用即闭(e0341)"), ("g3_8200", "0x6f7b8200 引用即闭(e0341)"),
    ("g3_8230", "0x6f7b8230 引用即闭(e0341)"), ("g3_155860", "0x6f155860 引用即闭(e0117/e0231)"),
    ("g4_78f4e0", "0x6f78f4e0 载荷序列化"), ("g4_04ea40", "0x6f04ea40 转发 thunk"),
    ("g4_794a60", "0x6f794a60 共享提交"),
    ("g5_df40", "0x6f04df40 vt slot0"), ("g5_de90", "0x6f04de90 vt slot1(引用e0319 g8)"),
    ("g5_dee0", "0x6f04dee0 vt slot2"), ("g5_def0", "0x6f04def0 vt slot3"),
    ("g5_eda0", "0x6f02eda0 vt slot4"), ("g5_2c20", "0x6f032c20 vt slot5"),
    ("g6_9a120", "0x6f79a120 F5 type1"), ("g6_9abb0", "0x6f79abb0 F5 type4"),
    ("g6_9a1f0", "0x6f79a1f0 F5 type5"), ("g6_9a2c0", "0x6f79a2c0 F5 type2"),
    ("g6_9afc0", "0x6f79afc0 F5 typeC"), ("g6_0300", "0x6f7b0300 0x410 域写站"),
    ("g7_9d600", "0x6f79d600 通知帧构造"), ("g7_885770", "0x6f885770 Warden 提交编排"),
    ("g7_bb250", "0x6f7bb250 元素环"), ("g7_93d0", "0x6f7b93d0 扩容"),
    ("g7_30a0", "0x6f7a30a0 提交帧构造"),
]

BODIES_KEY = dict(BODY_ORDER)
VA_KEY = {t: v for t, v in [
    ("g1_afb90", 0x6F7AFB90), ("g1_bbec0", 0x6F7BBEC0), ("g1_9f70", 0x6F7B9F70),
    ("g1_a0b0", 0x6F7BA0B0), ("g1_a140", 0x6F7BA140), ("g1_81d0", 0x6F7B81D0),
    ("g1_9e80", 0x6F7B9E80), ("g1_0870", 0x6F7B0870), ("g1_aefe0", 0x6F7AEFE0),
    ("g1_af3c0", 0x6F7AF3C0), ("g1_af570", 0x6F7AF570), ("g1_af4b0", 0x6F7AF4B0),
    ("g1_af500", 0x6F7AF500), ("g1_bc660", 0x6F7BC660), ("g1_584c0", 0x6F1584C0),
    ("g2_d90", 0x6F157D90), ("g2_e30", 0x6F157E30),
    ("g3_afb30", 0x6F7AFB30), ("g3_8200", 0x6F7B8200), ("g3_8230", 0x6F7B8230),
    ("g3_155860", 0x6F155860),
    ("g4_78f4e0", 0x6F78F4E0), ("g4_04ea40", 0x6F04EA40), ("g4_794a60", 0x6F794A60),
    ("g5_df40", 0x6F04DF40), ("g5_de90", 0x6F04DE90), ("g5_dee0", 0x6F04DEE0),
    ("g5_def0", 0x6F04DEF0), ("g5_eda0", 0x6F02EDA0), ("g5_2c20", 0x6F032C20),
    ("g6_9a120", 0x6F79A120), ("g6_9abb0", 0x6F79ABB0), ("g6_9a1f0", 0x6F79A1F0),
    ("g6_9a2c0", 0x6F79A2C0), ("g6_9afc0", 0x6F79AFC0), ("g6_0300", 0x6F7B0300),
    ("g7_9d600", 0x6F79D600), ("g7_885770", 0x6F885770), ("g7_bb250", 0x6F7BB250),
    ("g7_93d0", 0x6F7B93D0), ("g7_30a0", 0x6F7A30A0),
    ("lease_exec_0f0a0", 0x6F7AF0A0), ("x_04e350", 0x6F04E350),
    ("x_79b980", 0x6F79B980), ("x_156400", 0x6F156400), ("x_1648e0", 0x6F1648E0),
    ("x_78f430", 0x6F78F430), ("x_78f4a0", 0x6F78F4A0), ("x_78f4c0", 0x6F78F4C0),
    ("x_78f750", 0x6F78F750), ("x_78f850", 0x6F78F850)]}
CENSUS_KEY = VA_KEY
UNUSED_EXTRA = [
    ("lease_exec_0f0a0", 0x6F7AF0A0), ("x_04e350", 0x6F04E350),
    ("x_79b980", 0x6F79B980), ("x_156400", 0x6F156400), ("x_1648e0", 0x6F1648E0),
    ("x_78f430", 0x6F78F430), ("x_78f4a0", 0x6F78F4A0), ("x_78f4c0", 0x6F78F4C0),
    ("x_78f750", 0x6F78F750), ("x_78f850", 0x6F78F850)]
AUX_KEY = {t: v for t, v in [
    ("u_156400", 0x6F156400), ("u_1564f0", 0x6F1564F0), ("u_156c80", 0x6F156C80),
    ("u_156ca0", 0x6F156CA0), ("u_156e90", 0x6F156E90), ("u_156530", 0x6F156530),
    ("u_af5a0", 0x6F7AF5A0), ("u_bcb30", 0x6F7BCB30), ("u_bcb50", 0x6F7BCB50),
    ("u_79b980", 0x6F79B980), ("u_04e350", 0x6F04E350), ("u_04e1d0", 0x6F04E1D0),
    ("u_04ea50", 0x6F04EA50), ("u_04e0b0", 0x6F04E0B0), ("u_04dfa0", 0x6F04DFA0),
    ("u_04e050", 0x6F04E050), ("u_04ecb0", 0x6F04ECB0), ("u_0520f0", 0x6F0520F0),
    ("u_158220", 0x6F158220), ("u_158260", 0x6F158260), ("u_78f430", 0x6F78F430),
    ("u_78f4a0", 0x6F78F4A0), ("u_78f4c0", 0x6F78F4C0), ("u_78f750", 0x6F78F750),
    ("u_78f850", 0x6F78F850), ("u_79d7c0", 0x6F79D7C0), ("u_7aa0c0", 0x6F7AA0C0),
    ("u_1648e0", 0x6F1648E0), ("u_885370", 0x6F885370), ("u_885750", 0x6F885750),
    ("u_8852a0", 0x6F8852A0), ("u_0545c0", 0x6F0545C0), ("u_7a3280", 0x6F7A3280),
    ("u_791c50", 0x6F791C50), ("u_0578d0", 0x6F0578D0), ("u_164400", 0x6F164400),
    ("u_164590", 0x6F164590), ("u_164970", 0x6F164970), ("u_154970", 0x6F154970),
    ("u_bd670", 0x6F7BD670), ("u_5790", 0x6F7B5790), ("u_7d50", 0x6F7A7D50),
    ("u_bad30", 0x6F7BAD30), ("u_4da0", 0x6F7B4DA0), ("u_ae4a0", 0x6F7AE4A0),
    ("u_5850", 0x6F7B5850), ("u_157700", 0x6F157700), ("u_157850", 0x6F157850),
    ("u_158360", 0x6F158360), ("u_157900", 0x6F157900), ("u_1583c0", 0x6F1583C0),
    ("u_158850", 0x6F158850)]}


def verify():
    for tag, label in BODY_ORDER:
        meta = PIN[tag]
        seq, iend, kind, jmax, rets = walk(meta["start"])
        size = iend - meta["start"]
        check(size == meta["size"], "%s size" % tag)
        check(len(seq) == meta["insns"], "%s insns" % tag)
        check(kind == meta["kind"], "%s kind" % tag)
        check(rets == meta["rets"], "%s rets" % tag)
        check(hashlib.sha256(rb(meta["start"], size)).hexdigest() == meta["sha"],
              "%s sha" % tag)
        check(fmt_seq(seq) == meta["seq"], "%s seq" % tag)
    for tag, meta in PIN["census"].items():
        va = CENSUS_KEY.get(tag)
        if va is None:
            continue
        check(rel_census(0xE8, va) == meta["e8"], "%s E8" % tag)
        check(rel_census(0xE9, va) == meta["e9"], "%s E9" % tag)
    # 冲刷对双宿主成对站相隔 8B（census 机器表派生）
    e8bc = PIN["census"]["g1_bc660"]["e8"]
    e89e = PIN["census"]["g1_9e80"]["e8"]
    check(e8bc == [0x6F7AF313, 0x6F7B58DD] and e89e == [0x6F7AE569, 0x6F7AF31B, 0x6F7B58E5],
          "flush-pair census lists")
    check(e89e[1] - e8bc[0] == 8, "flush-pair lease_exec delta 8")
    check(e89e[2] - e8bc[1] == 8, "flush-pair 5850 delta 8")
    # 宿主归容（host_of2 同算法两侧一致）
    for label, meta in PIN["hosts"].items():
        r = host_of2(meta["site"])
        if r is None:
            check(meta["host"] == 0, "%s host none" % label)
        else:
            check(r[0] == meta["host"] and r[1] == meta["iend"] and
                  r[2] == meta["kind"] and r[3] == meta["insns"], "%s host" % label)
    # vt 12 槽（e0214 join）
    check(PIN["vt12"] == [r32(0x6F95211C + 4 * k) for k in range(12)], "vt 12 slots")
    slots = import_slots()
    for va, name in PIN["iat"].items():
        check(slots.get(va, "?") == name, "iat %s" % hx(va))
    for va, s in PIN["strings"].items():
        check(cstr(va) == s, "str %s" % hx(va))
    for va, sites in PIN["unit_dw"].items():
        check(dw_text_census(va) == sites, "unit_dw %s" % hx(va))
    for tag, meta in PIN["aux"].items():
        va = AUX_KEY.get(tag)
        if va is None:
            continue
        seq, iend, kind, jmax, rets = walk(va, cap=8000)
        check(iend - va == meta["size"], "%s aux size" % tag)
        check(len(seq) == meta["insns"], "%s aux insns" % tag)
        check(kind == meta["kind"], "%s aux kind" % tag)
        check(rets == meta["rets"], "%s aux rets" % tag)
    # 语义 needle（SEQ 内容断言·站级）
    seq_of = lambda tag: PIN[tag]["seq"]
    check("|jmp|0x6f04e350" in seq_of("g4_04ea40"), "needle 04ea40 tail")
    check("call|dword ptr [0x6f952128]" in seq_of("g6_9a120"), "needle 9a120 slot3")
    check("call|dword ptr [0x6f952120]" in seq_of("g6_9a120"), "needle 9a120 slot1")
    check("0x6f963044" in seq_of("g2_d90"), "needle d90 trace str")
    check("0x6f962f54" in seq_of("g2_d90"), "needle d90 oslock str")
    check("0x31b" in seq_of("g2_d90"), "needle d90 line")
    check("0x6f158220" in seq_of("g2_d90"), "needle d90 teardown")
    check("0x6f158260" in seq_of("g2_e30"), "needle e30 teardown")
    check("0x80000004" in seq_of("g1_9e80"), "needle 9e80 flavor")
    check("0x6f7b9d50" in seq_of("g1_9e80"), "needle 9e80 callee")
    check("|not|ecx" in seq_of("g1_bbec0"), "needle bbec0 not")
    check("|not|ecx" in seq_of("g1_bc660"), "needle bc660 not")
    check("|mov|ecx, 7" in seq_of("g1_81d0"), "needle 81d0 type7")
    check("0x6f79b980" in seq_of("g1_81d0"), "needle 81d0 callee")
    check("0x410" in seq_of("g6_0300"), "needle 0300 field")
    check("0x3f3f3f3f" in seq_of("g1_a140"), "needle a140 fill")
    check("0x1f9d" in seq_of("g1_a140"), "needle a140 line")
    check("0x54" in seq_of("g1_0870"), "needle 0870 head+0x54")
    check("|ret|0xc" in seq_of("g5_df40"), "needle df40 ret0xc")
    check("|ret|0x14" in seq_of("g5_dee0"), "needle dee0 ret0x14")
    check("6f1205ce" in seq_of("g5_de90"), "needle de90 storm403")


def bd(tag):
    m = PIN[tag]
    return "%s %dB/%d %s sha=%s" % (hx(m["start"]), m["size"], m["insns"], m["kind"],
                                    m["sha"][:16] + "...")


def cs(tag):
    c = PIN["census"][tag]
    return "E8{%s} E9{%s}" % (
        " ".join(hx(x) for x in c["e8"]) or "-", " ".join(hx(x) for x in c["e9"]) or "-")


def render_summary():
    P = PIN
    L = []
    A = L.append
    A("# RENDER-LEASETASK-W2 R247 摘要（evidence/summaries/render-q2lease-ev3.txt）")
    A("# R245 沿留①–⑤承原样＋R246 新增面（E-0291 取证注记十九）＝零桥 capstone＋PE 直读；PIN=builder（.local gen_probe.py）自 Game.dll 机械读数注入零手抄；")
    A("# 探针 --write 双跑＋--check 复跑同哈希；零 War3.exe 启动/attach/运行期探针；零视觉判读；全量未跑〔多窗口令〕。")
    A("# Game.dll sha256 = %s" % GAME_DLL_SHA256)
    A("")

    def hostline(label):
        m = P["hosts"][label]
        if m["host"] == 0:
            return "%s->NO-HOST" % hx(m["site"])
        return "%s∈%s(iend %s %s)" % (hx(m["site"]), hx(m["host"]), hx(m["iend"]), m["kind"])

    A("B① ctx 查找对（R245 沿留①余件·租约域）＝")
    A("  " + bd("g1_afb90") + " caller " + cs("g1_afb90") +
      "＝ae980 四 case 臂 ctx 引用查找体（esi=ecx+4＝ctx+4 视图；ebx=[ebp+8]=handle；edi=handle&3；lock_enter壳[esi+(edi*3+4)*4, idx0]→链头 [esi+edi*12+0x58] 走查 [node+0xc]==ebx（jg 回边）→命中支 [node+0x10] 0x6f152c10 inc（引用计数）＋解锁槽按 edi<4 选 idx{1,0} 于 [ecx+(edi&3+3)*12]→返 node；未命中支 lock_exit 返 0）＝**afb30（abce0 侧·单 idx0 解锁）与 afb90（ae980 侧·双 idx{0,1} 解锁）＝ctx 查找对机读成形（同链同锁族·解锁槽选择异形）**")
    A("  既档引用互证四件＝" + bd("g3_afb30") + " caller E8 恰 4 站 " +
      " ".join(hx(x) for x in P["census"]["g3_afb30"]["e8"]) +
      "（e0341 ev39 体级在档〔95b extent＋恰 4 站表逐位 join〕＝引用即闭）＋" + bd("g3_8200") +
      "（e0341 case3 臂 48b 全形 join：EnterCS→dec [esi+0x41c]→SetEvent体 0x6f1587b0＋LeaveCS→ret 0）＋" +
      bd("g3_8230") + "（e0341 case0 臂 343b extent join：一次门 [+0x424]→[+0x414]=0x6f1645d0→0x6f7ba4a0→0x6f7b0310(3)→0x44b 记录装配→0x6f79d7c0→SetEvent体→GS 尾）＋" +
      bd("g3_155860") + "（8B/3 ret_cc8·imm IAT 0x6f94e188=" + P["iat"].get(0x6F94E188, "?") +
      "＝e0117 指令级转录/e0231 sleep(ecx) 既档·caller 7 站含 CAS-A 0x6f157a0d＋慢路径修复 0x6f15808f＝自旋环既档 join）")
    A("B② 注册对（租约域）＝")
    A("  " + bd("g1_bbec0") + " caller E8 恰 1 站 " + hx(P["census"]["g1_bbec0"]["e8"][0]) +
      "（∈8880 命中支·R245 既档站 join）＝**任务记录卸载叶体**（零 call：esi=[ebp+8]·[esi+4] 块域门→**not ecx 取反惯式**〔R241② 惯式族新实例〕→块链回池址算术（lea/sub/add＋[ecx]=edi 回写）→[ecx+4]=[esi+8] 计数回写→[esi+4]/[esi+8]/[esi+0xc] 三清）")
    A("  " + bd("g1_0870") + " caller E8 恰 1 站 " + hx(P["census"]["g1_0870"]["e8"][0]) +
      "（∈b9d50 注册站·R245 既档 join）＝**第三注册槽（this=0x6fbef89c＝注册 ctx 0x6fbef898+4）登记体**（全局 CS 0x6f1577e0→[rec+0xc] handle 零守卫（非零早退＝重注册拒）→[this+0x18] inc 分配 handle（回绕支 [this+0x1c]=1 旗域）→unit=handle&3 双锁域 {槽A [this+unit*12+0x10] idx0→链走查 [node+0xc]==handle·槽B [链槽基+0x20] idx1→**[this+0x54] 双链头插**（[rec]=旧头·[rec+4]=旧头 prev·旧头 [prev+4]=rec·头=rec）→[rec+0xc]=handle→解锁→LeaveCS→返 handle）＝域谱 {+0x18 handle 计数·+0x1c 回绕旗·+0x54 双链头·链槽 [this+unit*12+0x58]}（与 8880 域形互证异构：8880 锁槽 [this+(unit*3+8)*4]·链头 [this+0x58+unit*12]·单链走查；本体双锁对 [this+(unit*3+4)*4] idx0＋[链槽基+0x20] idx1＋双链头插）")
    A("B③ ae980 分派族四件＋通知面六靶精化＝")
    A("  " + bd("g1_9f70") + " caller " + cs("g1_9f70") +
      "＝清理分派（0x6f156400 close→0x6f156530→Storm!#403 0x6f1205ce free·'BattleNetChat.cpp' 串带）")
    A("  " + bd("g1_a0b0") + " caller " + cs("g1_a0b0") +
      "＝异步装载分派（[esi+0x294] 句柄域 {−1 哨兵→0x6f156400 close＋回写 −1}·[esi+0x24] 位旗 {bit0→0x6f7bcb30·bit1→0x6f7bcb50 双异步步}·+0x18c/0x184/0x298/0x29c 参数域·尾 [esi+0x14]=7+2×(ret≠0)·返 1）＝**ae980 与 filter1（0x6f7aefe0）共享面（caller 两站 join）**")
    A("  " + bd("g1_a140") + " caller " + cs("g1_a140") +
      "＝文件读取分派（[esi+0x178]−[esi+0x3c]→[esi+0x290]·[esi+0x24]==2 门·0x6f1564f0 建读句柄（push 0x3f3f3f3f/'????' 填充·0x80·4·0·edx=0x40000000）→[esi+0x294] 句柄域→失败支 Storm!#401 0x6f120628(0x1f9d 行,'BattleNetChat.cpp',0)→[esi+0x298]；成功支 0x6f156ca0→0x6f7af5a0 关联 [esi+0x184]→0x6f156c80/0x6f156e90 区间读（[esi+0x3c]/[esi+0x178] 界对）→0x6f156400 close＋0x6f156530→[esi+0x14]=2 态·返 0/1）")
    A("  " + bd("g1_81d0") + " caller E8 恰 1 站 " + hx(P["census"]["g1_81d0"]["e8"][0]) +
      "（∈ae980·R245 分派族既档 join）＝薄壳 type7（[ecx+0xc]→[ebp-8]·push [ecx+0x58]·**mov ecx,7**·[ebp-4]=[ebp+8]→0x6f79b980）＝**0x6f79b980（207B/62 ret_cc1 rets[204]·'BattleNet#Recycled#Event#Data' 串同带）＝F5 通知族第六同族成员＝R245『分类型通知面五靶』机读精化＝六靶 {1→0x6f79a120/2→0x6f79a2c0/4→0x6f79abb0/5→0x6f79a1f0/7→0x6f79b980/C→0x6f79afc0}（历史节原文不回改）**")
    A("B④ F5 分发器五胞胎＋0x410 域写站（通知面）＝")
    A("  " + bd("g6_9a120") + " caller E8 恰 1 站（∈0x6f7b72f0 薄壳·R245 既档 join）＝**type1 装配提交体**（SEH 0x6f936388·GS 0x6fb6a774·栈构 cdatastore {[-0x24]=vt 0x6f95211c·[-0x10]=−1 哨兵}→call [0x6f952128]＝vt slot3 0x6f04def0 七参装配（push −3/'BattleNet#Recycled#Event#Data' 0x6fa5d1a4/三出参/push 1/push 0）→0x6f78f430 载荷序列化（edx=[arg]）→0x6f794a60 共享提交（push [ebp+8]）→[ebp-0x18]≠−1 支 call [0x6f952120]＝slot1 0x6f04de90 释放→SEH 尾·ret 4）＝**五胞胎同模板** " +
      "；".join(bd(t) for t in ("g6_9abb0", "g6_9a1f0", "g6_9a2c0", "g6_9afc0")) +
      "＝同 207B/62 ret_cc1 rets[204]·异 SEH scope {0x6f9365f8/0x6f9363b8/0x6f9363e8/0x6f9366e8}·异 serializer {0x6f78f750/0x6f78f4a0/0x6f78f4c0/0x6f78f850}·各唯一 caller＝对应薄壳 {0x6f7b793b/0x6f7b73cd/0x6f7b73fd/0x6f7b7afd}＝R245 薄壳→靶映射机读逐位 join")
    A("  " + bd("g6_0300") + " caller " + cs("g6_0300") +
      "＝**[ecx+0x410] 域写站**（16B 无 call：mov eax,[ebp+8]→mov [ecx+0x410],eax→ret 4·ret_seamless_prologue 尾；caller 三站 {0x6f7ae8fc∈ae980·0x6f7b031f∈0x6f7b0310 arg==0 支〔R245 既档〕·0x6f7b4e08∈0x6f7b4da0}＝0x410 域与 0x3fc 状态码域并列）")
    A("B⑤ filter 子链五件（租约域）＝")
    A("  " + bd("g1_aefe0") + " caller E8 恰 1 站 " + hx(P["census"]["g1_aefe0"]["e8"][0]) +
      "（∈b9d50 filter 对站一·R245 既档 join）＝filter1（0x6f7bd670 walk→0x6f154970→非零支 0x6f7ba0b0 异步分派〔与 ae980 共享面〕→失败支 Storm!#403·'BattleNetChat.cpp'·rets[136,178] 非零早退双支）")
    A("  " + bd("g1_af3c0") + " caller " + cs("g1_af3c0") +
      "＝filter2＝BNCS 文件传输连服装配体（**e0341 ev19『232b 10bb bncs 文件传输连服 cb=0x6f7ae980』extent join**：EnterCS→0x6f164590/0x6f164400 对象面→**push 0x6f7ae980 站 " + hx(0x6F7AF472) + "＝ae980 唯一数据引用〔R245 既档逐位 join〕**→0x6f164970 装载器〔e0341 ev19 全 4 站 caller 归容第②站〕→LeaveCS→GS 尾·rets[229]）")
    A("  " + bd("g1_af570") + " caller " + cs("g1_af570") +
      "＝ae980 case3 臂内薄分派（0x6f7af4b0 case0 链→0x6f7af3c0 filter2·rets[34,42] 早退双支·caller 两站均在 ae980＝R245 case3 既档 join）")
    A("  " + bd("g1_af4b0") + " caller " + cs("g1_af4b0") +
      "＝case0 共享链段（EnterCS→LeaveCS×2·rets[51,68]·caller {0x6f7aeaa5∈ae980 case0 既档站·0x6f7af57b∈af570}）")
    A("  " + bd("g1_af500") + " caller E8 恰 1 站 " + hx(P["census"]["g1_af500"]["e8"][0]) +
      "（∈ae980 case0 续段站·R245 既档 join）＝case0 续段子体＝记录装配族（0x6f1564f0/0x6f156ca0/0x6f7af5a0/0x6f156c80/0x6f156400 五站＝与 g1_a140 同族 callee 谱；R245 叙述的 0x6f164930(15000ms)/0x6f7ba4a0/0x6f24fbf0 站列在 ae980 体内心读（R245 PIN 已钉）非本子体内）")
    A("B⑥ 臂3 冲刷对＋dtor 前置（R246 新增面②）＝")
    A("  " + bd("g1_bc660") + " caller " + cs("g1_bc660") +
      "＝**冲刷对 a＝[ecx]/[ecx+4] 双域选择回池体**（零 call：arg=[ebp+8]≠0→头=[ecx]+arg｜==0→头=[ecx+4]→[edx] 链头门→[edx+4] 计数 **not ecx 取反惯式**→块链回池址算术→[edx]/[edx+4] 双清）")
    A("  " + bd("g1_9e80") + " caller " + cs("g1_9e80") +
      "＝**冲刷体 b＝b9d50 提交壳**（edx=位形 3/5（[rec+0xc] bit31 派生）·flavor 0x80000004·args {[ecx+0x610]/[ecx+0x508] 双域/[rec]}→call 0x6f7b9d50〔caller 站 0x6f7b9eb2＝R245 b9d50 caller 谱既档逐位 join〕·ret 4）＝**双宿主成对站机读**：lease_exec_big 内 {bc660@0x6f7af313→9e80@0x6f7af31b}＋0x6f7b5850 内 {bc660@0x6f7b58dd→9e80@0x6f7b58e5}＝**两宿主皆相隔恰 8B 成对调用（census 派生 delta==8 断言）**＋9e80 第三宿主 " + hostline("h_9e80_ae569") + "（孤站）")
    A("  " + bd("g1_584c0") + " caller E8 恰 1 站 " + hx(P["census"]["g1_584c0"]["e8"][0]) +
      "（∈0x6f1585e0 dtor_a·R243 既档 join）＝**dtor 前置体＝CAS-B 同模板第三实例**（0x6f152af0 xchg 期望置形→0x6f158000 慢路径修复（站 0x6f1584da＝R245 慢路径 caller 4 站表既档逐位 join）·32B/11 ret_seamless_prologue）")
    A("B⑦ 过期扫描体对全 SEQ（锁域·R245 头 15 条升级全 SEQ）＝")
    A("  " + bd("g2_d90") + " caller " + cs("g2_d90") +
      "＝单元A 过期扫描体 147B/56 ret_cc13 rets[124,146]＝GetTickCount[IAT 0x6f94e1d8]→idx=[node] 门 {0/≥0x100 跳过＝R245 头 15 既档 join}→entry 基 [eax*4+0x6fbe0c70]·时间戳 [eax*4+0x6fbe0c80]→elapsed=GetTickCount−[entry+0]→**尾段新钉：CDebugLock 调试桩 call 0x6f0520f0（8 实参含格式串 '%s(%u) : CDebugLock:%08x'＝0x6f963044·位形 0x46/0x54＋0x52/0x57 双派生）＝0x6f0520f0 1B 裸 ret＝编译关断 trace 形→[entry+8] 非零支 push 0x31b/push 'W32\\OsLock.cpp'(0x6f962f54)→0x6f158220 处置体＝**OsLock.cpp:0x31b 过期节点处置域**")
    A("  " + bd("g2_e30") + " caller " + cs("g2_e30") +
      "＝单元B 过期扫描体＝**147B/56 ret_cc13 rets[124,146] 全等孪生**（表域 {0x6fbe2098/0x6fbe20a8}·处置体 0x6f158260·同 OsLock.cpp 串带·sha 差＝单元常量差）")
    A("  宿主谱（host_of2 归容机读）＝d90 {" + hostline("h_d90_157751") + "·" + hostline("h_d90_1578e2") +
      "·0x6f157d62∈0x6f157d50 链走查A〔R245 既档〕·" + hostline("h_d90_15839c") +
      "}｜e30 {" + hostline("h_e30_157992") + "·" + hostline("h_e30_15840e") +
      "·0x6f157d82∈0x6f157d70 链走查B〔R245 既档〕·" + hostline("h_e30_1588a5") +
      "}＝**双单元宿主集对称** {A {0x6f157700/0x6f157850/0x6f158360}｜B {0x6f157900/0x6f1583c0/0x6f158850}}")
    A("  表域读站谱（dw 普查机读·R245 读方谱 join）＝" + "；".join(
        "%s %d 站 {%s}" % (hx(va), len(sites), " ".join(hx(x) for x in sites))
        for va, sites in sorted(P["unit_dw"].items())))
    A("B⑧ 7410 链三体（池域）＝")
    A("  " + bd("g4_78f4e0") + " caller E8 恰 1 站 " + hx(P["census"]["g4_78f4e0"]["e8"][0]) +
      "（∈0x6f7b7410·R245 既档 join）＝**Recycled#Event#Data 载荷序列化体**（esi=[edx]=载荷记录：u32×3 {[esi]/[esi+4]/[esi+8]→0x6f04e1d0＝u32 原语·e0325 join}→cstr [esi+0xc]→0x6f04ea50＝cstr 原语·e0325 join→[esi+0x110]→0x6f04e0b0（81B/38＝u32 姊妹原语·新登记）·ret edi）")
    A("  " + bd("g4_04ea40") + " caller E8 51 站＝**9B/4 jmp_tail_cc7 转发 thunk→0x6f04e350（255B/113 ret_cc1 rets[47,252]＝blob 真体·E8 直呼 23 站）＝e0325『bytes 序列化原语』e0341 ev30 REA 既档 join＋真体形精化（0x6f04ea40=壳·0x6f04e350=真体）**")
    A("  " + bd("g4_794a60") + " caller E8 62 站＝**分类型事件提交共享原语**（GetTickCount[IAT 0x6f94e1d8]→0x6f0578d0→0x6f791c50（cdatastore.h 断言串域）；62 站谱 {56 站 0xD0 步长模板壳族 0x6f79894e..0x6f79b52e＋F5 五件＋0x6f7b7526∈7410〔R245 既档〕}＝R245『type 0x2b push [this+0x58]』既档 join）")
    A("B⑨ vt 0x6f95211c 六槽体（池域·R245 沿留②闭合）＝")
    A("  12 槽机读＝" + " ".join(hx(x) for x in P["vt12"]) + "（e0214 slots[12] 既档逐位 join）")
    A("  " + bd("g5_df40") + "＝slot0 **ret 0xc 存根**（3B/1·e0219 既档 join）")
    A("  " + bd("g5_de90") + "＝slot1 internaldestroy＝**e0319 g8 67b/24 全转录既档引用即闭**（本窗 sha 复核互证·Storm!#403 0x6f1205ce＋cdatastore.h 断言串 0x6f952c38）")
    A("  " + bd("g5_dee0") + "＝slot2 **xor eax,eax/ret 0x14 恒零存根**（5B/2·新钉）")
    A("  " + bd("g5_def0") + "＝slot3 acquire/装配体（77B/28 ret_cc3·Storm!#405 0x6f12062e＋cdatastore.h 断言串 0x6f952c38＝R245『vt[3] 七参装配』与 e0341『空池报警』既档 join）")
    A("  " + bd("g5_eda0") + "＝slot4 deleting-dtor 形（64B/25 ret_seamless_prologue·**'delete' 串 0x6f950b70**＋Storm!#403＋vt 复位 0x6f95211c/slot1 [0x6f952120] 调用）")
    A("  " + bd("g5_2c20") + "＝slot5 **xor eax,eax/ret 恒零存根**（3B/2·新钉）")
    A("B⑩ ba260/ba610 下游五体（R245 沿留④闭合·0x6f154d30 项＝既档 GetTickCount thunk 6B ff25 [0x6f94e1d8]＝e0341 ev6 s7 勘误二既档 join 引用即闭非空洞）＝")
    A("  " + bd("g7_9d600") + " caller E8 恰 1 站 " + hx(P["census"]["g7_9d600"]["e8"][0]) +
      "（∈ba260·R245『通知 0x6f79d600 dl=0x51』既档 join）＝**op 0x51 通知帧构造体**（SEH 0x6f936e21·cdatastorecache<1460> 壳 cell [0x6f973210]×3＋release [0x6f973214]＝e0319 c38 既档 join·vt 0x6f95211c/slot1 [0x6f952120]·u8 0x6f04dfa0 ×2→u16 0x6f04e050→0x6f7aa0c0→回填 0x6f04ecb0→池 0x6f04dc30→0x6f1648e0（135 站共享提交尾）·GS 尾·436B/101＝与 0x6f79d7c0（8230 内站）同尺寸孪生族＝e0341 分派壳同构骨架 BattleNetChat 域同族）")
    A("  " + bd("g7_885770") + " caller " + cs("g7_885770") +
      "＝Warden 域提交编排小体（0x6f885370（345B·**'Maiev.mod'/'WardenClient.cpp' 串带**＝Warden 域锚）→0x6f885750→0x6f8852a0·.data 域 {0x6fb7825c/0x6fb7826c/0x6fb78270}·caller {0x6f7ba438∈ba260〔R245『提交 0x6f885770』既档 join〕·0x6f860f8b∈网络域}·新块+0x10 四 dword 形＝R245 叙述 join）")
    A("  " + bd("g7_bb250") + " caller " + cs("g7_bb250") +
      "＝元素环步进体（R245『元素环 src 0x20/dst 0x24 经 0x6f7bb250([esi+0x320])』既档 join＝Storm!#506 0x6f1206e2＋0x6f0545c0＋0x6f7a3280·caller {0x6f7aed26∈ae980·0x6f7ba3ed∈ba260}）")
    A("  " + bd("g7_93d0") + " caller " + cs("g7_93d0") +
      "＝**AUTH_CHECK_CDKEY 数组扩容体**（Storm!#405 0x6f12062e→Storm!#401 0x6f120628→Storm!#403 0x6f1205ce·tag '.?AUAUTH_CHECK_CDKEY@BattleNet@@'(0x6fbb527c) ×3＝R245 ba260 free tag 恰 2 站既档 join＋扩容 0x6f7b93d0 既档 join·144B/56 ret_seamless_prologue·caller {0x6f7ba3ad∈ba260·0x6f7bad73∈0x6f7bad30}）")
    A("  " + bd("g7_30a0") + " caller E8 恰 1 站 " + hx(P["census"]["g7_30a0"]["e8"][0]) +
      "（∈ba610·R245『0x6f7a30a0 dl=0x4b 提交』既档 join）＝**op 0x4b 提交帧构造体**（SEH 0x6f937e11·cdatastorecache<1460> 壳 cell ×3＋vt 面·u8 ×2→u16 ×3→**0x6f04e350 blob 真体**→回填 0x6f04ecb0→池 0x6f04dc30→0x6f1648e0·474B/112＝与 g7_9d600 同骨架姊妹形（op 0x51/0x4b 双通道））")
    A("aux 一级 callee 形表（size/insns/kind/rets 全机读）＝" + "；".join(
        "%s:%dB/%d/%s/%s" % (t, m["size"], m["insns"], m["kind"], m["rets"])
        for t, m in sorted(P["aux"].items())))
    A("IAT 名面＝" + "；".join("%s=%s" % (hx(k), v) for k, v in sorted(P["iat"].items())))
    A("串面＝" + "；".join("%s=%r" % (hx(k), v) for k, v in sorted(P["strings"].items())))
    A("对账＝调度派工令（落库即补位换窗·前身 sess_b6ec50e0 RENDER-LEASETASK-W R246 已落库 5f0412bb9 收班·idle 非判死·其 .local/render-leasetask-w-r246/ 只读参考）＝开工 fetch HEAD==origin/main==5f0412bb9＝台账末节现读第246轮＝R246 沿留①（R245 沿留①–⑤承原样）逐件查库核＝空洞成立（0x6f7afb30/0x6f7b8200/0x6f7b8230 查库命中 e0341 ev39 体级＝引用即闭＋sha/extent 复核互证；0x6f155860 命中 e0117/e0231＝引用即闭；0x6f154d30 命中 e0341 ev6 s7 thunk＝引用即闭；0x6f04ea40 命中 e0341 ev30 REA 批反编译＝壳形精化非空洞）＝取 R247＝「第247轮」台账零命中＝「取证注记十九」e0291 零命中＝件名谱 q2lease_ev3 ls-files 零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件（camstate 系＝BATTLE-CAMFOLLOW-W·grpwire＝BATTLE-GRPWIRE-EV·sdbhost20 两 M·audio-hitcc M）零触碰零卷入＝crates/ 零触碰＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零新 REA job。")
    A("沿留移交（R248 起·按需域窗）＝①锁域读方站宿主归容（0x6f15792a/0x6f157ab6/0x6f157c50/0x6f157e5a 等·锁域窗·承原样）②过期扫描处置体 0x6f158220/0x6f158260 与 OsLock 域宿主 {0x6f157700/0x6f157850/0x6f158360｜0x6f157900/0x6f1583c0/0x6f158850} own-body（锁域窗）③0x6f156xxx 装配族六件 {0x6f156400/0x6f1564f0/0x6f156c80/0x6f156ca0/0x6f156e90/0x6f156530} 与 0x6f7bcb30/bcb50/0x6f7af5a0/0x6f7bd670/0x6f154970 own-body（分派族域窗）④serializer 五形 {0x6f78f430/78f4a0/78f4c0/78f750/78f850} own-body＋0xD0 步长模板壳族 56 站宿主面（提交通道域窗）⑤0x6f04e0b0（81B u32 姊妹原语）业务名与 0x6f164xxx 对象面族 {0x6f164400/0x6f164590/0x6f164970} own-body⑥vt[0] 虚回调目标与运行期接线（R246③④承原样·运行期他机）＝**R245 沿留①–⑤承原样面＋R246 新增②（冲刷对）就此闭合（①内 afb30/8200/8230/155860 既档引用即闭·② vt 六槽/7410 链闭合·③ F5+0300 闭合·④ 下游五体闭合＋154d30 既档 join）**·本刀落库即收班不自任接续〔落库即补位制〕＝检索锚：本刀按提交哈希（本提交）或台账 R247 节「冲刷对就此闭合」句核落库＝提交后收班。")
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
