# -*- coding: utf-8 -*-
# R261 探针（RENDER-OCC390-EV·probe_render_occ390_ev.py）：R260 沿留移交①主面取证
# ＝0x6f160390 宿主 own-body 逐句（OsTcp 链宿主新钉·锁域窗·取证窗·零桥 capstone＋PE 直读·零新 REA job）
# ＝查库先行＝既档引用即闭：extent/站级＝battle e0328 R581 增补五十四⑥『FUN_6f160390 240B/62（0x6fbe34e8·
#   大体沿留）＋FUN_6f161340 599B/163』＋e0067（FUN_6f161210 七件链成员·DAT_6fbe3520 全局锚·FUN_6f161340
#   ＝W32\OsTcp.cpp 初始化 1588B 读法）＋R259 PIN_G（gate 站 0x6f1603a4）＋R260 PIN_S（E 槽 push 站
#   0x6f160470·宿主 0x6f160390 最近序言钉）＋E-0221（0x6f1206ac＝Storm.dll!Ordinal_541 关档 thunk）＋
#   e0341ev41（FUN_6f1600b0＝BattleNet 连接失败清理路径同体）＝空洞＝own-body 逐句＋六旗位计数域结构＋
#   caller census（本窗）。
# ＝语义定谳（机读）＝BattleNet/OsTcp 网络栈模块拆卸编排体＝ecx=旗位掩码参→0x6f161210(&旗) 前置站（e0067
#   七件链 join）→惰建门 0x6f157790 进 unit E CS→单例 [0x6fbe3520] 空门早退→六旗位释放域 {bit→dec 计数
#   →零才 call 钩子（ecx=单例）}＝{bit1→0x6fbe3510→0x6f1667c0·bit2→0x6fbe351c→0x6f161b10·bit5→
#   0x6fbe3518→0x6f161b10（复用）·bit4→0x6fbe3514→0x6f167ff0·bit0→0x6fbe350c→0x6f163120·bit3→
#   0x6fbe3508→0x6f15de40}（六域新钉）→无条件 0x6f1600b0（e0341ev41 既档语境 join）→锚置换 {旧锚
#   [0x6fbe34dc] 暂存→[0x6fbe3520]=0 清零站→旧锚非零 push→call Storm!541 0x6f1206ac（E-0221 关档 join）
#   →[0x6fbe34dc]=0}→LeaveCS〔E 槽 0x6fbe34ec·IAT 0x6f94e284〕→ret＝caller census＝E8 恰 1 站 0x6f161568
#   ∈FUN_6f161340（extent 599B/163 ret_cc9＝e0328 既档 extent join·OsTcp init 宿主内调拆卸体＝重置路径形）
#   ＋E9 恰 1 站 0x6f1646a0∈宿主 0x6f164640（新钉）＋dw 0。
# ＝join 基准＝R257 PIN（iat）＋R259 PIN_G（gate census 互窗）＋R260 PIN_S（E 槽站/宿主互窗）ast 直读零手抄；
#   --write 双跑＋--check 复跑同哈希；零 War3.exe 启动/attach/运行期探针；零视觉判读；全量未跑〔多窗口令〕。
import argparse
import ast
import hashlib
import io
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-occ390-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"

TEXT = next(s for s in secs if s[0] == ".text")
_TVA, _TVSZ, _TROFF, _TRSZ = TEXT[1], TEXT[2], TEXT[3], TEXT[4]
_TBLOB = data[_TROFF:_TROFF + _TRSZ]

JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")

PASS = 0
FAIL = 0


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
        except Exception:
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
                if external:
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
            if nb3[:3] in (bytes.fromhex("558bec"), bytes.fromhex("8bff55"),
                           bytes.fromhex("568bf1")):
                return seq, nxt, "ret_seamless_prologue", jmax, rets
            return seq, nxt, "ret_true_pad", jmax, rets
        va = nxt
        if len(seq) > cap:
            return seq, va, "too_long", jmax, rets


def fmt_seq(seq):
    return NL.join("%x|%s|%s|%s" % (o, h, m, s) for o, h, m, s in seq)


def seq_map(seq):
    return dict((x[0], (x[1], x[2], x[3])) for x in seq)


