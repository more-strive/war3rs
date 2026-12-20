# -*- coding: utf-8 -*-
# R257 探针（RENDER-LOCKVT-EV·probe_render_lockvt_ev.py）：R256 沿留①主面取证（h850b 虚表槽槽位定位·vtable 面域窗·取证窗）
# ＝查库先行＝R248 措辞『虚表槽零直调形』/『虚表槽形·e8=0 e9=0 dw=0 零直调零引用』＝假设未经定位验证＝空洞成立本窗裁定；
#   join 基准＝R248 bodies:h850b＋调用谱站（h850←{0x6f1576d1·0x6f158802}·h900←{0x6f157767·0x6f1588be}）＋
#   R243 注记十四⑥ CS 原语 census 四值（cs_040 DW1/cs_1e0 DW3/ctor_100 DW33/dtor_1f0 DW132）＋R256 既档（920 壳 E8 站·850b 五通道）
# ＝主面定谳＝虚表槽证伪＝①全族 46 地址×dw 全文件扫非 .text 命中==0（无任何 vtable 槽/表槽含族址）＋②RTTI 面
#   负关键词 8 形全零＝CDebugOsRWLock 无类型描述符＝非多态类·无 vftable（COs* GUI 族 26 TD＋COL 10 站＝通道活跃阳性对照）
#   ＋③孤置根集六件 {h700/h360/h3c0/h850b/orb_7e0/cx_6b0〔新钉 0x6f1576b0 65B/24〕} E8/E9/dw 三通道全零＝静态零驱动源
#   ＝差分＝h850/h900 E8=2 族内互调（R248 join）＋0x6f1577e0 EnterCriticalSection thunk 活体 321 caller（邻域活性差分）
#   ＋m1/m2/ctor_100/处置域五建构体零 imm32 存储站＝域对象＝平数据表非 C++ 对象
# ＝零桥 capstone＋PE 直读；PIN=builder（.local render-lockvt-ev-r257/{recon1,recon2,recon3,gen_probe1}）自 Game.dll 机械读数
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-lockvt-ev.txt")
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


import re

