# -*- coding: utf-8 -*-
"""E-0327 真字节执行探针（uc_emu32）：
  A 组｜玩家族 Q2（Handicap/XP 钳位与早退门、StartLocationX/Y 折叠、TaxRate 无符号钳位与 0x100 锁门、
         Score 25 臂、IsPlayerAlly/Enemy、IsPlayerRacePrefSet 0x40 掩码、ForceEnumPlayersCounted 12 槽/计数门、
         IsMaskedToPlayer/IsLocationMaskedToPlayer）
  B 组｜触发器/条件/事件族 Q3（Enable/Disable/Reset/Counts/WaitOnSleeps、GetEventDamage/Source 无门控、
         GetEventDetectingPlayer 双支恒返 0 原版 bug、GetEventGameState/PlayerState/UnitState/TargetUnit/
         TriggeringRegion/ChatString* 事件码门控、TriggerSleepAction/SyncStart TLS 线程帧写）
  C 组｜组/点/矩形/区域族 Q4（FirstOfGroup、MoveLocation、GetLocationZ 地形/可行走 max、GetRectCenterX/Y、
         SetRect/SetRectFromLoc 钳制+折叠、MoveRectTo/Loc 不钳制、DefineStartLocationLoc、
         RegionAdd/ClearCell/IsPointInRegion 格量化、RegionAdd/ClearRect max+1 闭区间、SetBlightRect 128 格对齐）
  D 组｜计时器/时间族 Q5（TimerGetTimeout/Remaining/Elapsed、ResumeTimer/PauseTimer、SetUnitBlendTime 钳位+门、
         SetUnitTimeScale 同步门、SetUnitFacingTimed 0.1f 门与 0.03 步长角速率、UnitApplyTimedLife 8 族 4CC+
         人口退还、CBuffTimedLife apply/pause/unpause/expire 致死 vt+0x124）

用法：
  python -I evidence/parsers/probe_e0327_player_trig_geom_timer_emu.py          # 运行并打印全部断言
  python -I evidence/parsers/probe_e0327_player_trig_geom_timer_emu.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0327_player_trig_geom_timer_emu.py --check  # 校验盘面摘要字节一致
"""
import hashlib
import math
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
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256  # noqa: E402

SUMMARY_REL = os.path.join("evidence", "summaries", "e0327-player-trig-geom-timer-emu.txt")
GAME_PATH = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")


def f32(x):
    return struct.unpack("<f", struct.pack("<f", float(x)))[0]


