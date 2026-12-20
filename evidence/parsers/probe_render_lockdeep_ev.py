# -*- coding: utf-8 -*-
# R251 探针（RENDER-LOCKDEEP-EV·probe_render_lockdeep_ev.py）：R250 沿留①②③取证（锁域 Os 对象构造族）
# ＝D① 0x6f157170 清零微原语 caller 域谱余件（E8 恰 12 站全归容 11 宿主·R250 PIN 站表逐位 join·
#      Os 同步对象通道三件套 {Event 0x6f157050/Semaphore 0x6f157120/Mutex 包装对 R250 既档}＋微包装两件
#      {0x6f05c5c0/0x6f1570e0}＋COsThread 线程宿主五件 {EvtShutdown 0x6f05e110/EvtSched 0x6f05e410/
#      OsTime 0x6f154680〔e0180 join〕/SndLoader 0x6f169b10〔e0341 join〕/BnetConnect 0x6f7afd40〔e0341 join〕}）
# ＝D② 0x6f1574e0 句柄重装体全 SEQ（DuplicateHandle DUPLICATE_SAME_ACCESS·IAT 新钉 GetCurrentProcess/DuplicateHandle）
# ＝D③ 0x6f1581f0 锁单元计数装填体全 SEQ（e0328 既档 join·首进钩子 0x6f1580a0·门 0x6f157790）
#      ＋0x6f1586c0 二层清零体全 SEQ（e0291 m2 join·前置 callee 0x6f1585a0）
# ＝勘正候选：e0328『0x6f05e410＝调度器初始化（"Engine %x"）』串带归属＝'Engine %x'（VA 0x6f956618）dw 引用
#      恰 1 站 0x6f05f757/0x6f05f758 ∈ 真宿主 0x6f05f710（564B/168·0x90 填充序言带内穷举定位·两既档宿主 extent 外）
# ＝零桥 capstone＋PE 直读；PIN=builder（.local lockdeep-ev-r251/{recon1-2,gen_probe}）自 Game.dll 机械读数注入零手抄；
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-lockdeep-ev.txt")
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


def ox(v):
    return "0x%x" % v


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


def call_sites(start):
    seq, iend, kind, _jm, _rets = walk(start, cap=8000)
    e8, iat = [], []
    for off, hh, m, op in seq:
        if m == "call" and op.startswith("0x"):
            e8.append((off, int(op, 16)))
        elif m == "call" and op.startswith("dword ptr [0x"):
            iat.append((off, int(op[op.find("[") + 1:op.find("]")], 16)))
    return e8, iat, seq, iend, kind


TARGET = 0x6F157170

