# -*- coding: utf-8 -*-
# R267 探针（RENDER-O540-EV·probe_render_o540_ev.py）：R266 沿留移交②主面取证
# ＝0x6f160540 own-body 体级逐句（取证窗·零桥 capstone＋PE 直读·零新 REA job）
# ＝主面＝0x6f160540 own-body 全 SEQ（[0x6f160540,0x6f16060d) 205B/83 条 ret8_cc）＝thiscall 双参
#   （ecx=this·[ebp+8]=arg1·[ebp+0xc]=arg2）＝**OsTcp.cpp TCP 域缓冲附加面逐句**（分配标签
#   0x6f9636dc="W32\\OsTcp.cpp" 机读 cstr·e0341 OsTcp 域 join）：帧→双重解引用域链
#   eax=[[this+0x78]]→esi=[eax+4]→门 test/jle→复用支路（节点域 +0x14/+0x18 读数·cmova
#   min(余量,arg2)·memcpy 0x6f771a66 跳转垫→MSVCR120!memcpy〔e0046 既档 join〕）→汇合门
#   test ebx/je（arg2==0→快速退）→分配支路（call 0x6f162f80 thiscall〔本窗新钉 extent〕→节点域
#   写 +0x10/+0x14·memcpy 二站）→链域（edx=[esi+0x74]+节点·空槽门）→双链摘除形〔机械形不猜语义〕
#   →头插形（[esi+0x78] 头域换写）→尾站 call 0x6f1632e0（引用级登记不展开〔任务书④〕）→epilogue
#   ret 8。体内零 ff15/ff25（IAT 直接引用零·机械扫描）＝三直调全静态 e8。
# ＝census 三通道 E8=2/E9=0/dw=0＝双站直接调用·零间引用：R266 委托站 0x6f1657c9∈0x6f1657a0 既档
#   ＋新站 0x6f1633fb 宿主 0x6f163350 extent PIN（本窗新钉·206B/75 条 ret20_cc·prewall 5B/
#   postcc 2B→次体候选 0x6f163420＝e0341 FUN_6f163420 LOOP 泵既档 join）＝宿主形态＝双对象
#   分配（0x6f120628×2·标签对 0xb33/0xb39）＋构造对 0x6f15ac40×2＋互链写 [esi+0x68]/[edi+0x68]
#   ＋EnterCriticalSection(this+0x28)→双门非零→委托（栈序 arg2 先 arg1 后＝R266 站同谱）→
#   LeaveCriticalSection 同槽→0x6f15f970×2→ret 0x14〔宿主 own-body 逐句沿留另刀〕。
# ＝join＝R266 注记五十二四重 live 复验（PIN_MAIN 0x6f1657a0＋PIN_C540＝本面 extent＋PIN_CALL_SITE
#   ＋PIN_CENSUS 三通道零漂移）＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder
#   .local/render-o540-ev-r267/recon→gen_probe），join 常量自 R266 在档探针 ast 提取；零手抄；
#   --write 双跑＋--check 复跑同哈希。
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-o540-ev.txt")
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
    return list(md.disasm(rb(start, n), start))


def fmt_seq(insns):
    return NL.join("%08x|%s|%s|%s" % (i.address, i.bytes.hex(), i.mnemonic, i.op_str)
                   for i in insns)


def sec_of(va):
    for s in secs:
        if s[1] <= va < s[1] + s[4]:
            return s[0]
    return "unmapped"


def body_pin(start, end, form):
    n = end - start
    body = rb(start, n)
    return hashlib.sha256(body).hexdigest(), n, len(decode(start, n))


# ---- PIN（builder 机械读数注入·零手抄） ----
PIN_MAIN = {
    "start": "0x6f160540",
    "end": "0x6f16060d",
    "size": 205,
    "form": "ret8_cc",
    "sha256": "956fe53cc343d72c91e7df86dd406aae3796351e042490a89dcb7a96ba4a1065",
    "insns_n": 83,
    "head8": "558bec518b417853",
    "pre4": "5dc20400",
    "post_cc_n": 3,
    "next_body_cand": "0x6f160610",
    "next_body_head8": "6affff31ff1560e2",
    "epi": {"va": "0x6f160604", "bytes": "5f5e5b8be55dc20800"},
    "iat_refs": 0
}

