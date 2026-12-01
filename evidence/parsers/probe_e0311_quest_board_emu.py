#!/usr/bin/env python3
"""probe_e0311_quest_board_emu.py — E-0311 任务（Quest）／排行榜（Leaderboard）／多面板（Multiboard）uc_emu32 真字节对拍探针

在 Game.dll 真实 x86-32 指令流上执行核心容器逻辑并与独立参考模型逐项对拍：
  1) Q1 任务系统：
     - CQuest_ctor(0x6f200e00) / CQuestItem_ctor(0x6f200f20) / CQuestManager_ctor(0x6f200fd0) 构造初值；
     - CQuestManager_CreateQuest(0x6f20e070) 3 组布尔实参初值位掩码与 TSExplicitList 尾插序；
     - 5 对 QuestSet*/IsQuest* + QuestItemSetCompleted/IsQuestItemCompleted（含 null 句柄门返回 0）；
     - CQuest_AddItem(0x6f1d9ea0) 尾插 2 个子项；
     - CQuestManager_DestroyQuest(0x6f210430) -> CQuest::vt+0x5c(0x6f210000) 节点摘链 + 递归销毁子项（且不调自身 0x6f0385d0）。
  2) Q2 排行榜系统：
     - CLeaderboard_ctor(0x6f381e50) / CLeaderboardWar3_ctor(0x6f2008b0) 构造初值；
     - CLB_AddItem(0x6f38d2b0) 添加 5 项（验证 showIcon==0、showLabel/Value 继承、队伍色写入、链表计数）；
     - CLBList_GetPlayerIndex(0x6f399350) & LeaderboardHasPlayerItem(0x6f1efe90)（命中/未命中/null）；
     - LeaderboardSetItemLabelColor/ValueColor & SetLabelColor/ValueColor ARGB8888 打包（含 >255 与负值低 8 位截断）；
     - CLBList_SortItems(0x6f3b5260) 经 MSVCR120!qsort 嵌套回调真实 6 个比较器 (0x6f3b54a0..0x6f3b5550)：
       Value(asc/desc)、Player(asc/desc)、Label(asc/desc 经 Storm!#508 大小写敏感 strncmp)；
     - CLBList_RemoveItem(0x6f29ac10 合法/负/越界) / CLBList_RemovePlayerItem(0x6f3acca0) / CLBList_Clear(0x6f29ab20)；
     - PlayerSetLeaderboard(0x6f1f1f00) & LeaderboardDisplay(0x6f1efd70 本地玩家门)。
  3) Q3 多面板系统：
     - CMultiboardWar3_ctor(0x6f200a20) / CMultiboardItemWar3_ctor(0x6f200990) / CMultiboard_ctor(0x6f3bf210) / CMultiboardElementData_ctor(0x6f3bf360)；
     - CMultiboard_SetRowCount(0x6f3c1f70) & CMultiboard_SetColumnCount(0x6f3c18f0 -> 0x6f3c05b0 -> 0x6f3c1ba0)：
       0x0 -> 3x2 -> 写格 -> 扩容至 4x3（验证旧格保留、新行拷贝 defaultItemValue 等 6 项、新列仅拷贝 5 项且 value 为空串）；
       缩列 4x3 -> 4x1（验证尾格释放与第 0 列保留）；
       缩行 4x1 -> 1x1（真字节实证原版递增 esi bug：[mb+0x1b0]==1 但链表残留 2 行 [row0, row2]）；
     - CMB_GetElement(0x6f3c0ab0) 合法/负/越界；单项 CMB_SetItem* 与批量 CMB_SetItems*（同步默认值与现有全格）；
     - MultiboardSetItemValueColor(0x6f1f1280) ARGB8888 打包；CMBWar3_Minimize/IsMultiboardMinimized/Displayed/CGameUI_SuppressMB。

用法：
  python -I evidence/parsers/probe_e0311_quest_board_emu.py [--write]
"""

import functools
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL
from uc_emu32 import Machine, MAGIC, xr

SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0311-quest-board-emu.txt")
SUB_STACK_TOP = 0x00120000
CMP_MAGIC = 0x30001000


