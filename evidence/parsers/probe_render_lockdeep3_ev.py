# -*- coding: utf-8 -*-
# R253 探针（RENDER-LOCKDEEP3-EV·probe_render_lockdeep3_ev.py）：R252 沿留②③取证（Os 对象池读方域谱·续棒二末次）
# ＝查库先行＝②③读方主面既档（R244 q2lease：lock_enter_L2 0x6f158610／转发体 0x6f1584e0 [0x6fb684cc] 自旋重试计；
#   R245 q2lease2：槽位获取体 0x6f1579b0／慢路径修复体 0x6f158000 [0x6fbe0c30/38/40] inc/dec/xadd＋[0x6fbdcc30] xchg 等待槽；
#   R252：0x6f1580a0 惰建写方）＝本轮＝25 站升序域谱机读普查＋逐站宿主归容（最近 cc 墙＋span 宣称拒绝假墙）＋既档 join 复钉＋余量新宿主定谳
# ＝D② 新宿主 0x6f157cd0 128B/39＝**Os 同步对象池拆卸体**（CloseHandle [0x6f94e15c]×1024 清事件池＋清等待槽表＋容量三元组清零
#      ＋尾 call 0x6f174cf0）＝caller E8 恰 1 站 0x6f1581d2∈0x6f1581c0 计数弹出体（e0328『dec→0→FUN_6f157cd0』既档 join·
#      全 SEQ 本窗机读恒等）＝**池生命周期对称闭环 {计数 0→1→0x6f1580a0 惰建｜计数→0→0x6f1581c0→0x6f157cd0 拆卸}**
# ＝D①-联发现闭链＝0x6f174cf0 17B/6＝**[0x6fbe3a2c] 模块槽 FreeLibrary 门**（读模块槽→FreeLibrary [0x6f94e164]·
#      je 空槽门）＝与 0x6f174d10 LoadLibraryA 装载门成对＝R250 沿留④收窄二（拆装对全钉·运行期值承原样）
# ＝D③ 域谱汇总＝0x6fbdac30 2 站（写 0x6f1580a0·读/清 0x6f157cd0）／0x6fbdcc30 4 站／0x6fbe0c30 5 站／0x6fbe0c38 3 站／
#   0x6fbe0c40 4 站／0x6fb684cc 7 站＝25 站全归容（0x6f1584e0 两站走 R244 既档正向 containment join·线性归容器假墙未中如实登记）
#   ＝勘正候选注记：R244『0x6f158784 32B 小体』与线性体 0x6f158710 [0x6f158710,+148) span 重叠＝0x6f158784 或为 jcc 直跳进入入口
#   （线性吞并）＝归域窗裁定（本窗零代修）
# ＝零桥 capstone＋PE 直读；PIN=builder（.local lockdeep3-ev-r253/{recon4,4b,4c,gen_probe3}）自 Game.dll 机械读数注入零手抄；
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-lockdeep3-ev.txt")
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


