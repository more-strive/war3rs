#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0223 增补（RENDER-EV-87）零桥探针：沿留 (b″)(d″)(e′)(f) 静态通道收口（断言式，双跑同哈希）。

沿留（e0223.md 第 86 轮增补节「适用范围与沿留移交（第 87 轮起）」）：
  F. (f) 槽38 record[0] 支路勘正钉：ev34-g 在库 raw 的 FUN_6f0c0260 record 构建段
     {0x6f0c02af MOV ECX,0xf 初值 / 0x6f0c02de CMP [ESI+0x14],0+JZ 0x6f0c037a
     ＝tilebit==0 跳过 AND / 0x6f0c02e8 AND ECX,0xfffffffb（tilebit≠0 支，平铺批 0xb）
     / 0x6f0c03dc OR [EBP-0x4c],0x4（每批 emit 后置回，非平铺批 0xf）}——
     消费端位域谱＝e0303:212/e0234:300 在库 join。
  J′. (d″) 池域 vtable 成员普查：.rdata/.data dword ∈ [0x6f0cd000,0x6f0d1000)
      逐站 COL→TD 表基回扫解码 → (表基, 槽号, 类名)。
  J″. 帧域/池原语 vtable 成员定位：{6f0b94c0, 6f0ba730, 6f0ba040, 6f0b8c00,
      6f0ba300, 6f0b7600, 6f0b7890, 6f0b7770, 6f0ceda0, 6f0cf9f0, 6f0d0620,
      6f04d150, 6f04d1f0}。
  S′. 池头/注册表/ctor 全局 disp R+W 普查 {0x6fb66564, 0x6fb66568, 0x6fbba1e4,
      0x6fbba1e8, 0x6fbba1ec, 0x6fbba0d0}（找 pop 侧/构造站）。
  W′. 批槽域 slot+0x8 写站普查（函数界内 disp==8 W 站；函数界=起点起解码至
      ≥4 连续 CC/C3/90 或 0x2000 上限）。
  T′. 帧带 [0x6f0b8c00,0x6f0c0300] disp∈{0x74,0x88,0x8C} W 站按 approx 容器分组
      （e′ 未决② +0x74 写方 + +0x88 alpha 写方 + +0x8C 静态零维持复核）。
  C′. CSimpleTop/Frame 域 [0x6f0b6a00,0x6f0ba200] 间接调/跳站普查（b″ 运行期
      到达通道静态封界旁证）。

函数边界＝起点已知函数用前向解码至 ≥4 连续填充；普查带用 prologue 反扫近似
（55 8B EC 前邻 C3/CC/90/C2 尾），近似容器标 approx。

