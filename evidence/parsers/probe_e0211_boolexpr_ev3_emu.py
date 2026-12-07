# -*- coding: utf-8 -*-
"""
probe_e0211_boolexpr_ev3_emu.py — E-0211 增补Z-3（BOOLEXPR-EV3 续刀）uc_emu32 真字节验收向量（2026-12-07）
纯取证窗：unicorn 执行盘面 Game.dll 真实指令流，对拍「由反汇编读出后独立写成」的模型；
零 REA job、零 War3.exe 启动/attach、零 crates/ 触碰。台架配方承 probe_e0330_drive_emu.py（真解释器）与
probe_e0211_boolexpr_ev2_emu.py（Rig 替身边界）。
  H0  模拟台标定（selftest＋导入键）
  H1  F4 收口真字节：真解释器/真包装链 FUN_6f7e2fa0→FUN_6f7f2b40→FUN_6f7f1a20 跑真字节码——
      JASS 布尔字面量（型 8）RETURN 位型向量 {1,0,7}（无布尔钳制，帧槽 0 值单字透传）＋
      op 预算耗尽 rc=2 出参零写＋FUN_6f1bfac0 状态臂 3/7/0（不特判不销，ev2 未覆盖的三臂）＋
      VM_RUN 替身栈参钉值（args=0/out/limit=0x493e0）
  H2  F8 收口真体对拍：REQAPP/REQFLUSH/FUN_6f0f3030/FUN_6f0385c0/SLOT8 真体跑真 0x2c 记录带
      （ev2 该面为替身记录）——记录字节级对拍＋seq 恒基 0＋双站计数
  H3  沿留② q 解析核真体对拍：FUN_6f02f040→6f03a760→6f03a290→6f03a170 真体两连跑——
      同 tag 两跑两 q（无类型级缓存）＋自由链推回复用＋[q+0x10]=tag 写站
用法：
  python -I evidence/parsers/probe_e0211_boolexpr_ev3_emu.py            # stdout
  python -I evidence/parsers/probe_e0211_boolexpr_ev3_emu.py --write    # 全过才写摘要
  python -I evidence/parsers/probe_e0211_boolexpr_ev3_emu.py --check    # 与在档摘要逐字节对拍
"""
import argparse
import hashlib
import io
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import uc_emu32 as UC  # noqa: E402
from uc_emu32 import MAGIC, Machine, xr  # noqa: E402

GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0211-boolexpr-ev3-emu.txt")
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

VMGET, VM_RUN, VM_DERIVE, VM_KILL = 0x6F7E0400, 0x6F7E2FA0, 0x6F7E2F40, 0x6F7E3900
VMRUN_HOST, STAT2, DEPTHDEC, CTXFETCH = 0x6F1BFAC0, 0x6F18CB00, 0x6F1CB7A0, 0x6F1C6910
FRAME_ALLOC, FRAME_UNLINK, FRAME_FREE = 0x6F7ECF50, 0x6F7EC780, 0x6F7EC4B0
NAT_DISPATCH, NAT_POST, ARGSTACK = 0x6F7EF590, 0x6F7EF740, 0x6F7F3020
RESET_A, RESET_B = 0x6F7E36E0, 0x6F7E36F0
TLS5_GET, TLS_PUSH = 0x6F04EFB0, 0x6F7E58B0
SLOT8, REQAPP, REQFLUSH, SEQ_BASE = 0x6F279450, 0x6F0F26E0, 0x6F0F25D0, 0x6F0385C0
BAND_PUSH = 0x6F0F3030
Q_RESOLVER, Q_STAMP = 0x6F02F040, 0x6F03A760
Q_ROOT, Q_NEW, Q_POOLWRAP = 0x6F03A290, 0x6F03A170, 0x6F039A60
FOURCC_HASH = 0x6F17A710
ENGINE_ALLOC, ENGINE_FREE = 0x6F120628, 0x6F1205CE
G_MGR = 0x6FBB82BC
TAG_AGL = 0x2B61676C
VT_CAGENT_BASE = 0x6F95288C

