# -*- coding: utf-8 -*-
# R259 探针（RENDER-GATE790-EV·probe_render_gate790_ev.py）：R258 沿留移交①主面取证
# ＝惰建门 0x6f157790 own-body Enter 形逐句（锁域窗·取证窗·零桥 capstone＋PE 直读·零新 REA job）
# ＝查库先行＝域级面既档引用即闭：extent/站级 SEQ＝battle e0328 R577（75B/30『锁单元惰建+进入』）＋e0328 增补
#   五十三④/五十四⑥（E8 恰 13 站五锁单元聚合＋OsTcp 站级 e0067 join）＝本窗空洞＝e0291 锁域窗 own-body 逐句
#   ＋IAT 名面机读＋caller census 全站逐位＋惰建旗返回值消费形 join。
# ＝语义定谳（机读）＝Enter 形惰建门＝锁单元 {[+0]=自旋旗（InterlockedExchange CAS 域）·[+4]=CS 指针槽
#   （0=未建）·[+8..]=CRITICAL_SECTION 对象本体}：[+4]==0 慢路＝自旋 InterlockedExchange(&[esi],1) 旧值
#   !=0 回边→双检② [+4] 仍 0＝本调用者惰建 {lea eax,[esi+8]→[+4] 槽写→InitializeCriticalSection→ebx=1}
#   →[esi]=0 释放自旋旗→EnterCriticalSection([esi+4])·ret＝eax=ebx（1=本调用惰建／0=已建）＝返回值消费形
#   ＝惰建孪生 i_ed0/i_f20 以 test eax/je 门「仅建表者初始化全局 entry 表」。
# ＝join 基准＝R248 PIN（i_ed0/i_f20 惰建孪生）＋R249 PIN（x_1a0 Leave 尾块）＋R257 PIN（s_77e0 EnterCS 垫/
#   m1_81f0 计数装填体/iat）ast 直读零手抄。
# ＝零桥 capstone＋PE 直读；--write 双跑＋--check 复跑同哈希；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   全量未跑〔多窗口令〕。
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-gate790-ev.txt")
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
            if nb3[:3] in (bytes.fromhex("558bec"), bytes.fromhex("8bff55")):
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


def load_pin(fn):
    src = io.open(os.path.join(HERE, fn), encoding="utf-8").read()
    for node in ast.walk(ast.parse(src)):
        if (isinstance(node, ast.Assign) and len(node.targets) == 1
                and isinstance(node.targets[0], ast.Name) and node.targets[0].id == "PIN"):
            return ast.literal_eval(node.value)
    raise SystemExit("PIN not found: " + fn)


P248 = load_pin("probe_render_leasedeep_ev.py")
P249 = load_pin("probe_render_leasedeep2_ev.py")
P257 = load_pin("probe_render_lockvt_ev.py")

IED0 = P248["bodies"]["i_ed0"]
IF20 = P248["bodies"]["i_f20"]
X1A0 = P249["bodies"]["x_1a0"]
S77E0 = P257["bodies"]["s_77e0"]
M1 = P257["ctor_bodies"]["m1_81f0"]

