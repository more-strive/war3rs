#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313j_fhdrv_ev2_static.py — E-0313 增补（INPUT-FHDRV-EV2）静态取证探针（零桥 capstone 纯字节读）

FHDRV-EV4（R188，f2d0c8ea）§G 沿留五件清账定谳：
  §0 目标身份：Game.dll sha256 与节表
  §1 ①接口表身份与 slot96/104 逐帧驱动体（选圈/世界渲染归属边界定谳）：
     CSelectable/CItem/CDestructable/CUnit RTTI 与 slot96/104，全 .text slot104 10 站
     与 slot96 41 站穷尽分拣，世界每帧主链 CWorldFrameWar3::slot11 -> FUN_6f368e90 ->
     三实体同步体（Unit/Destructable/Item）
  §2 ②FUN_6f372590 读取方与 hover 事件序、FUN_6f210b30 体级勘误、0x6f35edb0 唯一站宿主：
     CSelectMode::slot9/slot10、四事件类 RTTI（0x1a0065/66/67/6a）、三模式 slot3 跳表、
     CTrackable::slot3/OnTrack（FUN_6f210b30 -> 0x80208）、0x6f35edb0 唯一 E8 站
  §3 ③vt 0x6f956574 类身份与 slot46/48 覆写全普查：
     CMouseEvent RTTI/2 槽、0x3f000000=0.5f 勘正、FUN_6f097310/FUN_6f097f10、
     157 张 CFrame 族 vtable 的 slot46（4 种）与 slot48（2 种，CScrollFrame 唯一实装）
  §4 ④0x6fb66308 镜像域全字段（13 dword = 52 B 静态 CMouseEvent）：
     .data 初值、CRT atexit 0x6f943b00、唯一写方 FUN_6f09bc10（ca 臂）、唯一传址 FUN_6f09be30、
     FUN_6f058560 + FUN_6f78a2d0（0.8f/0.6f）全字段对拍
  §5 ⑤FUN_6f36ec40 result==1/2/else 业务名与三路实体分流（字节级＋在库伪码对拍）：
     FUN_6f3655d0 返回值尾段 {0,1,2} 字节钉定、FUN_6f1fdaa0('+wgh')/FUN_6f1d5020('+trk')
     栈槽复用勘正、三路事件分流与 [wf+0x1c4] 静默清旧门

用法：
  python -I evidence/parsers/probe_e0313j_fhdrv_ev2_static.py [--write | --check]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313j-fhdrv-ev2-static.txt（双跑同哈希）。
  --check 校验当前生成文本与已落盘摘要逐字节一致。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313j-fhdrv-ev2-static.txt")


