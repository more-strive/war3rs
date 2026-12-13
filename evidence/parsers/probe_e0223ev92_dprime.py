#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0223 增补（RENDER-EV-92）零桥探针：第 88 轮沿留① (d″) 四体体级收口（断言式，双跑同哈希）。

沿留（e0223.md 第 88 轮增补节「适用范围与沿留移交（第 89 轮起）」①(d″)）：
  FUN_6f0d56c0 成员析构体级＋FUN_6f0ce040/6f0ce350/6f0ce5a0 三槽体级（callers 在库未逐体）。

通道（零桥 capstone＋PE 直读；REA ev46-a..d 四 job 为旁证在库 raw）：
  A. 四体字节锚（函数界＝ev46-b resolve_containing_procedure 确认）：
     FUN_6f0d56c0 [0x6f0d56c0,0x6f0d5798) 0xD8／FUN_6f0ce040 [0x6f0ce040,0x6f0ce0c7) 0x87／
     FUN_6f0ce350 [0x6f0ce350,0x6f0ce3f0) 0xA0／FUN_6f0ce5a0 [0x6f0ce5a0,0x6f0ce74f) 0x1AF。
     逐体站钉（ev46-b procedure_assembly 行旁证，站值以本探针 capstone 直读为准）。
  B. E8/E9 直接站普查（整 .text 字节窗精确目标法＋回扫可起步甄别过滤伪影）：
     6f0d56c0 恰 5 站∈{6f0ce2c0,6f0cfa80,6f0cfaa0,6f0d02b0,6f0d8400}（=ev46-c REA callers 集）；
     6f0ce040 恰 0／6f0ce350 恰 0（双通道负结论，REA callers=[] 为通道一）／
     6f0ce5a0 恰 1 站∈0x6f0cf420。
  C. 数据面 dword 普查（初始化节）＝四体零数据面引用（「三槽」措辞否定定谳＝非 TSHashTable
     两形态任一槽体）；TSHashTable 主表 0x6f95d4e0 九槽直读（ev87 J′ join）；
     FUN_6f0ceb50 慢路 [obj+8] imm==0x6f95d4f4（主表 +0x14 adjusted 形＝ev87 S′ 全局实例同值
     join；adj 视图四槽=基表 slot5..8 直读）；0x6f95d4f4==0x6f0cfa80（基表 slot5）。
  D. 0x6f0cf420 编排体：CALL 0x6f0ce5a0 站与 ECX 载体站；五 drain 臂 tag imm
     {0x6fb7de00,0x6fb7de18,0x6fb7ddc4}；尾段 FUN_6f7c17b0 条件站＋DAT_6fbba214 清零站。
  E. tag/TD 串字节直读：0x6fb7dda0（ev88 join）／0x6fb7de30（ev87 join）／0x6f950b70
     （MENU-EV37 E17-⑤ join）／0x6fb7de00／0x6fb7de18／0x6fb7ddc4（ev46-d 伪码 s_ 名 join）。
  F. 三体 SEH handler imm {040→0x6f8b6b63, 350→0x6f8b6bc3, 5a0→0x6f8b6c69}。

输入：冻结 Game.dll（sha256 e04d1716…0c3a 基准）。只读不写盘（除 --write 摘要）。
用法：python -I probe_e0223ev92_dprime.py <Game.dll> [--write|--check]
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "e0223ev92-dprime.txt")

EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

BODIES = {
    0x6F0D56C0: (0x6F0D5798, "FUN_6f0d56c0"),
    0x6F0CE040: (0x6F0CE0C7, "FUN_6f0ce040"),
    0x6F0CE350: (0x6F0CE3F0, "FUN_6f0ce350"),
    0x6F0CE5A0: (0x6F0CE74F, "FUN_6f0ce5a0"),
}