BUF = io.StringIO()
STATE = {"pass": 0, "fail": 0}


def p(s=""):
    BUF.write(s + "\n")


def chk(tag, cond, msg):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s %s" % ("PASS" if cond else "FAIL", tag, msg))


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def new_machine():
    m = Machine(GAME_DLL)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    m.mu.mem_map(0, 0x1000)
    m.w32(0, 0xFFFFFFFF)
    # Preserve EAX across MSVC __security_check_cookie
    m.add_func_hook(0x6F771125, lambda mm, ab: (0, mm.mu.reg_read(xr.UC_X86_REG_EAX)))
    return m


def install_alloc(m):
    names = {slot: (dll, nm) for dll, nm, slot, _ in m.imports}

    def thunk_slot(va):
        if m.r(va, 2) != b"\xff\x25":
            raise UC.EmuError("0x%08x 不是导入转跳" % va)
        return m.r32(va + 2)

    m.install_engine_alloc(names[thunk_slot(ENGINE_ALLOC)], names[thunk_slot(ENGINE_FREE)])


def setup_vm_harness(m):
    """真解释器台架：VMGET→inst、帧分配替身、TLS 值栈、参数栈关断、入口/出口复位替身。"""
    inst = m.alloc(0x2900)
    m.add_func_hook(VMGET, lambda mm, ab: (0, inst))
    frames = []

    def h_falloc(mm, ab):
        fr = mm.alloc(0x140)
        mm.w32(fr, 0, 0)
        frames.append(fr)
        return 1, fr

    m.add_func_hook(FRAME_ALLOC, h_falloc)
    m.add_func_hook(FRAME_UNLINK, lambda mm, ab: (0, 0))
    m.add_func_hook(FRAME_FREE, lambda mm, ab: (1, 0))    # 0x6f7ec4b0(this, frame)——1 栈参
    m.add_func_hook(ARGSTACK, lambda mm, ab: (2, 0))      # 0x6f7f3020(inst, count, flag)——2 栈参
    m.add_func_hook(RESET_A, lambda mm, ab: (0, 0))
    m.add_func_hook(RESET_B, lambda mm, ab: (0, 0))
    m.add_func_hook(NAT_DISPATCH, lambda mm, ab: (1, 0))
    m.add_func_hook(NAT_POST, lambda mm, ab: (1, 0))
    tls5, tls_arr = m.alloc(0x40), m.alloc(0x100)
    m.w32(tls5 + 0x0C, tls_arr)
    m.w32(tls5 + 0x14, 0)
    m.add_func_hook(TLS5_GET, lambda mm, ab: (0, tls5))

    def h_tlspush(mm, ab):
        v = mm.r32(ab)
        d = mm.r32(tls5 + 0x14)
        mm.w32(tls_arr + d * 4, v)
        mm.w32(tls5 + 0x14, d + 1)
        return 1, 0

    m.add_func_hook(TLS_PUSH, h_tlspush)
    sent = (~(inst + 0x2864)) & 0xFFFFFFFF
    m.w32(inst + 0x2864, sent, sent)

    # saved-pc 数组容器（inst+0x24：{+0 容量,+4 计数,+8 数据基}）的 grow 原语——
    # FUN_6f7e5bd0 真体走 Storm.dll!#405 重分配导入，此处 python 侧行为等价承载（旧数据前 4*old_cap 字节保留）
    def h_grow(mm, ab):
        newcap = mm.r32(ab)
        oldcap = mm.r32(inst + 0x24)
        olddata = mm.r32(inst + 0x2C)
        newbuf = mm.alloc(max(newcap, 1) * 4)
        if olddata and oldcap:
            n = min(oldcap, newcap)
            if n:
                mm.w(newbuf, mm.r(olddata, 4 * n))
        mm.w32(inst + 0x24, newcap)
        mm.w32(inst + 0x2C, newbuf)
        return 1, newbuf

    m.add_func_hook(0x6F7E5BD0, h_grow)
    m.add_func_hook(0x6F7DEC70, lambda mm, ab: (1, 4))   # 缺省步长替身
    # 顶帧池（0x6FBEF99C）预播种一枚——真体 FUN_6f04d150 分配路不入台
    f2 = mm_seed_frame(m)
    return inst