# PIN_G＝本窗机械读数（builder .local/render-gate790-ev-r259/recon1.py 注入零手抄）
PIN_G = {
    "sha": "37903561d8a88224dbac85c9cddba04470d7b7134e911f503d21e2c1dd964ab3",
    "start": "0x6f157790",
    "size": 75,
    "insns": 30,
    "kind": "ret_cc5",
    "rets": [
        74
    ],
    "seq": "0|53|push|ebx\n1|56|push|esi\n2|8bf1|mov|esi, ecx\n4|33db|xor|ebx, ebx\n6|395e04|cmp|dword ptr [esi + 4], ebx\n9|7532|jne|0x6f1577cd\nb|57|push|edi\nc|8b3da0e1946f|mov|edi, dword ptr [0x6f94e1a0]\n12|6a01|push|1\n14|56|push|esi\n15|ffd7|call|edi\n17|85c0|test|eax, eax\n19|75f7|jne|0x6f1577a2\n1b|5f|pop|edi\n1c|395e04|cmp|dword ptr [esi + 4], ebx\n1f|7516|jne|0x6f1577c7\n21|8d4608|lea|eax, [esi + 8]\n24|894604|mov|dword ptr [esi + 4], eax\n27|85c0|test|eax, eax\n29|7407|je|0x6f1577c2\n2b|50|push|eax\n2c|ff1568e2946f|call|dword ptr [0x6f94e268]\n32|bb01000000|mov|ebx, 1\n37|c70600000000|mov|dword ptr [esi], 0\n3d|ff7604|push|dword ptr [esi + 4]\n40|ff1580e2946f|call|dword ptr [0x6f94e280]\n46|5e|pop|esi\n47|8bc3|mov|eax, ebx\n49|5b|pop|ebx\n4a|c3|ret|",
    "jcc_targets": [
        1863677858,
        1863677890,
        1863677895,
        1863677901
    ],
    "census_e8": [
        "0x6f157ed5",
        "0x6f157f25",
        "0x6f1581c5",
        "0x6f1581f5",
        "0x6f1595c5",
        "0x6f1596a3",
        "0x6f159739",
        "0x6f159b0a",
        "0x6f159d06",
        "0x6f159da3",
        "0x6f159df7",
        "0x6f1603a4",
        "0x6f161386"
    ],
    "census_e9": 0,
    "census_dw": 0,
    "station_lookback": {
        "0x6f157ed5": {
            "lb_site": "0x6f157ed0",
            "unit": "0x6fbe0c4c",
            "dist": 5
        },
        "0x6f157f25": {
            "lb_site": "0x6f157f20",
            "unit": "0x6fbe2074",
            "dist": 5
        },
        "0x6f1581c5": {
            "lb_site": "0x6f1581c0",
            "unit": "0x6fbdac08",
            "dist": 5
        },
        "0x6f1581f5": {
            "lb_site": "0x6f1581f0",
            "unit": "0x6fbdac08",
            "dist": 5
        },
        "0x6f1595c5": {
            "lb_site": "0x6f1595c0",
            "unit": "0x6fbe349c",
            "dist": 5
        },
        "0x6f1596a3": {
            "lb_site": "0x6f15969e",
            "unit": "0x6fbe349c",
            "dist": 5
        },
        "0x6f159739": {
            "lb_site": "0x6f159734",
            "unit": "0x6fbe349c",
            "dist": 5
        },
        "0x6f159b0a": {
            "lb_site": "0x6f159b04",
            "unit": "0x6fbe349c",
            "dist": 6
        },
        "0x6f159d06": {
            "lb_site": "0x6f159cfa",
            "unit": "0x6fbe349c",
            "dist": 12
        },
        "0x6f159da3": {
            "lb_site": "0x6f159d9e",
            "unit": "0x6fbe349c",
            "dist": 5
        },
        "0x6f159df7": {
            "lb_site": "0x6f159df2",
            "unit": "0x6fbe349c",
            "dist": 5
        },
        "0x6f1603a4": {
            "lb_site": "0x6f16039f",
            "unit": "0x6fbe34e8",
            "dist": 5
        },
        "0x6f161386": {
            "lb_site": "0x6f161381",
            "unit": "0x6fbe34e8",
            "dist": 5
        }
    },
    "unit_map": {
        "0x6fbe0c4c": [
            "0x6f157ed5"
        ],
        "0x6fbe2074": [
            "0x6f157f25"
        ],
        "0x6fbdac08": [
            "0x6f1581c5",
            "0x6f1581f5"
        ],
        "0x6fbe349c": [
            "0x6f1595c5",
            "0x6f1596a3",
            "0x6f159739",
            "0x6f159b0a",
            "0x6f159d06",
            "0x6f159da3",
            "0x6f159df7"
        ],
        "0x6fbe34e8": [
            "0x6f1603a4",
            "0x6f161386"
        ]
    },
    "iat": {
        "0x6f94e1a0": "KERNEL32.dll!InterlockedExchange",
        "0x6f94e268": "KERNEL32.dll!InitializeCriticalSection",
        "0x6f94e280": "KERNEL32.dll!EnterCriticalSection",
        "0x6f94e264": "KERNEL32.dll!GetCurrentThreadId",
        "0x6f94e284": "KERNEL32.dll!LeaveCriticalSection"
    }
}