PIN_MAIN_SEQ = """6f160540|55|push|ebp
6f160541|8bec|mov|ebp, esp
6f160543|51|push|ecx
6f160544|8b4178|mov|eax, dword ptr [ecx + 0x78]
6f160547|53|push|ebx
6f160548|56|push|esi
6f160549|57|push|edi
6f16054a|8b00|mov|eax, dword ptr [eax]
6f16054c|894dfc|mov|dword ptr [ebp - 4], ecx
6f16054f|8b7004|mov|esi, dword ptr [eax + 4]
6f160552|85f6|test|esi, esi
6f160554|7e30|jle|0x6f160586
6f160556|8b4614|mov|eax, dword ptr [esi + 0x14]
6f160559|8b7e18|mov|edi, dword ptr [esi + 0x18]
6f16055c|3bc7|cmp|eax, edi
6f16055e|7326|jae|0x6f160586
6f160560|8b5d0c|mov|ebx, dword ptr [ebp + 0xc]
6f160563|2bf8|sub|edi, eax
6f160565|3bfb|cmp|edi, ebx
6f160567|0f47fb|cmova|edi, ebx
6f16056a|83c01c|add|eax, 0x1c
6f16056d|57|push|edi
6f16056e|ff7508|push|dword ptr [ebp + 8]
6f160571|03c6|add|eax, esi
6f160573|50|push|eax
6f160574|e8ed146100|call|0x6f771a66
6f160579|017e14|add|dword ptr [esi + 0x14], edi
6f16057c|83c40c|add|esp, 0xc
6f16057f|017d08|add|dword ptr [ebp + 8], edi
6f160582|2bdf|sub|ebx, edi
6f160584|eb03|jmp|0x6f160589
6f160586|8b5d0c|mov|ebx, dword ptr [ebp + 0xc]
6f160589|8b7d08|mov|edi, dword ptr [ebp + 8]
6f16058c|85db|test|ebx, ebx
6f16058e|7474|je|0x6f160604
6f160590|8b75fc|mov|esi, dword ptr [ebp - 4]
6f160593|53|push|ebx
6f160594|8b4e60|mov|ecx, dword ptr [esi + 0x60]
6f160597|e8e4290000|call|0x6f162f80
6f16059c|53|push|ebx
6f16059d|57|push|edi
6f16059e|894508|mov|dword ptr [ebp + 8], eax
6f1605a1|8d481c|lea|ecx, [eax + 0x1c]
6f1605a4|897010|mov|dword ptr [eax + 0x10], esi
6f1605a7|51|push|ecx
6f1605a8|895814|mov|dword ptr [eax + 0x14], ebx
6f1605ab|e8b6146100|call|0x6f771a66
6f1605b0|8b5674|mov|edx, dword ptr [esi + 0x74]
6f1605b3|83c40c|add|esp, 0xc
6f1605b6|8b7d08|mov|edi, dword ptr [ebp + 8]
6f1605b9|03d7|add|edx, edi
6f1605bb|8b1a|mov|ebx, dword ptr [edx]
6f1605bd|85db|test|ebx, ebx
6f1605bf|7429|je|0x6f1605ea
6f1605c1|8b4a04|mov|ecx, dword ptr [edx + 4]
6f1605c4|85c9|test|ecx, ecx
6f1605c6|7f04|jg|0x6f1605cc
6f1605c8|f7d1|not|ecx
6f1605ca|eb07|jmp|0x6f1605d3
6f1605cc|8bc2|mov|eax, edx
6f1605ce|2b4304|sub|eax, dword ptr [ebx + 4]
6f1605d1|03c8|add|ecx, eax
6f1605d3|8919|mov|dword ptr [ecx], ebx
6f1605d5|8b0a|mov|ecx, dword ptr [edx]
6f1605d7|8b4204|mov|eax, dword ptr [edx + 4]
6f1605da|894104|mov|dword ptr [ecx + 4], eax
6f1605dd|c70200000000|mov|dword ptr [edx], 0
6f1605e3|c7420400000000|mov|dword ptr [edx + 4], 0
6f1605ea|8b4e78|mov|ecx, dword ptr [esi + 0x78]
6f1605ed|890a|mov|dword ptr [edx], ecx
6f1605ef|57|push|edi
6f1605f0|8b4104|mov|eax, dword ptr [ecx + 4]
6f1605f3|894204|mov|dword ptr [edx + 4], eax
6f1605f6|897904|mov|dword ptr [ecx + 4], edi
6f1605f9|895678|mov|dword ptr [esi + 0x78], edx
6f1605fc|8b4e60|mov|ecx, dword ptr [esi + 0x60]
6f1605ff|e8dc2c0000|call|0x6f1632e0
6f160604|5f|pop|edi
6f160605|5e|pop|esi
6f160606|5b|pop|ebx
6f160607|8be5|mov|esp, ebp
6f160609|5d|pop|ebp
6f16060a|c20800|ret|8"""

PIN_JOIN_V7A0 = {
    "start": "0x6f1657a0",
    "end": "0x6f1657f1",
    "size": 81,
    "form": "ret8_cc",
    "sha256": "06aab8db470e8af03affd728fe76c273aa5730ab97df2750c99fa47d87feec31",
    "insns_n": 31
}

PIN_JOIN_C540 = {
    "start": "0x6f160540",
    "end": "0x6f16060d",
    "size": 205,
    "form": "ret8_cc",
    "sha256": "956fe53cc343d72c91e7df86dd406aae3796351e042490a89dcb7a96ba4a1065",
    "insns_n": 83,
    "pre4": "5dc20400",
    "post4": "cccccc6a",
    "head8": "558bec518b417853"
}

PIN_JOIN_CALL_SITE = {
    "va": "0x6f1657c9",
    "bytes": "e872adffff",
    "target": "0x6f160540"
}

PIN_JOIN_V7A0_CENSUS = {
    "e8": 0,
    "e9": 0,
    "dw": 1,
    "slot": "0x6f9637f0"
}

PIN_CENSUS = {
    "e8": ["0x6f1633fb", "0x6f1657c9"],
    "e9_n": 0,
    "dw_n": 0
}

