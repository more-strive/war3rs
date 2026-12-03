#!/usr/bin/env python3
"""probe_e0309_item2_static.py — E-0309 增补五（ITEM2-EV）静态指令与表结构指纹探针

覆盖对局线物品族余留 33 名 TableUnsupported native 及相关核函数：
  - 二进制身份校验（Game.dll / War3.exe SHA-256）＋ 33 名 native 入口 VA 清单与 ROSTER_SHA1；
  - Q1: 库存环 6 名 native 外壳＋11 个内部体关键指令/跳转/调用目标指纹；
  - Q2: 使用与掉落 6 名 native 外壳＋CItem_GetOrder(0x6f63ab40)/CItem_GetSlot(0x6f63ada0)＋三派发器指纹；
  - Q3: 读写族 15 名＋事件取值 2 名（含 CItem vtable +0x64/+0x80/+0x84/+0xa8、GetSoldItem 4 键跳表、CItemDB 偏移）；
  - Q4: EnumItemsInRect(0x6f1e0230) 掩码 0x4f70000、回调 0x6f1e98b0、GetEnumItem(0xd)/GetFilterItem(0xe) 槽位；
  - Q5: RemoveItemFromStock(0x6f1f2d40)→'Asid'→0x6f40eaf0 对账＋U-I15 计时器四原语与三余体指纹。

用法：
  python -I evidence/parsers/probe_e0309_item2_static.py [--write]
"""

import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, ".local", "pylib"))

import capstone  # noqa: E402

GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3_EXE = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0309-item2-static.txt")

EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_EXE_SHA256 = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

# 33 target natives (sorted by name, exact VAs from Game.dll JassRegisterNative / native_table.rs)
TARGET_NATIVES = [
    ("EnumItemsInRect", "(Hrect;Hboolexpr;C)V", 0x6F1E0230),
    ("GetEnumItem", "()Hitem;", 0x6F1E2170),
    ("GetFilterItem", "()Hitem;", 0x6F1E2490),
    ("GetItemLevel", "(Hitem;)I", 0x6F1E2C00),
    ("GetItemName", "(Hitem;)S", 0x6F1E2C20),
    ("GetItemPlayer", "(Hitem;)Hplayer;", 0x6F1E2C50),
    ("GetItemType", "(Hitem;)Hitemtype;", 0x6F1E2CA0),
    ("GetOrderTargetItem", "()Hitem;", 0x6F1E38E0),
    ("GetSoldItem", "()Hitem;", 0x6F1E4AD0),
    ("IsItemIdPawnable", "(I)B", 0x6F1E7BE0),
    ("IsItemIdPowerup", "(I)B", 0x6F1E7BF0),
    ("IsItemIdSellable", "(I)B", 0x6F1E7C00),
    ("IsItemSellable", "(Hitem;)B", 0x6F1E7CB0),
    ("RemoveItemFromStock", "(Hunit;I)V", 0x6F1F2D40),
    ("SetItemDropID", "(Hitem;I)V", 0x6F1F5BB0),
    ("SetItemInvulnerable", "(Hitem;B)V", 0x6F1F5C30),
    ("SetItemPawnable", "(Hitem;B)V", 0x6F1F5C50),
    ("SetItemPlayer", "(Hitem;Hplayer;B)V", 0x6F1F5C80),
    ("SetItemPosition", "(Hitem;RR)V", 0x6F1F5CB0),
    ("SetItemUserData", "(Hitem;I)V", 0x6F1F5D70),
    ("SetItemVisible", "(Hitem;B)V", 0x6F1F5D90),
    ("UnitAddItem", "(Hunit;Hitem;)B", 0x6F1FA610),
    ("UnitAddItemToSlotById", "(Hunit;II)B", 0x6F1FA7B0),
    ("UnitDropItemPoint", "(Hunit;Hitem;RR)B", 0x6F1FAC20),
    ("UnitDropItemSlot", "(Hunit;Hitem;I)B", 0x6F1FAC80),
    ("UnitDropItemTarget", "(Hunit;Hitem;Hwidget;)B", 0x6F1FACF0),
    ("UnitHasItem", "(Hunit;Hitem;)B", 0x6F1FAD90),
    ("UnitItemInSlot", "(Hunit;I)Hitem;", 0x6F1FAF50),
    ("UnitRemoveItem", "(Hunit;Hitem;)V", 0x6F1FB170),
    ("UnitRemoveItemFromSlot", "(Hunit;I)Hitem;", 0x6F1FB1B0),
    ("UnitUseItem", "(Hunit;Hitem;)B", 0x6F1FB430),
    ("UnitUseItemPoint", "(Hunit;Hitem;RR)B", 0x6F1FB4A0),
    ("UnitUseItemTarget", "(Hunit;Hitem;Hwidget;)B", 0x6F1FB510),
]


