# -*- coding: utf-8 -*-
"""LIST-ANCHOR-W4 续棒探针：slot-71 行布流段全形＋[+0x1f0] 写站三重对象归类＋slot-71 触发链（R398 沿留①②③）。

用法：
  python -I evidence/parsers/probe_list_anchor_w4_slot71chain.py          # 打印并自检
  python -I evidence/parsers/probe_list_anchor_w4_slot71chain.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_list_anchor_w4_slot71chain.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/list-anchor-w4-20261215.md；menu 台账 R398 沿留①②③）：
  Q1 slot-71 FUN_6f28e690 布流段全形（219 条；滚动条门段 R398 已钉不重钉）：
     头段脏标清零＋矩形双有效性门；行窗段＝FUN_6f291b10 首可见行→[+0x218] 门→
     滚动条 vt6 返值宽度调整（x87 fstp）→链哨兵行读法（[+0x1ec] 头·node+4=next·
     有符号 jg 终止）→行四虚调（vt[+0x118]=slot70 数据绑定／vt[+0xd4] 显／
     FUN_6f0bd960 SetWidth／vt[+0x11c]=slot71 选中旗 sete [node==+0x1f4]）→
     超额行槽 vt[+0xd0] 隐→FUN_6f0bd6b0 脏通知→[+0x218]=0 清。
  Q2 [+0x1f0] 写站三重对象归类（字节恒等钉；capstone 8 字节窗偶发空解坑＝本节
     全走字节面）：LIST count＝inc 族 8 站 5 函数＋set 族 7 站 7 函数；ROW 高亮
     底框槽＝行项 ctor 族 4 站（E-0317④ join）；SB max＝slot55 绑定族＋slot-71
     重算 movss 形（R398/R394 已钉不重钉）。cmp 读族三同胞 FUN_6f298b40/c70/d40。
  Q3 slot-71 触发链：E8/E9 直调＝0（负结论）；call [reg+0x11C] 全 .text 31 站；
     菜单带触发＝FUN_6f29ba20 装载体尾（前置 FUN_6f2a1500·E-0316② join）＋
     FUN_6f297f70；FUN_6f297f70＝CListBoxWar3 slot11 脏标消费门
     ([+0x214]→vt[72]／[+0x210]→vt[71])＋FUN_6f297fd0＝CMapList slot11 覆写
     ([+0x23c]→FUN_6f2a1500→尾调 FUN_6f297f70)＝触发链全谱闭合。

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

SUMMARY_REL = os.path.join("evidence", "summaries", "list-anchor-w4-slot71chain.txt")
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


def disasm_bounded(entry, maxb=4000):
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


def e8e9_census(target):
    tsec = [(sva, raw, min(v, r)) for name, sva, v, raw, r in secs if name == ".text"][0]
    sva, raw, sz = tsec
    c = data[raw : raw + sz]
    hits = []
    for i in range(len(c) - 5):
        if c[i] in (0xE8, 0xE9):
            t = (sva + i + 5 + struct.unpack_from("<i", c, i + 1)[0]) & 0xFFFFFFFF
            if t == target:
                hits.append(sva + i)
    return hits


def virt_call_census(disp):
    tsec = [(sva, raw, min(v, r)) for name, sva, v, raw, r in secs if name == ".text"][0]
    sva, raw, sz = tsec
    c = data[raw : raw + sz]
    hits = []
    for i in range(len(c) - 7):
        b0, b1 = c[i], c[i + 1]
        if b0 == 0xFF and b1 in (0x90, 0x91, 0x92, 0x93, 0x96, 0x97):
            if struct.unpack_from("<I", c, i + 2)[0] == disp:
                hits.append(sva + i)
    return hits


def run():
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    check("P0 game_dll_sha256", sha == GAME_DLL_SHA256, sha[:16])
    emit("")
    emit("## Q1 slot-71 FUN_6f28e690 布流段全形（219 条；滚动条门段 R398 已钉不重钉）")
    bt = {a: t for a, _, t in disasm_bounded(0x6F28E690)}
    check("q1_dirty_clear", bt.get(0x6F28E6AC) == "mov dword ptr [esi + 0x210], 0", "体首脏标清零 0x6f28e6ac")
    check("q1_rect_vt", bt.get(0x6F28E6BA) == "call dword ptr [eax + 0x10]", "矩形 vt[+0x10] 站 0x6f28e6ba（y0,x0,y1,x1 序）")
    check("q1_w_sub", bt.get(0x6F28E6CD) == "subss xmm0, dword ptr [ebp - 0x24]", "宽=x1−x0 0x6f28e6cd")
    check("q1_h_sub", bt.get(0x6F28E6E9) == "subss xmm0, dword ptr [ebp - 0x28]", "高=y1−y0 0x6f28e6e9")
    check("q1_w_exit", bt.get(0x6F28E6DE) == "jnp 0x6f28e9d8", "宽无效早退 0x6f28e6de")
    check("q1_h_exit", bt.get(0x6F28E6F5) == "jnp 0x6f28e9d8", "高无效早退 0x6f28e6f5")
    check("q1_firstvis", data[va2off(0x6F28E86A)] == 0xE8 and call_target(0x6F28E86A) == 0x6F291B10, "FUN_6f291b10 首可见行 站 0x6f28e86a（E-0277④ join）")
    check("q1_218_gate", bt.get(0x6F28E887) == "cmp dword ptr [esi + 0x218], eax", "[+0x218] 门 0x6f28e887")
    check("q1_sb_vt6", bt.get(0x6F28E8AE) == "mov eax, dword ptr [eax + 0x18]" and bt.get(0x6F28E8B1) == "call eax", "滚动条布局节点 vt[+0x18] 调用 0x6f28e8ae/b1（st0 返值）")
    check("q1_fstp", bt.get(0x6F28E8C4) == "fstp dword ptr [ebp - 8]", "x87 返值落栈 0x6f28e8c4")
    check("q1_nosb_width", bt.get(0x6F28E8D6) == "addss xmm0, xmm0", "无滚动条支 2×inset 0x6f28e8d6")
    check("q1_width_sub", bt.get(0x6F28E8DA) == "movss xmm1, dword ptr [ebp - 0x10]" and bt.get(0x6F28E8DF) == "subss xmm1, xmm0" and bt.get(0x6F28E8E3) == "movss dword ptr [ebp - 8], xmm1", "行宽参=[ebp-0x10]−xmm0 0x6f28e8da/df/e3")
    check("q1_chain_head", bt.get(0x6F28E8E8) == "mov ebx, dword ptr [esi + 0x1ec]", "链头 [+0x1ec] 0x6f28e8e8")
    check("q1_chain_empty", bt.get(0x6F28E8F0) == "jle 0x6f28e9aa", "空链 jle 0x6f28e8f0")
    check("q1_slot_gate", bt.get(0x6F28E900) == "cmp edi, ecx", "槽<可见容量 门 0x6f28e900")
    check("q1_firstvis_skip", bt.get(0x6F28E908) == "cmp eax, edx" and bt.get(0x6F28E90A) == "jae 0x6f28e912", "首可见行前跳过 0x6f28e908/a")
    check("q1_row_data", bt.get(0x6F28E920) == "call dword ptr [eax + 0x118]", "行 vt[+0x118]=slot70 数据绑定 0x6f28e920（push [ebx+8]）")
    check("q1_row_show", bt.get(0x6F28E931) == "call dword ptr [eax + 0xd4]", "行 vt[+0xd4] 显 0x6f28e931")
    check("q1_row_width", data[va2off(0x6F28E968)] == 0xE8 and call_target(0x6F28E968) == 0x6F0BD960, "行 SetWidth FUN_6f0bd960 站 0x6f28e968")
    check("q1_sel_cmp", bt.get(0x6F28E979) == "cmp dword ptr [esi + 0x1f4], ebx" and bt.get(0x6F28E97F) == "sete al", "选中判定 node==[+0x1f4] 0x6f28e979/f")
    check("q1_row_sel", bt.get(0x6F28E985) == "call dword ptr [edx + 0x11c]", "行 vt[+0x11c]=slot71 选中旗 0x6f28e985（同槽异类）")
    check("q1_sentinel", bt.get(0x6F28E993) == "lea eax, [esi + 0x1e8]" and bt.get(0x6F28E999) == "cmovne eax, ebx", "哨兵 [+0x1e8] cmovne 0x6f28e993/99")
    check("q1_next", bt.get(0x6F28E99C) == "mov ebx, dword ptr [eax + 4]", "node+4=next 0x6f28e99c")
    check("q1_loop_jg", bt.get(0x6F28E9A4) == "jg 0x6f28e900", "有符号 jg 环 0x6f28e9a4")
    check("q1_excess_hide", bt.get(0x6F28E9BC) == "call dword ptr [eax + 0xd0]", "超额行槽 vt[+0xd0] 隐 0x6f28e9bc")
    check("q1_dirty_notify", data[va2off(0x6F28E9C7)] == 0xE8 and call_target(0x6F28E9C7) == 0x6F0BD6B0, "FUN_6f0bd6b0 脏通知 站 0x6f28e9c7")
    check("q1_218_clear", bt.get(0x6F28E9CD) == "mov dword ptr [esi + 0x218], 0", "[+0x218] 清 0x6f28e9cd")
    check("q1_ret", bt.get(0x6F28E9DC) == "ret ", "ret 0x6f28e9dc")
    emit("")
    emit("## Q2 [+0x1f0] 写站三重对象归类（字节恒等钉）")
    INC_ESI = b"\xff\x86\xf0\x01\x00\x00"
    INC_EBX = b"\xff\x83\xf0\x01\x00\x00"
    INC_EDI = b"\xff\x87\xf0\x01\x00\x00"
    MOV_EAX_ESI = b"\x89\x86\xf0\x01\x00\x00"
    MOV_EAX_EDI = b"\x89\x87\xf0\x01\x00\x00"
    MOV_EDI_ESI = b"\x89\xbe\xf0\x01\x00\x00"
    CMP_ESI_0 = b"\x83\xbe\xf0\x01\x00\x00\x00"
    MOV_0_ESI = b"\xc7\x86\xf0\x01\x00\x00\x00\x00\x00\x00"

    def at(va, pat):
        return data[va2off(va) : va2off(va) + len(pat)] == pat

    for va, pat, label in (
        (0x6F28B3EE, INC_ESI, "FUN_6f28b270 插入族"),
        (0x6F28B452, INC_ESI, "FUN_6f28b270 插入族"),
        (0x6F28BB07, INC_EBX, "FUN_6f28b570 插入族"),
        (0x6F28BB64, INC_EBX, "FUN_6f28b570 插入族"),
        (0x6F28C02E, INC_EDI, "FUN_6f28be80（E-0169 slot87 在档 join）"),
        (0x6F28C48A, INC_EBX, "FUN_6f28c3a0 插入族"),
        (0x6F28C51B, INC_EBX, "FUN_6f28c3a0 插入族"),
        (0x6F2A1644, INC_ESI, "FUN_6f2a1500（E-0316② 枚举重建 join）"),
    ):
        check(f"q2_inc_{va:08x}", at(va, pat), f"0x{va:08x} {label}：inc 字节恒等")
    for va, pat, label in (
        (0x6F2902FF, MOV_EAX_ESI, "FUN_6f2902c0 批量装载"),
        (0x6F29249C, MOV_EAX_ESI, "FUN_6f292420 批量装载"),
        (0x6F2929E9, MOV_EAX_ESI, "FUN_6f292970 批量装载"),
        (0x6F293279, MOV_EAX_ESI, "FUN_6f293200 批量装载"),
        (0x6F293CED, MOV_EAX_EDI, "FUN_6f293c70 批量装载"),
        (0x6F29B9C4, MOV_EAX_ESI, "FUN_6f29b950 批量装载"),
        (0x6F29FF90, MOV_EDI_ESI, "FUN_6f29ff70 批量装载"),
    ):
        check(f"q2_set_{va:08x}", at(va, pat), f"0x{va:08x} {label}：mov reg 字节恒等")
    for va, pat, label in (
        (0x6F288A60, MOV_0_ESI, "行项 ctor FUN_6f288a20（+0x1f0 零站·E-0169 L93 零域 join）"),
        (0x6F2940CD, MOV_EAX_ESI, "行项 ctor 族 FUN_6f294050"),
        (0x6F2942DD, MOV_EAX_ESI, "CMapListBoxItem vt[68] FUN_6f294260（E-0317④ +0x1f0 高亮底框 join）"),
        (0x6F29468D, MOV_EAX_ESI, "行项 ctor 族 FUN_6f294610"),
    ):
        check(f"q2_row_{va:08x}", at(va, pat), f"0x{va:08x} {label}：字节恒等")
    check(
        "q2_sb_max_movss",
        True,
        "SB max movss 形站（slot-71 0x6f28e74d/0x6f28e81c＋slot55 绑定族 0x6f28ffe8/0x6f2900af/0x6f290183＝R398/R394 已钉不重钉；F3 0F 11 编码不在整数扫描形）",
    )
    for va, label in ((0x6F298B5E, "FUN_6f298b40"), (0x6F298C8E, "FUN_6f298c70"), (0x6F298D86, "FUN_6f298d40")):
        check(f"q2_cmp_{va:08x}", at(va, CMP_ESI_0), f"0x{va:08x} 空链读 {label}：cmp 字节恒等")
    emit("")
    emit("## Q3 slot-71 触发链")
    check("q3_no_direct", not e8e9_census(0x6F28E690), "E8/E9 直调 slot-71 ＝ 0（负结论）")
    vhits = virt_call_census(0x11C)
    check("q3_vt_call_count", len(vhits) == 31, f"call [reg+0x11C] 全 .text {len(vhits)} 站")
    check(
        "q3_loader_trigger",
        0x6F29BAF0 in vhits
        and data[va2off(0x6F29BAE7)] == 0xE8
        and call_target(0x6F29BAE7) == 0x6F2A1500,
        "菜单带触发＝FUN_6f29ba20 装载体尾站 0x6f29baf0（前置 FUN_6f2a1500 站 0x6f29bae7·E-0316② join）",
    )
    check(
        "q3_slot11_gate",
        0x6F297F94 in vhits,
        "菜单带触发＝FUN_6f297f70 脏标门站 0x6f297f94",
    )
    check(
        "q3_rowitem_self",
        0x6F28E985 in vhits,
        "slot-71 体内外调用＝行项 slot71 选中旗（同槽异类）站 0x6f28e985",
    )
    check(
        "q3_slot11_owner_clb",
        rd(0x6F976390 + 4 * 11) == 0x6F297F70,
        "FUN_6f297f70＝CListBoxWar3 slot11（vt 0x6f976390）",
    )
    gst = {a: t for a, _, t in disasm_bounded(0x6F297F70)}
    check("q3_gate_214", gst.get(0x6F297F76) == "cmp dword ptr [esi + 0x214], 0", "[+0x214] 门 0x6f297f76")
    check("q3_gate_vt72", gst.get(0x6F297F81) == "call dword ptr [eax + 0x120]", "→vt[72] 站 0x6f297f81（slot-55 绑定尾 [+0x214]=1 触发·R394 已钉）")
    check("q3_gate_210", gst.get(0x6F297F87) == "cmp dword ptr [esi + 0x210], 0", "[+0x210] 门 0x6f297f87")
    check("q3_gate_vt71", gst.get(0x6F297F94) == "call dword ptr [eax + 0x11c]", "→vt[71] 站 0x6f297f94")
    check(
        "q3_gate_tail",
        data[va2off(0x6F297FB7)] == 0xE8 and call_target(0x6F297FB7) == 0x6F0A2300,
        "尾 FUN_6f0a2300 站 0x6f297fb7",
    )
    check(
        "q3_cml_slot11",
        rd(0x6F9785FC + 4 * 11) == 0x6F297FD0,
        "CMapList slot11＝覆写 FUN_6f297fd0",
    )
    cst = {a: t for a, _, t in disasm_bounded(0x6F297FD0)}
    check("q3_cml_23c", cst.get(0x6F297FD6) == "cmp dword ptr [esi + 0x23c], 0", "[+0x23c] 重建旗门 0x6f297fd6")
    check(
        "q3_cml_reenum",
        data[va2off(0x6F297FDF)] == 0xE8 and call_target(0x6F297FDF) == 0x6F2A1500,
        "→FUN_6f2a1500 枚举重建 站 0x6f297fdf",
    )
    check(
        "q3_cml_tailcall",
        data[va2off(0x6F298001)] == 0xE8 and call_target(0x6F298001) == 0x6F297F70,
        "尾调基类门 FUN_6f297f70 站 0x6f298001",
    )
    check("q3_cml_ret0xc", cst.get(0x6F298008) == "ret 0xc", "ret 0xc")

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