PIN = {"census": {"e8": [1862649283, 1862656426, 1862656519, 1862657368, 1863665328, 1863675990, 1863676038, 1863676086, 1863676131, 1863676198, 1863752604, 1870331934], "e9": [], "dw": []}, "r250_join": [1862649283, 1862656426, 1862656519, 1862657368, 1863665328, 1863675990, 1863676038, 1863676086, 1863676131, 1863676198, 1863752604, 1870331934], "str_xref": {"OsTime": ["0x6f1546e2"], "SndLoader": ["0x6f169ba6"], "EvtShutdown": ["0x6f05e21f"], "EvtSched#%d": ["0x6f05e5dc"], "Engine %x": ["0x6f05f758"], "BnetConnect": ["0x6f7b0024"]}, "str_va": {"0x6f962dd4": "OsTime", "0x6f963b34": "SndLoader", "0x6f956640": "EvtShutdown", "0x6f956634": "EvtSched#%d", "0x6f956618": "Engine %x", "0x6fa5d5a8": "BnetConnect"}, "bodies": {"m_170": {"tag": "m_170", "start": 1863676272, "size": 9, "insns": 3, "kind": "ret_cc7", "rets": [8], "sha": "65a95f4244df0c3f9f8bf0a04a96dbf10a295add1146664e683651fed30fe12b", "seq": "0|c70100000000|mov|dword ptr [ecx], 0\n6|8bc1|mov|eax, ecx\n8|c3|ret|", "e8": [], "e9": []}, "b_4e0": {"tag": "b_4e0", "start": 1863677152, "size": 39, "insns": 15, "kind": "ret_cc9", "rets": [36], "sha": "2678b6c33183bbe60edc37e4252841bd1a9638709a1edd56578a8da787d4bbf1", "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6a02|push|2\n5|6a00|push|0\n7|6a00|push|0\n9|51|push|ecx\na|ff156ce1946f|call|dword ptr [0x6f94e16c]\n10|50|push|eax\n11|8b4508|mov|eax, dword ptr [ebp + 8]\n14|ff30|push|dword ptr [eax]\n16|ff156ce1946f|call|dword ptr [0x6f94e16c]\n1c|50|push|eax\n1d|ff1598e2946f|call|dword ptr [0x6f94e298]\n23|5d|pop|ebp\n24|c20400|ret|4", "e8": [], "e9": []}, "b_1f0": {"tag": "b_1f0", "start": 1863680496, "size": 45, "insns": 12, "kind": "ret_cc3", "rets": [44], "sha": "8f05b5678d8073b35129218531a7d817616c1bb036405c727b232f3afa640d1f", "seq": "0|b908acbd6f|mov|ecx, 0x6fbdac08\n5|e896f5ffff|call|0x6f157790\na|a128acbd6f|mov|eax, dword ptr [0x6fbdac28]\nf|8bc8|mov|ecx, eax\n11|40|inc|eax\n12|a328acbd6f|mov|dword ptr [0x6fbdac28], eax\n17|85c9|test|ecx, ecx\n19|7505|jne|0x6f158210\n1b|e890feffff|call|0x6f1580a0\n20|ff350cacbd6f|push|dword ptr [0x6fbdac0c]\n26|ff1584e2946f|call|dword ptr [0x6f94e284]\n2c|c3|ret|", "e8": [1863677840, 1863680160], "e9": []}, "b_6c0": {"tag": "b_6c0", "start": 1863681728, "size": 13, "insns": 3, "kind": "ret_cc3", "rets": [12], "sha": "a6a675ffd8f484bb7c88d94b8e7dd46a95a0d6ee3297db0b8ba8db76a3995b08", "seq": "0|e8dbfeffff|call|0x6f1585a0\n5|c7410800000000|mov|dword ptr [ecx + 8], 0\nc|c3|ret|", "e8": [1863681440], "e9": []}, "w_c5c0": {"tag": "w_c5c0", "start": 1862649280, "size": 12, "insns": 6, "kind": "ret_cc4", "rets": [11], "sha": "3f5f13898b6ca3f021d555e44bc5e508fd74d0e225633b525973f843347f309c", "seq": "0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e8a8ab0f00|call|0x6f157170\n8|8bc6|mov|eax, esi\na|5e|pop|esi\nb|c3|ret|", "e8": [1863676272], "e9": []}, "w_0e0": {"tag": "w_0e0", "start": 1863676128, "size": 18, "insns": 7, "kind": "ret_cc14", "rets": [17], "sha": "a2b206c0690b2c9488755657fddbe12c37e0c6a57f04563f2a8725d92da70041", "seq": "0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e888000000|call|0x6f157170\n8|c70600000000|mov|dword ptr [esi], 0\ne|8bc6|mov|eax, esi\n10|5e|pop|esi\n11|c3|ret|", "e8": [1863676272], "e9": []}, "ev_050": {"tag": "ev_050", "start": 1863675984, "size": 36, "insns": 15, "kind": "ret_cc12", "rets": [33], "sha": "02b9683662f562e9bf20493999e258e4273e547f0a848fa0dcae7558de5f2523", "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|8bf1|mov|esi, ecx\n6|e815010000|call|0x6f157170\nb|6a00|push|0\nd|ff750c|push|dword ptr [ebp + 0xc]\n10|ff7508|push|dword ptr [ebp + 8]\n13|6a00|push|0\n15|ff15f4e1946f|call|dword ptr [0x6f94e1f4]\n1b|8906|mov|dword ptr [esi], eax\n1d|8bc6|mov|eax, esi\n1f|5e|pop|esi\n20|5d|pop|ebp\n21|c20800|ret|8", "e8": [1863676272], "e9": []}, "sm_120": {"tag": "sm_120", "start": 1863676192, "size": 36, "insns": 15, "kind": "ret_cc12", "rets": [33], "sha": "bf093bb79ec8e6f74968d62122dfa5a52078f72a1ec6bb612bb25666e4fdd5a4", "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|8bf1|mov|esi, ecx\n6|e845000000|call|0x6f157170\nb|6a00|push|0\nd|ff750c|push|dword ptr [ebp + 0xc]\n10|ff7508|push|dword ptr [ebp + 8]\n13|6a00|push|0\n15|ff15a4e2946f|call|dword ptr [0x6f94e2a4]\n1b|8906|mov|dword ptr [esi], eax\n1d|8bc6|mov|eax, esi\n1f|5e|pop|esi\n20|5d|pop|ebp\n21|c20800|ret|8", "e8": [1863676272], "e9": []}, "os_time": {"tag": "os_time", "start": 1863665280, "size": 135, "insns": 45, "kind": "ret_cc9", "rets": [134], "sha": "b82c4cae0a44baad7c53cbab4670796b7c648ed1499bd90cbd19c4683e400204", "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|6876a08b6f|push|0x6f8ba076\na|64a100000000|mov|eax, dword ptr fs:[0]\n10|50|push|eax\n11|51|push|ecx\n12|53|push|ebx\n13|56|push|esi\n14|57|push|edi\n15|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n1a|33c5|xor|eax, ebp\n1c|50|push|eax\n1d|8d45f4|lea|eax, [ebp - 0xc]\n20|64a300000000|mov|dword ptr fs:[0], eax\n26|8bd9|mov|ebx, ecx\n28|895df0|mov|dword ptr [ebp - 0x10], ebx\n2b|8d7b10|lea|edi, [ebx + 0x10]\n2e|8bcf|mov|ecx, edi\n30|e8bb2a0000|call|0x6f157170\n35|6a00|push|0\n37|6a01|push|1\n39|8d4b14|lea|ecx, [ebx + 0x14]\n3c|c745fc00000000|mov|dword ptr [ebp - 4], 0\n43|e888290000|call|0x6f157050\n48|891df4abbd6f|mov|dword ptr [0x6fbdabf4], ebx\n4e|8d4b14|lea|ecx, [ebx + 0x14]\n51|c645fc01|mov|byte ptr [ebp - 4], 1\n55|c7431832000000|mov|dword ptr [ebx + 0x18], 0x32\n5c|e8cf3d0000|call|0x6f1584b0\n61|68d42d966f|push|0x6f962dd4\n66|57|push|edi\n67|33d2|xor|edx, edx\n69|b99051156f|mov|ecx, 0x6f155190\n6e|e83d2e0000|call|0x6f157530\n73|8bc3|mov|eax, ebx\n75|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n78|64890d00000000|mov|dword ptr fs:[0], ecx\n7f|59|pop|ecx\n80|5f|pop|edi\n81|5e|pop|esi\n82|5b|pop|ebx\n83|8be5|mov|esp, ebp\n85|5d|pop|ebp\n86|c3|ret|", "e8": [1863675984, 1863676272, 1863677232, 1863681200], "e9": []}, "snd": {"tag": "snd", "start": 1863752464, "size": 196, "insns": 58, "kind": "ret_cc12", "rets": [195], "sha": "b7cb7ea339c9404c39dfe1ccbaa23d6b112f9ddcfb9b33b3014c470d588e1a2b", "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|6811ab8b6f|push|0x6f8bab11\na|64a100000000|mov|eax, dword ptr fs:[0]\n10|50|push|eax\n11|83ec08|sub|esp, 8\n14|56|push|esi\n15|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n1a|33c5|xor|eax, ebp\n1c|50|push|eax\n1d|8d45f4|lea|eax, [ebp - 0xc]\n20|64a300000000|mov|dword ptr fs:[0], eax\n26|b91837be6f|mov|ecx, 0x6fbe3718\n2b|e870e9feff|call|0x6f1584b0\n30|b91c37be6f|mov|ecx, 0x6fbe371c\n35|e866e9feff|call|0x6f1584b0\n3a|e88154eeff|call|0x6f04efd0\n3f|8b354437be6f|mov|esi, dword ptr [0x6fbe3744]\n45|a34037be6f|mov|dword ptr [0x6fbe3740], eax\n4a|85f6|test|esi, esi\n4c|7416|je|0x6f169b74\n4e|8bce|mov|ecx, esi\n50|e89bd6feff|call|0x6f157200\n55|6a00|push|0\n57|6aff|push|-1\n59|68700b956f|push|0x6f950b70\n5e|56|push|esi\n5f|e85a6afbff|call|0x6f1205ce\n64|6a00|push|0\n66|6829020000|push|0x229\n6b|68fc3a966f|push|0x6f963afc\n70|6a04|push|4\n72|e8a16afbff|call|0x6f120628\n77|8bf0|mov|esi, eax\n79|8975f0|mov|dword ptr [ebp - 0x10], esi\n7c|8975ec|mov|dword ptr [ebp - 0x14], esi\n7f|c745fc00000000|mov|dword ptr [ebp - 4], 0\n86|85f6|test|esi, esi\n88|7409|je|0x6f169ba3\n8a|8bce|mov|ecx, esi\n8c|e8cfd5feff|call|0x6f157170\n91|eb02|jmp|0x6f169ba5\n93|33f6|xor|esi, esi\n95|68343b966f|push|0x6f963b34\n9a|56|push|esi\n9b|33d2|xor|edx, edx\n9d|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\na4|b9a0a1166f|mov|ecx, 0x6f16a1a0\na9|89354437be6f|mov|dword ptr [0x6fbe3744], esi\naf|e86cd9feff|call|0x6f157530\nb4|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\nb7|64890d00000000|mov|dword ptr fs:[0], ecx\nbe|59|pop|ecx\nbf|5e|pop|esi\nc0|8be5|mov|esp, ebp\nc2|5d|pop|ebp\nc3|c3|ret|", "e8": [1862594512, 1863452110, 1863452200, 1863676272, 1863676416, 1863677232, 1863681200], "e9": []}, "c_85a0": {"tag": "c_85a0", "start": 1863681440, "size": 14, "insns": 3, "kind": "ret_cc2", "rets": [13], "sha": "3e77d9d56433f81c4a3079b09974a8bfdc53ae2aaa4c2ec04ce942b5ec2dd73a", "seq": "0|c70101000000|mov|dword ptr [ecx], 1\n6|c7410400000000|mov|dword ptr [ecx + 4], 0\nd|c3|ret|", "e8": [], "e9": []}}, "aux": {"h_e110": {"start": 1862656272, "size": 768, "insns": 245, "kind": "ret_seamless_prologue", "rets": [767], "sha": "5454458845efaf7bbf426a8a22087b3bd01434d0861cd7072a2eea2ee722744d"}, "h_e410": {"start": 1862657040, "size": 747, "insns": 238, "kind": "ret_cc5", "rets": [746], "sha": "f923513290dcb14b01284a961635d9d59f78409dabd7e73bd74f6d6436658190"}, "h_fd40": {"start": 1870331200, "size": 992, "insns": 319, "kind": "ret_seamless_prologue", "rets": [86, 183, 989], "sha": "4568c16396800e4508a9ce24d49403627c45ea4b67739cac08ac92217f638a79"}, "c_80a0": {"start": 1863680160, "size": 252, "insns": 73, "kind": "ret_cc4", "rets": [251], "sha": "8ad0e29749de5cbe631635ee08b17770b417f467a389a4c9488e82b031d49f91"}, "h_f710": {"start": 1862661904, "size": 564, "insns": 168, "kind": "ret_cc12", "rets": [561], "sha": "a3a896da89791e600f4fa45f4778263359ddc9393e63154b1e4329a887c4d12d"}}, "iat": {"0x6f94e16c": "KERNEL32.dll!GetCurrentProcess", "0x6f94e298": "KERNEL32.dll!DuplicateHandle", "0x6f94e284": "KERNEL32.dll!LeaveCriticalSection", "0x6f94e1f4": "KERNEL32.dll!CreateEventA", "0x6f94e2a4": "KERNEL32.dll!CreateSemaphoreA"}, "needle": {"b4e0_getcurproc_stations": [1863677162, 1863677174], "b4e0_dup_station": 1863677181, "b4e0_push2_off": 3, "b4e0_argread_off": 17, "b1f0_gate_station": 1863680501, "b1f0_hook_station": 1863680523, "b1f0_leave_station": 1863680534, "b1f0_dw_read_station": 1863680506, "b1f0_dw": [1874701320, 1874701352, 1874701324], "b6c0_pre_station": 1863681728, "b6c0_zero_off": 5, "m170_seq": "0|c70100000000|mov|dword ptr [ecx], 0\n6|8bc1|mov|eax, ecx\n8|c3|ret|", "os_time_station": 1863665328, "os_time_str_station": 1863665378, "snd_station": 1863752604, "snd_str_station": 1863752614, "ev_station": 1863675990, "sm_station": 1863676198, "evtshutdown_stations": [1862656426, 1862656519], "evtsched_station": 1862657368, "bnet_station": 1870331934, "engine_x_dw_station": 1862661976, "engine_x_push_station": 1862661975, "engine_x_host": 1862661904, "engine_x_host_off": 71, "r250_wrap_stations": [1863676038, 1863676086], "host_calls": {"0x6f05e110": {"0x6f157170": 2, "0x6f157530": 1, "0x6f157050": 1}, "0x6f05e410": {"0x6f157170": 1, "0x6f157530": 1, "0x6f771ab4": 1}, "0x6f7afd40": {"0x6f157170": 1, "0x6f157530": 1, "0x6f157840": 2, "0x6f158460": 2}, "0x6f154680": {"0x6f157170": 1, "0x6f157530": 1, "0x6f157050": 1}, "0x6f169b10": {"0x6f157170": 1, "0x6f157530": 1}}}}


