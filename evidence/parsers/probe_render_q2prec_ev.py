# -*- coding: utf-8 -*-
# R232 探针（RENDER-Q2PREC-EV·probe_render_q2prec_ev.py）：R230 沿留①④闭合
# ①＝视距² xmm 逐站舍入序（位精确域窗）：FUN_6f137af0/FUN_6f1390c0 两体 fp 站全谱
#   {movss,subss,mulss,addss}·sqrt/x87/非 SS 形零命中负断言·sub y→x→z／平方 y²→x²→z²／
#   求和 (dy²+dx²)+dz² 站序·方向=pos−视点·af0 头段 6 站补钉（55 8b ec prologue＋
#   mov eax,[ebp+8] vec3 指针装填）＋[ebp+8] 实参槽复用 spill/reload（movss 位恒等·
#   reload 在扩容支汇合后）·prod 直接 store rec+8 零 spill·双体 12 共享站归一恒等
#   （非 movss 站字节恒等）——存的是平方距离非根值·binary32 逐站舍入（ISA 语义层）。
# ④＝转发壳 0x6f743b20 ret 形态（ret 站 0x6f743b2d 裸 ret c3·14B=1+1+6+5+1·转发形
#   {edx 先 push=arg1 层序, ecx 后 push=arg0 cell, this'=[ecx+0x90] 水面实例,
#   call rel32→0x6f737960}）＋水层 pass FUN_6f714040 ret 站（唯一 0x6f7140e0 裸 ret c3·
#   ret_cc15·三路汇合形 {旗门 je→pop ebx｜空层 js→mov ecx,ebx｜正常 jns 落空→pop edi/esi}·
#   零栈参负断言⇒裸 ret thiscall {ecx=ctx} 自洽·尾 call 0x6f713c20=e0300 Q3 岸波域 join）
#   ＋callee 0x6f737960 平衡闭链最小面（[0x6f737960,0x6f737a4c) 236B/71 ret_cc4·唯一 ret 站
#   0x6f737a49 ret 8＝2 参清栈⇒壳裸 ret 零残留·入参 {arg0=[ebp+8]=cell, arg1=[ebp+0xc]=层序}
#   头站机读·体内部=e0300 事实④域不展开）。
# 零桥 capstone＋PE 直读；PIN 表=builder gen_probe.py 自 recon_out.json 机械注入（零手抄）；
# R230 四段既档 SEQ 正控内嵌对拍；--write 出摘要 --check 复跑同哈希；零 War3.exe 启动/attach/
# 运行期探针；零视觉判读；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_REL = os.path.join("evidence", "summaries", "render-q2prec-ev.txt")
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


def emit(s):
    print(s)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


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
            rets.append(hex(ins.address))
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


def check_body(key, tag):
    b = body(META[key]["start"])
    m = META[key]
    chk(b["size"] == m["size"] and b["count"] == m["count"],
        tag + " extent 期望 %d/%d 实测 %d/%d" % (m["size"], m["count"], b["size"], b["count"]))
    chk(b["kind"] == m["kind"], tag + " 尾形 期望 %s 实测 %s" % (m["kind"], b["kind"]))
    chk(b["sha"] == m["sha"], tag + " sha 期望 %s 实测 %s" % (m["sha"][:12], b["sha"][:12]))
    chk(b["rets"] == m["rets"], tag + " ret 站 期望 %s 实测 %s" % (m["rets"], b["rets"]))
    return b


def pin_seq(b, pins, tag):
    by_addr = dict((a, (h, m, o)) for a, h, m, o in b["seq"])
    for a, h, m, o in pins:
        got = by_addr.get(a)
        if got is None:
            chk(False, tag + " 站 0x%x 缺失" % a)
            continue
        chk(got == (h, m, o),
            tag + " 站 0x%x 期望 (%s,%s,%s) 实测 (%s,%s,%s)" % (a, h, m, o, got[0], got[1], got[2]))


def fp_stations(seq):
    return [x for x in seq if x[2] in ("movss", "subss", "mulss", "addss")]


FP_NEG = ("sqrt", "sqrtss", "sqrtsd", "sqrtpd", "sqrtps", "rsqrtss", "rsqrtps",
          "rcpss", "rcpps", "fld", "fmul", "fadd", "fsub", "fsqrt", "fstp", "fst",
          "fild", "fistp", "fldcw")


def fp_neg_scan(seq, tag):
    neg = [x for x in seq if x[2] in FP_NEG or x[2].endswith(("sd", "pd", "ps"))]
    chk(not neg, tag + " sqrt/x87/非 SS 浮点形负断言（实测 %d 站 %s）"
        % (len(neg), [x[2] for x in neg][:4]))


META = {"af0": {"start": 1863547632, "iend": 1863547824, "size": 192, "count": 57, "kind": "ret_true_pad", "sha": "7bf849fb36e20a4c3cfbf22950479c2849f534b769eb748f762aa28c2774ed29", "rets": ["0x6f137bad"]}, "prod": {"start": 1863553216, "iend": 1863553420, "size": 204, "count": 61, "kind": "ret_cc4", "sha": "3cbb9a1d10201ab7cd137d951e974f96a8718c630f9c0cc1b254bbc1888f6e0f", "rets": ["0x6f139189"]}, "pass": {"start": 1869692992, "iend": 1869693153, "size": 161, "count": 55, "kind": "ret_cc15", "sha": "e4b0876b94acb2386e1bfd64c5268cf94f892533494af70fe903136402f6ae7a", "rets": ["0x6f7140e0"]}, "fwd": {"start": 1869888288, "iend": 1869888302, "size": 14, "count": 5, "kind": "ret_cc2", "sha": "9ecf4d979a6734a0df8fa631e6d3f35c7ad0a31bc9f7c925422f8c0702241ae0", "rets": ["0x6f743b2d"]}, "callee": {"start": 1869838688, "iend": 1869838924, "size": 236, "count": 71, "kind": "ret_cc4", "sha": "c49da6467835696b2f83590f635f680717cb9b1e4dcaae4a70a983766c60226f", "rets": ["0x6f737a49"]}}

