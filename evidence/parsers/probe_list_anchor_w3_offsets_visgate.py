# -*- coding: utf-8 -*-
"""LIST-ANCHOR-W3 续棒探针：五屏 slot55 MapListBox 字段偏移逐屏定谳（R396 沿留①·读数锚 0 占位补正）＋列表框滚动条可见性门（沿留②）。

用法：
  python -I evidence/parsers/probe_list_anchor_w3_offsets_visgate.py          # 打印并自检
  python -I evidence/parsers/probe_list_anchor_w3_offsets_visgate.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_list_anchor_w3_offsets_visgate.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/list-anchor-w3-20261215.md；menu 台账 R396 沿留①②·R397 起移交）：
  Q1 五屏 slot55 MapListBox 建帧站与宿主字段偏移（E-0243 审计表无 MapListBox 行＝
     空洞实证；屏 5 +0x2e0＝E-0317① 复钉、屏 10 +0x1c0＝E-0325 C4 复钉、
     屏 6 +0x32c／屏 13 +0x2ec／屏 14 +0x2ec＝本窗新钉）＋模式初始化
     FUN_6f29e5b0(mode)（6=3 Campaign/10=1 Save/13=2 Replay/14=1 Save·E-0320②③
     E-0325 C4 对合）＋FileListFrame 锚装配＋事件接线（type6→case2／type8→case0）。
  Q2 滚动条可见性门＝CListBoxWar3 族 slot71 FUN_6f28e690（16 子类虚表共享）：
     门输入 `[列表+0x1f0]`（条目总数·insert 路径 inc 站 0x6f28c02e 实证）vs
     `[列表+0x224]`（可见容量·E-0316 Q5 在档读法）；count ≤ visible → HIDE
     （vt+0xd0 站 0x6f28e7bf）＋SetPosition(max)；count > visible → SHOW
     （vt+0xd4 站 0x6f28e77a）＋max=(float)(count−visible) 重算（int→float
     {0.0,2^32} 表习语 0x6f9517c0＝E-0169 同源）；域A 位0/1（[sb+0xb0]&3）
     幂等守卫。CBattleNetNewsBox slot71 FUN_6f28e290 同形镜像域（本窗只判归属）。
  Q3 产品对合＝R396 产品恒显 vs 原版 count≤visible→HIDE＝差异登记面（不落码）。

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

SUMMARY_REL = os.path.join("evidence", "summaries", "list-anchor-w3-offsets-visgate.txt")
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


def disasm_bounded(entry, maxb=8000):
    off = va2off(entry)
    code = data[off : off + maxb]
    out = []
    for x in md.disasm(code, entry):
        out.append((x.address, x.size, f"{x.mnemonic} {x.op_str}"))
        if x.mnemonic == "ret":
            k = x.address - entry + x.size
            if code[k : k + 1] == b"\xcc" or code[k : k + 3] == b"\x55\x8b\xec":
                break
    return out


SCREENS = [
    ("s5_sk", 0x6F2BFCD0, 188, 0x6F2BFD1A, 0x6F2BFD27, "+ 0x2e0", None, None),
    ("s6_cc", 0x6F2BCA60, 174, 0x6F2BCAA7, 0x6F2BCAB0, "+ 0x32c", 0x6F2BCAAC, 3),
    ("s10_lml", 0x6F2BE0E0, 105, 0x6F2BE11D, 0x6F2BE126, "+ 0x1c0", 0x6F2BE122, 1),
    ("s13_vr", 0x6F2BFFD0, 110, 0x6F2C0017, 0x6F2C0020, "+ 0x2ec", 0x6F2C001C, 2),
    ("s14_ls", 0x6F2BD290, 108, 0x6F2BD2D7, 0x6F2BD2E0, "+ 0x2ec", 0x6F2BD2DC, 1),
]
MODE_INIT = {"s6_cc": (0x6F2BCAB6, 0x6F29E5B0), "s10_lml": (0x6F2BE12C, 0x6F29E5B0),
             "s13_vr": (0x6F2C0026, 0x6F29E5B0), "s14_ls": (0x6F2BD2E6, 0x6F29E5B0)}
ANCHOR = {"s10_lml": (0x6F2BE14E, 0x6F2BE15E, 0x6F2BE16E),
          "s13_vr": (0x6F2C0048, 0x6F2C0058, 0x6F2C0068),
          "s14_ls": (0x6F2BD308, 0x6F2BD318, 0x6F2BD328)}


def run():
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    check("P0 game_dll_sha256", sha == GAME_DLL_SHA256, sha[:16])
    emit("")
    emit("## Q1 五屏 slot55 MapListBox 字段偏移（E-0243 审计表空洞补正）")
    check(
        "q1_filelistframe_str",
        rstr(data, secs, 0x6F980808, 40) == "FileListFrame",
        "FileListFrame 名串 0x6f980808（E-0243 同源）",
    )
    check(
        "q1_maplistbox_str",
        rstr(data, secs, 0x6F97BAD4, 40) == "MapListBox",
        "MapListBox 名串 0x6f97bad4（E-0331① 同源）",
    )
    for key, entry, blen, create, store, off_txt, mode_site, mode_val in SCREENS:
        bt = disasm_bounded(entry)
        sta = {a: t for a, _, t in bt}
        check(f"q1_{key}_len", len(bt) == blen, f"{len(bt)} 条")
        check(
            f"q1_{key}_create",
            data[va2off(create)] == 0xE8 and call_target(create) == 0x6F0909C0,
            f"建帧站 0x{create:08x}→FUN_6f0909c0",
        )
        check(
            f"q1_{key}_store",
            sta.get(store) == f"mov dword ptr [esi {off_txt}], eax",
            f"字段存站 0x{store:08x}：{sta.get(store)}",
        )
        # 建帧前名串装入站（mov ecx, 0x6f97bad4）
        idx = {a: i for i, (a, n, t) in enumerate(bt)}
        ci = idx[create]
        name_ld = None
        for j in range(ci - 1, max(ci - 8, -1), -1):
            a, n, t = bt[j]
            if t == "mov ecx, 0x6f97bad4":
                name_ld = a
                break
        check(f"q1_{key}_name_ld", name_ld is not None, f"名串装入站 0x{name_ld:08x}" if name_ld else "缺")
        if mode_site is not None:
            check(f"q1_{key}_mode", sta.get(mode_site) == f"push {mode_val}", f"mode push 0x{mode_site:08x}＝{mode_val}")
            init_site, init_tgt = MODE_INIT[key]
            check(
                f"q1_{key}_modeinit",
                data[va2off(init_site)] == 0xE8 and call_target(init_site) == init_tgt,
                f"FUN_6f29e5b0(mode) 站 0x{init_site:08x}",
            )
        if key in ANCHOR:
            anc, ev6, ev8 = ANCHOR[key]
            check(f"q1_{key}_anchor", data[va2off(anc)] == 0xE8 and call_target(anc) == 0x6F0BD750, f"锚装配站 0x{anc:08x}")
            check(f"q1_{key}_ev6", data[va2off(ev6)] == 0xE8 and call_target(ev6) == 0x6F29AA70, f"事件注册站 0x{ev6:08x}（type6→case2）")
            check(f"q1_{key}_ev8", data[va2off(ev8)] == 0xE8 and call_target(ev8) == 0x6F29A980, f"事件注册站 0x{ev8:08x}（type8→case0）")
    check(
        "q1_s5_pref_load",
        data[va2off(0x6F2BFFAB)] == 0xE8 and call_target(0x6F2BFFAB) == 0x6F2A16F0,
        "屏 5 slot55 偏好装载站 0x6f2bffab（E-0317① 在库复钉·屏 5 无 FUN_6f29e5b0 直调＝ctor mode0 承载）",
    )
    check(
        "q1_s6_gamesettings",
        rstr(data, secs, 0x6F9807F4, 40) == "GameSettingsPanel",
        "屏 6 GameSettingsPanel 名串 0x6f9807f4",
    )
    emit("")
    emit("## Q2 滚动条可见性门（CListBoxWar3 族 slot71 FUN_6f28e690）")
    for vt, cls in ((0x6F976390, "CListBoxWar3"), (0x6F9785FC, "CMapList"),
                    (0x6F977D44, "CCheckListBox"), (0x6F9931FC, "CQuestList")):
        check(
            f"q2_vt_slot71_{cls}",
            rd(vt + 4 * 71) == 0x6F28E690,
            f"vt 0x{vt:08x} slot71=FUN_6f28e690（{cls}）",
        )
    bt = disasm_bounded(0x6F28E690)
    sta = {a: t for a, _, t in bt}
    check("q2_body_len", len(bt) == 219, f"{len(bt)} 条")
    check("q2_sb_read", sta.get(0x6F28E6FB) == "mov ecx, dword ptr [esi + 0x238]", sta.get(0x6F28E6FB))
    check("q2_vis_read", sta.get(0x6F28E701) == "mov edx, dword ptr [esi + 0x224]", "可见容量 [+0x224] 读站 0x6f28e701")
    check("q2_null_skip", sta.get(0x6F28E711) == "test ecx, ecx", "滚动条空跳过 0x6f28e711")
    check(
        "q2_domainA_guard",
        sta.get(0x6F28E719) == "test byte ptr [ecx + 0xb0], 3",
        "域A 位0/1 幂等守卫 0x6f28e719（E-0325 增补十一位级名）",
    )
    check("q2_count_read", sta.get(0x6F28E722) == "mov eax, dword ptr [esi + 0x1f0]", "条目总数 [+0x1f0] 读站 0x6f28e722")
    check("q2_cmp_gate", sta.get(0x6F28E728) == "cmp eax, edx" and sta.get(0x6F28E72A) == "jbe 0x6f28e78d", "count≤visible→隐支 门 0x6f28e728/72a")
    check("q2_max_write", sta.get(0x6F28E74D) == "movss dword ptr [ecx + 0x1f0], xmm0", "max=(float)(count−visible) 写站 0x6f28e74d")
    check(
        "q2_max_vt",
        sta.get(0x6F28E755) == "call dword ptr [eax + 0x108]",
        "max-changed vt[0x108] 站 0x6f28e755",
    )
    check(
        "q2_setpos_show",
        data[va2off(0x6F28E76D)] == 0xE8 and call_target(0x6F28E76D) == 0x6F0AB3B0,
        "SetPosition 原语 FUN_6f0ab3b0 站 0x6f28e76d",
    )
    check(
        "q2_show_station",
        sta.get(0x6F28E77A) == "call dword ptr [eax + 0xd4]",
        "★ SHOW vt[0xd4] 站 0x6f28e77a",
    )
    check("q2_cmp_gate2", sta.get(0x6F28E79A) == "cmp dword ptr [esi + 0x1f0], edx" and sta.get(0x6F28E7A0) == "ja 0x6f28e7d2", "count>visible→显支 门 0x6f28e79a/7a0")
    check(
        "q2_setpos_hide",
        data[va2off(0x6F28E7B2)] == 0xE8 and call_target(0x6F28E7B2) == 0x6F0AB3B0,
        "SetPosition(max) 站 0x6f28e7b2",
    )
    check(
        "q2_hide_station",
        sta.get(0x6F28E7BF) == "call dword ptr [eax + 0xd0]",
        "★ HIDE vt[0xd0] 站 0x6f28e7bf",
    )
    check(
        "q2_max_recalc",
        sta.get(0x6F28E7FF) == "addsd xmm0, qword ptr [eax*8 + 0x6f9517c0]",
        "int→float {0.0,2^32} 表习语 0x6f9517c0（E-0169 行 i→float 同源）站 0x6f28e7ff",
    )
    check("q2_max_write2", sta.get(0x6F28E81C) == "movss dword ptr [ecx + 0x1f0], xmm0", "max 重算写站 0x6f28e81c")
    check(
        "q2_count_inc",
        data[va2off(0x6F28C02E) : va2off(0x6F28C02E) + 6] == b"\xff\x87\xf0\x01\x00\x00",
        "行插入路径 [+0x1f0] inc 站 0x6f28c02e＝FF 87 F0 01 00 00（count 语义实证·inc dword ptr [edi+0x1f0]）",
    )
    check(
        "q2_count_inc_follow",
        data[va2off(0x6F28C058)] == 0xE8 and call_target(0x6F28C058) == 0x6F291B10,
        "inc 后 FUN_6f291b10 首可见行 站 0x6f28c058（E-0277④ 在库 join）",
    )
    emit("")
    emit(f"总计 {len(CHECKS)} 检查，FAIL={len([n for n, ok in CHECKS if not ok])}")
    fails = [n for n, ok in CHECKS if not ok]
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