PIN = {"bodies": {"td_cd0": {"start": 1863679184, "size": 128, "insns": 39, "kind": "ret_true_pad", "rets": [127], "sha": "1a525cef8309b24fea3ffefd1f76a6506cbb80847c67dda9b6d06f84eed81eaa", "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|83ec08|sub|esp, 8\n6|53|push|ebx\n7|56|push|esi\n8|b930ccbd6f|mov|ecx, 0x6fbdcc30\nd|c745f800000000|mov|dword ptr [ebp - 8], 0\n14|57|push|edi\n15|be30acbd6f|mov|esi, 0x6fbdac30\n1a|894dfc|mov|dword ptr [ebp - 4], ecx\n1d|8d4900|lea|ecx, [ecx]\n20|8bf9|mov|edi, ecx\n22|bb00040000|mov|ebx, 0x400\n27|ff36|push|dword ptr [esi]\n29|ff155ce1946f|call|dword ptr [0x6f94e15c]\n2f|c70600000000|mov|dword ptr [esi], 0\n35|8d7f04|lea|edi, [edi + 4]\n38|83c604|add|esi, 4\n3b|c747fc00000000|mov|dword ptr [edi - 4], 0\n42|4b|dec|ebx\n43|75e2|jne|0x6f157cf7\n45|8b45f8|mov|eax, dword ptr [ebp - 8]\n48|8b4dfc|mov|ecx, dword ptr [ebp - 4]\n4b|81c100200000|add|ecx, 0x2000\n51|894dfc|mov|dword ptr [ebp - 4], ecx\n54|8998300cbe6f|mov|dword ptr [eax + 0x6fbe0c30], ebx\n5a|8998380cbe6f|mov|dword ptr [eax + 0x6fbe0c38], ebx\n60|8998400cbe6f|mov|dword ptr [eax + 0x6fbe0c40], ebx\n66|83c004|add|eax, 4\n69|8945f8|mov|dword ptr [ebp - 8], eax\n6c|81f9300cbe6f|cmp|ecx, 0x6fbe0c30\n72|7cac|jl|0x6f157cf0\n74|e8a7cf0100|call|0x6f174cf0\n79|5f|pop|edi\n7a|5e|pop|esi\n7b|5b|pop|ebx\n7c|8be5|mov|esp, ebp\n7e|5d|pop|ebp\n7f|c3|ret|"}, "cnt_1c0": {"start": 1863680448, "size": 36, "insns": 8, "kind": "ret_cc12", "rets": [35], "sha": "8f852eaef19de438ee55b81e475c11d8a97f83b4629063caddb4eb32a1cc0a5f", "seq": "0|b908acbd6f|mov|ecx, 0x6fbdac08\n5|e8c6f5ffff|call|0x6f157790\na|ff0d28acbd6f|dec|dword ptr [0x6fbdac28]\n10|7505|jne|0x6f1581d7\n12|e8f9faffff|call|0x6f157cd0\n17|ff350cacbd6f|push|dword ptr [0x6fbdac0c]\n1d|ff1584e2946f|call|dword ptr [0x6f94e284]\n23|c3|ret|"}, "d_cf0": {"start": 1863798000, "size": 17, "insns": 6, "kind": "ret_cc15", "rets": [16], "sha": "ed5b089542f89b553c9f1e158736bdef2baaa78f2ec191304abbad64e8044933", "seq": "0|a12c3abe6f|mov|eax, dword ptr [0x6fbe3a2c]\n5|85c0|test|eax, eax\n7|7407|je|0x6f174d00\n9|50|push|eax\na|ff1564e1946f|call|dword ptr [0x6f94e164]\n10|c3|ret|"}}, "aux": {"j_79b0": {"start": 1863678384, "size": 103, "insns": 32, "kind": "ret_cc9", "rets": [102], "sha": "3aa3041c664ff3b6e9126ed12c2aea593348f8ed1856ba4b4f8085bde9a3cd37"}, "j_8000": {"start": 1863680000, "size": 157, "insns": 51, "kind": "ret_cc3", "rets": [154], "sha": "034cf44eb06864602771d0237dab30ee42bae9cc6fb5ee456be8a181509b810d"}, "j_4e0": {"start": 1863681248, "size": 185, "insns": 61, "kind": "ret_cc7", "rets": [184], "sha": "819b668d8812b7da0ea6abb804f903dce0b33639a56ad87bb4cd6f1c0ee6a629"}, "j_610": {"start": 1863681552, "size": 165, "insns": 52, "kind": "hit_cc", "rets": [83], "sha": "8478acee0fb2a12c0cb8a4e310dd9b493f12f0055fba149b4a3d1027d4df7cb3"}, "j_8710": {"start": 1863681808, "size": 148, "insns": 55, "kind": "ret_cc12", "rets": [87, 147], "sha": "d596d34ff6c02f8e461e208d5e67dfdaffea538e3b91a2b5abe1b79f27522ff9"}, "w_80a0": {"start": 1863680160, "size": 252, "insns": 73, "kind": "ret_cc4", "rets": [251], "sha": "8ad0e29749de5cbe631635ee08b17770b417f467a389a4c9488e82b031d49f91"}}, "census": {"0x6fbdac30": [1863679206, 1863680198], "0x6fbdcc30": [1863678427, 1863679193, 1863680086, 1863680189], "0x6fbe0c30": [1863678403, 1863679270, 1863679294, 1863680301, 1863680337], "0x6fbe0c38": [1863679276, 1863680056, 1863680312], "0x6fbe0c40": [1863678391, 1863679282, 1863680013, 1863680323], "0x6fb684cc": [1863678450, 1863680114, 1863680394, 1863681265, 1863681330, 1863681638, 1863681923]}, "assign": {"0x6f1579b7": {"target": 1874725952, "host": 1863678384}, "0x6f1579c3": {"target": 1874725936, "host": 1863678384}, "0x6f1579db": {"target": 1874709552, "host": 1863678384}, "0x6f1579f2": {"target": 1874232524, "host": 1863678384}, "0x6f157cd9": {"target": 1874709552, "host": 1863679184}, "0x6f157ce6": {"target": 1874701360, "host": 1863679184}, "0x6f157d26": {"target": 1874725936, "host": 1863679184}, "0x6f157d2c": {"target": 1874725944, "host": 1863679184}, "0x6f157d32": {"target": 1874725952, "host": 1863679184}, "0x6f157d3e": {"target": 1874725936, "host": 1863679184}, "0x6f15800d": {"target": 1874725952, "host": 1863680000}, "0x6f158038": {"target": 1874725944, "host": 1863680000}, "0x6f158056": {"target": 1874709552, "host": 1863680000}, "0x6f158072": {"target": 1874232524, "host": 1863680000}, "0x6f1580bd": {"target": 1874709552, "host": 1863680160}, "0x6f1580c6": {"target": 1874701360, "host": 1863680160}, "0x6f15812d": {"target": 1874725936, "host": 1863680160}, "0x6f158138": {"target": 1874725944, "host": 1863680160}, "0x6f158143": {"target": 1874725952, "host": 1863680160}, "0x6f158151": {"target": 1874725936, "host": 1863680160}, "0x6f15818a": {"target": 1874232524, "host": 1863680160}, "0x6f1584f1": {"target": 1874232524, "host": 1863681248}, "0x6f158532": {"target": 1874232524, "host": 1863681248}, "0x6f158666": {"target": 1874232524, "host": 1863681552}, "0x6f158783": {"target": 1874232524, "host": 1863681808}}, "iat": {"0x6f94e15c": "KERNEL32.dll!CloseHandle", "0x6f94e164": "KERNEL32.dll!FreeLibrary", "0x6f94e284": "KERNEL32.dll!LeaveCriticalSection"}, "needle": {"td_evt_base_off": 21, "td_wait_base_off": 8, "td_loop_cnt_off": 34, "td_close_station": 1863679225, "td_tri1_off": 84, "td_tri2_off": 90, "td_tri3_off": 96, "td_loop2_cmp_station": 1863679292, "td_cf0_station": 1863679300, "dcf0_mod_read_station": 1863798000, "dcf0_free_station": 1863798010, "dcf0_gate_je_off": 7, "cnt1c0_call_station": 1863680466, "cf0_caller_station": 1863679300, "j4e0_station_offs": [17, 80], "j79b0_station_offs": [7, 19, 43, 66], "j8000_station_offs": [13, 56, 86, 114], "j610_station_off": 86, "j8710_station_off": 115, "w80a0_station_offs": [29, 38, 141, 152, 163, 177, 234], "j4e0_size": 185, "j8710_shape_note": "R244 0x6f158784 32B overlap pending"}}