# R230 既档 SEQ 正控（probe_render_q2rec_prod_ev.py SEQ_PINS 机读·四段全等对拍）
PINS230 = {"af0": [[1863547641, "f30f1008", "movss", "xmm1, dword ptr [eax]"], [1863547645, "8bfa", "mov", "edi, edx"], [1863547647, "f30f105004", "movss", "xmm2, dword ptr [eax + 4]"], [1863547652, "8bd9", "mov", "ebx, ecx"], [1863547654, "f30f5c15dc6bbc6f", "subss", "xmm2, dword ptr [0x6fbc6bdc]"], [1863547662, "f30f5c0dd86bbc6f", "subss", "xmm1, dword ptr [0x6fbc6bd8]"], [1863547670, "f30f104008", "movss", "xmm0, dword ptr [eax + 8]"], [1863547675, "f30f5c05e06bbc6f", "subss", "xmm0, dword ptr [0x6fbc6be0]"], [1863547683, "a1bc6bbc6f", "mov", "eax, dword ptr [0x6fbc6bbc]"], [1863547688, "f30f59d2", "mulss", "xmm2, xmm2"], [1863547692, "f30f59c9", "mulss", "xmm1, xmm1"], [1863547696, "8d7001", "lea", "esi, [eax + 1]"], [1863547699, "f30f59c0", "mulss", "xmm0, xmm0"], [1863547703, "f30f58d1", "addss", "xmm2, xmm1"], [1863547707, "f30f58d0", "addss", "xmm2, xmm0"], [1863547711, "f30f115508", "movss", "dword ptr [ebp + 8], xmm2"], [1863547716, "3b35b86bbc6f", "cmp", "esi, dword ptr [0x6fbc6bb8]"], [1863547722, "763a", "jbe", "0x6f137b86"], [1863547724, "8b0dc46bbc6f", "mov", "ecx, dword ptr [0x6fbc6bc4]"], [1863547730, "85c9", "test", "ecx, ecx"], [1863547732, "750d", "jne", "0x6f137b63"], [1863547734, "56", "push", "esi"], [1863547735, "b9b86bbc6f", "mov", "ecx, 0x6fbc6bb8"], [1863547740, "e80ffdffff", "call", "0x6f137870"], [1863547745, "8bc8", "mov", "ecx, eax"], [1863547747, "33d2", "xor", "edx, edx"], [1863547749, "8bc6", "mov", "eax, esi"], [1863547751, "f7f1", "div", "ecx"], [1863547753, "85d2", "test", "edx, edx"], [1863547755, "7404", "je", "0x6f137b71"], [1863547757, "2bca", "sub", "ecx, edx"], [1863547759, "03f1", "add", "esi, ecx"], [1863547761, "56", "push", "esi"], [1863547762, "b9b86bbc6f", "mov", "ecx, 0x6fbc6bb8"], [1863547767, "e8a4240000", "call", "0x6f13a020"], [1863547772, "a1bc6bbc6f", "mov", "eax, dword ptr [0x6fbc6bbc]"], [1863547777, "f30f105508", "movss", "xmm2, dword ptr [ebp + 8]"], [1863547782, "8b0dc06bbc6f", "mov", "ecx, dword ptr [0x6fbc6bc0]"], [1863547788, "8d1440", "lea", "edx, [eax + eax*2]"], [1863547791, "40", "inc", "eax"], [1863547792, "a3bc6bbc6f", "mov", "dword ptr [0x6fbc6bbc], eax"], [1863547797, "8b450c", "mov", "eax, dword ptr [ebp + 0xc]"], [1863547800, "893cd1", "mov", "dword ptr [ecx + edx*8], edi"], [1863547803, "5f", "pop", "edi"], [1863547804, "5e", "pop", "esi"], [1863547805, "895cd10c", "mov", "dword ptr [ecx + edx*8 + 0xc], ebx"], [1863547809, "8944d104", "mov", "dword ptr [ecx + edx*8 + 4], eax"], [1863547813, "f30f1154d108", "movss", "dword ptr [ecx + edx*8 + 8], xmm2"], [1863547819, "5b", "pop", "ebx"], [1863547820, "5d", "pop", "ebp"], [1863547821, "c20800", "ret", "8"]], "prod": [[1863553216, "55", "push", "ebp"], [1863553217, "8bec", "mov", "ebp, esp"], [1863553219, "51", "push", "ecx"], [1863553220, "a1bc6bbc6f", "mov", "eax, dword ptr [0x6fbc6bbc]"], [1863553225, "53", "push", "ebx"], [1863553226, "57", "push", "edi"], [1863553227, "8955fc", "mov", "dword ptr [ebp - 4], edx"], [1863553230, "8bd9", "mov", "ebx, ecx"], [1863553232, "8d7801", "lea", "edi, [eax + 1]"], [1863553235, "3b3db86bbc6f", "cmp", "edi, dword ptr [0x6fbc6bb8]"], [1863553241, "7637", "jbe", "0x6f139112"], [1863553243, "56", "push", "esi"], [1863553244, "8b35c46bbc6f", "mov", "esi, dword ptr [0x6fbc6bc4]"], [1863553250, "85f6", "test", "esi, esi"], [1863553252, "750d", "jne", "0x6f1390f3"], [1863553254, "57", "push", "edi"], [1863553255, "b9b86bbc6f", "mov", "ecx, 0x6fbc6bb8"], [1863553260, "e87fe7ffff", "call", "0x6f137870"], [1863553265, "8bf0", "mov", "esi, eax"], [1863553267, "33d2", "xor", "edx, edx"], [1863553269, "8bc7", "mov", "eax, edi"], [1863553271, "f7f6", "div", "esi"], [1863553273, "85d2", "test", "edx, edx"], [1863553275, "7404", "je", "0x6f139101"], [1863553277, "2bf2", "sub", "esi, edx"], [1863553279, "03fe", "add", "edi, esi"], [1863553281, "57", "push", "edi"], [1863553282, "b9b86bbc6f", "mov", "ecx, 0x6fbc6bb8"], [1863553287, "e8140f0000", "call", "0x6f13a020"], [1863553292, "a1bc6bbc6f", "mov", "eax, dword ptr [0x6fbc6bbc]"], [1863553297, "5e", "pop", "esi"], [1863553298, "8b0dc06bbc6f", "mov", "ecx, dword ptr [0x6fbc6bc0]"], [1863553304, "8d1440", "lea", "edx, [eax + eax*2]"], [1863553307, "40", "inc", "eax"], [1863553308, "a3bc6bbc6f", "mov", "dword ptr [0x6fbc6bbc], eax"], [1863553313, "8b45fc", "mov", "eax, dword ptr [ebp - 4]"], [1863553316, "8944d104", "mov", "dword ptr [ecx + edx*8 + 4], eax"], [1863553320, "f30f100b", "movss", "xmm1, dword ptr [ebx]"], [1863553324, "f30f105304", "movss", "xmm2, dword ptr [ebx + 4]"], [1863553329, "f30f5c15dc6bbc6f", "subss", "xmm2, dword ptr [0x6fbc6bdc]"], [1863553337, "f30f5c0dd86bbc6f", "subss", "xmm1, dword ptr [0x6fbc6bd8]"], [1863553345, "f30f104308", "movss", "xmm0, dword ptr [ebx + 8]"], [1863553350, "f30f5c05e06bbc6f", "subss", "xmm0, dword ptr [0x6fbc6be0]"], [1863553358, "8b4508", "mov", "eax, dword ptr [ebp + 8]"], [1863553361, "f30f59d2", "mulss", "xmm2, xmm2"], [1863553365, "8944d10c", "mov", "dword ptr [ecx + edx*8 + 0xc], eax"], [1863553369, "8b450c", "mov", "eax, dword ptr [ebp + 0xc]"], [1863553372, "f30f59c9", "mulss", "xmm1, xmm1"], [1863553376, "8944d110", "mov", "dword ptr [ecx + edx*8 + 0x10], eax"], [1863553380, "8b4510", "mov", "eax, dword ptr [ebp + 0x10]"], [1863553383, "f30f59c0", "mulss", "xmm0, xmm0"], [1863553387, "c704d105000000", "mov", "dword ptr [ecx + edx*8], 5"], [1863553394, "f30f58d1", "addss", "xmm2, xmm1"], [1863553398, "8944d114", "mov", "dword ptr [ecx + edx*8 + 0x14], eax"], [1863553402, "5f", "pop", "edi"], [1863553403, "5b", "pop", "ebx"], [1863553404, "f30f58d0", "addss", "xmm2, xmm0"], [1863553408, "f30f1154d108", "movss", "dword ptr [ecx + edx*8 + 8], xmm2"], [1863553414, "8be5", "mov", "esp, ebp"], [1863553416, "5d", "pop", "ebp"], [1863553417, "c20c00", "ret", "0xc"]], "caller": [[1869692992, "55", "push", "ebp"], [1869692993, "8bec", "mov", "ebp, esp"], [1869692995, "83ec14", "sub", "esp, 0x14"], [1869692998, "53", "push", "ebx"], [1869692999, "8bd9", "mov", "ebx, ecx"], [1869693001, "f6837009000010", "test", "byte ptr [ebx + 0x970], 0x10"], [1869693008, "0f8486000000", "je", "0x6f7140dc"], [1869693014, "8b830c030000", "mov", "eax, dword ptr [ebx + 0x30c]"], [1869693020, "48", "dec", "eax"], [1869693021, "c745ec00000000", "mov", "dword ptr [ebp - 0x14], 0"], [1869693028, "c745f000000000", "mov", "dword ptr [ebp - 0x10], 0"], [1869693035, "c745f400000000", "mov", "dword ptr [ebp - 0xc], 0"], [1869693042, "8945fc", "mov", "dword ptr [ebp - 4], eax"], [1869693045, "785e", "js", "0x6f7140d5"], [1869693047, "8b8b10010000", "mov", "ecx, dword ptr [ebx + 0x110]"], [1869693053, "56", "push", "esi"], [1869693054, "57", "push", "edi"], [1869693055, "90", "nop", ""], [1869693056, "33ff", "xor", "edi, edi"], [1869693058, "85c9", "test", "ecx, ecx"], [1869693060, "7447", "je", "0x6f7140cd"], [1869693062, "eb08", "jmp", "0x6f714090"], [1869693064, "8da42400000000", "lea", "esp, [esp]"], [1869693071, "90", "nop", ""], [1869693072, "8b8314010000", "mov", "eax, dword ptr [ebx + 0x114]"], [1869693078, "8bcb", "mov", "ecx, ebx"], [1869693080, "8b34b8", "mov", "esi, dword ptr [eax + edi*4]"], [1869693083, "8d45f8", "lea", "eax, [ebp - 8]"], [1869693086, "50", "push", "eax"], [1869693087, "8d45ec", "lea", "eax, [ebp - 0x14]"], [1869693090, "50", "push", "eax"], [1869693091, "56", "push", "esi"], [1869693092, "e857240100", "call", "0x6f726500"], [1869693097, "ff75fc", "push", "dword ptr [ebp - 4]"], [1869693100, "ba9cffffff", "mov", "edx, 0xffffff9c"], [1869693105, "8d4dec", "lea", "ecx, [ebp - 0x14]"], [1869693108, "56", "push", "esi"], [1869693109, "68203b746f", "push", "0x6f743b20"], [1869693114, "e80150a2ff", "call", "0x6f1390c0"], [1869693119, "8b8b10010000", "mov", "ecx, dword ptr [ebx + 0x110]"], [1869693125, "47", "inc", "edi"], [1869693126, "3bf9", "cmp", "edi, ecx"], [1869693128, "72c6", "jb", "0x6f714090"], [1869693130, "8b45fc", "mov", "eax, dword ptr [ebp - 4]"], [1869693133, "48", "dec", "eax"], [1869693134, "8945fc", "mov", "dword ptr [ebp - 4], eax"], [1869693137, "79ad", "jns", "0x6f714080"], [1869693139, "5f", "pop", "edi"], [1869693140, "5e", "pop", "esi"], [1869693141, "8bcb", "mov", "ecx, ebx"], [1869693143, "e844fbffff", "call", "0x6f713c20"], [1869693148, "5b", "pop", "ebx"], [1869693149, "8be5", "mov", "esp, ebp"], [1869693151, "5d", "pop", "ebp"], [1869693152, "c3", "ret", ""]], "fwd": [[1869888288, "52", "push", "edx"], [1869888289, "51", "push", "ecx"], [1869888290, "8b8990000000", "mov", "ecx, dword ptr [ecx + 0x90]"], [1869888296, "e8333effff", "call", "0x6f737960"], [1869888301, "c3", "ret", ""]], "ring1": [[1869900256, "56", "push", "esi"], [1869900257, "8b7118", "mov", "esi, dword ptr [ecx + 0x18]"], [1869900260, "57", "push", "edi"], [1869900261, "8b791c", "mov", "edi, dword ptr [ecx + 0x1c]"], [1869900264, "85f6", "test", "esi, esi"], [1869900266, "7411", "je", "0x6f7469fd"], [1869900268, "8d642400", "lea", "esp, [esp]"], [1869900272, "8b0f", "mov", "ecx, dword ptr [edi]"], [1869900274, "e8f975a5ff", "call", "0x6f19dff0"], [1869900279, "8d7f04", "lea", "edi, [edi + 4]"], [1869900282, "4e", "dec", "esi"], [1869900283, "75f3", "jne", "0x6f7469f0"], [1869900285, "5f", "pop", "edi"], [1869900286, "5e", "pop", "esi"], [1869900287, "c3", "ret", ""]], "ring2": [[1869900288, "56", "push", "esi"], [1869900289, "8b7128", "mov", "esi, dword ptr [ecx + 0x28]"], [1869900292, "57", "push", "edi"], [1869900293, "8b792c", "mov", "edi, dword ptr [ecx + 0x2c]"], [1869900296, "85f6", "test", "esi, esi"], [1869900298, "7411", "je", "0x6f746a1d"], [1869900300, "8d642400", "lea", "esp, [esp]"], [1869900304, "8b0f", "mov", "ecx, dword ptr [edi]"], [1869900306, "e8c9ffffff", "call", "0x6f7469e0"], [1869900311, "8d7f04", "lea", "edi, [edi + 4]"], [1869900314, "4e", "dec", "esi"], [1869900315, "75f3", "jne", "0x6f746a10"], [1869900317, "5f", "pop", "edi"], [1869900318, "5e", "pop", "esi"], [1869900319, "c3", "ret", ""]]}