BODY_ORDER = [
    ("m_170", "0x6f157170 清零微原语"),
    ("b_4e0", "0x6f1574e0 句柄重装体（DuplicateHandle）"),
    ("b_1f0", "0x6f1581f0 锁单元计数装填体"),
    ("b_6c0", "0x6f1586c0 二层清零体"),
    ("w_c5c0", "0x6f05c5c0 微包装 A（boot 域）"),
    ("w_0e0", "0x6f1570e0 微包装 B（锁域带）"),
    ("ev_050", "0x6f157050 CreateEventA 通道"),
    ("sm_120", "0x6f157120 CreateSemaphoreA 通道"),
    ("os_time", "0x6f154680 OsTime 计时对象构造体（e0180 join）"),
    ("snd", "0x6f169b10 SndLoader 音效装载线程（e0341 join）"),
    ("c_85a0", "0x6f1585a0 二层清零前置 callee"),
]

AUX_ORDER = [
    ("h_e110", "0x6f05e110 EvtShutdown 线程构造体（e0328 join）"),
    ("h_e410", "0x6f05e410 EvtSched 调度器初始化（extent join）"),
    ("h_fd40", "0x6f7afd40 BnetConnect（e0341 join）"),
    ("c_80a0", "0x6f1580a0 计数装填首进钩子"),
    ("h_f710", "0x6f05f710 'Engine %x' 真宿主（勘正候选锚）"),
]


