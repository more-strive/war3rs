# -*- coding: utf-8 -*-
"""E-0257 Supplement 7 + E-0258 Supplement 1 true-byte execution probe (uc_emu32).
  Q1 (Attack Domain, >=36 vectors):
    A1: FUN_6f17a710 (HASHKEY_4CC::Hash) bit-exact vs independent Python model
    A2: FUN_6f327020 (UnitUIDef) & FUN_6f322c30 (AbilityUIDef) hash lookup + EDX-unused proof
    A3: FUN_6f691240 byte33 polarity ('A'..='Z' -> 0x400000 TARGET_HERO, else 0x800000 TARGET_NONHERO)
    A4: FUN_6f6bd110 projectile launch orchestrator ('+agl' handle tag, bitfield packing, vt+0x170/vt+0x40)
    A5: FUN_6f47efd0 & FUN_6f47f220 (CAbilityAttack::Execute post-assembly helpers)
    A6: FUN_6f1c4fe0 (ALLIANCE_PASSIVE +0x38) & FUN_6f1ccfd0 (ALLIANCE_SHARED_SPELLS +0x78)
  Q2 (Resource Gather Domain, >=38 vectors):
    B1: FUN_6f668e40 unit race lookup (Human=1, Orc=2, Undead=3, NightElf=4, miss=0)
    B2: CAbilityBlightedGoldMine::vt+0x2f4 (0x6f4a0440) UD race / owner / 'Buns' Unsummon / silence gates
    B3: CAbilityEntangledGoldMine::vt+0x2f4 (0x6f528100) NE race / 'ewsp' Wisp / owner gates
    B4: CAbilityGoldMine::vt+0x2f4 (0x6f5ac320) 0xf Neutral Passive / mutual ally / under-construction / forward
    B5: CAbilityBlightedGoldMine::IsFull (0x6f4cc0e0) & PossessedMine::SetRate (0x6f4cbe90) 5-slot scaling
    B6: PossessedMine::OnGoldTick (0x6f4d22f0) & GoldMine::TakeGold (0x6f5c8d80) crediting/low-gold/depletion
    B7: CAbilityHarvest::AddGoldCap (0x6f3de190) & AddLumberCap (0x6f3de1c0) non-zero gate
    B8: CAbilityAcolyteHarvest::CheckTarget (0x6f3df040) & Harvest::CheckTreeTarget (0x6f3e1ec0)
"""
import argparse
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
_PYLIB = os.path.join(ROOT, ".local", "pylib")
if os.path.isdir(_PYLIB) and _PYLIB not in sys.path:
    sys.path.insert(0, _PYLIB)

import uc_emu32 as uc  # noqa: E402
from unicorn.x86_const import UC_X86_REG_ECX, UC_X86_REG_EDX  # noqa: E402

GAME_PATH = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
OUT_PATH = os.path.join(ROOT, "evidence", "summaries", "e0257-e0258-attack-gather-emu.txt")
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

HASH_LUT = [
    0x98AA3D0C, 0xF67BCA9E, 0xC46CA84C, 0x2AC9D845,
    0x9A1CF1DD, 0x6450148E, 0x8516213D, 0xC0882BBF,
    0xF10C2A9C, 0x9D7CF013, 0xCD845F5E, 0x1D4BD837,
    0x1055F69A, 0xA6A87DCD, 0x312D8D9E, 0x645A1CEC,
]


def fourcc(s: str) -> int:
    b = s.encode("ascii")
    return (b[0] << 24) | (b[1] << 16) | (b[2] << 8) | b[3]


def py_hash_4cc(v: int) -> int:
    ebx = v & 0xFFFFFFFF
    esi = 0x7FED7FED
    edi = 0xEEEEEEEE
    while ebx:
        edx = ebx & 0xFF
        esi = (esi + edi) & 0xFFFFFFFF
        ebx >>= 8
        hi = edx >> 4
        lo = edx & 0xF
        diff = (HASH_LUT[hi] - HASH_LUT[lo]) & 0xFFFFFFFF
        esi ^= diff
        ecx = (((edi << 5) & 0xFFFFFFFF) + edx + edi) & 0xFFFFFFFF
        edi = (esi + 3 + ecx) & 0xFFFFFFFF
    return esi


def f32u(u: int) -> float:
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def u32f(x: float) -> int:
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def make_machine():
    m = uc.Machine(GAME_PATH)
    names = {slot: (d, n) for d, n, slot, _ in m.imports}

    def tslot(va):
        assert m.r(va, 2) == b"\xff\x25", hex(va)
        return m.r32(va + 2)

    m.install_engine_alloc(names[tslot(0x6F120628)], names[tslot(0x6F1205CE)])
    m.set_import(("MSVCR120.dll", "memset"), lambda mm, ab: (
        mm.mu.mem_write(mm.r32(ab), bytes([mm.r32(ab + 4) & 0xFF]) * mm.r32(ab + 8)) if mm.r32(ab + 8) else None,
        mm.r32(ab),
    )[1:] and (0, mm.r32(ab)))
    m.mu.mem_map(0, 0x1000)
    m.w32(0, 0xFFFFFFFF)
    # CRT soft-float constants
    m.wf(0x6FBB81D0, -1.0)
    m.wf(0x6FBB81D4, 0.0)
    m.wf(0x6FBB81D8, 1.0)
    m.wf(0x6FBB81DC, 2.0)
    m.wf(0x6FB59398, 0.001)
    m.wf(0x6FB5939C, 0.01)
    m.w32(0x6FB6A774, 0x12345678)

    # Dedicated executable stub page for synthetic vtable methods
    stub_base = 0x05000000
    m.mu.mem_map(stub_base, 0x10000)
    stub_cursor = [stub_base]

    def _hook(addr, fn, argc=0):
        def _cb(mm, ab, _fn=fn, _argc=argc):
            res = _fn(mm, ab)
            if isinstance(res, tuple):
                return res
            return (_argc, int(res or 0) & 0xFFFFFFFF)
        m.add_func_hook(addr, _cb)

    def _make_stub(fn, argc=0):
        addr = stub_cursor[0]
        stub_cursor[0] += 8
        m.w(addr, b"\x90\x90\x90\x90\xc3\x90\x90\x90")
        _hook(addr, fn, argc=argc)
        return addr

    m.hook = _hook
    m.make_stub = _make_stub

    orig_call = m.call
    m.call = lambda entry, args=(), ecx=None, edx=None, max_insns=2000000: orig_call(
        entry, args=args, ecx=ecx, edx=edx, max_insns=max_insns
    )[0]
    return m


def make_vtable(m, slots: dict[int, tuple[int, callable]]):
    vt = m.alloc(0x400)
    for off, (argc, fn) in slots.items():
        stub = m.make_stub(fn, argc=argc)
        m.w32(vt + off, stub)
    return vt


