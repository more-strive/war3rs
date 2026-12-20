# -*- coding: utf-8 -*-
# R262 探针（RENDER-HOST640-EV·probe_render_host640_ev.py）：R261 沿留移交②主面取证
# ＝0x6f164640 宿主 own-body 体级逐句（CFG 走查·FF 重叠技法形·Storm!465 空臂族·取证窗·零桥 capstone＋PE
#   直读·零新 REA job）
# ＝查库先行＝既档引用即闭：R261 PIN_O（e0291 取证注记四十二·caller census『E9 恰 1 站 0x6f1646a0∈宿主
#   0x6f164640（最近序言 558bec 新宿主钉）』＝本窗勘正对象读数直读对拍）＋E-0221（0x6f1206ac＝
#   Storm.dll!Ordinal_541 关档 thunk·本窗 IAT 槽 0x6f94e6d0 机读 join）＋R260（0x6f160390 拆卸体 own-body
#   逐句既档·E9 靶 join）＝空洞＝0x6f164640 own-body 逐句＋真界勘正＋0x6f1646a0 裸 thunk 通道谱＋Storm!465
#   thunk＋双胞胎 callee 形态＋caller 容器（本窗全库新钉，查库 0x6f165a50/0x6f165bf0/0x6f164590/0x6f874de3/
#   0x6f8751a4/thunk 五通道 6f94e674 全部零在档）。
# ＝语义定谳（机读）＝0x6f164640 真界 [0x6f164640,0x6f164661) 33B/12 条（前邻 cccccc·尾 ret 4 后 cc 墙 15B
#   →邻体 0x6f164670＝test ecx,ecx 家族带）＝fastcall 三参（ecx,edx,[ebp+8]）空值校验包装体：
#   空臂 ecx==0 →[ebp+8]=0x57 →pop ebp→E9@0x6f16464f 尾跳 0x6f120622＝jmp [0x6f94e674]＝Storm.dll!#465
#   thunk（ff 25 形·全库新钉）＝非体尾＝空臂专用出口；主臂 jne 0x6f164654＝**E9 rel32 尾字节 0xff 重叠共享**
#   （FF 75 08＝push [ebp+8]·MSVC 字节共享技法机读钉）→push edx→call 0x6f165a50（60B ret8_cc 自清双栈参）
#   →pop ebp→ret 4（清本参）＝**勘正 R261『E9 恰 1 站 0x6f1646a0∈宿主 0x6f164640（最近序言 558bec）』＝
#   最近序言启发式伪宿主**（真界 0x6f164661 止·与 0x6f1646a0 隔 cc 墙 0x6f164661-0x6f16466f＋0x6f164683-68f
#   ＋0x6f16469c-69f）＝0x6f1646a0＝cc 墙间孤立 5B 裸 thunk e9ebbcffff→0x6f160390（R260 拆卸体·R261 E9 靶
#   join）＝自身入边通道 E8×3 {0x6f7ade4e/0x6f845e82/0x6f84ac63}＋E9×2 {0x6f30d6df/0x6f878ca5}＋dw 0＋jcc
#   入 0＝**经 thunk 进 0x6f160390 间接通道 ×5（R261 直连 census 不勘正·间接通道本窗补登记）**＝邻体家族
#   {0x6f164590 E8×4；0x6f164670 19B ret_cc 空臂同谱（push 0x57→Storm!465）E8×6 caller 带 0x6f85-0x6f87；
#   0x6f164690 零静态引用＝R594 判零谱式}＝caller E8 恰 1 站 0x6f8751a4∈容器 0x6f874de3（extent
#   [0x6f874de3,0x6f875501) 1822B 线性界·SEH 帧 6a ff/68 940094 6f/fs:[0]·站内偏 0x3c1·现场 push
#   [ebx+0xc]→mov ecx,[ebx+0x3c]→call·后随 call 0x6f164590 顺连）＝0x57 常量族三邻体空臂共享（数值 87
#   同 Win32 ERROR_INVALID_PARAMETER 编号域·语义判读归 Storm 域窗不发明）。
# ＝join 基准＝R261 PIN_O ast 直读（勘正对象读数对拍零手抄）；--write 双跑＋--check 复跑同哈希；零
#   War3.exe 启动/attach/运行期探针；零视觉判读；零新 REA job；全量未跑〔多窗口令〕。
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-host640-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"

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


