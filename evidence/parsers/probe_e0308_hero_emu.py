#!/usr/bin/env python3
"""probe_e0308_hero_emu.py — E-0308 英雄系统（Hero）uc_emu32 真字节执行台对拍探针

所有 Q1–Q5 经验/等级/三围/衍生属性/技能学习/复活/英雄排名公式均在 Game.dll 真实 x86-32 字节上
经 unicorn 执行，并与独立 Python 模型逐位对拍。

用法：
  python -I evidence/parsers/probe_e0308_hero_emu.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0308-hero-emu.txt（双跑同哈希）。
"""

import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import uc_emu32
from uc_emu32 import Machine, xr
from probe_e0308_hero_static import (
    EXPECTED_GAME_SHA256,
    GAME_DLL_REL,
    parse_ini_section,
    read_mpq_file,
)
from probe_e0130_mpq_effective import CHAIN, Arch

SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0308-hero-emu.txt")


def f2u(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def u2f(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def fcc(s):
    return struct.unpack(">I", s.encode("ascii"))[0]


def sf_mul_u32(a_u, b_u):
    """独立模型：对应 Game.dll FUN_6f0527e0 软浮点截断乘（无舍入，与 E-0250 软浮点 ABI 同体）。"""
    sign = (a_u ^ b_u) & 0x80000000
    ea, eb = a_u & 0x7F800000, b_u & 0x7F800000
    ma, mb = a_u & 0x007FFFFF, b_u & 0x007FFFFF
    if ma == 0 or mb == 0:
        if ea == 0 or eb == 0:
            return 0
        e = (ea + eb - 0x3F800000) & 0xFFFFFFFF
        if (e - 0x00800000) & 0x80000000:
            return 0
        return (sign | e | ma | mb) & 0xFFFFFFFF
    prod_hi = (((ma | 0x00800000) << 8) * ((mb | 0x00800000) << 8)) >> 32
    carry = prod_hi >> 31
    mant = (prod_hi >> (7 + carry)) & 0x007FFFFF
    e = (ea - 0x3F800000 + eb) & 0xFFFFFFFF
    if (e - 0x00800000) & 0x80000000:
        return 0
    return (sign | ((e + (carry << 23)) & 0xFFFFFFFF) | mant) & 0xFFFFFFFF


def sf_add_u32(a_u, b_u):
    """独立模型：对应 Game.dll FUN_6f0529d0 软浮点加。"""
    ea, eb = a_u & 0x7F800000, b_u & 0x7F800000
    if ea == 0:
        return b_u & 0xFFFFFFFF
    if eb == 0:
        return a_u & 0xFFFFFFFF
    sa = -1 if (a_u & 0x80000000) else 1
    sb = -1 if (b_u & 0x80000000) else 1
    ma = sa * (((a_u & 0x7FFFFF) | 0x800000) << 1)
    mb = sb * (((b_u & 0x7FFFFF) | 0x800000) << 1)
    diff = eb - ea
    if diff > 0:
        if diff >= 0x0B800000:
            return b_u & 0xFFFFFFFF
        exp = eb
        ma >>= diff >> 23
    else:
        if diff <= -0x0B800000:
            return a_u & 0xFFFFFFFF
        exp = ea
        mb >>= (-diff) >> 23
    s = ma + mb
    if s == 0:
        return 0
    sign = 0x80000000 if s < 0 else 0
    mag = -s if s < 0 else s
    clz = 32 - mag.bit_length()
    d = 8 - clz
    if d >= 0:
        mag >>= d
    else:
        mag <<= -d
    exp_out = (exp + ((d - 1) << 23)) & 0xFFFFFFFF
    return (sign | exp_out | (mag & 0x7FFFFF)) & 0xFFFFFFFF


def sf_trunc(val_f32):
    """独立模型：对应 FUN_6f052f30 (向零截断，|x|<1 -> 0)。"""
    u = val_f32 if isinstance(val_f32, int) else f2u(val_f32)
    exp = (u >> 23) & 0xFF
    if exp < 0x7F:
        return 0
    mant = (u & 0x7FFFFF) | 0x800000
    shift = 0x96 - exp
    mag = (mant >> shift) if shift >= 0 else (mant << (-shift))
    return -mag if (u & 0x80000000) else mag


def sf_round_f32(val_f32):
    """独立模型：对应 FUN_6f054060 (floor(x + 0.5) via add 0.5 + 0x6f053a90)。"""
    x = u2f(f2u(val_f32))
    # 0x6f053a90 is floor_sf; for non-negative x it's floor(x + 0.5)
    import math
    return float(math.floor(u2f(f2u(x + 0.5))))


def load_misc_game_defaults():
    root = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
    for lbl, k in CHAIN:
        a = Arch(lbl, k, os.path.join(root, lbl))
        try:
            b = read_mpq_file(a, r"Units\MiscGame.txt")
        except Exception:
            continue
        if b is not None:
            return parse_ini_section(b, "Misc")
    raise RuntimeError("Units\\MiscGame.txt not found")


class HeroRig:
    """围绕 Game.dll 真字节构建的轻量可执行测试台（单次注册钩子 + 可变上下文）。"""

    def __init__(self, dll_path, misc_kv):
        self.m = Machine(dll_path)
        self.misc = dict(misc_kv)
        self.log = []
        self.agile_vals = {}       # agile_slot_addr -> int32
        self.unit_by_handle = {}   # handle -> unit_ptr
        self.agent_by_pair = {}    # (id1, id2) -> agent_ptr
        self.player_by_unit = {}   # unit_ptr -> player_ptr
        self.player_by_slot = {}   # slot -> player_ptr
        self.bonuses_by_unit = {}  # unit_ptr -> (str_b, agi_b, int_b)
        self.abil_defs = {}        # fourcc -> def_ptr
        self.unit_abils = {}       # (unit_ptr, fourcc) -> abil_ptr
        self.unit_food = {}        # fourcc -> food_used
        self.unit_mana0 = {}       # fourcc -> mana0_f32
        self.food_ceiling = 100
        self.revive_queued = False
        self.unit_life = {}        # unit_ptr -> [cur_f32, max_f32]
        self.unit_mana = {}        # unit_ptr -> [cur_f32, max_f32]
        self.abil_tech_ok = True
        self.abil_req_ok = True
        self.collect_heroes = []   # list of hero unit_ptr for Player_CollectHeroes

        m = self.m
        # Map page 0 to back x86-32 SEH fs:[0] (same convention as e0300-w12-emu-parts.py)
        m.mu.mem_map(0, 0x1000)
        m.w32(0, 0xFFFFFFFF)
        # Security cookie (arbitrary non-zero constant)
        m.w32(0x6FB6A774, 0x13572468)
        # Engine alloc/free imports for Player_GetHeroList / containers
        names = {slot: (dll, nm) for dll, nm, slot, _ in m.imports}
        for va in (0x6F12062E, 0x6F120628):
            if m.r(va, 2) == b"\xff\x25":
                k = names.get(m.r32(va + 2))
                if k:
                    m.set_import(k, lambda mm, ab: (4, mm.alloc(mm.r32(ab + 4) if va == 0x6F12062E else mm.r32(ab))))
        # Simpler: hook Storm alloc/free thunks directly at Game.dll thunk VAs
        # 0x6f12062e = SMemReAlloc(ptr, size, file, line, flags) -> 5 args
        m.add_func_hook(0x6F12062E, lambda mm, ab: (5, mm.alloc(mm.r32(ab + 4))))
        # 0x6f1205ce = SMemFree(ptr, file, line, flags) -> 4 args
        m.add_func_hook(0x6F1205CE, lambda mm, ab: (4, 0))
        # 0x6f7716ba = memset(dst, val, n) cdecl (argc=0)
        def _memset(mm, ab):
            dst, val, n = mm.r32(ab, 3)
            if n:
                mm.w(dst, bytes([val & 0xFF]) * n)
            return 0, dst
        m.add_func_hook(0x6F7716BA, _memset)

        # Call real CRT initializers for softfloat 0.0, 1.0, 100.0
        m.call(0x6F001A30)  # [0x6fbb81d4] = 0.0f
        m.call(0x6F001B30)  # [0x6fbb81d8] = 1.0f
        m.call(0x6F001A60)  # [0x6fbb8248] = 100.0f

        # Install hooks
        self._install_hooks()

    def _read_cstr(self, va):
        raw = self.m.r(va, 96)
        return raw.split(b"\0", 1)[0].decode("ascii", "replace")

    def _misc_list(self, key):
        v = self.misc.get(key, "0")
        return [x.strip() for x in v.split(",") if x.strip() != ""]

    def _install_hooks(self):
        m = self.m

        # --- MiscGame.txt getters ---
        # 0x6f02a380: Misc_GetInt(ecx=sec, edx=key, [esp+4]=idx) -> ret 4
        def h_misc_int(mm, ab):
            key = self._read_cstr(mm.mu.reg_read(xr.UC_X86_REG_EDX))
            idx = mm.r32(ab)
            arr = self._misc_list(key)
            val = int(float(arr[idx])) if 0 <= idx < len(arr) else 0
            return 1, val & 0xFFFFFFFF

        # 0x6f02a4b0: Misc_GetFloat(ecx=out_ptr, edx=sec, [esp+4]=key, [esp+8]=idx) -> ret 8, eax=out_ptr
        def h_misc_float(mm, ab):
            out_p = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            key = self._read_cstr(mm.r32(ab))
            idx = mm.r32(ab + 4)
            arr = self._misc_list(key)
            val = float(arr[idx]) if 0 <= idx < len(arr) else 0.0
            mm.w32(out_p, f2u(val))
            return 2, out_p

        # 0x6f02b2a0: Misc_GetCount(ecx=sec, edx=key) -> ret 0
        def h_misc_cnt(mm, ab):
            key = self._read_cstr(mm.mu.reg_read(xr.UC_X86_REG_EDX))
            return 0, len(self._misc_list(key))

        # Vector grow helpers for MiscInit_XPTables (0x6f02a770: stride 12B at [ecx+8]; 0x6f02a6e0: stride 4B at [ecx+8])
        def h_grow_12(mm, ab):
            vec = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            cap = mm.r32(ab)
            buf = mm.alloc(cap * 12)
            mm.w32(vec, cap)
            mm.w32(vec + 8, buf)
            return 1, buf

        def h_grow_4(mm, ab):
            vec = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            cap = mm.r32(ab)
            buf = mm.alloc(cap * 4)
            mm.w32(vec, cap)
            mm.w32(vec + 8, buf)
            return 1, buf

        m.add_func_hook(0x6F02A380, h_misc_int)
        m.add_func_hook(0x6F02A4B0, h_misc_float)
        m.add_func_hook(0x6F02B2A0, h_misc_cnt)
        m.add_func_hook(0x6F02A770, h_grow_12)
        m.add_func_hook(0x6F02A6E0, h_grow_4)

        # --- Handle & AGILE int resolvers ---
        # 0x6f1d1550: ResolveUnitHandle(ecx=handle) -> ret 0
        m.add_func_hook(0x6F1D1550, lambda mm, ab: (0, self.unit_by_handle.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
        # 0x6f037350: ResolveAgent(ecx=id1, edx=id2) -> ret 0
        m.add_func_hook(0x6F037350, lambda mm, ab: (0, self.agent_by_pair.get(
            (mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX)), 0)))
        # 0x6f039860: AgileInt_Get(ecx=slot) -> ret 0
        m.add_func_hook(0x6F039860, lambda mm, ab: (0, self.agile_vals.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0) & 0xFFFFFFFF))
        # 0x6f039900: AgileInt_Set(ecx=slot, [esp+4]=val) -> ret 4
        def h_agile_set(mm, ab):
            slot = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            val = struct.unpack("<i", struct.pack("<I", mm.r32(ab)))[0]
            self.agile_vals[slot] = val
            return 1, val & 0xFFFFFFFF
        m.add_func_hook(0x6F039900, h_agile_set)

        # --- Player & Unit side-effect hooks ---
        # 0x6f668890: CUnit_GetPlayer(ecx=unit) -> ret 0
        m.add_func_hook(0x6F668890, lambda mm, ab: (0, self.player_by_unit.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
        # 0x6f1c3330: Game_GetPlayerBySlot(ecx=mgr, [esp+4]=slot) -> ret 4
        m.add_func_hook(0x6F1C3330, lambda mm, ab: (1, self.player_by_slot.get(mm.r32(ab), 0)))
        # 0x6f2486d0: Player_GetTechCount(ecx=player, [esp+4]='HERO', [esp+8]=0xb) -> ret 8
        m.add_func_hook(0x6F2486D0, lambda mm, ab: (2, 1))
        # 0x6f676600 / 0x6f359920 / 0x6f35a220 / 0x6f3599f0 / 0x6f3e4860 / 0x6f3de070 / 0x6f88e230 / 0x6f3586a0
        m.add_func_hook(0x6F676600, lambda mm, ab: (0, 0))
        m.add_func_hook(0x6F35A220, lambda mm, ab: (0, 0))
        m.add_func_hook(0x6F3599F0, lambda mm, ab: (0, 0))
        m.add_func_hook(0x6F3E4860, lambda mm, ab: (0, 0))
        m.add_func_hook(0x6F3DE070, lambda mm, ab: (self.log.append("eyecandy_levelup") or 0, 0))
        m.add_func_hook(0x6F88E230, lambda mm, ab: (0, 0))
        m.add_func_hook(0x6F3586A0, lambda mm, ab: (0, 0))

        # 0x6f65cb00: FireHeroLevelEvent(ecx=unit) -> ret 0
        def h_fire_lv(mm, ab):
            u = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            self.log.append(f"EVENT_HERO_LEVEL(0x80229/0x8024e,u=0x{u:x})")
            return 0, 0
        m.add_func_hook(0x6F65CB00, h_fire_lv)

        # 0x6f65d040: FireHeroSkillEvent(ecx=unit, [esp+4]=abil, [esp+8]=new_lv) -> ret 8
        def h_fire_skill(mm, ab):
            ab_id, new_lv = mm.r32(ab, 2)
            self.log.append(f"EVENT_HERO_SKILL(0x8022a/0x8024f,abil=0x{ab_id:08x},lv={new_lv})")
            return 2, 0
        m.add_func_hook(0x6F65D040, h_fire_skill)

        # 0x6f50a7e0: LearnErr(ecx=err_code, edx=unit_id, [esp+4]=abil_id) -> ret 4
        def h_learn_err(mm, ab):
            code = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            ab_id = mm.r32(ab)
            self.log.append(f"LEARN_ERR(code={code},abil=0x{ab_id:08x})")
            return 1, 0
        m.add_func_hook(0x6F50A7E0, h_learn_err)

        # 0x6f46f570: Unit_CollectHeroBonuses(ecx=unit, [esp+4]=buf1, [esp+8]=buf2) -> ret 8
        # In GetHeroStr/Agi/Int: buf1 is [ebp-0x60], [ebp-0x10]=buf1+0x50(STR), [ebp-0xc]=buf1+0x54(AGI), [ebp-8]=buf1+0x58(INT)
        def h_bonuses(mm, ab):
            u = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            buf1, buf2 = mm.r32(ab, 2)
            sb, ab_, ib = self.bonuses_by_unit.get(u, (0, 0, 0))
            mm.w32(buf1 + 0x50, sb & 0xFFFFFFFF)
            mm.w32(buf1 + 0x54, ab_ & 0xFFFFFFFF)
            mm.w32(buf1 + 0x58, ib & 0xFFFFFFFF)
            return 2, 0
        m.add_func_hook(0x6F46F570, h_bonuses)

        # 0x6f68edf0: GetAbilityDef(ecx=abil_id, edx=0) -> ret 0
        m.add_func_hook(0x6F68EDF0, lambda mm, ab: (0, self.abil_defs.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))

        # 0x6f46f440: ONLY hook when unit_abils map is active? No — we want V1 to run REAL FindAbility!
        # Instead, let real FindAbility run for 'AHer'/'Atak'/'Amov'/'AInv', and set [unit+0x1dc/0x1e0] = -1,
        # OR use a synthetic ability chain? Even cleaner: real FindAbility walks [unit+0x1dc] via 0x6f044150!
        # Let's provide a tiny fake walker at 0x6f044150!
        self.walker_next = {}  # node_ptr_field_addr -> next_obj_ptr
        m.add_func_hook(0x6F044150, lambda mm, ab: (0, self.walker_next.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
        # 0x6f02fbf0: is_derived(ecx=a, edx=b) -> ret 0
        m.add_func_hook(0x6F02FBF0, lambda mm, ab: (0, 1 if mm.mu.reg_read(xr.UC_X86_REG_ECX) == mm.mu.reg_read(xr.UC_X86_REG_EDX) else 0))

        # Skill add / remove / tech check
        # 0x6f509f20: AHer_AddSkillAbil(ecx=hero, [esp+4]=abil_id) -> ret 4
        def h_add_skill(mm, ab):
            hero = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            u = mm.r32(hero + 0x30)
            ab_id = mm.r32(ab)
            self._attach_skill(u, ab_id, level_0based=0)
            self.log.append(f"ADD_SKILL(0x{ab_id:08x})")
            return 1, 0
        m.add_func_hook(0x6F509F20, h_add_skill)

        # 0x6f471160: Unit_RemoveAbility(ecx=unit, [esp+4]=abil_ptr) -> ret 4
        def h_rem_abil(mm, ab):
            u = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            ap = mm.r32(ab)
            ab_id = mm.r32(ap + 0x34)
            self._detach_skill(u, ab_id)
            self.log.append(f"REMOVE_SKILL(0x{ab_id:08x})")
            return 1, 0
        m.add_func_hook(0x6F471160, h_rem_abil)

        # 0x6f23d8f0 / 0x6f2487c0 / 0x6f3fac30 (tech checks inside CanLearnSkill)
        m.add_func_hook(0x6F23D8F0, lambda mm, ab: (1, 1 if self.abil_tech_ok else 0))
        m.add_func_hook(0x6F3FAC30, lambda mm, ab: (0, 0))
        m.add_func_hook(0x6F2487C0, lambda mm, ab: (4, 1 if self.abil_req_ok else 0))

        # Regen modifier hooks (for RefreshStrHPRegen / RefreshIntManaRegen)
        m.add_func_hook(0x6F3C64F0, lambda mm, ab: (0, 0))
        def h_hp_regen_add(mm, ab):
            out_p, val_p, _ = mm.r32(ab, 3)
            mm.w32(out_p, 0)
            self.log.append(f"HP_REGEN({u2f(mm.r32(val_p)):.4f})")
            return 3, out_p
        def h_mp_regen_add(mm, ab):
            out_p, val_p, _ = mm.r32(ab, 3)
            mm.w32(out_p, 0)
            self.log.append(f"MP_REGEN({u2f(mm.r32(val_p)):.4f})")
            return 3, out_p
        m.add_func_hook(0x6F4007B0, h_hp_regen_add)
        m.add_func_hook(0x6F404E60, h_mp_regen_add)

        # Life / Mana underlying AGILE slots (0x6f03adf0 get cur, 0x6f03ae60 get max, 0x6f03afb0 set cur, 0x6f03b030 set max)
        def _lm_pair(slot_addr):
            # unit+0x98 => life, unit+0xb8 => mana
            for u, pair in self.unit_life.items():
                if slot_addr == u + 0x98:
                    return pair
            for u, pair in self.unit_mana.items():
                if slot_addr == u + 0xB8:
                    return pair
            raise RuntimeError(f"unknown life/mana slot 0x{slot_addr:08x}")

        def h_lm_get_cur(mm, ab):
            slot = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            out_p = mm.r32(ab)
            mm.w32(out_p, f2u(_lm_pair(slot)[0]))
            return 1, out_p

        def h_lm_get_max(mm, ab):
            slot = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            out_p = mm.r32(ab)
            mm.w32(out_p, f2u(_lm_pair(slot)[1]))
            return 1, out_p

        def h_lm_set_cur(mm, ab):
            slot = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            vp = mm.r32(ab)
            pair = _lm_pair(slot)
            v = u2f(mm.r32(vp))
            pair[0] = max(0.0, min(v, pair[1]))
            return 1, 0

        def h_lm_set_max(mm, ab):
            slot = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            vp = mm.r32(ab)
            pair = _lm_pair(slot)
            pair[1] = u2f(mm.r32(vp))
            if pair[0] > pair[1]:
                pair[0] = pair[1]
            return 1, 0

        m.add_func_hook(0x6F03ADF0, h_lm_get_cur)
        m.add_func_hook(0x6F03AE60, h_lm_get_max)
        m.add_func_hook(0x6F03AFB0, h_lm_set_cur)
        m.add_func_hook(0x6F03B030, h_lm_set_max)
        # 0x6f389830: mana_ratio helper (ecx=out, edx=mana_slot, [esp+4]=&max_mana) -> ret 4
        def h_mana_div(mm, ab):
            out_p = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            slot = mm.mu.reg_read(xr.UC_X86_REG_EDX)
            max_p = mm.r32(ab)
            cur = _lm_pair(slot)[0]
            mx = u2f(mm.r32(max_p))
            mm.w32(out_p, f2u(cur / mx if mx > 0.0 else 0.0))
            return 1, out_p
        m.add_func_hook(0x6F389830, h_mana_div)
        m.add_func_hook(0x6F633800, lambda mm, ab: (0, 0))
        m.add_func_hook(0x6F6337A0, lambda mm, ab: (0, 0))
        m.add_func_hook(0x6F65D3F0, lambda mm, ab: (0, 0))
        # Atk_ModifyAtkSpd / Move_ModifySpd internal sub-hooks
        # 0x6f47af40(ecx=atk, [esp+4]=out_p, [esp+8]=idx, [esp+12]=slot) -> ret 12, writes current speed factor
        def h_atk_spd_get(mm, ab):
            atk_p = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            out_p = mm.r32(ab)
            mm.w32(out_p, mm.r32(atk_p + 0x1B0))
            return 3, out_p
        m.add_func_hook(0x6F47AF40, h_atk_spd_get)
        m.add_func_hook(0x6F5E2EB0, lambda mm, ab: (0, 0))

        # --- Q5 Revive hooks ---
        m.add_func_hook(0x6F503DE0, lambda mm, ab: (0, 1 if self.revive_queued else 0))
        m.add_func_hook(0x6F3F82A0, lambda mm, ab: (0, 0x41726576))
        m.add_func_hook(0x6F3F8240, lambda mm, ab: (0, 0x4161776B))
        m.add_func_hook(0x6F02F230, lambda mm, ab: (2, 0))
        m.add_func_hook(0x6F660990, lambda mm, ab: (0, 0))
        m.add_func_hook(0x6F662960, lambda mm, ab: (0, self.unit_food.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 5)))
        m.add_func_hook(0x6F029EC0, lambda mm, ab: (0, self.food_ceiling))
        def h_rev_start(mm, ab):
            self.log.append("EVENT_HERO_REVIVE_START(0x8022c/0x80251)")
            return 0, 0
        def h_rev_finish(mm, ab):
            self.log.append("EVENT_HERO_REVIVE_FINISH(0x8022e/0x80253)")
            return 0, 0
        m.add_func_hook(0x6F65CF30, h_rev_start)
        m.add_func_hook(0x6F65CE20, h_rev_finish)
        def h_mana0(mm, ab):
            out_p = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            uid = mm.mu.reg_read(xr.UC_X86_REG_EDX)
            mm.w32(out_p, f2u(self.unit_mana0.get(uid, 100.0)))
            return 0, out_p
        m.add_func_hook(0x6F67CEC0, h_mana0)
        # Hook vt+0x180 & ReviveFinalize & Eyecandy inside ReviveHero for trace
        def h_place_vt180(mm, ab):
            px, py = mm.r32(ab, 2)
            find_near = mm.r32(ab + 8)
            self.log.append(f"PLACE_VT180(x={u2f(mm.r32(px)):.1f},y={u2f(mm.r32(py)):.1f},findNearest={find_near})")
            return 10, 0
        m.add_func_hook(0x6F67A920, h_place_vt180)
        def h_rev_finalize(mm, ab):
            slot, life_p, mana_p, flags, arg5 = mm.r32(ab, 5)
            u = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            # Clear dead bit 0x100
            mm.w32(u + 0x5C, mm.r32(u + 0x5C) & ~0x100)
            self.log.append(
                f"REVIVE_FINALIZE(slot={slot},life={u2f(mm.r32(life_p)):.1f},mana={u2f(mm.r32(mana_p)):.1f},flags=0x{flags:x},a5={arg5})"
            )
            return 5, 0
        m.add_func_hook(0x6F677EF0, h_rev_finalize)
        m.add_func_hook(0x6F322C30, lambda mm, ab: (0, 0))
        m.add_func_hook(0x6F35A010, lambda mm, ab: (self.log.append("REVIVE_EYECANDY") or 3, 0))
        m.add_func_hook(0x6F673710, lambda mm, ab: (0, 0))

        # --- Player_GetHeroList helpers ---
        # 0x6f248de0: Player_CollectHeroes(ecx=player, [esp+4]=out_vec16) -> ret 4, eax=out_vec16
        def h_collect_heroes(mm, ab):
            out_v = mm.r32(ab)
            n = len(self.collect_heroes)
            arr = mm.alloc(max(n, 1) * 4)
            for idx, hp in enumerate(self.collect_heroes):
                mm.w32(arr + idx * 4, hp)
            mm.w32(out_v, n, n, arr, 0)
            return 1, out_v
        m.add_func_hook(0x6F248DE0, h_collect_heroes)
        # 0x6f24b240: grow tmp 12B score vector (ecx=vec, [esp+4]=n) -> ret 4
        def h_grow_score(mm, ab):
            vec = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            n = mm.r32(ab)
            buf = mm.alloc(n * 12)
            mm.w32(vec, n, n, buf)
            return 1, buf
        m.add_func_hook(0x6F24B240, h_grow_score)
        m.add_func_hook(0x6F667470, lambda mm, ab: (0, fcc("unit")))

    def _rebuild_abil_chain(self, u):
        abils = [ap for (uu, _), ap in self.unit_abils.items() if uu == u]
        if not abils:
            self.m.w32(u + 0x1DC, 0xFFFFFFFF, 0xFFFFFFFF)
            return
        self.m.w32(u + 0x1DC, 1, 0)
        self.walker_next[u + 0x1DC] = abils[0]
        for idx, ap in enumerate(abils):
            if idx + 1 < len(abils):
                self.m.w32(ap + 0x24, 1, 0)
                self.walker_next[ap + 0x24] = abils[idx + 1]
            else:
                self.m.w32(ap + 0x24, 0xFFFFFFFF, 0xFFFFFFFF)

    def _attach_skill(self, u, ab_id, level_0based=0):
        m = self.m
        ap = m.alloc(0x80)
        vt = m.alloc(0x300)
        # vt+0x1c -> returns ab_id; vt+0x2e4 -> inc [ecx+0x50]; vt+0x2e8 -> dec [ecx+0x50]
        # Write tiny real x86 stubs on heap for vt+0x1c, vt+0x2e4, vt+0x2e8
        stub_id = m.alloc(16)
        m.w(stub_id, b"\xb8" + struct.pack("<I", ab_id) + b"\xc3")  # mov eax, ab_id; ret
        stub_inc = m.alloc(16)
        m.w(stub_inc, b"\xff\x41\x50\xc3")  # inc dword ptr [ecx+0x50]; ret
        stub_dec = m.alloc(16)
        m.w(stub_dec, b"\xff\x49\x50\xc3")  # dec dword ptr [ecx+0x50]; ret
        m.w32(vt + 0x1C, stub_id)
        m.w32(vt + 0x2E4, stub_inc)
        m.w32(vt + 0x2E8, stub_dec)
        m.w32(ap, vt)
        m.w32(ap + 0x20, 0)
        m.w32(ap + 0x34, ab_id)
        m.w32(ap + 0x50, level_0based)
        m.w32(ap + 0x54, self.abil_defs.get(ab_id, 0))
        self.unit_abils[(u, ab_id)] = ap
        self._rebuild_abil_chain(u)
        return ap

    def _detach_skill(self, u, ab_id):
        self.unit_abils.pop((u, ab_id), None)
        self._rebuild_abil_chain(u)

    def make_abil_def(self, ab_id, max_lv, req_lv, lv_skip):
        dp = self.m.alloc(0x60)
        self.m.w32(dp + 0x2C, 1)
        self.m.w32(dp + 0x3C, max_lv)
        self.m.w32(dp + 0x40, req_lv)
        self.m.w32(dp + 0x44, lv_skip)
        self.abil_defs[ab_id] = dp
        return dp

    def make_player(self, slot=0, handicap=1.0, handicap_xp=1.0, food_used=10):
        m = self.m
        p = m.alloc(0x360)
        m.w32(p + 0x30, slot)
        m.w32(p + 0x298, 0x6F96FD80, f2u(handicap))
        m.w32(p + 0x2A0, 0x6F96FD80, f2u(handicap_xp))
        self.agile_vals[p + 0x90] = food_used
        # Revivable hero slots [p+0x2b0]=cap(7), [p+0x2b4]=array
        rev_arr = m.alloc(7 * 4)
        m.w32(p + 0x2B0, 7)
        m.w32(p + 0x2B4, rev_arr)
        self.player_by_slot[slot] = p
        return p

    def make_hero(
        self,
        handle,
        uid_str,
        primary,
        base_str,
        str_plus,
        base_agi,
        agi_plus,
        base_int,
        int_plus,
        player,
        skills=(),
        base_hp=100.0,
        base_mana=0.0,
        base_armor=0.0,
        agent_id=100,
    ):
        m = self.m
        u = m.alloc(0x300)
        # CUnit vtable copy (point to real CUnit vtable 0x6fa4a704, except +0x1c -> 'unit')
        uvt = m.alloc(0x200)
        m.w(uvt, m.r(0x6FA4A704, 0x200))
        stub_ut = m.alloc(16)
        m.w(stub_ut, b"\xb8" + struct.pack("<I", fcc("unit")) + b"\xc3")
        m.w32(uvt + 0x1C, stub_ut)
        # +0xec returns player slot
        pslot = m.r32(player + 0x30) & 0xFF
        stub_pl = m.alloc(16)
        m.w(stub_pl, b"\xb8" + struct.pack("<I", pslot) + b"\xc3")
        m.w32(uvt + 0xEC, stub_pl)
        m.w32(u, uvt)
        m.w32(u + 0x4, 10)  # refcount
        m.w32(u + 0xC, agent_id, 0)
        m.w32(u + 0x30, fcc(uid_str))
        m.w32(u + 0x5C, 0)  # alive, not illusion
        m.w32(u + 0xDC, 0x6F96FD80, f2u(base_armor))
        m.w32(u + 0x1DC, 0xFFFFFFFF, 0xFFFFFFFF)

        # Agent alive node
        ag = m.alloc(0x40)
        m.w32(ag + 0xC, 0x2B61676C)  # 'lga+'
        m.w32(ag + 0x20, 0)          # not destroyed
        self.agent_by_pair[(agent_id, 0)] = ag
        self.unit_by_handle[handle] = u
        self.player_by_unit[u] = player
        self.unit_life[u] = [base_hp, base_hp]
        self.unit_mana[u] = [base_mana, base_mana]

        # Attack & Move abilities on unit
        atk = m.alloc(0x240)
        m.w32(atk + 0x30, u)
        m.w32(atk + 0xA0, 20, 20)  # base dmg slots
        m.w32(atk + 0x1AC, 0x6F96FD80, f2u(1.0))  # atk speed factor
        m.w32(atk + 0x1BC, 0x6F96FD80, f2u(0.0))
        # Timer stub vtable at +0x1d8/+0x1ec/+0x200: vt+0x18 writes 0.0f to [esp+4], returns [esp+4], ret 4
        tvt = m.alloc(0x30)
        tstub = m.alloc(16)
        # mov eax, [esp+4]; mov dword ptr [eax], 0; ret 4
        m.w(tstub, b"\x8b\x44\x24\x04\xc7\x00\x00\x00\x00\x00\xc2\x04\x00")
        m.w32(tvt + 0x18, tstub)
        m.w32(atk + 0x1D8, tvt)
        m.w32(atk + 0x1EC, tvt)
        m.w32(atk + 0x200, tvt)
        mov = m.alloc(0x100)
        m.w32(mov + 0x6C, 0x6F96FD80, f2u(300.0))  # move speed
        m.w32(u + 0x1E8, atk)
        m.w32(u + 0x1EC, mov)

        # Construct real CAbilityHero via 0x6f5097d0!
        hero = m.alloc(0x144)
        # Skip base ctor 0x6f3cac90 side effects by hooking it once? No, call 0x6f5097d0 with base ctor hooked to noop!
        m.call(0x6F5097D0, ecx=hero)
        m.w32(hero + 0x20, 0x80)
        m.w32(hero + 0x30, u)
        m.w32(hero + 0x34, fcc("AHer"))
        m.w32(u + 0x1F0, hero)

        # Populate stats
        self.agile_vals[hero + 0x6C] = 0        # level 1 (0-based = 0)
        self.agile_vals[hero + 0x7C] = base_int
        m.w32(hero + 0x8C, 0)                   # xp = 0
        m.w32(hero + 0x90, 1 if skills else 0)  # skill points = 1
        m.w32(hero + 0x94, base_str)
        m.w32(hero + 0xA8, base_agi)
        m.w32(hero + 0xCC, primary)             # 1=STR, 2=INT, 3=AGI
        m.w32(hero + 0xD4, f2u(str_plus))
        m.w32(hero + 0xDC, f2u(int_plus))
        m.w32(hero + 0xE4, f2u(agi_plus))
        for idx, (ab_id, max_lv, req_lv, lv_skip) in enumerate(skills[:5]):
            self.make_abil_def(ab_id, max_lv, req_lv, lv_skip)
            m.w32(hero + 0xF4 + idx * 4, ab_id)
            m.w32(hero + 0x10C + idx * 4, max_lv)
            m.w32(hero + 0x124 + idx * 4, req_lv)
        return u, hero, atk, mov


def main():
    write_mode = "--write" in sys.argv[1:]
    dll_path = os.path.join(ROOT, GAME_DLL_REL)
    misc_kv = load_misc_game_defaults()

    # 0. Calibrate uc_emu32 itself (capture stdout to keep probe output clean)
    import io
    import contextlib
    cal_m = Machine(dll_path)
    with contextlib.redirect_stdout(io.StringIO()):
        cal_ok = uc_emu32.selftest(cal_m)
    assert cal_ok, "uc_emu32 selftest failed"

    rig = HeroRig(dll_path, misc_kv)
    m = rig.m
    # Hook CAbility base ctor 0x6f3cac90 to minimal stub before calling 0x6f5097d0
    m.add_func_hook(0x6F3CAC90, lambda mm, ab: (0, mm.mu.reg_read(xr.UC_X86_REG_ECX)))
    # Global GameMgr pointer for ReviveHero
    gmgr = m.alloc(0x40)
    m.w32(0x6FBE4238, gmgr)

    checks = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    out = []
    out.append("# E-0308 英雄系统（Hero）uc_emu32 真字节执行台验收向量摘要")
    out.append(f"Game.dll sha256: {EXPECTED_GAME_SHA256}")
    out.append("uc_emu32 selftest: PASS")
    out.append("")

    # Verify CRT constants initialized by real bytes
    chk("crt_sf_0_val", m.r32(0x6FBB81D4) == 0x00000000, f"0x{m.r32(0x6FBB81D4):08x}")
    chk("crt_sf_1_val", m.r32(0x6FBB81D8) == 0x3F800000, f"0x{m.r32(0x6FBB81D8):08x}")
    chk("crt_sf_100_val", m.r32(0x6FBB8248) == 0x42C80000, f"0x{m.r32(0x6FBB8248):08x}")

    # ==================================================================
    # V1: Q1 IsHeroUnitId / IsUnitIllusion / FindAbility('AHer') / CAbilityHero ctor
    # ==================================================================
    out.append("## V1. Q1 英雄判定、幻象门、FindAbility('AHer') 与 CAbilityHero 构造器真字节")
    id_cases = [
        ("Hamg", fcc("Hamg"), 1),
        ("Aaaa", fcc("Aaaa"), 1),
        ("Zzzz", fcc("Zzzz"), 1),
        ("hfoo", fcc("hfoo"), 0),
        ("@foo", fcc("@foo"), 0),
        ("[foo", fcc("[foo"), 0),
        ("0000", 0x00000000, 0),
        ("A000", 0x41000000, 1),
        ("Zfff", 0x5AFFFFFF, 1),
        ("a000", 0x61000000, 0),
    ]
    for lbl, val, exp in id_cases:
        eax, _ = m.call(0x6F1E7B50, args=(val,))
        chk(f"v1_is_hero_{lbl}", eax == exp, f"id=0x{val:08x} -> {eax} (exp {exp})")
        out.append(f"  IsHeroUnitId(0x{val:08x} '{lbl}') = {eax}")

    p0 = rig.make_player(slot=0, handicap=1.0, handicap_xp=1.0, food_used=10)
    hamg_skills = [
        (fcc("AHbz"), 3, 1, 0),
        (fcc("AHab"), 3, 1, 0),
        (fcc("AHwe"), 3, 1, 0),
        (fcc("AHmt"), 1, 6, 0),
    ]
    u_hamg, h_hamg, atk_hamg, mov_hamg = rig.make_hero(
        0x100001, "Hamg", 2, 14, 1.8, 17, 1.0, 19, 3.2, p0, hamg_skills, base_hp=100.0, base_mana=0.0, agent_id=101
    )
    # Check ctor fields
    chk("v1_ctor_vtable", m.r32(h_hamg) == 0x6F9E8270, f"vt=0x{m.r32(h_hamg):08x}")
    chk("v1_ctor_arr_caps", m.r32(h_hamg + 0xF0) == 5 and m.r32(h_hamg + 0x108) == 5 and m.r32(h_hamg + 0x120) == 5, "caps=5,5,5")
    # Real FindAbility('AHer') -> [unit+0x1f0]
    fa_ret, _ = m.call(0x6F46F440, args=(fcc("AHer"), 0, 0, 1, 1), ecx=u_hamg)
    chk("v1_find_ability_AHer", fa_ret == h_hamg, f"ret=0x{fa_ret:08x} exp=0x{h_hamg:08x}")
    # IsUnitIllusion(0x6f1e88c0) bit30
    ill0, _ = m.call(0x6F1E88C0, args=(0x100001,))
    m.w32(u_hamg + 0x5C, 0x40000000)
    ill1, _ = m.call(0x6F1E88C0, args=(0x100001,))
    # Illusion hero blocked by GetHeroLevel native gate -> returns 0!
    lv_ill, _ = m.call(0x6F1E2870, args=(0x100001,))
    m.w32(u_hamg + 0x5C, 0)
    lv_real, _ = m.call(0x6F1E2870, args=(0x100001,))
    chk("v1_illusion_gate", ill0 == 0 and ill1 == 1 and lv_ill == 0 and lv_real == 1, f"ill=({ill0},{ill1}) lv=({lv_ill},{lv_real})")
    out.append(f"  FindAbility(u, 'AHer') = 0x{fa_ret:08x} == [u+0x1f0]; IsUnitIllusion=({ill0},{ill1}); GetHeroLevel(ill)={lv_ill}, GetHeroLevel(real)={lv_real}")
    out.append("")

    # ==================================================================
    # V2: Q2 MiscInit_XPTables (0x6f02adb0) + AHer_GetLevelNeedXP (0x6f50b460)
    # ==================================================================
    out.append("## V2. Q2 XP 阈值表真字节生成 (MiscInit_XPTables @ 0x6f02adb0)")
    m.call(0x6F02ADB0)
    tbl_ptr = m.r32(0x6FBB8190)
    tbl_len = m.r32(0x6FBB818C)
    norm_ptr = m.r32(0x6FBB81A0)
    norm_len = m.r32(0x6FBB819C)
    need_xp = [m.r32(tbl_ptr + i * 12) for i in range(tbl_len)]
    grant_hero = [m.r32(tbl_ptr + i * 12 + 4) for i in range(tbl_len)]
    factor_u = [m.r32(tbl_ptr + i * 12 + 8) for i in range(tbl_len)]
    factor_f = [round(u2f(u), 4) for u in factor_u]
    grant_norm = [m.r32(norm_ptr + i * 4) for i in range(norm_len)]

    exp_need = [200, 500, 900, 1400, 2000, 2700, 3500, 4400, 5400, 5400]
    exp_grant_h = [100, 120, 160, 220, 300, 400, 500, 600, 700, 800]
    exp_factor = [0.8, 0.7, 0.6, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
    exp_norm = [25]
    for lv in range(2, 21):
        exp_norm.append(exp_norm[-1] + 5 * lv + 5)

    chk("v2_need_xp_table", need_xp == exp_need, str(need_xp))
    chk("v2_grant_hero_table", grant_hero == exp_grant_h, str(grant_hero))
    chk("v2_factor_xp_table", factor_f == exp_factor, str(factor_f))
    chk("v2_grant_normal_table", grant_norm == exp_norm, str(grant_norm))
    out.append(f"  MaxHeroLevel={tbl_len}, NeedHeroXP[0..9]   = {need_xp}")
    out.append(f"  GrantHeroXP[0..9]                 = {grant_hero}")
    out.append(f"  HeroFactorXP[0..9]                = {factor_f} (raw={[f'0x{x:08x}' for x in factor_u[:5]]})")
    out.append(f"  MaxUnitLevel={norm_len}, GrantNormalXP[0..19]= {grant_norm}")

    # Test AHer_GetLevelNeedXP clamping for k = -1..12
    clamp_res = []
    for k in range(-1, 13):
        v, _ = m.call(0x6F50B460, args=(k & 0xFFFFFFFF,), ecx=h_hamg)
        clamp_res.append((k, v))
    exp_clamp = [(-1, 200), (0, 200), (1, 200), (2, 500), (3, 900), (4, 1400), (5, 2000), (6, 2700), (7, 3500), (8, 4400), (9, 5400), (10, 5400), (11, 5400), (12, 5400)]
    chk("v2_get_level_need_clamp", clamp_res == exp_clamp, str(clamp_res))
    out.append(f"  AHer_GetLevelNeedXP(k=-1..12)     = {clamp_res}")

    # Custom non-integer formula test (A=1.25, B=75.5, C=10, NeedHeroXP=150, MaxHeroLevel=8)
    saved_misc = dict(rig.misc)
    rig.misc.update({
        "MaxHeroLevel": "8",
        "NeedHeroXP": "150",
        "NeedHeroXPFormulaA": "1.25",
        "NeedHeroXPFormulaB": "75.5",
        "NeedHeroXPFormulaC": "10",
    })
    m.w32(0x6FBB818C, 0)
    m.call(0x6F02ADB0)
    c_ptr = m.r32(0x6FBB8190)
    c_got = [m.r32(c_ptr + i * 12) for i in range(8)]
    # Independent softfloat recurrence model
    c_mod = [150]
    prev_u = f2u(150.0)
    A_u, B_u, C_u = f2u(1.25), f2u(75.5), f2u(10.0)
    for i in range(1, 8):
        prev_u = sf_add_u32(sf_add_u32(sf_mul_u32(A_u, prev_u), sf_mul_u32(B_u, f2u(float(i + 2)))), C_u)
        c_mod.append(sf_trunc(prev_u))
    c_mod[7] = c_mod[6]
    chk("v2_custom_nonint_formula", c_got == c_mod, f"got={c_got} mod={c_mod}")
    out.append(f"  Custom formula (A=1.25,B=75.5,C=10,base=150,max=8): {c_got} == model")

    # Restore standard MiscGame.txt table
    rig.misc = saved_misc
    m.w32(0x6FBB818C, 0)
    m.call(0x6F02ADB0)
    out.append("")

    # ==================================================================
    # V3: Q2 AddHeroXP / SuspendHeroXP / SetHeroXP / SetHeroLevel / StripHeroLevel
    # ==================================================================
    out.append("## V3. Q2 经验增减、升级、挂起、野怪衰减、SetHeroXP/Level 与降级真字节")
    # 3a: Stepwise AddHeroXP from Lv1 -> Lv10 (+overflow clamp)
    steps = [100, 100, 300, 400, 500, 600, 700, 800, 900, 1000, 5000]
    traj = []
    for dxp in steps:
        rig.log.clear()
        m.call(0x6F1D9DA0, args=(0x100001, dxp, 1))
        lv, _ = m.call(0x6F1E2870, args=(0x100001,))
        xp, _ = m.call(0x6F1E2A30, args=(0x100001,))
        sp, _ = m.call(0x6F1E2970, args=(0x100001,))
        ev = sum(1 for s in rig.log if "EVENT_HERO_LEVEL" in s)
        ec = sum(1 for s in rig.log if s == "eyecandy_levelup")
        traj.append((dxp, lv, xp, sp, ev, ec))
    exp_traj = [
        (100, 1, 100, 1, 0, 0),
        (100, 2, 200, 2, 1, 1),
        (300, 3, 500, 3, 1, 1),
        (400, 4, 900, 4, 1, 1),
        (500, 5, 1400, 5, 1, 1),
        (600, 6, 2000, 6, 1, 1),
        (700, 7, 2700, 7, 1, 1),
        (800, 8, 3500, 8, 1, 1),
        (900, 9, 4400, 9, 1, 1),
        (1000, 10, 5400, 10, 1, 1),
        (5000, 10, 5400, 10, 0, 0),  # max level XP clamped to 5400, no event!
    ]
    chk("v3_add_xp_1_to_10", traj == exp_traj, str(traj))
    out.append(f"  AddHeroXP 1->10 (+5000 clamp): {traj}")

    # 3b: SuspendHeroXP + SetHeroXP + SetHeroLevel quirk on fresh hero
    u_s, h_s, _, _ = rig.make_hero(0x100002, "Hpal", 1, 22, 2.7, 13, 1.5, 17, 1.8, p0, hamg_skills, agent_id=102)
    m.call(0x6F1F8810, args=(0x100002, 1))  # SuspendHeroXP(true)
    m.call(0x6F1D9DA0, args=(0x100002, 500, 0))
    xp_susp, _ = m.call(0x6F1E2A30, args=(0x100002,))
    lv_susp, _ = m.call(0x6F1E2870, args=(0x100002,))
    m.call(0x6F1F8810, args=(0x100002, 0))  # SuspendHeroXP(false)
    chk("v3_suspend_xp", xp_susp == 0 and lv_susp == 1 and m.r32(h_s + 0xEC) == 0, f"susp=({lv_susp},{xp_susp})")

    # SetHeroLevel(u, 1) quirk on Lv1 0 XP hero!
    m.call(0x6F1F57E0, args=(0x100002, 1, 0))
    lv_q1, _ = m.call(0x6F1E2870, args=(0x100002,))
    xp_q1, _ = m.call(0x6F1E2A30, args=(0x100002,))
    # SetHeroLevel(u, 5) -> Lv5 1400 XP; SetHeroLevel(u, 3) -> no-op
    m.call(0x6F1F57E0, args=(0x100002, 5, 0))
    lv_q5, _ = m.call(0x6F1E2870, args=(0x100002,))
    xp_q5, _ = m.call(0x6F1E2A30, args=(0x100002,))
    m.call(0x6F1F57E0, args=(0x100002, 3, 0))
    lv_q3, _ = m.call(0x6F1E2870, args=(0x100002,))
    # SetHeroXP downward (100) -> no-op; upward (2100) -> Lv6 2100 XP
    m.call(0x6F1F58F0, args=(0x100002, 100, 0))
    xp_dn, _ = m.call(0x6F1E2A30, args=(0x100002,))
    m.call(0x6F1F58F0, args=(0x100002, 2100, 0))
    lv_up, _ = m.call(0x6F1E2870, args=(0x100002,))
    xp_up, _ = m.call(0x6F1E2A30, args=(0x100002,))
    chk("v3_set_level_quirk_and_set_xp",
        (lv_q1, xp_q1) == (2, 200) and (lv_q5, xp_q5) == (5, 1400) and lv_q3 == 5 and xp_dn == 1400 and (lv_up, xp_up) == (6, 2100),
        f"SetLv(1)=({lv_q1},{xp_q1}) SetLv(5)=({lv_q5},{xp_q5}) SetLv(3)={lv_q3} SetXP(100)={xp_dn} SetXP(2100)=({lv_up},{xp_up})")
    out.append(f"  SuspendXP: lv={lv_susp},xp={xp_susp}; SetHeroLevel(1) quirk: lv={lv_q1},xp={xp_q1}; SetHeroLevel(5): lv={lv_q5},xp={xp_q5}; SetHeroXP(100)={xp_dn}, SetHeroXP(2100)=({lv_up},{xp_up})")

    # 3c: Combat XP with applyPlayerXpRate=1 (HandicapXP=0.8) & applyCreepFactor=1 (cross-level creep decay)
    p_hd = rig.make_player(slot=1, handicap=1.0, handicap_xp=0.8)
    u_c, h_c, _, _ = rig.make_hero(0x100003, "Obla", 3, 18, 2.0, 24, 1.75, 16, 2.25, p_hd, hamg_skills, agent_id=103)
    xp_buf = m.alloc(4)
    m.w32(xp_buf, f2u(1000.0))
    # arg0=&sf(1000), arg1=0(eyecandy), arg2=0, arg3=1(handicapXP=0.8 -> 800), arg4=1(creep factor [0.8,0.7,0.6,0.5,0.0]), arg5=0
    m.call(0x6F50A9D0, args=(xp_buf, 0, 0, 1, 1, 0), ecx=h_c)
    lv_c, _ = m.call(0x6F1E2870, args=(0x100003,))
    xp_c, _ = m.call(0x6F1E2A30, args=(0x100003,))
    # Independent model:
    # raw = 1000 * 0.8 = 800
    # Lv1 (idx 0, factor=0.8, need=200): 0 + 800*0.8 = 640 > 200 -> consume (200-0)/0.8 = 250, rem=550, cur=200
    # Lv2 (idx 1, factor=0.7, need=500): 200 + 550*0.7 = 585 > 500 -> consume (500-200)/0.7 = 428.57144, rem=121.42856, cur=500
    # Lv3 (idx 2, factor=0.6, need=900): 500 + 121.42856*0.6 = 572.8571 -> <900, round=573!
    chk("v3_combat_creep_xp_decay", lv_c == 3 and xp_c == 573, f"lv={lv_c},xp={xp_c}")
    out.append(f"  Combat XP (raw=1000, handicapXP=0.8, creepFactor=1): lv={lv_c}, xp={xp_c} (800 -> Lv1:250@0.8 -> Lv2:428.57@0.7 -> Lv3:121.43*0.6=+72.86 -> round=573)")

    # 3d: UnitStripHeroLevel (0x6f1fb370) — 3 distinct sub-cases
    # Setup Lv6 hero: AHbz(Lv3, req=1/3/5), AHab(Lv2, req=1/3), AHmt(Lv1, req=6), unspent sp=0
    u_st, h_st, _, _ = rig.make_hero(0x100004, "Hamg", 2, 14, 1.8, 17, 1.0, 19, 3.2, p0, hamg_skills, agent_id=104)
    m.call(0x6F1F57E0, args=(0x100004, 6, 0))  # Lv6, xp=2000, sp=6
    # Learn AHbz x3, AHab x2, AHmt x1 -> sp=0
    for sid in [fcc("AHbz"), fcc("AHab"), fcc("AHbz"), fcc("AHab"), fcc("AHbz"), fcc("AHmt")]:
        m.call(0x6F1F3CB0, args=(0x100004, sid))
    sp_pre, _ = m.call(0x6F1E2970, args=(0x100004,))
    # Strip 1 level (6 -> 5): AHmt requires Lv6 > 5 -> REMOVED; AHbz(Lv3 req=5<=5) & AHab(Lv2 req=3<=5) kept; XP -> Need(4)=1400
    rig.log.clear()
    r1, _ = m.call(0x6F1FB370, args=(0x100004, 1))
    lv_s1, _ = m.call(0x6F1E2870, args=(0x100004,))
    xp_s1, _ = m.call(0x6F1E2A30, args=(0x100004,))
    sp_s1, _ = m.call(0x6F1E2970, args=(0x100004,))
    has_mt1 = (u_st, fcc("AHmt")) in rig.unit_abils
    # Strip 1 more (5 -> 4): AHbz Lv3 requires Lv5 > 4 -> demoted to Lv2! XP -> Need(3)=900
    r2, _ = m.call(0x6F1FB370, args=(0x100004, 1))
    lv_s2, _ = m.call(0x6F1E2870, args=(0x100004,))
    xp_s2, _ = m.call(0x6F1E2A30, args=(0x100004,))
    bz_lv2 = m.r32(rig.unit_abils[(u_st, fcc("AHbz"))] + 0x50) + 1
    # Strip 1 more (4 -> 3): AHbz(Lv2,req=3<=3) & AHab(Lv2,req=3<=3) both valid, sp=0 -> highest-level first-slot AHbz demoted 2->1! XP -> Need(2)=500
    r3, _ = m.call(0x6F1FB370, args=(0x100004, 1))
    lv_s3, _ = m.call(0x6F1E2870, args=(0x100004,))
    xp_s3, _ = m.call(0x6F1E2A30, args=(0x100004,))
    bz_lv3 = m.r32(rig.unit_abils[(u_st, fcc("AHbz"))] + 0x50) + 1
    # Strip 5 levels (exceeds remaining 3 -> stops at Lv1, XP=0)
    r4, _ = m.call(0x6F1FB370, args=(0x100004, 5))
    lv_s4, _ = m.call(0x6F1E2870, args=(0x100004,))
    xp_s4, _ = m.call(0x6F1E2A30, args=(0x100004,))
    # Strip on Lv1 with sp=0 -> returns 0
    r5, _ = m.call(0x6F1FB370, args=(0x100004, 1))
    chk("v3_strip_levels",
        sp_pre == 0 and (r1, lv_s1, xp_s1, sp_s1, has_mt1) == (1, 5, 1400, 0, False)
        and (r2, lv_s2, xp_s2, bz_lv2) == (1, 4, 900, 2)
        and (r3, lv_s3, xp_s3, bz_lv3) == (1, 3, 500, 1)
        and (r4, lv_s4, xp_s4) == (1, 1, 0) and r5 == 0,
        f"s1=({r1},{lv_s1},{xp_s1},{has_mt1}) s2=({r2},{lv_s2},{xp_s2},bz={bz_lv2}) s3=({r3},{lv_s3},{xp_s3},bz={bz_lv3}) s4=({r4},{lv_s4},{xp_s4}) s5={r5}")
    out.append(f"  StripHeroLevel: 6->5(AHmt removed,xp={xp_s1}) -> 4(AHbz 3->2,xp={xp_s2}) -> 3(highest AHbz 2->1,xp={xp_s3}) -> strip5(lv={lv_s4},xp={xp_s4}) -> Lv1 strip={r5}")
    out.append("")

    # ==================================================================
    # V4: Q3 三围读写、绿字扣回与 8 项衍生属性真字节对拍
    # ==================================================================
    out.append("## V4. Q3 三围读写与 8 项衍生属性真字节对拍")
    # Three representative heroes: Hamg (INT=2), Hpal (STR=1), Obla (AGI=3)
    heroes_spec = [
        ("Hamg", 2, 14, 1.8, 17, 1.0, 19, 3.2, 0x100010, 201),
        ("Hpal", 1, 22, 2.7, 13, 1.5, 17, 1.8, 0x100011, 202),
        ("Obla", 3, 18, 2.0, 24, 1.75, 16, 2.25, 0x100012, 203),
    ]
    tmp_f = m.alloc(8)
    hd_buf = m.alloc(4)
    for name, prim, bs, sp_, ba, ap_, bi, ip_, hnd, aid in heroes_spec:
        u_, h_, _, _ = rig.make_hero(hnd, name, prim, bs, sp_, ba, ap_, bi, ip_, p0, hamg_skills, agent_id=aid)
        # Add +6 STR, +3 AGI, +4 INT item bonus into stored slot + bonuses map
        m.w32(h_ + 0x94, bs + 6)
        m.w32(h_ + 0xA8, ba + 3)
        rig.agile_vals[h_ + 0x7C] = bi + 4
        rig.bonuses_by_unit[u_] = (6, 3, 4)
        rows_s = []
        for lv in (1, 2, 5, 10):
            rig.agile_vals[h_ + 0x6C] = lv - 1
            s_inc, _ = m.call(0x6F1E29D0, args=(hnd, 1))
            s_exc, _ = m.call(0x6F1E29D0, args=(hnd, 0))
            a_inc, _ = m.call(0x6F1E27B0, args=(hnd, 1))
            a_exc, _ = m.call(0x6F1E27B0, args=(hnd, 0))
            i_inc, _ = m.call(0x6F1E2810, args=(hnd, 1))
            i_exc, _ = m.call(0x6F1E2810, args=(hnd, 0))
            # Independent model
            ms = bs + 6 + sf_trunc(u2f(f2u(float(lv - 1) * u2f(f2u(sp_)))))
            ma = ba + 3 + sf_trunc(u2f(f2u(float(lv - 1) * u2f(f2u(ap_)))))
            mi = bi + 4 + sf_trunc(u2f(f2u(float(lv - 1) * u2f(f2u(ip_)))))
            ok_stat = (s_inc == ms and s_exc == ms - 6 and a_inc == ma and a_exc == ma - 3 and i_inc == mi and i_exc == mi - 4)
            chk(f"v4_stat_{name}_lv{lv}", ok_stat, f"got=({s_inc}/{s_exc},{a_inc}/{a_exc},{i_inc}/{i_exc})")

            # Derived formulas at lv=1 and lv=10
            if lv in (1, 10):
                m.call(0x6F50AFE0, args=(tmp_f,), ecx=h_)
                d_atk = m.r32(tmp_f)
                m.w32(hd_buf, f2u(1.0))
                m.call(0x6F50B150, args=(tmp_f, hd_buf), ecx=h_)
                d_hp1 = m.r32(tmp_f)
                m.w32(hd_buf, f2u(0.7))
                m.call(0x6F50B150, args=(tmp_f, hd_buf), ecx=h_)
                d_hp7 = m.r32(tmp_f)
                m.call(0x6F50B200, args=(tmp_f,), ecx=h_)
                d_hpr = m.r32(tmp_f)
                m.call(0x6F50B0B0, args=(tmp_f,), ecx=h_)
                d_def = m.r32(tmp_f)
                m.call(0x6F50B030, args=(tmp_f,), ecx=h_)
                d_asp = m.r32(tmp_f)
                m.call(0x6F50B3C0, args=(tmp_f,), ecx=h_)
                d_msp = m.r32(tmp_f)
                m.call(0x6F50B2A0, args=(tmp_f,), ecx=h_)
                d_mp = m.r32(tmp_f)
                m.call(0x6F50B320, args=(tmp_f,), ecx=h_)
                d_mpr = m.r32(tmp_f)

                prim_v = ms if prim == 1 else (mi if prim == 2 else ma)
                e_atk = sf_mul_u32(f2u(1.0), f2u(float(prim_v)))
                e_hp1 = sf_mul_u32(sf_mul_u32(f2u(25.0), f2u(float(ms))), f2u(1.0))
                e_hp7 = sf_mul_u32(sf_mul_u32(f2u(25.0), f2u(float(ms))), f2u(0.7))
                e_hpr = sf_mul_u32(f2u(0.05), f2u(float(ms)))
                e_def = sf_add_u32(sf_mul_u32(f2u(0.30), f2u(float(ma))), f2u(-2.0))
                e_asp = sf_mul_u32(f2u(0.02), f2u(float(ma)))
                e_msp = sf_mul_u32(f2u(0.0), f2u(float(ma)))
                e_mp = sf_mul_u32(f2u(15.0), f2u(float(mi)))
                e_mpr = sf_mul_u32(f2u(0.05), f2u(float(mi)))
                ok_der = (
                    d_atk == e_atk and d_hp1 == e_hp1 and d_hp7 == e_hp7
                    and d_hpr == e_hpr and d_def == e_def and d_asp == e_asp
                    and d_msp == e_msp and d_mp == e_mp and d_mpr == e_mpr
                )
                chk(f"v4_derived_{name}_lv{lv}", ok_der,
                    f"atk=0x{d_atk:08x} hp1=0x{d_hp1:08x} hp0.7=0x{d_hp7:08x} hpr=0x{d_hpr:08x} def=0x{d_def:08x} asp=0x{d_asp:08x} mp=0x{d_mp:08x} mpr=0x{d_mpr:08x}")
                rows_s.append(
                    f"Lv{lv}: S={s_inc}({s_exc}) A={a_inc}({a_exc}) I={i_inc}({i_exc}) | "
                    f"atk=+{u2f(d_atk):g} hp(1.0/0.7)=+{u2f(d_hp1):g}/+{u2f(d_hp7):.2f}(0x{d_hp7:08x}) hpr=+{u2f(d_hpr):.2f}(0x{d_hpr:08x}) "
                    f"def={u2f(d_def):+.2f}(0x{d_def:08x}) asp=+{u2f(d_asp):.2f} mp=+{u2f(d_mp):g} mpr=+{u2f(d_mpr):.2f}"
                )
        out.append(f"  {name}(prim={prim}, bonus=+6/+3/+4): " + " ; ".join(rows_s))

    # SetHeroStr/Agi/Int with bonus (+6/+3/+4) + ModifyMaxLife/Mana mode=1 vs mode=2
    u_set, h_set, atk_set, _ = rig.make_hero(0x100013, "Hpal", 1, 20, 2.0, 15, 1.0, 10, 1.0, p0, hamg_skills, base_hp=600.0, base_mana=200.0, agent_id=204)
    # Apply initial derived baselines
    m.call(0x6F50CFA0, ecx=h_set)
    # Now set HP=300/600 (50%) and Mana=100/200 (50%) directly to test mode=1 vs mode=2 cleanly!
    rig.unit_life[u_set] = [300.0, 600.0]
    rig.unit_mana[u_set] = [100.0, 200.0]
    d_buf = m.alloc(4)
    # mode=1 (permanent=0): +100 maxHP -> keeps 50% ratio -> 350/700
    m.w32(d_buf, f2u(100.0))
    m.call(0x6F633000, args=(d_buf, 1), ecx=u_set)
    hp_m1 = tuple(rig.unit_life[u_set])
    # mode=2 (permanent=1): +100 maxHP -> adds +100 to both -> 450/800
    m.call(0x6F633000, args=(d_buf, 2), ecx=u_set)
    hp_m2_up = tuple(rig.unit_life[u_set])
    # mode=2 (permanent=1): -500 maxHP (while alive, cur=450 -> 450-500=-50 clamped to 1.0, max=300!)
    m.w32(d_buf, f2u(-500.0))
    m.call(0x6F633000, args=(d_buf, 2), ecx=u_set)
    hp_m2_dn = tuple(rig.unit_life[u_set])
    # Same for Unit_ModifyMaxMana (0x6f652fa0): mode=1 keeps 50% (100/200 -> 150/300), mode=2 adds +100 (150/300 -> 250/400)
    m.w32(d_buf, f2u(100.0))
    m.call(0x6F652FA0, args=(d_buf, 1), ecx=u_set)
    mp_m1 = tuple(rig.unit_mana[u_set])
    m.call(0x6F652FA0, args=(d_buf, 2), ecx=u_set)
    mp_m2 = tuple(rig.unit_mana[u_set])
    chk("v4_modify_life_mana_modes",
        hp_m1 == (350.0, 700.0) and hp_m2_up == (450.0, 800.0) and hp_m2_dn == (1.0, 300.0)
        and mp_m1 == (150.0, 300.0) and mp_m2 == (250.0, 400.0),
        f"hp=(m1:{hp_m1}, m2+:{hp_m2_up}, m2-:{hp_m2_dn}) mp=(m1:{mp_m1}, m2+:{mp_m2})")
    out.append(f"  ModifyMaxLife(0x6f633000): 300/600 --(+100,m1)--> {hp_m1} --(+100,m2)--> {hp_m2_up} --(-500,m2)--> {hp_m2_dn}")
    out.append(f"  ModifyMaxMana(0x6f652fa0): 100/200 --(+100,m1)--> {mp_m1} --(+100,m2)--> {mp_m2}")

    # SetHeroStr/Agi/Int with bonus (+6/+3/+4): keeps bonus intact
    m.w32(h_set + 0x94, 20 + 6)
    m.w32(h_set + 0xA8, 15 + 3)
    rig.agile_vals[h_set + 0x7C] = 10 + 4
    rig.bonuses_by_unit[u_set] = (6, 3, 4)
    m.call(0x6F1F5890, args=(0x100013, 30, 1))
    s_after_0, _ = m.call(0x6F1E29D0, args=(0x100013, 0))
    s_after_1, _ = m.call(0x6F1E29D0, args=(0x100013, 1))
    m.call(0x6F1F5720, args=(0x100013, 25, 0))
    a_after_0, _ = m.call(0x6F1E27B0, args=(0x100013, 0))
    a_after_1, _ = m.call(0x6F1E27B0, args=(0x100013, 1))
    m.call(0x6F1F5780, args=(0x100013, 22, 1))
    i_after_0, _ = m.call(0x6F1E2810, args=(0x100013, 0))
    i_after_1, _ = m.call(0x6F1E2810, args=(0x100013, 1))
    chk("v4_set_str_agi_int_with_bonus",
        (s_after_0, s_after_1) == (30, 36)
        and (a_after_0, a_after_1) == (25, 28)
        and (i_after_0, i_after_1) == (22, 26),
        f"S=({s_after_0},{s_after_1}) A=({a_after_0},{a_after_1}) I=({i_after_0},{i_after_1})")
    out.append(f"  SetHeroStr(30)/Agi(25)/Int(22) with bonus (+6/+3/+4): S=({s_after_0},{s_after_1}) A=({a_after_0},{a_after_1}) I=({i_after_0},{i_after_1})")
    out.append("")

    # ==================================================================
    # V5: Q4 技能门槛、学习与 'AUfa'->'AUfu' 别名真字节
    # ==================================================================
    out.append("## V5. Q4 技能学习门槛、扣点、事件与 'AUfa'->'AUfu' 别名真字节")
    lich_skills = [
        (fcc("AUfn"), 3, 1, 0),  # skip=0 -> MiscGame HeroAbilityLevelSkip=2 -> req 1,3,5
        (fcc("AUfu"), 3, 1, 0),  # Frost Armor autocast (alias target for AUfa!)
        (fcc("AUdr"), 3, 1, 3),  # custom skip=3 -> req 1,4,7
        (fcc("AUdd"), 1, 6, 0),  # ultimate req=6
    ]
    u_li, h_li, _, _ = rig.make_hero(0x100020, "Ulic", 2, 15, 2.0, 14, 1.0, 20, 3.4, p0, lich_skills, agent_id=210)
    req_table = []
    for slot_i, next_lv0, exp_req in [(0, 0, 1), (0, 1, 3), (0, 2, 5), (2, 0, 1), (2, 1, 4), (2, 2, 7), (3, 0, 6)]:
        r_lv, _ = m.call(0x6F50C880, args=(slot_i, next_lv0), ecx=h_li)
        chk(f"v5_req_s{slot_i}_l{next_lv0}", r_lv == exp_req, f"got={r_lv} exp={exp_req}")
        req_table.append((slot_i, next_lv0, r_lv))
    out.append(f"  AHer_GetSkillReqHeroLevel (slot,curLv)->reqHeroLv: {req_table}")

    # Test learning sequence on Lv1 Lich (sp=1)
    # 1) Try ultimate AUdd at Lv1 -> blocked (req=6 > 1), sp stays 1
    rig.log.clear()
    m.call(0x6F1F3CB0, args=(0x100020, fcc("AUdd")))
    sp1, _ = m.call(0x6F1E2970, args=(0x100020,))
    chk("v5_learn_ult_blocked_lv1", sp1 == 1 and (u_li, fcc("AUdd")) not in rig.unit_abils, f"sp={sp1}")
    # 2) Learn via alias 'AUfa' -> matches slot 1 'AUfu', adds AUfu Lv1, fires event, sp 1->0!
    rig.log.clear()
    m.call(0x6F1F3CB0, args=(0x100020, fcc("AUfa")))
    sp2, _ = m.call(0x6F1E2970, args=(0x100020,))
    has_aufu = (u_li, fcc("AUfu")) in rig.unit_abils
    ev_aufu = any("EVENT_HERO_SKILL" in s and "41556675" in s for s in rig.log)
    chk("v5_learn_aufa_alias", sp2 == 0 and has_aufu and ev_aufu, f"sp={sp2} has_aufu={has_aufu} log={rig.log}")
    # 3) Try learn with sp=0 -> LEARN_ERR code=0
    rig.log.clear()
    m.call(0x6F1F3CB0, args=(0x100020, fcc("AUfn")))
    chk("v5_learn_no_sp", "LEARN_ERR(code=0,abil=0x4155666e)" in rig.log, str(rig.log))
    # 4) Level up to Lv3 (sp=2), upgrade AUfu 1->2 via SelectHeroSkill('AUfu'), check lv=2 & sp=1
    m.call(0x6F1F57E0, args=(0x100020, 3, 0))
    rig.log.clear()
    m.call(0x6F1F3CB0, args=(0x100020, fcc("AUfu")))
    sp3, _ = m.call(0x6F1E2970, args=(0x100020,))
    aufu_lv = m.r32(rig.unit_abils[(u_li, fcc("AUfu"))] + 0x50) + 1
    ev_up2 = any("lv=2" in s for s in rig.log)
    chk("v5_upgrade_aufu_lv2", sp3 == 1 and aufu_lv == 2 and ev_up2, f"sp={sp3} lv={aufu_lv} log={rig.log}")
    # 5) Unknown skill ID -> LEARN_ERR code=1
    rig.log.clear()
    m.call(0x6F1F3CB0, args=(0x100020, fcc("AHbz")))
    chk("v5_learn_unknown_id", "LEARN_ERR(code=1,abil=0x4148627a)" in rig.log, str(rig.log))
    out.append(f"  SelectHeroSkill: AUdd@Lv1 blocked(sp={sp1}); alias 'AUfa'->'AUfu' learned(sp={sp2},ev={ev_aufu}); sp=0 err0; Lv3 upgrade AUfu->Lv{aufu_lv}(sp={sp3}); unknown 'AHbz' err1")
    out.append("")

    # ==================================================================
    # V6: Q5 ReviveHero 门控/调用序 + Player_GetHeroList 排名打分真字节
    # ==================================================================
    out.append("## V6. Q5 ReviveHero 门控/序与 Player_GetHeroList 排名打分真字节")
    u_rv, h_rv, _, _ = rig.make_hero(0x100030, "Hpal", 1, 22, 2.7, 13, 1.5, 17, 1.8, p0, hamg_skills, base_hp=650.0, base_mana=255.0, agent_id=301)
    rig.unit_food[fcc("Hpal")] = 5
    rig.unit_mana0[fcc("Hpal")] = 100.0
    # Put u_rv into player's revivable array [p0+0x2b4][0]
    rev_arr_p = m.r32(p0 + 0x2B4)
    m.w32(rev_arr_p, u_rv)
    px, py = m.alloc(4), m.alloc(4)
    m.w32(px, f2u(512.0))
    m.w32(py, f2u(-256.0))

    # Gate 1: alive (bit8=0) -> 0
    g_alive, _ = m.call(0x6F1F3300, args=(0x100030, px, py, 1))
    # Set dead (bit8=0x100)
    m.w32(u_rv + 0x5C, 0x100)
    # Gate 2: already queued at altar -> 0
    rig.revive_queued = True
    g_queued, _ = m.call(0x6F1F3300, args=(0x100030, px, py, 1))
    rig.revive_queued = False
    # Gate 3: food_used(10) + hero_food(5) > ceiling(12) -> 0
    rig.food_ceiling = 12
    g_food, _ = m.call(0x6F1F3300, args=(0x100030, px, py, 1))
    rig.food_ceiling = 100
    # Gate 4: pass! (doEyecandy=1)
    rig.log.clear()
    g_ok, _ = m.call(0x6F1F3300, args=(0x100030, px, py, 1))
    rev_slot_after = m.r32(rev_arr_p)
    dead_bit_after = (m.r32(u_rv + 0x5C) >> 8) & 1
    exp_rev_seq = [
        "EVENT_HERO_REVIVE_START(0x8022c/0x80251)",
        "PLACE_VT180(x=512.0,y=-256.0,findNearest=1)",
        "REVIVE_FINALIZE(slot=0,life=650.0,mana=100.0,flags=0x502,a5=1)",
        "REVIVE_EYECANDY",
        "EVENT_HERO_REVIVE_FINISH(0x8022e/0x80253)",
    ]
    chk("v6_revive_gates_and_seq",
        g_alive == 0 and g_queued == 0 and g_food == 0 and g_ok == 1 and rev_slot_after == 0 and dead_bit_after == 0 and rig.log == exp_rev_seq,
        f"gates=({g_alive},{g_queued},{g_food},{g_ok}) slot={rev_slot_after} dead={dead_bit_after} log={rig.log}")
    out.append(f"  ReviveHero gates: alive={g_alive}, queued={g_queued}, food_over={g_food}, ok={g_ok}, rev_slot_cleared={rev_slot_after==0}")
    out.append(f"  ReviveHero trace: {' -> '.join(rig.log)}")

    # Player_GetHeroList (0x6f23de30) ranking & tie-break
    u_r1, h_r1, _, _ = rig.make_hero(0x100041, "Hamg", 2, 14, 1.8, 17, 1.0, 19, 3.2, p0, hamg_skills, agent_id=50)
    u_r2, h_r2, _, _ = rig.make_hero(0x100042, "Hpal", 1, 22, 2.7, 13, 1.5, 17, 1.8, p0, hamg_skills, agent_id=30)
    u_r3, h_r3, _, _ = rig.make_hero(0x100043, "Hpal", 1, 22, 2.7, 13, 1.5, 17, 1.8, p0, hamg_skills, agent_id=20)
    # Give u_r1 Lv3 xp=600, u_r2 & u_r3 tied at Lv3 xp=600 with identical stats -> u_r3 (agent_id=20) ranks ahead of u_r2 (agent_id=30)!
    rig.agile_vals[h_r1 + 0x6C] = 2; m.w32(h_r1 + 0x8C, 600)  # S=17, A=19, I=25 -> sum=61, score=(300600)*10+61=3006061
    rig.agile_vals[h_r2 + 0x6C] = 2; m.w32(h_r2 + 0x8C, 600)  # S=27, A=16, I=20 -> sum=63, score=3006063, id=30
    rig.agile_vals[h_r3 + 0x6C] = 2; m.w32(h_r3 + 0x8C, 600)  # S=27, A=16, I=20 -> sum=63, score=3006063, id=20
    rig.collect_heroes = [u_r1, u_r2, u_r3]
    out_vec = m.alloc(16)
    m.call(0x6F23DE30, args=(out_vec,), ecx=p0)
    cnt_r = m.r32(out_vec + 4)
    arr_r = m.r32(out_vec + 8)
    ranked = [m.r32(arr_r + i * 4) for i in range(cnt_r)]
    ranked_ids = [m.r32(x + 0xC) for x in ranked]
    chk("v6_hero_rank_order", ranked == [u_r3, u_r2, u_r1], f"ranked_agent_ids={ranked_ids} exp=[20,30,50]")
    out.append(f"  Player_GetHeroList(0x6f23de30) order (agent_id): {ranked_ids} (scores: 3006063@id20 > 3006063@id30 > 3006061@id50)")
    out.append("")

    # Final tally
    passed = sum(1 for _, ok, _ in checks if ok)
    failed = [c for c in checks if not c[1]]
    out.append(f"## 自检汇总: PASS={passed}/{len(checks)} FAIL={len(failed)}")
    for n, ok, d in checks:
        if not ok:
            out.append(f"  [FAIL] {n}: {d}")

    body = "\n".join(out) + "\n"
    digest = hashlib.sha256(body.encode("utf-8")).hexdigest()
    print(f"probe_e0308_hero_emu: PASS={passed}/{len(checks)} FAIL={len(failed)} sha256={digest}")
    if failed:
        for n, _, d in failed:
            print(f"  FAIL: {n} -> {d}")
        sys.exit(1)

    if write_mode:
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(body)
        print(f"WROTE {SUMMARY_OUT} ({len(body.encode('utf-8'))}B, sha256={digest})")


if __name__ == "__main__":
    main()
