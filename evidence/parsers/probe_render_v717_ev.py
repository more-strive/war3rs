# -*- coding: utf-8 -*-
# R265 探针（RENDER-V717-EV·probe_render_v717_ev.py）：R264 沿留移交①主面取证
# ＝0x6f165717 own-body 体级逐句（取证窗·零桥 capstone＋PE 直读·零新 REA job）
# ＝边界勘正定谳（机读）＝0x6f165717 非函数边界：前邻无 cc 墙·前体尾指令 cmp dword [ebp+0xc],0
#   （@0x6f165713·83 7d 0c 00）直落本面序言字节；off 0x1a jne 读前体 cmp 遗留 flags＝体内分支汇合
#   块读法。真边界向前扫描定谳＝**双函数紧邻带**：函数A＝0x6f165660（TCP accept 接入面·160B/61 条
#   ret8_cc·前邻 cc 墙 11B）＋函数B＝0x6f165700（UDP recvfrom 收包回发面·147B/43 条 ret8_cc·真宿主），
#   A 尾 ret 8（c20800）后零垫紧邻 B 序言（55 8bec·sub esp,0x5e0 帧）。R264 注记四十八站窗 before 12B
#   起点 0x6f165717＝函数B off 0x17（push esi 站）非 B 起点＝宿主候选读法差勘注（原文不回改·本窗 join）。
# ＝语义归容（机读·域语境 OsTcp/BattleNet e0341 既档）＝函数B：arg2!=0 快速退→0x6f15f920（R264 sockaddr
#   32B 取取器）拷源址→[0x6f94e93c]=WS2_32!#17=recvfrom([esi+4], buf 1460B, 0, &from, 16)→收到>0→
#   0x6f164180（e0341 E22-④ 73B send 包装既档）回发（buf, 收到量, &int0, &from 对端址）＝recvfrom→send
#   回发面；函数A：arg2!=0 快速退→栈 sockaddr 16B 清零域→[0x6f94e96c]=WS2_32!#1=accept([edi+4],&addr,
#   &len)→-1 返 -1；[edi+0x1c]==0→[0x6f94e90c]=WS2_32!#3=closesocket(新socket)＝丢弃态；非 0→
#   [0x6f94e91c]=WS2_32!#6=getsockname(新socket,&sa2,&len)→0x6f15f3e0（本窗新钉 31B/12 条 ret0xc_cc·
#   6 push call 0x6f166ba0＝e0341 IOCP/OsTcp.cpp 投递头段既档）接入＝accept 连接接入面。WS2_32 序号
#   名＝本机系统 ws2_32.dll 静态导出表解析（辅助定性·机读）。census 双通道全零＋dw 恰 1：A/B 各被
#   .rdata 函数指针表单槽间接引用（0x6f9639a8→A·0x6f9638a0→B·前槽均 .data 域指针＝表形沿留域窗）。
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-v717-ev-r265/recon1-5→
#   merge_facts→gen_probe），零手抄；--write 双跑＋--check 复跑同哈希。
import argparse
import hashlib
import io
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(5):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

sys.stdout.reconfigure(encoding="utf-8")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-v717-ev.txt")
TEXT = next(s for s in secs if s[0] == ".text")
tva, troff, trsz = TEXT[1], TEXT[3], TEXT[4]
TB = data[troff:troff + trsz]

CHECKS = []
FAILS = []


def check(cond, msg):
    CHECKS.append(bool(cond))
    if not cond:
        FAILS.append(msg)
    return bool(cond)


OUT = []


def A(s):
    OUT.append(s)
    print(s)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def r32(va):
    b = rb(va, 4)
    return struct.unpack("<I", b)[0] if len(b) == 4 else 0


def decode(start, n):
    out = []
    va = start
    for _ in range(n):
        b = rb(va, 16)
        ins = next(md.disasm(b, va))
        out.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va += ins.size
    return out


def fmt_seq(rows):
    return NL.join("%x|%s|%s|%s" % r for r in rows)


def walk_to_ret_hard(start, ret_at):
    """walk until the instruction at ret_at (a ret) inclusive; next bytes are the next body prologue."""
    rows = []
    va = start
    while va <= ret_at:
        b = rb(va, 16)
        ins = next(md.disasm(b, va))
        rows.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va += ins.size
    return rows, va


def body_walk(start, cap=2000):
    va = start
    insns = []
    while va - start < cap:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            return insns, va, "cc_wall"
        ins = next(md.disasm(b, va))
        nxt = va + ins.size
        if ins.mnemonic == "ret" and rb(nxt, 1) == b"\xcc":
            insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            return insns, nxt, "ret%s_cc" % ins.op_str
        insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va = nxt
    return insns, va, "too_long"


