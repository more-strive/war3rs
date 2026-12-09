#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0326 增补三（PRE2-RES-EV 2026-12-09）零桥探针：消费注记五沿留④⑤⑥⑦清账。

取证面（零 REA job、零 War3.exe 启动/attach、纯静态 PE + Capstone）：
  Q1 kind 字节（节点 +0xb0）：写站=基类 ctor FUN_6f781fb0 寄存器形（全 .text 无立即数直写的机理）；
     值映射链=标签分派器 FUN_6f81b330→逐标签读体（doc 向量基）→FUN_6f774c20 组 HANIM 源结构→
     工厂 FUN_6f7855c0 八数组构造器（ctor+析构+步长）→七子类 ctor `push N`→基类写 +0xb0。
     映射：HELP=0/LITE=1/ATCH=2/BONE=3/PREM=4/PRE2=5/RIBB=6/EVTS=7（E-0302 事实⑳ ctor 族在库，本件补链）。
  Q2 生命周期（沿留⑤）：+0x94 bit0x10=复杂体旗（CModelComplex_ ctor 恒传 0x10/简单体首装传 0）；
     主对象构建 W1=13e0f0（经 e790，1260c0 全量编排，1261d0 分类门 1292e0 选复杂/简单支）；
     派生克隆 W2=132190（每消费方 12a3c0→12a5c0→130d90 init 序末站；动画对象克隆 785b30 旗 0x80）；
     销毁链=vt[0] 125350→1307b0（逐发射器 199dd0 池+199af0 回收，旗 +0x194|=0x100；RIBB/PREM 带逐项；
     基类 130660）→vt[1] 128b40→04d1f0 池释放。
  Q3 dt 生产方（沿留⑥）：FUN_6f77a1e0（CAnim::Update）每帧写满三带全部槽：
     PRE2 [anim+0x9c]+i*0x8c+0x88、PREM [+0x94]+i*0x80+0x7c、RIBB [+0xa4]+i*0x74+0x70；
     dt=([anim+0x54]&0x20 ? 0 : (now−[anim+0x4c])×[0x6fb6a7a0])，now=[0x6fbdabe4]（6f154930），
     步门旗 0x8→dt=0，序列步 [anim+0x48]×[0x6fb6a7a0]→[+0x50]，带门旗 0x80（仅 CAnimComplex_ ctor 传）
     下再 ×[0x6f956678](0.001)；写站仅复杂动画（12ee90 门 [ro+0x94]&0x10）。
     FUN_6f05df90 体级=事件槽订阅（b360：节点{+8 fn,+0xc arg,+0x10 f32 键}按 f32 升序插槽；
     edx=事件号非周期）；执行器 ae90 逐订阅者 fn(payload,arg)；上下文启动 fca0 一次性派槽 7→
     运行 0x6f0280e0（引擎初始化体，含偏好批量 026df0@0x6f028438）；完成泵 fb10 槽3→态2→槽4
     （清理体 0x6f027700）。⇒ 勘误候选：E-0180 事实⑤/E-0313 EV6 §B「1000.0f 周期条目」实为
     订阅排序键（执行器不读作周期）；批量点=调度线程上上下文启动事件一次性执行，非每秒重放。
  Q4 纹理施加站（沿留⑦）：安装体真站=0x6f13e3c6 FUN_6f197450（名→纹理装载器，E-0252 在档）
     ←0x6f13e427 FUN_6f19efc0（发射器绑定：旧 [+0x18c] 释放、新纹理挂引用、24B 渲染态→[+0x16c]）；
     源=[doc+0x12f4] TEXS 带（条目步 0x10c，名@条目+0（数组+4 起）、旗@+0x108 bit0/1→装载旗<<2），
     texture_id=[record+0x204]（[ebx+0x144]）；replaceable_id=[ebx+0x150] 安装体零读（负结论带界）；
     任务书⑦两站勘正：FUN_6f19ef80=生命段颜色 setter（段基 +0xb4+i*0x54）、FUN_6f1a1310=生命段
     时间域 setter（[+0x48]/[+0x4c]/[+0x20]=end−start）——均非纹理站；
     分类器 193690=无'.'→3／'.tga'→0／'.blp'→1／其他扩展→3（E-0252「1/3」互换勘误候选）；
     case3 经安装体栈参回调对象 vtable+0xc 报错（串 0x6f964c90）后返 0；安装体对 197450 返回值
     无空判、直接 197840=[tex+0xc]（结果弃置）——失败是否可达取决于 6f0e37e0 缺档行为＝沿留带界。

确定性：无时间戳、全表定序；双跑同 sha256。
用法: python -I probe_e0326x_pre2_res.py --write <摘要路径>   # 产摘要
      python -I probe_e0326x_pre2_res.py --check <摘要路径>   # 校验逐字节同
      （无参数=打印摘要到 stdout）