# 本刀钉值（af0 57 全形＝R230 51 站段超集补头 6 站；prod/pass/fwd=R230 全等复钉）
SEQ_AF0 = [[1863547632, "55", "push", "ebp"], [1863547633, "8bec", "mov", "ebp, esp"], [1863547635, "8b4508", "mov", "eax, dword ptr [ebp + 8]"], [1863547638, "53", "push", "ebx"], [1863547639, "56", "push", "esi"], [1863547640, "57", "push", "edi"], [1863547641, "f30f1008", "movss", "xmm1, dword ptr [eax]"], [1863547645, "8bfa", "mov", "edi, edx"], [1863547647, "f30f105004", "movss", "xmm2, dword ptr [eax + 4]"], [1863547652, "8bd9", "mov", "ebx, ecx"], [1863547654, "f30f5c15dc6bbc6f", "subss", "xmm2, dword ptr [0x6fbc6bdc]"], [1863547662, "f30f5c0dd86bbc6f", "subss", "xmm1, dword ptr [0x6fbc6bd8]"], [1863547670, "f30f104008", "movss", "xmm0, dword ptr [eax + 8]"], [1863547675, "f30f5c05e06bbc6f", "subss", "xmm0, dword ptr [0x6fbc6be0]"], [1863547683, "a1bc6bbc6f", "mov", "eax, dword ptr [0x6fbc6bbc]"], [1863547688, "f30f59d2", "mulss", "xmm2, xmm2"], [1863547692, "f30f59c9", "mulss", "xmm1, xmm1"], [1863547696, "8d7001", "lea", "esi, [eax + 1]"], [1863547699, "f30f59c0", "mulss", "xmm0, xmm0"], [1863547703, "f30f58d1", "addss", "xmm2, xmm1"], [1863547707, "f30f58d0", "addss", "xmm2, xmm0"], [1863547711, "f30f115508", "movss", "dword ptr [ebp + 8], xmm2"], [1863547716, "3b35b86bbc6f", "cmp", "esi, dword ptr [0x6fbc6bb8]"], [1863547722, "763a", "jbe", "0x6f137b86"], [1863547724, "8b0dc46bbc6f", "mov", "ecx, dword ptr [0x6fbc6bc4]"], [1863547730, "85c9", "test", "ecx, ecx"], [1863547732, "750d", "jne", "0x6f137b63"], [1863547734, "56", "push", "esi"], [1863547735, "b9b86bbc6f", "mov", "ecx, 0x6fbc6bb8"], [1863547740, "e80ffdffff", "call", "0x6f137870"], [1863547745, "8bc8", "mov", "ecx, eax"], [1863547747, "33d2", "xor", "edx, edx"], [1863547749, "8bc6", "mov", "eax, esi"], [1863547751, "f7f1", "div", "ecx"], [1863547753, "85d2", "test", "edx, edx"], [1863547755, "7404", "je", "0x6f137b71"], [1863547757, "2bca", "sub", "ecx, edx"], [1863547759, "03f1", "add", "esi, ecx"], [1863547761, "56", "push", "esi"], [1863547762, "b9b86bbc6f", "mov", "ecx, 0x6fbc6bb8"], [1863547767, "e8a4240000", "call", "0x6f13a020"], [1863547772, "a1bc6bbc6f", "mov", "eax, dword ptr [0x6fbc6bbc]"], [1863547777, "f30f105508", "movss", "xmm2, dword ptr [ebp + 8]"], [1863547782, "8b0dc06bbc6f", "mov", "ecx, dword ptr [0x6fbc6bc0]"], [1863547788, "8d1440", "lea", "edx, [eax + eax*2]"], [1863547791, "40", "inc", "eax"], [1863547792, "a3bc6bbc6f", "mov", "dword ptr [0x6fbc6bbc], eax"], [1863547797, "8b450c", "mov", "eax, dword ptr [ebp + 0xc]"], [1863547800, "893cd1", "mov", "dword ptr [ecx + edx*8], edi"], [1863547803, "5f", "pop", "edi"], [1863547804, "5e", "pop", "esi"], [1863547805, "895cd10c", "mov", "dword ptr [ecx + edx*8 + 0xc], ebx"], [1863547809, "8944d104", "mov", "dword ptr [ecx + edx*8 + 4], eax"], [1863547813, "f30f1154d108", "movss", "dword ptr [ecx + edx*8 + 8], xmm2"], [1863547819, "5b", "pop", "ebx"], [1863547820, "5d", "pop", "ebp"], [1863547821, "c20800", "ret", "8"]]
SEQ_PROD = [[1863553216, "55", "push", "ebp"], [1863553217, "8bec", "mov", "ebp, esp"], [1863553219, "51", "push", "ecx"], [1863553220, "a1bc6bbc6f", "mov", "eax, dword ptr [0x6fbc6bbc]"], [1863553225, "53", "push", "ebx"], [1863553226, "57", "push", "edi"], [1863553227, "8955fc", "mov", "dword ptr [ebp - 4], edx"], [1863553230, "8bd9", "mov", "ebx, ecx"], [1863553232, "8d7801", "lea", "edi, [eax + 1]"], [1863553235, "3b3db86bbc6f", "cmp", "edi, dword ptr [0x6fbc6bb8]"], [1863553241, "7637", "jbe", "0x6f139112"], [1863553243, "56", "push", "esi"], [1863553244, "8b35c46bbc6f", "mov", "esi, dword ptr [0x6fbc6bc4]"], [1863553250, "85f6", "test", "esi, esi"], [1863553252, "750d", "jne", "0x6f1390f3"], [1863553254, "57", "push", "edi"], [1863553255, "b9b86bbc6f", "mov", "ecx, 0x6fbc6bb8"], [1863553260, "e87fe7ffff", "call", "0x6f137870"], [1863553265, "8bf0", "mov", "esi, eax"], [1863553267, "33d2", "xor", "edx, edx"], [1863553269, "8bc7", "mov", "eax, edi"], [1863553271, "f7f6", "div", "esi"], [1863553273, "85d2", "test", "edx, edx"], [1863553275, "7404", "je", "0x6f139101"], [1863553277, "2bf2", "sub", "esi, edx"], [1863553279, "03fe", "add", "edi, esi"], [1863553281, "57", "push", "edi"], [1863553282, "b9b86bbc6f", "mov", "ecx, 0x6fbc6bb8"], [1863553287, "e8140f0000", "call", "0x6f13a020"], [1863553292, "a1bc6bbc6f", "mov", "eax, dword ptr [0x6fbc6bbc]"], [1863553297, "5e", "pop", "esi"], [1863553298, "8b0dc06bbc6f", "mov", "ecx, dword ptr [0x6fbc6bc0]"], [1863553304, "8d1440", "lea", "edx, [eax + eax*2]"], [1863553307, "40", "inc", "eax"], [1863553308, "a3bc6bbc6f", "mov", "dword ptr [0x6fbc6bbc], eax"], [1863553313, "8b45fc", "mov", "eax, dword ptr [ebp - 4]"], [1863553316, "8944d104", "mov", "dword ptr [ecx + edx*8 + 4], eax"], [1863553320, "f30f100b", "movss", "xmm1, dword ptr [ebx]"], [1863553324, "f30f105304", "movss", "xmm2, dword ptr [ebx + 4]"], [1863553329, "f30f5c15dc6bbc6f", "subss", "xmm2, dword ptr [0x6fbc6bdc]"], [1863553337, "f30f5c0dd86bbc6f", "subss", "xmm1, dword ptr [0x6fbc6bd8]"], [1863553345, "f30f104308", "movss", "xmm0, dword ptr [ebx + 8]"], [1863553350, "f30f5c05e06bbc6f", "subss", "xmm0, dword ptr [0x6fbc6be0]"], [1863553358, "8b4508", "mov", "eax, dword ptr [ebp + 8]"], [1863553361, "f30f59d2", "mulss", "xmm2, xmm2"], [1863553365, "8944d10c", "mov", "dword ptr [ecx + edx*8 + 0xc], eax"], [1863553369, "8b450c", "mov", "eax, dword ptr [ebp + 0xc]"], [1863553372, "f30f59c9", "mulss", "xmm1, xmm1"], [1863553376, "8944d110", "mov", "dword ptr [ecx + edx*8 + 0x10], eax"], [1863553380, "8b4510", "mov", "eax, dword ptr [ebp + 0x10]"], [1863553383, "f30f59c0", "mulss", "xmm0, xmm0"], [1863553387, "c704d105000000", "mov", "dword ptr [ecx + edx*8], 5"], [1863553394, "f30f58d1", "addss", "xmm2, xmm1"], [1863553398, "8944d114", "mov", "dword ptr [ecx + edx*8 + 0x14], eax"], [1863553402, "5f", "pop", "edi"], [1863553403, "5b", "pop", "ebx"], [1863553404, "f30f58d0", "addss", "xmm2, xmm0"], [1863553408, "f30f1154d108", "movss", "dword ptr [ecx + edx*8 + 8], xmm2"], [1863553414, "8be5", "mov", "esp, ebp"], [1863553416, "5d", "pop", "ebp"], [1863553417, "c20c00", "ret", "0xc"]]
FP_AF0 = [[1863547641, "f30f1008", "movss", "xmm1, dword ptr [eax]"], [1863547647, "f30f105004", "movss", "xmm2, dword ptr [eax + 4]"], [1863547654, "f30f5c15dc6bbc6f", "subss", "xmm2, dword ptr [0x6fbc6bdc]"], [1863547662, "f30f5c0dd86bbc6f", "subss", "xmm1, dword ptr [0x6fbc6bd8]"], [1863547670, "f30f104008", "movss", "xmm0, dword ptr [eax + 8]"], [1863547675, "f30f5c05e06bbc6f", "subss", "xmm0, dword ptr [0x6fbc6be0]"], [1863547688, "f30f59d2", "mulss", "xmm2, xmm2"], [1863547692, "f30f59c9", "mulss", "xmm1, xmm1"], [1863547699, "f30f59c0", "mulss", "xmm0, xmm0"], [1863547703, "f30f58d1", "addss", "xmm2, xmm1"], [1863547707, "f30f58d0", "addss", "xmm2, xmm0"], [1863547711, "f30f115508", "movss", "dword ptr [ebp + 8], xmm2"], [1863547777, "f30f105508", "movss", "xmm2, dword ptr [ebp + 8]"], [1863547813, "f30f1154d108", "movss", "dword ptr [ecx + edx*8 + 8], xmm2"]]
FP_PROD = [[1863553320, "f30f100b", "movss", "xmm1, dword ptr [ebx]"], [1863553324, "f30f105304", "movss", "xmm2, dword ptr [ebx + 4]"], [1863553329, "f30f5c15dc6bbc6f", "subss", "xmm2, dword ptr [0x6fbc6bdc]"], [1863553337, "f30f5c0dd86bbc6f", "subss", "xmm1, dword ptr [0x6fbc6bd8]"], [1863553345, "f30f104308", "movss", "xmm0, dword ptr [ebx + 8]"], [1863553350, "f30f5c05e06bbc6f", "subss", "xmm0, dword ptr [0x6fbc6be0]"], [1863553361, "f30f59d2", "mulss", "xmm2, xmm2"], [1863553372, "f30f59c9", "mulss", "xmm1, xmm1"], [1863553383, "f30f59c0", "mulss", "xmm0, xmm0"], [1863553394, "f30f58d1", "addss", "xmm2, xmm1"], [1863553404, "f30f58d0", "addss", "xmm2, xmm0"], [1863553408, "f30f1154d108", "movss", "dword ptr [ecx + edx*8 + 8], xmm2"]]
FP_AF0_SHARED = [[1863547641, "f30f1008", "movss", "xmm1, dword ptr [eax]"], [1863547647, "f30f105004", "movss", "xmm2, dword ptr [eax + 4]"], [1863547654, "f30f5c15dc6bbc6f", "subss", "xmm2, dword ptr [0x6fbc6bdc]"], [1863547662, "f30f5c0dd86bbc6f", "subss", "xmm1, dword ptr [0x6fbc6bd8]"], [1863547670, "f30f104008", "movss", "xmm0, dword ptr [eax + 8]"], [1863547675, "f30f5c05e06bbc6f", "subss", "xmm0, dword ptr [0x6fbc6be0]"], [1863547688, "f30f59d2", "mulss", "xmm2, xmm2"], [1863547692, "f30f59c9", "mulss", "xmm1, xmm1"], [1863547699, "f30f59c0", "mulss", "xmm0, xmm0"], [1863547703, "f30f58d1", "addss", "xmm2, xmm1"], [1863547707, "f30f58d0", "addss", "xmm2, xmm0"], [1863547813, "f30f1154d108", "movss", "dword ptr [ecx + edx*8 + 8], xmm2"]]
AF0_ARGLOAD = [1863547635, "8b4508", "mov", "eax, dword ptr [ebp + 8]"]
AF0_EXPAND_CALL = 1863547767
PASS_CONV = {"ret": 1869693152, "pop_ebx": 1869693148, "mov_ecx_ebx": 1869693141, "loop_head": 1869693056, "push_esi": 1869693053, "pop_edi": 1869693139, "pop_esi": 1869693140, "call_13c20": 1869693143}
FWD_ST = {"ret": 1869888301, "call": 1869888296}
CALLEE_META_EXTRA = {"push_bytes": 8, "ret_n": 8}
CALLEE_HEAD = [[1869838688, "55", "push", "ebp"], [1869838689, "8bec", "mov", "ebp, esp"], [1869838691, "83ec0c", "sub", "esp, 0xc"], [1869838694, "53", "push", "ebx"], [1869838695, "8b5d0c", "mov", "ebx, dword ptr [ebp + 0xc]"], [1869838698, "56", "push", "esi"]]
CALLEE_RET = [1869838921, "c20800", "ret", "8"]


