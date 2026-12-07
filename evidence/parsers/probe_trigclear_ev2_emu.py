# -*- coding: utf-8 -*-
"""TRIGCLEAR-EV2 真字节执行对拍（uc_emu32）：TriggerClearActions 执行环沿留四件（U-1/U-2/U-3/U-4）emu 定谳。

用法：
  python -I evidence/parsers/probe_trigclear_ev2_emu.py          # 打印并自检
  python -I evidence/parsers/probe_trigclear_ev2_emu.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_trigclear_ev2_emu.py --check  # 校验盘面摘要字节一致

面（与 e0245.md 增补 TRIGCLEAR-EV2 节对应；材料＝jgap-ev-static §Q2 清链核全体 + runloop/a9 raw 伪码）：
  T1  U-3 插入位/链形：FUN_6f278690 真字节 ×2（空链预置 {self,~self}）——头插 +0x40 端、
      [trig+0x44]=尾（最先添加者）位级钉死。
  T2  清链序＋U-1 D0 全链：FUN_6f278dc0 真字节——摘除序沿添加序（+0x44 端起）；载荷 rc→0 走
      vt[0]=0x6f0218c0 真体（真字节：槽7→FUN_6f0219f0→域对象槽1 虚调）。
  T3  U-2 执行环遍历序＋rc：FUN_6f27a5e0 真字节（param_1=trig+0x3c）——执行序沿添加序；
      TriggerActionNode[+8] 槽对每遍历载荷 rc++（执行先于引用；归还归尾支真体＝沿留）。
  T4  U-2 执行中清空时序：载荷 vt[7] 真字节跳板（heap RWX：mov ecx,trig; mov eax,6f278dc0;
      call eax; ret）内嵌清链核真体——执行环当前载荷被链 dec→0 即析构（D0 桩记录）、后继
      载荷全链析构、迭代器读已 free 节点 +4（解链清零 0）→尾支退出；析构后 rc++ 回写位级。
  T6  壳级全链：FUN_6f279d30/279d80 真字节——FUN_6f27a5e0 实收 ECX=借出实例（非 trig）、
      param_1=trig+0x3c 机械定谳（e0211/e0211p「会话+0x3c」混主读法勘误候选）＋计数域。

零 REA job、零 crates/ 改动、零 War3.exe；FS 段序言按在册配方镜像内 NOP（SEH 不派发）。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32
from uc_emu32 import Machine

SUMMARY_REL = os.path.join("evidence", "summaries", "trigclear-ev2-emu.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def nop_fs(m, start, size):
    """镜像内 NOP 全部 FS 段访问（在册坑配方，见 probe_jgap_ev_emu.py 同名函数）。"""
    blob = bytes(m.r(start, size))
    n = 0
    i = 0
    while i < len(blob) - 6:
        if blob[i] == 0x64:
            rest = blob[i + 1 : i + 7]
            if rest[:1] in (b"\xa1", b"\xa3") and rest[1:5] == b"\x00\x00\x00\x00":
                m.w(start + i, b"\x90" * 6)
                n += 1
                i += 6
                continue
            if rest[:2] == b"\x89\x0d" and rest[2:6] == b"\x00\x00\x00\x00":
                m.w(start + i, b"\x90" * 7)
                n += 1
                i += 7
                continue
        i += 1
    return n


TAG_NODE = 0x6FB887E8  # AUTriggerActionNode 分配 tag（在库）
ALLOC_KEY = ("Storm.dll", "#401")
FREE_KEY = ("Storm.dll", "#403")
DTOR_D0 = 0x6F0218C0    # CAgent 五族共享 vt[0]（真体，不桩）
SLOT7_TAG = 0x6F27A2B0  # CTriggerAction vt[7]（'+tac' tag getter 站，hook 记录）


class Rig:
    """每案独立 Machine＋共享桩集（AGILE 借出链全桩、alloc/free 导入替身、D0 真体放行）。"""

    def __init__(self):
        self.m = Machine(GAME)
        self.seq = 0
        self.lents = []          # FUN_6f1012b0 每调返回逐项（空则回退 ctx）
        self.root = None         # FUN_6f0219f0 桩返回节点（[root+0x70]=dom）
        self.ctx = None          # FUN_6f1c3200/FUN_6f1012b0 兜底桩返回
        self.allocs = []
        self.frees = []          # free(node,tag,-2,0) 记录
        self.slot7 = []          # 0x6f27a2b0 调用 ECX 序（执行环执行＋D0 真链路径）
        self.dom_slot1 = []      # 域对象槽1 调用 ECX 序（D0 尾站）
        self.exec_ctx = []       # FUN_6f27a5e0 入口 (ECX, arg1, arg2, arg3)
        self.ctx_push = []       # FUN_6f26b980 调用 (ECX, [ab+0], [ab+4])
        self.vt2 = []            # 源 vt 槽2 调用实参
        self.tail = []           # 尾支三桩调用 ECX
        self.d0_stub_addr = None
        self.d0_stub_hits = 0    # ret 垫 D0 替身计数（仅 T4 wrp1 用）
        self.tramp_hits = 0      # T4 跳板 site hook 记录
        self._install()

    def _install(self):
        m = self.m

        def s_noop(mm, ab):
            return (0, 0)

        def s_0219f0(mm, ab):
            return (0, self.root)

        def s_1012b0(mm, ab):
            v = self.lents[self.seq] if self.seq < len(self.lents) else self.ctx
            self.seq += 1
            return (0, v)

        def s_26b980(mm, ab):
            ec = mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)
            self.ctx_push.append((ec, mm.r32(ab), mm.r32(ab + 4)))
            return (3, 0)

        def s_tail(mm, ab):
            ec = mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)
            self.tail.append(ec)
            return (0, 0)

        def s_alloc(mm, ab):
            p = mm.alloc(mm.r32(ab) or 0xC)
            self.allocs.append(p)
            return (4, p)

        def s_free(mm, ab):
            self.frees.append(list(mm.r32(ab, 4)))
            return (4, 0)

        def s_slot7(mm, ab):
            ec = mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)
            self.slot7.append(ec)
            return (0, 0x2B746163)  # '+tac'

        def s_dom1(mm, ab):
            ec = mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)
            self.dom_slot1.append(ec)
            return (1, 0)  # 域对象槽1 带栈参 push esi（D0 0x6f0218cf）＝1 参自清

        def s_vt2(mm, ab):
            self.vt2.append(list(mm.r32(ab, 2)))
            return (2, 0)

        # 假地址桩须落在已映射区（unicorn 未映射地址 hook 不触发）：heap 内 ret 垫
        self.dom1_target = m.alloc(0x10)
        m.w(self.dom1_target, b"\xc3")
        self.vt2_target = m.alloc(0x10)
        m.w(self.vt2_target, b"\xc3")
        for a, fn in [
            (0x6F27A190, s_noop), (0x6F0219F0, s_0219f0), (0x6F038B20, s_noop),
            (0x6F1012B0, s_1012b0), (0x6F02FBF0, lambda mm, ab: (0, 1)), (0x6F1C3200, s_noop),
            (0x6F26B980, s_26b980), (0x6F26B710, lambda mm, ab: (2, 0)),
            (0x6F27A1B0, s_noop), (0x6F278D20, s_noop),
            (0x6F27A320, s_noop), (0x6F771125, s_noop),
            (0x6F27B9A0, s_tail), (0x6F27A2F0, s_tail), (0x6F279950, s_tail),
            (0x6F1205CE, s_free),
            (SLOT7_TAG, s_slot7),
            (self.dom1_target, s_dom1), (self.vt2_target, s_vt2),
        ]:
            m.add_func_hook(a, fn)
        m.set_import(ALLOC_KEY, s_alloc)
        m.set_import(FREE_KEY, lambda mm, ab: (4, 0))

    def d0_stub(self):
        """ret 垫 D0 替身（记录调用次数；用于 T4 wrp1 隔离 TRAMP 递归）。"""
        if self.d0_stub_addr is None:
            addr = self.m.alloc(0x10)
            self.m.w(addr, b"\xc3")

            def s(mm, ab):
                self.d0_stub_hits += 1
                return (0, 0)

            self.m.add_func_hook(addr, s)
            self.d0_stub_addr = addr
        return self.d0_stub_addr

    def tramp_hits_incr(self):
        self.tramp_hits += 1

    def exec_ctx_probe(self, mm, ab):
        ec = mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)
        self.exec_ctx.append((ec, mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8)))
        return (3, 0)

    def dom(self):
        """域对象（[root+0x70]），vt 槽1=ret 垫 hook（D0 尾站观测）。"""
        dom = self.m.alloc(0x40)
        vt = self.m.alloc(0x20)
        self.m.w32(vt + 4, self.dom1_target)
        self.m.w32(dom, vt)
        return dom

    def make_wrp(self, dtor_addr):
        """合成 CTriggerAction 包装：{+0 vt, +4 rc, +0x1c 槽7}；vt[7]=SLOT7_TAG hook 站。"""
        wrp = self.m.alloc(0x40)
        vt = self.m.alloc(0x20)
        self.m.w32(vt, dtor_addr)
        self.m.w32(vt + 0x1C, SLOT7_TAG)
        self.m.w32(wrp, vt)
        self.m.w32(wrp + 4, 0)
        return wrp

    def empty_head(self, trig):
        """空链预置（T1 定谳形）：[+0x40]=self(+0x40 端地址)、[+0x44]=~self。"""
        self.m.w32(trig + 0x40, trig + 0x40)
        self.m.w32(trig + 0x44, (~(trig + 0x40)) & 0xFFFFFFFF)

    def empty_anchor(self, ctx):
        """会话 +0x5c 链锚空链预置（与 trig 哨兵同形）：[+0x5c]=self、[+0x60]=~self。"""
        self.m.w32(ctx + 0x5C, ctx + 0x5C)
        self.m.w32(ctx + 0x60, (~(ctx + 0x5C)) & 0xFFFFFFFF)

    def add_node(self, trig, wrp):
        """按 T1 定谳链形手动预置一个节点（头插 +0x40 端；T3/T4/T6 造多节点链）。"""
        old = self.m.r32(trig + 0x40)
        nd = self.m.alloc(0x10)
        old_enc = self.m.r32(old + 4)
        self.m.w32(nd, old)              # +0 = 旧向 prev
        self.m.w32(nd + 4, old_enc)      # +4 = 新向 next 编码（负=~self 尽头）
        self.m.w32(nd + 8, wrp)
        self.m.w32(old + 4, nd)          # 旧尾 next → 新节点
        self.m.w32(trig + 0x40, nd)      # 首哨兵 = 新节点
        return nd


def run():
    emit("== TRIGCLEAR-EV2 真字节执行对拍（uc_emu32 10/10 自检通过后运行）==")

    # ---------- T1 U-3 插入位/链形 ----------
    emit("")
    emit("-- T1 FUN_6f278690 真字节 ×2：插入位与链形（空链预置 {self,~self}）--")
    r1 = Rig()
    m = r1.m
    trig = m.alloc(0x80)
    r1.empty_head(trig)
    root1 = m.alloc(0x40)
    r1.root = root1
    m.w32(root1 + 0x70, r1.dom())
    ctx1 = m.alloc(0x80)
    r1.ctx = ctx1
    wrp1 = r1.make_wrp(DTOR_D0)
    wrp2 = r1.make_wrp(DTOR_D0)
    lent_ptr = m.alloc(0x80)
    m.w32(lent_ptr + 0x54, wrp1)
    pair1 = [wrp1, wrp2]
    st1 = {"i": 0}

    def s_1012_pair1(mm, ab):
        i = st1["i"]
        st1["i"] += 1
        m.w32(lent_ptr + 0x54, pair1[i] if i < len(pair1) else pair1[-1])
        return (0, lent_ptr)

    m.func_hooks[0x6F1012B0] = s_1012_pair1  # dict 直赋覆盖（add_func_hook 重复注册被吞）
    nop_fs(m, 0x6F278690, 0x200)
    m.call(0x6F278690, args=(0x1100,), ecx=trig)
    nd1 = m.r32(trig + 0x40)
    check("T1.首插后 [trig+0x40]=新节点", nd1 in r1.allocs, hex(nd1))
    check("T1.首插后 [trig+0x44]=同一新节点（尾哨兵被写）", m.r32(trig + 0x44) == nd1, hex(m.r32(trig + 0x44)))
    check("T1.nd1{+0,+4}=(+0x40端地址, ~self)", m.r32(nd1) == trig + 0x40 and m.r32(nd1 + 4) == (~(trig + 0x40)) & 0xFFFFFFFF,
          [hex(m.r32(nd1)), hex(m.r32(nd1 + 4))])
    check("T1.nd1+8=wrp1（载荷链持）", m.r32(nd1 + 8) == wrp1, hex(m.r32(nd1 + 8)))
    check("T1.wrp1 rc=1（借出归还平衡）", m.r32(wrp1 + 4) == 1, m.r32(wrp1 + 4))
    m.call(0x6F278690, args=(0x1101,), ecx=trig)
    nd2 = m.r32(trig + 0x40)
    check("T1.二插后 [trig+0x40]=新节点（头插）", nd2 in r1.allocs and nd2 != nd1, hex(nd2))
    check("T1.nd2+0=nd1（旧向 prev）", m.r32(nd2) == nd1, hex(m.r32(nd2)))
    check("T1.nd2+4=~self（新向尽头编码）", m.r32(nd2 + 4) == (~(trig + 0x40)) & 0xFFFFFFFF, hex(m.r32(nd2 + 4)))
    check("T1.[nd1+4]=nd2（新向链接）", m.r32(nd1 + 4) == nd2, hex(m.r32(nd1 + 4)))
    check("T1.[trig+0x44]=nd1 保持（尾=最先添加）", m.r32(trig + 0x44) == nd1, hex(m.r32(trig + 0x44)))
    check("T1.nd2+8=wrp2", m.r32(nd2 + 8) == wrp2, hex(m.r32(nd2 + 8)))
    emit("    链形终态：head[+0x40]=%s tail[+0x44]=%s" % (hex(m.r32(trig + 0x40)), hex(m.r32(trig + 0x44))))

    # ---------- T2 清链序＋U-1 D0 真链 ----------
    emit("")
    emit("-- T2 FUN_6f278dc0 真字节：摘除序＋载荷 vt[0]=0x6f0218c0 真体全链（2 节点）--")
    r2 = Rig()
    m2 = r2.m
    trig2 = m2.alloc(0x80)
    r2.empty_head(trig2)
    root2 = m2.alloc(0x40)
    r2.root = root2
    m2.w32(root2 + 0x70, r2.dom())
    wrpA = r2.make_wrp(DTOR_D0)
    wrpB = r2.make_wrp(DTOR_D0)
    ndA = r2.add_node(trig2, wrpA)
    ndB = r2.add_node(trig2, wrpB)
    m2.w32(wrpA + 4, 1)
    m2.w32(wrpB + 4, 1)
    nop_fs(m2, 0x6F278DC0, 0x140)
    nop_fs(m2, DTOR_D0, 0x40)
    m2.call(0x6F278DC0, ecx=trig2)
    check("T2.free 序=[ndA,ndB]（沿添加序）", r2.frees == [[ndA, TAG_NODE, 0xFFFFFFFE, 0], [ndB, TAG_NODE, 0xFFFFFFFE, 0]],
          [[hex(v) for v in f] for f in r2.frees])
    check("T2.D0 真链槽7 序=[wrpA,wrpB]（逐节点立即析构）", r2.slot7 == [wrpA, wrpB], [hex(x) for x in r2.slot7])
    check("T2.D0 真链域对象槽1 触发×2", len(r2.dom_slot1) == 2, [hex(x) for x in r2.dom_slot1])
    check("T2.wrpA/wrpB rc 终态=0", m2.r32(wrpA + 4) == 0 and m2.r32(wrpB + 4) == 0,
          [m2.r32(wrpA + 4), m2.r32(wrpB + 4)])
    check("T2.终态 [trig+0x44]=~self（空）", m2.r32(trig2 + 0x44) == (~(trig2 + 0x40)) & 0xFFFFFFFF, hex(m2.r32(trig2 + 0x44)))
    check("T2.节点载荷槽清零（幂等写）", m2.r32(ndA + 8) == 0 and m2.r32(ndB + 8) == 0)

    # ---------- T3 执行环遍历序＋rc ----------
    emit("")
    emit("-- T3 FUN_6f27a5e0 真字节：执行序＋TriggerActionNode[+8] 槽 rc（2 节点）--")
    r3 = Rig()
    m3 = r3.m
    trig3 = m3.alloc(0x80)
    r3.empty_head(trig3)
    root3 = m3.alloc(0x40)
    r3.root = root3
    m3.w32(root3 + 0x70, r3.dom())
    ctx3 = m3.alloc(0x100)
    r3.ctx = ctx3
    r3.empty_anchor(ctx3)
    wrpC = r3.make_wrp(DTOR_D0)
    wrpD = r3.make_wrp(DTOR_D0)
    r3.add_node(trig3, wrpC)
    r3.add_node(trig3, wrpD)
    m3.w32(wrpC + 4, 1)
    m3.w32(wrpD + 4, 1)
    nop_fs(m3, 0x6F27A5E0, 0x1E0)
    m3.call(0x6F27A5E0, args=(trig3 + 0x3C, 0, 0), ecx=ctx3)
    check("T3.执行序=[wrpC,wrpD]（沿添加序）", r3.slot7[:2] == [wrpC, wrpD], [hex(x) for x in r3.slot7[:2]])
    check("T3.[ctx+0x90]=1（在环旗）", m3.r32(ctx3 + 0x90) == 1, m3.r32(ctx3 + 0x90))
    check("T3.[ctx+0x68]=0/[ctx+0x6c]=0（实参写站）", m3.r32(ctx3 + 0x68) == 0 and m3.r32(ctx3 + 0x6C) == 0)
    node_anchor = m3.r32(ctx3 + 0x5C)
    check("T3.会话 +0x5c 链锚头插非空（TriggerActionNode 链）", node_anchor != 0 and node_anchor in r3.allocs, hex(node_anchor))
    check("T3.wrpC rc=2（链1＋环槽1；换载荷无 rc--＝每迭代新节点槽恒零）", m3.r32(wrpC + 4) == 2, m3.r32(wrpC + 4))
    check("T3.wrpD rc=2（同形）", m3.r32(wrpD + 4) == 2, m3.r32(wrpD + 4))
    check("T3.尾支真体桩触发（FUN_6f27b9a0 族被调）", len(r3.tail) >= 1, "")

    # ---------- T4/T5 执行中清空（真字节跳板嵌套）----------
    emit("")
    emit("-- T4 载荷 vt[7] 真字节跳板内嵌 FUN_6f278dc0：执行中清空时序（3 节点）--")
    r4 = Rig()
    m4 = r4.m
    trig4 = m4.alloc(0x80)
    r4.empty_head(trig4)
    root4 = m4.alloc(0x40)
    r4.root = root4
    m4.w32(root4 + 0x70, r4.dom())
    ctx4 = m4.alloc(0x100)
    r4.ctx = ctx4
    r4.empty_anchor(ctx4)
    d0stub = r4.d0_stub()
    wrp1 = r4.make_wrp(d0stub)      # wrp1：D0=记录垫（隔离 TRAMP 递归；真链已由 T2 钉死）
    wrps = [wrp1] + [r4.make_wrp(DTOR_D0) for _ in range(2)]
    nds = [r4.add_node(trig4, w) for w in wrps]
    for w in wrps:
        m4.w32(w + 4, 1)
    # 跳板：mov ecx, trig4; mov eax, 0x6f278dc0; call eax; ret（heap RWX 真字节）
    p32 = lambda v: struct.pack("<I", v & 0xFFFFFFFF)
    tramp = m4.alloc(0x10)
    m4.w(tramp, b"\xb9" + p32(trig4) + b"\xb8" + p32(0x6F278DC0) + b"\xff\xd0\xc3")
    m4.add_site_hook(tramp, lambda mm: r4.tramp_hits_incr())
    m4.w32(m4.r32(wrp1) + 0x1C, tramp)  # wrp1 的 vt[+0x1c]=跳板（call [edx+0x1c] edx=vt）
    nop_fs(m4, 0x6F27A5E0, 0x1E0)
    nop_fs(m4, 0x6F278DC0, 0x140)
    nop_fs(m4, DTOR_D0, 0x40)
    m4.call(0x6F27A5E0, args=(trig4 + 0x3C, 0, 0), ecx=ctx4)
    check("T4.跳板真字节嵌套恰 1 次（wrp1 执行中）", r4.tramp_hits == 1, r4.tramp_hits)
    check("T4.free 序=[nd1,nd2,nd3]（执行中全链摘除）", r4.frees == [[n, TAG_NODE, 0xFFFFFFFE, 0] for n in nds],
          [[hex(v) for v in f] for f in r4.frees])
    check("T4.wrp1 D0 垫恰 1 次（执行中载荷被链 dec→0 析构）", r4.d0_stub_hits == 1, r4.d0_stub_hits)
    check("T4.wrp2/wrp3 D0 真链槽7 各 1（未执行载荷全链析构）", r4.slot7 == [wrps[1], wrps[2]], [hex(x) for x in r4.slot7])
    check("T4.wrp2/wrp3 rc 终态=0", m4.r32(wrps[1] + 4) == 0 and m4.r32(wrps[2] + 4) == 0,
          [m4.r32(wrps[1] + 4), m4.r32(wrps[2] + 4)])
    check("T4.wrp1 rc 终态=1（D0 后执行环槽 rc++ 回写）", m4.r32(wrp1 + 4) == 1, m4.r32(wrp1 + 4))
    check("T4.迭代器读已 free 节点 +4=解链清零值 0→尾支退出", m4.r32(nds[0] + 4) == 0 and len(r4.tail) >= 1,
          hex(m4.r32(nds[0] + 4)))
    check("T4.终态 [trig+0x44]=~self", m4.r32(trig4 + 0x44) == (~(trig4 + 0x40)) & 0xFFFFFFFF, hex(m4.r32(trig4 + 0x44)))
    emit("    T4 状态：slot7=%s d0stub=%d tail=%d" % ([hex(x) for x in r4.slot7], r4.d0_stub_hits, len(r4.tail)))

    # ---------- T6 壳级全链 ----------
    emit("")
    emit("-- T6 FUN_6f279d30 真字节：FUN_6f27a5e0 实收 ECX/param_1 定谳＋计数域（2 节点）--")
    r6 = Rig()
    m6 = r6.m
    trig6 = m6.alloc(0x100)
    r6.empty_head(trig6)
    root6 = m6.alloc(0x40)
    r6.root = root6
    m6.w32(root6 + 0x70, r6.dom())
    ctx6 = m6.alloc(0x100)
    r6.ctx = ctx6
    # FUN_6f279d80 借出实例（[ctx+0x54]）：槽7 校验＋槽2 (0x80274) 观测
    ins6 = m6.alloc(0x100)   # 借出实例兼执行会话（ECX 主归属）：+0x5c 链锚域在内
    r6.empty_anchor(ins6)
    vti6a = m6.alloc(0x20)
    m6.w32(vti6a, DTOR_D0)
    m6.w32(vti6a + 0x1C, SLOT7_TAG)
    m6.w32(vti6a + 8, r6.vt2_target)
    m6.w32(ins6, vti6a)
    m6.w32(ctx6 + 0x54, ins6)
    m6.add_func_hook(0x6F27A5E0, r6.exec_ctx_probe)
    nop_fs(m6, 0x6F279D30, 0x80)
    nop_fs(m6, 0x6F279D80, 0xF0)
    m6.call(0x6F279D30, args=(0,), ecx=trig6)
    if r6.exec_ctx:
        ec, a1, a2, a3 = r6.exec_ctx[0]
        check("T6A.FUN_6f27a5e0 param_1=trig+0x3c", a1 == trig6 + 0x3C, hex(a1))
        check("T6A.param_2=[trig+0x78]", a2 == 0, hex(a2))
        check("T6A.ECX=借出实例 ins6（非 trig）", ec == ins6, hex(ec))
        emit("    T6A 实收 ECX=0x%08x（借出实例 ins6=0x%08x）" % (ec, ins6))
    else:
        check("T6A.FUN_6f27a5e0 入口桩被触发", False, "exec_ctx 空")
    # 跑 B：全链真跑（不 hook 6f27a5e0）
    r6b = Rig()
    m6b = r6b.m
    trig6b = m6b.alloc(0x100)
    r6b.empty_head(trig6b)
    root6b = m6b.alloc(0x40)
    r6b.root = root6b
    m6b.w32(root6b + 0x70, r6b.dom())
    ctx6b = m6b.alloc(0x100)
    r6b.ctx = ctx6b
    r6b.empty_anchor(ctx6b)
    lent6 = m6b.alloc(0x80)
    ins6b = m6b.alloc(0x100)
    r6b.empty_anchor(ins6b)
    vti6b = m6b.alloc(0x20)
    m6b.w32(vti6b, DTOR_D0)
    m6b.w32(vti6b + 0x1C, SLOT7_TAG)
    m6b.w32(vti6b + 8, r6b.vt2_target)
    m6b.w32(ins6b, vti6b)
    m6b.w32(lent6 + 0x54, ins6b)
    st6 = {"i": 0}

    def s_1012_t6(mm, ab):
        st6["i"] += 1
        return (0, lent6)

    m6b.func_hooks[0x6F1012B0] = s_1012_t6  # 同上
    wrpG = r6b.make_wrp(DTOR_D0)
    wrpH = r6b.make_wrp(DTOR_D0)
    r6b.add_node(trig6b, wrpG)
    r6b.add_node(trig6b, wrpH)
    m6b.w32(wrpG + 4, 1)
    m6b.w32(wrpH + 4, 1)
    nop_fs(m6b, 0x6F279D30, 0x80)
    nop_fs(m6b, 0x6F279D80, 0xF0)
    nop_fs(m6b, 0x6F27A5E0, 0x1E0)
    m6b.call(0x6F279D30, args=(0,), ecx=trig6b)
    check("T6B.壳级执行序=[wrpG,wrpH]（沿添加序）", r6b.slot7[1:3] == [wrpG, wrpH],
          "slot7=%s wrpG=%s wrpH=%s" % ([hex(x) for x in r6b.slot7[:4]], hex(wrpG), hex(wrpH)))
    check("T6B.计数 +0x58=+0x5c=+0x60 各 +1", m6b.r32(trig6b + 0x58) == 1 and m6b.r32(trig6b + 0x5C) == 1 and m6b.r32(trig6b + 0x60) == 1,
          [m6b.r32(trig6b + 0x58), m6b.r32(trig6b + 0x5C), m6b.r32(trig6b + 0x60)])
    check("T6B.ctx 压槽 2=(2,trig)（FUN_6f26b980 栈参）", bool(r6b.ctx_push) and r6b.ctx_push[0][1] == 2 and r6b.ctx_push[0][2] == trig6b,
          [[hex(v) for v in t] if isinstance(t, tuple) else t for t in r6b.ctx_push])
    check("T6B.vt 槽2 (0x80274,0x80274) 记录", r6b.vt2 == [[0x80274, 0x80274]], [[hex(v) for v in t] for t in r6b.vt2])
    emit("    T6B 状态：slot7=%s ctx_push=%s" % ([hex(x) for x in r6b.slot7[:4]], [[hex(v) for v in t] for t in r6b.ctx_push]))

    # 总结
    emit("")
    ok = sum(1 for _, v in CHECKS if v)
    emit("-- 断言 %d 项：PASS=%d FAIL=%d --" % (len(CHECKS), ok, len(CHECKS) - ok))
    return len(CHECKS) - ok


def main():
    argv = sys.argv[1:]
    path = SUMMARY_REL  # 相对仓库根（CWD=repo root 跑，先例 probe_jgap_ev_emu.py 同式）
    fails = run()
    text = "\n".join(EMIT_LINES) + "\n"
    if "--write" in argv:
        if fails:
            print("存在 FAIL=%d，拒绝落盘" % fails)
            return 1
        old = open(path, "rb").read() if os.path.exists(path) else None
        blob = text.encode("utf-8")
        if old == blob:
            print("摘要无变化（同哈希）")
        else:
            os.makedirs(os.path.dirname(path), exist_ok=True)
            open(path, "wb").write(blob)
        print("sha256", hashlib.sha256(blob).hexdigest())
    elif "--check" in argv:
        old = open(path, "rb").read() if os.path.exists(path) else b""
        same = old == text.encode("utf-8")
        print("--check", "OK 同哈希" if same else "MISMATCH")
        return 0 if same else 1
    else:
        print(text, end="")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())