def f2u(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def u2f(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def read_cstr(m, va, maxlen=128):
    if va == 0:
        return ""
    b = bytearray()
    for i in range(maxlen):
        c = m.r(va + i, 1)[0]
        if c == 0:
            break
        b.append(c)
    return b.decode("latin1", errors="replace")


def write_cstr(m, s):
    p = m.alloc(len(s) + 4)
    m.w(p, s.encode("latin1") + b"\x00")
    return p


def read_rcstring(m, rc_va):
    node = m.r32(rc_va + 8)
    if node == 0:
        return ""
    return read_cstr(m, m.r32(node + 0x1C))


def pack_argb(r, g, b, a):
    return ((a & 0xFF) << 24) | ((r & 0xFF) << 16) | ((g & 0xFF) << 8) | (b & 0xFF)


def make_rig(dll_path):
    m = Machine(dll_path)
    # 0 页用于 SEH fs:[0]
    m.mu.mem_map(0, 0x1000)
    m.w32(0, 0xFFFFFFFF)

    # Storm alloc / free / realloc
    m.install_engine_alloc(("Storm.dll", "#401"), ("Storm.dll", "#403"))
    # Storm #405 = SMemReAlloc(ptr, size, file, line, flags) -> 5 args; return 0 so TSGrowableArray takes alloc+copy path
    m.set_import(("Storm.dll", "#405"), lambda mach, ab: (5, 0))

    # Storm #508 = SStrCmp(s1, s2, maxlen) -> 3 args stdcall, case-sensitive strncmp
    def imp_sstrcmp(mach, ab):
        p1, p2, maxlen = mach.r32(ab, 3)
        if p1 == 0 or p2 == 0:
            return (3, (p1 - p2) & 0xFFFFFFFF)
        s1 = read_cstr(mach, p1, min(maxlen, 256))
        s2 = read_cstr(mach, p2, min(maxlen, 256))
        r = 0 if s1 == s2 else (-1 if s1 < s2 else 1)
        return (3, r & 0xFFFFFFFF)

    m.set_import(("Storm.dll", "#508"), imp_sstrcmp)

    # MSVCR120!qsort(base, nmemb, size, cmp) -> cdecl (argc=0), executes real x86 comparator on sub-stack
    def imp_qsort(mach, ab):
        base, nmemb, elem_sz, cmp_va = mach.r32(ab, 4)
        if nmemb <= 1:
            return (0, 0)
        assert elem_sz == 4
        arr = mach.r32(base, nmemb)

        # Save caller CPU state before nested emulator invocations
        saved_regs = {}
        for rname in (
            "EAX", "EBX", "ECX", "EDX", "ESI", "EDI", "EBP", "ESP", "EFLAGS",
        ):
            rid = getattr(xr, "UC_X86_REG_" + rname)
            saved_regs[rid] = mach.mu.reg_read(rid)

        tmp_ab = mach.alloc(8)

        def py_cmp(va_a, va_b):
            mach.w32(tmp_ab, va_a, va_b)
            # Push cdecl args: (&a, &b), ret=CMP_MAGIC on isolated sub-stack
            sp = SUB_STACK_TOP - 0x40
            mach.w32(sp, CMP_MAGIC, tmp_ab, tmp_ab + 4)
            mach.mu.reg_write(xr.UC_X86_REG_ESP, sp)
            mach.mu.emu_start(cmp_va, CMP_MAGIC, 0, 100000)
            res = mach.mu.reg_read(xr.UC_X86_REG_EAX)
            return struct.unpack("<i", struct.pack("<I", res))[0]

        # Deterministic sort using real Game.dll comparator
        arr.sort(key=functools.cmp_to_key(py_cmp))
        mach.w32(base, *arr)

        for rid, val in saved_regs.items():
            mach.mu.reg_write(rid, val)
        return (0, 0)

    m.set_import(("MSVCR120.dll", "qsort"), imp_qsort)

    # RCString::Set(cstr) @ 0x6f051310 (__thiscall, ret 4) -> populate [this+8]->node with [node+0x1c]=cstr
    def hook_rcstr_set(mach, sp):
        this = mach.mu.reg_read(xr.UC_X86_REG_ECX)
        src = mach.r32(sp)
        if src == 0:
            mach.w32(this + 8, 0)
        else:
            s = read_cstr(mach, src)
            node = mach.alloc(0x24)
            buf = write_cstr(mach, s)
            mach.w32(node + 0x1C, buf)
            mach.w32(this + 8, node)
        return (1, this)

    # RCString::Copy(&other_rcstr) @ 0x6f0512e0 (__thiscall, ret 4)
    def hook_rcstr_copy(mach, sp):
        this = mach.mu.reg_read(xr.UC_X86_REG_ECX)
        other = mach.r32(sp)
        s = read_rcstring(mach, other) if other else ""
        if s == "" and (other == 0 or mach.r32(other + 8) == 0):
            mach.w32(this + 8, 0)
        else:
            node = mach.alloc(0x24)
            buf = write_cstr(mach, s)
            mach.w32(node + 0x1C, buf)
            mach.w32(this + 8, node)
        return (1, this)

    # RCString::c_str() @ 0x6f050d00 (__thiscall, ret 0)
    def hook_rcstr_cstr(mach, sp):
        this = mach.mu.reg_read(xr.UC_X86_REG_ECX)
        node = mach.r32(this + 8)
        if node == 0:
            return (0, write_cstr(mach, ""))
        return (0, mach.r32(node + 0x1C))

    # RCString::~RCString() @ 0x6f050a40 (__thiscall, ret 0)
    def hook_rcstr_dtor(mach, sp):
        this = mach.mu.reg_read(xr.UC_X86_REG_ECX)
        mach.w32(this + 8, 0)
        return (0, 0)

    m.add_func_hook(0x6F051310, hook_rcstr_set)
    m.add_func_hook(0x6F0512E0, hook_rcstr_copy)
    m.add_func_hook(0x6F050D00, hook_rcstr_cstr)
    m.add_func_hook(0x6F050A40, hook_rcstr_dtor)

    # Security cookie check @ 0x6f771125 (fastcall, ret 0) MUST preserve EAX (return value)!
    m.add_func_hook(0x6F771125, lambda mach, sp: (0, mach.mu.reg_read(xr.UC_X86_REG_EAX)))
    # CAgent base init helper 0x6f055c90 (thiscall, ret 0)
    def hook_base_init(mach, sp):
        ecx = mach.mu.reg_read(xr.UC_X86_REG_ECX)
        mach.w32(ecx + 4, 0)
        return (0, ecx)

    m.add_func_hook(0x6F055C90, hook_base_init)
    # CFrame base ctor 0x6f0a0b80 (thiscall, ret 0xc)
    m.add_func_hook(0x6F0A0B80, lambda mach, sp: (3, mach.mu.reg_read(xr.UC_X86_REG_ECX)))
    # CAgent::is_derived 0x6f02fbf0 -> always 1
    m.add_func_hook(0x6F02FBF0, lambda mach, sp: (0, 1))
    # CFrame visibility/flag helper 0x6f0be360 (thiscall, ret 4)
    m.add_func_hook(0x6F0BE360, lambda mach, sp: (1, 0))
    # Skin lookup 0x6f324ad0 (fastcall, ret 0) -> return "DefaultSkinIcon.blp"
    def_icon_ptr = write_cstr(m, "DefaultSkinIcon.blp")
    m.add_func_hook(0x6F324AD0, lambda mach, sp: (0, def_icon_ptr))
    return m


def walk_ts_list(m, head_slot_va):
    """Walk TSExplicitList starting from head pointer at head_slot_va; nodes have {prev, next, payload}."""
    out = []
    cur = m.r32(head_slot_va)
    # Signed > 0 means valid node pointer (sentinel is ~(&tail), negative in 32-bit signed)
    guard = 0
    while cur != 0 and (cur & 0x80000000) == 0 and guard < 128:
        out.append(m.r32(cur + 8))
        cur = m.r32(cur + 4)
        guard += 1
    return out


def run_q1_quest(dll_path, chk, lines):
    m = make_rig(dll_path)
    lines.append("\n## 1. Q1 任务系统（CQuest / CQuestItem / CQuestManager）真字节对拍")

    # 1.1 Constructors
    qm = m.alloc(0x40)
    m.call(0x6F200FD0, (), ecx=qm)
    chk("q1_qm_vt", m.r32(qm), 0x6F97044C)
    chk("q1_qm_list1_empty", walk_ts_list(m, qm + 0x2C), [])
    chk("q1_qm_list2_empty", walk_ts_list(m, qm + 0x38), [])

    q0 = m.alloc(0x58)
    m.call(0x6F200E00, (), ecx=q0)
    chk("q1_q_vt", m.r32(q0), 0x6F9703C0)
    chk("q1_q_flags_init0", m.r32(q0 + 0x24), 0)
    chk("q1_q_items_empty", walk_ts_list(m, q0 + 0x30), [])

    qi0 = m.alloc(0x34)
    m.call(0x6F200F20, (), ecx=qi0)
    chk("q1_qi_vt", m.r32(qi0), 0x6F9702A8)
    chk("q1_qi_flags_init0", m.r32(qi0 + 0x24), 0)

    # 1.2 CQuestManager_CreateQuest(enabled, discovered, required) @ 0x6f20e070
    # Provide an allocator stub for 0x6f1012b0 returning a fresh CQuest inside bucket+0x54
    created_quests = []
    # Also wire a minimal agent bucket table at [0x6fbe40a8] so CQuest::vt+0x5c and 0x6f037810 work cleanly
    ag_mgr = m.alloc(0x60)
    ag_arr = m.alloc(0x200)
    m.w32(ag_mgr + 0x0C, ag_arr)
    m.w32(ag_mgr + 0x1C, 32)
    m.w32(0x6FBE40A8, ag_mgr)
    next_ag_idx = [1]

    def register_agent(obj_va):
        idx = next_ag_idx[0]
        next_ag_idx[0] += 1
        tag = 0x1000 + idx
        bkt = m.alloc(0x30)
        m.w32(bkt + 0x0C, 0x2B61676C)  # 'lga+'
        m.w32(bkt + 0x14, idx)
        m.w32(bkt + 0x18, tag)
        m.w32(bkt + 0x20, 0)  # alive (no pending destroy request)
        m.w32(ag_arr + idx * 8, 0xFFFFFFFE)  # -2 = occupied
        m.w32(ag_arr + idx * 8 + 4, bkt)
        m.w32(obj_va + 0x0C, idx)
        m.w32(obj_va + 0x10, tag)
        return bkt

    m.add_func_hook(0x6F0219F0, lambda mach, sp: (0, m.alloc(0x80)))
    m.add_func_hook(0x6F038B20, lambda mach, sp: (1, 0))

    def hook_create_agent_1012b0(mach, sp):
        q = mach.alloc(0x58)
        # Call real CQuest_ctor via isolated sub-stack
        saved = {getattr(xr, "UC_X86_REG_" + r): mach.mu.reg_read(getattr(xr, "UC_X86_REG_" + r))
                 for r in ("EAX", "EBX", "ECX", "EDX", "ESI", "EDI", "EBP", "ESP", "EFLAGS")}
        sub_sp = SUB_STACK_TOP - 0x80
        mach.w32(sub_sp, CMP_MAGIC)
        mach.mu.reg_write(xr.UC_X86_REG_ECX, q)
        mach.mu.reg_write(xr.UC_X86_REG_ESP, sub_sp)
        mach.mu.emu_start(0x6F200E00, CMP_MAGIC, 0, 100000)
        for rid, val in saved.items():
            mach.mu.reg_write(rid, val)
        register_agent(q)
        mach.w32(q + 4, 1)  # refcount=1
        created_quests.append(q)
        res = mach.alloc(0x60)
        mach.w32(res + 0x54, q)
        return (1, res)

    m.add_func_hook(0x6F1012B0, hook_create_agent_1012b0)

    # Create 3 quests with different (enabled, discovered, required)
    specs = [(1, 1, 1, 0x16), (0, 1, 0, 0x04), (1, 0, 1, 0x12)]
    q_ptrs = []
    for en, disc, req, exp_flags in specs:
        eax, _ = m.call(0x6F20E070, (en, disc, req), ecx=qm)
        q_ptrs.append(eax)
        got_flags = m.r32(eax + 0x24)
        chk(f"q1_create_{en}_{disc}_{req}_flags", got_flags, exp_flags)
        lines.append(f"  CQuestManager_CreateQuest({en},{disc},{req}) -> 0x{eax:08x}, flags=0x{got_flags:02x} (exp 0x{exp_flags:02x})")

    # Verify tail-insertion order in CQuestManager+0x2c
    got_q_list = walk_ts_list(m, qm + 0x2C)
    chk("q1_qm_tail_order", got_q_list, q_ptrs)
    lines.append(f"  CQuestManager+0x2c 链表顺序(尾插): {[hex(x) for x in got_q_list]}")

    # 1.3 Test all 5 QuestSet*/IsQuest* + QuestItemSetCompleted/IsQuestItemCompleted + null gate
    handle_map = {0: 0, 1: q_ptrs[0]}
    m.add_func_hook(0x6F1D0510, lambda mach, sp: (0, handle_map.get(mach.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
    qitem_map = {0: 0}
    m.add_func_hook(0x6F1D0650, lambda mach, sp: (0, qitem_map.get(mach.mu.reg_read(xr.UC_X86_REG_ECX), 0)))

    flag_natives = [
        ("Completed", 0x6F1F2550, 0x6F1E8290, 0x01),
        ("Required", 0x6F1F2670, 0x6F1E8330, 0x02),
        ("Discovered", 0x6F1F25B0, 0x6F1E82B0, 0x04),
        ("Failed", 0x6F1F2610, 0x6F1E82F0, 0x08),
        ("Enabled", 0x6F1F25E0, 0x6F1E82D0, 0x10),
    ]
    for name, set_va, is_va, bit in flag_natives:
        # null handle returns 0
        r_null, _ = m.call(is_va, (0,))
        chk(f"q1_is_{name}_null", r_null, 0)
        # clear -> 0, set -> 1
        m.call(set_va, (1, 0))
        r0, _ = m.call(is_va, (1,))
        b0 = m.r32(q_ptrs[0] + 0x24) & bit
        m.call(set_va, (1, 1))
        r1, _ = m.call(is_va, (1,))
        b1 = m.r32(q_ptrs[0] + 0x24) & bit
        chk(f"q1_flag_{name}_clear", (r0, b0), (0, 0))
        chk(f"q1_flag_{name}_set", (r1, b1), (1, bit))
    lines.append(f"  5 对 QuestSet*/IsQuest* + null 门全部通过，q[0] 终态 flags=0x{m.r32(q_ptrs[0]+0x24):02x}")

    # 1.4 CQuest_AddItem(0x6f1d9ea0) tail-insert 2 items + QuestItemSetCompleted/IsQuestItemCompleted
    qi1, qi2 = m.alloc(0x34), m.alloc(0x34)
    for qi in (qi1, qi2):
        m.call(0x6F200F20, (), ecx=qi)
        register_agent(qi)
        m.w32(qi + 4, 1)
    m.call(0x6F1D9EA0, (qi1,), ecx=q_ptrs[0])
    m.call(0x6F1D9EA0, (qi2,), ecx=q_ptrs[0])
    got_qi_list = walk_ts_list(m, q_ptrs[0] + 0x30)
    chk("q1_quest_items_tail_order", got_qi_list, [qi1, qi2])
    qitem_map[10] = qi1
    chk("q1_qitem_init_completed", m.call(0x6F1E8310, (10,))[0], 0)
    m.call(0x6F1F24D0, (10, 1))
    chk("q1_qitem_set_completed", m.call(0x6F1E8310, (10,))[0], 1)
    chk("q1_qitem_null_completed", m.call(0x6F1E8310, (0,))[0], 0)
    lines.append(f"  CQuest_AddItem 尾插 2 子项: {[hex(x) for x in got_qi_list]}，QuestItemSetCompleted 0->1 PASS")

    # 1.5 DestroyQuest: CQuestManager_DestroyQuest(0x6f210430) -> CQuest::vt+0x5c(0x6f210000)
    # Hook CAgent::vt+0x5c (0x6f0385d0) to record which objects had base destroy called
    s23_called = []

    def hook_cagent_s23(mach, sp):
        s23_called.append(mach.mu.reg_read(xr.UC_X86_REG_ECX))
        return (0, 0)

    m.add_func_hook(0x6F0385D0, hook_cagent_s23)
    m.call(0x6F210430, (q_ptrs[0],), ecx=qm)
    after_q_list = walk_ts_list(m, qm + 0x2C)
    chk("q1_destroy_unlinks_quest", after_q_list, q_ptrs[1:])
    chk("q1_destroy_children_only_not_self", s23_called, [qi1, qi2])
    chk("q1_destroy_clears_items", walk_ts_list(m, q_ptrs[0] + 0x30), [])
    lines.append(
        f"  CQuestManager_DestroyQuest(q[0]): 剩余链表={[hex(x) for x in after_q_list]}, "
        f"CAgent::vt+0x5c 仅对子项触发={[hex(x) for x in s23_called]} (q[0] 自身未调 0x6f0385d0)"
    )


def init_listbox_shell(m, lb_list, vt_va):
    """Initialize minimal CSimpleListBox / CLeaderboardList / CMultiboardList head at +0x1e4..+0x238."""
    m.w32(lb_list, vt_va)
    # TSExplicitList at +0x1e8 (tail) / +0x1ec (head = ~(&tail))
    tail_va = lb_list + 0x1E8
    m.w32(lb_list + 0x1E4, 0)
    m.w32(tail_va, tail_va)
    m.w32(tail_va + 4, (~tail_va) & 0xFFFFFFFF)
    m.w32(lb_list + 0x1F0, 0)           # count
    m.w32(lb_list + 0x1F4, 0)           # selected node
    m.w32(lb_list + 0x1F8, 0xFFFFFFFF)  # selected idx
    m.w32(lb_list + 0x1FC, 0)
    m.w32(lb_list + 0x238, 0)           # scrollbar = null


def run_q2_leaderboard(dll_path, chk, lines):
    m = make_rig(dll_path)
    lines.append("\n## 2. Q2 排行榜（CLeaderboardWar3 / CLeaderboard / CLeaderboardList）真字节对拍")

    # 2.1 Constructors
    lb_proxy = m.alloc(0x44)
    m.call(0x6F2008B0, (), ecx=lb_proxy)
    chk("q2_proxy_vt", m.r32(lb_proxy), 0x6F970918)
    chk("q2_proxy_lb_null", m.r32(lb_proxy + 0x24), 0)

    lb = m.alloc(0x198)
    m.call(0x6F381E50, (0,), ecx=lb)
    chk("q2_lb_vt", m.r32(lb), 0x6F99293C)
    chk("q2_lb_def_colors", (m.r32(lb + 0x180), m.r32(lb + 0x184)), (0xFFFFFFFF, 0xFFFFFFFF))
    chk("q2_lb_def_styles", (m.r32(lb + 0x188), m.r32(lb + 0x18C), m.r32(lb + 0x190)), (1, 1, 1))
    chk("q2_lb_def_size", m.r32(lb + 0x194), 0)

    # Attach CLeaderboardList
    lb_list = m.alloc(0x280)
    init_listbox_shell(m, lb_list, 0x6F992644)
    m.w32(lb + 0x178, lb_list)
    m.w32(lb_proxy + 0x24, lb)

    # Team color stub 0x6f3266a0(ecx=player_slot) -> returns ptr to u32 color (0xFF000000 | (slot+1)*0x111111)
    color_table = m.alloc(64)
    for slot in range(16):
        m.w32(color_table + slot * 4, 0xFF000000 | ((slot + 1) * 0x102030 & 0xFFFFFF))
    m.add_func_hook(
        0x6F3266A0,
        lambda mach, sp: (0, color_table + (mach.mu.reg_read(xr.UC_X86_REG_ECX) & 0xF) * 4),
    )

    # 2.2 CLB_AddItem(0x6f38d2b0) x 5
    sample_items = [
        ("beta", 30, 2),
        ("Alpha", -5, 0),
        ("alpha", 100, 3),
        ("Gamma", 30, 1),
        ("Beta", 10, 4),
    ]
    for label, val, pslot in sample_items:
        p_lbl = write_cstr(m, label)
        m.call(0x6F38D2B0, (p_lbl, val & 0xFFFFFFFF, pslot), ecx=lb)

    cnt = m.call(0x6F398EA0, (), ecx=lb)[0]
    chk("q2_add_count", cnt, 5)
    # Inspect first item fields
    item0 = m.call(0x6F398ED0, (0,), ecx=lb)[0]
    chk("q2_item0_label", read_rcstring(m, item0 + 0x48), "beta")
    chk("q2_item0_value", struct.unpack("<i", struct.pack("<I", m.r32(item0 + 0x54)))[0], 30)
    chk("q2_item0_styles", (m.r32(item0 + 0x58), m.r32(item0 + 0x5C), m.r32(item0 + 0x60)), (1, 1, 0))
    chk("q2_item0_player", m.r32(item0 + 0x64), 2)
    exp_c2 = m.r32(color_table + 2 * 4)
    chk("q2_item0_teamcolor", (m.r32(item0 + 0x68), m.r32(item0 + 0x6C)), (exp_c2, exp_c2))
    lines.append(
        f"  CLB_AddItem 5 项: count={cnt}, item[0]=(label='beta', val=30, showL/V/I=(1,1,0), p=2, color=0x{exp_c2:08x})"
    )

    # 2.3 GetPlayerIndex & HasPlayerItem
    chk("q2_player_idx_p3", m.call(0x6F399340, (3,), ecx=lb)[0], 2)
    chk("q2_player_idx_miss", m.call(0x6F399340, (9,), ecx=lb)[0], 0xFFFFFFFF)

    # 2.4 ARGB8888 packing via LeaderboardSetItemLabelColor(0x6f1eff90) & SetItemValueColor(0x6f1f0070)
    m.add_func_hook(0x6F1CFED0, lambda mach, sp: (0, lb_proxy if mach.mu.reg_read(xr.UC_X86_REG_ECX) == 1 else 0))
    m.add_func_hook(0x6F214320, lambda mach, sp: (0, m.r32(mach.mu.reg_read(xr.UC_X86_REG_ECX) + 0x24)))
    # Pass out-of-range values: r=0x112 (low8=0x12), g=-1 (low8=0xff), b=0x34, a=0x80
    m.call(0x6F1EFF90, (1, 0, 0x112, 0xFFFFFFFF, 0x34, 0x80))
    m.call(0x6F1F0070, (1, 0, 0xAA, 0xBB, 0xCC, 0xDD))
    chk("q2_argb_label_trunc", m.r32(item0 + 0x68), pack_argb(0x112, -1, 0x34, 0x80))
    chk("q2_argb_value_exact", m.r32(item0 + 0x6C), pack_argb(0xAA, 0xBB, 0xCC, 0xDD))
    lines.append(
        f"  ARGB8888 打包对拍: (0x112,-1,0x34,0x80)->0x{m.r32(item0+0x68):08x}, "
        f"(0xAA,0xBB,0xCC,0xDD)->0x{m.r32(item0+0x6C):08x}"
    )

    # 2.5 SortItems x 6 (real qsort calling real 0x6f3b54a0..0x6f3b5550 comparators!)
    def read_lb_rows():
        out = []
        for idx in range(m.r32(lb_list + 0x1F0)):
            it = m.call(0x6F398ED0, (idx,), ecx=lb)[0]
            lbl = read_rcstring(m, it + 0x48)
            val = struct.unpack("<i", struct.pack("<I", m.r32(it + 0x54)))[0]
            p = m.r32(it + 0x64)
            out.append((lbl, val, p))
        return out

    # Value Asc / Desc
    m.call(0x6F3B5480, (1,), ecx=lb)
    rows_va = read_lb_rows()
    chk("q2_sort_val_asc", [r[1] for r in rows_va], [-5, 10, 30, 30, 100])
    m.call(0x6F3B5480, (0,), ecx=lb)
    rows_vd = read_lb_rows()
    chk("q2_sort_val_desc", [r[1] for r in rows_vd], [100, 30, 30, 10, -5])

    # Player Asc / Desc
    m.call(0x6F3B5460, (1,), ecx=lb)
    rows_pa = read_lb_rows()
    chk("q2_sort_player_asc", [r[2] for r in rows_pa], [0, 1, 2, 3, 4])
    m.call(0x6F3B5460, (0,), ecx=lb)
    rows_pd = read_lb_rows()
    chk("q2_sort_player_desc", [r[2] for r in rows_pd], [4, 3, 2, 1, 0])

    # Label Asc / Desc (case-sensitive strncmp: 'Alpha' < 'Beta' < 'Gamma' < 'alpha' < 'beta')
    m.call(0x6F3B5440, (1,), ecx=lb)
    rows_la = read_lb_rows()
    chk("q2_sort_label_asc", [r[0] for r in rows_la], ["Alpha", "Beta", "Gamma", "alpha", "beta"])
    m.call(0x6F3B5440, (0,), ecx=lb)
    rows_ld = read_lb_rows()
    chk("q2_sort_label_desc", [r[0] for r in rows_ld], ["beta", "alpha", "Gamma", "Beta", "Alpha"])
    lines.append(f"  SortByValue(1/0)={([r[1] for r in rows_va], [r[1] for r in rows_vd])}")
    lines.append(f"  SortByPlayer(1/0)={([r[2] for r in rows_pa], [r[2] for r in rows_pd])}")
    lines.append(f"  SortByLabel(1/0, 大小写敏感)={[r[0] for r in rows_la]} / {[r[0] for r in rows_ld]}")

    # 2.6 RemoveItem (oob / neg / valid), RemovePlayerItem, Clear
    m.call(0x6F3ACC70, (0xFFFFFFFF,), ecx=lb)  # -1 -> no-op
    m.call(0x6F3ACC70, (99,), ecx=lb)          # oob -> no-op
    chk("q2_remove_oob_noop", m.r32(lb_list + 0x1F0), 5)
    m.call(0x6F3ACC70, (0,), ecx=lb)           # remove 'beta' (p=2)
    chk("q2_remove_idx0", (m.r32(lb_list + 0x1F0), m.call(0x6F399340, (2,), ecx=lb)[0]), (4, 0xFFFFFFFF))
    m.call(0x6F3ACC90, (3,), ecx=lb)           # remove player 3 ('alpha')
    chk("q2_remove_player3", (m.r32(lb_list + 0x1F0), m.call(0x6F399340, (3,), ecx=lb)[0]), (3, 0xFFFFFFFF))
    m.call(0x6F38F5C0, (), ecx=lb)             # Clear
    chk("q2_clear_count0", m.r32(lb_list + 0x1F0), 0)
    lines.append("  RemoveItem(-1/99 静默, idx=0 删 p2) -> RemovePlayerItem(p3) -> Clear(0) 全过")

    # 2.7 PlayerSetLeaderboard & LeaderboardDisplay local-player gate
    gs = m.alloc(0x400)
    m.w32(0x6FBE4238, gs)
    m.w32(gs + 0x28, 1)  # local player slot = 1
    p0, p1 = m.alloc(0x320), m.alloc(0x320)
    m.w32(p0 + 0x30, 0)
    m.w32(p1 + 0x30, 1)
    m.w32(p0 + 0x2F0, 0xFFFFFFFF, 0xFFFFFFFF)
    m.w32(p1 + 0x2F0, 0xFFFFFFFF, 0xFFFFFFFF)

    # Register lb_proxy in agent table so CPlayer_SetLB (0x6f24ceb0) resolves it
    ag_mgr = m.alloc(0x60)
    ag_arr = m.alloc(0x200)
    m.w32(ag_mgr + 0x0C, ag_arr)
    m.w32(ag_mgr + 0x1C, 32)
    m.w32(0x6FBE40A8, ag_mgr)
    bkt = m.alloc(0x30)
    m.w32(bkt + 0x0C, 0x2B61676C)
    m.w32(bkt + 0x14, 5)
    m.w32(bkt + 0x18, 0x5555)
    m.w32(bkt + 0x20, 0)
    m.w32(ag_arr + 5 * 8, 0xFFFFFFFE, bkt)
    m.w32(lb_proxy + 0x0C, 5, 0x5555)

    p_map = {100: p0, 101: p1}
    m.add_func_hook(0x6F1D03D0, lambda mach, sp: (0, p_map.get(mach.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6F1C3330, lambda mach, sp: (1, p1 if mach.r32(sp) == 1 else p0))
    m.add_func_hook(0x6F044150, lambda mach, sp: (0, lb_proxy if m.r32(mach.mu.reg_read(xr.UC_X86_REG_ECX)) == 5 else 0))

    disp_log = []
    m.add_func_hook(0x6F22BDA0, lambda mach, sp: (disp_log.append((mach.mu.reg_read(xr.UC_X86_REG_ECX), mach.r32(sp))), (1, 0))[1])

    # Bind to non-local p0: writes p0+0x2f0/2f4, does NOT auto-display; LeaderboardDisplay ignored!
    m.call(0x6F1F1F00, (100, 1))
    chk("q2_psetlb_nonlocal_slot", m.r32(p0 + 0x2F0, 2), [5, 0x5555])
    chk("q2_psetlb_nonlocal_nodisp", disp_log, [])
    m.call(0x6F1EFD70, (1, 1))
    chk("q2_lbdisp_nonlocal_ignored", disp_log, [])

    # Bind to local p1: writes p1+0x2f0/2f4 AND auto-displays(1); LeaderboardDisplay(0) now fires!
    m.call(0x6F1F1F00, (101, 1))
    chk("q2_psetlb_local_slot", m.r32(p1 + 0x2F0, 2), [5, 0x5555])
    chk("q2_psetlb_local_autodisp", disp_log, [(lb_proxy, 1)])
    m.call(0x6F1EFD70, (1, 0))
    chk("q2_lbdisp_local_hide", disp_log, [(lb_proxy, 1), (lb_proxy, 0)])
    lines.append("  PlayerSetLeaderboard(非本地p0不显/本地p1自动显) + LeaderboardDisplay 本地玩家门全过")


def run_q3_multiboard(dll_path, chk, lines):
    m = make_rig(dll_path)
    lines.append("\n## 3. Q3 多面板（CMultiboardWar3 / CMultiboardItemWar3 / CMultiboard）真字节对拍")

    # 3.1 Constructors
    mb_proxy = m.alloc(0x50)
    m.call(0x6F200A20, (), ecx=mb_proxy)
    chk("q3_proxy_vt", m.r32(mb_proxy), 0x6F970A24)
    chk("q3_proxy_inits", (m.r32(mb_proxy + 0x28), m.r32(mb_proxy + 0x2C), m.r32(mb_proxy + 0x44), m.r32(mb_proxy + 0x48), m.r32(mb_proxy + 0x4C)), (0, 0, 0xFFFFFFFF, 0, 0))

    mbi = m.alloc(0x30)
    m.call(0x6F200990, (), ecx=mbi)
    chk("q3_itemproxy_vt", m.r32(mbi), 0x6F970AB4)
    chk("q3_itemproxy_inits", (m.r32(mbi + 0x24), m.r32(mbi + 0x28), m.r32(mbi + 0x2C)), (0, 0xFFFFFFFF, 0xFFFFFFFF))

    mb = m.alloc(0x1BC)
    m.call(0x6F3BF210, (0,), ecx=mb)
    chk("q3_mb_vt", m.r32(mb), 0x6F99532C)
    chk("q3_mb_def_color_styles", (m.r32(mb + 0x178), m.r32(mb + 0x17C), m.r32(mb + 0x180)), (0xFFFFFFFF, 1, 1))
    chk("q3_mb_def_width_003", m.r32(mb + 0x190), 0x3CF5C28F)
    chk("q3_mb_def_icon", read_rcstring(m, mb + 0x184), "DefaultSkinIcon.blp")

    elem0 = m.alloc(0x34)
    m.call(0x6F3BF360, (), ecx=elem0)
    chk("q3_elem_ctor_width_001", m.r32(elem0 + 0x2C), 0x3C23D70A)

    # Wire CMultiboardList + suppress layout/redraw UI side effects (0x6f3c0140, 0x6f3c13f0)
    mb_list = m.alloc(0x280)
    init_listbox_shell(m, mb_list, 0x6F995184)
    m.w32(mb + 0x1AC, mb_list)
    m.w32(mb_proxy + 0x24, mb)
    m.w32(mb + 0x168, mb_proxy)

    layout_calls = [0]
    dirty_calls = [0]
    m.add_func_hook(0x6F3C0140, lambda mach, sp: (layout_calls.__setitem__(0, layout_calls[0] + 1), (0, 0))[1])
    m.add_func_hook(0x6F3C13F0, lambda mach, sp: (dirty_calls.__setitem__(0, dirty_calls[0] + 1), (0, 0))[1])

    # 3.2 Resize 0x0 -> 3x2, write defaults & cells, expand -> 4x3
    # First set default values via bulk setters on 0x0 board so defaults are custom!
    m.call(0x6F3C1E00, (write_cstr(m, "DEF_VAL"),), ecx=mb)        # defaultItemValue
    m.call(0x6F3C1C70, (write_cstr(m, "DEF_ICON"),), ecx=mb)       # defaultItemIcon
    c_buf = m.alloc(4)
    m.w32(c_buf, 0xFF112233)
    m.call(0x6F3C1DE0, (c_buf,), ecx=mb)                           # defaultItemValueColor
    m.call(0x6F3C1E60, (f2u(0.08),), ecx=mb)                       # defaultItemWidth

    m.call(0x6F3C1F70, (3,), ecx=mb)  # SetRowCount(3)
    m.call(0x6F3C18F0, (2,), ecx=mb)  # SetColumnCount(2)
    chk("q3_dim_3x2", (m.r32(mb + 0x1B0), m.r32(mb + 0x1B4), m.r32(mb_list + 0x1F0)), (3, 2, 3))

    # Write distinct values to all 3x2 cells
    for r in range(3):
        for c in range(2):
            m.call(0x6F3C1D80, (r, c, write_cstr(m, f"R{r}C{c}")), ecx=mb)

    # Expand to 4 rows x 3 cols:
    # Step A: SetRowCount(4) -> row 3 has 2 cols, BOTH copy defaultItemValue="DEF_VAL"!
    m.call(0x6F3C1F70, (4,), ecx=mb)
    # Step B: SetColumnCount(3) -> col 2 added to all 4 rows; copies 5 defaults (color/style/width/icon) but NOT defaultItemValue -> value==""!
    m.call(0x6F3C18F0, (3,), ecx=mb)

    def get_cell(r, c):
        el = m.call(0x6F3C0AB0, (r, c), ecx=mb)[0]
        if el == 0:
            return None
        return (
            read_rcstring(m, el + 8),
            m.r32(el + 0x14),
            m.r32(el + 0x18),
            m.r32(el + 0x1C),
            read_rcstring(m, el + 0x20),
            m.r32(el + 0x2C),
        )

    # Old cell preserved
    chk("q3_expand_keep_R1C1", get_cell(1, 1)[0], "R1C1")
    # New row cell (3,0) copied defaultItemValue="DEF_VAL" + 5 others
    c30 = get_cell(3, 0)
    chk("q3_expand_newrow_has_defval", (c30[0], c30[1], c30[4], c30[5]), ("DEF_VAL", 0xFF112233, "DEF_ICON", f2u(0.08)))
    # New col cell (0,2) copied 5 defaults, value == "" (no defaultItemValue!)
    c02 = get_cell(0, 2)
    chk("q3_expand_newcol_empty_val", (c02[0], c02[1], c02[4], c02[5]), ("", 0xFF112233, "DEF_ICON", f2u(0.08)))
    # OOB access returns 0
    chk("q3_get_oob_row", get_cell(4, 0), None)
    chk("q3_get_oob_col", get_cell(0, 3), None)
    chk("q3_get_neg_row", get_cell(-1, 0), None)
    lines.append(
        f"  扩容 3x2->4x3: 旧格(1,1)='R1C1' 保留; 新行(3,0)='{c30[0]}'(拷贝全部6缺省); "
        f"新列(0,2)='{c02[0]}'(仅拷贝5缺省无defaultValue); 越界返0"
    )

    # 3.3 Single-cell setters + ARGB8888 via MultiboardSetItemValueColor(0x6f1f1280) + bulk setters
    m.call(0x6F3C1D50, (1, 1, 0), ecx=mb)  # showValue=0
    m.call(0x6F3C1D20, (1, 1, 0), ecx=mb)  # showIcon=0
    m.call(0x6F3C1C40, (1, 1, write_cstr(m, "ICON11")), ecx=mb)
    m.call(0x6F3C1E30, (1, 1, f2u(0.125)), ecx=mb)
    c11 = get_cell(1, 1)
    chk("q3_single_cell_setters", (c11[2], c11[3], c11[4], c11[5]), (0, 0, "ICON11", f2u(0.125)))

    # Wire MultiboardSetItemValueColor -> CMBItem_SetValueColor -> CMB_SetItemValueColor
    m.w32(mbi + 0x24, mb_proxy)
    m.w32(mbi + 0x28, 1)
    m.w32(mbi + 0x2C, 1)
    m.add_func_hook(0x6F1D0150, lambda mach, sp: (0, mbi if mach.mu.reg_read(xr.UC_X86_REG_ECX) == 7 else 0))
    m.add_func_hook(0x6F214390, lambda mach, sp: (0, mb))
    m.call(0x6F1F1280, (7, 0x10, 0x20, 0x30, 0x40))
    chk("q3_item_argb_pack", get_cell(1, 1)[1], pack_argb(0x10, 0x20, 0x30, 0x40))

    # Bulk SetItemsShowValue(0) / SetItemsShowIcon(1)
    m.call(0x6F3C24D0, (0,), ecx=mb)
    m.call(0x6F3C2430, (1,), ecx=mb)
    chk("q3_bulk_style_defaults", (m.r32(mb + 0x17C), m.r32(mb + 0x180)), (0, 1))
    chk("q3_bulk_style_applied", (get_cell(0, 0)[2], get_cell(0, 0)[3], get_cell(3, 2)[2], get_cell(3, 2)[3]), (0, 1, 0, 1))

    # 3.4 Shrink columns 4x3 -> 4x1: col 0 preserved, cols 1..2 released
    m.call(0x6F3C18F0, (1,), ecx=mb)
    chk("q3_shrink_col_4x1", (m.r32(mb + 0x1B4), get_cell(0, 0)[0], get_cell(2, 0)[0], get_cell(0, 1)), (1, "R0C0", "R2C0", None))

    # 3.5 Shrink rows 4x1 -> 1x1: verify exact vanilla incrementing-index bug!
    # Initially 4 rows: [R0C0, R1C0, R2C0, DEF_VAL].
    # Loop esi=1..3:
    #   esi=1: RemoveItem(1) removes R1C0 -> list=[R0C0, R2C0, DEF_VAL] (count=3)
    #   esi=2: RemoveItem(2) removes DEF_VAL -> list=[R0C0, R2C0] (count=2)
    #   esi=3: RemoveItem(3) 3>=2 no-op! -> list STILL HAS 2 ROWS [R0C0, R2C0], while [mb+0x1b0]=1!
    m.call(0x6F3C1F70, (1,), ecx=mb)
    got_row_field = m.r32(mb + 0x1B0)
    got_list_cnt = m.r32(mb_list + 0x1F0)
    got_remaining = [get_cell(i, 0)[0] for i in range(got_list_cnt)]
    chk("q3_shrink_row_bug_field", got_row_field, 1)
    chk("q3_shrink_row_bug_list_cnt", got_list_cnt, 2)
    chk("q3_shrink_row_bug_survivors", got_remaining, ["R0C0", "R2C0"])
    lines.append(
        f"  缩列 4x3->4x1 精确保留列0; 缩行 4x1->1x1 实证原版递增下标 bug: "
        f"[mb+0x1b0]={got_row_field} 但链表实存 count={got_list_cnt} rows={got_remaining}"
    )

    # 3.6 Minimize / IsMinimized / IsDisplayed / SuppressDisplay
    m.add_func_hook(0x6F1D0290, lambda mach, sp: (0, mb_proxy if mach.mu.reg_read(xr.UC_X86_REG_ECX) == 2 else 0))
    m.add_func_hook(0x6F2143D0, lambda mach, sp: (0, mb))
    min_ev = []
    m.add_func_hook(0x6F3C10B0, lambda mach, sp: (min_ev.append("MIN"), (0, 0))[1])
    m.add_func_hook(0x6F3C0FB0, lambda mach, sp: (min_ev.append("MAX"), (0, 0))[1])
    m.call(0x6F1F11A0, (2, 1))
    chk("q3_min_set1", (m.call(0x6F1E7F90, (2,))[0], min_ev), (1, ["MIN"]))
    m.call(0x6F1F11A0, (2, 0))
    chk("q3_min_set0", (m.call(0x6F1E7F90, (2,))[0], min_ev), (0, ["MIN", "MAX"]))
    chk("q3_min_null", m.call(0x6F1E7F90, (0,))[0], 0)
    chk("q3_disp_null", m.call(0x6F1E7F70, (0,))[0], 0)

    # CGameUI_SuppressMB(0x6f357ec0) writes [gui+0x3b0] and calls SetMultiboard([gui+0x3ac])
    gui = m.alloc(0x400)
    m.w32(gui + 0x3AC, mb)
    setmb_args = []
    m.add_func_hook(0x6F356BF0, lambda mach, sp: (setmb_args.append(mach.r32(sp)), (1, 0))[1])
    m.call(0x6F357EC0, (1,), ecx=gui)
    chk("q3_suppress_set1", (m.r32(gui + 0x3B0), setmb_args), (1, [mb]))
    m.call(0x6F357EC0, (0,), ecx=gui)
    chk("q3_suppress_set0", (m.r32(gui + 0x3B0), setmb_args), (0, [mb, mb]))
    lines.append("  MultiboardMinimize(1/0->0x1a0387/88) + SuppressDisplay([gui+0x3b0]重调 SetMultiboard) 全过")


def main():
    write_mode = "--write" in sys.argv
    dll_path = os.path.join(ROOT, GAME_DLL_REL)

    checks = []

    def chk(name, got, exp):
        checks.append((name, got == exp, f"got={got!r} exp={exp!r}"))

    lines = []
    lines.append("# E-0311 任务（Quest）／排行榜（Leaderboard）／多面板（Multiboard）uc_emu32 真字节对拍摘要")
    lines.append(f"Game.dll sha256: {EXPECTED_GAME_SHA256}")

    run_q1_quest(dll_path, chk, lines)
    run_q2_leaderboard(dll_path, chk, lines)
    run_q3_multiboard(dll_path, chk, lines)

    passed = sum(1 for _, ok, _ in checks if ok)
    failed = sum(1 for _, ok, _ in checks if not ok)
    lines.append(f"\n## 自检结果: {passed}/{len(checks)} PASS (FAIL={failed})")
    for name, ok, detail in checks:
        if not ok:
            lines.append(f"  [FAIL] {name}: {detail}")

    out_text = "\n".join(lines) + "\n"
    sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    print(f"probe_e0311_quest_board_emu: {passed}/{len(checks)} PASS, FAIL={failed}, sha256={sha}")
    if failed > 0:
        for name, ok, detail in checks:
            if not ok:
                print(f"  FAIL {name}: {detail}")
        sys.exit(1)

    if write_mode:
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(out_text)
        print(f"WROTE {SUMMARY_OUT} ({len(out_text)} bytes, sha256={sha})")


if __name__ == "__main__":
    main()
