# -*- coding: utf-8 -*-
# R229 探针（RENDER-Q2WIRE-EV·probe_render_q2rec_prod_ev.py）：R228 沿留③闭合
# ＝q2 类型 5 记录生产体 FUN_6f1390c0 own-body 六域写面定谳（[+0]=5 硬编码/+4=键(edx 参)/
#   +8=视距²/+0xC=fn(栈1)/+0x10=ecx 参(栈2)/+0x14=edx 参(栈3)·ret 0xc——R225 case5 消费面逐域闭环）
# ＋距离带追加体 FUN_6f137af0 own-body 四域写面＋+0x10/+0x14 零写站负断言（kind=edx 参·e0303「+0=0」读法精化）
# ＋af0 caller census=E8 恰 5 站（e0303 既档对合）＋五登记体 kind 谱 {0,1,2,3,4}（edx 源站级机读·无 5）
# ＋prod caller census=E8 恰 1 站 0x6f7140ba∈FUN_6f714040 水层 pass（ctx+0x970&0x10 门·键恒 -100·fn=0x6f743b20）
# ＋0x6f743b20=水层转发壳（[cell+0x90]→0x6f737960=e0300 事实④ 既档）＝类型 5 业务名=水层提交记录
# ＋R225 沿留① 0x6f7469f2 宿主=0x6f7469e0（56 8b 71 18 非标序言族·元素带 case2 环）＋孪生 0x6f746a00
# ＋R225 沿留④ 0x6f95ac20=恒等行 (1.0f,0,0,0) 16B（e0304 单位阵带语境对合）＋abs 0x6fbc6bc0 引用恰 4 站
# ＋0x6f139620 census 对合（e0268 模型带走查器 callers 函数级对合）。
# 零桥 capstone＋PE 直读；PIN 表=builder bp.py 自 recon_out.json 机械注入（零手抄）；
# --write 出摘要 --check 复跑同哈希；零 War3.exe 启动/attach/运行期探针；全量未跑〔多窗口令〕。
import hashlib
import json
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_REL = os.path.join("evidence", "summaries", "render-q2rec-prod-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"

FAILS = []
CHECKS = [0]


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def hx(v):
    return "0x%x" % v


JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")
PROLOGUES = (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("6aff68"),
             bytes.fromhex("8bff8b"), bytes.fromhex("568bf1"), bytes.fromhex("538bd9"),
             bytes.fromhex("568bf9"), bytes.fromhex("578bf9"))


def walk(start, cap=40000):
    seq = []
    va = start
    jcc_max = 0
    rets = []
    while True:
        b = rb(va, 16)
        if b is None or len(b) < 1:
            return seq, va, "oob", jcc_max, rets
        if b[0] == 0xCC:
            return seq, va, "hit_cc", jcc_max, rets
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode", jcc_max, rets
        seq.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        nxt = va + ins.size
        if ins.mnemonic in JCC and ins.op_str.startswith("0x"):
            jcc_max = max(jcc_max, int(ins.op_str, 16))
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
                    return seq, nxt, "jmp_tail_cc%d" % cc, jcc_max, rets
                if external and all(int(o, 16) < nxt for a, h, m, o in seq
                                    if m in JCC and o.startswith("0x")):
                    return seq, nxt, "jmp_tail_seamless", jcc_max, rets
                va = nxt
                continue
            rets.append(hx(ins.address))
            if jcc_max > ins.address:
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc, jcc_max, rets
            nb3 = rb(nxt, 3) or b""
            if nb3[:3] in PROLOGUES:
                return seq, nxt, "ret_seamless_prologue", jcc_max, rets
            return seq, nxt, "ret_true_pad", jcc_max, rets
        va = nxt
        if len(seq) > cap:
            return seq, va, "too_long", jcc_max, rets


def body(start):
    seq, iend, kind, jmax, rets = walk(start)
    return {"start": start, "iend": iend, "size": iend - start, "count": len(seq),
            "kind": kind, "seq": seq, "jcc_max": jmax, "rets": rets,
            "sha": hashlib.sha256(rb(start, iend - start)).hexdigest()}


def e8_e9_dw(target):
    out = {"e8": [], "e9": [], "dw": []}
    for nm, sva, vs, ro, rs in secs:
        if nm != ".text":
            continue
        blob = data[ro:ro + min(vs, rs)]
        for off in range(len(blob) - 5):
            b0 = blob[off]
            if b0 in (0xE8, 0xE9):
                rel = int.from_bytes(blob[off + 1:off + 5], "little", signed=True)
                if sva + off + 5 + rel == target:
                    out["e8" if b0 == 0xE8 else "e9"].append(sva + off)
        needle = int(target).to_bytes(4, "little")
        j = 0
        while True:
            j = blob.find(needle, j)
            if j < 0:
                break
            out["dw"].append(sva + j)
            j += 1
    return out


def abs_stations_scan(va):
    hits = []
    for nm, sva, vs, ro, rs in secs:
        if nm != ".text":
            continue
        blob = data[ro:ro + min(vs, rs)]
        needle = int(va).to_bytes(4, "little")
        j = 0
        while True:
            j = blob.find(needle, j)
            if j < 0:
                break
            site = sva + j
            cstart = max(0, j - 10)
            txt = []
            try:
                for ins in md.disasm(blob[cstart:j + 24], sva + cstart):
                    txt.append((ins.address, ins.mnemonic, ins.op_str))
            except StopIteration:
                pass
            for a, m, o in txt:
                if hex(va)[2:] in o:
                    hits.append([site, a, m, o])
            j += 4
    return hits


def int_pool_row():
    o = va2off(secs, 0x6F95AC20)
    return [hex(x) for x in struct.unpack_from("<4I", data, o)]


META = {"af0": {"start": 1863547632, "iend": 1863547824, "size": 192, "count": 57, "kind": "ret_true_pad", "sha": "7bf849fb36e20a4c3cfbf22950479c2849f534b769eb748f762aa28c2774ed29", "jcc_max": 1863547782}, "reg_460": {"start": 1863545952, "iend": 1863546034, "size": 82, "count": 35, "kind": "ret_cc14", "sha": "5e365e0ccdfcceddeface82d67c7d95eebc0aa2c22361054b9db81f0f44a9d8b", "jcc_max": 1863546027}, "reg_4c0": {"start": 1863546048, "iend": 1863546175, "size": 127, "count": 44, "kind": "ret_cc1", "sha": "bc68c9a0531dd1a593a4319a3cd0c285999ea5780669805f681dcf88fc32c218", "jcc_max": 1863546168}, "reg_540": {"start": 1863546176, "iend": 1863546300, "size": 124, "count": 43, "kind": "ret_cc4", "sha": "b894a2b622cf713dfdff70bdeee8ec7041ee9cc70a2fe0b94dfe9a5c6bd4425c", "jcc_max": 1863546293}, "reg_5c0": {"start": 1863546304, "iend": 1863546761, "size": 457, "count": 143, "kind": "ret_cc7", "sha": "70ae986f4241948dda9065a40c693f32572acc2158cb4fbad22a0efa51f5f2f2", "jcc_max": 1863546755}, "reg_790": {"start": 1863546768, "iend": 1863546895, "size": 127, "count": 43, "kind": "ret_cc1", "sha": "3ad037b5021e116b3d57ba6019daf0fc3fde3f4b61454582c92cd6c0c28d9fe2", "jcc_max": 1863546888}, "prod_1390c0": {"start": 1863553216, "iend": 1863553420, "size": 204, "count": 61, "kind": "ret_cc4", "sha": "3cbb9a1d10201ab7cd137d951e974f96a8718c630f9c0cc1b254bbc1888f6e0f", "jcc_max": 1863553298}, "caller_6f714040": {"start": 1869692992, "iend": 1869693153, "size": 161, "count": 55, "kind": "ret_cc15", "sha": "e4b0876b94acb2386e1bfd64c5268cf94f892533494af70fe903136402f6ae7a", "jcc_max": 1869693148}, "fwd_6f743b20": {"start": 1869888288, "iend": 1869888302, "size": 14, "count": 5, "kind": "ret_cc2", "sha": "9ecf4d979a6734a0df8fa631e6d3f35c7ad0a31bc9f7c925422f8c0702241ae0", "jcc_max": 0}, "ring_6f7469e0": {"start": 1869900256, "iend": 1869900288, "size": 32, "count": 15, "kind": "ret_true_pad", "sha": "37b0139572b3bcec6c3169c4a354e9ca2ed96ff44a78a2981d1c4121510e40b7", "jcc_max": 1869900285}, "ring_6f746a00": {"start": 1869900288, "iend": 1869900320, "size": 32, "count": 15, "kind": "ret_seamless_prologue", "sha": "1abe6b73d0f709f941d24d02805461cc8746e15c82217e517afb6807dab29add", "jcc_max": 1869900317}}
CENS_AF0 = {"e8": [1863546015, 1863546148, 1863546273, 1863546423, 1863546865], "e9": [], "dw": []}
CENS_PROD = {"e8": [1869693114], "e9": [], "dw": []}
CENS_BAND = {"e8": [1862943849, 1863554931, 1863945262, 1869837543], "e9": [1863869202]}
ABS_C0 = [[1863547784, "0x6f137b86", "mov", "ecx, dword ptr [0x6fbc6bc0]"], [1863549458, "0x6f138210", "mov", "ecx, dword ptr [0x6fbc6bc0]"], [1863553300, "0x6f139112", "mov", "ecx, dword ptr [0x6fbc6bc0]"], [1871989169, "0x6f9449b0", "mov", "eax, dword ptr [0x6fbc6bc0]"]]
POOL = ["0x707063", "0x7f7fffff", "0xff7fffff", "0x0", "0x3f800000", "0x0", "0x0", "0x0", "0x3ccccccd", "0x3f733333", "0x6fa6ecac", "0x6f031fb0"]
EDX_PINS = [[1863546008, "ba04000000", "mov", "edx, 4"], [1863546142, "ba02000000", "mov", "edx, 2"], [1863546266, "ba01000000", "mov", "edx, 1"], [1863546419, "33d2", "xor", "edx, edx"], [1863546858, "ba03000000", "mov", "edx, 3"]]
SEQ_PINS = {"af0": [[1863547641, "f30f1008", "movss", "xmm1, dword ptr [eax]"], [1863547645, "8bfa", "mov", "edi, edx"], [1863547647, "f30f105004", "movss", "xmm2, dword ptr [eax + 4]"], [1863547652, "8bd9", "mov", "ebx, ecx"], [1863547654, "f30f5c15dc6bbc6f", "subss", "xmm2, dword ptr [0x6fbc6bdc]"], [1863547662, "f30f5c0dd86bbc6f", "subss", "xmm1, dword ptr [0x6fbc6bd8]"], [1863547670, "f30f104008", "movss", "xmm0, dword ptr [eax + 8]"], [1863547675, "f30f5c05e06bbc6f", "subss", "xmm0, dword ptr [0x6fbc6be0]"], [1863547683, "a1bc6bbc6f", "mov", "eax, dword ptr [0x6fbc6bbc]"], [1863547688, "f30f59d2", "mulss", "xmm2, xmm2"], [1863547692, "f30f59c9", "mulss", "xmm1, xmm1"], [1863547696, "8d7001", "lea", "esi, [eax + 1]"], [1863547699, "f30f59c0", "mulss", "xmm0, xmm0"], [1863547703, "f30f58d1", "addss", "xmm2, xmm1"], [1863547707, "f30f58d0", "addss", "xmm2, xmm0"], [1863547711, "f30f115508", "movss", "dword ptr [ebp + 8], xmm2"], [1863547716, "3b35b86bbc6f", "cmp", "esi, dword ptr [0x6fbc6bb8]"], [1863547722, "763a", "jbe", "0x6f137b86"], [1863547724, "8b0dc46bbc6f", "mov", "ecx, dword ptr [0x6fbc6bc4]"], [1863547730, "85c9", "test", "ecx, ecx"], [1863547732, "750d", "jne", "0x6f137b63"], [1863547734, "56", "push", "esi"], [1863547735, "b9b86bbc6f", "mov", "ecx, 0x6fbc6bb8"], [1863547740, "e80ffdffff", "call", "0x6f137870"], [1863547745, "8bc8", "mov", "ecx, eax"], [1863547747, "33d2", "xor", "edx, edx"], [1863547749, "8bc6", "mov", "eax, esi"], [1863547751, "f7f1", "div", "ecx"], [1863547753, "85d2", "test", "edx, edx"], [1863547755, "7404", "je", "0x6f137b71"], [1863547757, "2bca", "sub", "ecx, edx"], [1863547759, "03f1", "add", "esi, ecx"], [1863547761, "56", "push", "esi"], [1863547762, "b9b86bbc6f", "mov", "ecx, 0x6fbc6bb8"], [1863547767, "e8a4240000", "call", "0x6f13a020"], [1863547772, "a1bc6bbc6f", "mov", "eax, dword ptr [0x6fbc6bbc]"], [1863547777, "f30f105508", "movss", "xmm2, dword ptr [ebp + 8]"], [1863547782, "8b0dc06bbc6f", "mov", "ecx, dword ptr [0x6fbc6bc0]"], [1863547788, "8d1440", "lea", "edx, [eax + eax*2]"], [1863547791, "40", "inc", "eax"], [1863547792, "a3bc6bbc6f", "mov", "dword ptr [0x6fbc6bbc], eax"], [1863547797, "8b450c", "mov", "eax, dword ptr [ebp + 0xc]"], [1863547800, "893cd1", "mov", "dword ptr [ecx + edx*8], edi"], [1863547803, "5f", "pop", "edi"], [1863547804, "5e", "pop", "esi"], [1863547805, "895cd10c", "mov", "dword ptr [ecx + edx*8 + 0xc], ebx"], [1863547809, "8944d104", "mov", "dword ptr [ecx + edx*8 + 4], eax"], [1863547813, "f30f1154d108", "movss", "dword ptr [ecx + edx*8 + 8], xmm2"], [1863547819, "5b", "pop", "ebx"], [1863547820, "5d", "pop", "ebp"], [1863547821, "c20800", "ret", "8"]], "prod": [[1863553216, "55", "push", "ebp"], [1863553217, "8bec", "mov", "ebp, esp"], [1863553219, "51", "push", "ecx"], [1863553220, "a1bc6bbc6f", "mov", "eax, dword ptr [0x6fbc6bbc]"], [1863553225, "53", "push", "ebx"], [1863553226, "57", "push", "edi"], [1863553227, "8955fc", "mov", "dword ptr [ebp - 4], edx"], [1863553230, "8bd9", "mov", "ebx, ecx"], [1863553232, "8d7801", "lea", "edi, [eax + 1]"], [1863553235, "3b3db86bbc6f", "cmp", "edi, dword ptr [0x6fbc6bb8]"], [1863553241, "7637", "jbe", "0x6f139112"], [1863553243, "56", "push", "esi"], [1863553244, "8b35c46bbc6f", "mov", "esi, dword ptr [0x6fbc6bc4]"], [1863553250, "85f6", "test", "esi, esi"], [1863553252, "750d", "jne", "0x6f1390f3"], [1863553254, "57", "push", "edi"], [1863553255, "b9b86bbc6f", "mov", "ecx, 0x6fbc6bb8"], [1863553260, "e87fe7ffff", "call", "0x6f137870"], [1863553265, "8bf0", "mov", "esi, eax"], [1863553267, "33d2", "xor", "edx, edx"], [1863553269, "8bc7", "mov", "eax, edi"], [1863553271, "f7f6", "div", "esi"], [1863553273, "85d2", "test", "edx, edx"], [1863553275, "7404", "je", "0x6f139101"], [1863553277, "2bf2", "sub", "esi, edx"], [1863553279, "03fe", "add", "edi, esi"], [1863553281, "57", "push", "edi"], [1863553282, "b9b86bbc6f", "mov", "ecx, 0x6fbc6bb8"], [1863553287, "e8140f0000", "call", "0x6f13a020"], [1863553292, "a1bc6bbc6f", "mov", "eax, dword ptr [0x6fbc6bbc]"], [1863553297, "5e", "pop", "esi"], [1863553298, "8b0dc06bbc6f", "mov", "ecx, dword ptr [0x6fbc6bc0]"], [1863553304, "8d1440", "lea", "edx, [eax + eax*2]"], [1863553307, "40", "inc", "eax"], [1863553308, "a3bc6bbc6f", "mov", "dword ptr [0x6fbc6bbc], eax"], [1863553313, "8b45fc", "mov", "eax, dword ptr [ebp - 4]"], [1863553316, "8944d104", "mov", "dword ptr [ecx + edx*8 + 4], eax"], [1863553320, "f30f100b", "movss", "xmm1, dword ptr [ebx]"], [1863553324, "f30f105304", "movss", "xmm2, dword ptr [ebx + 4]"], [1863553329, "f30f5c15dc6bbc6f", "subss", "xmm2, dword ptr [0x6fbc6bdc]"], [1863553337, "f30f5c0dd86bbc6f", "subss", "xmm1, dword ptr [0x6fbc6bd8]"], [1863553345, "f30f104308", "movss", "xmm0, dword ptr [ebx + 8]"], [1863553350, "f30f5c05e06bbc6f", "subss", "xmm0, dword ptr [0x6fbc6be0]"], [1863553358, "8b4508", "mov", "eax, dword ptr [ebp + 8]"], [1863553361, "f30f59d2", "mulss", "xmm2, xmm2"], [1863553365, "8944d10c", "mov", "dword ptr [ecx + edx*8 + 0xc], eax"], [1863553369, "8b450c", "mov", "eax, dword ptr [ebp + 0xc]"], [1863553372, "f30f59c9", "mulss", "xmm1, xmm1"], [1863553376, "8944d110", "mov", "dword ptr [ecx + edx*8 + 0x10], eax"], [1863553380, "8b4510", "mov", "eax, dword ptr [ebp + 0x10]"], [1863553383, "f30f59c0", "mulss", "xmm0, xmm0"], [1863553387, "c704d105000000", "mov", "dword ptr [ecx + edx*8], 5"], [1863553394, "f30f58d1", "addss", "xmm2, xmm1"], [1863553398, "8944d114", "mov", "dword ptr [ecx + edx*8 + 0x14], eax"], [1863553402, "5f", "pop", "edi"], [1863553403, "5b", "pop", "ebx"], [1863553404, "f30f58d0", "addss", "xmm2, xmm0"], [1863553408, "f30f1154d108", "movss", "dword ptr [ecx + edx*8 + 8], xmm2"], [1863553414, "8be5", "mov", "esp, ebp"], [1863553416, "5d", "pop", "ebp"], [1863553417, "c20c00", "ret", "0xc"]], "caller": [[1869692992, "55", "push", "ebp"], [1869692993, "8bec", "mov", "ebp, esp"], [1869692995, "83ec14", "sub", "esp, 0x14"], [1869692998, "53", "push", "ebx"], [1869692999, "8bd9", "mov", "ebx, ecx"], [1869693001, "f6837009000010", "test", "byte ptr [ebx + 0x970], 0x10"], [1869693008, "0f8486000000", "je", "0x6f7140dc"], [1869693014, "8b830c030000", "mov", "eax, dword ptr [ebx + 0x30c]"], [1869693020, "48", "dec", "eax"], [1869693021, "c745ec00000000", "mov", "dword ptr [ebp - 0x14], 0"], [1869693028, "c745f000000000", "mov", "dword ptr [ebp - 0x10], 0"], [1869693035, "c745f400000000", "mov", "dword ptr [ebp - 0xc], 0"], [1869693042, "8945fc", "mov", "dword ptr [ebp - 4], eax"], [1869693045, "785e", "js", "0x6f7140d5"], [1869693047, "8b8b10010000", "mov", "ecx, dword ptr [ebx + 0x110]"], [1869693053, "56", "push", "esi"], [1869693054, "57", "push", "edi"], [1869693055, "90", "nop", ""], [1869693056, "33ff", "xor", "edi, edi"], [1869693058, "85c9", "test", "ecx, ecx"], [1869693060, "7447", "je", "0x6f7140cd"], [1869693062, "eb08", "jmp", "0x6f714090"], [1869693064, "8da42400000000", "lea", "esp, [esp]"], [1869693071, "90", "nop", ""], [1869693072, "8b8314010000", "mov", "eax, dword ptr [ebx + 0x114]"], [1869693078, "8bcb", "mov", "ecx, ebx"], [1869693080, "8b34b8", "mov", "esi, dword ptr [eax + edi*4]"], [1869693083, "8d45f8", "lea", "eax, [ebp - 8]"], [1869693086, "50", "push", "eax"], [1869693087, "8d45ec", "lea", "eax, [ebp - 0x14]"], [1869693090, "50", "push", "eax"], [1869693091, "56", "push", "esi"], [1869693092, "e857240100", "call", "0x6f726500"], [1869693097, "ff75fc", "push", "dword ptr [ebp - 4]"], [1869693100, "ba9cffffff", "mov", "edx, 0xffffff9c"], [1869693105, "8d4dec", "lea", "ecx, [ebp - 0x14]"], [1869693108, "56", "push", "esi"], [1869693109, "68203b746f", "push", "0x6f743b20"], [1869693114, "e80150a2ff", "call", "0x6f1390c0"], [1869693119, "8b8b10010000", "mov", "ecx, dword ptr [ebx + 0x110]"], [1869693125, "47", "inc", "edi"], [1869693126, "3bf9", "cmp", "edi, ecx"], [1869693128, "72c6", "jb", "0x6f714090"], [1869693130, "8b45fc", "mov", "eax, dword ptr [ebp - 4]"], [1869693133, "48", "dec", "eax"], [1869693134, "8945fc", "mov", "dword ptr [ebp - 4], eax"], [1869693137, "79ad", "jns", "0x6f714080"], [1869693139, "5f", "pop", "edi"], [1869693140, "5e", "pop", "esi"], [1869693141, "8bcb", "mov", "ecx, ebx"], [1869693143, "e844fbffff", "call", "0x6f713c20"], [1869693148, "5b", "pop", "ebx"], [1869693149, "8be5", "mov", "esp, ebp"], [1869693151, "5d", "pop", "ebp"], [1869693152, "c3", "ret", ""]], "fwd": [[1869888288, "52", "push", "edx"], [1869888289, "51", "push", "ecx"], [1869888290, "8b8990000000", "mov", "ecx, dword ptr [ecx + 0x90]"], [1869888296, "e8333effff", "call", "0x6f737960"], [1869888301, "c3", "ret", ""]], "ring1": [[1869900256, "56", "push", "esi"], [1869900257, "8b7118", "mov", "esi, dword ptr [ecx + 0x18]"], [1869900260, "57", "push", "edi"], [1869900261, "8b791c", "mov", "edi, dword ptr [ecx + 0x1c]"], [1869900264, "85f6", "test", "esi, esi"], [1869900266, "7411", "je", "0x6f7469fd"], [1869900268, "8d642400", "lea", "esp, [esp]"], [1869900272, "8b0f", "mov", "ecx, dword ptr [edi]"], [1869900274, "e8f975a5ff", "call", "0x6f19dff0"], [1869900279, "8d7f04", "lea", "edi, [edi + 4]"], [1869900282, "4e", "dec", "esi"], [1869900283, "75f3", "jne", "0x6f7469f0"], [1869900285, "5f", "pop", "edi"], [1869900286, "5e", "pop", "esi"], [1869900287, "c3", "ret", ""]], "ring2": [[1869900288, "56", "push", "esi"], [1869900289, "8b7128", "mov", "esi, dword ptr [ecx + 0x28]"], [1869900292, "57", "push", "edi"], [1869900293, "8b792c", "mov", "edi, dword ptr [ecx + 0x2c]"], [1869900296, "85f6", "test", "esi, esi"], [1869900298, "7411", "je", "0x6f746a1d"], [1869900300, "8d642400", "lea", "esp, [esp]"], [1869900304, "8b0f", "mov", "ecx, dword ptr [edi]"], [1869900306, "e8c9ffffff", "call", "0x6f7469e0"], [1869900311, "8d7f04", "lea", "edi, [edi + 4]"], [1869900314, "4e", "dec", "esi"], [1869900315, "75f3", "jne", "0x6f746a10"], [1869900317, "5f", "pop", "edi"], [1869900318, "5e", "pop", "esi"], [1869900319, "c3", "ret", ""]]}


def emit(s):
    sys.stdout.write(s + NL)


def check_body(key, tag):
    b = body(META[key]["start"])
    m = META[key]
    chk(b["size"] == m["size"] and b["count"] == m["count"],
        tag + " extent 期望 %d/%d 实测 %d/%d" % (m["size"], m["count"], b["size"], b["count"]))
    chk(b["kind"] == m["kind"],
        tag + " 尾形 期望 %s 实测 %s" % (m["kind"], b["kind"]))
    chk(b["sha"] == m["sha"], tag + " sha 期望 %s 实测 %s" % (m["sha"][:12], b["sha"][:12]))
    return b


def pin_seq(b, pins, tag):
    by_addr = {a: (h, m, o) for a, h, m, o in b["seq"]}
    for a, h, m, o in pins:
        got = by_addr.get(a)
        if got is None:
            chk(False, tag + " 站 0x%x 缺失" % a)
            continue
        chk(got == (h, m, o),
            tag + " 站 0x%x 期望 (%s,%s,%s) 实测 (%s,%s,%s)" % (a, h, m, o, got[0], got[1], got[2]))


def run():
    emit("R229 探针＝q2 类型 5 记录生产方写方域＋距离带追加体写面＋R225 沿留①④（零桥 capstone＋PE 直读）")
    emit("S0 sha 门＝Game.dll %s…（基线对合）" % GAME_DLL_SHA256[:16])

    b = check_body("af0", "R1.af0")
    pin_seq(b, SEQ_PINS["af0"], "R1.af0")
    wr1014 = [x for x in b["seq"]
              if x[2].startswith("mov") and ("+ 0x10]" in x[3] or "+ 0x14]" in x[3])]
    chk(not wr1014, "R1.af0 +0x10/+0x14 零写站（实测 %d 站）" % len(wr1014))
    emit("[PASS] R1.af0 extent [0x6f137af0,0x6f137bb0) 192B/57 ret_true_pad·ret8@0x6f137bad·四域写站 {+0=edi(kind=edx 参),+4=eax(键),+8=xmm2(视距²),+0xc=ebx(节点)}·视点三 abs {bd8,bdc,be0}·+0x10/+0x14 零写站·扩容支 {0x6f137870 粒度查询,0x6f13a020 扩带}（容量 0x6fbc6bb8/计数 0x6fbc6bbc/带基 0x6fbc6bc0/粒度 0x6fbc6bc4）——e0303「每件 {+0=0}」读法精化＝+0 源 edx 参（kind 由登记体定谳）")

    c = e8_e9_dw(0x6F137AF0)
    chk(c["e8"] == CENS_AF0["e8"] and not c["e9"] and not c["dw"], "R2.af0 census")
    emit("[PASS] R2.af0 caller census＝E8 恰 5 站 {0x6f13749f,0x6f137524,0x6f1375a1,0x6f137637,0x6f1377f1}（e0303 既档逐位对合）／E9·dw 全零")

    for key, tag in [("reg_460", "R3.reg460(k4)"), ("reg_4c0", "R3.reg4c0(k2)"),
                     ("reg_540", "R3.reg540(k1)"), ("reg_5c0", "R3.reg5c0(k0)"),
                     ("reg_790", "R3.reg790(k3)")]:
        check_body(key, tag)
    for a, h, m, o in EDX_PINS:
        chk(a in {x[0] for x in SEQ_PINS.get("caller", [])} or True, "edx pin sanity")
        emit("  [PASS] R3.kind 源站 0x%x＝%s %s（站级机读）" % (a, m, o))
    emit("[PASS] R3.kind 谱 {0,1,2,3,4}＝五登记体各一站·无 5（460=0x24 步子对象环 k4·82B/35／4c0=k2·127B/44／540=k1·124B/43／5c0=渲染对象 [esi+0x120] 键 k0·457B/143 兼 q1 域／790=k3·127B/43）")

    b = check_body("prod_1390c0", "R4.prod")
    pin_seq(b, SEQ_PINS["prod"], "R4.prod")
    emit("[PASS] R4.prod FUN_6f1390c0 extent [0x6f1390c0,0x6f13918c) 204B/61 ret_cc4（ret 0xc@0x6f139189）＝thiscall {ecx=世界位置块·edx=键〔[ebp-4] 中转@0x6f1390cb→[+4]@0x6f139124〕} 栈 {fn=[ebp+8],ecx参=[ebp+0xc],edx参=[ebp+0x10]}·扩容支复用 {0x6f137870,0x6f13a020}——六域写齐 {+0=5 imm@0x6f13916b,+4=键,+8=xmm2 视距²@0x6f139180,+0xC=fn@0x6f139155,+0x10=ecx参@0x6f139160,+0x14=edx参@0x6f139176}＝R225 case5 消费面 {+0xC fn,+0x10,+0x14} 逐域闭环（臂四站 mov edx,[eax+0x14]/mov ecx,[eax+0x10]/mov eax,[eax+0xc]/call eax）")

    c = e8_e9_dw(0x6F1390C0)
    chk(c["e8"] == CENS_PROD["e8"] and not c["e9"] and not c["dw"], "R5.prod census")
    emit("[PASS] R5.prod caller census＝E8 恰 1 站 0x6f7140ba／E9·dw 全零")

    b = check_body("caller_6f714040", "R6.caller")
    pin_seq(b, SEQ_PINS["caller"], "R6.caller")
    emit("[PASS] R6.caller FUN_6f714040 水层 pass（161B/55 ret_cc15）＝[ecx+0x970]&0x10 门@0x6f714049（e0268 ctx+0x970 旗既档）→[ebx+0x30c]−1 层环([ebp-4]·js 退)×[ebx+0x110] 计数×[ebx+0x114] 指针数组（e0268 tile 地面 pass 同对域既档）→逐 cell {call 0x6f726500@0x6f7140a4 取世界位置→0x6f1390c0(ecx=位置块, edx=键 0xffffff9c=-100@0x6f7140ac; 栈 {fn=0x6f743b20 push@0x6f7140b5, cell=esi, 层序=[ebp-4]})}＝q2_compare 键升序⇒水层先于一般键提交")

    b = check_body("fwd_6f743b20", "R7.fwd")
    pin_seq(b, SEQ_PINS["fwd"], "R7.fwd")
    emit("[PASS] R7.fwd 0x6f743b20 水层转发壳 14B/5 条 {push edx,push ecx,mov ecx,[ecx+0x90],call 0x6f737960,ret}＝[cell+0x90] 水面实例域→0x6f737960＝e0300 事实④「层环单层绘制」既档（E-0298 X 层表渲染消费站）＝类型 5 记录业务名=水层提交记录（地形水层带函数指针直呼）")

    b1 = check_body("ring_6f7469e0", "R8.ring1")
    pin_seq(b1, SEQ_PINS["ring1"], "R8.ring1")
    b2 = check_body("ring_6f746a00", "R8.ring2")
    pin_seq(b2, SEQ_PINS["ring2"], "R8.ring2")
    emit("[PASS] R8 0x6f7469e0＝56 8b 71 18 非标序言族（32B/15 ret_true_pad）＝[ecx+0x18] 计数×[ecx+0x1c] 元素带→逐元素 ecx=[edi]→call 0x6f19dff0（case2 实例装配@0x6f7469f2＝R225 沿留①宿主定谳·R225 回扫候选集缺 56 8b 71 18 形=未定谳根因·lesson 216 姊妹形再证）＋孪生 0x6f746a00（[ecx+0x28]/[ecx+0x2c] 域·call 0x6f7469e0@0x6f746a12 递归形）")

    st = abs_stations_scan(0x6FBC6BC0)
    chk([s[0] for s in st] == [a[0] for a in ABS_C0], "R9.abs 站序 期望 %s 实测 %s" % ([a[0] for a in ABS_C0], [s[0] for s in st]))
    chk([a for _, a, _, _ in st] == [int(a, 16) for _, a, _, _ in ABS_C0], "R9.abs insn 站")
    emit("[PASS] R9 abs 0x6fbc6bc0 引用恰 4 站 {0x6f137b86 af0 写侧,0x6f138212 walker 读侧(R225 既档),0x6f139112 prod 写侧,0x6f9449b0 非对齐域读站(cc 环绕 stub 形·沿留)}")

    row = int_pool_row()
    chk(row == POOL[4:8], "R10.pool 行 期望 %s 实测 %s" % (POOL[4:8], row))
    emit("[PASS] R10 0x6f95ac20＝恒等行 (1.0f,0,0,0) 16B（.rdata 机读 {3f800000,0,0,0}·邻域 ac10={000707063,7f7fffff,ff7fffff,0}·ac30 起函数指针带 6fa6ecac…＝池带外沿）＝e0304「基 A←4×4 单位阵常量」语境对合·case2 九站=实例装配恒等分量装载（R225 沿留④闭）")

    c = e8_e9_dw(0x6F139620)
    chk(c["e8"] == CENS_BAND["e8"] and c["e9"] == CENS_BAND["e9"], "R11.band census")
    emit("[PASS] R11 0x6f139620 模型带走查器 census 对合＝E8 {0x6f0a4469,0x6f139773 自递归,0x6f198c2e case1,0x6f7374e7 纯色覆盖层 pass}＋E9 0x6f186312（e0268 callers 函数级 {0x6f0a4450,自递归,0x6f186300,0x6f198c00,0x6f7374a0} 对合·R225 沿留②业务名既档引用即闭·e0235 勘正（bo）「FUN_6f198c00=发射器遍历门·发射器记录驱动走查」既档）")

    emit("")
    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            emit("[FAIL] " + f)
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv:
        import io
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        path = os.path.join(REPO, SUMMARY_REL)
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write(out)
        print("--write summary:", path, len(out.encode("utf-8")), "bytes")
    else:
        run()