def rel_census(op, target):
    hits = []
    i = 0
    n = len(_TBLOB)
    while i + 5 <= n:
        if _TBLOB[i] == op:
            rel = struct.unpack_from("<i", _TBLOB, i + 1)[0]
            if (_TVA - base) + i + 5 + rel == target - base:
                hits.append(_TVA + i)
        i += 1
    return hits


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


def load_pin(fn, name="PIN"):
    src = io.open(os.path.join(HERE, fn), encoding="utf-8").read()
    for node in ast.walk(ast.parse(src)):
        if (isinstance(node, ast.Assign) and len(node.targets) == 1
                and isinstance(node.targets[0], ast.Name) and node.targets[0].id == name):
            return ast.literal_eval(node.value)
    raise SystemExit("PIN %s not found: " % name + fn)


P257 = load_pin("probe_render_lockvt_ev.py")
PG = load_pin("probe_render_gate790_ev.py", name="PIN_G")
PS = load_pin("probe_render_spinflag_ev.py", name="PIN_S")

# PIN_O＝本窗机械读数（builder .local/render-occ390-ev-r261/recon4.py＋gen_probe3 注入零手抄）
PIN_O = {
    "body": {
        "start": "0x6f160390",
        "size": 240,
        "insns": 62,
        "kind": "ret_seamless_prologue",
        "rets": [
            239
        ],
        "sha": "b65624562977951fb4995acc3be2a5efa1f3303893fc823897a903c1f7b4d429",
        "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|51|push|ecx\n4|894dfc|mov|dword ptr [ebp - 4], ecx\n7|8d4dfc|lea|ecx, [ebp - 4]\na|e8710e0000|call|0x6f161210\nf|b9e834be6f|mov|ecx, 0x6fbe34e8\n14|e8e773ffff|call|0x6f157790\n19|833d2035be6f00|cmp|dword ptr [0x6fbe3520], 0\n20|0f84ba000000|je|0x6f160470\n26|8b45fc|mov|eax, dword ptr [ebp - 4]\n29|a802|test|al, 2\n2b|7416|je|0x6f1603d3\n2d|ff0d1035be6f|dec|dword ptr [0x6fbe3510]\n33|750e|jne|0x6f1603d3\n35|8b0d2035be6f|mov|ecx, dword ptr [0x6fbe3520]\n3b|e8f0630000|call|0x6f1667c0\n40|8b45fc|mov|eax, dword ptr [ebp - 4]\n43|a804|test|al, 4\n45|7406|je|0x6f1603dd\n47|ff0d1c35be6f|dec|dword ptr [0x6fbe351c]\n4d|a820|test|al, 0x20\n4f|7416|je|0x6f1603f7\n51|ff0d1835be6f|dec|dword ptr [0x6fbe3518]\n57|750e|jne|0x6f1603f7\n59|8b0d2035be6f|mov|ecx, dword ptr [0x6fbe3520]\n5f|e81c170000|call|0x6f161b10\n64|8b45fc|mov|eax, dword ptr [ebp - 4]\n67|a810|test|al, 0x10\n69|7416|je|0x6f160411\n6b|ff0d1435be6f|dec|dword ptr [0x6fbe3514]\n71|750e|jne|0x6f160411\n73|8b0d2035be6f|mov|ecx, dword ptr [0x6fbe3520]\n79|e8e27b0000|call|0x6f167ff0\n7e|8b45fc|mov|eax, dword ptr [ebp - 4]\n81|a801|test|al, 1\n83|7416|je|0x6f16042b\n85|ff0d0c35be6f|dec|dword ptr [0x6fbe350c]\n8b|750e|jne|0x6f16042b\n8d|8b0d2035be6f|mov|ecx, dword ptr [0x6fbe3520]\n93|e8f82c0000|call|0x6f163120\n98|8b45fc|mov|eax, dword ptr [ebp - 4]\n9b|a808|test|al, 8\n9d|7441|je|0x6f160470\n9f|ff0d0835be6f|dec|dword ptr [0x6fbe3508]\na5|7539|jne|0x6f160470\na7|8b0d2035be6f|mov|ecx, dword ptr [0x6fbe3520]\nad|e8fed9ffff|call|0x6f15de40\nb2|8b0d2035be6f|mov|ecx, dword ptr [0x6fbe3520]\nb8|e863fcffff|call|0x6f1600b0\nbd|a1dc34be6f|mov|eax, dword ptr [0x6fbe34dc]\nc2|c7052035be6f00000000|mov|dword ptr [0x6fbe3520], 0\ncc|85c0|test|eax, eax\nce|7410|je|0x6f160470\nd0|50|push|eax\nd1|e84602fcff|call|0x6f1206ac\nd6|c705dc34be6f00000000|mov|dword ptr [0x6fbe34dc], 0\ne0|ff35ec34be6f|push|dword ptr [0x6fbe34ec]\ne6|ff1584e2946f|call|dword ptr [0x6f94e284]\nec|8be5|mov|esp, ebp\nee|5d|pop|ebp\nef|c3|ret|"
    },
    "iat_uses": {
        "0x6f94e284": "KERNEL32.dll!LeaveCriticalSection"
    },
    "callees": [
        [
            "0x6f16039a",
            "0x6f161210"
        ],
        [
            "0x6f1603a4",
            "0x6f157790"
        ],
        [
            "0x6f1603cb",
            "0x6f1667c0"
        ],
        [
            "0x6f1603ef",
            "0x6f161b10"
        ],
        [
            "0x6f160409",
            "0x6f167ff0"
        ],
        [
            "0x6f160423",
            "0x6f163120"
        ],
        [
            "0x6f16043d",
            "0x6f15de40"
        ],
        [
            "0x6f160448",
            "0x6f1600b0"
        ],
        [
            "0x6f160461",
            "0x6f1206ac"
        ]
    ],
    "callers_e8": [
        "0x6f161568"
    ],
    "callers_e9": [
        "0x6f1646a0"
    ],
    "dw_file_count": 0,
    "domains": [
        {
            "bit": 2,
            "bitoff": 41,
            "cnt": "0x6fbe3510",
            "dec_off": 45,
            "hook": "0x6f1667c0",
            "call_off": 59
        },
        {
            "bit": 4,
            "bitoff": 67,
            "cnt": "0x6fbe351c",
            "dec_off": 71,
            "hook": None,
            "call_off": None
        },
        {
            "bit": 32,
            "bitoff": 77,
            "cnt": "0x6fbe3518",
            "dec_off": 81,
            "hook": "0x6f161b10",
            "call_off": 95
        },
        {
            "bit": 16,
            "bitoff": 103,
            "cnt": "0x6fbe3514",
            "dec_off": 107,
            "hook": "0x6f167ff0",
            "call_off": 121
        },
        {
            "bit": 1,
            "bitoff": 129,
            "cnt": "0x6fbe350c",
            "dec_off": 133,
            "hook": "0x6f163120",
            "call_off": 147
        },
        {
            "bit": 8,
            "bitoff": 155,
            "cnt": "0x6fbe3508",
            "dec_off": 159,
            "hook": "0x6f15de40",
            "call_off": 173
        }
    ],
    "ext340": {
        "start": "0x6f161340",
        "size": 599,
        "insns": 163,
        "kind": "ret_cc9",
        "sha": "34c87a1eb89943b2200655640c072be61e6ba8a7d5b6c2a976494638715cc9fa"
    },
    "e9_host": "0x6f164640",
    "station_gate": "0x6f1603a4",
    "station_leave_push": "0x6f160470",
    "anchor_old": "0x6fbe34dc",
    "singleton": "0x6fbe3520",
    "storm541": "0x6f1206ac",
    "uncond_hook": "0x6f1600b0",
    "uncond_off": 184,
    "preciser": "0x6f161210"
}

