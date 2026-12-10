#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313m_fhres_ev_emu.py — E-0313 增补（FHRES-EV）真字节执行台探针（uc_emu32）

残沿留四件的执行台半边（静态半边＝e0313m-fhres-ev-static.txt）：
  §1 ①闪电生成核 FUN_6f87a410 病态输入向量（真字节执行）
     V0 正常基线（T3 对拍：n=8、18 步 RNG、末态 {0xee721ed6,0x34708874}、端点 A/B）
     V1 ASL=0（len÷0=+inf→截断支 eax=0→n=1→无界中段环，有界观察窗）
     V2 len=NaN（同 n=1 类）
     V3 len=+inf（同 n=1 类）
     V4 n=0（ASL<0 类：resize 零释放→pts[0] 写 [NULL] 崩溃域）
     V5 n=−2（grow 助手 12n 回绕巨请求→分配拒绝→填充环零页写崩溃域）
  §2 ④差报接收链 FUN_6f10e820/FUN_6f10d800/FUN_6f10d830 真字节执行
     L1 域监听链双监听者依序派发＋40B 载荷逐位
     L2 域旗 bit0 置位→零派发
     L3 第三参非零→仅定向对象 vt+0x20（域链不走）
     L4 姊妹派发体 0x6f10d830（+0x30 内包装通道）
执行台口径：FUN_6f7712e0 截断助手 inf/NaN 支内 CRT 浮点异常报告站 0x6f7714b6
按 EV3 先例 site_skip(7)（跳过 raise、落 fstp st(0) 清栈）；Storm realloc/alloc
导入挂日志包装，请求 >0x7F000000（32 位地址空间必然拒）时记 refused 返 NULL。
用法：
  python -I evidence/parsers/probe_e0313m_fhres_ev_emu.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313m-fhres-ev-emu.txt（双跑同哈希）。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import uc_emu32 as UC  # noqa: E402  （uc_emu32 先行：自带 .local/pylib 回退）
import unicorn  # noqa: E402
from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313m-fhres-ev-emu.txt")
xr = UC.xr

FUN_GEN = 0x6F87A410
FUN_TRUNC_EXC = 0x6F7714B6      # 截断助手 CRT 异常报告站（skip 7）
FUN_DIFFPUB = 0x6F10E820
FUN_LISTEN = 0x6F10D800
FUN_LISTEN_WRAP = 0x6F10D830
SITE_TRUNC_RET = 0x6F87A492     # call 截断助手后站（eax=截断值）
SITE_RESIZE_CALL = 0x6F87A4DF   # call resize 站（[esp]=n）
SITE_PTS0_STORE = 0x6F87A4EE    # pts[0] 存储站（ecx=array）
RNG_CALL_SITES = (0x6F87A525, 0x6F87A569, 0x6F87A5AD)  # 生成核三 RNG 步进 call 站
RNG_SLOT = 0x6FBF16A0
HUGE_LIMIT = 0x7F000000


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


STUB_BASE = 0x21000000
STUB_STEP = 16


