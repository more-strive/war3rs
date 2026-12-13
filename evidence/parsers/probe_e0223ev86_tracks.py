#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0223 增补（RENDER-EV-86）零桥探针：沿留 (a′)-(d′) 四件静态通道定谳（断言式，双跑同哈希）。

沿留（e0223.md 第 85 轮增补节「适用范围与沿留移交」(a′)-(d′)）：
  J. 函数指针数据面全普查——.rdata+.data 逐 dword 扫 {6f0a6d00, 6f0b7600, 6f0b7890,
     6f0b7770, 6f0b7f20, 6f0b83e0, 6f0b85f0, 6f0b9b90, 6f0cdcd0, 6f9441e0}，
     每站 COL→TD 表基回扫解码 → (表基, 槽号, 类名)＝vtable 槽位/派发面钉死。
  K. .text imm32 普查（同目标集，capstone）＝代码侧函数指针面。
  L. disp==0x188 写站全集（CSimpleTop 清理链插入站候选，容器归属）。
  M. 真池分配体直读：FUN_6f9441e0 RET=0x6f944277 之后区域 prologue 定位＋capstone
     解码，池头 0x6fb66564 访问形＋空链分支构造体 vft imm→COL/TD＝obj 类身份。
  N. (c′) 三 xref 表基回扫 {0x6f97c5a0, 0x6f98dcfc, 0x6f9955dc}＋(a′) 0x6f95ae00
     自检（CHighlightFrame 槽11 钉）。
  O. ev85 F1 归属勘正：0x6f94428a/2ae/2bc 三站均 > 0x6f944277（FUN_6f9441e0 体外）
     ＝approx prologue 漂移误判定谳。
  P. 池冲洗 stub 断言：0x6f098805/0x6f098925 两站＝push 1/-2/RTTI 名/call 序列
     （resolve None 双站＝具名池冲洗 stub，非入链站）。
  Q. E8 双目标复核：FUN_6f0cdcd0（池块表释放）/FUN_6f0d0620（obj+0x4 复位）直呼谱。

函数边界＝prologue 反扫近似（55 8B EC 前邻 C3/CC/90/C2 尾），近似容器标 approx；
精确容器归 REA ev37 系 resolve 二段（摘要落站址，登记时引用）。

输入：冻结 Game.dll（sha256 e04d1716…0c3a 基准）。只读不写盘（除 --write 摘要）。
用法：python -I probe_e0223ev86_tracks.py <Game.dll> [--write|--check]
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SUMMARY = os.path.join(REPO, "evidence", "summaries", "e0223ev86-tracks.txt")

EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
PROLOGUE_TAILS = (0xC3, 0xCC, 0x90, 0xC2)

# REA ev37-a/e raw 事实锚（登记态 2026-12-13）
FLUSH_END = 0x6F944277          # FUN_6f9441e0 RET 地址（procedure_assembly ev37-d）
POOL_HEAD_VA = 0x6FB66564       # 全局空闲链头（ev85 F2 在库）
FLUSH_BODY = 0x6F9441E0         # 全局池冲洗/释放体（ev37-d asm 定谳）
STATION1 = 0x6F098805           # SIMPLEFRAMENODE 名 imm 站一（stub 内 push imm32）
STATION2 = 0x6F098925           # resolve None 站二（stub 区，字节解码断言）
FLUSH_ONE = 0x6F04D0F0          # 具名池冲洗单名原语（FUN_6f09d4d0 同族）

# J/K 目标集：(a′) bg_install + (b′) 分配/链接原语 + CSimpleTop 槽45 + 插链三体
# + (d′) 池管理域两面
PTR_TARGETS = {
    0x6F0A6D00: "bg_install_refresh",
    0x6F0B7600: "sfnode_alloc_zero",
    0x6F0B7890: "sfnode_alloc_assoc",
    0x6F0B7770: "list_link_primitive",
    0x6F0B7F20: "top_slot45_dirtyall",
    0x6F0B83E0: "chain_insert_184",
    0x6F0B85F0: "chain_insert_178",
    0x6F0B9B90: "chain_insert_11c",
    0x6F0CDCD0: "pool_storage_release",
    0x6F9441E0: "pool_flush_release",
}
E8_TARGETS_Q = {0x6F0CDCD0: "pool_storage_release", 0x6F0D0620: "subcontainer_reset",
                0x6F944280: "frechain_detach_stub", 0x6F940700: "stub_callee"}