# 站钉：站址 → 可接受 capstone 渲染集（norm 后比对）
D56C0_PINS = {
    0x6F0D56C2: ["mov edi, ecx"],
    0x6F0D56C4: ["mov esi, dword ptr [edi + 0x24]"],
    0x6F0D56D2: ["call 0x6f0d75e0"],
    0x6F0D56EF: ["call 0x6f0d06b0"],
    0x6F0D56F7: ["call 0x6f0d06b0"],
    0x6F0D5721: ["mov dword ptr [edi + 0x20], 0", "mov dword ptr [edi + 0x20], 0x0"],
    0x6F0D5728: ["mov dword ptr [edi + 0x24], 0", "mov dword ptr [edi + 0x24], 0x0"],
    0x6F0D5754: ["mov dword ptr [edi + 0xc], 0", "mov dword ptr [edi + 0xc], 0x0"],
    0x6F0D575B: ["mov dword ptr [edi + 0x10], 0", "mov dword ptr [edi + 0x10], 0x0"],
    0x6F0D5787: ["mov dword ptr [edi + 4], 0", "mov dword ptr [edi + 4], 0x0"],
    0x6F0D578E: ["mov dword ptr [edi + 8], 0", "mov dword ptr [edi + 8], 0x0"],
    0x6F0D5797: ["ret"],
}
D56C0_NOT_COUNT = 3  # NOT ECX（back-anchor 甄别臂）恰 3

CE040_PINS = {
    0x6F0CE045: ["push 0x6f8b6b63"],
    0x6F0CE054: ["mov eax, dword ptr [0x6fb6a774]"],
    0x6F0CE059: ["xor eax, ebp"],
    0x6F0CE06A: ["push 0", "push 0x0"],
    0x6F0CE076: ["call 0x6f0cf9f0"],
    0x6F0CE082: ["call 0x6f0cdcd0"],
    0x6F0CE0C6: ["ret"],
}
CE040_LEA_THIS8 = 2  # lea ecx, [edi + 8] 恰 2 站（cf9f0/cdcd0 this 载体）

CE350_PINS = {
    0x6F0CE355: ["push 0x6f8b6bc3"],
    0x6F0CE364: ["mov eax, dword ptr [0x6fb6a774]"],
    0x6F0CE369: ["xor eax, ebp"],
    0x6F0CE37C: ["lea ecx, [edi + 8]"],
    0x6F0CE37A: ["push 0", "push 0x0"],
    0x6F0CE386: ["call 0x6f0cf9f0"],
    0x6F0CE392: ["call 0x6f0cdcd0"],
    0x6F0CE3C6: ["test byte ptr [ebp + 8], 1"],
    0x6F0CE3CC: ["push 0", "push 0x0"],
    0x6F0CE3CE: ["push 0xffffffff", "push -1", "push -0x1"],
    0x6F0CE3D0: ["push 0x6f950b70"],
    0x6F0CE3D6: ["call 0x6f1205ce"],
    0x6F0CE3DB: ["mov eax, edi"],
    0x6F0CE3ED: ["ret 4", "ret 0x4"],
}

CE5A0_PINS = {
    0x6F0CE5D0: ["mov esi, dword ptr [eax + 8]"],
    0x6F0CE5D8: ["jle 0x6f0ce73d"],
    0x6F0CE5E1: ["add esi, 8"],
    0x6F0CE5EB: ["mov dword ptr [esi + 0x10], 0", "mov dword ptr [esi + 0x10], 0x0"],
    0x6F0CE650: ["call dword ptr [eax]"],
    0x6F0CE660: ["mov dword ptr [esi], 0x6f95d4e0"],
    0x6F0CE666: ["push 1", "push 0x1"],
    0x6F0CE66E: ["call 0x6f0cf9f0"],
    0x6F0CE676: ["call 0x6f0cdbb0"],
    0x6F0CE6DF: ["mov dword ptr [esi + 8], 0", "mov dword ptr [esi + 8], 0x0"],
    0x6F0CE6E6: ["mov dword ptr [esi + 0xc], 0", "mov dword ptr [esi + 0xc], 0x0"],
    0x6F0CE726: ["push 0", "push 0x0"],
    0x6F0CE728: ["push 0xfffffffe", "push -2", "push -0x2"],
    0x6F0CE72A: ["push 0x6fb7de30"],
    0x6F0CE730: ["call 0x6f1205ce"],
    0x6F0CE738: ["jmp 0x6f0ce5d0"],
    0x6F0CE74E: ["ret"],
}
CE5A0_EDX_ZEROS = 2   # mov dword ptr [edx], 0 / [edx+4], 0 各恰 2（块表条目 sweep＋块自身头 sweep）

