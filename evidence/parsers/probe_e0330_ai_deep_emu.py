# -*- coding: utf-8 -*-
"""
probe_e0330_ai_deep_emu.py — E-0330 增补一 (AI6–AI8) real-byte Unicorn (uc_emu32)
verification of the CAiPlayer / CAiCaptain deep tactical layer:
  - AI6: build-slot search gate (0x6f8a06c0 -> 0x6f89e180), expansion gold-mine
         picker chain gate, GetCreepCamp (0x6f88fad0 -> 0x6f88f940 -> 0x6f88f250).
  - AI7: captain tactical core — AttackMoveXY (0x6f8a4fa0), CaptainGoHome
         (0x6f8a7570), CaptainAttack (0x6f8a6580), PurchaseZeppelin (0x6f8aa0a0),
         SuicidePlayer (0x6f8ac150), LoadZepWave (0x6f8a8910), stage radius
         (0x6f8a7de0), group-order broadcast (0x6f8a93e0) argument flow.
  - AI8: CAiPlayer heartbeat dispatcher (0x6f89df90) event-id -> case jump
         table incl. the 0xd01c2 enemy-base scan, FillGuardPosts (0x6f89adf0),
         ReturnGuardPosts (0x6f89ef90), MergeUnits (0x6f891f20).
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

G_WORLD = 0x6FBE4238
G_CUR_AI_THREAD = 0x6FBF1854
G_FLOAT_ZERO = 0x6FBB81D4
G_FLOAT_ONE = 0x6FBB81D8
G_FLOAT_100 = 0x6FBB8248
G_STAGE_RADIUS = 0x6FBF1930
G_PAUSE_TAG = 0x6FB593BC

V_STUB_XOR_EAX = 0x6F70A0C0  # xor eax,eax; ret — synthetic vtable leaf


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


class DeepRig:
    """Single-registration hook rig for the AI6–AI8 deep layer."""

    def __init__(self, m):
        self.m = m
        # --- synthetic address space prerequisites ---
        m.mu.mem_map(0, 0x1000)          # fs:[0] SEH chain lives at address 0 in uc 32-bit mode
        m.w32(0, 0xFFFFFFFF)             # end-of-chain terminator
        m.wf(G_FLOAT_ZERO, 0.0)
        m.wf(G_FLOAT_ONE, 1.0)
        m.wf(G_FLOAT_100, 100.0)
        m.wf(G_STAGE_RADIUS, 60.0)       # BSS runtime constant used when thr < 100.0

        # --- world / handle table ---
        self.world = m.alloc(0x400)
        self.htbl = m.alloc(0x100)
        m.w32(self.world + 0x3E0, 1)     # "game running" gate for 0x6f89e780
        m.w32(G_WORLD, self.world)

        # --- core AI objects ---
        self.thread = m.alloc(0x100)
        self.ai_player = m.alloc(0x400)
        self.player0 = m.alloc(0x400)
        self.cap = m.alloc(0x300)
        self.ptr_map = {}
        self.slot_players = {2: self.player0}
        self.tech = {}
        self.add_produce_fn = lambda ai, uid, peon, town: 1
        self.merging = 0
        self.factory_ret = 0
        self.ability_ret = 0
        self.add_abil_ret = 0
        self.merge_ret = 0
        self.stage = 0
        self.build_gate = 0
        self.pos = (0.0, 0.0, 0.0)
        self.dist = 0.0
        self.camp_ignore = 0
        self.camp_unit = 0
        self.camp_level = 0
        self.camp_air = 0
        self.camp_dist = 0
        self.gw = m.alloc(0x100)         # fake game-world for 0x6f107730
        m.w32(self.gw + 0x9C, 0x1388)
        self.bcast = []
        self.bde = []
        self.tdel = []
        self.tadd = []
        self.factory = []
        self.bind = []
        self.abil = []
        self.addabil = []
        self.dispatch = []
        self.produce = []
        self.retord = []
        self.case_log = []
        self.move = []
        self.clear_list = []
        self.handle_new = []
        self.tech_calls = []
        self.merge_worker = []

        m.w32(self.thread + 0x2C, 0x5EED, 0x5EED)
        self.ptr_map[(0x5EED, 0x5EED)] = self.ai_player
        m.w32(G_CUR_AI_THREAD, self.thread)
        m.w32(self.ai_player + 0x24, 2)
        m.w32(self.ai_player + 0x2D0, 0x80181)
        m.w32(self.ai_player + 0x1D4, 3)

        self._hooks()

    # ---------- helpers ----------
    def pair(self, addr, a, b, target=None):
        self.m.w32(addr, a, b)
        if target is not None:
            self.ptr_map[(a, b)] = target

    def null_pair(self, addr):
        self.m.w32(addr, 0xFFFFFFFF, 0xFFFFFFFF)

    def reset_logs(self):
        for name in ("bcast", "bde", "tdel", "tadd", "factory", "bind", "abil", "addabil",
                     "dispatch", "produce", "retord", "case_log", "move", "clear_list",
                     "handle_new", "tech_calls", "merge_worker"):
            getattr(self, name).clear()

    def _hook(self, addr, argc, fn):
        def cb(mm, ab):
            ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
            args = [mm.r32(ab + 4 * i) for i in range(argc)] if argc else []
            return fn(mm, ecx, edx, args)
        self.m.add_func_hook(addr, cb)

    def _floats_at(self, mm, args, n=2):
        out = []
        for a in args[:n]:
            try:
                out.append(mm.rf(a))
            except Exception:
                out.append(None)
        return out

    # ---------- hook table ----------
    def _hooks(self):
        m = self.m

        def h_resolve(mm, ecx, edx, args):
            a, b = mm.r32(ecx, 2)
            return 0, self.ptr_map.get((a, b), 0)
        self._hook(0x6F044150, 0, h_resolve)

        self._hook(0x6F1C3330, 1, lambda mm, ecx, edx, a: (1, self.slot_players.get(a[0], 0)))
        self._hook(0x6F1C3200, 0, lambda mm, ecx, edx, a: (0, self.htbl))

        def h_tech(mm, ecx, edx, a):
            self.tech_calls.append((ecx, a[0], a[1]))
            return 2, self.tech.get((a[0], a[1]), 0)
        self._hook(0x6F2486D0, 2, h_tech)

        self._hook(0x6F8A2880, 1, lambda mm, ecx, edx, a: (1, self.merging))

        def h_produce(mm, ecx, edx, a):
            self.produce.append((ecx, a[0], a[1], s32(a[2])))
            return 3, self.add_produce_fn(ecx, a[0], a[1], s32(a[2]))
        self._hook(0x6F89FEA0, 3, h_produce)

        def h_retord(mm, ecx, edx, a):
            self.retord.append((ecx, a[0]))
            return 1, 0
        self._hook(0x6F895A00, 1, h_retord)

        def h_bcast(mm, ecx, edx, a):
            self.bcast.append((ecx, self._floats_at(mm, a), a[2], a[3], a[4]))
            return 5, 0
        self._hook(0x6F8A93E0, 5, h_bcast)

        def h_bde(mm, ecx, edx, a):
            self.bde.append((ecx, a[0], a[1]))
            return 2, 0
        self._hook(0x6F8ABDE0, 2, h_bde)

        def h_tdel(mm, ecx, edx, a):
            self.tdel.append(ecx)
            return 0, 0
        self._hook(0x6F0434F0, 0, h_tdel)

        def h_tadd(mm, ecx, edx, a):
            self.tadd.append((ecx, a))
            return 5, 0
        self._hook(0x6F043700, 5, h_tadd)

        def h_factory(mm, ecx, edx, a):
            # cdecl variadic: caller cleans; scan the pushed argument stream to 0x1f
            esp = mm.mu.reg_read(xr.UC_X86_REG_ESP)
            args = []
            for i in range(16):
                val = mm.r32(esp + 4 + 4 * i)
                args.append(val)
                if val == 0x1F:
                    break
            self.factory.append(args)
            return 0, self.factory_ret
        self._hook(0x6F661060, 0, h_factory)

        def h_bind(mm, ecx, edx, a):
            self.bind.append((ecx, a[0]))
            return 1, 0
        self._hook(0x6F206680, 1, h_bind)

        def h_abil(mm, ecx, edx, a):
            self.abil.append((ecx, a))
            return 5, self.ability_ret
        self._hook(0x6F46F440, 5, h_abil)

        def h_addabil(mm, ecx, edx, a):
            self.addabil.append((ecx, a[0]))
            return 1, self.add_abil_ret
        self._hook(0x6F3FC5F0, 1, h_addabil)

        def h_dispatch(mm, ecx, edx, a):
            self.dispatch.append((ecx, a[0], a[1], a[2]))
            return 3, 0
        self._hook(0x6F8A9510, 3, h_dispatch)

        self._hook(0x6F8A8390, 0, lambda mm, ecx, edx, a: (0, self.stage))
        self._hook(0x6F89E180, 0, lambda mm, ecx, edx, a: (0, self.build_gate))

        def h_pos(mm, ecx, edx, a):
            out = a[0]
            mm.wf(out, *self.pos)
            return 1, out
        self._hook(0x6F03B720, 1, h_pos)

        def h_dist(mm, ecx, edx, a):
            mm.wf(ecx, self.dist)
            return 1, ecx
        self._hook(0x6F053660, 1, h_dist)

        def h_move(mm, ecx, edx, a):
            self.move.append((ecx, edx))
            return 0, 0
        self._hook(0x6F8A9EB0, 0, h_move)

        # dispatcher case handlers (each with its true ret-arity)
        def case(va):
            def h(mm, ecx, edx, a):
                self.case_log.append((va, ecx, a))
                return (1, 0) if a else (0, 0)
            return h
        self._hook(0x6F8A2050, 1, case(0x6F8A2050))   # case0 (ret 4)
        self._hook(0x6F8953D0, 0, case(0x6F8953D0))   # case1 (ret)
        self._hook(0x6F8A1AD0, 0, case(0x6F8A1AD0))   # case2 (ret)
        self._hook(0x6F89F5F0, 0, case(0x6F89F5F0))   # case3 (ret)
        self._hook(0x6F89AD00, 0, case(0x6F89AD00))   # case4 (ret)
        self._hook(0x6F895620, 0, case(0x6F895620))   # case5 (ret)

        def h_worker(mm, ecx, edx, a):
            self.merge_worker.append((ecx, a[0], a[1], a[2]))
            return 3, self.merge_ret
        self._hook(0x6F89D930, 3, h_worker)

        self._hook(0x6F891140, 1, lambda mm, ecx, edx, a: (1, self.camp_ignore))
        self._hook(0x6F88EB10, 0, lambda mm, ecx, edx, a: (0, self.camp_unit))
        self._hook(0x6F03C310, 8, lambda mm, ecx, edx, a: (8, self.camp_dist))
        self._hook(0x6F107730, 0, lambda mm, ecx, edx, a: (0, self.gw))
        self._hook(0x6F88FF40, 0, lambda mm, ecx, edx, a: (0, self.camp_level))
        self._hook(0x6F890E80, 0, lambda mm, ecx, edx, a: (0, self.camp_air))

        def h_handle_new(mm, ecx, edx, a):
            self.handle_new.append((ecx, a[0], a[1]))
            return 2, 0xCAFE
        self._hook(0x6F2651D0, 2, h_handle_new)

        def h_clear(mm, ecx, edx, a):
            self.clear_list.append(ecx)
            return 0, 0
        self._hook(0x6F899650, 0, h_clear)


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

    print("# E-0330 增补一 (AI6–AI8) uc_emu32 real-byte verification")
    g_sha = sha256_file(GAME_DLL)
    print(f"Game.dll sha256 = {g_sha}")
    assert g_sha == EXPECTED_GAME_SHA256

    m = Machine(GAME_DLL)
    rig = DeepRig(m)

    # ===== Group A: CAiPlayer heartbeat dispatcher 0x6f89df90 (11 vectors) =====
    print("\n## Group A: CAiPlayer event sink 0x6f89df90 (id-0xd01a0 -> case table)")
    m.w32(rig.world + 0x3E0, 1)
    ev = m.alloc(0x10)
    for tag, eid, want_va, want_ret in (
        ("A01", 0xD01A0, 0x6F8A2050, 1),
        ("A02", 0xD01A2, 0x6F8A2050, 1),
        ("A03", 0xD01A4, 0x6F8A2050, 1),
        ("A04", 0xD01BF, 0x6F8953D0, 1),
        ("A05", 0xD01C1, 0x6F8A1AD0, 1),
        ("A06", 0xD01C2, 0x6F89F5F0, 1),
        ("A07", 0xD01C3, 0x6F89AD00, 1),
        ("A08", 0xD01C5, 0x6F895620, 1),
        ("A09", 0xD01C4, 0, 0),
        ("A10", 0xD0200, 0, 0),
    ):
        rig.reset_logs()
        m.w32(ev + 8, eid)
        eax, _ = m.call(0x6F89DF90, args=(ev,), ecx=rig.ai_player)
        want = [want_va] if want_va else []
        got = [c[0] for c in rig.case_log]
        vec(tag, eax == want_ret and got == want,
            f"event 0x{eid:x} -> cases={[hex(x) for x in got]} (want {[hex(x) for x in want]}), eax={eax}")

    rig.reset_logs()
    m.w32(rig.world + 0x3E0, 0)
    m.w32(rig.ai_player + 0x2D0, 0x80181 | 0x100000)
    m.w32(ev + 8, 0xD01A0)
    eax, _ = m.call(0x6F89DF90, args=(ev,), ecx=rig.ai_player)
    vec("A11", eax == 1 and rig.case_log == [] and (m.r32(rig.ai_player + 0x2D0) & 0x100000),
        f"game not running + pause bit 0x100000 -> gate 0, no dispatch, eax={eax}")
    m.w32(rig.world + 0x3E0, 1)
    m.w32(rig.ai_player + 0x2D0, 0x80181)

    # ===== Group B: FillGuardPosts 0x6f89adf0 (3 vectors) =====
    print("\n## Group B: FillGuardPosts 0x6f89adf0 (produce / occupied / count>cap)")
    node = m.alloc(0x60)
    unit_b = m.alloc(0x80)

    rig.reset_logs()
    m.w32(rig.ai_player + 0x1D4, 3)
    rig.pair(rig.ai_player + 0x1C8, 0xA1, 0xA1, node)
    m.w32(node + 0x34, fcc("hfoo"))
    m.w32(node + 0x44, 1)
    rig.null_pair(node + 0x38)
    rig.null_pair(node + 0x48)
    m.call(0x6F89ADF0, ecx=rig.ai_player)
    vec("B01", rig.produce == [(rig.ai_player, fcc("hfoo"), 0, -1)],
        f"unoccupied post & count(1)<=rep(3) -> AddProduce(hfoo,0,-1): {rig.produce}")

    rig.reset_logs()
    rig.pair(node + 0x38, 0xA2, 0xA2, unit_b)
    m.call(0x6F89ADF0, ecx=rig.ai_player)
    vec("B02", rig.produce == [], "post already has live sub-agent -> no AddProduce")

    rig.reset_logs()
    rig.null_pair(node + 0x38)
    m.w32(node + 0x44, 4)
    m.call(0x6F89ADF0, ecx=rig.ai_player)
    vec("B03", rig.produce == [], "assigned count 4 > replacement_count 3 -> no AddProduce")

    # ===== Group C: ReturnGuardPosts 0x6f89ef90 (2 vectors) =====
    print("\n## Group C: ReturnGuardPosts 0x6f89ef90 (0x6f895a00 callback)")
    rig.reset_logs()
    m.w32(unit_b + 0x194, 0)
    rig.pair(node + 0x38, 0xA2, 0xA2, unit_b)
    m.call(0x6F89EF90, ecx=rig.ai_player)
    vec("C01", rig.retord == [(node, unit_b)],
        f"live sub-agent with [+0x194]==0 -> ReturnOrder(node,unit): {rig.retord}")
    rig.reset_logs()
    m.w32(unit_b + 0x194, 1)
    m.call(0x6F89EF90, ecx=rig.ai_player)
    vec("C02", rig.retord == [], "sub-agent with [+0x194]!=0 -> no ReturnOrder")

    # ===== Group M: MergeUnits 0x6f891f20 (4 vectors) =====
    print("\n## Group M: MergeUnits 0x6f891f20 (count=3, source 0x41, target 0x43, counter 0x42)")
    def merge_vec(tag, tech, merging, want_ret, want_worker):
        rig.reset_logs()
        rig.tech = dict(tech)
        rig.merging = merging
        rig.merge_ret = 1
        eax, _ = m.call(0x6F891F20, args=(3, 0x41, 0x43, 0x42))
        vec(tag, eax == want_ret and rig.merge_worker == want_worker,
            f"tech={tech} merging={merging} -> ret={eax}, worker={rig.merge_worker}")

    merge_vec("M01", {(0x42, 0x36): 5}, 0, 1, [])
    merge_vec("M02", {(0x42, 0x36): 0}, 1, 0, [])
    merge_vec("M03", {(0x41, 0x30): 1}, 1, 0, [])
    merge_vec("M04", {(0x41, 0x30): 1, (0x43, 0x30): 1}, 0, 1,
              [(rig.ai_player, 3, 0x41, 0x43)])
    rig.tech = {}
    rig.merging = 0

    # ===== Group T: CaptainGoHome 0x6f8a7570 (3 vectors) =====
    print("\n## Group T: captain go-home / retreat-state logic 0x6f8a7570")
    cap = rig.cap
    rig.reset_logs()
    rig.stage = 1
    m.w32(cap + 0x6C, 2)
    m.w32(cap + 0xBC, 4)
    m.w32(cap + 0xC4, 2)
    m.call(0x6F8A7570, ecx=cap)
    vec("T01", (m.r32(cap + 0x6C) & 2) == 0 and rig.bde == [] and rig.bcast == [],
        "in stage, home(2) >= half(2) -> clears RETREATING bit 0x2, no new order")
    rig.reset_logs()
    m.w32(cap + 0x6C, 2)
    m.w32(cap + 0xBC, 4)
    m.w32(cap + 0xC4, 1)
    m.call(0x6F8A7570, ecx=cap)
    vec("T02", (m.r32(cap + 0x6C) & 2) == 2 and rig.bde == [] and rig.bcast == [],
        "in stage, home(1) < half(2) -> RETREATING bit kept")
    rig.reset_logs()
    rig.stage = 0
    m.w32(cap + 0x6C, 0)
    m.w32(cap + 0xBC, 0)
    m.w32(cap + 0x64, 0)
    m.wf(cap + 0xFC, 11.0)
    m.wf(cap + 0x104, 22.0)
    m.call(0x6F8A7570, ecx=cap)
    vec("T03", len(rig.bde) == 1 and rig.bde[0][0] == cap
        and rig.bde[0][1] == cap + 0xF8 and rig.bde[0][2] == cap + 0x100
        and m.r32(cap + 0x70) == 0xD0012 and len(rig.bcast) == 1
        and rig.bcast[0][1] == [11.0, 22.0]
        and rig.bcast[0][2:] == (1, 0x6FBF18E8, 1),
        f"out of stage & empty group -> MoveTo(home) order 0xd0012 + broadcast {rig.bcast}")
    rig.stage = 0

    # ===== Group P: CaptainAttack 0x6f8a6580 (1 vector) =====
    print("\n## Group P: CaptainAttack 0x6f8a6580")
    xp = m.alloc(4)
    yp = m.alloc(4)
    m.wf(xp, 1.5)
    m.wf(yp, -2.5)
    rig.reset_logs()
    m.w32(cap + 0x6C, 2)
    m.w32(cap + 0x64, 0)
    m.call(0x6F8A6580, args=(xp, yp), ecx=cap)
    vec("P01", rig.tdel == [cap + 0x98] and (m.r32(cap + 0x6C) & 2) == 0
        and m.r32(cap + 0x64) == 2 and len(rig.bcast) == 1
        and rig.bcast[0][1] == [1.5, -2.5] and rig.bcast[0][2:] == (1, 0x6FBF190C, 1),
        f"captain attack: cancel timer 0x98, state=2, clear retreat, broadcast {rig.bcast}")

    # ===== Group Z: PurchaseZeppelin 0x6f8aa0a0 (2 vectors) =====
    print("\n## Group Z: PurchaseZeppelin 0x6f8aa0a0")
    zepp = m.alloc(0x100)
    abil = m.alloc(0x40)
    m.w32(cap + 0x68, 0xC8)
    m.w32(cap + 0x34, 2)
    m.wf(cap + 0x44, 3.0, 4.0)
    rig.reset_logs()
    rig.null_pair(cap + 0x22C)
    rig.factory_ret = zepp
    rig.ability_ret = abil
    rig.add_abil_ret = 1
    m.call(0x6F8AA0A0, ecx=cap)
    want_f = [[0, 0, 0x10, 0xC8, 0xC, cap + 0x44, 2, 0xD, 0x1388, 0x1C, fcc("ngad"), 0x1F]]
    vec("Z01", rig.factory == want_f
        and rig.bind == [(cap + 0x22C, zepp)]
        and rig.abil == [(zepp, [0x4173656C, 0, 0, 1, 1])]
        and rig.addabil == [(abil, fcc("nzep"))]
        and rig.dispatch == [(cap, zepp, 1, 0x6FBF190C)],
        "no zeppelin -> factory('ngad') + bind + 'lseA' ability + 'nzep' add + order 0x6fbf190c")
    rig.reset_logs()
    rig.pair(cap + 0x22C, 0xE1, 0xE1, zepp)
    m.call(0x6F8AA0A0, ecx=cap)
    vec("Z02", rig.factory == [] and rig.bind == []
        and rig.abil == [(zepp, [0x4173656C, 0, 0, 1, 1])]
        and rig.addabil == [(abil, fcc("nzep"))] and len(rig.dispatch) == 1,
        "existing zeppelin -> skips factory/bind, still installs ability and orders")
    rig.null_pair(cap + 0x22C)

    # ===== Group S: SuicidePlayer 0x6f8ac150 (2 vectors) =====
    print("\n## Group S: SuicidePlayer 0x6f8ac150")
    rig.reset_logs()
    m.w32(cap + 0x6C, 0)
    m.w32(cap + 0x68, 0xC8)
    m.call(0x6F8AC150, args=(7, 1, 0), ecx=cap)
    vec("S01", m.r32(cap + 0x130) == 7 and (m.r32(cap + 0x6C) & 0x80)
        and (m.r32(cap + 0x6C) & 4) == 0
        and rig.factory == [[0x6F8AC550, cap, 0x11, 0xC8, 7, 0x1F]]
        and rig.tadd == [(cap + 0x98, [G_PAUSE_TAG, 0xD01C2, cap, 1, 0])]
        and m.r32(cap + 0x144) == 0xFFFFFFFF and m.r32(cap + 0x148) == 0xFFFFFFFF
        and m.r32(cap + 0x1D8) == 0xF423F,
        "arg3=0: target +0x130, 0x80 set, 0x4 clear, factory playerId branch, 0xd01c2 timer")
    rig.reset_logs()
    m.w32(cap + 0x6C, 0x80)
    m.call(0x6F8AC150, args=(9, 0, 1), ecx=cap)
    vec("S02", m.r32(cap + 0x130) == 9 and (m.r32(cap + 0x6C) & 0x80) == 0
        and (m.r32(cap + 0x6C) & 4)
        and rig.factory == [[0x6F8AC550, cap, 0x18, 9, 7, 0x1F]],
        "arg2=0/arg3=1: 0x80 clear, 0x4 set, factory target branch")

    # ===== Group E: StartGetEnemyBase 0x6f8a14d0 (1 vector) =====
    print("\n## Group E: StartGetEnemyBase 0x6f8a14d0")
    rig.reset_logs()
    m.call(0x6F8A14D0, ecx=rig.ai_player)
    vec("E01", rig.clear_list == [rig.ai_player + 0x2E0]
        and rig.factory == [[0x6F89B540, rig.ai_player, 0x11, 2, 7, 0x1F]]
        and m.r32(rig.ai_player + 0x2EC) == 1
        and rig.tadd == [(rig.ai_player + 0x80, [G_PAUSE_TAG, 0xD01C2, rig.ai_player, 1, 0])]
        and m.r32(rig.ai_player + 0x2F4) == 0xFFFFFFFF
        and m.r32(rig.ai_player + 0x2F0) == 0xFFFFFFFF
        and m.r32(rig.ai_player + 0x300) == 0xFFFFFFFF
        and m.r32(rig.ai_player + 0x2FC) == 0xFFFFFFFF
        and m.r32(rig.ai_player + 0x308) == 0xF423F
        and m.r32(rig.ai_player + 0x30C) == 0xF423F,
        "clears list, spawns 0x6f89b540 worker, sets +0x2ec, timer 0xd01c2, best/base slots")

    # ===== Group W: WaitGetEnemyBase 0x6f895be0 (2 vectors) =====
    print("\n## Group W: WaitGetEnemyBase 0x6f895be0")
    m.w32(rig.ai_player + 0x2EC, 0)
    w0 = m.call(0x6F895BE0)[0]
    m.w32(rig.ai_player + 0x2EC, 1)
    w1 = m.call(0x6F895BE0)[0]
    vec("W01", w0 == 0 and w1 == 1, f"reads [+0x2ec]: 0->{w0}, 1->{w1}")
    m.w32(rig.ai_player + 0x2EC, 0)

    # ===== Group G: GetCreepCamp 0x6f88fad0 -> 0x6f88f940 (3 vectors) =====
    print("\n## Group G: GetCreepCamp 0x6f88fad0/0x6f88f940 (min/max filter, air, handle)")
    creep_cap = m.alloc(0x80)
    rig.pair(rig.ai_player + 0x2AC, 0xC1, 0xC1, creep_cap)
    m.w32(creep_cap + 0x68, 2)
    m.w32(creep_cap + 0x34, 1)
    camps = m.alloc(8)
    camp = m.alloc(0x60)
    m.w32(camps, camp)
    m.w32(0x6FBF1834, camps)
    m.w32(camp + 0x24, 1)
    m.w32(camp + 0x34, 1)
    m.w32(camp + 0x68, 2)
    unit_c = m.alloc(0x200)
    rig.camp_unit = unit_c
    rig.camp_ignore = 0
    rig.camp_dist = 100
    rig.camp_air = 0
    rig.pos = (0.0, 0.0, 0.0)

    rig.reset_logs()
    m.w32(0x6FBF17E4, 0)
    g0 = m.call(0x6F88FAD0, args=(1, 5, 0))[0]
    vec("G01", g0 == 0 and rig.handle_new == [], "empty camp list -> 0, no handle creation")

    rig.reset_logs()
    m.w32(0x6FBF17E4, 1)
    rig.camp_level = 2
    g1 = m.call(0x6F88FAD0, args=(1, 5, 0))[0]
    vec("G02", g1 == 0xCAFE and rig.handle_new == [(rig.htbl, unit_c, 0)]
        and len(rig.tech_calls) == 0,
        f"level 2 in [1,5], air-ok -> best bucket, handle({hex(unit_c)},0) -> {hex(g1)}")

    rig.reset_logs()
    rig.camp_level = 6
    g2 = m.call(0x6F88FAD0, args=(1, 5, 0))[0]
    vec("G03", g2 == 0 and rig.handle_new == [],
        "level 6 > maxLevel 5 -> filtered out, returns 0")
    rig.camp_level = 0

    # ===== Group D: build-slot search gate 0x6f8a06c0 (1 vector) =====
    print("\n## Group D: place-building gate 0x6f8a06c0 -> 0x6f89e180")
    rig.build_gate = 1
    eax, _ = m.call(0x6F8A06C0, args=(0, 0), ecx=rig.ai_player)
    vec("D01", eax == 0, "0x6f89e180 gate true -> 0x6f8a06c0 returns 0 (no site search)")

    # ===== Group R: stage radius 0x6f8a7de0 (2 vectors) =====
    print("\n## Group R: stage radius 0x6f8a7de0 (thr<100 -> [0x6fbf1930] radius)")
    rcap = m.alloc(0x100)
    vt = m.alloc(0x100)
    m.w32(vt + 0xB8, V_STUB_XOR_EAX)
    m.w32(rcap, vt)
    ax = m.alloc(4)
    ay = m.alloc(4)
    thr = m.alloc(4)
    m.wf(ax, 10.0)
    m.wf(ay, 0.0)
    m.wf(thr, 50.0)
    rig.pos = (0.0, 0.0, 0.0)
    rig.dist = 20.0
    r1, _ = m.call(0x6F8A7DE0, args=(ax, ay, thr), ecx=rcap)
    rig.dist = 80.0
    r2, _ = m.call(0x6F8A7DE0, args=(ax, ay, thr), ecx=rcap)
    vec("R01", r1 == 1 and r2 == 0,
        f"own pos(0,0), target(10,0), radius 60 -> dist20={r1}, dist80={r2}")

    # ===== Group X: AttackMoveXY 0x6f8a4fa0 (1 vector) =====
    print("\n## Group X: AttackMoveXY 0x6f8a4fa0")
    rig.reset_logs()
    xcap = rig.cap
    m.w32(xcap + 0x68, rig.player0)
    m.w32(xcap + 0x6C, 2)
    m.w32(xcap + 0x64, 0)
    m.call(0x6F8A4FA0, args=(10, 20), ecx=xcap)
    vec("X01", m.r32(xcap + 0x64) == 2 and (m.r32(xcap + 0x6C) & 2) == 0
        and len(rig.bcast) == 1 and rig.bcast[0][1] == [10.0, 20.0]
        and rig.bcast[0][2:] == (1, 0x6FBF190C, 1)
        and rig.move == [(rig.player0, xcap + 0x238)],
        f"attack-move: state=2, clear retreat, broadcast {rig.bcast}, ping target {rig.move}")

    # ===== Group L: LoadZepWave 0x6f8a8910 (1 vector) =====
    print("\n## Group L: LoadZepWave 0x6f8a8910 (empty group)")
    rig.reset_logs()
    lcap = m.alloc(0x200)
    rig.null_pair(lcap + 0xAC)
    eax, _ = m.call(0x6F8A8910, args=(10, 20), ecx=lcap)
    vec("L01", eax == 0xFFFFFFFF and rig.bcast == [] and rig.dispatch == [],
        f"empty captain group -> -1 sentinel, no unload orders, no broadcast (eax={eax})")

    print(f"\nSUMMARY: VECTORS={passed + failed} PASS={passed} FAIL={failed}")
    sys.exit(0 if failed == 0 else 1)


if __name__ == "__main__":
    main()
