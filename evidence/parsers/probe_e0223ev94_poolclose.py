#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0223 增补（RENDER-EV-94）零桥探针：第 93 轮沿留①–⑧ 池域残面全收口（断言式，双跑同哈希）。

沿留（e0223.md 第 93 轮增补节「适用范围与沿留移交（第 94 轮起）」①–⑧）：
  ①FUN_6f0deb70（d75e0 第三 caller）＋FUN_6f0d06b0 三 caller {6f0cdb50,6f0cdfa0,6f0d4910} 体级
  ②FUN_6f0e0b70 形参通道＋0x6fbbd360 上下文对象语义
  ③FUN_6f174d50（cf420 到达链上一跳容器）体级＋callers（含 e0279:674 假阴性勘正素材）
  ④FUN_6f0d8740 体级＋两 caller 容器 {6f0ce0d0,6f0ce3f0}
  ⑤d57a0 子体群 {d73a0,d51e0,d50c0,d5150,6f0e0e30}＋d5d80（零 E8 函数指针面）
  ⑥bucket entry {+4,+8} 双域语义对拍 cfac0 插链侧＋d0620 复位侧定谳
  ⑦0x6fb66554..0x6fb665b0 七池锚带＋0x6fbbd360/7c/84＋0x6fbe3b74/78 完整 init/push/pop/drain/atexit 图谱
  ⑧d5910 两 caller 容器 {6f0ce320,6f0ce570}＋三未解站容器 {6f0ce2f0,6f0ce4a0,6f0ce800}。

输入：冻结 Game.dll（sha256 e04d1716…0c3a 基准）。只读不写盘（除 --write 摘要）。
用法：python -I probe_e0223ev94_poolclose.py <Game.dll> [--write|--check]
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SUMMARY = os.path.join(REPO, "evidence", "summaries", "e0223ev94-poolclose.txt")
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


class PE:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        self.sha = hashlib.sha256(self.data).hexdigest()
        pe_off = struct.unpack_from("<I", self.data, 0x3C)[0]
        num_sec = struct.unpack_from("<H", self.data, pe_off + 6)[0]
        opt_sz = struct.unpack_from("<H", self.data, pe_off + 20)[0]
        self.base = struct.unpack_from("<I", self.data, pe_off + 24 + 28)[0]
        self.secs = []
        for i in range(num_sec):
            o = pe_off + 24 + opt_sz + i * 40
            name = self.data[o : o + 8].rstrip(b"\x00").decode("latin1")
            vs, va, rs, rp = struct.unpack_from("<4I", self.data, o + 8)
            self.secs.append((name, self.base + va, vs, rp, rs))
        self.text = [s for s in self.secs if s[0] == ".text"][0]
        self.t_va, self.t_rp, self.t_rs = self.text[1], self.text[3], self.text[4]
        self.tbytes = self.data[self.t_rp : self.t_rp + self.t_rs]
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def v2o(self, va):
        for _, sv, vs, rp, rs in self.secs:
            if sv <= va < sv + max(vs, rs):
                off = va - sv
                return rp + off if off < rs else None
        return None

    def r32(self, va):
        o = self.v2o(va)
        return struct.unpack_from("<I", self.data, o)[0] if o is not None else None

    def rstr(self, va, mx=256):
        o = self.v2o(va)
        if o is None:
            return None
        e = self.data.find(b"\x00", o, o + mx)
        return self.data[o:e].decode("latin1") if e >= 0 else None

    def disasm_range(self, start, end):
        o = self.v2o(start)
        return {
            ins.address: (ins.mnemonic, ins.op_str)
            for ins in self.md.disasm(self.data[o : o + (end - start)], start)
        }

    def disasm_list(self, start, end):
        o = self.v2o(start)
        return list(self.md.disasm(self.data[o : o + (end - start)], start))

    def census_e8_e9(self, target):
        hits = []
        tb = self.tbytes
        t_va = self.t_va
        for i in range(len(tb) - 5):
            op = tb[i]
            if op in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", tb, i + 1)[0]
                if ((t_va + i + 5 + rel) & 0xFFFFFFFF) == target:
                    hits.append((t_va + i, "call" if op == 0xE8 else "jmp"))
        return hits

    def census_data_dword(self, val):
        pat = struct.pack("<I", val)
        hits = []
        for name, sv, _, rp, rs in self.secs:
            if name in (".text", ".idata") or rs == 0:
                continue
            ch = self.data[rp : rp + rs]
            p = 0
            while True:
                ix = ch.find(pat, p)
                if ix < 0:
                    break
                hits.append((name, sv + ix))
                p = ix + 1
        return hits

    def census_text_push_imm32(self, val):
        pat = b"\x68" + struct.pack("<I", val)
        hits = []
        tb = self.tbytes
        p = 0
        while True:
            ix = tb.find(pat, p)
            if ix < 0:
                break
            hits.append(self.t_va + ix)
            p = ix + 1
        return hits