# 逐句语义锚表（读法文档面·活走查对拍拦手抄；offset|hex|mnemonic|op 逐位）
ANCHORS_GATE = [
    (0x02, "8bf1", "mov", "esi, ecx"),
    (0x06, "395e04", "cmp", "dword ptr [esi + 4], ebx"),
    (0x09, "7532", "jne", "0x6f1577cd"),
    (0x0c, "8b3da0e1946f", "mov", "edi, dword ptr [0x6f94e1a0]"),
    (0x12, "6a01", "push", "1"),
    (0x15, "ffd7", "call", "edi"),
    (0x19, "75f7", "jne", "0x6f1577a2"),
    (0x1c, "395e04", "cmp", "dword ptr [esi + 4], ebx"),
    (0x21, "8d4608", "lea", "eax, [esi + 8]"),
    (0x24, "894604", "mov", "dword ptr [esi + 4], eax"),
    (0x37, "c70600000000", "mov", "dword ptr [esi], 0"),
    (0x4a, "c3", "ret", ""),
]


def seq_map(seq):
    return dict((x[0], (x[1], x[2], x[3])) for x in seq)


def anchor_check(seq, anchors, tag):
    m = seq_map(seq)
    for off, hh, mn, op in anchors:
        got = m.get(off)
        check(got is not None and got[0] == hh and got[1] == mn and got[2] == op,
              "%s anchor %x" % (tag, off))


def body_join(pin_entry, tag, with_rets=True):
    seq, iend, kind, _jm, rets = walk(pin_entry["start"])
    size = iend - pin_entry["start"]
    check(size == pin_entry["size"], "%s size" % tag)
    check(len(seq) == pin_entry["insns"], "%s insns" % tag)
    check(kind == pin_entry["kind"], "%s kind" % tag)
    if with_rets and "rets" in pin_entry:
        check(rets == pin_entry["rets"], "%s rets" % tag)
    check(hashlib.sha256(rb(pin_entry["start"], size)).hexdigest() == pin_entry["sha"], "%s sha" % tag)
    check(fmt_seq(seq) == pin_entry["seq"], "%s seq" % tag)
    return seq


def e8_stations(seq, start):
    out = []
    for off, hh, mn, op in seq:
        if mn == "call" and len(hh) == 10 and hh[:2] == "e8":
            rel = struct.unpack("<i", bytes.fromhex(hh[2:]))[0]
            out.append((start + off, start + off + 5 + rel))
    return out


