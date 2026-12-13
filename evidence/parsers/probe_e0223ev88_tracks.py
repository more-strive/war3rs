#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0223 增补（RENDER-EV-88）零桥探针：第 87 轮沿留四件静态通道收口（断言式，双跑同哈希）。

沿留（e0223.md 第 87 轮增补节「适用范围与沿留移交（第 88 轮起）」）：
  A. 在库 raw 消费钉：ev35-j FUN_6f0bfbd0（CSimpleTexture ctor）asm——0x6f0bfc04
     CALL 0x6f0bf740（CSimpleRegion 基构三参透传）＝(e′) 派生链 ctor 通道直证。
  B. (e′) RTTI 派生链直证（零桥 PE 直读 COL→CHD→BaseClassArray→TD 名）：
     CSimpleTexture 0x6f95cdc4 / CSimpleRegion 0x6f95cd88 / CSimpleFrame 0x6f95c8a4 /
     CSimpleFontString 0x6f95ce00。
  C. e0225 未决③ 三表几何（零桥直读）：工厂表 0x6f956ee8（stride 8，行 27..32 六 SIMPLE
     厂）；装配表 0x6f95a4a0（行 0..26 非零、27..32＝0、33..38＝六装配体）；包装表
     0x6fb66230（行 27..32＝0、33..37 五值、38＝0）。
  D. 六工厂字面钉（ev43-b raw）：行 27..32 → 构造体字面 0x1b..0x20（≠33..38）。
  E. +0x2c 注册族 id 空间直证（ev43-g raw）：FUN_6f072430 per-type 拆卸派发 switch
     case 谱＝{0..0x13, 0x15..0x20}（0x14 缺席；0x21..0x26 无 case）。
  F. +0x2C 函数界 W 站普查（FDF 域＋帧域）：无 imm∈[0x21,0x26] 直写站；BASE ctor
     0x6f06f570 体内站 0x6f06f5fc；SIMPLEFRAME ctor 0x6f06fbf0 链（id 透传站 +
     [+0x48]|=0x8000000 谱系位站）。
  G. (d″) 池域体级钉（ev43-a raw）：FUN_6f0cfaa0（vt[0] 析构体＝Ordinal_403 +
     BATCHEDRENDERFONTDESC tag@0x6fb7dda0）／FUN_6f0cf9f0（块表 0xC 步长 walk/reset
     双模式）／FUN_6f0cdcd0（TSHashTable<BATCHEDRENDERFONTDESC,HASHKEY_NONE> 换装）；
     tag 串 .rdata 直读。
  H. ①FUN_6f0c0210 槽12 身份＋门形钉（ev43-h raw asm）：CSimpleFontString vt 槽12
     （0x6f95ce30 数据面唯一引用）＝名串三重门→CALL 0x6f0c07c0；姊妹 CSimpleTexture
     vt 槽12 FUN_6f0c0240＝+0x8C 单门→CALL 0x6f0c0830。
  I. vtable 面零桥直读：0x6f95ce30==0x6f0c0210、0x6f95cdf4==0x6f0c0240、COL
     0x6fa6ff14@0x6f95cdfc→TD CSimpleFontString；0x6f0c0210/0x6f0c0240 数据面恰 1。
  J. callers 交叉钉（ev43-a/c/f raw）：FUN_6f06f570 恰 5／FUN_6f0c0210 空／
     FUN_6f0cfaa0 空／FUN_6f0cf9f0 恰 7／FUN_6f095a50 恰 12／FUN_6f070980←6f071f70／
     FUN_6f0709f0←6f072430／FUN_6f0951a0 空。
  K. 装配走查器+上游钉（ev43-c/f/g raw）：FUN_6f095a50 dispatch 体形；walkers callers
     ∈ 装配表行∪{0x6f090750} 全闭；FUN_6f0951a0 [this+0x2c]=param_3 直设器；
     FUN_6f071f70 FrameHashNode.h 克隆链。

