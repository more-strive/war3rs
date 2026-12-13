#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0223 增补（RENDER-EV-84a）零桥探针：UI 批 flush 链三通道定谳（断言式，双跑同哈希）。

问题（e0223.md 未决⑤a 本体）：UI 批 flush 体 AlphaMode→GL 状态 setter 施加面——
「零体」读法取证核实/推翻。三通道：

  A. UCSimpleBatchedTexture RTTI 正向解码：批数组类名（FUN_6f0c0920 扩容原语
     RTTI 串 s___AUCSimpleBatchedTexture___6fb7d7e8）→ TD 串 → COL → vtable
     槽表（flush/draw 方法候选）。方法=probe_e0223_simpletexture_vtables.py 同源
     （TD 串 VA−8=TD；TD 指针站−0xC=COL，校验 sig==0 ∧ *(COL+0xC)==TD；
     COL 的 .rdata/.data 引用站+4=vtable base）。
  B. CBackdropFrame 双数组 disp32 普查：+0x178（纹理句柄组）/+0x194（逐片第二
     数组＝FUN_6f12a6a0 P8=混合 fmt 源，E-0303 事实⑦）全 .text capstone 线性
     扫描读/写分类——写站=生产方候选全谱（ev32_disp17c_census.py 同法）。
  C. 关键原语 E8 直呼普查：FUN_6f197840（纹理 ctx getter，批记录+0x00 生产端）、
     FUN_6f0c0a90（AlphaMode +0x90 直写 setter，E-0223 事实⑤）、FUN_6f0c0830
     （批记录附加）——caller 全集 E8 rel32 解码（zero_scan_callers.py 同法）。

输入：冻结 Game.dll（sha256 e04d1716…0c3a 基准）。只读不写盘（除 --write 摘要）。
用法：python -I probe_e0223ev34_flushchain.py <Game.dll> [--write|--check]
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SUMMARY = os.path.join(REPO, "evidence", "summaries", "e0223ev34-flushchain.txt")

EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

TD_NAME = b".?AUCSimpleBatchedTexture@@"
NAME_VA_HINT = 0x6FB7D7E8          # FUN_6f0c0920 RTTI 串提示 VA
DISPS = (0x178, 0x194)
E8_TARGETS = {
    0x6F197840: "FUN_6f197840 texctx_getter",
    0x6F0C0A90: "FUN_6f0c0a90 alphamode_setter",
    0x6F0C0830: "FUN_6f0c0830 batch_append",
}
TEXT_RANGE = (0x6F000000, 0x6F930000)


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
    return base, out


def foff2va(sec_meta, p):
    for s in sec_meta:
        if s["raw"] <= p < s["raw"] + s["rsize"]:
            return s["va"] + (p - s["raw"])
    return None


def va2foff(sec_meta, va):
    for s in sec_meta:
        if s["va"] <= va < s["va"] + s["rsize"]:
            return s["raw"] + (va - s["va"])
    return None