ANCHORS = [
    (0x04, "894dfc", "mov", "dword ptr [ebp - 4], ecx"),
    (0x0a, "e8710e0000", "call", "0x6f161210"),
    (0x0f, "b9e834be6f", "mov", "ecx, 0x6fbe34e8"),
    (0x14, "e8e773ffff", "call", "0x6f157790"),
    (0x19, "833d2035be6f00", "cmp", "dword ptr [0x6fbe3520], 0"),
    (0x20, "0f84ba000000", "je", "0x6f160470"),
    (0x29, "a802", "test", "al, 2"),
    (0x2d, "ff0d1035be6f", "dec", "dword ptr [0x6fbe3510]"),
    (0x3b, "e8f0630000", "call", "0x6f1667c0"),
    (0x43, "a804", "test", "al, 4"),
    (0x47, "ff0d1c35be6f", "dec", "dword ptr [0x6fbe351c]"),
    (0x4D, "a820", "test", "al, 0x20"),
    (0x67, "a810", "test", "al, 0x10"),
    (0x81, "a801", "test", "al, 1"),
    (0x9b, "a808", "test", "al, 8"),
    (0xb2, "8b0d2035be6f", "mov", "ecx, dword ptr [0x6fbe3520]"),
    (0xb8, "e863fcffff", "call", "0x6f1600b0"),
    (0xbd, "a1dc34be6f", "mov", "eax, dword ptr [0x6fbe34dc]"),
    (0xc2, "c7052035be6f00000000", "mov", "dword ptr [0x6fbe3520], 0"),
    (0xd1, "e84602fcff", "call", "0x6f1206ac"),
    (0xd6, "c705dc34be6f00000000", "mov", "dword ptr [0x6fbe34dc], 0"),
    (0xe0, "ff35ec34be6f", "push", "dword ptr [0x6fbe34ec]"),
    (0xe6, "ff1584e2946f", "call", "dword ptr [0x6f94e284]"),
    (0xef, "c3", "ret", ""),
]