# B 通道期望＝E8/E9 调用站集（capstone 直读定谳；站→容器映射＝ev46-c REA callers 1:1）
CALLER_SITES = {
    0x6F0D56C0: {
        "sites": {0x6F0CE2C6, 0x6F0CFA86, 0x6F0CFAA6, 0x6F0D02B9, 0x6F0D8421},
        "map": {0x6F0CE2C6: 0x6F0CE2C0, 0x6F0CFA86: 0x6F0CFA80,
                0x6F0CFAA6: 0x6F0CFAA0, 0x6F0D02B9: 0x6F0D02B0,
                0x6F0D8421: 0x6F0D8400},
    },
    0x6F0CE040: {"sites": set(), "map": {}},
    0x6F0CE350: {"sites": set(), "map": {}},
    0x6F0CE5A0: {"sites": {0x6F0CF477}, "map": {0x6F0CF477: 0x6F0CF420}},
}

TSHT_VT = 0x6F95D4E0
TSHT_SLOTS_EXPECT = {
    0: 0x6F0CFAA0, 1: 0x6F0CFBA0, 2: 0x6F0CE290, 3: 0x6F0CE970,
    5: 0x6F0CFA80, 6: 0x6F0CFAC0, 7: 0x6F0CE1D0, 8: 0x6F0CE970,
}
TSHT_ADJ = 0x6F95D4F4
TSHT_ADJ_EXPECT = 0x6F0CFA80

CEB50_ENTRY = 0x6F0CEB50
CEB50_WINDOW = 0x140
CHAIN_HEAD = 0x6FB66568
CHAIN_ZERO_SITE = 0x6F9442C6  # ∈ FUN_6f9441e0（ev86 全局池冲洗回调 join）

CF420_DRAIN_TAGS = (0x6FB7DE00, 0x6FB7DE18, 0x6FB7DDC4)
CF420_TAIL_FN = 0x6F7C17B0
CF420_TAIL_DAT = 0x6FBBA214

TAG_STRINGS = {
    0x6FB7DDA0: ".?AUBATCHEDRENDERFONTDESC@@",
    0x6FB7DE30: ".?AUCGxStringBatch@@",
    0x6F950B70: "delete",      # TD 形基址串（e0341 E17-⑤：名域 @+0x8）
    0x6F950B78: "%s_V%d",      # TD 形名域实读（e0341 E17-⑤ join）
    0x6FB7DE00: ".?AUCGxString@@",
    0x6FB7DE18: ".?AUCGxFont@@",
    0x6FB7DDC4: ".?AUTEXTLINETEXTURE@@",
}

