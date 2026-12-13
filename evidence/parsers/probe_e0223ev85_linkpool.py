#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0223 增补（RENDER-EV-85）零桥探针：沿留 (a)-(e) 五件静态通道定谳（断言式，双跑同哈希）。

沿留（e0223.md 第 84 轮增补节「适用范围与沿留移交」(a)-(e)）：
  D. E8 直呼全谱普查——13 目标（(a) 重建臂链 + (c) 三 setter + (d) 池回收/teardown
     + (e) texctx getter + 背景安装 FUN_6f0a6d00/6f0a2300），站容器按 REA ev35-d
     CALLER_RANGES 区间归属，与 REA procedure_callers 容器集逐一对合（负/正结论
     双通道纪律：REA 列表每容器必须有 E8 站落入其区间）。
  E. CSimpleTop 链域写方甄别——disp=0x194（+0x194 起 10 链头）写站全集，
     按函数指纹窗口（同函数 disp 共现 {0x204 脏旗, 0x2CC 批槽, 0x844/0x848/0x84C
     收集批}≥2）分出 CSimpleTop 域写站（(b) 链写方候选全谱）。
  F. 池头 0x6fb66564 访问站谱（FUN_6f0ceda0 全局空闲链使用面，(d) 佐证）。
  H. tex+0x8C 宿主写站甄别——disp=0x8C 写站且同函数指纹含 tex 特征域
     {0x54, 0x70, 0x90, 0x94, 0xC4}≥2（(e) 宿主身份候选容器谱）。
  I. vtable 全表 dump：I1=CSimpleTop 主表 0x6f95c768（(b) 注册槽定位）；
     I2=CSimpleTexture 主表 0x6f95cdc4 14 槽对合 E-0223 事实①（11/12/13 钉）。

函数边界＝prologue 反扫近似（55 8B EC 前邻 C3/CC/90/C2 尾），近似容器标 approx；
精确容器归 REA resolve 二段（摘要落站址，登记时引用）。

输入：冻结 Game.dll（sha256 e04d1716…0c3a 基准）。只读不写盘（除 --write 摘要）。
用法：python -I probe_e0223ev85_linkpool.py <Game.dll> [--write|--check]
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SUMMARY = os.path.join(REPO, "evidence", "summaries", "e0223ev85-linkpool.txt")

EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
TEXT_RANGE = (0x6F000000, 0x6F930000)

