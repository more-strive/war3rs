# -*- coding: utf-8 -*-
# R245 探针（RENDER-Q2LEASE-EV2·probe_render_q2lease_ev2.py）：R244 沿留移交五面
# ＝A ①lease_exec_big 七臂 callee 六体 own-body（0x6f155f60 CheckRevision／0x6f7ba260 臂0回调／0x6f7ba610 臂5回调／0x6f7b8880 臂6注册／0x6f156110 ExtraWork／0x6f7b7410 六参栈对象链）
# ＝B ②三上游宿主 own-body（0x6f7abce0 393B 真宿主〔R244『0x6f7abd5c 269B』imm32 场址中位伪宿主＝勘正候选成立〕／0x6f7ae980 1602B 拆段／0x6f7b9d50 291B 建记录管线）
# ＝C ③CAS 慢原子 0x6f157a20/0x6f157b00＋修复原语 0x6f158000/0x6f1579b0/0x6f157d50/0x6f157d70 own-body 全 SEQ（0x6f157ed0 own-body 既档引用 e0328 即闭·本窗 sha 复核互证）
# ＝D ④index_entry 表 0x6fbe2098 256×0x14B 布局（init 0x6f157f20 own-body 全 SEQ＋memset 0x1400＋[+8]=自索引 1..254＋旗 [0x6fbe3498]）＋读方谱（表基 DW 5 站/旗 DW 7 站/门 DW 1 站/链头 DW 5 站＋nodefn e30 时间戳读）
# ＝E ⑤owner_pre 分态清理六 callee own-body（0x6f7b72f0/0x6f7b78e0/0x6f7b73b0/0x6f7b73e0/0x6f7b7ae0/0x6f7b0310·Storm!#501 串拷贝模板族＋分类型分发）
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-q2lease-ev2.txt")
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


def dw_data_census(value):
    pat = struct.pack("<I", value)
    hits = []
    for name, sva, vsz, roff, rsz in secs:
        blob = data[roff:roff + rsz]
        i = 0
        while True:
            j = blob.find(pat, i)
            if j < 0:
                break
            hits.append((name, sva + j))
            i = j + 1
    return hits


def backscan(site):
    for back in range(1, 0x500):
        va = site - back
        if rb(va, 3) in PRO_BACK:
            if rb(va - 1, 1) == b"\xcc":
                return va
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


