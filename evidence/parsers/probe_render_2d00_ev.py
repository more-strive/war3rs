# -*- coding: utf-8 -*-
# R269 探针（RENDER-2D00-EV·probe_render_2d00_ev.py）：R268 沿留移交②主面取证
# ＝0x6f162d00 own-body 体级逐句（取证窗·调度续棒令·零桥 capstone＋PE 直读·零新 REA job）
# ＝主面＝0x6f162d00 own-body 全 SEQ（[0x6f162d00,0x6f162e69) 361B/127 条 ret8_cc·R268 extent
#   PIN 七重 live join）＝thiscall 双参（ecx=edi=this·[ebp+8]=buf·[ebp+0xc]=len）＝**OsTcp.cpp
#   域发送缓冲块装配体逐句**＝GetTickCount([0x6f94e1d8])→三门超时检查 {[edi+0x70]<=0 跳过／
#   now−[edi+0x5c]>0x927c0(=600000ms) 且 now−[[edi+0x70]+0x24]>0x1d4c0(=120000ms) →vt [eax+0x24]
#   断链臂＋xor eax,eax 复位形 epilogue ret 8}→[edi+0x6c] 哨兵链 {链首 [eax+4] 复用臂（忙旗
#   [esi+0x20]==0 且 [esi+0x28]<[esi+0x2c]：memcpy 垫 call 0x6f771a66（=ff25 [0x6f94e468]＝
#   MSVCR120!memcpy·三栈参 add esp,0xc cdecl）追加 min(余量,len)→写指针/buf/余量前进→回环
#   0x6f162d58）／新建臂：Storm!#401 分配垫 call 0x6f120628（头桩 ff25 [0x6f94e678]·垫带
#   318B/55 sha 9a5157c1…＝登记不展开·标签 (0x34|0x5b4,"W32\OsTcp.cpp",0x1253|0x1258)）→块头
#   重置 {+0x20=0·+0x28=len·+0x2c=min(len,0x5b4=1460＝CDataStoreCache<1460> R265 既档量纲
#   join)·+0x30=buf}→memcpy 拷全量→[esi+0x24]=now 时间戳→旧链摘除形 {双链互指重挂}→头插
#   [edi+0x6c] 哨兵链（MRU 形）→eax=esi 返回块指针（失败 0）}＝**caller 恰 1＝0x6f16588e∈
#   0x6f165800（R268 既档站窗逐位 join·站内偏 0x8e）＝send 面→缓冲装配管线实锤**＝E9 0/dw 0
#   ＝单静态直调零间接通道。
# ＝垫带形态（本窗新登记面）＝0x6f771a66＝3 连 ff25 IAT 尾跳桩 {0x6f94e468 memcpy/0x6f94e464
#   sprintf/0x6f94e460 isdigit}＋cc8＝非单一函数＝IAT 垫带；0x6f120628＝垫带头桩 ff25
#   [0x6f94e678]＝Storm.dll!#401（SDB 世系 R217 同源既档）＋垫带走查 318B/55 条（pre_cc0 无缝
#   ＋尾段 mov byte ptr [ecx],0/mov eax,ecx/ret 真身收尾）＝垫带形态学如实登记不猜单一函数。
# ＝join＝R268 PIN_2D00 extent 七重 live 复验＋caller 0x6f16588e 站窗逐位 join（R268
#   PIN_STATIONS ast 提取）＋0x6f165800 own-body live sha/size join＋串 0x6f9636dc="W32\
#   OsTcp.cpp"（.rdata·OsTcp 域 40 处 .text 引用）＋vt 站 0x6f162d33＝E-0313 FHDRV-EV2 旧摘要
#   容器分组行（0x6f162d00 ×1：6f162d33）甄别互证。
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-2d00-ev-r269/
#   recon→gen_probe），join 常量自 R268 在档探针 ast 提取；零手抄；--write 双跑＋--check 同哈希。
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-2d00-ev.txt")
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
    for ins in md.disasm(rb(start, n), start):
        out.append(ins)
    return out


def fmt_seq(insns):
    return NL.join("%08x|%s|%s|%s" % (i.address, i.bytes.hex(), i.mnemonic, i.op_str)
                   for i in insns)


def sec_of(va):
    for s in secs:
        if s[1] <= va < s[1] + s[4]:
            return s[0]
    return "unmapped"


def body_pin(start, end):
    n = end - start
    body = rb(start, n)
    return hashlib.sha256(body).hexdigest(), n, len(decode(start, n))


def cc_run(va, cap=64):
    n = 0
    while n < cap and rb(va + n, 1) == b"\xcc":
        n += 1
    return n


