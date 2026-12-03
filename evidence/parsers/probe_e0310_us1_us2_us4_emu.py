#!/usr/bin/env python3
"""
E-0310 Supplement 3 (S3-EV) uc_emu32 True-Byte Emulation Probe (>= 45 vectors).
Executes real Game.dll x86-32 machine code bytes inside Unicorn (uc_emu32.py)
for all 4 deep unknowns:
  Q1 (U-S1): Out-of-range chase sub-orders (0xd0174/0xd016b), 0.2 rad / FLT_MAX turn,
             SpellCastRangeBuffer, bit 18 (0x40000) re-chase vs visibility/move termination.
  Q2 (U-S2): Channeling waves & interruption (CAbilityChannel 'ANcl', Blizzard 'AHbz',
             FlameStrike 'AHfs', Phase 3 channel duration, OnInterrupt -> OnEndCast).
  Q3 (U-S4): vt+0x394 CanCommitEffect vs vt+0x3c0/418/424/428 4-way dispatch,
             Spell Shield block, HolyBolt/DeathCoil 8-entry tables & EtherealHealBonus,
             AbilityDataLevel (stride 0x68) field getters.
  Q4 (U-S6 + OrderId2String): [abil+0xd0] CTimerWar3 vt+0x18 GetRemaining (real 0x6f0528b0),
             Abil_ResetCooldown 0.01f threshold, OnCooldownDone, TSHash_Hash4,
             OrderId2String lookup/null/empty/intern, OrderId -1->0.
"""
import hashlib
import math
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "evidence", "parsers"))

from uc_emu32 import Machine  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
OUT_PATH = os.path.join(ROOT, "evidence", "summaries", "e0310-us1-us2-us4-emu.txt")


def f32_u32(val):
    return struct.unpack("<I", struct.pack("<f", val))[0]


