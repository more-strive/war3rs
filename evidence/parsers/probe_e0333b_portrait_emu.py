#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333b_portrait_emu.py — E-0333 增补（HUD-EV2 Q-B）肖像模型装载链与句柄解析体 真字节执行对拍探针 v1（2026-12-05 HUD-EV2）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、零 War3.exe、零 crates\\。
被测体（全部真字节）：
  FUN_6f3b2ce0（肖像模型装载体 39 条：FUN_6f1850d0(1)→FUN_6f35a2f0(esi,−1,FUN_6f765130)→6f6a7730→6f6a7760→6f6a7700→
  FUN_6f33def0(esi,链值,edx=路径)→FUN_6f339390(esi,edx=−1,路径,arg)→FUN_6f0a3a10(肖像,esi,0,FUN_6f765130)→FUN_6f04f1a0(esi)；路径 0 ⇒ 全静）、
  FUN_6f037350（句柄解析体 47 条：[0x6fbe40a8] 池＝{+0xc 低表,+0x1c 低界,+0x2c 负表,+0x3c 负界}；
  低路 ecx≥0：越界或槽≠−2 ⇒ 0，否则条目=[低表+ecx×8+4]；负路 ecx<0：idx=ecx&0x7fffffff 越界或槽==−2 ⇒ 0，
  条目=[负表+idx×8+4]；命中＝条目非 0 且 [条目+0x18]==edx（类型标签）⇒ 回条目，否则 0）。
替身面：FUN_6f1850d0／FUN_6f35a2f0／FUN_6f6a7730／FUN_6f6a7760／FUN_6f6a7700／FUN_6f33def0／FUN_6f339390／
  FUN_6f0a3a10／FUN_6f04f1a0（全部记录调用形，链值贯通）。