def mm_seed_frame(m):
    f2 = m.alloc(0x140)
    m.w32(f2, 0)
    m.w32(0x6FBEF99C, f2)
    return f2


def craft_code_entry(m, inst, bc_addr, code=5):
    """FUN_6f7eda50 通道：[[inst+0x2888]+8][code*4]＝入口。"""
    tbl = m.alloc(0x20)
    m.w32(inst + 0x2888, tbl)
    m.w32(tbl, 0, 0)
    tbl2 = m.alloc(0x40)
    m.w32(tbl + 8, tbl2)
    m.w32(tbl2 + code * 4, bc_addr)


def h1(r=None):
    p("\n§H1 F4 收口真字节：真包装链跑真字节码＋FUN_6f1bfac0 状态臂 3/7/0＋VM_RUN 替身栈参钉值")
    # —— V1..V3 JASS 布尔字面量 RETURN 位型（真解释器）——
    for name, imm, want_out in (("bool_true", 1, 1), ("bool_false", 0, 0), ("bool_nonstd", 7, 7)):
        m = new_machine()
        install_alloc(m)
        inst = setup_vm_harness(m)
        m.w32(inst + 0x2858, 0)
        bc = m.alloc(0x40)
        m.w32(bc + 0x00, (0x0C << 24) | (0 << 16) | (8 << 8), imm)   # 0x0c 字面量：a=0 槽 0、b=8（boolean 型码）
        m.w32(bc + 0x08, 0x27000000, 0)                              # 0x27 RETURN
        craft_code_entry(m, inst, bc)
        out = m.alloc(4)
        m.w32(out, 0x5A5A5A5A)
        rc, _ = m.call(VM_RUN, args=(0, out, 300000, 0, 0), ecx=1, edx=5)
        chk("H1.%s" % name, rc == 1 and m.r32(out) == want_out and m.r32(inst + 0x70) == want_out,
            "真字节码 [0x0c b=8 imm=%d, 0x27 RETURN] 经 FUN_6f7e2fa0→6f7f2b40→6f7f1a20 真体：rc=1、"
            "*out=%d=帧槽 0 值原值单字透传（0x27 臂 *out=[inst+0x70]；型字不写、无布尔钳制——imm=%d 原样出参）"
            % (imm, want_out, imm))
    # —— V4 op 预算耗尽：rc=2、出参零写 ——
    m = new_machine()
    install_alloc(m)
    inst = setup_vm_harness(m)
    bc = m.alloc(0x40)
    m.w32(bc + 0x00, 0x00000000, 0)      # 0x00 未列臂＝空操作
    m.w32(bc + 0x08, 0x27000000, 0)
    craft_code_entry(m, inst, bc)
    out = m.alloc(4)
    m.w32(out, 0x5A5A5A5A)
    rc, _ = m.call(VM_RUN, args=(0, out, 1, 0, 0), ecx=1, edx=5)
    chk("H1.oplimit", rc == 2 and m.r32(out) == 0x5A5A5A5A,
        "真解释器 op 预算=1：pc 先推进再 cmp 预算（0x6f7f1c41）→rc=2、**出参零写**（RETURN 未执行）——"
        "FUN_6f1bfac0 入口已清零出参 ⇒ 超时叶 EAX=(2==1)?…:0＝0，与「Script function timeout!」日志臂闭合")
    # —— V5 FUN_6f1bfac0 状态臂 3/7/0（真体＋VM_RUN 替身；ev2 只钉了 1/2/6）——
    for st in (3, 7, 0):
        m = new_machine()
        install_alloc(m)
        host, vm = m.alloc(0x20), m.alloc(0x2A00)
        m.w32(VMRUN_HOST and host + 0x1C if False else host + 0x1C, vm)
        ctx_cell = m.alloc(0x40)
        m.w32(ctx_cell, 0)
        m.add_func_hook(CTXFETCH, lambda mm, ab: (0, ctx_cell))
        child = m.alloc(0x100)
        m.w32(host + 8, 0x2ABCDEF0)
        m.add_func_hook(VM_DERIVE, lambda mm, ab: (0, child))
        kill, stat2, depth = [], [], []

        def h_kill(mm, ab):
            kill.append((mm.r32(ab + 4), mm.r32(ab)))
            return 0, 0

        def h_stat2(mm, ab):
            stat2.append((mm.r32(ab + 4), mm.r32(ab)))
            return 0, 0

        def h_depth(mm, ab):
            depth.append(mm.r32(ab))
            return 0, 0

        m.add_func_hook(VM_KILL, h_kill)
        m.add_func_hook(STAT2, h_stat2)
        m.add_func_hook(DEPTHDEC, h_depth)
        vmrun_args = []

        def h_vmrun(mm, ab):
            # VM_RUN(ecx=子VM, edx=code, 栈参 arg1=p1 args, arg2=out, arg3=limit, arg4, arg5)
            vmrun_args.append((mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8)))
            mm.w32(mm.r32(ab + 4), 0x1111)
            return 5, st

        m.add_func_hook(VM_RUN, h_vmrun)
        out, cache = m.alloc(4), m.alloc(4)
        m.w32(out, 0x7B7B7B7B, cache, 0)
        m.w32(host + 0x10, 0)
        got, _ = m.call(VMRUN_HOST, args=(9, out, cache, 0, 0, 0), ecx=host)
        chk("H1.arm%d" % st, got == st and m.r32(out) == 0x1111 and kill == [] and stat2 == []
            and vmrun_args and vmrun_args[0][2] == 0x493E0 and m.r32(cache) == child,
            "FUN_6f1bfac0 真体状态 %d：EAX=%d、出参已写、**不销子 VM 不日志**（1/2/6 之外无特判臂）；"
            "VM_RUN 替身栈参钉值 arg3=0x493e0＝op 预算 300000 明写；缓存槽保留子 VM（调用方 eval 尾销）"
            % (st, st))
    p("")