def u32_f32(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def new_machine():
    """Create a fresh uc_emu32 Machine with zero-page SEH, cookie preserve, and BSS CReal init."""
    m = Machine(GAME_DLL)
    # Map zero page for x86-32 SEH fs:[0]
    m.mu.mem_map(0x00000000, 0x1000)
    m.w32(0x00000000, 0xFFFFFFFF)
    # Preserve EAX in __security_check_cookie @ 0x6f771125
    m.add_func_hook(0x6F771125, lambda mach, ab: (0, mach.mu.reg_read(xr.UC_X86_REG_EAX)))
    # Initialize CRT BSS CReal globals via real 0x6f053b90 or exact IEEE754 bits
    m.wf(0x6FBB81D4, 0.0)
    m.wf(0x6FBB81D8, 1.0)
    m.wf(0x6FBB81DC, 2.0)
    m.wf(0x6FBB823C, 50.0)
    return m


def make_stub_vtable(m, n_slots=300, default_ret=0):
    """Allocate a synthetic vtable whose slots jump to a synthetic return stub unless overridden."""
    vt = m.alloc(n_slots * 4)
    stub = m.alloc(16)
    # mov eax, default_ret ; ret (for 0-arg __thiscall)
    m.w(stub, b"\xb8" + struct.pack("<I", default_ret & 0xFFFFFFFF) + b"\xc3")
    for i in range(n_slots):
        m.w32(vt + i * 4, stub)
    return vt


def add_vslot_hook(m, vt, off, fn):
    """Install a synthetic code stub in heap and hook it via add_func_hook at a vtable slot."""
    addr = m.alloc(16)
    m.w(addr, b"\xc3" * 16)
    m.w32(vt + off, addr)
    m.add_func_hook(addr, fn)
    return addr


# =====================================================================
# Q1 (U-S1): Out-of-Range Chase Sub-Orders & Cast Recovery (14 vectors)
# =====================================================================
def run_q1(rec):
    # --- V01-V02: AAsm_vt408_GetTgtRange @ 0x6f3fa850 (useBuffer=0 vs useBuffer=1) ---
    m = new_machine()
    ab = m.alloc(0x200)
    ad = m.alloc(0x80)
    lvl_arr = m.alloc(0x100)
    m.w32(ab + 0x50, 0)          # level = 0
    m.w32(ab + 0x54, ad)
    m.w32(ad + 0x2C, 1)
    m.w32(ad + 0x50, 3)          # 3 levels
    m.w32(ad + 0x54, lvl_arr)
    m.wf(lvl_arr + 0x1C, 600.0)  # Rng = 600.0
    # Hook Misc::SpellCastRangeBuffer reader 0x6f02a4b0(ecx=out, edx="Misc", stk0="SpellCastRangeBuffer", stk1=0)
    def hk_misc_f32(mach, argb):
        out_p = mach.mu.reg_read(xr.UC_X86_REG_ECX)
        mach.wf(out_p, 250.0)
        return 2, out_p
    m.add_func_hook(0x6F02A4B0, hk_misc_f32)
    out = m.alloc(8)
    m.call(0x6F3FA850, args=(out, 0x1234, 0), ecx=ab)
    r0 = m.rf(out)
    rec("Q1.V01_GetTgtRange_NoBuffer", abs(r0 - 600.0) < 1e-4, f"range={r0:.2f} (expected 600.0)")
    m.call(0x6F3FA850, args=(out, 0x1234, 1), ecx=ab)
    r1 = m.rf(out)
    rec("Q1.V02_GetTgtRange_WithSpellCastRangeBuffer", abs(r1 - 850.0) < 1e-4, f"range={r1:.2f} (600+250=850.0)")

    # --- V03-V08: AAsm_vt400_StartCastTargetPt @ 0x6f3ed060 ---
    # Test 6 scenarios: instant, unit out-of-range (0xd0174), unit in-range wrong-facing (0xd0174 FLT_MAX),
    # unit in-range facing (no 0xd0174), point out-of-range (0xd016b), point in-range wrong-facing (0xd016b FLT_MAX)
    def run_startcast_case(instant, is_unit, in_range, facing_ok):
        m = new_machine()
        log = []
        vt_ab = make_stub_vtable(m, 0x120)
        vt_u = make_stub_vtable(m, 0x80)
        ab = m.alloc(0x200)
        caster = m.alloc(0x300)
        target = m.alloc(0x300)
        m.w32(ab, vt_ab)
        m.w32(ab + 0x30, caster)
        m.w32(ab + 0x34, 0x41487462)  # 'AHtb'
        m.w32(ab + 0x50, 0)
        # CReal fields at +0xf4/+0xfc with Assign slot 0
        vt_r = make_stub_vtable(m, 4)
        def hk_creal_assign(mc, a):
            val_p = mc.r32(a)
            dst_obj = mc.mu.reg_read(xr.UC_X86_REG_ECX)
            mc.w32(dst_obj + 4, mc.r32(val_p))
            return 2, dst_obj
        add_vslot_hook(m, vt_r, 0, hk_creal_assign)
        m.w32(ab + 0xF4, vt_r)
        m.w32(ab + 0xFC, vt_r)
        px = m.alloc(8)
        py = m.alloc(8)
        m.wf(px, 1200.0)
        m.wf(py, 800.0)
        m.w32(caster, vt_u)
        m.w32(target, vt_u)
        m.w32(target + 0x04, 10)  # refcount
        m.w32(caster + 0x04, 10)

        # vtable hooks on ability
        add_vslot_hook(m, vt_ab, 0x314, lambda mc, a: (0, 0))  # isAutoCast=0
        add_vslot_hook(m, vt_ab, 0x348, lambda mc, a: (0, 0xD0066))  # orderId='thunderbolt'
        add_vslot_hook(m, vt_ab, 0x34C, lambda mc, a: (0, 0x2000004 if instant else 0x00000004))
        def hk_vt408(mc, a):
            out_p = mc.r32(a)
            mc.wf(out_p, 600.0)
            return 3, out_p
        def hk_vt410(mc, a):
            out_p = mc.r32(a)
            mc.wf(out_p, 700.0)
            return 4, out_p
        add_vslot_hook(m, vt_ab, 0x408, hk_vt408)
        add_vslot_hook(m, vt_ab, 0x410, hk_vt410)
        add_vslot_hook(m, vt_u, 0xEC, lambda mc, a: (0, 0))  # owner player 0

        # Global helpers
        m.add_func_hook(0x6F5EB7C0, lambda mc, a: (0, 0))  # normal cast (skip AI pre-check)
        m.add_func_hook(0x6F3D81F0, lambda mc, a: (log.append(("BeginOrder",)), (0, 0))[1])
        m.add_func_hook(0x6F3DE440, lambda mc, a: (log.append(("Phase1", mc.r32(a))), (1, 0))[1])
        m.add_func_hook(0x6F675070, lambda mc, a: (log.append(("QueueCtrl", mc.r32(a))), (1, 0))[1])
        m.add_func_hook(0x6F6747F0, lambda mc, a: (log.append(("PushNoArg", hex(mc.r32(a)))), (1, 0))[1])
        m.add_func_hook(0x6F674C50, lambda mc, a: (log.append(("PushOrd", hex(mc.r32(a)), hex(mc.r32(a + 4)))), (2, 0))[1])
        m.add_func_hook(0x6F674F80, lambda mc, a: (log.append(("PushWidget", hex(mc.r32(a)), mc.r32(a + 4), round(mc.rf(mc.r32(a + 8)), 2))), (4, 0))[1])
        m.add_func_hook(0x6F6749F0, lambda mc, a: (log.append(("PushPt", hex(mc.r32(a)), round(mc.rf(mc.r32(a + 4)), 1), round(mc.rf(mc.r32(a + 8)), 1), round(mc.rf(mc.r32(a + 12)), 2))), (5, 0))[1])
        m.add_func_hook(0x6F1D40A0, lambda mc, a: (mc.w32(mc.mu.reg_read(xr.UC_X86_REG_ECX), 0), (1, mc.mu.reg_read(xr.UC_X86_REG_ECX)))[1])
        m.add_func_hook(0x6F1B9690, lambda mc, a: (mc.w32(mc.mu.reg_read(xr.UC_X86_REG_ECX), target if is_unit else 0), (1, mc.mu.reg_read(xr.UC_X86_REG_ECX)))[1])
        m.add_func_hook(0x6F3FFAB0, lambda mc, a: (2, 1 if in_range else 0))
        m.add_func_hook(0x6F3FF960, lambda mc, a: (2, 1 if facing_ok else 0))
        m.add_func_hook(0x6F03E260, lambda mc, a: (4, 1 if in_range else 0))
        m.add_func_hook(0x6F3FF930, lambda mc, a: (3, 1 if facing_ok else 0))
        m.add_func_hook(0x6F470860, lambda mc, a: (log.append(("ThreatAlert",)), (2, 0))[1])
        m.add_func_hook(0x6F662B50, lambda mc, a: (1, 0))
        m.add_func_hook(0x6F206680, lambda mc, a: (1, 0))
        m.add_func_hook(0x6F88E290, lambda mc, a: (0, 0))

        # args: (target_ptr, static_target_struct, ptr_x, ptr_y)
        m.call(0x6F3ED060, args=(target if is_unit else 0, 0, px, py), ecx=ab)
        return log, m.r32(ab + 0x20)

    log, fl = run_startcast_case(instant=True, is_unit=True, in_range=False, facing_ok=False)
    rec("Q1.V03_StartCast_InstantBypassesChase",
        (fl & 0x100) != 0 and ("Phase1", 0) in log and not any(x[0] == "PushWidget" for x in log),
        f"flags=0x{fl:x} log={log}")

    log, fl = run_startcast_case(instant=False, is_unit=True, in_range=False, facing_ok=False)
    rec("Q1.V04_StartCast_UnitOutOfRange_Push0xd0174",
        any(x[0] == "PushWidget" and x[1] == "0xd0174" and abs(x[3] - 600.0) < 0.1 for x in log)
        and ("PushOrd", "0xd015f", "0xd0066") in log and ("PushOrd", "0xd0160", "0xd0066") in log,
        f"flags=0x{fl:x} widget_push={[x for x in log if x[0]=='PushWidget']}")

    log, fl = run_startcast_case(instant=False, is_unit=True, in_range=True, facing_ok=False)
    rec("Q1.V05_StartCast_UnitInRangeWrongFacing_PushFLTMAX",
        any(x[0] == "PushWidget" and x[1] == "0xd0174" and x[3] > 1e30 for x in log),
        f"widget_push={[x for x in log if x[0]=='PushWidget']}")

    log, fl = run_startcast_case(instant=False, is_unit=True, in_range=True, facing_ok=True)
    rec("Q1.V06_StartCast_UnitInRangeFacingOk_NoChase",
        not any(x[0] == "PushWidget" for x in log) and ("PushOrd", "0xd015f", "0xd0066") in log,
        f"log_len={len(log)} no 0xd0174")

    log, fl = run_startcast_case(instant=False, is_unit=False, in_range=False, facing_ok=False)
    rec("Q1.V07_StartCast_PointOutOfRange_Push0xd016b",
        any(x[0] == "PushPt" and x[1] == "0xd016b" and abs(x[4] - 700.0) < 0.1 for x in log)
        and ("PushOrd", "0xd015f", "0xd0066") in log,
        f"pt_push={[x for x in log if x[0]=='PushPt']}")

    log, fl = run_startcast_case(instant=False, is_unit=False, in_range=True, facing_ok=False)
    rec("Q1.V08_StartCast_PointInRangeWrongFacing_PushFLTMAX",
        any(x[0] == "PushPt" and x[1] == "0xd016b" and x[4] > 1e30 for x in log),
        f"pt_push={[x for x in log if x[0]=='PushPt']}")

    # --- V09-V12: AAsm_vt380_ValidateInRange @ 0x6f3e5110 ---
    def run_validate_case(in_buf_range, can_move, target_visible, tgt_gate_err=0):
        m = new_machine()
        vt_ab = make_stub_vtable(m, 0x120)
        vt_u = make_stub_vtable(m, 0x80)
        ab = m.alloc(0x200)
        caster = m.alloc(0x300)
        target = m.alloc(0x300)
        m.w32(ab, vt_ab)
        m.w32(ab + 0x20, 0x18000)  # bit15 + bit16 (active + has target)
        m.w32(ab + 0x30, caster)
        m.w32(ab + 0xE4, 1)
        m.w32(ab + 0xE8, 1)
        m.w32(caster, vt_u)
        m.w32(target, vt_u)
        m.w32(target + 0x04, 10)

        buf_arg_seen = []
        add_vslot_hook(m, vt_ab, 0x34C, lambda mc, a: (0, 4))
        add_vslot_hook(m, vt_ab, 0x3EC, lambda mc, a: (1, tgt_gate_err))
        add_vslot_hook(m, vt_ab, 0x3E4, lambda mc, a: (0, 0))  # does not ignore fog
        def hk_vt408(mc, a):
            out_p = mc.r32(a)
            buf_arg_seen.append(mc.r32(a + 8))
            mc.wf(out_p, 850.0)
            return 3, out_p
        add_vslot_hook(m, vt_ab, 0x408, hk_vt408)

        m.add_func_hook(0x6F3E5490, lambda mc, a: (1, 1))  # base valid
        m.add_func_hook(0x6F044150, lambda mc, a: (0, target))  # weak resolve
        def hk_ref_wrap(mc, a):
            dst = mc.mu.reg_read(xr.UC_X86_REG_ECX)
            mc.w32(dst, mc.r32(a))
            return 1, dst
        m.add_func_hook(0x6F1D5720, hk_ref_wrap)
        def hk_get_unit(mc, a):
            out_p = mc.r32(a)
            mc.w32(out_p, target)
            return 1, out_p
        def hk_get_item(mc, a):
            out_p = mc.r32(a)
            mc.w32(out_p, 0)
            return 1, out_p
        m.add_func_hook(0x6F37CF30, hk_get_unit)
        m.add_func_hook(0x6F3C5730, hk_get_item)
        m.add_func_hook(0x6F3FFAB0, lambda mc, a: (2, 1 if in_buf_range else 0))
        m.add_func_hook(0x6F651900, lambda mc, a: (2, 1 if can_move else 0))
        m.add_func_hook(0x6F6526A0, lambda mc, a: (3, 1 if target_visible else 0))
        m.add_func_hook(0x6F1F1BB0, lambda mc, a: (0, 0))

        eax, _ = m.call(0x6F3E5110, args=(1,), ecx=ab)  # phase 1
        return eax, m.r32(ab + 0x20), buf_arg_seen

    eax, fl, bufs = run_validate_case(True, True, True)
    rec("Q1.V09_ValidateInRange_WithinBufferPasses", eax == 1 and (fl & 0x40000) == 0 and bufs == [1],
        f"ret={eax} flags=0x{fl:x} useBufferArg={bufs}")

    eax, fl, bufs = run_validate_case(False, True, True)
    rec("Q1.V10_ValidateInRange_OutOfRangeVisibleSetsBit18", eax == 0 and (fl & 0x40000) != 0,
        f"ret={eax} flags=0x{fl:x} bit18=1")

    eax, fl, bufs = run_validate_case(False, True, False)
    rec("Q1.V11_ValidateInRange_FogLostNoBit18Aborts", eax == 0 and (fl & 0x40000) == 0,
        f"ret={eax} flags=0x{fl:x} bit18=0 (fog/invis aborts)")

    eax, fl, bufs = run_validate_case(False, False, True)
    rec("Q1.V12_ValidateInRange_CannotMoveNoBit18Aborts", eax == 0 and (fl & 0x40000) == 0,
        f"ret={eax} flags=0x{fl:x} bit18=0 (rooted/building aborts)")

    # --- V13-V14: AAsm_vt39c_FinishOrRechase @ 0x6f3f08f0 ---
    def run_finish_case(bit18_set):
        m = new_machine()
        log = []
        vt_ab = make_stub_vtable(m, 0x120)
        vt_u = make_stub_vtable(m, 0x80)
        ab = m.alloc(0x200)
        caster = m.alloc(0x300)
        target = m.alloc(0x300)
        m.w32(ab, vt_ab)
        m.w32(ab + 0x20, 0x58000 if bit18_set else 0x18000)
        m.w32(ab + 0x30, caster)
        m.w32(ab + 0x34, 0x41487462)
        m.w32(ab + 0xE4, 1)
        m.w32(ab + 0xE8, 1)
        m.w32(caster, vt_u)
        m.w32(target, vt_u)
        m.w32(target + 0x04, 10)
        # CReal fields at +0xf4/+0xfc need vtable slot 0 (Assign)
        vt_r = make_stub_vtable(m, 4)
        add_vslot_hook(m, vt_r, 0, lambda mc, a: (2, 0))
        m.w32(ab + 0xF4, vt_r)
        m.w32(ab + 0xFC, vt_r)

        add_vslot_hook(m, vt_ab, 0x314, lambda mc, a: (0, 0))
        add_vslot_hook(m, vt_ab, 0x348, lambda mc, a: (0, 0xD0066))
        add_vslot_hook(m, vt_ab, 0x3C8, lambda mc, a: (0, target))
        def hk_408(mc, a):
            mc.wf(mc.r32(a), 600.0)
            return 3, mc.r32(a)
        add_vslot_hook(m, vt_ab, 0x408, hk_408)
        add_vslot_hook(m, vt_u, 0x1C, lambda mc, a: (0, 0x5555))
        add_vslot_hook(m, vt_u, 0xB8, lambda mc, a: (0, target + 0x164))
        add_vslot_hook(m, vt_u, 0xEC, lambda mc, a: (0, 0))

        m.add_func_hook(0x6F044150, lambda mc, a: (0, target))
        m.add_func_hook(0x6F63A8D0, lambda mc, a: (0, 0x9999))  # item type id != 0x5555
        m.add_func_hook(0x6F667470, lambda mc, a: (0, 0x5555))  # widget type id == 0x5555
        m.add_func_hook(0x6F02FBF0, lambda mc, a: (0, 1 if mc.mu.reg_read(xr.UC_X86_REG_ECX) == mc.mu.reg_read(xr.UC_X86_REG_EDX) else 0))
        m.add_func_hook(0x6F03E3A0, lambda mc, a: (3, 0))  # still out of range
        m.add_func_hook(0x6F66EB20, lambda mc, a: (1, 0))
        m.add_func_hook(0x6F674F80, lambda mc, a: (log.append(("ReChase", hex(mc.r32(a)), round(mc.rf(mc.r32(a + 8)), 1))), (4, 0))[1])
        m.add_func_hook(0x6F674C50, lambda mc, a: (log.append(("RePush", hex(mc.r32(a)), hex(mc.r32(a + 4)))), (2, 0))[1])
        m.add_func_hook(0x6F46F0B0, lambda mc, a: (log.append(("ClearThreat",)), (2, 0))[1])
        m.add_func_hook(0x6F88E2C0, lambda mc, a: (0, 0))
        m.add_func_hook(0x6F3F0C60, lambda mc, a: (log.append(("BaseFinish", mc.r32(a))), (1, 0))[1])

        m.call(0x6F3F08F0, args=(0,), ecx=ab)
        return log, m.r32(ab + 0x20), m.r32(ab + 0xE4)

    log, fl, wh = run_finish_case(True)
    rec("Q1.V13_FinishOrRechase_Bit18Requeues0xd0174_0xd015f_0xd0160",
        ("ReChase", "0xd0174", 600.0) in log
        and ("RePush", "0xd015f", "0xd0066") in log
        and ("RePush", "0xd0160", "0xd0066") in log
        and wh == 1 and (fl & 0x40000) == 0,
        f"log={log} wh={wh}")

    log, fl, wh = run_finish_case(False)
    rec("Q1.V14_FinishOrRechase_NoBit18ClearsTargetAndThreat",
        ("ClearThreat",) in log and ("BaseFinish", 0) in log
        and wh == 0xFFFFFFFF and (fl & 0x18000) == 0,
        f"log={log} wh=0x{wh:08x} flags=0x{fl:x}")


# =====================================================================
# Q2 (U-S2): Channeling Waves & Interruption (10 vectors)
# =====================================================================
def run_q2(rec):
    # --- V15-V16: CAbilityChannel::vt+0x384 (OnChannel) @ 0x6f4d1480 ---
    def run_channel_onchannel(data_e_val):
        m = new_machine()
        log = []
        ab = m.alloc(0x200)
        caster = m.alloc(0x200)
        ad = m.alloc(0x80)
        lvl = m.alloc(0x100)
        m.w32(ab + 0x30, caster)
        m.w32(ab + 0x50, 0)
        m.w32(ab + 0x54, ad)
        m.w32(ad + 0x2C, 1)
        m.w32(ad + 0x50, 1)
        m.w32(ad + 0x54, lvl)
        m.wf(lvl + 0x30, data_e_val)  # DataE (Disable Other Abilities)
        m.add_func_hook(0x6F3EE3C0, lambda mc, a: (log.append(("LockSelf",)), (2, 0))[1])
        m.add_func_hook(0x6F46F180, lambda mc, a: (log.append(("DisableOtherAbils", mc.r32(a), mc.r32(a + 4))), (4, 0))[1])
        m.add_func_hook(0x6F3E4860, lambda mc, a: (0, 0))
        m.add_func_hook(0x6F66B660, lambda mc, a: (log.append(("RefreshUI",)), (0, 0))[1])
        m.call(0x6F4D1480, args=(), ecx=ab)
        return log, m.r32(ab + 0x20), m.r32(ab + 0x40)

    log, fl, cnt = run_channel_onchannel(0.0)
    rec("Q2.V15_Channel_OnChannel_DataE0_NoLock", (fl & 0x80000) == 0 and cnt == 0 and len(log) == 0,
        f"flags=0x{fl:x} lockCnt={cnt}")

    log, fl, cnt = run_channel_onchannel(1.0)
    rec("Q2.V16_Channel_OnChannel_DataE1_LocksOtherAbils",
        (fl & 0x80000) != 0 and cnt == 1 and ("DisableOtherAbils", 1, 1) in log,
        f"flags=0x{fl:x} lockCnt={cnt} log={log}")

    # --- V17-V18: Channel_StartFollowThrough @ 0x6f4d1510 ---
    def run_channel_ft(data_a, data_d):
        m = new_machine()
        log = []
        ab = m.alloc(0x200)
        caster = m.alloc(0x200)
        ad = m.alloc(0x80)
        lvl = m.alloc(0x100)
        vt_r = make_stub_vtable(m, 4)
        def hk_assign(mc, a):
            val = mc.rf(mc.r32(a))
            log.append(("SetFollowThrough", round(val, 2)))
            mc.wf(mc.mu.reg_read(xr.UC_X86_REG_ECX) + 4, val)
            return 2, 0
        add_vslot_hook(m, vt_r, 0, hk_assign)
        m.w32(ab + 0x30, caster)
        m.w32(ab + 0x50, 0)
        m.w32(ab + 0x54, ad)
        m.w32(ab + 0x90, vt_r)
        m.w32(ad + 0x2C, 1)
        m.w32(ad + 0x50, 1)
        m.w32(ad + 0x54, lvl)
        m.wf(lvl + 0x20, data_a)  # DataA = FollowThroughTime
        m.wf(lvl + 0x2C, data_d)  # DataD = ArtDuration
        m.add_func_hook(0x6F471800, lambda mc, a: (0, 0))
        def hk_sched(mc, a):
            dur = mc.rf(mc.r32(a))
            ev = mc.r32(a + 4)
            per = mc.r32(a + 12)
            log.append(("SchedTimer", hex(ev), round(dur, 2), per))
            return 5, 0
        m.add_func_hook(0x6F043700, hk_sched)
        m.call(0x6F4D1510, args=(), ecx=ab)
        return log, m.rf(ab + 0x94)

    log, ft = run_channel_ft(5.5, 1.25)
    rec("Q2.V17_Channel_FollowThrough_WithArtTimer0xd01c1",
        abs(ft - 5.5) < 1e-4 and ("SchedTimer", "0xd01c1", 1.25, 1) in log,
        f"ft={ft:.2f} log={log}")

    log, ft = run_channel_ft(3.0, 0.0)
    rec("Q2.V18_Channel_FollowThrough_ArtDur0_NoTimer",
        abs(ft - 3.0) < 1e-4 and not any(x[0] == "SchedTimer" for x in log),
        f"ft={ft:.2f} log={log}")

    # --- V19: CAbilityChannel::vt+0x388 (OnEndCast) @ 0x6f4af040 ---
    m = new_machine()
    log = []
    vt_u = make_stub_vtable(m, 0x40)
    ab = m.alloc(0x200)
    caster = m.alloc(0x200)
    m.w32(ab + 0x20, 0x80000)
    m.w32(ab + 0x30, caster)
    m.w32(ab + 0x40, 1)
    m.w32(caster, vt_u)
    add_vslot_hook(m, vt_u, 0x8C, lambda mc, a: (3, 0))
    m.add_func_hook(0x6F3E4860, lambda mc, a: (0, 0))
    m.add_func_hook(0x6F46F180, lambda mc, a: (log.append(("UnlockOtherAbils", mc.r32(a), mc.r32(a + 4))), (4, 0))[1])
    m.add_func_hook(0x6F3E9FA0, lambda mc, a: (2, 0))
    m.add_func_hook(0x6F65AE90, lambda mc, a: (0, 0))
    m.add_func_hook(0x6F46E560, lambda mc, a: (0, 0))
    m.add_func_hook(0x6F0434F0, lambda mc, a: (log.append(("CancelTimer", hex(mc.mu.reg_read(xr.UC_X86_REG_ECX) - ab))), (0, 0))[1])
    m.add_func_hook(0x6F3EECB0, lambda mc, a: (log.append(("BaseOnEndCast",)), (0, 0))[1])
    m.call(0x6F4AF040, args=(), ecx=ab)
    rec("Q2.V19_Channel_OnEndCast_UnlocksAndCancels0x128",
        (m.r32(ab + 0x20) & 0x80000) == 0 and m.r32(ab + 0x40) == 0
        and ("CancelTimer", "0x128") in log and ("BaseOnEndCast",) in log,
        f"flags=0x{m.r32(ab+0x20):x} log={log}")

    # --- V20-V21: BlizzardEffect_Stop @ 0x6f49b220 ---
    def run_blizz_stop(rem_waves, pending_impacts):
        m = new_machine()
        cancelled = []
        eff = m.alloc(0x100)
        m.w32(eff + 0x78, rem_waves)
        m.w32(eff + 0x84, pending_impacts)
        m.add_func_hook(0x6F0434F0, lambda mc, a: (cancelled.append(hex(mc.mu.reg_read(xr.UC_X86_REG_ECX) - eff)), (0, 0))[1])
        m.add_func_hook(0x6F4AAFD0, lambda mc, a: (0, 0))
        m.call(0x6F49B220, args=(), ecx=eff)
        return m.r32(eff + 0x78), m.r32(eff + 0x84), cancelled

    rw, pi, canc = run_blizz_stop(4, 5)  # 1 wave already falling!
    rec("Q2.V20_BlizzardStop_InFlightWavePreserved", rw == 0 and pi == 1 and canc == ["0x24"],
        f"remWaves={rw} pendingImpacts={pi} cancelledTimers={canc}")

    rw, pi, canc = run_blizz_stop(4, 4)  # 0 waves in flight
    rec("Q2.V21_BlizzardStop_NoInFlightCancelsDmgTimer", rw == 0 and pi == 0 and canc == ["0x24", "0x4c"],
        f"remWaves={rw} pendingImpacts={pi} cancelledTimers={canc}")

    # --- V22: Blizzard_On0xd01c1_Anim @ 0x6f5f32a0 (3 consecutive empty checks -> auto stop) ---
    m = new_machine()
    stopped = []
    ab = m.alloc(0x200)
    caster = m.alloc(0x200)
    m.w32(ab + 0x30, caster)
    m.w32(ab + 0x140, 2)  # already 2 empty checks
    m.add_func_hook(0x6F5E5EF0, lambda mc, a: (4, 0))  # 0 targets in area
    m.add_func_hook(0x6F0434F0, lambda mc, a: (stopped.append("Cancel0x144"), (0, 0))[1])
    m.add_func_hook(0x6F662BC0, lambda mc, a: (stopped.append(("StopCaster", mc.r32(a))), (1, 0))[1])
    m.call(0x6F5F32A0, args=(), ecx=ab)
    rec("Q2.V22_Blizzard_AI3EmptyWavesStopsCaster",
        m.r32(ab + 0x140) == 3 and "Cancel0x144" in stopped and ("StopCaster", 1) in stopped,
        f"emptyCount={m.r32(ab+0x140)} events={stopped}")

    # --- V23: FlameStrike_vt39c @ 0x6f5bc780 (arg==0 interrupted skips fire zone) ---
    m = new_machine()
    log = []
    ab = m.alloc(0x200)
    m.add_func_hook(0x6F5B6B50, lambda mc, a: (log.append("SpawnFireFX"), (0, 0))[1])
    m.add_func_hook(0x6F3F08F0, lambda mc, a: (log.append(("BaseFinish", mc.r32(a))), (1, 0))[1])
    m.call(0x6F5BC780, args=(0,), ecx=ab)
    rec("Q2.V23_FlameStrike_InterruptedArg0SkipsFire",
        "SpawnFireFX" not in log and ("BaseFinish", 0) in log,
        f"log={log}")

    # --- V24: AAsp_OnInterrupt @ 0x6f41ba20 (fires vt+0x388 OnEndCast & cancels [+0xbc]) ---
    m = new_machine()
    log = []
    vt_ab = make_stub_vtable(m, 0x120)
    vt_u = make_stub_vtable(m, 0x40)
    ab = m.alloc(0x200)
    caster = m.alloc(0x200)
    ev = m.alloc(0x40)
    m.w32(ab, vt_ab)
    m.w32(ab + 0x20, 0x40001804)  # bit12(0x1000 channeling), bit11(0x800), bit2(4), bit30(0x40000000)
    m.w32(ab + 0x30, caster)
    m.w32(caster, vt_u)
    m.w32(ev + 0x0C, 0)  # null interrupting order -> stun/stop interrupt
    add_vslot_hook(m, vt_ab, 0x388, lambda mc, a: (log.append("vt+0x388_OnEndCast"), (0, 0))[1])
    add_vslot_hook(m, vt_u, 0x8C, lambda mc, a: (log.append("ResetAnim"), (3, 0))[1])
    m.add_func_hook(0x6F0434F0, lambda mc, a: (log.append(("CancelTimer", hex(mc.mu.reg_read(xr.UC_X86_REG_ECX) - ab))), (0, 0))[1])
    m.add_func_hook(0x6F3E7DD0, lambda mc, a: (0, 0))
    m.call(0x6F41BA20, args=(ev,), ecx=ab)
    fl = m.r32(ab + 0x20)
    rec("Q2.V24_OnInterrupt_FiresOnEndCastAndCancels0xbc",
        "vt+0x388_OnEndCast" in log and ("CancelTimer", "0xbc") in log
        and (fl & 0x40001804) == 0,
        f"flags_after=0x{fl:08x} log={log}")


# =====================================================================
# Q3 (U-S4): vt+0x394 vs vt+0x3c0/418/424/428 & Derived Effect Cores (14 vectors)
# =====================================================================
def run_q3(rec):
    # --- V25-V27: CanCommitEffect @ 0x6f3dccc0 (vt+0x394) ---
    def run_can_commit(unit_dead, instant_flag, has_order):
        m = new_machine()
        vt_ab = make_stub_vtable(m, 0x100)
        ab = m.alloc(0x200)
        unit = m.alloc(0x200)
        m.w32(ab, vt_ab)
        m.w32(ab + 0x30, unit)
        m.w32(unit + 0x5C, 0x100 if unit_dead else 0)
        if has_order:
            m.w32(unit + 0x19C, 1)
            m.w32(unit + 0x1A0, 1)
        else:
            m.w32(unit + 0x19C, 0xFFFFFFFF)
            m.w32(unit + 0x1A0, 0xFFFFFFFF)
        add_vslot_hook(m, vt_ab, 0x34C, lambda mc, a: (0, 0x2000000 if instant_flag else 0))
        m.add_func_hook(0x6F044150, lambda mc, a: (0, 0x12345678 if has_order else 0))
        eax, _ = m.call(0x6F3DCCC0, args=(), ecx=ab)
        return eax

    rec("Q3.V25_CanCommitEffect_DeadCasterRejects", run_can_commit(True, False, True) == 0, "unit+0x5c&0x100 -> 0")
    rec("Q3.V26_CanCommitEffect_NoOrderNonInstantRejects", run_can_commit(False, False, False) == 0, "curOrder==null -> 0")
    rec("Q3.V27_CanCommitEffect_InstantOrActiveOrderPasses",
        run_can_commit(False, True, False) == 1 and run_can_commit(False, False, True) == 1,
        "instant=1 -> 1; activeOrder=1 -> 1")

    # --- V28-V31: CAbilitySimpleSpell::vt+0x3c0 @ 0x6f3ecb70 4-way dispatch + Spell Shield ---
    def run_simple_dispatch(target_mask, has_target_bit, shield_blocks):
        m = new_machine()
        dispatched = []
        vt_ab = make_stub_vtable(m, 0x120)
        vt_u = make_stub_vtable(m, 0x80)
        ab = m.alloc(0x200)
        caster = m.alloc(0x200)
        target = m.alloc(0x200)
        m.w32(ab, vt_ab)
        m.w32(ab + 0x20, 0x10000 if has_target_bit else 0)
        m.w32(ab + 0x30, caster)
        m.w32(ab + 0xE4, 1 if has_target_bit else 0xFFFFFFFF)
        m.w32(ab + 0xE8, 1 if has_target_bit else 0xFFFFFFFF)
        m.wf(ab + 0xF8, 320.0)
        m.wf(ab + 0x100, -140.0)
        m.w32(caster, vt_u)
        m.w32(target, vt_u)
        m.w32(target + 0x04, 10)

        add_vslot_hook(m, vt_ab, 0x348, lambda mc, a: (0, 0xD0066))
        add_vslot_hook(m, vt_ab, 0x34C, lambda mc, a: (0, target_mask))
        add_vslot_hook(m, vt_ab, 0x414, lambda mc, a: (0, 1))  # blockable by Spell Shield
        add_vslot_hook(m, vt_ab, 0x418, lambda mc, a: (dispatched.append(("vt+0x418_Pt", round(mc.rf(mc.r32(a)), 1), round(mc.rf(mc.r32(a + 4)), 1))), (2, 0))[1])
        add_vslot_hook(m, vt_ab, 0x424, lambda mc, a: (dispatched.append(("vt+0x424_Unit", mc.r32(a) == target)), (1, 0))[1])
        add_vslot_hook(m, vt_ab, 0x428, lambda mc, a: (dispatched.append(("vt+0x428_NoTarget",)), (0, 0))[1])
        add_vslot_hook(m, vt_u, 0xEC, lambda mc, a: (0, 0))

        m.add_func_hook(0x6F044150, lambda mc, a: (0, target))
        def hk_cast_unit(mc, a):
            dst = mc.mu.reg_read(xr.UC_X86_REG_ECX)
            mc.w32(dst, target if has_target_bit else 0)
            return 1, dst
        m.add_func_hook(0x6F1B9690, hk_cast_unit)
        m.add_func_hook(0x6F6626B0, lambda mc, a: (2, 0))
        m.add_func_hook(0x6F419C90, lambda mc, a: (1, 0))
        m.add_func_hook(0x6F40A9E0, lambda mc, a: (1, 0))
        m.add_func_hook(0x6F46E2A0, lambda mc, a: (dispatched.append(("SpellShieldCheck", shield_blocks)), (3, 1 if shield_blocks else 0))[1])
        m.add_func_hook(0x6F3EDE60, lambda mc, a: (2, 0))

        m.call(0x6F3ECB70, args=(), ecx=ab)
        return dispatched

    d = run_simple_dispatch(4, True, False)
    rec("Q3.V28_SimpleSpell_UnitTargetDispatchesVt424", ("vt+0x424_Unit", True) in d, f"dispatched={d}")

    d = run_simple_dispatch(4, True, True)
    rec("Q3.V29_SimpleSpell_SpellShieldBlocksVt424",
        ("SpellShieldCheck", True) in d and not any(x[0] == "vt+0x424_Unit" for x in d),
        f"dispatched={d}")

    d = run_simple_dispatch(2, False, False)
    rec("Q3.V30_SimpleSpell_PointTargetDispatchesVt418", ("vt+0x418_Pt", 320.0, -140.0) in d, f"dispatched={d}")

    d = run_simple_dispatch(1, False, False)
    rec("Q3.V31_SimpleSpell_NoTargetDispatchesVt428", ("vt+0x428_NoTarget",) in d, f"dispatched={d}")

    # --- V32-V33: HolyBolt_TargetKind @ 0x6f5c5210 (all 8 combinations on HolyBolt & DeathCoil tables) ---
    def eval_target_kind(tbl_va, is_enemy, is_ally, is_undead):
        m = new_machine()
        caster = m.alloc(0x100)
        target = m.alloc(0x300)
        m.w32(target + 0x248, 2 if is_undead else 0)
        m.add_func_hook(0x6F66E630, lambda mc, a: (1, 1 if is_enemy else 0))
        m.add_func_hook(0x6F67C450, lambda mc, a: (1, 1 if is_ally else 0))
        m.add_func_hook(0x6F668E40, lambda mc, a: (0, 1))  # race human != 5
        eax, _ = m.call(0x6F5C5210, args=(target,), ecx=tbl_va, edx=caster)
        return struct.unpack("<i", struct.pack("<I", eax))[0]

    hb_got = [eval_target_kind(0x6FA17DA4, (i >> 2) & 1, (i >> 1) & 1, i & 1) for i in range(8)]
    dc_got = [eval_target_kind(0x6FA17DC4, (i >> 2) & 1, (i >> 1) & 1, i & 1) for i in range(8)]
    rec("Q3.V32_HolyBolt_TargetKind_All8Combos", hb_got == [1, -1, 1, 0, 0, -1, 0, -1], f"hb={hb_got}")
    rec("Q3.V33_DeathCoil_TargetKind_All8Combos", dc_got == [-1, 1, 0, 1, -1, 0, -1, 0], f"dc={dc_got}")

    # --- V34-V36: HolyBolt_vt424 @ 0x6f5b9fc0 (Heal / EtherealHealBonus / EnemyUndead HalfDmg) ---
    def run_holybolt(kind_ret, ethereal, data_a=400.0):
        m = new_machine()
        out_log = []
        vt_ab = make_stub_vtable(m, 0x120)
        vt_u = make_stub_vtable(m, 0x80)
        ab = m.alloc(0x200)
        caster = m.alloc(0x200)
        target = m.alloc(0x300)
        ad = m.alloc(0x80)
        lvl = m.alloc(0x100)
        m.w32(ab, vt_ab)
        m.w32(ab + 0x30, caster)
        m.w32(ab + 0x50, 0)
        m.w32(ab + 0x54, ad)
        m.w32(ad + 0x2C, 1)
        m.w32(ad + 0x50, 1)
        m.w32(ad + 0x54, lvl)
        m.wf(lvl + 0x20, data_a)
        m.w32(target, vt_u)
        m.w32(target + 0x158, 1 if ethereal else 0)
        add_vslot_hook(m, vt_ab, 0x42C, lambda mc, a: (0, 1))  # allows ethereal bonus
        add_vslot_hook(m, vt_u, 0x11C, lambda mc, a: (0, 0))   # not magic-immune
        add_vslot_hook(m, vt_u, 0x120, lambda mc, a: (out_log.append(("ApplyDmg",)), (4, 0))[1])
        m.add_func_hook(0x6F5C5210, lambda mc, a: (1, kind_ret & 0xFFFFFFFF))
        def hk_misc(mc, a):
            p = mc.mu.reg_read(xr.UC_X86_REG_ECX)
            mc.wf(p, 1.66)  # Misc::EtherealHealBonus = 1.66
            return 2, p
        m.add_func_hook(0x6F02A4B0, hk_misc)
        m.add_func_hook(0x6F662D60, lambda mc, a: (out_log.append(("Heal", round(mc.rf(mc.r32(a + 4)), 2))), (2, 0))[1])
        m.add_func_hook(0x6F685690, lambda mc, a: (out_log.append(("BuildDmg", round(mc.rf(mc.r32(a)), 2), hex(mc.r32(a + 4)))), (5, 0))[1])
        m.call(0x6F5B9FC0, args=(target,), ecx=ab)
        return out_log

    lg = run_holybolt(+1, False, 400.0)
    rec("Q3.V34_HolyBolt_AllyLivingHealsFull", ("Heal", 400.0) in lg, f"log={lg}")

    lg = run_holybolt(+1, True, 400.0)
    rec("Q3.V35_HolyBolt_EtherealAllyHealBonus1.66x", ("Heal", 664.0) in lg, f"log={lg} (400*1.66=664)")

    lg = run_holybolt(-1, False, 400.0)
    rec("Q3.V36_HolyBolt_EnemyUndeadHalfDamage0x2000",
        ("BuildDmg", 200.0, "0x2000") in lg and ("ApplyDmg",) in lg,
        f"log={lg} (400/2=200)")

    # --- V37-V38: AbilityDataLevel (stride 0x68) getters valid level vs out-of-bounds ---
    m = new_machine()
    ab = m.alloc(0x200)
    ad = m.alloc(0x80)
    lvls = m.alloc(0x200)
    m.w32(ab + 0x54, ad)
    m.w32(ad + 0x2C, 1)
    m.w32(ad + 0x50, 2)  # 2 levels: 0, 1
    m.w32(ad + 0x54, lvls)
    # Level 1 starts at lvls + 0x68
    l1 = lvls + 0x68
    m.wf(l1 + 0x04, 1.5)     # Cast
    m.wf(l1 + 0x08, 12.0)    # Dur
    m.wf(l1 + 0x0C, 5.0)     # HeroDur
    m.wf(l1 + 0x14, 9.0)     # Cool
    m.wf(l1 + 0x18, 250.0)   # Area
    m.wf(l1 + 0x1C, 650.0)   # Rng
    m.wf(l1 + 0x20, 175.0)   # DataA
    m.wf(l1 + 0x24, 50.0)    # DataB
    m.wf(l1 + 0x28, 0.15)    # DataC
    m.w32(l1 + 0x44, 0x68776174)  # 'hwat'
    out = m.alloc(8)
    got_vals = []
    for fn, exp in [
        (0x6F3F6DD0, 1.5), (0x6F3F78B0, 12.0), (0x6F3F7E30, 5.0),
        (0x6F3F6FD0, 9.0), (0x6F3F6920, 250.0), (0x6F3FA330, 650.0),
        (0x6F3F7410, 175.0), (0x6F3F7470, 50.0), (0x6F3F74D0, 0.15),
    ]:
        m.call(fn, args=(out, 1), ecx=ab)
        got_vals.append(round(m.rf(out), 3))
    uid, _ = m.call(0x6F3FAD70, args=(1,), ecx=ab)
    rec("Q3.V37_AbilityDataLevel_Level1Stride0x68",
        got_vals == [1.5, 12.0, 5.0, 9.0, 250.0, 650.0, 175.0, 50.0, 0.15] and uid == 0x68776174,
        f"vals={got_vals} unitId=0x{uid:08x}")

    m.call(0x6F3F7410, args=(out, 2), ecx=ab)  # OOB level 2 >= count 2
    oob_f = m.rf(out)
    oob_uid, _ = m.call(0x6F3FAD70, args=(2,), ecx=ab)
    rec("Q3.V38_AbilityDataLevel_OOBReturnsZero", oob_f == 0.0 and oob_uid == 0,
        f"oob_DataA={oob_f} oob_unitId={oob_uid}")


# =====================================================================
# Q4 (U-S6 + OrderId2String): Timer Remaining, ResetCD, OrderId2String (12 vectors)
# =====================================================================
def run_q4(rec):
    # --- V39-V40: Timer_vt18_GetRemaining @ 0x6f0438c0 (real 0x6f0528b0 float sub) ---
    m = new_machine()
    timer = m.alloc(0x40)
    node = m.alloc(0x40)
    queue = m.alloc(0x80)
    out = m.alloc(8)
    m.w32(timer, 0x6F95254C)
    m.w32(timer + 0x0C, 0)  # inactive timer node == null
    m.call(0x6F0438C0, args=(out,), ecx=timer)
    r_null = m.rf(out)
    rec("Q4.V39_TimerGetRemaining_NullNodeReturns0", r_null == 0.0, f"rem={r_null}")

    m.w32(timer + 0x0C, node)
    m.wf(node + 0x04, 142.75)  # expire time
    m.w32(node + 0x0C, queue)
    m.wf(queue + 0x40, 130.25)  # queue current game clock
    m.call(0x6F0438C0, args=(out,), ecx=timer)
    r_act = m.rf(out)
    rec("Q4.V40_TimerGetRemaining_ActiveNodeRealSub", abs(r_act - 12.5) < 1e-4,
        f"expire=142.75 now=130.25 -> rem={r_act:.4f}")

    # --- V41-V44: Abil_ResetCooldown @ 0x6f3da2a0 (real Timer_vt18 + 0.01f threshold) ---
    def run_reset_cd(on_cd_bit, expire_t, now_t):
        m = new_machine()
        log = []
        ab = m.alloc(0x200)
        node = m.alloc(0x40)
        queue = m.alloc(0x80)
        m.w32(ab + 0x20, 0x200 if on_cd_bit else 0)
        m.w32(ab + 0xD0, 0x6F95254C)  # real CTimerWar3 vtable!
        m.w32(ab + 0xDC, node)        # [timer + 0x0c] = node
        m.wf(node + 0x04, expire_t)
        m.w32(node + 0x0C, queue)
        m.wf(queue + 0x40, now_t)
        m.add_func_hook(0x6F0434F0, lambda mc, a: (log.append("CancelOldTimer"), (0, 0))[1])
        m.add_func_hook(0x6F043700, lambda mc, a: (log.append(("Resched", round(mc.rf(mc.r32(a)), 4), hex(mc.r32(a + 4)))), (5, 0))[1])
        m.call(0x6F3DA2A0, args=(), ecx=ab)
        return log

    rec("Q4.V41_ResetCD_NotOnCooldownBit9Clear_Noop", run_reset_cd(False, 20.0, 10.0) == [], "skipped")
    rec("Q4.V42_ResetCD_Rem5.0s_GT_0.01_Reschedules0.01",
        run_reset_cd(True, 15.0, 10.0) == ["CancelOldTimer", ("Resched", 0.01, "0xd01be")],
        "rem=5.0s -> cancel + 0.01f 0xd01be")
    rec("Q4.V43_ResetCD_RemExact0.01f_Boundary_NotRescheduled",
        run_reset_cd(True, 0.01, 0.0) == [],
        "expire=0.01f now=0.0f -> rem==0x3c23d70a -> comiss jae skip (keeps original timer)")
    rec("Q4.V44_ResetCD_Rem0.005s_LT_0.01_NotRescheduled",
        run_reset_cd(True, 10.005, 10.0) == [],
        "rem=0.005s < 0.01s -> no reschedule")
    rec("Q4.V44b_ResetCD_IEEE754Rounding_10.01Minus10.0_Reschedules",
        run_reset_cd(True, 10.01, 10.0) == ["CancelOldTimer", ("Resched", 0.01, "0xd01be")],
        "f32(10.01)-f32(10.0)=0.01000023 > f32(0.01) -> strictly greater reschedules")

    # --- V45: OnCooldownDone @ 0x6f3eedc0 ---
    m = new_machine()
    done_log = []
    ab = m.alloc(0x200)
    m.w32(ab + 0x20, 0x201)
    m.add_func_hook(0x6F0434F0, lambda mc, a: (done_log.append("Cancel0xd0"), (0, 0))[1])
    m.add_func_hook(0x6F3E4860, lambda mc, a: (done_log.append("NotifyUI"), (0, 0))[1])
    m.call(0x6F3EEDC0, args=(), ecx=ab)
    rec("Q4.V45_OnCooldownDone_ClearsBit9AndNotifiesUI",
        m.r32(ab + 0x20) == 1 and done_log == ["Cancel0xd0", "NotifyUI"],
        f"flags=0x{m.r32(ab+0x20):x} log={done_log}")

    # --- V46: TSHash_Hash4 @ 0x6f17a710 independent formula vs Game.dll bytes ---
    m = new_machine()
    tbl16 = [m.r32(0x6F964420 + 4 * i) for i in range(16)]
    def py_hash4(val):
        esi = 0x7FED7FED
        edi = 0xEEEEEEEE
        ebx = val & 0xFFFFFFFF
        while ebx != 0:
            edx = ebx & 0xFF
            esi = (esi + edi) & 0xFFFFFFFF
            ebx >>= 8
            c = (tbl16[edx >> 4] - tbl16[edx & 0xF]) & 0xFFFFFFFF
            esi = (esi ^ c) & 0xFFFFFFFF
            edi = (esi + 3 + ((edi << 5) & 0xFFFFFFFF) + edx + edi) & 0xFFFFFFFF
        return esi

    key_buf = m.alloc(8)
    hash_ok = True
    sample_hashes = {}
    for oid in (0, 0xD0003, 0xD002C, 0xD0072, 0xD0066):
        m.w32(key_buf, oid)
        got_h, _ = m.call(0x6F17A710, args=(), ecx=key_buf)
        exp_h = py_hash4(oid)
        sample_hashes[hex(oid)] = hex(got_h)
        if got_h != exp_h:
            hash_ok = False
    rec("Q4.V46_TSHash_Hash4_ExactBitParity", hash_ok, f"hashes={sample_hashes}")

    # --- V47-V49: OrderId2String @ 0x6f1f18a0 (hit non-empty -> intern, hit empty -> 0, miss -> 0) ---
    def run_order_id2str(table_entries, query_oid):
        m = new_machine()
        intern_calls = []
        host = m.alloc(0x80)
        mgr = m.alloc(0x200)
        m.w32(0x6FBE4238, host)
        m.w32(host + 0x20, mgr)
        # Build real TSHashTable at [mgr + 0x11c] with 16 buckets (mask=0xF)
        ht = mgr + 0x11C
        buckets = m.alloc(16 * 12)
        m.w32(ht + 0x1C, buckets)
        m.w32(ht + 0x24, 0xF)
        for i in range(16):
            # [bucket+0] = link_offset (0), [bucket+8] = head (0 = empty)
            m.w32(buckets + i * 12 + 0, 0)
            m.w32(buckets + i * 12 + 8, 0)
        for oid, s_text in table_entries:
            h = py_hash4(oid)
            bidx = h & 0xF
            node = m.alloc(0x40)
            rc_inner = m.alloc(0x40)
            cstr = m.alloc(64)
            m.w(cstr, s_text.encode("ascii") + b"\0")
            m.w32(rc_inner + 0x1C, cstr)
            m.w32(node + 0x00, h)
            m.w32(node + 0x04, 0)       # next = 0 (<= 0 terminates list)
            m.w32(node + 0x14, oid)     # key = orderId
            m.w32(node + 0x18 + 8, rc_inner)  # RCString at node+0x18, ptr at +8
            m.w32(buckets + bidx * 12 + 8, node)
        def hk_intern(mc, a):
            s_ptr = mc.mu.reg_read(xr.UC_X86_REG_ECX)
            raw = mc.r(s_ptr, 32).split(b"\0", 1)[0].decode("ascii", "replace")
            intern_calls.append(raw)
            return 0, 777
        m.add_func_hook(0x6F1DA520, hk_intern)
        eax, _ = m.call(0x6F1F18A0, args=(query_oid,))
        return eax, intern_calls

    sid, ic = run_order_id2str([(0xD0066, "thunderbolt")], 0xD0066)
    rec("Q4.V47_OrderId2String_HitInternsString", sid == 777 and ic == ["thunderbolt"], f"sid={sid} intern={ic}")

    sid, ic = run_order_id2str([(0xD0066, "")], 0xD0066)
    rec("Q4.V48_OrderId2String_EmptyStringReturns0", sid == 0 and ic == [], f"sid={sid} intern={ic}")

    sid, ic = run_order_id2str([(0xD0066, "thunderbolt")], 0x99999)
    rec("Q4.V49_OrderId2String_MissReturns0", sid == 0 and ic == [], f"sid={sid} intern={ic}")

    # --- V50: OrderId @ 0x6f1f18d0 (hit vs -1 miss -> 0) ---
    m = new_machine()
    host = m.alloc(0x80)
    mgr = m.alloc(0x200)
    m.w32(0x6FBE4238, host)
    m.w32(host + 0x20, mgr)
    rc_arg = m.alloc(0x20)
    rc_in = m.alloc(0x30)
    sbuf = m.alloc(32)
    m.w(sbuf, b"smart\0")
    m.w32(rc_in + 0x1C, sbuf)
    m.w32(rc_arg + 8, rc_in)
    node_hit = m.alloc(0x30)
    m.w32(node_hit + 0x18, 0xD0003)
    mode = [1]
    m.add_func_hook(0x6F1C8450, lambda mc, a: (1, node_hit if mode[0] else 0))
    got_hit, _ = m.call(0x6F1F18D0, args=(rc_arg,))
    mode[0] = 0
    got_miss, _ = m.call(0x6F1F18D0, args=(rc_arg,))
    rec("Q4.V50_OrderId_HitAndMissNeg1ToZero", got_hit == 0xD0003 and got_miss == 0,
        f"hit=0x{got_hit:x} miss={got_miss}")


def main():
    results = []
    lines = [
        "E-0310 Supplement 3 (S3-EV) uc_emu32 True-Byte Verification Summary",
        "===================================================================",
        "",
    ]

    def rec(name, ok, detail=""):
        results.append((name, ok, detail))
        lines.append(f"  [{'PASS' if ok else 'FAIL'}] {name}: {detail}")

    lines.append("[Q1 | U-S1] Out-of-Range Chase Sub-Order & Cast Recovery (14 vectors)")
    run_q1(rec)
    lines.append("")
    lines.append("[Q2 | U-S2] Channeling Waves & Interruption Chain (10 vectors)")
    run_q2(rec)
    lines.append("")
    lines.append("[Q3 | U-S4] vt+0x394 vs vt+0x3c0/418/424/428 & Derived Effect Cores (14 vectors)")
    run_q3(rec)
    lines.append("")
    lines.append("[Q4 | U-S6 + OrderId2String] Timer Remaining, ResetCD & String Table (12 vectors)")
    run_q4(rec)

    passed = sum(1 for _, ok, _ in results if ok)
    total = len(results)
    lines.append("")
    lines.append(f"TOTAL UC_EMU32 VECTORS: {passed}/{total} PASS")

    out_text = "\n".join(lines) + "\n"
    os.makedirs(os.path.dirname(OUT_PATH), exist_ok=True)
    with open(OUT_PATH, "w", encoding="utf-8", newline="\n") as f:
        f.write(out_text)

    out_sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    print(f"Wrote {OUT_PATH} ({len(out_text)} bytes, sha256={out_sha})")
    print(f"uc_emu32 vectors: {passed}/{total} PASS")
    if passed != total:
        for nm, ok, det in results:
            if not ok:
                print(f"  FAILED: {nm}: {det}")
        sys.exit(1)


if __name__ == "__main__":
    main()

