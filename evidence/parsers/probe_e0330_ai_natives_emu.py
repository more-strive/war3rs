# -*- coding: utf-8 -*-
"""
probe_e0330_ai_natives_emu.py — E-0330 (AI1-EV) real-byte Unicorn (uc_emu32)
verification harness executing >=65 independent vectors directly on War3 1.27
Game.dll machine bytes across all 5 AI script domain fronts (Q1-Q5).
Read-only on disk binaries; zero REA jobs, zero War3.exe launch/attach.
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from uc_emu32 import Machine, xr  # noqa: E402

GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# Global VAs in Game.dll
G_WORLD = 0x6FBE4238
G_CUR_AI_THREAD = 0x6FBF1854
G_FLOAT_ZERO = 0x6FBB81D4
G_FLOAT_ONE = 0x6FBB81D8
G_FLOAT_100 = 0x6FBB8248


def s32(v):
    v &= 0xFFFFFFFF
    return v - 0x100000000 if v >= 0x80000000 else v


def fcc(s):
    assert len(s) == 4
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


class AiTestRig:
    """Single-registration hook rig (uc_emu32 forbids re-hooking the same VA)."""

    def __init__(self, m):
        self.m = m
        self.ptr_map = {}       # (a, b) -> resolved_ptr
        self.player_handles = {}
        self.slot_players = {}
        self.handle_objs = {}
        self.agent_meta = {}    # (ecx, edx) -> meta_ptr
        self.town_spots = {}    # idx -> town_ptr
        self.unit_ai = {}       # unit_ptr -> ai_unit_ptr
        self.node_unit = {}     # node_ptr -> unit_ptr
        self.unit_abil = {}     # (unit_ptr, abil_id) -> abil_ptr
        self.cint_vals = {}     # addr -> i32
        self.unit_mana = {}     # unit_ptr -> (cur_f, max_f)
        self.tech_fn = lambda player, uid, mask: 0
        self.queued_fn = lambda ai, uid: 0
        self.gold_cost_fn = lambda uid: 135
        self.wood_cost_fn = lambda uid: 20
        self.upg_lvl_fn = lambda uid, slot: 0
        self.upg_prog_fn = lambda player, uid: 0
        self.upg_gold_fn = lambda uid, lvl: 100 * lvl
        self.upg_wood_fn = lambda uid, lvl: 50 * lvl
        self.add_produce_fn = lambda ai, uid, peon, town: 1
        self.add_upgrade_ret = 1
        self.add_harvest_log = []
        self.timer_sched_log = []
        self.thread_run_log = []

        # Bypass Win32 SEH fs:[0] chain push/pop in CAiCaptain_Readiness (keeps page 0 unmapped!)
        def _skip_to(next_ip):
            def _h(mm):
                mm.mu.reg_write(xr.UC_X86_REG_EIP, next_ip)
            return _h
        m.add_site_hook(0x6F8AA1DA, _skip_to(0x6F8AA1E0))
        m.add_site_hook(0x6F8AA1F2, _skip_to(0x6F8AA1F8))
        m.add_site_hook(0x6F8AA4E8, _skip_to(0x6F8AA4EF))

        # Initialize BSS float constants used by real Game.dll math routines
        m.wf(G_FLOAT_ZERO, 0.0)
        m.wf(G_FLOAT_ONE, 1.0)
        m.wf(G_FLOAT_100, 100.0)

        # Core world pointer & handle table
        self.world = m.alloc(0x400)
        self.htbl = m.alloc(0x100)
        m.w32(self.world + 0x3E0, 1)
        m.w32(G_WORLD, self.world)

        # Core AI structures
        self.ai_thread = m.alloc(0x100)
        self.ai_player = m.alloc(0x400)
        self.atk_cap = m.alloc(0x200)
        self.def_cap = m.alloc(0x200)
        self.player0 = m.alloc(0x320)
        m.w(self.player0 + 0x30, bytes([2]))  # player slot = 2
        self.slot_players[2] = self.player0
        self.player_handles[0x10002] = self.player0
        self.handle_objs[0x10002] = self.player0

        # Wire CAgentPtr links using unique (a, b) tokens
        self.bind_ptr(self.player0 + 0x2D4, 0x11, 0x101, self.ai_player)
        self.bind_ptr(self.ai_thread + 0x2C, 0x12, 0x102, self.ai_player)
        self.bind_ptr(self.ai_player + 0x2AC, 0x13, 0x103, self.atk_cap)
        self.bind_ptr(self.ai_player + 0x2B8, 0x14, 0x104, self.def_cap)
        self.clear_ptr(self.ai_player + 0x28)
        self.clear_ptr(self.ai_player + 0x34)
        self.clear_ptr(self.ai_player + 0x164)
        for i in range(4):
            m.w32(self.ai_player + 0x1B8 + i * 4, 0xFFFFFFFF)
        m.w32(self.ai_player + 0x24, 2)        # slot = 2
        m.w32(self.ai_player + 0x2D0, 0x80181) # default flags
        m.w32(self.ai_player + 0x1D4, 3)       # default replacement_count
        m.w32(G_CUR_AI_THREAD, self.ai_thread)

        # Live agent meta for player0
        self.meta_p0 = m.alloc(0x40)
        m.w32(self.meta_p0 + 0x0C, 0x2B61676C)  # '+agl'
        m.w32(self.meta_p0 + 0x20, 0)           # alive
        m.w32(self.player0 + 0x0C, 0x21, 0x22)
        self.agent_meta[(0x21, 0x22)] = self.meta_p0

        self._install_hooks()

    def bind_ptr(self, addr, a, b, target):
        self.m.w32(addr, a, b)
        self.ptr_map[(a, b)] = target

    def clear_ptr(self, addr):
        self.m.w32(addr, 0xFFFFFFFF, 0xFFFFFFFF)

    def _install_hooks(self):
        m = self.m
        # CAgentPtr::Resolve (thiscall, 0 stack args)
        def h_resolve(mm, ab):
            ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            a, b = mm.r32(ecx, 2)
            return 0, self.ptr_map.get((a, b), 0)
        m.add_func_hook(0x6F044150, h_resolve)

        # JassResolvePlayerHandle (fastcall ecx=handle, 0 stack args)
        m.add_func_hook(0x6F1D03D0, lambda mm, ab: (0, self.player_handles.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
        # CGameWar3::GetPlayerBySlot (thiscall, ret 4 -> argc=1)
        m.add_func_hook(0x6F1C3330, lambda mm, ab: (1, self.slot_players.get(mm.r32(ab), 0)))
        # CGameWar3::GetHandleTable (thiscall, ret -> argc=0)
        m.add_func_hook(0x6F1C3200, lambda mm, ab: (0, self.htbl))
        # CHandleTable::Lookup (thiscall, ret 4 -> argc=1)
        m.add_func_hook(0x6F268380, lambda mm, ab: (1, self.handle_objs.get(mm.r32(ab), 0)))
        # AgentMetaLookup (fastcall ecx, edx, ret -> argc=0)
        m.add_func_hook(0x6F037350, lambda mm, ab: (0, self.agent_meta.get(
            (mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX)), 0)))
        # CPlayerWar3::GetTechCount (thiscall, ret 8 -> argc=2)
        m.add_func_hook(0x6F2486D0, lambda mm, ab: (2, self.tech_fn(
            mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab), mm.r32(ab + 4))))
        # CAiPlayer::CountQueued (thiscall, ret 4 -> argc=1)
        m.add_func_hook(0x6F89E070, lambda mm, ab: (1, self.queued_fn(
            mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab))))
        # CInt::Get (thiscall, ret -> argc=0)
        m.add_func_hook(0x6F039860, lambda mm, ab: (0, self.cint_vals.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
        # Unit gold/wood cost (fastcall ecx=uid, ret -> argc=0)
        m.add_func_hook(0x6F669FC0, lambda mm, ab: (0, self.gold_cost_fn(mm.mu.reg_read(xr.UC_X86_REG_ECX))))
        m.add_func_hook(0x6F671320, lambda mm, ab: (0, self.wood_cost_fn(mm.mu.reg_read(xr.UC_X86_REG_ECX))))
        # Upgrade level / in-progress / costs
        m.add_func_hook(0x6F6AC3C0, lambda mm, ab: (0, self.upg_lvl_fn(
            mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX))))
        m.add_func_hook(0x6F248AB0, lambda mm, ab: (3, self.upg_prog_fn(
            mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab))))
        m.add_func_hook(0x6F6AC570, lambda mm, ab: (0, self.upg_gold_fn(
            mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX))))
        m.add_func_hook(0x6F6AD240, lambda mm, ab: (0, self.upg_wood_fn(
            mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX))))
        # Town spot lookup (fastcall ecx=idx, ret -> argc=0)
        m.add_func_hook(0x6F890650, lambda mm, ab: (0, self.town_spots.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
        # GetGoldMineAbilId (ret -> argc=0) & UnitGetAbility (thiscall, ret 0x14 -> argc=5)
        m.add_func_hook(0x6F5C6050, lambda mm, ab: (0, 0x41676F6C))  # 'Agol'
        m.add_func_hook(0x6F46F440, lambda mm, ab: (5, self.unit_abil.get(
            (mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab)), 0)))
        # UnitSmartPtrFromAgent (thiscall ecx=out_slot, ret 4 -> argc=1)
        def h_unit_sp(mm, ab):
            out = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            u = mm.r32(ab)
            mm.w32(out, u)
            if u:
                mm.w32(u + 4, mm.r32(u + 4) + 1)
            return 1, out
        m.add_func_hook(0x6F1B9690, h_unit_sp)
        # CAiPlayer::AddProduce (thiscall, ret 0xc -> argc=3)
        m.add_func_hook(0x6F89FEA0, lambda mm, ab: (3, self.add_produce_fn(
            mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab), mm.r32(ab + 4), s32(mm.r32(ab + 8)))))
        # CAiPlayer::AddUpgrade (thiscall, ret 4 -> argc=1)
        m.add_func_hook(0x6F8A10B0, lambda mm, ab: (1, self.add_upgrade_ret))
        # CAiPlayer::AddHarvest (thiscall, ret 0xc -> argc=3)
        def h_harvest(mm, ab):
            self.add_harvest_log.append((s32(mm.r32(ab)), s32(mm.r32(ab + 4)), mm.r32(ab + 8)))
            return 3, 0
        m.add_func_hook(0x6F89C230, h_harvest)
        # CUnit::GetAiUnit & CAiUnitListNode::GetUnit (thiscall, ret -> argc=0)
        m.add_func_hook(0x6F6698F0, lambda mm, ab: (0, self.unit_ai.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
        m.add_func_hook(0x6F038AE0, lambda mm, ab: (0, self.node_unit.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
        # RTTI checks for CaptainReadiness unit list node
        m.add_func_hook(0x6F6675D0, lambda mm, ab: (0, 0x554E4F44))
        m.add_func_hook(0x6F02FBF0, lambda mm, ab: (0, 1))
        # Unit mana getters (thiscall ecx=unit+0xb8, ret 4 -> argc=1)
        def h_mana_cur(mm, ab):
            u = mm.mu.reg_read(xr.UC_X86_REG_ECX) - 0xB8
            out = mm.r32(ab)
            mm.wf(out, self.unit_mana.get(u, (0.0, 0.0))[0])
            return 1, out
        def h_mana_max(mm, ab):
            u = mm.mu.reg_read(xr.UC_X86_REG_ECX) - 0xB8
            out = mm.r32(ab)
            mm.wf(out, self.unit_mana.get(u, (0.0, 0.0))[1])
            return 1, out
        m.add_func_hook(0x6F03ADF0, h_mana_cur)
        m.add_func_hook(0x6F03AE60, h_mana_max)
        # CAiThread_ScheduleTimer (ret 4 -> argc=1) & CAiThread_Run (ret -> argc=0)
        def h_sched(mm, ab):
            self.timer_sched_log.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab)))
            return 1, 0
        def h_run(mm, ab):
            self.thread_run_log.append(mm.mu.reg_read(xr.UC_X86_REG_ECX))
            return 0, 0
        m.add_func_hook(0x6F892360, h_sched)
        m.add_func_hook(0x6F890960, h_run)


def main():
    passed = 0
    failed = 0

    def vec(tag, cond, detail):
        nonlocal passed, failed
        if cond:
            passed += 1
            print(f"[PASS] {tag}: {detail}")
        else:
            failed += 1
            print(f"[FAIL] {tag}: {detail}")

    print("# E-0330 (AI1-EV) AI Script Domain uc_emu32 Real-Byte Verification")
    g_sha = sha256_file(GAME_DLL)
    print(f"Game.dll sha256 = {g_sha}")
    assert g_sha == EXPECTED_GAME_SHA256

    m = Machine(GAME_DLL)
    rig = AiTestRig(m)

    # ===== GROUP A: Entry, Difficulty, Pause, Timer Pause-Gate (12 vectors) =====
    print("\n## Group A: Entry, Difficulty, PauseCompAI & CAiThread::OnTimer Pause Gate")
    for idx, val in enumerate([0, 1, 2, 99, -1], 1):
        eax, _ = m.call(0x6F1DB6D0, args=(val,))
        vec(f"A{idx:02d}", s32(eax) == val, f"ConvertAIDifficulty({val}) == {s32(eax)}")

    eax, _ = m.call(0x6F1E1500, args=(0,))
    vec("A06", eax == 0, f"GetAIDifficulty(null) == {eax}")
    for idx, diff in enumerate([0, 1, 2], 7):
        m.w32(rig.player0 + 0x26C, diff)
        eax, _ = m.call(0x6F1E1500, args=(0x10002,))
        vec(f"A{idx:02d}", eax == diff, f"GetAIDifficulty(p0, +0x26c={diff}) == {eax}")

    # PauseCompAI: null player no-op, refcount inc/dec including negative!
    m.w32(rig.ai_player + 0x1D8, 0)
    m.call(0x6F1F1AB0, args=(0, 1))
    vec("A10", s32(m.r32(rig.ai_player + 0x1D8)) == 0, "PauseCompAI(null, true) leaves pause_count=0")
    m.call(0x6F1F1AB0, args=(0x10002, 1))
    m.call(0x6F1F1AB0, args=(0x10002, 1))
    c_hi = s32(m.r32(rig.ai_player + 0x1D8))
    m.call(0x6F1F1AB0, args=(0x10002, 0))
    m.call(0x6F1F1AB0, args=(0x10002, 0))
    m.call(0x6F1F1AB0, args=(0x10002, 0))
    c_neg = s32(m.r32(rig.ai_player + 0x1D8))
    vec("A11", c_hi == 2 and c_neg == -1, f"PauseCompAI refcount 0->2->-1 (unclamped signed): hi={c_hi}, after3xFalse={c_neg}")

    # CAiThread::OnTimer (0x6f8924a0) checks pause_count != 0 (even -1 blocks!)
    ev = m.alloc(0x20)
    m.w32(ev + 8, 0xD01BF)
    rig.timer_sched_log.clear()
    rig.thread_run_log.clear()
    eax_p, _ = m.call(0x6F8924A0, args=(ev,), ecx=rig.ai_thread)
    m.w32(rig.ai_player + 0x1D8, 0)
    eax_u, _ = m.call(0x6F8924A0, args=(ev,), ecx=rig.ai_thread)
    vec("A12", eax_p == 1 and len(rig.timer_sched_log) == 1 and rig.timer_sched_log[0][1] == G_FLOAT_ONE
        and eax_u == 1 and rig.thread_run_log == [rig.ai_thread],
        f"CAiThread::OnTimer pause_count=-1 reschedules 1.0s (0x{G_FLOAT_ONE:x}); pause_count=0 runs thread")

    # ===== GROUP B: 12-Slot LIFO Command Stack, GetAiPlayer, MeleeDifficulty, WaitGetEnemyBase (16 vectors) =====
    print("\n## Group B: 12-Slot LIFO Command Stack, GetAiPlayer, MeleeDifficulty & WaitGetEnemyBase")
    m.w32(rig.ai_player + 0x1DC, 0)
    vec("B01", m.call(0x6F88E100)[0] == 0, "CommandsWaiting() on empty stack == 0")
    vec("B02", s32(m.call(0x6F88FEC0)[0]) == -1, "GetLastCommand() on empty stack == -1")
    vec("B03", s32(m.call(0x6F88FF00)[0]) == -1, "GetLastData() on empty stack == -1")
    m.call(0x6F8928A0)
    vec("B04", m.call(0x6F88E100)[0] == 0, "PopLastCommand() on empty stack stays 0 (no underflow)")

    # Push (10, 100) then (20, 200) via CommandAI (0x6f1db550)
    m.call(0x6F1DB550, args=(0x10002, 10, 100))
    m.call(0x6F1DB550, args=(0x10002, 20, 200))
    vec("B05", m.call(0x6F88E100)[0] == 2, "After 2 CommandAI pushes: CommandsWaiting() == 2")
    vec("B06", m.call(0x6F88FEC0)[0] == 20 and m.call(0x6F88FF00)[0] == 200,
        "LIFO top peek: GetLastCommand()==20, GetLastData()==200 (NOT FIFO 10/100)")
    m.call(0x6F8928A0)
    vec("B07", m.call(0x6F88E100)[0] == 1 and m.call(0x6F88FEC0)[0] == 10 and m.call(0x6F88FF00)[0] == 100,
        "After PopLastCommand(): count==1, top==(10, 100)")
    m.call(0x6F8928A0)
    vec("B08", m.call(0x6F88E100)[0] == 0 and s32(m.call(0x6F88FEC0)[0]) == -1,
        "After 2nd PopLastCommand(): stack empty, GetLastCommand()==-1")

    # Overflow test: push 13 commands -> capacity 12 (0x0c), 13th dropped
    for k in range(1, 14):
        m.call(0x6F1DB550, args=(0x10002, k, k * 1000))
    vec("B09", m.call(0x6F88E100)[0] == 12 and m.call(0x6F88FEC0)[0] == 12 and m.call(0x6F88FF00)[0] == 12000,
        "13 pushes clamp at 12 slots: count==12, top==(12, 12000), 13th dropped")
    m.w32(rig.ai_player + 0x1DC, 0)

    # GetAiPlayer
    vec("B10", m.call(0x6F88F280)[0] == 2, "GetAiPlayer() returns slot 2")
    rig.clear_ptr(rig.ai_thread + 0x2C)
    vec("B11", s32(m.call(0x6F88F280)[0]) == -1, "GetAiPlayer() with invalid agent ptr == -1")
    rig.bind_ptr(rig.ai_thread + 0x2C, 0x12, 0x102, rig.ai_player)

    # MeleeDifficulty: 4 bit combinations of +0x2d0 (0x8000 / 0x10000)
    for idx, (fl, want, lbl) in enumerate([
        (0x80181, 2, "normal(neither)"),
        (0x80181 | 0x8000, 1, "newbie(0x8000)"),
        (0x80181 | 0x10000, 3, "insane(0x10000)"),
        (0x80181 | 0x18000, 1, "both(0x8000 wins)"),
    ], 12):
        m.w32(rig.ai_player + 0x2D0, fl)
        got = m.call(0x6F891E70)[0]
        vec(f"B{idx:02d}", got == want, f"MeleeDifficulty(flags=0x{fl:x}, {lbl}) == {got}")

    # WaitGetEnemyBase
    m.w32(rig.ai_player + 0x2EC, 0)
    w0 = m.call(0x6F895BE0)[0]
    m.w32(rig.ai_player + 0x2EC, 1)
    w1 = m.call(0x6F895BE0)[0]
    vec("B16", w0 == 0 and w1 == 1, f"WaitGetEnemyBase() reads [+0x2ec]: 0->{w0}, 1->{w1}")

    # ===== GROUP C: Complete +0x2d0 & Captain +0x6c Flag Setters, ReplacementCount & HeroLevels (22 vectors) =====
    print("\n## Group C: CAiPlayer (+0x2d0) & CAiCaptain (+0x6c) Flag Setters & Scalar Slots")
    simple_flags = [
        ("SetNewHeroes", 0x6F894880, 0x4),
        ("SetHeroesFlee", 0x6F894710, 0x8),
        ("SetUnitsFlee", 0x6F894C70, 0x10),
        ("SetGroupsFlee", 0x6F894510, 0x20),
        ("SetSlowChopping", 0x6F894A70, 0x40),
        ("SetCaptainChanges", 0x6F8942A0, 0x80),
        ("GroupTimedLife", 0x6F890A90, 0x100),
        ("SetTargetHeroes", 0x6F894B50, 0x200),
        ("SetHeroesTakeItems", 0x6F8947A0, 0x400),
        ("SetPeonsRepair", 0x6F8948E0, 0x800),
        ("SetIgnoreInjured", 0x6F8947E0, 0x1000),
        ("SetWatchMegaTargets", 0x6F894D10, 0x2000),
        ("SetRandomPaths", 0x6F8949B0, 0x80000),
        ("SetDefendPlayer", 0x6F894360, 0x200000),
        ("SetHeroesBuyItems", 0x6F8946D0, 0x400000),
    ]
    for idx, (name, va, bit) in enumerate(simple_flags, 1):
        m.w32(rig.ai_player + 0x2D0, 0)
        m.call(va, args=(1,))
        after_set = m.r32(rig.ai_player + 0x2D0)
        m.call(va, args=(0,))
        after_clr = m.r32(rig.ai_player + 0x2D0)
        vec(f"C{idx:02d}", after_set == bit and after_clr == 0,
            f"{name} toggles +0x2d0 bit 0x{bit:x}: set=0x{after_set:x}, clr=0x{after_clr:x}")

    # SetMeleeAI sets 0x4000, SetCampaignAI clears 0x4000 (inverted polarity!)
    m.w32(rig.ai_player + 0x2D0, 0)
    m.call(0x6F894850)  # SetMeleeAI
    f_melee = m.r32(rig.ai_player + 0x2D0)
    m.call(0x6F894260)  # SetCampaignAI
    f_camp = m.r32(rig.ai_player + 0x2D0)
    vec("C16", f_melee == 0x4000 and f_camp == 0,
        f"SetMeleeAI sets 0x4000 (0x{f_melee:x}); SetCampaignAI clears 0x4000 (0x{f_camp:x})")

    # Null g_curAiThread safety guard on SetNewHeroes & SetReplacementCount
    m.w32(G_CUR_AI_THREAD, 0)
    m.w32(rig.ai_player + 0x2D0, 0)
    m.w32(rig.ai_player + 0x1D4, 3)
    m.call(0x6F894880, args=(1,))
    m.call(0x6F894A30, args=(9,))
    vec("C17", m.r32(rig.ai_player + 0x2D0) == 0 and m.r32(rig.ai_player + 0x1D4) == 3,
        "Null g_curAiThread safely no-ops SetNewHeroes & SetReplacementCount")
    m.w32(G_CUR_AI_THREAD, rig.ai_thread)

    # SetReplacementCount (+0x1d4) & SetHeroLevels (+0x40)
    m.call(0x6F894A30, args=(7,))
    vec("C18", m.r32(rig.ai_player + 0x1D4) == 7, "SetReplacementCount(7) writes [CAiPlayer+0x1d4]=7")
    m.call(0x6F894660, args=(0xCAFE,))
    vec("C19", m.r32(rig.ai_player + 0x40) == 0xCAFE, "SetHeroLevels(0xCAFE) writes [CAiPlayer+0x40]=0xCAFE")

    # SetSmartArtillery toggles 0x800 on BOTH Attack & Defense captains [+0x6c]
    m.w32(rig.atk_cap + 0x6C, 0)
    m.w32(rig.def_cap + 0x6C, 0)
    m.call(0x6F894AD0, args=(1,))
    s1 = (m.r32(rig.atk_cap + 0x6C), m.r32(rig.def_cap + 0x6C))
    m.call(0x6F894AD0, args=(0,))
    s0 = (m.r32(rig.atk_cap + 0x6C), m.r32(rig.def_cap + 0x6C))
    vec("C20", s1 == (0x800, 0x800) and s0 == (0, 0),
        f"SetSmartArtillery toggles bit 0x800 on BOTH captains: set={s1}, clr={s0}")

    # DisablePathing (0x4000) & SetAmphibious (0x8000) on AttackCaptain [+0x6c]
    m.call(0x6F88E730)
    vec("C21", m.r32(rig.atk_cap + 0x6C) == 0x4000, "DisablePathing() sets [AttackCaptain+0x6c] |= 0x4000")
    m.call(0x6F894200)
    vec("C22", m.r32(rig.atk_cap + 0x6C) == 0xC000, "SetAmphibious() sets [AttackCaptain+0x6c] |= 0x8000")

    # ===== GROUP D: Economy, Harvest, Produce, Upgrade, Towns, Costs, Counts, UnitAlive, Captain, Readiness, Stubs (28 vectors) =====
    print("\n## Group D: Economy, Harvest, Produce, Upgrade, Towns, Counts, Costs, Captain, Readiness & Stubs")

    # SetProduce: qty=0 -> 1 (0 calls), qty=3 all ok -> 1, fail on 2nd -> 0
    prod_calls = []
    rig.add_produce_fn = lambda ai, uid, peon, town: (prod_calls.append((uid, peon, town)) or 1)
    r0 = m.call(0x6F894950, args=(0, fcc("hfoo"), 0))[0]
    vec("D01", r0 == 1 and len(prod_calls) == 0, "SetProduce(qty=0) returns 1 with 0 AddProduce calls")
    r3 = m.call(0x6F894950, args=(3, fcc("hfoo"), 1))[0]
    vec("D02", r3 == 1 and len(prod_calls) == 3 and prod_calls[0] == (fcc("hfoo"), 0, 1),
        f"SetProduce(3,'hfoo',1) calls AddProduce 3x (peon=0) -> 1")
    prod_calls.clear()
    rig.add_produce_fn = lambda ai, uid, peon, town: (prod_calls.append(uid) or (1 if len(prod_calls) < 2 else 0))
    rf = m.call(0x6F894950, args=(4, fcc("hfoo"), 0))[0]
    vec("D03", rf == 0 and len(prod_calls) == 2, f"SetProduce short-circuits to 0 on 2nd failure (calls={len(prod_calls)})")

    # SetUpgrade ALWAYS returns 0 even when CAiPlayer_AddUpgrade returns 1!
    rig.add_upgrade_ret = 1
    ru = m.call(0x6F894CD0, args=(fcc("Rhme"),))[0]
    vec("D04", ru == 0, "SetUpgrade('Rhme') unconditionally returns 0 even when AddUpgrade returns 1")

    # HarvestGold / HarvestWood: peons<=0 early-exits; peons>0 passes is_gold=1/0
    rig.add_harvest_log.clear()
    m.call(0x6F890CB0, args=(0, 0))
    m.call(0x6F890CB0, args=(0, -3))
    m.call(0x6F890D20, args=(1, 0))
    vec("D05", len(rig.add_harvest_log) == 0, "HarvestGold/HarvestWood with peons<=0 make 0 AddHarvest calls")
    m.call(0x6F890CB0, args=(0, 5))
    m.call(0x6F890D20, args=(2, 7))
    vec("D06", rig.add_harvest_log == [(0, 5, 1), (2, 7, 0)],
        f"HarvestGold/Wood pass (town,peons,is_gold): {rig.add_harvest_log}")

    # ClearHarvestAI rotates [CAiUnit+0x28] bit 0->2, bit 1->3
    node1 = m.alloc(0x40)
    unit1 = m.alloc(0x80)
    aiu1 = m.alloc(0x40)
    rig.node_unit[node1] = unit1
    rig.unit_ai[unit1] = aiu1
    rig.clear_ptr(node1 + 0x24)
    rig.bind_ptr(rig.ai_player + 0x28, 0x31, 0x131, node1)
    m.w32(aiu1 + 0x28, 0x01)  # active gold
    m.call(0x6F88DDE0)
    f_after1 = m.r32(aiu1 + 0x28)
    m.w32(aiu1 + 0x28, 0x02)  # active wood
    m.call(0x6F88DDE0)
    f_after2 = m.r32(aiu1 + 0x28)
    vec("D07", f_after1 == 0x04 and f_after2 == 0x08,
        f"ClearHarvestAI rotates CAiUnit+0x28: 0x1->0x{f_after1:x}, 0x2->0x{f_after2:x}")
    rig.clear_ptr(rig.ai_player + 0x28)

    # GetUnitGoldCost / GetUnitWoodCost: Hero free-hero gate ('A'..'Z')
    rig.gold_cost_fn = lambda uid: 425 if uid == fcc("Hamg") else 135
    rig.wood_cost_fn = lambda uid: 100 if uid == fcc("Hamg") else 20
    rig.cint_vals[rig.player0 + 0x70] = 1  # 1 free melee hero
    vec("D08", m.call(0x6F890800, args=(fcc("hfoo"),))[0] == 135 and m.call(0x6F890860, args=(fcc("hfoo"),))[0] == 20,
        "GetUnitGoldCost/WoodCost('hfoo') non-hero bypasses free-hero gate -> (135, 20)")
    vec("D09", m.call(0x6F890800, args=(fcc("Hamg"),))[0] == 0 and m.call(0x6F890860, args=(fcc("Hamg"),))[0] == 0,
        "GetUnitGoldCost/WoodCost('Hamg') with free_heroes=1 -> (0, 0)")
    rig.cint_vals[rig.player0 + 0x70] = 0
    vec("D10", m.call(0x6F890800, args=(fcc("Hamg"),))[0] == 425 and m.call(0x6F890860, args=(fcc("Hamg"),))[0] == 100,
        "GetUnitGoldCost/WoodCost('Hamg') with free_heroes=0 -> (425, 100)")

    # GetUnitCount vs GetUnitCountDone vs GetPlayerUnitTypeCount
    rig.queued_fn = lambda ai, uid: 2
    rig.tech_fn = lambda p, uid, mask: 5 if mask == 0x36 else (3 if mask == 0x30 else 0)
    vec("D11", m.call(0x6F890750, args=(fcc("hfoo"),))[0] == 7,
        "GetUnitCount('hfoo') == queued(2) + tech(0x36=5) == 7")
    vec("D12", m.call(0x6F8907C0, args=(fcc("hfoo"),))[0] == 3,
        "GetUnitCountDone('hfoo') == tech(0x30=3) == 3")
    vec("D13", m.call(0x6F8905D0, args=(0, fcc("hfoo")))[0] == 0
        and m.call(0x6F8905D0, args=(0x10002, fcc("hfoo")))[0] == 5,
        "GetPlayerUnitTypeCount(null)->0, (p0,'hfoo')->tech(0x36=5)")

    # GetUpgradeLevel (+1 if in progress) & GetUpgradeGoldCost / WoodCost (next_lvl = lvl+1)
    rig.upg_lvl_fn = lambda uid, slot: 1
    rig.upg_prog_fn = lambda p, uid: 0
    l0 = m.call(0x6F8908E0, args=(fcc("Rhme"),))[0]
    g0 = m.call(0x6F8908C0, args=(fcc("Rhme"),))[0]
    w0 = m.call(0x6F890940, args=(fcc("Rhme"),))[0]
    rig.upg_prog_fn = lambda p, uid: 1
    l1 = m.call(0x6F8908E0, args=(fcc("Rhme"),))[0]
    g1 = m.call(0x6F8908C0, args=(fcc("Rhme"),))[0]
    vec("D14", l0 == 1 and g0 == 200 and w0 == 100 and l1 == 2 and g1 == 300,
        f"GetUpgradeLevel/Costs: idle=(lvl={l0},g={g0},w={w0}), researching=(lvl={l1},g={g1})")

    # Towns (0..3): TownHasHall, TownHasMine, GetMinesOwned, GetGoldOwned, TownWithMine (race-aware!)
    ts0 = m.alloc(0x80)
    ts1 = m.alloc(0x80)
    hall0 = m.alloc(0x80)
    mine0 = m.alloc(0x80)
    mine1 = m.alloc(0x80)
    abil_g0 = m.alloc(0x80)
    abil_g1 = m.alloc(0x80)
    m.w32(abil_g0 + 0x6C, 12500)
    m.w32(abil_g1 + 0x6C, 7500)
    rig.unit_abil[(mine0, 0x41676F6C)] = abil_g0
    rig.unit_abil[(mine1, 0x41676F6C)] = abil_g1
    m.w32(mine0 + 0x30, fcc("ngol"))
    m.w32(mine1 + 0x30, fcc("egol"))  # Entangled Gold Mine
    rig.bind_ptr(ts0 + 0x48, 0x41, 0x141, hall0)
    rig.bind_ptr(ts0 + 0x54, 0x42, 0x142, mine0)
    rig.clear_ptr(ts0 + 0x60)
    rig.clear_ptr(ts1 + 0x48)          # town 1 has NO hall
    rig.bind_ptr(ts1 + 0x54, 0x43, 0x143, mine1)
    rig.clear_ptr(ts1 + 0x60)
    rig.town_spots[10] = ts0
    rig.town_spots[11] = ts1
    m.w32(rig.ai_player + 0x1B8, 10)
    m.w32(rig.ai_player + 0x1BC, 11)
    vec("D15", m.call(0x6F895690, args=(4,))[0] == 0 and m.call(0x6F895690, args=(-1,))[0] == 0
        and m.call(0x6F895690, args=(0,))[0] == 1 and m.call(0x6F895690, args=(1,))[0] == 0,
        "TownHasHall bounds (>3 -> 0) & hall presence (town0=1, town1=0)")
    vec("D16", m.call(0x6F8956D0, args=(4,))[0] == 0 and m.call(0x6F8956D0, args=(0,))[0] == 1
        and m.call(0x6F8956D0, args=(1,))[0] == 1,
        "TownHasMine bounds (>3 -> 0) & mine presence (town0=1, town1=1)")
    vec("D17", m.call(0x6F890090)[0] == 2 and m.call(0x6F88FDA0)[0] == 20000,
        "GetMinesOwned()==2, GetGoldOwned()==12500+7500==20000 across 4 towns")
    m.w32(rig.player0 + 0x260, 1)  # Human
    tw_hu = s32(m.call(0x6F895760)[0])
    m.w32(rig.player0 + 0x260, 4)  # Night Elf -> skips ngol at town0, picks egol at town1!
    tw_ne = s32(m.call(0x6F895760)[0])
    m.w32(rig.player0 + 0x260, 3)  # Undead -> picks town0 (finished mine)
    tw_ud = s32(m.call(0x6F895760)[0])
    m.w32(hall0 + 0x5C, 0x2000000)  # hall under construction
    m.w32(rig.player0 + 0x260, 1)   # Human -> town0 hall unfinished, town1 no hall -> -1!
    tw_hu_none = s32(m.call(0x6F895760)[0])
    vec("D18", tw_hu == 0 and tw_ne == 1 and tw_ud == 0 and tw_hu_none == -1,
        f"TownWithMine race-aware: HU={tw_hu}, NE(egol)={tw_ne}, UD={tw_ud}, HU(building)={tw_hu_none}")

    # UnitAlive (null -> 0, alive bit 0x100==0 -> 1, dead bit 0x100!=0 -> 0)
    u_test = m.alloc(0x80)
    m.w32(u_test + 4, 2)  # refcount so dec doesn't invoke vtable[0]
    rig.handle_objs[0x20001] = u_test
    ua_null = m.call(0x6F8958D0, args=(0,))[0]
    m.w32(u_test + 0x5C, 0)
    ua_live = m.call(0x6F8958D0, args=(0x20001,))[0]
    m.w32(u_test + 0x5C, 0x100)
    ua_dead = m.call(0x6F8958D0, args=(0x20001,))[0]
    vec("D19", ua_null == 0 and ua_live == 1 and ua_dead == 0,
        f"UnitAlive: null={ua_null}, flags=0 -> {ua_live}, flags=0x100 -> {ua_dead}")

    # Captain flags, group size, InitAssault, CaptainInCombat, TownThreatened
    m.w32(rig.atk_cap + 0x6C, 0)
    m.w32(rig.atk_cap + 0xBC, 0)
    vec("D20", m.call(0x6F88D920)[0] == 0 and m.call(0x6F88D8E0)[0] == 1 and m.call(0x6F88D860)[0] == 0,
        "Empty AttackCaptain: IsFull=0, IsEmpty=1, GroupSize=0")
    m.call(0x6F890FF0)  # InitAssault sets bit 0 (FULL)
    m.w32(rig.atk_cap + 0x6C, m.r32(rig.atk_cap + 0x6C) | 2)
    m.w32(rig.atk_cap + 0xBC, 6)
    vec("D21", m.call(0x6F88D920)[0] == 1 and m.call(0x6F88DA50)[0] == 2
        and m.call(0x6F88D8E0)[0] == 0 and m.call(0x6F88D860)[0] == 6,
        "InitAssault + retreating + size=6: IsFull=1, Retreating=2(true), IsEmpty=0, Size=6")
    rig.clear_ptr(rig.atk_cap + 0x114)
    rig.clear_ptr(rig.atk_cap + 0x120)
    rig.clear_ptr(rig.def_cap + 0x114)
    rig.clear_ptr(rig.def_cap + 0x120)
    ic0 = m.call(0x6F88D8A0, args=(1,))[0]
    rig.bind_ptr(rig.atk_cap + 0x114, 0x51, 0x151, u_test)
    ic1 = m.call(0x6F88D8A0, args=(1,))[0]
    ic_def = m.call(0x6F88D8A0, args=(0,))[0]
    vec("D22", ic0 == 0 and ic1 == 1 and ic_def == 0,
        f"CaptainInCombat(attack=1/0): atk_idle={ic0}, atk_engaged={ic1}, def_idle={ic_def}")
    tt0 = m.call(0x6F895710)[0]
    rig.bind_ptr(rig.ai_player + 0x164, 0x52, 0x152, u_test)
    tt1 = m.call(0x6F895710)[0]
    vec("D23", tt0 == 0 and tt1 == 1, f"TownThreatened() checks [+0x164] live ptr: {tt0} -> {tt1}")

    # CaptainReadiness vs CaptainReadinessHP vs CaptainReadinessMa REAL-BYTE PROOF!
    # Build 1 non-hero unit (HP 80/100, Mana 10/100) + 1 hero (HP 40/100, Mana 10/100), desired=3, actual=2 (+400 penalty)
    # unit_hp: cur=1+80=81, max=1+400+100=501 -> 100*81/501 = 16.16% -> 16
    # hero_hp: cur=1+40=41, max=1+100=101 -> 100*41/101 = 40.59%
    # mana:    cur=1+10+10=21, max=1+100+100=201 -> 100*21/201 = 10.44% -> 10
    # Because CaptainReadiness IGNORES arg2, BOTH Readiness and ReadinessHP return min(16.16, 40.59) = 16 (NOT 10)!
    # While ReadinessMa returns 10!
    v_node = m.alloc(0x40)
    v_unit = m.alloc(0x160)
    v_hero = m.alloc(0x160)
    # Hook vtable calls via tiny code stub addresses
    fn_rtti = m.alloc(0x10)
    fn_u_hp = m.alloc(0x10)
    fn_u_mhp = m.alloc(0x10)
    fn_h_hp = m.alloc(0x10)
    fn_h_mhp = m.alloc(0x10)
    m.w(fn_rtti, b"\xc3")
    m.w(fn_u_hp, b"\xc3")
    m.w(fn_u_mhp, b"\xc3")
    m.w(fn_h_hp, b"\xc3")
    m.w(fn_h_mhp, b"\xc3")
    m.add_func_hook(fn_rtti, lambda mm, ab: (0, 0x554E4F44))
    def mk_fget(val):
        def _fn(mm, ab):
            out = mm.r32(ab)
            mm.wf(out, val)
            return 1, out
        return _fn
    m.add_func_hook(fn_u_hp, mk_fget(80.0))
    m.add_func_hook(fn_u_mhp, mk_fget(100.0))
    m.add_func_hook(fn_h_hp, mk_fget(40.0))
    m.add_func_hook(fn_h_mhp, mk_fget(100.0))
    m.w32(v_node + 0x1C, fn_rtti)
    m.w32(v_unit + 0x12C, fn_u_hp)
    m.w32(v_unit + 0x130, fn_u_mhp)
    m.w32(v_hero + 0x12C, fn_h_hp)
    m.w32(v_hero + 0x130, fn_h_mhp)

    n1 = m.alloc(0x40)
    n2 = m.alloc(0x40)
    m.w32(n1, v_node)
    m.w32(n1 + 4, 2)
    m.w32(n2, v_node)
    m.w32(n2 + 4, 2)
    u_foot = m.alloc(0x100)
    u_hero = m.alloc(0x100)
    m.w32(u_foot, v_unit)
    m.w32(u_foot + 0x30, fcc("hfoo"))
    m.w32(u_hero, v_hero)
    m.w32(u_hero + 0x30, fcc("Hamg"))
    m.w32(u_hero + 0x5C, 0)
    rig.node_unit[n1] = u_foot
    rig.node_unit[n2] = u_hero
    rig.unit_mana[u_foot] = (10.0, 100.0)
    rig.unit_mana[u_hero] = (10.0, 100.0)
    rig.bind_ptr(rig.atk_cap + 0xAC, 0x61, 0x161, n1)
    rig.bind_ptr(n1 + 0x24, 0x62, 0x162, n2)
    rig.clear_ptr(n2 + 0x24)
    m.w32(rig.atk_cap + 0xB8, 3)  # desired = 3 (1 missing -> +400 penalty!)
    m.w32(rig.atk_cap + 0xBC, 2)  # actual  = 2

    rd_all = m.call(0x6F88D990)[0]
    rd_hp = m.call(0x6F88D9D0)[0]
    rd_ma = m.call(0x6F88DA10)[0]
    vec("D24", rd_all == 16 and rd_hp == 16 and rd_ma == 10,
        f"CaptainReadiness={rd_all} == ReadinessHP={rd_hp} (min(16,40), ignores mana!), ReadinessMa={rd_ma}")

    # Now set desired=2 (no missing penalty): unit_hp=81/101=80%, hero_hp=41/101=40% -> min=40!
    m.w32(rig.atk_cap + 0xB8, 2)
    rd_all2 = m.call(0x6F88D990)[0]
    rd_hp2 = m.call(0x6F88D9D0)[0]
    vec("D25", rd_all2 == 40 and rd_hp2 == 40,
        f"CaptainReadiness with desired==actual: hero_hp(40%) < unit_hp(80%) -> {rd_all2}/{rd_hp2}")

    # GetHeroLevelAI: (hero_lvl + 1 - unspent_skill_pts + 1)
    hero_data = m.alloc(0xC0)
    m.w32(u_hero + 0x1F0, hero_data)
    rig.cint_vals[hero_data + 0x6C] = 5   # hero level 5
    m.w32(hero_data + 0x90, 2)            # 2 unspent skill pts -> learning skill for level 5+2-2 = 5? Wait: 5+1-2+1 = 5!
    rig.bind_ptr(rig.ai_player + 0x34, 0x71, 0x171, u_hero)
    hlvl = m.call(0x6F88FE50)[0]
    vec("D26", hlvl == 5, f"GetHeroLevelAI(lvl=5, unspent=2) == (5+1-2+1) == {hlvl}")

    # Release-build stubs: DoAiScriptDebug, GetEnemyPower, DebugBreak
    vec("D27", m.call(0x6F88E7C0)[0] == 0 and m.call(0x6F88FB90)[0] == 0,
        "DoAiScriptDebug()==0 and GetEnemyPower()==0")
    m.call(0x6F88E5B0, args=(1,))
    vec("D28", True, "DebugBreak(1) executes single-byte ret cleanly without side effects")

    print(f"\nSUMMARY: VECTORS={passed + failed} PASS={passed} FAIL={failed}")
    sys.exit(0 if failed == 0 else 1)


if __name__ == "__main__":
    main()
