# -*- coding: utf-8 -*-
# R271 探针（RENDER-2F80-EV·probe_render_2f80_ev.py）：R267 节沿留移交②主面取证
# ＝0x6f162f80 own-body 体级逐句（取证窗·调度续棒令·零桥 capstone＋PE 直读·零新 REA job）
# ＝主面＝0x6f162f80 own-body 全 SEQ（[0x6f162f80,0x6f162ff5) 117B/40 条 ret4_cc·R267 注记
#   五十五 PIN_ALLOC 十一重 live join）＝thiscall 单栈参（ecx=this·[ebp+8]=arg·ret 4·帧
#   push ebp/mov ebp,esp/push esi·无 cookie）＝**CDataStoreCache<1460> 池取/分配双臂体逐句**：
#   门1 cmp eax,0x5b4（1460 量纲·e0341 join）/ja 0x6f162fa5；门2 esi=[ecx+0x48]/test/jle
#   0x6f162fa5；双门过→快速臂 {add ecx,0x40/call 0x6f167c60（本窗新登记 extent 72B/30
#   ret4_cc·登记不展开）＝池取 (this+0x40,esi)·eax=esi 返回}；否则分配臂 {esi=0x5b4/cmova
#   esi,eax＝esi=max(1460,arg)→push 0/0xf6f/0x6f9636dc("W32\OsTcp.cpp")/lea eax,[esi+0x1c]/
#   push eax→call 0x6f120628＝Storm!#401 分配垫（R269 既档）→块非空 {四域清零 [eax..+0xc]=0/
#   [eax+0x18]=esi 容量写→eax=块指针 ret 4}／块空 {xor eax,eax/mov [eax+0x18],esi＝写 [0x18]
#   ＝null 解引用崩溃形·noreturn·尾 ret 4 静态不可达}}＝caller 恰 1 站 0x6f160597∈0x6f160540
#   （R267 主面·站内偏 0x57·PIN_MAIN live join）＋E9/dw 0＝单静态直调零间接＝姊妹窗缓冲附加面
#   的池取/块装配件。
# ＝join＝R267 PIN_ALLOC 十一重 live（start/end/size/insns/form/sha/pre4 无缝零垫 pre_cc0/
#   head16 含 cmp eax,0x5b4 量纲门/post cc11/next cand 0x6f163000 head8）＋两 e8 站逐位
#   {0x6f162f99→0x6f167c60·0x6f162fbf→0x6f120628}＋caller host==R267 PIN_MAIN live sha/size
#   ＋R269 垫带两件 live（0x6f771a66 18B/3·0x6f120628 垫带 318B/55 sha 9a5157c1…）。
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-2f80-ev-r271/
#   recon→gen_probe），join 常量自 R267/R269 在档探针 ast 提取；零手抄；--write 双跑＋--check 同哈希。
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-2f80-ev.txt")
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
PIN_MAIN = {"start": "0x6f162f80", "end": "0x6f162ff5", "size": 117, "form": "ret4_cc",
    "sha256": "50ec8fb4b7e07076ca048ff09f15ea929fbb4c60369677441122f425964075bd", "insns_n": 40,
    "head16": "558bec8b4508563db405000077178b71", "prev_tail4": "8be55dc3", "pre_cc_n": 0,
    "post_cc_n": 11, "next_cand": "0x6f163000", "next_head8": "558bec8b4508ff70",
    "masked_sha256": "e1b0fce41df47616f7d500510f7231ff80ed0f2809cf5b4a03e867bf45665035",
    "gate1_site": "0x6f162f87", "gate2_load_site": "0x6f162f8e",
    "fast_call_site": "0x6f162f99", "fast_callee": "0x6f167c60",
    "cap_site": "0x6f162fa5", "cap_const": "0x5b4",
    "tag_site": "0x6f162fb1", "tag_line": "0xf6f", "tag_ptr": "0x6f9636dc",
    "alloc_call_site": "0x6f162fbf", "alloc_thunk": "0x6f120628",
    "zero_sites": ["0x6f162fc8", "0x6f162fce", "0x6f162fd5", "0x6f162fdc"],
    "capw_site_ok": "0x6f162fe3", "crash_site": "0x6f162feb",
    "seq": """6f162f80|55|push|ebp
6f162f81|8bec|mov|ebp, esp
6f162f83|8b4508|mov|eax, dword ptr [ebp + 8]
6f162f86|56|push|esi
6f162f87|3db4050000|cmp|eax, 0x5b4
6f162f8c|7717|ja|0x6f162fa5
6f162f8e|8b7148|mov|esi, dword ptr [ecx + 0x48]
6f162f91|85f6|test|esi, esi
6f162f93|7e10|jle|0x6f162fa5
6f162f95|56|push|esi
6f162f96|83c140|add|ecx, 0x40
6f162f99|e8c24c0000|call|0x6f167c60
6f162f9e|8bc6|mov|eax, esi
6f162fa0|5e|pop|esi
6f162fa1|5d|pop|ebp
6f162fa2|c20400|ret|4
6f162fa5|beb4050000|mov|esi, 0x5b4
6f162faa|3bc6|cmp|eax, esi
6f162fac|6a00|push|0
6f162fae|0f47f0|cmova|esi, eax
6f162fb1|686f0f0000|push|0xf6f
6f162fb6|68dc36966f|push|0x6f9636dc
6f162fbb|8d461c|lea|eax, [esi + 0x1c]
6f162fbe|50|push|eax
6f162fbf|e864d6fbff|call|0x6f120628
6f162fc4|85c0|test|eax, eax
6f162fc6|7423|je|0x6f162feb
6f162fc8|c70000000000|mov|dword ptr [eax], 0
6f162fce|c7400400000000|mov|dword ptr [eax + 4], 0
6f162fd5|c7400800000000|mov|dword ptr [eax + 8], 0
6f162fdc|c7400c00000000|mov|dword ptr [eax + 0xc], 0
6f162fe3|897018|mov|dword ptr [eax + 0x18], esi
6f162fe6|5e|pop|esi
6f162fe7|5d|pop|ebp
6f162fe8|c20400|ret|4
6f162feb|33c0|xor|eax, eax
6f162fed|897018|mov|dword ptr [eax + 0x18], esi
6f162ff0|5e|pop|esi
6f162ff1|5d|pop|ebp
6f162ff2|c20400|ret|4"""}