class PeImage:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        self.sha256 = hashlib.sha256(self.data).hexdigest()
        pe_off = struct.unpack_from("<I", self.data, 0x3C)[0]
        nsec = struct.unpack_from("<H", self.data, pe_off + 6)[0]
        opt_sz = struct.unpack_from("<H", self.data, pe_off + 20)[0]
        self.img_base = struct.unpack_from("<I", self.data, pe_off + 24 + 28)[0]
        sec_off = pe_off + 24 + opt_sz
        self.secs = []
        for i in range(nsec):
            o = sec_off + i * 40
            vsz, vaddr, rsz, rptr = struct.unpack_from("<IIII", self.data, o + 8)
            self.secs.append((vaddr, max(vsz, rsz), rptr, rsz))
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def read(self, va, n):
        rva = va - self.img_base
        for vaddr, _span, rptr, rsz in self.secs:
            if vaddr <= rva < vaddr + rsz:
                off = rptr + (rva - vaddr)
                return self.data[off : off + n]
        raise ValueError(f"VA {va:#x} unmapped")

    def r32(self, va):
        return struct.unpack("<I", self.read(va, 4))[0]

    def rf32(self, va):
        return struct.unpack("<f", self.read(va, 4))[0]

    def rcstr(self, va, limit=96):
        return self.read(va, limit).split(b"\x00", 1)[0].decode("ascii", "replace")

    def disasm(self, va, span=0x300):
        buf = self.read(va, span)
        out = []
        for insn in self.md.disasm(buf, va):
            if insn.mnemonic == "int3" and out:
                break
            out.append((insn.address, insn.mnemonic, insn.op_str))
            if insn.mnemonic in ("ret", "jmp") and insn.address > va:
                nxt = self.read(insn.address + insn.size, 1)
                if nxt in (b"\xcc", b"\x90"):
                    break
        return out

    def disasm_text(self, va, span=0x300):
        return "\n".join(f"{a:#010x}: {m} {o}".strip() for a, m, o in self.disasm(va, span))


