#!/usr/bin/env python3
"""e0309_item2_emu_q345.py — E-0309 增补五 uc_emu32 真字节对拍（Q3 读写/事件 + Q4 枚举 + Q5 RemoveItemFromStock/U-I15）"""

import struct
import sys

from uc_emu32 import Machine, xr


def f2u(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def u2f(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def fcc(s):
    return struct.unpack(">I", s.encode("ascii"))[0]


def read_cstr(m, va, limit=64):
    if va == 0:
        return ""
    b = bytearray()
    for i in range(limit):
        c = m.r(va + i, 1)[0]
        if c == 0:
            break
        b.append(c)
    return b.decode("ascii", "replace")


class EmuRig:
    """Clean per-section uc_emu32 harness with SEH page-0, FPCW/MXCSR, cookie preserve, and stub page."""

    def __init__(self, dll_path):
        self.m = Machine(dll_path)
        self.mu = self.m.mu
        self.mu.mem_map(0, 0x1000)
        self.w32(0, 0xFFFFFFFF)
        self.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
        self.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
        self.hook(0x6F771125, lambda r, _ab: (0, r.reg(xr.UC_X86_REG_EAX)))
        self.w32(0x6FBB81D4, f2u(0.0))
        self.w32(0x6FBB81D8, f2u(1.0))
        self.w32(0x6FBB81D0, f2u(-1.0))
        self._stub_base = 0x05000000
        self.mu.mem_map(self._stub_base, 0x4000)
        self._stub_next = self._stub_base

    def alloc(self, n):
        return self.m.alloc(n)

    def hook(self, va, fn):
        self.m.add_func_hook(va, lambda _raw, ab: fn(self, ab))

    def make_stub(self, fn):
        va = self._stub_next
        self._stub_next += 0x10
        self.mu.mem_write(va, b"\x90\x90\x90\x90\xc3")
        self.hook(va, fn)
        return va

    def call(self, entry, args=(), ecx=0, edx=0):
        eax, _esp = self.m.call(entry, args=args, ecx=ecx, edx=edx)
        return eax

    def r32(self, va):
        return self.m.r32(va)

    def w32(self, va, v):
        self.m.w32(va, v & 0xFFFFFFFF)

    def wf(self, va, f):
        self.w32(va, f2u(f))

    def w16(self, va, v):
        self.mu.mem_write(va, struct.pack("<H", v & 0xFFFF))

    def r16(self, va):
        return struct.unpack("<H", self.mu.mem_read(va, 2))[0]

    def w8(self, va, v):
        self.mu.mem_write(va, bytes([v & 0xFF]))

    def wbytes(self, va, b):
        self.mu.mem_write(va, bytes(b))

    def reg(self, r):
        return self.mu.reg_read(r)


def build_itemdb_table(rig, entries):
    """Build a minimal real CItemDB hash table at 0x6fbec254 (buckets) / 0x6fbec25c (mask=7).
    entries: list of (item_id, level, item_type, powerup, sellable, pawnable).
    """
    mask = 7
    buckets = rig.alloc(8 * 12)
    rig.w32(0x6FBEC254, buckets)
    rig.w32(0x6FBEC25C, mask)
    for item_id, level, itype, pwr, sell, pawn in entries:
        tmp = rig.alloc(4)
        rig.w32(tmp, item_id)
        h = rig.call(0x6F17A710, (), ecx=tmp)
        b_va = buckets + (h & mask) * 12
        node = rig.alloc(0xA0)
        rig.w32(node + 0x00, h)
        rig.w32(node + 0x14, item_id)
        rig.w32(node + 0x38, level)
        rig.w32(node + 0x3C, itype)
        rig.w32(node + 0x4C, pwr)
        rig.w32(node + 0x50, sell)
        rig.w32(node + 0x54, pawn)
        old_head = rig.r32(b_va + 8)
        rig.w32(node + 0x04, old_head if old_head else 0)
        rig.w32(b_va + 0, 0)
        rig.w32(b_va + 8, node)


def run_q3(dll_path, chk, lines):
    lines.append("\n## 3. Q3 读写族 15 名 ＋ 事件取值 2 名真字节对拍")
    rig = EmuRig(dll_path)

    # CItemDB with two items: 'ckng' (lvl=5, type=0, pwr=0, sell=1, pawn=1), 'tstr' (lvl=2, type=2, pwr=1, sell=0, pawn=0)
    ID_CKNG = fcc("ckng")
    ID_TSTR = fcc("tstr")
    ID_MISS = fcc("xxxx")
    build_itemdb_table(rig, [
        (ID_CKNG, 5, 0, 0, 1, 1),
        (ID_TSTR, 2, 2, 1, 0, 0),
    ])

    ITEM = rig.alloc(0x100)
    rig.w32(ITEM + 0x00, 0x6FA4A2EC)  # real CItem vtable!
    rig.w32(ITEM + 0x20, 0x00000200)
    rig.w32(ITEM + 0x30, ID_CKNG)
    rig.w32(ITEM + 0x74, 3)  # owner player idx = 3
    rig.w32(ITEM + 0x78, 0xFFFFFFFF)  # skip 0x6f76f910 in 0x6f63d930
    rig.w32(ITEM + 0x8C, 0xFFFFFFFF)
    rig.w32(ITEM + 0x90, 0xFFFFFFFF)

    PLAYER = rig.alloc(0x80)
    rig.w8(PLAYER + 0x30, 5)
    GS = rig.alloc(0x80)
    REG = rig.alloc(0x80)
    rig.w32(0x6FBE4238, GS)

    state = {
        "item_map": {0x1001: ITEM},
        "player_map": {0x2001: PLAYER},
        "owner_resolved": 0,
        "owner_live": 1,
        "color_calls": [],
        "rem_calls": [],
        "drop_calls": [],
        "intern_strs": [],
        "uidef_name": None,
        "show_148": 0,
        "hide_14c": 0,
        "hide_198": 0,
    }

    # Patch a private CItem vtable copy so vt+0x64/80/84/a8 stay REAL while render/world vt+148/14c/198 are stubbed
    ITEM_VT = rig.alloc(0x200)
    rig.wbytes(ITEM_VT, rig.mu.mem_read(0x6FA4A2EC, 0x200))
    rig.w32(ITEM_VT + 0x148, rig.make_stub(lambda r, ab: (state.__setitem__("show_148", state["show_148"] + 1) or (3, 0))))
    rig.w32(ITEM_VT + 0x14C, rig.make_stub(lambda r, ab: (state.__setitem__("hide_14c", state["hide_14c"] + 1) or (2, 0))))
    rig.w32(ITEM_VT + 0x198, rig.make_stub(lambda r, ab: (state.__setitem__("hide_198", state["hide_198"] + 1) or (0, 0))))
    rig.w32(ITEM + 0x00, ITEM_VT)

    rig.hook(0x6F1CFC50, lambda r, _ab: (0, state["item_map"].get(r.reg(xr.UC_X86_REG_ECX), 0)))
    rig.hook(0x6F1D03D0, lambda r, _ab: (0, state["player_map"].get(r.reg(xr.UC_X86_REG_ECX), 0)))
    rig.hook(0x6F1C3200, lambda r, _ab: (0, REG))
    rig.hook(0x6F1C3330, lambda r, ab: (1, 0x50000 + r.r32(ab)))
    rig.hook(0x6F2651D0, lambda r, ab: (2, 0x90000 + (r.r32(ab) & 0xFFFF) if r.r32(ab) else 0))
    rig.hook(0x6F1DA520, lambda r, _ab: (
        state["intern_strs"].append(read_cstr(r.m, r.reg(xr.UC_X86_REG_ECX))) or (0, 0x700 + len(state["intern_strs"]))
    ))
    uidef_node = rig.alloc(0x40)
    uidef_arr = rig.alloc(8)
    name_str = rig.alloc(0x40)
    rig.wbytes(name_str, b"Crown of Kings +5\x00")
    rig.w32(uidef_arr, name_str)
    rig.w32(uidef_node + 0x28, 1)
    rig.w32(uidef_node + 0x2C, uidef_arr)
    rig.hook(0x6F327020, lambda r, _ab: (0, uidef_node if r.reg(xr.UC_X86_REG_ECX) == ID_CKNG else 0))

    rig.hook(0x6F6A1230, lambda r, ab: (state["color_calls"].append((r.reg(xr.UC_X86_REG_ECX), r.r32(ab))) or (1, 0)))
    rig.hook(0x6F6775B0, lambda r, ab: (state["rem_calls"].append((r.reg(xr.UC_X86_REG_ECX), r.r32(ab))) or (1, 1)))
    rig.hook(0x6F63CC10, lambda r, ab: (
        state["drop_calls"].append((r.reg(xr.UC_X86_REG_ECX), u2f(r.r32(r.r32(ab))), u2f(r.r32(r.r32(ab + 4))), r.r32(ab + 8))) or (3, 0)
    ))
    rig.hook(0x6F358C10, lambda r, _ab: (0, 0))
    rig.hook(0x6F6338E0, lambda r, _ab: (2, 0))

    agl_rec = rig.alloc(0x30)
    rig.w32(agl_rec + 0x0C, 0x2B61676C)
    rig.w32(agl_rec + 0x20, 0)
    rig.hook(0x6F044150, lambda r, _ab: (0, state["owner_resolved"]))
    rig.hook(0x6F037350, lambda r, _ab: (0, agl_rec if state["owner_live"] else 0))

    # GetItemLevel / GetItemName / GetItemPlayer / GetItemType
    chk("Q3-GETLEVEL-NIL", rig.call(0x6F1E2C00, (0,)) == 0, "GetItemLevel(0)==0")
    chk("Q3-GETLEVEL-HIT", rig.call(0x6F1E2C00, (0x1001,)) == 5, "GetItemLevel(ckng)==5")
    rig.w32(ITEM + 0x30, ID_MISS)
    chk("Q3-GETLEVEL-MISS", rig.call(0x6F1E2C00, (0x1001,)) == 0, "GetItemLevel(miss)==0")
    rig.w32(ITEM + 0x30, ID_CKNG)

    chk("Q3-GETNAME-NIL", rig.call(0x6F1E2C20, (0,)) == 0 and len(state["intern_strs"]) == 0, "GetItemName(0)==0 no intern")
    hname = rig.call(0x6F1E2C20, (0x1001,))
    chk("Q3-GETNAME-HIT", hname == 0x701 and state["intern_strs"][-1] == "Crown of Kings +5", f"got={state['intern_strs'][-1]!r}")
    rig.w32(ITEM + 0x30, ID_MISS)
    rig.call(0x6F1E2C20, (0x1001,))
    chk("Q3-GETNAME-DEFAULT", state["intern_strs"][-1] == "Default string", f"miss->{state['intern_strs'][-1]!r}")
    rig.w32(ITEM + 0x30, ID_CKNG)

    chk("Q3-GETPLAYER-NIL", rig.call(0x6F1E2C50, (0,)) == 0, "GetItemPlayer(0)==0")
    chk("Q3-GETPLAYER-HIT", rig.call(0x6F1E2C50, (0x1001,)) == 0x90003, "GetItemPlayer(slot3)==0x90003")

    chk("Q3-GETTYPE-NIL", rig.call(0x6F1E2CA0, (0,)) == 7, "GetItemType(0)==7 (ITEM_TYPE_ANY!)")
    chk("Q3-GETTYPE-CKNG", rig.call(0x6F1E2CA0, (0x1001,)) == 0, "GetItemType(ckng)==0")
    rig.w32(ITEM + 0x30, ID_TSTR)
    chk("Q3-GETTYPE-TSTR", rig.call(0x6F1E2CA0, (0x1001,)) == 2, "GetItemType(tstr)==2")
    rig.w32(ITEM + 0x30, ID_MISS)
    chk("Q3-GETTYPE-MISS", rig.call(0x6F1E2CA0, (0x1001,)) == 7, "GetItemType(miss)==7")
    rig.w32(ITEM + 0x30, ID_CKNG)

    # IsItemId* + IsItemSellable
    chk("Q3-ISID-PAWN", (rig.call(0x6F1E7BE0, (ID_CKNG,)), rig.call(0x6F1E7BE0, (ID_TSTR,)), rig.call(0x6F1E7BE0, (ID_MISS,))) == (1, 0, 0), "IsItemIdPawnable")
    chk("Q3-ISID-PWR", (rig.call(0x6F1E7BF0, (ID_CKNG,)), rig.call(0x6F1E7BF0, (ID_TSTR,)), rig.call(0x6F1E7BF0, (ID_MISS,))) == (0, 1, 0), "IsItemIdPowerup")
    chk("Q3-ISID-SELL", (rig.call(0x6F1E7C00, (ID_CKNG,)), rig.call(0x6F1E7C00, (ID_TSTR,)), rig.call(0x6F1E7C00, (ID_MISS,))) == (1, 0, 0), "IsItemIdSellable")
    chk("Q3-IS-SELL-NIL", rig.call(0x6F1E7CB0, (0,)) == 0, "IsItemSellable(0)==0")
    chk("Q3-IS-SELL-HIT", rig.call(0x6F1E7CB0, (0x1001,)) == 1, "IsItemSellable(ckng)==1")
    rig.w32(ITEM + 0x30, ID_TSTR)
    chk("Q3-IS-SELL-ZERO", rig.call(0x6F1E7CB0, (0x1001,)) == 0, "IsItemSellable(tstr)==0")
    rig.w32(ITEM + 0x30, ID_CKNG)

    # SetItemDropID / Invulnerable / Pawnable / UserData
    rig.call(0x6F1F5BB0, (0, fcc("hfoo")))
    rig.call(0x6F1F5BB0, (0x1001, fcc("hfoo")))
    chk("Q3-SET-DROPID", rig.r32(ITEM + 0xCC) == fcc("hfoo"), "[item+0xcc]=='hfoo'")

    rig.call(0x6F1F5C30, (0x1001, 1))
    b_on = (rig.r32(ITEM + 0x20) >> 3) & 1
    rig.call(0x6F1F5C30, (0x1001, 0))
    b_off = (rig.r32(ITEM + 0x20) >> 3) & 1
    chk("Q3-SET-INVULN", (b_on, b_off) == (1, 0), "SetItemInvulnerable bit3 1->0")

    rig.call(0x6F1F5C50, (0x1001, 1))
    p_on = (rig.r32(ITEM + 0x20) >> 13) & 1
    rig.call(0x6F1F5C50, (0x1001, 0))
    p_off = (rig.r32(ITEM + 0x20) >> 13) & 1
    chk("Q3-SET-PAWN", (p_on, p_off) == (1, 0), "SetItemPawnable bit13 1->0")

    rig.call(0x6F1F5D70, (0x1001, 0x12345678))
    chk("Q3-SET-USERDATA", rig.r32(ITEM + 0x80) == 0x12345678, "[item+0x80]==0x12345678")

    # SetItemPlayer (changeColor 0 vs 1, nil player)
    rig.call(0x6F1F5C80, (0x1001, 0, 1))
    chk("Q3-SET-PLAYER-NILP", rig.r32(ITEM + 0x74) == 3 and len(state["color_calls"]) == 0, "nil player no-op")
    rig.call(0x6F1F5C80, (0x1001, 0x2001, 0))
    chk("Q3-SET-PLAYER-NOCOL", rig.r32(ITEM + 0x74) == 5 and len(state["color_calls"]) == 0, "[+0x74]=5 no color")
    rig.w8(PLAYER + 0x30, 7)
    rig.call(0x6F1F5C80, (0x1001, 0x2001, 1))
    chk("Q3-SET-PLAYER-COL", rig.r32(ITEM + 0x74) == 7 and state["color_calls"] == [(ITEM, 7)], "[+0x74]=7 + color(7)")

    # SetItemPosition (ground vs owned)
    px, py = rig.alloc(4), rig.alloc(4)
    rig.wf(px, 128.0)
    rig.wf(py, -256.0)
    rig.call(0x6F1F5CB0, (0x1001, px, py))
    chk("Q3-SETPOS-GROUND", len(state["rem_calls"]) == 0 and state["drop_calls"][-1] == (ITEM, 128.0, -256.0, 0xFFFFFFFF), "ground DropAt only")
    OWNER = rig.alloc(0x40)
    rig.w32(ITEM + 0x8C, 1)
    rig.w32(ITEM + 0x90, 2)
    state["owner_resolved"] = OWNER
    rig.call(0x6F1F5CB0, (0x1001, px, py))
    chk("Q3-SETPOS-OWNED", state["rem_calls"] == [(OWNER, ITEM)] and len(state["drop_calls"]) == 2, "owned -> Unit_RemoveItem then DropAt")

    # SetItemVisible (owned no-op vs ground hide/show)
    rig.w32(ITEM + 0x20, 0x0)
    rig.call(0x6F1F5D90, (0x1001, 0))
    chk("Q3-SETVIS-OWNED-NOOP", (rig.r32(ITEM + 0x20) & 1) == 0 and state["hide_14c"] == 0, "owned item -> no-op")
    rig.w32(ITEM + 0x8C, 0xFFFFFFFF)
    rig.w32(ITEM + 0x90, 0xFFFFFFFF)
    state["owner_resolved"] = 0
    rig.call(0x6F1F5D90, (0x1001, 0))
    chk("Q3-SETVIS-HIDE", (rig.r32(ITEM + 0x20) & 1) == 1 and rig.r32(ITEM + 0x7C) == 0 and state["hide_14c"] == 1, "ground hide -> bit0=1 [+0x7c]=0")
    rig.call(0x6F1F5D90, (0x1001, 1))
    chk("Q3-SETVIS-SHOW", (rig.r32(ITEM + 0x20) & 1) == 0 and rig.r32(ITEM + 0x7C) == 1 and state["show_148"] == 1, "ground show -> bit0=0 [+0x7c]=1")

    # GetOrderTargetItem & GetSoldItem on fresh rig
    rig2 = EmuRig(dll_path)
    GS2, REG2 = rig2.alloc(0x80), rig2.alloc(0x80)
    rig2.w32(0x6FBE4238, GS2)
    OBJ = rig2.alloc(0x80)
    OBJ_VT = rig2.alloc(0x40)
    obj_4cc = [fcc("item")]
    rig2.w32(OBJ_VT + 0x1C, rig2.make_stub(lambda r, _ab: (0, obj_4cc[0])))
    rig2.w32(OBJ, OBJ_VT)
    rig2.w32(OBJ + 0x04, 2)  # live refcount so dec doesn't dtor
    agl2 = rig2.alloc(0x30)
    rig2.w32(agl2 + 0x0C, 0x2B61676C)
    rig2.w32(agl2 + 0x20, 0)

    ev_st = {"ev": 0, "ctx": rig2.alloc(0x80), "tgt": OBJ, "derived": 1}
    rig2.hook(0x6F1C3200, lambda r, _ab: (0, REG2))
    rig2.hook(0x6F2651D0, lambda r, ab: (2, 0x80001 if r.r32(ab) == OBJ else 0))
    rig2.hook(0x6F1E5D90, lambda r, _ab: (0, (ev_st["ev"] - 0x80200) & 0xFFFFFFFF))
    rig2.hook(0x6F1E5D70, lambda r, _ab: (0, ev_st["ctx"]))
    rig2.hook(0x6F1E42D0, lambda r, _ab: (0, ev_st["ctx"]))
    rig2.hook(0x6F1E34F0, lambda r, _ab: (0, ev_st["ctx"]))
    rig2.hook(0x6F248370, lambda r, _ab: (0, ev_st["ctx"]))
    rig2.hook(0x6F669100, lambda r, _ab: (0, ev_st["tgt"]))
    rig2.hook(0x6F02FBF0, lambda r, _ab: (0, 1 if r.reg(xr.UC_X86_REG_ECX) == r.reg(xr.UC_X86_REG_EDX) else 0))
    rig2.hook(0x6F037350, lambda r, _ab: (0, agl2))
    rig2.hook(0x6F044150, lambda r, _ab: (0, OBJ))

    ev_st["ev"] = 0x80227  # wrong event (point order)
    chk("Q3-OTI-WRONG-EV", rig2.call(0x6F1E38E0) == 0, "ev=0x80227 -> 0")
    ev_st["ev"] = 0x80228
    chk("Q3-OTI-0x80228", rig2.call(0x6F1E38E0) == 0x80001, "ev=0x80228 item live -> handle")
    ev_st["ev"] = 0x8024D
    chk("Q3-OTI-0x8024D", rig2.call(0x6F1E38E0) == 0x80001, "ev=0x8024d item live -> handle")
    obj_4cc[0] = fcc("unit")
    chk("Q3-OTI-NOT-ITEM", rig2.call(0x6F1E38E0) == 0, "target='unit' -> 0")
    obj_4cc[0] = fcc("item")
    rig2.w32(agl2 + 0x20, 1)  # dead flag
    chk("Q3-OTI-DEAD", rig2.call(0x6F1E38E0) == 0, "dead agl[+0x20]!=0 -> 0")
    rig2.w32(agl2 + 0x20, 0)

    # GetSoldItem: player events 0x8030f/0x80315 read [ctx+0x44/+0x48]; unit events 0x80320/0x80326 read [ctx+0x38/+0x3c]
    CTX = ev_st["ctx"]
    rig2.w32(CTX + 0x44, 1); rig2.w32(CTX + 0x48, 2)
    rig2.w32(CTX + 0x38, 0xFFFFFFFF); rig2.w32(CTX + 0x3C, 0xFFFFFFFF)
    for ev_code, exp, tag in [
        (0x8030F, 0x80001, "SELL-PLAYER-0x8030F"),
        (0x80315, 0x80001, "PAWN-PLAYER-0x80315"),
        (0x80320, 0, "SELL-UNIT-EMPTY38"),
        (0x80310, 0, "WRONG-EV-0x80310"),
        (0x80327, 0, "WRONG-EV-0x80327"),
    ]:
        ev_st["ev"] = ev_code
        chk(f"Q3-SOLD-{tag}", rig2.call(0x6F1E4AD0) == exp, f"ev={ev_code:#x} -> {exp:#x}")
    rig2.w32(CTX + 0x38, 3); rig2.w32(CTX + 0x3C, 4)
    for ev_code, tag in [(0x80320, "SELL-UNIT-0x80320"), (0x80326, "PAWN-UNIT-0x80326")]:
        ev_st["ev"] = ev_code
        chk(f"Q3-SOLD-{tag}", rig2.call(0x6F1E4AD0) == 0x80001, f"ev={ev_code:#x} [ctx+0x38/+0x3c] -> handle")


def run_q4(dll_path, chk, lines):
    lines.append("\n## 4. Q4 枚举 3 名（EnumItemsInRect / GetEnumItem / GetFilterItem / 回调 0x6f1e98b0）真字节对拍")
    rig = EmuRig(dll_path)
    GS = rig.alloc(0x80)
    REG = rig.alloc(0x200)
    rig.w32(0x6FBE4238, GS)

    # Pre-allocate real slot stacks for slot 0xd (13) and 0xe (14) inside REG+0x94+slot*0x10
    for slot in (0xD, 0xE):
        base = REG + 0x94 + slot * 0x10
        arr = rig.alloc(16 * 4)
        rig.w32(base + 0x00, 16)  # cap
        rig.w32(base + 0x04, 0)   # count
        rig.w32(base + 0x08, arr) # data
        rig.w32(base + 0x0C, 16)  # grow

    rig.hook(0x6F1C3200, lambda r, _ab: (0, REG))
    rig.hook(0x6F2651D0, lambda r, ab: (2, r.r32(ab)))  # handle == obj ptr for tracing
    rig.hook(0x6F2684E0, lambda r, _ab: (1, 0))
    rig.hook(0x6F2662E0, lambda r, _ab: (1, 0))

    # Direct GetEnumItem / GetFilterItem empty & nested stack push/pop via REAL 0x6f26b980 / 0x6f26b710
    chk("Q4-EMPTY-SLOTS", (rig.call(0x6F1E2170), rig.call(0x6F1E2490)) == (0, 0), "empty -> (0,0)")
    rig.call(0x6F26B980, (0xD, 0x1111, 0), ecx=REG)
    rig.call(0x6F26B980, (0xE, 0x2222, 0), ecx=REG)
    chk("Q4-DEPTH1", (rig.call(0x6F1E2170), rig.call(0x6F1E2490)) == (0x1111, 0x2222), "depth1=(0x1111,0x2222)")
    rig.call(0x6F26B980, (0xD, 0x3333, 0), ecx=REG)
    rig.call(0x6F26B980, (0xE, 0x4444, 0), ecx=REG)
    chk("Q4-DEPTH2", (rig.call(0x6F1E2170), rig.call(0x6F1E2490)) == (0x3333, 0x4444), "nested depth2=(0x3333,0x4444)")
    rig.call(0x6F26B710, (0xD, 1), ecx=REG)
    rig.call(0x6F26B710, (0xE, 1), ecx=REG)
    chk("Q4-POP-RESTORE", (rig.call(0x6F1E2170), rig.call(0x6F1E2490)) == (0x1111, 0x2222), "pop restores outer")
    rig.call(0x6F26B710, (0xD, 1), ecx=REG)
    rig.call(0x6F26B710, (0xE, 1), ecx=REG)
    chk("Q4-POP-EMPTY", (rig.call(0x6F1E2170), rig.call(0x6F1E2490)) == (0, 0), "pop to empty")

    # Test callback 0x6f1e98b0 with real push/pop & filter/action observation
    trace = []
    filter_ret = [1]
    FLT = rig.alloc(0x20)
    FLT_VT = rig.alloc(0x80)
    def stub_filter(r, _ab):
        # Peek real GetFilterItem / GetEnumItem inside filter!
        arr_e = r.r32(REG + 0x94 + 0xE * 0x10 + 8)
        cnt_e = r.r32(REG + 0x94 + 0xE * 0x10 + 4)
        top_e = r.r32(arr_e + (cnt_e - 1) * 4) if cnt_e else 0
        trace.append(("filter", top_e, filter_ret[0]))
        return (0, filter_ret[0])
    rig.w32(FLT_VT + 0x78, rig.make_stub(stub_filter))
    rig.w32(FLT, FLT_VT)

    def stub_action(r, _ab):
        arr_d = r.r32(REG + 0x94 + 0xD * 0x10 + 8)
        cnt_d = r.r32(REG + 0x94 + 0xD * 0x10 + 4)
        top_d = r.r32(arr_d + (cnt_d - 1) * 4) if cnt_d else 0
        arr_e = r.r32(REG + 0x94 + 0xE * 0x10 + 8)
        cnt_e = r.r32(REG + 0x94 + 0xE * 0x10 + 4)
        top_e = r.r32(arr_e + (cnt_e - 1) * 4) if cnt_e else 0
        trace.append(("action", top_d, top_e))
        return (5, 0)
    rig.hook(0x6F1DA9A0, stub_action)
    rig.hook(0x6F044150, lambda r, _ab: (0, 0xCAFE0001))

    def mk_obj(tag4cc, owned):
        o = rig.alloc(0xA0)
        vt = rig.alloc(0x40)
        rig.w32(vt + 0x1C, rig.make_stub(lambda r, _ab, t=tag4cc: (0, t)))
        rig.w32(o, vt)
        rig.w32(o + 0x8C, 1 if owned else 0xFFFFFFFF)
        rig.w32(o + 0x90, 2 if owned else 0xFFFFFFFF)
        return o

    o_unit = mk_obj(fcc("unit"), False)
    o_owned = mk_obj(fcc("item"), True)
    o_ground = mk_obj(fcc("item"), False)

    CTX = rig.alloc(0x20)
    rig.w32(CTX + 0x00, 0x555)
    rig.w32(CTX + 0x04, FLT)
    rig.w32(CTX + 0x08, REG)
    rig.w32(CTX + 0x0C, 0x666)

    rig.call(0x6F1E98B0, (), ecx=o_unit, edx=CTX)
    chk("Q4-CB-SKIP-NONITEM", len(trace) == 0, "non-'item' skipped")
    rig.call(0x6F1E98B0, (), ecx=o_owned, edx=CTX)
    chk("Q4-CB-SKIP-OWNED", len(trace) == 0, "owned 'item' skipped")
    filter_ret[0] = 0
    rig.call(0x6F1E98B0, (), ecx=o_ground, edx=CTX)
    chk("Q4-CB-FILTER-FALSE", trace == [("filter", o_ground, 0)] and (rig.call(0x6F1E2170), rig.call(0x6F1E2490)) == (0, 0), "filter=0 skips action and pops 0xe")
    trace.clear()
    filter_ret[0] = 1
    rig.call(0x6F1E98B0, (), ecx=o_ground, edx=CTX)
    chk("Q4-CB-FILTER-TRUE", trace == [("filter", o_ground, 1), ("action", o_ground, o_ground)] and (rig.call(0x6F1E2170), rig.call(0x6F1E2490)) == (0, 0), "filter=1 runs action with both 0xd/0xe and cleans up")
    trace.clear()
    rig.w32(CTX + 0x04, 0)  # null filter -> unconditional pass
    rig.call(0x6F1E98B0, (), ecx=o_ground, edx=CTX)
    chk("Q4-CB-NULL-FILTER", trace == [("action", o_ground, o_ground)], "null filter runs action directly")

    # EnumItemsInRect wrapper: nil rect vs valid rect -> 0x6f02f3f0(edx=0x4f70000, cb=0x6f1e98b0)
    RECT = rig.alloc(0x40)
    rig.wf(RECT + 0x24, -100.0); rig.wf(RECT + 0x28, -200.0); rig.wf(RECT + 0x2C, 300.0); rig.wf(RECT + 0x30, 400.0)
    enum_calls = []
    rig.hook(0x6F1D0790, lambda r, _ab: (0, RECT if r.reg(xr.UC_X86_REG_ECX) == 0x3001 else 0))
    rig.hook(0x6F1CEC10, lambda r, _ab: (0, 0))
    rig.hook(0x6F269690, lambda r, _ab: (1, 0))
    rig.hook(0x6F1D4200, lambda r, _ab: (r.w32(r.reg(xr.UC_X86_REG_ECX), 0) or (1, r.reg(xr.UC_X86_REG_ECX))))
    rig.hook(0x6F02F3F0, lambda r, ab: (
        enum_calls.append((
            r.reg(xr.UC_X86_REG_EDX),
            r.r32(ab + 8),
            tuple(u2f(r.r32(r.reg(xr.UC_X86_REG_ECX) + i * 4)) for i in range(4)),
        )) or (4, 0)
    ))
    rig.call(0x6F1E0230, (0, 0, 0))
    chk("Q4-WRAP-NILRECT", len(enum_calls) == 0, "EnumItemsInRect(0) no-op")
    rig.call(0x6F1E0230, (0x3001, 0, 0))
    chk("Q4-WRAP-RECT", enum_calls == [(0x4F70000, 0x6F1E98B0, (-100.0, -200.0, 300.0, 400.0))], f"got={enum_calls}")


def run_q5(dll_path, chk, lines):
    lines.append("\n## 5. Q5 RemoveItemFromStock 对账 ＋ U-I15 计时器四原语与三余体真字节对拍")
    # 5a. RemoveItemFromStock -> real SellItem_RemoveItemFromStock@0x6f40eaf0
    rig = EmuRig(dll_path)
    UNIT = rig.alloc(0x80)
    ABIL = rig.alloc(0x500)
    ID_P = fcc("phea")
    rig.w32(ABIL + 0xCC + 4 * 2, ID_P)   # slot 2 has 'phea'
    rig.w32(ABIL + 0x98 + 4 * 2, 1)      # sold-out flag bit0
    cancel_log, refresh_log = [], []
    rig.hook(0x6F1D1550, lambda r, _ab: (0, UNIT if r.reg(xr.UC_X86_REG_ECX) == 0x4001 else 0))
    rig.hook(0x6F46F440, lambda r, ab: (5, ABIL if r.r32(ab) == fcc("Asid") else 0))
    rig.hook(0x6F0434F0, lambda r, _ab: (cancel_log.append(r.reg(xr.UC_X86_REG_ECX)) or (0, 0)))
    rig.hook(0x6F3E4860, lambda r, _ab: (refresh_log.append(r.reg(xr.UC_X86_REG_ECX)) or (0, 0)))
    rig.call(0x6F1F2D40, (0, ID_P))
    chk("Q5-REMSTOCK-NIL", rig.r32(ABIL + 0xCC + 8) == ID_P, "nil unit no-op")
    rig.call(0x6F1F2D40, (0x4001, ID_P))
    chk("Q5-REMSTOCK-HIT",
        rig.r32(ABIL + 0xCC + 8) == 0 and rig.r32(ABIL + 0x98 + 8) == 0 and
        cancel_log == [ABIL + 0x1C4 + 2 * 0x1C] and refresh_log == [ABIL],
        "slot2 id=0, flag=0, cancel D[2], refresh")

    # 5b. U-I15 Timer 4 primitives (0x6f0437e0 -> real 0x6f0430d0, 0x6f043600, 0x6f043900, 0x6f0434f0)
    rig_t = EmuRig(dll_path)
    # Run REAL CRT initializer 0x6f002120 to populate [0x6fbb8324] = 120.0f!
    rig_t.call(0x6F002120)
    chk("Q5-TIMER-CRT120", rig_t.r32(0x6FBB8324) == f2u(120.0), f"[0x6fbb8324]={u2f(rig_t.r32(0x6FBB8324))}")

    MGR = rig_t.alloc(0x80)
    Q_MAIN = rig_t.alloc(0x80)
    Q_ALT = rig_t.alloc(0x80)
    rig_t.wf(Q_MAIN + 0x40, 100.0)  # now = 100.0
    rig_t.wf(Q_ALT + 0x40, 200.0)
    rig_t.w32(MGR + 0x40, Q_MAIN)
    rig_t.w32(MGR + 0x44, Q_ALT)
    rig_t.w32(0x6FBB82BC, MGR)

    enq_log = []
    def stub_enq(r, ab):
        q = r.reg(xr.UC_X86_REG_ECX)
        dur = u2f(r.r32(ab + 8))
        exp_t = u2f(r.r32(r.r32(ab + 12)))
        node = r.alloc(0x20)
        r.wf(node + 0x04, exp_t)
        r.wf(node + 0x08, dur)
        r.w32(node + 0x0C, q)
        r.w32(node + 0x10, 0)
        enq_log.append((q == Q_ALT, round(dur, 5), round(exp_t, 5), node))
        return (5, node)
    rig_t.hook(0x6F043670, stub_enq)
    rig_t.hook(0x6F037CA0, lambda r, ab: (r.w32(r.reg(xr.UC_X86_REG_ECX), 0) or (1, r.reg(xr.UC_X86_REG_ECX))))
    rig_t.hook(0x6F02FBF0, lambda r, _ab: (0, 0))

    TMR = rig_t.alloc(0x40)
    rig_t.w32(TMR + 0x00, 0x6F952AA0)  # real CTimer vtable!
    OUT = rig_t.alloc(4)
    DUR = rig_t.alloc(4)

    # Unarmed GetDuration / GetRemaining -> 0.0
    rig_t.call(0x6F043600, (OUT,), ecx=TMR)
    d0 = u2f(rig_t.r32(OUT))
    rig_t.call(0x6F043900, (OUT,), ecx=TMR)
    r0 = u2f(rig_t.r32(OUT))
    chk("Q5-TMR-UNARMED", (d0, r0) == (0.0, 0.0), "unarmed dur/rem == (0.0, 0.0)")

    # Short arm (10.0s, periodic=0, alt=0)
    rig_t.wf(DUR, 10.0)
    rig_t.call(0x6F0437E0, (DUR, 0xD01C1, 0, 0, 0), ecx=TMR)
    n_short = rig_t.r32(TMR + 0x0C)
    rig_t.call(0x6F043600, (OUT,), ecx=TMR); d_short = u2f(rig_t.r32(OUT))
    rig_t.wf(Q_MAIN + 0x40, 103.5)
    rig_t.call(0x6F043900, (OUT,), ecx=TMR); r_short = u2f(rig_t.r32(OUT))
    chk("Q5-TMR-SHORT",
        rig_t.r16(TMR + 0x14) == 0 and (rig_t.r32(TMR + 0x10) & 0x10) == 0 and
        abs(d_short - 10.0) < 1e-4 and abs(r_short - 6.5) < 1e-4,
        f"chunks=0 dur={d_short} rem={r_short}")

    # Tiny arm (0.0s -> clamped to 0.0001f = [0x6fb59394])
    rig_t.wf(Q_MAIN + 0x40, 100.0)
    rig_t.wf(DUR, 0.0)
    rig_t.call(0x6F0437E0, (DUR, 0xD01C1, 0, 0, 0), ecx=TMR)
    chk("Q5-TMR-TINY-CLAMP", abs(enq_log[-1][1] - 0.0001) < 1e-6, f"0.0s clamped to {enq_log[-1][1]}")

    # Long arm (250.5s -> 2 chunks of 120s + 10.5s tail; bit4=0x10; node flag|=1)
    rig_t.wf(Q_MAIN + 0x40, 100.0)
    rig_t.wf(DUR, 250.5)
    rig_t.call(0x6F0437E0, (DUR, 0xD01C1, 0, 0, 0), ecx=TMR)
    n_long = rig_t.r32(TMR + 0x0C)
    rig_t.call(0x6F043600, (OUT,), ecx=TMR); d_long = u2f(rig_t.r32(OUT))
    rig_t.wf(Q_MAIN + 0x40, 120.0)  # 20s elapsed in chunk 2 -> rem = (2-1)*120 + (220-120) + 10.5 = 230.5
    rig_t.call(0x6F043900, (OUT,), ecx=TMR); r_long2 = u2f(rig_t.r32(OUT))
    rig_t.w16(TMR + 0x16, 1)        # chunk 1 -> rem = 0 + 100 + 10.5 = 110.5
    rig_t.call(0x6F043900, (OUT,), ecx=TMR); r_long1 = u2f(rig_t.r32(OUT))
    rig_t.w16(TMR + 0x16, 0)        # tail chunk -> rem = 100.0
    rig_t.call(0x6F043900, (OUT,), ecx=TMR); r_long0 = u2f(rig_t.r32(OUT))
    chk("Q5-TMR-LONG-250.5",
        rig_t.r16(TMR + 0x14) == 2 and (rig_t.r32(TMR + 0x10) & 0x10) == 0x10 and
        (rig_t.r32(n_long + 0x10) & 1) == 1 and
        abs(d_long - 250.5) < 1e-3 and abs(r_long2 - 230.5) < 1e-3 and
        abs(r_long1 - 110.5) < 1e-3 and abs(r_long0 - 100.0) < 1e-3,
        f"chunks=2 dur={d_long} rem2/1/0={r_long2}/{r_long1}/{r_long0}")

    # Cancel@0x6f0434f0: sets [node+0x10]|=0x10000, clears +0xc/+8, clears flags bit1|bit2
    rig_t.w32(TMR + 0x10, 0x16)
    rig_t.call(0x6F0434F0, (), ecx=TMR)
    chk("Q5-TMR-CANCEL",
        (rig_t.r32(n_long + 0x10) & 0x10000) == 0x10000 and
        rig_t.r32(TMR + 0x0C) == 0 and rig_t.r32(TMR + 0x10) == 0x10,
        f"node_flag={rig_t.r32(n_long + 0x10):#x}, tmr_flag={rig_t.r32(TMR + 0x10):#x}")

    # 5c. SellItem_OtherEvents@0x6f4063c0 & Stock_IsFull@0x6f3d3590
    rig_o = EmuRig(dll_path)
    OA = rig_o.alloc(0x40)
    OA_VT = rig_o.alloc(0x400)
    v324_ret, v328_cnt = [1], [0]
    rig_o.w32(OA_VT + 0x324, rig_o.make_stub(lambda r, _ab: (0, v324_ret[0])))
    rig_o.w32(OA_VT + 0x328, rig_o.make_stub(lambda r, _ab: (v328_cnt.__setitem__(0, v328_cnt[0] + 1) or (0, 0))))
    rig_o.w32(OA, OA_VT)
    EVT = rig_o.alloc(0x20)
    for k, v324, exp_r, exp_c, tag in [
        (0xD0008, 1, 1, 1, "0xd0008-run"),
        (0xD000A, 0, 1, 1, "0xd000a-skip"),
        (0xD01A2, 1, 1, 1, "0xd01a2-noop1"),
        (0xD0099, 1, 0, 1, "other-ret0"),
    ]:
        v324_ret[0] = v324
        rig_o.w32(EVT + 8, k)
        rv = rig_o.call(0x6F4063C0, (EVT,), ecx=OA)
        chk(f"Q5-OTHER-{tag}", rv == exp_r and v328_cnt[0] == exp_c, f"key={k:#x} -> {rv}, v328={v328_cnt[0]}")

    # Stock_IsFull@0x6f3d3590: |[ecx+4] - *edx| < 0.001f (strict, exact 1-ulp boundary at 0x3a83126e/6f)
    SV, MX = rig_o.alloc(0x10), rig_o.alloc(4)
    rig_o.wf(MX, 3.0)
    for cur_v, exp_f, tag in [
        (2.9995, 1, "below-eps"),
        (3.0005, 1, "above-eps-abs"),
        (2.999, 1, "f32-diff-0.00099993-lt-eps"),
        (2.998999, 0, "f32-diff-0.00100088-gt-eps"),
        (2.0, 0, "far"),
    ]:
        rig_o.wf(SV + 4, cur_v)
        rv = rig_o.call(0x6F3D3590, (), ecx=SV, edx=MX)
        chk(f"Q5-STOCKFULL-{tag}", rv == exp_f, f"cur={cur_v} max=3.0 -> {rv}")
    rig_o.wf(MX, 0.0)
    rig_o.w32(SV + 4, 0x3A83126E)  # 1 ulp below 0.001f
    chk("Q5-STOCKFULL-ULP-BELOW", rig_o.call(0x6F3D3590, (), ecx=SV, edx=MX) == 1, "diff=0x3a83126e -> 1")
    rig_o.w32(SV + 4, 0x3A83126F)  # exact 0.001f (strict < -> 0)
    chk("Q5-STOCKFULL-ULP-EXACT", rig_o.call(0x6F3D3590, (), ecx=SV, edx=MX) == 0, "diff=0x3a83126f (exact eps) -> 0")

    # 5d. Unit_EmitSellItem@0x6f65f2d0 -> player 0x8030f (via real 0x6f243fd0) + unit 0x80320
    rig_s = EmuRig(dll_path)
    SHOP = rig_s.alloc(0x40); BUYER = rig_s.alloc(0x40); ITM = rig_s.alloc(0x40); PLR = rig_s.alloc(0x40)
    for o, p1, p2 in [(PLR, 10, 11), (SHOP, 20, 21), (BUYER, 30, 31), (ITM, 40, 41)]:
        rig_s.w32(o + 0x0C, p1); rig_s.w32(o + 0x10, p2)
    agl_map = {}
    for p1, p2, a, b in [(10, 11, 101, 102), (20, 21, 201, 202), (30, 31, 301, 302), (40, 41, 401, 402)]:
        rec = rig_s.alloc(0x20)
        rig_s.w32(rec + 0x0C, 0x2B61676C); rig_s.w32(rec + 0x14, a); rig_s.w32(rec + 0x18, b)
        agl_map[(p1, p2)] = rec
    rig_s.hook(0x6F037350, lambda r, _ab: (0, agl_map.get((r.reg(xr.UC_X86_REG_ECX), r.reg(xr.UC_X86_REG_EDX)), 0)))
    rig_s.hook(0x6F668890, lambda r, _ab: (0, PLR))
    rig_s.hook(0x6F0566D0, lambda r, _ab: (1, 1))
    # Factory returns a fake event ctx with refcount=2 and vt+0x1c returning matching 4cc
    p_ctx, u_ctx = rig_s.alloc(0x60), rig_s.alloc(0x60)
    ev_vt = rig_s.alloc(0x40)
    ev_4cc = [0]
    rig_s.w32(ev_vt + 0x1C, rig_s.make_stub(lambda r, _ab: (0, ev_4cc[0])))
    for c in (p_ctx, u_ctx):
        rig_s.w32(c, ev_vt); rig_s.w32(c + 4, 2)
    fac_box = rig_s.alloc(0x60)
    fac_turn = [0]
    rig_s.hook(0x6F0219F0, lambda r, _ab: (ev_4cc.__setitem__(0, r.reg(xr.UC_X86_REG_ECX)) or (0, fac_box)))
    rig_s.hook(0x6F038B20, lambda r, _ab: (1, 0))
    def stub_fac(r, _ab):
        ctx = p_ctx if fac_turn[0] == 0 else u_ctx
        fac_turn[0] += 1
        r.w32(fac_box + 0x54, ctx)
        return (1, fac_box)
    rig_s.hook(0x6F1012B0, stub_fac)
    rig_s.hook(0x6F02FBF0, lambda r, _ab: (0, 1))
    fired = []
    rig_s.hook(0x6F245080, lambda r, ab: (fired.append(("player", r.r32(ab), r.r32(ab + 4))) or (2, 0)))
    rig_s.hook(0x6F65D6E0, lambda r, ab: (fired.append(("unit", r.r32(ab), r.r32(ab + 4))) or (2, 0)))
    rig_s.call(0x6F65F2D0, (BUYER, ITM), ecx=SHOP)
    chk("Q5-EMIT-SELL-KEYS", fired == [("player", 0x8030F, p_ctx), ("unit", 0x80320, u_ctx)], f"fired={fired}")
    chk("Q5-EMIT-SELL-SLOTS",
        (rig_s.r32(p_ctx + 0x44), rig_s.r32(p_ctx + 0x48)) == (401, 402) and
        (rig_s.r32(u_ctx + 0x38), rig_s.r32(u_ctx + 0x3C)) == (401, 402),
        "p_ctx[+0x44/+0x48] & u_ctx[+0x38/+0x3c] both carry item (401,402) matching GetSoldItem")