def h2():
    p("\n§H2 F8 收口真体对拍：REQAPP/REQFLUSH/带容器/SLOT8/FUN_6f0385c0 真字节记录带")
    m = new_machine()
    install_alloc(m)
    ctx = m.alloc(0x140)
    data = m.alloc(8 * 0x2C)
    m.w32(ctx + 0x114, data)          # 容器(ctx+0x108) +0xC 数据基
    m.w32(ctx + 0x11C, 8)             # +0x14 容量
    m.w32(ctx + 0x120, 8)             # +0x18 容量（FUN_6f0f3030 用）
    m.w32(ctx + 0x124, 0)             # +0x1C 计数
    blob = m.alloc(0x2C)
    m.w32(blob, 0x5E70726F, 0x60666C67, 4448, 2)
    m.w32(blob + 0x10, 0, 0, 0, 0)
    m.w32(blob + 0x20, 0, 0xFFFFFFFF, 0xFFFFFFFF)
    # FUN_6f0385c0 真体（CAgent 基类槽8 缺省恒零）
    rc0, _ = m.call(SEQ_BASE, args=(0x1234,), ecx=0)
    # FUN_6f043dd0 真体站 1（seq=0）
    got, _ = m.call(0x6F043DD0, args=(0, ctx, blob, 0), ecx=0x7000)
    cnt = m.r32(ctx + 0x124)
    r0 = m.r(data + 0x00, 0x2C)
    r1 = m.r(data + 0x2C, 0x2C)
    rec0 = list(struct.unpack("<11I", r0))
    rec1 = list(struct.unpack("<11I", r1))
    chk("H2.zero", rc0 == 0,
        "FUN_6f0385c0 真体＝xor eax,eax;ret 4：任意实参恒返 0（CTriggerWar3 槽8 的 seq 基恒 0、EAX=2 恒定）")
    chk("H2.station1", got == 0 and cnt == 2 and rec0[:5] == [0x5E70726F, 0x60666C67, 0, 2, 0]
        and rec0[7] == 0 and rec0[8] == 4448 and rec0[9] == 0xFFFFFFFF and rec0[10] == 0xFFFFFFFF
        and rec1[:5] == [4448, 0, 1, 0, 1] and rec1[9] == 0xFFFFFFFF and rec1[10] == 0xFFFFFFFF,
        "FUN_6f043dd0 真体站 1（seq=0, out≠0）：带计数 0→2；记录 0＝REQAPP（blob 拷贝＋[+8]清 0＋[+0x1c]=arg4=0"
        "＋[+0x20]=4448，模板 [+0xc]=2 保留）；记录 1＝REQFLUSH（{tag=4448, seq=0, kind=1, 0, 1, 0×4, −1, −1}）")
    # SLOT8 真体双站（在站 1 直调之后追加 4 条）
    got, _ = m.call(SLOT8, args=(ctx,), ecx=0x7000)
    cnt2 = m.r32(ctx + 0x124)
    r2 = list(struct.unpack("<11I", m.r(data + 2 * 0x2C, 0x2C)))
    r3 = list(struct.unpack("<11I", m.r(data + 3 * 0x2C, 0x2C)))
    r4 = list(struct.unpack("<11I", m.r(data + 4 * 0x2C, 0x2C)))
    r5 = list(struct.unpack("<11I", m.r(data + 5 * 0x2C, 0x2C)))
    ok = (got == 2 and cnt2 == 6
          and r2[:4] == [0x5E70726F, 0x60666C67, 0, 2] and r2[8] == 4448
          and r3[:5] == [4448, 0, 1, 0, 1] and r3[9] == 0xFFFFFFFF
          and r4[:4] == [0x5E70726F, 0x60666C67, 0, 1] and r4[8] == 4448
          and r5[:5] == [4448, 0, 1, 1, 1] and r5[9] == 0xFFFFFFFF)
    got0, _ = m.call(SLOT8, args=(0,), ecx=0x7000)
    cnt3 = m.r32(ctx + 0x124)
    chk("H2.slot8", ok and got0 == 2 and cnt3 == 6,
        "SLOT8 0x6f279450 真体（out≠0）：EAX=2（seq 基 FUN_6f0385c0 恒 0＋双站各 +1）、带 2→6；"
        "SLOT8 站 1 记录＝REQAPP{模板 [+0xc]=2}＋REQFLUSH{seq=0, kind=1}、站 2＝REQAPP{模板 [+0xc]=1}"
        "＋REQFLUSH{seq=1, kind=1}（movdqu 两模板仅 +0xc 异 2/1 复验）；out=0 臂：EAX=2、带零写"
        "（FUN_6f043dd0 零调，test edi/je 双跳）")
    p("")