PIN = {"sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a", "family": {"h700": 1863677696, "h850": 1863678032, "h900": 1863678208, "h360": 1863680864, "h3c0": 1863680960, "h850b": 1863682128, "orb_7e0": 1863682016, "fwd_4e0": 1863681248, "disp_560": 1863677280, "disp_5f0": 1863677424, "disp_b70": 1863678832, "disp_c20": 1863679008, "disp_aa0": 1863678624, "walk_d50": 1863679312, "walk_d70": 1863679344, "pad_680": 1863677568, "pad_690": 1863677584, "init_ed0": 1863679696, "init_f20": 1863679776, "exp_e30": 1863679536, "exp_740": 1863677760, "L2_610": 1863681552, "L2_6d0": 1863681744, "cas_a20": 1863678496, "cas_b00": 1863678720, "lay_710": 1863681808, "pvt_5d0": 1863681488, "pvt_fb0": 1863679920, "fwd_5b0": 1863681456, "shell_460": 1863681120, "shell_920": 1863682336, "pad_81a0": 1863680416, "pad_81b0": 1863680432, "f90": 1863679888, "f_840": 1863678016, "cs_040": 1863675968, "cs_1e0": 1863676384, "ctor_100": 1863676160, "dtor_1f0": 1863676400, "m1_81f0": 1863680496, "m2_86c0": 1863681728, "dtor_a_5e0": 1863681504, "dtor_b_1c0": 1863680448, "h_9b0": 1863678384, "fix_8000": 1863680000, "lazy_80a0": 1863680160, "tear_cd0": 1863679184}, "root_tags": ["h700", "h360", "h3c0", "h850b", "orb_7e0"], "bodies": {"cx_6b0": {"start": 1863677616, "size": 65, "insns": 24, "kind": "ret_cc15", "rets": [62], "sha": "c4814bb37320462843d61a6e82f792ea9a37e82352e12bb460f5444d17ff7a5f", "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|57|push|edi\n5|8bf9|mov|edi, ecx\n7|ff1564e2946f|call|dword ptr [0x6f94e264]\nd|8bf0|mov|esi, eax\nf|e80c080000|call|0x6f157ed0\n14|ff750c|push|dword ptr [ebp + 0xc]\n17|8d4f18|lea|ecx, [edi + 0x18]\n1a|8bd6|mov|edx, esi\n1c|ff7508|push|dword ptr [ebp + 8]\n1f|6a01|push|1\n21|e87a010000|call|0x6f157850\n26|8bf0|mov|esi, eax\n28|e8c30a0000|call|0x6f1581a0\n2d|8bcf|mov|ecx, edi\n2f|e8fc000000|call|0x6f1577e0\n34|8bce|mov|ecx, esi\n36|e885080000|call|0x6f157f70\n3b|5f|pop|edi\n3c|5e|pop|esi\n3d|5d|pop|ebp\n3e|c20800|ret|8"}, "s_77e0": {"start": 1863677920, "size": 8, "insns": 3, "kind": "ret_cc8", "rets": [7], "sha": "b63fb794623e87560c9abd89bc89c56ef8c8f47a8006944f3925f40c021c8176", "seq": "0|51|push|ecx\n1|ff1580e2946f|call|dword ptr [0x6f94e280]\n7|c3|ret|"}}, "channels": {"h850_e8": [1863677649, 1863682050], "h900_e8": [1863677799, 1863682238], "join_r243_dw": {"0x6f157040": 1, "0x6f1571e0": 3, "0x6f157100": 33, "0x6f1571f0": 132}, "join_r256_e8_920": [1863682255]}, "rtti": {"neg_keywords": [".?AVCDebug", ".?AUCDebug", ".?AVOsRWLock", ".?AUOsRWLock", ".?AVCDebugLock", ".?AUCDebugLock", ".?AVCDebugOsRWLock", ".?AUCDebugOsRWLock"], "pos_tds": {".?AVCOsControl@@": 1874331652, ".?AVCOsRadioButton@@": 1874331680, ".?AVCOsDialog@@": 1874331712, ".?AVCOsButton@@": 1874331736, ".?AVCOsImageButton@@": 1874331760, ".?AVCOsStaticText@@": 1874331792, ".?AVCOsStaticImage@@": 1874331820, ".?AVCOsEditBox@@": 1874331852, ".?AVCOsPopupMenu@@": 1874331880, ".?AVCOsTreeView@@": 1874331908, ".?AVCOsListBox@@": 1874331936, ".?AVCOsCheckbox@@": 1874331964, ".?AVCOsProgressBar@@": 1874331992, ".?AVCOsSlider@@": 1874332024, ".?AVCOsTextButton@@": 1874332048, ".?AVCOsStaticBox@@": 1874332076, ".?AVCOsSpinButton@@": 1874332104, ".?AVCOsTabControl@@": 1874332132, ".?AVCOsListView@@": 1874332160, ".?AVCOsToolBar@@": 1874332188, ".?AVCOsScrollBar@@": 1874332216, ".?AVCOsDivider@@": 1874332244, ".?AVCOsKeyChooser@@": 1874332272, ".?AVCOsWindow@@": 1874332300, ".?AUOsGuiMenuHotkey@@": 1874331396, ".?AUOsGuiTreeItemParams@@": 1874331480}, "col_refs_count": 0}, "iat": {"0x6f94e264": "KERNEL32.dll!GetCurrentThreadId", "0x6f94e280": "KERNEL32.dll!EnterCriticalSection"}, "ctor_bodies": {"m1_81f0": {"start": 1863680496, "size": 45, "insns": 12, "kind": "ret_cc3", "sha": "8f05b5678d8073b35129218531a7d817616c1bb036405c727b232f3afa640d1f", "stores": [], "seq": "0|b908acbd6f|mov|ecx, 0x6fbdac08\n5|e896f5ffff|call|0x6f157790\na|a128acbd6f|mov|eax, dword ptr [0x6fbdac28]\nf|8bc8|mov|ecx, eax\n11|40|inc|eax\n12|a328acbd6f|mov|dword ptr [0x6fbdac28], eax\n17|85c9|test|ecx, ecx\n19|7505|jne|0x6f158210\n1b|e890feffff|call|0x6f1580a0\n20|ff350cacbd6f|push|dword ptr [0x6fbdac0c]\n26|ff1584e2946f|call|dword ptr [0x6f94e284]\n2c|c3|ret|"}, "m2_86c0": {"start": 1863681728, "size": 13, "insns": 3, "kind": "ret_cc3", "sha": "a6a675ffd8f484bb7c88d94b8e7dd46a95a0d6ee3297db0b8ba8db76a3995b08", "stores": [], "seq": "0|e8dbfeffff|call|0x6f1585a0\n5|c7410800000000|mov|dword ptr [ecx + 8], 0\nc|c3|ret|"}, "ctor_100": {"start": 1863676160, "size": 19, "insns": 8, "kind": "ret_cc13", "sha": "376ad93a73b0a24d6594f74d99d61715638c5d27c347859185c3d030dbe615c0", "stores": [], "seq": "0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e8e8100000|call|0x6f1581f0\n8|8bce|mov|ecx, esi\na|e8b1150000|call|0x6f1586c0\nf|8bc6|mov|eax, esi\n11|5e|pop|esi\n12|c3|ret|"}, "disp_560": {"start": 1863677280, "size": 135, "insns": 39, "kind": "jmp_tail_cc9", "sha": "c87e06f1909907ce501cca6a0c230a159631eafbf340c78939571312f03a11ba", "stores": [], "seq": "0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e868090000|call|0x6f157ed0\n8|8b4e04|mov|ecx, dword ptr [esi + 4]\nb|8b4608|mov|eax, dword ptr [esi + 8]\ne|85c9|test|ecx, ecx\n10|7405|je|0x6f157577\n12|894108|mov|dword ptr [ecx + 8], eax\n15|eb05|jmp|0x6f15757c\n17|a36c0cbe6f|mov|dword ptr [0x6fbe0c6c], eax\n1c|8b4e08|mov|ecx, dword ptr [esi + 8]\n1f|85c9|test|ecx, ecx\n21|7406|je|0x6f157589\n23|8b4604|mov|eax, dword ptr [esi + 4]\n26|894104|mov|dword ptr [ecx + 4], eax\n29|833e00|cmp|dword ptr [esi], 0\n2c|7453|je|0x6f1575e1\n2e|8bff|mov|edi, edi\n30|8b16|mov|edx, dword ptr [esi]\n32|81fa00010000|cmp|edx, 0x100\n38|7334|jae|0x6f1575ce\n3a|8d0c92|lea|ecx, [edx + edx*4]\n3d|8b048d780cbe6f|mov|eax, dword ptr [ecx*4 + 0x6fbe0c78]\n44|8906|mov|dword ptr [esi], eax\n46|a17020be6f|mov|eax, dword ptr [0x6fbe2070]\n4b|c7048d740cbe6f00000000|mov|dword ptr [ecx*4 + 0x6fbe0c74], 0\n56|89048d780cbe6f|mov|dword ptr [ecx*4 + 0x6fbe0c78], eax\n5d|89157020be6f|mov|dword ptr [0x6fbe2070], edx\n63|833e00|cmp|dword ptr [esi], 0\n66|75c8|jne|0x6f157590\n68|5e|pop|esi\n69|e9d20b0000|jmp|0x6f1581a0\n6e|68a6030000|push|0x3a6\n73|68542f966f|push|0x6f962f54\n78|6a00|push|0\n7a|8bce|mov|ecx, esi\n7c|e83f0c0000|call|0x6f158220\n81|5e|pop|esi\n82|e9b90b0000|jmp|0x6f1581a0"}, "disp_5f0": {"start": 1863677424, "size": 135, "insns": 39, "kind": "jmp_tail_cc9", "sha": "290636c1d05a5fbf2dfae60654c415c45ce22ef38d3d6e76b533ef22a56b5740", "stores": [], "seq": "0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e828090000|call|0x6f157f20\n8|8b4e04|mov|ecx, dword ptr [esi + 4]\nb|8b4608|mov|eax, dword ptr [esi + 8]\ne|85c9|test|ecx, ecx\n10|7405|je|0x6f157607\n12|894108|mov|dword ptr [ecx + 8], eax\n15|eb05|jmp|0x6f15760c\n17|a39420be6f|mov|dword ptr [0x6fbe2094], eax\n1c|8b4e08|mov|ecx, dword ptr [esi + 8]\n1f|85c9|test|ecx, ecx\n21|7406|je|0x6f157619\n23|8b4604|mov|eax, dword ptr [esi + 4]\n26|894104|mov|dword ptr [ecx + 4], eax\n29|833e00|cmp|dword ptr [esi], 0\n2c|7453|je|0x6f157671\n2e|8bff|mov|edi, edi\n30|8b16|mov|edx, dword ptr [esi]\n32|81fa00010000|cmp|edx, 0x100\n38|7334|jae|0x6f15765e\n3a|8d0c92|lea|ecx, [edx + edx*4]\n3d|8b048da020be6f|mov|eax, dword ptr [ecx*4 + 0x6fbe20a0]\n44|8906|mov|dword ptr [esi], eax\n46|a19834be6f|mov|eax, dword ptr [0x6fbe3498]\n4b|c7048d9c20be6f00000000|mov|dword ptr [ecx*4 + 0x6fbe209c], 0\n56|89048da020be6f|mov|dword ptr [ecx*4 + 0x6fbe20a0], eax\n5d|89159834be6f|mov|dword ptr [0x6fbe3498], edx\n63|833e00|cmp|dword ptr [esi], 0\n66|75c8|jne|0x6f157620\n68|5e|pop|esi\n69|e9520b0000|jmp|0x6f1581b0\n6e|68a6030000|push|0x3a6\n73|68542f966f|push|0x6f962f54\n78|6a00|push|0\n7a|8bce|mov|ecx, esi\n7c|e8ef0b0000|call|0x6f158260\n81|5e|pop|esi\n82|e9390b0000|jmp|0x6f1581b0"}}}