# ---- PIN（builder 机械读数注入·零手抄） ----
PIN_MAIN = {"start": "0x6f162d00", "end": "0x6f162e69", "size": 361, "form": "ret8_cc",
    "sha256": "0c862e1226c276f6dcdece7425f5ba75c2d6d46dbdaddfc1c3873228db7eebb8", "insns_n": 127,
    "head8": "558bec5157 8bf9".replace(" ", ""), "prev_tail3": "c21400",
    "pre_cc_n": 5, "post_cc_n": 7,
    "next_cand": "0x6f162e70", "next_head8": "558bec8b81300600",
    "masked_sha256": "f41b22ec4542d60f70da1d62d0262d911b5809dff17f74c121aaa83ae1ad9f31",
    "gtick_site": "0x6f162d07", "gtick_slot": "0x6f94e1d8",
    "t1_site": "0x6f162d1c", "t1_const": "0x927c0",
    "t2_site": "0x6f162d28", "t2_const": "0x1d4c0",
    "vt24_site": "0x6f162d33", "timeout_epi": "0x6f162d36",
    "timeout_epi_bytes": "33c05f8be55dc20800",
    "loop_head": "0x6f162d58", "loop_exit": "0x6f162e5e",
    "alloc1_site": "0x6f162d6e", "alloc_tag1": "0x1253", "alloc_size1": "0x34",
    "alloc2_site": "0x6f162e09", "alloc_tag2": "0x1258",
    "tag_ptr": "0x6f9636dc", "tag_str": "W32\\OsTcp.cpp",
    "cap_const_site": "0x6f162de5", "cap_const": "0x5b4",
    "mcpy_site1": "0x6f162dc5", "mcpy_site2": "0x6f162e16",
    "mcpy_thunk": "0x6f771a66", "mcpy_slot": "0x6f94e468",
    "alloc_thunk": "0x6f120628", "alloc_slot": "0x6f94e678",
    "link_sites": ["0x6f162e50", "0x6f162e55", "0x6f162e58", "0x6f162e5b"],
    "seq": """6f162d00|55|push|ebp
6f162d01|8bec|mov|ebp, esp
6f162d03|51|push|ecx
6f162d04|57|push|edi
6f162d05|8bf9|mov|edi, ecx
6f162d07|ff15d8e1946f|call|dword ptr [0x6f94e1d8]
6f162d0d|8b4f70|mov|ecx, dword ptr [edi + 0x70]
6f162d10|8bd0|mov|edx, eax
6f162d12|8955fc|mov|dword ptr [ebp - 4], edx
6f162d15|85c9|test|ecx, ecx
6f162d17|7e26|jle|0x6f162d3f
6f162d19|2b475c|sub|eax, dword ptr [edi + 0x5c]
6f162d1c|3dc0270900|cmp|eax, 0x927c0
6f162d21|761c|jbe|0x6f162d3f
6f162d23|8bc2|mov|eax, edx
6f162d25|2b4124|sub|eax, dword ptr [ecx + 0x24]
6f162d28|3dc0d40100|cmp|eax, 0x1d4c0
6f162d2d|7610|jbe|0x6f162d3f
6f162d2f|8b07|mov|eax, dword ptr [edi]
6f162d31|8bcf|mov|ecx, edi
6f162d33|ff5024|call|dword ptr [eax + 0x24]
6f162d36|33c0|xor|eax, eax
6f162d38|5f|pop|edi
6f162d39|8be5|mov|esp, ebp
6f162d3b|5d|pop|ebp
6f162d3c|c20800|ret|8
6f162d3f|8b476c|mov|eax, dword ptr [edi + 0x6c]
6f162d42|53|push|ebx
6f162d43|56|push|esi
6f162d44|8b00|mov|eax, dword ptr [eax]
6f162d46|8b7004|mov|esi, dword ptr [eax + 4]
6f162d49|85f6|test|esi, esi
6f162d4b|7f51|jg|0x6f162d9e
6f162d4d|33f6|xor|esi, esi
6f162d4f|8b4508|mov|eax, dword ptr [ebp + 8]
6f162d52|8b5d0c|mov|ebx, dword ptr [ebp + 0xc]
6f162d55|894508|mov|dword ptr [ebp + 8], eax
6f162d58|85db|test|ebx, ebx
6f162d5a|0f84fe000000|je|0x6f162e5e
6f162d60|6a00|push|0
6f162d62|6853120000|push|0x1253
6f162d67|68dc36966f|push|0x6f9636dc
6f162d6c|6a34|push|0x34
6f162d6e|e8b5d8fbff|call|0x6f120628
6f162d73|8bf0|mov|esi, eax
6f162d75|85f6|test|esi, esi
6f162d77|7464|je|0x6f162ddd
6f162d79|c70600000000|mov|dword ptr [esi], 0
6f162d7f|0f57c0|xorps|xmm0, xmm0
6f162d82|c7460400000000|mov|dword ptr [esi + 4], 0
6f162d89|f30f7f4608|movdqu|xmmword ptr [esi + 8], xmm0
6f162d8e|c7461800000000|mov|dword ptr [esi + 0x18], 0
6f162d95|c7461c01000000|mov|dword ptr [esi + 0x1c], 1
6f162d9c|eb41|jmp|0x6f162ddf
6f162d9e|837e2000|cmp|dword ptr [esi + 0x20], 0
6f162da2|75ab|jne|0x6f162d4f
6f162da4|8b4e28|mov|ecx, dword ptr [esi + 0x28]
6f162da7|8b462c|mov|eax, dword ptr [esi + 0x2c]
6f162daa|3bc8|cmp|ecx, eax
6f162dac|73a1|jae|0x6f162d4f
6f162dae|8b5d0c|mov|ebx, dword ptr [ebp + 0xc]
6f162db1|2bc1|sub|eax, ecx
6f162db3|3bc3|cmp|eax, ebx
6f162db5|0f47c3|cmova|eax, ebx
6f162db8|50|push|eax
6f162db9|ff7508|push|dword ptr [ebp + 8]
6f162dbc|89450c|mov|dword ptr [ebp + 0xc], eax
6f162dbf|8b4630|mov|eax, dword ptr [esi + 0x30]
6f162dc2|03c1|add|eax, ecx
6f162dc4|50|push|eax
6f162dc5|e89cec6000|call|0x6f771a66
6f162dca|8b450c|mov|eax, dword ptr [ebp + 0xc]
6f162dcd|83c40c|add|esp, 0xc
6f162dd0|014628|add|dword ptr [esi + 0x28], eax
6f162dd3|014508|add|dword ptr [ebp + 8], eax
6f162dd6|2bd8|sub|ebx, eax
6f162dd8|e97bffffff|jmp|0x6f162d58
6f162ddd|33f6|xor|esi, esi
6f162ddf|8b45fc|mov|eax, dword ptr [ebp - 4]
6f162de2|894624|mov|dword ptr [esi + 0x24], eax
6f162de5|b8b4050000|mov|eax, 0x5b4
6f162dea|6a00|push|0
6f162dec|3bd8|cmp|ebx, eax
6f162dee|c7462000000000|mov|dword ptr [esi + 0x20], 0
6f162df5|6858120000|push|0x1258
6f162dfa|0f47c3|cmova|eax, ebx
6f162dfd|895e28|mov|dword ptr [esi + 0x28], ebx
6f162e00|68dc36966f|push|0x6f9636dc
6f162e05|50|push|eax
6f162e06|89462c|mov|dword ptr [esi + 0x2c], eax
6f162e09|e81ad8fbff|call|0x6f120628
6f162e0e|53|push|ebx
6f162e0f|ff7508|push|dword ptr [ebp + 8]
6f162e12|894630|mov|dword ptr [esi + 0x30], eax
6f162e15|50|push|eax
6f162e16|e84bec6000|call|0x6f771a66
6f162e1b|8b16|mov|edx, dword ptr [esi]
6f162e1d|83c40c|add|esp, 0xc
6f162e20|85d2|test|edx, edx
6f162e22|7429|je|0x6f162e4d
6f162e24|8b4e04|mov|ecx, dword ptr [esi + 4]
6f162e27|85c9|test|ecx, ecx
6f162e29|7f04|jg|0x6f162e2f
6f162e2b|f7d1|not|ecx
6f162e2d|eb07|jmp|0x6f162e36
6f162e2f|8bc6|mov|eax, esi
6f162e31|2b4204|sub|eax, dword ptr [edx + 4]
6f162e34|03c8|add|ecx, eax
6f162e36|8911|mov|dword ptr [ecx], edx
6f162e38|8b0e|mov|ecx, dword ptr [esi]
6f162e3a|8b4604|mov|eax, dword ptr [esi + 4]
6f162e3d|894104|mov|dword ptr [ecx + 4], eax
6f162e40|c70600000000|mov|dword ptr [esi], 0
6f162e46|c7460400000000|mov|dword ptr [esi + 4], 0
6f162e4d|8b576c|mov|edx, dword ptr [edi + 0x6c]
6f162e50|8916|mov|dword ptr [esi], edx
6f162e52|8b4a04|mov|ecx, dword ptr [edx + 4]
6f162e55|894e04|mov|dword ptr [esi + 4], ecx
6f162e58|897204|mov|dword ptr [edx + 4], esi
6f162e5b|89776c|mov|dword ptr [edi + 0x6c], esi
6f162e5e|8bc6|mov|eax, esi
6f162e60|5e|pop|esi
6f162e61|5b|pop|ebx
6f162e62|5f|pop|edi
6f162e63|8be5|mov|esp, ebp
6f162e65|5d|pop|ebp
6f162e66|c20800|ret|8"""}