class Runner:
    def __init__(self):
        self.lines = []
        self.passed = 0
        self.failed = 0
        self.q1_cnt = 0
        self.q2_cnt = 0

    def emit(self, s: str = ""):
        self.lines.append(s)

    def chk(self, group: str, tag: str, cond: bool, detail: str = ""):
        if group == "Q1":
            self.q1_cnt += 1
        elif group == "Q2":
            self.q2_cnt += 1
        if cond:
            self.passed += 1
            self.lines.append(f"[PASS] {tag}" + (f" | {detail}" if detail else ""))
        else:
            self.failed += 1
            self.lines.append(f"[FAIL] {tag}" + (f" | {detail}" if detail else ""))


def run_q1(r: Runner):
    r.emit("\n## SECTION Q1: Attack Domain True-Byte Vectors (E-0257 Supplement 7)")
    m = make_machine()

    # --- A1: FUN_6f17a710 HASHKEY_4CC::Hash (6 vectors) ---
    buf = m.alloc(16)
    for name, val in [
        ("hfoo", fourcc("hfoo")), ("Hpal", fourcc("Hpal")),
        ("ewsp", fourcc("ewsp")), ("uaco", fourcc("uaco")),
        ("Abgm", fourcc("Abgm")), ("zero", 0),
    ]:
        m.w32(buf, val)
        got = m.call(0x6F17A710, ecx=buf)
        exp = py_hash_4cc(val)
        r.chk("Q1", f"Q1_A1_HASH_{name}", got == exp, f"got=0x{got:08x} exp=0x{exp:08x}")

    # --- A2: FUN_6f327020 (UnitUIDef) & FUN_6f322c30 (AbilityUIDef) + EDX unused (6 vectors) ---
    state = {"u_alloc_ret": 0, "a_alloc_ret": 0, "u_init_calls": 0, "a_init_calls": 0}
    m.hook(0x6F32D970, lambda mm, ab: (3, state["u_alloc_ret"]), argc=3)
    m.hook(0x6F32D330, lambda mm, ab: (3, state["a_alloc_ret"]), argc=3)

    # Set up 8-bucket UnitUIDef table @ 0x6fbe6130 / mask 7 @ 0x6fbe6138
    u_bkts = m.alloc(8 * 12)
    m.w32(0x6FBE6130, u_bkts)
    m.w32(0x6FBE6138, 7)
    u_node = m.alloc(0x40)
    k_hfoo = fourcc("hfoo")
    h_hfoo = py_hash_4cc(k_hfoo)
    m.w32(u_node + 4, h_hfoo)
    m.w32(u_node + 0x18, k_hfoo)
    m.w32(u_bkts + (h_hfoo & 7) * 12 + 8, u_node)
    got_hit1 = m.call(0x6F327020, ecx=k_hfoo, edx=0xDEADBEEF)
    got_hit2 = m.call(0x6F327020, ecx=k_hfoo, edx=0x13572468)
    r.chk("Q1", "Q1_A2_UNIT_UI_HIT_EDX_IGNORED_1", got_hit1 == u_node, f"ret=0x{got_hit1:08x}")
    r.chk("Q1", "Q1_A2_UNIT_UI_HIT_EDX_IGNORED_2", got_hit2 == u_node, f"ret=0x{got_hit2:08x}")
    # Miss path triggers 0x6f32d970 + vt[0](key)
    u_new = m.alloc(0x40)
    u_vt = make_vtable(m, {0: (1, lambda mm, ab: (state.__setitem__("u_init_calls", state["u_init_calls"] + 1) or 0))})
    m.w32(u_new, u_vt)
    state["u_alloc_ret"] = u_new
    got_miss = m.call(0x6F327020, ecx=fourcc("Hpal"), edx=0xCAFEBABE)
    r.chk("Q1", "Q1_A2_UNIT_UI_MISS_LAZY_INIT", got_miss == u_new and m.r32(u_new + 0x18) == fourcc("Hpal") and state["u_init_calls"] == 1,
          f"ret=0x{got_miss:08x} key=0x{m.r32(u_new+0x18):08x} inits={state['u_init_calls']}")

    # Same for AbilityUIDef @ 0x6fbe6158 / mask 7 @ 0x6fbe6160
    a_bkts = m.alloc(8 * 12)
    m.w32(0x6FBE6158, a_bkts)
    m.w32(0x6FBE6160, 7)
    a_node = m.alloc(0x40)
    k_abgm = fourcc("Abgm")
    h_abgm = py_hash_4cc(k_abgm)
    m.w32(a_node + 4, h_abgm)
    m.w32(a_node + 0x18, k_abgm)
    m.w32(a_bkts + (h_abgm & 7) * 12 + 8, a_node)
    got_a1 = m.call(0x6F322C30, ecx=k_abgm, edx=0xBADF00D)
    got_a2 = m.call(0x6F322C30, ecx=k_abgm, edx=0)
    r.chk("Q1", "Q1_A2_ABIL_UI_HIT_EDX_IGNORED_1", got_a1 == a_node, f"ret=0x{got_a1:08x}")
    r.chk("Q1", "Q1_A2_ABIL_UI_HIT_EDX_IGNORED_2", got_a2 == a_node, f"ret=0x{got_a2:08x}")
    a_new = m.alloc(0x40)
    a_vt = make_vtable(m, {0: (1, lambda mm, ab: (state.__setitem__("a_init_calls", state["a_init_calls"] + 1) or 0))})
    m.w32(a_new, a_vt)
    state["a_alloc_ret"] = a_new
    got_amiss = m.call(0x6F322C30, ecx=fourcc("Aaha"), edx=0x99999999)
    r.chk("Q1", "Q1_A2_ABIL_UI_MISS_LAZY_INIT", got_amiss == a_new and m.r32(a_new + 0x18) == fourcc("Aaha") and state["a_init_calls"] == 1,
          f"ret=0x{got_amiss:08x} key=0x{m.r32(a_new+0x18):08x}")

    # --- A3: FUN_6f691240 byte33 polarity & bit assembly (8 vectors) ---
    unit_vt = make_vtable(m, {0x1C: (0, lambda mm, ab: 0x2B773375)})  # CUnit class tag
    u = m.alloc(0x300)
    m.w32(u, unit_vt)
    for label, b33, exp_bit in [
        ("HERO_A_0x41", 0x41, 0x400000),
        ("HERO_H_0x48", 0x48, 0x400000),
        ("HERO_Z_0x5A", 0x5A, 0x400000),
        ("NONHERO_AT_0x40", 0x40, 0x800000),
        ("NONHERO_LBRK_0x5B", 0x5B, 0x800000),
        ("NONHERO_h_0x68", 0x68, 0x800000),
        ("NONHERO_0x00", 0x00, 0x800000),
        ("NONHERO_0xFF", 0xFF, 0x800000),
    ]:
        m.w32(u + 0x20, 0)
        m.w32(u + 0x30, b33 << 24)  # byte at +0x33
        m.w32(u + 0x5C, 0)
        m.w32(u + 0x248, 0)
        m.w32(u + 0x24C, 0)
        bits = m.call(0x6F691240, ecx=u)
        r.chk("Q1", f"Q1_A3_BYTE33_{label}", (bits & 0xC00000) == exp_bit, f"b33=0x{b33:02x} bits=0x{bits:08x}")

    # --- A4: FUN_6f6bd110 projectile launch orchestrator & '+agl' tag (6 vectors) ---
    m_p = make_machine()
    p_st = {"vt40_calls": 0, "vt170": -2, "is_unit": 1, "handle_ret": 0, "type_ret": 0x42, "ea60_0": 0, "ea60_1": 0, "e8f0": 0}
    m_p.hook(0x6F037350, lambda mm, ab: p_st["handle_ret"], argc=0)
    # Stub matrix & effect prep helpers called inside 0x6f6bd110 (exact ret N/4)
    pos_dummy = m_p.alloc(0x100)
    m_p.hook(0x6F6A0AD0, lambda mm, ab: pos_dummy, argc=0)
    for h_va, argc in [
        (0x6F185250, 0), (0x6F185A10, 0), (0x6F186F10, 3), (0x6F185220, 0),
        (0x6F185A40, 0), (0x6F186F20, 1), (0x6F1859D0, 0), (0x6F186EC0, 9),
        (0x6F185A60, 0), (0x6F186F80, 1), (0x6F186D40, 1),
        (0x6F03B630, 1), (0x6F03F350, 1), (0x6F03F480, 1), (0x6F03EDD0, 0),
        (0x6F02FBF0, 0), (0x6F66EA60, 1), (0x6F66E8F0, 0), (0x6F76DAF0, 0),
        (0x6F1D3600, 1), (0x6F6364C0, 0),
    ]:
        if h_va == 0x6F02FBF0:
            m_p.hook(h_va, lambda mm, ab: p_st["is_unit"], argc=0)
        elif h_va == 0x6F66EA60:
            m_p.hook(h_va, lambda mm, ab: p_st["ea60_1"] if mm.r32(ab) else p_st["ea60_0"], argc=1)
        elif h_va == 0x6F66E8F0:
            m_p.hook(h_va, lambda mm, ab: p_st["e8f0"], argc=0)
        elif h_va == 0x6F1D3600:
            m_p.hook(h_va, lambda mm, ab: (mm.w32(mm.mu.reg_read(UC_X86_REG_ECX), 0) or 0), argc=1)
        elif h_va == 0x6F6364C0:
            m_p.hook(h_va, lambda mm, ab: 0x33445566, argc=0)
        else:
            m_p.hook(h_va, lambda mm, ab: 0, argc=argc)

    proj_vt = make_vtable(m_p, {0x40: (0, lambda mm, ab: (p_st.__setitem__("vt40_calls", p_st["vt40_calls"] + 1) or 0))})
    tgt_vt = make_vtable(m_p, {
        0x1C: (0, lambda mm, ab: 0x2B773375 if p_st["is_unit"] else 0x11111111),
        0xEC: (0, lambda mm, ab: 3),  # player slot 3
        0x114: (0, lambda mm, ab: 0x12),
        0x13C: (0, lambda mm, ab: 0),
        0x160: (0, lambda mm, ab: p_st["type_ret"]),
        0x170: (0, lambda mm, ab: p_st["vt170"] & 0xFFFFFFFF),
    })

    def run_6bd110(tag_val, is_unit, b33, vt170, dead_flag, arg4=7):
        proj = m_p.alloc(0x100)
        m_p.w32(proj, proj_vt)
        tgt = m_p.alloc(0x300)
        m_p.w32(tgt, tgt_vt)
        m_p.w32(tgt + 4, 2)
        m_p.w32(tgt + 0x0C, 0x111)
        m_p.w32(tgt + 0x10, 0x222)
        m_p.w32(tgt + 0x30, b33 << 24)
        m_p.w32(tgt + 0x5C, 0x100 if dead_flag else 0)
        m_p.w32(tgt + 0x2D0, 0xFFFFFFFF)  # +0xb4*4 = +0x2d0
        owner_obj = m_p.alloc(0x40)
        m_p.w32(owner_obj + 0x0C, tag_val or 0)
        m_p.w32(owner_obj + 0x14, 0xAAAA1111)
        m_p.w32(owner_obj + 0x18, 0xBBBB2222)
        p_st["handle_ret"] = owner_obj if tag_val is not None else 0
        p_st["is_unit"] = is_unit
        p_st["vt170"] = vt170
        p_st["vt40_calls"] = 0
        vec_in = m_p.alloc(0x20)
        m_p.call(0x6F6BD110, args=(tgt, vec_in, 0, 0, arg4), ecx=proj)
        return proj

    p1 = run_6bd110(0x2B61676C, 1, ord("H"), -2, False, arg4=9)
    r.chk("Q1", "Q1_A4_6BD110_AGL_HERO_UNIT",
          m_p.r32(p1 + 0x20) == 0xAAAA1111 and m_p.r32(p1 + 0x24) == 0xBBBB2222
          and (m_p.r32(p1 + 0x58) & 0x3C00000) == 0x1400000
          and m_p.r32(p1 + 0x40) == 0xFFFFFFFE and (m_p.r32(p1 + 0x48) >> 16) == 9
          and p_st["vt40_calls"] == 1,
          f"h=({m_p.r32(p1+0x20):x},{m_p.r32(p1+0x24):x}) bits=0x{m_p.r32(p1+0x58):08x} +40=0x{m_p.r32(p1+0x40):x}")
    p2 = run_6bd110(0x12345678, 1, ord("h"), 0, False, arg4=5)
    r.chk("Q1", "Q1_A4_6BD110_NON_AGL_TAG",
          m_p.r32(p2 + 0x20) == 0xFFFFFFFF and m_p.r32(p2 + 0x24) == 0xFFFFFFFF and m_p.r32(p2 + 0x40) == 1,
          f"h=({m_p.r32(p2+0x20):x},{m_p.r32(p2+0x24):x}) +40={m_p.r32(p2+0x40)}")
    p3 = run_6bd110(None, 1, ord("h"), -3, False, arg4=2)
    r.chk("Q1", "Q1_A4_6BD110_NULL_OWNER_VT170_M3",
          m_p.r32(p3 + 0x20) == 0xFFFFFFFF and (m_p.r32(p3 + 0x58) & 0x3C00000) == 0x1800000
          and m_p.r32(p3 + 0x40) == 0xFFFFFFFD,
          f"bits=0x{m_p.r32(p3+0x58):08x} +40=0x{m_p.r32(p3+0x40):x}")
    p4 = run_6bd110(0x2B61676C, 1, ord("H"), 5, True, arg4=3)  # dead bit 0x2000000 masked out by &0xfdffffff|0x1000000
    r.chk("Q1", "Q1_A4_6BD110_DEAD_BIT_CLEARED_FORCE_ALIVE",
          (m_p.r32(p4 + 0x58) & 0x3000000) == 0x1000000 and m_p.r32(p4 + 0x40) == 1,
          f"bits=0x{m_p.r32(p4+0x58):08x}")
    p5 = run_6bd110(0x2B61676C, 0, ord("h"), 0, False, arg4=4)  # non-CUnit branch
    r.chk("Q1", "Q1_A4_6BD110_NON_UNIT_BRANCH",
          (m_p.r32(p5 + 0x48) & 0xFFFF) == 0x400 and m_p.r32(p5 + 0x5C) == 0 and m_p.r32(p5 + 0x60) == 0x33445566,
          f"w48=0x{m_p.r32(p5+0x48)&0xffff:x} +5c={m_p.r32(p5+0x5c)} +60=0x{m_p.r32(p5+0x60):x}")
    p6 = run_6bd110(0x2B61676C, 1, ord("Z"), -2, False, arg4=11)
    r.chk("Q1", "Q1_A4_6BD110_HERO_Z_BOUNDARY",
          (m_p.r32(p6 + 0x58) & 0xC00000) == 0x400000 and (m_p.r32(p6 + 0x48) & 0xFF) == 3,
          f"bits=0x{m_p.r32(p6+0x58):08x} slot={m_p.r32(p6+0x48)&0xff}")

    # --- A5: FUN_6f47efd0 & FUN_6f47f220 Execute post-assembly helpers (4 vectors) ---
    src = m.alloc(0x80)
    dst = m.alloc(0x80)
    m.w32(src + 0x0C, 0x11)
    m.wf(src + 0x10, 50.0)
    m.w32(src + 0x14, 0x22)
    m.wf(src + 0x18, 12.5)
    m.w32(src + 0x1C, 0x33)
    m.w32(src + 0x20, 0x44)
    m.call(0x6F47EFD0, args=(dst, src))
    r.chk("Q1", "Q1_A5_EFD0_SUB_AND_COPY_6_FIELDS",
          abs(f32u(m.r32(dst + 0x44)) - 37.5) < 1e-4
          and m.r32(dst + 0x3C) == 0x22 and abs(f32u(m.r32(dst + 0x48)) - 12.5) < 1e-4
          and m.r32(dst + 0x40) == 0x33 and m.r32(dst + 0x58) == 0x44 and m.r32(dst + 0x60) == 0x11,
          f"diff={f32u(m.r32(dst+0x44)):.2f}")
    m.wf(src + 0x10, 10.0)
    m.wf(src + 0x18, 25.0)
    m.call(0x6F47EFD0, args=(dst, src))
    r.chk("Q1", "Q1_A5_EFD0_NEGATIVE_DIFF", abs(f32u(m.r32(dst + 0x44)) - (-15.0)) < 1e-4,
          f"diff={f32u(m.r32(dst+0x44)):.2f}")

    sp_src = m.alloc(0x80)
    sp_dst = m.alloc(0x40)
    m.w32(sp_src + 0x20, 0xAA55)
    m.wf(sp_src + 0x28, 100.0)
    m.wf(sp_src + 0x30, 200.0)
    m.wf(sp_src + 0x38, 300.0)
    m.wf(sp_src + 0x40, 0.5)
    m.wf(sp_src + 0x48, 0.25)
    m.call(0x6F47F220, args=(sp_dst, sp_src))
    r.chk("Q1", "Q1_A5_F220_SPLASH_NONNULL",
          m.r32(sp_dst) == 0xAA55 and f32u(m.r32(sp_dst + 0x0C)) == 100.0
          and f32u(m.r32(sp_dst + 0x10)) == 200.0 and f32u(m.r32(sp_dst + 0x14)) == 300.0
          and f32u(m.r32(sp_dst + 4)) == 0.5 and f32u(m.r32(sp_dst + 8)) == 0.25,
          "all 6 splash fields exact")
    m.call(0x6F47F220, args=(sp_dst, 0))
    r.chk("Q1", "Q1_A5_F220_SPLASH_NULL_ZERO",
          all(m.r32(sp_dst + off) == 0 for off in (0, 4, 8, 12, 16, 20)), "null->all 0.0f")

    # --- A6: FUN_6f1c4fe0 (+0x38 ALLIANCE_PASSIVE) & FUN_6f1ccfd0 (+0x78 ALLIANCE_SHARED_SPELLS) (6 vectors) ---
    # 0x6f039860 resolves handle ([ecx+8],[ecx+0xc]) via 0x6f037350 and reads [obj+0x78].
    m_al = make_machine()
    gs = m_al.alloc(0x100)
    pl0 = m_al.alloc(0x100)
    pl1 = m_al.alloc(0x100)
    al0 = m_al.alloc(0x100)
    al1 = m_al.alloc(0x100)
    m_al.w32(gs + 0x58 + 0 * 4, pl0)
    m_al.w32(gs + 0x58 + 1 * 4, pl1)
    m_al.w32(pl0 + 0x38, al0)
    m_al.w32(pl1 + 0x38, al1)
    # Build real handle-indexed stat objects returned by 0x6f037350
    stat_objs = {}
    for sid, mask in [(1, 1 << 1), (2, 0), (3, 0), (4, 1 << 0)]:
        so = m_al.alloc(0x80)
        m_al.w32(so + 0x78, mask)
        stat_objs[sid] = so
    m_al.w32(al0 + 0x38 + 8, 1); m_al.w32(al0 + 0x38 + 0x0C, 1)  # slot0 PASSIVE -> bit1=1
    m_al.w32(al0 + 0x78 + 8, 2); m_al.w32(al0 + 0x78 + 0x0C, 2)  # slot0 SHARED_SPELLS -> 0
    m_al.w32(al1 + 0x38 + 8, 3); m_al.w32(al1 + 0x38 + 0x0C, 3)  # slot1 PASSIVE -> 0
    m_al.w32(al1 + 0x78 + 8, 4); m_al.w32(al1 + 0x78 + 0x0C, 4)  # slot1 SHARED_SPELLS -> bit0=1
    m_al.hook(0x6F037350, lambda mm, ab: stat_objs.get(mm.mu.reg_read(UC_X86_REG_ECX), 0), argc=0)
    for tag, fn, a, b, exp in [
        ("PASSIVE_0_1_ON", 0x6F1C4FE0, 0, 1, 1),
        ("SHARED_0_1_OFF", 0x6F1CCFD0, 0, 1, 0),
        ("PASSIVE_1_0_OFF", 0x6F1C4FE0, 1, 0, 0),
        ("SHARED_1_0_ON", 0x6F1CCFD0, 1, 0, 1),
        ("PASSIVE_0_2_OFF", 0x6F1C4FE0, 0, 2, 0),
        ("SHARED_1_3_OFF", 0x6F1CCFD0, 1, 3, 0),
    ]:
        got = m_al.call(fn, args=(a, b), ecx=gs)
        r.chk("Q1", f"Q1_A6_{tag}", got == exp, f"got={got} exp={exp}")


