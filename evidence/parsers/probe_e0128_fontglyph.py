# -*- coding: utf-8 -*-
"""E-0128 F-FONT-GLYPH 字形栅格化消费链探针。

输入：
  - testdata/WarcraftIIIFrozenThrone/Game.dll（PE 直读，零桥面）
  - evidence/raw/out-20261111{094634,094931,095056,095221,095326,095415,095907}-e128*-*.json
    （共享桥 7 job：34 IAT 槽 xrefs / 80 xref 位含体解析 / GDI 带体 / 消费方含体 /
     IMM32 消费方 caller / IMM32 消费方 vtable 位 / GDI thunk xrefs+thunk 字节）

产出：evidence/summaries/e0128-font-glyph.txt（确定性，无时间戳，双跑同 SHA-256）

定案问题：字形栅格化走 GDI（GetGlyphOutline*/TextOut 等）还是自有引擎（GxuFontUtil 族）。
方法：34 个 GDI32/IMM32 IAT 槽全量引用普查（Ghidra xrefs + .text abs32 字节扫描双口径），
     每个 xref 位归含体函数，16 个 vtable 位零桥 RTTI（COL→TypeDescriptor，x86 VA 形）解名，
     7 个关键体（CGxFont 创建/字形位图/字形带 5 函数）标记核取。

用法：python evidence/parsers/probe_e0128_fontglyph.py
纪律：只读 testdata 基准语料与在库 raw；print 只 ASCII。
"""
import hashlib
import json
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
RAW = ROOT / "evidence" / "raw"
OUT = ROOT / "evidence" / "summaries" / "e0128-font-glyph.txt"

IMAGE_BASE = 0x6F000000
GXU_BAND = (0x6F0C0000, 0x6F0E4000)  # GxuFont/CGxFont/字形带（含 FUN_6f0e2b10 尾 0x6f0e3b10）

RAWS = {
    "a_xrefs": "out-20261111094634-e128a-fontglyph-xrefs-pu52.json",
    "b_contains": "out-20261111094931-e128b-fontglyph-callers-gq4k.json",
    "c_bodies": "out-20261111095056-e128c-fontglyph-gdibodies-af0y.json",
    "d_consumers": "out-20261111095221-e128d-fontglyph-consumers-vf8i.json",
    "e_tail": "out-20261111095326-e128e-fontglyph-tail-fbcg.json",
    "f_immcallers": "out-20261111095415-e128f-fontglyph-immcallers-lhq5.json",
    "g_thunks": "out-20261111095907-e128g-fontglyph-thunks-3m3e.json",
    "h_immres": "out-20261111100521-e128h-fontglyph-immres-4vcn.json",
}


class Pe:
    def __init__(self, path):
        self.data = Path(path).read_bytes()
        d = self.data
        lf = struct.unpack_from("<I", d, 0x3C)[0]
        assert d[lf:lf + 4] == b"PE\0\0"
        coff = lf + 4
        self.nsec = struct.unpack_from("<H", d, coff)[0]
        opt_size = struct.unpack_from("<H", d, coff + 16)[0]
        opt = coff + 20
        self.image_base = struct.unpack_from("<I", d, opt + 28)[0]
        dd = opt + 96
        self.sections = []
        sh = opt + opt_size
        for i in range(self.nsec):
            o = sh + 40 * i
            name = d[o:o + 8].rstrip(b"\0").decode("latin1")
            vs, va, rs, ra = struct.unpack_from("<IIII", d, o + 8)
            self.sections.append((name, va, max(vs, rs), ra, rs))

    def off(self, rva):
        for name, va, span, ra, rs in self.sections:
            if va <= rva < va + span:
                delta = rva - va
                if delta >= rs:
                    raise ValueError("uninit tail")
                return ra + delta
        raise ValueError("rva not in section")

    def u32_rva(self, rva):
        return struct.unpack_from("<I", self.data, self.off(rva))[0]

    def cstr_rva(self, rva):
        o = self.off(rva)
        e = self.data.index(b"\0", o)
        return self.data[o:e].decode("latin1")

    def rd_va(self, va, n):
        o = self.off(va - self.image_base)
        return self.data[o:o + n]

    def imports(self):
        d = self.data
        dd = None
        lf = struct.unpack_from("<I", d, 0x3C)[0]
        coff = lf + 4
        opt_size = struct.unpack_from("<H", d, coff + 16)[0]
        dd = coff + 20 + 96
        rva, _ = struct.unpack_from("<II", d, dd + 8)
        out = []
        i = 0
        while True:
            desc = rva + 20 * i
            olt, _ts, _fc, nm, ft = struct.unpack_from("<IIIII", d, self.off(desc))
            if nm == 0:
                break
            items = []
            j = 0
            while True:
                v = self.u32_rva(olt + 4 * j)
                if v == 0:
                    break
                slot = self.image_base + ft + 4 * j
                if v & 0x80000000:
                    items.append(("ord%d" % (v & 0xFFFF), slot))
                else:
                    items.append((self.cstr_rva(v + 2), slot))
                j += 1
            out.append((self.cstr_rva(nm), items))
            i += 1
        return out

    def text_span(self):
        for name, va, span, ra, rs in self.sections:
            if name == ".text":
                return va, ra, rs
        raise ValueError("no .text")


