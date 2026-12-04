#!/usr/bin/env python3
"""probe_e0328_e0314_remain7_emu.py — 其余 7 名 TableUnsupported native ＋ Q4 地址冲突终裁
uc_emu32 真字节对拍探针（Game.dll ＋ Storm.dll 真实 x86-32 指令流 × 独立 Python 参考模型）

窗口：REMAIN7-EV 纯取证窗（对局线 TR-BATTLE，2026-12-04）
被测真体（全走真实字节，绝不替身）：
  A 组 Q1：GetAttacker@0x6f1e16b0、GetRescuer@0x6f1e4630、GetConstructedStructure@0x6f1e1d90、
          0x6f1e5db0/0x6f1e5d90/0x6f1e5d70/0x6f1e5e10、0x6f26b670、0x6f668640、0x6f248390、0x6f044150、0x6f2651d0
  B 组 Q2：ForceEnumAllies@0x6f1e0d10、ForceEnumEnemies@0x6f1e0d50、ForceEnumPlayers@0x6f1e0d90、
          0x6f210c20、0x6f210cb0、0x6f211270、0x6f211290、0x6f209e10、0x6f1c4fe0、0x6f248010、0x6f1e2ae0
  C 组 Q3：SetWaterBaseColor@0x6f1f7d60 → 0x6f76f890 → 0x6f771060 → 0x6f73d9d0、
          SetWaterDeforms@0x6f1f7da0 → 0x6f76f8a0 → 0x6f771060、
          FUN_6f72f790（+0x73c 门控叠加形变高度真字节）
  D 组 Q4：StringHash@0x6f1f8470（＋Storm.dll!#590@0x1503aad0 真字节）、S2I@0x6f1f33c0

用法：
  python -I evidence/parsers/probe_e0328_e0314_remain7_emu.py [--write] [--check]
"""

import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from uc_emu32 import Machine  # noqa: E402
import unicorn  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_DLL_PATH = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
STORM_DLL_PATH = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0328-e0314-remain7-emu.txt")

EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_STORM_SHA256 = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

CHECKS = []
LINES = []


def chk(tag, cond, detail=""):
    CHECKS.append((tag, bool(cond), detail))


def u32(v):
    return v & 0xFFFFFFFF


def i32(v):
    return struct.unpack("<i", struct.pack("<I", v & 0xFFFFFFFF))[0]