def census(target):
    e8, e9 = [], []
    for i in range(len(TB) - 4):
        if TB[i] in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", TB, i + 1)[0]
            if tva + i + 5 + rel == target:
                (e8 if TB[i] == 0xE8 else e9).append(tva + i)
    dw = []
    pat = struct.pack("<I", target)
    j = data.find(pat)
    while j >= 0:
        dw.append(j)
        j = data.find(pat, j + 1)
    return e8, e9, dw


def import_slots():
    res = {}
    drva = struct.unpack_from("<I", data, struct.unpack_from("<I", data, 0x3C)[0] + 0x18 + 0x60 + 8)[0]
    while True:
        d = rb(base + drva, 20)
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
        drva += 20
    return res


def ws2_32_ordinal_names():
    """本机系统 ws2_32.dll 静态导出表序号名解析（辅助定性·机读）。"""
    p = os.path.join(os.environ.get("SystemRoot", r"C:\Windows"), "System32", "ws2_32.dll")
    wd = open(p, "rb").read()
    pe = struct.unpack_from("<I", wd, 0x3C)[0]
    nsec = struct.unpack_from("<H", wd, pe + 6)[0]
    opt_size = struct.unpack_from("<H", wd, pe + 20)[0]
    magic = struct.unpack_from("<H", wd, pe + 24)[0]
    dd_off = pe + 24 + (96 if magic == 0x10B else 112)
    exp_rva = struct.unpack_from("<I", wd, dd_off)[0]

    def r2o(rva):
        s0 = pe + 24 + opt_size
        for i in range(nsec):
            h = s0 + 40 * i
            vsz, va, rsz, roff = struct.unpack_from("<IIII", wd, h + 8)
            if va <= rva < va + max(vsz, rsz):
                return roff + (rva - va)
        return None

    eo = r2o(exp_rva)
    nname = struct.unpack_from("<I", wd, eo + 24)[0]
    wbase = struct.unpack_from("<I", wd, eo + 16)[0]
    aofn = r2o(struct.unpack_from("<I", wd, eo + 32)[0])
    aono = r2o(struct.unpack_from("<I", wd, eo + 36)[0])
    res = {}
    for i in range(nname):
        ordn = struct.unpack_from("<H", wd, aono + 2 * i)[0] + wbase
        nrva = struct.unpack_from("<I", wd, aofn + 4 * i)[0]
        no = r2o(nrva)
        res.setdefault(ordn, wd[no:wd.find(b"\0", no)].decode("ascii", "replace"))
    return res


