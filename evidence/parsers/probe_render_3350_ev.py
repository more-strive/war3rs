# -*- coding: utf-8 -*-
# R270 探针（RENDER-3350-EV·probe_render_3350_ev.py）：R267 沿留移交①主面取证
# ＝0x6f163350 own-body 体级逐句（取证窗续棒·零桥 capstone＋PE 直读·零新 REA job）
# ＝主面＝0x6f163350 own-body 全 SEQ（[0x6f163350,0x6f16341e) 206B/75 条 ret20_cc）＝thiscall＋5 栈参
#   （ecx=this〔wrapper 透传〕·[ebp+8]=arg1·[ebp+0xc]=arg2·[ebp+0x10]=arg3·[ebp+0x14]=arg4·
#   [ebp+0x18]=arg5）＝**OsTcp.cpp 域连接对装配面逐句**（标签 0x6f9636dc="W32\\OsTcp.cpp" 机读
#   R267 既档 join）：帧 sub esp,0x20→标签对装填（push 0/push 0xb33）→ebx=this→push
#   0x6f9636dc/push 0x638→xorps/movdqu 32B staging 清零→call 0x6f120628（Storm!#401 thunk·
#   e0053:16 既档 join）→test/je 分配败臂→构造臂 A（call 0x6f15ac40·extent 本窗新钉）→esi=eax→
#   第二分配（标签 0xb39）→构造臂 B→edi=eax→add ebx,0x28→EnterCS(this+0x28)→助体对
#   0x6f1611f0（InterlockedIncrement〔extent 本窗新钉〕）×2＋互链写 [esi+0x68]/[edi+0x68]→
#   双门非零→委托 call 0x6f160540（R267 主面既档·栈序 arg2 先 arg1 后）→LeaveCS→收尾对
#   call 0x6f15f970（esi/edi·extent 本窗新钉）→epilogue ret 0x14。
# ＝census 三通道 E8=1/E9=0/dw=0＝单站直接调用·零间引用＝caller wrapper 0x6f163000 extent PIN
#   （本窗新钉·30B/11 条 ret4_cc2·5 域 push 转发＋ecx 零触碰透传形·pre 墙＝R267 分配靶 post cc 11
#   tail join）＝wrapper own census e8=1（上游站 0x6f15f2d6 沿留登记）。
# ＝join＝R267 注记五十五 PIN_HOST 全量 live 复验（extent/sha/insns/form＋prewall/prev_tail6/postcc/
#   next head8＋site 窗＋CS 双槽＋互链写＋标签 push 五站＋e8 站表 9 站逐站恒等）＋PIN_ALLOC/PIN_MAIN
#   live 四重＋PIN_TAG＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder
#   .local/render-3350-ev-r270/recon→gen_probe），join 常量自 R267 在档探针 ast 提取；零手抄；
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-3350-ev.txt")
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


def body_pin(start, end, form):
    n = end - start
    body = rb(start, n)
    return hashlib.sha256(body).hexdigest(), n, len(decode(start, n))


# ---- PIN（builder 机械读数注入·零手抄） ----
PIN_MAIN = {
    "start": "0x6f163350",
    "end": "0x6f16341e",
    "size": 206,
    "form": "ret20_cc",
    "sha256": "5aa5f6c5a5a392f47df1c598f0cf7aff217e7d98cfe6e54c9445de3e0b72469c",
    "insns_n": 75,
    "head8": "558bec83ec205356",
    "epi": {"va": "0x6f163415", "bytes": "5f5e5b8be55dc21400"},
    "ff15_n": 2,
    "ff15_slots": ["0x6f94e280", "0x6f94e284"]
}