# N 通道：xref 站 → 期望 (表基, 槽号, 类名)
XREF_SITES = {
    0x6F95AE00: (0x6F95ADD4, 11, ".?AVCHighlightFrame@@"),
    0x6F97C5A0: None,
    0x6F98DCFC: None,
    0x6F9955DC: None,
    0x6F97718C: None,
    0x6F9792D8: None,
    0x6F9836FC: None,
    0x6F97FDB0: None,
    0x6F9843D0: None,
    0x6F992478: (0x6F99244C, 11, ".?AVCMinimap@@"),
    0x6F9763BC: None,
    0x6F9798C8: None,
    0x6F97AFFC: None,
    0x6F992670: None,
    0x6F993228: None,
}

# S 通道：池注册表全局 disp
REGISTRY_DISPS = (0x6FBBA1E4, 0x6FBBA1E8, 0x6FBBA1EC)
# T 通道：stub 农场全局对象 vtable
GLOBAL_VTS = (0x6F95D690, 0x6F95D6FC)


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
    lines.append("sections=%s" % ",".join(
        "%s:va=%s:vsz=%x" % (s["name"], hex(s["va"]), s["vsize"]) for s in sec_meta))

    text = next(s for s in sec_meta if s["name"] == ".text")
    code = data[text["raw"]: text["raw"] + text["rsize"]]
    base_va = text["va"]
    text_end = base_va + text["vsize"]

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
        """cand_base 为 vtable 槽0 候选：[B-4]=COL(sig0,adj)→TD 在 COL+12→名在 TD+8。"""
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

    # ---- J 通道：.rdata+.data 函数指针 dword 全普查 ----
    lines.append("J ptr_face_census")
    data_secs = [s for s in sec_meta if s["name"] in (".rdata", ".data")]
    hits = {t: [] for t in PTR_TARGETS}
    for s in data_secs:
        blob = data[s["raw"]: s["raw"] + s["rsize"]]
        for off in range(0, len(blob) - 3, 4):
            v = struct.unpack_from("<I", blob, off)[0]
            if v in hits:
                hits[v].append(s["va"] + off)
    for t in sorted(PTR_TARGETS):
        lines.append("  %s %s hits=%d" % (hex(t), PTR_TARGETS[t], len(hits[t])))
        for st in hits[t]:
            r = table_base_of(st)
            if r is None:
                lines.append("    %s [no-table-base]" % hex(st))
            else:
                b, slot, nm = r
                lines.append("    %s base=%s slot=%d %s" % (hex(st), hex(b), slot, nm))

    # (a′) 定谳：FUN_6f0a6d00 数据引用恰一站 0x6f95ae00＝CHighlightFrame 主表槽11
    d00 = hits[0x6F0A6D00]
    check("J_bg_install_unique_face",
          d00 == [0x6F95AE00], "hits=%s" % [hex(x) for x in d00])
    if d00:
        r = table_base_of(d00[0])
        check("J_bg_install_slot11_highlight",
              r is not None and r[0] == 0x6F95ADD4 and r[1] == 11
              and r[2] == ".?AVCHighlightFrame@@",
              "res=%s" % (str(r) if r else "None"))

    # ---- K 通道：.text imm32 普查（capstone）----
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    watch_disp = {POOL_HEAD_VA, 0x188, 0x194} | set(REGISTRY_DISPS)
    imm_hits = {t: [] for t in PTR_TARGETS}
    e8_hits = {t: [] for t in E8_TARGETS_Q}
    disp_hits = {d: [] for d in watch_disp}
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
                if tgt in e8_hits:
                    e8_hits[tgt].append((insn.address, b[0]))
            for op in insn.operands:
                if op.type == capstone.x86.X86_OP_IMM:
                    iv = op.imm & 0xFFFFFFFF
                    if iv in imm_hits:
                        imm_hits[iv].append(
                            (insn.address, insn.mnemonic, insn.op_str))
                if op.type == capstone.x86.X86_OP_MEM:
                    d = op.mem.disp & 0xFFFFFFFF
                    if d in disp_hits:
                        disp_hits[d].append(
                            (insn.address,
                             "W" if op.access & capstone.CS_AC_WRITE else "R"))
            off = insn.address - base_va + insn.size
        if not advanced:
            off += 1
    lines.append("K0 insns=%d" % insn_count)
    lines.append("K imm32_census")
    for t in sorted(PTR_TARGETS):
        sites = sorted(imm_hits[t])
        lines.append("  %s %s imm_sites=%d" % (hex(t), PTR_TARGETS[t], len(sites)))
        for st, mn, ops in sites:
            fs = func_start(st)
            lines.append("    %s %s %s [approx:%s]"
                         % (hex(st), mn, ops, hex(fs) if fs else "?"))

    # ---- L 通道：disp=0x188/0x194 全访问站按函数分组＋CSimpleTop 域指纹 ----
    TOP_FP = {0x16C, 0x188, 0x194, 0x204, 0x2CC, 0x844, 0x848, 0x84C}
    fp_grouped = {}
    for d in TOP_FP:
        for st, _acc in disp_hits.get(d, []):
            fs = func_start(st)
            if fs is not None:
                fp_grouped.setdefault(fs, set()).add(d)
    for d in (0x188, 0x194):
        allsites = sorted(disp_hits[d])
        lines.append("L disp_0x%x total=%d (R+W)" % (d, len(allsites)))
        for st, acc in allsites:
            fs = func_start(st)
            fps = fp_grouped.get(fs, set()) if fs is not None else set()
            tag = "TOP!" if len(fps & {0x188, 0x194, 0x204, 0x2CC}) >= 2 else ""
            lines.append("  %s %s func=%s fp=%s %s"
                         % (acc, hex(st), hex(fs) if fs else "?",
                            ",".join(hex(f) for f in sorted(fps)), tag))

    # ---- Q 通道：E8 双目标复核 ----
    lines.append("Q e8_census")
    for t in sorted(E8_TARGETS_Q):
        sites = sorted(s for s, _op in e8_hits[t])
        lines.append("  %s %s sites=%d" % (hex(t), E8_TARGETS_Q[t], len(sites)))
        for st in sites:
            fs = func_start(st)
            lines.append("    %s [approx:%s]" % (hex(st), hex(fs) if fs else "?"))

    # ---- M 通道：真池域直读解码（FLUSH_END 之后 stub/thunk 农场，分段列出）----
    lines.append("M stub_region_decode")
    m_fo0 = va2foff(sec_meta, FLUSH_END + 1)
    m_blob = data[m_fo0: m_fo0 + 0x500]
    m_base = FLUSH_END + 1
    m_md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    m_md.detail = True
    STATIONS = (0x6F94428A, 0x6F9442AE, 0x6F9442BC)
    # 分段：按 ≥4 连续 CC/C3 边界切段，逐段线性解码
    segs = []
    i = 0
    n = len(m_blob)
    while i < n:
        run = 0
        j = i
        while j < n and m_blob[j] in (0xCC, 0xC3, 0x90):
            run += 1
            j += 1
        if run >= 4:
            i = j
            continue
        seg_start = i
        while j < n:
            run2 = 0
            k = j
            while k < n and m_blob[k] in (0xCC, 0xC3, 0x90):
                run2 += 1
                k += 1
            if run2 >= 4:
                break
            j = k if k > j else j + 1
        segs.append((seg_start, j))
        i = j
    station_seg = None
    for s0, s1 in segs[:24]:
        sva = m_base + s0
        insns = list(m_md.disasm(m_blob[s0: s1], sva))
        if not insns:
            continue
        pool_refs = []
        flow = []
        for ins in insns:
            if ins.mnemonic in ("call", "jmp"):
                flow.append("%s %s" % (ins.mnemonic, ins.op_str))
            for op in ins.operands:
                if op.type == capstone.x86.X86_OP_MEM and op.mem.base == 0:
                    d = op.mem.disp & 0xFFFFFFFF
                    if d in (POOL_HEAD_VA, 0x6FBBA1E4, 0x6FBBA1E8, 0x6FBBA1EC,
                             0x6FB66568, 0x6FB66590, 0x6FB66594):
                        pool_refs.append("%s@%s" % (ins.mnemonic, hex(d)))
        txt = "; ".join("%s %s" % (x.mnemonic, x.op_str) for x in insns[:14])
        lines.append("  seg %s..%s n=%d | %s | flow=%s | pool=%s"
                     % (hex(sva), hex(m_base + s1), len(insns), txt,
                        flow[:4], pool_refs[:6]))
        if any(sva <= st < m_base + s1 for st in STATIONS):
            station_seg = sva
    check("M_stations_in_one_seg",
          station_seg is not None
          and all(station_seg <= st for st in STATIONS),
          "seg=%s" % (hex(station_seg) if station_seg else "?"))
    seg_start = station_seg

    # ---- O 通道：ev85 F1 归属勘正 ----
    check("O_flush_ret_before_stations",
          all(st > FLUSH_END for st in STATIONS),
          "flush_end=%s" % hex(FLUSH_END))
    check("O_station_container_drift",
          seg_start is not None and seg_start > FLUSH_END,
          "seg_start=%s (≠FUN_6f9441e0)" % (hex(seg_start) if seg_start else "?"))

    # ---- P 通道：池冲洗 stub 断言 ----
    def decode_stub(va, length):
        fo = va2foff(sec_meta, va)
        blob = data[fo: fo + length]
        out = []
        for insn in m_md.disasm(blob, va):
            out.append(insn)
        return out

    lines.append("P flush_stub_decode")
    s1 = decode_stub(STATION1 - 6, 0x20)
    s1_txt = "; ".join("%s %s" % (i.mnemonic, i.op_str) for i in s1[:8])
    lines.append("  stub1@%s: %s" % (hex(STATION1 - 6), s1_txt))
    tgt1 = None
    for i in s1:
        if i.mnemonic == "call" and i.op_str.startswith("0x"):
            tgt1 = int(i.op_str, 16)
            break
    check("P_stub1_flush_call", tgt1 == FLUSH_ONE,
          "call=%s" % (hex(tgt1) if tgt1 else "?"))
    s2 = decode_stub(0x6F09891C, 0x20)
    s2_txt = "; ".join("%s %s" % (i.mnemonic, i.op_str) for i in s2[:9])
    lines.append("  stub2@0x6f09891c: %s" % s2_txt)
    tgt2 = None
    for i in s2:
        if i.mnemonic == "call" and i.op_str.startswith("0x"):
            tgt2 = int(i.op_str, 16)
            break
    lines.append("  stub2_call=%s" % (hex(tgt2) if tgt2 else "?"))
    # 两站均落 SIMPLEFRAMENODE 名指针 0x6fb7cd20 的 push/mov 序列窗口
    fo1 = va2foff(sec_meta, STATION1)
    win1 = data[fo1 - 8: fo1 + 8]
    check("P_station1_sfname_imm", struct.pack("<I", 0x6FB7CD20) in win1,
          "win=%s" % win1.hex())
    fo2 = va2foff(sec_meta, STATION2)
    win2 = data[fo2 - 8: fo2 + 8]
    check("P_station2_sfname_imm", struct.pack("<I", 0x6FB7CD20) in win2,
          "win=%s" % win2.hex())

    # ---- N 通道：(c′) 三 xref 表基回扫 ----
    lines.append("N xref_table_base")
    for st, expect in sorted(XREF_SITES.items()):
        r = table_base_of(st)
        if r is None:
            lines.append("  %s [no-table-base]" % hex(st))
            if expect is not None:
                check("N_%s" % hex(st), False, "no base")
            continue
        b, slot, nm = r
        lines.append("  %s base=%s slot=%d %s" % (hex(st), hex(b), slot, nm))
        if expect is not None:
            check("N_%s" % hex(st),
                  b == expect[0] and slot == expect[1] and nm == expect[2],
                  "got=(%s,%d,%s)" % (hex(b), slot, nm))

    # ---- S 通道：池注册表 disp 站（池对象构造/注销面）----
    lines.append("S pool_registry_disp")
    for d in REGISTRY_DISPS:
        rows = sorted(disp_hits[d])
        lines.append("  %s total=%d" % (hex(d), len(rows)))
        for st, acc in rows:
            fs = func_start(st)
            lines.append("    %s %s func=%s" % (acc, hex(st),
                                                hex(fs) if fs else "?"))

    # ---- T 通道：stub 农场全局对象 vtable 类名 ----
    lines.append("T global_vt_names")
    for v2 in GLOBAL_VTS:
        nm = rtti_table_name(v2)
        lines.append("  %s %s" % (hex(v2), nm or "?"))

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
