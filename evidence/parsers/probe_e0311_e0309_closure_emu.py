#!/usr/bin/env python3
"""E-0311 增补一 ＋ E-0309 增补三 Unicorn 真字节执行台探针（B11-EV 纯取证窗）。

覆盖（共 64+ 组真字节向量：Q1 E-0311 32 组 ＋ Q2 E-0309 32 组）：
- Q1 (E-0311):
  - U-QB-2: FUN_6f3266a0 玩家队色表下标 0..15（16 组）
  - U-QB-3: 0x6f3b54a0 比较器实参 maxlen==0x7fffffff（4 组）
  - U-QB-4: LeaderboardAddItem/LeaderboardSetLabel/MultiboardSetItemsValue/MultiboardSetItemsIcon 均经 0x6f1fba20（4 组）
  - U-QB-8: MultiboardDisplay@0x6f22bdf0 (flag 0/1 -> SetMultiboard NULL/frame) + DestroyMultiboard@0x6f20ff40（4 组）
  - 勘误候选: PlayerSetLeaderboard@0x6f1f1f00 (null player / null lb / non-local / local，4 组)
- Q2 (E-0309):
  - U-I7: FUN_6f639ed0 CItemDB 查 cooldownID（4 组）
  - U-I6: AInv_IsFull@0x6f540cc0（6 组）+ AInv_CanPowerup@0x6f5272e0（4 组）+ FUN_6f6528a0（4 组）
  - U-I11: 0x6f24d0b0/0x6f24d3c0/0x6f24ce50 填充体（6 组）+ 0x6f248040/0x6f6678d0 解析体（4 组）
  - U-I13: DestroyItemPool@0x6f1df680（2 组）
  - U-I5: CItem_InitFromType@0x6f63b4e0 标志位映射与 uses==0->0x1000（2 组）

运行：
  PYTHONPATH=D:/code/GameCode/war3rs/.local/pylib python -I evidence/parsers/probe_e0311_e0309_closure_emu.py
"""

import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "evidence", "parsers"))

from uc_emu32 import Machine  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3_EXE = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0311-e0309-closure-emu.txt")

EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"


class EmuWrap:
    def __init__(self, m):
        self._m = m
        self.mu = m.mu
        self.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
        self.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
        self.add_func_hook(0x6F771125, lambda w, _ab: (0, w.mu.reg_read(xr.UC_X86_REG_EAX)))

    def alloc(self, n):
        return self._m.alloc(n)

    def add_func_hook(self, va, fn):
        self._m.add_func_hook(va, lambda _raw_m, ab: fn(self, ab))

    def call(self, entry, args=(), ecx=0, edx=0):
        eax, _esp = self._m.call(entry, args=args, ecx=ecx, edx=edx)
        return eax

    def read(self, addr, n):
        return bytes(self.mu.mem_read(addr, n))

    def write(self, addr, b):
        self.mu.mem_write(addr, b)

    def ru32(self, addr):
        return struct.unpack("<I", self.mu.mem_read(addr, 4))[0]

    def wu32(self, addr, v):
        self.mu.mem_write(addr, struct.pack("<I", v & 0xFFFFFFFF))

    def wf32(self, addr, v):
        self.mu.mem_write(addr, struct.pack("<f", v))

    def reg(self, r):
        return self.mu.reg_read(r)