PIN_MAIN_SEQ = """6f163350|55|push|ebp
6f163351|8bec|mov|ebp, esp
6f163353|83ec20|sub|esp, 0x20
6f163356|53|push|ebx
6f163357|56|push|esi
6f163358|57|push|edi
6f163359|6a00|push|0
6f16335b|68330b0000|push|0xb33
6f163360|0f57c0|xorps|xmm0, xmm0
6f163363|8bd9|mov|ebx, ecx
6f163365|68dc36966f|push|0x6f9636dc
6f16336a|6838060000|push|0x638
6f16336f|f30f7f45e0|movdqu|xmmword ptr [ebp - 0x20], xmm0
6f163374|f30f7f45f0|movdqu|xmmword ptr [ebp - 0x10], xmm0
6f163379|e8aad2fbff|call|0x6f120628
6f16337e|85c0|test|eax, eax
6f163380|7415|je|0x6f163397
6f163382|8d4de0|lea|ecx, [ebp - 0x20]
6f163385|51|push|ecx
6f163386|6a00|push|0
6f163388|ff750c|push|dword ptr [ebp + 0xc]
6f16338b|8bc8|mov|ecx, eax
6f16338d|53|push|ebx
6f16338e|e8ad78ffff|call|0x6f15ac40
6f163393|8bf0|mov|esi, eax
6f163395|eb02|jmp|0x6f163399
6f163397|33f6|xor|esi, esi
6f163399|6a00|push|0
6f16339b|68390b0000|push|0xb39
6f1633a0|68dc36966f|push|0x6f9636dc
6f1633a5|6838060000|push|0x638
6f1633aa|e879d2fbff|call|0x6f120628
6f1633af|85c0|test|eax, eax
6f1633b1|7416|je|0x6f1633c9
6f1633b3|8d4de0|lea|ecx, [ebp - 0x20]
6f1633b6|51|push|ecx
6f1633b7|ff7510|push|dword ptr [ebp + 0x10]
6f1633ba|8bc8|mov|ecx, eax
6f1633bc|ff7508|push|dword ptr [ebp + 8]
6f1633bf|53|push|ebx
6f1633c0|e87b78ffff|call|0x6f15ac40
6f1633c5|8bf8|mov|edi, eax
6f1633c7|eb02|jmp|0x6f1633cb
6f1633c9|33ff|xor|edi, edi
6f1633cb|83c328|add|ebx, 0x28
6f1633ce|53|push|ebx
6f1633cf|ff1580e2946f|call|dword ptr [0x6f94e280]
6f1633d5|8bcf|mov|ecx, edi
6f1633d7|e814deffff|call|0x6f1611f0
6f1633dc|8bce|mov|ecx, esi
6f1633de|897e68|mov|dword ptr [esi + 0x68], edi
6f1633e1|e80adeffff|call|0x6f1611f0
6f1633e6|8b4d14|mov|ecx, dword ptr [ebp + 0x14]
6f1633e9|897768|mov|dword ptr [edi + 0x68], esi
6f1633ec|85c9|test|ecx, ecx
6f1633ee|7410|je|0x6f163400
6f1633f0|8b4518|mov|eax, dword ptr [ebp + 0x18]
6f1633f3|85c0|test|eax, eax
6f1633f5|7409|je|0x6f163400
6f1633f7|50|push|eax
6f1633f8|51|push|ecx
6f1633f9|8bce|mov|ecx, esi
6f1633fb|e840d1ffff|call|0x6f160540
6f163400|53|push|ebx
6f163401|ff1584e2946f|call|dword ptr [0x6f94e284]
6f163407|8bce|mov|ecx, esi
6f163409|e862c5ffff|call|0x6f15f970
6f16340e|8bcf|mov|ecx, edi
6f163410|e85bc5ffff|call|0x6f15f970
6f163415|5f|pop|edi
6f163416|5e|pop|esi
6f163417|5b|pop|ebx
6f163418|8be5|mov|esp, ebp
6f16341a|5d|pop|ebp
6f16341b|c21400|ret|0x14"""

PIN_CENSUS = {
    "e8": ["0x6f163015"],
    "e9_n": 0,
    "dw_n": 0
}

PIN_WRAPPER = {
    "start": "0x6f163000",
    "end": "0x6f16301e",
    "size": 30,
    "form": "ret4_cc2",
    "sha256": "98f5b50a83485093b34d049dc09f047dad469a78b41be899df0d75e5377efa51",
    "insns_n": 11,
    "head8": "558bec8b4508ff70",
    "pre_ccwall_n": 11,
    "post_cc_n": 2,
    "next_body_cand": "0x6f163020",
    "next_body_head8": "558bec5156576a00",
    "push_seq": ["dword ptr [eax + 0x18]", "dword ptr [eax + 0x14]", "dword ptr [eax + 0x10]", "dword ptr [eax + 0x20]", "dword ptr [eax + 0x1c]"],
    "caller_census": {"e8_n": 1, "e9_n": 0, "dw_n": 0, "site": "0x6f15f2d6"}
}

PIN_WRAPPER_SEQ = """6f163000|55|push|ebp
6f163001|8bec|mov|ebp, esp
6f163003|8b4508|mov|eax, dword ptr [ebp + 8]
6f163006|ff7018|push|dword ptr [eax + 0x18]
6f163009|ff7014|push|dword ptr [eax + 0x14]
6f16300c|ff7010|push|dword ptr [eax + 0x10]
6f16300f|ff7020|push|dword ptr [eax + 0x20]
6f163012|ff701c|push|dword ptr [eax + 0x1c]
6f163015|e836030000|call|0x6f163350
6f16301a|5d|pop|ebp
6f16301b|c20400|ret|4"""

PIN_CTOR = {
    "start": "0x6f15ac40",
    "end": "0x6f15aca3",
    "size": 99,
    "form": "ret16_cc13",
    "sha256": "ee71c19ec8ebc5f326e81ea19acce3f72962a8cdd149a6b115055e70e2370427",
    "insns_n": 26,
    "head8": "558bec56ff75148b",
    "pre4": "0400cccc",
    "post_cc_n": 13,
    "next_body_cand": "0x6f15acb0",
    "next_body_head8": "c74104ffffffff8b",
    "vt_write": {"va": "0x6f15ac59", "bytes": "c706c437966f", "vt": "0x6f9637c4"},
    "selfptr": {"mov_ea": "8900", "not": "f7d0", "store": "89467c"},
    "tailcall": {"va": "0x6f15ac54", "bytes": "e877000000", "target": "0x6f15acd0"}
}

PIN_HELPER = {
    "start": "0x6f1611f0",
    "end": "0x6f1611fb",
    "size": 11,
    "form": "ret0_cc5",
    "sha256": "a807b854a3f709a46f6eedc9768ba0c1056855324699b9f9b1c2b02fceb5024a",
    "insns_n": 4,
    "head8": "8d411450ff15b8e2",
    "pre4": "cccccccc",
    "post_cc_n": 5,
    "next_body_cand": "0x6f161200",
    "next_body_head8": "51ff15b8e2946fc3",
    "ff15_slot": "0x6f94e2b8"
}