class Rig:
    def __init__(self):
        self.m = UC.Machine(GAME)
        mu = self.m.mu
        mu.mem_map(0, 0x1000)
        mu.mem_map(STUB_BASE, 0x10000)
        mu.mem_write(STUB_BASE, b"\xc3" * 0x10000)
        self.m.nstub = 0
        names = {slot: (d, n) for d, n, slot, _ in self.m.imports}

        def tslot(va):
            assert self.m.r(va, 2) == b"\xff\x25", hex(va)
            return self.m.r32(va + 2)

        self.m.install_engine_alloc(names[tslot(0x6F120628)], names[tslot(0x6F1205CE)])
        self.m.install_msvcr_math()
        # Storm realloc(#405) 包装：日志＋巨请求拒绝（调用点 5 实参被调方自清＝e0313c 先例）
        realloc_key = names[tslot(0x6F12062E)]
        self.alloc_log = []

        def _realloc(mm, ab):
            old, size = mm.r32(ab), mm.r32(ab + 4)
            self.alloc_log.append(("realloc", old, size))
            if size > HUGE_LIMIT:
                self.alloc_log.append(("refused", size))
                return 5, 0
            p = mm.alloc(size) if size else 0
            if old and p and size:
                nc = min(size, 0x10000)
                mm.mu.mem_write(p, bytes(mm.mu.mem_read(old, nc)))
            return 5, p

        self.m.set_import(realloc_key, _realloc)
        alloc_key = names[tslot(0x6F120628)]

        def _alloc(mm, ab):
            size = mm.r32(ab)
            self.alloc_log.append(("alloc", size))
            if size > HUGE_LIMIT:
                self.alloc_log.append(("refused", size))
                return 4, 0
            return 4, mm.alloc(size) if size else 0

        self.m.set_import(alloc_key, _alloc)

        def _skip(mm):
            mm.mu.reg_write(xr.UC_X86_REG_EIP, FUN_TRUNC_EXC + 7)

        self.m.add_site_hook(FUN_TRUNC_EXC, _skip)
        # 观测钩
        self.obs = {"trunc": [], "n": [], "pts0": [], "rng": 0, "faults": []}
        self.m.add_site_hook(SITE_TRUNC_RET, lambda mm: self.obs["trunc"].append(
            mm.mu.reg_read(xr.UC_X86_REG_EAX) - (1 << 32) if mm.mu.reg_read(xr.UC_X86_REG_EAX) >= (1 << 31) else mm.mu.reg_read(xr.UC_X86_REG_EAX)))
        self.m.add_site_hook(SITE_RESIZE_CALL, lambda mm: self.obs["n"].append(
            mm.r32(mm.mu.reg_read(xr.UC_X86_REG_ESP))))
        self.m.add_site_hook(SITE_PTS0_STORE, lambda mm: self.obs["pts0"].append(
            (mm.r(mm.mu.reg_read(xr.UC_X86_REG_ECX) + 12, 12).hex(), mm.r(mm.mu.reg_read(xr.UC_X86_REG_ECX), 12).hex())))
        for s in RNG_CALL_SITES:
            self.m.add_site_hook(s, lambda mm: self.obs.__setitem__("rng", self.obs["rng"] + 1))
        mu.hook_add(unicorn.UC_HOOK_MEM_INVALID, self._on_fault)

    def _on_fault(self, uc, access, address, size, value, user_data):
        self.obs["faults"].append((access, address, uc.reg_read(xr.UC_X86_REG_EIP)))
        return False

    def call(self, entry, args=(), ecx=None, edx=None, max_insns=8000000):
        return self.m.call(entry, args=args, ecx=ecx, edx=edx, max_insns=max_insns)

    def stub_addr(self, fn):
        addr = STUB_BASE + STUB_STEP * self.m.nstub
        self.m.nstub += 1
        self.m.add_func_hook(addr, fn)
        return addr

    def reset_obs(self):
        self.obs = {"trunc": [], "n": [], "pts0": [], "rng": 0, "faults": []}


def make_rec(rig, A, B, ASL, NS=0.5, TCS=0.0):
    rec = rig.m.alloc(0x8C)
    rig.m.wf(rec + 0x00, A[0]); rig.m.wf(rec + 0x04, A[1]); rig.m.wf(rec + 0x08, A[2])
    rig.m.wf(rec + 0x0C, B[0]); rig.m.wf(rec + 0x10, B[1]); rig.m.wf(rec + 0x14, B[2])
    rig.m.wf(rec + 0x18, ASL)
    rig.m.wf(rec + 0x3C, NS)
    rig.m.wf(rec + 0x40, TCS)
    for base in (0x4C, 0x50, 0x54, 0x58, 0x64, 0x70):
        rig.m.w32(rec + base, 0)
    rig.m.w32(rec + 0x7C, 0)
    return rec