def main():
    img = PeImage(GAME)
    checks = []
    lines = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    tsec = [s for s in img.secs if s[0] == ".text"][0]
    rsec = [s for s in img.secs if s[0] == ".rdata"][0]
    dsec = [s for s in img.secs if s[0] == ".data"][0]
    tname, tva, tvsz, traw, trsz = tsec
    td = img.data[traw:traw + trsz]

    def rd(va, n):
        off = img.va2off(va)
        if off is None:
            return None
        return img.data[off:off + n]

    def u32(va):
        b = rd(va, 4)
        return None if b is None or len(b) < 4 else struct.unpack_from("<I", b, 0)[0]

    def f32(va):
        b = rd(va, 4)
        return None if b is None or len(b) < 4 else struct.unpack_from("<f", b, 0)[0]

    def cstr(va, maxn=128):
        b = rd(va, maxn)
        if not b:
            return None
        i = b.find(b"\x00")
        return None if i < 0 else b[:i].decode("ascii", errors="replace")

    def is_text(va):
        return va is not None and (tva <= va < tva + tvsz)

    def rtti_of_vt(vt):
        col = u32(vt - 4)
        if not col or not (rsec[1] <= col < rsec[1] + rsec[2]):
            return None
        if u32(col) != 0:
            return None
        td_va = u32(col + 12)
        if not td_va or not (dsec[1] <= td_va < dsec[1] + dsec[2]):
            return None
        return (col, td_va, cstr(td_va + 8, 96))

    def vt_slot_count(vt):
        n = 0
        while is_text(u32(vt + n * 4)):
            n += 1
        return n

    def find_all_sec(pat, sec):
        _, sva, _, sraw, srsz = sec
        buf = img.data[sraw:sraw + srsz]
        out = []
        j = buf.find(pat, 0)
        while j >= 0:
            out.append(sva + j)
            j = buf.find(pat, j + 1)
        return out

    def e8_sites(target):
        out = []
        n = len(td) - 5
        i = 0
        while i < n:
            if td[i] == 0xE8:
                rel = struct.unpack_from("<i", td, i + 1)[0]
                if ((tva + i + 5 + rel) & 0xFFFFFFFF) == target:
                    out.append(tva + i)
            i += 1
        return out

    def back_prologue(va, maxb=0x2000):
        off = img.va2off(va)
        for d in range(0, maxb):
            p = va - d
            po = off - d
            if img.data[po - 1] == 0xCC and img.data[po] != 0xCC:
                if img.data[po:po + 3] == b"\x55\x8b\xec" or (p & 0xF) == 0:
                    return p
        return None

    def disasm_body(fn, maxn=0x1000, stop_at_ret=False):
        off = img.va2off(fn)
        out = []
        for ins in img.md.disasm(img.data[off:off + maxn], fn):
            if ins.mnemonic == "int3":
                break
            out.append(ins)
            if stop_at_ret and ins.mnemonic == "ret":
                break
        return out

    def disasm_range(va, end_va):
        off = img.va2off(va)
        out = []
        for ins in img.md.disasm(img.data[off:off + (end_va - va)], va):
            out.append(ins)
            if ins.address + ins.size >= end_va:
                break
        return out

    def fmt_ins(ins):
        return "  0x%08x  %-22s %s %s" % (ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str)

    def scan_vt_calls(disp):
        dbytes = struct.pack("<I", disp)
        sites = []
        j = td.find(dbytes, 0)
        while j >= 0:
            if j >= 2 and td[j - 2] == 0xFF and (td[j - 1] & 0xC0) == 0x80 and ((td[j - 1] >> 3) & 7) in (2, 4):
                va = tva + j - 2
                ins = next(img.md.disasm(td[j - 2:j + 10], va), None)
                if ins and ins.mnemonic in ("call", "jmp") and ("+ 0x%x]" % disp) in ins.op_str:
                    sites.append((va, back_prologue(va), "%s %s" % (ins.mnemonic, ins.op_str)))
            if j >= 3 and td[j - 3] == 0xFF and td[j - 2] in (0x94, 0xA4):
                va = tva + j - 3
                ins = next(img.md.disasm(td[j - 3:j + 10], va), None)
                if ins and ins.mnemonic in ("call", "jmp") and ("+ 0x%x]" % disp) in ins.op_str:
                    sites.append((va, back_prologue(va), "%s %s" % (ins.mnemonic, ins.op_str)))
            j = td.find(dbytes, j + 1)
        return sites

    def read_4cc_getter(fn):
        b = rd(fn, 6)
        if b and b[0] == 0xB8 and b[5] == 0xC3:
            v = struct.unpack_from("<I", b, 1)[0]
            return v, struct.pack("<I", v).decode("ascii", errors="replace")
        return None, None

    # =========================================================================
    # §0 目标身份
    # =========================================================================
    lines.append("== E-0313 增补（INPUT-FHDRV-EV2）静态探针：FHDRV-EV4 R188 沿留五件定谳 ==")
    lines.append("")
    lines.append("== §0 目标身份 ==")
    sha_ok = img.sha256 == EXPECTED_GAME_SHA256
    chk("game_dll_sha256", sha_ok, img.sha256)
    lines.append("Game.dll sha256 = %s" % img.sha256)
    for sec in (tsec, rsec, dsec):
        lines.append("%s va=0x%08x vsz=0x%x raw=0x%x rsz=0x%x" % sec)

    # =========================================================================
    # §1 ①接口表身份与 slot96/104 逐帧驱动体（选圈/世界渲染归属边界）
    # =========================================================================
    lines.append("")
    lines.append("== §1 ①CSelectable 族虚表身份与 slot96(+0x180)/slot104(+0x1a0) 逐帧驱动链 ==")

    vt_specs = [
        (0x6fa4a118, ".?AVCSelectable@@", 107, 0x6f637630, 0x6f637730),
        (0x6fa4a2ec, ".?AVCItem@@", 110, 0x6f637630, 0x6f637730),
        (0x6fa4ffbc, ".?AVCDestructable@@", 109, 0x6f637630, 0x6f637730),
        (0x6fa4a704, ".?AVCUnit@@", 118, 0x6f67a920, 0x6f680050),
    ]
    for vt, exp_name, exp_slots, exp_s96, exp_s104 in vt_specs:
        r = rtti_of_vt(vt)
        sc = vt_slot_count(vt)
        s96 = u32(vt + 96 * 4)
        s104 = u32(vt + 104 * 4)
        chk("vt_%08x_rtti" % vt, r is not None and r[2] == exp_name, str(r))
        chk("vt_%08x_slots" % vt, sc == exp_slots, str(sc))
        chk("vt_%08x_s96_s104" % vt, s96 == exp_s96 and s104 == exp_s104,
            "s96=0x%08x s104=0x%08x" % (s96, s104))
        lines.append("vt=0x%08x slots=%d COL=0x%08x TD=0x%08x RTTI=%s slot96=0x%08x slot104=0x%08x" % (
            vt, sc, r[0], r[1], r[2], s96, s104))

    # Verify R188 "ItemShadowFile" is the adjacent .rdata string right at CItem vtable end (0x6fa4a4a4)
    citem_tail_str = cstr(0x6fa4a4a4, 32)
    chk("citem_tail_adj_str", citem_tail_str == "ItemShadowFile", str(citem_tail_str))
    lines.append("CItem 虚表末 0x6fa4a4a4 紧邻串 @0x6fa4a4a4 = %r（非表名；RTTI 证表名为 .?AVCItem@@）" % citem_tail_str)

    for fn, exp_refs in [
        (0x6f637630, [0x6fa4a298, 0x6fa4a46c, 0x6fa5013c]),
        (0x6f637730, [0x6fa4a2b8, 0x6fa4a48c, 0x6fa5015c]),
        (0x6f67a920, [0x6fa4a884]),
        (0x6f680050, [0x6fa4a8a4]),
    ]:
        hits = find_all_sec(struct.pack("<I", fn), rsec)
        chk("rdata_refs_%08x" % fn, hits == exp_refs, str([hex(x) for x in hits]))
        lines.append("  .rdata 引用 0x%08x 恰 %d 站：%s" % (fn, len(hits), " ".join("0x%08x" % x for x in hits)))

    # slot96/slot104 bodies summary
    b_637630 = disasm_body(0x6f637630)
    b_637730 = disasm_body(0x6f637730)
    b_67a920 = disasm_body(0x6f67a920)
    b_680050 = disasm_body(0x6f680050)
    chk("len_6f637630", b_637630[-1].address + b_637630[-1].size - 0x6f637630 == 58)
    chk("len_6f637730", b_637730[-1].address + b_637730[-1].size - 0x6f637730 == 205)
    chk("len_6f67a920", b_67a920[-1].address + b_67a920[-1].size - 0x6f67a920 == 564)
    chk("len_6f680050", b_680050[-1].address + b_680050[-1].size - 0x6f680050 == 457)
    lines.append("体界钉定：")
    lines.append("  CSelectable::slot96  FUN_6f637630 = [0x6f637630, 0x6f63766a) 58 B（ret 0x28＝10 栈参 SetPosition；调 0x6f635de0 后连调 [vt+0x1a0] @0x6f63765f）")
    lines.append("  CSelectable::slot104 FUN_6f637730 = [0x6f637730, 0x6f6377fd) 205 B（+0x44/+0x48 双圈槽→vt+0xe0→GEAR 0x6f02a2f0→0x6f76f520/540）")
    lines.append("  CUnit::slot96        FUN_6f67a920 = [0x6f67a920, 0x6f67ab54) 564 B（ret 0x28＝10 栈参；两调 [vt+0x1a0] @0x6f67aa5f/0x6f67aa76）")
    lines.append("  CUnit::slot104       FUN_6f680050 = [0x6f680050, 0x6f680219) 457 B（+0x44/+0x278/+0x48 三圈槽→0x6f669ca0/vt+0xe8→0x6f76f520/540/4e0）")

    # All slot104 (+0x1a0) call sites in .text
    s104_sites = scan_vt_calls(0x1a0)
    chk("slot104_total_10", len(s104_sites) == 10, str(len(s104_sites)))
    s104_vas = [x[0] for x in s104_sites]
    exp_s104_vas = [
        0x6f0ee999, 0x6f0eecca, 0x6f0eee3b,
        0x6f36fc69, 0x6f37026b, 0x6f370a65,
        0x6f470a9e,
        0x6f63765f, 0x6f67aa5f, 0x6f67aa76,
    ]
    chk("slot104_exact_10_vas", s104_vas == exp_s104_vas, str([hex(x) for x in s104_vas]))
    lines.append("全 .text call/jmp [reg+0x1a0]（slot104）恰 10 站分拣：")
    s104_roles = {
        0x6f0ee999: "异类：D3D8 COM 接口 [ebx+0x584]（2 栈参）",
        0x6f0eecca: "异类：D3D8 COM 接口 [edi+0x584]（2 栈参）",
        0x6f0eee3b: "异类：D3D8 COM 接口 [edi+0x584]（2 栈参）",
        0x6f36fc69: "世界同步体：CDestructable 同步 FUN_6f36f950",
        0x6f37026b: "世界同步体：CItem 同步 FUN_6f370160",
        0x6f370a65: "世界同步体：CUnit 同步 FUN_6f370920",
        0x6f470a9e: "异类：CAbility 链对象（返 bool 测 test eax,eax）",
        0x6f63765f: "slot96 自调：CSelectable::slot96 FUN_6f637630",
        0x6f67aa5f: "slot96 自调：CUnit::slot96 FUN_6f67a920 #1",
        0x6f67aa76: "slot96 自调：CUnit::slot96 FUN_6f67a920 #2",
    }
    for va, h, txt in s104_sites:
        lines.append("  0x%08x (宿主 0x%08x): %-28s | %s" % (va, h, txt, s104_roles[va]))

    # Upstream chain: CWorldFrameWar3::slot11 (0x6f368480) -> FUN_6f368e90 -> 3 wrappers -> 3 syncs
    c_8e90 = e8_sites(0x6f368e90)
    chk("e8_6f368e90_exact_1", c_8e90 == [0x6f36884c], str([hex(x) for x in c_8e90]))
    chk("6f36884c_in_wf_slot11", back_prologue(0x6f36884c) == 0x6f368480)
    wf_slot11_rdata = find_all_sec(struct.pack("<I", 0x6f368480), rsec)
    chk("wf_slot11_vt_anchor", wf_slot11_rdata == [0x6f98dcfc], str([hex(x) for x in wf_slot11_rdata]))

    # Verify 3 sync callers & 5 4CC registrations in FUN_6f368e90
    c_f950 = e8_sites(0x6f36f950)
    c_0160 = e8_sites(0x6f370160)
    c_0920 = e8_sites(0x6f370920)
    chk("sync_destr_callers", c_f950 == [0x6f361480, 0x6f362903], str([hex(x) for x in c_f950]))
    chk("sync_item_callers", c_0160 == [0x6f361575, 0x6f366d63], str([hex(x) for x in c_0160]))
    chk("sync_unit_callers", c_0920 == [0x6f361649, 0x6f36f2c3], str([hex(x) for x in c_0920]))

    # Verify FUN_6f368e90 calls 0x6f36f2c0 (Unit), 0x6f362900 (Destr), 0x6f366d60 (Item)
    chk("8e90_calls_unit_wrap", e8_sites(0x6f36f2c0) == [0x6f3691db])
    chk("8e90_calls_destr_wrap", e8_sites(0x6f362900) == [0x6f3691fe])
    chk("8e90_calls_item_wrap", e8_sites(0x6f366d60) == [0x6f36924e])
    lines.append("逐帧主链定谳（世界渲染/帧宿主 slot11 域，非 slot10 输入域）：")
    lines.append("  CWorldFrameWar3::slot11 FUN_6f368480 (vt 0x6f98dcd0[11]@0x6f98dcfc)")
    lines.append("    -> @0x6f36884c (唯一 E8) FUN_6f368e90（场景对象批量同步主循环，5 路 4CC 分拣入 [wf+0x5a4..+0x5f8] 六待刷数组，循环完毕清零）")
    fourcc_specs = [
        (0x6f6a4440, 0x2b773364, "CDestructable"),
        (0x6f667470, 0x2b773375, "CUnit"),
        (0x6f63a8d0, 0x6974656d, "CItem"),
        (0x6f6bb1a0, 0x2b454950, "PIE+ (CEffectImagePos)"),
        (0x6f6bd090, 0x2b776768, "CGhostImage"),
    ]
    for fn, exp_v, label in fourcc_specs:
        v, s = read_4cc_getter(fn)
        chk("4cc_%08x" % fn, v == exp_v, "0x%x" % (v or 0))
        lines.append("      4CC getter 0x%08x -> 0x%08x (%s) [%s]" % (fn, v, s, label))
    lines.append("    -> [wf+0x5a4/+0x5a8] Unit 队  @0x6f3691db 0x6f36f2c0 -> @0x6f36f2c3 FUN_6f370920 -> @0x6f370a65 [vt+0x1a0] (CUnit::slot104)")
    lines.append("    -> [wf+0x5b4/+0x5b8] Destr 队 @0x6f3691fe 0x6f362900 -> @0x6f362903 FUN_6f36f950 -> @0x6f36fc69 [vt+0x1a0] (CDestructable::slot104)")
    lines.append("    -> [wf+0x5c4/+0x5c8] Item 队  @0x6f36924e 0x6f366d60 -> @0x6f366d63 FUN_6f370160 -> @0x6f37026b [vt+0x1a0] (CItem::slot104)")
    lines.append("  事件/位置变更旁路：")
    lines.append("    Unit:  0x6f358580 -> 0x6f361590 -> @0x6f361649 FUN_6f370920（触发源含 CUnit::slot96/16/107、CGhostImage、金矿/重生能力）")
    lines.append("    Destr: 0x6f3584e0 -> 0x6f3613d0 -> @0x6f361480 FUN_6f36f950（触发源含 0x6f6a3650 创建/复活链）")
    lines.append("    Item:  0x6f358520 -> 0x6f361510 -> @0x6f361575 FUN_6f370160（触发源 CItem::slot107 0x6f63b4e0）")

    # All slot96 (+0x180) call sites in .text
    s96_sites = scan_vt_calls(0x180)
    chk("slot96_total_41", len(s96_sites) == 41, str(len(s96_sites)))
    s96_non_sel = {0x6f46e2eb, 0x6f756fca}
    chk("slot96_non_sel_present", s96_non_sel.issubset({x[0] for x in s96_sites}))
    lines.append("全 .text call/jmp [reg+0x180]（slot96）恰 41 站：39 站为 10 栈参 CSelectable/CUnit::SetPosition，2 站为异类（0x6f46e2eb 3 参 CAbility +0x17c==0x2b 门；0x6f756fca 1 参）")

    # =========================================================================
    # §2 ②FUN_6f372590 读取方与 hover 事件序、FUN_6f210b30 勘误、0x6f35edb0 宿主
    # =========================================================================
    lines.append("")
    lines.append("== §2 ②FUN_6f372590 读取方与 hover 事件序、FUN_6f210b30 体级、0x6f35edb0 宿主 ==")

    r2590 = find_all_sec(struct.pack("<I", 0x6f372590), rsec)
    chk("6f372590_rdata_exact_1", r2590 == [0x6f98e110], str([hex(x) for x in r2590]))
    r_selmode = rtti_of_vt(0x6f98e0ec)
    chk("cselectmode_rtti", r_selmode is not None and r_selmode[2] == ".?AVCSelectMode@@")
    chk("cselectmode_slot9_slot10",
        u32(0x6f98e0ec + 9 * 4) == 0x6f372590 and u32(0x6f98e0ec + 10 * 4) == 0x6f373400)
    lines.append("FUN_6f372590 读取方：.rdata 唯一站 0x6f98e110 ＝ .?AVCSelectMode@@ (vt=0x6f98e0ec, 11 槽) slot9 (+0x24) 模式激活回调")
    lines.append("  对称注销槽：CSelectMode::slot10 (+0x28) ＝ FUN_6f373400（230 B，调用 0x6f056e00 注销 wf 上 0x1a0066/0x1a0067）")
    lines.append("  FUN_6f372590（142 B）全序：FUN_6f34f3a0(0,0)→[bar+0x90]=1＋bar->vt+0x68→FUN_6f362120→[wf+0x1c0] 门（0x6f369810 / 0x6f36d230+0x6f36c240）→wf->vt+8 注册 0x1a0066/0x1a0067（@0x6f3725fa/0x6f37260c）→call FUN_6f36f210（@0x6f372611，按缓存鼠标坐标重跑拾取）→ret 1")

    # Four event class RTTIs
    ev_vts = [
        (0x6f98ddf8, ".?AVCGhostSpriteClickEvent@@", "0x6f35edb0 (0x1a0065)"),
        (0x6f98de04, ".?AVCSpriteTrackEvent@@", "0x6f35eea0 (0x1a0066)"),
        (0x6f98de10, ".?AVCGhostSpriteTrackEvent@@", "0x6f35ee00 (0x1a0067)"),
        (0x6f98de1c, ".?AVCTrackableTrackEvent@@", "0x6f35ef60 (0x1a006a)"),
    ]
    lines.append("四事件类 RTTI 钉定（连排 vt，各由对应 ctor 写 [ecx]）：")
    for vt, exp_name, src in ev_vts:
        r = rtti_of_vt(vt)
        chk("ev_vt_%08x" % vt, r is not None and r[2] == exp_name, str(r))
        lines.append("  vt=0x%08x COL=0x%08x TD=0x%08x RTTI=%-30s | ctor %s" % (vt, r[0], r[1], r[2], src))

    # Verify ctor vt writes
    chk("ctor_edb0_vt", u32(0x6f35edec + 2) == 0x6f98ddf8)
    chk("ctor_eea0_vt", u32(0x6f35eedc + 2) == 0x6f98de04)
    chk("ctor_ee00_vt", u32(0x6f35ee3a + 2) == 0x6f98de10)
    chk("ctor_ef60_vt", u32(0x6f35ef9a + 2) == 0x6f98de1c)

    # Hover event (0x1a0066/0x1a0067/0x1a006a) registration/consumption order
    imm_66 = find_all_sec(struct.pack("<I", 0x1a0066), tsec)
    imm_67 = find_all_sec(struct.pack("<I", 0x1a0067), tsec)
    imm_6a = find_all_sec(struct.pack("<I", 0x1a006a), tsec)
    chk("imm_1a0066_13", len(imm_66) == 13, str(len(imm_66)))
    chk("imm_1a0067_12", len(imm_67) == 12, str(len(imm_67)))
    chk("imm_1a006a_2", len(imm_6a) == 2, str(len(imm_6a)))

    # Mode slot3 jump tables for 0x1a0066/0x1a0067
    sel_jt = [u32(0x6f3757ec + i * 4) for i in range(5)]
    tgt_jt = [u32(0x6f3a0a80 + i * 4) for i in range(4)]
    bld_jt = [u32(0x6f3c2cfc + i * 4) for i in range(4)]
    chk("sel_slot3_jt", sel_jt == [0x6f37579d, 0x6f3757aa, 0x6f375783, 0x6f375790, 0x6f3757b7])
    chk("tgt_slot3_jt", tgt_jt == [0x6f3a0a37, 0x6f3a0a49, 0x6f3a0a52, 0x6f3a0a40])
    chk("bld_slot3_jt", bld_jt == [0x6f3c2cbe, 0x6f3c2cc7, 0x6f3c2cd0, 0x6f3c2cb5])
    lines.append("hover 事件序（0x1a0066 恰 13 站 / 0x1a0067 恰 12 站 / 0x1a006a 恰 2 站）：")
    lines.append("  注册/注销对称对（均挂 CWorldFrameWar3 [CGameUI+0x3bc] 事件表）：")
    lines.append("    1. CGameUI ctor 0x6f349fa0 (@0x6f34b6af/ca)：初始为 CSelectMode ([+0x214]) 注册 0x1a0066/0x1a0067，再调 FUN_6f356ac0 激活")
    lines.append("    2. CSelectMode (vt 0x6f98e0ec)：slot9 FUN_6f372590 注册＋重拾取 / slot10 FUN_6f373400 注销；slot3 跳表 0x6f3757ec：0x1a0066→0x6f3775c0、0x1a0067→0x6f375a60")
    lines.append("    3. CTargetMode (vt 0x6f98be80)：slot9 0x6f38c070 (@0x6f38c4a3/bf 兼写 [wf+0x1c4]=1) 注册 / slot10 0x6f390c40 (@0x6f390c64/71) 注销；slot3 跳表 0x6f3a0a80：0x1a0066→0x6f3a5e40、0x1a0067→0x6f3a1620")
    lines.append("    4. CBuildMode  (vt 0x6f99556c)：激活子体 0x6f3c33e0 (@0x6f3c3445/62) 注册 / slot9 0x6f3c2a90 (@0x6f3c2b59/6a) 注销；slot3 跳表 0x6f3c2cfc：0x1a0066→0x6f3c3210、0x1a0067→0x6f3c2e80")
    lines.append("  发送方：①FUN_6f36ec40（每帧/重拾取变更时：旧离场 [+0x34]=0 先于新入场 [+0x34]=1，按实体型发 0x1a0066/0x1a0067 经 wf->slot4 或 0x1a006a 经 FUN_6f210b30）；②FUN_6f36c240（清当前 hover 并发离场 0x1a0066 [+0x34]=0，@0x6f36c28e/a7/f3）")

    # FUN_6f210b30 body & refutation of "ctor D"
    b_210b30 = disasm_body(0x6f210b30)
    chk("len_6f210b30", b_210b30[-1].address + b_210b30[-1].size - 0x6f210b30 == 127)
    c_210b30 = e8_sites(0x6f210b30)
    chk("e8_6f210b30_2", c_210b30 == [0x6f222712, 0x6f36f0f4], str([hex(x) for x in c_210b30]))
    r_trk = rtti_of_vt(0x6f971318)
    chk("ctrackable_vt_slot3",
        r_trk is not None and r_trk[2] == ".?AVCTrackable@@" and u32(0x6f971318 + 3 * 4) == 0x6f2226f0)
    r_cevt = rtti_of_vt(0x6f952160)
    chk("cevent_rtti", r_cevt is not None and r_cevt[2] == ".?AVCEvent@@")
    chk("210b30_push_80208", rd(0x6f210b61, 5) == b"\x68\x08\x02\x08\x00")
    chk("210b30_cevent_vt", rd(0x6f210b76, 7) == b"\xc7\x45\xe4\x60\x21\x95\x6f")
    chk("210b30_slot4_fire", rd(0x6f210b9a, 3) == b"\xff\x50\x10")
    lines.append("FUN_6f210b30（127 B）体级定谳（勘误：非 R188 所记「事件 ctor D」，实为 CTrackable::OnTrack 事件转发器）：")
    lines.append("  全镜像 E8 恰 2 站：0x6f36f0f4 (FUN_6f36ec40 经 ctor C 0x6f35ef60 构造 0x1a006a 后直调) / 0x6f222712 (CTrackable::slot3 FUN_6f2226f0, vt 0x6f971318[3] 遇 tag 0x1a006a 分派)")
    lines.append("  体全序：cmp [arg0+0x34],0（入场门 @0x6f210b5b）==0 退→push 0x80208; call 0x6f0566d0（订阅门 @0x6f210b61/66）==0 退→构造栈 CEvent（vt=0x6f952160 .?AVCEvent@@, +4=0, +8=0x80208=EVENT_GAME_TRACKABLE_TRACK, +0xc=0）→call [this_vt+0x10]（slot4 fire @0x6f210b9a）→ret 4")
    for ins in b_210b30:
        lines.append(fmt_ins(ins))

    # 0x6f35edb0 unique E8 host
    b_edb0 = disasm_body(0x6f35edb0)
    chk("len_6f35edb0", b_edb0[-1].address + b_edb0[-1].size - 0x6f35edb0 == 70)
    c_edb0 = e8_sites(0x6f35edb0)
    chk("e8_6f35edb0_exact_1", c_edb0 == [0x6f367f6e], str([hex(x) for x in c_edb0]))
    chk("6f367f6e_in_wf_slot14", back_prologue(0x6f367f6e) == 0x6f367c70)
    lines.append("泛用事件 ctor 0x6f35edb0（70 B）：全镜像 E8 恰 1 站 = 0x6f367f6e ∈ CWorldFrameWar3::slot14 FUN_6f367c70（0x1a0065 CGhostSpriteClickEvent 构造臂；E-0335 增补三互证）")

    # =========================================================================
    # §3 ③vt 0x6f956574 类身份与 slot46/48 覆写全普查
    # =========================================================================
    lines.append("")
    lines.append("== §3 ③vt 0x6f956574 (CMouseEvent) 与 CFrame 族 slot46/slot48 全普查 ==")

    r_mev = rtti_of_vt(0x6f956574)
    r_ref = rtti_of_vt(0x6f95214c)
    chk("cmouseevent_rtti", r_mev is not None and r_mev[2] == ".?AVCMouseEvent@@")
    chk("trefcnt_rtti", r_ref is not None and r_ref[2] == ".?AVTRefCnt@@")
    chk("cmouseevent_2_slots", vt_slot_count(0x6f956574) == 2 and u32(0x6f956574) == 0x6f031fb0 and u32(0x6f956578) == 0x6f058930)
    chk("cmouseevent_0_5f_bits", u32(0x6f099748 + 3) == 0x3f000000 and u32(0x6f09974f + 3) == 0x3f000000)
    lines.append("vt 0x6f956574：COL=0x%08x TD=0x%08x RTTI=%s，恰 2 槽：slot0=0x6f031fb0 / slot1=0x6f058930（scalar deleting dtor，复位 vt=0x6f95214c .?AVTRefCnt@@）" % r_mev)
    lines.append("  勘正（R188 §D）：FUN_6f0996e0 @0x6f099748/4f 写入 [ebp-0x1c]/[ebp-0x20] 的 0x3f000000 ＝ IEEE f32 0.5f（非 R188 所记 1.0f；同见 CMouseEvent 默认构造 FUN_6f097220）")

    b_7310 = disasm_body(0x6f097310)
    b_7f10 = disasm_body(0x6f097f10)
    chk("len_6f097310", b_7310[-1].address + b_7310[-1].size - 0x6f097310 == 86)
    chk("len_6f097f10", b_7f10[-1].address + b_7f10[-1].size - 0x6f097f10 == 56)
    lines.append("  FUN_6f097310（86 B）：12 dword (0x30 B) 布局输出结构体清零")
    lines.append("  FUN_6f097f10（56 B）：CMouseEvent::operator=（拷贝 +0x04..+0x30 全部 12 dword，保持 +0x00 vt 不变，ret 4）")

    # Exhaustive CFrame family slot46/48 census across all 157 vtables with slot9=0x6f099210
    s9_hits = find_all_sec(struct.pack("<I", 0x6f099210), rsec)
    chk("cframe_family_157_vts", len(s9_hits) == 157, str(len(s9_hits)))
    s46_map, s48_map = {}, {}
    for h in s9_hits:
        vt = h - 9 * 4
        r = rtti_of_vt(vt)
        cls = r[2] if r else "no_rtti@0x%08x" % vt
        s46_map.setdefault(u32(vt + 46 * 4), []).append((vt, cls))
        s48_map.setdefault(u32(vt + 48 * 4), []).append((vt, cls))

    chk("slot46_4_impls",
        len(s46_map) == 4 and len(s46_map.get(0x6f0a20f0, [])) == 154
        and len(s46_map.get(0x6f09b950, [])) == 1
        and len(s46_map.get(0x6f2d72d0, [])) == 1
        and len(s46_map.get(0x6f3a2c80, [])) == 1)
    chk("slot48_2_impls",
        len(s48_map) == 2 and len(s48_map.get(0x6f09b940, [])) == 156
        and len(s48_map.get(0x6f0a3d00, [])) == 1)

    lines.append("CFrame 族 157 张虚表（slot9=0x6f099210）slot46/slot48 穷尽普查：")
    lines.append("  slot46 (+0xb8) 恰 4 种实现：")
    lines.append("    0x6f0a20f0 (154 张，CFrame 基体 374 B，EV2 §A 已档)")
    lines.append("    0x6f09b950 (1 张，CLayer 0x6f95a5c0)：5 B `xor eax,eax; ret 8`（恒返 0）")
    lines.append("    0x6f2d72d0 (1 张，CModelCinematic 0x6f984bbc)：9 B thunk `jmp 0x6f0a20f0`")
    lines.append("    0x6f3a2c80 (1 张，CPortraitButton 0x6f9922fc)：9 B thunk `jmp 0x6f0a20f0`")
    lines.append("  slot48 (+0xc0) 恰 2 种实现：")
    lines.append("    0x6f09b940 (156 张，空桩)：5 B `xor eax,eax; ret 4`")
    lines.append("    0x6f0a3d00 (1 张，CScrollFrame 0x6f95a9d4，唯一实装)：30 B（[0x6f0a3d00, 0x6f0a3d20) 无 int3 紧邻 CScrollFrame::slot10 0x6f0a3d20）")
    b_3d00 = disasm_body(0x6f0a3d00, stop_at_ret=True)
    chk("cscrollframe_slot48_body",
        b_3d00[-1].address + b_3d00[-1].size == 0x6f0a3d20
        and rd(0x6f0a3d06, 6) == b"\x8b\x81\x68\x01\x00\x00"
        and rd(0x6f0a3d0e, 6) == b"\x8b\x81\x6c\x01\x00\x00"
        and u32(0x6f95a9d4 + 10 * 4) == 0x6f0a3d20)
    for ins in b_3d00:
        lines.append(fmt_ins(ins))

    # =========================================================================
    # §4 ④0x6fb66308 镜像域全字段（13 dword = 52 B 静态 CMouseEvent）
    # =========================================================================
    lines.append("")
    lines.append("== §4 ④0x6fb66308 鼠标事件镜像域全字段（52 B 静态 CMouseEvent） ==")

    exp_mirror_init = [
        0x6f956574, 0, 0xffffffff, 0,
        0, 0, 0, 0,
        0, 0x3f000000, 0x3f000000, 0,
        0,
    ]
    obs_mirror_init = [u32(0x6fb66308 + i * 4) for i in range(13)]
    chk("mirror_init_13_dwords", obs_mirror_init == exp_mirror_init, str([hex(x) for x in obs_mirror_init]))
    field_notes = [
        ("vtable", "CMouseEvent vt 0x6f956574（ca 拷贝保持不动；CRT atexit 0x6f943b00 复位 TRefCnt vt 0x6f95214c）"),
        ("ref_count", "TRefCnt 引用计数（ca 拷 [edx+0x04]）"),
        ("event_id", "事件码（初值 -1；ca 拷 [edx+0x08]=0x400500ca）"),
        ("source", "事件源/发送者指针（ca 拷 [edx+0x0c]）"),
        ("raw_f0", "FUN_6f058560 ← [os_pkt+0x00]（ca movdqu +0x10..+0x1c 第一组）"),
        ("btn_mask", "按键/兴趣掩码 ← [os_pkt+0x04]（c8/c9/slot14 读 [ev+0x14]）"),
        ("btn_state", "当前按键态位图 ← [os_pkt+0x08]（c8 守卫/c9 释放门读 [ev+0x18]）"),
        ("raw_f3", "FUN_6f058560 ← [os_pkt+0x0c]"),
        ("raw_f4", "FUN_6f058560 ← [os_pkt+0x10]（ca movdqu +0x20..+0x2c 第二组）"),
        ("ui_x", "UI 归一化 X = os_x * 0.8f（FUN_6f78a2d0 [0x6f97b49c]=0x3f4ccccd；初值 0.5f=0x3f000000）"),
        ("ui_y", "UI 归一化 Y = os_y * 0.6f（FUN_6f78a2d0 [0x6f97b498]=0x3f19999a；初值 0.5f=0x3f000000）"),
        ("raw_f7", "FUN_6f058560 ← [os_pkt+0x1c]"),
        ("raw_f8", "FUN_6f058560 ← [os_pkt+0x20]（ca 尾 mov +0x30；slot14 读 [ev+0x30]）"),
    ]
    for idx, ((fname, note), init_v) in enumerate(zip(field_notes, obs_mirror_init)):
        lines.append("  +0x%02x (0x%08x) init=0x%08x  %-10s | %s" % (
            idx * 4, 0x6fb66308 + idx * 4, init_v, fname, note))

    # Verify scale constants in FUN_6f78a2d0
    chk("scale_0_8f", u32(0x6f97b49c) == 0x3f4ccccd)
    chk("scale_0_6f", u32(0x6f97b498) == 0x3f19999a)

    # Verify exhaustive .text refs to [0x6fb66308, 0x6fb6633c)
    mirror_refs = []
    for addr in range(0x6fb66308, 0x6fb6633c):
        for h in find_all_sec(struct.pack("<I", addr), tsec):
            mirror_refs.append((addr, h, back_prologue(h)))
    chk("mirror_refs_exact_8", len(mirror_refs) == 8, str([(hex(a), hex(h)) for a, h, _ in mirror_refs]))
    writers = sorted({fn for a, _, fn in mirror_refs if a >= 0x6fb6630c})
    chk("mirror_only_writer_ca", writers == [0x6f09bc10], str([hex(x) for x in writers]))
    chk("mirror_atexit_ref", find_all_sec(struct.pack("<I", 0x6f943b00), tsec) == [0x6f002bf1])
    lines.append("全 .text 对 [0x6fb66308, 0x6fb6633c) 恰 8 处引用：")
    for a, h, fn in mirror_refs:
        lines.append("  +0x%02x (0x%08x) imm@0x%08x ∈ 0x%08x" % (a - 0x6fb66308, a, h, fn))
    lines.append("结论：唯一写方＝FUN_6f09bc10（ca 移动臂，整拷 +0x04..+0x30 12 dword）；c8/c9/cb/cc/cd 臂均零写镜像域；唯一读传址＝FUN_6f09be30 @0x6f09bf36；CRT atexit 0x6f002bf0→0x6f943b00 仅写 +0x00 vt")

    # =========================================================================
    # §5 ⑤FUN_6f36ec40 result==1/2/else 业务名与三路实体分流（字节级＋伪码对拍）
    # =========================================================================
    lines.append("")
    lines.append("== §5 ⑤FUN_6f36ec40 result==1/2/else 业务名与三路实体分流（勘正 E-0335/R188） ==")

    # FUN_6f3655d0 return-value assembly tail [0x6f3667c1, 0x6f36683a)
    tail_55d0 = disasm_range(0x6f3667c1, 0x6f36683a)
    chk("55d0_ret_setne_inc", rd(0x6f3667f7, 7) == b"\x33\xc0\x85\xc9\x0f\x95\xc0" and rd(0x6f3667fe, 1) == b"\x40")
    chk("55d0_ret_lea_1", rd(0x6f366805, 3) == b"\x8d\x41\x01")
    chk("55d0_ret_cmovne_2", rd(0x6f366812, 8) == b"\xba\x02\x00\x00\x00\x0f\x45\xc2")
    chk("55d0_result1_write_entry", rd(0x6f36681c, 10) == b"\x49\x75\x07\x8b\x4c\x24\x1c\x89\x4e\x08")
    lines.append("FUN_6f3655d0 返回值装配尾段 [0x6f3667c1, 0x6f36683a) 字节钉定（值域严格 {0, 1, 2}，无 3）：")
    lines.append("  入口：[esp+0x70]=req_sprite (cursor_info[0]&1)、[esp+0x7c]=req_terrain (cursor_info[0]&2)、ecx=pick_terrain (0/1)")
    lines.append("  路径①（双请求且无命中）→ 0x6f3667e0 返 0 (NoHit)")
    lines.append("  路径②（双请求有命中）→ 0x6f3667f7 `setne al; inc eax` → ecx==0 返 1 (SpriteHit)、ecx==1 返 2 (TerrainHit)")
    lines.append("  路径③（仅请求 Sprite）→ 0x6f366805 ecx==0 时 `lea eax,[ecx+1]` 返 1，否则返 0")
    lines.append("  路径④（仅请求 Terrain）→ 0x6f366812 ecx!=0 时 `cmovne eax,2` 返 2，否则返 0")
    lines.append("  仅 result==1（`dec ecx; jne` @0x6f36681c）写 [cursor_info+8] (cursor_info[2]) = 命中实体条目")
    for ins in tail_55d0:
        lines.append(fmt_ins(ins))

    # FUN_6f36ec40 stack-slot reuse & 3-way dispatch verification
    chk("ec40_dec1_je_f07d", rd(0x6f36ef12, 7) == b"\x48\x0f\x84\x64\x01\x00\x00")
    chk("ec40_dec2_je_f06a", rd(0x6f36ef19, 7) == b"\x48\x0f\x84\x4a\x01\x00\x00")
    chk("ec40_else_1c4_sete_bl", rd(0x6f36ef3f, 3) == b"\x0f\x94\xc3")
    chk("ec40_slot_reuse_ebp8_1fdaa0", rd(0x6f36ef81, 8) == b"\x8d\x4d\x08\xe8\x17\xeb\xe8\xff")
    chk("ec40_slot_reuse_ebpc_1d5020", rd(0x6f36ef9a, 8) == b"\x8d\x4d\x0c\xe8\x7e\x60\xe6\xff")
    chk("1fdaa0_calls_6f6bd090_wgh", rd(0x6f1fdadf, 5) == b"\xe8\xac\xf5\x4b\x00")
    chk("1d5020_calls_6f214d20_trk", rd(0x6f1d505f, 5) == b"\xe8\xbc\xfc\x03\x00")
    v_trk, s_trk = read_4cc_getter(0x6f214d20)
    chk("4cc_6f214d20_trk", v_trk == 0x2b74726b)

    lines.append("FUN_6f36ec40 三分支业务名终裁（勘正 E-0335/R188 旧标签「命令卡按钮/世界拖选」＋勘正 R188「u/v 零哨兵」）：")
    lines.append("  result == 1 (@0x6f36f07d) ＝ SpriteHit（3D 世界精灵/实体命中）：[ebp-0x44] (cursor_info[3]) ≠ [wf+0x244] 时置 changed/enter=1, return=1；旧非空则 leave=1")
    lines.append("  result == 2 (@0x6f36f06a) ＝ TerrainHit（3D 世界地形/地面命中）：置 return=1；若旧 [wf+0x244] 非空则 leave=1（发离场并清空）")
    lines.append("  else / 0    (@0x6f36ef20) ＝ NoHit（未命中世界：视口外/y>=0.577/门关/无交点）：return=0；旧非空或 [wf+0x1c4]!=0 时释放旧柄并清 [wf+0x240/0x244]，且仅当 [wf+0x1c4]==0 才置 leave=1（门翻转后首次无命中静默清旧不重发离场）")
    lines.append("  三路实体分流（编译器复用入参栈槽 [ebp+8]/[ebp+0xc] 存动态类型转换结果，非 u/v 零哨兵）：")
    lines.append("    1. @0x6f36ef81 `lea ecx,[ebp+8]; call FUN_6f1fdaa0([ebp-0x44])`（测 4CC '+wgh' 0x2b776768 = CGhostImage）≠0 → FUN_6f35ee00 构造 0x1a0067 CGhostSpriteTrackEvent，经 wf->slot4 fire（先离场 +0x34=0 后入场 +0x34=1）")
    lines.append("    2. @0x6f36ef9a `lea ecx,[ebp+0xc]; call FUN_6f1d5020([ebp-0x44])`（测 4CC '+trk' 0x2b74726b = CTrackable）≠0 → enter 时 FUN_6f35ef60 构造 0x1a006a CTrackableTrackEvent，调 FUN_6f210b30 (CTrackable::OnTrack) 触发 0x80208 EVENT_GAME_TRACKABLE_TRACK")
    lines.append("    3. 二者皆 0（普通世界实体：单位/物品/可破坏物等）→ FUN_6f35eea0(0x1a0066) 构造 0x1a0066 CSpriteTrackEvent，经 wf->slot4 fire（先离场 +0x34=0 后入场 +0x34=1）")
    lines.append("  互证 CWorldFrameWar3::slot14 (FUN_6f367c70)：同样调 FUN_6f366950 → result==1 经 FUN_6f1fdaa0('+wgh') 分流 0x1a0065 CGhostSpriteClickEvent (0x6f35edb0) / 0x1a0064 CSpriteClickEvent；result==2 发 0x1a0068 地面点击事件")

    # =========================================================================
    # Checks summary
    # =========================================================================
    passed = sum(1 for _, ok, _ in checks if ok)
    failed = [(n, d) for n, ok, d in checks if not ok]
    lines.append("")
    lines.append("checks: %d / %d" % (passed, len(checks)))
    for n, d in failed:
        lines.append("  FAIL %s: %s" % (n, d))

    text = "\n".join(lines) + "\n"
    if failed:
        sys.stdout.write(text)
        sys.stderr.write("FAILED %d checks\n" % len(failed))
        sys.exit(1)

    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    if mode == "--write":
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s (%d B, sha256=%s, checks=%d/%d)" % (
            SUMMARY_OUT, len(text.encode("utf-8")), digest, passed, len(checks)))
    elif mode == "--check":
        with open(SUMMARY_OUT, "r", encoding="utf-8", newline="\n") as f:
            old = f.read()
        if old != text:
            sys.stderr.write("MISMATCH: generated != %s\n" % SUMMARY_OUT)
            sys.exit(2)
        print("MATCH %s (%d B, sha256=%s, checks=%d/%d)" % (
            SUMMARY_OUT, len(text.encode("utf-8")), digest, passed, len(checks)))
    else:
        sys.stdout.write(text)
        print("# dry-run sha256=%s (%d B)" % (digest, len(text.encode("utf-8"))))


if __name__ == "__main__":
    main()