def verify():
    P = PIN
    e8 = rel_census(0xE8, TARGET)
    e9 = rel_census(0xE9, TARGET)
    dwv = dw_text_census(TARGET)
    check(sorted(e8) == sorted(P["r250_join"]), "census e8 == R250 12-station join")
    check(len(e8) == 12, "census e8 count 12")
    check(e9 == [], "census e9 zero")
    check(dwv == [], "census dw zero")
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
    slots = import_slots()
    for k, v in P["iat"].items():
        check(slots[int(k, 16)] == v, "iat %s" % k)
    N = P["needle"]
    e8s, iats, _seq, _iend, _kind = call_sites(0x6F1574E0)
    got = sorted(0x6F1574E0 + o for o, a in iats if a == 0x6F94E16C)
    check(got == sorted(N["b4e0_getcurproc_stations"]), "b4e0 GetCurrentProcess x2 stations")
    dup = [0x6F1574E0 + o for o, a in iats if a == 0x6F94E298]
    check(dup == [N["b4e0_dup_station"]], "b4e0 DuplicateHandle station")
    check(NL + "3|6a02|push|2" + NL in NL + P["bodies"]["b_4e0"]["seq"] + NL,
          "b4e0 push 2 at off 3 (DUPLICATE_SAME_ACCESS)")
    b1sites = call_sites(0x6F1581F0)
    g = [0x6F1581F0 + o for o, t in b1sites[0] if t == 0x6F157790]
    check(g == [N["b1f0_gate_station"]], "b1f0 gate 0x6f157790 station (e0328 join)")
    hk = [0x6F1581F0 + o for o, t in b1sites[0] if t == 0x6F1580A0]
    check(hk == [N["b1f0_hook_station"]], "b1f0 first-ref hook 0x6f1580a0 station")
    lv = [0x6F1581F0 + o for o, a in b1sites[1] if a == 0x6F94E284]
    check(lv == [N["b1f0_leave_station"]], "b1f0 LeaveCriticalSection station")
    b1ops = " ".join(op for _o, _h, _m, op in b1sites[2])
    for dv in N["b1f0_dw"]:
        check(hx(dv) in b1ops, "b1f0 dw %s present" % hx(dv))
    b6sites = call_sites(0x6F1586C0)
    pre = [0x6F1586C0 + o for o, t in b6sites[0] if t == 0x6F1585A0]
    check(pre == [N["b6c0_pre_station"]], "b6c0 pre-callee 0x6f1585a0 station")
    check(any("ecx + 8" in op and o == N["b6c0_zero_off"] for o, _h, _m, op in b6sites[2]),
          "b6c0 mov [ecx+8],0 at off 5 (e0291 m2 join)")
    for name, st in [("OsTime", N["os_time_str_station"]), ("SndLoader", N["snd_str_station"]),
                     ("EvtShutdown", None), ("EvtSched#%d", None), ("BnetConnect", None),
                     ("Engine %x", N["engine_x_dw_station"])]:
        va = [k for k, v in P["str_va"].items() if v == name]
        if va:
            hits = dw_text_census(int(va[0], 16))
            if st is not None:
                check(hits == [st], "str %s single xref station" % name)
            else:
                check(len(hits) == 1, "str %s single xref" % name)
    check(dw_text_census(0x6F956618) == [N["engine_x_dw_station"]], "Engine %x dw census single")
    check(rb(N["engine_x_push_station"], 5) == bytes.fromhex("681866956f"),
          "engine_x push 0x6f956618 at 0x6f05f757")
    hm = P["aux"]["h_f710"]
    check(N["engine_x_host"] == hm["start"] and N["engine_x_host_off"] < hm["size"],
          "engine_x host covers station")
    for host, counts in N["host_calls"].items():
        e8h, _ih, _s2, _e2, _k2 = call_sites(int(host, 16))
        for t, cnt in counts.items():
            got = sum(1 for _o, tt in e8h if tt == int(t, 16))
            check(got == cnt, "host %s call %s == %d" % (host, t, cnt))
    e8w, _iw, _sw, _ew, _kw = call_sites(0x6F157080)
    check([0x6F157080 + o for o, t in e8w if t == TARGET] == [N["r250_wrap_stations"][0]],
          "wrap A station == R250 join 0x6f157086")
    e8w2, _iw2, _sw2, _ew2, _kw2 = call_sites(0x6F1570B0)
    check([0x6F1570B0 + o for o, t in e8w2 if t == TARGET] == [N["r250_wrap_stations"][1]],
          "wrap B station == R250 join 0x6f1570b6")