def main():
    dll = sys.argv[1]
    data = open(dll, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    assert sha == EXPECT_SHA, "Game.dll digest mismatch: %s" % sha
    _, sec_meta = parse_sections(data)

    lines = []
    lines.append("e0223 RENDER-EV-84a flush-chain zero-bridge probe")
    lines.append("dll_sha256=%s" % sha)
    fails = []

    def check(label, cond, detail=""):
        lines.append("[%s] %s%s" % ("PASS" if cond else "FAIL", label,
                                    (" :: " + detail) if detail else ""))
        if not cond:
            fails.append(label)

    # ---------- A. UCSimpleBatchedTexture RTTI 正向解码 ----------
    hint_foff = va2foff(sec_meta, NAME_VA_HINT)
    name_at_hint = data[hint_foff: hint_foff + 48].split(b"\0")[0] if hint_foff else b""
    lines.append("A0 name_at_hint %s = %r" % (hex(NAME_VA_HINT), name_at_hint))

    td_stations = []
    pos = 0
    while True:
        pos = data.find(TD_NAME, pos)
        if pos < 0:
            break
        td_stations.append(pos)
        pos += 1
    td_name_va = foff2va(sec_meta, td_stations[0]) if td_stations else None
    lines.append("A1 td_name_occurrences=%d td_name_va=%s"
                 % (len(td_stations), hex(td_name_va) if td_name_va else "?"))
    check("A1 td_name_found", len(td_stations) == 1 and td_name_va is not None)

    td_va = td_name_va - 8 if td_name_va else None
    lines.append("A2 td_va=%s" % (hex(td_va) if td_va else "?"))

    col_list = []
    if td_va is not None:
        needle = struct.pack("<I", td_va)
        p2 = 0
        while True:
            p2 = data.find(needle, p2)
            if p2 < 0:
                break
            sta_va = foff2va(sec_meta, p2)
            if sta_va is not None:
                col_va = sta_va - 0xC
                col_foff = va2foff(sec_meta, col_va)
                if col_foff is not None:
                    sig, adj, cdoff, tdptr = struct.unpack_from("<IIiI", data, col_foff)
                    if sig == 0 and tdptr == td_va:
                        col_list.append((sta_va, col_va, adj))
            p2 += 1
    lines.append("A3 cols=%s" % [(hex(s), hex(c), hex(a)) for s, c, a in col_list])
    # 本窗（RENDER-EV-84a）发现：TD 串全镜像唯一、TD 指针站零命中——
    # UCSimpleBatchedTexture 无 RTTI COL＝非多态纯数据容器（批槽 {cap,count,buffer}
    # 由自由函数 FUN_6f0c0110/6f0c0920/6f0c0830/6f0c0150/6f0c0430/6f0c0260 操作，
    # flush 非其 vtable 方法）。负结论钉死为断言（探针首跑 FAIL 即本发现）。
    check("A3 zero_col=plain_data_container", len(col_list) == 0)

    vtables = {}
    for _, col_va, _ in col_list:
        needle = struct.pack("<I", col_va)
        p3 = 0
        while True:
            p3 = data.find(needle, p3)
            if p3 < 0:
                break
            sta_va = foff2va(sec_meta, p3)
            if sta_va is None:
                p3 += 1
                continue
            in_rdata = any(s["name"] in (".rdata", ".data") and
                           s["va"] <= sta_va < s["va"] + s["rsize"]
                           for s in sec_meta)
            if in_rdata:
                vt = sta_va + 4
                vf_off = va2foff(sec_meta, vt)
                if vf_off is not None:
                    slots = []
                    for k in range(64):
                        fp = struct.unpack_from("<I", data, vf_off + 4 * k)[0]
                        if not (TEXT_RANGE[0] <= fp < TEXT_RANGE[1]):
                            break
                        slots.append(fp)
                    vtables[vt] = slots
            p3 += 1
    lines.append("A4 vtables:")
    for vt, slots in sorted(vtables.items()):
        lines.append("  vtable %s nslots=%d" % (hex(vt), len(slots)))
        for i, fp in enumerate(slots):
            lines.append("    [%d] %s" % (i, hex(fp)))
    check("A4 zero_vtable=plain_data_container", len(vtables) == 0)

    # ---------- B. disp32 普查 + C. E8 直呼普查（capstone 单遍） ----------
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    hits = {d: [] for d in DISPS}
    e8_calls = {t: [] for t in E8_TARGETS}
    insn_count = 0
    for s in sec_meta:
        if s["name"] != ".text":
            continue
        code = data[s["raw"]: s["raw"] + s["rsize"]]
        off = 0
        while off < len(code):
            advanced = False
            for insn in md.disasm(code[off:], s["va"] + off):
                advanced = True
                insn_count += 1
                for op in insn.operands:
                    if op.type == capstone.x86.X86_OP_MEM:
                        d = op.mem.disp & 0xFFFFFFFF
                        if d in hits:
                            hits[d].append((insn.address, insn.mnemonic, insn.op_str,
                                            "W" if op.access & capstone.CS_AC_WRITE
                                            else "R"))
                # E8 rel32：当前指令起始字节
                b = code[off: off + 5]
                if len(b) == 5 and b[0] == 0xE8:
                    rel = struct.unpack_from("<i", b, 1)[0]
                    tgt = insn.address + 5 + rel
                    if tgt in e8_calls:
                        e8_calls[tgt].append(insn.address)
                off = insn.address - s["va"] + insn.size
            if not advanced:
                off += 1
    lines.append("B0 insns=%d" % insn_count)
    for idx, d in enumerate(DISPS):
        rows = hits[d]
        wr = [r for r in rows if r[3] == "W"]
        lines.append("B%d disp_0x%x total=%d write=%d read=%d"
                     % (idx + 1, d, len(rows), len(wr), len(rows) - len(wr)))
        for site, mn, ops, acc in rows:
            lines.append("  %s %s %s %s" % (hex(site), acc, mn, ops))
    lines.append("C0 e8_census")
    for tgt, sites in sorted(e8_calls.items()):
        lines.append("  %s %s callers=%d sites=%s"
                     % (hex(tgt), E8_TARGETS[tgt], len(sites),
                        [hex(s) for s in sites]))

    digest = hashlib.sha256(("\n".join(lines) + "\n").encode("utf-8")).hexdigest()
    lines.append("assert_digest_sha256=%s" % digest)
    lines.append("fails=%d" % len(fails))
    text = "\n".join(lines) + "\n"
    if "--write" in sys.argv:
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("written", SUMMARY)
    if "--check" in sys.argv:
        with open(SUMMARY, "r", encoding="utf-8", newline="\n") as f:
            prior = f.read()
        ok = ("assert_digest_sha256=%s" % digest) in prior and prior == text
        print("CHECK-%s" % ("OK" if ok else "FAIL"))
        if not ok:
            sys.exit(1)
    print(text)


if __name__ == "__main__":
    main()