def run_q2(r: Runner):
    r.emit("\n## SECTION Q2: Resource Gather Domain True-Byte Vectors (E-0258 Supplement 1)")
    m = make_machine()

    # --- B1: FUN_6f668e40 unit race table lookup (5 vectors) ---
    race_bkts = m.alloc(16 * 12)
    m.w32(0x6FBEC48C, race_bkts)
    m.w32(0x6FBEC494, 15)
    for k_str, race_val in [("hpea", 1), ("opeo", 2), ("uaco", 3), ("ewsp", 4), ("earc", 4)]:
        k = fourcc(k_str)
        h = py_hash_4cc(k)
        node = m.alloc(0x200)
        m.w32(node + 0, h)
        m.w32(node + 0x14, k)
        m.w32(node + 0x1C0, race_val)
        b = race_bkts + (h & 15) * 12
        # prepend in bucket chain using offset +0x04 -> next? node offset in bucket[0]=0 -> [node+4]=prev_head
        prev = m.r32(b + 8)
        m.w32(b + 0, 0)
        m.w32(node + 4, prev)
        m.w32(b + 8, node)
    for k_str, exp in [("hpea", 1), ("opeo", 2), ("uaco", 3), ("ewsp", 4), ("xxxx", 0)]:
        got = m.call(0x6F668E40, ecx=fourcc(k_str))
        r.chk("Q2", f"Q2_B1_RACE_{k_str}", got == exp, f"race={got} exp={exp}")

    # --- B2: CAbilityBlightedGoldMine::vt+0x2f4 (0x6f4a0440) (5 vectors) ---
    b_st = {"mine_owner": 2, "harv_owner": 2, "has_buns": 0}
    m.hook(0x6F46F440, lambda mm, ab: (b_st["has_buns"] if mm.r32(ab) == 0x42756E73 else b_st.get("find_ret", 0)), argc=5)
    mine_u_vt = make_vtable(m, {0xEC: (0, lambda mm, ab: b_st["mine_owner"])})
    harv_u_vt = make_vtable(m, {0xEC: (0, lambda mm, ab: b_st["harv_owner"])})
    mine_u = m.alloc(0x100)
    m.w32(mine_u, mine_u_vt)
    harv_u = m.alloc(0x100)
    m.w32(harv_u, harv_u_vt)
    abgm = m.alloc(0x100)
    m.w32(abgm + 0x30, mine_u)

    for tag, h_type, h_own, buns, sil, exp in [
        ("NON_UD_0x22", "hpea", 2, 0, 0, 0x22),
        ("ENEMY_OWNER_0x2B", "uaco", 5, 0, 0, 0x2B),
        ("UNSUMMON_BUNS_0xA1", "uaco", 2, 1, 0, 0xA1),
        ("UD_VALID_OK_0", "uaco", 2, 0, 0, 0),
        ("BASE_6F5AC4C0_NO_SILENCE_GATE", "uaco", 2, 0, 1, 0),
    ]:
        m.w32(harv_u + 0x30, fourcc(h_type))
        b_st["harv_owner"] = h_own
        b_st["has_buns"] = buns
        m.w32(abgm + 0x3C, sil)
        got = m.call(0x6F4A0440, args=(harv_u,), ecx=abgm)
        r.chk("Q2", f"Q2_B2_ABGM_{tag}", got == exp, f"got=0x{got:x} exp=0x{exp:x}")

    # --- B3: CAbilityEntangledGoldMine::vt+0x2f4 (0x6f528100) (4 vectors) ---
    aegm = m.alloc(0x100)
    m.w32(aegm + 0x30, mine_u)
    m.w32(aegm + 0x3C, 0)
    for tag, h_type, h_own, exp in [
        ("NON_NE_0x21", "hpea", 2, 0x21),
        ("NE_NON_WISP_0x23", "earc", 2, 0x23),
        ("ENEMY_WISP_0x2B", "ewsp", 5, 0x2B),
        ("OWN_WISP_OK_0", "ewsp", 2, 0),
    ]:
        m.w32(harv_u + 0x30, fourcc(h_type))
        b_st["harv_owner"] = h_own
        got = m.call(0x6F528100, args=(harv_u,), ecx=aegm)
        r.chk("Q2", f"Q2_B3_AEGM_{tag}", got == exp, f"got=0x{got:x} exp=0x{exp:x}")

    # --- B4: CAbilityGoldMine::vt+0x2f4 (0x6f5ac320) (6 vectors) ---
    ally_pairs = set()
    m.hook(0x6F1CCE70, lambda mm, ab: (1 if (mm.r32(ab), mm.r32(ab + 4)) in ally_pairs else 0), argc=2)
    m.w32(0x6FBE4238, m.alloc(0x40))
    fwd_ret = {"val": 0x77}
    fwd_agmb_vt = make_vtable(m, {0x2F4: (1, lambda mm, ab: fwd_ret["val"])})
    fwd_agmb = m.alloc(0x40)
    m.w32(fwd_agmb, fwd_agmb_vt)
    fwd_u_vt = make_vtable(m, {0x1C: (0, lambda mm, ab: 0x2B773375)})
    fwd_mine_u = m.alloc(0x40)
    m.w32(fwd_mine_u, fwd_u_vt)
    m.w32(fwd_mine_u + 4, 2)
    m.hook(0x6F044150, lambda mm, ab: fwd_mine_u, argc=0)

    agld = m.alloc(0x100)
    m.w32(agld + 0x30, mine_u)
    m.w32(agld + 0xCC, 0xFFFFFFFF)
    m.w32(agld + 0xD0, 0xFFFFFFFF)
    m.w32(agld + 0x3C, 0)
    m.w32(mine_u + 0x5C, 0)

    # 1. Under construction -> 0x31; silenced (+0x3c > 0) -> 0xdd
    m.w32(mine_u + 0x5C, 0x2000000)
    r.chk("Q2", "Q2_B4_AGLD_UNDER_CONST_0x31", m.call(0x6F5AC320, args=(harv_u,), ecx=agld) == 0x31, "0x31")
    m.w32(mine_u + 0x5C, 0)
    m.w32(agld + 0x3C, 1)
    r.chk("Q2", "Q2_B4_AGLD_SILENCED_0xDD", m.call(0x6F5AC320, args=(harv_u,), ecx=agld) == 0xDD, "0xdd")
    m.w32(agld + 0x3C, 0)
    # 2. Neutral Passive (0xf) mine allows any player
    m.w32(agld + 0xAC, 0xF)
    b_st["harv_owner"] = 1
    r.chk("Q2", "Q2_B4_AGLD_NEUTRAL_MINE_0xF_OK", m.call(0x6F5AC320, args=(harv_u,), ecx=agld) == 0, "0")
    # 3. Neutral harvester (0xf) allowed on player-owned mine
    m.w32(agld + 0xAC, 2)
    b_st["harv_owner"] = 0xF
    r.chk("Q2", "Q2_B4_AGLD_NEUTRAL_HARV_0xF_OK", m.call(0x6F5AC320, args=(harv_u,), ecx=agld) == 0, "0")
    # 4. Mutual allies allowed
    b_st["harv_owner"] = 3
    ally_pairs.clear()
    ally_pairs.add((2, 3))
    ally_pairs.add((3, 2))
    r.chk("Q2", "Q2_B4_AGLD_MUTUAL_ALLY_OK", m.call(0x6F5AC320, args=(harv_u,), ecx=agld) == 0, "0")
    # 5. One-way ally rejected -> 0x2b
    ally_pairs.discard((3, 2))
    r.chk("Q2", "Q2_B4_AGLD_ONEWAY_ALLY_0x2B", m.call(0x6F5AC320, args=(harv_u,), ecx=agld) == 0x2B, "0x2b")
    # 6. Possessing mine link non-empty forwards to 'Agmb'->vt+0x2f4
    m.w32(agld + 0xCC, 1)
    m.w32(agld + 0xD0, 1)
    b_st["find_ret"] = fwd_agmb
    got_fwd = m.call(0x6F5AC320, args=(harv_u,), ecx=agld)
    r.chk("Q2", "Q2_B4_AGLD_FORWARD_TO_AGMB", got_fwd == 0x77, f"fwd=0x{got_fwd:x}")

    # --- B5: BlightMine::IsFull (0x6f4cc0e0) & PossessedMine::SetRate (0x6f4cbe90) (6 vectors) ---
    m.w32(abgm + 0xE0, 5)
    m.w32(abgm + 0xE4, 4)
    r.chk("Q2", "Q2_B5_ISFULL_4_OF_5", m.call(0x6F4CC0E0, ecx=abgm) == 0, "4/5 -> not full")
    m.w32(abgm + 0xE4, 5)
    r.chk("Q2", "Q2_B5_ISFULL_5_OF_5", m.call(0x6F4CC0E0, ecx=abgm) == 1, "5/5 -> full")

    sr_st = {"stopped": 0, "written_rate": None, "armed": 0}
    m.hook(0x6F4A4380, lambda mm, ab: (sr_st.__setitem__("stopped", sr_st["stopped"] + 1) or 0), argc=0)
    m.hook(0x6F043700, lambda mm, ab: (sr_st.__setitem__("armed", sr_st["armed"] + 1) or 0), argc=5)
    rate_vt = make_vtable(m, {0: (2, lambda mm, ab: (sr_st.__setitem__("written_rate", f32u(mm.r32(mm.r32(ab)))) or 0))})
    pm = m.alloc(0x100)
    m.w32(pm + 0x6C, 12500)
    m.wf(pm + 0x98, 1.0)  # baseInterval at [pm+0x94+4] = 1.0s
    m.w32(pm + 0x9C, rate_vt)
    ratio_p = m.alloc(4)

    m.wf(ratio_p, 0.0)
    sr_st.update(stopped=0, written_rate=None, armed=0)
    m.call(0x6F4CBE90, args=(ratio_p,), ecx=pm)
    r.chk("Q2", "Q2_B5_SETRATE_ZERO_STOPS", sr_st["stopped"] == 1 and sr_st["armed"] == 0, "ratio=0->stop")

    m.wf(ratio_p, 0.2)  # 1/5 acolyte -> 5.0s interval
    sr_st.update(stopped=0, written_rate=None, armed=0)
    m.call(0x6F4CBE90, args=(ratio_p,), ecx=pm)
    r.chk("Q2", "Q2_B5_SETRATE_1_OF_5_5X", sr_st["written_rate"] is not None and abs(sr_st["written_rate"] - 5.0) < 1e-4 and sr_st["armed"] == 1,
          f"interval={sr_st['written_rate']}")

    m.wf(ratio_p, 1.0)  # 5/5 acolytes -> 1.0s interval
    sr_st.update(stopped=0, written_rate=None, armed=0)
    m.call(0x6F4CBE90, args=(ratio_p,), ecx=pm)
    r.chk("Q2", "Q2_B5_SETRATE_5_OF_5_1X", sr_st["written_rate"] is not None and abs(sr_st["written_rate"] - 1.0) < 1e-4 and sr_st["armed"] == 1,
          f"interval={sr_st['written_rate']}")

    m.w32(pm + 0x6C, 0)  # depleted -> early return
    sr_st.update(stopped=0, written_rate=None, armed=0)
    m.call(0x6F4CBE90, args=(ratio_p,), ecx=pm)
    r.chk("Q2", "Q2_B5_SETRATE_DEPLETED_NOOP", sr_st["stopped"] == 0 and sr_st["armed"] == 0, "gold==0->noop")

    # --- B6: PossessedMine::OnGoldTick (0x6f4d22f0) & GoldMine::TakeGold (0x6f5c8d80) (6 vectors) ---
    m_t = make_machine()
    t_st = {"owner": 2, "credited": 0, "low_alert": 0, "dep_alert": 0, "collapsed": 0, "rearmed": 0, "stopped": 0, "killed": 0, "float_txt": 0}
    m_t.hook(0x6F1C3330, lambda mm, ab: 0x30001000, argc=1)
    m_t.hook(0x6F8A1480, lambda mm, ab: 0, argc=0)
    m_t.hook(0x6F02A380, lambda mm, ab: 1500, argc=1)  # Misc/LowGoldAmount = 1500
    m_t.hook(0x6F4CBF00, lambda mm, ab: (t_st.__setitem__("rearmed", t_st["rearmed"] + 1) or 0), argc=0)
    m_t.hook(0x6F4A4380, lambda mm, ab: (t_st.__setitem__("stopped", t_st["stopped"] + 1) or 0), argc=0)
    m_t.hook(0x6F23DB10, lambda mm, ab: (t_st.__setitem__("credited", mm.r32(ab)) or mm.r32(ab)), argc=4)
    m_t.hook(0x6F1CCF10, lambda mm, ab: 1, argc=1)  # local player
    m_t.hook(0x6F3D8AE0, lambda mm, ab: (t_st.__setitem__("float_txt", t_st["float_txt"] + 1) or 0), argc=2)
    m_t.hook(0x6F668E40, lambda mm, ab: 3, argc=0)
    m_t.hook(0x6F3589A0, lambda mm, ab: (
        t_st.__setitem__("low_alert", t_st["low_alert"] + 1) if mm.mu.reg_read(UC_X86_REG_ECX) == 0xDF
        else (t_st.__setitem__("dep_alert", t_st["dep_alert"] + 1) if mm.mu.reg_read(UC_X86_REG_ECX) == 0xDE else None)
    ) or 0, argc=0)
    m_t.hook(0x6F02A260, lambda mm, ab: 0, argc=2)
    m_t.hook(0x6F35A010, lambda mm, ab: 0, argc=3)
    m_t.hook(0x6F676600, lambda mm, ab: 0, argc=0)
    m_t.w32(0x6FBE4238, m_t.alloc(0x40))

    tm_u_vt = make_vtable(m_t, {
        0xEC: (0, lambda mm, ab: t_st["owner"]),
        0x124: (1, lambda mm, ab: (t_st.__setitem__("killed", t_st["killed"] + 1) or 0)),
    })
    tm_u = m_t.alloc(0x100)
    m_t.w32(tm_u, tm_u_vt)
    pm_vt = make_vtable(m_t, {0x2FC: (0, lambda mm, ab: (t_st.__setitem__("collapsed", t_st["collapsed"] + 1) or 0))})
    pm2 = m_t.alloc(0x100)
    m_t.w32(pm2, pm_vt)
    m_t.w32(pm2 + 0x30, tm_u)
    m_t.w32(pm2 + 0x90, 10)  # GoldPerInterval = 10

    def reset_t():
        for k in ("credited", "low_alert", "dep_alert", "collapsed", "rearmed", "stopped", "killed", "float_txt"):
            t_st[k] = 0

    reset_t(); t_st["owner"] = 2; m_t.w32(pm2 + 0x6C, 12500)
    m_t.call(0x6F4D22F0, ecx=pm2)
    r.chk("Q2", "Q2_B6_TICK_NORMAL_12500_TO_12490",
          m_t.r32(pm2 + 0x6C) == 12490 and t_st["credited"] == 10 and t_st["rearmed"] == 1 and t_st["float_txt"] == 1 and t_st["low_alert"] == 0,
          f"rem={m_t.r32(pm2+0x6c)} cred={t_st['credited']}")

    reset_t(); t_st["owner"] = 2; m_t.w32(pm2 + 0x6C, 1505)
    m_t.call(0x6F4D22F0, ecx=pm2)
    r.chk("Q2", "Q2_B6_TICK_LOW_GOLD_ALERT_0xDF",
          m_t.r32(pm2 + 0x6C) == 1495 and t_st["low_alert"] == 1 and t_st["credited"] == 10,
          f"rem={m_t.r32(pm2+0x6c)} low_alert={t_st['low_alert']}")

    reset_t(); t_st["owner"] = 2; m_t.w32(pm2 + 0x6C, 10)
    m_t.call(0x6F4D22F0, ecx=pm2)
    r.chk("Q2", "Q2_B6_TICK_DEPLETE_0xDE_COLLAPSE",
          m_t.r32(pm2 + 0x6C) == 0 and t_st["dep_alert"] == 1 and t_st["collapsed"] == 1 and t_st["stopped"] == 1 and t_st["credited"] == 10,
          f"rem={m_t.r32(pm2+0x6c)} dep={t_st['dep_alert']} col={t_st['collapsed']}")

    reset_t(); t_st["owner"] = 0xF; m_t.w32(pm2 + 0x6C, 5000)
    m_t.call(0x6F4D22F0, ecx=pm2)
    r.chk("Q2", "Q2_B6_TICK_NEUTRAL_SKIP",
          m_t.r32(pm2 + 0x6C) == 5000 and t_st["credited"] == 0, "owner=0xf skipped")

    gm = m_t.alloc(0x100)
    m_t.w32(gm + 0x30, tm_u)
    m_t.w32(gm + 0x94, 0xFFFFFFFF)
    m_t.w32(gm + 0x98, 0xFFFFFFFF)
    reset_t(); m_t.w32(gm + 0x6C, 100)
    tk1 = m_t.call(0x6F5C8D80, args=(10,), ecx=gm)
    r.chk("Q2", "Q2_B6_TAKEGOLD_NORMAL_100_TO_90", tk1 == 10 and m_t.r32(gm + 0x6C) == 90 and t_st["killed"] == 0,
          f"taken={tk1} rem={m_t.r32(gm+0x6c)}")
    reset_t(); m_t.w32(gm + 0x6C, 7)
    tk2 = m_t.call(0x6F5C8D80, args=(10,), ecx=gm)
    r.chk("Q2", "Q2_B6_TAKEGOLD_CLAMP_7_KILLS_MINE", tk2 == 7 and m_t.r32(gm + 0x6C) == 0 and t_st["killed"] == 1,
          f"taken={tk2} rem={m_t.r32(gm+0x6c)} killed={t_st['killed']}")

    # --- B7: AddGoldCap (0x6f3de190) & AddLumberCap (0x6f3de1c0) non-zero gate (4 vectors) ---
    harv_ab = m.alloc(0x200)
    m.w32(harv_ab + 0x194, 10)
    m.w32(harv_ab + 0x198, 10)
    m.call(0x6F3DE190, args=(5,), ecx=harv_ab)
    r.chk("Q2", "Q2_B7_ADD_GOLD_CAP_10_PLUS_5", m.r32(harv_ab + 0x194) == 15, f"cap={m.r32(harv_ab+0x194)}")
    m.call(0x6F3DE1C0, args=(10,), ecx=harv_ab)
    r.chk("Q2", "Q2_B7_ADD_LUMBER_CAP_RHLH_10_PLUS_10", m.r32(harv_ab + 0x198) == 20, f"cap={m.r32(harv_ab+0x198)}")
    m.w32(harv_ab + 0x194, 0)
    m.w32(harv_ab + 0x198, 0)
    m.call(0x6F3DE190, args=(5,), ecx=harv_ab)
    m.call(0x6F3DE1C0, args=(10,), ecx=harv_ab)
    r.chk("Q2", "Q2_B7_ADD_GOLD_CAP_ZERO_GUARD", m.r32(harv_ab + 0x194) == 0, "0 stays 0")
    r.chk("Q2", "Q2_B7_ADD_LUMBER_CAP_ZERO_GUARD", m.r32(harv_ab + 0x198) == 0, "0 stays 0")

    # --- B8: AcolyteHarvest::CheckTarget (0x6f3df040) & Harvest::CheckTreeTarget (0x6f3e1ec0) (9 vectors) ---
    m_c = make_machine()
    c_st = {"agmb": 0, "abgm": 0, "agmb_ret": 0, "abgm_full": 0, "tree_dest": 0, "tree_bits": 0x40, "tree_dead": 0, "filter_ret": 0}
    agl_ok = m_c.alloc(0x40)
    m_c.w32(agl_ok + 0x0C, 0x2B61676C)  # '+agl' alive/visible agile node
    m_c.w32(agl_ok + 0x20, 0)
    m_c.hook(0x6F037350, lambda mm, ab: agl_ok, argc=0)
    m_c.hook(0x6F46F440, lambda mm, ab: (c_st["agmb"] if mm.r32(ab) == 0x41676D62 else c_st["abgm"]), argc=5)
    m_c.hook(0x6F4CC0E0, lambda mm, ab: c_st["abgm_full"], argc=0)
    m_c.hook(0x6F044150, lambda mm, ab: c_st.get("cur_mine", 0), argc=0)
    m_c.hook(0x6F1D3600, lambda mm, ab: (mm.w32(mm.mu.reg_read(UC_X86_REG_ECX), c_st["tree_dest"]) or 0), argc=1)
    m_c.hook(0x6F654A10, lambda mm, ab: c_st["filter_ret"], argc=2)

    agmb_vt = make_vtable(m_c, {0x2F4: (1, lambda mm, ab: c_st["agmb_ret"])})
    agmb_obj = m_c.alloc(0x40); m_c.w32(agmb_obj, agmb_vt)
    abgm_obj = m_c.alloc(0x40)
    aaha = m_c.alloc(0x100)
    u_aco = m_c.alloc(0x80)
    mine_cunit_vt = make_vtable(m_c, {0x1C: (0, lambda mm, ab: 0x2B773375)})
    u_mine = m_c.alloc(0x80)
    m_c.w32(u_mine, mine_cunit_vt)
    m_c.w32(u_mine + 4, 100)
    non_unit_vt = make_vtable(m_c, {0x1C: (0, lambda mm, ab: 0x11111111)})
    u_non = m_c.alloc(0x40)
    m_c.w32(u_non, non_unit_vt)
    m_c.w32(aaha + 0x30, u_aco)
    m_c.w32(aaha + 0x74, 0xFFFFFFFF); m_c.w32(aaha + 0x78, 0xFFFFFFFF)

    r.chk("Q2", "Q2_B8_AAHA_NON_UNIT_0xDD", m_c.call(0x6F3DF040, args=(u_non,), ecx=aaha) == 0xDD, "0xdd")
    c_st.update(agmb=agmb_obj, abgm=0, agmb_ret=0, abgm_full=0)
    r.chk("Q2", "Q2_B8_AAHA_NOT_HAUNTED_0x28", m_c.call(0x6F3DF040, args=(u_mine,), ecx=aaha) == 0x28, "0x28")
    c_st.update(agmb=agmb_obj, abgm=abgm_obj, agmb_ret=0, abgm_full=1)
    r.chk("Q2", "Q2_B8_AAHA_FULL_5_SLOTS_0x2A", m_c.call(0x6F3DF040, args=(u_mine,), ecx=aaha) == 0x2A, "0x2a")
    c_st.update(agmb=agmb_obj, abgm=abgm_obj, agmb_ret=0, abgm_full=0, cur_mine=0)
    r.chk("Q2", "Q2_B8_AAHA_VALID_OK_0", m_c.call(0x6F3DF040, args=(u_mine,), ecx=aaha) == 0, "0")
    c_st.update(agmb=agmb_obj, abgm=abgm_obj, agmb_ret=0, abgm_full=0, cur_mine=u_mine)
    m_c.w32(aaha + 0x20, 0x80); m_c.w32(aaha + 0x74, 1); m_c.w32(aaha + 0x78, 1)
    r.chk("Q2", "Q2_B8_AAHA_ALREADY_HARVESTING_0xB0", m_c.call(0x6F3DF040, args=(u_mine,), ecx=aaha) == 0xB0, "0xb0")

    # Tree check (0x6f3e1ec0)
    h_vt = make_vtable(m_c, {0x30C: (0, lambda mm, ab: 1)})
    hab = m_c.alloc(0x100); m_c.w32(hab, h_vt); m_c.w32(hab + 0x30, u_aco); m_c.w32(hab + 0x4C, 0xFFFFFFFF)
    dest = m_c.alloc(0x40); m_c.w32(dest + 4, 100)
    t_vt = make_vtable(m_c, {
        0x114: (0, lambda mm, ab: c_st["tree_bits"]),
        0x13C: (0, lambda mm, ab: c_st["tree_dead"]),
    })
    t_obj = m_c.alloc(0x40); m_c.w32(t_obj, t_vt)
    c_st.update(tree_dest=dest, tree_bits=0, tree_dead=0, filter_ret=0)
    r.chk("Q2", "Q2_B8_TREE_NOT_TREE_BIT_0xDD", m_c.call(0x6F3E1EC0, args=(t_obj, 0, 0), ecx=hab) == 0xDD, "0xdd")
    c_st.update(tree_bits=0x40, tree_dead=1)
    r.chk("Q2", "Q2_B8_TREE_FALLEN_0xDD", m_c.call(0x6F3E1EC0, args=(t_obj, 0, 0), ecx=hab) == 0xDD, "0xdd")
    c_st.update(tree_bits=0x40, tree_dead=0); m_c.w32(dest + 0x20, 0x40)
    r.chk("Q2", "Q2_B8_TREE_NO_LUMBER_0x2E", m_c.call(0x6F3E1EC0, args=(t_obj, 0, 0), ecx=hab) == 0x2E, "0x2e")
    m_c.w32(dest + 0x20, 0)
    r.chk("Q2", "Q2_B8_TREE_VALID_OK_0", m_c.call(0x6F3E1EC0, args=(t_obj, 0, 0), ecx=hab) == 0, "0")


