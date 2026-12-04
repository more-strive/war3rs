# -*- coding: utf-8 -*-
"""
probe_e0330_drive_emu.py — E-0330 增补二（AIDRIVE-EV）真字节 Unicorn (uc_emu32)
对拍探针，直接执行 War3 1.27 Game.dll 真实机器码闭合 G1–G11 与 G10：
  - G1/G4/G11 (D01–D10): CAiThread::Run@0x6f890960 返回码分叉（eax∈{1,2,3,4,5,7}，
    code==0 与 code!=0 双路）、[0x6fbf1854] 与 [CAiPlayer+0x29c] 实测切换/复原
  - G2 (T01–T07): CAiThread::ScheduleTimer@0x6f892360 → CAgentTimer::Start@0x6f0437e0
    → StartCore@0x6f0430d0（Family1、0.0001f 下界、120s 分块、取消旧节点）
    → OnExpire@0x6f043b70 → CAiThread::OnTimer@0x6f8924a0 (vt+0xc)
  - G3 (Q01–Q03): 0x6f8a1ac0 → 0x6f8953d0 延迟单位指令队列（+0x2dc），零线程触碰
  - G5 (S01–S04): CAiPlayer::StartThread@0x6f89dc10 满 6 槽第 7 次零副作用、空槽派发、
    CAiThread::Init@0x6f891030 同步直调 Run、重入嵌套保存/复原上下文
  - G6 (F01–F05): FUN_6f7e2fa0 → FUN_6f7f2b40 五参含义、无 <init>、续跑条件、退栈清理
  - G7 (P01–P06): Sleep@0x6f894ff0 → 0x6f8a1400 → 0x6f7e3b90 / FloatStat::Set 写入序、
    解释器 0x6f7f1a20 0x15 臂（返 3/4/2 与下一条 pc）及续跑体 FUN_6f7f1970
  - G8 (R01–R05): FUN_6f7e2f60 第 2 参=run_init、名查不中=5、有 pc 时续跑优先（硬编码 300000）
  - G9 (H01–H04): CAiPlayer::EvalHeroSkill@0x6f89db40 → CAiThread::EvalHeroSkill@0x6f892030
    全序（空槽/code=0 返 0、切[0x6fbf1854]→SetCurrentHero→临时VM建/跑/销→清cur_hero→复原）
  - G10 (N01–N35): 零页未映射下实跑全 27 名空守卫 AI native（20 void＋7 返 0）与 8 名无守卫直解引用

用法：
  python -I evidence/parsers/probe_e0330_drive_emu.py [--write | --check]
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

from uc_emu32 import EmuError, MAGIC, Machine, xr  # noqa: E402

GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0330-drive-emu.txt")
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

G_WORLD = 0x6FBE4238
G_CUR_AI_THREAD = 0x6FBF1854
G_TIMER_MGR = 0x6FBB82BC
G_FLOAT_ZERO = 0x6FBB81D4
G_FLOAT_ONE = 0x6FBB81D8
G_FLOAT_120 = 0x6FBB8324
G_EV_STRUCT = 0x6FB59820
G_MAIN_STR = 0x6F96FBE0
VT_CAI_THREAD = 0x6FA6A42C
VT_FLOAT_STAT = 0x6F96FD80
VT_CAGENT_TIMER = 0x6F952AA0


def f2u(f):
    return struct.unpack("<I", struct.pack("<f", f))[0]


def s32(v):
    v &= 0xFFFFFFFF
    return v - 0x100000000 if v >= 0x80000000 else v


def fcc(s):
    return struct.unpack(">I", s.encode("ascii"))[0]


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while True:
            b = f.read(1 << 20)
            if not b:
                break
            h.update(b)
    return h.hexdigest()


def new_machine(map_zero=True):
    m = Machine(GAME_DLL)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    if map_zero:
        m.mu.mem_map(0, 0x1000)
        m.w32(0, 0xFFFFFFFF)
    m.wf(G_FLOAT_ZERO, 0.0)
    m.wf(G_FLOAT_ONE, 1.0)
    m.wf(G_FLOAT_120, 120.0)
    # Preserve EAX across MSVC __security_check_cookie
    m.add_func_hook(0x6F771125, lambda mm, ab: (0, mm.mu.reg_read(xr.UC_X86_REG_EAX)))
    return m


def nested_call(m, entry, args=(), ecx=0, edx=0, stack_top=None):
    """Nested call inside a func_hook without clobbering outer registers or stack."""
    mu = m.mu
    reg_ids = [
        xr.UC_X86_REG_EAX, xr.UC_X86_REG_EBX, xr.UC_X86_REG_ECX, xr.UC_X86_REG_EDX,
        xr.UC_X86_REG_ESI, xr.UC_X86_REG_EDI, xr.UC_X86_REG_EBP, xr.UC_X86_REG_ESP,
        xr.UC_X86_REG_EIP, xr.UC_X86_REG_EFLAGS, xr.UC_X86_REG_MXCSR,
    ]
    saved = {r: mu.reg_read(r) for r in reg_ids}
    if stack_top is None:
        buf = m.alloc(0x4000)
        stack_top = buf + 0x3F00
    esp = stack_top
    for v in reversed(args):
        esp -= 4
        m.w32(esp, v)
    esp -= 4
    m.w32(esp, MAGIC)
    mu.reg_write(xr.UC_X86_REG_ECX, ecx & 0xFFFFFFFF)
    mu.reg_write(xr.UC_X86_REG_EDX, edx & 0xFFFFFFFF)
    mu.reg_write(xr.UC_X86_REG_ESP, esp)
    mu.reg_write(xr.UC_X86_REG_EBP, 0)
    mu.emu_start(entry, MAGIC, 0, 500000)
    ret_eax = mu.reg_read(xr.UC_X86_REG_EAX)
    for r, val in saved.items():
        mu.reg_write(r, val)
    return ret_eax


def run_probe():
    buf = io.StringIO()
    passed = 0
    failed = 0

    def p(line=""):
        buf.write(line + "\n")

    def vec(tag, cond, detail):
        nonlocal passed, failed
        if cond:
            passed += 1
            p(f"[PASS] {tag}: {detail}")
        else:
            failed += 1
            p(f"[FAIL] {tag}: {detail}")

    p("# E-0330 增补二（AIDRIVE-EV）驱动路径空洞 G1–G11＋G10 uc_emu32 真字节验证")
    g_sha = sha256_file(GAME_DLL)
    p(f"Game.dll sha256 = {g_sha}")
    assert g_sha == EXPECTED_GAME_SHA256

    # =========================================================================
    # GROUP G1 / G4 / G11: CAiThread::Run @ 0x6f890960 (D01–D10)
    # =========================================================================
    p("\n## Group G1/G4/G11: CAiThread::Run@0x6f890960 返回码分叉与 [0x6fbf1854] 实测写/复原")
    m1 = new_machine(map_zero=True)
    ptr_map1 = {}
    m1.add_func_hook(0x6F044150, lambda mm, ab: (0, ptr_map1.get(tuple(mm.r32(mm.mu.reg_read(xr.UC_X86_REG_ECX), 2)), 0)))

    ai_p1 = m1.alloc(0x400)
    th1 = m1.alloc(0x80)
    m1.w32(th1 + 0x2C, 0x101, 0x201)
    ptr_map1[(0x101, 0x201)] = ai_p1
    m1.w32(th1 + 0x38, 0x7001)  # thread vm_id
    m1.w32(th1 + 0x40, 0)       # slot_idx = 0

    g1_state = {"ret_2f60": 1, "ret_2fa0": 1, "log_2f60": [], "log_2fa0": [], "log_sched": []}

    def h_2f60(mm, ab):
        g1_state["log_2f60"].append((
            mm.mu.reg_read(xr.UC_X86_REG_ECX),
            mm.mu.reg_read(xr.UC_X86_REG_EDX),
            mm.r32(ab, 4),
            mm.r32(G_CUR_AI_THREAD),
            mm.r32(ai_p1 + 0x29C),
        ))
        return 4, g1_state["ret_2f60"]

    def h_2fa0(mm, ab):
        g1_state["log_2fa0"].append((
            mm.mu.reg_read(xr.UC_X86_REG_ECX),
            mm.mu.reg_read(xr.UC_X86_REG_EDX),
            mm.r32(ab, 5),
            mm.r32(G_CUR_AI_THREAD),
            mm.r32(ai_p1 + 0x29C),
        ))
        return 5, g1_state["ret_2fa0"]

    def h_sched1(mm, ab):
        dur_p = mm.r32(ab)
        g1_state["log_sched"].append((mm.mu.reg_read(xr.UC_X86_REG_ECX), dur_p, mm.rf(dur_p)))
        return 1, 0

    m1.add_func_hook(0x6F7E2F60, h_2f60)
    m1.add_func_hook(0x6F7E2FA0, h_2fa0)
    m1.add_func_hook(0x6F892360, h_sched1)

    OLD_TH = 0xDEADBEEF
    m1.w32(th1 + 0x3C, 0)       # code == 0 ("main")
    m1.wf(th1 + 0x28, 2.5)
    for idx, rc in enumerate((1, 2, 3, 4, 5, 7), 1):
        g1_state["ret_2f60"] = rc
        g1_state["log_2f60"].clear()
        g1_state["log_sched"].clear()
        m1.w32(G_CUR_AI_THREAD, OLD_TH)
        m1.w32(ai_p1 + 0x29C, 5)
        m1.call(0x6F890960, ecx=th1)
        ok_call = (len(g1_state["log_2f60"]) == 1
                   and g1_state["log_2f60"][0] == (0x7001, G_MAIN_STR, [0, 1, 1, 300000], th1, 0))
        ok_rest = (m1.r32(G_CUR_AI_THREAD) == OLD_TH and m1.r32(ai_p1 + 0x29C) == 5)
        if rc == 2:
            ok_sc = (len(g1_state["log_sched"]) == 1 and g1_state["log_sched"][0][0] == th1
                     and g1_state["log_sched"][0][1] == G_FLOAT_ONE and g1_state["log_sched"][0][2] == 1.0)
        elif rc == 3:
            ok_sc = (len(g1_state["log_sched"]) == 1 and g1_state["log_sched"][0][0] == th1
                     and g1_state["log_sched"][0][2] == 2.5)
        else:
            ok_sc = (len(g1_state["log_sched"]) == 0)
        vec(f"D{idx:02d}", ok_call and ok_rest and ok_sc,
            f"Run(code=0, rc={rc}): in_ctx=(0x{th1:x},0), rest=(0x{OLD_TH:x},5), sched={[(hex(a), b) for _, a, b in g1_state['log_sched']]}")

    # code != 0 path (D07–D10)
    m1.w32(th1 + 0x3C, 0x1234)
    m1.w32(th1 + 0x40, 3)
    m1.wf(th1 + 0x28, 4.25)
    for idx, rc in enumerate((1, 2, 3, 7), 7):
        g1_state["ret_2fa0"] = rc
        g1_state["log_2fa0"].clear()
        g1_state["log_sched"].clear()
        m1.w32(G_CUR_AI_THREAD, OLD_TH)
        m1.w32(ai_p1 + 0x29C, 0)
        m1.call(0x6F890960, ecx=th1)
        ok_call = (len(g1_state["log_2fa0"]) == 1
                   and g1_state["log_2fa0"][0] == (0x7001, 0x1234, [0, 0, 300000, 0, 0], th1, 3))
        ok_rest = (m1.r32(G_CUR_AI_THREAD) == OLD_TH and m1.r32(ai_p1 + 0x29C) == 0)
        if rc == 2:
            ok_sc = (len(g1_state["log_sched"]) == 1 and g1_state["log_sched"][0][1] == G_FLOAT_ONE)
        elif rc == 3:
            ok_sc = (len(g1_state["log_sched"]) == 1 and g1_state["log_sched"][0][2] == 4.25)
        else:
            ok_sc = (len(g1_state["log_sched"]) == 0)
        vec(f"D{idx:02d}", ok_call and ok_rest and ok_sc,
            f"Run(code=0x1234, rc={rc}): in_ctx=(0x{th1:x},3), rest=(0x{OLD_TH:x},0), sched={[(hex(a), b) for _, a, b in g1_state['log_sched']]}")

    # =========================================================================
    # GROUP G2: ScheduleTimer -> CAgentTimer::Start -> StartCore -> OnExpire -> OnTimer (T01–T07)
    # =========================================================================
    p("\n## Group G2: ScheduleTimer@0x6f892360 → CAgentTimer (Family1/120s/0.0001f) → OnExpire → OnTimer")
    m2 = new_machine(map_zero=True)
    ptr_map2 = {}
    m2.add_func_hook(0x6F044150, lambda mm, ab: (0, ptr_map2.get(tuple(mm.r32(mm.mu.reg_read(xr.UC_X86_REG_ECX), 2)), 0)))

    world2 = m2.alloc(0x400)
    m2.w32(world2 + 0x3E0, 1)
    m2.w32(G_WORLD, world2)

    tmgr = m2.alloc(0x80)
    fam1 = m2.alloc(0x80)
    fam2 = m2.alloc(0x80)
    m2.w32(tmgr + 0x08, 1)     # active dispatch flag checked at 0x6f043cc2
    m2.w32(tmgr + 0x40, fam1)  # Family 1 (clock_sel == 0)
    m2.w32(tmgr + 0x44, fam2)  # Family 2 (clock_sel != 0)
    m2.wf(fam1 + 0x40, 10.0)   # Family 1 now = 10.0s
    m2.w32(fam1 + 0x50, 100)   # seq counter
    m2.w32(G_TIMER_MGR, tmgr)

    ai_p2 = m2.alloc(0x400)
    th2 = m2.alloc(0x80)
    m2.w32(th2 + 0x00, VT_CAI_THREAD)
    m2.w32(th2 + 0x04, 5)      # refcount >= 2 so dec never frees
    m2.w32(th2 + 0x24, VT_FLOAT_STAT)
    m2.w32(th2 + 0x2C, 0x201, 0x202)
    ptr_map2[(0x201, 0x202)] = ai_p2
    m2.w32(th2 + 0x44, VT_CAGENT_TIMER)

    g2_ins, g2_rem, g2_runs = [], [], []
    node_pool = [m2.alloc(0x40) for _ in range(8)]
    node_idx = [0]

    def h_sp_ctor(mm, ab):
        out = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        obj = mm.r32(ab)
        mm.w32(out, obj)
        if obj:
            mm.w32(obj + 4, mm.r32(obj + 4) + 1)
        return 1, out

    def h_tins(mm, ab):
        fam = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        t_obj, eid_ptr, step_bits, dl_ptr, seq = mm.r32(ab, 5)
        nd = node_pool[node_idx[0]]
        node_idx[0] += 1
        m2.w32(nd + 0x0C, fam)
        m2.w32(nd + 0x10, 0)
        m2.w32(nd + 0x12, 0)
        m2.w32(nd + 0x18, t_obj)
        m2.w32(nd + 0x1C, mm.r32(eid_ptr))
        g2_ins.append((fam, t_obj, mm.r32(eid_ptr), step_bits, mm.rf(dl_ptr), seq, nd))
        return 5, nd

    def h_trem(mm, ab):
        fam = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        t_obj, eid_ptr, rem_ptr = mm.r32(ab, 3)
        nd = node_pool[node_idx[0]]
        node_idx[0] += 1
        m2.w32(nd + 0x1C, mm.r32(eid_ptr))
        g2_rem.append((fam, t_obj, mm.r32(eid_ptr), mm.rf(rem_ptr), nd))
        return 3, nd

    m2.add_func_hook(0x6F037CA0, h_sp_ctor)
    m2.add_func_hook(0x6F038AD0, lambda mm, ab: (0, 0x41497472))
    m2.add_func_hook(0x6F02FBF0, lambda mm, ab: (0, 1))
    m2.add_func_hook(0x6F043670, h_tins)
    m2.add_func_hook(0x6F043260, h_trem)
    m2.add_func_hook(0x6F890960, lambda mm, ab: (g2_runs.append(mm.mu.reg_read(xr.UC_X86_REG_ECX)) or 0, 0))

    dur_buf = m2.alloc(0x10)
    # T01: normal 2.5s
    m2.wf(dur_buf, 2.5)
    m2.call(0x6F892360, args=(dur_buf,), ecx=th2)
    fam, tobj, eid, sbits, dl, seq, nd0 = g2_ins[-1]
    vec("T01", fam == fam1 and tobj == th2 + 0x44 and eid == 0xD01BF
        and sbits == f2u(2.5) and dl == 12.5 and seq == 101
        and m2.r32(th2 + 0x44 + 0x08) == th2 and (m2.r32(th2 + 0x44 + 0x10) & 0x16) == 0,
        f"ScheduleTimer(2.5s): fam=Fam1, timer=th+0x44, ev=0x{eid:x}, dl={dl}, seq={seq}, target=th2")

    # T02: 0.0s & -5.0s clamp to 0.0001f (0x38d1b717) + cancels previous node (T04)
    m2.wf(dur_buf, 0.0)
    m2.call(0x6F892360, args=(dur_buf,), ecx=th2)
    _, _, _, sbits_zero, _, _, nd1 = g2_ins[-1]
    nd0_stale = (m2.r32(nd0 + 0x10) & 0x10000) != 0
    m2.wf(dur_buf, -5.0)
    m2.call(0x6F892360, args=(dur_buf,), ecx=th2)
    _, _, _, sbits_neg, _, _, nd2 = g2_ins[-1]
    vec("T02", sbits_zero == 0x38D1B717 and sbits_neg == 0x38D1B717,
        f"dur=0.0/-5.0 钳至 0x{sbits_zero:08x}/0x{sbits_neg:08x} (0.0001f)")
    vec("T04", nd0_stale and (m2.r32(nd1 + 0x10) & 0x10000) != 0,
        f"重排取消前节点：old_node+0x10 |= 0x10000 (nd0=0x{m2.r32(nd0+0x10):x}, nd1=0x{m2.r32(nd1+0x10):x})")

    # T03: 120s chunking (250.5s -> 2 chunks + soft-float fmod@0x6f053df0 rem=0x4128000c ≈ 10.5000114s)
    m2.wf(dur_buf, 250.5)
    m2.call(0x6F892360, args=(dur_buf,), ecx=th2)
    _, _, _, sbits_chk, dl_chk, _, nd3 = g2_ins[-1]
    chunks_tot = m2.r32(th2 + 0x44 + 0x14) & 0xFFFF
    chunks_rem = (m2.r32(th2 + 0x44 + 0x14) >> 16) & 0xFFFF
    rem_bits = m2.r32(th2 + 0x44 + 0x18)
    rem_f = m2.rf(th2 + 0x44 + 0x18)
    vec("T03", chunks_tot == 2 and chunks_rem == 2 and rem_bits == 0x4128000C
        and sbits_chk == f2u(120.0) and dl_chk == 130.0 and (m2.r32(th2 + 0x44 + 0x10) & 0x10) != 0,
        f"250.5s 分块：chunks={chunks_tot}/{chunks_rem}, soft-fmod rem=0x{rem_bits:08x}({rem_f:.7f}s), 首段=120.0s, dl={dl_chk}")

    # T06: OnExpire@0x6f043b70 on 2-chunk timer: expire#1 (2->1 no fire), expire#2 (1->0 schedules rem 0x4128000c, no fire)
    g2_runs.clear()
    g2_rem.clear()
    m2.w32(ai_p2 + 0x1D8, 0)
    m2.call(0x6F043B70, args=(nd3,), ecx=th2 + 0x44)
    c_after1 = (m2.r32(th2 + 0x44 + 0x14) >> 16) & 0xFFFF
    run_after1 = len(g2_runs)
    m2.call(0x6F043B70, args=(nd3,), ecx=th2 + 0x44)
    c_after2 = (m2.r32(th2 + 0x44 + 0x14) >> 16) & 0xFFFF
    run_after2 = len(g2_runs)
    rem_nd = g2_rem[-1][4] if g2_rem else 0
    vec("T06", c_after1 == 1 and run_after1 == 0 and c_after2 == 0 and run_after2 == 0
        and len(g2_rem) == 1 and f2u(g2_rem[0][3]) == 0x4128000C and (m2.r32(th2 + 0x44 + 0x10) & 0x10) == 0,
        f"分块到期：第1次 rem_chunks=1(0 fire)；第2次 rem_chunks=0 排余量 0x{f2u(g2_rem[0][3]):08x}({g2_rem[0][3]:.7f}s)(0 fire, flag 0x10 清)")

    # T05: 3rd expire (rem_nd) fires real CAiThread::OnTimer@0x6f8924a0 via vt+0xc -> invokes Run!
    m2.call(0x6F043B70, args=(rem_nd,), ecx=th2 + 0x44)
    vec("T05", m2.r32(G_EV_STRUCT + 8) == 0xD01BF and m2.r32(G_EV_STRUCT + 0x10) == th2 + 0x44
        and m2.r32(th2 + 0x44 + 0x0C) == 0 and m2.r32(th2 + 0x44 + 0x08) == 0
        and g2_runs == [th2],
        f"余量到期：0x6fb59828=0xd01bf, timer 清零, vt+0xc 直调 CAiThread::OnTimer→Run([0x{th2:x}])")

    # T07: End-to-end OnExpire -> OnTimer with pause_count=-1 reschedules 1.0s; world+0x3e0==0 returns 0
    m2.wf(dur_buf, 1.5)
    m2.call(0x6F892360, args=(dur_buf,), ecx=th2)
    nd_p = g2_ins[-1][6]
    g2_runs.clear()
    before_ins = len(g2_ins)
    m2.w32(ai_p2 + 0x1D8, 0xFFFFFFFF)  # pause_count = -1
    m2.call(0x6F043B70, args=(nd_p,), ecx=th2 + 0x44)
    resched_1s = (len(g2_ins) == before_ins + 1 and g2_ins[-1][3] == f2u(1.0) and g2_runs == [])
    m2.w32(world2 + 0x3E0, 0)
    ev_tmp = m2.alloc(0x20)
    m2.w32(ev_tmp + 8, 0xD01BF)
    ret_stopped, _ = m2.call(0x6F8924A0, args=(ev_tmp,), ecx=th2)
    vec("T07", resched_1s and ret_stopped == 0,
        f"端到端 OnExpire→OnTimer：pause=-1 重排 1.0s（0 Run）；world+0x3e0==0 OnTimer 返 0")

    # =========================================================================
    # GROUP G3: 0x6f8a1ac0 -> 0x6f8953d0 deferred order list (Q01–Q03)
    # =========================================================================
    p("\n## Group G3: 0x6f8a1ac0 → 0x6f8953d0 延迟单位指令队列（与 CAiThread 无关）")
    m3 = new_machine(map_zero=True)
    ai_p3 = m3.alloc(0x400)
    g3_state = {"can": 1, "build": [], "issue": [], "post": [], "th_hit": 0}
    m3.add_func_hook(0x6F8924A0, lambda mm, ab: (g3_state.__setitem__("th_hit", g3_state["th_hit"] + 1) or 1, 0))
    m3.add_func_hook(0x6F6526A0, lambda mm, ab: (3, g3_state["can"]))
    m3.add_func_hook(0x6F03B720, lambda mm, ab: (mm.wf(mm.r32(ab), 1.0, 2.0, 3.0) or 1, mm.r32(ab)))
    m3.add_func_hook(0x6F67E640, lambda mm, ab: (
        g3_state["build"].append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab, 6))) or 6, 0x9999))
    m3.add_func_hook(0x6F662BF0, lambda mm, ab: (
        g3_state["issue"].append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab, 3))) or 3, 0))
    m3.add_func_hook(0x6F675D20, lambda mm, ab: (g3_state["post"].append(mm.mu.reg_read(xr.UC_X86_REG_ECX)) or 0, 0))
    m3.add_func_hook(0x6F037350, lambda mm, ab: (0, 0))

    # Q01: empty list
    m3.w32(ai_p3 + 0x2DC, 0)
    m3.call(0x6F8A1AC0, ecx=ai_p3)
    vec("Q01", g3_state["build"] == [] and g3_state["issue"] == [] and g3_state["th_hit"] == 0,
        "空队列 [+0x2dc]==0：零单位下单、零 CAiThread::OnTimer 触碰")

    # Prepare synthetic unit/target/src with vtables (vt+0xec returns slot 2, vt+0xb8 returns target)
    stub_pg = m3.alloc(0x200)
    m3.w(stub_pg, b"\x90\x90\x90\xc3" * 4)
    vt_u = m3.alloc(0x120)
    m3.w32(vt_u + 0xEC, stub_pg)
    m3.w32(vt_u + 0xB8, stub_pg + 4)
    m3.add_func_hook(stub_pg, lambda mm, ab: (0, 2))
    m3.add_func_hook(stub_pg + 4, lambda mm, ab: (0, mm.mu.reg_read(xr.UC_X86_REG_ECX)))

    u_src = m3.alloc(0x40); m3.w32(u_src, vt_u); m3.w32(u_src + 4, 5)
    u_tgt = m3.alloc(0x40); m3.w32(u_tgt, vt_u); m3.w32(u_tgt + 4, 5)
    u_ab  = m3.alloc(0x40); m3.w32(u_ab,  vt_u); m3.w32(u_ab  + 4, 5)
    node3 = m3.alloc(0x40)

    # Q02: can==1 -> clears node, builds order 0xd0003, issues to u_src
    m3.w32(node3 + 0x04, 0); m3.w32(node3 + 0x08, u_src); m3.w32(node3 + 0x0C, 0xD0003)
    m3.w32(node3 + 0x10, u_tgt); m3.w32(node3 + 0x18, u_ab)
    m3.w32(ai_p3 + 0x2DC, node3)
    g3_state["can"] = 1; g3_state["build"].clear(); g3_state["issue"].clear()
    m3.call(0x6F8A1AC0, ecx=ai_p3)
    vec("Q02", s32(m3.r32(node3 + 0x0C)) == -1 and m3.r32(node3 + 8) == 0
        and len(g3_state["build"]) == 1 and g3_state["build"][0][0] == 0xD0003
        and g3_state["issue"] == [(u_src, [0x9999, 1, 1])] and g3_state["th_hit"] == 0,
        f"非空队列(can=1)：清空节点、下发单位单 order=0xd0003 给 u_src，零 CAiThread 触碰")

    # Q03: can==0 -> clears node, skips order
    m3.w32(node3 + 0x08, u_src); m3.w32(node3 + 0x0C, 0xD0003)
    m3.w32(node3 + 0x10, u_tgt); m3.w32(node3 + 0x18, u_ab)
    g3_state["can"] = 0; g3_state["build"].clear(); g3_state["issue"].clear()
    m3.call(0x6F8A1AC0, ecx=ai_p3)
    vec("Q03", s32(m3.r32(node3 + 0x0C)) == -1 and g3_state["build"] == []
        and g3_state["issue"] == [] and g3_state["th_hit"] == 0,
        "非空队列(can=0)：清空节点、跳过下单，零 CAiThread 触碰")

    # =========================================================================
    # GROUP G5: StartThread@0x6f89dc10 + CAiThread::Init@0x6f891030 + nesting (S01–S04)
    # =========================================================================
    p("\n## Group G5: StartThread@0x6f89dc10（满 6 槽/空槽）与 Init@0x6f891030 同步首跑/重入")
    m5 = new_machine(map_zero=True)
    ptr_map5 = {}
    meta_map5 = {}
    m5.add_func_hook(0x6F044150, lambda mm, ab: (0, ptr_map5.get(tuple(mm.r32(mm.mu.reg_read(xr.UC_X86_REG_ECX), 2)), 0)))
    m5.add_func_hook(0x6F037350, lambda mm, ab: (0, meta_map5.get(
        (mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX)), 0)))

    ai_p5 = m5.alloc(0x400)
    m5.w32(ai_p5 + 0x24C, 0x8000)  # root VM id
    # Live meta for ai_p5
    meta_p5 = m5.alloc(0x40)
    m5.w32(meta_p5 + 0x0C, 0x2B61676C); m5.w32(meta_p5 + 0x14, 0x551); m5.w32(meta_p5 + 0x18, 0x552)
    m5.w32(ai_p5 + 0x0C, 0x551); m5.w32(ai_p5 + 0x10, 0x552)
    meta_map5[(0x551, 0x552)] = meta_p5

    # Factory scaffolding for StartThread@0x6f89dc10
    g5_log = {"allocs": 0, "forks": [], "inits": []}
    new_th5 = m5.alloc(0x80)
    vt_th5 = m5.alloc(0x40)
    stub5 = m5.alloc(0x40); m5.w(stub5, b"\x90\x90\x90\xc3")
    m5.w32(vt_th5 + 0x1C, stub5)
    m5.add_func_hook(stub5, lambda mm, ab: (0, 0x41497472))
    m5.w32(new_th5, vt_th5); m5.w32(new_th5 + 4, 2)
    m5.w32(new_th5 + 0x0C, 0x661); m5.w32(new_th5 + 0x10, 0x662)
    meta_th5 = m5.alloc(0x40)
    m5.w32(meta_th5 + 0x0C, 0x2B61676C); m5.w32(meta_th5 + 0x14, 0x661); m5.w32(meta_th5 + 0x18, 0x662)
    meta_map5[(0x661, 0x662)] = meta_th5

    # Fake type hash table at [0x6fbb82bc]
    tmgr5 = m5.alloc(0x80)
    m5.w32(tmgr5 + 0x30, 0xFFFFFFFF)  # mask==-1 -> falls to edx=0; hook 0x6f88feb0/0x6f17a710/0x6f038b20/0x6f1012b0
    m5.w32(G_TIMER_MGR, tmgr5)
    # Wait: if mask==-1 edx=0 -> `push [edx+0x70]` reads addr 0x70 (mapped zero page = 0), safe!
    gen_box = m5.alloc(0x80); m5.w32(gen_box + 0x54, new_th5)
    m5.add_func_hook(0x6F88FEB0, lambda mm, ab: (0, 0x41497472))
    m5.add_func_hook(0x6F17A710, lambda mm, ab: (0, 1))
    m5.add_func_hook(0x6F038B20, lambda mm, ab: (1, mm.mu.reg_read(xr.UC_X86_REG_ECX)))
    m5.add_func_hook(0x6F1012B0, lambda mm, ab: (g5_log.__setitem__("allocs", g5_log["allocs"] + 1) or 1, gen_box))
    m5.add_func_hook(0x6F02FBF0, lambda mm, ab: (0, 1))
    m5.add_func_hook(0x6F7E2F40, lambda mm, ab: (g5_log["forks"].append(mm.mu.reg_read(xr.UC_X86_REG_ECX)) or 0, 0x8001))
    m5.add_func_hook(0x6F891030, lambda mm, ab: (
        g5_log["inits"].append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab, 4))) or 4, 0))

    # S01: all 6 slots occupied -> 7th StartThread does nothing
    for i in range(6):
        m5.w32(ai_p5 + 0x254 + i * 0x0C, 0xA00 + i, 0xB00 + i)
        ptr_map5[(0xA00 + i, 0xB00 + i)] = 0x10000 + i
    m5.call(0x6F89DC10, args=(0x99,), ecx=ai_p5)
    slots_intact = all(m5.r32(ai_p5 + 0x254 + i * 0x0C, 2) == [0xA00 + i, 0xB00 + i] for i in range(6))
    vec("S01", g5_log["allocs"] == 0 and g5_log["forks"] == [] and g5_log["inits"] == [] and slots_intact,
        "满 6 槽第 7 次 StartThread：0 分配、0 VM 派生、0 Init/Run、6 槽原封不动")

    # S02: clear slot 3 -> binds slot 3, forks parent VM 0x8000, calls Init(slot=3, ai_p5, 0x8001, 0x777)
    m5.w32(ai_p5 + 0x254 + 3 * 0x0C, 0xFFFFFFFF, 0xFFFFFFFF)
    m5.call(0x6F89DC10, args=(0x777,), ecx=ai_p5)
    vec("S02", g5_log["allocs"] == 1 and g5_log["forks"] == [0x8000]
        and m5.r32(ai_p5 + 0x254 + 3 * 0x0C, 2) == [0x661, 0x662]
        and g5_log["inits"] == [(new_th5, [3, ai_p5, 0x8001, 0x777])],
        f"空槽 3 StartThread(0x777)：写槽 3=(0x661,0x662)、派生 0x8000→0x8001、调 Init(3,ai_p,0x8001,0x777)")

    # S03 & S04 on a fresh machine running REAL CAiThread::Init@0x6f891030 and REAL CAiThread::Run@0x6f890960!
    m5b = new_machine(map_zero=True)
    ptr_map5b, meta_map5b = {}, {}
    m5b.add_func_hook(0x6F044150, lambda mm, ab: (0, ptr_map5b.get(tuple(mm.r32(mm.mu.reg_read(xr.UC_X86_REG_ECX), 2)), 0)))
    m5b.add_func_hook(0x6F037350, lambda mm, ab: (0, meta_map5b.get(
        (mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX)), 0)))
    world5b = m5b.alloc(0x100); m5b.w32(G_WORLD, world5b)
    ai_p5b = m5b.alloc(0x400)
    m_p5b = m5b.alloc(0x40); m5b.w32(m_p5b + 0x0C, 0x2B61676C); m5b.w32(m_p5b + 0x14, 0x711); m5b.w32(m_p5b + 0x18, 0x712)
    m5b.w32(ai_p5b + 0x0C, 0x711); m5b.w32(ai_p5b + 0x10, 0x712)
    meta_map5b[(0x711, 0x712)] = m_p5b
    ptr_map5b[(0x711, 0x712)] = ai_p5b

    th_a = m5b.alloc(0x80); m5b.w32(th_a + 0x24, VT_FLOAT_STAT); m5b.wf(th_a + 0x28, 9.5)
    th_b = m5b.alloc(0x80); m5b.w32(th_b + 0x24, VT_FLOAT_STAT)
    m5b.w32(th_b + 0x2C, 0x711, 0x712); m5b.w32(th_b + 0x38, 0x9002); m5b.w32(th_b + 0x3C, 0x77); m5b.w32(th_b + 0x40, 1)

    cb_log5b = {"w_cb": [], "nest": []}
    m5b.add_func_hook(0x6F1C96B0, lambda mm, ab: (cb_log5b["w_cb"].append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab))) or 1, 0))
    m5b.add_func_hook(0x6F892360, lambda mm, ab: (1, 0))

    def h_nest_2f60(mm, ab):
        cb_log5b["nest"].append(("enter_0", mm.r32(G_CUR_AI_THREAD), mm.r32(ai_p5b + 0x29C)))
        nested_call(mm, 0x6F890960, ecx=th_b)
        cb_log5b["nest"].append(("after_1", mm.r32(G_CUR_AI_THREAD), mm.r32(ai_p5b + 0x29C)))
        return 4, 1

    def h_nest_2fa0(mm, ab):
        cb_log5b["nest"].append(("inside_1", mm.r32(G_CUR_AI_THREAD), mm.r32(ai_p5b + 0x29C)))
        return 5, 1

    m5b.add_func_hook(0x6F7E2F60, h_nest_2f60)
    m5b.add_func_hook(0x6F7E2FA0, h_nest_2fa0)

    # S03 + S04: call REAL CAiThread::Init(slot=0, ai_p5b, vm=0x9001, code=0) -> synchronously calls REAL Run(th_a) -> nests REAL Run(th_b)!
    m5b.w32(G_CUR_AI_THREAD, 0xCAFEBABE)
    m5b.w32(ai_p5b + 0x29C, 4)
    m5b.call(0x6F891030, args=(0, ai_p5b, 0x9001, 0), ecx=th_a)
    vec("S03", m5b.r32(th_a + 0x40) == 0 and m5b.r32(th_a + 0x2C, 2) == [0x711, 0x712]
        and m5b.r32(th_a + 0x38) == 0x9001 and m5b.r32(th_a + 0x3C) == 0
        and m5b.rf(th_a + 0x28) == 0.0 and cb_log5b["w_cb"] == [(world5b, 0x9001)]
        and len(cb_log5b["nest"]) == 3,
        f"CAiThread::Init 写字段、清 +0x28=0.0f、装回调 0x6f1c96b0 并同步直跑 Run")
    vec("S04", cb_log5b["nest"] == [("enter_0", th_a, 0), ("inside_1", th_b, 1), ("after_1", th_a, 0)]
        and m5b.r32(G_CUR_AI_THREAD) == 0xCAFEBABE and m5b.r32(ai_p5b + 0x29C) == 4,
        "Run 嵌套重入（槽 0→槽 1→槽 0→外层）：[0x6fbf1854] 与 [+0x29c] 严格栈式切/复原")

    # =========================================================================
    # GROUP G6: FUN_6f7e2fa0 -> FUN_6f7f2b40 (F01–F05)
    # =========================================================================
    p("\n## Group G6: FUN_6f7e2fa0 → FUN_6f7f2b40 五参、续跑条件与退栈清理")
    m6 = new_machine(map_zero=True)
    inst6 = m6.alloc(0x2900)
    # PC stack at inst6 + 0x24: {cap=16, count=0, buf=pc_stk, grow=8}
    pc_stk = m6.alloc(0x80)
    m6.w32(inst6 + 0x24, 16, 0, pc_stk, 8)
    # Code object ptr at inst6 + 0x2858 -> [base_ptr]
    code_obj6 = m6.alloc(0x10); m6.w32(code_obj6, 0x06000000)
    m6.w32(inst6 + 0x2858, code_obj6)
    # Code handle table at inst6 + 0x2888 -> [+8] = array of entry_pc
    ht6 = m6.alloc(0x20); arr6 = m6.alloc(0x40)
    m6.w32(ht6 + 8, arr6); m6.w32(arr6 + 5 * 4, 0x06000100)  # code handle 5 -> entry_pc 0x06000100
    m6.w32(inst6 + 0x2888, ht6)
    # Frame intrusive TSExplicitList sentinel at inst6 + 0x2860: {off=0, head=~(&head), tail=~(&head)}
    sent6 = (~(inst6 + 0x2864)) & 0xFFFFFFFF
    m6.w32(inst6 + 0x2860, 0, sent6, sent6)
    # Provide pre-allocated JassFrames on global free list [0x6fbef99c]
    frames6 = [m6.alloc(0x120) for _ in range(12)]
    for i in range(len(frames6) - 1):
        m6.w32(frames6[i], frames6[i + 1])
    m6.w32(0x6FBEF99C, frames6[0])
    m6.w32(0x6FBEF9A0, 0)

    g6 = {"interp_ret": 1, "interp_calls": [], "args_pushed": [], "freed": 0, "new_pc": None}
    m6.add_func_hook(0x6F7E0400, lambda mm, ab: (0, inst6))
    # Hook 0x6f7ecf50 (frame alloc for caller frame)
    f_idx6 = [6]
    def h_falloc6(mm, ab):
        fr = frames6[f_idx6[0]] + 4
        f_idx6[0] += 1
        mm.w32(fr, 0, 0)
        return 1, fr
    m6.add_func_hook(0x6F7ECF50, h_falloc6)
    m6.add_func_hook(0x6F7EC660, lambda mm, ab: (
        g6["args_pushed"].append((mm.r32(ab), mm.r32(ab + 4))) or 3, 0))
    m6.add_func_hook(0x6F7F30C0, lambda mm, ab: (1, 0))
    m6.add_func_hook(0x6F7F3020, lambda mm, ab: (2, 0))
    m6.add_func_hook(0x6F7EC780, lambda mm, ab: (g6.__setitem__("freed", g6["freed"] + 1) or 1, 0))

    def h_interp6(mm, ab):
        pc, out_p, oplim, p4 = mm.r32(ab, 4)
        top_fr = mm.r32(inst6 + 0x2868)
        has_ret = mm.r32(top_fr + 0xB8) if s32(top_fr) > 0 else -1
        g6["interp_calls"].append((pc, out_p, oplim, p4, has_ret))
        if g6["new_pc"] is not None:
            mm.w32(inst6 + 0x20, g6["new_pc"])
        return 4, g6["interp_ret"]
    m6.add_func_hook(0x6F7F1A20, h_interp6)

    # F01: fresh call (pc==0, p5==0) returning 1 -> pushes 2 frames (top +0xb8==1), restores pc=0, frees both
    m6.w32(inst6 + 0x20, 0)
    g6["interp_ret"] = 1; g6["new_pc"] = 0x06000120; g6["interp_calls"].clear(); g6["freed"] = 0
    rc, _ = m6.call(0x6F7E2FA0, args=(0, 0x12340, 300000, 0, 0), ecx=1, edx=5)
    vec("F01", rc == 1 and g6["interp_calls"] == [(0x06000100, 0x12340, 300000, 0, 1)]
        and m6.r32(inst6 + 0x20) == 0 and g6["freed"] == 2,
        f"首跑(pc=0,p5=0,rc=1)：压双帧(+0xb8=1)、进 entry_pc=0x06000100、返后复原 pc=0 并弹双帧")

    # F02: fresh call returning 3 (Sleep) -> preserves [inst+0x20]=suspended_pc & does NOT free frames!
    m6.w32(inst6 + 0x20, 0); m6.w32(inst6 + 0x2864, sent6, sent6)
    g6["interp_ret"] = 3; g6["new_pc"] = 0x06000140; g6["interp_calls"].clear(); g6["freed"] = 0
    rc, _ = m6.call(0x6F7E2FA0, args=(0, 0, 300000, 0, 0), ecx=1, edx=5)
    vec("F02", rc == 3 and m6.r32(inst6 + 0x20) == 0x06000140 and g6["freed"] == 0,
        f"挂起(rc=3)：保留 [inst+0x20]=0x{m6.r32(inst6+0x20):x} 且零弹帧")

    # F03: resume call ([inst+0x20]=0x06000140, p5=0) -> skips frame push, resumes at 0x06000140 with p3=222222
    g6["interp_ret"] = 2; g6["new_pc"] = 0x06000160; g6["interp_calls"].clear(); g6["freed"] = 0
    rc, _ = m6.call(0x6F7E2FA0, args=(0, 0, 222222, 0, 0), ecx=1, edx=5)
    vec("F03", rc == 2 and g6["interp_calls"][0][:3] == (0x06000140, 0, 222222)
        and m6.r32(inst6 + 0x20) == 0x06000160 and g6["freed"] == 0,
        f"续跑(pc!=0,p5=0,rc=2)：直接续跑 0x06000140、预算=p3(222222)，留 pc=0x06000160 且零弹帧")

    # F04: force_fresh (p5=1) with pc!=0 -> ignores saved pc, starts at entry_pc, restores saved pc on rc=1
    m6.w32(0x6FBEF99C, frames6[2])
    f_idx6[0] = 8
    g6["interp_ret"] = 1; g6["new_pc"] = 0x06000108; g6["interp_calls"].clear(); g6["freed"] = 0
    rc, _ = m6.call(0x6F7E2FA0, args=(0, 0x12340, 300000, 0, 1), ecx=1, edx=5)
    vec("F04", rc == 1 and g6["interp_calls"][0][0] == 0x06000100
        and m6.r32(inst6 + 0x20) == 0x06000160 and g6["freed"] == 2,
        f"强重入(pc=0x06000160,p5=1,rc=1)：忽略保存 pc 从 entry_pc 起跑，返后恢复保存 pc=0x06000160")

    # F05: p1 arg array [{type=4,val=42},{type=4,val=99},{type=0}]
    arg_arr = m6.alloc(0x40)
    m6.w32(arg_arr + 0x00, 4, 0, 42, 0)
    m6.w32(arg_arr + 0x10, 4, 0, 99, 0)
    m6.w32(arg_arr + 0x20, 0, 0, 0, 0)
    m6.w32(inst6 + 0x20, 0); m6.w32(inst6 + 0x2864, sent6, sent6)
    m6.w32(0x6FBEF99C, frames6[0]); f_idx6[0] = 6
    g6["interp_ret"] = 1; g6["args_pushed"].clear()
    rc, _ = m6.call(0x6F7E2FA0, args=(arg_arr, 0, 300000, 0, 0), ecx=1, edx=5)
    vec("F05", rc == 1 and g6["args_pushed"] == [(4, 42), (4, 99)],
        f"p1 实参数组：逐项推栈 {g6['args_pushed']}（遇 type==0 止）")

    # =========================================================================
    # GROUP G7: Sleep -> 0x6f8a1400 -> 0x6f7e3b90 + Interpreter 0x15/0x27 + FUN_6f7f1970 (P01–P06)
    # =========================================================================
    p("\n## Group G7: Sleep 写入序、解释器 0x6f7f1a20（0x15/op_limit/RETURN）与续跑体 FUN_6f7f1970")
    m7 = new_machine(map_zero=True)
    ptr_map7 = {}
    m7.add_func_hook(0x6F044150, lambda mm, ab: (0, ptr_map7.get(tuple(mm.r32(mm.mu.reg_read(xr.UC_X86_REG_ECX), 2)), 0)))

    # TLS slot 5 VM stack: {+0x0c: arr_ptr, +0x14: depth}
    tls5 = m7.alloc(0x40)
    tls_arr = m7.alloc(0x40)
    m7.w32(tls5 + 0x0C, tls_arr)
    m7.w32(tls5 + 0x14, 0)
    m7.add_func_hook(0x6F04EFB0, lambda mm, ab: (0, tls5))

    def h_tls_push(mm, ab):
        v = mm.r32(ab)
        d = mm.r32(tls5 + 0x14)
        mm.w32(tls_arr + d * 4, v)
        mm.w32(tls5 + 0x14, d + 1)
        return 1, 0
    m7.add_func_hook(0x6F7E58B0, h_tls_push)

    inst7 = m7.alloc(0x2900)
    ai_p7 = m7.alloc(0x400)
    th7 = m7.alloc(0x80)
    m7.w32(th7 + 0x24, VT_FLOAT_STAT)
    m7.wf(th7 + 0x28, 0.0)
    m7.w32(th7 + 0x2C, 0x701, 0x702)
    ptr_map7[(0x701, 0x702)] = ai_p7
    m7.w32(ai_p7 + 0x29C, 2)  # cur_thread_idx = 2
    m7.w32(ai_p7 + 0x254 + 2 * 0x0C, 0x703, 0x704)
    ptr_map7[(0x703, 0x704)] = th7
    m7.w32(G_CUR_AI_THREAD, th7)

    # P01: write order in Sleep@0x6f894ff0 -> 0x6f8a1400 -> 0x6f7e3b90 -> FloatStat::Set
    order7 = []
    def site_3b90(mm):
        order7.append(("before_3b90", mm.r32(inst7 + 0x34), mm.rf(th7 + 0x28)))
    def site_fset(mm):
        order7.append(("at_FloatStat_Set", mm.r32(inst7 + 0x34), mm.rf(inst7 + 0x40), mm.rf(th7 + 0x28)))
    m7.add_site_hook(0x6F7E3B90, site_3b90)
    m7.add_site_hook(0x6F2298F0, site_fset)

    m7.w32(tls_arr, inst7); m7.w32(tls5 + 0x14, 1)
    m7.wf(inst7 + 0x40, 99.0)
    dur7 = m7.alloc(0x10); m7.wf(dur7, 3.5)
    m7.call(0x6F894FF0, args=(dur7,))
    vec("P01", order7 == [("before_3b90", 0, 0.0), ("at_FloatStat_Set", 1, 0.0, 0.0)]
        and m7.r32(inst7 + 0x34) == 1 and m7.r32(inst7 + 0x38) == 0
        and m7.rf(inst7 + 0x40) == 0.0 and m7.rf(th7 + 0x28) == 3.5,
        f"Sleep(3.5f) 严格写入序：先 0x6f7e3b90 写 inst(+0x34=1,+0x38=0,+0x40=0.0f)，后 FloatStat::Set 写 [th+0x28]=3.5f")

    # P02: Sleep with [0x6fbf1854]==0 -> safe no-op
    m7.w32(G_CUR_AI_THREAD, 0); m7.w32(inst7 + 0x34, 0); m7.wf(th7 + 0x28, 7.25)
    m7.call(0x6F894FF0, args=(dur7,))
    vec("P02", m7.r32(inst7 + 0x34) == 0 and m7.rf(th7 + 0x28) == 7.25,
        "Sleep 空上下文([0x6fbf1854]==0)：安全无副作用")
    m7.w32(G_CUR_AI_THREAD, th7)

    # Setup real bytecode stream for real FUN_6f7f1a20 & FUN_6f7f1970 (P03–P06)
    bc7 = m7.alloc(0x40)
    # insn 0 @ bc7+0x00: opcode 0x15 (native call), word1 = 1
    # insn 1 @ bc7+0x08: opcode 0x27 (RETURN), word1 = 0
    m7.w32(bc7 + 0x00, 0x15000000, 1)
    m7.w32(bc7 + 0x08, 0x27000000, 0)
    # insn stream for op_limit=1 test: insn 0 = opcode 0x00 (no-op fallthrough), insn 1 = 0x27 RETURN
    bc7_nop = m7.alloc(0x40)
    m7.w32(bc7_nop + 0x00, 0x00000000, 0)
    m7.w32(bc7_nop + 0x08, 0x27000000, 0)

    fr7 = m7.alloc(0x120)
    m7.w32(fr7 + 4 + 0xB8, 0)  # regular frame (like main)
    m7.w32(inst7 + 0x2868, fr7 + 4)

    g7_mode = {"kind": "sleep"}
    m7.add_func_hook(0x6F7E04A0, lambda mm, ab: (1, mm.r32(ab)))
    m7.add_func_hook(0x6F7EF740, lambda mm, ab: (1, 0))
    m7.add_func_hook(0x6F7EC660, lambda mm, ab: (3, 0))
    m7.add_func_hook(0x6F7EC780, lambda mm, ab: (1, 0))
    def h_unlink7(mm, ab):
        mm.w32(inst7 + 0x2868, 0)
        return 0, 0
    m7.add_func_hook(0x6F7EC4B0, h_unlink7)

    dur7_slp = m7.alloc(0x10); m7.wf(dur7_slp, 1.75)
    def h_native7(mm, ab):
        if g7_mode["kind"] == "sleep":
            nested_call(mm, 0x6F894FF0, args=(dur7_slp,))
        elif g7_mode["kind"] == "sync":
            mm.w32(inst7 + 0x3C, 1)
        return 1, 0
    m7.add_func_hook(0x6F7EF590, h_native7)

    # P03: real FUN_6f7f1a20 executes [0x15 Sleep(1.75f), 0x27 RETURN] -> returns 3, pc==bc7+8, [th+0x28]==1.75f
    m7.w32(tls5 + 0x14, 0)
    g7_mode["kind"] = "sleep"
    rc3, _ = m7.call(0x6F7F1A20, args=(bc7, 0, 300000, 0), ecx=inst7)
    vec("P03", rc3 == 3 and m7.r32(inst7 + 0x20) == bc7 + 8
        and m7.r32(inst7 + 0x34) == 1 and m7.rf(th7 + 0x28) == 1.75
        and m7.r32(tls5 + 0x14) == 0,
        f"真实解释器 0x15 调 Sleep(1.75f)：返 3、pc 留下一条 0x{bc7+8:x}、+0x34=1、[th+0x28]=1.75f、TLS5 深度复 0")

    # P06: real FUN_6f7f1970 resumes from [inst7+0x20] == bc7+8 (0x27 RETURN) -> resets +0x34=0, op_limit=300000, returns 1!
    m7.w32(inst7 + 0x44, 123)
    rc_res, _ = m7.call(0x6F7F1970, ecx=inst7)
    vec("P06", rc_res == 1 and m7.r32(inst7 + 0x34) == 0 and m7.r32(inst7 + 0x44) == 300000
        and m7.r32(tls5 + 0x14) == 0,
        f"真实续跑体 FUN_6f7f1970 从 pc=0x{bc7+8:x} 续跑：清 +0x34=0、硬编码预算=300000、执行 RETURN 返 1")

    # P04: 0x15 arm with [inst+0x3c]=1 -> returns 4, pc==bc7+8
    m7.w32(inst7 + 0x2868, fr7 + 4)
    g7_mode["kind"] = "sync"
    rc4, _ = m7.call(0x6F7F1A20, args=(bc7, 0, 300000, 0), ecx=inst7)
    vec("P04", rc4 == 4 and m7.r32(inst7 + 0x20) == bc7 + 8 and m7.r32(tls5 + 0x14) == 0,
        f"真实解释器 0x15 置 +0x3c=1：返 4、pc 留下一条 0x{bc7+8:x}")

    # P05: op_limit=1 on [0x00 NOP, 0x27 RETURN] -> returns 2, pc==bc7_nop+8
    m7.w32(inst7 + 0x2868, fr7 + 4)
    rc2, _ = m7.call(0x6F7F1A20, args=(bc7_nop, 0, 1, 0), ecx=inst7)
    vec("P05", rc2 == 2 and m7.r32(inst7 + 0x20) == bc7_nop + 8 and m7.r32(tls5 + 0x14) == 0,
        f"真实解释器 op_limit=1 耗尽：返 2、pc 留下一条 0x{bc7_nop+8:x}")

    # =========================================================================
    # GROUP G8: FUN_6f7e2f60 + FUN_6f7f2940 (R01–R05)
    # =========================================================================
    p("\n## Group G8: FUN_6f7e2f60 第 2 参=run_init 与有 pc 时续跑优先实测")
    m8 = new_machine(map_zero=True)
    inst8 = m8.alloc(0x2900)
    sent8 = (~(inst8 + 0x2864)) & 0xFFFFFFFF
    m8.w32(inst8 + 0x2860, 0, sent8, sent8)
    init_hdr = m8.alloc(0x20)
    init_n1 = m8.alloc(0x20); init_n2 = m8.alloc(0x20)
    m8.w32(init_hdr + 8, init_n1)
    m8.w32(init_n1 + 4, init_n2); m8.w32(init_n1 + 8, 0x08001000)
    m8.w32(init_n2 + 4, 0);       m8.w32(init_n2 + 8, 0x08002000)
    m8.w32(inst8 + 0x2880, init_hdr)
    m8.w32(inst8 + 0x2884, 0x9999)
    fn_main_node = m8.alloc(0x30); m8.w32(fn_main_node + 0x18, 0x08003000)

    frames8 = [m8.alloc(0x120) for _ in range(16)]
    for i in range(len(frames8) - 1):
        m8.w32(frames8[i], frames8[i + 1])
    m8.w32(0x6FBEF99C, frames8[0])
    f_idx8 = [8]

    g8 = {"lookup": fn_main_node, "calls": []}
    m8.add_func_hook(0x6F7E0400, lambda mm, ab: (0, inst8))
    m8.add_func_hook(0x6F7EFBB0, lambda mm, ab: (1, g8["lookup"]))
    def h_falloc8(mm, ab):
        fr = frames8[f_idx8[0]] + 4
        f_idx8[0] += 1
        mm.w32(fr, 0, 0)
        return 1, fr
    m8.add_func_hook(0x6F7ECF50, h_falloc8)
    m8.add_func_hook(0x6F7F1A20, lambda mm, ab: (g8["calls"].append(tuple(mm.r32(ab, 4))) or 4, 1))

    # R01: pc==0, run_init=1, resume=1, op_limit=300000 -> runs 2 <init>s (300000 each) then main
    m8.w32(inst8 + 0x20, 0); g8["calls"].clear()
    rc, _ = m8.call(0x6F7E2F60, args=(0, 1, 1, 300000), ecx=1, edx=G_MAIN_STR)
    vec("R01", rc == 1 and g8["calls"] == [
        (0x08001000, 0, 300000, 0), (0x08002000, 0, 300000, 0), (0x08003000, 0, 300000, 0)],
        "FUN_6f7e2f60(0,run_init=1,resume=1,300000) pc=0：先跑两枚 <init>(各 300000) 再跑 main")

    # R02: run_init=0 -> skips <init>
    m8.w32(inst8 + 0x20, 0); g8["calls"].clear()
    rc, _ = m8.call(0x6F7E2F60, args=(0, 0, 1, 150000), ecx=1, edx=G_MAIN_STR)
    vec("R02", rc == 1 and g8["calls"] == [(0x08003000, 0, 150000, 0)],
        "FUN_6f7e2f60(0,run_init=0,resume=1,150000)：跳过 <init> 直跑 main")

    # R03: fn_name not found -> returns 5, 0 <init> calls
    g8["lookup"] = 0; g8["calls"].clear()
    rc, _ = m8.call(0x6F7E2F60, args=(0, 1, 1, 300000), ecx=1, edx=G_MAIN_STR)
    vec("R03", rc == 5 and g8["calls"] == [], "名查不中：返 5 且零 <init>/解释器调用")
    g8["lookup"] = fn_main_node

    # R04: pc!=0 && resume=1 -> takes FUN_6f7f1970 (skips <init>, hardcoded 300000 ignoring arg 12345!)
    m8.w32(inst8 + 0x20, 0x08005555); g8["calls"].clear()
    rc, _ = m8.call(0x6F7E2F60, args=(0, 1, 1, 12345), ecx=1, edx=G_MAIN_STR)
    vec("R04", rc == 1 and g8["calls"] == [(0x08005555, 0, 300000, 0)],
        "有 pc(0x08005555) 且 p3=1：续跑优先（走 FUN_6f7f1970 跳 <init>，预算硬编码 300000 而非 12345）")

    # R05: pc!=0 && resume=0 -> ignores saved pc, runs fresh with arg op_limit=12345
    g8["calls"].clear()
    rc, _ = m8.call(0x6F7E2F60, args=(0, 0, 0, 12345), ecx=1, edx=G_MAIN_STR)
    vec("R05", rc == 1 and g8["calls"] == [(0x08003000, 0, 12345, 0)],
        "有 pc 但 p3=0：忽略保存 pc，重走 FUN_6f7f2940（预算=12345）")

    # =========================================================================
    # GROUP G9: EvalHeroSkill@0x6f89db40 -> 0x6f892030 (H01–H04)
    # =========================================================================
    p("\n## Group G9: CAiPlayer::EvalHeroSkill@0x6f89db40 → CAiThread::EvalHeroSkill@0x6f892030")
    m9 = new_machine(map_zero=True)
    ptr_map9, meta_map9 = {}, {}
    m9.add_func_hook(0x6F044150, lambda mm, ab: (0, ptr_map9.get(tuple(mm.r32(mm.mu.reg_read(xr.UC_X86_REG_ECX), 2)), 0)))
    m9.add_func_hook(0x6F037350, lambda mm, ab: (0, meta_map9.get(
        (mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX)), 0)))

    ai_p9 = m9.alloc(0x400)
    th9 = m9.alloc(0x80)
    hero9 = m9.alloc(0x40)
    m_hero9 = m9.alloc(0x40)
    m9.w32(m_hero9 + 0x0C, 0x2B61676C); m9.w32(m_hero9 + 0x14, 0x911); m9.w32(m_hero9 + 0x18, 0x912)
    m9.w32(hero9 + 0x0C, 0x911); m9.w32(hero9 + 0x10, 0x912)
    meta_map9[(0x911, 0x912)] = m_hero9

    m9.w32(th9 + 0x2C, 0x901, 0x902); ptr_map9[(0x901, 0x902)] = ai_p9
    m9.w32(th9 + 0x38, 0xA001)  # threads[0] VM id

    g9 = {"trace": [], "skill_out": fcc("AHbz")}
    def h_fork9(mm, ab):
        g9["trace"].append(("fork", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(G_CUR_AI_THREAD), tuple(mm.r32(ai_p9 + 0x34, 2))))
        return 0, 0xA999
    def h_run9(mm, ab):
        out_p = mm.r32(ab + 4)
        g9["trace"].append(("run", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX),
                            mm.r32(ab + 8), mm.r32(G_CUR_AI_THREAD), tuple(mm.r32(ai_p9 + 0x34, 2))))
        if out_p:
            mm.w32(out_p, g9["skill_out"])
        return 5, 1
    def h_destroy9(mm, ab):
        g9["trace"].append(("destroy", mm.mu.reg_read(xr.UC_X86_REG_ECX), tuple(mm.r32(ai_p9 + 0x34, 2))))
        return 0, 0
    m9.add_func_hook(0x6F7E2F40, h_fork9)
    m9.add_func_hook(0x6F7E2FA0, h_run9)
    m9.add_func_hook(0x6F7E3900, h_destroy9)

    # H01: threads[0] empty -> returns 0
    m9.w32(ai_p9 + 0x254, 0xFFFFFFFF, 0xFFFFFFFF)
    m9.w32(ai_p9 + 0x40, 0x777)
    g9["trace"].clear()
    r_h1, _ = m9.call(0x6F89DB40, args=(hero9,), ecx=ai_p9)
    vec("H01", r_h1 == 0 and g9["trace"] == [], "threads[0] 空：EvalHeroSkill 返 0、零调用")

    # H02: threads[0] live, hero_levels_code==0 -> returns 0
    m9.w32(ai_p9 + 0x254, 0x903, 0x904); ptr_map9[(0x903, 0x904)] = th9
    m9.w32(ai_p9 + 0x40, 0)
    g9["trace"].clear()
    r_h2, _ = m9.call(0x6F89DB40, args=(hero9,), ecx=ai_p9)
    vec("H02", r_h2 == 0 and g9["trace"] == [], "hero_levels_code(+0x40)==0：EvalHeroSkill 返 0、零调用")

    # H03: full sequence returning 'AHbz'
    m9.w32(ai_p9 + 0x40, 0x777)
    m9.w32(G_CUR_AI_THREAD, 0x11223344)
    g9["trace"].clear(); g9["skill_out"] = fcc("AHbz")
    r_h3, _ = m9.call(0x6F89DB40, args=(hero9,), ecx=ai_p9)
    vec("H03", r_h3 == fcc("AHbz")
        and g9["trace"] == [
            ("fork", 0xA001, th9, (0x911, 0x912)),
            ("run", 0xA999, 0x777, 300000, th9, (0x911, 0x912)),
            ("destroy", 0xA999, (0x911, 0x912)),
        ]
        and m9.r32(ai_p9 + 0x34, 2) == [0xFFFFFFFF, 0xFFFFFFFF]
        and m9.r32(G_CUR_AI_THREAD) == 0x11223344,
        "完整序：切[0x6fbf1854]=threads[0]→置 cur_hero→建临时 VM 0xA999→跑 code(300000)→销 0xA999→清 cur_hero→复原→返 'AHbz'")

    # H04: second skill 'AHwe'
    g9["trace"].clear(); g9["skill_out"] = fcc("AHwe")
    r_h4, _ = m9.call(0x6F89DB40, args=(hero9,), ecx=ai_p9)
    vec("H04", r_h4 == fcc("AHwe") and m9.r32(ai_p9 + 0x34, 2) == [0xFFFFFFFF, 0xFFFFFFFF]
        and m9.r32(G_CUR_AI_THREAD) == 0x11223344,
        "二次回调返 'AHwe' 且 cur_hero 与 [0x6fbf1854] 严格复原")

    # =========================================================================
    # GROUP G10: Null context [0x6fbf1854]==0 with PAGE 0 UNMAPPED (N01–N35)
    # =========================================================================
    p("\n## Group G10: 空上下文 [0x6fbf1854]==0（零页未映射）全 27 空守卫＋8 无守卫实跑")
    m10 = new_machine(map_zero=False)  # Page 0 UNMAPPED -> any null deref traps cleanly!
    m10.w32(G_CUR_AI_THREAD, 0)
    dur10 = m10.alloc(0x10); m10.wf(dur10, 1.0)

    guarded_void_20 = [
        ("Sleep", 0x6F894FF0, (dur10,)),
        ("SetHeroLevels", 0x6F894660, (1,)),
        ("SetNewHeroes", 0x6F894880, (1,)),
        ("RemoveInjuries", 0x6F893880, ()),
        ("RemoveSiege", 0x6F893960, ()),
        ("SetCampaignAI", 0x6F894260, ()),
        ("SetMeleeAI", 0x6F894850, ()),
        ("SetTargetHeroes", 0x6F894B50, (1,)),
        ("SetHeroesFlee", 0x6F894710, (1,)),
        ("SetIgnoreInjured", 0x6F8947E0, (1,)),
        ("SetPeonsRepair", 0x6F8948E0, (1,)),
        ("SetRandomPaths", 0x6F8949B0, (1,)),
        ("SetDefendPlayer", 0x6F894360, (1,)),
        ("SetHeroesTakeItems", 0x6F8947A0, (1,)),
        ("SetUnitsFlee", 0x6F894C70, (1,)),
        ("SetGroupsFlee", 0x6F894510, (1,)),
        ("SetSlowChopping", 0x6F894A70, (1,)),
        ("SetSmartArtillery", 0x6F894AD0, (1,)),
        ("SetWatchMegaTargets", 0x6F894D10, (1,)),
        ("SetReplacementCount", 0x6F894A30, (5,)),
    ]
    for idx, (nm, va, a) in enumerate(guarded_void_20, 1):
        ok = True
        try:
            m10.call(va, args=a)
        except Exception:
            ok = False
        vec(f"N{idx:02d}", ok, f"{nm}@0x{va:08x} 空上下文安全 no-op（零崩溃）")

    guarded_zero_7 = [
        ("GetHeroId", 0x6F88FDD0, ()),
        ("GetHeroLevelAI", 0x6F88FE50, ()),
        ("GetMinesOwned", 0x6F890090, ()),
        ("GetGoldOwned", 0x6F88FDA0, ()),
        ("TownWithMine", 0x6F895760, ()),
        ("TownHasMine", 0x6F8956D0, (0,)),
        ("TownHasHall", 0x6F895690, (0,)),
    ]
    for idx, (nm, va, a) in enumerate(guarded_zero_7, 21):
        ret_v = -999
        try:
            ret_v, _ = m10.call(va, args=a)
        except Exception:
            ret_v = -998
        vec(f"N{idx:02d}", ret_v == 0, f"{nm}@0x{va:08x} 空上下文安全返 {ret_v}（注：TownWithMine 返 0 非 -1）")

    unguarded_8 = [
        ("GetAiPlayer", 0x6F88F280, ()),
        ("StartThread", 0x6F8950B0, (1,)),
        ("CommandsWaiting", 0x6F88E100, ()),
        ("MeleeDifficulty", 0x6F891E70, ()),
        ("SetCaptainChanges", 0x6F8942A0, (1,)),
        ("GroupTimedLife", 0x6F890A90, (1,)),
        ("WaitGetEnemyBase", 0x6F895BE0, ()),
        ("GetUpgradeGoldCost", 0x6F8908C0, (fcc("Rhme"),)),
    ]
    for idx, (nm, va, a) in enumerate(unguarded_8, 28):
        trapped = ""
        try:
            m10.call(va, args=a)
        except EmuError as ex:
            trapped = str(ex)
        vec(f"N{idx:02d}", "UC_ERR_READ_UNMAPPED" in trapped,
            f"{nm}@0x{va:08x} 空上下文无守卫直解引用空指针→陷阱（{trapped[:64]}）")

    p(f"\n# SUMMARY: PASS={passed} / FAIL={failed}")
    return buf.getvalue(), passed, failed


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true", help="Write summary only if FAIL==0")
    ap.add_argument("--check", action="store_true", help="Verify summary matches on-disk file byte-for-byte")
    args = ap.parse_args()

    out, passed, failed = run_probe()
    out_bytes = out.encode("utf-8")
    digest = hashlib.sha256(out_bytes).hexdigest()

    if args.write:
        if failed != 0:
            sys.stderr.write(f"[REFUSE --write] self-test failed: PASS={passed}, FAIL={failed}\n")
            sys.stdout.write(out)
            sys.exit(1)
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        with open(SUMMARY_OUT, "wb") as f:
            f.write(out_bytes)
        print(f"[WROTE] {SUMMARY_OUT} ({len(out_bytes)} B, PASS={passed}/FAIL={failed}, sha256={digest})")
    elif args.check:
        if failed != 0:
            sys.stderr.write(f"[FAIL --check] self-test failed: PASS={passed}, FAIL={failed}\n")
            sys.exit(1)
        disk = open(SUMMARY_OUT, "rb").read()
        disk_sha = hashlib.sha256(disk).hexdigest()
        if disk != out_bytes:
            sys.stderr.write(f"[MISMATCH --check] disk={disk_sha} fresh={digest}\n")
            sys.exit(2)
        print(f"[CHECK PASS] {SUMMARY_OUT} ({len(out_bytes)} B, PASS={passed}/FAIL={failed}, sha256={digest})")
    else:
        sys.stdout.write(out)
        if failed != 0:
            sys.exit(1)


if __name__ == "__main__":
    main()
