#!/usr/bin/env python3
# -*- coding: utf-8 -*-
r"""
probe_render_tail4_ev.py — RENDER-TAIL4-EV e0264 域 R122 沿留①② bd830 callers 语境体级＋
锚制点池归属域定谳 零桥探针。

面（render/worldrender 台账 R124；消费 R123 沿留移交「第 122 轮（RENDER-TAIL3-EV）沿留①–④
原样接转」之①②；零桥 PE 直读＋capstone；零 REA job、零 crates、零 War3.exe 启动/attach、
零运行期探针、零视觉判读、零新 E-ID）：
  ① bd830 其余 callers 站语境体级（9 站总谱中 slot28 站=增补八语境、e0223 三站=带级语境在档；
     本窗补 0x6f2x 屏幕构造带四站＋0x6f3811ba 五站）：
     - 站 0x6f2ca60a ∈ FUN_6f2ca570（83 条 ret 4）＝界面懒建臂 A：门 [arg1+0x10]==4 与
       [this+0x340] 经 0x6f0be360(·,1)→FUN_6f291650 查询→懒建 [this+0x2fc]（0x6f0909c0
       (ecx=全局类 0x6f979e58, edx=this, 0,0,0) 建 frame→FUN_6f2e1700(frame, 0x1a, this, 1)
       绑定→存 [this+0x2fc]）→bd830(frame+0xb4, slot=6, 0.1f, 0.1f, 1)→bd630(frame+0xb4, 1)
       →FUN_6f0573d0 出参对→FUN_6f2ec430 布局消费。
     - 站 0x6f2d3483 ∈ FUN_6f2d33f0（74 条 ret 4）＝同构 B（esi/edi 角色互换）：容器 [this+0x33c]
       经 FUN_6f2c12c0 查询，bd830 语境与 A 逐指令同参。
     - 站 0x6f2dd9b4 ∈ FUN_6f2dd920（82 条 ret 4）＝同构 C：容器 [this+0x338] 经 FUN_6f291650
       查询，bd830 语境与 A 逐指令同参；FUN_6f2ec430 参数带 [ebx+0x84]/[ebx+0x78]/setne([ebx+0x88])。
     - 站 0x6f2e4c84 ∈ FUN_6f2e4bd0（69 条 ret 8·arg1/arg2）＝九宫角选择臂：esi=this+0xb4
       内嵌子对象→vt+0x10 门→x 维 vt+0x18(esi) 返回 fadd arg1 后 comiss 0.8f([0x6f97b49c])
       seta bl（0.8f > X+offset）；y 维 vt+0x1c(esi) 返回 fsubr arg2 后 comiss 0.0f([0x6f950d84])
       seta al（(arg2−Y) > 0）→四分支 {bl,al}→slot∈{0,2,6,8}＝{x小,y小}→TL0/{x小,y大}→BL6/
       {x大,y小}→TR2/{x大,y大}→BR8（E-0140 事实① id%3=列/id/3=行 槽序三方对合）→
       FUN_6f0bcb50(esi,1) 条件失效薄体→bd830(esi, 角slot, arg1, arg2, 1)→bd630(esi,1)。
     - 站 0x6f3811ba ∈ FUN_6f380f40（277 条 ret 4·SEH）＝CInfoBar 构造体（vt 0x6f99197c，
       RTTI '.?AVCInfoBar@@'）：bd8a0 相对锚通道→bd960/bd7c0 邻锚→五子对象 0x6f090a60
       全局类 {0x6f98b66c/688/6a8/b774/b790}→Storm 分配 0x6f120628 五站 {0x134/0x148/0x124/
       0xe8/0xc4}→bd830([edi+0x14c], slot=8, 0.6f, 0.0f, 1)。
  ② ca630 池 0x6fbba124 归属域与 0x6f95d448 类名：
     - 0x6f95d448 RTTI='.?AVCFramePoint@@'（沿留②类名闭）。
     - 勘误候选（登记不翻原文·归 e0264 归属窗）：增补十八 A 节称「vtable=0x6f95d45c
       （CFramePoint 基类）」——0x6f95d45c RTTI 实为 '.?AVCFramePointAbsolute@@'；
       0x6f95d448（ca550 析构下转）才是 CFramePoint 再基类。
     - 0x6f95d470='.?AVCFramePointRelative@@'（增补十八一致）；0x6f99197c='.?AVCInfoBar@@'。
     - 池 0x6fbba124 落 .data 无文件 backing 区 [.data raw-end 0x6fbb8000, .data va-end 0x6fbfa63c)
       ＝运行期 BSS 单例。
     - 静态初始化器 FUN_6f09d4d0＝四池族连续构造 {0x6fbb9e60←eh 0x6fb7cd40, 0x6fbb9e4c←
       eh 0x6fb7cd20, 0x6fbba124←eh 0x6fb7cc78（与 ca630 eh 同源）, 0x6fbba138←eh 0x6fb7cc9c}
       全走 FUN_6f04d0f0(1, -2, eh)。
     - 薄桩 FUN_6f098940＝同池同参构造 {push 1; push -2; push 0x6fb7cc78; mov ecx,0x6fbba124;
       call 0x6f04d0f0; ret}。
     - 尾跳桩 0x6f944030＝{mov ecx,0x6fbba124; jmp 0x6f04d0e0}；安装站 0x6f002f50＝
       {push 0x80; push 0xc; mov ecx,0x6fbba124; call 0x6f04d0a0; push 0x6f944030;
       call 0x6f77121f; pop ecx; ret}。
     - imm32 直接引用普查＝.text 恰 6 站 {0x6f002f58, 0x6f09894a, 0x6f09d584, 0x6f0ca5e2(=ca5b0
       释放), 0x6f0ca63d(=ca630 分配·增补十八在档), 0x6f944031}。
零桥：只读盘面 Game.dll 字节；不启动任何进程、不 attach、零运行期探针、零视觉判读、
零 REA job、零 crates 触碰。

运行：python -I evidence/parsers/probe_render_tail4_ev.py [--write|--check]
摘要：evidence/summaries/render-tail4-ev.txt（确定性双跑同哈希）。
反汇编全文：.local/render-tail4-ev/（留盘不入仓）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

DLL = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join("evidence", "summaries", "render-tail4-ev.txt")
LOCAL_DUMP = os.path.join(".local", "render-tail4-ev")

PASS = []
FAILS = []


def check(name, cond, detail=""):
    if cond:
        PASS.append(name)
    else:
        FAILS.append("%s %s" % (name, detail))


def sections(data):
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
    optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
    base = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
    tbl = e_lfanew + 24 + optsz
    out = []
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        out.append((name, base + va, vsize, raw, rsize))
    return base, out


def va2off(secs, va):
    for name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def disasm_func(data, secs, entry_va, maxbytes=0x800):
    """线性反汇编到 ret+cc/序言（先例 probe_e0250e_bodies.py 规则）。"""
    off = va2off(secs, entry_va)
    code = data[off:off + maxbytes]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = False
    ins = []
    for i in md.disasm(code, entry_va):
        ins.append((i.address, i.size, i.mnemonic, i.op_str,
                    code[i.address - entry_va:i.address - entry_va + i.size]))
        if i.mnemonic == "ret":
            k = i.address - entry_va + i.size
            nxt = code[k:k + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def pin(ins, va, text, name):
    """站级钉：地址命中＋文本匹配。"""
    hit = [r for r in ins if r[0] == va]
    if not hit:
        check(name, False, "site 0x%08x not in body" % va)
        return None
    a, sz, mn, ops, bs = hit[0]
    got = ("%s %s" % (mn, ops)).strip()
    check(name, got == text, "got %r want %r" % (got, text))
    return hit[0]


def rtti_name(data, secs, vt_va):
    """vtable 前一 dword→COL→TypeDescriptor→名字。"""
    off = va2off(secs, vt_va - 4)
    col = struct.unpack_from("<I", data, off)[0]
    coff = va2off(secs, col)
    if coff is None:
        return col, ""
    ptd = struct.unpack_from("<I", data, coff + 12)[0]
    tdoff = va2off(secs, ptd)
    name = data[tdoff + 8:tdoff + 8 + 64].split(b"\0")[0].decode("ascii", "replace")
    return col, name


def f32(hex8):
    return struct.unpack("<f", struct.pack("<I", int(hex8, 16)))[0]


def main():
    data = open(DLL, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    check("S0.dll_sha256", sha == DLL_SHA, sha)
    base, secs = sections(data)

    # ---------- S1 五站宿主定位 ----------
    HOSTS = {0x6F2CA60A: (0x6F2CA570, 83), 0x6F2D3483: (0x6F2D33F0, 74),
             0x6F2DD9B4: (0x6F2DD920, 82), 0x6F2E4C84: (0x6F2E4BD0, 69),
             0x6F3811BA: (0x6F380F40, 277)}
    bodies = {}
    for site, (hstart, hcount) in HOSTS.items():
        b = disasm_func(data, secs, hstart)
        bodies[site] = b
        addrs = [r[0] for r in b]
        check("S1.host_%08x_start" % site, b[0][4] == b"\x55" and b[1][4] == b"\x8b\xec",
              b[0][4].hex() + b[1][4].hex())
        check("S1.host_%08x_count" % site, len(b) == hcount, len(b))
        check("S1.host_%08x_contains_site" % site, site in addrs, "site not in body")

    # ---------- S2 同构三联体（站①②③）----------
    # 门：cmp dword [arg+0x10], 4（①esi=[ebp+8]·②edi=[ebp+8]·③esi=[ebp+8]）
    pin(bodies[0x6F2CA60A], 0x6F2CA57D, "cmp dword ptr [esi + 0x10], 4", "S2.a_gate_cmp4")
    pin(bodies[0x6F2CA60A], 0x6F2CA587, "mov ecx, dword ptr [edi + 0x340]", "S2.a_container_340")
    pin(bodies[0x6F2CA60A], 0x6F2CA5CC, "mov ecx, 0x6f979e58", "S2.a_lazy_class")
    pin(bodies[0x6F2CA60A], 0x6F2CA5DD, "mov dword ptr [edi + 0x2fc], eax", "S2.a_store_2fc")
    pin(bodies[0x6F2D3483], 0x6F2D33FD, "cmp dword ptr [edi + 0x10], 4", "S2.b_gate_cmp4")
    pin(bodies[0x6F2D3483], 0x6F2D3407, "mov ecx, dword ptr [esi + 0x33c]", "S2.b_container_33c")
    pin(bodies[0x6F2D3483], 0x6F2D3445, "mov ecx, 0x6f979e58", "S2.b_lazy_class")
    pin(bodies[0x6F2D3483], 0x6F2D3456, "mov dword ptr [esi + 0x2fc], eax", "S2.b_store_2fc")
    pin(bodies[0x6F2DD9B4], 0x6F2DD92D, "cmp dword ptr [esi + 0x10], 4", "S2.c_gate_cmp4")
    pin(bodies[0x6F2DD9B4], 0x6F2DD937, "mov ecx, dword ptr [edi + 0x338]", "S2.c_container_338")
    pin(bodies[0x6F2DD9B4], 0x6F2DD976, "mov ecx, 0x6f979e58", "S2.c_lazy_class")
    pin(bodies[0x6F2DD9B4], 0x6F2DD987, "mov dword ptr [edi + 0x2fc], eax", "S2.c_store_2fc")
    # 懒建绑定：FUN_6f2e1700(frame, 0x1a, this, 1)
    pin(bodies[0x6F2CA60A], 0x6F2CA5D9, "push 0x1a", "S2.a_bind_slot1a")
    pin(bodies[0x6F2CA60A], 0x6F2CA5E3, "call 0x6f2e1700", "S2.a_bind_call")
    pin(bodies[0x6F2D3483], 0x6F2D3452, "push 0x1a", "S2.b_bind_slot1a")
    pin(bodies[0x6F2D3483], 0x6F2D345C, "call 0x6f2e1700", "S2.b_bind_call")
    pin(bodies[0x6F2DD9B4], 0x6F2DD983, "push 0x1a", "S2.c_bind_slot1a")
    pin(bodies[0x6F2DD9B4], 0x6F2DD98D, "call 0x6f2e1700", "S2.c_bind_call")
    # bd830 窗：ecx=[this+0x2fc]+0xb4; {esp}=0.1f; {esp+4}=0.1f; push 6; call bd830；bd630(+0xb4,1)
    for tag, bd, s2fc in [("a", 0x6F2CA60A, "edi"), ("b", 0x6F2D3483, "esi"),
                          ("c", 0x6F2DD9B4, "edi")]:
        b = bodies[bd]
        site = bd
        i = addrs_of = [r[0] for r in b].index(site)
        win = b[i - 7:i + 5]
        seq = [("%s %s" % (r[2], r[3])).strip() for r in win]
        want = [
            "mov ecx, dword ptr [%s + 0x2fc]" % s2fc,
            "push 1", "sub esp, 8", "add ecx, 0xb4",
            "mov dword ptr [esp + 4], 0x3dcccccd",
            "mov dword ptr [esp], 0x3dcccccd",
            "push 6", "call 0x6f0bd830",
            "mov ecx, dword ptr [%s + 0x2fc]" % s2fc,
            "push 1", "add ecx, 0xb4", "call 0x6f0bd630",
        ]
        check("S2.%s_bd830_window" % tag, seq == want, "got %s" % seq)
        # 随行 FUN_6f0573d0 出参对（a/c 有；b 亦有）
        pin(b, site + (0x6f0573d0 - 0x6f0bd830) if False else {"a": 0x6F2CA63D, "b": 0x6F2D34B6, "c": 0x6F2DD9E7}[tag],
            "call 0x6f0573d0", "S2.%s_573d0" % tag)

    # ---------- S3 九宫角选择臂（站④）----------
    b4 = bodies[0x6F2E4C84]
    check("S3.bd_ret8", b4[-1][2] == "ret" and b4[-1][3] == "8", b4[-1][2:4])
    pin(b4, 0x6F2E4BD6, "mov eax, dword ptr [ecx + 0xb4]", "S3.embedded_load")
    pin(b4, 0x6F2E4BE0, "lea esi, [ecx + 0xb4]", "S3.embedded_lea")
    pin(b4, 0x6F2E4BF0, "call dword ptr [eax + 0x10]", "S3.gate_vt10")
    # x 维：vt+0x18 → fadd arg1 → comiss 0.8f → seta bl（0.8f > X+offset）
    pin(b4, 0x6F2E4C01, "mov eax, dword ptr [eax + 0x18]", "S3.x_vt18")
    pin(b4, 0x6F2E4C04, "call eax", "S3.x_call")
    pin(b4, 0x6F2E4C06, "fadd dword ptr [ebp + 8]", "S3.x_fadd_arg1")
    pin(b4, 0x6F2E4C0F, "movss xmm0, dword ptr [0x6f97b49c]", "S3.x_threshold_load")
    pin(b4, 0x6F2E4C1D, "comiss xmm0, dword ptr [ebp - 4]", "S3.x_comiss")
    pin(b4, 0x6F2E4C21, "seta bl", "S3.x_seta")
    # y 维：vt+0x1c → fsubr arg2（ST0 = arg2 − ret）→ comiss 0.0f → seta al
    pin(b4, 0x6F2E4C17, "mov eax, dword ptr [eax + 0x1c]", "S3.y_vt1c")
    pin(b4, 0x6F2E4C24, "call eax", "S3.y_call")
    pin(b4, 0x6F2E4C26, "fsubr dword ptr [ebp + 0xc]", "S3.y_fsubr_arg2")
    pin(b4, 0x6F2E4C2E, "movss xmm0, dword ptr [ebp - 4]", "S3.y_reload")
    pin(b4, 0x6F2E4C33, "comiss xmm0, dword ptr [0x6f950d84]", "S3.y_comiss")
    pin(b4, 0x6F2E4C3A, "seta al", "S3.y_seta")
    # 四分支 {bl,al}→slot {0,6,2,8}
    pin(b4, 0x6F2E4C3D, "test ebx, ebx", "S3.branch_test_bl")
    pin(b4, 0x6F2E4C41, "test eax, eax", "S3.branch_test_al1")
    pin(b4, 0x6F2E4C45, "xor edi, edi", "S3.slot_tl0")
    pin(b4, 0x6F2E4C49, "mov edi, 6", "S3.slot_bl6")
    pin(b4, 0x6F2E4C50, "mov edi, 2", "S3.slot_tr2")
    pin(b4, 0x6F2E4C59, "mov edi, 8", "S3.slot_br8")
    # 条件失效薄体 FUN_6f0bcb50
    bcb = disasm_func(data, secs, 0x6F0BCB50)
    check("S3.bdcb50_count", len(bcb) == 13, len(bcb))
    check("S3.bdcb50_ret4", bcb[-1][2] == "ret" and bcb[-1][3] == "4", bcb[-1][2:4])
    pin(bcb, 0x6F0BCB56, "call 0x6f0bcca0", "S3.bdcb50_precall")
    pin(bcb, 0x6F0BCB5B, "cmp dword ptr [ebp + 8], 0", "S3.bdcb50_arg_gate")
    pin(bcb, 0x6F0BCB65, "call 0x6f0bd630", "S3.bdcb50_invalidate")
    # 站④窗：bdcb50(esi,1)→bd830(esi, edi, arg1, arg2, 1)→bd630(esi,1)
    i4 = [r[0] for r in b4].index(0x6F2E4C84)
    seq4 = [("%s %s" % (r[2], r[3])).strip() for r in b4[i4 - 11:i4 + 4]]
    want4 = [
        "push 1", "mov ecx, esi", "call 0x6f0bcb50",
        "movss xmm0, dword ptr [ebp + 0xc]", "mov ecx, esi", "push 1", "sub esp, 8",
        "movss dword ptr [esp + 4], xmm0", "movss xmm0, dword ptr [ebp + 8]",
        "movss dword ptr [esp], xmm0", "push edi", "call 0x6f0bd830",
        "push 1", "mov ecx, esi", "call 0x6f0bd630",
    ]
    check("S3.bd830_window", seq4 == want4, "got %s" % seq4)

    # ---------- S4 CInfoBar 构造体（站⑤）----------
    b5 = bodies[0x6F3811BA]
    pin(b5, 0x6F380F8C, "mov dword ptr [edi], 0x6f99197c", "S4.vtable_store")
    pin(b5, 0x6F380F92, "mov dword ptr [edi + 0x124], 1", "S4.field124_1")
    pin(b5, 0x6F380F9C, "mov dword ptr [edi + 0x128], 7", "S4.field128_7")
    pin(b5, 0x6F380FBA, "mov dword ptr [edi + 0x12c], 0", "S4.field12c_0")
    # 相对锚通道 bd8a0 信封 + bd960/bd7c0 邻锚
    pin(b5, 0x6F380FAE, "mov dword ptr [esp], 0x3e9e6666", "S4.bd8a0_const_0x3e9e6666")
    pin(b5, 0x6F380FB5, "push 6", "S4.bd8a0_push6a")
    pin(b5, 0x6F380FB8, "push 6", "S4.bd8a0_push6b")
    pin(b5, 0x6F380FC4, "call 0x6f0bd8a0", "S4.bd8a0_call")
    pin(b5, 0x6F380FCC, "mov dword ptr [esp], 0x3e40a3d7", "S4.bd960_const")
    pin(b5, 0x6F380FD3, "call 0x6f0bd960", "S4.bd960_call")
    pin(b5, 0x6F380FDB, "mov dword ptr [esp], 0x3de9999a", "S4.bd7c0_const")
    pin(b5, 0x6F380FE2, "call 0x6f0bd7c0", "S4.bd7c0_call")
    # 五子对象全局类族
    pin(b5, 0x6F380FEB, "mov ecx, 0x6f98b66c", "S4.sub0_class")
    pin(b5, 0x6F380FFF, "mov ecx, 0x6f98b688", "S4.sub1_class")
    pin(b5, 0x6F381013, "mov ecx, 0x6f98b6a8", "S4.sub2_class")
    pin(b5, 0x6F381027, "mov ecx, 0x6f98b774", "S4.sub3_class")
    pin(b5, 0x6F38103B, "mov ecx, 0x6f98b790", "S4.sub4_class")
    for va in [0x6F380FF0, 0x6F381004, 0x6F381018, 0x6F38102C, 0x6F381040]:
        pin(b5, va, "call 0x6f090a60", "S4.sub_creator_%08x" % va)
    # Storm 分配五站（0x6f120628）
    for va, want_size, slotname in [(0x6F381059, 0x134, "s134"), (0x6F381114, 0x148, "s148"),
                                    (0x6F38114D, 0x124, "s124"), (0x6F3811CD, 0xE8, "sE8"),
                                    (0x6F381250, 0xC4, "sC4")]:
        pin(b5, va, "call 0x6f120628", "S4.storm_%s_call" % slotname)
    # bd830 站窗：ecx=[edi+0x14c]; {esp}=0.6f; {esp+4}=0; push 8; call bd830
    i5 = [r[0] for r in b5].index(0x6F3811BA)
    seq5 = [("%s %s" % (r[2], r[3])).strip() for r in b5[i5 - 6:i5 + 1]]
    want5 = [
        "mov ecx, dword ptr [edi + 0x14c]", "push 1", "sub esp, 8",
        "mov dword ptr [esp + 4], 0", "mov dword ptr [esp], 0x3f19999a",
        "push 8", "call 0x6f0bd830",
    ]
    check("S4.bd830_window", seq5 == want5, "got %s" % seq5)

    # ---------- S5 RTTI 定名（沿留②＋勘误候选）----------
    for vt, want, tag in [(0x6F95D448, ".?AVCFramePoint@@", "cfpoint_base"),
                          (0x6F95D45C, ".?AVCFramePointAbsolute@@", "cfpoint_abs"),
                          (0x6F95D470, ".?AVCFramePointRelative@@", "cfpoint_rel"),
                          (0x6F99197C, ".?AVCInfoBar@@", "infobar")]:
        col, nm = rtti_name(data, secs, vt)
        check("S5.rtti_%s" % tag, nm == want, "got %r" % nm)

    # ---------- S6 池 0x6fbba124 归属域 ----------
    # BSS 判定：.data raw-end < 池 VA < .data va-end
    dsec = [s for s in secs if s[0] == ".data"][0]
    dname, dva, dvsz, draw, drsz = dsec
    raw_end = dva + drsz
    va_end = dva + dvsz
    check("S6.pool_bss", raw_end <= 0x6FBBA124 < va_end,
          "raw_end=%08x va_end=%08x" % (raw_end, va_end))
    # imm32 直接引用普查＝.text 恰 6 站
    tsec = [s for s in secs if s[0] == ".text"][0]
    tname, tva, tvsz, traw, trsz = tsec
    needle = struct.pack("<I", 0x6FBBA124)
    blob = data[traw:traw + trsz]
    hits = []
    pos = 0
    while True:
        j = blob.find(needle, pos)
        if j < 0:
            break
        hits.append(tva + j)
        pos = j + 1
    want_hits = sorted([0x6F002F58, 0x6F09894A, 0x6F09D584, 0x6F0CA5E2, 0x6F0CA63D, 0x6F944031])
    check("S6.pool_imm_refs_6", sorted(hits) == want_hits,
          "got %s" % [hex(x) for x in sorted(hits)])
    # 静态初始化器 FUN_6f09d4d0 四池族序列
    bd = disasm_func(data, secs, 0x6F09D4D0)
    for va, want in [(0x6F09D558, "push 0x6fb7cd40"), (0x6F09D55D, "mov ecx, 0x6fbb9e60"),
                     (0x6F09D56B, "push 0x6fb7cd20"), (0x6F09D570, "mov ecx, 0x6fbb9e4c"),
                     (0x6F09D57E, "push 0x6fb7cc78"), (0x6F09D583, "mov ecx, 0x6fbba124"),
                     (0x6F09D591, "push 0x6fb7cc9c"), (0x6F09D596, "mov ecx, 0x6fbba138")]:
        pin(bd, va, want, "S6.init_%08x" % va)
    for va in [0x6F09D562, 0x6F09D575, 0x6F09D588, 0x6F09D59B]:
        pin(bd, va, "call 0x6f04d0f0", "S6.init_alloc_%08x" % va)
    # 薄桩 FUN_6f098940
    bs = disasm_func(data, secs, 0x6F098940)
    check("S6.thunk_count", len(bs) == 6, len(bs))
    seq6 = [("%s %s" % (r[2], r[3])).strip() for r in bs]
    check("S6.thunk_seq", seq6 == ["push 1", "push -2", "push 0x6fb7cc78",
                                   "mov ecx, 0x6fbba124", "call 0x6f04d0f0", "ret"],
          "got %s" % seq6)
    # 尾跳桩 0x6f944030（capstone 转录钉：jmp 目标 0x6f04d0e0）
    off = va2off(secs, 0x6F944030)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    stub_ins = list(md.disasm(data[off:off + 10], 0x6F944030))
    stub_seq = [("%s %s" % (i.mnemonic, i.op_str)).strip() for i in stub_ins]
    check("S6.tail_stub_seq", stub_seq == ["mov ecx, 0x6fbba124", "jmp 0x6f04d0e0"],
          "got %s" % stub_seq)
    # 安装站 0x6f002f50
    bi = disasm_func(data, secs, 0x6F002F50)
    seq7 = [("%s %s" % (r[2], r[3])).strip() for r in bi[:8]]
    check("S6.install_seq", seq7 == ["push 0x80", "push 0xc", "mov ecx, 0x6fbba124",
                                     "call 0x6f04d0a0", "push 0x6f944030", "call 0x6f77121f",
                                     "pop ecx", "ret"],
          "got %s" % seq7)
    # 分配/释放真消费站 join（ca630/ca5b0 域 imm 已在普查 6 站内）
    bca = disasm_func(data, secs, 0x6F0CA5B0)
    pin(bca, 0x6F0CA5B5, "call dword ptr [eax + 0xc]", "S6.ca5b0_vt0xc_gate")
    pin(bca, 0x6F0CA5D7, "call dword ptr [eax]", "S6.ca5b0_vt0_dtor")
    pin(bca, 0x6F0CA5D9, "push 0x28", "S6.ca5b0_elem_size_0x28")
    pin(bca, 0x6F0CA5DB, "push 0x6f95d480", "S6.ca5b0_deleter_tag")
    pin(bca, 0x6F0CA5E1, "mov ecx, 0x6fbba124", "S6.ca5b0_pool_load")
    pin(bca, 0x6F0CA5E6, "call 0x6f04d1f0", "S6.ca5b0_free_call")

    # ---------- S7 float 常量族 ----------
    for hex8, want, tag in [("3dcccccd", 0.1, "a"), ("3f19999a", 0.6, "b"),
                            ("3e9e6666", 0.309375, "c"), ("3e40a3d7", 0.188125, "d"),
                            ("3de9999a", 0.1140625, "e"), ("3e03126f", 0.128, "f"),
                            ("3e333333", 0.175, "g"), ("3c87ae14", 0.016562499, "h"),
                            ("3c800000", 0.015625, "i"), ("3c3851ec", 0.01125, "j"),
                            ("3d9d70a4", 0.076875, "k")]:
        check("S7.f_%s" % tag, abs(f32(hex8) - want) < 1e-6, "%g" % f32(hex8))
    for va, hex8, tag in [(0x6F97B49C, "cdcc4c3f", "x_threshold_0p8"),
                          (0x6F950D84, "00000000", "y_threshold_0p0")]:
        off = va2off(secs, va)
        got = data[off:off + 4].hex()
        check("S7.mem_%s" % tag, got == hex8, got)
        check("S7.mem_%s_val" % tag, abs(struct.unpack_from("<f", data, off)[0] - (0.8 if "0p8" in tag else 0.0)) < 1e-6,
              "%g" % struct.unpack_from("<f", data, off)[0])

    # ---------- S8 callers 总谱（E8+E9 双码）----------
    want_sites = [0x6F2CA60A, 0x6F2D3483, 0x6F2DD9B4, 0x6F2E4C84, 0x6F374F77,
                  0x6F378332, 0x6F378393, 0x6F3811BA, 0x6F3ABD7C]
    jhits = []
    for name, sva, vsize, raw, rsize in secs:
        if name != ".text":
            continue
        code = data[raw:raw + rsize]
        for i in range(len(code) - 5):
            b = code[i]
            if b == 0xE8 or b == 0xE9:
                rel = struct.unpack_from("<i", code, i + 1)[0]
                if sva + i + 5 + rel == 0x6F0BD830:
                    jhits.append(sva + i)
    check("S8.callers_9", sorted(jhits) == sorted(want_sites),
          "got %s" % [hex(x) for x in sorted(jhits)])
    nref = 0
    pos = 0
    while True:
        j = data.find(struct.pack("<I", 0x6F0BD830), pos)
        if j < 0:
            break
        nref += 1
        pos = j + 1
    check("S8.dword_refs_zero", nref == 0, nref)

    # ---------- 反汇编全文留盘 ----------
    os.makedirs(LOCAL_DUMP, exist_ok=True)
    for label, body, va in [("host_a_6f2ca570", bodies[0x6F2CA60A], 0x6F2CA570),
                            ("host_b_6f2d33f0", bodies[0x6F2D3483], 0x6F2D33F0),
                            ("host_c_6f2dd920", bodies[0x6F2DD9B4], 0x6F2DD920),
                            ("host_d_6f2e4bd0", b4, 0x6F2E4BD0),
                            ("host_e_6f380f40", b5, 0x6F380F40),
                            ("bdcb50", bcb, 0x6F0BCB50),
                            ("pool_init_6f09d4d0", bd, 0x6F09D4D0),
                            ("pool_thunk_6f098940", bs, 0x6F098940),
                            ("pool_install_6f002f50", bi, 0x6F002F50),
                            ("ca5b0", bca, 0x6F0CA5B0)]:
        with open(os.path.join(LOCAL_DUMP, "disasm_%s.txt" % label), "w",
                  encoding="utf-8", newline="\n") as fh:
            fh.write("entry 0x%08x  count %d\n" % (va, len(body)))
            for a, sz, mn, ops, bsx in body:
                fh.write("0x%08x: %s %s   ; %s\n" % (a, mn, ops, bsx.hex()))

    # ---------- 摘要 ----------
    SUM = []
    SUM.append("RENDER-TAIL4-EV render/worldrender 台账 R124（e0264 域 R122 沿留①②＝bd830 callers 语境体级＋锚制点池归属域）")
    SUM.append("零桥 PE 直读＋capstone；零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 REA job 零 crates")
    SUM.append("Game.dll sha256 %s" % DLL_SHA)
    SUM.append("PASS %d / FAIL %d" % (len(PASS), len(FAILS)))
    SUM.append("")
    if FAILS:
        for f in FAILS:
            SUM.append("FAIL " + f)
    else:
        SUM.append("ALL CHECKS PASS")

    _digest_src = "\n".join(SUM) + "\n"
    _digest = hashlib.sha256(_digest_src.encode("utf-8")).hexdigest()
    SUM.append("")
    SUM.append("sha256(summary) = %s" % _digest)

    mode = "--check" if "--check" in sys.argv else ("--write" if "--write" in sys.argv else "")
    print("\n".join(SUM))
    if mode == "--write":
        os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(_digest_src)
        print("written:", SUMMARY)
    elif mode == "--check":
        with open(SUMMARY, "r", encoding="utf-8", newline="") as fh:
            prev = fh.read()
        same = hashlib.sha256(prev.encode("utf-8")).hexdigest() == _digest
        print("check same =", same)
        if not same:
            sys.exit(1)


if __name__ == "__main__":
    main()