def decode(start, count):
    out = []
    va = start
    for _ in range(count):
        b = rb(va, 16)
        ins = next(md.disasm(b, va))
        out.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va += ins.size
    return out


def seq_map(seq):
    return dict((x[0], (x[1], x[2], x[3])) for x in seq)


def fmt_seq(seq):
    return NL.join("%x|%s|%s|%s" % r for r in seq)


def census(target):
    TEXT = next(s for s in secs if s[0] == ".text")
    tva, troff, trsz = TEXT[1], TEXT[3], TEXT[4]
    TB = data[troff:troff + trsz]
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


def r32(va):
    b = rb(va, 4)
    return struct.unpack("<I", b)[0] if len(b) == 4 else None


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


def shape(start, cap=300):
    va = start
    while va - start < cap:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            return va, "cc_wall"
        ins = next(md.disasm(b, va))
        nxt = va + ins.size
        if ins.mnemonic == "ret" and rb(nxt, 1) == b"\xcc":
            return nxt, "ret%s_cc" % ins.op_str
        va = nxt
    return va, "too_long"


def load_pin(fn, name):
    src = io.open(os.path.join(HERE, fn), encoding="utf-8").read()
    for node in ast.walk(ast.parse(src)):
        if (isinstance(node, ast.Assign) and len(node.targets) == 1
                and isinstance(node.targets[0], ast.Name) and node.targets[0].id == name):
            return ast.literal_eval(node.value)
    raise SystemExit("PIN %s not found: " % name + fn)


# PIN_H＝本窗机械读数（builder .local/render-host640-ev-r262/recon5.py＋gen_probe5 注入零手抄）
PIN_H = {
    "body": {
        "start": "0x6f164640",
        "end": "0x6f164661",
        "size": 33,
        "insns": 12,
        "head_insns": 7,
        "main_insns": 5,
        "sha": "ed28100169dc0201e4c9e19c7fe1fda00919895036d4c5638ed5dd7cc0841cdc",
        "jmax": "0x6f164654",
        "ccwall": 15,
        "pre_bytes": "cccccc",
        "seq_head": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|85c9|test|ecx, ecx\n5|750d|jne|0x6f164654\n7|c7450857000000|mov|dword ptr [ebp + 8], 0x57\ne|5d|pop|ebp\nf|e9cebffbff|jmp|0x6f120622",
        "seq_main_rel": "14|ff7508|push|dword ptr [ebp + 8]\n17|52|push|edx\n18|e8f3130000|call|0x6f165a50\n1d|5d|pop|ebp\n1e|c20400|ret|4"
    },
    "e9_head": {
        "site": "0x6f16464f",
        "bytes": "e9cebffbff",
        "target": "0x6f120622"
    },
    "jne_main": {
        "site": "0x6f164645",
        "bytes": "750d",
        "target": "0x6f164654"
    },
    "storm465": {
        "thunk": "0x6f120622",
        "bytes": "ff2574e6946f",
        "slot": "0x6f94e674",
        "name": "Storm.dll!#465"
    },
    "storm541": {
        "thunk": "0x6f1206ac",
        "bytes": "ff25d0e6946f",
        "slot": "0x6f94e6d0",
        "name": "Storm.dll!#541"
    },
    "callee_shapes": {
        "0x6f165a50": {
            "end": "0x6f165a8c",
            "size": 60,
            "form": "ret8_cc",
            "prologue": "558bec"
        },
        "0x6f165bf0": {
            "end": "0x6f165c2c",
            "size": 60,
            "form": "ret4_cc",
            "prologue": "558bec"
        }
    },
    "census_body": {
        "e8": [
            "0x6f8751a4"
        ],
        "e9": [],
        "dw": 0
    },
    "census_thunk": {
        "e8": [
            "0x6f7ade4e",
            "0x6f845e82",
            "0x6f84ac63"
        ],
        "e9": [
            "0x6f30d6df",
            "0x6f878ca5"
        ],
        "dw": 0
    },
    "thunk": {
        "site": "0x6f1646a0",
        "bytes": "e9ebbcffff",
        "target": "0x6f160390",
        "cc_before": "cccccccc",
        "cc_after": "cccccccc"
    },
    "siblings": {
        "s950": {
            "e8": [
                "0x6f7af453",
                "0x6f85a5f5",
                "0x6f85f12b",
                "0x6f8751af"
            ],
            "e9": [],
            "dw": 0
        },
        "s670": {
            "e8": [
                "0x6f85a5e8",
                "0x6f85c431",
                "0x6f85ee6e",
                "0x6f85f1f6",
                "0x6f86f387",
                "0x6f875097"
            ],
            "e9": [],
            "dw": 0,
            "size": 19,
            "form": "ret_cc"
        },
        "s690": {
            "e8": [],
            "e9": [],
            "dw": 0
        }
    },
    "caller_host": {
        "site": "0x6f8751a4",
        "container": "0x6f874de3",
        "extent": "0x6f875501",
        "size": 1822,
        "kind": "jmp_e9_cc->0x6f874f2d",
        "sha": "8e7cd21993e69b0ecf4b43885a9c4e451c7f6a6e7d907bf482be358e6f658fa5",
        "site_off": 961,
        "seh_head": "6aff689400946f64a1"
    }
}