def u32f(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def f32u(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def make_machine():
    m = uc.Machine(GAME_PATH)
    names = {slot: (d, n) for d, n, slot, _ in m.imports}

    def tslot(va):
        assert m.r(va, 2) == b"\xff\x25", hex(va)
        return m.r32(va + 2)

    m.install_engine_alloc(names[tslot(0x6F120628)], names[tslot(0x6F1205CE)])

    def _memset(mm, ab):
        dst, val, n = mm.r32(ab), mm.r32(ab + 4) & 0xFF, mm.r32(ab + 8)
        if n:
            mm.mu.mem_write(dst, bytes([val]) * n)
        return 0, dst

    m.set_import(("MSVCR120.dll", "memset"), _memset)
    m.set_import(("MSVCR120.dll", "isdigit"), lambda mm, ab: (0, 1 if 0x30 <= (mm.r32(ab) & 0xFF) <= 0x39 else 0))
    m.set_import(("MSVCR120.dll", "isspace"), lambda mm, ab: (0, 1 if (mm.r32(ab) & 0xFF) in (0x20, 0x09, 0x0A, 0x0B, 0x0C, 0x0D) else 0))
    m.mu.mem_map(0, 0x1000)
    m.w32(0, 0xFFFFFFFF)

    # 初始化 CRT 软浮点 BSS 常量（与静态探针 CRT.* 钉值一致）
    m.wf(0x6FBB81D0, -1.0)
    m.wf(0x6FBB81D4, 0.0)
    m.wf(0x6FBB81D8, 1.0)
    m.wf(0x6FBB81DC, 2.0)
    m.wf(0x6FBB8238, 32.0)
    m.wf(0x6FBB8248, 100.0)
    m.wf(0x6FBEDE70, 128.0)
    m.wf(0x6FBEDE74, 64.0)

    # 包装 call 返回 eax
    orig_call = m.call
    m.call = lambda entry, args=(), ecx=None, edx=None, max_insns=2000000: orig_call(
        entry, args=args, ecx=ecx, edx=edx, max_insns=max_insns
    )[0]
    return m


def make_cfloat_box(m, val):
    p = m.alloc(8)
    m.wf(p, val)
    return p


def call_x87_f32(m, target, args=(), ecx=0, edx=0, stdcall=True):
    out_va = m.alloc(8)
    stub = m.alloc(0x40)
    code = bytearray()
    code += b"\xb9" + struct.pack("<I", ecx & 0xFFFFFFFF)
    code += b"\xba" + struct.pack("<I", edx & 0xFFFFFFFF)
    for a in reversed(args):
        code += b"\x68" + struct.pack("<I", a & 0xFFFFFFFF)
    rel = (target - (stub + len(code) + 5)) & 0xFFFFFFFF
    code += b"\xe8" + struct.pack("<I", rel)
    if (not stdcall) and args:
        code += b"\x83\xc4" + bytes([4 * len(args)])
    code += b"\xd9\x1d" + struct.pack("<I", out_va)
    code += b"\xc3"
    m.w(stub, bytes(code))
    m.call(stub)
    return m.rf(out_va)


# ==================== [A] Q2 玩家族（26 组） ====================
def run_player_suite(chk, emit):
    emit("\n[A] Q2 玩家族真字节向量（uc_emu32）")
    m = make_machine()

    # 合成全局 GameState、MapInfo、CFogOfWarMap、Player[0..15]
    gs = m.alloc(0x600)
    map_info = m.alloc(0x100)
    fog = m.alloc(0x100)
    ctx = m.alloc(0x300)
    m.w32(0x6FBE4238, gs)
    m.w32(gs + 0x30, map_info)
    m.w32(gs + 0x34, fog)
    m.w32(gs + 0x44, 12)  # GetPlayers()

    # 地图域对象（供 0x6f02f150 钳制）
    map_dom = m.alloc(0x100)
    m.w32(0x6FBB82BC, map_dom)
    m.wf(map_dom + 0x6C, -1024.0, -1024.0, 1024.0, 1024.0)

    # 合成 CFloatStat 虚表：slot0(this=ecx, fptr, flag) -> [ecx+4] = *fptr; ret 8
    fstat_vt = m.alloc(0x20)
    fstat_set = m.alloc(0x10)
    m.w32(fstat_vt, fstat_set)
    m.add_func_hook(fstat_set, lambda mm, ab: (
        mm.w32(mm.mu.reg_read(UC_X86_REG_ECX) + 4, mm.r32(mm.r32(ab))) or (2, 0)
    ))

    # 合成 16 个 CPlayer 对象，并设句柄映射 h=0x10000+slot -> players[slot]
    players = []
    handle_to_player = {}
    alliance_roots = []
    # 代理表：idx -> obj（供真实 0x6f039860/0x6f039900 走 0x6f037350）
    proxy_table = {}
    next_proxy_id = [1]

    def alloc_int_stat(host_addr, init_val=0):
        pid = next_proxy_id[0]
        next_proxy_id[0] += 1
        obj = m.alloc(0x90)
        m.w32(obj + 0x78, init_val)
        proxy_table[pid] = obj
        m.w32(host_addr + 8, pid)
        m.w32(host_addr + 0xC, 0x1111)
        return obj

    for i in range(16):
        p = m.alloc(0x400)
        m.w(p + 0x30, bytes([i]))
        m.w32(p + 0x264, i)          # color
        m.w32(p + 0x268, 0)          # controller
        m.w32(p + 0x270, 1 if i < 4 else 0)  # slot state (0..3 PLAYING)
        m.w32(p + 0x274, i % 4)      # startLocation index
        m.w32(p + 0x278, i // 2)     # team
        m.w32(p + 0x25C, 0x01 | 0x40)  # RACE_PREF_HUMAN | USER_SELECTABLE(0x40)
        m.w32(p + 0x298, fstat_vt)
        m.wf(p + 0x29C, 1.0)         # handicap
        m.w32(p + 0x2A0, fstat_vt)
        m.wf(p + 0x2A4, 1.0)         # handicapXP
        m.w32(p + 0x31C, 1)          # onScoreScreen
        # score direct fields +0x248..+0x258
        m.w32(p + 0x248, 80, 52, 7, 13, 4)
        # score int stats: +0x130..+0x1c0 (gold/lumber mined/upkeep/tax/given/recv)
        alloc_int_stat(p + 0x130, 12345)   # gold_mined_upkeep*10 -> 1234
        alloc_int_stat(p + 0x150, 2345)    # gold_lost_upkeep*10 -> 234
        alloc_int_stat(p + 0x170, 509)     # gold_lost_tax*10 -> 50
        alloc_int_stat(p + 0x1B0, 300)     # gold_given
        alloc_int_stat(p + 0x190, 150)     # gold_received
        alloc_int_stat(p + 0x140, 8889)    # lumber_total*10 -> 888
        alloc_int_stat(p + 0x160, 1119)    # lumber_lost_upkeep*10 -> 111
        alloc_int_stat(p + 0x180, 99)      # lumber_lost_tax*10 -> 9
        alloc_int_stat(p + 0x1C0, 75)      # lumber_given
        alloc_int_stat(p + 0x1A0, 40)      # lumber_received
        # alliance root +0x38 -> passive mask at +0x38
        aroot = m.alloc(0x100)
        alloc_int_stat(aroot + 0x38, 0b0000_0011 if i == 0 else (1 << i))
        m.w32(p + 0x38, aroot)
        # start loc stat +0xd0
        alloc_int_stat(p + 0xD0, 0)
        players.append(p)
        alliance_roots.append(aroot)
        handle_to_player[0x10000 + i] = p

    # 写 4 组 startLocation 坐标到 gs + idx*0x2c + 0xac/0xb0
    sl_coords = [(100.5, -200.25), (-512.0, 768.0), (0.0, 1024.0), (333.0, -444.0)]
    for idx, (sx, sy) in enumerate(sl_coords):
        m.wf(gs + idx * 0x2C + 0xAC, sx, sy)

    # 钩子：代理查表 0x6f037350、旧值释放空桩 0x6f10d5d0、玩家句柄解析 0x6f1d03d0、gs->player 0x6f1c3330、ctx 0x6f1c3200
    m.add_func_hook(0x6F037350, lambda mm, ab: (0, proxy_table.get(mm.mu.reg_read(UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6F10D5D0, lambda mm, ab: (2, 0))
    m.add_func_hook(0x6F1D03D0, lambda mm, ab: (0, handle_to_player.get(mm.mu.reg_read(UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6F1C3330, lambda mm, ab: (1, players[mm.r32(ab)] if 0 <= mm.r32(ab) < 16 else 0))
    m.add_func_hook(0x6F1C3200, lambda mm, ab: (0, ctx))

    # Handicap 单位回调计数钩子（替换 0x6f661060 遍历器）
    hc_cb_calls = []
    def _hook_enum_units_cb(mm, ab):
        cb_va = mm.r32(ab)
        val_ptr = mm.r32(ab + 4)
        slot = mm.r32(ab + 12)
        hc_cb_calls.append((cb_va, mm.rf(val_ptr), slot))
        return 0, 0
    m.add_func_hook(0x6F661060, _hook_enum_units_cb)

    # A1: GetPlayerHandicap / GetPlayerHandicapXP null -> 1.0f，正常读 +0x29c/+0x2a4
    chk("A1.1 GetPlayerHandicap(null)==1.0f", m.call(0x6F1E3CE0, [0]) == u32f(1.0))
    chk("A1.2 GetPlayerHandicapXP(null)==1.0f", m.call(0x6F1E3D00, [0]) == u32f(1.0))
    # A2: SetPlayerHandicap 早退门 |cur-new|<0.001f 与钳位 [0.01f, 100.0f]
    hc_cb_calls.clear()
    m.call(0x6F1F6120, [0x10000, make_cfloat_box(m, 1.0005)])
    chk("A2.1 SetPlayerHandicap(|diff|<0.001) early-out", len(hc_cb_calls) == 0 and m.rf(players[0] + 0x29C) == 1.0)
    m.call(0x6F1F6120, [0x10000, make_cfloat_box(m, -5.0)])
    chk("A2.2 SetPlayerHandicap(-5.0) clamp->0.01f + cb", len(hc_cb_calls) == 1 and m.r32(players[0] + 0x29C) == 0x3C23D70A)
    m.call(0x6F1F6120, [0x10000, make_cfloat_box(m, 250.0)])
    chk("A2.3 SetPlayerHandicap(250.0) clamp->100.0f", m.rf(players[0] + 0x29C) == 100.0)
    m.call(0x6F1F6120, [0x10000, make_cfloat_box(m, 0.75)])
    chk("A2.4 SetPlayerHandicap(0.75)->Get==0.75", f32u(m.call(0x6F1E3CE0, [0x10000])) == 0.75)
    # A3: SetPlayerHandicapXP 钳位 [0.01f, 100.0f]（无早退门）
    m.call(0x6F1F61E0, [0x10000, make_cfloat_box(m, 0.0)])
    chk("A3.1 SetPlayerHandicapXP(0.0)->0.01f", m.r32(players[0] + 0x2A4) == 0x3C23D70A)
    m.call(0x6F1F61E0, [0x10000, make_cfloat_box(m, 999.0)])
    chk("A3.2 SetPlayerHandicapXP(999.0)->100.0f", m.rf(players[0] + 0x2A4) == 100.0)
    m.call(0x6F1F61E0, [0x10000, make_cfloat_box(m, 1.5)])
    chk("A3.3 SetPlayerHandicapXP(1.5)->Get==1.5", f32u(m.call(0x6F1E3D00, [0x10000])) == 1.5)

    # A4: GetPlayerStartLocationX/Y（含 (idx+4)*0x2c 折叠）与 ForcePlayerStartLocation
    chk("A4.1 GetPlayerStartLocationX(p1)==-512.0", f32u(m.call(0x6F1E4020, [0x10001])) == -512.0)
    chk("A4.2 GetPlayerStartLocationY(p1)==768.0 ((1+4)*0x2c)", f32u(m.call(0x6F1E4050, [0x10001])) == 768.0)
    chk("A4.3 GetPlayerStartLocationY(null)==0", m.call(0x6F1E4050, [0]) == 0)
    m.call(0x6F1E0DF0, [0x10001, 3])
    chk("A4.4 ForcePlayerStartLocation(p1,3) writes 274/c4/d4",
        m.r32(players[1] + 0x274) == 3 and m.r32(gs + 3 * 0x2C + 0xC4) == 1 and m.r32(gs + 3 * 0x2C + 0xD4) == 1
        and f32u(m.call(0x6F1E4050, [0x10001])) == -444.0)

    # A5: GetPlayerColor / GetPlayerTeam / GetPlayers / SetPlayerOnScoreScreen / IsPlayerRacePrefSet
    chk("A5.1 GetPlayerColor(p5)==5 & null==0", m.call(0x6F1E3CA0, [0x10005]) == 5 and m.call(0x6F1E3CA0, [0]) == 0)
    chk("A5.2 GetPlayerTeam(p5)==2 & null==0", m.call(0x6F1E4160, [0x10005]) == 2 and m.call(0x6F1E4160, [0]) == 0)
    chk("A5.3 GetPlayers()==12", m.call(0x6F1E4350, []) == 12)
    m.call(0x6F1F6280, [0x10000, 0])
    chk("A5.4 SetPlayerOnScoreScreen(p0,0)->+0x31c==0", m.r32(players[0] + 0x31C) == 0)
    chk("A5.5 IsPlayerRacePrefSet(p0, 0x40 USER_SELECTABLE)==0 (masked)", m.call(0x6F1E8190, [0x10000, 0x40]) == 0)
    chk("A5.6 IsPlayerRacePrefSet(p0, 0x01 HUMAN)==1", m.call(0x6F1E8190, [0x10000, 0x01]) == 1)

    # A6: IsPlayerAlly / IsPlayerEnemy
    chk("A6.1 IsPlayerAlly(p0,p1)==1 & (p0,p2)==0", m.call(0x6F1E8040, [0x10000, 0x10001]) == 1 and m.call(0x6F1E8040, [0x10000, 0x10002]) == 0)
    chk("A6.2 IsPlayerEnemy(p0,p1)==0 & (p0,p2)==1", m.call(0x6F1E8090, [0x10000, 0x10001]) == 0 and m.call(0x6F1E8090, [0x10000, 0x10002]) == 1)
    chk("A6.3 IsPlayerEnemy(null,p1)==0 (null safe)", m.call(0x6F1E8090, [0, 0x10001]) == 0)

    # A7: Get/SetPlayerTaxRate（无符号钳位 100 + 负值变 100 + MAP_LOCK_RESOURCE_TRADING 0x100 锁门）
    m.w32(map_info + 0x38, 0)
    m.call(0x6F1F6380, [0x10000, 0x10001, 1, 35])        # GOLD=1 -> 35
    m.call(0x6F1F6380, [0x10000, 0x10001, 2, 0xFFFFFFFF])  # LUMBER=2, rate=-1 -> unsigned clamp 100!
    m.call(0x6F1F6380, [0x10000, 0x10001, 3, 50])        # invalid state -> ignored
    chk("A7.1 Set/GetPlayerTaxRate(gold=35, lumber=-1->100, other->0)",
        m.call(0x6F1E4110, [0x10000, 0x10001, 1]) == 35
        and m.call(0x6F1E4110, [0x10000, 0x10001, 2]) == 100
        and m.call(0x6F1E4110, [0x10000, 0x10001, 3]) == 0)
    m.w32(map_info + 0x38, 0x100)  # MAP_LOCK_RESOURCE_TRADING
    m.call(0x6F1F6380, [0x10000, 0x10001, 1, 80])
    chk("A7.2 SetPlayerTaxRate blocked by MAP_LOCK_RESOURCE_TRADING(0x100)",
        m.call(0x6F1E4110, [0x10000, 0x10001, 1]) == 35)

    # A8: GetPlayerScore（直读 5..9、/10 项 11..13/16..18、合成 10/23、stat 14/15/19/20、越界 25）
    chk("A8.1 GetPlayerScore direct 5..9",
        [m.call(0x6F1E3D90, [0x10000, k]) for k in range(5, 10)] == [80, 52, 7, 13, 4])
    chk("A8.2 GetPlayerScore div10 & composite 10..20 & 23 & oob=25",
        m.call(0x6F1E3D90, [0x10000, 11]) == 1234
        and m.call(0x6F1E3D90, [0x10000, 12]) == 234
        and m.call(0x6F1E3D90, [0x10000, 10]) == 1234 + 234
        and m.call(0x6F1E3D90, [0x10000, 13]) == 50
        and m.call(0x6F1E3D90, [0x10000, 14]) == 300
        and m.call(0x6F1E3D90, [0x10000, 15]) == 150
        and m.call(0x6F1E3D90, [0x10000, 16]) == 888
        and m.call(0x6F1E3D90, [0x10000, 17]) == 111
        and m.call(0x6F1E3D90, [0x10000, 18]) == 9
        and m.call(0x6F1E3D90, [0x10000, 19]) == 75
        and m.call(0x6F1E3D90, [0x10000, 20]) == 40
        and m.call(0x6F1E3D90, [0x10000, 23]) == 1234 + 888
        and m.call(0x6F1E3D90, [0x10000, 25]) == 0)

    # A9: ForceEnumPlayersCounted（勘正 E-0245：独立计数器 +0x40 & 上界 12 槽）
    force = m.alloc(0x80)
    f_mask_obj = alloc_int_stat(force + 0x24, 0)
    f_cnt_obj = alloc_int_stat(force + 0x40, 0)
    m.w32(players[12] + 0x270, 1)  # 故意把中立槽 12 设为 PLAYING 验证不被纳入
    m.add_func_hook(0x6F1CF750, lambda mm, ab: (0, force if mm.mu.reg_read(UC_X86_REG_ECX) == 0x20001 else 0))
    m.add_func_hook(0x6F1CEC10, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F26B980, lambda mm, ab: (3, 0))
    m.add_func_hook(0x6F26B710, lambda mm, ab: (2, 0))
    m.call(0x6F1E0DC0, [0x20001, 0, 2])  # limit=2 -> 仅收 0,1
    chk("A9.1 ForceEnumPlayersCounted(limit=2) mask==0b11 & cnt==2",
        m.r32(f_mask_obj + 0x78) == 0b0011 and m.r32(f_cnt_obj + 0x78) == 2)
    m.call(0x6F1E0DC0, [0x20001, 0, 0])  # limit=0 -> 0 槽
    chk("A9.2 ForceEnumPlayersCounted(limit=0) mask==0 & cnt==0",
        m.r32(f_mask_obj + 0x78) == 0 and m.r32(f_cnt_obj + 0x78) == 0)
    m.call(0x6F1E0DC0, [0x20001, 0, 0xFFFFFFFF])  # limit=-1 -> 仅收 0..3，排除槽 12
    chk("A9.3 ForceEnumPlayersCounted(limit=-1) mask==0b1111 (slot12 excluded)",
        m.r32(f_mask_obj + 0x78) == 0b1111 and m.r32(f_cnt_obj + 0x78) == 4)

    # A10: IsMaskedToPlayer & IsLocationMaskedToPlayer（真字节走 0x6f1e7e70->0x6f1ce680->0x6f1c3010）
    m.w32(fog + 0x10, 1, 1)  # FogMaskEnable=1, FogEnable=1
    m.wf(fog + 0x44, -1024.0, -1024.0)
    m.w32(fog + 0x60, 16, 16, 4, 16)
    m.wf(fog + 0x70, 1.0 / 128.0, 1.0 / 128.0)
    black_tbl = m.alloc(16 * 16 * 2)
    vis_tbl = m.alloc(16 * 16 * 2)
    m.w32(fog + 0x2C, black_tbl)
    m.w32(fog + 0x30, vis_tbl)
    # 格 (8,8) 即 (0,0): black=0xffff(masked), vis=0；格 (9,8) 即 (128,0): black=0(unmasked), vis=0
    m.w(black_tbl + (8 * 16 + 8) * 2, struct.pack("<H", 0xFFFF))
    m.w(black_tbl + (8 * 16 + 9) * 2, struct.pack("<H", 0x0000))
    loc_obj = m.alloc(0x40)
    m.wf(loc_obj + 0x24, 0.0, 0.0)
    m.add_func_hook(0x6F1D0010, lambda mm, ab: (0, loc_obj if mm.mu.reg_read(UC_X86_REG_ECX) == 0x30001 else 0))
    chk("A10.1 IsMaskedToPlayer(0,0,p0)==1 & (128,0,p0)==0 & p12_neutral==0",
        m.call(0x6F1E7EF0, [make_cfloat_box(m, 0.0), make_cfloat_box(m, 0.0), 0x10000]) == 1
        and m.call(0x6F1E7EF0, [make_cfloat_box(m, 128.0), make_cfloat_box(m, 0.0), 0x10000]) == 0
        and m.call(0x6F1E7EF0, [make_cfloat_box(m, 0.0), make_cfloat_box(m, 0.0), 0x1000C]) == 0)
    chk("A10.2 IsLocationMaskedToPlayer(loc(0,0),p0)==1 & null==0",
        m.call(0x6F1E7DA0, [0x30001, 0x10000]) == 1 and m.call(0x6F1E7DA0, [0, 0x10000]) == 0)


# ==================== [B] Q3 触发器/条件/事件族（23 组） ====================
def run_trigger_suite(chk, emit):
    emit("\n[B] Q3 触发器/条件/事件族真字节向量（uc_emu32）")
    m = make_machine()

    gs = m.alloc(0x200)
    ctx = m.alloc(0x300)
    m.w32(0x6FBE4238, gs)

    # 代理表（供 0x6f039860/0x6f039900 真实执行）
    proxy_table = {}
    trig = m.alloc(0x100)
    trig_en_obj = m.alloc(0x90)
    m.w32(trig_en_obj + 0x78, 1)
    proxy_table[1] = trig_en_obj
    m.w32(trig + 0x58, 7)     # evalCount
    m.w32(trig + 0x5C, 3)     # execCount
    m.w32(trig + 0x64 + 8, 1) # enabled stat proxy id=1
    m.w32(trig + 0x78, 0)     # waitOnSleeps

    # 动态上下文槽位表（0x6f26b670(slot)）
    ctx_slots = {1: 0x40001, 2: 0x50001, 3: 0x10002, 4: 0x60001, 5: 0x70001, 6: 0, 8: 0x10003}
    evt_reg = m.alloc(0x100)
    evt_data = m.alloc(0x100)
    reg_region = m.alloc(0x40)
    target_unit = m.alloc(0x40)
    dmg_src_unit = m.alloc(0x40)
    detect_player = m.alloc(0x40)

    # 写事件字段
    m.w32(evt_reg + 0x34, reg_region)   # GetTriggeringRegion
    m.w32(evt_reg + 0x40, 2)            # GetEventGameState = TIME_OF_DAY
    m.w32(evt_reg + 0x44, 15)           # GetEventPlayerState = 15
    m.w32(evt_data + 0x2C, 2)           # GetEventUnitState = MANA(2)
    m.wf(evt_data + 0x30, 42.5)         # GetEventDamage = 42.5f
    # evt_data+0x34 CAgentPtr -> dmg_src_unit (non -1)
    m.w32(evt_data + 0x34, 10, 1)

    cagent_map = {evt_data + 0x34: dmg_src_unit, evt_data + 0x2C: target_unit}
    handle_reg_map = {reg_region: 0x90001, target_unit: 0x90002, dmg_src_unit: 0x90003, detect_player: 0x90004}

    m.add_func_hook(0x6F037350, lambda mm, ab: (0, proxy_table.get(mm.mu.reg_read(UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6F10D5D0, lambda mm, ab: (2, 0))
    m.add_func_hook(0x6F1C3200, lambda mm, ab: (0, ctx))
    m.add_func_hook(0x6F1D1410, lambda mm, ab: (0, trig if mm.mu.reg_read(UC_X86_REG_ECX) == 0x50001 else 0))
    m.add_func_hook(0x6F26B670, lambda mm, ab: (1, ctx_slots.get(mm.r32(ab), 0)))
    m.add_func_hook(0x6F1CF390, lambda mm, ab: (0, evt_reg if mm.mu.reg_read(UC_X86_REG_ECX) == 0x60001 else 0))
    m.add_func_hook(0x6F1D0A10, lambda mm, ab: (0, evt_data if mm.mu.reg_read(UC_X86_REG_ECX) == 0x70001 else 0))
    m.add_func_hook(0x6F044150, lambda mm, ab: (0, cagent_map.get(mm.mu.reg_read(UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6F2651D0, lambda mm, ab: (2, handle_reg_map.get(mm.r32(ab), 0)))

    # 聊天字符串桩：0x6f0516f0 返回 cstr ptr，0x6f1da520 返回伪字符串 ID
    chat_s1 = m.alloc(32); m.w(chat_s1, b"-apem\x00")
    chat_s2 = m.alloc(32); m.w(chat_s2, b"-ap\x00")
    m.add_func_hook(0x6F0516F0, lambda mm, ab: (0, chat_s1 if mm.mu.reg_read(UC_X86_REG_ECX) == evt_data + 0x2C else chat_s2))
    m.add_func_hook(0x6F1DA520, lambda mm, ab: (0, 0x8801 if mm.mu.reg_read(UC_X86_REG_ECX) == chat_s1 else 0x8802))

    # TLS 槽 5 模拟（供 TriggerSleepAction / TriggerSyncStart）
    tls5_box = m.alloc(0x40)
    thread_arr = m.alloc(0x20)
    cur_thread = m.alloc(0x80)
    m.w32(thread_arr, cur_thread)
    m.w32(tls5_box + 0xC, thread_arr)
    m.w32(tls5_box + 0x14, 1)
    m.add_func_hook(0x6F04EFB0, lambda mm, ab: (0, tls5_box))

    # B1: Trigger 开关/计数/复位/WaitOnSleeps + null 门
    chk("B1.1 IsTriggerEnabled init==1 & null==0", m.call(0x6F1E84B0, [0x50001]) == 1 and m.call(0x6F1E84B0, [0]) == 0)
    m.call(0x6F1DFC50, [0x50001])
    chk("B1.2 DisableTrigger->IsTriggerEnabled==0", m.call(0x6F1E84B0, [0x50001]) == 0)
    m.call(0x6F1E0010, [0x50001])
    chk("B1.3 EnableTrigger->IsTriggerEnabled==1", m.call(0x6F1E84B0, [0x50001]) == 1)
    chk("B1.4 GetTriggerEvalCount==7 & ExecCount==3 & null==0",
        m.call(0x6F1E5D50, [0x50001]) == 7 and m.call(0x6F1E5DD0, [0x50001]) == 3
        and m.call(0x6F1E5D50, [0]) == 0 and m.call(0x6F1E5DD0, [0]) == 0)
    m.call(0x6F1F3140, [0x50001])
    chk("B1.5 ResetTrigger zeroes +0x58/+0x5c", m.call(0x6F1E5D50, [0x50001]) == 0 and m.call(0x6F1E5DD0, [0x50001]) == 0)
    m.call(0x6F1FA4F0, [0x50001, 1])
    chk("B1.6 TriggerWaitOnSleeps(1)->Is==1 & null==0", m.call(0x6F1E84D0, [0x50001]) == 1 and m.call(0x6F1E84D0, [0]) == 0)

    # B2: 上下文直接槽读
    chk("B2.1 GetTriggerWidget(s1)/GetTriggeringTrigger(s2)/GetFilterPlayer(s8)",
        m.call(0x6F1E5E30, []) == 0x40001 and m.call(0x6F1E5ED0, []) == 0x50001 and m.call(0x6F1E24B0, []) == 0x10003)

    # B3: GetEventDamage / GetEventDamageSource（无事件码门控！）
    ctx_slots[6] = 999  # 故意放无关事件码
    chk("B3.1 GetEventDamage==42.5f regardless of eventId", f32u(m.call(0x6F1E21D0, [])) == 42.5)
    chk("B3.2 GetEventDamageSource==0x90003 regardless of eventId", m.call(0x6F1E21F0, []) == 0x90003)
    m.w32(evt_data + 0x34, 0xFFFFFFFF, 0xFFFFFFFF)
    chk("B3.3 GetEventDamageSource(CAgentPtr==-1)==0", m.call(0x6F1E21F0, []) == 0)

    # B4: GetEventDetectingPlayer 原版 1.27 恒返 0 bug 真字节双支实证
    ctx_slots[6] = 0x37  # 0x80237 - 0x80200 = 0x37 (EVENT_UNIT_DETECTED)
    m.w32(evt_data + 0x2C, 1, 1)  # 非空分支：cagent_map 返回 target_unit (!=0) -> jne ret 0
    r_nonnull = m.call(0x6F1E2260, [])
    m.w32(evt_data + 0x2C, 0xFFFFFFFF, 0xFFFFFFFF)  # 空分支：返回 0 -> push 0 -> 0x6f2651d0(0) -> ret 0
    r_null = m.call(0x6F1E2260, [])
    chk("B4.1 GetEventDetectingPlayer ALWAYS 0 (both non-null & null CAgentPtr)", r_nonnull == 0 and r_null == 0)

    # B5: GetEventGameState (0x80203, {0,1,2} vs 3)
    ctx_slots[6] = 3
    m.w32(evt_reg + 0x40, 2)
    chk("B5.1 GetEventGameState(evt=3,val=2)==2", m.call(0x6F1E22B0, []) == 2)
    m.w32(evt_reg + 0x40, 3)
    chk("B5.2 GetEventGameState(evt=3,val=3)==0 (oob)", m.call(0x6F1E22B0, []) == 0)
    ctx_slots[6] = 4
    m.w32(evt_reg + 0x40, 1)
    chk("B5.3 GetEventGameState(evt=4)!=0x80203 -> 0", m.call(0x6F1E22B0, []) == 0)

    # B6: GetEventPlayerState (0x8020b, <26 vs 26)
    ctx_slots[6] = 0x0B
    m.w32(evt_reg + 0x44, 25)
    chk("B6.1 GetEventPlayerState(evt=11,val=25)==25", m.call(0x6F1E2350, []) == 25)
    m.w32(evt_reg + 0x44, 26)
    chk("B6.2 GetEventPlayerState(evt=11,val=26)==0 (oob)", m.call(0x6F1E2350, []) == 0)

    # B7: GetEventUnitState (0x8023b, <4 vs 4)
    ctx_slots[6] = 0x3B
    m.w32(evt_data + 0x2C, 3)
    chk("B7.1 GetEventUnitState(evt=59,val=3)==3", m.call(0x6F1E23D0, []) == 3)
    m.w32(evt_data + 0x2C, 4)
    chk("B7.2 GetEventUnitState(evt=59,val=4)==0 (oob)", m.call(0x6F1E23D0, []) == 0)

    # B8: GetEventTargetUnit ({60,61} vs 59/62)
    m.w32(evt_data + 0x2C, 1, 1)
    ctx_slots[6] = 60
    r60 = m.call(0x6F1E2380, [])
    ctx_slots[6] = 61
    r61 = m.call(0x6F1E2380, [])
    ctx_slots[6] = 62
    r62 = m.call(0x6F1E2380, [])
    chk("B8.1 GetEventTargetUnit(60/61==0x90002, 62==0)", r60 == 0x90002 and r61 == 0x90002 and r62 == 0)

    # B9: GetTriggeringRegion ({5,6} vs 4/7) & GetWinningPlayer (0 vs 1)
    ctx_slots[6] = 5
    rg5 = m.call(0x6F1E5E50, [])
    ctx_slots[6] = 6
    rg6 = m.call(0x6F1E5E50, [])
    ctx_slots[6] = 7
    rg7 = m.call(0x6F1E5E50, [])
    chk("B9.1 GetTriggeringRegion(5/6==0x90001, 7==0)", rg5 == 0x90001 and rg6 == 0x90001 and rg7 == 0)
    ctx_slots[6] = 0
    w0 = m.call(0x6F1E67E0, [])
    ctx_slots[6] = 1
    w1 = m.call(0x6F1E67E0, [])
    chk("B9.2 GetWinningPlayer(evt=0->0x10002, evt=1->0)", w0 == 0x10002 and w1 == 0)

    # B10: GetEventPlayerChatString / Matched（门控 0x80260，非 0x80210！）
    ctx_slots[6] = 0x10  # EVENT_PLAYER_CHAT=16 -> 0x80210 -> REJECT!
    chk("B10.1 ChatString*(evt=0x10/0x80210) rejected->0",
        m.call(0x6F1E22E0, []) == 0 and m.call(0x6F1E2320, []) == 0)
    ctx_slots[6] = 0x60  # internal 0x80260 -> PASS!
    chk("B10.2 ChatString(evt=0x60/0x80260)==0x8801 & Matched==0x8802",
        m.call(0x6F1E22E0, []) == 0x8801 and m.call(0x6F1E2320, []) == 0x8802)

    # B11: TriggerSleepAction / TriggerSyncStart（TLS 槽 5 线程帧）
    m.call(0x6F1FA480, [make_cfloat_box(m, 2.5)])
    m.call(0x6F1FA4C0, [])
    chk("B11.1 TriggerSleepAction(2.5) + TriggerSyncStart writes +0x34/+0x38/+0x3c/+0x40",
        m.r32(cur_thread + 0x34) == 1 and m.r32(cur_thread + 0x38) == 0
        and m.r32(cur_thread + 0x3C) == 1 and m.rf(cur_thread + 0x40) == 2.5)


# ==================== [C] Q4 组/点/矩形/区域族（20 组） ====================
def run_geom_suite(chk, emit):
    emit("\n[C] Q4 组/点/矩形/区域族真字节向量（uc_emu32）")
    m = make_machine()

    gs = m.alloc(0x600)
    ctx = m.alloc(0x200)
    map_dom = m.alloc(0x100)
    m.w32(0x6FBE4238, gs)
    m.w32(0x6FBB82BC, map_dom)
    m.wf(map_dom + 0x6C, -1024.0, -512.0, 1024.0, 512.0)  # minX=-1024, minY=-512, maxX=1024, maxY=512 (clamp max-=32 -> 992,480)

    loc1 = m.alloc(0x40); m.wf(loc1 + 0x24, 1500.0, -800.0)
    loc2 = m.alloc(0x40); m.wf(loc2 + 0x24, -1500.0, 900.0)
    loc3 = m.alloc(0x40); m.wf(loc3 + 0x24, 50.0, -25.0)
    rect = m.alloc(0x60); m.wf(rect + 0x24, -100.0, 200.0, 300.0, 600.0)  # minY=-100, minX=200, maxY=300, maxX=600
    grp = m.alloc(0x60)
    u_first = m.alloc(0x40)
    # 构 CUnitSet 链表：grp+0x24: +0x8=sentinel, +0xc=head(node), +0x10=count=1; node+8=u_first
    node0 = m.alloc(0x20)
    m.w32(node0 + 4, 0xFFFFFFFF)
    m.w32(node0 + 8, u_first)
    m.w32(grp + 0x24 + 0xC, node0)
    m.w32(grp + 0x24 + 0x10, 1)

    loc_map = {0x30001: loc1, 0x30002: loc2, 0x30003: loc3}
    m.add_func_hook(0x6F1D0010, lambda mm, ab: (0, loc_map.get(mm.mu.reg_read(UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6F1D0790, lambda mm, ab: (0, rect if mm.mu.reg_read(UC_X86_REG_ECX) == 0x40001 else 0))
    m.add_func_hook(0x6F1CFB10, lambda mm, ab: (0, grp if mm.mu.reg_read(UC_X86_REG_ECX) == 0x50001 else 0))
    m.add_func_hook(0x6F1C3200, lambda mm, ab: (0, ctx))
    m.add_func_hook(0x6F2651D0, lambda mm, ab: (2, 0x99001 if mm.r32(ab) == u_first else 0))

    # C1: FirstOfGroup（有成员/空组/null）
    chk("C1.1 FirstOfGroup(non-empty)==0x99001", m.call(0x6F1E0850, [0x50001]) == 0x99001)
    m.w32(grp + 0x24 + 0x10, 0)
    chk("C1.2 FirstOfGroup(empty)==0 & null==0", m.call(0x6F1E0850, [0x50001]) == 0 and m.call(0x6F1E0850, [0]) == 0)

    # C2: MoveLocation & DefineStartLocationLoc
    m.call(0x6F1F0EC0, [0x30003, make_cfloat_box(m, 123.5), make_cfloat_box(m, -456.25)])
    chk("C2.1 MoveLocation writes +0x24/+0x28", m.rf(loc3 + 0x24) == 123.5 and m.rf(loc3 + 0x28) == -456.25)
    m.call(0x6F1DF320, [2, 0x30003])
    chk("C2.2 DefineStartLocationLoc(2, loc3) writes gs+2*0x2c+ac/b0/d0",
        m.rf(gs + 2 * 0x2C + 0xAC) == 123.5 and m.rf(gs + 2 * 0x2C + 0xB0) == -456.25 and m.r32(gs + 2 * 0x2C + 0xD0) == 1)

    # C3: GetLocationZ（地形 100.0f vs walkable 180.0f / 50.0f / 未命中）
    # 0x6f76fab0 返回 x87 st(0)：用小机器码 stub 压 st(0)
    terr_z_va = m.alloc(8); m.wf(terr_z_va, 100.0)
    walk_ret = [1, 180.0]
    m.w(0x6F76FAB0, b"\xd9\x05" + struct.pack("<I", terr_z_va) + b"\xc2\x0c\x00")  # fld [terr_z]; ret 12
    def _walk_hook(mm, ab):
        out_ptr = mm.mu.reg_read(UC_X86_REG_EDX)
        mm.wf(out_ptr, walk_ret[1])
        return 0, walk_ret[0]
    m.add_func_hook(0x6F76E630, _walk_hook)
    chk("C3.1 GetLocationZ max(100, walkable=180)==180", f32u(m.call(0x6F1E3280, [0x30003])) == 180.0)
    walk_ret[1] = 50.0
    chk("C3.2 GetLocationZ max(100, walkable=50)==100", f32u(m.call(0x6F1E3280, [0x30003])) == 100.0)
    walk_ret[0] = 0
    chk("C3.3 GetLocationZ(no walkable)==100 & null==0",
        f32u(m.call(0x6F1E3280, [0x30003])) == 100.0 and m.call(0x6F1E3280, [0]) == 0)

    # C4: GetRectCenterX / GetRectCenterY
    chk("C4.1 GetRectCenterX==400.0 & CenterY==100.0",
        f32u(m.call(0x6F1E44D0, [0x40001])) == 400.0 and f32u(m.call(0x6F1E4530, [0x40001])) == 100.0)
    chk("C4.2 GetRectCenterX/Y(null)==0.0",
        m.call(0x6F1E44D0, [0]) == 0 and m.call(0x6F1E4530, [0]) == 0)

    # C5: MoveRectTo / MoveRectToLoc（平移不钳制地图域！）
    m.call(0x6F1F0EF0, [0x40001, make_cfloat_box(m, 5000.0), make_cfloat_box(m, -4000.0)])
    chk("C5.1 MoveRectTo(5000,-4000) shifts without map clamp",
        m.rf(rect + 0x24, 4) == [-4200.0, 4800.0, -3800.0, 5200.0])
    m.call(0x6F1F0F20, [0x40001, 0x30003])  # loc3=(123.5, -456.25)
    chk("C5.2 MoveRectToLoc(loc3) shifts center to (123.5,-456.25)",
        f32u(m.call(0x6F1E44D0, [0x40001])) == 123.5 and f32u(m.call(0x6F1E4530, [0x40001])) == -456.25)

    # C6: SetRect & SetRectFromLoc（先经 0x6f02f150 钳制 [-1024,992]×[-512,480] 再 min/max 折叠！）
    m.call(0x6F1EF750, [0x40001, make_cfloat_box(m, 2000.0), make_cfloat_box(m, 800.0),
                        make_cfloat_box(m, -2000.0), make_cfloat_box(m, -900.0)])
    chk("C6.1 SetRect inverted+oob -> clamped [-512,-1024,480,992]",
        m.rf(rect + 0x24, 4) == [-512.0, -1024.0, 480.0, 992.0])
    m.call(0x6F1F64E0, [0x40001, 0x30001, 0x30002])  # (1500,-800) & (-1500,900)
    chk("C6.2 SetRectFromLoc -> clamped [-512,-1024,480,992]",
        m.rf(rect + 0x24, 4) == [-512.0, -1024.0, 480.0, 992.0])

    # C7: Region 格量化（RegionAddCell / RegionClearCell / RegionAddRect / RegionClearRect / IsPointInRegion）
    region = m.alloc(0x40)
    reg_sp = m.alloc(0x40)
    prox = m.alloc(0x80)
    m.w32(region + 0x20, reg_sp)
    m.w32(reg_sp + 0x2C, prox)
    m.w32(prox + 0x54, 0, 0, 64, 64)  # bounds [0,64) x [0,64)
    m.add_func_hook(0x6F1D12D0, lambda mm, ab: (0, region if mm.mu.reg_read(UC_X86_REG_ECX) == 0x60001 else 0))

    # 用真实 0x6f042a50/0x6f042b10/0x6f042830/0x6f041c60/0x6f0fa0c0，只钩底层空间格表 0x6f0fa140 & 0x6f0f9550
    cells = set()
    def _prox_set(mm, ab):
        col, row, entry, flag = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8), mm.r32(ab + 12)
        if flag == 0x1000000:
            cells.add((col, row, entry))
        else:
            cells.discard((col, row, entry))
        return 4, 0
    def _prox_query(mm, ab):
        pt, rec = mm.r32(ab), mm.r32(ab + 4)
        gx, gy = mm.r32(pt), mm.r32(pt + 4)
        hits = [e for (c, r, e) in cells if c == gx and r == gy]
        arr = mm.alloc(max(4, 4 * len(hits)))
        for idx, e in enumerate(hits):
            mm.w32(arr + idx * 4, e)
        mm.w32(rec + 0xC, arr)
        mm.w32(rec + 0x1C, len(hits))
        return 2, 0
    m.add_func_hook(0x6F0FA140, _prox_set)
    m.add_func_hook(0x6F0F9550, _prox_query)
    m.add_func_hook(0x6F042180, lambda mm, ab: (4, 0))
    m.add_func_hook(0x6F1A6FD0, lambda mm, ab: (0, 0))

    # world (-1024, -512) -> cell (0, 0); (-1024 + 32*5 + 31.9, -512 + 32*3 + 0.1) -> cell (5, 3)
    m.call(0x6F1F29A0, [0x60001, make_cfloat_box(m, -1024.0 + 191.9), make_cfloat_box(m, -512.0 + 96.1)])
    chk("C7.1 RegionAddCell floor((v-orig)/32) -> (5,3)", (5, 3, reg_sp) in cells)
    chk("C7.2 IsPointInRegion hits (5,3) & misses (6,3)",
        m.call(0x6F1E8270, [0x60001, make_cfloat_box(m, -1024.0 + 160.0), make_cfloat_box(m, -512.0 + 127.9)]) == 1
        and m.call(0x6F1E8270, [0x60001, make_cfloat_box(m, -1024.0 + 192.0), make_cfloat_box(m, -512.0 + 96.0)]) == 0)
    m.call(0x6F1F2A50, [0x60001, make_cfloat_box(m, -1024.0 + 160.0), make_cfloat_box(m, -512.0 + 96.0)])
    chk("C7.3 RegionClearCell removes (5,3)", (5, 3, reg_sp) not in cells)

    # RegionAddRect: 覆盖 [0, 64]×[0, 32] 相对原点 (-1024,-512) -> col 0..2 (3列含边界!), row 0..1 (2行含边界!) = 6 格
    m.wf(rect + 0x24, -512.0, -1024.0, -512.0 + 32.0, -1024.0 + 64.0)
    m.call(0x6F1F2A00, [0x60001, 0x40001])
    got_rc = sorted((c, r) for (c, r, _) in cells)
    chk("C7.4 RegionAddRect max+1 inclusive -> 3x2=6 cells",
        got_rc == [(0, 0), (0, 1), (1, 0), (1, 1), (2, 0), (2, 1)])
    m.call(0x6F1F2AB0, [0x60001, 0x40001])
    chk("C7.5 RegionClearRect clears all 6 cells", len(cells) == 0)

    # C8: SetBlightRect 128 格对齐真字节对拍（调用 0x6f472530 截获 0x6f0304f0 收到的对齐后 rect）
    blight_rects = []
    m.add_func_hook(0x6F76D960, lambda mm, ab: (mm.wf(mm.mu.reg_read(UC_X86_REG_ECX), -1024.0, -512.0) or (0, 0)))
    def _blight_path_hook(mm, ab):
        rptr = mm.mu.reg_read(UC_X86_REG_ECX)
        blight_rects.append((mm.rf(rptr, 4), mm.mu.reg_read(UC_X86_REG_EDX) & 0xFF, mm.r32(ab)))
        return 1, 0
    m.add_func_hook(0x6F0304F0, _blight_path_hook)
    m.add_func_hook(0x6F1CE680, lambda mm, ab: (4, 0))
    m.add_func_hook(0x6F473A70, lambda mm, ab: (6, 0))
    m.add_func_hook(0x6F02F3F0, lambda mm, ab: (4, 0))
    p0 = m.alloc(0x40); m.w(p0 + 0x30, b"\x00")
    m.add_func_hook(0x6F1D03D0, lambda mm, ab: (0, p0 if mm.mu.reg_read(UC_X86_REG_ECX) == 0x10000 else 0))
    # 输入 rect: minY=-190, minX=-65, maxY=63, maxX=193 -> 128 格 round-half-away: (-128, -128, 0, 256)
    m.wf(rect + 0x24, -190.0, -65.0, 63.0, 193.0)
    m.call(0x6F1F4030, [0x10000, 0x40001, 1])
    chk("C8.1 SetBlightRect 128-grid align [-190,-65,63,193]->[-128,-128,0,256] & bit=0x20",
        len(blight_rects) == 1 and blight_rects[0] == ([-128.0, -128.0, 0.0, 256.0], 0x20, 1))


# ==================== [D] Q5 计时器/时间族（19 组） ====================
def run_timer_suite(chk, emit):
    emit("\n[D] Q5 计时器/时间族真字节向量（uc_emu32）")
    m = make_machine()

    # D1: CTimerWar3（TimerGetTimeout / TimerGetRemaining / TimerGetElapsed / ResumeTimer / PauseTimer）
    timer = m.alloc(0x80)
    tmr_node = m.alloc(0x20)
    tmr_vt = m.alloc(0x40)
    fstat_vt = m.alloc(0x20)
    fstat_set = m.alloc(0x10)
    m.w32(fstat_vt, fstat_set)
    m.add_func_hook(fstat_set, lambda mm, ab: (
        mm.w32(mm.mu.reg_read(UC_X86_REG_ECX) + 4, mm.r32(mm.r32(ab))) or (2, 0)
    ))
    live_rem_stub = m.alloc(0x10); live_el_stub = m.alloc(0x10)
    m.w32(tmr_vt + 0x18, live_rem_stub)
    m.w32(tmr_vt + 0x1C, live_el_stub)
    m.add_func_hook(live_rem_stub, lambda mm, ab: (mm.wf(mm.r32(ab), 3.25) or (1, mm.r32(ab))))
    m.add_func_hook(live_el_stub, lambda mm, ab: (mm.wf(mm.r32(ab), 6.75) or (1, mm.r32(ab))))

    m.w32(timer + 0x24, tmr_vt)
    m.w32(timer + 0x30, tmr_node)
    m.w32(timer + 0x34, 0x02)     # periodic=1
    m.wf(timer + 0x48, 10.0)      # timeout=10.0f
    m.w32(timer + 0x4C, fstat_vt)
    m.wf(timer + 0x50, 4.5)       # paused remaining=4.5f

    m.add_func_hook(0x6F1D0DD0, lambda mm, ab: (0, timer if mm.mu.reg_read(UC_X86_REG_ECX) == 0x70001 else 0))
    armed_log = []
    stopped_cnt = [0]
    m.add_func_hook(0x6F0437E0, lambda mm, ab: (
        armed_log.append((mm.rf(mm.r32(ab)), mm.r32(ab + 4), mm.r32(ab + 8), mm.r32(ab + 12))) or (5, 0)
    ))
    m.add_func_hook(0x6F0434F0, lambda mm, ab: (stopped_cnt.__setitem__(0, stopped_cnt[0] + 1) or (0, 0)))

    chk("D1.1 TimerGetTimeout==10.0 & null==0", f32u(m.call(0x6F1F8FB0, [0x70001])) == 10.0 and m.call(0x6F1F8FB0, [0]) == 0)
    m.w(tmr_node + 0x12, b"\x00")  # running
    chk("D1.2 TimerGetRemaining(running)->vt+18==3.25 & Elapsed==6.75",
        f32u(m.call(0x6F1F8F80, [0x70001])) == 3.25 and f32u(m.call(0x6F1F8F50, [0x70001])) == 6.75)
    m.call(0x6F1F32E0, [0x70001])  # ResumeTimer while running -> no-op
    chk("D1.3 ResumeTimer(running) no-op", len(armed_log) == 0)
    m.call(0x6F1F1B00, [0x70001])  # PauseTimer: saves 3.25 -> +0x50 & stops
    chk("D1.4 PauseTimer saves 3.25->+0x50 & calls stop", m.rf(timer + 0x50) == 3.25 and stopped_cnt[0] == 1)
    m.w(tmr_node + 0x12, b"\x01")  # paused
    chk("D1.5 TimerGetRemaining(paused)==3.25 & Elapsed==10.0-3.25=6.75",
        f32u(m.call(0x6F1F8F80, [0x70001])) == 3.25 and f32u(m.call(0x6F1F8F50, [0x70001])) == 6.75)
    m.call(0x6F1F32E0, [0x70001])  # ResumeTimer while paused -> arms 0x80272 with rem=3.25, periodic=1
    chk("D1.6 ResumeTimer(paused) arms (3.25, 0x80272, timer, periodic=1)",
        armed_log == [(3.25, 0x80272, timer, 1)])

    # D2: SetUnitBlendTime & SetUnitTimeScale
    unit = m.alloc(0x400)
    sprite = m.alloc(0x40)
    m.w32(unit + 0x28, sprite)
    m.w32(unit + 0x1EC, 0)
    m.add_func_hook(0x6F1D1550, lambda mm, ab: (0, unit if mm.mu.reg_read(UC_X86_REG_ECX) == 0x80001 else 0))

    blend_en = []; blend_val = []; ts_sync = []
    m.add_func_hook(0x6F185440, lambda mm, ab: (blend_en.append(mm.mu.reg_read(UC_X86_REG_EDX)) or (0, 0)))
    m.add_func_hook(0x6F186D00, lambda mm, ab: (blend_val.append(mm.rf(ab)) or (1, 0)))
    m.add_func_hook(0x6F186F60, lambda mm, ab: (ts_sync.append(mm.rf(ab)) or (1, 0)))

    for v in [-0.5, 0.0, 1e-8, 0.25, 1.0, 3.0]:
        m.call(0x6F1F73E0, [0x80001, make_cfloat_box(m, v)])
    chk("D2.1 SetUnitBlendTime clamp [0,1] & eps 2.384e-7 toggle",
        blend_en == [0, 0, 0, 1, 1, 1] and blend_val == [0.25, 1.0, 1.0])

    m.call(0x6F1F7AB0, [0x80001, make_cfloat_box(m, 2.5)])
    m.w32(unit + 0x1EC, 1)
    m.call(0x6F1F7AB0, [0x80001, make_cfloat_box(m, 0.0)])
    chk("D2.2 SetUnitTimeScale writes +0x300 & syncs only when +0x1ec==0",
        m.rf(unit + 0x300) == 0.0 and ts_sync == [2.5])

    # D3: SetUnitFacingTimed（dur<=0.1f -> SetUnitFacing；dur>0.1f -> 0.03 步长角速率）
    imm_facing = []; timed_facing = []
    m.add_func_hook(0x6F1F74E0, lambda mm, ab: (imm_facing.append((mm.r32(ab), mm.rf(mm.r32(ab + 4)))) or (0, 0)))
    u_fac_vt = m.alloc(0x30)
    get_fac_stub = m.alloc(0x10)
    m.w32(u_fac_vt + 0x1C, get_fac_stub)
    m.w32(unit + 0x164, u_fac_vt)
    cur_fac_rad = [0.0]
    m.add_func_hook(get_fac_stub, lambda mm, ab: (mm.wf(mm.r32(ab), cur_fac_rad[0]) or (1, mm.r32(ab))))
    m.add_func_hook(0x6F03EF00, lambda mm, ab: (timed_facing.append((mm.rf(mm.r32(ab)), mm.rf(mm.r32(ab + 4)))) or (4, 0)))

    m.call(0x6F1F7520, [0x80001, make_cfloat_box(m, 90.0), make_cfloat_box(m, 0.1)])
    m.call(0x6F1F7520, [0x80001, make_cfloat_box(m, 90.0), make_cfloat_box(m, -1.0)])
    chk("D3.1 SetUnitFacingTimed(dur<=0.1) forwards to SetUnitFacing",
        imm_facing == [(0x80001, 90.0), (0x80001, 90.0)] and len(timed_facing) == 0)
    # dur=0.3s (=10 ticks @ 0.03s), target=90 deg (pi/2 rad), cur=0 -> rate = (pi/2)/10 ≈ 0.1570796
    m.call(0x6F1F7520, [0x80001, make_cfloat_box(m, 90.0), make_cfloat_box(m, 0.3)])
    chk("D3.2 SetUnitFacingTimed(90deg, 0.3s) -> target≈pi/2, rate≈(pi/2)/10",
        len(timed_facing) == 1
        and abs(timed_facing[0][0] - math.pi / 2) < 1e-4
        and abs(timed_facing[0][1] - (math.pi / 2) / 10.0) < 1e-4)
    # 同朝向 delta=0 -> <2e-7 早退不调 0x6f03ef00
    cur_fac_rad[0] = f32(90.0 * f32u(0x3C8EFA35))
    m.call(0x6F1F7520, [0x80001, make_cfloat_box(m, 90.0), make_cfloat_box(m, 0.3)])
    chk("D3.3 SetUnitFacingTimed(same angle) early-out (<2e-7)", len(timed_facing) == 1)

    # D4: UnitApplyTimedLife（8 族 4CC 路由 + 人口退还） & CBuffTimedLife 生命周期（apply/pause/unpause/expire 致死）
    gs = m.alloc(0x200); m.w32(0x6FBE4238, gs)
    p0 = m.alloc(0x300)
    u_vt = m.alloc(0x160)
    u_owner_stub = m.alloc(0x10); u_setlife_stub = m.alloc(0x10)
    m.w32(u_vt + 0xEC, u_owner_stub)
    m.w32(u_vt + 0x124, u_setlife_stub)
    m.w32(unit, u_vt)
    m.w32(unit + 0x30, 0x68666F6F)  # 'hfoo'
    m.w32(unit + 0x64, 0x300)       # bit 0x200 set (non-summoned food-counted)
    m.w32(unit + 0x248, 0)

    killed_life = []; food_deltas = []; buff_factory_hits = []
    m.add_func_hook(u_owner_stub, lambda mm, ab: (0, 0))
    m.add_func_hook(u_setlife_stub, lambda mm, ab: (killed_life.append(mm.rf(mm.r32(ab))) or (1, 0)))
    m.add_func_hook(0x6F1C3330, lambda mm, ab: (1, p0))
    m.add_func_hook(0x6F662960, lambda mm, ab: (0, 3))  # foodUsed=3
    m.add_func_hook(0x6F23DAC0, lambda mm, ab: (1, food_deltas.append(struct.unpack("<i", struct.pack("<I", mm.r32(ab)))[0]) or 0))
    m.add_func_hook(0x6F46E090, lambda mm, ab: (1, 0))

    # 8 工厂返回合成 buff（含真实 BTLF vt 0x6f9afda8）
    btlf_buff = m.alloc(0x120)
    m.w32(btlf_buff, 0x6F9AFDA8)
    m.w32(btlf_buff + 0x30, unit)
    m.w32(btlf_buff + 0x84, tmr_vt)
    m.w32(btlf_buff + 0xA0, fstat_vt)
    m.w32(btlf_buff + 0xA8, fstat_vt)
    m.w32(btlf_buff + 0xCC, fstat_vt)
    # 钩 BTLF apply 内部的辅助 UI/注册调用，让 apply(0x6f512ff0)/0x6f5126f0/0x6f5153f0/pause/unpause/expire 全跑真字节
    m.add_func_hook(0x6F5126B0, lambda mm, ab: (2, 0))
    m.add_func_hook(0x6F5157E0, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F514D30, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F40A0A0, lambda mm, ab: (1, 0))
    m.add_func_hook(0x6F359920, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F6355E0, lambda mm, ab: (2, 0))
    m.add_func_hook(0x6F4BFD90, lambda mm, ab: (0, 1))
    m.add_func_hook(0x6F4C7080, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F358B80, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F512510, lambda mm, ab: (0, 0x42544C46))
    for tag, fva in [
        ("BUan", 0x6F46BF10), ("BFig", 0x6F46BFE0), ("BEfn", 0x6F46C0B0), ("Bhwd", 0x6F46C180),
        ("Bplg", 0x6F46C250), ("Brai", 0x6F46C320), ("BHwe", 0x6F46C4C0), ("BTLF", 0x6F46C3F0),
    ]:
        m.add_func_hook(fva, (lambda t: lambda mm, ab: (buff_factory_hits.append(t) or (0, btlf_buff)))(tag))

    armed_log.clear()
    # 调用 UnitApplyTimedLife(unit, 'BHwe', 15.0)
    m.call(0x6F1FA950, [0x80001, 0x42487765, make_cfloat_box(m, 15.0)])
    chk("D4.1 UnitApplyTimedLife('BHwe',15.0) routes BHwe + sets SUMMONED(4) + bit80 + arms 0xd01c4",
        buff_factory_hits == ["BHwe"]
        and (m.r32(unit + 0x248) & 4) == 4
        and (m.r32(btlf_buff + 0x20) & 0x80) == 0x80
        and armed_log == [(15.0, 0xD01C4, btlf_buff, 0)])
    chk("D4.2 UnitApplyTimedLife refunds food(-3) & clears unit+0x64 0x300",
        food_deltas == [-3] and (m.r32(unit + 0x64) & 0x300) == 0)

    # 未知 buffId 回落 BTLF；dur<=0 不置 bit80、不挂定时器
    m.w32(btlf_buff + 0x20, 0)
    armed_log.clear()
    m.call(0x6F1FA950, [0x80001, 0x58585858, make_cfloat_box(m, 0.0)])
    chk("D4.3 Unknown 4CC falls back to BTLF; dur<=0 skips bit80 & timer",
        buff_factory_hits[-1] == "BTLF" and (m.r32(btlf_buff + 0x20) & 0x80) == 0 and len(armed_log) == 0)
    chk("D4.4 Second call does not double-refund food", food_deltas == [-3])

    # BTLF pause (0x6f513cc0) -> 保存 3.25/6.75 并停表；unpause (0x6f515840) -> 重挂 3.25 并清 +0xac
    stopped_cnt[0] = 0
    m.call(0x6F513CC0, [], ecx=btlf_buff)
    chk("D4.5 BTLF::pause saves rem=3.25/+0xac & el=6.75/+0xa4 & stops",
        m.rf(btlf_buff + 0xAC) == 3.25 and m.rf(btlf_buff + 0xA4) == 6.75 and stopped_cnt[0] == 1)
    armed_log.clear()
    m.call(0x6F515840, [], ecx=btlf_buff)
    chk("D4.6 BTLF::unpause rearms 3.25 on 0xd01c4 & zeroes +0xac",
        armed_log == [(3.25, 0xD01C4, btlf_buff, 0)] and m.rf(btlf_buff + 0xAC) == 0.0)

    # BTLF 到期致死：vt+0x1a8 (0x6f514df0) 在 bit80=1 时调 unit->vt[+0x124](&0.0f)
    m.w32(btlf_buff + 0x20, 0x80)
    m.call(0x6F514DF0, [btlf_buff], ecx=btlf_buff)
    chk("D4.7 BTLF::onRemove(bit80=1) kills unit via vt+0x124(0.0f)", killed_life == [0.0])


def run():
    lines = []
    pass_cnt = 0
    fail_cnt = 0

    def emit(s=""):
        lines.append(s)

    def chk(tag, cond, detail=""):
        nonlocal pass_cnt, fail_cnt
        if cond:
            pass_cnt += 1
            emit(f"  [PASS] {tag}" + (f" ({detail})" if detail else ""))
        else:
            fail_cnt += 1
            emit(f"  [FAIL] {tag}" + (f" ({detail})" if detail else ""))

    dll_sha = hashlib.sha256(open(GAME_PATH, "rb").read()).hexdigest()
    emit("=== E-0327 真字节执行探针摘要（uc_emu32，玩家＋触发器/事件＋几何/区域＋计时器/限时生命） ===")
    emit(f"Game.dll sha256 = {dll_sha}")
    chk("ID.1 Game.dll SHA-256", dll_sha == GAME_DLL_SHA256)

    run_player_suite(chk, emit)
    run_trigger_suite(chk, emit)
    run_geom_suite(chk, emit)
    run_timer_suite(chk, emit)

    emit(f"\nSUMMARY: PASS={pass_cnt} FAIL={fail_cnt}")
    out_text = "\n".join(lines) + "\n"
    out_sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    return out_text, out_sha, pass_cnt, fail_cnt


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    out_text, out_sha, pass_cnt, fail_cnt = run()
    summary_path = os.path.join(ROOT, SUMMARY_REL)
    if mode == "--write":
        assert fail_cnt == 0, f"refuse --write with FAIL={fail_cnt}"
        os.makedirs(os.path.dirname(summary_path), exist_ok=True)
        with open(summary_path, "wb") as f:
            f.write(out_text.encode("utf-8"))
        print(f"WROTE {SUMMARY_REL} ({len(out_text.encode('utf-8'))} B) sha256={out_sha} PASS={pass_cnt} FAIL={fail_cnt}")
    elif mode == "--check":
        disk = open(summary_path, "rb").read()
        disk_sha = hashlib.sha256(disk).hexdigest()
        assert fail_cnt == 0 and disk == out_text.encode("utf-8"), f"mismatch disk={disk_sha} gen={out_sha} FAIL={fail_cnt}"
        print(f"CHECK OK {SUMMARY_REL} sha256={out_sha} PASS={pass_cnt} FAIL={fail_cnt}")
    else:
        print(out_text)
        print(f"SHA256={out_sha}")
    sys.exit(0 if fail_cnt == 0 else 1)


if __name__ == "__main__":
    main()