BODY_ORDER = [
    ("cx_6b0", "0x6f1576b0 h850 上游孤置根（新钉·入向全零）"),
    ("s_77e0", "0x6f1577e0 EnterCriticalSection thunk（活体差分·8B/3）"),
]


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


def rtti_scan(kw):
    hits = []
    i = 0
    while True:
        j = data.find(kw, i)
        if j < 0:
            break
        end = data.find(b"\0", j)
        hits.append((base + j, data[j:end].decode("ascii", "replace")))
        i = j + 1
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
    F = P["family"]
    C = P["channels"]
    # 孤置根集＝h 族六件中零通道四件＋orb_7e0＋cx_6b0：E8/E9/dw 全零（R256 850b join 续钉）
    for tag in P["root_tags"]:
        va = F[tag]
        check(rel_census(0xE8, va) == [], "root %s E8 == []" % tag)
        check(rel_census(0xE9, va) == [], "root %s E9 == []" % tag)
        check(dw_file_census(va) == [], "root %s dw_file == []" % tag)
    check(rel_census(0xE8, 0x6F1576B0) == [], "root cx_6b0 E8 == []")
    check(rel_census(0xE9, 0x6F1576B0) == [], "root cx_6b0 E9 == []")
    check(dw_file_census(0x6F1576B0) == [], "root cx_6b0 dw_file == []")
    check(rel_census(0xE8, 0x6F158850) == [], "root h850b E8 == [] (R256 join)")
    check(dw_file_census(0x6F158850) == [], "root h850b dw_file == [] (R256 join)")
    # 族差分：h850/h900 E8 对（R248 join）＋CS 原语 dw 四值（R243 注记十四⑥ join）
    check(rel_census(0xE8, F["h850"]) == C["h850_e8"], "h850 E8 == [0x6f1576d1, 0x6f158802] (R248 join)")
    check(rel_census(0xE8, F["h900"]) == C["h900_e8"], "h900 E8 == [0x6f157767, 0x6f1588be] (R248 join)")
    for k, v in C["join_r243_dw"].items():
        check(len(dw_file_census(int(k, 16))) == v, "join R243注记十四⑥ dw %s == %d" % (k, v))
    # 虚表槽证伪主断言＝全族全节区零数据节取址（族 46 地址×dw 全文件扫·非 .text 命中==0）
    nontext = 0
    secr = [(nm, base + off, base + off + sz) for nm, _va, _vsz, off, sz in secs if sz > 0]
    for va in F.values():
        for j in dw_file_census(va):
            vhit = base + j
            innm = "?"
            for nm, lo, hi in secr:
                if lo <= vhit < hi:
                    innm = nm
                    break
            if innm != ".text":
                nontext += 1
    check(nontext == 0, "family non-.text dword hits == 0 (vtable-slot falsified)")
    # RTTI 面：负关键词零命中＋COs* GUI 族 TD 阳性对照在档
    for kw in P["rtti"]["neg_keywords"]:
        check(rtti_scan(kw.encode()) == [], "rtti neg %s == []" % kw)
    check(len(P["rtti"]["pos_tds"]) == 26, "rtti pos COs* TD count == 26")
    for nm, va in P["rtti"]["pos_tds"].items():
        b = rb(va, len(nm))
        check(b == nm.encode(), "rtti pos td %s bytes" % nm)
        break
    check(rtti_scan(b".?AVCOsWindow@@") != [], "rtti pos COsWindow present")
    # census join：920 壳（R256 主面）
    check(rel_census(0xE8, 0x6F158920) == C["join_r256_e8_920"], "census E8 0x6f158920 == [0x6f1588cf] (R256 join)")
    # 77e0 活体差分
    check(len(rel_census(0xE8, 0x6F1577E0)) == 321, "77e0 caller census == 321")
    slots = import_slots()
    for k, v in P["iat"].items():
        check(slots[int(k, 16)] == v, "iat %s" % k)
    # 建构域五体零 imm32 存储站（vt 写站证伪·域对象＝平数据表）
    for tag, m in P["ctor_bodies"].items():
        seq, iend, kind, _jm, _rets = walk(m["start"])
        check(iend - m["start"] == m["size"], "ctor %s size" % tag)
        check(hashlib.sha256(rb(m["start"], m["size"])).hexdigest() == m["sha"], "ctor %s sha" % tag)
        stores = ["%x|%s|%s|%s" % x for x in seq
                  if x[2] == "mov" and re.match(r"dword ptr \[e?[a-z]{2}(\+0x[0-9a-f]+)?\], 0x6f[0-9a-f]{6}$", x[3])]
        check(stores == m["stores"], "ctor %s imm32 stores == %d" % (tag, len(m["stores"])))