def verify():
    g = PIN_G
    gstart = int(g["start"], 16)
    # ①主角惰建门 own-body 恒等（shape/seq/sha 全对 PIN_G）
    seq, iend, kind, _jm, rets = walk(gstart)
    size = iend - gstart
    check(size == g["size"], "gate size")
    check(len(seq) == g["insns"], "gate insns")
    check(kind == g["kind"], "gate kind")
    check(rets == g["rets"], "gate rets")
    check(hashlib.sha256(rb(gstart, size)).hexdigest() == g["sha"], "gate sha")
    check(fmt_seq(seq) == g["seq"], "gate seq")
    # ②逐句锚表活走查对拍
    anchor_check(seq, ANCHORS_GATE, "gate")
    # ③jcc census＝恰 4 条全体内（快路门/自旋回边/双检②逃逸/防御空检）·自旋回边靶=站 0x12 体环
    jc = [x for x in seq if x[2] in JCC]
    check(len(jc) == 4, "gate jcc count == 4")
    check(sorted(int(x[3], 16) for x in jc) == sorted(t for t in g["jcc_targets"]),
          "gate jcc targets join PIN_G")
    check(all(gstart <= int(x[3], 16) < iend for x in jc), "gate jcc targets all in-body")
    m = seq_map(seq)
    spin_site = [x for x in jc if int(x[3], 16) == gstart + 0x12]
    check(len(spin_site) == 1 and spin_site[0][1] == "75f7" and spin_site[0][0] == 0x19,
          "gate spin back-edge 0x19->0x12")
    check(m.get(0x1f) is not None and m[0x1f][1] == "jne" and m[0x1f][2] == "0x6f1577c7",
          "gate 双检②逃逸 jne 0x6f1577c7")
    check(m.get(0x29) is not None and m[0x29][1] == "je" and m[0x29][2] == "0x6f1577c2",
          "gate 防御空检 je 0x6f1577c2")
    # ④IAT 名面机读＋R257 PIN iat join
    slots = import_slots()
    for k, v in g["iat"].items():
        check(slots[int(k, 16)] == v, "iat %s" % k)
    for k in ("0x6f94e264", "0x6f94e280"):
        if k in P257.get("iat", {}):
            check(slots[int(k, 16)] == P257["iat"][k], "iat P257 join %s" % k)
    # ⑤caller census 全文件三通道（E8 13 站逐位／E9 零／dw 零＝纯直调原语）
    e8 = rel_census(0xE8, gstart)
    check([hx(x) for x in sorted(e8)] == sorted(g["census_e8"]), "gate E8 census 13 逐位 join")
    check(rel_census(0xE9, gstart) == [], "gate E9 census == 0")
    check(dw_file_census(gstart) == [], "gate dw file census == 0")
    # ⑥站→锁单元回扫聚合 join（13 站 5 单元 {1,1,2,2,7}）
    got_units = {}
    for st in e8:
        o = st - _TVA
        blobv = _BLOB
        win = blobv[max(0, o - 64):o]
        found = None
        for j in range(len(win) - 1, -1, -1):
            if win[j] == 0xB9 and j + 5 <= len(win):
                found = (_TVA + o - len(win) + j, struct.unpack_from("<I", win, j + 1)[0])
                break
        if found is None:
            check(False, "gate unit lookback %s" % hx(st))
            continue
        site, imm = found
        got_units.setdefault(hx(imm), []).append(hx(st))
        key = hx(st)
        exp = g["station_lookback"].get(key)
        check(exp is not None and exp["lb_site"] == hx(site) and exp["unit"] == hx(imm),
              "gate station lookback %s" % key)
    check(sorted((u, sorted(v)) for u, v in got_units.items()) ==
          sorted((u, sorted(v)) for u, v in g["unit_map"].items()), "gate unit aggregate join")
    # ⑦惰建孪生 join（R248 PIN i_ed0/i_f20＝返回值消费形）
    s_ed0 = body_join(IED0, "i_ed0")
    me = seq_map(s_ed0)
    check(me.get(0) == ("b94c0cbe6f", "mov", "ecx, 0x6fbe0c4c"), "i_ed0 head 门 0x6fbe0c4c")
    check(me.get(5) is not None and me[5][1] == "call" and
          int(me[5][2], 16) == gstart, "i_ed0 call target == gate")
    check(me.get(0xa) == ("85c0", "test", "eax, eax") and me.get(0xc) is not None
          and me[0xc][1] == "je", "i_ed0 test/je 惰建旗消费形")
    s_f20 = body_join(IF20, "i_f20")
    mf = seq_map(s_f20)
    check(mf.get(0) == ("b97420be6f", "mov", "ecx, 0x6fbe2074"), "i_f20 head 门 0x6fbe2074")
    check(mf.get(5) is not None and mf[5][1] == "call" and
          int(mf[5][2], 16) == gstart, "i_f20 call target == gate")
    check(rel_census(0xE8, IED0["start"]) == IED0["e8"], "i_ed0 census join (7 站)")
    check(rel_census(0xE8, IF20["start"]) == IF20["e8"], "i_f20 census join (7 站)")
    # ⑧计数装填体 join（R257 PIN m1_81f0＝门站 0x6f1581f5 消费＋Leave 配对形）
    sm1 = body_join(M1, "m1_81f0", with_rets=False)
    mm = seq_map(sm1)
    check(mm.get(0) == ("b908acbd6f", "mov", "ecx, 0x6fbdac08"), "m1 head 单元 0x6fbdac08")
    check(mm.get(5) is not None and mm[5][1] == "call" and int(mm[5][2], 16) == gstart,
          "m1 call target == gate")
    check(mm.get(0x20) == ("ff350cacbd6f", "push", "dword ptr [0x6fbdac0c]") and
          mm.get(0x26) == ("ff1584e2946f", "call", "dword ptr [0x6f94e284]"),
          "m1 tail Leave 配对形")
    # ⑨EnterCS 垫 join（R257 PIN s_77e0＝零惰建纯 Enter 对照形）＋census 321
    s77 = body_join(S77E0, "s_77e0")
    ms = seq_map(s77)
    check(ms.get(1) == ("ff1580e2946f", "call", "dword ptr [0x6f94e280]"),
          "s_77e0 call EnterCS IAT")
    ce = rel_census(0xE8, S77E0["start"])
    check(ce and len(ce) == 321, "s_77e0 caller census == 321 (R257 join)")
    # ⑩Leave 尾块 join（R249 PIN x_1a0＝A 单元全局 CS 槽 0x6fbe0c50 配对形）
    sx = body_join(X1A0, "x_1a0")
    mx = seq_map(sx)
    check(mx.get(0) == ("ff35500cbe6f", "push", "dword ptr [0x6fbe0c50]"), "x_1a0 push A CS 槽")
    check(mx.get(6) == ("ff1584e2946f", "call", "dword ptr [0x6f94e284]"),
          "x_1a0 LeaveCriticalSection")