BODY_ORDER = [
    ("td_cd0", "0x6f157cd0 Os 同步对象池拆卸体"),
    ("cnt_1c0", "0x6f1581c0 计数弹出体（e0328 既档）"),
    ("d_cf0", "0x6f174cf0 [0x6fbe3a2c] FreeLibrary 门"),
]

AUX_ORDER = [
    ("j_79b0", "0x6f1579b0 槽位获取体（R245 join）"),
    ("j_8000", "0x6f158000 慢路径修复体（R245 join）"),
    ("j_4e0", "0x6f1584e0 转发体（R244 join·185B）"),
    ("j_610", "0x6f158610 lock_enter_L2（R244 join）"),
    ("j_8710", "0x6f158710 线性体（含 R244 0x6f158784 重叠注记）"),
    ("w_80a0", "0x6f1580a0 池惰建体（R252 join）"),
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
    for tag, _label in AUX_ORDER:
        m = P["aux"][tag]
        seq, iend, kind, _jm, rets = walk(m["start"])
        check(iend - m["start"] == m["size"], "%s size" % tag)
        check(len(seq) == m["insns"], "%s insns" % tag)
        check(kind == m["kind"], "%s kind" % tag)
        check(rets == m["rets"], "%s rets" % tag)
        check(hashlib.sha256(rb(m["start"], m["size"])).hexdigest() == m["sha"], "%s sha" % tag)
    C = P["census"]
    for t, sts in C.items():
        got = dw_text_census(int(t, 16))
        check(got == sts, "census %s stations %d" % (t, len(sts)))
    check(len(C["0x6fbdac30"]) == 2, "census evt pool 2 stations")
    check(len(C["0x6fbdcc30"]) == 4, "census wait table 4 stations")
    check(len(C["0x6fbe0c30"]) == 5, "census cap30 5 stations")
    check(len(C["0x6fbe0c38"]) == 3, "census cap38 3 stations")
    check(len(C["0x6fbe0c40"]) == 4, "census cap40 4 stations")
    check(len(C["0x6fb684cc"]) == 7, "census spin count 7 stations")
    A = P["assign"]
    check(A["0x6f1580c6"]["host"] == 0x6F1580A0, "assign evt writer station")
    check(A["0x6f157ce6"]["host"] == 0x6F157CD0, "assign evt teardown station")
    for st in ("0x6f1579b7", "0x6f1579c3", "0x6f1579db", "0x6f1579f2"):
        check(A[st]["host"] == 0x6F1579B0, "assign %s -> 0x6f1579b0 (R245 join)" % st)
    for st in ("0x6f15800d", "0x6f158038", "0x6f158056", "0x6f158072"):
        check(A[st]["host"] == 0x6F158000, "assign %s -> 0x6f158000 (R245 join)" % st)
    for st in ("0x6f1580bd", "0x6f1580c6", "0x6f15812d", "0x6f158138", "0x6f158143", "0x6f158151", "0x6f15818a"):
        check(A[st]["host"] == 0x6F1580A0, "assign %s -> 0x6f1580a0 (R252 join)" % st)
    check(A["0x6f158666"]["host"] == 0x6F158610, "assign 0x6f158666 -> lock_enter_L2 (R244 join)")
    check(A["0x6f1584f1"]["host"] == 0x6F1584E0 and A["0x6f158532"]["host"] == 0x6F1584E0,
          "assign 0x6f1584f1/0x6f158532 -> 0x6f1584e0 (R244 forward join)")
    check(A["0x6f158783"]["host"] == 0x6F158710, "assign 0x6f158783 -> 0x6f158710")
    for st in ("0x6f157cd9", "0x6f157d26", "0x6f157d2c", "0x6f157d32", "0x6f157d3e"):
        check(A[st]["host"] == 0x6F157CD0, "assign %s -> teardown body" % st)
    e8t = rel_census(0xE8, 0x6F157CD0)
    check(e8t == [P["needle"]["cnt1c0_call_station"]], "teardown caller E8 == 0x6f1581d2 (e0328 join)")
    e8c = rel_census(0xE8, 0x6F174CF0)
    check(e8c == [P["needle"]["cf0_caller_station"]], "cf0 caller E8 == 0x6f157d44")
    seq1 = fmt_seq(walk(0x6F1581C0)[0])
    check(seq1 == P["bodies"]["cnt_1c0"]["seq"], "cnt_1c0 seq rewalk")
    check(NL + "12|e8f9faffff|call|0x6f157cd0" + NL in NL + seq1 + NL, "cnt_1c0 teardown call at off 0x12")
    generic = {}
    for st, rec in A.items():
        if rec["host"] is None:
            continue
        generic.setdefault(rec["host"], []).append((int(st, 16), rec["target"]))
    TABLES = ("0x6fbdac30", "0x6fbdcc30", "0x6fbe0c30", "0x6fbe0c38", "0x6fbe0c40", "0x6fb684cc")
    for hs, pairs in generic.items():
        seqh, iend, _kind, _jm, _rets = walk(hs)
        offs = [x[0] for x in seqh] + [iend - hs]
        for stv, tgt in pairs:
            rel = stv - hs
            ok = False
            for i in range(len(seqh)):
                if offs[i] <= rel < offs[i + 1]:
                    ok = ("0x%x" % tgt) in seqh[i][3]
                    break
            check(ok, "span-contain %08x in host %08x refs target" % (stv, hs))
    N = P["needle"]
    seqt = fmt_seq(walk(0x6F157CD0)[0])
    check(seq_off(seqt, lambda h, m, o: m == "mov" and o.endswith("0x6fbdac30")) == N["td_evt_base_off"], "td evt base off")
    check(seq_off(seqt, lambda h, m, o: m == "mov" and o.endswith("0x6fbdcc30")) == N["td_wait_base_off"], "td wait base off")
    check(seq_off(seqt, lambda h, m, o: "0x400" in o and m == "mov") == N["td_loop_cnt_off"], "td loop 0x400 off")
    check(0x6F157CD0 + seq_off(seqt, lambda h, m, o: m == "call" and "0x6f94e15c" in o) == N["td_close_station"],
          "td CloseHandle station")
    check(seq_off(seqt, lambda h, m, o: m == "mov" and "0x6fbe0c30" in o) == N["td_tri1_off"], "td tri1 off")
    check(seq_off(seqt, lambda h, m, o: m == "mov" and "0x6fbe0c38" in o) == N["td_tri2_off"], "td tri2 off")
    check(seq_off(seqt, lambda h, m, o: m == "mov" and "0x6fbe0c40" in o) == N["td_tri3_off"], "td tri3 off")
    check(0x6F157CD0 + seq_off(seqt, lambda h, m, o: m == "cmp" and "0x6fbe0c30" in o) == N["td_loop2_cmp_station"],
          "td loop2 cmp station")
    check(0x6F157CD0 + seq_off(seqt, lambda h, m, o: m == "call" and o == hex(0x6F174CF0)) == N["td_cf0_station"],
          "td tail call cf0 station")
    seqf = fmt_seq(walk(0x6F174CF0)[0])
    check(0x6F174CF0 + seq_off(seqf, lambda h, m, o: m == "mov" and "0x6fbe3a2c" in o) == N["dcf0_mod_read_station"],
          "cf0 module slot read station")
    check(0x6F174CF0 + seq_off(seqf, lambda h, m, o: m == "call" and "0x6f94e164" in o) == N["dcf0_free_station"],
          "cf0 FreeLibrary station")
    slots = import_slots()
    for k, v in P["iat"].items():
        check(slots[int(k, 16)] == v, "iat %s" % k)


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
    A("R253 RENDER-LOCKDEEP3-EV＝render 台账 R253＝R252 沿留②③兑现（Os 对象池读方域谱机读普查·续棒二末次·取证窗·零桥 capstone＋PE 直读·零新 REA job〔查库先行＝②③读方主面既档：R244 q2lease lock_enter_L2 0x6f158610＋转发体 0x6f1584e0〔0x6fb684cc 自旋重试计〕·R245 q2lease2 槽位获取体 0x6f1579b0＋慢路径修复体 0x6f158000〔0x6fbe0c30/38/40 inc/dec/xadd＋0x6fbdcc30 xchg 等待槽 0=得〕·R252 0x6f1580a0 惰建写方＝本轮口径＝25 站域谱机读普查＋逐站归容＋既档 join 复钉＋余量新宿主定谳，非新发现语义〕）＝验证＝evidence/parsers/probe_render_lockdeep3_ev.py --write 双跑＋--check 复跑同哈希（sha256 见命令行输出·3 体全 SEQ＋aux 6 形＋census 6 目标＋归容全表＋站级 needle 22 组）＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零 crates＝全量未跑〔多窗口令〕。")
    A("D②＝**读方域谱 25 站全归容（R252 沿留②闭合·引用即闭主面＋普查复钉）**＝`0x6fbdac30` 事件句柄池 **2 站** {写方 0x6f1580bd∈0x6f1580a0（R252 惰建体）｜读/清方 0x6f157ce6∈**新宿主 0x6f157cd0**}｜`0x6fbdcc30` 等待槽表 **4 站** {0x6f1579db∈0x6f1579b0 槽位获取体（R245 join）·0x6f157cd9∈0x6f157cd0 新宿主·0x6f158056∈0x6f158000 慢路径修复体（R245 join）·0x6f1580bd∈0x6f1580a0 写方（R252 join）}｜`0x6fbe0c30` **5 站** {0x6f1579c3∈0x6f1579b0·0x6f157d26/0x6f157d3e∈0x6f157cd0·0x6f15812d/0x6f158151∈0x6f1580a0}｜`0x6fbe0c38` **3 站** {0x6f157d2c∈0x6f157cd0·0x6f158038∈0x6f158000·0x6f158138∈0x6f1580a0}｜`0x6fbe0c40` **4 站** {0x6f1579b7∈0x6f1579b0·0x6f157d32∈0x6f157cd0·0x6f15800d∈0x6f158000·0x6f158143∈0x6f1580a0}｜`0x6fb684cc` 自旋重试计 **7 站** {0x6f1579f2∈0x6f1579b0·0x6f158072∈0x6f158000·0x6f15818a∈0x6f1580a0 写方·0x6f1584f1/0x6f158532∈0x6f1584e0（R244 既档 185B·正向 containment join·线性归容器 imm 嵌 0xCC 假墙未中如实登记）·0x6f158666∈0x6f158610 lock_enter_L2（R244 join）·0x6f158783∈0x6f158710}＝**25/25 站归容（22 站归容器机读＋2 站 R244 正向 join＋span 宣称拒绝假墙候选）＝读方域谱就此收口（新宿主仅池拆卸体一件·余全 R244/R245/R252 既档 join 零漂移）**。")
    A("D②-新＝**池拆卸体 `0x6f157cd0` 128B/39 ret_true_pad rets[127] 全 SEQ**＝`mov ecx,0x6fbdcc30`（off " + hex(N["td_wait_base_off"]) + "）＋`mov esi,0x6fbdac30`（off " + hex(N["td_evt_base_off"]) + "）→循环 0x400 次（off " + hex(N["td_loop_cnt_off"]) + "）`push [esi]`→`CloseHandle [0x6f94e15c]` 站 " + hx(N["td_close_station"]) + "→[esi]=0／[edi-4]=0 双表清零（esi/edi +4 步进）→循环 2（0x2000 步进·cmp 站 " + hx(N["td_loop2_cmp_station"]) + "＝10 槽）`[eax+0x6fbe0c30/38/40]=ebx(=0)`（off " + hex(N["td_tri1_off"]) + "/" + hex(N["td_tri2_off"]) + "/" + hex(N["td_tri3_off"]) + "）＝三容量阵清零→尾 `call 0x6f174cf0` 站 " + hx(N["td_cf0_station"]) + "＝**caller E8 恰 1 站 0x6f1581d2 ∈ 0x6f1581c0 计数弹出体**（" + bd("cnt_1c0") + " 全 SEQ 本窗机读＝**e0328『dec→0→FUN_6f157cd0』既档逐位 join**·R241 m1 镜像形）＝**池生命周期对称闭环 {计数 0→1→0x6f1580a0 惰建（R252）｜计数→0→0x6f1581c0→0x6f157cd0 拆卸（本窗）}＝门 0x6f157790／LeaveCS 0x6fbdac0c 三件全局既档 join**。")
    A("D①-联发现闭链＝**`0x6f174cf0` 17B/6 ret_cc15 rets[16]＝[0x6fbe3a2c] 模块槽 FreeLibrary 门**＝`mov eax,[0x6fbe3a2c]` 站 " + hx(N["dcf0_mod_read_station"]) + "（R252 惰建门模块槽）→test/je 空槽门（off " + hex(N["dcf0_gate_je_off"]) + "）→`FreeLibrary [0x6f94e164]` 站 " + hx(N["dcf0_free_station"]) + "＝**与 0x6f174d10 LoadLibraryA(\"kernel32.dll\") 装载门成对**＝TryEnterCriticalSection 动态分发域 {装载 0x6f174d10｜分发垫 0x6f174d40｜卸载 0x6f174cf0} 三件全钉＝**R250 沿留④收窄二（拆装对全钉·运行期实际解析值承原样）**＝IAT 新钉 {0x6f94e15c CloseHandle·0x6f94e164 FreeLibrary}。")
    A("D③＝**域谱形态补钉与勘正候选**＝`0x6f158710` " + ax("j_8710") + "＝线性流体（双 ret rets[87,147]·off 0x73 引用 0x6fb684cc）＝**勘正候选注记：R244『0x6f158784 32B 小体』落线性 span [0x6f158710,+148) 内＝0x6f158784 或为 jcc 直跳进入入口（线性吞并形）＝归域窗裁定（本窗零代修·双事实并列登记）**｜0x6f1579b0/0x6f158000/0x6f1584e0/0x6f158610 四既档宿主 extent 本窗复钉零漂移（103B/157B/185B/165B 逐位 join）。")
    A("census 表（.text dw 站全机读）＝" + "；".join("%s:%d 站 %s" % (t, len(s), [hx(x) for x in s]) for t, s in sorted(P["census"].items())) + "。")
    A("IAT 名面＝" + "；".join("%s=%s" % (k, v) for k, v in sorted(P["iat"].items())) + "＝0x6f94e15c（拆卸 CloseHandle×1024）·0x6f94e164（FreeLibrary 模块槽门）·0x6f94e284（计数弹出 LeaveCS 尾）。")
    A("对账＝调度续棒令（本会话续棒二·末次·前身＝本会话 RENDER-LOCKDEEP2-EV R252 已落库 a4d19ba7e 收班·idle 非判死）＝开工 fetch HEAD==origin/main==a4d19ba7e＝台账末节现读第252轮＝取 R253＝「第253轮」台账零占用＝「取证注记二十七」零命中（全档最大二十六＝本窗世系 R252·AUDIO-JASSCLR 轮 96 未落库＝先落库保号）＝件名谱 lockdeep3 零占用＝沿留①（余件承原样）④⑤⑥（承原样/域窗）⑦（他机）不自取＝查库＝②③读方主面既档（R244/R245 摘要零漂移 join·本轮普查口径如实登记）＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝e0291.md 同档异列（AUDIO 声域节与本窗租约锁面节·BLOBFILE 显式 --base 落库前重 fetch）＝crates/ 零触碰＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零新 REA job。")
    A("沿留移交（R254 起·按需域窗）＝①0x6f158784 双入口裁定（勘正候选归域窗·R244 面零代修）②0x6f158710 体逐支读法（本窗 shape 带界）③0x6f1579b0/0x6f158000/0x6f1584e0/0x6f158610 四既档宿主 callee 谱余件（承原样）④'Engine %x' 真宿主 0x6f05f710 逐支（归 EvtSched 域窗·R251 承原样）⑤互斥名参域走查（承原样）⑥链头站谱余件/分派族低频宿主/NetProvider 宿主域（承原样）⑦运行期件（池生命周期运行期时序·[0x6fbe3a28]/[0x6fbe3a2c] 实际值·他机承原样）＝**R252 沿留②③就此闭合（25 站域谱收口＋池生命周期对称闭环＋拆装对全钉）＝本世系 R250 沿留④静态面全线收窄**·本刀落库即收班到限交棒〔续棒 2/2·落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R253 节「R252 沿留②③就此闭合」句核落库＝提交后收班。")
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