# REA ev35-a/e/f/g procedure_callers 容器集（登记态 2026-12-13）
REA_CALLERS = {
    0x6F0A6850: [0x6F0A69B0],
    0x6F0A69B0: [0x6F0A6D00],
    0x6F0A6A60: [0x6F0A69B0],
    0x6F0A6200: [0x6F0A62A0, 0x6F3B96E0],
    0x6F0A6320: [0x6F287F20, 0x6F290C90, 0x6F292420, 0x6F292970, 0x6F294C90,
                 0x6F29C260, 0x6F2A13E0, 0x6F3B2950, 0x6F3B2BC0],
    0x6F0A6380: [0x6F0A6490],
    0x6F0CEDA0: [0x6F0C0150, 0x6F8766F0],
    0x6F0CF2D0: [0x6F0C0260, 0x6F877740],
    0x6F0CF9F0: [0x6F0CDCD0, 0x6F0CE040, 0x6F0CE350, 0x6F0CE5A0, 0x6F0CE970,
                 0x6F0CEDA0, 0x6F9441E0],
    0x6F0DF3F0: [0x6F0CF2D0],
    0x6F197840: [0x6F0A65E0, 0x6F0C0830, 0x6F1263C0, 0x6F12EDE0, 0x6F1328C0,
                 0x6F133A20, 0x6F133F00, 0x6F135BF0, 0x6F13CA00, 0x6F13CC20,
                 0x6F13E0F0, 0x6F197A00, 0x6F19F080, 0x6F391840, 0x6F704950,
                 0x6F744680, 0x6F76C4A0, 0x6F87B310],
    0x6F0A6D00: [],   # REA callers 空＝vtable 派发候选（D8 甄别）
    0x6F0A2300: [0x6F0A3680, 0x6F0A44A0, 0x6F0A6D00, 0x6F0A83C0, 0x6F0A9D70,
                 0x6F0CA3C0, 0x6F297F20, 0x6F297F70, 0x6F298040, 0x6F2D7F20,
                 0x6F2D82E0, 0x6F2D8330, 0x6F2D8500, 0x6F368480, 0x6F3A45A0,
                 0x6F3C42F0],
}
E8_TARGETS = {
    0x6F0A6850: "quad_direct_emit",
    0x6F0A69B0: "bg_rebuild_arm",
    0x6F0A6A60: "bg_mode_selector",
    0x6F0A6D00: "bg_install_refresh",
    0x6F0A2300: "bg_assemble_core",
    0x6F0A6200: "setter_flat5",
    0x6F0A6320: "setter_solid2",
    0x6F0A6380: "setter_nine",
    0x6F0CEDA0: "pool_block_recycle",
    0x6F0CF2D0: "slot_teardown",
    0x6F0CF9F0: "pool_walk_clear",
    0x6F0DF3F0: "teardown_impl",
    0x6F197840: "texctx_getter",
    0x6F0B7600: "sfnode_alloc_zero",
    0x6F0B7890: "sfnode_alloc_assoc",
    0x6F0B7770: "list_link_primitive",
}
# REA ev35-d body ranges（54 区间，ev_ 批 out-20261213052931）
CALLER_RANGES = [
    (0x6f0a2300, 0x6f0a2300, 0x6f0a23b8),
    (0x6f0a3680, 0x6f0a3680, 0x6f0a3741),
    (0x6f0a44a0, 0x6f0a44a0, 0x6f0a459c),
    (0x6f0a4cd0, 0x6f0a4cd0, 0x6f0a61f8),
    (0x6f0a6200, 0x6f0a6200, 0x6f0a6296),
    (0x6f0a62a0, 0x6f0a62a0, 0x6f0a631b),
    (0x6f0a6320, 0x6f0a6320, 0x6f0a6375),
    (0x6f0a6380, 0x6f0a6380, 0x6f0a6489),
    (0x6f0a6490, 0x6f0a6490, 0x6f0a65d2),
    (0x6f0a65e0, 0x6f0a65e0, 0x6f0a6648),
    (0x6f0a6850, 0x6f0a6850, 0x6f0a69a1),
    (0x6f0a69b0, 0x6f0a69b0, 0x6f0a6a00),
    (0x6f0a6a60, 0x6f0a6a60, 0x6f0a6c62),
    (0x6f0a6d00, 0x6f0a6d00, 0x6f0a6dc8),
    (0x6f0a83c0, 0x6f0a83c0, 0x6f0a8442),
    (0x6f0a9d70, 0x6f0a9d70, 0x6f0a9e42),
    (0x6f0c0150, 0x6f0c0150, 0x6f0c0175),
    (0x6f0c0260, 0x6f0c0260, 0x6f0c042d),
    (0x6f0c0830, 0x6f0c0830, 0x6f0c0915),
    (0x6f0ca3c0, 0x6f0ca3c0, 0x6f0ca42b),
    (0x6f0cdcd0, 0x6f0cdcd0, 0x6f0cdd5f),
    (0x6f0ce040, 0x6f0ce040, 0x6f0ce0c6),
    (0x6f0ce350, 0x6f0ce350, 0x6f0ce3ef),
    (0x6f0ce5a0, 0x6f0ce5a0, 0x6f0ce639),
    (0x6f0ce970, 0x6f0ce970, 0x6f0ce9a6),
    (0x6f0ceda0, 0x6f0ceda0, 0x6f0cee01),
    (0x6f0cf2d0, 0x6f0cf2d0, 0x6f0cf2e1),
    (0x6f0cf9f0, 0x6f0cf9f0, 0x6f0cfa7e),
    (0x6f0df3f0, 0x6f0df3f0, 0x6f0df4b4),
    (0x6f1263c0, 0x6f1263c0, 0x6f1264db),
    (0x6f12ede0, 0x6f12ede0, 0x6f12ee81),
    (0x6f1328c0, 0x6f1328c0, 0x6f1329a7),
    (0x6f133a20, 0x6f133a20, 0x6f133b0a),
    (0x6f133f00, 0x6f133f00, 0x6f134275),
    (0x6f135bf0, 0x6f135bf0, 0x6f135ca5),
    (0x6f13ca00, 0x6f13ca00, 0x6f13cc03),
    (0x6f13cc20, 0x6f13cc20, 0x6f13cdd9),
    (0x6f13e0f0, 0x6f13e0f0, 0x6f13e772),
    (0x6f197840, 0x6f197840, 0x6f197843),
    (0x6f197a00, 0x6f197a00, 0x6f197a51),
    (0x6f19f080, 0x6f19f080, 0x6f19f0b5),
    (0x6f287f20, 0x6f287f20, 0x6f28811b),
    (0x6f290c90, 0x6f290c90, 0x6f290fa8),
    (0x6f292420, 0x6f292420, 0x6f29296c),
    (0x6f292970, 0x6f292970, 0x6f292ec0),
    (0x6f294c90, 0x6f294c90, 0x6f294e70),
    (0x6f297f20, 0x6f297f20, 0x6f297f62),
    (0x6f297f70, 0x6f297f70, 0x6f297fc0),
    (0x6f298040, 0x6f298040, 0x6f2981ff),
    (0x6f29c260, 0x6f29c260, 0x6f29c291),
    (0x6f2a13e0, 0x6f2a13e0, 0x6f2a14f7),
    (0x6f2d7f20, 0x6f2d7f20, 0x6f2d80d4),
    (0x6f2d82e0, 0x6f2d82e0, 0x6f2d8327),
    (0x6f2d8330, 0x6f2d8330, 0x6f2d838f),
    (0x6f2d8500, 0x6f2d8500, 0x6f2d8562),
    (0x6f368480, 0x6f368480, 0x6f368965),
    (0x6f391840, 0x6f391840, 0x6f39191a),
    (0x6f3a45a0, 0x6f3a45a0, 0x6f3a4832),
    (0x6f3b2950, 0x6f3b2950, 0x6f3b2bb6),
    (0x6f3b2bc0, 0x6f3b2bc0, 0x6f3b2c8e),
    (0x6f3b96e0, 0x6f3b96e0, 0x6f3b9964),
    (0x6f3c42f0, 0x6f3c42f0, 0x6f3c4323),
    (0x6f704950, 0x6f704950, 0x6f70496b),
    (0x6f744680, 0x6f744680, 0x6f744c51),
    (0x6f76c4a0, 0x6f76c4a0, 0x6f76c622),
    (0x6f8766f0, 0x6f8766f0, 0x6f87676c),
    (0x6f877740, 0x6f877740, 0x6f877908),
    (0x6f87b310, 0x6f87b310, 0x6f87b38e),
    (0x6f9441e0, 0x6f9441e0, 0x6f944277),
]
CHAIN_DISPS = (0x194,)
MGR_FINGERPRINT = (0x204, 0x2CC, 0x844, 0x848, 0x84C)
TEX_DISPS = (0x8C,)
TEX_FINGERPRINT = (0x54, 0x70, 0x90, 0x94, 0xC4)
CTOR_IMM = 0x6F95C768   # CSimpleTop vtable imm32 写站普查（ctor 定格）
POOL_HEAD_VA = 0x6FB66564
PROLOGUE_TAILS = (0xC3, 0xCC, 0x90)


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