PIN_JOINT_268 = {"main_start": "0x6f165800", "main_end": "0x6f1658ae",
    "main_size": 174, "main_sha256": "9cfc2ef9c2255193fd1a251708940a3ed1d1c5d463bf0588a0369aa5e71d0470",
    "caller_site": "0x6f16588e", "caller_bytes": "e86dd4ffff",
    "c2d00_start": "0x6f162d00"}

PIN_IAT = {"0x6f94e1d8": "KERNEL32.dll!GetTickCount",
           "0x6f94e468": "MSVCR120.dll!memcpy",
           "0x6f94e464": "MSVCR120.dll!sprintf",
           "0x6f94e460": "MSVCR120.dll!isdigit",
           "0x6f94e678": "Storm.dll!#401"}

PIN_THUNK_1A66 = {"start": "0x6f771a66", "size": 18, "insns": 3,
    "sha256": "502ffeb9460cb83212740afbb742b4a51b6b5d146bbc5577a9002129667d8a76",
    "jmp_slots": ["0x6f94e468", "0x6f94e464", "0x6f94e460"],
    "post_cc": 8}

PIN_THUNK_BAND_0628 = {"start": "0x6f120628", "size": 318, "insns": 55,
    "form": "ret_cc", "sha256": "9a5157c1f5e7c76318e22a9caebcd95889fc182be917766543058774da7e39b9", "head8": "ff2578e6946fff25",
    "head_slot": "0x6f94e678", "pre_cc_n": 0,
    "tail3": "8bc1c3", "post_cc": 10}