def bd(tag):
    m = PIN["bodies"][tag]
    return "`%s` %dB/%d %s rets%s" % (hx(m["start"]), m["size"], m["insns"], m["kind"], m["rets"])


def ax(tag):
    m = PIN["aux"][tag]
    return "`%s` %dB/%d %s rets%s" % (hx(m["start"]), m["size"], m["insns"], m["kind"], m["rets"])


def render_summary():
    P = PIN
    N = P["needle"]
    L = []
    A = L.append
    A("R251 RENDER-LOCKDEEP-EV＝render 台账 R251＝R250 沿留①②③兑现（0x6f157170 清零微原语 caller 域谱余件＋0x6f1574e0/0x6f1581f0/0x6f1586c0 三体 own-body 全 SEQ·取证窗·零桥 capstone＋PE 直读·零新 REA job〔查库先行＝三址仅命中 e0291 R250 自身叙述（aux 形带界）＋0x6f1581f0/0x6f1586c0/0x6f157170 部分既档称谓（e0328 计数装填·e0291 m1/m2 形·e0180 OsTime·e0341 SndLoader/BnetConnect）＝SEQ/归容空洞成立〕）＝验证＝evidence/parsers/probe_render_lockdeep_ev.py --write 双跑＋--check 复跑同哈希（sha256 见命令行输出·11 体全 SEQ＋aux 5 形＋IAT 5 槽＋站级 needle 27 组）＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零 crates＝全量未跑〔多窗口令〕。")
    A("D①＝**caller 域谱（R250 沿留①闭合）**＝`0x6f157170`＝" + bd("m_170") +
      "＝**清零微原语**（`mov [ecx],0; mov eax,ecx; ret`＝首字段清零＋返回 this）＝**census 复钉：E8 恰 12 站逐位＝R250 PIN 站表逐位 join·E9=0·dw=0＝纯 E8 直调面**＝12 站→**11 宿主全归容零 unresolved**（0x6f05e110 一体两站）＝**域定谳：COs 内核对象族（同步/线程对象）构造共同首站清零原语**——各通道构造体先清零对象头字段再装内核句柄/命名：")
    A("D①-1 **Os 同步对象通道三件套**＝Event `0x6f157050`＝" + bd("ev_050") +
      "＝**CreateEventA 通道**（call 0x6f157170 站 " + hx(N["ev_station"]) + "→`call [0x6f94e1f4]=KERNEL32!CreateEventA`）｜Semaphore `0x6f157120`＝" + bd("sm_120") +
      "＝**CreateSemaphoreA 通道**（call 0x6f157170 站 " + hx(N["sm_station"]) + "→`call [0x6f94e2a4]=KERNEL32!CreateSemaphoreA`）｜Mutex 包装对 `0x6f157080/0x6f1570b0`（站 " + hx(N["r250_wrap_stations"][0]) + "/" + hx(N["r250_wrap_stations"][1]) + "＝**R250 既档逐位 join**·fresh walk 复核）＝R250 互斥双通道上补齐 Event/Semaphore 两姊妹通道。")
    A("D①-2 **清零构造微包装两件**＝`0x6f05c5c0`＝" + bd("w_c5c0") +
      "＝`push esi; mov esi,ecx; call 0x6f157170（清零 this 首字段）→mov eax,esi→ret`＝构造清零包装（boot 域 0x6f05c 带·零 IAT 零串）｜`0x6f1570e0`＝" + bd("w_0e0") +
      "＝同形＋第二字段 `mov [esi],0`（锁域带内·ret_cc14）＝两件 own-body 全 SEQ 在 PIN·调用方归属沿留。")
    A("D①-3 **COsThread 线程宿主五件**＝EvtShutdown 线程构造体 `0x6f05e110`＝" + ax("h_e110") +
      "＝**两站 " + hx(N["evtshutdown_stations"][0]) + "/" + hx(N["evtshutdown_stations"][1]) + "**（串带 'EvtSched.cpp'/'EvtShutdown'/'.PAVCOsThread@@'·call {0x6f157170×2·0x6f157530×1·0x6f157050×1·0x6f157200…}＝**e0328 命名站② join**）｜EvtSched 调度器初始化 `0x6f05e410`＝" + ax("h_e410") +
      "＝站 " + hx(N["evtsched_station"]) + "（**extent 747B＝e0328/R250 既档 extent join**·串带 'EvtSched.cpp'/'EvtSched#%d'·call {0x6f157170·0x6f157530·0x6f771ab4〔e0341 TSStaticArray 装配原语 join〕·0x6f1584b0×2…}）｜OsTime `0x6f154680`＝" + bd("os_time") +
      "＝站 " + hx(N["os_time_station"]) + "（**e0180 join**：W32\\Time.cpp 计时对象·'OsTime' 串站 " + hx(N["os_time_str_station"]) + "·dw DAT_6fbdabf4 join·call {0x6f157170·0x6f157050 Event 通道·0x6f1584b0·0x6f157530}）｜SndLoader `0x6f169b10`＝" + bd("snd") +
      "＝站 " + hx(N["snd_station"]) + "（**e0341 join**：W32\\OsISndCache.cpp:0x229 音效装载线程·'SndLoader' 串站 " + hx(N["snd_str_station"]) + "·dw {0x6fbe3740/0x6fbe3744＝DAT_6fbe3744 join}）｜BnetConnect `0x6f7afd40`＝" + ax("h_fd40") +
      "＝站 " + hx(N["bnet_station"]) + "（**e0341 ⑤ join**：'BnetConnect'/'BattleNetChat.cpp'/'.?AUAddrGateway@BattleNetChat@BattleNet@@' 串带·rets 三站·call {0x6f157840×2/0x6f158460×2 lock 通道对·0x6f157170·0x6f157530}）＝**五件宿主 call 计数机读**＝" + "；".join("%s{%s}" % (h, "·".join("%s×%d" % (k, v) for k, v in c.items())) for h, c in sorted(N["host_calls"].items())) + "。")
    A("D②＝**句柄重装体全 SEQ（R250 沿留②闭合）**＝`0x6f1574e0`＝" + bd("b_4e0") +
      "＝`push {2,0,0,ecx}`（off 3/5/7/9·2=**DUPLICATE_SAME_ACCESS**）→`GetCurrentProcess [0x6f94e16c]` 站 " + hx(N["b4e0_getcurproc_stations"][0]) + "/" + hx(N["b4e0_getcurproc_stations"][1]) + "×2→push eax→`mov eax,[ebp+8]`（off " + ox(N["b4e0_argread_off"]) + "）→push [eax]→`GetCurrentProcess`×2→`DuplicateHandle [0x6f94e298]` 站 " + hx(N["b4e0_dup_station"]) +
      "→ret 4＝**DuplicateHandle(GetCurrentProcess(), *arg, GetCurrentProcess(), ecx=this 出参槽, 0, FALSE, DUPLICATE_SAME_ACCESS)＝把 [arg+0] 句柄同权限复制进 this 首字段**＝**IAT 新钉 {0x6f94e16c GetCurrentProcess·0x6f94e298 DuplicateHandle}**＝R250「关旧句柄＋重装」称谓机读落地（0x6f157210 装配方唯一 E8 caller 既档 join）。")
    A("D③＝**双子 own-body 全 SEQ（R250 沿留③闭合）**＝①`0x6f1581f0`＝" + bd("b_1f0") +
      "＝**锁单元引用计数装填体**（`mov ecx,0x6fbdac08`→call 0x6f157790 站 " + hx(N["b1f0_gate_station"]) + "＝**e0328 既档五单元聚合门 join**→`mov eax,[0x6fbdac28]` 读站 " + hx(N["b1f0_dw_read_station"]) + "→inc→回写→旧值==0→call 0x6f1580a0 首进钩子站 " + hx(N["b1f0_hook_station"]) + "〔" + ax("c_80a0") + " 带界〕→push [0x6fbdac0c]→`LeaveCriticalSection [0x6f94e284]` 站 " + hx(N["b1f0_leave_station"]) +
      "→ret）＝**e0328『同单元计数装填（inc→0→FUN_6f1580a0）』逐位 join＋e0291 三件全局 {0x6fbdac08/0x6fbdac28/0x6fbdac0c} join**＝唯一 E8 caller 0x6f157103∈0x6f157100（R250 既档 join）＝②`0x6f1586c0`＝" + bd("b_6c0") +
      "＝**二层清零体**（call 0x6f1585a0 站 " + hx(N["b6c0_pre_station"]) + "〔" + bd("c_85a0") + "＝`mov [ecx],1; mov [ecx+4],0` 字段对初始化微体·新钉〕→`mov [ecx+8],0` off " + ox(N["b6c0_zero_off"]) + "→ret）＝**e0291『m2 二层体 [this+8]=0』join＋前置 callee 0x6f1585a0 新钉（E8 恰 1 站）**＝三层字段装订 {[this]=1·[this+4]=0·[this+8]=0}。")
    A("勘正候选＝**e0328『0x6f05e410＝EvtSched.cpp@0x311 调度器初始化（\"Engine %x\"）』串带归属**＝机读：'Engine %x'（VA 0x6f956618）.text dw 引用**恰 1 站 " + hx(N["engine_x_push_station"]) + "（push 指令站）/" + hx(N["engine_x_dw_station"]) + "（操作数站）**＝`push 0x6f956618`→sprintf 系 0x6f1205d4＝**真宿主 0x6f05f710**（" + ax("h_f710") + "·站体偏 " + ox(N["engine_x_host_off"]) + "·0x90 填充序言·带内穷举定位）＝**两既档宿主 extent 外**（0x6f05e110=[0x6f05e110,0x6f05e410)·0x6f05e410=[0x6f05e410,0x6f05e6fb) 747B）＝0x6f05e410 实际串带机读 {EvtSched.cpp/EvtSched#%d}＝**e0328 该站串带称谓勘正候选成立**（跨域注记·归 EvtSched 域窗裁定·本窗只登记机读零代修）。")
    A("aux 形表（size/insns/kind/rets 全机读）＝" + "；".join(
        "%s:%dB/%d/%s/%s" % (t, m["size"], m["insns"], m["kind"], m["rets"])
        for t, m in sorted(P["aux"].items())) + "。")
    A("IAT 名面＝" + "；".join("%s=%s" % (k, v) for k, v in sorted(P["iat"].items())) + "＝0x6f94e16c/0x6f94e298（D② 重装体对）·0x6f94e284（D③ LeaveCS 尾）·0x6f94e1f4/0x6f94e2a4（D①-1 Event/Semaphore 通道对）。")
    A("对账＝调度派工令（前身 sess_3eb7db17 RENDER-LEASEDEEP 世系同会话三棒 R248/R249/R250 已落库 fff9c0fe6/274a625d1/43a3d2a5a 到限交棒·idle 非判死·ListSessions 现读核态防复活撞车）＝开工 fetch HEAD==origin/main==b0431438d（AUDIO-REGCHAIN-EV audio 轮 95）＝台账末节现读第250轮＝R250 沿留①②③逐件查库核＝空洞成立（0x6f1574e0/0x6f1581f0/0x6f1586c0 仅命中 R250 aux 形＋e0328/e0291 称谓与全局三件＝SEQ 空洞；0x6f157170 命中 R250 PIN 12 站机读表＝余件宿主归容空洞＋三处既档宿主称谓 join〔e0180 OsTime·e0328 EvtShutdown/EvtSched·e0341 SndLoader/BnetConnect〕）＝取 R251＝「第251轮」台账零占用＝「取证注记二十五」零命中（全档最大二十四＝AUDIO 轮 95）＝件名谱 lockdeep ls-files 零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件（e0335 M＝CAMDEEP 续棒·sdbhost20 两 M＝render 他窗·audio-hitcc M＝audio 他窗·q2sub ??＝死窗残留·menu-case1fix ??＝MENU-CASE1FIX-W 写码在跑）零触碰零卷入＝e0291.md 同档异列（AUDIO 声域节与本窗租约锁面节·BLOBFILE 显式 --base 落库前重 fetch）＝crates/ 零触碰＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零新 REA job。")
    A("沿留移交（R252 起·按需域窗）＝①0x6f1585a0/0x6f1580a0 两 callee own-body 深读（本窗带界：14B/3＋252B/73）②'Engine %x' 真宿主 0x6f05f710 体逐支读法（勘正候选裁定归 EvtSched 域窗·564B/168）③0x6f1570e0/0x6f05c5c0 两微包装语义（直通包装/初始化通道归属）④[0x6fbe3a28] 域指针运行期指向（运行期他机承原样）⑤互斥名参域 [ebp+8] 字符串域走查（域窗按需承原样）⑥链头站谱余件/分派族低频宿主/NetProvider 宿主域（R245/R248/R249 承原样）⑦vt[0] 运行期接线（运行期他机承原样）＝**R250 沿留①②③就此闭合（①caller 域谱 12→11 宿主全归容·②③三体全 SEQ＋IAT 新钉五槽）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R251 节「R250 沿留①②③就此闭合」句核落库＝提交后收班。")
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