PIN_CLOSER = {
    "start": "0x6f15f970",
    "end": "0x6f15f9d7",
    "size": 103,
    "form": "ret0_cc9",
    "sha256": "89b53344be00ee850082ce585c8916aeeac39500756e569297c96724732c3256",
    "insns_n": 40,
    "head8": "568bf1e8c8470000",
    "pre4": "cccccccc",
    "post_cc_n": 9,
    "next_body_cand": "0x6f15f9e0",
    "next_body_head8": "c70100000000c741",
    "ret_arms": ["0x6f15f986", "0x6f15f9d6"]
}

PIN_CLOSER_CALLS = [
    {"va": "0x6f15f973", "bytes": "e8c8470000", "target": "0x6f164140"},
    {"va": "0x6f15f980", "bytes": "e81b0b0000", "target": "0x6f1604a0"},
    {"va": "0x6f15f99b", "bytes": "e8e0280000", "target": "0x6f162280"},
    {"va": "0x6f15f9ab", "bytes": "e8d0380000", "target": "0x6f163280"}
]

PIN_STORM = {
    "va": "0x6f120628",
    "bytes": "ff2578e6946f",
    "slot": "0x6f94e678"
}

PIN_JOIN_HOST267 = {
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

PIN_JOIN_ALLOC267 = {
    "start": "0x6f162f80",
    "end": "0x6f162ff5",
    "size": 117,
    "form": "ret4_cc",
    "sha256": "50ec8fb4b7e07076ca048ff09f15ea929fbb4c60369677441122f425964075bd",
    "insns_n": 40
}

PIN_JOIN_MAIN267 = {
    "start": "0x6f160540",
    "end": "0x6f16060d",
    "size": 205,
    "form": "ret8_cc",
    "sha256": "956fe53cc343d72c91e7df86dd406aae3796351e042490a89dcb7a96ba4a1065",
    "insns_n": 83
}

PIN_TAG = {"va": "0x6f9636dc", "cstr": "W32\\OsTcp.cpp"}

PIN_IAT = {
    "0x6f94e2b8": "KERNEL32.dll!InterlockedIncrement",
    "0x6f94e678": "Storm.dll!#401",
    "0x6f94e280": "KERNEL32.dll!EnterCriticalSection",
    "0x6f94e284": "KERNEL32.dll!LeaveCriticalSection",
    "0x6f94e158": "KERNEL32.dll!SetEvent"
}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    if not args.write and not args.check:
        ap.error("need --write or --check")

    # --- JOIN_HOST267：R267 宿主 extent PIN（本面同址）四重恒等＋邻域全量 ---
    HS, HE = int(PIN_JOIN_HOST267["start"], 16), int(PIN_JOIN_HOST267["end"], 16)
    sha_h, n_h, ins_h = body_pin(HS, HE, PIN_JOIN_HOST267["form"])
    check(n_h == PIN_JOIN_HOST267["size"], "join host size")
    check(sha_h == PIN_JOIN_HOST267["sha256"], "join host sha256")
    check(ins_h == PIN_JOIN_HOST267["insns_n"], "join host insns")
    check(PIN_JOIN_HOST267["form"] == "ret20_cc", "join host form")
    n_pre = 0
    while rb(HS - 1 - n_pre, 1) == b"\xcc":
        n_pre += 1
    check(n_pre == PIN_JOIN_HOST267["pre_ccwall_n"], "join host prewall 5B")
    check(rb(HS - 1 - n_pre - 6, 6).hex() == PIN_JOIN_HOST267["prev_tail6"], "join host prev_tail6")
    n_post = 0
    while rb(HE + n_post, 1) == b"\xcc":
        n_post += 1
    check(n_post == PIN_JOIN_HOST267["post_cc_n"], "join host postcc 2B")
    cand_h = int(PIN_JOIN_HOST267["next_body_cand"], 16)
    check(cand_h == HE + n_post, "join host next cand")
    check(rb(cand_h, 8).hex() == PIN_JOIN_HOST267["next_body_head8"], "join host next head8")
    site267 = int(PIN_JOIN_HOST267["site"]["va"], 16)
    check(rb(site267, 5).hex() == PIN_JOIN_HOST267["site"]["bytes"], "join host site bytes")
    check(site267 - HS == PIN_JOIN_HOST267["site"]["off"], "join host site off")
    check(rb(0x6F1633CF, 6).hex() == PIN_JOIN_HOST267["cs_enter"]["bytes"], "join host cs enter")
    check(rb(0x6F163401, 6).hex() == PIN_JOIN_HOST267["cs_leave"]["bytes"], "join host cs leave")
    check(rb(0x6F1633DE, 3).hex() == PIN_JOIN_HOST267["link_writes"]["esi68_edi"], "join link1")
    check(rb(0x6F1633E9, 3).hex() == PIN_JOIN_HOST267["link_writes"]["edi68_esi"], "join link2")
    for _k, _v in (("b33", 0x6F16335B), ("b39", 0x6F16339B), ("n638", 0x6F16336A),
                   ("tag_a", 0x6F163365), ("tag_b", 0x6F1633A0)):
        check(rb(_v, 5).hex() == PIN_JOIN_HOST267["tag_pushes"][_k], "join tag push %s" % _k)

    # --- JOIN_MAIN267：R267 主面 0x6f160540 live 四重（委托既档） ---
    MS, ME = int(PIN_JOIN_MAIN267["start"], 16), int(PIN_JOIN_MAIN267["end"], 16)
    sha_m2, n_m2, ins_m2 = body_pin(MS, ME, PIN_JOIN_MAIN267["form"])
    check(n_m2 == PIN_JOIN_MAIN267["size"], "join main267 size")
    check(sha_m2 == PIN_JOIN_MAIN267["sha256"], "join main267 sha256")
    check(ins_m2 == PIN_JOIN_MAIN267["insns_n"], "join main267 insns")

    # --- JOIN_ALLOC267：R267 分配靶 0x6f162f80 live 四重 ---
    AS, AE = int(PIN_JOIN_ALLOC267["start"], 16), int(PIN_JOIN_ALLOC267["end"], 16)
    sha_a2, n_a2, ins_a2 = body_pin(AS, AE, PIN_JOIN_ALLOC267["form"])
    check(n_a2 == PIN_JOIN_ALLOC267["size"], "join alloc267 size")
    check(sha_a2 == PIN_JOIN_ALLOC267["sha256"], "join alloc267 sha256")
    check(ins_a2 == PIN_JOIN_ALLOC267["insns_n"], "join alloc267 insns")

    # --- JOIN_TAG：分配标签串 live ---
    tagb = rb(int(PIN_TAG["va"], 16), 32)
    check(tagb.split(b"\x00")[0].decode("ascii") == PIN_TAG["cstr"], "join tag cstr")

    # --- 主面 0x6f163350 own-body ---
    S, E = HS, HE
    insns = decode(S, E - S)
    body = rb(S, E - S)
    sha_m = hashlib.sha256(body).hexdigest()
    check(E - S == PIN_MAIN["size"], "main size")
    check(len(insns) == PIN_MAIN["insns_n"], "main insns_n")
    check(sha_m == PIN_MAIN["sha256"], "main sha256")
    check(PIN_MAIN["form"] == "ret20_cc", "main form ret20_cc")
    check(body[:8].hex() == PIN_MAIN["head8"], "main head8")
    check(body.count(b"\xff\x15") == PIN_MAIN["ff15_n"] and body.count(b"\xff\x25") == 0,
          "main ff15 x2 / zero ff25")
    check(fmt_seq(insns) == PIN_MAIN_SEQ.strip(), "main SEQ 75 rows exact")
    last = insns[-1]
    check(last.mnemonic == "ret" and last.op_str == "0x14", "main tail ret 0x14")
    epi_va = int(PIN_MAIN["epi"]["va"], 16)
    check(epi_va == last.address - 6, "epi va == ret - 6")
    check(rb(epi_va, E - epi_va).hex() == PIN_MAIN["epi"]["bytes"], "main epilogue bytes")
    check(sum(1 for x in insns if x.mnemonic == "ret") == 1, "main single ret exit")
    for x in insns:
        if x.mnemonic in ("je", "jle", "jae", "jg", "jmp", "jne"):
            tgt = int(x.op_str, 16)
            check(S <= tgt < E or tgt == epi_va,
                  "branch %08x -> %08x in-body or epi" % (x.address, tgt))
    ff15s = sorted("0x%08x" % struct.unpack_from("<I", body, i + 2)[0]
                   for i in range(len(body)) if body[i:i + 2] == b"\xff\x15")
    check(ff15s == sorted(PIN_MAIN["ff15_slots"]), "main ff15 slots exact")
    # 体内直调靶谱（5 靶：storm×2＋ctor×2＋helper×2＋委托×1＋closer×2）
    dcalls = [x for x in insns if x.mnemonic == "call" and x.op_str.startswith("0x")]
    tgts = [x.op_str for x in dcalls]
    check(tgts == ["0x6f120628", "0x6f15ac40", "0x6f120628", "0x6f15ac40",
                   "0x6f1611f0", "0x6f1611f0", "0x6f160540", "0x6f15f970", "0x6f15f970"],
          "main 9 e8 stations exact")

    # --- census 三通道（0x6f163350） ---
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
    check(len(e8) == len(PIN_CENSUS["e8"]), "census E8 == 1")
    check(["0x%08x" % v for v in e8] == PIN_CENSUS["e8"], "census E8 site exact")
    check(e9 == PIN_CENSUS["e9_n"], "census E9 == 0")
    check(len(hits) == PIN_CENSUS["dw_n"], "census dw == 0")

    # --- caller wrapper 0x6f163000 extent PIN ---
    WS, WE = int(PIN_WRAPPER["start"], 16), int(PIN_WRAPPER["end"], 16)
    sha_w, n_w, ins_w = body_pin(WS, WE, PIN_WRAPPER["form"])
    check(n_w == PIN_WRAPPER["size"], "wrapper size")
    check(sha_w == PIN_WRAPPER["sha256"], "wrapper sha256")
    check(ins_w == PIN_WRAPPER["insns_n"], "wrapper insns")
    check(PIN_WRAPPER["form"] == "ret4_cc2", "wrapper form ret4_cc2")
    check(rb(WS, 8).hex() == PIN_WRAPPER["head8"], "wrapper head8")
    n_pw = 0
    while rb(WS - 1 - n_pw, 1) == b"\xcc":
        n_pw += 1
    check(n_pw == PIN_WRAPPER["pre_ccwall_n"], "wrapper prewall 11B")
    n_pw2 = 0
    while rb(AE + n_pw2, 1) == b"\xcc":
        n_pw2 += 1
    check(n_pw2 == PIN_WRAPPER["pre_ccwall_n"], "wrapper prewall == alloc R267 post cc join")
    n_pow = 0
    while rb(WE + n_pow, 1) == b"\xcc":
        n_pow += 1
    check(n_pow == PIN_WRAPPER["post_cc_n"], "wrapper postcc 2B")
    cand_w = int(PIN_WRAPPER["next_body_cand"], 16)
    check(cand_w == WE + n_pow, "wrapper next cand")
    check(rb(cand_w, 8).hex() == PIN_WRAPPER["next_body_head8"], "wrapper next head8")
    winsns = decode(WS, WE - WS)
    check(fmt_seq(winsns) == PIN_WRAPPER_SEQ.strip(), "wrapper SEQ 11 rows exact")
    wl = winsns[-1]
    check(wl.mnemonic == "ret" and wl.op_str == "4", "wrapper tail ret 4")
    ps = [x.op_str for x in winsns if x.mnemonic == "push" and
          x.op_str.startswith("dword ptr [eax")]
    check(ps == PIN_WRAPPER["push_seq"], "wrapper push seq 5 fields exact")
    # wrapper own census（上游站址沿留登记）
    patw = struct.pack("<I", WS)
    hw = 0
    j = data.find(patw)
    while j >= 0:
        hw += 1
        j = data.find(patw, j + 1)
    e8w = 0
    i = TB.find(b"\xe8")
    while i >= 0:
        if i + 5 <= len(TB):
            r = struct.unpack_from("<i", TB, i + 1)[0]
            if tva + i + 5 + r == WS:
                e8w += 1
        i = TB.find(b"\xe8", i + 1)
    check(e8w == PIN_WRAPPER["caller_census"]["e8_n"], "wrapper census E8 == 1")
    check(hw == PIN_WRAPPER["caller_census"]["dw_n"], "wrapper census dw == 0")
    csite = int(PIN_WRAPPER["caller_census"]["site"], 16)
    rb5 = rb(csite, 5)
    check(rb5[0] == 0xE8, "wrapper caller site is e8")
    rel = struct.unpack_from("<i", rb5, 1)[0]
    check(csite + 5 + rel == WS, "wrapper caller site target")

    # --- 构造体 0x6f15ac40 extent PIN ---
    CS_, CE_ = int(PIN_CTOR["start"], 16), int(PIN_CTOR["end"], 16)
    sha_c, n_c, ins_c = body_pin(CS_, CE_, PIN_CTOR["form"])
    check(n_c == PIN_CTOR["size"], "ctor size")
    check(sha_c == PIN_CTOR["sha256"], "ctor sha256")
    check(ins_c == PIN_CTOR["insns_n"], "ctor insns")
    check(PIN_CTOR["form"] == "ret16_cc13", "ctor form ret16_cc13")
    check(rb(CS_, 8).hex() == PIN_CTOR["head8"], "ctor head8")
    check(rb(CS_ - 4, 4).hex() == PIN_CTOR["pre4"], "ctor pre4")
    n_pc = 0
    while rb(CE_ + n_pc, 1) == b"\xcc":
        n_pc += 1
    check(n_pc == PIN_CTOR["post_cc_n"], "ctor postcc 13B")
    cand_c = int(PIN_CTOR["next_body_cand"], 16)
    check(cand_c == CE_ + n_pc, "ctor next cand")
    check(rb(cand_c, 8).hex() == PIN_CTOR["next_body_head8"], "ctor next head8")
    check(rb(int(PIN_CTOR["vt_write"]["va"], 16), 6).hex() == PIN_CTOR["vt_write"]["bytes"],
          "ctor vt write bytes")
    check(r32(int(PIN_CTOR["vt_write"]["vt"], 16)) != 0, "ctor vt slot nonzero")
    check(rb(0x6F15AC84, 2).hex() == PIN_CTOR["selfptr"]["mov_ea"], "ctor selfptr mov")
    check(rb(0x6F15AC86, 2).hex() == PIN_CTOR["selfptr"]["not"], "ctor not")
    check(rb(0x6F15AC88, 3).hex() == PIN_CTOR["selfptr"]["store"], "ctor store")
    check(rb(int(PIN_CTOR["tailcall"]["va"], 16), 5).hex() == PIN_CTOR["tailcall"]["bytes"],
          "ctor tailcall bytes")
    relc = struct.unpack_from("<i", rb(int(PIN_CTOR["tailcall"]["va"], 16), 5), 1)[0]
    check(int(PIN_CTOR["tailcall"]["va"], 16) + 5 + relc == int(PIN_CTOR["tailcall"]["target"], 16),
          "ctor tailcall target 0x6f15acd0")
    cins = decode(CS_, CE_ - CS_)
    cl = cins[-1]
    check(cl.mnemonic == "ret" and cl.op_str == "0x10", "ctor tail ret 0x10")

    # --- 助体 0x6f1611f0 extent PIN ---
    HS2, HE2 = int(PIN_HELPER["start"], 16), int(PIN_HELPER["end"], 16)
    sha_h2, n_h2, ins_h2 = body_pin(HS2, HE2, PIN_HELPER["form"])
    check(n_h2 == PIN_HELPER["size"], "helper size")
    check(sha_h2 == PIN_HELPER["sha256"], "helper sha256")
    check(ins_h2 == PIN_HELPER["insns_n"], "helper insns")
    check(PIN_HELPER["form"] == "ret0_cc5", "helper form ret0_cc5")
    check(rb(HS2, 8).hex() == PIN_HELPER["head8"], "helper head8")
    check(rb(HS2 - 4, 4).hex() == PIN_HELPER["pre4"], "helper pre4 cc4")
    n_ph = 0
    while rb(HE2 + n_ph, 1) == b"\xcc":
        n_ph += 1
    check(n_ph == PIN_HELPER["post_cc_n"], "helper postcc 5B")
    cand_h2 = int(PIN_HELPER["next_body_cand"], 16)
    check(cand_h2 == HE2 + n_ph, "helper next cand")
    check(rb(cand_h2, 8).hex() == PIN_HELPER["next_body_head8"], "helper next head8")

    # --- 断开定谳体 0x6f15f970 extent PIN ---
    FS, FE = int(PIN_CLOSER["start"], 16), int(PIN_CLOSER["end"], 16)
    sha_f, n_f, ins_f = body_pin(FS, FE, PIN_CLOSER["form"])
    check(n_f == PIN_CLOSER["size"], "closer size")
    check(sha_f == PIN_CLOSER["sha256"], "closer sha256")
    check(ins_f == PIN_CLOSER["insns_n"], "closer insns")
    check(PIN_CLOSER["form"] == "ret0_cc9", "closer form ret0_cc9")
    check(rb(FS, 8).hex() == PIN_CLOSER["head8"], "closer head8")
    check(rb(FS - 4, 4).hex() == PIN_CLOSER["pre4"], "closer pre4 cc4")
    n_pf = 0
    while rb(FE + n_pf, 1) == b"\xcc":
        n_pf += 1
    check(n_pf == PIN_CLOSER["post_cc_n"], "closer postcc 9B")
    cand_f = int(PIN_CLOSER["next_body_cand"], 16)
    check(cand_f == FE + n_pf, "closer next cand")
    check(rb(cand_f, 8).hex() == PIN_CLOSER["next_body_head8"], "closer next head8")
    fcalls = [{"va": "0x%08x" % x.address, "bytes": x.bytes.hex(), "target": x.op_str}
              for x in decode(FS, FE - FS)
              if x.mnemonic == "call" and x.op_str.startswith("0x")]
    check(fcalls == PIN_CLOSER_CALLS, "closer 4 e8 stations exact")
    rb_arms = PIN_CLOSER["ret_arms"]
    check(rb(int(rb_arms[0], 16), 1).hex() == "c3" and
          rb(int(rb_arms[0], 16) + 1, 1) != b"\xcc", "early arm ret non-tail")
    check(rb(int(rb_arms[1], 16), 1).hex() == "c3", "tail arm ret")
    fins = decode(FS, FE - FS)
    fl = fins[-1]
    check(fl.mnemonic == "ret" and fl.op_str == "", "closer tail bare ret")

    # --- Storm thunk 0x6f120628（e0053:16 既档 join 复验） ---
    check(rb(int(PIN_STORM["va"], 16), 6).hex() == PIN_STORM["bytes"], "storm thunk ff25 6B")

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
                nm = "#%d" % (v & 0xFFFF)
            else:
                sb = rb(base + v + 2, 64)
                nm = sb[:sb.find(b"\0")].decode("ascii", "replace")
            slots["0x%08x" % (base + ft + 4 * k)] = "%s!%s" % (dll, nm)
            k += 1
        drva += 20
    for va, nm in PIN_IAT.items():
        check(slots.get(va) == nm, "IAT %s == %s" % (va, nm))

    allpass = all(CHECKS)
    A("RENDER-3350-EV R270 probe: 0x6f163350 own-body 75-insn SEQ + census + wrapper/ctor/helper/closer extents + R267 joins")
    A("")
    A("**主面＝0x6f163350 own-body 全 SEQ（[%s,%s) %dB/%d 条 ret20_cc sha %s…）＝thiscall＋5 栈参"
      % (PIN_MAIN["start"], PIN_MAIN["end"], PIN_MAIN["size"], PIN_MAIN["insns_n"],
         PIN_MAIN["sha256"][:8]))
    A("（ecx=this〔wrapper 透传〕·[ebp+8]=arg1·[ebp+0xc]=arg2·[ebp+0x10]=arg3·[ebp+0x14]=arg4·"
      "[ebp+0x18]=arg5）＝**OsTcp.cpp 域连接对装配面逐句**（标签 %s=%s 机读 R267 既档 join）＝帧"
      % (PIN_TAG["va"], PIN_TAG["cstr"]))
    A("push ebp/mov ebp,esp/sub esp,0x20（32B 局部域）→push ebx/esi/edi→**标签对装填 push 0/push "
      "0xb33（站 0x6f16335b 机读）→ebx=ecx（this 暂存）→push %s/push 0x638→xorps xmm0,xmm0→"
      % PIN_TAG["va"])
    A("movdqu [ebp-0x20]/[ebp-0x10]（32B staging 清零）→call 0x6f120628（FF25 thunk→[0x6f94e678]"
      "＝Storm.dll!#401〔e0053:16 既档 join〕·栈参 (0x638,tag,0xb33,0)·站后零清理＝stdcall）**→"
      "test eax→je 0x6f163397（分配败→A=0）")
    A("＝**构造臂 A＝lea ecx,[ebp-0x20]（staging）→push ecx/push 0/push [ebp+0xc]→mov ecx,eax→push "
      "ebx→call 0x6f15ac40（构造体·thiscall eax·4 栈参 (ebx,arg2,0,&staging)＝extent 本窗新钉）→"
      "esi=eax（对象 A）**＝**第二分配（标签对 0xb39）→构造臂 B＝(ebx,arg1,arg3,&staging)→edi=eax"
      "（对象 B；败→B=0）**")
    A("＝add ebx,0x28（CS=this+0x28）→**EnterCS（[0x6f94e280]@0x6f1633cf）→助体对＝mov ecx,edi/call "
      "0x6f1611f0（[edi+0x14] 域原子递增·extent 本窗新钉）→mov ecx,esi→[esi+0x68]=edi（A→B 互链写）"
      "→call 0x6f1611f0（Inc(&A->0x14)）→mov ecx,[ebp+0x14]→[edi+0x68]=esi（B→A 互链写）**")
    A("＝**委托站窗＝双门（mov ecx,[ebp+0x14]→test→je 0x6f163400（arg4==0）／mov eax,[ebp+0x18]→test→"
      "je 0x6f163400（arg5==0））→push eax=[ebp+0x18]/push ecx=[ebp+0x14]→mov ecx,esi→call 0x6f160540"
      "（R267 主面既档·栈序 arg2 先 arg1 后）**＝**LeaveCS（[0x6f94e284]@0x6f163401）→收尾对＝call "
      "0x6f15f970（esi）／call 0x6f15f970（edi）（断开定谳体·extent 本窗新钉）**")
    A("＝epilogue（%s）＝pop edi/pop esi/pop ebx/mov esp,ebp/pop ebp/**ret 0x14（5 栈参 callee 清理）**"
      "＝单 ret 出口（体内分支全汇合·体内 jmp 全内）＝**own-body ff15 双槽（0x6f94e280/0x6f94e284＝"
      "KERNEL32 Enter/Leave 既档名机读）＋直调五靶全静态 e8（9 站机读）**。" % PIN_MAIN["epi"]["va"])
    A("**边界＝pre cc 墙 5B（前体尾 %s＝call [0x6f94e280] 紧邻·R267 既档 join）／post cc 2B→次体候选 "
      "0x6f163420（head8 558bec6aff6830a9＝**e0341 FUN_6f163420 LOOP 泵既档 join**）＝R267 PIN_HOST "
      % PIN_JOIN_HOST267["prev_tail6"])
    A("四重恒等 live 复验零漂接合**。")
    A("**census 三通道 E8=%d/E9=%d/dw=%d＝单站直接调用·零间引用**＝**caller wrapper 0x6f163000 extent "
      "PIN（本窗新钉）＝[%s,%s) %dB/%d 条 ret4_cc2 sha %s…＝pre 墙 %dB＝R267 分配靶 PIN post cc tail "
      % (len(PIN_CENSUS["e8"]), PIN_CENSUS["e9_n"], PIN_CENSUS["dw_n"],
         PIN_WRAPPER["start"], PIN_WRAPPER["end"], PIN_WRAPPER["size"], PIN_WRAPPER["insns_n"],
         PIN_WRAPPER["sha256"][:8], PIN_WRAPPER["pre_ccwall_n"]))
    A("join（pre8 cc×8 机读）/post cc %dB→次体候选 %s（head8 %s）＝wrapper 形＝mov eax,[ebp+8]→5 域 "
      "push %s（站序机读＝host 栈参 arg5 先装 arg1 后装·call 时栈顶 [esp]=[eax+0x1c]=host arg1）→"
      % (PIN_WRAPPER["post_cc_n"], PIN_WRAPPER["next_body_cand"], PIN_WRAPPER["next_body_head8"],
         "→".join(s.replace("dword ptr ", "") for s in PIN_WRAPPER["push_seq"])))
    A("call 0x6f163350→pop ebp/ret 4＝**ecx 零触碰＝thiscall 透传形〔机械形不猜语义〕**＝wrapper own "
      "census E8=%d（上游站 %s 沿留登记·归容另刀）＝上游站 e8 字节/target 机读恒等。" %
      (PIN_WRAPPER["caller_census"]["e8_n"], PIN_WRAPPER["caller_census"]["site"]))
    A("**callee 谱＝①0x6f120628×2＝FF25 thunk→[0x6f94e678]＝Storm.dll!#401（IAT 机读·序号导入）＝"
      "既档分配原语通道（e0053:16 勘误档 join）＝调度排除域窗不展开＝②0x6f15ac40×2＝构造体 extent PIN "
      "新钉＝[%s,%s) %dB/%d 条 ret16_cc13 sha %s…＝pre4 %s（前体尾 ret4 末字节＋cc 起始）/post cc %dB→"
      % (PIN_CTOR["start"], PIN_CTOR["end"], PIN_CTOR["size"], PIN_CTOR["insns_n"],
         PIN_CTOR["sha256"][:8], PIN_CTOR["pre4"], PIN_CTOR["post_cc_n"]))
    A("次体候选 %s（head8 %s＝非标准序言 c7 形）＝**构造形（站级）＝thiscall 4 栈参→尾调 0x6f15acd0（5 "
      "push 参·沿留）→vt 写 [esi]=0x6f9637c4（站 0x6f15ac59 机读·vt 槽址新登记）→域清零带 {+0x68,+0x6c,"
      % (PIN_CTOR["next_body_cand"], PIN_CTOR["next_body_head8"]))
    A("+0x70,+0x74,+0x80}→链头自指形 [esi+0x78]=esi+0x78（8900）/not eax/[esi+0x7c]=~eax（哨兵对形·"
      "机械形不猜语义）→ret 0x10**〔own-body 逐句沿留另刀〕＝③0x6f1611f0×2＝助体 extent PIN 新钉＝"
      "[%s,%s) %dB/%d 条 ret0_cc5（裸 ret）sha %s…＝head8 %s＝**lea eax,[ecx+0x14]→push eax→call "
      % (PIN_HELPER["start"], PIN_HELPER["end"], PIN_HELPER["size"], PIN_HELPER["insns_n"],
         PIN_HELPER["sha256"][:8], PIN_HELPER["head8"]))
    A("[0x6f94e2b8]＝KERNEL32!InterlockedIncrement（IAT 机读）→裸 ret＝[ecx+0x14] 域原子递增助体"
      "〔机械形〕**＝pre4 cc×4/post cc 5→次体候选 0x6f161200（head8 51ff15b8e2946fc3＝push ecx→call "
      "同槽→ret＝arg 形同槽助体·e0341 FUN_6f161200 引用级在档 join）＝④0x6f160540×1＝**R267 主面既档 "
      "join（fb64ca9b5·205B/83 条 ret8_cc 全 SEQ 在档·零重证）**＝⑤0x6f15f970×2＝断开定谳体 extent PIN "
      "新钉＝[%s,%s) %dB/%d 条 ret0_cc9（裸 ret）sha %s…＝pre4 cc×4/post cc 9→次体候选 %s（head8 %s"
      % (PIN_CLOSER["start"], PIN_CLOSER["end"], PIN_CLOSER["size"], PIN_CLOSER["insns_n"],
         PIN_CLOSER["sha256"][:8], PIN_CLOSER["next_body_cand"], PIN_CLOSER["next_body_head8"]))
    A("＝非标准序言 c7 形）＝**站级形＝thiscall 单参无栈参→查体 call 0x6f164140→test/jne→败臂（eax==0）"
      "push 1/call 0x6f1604a0（e0341 连接断开辅助既档·11 E8 callers 域 join）→早退 ret＝主臂 EnterCS"
      "([esi+0x60]+0x28)→thiscall 0x6f162280([esi+0x60],esi,0)→edi=[esi+0x68]→空门→thiscall "
      "0x6f163280([esi+0x60],esi)→LeaveCS 同址→[esi+0x7c]>0 门→SetEvent([esi+0x60]->0x24)→裸 ret＝双 "
      "ret 臂（0x6f15f986 早退臂 cc=0 非体尾·0x6f15f9d6 体尾）**〔own-body 逐句沿留另刀〕。")
    A("**join＝R267 注记五十五 PIN_HOST 全量 live 复验＝extent/sha/insns/form 四重＋prewall 5B＋prev_tail6"
      "＋postcc 2B＋next head8＋site 窗（bytes/off）＋CS 双槽站＋互链写双站＋标签 push 五站＋e8 站表 9 站"
      "逐站恒等零漂移＝PIN_MAIN/PIN_ALLOC live 四重＋PIN_TAG＝**注记五十五宿主 extent 钉与本面 own-body "
      "全 SEQ 零漂移接合**。")
    A("**沿留移交（R271 起·按需域窗）＝①0x6f15ac40 own-body 逐句（%dB/%d 条 ret16_cc13 extent 本窗已钉·"
      "尾调 0x6f15acd0 沿留）＝②0x6f15f970 own-body 逐句（%dB/%d 条 ret0_cc9 extent 本窗已钉·查体 "
      % (PIN_CTOR["size"], PIN_CTOR["insns_n"], PIN_CLOSER["size"], PIN_CLOSER["insns_n"]))
    A("0x6f164140 域窗另刀）＝③wrapper 0x6f163000 上游站归容（e8 恰 1 站·站址 %s 本窗已登记·宿主域窗"
      "另刀）＝④0x6f163020/0x6f15acb0/0x6f15f9e0 次体候选（head8 本窗新钉/复钉·域窗另刀）＝⑤0x6f15acd0 "
      "引用级（登记不展开）＝⑥0x6f161200 arg 形助体（head8 本窗复钉·e0341 引用级在档）＝⑦R267 清单②③④⑤⑥"
      % PIN_WRAPPER["caller_census"]["site"])
    A("承原样（0x6f162f80 own-body 域窗另刀／0x6f1632e0 引用级／0x6f160610 复钉承原样／.rdata 表形域窗"
      "另刀）＝⑧R265 清单承原样＝**R267 沿留移交①「0x6f163350 own-body 逐句」就此闭合（75 条全 SEQ＋"
      "census 单站归容＋wrapper/构造体/助体/断开体 extent 钉落档不落码）**·本刀落库即收班不自任接续"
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