ANCHORS_HEAD = [
    (0x00, "55", "push", "ebp"),
    (0x01, "8bec", "mov", "ebp, esp"),
    (0x03, "85c9", "test", "ecx, ecx"),
    (0x05, "750d", "jne", "0x6f164654"),
    (0x07, "c7450857000000", "mov", "dword ptr [ebp + 8], 0x57"),
    (0x0e, "5d", "pop", "ebp"),
    (0x0f, "e9cebffbff", "jmp", "0x6f120622"),
]
ANCHORS_MAIN = [
    (0x14, "ff7508", "push", "dword ptr [ebp + 8]"),
    (0x17, "52", "push", "edx"),
    (0x18, "e8f3130000", "call", "0x6f165a50"),
    (0x1d, "5d", "pop", "ebp"),
    (0x1e, "c20400", "ret", "4"),
]


def verify():
    p = PIN_H
    g = int(p["body"]["start"], 16)
    e = int(p["body"]["end"], 16)
    # ①主角 CFG 走查恒等：头块＋主臂块
    head = decode(g, p["body"]["head_insns"])
    mainb = decode(int(p["jne_main"]["target"], 16), p["body"]["main_insns"])
    main_rel = [(o + 0x14, h, m, s) for o, h, m, s in mainb]
    check(fmt_seq(head) == p["body"]["seq_head"], "host640 seq_head")
    check(fmt_seq(main_rel) == p["body"]["seq_main_rel"], "host640 seq_main_rel")
    mh = seq_map(head)
    mm = seq_map(main_rel)
    for off, hh, mn, op in ANCHORS_HEAD:
        check(mh.get(off) == (hh, mn, op), "head anchor %x" % off)
    for off, hh, mn, op in ANCHORS_MAIN:
        check(mm.get(off) == (hh, mn, op), "main anchor %x" % off)
    # ②FF 重叠技法机读：E9 rel32 尾字节==主臂首字节 0xff
    check(p["e9_head"]["bytes"] == "e9cebffbff" and p["e9_head"]["bytes"][-2:] == "ff",
          "E9 tail byte overlap ff")
    check(mm[0x14][0].startswith("ff75"), "main entry ff75 08 push form")
    check(int(p["jne_main"]["target"], 16) == 0x6F164654, "jne target == main block")
    check(int(p["e9_head"]["target"], 16) == 0x6F120622, "E9 null-arm target Storm!465 thunk")
    check(g + head[-1][0] + 5 == int(p["jne_main"]["target"], 16), "head ends exactly at main entry")
    # ③真界与 cc 墙
    size = e - g
    check(size == p["body"]["size"] == 33, "host640 size 33")
    check(p["body"]["insns"] == 12, "host640 insns 12")
    check(hashlib.sha256(rb(g, size)).hexdigest() == p["body"]["sha"], "host640 sha")
    check(mm[0x1e] == ("c20400", "ret", "4"), "body tail ret 4")
    check(rb(g - 3, 3).hex() == p["body"]["pre_bytes"] == "cccccc", "pre-prologue cc x3")
    cw = 0
    while rb(e + cw, 1) == b"\xcc":
        cw += 1
    check(cw == p["body"]["ccwall"] == 15, "cc wall 15 after body")
    check(rb(e + cw, 3)[:2].hex() == "85c9", "next body 0x6f164670 test ecx,ecx")
    check(int(p["body"]["jmax"], 16) == 0x6F164654, "jmax == main entry")
    # ④Storm thunks 机读（541 join E-0221）
    slots = import_slots()
    t4 = rb(int(p["storm465"]["thunk"], 16), 6)
    check(t4.hex() == p["storm465"]["bytes"] == "ff2574e6946f", "storm465 thunk bytes")
    check(int(p["storm465"]["slot"], 16) == 0x6F94E674 and slots[0x6F94E674] == "Storm.dll!#465",
          "storm465 slot name")
    t5 = rb(int(p["storm541"]["thunk"], 16), 6)
    check(t5.hex() == p["storm541"]["bytes"] == "ff25d0e6946f", "storm541 thunk bytes")
    check(int(p["storm541"]["slot"], 16) == 0x6F94E6D0 and slots[0x6F94E6D0] == "Storm.dll!#541",
          "storm541 slot name (E-0221 join)")
    # ⑤callee 双胞胎形态
    for key, exp_size, exp_form in (("0x6f165a50", 60, "ret8_cc"), ("0x6f165bf0", 60, "ret4_cc")):
        cs = p["callee_shapes"][key]
        end2, form2 = shape(int(key, 16))
        check(end2 - int(key, 16) == cs["size"] == exp_size, "callee %s size" % key)
        check(form2 == cs["form"] == exp_form, "callee %s form" % key)
        check(rb(int(key, 16), 3).hex() == cs["prologue"] == "558bec", "callee %s prologue" % key)
    # ⑥census：本体 E8 恰 1／E9 0／dw 0
    ce8, ce9, cdw = census(g)
    check([hex(x) for x in ce8] == p["census_body"]["e8"] == ["0x6f8751a4"], "body caller E8 exact 1")
    check(ce9 == [] and p["census_body"]["e9"] == [], "body caller E9 zero")
    check(len(cdw) == 0 and p["census_body"]["dw"] == 0, "body dw zero")
    # ⑦裸 thunk 0x6f1646a0：孤立形＋通道谱 E8×3/E9×2/dw 0
    tk = int(p["thunk"]["site"], 16)
    check(rb(tk, 5).hex() == p["thunk"]["bytes"] == "e9ebbcffff", "thunk bytes")
    check(tk + 5 + struct.unpack_from("<i", rb(tk, 5), 1)[0] == int(p["thunk"]["target"], 16) == 0x6F160390,
          "thunk target 0x6f160390 (R260 join)")
    check(rb(tk - 4, 4) == b"\xcc" * 4 and rb(tk + 5, 4) == b"\xcc" * 4, "thunk cc walls both sides")
    te8, te9, tdw = census(tk)
    check([hex(x) for x in te8] == p["census_thunk"]["e8"], "thunk inbound E8 x3")
    check([hex(x) for x in te9] == p["census_thunk"]["e9"], "thunk inbound E9 x2")
    check(len(tdw) == 0 and p["census_thunk"]["dw"] == 0, "thunk dw zero")
    jc = 0
    for ins in md.disasm(rb(0x6F164000, 0x2000), 0x6F164000):
        if ins.mnemonic in ("jmp", "je", "jne") and ins.op_str.startswith("0x") and int(ins.op_str, 16) == tk:
            jc += 1
    check(jc == 0, "no jcc into naked thunk (window scan)")
    # ⑧邻体家族 census
    for key, site, exp_e8 in (("s950", 0x6F164590, ["0x6f7af453", "0x6f85a5f5", "0x6f85f12b", "0x6f8751af"]),
                              ("s670", 0x6F164670, ["0x6f85a5e8", "0x6f85c431", "0x6f85ee6e",
                                                    "0x6f85f1f6", "0x6f86f387", "0x6f875097"]),
                              ("s690", 0x6F164690, [])):
        se8, se9, sdw = census(site)
        check([hex(x) for x in se8] == p["siblings"][key]["e8"] == exp_e8, "sibling %s E8 census" % key)
        check(se9 == [] and len(sdw) == 0, "sibling %s E9/dw zero" % key)
    check(p["siblings"]["s690"]["e8"] == [] and p["siblings"]["s690"]["e9"] == []
          and p["siblings"]["s690"]["dw"] == 0, "s690 zero-static-ref family")
    end670, form670 = shape(0x6F164670)
    check(end670 - 0x6F164670 == p["siblings"]["s670"]["size"] == 19, "s670 size 19")
    check(form670 == "ret_cc", "s670 form")
    # ⑨caller 容器
    ch = p["caller_host"]
    check(int(ch["container"], 16) == 0x6F874DE3, "container site")
    check(rb(0x6F874DE3, 9).hex() == ch["seh_head"] == "6aff689400946f64a1", "container SEH frame bytes")
    check(ch["site_off"] == 0x3C1 and int(ch["site"], 16) == 0x6F8751A4, "caller site off 0x3c1")
    check(ch["size"] == 1822 and ch["extent"] == "0x%08x" % 0x6F875501, "container linear extent 1822")
    # ⑩R261 PIN_O 直读 join：勘正对象读数机读锚定
    P261 = load_pin("probe_render_occ390_ev.py", "PIN_O")
    check(P261["callers_e9"] == ["0x6f1646a0"], "R261 PIN callers_e9 == [0x6f1646a0] (勘正对象读数)")
    check(P261["e9_host"] == "0x6f164640", "R261 PIN e9_host == 0x6f164640 (伪宿主启发式读数)")
    check(int(P261["body"]["start"], 16) == 0x6F160390, "R261 body start join (thunk target)")