def mini_seq(va, n, stop_ret=True):
    out = []
    cur = va
    for _ in range(n):
        b = rb(cur, 16)
        try:
            ins = next(md.disasm(b, cur))
        except StopIteration:
            break
        out.append("%x|%s|%s|%s" % (cur - va, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        cur += ins.size
        if stop_ret and ins.mnemonic == "ret":
            break
    return NL.join(out)


PIN = {'f1_155f60': {'start': 1863671648, 'size': 428, 'insns': 123, 'kind': 'ret_cc4', 'rets': [132, 425], 'sha': '95b09754d4575ea65426551853768807959be286a3b418e94d9130e8c152eecf', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|81ec2c010000|sub|esp, 0x12c\n9|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\ne|33c5|xor|eax, ebp\n10|8945fc|mov|dword ptr [ebp - 4], eax\n13|8b4508|mov|eax, dword ptr [ebp + 8]\n16|8985d8feffff|mov|dword ptr [ebp - 0x128], eax\n1c|8b450c|mov|eax, dword ptr [ebp + 0xc]\n1f|8985e0feffff|mov|dword ptr [ebp - 0x120], eax\n25|8b4510|mov|eax, dword ptr [ebp + 0x10]\n28|8985e8feffff|mov|dword ptr [ebp - 0x118], eax\n2e|8b4514|mov|eax, dword ptr [ebp + 0x14]\n31|8985dcfeffff|mov|dword ptr [ebp - 0x124], eax\n37|8b4518|mov|eax, dword ptr [ebp + 0x18]\n3a|53|push|ebx\n3b|8985ecfeffff|mov|dword ptr [ebp - 0x114], eax\n41|8bd9|mov|ebx, ecx\n43|8b451c|mov|eax, dword ptr [ebp + 0x1c]\n46|8985f0feffff|mov|dword ptr [ebp - 0x110], eax\n4c|8d85f4feffff|lea|eax, [ebp - 0x10c]\n52|50|push|eax\n53|6a00|push|0\n55|6a00|push|0\n57|53|push|ebx\n58|8995e4feffff|mov|dword ptr [ebp - 0x11c], edx\n5e|c785f4feffff00000000|mov|dword ptr [ebp - 0x10c], 0\n68|e82ba6fcff|call|0x6f1205f8\n6d|85c0|test|eax, eax\n6f|7516|jne|0x6f155fe7\n71|b804000000|mov|eax, 4\n76|5b|pop|ebx\n77|8b4dfc|mov|ecx, dword ptr [ebp - 4]\n7a|33cd|xor|ecx, ebp\n7c|e844b16100|call|0x6f771125\n81|8be5|mov|esp, ebp\n83|5d|pop|ebp\n84|c21800|ret|0x18\n87|56|push|esi\n88|57|push|edi\n89|8d85d4feffff|lea|eax, [ebp - 0x12c]\n8f|c685f8feffff00|mov|byte ptr [ebp - 0x108], 0\n96|50|push|eax\n97|ffb5f4feffff|push|dword ptr [ebp - 0x10c]\n9d|e804316c00|call|0x6f819106\na2|8b85d4feffff|mov|eax, dword ptr [ebp - 0x12c]\na8|85c0|test|eax, eax\naa|740f|je|0x6f15601b\nac|83f805|cmp|eax, 5\naf|730a|jae|0x6f15601b\nb1|be04000000|mov|esi, 4\nb6|e9b1000000|jmp|0x6f1560cc\nbb|8b8df4feffff|mov|ecx, dword ptr [ebp - 0x10c]\nc1|8d85f8feffff|lea|eax, [ebp - 0x108]\nc7|6804010000|push|0x104\ncc|50|push|eax\ncd|8bd3|mov|edx, ebx\ncf|e86cf9ffff|call|0x6f1559a0\nd4|8bf0|mov|esi, eax\nd6|83fe01|cmp|esi, 1\nd9|0f858d000000|jne|0x6f1560cc\ndf|8d85f8feffff|lea|eax, [ebp - 0x108]\ne5|50|push|eax\ne6|ff1570e1946f|call|dword ptr [0x6f94e170]\nec|8bf8|mov|edi, eax\nee|85ff|test|edi, edi\nf0|7505|jne|0x6f156057\nf2|8d7002|lea|esi, [eax + 2]\nf5|eb75|jmp|0x6f1560cc\nf7|687c2e966f|push|0x6f962e7c\nfc|57|push|edi\nfd|ff1568e1946f|call|dword ptr [0x6f94e168]\n103|8bd0|mov|edx, eax\n105|85d2|test|edx, edx\n107|7505|jne|0x6f15606e\n109|8d7002|lea|esi, [eax + 2]\n10c|eb57|jmp|0x6f1560c5\n10e|ffb5e8feffff|push|dword ptr [ebp - 0x118]\n114|83bdf0feffff00|cmp|dword ptr [ebp - 0x110], 0\n11b|b9900d956f|mov|ecx, 0x6f950d90\n120|ffb5e0feffff|push|dword ptr [ebp - 0x120]\n126|8bc1|mov|eax, ecx\n128|ffb5d8feffff|push|dword ptr [ebp - 0x128]\n12e|0f4585f0feffff|cmovne|eax, dword ptr [ebp - 0x110]\n135|ffb5e4feffff|push|dword ptr [ebp - 0x11c]\n13b|83bdecfeffff00|cmp|dword ptr [ebp - 0x114], 0\n142|50|push|eax\n143|8bc1|mov|eax, ecx\n145|0f4585ecfeffff|cmovne|eax, dword ptr [ebp - 0x114]\n14c|50|push|eax\n14d|8b85dcfeffff|mov|eax, dword ptr [ebp - 0x124]\n153|85c0|test|eax, eax\n155|0f45c8|cmovne|ecx, eax\n158|51|push|ecx\n159|ffd2|call|edx\n15b|85c0|test|eax, eax\n15d|b902000000|mov|ecx, 2\n162|0f44f1|cmove|esi, ecx\n165|57|push|edi\n166|ff1564e1946f|call|dword ptr [0x6f94e164]\n16c|8b85f4feffff|mov|eax, dword ptr [ebp - 0x10c]\n172|85c0|test|eax, eax\n174|7406|je|0x6f1560dc\n176|50|push|eax\n177|e8fea4fcff|call|0x6f1205da\n17c|8b3d7ce1946f|mov|edi, dword ptr [0x6f94e17c]\n182|53|push|ebx\n183|ffd7|call|edi\n185|80bdf8feffff00|cmp|byte ptr [ebp - 0x108], 0\n18c|7409|je|0x6f1560f7\n18e|8d85f8feffff|lea|eax, [ebp - 0x108]\n194|50|push|eax\n195|ffd7|call|edi\n197|8b4dfc|mov|ecx, dword ptr [ebp - 4]\n19a|8bc6|mov|eax, esi\n19c|5f|pop|edi\n19d|5e|pop|esi\n19e|33cd|xor|ecx, ebp\n1a0|5b|pop|ebx\n1a1|e81fb06100|call|0x6f771125\n1a6|8be5|mov|esp, ebp\n1a8|5d|pop|ebp\n1a9|c21800|ret|0x18'}, 'f1_ba260': {'start': 1870373472, 'size': 565, 'insns': 138, 'kind': 'ret_cc11', 'rets': [562], 'sha': 'c76491f1be5d4b70ab31533907eb00400693eeafdd2a94676417a034a5402393', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|684b8f936f|push|0x6f938f4b\na|64a100000000|mov|eax, dword ptr fs:[0]\n10|50|push|eax\n11|81ece8000000|sub|esp, 0xe8\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n1c|33c5|xor|eax, ebp\n1e|8945f0|mov|dword ptr [ebp - 0x10], eax\n21|53|push|ebx\n22|56|push|esi\n23|57|push|edi\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n2e|8bf1|mov|esi, ecx\n30|8b7d10|mov|edi, dword ptr [ebp + 0x10]\n33|8d9ee4030000|lea|ebx, [esi + 0x3e4]\n39|8bcb|mov|ecx, ebx\n3b|e840d599ff|call|0x6f1577e0\n40|83befc03000003|cmp|dword ptr [esi + 0x3fc], 3\n47|0f85be010000|jne|0x6f7ba46b\n4d|6a04|push|4\n4f|8bce|mov|ecx, esi\n51|e85a60ffff|call|0x6f7b0310\n56|c78524ffffff00000000|mov|dword ptr [ebp - 0xdc], 0\n60|c78528ffffff00000000|mov|dword ptr [ebp - 0xd8], 0\n6a|c7852cffffff00000000|mov|dword ptr [ebp - 0xd4], 0\n74|c68530ffffff00|mov|byte ptr [ebp - 0xd0], 0\n7b|c645b000|mov|byte ptr [ebp - 0x50], 0\n7f|8b8624030000|mov|eax, dword ptr [esi + 0x324]\n85|898514ffffff|mov|dword ptr [ebp - 0xec], eax\n8b|8b4508|mov|eax, dword ptr [ebp + 8]\n8e|898518ffffff|mov|dword ptr [ebp - 0xe8], eax\n94|8b450c|mov|eax, dword ptr [ebp + 0xc]\n97|89851cffffff|mov|dword ptr [ebp - 0xe4], eax\n9d|8b8694010000|mov|eax, dword ptr [esi + 0x194]\na3|6880000000|push|0x80\na8|898520ffffff|mov|dword ptr [ebp - 0xe0], eax\nae|8d8530ffffff|lea|eax, [ebp - 0xd0]\nb4|57|push|edi\nb5|50|push|eax\nb6|c745fc00000000|mov|dword ptr [ebp - 4], 0\nbd|e8126396ff|call|0x6f120634\nc2|f30f6f8698010000|movdqu|xmm0, xmmword ptr [esi + 0x198]\nca|8bbe8c010000|mov|edi, dword ptr [esi + 0x18c]\nd0|89bd0cffffff|mov|dword ptr [ebp - 0xf4], edi\nd6|f30f7f45b0|movdqu|xmmword ptr [ebp - 0x50], xmm0\ndb|f30f6f86a8010000|movdqu|xmm0, xmmword ptr [esi + 0x1a8]\ne3|f30f7f45c0|movdqu|xmmword ptr [ebp - 0x40], xmm0\ne8|f30f6f86b8010000|movdqu|xmm0, xmmword ptr [esi + 0x1b8]\nf0|f30f7f45d0|movdqu|xmmword ptr [ebp - 0x30], xmm0\nf5|f30f6f86c8010000|movdqu|xmm0, xmmword ptr [esi + 0x1c8]\nfd|f30f7f45e0|movdqu|xmmword ptr [ebp - 0x20], xmm0\n102|3bbd28ffffff|cmp|edi, dword ptr [ebp - 0xd8]\n108|744e|je|0x6f7ba3b8\n10a|85ff|test|edi, edi\n10c|7538|jne|0x6f7ba3a6\n10e|8b852cffffff|mov|eax, dword ptr [ebp - 0xd4]\n114|85c0|test|eax, eax\n116|740e|je|0x6f7ba386\n118|57|push|edi\n119|6afe|push|-2\n11b|687c52bb6f|push|0x6fbb527c\n120|50|push|eax\n121|e8486296ff|call|0x6f1205ce\n126|c78524ffffff00000000|mov|dword ptr [ebp - 0xdc], 0\n130|c78528ffffff00000000|mov|dword ptr [ebp - 0xd8], 0\n13a|c7852cffffff00000000|mov|dword ptr [ebp - 0xd4], 0\n144|eb66|jmp|0x6f7ba40c\n146|57|push|edi\n147|8d8d24ffffff|lea|ecx, [ebp - 0xdc]\n14d|e81ef0ffff|call|0x6f7b93d0\n152|89bd28ffffff|mov|dword ptr [ebp - 0xd8], edi\n158|85ff|test|edi, edi\n15a|7450|je|0x6f7ba40c\n15c|33db|xor|ebx, ebx\n15e|89bd10ffffff|mov|dword ptr [ebp - 0xf0], edi\n164|33ff|xor|edi, edi\n166|eb08|jmp|0x6f7ba3d0\n168|8da42400000000|lea|esp, [esp]\n16f|90|nop|\n170|8b852cffffff|mov|eax, dword ptr [ebp - 0xd4]\n176|8b8e90010000|mov|ecx, dword ptr [esi + 0x190]\n17c|03c7|add|eax, edi\n17e|8b9624030000|mov|edx, dword ptr [esi + 0x324]\n184|03cb|add|ecx, ebx\n186|50|push|eax\n187|ffb620030000|push|dword ptr [esi + 0x320]\n18d|e85e0e0000|call|0x6f7bb250\n192|83c724|add|edi, 0x24\n195|83c320|add|ebx, 0x20\n198|ff8d10ffffff|dec|dword ptr [ebp - 0xf0]\n19e|75d0|jne|0x6f7ba3d0\n1a0|8bbd0cffffff|mov|edi, dword ptr [ebp - 0xf4]\n1a6|8d9ee4030000|lea|ebx, [esi + 0x3e4]\n1ac|8b8e14040000|mov|ecx, dword ptr [esi + 0x414]\n1b2|8d8514ffffff|lea|eax, [ebp - 0xec]\n1b8|50|push|eax\n1b9|b251|mov|dl, 0x51\n1bb|e8e031feff|call|0x6f79d600\n1c0|b8c8d5a56f|mov|eax, 0x6fa5d5c8\n1c5|85ff|test|edi, edi\n1c7|7409|je|0x6f7ba432\n1c9|8b852cffffff|mov|eax, dword ptr [ebp - 0xd4]\n1cf|83c010|add|eax, 0x10\n1d2|6a04|push|4\n1d4|50|push|eax\n1d5|8d4e10|lea|ecx, [esi + 0x10]\n1d8|e833b30c00|call|0x6f885770\n1dd|e8eea899ff|call|0x6f154d30\n1e2|83c00a|add|eax, 0xa\n1e5|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n1ec|89864c100000|mov|dword ptr [esi + 0x104c], eax\n1f2|8b852cffffff|mov|eax, dword ptr [ebp - 0xd4]\n1f8|85c0|test|eax, eax\n1fa|740f|je|0x6f7ba46b\n1fc|6a00|push|0\n1fe|6afe|push|-2\n200|687c52bb6f|push|0x6fbb527c\n205|50|push|eax\n206|e8636196ff|call|0x6f1205ce\n20b|8bcb|mov|ecx, ebx\n20d|e8cedf99ff|call|0x6f158440\n212|b801000000|mov|eax, 1\n217|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n21a|64890d00000000|mov|dword ptr fs:[0], ecx\n221|59|pop|ecx\n222|5f|pop|edi\n223|5e|pop|esi\n224|5b|pop|ebx\n225|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n228|33cd|xor|ecx, ebp\n22a|e8966cfbff|call|0x6f771125\n22f|8be5|mov|esp, ebp\n231|5d|pop|ebp\n232|c20c00|ret|0xc'}, 'f1_ba610': {'start': 1870374416, 'size': 133, 'insns': 41, 'kind': 'ret_cc11', 'rets': [130], 'sha': 'c87b249675c941809d931e01c8ee65ccebefe7ba77d2b583b0e04db0ef82aafc', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|b808100000|mov|eax, 0x1008\n8|e8936cfbff|call|0x6f7712b0\nd|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n12|33c5|xor|eax, ebp\n14|8945fc|mov|dword ptr [ebp - 4], eax\n17|53|push|ebx\n18|8b5d08|mov|ebx, dword ptr [ebp + 8]\n1b|56|push|esi\n1c|8bf1|mov|esi, ecx\n1e|837e5c00|cmp|dword ptr [esi + 0x5c], 0\n22|744a|je|0x6f7ba67e\n24|57|push|edi\n25|8d8ee4030000|lea|ecx, [esi + 0x3e4]\n2b|e8a0d199ff|call|0x6f1577e0\n30|83befc03000005|cmp|dword ptr [esi + 0x3fc], 5\n37|7c29|jl|0x6f7ba672\n39|6804100000|push|0x1004\n3e|8d85f8efffff|lea|eax, [ebp - 0x1008]\n44|53|push|ebx\n45|50|push|eax\n46|e80b74fbff|call|0x6f771a66\n4b|8b8e14040000|mov|ecx, dword ptr [esi + 0x414]\n51|8d85f8efffff|lea|eax, [ebp - 0x1008]\n57|83c40c|add|esp, 0xc\n5a|b24b|mov|dl, 0x4b\n5c|50|push|eax\n5d|e82e8afeff|call|0x6f7a30a0\n62|8d8ee4030000|lea|ecx, [esi + 0x3e4]\n68|e8c3dd99ff|call|0x6f158440\n6d|5f|pop|edi\n6e|8b4dfc|mov|ecx, dword ptr [ebp - 4]\n71|b801000000|mov|eax, 1\n76|5e|pop|esi\n77|33cd|xor|ecx, ebp\n79|5b|pop|ebx\n7a|e8966afbff|call|0x6f771125\n7f|8be5|mov|esp, ebp\n81|5d|pop|ebp\n82|c20400|ret|4'}, 'f1_b8880': {'start': 1870366848, 'size': 201, 'insns': 83, 'kind': 'ret_cc7', 'rets': [117, 198], 'sha': 'fb1d120b77b386f2718de7cbb98a912785198b61e61b7c22e0a37b452cdcd2a0', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|83ec0c|sub|esp, 0xc\n6|53|push|ebx\n7|56|push|esi\n8|8bf1|mov|esi, ecx\na|8b4d08|mov|ecx, dword ptr [ebp + 8]\nd|57|push|edi\ne|8975fc|mov|dword ptr [ebp - 4], esi\n11|33ff|xor|edi, edi\n13|8b590c|mov|ebx, dword ptr [ecx + 0xc]\n16|83c110|add|ecx, 0x10\n19|e822a299ff|call|0x6f152ac0\n1e|85c0|test|eax, eax\n20|754b|jne|0x6f7b88ed\n22|83c604|add|esi, 4\n25|8975f8|mov|dword ptr [ebp - 8], esi\n28|85db|test|ebx, ebx\n2a|7441|je|0x6f7b88ed\n2c|8bc3|mov|eax, ebx\n2e|83e003|and|eax, 3\n31|894508|mov|dword ptr [ebp + 8], eax\n34|6a01|push|1\n36|8d0440|lea|eax, [eax + eax*2]\n39|8d4008|lea|eax, [eax + 8]\n3c|8d0486|lea|eax, [esi + eax*4]\n3f|8bc8|mov|ecx, eax\n41|8945f4|mov|dword ptr [ebp - 0xc], eax\n44|e877ef99ff|call|0x6f157840\n49|8b4d08|mov|ecx, dword ptr [ebp + 8]\n4c|8d0449|lea|eax, [ecx + ecx*2]\n4f|8b748658|mov|esi, dword ptr [esi + eax*4 + 0x58]\n53|85f6|test|esi, esi\n55|7e0c|jle|0x6f7b88e3\n57|395e0c|cmp|dword ptr [esi + 0xc], ebx\n5a|741c|je|0x6f7b88f8\n5c|8b7608|mov|esi, dword ptr [esi + 8]\n5f|85f6|test|esi, esi\n61|7ff4|jg|0x6f7b88d7\n63|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n66|6a01|push|1\n68|e873fb99ff|call|0x6f158460\n6d|8bc7|mov|eax, edi\n6f|5f|pop|edi\n70|5e|pop|esi\n71|5b|pop|ebx\n72|8be5|mov|esp, ebp\n74|5d|pop|ebp\n75|c20400|ret|4\n78|8d5904|lea|ebx, [ecx + 4]\n7b|397e10|cmp|dword ptr [esi + 0x10], edi\n7e|750e|jne|0x6f7b890e\n80|8b4df8|mov|ecx, dword ptr [ebp - 8]\n83|56|push|esi\n84|e8b7350000|call|0x6f7bbec0\n89|bf01000000|mov|edi, 1\n8e|83fbff|cmp|ebx, -1\n91|741d|je|0x6f7b8930\n93|83fb04|cmp|ebx, 4\n96|1bc0|sbb|eax, eax\n98|83e303|and|ebx, 3\n9b|83c303|add|ebx, 3\n9e|40|inc|eax\n9f|50|push|eax\na0|8d045b|lea|eax, [ebx + ebx*2]\na3|8b5dfc|mov|ebx, dword ptr [ebp - 4]\na6|8d0c83|lea|ecx, [ebx + eax*4]\na9|e832fb99ff|call|0x6f158460\nae|eb03|jmp|0x6f7b8933\nb0|8b5dfc|mov|ebx, dword ptr [ebp - 4]\nb3|85ff|test|edi, edi\nb5|74b6|je|0x6f7b88ed\nb7|8b13|mov|edx, dword ptr [ebx]\nb9|8bcb|mov|ecx, ebx\nbb|56|push|esi\nbc|ff12|call|dword ptr [edx]\nbe|8bc7|mov|eax, edi\nc0|5f|pop|edi\nc1|5e|pop|esi\nc2|5b|pop|ebx\nc3|8be5|mov|esp, ebp\nc5|5d|pop|ebp\nc6|c20400|ret|4'}, 'f1_156110': {'start': 1863672080, 'size': 350, 'insns': 106, 'kind': 'ret_cc2', 'rets': [78, 349], 'sha': '795fad06d2faa195be6459d6358a18bf7e1e0a383c8756c151386737907ab6cb', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|81ec18010000|sub|esp, 0x118\n9|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\ne|33c5|xor|eax, ebp\n10|8945fc|mov|dword ptr [ebp - 4], eax\n13|53|push|ebx\n14|8d85f4feffff|lea|eax, [ebp - 0x10c]\n1a|8995f0feffff|mov|dword ptr [ebp - 0x110], edx\n20|50|push|eax\n21|6a00|push|0\n23|8bd9|mov|ebx, ecx\n25|c785f4feffff00000000|mov|dword ptr [ebp - 0x10c], 0\n2f|6a00|push|0\n31|53|push|ebx\n32|e8b1a4fcff|call|0x6f1205f8\n37|85c0|test|eax, eax\n39|7514|jne|0x6f15615f\n3b|b804000000|mov|eax, 4\n40|5b|pop|ebx\n41|8b4dfc|mov|ecx, dword ptr [ebp - 4]\n44|33cd|xor|ecx, ebp\n46|e8caaf6100|call|0x6f771125\n4b|8be5|mov|esp, ebp\n4d|5d|pop|ebp\n4e|c3|ret|\n4f|56|push|esi\n50|57|push|edi\n51|8d85ecfeffff|lea|eax, [ebp - 0x114]\n57|c685f8feffff00|mov|byte ptr [ebp - 0x108], 0\n5e|50|push|eax\n5f|ffb5f4feffff|push|dword ptr [ebp - 0x10c]\n65|e88c2f6c00|call|0x6f819106\n6a|8b85ecfeffff|mov|eax, dword ptr [ebp - 0x114]\n70|85c0|test|eax, eax\n72|740f|je|0x6f156193\n74|83f805|cmp|eax, 5\n77|730a|jae|0x6f156193\n79|be04000000|mov|esi, 4\n7e|e99d000000|jmp|0x6f156230\n83|8b8df4feffff|mov|ecx, dword ptr [ebp - 0x10c]\n89|8d85f8feffff|lea|eax, [ebp - 0x108]\n8f|6804010000|push|0x104\n94|50|push|eax\n95|8bd3|mov|edx, ebx\n97|e8f4f7ffff|call|0x6f1559a0\n9c|8bf0|mov|esi, eax\n9e|83fe01|cmp|esi, 1\na1|757d|jne|0x6f156230\na3|8d85f8feffff|lea|eax, [ebp - 0x108]\na9|50|push|eax\naa|ff1570e1946f|call|dword ptr [0x6f94e170]\nb0|8bf8|mov|edi, eax\nb2|85ff|test|edi, edi\nb4|7505|jne|0x6f1561cb\nb6|8d7002|lea|esi, [eax + 2]\nb9|eb65|jmp|0x6f156230\nbb|688c2e966f|push|0x6f962e8c\nc0|57|push|edi\nc1|ff1568e1946f|call|dword ptr [0x6f94e168]\nc7|8985e8feffff|mov|dword ptr [ebp - 0x118], eax\ncd|85c0|test|eax, eax\ncf|7505|jne|0x6f1561e6\nd1|8d7002|lea|esi, [eax + 2]\nd4|eb43|jmp|0x6f156229\nd6|8b8df0feffff|mov|ecx, dword ptr [ebp - 0x110]\ndc|6804100000|push|0x1004\ne1|6a00|push|0\ne3|51|push|ecx\ne4|e8c1b46100|call|0x6f7716ba\ne9|8b85f0feffff|mov|eax, dword ptr [ebp - 0x110]\nef|83c40c|add|esp, 0xc\nf2|c70002000400|mov|dword ptr [eax], 0x40002\nf8|e8ff2e6c00|call|0x6f81910c\nfd|8b8df0feffff|mov|ecx, dword ptr [ebp - 0x110]\n103|0fb7c0|movzx|eax, ax\n106|894104|mov|dword ptr [ecx + 4], eax\n109|ff95e8feffff|call|dword ptr [ebp - 0x118]\n10f|85c0|test|eax, eax\n111|b802000000|mov|eax, 2\n116|0f44f0|cmove|esi, eax\n119|57|push|edi\n11a|ff1564e1946f|call|dword ptr [0x6f94e164]\n120|8b85f4feffff|mov|eax, dword ptr [ebp - 0x10c]\n126|85c0|test|eax, eax\n128|7406|je|0x6f156240\n12a|50|push|eax\n12b|e89aa3fcff|call|0x6f1205da\n130|8b3d7ce1946f|mov|edi, dword ptr [0x6f94e17c]\n136|53|push|ebx\n137|ffd7|call|edi\n139|80bdf8feffff00|cmp|byte ptr [ebp - 0x108], 0\n140|7409|je|0x6f15625b\n142|8d85f8feffff|lea|eax, [ebp - 0x108]\n148|50|push|eax\n149|ffd7|call|edi\n14b|8b4dfc|mov|ecx, dword ptr [ebp - 4]\n14e|8bc6|mov|eax, esi\n150|5f|pop|edi\n151|5e|pop|esi\n152|33cd|xor|ecx, ebp\n154|5b|pop|ebx\n155|e8bbae6100|call|0x6f771125\n15a|8be5|mov|esp, ebp\n15c|5d|pop|ebp\n15d|c3|ret|'}, 'f1_7410': {'start': 1870361616, 'size': 372, 'insns': 91, 'kind': 'ret_cc12', 'rets': [369], 'sha': '6565a05453bb97786262a6a31410332d349ee973e9f13e69fa3073655cf96d96', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|687b8d936f|push|0x6f938d7b\na|64a100000000|mov|eax, dword ptr fs:[0]\n10|50|push|eax\n11|81ec34010000|sub|esp, 0x134\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n1c|33c5|xor|eax, ebp\n1e|8945f0|mov|dword ptr [ebp - 0x10], eax\n21|53|push|ebx\n22|56|push|esi\n23|57|push|edi\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n2e|8bc1|mov|eax, ecx\n30|8985c0feffff|mov|dword ptr [ebp - 0x140], eax\n36|8b400c|mov|eax, dword ptr [eax + 0xc]\n39|8dbde8feffff|lea|edi, [ebp - 0x118]\n3f|8b7510|mov|esi, dword ptr [ebp + 0x10]\n42|b941000000|mov|ecx, 0x41\n47|8b5d1c|mov|ebx, dword ptr [ebp + 0x1c]\n4a|8985dcfeffff|mov|dword ptr [ebp - 0x124], eax\n50|8b4508|mov|eax, dword ptr [ebp + 8]\n53|8985e0feffff|mov|dword ptr [ebp - 0x120], eax\n59|8b450c|mov|eax, dword ptr [ebp + 0xc]\n5c|8985e4feffff|mov|dword ptr [ebp - 0x11c], eax\n62|8b4518|mov|eax, dword ptr [ebp + 0x18]\n65|f3a5|rep movsd|dword ptr es:[edi], dword ptr [esi]\n67|8945ec|mov|dword ptr [ebp - 0x14], eax\n6a|c785c4feffff1c21956f|mov|dword ptr [ebp - 0x13c], 0x6f95211c\n74|c785c8feffff00000000|mov|dword ptr [ebp - 0x138], 0\n7e|c785ccfeffff00000000|mov|dword ptr [ebp - 0x134], 0\n88|c785d0feffff00000000|mov|dword ptr [ebp - 0x130], 0\n92|c785d4feffff00000000|mov|dword ptr [ebp - 0x12c], 0\n9c|c785d8feffffffffffff|mov|dword ptr [ebp - 0x128], 0xffffffff\na6|6afd|push|-3\na8|68a4d1a56f|push|0x6fa5d1a4\nad|8d85d0feffff|lea|eax, [ebp - 0x130]\nb3|c745fc00000000|mov|dword ptr [ebp - 4], 0\nba|50|push|eax\nbb|8d85ccfeffff|lea|eax, [ebp - 0x134]\nc1|50|push|eax\nc2|8d85c8feffff|lea|eax, [ebp - 0x138]\nc8|50|push|eax\nc9|6a01|push|1\ncb|6a00|push|0\ncd|8d8dc4feffff|lea|ecx, [ebp - 0x13c]\nd3|ff152821956f|call|dword ptr [0x6f952128]\nd9|8d95dcfeffff|lea|edx, [ebp - 0x124]\ndf|8d8dc4feffff|lea|ecx, [ebp - 0x13c]\ne5|e8e67ffdff|call|0x6f78f4e0\nea|85db|test|ebx, ebx\nec|7414|je|0x6f7b7512\nee|8b4520|mov|eax, dword ptr [ebp + 0x20]\nf1|85c0|test|eax, eax\nf3|740d|je|0x6f7b7512\nf5|50|push|eax\nf6|53|push|ebx\nf7|8d8dc4feffff|lea|ecx, [ebp - 0x13c]\nfd|e82e7589ff|call|0x6f04ea40\n102|8b85c0feffff|mov|eax, dword ptr [ebp - 0x140]\n108|8d95c4feffff|lea|edx, [ebp - 0x13c]\n10e|b92b000000|mov|ecx, 0x2b\n113|ff7058|push|dword ptr [eax + 0x58]\n116|e835d5fdff|call|0x6f794a60\n11b|83bdd0feffffff|cmp|dword ptr [ebp - 0x130], -1\n122|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n129|c785c4feffff1c21956f|mov|dword ptr [ebp - 0x13c], 0x6f95211c\n133|7421|je|0x6f7b7566\n135|8d85d0feffff|lea|eax, [ebp - 0x130]\n13b|50|push|eax\n13c|8d85ccfeffff|lea|eax, [ebp - 0x134]\n142|50|push|eax\n143|8d85c8feffff|lea|eax, [ebp - 0x138]\n149|50|push|eax\n14a|8d8dc4feffff|lea|ecx, [ebp - 0x13c]\n150|ff152021956f|call|dword ptr [0x6f952120]\n156|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n159|64890d00000000|mov|dword ptr fs:[0], ecx\n160|59|pop|ecx\n161|5f|pop|edi\n162|5e|pop|esi\n163|5b|pop|ebx\n164|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n167|33cd|xor|ecx, ebp\n169|e8a79bfbff|call|0x6f771125\n16e|8be5|mov|esp, ebp\n170|5d|pop|ebp\n171|c21c00|ret|0x1c'}, 'f2_abce0': {'start': 1870314720, 'size': 393, 'insns': 122, 'kind': 'ret_true_pad', 'rets': [35, 390], 'sha': 'd4986360ff9f90af8d42898e84b13997aca27fd01d3b95228fab8d84bcb468c3', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|b934a9b66f|mov|ecx, 0x6fb6a934\n8|e8236f9aff|call|0x6f152c10\nd|833d30a9b66f00|cmp|dword ptr [0x6fb6a930], 0\n14|7410|je|0x6f7abd06\n16|b934a9b66f|mov|ecx, 0x6fb6a934\n1b|e8c06d9aff|call|0x6f152ac0\n20|33c0|xor|eax, eax\n22|5d|pop|ebp\n23|c21c00|ret|0x1c\n26|8b4510|mov|eax, dword ptr [ebp + 0x10]\n29|57|push|edi\n2a|33ff|xor|edi, edi\n2c|83f803|cmp|eax, 3\n2f|0f8735010000|ja|0x6f7abe4a\n35|56|push|esi\n36|ff24856cbe7a6f|jmp|dword ptr [eax*4 + 0x6f7abe6c]\n3d|ff7514|push|dword ptr [ebp + 0x14]\n40|b920f8be6f|mov|ecx, 0x6fbef820\n45|e8063e0000|call|0x6f7afb30\n4a|8bf0|mov|esi, eax\n4c|85f6|test|esi, esi\n4e|0f8415010000|je|0x6f7abe49\n54|6a01|push|1\n56|6a00|push|0\n58|8d4514|lea|eax, [ebp + 0x14]\n5b|b958e6be6f|mov|ecx, 0x6fbee658\n60|50|push|eax\n61|6a00|push|0\n63|ff7614|push|dword ptr [esi + 0x14]\n66|e89565feff|call|0x6f7922e0\n6b|85c0|test|eax, eax\n6d|0f84eb000000|je|0x6f7abe3e\n73|8bc8|mov|ecx, eax\n75|e8a6c40000|call|0x6f7b8200\n7a|e9cc000000|jmp|0x6f7abe2b\n7f|ff7514|push|dword ptr [ebp + 0x14]\n82|b920f8be6f|mov|ecx, 0x6fbef820\n87|e8c43d0000|call|0x6f7afb30\n8c|8bf0|mov|esi, eax\n8e|85f6|test|esi, esi\n90|0f84d3000000|je|0x6f7abe49\n96|6a01|push|1\n98|6a00|push|0\n9a|8d4514|lea|eax, [ebp + 0x14]\n9d|b958e6be6f|mov|ecx, 0x6fbee658\na2|50|push|eax\na3|6a00|push|0\na5|ff7614|push|dword ptr [esi + 0x14]\na8|e85365feff|call|0x6f7922e0\nad|85c0|test|eax, eax\naf|0f84a9000000|je|0x6f7abe3e\nb5|56|push|esi\nb6|ff750c|push|dword ptr [ebp + 0xc]\nb9|8bc8|mov|ecx, eax\nbb|ff7508|push|dword ptr [ebp + 8]\nbe|e88dc40000|call|0x6f7b8230\nc3|e983000000|jmp|0x6f7abe2b\nc8|ff7514|push|dword ptr [ebp + 0x14]\ncb|b920f8be6f|mov|ecx, 0x6fbef820\nd0|e87b3d0000|call|0x6f7afb30\nd5|8bf0|mov|esi, eax\nd7|85f6|test|esi, esi\nd9|0f848a000000|je|0x6f7abe49\ndf|6a01|push|1\ne1|6a00|push|0\ne3|8d4514|lea|eax, [ebp + 0x14]\ne6|b958e6be6f|mov|ecx, 0x6fbee658\neb|50|push|eax\nec|6a00|push|0\nee|ff7614|push|dword ptr [esi + 0x14]\nf1|e80a65feff|call|0x6f7922e0\nf6|85c0|test|eax, eax\nf8|7464|je|0x6f7abe3e\nfa|8bc8|mov|ecx, eax\nfc|e8afc50000|call|0x6f7b8390\n101|eb48|jmp|0x6f7abe2b\n103|ff7514|push|dword ptr [ebp + 0x14]\n106|b920f8be6f|mov|ecx, 0x6fbef820\n10b|e8403d0000|call|0x6f7afb30\n110|8bf0|mov|esi, eax\n112|85f6|test|esi, esi\n114|7453|je|0x6f7abe49\n116|6a01|push|1\n118|6a00|push|0\n11a|8d4514|lea|eax, [ebp + 0x14]\n11d|b958e6be6f|mov|ecx, 0x6fbee658\n122|50|push|eax\n123|6a00|push|0\n125|ff7614|push|dword ptr [esi + 0x14]\n128|e8d364feff|call|0x6f7922e0\n12d|85c0|test|eax, eax\n12f|742d|je|0x6f7abe3e\n131|8b550c|mov|edx, dword ptr [ebp + 0xc]\n134|8b4d08|mov|ecx, dword ptr [ebp + 8]\n137|68f0287b6f|push|0x6f7b28f0\n13c|ff7520|push|dword ptr [ebp + 0x20]\n13f|ff751c|push|dword ptr [ebp + 0x1c]\n142|ff7518|push|dword ptr [ebp + 0x18]\n145|50|push|eax\n146|e8a58cfeff|call|0x6f794ad0\n14b|6a01|push|1\n14d|6a00|push|0\n14f|ff7514|push|dword ptr [ebp + 0x14]\n152|b958e6be6f|mov|ecx, 0x6fbee658\n157|8bf8|mov|edi, eax\n159|e8028afeff|call|0x6f794840\n15e|56|push|esi\n15f|b920f8be6f|mov|ecx, 0x6fbef820\n164|e897c90000|call|0x6f7b87e0\n169|5e|pop|esi\n16a|b934a9b66f|mov|ecx, 0x6fb6a934\n16f|e86c6c9aff|call|0x6f152ac0\n174|85c0|test|eax, eax\n176|750a|jne|0x6f7abe62\n178|b938a9b66f|mov|ecx, 0x6fb6a938\n17d|e84ec99aff|call|0x6f1587b0\n182|8bc7|mov|eax, edi\n184|5f|pop|edi\n185|5d|pop|ebp\n186|c21c00|ret|0x1c'}, 'f2_ae980': {'start': 1870326144, 'size': 1602, 'insns': 420, 'kind': 'ret_true_pad', 'rets': [1599], 'sha': 'ef0c892a7c27e9a26d7f26545573017077d6ba3027070e7efe0fb621bf01f12c', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68f486936f|push|0x6f9386f4\na|64a100000000|mov|eax, dword ptr fs:[0]\n10|50|push|eax\n11|81ec20060000|sub|esp, 0x620\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n1c|33c5|xor|eax, ebp\n1e|8945f0|mov|dword ptr [ebp - 0x10], eax\n21|53|push|ebx\n22|56|push|esi\n23|57|push|edi\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n2e|8b4508|mov|eax, dword ptr [ebp + 8]\n31|b934a9b66f|mov|ecx, 0x6fb6a934\n36|8b7514|mov|esi, dword ptr [ebp + 0x14]\n39|8985fcf9ffff|mov|dword ptr [ebp - 0x604], eax\n3f|8b4518|mov|eax, dword ptr [ebp + 0x18]\n42|8985f8f9ffff|mov|dword ptr [ebp - 0x608], eax\n48|8b4520|mov|eax, dword ptr [ebp + 0x20]\n4b|898500faffff|mov|dword ptr [ebp - 0x600], eax\n51|e83a429aff|call|0x6f152c10\n56|833d30a9b66f00|cmp|dword ptr [0x6fb6a930], 0\n5d|7411|je|0x6f7ae9f0\n5f|b934a9b66f|mov|ecx, 0x6fb6a934\n64|e8d7409aff|call|0x6f152ac0\n69|33c0|xor|eax, eax\n6b|e9b4050000|jmp|0x6f7aefa4\n70|8b4510|mov|eax, dword ptr [ebp + 0x10]\n73|33db|xor|ebx, ebx\n75|83f803|cmp|eax, 3\n78|0f878c050000|ja|0x6f7aef8a\n7e|ff2485c4ef7a6f|jmp|dword ptr [eax*4 + 0x6f7aefc4]\n85|56|push|esi\n86|b998f8be6f|mov|ecx, 0x6fbef898\n8b|e880110000|call|0x6f7afb90\n90|8bf0|mov|esi, eax\n92|85f6|test|esi, esi\n94|0f8470050000|je|0x6f7aef8a\n9a|6a01|push|1\n9c|6a00|push|0\n9e|8d85fcf9ffff|lea|eax, [ebp - 0x604]\na4|b958e6be6f|mov|ecx, 0x6fbee658\na9|50|push|eax\naa|6a00|push|0\nac|ff7618|push|dword ptr [esi + 0x18]\naf|e8ac38feff|call|0x6f7922e0\nb4|8bf8|mov|edi, eax\nb6|85ff|test|edi, edi\nb8|0f8441050000|je|0x6f7aef7f\nbe|56|push|esi\nbf|8bcf|mov|ecx, edi\nc1|e82a0b0000|call|0x6f7af570\nc6|85c0|test|eax, eax\nc8|7508|jne|0x6f7aea52\nca|56|push|esi\ncb|8bcf|mov|ecx, edi\ncd|e84e060000|call|0x6f7af0a0\nd2|6a01|push|1\nd4|6a00|push|0\nd6|ffb5fcf9ffff|push|dword ptr [ebp - 0x604]\ndc|b958e6be6f|mov|ecx, 0x6fbee658\ne1|e8da5dfeff|call|0x6f794840\ne6|e914050000|jmp|0x6f7aef7f\neb|56|push|esi\nec|b998f8be6f|mov|ecx, 0x6fbef898\nf1|e81a110000|call|0x6f7afb90\nf6|8bf8|mov|edi, eax\nf8|85ff|test|edi, edi\nfa|0f840a050000|je|0x6f7aef8a\n100|6a01|push|1\n102|6a00|push|0\n104|8d8500faffff|lea|eax, [ebp - 0x600]\n10a|b958e6be6f|mov|ecx, 0x6fbee658\n10f|50|push|eax\n110|6a00|push|0\n112|ff7718|push|dword ptr [edi + 0x18]\n115|e84638feff|call|0x6f7922e0\n11a|85c0|test|eax, eax\n11c|0f84e8000000|je|0x6f7aeb8a\n122|57|push|edi\n123|8bc8|mov|ecx, eax\n125|e8060a0000|call|0x6f7af4b0\n12a|6a01|push|1\n12c|6a00|push|0\n12e|ffb500faffff|push|dword ptr [ebp - 0x600]\n134|b958e6be6f|mov|ecx, 0x6fbee658\n139|8bf0|mov|esi, eax\n13b|e8805dfeff|call|0x6f794840\n140|85f6|test|esi, esi\n142|0f85c2000000|jne|0x6f7aeb8a\n148|837f2402|cmp|dword ptr [edi + 0x24], 2\n14c|750e|jne|0x6f7aeadc\n14e|8d5740|lea|edx, [edi + 0x40]\n151|8d4f70|lea|ecx, [edi + 0x70]\n154|e8270a0000|call|0x6f7af500\n159|89473c|mov|dword ptr [edi + 0x3c], eax\n15c|8b9dfcf9ffff|mov|ebx, dword ptr [ebp - 0x604]\n162|ba983a0000|mov|edx, 0x3a98\n167|8bcb|mov|ecx, ebx\n169|e8425e9bff|call|0x6f164930\n16e|b202|mov|dl, 2\n170|8bcb|mov|ecx, ebx\n172|e8a9b90000|call|0x6f7ba4a0\n177|8d8d04faffff|lea|ecx, [ebp - 0x5fc]\n17d|e8ee10aaff|call|0x6f24fbf0\n182|8d572c|lea|edx, [edi + 0x2c]\n185|c745fc00000000|mov|dword ptr [ebp - 4], 0\n18c|8d8d04faffff|lea|ecx, [ebp - 0x5fc]\n192|e8b9b2ffff|call|0x6f7a9dd0\n197|6a00|push|0\n199|8d85fcf9ffff|lea|eax, [ebp - 0x604]\n19f|50|push|eax\n1a0|8d8500faffff|lea|eax, [ebp - 0x600]\n1a6|50|push|eax\n1a7|8d8d04faffff|lea|ecx, [ebp - 0x5fc]\n1ad|e8fef089ff|call|0x6f04dc30\n1b2|ffb5fcf9ffff|push|dword ptr [ebp - 0x604]\n1b8|8b9500faffff|mov|edx, dword ptr [ebp - 0x600]\n1be|8bcb|mov|ecx, ebx\n1c0|e89b5d9bff|call|0x6f1648e0\n1c5|8d8d04faffff|lea|ecx, [ebp - 0x5fc]\n1cb|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n1d2|e87919aaff|call|0x6f2504d0\n1d7|8b4f28|mov|ecx, dword ptr [edi + 0x28]\n1da|c7471404000000|mov|dword ptr [edi + 0x14], 4\n1e1|85c9|test|ecx, ecx\n1e3|7420|je|0x6f7aeb85\n1e5|83c11c|add|ecx, 0x1c\n1e8|e8738c9aff|call|0x6f1577e0\n1ed|8bcb|mov|ecx, ebx\n1ef|e85c5a9bff|call|0x6f1645d0\n1f4|8b4f28|mov|ecx, dword ptr [edi + 0x28]\n1f7|894134|mov|dword ptr [ecx + 0x34], eax\n1fa|8b4f28|mov|ecx, dword ptr [edi + 0x28]\n1fd|83c11c|add|ecx, 0x1c\n200|e8bb989aff|call|0x6f158440\n205|bb01000000|mov|ebx, 1\n20a|57|push|edi\n20b|e9f0030000|jmp|0x6f7aef80\n210|56|push|esi\n211|b998f8be6f|mov|ecx, 0x6fbef898\n216|e8f50f0000|call|0x6f7afb90\n21b|8bf0|mov|esi, eax\n21d|85f6|test|esi, esi\n21f|0f84e5030000|je|0x6f7aef8a\n225|8b4614|mov|eax, dword ptr [esi + 0x14]\n228|33ff|xor|edi, edi\n22a|83f802|cmp|eax, 2\n22d|740c|je|0x6f7aebbb\n22f|83f806|cmp|eax, 6\n232|750c|jne|0x6f7aebc0\n234|8bce|mov|ecx, esi\n236|e8b5b30000|call|0x6f7b9f70\n23b|bf01000000|mov|edi, 1\n240|8b4e28|mov|ecx, dword ptr [esi + 0x28]\n243|85c9|test|ecx, ecx\n245|7428|je|0x6f7aebef\n247|83c11c|add|ecx, 0x1c\n24a|e8118c9aff|call|0x6f1577e0\n24f|8b4628|mov|eax, dword ptr [esi + 0x28]\n252|8b4834|mov|ecx, dword ptr [eax + 0x34]\n255|85c9|test|ecx, ecx\n257|740b|je|0x6f7aebe4\n259|e8125a9bff|call|0x6f1645f0\n25e|8b4628|mov|eax, dword ptr [esi + 0x28]\n261|895834|mov|dword ptr [eax + 0x34], ebx\n264|8b4e28|mov|ecx, dword ptr [esi + 0x28]\n267|83c11c|add|ecx, 0x1c\n26a|e851989aff|call|0x6f158440\n26f|6a01|push|1\n271|6a00|push|0\n273|8d8500faffff|lea|eax, [ebp - 0x600]\n279|b958e6be6f|mov|ecx, 0x6fbee658\n27e|50|push|eax\n27f|6a00|push|0\n281|ff7618|push|dword ptr [esi + 0x18]\n284|e8d736feff|call|0x6f7922e0\n289|8985fcf9ffff|mov|dword ptr [ebp - 0x604], eax\n28f|85c0|test|eax, eax\n291|0f8468030000|je|0x6f7aef7f\n297|85ff|test|edi, edi\n299|7412|je|0x6f7aec2d\n29b|56|push|esi\n29c|8bc8|mov|ecx, eax\n29e|e84d090000|call|0x6f7af570\n2a3|85c0|test|eax, eax\n2a5|750e|jne|0x6f7aec35\n2a7|8b85fcf9ffff|mov|eax, dword ptr [ebp - 0x604]\n2ad|56|push|esi\n2ae|8bc8|mov|ecx, eax\n2b0|e86b040000|call|0x6f7af0a0\n2b5|6a01|push|1\n2b7|6a00|push|0\n2b9|ffb500faffff|push|dword ptr [ebp - 0x600]\n2bf|b958e6be6f|mov|ecx, 0x6fbee658\n2c4|e8f75bfeff|call|0x6f794840\n2c9|e931030000|jmp|0x6f7aef7f\n2ce|56|push|esi\n2cf|b998f8be6f|mov|ecx, 0x6fbef898\n2d4|e8370f0000|call|0x6f7afb90\n2d9|8bf0|mov|esi, eax\n2db|85f6|test|esi, esi\n2dd|0f8427030000|je|0x6f7aef8a\n2e3|837e1404|cmp|dword ptr [esi + 0x14], 4\n2e7|bb01000000|mov|ebx, 1\n2ec|8b7d1c|mov|edi, dword ptr [ebp + 0x1c]\n2ef|0f8540010000|jne|0x6f7aedb5\n2f5|57|push|edi\n2f6|ffb5f8f9ffff|push|dword ptr [ebp - 0x608]\n2fc|8d8dd4f9ffff|lea|ecx, [ebp - 0x62c]\n302|e849e687ff|call|0x6f02d2d0\n307|8d85f4f9ffff|lea|eax, [ebp - 0x60c]\n30d|895dfc|mov|dword ptr [ebp - 4], ebx\n310|50|push|eax\n311|8d8dd4f9ffff|lea|ecx, [ebp - 0x62c]\n317|c785f4f9ffff00000000|mov|dword ptr [ebp - 0x60c], 0\n321|e84ae889ff|call|0x6f04d4f0\n326|8b85e8f9ffff|mov|eax, dword ptr [ebp - 0x618]\n32c|3b85e4f9ffff|cmp|eax, dword ptr [ebp - 0x61c]\n332|0f87eb000000|ja|0x6f7aeda3\n338|53|push|ebx\n339|6a00|push|0\n33b|8d85f0f9ffff|lea|eax, [ebp - 0x610]\n341|c645d000|mov|byte ptr [ebp - 0x30], 0\n345|50|push|eax\n346|6a00|push|0\n348|ff7618|push|dword ptr [esi + 0x18]\n34b|b958e6be6f|mov|ecx, 0x6fbee658\n350|e80b36feff|call|0x6f7922e0\n355|85c0|test|eax, eax\n357|7436|je|0x6f7aed0f\n359|83b88c01000000|cmp|dword ptr [eax + 0x18c], 0\n360|7619|jbe|0x6f7aecfb\n362|8b8090010000|mov|eax, dword ptr [eax + 0x190]\n368|f30f6f00|movdqu|xmm0, xmmword ptr [eax]\n36c|f30f7f45d0|movdqu|xmmword ptr [ebp - 0x30], xmm0\n371|f30f6f4010|movdqu|xmm0, xmmword ptr [eax + 0x10]\n376|f30f7f45e0|movdqu|xmmword ptr [ebp - 0x20], xmm0\n37b|6a01|push|1\n37d|6a00|push|0\n37f|ffb5f0f9ffff|push|dword ptr [ebp - 0x610]\n385|b958e6be6f|mov|ecx, 0x6fbee658\n38a|e8315bfeff|call|0x6f794840\n38f|e81c609aff|call|0x6f154d30\n394|8bd0|mov|edx, eax\n396|8d4dd0|lea|ecx, [ebp - 0x30]\n399|8d464c|lea|eax, [esi + 0x4c]\n39c|895648|mov|dword ptr [esi + 0x48], edx\n39f|50|push|eax\n3a0|ffb5f4f9ffff|push|dword ptr [ebp - 0x60c]\n3a6|e825c50000|call|0x6f7bb250\n3ab|8d8d04faffff|lea|ecx, [ebp - 0x5fc]\n3b1|e8ba0eaaff|call|0x6f24fbf0\n3b6|8d563c|lea|edx, [esi + 0x3c]\n3b9|c645fc02|mov|byte ptr [ebp - 4], 2\n3bd|8d8d04faffff|lea|ecx, [ebp - 0x5fc]\n3c3|e828b0ffff|call|0x6f7a9d70\n3c8|6a00|push|0\n3ca|8d85f0f9ffff|lea|eax, [ebp - 0x610]\n3d0|50|push|eax\n3d1|8d85ecf9ffff|lea|eax, [ebp - 0x614]\n3d7|50|push|eax\n3d8|8d8d04faffff|lea|ecx, [ebp - 0x5fc]\n3de|e8cdee89ff|call|0x6f04dc30\n3e3|ffb5f0f9ffff|push|dword ptr [ebp - 0x610]\n3e9|8b95ecf9ffff|mov|edx, dword ptr [ebp - 0x614]\n3ef|8b8dfcf9ffff|mov|ecx, dword ptr [ebp - 0x604]\n3f5|e8665b9bff|call|0x6f1648e0\n3fa|8d8d04faffff|lea|ecx, [ebp - 0x5fc]\n400|c645fc01|mov|byte ptr [ebp - 4], 1\n404|e84717aaff|call|0x6f2504d0\n409|8b8500faffff|mov|eax, dword ptr [ebp - 0x600]\n40f|8385f8f9ffff04|add|dword ptr [ebp - 0x608], 4\n416|830004|add|dword ptr [eax], 4\n419|83ef04|sub|edi, 4\n41c|c7461405000000|mov|dword ptr [esi + 0x14], 5\n423|8d8dd4f9ffff|lea|ecx, [ebp - 0x62c]\n429|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n430|e84bf587ff|call|0x6f02e300\n435|837e1405|cmp|dword ptr [esi + 0x14], 5\n439|0f8500010000|jne|0x6f7aeebf\n43f|57|push|edi\n440|ffb5f8f9ffff|push|dword ptr [ebp - 0x608]\n446|8d4dd8|lea|ecx, [ebp - 0x28]\n449|e802e587ff|call|0x6f02d2d0\n44e|8d85f4f9ffff|lea|eax, [ebp - 0x60c]\n454|c745fc03000000|mov|dword ptr [ebp - 4], 3\n45b|50|push|eax\n45c|8d4dd8|lea|ecx, [ebp - 0x28]\n45f|c785f4f9ffff00000000|mov|dword ptr [ebp - 0x60c], 0\n469|e802e789ff|call|0x6f04d4f0\n46e|8b45ec|mov|eax, dword ptr [ebp - 0x14]\n471|3b45e8|cmp|eax, dword ptr [ebp - 0x18]\n474|0f87ae000000|ja|0x6f7aeea8\n47a|8b8df4f9ffff|mov|ecx, dword ptr [ebp - 0x60c]\n480|8d41e7|lea|eax, [ecx - 0x19]\n483|3d03010000|cmp|eax, 0x103\n488|0f8791000000|ja|0x6f7aee9f\n48e|3bf9|cmp|edi, ecx\n490|0f8292000000|jb|0x6f7aeea8\n496|8b9df8f9ffff|mov|ebx, dword ptr [ebp - 0x608]\n49c|51|push|ecx\n49d|53|push|ebx\n49e|8d8dd4f9ffff|lea|ecx, [ebp - 0x62c]\n4a4|e8a7e487ff|call|0x6f02d2d0\n4a9|8d9674010000|lea|edx, [esi + 0x174]\n4af|c645fc04|mov|byte ptr [ebp - 4], 4\n4b3|8d8dd4f9ffff|lea|ecx, [ebp - 0x62c]\n4b9|e8d29cffff|call|0x6f7a8b10\n4be|8b85e8f9ffff|mov|eax, dword ptr [ebp - 0x618]\n4c4|3b85e4f9ffff|cmp|eax, dword ptr [ebp - 0x61c]\n4ca|741a|je|0x6f7aee66\n4cc|8d8dd4f9ffff|lea|ecx, [ebp - 0x62c]\n4d2|c7461402000000|mov|dword ptr [esi + 0x14], 2\n4d9|33db|xor|ebx, ebx\n4db|c645fc03|mov|byte ptr [ebp - 4], 3\n4df|e89cf487ff|call|0x6f02e300\n4e4|eb42|jmp|0x6f7aeea8\n4e6|8b8d00faffff|mov|ecx, dword ptr [ebp - 0x600]\n4ec|8b85f4f9ffff|mov|eax, dword ptr [ebp - 0x60c]\n4f2|03d8|add|ebx, eax\n4f4|899df8f9ffff|mov|dword ptr [ebp - 0x608], ebx\n4fa|2bf8|sub|edi, eax\n4fc|0101|add|dword ptr [ecx], eax\n4fe|8bce|mov|ecx, esi\n500|c7461406000000|mov|dword ptr [esi + 0x14], 6\n507|e8b4b20000|call|0x6f7ba140\n50c|8d8dd4f9ffff|lea|ecx, [ebp - 0x62c]\n512|c645fc03|mov|byte ptr [ebp - 4], 3\n516|8bd8|mov|ebx, eax\n518|e863f487ff|call|0x6f02e300\n51d|eb09|jmp|0x6f7aeea8\n51f|c7461402000000|mov|dword ptr [esi + 0x14], 2\n526|33db|xor|ebx, ebx\n528|8d4dd8|lea|ecx, [ebp - 0x28]\n52b|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n532|e849f487ff|call|0x6f02e300\n537|85db|test|ebx, ebx\n539|0f84c0000000|je|0x6f7aef7f\n53f|837e1406|cmp|dword ptr [esi + 0x14], 6\n543|0f85b6000000|jne|0x6f7aef7f\n549|ffb500faffff|push|dword ptr [ebp - 0x600]\n54f|8bce|mov|ecx, esi\n551|57|push|edi\n552|ffb5f8f9ffff|push|dword ptr [ebp - 0x608]\n558|e8f3b00000|call|0x6f7b9fd0\n55d|8bd8|mov|ebx, eax\n55f|85db|test|ebx, ebx\n561|0f8498000000|je|0x6f7aef7f\n567|817e2002000080|cmp|dword ptr [esi + 0x20], 0x80000002\n56e|7578|jne|0x6f7aef68\n570|8b8690020000|mov|eax, dword ptr [esi + 0x290]\n576|bf64000000|mov|edi, 0x64\n57b|85c0|test|eax, eax\n57d|7421|je|0x6f7aef20\n57f|8b4e3c|mov|ecx, dword ptr [esi + 0x3c]\n582|8bd7|mov|edx, edi\n584|8b869c020000|mov|eax, dword ptr [esi + 0x29c]\n58a|03c1|add|eax, ecx\n58c|038e90020000|add|ecx, dword ptr [esi + 0x290]\n592|f7e2|mul|edx\n594|6a00|push|0\n596|51|push|ecx\n597|52|push|edx\n598|50|push|eax\n599|e86232fcff|call|0x6f772180\n59e|8bf8|mov|edi, eax\n5a0|3bbea0020000|cmp|edi, dword ptr [esi + 0x2a0]\n5a6|7440|je|0x6f7aef68\n5a8|6a01|push|1\n5aa|6a00|push|0\n5ac|8d85ecf9ffff|lea|eax, [ebp - 0x614]\n5b2|89bea0020000|mov|dword ptr [esi + 0x2a0], edi\n5b8|50|push|eax\n5b9|6a00|push|0\n5bb|ff7618|push|dword ptr [esi + 0x18]\n5be|b958e6be6f|mov|ecx, 0x6fbee658\n5c3|e89833feff|call|0x6f7922e0\n5c8|85c0|test|eax, eax\n5ca|741c|je|0x6f7aef68\n5cc|57|push|edi\n5cd|8bc8|mov|ecx, eax\n5cf|e87c920000|call|0x6f7b81d0\n5d4|6a01|push|1\n5d6|6a00|push|0\n5d8|ffb5ecf9ffff|push|dword ptr [ebp - 0x614]\n5de|b958e6be6f|mov|ecx, 0x6fbee658\n5e3|e8d858feff|call|0x6f794840\n5e8|8b869c020000|mov|eax, dword ptr [esi + 0x29c]\n5ee|3b8690020000|cmp|eax, dword ptr [esi + 0x290]\n5f4|7509|jne|0x6f7aef7f\n5f6|8bce|mov|ecx, esi\n5f8|e833b10000|call|0x6f7ba0b0\n5fd|33db|xor|ebx, ebx\n5ff|56|push|esi\n600|b998f8be6f|mov|ecx, 0x6fbef898\n605|e8f6980000|call|0x6f7b8880\n60a|b934a9b66f|mov|ecx, 0x6fb6a934\n60f|e82c3b9aff|call|0x6f152ac0\n614|85c0|test|eax, eax\n616|750a|jne|0x6f7aefa2\n618|b938a9b66f|mov|ecx, 0x6fb6a938\n61d|e80e989aff|call|0x6f1587b0\n622|8bc3|mov|eax, ebx\n624|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n627|64890d00000000|mov|dword ptr fs:[0], ecx\n62e|59|pop|ecx\n62f|5f|pop|edi\n630|5e|pop|esi\n631|5b|pop|ebx\n632|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n635|33cd|xor|ecx, ebp\n637|e86921fcff|call|0x6f771125\n63c|8be5|mov|esp, ebp\n63e|5d|pop|ebp\n63f|c21c00|ret|0x1c'}, 'f2_b9d50': {'start': 1870372176, 'size': 291, 'insns': 78, 'kind': 'ret_cc13', 'rets': [288], 'sha': '70804214bb1c94d3c29c89421149f3e435dd81876dada306b27b61ce8bacc041', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|57|push|edi\n5|6a00|push|0\n7|68f4210000|push|0x21f4\nc|68dcd3a56f|push|0x6fa5d3dc\n11|68a8020000|push|0x2a8\n16|8bf9|mov|edi, ecx\n18|e8bb6896ff|call|0x6f120628\n1d|8bf0|mov|esi, eax\n1f|85f6|test|esi, esi\n21|742f|je|0x6f7b9da2\n23|c7460400000000|mov|dword ptr [esi + 4], 0\n2a|c7460800000000|mov|dword ptr [esi + 8], 0\n31|c7460c00000000|mov|dword ptr [esi + 0xc], 0\n38|c7461000000000|mov|dword ptr [esi + 0x10], 0\n3f|c70698d3a56f|mov|dword ptr [esi], 0x6fa5d398\n45|c6467000|mov|byte ptr [esi + 0x70], 0\n49|c6868c01000000|mov|byte ptr [esi + 0x18c], 0\n50|eb02|jmp|0x6f7b9da4\n52|33f6|xor|esi, esi\n54|8d4e10|lea|ecx, [esi + 0x10]\n57|e8648e99ff|call|0x6f152c10\n5c|8b4d18|mov|ecx, dword ptr [ebp + 0x18]\n5f|c7461400000000|mov|dword ptr [esi + 0x14], 0\n66|8b470c|mov|eax, dword ptr [edi + 0xc]\n69|894618|mov|dword ptr [esi + 0x18], eax\n6c|8b4508|mov|eax, dword ptr [ebp + 8]\n6f|894620|mov|dword ptr [esi + 0x20], eax\n72|8b450c|mov|eax, dword ptr [ebp + 0xc]\n75|894624|mov|dword ptr [esi + 0x24], eax\n78|8b4520|mov|eax, dword ptr [ebp + 0x20]\n7b|894628|mov|dword ptr [esi + 0x28], eax\n7e|c7461c00000000|mov|dword ptr [esi + 0x1c], 0\n85|c7869002000000000000|mov|dword ptr [esi + 0x290], 0\n8f|c78694020000ffffffff|mov|dword ptr [esi + 0x294], 0xffffffff\n99|c7869802000000000000|mov|dword ptr [esi + 0x298], 0\na3|c7869c02000000000000|mov|dword ptr [esi + 0x29c], 0\nad|c786a002000000000000|mov|dword ptr [esi + 0x2a0], 0\nb7|8b4764|mov|eax, dword ptr [edi + 0x64]\nba|89462c|mov|dword ptr [esi + 0x2c], eax\nbd|8b4768|mov|eax, dword ptr [edi + 0x68]\nc0|894630|mov|dword ptr [esi + 0x30], eax\nc3|8b4510|mov|eax, dword ptr [ebp + 0x10]\nc6|894634|mov|dword ptr [esi + 0x34], eax\nc9|8b4514|mov|eax, dword ptr [ebp + 0x14]\ncc|894638|mov|dword ptr [esi + 0x38], eax\ncf|c7463c00000000|mov|dword ptr [esi + 0x3c], 0\nd6|8b01|mov|eax, dword ptr [ecx]\nd8|894640|mov|dword ptr [esi + 0x40], eax\ndb|8b4104|mov|eax, dword ptr [ecx + 4]\nde|6804010000|push|0x104\ne3|ff751c|push|dword ptr [ebp + 0x1c]\ne6|894644|mov|dword ptr [esi + 0x44], eax\ne9|8d4670|lea|eax, [esi + 0x70]\nec|50|push|eax\ned|e8f26796ff|call|0x6f120634\nf2|56|push|esi\nf3|b99cf8be6f|mov|ecx, 0x6fbef89c\nf8|e8236affff|call|0x6f7b0870\nfd|56|push|esi\nfe|8bcf|mov|ecx, edi\n100|e88b51ffff|call|0x6f7aefe0\n105|85c0|test|eax, eax\n107|750c|jne|0x6f7b9e65\n109|56|push|esi\n10a|8bcf|mov|ecx, edi\n10c|e85f55ffff|call|0x6f7af3c0\n111|85c0|test|eax, eax\n113|7508|jne|0x6f7b9e6d\n115|56|push|esi\n116|8bcf|mov|ecx, edi\n118|e83352ffff|call|0x6f7af0a0\n11d|5f|pop|edi\n11e|5e|pop|esi\n11f|5d|pop|ebp\n120|c21c00|ret|0x1c'}, 'f3_a20': {'start': 1863678496, 'size': 106, 'insns': 49, 'kind': 'ret_cc6', 'rets': [81, 103], 'sha': '61b2b71dd561153075a294a3deef4138ed41fc823049395654ba5138073db2df', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|51|push|ecx\n4|53|push|ebx\n5|56|push|esi\n6|8bc1|mov|eax, ecx\n8|57|push|edi\n9|8bfa|mov|edi, edx\nb|8945fc|mov|dword ptr [ebp - 4], eax\ne|e87dffffff|call|0x6f1579b0\n13|8bd8|mov|ebx, eax\n15|8bcf|mov|ecx, edi\n17|6a00|push|0\n19|8bd3|mov|edx, ebx\n1b|e830b0ffff|call|0x6f152a70\n20|8bf0|mov|esi, eax\n22|85f6|test|esi, esi\n24|7423|je|0x6f157a69\n26|8b5508|mov|edx, dword ptr [ebp + 8]\n29|8bcf|mov|ecx, edi\n2b|56|push|esi\n2c|8d1416|lea|edx, [esi + edx]\n2f|e81cb0ffff|call|0x6f152a70\n34|8bd3|mov|edx, ebx\n36|6a00|push|0\n38|3bf0|cmp|esi, eax\n3a|7418|je|0x6f157a74\n3c|8bcf|mov|ecx, edi\n3e|e80db0ffff|call|0x6f152a70\n43|8bf0|mov|esi, eax\n45|85f6|test|esi, esi\n47|75dd|jne|0x6f157a46\n49|5f|pop|edi\n4a|5e|pop|esi\n4b|8bc3|mov|eax, ebx\n4d|5b|pop|ebx\n4e|8be5|mov|esp, ebp\n50|5d|pop|ebp\n51|c20400|ret|4\n54|8b4dfc|mov|ecx, dword ptr [ebp - 4]\n57|e884050000|call|0x6f158000\n5c|8b4508|mov|eax, dword ptr [ebp + 8]\n5f|5f|pop|edi\n60|03c6|add|eax, esi\n62|5e|pop|esi\n63|5b|pop|ebx\n64|8be5|mov|esp, ebp\n66|5d|pop|ebp\n67|c20400|ret|4'}, 'f3_b00': {'start': 1863678720, 'size': 102, 'insns': 49, 'kind': 'ret_cc10', 'rets': [88, 99], 'sha': 'a559947269c5d7bc3612110d5b34c33f8f682e15d820ab0a8e4656f2fbbc34da', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|51|push|ecx\n4|53|push|ebx\n5|56|push|esi\n6|57|push|edi\n7|8b7d08|mov|edi, dword ptr [ebp + 8]\na|8bda|mov|ebx, edx\nc|894dfc|mov|dword ptr [ebp - 4], ecx\nf|33d2|xor|edx, edx\n11|57|push|edi\n12|8bcb|mov|ecx, ebx\n14|e857afffff|call|0x6f152a70\n19|8bf0|mov|esi, eax\n1b|3bf7|cmp|esi, edi\n1d|7422|je|0x6f157b41\n1f|90|nop|\n20|8bd6|mov|edx, esi\n22|8bcb|mov|ecx, ebx\n24|2b550c|sub|edx, dword ptr [ebp + 0xc]\n27|56|push|esi\n28|e843afffff|call|0x6f152a70\n2d|3bf0|cmp|esi, eax\n2f|742a|je|0x6f157b5b\n31|57|push|edi\n32|33d2|xor|edx, edx\n34|8bcb|mov|ecx, ebx\n36|e835afffff|call|0x6f152a70\n3b|8bf0|mov|esi, eax\n3d|3bf7|cmp|esi, edi\n3f|75df|jne|0x6f157b20\n41|8b4dfc|mov|ecx, dword ptr [ebp - 4]\n44|8bd7|mov|edx, edi\n46|6a01|push|1\n48|e8b3040000|call|0x6f158000\n4d|5f|pop|edi\n4e|5e|pop|esi\n4f|b801000000|mov|eax, 1\n54|5b|pop|ebx\n55|8be5|mov|esp, ebp\n57|5d|pop|ebp\n58|c20800|ret|8\n5b|5f|pop|edi\n5c|5e|pop|esi\n5d|33c0|xor|eax, eax\n5f|5b|pop|ebx\n60|8be5|mov|esp, ebp\n62|5d|pop|ebp\n63|c20800|ret|8'}, 'f3_58000': {'start': 1863680000, 'size': 157, 'insns': 51, 'kind': 'ret_cc3', 'rets': [154], 'sha': '034cf44eb06864602771d0237dab30ee42bae9cc6fb5ee456be8a181509b810d', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|53|push|ebx\n4|56|push|esi\n5|8bf1|mov|esi, ecx\n7|57|push|edi\n8|8bfa|mov|edi, edx\na|8d0cb5400cbe6f|lea|ecx, [esi*4 + 0x6fbe0c40]\n11|e8faabffff|call|0x6f152c10\n16|837d0800|cmp|dword ptr [ebp + 8], 0\n1a|7419|je|0x6f158035\n1c|8bcf|mov|ecx, edi\n1e|8bc6|mov|eax, esi\n20|c1e915|shr|ecx, 0x15\n23|c1e00a|shl|eax, 0xa\n26|03c8|add|ecx, eax\n28|ff348d2cacbd6f|push|dword ptr [ecx*4 + 0x6fbdac2c]\n2f|ff155ce2946f|call|dword ptr [0x6f94e25c]\n35|8d0cb5380cbe6f|lea|ecx, [esi*4 + 0x6fbe0c38]\n3c|e8cfabffff|call|0x6f152c10\n41|25ff070000|and|eax, 0x7ff\n46|c1e60b|shl|esi, 0xb\n49|03f0|add|esi, eax\n4b|81e70000e0ff|and|edi, 0xffe00000\n51|8bd7|mov|edx, edi\n53|8d1cb530ccbd6f|lea|ebx, [esi*4 + 0x6fbdcc30]\n5a|8bcb|mov|ecx, ebx\n5c|e88faaffff|call|0x6f152af0\n61|8bf8|mov|edi, eax\n63|85ff|test|edi, edi\n65|742f|je|0x6f158096\n67|eb07|jmp|0x6f158070\n69|8da42400000000|lea|esp, [esp]\n70|8b35cc84b66f|mov|esi, dword ptr [0x6fb684cc]\n76|8bd7|mov|edx, edi\n78|8bcb|mov|ecx, ebx\n7a|e871aaffff|call|0x6f152af0\n7f|8bf8|mov|edi, eax\n81|85ff|test|edi, edi\n83|7411|je|0x6f158096\n85|e876d7ffff|call|0x6f155800\n8a|4e|dec|esi\n8b|75e9|jne|0x6f158076\n8d|33c9|xor|ecx, ecx\n8f|e8ccd7ffff|call|0x6f155860\n94|ebda|jmp|0x6f158070\n96|5f|pop|edi\n97|5e|pop|esi\n98|5b|pop|ebx\n99|5d|pop|ebp\n9a|c20400|ret|4'}, 'f3_79b0': {'start': 1863678384, 'size': 103, 'insns': 32, 'kind': 'ret_cc9', 'rets': [102], 'sha': '3aa3041c664ff3b6e9126ed12c2aea593348f8ed1856ba4b4f8085bde9a3cd37', 'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|57|push|edi\n4|8d0cb5400cbe6f|lea|ecx, [esi*4 + 0x6fbe0c40]\nb|e800b1ffff|call|0x6f152ac0\n10|8d0cb5300cbe6f|lea|ecx, [esi*4 + 0x6fbe0c30]\n17|e844b2ffff|call|0x6f152c10\n1c|25ff070000|and|eax, 0x7ff\n21|c1e60b|shl|esi, 0xb\n24|03f0|add|esi, eax\n26|33d2|xor|edx, edx\n28|8d3cb530ccbd6f|lea|edi, [esi*4 + 0x6fbdcc30]\n2f|8bcf|mov|ecx, edi\n31|e80ab1ffff|call|0x6f152af0\n36|85c0|test|eax, eax\n38|752a|jne|0x6f157a14\n3a|8d9b00000000|lea|ebx, [ebx]\n40|8b35cc84b66f|mov|esi, dword ptr [0x6fb684cc]\n46|33d2|xor|edx, edx\n48|8bcf|mov|ecx, edi\n4a|e8f1b0ffff|call|0x6f152af0\n4f|85c0|test|eax, eax\n51|7511|jne|0x6f157a14\n53|e8f8ddffff|call|0x6f155800\n58|4e|dec|esi\n59|75eb|jne|0x6f1579f6\n5b|33c9|xor|ecx, ecx\n5d|e84edeffff|call|0x6f155860\n62|ebdc|jmp|0x6f1579f0\n64|5f|pop|edi\n65|5e|pop|esi\n66|c3|ret|'}, 'f3_7ed0': {'start': 1863679696, 'size': 76, 'insns': 19, 'kind': 'ret_cc4', 'rets': [75], 'sha': 'fb2ed6a027b135fc5c62ce476a7b5b4c8cbf8e03ad9763e55e4036ddfff2324e', 'seq': '0|b94c0cbe6f|mov|ecx, 0x6fbe0c4c\n5|e8b6f8ffff|call|0x6f157790\na|85c0|test|eax, eax\nc|743d|je|0x6f157f1b\ne|6800140000|push|0x1400\n13|6a00|push|0\n15|68700cbe6f|push|0x6fbe0c70\n1a|e8cb976100|call|0x6f7716ba\n1f|83c40c|add|esp, 0xc\n22|b901000000|mov|ecx, 1\n27|b814000000|mov|eax, 0x14\n2c|8d642400|lea|esp, [esp]\n30|41|inc|ecx\n31|8988780cbe6f|mov|dword ptr [eax + 0x6fbe0c78], ecx\n37|83c014|add|eax, 0x14\n3a|3dec130000|cmp|eax, 0x13ec\n3f|72ef|jb|0x6f157f00\n41|c7057020be6f01000000|mov|dword ptr [0x6fbe2070], 1\n4b|c3|ret|'}, 'f3_7d50': {'start': 1863679312, 'size': 32, 'insns': 13, 'kind': 'ret_true_pad', 'rets': [31], 'sha': '6044abe5c0af34c32233de5cbcdd72961c780fc12496a6ccf00929833e725773', 'seq': '0|56|push|esi\n1|8b356c0cbe6f|mov|esi, dword ptr [0x6fbe0c6c]\n7|85f6|test|esi, esi\n9|7413|je|0x6f157d6e\nb|eb03|jmp|0x6f157d60\nd|8d4900|lea|ecx, [ecx]\n10|8bce|mov|ecx, esi\n12|e829000000|call|0x6f157d90\n17|8b7608|mov|esi, dword ptr [esi + 8]\n1a|85f6|test|esi, esi\n1c|75f2|jne|0x6f157d60\n1e|5e|pop|esi\n1f|c3|ret|'}, 'f3_7d70': {'start': 1863679344, 'size': 32, 'insns': 13, 'kind': 'ret_true_pad', 'rets': [31], 'sha': '54ec4583fa014673e519cfc3a71f2b14bb0b2c29486dd02e008e5ed14df54813', 'seq': '0|56|push|esi\n1|8b359420be6f|mov|esi, dword ptr [0x6fbe2094]\n7|85f6|test|esi, esi\n9|7413|je|0x6f157d8e\nb|eb03|jmp|0x6f157d80\nd|8d4900|lea|ecx, [ecx]\n10|8bce|mov|ecx, esi\n12|e8a9000000|call|0x6f157e30\n17|8b7608|mov|esi, dword ptr [esi + 8]\n1a|85f6|test|esi, esi\n1c|75f2|jne|0x6f157d80\n1e|5e|pop|esi\n1f|c3|ret|'}, 'f4_f20': {'start': 1863679776, 'size': 76, 'insns': 19, 'kind': 'ret_cc4', 'rets': [75], 'sha': 'f2749887ba6180affdee41529ded95503a241b98e89ff34ceadb5315b31d3d2f', 'seq': '0|b97420be6f|mov|ecx, 0x6fbe2074\n5|e866f8ffff|call|0x6f157790\na|85c0|test|eax, eax\nc|743d|je|0x6f157f6b\ne|6800140000|push|0x1400\n13|6a00|push|0\n15|689820be6f|push|0x6fbe2098\n1a|e87b976100|call|0x6f7716ba\n1f|83c40c|add|esp, 0xc\n22|b901000000|mov|ecx, 1\n27|b814000000|mov|eax, 0x14\n2c|8d642400|lea|esp, [esp]\n30|41|inc|ecx\n31|8988a020be6f|mov|dword ptr [eax + 0x6fbe20a0], ecx\n37|83c014|add|eax, 0x14\n3a|3dec130000|cmp|eax, 0x13ec\n3f|72ef|jb|0x6f157f50\n41|c7059834be6f01000000|mov|dword ptr [0x6fbe3498], 1\n4b|c3|ret|'}, 'f5_72f0': {'start': 1870361328, 'size': 191, 'insns': 60, 'kind': 'ret_cc1', 'rets': [188], 'sha': 'bc4859a073065ebb5f6a11b6b76a4b1e28124de0ba6632bebf5f8b416ad8d7dc', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|81ec5c020000|sub|esp, 0x25c\n9|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\ne|33c5|xor|eax, ebp\n10|8945fc|mov|dword ptr [ebp - 4], eax\n13|8b5514|mov|edx, dword ptr [ebp + 0x14]\n16|c685b4fdffff00|mov|byte ptr [ebp - 0x24c], 0\n1d|c685b4feffff00|mov|byte ptr [ebp - 0x14c], 0\n24|c645b800|mov|byte ptr [ebp - 0x48], 0\n28|53|push|ebx\n29|8bd9|mov|ebx, ecx\n2b|56|push|esi\n2c|8b751c|mov|esi, dword ptr [ebp + 0x1c]\n2f|57|push|edi\n30|8b430c|mov|eax, dword ptr [ebx + 0xc]\n33|8b7d18|mov|edi, dword ptr [ebp + 0x18]\n36|8985a4fdffff|mov|dword ptr [ebp - 0x25c], eax\n3c|8b4508|mov|eax, dword ptr [ebp + 8]\n3f|8985a8fdffff|mov|dword ptr [ebp - 0x258], eax\n45|8b450c|mov|eax, dword ptr [ebp + 0xc]\n48|8985acfdffff|mov|dword ptr [ebp - 0x254], eax\n4e|8b4510|mov|eax, dword ptr [ebp + 0x10]\n51|8985b0fdffff|mov|dword ptr [ebp - 0x250], eax\n57|85d2|test|edx, edx\n59|7412|je|0x6f7b735d\n5b|6800010000|push|0x100\n60|52|push|edx\n61|8d85b4fdffff|lea|eax, [ebp - 0x24c]\n67|50|push|eax\n68|e8d79296ff|call|0x6f120634\n6d|85ff|test|edi, edi\n6f|7412|je|0x6f7b7373\n71|6804010000|push|0x104\n76|57|push|edi\n77|8d85b4feffff|lea|eax, [ebp - 0x14c]\n7d|50|push|eax\n7e|e8c19296ff|call|0x6f120634\n83|85f6|test|esi, esi\n85|740c|je|0x6f7b7383\n87|6a40|push|0x40\n89|56|push|esi\n8a|8d45b8|lea|eax, [ebp - 0x48]\n8d|50|push|eax\n8e|e8b19296ff|call|0x6f120634\n93|8b4520|mov|eax, dword ptr [ebp + 0x20]\n96|8d95a4fdffff|lea|edx, [ebp - 0x25c]\n9c|ff7358|push|dword ptr [ebx + 0x58]\n9f|b901000000|mov|ecx, 1\na4|8945f8|mov|dword ptr [ebp - 8], eax\na7|e8842dfeff|call|0x6f79a120\nac|8b4dfc|mov|ecx, dword ptr [ebp - 4]\naf|5f|pop|edi\nb0|5e|pop|esi\nb1|33cd|xor|ecx, ebp\nb3|5b|pop|ebx\nb4|e87c9dfbff|call|0x6f771125\nb9|8be5|mov|esp, ebp\nbb|5d|pop|ebp\nbc|c21c00|ret|0x1c'}, 'f5_78e0': {'start': 1870362848, 'size': 113, 'insns': 34, 'kind': 'ret_cc15', 'rets': [110], 'sha': '11903bd0bd8d4017e3c70deb391c58b5e4e0a6e2673acb7cc12e9f70b5202ce3', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|81ec8c000000|sub|esp, 0x8c\n9|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\ne|33c5|xor|eax, ebp\n10|8945fc|mov|dword ptr [ebp - 4], eax\n13|8b550c|mov|edx, dword ptr [ebp + 0xc]\n16|c6857cffffff00|mov|byte ptr [ebp - 0x84], 0\n1d|56|push|esi\n1e|8bf1|mov|esi, ecx\n20|8b460c|mov|eax, dword ptr [esi + 0xc]\n23|898574ffffff|mov|dword ptr [ebp - 0x8c], eax\n29|8b4508|mov|eax, dword ptr [ebp + 8]\n2c|898578ffffff|mov|dword ptr [ebp - 0x88], eax\n32|85d2|test|edx, edx\n34|7417|je|0x6f7b792d\n36|803a00|cmp|byte ptr [edx], 0\n39|7412|je|0x6f7b792d\n3b|6880000000|push|0x80\n40|52|push|edx\n41|8d857cffffff|lea|eax, [ebp - 0x84]\n47|50|push|eax\n48|e8078d96ff|call|0x6f120634\n4d|ff7658|push|dword ptr [esi + 0x58]\n50|8d9574ffffff|lea|edx, [ebp - 0x8c]\n56|b904000000|mov|ecx, 4\n5b|e87032feff|call|0x6f79abb0\n60|8b4dfc|mov|ecx, dword ptr [ebp - 4]\n63|33cd|xor|ecx, ebp\n65|5e|pop|esi\n66|e8da97fbff|call|0x6f771125\n6b|8be5|mov|esp, ebp\n6d|5d|pop|ebp\n6e|c20800|ret|8'}, 'f5_73b0': {'start': 1870361520, 'size': 40, 'insns': 14, 'kind': 'ret_cc8', 'rets': [37], 'sha': 'c0b7030776b63c3b2c93db54deaece3600330fdab59b1d2f70e022e189dd887a', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|83ec08|sub|esp, 8\n6|8b410c|mov|eax, dword ptr [ecx + 0xc]\n9|8d55f8|lea|edx, [ebp - 8]\nc|ff7158|push|dword ptr [ecx + 0x58]\nf|8945f8|mov|dword ptr [ebp - 8], eax\n12|b905000000|mov|ecx, 5\n17|8b4508|mov|eax, dword ptr [ebp + 8]\n1a|8945fc|mov|dword ptr [ebp - 4], eax\n1d|e81e2efeff|call|0x6f79a1f0\n22|8be5|mov|esp, ebp\n24|5d|pop|ebp\n25|c20400|ret|4'}, 'f5_73e0': {'start': 1870361568, 'size': 40, 'insns': 14, 'kind': 'ret_cc8', 'rets': [37], 'sha': '7624df1a1ccb995f2a3e9598f7d9cc51e44d117da2628d83fecaea70aefba5b5', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|83ec08|sub|esp, 8\n6|8b410c|mov|eax, dword ptr [ecx + 0xc]\n9|8d55f8|lea|edx, [ebp - 8]\nc|ff7158|push|dword ptr [ecx + 0x58]\nf|8945f8|mov|dword ptr [ebp - 8], eax\n12|b902000000|mov|ecx, 2\n17|8b4508|mov|eax, dword ptr [ebp + 8]\n1a|8945fc|mov|dword ptr [ebp - 4], eax\n1d|e8be2efeff|call|0x6f79a2c0\n22|8be5|mov|esp, ebp\n24|5d|pop|ebp\n25|c20400|ret|4'}, 'f5_7ae0': {'start': 1870363360, 'size': 40, 'insns': 14, 'kind': 'ret_cc8', 'rets': [37], 'sha': '850eeb35fea89edb76368e8ea3d928d53c2bc8ccfb706dc6517afc0cc9ae3a69', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|83ec08|sub|esp, 8\n6|8b410c|mov|eax, dword ptr [ecx + 0xc]\n9|8d55f8|lea|edx, [ebp - 8]\nc|ff7158|push|dword ptr [ecx + 0x58]\nf|8945f8|mov|dword ptr [ebp - 8], eax\n12|b90c000000|mov|ecx, 0xc\n17|8b4508|mov|eax, dword ptr [ebp + 8]\n1a|8945fc|mov|dword ptr [ebp - 4], eax\n1d|e8be34feff|call|0x6f79afc0\n22|8be5|mov|esp, ebp\n24|5d|pop|ebp\n25|c20400|ret|4'}, 'f5_0310': {'start': 1870332688, 'size': 32, 'insns': 15, 'kind': 'ret_seamless_prologue', 'rets': [29], 'sha': '8bc5058a8a28c45a3ccc348e4b920b20a05a4b47744c4cc40d29cba02f254e71', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|57|push|edi\n5|8b7d08|mov|edi, dword ptr [ebp + 8]\n8|8bf1|mov|esi, ecx\na|85ff|test|edi, edi\nc|7506|jne|0x6f7b0324\ne|57|push|edi\nf|e8dcffffff|call|0x6f7b0300\n14|89befc030000|mov|dword ptr [esi + 0x3fc], edi\n1a|5f|pop|edi\n1b|5e|pop|esi\n1c|5d|pop|ebp\n1d|c20400|ret|4'}, 'census': {'f1_155f60': {'e8': [1870328306], 'e9': []}, 'f1_ba260': {'e8': [1870328337], 'e9': []}, 'f1_ba610': {'e8': [1870328481], 'e9': []}, 'f1_b8880': {'e8': [1870327685, 1870328691], 'e9': []}, 'f1_156110': {'e8': [1870328458], 'e9': []}, 'f1_7410': {'e8': [1870328562, 1870328669, 1870354441], 'e9': []}, 'f2_abce0': {'e8': [], 'e9': []}, 'f2_ae980': {'e8': [], 'e9': []}, 'f2_b9d50': {'e8': [1870325660, 1870332601, 1870348541, 1870372530], 'e9': []}, 'f3_a20': {'e8': [1863681307, 1863681579, 1863681844], 'e9': []}, 'f3_b00': {'e8': [1863681421, 1863681777], 'e9': []}, 'f3_58000': {'e8': [1863678583, 1863678792, 1863681242, 1863681536], 'e9': []}, 'f3_79b0': {'e8': [1863678510], 'e9': []}, 'f3_7ed0': {'e8': [1863677040, 1863677283, 1863677568, 1863677631, 1863680880, 1863682032, 1863682094], 'e9': []}, 'f3_7d50': {'e8': [1863677573], 'e9': []}, 'f3_7d70': {'e8': [1863677589], 'e9': []}, 'f4_f20': {'e8': [1863677104, 1863677427, 1863677584, 1863677714, 1863680976, 1863682148, 1863682286], 'e9': []}, 'f5_72f0': {'e8': [1870319664, 1870319698, 1870320918, 1870331981, 1870332078, 1870347587, 1870347758, 1870348022, 1870365670], 'e9': []}, 'f5_78e0': {'e8': [1870314400, 1870336843, 1870346438, 1870346465, 1870346546, 1870346785, 1870346827, 1870365709], 'e9': []}, 'f5_73b0': {'e8': [1870322404, 1870346228, 1870365696], 'e9': []}, 'f5_73e0': {'e8': [1870365722], 'e9': []}, 'f5_7ae0': {'e8': [1870365759, 1870379159], 'e9': []}, 'f5_0310': {'e8': [1870314327, 1870319469, 1870319673, 1870322349, 1870336781, 1870345498, 1870345528, 1870345589, 1870345745, 1870345926, 1870345967, 1870345990, 1870346128, 1870346141, 1870346154, 1870346167, 1870346180, 1870346193, 1870346206, 1870346219, 1870346428, 1870346454, 1870346507, 1870346535, 1870346742, 1870346774, 1870346796, 1870346811, 1870347561, 1870347611, 1870347787, 1870347827, 1870347855, 1870347900, 1870347929, 1870347953, 1870347977, 1870348001, 1870365364, 1870365731, 1870373553], 'e9': []}, 'lease_exec_0f0a0': {'e8': [1870323847, 1870326349, 1870326832, 1870372456], 'e9': []}}, 'jumps': {'ae980_table': [1870326379, 1870326862, 1870326672, 1870326277], 'abce0_table': [1870314847, 1870314979, 1870314920, 1870314781]}, 'true_start': {'abce0': {'prev': 204, 'pro': '558bec'}, 'ae980': {'prev': 204, 'pro': '558bec'}, 'b9d50': {'prev': 204, 'pro': '558bec'}, 'abd5c_bytes': '000000ff7514b920'}, 'data_ref': {'abce0': [{'sec': '.text', 'site': 1870320647, 'insn': '1870320646|68e0bc7a6f|push|0x6f7abce0', 'host': 1870319712}], 'ae980': [{'sec': '.text', 'site': 1870328947, 'insn': '1870328946|6880e97a6f|push|0x6f7ae980', 'host': 1870328768}], 'b9d50': []}, 'iat': {1872028252: 'KERNEL32.dll!ResetEvent', 1872028016: 'KERNEL32.dll!LoadLibraryA', 1872028008: 'KERNEL32.dll!GetProcAddress', 1872028004: 'KERNEL32.dll!FreeLibrary', 1872028028: 'KERNEL32.dll!DeleteFileA', 1872029100: 'Storm.dll!#266', 1872029120: 'Storm.dll!#252', 1872029312: 'Storm.dll!#501', 1872029128: 'Storm.dll!#403', 1872029264: 'Storm.dll!#251', 1872029260: 'Storm.dll!#294', 1872028120: 'KERNEL32.dll!GetTickCount', 1872028776: 'MSVCR120.dll!memcpy', 1872029304: 'Storm.dll!#401', 1872027992: 'KERNEL32.dll!SetEvent'}, 'strings': {1872113276: 'CheckRevision', 1872113292: 'ExtraWork', 1874547324: '.?AUAUTH_CHECK_CDKEY@BattleNet@@', 1873138084: 'BattleNet#Recycled#Event#Data', 1873138652: 'BattleNetChat.cpp', 1872039312: ''}, 'vt_95211c': [1862590272, 1862590096, 1862590176, 1862590192, 1862462880, 1862478880], 'unit_dw': {1874731160: [1863678250, 1863678646, 1863679056, 1863679578, 1863679798], 1874736280: [1863677495, 1863677519, 1863678216, 1863678308, 1863679118, 1863679137, 1863679843], 1874731124: [1863679777], 1874731156: [1863677110, 1863677122, 1863677131, 1863677448, 1863679347], 1874731152: [], 1874731144: [], 1874725960: [1863676656, 1863680721, 1863680799, 1863681384, 1863681690], 1874725964: [1863679697], 1874726000: [1863678074, 1863678880, 1863679418, 1863679718], 1874731120: [1863677351, 1863677375, 1863678040, 1863678132, 1863678942, 1863678961, 1863679763]}, 'nodefn_d90_head': '0|53|push|ebx\n1|56|push|esi\n2|57|push|edi\n3|8bf9|mov|edi, ecx\n5|33f6|xor|esi, esi\n7|ff15d8e1946f|call|dword ptr [0x6f94e1d8]\nd|8b17|mov|edx, dword ptr [edi]\nf|8bd8|mov|ebx, eax\n11|85d2|test|edx, edx\n13|747a|je|0x6f157e1f\n15|81fa00010000|cmp|edx, 0x100\n1b|7360|jae|0x6f157e0d\n1d|8d0492|lea|eax, [edx + edx*4]\n20|8b0c85800cbe6f|mov|ecx, dword ptr [eax*4 + 0x6fbe0c80]\n27|8d3485700cbe6f|lea|esi, [eax*4 + 0x6fbe0c70]', 'nodefn_e30_head': '0|53|push|ebx\n1|56|push|esi\n2|57|push|edi\n3|8bf9|mov|edi, ecx\n5|33f6|xor|esi, esi\n7|ff15d8e1946f|call|dword ptr [0x6f94e1d8]\nd|8b17|mov|edx, dword ptr [edi]\nf|8bd8|mov|ebx, eax\n11|85d2|test|edx, edx\n13|747a|je|0x6f157ebf\n15|81fa00010000|cmp|edx, 0x100\n1b|7360|jae|0x6f157ead\n1d|8d0492|lea|eax, [edx + edx*4]\n20|8b0c85a820be6f|mov|ecx, dword ptr [eax*4 + 0x6fbe20a8]\n27|8d34859820be6f|lea|esi, [eax*4 + 0x6fbe2098]', 'setevt_1587b0': '0|ff31|push|dword ptr [ecx]\n2|ff1558e1946f|call|dword ptr [0x6f94e158]\n8|c3|ret|', 'spin860': '0|51|push|ecx\n1|ff1588e1946f|call|dword ptr [0x6f94e188]\n7|c3|ret|', 'atom_a70': '0|8b442404|mov|eax, dword ptr [esp + 4]\n4|f00fb111|lock cmpxchg|dword ptr [ecx], edx\n8|c20400|ret|4', 'atom_ac0': '0|b8ffffffff|mov|eax, 0xffffffff\n5|f00fc101|lock xadd|dword ptr [ecx], eax\n9|48|dec|eax\na|c3|ret|', 'atom_c10': '0|b801000000|mov|eax, 1\n5|f00fc101|lock xadd|dword ptr [ecx], eax\n9|40|inc|eax\na|c3|ret|', 'atom_af0': '0|8bc2|mov|eax, edx\n2|f08701|lock xchg|dword ptr [ecx], eax\n5|c3|ret|', 'tbl_region': {'file_backed': False, 'flag': False}}

BODY_ORDER = [
    ("f1_155f60", "0x6f155f60 CheckRevision 体"), ("f1_ba260", "0x6f7ba260 臂0回调"),
    ("f1_ba610", "0x6f7ba610 臂5回调"), ("f1_b8880", "0x6f7b8880 臂6注册"),
    ("f1_156110", "0x6f156110 ExtraWork 体"), ("f1_7410", "0x6f7b7410 六参栈对象链"),
    ("f2_abce0", "0x6f7abce0 真宿主"), ("f2_ae980", "0x6f7ae980 1602B 宿主"),
    ("f2_b9d50", "0x6f7b9d50 建记录管线"), ("f3_a20", "0x6f157a20 CAS-A"),
    ("f3_b00", "0x6f157b00 CAS-B"), ("f3_58000", "0x6f158000 慢路径修复"),
    ("f3_79b0", "0x6f1579b0 槽位获取"), ("f3_7ed0", "0x6f157ed0 单元A表初始化"),
    ("f3_7d50", "0x6f157d50 链走查A"), ("f3_7d70", "0x6f157d70 链走查B"),
    ("f4_f20", "0x6f157f20 单元B表初始化"), ("f5_72f0", "0x6f7b72f0 六参串拷贝"),
    ("f5_78e0", "0x6f7b78e0 单串拷贝"), ("f5_73b0", "0x6f7b73b0 薄壳type5"),
    ("f5_73e0", "0x6f7b73e0 薄壳type2"), ("f5_7ae0", "0x6f7b7ae0 薄壳typeC"),
    ("f5_0310", "0x6f7b0310 状态码写站"),
]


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
        va = dict(BODIES_KEY).get(tag)
        if va is None:
            continue
        check(rel_census(0xE8, va) == meta["e8"], "%s E8" % tag)
        check(rel_census(0xE9, va) == meta["e9"], "%s E9" % tag)
    check(PIN["jumps"]["ae980_table"] == [r32(0x6F7AEFC4 + 4 * k) for k in range(4)],
          "ae980 jtable")
    check(PIN["jumps"]["abce0_table"] == [r32(0x6F7ABE6C + 4 * k) for k in range(4)],
          "abce0 jtable")
    # true_start（显式逐项）
    for tag, va in (("abce0", 0x6F7ABCE0), ("ae980", 0x6F7AE980), ("b9d50", 0x6F7B9D50)):
        m = PIN["true_start"][tag]
        check(rb(va - 1, 1)[0] == m["prev"] == 0xCC, "%s cc-prev" % tag)
        check(rb(va, 3).hex() == m["pro"], "%s prologue" % tag)
    check(rb(0x6F7ABD5C, 8).hex() == PIN["true_start"]["abd5c_bytes"], "abd5c bytes")
    for tag, meta in PIN["data_ref"].items():
        va = DATA_KEY[tag]
        live = dw_data_census(va)
        check(len(live) == len(meta), "%s data count" % tag)
        for rec, (sec, site) in zip(meta, live):
            check(rec["sec"] == sec and rec["site"] == site, "%s data rec" % tag)
            if "insn" in rec:
                found = None
                for back in range(1, 6):
                    st = site - back
                    cur = st
                    for _ in range(8):
                        b = rb(cur, 16)
                        try:
                            ins = next(md.disasm(b, cur))
                        except StopIteration:
                            break
                        if cur <= site < cur + ins.size:
                            found = (cur, ins)
                            break
                        cur += ins.size
                        if cur > site:
                            break
                    if found:
                        break
                if found:
                    got = "%s|%s|%s|%s" % (found[0], found[1].bytes.hex(),
                                           found[1].mnemonic, found[1].op_str)
                    check(got == rec["insn"], "%s data insn" % tag)
                    check((backscan(site) or 0) == rec["host"], "%s data host" % tag)
    slots = import_slots()
    for va, name in PIN["iat"].items():
        check(slots.get(va, "?") == name, "iat %s" % hx(va))
    for va, s in PIN["strings"].items():
        check(cstr(va) == s, "str %s" % hx(va))
    check(PIN["vt_95211c"] == [r32(0x6F95211C + 4 * k) for k in range(6)], "vt 95211c")
    for va, sites in PIN["unit_dw"].items():
        check(dw_text_census(va) == sites, "unit_dw %s" % hx(va))
    check(mini_seq(0x6F157D90, 15, stop_ret=False) == PIN["nodefn_d90_head"], "nodefn d90")
    check(mini_seq(0x6F157E30, 15, stop_ret=False) == PIN["nodefn_e30_head"], "nodefn e30")
    check(mini_seq(0x6F1587B0, 4) == PIN["setevt_1587b0"], "setevt 1587b0")
    check(mini_seq(0x6F155860, 3) == PIN["spin860"], "spin860")
    check(mini_seq(0x6F152A70, 4) == PIN["atom_a70"], "atom a70")
    check(mini_seq(0x6F152AC0, 4) == PIN["atom_ac0"], "atom ac0")
    check(mini_seq(0x6F152C10, 4) == PIN["atom_c10"], "atom c10")
    check(mini_seq(0x6F152AF0, 4) == PIN["atom_af0"], "atom af0")
    check(va2off(secs, 0x6FBE2098) is None and va2off(secs, 0x6FBE3498) is None,
          "tbl region not file-backed")


BODIES_KEY = {t: v for t, v in [(t, v) for t, v in [
    ("f1_155f60", 0x6F155F60), ("f1_ba260", 0x6F7BA260), ("f1_ba610", 0x6F7BA610),
    ("f1_b8880", 0x6F7B8880), ("f1_156110", 0x6F156110), ("f1_7410", 0x6F7B7410),
    ("f2_abce0", 0x6F7ABCE0), ("f2_ae980", 0x6F7AE980), ("f2_b9d50", 0x6F7B9D50),
    ("f3_a20", 0x6F157A20), ("f3_b00", 0x6F157B00), ("f3_58000", 0x6F158000),
    ("f3_79b0", 0x6F1579B0), ("f3_7ed0", 0x6F157ED0), ("f3_7d50", 0x6F157D50),
    ("f3_7d70", 0x6F157D70), ("f4_f20", 0x6F157F20), ("f5_72f0", 0x6F7B72F0),
    ("f5_78e0", 0x6F7B78E0), ("f5_73b0", 0x6F7B73B0), ("f5_73e0", 0x6F7B73E0),
    ("f5_7ae0", 0x6F7B7AE0), ("f5_0310", 0x6F7B0310),
    ("lease_exec_0f0a0", 0x6F7AF0A0)]]}
DATA_KEY = {"abce0": 0x6F7ABCE0, "ae980": 0x6F7AE980, "b9d50": 0x6F7B9D50}


def bs(tag):
    return PIN[tag]


def render_summary():
    P = PIN
    L = []
    A = L.append
    A("# RENDER-Q2LEASE-EV2 R245 摘要（evidence/summaries/render-q2lease-ev2.txt）")
    A("# R244 沿留移交五面（E-0291 取证注记十七）＝零桥 capstone＋PE 直读；PIN=builder（.local gen_probe.py）自 Game.dll 机械读数注入零手抄；")
    A("# 探针 --write 双跑＋--check 复跑同哈希；零 War3.exe 启动/attach/运行期探针；零视觉判读；全量未跑〔多窗口令〕。")
    A("# Game.dll sha256 = %s" % GAME_DLL_SHA256)
    A("")

    def bd(tag):
        m = P[tag]
        return "%s %dB/%d %s sha=%s" % (hx(m["start"]), m["size"], m["insns"], m["kind"],
                                        m["sha"][:16] + "...")

    def cs(tag):
        c = P["census"][tag]
        return "E8{%s} E9{%s}" % (
            " ".join(hx(x) for x in c["e8"]) or "-", " ".join(hx(x) for x in c["e9"]) or "-")

    A("A① lease_exec_big 七臂 callee 六体 own-body（R244 沿留①·租约域）＝")
    A("  " + bd("f1_155f60") + " caller " + cs("f1_155f60") +
      "＝CheckRevision 体（Storm!#266 枚举 0x6f1205f8→Storm!#251 0x6f819106→0x6f1559a0 格式化→LoadLibraryA[IAT 0x6f94e170]→GetProcAddress[IAT 0x6f94e168] 导出名 'CheckRevision'（0x6f962e7c）→六参变参调用（缺省 '' 0x6f950d90 cmovne×3）→FreeLibrary 0x6f94e164→Storm!#252 0x6f1205da＋DeleteFileA[IAT 0x6f94e17c] ×2 清理→cookie 尾校验；返值 {2,4}）")
    A("  " + bd("f1_ba260") + " caller " + cs("f1_ba260") +
      "＝臂0 ==1 支回调（SEH 0x6f938f4b；0x3e4 锁对 {0x6f1577e0 enter/0x6f158440 exit}；状态门 [esi+0x3fc]==3→0x6f7b0310(this,4) 升态；movdqu×4 拷 [esi+0x198/1a8/1b8/1c8]→[ebp-0x50..]；元素环 步长 src 0x20/dst 0x24 经 0x6f7bb250([esi+0x320])；扩容 0x6f7b93d0；Storm!#403 free tag '.?AUAUTH_CHECK_CDKEY@BattleNet@@'（0x6fbb527c）恰 2 站；通知 0x6f79d600 dl=0x51；提交 0x6f885770（新块+0x10 四 dword）；0x6f154d30+0xa→[esi+0x104c]；返 1；ret 0xc）")
    A("  " + bd("f1_ba610") + " caller " + cs("f1_ba610") +
      "＝臂5 ==1 支回调（__chkstk 0x1008 帧 0x6f7712b0；门 [esi+0x5c]==0 退；0x3e4 锁对；门 [esi+0x3fc]<5 跳过；memcpy 0x1004（MSVCR120!memcpy IAT 0x6f94e468 经 0x6f771a66）→0x6f7a30a0 dl=0x4b 提交；锁 exit；返 1；ret 4）")
    A("  " + bd("f1_b8880") + " caller " + cs("f1_b8880") +
      "＝臂6 全局 ctx 注册体（任务记录 [ecx+0xc]=handle＋InterlockedDecrement 0x6f152ac0 [记录+0x10] 忙退；unit=handle&3；锁槽 [this+(unit*3+8)*4] 经索引壳 0x6f157840；链头 [this+0x58+unit*12] 走查 [node+0xc]==handle；命中 [+0x10]==0 支 0x6f7bbec0(this+4,node)；vt[0](this,node) 虚调通知；解锁槽按 (ebx&3)+3 重算；返 0/1；ret 4）")
    A("  " + bd("f1_156110") + " caller " + cs("f1_156110") +
      "＝ExtraWork 体（同 155f60 骨架；导出名 'ExtraWork'（0x6f962e8c）；memset 0x1004→[edx]=0x40002 头＋Storm!#294 0x6f81910c 取 word→[edx+4]；无参调用导出 proc；FreeLibrary＋Storm!#252＋DeleteFileA ×2；裸 ret 形 rets[78,349]）")
    A("  " + bd("f1_7410") + " caller " + cs("f1_7410") +
      "＝臂3/臂6 六参体（SEH 0x6f938d7b；rep movsd 0x41=260B 载荷 [ebp+0x10]→[ebp-0x118]；栈对象 vt=0x6f95211c {vt[3]=0x6f04def0 经 [0x6f952128] 七参装配·参 'BattleNet#Recycled#Event#Data' 0x6fa5d1a4/-3；vt[1]=0x6f04de90 经 [0x6f952120] 释放}→0x6f78f4e0→可选 0x6f04ea40→0x6f794a60 type 0x2b push [this+0x58]；ret 0x1c）")
    A("A② 三上游宿主 own-body（R244 沿留②·① caller 闭包余面·租约域）＝")
    A("  " + bd("f2_abce0") + " caller " + cs("f2_abce0") +
      "＝**真宿主 393B（R244『0x6f7abd5c 269B』系 imm32 场址中位伪宿主＝勘正候选成立：abd5c=arm3 尾跳 E9 rel32 操作数场址·字节 " + P["true_start"]["abd5c_bytes"] + "·非指令起点**；真起点 cc 前邻＋558bec 机读坐实）＝门族 {InterlockedIncrement 0x6f152c10 [0x6fb6a934]→关停门 [0x6fb6a930]≠0 支 dec+返 0}→[ebp+0x10]∈[0,3] 四码门 ja 退→jmp [eax×4+0x6f7abe6c] 四臂 {臂0 0x6f7abd5f→0x6f7b8230(case0)｜臂1 0x6f7abde3→桶锁 0x6f7922e0+异步回调 0x6f794ad0(push 0x6f7b28f0)+release 0x6f794840｜臂2 0x6f7abda8→0x6f7b8390 owner_pre（站 0x6f7abddc＝R244 既档）｜臂3 0x6f7abd1d→0x6f7b8200＋jmp 公共尾}；公共尾 {release→task_lookup 0x6f7b87e0（站 0x6f7abe44＝R244 既档）→dec 门 [0x6fb6a934]→0x6f1587b0=SetEvent[[0x6fb6a938]]（IAT 0x6f94e158）}；E8/E9 全零＝**唯一引用=数据站 push 0x6f7abce0 @0x6f7ad406 ∈ 0x6f7ad060（回调指针传递）**；ret 0x1c")
    A("  " + bd("f2_ae980") + " caller " + cs("f2_ae980") +
      "＝1602B/420 拆段（SEH 0x6f9386f4 帧 0x620；同门族 0x6fb6a934/0x6fb6a930；[ebp+0x10]∈[0,3] 四码门→jmp [eax×4+0x6f7aefc4] {case0 0x6f7aea6b=0x6f7af4b0 链（+续段 [edi+0x24]==2→0x6f7af500→0x6f164930(0x3a98=15000ms)→0x6f7ba4a0 dl=2→0x6f24fbf0）｜case1 0x6f7aec4e｜case2 0x6f7aeb90｜case3 0x6f7aea05=0x6f7af570/lease_exec 链}；lease_exec_big 两站 {0x6f7aea4d（case3）·0x6f7aec30（case0 续段）＝R244 既档对合}；0x3e4 锁对×2＋[esi+0x414] 对象面 0x6f1645d0/0x6f1645f0 对；0x6f7b8880 站 0x6f7aef85；池域 {0x6f04dc30/0x6f04d4f0}＋容器 {0x6f02d2d0/0x6f02e300}；0x6f7b9f70/0x6f7ba0b0/0x6f7ba140/0x6f7b81d0 分派族；0x6f772180；0x6f154d30/0x6f7bb250；E8/E9 全零＝**唯一引用=数据站 push 0x6f7ae980 @0x6f7af472 ∈ 0x6f7af3c0（0x6f7b9d50 管线 filter2 注册形）**；ret_true_pad 尾 +1599）")
    A("  " + bd("f2_b9d50") + " caller " + cs("f2_b9d50") +
      "＝建记录提交管线（Storm!#401 0x6f120628 增配 0x2a8 tag 'BattleNetChat.cpp'（0x6fa5d3dc）flavor 0x21f4；新对象 vt=0x6fa5d398·[+0x10] inc 引计；域装配 {[+0x18]=[this+0xc]·[+0x20/24/28]=args 8/c/20·[+0x2c/30]=[this+0x64/68]·[+0x34/38]=args 10/14·[+0x40/44]=[arg18] 双 dword·[+0x294]=-1·[+0x290/298/29c/2a0]=0·Storm!#501 0x6f120634 串拷 0x104→[+0x70]}；注册 0x6f7b0870(ecx=0x6fbef89c 第三槽)；filter 对 0x6f7aefe0/0x6f7af3c0 非零退；提交 lease_exec_big 0x6f7af0a0（站 0x6f7b9e68＝R244 既档）；ret 0x1c）")
    A("A③ CAS 慢原子＋修复原语 own-body 全 SEQ（R244 沿留③·锁域）＝")
    A("  " + bd("f3_a20") + " caller " + cs("f3_a20") +
      "＝CAS-A 加法环（0x6f1579b0 取槽→0x6f152a70 lock cmpxchg [ecx],edx 环·eax==comparand 即成→败支 0x6f158000 慢路径＋返 old+addend；ret 4）")
    A("  " + bd("f3_b00") + " caller " + cs("f3_b00") +
      "＝CAS-B 减法/期望环（0x6f152a70 环 sub [ebp+0xc]；==expected 早退→0x6f158000(push 1) 置形返 1；成返 1/败返 0；ret 8）")
    A("  " + bd("f3_58000") + " caller " + cs("f3_58000") +
      "＝慢路径修复体（计数阵 [esi×4+0x6fbe0c40] 0x6f152c10 xadd；arg≠0 支 ResetEvent[IAT 0x6f94e25c] on [ecx×4+0x6fbdac2c]（ecx=edi>>0x15＋esi<<0xa 组合索引）；再 xadd [esi×4+0x6fbe0c38] 取 seq&0x7ff；槽索引 esi=(unit<<11)+seq；xchg 0x6f152af0 [esi×4+0x6fbdcc30] 等待槽表环 {old==0 即得；自旋垫 0x6f155800＋重试计 [0x6fb684cc]；耗尽 0x6f155860（=[0x6fb684c8] 读）后重试}；ret 4）")
    A("  " + bd("f3_79b0") + " caller " + cs("f3_79b0") +
      "＝槽位获取体（[esi×4+0x6fbe0c40] 0x6f152ac0 dec＋[esi×4+0x6fbe0c30] 0x6f152c10 inc 取 seq&0x7ff→槽 (unit<<11)+seq→xchg 0x6f152af0 [((unit<<11)+seq)×4+0x6fbdcc30] {0=得}·同自旋环；唯一 caller=CAS-A 站 0x6f157a2e；ret）")
    A("  " + bd("f3_7ed0") + " caller " + cs("f3_7ed0") +
      "＝单元A 表初始化（own-body SEQ 已于 e0328 battle 域定谳⑤在档＝**引用即闭**·本窗 sha 复核互证恒等 fb2ed6a0…＋E8 恰 7 站逐位对合＝单元门 0x6fbe0c4c 惰建形）")
    A("  " + bd("f3_7d50") + " caller " + cs("f3_7d50") +
      "＝链走查A（头 [0x6fbe0c6c]→[esi+8] 环→逐节点 0x6f157d90；唯一 caller=转发对 0x6f157680 站 0x6f157685；ret_true_pad 尾 +31）")
    A("  " + bd("f3_7d70") + " caller " + cs("f3_7d70") +
      "＝链走查B（头 [0x6fbe2094]→[esi+8] 环→逐节点 0x6f157e30；唯一 caller=转发对 0x6f157690 站 0x6f157695；ret_true_pad 尾 +31；[esi+8] 读站即链头 DW 5 站之一 0x6f157d73）")
    A("A④ index_entry 表 0x6fbe2098 256 项×0x14B 布局＋读方谱（R244 沿留④·锁域·J 体初始化域）＝")
    A("  " + bd("f4_f20") + " caller " + cs("f4_f20") +
      "＝单元B 表初始化体（单元门 ecx=0x6fbe2074 经 0x6f157790 惰建门；memset（0x6f7716ba→IAT）(0x6fbe2098,0,0x1400)；写环 [0x6fbe20a0+0x14k]=k+1（k=1..254·eax 0x14..0x13d8 步 0x14·**entry1..254 的 [+8]=自索引+1·entry0/255 保持 0**）；尾旗 [0x6fbe3498]=1（=表基+0x1400）；**与 0x6f157ed0（单元A：门 0x6fbe0c4c/表 0x6fbe0c70/旗 0x6fbe2070）76B/19 双孪生**；caller 7 站 {0x6f1574b0∈子对象 ctor 0x6f1574a0（R244 既档）·0x6f1575f3·0x6f157690（转发对）·0x6f157712·0x6f1583d0·0x6f158864·0x6f1588ee}）")
    A("  表区 0x6fbe2098..0x6fbe3498 **非文件映射（BSS 形·装载期零）**＝布局走 init 体＋读方谱；entry 布局机读＝{[+0]=tick 基读域（nodefn elapsed 减数）·[+8]=自索引（init 写·1..254）·[+0x10]=时间戳（nodefn 读）·stride 0x14·256 项}；")
    A("  读方谱（全 .text 绝对 dword 普查机读）＝表基 0x6fbe2098 5 站 {%s}｜旗 0x6fbe3498 7 站 {%s}｜单元门 0x6fbe2074 1 站 {0x6f157f21（init 体入口）}｜链头 0x6fbe2094 5 站 {%s}（0x6f1574b6/c2/cb∈子对象 ctor 读×2 写×1＝R244 既档对合）；单元A 对照 {计数 0x6fbe0c48 5 站／门 0x6fbe0c4c 1 站／表基 0x6fbe0c70 4 站／旗 0x6fbe2070 7 站}＝双单元读方谱全对称；" % (
        " ".join(hx(x) for x in P["unit_dw"][0x6FBE2098]),
        " ".join(hx(x) for x in P["unit_dw"][0x6FBE3498]),
        " ".join(hx(x) for x in P["unit_dw"][0x6FBE2094])))
    A("  nodefn 双体头 15 条（d90 单元A／e30 单元B·互为孪生）＝push ebx/esi/edi→GetTickCount[IAT 0x6f94e1d8]→idx=[node] 门 {0/≥0x100(256) 跳过}→entry 基 [eax×4+0x6fbe0c70（A）/0x6fbe2098（B）]·时间戳 [eax×4+0x6fbe0c80（A）=entry+0x10/0x6fbe20a8（B）]→elapsed=GetTickCount−[entry]＝**过期扫描语义（256 项×0x14B·idx 界 [1,255]）**；elapsed=GetTickCount−[entry+0]。")
    A("A⑤ owner_pre 分态清理六 callee own-body（R244 沿留⑤·租约域）＝")
    A("  " + bd("f5_72f0") + " caller " + cs("f5_72f0") +
      "＝六参串拷贝分发体（GS 帧 0x25c；Storm!#501 0x6f120634 ×3 {0x100→[ebp-0x24c]·0x104→[ebp-0x14c]·0x40→[ebp-0x48]}；六参记录 [ebp-0x25c..] {this+0xc·args 8/c/10·[ebp+0x20]→[ebp-8]}；0x6f79a120 type 1（edx=&rec·push [ebx+0x58]）；ret 0x1c；宿主谱 {0x6f7acf40×2·0x6f7ad060·0x6f7afd40×2·0x6f7b3aa0×3·owner_pre}）")
    A("  " + bd("f5_78e0") + " caller " + cs("f5_78e0") +
      "＝单串拷贝体（GS 帧 0x8c；Storm!#501 ×1 {0x80→[ebp-0x84]}；记录 {[esi+0xc]·arg8}；0x6f79abb0 type 4；ret 8；宿主谱 {0x6f7abaf0·0x6f7b12b0·0x6f7b3850×3·0x6f7b3960×2·owner_pre}）")
    A("  " + bd("f5_73b0") + " caller " + cs("f5_73b0") +
      "＝薄壳 type5（记录 {[ecx+0xc]·arg8}→0x6f79a1f0(ecx=5)·push [ecx+0x58]；ret 4；宿主 {0x6f7ada50·0x6f7b3740·owner_pre}）")
    A("  " + bd("f5_73e0") + " caller " + cs("f5_73e0") +
      "＝薄壳 type2（→0x6f79a2c0(ecx=2)；唯一 caller=owner_pre 站 0x6f7b841a；ret 4）")
    A("  " + bd("f5_7ae0") + " caller " + cs("f5_7ae0") +
      "＝薄壳 typeC（→0x6f79afc0(ecx=0xc)；宿主 {owner_pre 0x6f7b843f·0x6f7bb7b0 站 0x6f7bb897}；ret 4）＝三姊妹 40B/14 ret_cc8 同模板异靶 {5→0x6f79a1f0/2→0x6f79a2c0/C→0x6f79afc0} 机读恒等形")
    A("  " + bd("f5_0310") + " caller 41 站 13 宿主 " +
      "＝状态码写站（arg==0 支先 call 0x6f7b0300(0)；恒写 [esi+0x3fc]=arg；ret 4；ret_seamless_prologue 尾 +29；宿主谱 {0x6f7abaf0:1·0x6f7acf40:2·0x6f7ada50:1·0x6f7b12b0:1·0x6f7b3490:4·0x6f7b3650:3·0x6f7b3740:8·0x6f7b3850:4·0x6f7b3960:4·0x6f7b3aa0:10·0x6f7b8200:1·0x6f7b8390(owner_pre):1·0x6f7ba260:1}）")
    A("IAT 名面（导入表 INT 解析·绑定槽读 Hint/Name）＝" + "；".join(
        "%s=%s" % (hx(k), v) for k, v in sorted(P["iat"].items())))
    A("串面＝" + "；".join("%s=%r" % (hx(k), v) for k, v in sorted(P["strings"].items())))
    A("vt 0x6f95211c 六槽＝" + " ".join(hx(x) for x in P["vt_95211c"]) +
      "（0x6f04d 池域实现族·vt[3]/vt[1] 为 7410 装配/释放靶）")
    A("lease_exec_big 0x6f7af0a0 caller 复核＝" + cs("lease_exec_0f0a0") +
      "（R244 四站既档对合）")
    A("对账＝调度派工令（落库即补位换窗·前身 sess_9fe17d5e RENDER-Q2LEASE-EV R244 已落库 9c40e296a＋补录 ef6cc39eb 收班·idle 非判死）＝开工 fetch HEAD==origin/main==ef6cc39eb（零前移）＝台账末节现读第244轮＝R244 沿留①②③④⑤逐件核＝五面空洞成立（0x6f157ed0 查库命中 e0328 定谳⑤＝引用即闭＋sha 复核互证）＝取 R245＝「第245轮」台账零命中＝「取证注记十六」e0291 零命中＝件名谱 q2lease_ev2 ls-files 零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件（battle ev40/ev42/ctrlgroup·render sdbhost20·EVIDENCE.md 在途 M）零触碰零卷入＝crates/ 零触碰＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零新 REA job。")
    A("沿留移交（R246 起·按需域窗）＝①租约/锁域新增 callee own-body {0x6f7afb30/0x6f7afb90 ctx 查找对·0x6f7b8200/0x6f7b8230 abce0 臂靶·0x6f7bbec0 注册体·0x6f7b9f70/0x6f7ba0b0/0x6f7ba140/0x6f7b81d0 ae980 分派族·0x6f7b9e80 冲刷体（兼 b9d50 caller）·0x6f7b0870 注册·0x6f7aefe0/0x6f7af3c0/0x6f7af570/0x6f7af4b0/0x6f7af500 filter 子链·0x6f157d90/0x6f157e30 过期扫描体 SEQ 余面·0x6f1584c0 dtor 前置·0x6f155860/0x6f157a70 族·锁域读方站宿主归容（0x6f15792a/0x6f157ab6/0x6f157c50/0x6f157e5a 等·锁域窗）}②0x6f95211c vt 六槽 own-body（0x6f04d 池域）＋0x6f78f4e0/0x6f04ea40/0x6f794a60（7410 链）③F5 分发器 0x6f79a120/0x6f79abb0/0x6f79a1f0/0x6f79a2c0/0x6f79afc0＋0x6f7b0300 own-body（通知面）④ba260/ba610 下游 {0x6f79d600/0x6f885770/0x6f154d30/0x6f7bb250/0x6f7b93d0/0x6f7a30a0} own-body⑤ '.G'/'.I'（运行期他机承原样）⑨FuncInfo（MSVCR120 承原样）＝**R244 沿留五面就此闭合（③内 0x6f157ed0 既档引用即闭·②勘正候选成立 abd5c→abce0）**·本刀落库即收班不自任接续〔落库即补位制〕＝检索锚：本刀按提交哈希（本提交）或台账 R245 节「R244 沿留五面就此闭合」句核落库＝提交后收班。")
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