输入：冻结 Game.dll（sha256 e04d1716…0c3a 基准）＋ evidence/raw 九件。只读不写盘
（除 --write 摘要）。用法：python -I probe_e0223ev88_tracks.py <Game.dll> [--write|--check]
"""
import hashlib
import json
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SUMMARY = os.path.join(REPO, "evidence", "summaries", "e0223ev88-tracks.txt")
RAW = os.path.join(REPO, "evidence", "raw")

EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
PROLOGUE_TAILS = (0xC3, 0xCC, 0x90, 0xC2)

RAWS = {
    "ev35j": "out-20261213053723-ev35-j-texture-ctor-vtem.json",
    "ev43a": "out-20261213082552-ev43-a-poolbase-bodies-hgbq.json",
    "ev43b": "out-20261213082604-ev43-b-simple-factories-gtln.json",
    "ev43c": "out-20261213083717-ev43-c-parse-dispatch-s2xj.json",
    "ev43d": "out-20261213084111-ev43-d-defnode-writers-5qud.json",
    "ev43e": "out-20261213084252-ev43-e-idwriters-resolve-xqxv.json",
    "ev43f": "out-20261213084320-ev43-f-setter-callers-91fe.json",
    "ev43g": "out-20261213084339-ev43-g-propupstream-97bw.json",
    "ev43h": "out-20261213084753-ev43-h-slot12asm-65pc.json",
}

# A/H 通道 asm 钉（ev35-j / ev43-h raw；REA procedure_assembly 行）
A_PINS = {
    0x6F0BFC04: "call 0x6f0bf740",
    0x6F0BFC09: "mov dword ptr [esi], 0x6f95cdc4",
    0x6F0BFCF8: "mov dword ptr [esi + 0x8c], 0x0",
    0x6F0BFD32: "call 0x6f0c0ef0",
    0x6F0BFD48: "ret 0xc",
}
H_PINS_210 = {
    0x6F0C0213: "cmp dword ptr [ecx + 0x8c], 0x0",
    0x6F0C021C: "mov eax, dword ptr [ecx + 0x9c]",
    0x6F0C0226: "cmp byte ptr [eax], 0x0",
    0x6F0C022B: "push ecx",
    0x6F0C022C: "mov ecx, dword ptr [ebp + 0x8]",
    0x6F0C022F: "call 0x6f0c07c0",
    0x6F0C0235: "ret 0x4",
}
H_PINS_240 = {
    0x6F0C0243: "cmp dword ptr [ecx + 0x8c], 0x0",
    0x6F0C0250: "call 0x6f0c0830",
    0x6F0C0256: "ret 0x4",
}

# B 通道：RTTI 基链期望
RTTI_EXPECT = {
    0x6F95CDC4: (".?AVCSimpleTexture@@",
                 [".?AVCSimpleTexture@@", ".?AVCSimpleRegion@@", ".?AVCLayoutFrame@@"]),
    0x6F95CD88: (".?AVCSimpleRegion@@",
                 [".?AVCSimpleRegion@@", ".?AVCLayoutFrame@@"]),
    0x6F95C8A4: (".?AVCSimpleFrame@@",
                 [".?AVCSimpleFrame@@", ".?AVCLayoutFrame@@"]),
    0x6F95CE00: (".?AVCSimpleFontString@@",
                 [".?AVCSimpleFontString@@", ".?AVCSimpleRegion@@", ".?AVCLayoutFrame@@"]),
}

# C 通道：三表几何期望
FACTORY_ROWS = {27: 0x6F0772A0, 28: 0x6F077320, 29: 0x6F0773A0,
                30: 0x6F077420, 31: 0x6F0774A0, 32: 0x6F077520}
ASM_ROWS_0_26_NONZERO = True
ASM_ROWS_33_38 = [0x6F0949B0, 0x6F094A00, 0x6F094A80,
                  0x6F094B50, 0x6F094BA0, 0x6F094BE0]
WRAPPER_ROWS_33_37 = [0x6F08F2F0, 0x6F08F370, 0x6F08F3F0,
                      0x6F08F470, 0x6F08F4F0]
FACTORY_TABLE = 0x6F956EE8   # factory(i) = dword@(FACTORY_TABLE+4+8*i)
ASM_TABLE = 0x6F95A4A0
WRAPPER_TABLE = 0x6FB66230

# E 通道：FUN_6f072430 case 谱期望
SWITCH_CASES_EXPECT = set(range(0, 0x14)) | set(range(0x15, 0x21))

# F 通道：函数界普查带
FDF_BAND = (0x6F067000, 0x6F096600)
FRAME_BAND = (0x6F0A0000, 0x6F0C2000)
BASE_CTOR = 0x6F06F570
BASE_CTOR_STATION = 0x6F06F5FC
SIMPLEFRAME_CTOR = 0x6F06FBF0
SF_CALL_BASE_STATION = 0x6F06FC1C
SF_LINEAGE_STATION = 0x6F06FCE5

# J 通道：callers 期望（ev43-a/c/f raw REA procedure_callers）
J_EXPECT = {
    "ev43a:FUN_6f06f570": [0x6F068B30, 0x6F06A550, 0x6F06F750, 0x6F06FBF0, 0x6F0775A0],
    "ev43a:FUN_6f0c0210": [],
    "ev43a:FUN_6f0cfaa0": [],
    "ev43a:FUN_6f0cf9f0": [0x6F0CDCD0, 0x6F0CE040, 0x6F0CE350, 0x6F0CE5A0,
                           0x6F0CE970, 0x6F0CEDA0, 0x6F9441E0],
    "ev43f:FUN_6f070980": [0x6F071F70],
    "ev43f:FUN_6f0709f0": [0x6F072430],
    "ev43f:FUN_6f0951a0": [],
}
WALKER_CALLERS_KEY = "ev43c:FUN_6f095a50"
BRIDGE = 0x6F090750

# K 通道：伪码子串钉（归一空白后 contains）
K_SUBSTR = {
    ("ev43c", "0x6f095a50"): ["PTR_LAB_6f95a4a0", "+ 0x2c)]", "FUN_6f094de0()", "FUN_6f0a1380"],
    ("ev43f", "0x6f0951a0"): ["+ 0x2c) = param_3", "FUN_6f051310"],
    ("ev43g", "0x6f071f70"): ["FrameHashNode.h", "FUN_6f070980"],
    ("ev43a", "0x6f0cfaa0"): ["Ordinal_403(param_1", "s___AUBATCHEDRENDERFONTDESC___6fb7dda0"],
    ("ev43a", "0x6f0cf9f0"): ["in_ECX[4] = 0", "FUN_6f0d0620()", "param_1 == 0", "0xc"],
    ("ev43a", "0x6f0cdcd0"): ["TSHashTable<BATCHEDRENDERFONTDESC,HASHKEY_NONE>::vftable", "FUN_6f0cf9f0(1)"],
}
D_LITERAL_EXPECT = [
    ("0x6f0772a0", "FUN_6f06fbf0(0x1b)"),
    ("0x6f077320", "FUN_6f08d630(0x1c)"),
    ("0x6f0773a0", "FUN_6f08d7e0(0x1d)"),
    ("0x6f077420", "FUN_6f08ddb0(0x1e)"),
    ("0x6f0774a0", "FUN_6f08df70(0x1f)"),
    ("0x6f077520", "FUN_6f08e0d0(0x20)"),
]
TAG_STRING_ADDR = 0x6FB7DDA0
TAG_STRING = ".?AUBATCHEDRENDERFONTDESC@@"
VT_SLOT_FS12 = 0x6F95CE30   # CSimpleFontString vt+0x30
VT_SLOT_TX12 = 0x6F95CDF4   # CSimpleTexture vt+0x30
COL_FS_ADDR = 0x6F95CDFC    # CSimpleFontString vt-4
COL_FS_EXPECT = 0x6FA6FF14


def parse_sections(data):
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
    optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
    base = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
    tbl = e_lfanew + 24 + optsz
    out = []
    for i in range(nsec):
        s = data[tbl + 40 * i: tbl + 40 * (i + 1)]
        nm = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, rawn = struct.unpack_from("<IIII", s, 8)
        out.append({"name": nm, "va": base + va, "vsize": vsize,
                    "raw": rawn, "rsize": rsize})
    return out


def load_raw(name):
    d = json.load(open(os.path.join(RAW, RAWS[name]), encoding="utf-8"))
    bodies, callers, asms = {}, {}, {}
    for r in d["results"]:
        txt = ""
        for c in r["result"].get("content", []):
            if c.get("type") == "text":
                txt += c["text"]
        inner = json.loads(txt)
        op = inner.get("operation")
        p = inner.get("parameters", {})
        nr = inner.get("normalized_result")
        if op == "batch_decompile":
            for it in nr["items"]:
                bodies.setdefault(it["address"], it.get("pseudocode") or "")
        elif op == "procedure_callers":
            callers[p["procedure"]] = [int(x, 16) if isinstance(x, str) else x
                                       for x in (nr or [])]
        elif op == "procedure_assembly":
            asms[p["procedure"]] = nr
    return bodies, callers, asms


def asm_to_lines(nr):
    out = {}
    for ln in nr.split("\n"):
        if ":" in ln:
            head, body = ln.split(":", 1)
            try:
                out[int(head.strip(), 16)] = body.strip()
            except ValueError:
                pass
    return out


def norm(s):
    return re.sub(r"\s+", "", s).lower()


def main():
    path = sys.argv[1]
    data = open(path, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    assert sha == EXPECT_SHA, "digest mismatch: %s" % sha

    lines = []
    fails = []

    def check(label, cond, detail=""):
        lines.append("%s %s %s" % ("[PASS]" if cond else "[FAIL]", label, detail))
        if not cond:
            fails.append(label)

    sec_meta = parse_sections(data)
    text = next(s for s in sec_meta if s["name"] == ".text")
    code = data[text["raw"]: text["raw"] + text["rsize"]]
    base_va = text["va"]

    def va2foff(va):
        for s in sec_meta:
            if s["va"] <= va < s["va"] + s["vsize"]:
                fo = s["raw"] + (va - s["va"])
                if fo < s["raw"] + s["rsize"]:
                    return fo
        return None

    def r32(va):
        fo = va2foff(va)
        return struct.unpack_from("<I", data, fo)[0] if fo is not None else None

    def td_name(td):
        fo = va2foff(td)
        if fo is None:
            return None
        raw = data[fo + 8: fo + 8 + 96]
        nul = raw.find(b"\0")
        return raw[:nul].decode("ascii", "replace") if nul >= 0 else None

    raws = {}
    for k in RAWS:
        raws[k] = load_raw(k)
    bodies = {}
    callers = {}
    asms = {}
    for k, (b, c, a) in raws.items():
        for addr, pc in b.items():
            bodies.setdefault(addr, pc)
        for proc, lst in c.items():
            callers.setdefault("%s:%s" % (k, proc), lst)
        for proc, nr in a.items():
            asms.setdefault(proc, nr)

    # ---- A 通道：ev35-j CSimpleTexture ctor asm 钉 ----
    lines.append("A ctor_channel_pins")
    a_lines = asm_to_lines(asms["FUN_6f0bfbd0"])
    for va, want in sorted(A_PINS.items()):
        got = a_lines.get(va, "?")
        check("A_%s" % hex(va), norm(got) == norm(want), "got=%r want=%r" % (got, want))

    # ---- B 通道：RTTI 基链直证 ----
    lines.append("B rtti_base_chains")
    for vt, (td_want, chain_want) in sorted(RTTI_EXPECT.items()):
        col = r32(vt - 4)
        ok = col is not None
        got_names = []
        got_td = None
        pmd_ok = True
        if ok:
            fo = va2foff(col)
            sig, off, cd, ptd, pcd = struct.unpack_from("<IIIII", data, fo)
            got_td = td_name(ptd)
            chd_fo = va2foff(pcd)
            _sig, _attr, nbase, pbca = struct.unpack_from("<IIII", data, chd_fo)
            for i in range(nbase):
                bf = va2foff(r32(pbca + 4 * i))
                ptd2, ncont, mdisp, pdisp, vdisp, _at = struct.unpack_from(
                    "<IIiiiI", data, bf)
                got_names.append(td_name(ptd2))
                if (mdisp, pdisp, vdisp) != (0, -1, 0):
                    pmd_ok = False
        check("B_%s_td" % hex(vt), got_td == td_want, "got=%r" % got_td)
        check("B_%s_chain" % hex(vt), got_names == chain_want,
              "got=%s" % got_names)
        if ok:
            check("B_%s_pmd" % hex(vt), pmd_ok, "PMD 全 (0,-1,0) 期望")

    # ---- C 通道：三表几何 ----
    lines.append("C three_table_geometry")
    for row, want in sorted(FACTORY_ROWS.items()):
        got = r32(FACTORY_TABLE + 4 + 8 * row)
        check("C_factory_row%d" % row, got == want, "got=%s" % hex(got) if got else "None")
    for row in range(27, 33):
        got = r32(ASM_TABLE + 4 * row)
        check("C_asm_row%d_zero" % row, got == 0, "got=%s" % hex(got) if got else "None")
        got_w = r32(WRAPPER_TABLE + 4 * row)
        check("C_wrap_row%d_zero" % row, got_w == 0, "got=%s" % hex(got_w) if got_w else "None")
    got_rows = [r32(ASM_TABLE + 4 * r) for r in range(33, 39)]
    check("C_asm_rows33_38", got_rows == ASM_ROWS_33_38,
          "got=%s" % [hex(x) if x else None for x in got_rows])
    for r in range(0, 27):
        if r32(ASM_TABLE + 4 * r) in (0, None):
            check("C_asm_row%d_nonzero" % r, False, "行 0..26 应非零")
    got_w = [r32(WRAPPER_TABLE + 4 * r) for r in range(33, 38)]
    check("C_wrap_rows33_37", got_w == WRAPPER_ROWS_33_37,
          "got=%s" % [hex(x) if x else None for x in got_w])
    check("C_wrap_row38_zero", r32(WRAPPER_TABLE + 4 * 38) == 0, "行 38 应 0")

    # ---- D 通道：六工厂字面钉（ev43-b raw 伪码）----
    lines.append("D factory_literals")
    for addr, want in D_LITERAL_EXPECT:
        pc = bodies.get(addr, "")
        check("D_%s" % addr, norm(want) in norm(pc), "want=%r" % want)

    # ---- E 通道：FUN_6f072430 case 谱 ----
    lines.append("E switch_case_spectrum")
    pc = bodies.get("0x6f072430", "")
    cases = set()
    for m in re.finditer(r"case (0x[0-9a-fA-F]+|\d+):", pc):
        cases.add(int(m.group(1), 0))
    check("E_case_set", cases == SWITCH_CASES_EXPECT,
          "got=%s" % sorted(hex(c) for c in cases))
    check("E_no_33_38_case", all(c < 0x21 for c in cases),
          "0x21..0x26 应缺席")

    # ---- F 通道：+0x2C 函数界 W 站普查 ----
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True

    # code[] 为 VA 相对切片（基址 base_va）；全部 .text 索引用 va-base_va，
    # va2foff 仅用于 data 直读（.rdata/.data），不得混入 code[] 索引（ev87 口径）。
    def decode_func(start, end=None):
        if end is None:
            end = start + 0x1400
        rel = start - base_va
        insns = []
        for i in md.disasm(code[rel: end - base_va], start):
            insns.append(i)
        return insns

    lines.append("F plus2c_func_bounded_census")
    all_stations = []
    for lo, hi in (FDF_BAND, FRAME_BAND):
        p = lo - base_va
        while p < hi - base_va:
            if (code[p] == 0x55 and code[p + 1] == 0x8B and code[p + 2] == 0xEC
                    and (p == 0 or code[p - 1] in PROLOGUE_TAILS)):
                fs = base_va + p
                insns = decode_func(fs)
                n = sum(i.size for i in insns)
                for i in insns:
                    for op in i.operands:
                        if (op.type == capstone.x86.X86_OP_MEM
                                and (op.mem.disp & 0xFFFFFFFF) == 0x2C
                                and op.access & capstone.CS_AC_WRITE):
                            imm = None
                            for o2 in i.operands:
                                if o2.type == capstone.x86.X86_OP_IMM:
                                    imm = o2.imm & 0xFFFFFFFF
                            all_stations.append((i.address, fs, i.mnemonic,
                                                 i.op_str, imm))
                p += max(4, n)
            else:
                p += 1
    bad_imm = [s for s in all_stations if s[4] is not None and 0x21 <= s[4] <= 0x26]
    check("F_no_imm33_38_station", len(bad_imm) == 0,
          "bad=%s" % [(hex(s[0]), s[4]) for s in bad_imm])
    lines.append("  total_stations=%d" % len(all_stations))
    for st, fs, mn, ops, imm in all_stations:
        lines.append("    %s func=%s %s %s imm=%s"
                     % (hex(st), hex(fs), mn, ops,
                        hex(imm) if imm is not None else "-"))
    b_insns = decode_func(BASE_CTOR)
    got_form = None
    for i in b_insns:
        if i.address == BASE_CTOR_STATION:
            got_form = (i.mnemonic, i.op_str)
    check("F_base_ctor_station", got_form is not None
          and norm("%s %s" % got_form) == norm("mov dword ptr [edi + 0x2c], eax"),
          "got=%s" % (got_form,))
    sf_insns = decode_func(SIMPLEFRAME_CTOR)
    sf_calls = [(i.address, i.op_str) for i in sf_insns
                if i.mnemonic == "call" and i.op_str == "0x6f06f570"]
    check("F_sf_call_base", len(sf_calls) == 1 and sf_calls[0][0] == SF_CALL_BASE_STATION,
          "got=%s" % [(hex(a), o) for a, o in sf_calls])
    sf_lineage = [i for i in sf_insns
                  if i.mnemonic == "or" and "0x8000000" in i.op_str]
    check("F_sf_lineage_bit", len(sf_lineage) == 1
          and sf_lineage[0].address == SF_LINEAGE_STATION
          and norm(sf_lineage[0].op_str) == norm("dword ptr [esi + 0x48], 0x8000000"),
          "got=%s" % [(hex(i.address), i.op_str) for i in sf_lineage])

    # ---- G 通道：池域体级＋tag 串 ----
    lines.append("G pool_body_pins")
    fo = va2foff(TAG_STRING_ADDR)
    got_tag = data[fo: fo + len(TAG_STRING)].decode("ascii", "replace")
    check("G_tag_string", got_tag == TAG_STRING, "got=%r" % got_tag)

    # ---- H 通道：槽12 门形钉 ----
    lines.append("H slot12_gate_pins")
    h_lines = asm_to_lines(asms["FUN_6f0c0210"])
    for va, want in sorted(H_PINS_210.items()):
        got = h_lines.get(va, "?")
        check("H210_%s" % hex(va), norm(got) == norm(want), "got=%r want=%r" % (got, want))
    h2_lines = asm_to_lines(asms["FUN_6f0c0240"])
    for va, want in sorted(H_PINS_240.items()):
        got = h2_lines.get(va, "?")
        check("H240_%s" % hex(va), norm(got) == norm(want), "got=%r want=%r" % (got, want))

    # ---- I 通道：vtable 面零桥直读 ----
    lines.append("I vtable_face")
    check("I_vt_fs_slot12", r32(VT_SLOT_FS12) == 0x6F0C0210,
          "got=%s" % hex(r32(VT_SLOT_FS12) or 0))
    check("I_vt_tx_slot12", r32(VT_SLOT_TX12) == 0x6F0C0240,
          "got=%s" % hex(r32(VT_SLOT_TX12) or 0))
    check("I_col_fs", r32(COL_FS_ADDR) == COL_FS_EXPECT,
          "got=%s" % hex(r32(COL_FS_ADDR) or 0))
    col_fo = va2foff(COL_FS_EXPECT)
    col_ptd = struct.unpack_from("<I", data, col_fo + 12)[0]
    check("I_col_fs_td", td_name(col_ptd) == ".?AVCSimpleFontString@@",
          "got=%r" % td_name(col_ptd))
    refs = {}
    for s in sec_meta:
        if s["name"] not in (".rdata", ".data"):
            continue
        blob = data[s["raw"]: s["raw"] + s["rsize"]]
        for tgt, key in ((0x6F0C0210, "fs"), (0x6F0C0240, "tx")):
            pat = struct.pack("<I", tgt)
            off = 0
            while True:
                j = blob.find(pat, off)
                if j < 0:
                    break
                refs.setdefault(key, []).append(s["va"] + j)
                off = j + 4
    check("I_refs_fs12_unique", refs.get("fs") == [VT_SLOT_FS12],
          "got=%s" % [hex(x) for x in refs.get("fs", [])])
    check("I_refs_tx12_unique", refs.get("tx") == [VT_SLOT_TX12],
          "got=%s" % [hex(x) for x in refs.get("tx", [])])

    # ---- J 通道：callers 交叉钉 ----
    lines.append("J callers_cross_pins")
    for key, want in sorted(J_EXPECT.items()):
        got = sorted(callers.get(key, []))
        check("J_%s" % key, got == sorted(want),
              "got=%s want=%s" % ([hex(x) for x in got], [hex(x) for x in sorted(want)]))
    walkers = sorted(callers.get(WALKER_CALLERS_KEY, []))
    check("J_walker_count12", len(walkers) == 12,
          "got=%d %s" % (len(walkers), [hex(x) for x in walkers]))

    # ---- K 通道：走查器/上游/池域伪码钉＋walkers 全闭 ----
    lines.append("K walker_upstream_pins")
    asm_rows = set()
    for r in range(0, 27):
        v = r32(ASM_TABLE + 4 * r)
        if v:
            asm_rows.add(v)
    asm_rows |= set(ASM_ROWS_33_38)
    outside = [x for x in walkers if x != BRIDGE and x not in asm_rows]
    check("K_walkers_in_table", len(outside) == 0,
          "outside=%s" % [hex(x) for x in outside])
    for (rk, addr), subs in sorted(K_SUBSTR.items()):
        pc = bodies.get(addr, "")
        for sub in subs:
            check("K_%s_%s_%s" % (rk, addr, re.sub(r"\W+", "", sub)[:24]),
                  norm(sub) in norm(pc), "want=%r" % sub)

    digest = hashlib.sha256(("\n".join(lines) + "\n").encode("utf-8")).hexdigest()
    lines.append("assert_digest_sha256=%s" % digest)
    lines.append("fails=%d" % len(fails))
    text_out = "\n".join(lines) + "\n"
    if "--write" in sys.argv:
        os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text_out)
        print("written %s" % SUMMARY)
    else:
        prev = open(SUMMARY, "r", encoding="utf-8", newline="\n").read()
        print("check_vs_existing=%s" % (prev == text_out))
    print("fails=%d" % len(fails))
    for f3 in fails:
        print("  FAIL %s" % f3)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())