def run(dll_path):
    pe = PE(dll_path)
    lines = []
    fails = 0
    passes = 0

    def chk(tag, cond, detail):
        nonlocal fails, passes
        if cond:
            passes += 1
            lines.append(f"[PASS] {tag}: {detail}")
        else:
            fails += 1
            lines.append(f"[FAIL] {tag}: {detail}")

    lines.append("# E-0223 RENDER-EV-94 零桥探针摘要（第 93 轮沿留①–⑧ 池域残面全收口）")
    lines.append(f"target=Game.dll sha256={pe.sha}")
    chk("HDR_SHA", pe.sha == EXPECT_SHA, f"sha256={pe.sha}")

    # =========================================================================
    # A. 核心体精确 asm 站钉（来自 ev50-a..d procedure_info 边界＋capstone 直读）
    # =========================================================================
    lines.append("")
    lines.append("## A. 核心新定谳体精确 asm 站钉")

    # A1: FUN_6f0deb70 [0x6f0deb70, 0x6f0dec08) 152B (① CGxString 回收原语)
    d_deb70 = pe.disasm_range(0x6F0DEB70, 0x6F0DEC08)
    for va, mn, op in [
        (0x6F0DEB74, "mov", "edi, dword ptr [esi + 0x10]"),
        (0x6F0DEB82, "not", "ecx"),
        (0x6F0DEBA7, "lea", "ecx, [esi + 0x48]"),
        (0x6F0DEBAA, "call", "0x6f0dec10"),
        (0x6F0DEBB1, "mov", "edx, 0x6fb66590"),
        (0x6F0DEBC6, "not", "ecx"),
        (0x6F0DEBE8, "mov", "ecx, dword ptr [0x6fb66590]"),
        (0x6F0DEBFC, "mov", "dword ptr [0x6fb66590], edx"),
        (0x6F0DEC03, "jmp", "0x6f0d75e0"),
    ]:
        got = d_deb70.get(va)
        chk(f"A1_deb70_{va:x}", got == (mn, op), f"0x{va:08x}={got}")

    # A2: FUN_6f0e0b70 [0x6f0e0b70, 0x6f0e0be9) 121B (② 形参通道＋零 ECX 读入)
    ins_e0b70 = pe.disasm_list(0x6F0E0B70, 0x6F0E0BE9)
    d_e0b70 = {i.address: (i.mnemonic, i.op_str) for i in ins_e0b70}
    for va, mn, op in [
        (0x6F0E0B74, "mov", "esi, dword ptr [ebp + 8]"),
        (0x6F0E0B77, "cmp", "dword ptr [esi + 8], 0"),
        (0x6F0E0B85, "mov", "ecx, dword ptr [esi + 8]"),
        (0x6F0E0B8C, "not", "ecx"),
        (0x6F0E0BB1, "lea", "edx, [esi + 0xc]"),
        (0x6F0E0BC2, "not", "ecx"),
        (0x6F0E0BE6, "ret", "4"),
    ]:
        got = d_e0b70.get(va)
        chk(f"A2_e0b70_{va:x}", got == (mn, op), f"0x{va:08x}={got}")
    first_ecx = next(
        (i.address, i.mnemonic, i.op_str) for i in ins_e0b70 if "ecx" in i.op_str
    )
    chk(
        "A2_e0b70_no_input_ecx",
        first_ecx == (0x6F0E0B85, "mov", "ecx, dword ptr [esi + 8]"),
        f"first_ecx_use=0x{first_ecx[0]:08x} {first_ecx[1]} {first_ecx[2]} (overwrite, never read as input)",
    )

    # A3: FUN_6f174d50 [0x6f174d50, 0x6f174d6d) 29B + FUN_6f175c40 1B ret (③ 关机编排体)
    ins_174d50 = pe.disasm_list(0x6F174D50, 0x6F174D6D)
    expect_174d50 = [
        (0x6F174D50, "cmp", "dword ptr [0x6fbe3a34], 0"),
        (0x6F174D57, "je", "0x6f174d5e"),
        (0x6F174D59, "call", "0x6f178060"),
        (0x6F174D5E, "call", "0x6f175340"),
        (0x6F174D63, "call", "0x6f175c40"),
        (0x6F174D68, "jmp", "0x6f175df0"),
    ]
    got_174d50 = [(i.address, i.mnemonic, i.op_str) for i in ins_174d50]
    chk("A3_174d50_exact_6insns", got_174d50 == expect_174d50, f"len={len(got_174d50)} tail=0x6f174d68->0x6f175df0")
    ins_175c40 = pe.disasm_list(0x6F175C40, 0x6F175C41)
    chk("A3_175c40_ret_stub", [(i.address, i.mnemonic) for i in ins_175c40] == [(0x6F175C40, "ret")], "1B ret stub")

    # A4: FUN_6f0d8740 [0x6f0d8740, 0x6f0d877a) 58B (④ IGXUTEXTLINE 子数组销毁)
    d_d8740 = pe.disasm_range(0x6F0D8740, 0x6F0D877A)
    for va, mn, op in [
        (0x6F0D8746, "cmp", "dword ptr [ebx + 0xc], esi"),
        (0x6F0D8750, "mov", "eax, dword ptr [ebx + 0x10]"),
        (0x6F0D8753, "mov", "edi, dword ptr [eax + esi*4]"),
        (0x6F0D875C, "call", "0x6f0d5b80"),
        (0x6F0D8763, "push", "-1"),
        (0x6F0D8765, "push", "0x6f950b70"),
        (0x6F0D876B, "call", "0x6f1205ce"),
        (0x6F0D8779, "ret", ""),
    ]:
        got = d_d8740.get(va)
        chk(f"A4_d8740_{va:x}", got == (mn, op), f"0x{va:08x}={got}")

    # A5: FUN_6f0cfac0 [0x6f0cfac0, 0x6f0cfb9a) + FUN_6f0d0620 [0x6f0d0620, 0x6f0d0663) (⑥ TSExplicitList 插链/复位对拍)
    d_cfac0 = pe.disasm_range(0x6F0CFAC0, 0x6F0CFB9A)
    for va, mn, op in [
        (0x6F0CFAC6, "push", "-2"),
        (0x6F0CFAC8, "push", "0x6fb7dda0"),
        (0x6F0CFACF, "mov", "ecx, 0x6fbba1d0"),
        (0x6F0CFAD4, "call", "0x6f04d150"),
        (0x6F0CFAE9, "lea", "eax, [esi + 0x20]"),
        (0x6F0CFB15, "mov", "dword ptr [eax], eax"),
        (0x6F0CFB17, "not", "eax"),
        (0x6F0CFB19, "mov", "dword ptr [esi + 0x1c], 0x10"),
        (0x6F0CFB20, "mov", "dword ptr [esi + 0x24], eax"),
        (0x6F0CFB5B, "lea", "edi, [ebx + 4]"),
        (0x6F0CFB5E, "mov", "dword ptr [edx], edi"),
        (0x6F0CFB60, "mov", "eax, dword ptr [edi + 4]"),
        (0x6F0CFB75, "mov", "dword ptr [edi + 4], esi"),
        (0x6F0CFB90, "mov", "dword ptr [edi + 4], esi"),
        (0x6F0CFB97, "ret", "0xc"),
    ]:
        got = d_cfac0.get(va)
        chk(f"A5_cfac0_{va:x}", got == (mn, op), f"0x{va:08x}={got}")

    d_d0620 = pe.disasm_range(0x6F0D0620, 0x6F0D0663)
    for va, mn, op in [
        (0x6F0D0624, "mov", "edx, dword ptr [edi + 8]"),
        (0x6F0D0629, "jle", "0x6f0d0660"),
        (0x6F0D062B, "mov", "eax, dword ptr [edi]"),
        (0x6F0D063C, "not", "edx"),
        (0x6F0D0651, "mov", "dword ptr [eax], 0"),
        (0x6F0D0657, "mov", "dword ptr [eax + 4], 0"),
        (0x6F0D0662, "ret", ""),
    ]:
        got = d_d0620.get(va)
        chk(f"A5_d0620_{va:x}", got == (mn, op), f"0x{va:08x}={got}")

    # A6: FUN_6f944510 (atexit 0x6fbbd360 dtor) & FUN_6f0d4010 (0x6fbbd360 ctor)
    d_944510 = pe.disasm_range(0x6F944510, 0x6F9445B8)
    for va, mn, op in [
        (0x6F944515, "push", "0x6f8b6f54"),
        (0x6F944532, "mov", "dword ptr [0x6fbbd360], 0x6f95d690"),
        (0x6F94453E, "mov", "ecx, 0x6fbbd360"),
        (0x6F94454A, "call", "0x6f0db450"),
        (0x6F94454F, "mov", "ecx, 0x6fbbd374"),
        (0x6F944554, "call", "0x6f0d4d60"),
        (0x6F944559, "mov", "ecx, 0x6fbbd364"),
        (0x6F94455E, "call", "0x6f0e0f60"),
        (0x6F944595, "mov", "dword ptr [0x6fbbd368], 0"),
        (0x6F94459F, "mov", "dword ptr [0x6fbbd36c], 0"),
        (0x6F9445B7, "ret", ""),
    ]:
        got = d_944510.get(va)
        chk(f"A6_944510_{va:x}", got == (mn, op), f"0x{va:08x}={got}")

    d_d4010 = pe.disasm_range(0x6F0D4010, 0x6F0D4069)
    for va, mn, op in [
        (0x6F0D4017, "mov", "dword ptr [esi], 0x6f95d690"),
        (0x6F0D402E, "mov", "dword ptr [esi + 4], 0xdddddddd"),
        (0x6F0D405B, "cmp", "dword ptr [esi + 4], 0xc"),
        (0x6F0D4064, "call", "0x6f0e0f60"),
    ]:
        got = d_d4010.get(va)
        chk(f"A6_d4010_{va:x}", got == (mn, op), f"0x{va:08x}={got}")

    # A7: ⑧ 三胞胎 43B deleting-dtor (6f0ce2f0/6f0ce320/6f0ce4a0) + 双胞胎 38B drain (6f0ce570/6f0ce800)
    for base_va, callee_va, lbl in [
        (0x6F0CE2F0, 0x6F0D57A0, "ce2f0_CGxFont_deldtor"),
        (0x6F0CE320, 0x6F0D5910, "ce320_CGxString_deldtor"),
        (0x6F0CE4A0, 0x6F0D5B80, "ce4a0_TEXTLINETEX_deldtor"),
    ]:
        dm = pe.disasm_range(base_va, base_va + 43)
        ok = (
            dm.get(base_va + 6) == ("call", f"0x{callee_va:x}")
            and dm.get(base_va + 0xB) == ("test", "byte ptr [ebp + 8], 1")
            and dm.get(base_va + 0x19) == ("push", "0x6f950b70")
            and dm.get(base_va + 0x1F) == ("call", "0x6f1205ce")
            and dm.get(base_va + 0x28) == ("ret", "4")
        )
        chk(f"A7_{lbl}", ok, f"0x{base_va:08x} len=43 call=0x{callee_va:08x} Ordinal_403(-1,delete)")

    for base_va, callee_va, td_va, lbl in [
        (0x6F0CE570, 0x6F0D5910, 0x6FB7DE00, "ce570_CGxString_drain"),
        (0x6F0CE800, 0x6F0D5B80, 0x6FB7DDC4, "ce800_TEXTLINETEX_drain"),
    ]:
        dm = pe.disasm_range(base_va, base_va + 38)
        calls = [v for k, v in dm.items() if v[0] == "call"]
        pushes = [v[1] for k, v in dm.items() if v[0] == "push"]
        ok = (
            ("call", f"0x{callee_va:x}") in calls
            and ("call", "0x6f1205ce") in calls
            and f"0x{td_va:x}" in pushes
            and "-2" in pushes
        )
        chk(f"A7_{lbl}", ok, f"0x{base_va:08x} len=38 call=0x{callee_va:08x} TD=0x{td_va:08x}")

    # =========================================================================
    # B. E8/E9 普查 ＋ 数据面 dword 普查 ＋ .text imm32 普查（双通道）
    # =========================================================================
    lines.append("")
    lines.append("## B. E8/E9＋数据面＋imm32 双通道普查")

    # B1: ③ FUN_6f174d50 — 打破 REA callers=[] 假阴性（0x6f02773d in E-0204 FUN_6f027700）
    e89_174d50 = pe.census_e8_e9(0x6F174D50)
    dw_174d50 = pe.census_data_dword(0x6F174D50)
    imm_174d50 = pe.census_text_push_imm32(0x6F174D50)
    chk("B1_174d50_e8_exact_1", e89_174d50 == [(0x6F02773D, "call")], f"hits={[(hex(a),k) for a,k in e89_174d50]}")
    chk("B1_174d50_data_dw_0", dw_174d50 == [], f"data_dw={dw_174d50}")
    chk("B1_174d50_push_imm_0", imm_174d50 == [], f"push_imm={imm_174d50}")

    # B2: ② 6f0e0b70, ④ 6f0d8740, ① 6f0deb70, ① 6f0d4910
    chk("B2_e0b70_e8_exact_1", pe.census_e8_e9(0x6F0E0B70) == [(0x6F0D761B, "call")], "caller=0x6f0d75e0")
    chk(
        "B2_d8740_e8_exact_4",
        pe.census_e8_e9(0x6F0D8740)
        == [(0x6F0CE100, "call"), (0x6F0CE420, "call"), (0x6F0CE78A, "call"), (0x6F0D86DC, "call")],
        "4 callers=ce0d0/ce3f0/ce750/d86c0 (1:1 REA)",
    )
    chk(
        "B2_deb70_e8_exact_2",
        pe.census_e8_e9(0x6F0DEB70) == [(0x6F0CEE7B, "call"), (0x6F0CF3B1, "call")],
        "2 callers=cee40/cf310 (1:1 REA)",
    )
    chk(
        "B2_d4910_e9_exact_2",
        pe.census_e8_e9(0x6F0D4910) == [(0x6F8B6D2E, "jmp"), (0x6F8B6E9E, "jmp")],
        "2 SEH unwind jmps in 0x6f8b6xxx",
    )

    # B3: ⑤ 6f0d5d80 函数指针面（E8/E9=0, data-dw=0, push imm32 恰 3 站）
    chk("B3_d5d80_e89_0", pe.census_e8_e9(0x6F0D5D80) == [], "E8/E9=0")
    chk("B3_d5d80_data_dw_0", pe.census_data_dword(0x6F0D5D80) == [], "data_dw=0")
    chk(
        "B3_d5d80_push_imm_3",
        pe.census_text_push_imm32(0x6F0D5D80) == [0x6F0D43B0, 0x6F0D57D6, 0x6F8B6EDD],
        "3 push imm32: d4300(ctor)/d57a0(dtor)/Unwind@6f8b6edd",
    )

    # B4: 九模板析构/drain 残余体双通道静态零引用（E8/E9=0 ∧ data-dw=0）
    for va, nm in [
        (0x6F0CE0D0, "ce0d0"),
        (0x6F0CE3F0, "ce3f0"),
        (0x6F0CE2F0, "ce2f0"),
        (0x6F0CE4A0, "ce4a0"),
        (0x6F0CE800, "ce800"),
        (0x6F0CE320, "ce320"),
        (0x6F0CE570, "ce570"),
        (0x6F0CDB50, "cdb50"),
        (0x6F0CDFA0, "cdfa0"),
    ]:
        e = pe.census_e8_e9(va)
        d = pe.census_data_dword(va)
        chk(f"B4_zero_static_{nm}", e == [] and d == [], f"0x{va:08x} E8/E9=0 data_dw=0")

    # =========================================================================
    # C. ⑤ CGxFont 三内嵌哈希表＋② 0x6fbbd360 RTTI COL→TD 全钉＋① 三 61B 同构体
    # =========================================================================
    lines.append("")
    lines.append("## C. RTTI COL->TD 五表全钉＋CGxFont 子体群＋TSExplicitList 析构三胞胎")

    for vft, expect_col, expect_td, expect_name in [
        (0x6F95D640, 0x6FA70580, 0x6FB7E16C, ".?AV?$TSHashTable@UGLYPHBITMAPDATA@@VHASHKEY_NONE@@@@"),
        (0x6F95D654, 0x6FA705C8, 0x6FB7E1AC, ".?AV?$TSHashTable@UCHARCODEDESC@@VHASHKEY_NONE@@@@"),
        (0x6F95D668, 0x6FA70610, 0x6FB7E1E8, ".?AV?$TSHashTable@UKERNNODE@@VKERNINGHASHKEY@@@@"),
        (0x6F95D67C, 0x6FA70658, 0x6FB7E228, ".?AV?$TAllocatorHashTable@UKERNNODE@@VKERNINGHASHKEY@@$0IA@@@"),
        (0x6F95D690, 0x6FA706A4, 0x6FB7E270, ".?AV?$TSHashTable@USTRINGVIEWMATRICES@@VHASHKEY_NONE@@@@"),
    ]:
        col = pe.r32(vft - 4)
        td = pe.r32(col + 12)
        nm = pe.rstr(td + 8)
        chk(
            f"C1_rtti_{vft:x}",
            (col, td, nm) == (expect_col, expect_td, expect_name),
            f"vft=0x{vft:08x}->COL=0x{col:08x}->TD=0x{td:08x} {nm}",
        )

    # C2: CGxFont 三 144B 哈希表析构体写 vft + callee 对 + 6f0d4300 ctor 写 0x6f95d67c + eh_vector_ctor
    for start, vft, seh, c1, c2, c3, lbl in [
        (0x6F0D50C0, 0x6F95D654, 0x6F8B6DA6, 0x6F0DB2A0, 0x6F0D4BE0, 0x6F0E0E30, "d50c0_CHARCODEDESC"),
        (0x6F0D5150, 0x6F95D640, 0x6F8B6DE6, 0x6F0DB330, 0x6F0D4C60, 0x6F0E0E80, "d5150_GLYPHBITMAPDATA"),
        (0x6F0D51E0, 0x6F95D668, 0x6F8B6E26, 0x6F0DB3C0, 0x6F0D4CE0, 0x6F0E0F10, "d51e0_KERNNODE"),
    ]:
        dm = pe.disasm_range(start, start + 144)
        vals = list(dm.values())
        ok = (
            ("push", f"0x{seh:x}") in vals
            and ("mov", f"dword ptr [esi], 0x{vft:x}") in vals
            and ("call", f"0x{c1:x}") in vals
            and ("call", f"0x{c2:x}") in vals
            and ("call", f"0x{c3:x}") in vals
        )
        chk(f"C2_{lbl}", ok, f"0x{start:08x} 144B vft=0x{vft:08x} seh=0x{seh:x} calls=({c1:x},{c2:x},{c3:x})")

    d_d4300 = pe.disasm_range(0x6F0D4300, 0x6F0D43F5)
    chk(
        "C2_d4300_ctor",
        d_d4300.get(0x6F0D4382) == ("mov", "dword ptr [edi + 0x6c], 0x6f95d67c")
        and d_d4300.get(0x6F0D43B0) == ("push", "0x6f0d5d80")
        and d_d4300.get(0x6F0D43B5) == ("push", "0x6f0d4860")
        and ("call", "0x6f771ab4") in d_d4300.values(),
        "0x6f0d4300 245B CGxFont ctor: KERNNODE alloc-vft + eh_vector_ctor(0x20,8,d4860,d5d80)",
    )

    d_d73a0 = pe.disasm_range(0x6F0D73A0, 0x6F0D73C4)
    chk(
        "C2_d73a0_reset",
        ("call", "0x6f0e1b90") in d_d73a0.values() and d_d73a0.get(0x6F0D73BF) == ("jmp", "0x6f0d74a0"),
        "0x6f0d73a0 36B: [+0xa0]->6f0e1b90 + zero + tail-jmp 6f0d74a0",
    )

    d_e0e30 = pe.disasm_range(0x6F0E0E30, 0x6F0E0E73)
    chk(
        "C2_e0e30_pop_loop",
        d_e0e30.get(0x6F0E0E34) == ("mov", "edx, dword ptr [edi + 8]")
        and ("not", "edx") in d_e0e30.values()
        and ("ret", "") in d_e0e30.values(),
        "0x6f0e0e30 67B: TSExplicitList pop-until-empty (not layout constants)",
    )

    # C3: ① d06b0 三 61B 同构 caller {6f0cdb50, 6f0cdfa0, 6f0d4910}
    for base_va, call_site, nm in [
        (0x6F0CDB50, 0x6F0CDB53, "cdb50"),
        (0x6F0CDFA0, 0x6F0CDFA3, "cdfa0"),
        (0x6F0D4910, 0x6F0D4913, "d4910"),
    ]:
        dm = pe.disasm_range(base_va, base_va + 61)
        ok = (
            dm.get(call_site) == ("call", "0x6f0d06b0")
            and ("not", "ecx") in dm.values()
            and ("mov", "dword ptr [esi + 4], 0") in dm.values()
            and ("mov", "dword ptr [esi + 8], 0") in dm.values()
        )
        chk(f"C3_tsexplicit_dtor_{nm}", ok, f"0x{base_va:08x} 61B: call d06b0@{call_site:x} + sentinel {{+4,+8}} detach")

    # =========================================================================
    # D. ⑦ 整条 .data 全局池锚带 (7×TSExplicitList) + 8×CRT init + 8×atexit + 容器读写站
    # =========================================================================
    lines.append("")
    lines.append("## D. ⑦ 全局池锚带 7×TSExplicitList＋8×CRT init＋8×atexit＋读写站全谱")

    anchor_specs = [
        (0x6FB66554, 0, 0x6F0030A0, 0x6F944180, 0x6F0D0670, "CGxFont"),
        (0x6FB66560, 0, 0x6F0030E0, 0x6F944280, 0x6F0D0700, "CGxStringBatch"),
        (0x6FB66574, 0, 0x6F0031A0, 0x6F944390, 0x6F0E0FB0, "TEXTLINETEXTURE"),
        (0x6FB66580, 0, 0x6F0031C0, 0x6F9443F0, 0x6F0E0ED0, "IGXUTEXTLINE"),
        (0x6FB6658C, 0, 0x6F003180, 0x6F944330, 0x6F0E0DF0, "CGxString_free"),
        (0x6FB66598, 0, 0x6F0031E0, 0x6F944450, 0x6F0E0DF0, "CGxString_active"),
        (0x6FB665A8, 0x18, 0x6F003200, 0x6F9444B0, 0x6F0E0F60, "STRINGVIEWMATRICES_free"),
    ]
    for base_va, link_off, crt_va, atexit_va, clear_fn, nm in anchor_specs:
        v0, v4, v8 = pe.r32(base_va), pe.r32(base_va + 4), pe.r32(base_va + 8)
        chk(
            f"D1_data_{nm}",
            (v0, v4, v8) == (link_off, base_va + 4, 0),
            f"0x{base_va:08x}={{+0:0x{v0:x}, +4:0x{v4:08x}(SELF), +8:0x{v8:x}}}",
        )
        dc = pe.disasm_range(crt_va, crt_va + 0x18)
        ok_crt = (
            dc.get(crt_va) == ("mov", f"eax, 0x{base_va+4:x}")
            and dc.get(crt_va + 5) == ("not", "eax")
            and dc.get(crt_va + 7) == ("push", f"0x{atexit_va:x}")
            and dc.get(crt_va + 0xC) == ("mov", f"dword ptr [0x{base_va+8:x}], eax")
            and dc.get(crt_va + 0x11) == ("call", "0x6f77121f")
        )
        chk(f"D2_crt_{nm}", ok_crt, f"CRT 0x{crt_va:08x}: [0x{base_va+8:08x}]=~0x{base_va+4:08x} + atexit(0x{atexit_va:08x})")
        da = pe.disasm_range(atexit_va, atexit_va + 0x51)
        ok_ax = (
            da.get(atexit_va) == ("mov", f"ecx, 0x{base_va:x}")
            and da.get(atexit_va + 5) == ("call", f"0x{clear_fn:x}")
            and ("mov", f"dword ptr [0x{base_va+8:x}], 0") in da.values()
        )
        chk(f"D3_atexit_{nm}", ok_ax, f"atexit 0x{atexit_va:08x}: call 0x{clear_fn:08x} + zero [0x{base_va+8:08x}]")

    # D4: 8th CRT init (0x6f003220 -> 0x6fbbd360)
    dc8 = pe.disasm_range(0x6F003220, 0x6F003236)
    chk(
        "D2_crt_STRINGVIEWMATRICES_hash",
        dc8.get(0x6F003220) == ("mov", "ecx, 0x6fbbd360")
        and dc8.get(0x6F003225) == ("call", "0x6f0d4010")
        and dc8.get(0x6F00322A) == ("push", "0x6f944510")
        and dc8.get(0x6F00322F) == ("call", "0x6f77121f"),
        "CRT 0x6f003220: ctor 6f0d4010(0x6fbbd360) + atexit(0x6f944510)",
    )

    # D5: 容器精确读写站抽钉（线性容器反汇编，零假阳性）
    site_checks = [
        (0x6F0CEBD0, 0x6F0CECD4, 0x6F0CEC92, "mov", "dword ptr [0x6fb66558], edx", "D5_cebd0_push_CGxFont"),
        (0x6F0CF660, 0x6F0CF803, 0x6F0CF7DC, "mov", "esi, dword ptr [0x6fb6655c]", "D5_cf660_read_CGxFont"),
        (0x6F0DECC0, 0x6F0DED46, 0x6F0DED3E, "mov", "dword ptr [0x6fb66578], edx", "D5_decc0_push_TEXTLINETEX"),
        (0x6F0DD700, 0x6F0DD761, 0x6F0DD701, "mov", "esi, dword ptr [0x6fb6657c]", "D5_dd700_pop_TEXTLINETEX"),
        (0x6F0DEC40, 0x6F0DECB1, 0x6F0DECA9, "mov", "dword ptr [0x6fb66584], esi", "D5_dec40_push_IGXUTEXTLINE"),
        (0x6F0DD460, 0x6F0DD4E4, 0x6F0DD461, "mov", "esi, dword ptr [0x6fb66588]", "D5_dd460_pop_IGXUTEXTLINE"),
        (0x6F0D94F0, 0x6F0D9574, 0x6F0D94F1, "mov", "esi, dword ptr [0x6fb66594]", "D5_d94f0_pop_CGxString_free"),
        (0x6F0D94F0, 0x6F0D9574, 0x6F0D9565, "mov", "ecx, 0x6fb66598", "D5_d94f0_link_CGxString_active"),
        (0x6F0D9580, 0x6F0D969E, 0x6F0D9580, "mov", "eax, dword ptr [0x6fbbd384]", "D5_d9580_hash_mask"),
        (0x6F0D9580, 0x6F0D969E, 0x6F0D9592, "mov", "eax, dword ptr [0x6fbbd37c]", "D5_d9580_hash_buckets"),
        (0x6F0D9580, 0x6F0D969E, 0x6F0D95B2, "mov", "esi, dword ptr [0x6fb665b0]", "D5_d9580_pop_SVM_free"),
        (0x6F0D9580, 0x6F0D969E, 0x6F0D9684, "mov", "dword ptr [0x6fb665ac], edx", "D5_d9580_push_SVM_new"),
        (0x6F0DF070, 0x6F0DF3E5, 0x6F0DF1C5, "mov", "eax, dword ptr [0x6fbbd384]", "D5_df070_read_SVM_mask"),
        (0x6F0DF070, 0x6F0DF3E5, 0x6F0DF1CF, "mov", "edx, dword ptr [0x6fbbd37c]", "D5_df070_read_SVM_buckets"),
        (0x6F0E0740, 0x6F0E0883, 0x6F0E07C1, "mov", "eax, dword ptr [0x6fbbd384]", "D5_e0740_read_SVM_mask"),
        (0x6F0E0740, 0x6F0E0883, 0x6F0E07D4, "mov", "edx, dword ptr [0x6fbbd37c]", "D5_e0740_read_SVM_buckets"),
        (0x6F0DA310, 0x6F0DA370, 0x6F0DA310, "mov", "ecx, 0x6fb665a8", "D5_da310_drain_SVM_anchor"),
    ]
    cache = {}
    for s, e, va, mn, op, tag in site_checks:
        if (s, e) not in cache:
            cache[(s, e)] = pe.disasm_range(s, e)
        got = cache[(s, e)].get(va)
        chk(tag, got == (mn, op), f"0x{va:08x}={got}")

    # D6: 0x6fbe3b74/78 默认字体句柄双槽全 .text 恰 5 站闭环
    pat_b74 = struct.pack("<I", 0x6FBE3B74)
    occ_b74 = []
    p = 0
    while True:
        ix = pe.tbytes.find(pat_b74, p)
        if ix < 0:
            break
        occ_b74.append(pe.t_va + ix)
        p = ix + 1
    chk("D6_6fbe3b74_text_occ_5", len(occ_b74) == 5, f"raw_occ={[hex(a) for a in occ_b74]}")
    d_175da0 = pe.disasm_range(0x6F175DA0, 0x6F175DF0)
    d_175df0 = pe.disasm_range(0x6F175DF0, 0x6F175E1A)
    d_175f00 = pe.disasm_range(0x6F175F00, 0x6F175F10)
    chk(
        "D6_6fbe3b74_5sites_exact",
        d_175da0.get(0x6F175DA6) == ("mov", "ecx, dword ptr [esi*4 + 0x6fbe3b74]")
        and d_175da0.get(0x6F175DD8) == ("mov", "dword ptr [esi*4 + 0x6fbe3b74], eax")
        and d_175df0.get(0x6F175DF3) == ("mov", "ecx, dword ptr [esi + 0x6fbe3b74]")
        and d_175df0.get(0x6F175E02) == ("mov", "dword ptr [esi + 0x6fbe3b74], 0")
        and d_175f00.get(0x6F175F00) == ("mov", "eax, dword ptr [ecx*4 + 0x6fbe3b74]"),
        "write=175da0, zero=175df0, read=175da0/175df0/175f00",
    )

    # =========================================================================
    # E. SEH/源串/TD 字节直读＋IGXUTEXTLINE 拆机对与 dd700 分配站断言
    # =========================================================================
    lines.append("")
    lines.append("## E. TD/源串/SEH 与 IGXUTEXTLINE 拆机对断言")

    for va, exp, nm in [
        (0x6FB7DFC8, ".?AUSTRINGVIEWMATRICES@@", "TD_STRINGVIEWMATRICES"),
        (0x6FB7DE50, ".PAUTEXTLINETEXTURE@@", "TD_PAUTEXTLINETEXTURE"),
        (0x6FB7DDC4, ".?AUTEXTLINETEXTURE@@", "TD_TEXTLINETEXTURE"),
        (0x6FB7DE00, ".?AUCGxString@@", "TD_CGxString"),
        (0x6F950B70, "delete", "STR_delete"),
        (0x6F95D6C4, "GxuFontUtil.cpp", "STR_GxuFontUtil"),
    ]:
        got = pe.rstr(va)
        chk(f"E1_{nm}", got == exp, f"0x{va:08x}={got!r}")

    d_ce0d0 = pe.disasm_range(0x6F0CE0D0, 0x6F0CE15A)
    d_ce3f0 = pe.disasm_range(0x6F0CE3F0, 0x6F0CE493)
    chk(
        "E2_ce0d0_IGXUTEXTLINE_dtor",
        ("push", "0x6f8b6b93") in d_ce0d0.values()
        and ("call", "0x6f0d8740") in d_ce0d0.values()
        and ("push", "0x6fb7de50") in d_ce0d0.values()
        and ("ret", "") in d_ce0d0.values(),
        "0x6f0ce0d0 138B dtor-only: seh=6f8b6b93 + d8740 + PAUTEXTLINETEXTURE free + unlink",
    )
    chk(
        "E2_ce3f0_IGXUTEXTLINE_deldtor",
        ("push", "0x6f8b6bf3") in d_ce3f0.values()
        and ("call", "0x6f0d8740") in d_ce3f0.values()
        and ("push", "0x6fb7de50") in d_ce3f0.values()
        and ("push", "0x6f950b70") in d_ce3f0.values()
        and ("ret", "4") in d_ce3f0.values(),
        "0x6f0ce3f0 163B deleting-dtor: seh=6f8b6bf3 + d8740 + PAUTEXTLINETEXTURE + flag&1 delete",
    )

    d_dd700 = pe.disasm_range(0x6F0DD700, 0x6F0DD761)
    chk(
        "E3_dd700_alloc_args",
        ("push", "0xa46") in d_dd700.values()
        and ("push", "0x6f95d6c4") in d_dd700.values()
        and ("push", "0x78") in d_dd700.values()
        and ("call", "0x6f120628") in d_dd700.values()
        and d_dd700.get(0x6F0DD758) == ("jmp", "0x6f0d4750"),
        "0x6f0dd700 97B slow path: Ordinal_401(0x78, GxuFontUtil.cpp, 0xa46, 0) + tail-jmp ctor 6f0d4750",
    )

    lines.append("")
    lines.append(f"TOTAL PASS={passes} FAIL={fails}")
    return "\n".join(lines) + "\n", passes, fails


def main():
    if len(sys.argv) < 2:
        print("Usage: probe_e0223ev94_poolclose.py <Game.dll> [--write|--check]", file=sys.stderr)
        sys.exit(2)
    dll = sys.argv[1]
    mode = sys.argv[2] if len(sys.argv) > 2 else ""
    out, passes, fails = run(dll)
    digest = hashlib.sha256(out.encode("utf-8")).hexdigest()
    print(f"PASS={passes} FAIL={fails} sha256={digest}")
    if fails:
        for ln in out.splitlines():
            if ln.startswith("[FAIL]"):
                print(ln)
        sys.exit(1)
    if mode == "--write":
        with open(SUMMARY, "wb") as f:
            f.write(out.encode("utf-8"))
        print(f"WROTE {SUMMARY} ({len(out.encode('utf-8'))}B, sha256={digest})")
    elif mode == "--check":
        disk = open(SUMMARY, "rb").read()
        disk_sha = hashlib.sha256(disk).hexdigest()
        if disk != out.encode("utf-8"):
            print(f"MISMATCH disk={disk_sha} vs gen={digest}", file=sys.stderr)
            sys.exit(1)
        print(f"CHECK OK sha256={disk_sha}")


if __name__ == "__main__":
    main()