def main():
    import hashlib as _h
    img_sha = _h.sha256(open(GAME, "rb").read()).hexdigest()
    rig = Rig()
    checks = []
    lines = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    def note(s):
        lines.append(s)

    def okline(name, cond, detail=""):
        chk(name, cond, detail)
        note("  [%s] %s %s" % ("PASS" if cond else "FAIL", name, detail))

    # ---------- §1 V0 正常基线 ----------
    note("== §1 V0 正常基线（T3 对拍口径） ==")
    rig.m.w32(RNG_SLOT, 0x12345678, 0x7C746084)
    rec = make_rec(rig, (0.0, 0.0, 0.0), (100.0, 0.0, 0.0), 20.0)
    vec = rec + 0x4C
    rig.reset_obs()
    rig.call(FUN_GEN, args=(vec,), ecx=rec)
    count, cap, array = rig.m.r32(vec), rig.m.r32(vec + 4), rig.m.r32(vec + 8)
    okline("v0.trunc", rig.obs["trunc"] == [7], "截断值=%s（trunc(100/20+2)=7）" % rig.obs["trunc"])
    okline("v0.n", rig.obs["n"] == [8], "resize 实参=%s" % rig.obs["n"])
    okline("v0.count_cap", count == 8 and cap == 8, "count=%d cap=%d" % (count, cap))
    okline("v0.array", array != 0, "array=0x%08x" % array)
    okline("v0.rng_steps", rig.obs["rng"] == 18, "RNG 步进=%d（3×(n−2)）" % rig.obs["rng"])
    st0 = rig.m.r32(RNG_SLOT)
    st1 = rig.m.r32(RNG_SLOT + 4)
    okline("v0.rng_final", st0 == 0xEE721ED6 and st1 == 0x34708874, "末态={0x%08x,0x%08x}（EV3 S 在档值）" % (st0, st1))
    p0 = rig.m.r(array, 12)
    p7 = rig.m.r(array + 7 * 12, 12)
    okline("v0.pts0", p0.hex() == "000000000000000000000000", "pts[0]=%s" % p0.hex())
    okline("v0.pts7", p7.hex() == "0000c8420000000000000000", "pts[7]=%s（=100.0f,0,0）" % p7.hex())

    # ---------- §2 V1 ASL=0 ----------
    note("")
    note("== §2 V1 ASL=0（len÷0=+inf → 截断支 eax=0 → n=1 → 无界中段环） ==")
    rig.m.w32(RNG_SLOT, 0x12345678, 0x7C746084)
    rec = make_rec(rig, (0.0, 0.0, 0.0), (100.0, 0.0, 0.0), 0.0)
    vec = rec + 0x4C
    rig.reset_obs()
    rig.alloc_log = []
    stop = "returned"
    try:
        rig.call(FUN_GEN, args=(vec,), ecx=rec, max_insns=24000)
    except UC.EmuError as ex:
        stop = str(ex)
    count, cap, array = rig.m.r32(vec), rig.m.r32(vec + 4), rig.m.r32(vec + 8)
    okline("v1.trunc", rig.obs["trunc"] == [0], "截断支返回=%s（inf/NaN 支 xor eax,eax）" % rig.obs["trunc"])
    okline("v1.n", rig.obs["n"] == [1], "resize 实参=%s（n=eax+1=1）" % rig.obs["n"])
    okline("v1.count_cap", count == 1 and cap == 1, "count=%d cap=%d" % (count, cap))
    okline("v1.array", array != 0, "array=0x%08x（12B 配额）" % array)
    okline("v1.stopped_march", "未达返回哨兵" in stop, "有界观察窗截停：%s" % stop[:120])
    iters = rig.obs["rng"] // 3
    okline("v1.march_iters", rig.obs["rng"] >= 270,
           "RNG 步进=%d（每轮 3 次）≥%d 整轮仍未达出口（出口 i==n−1=0 不可达；余 %d 步＝预算截停落中轮）" % (rig.obs["rng"], iters, rig.obs["rng"] % 3))
    if rig.obs["pts0"]:
        canary_pre, block_pre = rig.obs["pts0"][0]
        canary_post = rig.m.r(array + 12, 12).hex()
        block_post = rig.m.r(array, 12).hex()
        okline("v1.oob_march", canary_post != canary_pre,
               "配额外 canary array+12 前=%s 后=%s（越界写推进实证）" % (canary_pre, canary_post))
        okline("v1.pts0_overwrite", block_pre != block_post,
               "pts[0] 前=%s 后=%s（B 覆写 A：n−1=0 负索引折回首元素）" % (block_pre, block_post))
    else:
        okline("v1.oob_march", False, "pts0 站未触发")
    note("  分配日志=%s" % rig.alloc_log)

    # ---------- §3 V2/V3 非有限 len ----------
    note("")
    note("== §3 V2 len=NaN／V3 len=+inf（同 n=1 无界类） ==")
    for tag, B in (("v2", (float("nan"), 0.0, 0.0)), ("v3", (float("inf"), 0.0, 0.0))):
        rig.m.w32(RNG_SLOT, 0x12345678, 0x7C746084)
        rec = make_rec(rig, (0.0, 0.0, 0.0), B, 20.0)
        vec = rec + 0x4C
        rig.reset_obs()
        rig.alloc_log = []
        stop = "returned"
        try:
            rig.call(FUN_GEN, args=(vec,), ecx=rec, max_insns=24000)
        except UC.EmuError as ex:
            stop = str(ex)
        count, cap = rig.m.r32(vec), rig.m.r32(vec + 4)
        note("  -- %s：B=(%s,0,0)" % (tag, "NaN" if tag == "v2" else "inf"))
        okline("%s.trunc" % tag, rig.obs["trunc"] == [0], "截断支=%s" % rig.obs["trunc"])
        okline("%s.n" % tag, rig.obs["n"] == [1], "n=%s" % rig.obs["n"])
        okline("%s.march" % tag, "未达返回哨兵" in stop and rig.obs["rng"] >= 90,
               "无界环 %d 步 RNG（≈%d 轮）截停" % (rig.obs["rng"], rig.obs["rng"] // 3))

    # ---------- §4 V4/V5 负 n ----------
    note("")
    note("== §4 V4 n=0（零释放→[NULL] 写）／V5 n=−2（巨请求拒绝→填充环零页写） ==")
    # V4: 5/−1.4 = −3.571… +2 = −1.571… → trunc=−1 → n=0
    rig.m.w32(RNG_SLOT, 0x12345678, 0x7C746084)
    rec = make_rec(rig, (0.0, 0.0, 0.0), (5.0, 0.0, 0.0), -1.4)
    vec = rec + 0x4C
    rig.reset_obs()
    stop = "returned"
    try:
        rig.call(FUN_GEN, args=(vec,), ecx=rec, max_insns=200000)
    except UC.EmuError as ex:
        stop = str(ex)
    note("  V4 stop=%s" % stop[:160])
    okline("v4.trunc", rig.obs["trunc"] == [-1], "截断值=%s" % rig.obs["trunc"])
    okline("v4.n", rig.obs["n"] == [0], "resize 实参=%s" % rig.obs["n"])
    f = rig.obs["faults"]
    okline("v4.fault_store", bool(f) and f[0][1] == 0xFFFFFFF4 and f[0][2] == 0x6F87A500 and "0x6f87a500" in stop,
           "pts[0] 首存落执行台零页（0 页已映射＝执行台口径；真机零页不映射＝首存即崩）→次存 pts[n−1]=array−12 "
           "野写 0xfffffff4 未映射崩溃域 @0x6f87a500：%s" % stop[:120])
    okline("v4.vec_freed", rig.m.r32(vec) == 0 and rig.m.r32(vec + 4) == 0 and rig.m.r32(vec + 8) == 0,
           "释放路径三清=%d/%d/0x%08x" % (rig.m.r32(vec), rig.m.r32(vec + 4), rig.m.r32(vec + 8)))
    okline("v4.no_rng", rig.obs["rng"] == 0, "中段环零 RNG 步进（早于环）")
    # V5: 5/−1 = −5 +2 = −3 → trunc=−3 → n=−2
    rig.m.w32(RNG_SLOT, 0x12345678, 0x7C746084)
    rec = make_rec(rig, (0.0, 0.0, 0.0), (5.0, 0.0, 0.0), -1.0)
    vec = rec + 0x4C
    rig.reset_obs()
    rig.alloc_log = []
    stop = "returned"
    try:
        rig.call(FUN_GEN, args=(vec,), ecx=rec, max_insns=200000)
    except UC.EmuError as ex:
        stop = str(ex)
    note("  V5 stop=%s" % stop[:160])
    note("  V5 分配日志=%s" % rig.alloc_log)
    okline("v5.trunc", rig.obs["trunc"] == [-3], "截断值=%s" % rig.obs["trunc"])
    okline("v5.n", rig.obs["n"] == [0xFFFFFFFE], "resize 实参=0x%08x（n=−2 无符号形）" % (rig.obs["n"][0] if rig.obs["n"] else 0))
    refused = [e for e in rig.alloc_log if e[0] == "refused"]
    okline("v5.huge_refused", refused and refused[0][1] == 0xFFFFFFE8,
           "12n 回绕请求 0x%08x 被拒（32 位地址空间必然拒＝执行台口径）" % (refused[0][1] if refused else 0))
    okline("v5.fault_fill", "模拟异常" in stop and "0x6f0d36" in stop,
           "填充环自 array=0 零写崩溃域（执行台零页映射→写满 0x1000 零页后于未映射界崩；真机首写即崩）：%s" % stop[:120])
    note("  每帧 UV/blend 病态路径（cap∈{0,1}）可达性＝静态负结论：生成核 caller 恰两站"
         "（每帧重生成＋缓冲二次生成），创建体不直调；病态 ASL 经置脏→首帧重生成即入上四类"
         "崩溃域，活记录无法以 cap∈{0,1} 到达 UV 装配（e0313m-fhres-ev-static.txt §1.5）")

    # ---------- §5 ④差报分发 ----------
    note("")
    note("== §5 ④差报接收链真字节执行 ==")
    domain = rig.m.alloc(0x100)
    rig.m.mu.mem_write(domain + 0x4F, b"\x00")
    caps = []

    def lstub(mm, ab):
        caps.append(("chain", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r(mm.r32(ab), 44).hex()))
        return 1, 0

    def tstub(mm, ab):
        caps.append(("targeted", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r(mm.r32(ab), 44).hex()))
        return 1, 0

    def wstub(mm, ab):
        caps.append(("wrap", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r(mm.r32(ab), 44).hex()))
        return 1, 0

    stub_chain = rig.stub_addr(lstub)
    stub_target = rig.stub_addr(tstub)
    stub_wrap = rig.stub_addr(wstub)
    lvt1 = rig.m.alloc(0x40); rig.m.w32(lvt1 + 0x20, stub_chain)
    lvt2 = rig.m.alloc(0x40); rig.m.w32(lvt2 + 0x20, stub_chain)
    lobj1 = rig.m.alloc(0x10); rig.m.w32(lobj1, lvt1)
    lobj2 = rig.m.alloc(0x10); rig.m.w32(lobj2, lvt2)
    node2 = rig.m.alloc(8); rig.m.w32(node2, 0, 0, lobj2)
    node1 = rig.m.alloc(8); rig.m.w32(node1, 0, node2, lobj1)
    rig.m.w32(domain + 0x64, node1)
    pold = rig.m.alloc(4); rig.m.wf(pold, 1.5)
    pnew = rig.m.alloc(4); rig.m.wf(pnew, 2.5)
    # L1 域链派发
    caps.clear()
    rig.call(FUN_DIFFPUB, args=(pold, pnew, 0), ecx=domain)
    okline("l1.order", [c[0] for c in caps] == ["chain", "chain"], "双监听者依序=%s this={%s}" % ([c[0] for c in caps], ",".join("0x%08x" % c[1] for c in caps)))
    okline("l1.this", len(caps) == 2 and caps[0][1] == lobj1 and caps[1][1] == lobj2,
           "this 指针=链表节点 +8 域（lobj1/lobj2 依序）")
    expect = struct.pack("<III", 0x5E70726F, 0x6072656C, 0x60726C64).hex() \
        + struct.pack("<I", domain).hex() + struct.pack("<ff", 1.5, 2.5).hex() \
        + "000000000000000000000000" + "ffffffffffffffff"
    okline("l1.payload", caps and caps[0][2] == expect, "载荷 44B 逐位=%s" % (caps[0][2] if caps else "?"))
    okline("l1.payload_eq", caps and caps[1][2] == caps[0][2], "两监听者载荷同形")
    note("  载荷布局＝{常量 0x5e70726f,0x6072656c,0x60726c64, 域指针, 旧值 bits, 新值 bits, 0,0,0, −1,−1}＝11 dword＝44B")
    # L2 旗门
    caps.clear()
    rig.m.mu.mem_write(domain + 0x4F, b"\x01")
    rig.call(FUN_DIFFPUB, args=(pold, pnew, 0), ecx=domain)
    rig.m.mu.mem_write(domain + 0x4F, b"\x00")
    okline("l2.flag_gate", caps == [], "域旗 bit0 置位→零派发（caps=%s）" % [c[0] for c in caps])
    # L3 定向
    tvt = rig.m.alloc(0x40); rig.m.w32(tvt + 0x20, stub_target)
    tobj = rig.m.alloc(0x10); rig.m.w32(tobj, tvt)
    caps.clear()
    rig.call(FUN_DIFFPUB, args=(pold, pnew, tobj), ecx=domain)
    okline("l3.targeted", [c[0] for c in caps] == ["targeted"], "第三参非零→仅定向对象（caps=%s）" % [c[0] for c in caps])
    okline("l3.this", caps and caps[0][1] == tobj, "定向 this=tobj")
    okline("l3.payload", caps and caps[0][2] == expect, "定向载荷同形")
    # L4 姊妹体（+0x30 内包装）
    caps.clear()
    rig.call(FUN_LISTEN, args=(pold,), ecx=domain)
    okline("l4.direct_walk", len(caps) == 2, "FUN_6f10d800 直走查双派发=%d" % len(caps))
    wobj = rig.m.alloc(0x40); rig.m.w32(wobj + 0x30, lobj1)
    wnode = rig.m.alloc(8); rig.m.w32(wnode, 0, 0, wobj)
    rig.m.w32(domain + 0x64, wnode)
    caps.clear()
    rig.call(FUN_LISTEN_WRAP, args=(pold,), ecx=domain)
    okline("l4.wrap", [c[0] for c in caps] == ["chain"] and caps and caps[0][1] == lobj1,
           "0x6f10d830 经 +0x30 内包装派发 this=lobj1=%s" % [c[0] for c in caps])
    caps.clear()
    rig.m.w32(wobj + 0x30, 0)
    rig.call(FUN_LISTEN_WRAP, args=(pold,), ecx=domain)
    okline("l4.wrap_null", caps == [], "内包装 NULL→零派发")

    # ---------- 汇总 ----------
    npass = sum(1 for _, ok2, _ in checks if ok2)
    note("")
    note("== 汇总 ==")
    note("PASS %d/%d" % (npass, len(checks)))
    for n2, ok2, d2 in checks:
        if not ok2:
            note("[FAIL] %s %s" % (n2, d2))
    head = "E-0313 增补（FHRES-EV）执行台探针 evidence/parsers/probe_e0313m_fhres_ev_emu.py\n"
    head += "探针 sha256 %s\n目标 Game.dll sha256 %s\n" % (
        _h.sha256(open(os.path.abspath(__file__), "rb").read()).hexdigest(), img_sha)
    head += "口径：截断助手异常报告站 0x6f7714b6 按 EV3 先例 skip(7)；Storm realloc/alloc 挂日志包装，"
    head += "请求 >0x7F000000 记 refused 返 NULL（32 位地址空间必然拒）。\n\n"
    out = head + "\n".join(lines) + "\n"
    if "--write" in sys.argv:
        if npass != len(checks):
            print("SELF-CHECK FAILED (%d/%d) — 不写入" % (npass, len(checks)))
            for n2, ok2, d2 in checks:
                if not ok2:
                    print("  [FAIL] %s %s" % (n2, d2))
            sys.exit(1)
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(out)
        print("WROTE %s (%d B) PASS %d/%d" % (SUMMARY_OUT, len(out.encode("utf-8")), npass, len(checks)))
    else:
        print(out)
        print("PASS %d/%d" % (npass, len(checks)))


if __name__ == "__main__":
    main()