def main():
    write_mode = "--write" in sys.argv
    pe = PeImage(GAME_DLL)
    exe_sha = hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest()

    lines = []
    checks = []

    def chk(tag, cond, detail):
        checks.append((tag, bool(cond), detail))
        st = "PASS" if cond else "FAIL"
        lines.append(f"[{st}] {tag}: {detail}")

    lines.append("# E-0309 增补五（ITEM2-EV）静态指令与表结构指纹摘要")
    lines.append(f"Game.dll sha256: {pe.sha256}")
    lines.append(f"War3.exe sha256: {exe_sha}")

    chk("BIN-GAME", pe.sha256 == EXPECTED_GAME_SHA256, f"sha256={pe.sha256}")
    chk("BIN-EXE", exe_sha == EXPECTED_EXE_SHA256, f"sha256={exe_sha}")

    # 1. Roster SHA-1 & exact JassRegisterNative presence check
    roster_str = "\n".join(f"{n}|{sig}|{va:#010x}" for n, sig, va in TARGET_NATIVES)
    roster_sha1 = hashlib.sha1(roster_str.encode("utf-8")).hexdigest()
    lines.append(f"\n## 0. 33 名目标 native 清单（ROSTER_SHA1 = {roster_sha1}）")
    chk("ROSTER-COUNT", len(TARGET_NATIVES) == 33, f"count={len(TARGET_NATIVES)}")

    # Verify each native registration site in Game.dll .text:
    #   68 <sig_va> | ba <name_va> | b9 <fn_va> | e8 <rel32 -> 0x6f7e3710>
    vaddr0, _span0, rptr0, rsz0 = pe.secs[0]
    text_bytes = pe.data[rptr0 : rptr0 + rsz0]
    missing_vas = []
    for name, sig, va in TARGET_NATIVES:
        pat = b"\xb9" + struct.pack("<I", va) + b"\xe8"
        idx = text_bytes.find(pat)
        ok_site = False
        site_va = 0
        if idx != -1 and idx >= 10:
            site_va = pe.img_base + vaddr0 + idx
            rel = struct.unpack_from("<i", text_bytes, idx + 6)[0]
            callee = (site_va + 10 + rel) & 0xFFFFFFFF
            if (callee == 0x6F7E3710 and text_bytes[idx - 10] == 0x68 and text_bytes[idx - 5] == 0xBA):
                sig_va = struct.unpack_from("<I", text_bytes, idx - 9)[0]
                name_va = struct.unpack_from("<I", text_bytes, idx - 4)[0]
                ok_site = (pe.rcstr(name_va) == name and pe.rcstr(sig_va) == sig)
        if not ok_site:
            missing_vas.append(name)
        lines.append(f"  {name:24s} {sig:24s} {va:#010x} (reg_site={site_va:#010x} ok={'Y' if ok_site else 'N'})")
    chk("ROSTER-REG-SITES", len(missing_vas) == 0, f"verified=33/{len(TARGET_NATIVES)}, missing={missing_vas}")

    # 2. Q1: Inventory 6 native wrappers + internal bodies
    lines.append("\n## 1. Q1 库存环 6 名 native 外壳与内部体指纹")
    t_add = pe.disasm_text(0x6F1FA610, 0x100)
    chk("Q1-UNITADD-CALLS",
        all(x in t_add for x in ["0x6f1d1550", "0x6f1cfc50", "0x6f6518d0", "0x6f651470",
                                 "0x6f1e2a90", "0x6f1b9690", "0x6f037810", "0x6f6775b0", "0x6f64be90"]),
        "UnitAddItem@0x6f1fa610 含 HasInv/CanAdd(1,pwr,0)/原持有者先 Unit_RemoveItem/Unit_AddItem(1)")

    t_addslot = pe.disasm_text(0x6F1FA7B0, 0xC0)
    chk("Q1-ADDSLOTBYID-ORDER",
        all(x in t_addslot for x in ["0x6f63a040", "0x6f6518d0", "0x6f651470", "or dword ptr [edi + 0x20], 0x100", "0x6f64bf00"]),
        "UnitAddItemToSlotById@0x6f1fa7b0 先 CreateItem_core 再门控，置 0x100 后调 0x6f64bf00")

    t_rem = pe.disasm_text(0x6F1FB170, 0x50)
    chk("Q1-UNITREM",
        all(x in t_rem for x in ["0x6f1d1550", "0x6f6518d0", "0x6f1cfc50", "0x6f6775b0"]),
        "UnitRemoveItem@0x6f1fb170 -> HasInv -> Unit_RemoveItem@0x6f6775b0")

    t_remslot = pe.disasm_text(0x6F1FB1B0, 0x70)
    chk("Q1-UNITREMSLOT",
        all(x in t_remslot for x in ["0x6f1d1550", "0x6f6518d0", "0x6f677620", "0x6f3599f0", "0x6f2651d0"]),
        "UnitRemoveItemFromSlot@0x6f1fb1b0 -> 0x6f677620 -> 0x6f3599f0 -> 0x6f2651d0")

    t_has = pe.disasm_text(0x6F1FAD90, 0x50)
    chk("Q1-UNITHAS",
        all(x in t_has for x in ["0x6f1d1550", "0x6f6518d0", "0x6f1cfc50", "0x6f66a800"]),
        "UnitHasItem@0x6f1fad90 -> Unit_HasItem_core@0x6f66a800 (-> AInv_HasItem@0x6f52b590)")

    t_inslot = pe.disasm_text(0x6F1FAF50, 0x60)
    chk("Q1-UNITINSLOT",
        all(x in t_inslot for x in ["0x6f1d1550", "0x6f6518d0", "0x6f6678b0", "0x6f2651d0"]),
        "UnitItemInSlot@0x6f1faf50 -> Unit_ItemInSlot_core@0x6f6678b0 (-> AInv_GetSlot@0x6f53bbf0)")

    t_uadd = pe.disasm_text(0x6F64BE90, 0x80)
    chk("Q1-CORE-UADD",
        all(x in t_uadd for x in ["0x1f8", "0x6f651470", "0x6f524800", "0x6f54e550"]),
        "Unit_AddItem@0x6f64be90 powerup 分流 AInv_AddItem/AInv_UsePowerup")

    t_uaddslot = pe.disasm_text(0x6F64BF00, 0xD0)
    chk("Q1-CORE-UADDSLOT",
        all(x in t_uaddslot for x in ["0x6f3f74d0", "0x6fbb81d4", "0x800", "0x6f651470", "0x6f524870", "0x6f54e550"]),
        "Unit_AddItemToSlot@0x6f64bf00 合并 DataC!=0 && bit11 -> AInv_UsePowerup, 否则 AInv_AddToSlot")

    t_add2slot = pe.disasm_text(0x6F524870, 0x250)
    chk("Q1-CORE-AINV-ADD2SLOT",
        all(x in t_add2slot for x in ["0x6f53b1e0", "jl 0x6f5248bc", "0x6f53bbf0", "0x6f6387f0",
                                      "0x6f639ed0", "0x6f63d950", "0x6f65d5c0", "0x6f9faebc"]),
        "AInv_AddToSlot@0x6f524870 有符号 jl / CItem_Activate / 冷却组同步 / 音效 ItemGet / 非幻象发 PICKUP")

    t_getslot = pe.disasm_text(0x6F53BBF0, 0x50)
    chk("Q1-CORE-AINV-GETSLOT",
        all(x in t_getslot for x in ["0x6f53b1e0", "jb 0x6f53bc09", "0x6f044150"]),
        "AInv_GetSlot@0x6f53bbf0 无符号 jb 越界含负数返 0，slot_i = +0x70 + i*0xc")

    t_ainvrem = pe.disasm_text(0x6F549070, 0x190)
    chk("Q1-CORE-AINV-REM",
        all(x in t_ainvrem for x in ["0x6f53bbf0", "0x6f63d220", "0x6f639e60", "0xffffffff"]),
        "AInv_RemoveItem@0x6f549070 倒序扫槽 / CItem_Detach / 冷却回写 0x6f639e60 / 清槽 -1")

    t_act = pe.disasm_text(0x6F6387F0, 0x400)
    chk("Q1-CORE-ACTIVATE",
        all(x in t_act for x in ["0x2b61676c", "0x6f9b7c08", "cmp ecx, 4", "0x6f65d5c0", "0x6f63a1f0", "0x6f638be0"]),
        "CItem_Activate@0x6f6387f0 分隔符 0x6f9b7c08(' ,-_\\t') 4 槽上限 / powerup 销毁 / 失败回滚")
    chk("Q1-STR-SEP-ITEMGET",
        pe.rcstr(0x6F9B7C08) == " ,-_\t" and pe.rcstr(0x6F9FAEBC) == "ItemGet",
        f"sep={pe.rcstr(0x6F9B7C08)!r}, snd={pe.rcstr(0x6F9FAEBC)!r}")

    t_det = pe.disasm_text(0x6F63D220, 0xB0)
    chk("Q1-CORE-DETACH",
        all(x in t_det for x in ["0x6f65c8b0", "0x6f471160", "0xffffffff"]),
        "CItem_Detach@0x6f63d220 发 DROP -> 倒序卸能力 -> 清 [+0x8c/+0x90]=-1")

    # 3. Q2: Use & Drop 6 natives + CItem_GetOrder
    lines.append("\n## 2. Q2 使用与掉落 6 名 native 派发边界与 CItem_GetOrder")
    t_dp = pe.disasm_text(0x6F1FAC20, 0x70)
    chk("Q2-DROP-POINT",
        all(x in t_dp for x in ["0x6f6518d0", "0x6f66a800", "push 0xd0021", "0x6f1e9140"]),
        "UnitDropItemPoint@0x6f1fac20 -> 0x6f1e9140(order=0xd0021)")

    t_ds = pe.disasm_text(0x6F1FAC80, 0x80)
    chk("Q2-DROP-SLOT",
        all(x in t_ds for x in ["js 0x6f1face6", "0x6f66dfe0", "jge 0x6f1face6", "lea eax, [edi + 0xd0022]", "0x6f1e96c0"]),
        "UnitDropItemSlot@0x6f1fac80 检 0<=slot<GetInvSize -> 0x6f1e96c0(order=0xd0022+slot)")

    t_dt = pe.disasm_text(0x6F1FACF0, 0x80)
    chk("Q2-DROP-TARGET",
        all(x in t_dt for x in ["0x6f66a800", "0x6f1d17d0", "push 0xd0021", "0x6f1e91f0"]),
        "UnitDropItemTarget@0x6f1facf0 检 CWidget(0x6f1d17d0) -> 0x6f1e91f0(order=0xd0021)")

    t_dt_disp = pe.disasm_text(0x6F1E91F0, 0x130)
    chk("Q2-DROP-TARGET-FALLBACK",
        all(x in t_dt_disp for x in ["0x6f680780", "0x6f6806d0", "0x6f67e540", "0x6f662bf0", "cmp eax, 0xdc"]),
        "0x6f1e91f0 目标门 0x6f680780(0/0xdc) 失败时降级点门 0x6f6806d0(0/0xdc) 造单 0x6f67e540")

    t_ui = pe.disasm_text(0x6F1FB430, 0x80)
    t_up = pe.disasm_text(0x6F1FB4A0, 0x80)
    t_ut = pe.disasm_text(0x6F1FB510, 0x90)
    chk("Q2-USE-THREE",
        ("0x6f63ab40" in t_ui and "0x6f1e90d0" in t_ui) and
        ("0x6f63ab40" in t_up and "0x6f1e94b0" in t_up) and
        ("0x6f1d17d0" in t_ut and "0x6f63ab40" in t_ut and "0x6f1e9710" in t_ut),
        "UnitUseItem/Point/Target -> CItem_GetOrder(0) -> 0x6f1e90d0/0x6f1e94b0/0x6f1e9710")

    t_getord = pe.disasm_text(0x6F63AB40, 0x130)
    order_none = pe.r32(0x6FA4A5D8)
    aasp_4cc = pe.r32(0x6F3F8310 + 1)  # mov eax, 0x41417370
    chk("Q2-GETORDER-CORE",
        order_none == 0xD0142 and aasp_4cc == 0x41417370 and
        all(x in t_getord for x in ["0x200", "0x6f63ada0", "0x6f3f8310", "0x6f02fbf0", "add ebx, 0xd0028"]),
        f"CItem_GetOrder@0x6f63ab40 usable(0x200)门 / 'AAsp'(0x{aasp_4cc:x}) / slot+0xd0028 / 无效返 0x{order_none:x}")

    # 4. Q3: 15 Read/Write + 2 Event Getters
    lines.append("\n## 3. Q3 读写族 15 名 ＋ 事件取值 2 名指纹")
    chk("Q3-GET-LEVEL", "0x6f63bf90" in pe.disasm_text(0x6F1E2C00, 0x30),
        "GetItemLevel@0x6f1e2c00 -> nil 返 0 / 非空 jmp 0x6f63bf90([+0x30])")
    chk("Q3-GET-NAME",
        all(x in pe.disasm_text(0x6F1E2C20, 0x30) for x in ["0x6f326ba0", "0x6f1da520"]) and
        pe.rcstr(0x6F98ACF8) == "name" and pe.rcstr(0x6F9882DC) == "Default string",
        "GetItemName@0x6f1e2c20 -> 0x6f326ba0('name'/'Default string') -> 0x6f1da520")
    chk("Q3-GET-PLAYER",
        all(x in pe.disasm_text(0x6F1E2C50, 0x50) for x in ["call dword ptr [eax + 0x64]", "0x6f1c3330", "0x6f2651d0"]) and
        pe.r32(0x6FA4A2EC + 0x64) == 0x6F63AD70 and "[ecx + 0x74]" in pe.disasm_text(0x6F63AD70, 0x10),
        "GetItemPlayer@0x6f1e2c50 -> CItem::vt+0x64(0x6f63ad70=[+0x74]) -> 0x6f1c3330 -> 0x6f2651d0")
    chk("Q3-GET-TYPE",
        all(x in pe.disasm_text(0x6F1E2CA0, 0x30) for x in ["mov eax, 7", "0x6f639c60"]),
        "GetItemType@0x6f1e2ca0 -> nil 返 7(ITEM_TYPE_ANY) / 非空 jmp 0x6f639c60")

    chk("Q3-IS-ID-THREE",
        ("0x6f63bbc0" in pe.disasm_text(0x6F1E7BE0, 0x20) and "[ecx + 0x54]" in pe.disasm_text(0x6F63BBC0, 0x60)) and
        ("0x6f63bc80" in pe.disasm_text(0x6F1E7BF0, 0x20) and "[ecx + 0x4c]" in pe.disasm_text(0x6F63BC80, 0x60)) and
        ("0x6f63bd90" in pe.disasm_text(0x6F1E7C00, 0x20) and "[ecx + 0x50]" in pe.disasm_text(0x6F63BD90, 0x60)),
        "IsItemId{Pawnable(+0x54),Powerup(+0x4c),Sellable(+0x50)} 尾跳 CItemDB 查表")
    chk("Q3-IS-SELLABLE",
        all(x in pe.disasm_text(0x6F1E7CB0, 0x30) for x in ["0x6f1cfc50", "[eax + 0x30]", "0x6f63bd90"]),
        "IsItemSellable@0x6f1e7cb0 -> 读类型级 CItemDB[+0x50]（非实例 +0x20）")

    chk("Q3-SET-DROPID", "[eax + 0xcc]" in pe.disasm_text(0x6F1F5BB0, 0x30),
        "SetItemDropID@0x6f1f5bb0 -> [item+0xcc] = unitId")
    chk("Q3-SET-INVULN",
        "call dword ptr [edx + 0xa8]" in pe.disasm_text(0x6F1F5C30, 0x30) and
        pe.r32(0x6FA4A2EC + 0xA8) == 0x6F471A20 and
        "or dword ptr [ecx + 0x20], 8" in pe.disasm_text(0x6F471A20, 0x20),
        "SetItemInvulnerable@0x6f1f5c30 -> CItem::vt+0xa8(0x6f471a20) bit3(0x8)")
    chk("Q3-SET-PAWNABLE",
        all(x in pe.disasm_text(0x6F1F5C50, 0x40) for x in ["0x2000", "0xffffdfff"]),
        "SetItemPawnable@0x6f1f5c50 -> [item+0x20] bit13(0x2000)")
    chk("Q3-SET-PLAYER",
        all(x in pe.disasm_text(0x6F1F5C80, 0x40) for x in ["0x6f1d03d0", "byte ptr [eax + 0x30]", "0x6f63d830"]) and
        all(x in pe.disasm_text(0x6F63D830, 0x20) for x in ["[ecx + 0x74]", "0x6f6a1230"]),
        "SetItemPlayer@0x6f1f5c80 -> [item+0x74]=u8[player+0x30] + changeColor 调 0x6f6a1230")
    chk("Q3-SET-POSITION",
        all(x in pe.disasm_text(0x6F1F5CB0, 0x80) for x in ["0x2b61676c", "0x6f6775b0", "0x6f63cc10"]),
        "SetItemPosition@0x6f1f5cb0 -> 若被活 '+agl' 持有先 Unit_RemoveItem 再 CItem_DropAt")
    chk("Q3-SET-USERDATA", "[eax + 0x80]" in pe.disasm_text(0x6F1F5D70, 0x30),
        "SetItemUserData@0x6f1f5d70 -> [item+0x80] = data")
    chk("Q3-SET-VISIBLE",
        all(x in pe.disasm_text(0x6F1F5D90, 0x60) for x in ["0x6f044150", "jmp dword ptr [eax + 0x80]", "jmp dword ptr [eax + 0x84]"]) and
        pe.r32(0x6FA4A2EC + 0x80) == 0x6F63D900 and pe.r32(0x6FA4A2EC + 0x84) == 0x6F63B200 and
        "and dword ptr [ecx + 0x20], 0xfffffffe" in pe.disasm_text(0x6F6A1250, 0x20) and
        "or dword ptr [esi + 0x20], 1" in pe.disasm_text(0x6F63B200, 0x30),
        "SetItemVisible@0x6f1f5d90 持有中 no-op / 地面走 vt+0x80(0x6f63d900 清 bit0) 与 vt+0x84(0x6f63b200 置 bit0)")

    t_oti = pe.disasm_text(0x6F1E38E0, 0x130)
    chk("Q3-ORDER-TARGET-ITEM",
        all(x in t_oti for x in ["0x80228", "sub eax, 0x25", "0x6f63a8d0", "0x6f02fbf0", "0x2b61676c", "0x6f2651d0"]),
        "GetOrderTargetItem@0x6f1e38e0 双键 0x80228/0x8024d + IsDerived('item') + 活 '+agl' 校验")

    jtbl = [pe.r32(0x6F1E4B34 + 4 * i) for i in range(3)]
    idxb = list(pe.read(0x6F1E4B40, 24))
    sold_map = {0x8030F + i: jtbl[idx] for i, idx in enumerate(idxb) if idx != 2}
    chk("Q3-SOLD-ITEM-JTBL",
        sold_map == {0x8030F: 0x6F1E4AF3, 0x80315: 0x6F1E4AF3, 0x80320: 0x6F1E4B1C, 0x80326: 0x6F1E4B1C} and
        "[ecx + 0x48]" in pe.disasm_text(0x6F248690, 0x20) and
        "[ecx + 0x3c]" in pe.disasm_text(0x6F668FD0, 0x20),
        f"GetSoldItem@0x6f1e4ad0 4 键跳表 0x8030f/0x80315->[+0x44/+0x48], 0x80320/0x80326->[+0x38/+0x3c]")

    # 5. Q4: Enum 3 natives
    lines.append("\n## 4. Q4 枚举 3 名（EnumItemsInRect / GetEnumItem / GetFilterItem）")
    t_enum = pe.disasm_text(0x6F1E0230, 0x100)
    chk("Q4-ENUM-RECT",
        all(x in t_enum for x in ["0x6f1d0790", "0x4f70000", "0x6f1e98b0", "0x6f02f3f0"]),
        "EnumItemsInRect@0x6f1e0230 掩码 0x4f70000 / 回调 0x6f1e98b0 / 枚举器 0x6f02f3f0")
    t_cb = pe.disasm_text(0x6F1E98B0, 0xD0)
    chk("Q4-ENUM-CALLBACK",
        all(x in t_cb for x in ["0x6f63a8d0", "0x6f044150", "push 0xe", "push 0xd", "0x6f26b980", "0x6f26b710", "0x6f1da9a0"]),
        "0x6f1e98b0 精确 'item' + 跳过已持有 + Filter 槽 0xe / Enum 槽 0xd 嵌套压弹")
    chk("Q4-GET-ENUM-FILTER",
        ("push 0xd" in pe.disasm_text(0x6F1E2170, 0x20) and "0x6f26b670" in pe.disasm_text(0x6F1E2170, 0x20)) and
        ("push 0xe" in pe.disasm_text(0x6F1E2490, 0x20) and "0x6f26b670" in pe.disasm_text(0x6F1E2490, 0x20)),
        "GetEnumItem@0x6f1e2170=槽 0xd(13) / GetFilterItem@0x6f1e2490=槽 0xe(14)")

    # 6. Q5: RemoveItemFromStock + U-I15 timers & 3 helpers
    lines.append("\n## 5. Q5 RemoveItemFromStock 对账 ＋ U-I15 计时器四原语与三余体")
    chk("Q5-REM-STOCK",
        all(x in pe.disasm_text(0x6F1F2D40, 0x50) for x in ["0x6f1d1550", "0x6f3f82d0", "0x6f46f440", "0x6f40eaf0"]),
        "RemoveItemFromStock@0x6f1f2d40 -> Unit_FindAbility('Asid',0,0,1,1) -> SellItem_RemoveItemFromStock@0x6f40eaf0")
    chk("Q5-TIMER-VTABLE-CONST",
        pe.r32(0x6F952AA0 + 0x08) == 0x6F0430D0 and
        pe.r32(0x6F952AA0 + 0x14) == 0x6F043600 and
        pe.r32(0x6F952AA0 + 0x18) == 0x6F043900 and
        "mov edx, 0x78" in pe.disasm_text(0x6F002120, 0x10) and
        pe.r32(0x6FB59394) == 0x38D1B717,
        f"Timer vt 0x6f952aa0 (+8=0x6f0430d0,+14=0x6f043600,+18=0x6f043900), 120s CRT@0x6f002120, min_clamp=0x38d1b717(1e-4f)")
    chk("Q5-TIMER-CANCEL-ARM",
        all(x in pe.disasm_text(0x6F0434F0, 0x40) for x in ["0x10000", "0xfffffff9"]) and
        all(x in pe.disasm_text(0x6F0430D0, 0x190) for x in ["0x6fbb8324", "0x6f053df0", "0x6fb59394", "0x6f043670"]),
        "Cancel@0x6f0434f0 置 0x10000/清 +0xc,+8,flags&~6; Arm@0x6f0430d0 按 120s 分块＋1e-4f 下界")
    chk("Q5-EMIT-SELL-ITEM",
        all(x in pe.disasm_text(0x6F65F2D0, 0x130) for x in ["0x6f243fd0", "0x80320", "0x6f67c1e0", "0x6f67b560", "0x6f67bfb0"]) and
        all(x in pe.disasm_text(0x6F243FD0, 0xE0) for x in ["0x8030f", "0x6f24d0b0", "0x6f24d3c0", "0x6f24d000", "0x6f24d250"]),
        "Unit_EmitSellItem@0x6f65f2d0 发玩家 0x8030f(四槽) + 单位 0x80320(三槽)")
    chk("Q5-OTHER-EVENTS-FULL",
        all(x in pe.disasm_text(0x6F4063C0, 0x50) for x in ["0xd0008", "sub eax, 2", "sub eax, 0x198", "0x324", "0x328"]) and
        all(x in pe.disasm_text(0x6F3D3590, 0x50) for x in ["0x6f0528b0", "0x6fb59398", "0x7fffffff", "seta al"]),
        "0x6f4063c0 处理 0xd0008/0xd000a/0xd01a2; 0x6f3d3590 判 |[ecx+4]-*edx| < 0.001f (严格 seta)")

    passed = sum(1 for _, ok, _ in checks if ok)
    total = len(checks)
    lines.append(f"\n# TOTAL: {passed}/{total} PASS")

    out_text = "\n".join(lines) + "\n"
    out_sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    print(f"probe_e0309_item2_static: {passed}/{total} PASS, sha256={out_sha}")

    if passed != total:
        for tag, ok, detail in checks:
            if not ok:
                print(f"  [FAIL] {tag}: {detail}")
        if write_mode:
            print("ERROR: --write refused due to failing checks", file=sys.stderr)
        sys.exit(1)

    if write_mode:
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(out_text)
        print(f"Wrote {SUMMARY_OUT}")


if __name__ == "__main__":
    main()