def foff2va(sec_meta, p):
    for s in sec_meta:
        if s["raw"] <= p < s["raw"] + s["rsize"]:
            return s["va"] + (p - s["raw"])
    return None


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

    # prologue 反扫近似容器入口
    text = None
    for s in sec_meta:
        if s["name"] == ".text":
            text = s
    code = data[text["raw"]: text["raw"] + text["rsize"]]
    base_va = text["va"]

    def func_start(va):
        p = va - base_va
        lo = max(0, p - 0x4000)
        q = p
        while q > lo:
            q -= 1
            if (code[q] == 0x55 and code[q + 1] == 0x8B and code[q + 2] == 0xEC
                    and code[q - 1] in PROLOGUE_TAILS):
                return base_va + q
        return None

    # 单遍扫描：E8 普查 + disp 站收集
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    watch = set(E8_TARGETS) | {POOL_HEAD_VA}
    all_disps = (set(CHAIN_DISPS) | set(MGR_FINGERPRINT) | set(TEX_DISPS)
                | set(TEX_FINGERPRINT) | {POOL_HEAD_VA})
    e8_sites = {t: [] for t in watch}
    imm_sites = []
    disp_sites = {d: [] for d in all_disps}
    insn_count = 0
    off = 0
    while off < len(code):
        advanced = False
        for insn in md.disasm(code[off:], base_va + off):
            advanced = True
            insn_count += 1
            b = code[off: off + 5]
            if len(b) == 5 and b[0] in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", b, 1)[0]
                tgt = insn.address + 5 + rel
                if tgt in e8_sites:
                    e8_sites[tgt].append((insn.address, b[0]))
            for op in insn.operands:
                if op.type == capstone.x86.X86_OP_IMM and op.imm & 0xFFFFFFFF == CTOR_IMM:
                    imm_sites.append(insn.address)
                if op.type == capstone.x86.X86_OP_MEM:
                    d = op.mem.disp & 0xFFFFFFFF
                    if d in disp_sites:
                        disp_sites[d].append(
                            (insn.address,
                             "W" if op.access & capstone.CS_AC_WRITE else "R"))
            off = insn.address - base_va + insn.size
        if not advanced:
            off += 1
    lines.append("D0 insns=%d" % insn_count)

    # 容器归属（REA 区间表优先，回退 prologue 近似）
    ranges = sorted(CALLER_RANGES)

    def container(va):
        for ent, s0, e0 in ranges:
            if s0 <= va <= e0:
                return ("rea", ent)
        fs = func_start(va)
        if fs is not None:
            return ("approx", fs)
        return ("none", None)

    lines.append("D1 e8_census")
    containers_by_target = {}
    for tgt in sorted(E8_TARGETS):
        sites = sorted(s for s, _op in e8_sites[tgt])
        ops = {s: op for s, op in e8_sites[tgt]}
        cons = {}
        for st in sites:
            kind, c = container(st)
            cons.setdefault((kind, c), []).append((st, ops[st]))
        containers_by_target[tgt] = cons
        lines.append("  %s %s sites=%d" % (hex(tgt), E8_TARGETS[tgt], len(sites)))
        for (kind, c), sts in sorted(cons.items(), key=lambda kv: (kv[0][0], kv[0][1] or 0)):
            tag = ("rea:" + hex(c)) if kind == "rea" else (
                "approx:" + hex(c) if kind == "approx" else "unresolved")
            lines.append("    [%s] %s" % (tag, " ".join(
                "%s:%s" % (hex(s), "E8" if op == 0xE8 else "E9") for s, op in sts)))

    # D 断言：REA 容器集 ⊆ E8 容器集（双通道互证正结论）
    for tgt, rea_list in sorted(REA_CALLERS.items()):
        e8_cons = {c for (kind, c) in containers_by_target[tgt] if c is not None}
        missing = [c for c in rea_list if c not in e8_cons]
        check("D_%s_rea_subset" % hex(tgt), len(missing) == 0,
              "missing=%s" % [hex(c) for c in missing])

    # D1：(a) 定谳复核——FUN_6f0a6850 唯一站 0x6f0a69f0 ∈ FUN_6f0a69b0
    sites6850 = [s for s, _op in e8_sites[0x6F0A6850]]
    check("D1_quad_emit_unique_site", sites6850 == [0x6F0A69F0],
          "sites=%s" % [hex(s) for s in sites6850])

    # D8：FUN_6f0a6d00 REA callers 空 vs E8 实站（假阴性甄别）
    d00_sites = [s for s, _op in e8_sites[0x6F0A6D00]]
    lines.append("D8 bg_install_refresh e8_sites=%d %s"
                 % (len(d00_sites), [hex(s) for s in sorted(d00_sites)]))

    # E 通道：disp=0x194 写站 + CSimpleTop 指纹共现（按近似函数入口分组聚合）
    lines.append("E1 chain_writer_census")
    grouped = {}
    for d in MGR_FINGERPRINT:
        for st, _acc in disp_sites[d]:
            fs = func_start(st)
            if fs is None:
                continue
            grouped.setdefault(fs, set()).add(d)
    mgr_writers2 = []
    for st, acc in disp_sites[0x194]:
        if acc != "W":
            continue
        fs = func_start(st)
        fps = grouped.get(fs, set()) if fs is not None else set()
        tag = "approx:%s" % hex(fs) if fs is not None else "no_prologue"
        mgr_writers2.append((st, fs, fps, tag))
        if len(fps) >= 2:
            mgr_writers2[-1] = (st, fs, fps, "MGR!")
    lines.append("E2 disp_0x194 writers=%d" % len(mgr_writers2))
    for st, fs, fps, tag in sorted(mgr_writers2):
        lines.append("  W %s func=%s fp=%s %s"
                     % (hex(st), hex(fs) if fs else "?",
                        ",".join(hex(f) for f in sorted(fps)), tag))
    mgr_only = [r for r in mgr_writers2 if r[3] == "MGR!"]
    lines.append("E3 mgr_domain_writers=%d %s" % (len(mgr_only),
                 [hex(r[0]) for r in mgr_only]))

    # F 通道：池头访问站谱（disp 绝对寻址）
    pool_sites = sorted(st for st, _acc in disp_sites[POOL_HEAD_VA])
    lines.append("I0 ctor_imm_sites=%d %s" % (len(imm_sites),
                 [hex(s) for s in imm_sites]))
    for st in imm_sites:
        kind, c = container(st)
        tag = ("rea:" + hex(c)) if kind == "rea" else (
            "approx:" + hex(c) if kind == "approx" else "unresolved")
        lines.append("  imm %s [%s]" % (hex(st), tag))
    lines.append("F1 pool_head_sites=%d" % len(pool_sites))
    for st in pool_sites:
        kind, c = container(st)
        tag = ("rea:" + hex(c)) if kind == "rea" else (
            "approx:" + hex(c) if kind == "approx" else "unresolved")
        lines.append("  %s [%s]" % (hex(st), tag))
    want = [0x6F0CEDE4, 0x6F0CEDFA]   # asm 绝对寻址仅此两站（其余寄存器间接）
    check("F2_pool_head_recycle_sites",
          all(any(abs(st - w) <= 2 for st in pool_sites) for w in want),
          "want=%s" % [hex(w) for w in want])

    # H 通道：tex+0x8C 写站 + tex 指纹共现
    lines.append("H1 tex_host_writer_census")
    tex_grouped = {}
    for d in TEX_FINGERPRINT:
        for st, _acc in disp_sites[d]:
            fs = func_start(st)
            if fs is not None:
                tex_grouped.setdefault(fs, set()).add(d)
    tex_writers = []
    for st, acc in disp_sites[0x8C]:
        if acc != "W":
            continue
        fs = func_start(st)
        fps = tex_grouped.get(fs, set()) if fs is not None else set()
        tag = "TEX!" if len(fps) >= 2 else ""
        tex_writers.append((st, fs, fps, tag))
        lines.append("  W %s func=%s fp=%s %s"
                     % (hex(st), hex(fs) if fs else "?",
                        ",".join(hex(f) for f in sorted(fps)), tag))
    tex_only = [r for r in tex_writers if r[3] == "TEX!"]
    lines.append("H2 tex_domain_writers=%d %s" % (len(tex_only),
                 [hex(r[0]) for r in tex_only]))

    # I1/I2：vtable 全表 dump（(b) 注册槽定位 + (e) CSimpleTexture 14 槽对合）
    def va2foff(sec_meta, va):
        for s in sec_meta:
            if s["va"] <= va < s["va"] + s["vsize"]:
                fo = s["raw"] + (va - s["va"])
                if fo < s["raw"] + s["rsize"]:
                    return fo
        return None

    def dump_vtable(vt_va, name, expect=None):
        rows = []
        fo = va2foff(sec_meta, vt_va)
        k = 0
        while fo is not None:
            fp = struct.unpack_from("<I", data, fo + 4 * k)[0]
            if not (TEXT_RANGE[0] <= fp < TEXT_RANGE[1]):
                break
            rows.append(fp)
            k += 1
            if k >= 96:
                break
        lines.append("%s %s nslots=%d" % (name, hex(vt_va), len(rows)))
        for i, fp in enumerate(rows):
            kind, c = container(fp)
            tag = ("rea:" + hex(c)) if kind == "rea" else (
                "approx:" + hex(c) if kind == "approx" else "unresolved")
            lines.append("  [%d] %s [%s]" % (i, hex(fp), tag))
        if expect:
            for slot, want_fp in expect:
                ok2 = slot < len(rows) and rows[slot] == want_fp
                check("%s_slot%d" % (name, slot), ok2,
                      "got=%s want=%s"
                      % (hex(rows[slot]) if slot < len(rows) else "?", hex(want_fp)))
        return rows

    dump_vtable(0x6F95CDC4, "I2_csimpletexture_vt",
                expect=[(11, 0x6F0BF890), (12, 0x6F0C0240), (13, 0x6F0C0190)])
    vt_rows = dump_vtable(0x6F95C768, "I1_csimpletop_vt",
                          expect=[(12, 0x6F0B7C90)])
    lines.append("I1_top_vt_band_hist=%s" % sorted(
        set(hex(fp)[2:5] for fp in vt_rows)))

    digest = hashlib.sha256(("\n".join(lines) + "\n").encode("utf-8")).hexdigest()
    lines.append("assert_digest_sha256=%s" % digest)
    lines.append("fails=%d" % len(fails))
    text_out = "\n".join(lines) + "\n"
    if "--write" in sys.argv:
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text_out)
        print("written", SUMMARY)
    if "--check" in sys.argv:
        with open(SUMMARY, "r", encoding="utf-8", newline="\n") as f:
            prior = f.read()
        ok = ("assert_digest_sha256=%s" % digest) in prior and prior == text_out
        print("CHECK-%s" % ("OK" if ok else "FAIL"))
        if not ok:
            sys.exit(1)
    print(text_out)


if __name__ == "__main__":
    main()