"""

import hashlib
import os
import struct
import sys

from capstone import CS_ARCH_X86, CS_MODE_32, Cs

EXPECTED_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
DEFAULT_DLL = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

RAW = open(DEFAULT_DLL, "rb").read()
DLL_SHA256 = hashlib.sha256(RAW).hexdigest()
_E = struct.unpack_from("<I", RAW, 0x3C)[0]
_NSEC = struct.unpack_from("<H", RAW, _E + 6)[0]
_OPTSZ = struct.unpack_from("<H", RAW, _E + 20)[0]
BASE = struct.unpack_from("<I", RAW, _E + 24 + 28)[0]
SECS = []
for _i in range(_NSEC):
    _s = RAW[_E + 24 + _OPTSZ + 40 * _i: _E + 24 + _OPTSZ + 40 * (_i + 1)]
    _vsize, _va, _rsize, _roff = struct.unpack_from("<4I", _s, 8)
    SECS.append((_s[:8].rstrip(b"\0").decode("ascii", "replace"), _va, _vsize, _roff, _rsize))
MD = Cs(CS_ARCH_X86, CS_MODE_32)

TEXT = SECS[0]
TLO = BASE + TEXT[1]


def va2off(va):
    rva = va - BASE
    for _n, va0, _v, roff, rsz in SECS:
        if va0 <= rva < va0 + rsz:
            return roff + (rva - va0)
    return None


def rd(va, n):
    o = va2off(va)
    if o is None:
        raise ValueError("unmapped VA %#x" % va)
    return RAW[o:o + n]


def u32(va):
    return struct.unpack("<I", rd(va, 4))[0]


def f32(va):
    return struct.unpack("<f", rd(va, 4))[0]


def cstr(va, n=200):
    o = va2off(va)
    return RAW[o:o + n].split(b"\0", 1)[0].decode("latin1") if o is not None else None


def ins_at(va, n=16):
    for ins in MD.disasm(rd(va, n), va):
        return "%s %s" % (ins.mnemonic, ins.op_str)
    return "<invalid>"


def find_callers(target):
    blob = RAW[TEXT[3]:TEXT[3] + TEXT[4]]
    hits = []
    i = 0
    n = len(blob)
    while True:
        i = blob.find(b"\xe8", i)
        if i < 0 or i + 5 > n:
            break
        rel = struct.unpack_from("<i", blob, i + 1)[0]
        site = TLO + i
        if site + 5 + rel == target:
            hits.append(site)
        i += 1
    return hits


def body_has(entry, end, needle_mn, needle_ops):
    o = va2off(entry)
    code = RAW[o:o + (end - entry)]
    for ins in MD.disasm(code, entry):
        if ins.mnemonic == needle_mn and (needle_ops is None or ins.op_str == needle_ops):
            return ins.address
    return None


def func_ins(entry, end):
    o = va2off(entry)
    return list(MD.disasm(RAW[o:o + (end - entry)], entry))


def func_end(entry):
    """线性到 ret 后跟 int3（与 zero_disasm_func 同规则）。"""
    o = va2off(entry)
    code = RAW[o:o + 0x8000]
    for ins in MD.disasm(code, entry):
        if ins.mnemonic == "ret":
            nxt = code[ins.address - entry + ins.size: ins.address - entry + ins.size + 1]
            if nxt[:1] == b"\xcc":
                return ins.address + ins.size
    return entry + 0x8000


def rtti_name(vft):
    try:
        prev = u32(vft - 4)
        sig, off, cd, ptd, pcd = struct.unpack("<5I", rd(prev, 20))
        if sig != 0:
            return None
        return cstr(ptd + 8)
    except Exception:
        return None


# ---------- 摘要框架 ----------

PASSES = 0
FAILS = 0
LINES = []


def check(name, cond, detail):
    global PASSES, FAILS
    if cond:
        PASSES += 1
        status = "PASS"
    else:
        FAILS += 1
        status = "FAIL"
    LINES.append("%s %s %s" % (status, name, detail))


def section(title):
    LINES.append("")
    LINES.append("== %s ==" % title)


# ---------- Q1 kind 字节 ----------

TAG_DISPATCHER = 0x6F81B330
TAG_DISPATCHER_END = 0x6F81B619

# (tag, 读体, doc 向量基, 基址寄存器名, add 指令地址)
TAG_READERS = [
    (0x504C4548, 0x6F832300, 0x3260, "edi", 0x6F832325),
    (0x4554494C, 0x6F8319F0, 0x30DC, "ebx", 0x6F831A18),
    (0x4C444F4D, 0x6F8227B0, 0x4544, "edi", 0x6F837D05),
    (0x48435441, 0x6F832BE0, 0x33D8, "edi", 0x6F832C03),
    (0x454E4F42, 0x6F82F6E0, 0x2610, "edi", 0x6F82F70B),
    (0x4D455250, 0x6F834910, 0x42D0, "ebx", 0x6F834938),
    (0x32455250, 0x6F836D80, 0x4C10, "ebx", 0x6F836DA8),
    (0x42424952, 0x6F83B730, 0x55E8, "ebx", 0x6F83B758),
    (0x53545645, 0x6F8387E0, 0x4624, "eax", 0x6F8387FF),
]

# 工厂 FUN_6f7855c0 的八数组构造器：(push 序, 类型名, 数组构造器, 元素 ctor, 元素 dtor, 步长)
# 由 loader 体内 `call 0x6f771ab4` 前三 push 断言。
ARRAY_LOADERS = [
    (0x6F787D00, "HELP", 0x6F784CC0, 0x6F783BE0, 0xC4),
    (0x6F786D40, "BONE", 0x6F780FF0, 0x6F782D00, 0xC8),
    (0x6F7878C0, "LITE", 0x6F781C00, 0x6F783950, 0x188),
    (0x6F787B30, "ATCH", 0x6F781EE0, 0x6F783B70, 0xE4),
    (0x6F787180, "PREM", 0x6F781780, 0x6F783650, 0x188),
    (0x6F787000, "PRE2", 0x6F781480, 0x6F783430, 0x1A8),
    (0x6F787DF0, "RIBB", 0x6F7820C0, 0x6F783C10, 0x16C),
    (0x6F787300, "EVTS", 0x6F781A30, 0x6F783830, 0xDC),
]

TYPE_ID_PUSH = {
    1: 0x6F781C00, 2: 0x6F781EE0, 3: 0x6F780FF0,
    4: 0x6F781780, 5: 0x6F781480, 6: 0x6F7820C0, 7: 0x6F781A30,
}
TYPE_RTTI = {
    1: ".?AUCAnimLightObj@@", 2: ".?AUCAnimModelObj@@", 3: ".?AUCAnimBoneObj@@",
    4: ".?AUCAnimEmitterObj@@", 5: ".?AUCAnimEmitter2Obj@@", 6: ".?AUCAnimRibbonObj@@",
    7: ".?AUCAnimEventObj@@",
}


def q1_kind_byte():
    section("Q1 kind 字节（节点 +0xb0）写站与值映射")
    # 写站：基类 ctor 寄存器形（全 .text 无 `mov byte ptr [reg+0xb0], imm` 直写 ⇒ 上窗普查假阴性机理）
    check("Q1_write_site_781fc1", ins_at(0x6F781FC1) == "mov byte ptr [esi + 0xb0], al", ins_at(0x6F781FC1))
    check("Q1_typeid_from_stack_arg", ins_at(0x6F781FBE) == "mov al, byte ptr [ebp + 8]", ins_at(0x6F781FBE))
    # 标签分派器入口与缺省臂
    check("Q1_disp_entry_help_cmp", ins_at(0x6F81B336) == "cmp ecx, 0x504c4548", ins_at(0x6F81B336))
    check("Q1_disp_default_8ae880", ins_at(0x6F81B5F5).startswith("call 0x6f8ae880"), ins_at(0x6F81B5F5))
    check("Q1_disp_default_vt_c", ins_at(0x6F81B5EA) == "call dword ptr [ecx + 0xc]", ins_at(0x6F81B5EA))
    # 逐标签：分派器体内存在 cmp ecx,tag 与 call 读体；读体头部 add 基,docoff
    d_lo, d_hi = va2off(TAG_DISPATCHER), va2off(TAG_DISPATCHER_END)
    d_code = RAW[d_lo:d_hi]
    for tag, body, docoff, reg, add_site in TAG_READERS:
        hit_cmp = any(i.mnemonic == "cmp" and i.op_str == "ecx, 0x%x" % tag for i in MD.disasm(d_code, TAG_DISPATCHER))
        hit_call = any(i.mnemonic == "call" and i.op_str == "0x%08x" % body for i in MD.disasm(d_code, TAG_DISPATCHER))
        check("Q1_tag_%08x_dispatcher" % tag, hit_cmp and hit_call, "cmp=%s call=%s" % (hit_cmp, hit_call))
        expect = "add %s, 0x%x" % (reg, docoff)
        check("Q1_tag_%08x_reader_base" % tag, ins_at(add_site) == expect, "%s @0x%08x" % (ins_at(add_site), add_site))
    # PRE2 读体记录步 0x210
    hit210 = body_has(0x6F836D80, func_end(0x6F836D80), "imul", "ecx, eax, 0x210")
    check("Q1_pre2_reader_stride_210", hit210 == 0x6F836DFF, "imul 0x210 @0x%08x" % (hit210 or 0))
    # HANIM 源结构组装（FUN_6f774c20 读 doc 计数域）
    for va, expect in [
        (0x6F774C5E, "mov eax, dword ptr [esi + 0x3264]"),   # HELP 计数
        (0x6F774C4D, "mov ecx, dword ptr [esi + 0x2614]"),   # BONE 计数
        (0x6F774C58, "add ecx, dword ptr [esi + 0x5460]"),   # BONE + 旗 bit0 附加
        (0x6F774C70, "mov eax, dword ptr [esi + 0x30e0]"),   # LITE 计数（bit1 清时）
        (0x6F774C7F, "mov eax, dword ptr [esi + 0x33dc]"),   # ATCH 计数
        (0x6F774CA4, "mov eax, dword ptr [esi + 0x4628]"),   # EVTS 计数
        (0x6F774C88, "mov eax, dword ptr [esi + 0x42d4]"),   # PREM 计数
        (0x6F774C91, "mov eax, dword ptr [esi + 0x4c14]"),   # PRE2 计数
        (0x6F774C9A, "mov eax, dword ptr [esi + 0x55ec]"),   # RIBB 计数
        (0x6F774CDC, "call 0x6f7855c0"),                     # 工厂
    ]:
        check("Q1_hanim_src_%08x" % va, ins_at(va) == expect, ins_at(va))
    # 工厂八数组构造器：call 6f771ab4 前三 push = (stride, ctor, dtor)
    for loader, name, ctor, dtor, stride in ARRAY_LOADERS:
        end = func_end(loader)
        ins_list = func_ins(loader, end)
        idx = None
        for k, i in enumerate(ins_list):
            if i.mnemonic == "call" and i.op_str == "0x6f771ab4":
                idx = k
                break
        pushes = []
        for j in range(idx - 1, -1, -1):
            i = ins_list[j]
            if i.mnemonic == "push" and i.op_str.startswith("0x") and len(pushes) < 3:
                pushes.append(int(i.op_str, 16))
            if len(pushes) == 3:
                break
        ok = len(pushes) == 3 and pushes[0] == stride and pushes[1] == ctor and pushes[2] == dtor
        check("Q1_loader_%s_ctor_dtor_stride" % name, ok,
              "push(dtor=0x%x, ctor=0x%x, stride=0x%x)" % (pushes[2] if len(pushes) > 2 else 0,
                                                           pushes[1] if len(pushes) > 1 else 0,
                                                           pushes[0] if pushes else 0))
    # 七子类 ctor：push N + call 基类 + RTTI（E-0302 事实⑳ K0 在库，本件复钉 push 站）
    for tid, ctor in TYPE_ID_PUSH.items():
        check("Q1_ctor_type%d_push" % tid, ins_at(ctor + 1) == "push %d" % tid, ins_at(ctor + 1))
        check("Q1_ctor_type%d_call_base" % tid, ins_at(ctor + 5).startswith("call 0x6f781fb0"), ins_at(ctor + 5))
        vt = u32(ctor + 0) if False else None  # vtable 由函数体内 mov 写，不在入口
    # vtable/RTTI 复钉（E-0302 K0 表）
    for tid, vft in {1: 0x6FA5CFC8, 2: 0x6FA5CFD0, 3: 0x6FA5CFC0, 4: 0x6FA5CFD8,
                     5: 0x6FA5CFE0, 6: 0x6FA5CFE8, 7: 0x6FA5CFB8}.items():
        check("Q1_type%d_rtti" % tid, rtti_name(vft) == TYPE_RTTI[tid], "%s" % rtti_name(vft))
    # db20 跳表×typeId 对合：case1=LITE（0x6f77db55）/case2=ATCH（daa0）/case5=PRE2（E-0326 事实⑩已钉 5）
    tbl = [u32(0x6F77DEF0 + 4 * i) for i in range(8)]
    check("Q1_jumptable_case1_site", tbl[1] == 0x6F77DB55, "case1=0x%08x（光源位算臂=LITE typeId 1）" % tbl[1])
    check("Q1_jumptable_case2_site", tbl[2] == 0x6F77DB48 and ins_at(0x6F77DB48) == "call 0x6f77daa0",
          "case2→0x6f77daa0（=ATCH typeId 2；E-0326 增补二事实⑩『LITE』标注勘误候选）")


# ---------- Q2 生命周期 ----------

def q2_lifecycle():
    section("Q2 生命周期：主对象 W1 vs 派生克隆 W2 与销毁/池回收（沿留⑤）")
    # 就绪位：+0x94 bit0x10 由基构造器实参承载
    check("Q2_cmodel_ctor_flags_arg", ins_at(0x6F121997) == "mov dword ptr [ecx + 0x94], eax", ins_at(0x6F121997))
    check("Q2_complex_ctor_push_10", ins_at(0x6F1219C1) == "push 0x10", ins_at(0x6F1219C1))
    check("Q2_simple_firstinstall_push0", ins_at(0x6F12823D) == "push 0", ins_at(0x6F12823D))
    # 12a5c0 双支（复杂池 A / 简单池 B）
    check("Q2_12a5cb_test_10", ins_at(0x6F12A5CB) == "test byte ptr [edi + 0x94], 0x10", ins_at(0x6F12A5CB))
    check("Q2_12a5de_pool_A", "ecx, 0x6fbc6ab4" in ins_at(0x6F12A5DE), ins_at(0x6F12A5DE))
    check("Q2_12a5ee_ctor_A", ins_at(0x6F12A5F0).startswith("call 0x6f1219c0"), ins_at(0x6F12A5F0))
    check("Q2_12a5f8_vt_A", ins_at(0x6F12A5F8) == "mov dword ptr [esi], 0x6f96175c", ins_at(0x6F12A5F8))
    check("Q2_12a5fe_init_130d90", ins_at(0x6F12A5FE).startswith("call 0x6f130d90"), ins_at(0x6F12A5FE))
    check("Q2_12a611_pool_B", "ecx, 0x6fbc6b44" in ins_at(0x6F12A611), ins_at(0x6F12A611))
    check("Q2_12a625_ctor_B", ins_at(0x6F12A625).startswith("call 0x6f121880"), ins_at(0x6F12A625))
    check("Q2_12a62a_vt_B", ins_at(0x6F12A62A) == "mov dword ptr [esi], 0x6f9617d0", ins_at(0x6F12A62A))
    check("Q2_12a640_init_130cd0", ins_at(0x6F12A640).startswith("call 0x6f130cd0"), ins_at(0x6F12A640))
    # 1261d0 分类门与两支
    check("Q2_1261dc_gate_13dba0", ins_at(0x6F1261DC).startswith("call 0x6f13dba0"), ins_at(0x6F1261DC))
    check("Q2_1261f0_classify_1292e0", ins_at(0x6F1261F0).startswith("call 0x6f1292e0"), ins_at(0x6F1261F0))
    check("Q2_1261f9_je_simple", ins_at(0x6F1261F9) == "je 0x6f126216", ins_at(0x6F1261F9))
    check("Q2_1261fb_alloc_A", ins_at(0x6F1261FB).startswith("call 0x6f128140"), ins_at(0x6F1261FB))
    check("Q2_12620f_full_1260c0", ins_at(0x6F12620F).startswith("call 0x6f1260c0"), ins_at(0x6F12620F))
    check("Q2_126216_alloc_B", ins_at(0x6F126216).startswith("call 0x6f128220"), ins_at(0x6F126216))
    check("Q2_12622a_light_1264e0", ins_at(0x6F12622A).startswith("call 0x6f1264e0"), ins_at(0x6F12622A))
    # 分类器 1292e0（复杂判定链）
    for va, expect in [
        (0x6F1292E6, "mov eax, dword ptr [esi + 0x3264]"),
        (0x6F1292EC, "add eax, dword ptr [esi + 0x2614]"),
        (0x6F1292F2, "cmp eax, dword ptr [esi + 0x2508]"),
        (0x6F1292FA, "call 0x6f128080"),
        (0x6F129303, "cmp dword ptr [esi + 0x1b5c], eax"),
        (0x6F12930B, "cmp dword ptr [esi + 0x4548], eax"),
        (0x6F129313, "test bl, 8"),
    ]:
        check("Q2_classify_%08x" % va, ins_at(va) == expect, ins_at(va))
    # W1 站（e790→13e0f0 在 1260c0 内，唯一调用站）
    got = find_callers(0x6F13E790)
    check("Q2_e790_caller_unique_126113", got == [0x6F126113], [hex(x) for x in got])
    check("Q2_e79a_jmp_13e0f0", ins_at(0x6F13E79A) == "jmp 0x6f13e0f0", ins_at(0x6F13E79A))
    # W2 链：130cd0 首站克隆动画对象（785b30，旗 0x80=dt 写带门）
    check("Q2_130cda_src_anim", "ecx, dword ptr [edi + 0x98]" in ins_at(0x6F130CDA), ins_at(0x6F130CDA))
    check("Q2_130ce4_clone_anim_785b30", ins_at(0x6F130CE4).startswith("call 0x6f785b30"), ins_at(0x6F130CE4))
    check("Q2_130cf1_store_anim", ins_at(0x6F130CF1) == "mov dword ptr [esi + 0x98], eax", ins_at(0x6F130CF1))
    check("Q2_785b3e_test_80", ins_at(0x6F785B3E) == "test byte ptr [edi + 0x54], 0x80", ins_at(0x6F785B3E))
    check("Q2_7811a1_push_80", ins_at(0x6F7811A1) == "push 0x80", ins_at(0x6F7811A1))
    check("Q2_7811ad_vt_canimcomplex", ins_at(0x6F7811AD) == "mov dword ptr [esi], 0x6fa5d028", ins_at(0x6F7811AD))
    check("Q2_rtti_canimcomplex", rtti_name(0x6FA5D028) == ".?AUCAnimComplex_@@", "%s" % rtti_name(0x6FA5D028))
    # 销毁链
    check("Q2_vtA0_125350", u32(0x6F96175C) == 0x6F125350 and ins_at(0x6F125356).startswith("call 0x6f1307b0"),
          "vt[0]=0x%08x body=call 0x6f1307b0" % u32(0x6F96175C))
    check("Q2_vtB0_125320", u32(0x6F9617D0) == 0x6F125320 and ins_at(0x6F125326).startswith("call 0x6f130660"),
          "vt[0]=0x%08x body=call 0x6f130660" % u32(0x6F9617D0))
    check("Q2_vtA1_pool_free_A", u32(0x6F961760) == 0x6F128B40 and "ecx, 0x6fbc6ab4" in ins_at(0x6F128B4E),
          "vt[1]=0x%08x pool=0x6fbc6ab4" % u32(0x6F961760))
    check("Q2_vtB1_pool_free_B", u32(0x6F9617D4) == 0x6F128B20 and "ecx, 0x6fbc6b44" in ins_at(0x6F128B2E),
          "vt[1]=0x%08x pool=0x6fbc6b44" % u32(0x6F9617D4))
    check("Q2_rtti_roA", rtti_name(0x6F96175C) == ".?AV?$TAllocatedHandleObjectLeaf@VCModelComplex_@@$0IA@@@",
          "%s" % rtti_name(0x6F96175C))
    check("Q2_rtti_roB", rtti_name(0x6F9617D0) == ".?AV?$TAllocatedHandleObjectLeaf@VCModel@@$0BAA@@@",
          "%s" % rtti_name(0x6F9617D0))
    # 1307b0：发射器 holder 逐项回收 + RIBB/PREM 带 + 基类
    for va, expect in [
        (0x6F130833, None),  # 占位：改为显式断言
    ]:
        pass
    check("Q2_dtor_holder_loop_count", "ebx, dword ptr [esi + 0xe8]" in ins_at(0x6F130833), ins_at(0x6F130833))
    check("Q2_dtor_holder_loop_array", "eax, dword ptr [esi + 0xec]" in ins_at(0x6F130840), ins_at(0x6F130840))
    check("Q2_dtor_emitter_pool", ins_at(0x6F13084F).startswith("call 0x6f199dd0"), ins_at(0x6F13084F))
    check("Q2_dtor_emitter_release", ins_at(0x6F130856).startswith("call 0x6f199af0"), ins_at(0x6F130856))
    check("Q2_dtor_ribb_band_step_164", ins_at(0x6F13090E) == "add ebx, 0x164", ins_at(0x6F13090E))
    check("Q2_dtor_prem_band_step_68", ins_at(0x6F13096E) == "add ebx, 0x68", ins_at(0x6F13096E))
    check("Q2_dtor_holder_array_free_tag", "push 0x6fb7fd8c" in ins_at(0x6F130943), ins_at(0x6F130943))
    check("Q2_dtor_base_130660", ins_at(0x6F1309F1).startswith("call 0x6f130660"), ins_at(0x6F1309F1))
    check("Q2_base_dtor_anim_release_98", ins_at(0x6F1306F0) == "mov ecx, dword ptr [esi + 0x98]"
          and ins_at(0x6F1306FA).startswith("call 0x6f04f1a0"), "anim 句柄 [+0x98] 释放站")
    check("Q2_base_dtor_anim_release_9c", ins_at(0x6F1306FF) == "mov ecx, dword ptr [esi + 0x9c]"
          and ins_at(0x6F130709).startswith("call 0x6f04f1a0"), "anim 句柄 [+0x9c] 释放站")
    # 发射器池回收 199af0
    check("Q2_release_flag_100", ins_at(0x6F199B4E) == "or dword ptr [edi + 0x194], 0x100", ins_at(0x6F199B4E))
    check("Q2_release_active_band", "edx, dword ptr [ebx + 0x14]" in ins_at(0x6F199B05), ins_at(0x6F199B05))
    check("Q2_release_free_count_store", ins_at(0x6F199BA8) == "mov dword ptr [ebx + 0x34], eax", ins_at(0x6F199BA8))
    check("Q2_acquire_ctor_19f500", ins_at(0x6F199992).startswith("call 0x6f19f500"), ins_at(0x6F199992))
    got = find_callers(0x6F199AF0)
    check("Q2_release_caller_unique_dtor", got == [0x6F130856], [hex(x) for x in got])


# ---------- Q3 dt 生产方与 EvtSched ----------

def q3_dt_and_sched():
    section("Q3 dt 生产方（沿留⑥）与 FUN_6f05df90 体级语义")
    # now 源
    check("Q3_now_getter_154930", ins_at(0x6F154930) == "mov eax, dword ptr [0x6fbdabe4]", ins_at(0x6F154930))
    got = find_callers(0x6F77A340)
    check("Q3_a340_caller_unique_12eea1", got == [0x6F12EEA1], [hex(x) for x in got])
    check("Q3_12ee90_ro_anim", "ecx, dword ptr [ebx + 0x98]" in ins_at(0x6F12EE97), ins_at(0x6F12EE97))
    check("Q3_12eeaf_complex_gate", ins_at(0x6F12EEAF) == "test byte ptr [ebx + 0x94], 0x10", ins_at(0x6F12EEAF))
    # FUN_6f77a1e0：旗门 + dt 公式 + 三带写环
    for va, expect in [
        (0x6F77A1F3, "mov eax, dword ptr [edi + 0x54]"),
        (0x6F77A1F6, "test al, 0x20"),
        (0x6F77A207, "sub eax, dword ptr [edi + 0x4c]"),
        (0x6F77A211, "mulss xmm0, dword ptr [0x6fb6a7a0]"),
        (0x6F77A21C, "or eax, dword ptr [0x6fbee63c]"),
        (0x6F77A227, "mov dword ptr [edi + 0x4c], ecx"),
        (0x6F77A22A, "test al, 8"),
        (0x6F77A22E, "movaps xmm0, xmm2"),
        (0x6F77A231, "mov dword ptr [edi + 0x50], 0"),
        (0x6F77A256, "call 0x6f7712e0"),
        (0x6F77A274, "mov dword ptr [edi + 0x50], eax"),
        (0x6F77A2C9, "mulss xmm0, dword ptr [0x6f956678]"),
        (0x6F77A2DB, "add ecx, 0x7c"),
        (0x6F77A2E4, "lea ecx, [ecx + 0x80]"),
        (0x6F77A2FD, "add ecx, 0x88"),
        (0x6F77A303, "movss dword ptr [ecx], xmm0"),
        (0x6F77A307, "lea ecx, [ecx + 0x8c]"),
        (0x6F77A320, "add ecx, 0x70"),
        (0x6F77A327, "lea ecx, [ecx + 0x74]"),
    ]:
        check("Q3_a1e0_%08x" % va, ins_at(va) == expect, ins_at(va))
    check("Q3_const_0x001", hex(u32(0x6F956678)) == "0x3a83126f", "f32=%r" % f32(0x6F956678))
    check("Q3_const_0.5", hex(u32(0x6F950D88)) == "0x3f000000", "f32=%r" % f32(0x6F950D88))
    check("Q3_const_scale_1f32", hex(u32(0x6FB6A7A0)) == "0x3f800000", "file-backed init=1.0f")
    check("Q3_flags_0x6fbee63c_bss", va2off(0x6FBEE63C) is None, "0x6fbee63c 不在文件映射（运行期域）")
    # 时间缩放 setter/getter 与消费
    check("Q3_scale_setter", ins_at(0x6F77A438) == "movss dword ptr [0x6fb6a7a0], xmm0", ins_at(0x6F77A438))
    check("Q3_scale_getter", ins_at(0x6F77A3A0) == "fld dword ptr [0x6fb6a7a0]", ins_at(0x6F77A3A0))
    got = find_callers(0x6F77A430)
    check("Q3_scale_setter_callers", got == [0x6F35EBF3, 0x6F36027A], [hex(x) for x in got])
    got = find_callers(0x6F77A3A0)
    check("Q3_scale_getter_callers", got == [0x6F35EBE3], [hex(x) for x in got])
    # KP2 采样时间=序列带（FUN_6f77d350 尾段）
    for va, expect in [
        (0x6F77D3A1, "movzx eax, byte ptr [eax + 0x58]"),
        (0x6F77D3A5, "imul ecx, eax, 0x8c"),
        (0x6F77D3AE, "add ecx, dword ptr [eax + 0x18]"),
        (0x6F77D3B1, "mov eax, dword ptr [ecx + 4]"),
        (0x6F77D3B4, "sub eax, dword ptr [ecx]"),
        (0x6F77D3BA, "call 0x6f77a720"),
        (0x6F77D377, "call 0x6f789eb0"),
    ]:
        check("Q3_kp2v_%08x" % va, ins_at(va) == expect, ins_at(va))
    # EvtSched：订阅（b360）＝事件槽（edx=事件号；f32=排序键）
    for va, expect in [
        (0x6F05B390, "lea esi, [eax + eax*2]"),
        (0x6F05B3B5, "movss xmm1, dword ptr [ebp + 0x10]"),
        (0x6F05B3BD, "mov dword ptr [edi + 8], eax"),
        (0x6F05B3C3, "mov dword ptr [edi + 0xc], eax"),
        (0x6F05B3C6, "movss dword ptr [edi + 0x10], xmm1"),
        (0x6F05B3E5, "mov eax, dword ptr [ebx + esi*4 + 0x5c]"),
        (0x6F05B3E5 - 8, None),  # 占位跳过
    ]:
        if expect is None:
            continue
        check("Q3_b360_%08x" % va, ins_at(va) == expect, ins_at(va))
    # 执行器（ae90）：逐订阅者 fn(payload, arg)，返回非零续走
    for va, expect in [
        (0x6F05B001, "mov edx, dword ptr [esi + 0xc]"),
        (0x6F05B004, "mov ecx, dword ptr [ebp + 8]"),
        (0x6F05B007, "mov eax, dword ptr [esi + 8]"),
        (0x6F05B00A, "call eax"),
        (0x6F05B00C, "test eax, eax"),
        (0x6F05B00E, "jne 0x6f05af90"),
    ]:
        check("Q3_ae90_%08x" % va, ins_at(va) == expect, ins_at(va))
    # 上下文启动（fca0）：一次性派槽 7
    for va, expect in [
        (0x6F05FCA3, "test al, 1"),
        (0x6F05FCAD, "mov edx, 7"),
        (0x6F05FCA7, "xor eax, eax"),
        (0x6F05FCBD, "call 0x6f05ae90"),
    ]:
        check("Q3_fca0_%08x" % va, ins_at(va) == expect, ins_at(va))
    # 完成泵（fb10）：槽 3 → 态 2 → 槽 4
    for va, expect in [
        (0x6F05FB3F, "push 0"),
        (0x6F05FB41, "mov edx, 3"),
        (0x6F05FB58, "mov dword ptr [edi + 0x2c], 2"),
        (0x6F05FB6D, "mov edx, 4"),
        (0x6F05FB1B, "test byte ptr [edi + 0x44], 1"),
        (0x6F05FB26, "test byte ptr [edi + 0x44], 2"),
    ]:
        check("Q3_fb10_%08x" % va, ins_at(va) == expect, ins_at(va))
    # 调度线程体（6f05f710）：取上下文→启动→运行环
    for va, expect in [
        (0x6F05F82C, "call 0x6f05fca0"),
        (0x6F05F880, "call 0x6f05b080"),
        (0x6F05F887, "call 0x6f05fc10"),
        (0x6F05F88E, "call 0x6f05fcd0"),
        (0x6F05F8BE, "call 0x6f05fb10"),
        (0x6F05F794, "test eax, eax"),
        (0x6F05F772, "call 0x6f155300"),
    ]:
        check("Q3_thread_%08x" % va, ins_at(va) == expect, ins_at(va))
    # 注册站与 05df90 体（槽 7=0x6f0280e0、槽 4=0x6f027700、f32=1000.0 排序键）
    check("Q3_057210_thunk", ins_at(0x6F057214) == "jmp 0x6f05df90", ins_at(0x6F057214))
    for va, expect in [
        (0x6F02809F, "push 0x6f027700"),
        (0x6F0280A4, "mov edx, 0x6f0280e0"),
        (0x6F0280A9, "mov ecx, 1"),
        (0x6F0280AE, "call 0x6f057210"),
    ]:
        check("Q3_regsite_%08x" % va, ins_at(va) == expect, ins_at(va))
    for va, expect in [
        (0x6F05E0A5, "mov dword ptr [esp], 0x447a0000"),
        (0x6F05E0AC, "mov edx, 7"),
        (0x6F05E0B6, "call 0x6f05b360"),
        (0x6F05E0C6, "mov dword ptr [esp], 0x447a0000"),
        (0x6F05E0CD, "mov edx, 4"),
        (0x6F05E0D7, "call 0x6f05b360"),
        (0x6F05E0DE, "call 0x6f05d5d0"),
    ]:
        check("Q3_05df90_%08x" % va, ins_at(va) == expect, ins_at(va))
    check("Q3_evtsched_src_str", cstr(0x6F956624) == "EvtSched.cpp", repr(cstr(0x6F956624)))
    check("Q3_05df90_line_396", ins_at(0x6F05E027) == "push 0x396", ins_at(0x6F05E027))
    # 0x6f0280e0 体级＝一次性引擎初始化（批量偏好在 0x6f028438，尾站建主循环对象）
    for va, expect in [
        (0x6F028438, "call 0x6f026df0"),
        (0x6F028447, "mov dword ptr [0x6fbb80d4], eax"),
        (0x6F028169, "mov ecx, 0xd"),
        (0x6F02816E, "call 0x6f04efb0"),
        (0x6F02843D, "call 0x6f029710"),
        (0x6F028442, "call 0x6f0572e0"),
    ]:
        check("Q3_0280e0_%08x" % va, ins_at(va) == expect, ins_at(va))
    # 0x6f027700＝清理体
    check("Q3_027700_clear_flag", ins_at(0x6F027701) == "mov dword ptr [0x6fbb80d4], 0", ins_at(0x6F027701))
    got = find_callers(0x6F05D5D0)
    check("Q3_pump_caller_unique_05df90", got == [0x6F05E0DE], [hex(x) for x in got])


# ---------- Q4 纹理施加站 ----------

def q4_texture():
    section("Q4 PRE2 纹理源精确施加站（沿留⑦；任务书两站勘正）")
    # 安装体纹理段：texture_id=[ebx+0x144] → TEXS 带（[doc+0x12f4]，条目步 0x10c，名@+0、旗@+0x108）
    for va, expect in [
        (0x6F13E375, "imul esi, dword ptr [ebx + 0x144], 0x10c"),
        (0x6F13E38C, "mov edx, dword ptr [eax + 0x12f4]"),
        (0x6F13E392, "mov ecx, dword ptr [esi + edx + 0x108]"),
        (0x6F13E3B2, "shl ecx, 2"),
        (0x6F13E3B5, "or edi, ecx"),
        (0x6F13E3C0, "or edi, 2"),
        (0x6F13E3C4, "add ecx, esi"),
        (0x6F13E3C6, "call 0x6f197450"),
        (0x6F13E3CD, "mov dword ptr [ebp - 0xc8], eax"),
        (0x6F13E3D3, "call 0x6f197840"),
        (0x6F13E3E8, "test edx, 0x8000"),
        (0x6F13E3F0, "or ecx, 1"),
        (0x6F13E3F6, "test edx, 0x40000"),
        (0x6F13E3FE, "or ecx, 2"),
        (0x6F13E41B, "push dword ptr [ebp - 0xc8]"),
        (0x6F13E427, "call 0x6f19efc0"),
        (0x6F13E432, "call 0x6f04f1a0"),
    ]:
        check("Q4_inst_%08x" % va, ins_at(va) == expect, ins_at(va))
    # 绑定体 19efc0：旧纹理释放→新纹理挂引用→24B 渲染态拷贝
    for va, expect in [
        (0x6F19EFC6, "mov ecx, dword ptr [esi + 0x18c]"),
        (0x6F19EFD0, "call 0x6f04f1a0"),
        (0x6F19EFD8, "call 0x6f04f200"),
        (0x6F19EFDD, "mov dword ptr [esi + 0x18c], eax"),
        (0x6F19EFEA, "movdqu xmmword ptr [esi + 0x16c], xmm0"),
        (0x6F19EFF7, "movq qword ptr [esi + 0x17c], xmm0"),
    ]:
        check("Q4_bind_%08x" % va, ins_at(va) == expect, ins_at(va))
    # 任务书⑦两站勘正：19ef80=生命段颜色（段基 +0xb4+i*0x54）、1a1310=生命段时间域
    for va, expect in [
        (0x6F19EF83, "imul eax, dword ptr [ebp + 8], 0x54"),
        (0x6F19EF87, "add ecx, 0xb4"),
        (0x6F19EF92, "call 0x6f19d2a0"),
    ]:
        check("Q4_19ef80_segcolor_%08x" % va, ins_at(va) == expect, ins_at(va))
    got = find_callers(0x6F19EF80)
    check("Q4_19ef80_callers", got == [0x6F13E727, 0x6F13E73B, 0x6F744B34, 0x6F744C2D], [hex(x) for x in got])
    for va, expect in [
        (0x6F1A131D, "movss dword ptr [ecx + 0x4c], xmm0"),
        (0x6F1A1322, "subss xmm0, xmm1"),
        (0x6F1A1326, "movss dword ptr [ecx + 0x48], xmm1"),
        (0x6F1A132B, "movss dword ptr [ecx + 0x20], xmm0"),
    ]:
        check("Q4_1a1310_segtime_%08x" % va, ins_at(va) == expect, ins_at(va))
    got = find_callers(0x6F1A1310)
    check("Q4_1a1310_callers", got == [0x6F13E6ED, 0x6F13E716, 0x6F744AD6, 0x6F744BEC], [hex(x) for x in got])
    # 分类器 193690：无'.'→3 / '.tga'→0 / '.blp'→1 / 其他→3
    for va, expect in [
        (0x6F193691, "mov dl, 0x2e"),
        (0x6F19369E, "lea eax, [esi + 3]"),
        (0x6F1936AE, "call 0x6f120682"),
        (0x6F1936B7, "pop esi"),
        (0x6F1936C4, "call 0x6f120682"),
        (0x6F1936CE, "and eax, 2"),
        (0x6F1936D1, "inc eax"),
    ]:
        check("Q4_cls_%08x" % va, ins_at(va) == expect, ins_at(va))
    check("Q4_cls_str_tga", cstr(0x6F95AD5C) == ".tga", repr(cstr(0x6F95AD5C)))
    check("Q4_cls_str_blp", cstr(0x6F95AD64) == ".blp", repr(cstr(0x6F95AD64)))
    # 197450：缓存门→分类→TGA/BLP→失败回调+返 0→成功入缓存
    for va, expect in [
        (0x6F19745D, "jne 0x6f197471"),
        (0x6F197462, "call 0x6f194270"),
        (0x6F197479, "call 0x6f193690"),
        (0x6F19748D, "push 0x6f964c90"),
        (0x6F197495, "call dword ptr [eax + 0xc]"),
        (0x6F19749D, "xor eax, eax"),
        (0x6F1974AE, "call 0x6f193b30"),
        (0x6F1974C7, "call 0x6f193d20"),
        (0x6F1974E0, "call 0x6f194830"),
    ]:
        check("Q4_197450_%08x" % va, ins_at(va) == expect, ins_at(va))
    check("Q4_err_string", cstr(0x6F964C90) == 'Error loading texure file "%s": unsupported image format\n',
          repr(cstr(0x6F964C90)))
    check("Q4_htexture_type", cstr(0x6F964C84) == "HTEXTURE", repr(cstr(0x6F964C84)))
    # TEXS 读体：doc+0x12ec 计数 / doc+0x12f4 数组；条目名 0x104@数组+4 起；步 0x10c
    for va, expect in [
        (0x6F826840, "lea ecx, [esi + 0x12ec]"),
        (0x6F826846, "call 0x6f826ba0"),
        (0x6F82684B, "mov esi, dword ptr [esi + 0x12f4]"),
        (0x6F826816, "imul eax, edi, 0x10c"),
        (0x6F826860, "push 0x104"),
    ]:
        check("Q4_texs_%08x" % va, ins_at(va) == expect, ins_at(va))
    # 负结论：replaceable_id（[ebx+0x150]）安装体零读
    entry, end_ = 0x6F13E0F0, 0x6F13E788
    disps = set()
    for i in func_ins(entry, end_):
        for tok in i.op_str.replace(")", " ").split("["):
            pass
    import re as _re
    o = va2off(entry)
    txt_parts = []
    for i in MD.disasm(RAW[o:o + (end_ - entry)], entry):
        for m in _re.finditer(r"\[ebx \+ (0x[0-9a-f]+)\]", i.op_str):
            disps.add(int(m.group(1), 16))
    check("Q4_texid_read_144", 0x144 in disps, "texture_id=[record+0x204] 读站在档")
    check("Q4_squirt_read_148", 0x148 in disps, "squirt=[record+0x208]")
    check("Q4_prio_read_14c", 0x14C in disps, "priority_plane=[record+0x20c]")
    check("Q4_replaceable_150_zero_reads", 0x150 not in disps,
          "replaceable_id=[record+0x210] 安装体零读（全 [ebx+disp] 读集=%d 项）" % len(disps))


# ---------- main ----------

def main():
    section("Q0 目标身份")
    check("Q0_dll_sha256", DLL_SHA256 == EXPECTED_DLL_SHA256, DLL_SHA256)
    q1_kind_byte()
    q2_lifecycle()
    q3_dt_and_sched()
    q4_texture()
    LINES.append("")
    LINES.append("PASS=%d FAIL=%d" % (PASSES, FAILS))
    text = "\n".join(LINES) + "\n"
    if len(sys.argv) >= 3 and sys.argv[1] == "--write":
        want = open(sys.argv[2], "rb").read() if os.path.exists(sys.argv[2]) else None
        data = text.encode("utf-8")
        if want != data:
            open(sys.argv[2], "wb").write(data)
            print("written %s (%d B)" % (sys.argv[2], len(data)))
        else:
            print("summary unchanged %s" % sys.argv[2])
        print(text.splitlines()[-1])
        return 0 if FAILS == 0 else 1
    if len(sys.argv) >= 3 and sys.argv[1] == "--check":
        want = open(sys.argv[2], "rb").read()
        data = text.encode("utf-8")
        if want == data:
            print("check OK %s (%d B)" % (sys.argv[2], len(data)))
            return 0 if FAILS == 0 else 1
        import difflib
        a = want.decode("utf-8").splitlines()
        b = data.decode("utf-8").splitlines()
        for ln in list(difflib.unified_diff(a, b, "summary", "current", lineterm=""))[:40]:
            print(ln)
        print("check MISMATCH")
        return 1
    sys.stdout.write(text)
    return 0 if FAILS == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