用法：python -I probe_e0333b_portrait_emu.py [--write | --check]
"""
import hashlib
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333b-portrait-emu.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32 as uc  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

SHA_GAME = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

F_LOAD = 0x6F3B2CE0
F_RESOLVE = 0x6F037350
F_MGR = 0x6F1850D0
F_SPN = 0x6F35A2F0
F_C1, F_C2, F_C3 = 0x6F6A7730, 0x6F6A7760, 0x6F6A7700
F_LOADCHAIN = 0x6F33DEF0
F_TEAMCOLOR = 0x6F339390
F_STORE = 0x6F0A3A10
F_RELEASE = 0x6F04F1A0
P_POOL = 0x6FBE40A8
TAG = 0x2B61676C  # 'lga+'

OUT, COUNT = [], [0, 0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


def sha(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def cstr(mach, va):
    out = b""
    while True:
        c = mach.r(va + len(out), 1)
        if c == b"\0":
            return out
        out += c


class Rig:
    def __init__(self, dll):
        self.m = uc.Machine(dll)
        m = self.m
        self.log = []
        self.mgr = 0x51510000
        self.chain_val = 0x5A5A0000
        m.mu.mem_map(0, 0x1000)
        m.w32(0, 0xFFFFFFFF)
        hooks = {
            F_MGR: self._mgr, F_SPN: self._pass1, F_C1: self._pass1, F_C2: self._pass1, F_C3: self._pass1,
            F_LOADCHAIN: self._loadchain, F_TEAMCOLOR: self._teamcolor, F_STORE: self._store, F_RELEASE: self._release}
        for addr, fn in hooks.items():
            m.add_func_hook(addr, fn)

    def reset(self):
        self.log = []

    def _mgr(self, mm, ab):
        self.log.append(("mgr", mm.r32(ab)))
        return 1, self.mgr

    def _pass1(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        eip = mm.r32(mm.mu.reg_read(xr.UC_X86_REG_ESP) - 4)
        nargs = 3 if eip == 0x6F3B2D0A else 1
        self.log.append(("chain", eip, ecx, edx))
        return nargs, self.chain_val

    def _loadchain(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        self.log.append(("load", ecx, edx, cstr(mm, mm.r32(ab + 4)) if 0x10000000 <= mm.r32(ab + 4) < 0x10100000 else mm.r32(ab)))
        return 1, 1

    def _teamcolor(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        a0 = mm.r32(ab)
        a1 = mm.r32(ab + 4)
        self.log.append(("team", ecx, edx, cstr(mm, a0) if 0x10000000 <= a0 < 0x10100000 else a0, a1))
        return 1, 1

    def _store(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        self.log.append(("store", ecx, mm.r32(ab, 2), mm.r32(ab + 8)))
        return 3, 1

    def _release(self, mm, ab):
        self.log.append(("release", mm.mu.reg_read(xr.UC_X86_REG_ECX)))
        return 0, 0


def main():
    check(sha(GAME) == SHA_GAME, "Game.dll sha256 = 基线")
    rig = Rig(GAME)
    m = rig.m
    say("E-0333 增补（HUD-EV2 Q-B）肖像模型装载链与句柄解析体 真字节执行对拍探针 v1")
    say("[PASS] Game.dll sha256 = 基线（替身清单见头注）")
    say("")

    # ── §1 FUN_6f3b2ce0 装载链 ──
    say("§1 FUN_6f3b2ce0（肖像装载；路径 0 ⇒ 全静；链序 mgr→SPN→c1→c2→c3→load→team(−1)→store→release）")
    portrait = m.alloc(0x40)
    path = m.alloc(0x20)
    m.w(path, b"Units\\Human\\Peasant\\Peasant.mdl\0")
    rig.reset()
    eax, _ = m.call(F_LOAD, (0, 0), ecx=portrait)
    check(rig.log == [], "路径 0 ⇒ 全静（实测 %r）" % (rig.log,))
    rig.reset()
    eax, _ = m.call(F_LOAD, (path, 0), ecx=portrait)
    kinds = [t[0] for t in rig.log]
    check(kinds == ["mgr", "chain", "chain", "chain", "chain", "load", "team", "store", "release"],
          "链序＝mgr→SPN→c1→c2→c3→load→team→store→release（实测 %r）" % (kinds,))
    load = rig.log[5]
    check(load[1] == rig.mgr and load[2] == path and load[3] == rig.chain_val,
          "load 调用＝FUN_6f33def0(ecx=mgr, edx=路径, 栈=链值)（实测 %r）" % (load,))
    team = rig.log[6]
    check(team[1] == rig.mgr and team[2] == 0xFFFFFFFF and team[3] == 0,
          "team 调用＝FUN_6f339390(ecx=mgr, edx=−1, 栈=[ebp+0xc]=0)（实测 %r）" % (team,))
    store = rig.log[7]
    check(store[1] == portrait and store[2][0] == rig.mgr and store[2][1] == 0,
          "store 调用＝(肖像, mgr, 0, FUN_6f765130)（实测 %r）" % (store,))
    check(rig.log[8] == ("release", rig.mgr), "release(mgr)")
    say("")

    # ── §2 FUN_6f037350 句柄解析 ──
    say("§2 FUN_6f037350（[0x6fbe40a8] 池：{+0xc 低表,+0x1c 低界,+0x2c 负表,+0x3c 负界}；槽标记 −2；条目 [t+i×8+4]；[条目+0x18]==edx）")
    pool = m.alloc(0x40)
    m.w32(P_POOL, pool)
    lowt = m.alloc(0x40)
    hight = m.alloc(0x40)
    m.w32(pool + 0xC, lowt)
    m.w32(pool + 0x1C, 2)      # 低界 2
    m.w32(pool + 0x2C, hight)
    m.w32(pool + 0x3C, 2)      # 负界 2
    ent_ok = m.alloc(0x20)
    m.w32(ent_ok + 0x18, TAG)
    ent_bad = m.alloc(0x20)
    m.w32(ent_bad + 0x18, 0x11223344)
    # 低表：槽 0 = −2（有效）＋条目 ok；槽 1 = 0（无效）
    m.w32(lowt + 0, 0xFFFFFFFE)
    m.w32(lowt + 4, ent_ok)
    m.w32(lowt + 8, 0)
    m.w32(lowt + 12, 0)
    # 负表：idx 0 = −2 ＋条目 ok；idx 1 = −2 ＋条目 bad（标签不符）
    m.w32(hight + 0, 0xFFFFFFFE)
    m.w32(hight + 4, ent_ok)
    m.w32(hight + 8, 0xFFFFFFFE)
    m.w32(hight + 12, ent_bad)
    cases = [
        (0, TAG, ent_ok, "低 0/标签合 ⇒ 条目"),
        (0, 0x11223344, 0, "低 0/标签不符 ⇒ 0"),
        (1, TAG, 0, "低 1 槽≠−2 ⇒ 0"),
        (2, TAG, 0, "低越界（≥低界 2）⇒ 0"),
        (0x80000000, TAG, ent_ok, "负 idx0/标签合 ⇒ 条目"),
        (0x80000001, TAG, 0, "负 idx1 标签不符 ⇒ 0"),
        (0x80000002, TAG, 0, "负越界（idx≥负界 2）⇒ 0"),
    ]
    for h, tag, want, name in cases:
        eax, _ = m.call(F_RESOLVE, (), ecx=h, edx=tag)
        check(eax == want, "%s（ecx=0x%08x, edx=0x%08x → 0x%08x）" % (name, h, tag, eax))
    say("")
    say("")
    say("合计：PASS %d／FAIL %d" % (COUNT[0], COUNT[1]))
    if COUNT[1]:
        print("\n".join(OUT))
        raise SystemExit("FAIL %d" % COUNT[1])
    print("\n".join(OUT))
    if "--write" in sys.argv:
        tmp = SUMMARY + ".tmp"
        with open(tmp, "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(OUT) + "\n")
        os.replace(tmp, SUMMARY)
        print("written:", SUMMARY)
    elif "--check" in sys.argv:
        want = open(SUMMARY, "rb").read()
        got = ("\n".join(OUT) + "\n").encode("utf-8")
        print("check:", "OK" if want == got else "MISMATCH")
        if want != got:
            raise SystemExit(1)


if __name__ == "__main__":
    main()