输入：冻结 Game.dll（sha256 e04d1716…0c3a 基准）。只读不写盘（除 --write 摘要）。
用法：python -I probe_e0223ev87_tracks.py <Game.dll> [--write|--check]
"""
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SUMMARY = os.path.join(REPO, "evidence", "summaries", "e0223ev87-tracks.txt")
EV34G_RAW = os.path.join(REPO, "evidence", "raw",
                         "out-20261213043530-ev34-g-flushasm-u101.json")

EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
PROLOGUE_TAILS = (0xC3, 0xCC, 0x90, 0xC2)
PAD_BYTES = (0xCC, 0xC3, 0x90)

# F 通道：record[0] 构建段钉（ev34-g raw asm 行）
F_PINS = {
    0x6F0C02AF: "mov ecx, 0xf",
    0x6F0C02B4: "mov dword ptr [ebp + -0x4c], ecx",
    0x6F0C02DE: "cmp dword ptr [esi + 0x14], 0x0",
    0x6F0C02E2: "jz 0x6f0c037a",
    0x6F0C02E8: "and ecx, 0xfffffffb",
    0x6F0C03DC: "or dword ptr [ebp + -0x4c], 0x4",
}
# T′ 通道：帧带 +0x8C 写站全谱（REA ev40-d 精确容器）＝五站全构造清零/位掩码形
T_8C_SITES = [0x6F0B8D1D, 0x6F0B959E, 0x6F0B95FF, 0x6F0BFB72, 0x6F0BFCF8]

# J″ 通道：帧域/池原语 vtable 成员定位
PTR_TARGETS = {
    0x6F0B94C0: "frame_render_guard_74",
    0x6F0BA730: "frame_gridcell_settop",
    0x6F0BA040: "frame_settop",
    0x6F0B8C00: "csimpleframe_ctor",
    0x6F0BA300: "frame_top_node_unlink",
    0x6F0B7600: "sfnode_alloc_zero",
    0x6F0B7890: "sfnode_alloc_assoc",
    0x6F0B7770: "list_link_primitive",
    0x6F0CEDA0: "poolblock_recycle_push",
    0x6F0CF9F0: "pool_blocktable_walk",
    0x6F0D0620: "subcontainer_reset",
    0x6F04D150: "named_pool_alloc",
    0x6F04D1F0: "named_pool_free",
}

# S′ 通道：池头/注册表/ctor 全局 disp
REGISTRY_DISPS = (0x6FB66564, 0x6FB66568, 0x6FBBA1E4, 0x6FBBA1E8,
                  0x6FBBA1EC, 0x6FBBA0D0)

# W′ 通道：批槽域区域（+0x8 写站区域普查；函数界归 REA ev40 系 resolve）
W_REGION = (0x6F0C0090, 0x6F0C0990)

# C′/T′ 通道：普查带
C_BAND = (0x6F0B6A00, 0x6F0BA200)
T_BAND = (0x6F0B8C00, 0x6F0C0300)
T_DISPS = (0x74, 0x88, 0x8C)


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

    def va2foff(sec_meta, va):
        for s in sec_meta:
            if s["va"] <= va < s["va"] + s["vsize"]:
                fo = s["raw"] + (va - s["va"])
                if fo < s["raw"] + s["rsize"]:
                    return fo
        return None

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

    def rtti_table_name(cand_base):
        fo = va2foff(sec_meta, cand_base - 4)
        if fo is None:
            return None
        col = struct.unpack_from("<I", data, fo)[0]
        col_fo = va2foff(sec_meta, col)
        if col_fo is None:
            return None
        sig, adj = struct.unpack_from("<II", data, col_fo)
        if sig != 0:
            return None
        td = struct.unpack_from("<I", data, col_fo + 12)[0]
        td_fo = va2foff(sec_meta, td)
        if td_fo is None:
            return None
        raw = data[td_fo + 8: td_fo + 8 + 64]
        nul = raw.find(b"\0")
        if nul < 0:
            return None
        name = raw[:nul].decode("ascii", "replace")
        if not (name.startswith(".?AV") and name.endswith("@@")):
            return None
        return name

    def table_base_of(xref_va, max_back=0x400):
        q = xref_va
        for _ in range(max_back // 4):
            nm = rtti_table_name(q)
            if nm is not None:
                return q, (xref_va - q) // 4, nm
            q -= 4
        return None

    # ---- F 通道：ev34-g raw record[0] 构建段钉 ----
    lines.append("F record0_build_pins")
    rd = json.load(open(EV34G_RAW, encoding="utf-8"))
    r0 = rd["results"][0]
    txt0 = ""
    for c in r0["result"]["content"]:
        if c.get("type") == "text":
            txt0 += c["text"]
    inner0 = json.loads(txt0)
    nr0 = inner0["normalized_result"]
    asm_lines = {}
    for ln in nr0.split("\n"):
        if ":" in ln:
            head, body = ln.split(":", 1)
            try:
                asm_lines[int(head.strip(), 16)] = body.strip()
            except ValueError:
                pass
    for va, want in sorted(F_PINS.items()):
        got = asm_lines.get(va, "?")
        norm = got.lower().replace(" ", "")
        wantn = want.lower().replace(" ", "")
        check("F_%s" % hex(va), norm == wantn, "got=%r want=%r" % (got, want))
    # 支路归属直证：AND 在 tilebit!=0 支（CMP+JZ 先行）
    check("F_and_on_tiled_branch",
          asm_lines.get(0x6F0C02DE, "").lower().startswith("cmp")
          and asm_lines.get(0x6F0C02E2, "").lower() == "jz 0x6f0c037a"
          and asm_lines.get(0x6F0C02E8, "").lower().startswith("and"),
          "cmp=%r jz=%r and=%r" % (asm_lines.get(0x6F0C02DE),
                                   asm_lines.get(0x6F0C02E2),
                                   asm_lines.get(0x6F0C02E8)))

    # ---- 全 .text 单遍 capstone 普查（S′/J″imm/C′/T′ 共用）----
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    disp_hits = {d: [] for d in REGISTRY_DISPS}
    t_hits = {d: [] for d in T_DISPS}
    imm_hits = {t: [] for t in PTR_TARGETS}
    indirect = []
    insn_count = 0
    off = 0
    while off < len(code):
        advanced = False
        for insn in md.disasm(code[off:], base_va + off):
            advanced = True
            insn_count += 1
            va = insn.address
            if insn.mnemonic in ("call", "jmp") and insn.operands \
                    and insn.operands[0].type != capstone.x86.X86_OP_IMM \
                    and C_BAND[0] <= va < C_BAND[1]:
                op = insn.operands[0]
                kind = "reg" if op.type == capstone.x86.X86_OP_REG else "mem"
                indirect.append((va, insn.mnemonic, kind, insn.op_str))
            for op in insn.operands:
                if op.type == capstone.x86.X86_OP_IMM:
                    iv = op.imm & 0xFFFFFFFF
                    if iv in imm_hits:
                        imm_hits[iv].append(va)
                if op.type == capstone.x86.X86_OP_MEM:
                    d = op.mem.disp & 0xFFFFFFFF
                    acc = "W" if op.access & capstone.CS_AC_WRITE else "R"
                    if d in disp_hits:
                        disp_hits[d].append((va, acc, insn.mnemonic, insn.op_str))
                    if d in t_hits and acc == "W" and T_BAND[0] <= va < T_BAND[1]:
                        t_hits[d].append(va)
            off = insn.address - base_va + insn.size
        if not advanced:
            off += 1
    lines.append("K0 insns=%d" % insn_count)

    # ---- J′ 通道：池域 vtable 成员普查 ----
    lines.append("J1 pool_domain_vtable_members")
    data_secs = [s for s in sec_meta if s["name"] in (".rdata", ".data")]
    lo, hi = 0x6F0CD000, 0x6F0D1000
    found = []
    for s in data_secs:
        blob = data[s["raw"]: s["raw"] + s["rsize"]]
        for o in range(0, len(blob) - 3, 4):
            v = struct.unpack_from("<I", blob, o)[0]
            if lo <= v < hi:
                found.append((s["va"] + o, v))
    byname = {}
    for st, v in found:
        r = table_base_of(st)
        if r is None:
            byname.setdefault(v, []).append((st, None))
        else:
            b, slot, nm = r
            byname.setdefault(v, []).append((st, (b, slot, nm)))
    for v in sorted(byname):
        for st, r in sorted(byname[v]):
            if r is None:
                lines.append("  fn=%s site=%s [no-table-base]" % (hex(v), hex(st)))
            else:
                lines.append("  fn=%s site=%s base=%s slot=%d %s"
                             % (hex(v), hex(st), hex(r[0]), r[1], r[2]))

    # ---- J″ 通道：帧域/池原语 vtable 成员定位 ----
    lines.append("J2 frame_pool_prim_vtable_face")
    hits2 = {t: [] for t in PTR_TARGETS}
    for s in data_secs:
        blob = data[s["raw"]: s["raw"] + s["rsize"]]
        for o in range(0, len(blob) - 3, 4):
            v = struct.unpack_from("<I", blob, o)[0]
            if v in hits2:
                hits2[v].append(s["va"] + o)
    for t in sorted(PTR_TARGETS):
        rows = []
        for st in sorted(hits2[t]):
            r = table_base_of(st)
            rows.append((hex(st), "%s@%d" % (r[2], r[1]) if r else "no-base"))
        lines.append("  %s %s data_hits=%d %s"
                     % (hex(t), PTR_TARGETS[t], len(hits2[t]), rows[:6]))
    # 已知钉：0x6f0b8c00 CSimpleFrame ctor 不应出现在任何 vtable（构造体）
    check("J2_ctor_not_in_vtable", len(hits2[0x6F0B8C00]) == 0,
          "hits=%s" % [hex(x) for x in hits2[0x6F0B8C00]])

    # ---- S′ 通道：池头/注册表 disp R+W ----
    lines.append("S pool_head_registry_disp")
    for d in REGISTRY_DISPS:
        rows = sorted(disp_hits[d])
        lines.append("  %s total=%d" % (hex(d), len(rows)))
        for st, acc, mn, ops in rows:
            fs = func_start(st)
            lines.append("    %s %s %s %s [approx:%s]"
                         % (acc, hex(st), mn, ops, hex(fs) if fs else "?"))

    # ---- W′ 通道：批槽域区域 +0x8 写站（区域普查；函数界归 REA ev40 系）----
    lines.append("W slot8_store_region_census")
    w_md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    w_md.detail = True
    w_lo, w_hi = W_REGION
    w_stations = []
    for insn in w_md.disasm(code[w_lo - base_va: w_hi - base_va], w_lo):
        for op in insn.operands:
            if (op.type == capstone.x86.X86_OP_MEM
                    and (op.mem.disp & 0xFFFFFFFF) == 8
                    and op.access & capstone.CS_AC_WRITE):
                w_stations.append((insn.address, insn.mnemonic, insn.op_str))
    lines.append("  region=[%s,%s) stations=%d"
                 % (hex(w_lo), hex(w_hi), len(w_stations)))
    for st, mn, ops in w_stations[:40]:
        lines.append("    %s %s %s" % (hex(st), mn, ops))

    # ---- T′ 通道：帧带 +0x74/+0x88/+0x8C 写站按容器分组 ----
    lines.append("T frame_band_74_88_8c_writers")
    grp = {}
    for d in T_DISPS:
        for st in t_hits[d]:
            fs = func_start(st)
            grp.setdefault(fs if fs else "approx?", set()).add((d, st))
    for fs in sorted(grp, key=lambda x: (isinstance(x, str), x)):
        rows = sorted(grp[fs])
        det = ",".join("+0x%x@%s" % (d, hex(st)) for d, st in rows)
        lines.append("  func=%s %s" % (hex(fs) if not isinstance(fs, str) else fs, det))
    # e′ 定谳：+0x8C 帧带写站全谱＝五站（REA ev40-d 精确容器：CSimpleFrame ctor 清零
    # 0x6f0b8d1d／CSimpleFrame +0x8C 位掩码对 0x6f0b959e/0x6f0b95ff／CSimpleFontString
    # ctor 清零 0x6f0bfb72／CSimpleTexture ctor 清零 0x6f0bfcf8）——无非零装载站
    w8c = sorted(t_hits[0x8C])
    check("T_tex8c_static_sites", w8c == T_8C_SITES,
          "sites=%s" % [hex(x) for x in w8c])

    # ---- K″ 通道：帧域/池原语 imm32 站（代码侧函数指针面）----
    lines.append("K2 imm32_census")
    for t in sorted(PTR_TARGETS):
        sites = sorted(set(imm_hits[t]))
        lines.append("  %s %s imm_sites=%d %s"
                     % (hex(t), PTR_TARGETS[t], len(sites),
                        [hex(x) for x in sites[:8]]))

    # ---- C′ 通道：CSimpleTop/Frame 域间接调/跳站普查 ----
    lines.append("C indirect_flow_census")
    lines.append("  total=%d" % len(indirect))
    byf = {}
    for va, mn, kind, ops in indirect:
        fs = func_start(va)
        byf.setdefault(fs if fs else "approx?", []).append((va, mn, kind, ops))
    for fs in sorted(byf, key=lambda x: (isinstance(x, str), x)):
        rows = byf[fs]
        det = "; ".join("%s %s %s" % (hex(va), mn, ops) for va, mn, _k, ops in rows[:8])
        lines.append("  func=%s n=%d | %s"
                     % (hex(fs) if not isinstance(fs, str) else fs,
                        len(rows), det))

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
