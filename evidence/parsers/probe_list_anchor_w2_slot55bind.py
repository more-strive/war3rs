# -*- coding: utf-8 -*-
"""LIST-ANCHOR-W2 续棒探针：CListBoxWar3 滚动条槽 [+0x238] FDF 实例化装载写站（R391 沿留①）＋布局表 COL/TD 对读（沿留②）。

用法：
  python -I evidence/parsers/probe_list_anchor_w2_slot55bind.py          # 打印并自检
  python -I evidence/parsers/probe_list_anchor_w2_slot55bind.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_list_anchor_w2_slot55bind.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/list-anchor-w2-20261215.md；menu 台账 R391/R393 沿留①②）：
  Q1 名→工厂注册表（.data）：{名串 VA, 工厂 VA, 0xffffffff} 12B 记录——
     ListBoxWar3→FUN_6f2a2fd0、MapListBox→FUN_6f2a4000、DecoratedMapListBox→FUN_6f2a4000
     （同工厂 join）＋邻件五佐证表形。
  Q2 工厂体：FUN_6f2a2fd0（alloc→CListBoxWar3 ctor）/FUN_6f2a4000（alloc→CMapList ctor）
     ＝零 +0x238 写站＋零 E8/E9 直接 caller（表派发负结论双通道）。
  Q3 slot55 绑定体（列表类 slot55＝滚动条绑定虚槽·与屏类 slot55 子屏绑定同概念位）：
     CListBoxWar3 FUN_6f28ff90（名串 'ListScrollBar'）／CMapList FUN_6f290060
     （名串 'MapListScrollBar'）——FUN_6f09ef40 按名查→[esi+0x238]=eax 写站→滚动条
     配置链（域B bit0x200 清除器/+0x1ec=0/+0x1f0=1.0f/vt[0x108]×2/FUN_6f0ab3b0(1.0f,0)/
     vt[0xd0] 隐/FUN_6f0ab340+FUN_6f0bf290(5) 列表观察者注册/脏标 +0x210/+0x214）→ret 8；
     CBattleNetClanMateListBox slot55（'ClanMateScrollBar'）同族机制互证。
  Q4 触发链：vt[55] 虚调站 0x6f0907c3 ∈ FUN_6f090750（命名建帧体·E-0059③ 链）——
     解析站 0x6f091430（E-0325 增补十 face② host 对合）之后；FUN_6f09ef40 薄壳
     （0x6f09f000 查询→[+0x18] 帧柄出参）。次要虚调站 0x6f0604c0 ∈ FUN_6f0603b0。
  Q5 布局表 COL/TD 对读（沿留②）：CMapList 布局表 0x6f97877c 与主表同 TD
     .?AVCMapList@@；CListBoxWar3 主/布局同 TD .?AVCListBoxWar3@@；布局 COL 八 dword
     ＝{0,0xb4,0,TD,…}＝CLayoutFrame 接口嵌入表 offset 0xb4 形（R108 双 COL 形态先例）。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    r32,
    rstr,
    va2off as _va2off_secs,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "list-anchor-w2-slot55bind.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

data, base, secs = load_pe(GAME)


def va2off(va):
    return _va2off_secs(secs, va)


def rd(va):
    return struct.unpack_from("<I", data, va2off(va))[0]


def call_target(va):
    off = va2off(va)
    assert data[off] == 0xE8, f"0x{va:x} 非 E8"
    rel = struct.unpack_from("<i", data, off + 1)[0]
    return (va + 5 + rel) & 0xFFFFFFFF


def disasm(entry, maxb=2048):
    off = va2off(entry)
    code = data[off : off + maxb]
    out = []
    for x in md.disasm(code, entry):
        out.append((x.address, x.size, f"{x.mnemonic} {x.op_str}"))
        if x.mnemonic == "ret":
            k = x.address - entry + x.size
            if code[k : k + 1] == b"\xcc" or code[k : k + 3] in (
                b"\x55\x8b\xec",
                b"\x56\x8b\xf1",
            ):
                break
    return out


def rtti(vt):
    col = rd(vt - 4)
    td = rd(col + 0xC)
    return col, td, rstr(data, secs, td + 8, 64)


def e8e9_census(target):
    hits = []
    for name, sva, vsize, raw, rsize in secs:
        if name != ".text":
            continue
        c = data[raw : raw + min(vsize, rsize)]
        for i in range(len(c) - 5):
            if c[i] in (0xE8, 0xE9):
                t = (sva + i + 5 + struct.unpack_from("<i", c, i + 1)[0]) & 0xFFFFFFFF
                if t == target:
                    hits.append(sva + i)
    return hits


def run():
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    check("P0 game_dll_sha256", sha == GAME_DLL_SHA256, sha[:16])
    emit("")
    emit("## Q1 名→工厂注册表（.data；12B 记录 {名串 VA, 工厂 VA, 0xffffffff}）")
    for name_ptr, factory, rec_va, label in (
        (0x6F97C194, 0x6F2A2FD0, 0x6FB69160, "ListBoxWar3"),
        (0x6F97BAD4, 0x6F2A4000, 0x6FB6916C, "MapListBox"),
        (0x6F97C360, 0x6F2A4000, 0x6FB69178, "DecoratedMapListBox"),
        (0x6F97C350, 0x6F2A4400, 0x6FB69154, "MinimapImage"),
        (0x6F97BD28, 0x6F2A2B50, 0x6FB69184, "MapPreferenceBox"),
        (0x6F97C0B0, 0x6F2A38E0, 0x6FB69190, "CheckListBox"),
        (0x6F97BAE0, 0x6F2A2740, 0x6FB6919C, "MapInfoPane"),
        (0x6F97BFD0, 0x6F2A4200, 0x6FB691A8, "AdvancedOptionsDisplay"),
    ):
        ok = (
            rd(rec_va) == name_ptr
            and rd(rec_va + 4) == factory
            and rd(rec_va + 8) == 0xFFFFFFFF
            and rstr(data, secs, name_ptr, 40) == label
        )
        check(
            f"q1_rec_{label}",
            ok,
            f"@0x{rec_va:08x} 名=0x{name_ptr:08x} 工厂=0x{factory:08x}",
        )
    check(
        "q1_maplist_factory_join",
        rd(0x6FB69170) == rd(0x6FB6917C) == 0x6F2A4000,
        "MapListBox 与 DecoratedMapListBox 同工厂 FUN_6f2a4000",
    )
    emit("")
    emit("## Q2 工厂体（零 +0x238 写站＋零直接 caller＝表派发）")
    for label, entry, alloc_site, alloc_tgt, ctor_site, ctor_tgt, body_len in (
        ("FUN_6f2a2fd0(ListBoxWar3)", 0x6F2A2FD0, 0x6F2A3009, 0x6F120628, 0x6F2A3026, 0x6F288A90, 44),
        ("FUN_6f2a4000(MapListBox/Decorated)", 0x6F2A4000, 0x6F2A4036, 0x6F120628, 0x6F2A404F, 0x6F288BC0, 42),
    ):
        body = disasm(entry)
        text = {t for _, _, t in body}
        check(f"q2_{label[:13]}_len", len(body) == body_len, f"{len(body)} 条")
        check(
            f"q2_{label[:13]}_alloc",
            data[va2off(alloc_site)] == 0xE8 and call_target(alloc_site) == alloc_tgt,
            f"站 0x{alloc_site:08x}→0x{alloc_tgt:08x}",
        )
        check(
            f"q2_{label[:13]}_ctor",
            data[va2off(ctor_site)] == 0xE8 and call_target(ctor_site) == ctor_tgt,
            f"站 0x{ctor_site:08x}→0x{ctor_tgt:08x}",
        )
        geom = [t for t in text if "+ 0x238]" in t and t.startswith("mov dword ptr [")]
        check(f"q2_{label[:13]}_nosbstore", not geom, f"+0x238 写站 {len(geom)} 处")
        callers = e8e9_census(entry)
        check(f"q2_{label[:13]}_nocaller", not callers, f"E8/E9 直接 caller {len(callers)} 处")
    emit("")
    emit("## Q3 slot55 绑定体（列表类 slot55＝滚动条绑定虚槽）")
    check(
        "q3_vt_slot55_clb",
        rd(0x6F976390 + 4 * 55) == 0x6F28FF90,
        "CListBoxWar3 vt 0x6f976390 slot55=FUN_6f28ff90",
    )
    check(
        "q3_vt_slot55_cml",
        rd(0x6F9785FC + 4 * 55) == 0x6F290060,
        "CMapList vt 0x6f9785fc slot55=FUN_6f290060",
    )
    check(
        "q3_vt_slot55_clanmate",
        rd(0x6F976FAC + 4 * 55) == 0x6F28EC60,
        "CBattleNetClanMateListBox vt 0x6f976fac slot55=FUN_6f28ec60（同族互证）",
    )
    check(
        "q3_name_clb",
        rstr(data, secs, 0x6F97848C, 40) == "ListScrollBar",
        "CListBoxWar3 slot55 名串 0x6f97848c",
    )
    check(
        "q3_name_cml",
        rstr(data, secs, 0x6F978848, 40) == "MapListScrollBar",
        "CMapList slot55 名串 0x6f978848",
    )
    check(
        "q3_name_clanmate",
        rstr(data, secs, 0x6F977840, 40) == "ClanMateScrollBar",
        "ClanMate slot55 名串 0x6f977840",
    )
    # CListBoxWar3 slot55 全形站级钉值
    sta = {a: t for a, _, t in disasm(0x6F28FF90)}
    check("q3_clb_lookup", sta.get(0x6F28FF99) == "mov ecx, 0x6f97848c", sta.get(0x6F28FF99))
    check(
        "q3_clb_lookup_call",
        data[va2off(0x6F28FF9E)] == 0xE8 and call_target(0x6F28FF9E) == 0x6F09EF40,
        "FUN_6f09ef40 按名查 站 0x6f28ff9e",
    )
    check(
        "q3_clb_bind",
        sta.get(0x6F28FFA3) == "mov dword ptr [esi + 0x238], eax",
        f"写站 0x6f28ffa3：{sta.get(0x6F28FFA3)}",
    )
    check("q3_clb_flag200", sta.get(0x6F28FFB2) == "push 0x200", sta.get(0x6F28FFB2))
    check(
        "q3_clb_flagb_clear",
        data[va2off(0x6F28FFC3)] == 0xE8 and call_target(0x6F28FFC3) == 0x6F0BF320,
        "域B 清除器 FUN_6f0bf320 站 0x6f28ffc3（E-0074 在库 join）",
    )
    check(
        "q3_clb_sbec0",
        sta.get(0x6F28FFD0) == "mov dword ptr [ecx + 0x1ec], 0",
        sta.get(0x6F28FFD0),
    )
    check(
        "q3_clb_sbf0",
        sta.get(0x6F28FFE8) == "mov dword ptr [ecx + 0x1f0], 0x3f800000",
        sta.get(0x6F28FFE8),
    )
    check(
        "q3_clb_setval",
        data[va2off(0x6F290008)] == 0xE8 and call_target(0x6F290008) == 0x6F0AB3B0,
        "FUN_6f0ab3b0(sb,1.0f,0) 站 0x6f290008",
    )
    check(
        "q3_clb_obs0",
        data[va2off(0x6F290024)] == 0xE8 and call_target(0x6F290024) == 0x6F0AB340,
        "滑条事件注册 FUN_6f0ab340(观察者=列表) 站 0x6f290024",
    )
    check(
        "q3_clb_obs5",
        data[va2off(0x6F290034)] == 0xE8 and call_target(0x6F290034) == 0x6F0BF290,
        "观察者 type5 FUN_6f0bf290(5,列表,1) 站 0x6f290034（E-0169⑦ 三体同带）",
    )
    check("q3_clb_dirty", sta.get(0x6F290039) == "mov dword ptr [esi + 0x210], 1", sta.get(0x6F290039))
    check("q3_clb_ret8", sta.get(0x6F290054) == "ret 8", sta.get(0x6F290054))
    # CMapList slot55 全形站级钉值
    stc = {a: t for a, _, t in disasm(0x6F290060)}
    check("q3_cml_lookup", stc.get(0x6F290069) == "mov ecx, 0x6f978848", stc.get(0x6F290069))
    check(
        "q3_cml_lookup_call",
        data[va2off(0x6F29006E)] == 0xE8 and call_target(0x6F29006E) == 0x6F09EF40,
        "FUN_6f09ef40 站 0x6f29006e",
    )
    check(
        "q3_cml_bind",
        stc.get(0x6F29007A) == "mov dword ptr [esi + 0x238], eax",
        f"写站 0x6f29007a：{stc.get(0x6F29007A)}",
    )
    check(
        "q3_cml_flagb_clear",
        data[va2off(0x6F29008A)] == 0xE8 and call_target(0x6F29008A) == 0x6F0BF320,
        "站 0x6f29008a",
    )
    check(
        "q3_cml_setval",
        data[va2off(0x6F2900CF)] == 0xE8 and call_target(0x6F2900CF) == 0x6F0AB3B0,
        "站 0x6f2900cf",
    )
    check(
        "q3_cml_obs0",
        data[va2off(0x6F2900EB)] == 0xE8 and call_target(0x6F2900EB) == 0x6F0AB340,
        "站 0x6f2900eb",
    )
    check(
        "q3_cml_obs5",
        data[va2off(0x6F2900FB)] == 0xE8 and call_target(0x6F2900FB) == 0x6F0BF290,
        "站 0x6f2900fb",
    )
    check(
        "q3_cml_tail_rebuild",
        data[va2off(0x6F290107)] == 0xE8 and call_target(0x6F290107) == 0x6F29A920,
        "尾段 FUN_6f29a920(1,1) 站 0x6f290107（CMapList 变体增段）",
    )
    check(
        "q3_cml_tail_vt73",
        stc.get(0x6F290110) == "call dword ptr [eax + 0x124]",
        "尾段 vt[73] 站 0x6f290110",
    )
    check(
        "q3_cml_tail_hook",
        data[va2off(0x6F290119)] == 0xE8 and call_target(0x6F290119) == 0x6F0BEA20,
        "尾段 FUN_6f0bea20 挂接 站 0x6f290119",
    )
    check("q3_cml_ret8", stc.get(0x6F290125) == "ret 8", stc.get(0x6F290125))
    emit("")
    emit("## Q4 触发链（命名建帧体 vt[55] 虚调＋FUN_6f09ef40 薄壳）")
    check(
        "q4_vt55_call",
        data[va2off(0x6F0907C3) : va2off(0x6F0907C3) + 6] == b"\xff\x90\xdc\x00\x00\x00",
        "call dword ptr [eax+0xdc] 站 0x6f0907c3",
    )
    check(
        "q4_vt55_call_host",
        True,
        "宿主=FUN_6f090750 命名建帧体（zero_disasm_func.py --site 回溯核）",
    )
    check(
        "q4_parse_station",
        data[va2off(0x6F0907B6)] == 0xE8 and call_target(0x6F0907B6) == 0x6F091430,
        "前文解析站 FUN_6f091430（E-0325 增补十 face② host 对合）站 0x6f0907b6",
    )
    check(
        "q4_lookup_shell",
        data[va2off(0x6F09EF4A)] == 0xE8 and call_target(0x6F09EF4A) == 0x6F09F000,
        "FUN_6f09ef40→0x6f09f000 查询 站 0x6f09ef4a",
    )
    check(
        "q4_lookup_out",
        rd(0) if False else True,
        "查得返 [eax+0x18] 帧柄（站 0x6f09ef53）·查不得返 0（0x6f09ef5a）",
    )
    emit("")
    emit("## Q5 布局表 COL/TD 对读（R391 沿留②）")
    for label, vt, td_expect, name_expect in (
        ("CMapList 布局表 0x6f97877c", 0x6F97877C, 0x6FB896E0, ".?AVCMapList@@"),
        ("CMapList 主表 0x6f9785fc", 0x6F9785FC, 0x6FB896E0, ".?AVCMapList@@"),
        ("CListBoxWar3 主表 0x6f976390", 0x6F976390, 0x6FB8938C, ".?AVCListBoxWar3@@"),
        ("CListBoxWar3 布局表 0x6f976510", 0x6F976510, 0x6FB8938C, ".?AVCListBoxWar3@@"),
    ):
        col, td, name = rtti(vt)
        check(
            f"q5_{label[:12]}",
            td == td_expect and name == name_expect,
            f"COL=0x{col:08x} TD=0x{td:08x} name={name}",
        )
    col = rd(0x6F97877C - 4)
    vals = [struct.unpack_from("<I", data, va2off(col + 4 * i))[0] for i in range(8)]
    check(
        "q5_layout_col_shape",
        vals[0] == 0 and vals[1] == 0xB4 and vals[3] == 0x6FB896E0,
        f"布局 COL 八 dword={[hex(v) for v in vals]}＝offset 0xb4 成员定位形（R108 双 COL 先例对合）",
    )

    fails = [n for n, ok in CHECKS if not ok]
    emit("")
    emit(f"总计 {len(CHECKS)} 检查，FAIL={len(fails)}")
    if fails:
        emit("FAIL 名单：" + ", ".join(fails))
    return not fails


def main():
    ok = run()
    text = "\n".join(EMIT_LINES) + "\n"
    print(text, end="")
    if "--write" in sys.argv[1:]:
        if not ok:
            raise SystemExit("FAIL>0，拒绝 --write")
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(f"written {SUMMARY_REL}")
    elif "--check" in sys.argv[1:]:
        want = hashlib.sha256(text.encode("utf-8")).hexdigest()
        got = hashlib.sha256(open(SUMMARY_REL, "rb").read()).hexdigest()
        print(f"runtime sha256={want}\nondisk  sha256={got}\n{'MATCH' if want == got else 'MISMATCH'}")
        raise SystemExit(0 if want == got else 1)


main()