def h3():
    p("\n§H3 沿留② q 解析核真体对拍：同 tag 两跑两 q（无类型级缓存）＋自由链推回复用")
    m = new_machine()
    install_alloc(m)
    mgr = m.alloc(0x40)
    buckets = m.alloc(12 * 64)
    m.w32(G_MGR, mgr)
    m.w32(mgr + 0x28, buckets)
    m.w32(mgr + 0x30, 63)
    m.w32(mgr + 0x34, 0)
    tag_cell = m.alloc(4)
    m.w32(tag_cell, TAG_AGL)
    hsh, _ = m.call(FOURCC_HASH, args=(), ecx=tag_cell)
    node = m.alloc(0x80)
    m.w32(node + 4, hsh)
    m.w32(node + 0x18, TAG_AGL)
    b = buckets + (hsh & 63) * 12
    m.w32(b, 0)
    m.w32(b + 8, node)
    ebx = m.alloc(0x40)
    m.w32(ebx + 4, TAG_AGL)

    def run_resolve():
        # FUN_6f02f040 契约：命中路 q 经 EAX 返回（FUN_6f03a760 的出参写自身帧局部 [ebp-4]，非调用方指针）
        q, _ = m.call(Q_RESOLVER, args=(0,), ecx=ebx)
        return q

    q1 = run_resolve()
    root = m.r32(mgr + 0x34)
    ok1 = (q1 != 0 and m.r32(q1) == VT_CAGENT_BASE
           and m.r32(q1 + 0xC) == TAG_AGL and m.r32(q1 + 0x10) == TAG_AGL
           and m.r32(root + 0x18) == 1 and m.r32(root + 0x1C) == 1
           and m.r32(q1 + 4) == 0 and m.r32(q1 + 8) == 0)
    q2 = run_resolve()
    ok2 = (q2 != 0 and q2 != q1 and m.r32(q2 + 0x10) == TAG_AGL
           and m.r32(root + 0x18) == 2)
    # 自由链推回 q1 → 第三跑复用
    m.w32(q1 - 4, 0)
    m.w32(root + 0x14, q1 - 4)
    q3 = run_resolve()
    chk("H3.qcache", ok1 and ok2 and q3 == q1 and m.r32(root + 0x18) == 3,
        "FUN_6f02f040 真体三跑（同 tag '+agl' 通道实跑）：跑 1 根单例惰建＋新 q{vt=0x6f95288c, +0xc='+agl', "
        "+0x10=tag}（[q+0x10]=请求 tag 写站）；跑 2 同 tag **第二枚 q（q2≠q1）＝无类型级缓存**；"
        "推回自由链后跑 3 复用 q1——q 逐解析分配（自由链复用），增补Z 沿留②「6f03a760/6f03a780 未对拍」闭；"
        "kind 对随 q 实例走，q 表项值域仍属沿留① 运行期配方")
    p("")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    p("# E-0211 增补Z-3（BOOLEXPR-EV3 续刀）真字节验收向量（emu）")
    p("")
    p("§H0 模拟台标定")
    sha = sha256_file(GAME_DLL)
    p("目标: Game.dll sha256 %s" % sha)
    chk("H0.sha", sha == EXPECTED_GAME_SHA256, "Game.dll sha256 与在档一致")
    m = UC.Machine(GAME_DLL)
    buf = io.StringIO()
    import contextlib
    with contextlib.redirect_stdout(buf):
        ok = UC.selftest(m)
    chk("H0.selftest", ok, "uc_emu32 标定自检：%s" % buf.getvalue().strip().split("\n")[-1])
    names = {slot: (dll, nm) for dll, nm, slot, _ in m.imports}

    def thunk_slot(va):
        if m.r(va, 2) != b"\xff\x25":
            raise UC.EmuError("0x%08x 不是导入转跳" % va)
        return m.r32(va + 2)

    chk("H0.keys", bool(names.get(thunk_slot(ENGINE_ALLOC))) and bool(names.get(thunk_slot(ENGINE_FREE))),
        "导入键齐：引擎分配/释放＝%s/%s" % (names[thunk_slot(ENGINE_ALLOC)][1], names[thunk_slot(ENGINE_FREE)][1]))
    h1()
    h2()
    h3()
    text = "\n".join(["# E-0211 增补Z-3（BOOLEXPR-EV3 续刀）真字节验收向量（emu）",
                       BUF.getvalue(),
                       "-- 自检 %d/%d PASS" % (STATE["pass"], STATE["pass"] + STATE["fail"])])
    print(text, end="")
    print("\n-- 探针 %d/%d PASS" % (STATE["pass"], STATE["pass"] + STATE["fail"]))
    if args.write:
        if STATE["fail"]:
            print("-- 有败，拒写摘要", file=sys.stderr)
            return 1
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("-- 摘要已写 %s" % SUMMARY_OUT)
    if args.check:
        want = open(SUMMARY_OUT, "rb").read()
        got = text.encode("utf-8")
        if want != got:
            print("-- --check 不一致（在档 %d 字节 vs 本次 %d 字节）" % (len(want), len(got)), file=sys.stderr)
            return 1
        print("-- --check 逐字节一致")
    return 0 if STATE["fail"] == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