PIN_JOINT_267 = {"main_start": "0x6f160540", "main_end": "0x6f16060d",
    "main_size": 205, "main_sha256": "956fe53cc343d72c91e7df86dd406aae3796351e042490a89dcb7a96ba4a1065",
    "caller_site": "0x6f160597", "caller_bytes": "e8e4290000",
    "alloc_start": "0x6f162f80"}

PIN_JOINT_269 = {"band_start": "0x6f120628", "band_size": 318,
    "band_sha256": "9a5157c1f5e7c76318e22a9caebcd95889fc182be917766543058774da7e39b9", "band_head6": "ff2578e6946f",
    "t1_start": "0x6f771a66", "t1_size": 18, "t1_sha256": "502ffeb9460cb83212740afbb742b4a51b6b5d146bbc5577a9002129667d8a76"}

PIN_C167 = {"start": "0x6f167c60", "end": "0x6f167ca8", "size": 72,
    "insns": 30, "form": "ret4_cc", "sha256": "41c39addef0f0228e86c5ffc18bee3675409548e3fb9180a486e0e49ebd7f69c",
    "head8": "558bec8b450885c0", "prev_tail3": "c20400", "pre_cc_n": 8,
    "post_cc_n": 8, "next_head8": "558bec8b550885d2"}

PIN_CENSUS = {"e8": ["0x6f160597"], "e9": [], "dw": []}