def main():
    lines = []
    passed = 0
    total = 0

    def check(tag, cond, detail):
        nonlocal passed, total
        total += 1
        status = "PASS" if cond else "FAIL"
        if cond:
            passed += 1
        lines.append(f"[{status}] {tag}: {detail}")

    game_sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    exe_sha = hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest()
    check("BIN-GAME", game_sha == EXPECTED_GAME_SHA, f"Game.dll sha256={game_sha}")
    check("BIN-EXE", exe_sha == EXPECTED_EXE_SHA, f"War3.exe sha256={exe_sha}")

    m = EmuWrap(Machine(GAME_DLL))

    # ==================================================================
    # Q1: E-0311 (32 vectors)
    # ==================================================================
    # 1. U-QB-2: FUN_6f3266a0 (16 player slots)
    tc_table = m.alloc(64 * 4)
    m.wu32(0x6FBE6194, tc_table)
    m.add_func_hook(0x6F324C90, lambda w, _ab: (0, w.reg(xr.UC_X86_REG_ECX)))
    for slot in range(16):
        got_ptr = m.call(0x6F3266A0, args=[], ecx=slot)
        check(f"QB2-TC-{slot:02d}", got_ptr == tc_table + slot * 4,
              f"slot={slot} -> ptr={got_ptr:#x} (table+{slot*4:#x})")

    # 2. U-QB-3: 0x6f3b54a0 (4 cases capturing maxlen==0x7fffffff)
    cmp_log = []
    m.add_func_hook(0x6F0516F0, lambda w, _ab: (0, w.ru32(w.reg(xr.UC_X86_REG_ECX))))
    m.add_func_hook(0x6F12070C, lambda w, ab: (
        cmp_log.append((w.ru32(ab), w.ru32(ab + 4), w.ru32(ab + 8))) or (3, -1 if w.ru32(ab) < w.ru32(ab + 4) else (1 if w.ru32(ab) > w.ru32(ab + 4) else 0))
    ))
    for i, (sa, sb) in enumerate([(0x100, 0x200), (0x200, 0x100), (0x300, 0x300), (0x400, 0x401)]):
        ia, ib = m.alloc(0x60), m.alloc(0x60)
        pa, pb = m.alloc(4), m.alloc(4)
        m.wu32(ia + 0x48, sa)
        m.wu32(ib + 0x48, sb)
        m.wu32(pa, ia)
        m.wu32(pb, ib)
        cmp_log.clear()
        m.call(0x6F3B54A0, args=[pa, pb])
        check(f"QB3-CMP-{i}", len(cmp_log) == 1 and cmp_log[0] == (sa, sb, 0x7FFFFFFF),
              f"args={cmp_log}")

    # 3. U-QB-4: 4 TRIGSTR callers (0x6f1efcf0, 0x6f1f00d0, 0x6f1f1370, 0x6f1f1300)
    trig_log = []
    m.add_func_hook(0x6F1CFED0, lambda w, _ab: (0, 0x50000 if w.reg(xr.UC_X86_REG_ECX) else 0))
    m.add_func_hook(0x6F1D03D0, lambda w, _ab: (0, w.reg(xr.UC_X86_REG_ECX)))
    m.add_func_hook(0x6F1D0290, lambda w, _ab: (0, 0x60000 if w.reg(xr.UC_X86_REG_ECX) else 0))
    m.add_func_hook(0x6F214320, lambda w, _ab: (0, 0x51000))
    m.add_func_hook(0x6F2143D0, lambda w, _ab: (0, 0x61000))
    m.add_func_hook(0x6F1FBA20, lambda w, _ab: (trig_log.append(w.reg(xr.UC_X86_REG_ECX)) or (0, 0x7777)))
    m.add_func_hook(0x6F38D2B0, lambda w, _ab: (3, 0))
    m.add_func_hook(0x6F22B780, lambda w, _ab: (1, 0))
    m.add_func_hook(0x6F3C1E00, lambda w, _ab: (1, 0))
    m.add_func_hook(0x6F3C1C70, lambda w, _ab: (1, 0))

    fake_player = m.alloc(0x40)
    m.write(fake_player, b"\x00" * 0x40)
    m.write(fake_player + 0x30, b"\x02")
    for tag, va, args in [
        ("QB4-AddItem", 0x6F1EFCF0, [1, 0xAA01, 42, fake_player]),
        ("QB4-SetLabel", 0x6F1F00D0, [1, 0xAA02]),
        ("QB4-MBSetItemsValue", 0x6F1F1370, [1, 0xAA03]),
        ("QB4-MBSetItemsIcon", 0x6F1F1300, [1, 0xAA04]),
    ]:
        trig_log.clear()
        m.call(va, args=args)
        check(tag, trig_log == [args[1]], f"0x6f1fba20 called with {trig_log}")

    # 4. U-QB-8: MultiboardDisplay@0x6f22bdf0 (2) + DestroyMultiboard@0x6f20ff40 (2)
    setmb_log = []
    m.add_func_hook(0x6F34F3A0, lambda w, _ab: (0, 0x80000))
    m.add_func_hook(0x6F3C0140, lambda w, _ab: (0, 0))
    m.add_func_hook(0x6F356BF0, lambda w, ab: (setmb_log.append(w.ru32(ab)) or (1, 0)))
    mb_proxy = m.alloc(0x40)
    m.write(mb_proxy, b"\x00" * 0x40)
    for flag, exp_arg in [(1, 0x61000), (0, 0)]:
        setmb_log.clear()
        m.call(0x6F22BDF0, args=[flag], ecx=mb_proxy)
        check(f"QB8-MBDISP-{flag}", setmb_log == [exp_arg] and m.ru32(mb_proxy + 0x28) == flag,
              f"flag={flag} -> SetMultiboard({setmb_log}), [+0x28]={m.ru32(mb_proxy + 0x28)}")

    m.add_func_hook(0x6F20BEA0, lambda w, _ab: (0, 0))
    m.add_func_hook(0x6F0385D0, lambda w, _ab: (0, 0))
    for init_disp in (0, 1):
        m.wu32(mb_proxy + 0x24, 0)
        m.wu32(mb_proxy + 0x28, init_disp)
        m.call(0x6F20FF40, args=[], ecx=mb_proxy)
        check(f"QB8-MBDTOR-{init_disp}", m.ru32(mb_proxy + 0x28) == init_disp,
              f"init={init_disp} -> [+0x28]={m.ru32(mb_proxy + 0x28)} unchanged")

    # 5. Errata candidate: PlayerSetLeaderboard@0x6f1f1f00 (4 cases)
    pslb_bind, pslb_disp = [], []
    is_local_p = [0]
    m.add_func_hook(0x6F24CEB0, lambda w, ab: (pslb_bind.append(w.ru32(ab)) or (1, 0)))
    m.add_func_hook(0x6F249300, lambda w, _ab: (0, is_local_p[0]))
    m.add_func_hook(0x6F22BDA0, lambda w, ab: (pslb_disp.append(w.ru32(ab)) or (1, 0)))
    for tag, p_arg, lb_arg, loc, exp_b, exp_d in [
        ("NullPlayer", 0, 1, 1, [], []),
        ("NullLB", fake_player, 0, 1, [], []),
        ("NonLocal", fake_player, 1, 0, [0x50000], []),
        ("Local", fake_player, 1, 1, [0x50000], [1]),
    ]:
        pslb_bind.clear()
        pslb_disp.clear()
        is_local_p[0] = loc
        m.call(0x6F1F1F00, args=[p_arg, lb_arg])
        check(f"QB-PSLB-{tag}", pslb_bind == exp_b and pslb_disp == exp_d,
              f"bind={pslb_bind}, disp={pslb_disp}")

    # ==================================================================
    # Q2: E-0309 (32 vectors)
    # ==================================================================
    # 1. U-I7: FUN_6f639ed0 CItemDB cooldownID lookup (4 cases)
    m.add_func_hook(0x6F17A710, lambda w, _ab: (0, w.ru32(w.reg(xr.UC_X86_REG_ECX))))
    buckets = m.alloc(4 * 12)
    m.write(buckets, b"\x00" * 48)
    node = m.alloc(0x80)
    m.write(node, b"\x00" * 0x80)
    m.wu32(node + 0x00, 0x636B6E67)  # hash
    m.wu32(node + 0x14, 0x636B6E67)  # key 'ckng'
    m.wu32(node + 0x70, 0x41496865)  # cooldownID 'AIhe'
    # bucket index = hash & 3 = 3
    m.wu32(buckets + 3 * 12 + 0, 0)
    m.wu32(buckets + 3 * 12 + 8, node)
    m.wu32(0x6FBEC254, buckets)
    m.wu32(0x6FBEC25C, 3)
    check("I7-CD-HIT", m.call(0x6F639ED0, args=[], ecx=0x636B6E67) == 0x41496865, "hit -> 0x41496865")
    check("I7-CD-MISS", m.call(0x6F639ED0, args=[], ecx=0x636B6E64) == 0, "miss -> 0")
    m.wu32(0x6FBEC25C, 0xFFFFFFFF)
    check("I7-CD-EMPTY", m.call(0x6F639ED0, args=[], ecx=0x636B6E67) == 0, "empty table (-1) -> 0")
    m.wu32(0x6FBEC25C, 3)
    m.wu32(node + 0x70, 0)
    check("I7-CD-ZERO", m.call(0x6F639ED0, args=[], ecx=0x636B6E67) == 0, "zero cooldownID -> 0")

    # 2. U-I6: AInv_IsFull@0x6f540cc0 (6 cases)
    inv_cnt, inv_cap = [0], [6]
    m.add_func_hook(0x6F543830, lambda w, _ab: (0, inv_cnt[0]))
    m.add_func_hook(0x6F53B1E0, lambda w, _ab: (0, inv_cap[0]))
    for cnt, cap, exp in [(0, 6, 0), (5, 6, 0), (6, 6, 1), (0, 0, 1), (2, 2, 1), (1, 2, 0)]:
        inv_cnt[0], inv_cap[0] = cnt, cap
        got = m.call(0x6F540CC0, args=[], ecx=0x70000)
        check(f"I6-FULL-{cnt}of{cap}", got == exp, f"{cnt}/{cap} -> {got}")

    # 3. U-I6: AInv_CanPowerup@0x6f5272e0 (4 cases)
    fval = [0.0]
    m.wf32(0x6FBB81D4, 0.0)
    m.add_func_hook(0x6F3F74D0, lambda w, ab: (w.wf32(w.ru32(ab), fval[0]) or (2, w.ru32(ab))))
    inv_obj = m.alloc(0x80)
    m.write(inv_obj, b"\x00" * 0x80)
    for tag, fv, exp in [("Zero", 0.0, 0), ("One", 1.0, 1), ("Half", 0.5, 1), ("Neg", -1.0, 1)]:
        fval[0] = fv
        got = m.call(0x6F5272E0, args=[], ecx=inv_obj)
        check(f"I6-PWR-{tag}", got == exp, f"f={fv} -> {got}")

    # 4. U-I6: FUN_6f6528a0 (4 cases)
    m.add_func_hook(0x6F3F7530, lambda w, ab: (w.wf32(w.ru32(ab), fval[0]) or (2, w.ru32(ab))))
    unit_obj = m.alloc(0x220)
    m.write(unit_obj, b"\x00" * 0x220)
    for tag, inv_p, dis_cnt, fv, exp in [
        ("NoInv", 0, 0, 1.0, 0),
        ("Disabled", inv_obj, 1, 1.0, 0),
        ("ZeroVal", inv_obj, 0, 0.0, 0),
        ("EnabledOk", inv_obj, 0, 1.0, 1),
    ]:
        m.wu32(unit_obj + 0x1F8, inv_p)
        m.wu32(inv_obj + 0x3C, dis_cnt)
        fval[0] = fv
        got = m.call(0x6F6528A0, args=[], ecx=unit_obj)
        check(f"I6-6528A0-{tag}", got == exp, f"inv={inv_p:#x}, dis={dis_cnt}, f={fv} -> {got}")

    # 5. U-I11: 0x6f24d0b0 / 0x6f24d3c0 / 0x6f24ce50 (6 cases)
    agl_node = m.alloc(0x40)
    m.wu32(agl_node + 0x0C, 0x2B61676C)
    m.wu32(agl_node + 0x14, 0x11112222)
    m.wu32(agl_node + 0x18, 0x33334444)
    m.add_func_hook(0x6F037350, lambda w, _ab: (0, agl_node if w.reg(xr.UC_X86_REG_ECX) == 1 else 0))
    ev_ctx = m.alloc(0x80)
    obj_ok = m.alloc(0x20)
    m.wu32(obj_ok + 0x0C, 1)
    m.wu32(obj_ok + 0x10, 2)
    for tag, va, off in [("OWNER", 0x6F24D0B0, 0x20), ("UNIT", 0x6F24D3C0, 0x2C), ("ITEM", 0x6F24CE50, 0x44)]:
        m.write(ev_ctx, b"\x00" * 0x80)
        m.call(va, args=[obj_ok], ecx=ev_ctx)
        check(f"I11-FILL-{tag}-OK", m.ru32(ev_ctx + off) == 0x11112222 and m.ru32(ev_ctx + off + 4) == 0x33334444,
              f"pair=({m.ru32(ev_ctx+off):#x},{m.ru32(ev_ctx+off+4):#x})")
        m.call(va, args=[0], ecx=ev_ctx)
        check(f"I11-FILL-{tag}-NULL", m.ru32(ev_ctx + off) == 0xFFFFFFFF and m.ru32(ev_ctx + off + 4) == 0xFFFFFFFF,
              f"null -> (-1,-1)")

    # 6. U-I11: 0x6f248040 / 0x6f6678d0 (4 cases)
    m.add_func_hook(0x6F044150, lambda w, _ab: (0, 0xCAFEBABE))
    for tag, va, off in [("PLAYER", 0x6F248040, 0x44), ("UNIT", 0x6F6678D0, 0x2C)]:
        m.wu32(ev_ctx + off, 0xFFFFFFFF)
        m.wu32(ev_ctx + off + 4, 0xFFFFFFFF)
        check(f"I11-GET-{tag}-EMPTY", m.call(va, args=[], ecx=ev_ctx) == 0, "(-1,-1) -> 0")
        m.wu32(ev_ctx + off, 0x1234)
        m.wu32(ev_ctx + off + 4, 0x5678)
        check(f"I11-GET-{tag}-VALID", m.call(va, args=[], ecx=ev_ctx) == 0xCAFEBABE, "valid -> 0xcafebabe")

    # 7. U-I13: DestroyItemPool@0x6f1df680 (2 cases)
    dtor_called = []
    fake_vt = m.alloc(0x80)
    dtor_stub = 0x6F1DF697  # safe ret gadget
    m.wu32(fake_vt + 0x5C, 0x6F1DF690)  # will be hooked
    m.add_func_hook(0x6F1DF690, lambda w, _ab: (dtor_called.append(w.reg(xr.UC_X86_REG_ECX)) or (0, 0)))
    pool_obj = m.alloc(0x20)
    m.wu32(pool_obj, fake_vt)
    m.add_func_hook(0x6F1CFD90, lambda w, _ab: (0, pool_obj if w.reg(xr.UC_X86_REG_ECX) else 0))
    m.call(0x6F1DF680, args=[0])
    check("I13-DTOR-NULL", dtor_called == [], "null handle -> no vt+0x5c call")
    m.call(0x6F1DF680, args=[1])
    check("I13-DTOR-VALID", dtor_called == [pool_obj], f"valid handle -> vt+0x5c({dtor_called})")

    # 8. U-I5: CItem_InitFromType@0x6f63b4e0 flag-mapping segment (2 cases via direct entry at 0x6f63b59c)
    # Verify exact flag bit packing on real Game.dll bytes [0x6f63b59c..0x6f63b60e]
    item_obj = m.alloc(0xA0)
    init_data = m.alloc(0x90)
    m.add_func_hook(0x6F04F160, lambda w, _ab: (0, 0xABCD))
    m.add_func_hook(0x6F63B616, lambda w, _ab: (0, w.ru32(item_obj + 0x20)))
    m._m.add_site_hook(0x6F63B59C, lambda mm: (
        mm.mu.reg_write(xr.UC_X86_REG_ESI, init_data),
        mm.mu.reg_write(xr.UC_X86_REG_EDI, item_obj),
    ))
    for tag, uses, f60, f64, f68, f6c, f70, f74, exp_mask in [
        ("Uses0_AllSet", 0, 1, 1, 1, 1, 1, 1, 0x3EC0),
        ("Uses3_Partial", 3, 1, 0, 1, 0, 1, 0, 0x0E00),
    ]:
        m.write(item_obj, b"\x00" * 0xA0)
        m.write(init_data, b"\x00" * 0x90)
        m.wu32(init_data + 0x58, 75)
        m.wu32(init_data + 0x5C, uses)
        m.wu32(init_data + 0x60, f60)
        m.wu32(init_data + 0x64, f64)
        m.wu32(init_data + 0x68, f68)
        m.wu32(init_data + 0x6C, f6c)
        m.wu32(init_data + 0x70, f70)
        m.wu32(init_data + 0x74, f74)
        got_mask = m.call(0x6F63B59C, args=[])
        check(f"I5-FLAGS-{tag}",
              got_mask == exp_mask and m.ru32(item_obj + 0x84) == uses and m.ru32(item_obj + 0x74) == 75,
              f"mask={got_mask:#x} (exp {exp_mask:#x}), charges={m.ru32(item_obj+0x84)}, life={m.ru32(item_obj+0x74)}")

    header = [
        f"E-0311 + E-0309 Closure Unicorn Emu Probe Summary: {passed}/{total} PASS",
        f"Game.dll SHA-256: {game_sha}",
        f"War3.exe SHA-256: {exe_sha}",
        "",
    ]
    out_text = "\n".join(header + lines) + "\n"
    os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
    with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(out_text)
    sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    print(f"Wrote {SUMMARY_OUT} ({passed}/{total} PASS), sha256={sha}")
    if passed != total:
        sys.exit(1)


if __name__ == "__main__":
    main()