def build_report() -> tuple[str, int, int]:
    r = Runner()
    h = hashlib.sha256(open(GAME_PATH, "rb").read()).hexdigest()
    r.emit("# E-0257 Supplement 7 + E-0258 Supplement 1 True-Byte Execution Proof (uc_emu32)")
    r.emit(f"GAME_DLL_SHA256={h}")
    r.chk("ID", "ID_GAME_DLL_SHA256", h == EXPECTED_GAME_SHA256, h)
    run_q1(r)
    run_q2(r)
    r.emit(f"\nCOUNTS: Q1={r.q1_cnt} Q2={r.q2_cnt} TOTAL_VECTORS={r.q1_cnt + r.q2_cnt}")
    r.emit(f"SUMMARY: PASS={r.passed} FAIL={r.failed}")
    return "\n".join(r.lines) + "\n", r.passed, r.failed


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    text, passed, failed = build_report()
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if args.write:
        os.makedirs(os.path.dirname(OUT_PATH), exist_ok=True)
        with open(OUT_PATH, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(f"WROTE {OUT_PATH} bytes={len(text.encode('utf-8'))} sha256={digest} PASS={passed} FAIL={failed}")
    if args.check:
        with open(OUT_PATH, "r", encoding="utf-8") as f:
            on_disk = f.read()
        match = on_disk == text
        print(f"CHECK {OUT_PATH} match={match} sha256={hashlib.sha256(on_disk.encode('utf-8')).hexdigest()} PASS={passed} FAIL={failed}")
        if not match or failed != 0:
            sys.exit(1)
    if not args.write and not args.check:
        print(text)
    if failed != 0:
        sys.exit(1)


if __name__ == "__main__":
    main()
