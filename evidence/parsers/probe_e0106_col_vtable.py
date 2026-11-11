#!/usr/bin/env python3
"""E-0106 子任务③（E-0056 遗留勘误复核）+ CGxDeviceOpenGl 虚表槽表（零桥本地线）。

三件事，全部以 Game.dll 文件字节为准：
  A. RTTI COL 的 TD/CHD 字段 VA vs RVA 形态复核——E-0056 事实⑤勘误候选称
     「本档 COL 的 TD/CHD 为 VA 形态，与 E-0004『存 RVA』记载相反」。
     本探针取四个 COL 案例（CGlueMgr 主表/vt2、CAdManager、CGxDeviceOpenGl），
     逐 dword 打印原始字节并做双解释实效判据：
       判据1（区间）：值是否落在 [image_base, image_base+映像上界) → VA 解释命中；
       判据2（区间）：值是否落在 [0, 映像上界) → RVA 解释候选；
       判据3（解引用实效）：按 VA 解释读 TypeDescriptor+8 名串 vs 按 RVA 解释读，
       哪种得到合法 `.?AV...@@` 名。仅 VA 解释给出合法名 = 字节级定案。
  B. 表头-4 COL 布局链（连带发现）：MSVC x86 标准排布 [COL 指针][槽0..N-1]，
     本区三张表连续验证——COL.offset 与 E-0004b ctor 写入（[this+0]=0x6f97c3f8、
     [this+0xb4]=0x6f97c4e0）精确对合，直接化解 E-0031「COL.offset 与 ctor 对调」
     矛盾与「0x6f97c508 六指针表无 RTTI」未决（=CAdManager 真表，6 槽）。
  C. CGxDeviceOpenGl vtable（0x6f95d960）逐槽 dump（.text 扫描），核对
     槽3=0x6f0e74e0（设备总装）/槽7=0x6f0e7750（gamma 设置），
     供视口栈 vt+4（槽1）apply 目标定位与 gamma 虚调方分析消费。

零桥纪律：纯 PE 头 + 文件字节读取，复用 parse_e0033_imports.Pe（不改共用文件）。
输出：evidence/summaries/e0106-col-vtable.txt（确定性，无时间戳，双跑同哈希）。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402

CORPUS = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone"
DLL = CORPUS / "Game.dll"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0106-col-vtable.txt"

EXPECT_SHA256 = ("e04d1716603c075eb0c8e1e21cf1093a"
                 "664adc5249efab396bfa08d7b09d0c3a")

# 已锚地址（在库证据引用，不新造）：
VTABLE_OGL = 0x6F95D960      # E-0056 事实⑤：45 槽，槽3=总装 槽7=gamma
COL_OGL = 0x6FA708F8         # E-0056 事实⑤
VTABLE_CGM = 0x6F97C3F8      # E-0004b/E-0031：57 槽真主表
IMAGE_BASE = 0x6F000000      # probe_e0056 同款断言基址

LINES = []


def emit(s=""):
    LINES.append(s)


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    raw = DLL.read_bytes()
    sha = hashlib.sha256(raw).hexdigest()
    assert sha == EXPECT_SHA256, "Game.dll sha256 不符: " + sha
    pe = Pe(DLL)
    assert pe.image_base == IMAGE_BASE, hex(pe.image_base)
    tva_rva, _tra, trs = pe.text_span()
    text_lo = IMAGE_BASE + tva_rva
    text_hi = text_lo + trs
    sec_top = 0
    for va, _roff, size in _sections(pe):
        sec_top = max(sec_top, va + size)
    image_lo, image_hi = IMAGE_BASE, IMAGE_BASE + sec_top

    def u32va(va):
        return struct.unpack_from("<I", pe.data, pe.off(va - IMAGE_BASE))[0]

    def cstrva(va):
        off = pe.off(va - IMAGE_BASE)
        e = pe.data.index(b"\0", off)
        return pe.data[off:e].decode("latin1")

    def in_text(v):
        return text_lo <= v < text_hi

    def form_verdict(v):
        va_hit = image_lo <= v < image_hi
        rva_hit = 0 <= v < sec_top
        return ("VA区间命中" if va_hit else "VA区间未命中",
                "RVA区间候选" if rva_hit else "RVA区间未命中")

    def td_names_both(td_raw):
        """判据3：VA 解释 = td_raw；RVA 解释 = image_base + td_raw。"""
        out = {}
        for tag, va in (("VA", td_raw), ("RVA", td_raw + IMAGE_BASE)):
            try:
                off = pe.off(va + 8 - IMAGE_BASE)
                e = pe.data.index(b"\0", off)
                s = pe.data[off:e].decode("latin1")
                out[tag] = s if s.startswith(".?A") else ("<非RTTI名>%r" % s[:24])
            except Exception as exc:
                out[tag] = "<读失败:%s>" % type(exc).__name__
        return out

    def dump_col(tag, col_va):
        emit("== %s COL@0x%08x ==" % (tag, col_va))
        o = pe.off(col_va - IMAGE_BASE)
        raw5 = pe.data[o:o + 20]
        emit("  原始 20B: " + raw5.hex())
        sig, offv, cd, td, chd = struct.unpack("<5I", raw5)
        emit("  signature=%d offset=0x%x cdOffset=0x%x" % (sig, offv, cd))
        for name, v in (("TD", td), ("CHD", chd)):
            vh, rh = form_verdict(v)
            emit("  %s =0x%08x  [%s | %s]  (值-image_base=0x%x)"
                 % (name, v, vh, rh, v - IMAGE_BASE))
        nm = td_names_both(td)
        emit("  TD+8 名串：VA解释=%s；RVA解释=%s" % (nm["VA"], nm["RVA"]))
        ok = nm["VA"].startswith(".?A") and not nm["RVA"].startswith(".?A")
        emit("  判据3：%s" % ("仅 VA 解释解析出合法 RTTI 名 → 该 COL 的 TD 存 VA（字节定案）"
                              if ok else "两解释可分性不足，需人工复核"))
        assert ok, "TD 形态判据未过 @0x%08x" % col_va
        emit()
        return sig, offv, cd, td, chd

    def dump_vtable_chain(tag, region_start, stop_hint):
        """按 [COL指针][槽0..N] 逐表走查（MSVC x86 标准排布），返回表清单。"""
        emit("== %s 区域走查（[COL][slots] 排布，起点 0x%08x）==" % (tag, region_start))
        tables = []
        va = region_start
        while va < stop_hint:
            colp = u32va(va)
            if in_text(colp) or not (image_lo <= colp < image_hi):
                emit("  0x%08x = 0x%08x（非 COL 指针，区域终止；内嵌数据=%r）"
                     % (va, colp, _ascii_prefix(va)))
                break
            o = pe.off(colp - IMAGE_BASE)
            sig, offv, cd, td, chd = struct.unpack("<5I", pe.data[o:o + 20])
            slots = []
            p = va + 4
            while in_text(u32va(p)):
                slots.append(u32va(p))
                p += 4
                assert len(slots) <= 256
            emit("  0x%08x: COL=0x%08x {off=0x%-3x td=0x%08x} -> 表@0x%08x 槽数=%d"
                 % (va, colp, offv, td, va + 4, len(slots)))
            tables.append((va, colp, offv, td, va + 4, len(slots)))
            va = p
        emit()
        return tables

    def _ascii_prefix(va):
        try:
            s = cstrva(va)
            return s[:40]
        except Exception:
            return "<不可读>"

    emit("# E-0106 子任务③：COL TD/CHD 形态字节复核 + 表头-4 COL 布局链 + CGxDeviceOpenGl vtable dump")
    emit("# 身份：Game.dll 长度=%d sha256=%s" % (len(raw), sha))
    emit("# PE：image_base=0x%08x .text=[0x%08x,0x%08x) 映像上界=0x%08x"
         % (pe.image_base, text_lo, text_hi, image_hi))
    emit("# 工具：parse_e0033_imports.Pe（在库），纯文件字节读取，零桥。")
    emit("# 判据：区间归属（VA/RVA）+ 双解释解引用实效（仅一种给出 .?AV 名）。")
    emit()

    # ── A/B. CGlueMgr 三表区域走查（E-0004 案例）+ 各 COL 字节 ──
    tables = dump_vtable_chain("CGlueMgr/CAdManager 表族", 0x6F97C3F4, 0x6F97C560)
    assert len(tables) == 3, tables
    (h1, c1, o1, t1, v1, n1) = tables[0]
    (h2, c2, o2, t2, v2, n2) = tables[1]
    (h3, c3, o3, t3, v3, n3) = tables[2]
    assert v1 == VTABLE_CGM and n1 == 57
    assert o1 == 0 and o2 == 0xB4 and t1 == t2  # 两表同 td：CGlueMgr 主表/vt2
    assert o3 == 0 and t3 != t1                  # CAdManager 独立 td
    dump_col("CGlueMgr 主表（E-0004 案例，表头@0x6f97c3f8 之前 -4）", c1)
    dump_col("CGlueMgr vt2（表头@0x6f97c4e0 之前 -4；ctor 写 [this+0xb4]）", c2)
    dump_col("CAdManager（表头@0x6f97c508 之前 -4）", c3)

    # ── A2. CGxDeviceOpenGl（E-0056 档案例）COL 字节复核 ──
    dump_col("CGxDeviceOpenGl（E-0056 档案例，表头@0x6f95d960 之前 -4）", COL_OGL)
    head4 = u32va(VTABLE_OGL - 4)
    assert head4 == COL_OGL, hex(head4)
    emit("  对合：CGxDeviceOpenGl 表头-4（0x6f95d95c）= 0x%08x = COL_OGL ✓（同款 -4 布局）"
         % head4)
    emit()

    # ── C. CGxDeviceOpenGl vtable 45 槽逐槽 dump ──
    emit("== CGxDeviceOpenGl vtable@0x6f95d960 逐槽 ==")
    slots = []
    va = VTABLE_OGL
    while in_text(u32va(va)):
        slots.append(u32va(va))
        va += 4
        assert len(slots) <= 256
    tail_str = _ascii_prefix(va)
    emit("  槽数=%d（E-0056 记载 45）" % len(slots))
    assert len(slots) == 45
    named = {3: "0x6f0e74e0 设备总装（E-0022）", 7: "0x6f0e7750 gamma 设置（E-0022/E-0056）"}
    for i, v in enumerate(slots):
        mark = named.get(i)
        emit("  槽%-3d (vt+0x%03x) = 0x%08x%s" % (i, i * 4, v, ("  <- " + mark) if mark else ""))
    emit("  表尾@0x%08x 起 = 内嵌 ASCII 串 %r（非 COL 指针；本表无『槽后 COL』）" % (va, tail_str))
    assert slots[3] == 0x6F0E74E0 and slots[7] == 0x6F0E7750
    emit("  槽3/槽7 与 E-0022/E-0056 在库记载对合：PASS")
    emit("  视口栈 vt+4=槽1（FUN_6f0e54f0 虚调 (*this)[1](idx)，E-0022 二轮伪码）目标=0x%08x"
         % slots[1])
    emit()

    # ── 结论面（自足）──
    emit("== 结论 ==")
    emit("1) 四案例（CGlueMgr 主表/vt2、CAdManager、CGxDeviceOpenGl）COL 的 TD/CHD 原始")
    emit("   字节均为 VA 形态（值=image_base+RVA；仅 VA 解释解引用出 .?AV 名串，")
    emit("   RVA 解释全部读失败或非 RTTI 名）。MSVC x86 RTTI 规范即 VA（x64 才是 RVA）。")
    emit("   crates/war3/src/rtti.rs read_locator 按 VA 直读实现（va_to_rva(td+8) 取名），")
    emit("   E-0031 已验证绿——产品化实现与字节一致。")
    emit("2) E-0004 案例（CGlueMgr）TD=0x6fb89eec/CHD=0x6fa80140 与 E-0031 记载一致；")
    emit("   『E-0004 存 RVA』在全库（docs/evidence、crates、evidence/）grep 仅命中")
    emit("   E-0056 自身勘误候选行——E-0004/e0004b 原文无 TD/CHD 形态记载，引证落空，")
    emit("   无可勘对象。E-0056 的 VA 形态字节结论本身正确（本探针四案例复核加强）。")
    emit("3) 连带发现（表头-4 COL 布局链，三表连续验证）：")
    emit("   0x6f97c3f4 COL(off=0,   CGlueMgr) -> 主表@0x6f97c3f8 57 槽（ctor [this+0]）")
    emit("   0x6f97c4dc COL(off=0xb4, CGlueMgr) -> vt2@0x6f97c4e0  9 槽（ctor [this+0xb4]）")
    emit("   0x6f97c504 COL(off=0,    CAdManager) -> 表@0x6f97c508 6 槽")
    emit("   CGxDeviceOpenGl 同款：0x6f95d95c COL -> 表@0x6f95d960 45 槽，槽后为内嵌")
    emit("   ASCII 串 'CGxDeviceOpenGL\\CGxDeviceOpenGl.cpp'（断言源路径，非 COL）。")
    emit("   → COL.offset 与 ctor 写入精确对合，E-0031『COL.offset 与 ctor 对调矛盾』")
    emit("   系表尾读位差所致：rtti.rs read_vtable 正向扫描把『下一张表的表头-4 COL』")
    emit("   当作本表表尾 COL（类归属靠 td 名偶合成立，offset 错配一格）。")
    emit("   → E-0031 勘误①（0x6f97c4e0 归 CAdManager）翻案：该表 COL off=0xb4+td=CGlueMgr，")
    emit("   即 CGlueMgr vt2 本尊；CAdManager 真表=0x6f97c508 六槽（E-0031 未决『0x6f97c508")
    emit("   六指针表无 RTTI』即此表，实有 RTTI@0x6fa801a0）。")
    emit("   本窗不动 e0031/e0004/e0004b 原文与 rtti.rs（他窗在途面）——勘误建议登记于此，")
    emit("   待后续窗按上述字节证据修订。")
    emit()
    emit("== 适用范围 ==")
    emit("静态文件字节（映像态 .rdata/.data/.text 判定）；不含运行时、不含 Storm.dll。")
    emit()
    emit("== 未决 ==")
    emit("视口栈槽1 目标体 0x%08x 反编译（e106b 桥 job）；CHD 内部" % slots[1])
    emit("BaseClassDescriptor 逐字段（沿 E-0031 未决）；CGxDeviceOpenGl 第二虚表")
    emit("0x6f95d754 区域（E-0056 未决）不在本探针范围。")

    OUT.write_text("\n".join(LINES) + "\n", encoding="utf-8", newline="\n")
    print("sha256:", hashlib.sha256(OUT.read_bytes()).hexdigest())


def _sections(pe):
    """[(va_rva, raw_off, vsize|rsize)] 逐节，映像上界用。"""
    d = pe.data
    dos = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, dos + 6)[0]
    opt_size = struct.unpack_from("<H", d, dos + 0x14)[0]
    sec0 = dos + 0x18 + opt_size
    out = []
    for i in range(nsec):
        base = sec0 + 40 * i
        vsize, va, rsize, roff = struct.unpack_from("<4I", d, base + 8)
        out.append((va, roff, vsize or rsize))
    return out


if __name__ == "__main__":
    main()