def sha_file(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def make_machine():
    m = Machine(GAME_DLL_PATH)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    # 映射 0 页以允许 SEH 序言读写 fs:[0]
    m.mu.mem_map(0, 0x1000)
    # 私有虚表/小桩页
    m.mu.mem_map(0x05000000, 0x10000)
    # 栈 cookie 检查保 EAX 桩
    m.add_func_hook(0x6F771125, lambda mm, ab: (0, mm.mu.reg_read(xr.UC_X86_REG_EAX)))
    return m


# ======================================================================
# 独立 Python 参考模型（与真字节逐案对拍）
# ======================================================================
def model_event_reader(kind, slot4_reg, slot6_rel, slot0_handle, evt_unit_2c, evt_player_38, live_handles):
    """Q1 独立参考模型。
    evt_unit_2c / evt_player_38: (h1, h2) 或 None；live_handles: {(h1,h2): (unit_handle, is_live)}。
    """
    evt_id = (slot6_rel + 0x80200) & 0xFFFFFFFF
    if kind == "GetConstructedStructure":
        if evt_id in (0x8021C, 0x80241):
            return slot0_handle
        return 0
    if slot4_reg == 0:
        return 0
    if kind == "GetAttacker":
        k_ply, k_unit = 0x80212, 0x8023E
    elif kind == "GetRescuer":
        k_ply, k_unit = 0x80213, 0x8023F
    else:
        raise ValueError(kind)
    if evt_id == k_ply:
        pair = evt_player_38
    elif evt_id == k_unit:
        pair = evt_unit_2c
    else:
        return 0
    if pair is None or ((pair[0] & pair[1]) & 0xFFFFFFFF) == 0xFFFFFFFF:
        return 0
    ent = live_handles.get(pair)
    if ent is None:
        return 0
    handle, is_live = ent
    return handle if is_live else 0


def model_force_enum(mode, force_valid, ref_player_slot, prev_mask, slot_states, passive_masks, filter_fn):
    """Q2 独立参考模型：mode in ('players', 'allies', 'enemies')。
    返回 (new_mask, new_count, filter_calls)。
    """
    if not force_valid:
        return prev_mask, 0, []
    if mode in ("allies", "enemies") and ref_player_slot is None:
        return prev_mask, 0, []
    mask = 0
    count = 0
    calls = []
    for cand in range(12):  # 仅 0..11，不含中立 12..15
        if slot_states[cand] == 0:
            continue
        if filter_fn is not None:
            calls.append(cand)
            ok = 1 if filter_fn(cand) else 0
        else:
            ok = 1
        if mode == "allies":
            is_ally = 1 if (passive_masks[cand] & (1 << (ref_player_slot & 31))) else 0
            ok &= is_ally
        elif mode == "enemies":
            is_ally = 1 if (passive_masks[cand] & (1 << (ref_player_slot & 31))) else 0
            ok &= (0 if is_ally else 1)
        if ok:
            mask |= 1 << cand
            count += 1
    return mask, count, calls


def model_pack_water_base_color(r, g, b, a):
    return ((a & 0xFF) << 24) | ((r & 0xFF) << 16) | ((g & 0xFF) << 8) | (b & 0xFF)


def model_jenkins_lookup2_storm590(s):
    if s is None or len(s) == 0:
        return 0
    raw = bytearray()
    for ch in s.encode("latin1")[:1023]:
        if 0x61 <= ch <= 0x7A:
            ch -= 0x20
        elif ch == 0x2F:
            ch = 0x5C
        raw.append(ch)
    length = len(raw)
    a = b = 0x9E3779B9
    c = 0
    p = 0
    rem = length
    def mix(a, b, c):
        a = (a - b - c) & 0xFFFFFFFF; a ^= (c >> 13)
        b = (b - c - a) & 0xFFFFFFFF; b ^= ((a << 8) & 0xFFFFFFFF)
        c = (c - a - b) & 0xFFFFFFFF; c ^= (b >> 13)
        a = (a - b - c) & 0xFFFFFFFF; a ^= (c >> 12)
        b = (b - c - a) & 0xFFFFFFFF; b ^= ((a << 16) & 0xFFFFFFFF)
        c = (c - a - b) & 0xFFFFFFFF; c ^= (b >> 5)
        a = (a - b - c) & 0xFFFFFFFF; a ^= (c >> 3)
        b = (b - c - a) & 0xFFFFFFFF; b ^= ((a << 10) & 0xFFFFFFFF)
        c = (c - a - b) & 0xFFFFFFFF; c ^= (b >> 15)
        return a, b, c
    while rem >= 12:
        a = (a + raw[p] + (raw[p+1] << 8) + (raw[p+2] << 16) + (raw[p+3] << 24)) & 0xFFFFFFFF
        b = (b + raw[p+4] + (raw[p+5] << 8) + (raw[p+6] << 16) + (raw[p+7] << 24)) & 0xFFFFFFFF
        c = (c + raw[p+8] + (raw[p+9] << 8) + (raw[p+10] << 16) + (raw[p+11] << 24)) & 0xFFFFFFFF
        a, b, c = mix(a, b, c)
        p += 12
        rem -= 12
    c = (c + length) & 0xFFFFFFFF
    if rem >= 11: c = (c + (raw[p+10] << 24)) & 0xFFFFFFFF
    if rem >= 10: c = (c + (raw[p+9] << 16)) & 0xFFFFFFFF
    if rem >= 9:  c = (c + (raw[p+8] << 8)) & 0xFFFFFFFF
    if rem >= 8:  b = (b + (raw[p+7] << 24)) & 0xFFFFFFFF
    if rem >= 7:  b = (b + (raw[p+6] << 16)) & 0xFFFFFFFF
    if rem >= 6:  b = (b + (raw[p+5] << 8)) & 0xFFFFFFFF
    if rem >= 5:  b = (b + raw[p+4]) & 0xFFFFFFFF
    if rem >= 4:  a = (a + (raw[p+3] << 24)) & 0xFFFFFFFF
    if rem >= 3:  a = (a + (raw[p+2] << 16)) & 0xFFFFFFFF
    if rem >= 2:  a = (a + (raw[p+1] << 8)) & 0xFFFFFFFF
    if rem >= 1:  a = (a + raw[p+0]) & 0xFFFFFFFF
    a, b, c = mix(a, b, c)
    return c


# ======================================================================
# A 组：Q1 事件读取三名真字节对拍
# ======================================================================
def run_q1():
    LINES.append("\n## A 组：Q1 事件读取三名真字节对拍（GetAttacker / GetRescuer / GetConstructedStructure）")
    m = make_machine()
    gs = m.alloc(0x400)
    jass_ctx = m.alloc(0x400)
    m.w32(0x6FBE4238, gs)

    # 搭真实 0x6f2651d0 哈希表与句柄槽表
    # mask=0xF at [jass_ctx+0x1c8], buckets=16*12B at [jass_ctx+0x1c0], handle_tbl at [jass_ctx+0x19c]
    buckets = m.alloc(16 * 12)
    handle_tbl = m.alloc(64 * 12)
    m.w32(jass_ctx + 0x1C8, 0x0F)
    m.w32(jass_ctx + 0x1C0, buckets)
    m.w32(jass_ctx + 0x19C, handle_tbl)

    # 构造 4 个合成单位（含 1 个失活单位）及其真实 AGILE 节点与句柄表登记
    agile_map = {}  # (h1, h2) -> agl_node_va
    live_model = {}  # (h1, h2) -> (handle, is_live)

    def make_unit(h1, h2, handle_val, is_live):
        unit = m.alloc(0x80)
        agl = m.alloc(0x80)
        m.w32(unit + 0x0C, h1)
        m.w32(unit + 0x10, h2)
        m.w32(agl + 0x0C, 0x2B61676C)  # '+agl'
        m.w32(agl + 0x20, 0 if is_live else 1)  # 0=活, 1=已销毁
        m.w32(agl + 0x54, unit)
        agile_map[(h1, h2)] = agl
        live_model[(h1, h2)] = (handle_val, is_live)
        # 在 0x6f2651d0 的桶链和 handle_tbl 中登记该单位
        node = m.alloc(0x28)
        m.w32(node + 0x00, h2)
        m.w32(node + 0x18, handle_val)
        b_idx = h2 & 0x0F
        m.w32(buckets + b_idx * 12 + 8, node)
        slot_idx = handle_val - 0x100000
        m.w32(handle_tbl + slot_idx * 12 + 4, unit)
        return unit, agl

    u_atk_p, _ = make_unit(11, 0x101, 0x100001, True)   # 玩家级攻击者
    u_atk_u, _ = make_unit(12, 0x102, 0x100002, True)   # 单位级攻击者
    u_rsc_p, _ = make_unit(13, 0x103, 0x100003, True)   # 玩家级救援者
    u_dead, _ = make_unit(14, 0x104, 0x100004, False)   # 已销毁单位

    # 事件注册对象与事件数据对象
    evt_reg_obj = m.alloc(0x60)
    evt_data_obj = m.alloc(0x80)
    reg_handles = {0x200001: evt_reg_obj}
    data_handles = {0x300001: evt_data_obj}

    # Ctx 槽数组（slot 0, 4, 5, 6 各 8 项）
    slot_arrs = {}
    for sl in (0, 4, 5, 6):
        arr = m.alloc(8 * 4)
        slot_arrs[sl] = arr
        m.w32(jass_ctx + sl * 16 + 0x98, 0)
        m.w32(jass_ctx + sl * 16 + 0x9C, arr)

    def set_slot(sl, vals):
        arr = slot_arrs[sl]
        m.w32(jass_ctx + sl * 16 + 0x98, len(vals))
        for i, v in enumerate(vals):
            m.w32(arr + i * 4, v)

    def set_evt_ptrs(p2c, p38):
        m.w32(evt_data_obj + 0x2C, p2c[0])
        m.w32(evt_data_obj + 0x30, p2c[1])
        m.w32(evt_data_obj + 0x38, p38[0])
        m.w32(evt_data_obj + 0x3C, p38[1])

    # 仅给边界句柄/表查助手挂桩（核心全走真字节）
    m.add_func_hook(0x6F1C3200, lambda mm, ab: (0, jass_ctx))
    m.add_func_hook(0x6F1CF390, lambda mm, ab: (0, reg_handles.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6F1D0A10, lambda mm, ab: (0, data_handles.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
    m.add_func_hook(
        0x6F037350,
        lambda mm, ab: (
            0,
            agile_map.get(
                (mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX)),
                0,
            ),
        ),
    )

    FN_MAP = {
        "GetAttacker": 0x6F1E16B0,
        "GetRescuer": 0x6F1E4630,
        "GetConstructedStructure": 0x6F1E1D90,
    }

    cases = [
        # (tag, fn, slot4, slot6_rel, slot0_stack, p2c, p38)
        # GetAttacker
        ("Q1-A1-empty-ctx", "GetAttacker", [], 0x12, [], (12, 0x102), (11, 0x101)),
        ("Q1-A2-invalid-reg", "GetAttacker", [0x299999], 0x12, [], (12, 0x102), (11, 0x101)),
        ("Q1-A3-wrong-evt-80213", "GetAttacker", [0x200001], 0x13, [], (12, 0x102), (11, 0x101)),
        ("Q1-A4-wrong-evt-8021c", "GetAttacker", [0x200001], 0x1C, [], (12, 0x102), (11, 0x101)),
        ("Q1-A5-ply-80212-reads-38", "GetAttacker", [0x200001], 0x12, [], (12, 0x102), (11, 0x101)),
        ("Q1-A6-unit-8023e-reads-2c", "GetAttacker", [0x200001], 0x3E, [], (12, 0x102), (11, 0x101)),
        ("Q1-A7-ply-sentinel", "GetAttacker", [0x200001], 0x12, [], (12, 0x102), (0xFFFFFFFF, 0xFFFFFFFF)),
        ("Q1-A8-unit-sentinel", "GetAttacker", [0x200001], 0x3E, [], (0xFFFFFFFF, 0xFFFFFFFF), (11, 0x101)),
        ("Q1-A9-ply-dead-unit", "GetAttacker", [0x200001], 0x12, [], (12, 0x102), (14, 0x104)),
        ("Q1-A10-unit-dead-unit", "GetAttacker", [0x200001], 0x3E, [], (14, 0x104), (11, 0x101)),
        ("Q1-A11-unregistered-agile", "GetAttacker", [0x200001], 0x3E, [], (99, 0x999), (11, 0x101)),
        # GetRescuer
        ("Q1-R1-empty-ctx", "GetRescuer", [], 0x13, [], (12, 0x102), (13, 0x103)),
        ("Q1-R2-wrong-evt-80212", "GetRescuer", [0x200001], 0x12, [], (12, 0x102), (13, 0x103)),
        ("Q1-R3-wrong-evt-8023e", "GetRescuer", [0x200001], 0x3E, [], (12, 0x102), (13, 0x103)),
        ("Q1-R4-ply-80213-reads-38", "GetRescuer", [0x200001], 0x13, [], (12, 0x102), (13, 0x103)),
        ("Q1-R5-unit-8023f-reads-2c", "GetRescuer", [0x200001], 0x3F, [], (12, 0x102), (13, 0x103)),
        ("Q1-R6-ply-sentinel", "GetRescuer", [0x200001], 0x13, [], (12, 0x102), (0xFFFFFFFF, 0xFFFFFFFF)),
        ("Q1-R7-unit-dead", "GetRescuer", [0x200001], 0x3F, [], (14, 0x104), (13, 0x103)),
        # GetConstructedStructure
        ("Q1-C1-empty-slot6", "GetConstructedStructure", [], 0x00, [0x100077], (0, 0), (0, 0)),
        ("Q1-C2-wrong-8021a", "GetConstructedStructure", [0x200001], 0x1A, [0x100077], (0, 0), (0, 0)),
        ("Q1-C3-wrong-8021b", "GetConstructedStructure", [0x200001], 0x1B, [0x100077], (0, 0), (0, 0)),
        ("Q1-C4-ply-8021c-no-slot4", "GetConstructedStructure", [], 0x1C, [0x100077], (0, 0), (0, 0)),
        ("Q1-C5-unit-80241-lifo", "GetConstructedStructure", [], 0x41, [0x100055, 0x100088], (0, 0), (0, 0)),
        ("Q1-C6-80241-empty-slot0", "GetConstructedStructure", [], 0x41, [], (0, 0), (0, 0)),
        ("Q1-C7-8021c-zero-top", "GetConstructedStructure", [], 0x1C, [0x100055, 0], (0, 0), (0, 0)),
    ]

    for tag, fn_name, s4, s6_rel, s0, p2c, p38 in cases:
        set_slot(4, s4)
        set_slot(5, [0x300001])
        set_slot(6, [s6_rel] if s6_rel != 0 else [])
        set_slot(0, s0)
        set_evt_ptrs(p2c, p38)
        got = m.call(FN_MAP[fn_name])[0]
        s4_val = reg_handles.get(s4[-1], 0) if s4 else 0
        s0_top = s0[-1] if s0 else 0
        exp = model_event_reader(fn_name, s4_val, s6_rel, s0_top, p2c, p38, live_model)
        chk(tag, got == exp, f"got=0x{got:x} exp=0x{exp:x}")
        LINES.append(f"  {tag:<28s} {fn_name:<24s} -> 0x{got:08x} (model=0x{exp:08x})")


# ======================================================================
# B 组：Q2 枚举包装两名真字节对拍（ForceEnumAllies / ForceEnumEnemies）
# ======================================================================
def run_q2():
    LINES.append("\n## B 组：Q2 枚举包装两名真字节对拍（ForceEnumAllies / ForceEnumEnemies / ForceEnumPlayers）")
    m = make_machine()
    gs = m.alloc(0x400)
    jass_ctx = m.alloc(0x400)
    m.w32(0x6FBE4238, gs)

    # 私有虚表桩：
    # 0x05000100: Player vt+0x1c -> 返回 '+ply' (0x2b706c79)
    # 0x05000110: BoolExpr vt+0x1c -> 返回 'bExp' (0x62457870)
    # 0x05000120: BoolExpr vt+0x78 -> 过滤回调（读取当前 ctx slot 8，记日志，返回脚本化谓词）
    # 0x05000130: 析构 vt+0x00（空桩，若 refcount 归零触发则报异常）
    for va in (0x05000100, 0x05000110, 0x05000120, 0x05000130):
        m.w(va, b"\x90\x90\x90\x90\xc3")

    ply_vt = m.alloc(0x80)
    m.w32(ply_vt + 0x00, 0x05000130)
    m.w32(ply_vt + 0x1C, 0x05000100)

    flt_vt = m.alloc(0x80)
    m.w32(flt_vt + 0x00, 0x05000130)
    m.w32(flt_vt + 0x1C, 0x05000110)
    m.w32(flt_vt + 0x78, 0x05000120)

    # 16 个玩家对象（0..15）与各自的联盟域根（+0x38 存 ALLIANCE_PASSIVE 位掩码）
    players = []
    alliance_roots = {}
    player_handles = {}
    slot_states = [0] * 16
    passive_masks = [0] * 16
    ptr_to_slot = {}

    for i in range(16):
        p = m.alloc(0x300)
        ar = m.alloc(0x100)
        m.w32(p + 0x00, ply_vt)
        m.w32(p + 0x04, 10)  # refcount=10，防止误销毁并可验平衡
        m.w(p + 0x30, bytes([i]))
        m.w32(p + 0x270, 0)
        players.append(p)
        alliance_roots[p] = ar
        player_handles[0x500000 + i] = p
        ptr_to_slot[p] = i

    # 合成 Force 对象（+0x24 bitmask, +0x38 filter, +0x3c refPlayer, +0x40 count）
    force = m.alloc(0x80)
    force_handles = {0x600001: force}

    # 合成 Filter 对象
    flt_obj = m.alloc(0x40)
    m.w32(flt_obj + 0x00, flt_vt)
    m.w32(flt_obj + 0x04, 10)
    flt_handles = {0x700001: flt_obj}

    # 状态共享给钩子（按记忆 ⑫ 只挂一次钩，通过外部 state dict 切换场景）
    state = {
        "slot8_stack": [],
        "filter_calls": [],
        "filter_pred": None,
        "dtor_calls": 0,
    }

    m.add_func_hook(0x05000100, lambda mm, ab: (0, 0x2B706C79))  # '+ply'
    m.add_func_hook(0x05000110, lambda mm, ab: (0, 0x62457870))  # 'bExp'

    def h_dtor(mm, ab):
        state["dtor_calls"] += 1
        return (0, 0)

    def h_filter_eval(mm, ab):
        top_ptr = state["slot8_stack"][-1] if state["slot8_stack"] else 0
        cand_slot = ptr_to_slot.get(top_ptr, -1)
        state["filter_calls"].append(cand_slot)
        pred = state["filter_pred"]
        return (0, 1 if (pred is None or pred(cand_slot)) else 0)

    m.add_func_hook(0x05000130, h_dtor)
    m.add_func_hook(0x05000120, h_filter_eval)

    # 辅助钩子（核准 ret n：全部对应实测值）
    m.add_func_hook(0x6F1C3200, lambda mm, ab: (0, jass_ctx))
    m.add_func_hook(0x6F1C3330, lambda mm, ab: (1, players[mm.r32(ab)] if mm.r32(ab) < 16 else 0))
    m.add_func_hook(0x6F23DE10, lambda mm, ab: (0, alliance_roots[mm.mu.reg_read(xr.UC_X86_REG_ECX)]))
    # IntStat 读写直接映射到 [ecx] 处 dword（真实 0x6f039860/0x6f039900 是 AGILE 间址读写）
    m.add_func_hook(0x6F039860, lambda mm, ab: (0, mm.r32(mm.mu.reg_read(xr.UC_X86_REG_ECX))))

    def h_set_intstat(mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        mm.w32(ecx, mm.r32(ab))
        return (1, 0)

    m.add_func_hook(0x6F039900, h_set_intstat)
    # IsDerived(ecx=actual, edx=expected) -> 1 iff equal
    m.add_func_hook(
        0x6F02FBF0,
        lambda mm, ab: (
            0,
            1 if mm.mu.reg_read(xr.UC_X86_REG_ECX) == mm.mu.reg_read(xr.UC_X86_REG_EDX) else 0,
        ),
    )

    def h_ctx_push(mm, ab):
        slot_id = mm.r32(ab)
        obj_ptr = mm.r32(ab + 4)
        if slot_id == 8:
            state["slot8_stack"].append(obj_ptr)
        return (3, 0)

    def h_ctx_pop(mm, ab):
        slot_id = mm.r32(ab)
        if slot_id == 8 and state["slot8_stack"]:
            state["slot8_stack"].pop()
        return (2, 0)

    m.add_func_hook(0x6F26B980, h_ctx_push)
    m.add_func_hook(0x6F26B710, h_ctx_pop)
    m.add_func_hook(0x6F1CF750, lambda mm, ab: (0, force_handles.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6F1D03D0, lambda mm, ab: (0, player_handles.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6F1CEC10, lambda mm, ab: (0, flt_handles.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))

    def setup_world(states, masks):
        for i in range(16):
            slot_states[i] = states[i]
            passive_masks[i] = masks[i]
            m.w32(players[i] + 0x270, states[i])
            m.w32(alliance_roots[players[i]] + 0x38, masks[i])

    # 精心设计的非对称联盟盘面：
    # 槽 0 (PLAYING=1): 自位=1, 视 1 为盟友, 视 2 为敌, 视 12(中立) 为盟友
    # 槽 1 (PLAYING=1): 双向盟友(0,1), 视 0 为盟友
    # 槽 2 (PLAYING=1): 单向盟友——2 视 0 为盟友，但 0 不视 2 为盟友！(判方向性的试金石！)
    # 槽 3 (PLAYING=1): 单向逆向——0 视 3 为盟友，但 3 不视 0 为盟友！(判方向性的另一半！)
    # 槽 4 (EMPTY=0):   空槽，虽然 4 视 0 为盟友但必须被跳过且不调 filter！
    # 槽 5 (LEFT=2):    已离开槽（slot_state=2 != 0），视 0 为敌，应参与枚举！
    # 槽 6 (PLAYING=1): 视 0 为敌，自位=0（用于测自身自位=0 时 ForceEnumAllies(P6) 不含 P6、Enemies 含 P6）
    # 槽 7..11:         EMPTY=0
    # 槽 12..15 (中立): 设为 PLAYING=1 且全盟友 (0xFFFF)，证实 0..11 循环绝不枚举中立槽！
    w_states = [1, 1, 1, 1, 0, 2, 1, 0, 0, 0, 0, 0, 1, 1, 1, 1]
    w_masks = [
        (1 << 0) | (1 << 1) | (1 << 3) | (1 << 12),  # P0 -> {0,1,3,12} (注意 0 视 3 为盟，不视 2 为盟)
        (1 << 0) | (1 << 1),                          # P1 -> {0,1}
        (1 << 0) | (1 << 2),                          # P2 -> {0,2} (单向: P2 视 P0 为盟！)
        (1 << 3) | (1 << 12),                         # P3 -> {3,12} (P3 不视 P0 为盟！)
        0xFFFF,                                       # P4 (EMPTY)
        (1 << 5),                                     # P5 (LEFT) -> 仅自己
        0,                                            # P6 -> 无自位！
        0, 0, 0, 0, 0,
        0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF,               # P12..15 (中立)
    ]
    setup_world(w_states, w_masks)

    def run_case(tag, fn_va, mode_name, fh, ph, flth, pred, init_mask=0xBEEF):
        m.w32(force + 0x24, init_mask)
        m.w32(force + 0x40, 99)
        m.w32(force + 0x3C, 0)
        state["slot8_stack"].clear()
        state["filter_calls"].clear()
        state["filter_pred"] = pred
        ref_slot = (ph - 0x500000) if ph in player_handles else None
        rc_before = m.r32(players[ref_slot] + 0x04) if ref_slot is not None else None

        if mode_name == "players":
            m.call(fn_va, (fh, flth))
        else:
            m.call(fn_va, (fh, ph, flth))

        got_mask = m.r32(force + 0x24)
        got_cnt = m.r32(force + 0x40)
        got_3c = m.r32(force + 0x3C)
        got_calls = list(state["filter_calls"])
        stack_balanced = len(state["slot8_stack"]) == 0
        rc_after = m.r32(players[ref_slot] + 0x04) if ref_slot is not None else None

        exp_mask, exp_cnt, exp_calls = model_force_enum(
            mode_name,
            fh in force_handles,
            ref_slot,
            init_mask,
            w_states,
            w_masks,
            pred if flth in flt_handles else None,
        )
        # 注意：当早退（force无效或player无效）时 [force+0x40] 保留初值 99，不重置为 0
        early_exit = (fh not in force_handles) or (mode_name != "players" and ref_slot is None)
        exp_cnt_chk = 99 if early_exit else exp_cnt
        ok = (
            got_mask == exp_mask
            and got_cnt == exp_cnt_chk
            and got_calls == exp_calls
            and got_3c == 0
            and stack_balanced
            and rc_before == rc_after
            and state["dtor_calls"] == 0
        )
        chk(
            tag,
            ok,
            f"mask=0x{got_mask:x}/0x{exp_mask:x} cnt={got_cnt}/{exp_cnt_chk} "
            f"calls={got_calls}/{exp_calls} 3c=0x{got_3c:x} bal={stack_balanced} rc={rc_before}->{rc_after}",
        )
        LINES.append(
            f"  {tag:<30s} mask=0x{got_mask:04x} cnt={got_cnt} calls={got_calls} [+0x3c]=0x{got_3c:x}"
        )

    # 非对称联盟 + null filter
    run_case("Q2-Allies-P0-nullflt", 0x6F1E0D10, "allies", 0x600001, 0x500000, 0, None)
    run_case("Q2-Enemies-P0-nullflt", 0x6F1E0D50, "enemies", 0x600001, 0x500000, 0, None)
    # 自身自位=0 验证（P6）
    run_case("Q2-Allies-P6-noselfbit", 0x6F1E0D10, "allies", 0x600001, 0x500006, 0, None)
    run_case("Q2-Enemies-P6-noselfbit", 0x6F1E0D50, "enemies", 0x600001, 0x500006, 0, None)
    # 中立参照玩家 P12：枚举 0..11 中对 bit 12 置位的（P0, P3）
    run_case("Q2-Allies-P12-neutralref", 0x6F1E0D10, "allies", 0x600001, 0x50000C, 0, None)
    run_case("Q2-Enemies-P12-neutralref", 0x6F1E0D50, "enemies", 0x600001, 0x50000C, 0, None)
    # filter 先行顺序与过滤（即便不是盟友/敌人，全部非空 0..11 槽 [0,1,2,3,5,6] 均触发 filter！）
    run_case("Q2-Allies-P0-flt-even", 0x6F1E0D10, "allies", 0x600001, 0x500000, 0x700001, lambda s: (s % 2) == 0)
    run_case("Q2-Enemies-P0-flt-odd", 0x6F1E0D50, "enemies", 0x600001, 0x500000, 0x700001, lambda s: (s % 2) == 1)
    run_case("Q2-Allies-P0-flt-false", 0x6F1E0D10, "allies", 0x600001, 0x500000, 0x700001, lambda s: False)
    # null / 无效句柄早退（不清空 force 原有掩码、不调用 filter）
    run_case("Q2-Allies-null-player", 0x6F1E0D10, "allies", 0x600001, 0, 0x700001, lambda s: True, init_mask=0x00A5)
    run_case("Q2-Enemies-null-player", 0x6F1E0D50, "enemies", 0x600001, 0, 0x700001, lambda s: True, init_mask=0x005A)
    run_case("Q2-Allies-null-force", 0x6F1E0D10, "allies", 0, 0x500000, 0x700001, lambda s: True, init_mask=0x0033)
    run_case("Q2-Enemies-null-force", 0x6F1E0D50, "enemies", 0, 0x500000, 0x700001, lambda s: True, init_mask=0x0033)
    # 对照 ForceEnumPlayers (mode=0)
    run_case("Q2-Players-ref-nullflt", 0x6F1E0D90, "players", 0x600001, 0, 0, None)
    run_case("Q2-Players-ref-flt-lt4", 0x6F1E0D90, "players", 0x600001, 0, 0x700001, lambda s: s < 4)


# ======================================================================
# C 组：Q3 水面两名真字节对拍（SetWaterBaseColor / SetWaterDeforms ＋ FUN_6f72f790 门控）
# ======================================================================
def run_q3():
    LINES.append("\n## C 组：Q3 水面两名真字节对拍（SetWaterBaseColor / SetWaterDeforms ＋ +0x73c 消费门）")
    m = make_machine()
    terrain = m.alloc(0x2300)
    m.w32(0x6FBEE158, terrain)
    # 先验证初始哨兵值被真实写覆写
    m.w32(terrain + 0x324, 0xDEADBEEF)
    m.w32(terrain + 0x73C, 0xCAFEBABE)

    # SetWaterBaseColor 10 组边界向量（含无钳位 >255 和负数截断 &0xFF）
    color_cases = [
        ("Q3-COL-white", 255, 255, 255, 255),
        ("Q3-COL-black0", 0, 0, 0, 0),
        ("Q3-COL-distinct", 0x12, 0x34, 0x56, 0x78),
        ("Q3-COL-red-only", 255, 0, 0, 128),
        ("Q3-COL-blue-only", 0, 0, 255, 64),
        ("Q3-COL-over255-wrap", 256, 257, 513, 258),
        ("Q3-COL-neg-wrap", -1, -2, -3, -4),
        ("Q3-COL-highbits-zero", 0x100, 0x200, 0x300, 0x400),
        ("Q3-COL-mixed-neg", 0x11223344, -128, 300, 0x800000AB),
        ("Q3-COL-default-back", 0xFF, 0xFF, 0xFF, 0xFF),
    ]
    for tag, r, g, b, a in color_cases:
        m.call(0x6F1F7D60, (u32(r), u32(g), u32(b), u32(a)))
        got = m.r32(terrain + 0x324)
        exp = model_pack_water_base_color(r, g, b, a)
        bs = m.r(terrain + 0x324, 4)
        exp_bs = bytes([b & 0xFF, g & 0xFF, r & 0xFF, a & 0xFF])
        chk(tag, got == exp and bs == exp_bs, f"got=0x{got:08x} exp=0x{exp:08x} bytes={bs.hex()}")
        LINES.append(f"  {tag:<24s} ({r},{g},{b},{a}) -> 0x{got:08x} bytes=[B,G,R,A]={bs.hex()}")

    # SetWaterDeforms 6 组向量（验证原样写 dword 不归一化）
    deform_cases = [
        ("Q3-DEF-false0", 0),
        ("Q3-DEF-true1", 1),
        ("Q3-DEF-42", 42),
        ("Q3-DEF-neg1", 0xFFFFFFFF),
        ("Q3-DEF-0x100", 0x100),
        ("Q3-DEF-back0", 0),
    ]
    for tag, val in deform_cases:
        m.call(0x6F1F7DA0, (val,))
        got = m.r32(terrain + 0x73C)
        chk(tag, got == val, f"got=0x{got:08x} exp=0x{val:08x}")
        LINES.append(f"  {tag:<24s} val=0x{val:08x} -> [CTerrain+0x73c]=0x{got:08x}")

    # 验证下游 FUN_6f72f790 真实读取 [CTerrain+0x73c] 控制水顶点是否叠加形变高度
    # 合成 1 顶点水块 + 合成层表 + 合成形变管理器（活数 +0x1c = 1）
    slot_rec = m.alloc(0x40)
    src_pos = m.alloc(0x20)
    src_uv = m.alloc(0x20)
    dst_pos = m.alloc(0x20)
    dst_uv = m.alloc(0x20)
    layer_arr = m.alloc(0x200)
    tex_arr = m.alloc(0x20)
    deform_mgr = m.alloc(0x40)
    out_tex = m.alloc(0x10)

    m.w32(slot_rec + 0x04, 1)          # n_verts = 1
    m.w32(slot_rec + 0x08, src_pos)
    m.w32(slot_rec + 0x18, src_uv)
    m.wf(src_pos + 0x00, 64.0)         # x
    m.wf(src_pos + 0x04, 64.0)         # y
    m.wf(src_pos + 0x08, 10.0)         # base z = 10.0
    m.wf(src_uv + 0x00, 0.25)
    m.wf(src_uv + 0x04, 0.50)

    m.w32(terrain + 0xB4, 15)          # cols = 15 (cols+1 = 16)
    m.w32(terrain + 0x310, layer_arr)
    m.wf(layer_arr + 0x15C, 0.125)     # u_off
    m.wf(layer_arr + 0x160, 0.25)      # v_off
    m.wf(layer_arr + 0x164, 2.5)       # water_z_osc = +2.5 -> 未形变时 z = 10.0 + 2.5 = 12.5
    m.w32(layer_arr + 0x144, tex_arr)
    m.w32(layer_arr + 0x178, 0)
    m.w32(tex_arr + 0x00, 0x12345678)
    m.w32(terrain + 0x748, dst_pos)
    m.w32(terrain + 0x758, dst_uv)
    m.w32(deform_mgr + 0x1C, 1)        # live_deform_count = 1

    # 写一小段真实 x87 机器码给 0x6f727660 桩返回 +7.5f（d9 05 <const_va>; c2 08 00）
    const_7_5_va = 0x05000200
    m.wf(const_7_5_va, 7.5)
    stub_sample_va = 0x05000210
    m.w(stub_sample_va, b"\xd9\x05" + struct.pack("<I", const_7_5_va) + b"\xc2\x08\x00")

    sample_hits = [0]
    m.add_func_hook(0x6F727FA0, lambda mm, ab: (2, slot_rec))
    m.add_func_hook(0x6F0E0490, lambda mm, ab: (1, 0))
    m.add_func_hook(0x6F0E0380, lambda mm, ab: (1, 0))
    m.add_func_hook(0x6F725CA0, lambda mm, ab: (1, deform_mgr))
    m.add_func_hook(0x6F7231A0, lambda mm, ab: (1, 0x11))  # key=17 -> row=1, col=1

    def h_sample_site(mm):
        sample_hits[0] += 1
        mm.mu.reg_write(xr.UC_X86_REG_EIP, stub_sample_va)

    m.add_site_hook(0x6F727660, h_sample_site)

    for tag, flag_val, exp_z, exp_hits in [
        ("Q3-GATE-flag0-skip", 0, 12.5, 0),
        ("Q3-GATE-flag1-apply", 1, 20.0, 1),
        ("Q3-GATE-flag42-apply", 42, 20.0, 1),
    ]:
        sample_hits[0] = 0
        m.wf(dst_pos + 0x08, -999.0)
        m.call(0x6F1F7DA0, (flag_val,))
        m.call(0x6F72F790, (0, 0, out_tex), ecx=terrain)
        got_z = m.rf(dst_pos + 0x08)
        got_tex = m.r32(out_tex)
        chk(
            tag,
            got_z == exp_z and sample_hits[0] == exp_hits and got_tex == 0x12345678,
            f"z={got_z}/{exp_z} hits={sample_hits[0]}/{exp_hits} tex=0x{got_tex:x}",
        )
        LINES.append(f"  {tag:<24s} SetWaterDeforms({flag_val}) -> water_z={got_z:.1f} deform_samples={sample_hits[0]}")


# ======================================================================
# D 组：Q4 真字节验证（StringHash@0x6f1f8470 ＋ Storm.dll!#590；S2I@0x6f1f33c0）
# ======================================================================
def run_q4():
    LINES.append("\n## D 组：Q4 真字节验证（StringHash@0x6f1f8470 ＋ Storm!#590；S2I@0x6f1f33c0）")
    # 独立 Storm.dll Machine 真跑 #590 @ 0x1503aad0
    ms = Machine(STORM_DLL_PATH)
    ms.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
    ms.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    ms.mu.mem_map(0, 0x1000)
    ms.add_func_hook(0x1504998D, lambda mm, ab: (0, mm.mu.reg_read(xr.UC_X86_REG_EAX)))
    storm_buf = ms.alloc(0x800)

    def run_storm590_real(text_bytes):
        ms.w(storm_buf, text_bytes + b"\x00")
        return u32(ms.call(0x1503AAD0, (storm_buf,))[0])

    m = make_machine()
    jstr_map = {}
    str_pool = m.alloc(0x2000)
    cursor = [str_pool]

    def alloc_jstr(hid, s):
        if s is None:
            jstr_map[hid] = 0
            return
        bs = s.encode("latin1") + b"\x00"
        va = cursor[0]
        m.w(va, bs)
        cursor[0] += (len(bs) + 15) & ~15
        jstr_map[hid] = va

    m.add_func_hook(0x6F0516F0, lambda mm, ab: (0, jstr_map.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))

    def h_storm590_import(mm, ab):
        ptr = mm.r32(ab)
        # 读 C 字符串交给 Storm.dll 真体执行
        raw = bytearray()
        p = ptr
        while True:
            b = mm.r(p, 1)[0]
            if b == 0:
                break
            raw.append(b)
            p += 1
        return (1, run_storm590_real(bytes(raw)))

    def h_atoi_import(mm, ab):
        ptr = mm.r32(ab)
        raw = bytearray()
        p = ptr
        while True:
            b = mm.r(p, 1)[0]
            if b == 0:
                break
            raw.append(b)
            p += 1
        s = raw.decode("latin1").lstrip(" \t\r\n\v\f")
        sign = 1
        if s.startswith("-"):
            sign = -1
            s = s[1:]
        elif s.startswith("+"):
            s = s[1:]
        num = 0
        for ch in s:
            if "0" <= ch <= "9":
                num = num * 10 + (ord(ch) - 48)
            else:
                break
        return (0, u32(sign * num))

    m.set_import(("Storm.dll", "#590"), h_storm590_import)
    m.set_import(("MSVCR120.dll", "atoi"), h_atoi_import)

    # StringHash @ 0x6f1f8470
    sh_cases = [
        ("Q4-SH-null", 1, None),
        ("Q4-SH-empty", 2, ""),
        ("Q4-SH-a", 3, "a"),
        ("Q4-SH-A", 4, "A"),
        ("Q4-SH-path-fwd", 5, "a/b/c"),
        ("Q4-SH-path-back", 6, "A\\B\\C"),
    ]
    for tag, hid, s in sh_cases:
        alloc_jstr(hid, s)
        got = u32(m.call(0x6F1F8470, (hid,))[0])
        exp = model_jenkins_lookup2_storm590(s)
        chk(tag, got == exp, f"got=0x{got:08x} exp=0x{exp:08x}")
        LINES.append(f"  {tag:<24s} StringHash({s!r}) -> 0x{got:08x} (model=0x{exp:08x})")

    # S2I @ 0x6f1f33c0
    s2i_cases = [
        ("Q4-S2I-null", 11, None, 0),
        ("Q4-S2I-empty", 12, "", 0),
        ("Q4-S2I-pos", 13, "12345", 12345),
        ("Q4-S2I-neg", 14, "-42", -42),
        ("Q4-S2I-space-trail", 15, "  +77abc", 77),
        ("Q4-S2I-nonnum", 16, "xyz", 0),
    ]
    for tag, hid, s, exp in s2i_cases:
        alloc_jstr(hid, s)
        got = i32(m.call(0x6F1F33C0, (hid,))[0])
        chk(tag, got == exp, f"got={got} exp={exp}")
        LINES.append(f"  {tag:<24s} S2I({s!r}) -> {got} (exp={exp})")


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    game_sha = sha_file(GAME_DLL_PATH)
    storm_sha = sha_file(STORM_DLL_PATH)
    uc_sha = sha_file(os.path.join(HERE, "uc_emu32.py"))
    chk("id_game_sha256", game_sha == EXPECTED_GAME_SHA256, game_sha)
    chk("id_storm_sha256", storm_sha == EXPECTED_STORM_SHA256, storm_sha)

    run_q1()
    run_q2()
    run_q3()
    run_q4()

    passed = sum(1 for _, ok, _ in CHECKS if ok)
    failed = len(CHECKS) - passed
    header = [
        "# E-0328 增补（U-M9/U-M11/Q4）＋ E-0314 增补（水面两名）uc_emu32 真字节对拍摘要",
        f"Game.dll sha256: {game_sha}",
        f"Storm.dll sha256: {storm_sha}",
        f"uc_emu32.py sha256: {uc_sha} (unicorn {unicorn.__version__})",
        "替身清单（仅边界句柄/容器表/导入，不替代被测算式；argc 均经真实体 ret n 核验）：",
        "  A组: 0x6f1c3200(0) 取合成 jass_ctx；0x6f1cf390(0)/0x6f1d0a10(0) 合成事件句柄查表；0x6f037350(0) 合成 AGILE 表",
        "  B组: 0x6f1c3200(0)/0x6f1c3330(1)/0x6f23de10(0)/0x6f039860(0)/0x6f039900(1)/0x6f02fbf0(0)/0x6f26b980(3)/0x6f26b710(2)/0x6f1cf750(0)/0x6f1d03d0(0)/0x6f1cec10(0)",
        "  C组: FUN_6f72f790 门控测例仅桩 0x6f727fa0(2)/0x6f0e0490(1)/0x6f0e0380(1)/0x6f725ca0(1)/0x6f7231a0(1) 与 x87 返回 +7.5f 桩 0x6f727660(2)",
        "  D组: 0x6f0516f0(0) 合成 JASS 串表；Storm.dll!#590 转由独立 Storm.dll Machine 真字节执行 0x1503aad0；MSVCR120.dll!atoi(0)",
        f"## 自检结果: PASS={passed}/{len(CHECKS)} FAIL={failed}",
    ]
    for tag, ok, detail in CHECKS:
        if not ok:
            header.append(f"  [FAIL] {tag}: {detail}")
    text = "\n".join(header + LINES) + "\n"
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print(f"probe_e0328_e0314_remain7_emu: PASS={passed}/{len(CHECKS)} FAIL={failed} sha256={digest}")
    for tag, ok, detail in CHECKS:
        if not ok:
            print(f"  FAIL {tag}: {detail}")

    if "--write" in argv:
        if failed:
            print(f"REFUSED --write: 自检失败 {failed} 项，摘要未写入")
            return 2
        with open(SUMMARY_OUT, "wb") as f:
            f.write((text + f"# probe_output_sha256={digest}\n").encode("utf-8"))
        print(f"WROTE {SUMMARY_OUT}")
    if "--check" in argv:
        if not os.path.exists(SUMMARY_OUT):
            print("DOUBLE-RUN: MISSING")
            return 3
        old = open(SUMMARY_OUT, "r", encoding="utf-8").read().split("# probe_output_sha256=")[-1].strip()
        same = (old == digest)
        print(f"DOUBLE-RUN: {'ALL-MATCH' if same else 'MISMATCH'}")
        if not same:
            return 3
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