PIN_HOST = {
    "start": "0x6f163350",
    "end": "0x6f16341e",
    "size": 206,
    "form": "ret20_cc",
    "sha256": "5aa5f6c5a5a392f47df1c598f0cf7aff217e7d98cfe6e54c9445de3e0b72469c",
    "insns_n": 75,
    "head8": "558bec83ec205356",
    "pre_ccwall_n": 5,
    "prev_tail6": "ff1580e2946f",
    "post_cc_n": 2,
    "next_body_cand": "0x6f163420",
    "next_body_head8": "558bec6aff6830a9",
    "site": {"va": "0x6f1633fb", "off": 171, "bytes": "e840d1ffff", "before": "108b451885c0740950518bce", "after": "53ff1584e2946f8b", "push_arg2": "50", "push_arg1": "51", "gate1_je": "7410", "gate2_je": "7409", "gate_target": "0x6f163400"},
    "cs_enter": {"va": "0x6f1633cf", "bytes": "ff1580e2946f", "slot": "0x6f94e280"},
    "cs_leave": {"va": "0x6f163401", "bytes": "ff1584e2946f", "slot": "0x6f94e284"},
    "link_writes": {"esi68_edi": "897e68", "edi68_esi": "897768"},
    "tag_pushes": {"b33": "68330b0000", "b39": "68390b0000", "n638": "6838060000", "tag_a": "68dc36966f", "tag_b": "68dc36966f"}
}

PIN_HOST_CALLS = [
    {"va": "0x6f163379", "bytes": "e8aad2fbff", "target": "0x6f120628"},
    {"va": "0x6f16338e", "bytes": "e8ad78ffff", "target": "0x6f15ac40"},
    {"va": "0x6f1633aa", "bytes": "e879d2fbff", "target": "0x6f120628"},
    {"va": "0x6f1633c0", "bytes": "e87b78ffff", "target": "0x6f15ac40"},
    {"va": "0x6f1633d7", "bytes": "e814deffff", "target": "0x6f1611f0"},
    {"va": "0x6f1633e1", "bytes": "e80adeffff", "target": "0x6f1611f0"},
    {"va": "0x6f1633fb", "bytes": "e840d1ffff", "target": "0x6f160540"},
    {"va": "0x6f163409", "bytes": "e862c5ffff", "target": "0x6f15f970"},
    {"va": "0x6f163410", "bytes": "e85bc5ffff", "target": "0x6f15f970"}
]

PIN_ALLOC = {
    "start": "0x6f162f80",
    "end": "0x6f162ff5",
    "size": 117,
    "form": "ret4_cc",
    "sha256": "50ec8fb4b7e07076ca048ff09f15ea929fbb4c60369677441122f425964075bd",
    "insns_n": 40,
    "head8": "558bec8b4508563d",
    "head16": "558bec8b4508563db405000077178b71",
    "pre4": "8be55dc3",
    "post_cc_n": 11,
    "next_body_cand": "0x6f163000",
    "next_body_head8": "558bec8b4508ff70"
}

PIN_ALLOC_CALLS = [
    {"va": "0x6f162f99", "bytes": "e8c24c0000", "target": "0x6f167c60"},
    {"va": "0x6f162fbf", "bytes": "e864d6fbff", "target": "0x6f120628"}
]

PIN_THUNK = {
    "va": "0x6f771a66",
    "bytes": "ff2568e4946f",
    "slot": "0x6f94e468",
    "neighbor_6c": "ff2564e4946f",
    "neighbor_72": "ff2560e4946f"
}

PIN_TAILREF = {
    "call_va": "0x6f1605ff",
    "call_bytes": "e8dc2c0000",
    "target": "0x6f1632e0",
    "ecx_setup": "8b4e60",
    "push_arg": "57"
}

PIN_IAT = {
    "0x6f94e468": "MSVCR120.dll!memcpy",
    "0x6f94e464": "MSVCR120.dll!sprintf",
    "0x6f94e460": "MSVCR120.dll!isdigit",
    "0x6f94e260": "KERNEL32.dll!WaitForSingleObject",
    "0x6f94e280": "KERNEL32.dll!EnterCriticalSection",
    "0x6f94e284": "KERNEL32.dll!LeaveCriticalSection"
}