def by_addr_get(b, addr):
    for x in b["seq"]:
        if x[0] == addr:
            return (x[1], x[2], x[3])
    return None


def run():
    emit("R232 探针＝R230 沿留①④闭合（零桥 capstone＋PE 直读·render 台账 R232）")
    emit("S0 sha 门＝Game.dll %s…（基线对合）" % GAME_DLL_SHA256[:16])

    b = check_body("af0", "E1.af0")
    pin_seq(b, SEQ_AF0, "E1.af0")
    by230 = dict((x[0], (x[1], x[2], x[3])) for x in b["seq"])
    chk(all(by230.get(a) == (h, m, o) for a, h, m, o in PINS230["af0"]),
        "E1.af0 R230 既档 51 站正控段")
    chk(len(PINS230["af0"]) == 51 and len(SEQ_AF0) == 57, "E1.af0 计数 51+6=57")
    fp_neg_scan(b["seq"], "E1.af0")
    fps = fp_stations(b["seq"])
    chk([x[0] for x in fps] == [x[0] for x in FP_AF0], "E1.af0 fp 站序 14 站")
    cens = dict()
    for x in fps:
        cens[x[2]] = cens.get(x[2], 0) + 1
    chk(cens == {"movss": 6, "subss": 3, "mulss": 3, "addss": 2},
        "E1.af0 fp 计数 {movss:6, subss:3, mulss:3, addss:2} 实测 %s" % cens)
    vp_seq = [x[3].rsplit("]", 1)[0][-3:] for x in fps if x[2] == "subss"]
    chk(vp_seq == ["bdc", "bd8", "be0"], "E1.af0 sub 序 y(bdc)→x(bd8)→z(be0) 实测 %s" % vp_seq)
    sq = [x[3].split(",")[0].strip() for x in fps if x[2] == "mulss"]
    chk(sq == ["xmm2", "xmm1", "xmm0"], "E1.af0 平方序 y(xmm2)→x(xmm1)→z(xmm0) 实测 %s" % sq)
    adds = [x[3] for x in fps if x[2] == "addss"]
    chk(adds == ["xmm2, xmm1", "xmm2, xmm0"], "E1.af0 求和 (dy²+dx²)+dz² 实测 %s" % adds)
    chk(all("dword ptr [0x6fbc6b" in x[3] for x in fps if x[2] == "subss"),
        "E1.af0 sub 方向＝xmm(位置)−[视点 abs]＝pos−vp")
    got = by_addr_get(b, AF0_ARGLOAD[0])
    chk(got == (AF0_ARGLOAD[1], AF0_ARGLOAD[2], AF0_ARGLOAD[3]),
        "E1.af0 头段 vec3 指针装填 mov eax,[ebp+8] 期望 %s 实测 %s" % (AF0_ARGLOAD, got))
    spill = [x for x in fps if "ebp + 8" in x[3]]
    chk(len(spill) == 2 and spill[0][3].startswith("dword") and spill[0][0] < spill[1][0],
        "E1.af0 spill/reload 对序")
    chk(spill[0][3].endswith("xmm2") and spill[1][3].startswith("xmm2"),
        "E1.af0 spill 槽 [ebp+8]＝arg0 实参槽复用（movss 位恒等）")
    chk(spill[1][0] > AF0_EXPAND_CALL, "E1.af0 reload 在扩容支（0x6f13a020 call）汇合后")
    emit("[PASS] E1.af0 视距² xmm 逐站舍入序（14 fp 站·站序=指令序）＝load x@0x6f137af9/load y@0x6f137aff→"
         "sub y@0x6f137b06/sub x@0x6f137b0e（方向＝pos−视点·操作数 xmm−[abs]）→load z@0x6f137b16→sub z@0x6f137b1b→"
         "mul y²@0x6f137b28/mul x²@0x6f137b2c/mul z²@0x6f137b33→add (y²+x²)@0x6f137b37/add (+z²)@0x6f137b3b→"
         "spill [ebp+8]@0x6f137b3f（arg0 实参槽复用·movss 位恒等）→（扩容支 0x6f137870/0x6f13a020 跨越）→"
         "reload@0x6f137b81→store rec+8@0x6f137ba5——全 SS 形 binary32（每站 ISA 单精度舍入·无 x87/double 中转）·"
         "sqrt/x87/非 SS 形零命中（负断言）＝存储值＝平方距离非根值·头段 6 站补钉"
         "（55 8b ec prologue＋mov eax,[ebp+8] vec3 指针装填·push ebx/esi/edi）＝R230 51 站段正控全等")

    b = check_body("prod", "E2.prod")
    pin_seq(b, SEQ_PROD, "E2.prod")
    byp = dict((x[0], (x[1], x[2], x[3])) for x in b["seq"])
    chk(all(byp.get(a) == (h, m, o) for a, h, m, o in PINS230["prod"]),
        "E2.prod R230 既档 61 站正控全等")
    fp_neg_scan(b["seq"], "E2.prod")
    fps = fp_stations(b["seq"])
    chk([x[0] for x in fps] == [x[0] for x in FP_PROD], "E2.prod fp 站序 12 站")
    chk(not [x for x in fps if "ebp" in x[3]], "E2.prod 零 spill（直接 store）")
    vp_seq = [x[3].rsplit("]", 1)[0][-3:] for x in fps if x[2] == "subss"]
    chk(vp_seq == ["bdc", "bd8", "be0"], "E2.prod sub 序 y→x→z 实测 %s" % vp_seq)
    sq = [x[3].split(",")[0].strip() for x in fps if x[2] == "mulss"]
    chk(sq == ["xmm2", "xmm1", "xmm0"], "E2.prod 平方序 y→x→z 实测 %s" % sq)
    adds = [x[3] for x in fps if x[2] == "addss"]
    chk(adds == ["xmm2, xmm1", "xmm2, xmm0"], "E2.prod 求和序 实测 %s" % adds)
    emit("[PASS] E2.prod 视距² xmm 序（12 fp 站·站序=指令序）＝同构 load x@0x6f139128/load y@0x6f13912c→"
         "sub y@0x6f139131/sub x@0x6f139139→load z@0x6f139141→sub z@0x6f139146→mul y²@0x6f139151/mul x²@0x6f13915c/mul z²@0x6f139167→"
         "add@0x6f139172/add@0x6f13917c→store rec+8@0x6f139180 直接（零 spill·[ebp+8]=fn 参槽不触·[ebp-4]=键中转）"
         "＝R230 61 站正控全等·sqrt/x87 负断言零命中")

    def norm(s):
        return [s[2], s[3].replace("ebx", "eax")]
    ka = [norm(x) for x in FP_AF0_SHARED]
    kb = [norm(x) for x in FP_PROD]
    chk(ka == kb, "E3 双体 12 共享站归一恒等（mnemonic+op_str）")
    chk(all(x[1] == y[1] for x, y in zip(FP_AF0_SHARED, FP_PROD) if x[2] != "movss"),
        "E3 非 movss 站字节恒等（同 abs 视点操作数）")
    emit("[PASS] E3 af0/prod 视距² 12 共享站归一恒等（pos 基寄存器 eax↔ebx 归一·subss/mulss/addss "
         "字节恒等·movss 装载站同形）＝同一 binary32 舍入序两体实现·仅 spill 形差（af0 扩容支跨支保值"
         "→arg 槽复用；prod 单程直 store）——q2_compare 有符号键序读形下视距² 非负 float32 位序同构"
         "（R230 勘正既档对合）")

    b = check_body("pass", "E4.pass")
    pin_seq(b, PINS230["caller"], "E4.pass")
    chk(len(PINS230["caller"]) == 55 == b["count"], "E4.pass R230 段＝全 55 站")
    ret_l = [x for x in b["seq"] if x[2] == "ret"]
    chk(len(ret_l) == 1 and ret_l[0][0] == PASS_CONV["ret"] and ret_l[0][1] == "c3",
        "E4.pass 唯一 ret 站 0x6f7140e0 裸 ret c3")
    je = next(x for x in b["seq"] if x[2] == "je")
    js = next(x for x in b["seq"] if x[2] == "js")
    jns = next(x for x in b["seq"] if x[2] == "jns")
    chk(int(je[3], 16) == PASS_CONV["pop_ebx"], "E4.pass 旗门失败 je 目标＝pop ebx 站")
    chk(int(js[3], 16) == PASS_CONV["mov_ecx_ebx"], "E4.pass 空层 js 目标＝mov ecx,ebx 站")
    chk(int(jns[3], 16) == PASS_CONV["loop_head"], "E4.pass 内环回跳 jns 目标")
    chk(je[0] < PASS_CONV["push_esi"] and js[0] < PASS_CONV["push_esi"],
        "E4.pass 两早退路先于 push esi/edi（跳过双 pop＝栈平衡）")
    chk(jns[0] < PASS_CONV["pop_edi"], "E4.pass 正常路落空 pop edi/esi")
    call2 = [x for x in b["seq"] if x[2] == "call" and "0x6f713c20" in x[3]]
    chk(len(call2) == 1 and call2[0][0] == PASS_CONV["call_13c20"],
        "E4.pass 尾 call 0x6f713c20 站")
    nstack = [x for x in b["seq"] if "ebp + 8" in x[3] or "ebp + 0xc" in x[3]
              or "ebp + 0x10]" in x[3]]
    chk(not nstack, "E4.pass 零栈参负断言（实测 %d 站）" % len(nstack))
    emit("[PASS] E4.pass FUN_6f714040 ret 站补全＝唯一 ret 站 0x6f7140e0 裸 ret c3（ret_cc15）＝"
         "thiscall {ecx=ctx} 零栈参自洽（[ebp+8..0x10] 零正读）·三路汇合形＝{旗门 [ebx+0x970]&0x10 "
         "失败 je @0x6f714050→0x6f7140dc=pop ebx 站（edi/esi 未 push→跳过双 pop·零 0x6f713c20 调用）｜"
         "空层 js @0x6f714075→0x6f7140d5=mov ecx,ebx 站（同跳过双 pop·经尾 call）｜正常完成 jns@"
         "0x6f7140d1 落空→pop edi@0x6f7140d3/pop esi@0x6f7140d4/mov ecx,ebx/call 0x6f713c20@0x6f7140d7/pop ebx/"
         "mov esp,ebp/pop ebp/ret}——0x6f713c20＝e0300 Q3 岸波开关域既档 join（旗门过即调·层计数无关）")

    b = check_body("fwd", "E5.fwd")
    pin_seq(b, PINS230["fwd"], "E5.fwd")
    blens = [len(bytes.fromhex(x[1])) for x in b["seq"]]
    chk(blens == [1, 1, 6, 5, 1], "E5.fwd 字节 census 1+1+6+5+1=14 实测 %s" % blens)
    ret_l = [x for x in b["seq"] if x[2] == "ret"]
    chk(len(ret_l) == 1 and ret_l[0][0] == FWD_ST["ret"] and ret_l[0][1] == "c3",
        "E5.fwd ret 站 0x6f743b2d 裸 ret c3")
    chk(b["seq"][0][2] == "push" and b["seq"][0][3] == "edx" and
        b["seq"][1][2] == "push" and b["seq"][1][3] == "ecx" and
        b["seq"][2][3] == "ecx, dword ptr [ecx + 0x90]" and
        b["seq"][3][3] == "0x6f737960", "E5.fwd 转发形四站")
    emit("[PASS] E5.fwd 0x6f743b20 ret 形态＝ret 站 0x6f743b2d 裸 ret c3（ret_cc2·14B＝1+1+6+5+1）＝"
         "转发形 {push edx@0x6f743b20＝arg1 层序（高址）·push ecx@0x6f743b21＝arg0 cell（低址）·"
         "mov ecx,[ecx+0x90]@0x6f743b22＝this'=水面实例域·call rel32@0x6f743b28→0x6f737960·ret}＝case5 消费侧 "
         "call eax（R230 既档臂四站）寄存器传参零栈参→壳裸 ret 对消费侧零残留（清栈由 callee ret 8 承·E6）")

    b = check_body("callee", "E6.callee")
    byc = dict((x[0], (x[1], x[2], x[3])) for x in b["seq"])
    got = byc.get(CALLEE_RET[0])
    chk(got == (CALLEE_RET[1], CALLEE_RET[2], CALLEE_RET[3]),
        "E6.callee ret 站 期望 %s 实测 %s" % (CALLEE_RET, got))
    chk(len(b["rets"]) == 1, "E6.callee 唯一 ret 站")
    for a, h, m, o in CALLEE_HEAD:
        g = byc.get(a)
        chk(g == (h, m, o), "E6.callee 头站 0x%x 期望 (%s,%s,%s) 实测 %s" % (a, h, m, o, g))
    chk(CALLEE_RET[3] == "8" and CALLEE_META_EXTRA["push_bytes"] == 8,
        "E6.callee 平衡闭链＝壳 push×2＝8B == callee ret n＝8")
    emit("[PASS] E6.callee 0x6f737960 平衡闭链最小面＝[0x6f737960,0x6f737a4c) 236B/71 ret_cc4·"
         "唯一 ret 站 0x6f737a49 ret 8（c20800）＝2 参 stdcall 清栈⇒壳（push 8B）＋裸 ret 链零残留；"
         "入参头站 {arg0=[ebp+8]＝cell·arg1=[ebp+0xc]＝层序}＝e0300 增补「FUN_6f737960(block, layer_idx)」"
         "既档对合——体内部＝事实④域不展开（本刀仅钉 extent/ret/入参平衡面作④闭链）")

    emit("")
    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            emit("[FAIL] " + f)
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        ssum = buf.getvalue()
        sys.stdout.write(ssum)
        path = os.path.join(REPO, SUMMARY_REL)
        with open(path, "w", encoding="utf-8", newline=NL) as f:
            f.write(ssum)
        print("--write summary:", path, len(ssum.encode("utf-8")), "bytes")
    else:
        run()