def anchor_check(seq, anchors, tag):
    m = seq_map(seq)
    for off, hh, mn, op in anchors:
        got = m.get(off)
        check(got is not None and got[0] == hh and got[1] == mn and got[2] == op,
              "%s anchor %x" % (tag, off))


def verify():
    p = PIN_O
    g = int(p["body"]["start"], 16)
    # ①主角 own-body 恒等
    seq, iend, kind, _jm, rets = walk(g)
    size = iend - g
    check(size == p["body"]["size"], "occ390 size")
    check(len(seq) == p["body"]["insns"], "occ390 insns")
    check(kind == p["body"]["kind"], "occ390 kind")
    check(rets == p["body"]["rets"], "occ390 rets")
    check(hashlib.sha256(rb(g, size)).hexdigest() == p["body"]["sha"], "occ390 sha")
    check(fmt_seq(seq) == p["body"]["seq"], "occ390 seq")
    anchor_check(seq, ANCHORS, "occ390")
    # ②六旗位释放域结构机读（bit/dec/零钩子站逐位·bit2＝仅递减形）
    m = seq_map(seq)
    for d in p["domains"]:
        exp = ("al, %d" % d["bit"]) if d["bit"] < 0x10 else ("al, 0x%02x" % d["bit"])
        check(m.get(d["bitoff"]) == ("a8%02x" % d["bit"], "test", exp),
              "domain bit%d test @%x" % (d["bit"], d["bitoff"]))
        check(m.get(d["dec_off"]) is not None and m[d["dec_off"]][1] == "dec"
              and m[d["dec_off"]][0] == "ff0d" + bytes.fromhex(d["cnt"][2:])[::-1].hex(),
              "domain bit%d dec cnt" % d["bit"])
        if d["hook"] is not None:
            check(m.get(d["call_off"]) is not None and m[d["call_off"]][1] == "call"
                  and m[d["call_off"]][2] == d["hook"], "domain bit%d hook" % d["bit"])
    check(m.get(0x45) == ("7406", "je", "0x%08x" % (g + 0x4D)),
          "bit2 je target == next test (dec-only domain)")
    cnts = [d["cnt"] for d in p["domains"]]
    check(len(set(cnts)) == 6, "six distinct counters")
    hooks = sorted(set(d["hook"] for d in p["domains"] if d["hook"]))
    check(hooks == sorted(["0x6f1667c0", "0x6f161b10", "0x6f167ff0", "0x6f163120", "0x6f15de40"]),
          "hook set (5 distinct·0x6f161b10 bit5 域独用)")
    # ②' jcc census 13 条全体内（8 je／5 jne）
    jc = [x for x in seq if x[2] in JCC]
    check(len(jc) == 13, "occ390 jcc count == 13")
    check(all(g <= int(x[3], 16) < iend for x in jc), "occ390 jcc targets all in-body")
    # ③IAT 机读
    slots = import_slots()
    for k, v in p["iat_uses"].items():
        check(slots[int(k, 16)] == v, "iat %s" % k)
    # ④callee census：9 站 join PIN＋首 callee 0x6f161210（e0067 join）＋gate 站互窗 join R259 census
    body_callees = []
    for off, hh, mn, op in seq:
        if mn == "call" and hh[:2] == "e8" and len(hh) == 10:
            rel = struct.unpack("<i", bytes.fromhex(hh[2:]))[0]
            body_callees.append(("0x%08x" % (g + off), "0x%08x" % (g + off + 5 + rel)))
    check(sorted(body_callees) == sorted(tuple(x) for x in p["callees"]), "occ390 callee census 9 join")
    check(body_callees[0][1] == p["preciser"], "first callee == 0x6f161210 (e0067 join)")
    check(("0x%08x" % int(p["station_gate"], 16), "0x6f157790") in body_callees,
          "gate station 0x6f1603a4 in body")
    check(int(p["station_gate"], 16) in [int(x, 16) for x in PG["census_e8"]],
          "gate station in R259 census (cross-window join)")
    check(int(p["station_leave_push"], 16) in [int(x, 16) for v in PS["u4"].values() for x in v],
          "E-slot push station in R260 census (cross-window join)")
    # ⑤caller census：E8 恰 1（∈FUN_6f161340 extent join）＋E9 恰 1（宿主 join）＋dw 0
    check([hex(x) for x in sorted(rel_census(0xE8, g))] == sorted(p["callers_e8"]),
          "caller E8 census")
    check([hex(x) for x in sorted(rel_census(0xE9, g))] == sorted(p["callers_e9"]),
          "caller E9 census")
    check(dw_file_census(g) == [], "dw file census == 0")
    e340 = walk(0x6F161340)
    e340_size = e340[1] - 0x6F161340
    check(e340_size == int(p["ext340"]["size"], 0) if isinstance(p["ext340"]["size"], str)
          else e340_size == p["ext340"]["size"], "FUN_6f161340 size join (599)")
    check(len(e340[0]) == p["ext340"]["insns"], "FUN_6f161340 insns join (163)")
    check(e340[2] == p["ext340"]["kind"], "FUN_6f161340 kind join")
    check(hashlib.sha256(rb(0x6F161340, e340_size)).hexdigest() == p["ext340"]["sha"],
          "FUN_6f161340 sha join")
    check(int(p["callers_e8"][0], 16) >= 0x6F161340 and int(p["callers_e8"][0], 16) < e340[1],
          "E8 caller inside FUN_6f161340")
    check(rel_census(0xE9, g) == [int(p["callers_e9"][0], 16)], "E9 site exact")