def render_summary():
    L = []
    A = L.append
    A("R259 RENDER-GATE790-EV＝render 台账 R259＝R258 沿留移交①兑现（惰建门 0x6f157790 own-body Enter 形逐句·锁域窗取证窗·零桥 capstone＋PE 直读·零新 REA job〔查库先行＝域级面既档引用即闭：extent/站级 SEQ＝e0328 R577『75B/30 锁单元惰建+进入』＋e0328 增补五十三④/五十四⑥ E8 13 站五锁单元聚合＋OsTcp 站级 e0067 join＝本窗空洞＝e0291 锁域窗 own-body 逐句＋IAT 名面＋census 全站逐位＋返回值消费形 join〕）＝验证＝evidence/parsers/probe_render_gate790_ev.py --write 双跑＋--check 复跑同哈希（计数见命令行·主角 PIN 恒等＋逐句锚表＋jcc census＋IAT 名面＋三通道 census＋站→单元回扫聚合＋惰建孪生/计数装填体/EnterCS 垫/Leave 尾块四 join）＝join 基准＝R248/R249/R257 三 committed PIN ast 直读零手抄＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零 crates＝全量未跑〔多窗口令〕。")
    A("主面＝**惰建门 0x6f157790 own-body Enter 形逐句（extent [0x6f157790,0x6f1577db) 75B/30 ret_cc5 rets[74] sha 37903561d8a88224…·e0328 R577 75B/30 站级既档 extent join·本窗全 SEQ＋IAT 名面＋逐句语义首次落 e0291 锁域窗）＝双检自旋惰建门**＝ecx=esi=锁单元（寄存器形·零栈参·ret 零弹栈）＝锁单元布局机读 **{[+0]=自旋旗（InterlockedExchange CAS 域）·[+4]=CS 指针槽（0=未建哨兵）·[+8..]=CRITICAL_SECTION 对象本体}**＝逐句 {0x02 esi=ecx→0x04 ebx=0（惰建旗初值·返值载体）→0x06 **双检①** cmp [esi+4],ebx→0x09 jne 0x6f1577cd 快路门（已建→直达 Enter）→慢路 0x0b push edi→0x0c edi=[0x6f94e1a0]（IAT 机读 InterlockedExchange）→0x12–0x15 **自旋环** push 1·push esi·call edi＝InterlockedExchange(&[esi],1)（原子 test-and-set：旧值!=0→0x19 jne 0x6f1577a2 回边＝自旋等旗；旧值==0＝[esi] 被本调用者占 1 持有）→0x1b pop edi→0x1c **双检②** cmp [esi+4],ebx（持旗窗口内再查·防他者抢先建）→0x1f jne 0x6f1577c7（他者已建→跳释放站）→0x21 **惰建站** lea eax,[esi+8]（CS 对象址＝单元基+8）→0x24 mov [esi+4],eax（CS 槽写站＝惰建核心写）→0x27–0x29 test eax/je 0x6f1577c2（防御性空检＝esi=−8 才可达·机读形态登记非可达面）→0x2b–0x2c push eax→call [0x6f94e268]（IAT 机读 InitializeCriticalSection）→0x32 **mov ebx,1**（惰建旗=1＝本调用者建的）→0x37 **mov [esi],0**（自旋旗释放站）→0x3d–0x40 push [esi+4]→call [0x6f94e280]（IAT 机读 EnterCriticalSection）→0x46–0x4a pop esi·mov eax,ebx（返值=惰建旗）·pop ebx·ret＝**返回值机读形＝eax=1 本调用惰建／0=已建走快路**}。")
    A("caller census 复钉＝**E8 恰 13 站逐位 join e0328 增补五十四⑥既档聚合**（E8 通道＝{0x6f157ed5∈init块A·0x6f157f25∈init_f20 孪生·0x6f1581c5+0x6f1581f5∈计数弹出/装填对·0x6f1595c5/0x6f1596a3/0x6f159739/0x6f159b0a/0x6f159d06/0x6f159da3/0x6f159df7∈OsCall 带七站〔e0328 R578 既档〕·0x6f1603a4+0x6f161386∈FUN_6f161340 OsTcp 初始化链〔e0067 join〕}）＝站→锁单元 mov ecx,imm32 回扫聚合 join＝**五单元 {0x6fbe0c4c←ed5·0x6fbe2074←f25·0x6fbdac08←1c5+1f5·0x6fbe349c←七站·0x6fbe34e8←a4+386}（计数 {1,1,2,7,2}·站距 5 主形＋{6,12} 两站前序多指令形）**＝E9 通道零＋dw 数据通道零＝纯直调原语零函数指针通道（负结论双通道＝全文件 rel32 扫描＋全文件 dword 扫描同轮零命中）。")
    A("返回值消费形 join＝**惰建孪生 i_ed0/i_f20（R248 PIN 既档 76B/19 sha fb2ed6a0…/f2749887…逐位 join）＝test eax/je 门『仅建表者初始化全局 entry 表』**（i_ed0 head mov ecx,0x6fbe0c4c→call gate 站 0x6f157ed5→test eax·je 0x6f157f1b＝返 0 跳过 init；非零支 memset 0x6fbe0c70 0x1400→自索引写环→[0x6fbe2070]=1＝R245 十七③/R248 二十一 B②既档 join·孪生 i_f20 同形 0x6fbe2074/0x6fbe2098/[0x6fbe3498]）＋计数装填体 m1_81f0（R257 PIN 既档 45B/12 join＝mov ecx,0x6fbdac08→call gate 站 0x6f1581f5→inc→首进钩子 0x6f1580a0→尾 push [0x6fbdac0c]→LeaveCriticalSection [0x6f94e284]＝**enter→Leave 配对形既档 join**）＋EnterCS 垫 s_77e0（R257 PIN 既档 8B/3 join＝零惰建纯 Enter 对照形·caller census 321 复钉）＋Leave 尾块 x_1a0（R249 PIN 既档 13B/3 join＝A 单元全局 CS 槽 0x6fbe0c50=0x6fbe0c4c+4）＝**门/垫二形分立定谳＝0x6f157790=惰建+Enter 复合原语·0x6f1577e0=纯 Enter 转发垫**（同域 TryEnter 形惰建门 0x6f174d10＝R252 既档 join·本门=Enter 变体）。")
    A("沿留移交（R260 起·按需域窗）＝①锁单元 [esi+0] 自旋旗域全域读方谱（[0x6fbe0c4c]/[0x6fbe2074]/[0x6fbdac08]/[0x6fbe349c]/[0x6fbe34e8] 基 dword 读写站普查·域窗按需）②OsCall 带七站宿主 own-body 逐句（0x6f1595c0/0x6f159670/0x6f159730/0x6f159b00/0x6f159c60/0x6f159dd0＝battle e0328 R578/R581 域·OsCall 模块域窗归 battle 线·render 线不取）③cx_6b0 孤置运行期可达性（死代码候选·承运行期他机·R257/R258 沿留④承原样）④h850 node 链自由链交织全模型（R258 沿留②承原样·链结构域窗）⑤0x6f174d40 域外转发语义（R249 沿留承原样）＝**R258 沿留移交①就此闭合（惰建门 0x6f157790 own-body Enter 形逐句落档·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R259 节「惰建门逐句」句核落库。")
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