SEH_EXPECT = {
    0x6F0CE040: 0x6F8B6B63,
    0x6F0CE350: 0x6F8B6BC3,
    0x6F0CE5A0: 0x6F8B6C69,
}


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

    def read_cstr(va, maxlen=96):
        fo = va2foff(va)
        if fo is None:
            return None
        raw = data[fo: fo + maxlen]
        nul = raw.find(b"\0")
        return raw[:nul].decode("ascii", "replace") if nul >= 0 else None

    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def decode_range(start, end):
        out = {}
        off = start - base_va
        blob = code[off: end - base_va]
        for insn in md.disasm(blob, start):
            out[insn.address] = (insn.mnemonic + " " + insn.op_str).strip()
        return out

    def insn_start_ok(site, back=20):
        """回扫甄别：从 site-k 线性解码（k=1..back），存在任一遍把 site 落成指令起点
        ＝site 可为真实指令边界（伪影过滤；零桥探针先例 recipe）。"""
        for k in range(1, back + 1):
            s = site - k
            fo = s - base_va
            if fo < 0:
                continue
            for insn in md.disasm(code[fo: fo + k + 16], s):
                if insn.address == site:
                    return True
                if insn.address > site:
                    break
        return False

    def call_census(target):
        """整 .text E8/E9 字节窗精确目标普查＋回扫甄别过滤。"""
        hits = []
        n = len(code)
        for i in range(n - 5):
            b = code[i]
            if b not in (0xE8, 0xE9):
                continue
            rel = struct.unpack_from("<i", code, i + 1)[0]
            site = base_va + i
            if site + 5 + rel == target and insn_start_ok(site):
                hits.append(site)
        return hits

    def dword_census(target):
        hits = []
        needle = struct.pack("<I", target)
        for s in sec_meta:
            if s["name"] in (".text", ".bss", ".idata"):
                continue
            blob = data[s["raw"]: s["raw"] + s["rsize"]]
            j = blob.find(needle)
            while j >= 0:
                hits.append(s["va"] + j)
                j = blob.find(needle, j + 1)
        return hits

    # ---- A 通道：四体字节锚 ----
    lines.append("A body_pins")
    decoded = {}
    for entry, (end, name) in sorted(BODIES.items()):
        decoded[entry] = decode_range(entry, end)
        check("A_%s_decode" % name, len(decoded[entry]) > 0,
              "size=0x%x insns=%d" % (end - entry, len(decoded[entry])))

    def pins(body_entry, table, tag):
        for va, wants in sorted(table.items()):
            got = decoded[body_entry].get(va, "?")
            ok = any(norm(got) == norm(w) for w in wants)
            check("%s_%s" % (tag, hex(va)), ok,
                  "got=%r want=%r" % (got, wants))

    pins(0x6F0D56C0, D56C0_PINS, "A_d56c0")
    not_cnt = sum(1 for t in decoded[0x6F0D56C0].values() if t == "not ecx")
    check("A_d56c0_not_idiom", not_cnt == D56C0_NOT_COUNT, "got=%d" % not_cnt)

    pins(0x6F0CE040, CE040_PINS, "A_ce040")
    lea8 = sum(1 for t in decoded[0x6F0CE040].values() if t == "lea ecx, [edi + 8]")
    check("A_ce040_lea_this8", lea8 == CE040_LEA_THIS8, "got=%d" % lea8)

    pins(0x6F0CE350, CE350_PINS, "A_ce350")
    pins(0x6F0CE5A0, CE5A0_PINS, "A_ce5a0")
    zd = sum(1 for t in decoded[0x6F0CE5A0].values()
             if t in ("mov dword ptr [edx], 0", "mov dword ptr [edx], 0x0"))
    zd4 = sum(1 for t in decoded[0x6F0CE5A0].values()
              if t in ("mov dword ptr [edx + 4], 0", "mov dword ptr [edx + 4], 0x0"))
    check("A_ce5a0_edx_zeros", zd == CE5A0_EDX_ZEROS and zd4 == CE5A0_EDX_ZEROS,
          "zero[edx]=%d zero[edx+4]=%d" % (zd, zd4))

    # ---- B 通道：E8/E9 直接站普查 ----
    lines.append("B caller_census")
    for target, spec in sorted(CALLER_SITES.items()):
        hits = call_census(target)
        got = set(hits)
        check("B_census_%s" % BODIES[target][1], got == spec["sites"],
              "got=%s want=%s" % (sorted(hex(x) for x in got),
                                  sorted(hex(x) for x in spec["sites"])))
        for site in sorted(spec["map"]):
            lines.append("    site %s -> container %s (ev46-c REA callers join)"
                         % (hex(site), hex(spec["map"][site])))

    # ---- C 通道：数据面 + vtable 槽位 ----
    lines.append("C_datavtable")
    for entry, (end, name) in sorted(BODIES.items()):
        refs = dword_census(entry)
        lines.append("    %-14s data_refs=%s" % (name, [hex(x) for x in refs]))

    for idx, want in sorted(TSHT_SLOTS_EXPECT.items()):
        got = r32(TSHT_VT + 4 * idx)
        check("C_tsht_slot%d" % idx, got == want,
              "got=%s want=%s" % (hex(got) if got is not None else None, hex(want)))
    got_adj = r32(TSHT_ADJ)
    check("C_tsht_adj14", got_adj == TSHT_ADJ_EXPECT,
          "got=%s want=%s" % (hex(got_adj) if got_adj else None, hex(TSHT_ADJ_EXPECT)))

    ceb = decode_range(CEB50_ENTRY, CEB50_ENTRY + CEB50_WINDOW)
    vft_imm = None
    vft_site = None
    for a in sorted(ceb):
        m = re.match(r"^mov dword ptr \[e[a-z]{2} \+ 8\], (0x[0-9a-f]+)$", ceb[a])
        if m:
            vft_imm = int(m.group(1), 16)
            vft_site = a
            break
    check("C_ceb50_vft_imm", vft_imm == TSHT_ADJ,
          "site=%s imm=%s want=%s（TSHT 主表 +0x14 adjusted 形＝ev87 S′ 同值）" % (
              hex(vft_site) if vft_site else None,
              hex(vft_imm) if vft_imm else None, hex(TSHT_ADJ)))
    if vft_imm is not None:
        # adjusted 视图四槽（=基表 slot5..8；构造期形态）
        adj_expect = {0: TSHT_SLOTS_EXPECT[5], 1: TSHT_SLOTS_EXPECT[6],
                      2: TSHT_SLOTS_EXPECT[7], 3: TSHT_SLOTS_EXPECT[8]}
        for k, want in sorted(adj_expect.items()):
            got = r32(vft_imm + 4 * k)
            check("C_adj_slot%d" % k, got == want,
                  "got=%s want=%s（=基表 slot%d）" % (
                      hex(got) if got is not None else None, hex(want), k + 5))
        # adj 视图外首 dword＝串块（表尾异质直读登记）
        tail = r32(vft_imm + 0x10)
        lines.append("    adj_view_tail dword=%s（基表尾后异质数据带）" % (
            hex(tail) if tail is not None else None))

    # 四体零数据面引用＝「三槽」措辞否定定谳（非 TSHashTable 两形态任一槽体）
    for entry, (end, name) in sorted(BODIES.items()):
        refs = dword_census(entry)
        check("C_%s_no_dataface" % name, len(refs) == 0,
              "data_refs=%s" % [hex(x) for x in refs])

    # ---- D 通道：0x6f0cf420 编排体 ----
    lines.append("D_cf420_orchestrator")
    cf = decode_range(0x6F0CF420, 0x6F0CF420 + 0x140)
    call5a0 = [a for a, t in cf.items() if t == "call 0x6f0ce5a0"]
    check("D_cf420_call5a0", len(call5a0) == 1,
          "sites=%s" % [hex(x) for x in call5a0])
    if call5a0:
        site = call5a0[0]
        ecx_carrier = None
        for k in range(1, 14):
            t = cf.get(site - k, "")
            if t.startswith("mov ecx,"):
                ecx_carrier = (site - k, t)
                break
        check("D_cf420_ecx_carrier", ecx_carrier is not None,
              "%s %s" % (hex(ecx_carrier[0]), ecx_carrier[1]) if ecx_carrier else "none")
        if ecx_carrier:
            lines.append("    call5a0@%s ecx_carrier=%s %s" % (
                hex(site), hex(ecx_carrier[0]), ecx_carrier[1]))
    for tag in CF420_DRAIN_TAGS:
        n = sum(1 for t in cf.values() if t == "push 0x%x" % tag)
        check("D_cf420_tag_%s" % hex(tag), n >= 1, "push sites=%d" % n)
    tail_call = [a for a, t in cf.items() if t == "call 0x6f7c17b0"]
    check("D_cf420_tail_call", len(tail_call) == 1,
          "sites=%s" % [hex(x) for x in tail_call])
    tail_zero = [a for a, t in cf.items()
                 if t in ("mov dword ptr [0x6fbba214], 0",
                          "mov dword ptr [0x6fbba214], 0x0")]
    check("D_cf420_tail_dat", len(tail_zero) == 1,
          "zero stations=%s" % [hex(x) for x in tail_zero])

    # ---- D2 通道：池链头 [0x6fb66568] 清零站普查 ----
    lines.append("D2_chain_head_zero")
    pat = b"\xc7\x05" + struct.pack("<I", CHAIN_HEAD)
    hits = []
    i = code.find(pat)
    while i >= 0:
        imm = struct.unpack_from("<I", code, i + 6)[0]
        hits.append((base_va + i, imm))
        i = code.find(pat, i + 1)
    pat2 = b"\x89\x05" + struct.pack("<I", CHAIN_HEAD)
    hits2 = []
    i = code.find(pat2)
    while i >= 0:
        hits2.append(base_va + i)
        i = code.find(pat2, i + 1)
    lines.append("    c705 stations=%s  reg-form stations=%s" % (
        [(hex(s), hex(m)) for s, m in hits], [hex(s) for s in hits2]))
    check("D2_zero_station", hits == [(CHAIN_ZERO_SITE, 0)],
          "got=%s want=[(0x6f9442c6, 0x0)]" % [(hex(s), hex(m)) for s, m in hits])
    check("D2_no_reg_form", len(hits2) == 0,
          "got=%s" % [hex(s) for s in hits2])

    # ---- E 通道：tag/TD 串字节直读 ----
    lines.append("E_tag_strings")
    for va, want in sorted(TAG_STRINGS.items()):
        got = read_cstr(va)
        check("E_str_%s" % hex(va), got == want, "got=%r want=%r" % (got, want))

    # ---- F 通道：三体 SEH handler imm ----
    lines.append("F_seh_handlers")
    for entry, want in sorted(SEH_EXPECT.items()):
        got = None
        for a in sorted(decoded[entry]):
            m = re.match(r"^push (0x[0-9a-f]+)$", decoded[entry][a])
            if m and int(m.group(1), 16) > 0x6F000000:
                got = int(m.group(1), 16)
                break
        check("F_seh_%s" % BODIES[entry][1], got == want,
              "got=%s want=%s" % (hex(got) if got else None, hex(want)))

    # ---- 汇总 ----
    lines.append("")
    npass = len([l for l in lines if l.startswith("[PASS]")])
    nfail = len([l for l in lines if l.startswith("[FAIL]")])
    lines.append("PASS %d / FAIL %d / TOTAL %d" % (npass, nfail, npass + nfail))
    summary = "\n".join(lines) + "\n"

    digest = hashlib.sha256(summary.encode("utf-8")).hexdigest()
    if "--write" in sys.argv:
        os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(summary)
        print("WROTE %s sha256=%s" % (SUMMARY, digest))
    elif "--check" in sys.argv:
        with open(SUMMARY, encoding="utf-8", newline="") as fh:
            old = fh.read()
        same = old == summary
        print("CHECK %s sha256=%s" % ("SAME" if same else "DIFF", digest))
        if not same:
            fails.append("summary-differs")
    else:
        print(summary)
    print("fails=%d" % len(fails))
    for f in fails:
        print("  FAIL:", f)
    if fails:
        sys.exit(1)


if __name__ == "__main__":
    main()