def render_summary():
    L = []
    A = L.append
    A("R261 RENDER-OCC390-EV＝render 台账 R261＝R260 沿留移交①兑现（0x6f160390 宿主 own-body 逐句·OsTcp 链宿主·锁域窗取证窗·同会话续棒〔前身＝本会话 RENDER-SPINFLAG-EV R260 已落库 d16fedd76 收班〕·零桥 capstone＋PE 直读·零新 REA job〔查库先行＝extent/站级＝e0328 R581 增补五十四⑥『240B/62·大体沿留』＋FUN_6f161340 599B/163 既档 extent join＋e0067（FUN_6f161210 七件链/DAT_6fbe3520 全局锚/OsTcp.cpp 初始化）＋R259 PIN_G gate 站 0x6f1603a4＋R260 PIN_S E 槽站 0x6f160470/宿主钉＋E-0221 Storm!541 thunk 0x6f1206ac＋e0341ev41 FUN_6f1600b0 清理路径语境＝空洞＝own-body 逐句＋六旗位计数域结构＋caller census〕）＝验证＝evidence/parsers/probe_render_occ390_ev.py --write 双跑＋--check 复跑同哈希（计数见命令行·主角恒等＋24 站锚表＋六域三站逐位＋IAT＋9 callee census＋caller E8/E9/dw＋FUN_6f161340 extent join＋R259/R260 互窗 join）＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零 crates＝全量未跑〔多窗口令〕。")
    A("主面＝**FUN_6f160390 own-body 逐句（extent [0x6f160390,0x6f160480) 240B/62 ret_seamless_prologue rets[239] sha b65624562977951f…d429＝e0328 R581 站级『240B/62』既档 extent join恒等·尾 ret 0xef 零垫直连邻体 0x6f160480（序言 56 8b f1＝e0328『56 8b f1 序言』读法即邻体序言串·非本体检勘正）**＝**BattleNet/OsTcp 网络栈模块拆卸编排体**＝逐句 {0x04 [ebp-4]=ecx（旗位掩码参·ecx 传参形）→0x0a call 0x6f161210(ecx=&旗)（前置站·e0067 七件链 join）→0x0f–0x14 惰建门 mov ecx,0x6fbe34e8→call 0x6f157790（R259 census 站 0x6f1603a4 join＝进 unit E CS）→0x19–0x20 单例空门 cmp [0x6fbe3520],0（e0067 DAT 全局锚 join）je 0x6f160470＝LeaveCS 尾块→**六旗位释放域 {bit→dec 计数→零才 call 钩子（ecx=单例）}**＝{0x29 bit1→dec [0x6fbe3510]→call 0x6f1667c0｜0x43 bit2→dec [0x6fbe351c]（**仅递减形·无独立钩子站·je 0x45 靶=次 test 0x4d**）｜0x4d bit5→dec [0x6fbe3518]→call 0x6f161b10｜0x67 bit4→dec [0x6fbe3514]→call 0x6f167ff0｜0x81 bit0→dec [0x6fbe350c]→call 0x6f163120｜0x9b bit3→dec [0x6fbe3508]→call 0x6f15de40}（六计数域＋五钩子全库新钉·bit2 域仅递减形＝钩子语义沿留域窗）→0xb2–0xb8 无条件收尾 call 0x6f1600b0（单例参·e0341ev41 既档语境＝BattleNet 连接失败清理路径同体 join）→0xbd–0xd6 **锚置换** {eax=[0x6fbe34dc]（旧锚暂存）→[0x6fbe3520]=0（清零站）→旧锚非零 push→call 0x6f1206ac（E-0221 既档＝Storm.dll!Ordinal_541 关档 thunk）→[0x6fbe34dc]=0}→0xe0–0xe6 push [0x6fbe34ec]→call LeaveCS〔IAT 0x6f94e284〕（R260 E 槽站 join）→ret＝jcc census 13 条全体内（8 je／5 jne·空门 je 0x20 与锚空门 je 0xce 共靶 0x6f160470 尾块＝jmax）＝IAT 面仅 LeaveCS 一名。")
    A("caller census＝**E8 恰 1 站 0x6f161568∈FUN_6f161340**（extent [0x6f161340,0x6f161597) 599B/163 ret_cc9＝e0328 R581 既档 extent join恒等·OsTcp init 宿主内调拆卸体＝重置路径形）＋**E9 恰 1 站 0x6f1646a0**∈宿主 0x6f164640（最近序言 558bec 新宿主钉）＋dw 数据通道零＝双通道纯直调/tail-jump＝**面归容＝OsTcp/OsCall 域窗双方共享面**（battle e0328 R581 沿留③『FUN_6f160390/FUN_6f161340 逐支（OsCall/OsTcp 域窗）』与本面 R260 沿留①同体并列＝本刀以 own-body 逐句闭合 render 锁域窗视角·其逐支深层语义沿留承原样归原域窗）。")
    A("沿留移交（R262 起·按需域窗）＝①六钩子 own-body（0x6f1667c0/0x6f161b10/0x6f167ff0/0x6f163120/0x6f15de40/0x6f1600b0＝BattleNet 域窗按需）②0x6f164640 宿主 own-body（E9 上游新钉·域窗按需）③h850 node 链自由链交织全模型（R258 沿留②承原样）④cx_6b0 孤置运行期可达性（承运行期他机）⑤0x6f174d40 域外转发语义（R249 沿留承原样）＝**R260 沿留移交①就此闭合（0x6f160390 own-body 逐句落档·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R261 节「宿主逐句」句核落库。")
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