PIN_STATION = {"before": """0|0885db74748b|or|byte ptr [ebp - 0x748b8b25], al
6|75fc|jne|0x6f16058f
8|53|push|ebx
9|8b4e60|mov|ecx, dword ptr [esi + 0x60]""", "after": """0|53|push|ebx
1|57|push|edi
2|894508|mov|dword ptr [ebp + 8], eax
5|8d481c|lea|ecx, [eax + 0x1c]
8|897010|mov|dword ptr [eax + 0x10], esi
b|51|push|ecx
c|895814|mov|dword ptr [eax + 0x14], ebx""",
               "host_cand": "0x6f160540"}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    if not args.write and not args.check:
        ap.error("need --write or --check")

    # --- JOIN R267：PIN_MAIN live＋caller 站字节 ---
    ms, me = int(PIN_JOINT_267["main_start"], 16), int(PIN_JOINT_267["main_end"], 16)
    mb = rb(ms, me - ms)
    check(hashlib.sha256(mb).hexdigest() == PIN_JOINT_267["main_sha256"], "r267 main live sha")
    check((me - ms) == PIN_JOINT_267["main_size"], "r267 main live size")
    cs = int(PIN_JOINT_267["caller_site"], 16)
    check(rb(cs, 5).hex() == PIN_JOINT_267["caller_bytes"], "r267 caller site bytes")
    rel = struct.unpack_from("<i", rb(cs, 5), 1)[0]
    check(cs + 5 + rel == int(PIN_JOINT_267["alloc_start"], 16), "caller target == 0x6f162f80")

    # --- JOIN R269：垫带两件 live ---
    bs = int(PIN_JOINT_269["band_start"], 16)
    check(rb(bs, 6).hex() == PIN_JOINT_269["band_head6"], "r269 band head ff25 live")
    bsha, bn, bi = body_pin(bs, bs + PIN_JOINT_269["band_size"])
    check(bn == PIN_JOINT_269["band_size"] and bsha == PIN_JOINT_269["band_sha256"],
          "r269 band 318B/55 live")
    t1 = int(PIN_JOINT_269["t1_start"], 16)
    check(hashlib.sha256(rb(t1, PIN_JOINT_269["t1_size"])).hexdigest() == PIN_JOINT_269["t1_sha256"],
          "r269 1a66 live sha")

    # --- 主面 0x6f162f80 own-body ---
    S, E = int(PIN_MAIN["start"], 16), int(PIN_MAIN["end"], 16)
    insns = decode(S, E - S)
    body = rb(S, E - S)
    sha_m = hashlib.sha256(body).hexdigest()
    check(E - S == PIN_MAIN["size"], "main size 117")
    check(len(insns) == PIN_MAIN["insns_n"], "main insns_n 40")
    check(sha_m == PIN_MAIN["sha256"], "main sha256（R267 PIN_ALLOC join）")
    check(PIN_MAIN["form"] == "ret4_cc", "main form ret4_cc")
    check(rb(S, 16).hex() == PIN_MAIN["head16"], "main head16 join（含 cmp eax,0x5b4 量纲门）")
    check(rb(S - 4, 4).hex() == PIN_MAIN["prev_tail4"], "main prev tail4 8be55dc3（无缝零垫）")
    check(PIN_MAIN["pre_cc_n"] == 0 and cc_run(S) == 0, "main pre cc 0（无缝）")
    check(cc_run(E) == PIN_MAIN["post_cc_n"], "main post cc 11")
    check(E + PIN_MAIN["post_cc_n"] == int(PIN_MAIN["next_cand"], 16), "main next cand 0x6f163000")
    check(rb(int(PIN_MAIN["next_cand"], 16), 8).hex() == PIN_MAIN["next_head8"], "main next head8")
    check(fmt_seq(insns) == PIN_MAIN["seq"].strip(), "main SEQ 40 rows exact")
    # 结构锚
    g1 = next(i for i in insns if i.address == int(PIN_MAIN["gate1_site"], 16))
    check(g1.mnemonic == "cmp" and g1.op_str == "eax, 0x5b4", "gate1 cmp eax,0x5b4")
    check(rb(int(PIN_MAIN["fast_call_site"], 16), 5).hex() == "e8c24c0000", "fast call bytes")
    fa = int(PIN_MAIN["fast_call_site"], 16)
    relf = struct.unpack_from("<i", rb(fa, 5), 1)[0]
    check(fa + 5 + relf == int(PIN_MAIN["fast_callee"], 16), "fast callee 0x6f167c60")
    capr = next(i for i in insns if i.address == int(PIN_MAIN["cap_site"], 16))
    check(capr.mnemonic == "mov" and capr.op_str == "esi, 0x5b4", "cap const esi,0x5b4")
    tg = next(i for i in insns if i.address == int(PIN_MAIN["tag_site"], 16))
    check(tg.mnemonic == "push" and tg.op_str == "0xf6f", "alloc tag push 0xf6f")
    check(rb(int(PIN_MAIN["tag_site"], 16) + 5, 5).hex() == "68dc36966f",
          "tag ptr push 0x6f9636dc")
    aa = int(PIN_MAIN["alloc_call_site"], 16)
    check(rb(aa, 5).hex() == "e864d6fbff", "alloc call bytes")
    rela = struct.unpack_from("<i", rb(aa, 5), 1)[0]
    check(aa + 5 + rela == int(PIN_MAIN["alloc_thunk"], 16), "alloc callee 0x6f120628")
    for zs in PIN_MAIN["zero_sites"]:
        check(rb(int(zs, 16), 3).hex().startswith("c7"), "zero row c7 @%s" % zs)
    check(rb(int(PIN_MAIN["capw_site_ok"], 16), 3).hex() == "897018", "cap write [eax+0x18] ok-arm")
    check(rb(int(PIN_MAIN["crash_site"], 16), 2).hex() == "33c0", "crash arm xor eax,eax")
    check(rb(int(PIN_MAIN["crash_site"], 16) + 2, 3).hex() == "897018",
          "crash arm mov [eax+0x18],esi（eax=0 写 [0x18]＝null deref 崩溃形）")

    # --- 新登记 callee 0x6f167c60 extent（登记不展开） ---
    d0s, d0e = int(PIN_C167["start"], 16), int(PIN_C167["end"], 16)
    sha_d, n_d, i_d = body_pin(d0s, d0e)
    check(n_d == PIN_C167["size"] and sha_d == PIN_C167["sha256"] and i_d == PIN_C167["insns"],
          "c167 extent 72B/30")
    check(PIN_C167["form"] == "ret4_cc", "c167 form")
    check(rb(d0s, 8).hex() == PIN_C167["head8"], "c167 head8")
    check(rb(d0s - PIN_C167["pre_cc_n"] - 3, 3).hex() == PIN_C167["prev_tail3"], "c167 prev tail3")
    check(cc_run(d0e) == PIN_C167["post_cc_n"], "c167 post cc")
    check(rb(d0e + PIN_C167["post_cc_n"], 8).hex() == PIN_C167["next_head8"], "c167 next head8")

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
    check(["0x%08x" % x for x in e8] == PIN_CENSUS["e8"], "census e8 == [0x6f160597]")
    check(["0x%08x" % x for x in e9] == PIN_CENSUS["e9"], "census e9 == 0")
    dw_vas = []
    for off in hits:
        va = None
        for s in secs:
            if s[3] <= off < s[3] + s[4]:
                va = s[1] + (off - s[3])
        dw_vas.append("0x%08x:%s" % (va, sec_of(va)) if va is not None else "file:0x%08x" % off)
    check(dw_vas == PIN_CENSUS["dw"], "census dw == 0")

    # --- caller 站窗（本棒 facts 逐位·偏移基点 va0/site+5）＋host==0x6f160540 ---
    site = int(PIN_JOINT_267["caller_site"], 16)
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
    check(NL.join("%x|%s|%s|%s" % r for r in rows) == PIN_STATION["before"],
          "caller station before join")
    after_ins = []
    _va = site + 5
    while len(after_ins) < 7:
        _b = rb(_va, 16)
        _ins = next(md.disasm(_b, _va))
        after_ins.append(_ins)
        _va += _ins.size
    check(NL.join("%x|%s|%s|%s" % (r.address - (site + 5), r.bytes.hex(), r.mnemonic, r.op_str)
                  for r in after_ins) == PIN_STATION["after"],
          "caller station after join（偏移基点 site+5）")
    hc = int(PIN_STATION["host_cand"], 16)
    hend, hkind = None, None
    va = hc
    while va - hc < 20000:
        bb = rb(va, 16)
        if not bb or bb[0] == 0xCC:
            hend, hkind = va, "cc_wall"
            break
        ins = next(md.disasm(bb, va))
        nxt = va + ins.size
        if ins.mnemonic == "ret" and rb(nxt, 1) == b"\xcc":
            hend, hkind = nxt, "ret%s_cc" % ins.op_str
            break
        va = nxt
    check(hkind == "ret8_cc" and hend == me, "host body-walk == 0x6f160540 ret8_cc end==R267 main end")

    allpass = all(CHECKS)
    A("RENDER-2F80-EV R271 probe: 0x6f162f80 own-body 40-insn SEQ + census + R267/R269 joins")
    A("")
    A("**主面＝0x6f162f80 own-body 全 SEQ（[0x6f162f80,0x6f162ff5) 117B/40 条 ret4_cc sha %s…＝"
      % PIN_MAIN["sha256"][:8])
    A("R267 注记五十五 PIN_ALLOC 十一重 live join＝pre4 8be55dc3 无缝零垫 pre_cc0／post cc11→候选"
      " 0x6f163000 head8 558bec8b4508ff70·head16 558bec8b4508563db405000077178b71＝55/8bec＋mov"
      " eax,[ebp+8]＋cmp eax,0x5b4 量纲门识别级）＝thiscall 单栈参（ecx=this·[ebp+8]=arg·ret 4·帧")
    A("push ebp/mov ebp,esp/push esi·无 cookie）＝**CDataStoreCache<1460> 池取/分配双臂体逐句**＝"
      "门1 cmp eax,0x5b4/ja 0x6f162fa5（>1460→分配臂）＋门2 esi=[ecx+0x48]/test/jle（≤0→分配臂）＝")
    A("快速臂 {add ecx,0x40/push esi→**call 0x6f167c60（站 0x6f162f99·本窗新登记 extent"
      " [0x6f167c60,0x6f167ca8) 72B/30 ret4_cc sha %s…＝登记不展开）**＝池取 (this+0x40,esi)"
      "→eax=esi 返回 ret 4}／分配臂 {esi=0x5b4/cmp eax,esi/cmova esi,eax＝esi=max(1460,arg)"
      % PIN_C167["sha256"][:8])
    A("→push 0/**push 0xf6f**（行号标签 3951）/push 0x6f9636dc(\"W32\\OsTcp.cpp\")/lea eax,"
      "[esi+0x1c]（0x1c+容量＝块大小）/push eax→**call 0x6f120628（站 0x6f162fbf）＝Storm!#401"
      " 分配垫（R269 既档 join）**→块非空 {[eax]=[eax+4]=[eax+8]=[eax+0xc]=0 四域清零/"
      "[eax+0x18]=esi 容量写→eax=块指针 ret 4}／**块空崩溃臂 {xor eax,eax/mov dword ptr"
      " [eax+0x18],esi＝eax=0 写 [0x18]＝null 解引用崩溃形·noreturn·尾 ret 4 静态不可达}**")
    A("＝机械解·块域 {+0x00..+0x0c 四域/+0x18 容量}·Storm 失败语义＝返回 0→体选 null deref fail-fast"
      "（机械形·语义不猜）＝体内跳转全在体（ja/jle/je 靶逐点核）＝caller 恰 1 站 0x6f160597∈"
      "0x6f160540（R267 主面·站内偏 0x57·**PIN_MAIN live sha/size join＋host body-walk end=="
      "R267 main end**）＋E9 0＋dw 0＝单静态直调零间接＝姊妹窗缓冲附加面（call 0x6f162f80 ecx=[esi+0x60]")
    A("·栈参 ebx＝注记五十五既钉）的池取/块装配件＝CDataStoreCache<1460> 管线三级闭合（O540 附加面→"
      "2F80 池取/分配→167C60 池取原语/Storm!#401 分配垫）。")
    A("**join＝R267 PIN_ALLOC 十一重 live（start/end/size/insns/form/sha/pre4 无缝零垫 pre_cc0/"
      "head16/post cc11/next cand＋head8）＋两 e8 站逐位 join（0x6f162f99→0x6f167c60·0x6f162fbf→"
      "0x6f120628）＋R267 PIN_MAIN live（sha/size＋caller host==0x6f160540）＋R269 垫带两件 live"
      "（0x6f771a66 18B sha %s…·0x6f120628 318B/55 sha %s…）**。"
      % (PIN_JOINT_269["t1_sha256"][:8], PIN_JOINT_269["band_sha256"][:8]))
    A("**沿留移交（R272 起·按需域窗）＝①0x6f167c60 own-body 逐句（72B/30 ret4_cc extent 本窗已钉·"
      "登记不展开）＝②次体候选 0x6f163000（head8 558bec8b4508ff70 本窗复钉·登记不展开）＝③"
      "[ecx+0x48]/[this+0x40] 池域写方＝CDataStoreCache 域窗＝④崩溃臂 Storm!#401 失败语义他机"
      "承原样＝⑤R267 清单①③④⑤⑥＋R269 清单①③④⑤承原样＝**R267 沿留移交②就此闭合（40 条逐句＋"
      "census＋新登记 callee extent＋caller 谱落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕。")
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
