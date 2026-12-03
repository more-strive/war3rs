#!/usr/bin/env python3
"""E-0308 增补二 ＋ E-0309 增补四 Unicorn 真字节执行台探针（HIT-EV 纯取证窗，battle R73）。

覆盖（共 38 组真字节向量）：
- A 组 0x6f3fd450 逐玩家服务掩码 ((0x80<<idx) & [self+0x20])                    6 组
- B 组 0x6f3fd930 商店能力初始化写域（+0x468 播种 / +0x46c..+0x478 清零 /
      不触 +0x47c/+0x480 / [abil+0x20] |= 0x10000000）                          3 组
- C 组 0x6f327400 xpFactor(idx) 夹取 + 0x6f327450 xpFactorCount                    7 组
- D 组 0x6f3f7410/0x6f3f7470/0x6f3f74d0 三列取值体（stride 0x68, +0x20/+0x24/+0x28,
      [level+0x50] 越界 → 默认 0）                                              9 组
- E 组 0x6f5e35e0 商店购买距离门（三选择子 → 三 misc 键；range<=0 短路；
      owner 槽 <12；searcher==0 → FindClosestInRange；过滤通过 → 0xd000f 订单）   8 组
- F 组 0x6f3d80b0 目标顾客选择（GetBuyer 空 → 回退；服务掩码；'A'..'Z' 与
      [+0x5c]&0x40000000 门；回退链 0x6f3dcee0 → 0x6f3da8d0）                   5 组

运行：
  PYTHONPATH=D:/code/GameCode/war3rs/.local/pylib python -I evidence/parsers/probe_e0308_e0309_tail_emu.py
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
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0308-e0309-tail-emu.txt")

EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"


class Emu:
    def __init__(self, m):
        self._m = m
        self.mu = m.mu
        self.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
        self.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)

    def alloc(self, n):
        return self._m.alloc(n)

    def fh(self, va, fn):
        """func hook: fn(emu, argbase) -> (argc, eax)"""
        self._m.add_func_hook(va, lambda _m, ab: fn(self, ab))

    def site(self, va, eip_after, pre):
        """site hook: pre(machine) then jump to eip_after (skips the intercepted insns)."""

        def cb(m):
            pre(m)
            m.mu.reg_write(xr.UC_X86_REG_EIP, eip_after)

        self._m.add_site_hook(va, cb)

    def call(self, entry, args=(), ecx=None, edx=None):
        eax, _ = self._m.call(entry, args=args, ecx=ecx, edx=edx)
        return eax

    def r(self, a, n):
        return bytes(self.mu.mem_read(a, n))

    def w(self, a, b):
        self.mu.mem_write(a, b)

    def ru32(self, a):
        return struct.unpack("<I", self.mu.mem_read(a, 4))[0]

    def ri32(self, a):
        return struct.unpack("<i", self.mu.mem_read(a, 4))[0]

    def r32(self, a):
        return self.ru32(a)

    def wu32(self, a, v):
        self.mu.mem_write(a, struct.pack("<I", v & 0xFFFFFFFF))

    def wf(self, a, v):
        self.mu.mem_write(a, struct.pack("<f", v))

    def rf(self, a):
        return struct.unpack("<f", self.mu.mem_read(a, 4))[0]

    def reg(self, r):
        return self.mu.reg_read(r)

    def setreg(self, r, v):
        self.mu.reg_write(r, v & 0xFFFFFFFF)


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

    e = Emu(Machine(GAME_DLL))

    # ============================================================
    # A 组：0x6f3fd450 逐玩家服务掩码
    # ============================================================
    node = e.alloc(0x80)
    for mask, idx, expect in [
        (0x00000080, 0, 0),
        (0x00000080, 1, 1),
        (0x00000180, 1, 0),
        (0x80000000, 24, 0),
        (0x80000000, 0, 1),
        (0x00000000, 3, 1),
    ]:
        e.w(node, b"\0" * 0x80)
        e.wu32(node + 0x20, mask)
        got = e.call(0x6F3FD450, args=[idx], ecx=node) & 0xFFFFFFFF
        check(
            f"A-SVCMASK-{mask:08x}-{idx}",
            got == expect,
            f"mask={mask:#010x} idx={idx} -> {got} (expect {expect})",
        )

    # ============================================================
    # B 组：0x6f3fd930 商店能力初始化写域
    # ============================================================
    e.fh(0x6F3FD8D0, lambda w, ab: (1, 0))
    for i, (canary, seed) in enumerate(
        [(0x22222222, 0x12345678), (0x00000000, 0x00000000), (0xFFFFFFFF, 0xDEADBEEF)]
    ):
        abil = e.alloc(0x500)
        e.w(abil, b"\xcc" * 0x500)
        e.wu32(abil + 0x20, canary)
        e.wu32(0x6FA4A5D8, seed)
        e.call(0x6F3FD930, args=[0], ecx=abil)
        ok = (
            e.ru32(abil + 0x20) == (canary | 0x10000000)
            and e.ru32(abil + 0x468) == seed
            and e.ru32(abil + 0x46C) == 0
            and e.ru32(abil + 0x470) == 0
            and e.ru32(abil + 0x474) == 0
            and e.ru32(abil + 0x478) == 0
            and e.ru32(abil + 0x47C) == 0xCCCCCCCC
            and e.ru32(abil + 0x480) == 0xCCCCCCCC
        )
        check(
            f"B-INIT-{i}",
            ok,
            f"canary={canary:#x} seed={seed:#x} -> +0x20={e.ru32(abil + 0x20):#x} "
            f"+0x468={e.ru32(abil + 0x468):#x} +0x46c..478="
            f"{e.ru32(abil + 0x46C):#x},{e.ru32(abil + 0x470):#x},"
            f"{e.ru32(abil + 0x474):#x},{e.ru32(abil + 0x478):#x} "
            f"+0x47c={e.ru32(abil + 0x47C):#x} +0x480={e.ru32(abil + 0x480):#x}",
        )

    # ============================================================
    # C 组：0x6f327400 xpFactor(idx) / 0x6f327450 xpFactorCount
    # ============================================================
    fake_node = e.alloc(0x320)
    xp_arr = e.alloc(0x40)
    node_mode = {"ptr": fake_node}

    def h_node(w, ab):
        return (0, node_mode["ptr"])

    e.fh(0x6F327020, h_node)

    def set_xp(count, vals):
        e.w(fake_node, b"\0" * 0x320)
        e.wu32(fake_node + 0x2F8, count)
        e.wu32(fake_node + 0x2FC, xp_arr)
        for k, v in enumerate(vals):
            e.wf(xp_arr + 4 * k, v)

    set_xp(3, [1.5, 2.5, 3.5])
    out = e.alloc(8)
    for idx, expect in [(0, 1.5), (1, 2.5), (2, 3.5), (3, 3.5), (99, 3.5)]:
        e.wf(out, -1.0)
        e.call(0x6F327400, args=[idx], ecx=out, edx=0x41)
        got = e.rf(out)
        check(
            f"C-XPFACTOR-{idx}",
            abs(got - expect) < 1e-6,
            f"count=3 idx={idx} -> {got} (expect {expect}, clamp to count-1)",
        )

    set_xp(0, [])
    e.wf(out, -1.0)
    e.call(0x6F327400, args=[0], ecx=out, edx=0x41)
    check("C-XPFACTOR-EMPTY", e.rf(out) == 0.0, f"count=0 -> {e.rf(out)} (expect 0.0 default [0x6fbb81d4])")

    set_xp(5, [0.0] * 5)
    got_cnt = e.call(0x6F327450, ecx=0x41)
    check("C-XPFACTOR-CNT", got_cnt == 5, f"count=5 -> xpFactorCount={got_cnt}")
    node_mode["ptr"] = 0
    got_null = e.call(0x6F327450, ecx=0x41)
    check("C-XPFACTOR-NULL", got_null == 0, f"node=null -> xpFactorCount={got_null}")
    node_mode["ptr"] = fake_node

    # ============================================================
    # D 组：三列取值体（stride 0x68）
    # ============================================================
    cnode = e.alloc(0x80)
    lvlbox = e.alloc(0x60)
    lvls = e.alloc(0x68 * 3)
    e.w(cnode, b"\0" * 0x80)
    e.w(lvlbox, b"\0" * 0x60)
    e.w(lvls, b"\0" * (0x68 * 3))
    e.wu32(cnode + 0x54, lvlbox)
    e.wu32(lvlbox + 0x2C, 1)
    e.wu32(lvlbox + 0x50, 3)
    e.wu32(lvlbox + 0x54, lvls)
    for lvl in range(3):
        e.wu32(lvls + lvl * 0x68 + 0x20, 3 * (lvl + 1))
        e.wu32(lvls + lvl * 0x68 + 0x24, 6 * (lvl + 1))
        e.wu32(lvls + lvl * 0x68 + 0x28, 9 * (lvl + 1))
    slot = e.alloc(8)
    for tag, fn, off, base in [
        ("D-COLA", 0x6F3F7410, 0x20, 3),
        ("D-COLB", 0x6F3F7470, 0x24, 6),
        ("D-COLC", 0x6F3F74D0, 0x28, 9),
    ]:
        for lvl in (0, 2):
            e.wu32(slot, 0xAAAAAAAA)
            e.call(fn, args=[slot, lvl], ecx=cnode)
            got = e.ru32(slot)
            check(
                f"{tag}-{lvl}",
                got == base * (lvl + 1),
                f"{fn:#x} lvl={lvl} -> {got} (expect {base * (lvl + 1)} = {base}*{lvl + 1})",
            )
        e.wu32(slot, 0xAAAAAAAA)
        e.call(fn, args=[slot, 3], ecx=cnode)
        check(
            f"{tag}-OOR",
            e.ru32(slot) == 0,
            f"{fn:#x} lvl=3 (== count) -> {e.ru32(slot):#x} (expect 0 default)",
        )

    # ============================================================
    # E 组：0x6f5e35e0 商店购买距离门
    # ============================================================
    gate_state = {
        "player": 0,
        "key": None,
        "range": 0.0,
        "searcher_ret": 0,
        "filter": 1,
        "orders": [],
        "searches": 0,
    }
    e.site(0x6F5E35F0, 0x6F5E35F6, lambda m: m.mu.reg_write(xr.UC_X86_REG_EAX, gate_state["player"]))
    e.site(
        0x6F5E3674,
        0x6F5E367A,
        lambda m: (
            m.mu.mem_write(m.r32(m.mu.reg_read(xr.UC_X86_REG_ESP)), struct.pack("<2f", 100.0, 200.0)),
            m.mu.reg_write(xr.UC_X86_REG_EAX, m.r32(m.mu.reg_read(xr.UC_X86_REG_ESP))),
        ),
    )

    def h_reader(w, ab):
        # cdecl: last push sits at the lowest address => arg1 == key at ab+0
        gate_state["key"] = w.r32(ab)
        w.wf(w.reg(xr.UC_X86_REG_ECX), gate_state["range"])  # out buffer at ecx
        return (2, 0)

    def h_search1(m):
        gate_state["searches"] += 1
        r = gate_state["searcher_ret"]
        m.mu.reg_write(xr.UC_X86_REG_EBX, r)
        m.mu.reg_write(xr.UC_X86_REG_EIP, 0x6F5E36A3)

    def h_search2(m):
        gate_state["searches"] += 1
        r = gate_state["searcher_ret"]
        m.mu.reg_write(xr.UC_X86_REG_ESI, r)
        m.mu.reg_write(xr.UC_X86_REG_EIP, 0x6F5E36E7)

    e.fh(0x6F02A4B0, h_reader)
    e.fh(0x6F03B720, lambda w, ab: (1, w.reg(xr.UC_X86_REG_ECX)))
    e.site(0x6F5E3688, 0x6F5E36A3, h_search1)
    e.site(0x6F5E36C6, 0x6F5E36E7, h_search2)
    e.fh(0x6F3FFAB0, lambda w, ab: (2, gate_state["filter"]))
    e.fh(0x6F685690, lambda w, ab: (5, 0))
    e.fh(0x6F673AE0, lambda w, ab: (gate_state["orders"].append(w.r32(ab)) or (1, 0)))
    e.site(0x6F5E371F, 0x6F5E3725, lambda m: None)

    target = e.alloc(0x200)
    e.w(target, b"\0" * 0x200)
    e.wu32(target, 0x00100000)  # vt slot only needs to be readable; the call is site-hooked
    found = e.alloc(0x200)
    e.w(found, b"\0" * 0x200)
    e.wu32(found, 0x00100000)

    def run_gate(sel, player, rng, searcher_ret, filt, searcher):
        gate_state.update(
            player=player,
            key=None,
            range=rng,
            searcher_ret=searcher_ret,
            filter=filt,
            orders=[],
            searches=0,
        )
        e.call(0x6F5E35E0, args=[searcher, 0], ecx=sel, edx=target)
        return dict(gate_state)

    st = run_gate(1, 3, 600.0, found, 1, 0)
    check(
        "E-GATE-SLOT3",
        st["key"] is None and st["searches"] == 0 and not st["orders"],
        f"owner slot=3 (<12) -> key={st['key']} searches={st['searches']} orders={st['orders']} (bail)",
    )

    st = run_gate(0, 12, 0.0, found, 1, 0)
    check(
        "E-GATE-RANGE0",
        st["key"] == 0x6FA35344 and st["searches"] == 0 and not st["orders"],
        f"selector=0 range=0.0 -> key={st['key']:#x} searches={st['searches']} (range<=0 bail)",
    )

    st = run_gate(1, 12, 600.0, found, 1, 0)
    check(
        "E-GATE-UNITKEY",
        st["key"] == 0x6FA35358,
        f"selector=1 -> UnitSaleAggroRange key={st['key']:#x}",
    )

    st = run_gate(2, 12, 600.0, found, 1, 0)
    check(
        "E-GATE-ABILKEY",
        st["key"] == 0x6FA3536C,
        f"selector=2 -> AbilSaleAggroRange key={st['key']:#x}",
    )

    st = run_gate(3, 12, 600.0, found, 1, 0)
    check(
        "E-GATE-SEL3",
        st["key"] is None and not st["orders"],
        f"selector=3 -> key={st['key']} orders={st['orders']} (unknown selector bail)",
    )

    st = run_gate(1, 12, 600.0, 0, 1, 0)
    check(
        "E-GATE-NOSEARCH",
        st["searches"] == 1 and not st["orders"],
        f"searcher==0 & FindClosestInRange=null -> searches={st['searches']} orders={st['orders']}",
    )

    st = run_gate(1, 12, 600.0, found, 1, 0)
    check(
        "E-GATE-ORDER",
        st["searches"] == 2 and st["orders"] == [0xD000F],
        f"range>0 target found filter=1 -> searches={st['searches']} orders={st['orders']} (expect [0xd000f])",
    )

    st = run_gate(1, 12, 600.0, found, 0, 0)
    check(
        "E-GATE-FILTER0",
        not st["orders"],
        f"filter=0 -> orders={st['orders']} (no order issued)",
    )

    # ============================================================
    # F 组：0x6f3d80b0 目标顾客选择
    # ============================================================
    f_state = {"player": 0, "buyer": 0, "mask": 0, "err": 0, "commits": [], "errq": []}
    e.site(0x6F3D80BF, 0x6F3D80C5, lambda m: m.mu.reg_write(xr.UC_X86_REG_EAX, f_state["player"]))
    e.fh(0x6F3F9370, lambda w, ab: (4, f_state["buyer"]))
    e.fh(0x6F3FD450, lambda w, ab: (1, f_state["mask"]))
    e.fh(0x6F3DCEE0, lambda w, ab: (f_state["errq"].append(w.ru32(ab)) or (1, f_state["err"])))
    e.fh(0x6F3DA8D0, lambda w, ab: (2, f_state["commits"].append((w.ru32(ab), w.ru32(ab + 4))) or 0))

    shop = e.alloc(0x40)
    buyer = e.alloc(0x80)
    unit = e.alloc(0x200)

    def run_pick(player, buyer_ptr, mask, errcode, rawbyte, flag30):
        f_state.update(player=player, buyer=buyer_ptr, mask=mask, err=errcode, commits=[], errq=[])
        if buyer_ptr:
            e.w(buyer_ptr, b"\0" * 0x80)
            e.mu.mem_write(buyer_ptr + 0x33, struct.pack("<B", rawbyte))
            e.wu32(buyer_ptr + 0x5C, flag30)
        e.call(0x6F3D80B0, args=[unit], ecx=shop)
        return dict(f_state)

    st = run_pick(1, 0, 0, 0, 0x48, 0)
    check(
        "F-PICK-NOBUYER",
        st["errq"] == [unit] and st["commits"] == [(unit, 1)],
        f"buyer=null -> 0x6f3dcee0({st['errq']}) then commit={st['commits']}",
    )

    st = run_pick(1, buyer, 0, 0, 0x48, 0x40000000)
    check(
        "F-PICK-NOMASK",
        st["errq"] == [] and st["commits"] == [],
        f"service mask=0 -> no fallback (errq={st['errq']} commits={st['commits']})",
    )

    st = run_pick(1, buyer, 1, 0, 0x37, 0x40000000)
    check(
        "F-PICK-NONSHOP",
        st["errq"] == [unit] and st["commits"] == [(unit, 1)],
        f"mask=1 buyer rawbyte='7' (out of 'A'..'Z') -> fallback chain {st['commits']}",
    )

    st = run_pick(1, buyer, 1, 0, 0x41, 0)
    check(
        "F-PICK-VALID",
        st["errq"] == [] and st["commits"] == [],
        f"mask=1 rawbyte='A' flag30=0 -> no fallback (errq={st['errq']})",
    )

    st = run_pick(1, buyer, 1, 0x52, 0x41, 0x40000000)
    check(
        "F-PICK-ERRCODE",
        st["errq"] == [unit] and st["commits"] == [],
        f"0x6f3dcee0 returns 0x52 -> abort without commit (errq={st['errq']} commits={st['commits']})",
    )

    header = [
        f"E-0308 + E-0309 Tail Emu Probe Summary: {passed}/{total} PASS",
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