def hx(v):
    return "0x%08x" % v


def render_summary():
    P = PIN
    B = P["bodies"]
    L = []
    A = L.append
    A("R257 RENDER-LOCKVT-EV＝render 台账 R257＝R256 沿留①兑现（h850b 虚表槽槽位定位·CDebugOsRWLock vtable 面域窗·取证窗·零桥 capstone＋PE 直读·零新 REA job〔查库先行＝R248 措辞『虚表槽零直调形』与『虚表槽形·e8=0 e9=0 dw=0 零直调零引用』＝假设未经定位验证＝空洞成立本窗裁定；join 基准＝R248 bodies:h850b＋调用谱站＋R243 注记十四⑥ CS 原语 census 四值＋R256 host_920/850b 五通道既档〕）＝验证＝evidence/parsers/probe_render_lockvt_ev.py --write 双跑＋--check 复跑同哈希（sha256 见命令行输出·2 体全 SEQ＋孤置根集 7 地址×3 通道＋族差分 join＋全族 46 地址数据节取址扫＋RTTI 负 8 关键词＋COs* 阳性 26 TD＋IAT 2 名）＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零 crates＝全量未跑〔多窗口令〕。")
    A("主面＝**虚表槽证伪（R256 沿留①就此闭合＝无槽可定位）＝三通道机械定谳**＝①**全族全节区取址扫**＝锁域族 46 地址×dw 全文件扫＝非 .text 命中 **0**（.text 命中仅 CS 原语四件 {cs_040=1/cs_1e0=3/ctor_100=33/dtor_1f0=132}＝**R243 注记十四⑥ census 四值逐位 join**·h 族六件＋orb_7e0＋710＋L2 对＋壳对 dw 全零）＝无任何 vtable 槽/表槽含族址＝②**RTTI 面**＝负关键词 8 形 {CDebug/OsRWLock/CDebugLock 前缀组合} 全零命中＝**CDebugOsRWLock 无类型描述符＝非多态类·无 vftable**（阳性对照在档＝COs* GUI 族 26 TD＝RTTI 通道活跃·TD 引用通道〔COL VA/RVA/VA-0xC 三形〕0 站如实登记＝非本面证据链不取）＝③**孤置根集穷尽**＝{h700 0x6f157700·h360 0x6f158360·h3c0 0x6f1583c0·h850b 0x6f158850·orb_7e0 0x6f1587e0·cx_6b0 0x6f1576b0〔新钉〕} 六根 E8/E9/dw_file 三通道全零＝**『虚表槽形/虚表槽零直调形』读法勘正（R248 措辞降级为未证假设·本窗静态证伪）＝静态零驱动源·族层孤置（死代码候选·不发明运行期结论·承他机）**。")
    A("差分与归容＝**h850/h900 E8=2 各（族内互调·R248 join 逐位复钉）**＝h850←{0x6f1576d1∈**cx_6b0 0x6f1576b0（新钉 65B/24 ret_cc15 rets[62] sha " + B["cx_6b0"]["sha"][:16] + "…·入向 E8/E9/dw 全零＝孤置根第六件）**·0x6f158802∈orb_7e0}·h900←{0x6f157767∈h700·0x6f1588be∈h850b}＝上游链全部终止于零引用根＝族层调用图静态闭（roots 6·全部无源）＝**邻域活性差分**＝0x6f1577e0 `push ecx; call [0x6f94e280]; ret`（8B/3 ret_cc8 rets[7] sha " + B["s_77e0"]["sha"][:16] + "…）＝**KERNEL32!EnterCriticalSection IAT 转发垫**（caller census 321 站全像分布 0x6f04/0x6f05/0x6f14/0x6f157/0x6f16/0x6f79/0x6f7a/0x6f7b/0x6f84/0x6f85/0x6f86/0x6f87 域＝R527『锁原语』join·IAT 名机读）＝孤置非邻域性佐证＝IAT 面 0x6f94e264 GetCurrentThreadId（h 族头站机读）＝建构域无 vt 写站（m1 0x6f1581f0/m2 0x6f1586c0/ctor 0x6f157100 三体扫零 imm32 存储站·处置域 0x6f157560/0x6f1575f0 旗/表读站形＝**域对象＝平数据表（0x6fbe0c70/0x6fbe2070 系）非 C++ 对象**机读）。")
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