PIN_A = {"start": "0x6f165660", "end": "0x6f165700", "size": 160, "form": "ret8_cc", "sha256": "f9992fb62e59e8fb54ce0fe14ab70f5d4beb4e9c56f27ed862af1635bc4d8ba1", "pre3": "cccccc", "insns_n": 61,
    "seq": NL.join([
    "0|55|push|ebp",
    "1|8bec|mov|ebp, esp",
    "3|83ec28|sub|esp, 0x28",
    "6|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]",
    "b|33c5|xor|eax, ebp",
    "d|8945fc|mov|dword ptr [ebp - 4], eax",
    "10|837d0c00|cmp|dword ptr [ebp + 0xc], 0",
    "14|53|push|ebx",
    "15|8b5d08|mov|ebx, dword ptr [ebp + 8]",
    "18|57|push|edi",
    "19|8bf9|mov|edi, ecx",
    "1b|7571|jne|0x6f1656ee",
    "1d|56|push|esi",
    "1e|8d45d8|lea|eax, [ebp - 0x28]",
    "21|c745d810000000|mov|dword ptr [ebp - 0x28], 0x10",
    "28|50|push|eax",
    "29|8d45dc|lea|eax, [ebp - 0x24]",
    "2c|0f57c0|xorps|xmm0, xmm0",
    "2f|50|push|eax",
    "30|ff7704|push|dword ptr [edi + 4]",
    "33|f30f7f45dc|movdqu|xmmword ptr [ebp - 0x24], xmm0",
    "38|f30f7f45ec|movdqu|xmmword ptr [ebp - 0x14], xmm0",
    "3d|ff156ce9946f|call|dword ptr [0x6f94e96c]",
    "43|8bf0|mov|esi, eax",
    "45|83feff|cmp|esi, -1",
    "48|7443|je|0x6f1656ed",
    "4a|837f1c00|cmp|dword ptr [edi + 0x1c], 0",
    "4e|751a|jne|0x6f1656ca",
    "50|56|push|esi",
    "51|ff150ce9946f|call|dword ptr [0x6f94e90c]",
    "57|5e|pop|esi",
    "58|5f|pop|edi",
    "59|5b|pop|ebx",
    "5a|8b4dfc|mov|ecx, dword ptr [ebp - 4]",
    "5d|33cd|xor|ecx, ebp",
    "5f|e861ba6000|call|0x6f771125",
    "64|8be5|mov|esp, ebp",
    "66|5d|pop|ebp",
    "67|c20800|ret|8",
    "6a|8d45d8|lea|eax, [ebp - 0x28]",
    "6d|c745d810000000|mov|dword ptr [ebp - 0x28], 0x10",
    "74|50|push|eax",
    "75|8d45ec|lea|eax, [ebp - 0x14]",
    "78|50|push|eax",
    "79|56|push|esi",
    "7a|ff151ce9946f|call|dword ptr [0x6f94e91c]",
    "80|8d45dc|lea|eax, [ebp - 0x24]",
    "83|8bcb|mov|ecx, ebx",
    "85|50|push|eax",
    "86|56|push|esi",
    "87|57|push|edi",
    "88|e8f39cffff|call|0x6f15f3e0",
    "8d|5e|pop|esi",
    "8e|8b4dfc|mov|ecx, dword ptr [ebp - 4]",
    "91|5f|pop|edi",
    "92|33cd|xor|ecx, ebp",
    "94|5b|pop|ebx",
    "95|e82bba6000|call|0x6f771125",
    "9a|8be5|mov|esp, ebp",
    "9c|5d|pop|ebp",
    "9d|c20800|ret|8",
])}
PIN_B = {"start": "0x6f165700", "end": "0x6f165793", "size": 147, "form": "ret8_cc", "sha256": "6ded414c8a79563e34bc09f9c0faa11cd373b5be46a3f74c32562f6da071093e", "pre3": "c20800", "ccwall": 13, "next3": "558bec", "next_body": "0x6f1657a0", "insns_n": 43,
    "seq": NL.join([
    "0|55|push|ebp",
    "1|8bec|mov|ebp, esp",
    "3|81ece0050000|sub|esp, 0x5e0",
    "9|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]",
    "e|33c5|xor|eax, ebp",
    "10|8945fc|mov|dword ptr [ebp - 4], eax",
    "13|837d0c00|cmp|dword ptr [ebp + 0xc], 0",
    "17|56|push|esi",
    "18|8bf1|mov|esi, ecx",
    "1a|7566|jne|0x6f165782",
    "1c|8d8528faffff|lea|eax, [ebp - 0x5d8]",
    "22|50|push|eax",
    "23|e8f8a1ffff|call|0x6f15f920",
    "28|8d8520faffff|lea|eax, [ebp - 0x5e0]",
    "2e|c78520faffff10000000|mov|dword ptr [ebp - 0x5e0], 0x10",
    "38|50|push|eax",
    "39|8d8528faffff|lea|eax, [ebp - 0x5d8]",
    "3f|50|push|eax",
    "40|6a00|push|0",
    "42|68b4050000|push|0x5b4",
    "47|8d8548faffff|lea|eax, [ebp - 0x5b8]",
    "4d|50|push|eax",
    "4e|ff7604|push|dword ptr [esi + 4]",
    "51|ff153ce9946f|call|dword ptr [0x6f94e93c]",
    "57|85c0|test|eax, eax",
    "59|7e27|jle|0x6f165782",
    "5b|8d8d28faffff|lea|ecx, [ebp - 0x5d8]",
    "61|c78524faffff00000000|mov|dword ptr [ebp - 0x5dc], 0",
    "6b|51|push|ecx",
    "6c|8d8d24faffff|lea|ecx, [ebp - 0x5dc]",
    "72|51|push|ecx",
    "73|50|push|eax",
    "74|8d8548faffff|lea|eax, [ebp - 0x5b8]",
    "7a|8bce|mov|ecx, esi",
    "7c|50|push|eax",
    "7d|e8fee9ffff|call|0x6f164180",
    "82|8b4dfc|mov|ecx, dword ptr [ebp - 4]",
    "85|33cd|xor|ecx, ebp",
    "87|5e|pop|esi",
    "88|e898b96000|call|0x6f771125",
    "8d|8be5|mov|esp, ebp",
    "8f|5d|pop|ebp",
    "90|c20800|ret|8",
])}
PIN_JOIN_920 = {"start": "0x6f15f920", "end": "0x6f15f953", "size": 51, "form": "ret4_cc", "sha256": "536f875db489d55ed3e2f920cfb216bf61e32cb6679a1b429ba0cfb67450c70f", "insns_n": 16,
    "seq": NL.join([
    "0|55|push|ebp",
    "1|8bec|mov|ebp, esp",
    "3|837904ff|cmp|dword ptr [ecx + 4], -1",
    "7|8b4508|mov|eax, dword ptr [ebp + 8]",
    "a|7417|je|0x6f15f943",
    "c|f30f6f4118|movdqu|xmm0, xmmword ptr [ecx + 0x18]",
    "11|f30f7f00|movdqu|xmmword ptr [eax], xmm0",
    "15|f30f6f4128|movdqu|xmm0, xmmword ptr [ecx + 0x28]",
    "1a|f30f7f4010|movdqu|xmmword ptr [eax + 0x10], xmm0",
    "1f|5d|pop|ebp",
    "20|c20400|ret|4",
    "23|0f57c0|xorps|xmm0, xmm0",
    "26|f30f7f00|movdqu|xmmword ptr [eax], xmm0",
    "2a|f30f7f4010|movdqu|xmmword ptr [eax + 0x10], xmm0",
    "2f|5d|pop|ebp",
    "30|c20400|ret|4",
])}
PIN_ST_723 = {"site": "0x6f165723", "off_in_B": "0x23", "before_hex": "568bf175668d8528faffff50", "after_hex": "8d8520faffffc78520faffff"}
PIN_CENSUS_A = {"e8": 0, "e9": 0, "dw": 1, "sec": ".rdata", "va": "0x6f9639a8"}
PIN_CENSUS_B = {"e8": 0, "e9": 0, "dw": 1, "sec": ".rdata", "va": "0x6f9638a0"}
PIN_EDGE = {"cmp_at_713": "837d0c00", "pre3_at_714": "7d0c00", "b_off17": "568bf1", "off_in_B": "0x17", "a_tail_ret": "c20800", "b_head": "558bec"}
PIN_WS2 = {"0x6f94e96c": (1, "accept"), "0x6f94e90c": (3, "closesocket"), "0x6f94e91c": (6, "getsockname"), "0x6f94e93c": (17, "recvfrom")}
PIN_F3E0 = {"start": "0x6f15f3e0", "end": "0x6f15f3ff", "size": 31, "form": "ret0xc_cc", "sha256": "e2a7771a183b4ae25f34980b1aace934118919347a3d9e6767221468c3054dfd", "insns_n": 12,
    "seq": NL.join([
    "0|55|push|ebp",
    "1|8bec|mov|ebp, esp",
    "3|8b4508|mov|eax, dword ptr [ebp + 8]",
    "6|6a00|push|0",
    "8|6a00|push|0",
    "a|ff7510|push|dword ptr [ebp + 0x10]",
    "d|ff7018|push|dword ptr [eax + 0x18]",
    "10|ff7014|push|dword ptr [eax + 0x14]",
    "13|ff750c|push|dword ptr [ebp + 0xc]",
    "16|e8a5770000|call|0x6f166ba0",
    "1b|5d|pop|ebp",
    "1c|c20c00|ret|0xc",
])}
PIN_NEXT = {"start": "0x6f1657a0", "end": "0x6f1657f1", "size": 81, "form": "ret8_cc", "insns": 31, "head3": NL.join([
    "0|55|push|ebp",
    "1|8bec|mov|ebp, esp",
    "3|837d0c00|cmp|dword ptr [ebp + 0xc], 0",
])}