PIN_TAG = {"va": "0x6f9636dc", "cstr": "W32\\OsTcp.cpp"}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    if not args.write and not args.check:
        ap.error("need --write or --check")

    # --- JOIN_V7A0：R266 主面 0x6f1657a0 四重恒等 live 复验 ---
    SA, EA = int(PIN_JOIN_V7A0["start"], 16), int(PIN_JOIN_V7A0["end"], 16)
    sha_a, n_a, ins_a = body_pin(SA, EA, PIN_JOIN_V7A0["form"])
    check(n_a == PIN_JOIN_V7A0["size"], "join V7A0 size")
    check(sha_a == PIN_JOIN_V7A0["sha256"], "join V7A0 sha256")
    check(ins_a == PIN_JOIN_V7A0["insns_n"], "join V7A0 insns")
    check(PIN_JOIN_V7A0["form"] == "ret8_cc", "join V7A0 form")

    # --- JOIN_C540：R266 委托靶 extent＝本面 extent（pre4/post4/head8 复验） ---
    CS5, CE5 = int(PIN_JOIN_C540["start"], 16), int(PIN_JOIN_C540["end"], 16)
    check(PIN_JOIN_C540["start"] == PIN_MAIN["start"], "C540 == main start")
    check(PIN_JOIN_C540["end"] == PIN_MAIN["end"], "C540 == main end")
    check(rb(CS5 - 4, 4).hex() == PIN_JOIN_C540["pre4"], "C540 pre4 join")
    check(rb(CE5, 4).hex() == PIN_JOIN_C540["post4"], "C540 post4 join")
    check(rb(CS5, 8).hex() == PIN_JOIN_C540["head8"], "C540 head8 join")

    # --- JOIN_CALL_SITE：R266 委托站 0x6f1657c9（既档 live） ---
    csva = int(PIN_JOIN_CALL_SITE["va"], 16)
    csb = rb(csva, 5)
    check(csb.hex() == PIN_JOIN_CALL_SITE["bytes"], "join call site bytes")
    rel = struct.unpack_from("<i", csb, 1)[0]
    check(csva + 5 + rel == int(PIN_JOIN_CALL_SITE["target"], 16), "join call site target")
    check(csva >= SA and csva < EA, "R266 site within V7A0 body")

    # --- JOIN_V7A0_CENSUS：R266 census 三通道 live 复验 ---
    pat266 = struct.pack("<I", SA)
    hits266 = []
    j = data.find(pat266)
    while j >= 0:
        hits266.append(j)
        j = data.find(pat266, j + 1)
    e8_266 = 0
    i = TB.find(b"\xe8")
    while i >= 0:
        if i + 5 <= len(TB):
            r = struct.unpack_from("<i", TB, i + 1)[0]
            if tva + i + 5 + r == SA:
                e8_266 += 1
        i = TB.find(b"\xe8", i + 1)
    e9_266 = 0
    i = TB.find(b"\xe9")
    while i >= 0:
        if i + 5 <= len(TB):
            r = struct.unpack_from("<i", TB, i + 1)[0]
            if tva + i + 5 + r == SA:
                e9_266 += 1
        i = TB.find(b"\xe9", i + 1)
    check(e8_266 == PIN_JOIN_V7A0_CENSUS["e8"], "join V7A0 census E8")
    check(e9_266 == PIN_JOIN_V7A0_CENSUS["e9"], "join V7A0 census E9")
    check(len(hits266) == PIN_JOIN_V7A0_CENSUS["dw"], "join V7A0 census dw")
    check(r32(int(PIN_JOIN_V7A0_CENSUS["slot"], 16)) == SA, "join V7A0 slot readback")

    # --- 主面 0x6f160540 own-body ---
    S, E = int(PIN_MAIN["start"], 16), int(PIN_MAIN["end"], 16)
    insns = decode(S, E - S)
    body = rb(S, E - S)
    sha_m = hashlib.sha256(body).hexdigest()
    check(E - S == PIN_MAIN["size"], "main size")
    check(len(insns) == PIN_MAIN["insns_n"], "main insns_n")
    check(sha_m == PIN_MAIN["sha256"], "main sha256")
    check(PIN_MAIN["form"] == "ret8_cc", "main form ret8_cc")
    check(body[:8].hex() == PIN_MAIN["head8"], "main head8")
    check(body.find(b"\xff\x15") < 0 and body.find(b"\xff\x25") < 0,
          "main zero ff15/ff25 (IAT direct refs)")
    # SEQ 全 83 条逐句恒等
    check(fmt_seq(insns) == PIN_MAIN_SEQ.strip(), "main SEQ 83 rows exact")
    # epilogue：单 ret 8 出口＝0x6f16060a；epi 站 0x6f160604（10B 至体尾）
    last = insns[-1]
    check(last.mnemonic == "ret" and last.op_str == "8", "main tail ret 8")
    epi_va = int(PIN_MAIN["epi"]["va"], 16)
    check(epi_va == last.address - 6, "epi va == ret - 6")
    check(rb(epi_va, E - epi_va).hex() == PIN_MAIN["epi"]["bytes"], "main epilogue bytes")
    # 体内 ret 计数＝1（单出口）
    check(sum(1 for x in insns if x.mnemonic == "ret") == 1, "main single ret exit")
    # 分支汇合：je/jle/jae/jg/je 目标全在体内或 epi
    ins_by_va = {x.address: x for x in insns}
    for x in insns:
        if x.mnemonic in ("je", "jle", "jae", "jg", "jmp", "jne"):
            tgt = int(x.op_str, 16)
            check(S <= tgt < E or tgt == epi_va,
                  "branch %08x -> %08x in-body or epi" % (x.address, tgt))
    # 边界：pre4（前体尾 pop ebp/ret 4 紧邻·R266 既档）＋post cc→次体候选
    check(rb(S - 4, 4).hex() == PIN_MAIN["pre4"], "main pre4 前体尾 ret4 紧邻")
    n_cc = 0
    while rb(E + n_cc, 1) == b"\xcc":
        n_cc += 1
    check(n_cc == PIN_MAIN["post_cc_n"], "main post cc n")
    cand = int(PIN_MAIN["next_body_cand"], 16)
    check(cand == E + n_cc, "next body cand == E + cc")
    check(rb(cand, 8).hex() == PIN_MAIN["next_body_head8"], "next body head8")

    # --- 体内直调靶谱（4 站＝thunk 二站＋alloc＋tailref） ---
    dcalls = [x for x in insns if x.mnemonic == "call" and x.op_str.startswith("0x")]
    check(len(dcalls) == 4, "main direct calls == 4")
    check(dcalls[0].op_str == "0x6f771a66" and dcalls[2].op_str == "0x6f771a66",
          "thunk memcpy two stations")
    check(dcalls[1].op_str == PIN_ALLOC["start"], "alloc call target 0x6f162f80")
    check(dcalls[3].op_str == PIN_TAILREF["target"], "tailref call target 0x6f1632e0")
    # 站 1 复用支：push 序 n→src→dst（cdecl memcpy）
    push_seq0 = [x.op_str for x in insns
                 if dcalls[0].address - 16 <= x.address < dcalls[0].address
                 and x.mnemonic == "push"]
    check(push_seq0 == ["edi", "dword ptr [ebp + 8]", "eax"],
          "reuse arm push order n,src,dst")
    push_seq1 = [x.op_str for x in insns
                 if dcalls[1].address - 8 <= x.address < dcalls[1].address
                 and x.mnemonic == "push"]
    check(push_seq1 == ["ebx"], "alloc push order ebx")
    push_seq2 = [x.op_str for x in insns
                 if dcalls[2].address - 16 <= x.address < dcalls[2].address
                 and x.mnemonic == "push"]
    check(push_seq2 == ["ebx", "edi", "ecx"], "alloc-memcpy push order n,src,dst")
    # 复用支域写：cmova（min 形）
    cm = [x for x in insns if x.mnemonic == "cmova"]
    check(len(cm) == 1 and cm[0].op_str == "edi, ebx", "single cmova edi,ebx (min form)")
    # 尾站装填：push edi @call-16 与 ecx=[esi+0x60]
    t_call = dcalls[3]
    check(rb(t_call.address - 16, 1).hex() == PIN_TAILREF["push_arg"],
          "tailref push edi @call-16")
    check(rb(t_call.address - 3, 3).hex() == PIN_TAILREF["ecx_setup"],
          "tailref ecx=[esi+0x60] setup")

    # --- census 三通道（0x6f160540） ---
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
    e9 = 0
    i = TB.find(b"\xe9")
    while i >= 0:
        if i + 5 <= len(TB):
            r = struct.unpack_from("<i", TB, i + 1)[0]
            if tva + i + 5 + r == S:
                e9 += 1
        i = TB.find(b"\xe9", i + 1)
    check(len(e8) == len(PIN_CENSUS["e8"]), "census E8 == 2")
    check(["0x%08x" % v for v in e8] == PIN_CENSUS["e8"], "census E8 sites exact")
    check(e9 == PIN_CENSUS["e9_n"], "census E9 == 0")
    check(len(hits) == PIN_CENSUS["dw_n"], "census dw == 0")

    # --- 新站宿主 0x6f163350 extent PIN（归容·登记不展开逐句） ---
    HS, HE = int(PIN_HOST["start"], 16), int(PIN_HOST["end"], 16)
    sha_h, n_h, ins_h = body_pin(HS, HE, PIN_HOST["form"])
    check(n_h == PIN_HOST["size"], "host size")
    check(sha_h == PIN_HOST["sha256"], "host sha256")
    check(ins_h == PIN_HOST["insns_n"], "host insns")
    check(PIN_HOST["form"] == "ret20_cc", "host form ret20_cc")
    check(rb(HS, 8).hex() == PIN_HOST["head8"], "host head8")
    n_pre = 0
    while rb(HS - 1 - n_pre, 1) == b"\xcc":
        n_pre += 1
    check(n_pre == PIN_HOST["pre_ccwall_n"], "host pre cc wall 5B")
    check(rb(HS - 1 - n_pre - 6, 6).hex() == PIN_HOST["prev_tail6"],
          "host prev tail ff1580e2946f")
    n_post_h = 0
    while rb(HE + n_post_h, 1) == b"\xcc":
        n_post_h += 1
    check(n_post_h == PIN_HOST["post_cc_n"], "host post cc 2B")
    cand_h = int(PIN_HOST["next_body_cand"], 16)
    check(cand_h == HE + n_post_h, "host next cand == HE + cc")
    check(rb(cand_h, 8).hex() == PIN_HOST["next_body_head8"], "host next head8")
    # 站窗：新站 ∈ 宿主·站字节·push 序·双门 je 靶
    site = int(PIN_HOST["site"]["va"], 16)
    check(HS <= site < HE, "site within host")
    check(site - HS == PIN_HOST["site"]["off"], "site offset 0xab")
    check(rb(site, 5).hex() == PIN_HOST["site"]["bytes"], "site bytes e840d1ffff")
    check(rb(site - 12, 12).hex() == PIN_HOST["site"]["before"], "site window before")
    check(rb(site + 5, 8).hex() == PIN_HOST["site"]["after"], "site window after")
    check(rb(site - 4, 1).hex() == PIN_HOST["site"]["push_arg2"], "push arg2 first (50)")
    check(rb(site - 3, 1).hex() == PIN_HOST["site"]["push_arg1"], "push arg1 second (51)")
    check(rb(0x6F1633EE, 2).hex() == PIN_HOST["site"]["gate1_je"], "gate1 je")
    check(rb(0x6F1633F5, 2).hex() == PIN_HOST["site"]["gate2_je"], "gate2 je")
    check(int(PIN_HOST["site"]["gate_target"], 16) == 0x6F163400, "gate target Leave push")
    # 宿主 CS 双槽站（与 R266 caller 同款 IAT 槽）
    check(rb(0x6F1633CF, 6).hex() == PIN_HOST["cs_enter"]["bytes"], "host Enter slot call")
    check(rb(0x6F163401, 6).hex() == PIN_HOST["cs_leave"]["bytes"], "host Leave slot call")
    # 宿主尾 ret 0x14（5 栈参 callee 清理）
    hins = decode(HS, HE - HS)
    hl = hins[-1]
    check(hl.mnemonic == "ret" and hl.op_str == "0x14", "host tail ret 0x14")
    # 宿主 e8 直调站表（9 站·站级机械登记）＋互链写＋标签常量 push 站
    hcalls_live = [{"va": "0x%08x" % x.address, "bytes": x.bytes.hex(), "target": x.op_str}
                   for x in hins if x.mnemonic == "call" and x.op_str.startswith("0x")]
    check(hcalls_live == PIN_HOST_CALLS, "host 9 e8 stations exact")
    check(rb(0x6F1633DE, 3).hex() == PIN_HOST["link_writes"]["esi68_edi"],
          "link write [esi+0x68]=edi")
    check(rb(0x6F1633E9, 3).hex() == PIN_HOST["link_writes"]["edi68_esi"],
          "link write [edi+0x68]=esi")
    for _k, _v in (("b33", 0x6F16335B), ("b39", 0x6F16339B), ("n638", 0x6F16336A),
                   ("tag_a", 0x6F163365), ("tag_b", 0x6F1633A0)):
        check(rb(_v, 5).hex() == PIN_HOST["tag_pushes"][_k], "tag push %s" % _k)

    # --- 分配靶 0x6f162f80 extent PIN（登记不展开逐句） ---
    AS, AE = int(PIN_ALLOC["start"], 16), int(PIN_ALLOC["end"], 16)
    sha_al, n_al, ins_al = body_pin(AS, AE, PIN_ALLOC["form"])
    check(n_al == PIN_ALLOC["size"], "alloc size")
    check(sha_al == PIN_ALLOC["sha256"], "alloc sha256")
    check(ins_al == PIN_ALLOC["insns_n"], "alloc insns")
    check(PIN_ALLOC["form"] == "ret4_cc", "alloc form ret4_cc")
    check(rb(AS, 8).hex() == PIN_ALLOC["head8"], "alloc head8")
    check(rb(AS - 4, 4).hex() == PIN_ALLOC["pre4"], "alloc pre4 前体尾紧邻")
    n_post_a = 0
    while rb(AE + n_post_a, 1) == b"\xcc":
        n_post_a += 1
    check(n_post_a == PIN_ALLOC["post_cc_n"], "alloc post cc 11B")
    cand_a = int(PIN_ALLOC["next_body_cand"], 16)
    check(cand_a == AE + n_post_a, "alloc next cand == AE + cc")
    check(rb(cand_a, 8).hex() == PIN_ALLOC["next_body_head8"], "alloc next head8")
    # alloc 头 16B 识别级（含 cmp eax,0x5b4 量纲门）＋e8 直调站表（2 站）
    check(rb(AS, 16).hex() == PIN_ALLOC["head16"], "alloc head16")
    check("3db4050000" in PIN_ALLOC["head16"], "alloc cmp eax,0x5b4 gate in head16")
    acalls_live = [{"va": "0x%08x" % x.address, "bytes": x.bytes.hex(), "target": x.op_str}
                   for x in decode(AS, AE - AS)
                   if x.mnemonic == "call" and x.op_str.startswith("0x")]
    check(acalls_live == PIN_ALLOC_CALLS, "alloc 2 e8 stations exact")

    # --- memcpy 跳转垫 0x6f771a66（e0046 既档 join 复验） ---
    check(rb(int(PIN_THUNK["va"], 16), 6).hex() == PIN_THUNK["bytes"],
          "thunk ff25 6B")
    check(rb(0x6F771A6C, 6).hex() == PIN_THUNK["neighbor_6c"], "thunk neighbor 6c")
    check(rb(0x6F771A72, 6).hex() == PIN_THUNK["neighbor_72"], "thunk neighbor 72")
    check(r32(int(PIN_THUNK["slot"], 16)) != 0, "thunk slot nonzero")

    # --- 尾站 0x6f1632e0 引用级（不展开体） ---
    check(rb(int(PIN_TAILREF["call_va"], 16), 5).hex() == PIN_TAILREF["call_bytes"],
          "tailref call bytes e8dc2c0000")
    rel_t = struct.unpack_from("<i", rb(int(PIN_TAILREF["call_va"], 16), 5), 1)[0]
    check(int(PIN_TAILREF["call_va"], 16) + 5 + rel_t == int(PIN_TAILREF["target"], 16),
          "tailref target 0x6f1632e0")

    # --- IAT 槽名（机读） ---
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

    # --- 分配标签字符串（机读 cstr） ---
    tagb = rb(int(PIN_TAG["va"], 16), 32)
    check(tagb.split(b"\x00")[0].decode("ascii") == PIN_TAG["cstr"],
          "alloc tag cstr == W32\\OsTcp.cpp")

    allpass = all(CHECKS)
    A("RENDER-O540-EV R267 probe: 0x6f160540 own-body 83-insn SEQ + census + host/alloc extents + R266 joins")
    A("")
    A("**主面＝0x6f160540 own-body 全 SEQ（[%s,%s) %dB/%d 条 ret8_cc sha %s…）＝thiscall 双参"
      % (PIN_MAIN["start"], PIN_MAIN["end"], PIN_MAIN["size"], PIN_MAIN["insns_n"],
         PIN_MAIN["sha256"][:8]))
    A("（ecx=this·[ebp+8]=arg1·[ebp+0xc]=arg2）＝**OsTcp.cpp TCP 域缓冲附加面逐句**（分配标签"
      " 0x6f9636dc=%s 机读 cstr·e0341 OsTcp 域 join·0x5b4(1460) 量纲 join）＝帧 push ebp/mov ebp,esp"
      % PIN_TAG["cstr"])
    A("/push ecx（局部槽 [ebp-4]）→域链 mov eax,[ecx+0x78]→push ebx/esi/edi→mov eax,[eax]（双重解引用"
      "＝[[this+0x78]]）→mov [ebp-4],ecx（this 暂存）→mov esi,[eax+4]→门 test esi,esi→jle 0x6f160586")
    A("（i12·esi<=0 带符号→跳过复用支路）＝**复用支路（i13-i26）＝节点域 +0x14/+0x18 读数**（"
      "mov eax,[esi+0x14]/mov edi,[esi+0x18]＝分配支写形域 join）→cmp/jae 0x6f160586（used>=cap→跳过）")
    A("→mov ebx,[ebp+0xc]→sub edi,eax（余量）→cmp edi,ebx→**cmova edi,ebx（min(余量,arg2) 无符号形）**"
      "→add eax,0x1c→push edi/push [ebp+8]/add eax,esi（dst=esi+0x1c+used）→push eax→")
    A("**call 0x6f771a66（i25·e8ed146100·FF25 跳转垫→[0x6f94e468]＝MSVCR120!memcpy〔e0046 既档 join〕"
      "＝cdecl 三参 dst,src,n）**→add [esi+0x14],edi（累加）→add esp,0xc（cdecl 清理）→add [ebp+8],edi")
    A("（arg1 游标前推）→sub ebx,edi（arg2 计数递减）→jmp 0x6f160589＝**汇合（0x6f160586 跳过臂 mov ebx,"
      "[ebp+0xc]／0x6f160589 mov edi,[ebp+8]）→test ebx,ebx→je 0x6f160604（arg2==0→快速退）**")
    A("＝**分配支路（i33-i43）＝mov esi,[ebp-4]（this 恢复）→push ebx→mov ecx,[esi+0x60]→call "
      "0x6f162f80（i37·e8e4290000·thiscall ecx=[esi+0x60]·栈参 ebx＝本窗新钉 extent [%s,%s) "
      % (PIN_ALLOC["start"], PIN_ALLOC["end"]))
    A("%dB/%d 条 ret4_cc sha %s…·pre4 %s 前体尾紧邻／post cc %dB→0x6f163000·0x5b4(1460) 量纲门域"
      "＝e0341 CDataStoreCache<1460> join）**→push ebx/push edi→mov [ebp+8],eax（节点回存 arg1 槽）"
      % (PIN_ALLOC["size"], PIN_ALLOC["insns_n"], PIN_ALLOC["sha256"][:8],
         PIN_ALLOC["pre4"], PIN_ALLOC["post_cc_n"]))
    A("→lea ecx,[eax+0x1c]→mov [eax+0x10],esi（节点 +0x10=this）→push ecx→mov [eax+0x14],ebx（节点"
      " +0x14=count＝复用支 [esi+0x14] 域形 join）→**call 0x6f771a66（memcpy 二站 dst=eax+0x1c/src=edi/n=ebx）**")
    A("＝**链域（i44-i53）＝mov edx,[esi+0x74]→add esp,0xc→mov edi,[ebp+8]（节点恢复）→add edx,edi（槽址"
      "=edx+节点）→mov ebx,[edx]→test ebx,ebx→je 0x6f1605ea（空槽→跳过摘除块）→mov ecx,[edx+4]→"
      "test/jg 0x6f1605cc（正支）**")
    A("＝**摘除块（i54-i60·双链结点摘除形〔机械形不猜语义·audio 轮 110 同谱〕＝正支 mov eax,edx/sub eax,"
      "[ebx+4]/add ecx,eax｜负支 not ecx（i57·jmp 汇合）→mov [ecx],ebx→mov ecx,[edx]→mov eax,[edx+4]→")
    A("mov [ecx+4],eax→mov [edx],0/mov [edx+4],0（双域清零 c7 形）**＝**插入块（i61-i67·头插形机械形不猜"
      "语义＝mov ecx,[esi+0x78]→mov [edx],ecx→push edi（i63 尾站栈参装填）→mov eax,[ecx+4]→mov [edx+4],eax→")
    A("mov [ecx+4],edi→mov [esi+0x78],edx（i67 头域换写）**＝**尾站（i68-i69）＝mov ecx,[esi+0x60]→call "
      "0x6f1632e0（e8dc2c0000·栈参 edi（i63 push·站后零 caller 清理）＝引用级登记不展开〔任务书④〕）**")
    A("＝**epilogue（0x6f160604）＝pop edi/pop esi/pop ebx/mov esp,ebp/pop ebp/ret 8＝单 ret 出口（体内"
      "分支全汇合 0x6f160604·体内 jmp 全内 0x6f160584→0x6f160589）**。")
    A("**边界＝pre4 %s（前体尾 pop ebp/ret 4 紧邻零垫·R266 既档 join）／post cc %dB→次体候选 %s（head8 "
      "%s＝push -1/push [ecx]/call [0x6f94e260]＝KERNEL32!WaitForSingleObject 非标准序言·e0341 "
      % (PIN_MAIN["pre4"], PIN_MAIN["post_cc_n"], PIN_MAIN["next_body_cand"],
         PIN_MAIN["next_body_head8"]))
    A("FUN_6f163420 LOOP 泵同款等待域形）＝extent 四重钉（size/insns/form/sha）＋R266 PIN_C540 四重恒等"
      " join（pre4/post4/head8 逐位）。")
    A("**主面 IAT 槽谱＝own-body 零 ff15/ff25（机械扫描 0·PIN %d）＝三直调全静态 e8·memcpy 经 "
      "0x6f771a66 跳转垫二站＝垫邻域 [0x6f771a66..0x6f771a78] 6B 步距 ff25 族（0x6f771a6c→"
      % PIN_MAIN["iat_refs"])
    A("[0x6f94e464]=MSVCR120!sprintf·0x6f771a72→[0x6f94e460]=MSVCR120!isdigit·机读 IAT 槽名）**。")
    A("**census 三通道 E8=%d/E9=%d/dw=%d＝双站直接调用·零间引用通道**＝R266 委托站 0x6f1657c9∈"
      "0x6f1657a0（既档零重证 live join）＋**新站 0x6f1633fb 宿主 0x6f163350 extent PIN（本窗新钉）"
      % (len(PIN_CENSUS["e8"]), PIN_CENSUS["e9_n"], PIN_CENSUS["dw_n"]))
    A("＝[%s,%s) %dB/%d 条 ret20_cc sha %s…＝pre cc 墙 %dB（前体尾 %s＝call [0x6f94e280] "
      "EnterCriticalSection 紧邻）／post cc %dB→次体候选 %s（head8 %s＝**e0341 FUN_6f163420 "
      % (PIN_HOST["start"], PIN_HOST["end"], PIN_HOST["size"], PIN_HOST["insns_n"],
         PIN_HOST["sha256"][:8], PIN_HOST["pre_ccwall_n"], PIN_HOST["prev_tail6"],
         PIN_HOST["post_cc_n"], PIN_HOST["next_body_cand"], PIN_HOST["next_body_head8"]))
    A("LOOP 泵既档 join（1299B/107bb·_beginthreadex 入口·e0341 L1513/L1559）**）＝宿主形态（机械形不猜"
      "语义·own-body 逐句沿留另刀）＝帧 sub esp,0x20＋**e8 直调站表 9 站机读＝双对象分配 0x6f120628×2"
      "（标签常量 push 0xb33/0xb39/0x638/标签址 %s×2 机读）＋构造对 0x6f15ac40×2（thiscall eax·"
      % PIN_TAG["va"])
    A("[ebp+8]/[ebp+0xc]/[ebp+0x10] 参装）＋0x6f1611f0×2（esi/edi 各 thiscall）＋本面委托站＋0x6f15f970×2"
      "（尾收对）**＋互链写 [esi+0x68]=edi/[edi+0x68]=esi（字节级机读）＋EnterCriticalSection(this+0x28)（[0x6f94e280]@0x6f1633cf）"
      "＝**站窗＝双门（mov ecx,[ebp+0x14]/mov eax,[ebp+0x18] 各 test→je 0x6f163400 跳过委托）→push "
      "eax=[ebp+0x18]/push ecx=[ebp+0x14]→mov ecx,esi→call 0x6f160540（栈序 arg2 先 arg1 后＝R266 站")
    A("同谱）→LeaveCriticalSection 同槽（[0x6f94e284]@0x6f163401）→0x6f15f970×2（esi/edi 各 thiscall）"
      "→ret 0x14（5 栈参 callee 清理）**。")
    A("**join＝R266 注记五十二四重 live 复验＝①PIN_MAIN 0x6f1657a0（%dB/%d 条 sha %s…）②PIN_C540＝本面"
      " extent（%dB/%d 条 sha %s…＋pre4/post4/head8）③PIN_CALL_SITE 0x6f1657c9（bytes/target/站内偏移）"
      % (PIN_JOIN_V7A0["size"], PIN_JOIN_V7A0["insns_n"], PIN_JOIN_V7A0["sha256"][:8],
         PIN_JOIN_C540["size"], PIN_JOIN_C540["insns_n"], PIN_JOIN_C540["sha256"][:8]))
    A("④PIN_CENSUS 三通道 e8=%d e9=%d dw=%d live 复验零漂移＝**注记五十二委托靶 extent 钉与本面 own-body"
      " 全 SEQ 零漂移接合**。" % (PIN_JOIN_V7A0_CENSUS["e8"], PIN_JOIN_V7A0_CENSUS["e9"],
                                  PIN_JOIN_V7A0_CENSUS["dw"]))
    A("**沿留移交（R268 起·按需域窗）＝①0x6f163350 own-body 逐句（%dB/%d 条 ret20_cc extent 本窗已钉·"
      "宿主形＝双对象分配＋互链＋CS 保护委托域窗另刀）＝②0x6f162f80 own-body 逐句（%dB/%d 条 ret4_cc "
      % (PIN_HOST["size"], PIN_HOST["insns_n"], PIN_ALLOC["size"], PIN_ALLOC["insns_n"]))
    A("extent 本窗已钉·0x5b4 门＋0x6f167c60/0x6f120628 callee 域窗另刀）＝③0x6f1632e0 own-body（引用级"
      "承原样〔任务书④·e0291 注记五十二沿留承原样〕）＝④0x6f160610 次体候选（head8 本窗复钉·"
      "WaitForSingleObject 域形·域窗另刀）＝⑤R266 清单①③承原样（.rdata 表形域窗另刀／次体候选带"
      " 0x6f165800/0x6f165b70/0x6f165bb0/0x6f165c40＝姊妹窗 RENDER-BAND4-EV R268 认领面〔同批双窗分工〕）"
      "＝⑥R265 清单③④⑤承原样＝**R266 沿留移交②「0x6f160540 own-body 逐句」就此闭合（83 条全 SEQ＋"
      "census 双站归容＋宿主/分配靶 extent 钉＋尾站引用级落档不落码）**·本刀落库即收班不自任接续"
      "〔落库即补位制〕。")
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