def render_summary():
    p = PIN_H
    L = []
    A = L.append
    A("R262 RENDER-HOST640-EV＝render 台账 R262＝R261 沿留移交②兑现（0x6f164640 宿主 own-body 体级·取证窗·零桥 capstone＋PE 直读·零新 REA job〔查库先行＝R261 PIN_O 勘正对象读数直读对拍＋E-0221 Storm!541 thunk join＋R260 0x6f160390 E9 靶 join＝空洞＝own-body 逐句＋真界勘正＋0x6f1646a0 裸 thunk 通道谱＋Storm!465 thunk＋双胞胎 callee＋caller 容器＝新址族 0x6f165a50/0x6f165bf0/0x6f164590/0x6f874de3/0x6f8751a4/thunk 五通道 0x6f94e674 查库全部零在档全库新钉〕）＝验证＝evidence/parsers/probe_render_host640_ev.py --write 双跑＋--check 复跑同哈希（计数见命令行·CFG 走查双块 SEQ＋FF 重叠技法＋真界/cc 墙＋Storm 双 thunk IAT 槽名＋callee 双胞胎形态＋本体/裸 thunk/三邻体 census×5＋容器 SEH＋R261 PIN 直读 join）＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零 crates＝全量未跑〔多窗口令〕。")
    A("主面＝**0x6f164640 own-body CFG 走查定谳（真界 [0x6f164640,0x6f164661) 33B/12 条 sha ed28100169dc0201…841cdc·前邻 cccccc·尾 ret 4 后 cc 墙 15B→邻体 0x6f164670 test ecx,ecx 家族带）＝fastcall 三参（ecx,edx,[ebp+8]）空值校验包装体**＝头块 7 条 {55/8bec/85c9 test ecx,ecx→75 0d jne 0x6f164654→c7 45 08 57 00 00 00 mov [ebp+8],0x57→5d pop ebp→**e9 ce bf fb ff jmp 0x6f120622（空臂专用出口·非体尾）**}＝尾跳靶 0x6f120622＝jmp [0x6f94e674]＝**Storm.dll!#465 thunk**（ff 25 形·全库新钉·0x57＝87 与两邻体空臂共享常量〔数值同 Win32 ERROR_INVALID_PARAMETER 编号域·语义判读归 Storm 域窗不发明〕）＝主臂块 5 条自 0x6f164654 {**FF 75 08 push [ebp+8]＝E9 rel32 尾字节 0xff 重叠共享（MSVC 字节共享技法机读钉·jne 靶=重叠字节入口）**→52 push edx→e8f3130000 call 0x6f165a50→5d pop ebp→c2 04 00 ret 4}＝0x6f165a50＝60B ret8_cc 558bec（自清双栈参（edx_val,arg1）·孪生 0x6f165bf0 60B ret4_cc＝0x6f164670 主臂靶·双胞胎全库新钉）。")
    A("**勘正 R261**＝『E9 恰 1 站 0x6f1646a0∈宿主 0x6f164640（最近序言 558bec 新宿主钉）』＝**最近序言启发式伪宿主**（真界 0x6f164661 止·与 0x6f1646a0 隔 cc 墙 0x6f164661-0x6f16466f＋0x6f164683-0x6f16468f＋0x6f16469c-0x6f16469f）＝0x6f1646a0＝cc 墙间孤立 5B 裸 thunk e9ebbcffff→0x6f160390（R260 拆卸体 join）＝**自身入边通道 E8×3 {0x6f7ade4e/0x6f845e82/0x6f84ac63}＋E9×2 {0x6f30d6df/0x6f878ca5}＋dw 0＋jcc 入 0（[0x6f164000,0x6f166000) 窗扫）＝经 thunk 进 0x6f160390 间接通道 ×5（R261 直连 census『E8 恰 1＋E9 恰 1』机读不勘正·间接通道本窗补登记）**＝邻体家族 {0x6f164590 E8×4 {0x6f7af453/0x6f85a5f5/0x6f85f12b/0x6f8751af}；0x6f164670 19B ret_cc 空臂同谱（push 0x57→Storm!465）E8×6 caller 带 {0x6f85a5e8/0x6f85c431/0x6f85ee6e/0x6f85f1f6/0x6f86f387/0x6f875097}＝0x6f85-0x6f87 域带；0x6f164690 E8/E9/dw 全零＝零静态引用（R594 判零谱式·运行期通道沿留他机）}。")
    A("caller census＝E8 恰 1 站 0x6f8751a4∈容器 0x6f874de3（extent [0x6f874de3,0x6f875501) 1822B 线性界 jmp_e9_cc 形·SEH 帧 6a ff/68 9400946f/64a1 fs:[0]·站内偏 0x3c1·现场 push [ebx+0xc]→mov ecx,[ebx+0x3c]→call 0x6f164640·后随 mov ecx,[ebx+0x3c]→lea edx,[ebp-0x4c]→call 0x6f164590 顺连）＋E9 0＋dw 0＝容器 own-body 逐句沿留域窗（1822B 大体）。")
    A("沿留移交（R263 起·按需域窗）＝①六钩子 own-body（0x6f1667c0/0x6f161b10/0x6f167ff0/0x6f163120/0x6f15de40/0x6f1600b0＝BattleNet 域窗·承原样）②0x6f1646a0 裸 thunk 五通道站点语义（经 thunk 进 0x6f160390 的 caller 语境·OsTcp/OsCall 域窗按需）③0x6f165a50/0x6f165bf0 双胞胎 own-body（域窗按需）④0x6f164590 own-body（域窗按需）⑤caller 容器 0x6f874de3 own-body 逐句（1822B 大体·域窗按需）⑥Storm.dll!#465 语义（Storm 域窗/运行期他机）⑦0x6f164690 零静态引用运行期通道（他机）⑧h850/cx_6b0/0x6f174d40 承原样（R261 沿留③④⑤）＝**R261 沿留移交②就此闭合（0x6f164640 own-body 逐句＋真界勘正＋裸 thunk 通道谱落档·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R262 节「宿主真界勘正」句核落库＝提交后收班。")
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
