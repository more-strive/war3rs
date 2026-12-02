# probe_e0324_doodad_audio_emu.py -- E-0324 真字节执行探针（uc_emu32，D1-EV 纯取证窗，2026-12-02）
#   覆盖：Q2 可破坏物/装饰物/可跟踪物 ≥30 组真字节向量 + Q3 声音/音乐/音量组/技能音效 ≥35 组真字节向量
#   只读盘面 Game.dll，全部数值由 Game.dll x86-32 真字节经 Unicorn 执行产出；双跑同 SHA-256。
# 用法：python -I evidence/parsers/probe_e0324_doodad_audio_emu.py [Game.dll]
import hashlib
import math
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)

from uc_emu32 import Machine  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def f32u(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def u32f(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def w_cstr(m, s):
    b = s.encode("ascii") + b"\0"
    p = m.alloc(len(b) + 4)
    m.w(p, b)
    return p


def r_cstr(m, addr, maxlen=128):
    return m.r(addr, maxlen).split(b"\0", 1)[0].decode("ascii", "replace")


def run_q2(dll_path):
    m = Machine(dll_path)
    m.install_msvcr_math()
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    # 初始化 BSS 全局 0.0f / 1.0f 常用只读格
    m.wf(0x6FBB81D4, 0.0)
    m.wf(0x6FBB81D8, 1.0)
    rows = []

    def add(vec_id, ok, detail):
        rows.append((vec_id, ok, detail))

    # --- Q2-A: 软浮点度转弧 0x6f0527e0 (ecx=out*, edx=deg*, [esp+4]=&0x6fb5943c) ---
    p_in = m.alloc(4)
    p_out = m.alloc(4)
    for idx, deg in enumerate([0.0, 90.0, 180.0, 270.0, 360.0, -45.0], 1):
        m.wf(p_in, deg)
        m.call(0x6F0527E0, args=(0x6FB5943C,), ecx=p_out, edx=p_in)
        got = m.rf(p_out)
        exp = deg * (math.pi / 180.0)
        add(f"Q2-A{idx}", abs(got - exp) < 1e-4, f"deg2rad({deg:6.1f}) -> {got:.6f} (exp={exp:.6f})")

    # --- Q2-B: CDestructable_GetZ_2900 (0x6f6a2900): |r|<0.001 -> -2 else min(trunc(r/128), 3) ---
    # 0x6f6a2900: fastcall(ecx=x*, edx=y*, stack: float radius, pad) -> ret 8; 调 0x6f76fab0(ecx=tier, edx=0, stack: x, y, 0) -> ret 0xc
    z_calls = []
    m.add_func_hook(0x6F76FAB0, lambda mm, ab: (
        z_calls.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.rf(ab), mm.rf(ab + 4), mm.r32(ab + 8))),
        (3, 0x11223344),
    )[1])
    p_x, p_y = m.alloc(4), m.alloc(4)
    m.wf(p_x, 100.0)
    m.wf(p_y, 200.0)
    for idx, (rad, exp_tier) in enumerate([(0.0, -2), (0.0005, -2), (0.002, 0), (128.0, 1), (512.0, 3)], 1):
        z_calls.clear()
        m.call(0x6F6A2900, args=(f32u(rad), 0), ecx=p_x, edx=p_y)
        tier_s32 = struct.unpack("<i", struct.pack("<I", z_calls[0][0]))[0]
        add(f"Q2-B{idx}", tier_s32 == exp_tier, f"GetZ_2900(r={rad}) -> tier={tier_s32} (exp={exp_tier})")

    # --- Q2-C: CDestructable 位域/属性/生命/无敌/显隐真字节 ---
    # 建假 CDestructable 对象，使用真实 vtable 0x6fa4ffbc
    dest_handle_map = {}
    m.add_func_hook(0x6F1CEFD0, lambda mm, ab: (0, dest_handle_map.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
    # 勾 0x6f6a6600 (SetLife) / 0x6f6a66b0 (SetMaxLifeRaw) / 0x6f633800 / 0x6f6a11c0 / 0x6f6a1120 / 0x6f6a4000 / 0x6f6a3740
    # 保留真实 0x6f6a4450(GetLife), 0x6f6a4470(GetMaxLife), 0x6f635550(IsDead), 0x6f6a1250(Show), 0x6f2197b0(Hide), 0x6f471a20(SetInvuln)
    dest = m.alloc(0x100)
    m.w32(dest + 0x00, 0x6FA4FFBC)
    m.w32(dest + 0x20, 0)
    m.w32(dest + 0x30, 0x4C546C74)  # 'LTlt'
    m.wf(dest + 0x40, 250.0)
    m.wf(dest + 0x5C, 1.0)
    m.wf(dest + 0x64, 42.5)   # FloatMiniB cur life
    m.wf(dest + 0x6C, 100.0)  # max life
    dest_handle_map[0x100001] = dest

    # Show/Hide (实跑 ShowDestructable 0x6f1f7dd0 -> 0x6f2197b0 / 0x6f6a1250)
    # 0x6f2197b0 & 0x6f6a1250 仅改 [+0x20] bit0 后调 vt/helper? 先检查是否需勾视觉通知
    # 0x6f6a1250 清 bit0 后调 0x6f6a0eb0; 0x6f2197b0 置 bit0 后调 0x6f6a0eb0
    m.add_func_hook(0x6F6A0EB0, lambda mm, ab: (0, 0))
    m.call(0x6F1F7DD0, args=(0x100001, 0))
    f_hide = m.r32(dest + 0x20)
    m.call(0x6F1F7DD0, args=(0x100001, 1))
    f_show = m.r32(dest + 0x20)
    add("Q2-C1", (f_hide & 1) == 1 and (f_show & 1) == 0, f"ShowDestructable: hide->flags=0x{f_hide:x}, show->flags=0x{f_show:x}")

    # SetInvulnerable / IsDestructableInvulnerable
    m.call(0x6F1F4B00, args=(0x100001, 1))
    inv1, _ = m.call(0x6F1E7870, args=(0x100001,))
    f_inv1 = m.r32(dest + 0x20)
    m.call(0x6F1F4B00, args=(0x100001, 0))
    inv0, _ = m.call(0x6F1E7870, args=(0x100001,))
    inv_null, _ = m.call(0x6F1E7870, args=(0x999999,))
    add("Q2-C2", inv1 == 1 and (f_inv1 & 8) == 8 and inv0 == 0 and inv_null == 0,
        f"Invuln: set(1)->{inv1}(flags=0x{f_inv1:x}), set(0)->{inv0}, null->{inv_null}")

    # GetDestructableLife 活态 vs 死态 (实跑 0x6f1e1f70 -> vt+0x13c 0x6f635550 -> vt+0x12c 0x6f6a4450)
    eax_live, _ = m.call(0x6F1E1F70, args=(0x100001,))
    m.wf(dest + 0x64, -5.0)
    eax_dead, _ = m.call(0x6F1E1F70, args=(0x100001,))
    m.wf(dest + 0x64, 42.5)
    add("Q2-C3", abs(u32f(eax_live) - 42.5) < 1e-6 and u32f(eax_dead) == 0.0,
        f"GetDestructableLife: live(42.5)->{u32f(eax_live)}, dead(-5.0)->{u32f(eax_dead)}")

    # GetDestructableMaxLife / TypeId / OccluderHeight
    eax_max, _ = m.call(0x6F1E1FB0, args=(0x100001,))
    eax_tid, _ = m.call(0x6F1E2030, args=(0x100001,))
    eax_occ, _ = m.call(0x6F1E2010, args=(0x100001,))
    eax_occ_null, _ = m.call(0x6F1E2010, args=(0x999999,))
    add("Q2-C4", abs(u32f(eax_max) - 100.0) < 1e-6 and eax_tid == 0x4C546C74,
        f"MaxLife={u32f(eax_max)}, TypeId=0x{eax_tid:08x}")
    add("Q2-C5", abs(u32f(eax_occ) - 250.0) < 1e-6 and u32f(eax_occ_null) == 0.0,
        f"OccluderHeight={u32f(eax_occ)}, null->{u32f(eax_occ_null)}")

    # SetDestructableOccluderHeight (0x6f1f4b90; 勾 0x6f324b90/0x6f233bc0 视野树更新)
    game_state = m.alloc(0x80)
    m.w32(0x6FBE4238, game_state)
    m.w32(game_state + 0x34, m.alloc(0x40))
    m.add_func_hook(0x6F324B90, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F233BC0, lambda mm, ab: (4, 0))
    m.wf(p_in, 512.0)
    m.call(0x6F1F4B90, args=(0x100001, p_in))
    add("Q2-C6", abs(m.rf(dest + 0x40) - 512.0) < 1e-6, f"SetDestructableOccluderHeight(512.0)->+0x40={m.rf(dest + 0x40)}")

    # SetDestructableAnimationSpeed (0x6f1f4ad0 -> 0x6f6a63d0 -> 0x6f6a2110)
    m.add_func_hook(0x6F6A2110, lambda mm, ab: (0, 0))
    m.wf(p_in, 2.25)
    m.call(0x6F1F4AD0, args=(0x100001, p_in))
    add("Q2-C7", abs(m.rf(dest + 0x5C) - 2.25) < 1e-6, f"SetDestructableAnimationSpeed(2.25)->+0x5c={m.rf(dest + 0x5C)}")

    # --- Q2-D: DestructableRestoreLife (0x6f6a6050) ---
    # 勾 SetLife(0x6f6a6600), SetAnimIdx(0x6f6a11c0), QueueAnimIdx(0x6f6a1120) 及外围视觉/寻路通知
    life_log = []
    anim_log = []
    m.add_func_hook(0x6F6A6600, lambda mm, ab: (
        (v := mm.rf(mm.r32(ab))),
        mm.wf(mm.mu.reg_read(xr.UC_X86_REG_ECX) + 0x64, v),
        life_log.append(("set_life", v)),
        (1, 0),
    )[-1])
    m.add_func_hook(0x6F6A11C0, lambda mm, ab: (anim_log.append(("set_anim", mm.r32(ab))), (3, 0))[-1])
    m.add_func_hook(0x6F6A1120, lambda mm, ab: (anim_log.append(("queue_anim", mm.r32(ab))), (3, 0))[-1])
    m.add_func_hook(0x6F03ED90, lambda mm, ab: (1, 0))
    m.add_func_hook(0x6F6334D0, lambda mm, ab: (2, 0))
    m.add_func_hook(0x6F633860, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F6A41F0, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F632A70, lambda mm, ab: (3, 0))
    m.add_func_hook(0x6F6A4F70, lambda mm, ab: (2, 0))
    m.add_func_hook(0x6F6A6740, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F6A1F70, lambda mm, ab: (1, 0))
    m.add_func_hook(0x6F632C80, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F6A66B0, lambda mm, ab: (
        (v := mm.rf(mm.r32(ab))),
        mm.wf(mm.mu.reg_read(xr.UC_X86_REG_ECX) + 0x6C, v),
        life_log.append(("set_max", v)),
        (1, 0),
    )[-1])
    m.add_func_hook(0x6F633800, lambda mm, ab: (0, 0))

    # D1: 活态不复活
    life_log.clear(); anim_log.clear()
    m.wf(dest + 0x64, 10.0)
    m.wf(p_in, 50.0)
    m.call(0x6F6A6050, args=(p_in, 1), ecx=dest)
    add("Q2-D1", len(life_log) == 0 and len(anim_log) == 0, f"RestoreLife(alive) -> no-op (calls={len(life_log)})")

    # D2..D6: 死态各阈值 + birth 分支
    for idx, (req, birth, exp_life, exp_anims) in enumerate([
        (0.0, 1, 100.0, [("set_anim", 0), ("queue_anim", 4)]),
        (0.0005, 0, 100.0, [("set_anim", 4)]),
        (0.002, 0, 0.5, [("set_anim", 4)]),
        (0.5, 1, 0.5, [("set_anim", 0), ("queue_anim", 4)]),
        (37.5, 0, 37.5, [("set_anim", 4)]),
    ], 2):
        life_log.clear(); anim_log.clear()
        m.wf(dest + 0x64, 0.0)
        m.wf(dest + 0x6C, 100.0)
        m.wf(p_in, req)
        m.call(0x6F6A6050, args=(p_in, birth), ecx=dest)
        got_l = m.rf(dest + 0x64)
        add(f"Q2-D{idx}", abs(got_l - exp_life) < 1e-5 and anim_log == exp_anims,
            f"RestoreLife(dead,req={req},birth={birth}) -> life={got_l} anims={anim_log}")

    # KillDestructable (0x6f1efc90 -> vt+0x124(0.0f))
    life_log.clear()
    m.wf(dest + 0x64, 80.0)
    m.call(0x6F1EFC90, args=(0x100001,))
    add("Q2-D7", m.rf(dest + 0x64) == 0.0 and life_log == [("set_life", 0.0)],
        f"KillDestructable -> life={m.rf(dest + 0x64)}")

    # --- Q2-E: SetDestructableMaxLife (0x6f1f4b40 -> 0x6f633000 mode=1) ---
    for idx, (cur_l, cur_m, new_m, exp_l, exp_m, expect_calls) in enumerate([
        (50.0, 100.0, 200.0, 100.0, 200.0, True),
        (1.0, 100.0, 10.0, 1.0, 10.0, True),    # 活态比例 0.1 -> 下限 1.0f
        (0.0, 100.0, 200.0, 0.0, 200.0, True),  # 死态下限 0.0f
        (50.0, 100.0, 100.0, 50.0, 100.0, False),  # delta==0 早退
    ], 1):
        life_log.clear()
        m.wf(dest + 0x64, cur_l)
        m.wf(dest + 0x6C, cur_m)
        m.wf(p_in, new_m)
        m.call(0x6F1F4B40, args=(0x100001, p_in))
        got_l, got_m = m.rf(dest + 0x64), m.rf(dest + 0x6C)
        ok = abs(got_l - exp_l) < 1e-4 and abs(got_m - exp_m) < 1e-4 and (bool(life_log) == expect_calls)
        add(f"Q2-E{idx}", ok, f"SetMaxLife({cur_l}/{cur_m}->{new_m}) -> {got_l:.3f}/{got_m:.1f} calls={len(life_log)}")

    # --- Q2-F: CDoodad_SetAnim (0x6f75c6d0) 五路特殊字面量 & SetDoodadAnimation 4CC bswap32 ---
    # 0x6f120682 = SStrCmpI(a, b, max_len) (stdcall ret 0xc)
    def sstrcmpi(mm, ab):
        a = r_cstr(mm, mm.r32(ab)).lower()
        b = r_cstr(mm, mm.r32(ab + 4)).lower()
        n = mm.r32(ab + 8)
        a, b = a[:n], b[:n]
        return (3, 0 if a == b else (1 if a > b else 0xFFFFFFFF))

    m.add_func_hook(0x6F120682, sstrcmpi)
    def sstrcopy(mm, ab):
        dst, src = mm.r32(ab), mm.r32(ab + 4)
        b = r_cstr(mm, src).encode("ascii") + b"\0"
        mm.w(dst, b)
        return (3, len(b) - 1)
    m.add_func_hook(0x6F120634, sstrcopy)
    dood_log = []
    # 0x6f75d080(this=ecx, rec, enable) -> ret 8; 0x6f757e20 动画槽分配
    m.add_func_hook(0x6F75D080, lambda mm, ab: (dood_log.append(("sound", mm.r32(ab), mm.r32(ab + 4))), (2, 0))[-1])
    m.add_func_hook(0x6F757E20, lambda mm, ab: (0, 0))
    # 构 CDoodads 管理器 + 1 条 0x188B 装饰物记录 + [dmgr+0x148] 动画槽池
    dmgr = m.alloc(0x180)
    drec = m.alloc(0x200)
    anim_pool = m.alloc(0x400)
    m.w32(dmgr + 0x14, drec)
    m.w32(dmgr + 0x148, anim_pool)
    m.w32(drec + 0x84, 0)
    m.w32(drec + 0x58, 0)

    for idx, (cmd, check_fn, desc) in enumerate([
        ("soundon", lambda: dood_log == [("sound", drec, 1)], "soundon -> enable=1"),
        ("soundoff", lambda: dood_log == [("sound", drec, 0)], "soundoff -> enable=0"),
        ("hide", lambda: (m.r32(drec + 0x84) & 0x08000000) != 0, "hide -> set bit27"),
        ("show", lambda: (m.r32(drec + 0x84) & 0x08000000) == 0, "show -> clear bit27"),
        ("death alternate", lambda: ("sound", drec, 0) in dood_log and m.r32(drec + 0x150) == 5, "death prefix -> soundoff & state=5"),
        ("stand", lambda: ("sound", drec, 1) in dood_log and r_cstr(m, anim_pool + 8) == "stand", "normal anim -> soundon & pool copy"),
    ], 1):
        dood_log.clear()
        s_ptr = w_cstr(m, cmd)
        # CDoodad_SetAnim(this=dmgr, idx=0, animStr=s_ptr, animRandom=1, pad=0) -> ret 0x10
        m.call(0x6F75C6D0, args=(0, s_ptr, 1, 0), ecx=dmgr)
        add(f"Q2-F{idx}", check_fn(), f"CDoodad_SetAnim('{cmd}') -> flags=0x{m.r32(drec + 0x84):x} log={dood_log}")

    # --- Q2-G: GetTriggeringTrackable (0x6f1e5e90) & GetTriggerDestructable (0x6f1e5d30) ---
    cur_ev = {"eid": 0, "obj": 0, "dest_h": 0}
    m.add_func_hook(0x6F1E5D90, lambda mm, ab: (0, cur_ev["eid"]))
    m.add_func_hook(0x6F1E5DB0, lambda mm, ab: (0, cur_ev["obj"]))
    m.add_func_hook(0x6F1C3200, lambda mm, ab: (0, 0xCAFE0000))
    m.add_func_hook(0x6F2651D0, lambda mm, ab: (2, mm.r32(ab)))
    m.add_func_hook(0x6F1E5E30, lambda mm, ab: (0, cur_ev["dest_h"]))
    ev_buf = m.alloc(0x60)
    m.w32(ev_buf + 0x34, 0x200077)
    cur_ev["obj"] = ev_buf
    for idx, (eid, exp) in enumerate([(6, 0), (7, 0x200077), (8, 0x200077), (9, 0)], 1):
        cur_ev["eid"] = eid
        eax, _ = m.call(0x6F1E5E90, args=())
        add(f"Q2-G{idx}", eax == exp, f"GetTriggeringTrackable(event_id={eid}) -> 0x{eax:x} (exp=0x{exp:x})")

    # GetTriggerDestructable 0x6f1e5d30: 调 0x6f1e5e30 取句柄 id, 再经 0x6f1cefd0 验证存活 + neg/sbb/and
    cur_ev["dest_h"] = 0x100001
    eax_ok, _ = m.call(0x6F1E5D30, args=())
    cur_ev["dest_h"] = 0x999999
    eax_dead_h, _ = m.call(0x6F1E5D30, args=())
    add("Q2-G5", eax_ok == 0x100001 and eax_dead_h == 0,
        f"GetTriggerDestructable: alive->0x{eax_ok:x}, dead->0x{eax_dead_h:x}")

    return rows


def run_q3(dll_path):
    m = Machine(dll_path)
    m.install_msvcr_math()
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    rows = []

    def add(vec_id, ok, detail):
        rows.append((vec_id, ok, detail))

    # --- Q3-A: SndDef_ctor (0x6f318790) & Snd_FadeRates (0x6f31fe20) ---
    sdef = m.alloc(0x100)
    m.call(0x6F318790, args=(), ecx=sdef)
    def_ok = (
        m.r32(sdef + 0x2C) == 127
        and abs(m.rf(sdef + 0x30) - 1.0) < 1e-6
        and m.rf(sdef + 0x34) == 0.0
        and m.r32(sdef + 0x38) == 100
        and m.r32(sdef + 0x3C) == 0
        and m.r32(sdef + 0x40) == 0
        and abs(m.rf(sdef + 0x44) - 1000.0) < 1e-4
        and abs(m.rf(sdef + 0x48) - 10000.0) < 1e-4
        and abs(m.rf(sdef + 0x4C) - 1000.0) < 1e-4
        and abs(m.rf(sdef + 0x50) - 1000000.0) < 1e-2
        and m.r32(sdef + 0x5C) == 127
        and m.r32(sdef + 0x70) == 0xFFFFFFFF
    )
    add("Q3-A1", def_ok,
        f"SndDef_ctor: vol={m.r32(sdef+0x2c)} pitch={m.rf(sdef+0x30)} prio={m.r32(sdef+0x38)} min={m.rf(sdef+0x44)} max={m.rf(sdef+0x48)} cut={m.rf(sdef+0x4c)} cutSq={m.rf(sdef+0x50)} coneVol={m.r32(sdef+0x5c)} lastVar=0x{m.r32(sdef+0x70):x}")

    p_fi, p_fo = m.alloc(4), m.alloc(4)
    for idx, (fi, fo, efi, efo) in enumerate([
        (0, 0, 1, 1),
        (1, 1, 1, 1),
        (10, 25, 10, 25),
        (0xFFFFFFFB, 0, 0xFFFFFFFB, 1),  # -5 unsigned > 1 -> kept!
    ], 2):
        m.w32(p_fi, fi); m.w32(p_fo, fo)
        m.call(0x6F31FE20, args=(), ecx=p_fi, edx=p_fo)
        gfi, gfo = m.r32(p_fi), m.r32(p_fo)
        add(f"Q3-A{idx}", gfi == efi and gfo == efo, f"Snd_FadeRates({fi:#x},{fo:#x}) -> ({gfi:#x},{gfo:#x})")

    # --- Q3-B: Snd_FlagsConvert (0x6f3229f0): bit0..6 -> <<1 (0x2..0x80), bit7->0x400, bit8->0x800, bit9->&~0x2000, bit15->0x8000, bit19->0x20000 ---
    for idx, (fl, exp) in enumerate([
        (0x0, 0x2000),
        (0x1, 0x2002),      # bit0 -> 0x2
        (0x2, 0x2004),      # bit1 -> 0x4
        (0x8, 0x2010),      # bit3 -> 0x10
        (0x200, 0x0000),    # bit9 clears default 0x2000
        (0x1000, 0x2000),   # RANDOMPITCH does not touch Miles flags
        (0x8828B, 0x28416), # bit0|1|3|7|9|15|19 -> (0x2|0x4|0x10|0x400|0x8000|0x20000) & ~0x2000
    ], 1):
        eax, _ = m.call(0x6F3229F0, args=(), ecx=fl)
        add(f"Q3-B{idx}", eax == exp, f"Snd_FlagsConvert(0x{fl:x}) -> 0x{eax:x} (exp=0x{exp:x})")

    # --- Q3-C: 四大创建桥旗标分派 0x6f21a720 / 0x6f21a820 / 0x6f21a980 ---
    create_log = []
    # SoundMgr_CreateSound 0x6f339670: fastcall(ecx=name, edx=0, stack: loop, is3D, fadeIn, fadeOut, flags, extra) -> ret 0x18
    m.add_func_hook(0x6F339670, lambda mm, ab: (
        create_log.append((
            r_cstr(mm, mm.mu.reg_read(xr.UC_X86_REG_ECX)) if mm.mu.reg_read(xr.UC_X86_REG_ECX) else None,
            mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8), mm.r32(ab + 12), mm.r32(ab + 16),
            r_cstr(mm, mm.r32(ab + 20)) if mm.r32(ab + 20) else None,
        )),
        (6, 0x55550000 + len(create_log)),
    )[-1])
    m.add_func_hook(0x6F04F1A0, lambda mm, ab: (0, 0))
    csnd = m.alloc(0x40)
    s_fn = w_cstr(m, "Sound\\Test.wav")
    s_lbl = w_cstr(m, "FootmanYes1")
    s_eax = w_cstr(m, "DefaultEAXON")
    s_empty = w_cstr(m, "")

    for idx, (entry, args, exp_flags, desc) in enumerate([
        (0x6F21A720, (s_fn, 0, 1, 0, 10, 10, s_eax), 0x0001, "CreateSound(stopOut=0,eax)"),
        (0x6F21A720, (s_fn, 1, 1, 1, 10, 10, s_eax), 0x0101, "CreateSound(stopOut=1,eax)"),
        (0x6F21A720, (s_lbl, 0, 0, 0, 10, 10, 0), 0x0000, "CreateSoundFromLabel(stopOut=0)"),
        (0x6F21A720, (s_lbl, 0, 1, 1, 10, 10, 0), 0x0100, "CreateSoundFromLabel(stopOut=1)"),
        (0x6F21A820, (s_fn, 0, 1, 1, 10, 10, s_lbl), 0x1101, "CreateFilenameWithLabel(lbl,stopOut=1)"),
        (0x6F21A820, (s_fn, 0, 0, 0, 10, 10, s_empty), 0x0000, "CreateFilenameWithLabel(empty lbl fallback)"),
    ], 1):
        create_log.clear()
        m.w32(csnd + 0x24, 0)
        m.call(entry, args=args, ecx=csnd)
        got_fl = create_log[0][5]
        add(f"Q3-C{idx}", got_fl == exp_flags, f"{desc} -> flags=0x{got_fl:x} (exp=0x{exp_flags:x})")

    # CreateMIDISound (0x6f21a980: args label, fadeIn, fadeOut)
    create_log.clear()
    m.w32(csnd + 0x24, 0)
    m.call(0x6F21A980, args=(s_lbl, 20, 30), ecx=csnd)
    add("Q3-C7", create_log[0][1] == 1 and create_log[0][2] == 0 and create_log[0][3] == 20 and create_log[0][4] == 30,
        f"CreateMIDISound -> loop={create_log[0][1]} is3D={create_log[0][2]} fade=({create_log[0][3]},{create_log[0][4]})")

    # --- Q3-D: CSoundInternal 属性 setter 与独占门 [+0x13c] ---
    snd = m.alloc(0x200)
    m.w32(snd + 0x138, sdef)  # CSoundInternal +0x138 = SndDef*
    m.w32(snd + 0x13C, 1)     # 独占 SndDef
    m.w32(csnd + 0x24, snd)

    # SetSoundChannel (0x6f33cf80 fastcall(ecx=snd, edx=ch))
    for idx, (own, ch, exp_ch) in enumerate([
        (1, 5, 5),
        (1, 15, 15),
        (1, 16, 15),          # >15 拒写，保持 15
        (1, 0xFFFFFFFF, 15),  # -1 无符号 >15 拒写
        (0, 2, 15),           # 共享 SndDef 拒写
    ], 1):
        m.w32(snd + 0x13C, own)
        m.call(0x6F33CF80, args=(), ecx=snd, edx=ch)
        got = m.r32(sdef + 0x3C)
        add(f"Q3-D{idx}", got == exp_ch, f"SetSoundChannel(own={own},ch={ch:#x}) -> +0x3c={got} (exp={exp_ch})")

    # SetSoundDistanceCutoff (CSound::SetDistanceCutoff 0x6f22b4c0 -> 0x6f33cd90)
    m.w32(snd + 0x13C, 1)
    m.call(0x6F22B4C0, args=(f32u(2500.0),), ecx=csnd)
    c_val, c_sq = m.rf(sdef + 0x4C), m.rf(sdef + 0x50)
    m.w32(snd + 0x13C, 0)
    m.call(0x6F22B4C0, args=(f32u(999.0),), ecx=csnd)
    c_val_shared = m.rf(sdef + 0x4C)
    add("Q3-D6", abs(c_val - 2500.0) < 1e-3 and abs(c_sq - 6250000.0) < 1.0 and abs(c_val_shared - 2500.0) < 1e-3,
        f"SetSoundDistanceCutoff: own->({c_val},{c_sq}), shared-ignored->{c_val_shared}")

    # SetSoundDistances (CSound::SetDistances 0x6f22b4e0 -> 0x6f33cd90 -> CSoundInternal +0x140|=1, +0x144/+0x148)
    m.add_func_hook(0x6F1455A0, lambda mm, ab: (2, 0))
    m.w32(snd + 0x13C, 1)
    m.w32(snd + 0x140, 0)
    m.call(0x6F22B4E0, args=(f32u(600.0), f32u(4800.0)), ecx=csnd)
    add("Q3-D7", (m.r32(snd + 0x140) & 1) == 1 and abs(m.rf(snd + 0x144) - 600.0) < 1e-4 and abs(m.rf(snd + 0x148) - 4800.0) < 1e-4,
        f"SetSoundDistances -> dirty=0x{m.r32(snd+0x140):x} min={m.rf(snd+0x144)} max={m.rf(snd+0x148)}")

    # SoundMgr_SetPosOrientVel (0x6f33d080: ecx=snd, edx=pos*, stack: orient*, vel*)
    m.add_func_hook(0x6F145990, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F145330, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F1459F0, lambda mm, ab: (0, 0))
    fake_unit = m.alloc(0x20)
    m.w32(fake_unit + 4, 2)  # refcount=2 避免触发析构 vtable
    m.w32(snd + 0x134, fake_unit)
    m.w32(snd + 0x140, 0)
    v3_pos, v3_ori, v3_vel = m.alloc(12), m.alloc(12), m.alloc(12)
    m.wf(v3_pos, 10.0, 20.0, 30.0)
    m.wf(v3_ori, 1.0, 0.0, 0.0)
    m.wf(v3_vel, 3.0, 4.0, 5.0)
    m.call(0x6F33D080, args=(v3_ori, v3_vel), ecx=snd, edx=v3_pos)
    add("Q3-D8",
        m.r32(snd + 0x134) == 0 and m.r32(fake_unit + 4) == 1 and m.r32(snd + 0x140) == 0x16
        and abs(m.rf(snd + 0x14C) - 10.0) < 1e-5 and abs(m.rf(snd + 0x158) - 3.0) < 1e-5 and abs(m.rf(snd + 0x170) - 1.0) < 1e-5,
        f"SetPosOrientVel -> detached(ref={m.r32(fake_unit+4)}) dirty=0x{m.r32(snd+0x140):x} pos0={m.rf(snd+0x14c)} vel0={m.rf(snd+0x158)} ori0={m.rf(snd+0x170)}")

    # --- Q3-E: 音量与音高真字节怪癖核验 ---
    # VolClampOrMap_16df10: 填曲线表 0x6fbe3810[i] = i*10+1
    for i in range(128):
        m.w32(0x6FBE3810 + i * 4, i * 10 + 1)
    m.w32(0x6FBE3A24, 1)  # 线性模式
    v_lin, _ = m.call(0x6F16DF10, args=(), ecx=200)
    m.w32(0x6FBE3A24, 0)  # 曲线查表模式
    v_0, _ = m.call(0x6F16DF10, args=(), ecx=0)
    v_64, _ = m.call(0x6F16DF10, args=(), ecx=64)
    v_200, _ = m.call(0x6F16DF10, args=(), ecx=200)
    v_neg, _ = m.call(0x6F16DF10, args=(), ecx=0xFFFFFFFF)
    add("Q3-E1", v_lin == 200 and v_0 == 1 and v_64 == 641 and v_200 == 1271 and v_neg == 1271,
        f"VolClampOrMap: lin(200)={v_lin}, tbl(0)={v_0}, tbl(64)={v_64}, tbl(200)={v_200}, tbl(-1)={v_neg}")

    # SetMusicVolume (0x6f33cd60): 无符号夹 127 写 0x6fb694a0
    m.w32(0x6FBE5B54, 0)  # 无当前音乐播放指针，只测夹取和写全局
    m.w32(0x6FBE5B60, 0)
    for idx, (vol_in, exp_v) in enumerate([(80, 80), (200, 127), (0xFFFFFFFF, 127)], 2):
        m.call(0x6F33CD60, args=(), ecx=vol_in)
        got = m.r32(0x6FB694A0)
        add(f"Q3-E{idx}", got == exp_v, f"SetMusicVolume({vol_in:#x}) -> [0x6fb694a0]={got} (exp={exp_v})")

    # SndChan_SetVol (0x6f173cb0): 主开关 + 音量组 + 3D 距离衰减 1.5^(d/min-1) + Miles 3D 回调
    miles_vol_calls = []
    # 拦截 Mss32 IAT 槽 (0x6f94ea2c 等为 Mss32 导入，直接勾 set_import)
    for dll, name, iat_va, stub_addr in m.imports:
        if dll.lower() == "mss32.dll":
            def mk(nm):
                def _impl(mm, ab):
                    if "set_3D_sample_volume" in nm or "set_sample_volume" in nm or "set_stream_volume" in nm or "set_sequence_volume" in nm:
                        miles_vol_calls.append((nm, mm.r32(ab), mm.r32(ab + 4)))
                        return (2, 0)
                    if "sample_playback_rate" in nm and "set_" not in nm:
                        return (1, 44100)
                    if "stream_playback_rate" in nm and "set_" not in nm:
                        return (1, 44100)
                    if "set_sample_playback_rate" in nm or "set_stream_playback_rate" in nm or "set_3D_sample_playback_rate" in nm:
                        miles_vol_calls.append((nm, mm.r32(ab), mm.r32(ab + 4)))
                        return (2, 0)
                    return (1, 0)
                return _impl
            m.set_import((dll, name), mk(name))
    # 构声道表 [0x6fbda538] 与 SndChan 对象
    grp_tbl = m.alloc(0x100)
    m.w32(0x6FBDA538, grp_tbl)
    m.wf(grp_tbl + 0x0C, 0.5)   # channel 0 volume group scale = 0.5
    m.w32(0x6FB66F20, 4)        # master sound enabled
    m.w32(0x6FB66F30, 1)        # device active
    m.wf(0x6FB66F28, 1.0)       # global 3D scale = 1.0
    m.w32(0x6FBE3A24, 1)        # 线性音量便于直接验证衰减后的整数
    chan = m.alloc(0x200)
    m.w32(chan + 0x178, 0)      # channel group 0
    m.w32(chan + 0x15C, 0xCAFE1)  # 3D sample handle
    m.w32(chan + 0x14C, 2)      # type 3D
    m.wf(0x6FBDA938, 0.0, 0.0, 0.0)   # listener pos (0, 0, 0)
    m.wf(chan + 0x1BC, 1000.0)        # minDist = 1000
    m.wf(chan + 0x1C4, 0.0, 3000.0, 0.0)  # source pos (0, 3000, 0) -> dist=3000 -> 1.5^2=2.25 -> floor(100/2.25)=44
    # 0x6f173cb0(ecx=chan, stack: vol=128, force=1, flag2=0) -> ret 0xc
    # 128 * 0.5 = 64 -> * 1.0 = 64 -> * 44 / 100 = 28
    miles_vol_calls.clear()
    m.call(0x6F173CB0, args=(128, 1, 0), ecx=chan)
    # 主开关关闭 -> 0
    m.w32(0x6FB66F20, 0)
    m.call(0x6F173CB0, args=(128, 1, 0), ecx=chan)
    m.w32(0x6FB66F20, 4)
    got_v1 = miles_vol_calls[0][2] if len(miles_vol_calls) >= 1 else -1
    got_v2 = miles_vol_calls[1][2] if len(miles_vol_calls) >= 2 else -1
    add("Q3-E5", got_v1 == 28 and got_v2 == 0,
        f"SndChan_SetVol: 128*0.5*floor(100/1.5^2)/100 -> {got_v1} (exp=28), muted->{got_v2} (exp=0)")

    # SndChan_SetPitch (0x6f173940): 0.0f no-op / 1.0f no-op 怪癖 / 0.0001f->0.001f / 1.5f 应用+缓存
    # 设 stream 路径 ([+0x174]=1, [+0x164]=0xBEEF1) 以触发 Mss32 stream_playback_rate
    m.w32(chan + 0x174, 1)
    m.w32(chan + 0x164, 0xBEEF1)
    m.wf(chan + 0x1B0, 0.0)
    m.wf(chan + 0x1B4, 0.0)
    # E6: pitch=1.0f 早退 no-op!
    miles_vol_calls.clear()
    m.call(0x6F173940, args=(f32u(1.0),), ecx=chan)
    add("Q3-E6", len(miles_vol_calls) == 0 and m.rf(chan + 0x1B0) == 0.0,
        f"SndChan_SetPitch(1.0f) -> NO-OP quirk confirmed! calls={len(miles_vol_calls)} +0x1b0={m.rf(chan+0x1b0)}")
    # E7: pitch=0.0001f -> 夹 0.001f, rate = trunc(44100 * 0.001) = 44
    miles_vol_calls.clear()
    m.call(0x6F173940, args=(f32u(0.0001),), ecx=chan)
    add("Q3-E7", abs(m.rf(chan + 0x1B0) - 0.001) < 1e-6 and len(miles_vol_calls) == 1 and miles_vol_calls[0][2] == 44,
        f"SndChan_SetPitch(0.0001f) -> clamped={m.rf(chan+0x1b0):.4f} rate={miles_vol_calls[0][2] if miles_vol_calls else -1}")
    # E8: pitch=1.5f -> 66150, 重复调用 1.5f 缓存命中早退
    miles_vol_calls.clear()
    m.call(0x6F173940, args=(f32u(1.5),), ecx=chan)
    c_first = len(miles_vol_calls)
    r_first = miles_vol_calls[0][2] if miles_vol_calls else -1
    m.call(0x6F173940, args=(f32u(1.5),), ecx=chan)
    c_second = len(miles_vol_calls)
    add("Q3-E8", c_first == 1 and r_first == 66150 and c_second == 1,
        f"SndChan_SetPitch(1.5f) -> rate={r_first} (exp=66150), repeat cached calls={c_second}")

    # SndDef_CalcPitch (0x6f324bd0): 用 11B 包装桩将 x87 ST(0) 落盘到 float scratch
    rng_val = {"v": 0}
    m.add_func_hook(0x6F199400, lambda mm, ab: (0, rng_val["v"]))
    scratch_f = m.alloc(4)
    # call 0x6f324bd0; fstp dword ptr [scratch_f]; ret
    stub_code = m.alloc(32)
    rel = (0x6F324BD0 - (stub_code + 5)) & 0xFFFFFFFF
    m.w(stub_code, b"\xe8" + struct.pack("<I", rel) + b"\xd9\x1d" + struct.pack("<I", scratch_f) + b"\xc3")
    m.wf(sdef + 0x30, 1.2)
    m.wf(sdef + 0x34, 0.25)
    # E9: 无 RANDOMPITCH (0x1000) 直返 1.2
    m.w32(sdef + 0x40, 0)
    m.call(stub_code, args=(), ecx=sdef)
    add("Q3-E9", abs(m.rf(scratch_f) - 1.2) < 1e-6, f"SndDef_CalcPitch(flags=0) -> {m.rf(scratch_f):.6f}")
    # E10: 有 0x1000, rng=0x00400000 (非负, u=1.5f) -> 1.2 + 0.25*(1.5-2.0) = 1.075
    m.w32(sdef + 0x40, 0x1000)
    rng_val["v"] = 0x00400000
    m.call(stub_code, args=(), ecx=sdef)
    p_pos = m.rf(scratch_f)
    # rng=0x80400000 (负, u=1.5f) -> 1.2 + 0.25*(2.0-1.5) = 1.325
    rng_val["v"] = 0x80400000
    m.call(stub_code, args=(), ecx=sdef)
    p_neg = m.rf(scratch_f)
    add("Q3-E10", abs(p_pos - 1.075) < 1e-5 and abs(p_neg - 1.325) < 1e-5,
        f"SndDef_CalcPitch(0x1000): rng+ -> {p_pos:.4f} (exp=1.075), rng- -> {p_neg:.4f} (exp=1.325)")

    # --- Q3-F: 时长缓存 / ClearMapMusic / VolumeGroup / AbilitySound / TriggerWaitForSound ---
    # CSound_SetDuration (0x6f22bba0) & CSound_GetDuration (0x6f2155a0 -> 0x6f339d50)
    m.add_func_hook(0x6F339D50, lambda mm, ab: (0, 4567))
    m.w32(csnd + 0x24, snd)
    m.w32(csnd + 0x2C, 0)
    m.w32(csnd + 0x30, 0)
    dur_q, _ = m.call(0x6F2155A0, args=(), ecx=csnd)
    fl_after_q = m.r32(csnd + 0x2C)
    m.call(0x6F22BBA0, args=(3200, 0), ecx=csnd)
    dur_set, _ = m.call(0x6F2155A0, args=(), ecx=csnd)
    add("Q3-F1", dur_q == 4567 and (fl_after_q & 3) == 3 and dur_set == 3200 and (m.r32(csnd + 0x2C) & 1) == 1,
        f"CSound Duration: query->{dur_q}(fl=0x{fl_after_q:x}), set(3200)->{dur_set}(fl=0x{m.r32(csnd+0x2c):x})")

    # ClearMapMusic (0x6f339530 -> 0x6f320590, byte [0x6fb69510]=0, dword [0x6fbe5d80]=-1)
    m.add_func_hook(0x6F320590, lambda mm, ab: (0, 0))
    m.w32(0x6FB69510, 0x31323334)
    m.w32(0x6FBE5D80, 3)
    m.call(0x6F339530, args=())
    add("Q3-F2", m.r32(0x6FBE5D80) == 0xFFFFFFFF and (m.r32(0x6FB69510) & 0xFF) == 0,
        f"ClearMapMusic -> idx=0x{m.r32(0x6fbe5d80):x}, buf0=0x{m.r32(0x6fb69510)&0xff:x}")

    # VolumeGroupSetVolume (0x6f33d330) & VolumeGroupReset (0x6f33c310)
    m.add_func_hook(0x6F154D30, lambda mm, ab: (0, 77777))
    for g in range(8):
        m.wf(0x6FBE6230 + g * 4, 1.0)
        m.w32(0x6FBE6250 + g * 0x14, 0)
    m.wf(0x6FBE6230 + 3 * 4, 0.8)
    m.call(0x6F33D330, args=(f32u(0.25),), ecx=3, edx=1000)
    b3 = 0x6FBE6250 + 3 * 0x14
    add("Q3-F3",
        m.r32(b3) == 1 and abs(m.rf(b3 + 4) - 0.8) < 1e-6 and abs(m.rf(b3 + 8) - 0.25) < 1e-6
        and m.r32(b3 + 12) == 77777 and m.r32(b3 + 16) == 1000,
        f"VolumeGroupSetVolume(3,0.25) -> active={m.r32(b3)} start={m.rf(b3+4):.2f} tgt={m.rf(b3+8):.2f} t={m.r32(b3+12)} dur={m.r32(b3+16)}")

    # VolumeGroupReset: 仅 group 3 被置为目标 1.0f，其余 7 组保持 active==0
    m.call(0x6F33C310, args=())
    actives = [m.r32(0x6FBE6250 + g * 0x14) for g in range(8)]
    add("Q3-F4", actives == [0, 0, 0, 1, 0, 0, 0, 0] and abs(m.rf(b3 + 8) - 1.0) < 1e-6,
        f"VolumeGroupReset -> actives={actives} grp3_tgt={m.rf(b3+8):.2f}")

    # GetAbilitySoundById (0x6f1e1630): soundType==1 -> 0x6f323d30 (effectSoundLooped), else -> 0x6f323d10 (effectSound)
    abil_calls = []
    m.add_func_hook(0x6F323D10, lambda mm, ab: (abil_calls.append(("effectSound", mm.mu.reg_read(xr.UC_X86_REG_ECX))), (0, s_lbl))[-1])
    m.add_func_hook(0x6F323D30, lambda mm, ab: (abil_calls.append(("effectSoundLooped", mm.mu.reg_read(xr.UC_X86_REG_ECX))), (0, s_eax))[-1])
    m.add_func_hook(0x6F1DA520, lambda mm, ab: (0, mm.mu.reg_read(xr.UC_X86_REG_ECX)))  # NewJassString passthrough
    for idx, (st, exp_col) in enumerate([(0, "effectSound"), (1, "effectSoundLooped"), (2, "effectSound")], 5):
        abil_calls.clear()
        m.call(0x6F1E1630, args=(0x4148627A, st))  # 'AHbz'
        add(f"Q3-F{idx}", abil_calls == [(exp_col, 0x4148627A)],
            f"GetAbilitySoundById('AHbz',soundType={st}) -> {abil_calls[0][0]}")

    # TriggerWaitForSound (0x6f7e3b90): fastcall(ecx=offset_f32*, edx=sound), 调 0x6f04efb0(5) 取栈顶帧写 +0x34=1,+0x38=snd,+0x40=*off
    vm_tbl = m.alloc(0x40)
    frame_arr = m.alloc(0x20)
    frame = m.alloc(0x80)
    m.w32(frame_arr + 0, frame)
    m.w32(vm_tbl + 0x0C, frame_arr)
    m.w32(vm_tbl + 0x14, 1)  # stack depth = 1 -> frame_arr[0]
    m.add_func_hook(0x6F04EFB0, lambda mm, ab: (0, vm_tbl))
    p_off = m.alloc(4)
    m.wf(p_off, 0.75)
    m.call(0x6F7E3B90, args=(), ecx=p_off, edx=0xCAFE99)
    add("Q3-F8", m.r32(frame + 0x34) == 1 and m.r32(frame + 0x38) == 0xCAFE99 and abs(m.rf(frame + 0x40) - 0.75) < 1e-6,
        f"TriggerWaitForSound -> state={m.r32(frame+0x34)} snd=0x{m.r32(frame+0x38):x} off={m.rf(frame+0x40):.2f}")

    return rows


def main():
    root = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    dll_path = sys.argv[1] if len(sys.argv) > 1 else os.path.join(root, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
    dll_sha = hashlib.sha256(open(dll_path, "rb").read()).hexdigest()
    assert dll_sha == GAME_DLL_SHA256, f"Game.dll SHA-256 mismatch: {dll_sha}"

    q2 = run_q2(dll_path)
    q3 = run_q3(dll_path)

    print("# E-0324 真字节执行摘要（uc_emu32，D1-EV：Q2 可破坏物/装饰物/可跟踪物 ＋ Q3 声音/音乐）")
    print(f"Game.dll sha256={dll_sha}")
    print(f"\n## Q2 真字节向量（共 {len(q2)} 组，要求 >= 25）")
    for vid, ok, msg in q2:
        print(f"  [{'PASS' if ok else 'FAIL'}] {vid}: {msg}")

    print(f"\n## Q3 真字节向量（共 {len(q3)} 组，要求 >= 25）")
    for vid, ok, msg in q3:
        print(f"  [{'PASS' if ok else 'FAIL'}] {vid}: {msg}")

    all_rows = q2 + q3
    n_pass = sum(1 for _, ok, _ in all_rows if ok)
    n_fail = len(all_rows) - n_pass
    print(f"\n-- 真字节执行自检：Q2={len(q2)} 组, Q3={len(q3)} 组, 总计 {n_pass}/{len(all_rows)} PASS (FAIL={n_fail})")
    if n_fail or len(q2) < 25 or len(q3) < 25:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