def is_code_va(pe, va):
    tva, tra, trs = pe.text_span()
    return pe.image_base + tva <= va < pe.image_base + tva + trs


def rtti_name(pe, slot_va):
    """x86 vtable 槽地址 → 向后找表头 → COL(sig 0, x86 VA 形) → TypeDescriptor 名。"""
    a = slot_va
    while is_code_va(pe, pe.u32_rva(a - 4 - pe.image_base)):
        a -= 4
    col = pe.u32_rva(a - 4 - pe.image_base)
    sig = pe.u32_rva(col + 12 - pe.image_base - 12 + 0)  # 占位防误用
    sig = pe.u32_rva(col - pe.image_base)
    td = pe.u32_rva(col + 12 - pe.image_base)  # x86: TypeDescriptor 绝对 VA
    o = pe.off(td + 8 - pe.image_base)
    e = pe.data.index(b"\0", o)
    return a, sig, pe.data[o:e].decode("latin1", "replace")


def load_raw(key):
    d = json.loads((RAW / RAWS[key]).read_text(encoding="utf-8"))
    res = d["results"]
    parsed = []
    for r in res:
        tool = r["call"]["tool"]
        args = r["call"]["args"]
        inner = json.loads(r["result"]["content"][0]["text"])
        parsed.append((tool, args, inner))
    return parsed


def subj_ok(inner):
    return (inner.get("subject", {}).get("digest", {}).get("sha256", "")
            == SHA256)