def main():
    A("RENDER-V717-EV R265 probe: 0x6f165660/0x6f165700 true-boundary twin bodies + edge correction + census + WS2_32 slots")
    # --- 边界勘正钉：0x6f165717 非函数边界 ---
    check(rb(0x6F165713, 4).hex() == PIN_EDGE["cmp_at_713"], "cmp dword [ebp+0xc],0 @0x6f165713 (prev-body tail)")
    check(rb(0x6F165714, 3).hex() == PIN_EDGE["pre3_at_714"], "pre3 7d0c00 @0x6f165714 (cmp tail bytes, no cc wall)")
    check(rb(0x6F165717, 3).hex() == PIN_EDGE["b_off17"], "0x6f165717 = B off 0x17 (push esi), not a body start")
    check(int(PIN_EDGE["off_in_B"], 16) == 0x6F165717 - int(PIN_B["start"], 16), "0x6f165717 off-in-B 0x17")
    # --- 函数A = 0x6f165660 ---
    SA = int(PIN_A["start"], 16)
    EA = int(PIN_A["end"], 16)
    rows_a, _ = walk_to_ret_hard(SA, 0x6F1656FD)
    body_a = rb(SA, EA - SA)
    sha_a = hashlib.sha256(body_a).hexdigest()
    check("0x%08x" % SA == PIN_A["start"] and "0x%08x" % EA == PIN_A["end"], "A extent [%s,%s)" % (PIN_A["start"], PIN_A["end"]))
    check(EA - SA == PIN_A["size"], "A size %d" % (EA - SA))
    check(sha_a == PIN_A["sha256"], "A sha256 %s" % sha_a[:16])
    check(len(rows_a) == PIN_A["insns_n"], "A insns %d" % len(rows_a))
    check(rb(SA - 3, 3).hex() == PIN_A["pre3"], "A pre cc wall %s" % rb(SA - 3, 3).hex())
    check(fmt_seq(rows_a) == PIN_A["seq"], "A SEQ %d rows exact" % len(rows_a))
    # --- A→B 零垫紧邻 ---
    check(rb(EA - 3, 3).hex() == PIN_EDGE["a_tail_ret"], "A tail ret 8 c20800")
    check(rb(EA, 3).hex() == PIN_EDGE["b_head"], "B head 558bec adjacent (zero pad)")
    # --- 函数B = 0x6f165700 ---
    SB = int(PIN_B["start"], 16)
    ins_b, end_b, form_b = body_walk(SB)
    body_b = rb(SB, end_b - SB)
    sha_b = hashlib.sha256(body_b).hexdigest()
    check(end_b - SB == PIN_B["size"], "B size %d" % (end_b - SB))
    check(form_b == PIN_B["form"], "B form %s" % form_b)
    check(sha_b == PIN_B["sha256"], "B sha256 %s" % sha_b[:16])
    check(len(ins_b) == PIN_B["insns_n"], "B insns %d" % len(ins_b))
    check(rb(SB - 3, 3).hex() == PIN_B["pre3"], "B pre3 %s (= A tail)" % rb(SB - 3, 3).hex())
    ccw = 0
    while rb(end_b + ccw, 1) == b"\xcc":
        ccw += 1
    check(ccw == PIN_B["ccwall"], "B cc wall %d" % ccw)
    check(rb(end_b + ccw, 3).hex() == PIN_B["next3"], "B next3 %s" % rb(end_b + ccw, 3).hex())
    check("0x%08x" % (end_b + ccw) == PIN_B["next_body"], "next body 0x%08x" % (end_b + ccw))
    check(fmt_seq(ins_b) == PIN_B["seq"], "B SEQ %d rows exact" % len(ins_b))
    # --- B CFG 语义钉 ---
    bmap = {int(r.split("|")[0], 16): r.split("|") for r in PIN_B["seq"].split(NL)}
    check(bmap[0x3][1] == "81ece0050000" and bmap[0x3][3].endswith("0x5e0"), "B frame sub esp,0x5e0")
    check(bmap[0x9][3] == "eax, dword ptr [0x6fb6a774]" and bmap[0x88][3] == "0x6f771125", "B cookie pair [0x6fb6a774]/0x6f771125 (e0291 both archived)")
    check(bmap[0x13][1] == "837d0c00", "B gate cmp [ebp+0xc],0 (arg2 quick-out)")
    check(bmap[0x1a][1] == "7566" and bmap[0x1a][3] == "0x6f165782", "B jne -> epilogue 0x6f165782")
    check(bmap[0x23][1] == "e8f8a1ffff" and bmap[0x23][3] == "0x6f15f920", "B call 0x6f15f920 out [ebp-0x5d8] (R264 archived)")
    check(bmap[0x2e][1] == "c78520faffff10000000", "B fromlen [ebp-0x5e0]=0x10")
    check(bmap[0x42][1] == "68b4050000", "B push 0x5b4 (1460 buf len; CDataStoreCache<1460> e0341)")
    check(bmap[0x51][1] == "ff153ce9946f", "B call [0x6f94e93c] = WS2_32 indirect")
    check(bmap[0x57][1] == "85c0" and bmap[0x59][1] == "7e27" and bmap[0x59][3] == "0x6f165782", "B test eax/jle epilogue (recvfrom ret<=0 fail)")
    check(bmap[0x7d][1] == "e8fee9ffff" and bmap[0x7d][3] == "0x6f164180", "B call 0x6f164180 (e0341 E22-4 send wrapper)")
    check(bmap[0x90][1] == "c20800", "B tail ret 8")
    # --- A CFG 语义钉 ---
    amap = {int(r.split("|")[0], 16): r.split("|") for r in PIN_A["seq"].split(NL)}
    check(amap[0x3][1] == "83ec28", "A frame sub esp,0x28")
    check(amap[0x6][3] == "eax, dword ptr [0x6fb6a774]", "A cookie read [0x6fb6a774]")
    check(amap[0x10][1] == "837d0c00", "A gate cmp [ebp+0xc],0")
    check(amap[0x1b][1] == "7571" and amap[0x1b][3] == "0x6f1656ee", "A jne -> 0x6f1656ee epilogue (arg2!=0 quick-out)")
    check(amap[0x21][1] == "c745d810000000", "A addrlen [ebp-0x28]=0x10")
    check(amap[0x2c][1] == "0f57c0" and amap[0x33][1] == "f30f7f45dc" and amap[0x38][1] == "f30f7f45ec", "A 32B sockaddr buffer zero (xmm)")
    check(amap[0x30][3] == "dword ptr [edi + 4]", "A accept socket = [edi+4]")
    check(amap[0x3d][1] == "ff156ce9946f", "A call [0x6f94e96c] = WS2_32!#1 accept")
    check(amap[0x45][1] == "83feff" and amap[0x48][1] == "7443" and amap[0x48][3] == "0x6f1656ed", "A accept==-1 -> ret -1 epilogue 0x6f1656ed")
    check(amap[0x4a][1] == "837f1c00", "A gate cmp [edi+0x1c],0")
    check(amap[0x4e][1] == "751a" and amap[0x4e][3] == "0x6f1656ca", "A jne -> 0x6f1656ca second arm")
    check(amap[0x50][3] == "esi" and amap[0x51][1] == "ff150ce9946f", "A call [0x6f94e90c] = WS2_32!#3 closesocket(esi)")
    check(amap[0x7a][1] == "ff151ce9946f", "A call [0x6f94e91c] = WS2_32!#6 getsockname")
    check(amap[0x83][1] == "8bcb" and amap[0x83][3] == "ecx, ebx", "A thiscall ecx=ebx=[ebp+8] for 0x6f15f3e0")
    check(amap[0x88][1] == "e8f39cffff" and amap[0x88][3] == "0x6f15f3e0", "A call 0x6f15f3e0 (access handoff)")
    check(amap[0x95][3] == "0x6f771125", "A tail cookie call")
    check(amap[0x9d][1] == "c20800", "A tail ret 8")
    # --- census ---
    e8a, e9a, dwa = census(SA)
    check(len(e8a) == 0 and len(e9a) == 0, "census A E8=0 E9=0")
    check(len(dwa) == 1, "census A dw == 1 (indirect ref)")
    fo_a = dwa[0]
    va_a = None
    for s in secs:
        if s[3] <= fo_a < s[3] + s[4]:
            va_a = s[1] + (fo_a - s[3])
            sec_a = s[0]
    check(sec_a == PIN_CENSUS_A["sec"] and "0x%08x" % va_a == PIN_CENSUS_A["va"], "A dw slot %s 0x%08x" % (sec_a, va_a))
    check(r32(va_a) == SA, "A dw slot value reads back 0x6f165660")
    e8b, e9b, dwb = census(SB)
    check(len(e8b) == 0 and len(e9b) == 0, "census B E8=0 E9=0")
    check(len(dwb) == 1, "census B dw == 1 (indirect ref)")
    fo_b = dwb[0]
    va_b = None
    sec_b = None
    for s in secs:
        if s[3] <= fo_b < s[3] + s[4]:
            va_b = s[1] + (fo_b - s[3])
            sec_b = s[0]
    check(sec_b == PIN_CENSUS_B["sec"] and "0x%08x" % va_b == PIN_CENSUS_B["va"], "B dw slot %s 0x%08x" % (sec_b, va_b))
    check(r32(va_b) == SB, "B dw slot value reads back 0x6f165700")
    # --- R264 站窗快照 join ---
    o = 0x6F165723 - tva
    bef = TB[o - 12:o].hex()
    aft = TB[o + 5:o + 5 + 12].hex()
    check(bef == PIN_ST_723["before_hex"], "st 0x6f165723 before %s" % bef)
    check(aft == PIN_ST_723["after_hex"], "st 0x6f165723 after %s" % aft)
    check(0x6F165723 - SB == int(PIN_ST_723["off_in_B"], 16), "st off-in-B 0x23")
    # --- WS2_32 槽名（Game.dll IAT 机读＋系统 ws2_32 序号名辅助）---
    slots = import_slots()
    wnames = ws2_32_ordinal_names()
    for slot_va_s, (ordnum, api_name) in PIN_WS2.items():
        sv = int(slot_va_s, 16)
        got = slots.get(sv, "?")
        want = "WS2_32.dll!#%d" % ordnum
        check(got == want, "IAT %s = %s" % (slot_va_s, got))
        check(wnames.get(ordnum) == api_name, "ws2_32 #%d = %s" % (ordnum, wnames.get(ordnum)))
    # --- JOIN_920：R264 既档 0x6f15f920 四重恒等复验 ---
    S9 = int(PIN_JOIN_920["start"], 16)
    ins9, end9, form9 = body_walk(S9)
    sha9 = hashlib.sha256(rb(S9, end9 - S9)).hexdigest()
    check(end9 - S9 == PIN_JOIN_920["size"] and form9 == PIN_JOIN_920["form"], "join 0x6f15f920 extent/form")
    check(sha9 == PIN_JOIN_920["sha256"], "join 0x6f15f920 sha")
    check(fmt_seq(ins9) == PIN_JOIN_920["seq"], "join 0x6f15f920 SEQ 16 rows exact")
    # --- 0x6f15f3e0（本窗新钉 31B/12 条）---
    F3 = int(PIN_F3E0["start"], 16)
    rows_f = []
    va = F3
    while va < int(PIN_F3E0["end"], 16):
        b = rb(va, 16)
        ins = next(md.disasm(b, va))
        rows_f.append((ins.address - F3, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va += ins.size
    sha_f = hashlib.sha256(rb(F3, int(PIN_F3E0["end"], 16) - F3)).hexdigest()
    check(sha_f == PIN_F3E0["sha256"], "f3e0 sha256 %s" % sha_f[:16])
    check(len(rows_f) == PIN_F3E0["insns_n"], "f3e0 insns %d" % len(rows_f))
    check(fmt_seq(rows_f) == PIN_F3E0["seq"], "f3e0 SEQ 12 rows exact")
    check(rows_f[-1][1] == "c20c00", "f3e0 tail ret 0xc")
    # --- 次体 0x6f1657a0 头部识别 ---
    NB = int(PIN_NEXT["start"], 16)
    head_rows = decode(NB, 3)
    check(fmt_seq(head_rows) == PIN_NEXT["head3"], "next body 0x6f1657a0 head 3 rows")
    check(NB == end_b + ccw, "next body adjacency")

    A("")
    A("**边界勘正定谳＝0x6f165717 非函数边界**＝前邻无 cc 墙·前体尾指令 cmp dword [ebp+0xc],0 "
      "（@0x6f165713＝837d0c00）直落本面字节（0x6f165717＝56 push esi）；off 0x1a jne 0x6f165782 读"
      "前体 cmp 遗留 flags（call 不改 EFLAGS·合法）＝体内分支汇合块读法＝R264 注记四十八「宿主候选 "
      "0x6f165717·124B ret8_cc」读法差勘注（形态学 body_walk 起点＝站窗 before 12B 窗口起点非真边界"
      "·原文不回改·本窗 join）＝真边界向前扫描（cc 墙＋55 8bec 序言候选族 12 处）定谳双函数紧邻带。")
    A("**主面①＝函数A 0x6f165660 own-body 全 SEQ（[0x6f165660,0x6f165700) 160B/61 条 ret8_cc sha "
      "f9992fb6…d8ba1·前邻 cc 墙 11B）＝thiscall 双参（ecx=edi=this·[ebp+8]=arg1→ebx·[ebp+0xc]=arg2）"
      "＝**TCP accept 连接接入面**＝帧 sub esp,0x28＋cookie [0x6fb6a774]→门 arg2!=0→jne 0x6f1656ee "
      "快速退（mov esp,ebp 复位形 epilogue）→主臂栈 sockaddr 16B 清零域（[ebp-0x28]=0x10 addrlen＋"
      "[ebp-0x24..0x14] 32B xmm 清零）→push &len/&addr/[edi+4]→call [0x6f94e96c]＝WS2_32!#1 accept"
      "（序号名＝本机系统 ws2_32.dll 导出表解析）→eax→esi；-1（cmp esi,-1/je 0x6f1656ed）→pop esi/"
      "edi/ebx＋cookie＋ret 8＝返 -1；成功→门 [edi+0x1c]==0→jne 0x6f1656ca 第二臂；==0 臂＝push esi→"
      "call [0x6f94e90c]＝WS2_32!#3 closesocket＝连接丢弃态→epilogue ret 8；第二臂＝重设 addrlen 0x10→"
      "push &len/&sa2([ebp-0x14])/esi→call [0x6f94e91c]＝WS2_32!#6 getsockname→lea eax,&sa1([ebp-0x24]"
      "＝accept 对端址)→mov ecx,ebx＝thiscall→push eax/esi/edi→call 0x6f15f3e0＝接入投递→epilogue ret 8"
      "＝census E8=0 E9=0 dw=1（.rdata 0x6f9639a8 槽·r32 读回 0x6f165660）。")
    A("**主面②＝函数B 0x6f165700 own-body 全 SEQ（[0x6f165700,0x6f165793) 147B/43 条 ret8_cc sha "
      "6ded414c…093e·pre3＝c20800＝函数A 尾零垫紧邻·尾后 cc 13B→次体 0x6f1657a0）＝thiscall 双参"
      "（ecx=esi=this·[ebp+0xc]=arg2）＝**UDP recvfrom 收包回发面**＝帧 sub esp,0x5e0＋cookie 对 →门 "
      "arg2!=0→jne 0x6f165782 快速退→call 0x6f15f920（R264 sockaddr 32B 取取器·out [ebp-0x5d8]）→"
      "[ebp-0x5e0]=0x10 fromlen→push &fromlen/&from/0(flags)/0x5b4(1460·CDataStoreCache<1460> e0341 "
      "量纲)/&buf([ebp-0x5b8])/[esi+4]→call [0x6f94e93c]＝WS2_32!#17 recvfrom（from 缓冲 recvfrom 覆写"
      "＝实际对端址）→test eax/jle 0x6f165782 失败臂→成功 lea ecx,&from→[ebp-0x5dc]=0→push &from/&len0/"
      "eax(收到量)/&buf→mov ecx,esi→call 0x6f164180＝e0341 E22-④ 73B send 包装（arg4=&from 非空＝sendto"
      " 臂）＝**recvfrom→send 回发（echo/relay 半程）**→cookie epilogue→ret 8＝census E8=0 E9=0 dw=1"
      "（.rdata 0x6f9638a0 槽·r32 读回 0x6f165700）。")
    A("**站窗 join＝0x6f165723 before {568bf175668d8528faffff50} after {8d8520faffffc78520faffff} 双 join "
      "＝R264 PIN_ST_723 逐位恒等；站 off-in-B 0x23＝0x6f15f920 call 站（0x6f165723−0x6f165700）；R264 "
      "before 12B 起点 0x6f165717＝B off 0x17（push esi 站）＝非 B 起点（勘注核心钉）＝JOIN_920 复验 "
      "0x6f15f920 四重恒等（51B/16 条 sha 536f875d…c70f＝R264 既档）。")
    A("**新钉 0x6f15f3e0（函数A 接入投递靶）own-body 全 SEQ＝[0x6f15f3e0,0x6f15f3ff) 31B/12 条 ret0xc_cc "
      "sha e2a7771a…54dfd＝55/8bec 帧无 cookie→eax=[ebp+8]（对象）→6 push {0,0,[ebp+0x10]=arg3,&sa 域"
      " [eax+0x18]/[eax+0x14],arg2=[ebp+0xc]}→call 0x6f166ba0（e0341 既档 IOCP/OsTcp.cpp 投递头段·体级"
      "余段沿留）→pop ebp/ret 0xc＝三栈参投递包装＝own-body 就此闭合（12 条全转录）。")
    A("**WS2_32 槽谱＝0x6f94e96c=#1 accept／0x6f94e90c=#3 closesocket／0x6f94e91c=#6 getsockname／"
      "0x6f94e93c=#17 recvfrom＝Game.dll IAT 序号导入（import_slots 机读）＋序号名＝本机系统 ws2_32.dll "
      "静态导出表解析（辅助定性·机读非运行期）；#17 recvfrom 定谳纠正 sendto 直觉读法（6 参形 (s,buf,"
      "len,flags,from,fromlen*) 与 recvfrom 契约一致）。")
    A("沿留移交（R266 起·按需域窗）＝①.rdata 函数指针表带两槽 {0x6f9639a8→A·0x6f9638a0→B} 表头/RTTI/"
      "类名域窗（表形零在档·两槽前槽均 .data 域指针 0x6fa7377c/0x6fa73624 本窗已钉）＝②次体 0x6f1657a0 "
      "own-body 逐句（81B/31 条 ret8_cc extent 本窗已钉）＝③体带 0x6f165250..0x6f165660 12 件候选体"
      "（同构族带 29B×3/37B×3/3B stub×5 同 sha 族＋323B cc_wall 未闭合体 0x6f165460·120 条）＝④0x6f166ba0 "
      "体级余段（e0341 头段既档承原样）＝⑤R264 沿留②③④⑤承原样＝**R264 沿留移交①就此闭合（边界勘正＋"
      "双函数 own-body 全 SEQ＋WS2_32 槽谱＋f3e0 新钉落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕")
    A("")
    n_pass = sum(CHECKS)
    print("SELF-CHECK: %d/%d PASS" % (n_pass, len(CHECKS)))
    if FAILS:
        for f in FAILS:
            print("FAIL: " + f)
        sys.exit(1)
    print("SELF-CHECK ALL PASS")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    if not (args.write or args.check):
        ap.error("need --write or --check")
    main()
    text = NL.join(OUT) + NL
    if args.write:
        io.open(SUMMARY, "w", encoding="utf-8", newline="").write(text)
        h = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("wrote summary sha256 %s (%d B)" % (h, len(text.encode("utf-8"))))
    else:
        h1 = hashlib.sha256(text.encode("utf-8")).hexdigest()
        h2 = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("summary sha %s vs file %s" % (h1, h2))
        assert h1 == h2, "summary hash mismatch"
        print("summary hash MATCH")