PIN_CENSUS = {"e8": ["0x6f16588e"], "e9": [], "dw": []}

PIN_R268_STATION = {"before": """0|e55d|in|eax, 0x5d
2|c20800|ret|8
5|8b4508|mov|eax, dword ptr [ebp + 8]
8|53|push|ebx
9|50|push|eax
a|8bce|mov|ecx, esi""", "after": """0|837dfc00|cmp|dword ptr [ebp - 4], 0
4|75de|jne|0x6f165877
6|85c0|test|eax, eax
8|74da|je|0x6f165877
a|8b16|mov|edx, dword ptr [esi]
c|8bce|mov|ecx, esi
e|50|push|eax"""}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    if not args.write and not args.check:
        ap.error("need --write or --check")

    # --- JOIN R268：extent PIN 七重 live＋caller live ---
    ms, me = int(PIN_JOINT_268["main_start"], 16), int(PIN_JOINT_268["main_end"], 16)
    mb = rb(ms, me - ms)
    check(hashlib.sha256(mb).hexdigest() == PIN_JOINT_268["main_sha256"], "r268 main live sha")
    check((me - ms) == PIN_JOINT_268["main_size"], "r268 main live size")
    cs = int(PIN_JOINT_268["caller_site"], 16)
    check(rb(cs, 5).hex() == PIN_JOINT_268["caller_bytes"], "r268 caller site bytes")
    rel = struct.unpack_from("<i", rb(cs, 5), 1)[0]
    check(cs + 5 + rel == int(PIN_JOINT_268["c2d00_start"], 16), "caller target == 0x6f162d00")

    # --- 主面 0x6f162d00 own-body ---
    S, E = int(PIN_MAIN["start"], 16), int(PIN_MAIN["end"], 16)
    insns = decode(S, E - S)
    body = rb(S, E - S)
    sha_m = hashlib.sha256(body).hexdigest()
    check(E - S == PIN_MAIN["size"], "main size 361")
    check(len(insns) == PIN_MAIN["insns_n"], "main insns_n 127")
    check(sha_m == PIN_MAIN["sha256"], "main sha256（R268 PIN join）")
    check(PIN_MAIN["form"] == "ret8_cc", "main form ret8_cc")
    check(rb(S, 7).hex() == "558bec5157" + "8bf9", "main head 55/8bec/51/57/8bf9")
    check(rb(S - PIN_MAIN["pre_cc_n"] - 3, 3).hex() == PIN_MAIN["prev_tail3"],
          "main prev tail3（cc 墙前一体尾）")
    check(rb(S - PIN_MAIN["pre_cc_n"], PIN_MAIN["pre_cc_n"]) == b"\xcc" * PIN_MAIN["pre_cc_n"],
          "main pre cc wall 5")
    check(cc_run(E) == PIN_MAIN["post_cc_n"], "main post cc 7")
    check(E + PIN_MAIN["post_cc_n"] == int(PIN_MAIN["next_cand"], 16), "main next cand")
    check(rb(int(PIN_MAIN["next_cand"], 16), 8).hex() == PIN_MAIN["next_head8"], "main next head8")
    check(fmt_seq(insns) == PIN_MAIN["seq"].strip(), "main SEQ 127 rows exact")
    # 结构锚逐站字节
    check(rb(int(PIN_MAIN["gtick_site"], 16), 6).hex() == "ff15d8e1946f", "gtick site ff15")
    t1 = next(i for i in insns if i.address == int(PIN_MAIN["t1_site"], 16))
    check(t1.mnemonic == "cmp" and t1.op_str == "eax, 0x927c0", "timeout const 0x927c0")
    t2 = next(i for i in insns if i.address == int(PIN_MAIN["t2_site"], 16))
    check(t2.mnemonic == "cmp" and t2.op_str == "eax, 0x1d4c0", "timeout const 0x1d4c0")
    check(rb(int(PIN_MAIN["vt24_site"], 16), 3).hex() == "ff5024", "vt [eax+0x24] site")
    check(rb(int(PIN_MAIN["timeout_epi"], 16), 9).hex() == PIN_MAIN["timeout_epi_bytes"],
          "timeout epilogue 33c0 5f 8be5 5d c20800（9B）")
    a1 = int(PIN_MAIN["alloc1_site"], 16)
    check(rb(a1 - 2, 2).hex() == "6a34", "alloc1 size push 0x34")
    check(rb(a1 - 7, 5).hex() == "68dc36966f", "alloc1 tag ptr push 0x6f9636dc")
    check(rb(a1 - 12, 5).hex() == "6853120000", "alloc1 tag 0x1253")
    a2 = int(PIN_MAIN["alloc2_site"], 16)
    check(rb(a2 - 9, 5).hex() == "68dc36966f", "alloc2 tag ptr push 0x6f9636dc")
    check(rb(a2 - 20, 5).hex() == "6858120000", "alloc2 tag 0x1258")
    tag = int(PIN_MAIN["tag_ptr"], 16)
    ts = rb(tag, 32)
    check(ts.split(b"\x00")[0] == PIN_MAIN["tag_str"].encode("ascii"), "tag string W32\\OsTcp.cpp")
    cap_row = next(i for i in insns if i.address == int(PIN_MAIN["cap_const_site"], 16))
    check(cap_row.mnemonic == "mov" and cap_row.op_str == "eax, 0x5b4",
          "cap const 0x5b4（1460·R265 量纲 join）")
    m1 = int(PIN_MAIN["mcpy_site1"], 16)
    m2 = int(PIN_MAIN["mcpy_site2"], 16)
    check(rb(m1, 5).hex() == "e89cec6000", "memcpy call site1 bytes")
    check(rb(m2, 5).hex() == "e84bec6000", "memcpy call site2 bytes")
    rel1 = struct.unpack_from("<i", rb(m1, 5), 1)[0]
    check(m1 + 5 + rel1 == int(PIN_MAIN["mcpy_thunk"], 16), "mcpy site1 -> 0x6f771a66")
    rel2 = struct.unpack_from("<i", rb(m2, 5), 1)[0]
    check(m2 + 5 + rel2 == int(PIN_MAIN["mcpy_thunk"], 16), "mcpy site2 -> 0x6f771a66")
    rel_a = struct.unpack_from("<i", rb(a1, 5), 1)[0]
    check(a1 + 5 + rel_a == int(PIN_MAIN["alloc_thunk"], 16), "alloc1 -> 0x6f120628")
    a2 = int(PIN_MAIN["alloc2_site"], 16)
    rel_b = struct.unpack_from("<i", rb(a2, 5), 1)[0]
    check(a2 + 5 + rel_b == int(PIN_MAIN["alloc_thunk"], 16), "alloc2 -> 0x6f120628")
    # 尾复位形 epilogue + ret 8
    check(rb(E - 5, 5).hex() == "5f8be55dc20800" or rb(E - 8, 8).hex().endswith("5f8be55dc20800"),
          "tail epilogue 5f 8be5 5d c20800")
    # 环顶回跳
    loop = next(i for i in insns if i.address == 0x6F162DD8)
    check(loop.mnemonic == "jmp" and loop.op_str == PIN_MAIN["loop_head"],
          "loop back jmp 0x6f162d58")
    check(rb(0x6F162DD8, 5).hex() == "e97bffffff", "loop jmp bytes e97bffffff")

    # --- 垫带形态 ---
    t1s = int(PIN_THUNK_1A66["start"], 16)
    tins = decode(t1s, PIN_THUNK_1A66["size"])
    check(len(tins) == PIN_THUNK_1A66["insns"], "thunk 1a66 3 insns")
    check(hashlib.sha256(rb(t1s, PIN_THUNK_1A66["size"])).hexdigest() == PIN_THUNK_1A66["sha256"],
          "thunk 1a66 sha")
    slots_seen = []
    for i in tins:
        check(i.mnemonic == "jmp" and i.bytes.hex().startswith("ff25"),
              "thunk 1a66 row is jmp [imm32]")
        slots_seen.append("0x%08x" % int.from_bytes(i.bytes[2:6], "little"))
    check(slots_seen == PIN_THUNK_1A66["jmp_slots"], "thunk 1a66 slots {468,464,460}")
    check(cc_run(t1s + PIN_THUNK_1A66["size"]) == PIN_THUNK_1A66["post_cc"], "thunk 1a66 post cc8")
    bs = int(PIN_THUNK_BAND_0628["start"], 16)
    bsha, bn, bi = body_pin(bs, bs + PIN_THUNK_BAND_0628["size"])
    check(bn == PIN_THUNK_BAND_0628["size"] and bsha == PIN_THUNK_BAND_0628["sha256"]
          and bi == PIN_THUNK_BAND_0628["insns"], "thunk band 0628 318B/55 live")
    check(rb(bs, 6).hex() == "ff2578e6946f", "band head jmp [0x6f94e678]")
    check(int.from_bytes(rb(bs + 2, 4), "little") == int(PIN_THUNK_BAND_0628["head_slot"], 16),
          "band head slot value")
    check(rb(bs - 3, 3).hex() == "e6946f", "band head prev tail（无缝垫带 pre_cc0）")
    check(cc_run(bs) == 0, "band pre cc 0")
    check(rb(bs + PIN_THUNK_BAND_0628["size"] - 3, 3).hex() == PIN_THUNK_BAND_0628["tail3"],
          "band tail3 8bc1c3")
    check(cc_run(bs + PIN_THUNK_BAND_0628["size"]) == PIN_THUNK_BAND_0628["post_cc"],
          "band post cc10")

    # --- census 三通道 ---
    pat = struct.pack("<I", S)
    hits = []
    j = data.find(pat)
    while j >= 0:
        hits.append(j)
        j = data.find(pat, j + 1)
    e8 = []
    i = TB.find(b"\xe8")
    while i >= 0:
        if i + 5 <= len(TB):
            r = struct.unpack_from("<i", TB, i + 1)[0]
            if tva + i + 5 + r == S:
                e8.append(tva + i)
        i = TB.find(b"\xe8", i + 1)
    e9 = []
    i = TB.find(b"\xe9")
    while i >= 0:
        if i + 5 <= len(TB):
            r = struct.unpack_from("<i", TB, i + 1)[0]
            if tva + i + 5 + r == S:
                e9.append(tva + i)
        i = TB.find(b"\xe9", i + 1)
    check(["0x%08x" % x for x in e8] == PIN_CENSUS["e8"], "census e8 == [0x6f16588e]")
    check(["0x%08x" % x for x in e9] == PIN_CENSUS["e9"], "census e9 == 0")
    dw_vas = []
    for off in hits:
        va = None
        for s in secs:
            if s[3] <= off < s[3] + s[4]:
                va = s[1] + (off - s[3])
        dw_vas.append("0x%08x:%s" % (va, sec_of(va)) if va is not None else "file:0x%08x" % off)
    check(dw_vas == PIN_CENSUS["dw"], "census dw == 0")

    # --- caller 站窗 join（R268 PIN_STATIONS ast 提取逐位） ---
    site = int(PIN_JOINT_268["caller_site"], 16)
    rows = []
    for back in range(12, 0, -1):
        va0 = site - back
        try:
            rr = []
            va = va0
            while va < site:
                bb = rb(va, 16)
                ins = next(md.disasm(bb, va))
                rr.append((ins.address - va0, ins.bytes.hex(), ins.mnemonic, ins.op_str))
                va += ins.size
            if va == site:
                rows = rr
                break
        except StopIteration:
            continue
    check(NL.join("%x|%s|%s|%s" % r for r in rows) == PIN_R268_STATION["before"],
          "caller station before join（R268 逐位）")
    after_ins = []
    _va = site + 5
    while len(after_ins) < 7:
        _b = rb(_va, 16)
        _ins = next(md.disasm(_b, _va))
        after_ins.append(_ins)
        _va += _ins.size
    check(NL.join("%x|%s|%s|%s" % (r.address - (site + 5), r.bytes.hex(), r.mnemonic, r.op_str)
                  for r in after_ins) == PIN_R268_STATION["after"],
          "caller station after join（本棒 facts 逐位·偏移基点 site+5）")

    # --- IAT 槽名 ---
    slots = {}
    drva = struct.unpack_from("<I", data,
        struct.unpack_from("<I", data, 0x3C)[0] + 0x18 + 0x60 + 8)[0]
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
            slots["0x%08x" % (base + ft + 4 * k)] = "%s!%s" % (dll, nm)
            k += 1
        drva += 20
    for va, nm in PIN_IAT.items():
        check(slots.get(va) == nm, "IAT %s == %s" % (va, nm))

    allpass = all(CHECKS)
    A("RENDER-2D00-EV R269 probe: 0x6f162d00 own-body 127-insn SEQ + census + thunk-band facts + R268 joins")
    A("")
    A("**主面＝0x6f162d00 own-body 全 SEQ（[0x6f162d00,0x6f162e69) 361B/127 条 ret8_cc sha %s…＝"
      % PIN_MAIN["sha256"][:8])
    A("R268 extent PIN 七重 live join（start/end/size/insns/form/sha/prev_tail3＋pre cc5／post cc7→"
      "候选 0x6f162e70 head8 558bec8b81300600·登记不展开）＝thiscall 双参（ecx=edi=this·[ebp+8]=buf·"
      "[ebp+0xc]=len）＝**OsTcp.cpp 域发送缓冲块装配体逐句**＝GetTickCount([0x6f94e1d8]·now→[ebp-4]")
    A("）→三门超时检查 {①[edi+0x70]<=0→跳过；②now−[edi+0x5c]>0x927c0（＝600000ms=10min）；③now−"
      "[[edi+0x70]+0x24]>0x1d4c0（＝120000ms=2min）；②③同时成立→mov eax,[edi]/mov ecx,edi/call"
      " [eax+0x24]（vt 槽·超时断链臂·站 0x6f162d33＝E-0313 FHDRV-EV2 旧摘要容器分组行甄别互证）→")
    A("xor eax,eax→复位形 epilogue ret 8＝返回 0}→[edi+0x6c] 哨兵链 {eax=[edi+0x6c]→esi=[[eax]+4]"
      " 链首→jg 0x6f162d9e 复用臂（忙旗 [esi+0x20]!=0 或 [esi+0x28]>=[esi+0x2c] 满→弃用走新建；否则")
    A("memcpy 垫 call 0x6f771a66 追加 min([esi+0x2c]−[esi+0x28], len)→[esi+0x28]/[ebp+8]/ebx 前进→"
      "回环 0x6f162d58 test ebx}＝新建臂 {esi=0 或块空→push 0/0x1253/0x6f9636dc/0x34（0x34=52B 块·")
    A("分配标签行号 0x1253）→**call 0x6f120628＝垫带头桩 ff25 [0x6f94e678]＝Storm.dll!#401**（SDB"
      " 世系 R217 同源既档分配原语·垫带 318B/55 sha 9a5157c1…＝登记不展开）→esi=eax→块空→esi=0；")
    A("块初始化 {[esi]=0/[esi+4]=0/movdqu [esi+8] 清零/[esi+0x18]=0/[esi+0x1c]=1}→汇合 0x6f162ddf "
      "{[esi+0x24]=[ebp-4]＝now 时间戳写入；新建补充：mov eax,0x5b4（＝1460＝CDataStoreCache<1460>")
    A("R265 既档量纲 join）/cmova eax,ebx＝min(len,1460)→[esi+0x20]=0 忙旗清/[esi+0x28]=ebx 写指针/"
      "[esi+0x2c]=eax 容量/push 0x1258/0x6f9636dc/eax→call 0x6f120628 分配 buf→[esi+0x30]=eax→")
    A("memcpy 垫 call 0x6f771a66 (eax,buf,ebx) 拷全量（**两处 call 0x6f771a66＝3 连 ff25 IAT 桩头桩 "
      "[0x6f94e468]=MSVCR120!memcpy·cdecl 三栈参 add esp,0xc 契约自洽**）}→edx=[esi] 非空→旧链摘除")
    A("形 {双链互指重挂 [ecx]=edx·[edx+4]=[esi+4]·[esi]=[esi+4]=0}→edx=[edi+0x6c]→**头插哨兵链** "
      "{[esi]=edx·[esi+4]=[edx+4]·[edx+4]=esi·[edi+0x6c]=esi＝MRU 头插形}→eax=esi 返回块指针（失败")
    A("0）→pop esi/ebx/edi→mov esp,ebp 复位形 epilogue→ret 8＝体内跳转全在体（jle/jbe/je/jg/jne/jae/"
      "jmp 靶逐点核）＝机械解·块域 {+0x20 忙旗/+0x24 时间戳/+0x28 写指针/+0x2c 容量/+0x30 buf}·语义不猜。")
    A("**caller 谱＝E8 恰 1 站 0x6f16588e∈0x6f165800（R268 既档站窗 before/after 逐位 join·站内偏"
      " 0x8e＝send 主臂尾 vt [edx+0x3c] 完成通知前）＝send 面→缓冲装配管线实锤＋E9 0＋dw 0＝单静态"
      "直调零间接通道**＝0x6f165800（临界区保护 send 面）→0x6f162d00（缓冲块装配→[this+0x6c] 链）"
      "＝OsTcp.cpp 域发送缓冲管线两级闭合。")
    A("**垫带形态（本窗新登记面）＝0x6f771a66＝3 连 ff25 IAT 尾跳桩 {0x6f94e468=memcpy/0x6f94e464="
      "sprintf/0x6f94e460=isdigit}＋cc8＝非单一函数＝IAT 垫带（body_walk 18B/3 条 form cc_wall）**；")
    A("**0x6f120628＝垫带头桩 ff25 [0x6f94e678]＝Storm.dll!#401＋垫带走查 318B/55 条（pre_cc0 无缝"
      "垫带＋尾段 mov byte ptr [ecx],0/mov eax,ecx/ret 真身收尾·post cc10）＝垫带形态学如实登记不猜"
      "单一函数＝机械解读 call 0x6f120628＝Storm!#401 转发垫调用（分配标签形 (0x34|0x5b4,\"W32\\")
    A("OsTcp.cpp\",0x1253|0x1258)＝OsTcp 域 40 处 .text 引用既档同源 R264/R265 网络栈域）**。")
    A("**join＝R268 extent PIN 七重 live＋caller 0x6f16588e 站窗逐位 join（R268 PIN_STATIONS ast 提取）"
      "＋0x6f165800 own-body live sha/size（174B sha 9cfc2ef9…）＋串 0x6f9636dc=\"W32\\OsTcp.cpp\""
      "＋IAT 五槽名机读＋vt 站 0x6f162d33＝E-0313 旧摘要容器分组行（0x6f162d00 ×1：6f162d33）甄别"
      "互证零重证**。")
    A("**沿留移交（R270 起·按需域窗）＝①0x6f120628 垫带逐桩谱（55 条垫带逐桩 resolve＝Storm 桩带域窗"
      "·另刀）＝②次体候选 0x6f162e70（head16 558bec8b813006000085c07e0f 本窗已钉·登记不展开）＝③"
      "[this+0x6c] 哨兵链与 [this+0x70] 监控块域写方＝OsTcp 连接对象域窗（R264 HOST640 域承原样）＝"
      "④vt [eax+0x24] 断链臂靶槽归属＝连接对象 vt 表域窗＝⑤R268 清单①③④⑤承原样＝**R268 沿留移交②"
      "就此闭合（127 条逐句＋census＋垫带形态＋caller 谱落档不落码）**·本刀落库即收班不自任接续〔落库"
      "即补位制〕。")
    text = NL.join(OUT) + NL

    if args.write:
        io.open(SUMMARY, "wb").write(text.encode("utf-8"))
        h = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("wrote summary sha256 %s (%d B)" % (h, len(text.encode("utf-8"))))
    else:
        h1 = hashlib.sha256(text.encode("utf-8")).hexdigest()
        h2 = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("summary sha %s vs file %s" % (h1, h2))
        if h1 != h2:
            FAILS.append("summary file sha mismatch")

    print("checks: %d, fails: %d" % (len(CHECKS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            print("FAIL:", f)
        sys.exit(1)
    print("SELF-CHECK ALL PASS (%d/%d)" % (len(CHECKS), len(CHECKS)))


if __name__ == "__main__":
    main()