def main():
    global SHA256
    pe = Pe(GAME)
    SHA256 = hashlib.sha256(pe.data).hexdigest()
    lines = []
    n_pass = [0]
    n_fail = [0]

    def ck(name, cond):
        if cond:
            n_pass[0] += 1
            lines.append("  PASS %s" % name)
        else:
            n_fail[0] += 1
            lines.append("  FAIL %s" % name)

    def emit(s):
        lines.append(s)

    # ---------- [1] 身份 ----------
    emit("# E-0128 F-FONT-GLYPH 字形栅格化消费链（GDI32 25 + IMM32 9 归因 + 栅格化路径定案）")
    emit("# 目标 sha256 %s (%d B)" % (SHA256, len(pe.data)))
    emit("# 输入：PE 直读 + evidence/raw 7 份 e128 raw（见下投递清单）")
    emit("")
    ck("sha256 前缀 e04d1716", SHA256.startswith("e04d1716"))

    # ---------- [2] 导入普查 ----------
    imps = pe.imports()
    gdi = [(n, s) for dll, its in imps if dll.upper() == "GDI32.DLL" for n, s in its]
    imm = [(n, s) for dll, its in imps if dll.upper() == "IMM32.DLL" for n, s in its]
    ck("GDI32 名称导入恰 25", len(gdi) == 25)
    ck("IMM32 名称导入恰 9", len(imm) == 9)
    all_names = [n for dll, its in imps for n, _ in its]
    emit("")
    emit("## [2] GDI32 25 函数名单（name -> IAT slot VA）")
    for n, s in gdi:
        emit("  %-24s 0x%08x" % (n, s))
    emit("## [2] IMM32 9 函数名单（name -> IAT slot VA）")
    for n, s in imm:
        emit("  %-24s 0x%08x" % (n, s))
    absent = [w for w in ("GetGlyphOutlineA", "GetGlyphOutlineW",
                          "ExtTextOutA", "ExtTextOutW", "AddFontResourceA",
                          "AddFontResourceW", "EnumFontFamiliesA",
                          "EnumFontFamiliesExA", "GetGlyphIndicesA",
                          "GetFontResourceInfoW", "AddFontResourceExA")
              if w in all_names]
    ck("字形轮廓/字库安装族零静态导入 (%s)" % ",".join(absent) or "all absent",
       len(absent) == 0)

    slots34 = {n: s for n, s in gdi + imm}          # name -> slot VA
    slotset = set(slots34.values())                 # slot VA 集合

    # ---------- [3] raw 主语断言 ----------
    raws = {k: load_raw(k) for k in RAWS}
    bad = [(k, i) for k, ps in raws.items() for i, (_, _, inn) in enumerate(ps)
           if not subj_ok(inn)]
    ck("7 份 raw 逐条 subject sha256 == Game.dll (异常 %d 条)" % len(bad),
       len(bad) == 0)

    # ---------- [4] Ghidra xrefs 普查（raw a） ----------
    # raw a 前 34 条 xrefs 与导入槽逐一对应（job 生成序 = 先 GDI 25 后 IMM 9）
    ghidra_by_slot = {}
    a = raws["a_xrefs"]
    idx = 0
    for dll, its in imps:
        if dll.upper() not in ("GDI32.DLL", "IMM32.DLL"):
            continue
        for n, s in its:
            pass
    for n, s in gdi + imm:
            tool, args, inn = a[idx]
            assert tool == "xrefs" and int(args["address"], 16) == s
            lst = inn["normalized_result"]
            ghidra_by_slot[s] = [(int(x, 16), n) for x in lst]
            idx += 1
    ck("raw a 恰 34 条 xrefs 对齐导入槽", idx == 34)
    total_ghidra = sum(len(v) for v in ghidra_by_slot.values())
    ck("Ghidra xref 总数 80（71 GDI 代码位 + 9 IMM thunk 位）", total_ghidra == 80)

    # ---------- [5] .text abs32 字节扫描（零桥双口径） ----------
    tva, tra, trs = pe.text_span()
    blob = pe.data[tra:tra + trs]
    byte_by_slot = {}
    for n, s in slots34.items():
        pat = struct.pack("<I", s)
        pos = 0
        hits = []
        while True:
            p = blob.find(pat, pos)
            if p < 0:
                break
            pos = p + 1
            hits.append(pe.image_base + tva + p)
        byte_by_slot[s] = hits
    total_byte = sum(len(v) for v in byte_by_slot.values())
    ck(".text abs32 位总数 105（含 34 个 thunk FF25 操作数）", total_byte == 105)
    # 字节位 = FF 15/FF 25 指令位 +2；Ghidra 位 == (字节位 - GDI thunk 操作数位) - 2 全集
    ghidra_sites = set()
    for v in ghidra_by_slot.values():
        for addr, _n in v:
            ghidra_sites.add(addr)
    byte_sites = set()
    for v in byte_by_slot.values():
        byte_sites.update(v)
    gdi_thunk_operands = {0x6F77303C + 6 * k for k in range(25)}
    imm_thunk_operands = {0x6F772ADC + 2 + 6 * k for k in range(9)}
    mapped = {x - 2 for x in byte_sites - gdi_thunk_operands}
    ck("字节位(去 GDI thunk 操作数)-2 与 Ghidra 位逐址全等（80 位，无 MOV-imm32 漏报）",
       mapped == ghidra_sites and len(byte_sites) == 105)

    # ---------- [6] thunk 块（FF 25 尾跳块） ----------
    imm_thunk = [0x6F772ADC + 6 * k for k in range(9)]
    gdi_thunk = [0x6F77303A + 6 * k for k in range(25)]
    ok_imm = True
    detail_imm = []
    for t in imm_thunk:
        b = pe.rd_va(t, 6)
        tgt = struct.unpack_from("<I", b, 2)[0]
        detail_imm.append((t, tgt))
        if b[0:2] != b"\xff\x25" or tgt not in slotset:
            ok_imm = False
    ck("IMM32 9 thunk = FF25<IAT 槽>（0x6f772adc 起，6B 步进）", ok_imm)
    ok_gdi = True
    detail_gdi = []
    for t in gdi_thunk:
        b = pe.rd_va(t, 6)
        tgt = struct.unpack_from("<I", b, 2)[0]
        detail_gdi.append((t, tgt))
        if b[0:2] != b"\xff\x25" or tgt not in slotset:
            ok_gdi = False
    ck("GDI32 25 thunk = FF25<IAT 槽>（0x6f77303a 起，6B 步进）", ok_gdi)
    # thunk 槽覆盖恰 25/9 且与导入槽集合全等
    ck("GDI thunk 槽集合 == GDI 导入槽集合",
       sorted(t for _, t in detail_gdi) == sorted(s for _, s in gdi))
    ck("IMM thunk 槽集合 == IMM 导入槽集合",
       sorted(t for _, t in detail_imm) == sorted(s for _, s in imm))
    # IMM thunk 是 IMM 槽唯一引用形态；GDI thunk 零 xref（raw g）
    g = raws["g_thunks"]
    gdi_thunk_xrefs = []
    for tool, args, inn in g:
        if tool == "xrefs":
            gdi_thunk_xrefs.append((int(args["address"], 16),
                                    inn["normalized_result"]))
    ck("raw g 对 25 个 GDI thunk 全部 xrefs", len(gdi_thunk_xrefs) == 25)
    ck("25 个 GDI thunk 全部零引用（死尾跳块）",
       all(len(x) == 0 for _, x in gdi_thunk_xrefs))
    imm_thunk_sites = {t for t, _ in detail_imm}
    ghidra_imm_refs = set()
    for s in [s for _, s in imm]:
        for addr, _n in ghidra_by_slot[s]:
            ghidra_imm_refs.add(addr)
    ck("IMM32 槽 Ghidra 引用恰为 9 个 thunk 指令位",
       ghidra_imm_refs == imm_thunk_sites)

    # ---------- [7] GDI 槽引用位归含体（raw b/d/e） ----------
    contains = {}
    for key in ("b_contains", "d_consumers", "e_tail", "h_immres"):
        for tool, args, inn in raws[key]:
            if tool != "resolve_containing_procedure":
                continue
            q = int(args["address"], 16)
            nr = inn["normalized_result"]
            if nr.get("found"):
                contains[q] = (nr["procedure"]["address"],
                               nr["procedure"]["name"],
                               nr["procedure"]["body"]["total_bytes"])
    ck("含体解析 ≥ 96 位（80 xref 位 + 消费方补查）", len(contains) >= 96)
    gdi_code_sites = {}
    for s in [s for _, s in gdi]:
        for addr, n in ghidra_by_slot[s]:
            gdi_code_sites.setdefault(addr, []).append(n)
    unattributed = [hex(a) for a in sorted(gdi_code_sites) if a not in contains]
    ck("全部 GDI 代码引用位已归含体函数（缺 %d）" % len(unattributed),
       len(unattributed) == 0)

    fn_uses = {}
    for addr, names in gdi_code_sites.items():
        fn = contains[addr][1]
        for nm in names:
            fn_uses.setdefault(fn, set()).add(nm)
    emit("")
    emit("## [7] GDI32 25 函数归含体表（fn -> 消费的 GDI 导入）")
    for fn in sorted(fn_uses):
        emit("  %-12s <- %s" % (fn, ", ".join(sorted(fn_uses[fn]))))
    ck("GDI 25 函数每个至少 1 引用位（无死导入）",
       set(n for n, _ in gdi) == set(x for v in fn_uses.values() for x in v))

    # 槽级归因（一个函数可能被多个体引用）
    fn_by_name = {}
    for n, s in gdi:
        fns = sorted({contains[a][1] for a, _n in ghidra_by_slot[s]})
        fn_by_name[n] = fns
    emit("")
    emit("## [7] 槽级：GDI 函数 -> 引用体")
    for nm in sorted(fn_by_name):
        emit("  %-24s %s" % (nm, ",".join(fn_by_name[nm])))

    # ---------- [8] IMM32 消费方归因（raw d/f/h） ----------
    # raw f：IMM 消费体函数的 caller 位（vtable/code）
    f_xrefs = {}
    for tool, args, inn in raws["f_immcallers"]:
        if tool == "xrefs":
            f_xrefs[int(args["address"], 16)] = [int(x, 16) for x in inn["normalized_result"]]
    # IMM 消费体（thunk 调用位，来自 raw c/d 对 IMM thunk 的 xrefs）
    imm_consumer_sites = []
    for key in ("c_bodies", "d_consumers"):
        for tool, args, inn in raws[key]:
            if tool != "xrefs" or int(args["address"], 16) not in set(t for t, _ in detail_imm):
                continue
            for x in inn["normalized_result"]:
                imm_consumer_sites.append(int(x, 16))
    imm_consumer_sites = sorted(set(imm_consumer_sites))
    ck("IMM32 thunk 调用位全量 30 位（GetContext4+CompStr6+Release8+CandList4+"
       "NotifyIME2+OpenStatus1+ConvStatus1+AssocCtx3+AssocCtxEx1）",
       len(imm_consumer_sites) == 30)
    unattr2 = [hex(a) for a in imm_consumer_sites if a not in contains]
    ck("IMM32 thunk 调用位全部归含体（缺 %d）" % len(unattr2), len(unattr2) == 0)
    imm_fn_uses = {}
    for addr in imm_consumer_sites:
        imm_fn_uses.setdefault(contains[addr][1], set()).add(addr)
    emit("")
    emit("## [8] IMM32 9 函数归含体表（thunk 调用体 -> 调用位）")
    for fn in sorted(imm_fn_uses):
        emit("  %-12s <- %d 位 %s" % (fn, len(imm_fn_uses[fn]),
              ",".join(hex(a) for a in sorted(imm_fn_uses[fn]))))
    # vtable 位 RTTI（仅 0x6f95/0x6f97/0x6f98 vtable 区；0x6f05/0x6f0a 代码 caller 不做 RTTI）
    vt_sites = sorted({x for v in f_xrefs.values() for x in v
                       if 0x6F950000 <= x < 0x6F9A0000})
    vt_names = {}
    for v in vt_sites:
        try:
            _a, _sig, nm = rtti_name(pe, v)
            vt_names[v] = nm
        except Exception as exc:  # noqa: BLE001
            vt_names[v] = "<err %s>" % exc
    emit("")
    emit("## [8] IMM32 消费体 vtable 位零桥 RTTI")
    for v in vt_sites:
        emit("  0x%08x -> %s" % (v, vt_names[v]))
    expect_cls = {".?AVCEditBox@@", ".?AVCGlueEditBoxWar3@@",
                  ".?AVCSlashChatBox@@", ".?AVCBattleNetChatEditBox@@",
                  ".?AVCChatEditBox@@"}
    ck("IMM32 消费体挂 5 个 EditBox 族类 vtable",
       set(vt_names.values()) == expect_cls)

    # ---------- [9] OsGui/Captions vtable 位 RTTI（raw d xrefs 结果中的 0x6f962xxx 位） ----------
    os_vt = {}
    for key in ("c_bodies", "d_consumers"):
        for tool, args, inn in raws[key]:
            if tool != "xrefs":
                continue
            for x in inn["normalized_result"]:
                xv = int(x, 16)
                if 0x6F960000 <= xv < 0x6F970000:
                    os_vt[xv] = int(args["address"], 16)
    os_names = {}
    for v, fnaddr in sorted(os_vt.items()):
        try:
            _a, _sig, nm = rtti_name(pe, v)
            os_names[v] = (nm, fnaddr)
        except Exception as exc:  # noqa: BLE001
            os_names[v] = ("<err %s>" % exc, fnaddr)
    emit("")
    emit("## [9] OsGui 带 GDI 绘制体 vtable 位零桥 RTTI")
    for v, (nm, fnaddr) in sorted(os_names.items()):
        emit("  0x%08x -> %s (fn %s)" % (v, nm, hex(fnaddr)))
    expect_os = {".?AVCOsImageButton@@", ".?AVCOsStaticText@@",
                 ".?AVCOsTextButton@@", ".?AVCOsStaticBox@@",
                 ".?AVCOsKeyChooser@@"}
    ck("OsGui 带挂 COs* 5 类 vtable",
       set(nm for nm, _ in os_names.values()) == expect_os)

    # ---------- [10] 带 contained：GxuFont 字形带零 GDI/IMM 引用 ----------
    in_gxu = [hex(a) for a in sorted(list(ghidra_sites) + list(byte_sites))
              if GXU_BAND[0] <= a < GXU_BAND[1]]
    ck("GxuFont/CGxFont 字形带 [0x6f0c0000,0x6f0e4000) 内 GDI/IMM 引用位 = 0 (%s)"
       % (in_gxu or "none"), len(in_gxu) == 0)
    # 带外分带清点
    bands = {
        "W32 captions/gamma/pixel 0x6f0e7xxx-0x6f0ebfxx": (0x6F0E7000, 0x6F0EC000),
        "IME edit 带体 0x6f0af-0x6f0b12": (0x6F0AF000, 0x6F0B2000),
        "第二泵 AssociateContext 0x6f153xxx": (0x6F153000, 0x6F154000),
        "OsGui 0x6f148-0x6f152x": (0x6F148000, 0x6F153000),
        "IMM/GDI thunk 块 0x6f772-0x6f773": (0x6F772000, 0x6F774000),
    }
    allcode = ghidra_sites
    for bname, (lo, hi) in bands.items():
        cnt = sum(1 for a in allcode if lo <= a < hi)
        emit("  带 %-46s Ghidra 位 %d" % (bname, cnt))
    outside = [hex(a) for a in sorted(allcode)
               if not any(lo <= a < hi for lo, hi in bands.values())]
    ck("Ghidra 位全部落入五带（外 %s）" % (outside or "none"), len(outside) == 0)

    # ---------- [11] 关键体标记核取（raw a 批量体 + raw c 体） ----------
    bodies = {}
    for tool, args, inn in raws["a_xrefs"]:
        if tool == "batch_decompile":
            for it in inn["normalized_result"]["items"]:
                bodies[it["address"]] = it.get("pseudocode") or it.get("pseudocode_text") or ""
    for tool, args, inn in raws["c_bodies"]:
        if tool == "procedure_pseudo_code":
            bodies[args["procedure"]] = inn["normalized_result"] if isinstance(
                inn["normalized_result"], str) else json.dumps(inn["normalized_result"])
    for tool, args, inn in raws["e_tail"]:
        if tool == "procedure_pseudo_code":
            bodies[args["procedure"]] = inn["normalized_result"] if isinstance(
                inn["normalized_result"], str) else json.dumps(inn["normalized_result"])
    ck("关键体在库 9 个（0x6f0cebd0/0x6f0d9360/0x6f0e2b10/0x6f0d6650/0x6f0d94f0/"
       "0x6f0dd110/0x6f0d76d0/0x6f0d7870/0x6f0da530）",
       all(a in bodies for a in ("0x6f0cebd0", "0x6f0d9360", "0x6f0e2b10",
                                 "0x6f0d6650", "0x6f0d94f0", "0x6f0dd110",
                                 "0x6f0d76d0", "0x6f0d7870", "0x6f0da530")))
    marks = {
        "0x6f0cebd0": ["_AUCGxFont_", "FUN_6f0da530"],
        "0x6f0d9360": ["IGxuFont.h", "FUN_6f0e2b10"],
        "0x6f0e2b10": ["IGxuFontGlyph.cpp", "0.015625"],
        "0x6f0dd110": ["GxuFontUtil.cpp"],
        "0x6f0d94f0": ["_AUCGxString_"],
        "0x6f0d76d0": ["DAT_6fbbd35c"],
        "0x6f0d6650": ["-1.0"],
        "0x6f0da530": ["FUN_6f0e1bd0"],
        "0x6f0e8c70": ["DrawCaptions", "TextOutW"],
        "0x6f0e8ee0": ["CreateFontA", "GetStockObject", "GetACP"],
        "0x6f1523c0": ["OsGui.cpp", "CreateDIBitmap"],
    }
    emit("")
    emit("## [11] 关键体标记")
    for addr, keys in marks.items():
        pc = bodies.get(addr, "")
        missing = [k for k in keys if k not in pc]
        ck("体 %s 标记 %s" % (addr, ",".join(keys)), len(missing) == 0)
    # DrawCaptions 串在二进制（.rdata 面，字面量含 \n）
    emit("")
    dc = pe.data.find(b"DrawCaptions\n\x00")
    ck('全文件 "DrawCaptions\\n" 字节存在（file_off %d）' % dc, dc >= 0)
    # 'truetype' 串死引用
    try:
        o = pe.off(0x6FA62EE4 - IMAGE_BASE)
        tt = pe.data[o:o + 9]
        ck("0x6fa62ee4 = 'truetype\\0'", tt == b"truetype\0")
        cnt = 0
        pos = 0
        pat = struct.pack("<I", 0x6FA62EE4)
        while True:
            p = blob.find(pat, pos)
            if p < 0:
                break
            pos = p + 1
            cnt += 1
        ck("'truetype' 串 .text abs32 引用 = 0（死串）", cnt == 0)
    except ValueError:
        ck("0x6fa62ee4 可读", False)

    # ---------- [12] CreateFontA 调用位形状（唯一 GDI 字体对象创建点） ----------
    emit("")
    cfa_sites = fn_by_name.get("CreateFontA", [])
    ck("CreateFontA 唯一代码引用体 = FUN_6f0e8ee0",
       cfa_sites == ["FUN_6f0e8ee0"])
    ck("TextOutW 唯一代码引用体 = FUN_6f0e8c70（DrawCaptions）",
       fn_by_name.get("TextOutW") == ["FUN_6f0e8c70"])
    gte = fn_by_name.get("GetTextExtentPoint32A", [])
    ck("GetTextExtentPoint32A 引用体全在 OsGui 带（0x6f14a500/0x6f14c1d0）",
       gte == ["FUN_6f14a500", "FUN_6f14c1d0"])

    # ---------- [13] IMM32 消费体函数 caller 形态（raw f） ----------
    emit("")
    emit("## [13] IMM32 消费体 caller 位（raw f xrefs）")
    for addr in sorted(f_xrefs):
        emit("  fn 0x%08x <- %s" % (addr,
              ",".join(hex(x) for x in f_xrefs[addr])))
    ce_vt = set(f_xrefs.get(0x6F0AF490, []))
    ce_vt |= set(f_xrefs.get(0x6F0B1120, []))
    ck("FUN_6f0af490/FUN_6f0b1120 挂 CEditBox vtable 槽 24/68（0x6f95bcbc 表）",
       {0x6F95BD1C, 0x6F95BDCC} <= ce_vt)

    # ---------- 投递清单 ----------
    emit("")
    emit("## 投递清单（job -> raw，sha256 前 12）")
    for key in RAWS:
        p = RAW / RAWS[key]
        h = hashlib.sha256(p.read_bytes()).hexdigest()
        emit("  raw %s %s" % (RAWS[key], h[:12]))
    jobs = sorted((ROOT / "evidence" / "jobs").glob("job-e128*.json"))
    for j in jobs:
        emit("  job %s" % j.name)

    # ---------- 结论 ----------
    emit("")
    emit("## 定案")
    emit("  栅格化路径 = 自有引擎（GxuFontUtil 族）。GDI32 25 + IMM32 9 全部引用位")
    emit("  落在三组非引擎面：W32 窗带（gamma/像素格式/BlizPlay DrawCaptions 启动字幕）、")
    emit("  OsGui 带（COs* Win32 控件族：COsTextButton/COsStaticText/COsStaticBox/")
    emit("  COsImageButton/COsKeyChooser，含 1bpp CreateDIBitmap 掩码 W32\\OsGui.cpp:0xf29）、")
    emit("  EditBox 族 IME 面（CEditBox/CGlueEditBoxWar3/CSlashChatBox/")
    emit("  CBattleNetChatEditBox/CChatEditBox vtable 槽 24=FUN_6f0af490、槽 68=FUN_6f0b1120）。")
    emit("  引擎 UI 文本链（CTextFrame vtable 槽 66→FUN_6f17f6e0→GxuFontUtil 带）")
    emit("  与字形带 5 函数零 GDI/IMM 引用；GetGlyphOutline*/ExtTextOut* 零静态导入；")
    emit("  GDI thunk 块 0x6f77303a..0x6f7730d1（25×FF25）全死；")
    emit("  IMM thunk 块 0x6f772adc..0x6f772b11（9×FF25）为 IMM32 唯一引用形态。")
    emit("")
    emit("## 断言")
    emit("  PASS %d / FAIL %d" % (n_pass[0], n_fail[0]))

    text = "\n".join(lines) + "\n"
    OUT.write_text(text, encoding="utf-8")
    print("PASS %d FAIL %d -> %s" % (n_pass[0], n_fail[0], OUT))
    if n_fail[0]:
        for l in lines:
            if l.startswith("  FAIL"):
                print(l)
        raise SystemExit(1)


if __name__ == "__main__":
    main()
