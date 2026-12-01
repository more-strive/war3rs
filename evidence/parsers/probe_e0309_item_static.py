#!/usr/bin/env python3
"""probe_e0309_item_static.py — E-0309 物品与库存系统（Item & Inventory）静态反汇编、数据布局与四档 MPQ 解析探针（零桥）

覆盖 Q1–Q5 静态面：
  1) Game.dll 身份校验 + 28 个物品/库存/商店/物品池 native 入口门指令指纹与一级核函数映射；
  2) CItem ('item', vt=0x6fa4a2ec)、CAbilityInventory ('AInv', vt=0x6f9fab6c)、CItemPool (vt=0x6f970898) RTTI/vtable/偏移核验；
  3) Q1 CItem+0x20 10 枚标志位来源 (CItem_Init 0x6f63b4e0 / IsItem* / SetItem*)、CItemDB 哈希表 (0x6fbec254/25c)、CItemClass 串→枚举 (0x6f63a8e0)；
  4) Q2 CAbilityInventory 6 格槽 (+0x70 stride 0xc)、Unit_HasInventory/CanAddItem(5 错误码)/AddItem(powerup 分流)/RemoveItem/DropAt、事件码 (0x80230..232 / 0x80255..257)；
  5) Q3 UnitUseItem* → CItem_GetOrder(0x6f63ab40)、CItem_Activate(0x6f6387f0) 4 槽 abilList 挂载与 powerup 销毁、GetManipulatedItem jump table；
  6) Q4 全镜像 499 个 CAbility* 的 vt+0x2d4 覆写清点（15 个实现），锁定 CAbilityAttributeBonus(0x6f53d100) / CAbilityAttributeModSkill(0x6f53d510) 三围绿字写入槽 + 4 族物品被动加成；
  7) Q5 AddItemToStock(0x6f3d85a0) / AddItemToAllStock(0x6f3d8770) / ItemPool_Add(0x6f2098a0) / ChooseRandomItem_core(0x6f639b20)；
  8) 本地四档 MPQ 覆盖序（War3Patch > War3xLocal > War3x > war3）解析 Units\\ItemData.slk / Units\\ItemFunc.txt / Units\\ItemAbilityFunc.txt。

用法：
  python -I evidence/parsers/probe_e0309_item_static.py [--write]
"""

import hashlib
import os
import re
import struct
import sys
from collections import defaultdict

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0130_mpq_effective import CHAIN, Arch
from probe_e0308_hero_static import (
    EXPECTED_GAME_SHA256,
    GAME_DLL_REL,
    PeImage,
    parse_slk,
    read_mpq_file,
)

SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0309-item-static.txt")


def dis_func(pe, va, max_insns=120):
    off = pe.va2off(va)
    buf = pe.data[off : off + max_insns * 10]
    out = []
    for ins in pe.md.disasm(buf, va):
        out.append(ins)
        if ins.mnemonic in ("ret", "retn") and len(out) >= 3:
            nxt_off = pe.va2off(ins.address + ins.size)
            if nxt_off is not None and pe.data[nxt_off] == 0xCC:
                break
        if len(out) >= max_insns:
            break
    return out


def has_insn(insns, mnem, op_sub):
    return any(i.mnemonic == mnem and op_sub in i.op_str for i in insns)


def main():
    write_mode = "--write" in sys.argv
    pe = PeImage(os.path.join(ROOT, GAME_DLL_REL))

    checks = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    lines = []
    lines.append("# E-0309 物品与库存系统（Item & Inventory）静态取证摘要")
    lines.append(f"Game.dll sha256: {pe.sha256}")
    chk("game_dll_sha256", pe.sha256 == EXPECTED_GAME_SHA256, pe.sha256)

    # 1. RTTI & vtable scan for CItem*, CAbility*
    rdata = [s for s in pe.secs if s[0] == ".rdata"][0]
    data_sec = [s for s in pe.secs if s[0] == ".data"][0]
    d_va, d_vsz, d_raw, d_rsz = data_sec[1], data_sec[2], data_sec[3], data_sec[4]
    r_va, r_vsz, r_raw, r_rsz = rdata[1], rdata[2], rdata[3], rdata[4]
    dchunk = pe.data[d_raw : d_raw + d_rsz]
    rchunk = pe.data[r_raw : r_raw + r_rsz]

    td_map = {}
    for m in re.finditer(rb"\.\?AV(CAbility[A-Za-z0-9_]*|CItem[A-Za-z0-9_]*)@@\x00", dchunk):
        td_map[d_va + m.start() - 8] = m.group(1).decode("ascii")

    col_map = {}
    for off in range(0, len(rchunk) - 20, 4):
        sig, o1, o2, ptd = struct.unpack_from("<IIII", rchunk, off)
        if sig == 0 and o1 == 0 and o2 == 0 and ptd in td_map:
            col_map[r_va + off] = td_map[ptd]

    vt_map = {}
    for off in range(0, len(rchunk) - 8, 4):
        pcol = struct.unpack_from("<I", rchunk, off)[0]
        if pcol in col_map:
            vt_map[col_map[pcol]] = r_va + off + 4

    chk("rtti_citem_vt", vt_map.get("CItem") == 0x6FA4A2EC, hex(vt_map.get("CItem", 0)))
    chk("rtti_ainv_vt", vt_map.get("CAbilityInventory") == 0x6F9FAB6C, hex(vt_map.get("CAbilityInventory", 0)))
    chk("rtti_citempool_vt", vt_map.get("CItemPool") == 0x6F970898, hex(vt_map.get("CItemPool", 0)))

    citem_vt = vt_map["CItem"]
    citem_slots = {
        "+0x64(GetPlayer)": pe.u32(citem_vt + 0x64),
        "+0x84(Hide)": pe.u32(citem_vt + 0x84),
        "+0xb8(PosProvider)": pe.u32(citem_vt + 0xB8),
        "+0x124(SetLife/Destroy)": pe.u32(citem_vt + 0x124),
        "+0x16c(CollisionRadius)": pe.u32(citem_vt + 0x16C),
        "+0x180(Place)": pe.u32(citem_vt + 0x180),
        "+0x1ac(InitFromType)": pe.u32(citem_vt + 0x1AC),
    }
    chk("citem_vt_init", citem_slots["+0x1ac(InitFromType)"] == 0x6F63B4E0)
    chk("citem_vt_collision_e0250", citem_slots["+0x16c(CollisionRadius)"] == 0x6F63D170)

    lines.append("\n## 1. RTTI 与核心 vtable")
    lines.append(f"  CItem: vt=0x{citem_vt:08x}")
    for k, v in citem_slots.items():
        lines.append(f"    vt{k} = 0x{v:08x}")
    lines.append(f"  CAbilityInventory: vt=0x{vt_map['CAbilityInventory']:08x}")
    lines.append(f"  CItemPool: vt=0x{vt_map['CItemPool']:08x}")

    # 2. Q1: CItemClass strings (0x6f63a8e0) & CItem flags
    class_str_vas = [
        (0, 0x6FA4A4F0),
        (1, 0x6FA4A4FC),
        (2, 0x6FA4A504),
        (3, 0x6FA4A50C),
        (4, 0x6FA4A518),
        (5, 0x6F98A3E8),
        (6, 0x6FA4A524),
    ]
    lines.append("\n## 2. Q1 CItemClass 串→枚举 (0x6f63a8e0) 与 CItem 偏移")
    for idx, sva in class_str_vas:
        s = pe.cstr(sva)
        lines.append(f"  [{idx}] 0x{sva:08x} = {s!r}")
        chk(f"item_class_str_{idx}", s is not None and len(s) > 0, str(s))

    # Verify CItem native fingerprints
    ins_create = dis_func(pe, 0x6F1DE200, 30)
    chk("native_CreateItem", has_insn(ins_create, "call", "0x6f63a040"))
    ins_charges = dis_func(pe, 0x6F1E2BE0, 20)
    chk("native_GetItemCharges_off84", has_insn(ins_charges, "mov", "[eax + 0x84]"))
    ins_udata = dis_func(pe, 0x6F1E2CE0, 20)
    chk("native_GetItemUserData_off80", has_insn(ins_udata, "mov", "[eax + 0x80]"))
    ins_tid = dis_func(pe, 0x6F1E2CC0, 20)
    chk("native_GetItemTypeId_off30", has_insn(ins_tid, "mov", "[eax + 0x30]"))
    ins_setchg = dis_func(pe, 0x6F1F5B50, 35)
    chk("native_SetItemCharges_flag1000", has_insn(ins_setchg, "or", "0x1000") and has_insn(ins_setchg, "and", "0xffffefff"))
    ins_init = dis_func(pe, 0x6F63B4E0, 120)
    for mask in ("0x2000", "0x800", "0x400", "0x200", "0x80", "0x40"):
        chk(f"citem_init_flag_{mask}", has_insn(ins_init, "and", mask))

    # 3. Q2: CAbilityInventory core checks
    ins_hasinv = dis_func(pe, 0x6F6518D0, 25)
    chk("unit_hasinv_1f8", has_insn(ins_hasinv, "mov", "[ecx + 0x1f8]") and has_insn(ins_hasinv, "call", "[eax + 0x268]"))
    ins_invsz = dis_func(pe, 0x6F53B1E0, 25)
    chk("ainv_size_6c_cmovb", has_insn(ins_invsz, "mov", "[esi + 0x6c]") and has_insn(ins_invsz, "cmovb", "ecx, eax"))
    ins_canadd = dis_func(pe, 0x6F651470, 65)
    for err in ("0x12", "0x98", "0xd4", "0xd6", "0x11"):
        chk(f"canadd_err_{err}", has_insn(ins_canadd, "mov", err))
    ins_add = dis_func(pe, 0x6F64BE90, 50)
    chk("unit_add_powerup_split", has_insn(ins_add, "call", "0x6f524800") and has_insn(ins_add, "call", "0x6f54e550"))
    ins_pickup = dis_func(pe, 0x6F65D5C0, 40)
    chk("emit_pickup_80256", has_insn(ins_pickup, "push", "0x80256"))
    ins_drop = dis_func(pe, 0x6F65C8B0, 40)
    chk("emit_drop_80255", has_insn(ins_drop, "push", "0x80255"))

    # 4. Q3: GetManipulatedItem jump table & CItem_Activate 4-slot abilList
    jt = [pe.u32(0x6F1E3344 + i * 4) for i in range(3)]
    ev_cases = []
    for off in range(0x28):
        idx = pe.data[pe.va2off(0x6F1E3350 + off)]
        if idx != 2:
            ev_cases.append((0x80230 + off, idx, jt[idx]))
    chk(
        "get_manipulated_item_events",
        [e[0] for e in ev_cases] == [0x80230, 0x80231, 0x80232, 0x80255, 0x80256, 0x80257],
        str([hex(e[0]) for e in ev_cases]),
    )
    ins_act = dis_func(pe, 0x6F6387F0, 120)
    chk("citem_activate_4slots", has_insn(ins_act, "cmp", "ecx, 4") and has_insn(ins_act, "lea", "[edi + 0x9c]"))

    lines.append("\n## 3. Q2/Q3 事件码与 GetManipulatedItem 跳表")
    for ev, idx, tgt in ev_cases:
        lines.append(f"  0x{ev:05x} -> case {idx} (0x{tgt:08x})")

    # 5. Q4: CAbility vt+0x2d4 scan
    impls = defaultdict(list)
    for cls, vt in sorted(vt_map.items()):
        if cls.startswith("CAbility"):
            fn = pe.u32(vt + 0x2D4)
            if 0x6F000000 <= fn < 0x6F950000:
                impls[fn].append(cls)

    chk("vt2d4_base_ret8", pe.data[pe.va2off(0x6F3FA600) : pe.va2off(0x6F3FA600) + 3] == b"\xc2\x08\x00")
    chk("sep_str_abillist", pe.cstr(0x6F9B7C08) == " ,-_\t", repr(pe.cstr(0x6F9B7C08)))
    chk("fourcc_Asid_6f3f82d0", pe.u32(0x6F3F82D0 + 1) == 0x41736964)
    chk("fourcc_AAsp_6f3f8310", pe.u32(0x6F3F8310 + 1) == 0x41417370)
    chk("default_item_order_d0142", pe.u32(0x6FA4A5D8) == 0xD0142)
    chk("sound_itemget", pe.cstr(0x6F9FAEBC) == "ItemGet")
    chk("vt2d4_distinct_count", len(impls) == 16, str(len(impls)))
    chk("vt2d4_attr_bonus", "CAbilityAttributeBonus" in impls.get(0x6F53D100, []))
    chk("vt2d4_attr_modskill", "CAbilityAttributeModSkill" in impls.get(0x6F53D510, []))

    ins_ab = dis_func(pe, 0x6F53D100, 40)
    chk("attr_bonus_str_agi_int", has_insn(ins_ab, "mov", "[ebx + 0x54]") and has_insn(ins_ab, "mov", "[ebx + 0x58]") and has_insn(ins_ab, "mov", "[ebx + 0x50]"))
    ins_am = dis_func(pe, 0x6F53D510, 40)
    chk("attr_modskill_str_agi_int", has_insn(ins_am, "mov", "[ebx + 0x54]") and has_insn(ins_am, "mov", "[ebx + 0x58]") and has_insn(ins_am, "mov", "[ebx + 0x50]"))

    lines.append(f"\n## 4. Q4 全镜像 CAbility::vt+0x2d4 覆写清点（共 {len(impls)} 个实现）")
    for fn, clss in sorted(impls.items(), key=lambda x: (-len(x[1]), x[0])):
        preview = ", ".join(clss[:6]) + (f" ... (+{len(clss)-6})" if len(clss) > 6 else "")
        lines.append(f"  0x{fn:08x} ({len(clss):3d} classes): {preview}")

    # 6. Q5: Stock & ItemPool
    ins_stock = dis_func(pe, 0x6F1D9FD0, 30)
    chk("native_AddItemToStock", has_insn(ins_stock, "call", "0x6f3d85a0"))
    ins_allstock = dis_func(pe, 0x6F3D8770, 35)
    chk("allstock_Asid_fourcc", has_insn(ins_allstock, "mov", "0x41736964"))
    ins_pooladd = dis_func(pe, 0x6F2098A0, 70)
    chk("itempool_add_stride8", has_insn(ins_pooladd, "add", "eax, 8") and has_insn(ins_pooladd, "mov", "[ecx + 0x24]"))
    ins_rand = dis_func(pe, 0x6F1DB0C0, 15)
    chk("native_ChooseRandomItem", has_insn(ins_rand, "mov", "ecx, 7") and has_insn(ins_rand, "call", "0x6f639b20"))

    # 6b. Supplement 1 (U-I1 / U-I2 / U-I4)
    ins_consume = dis_func(pe, 0x6F63DF90, 45)
    chk("ui1_consume_dec84", has_insn(ins_consume, "dec", "[esi + 0x84]") and has_insn(ins_consume, "call", "0x6f660470"))
    chk("ui1_consume_perishable_40", has_insn(ins_consume, "test", "al, 0x40"))
    ins_use_emit = dis_func(pe, 0x6F660470, 45)
    chk("ui1_emit_use_80257", has_insn(ins_use_emit, "push", "0x80257") and has_insn(ins_use_emit, "call", "0x6f244e90"))
    chk("ui2_attr_bonus_fourcc_AIab", pe.u32(0x6F53EBE0 + 1) == 0x41496162)
    chk("ui2_attr_modskill_fourcc_Aamk", pe.u32(0x6F53EC00 + 1) == 0x41616D6B)
    chk("ui2_data_fields_ABC", (pe.cstr(pe.u32(0x6FB6A090)), pe.cstr(pe.u32(0x6FB6A094)), pe.cstr(pe.u32(0x6FB6A01C))) == ("DataA", "DataB", "DataC"))
    ins_place = dis_func(pe, 0x6F1F1CC0, 30)
    chk("ui4_native_PlaceRandomItem", has_insn(ins_place, "call", "0x6f222820"))
    ins_rem = dis_func(pe, 0x6F1E99A0, 15)
    chk("ui4_native_ItemPoolRemove", has_insn(ins_rem, "call", "0x6f226c60"))
    ins_plcore = dis_func(pe, 0x6F222820, 85)
    chk("ui4_place_rng_create", has_insn(ins_plcore, "push", "[0x6fbc5fb0]") and has_insn(ins_plcore, "call", "0x6f63a040"))

    # 7. MPQ Override Chain: ItemData.slk, ItemFunc.txt, ItemAbilityFunc.txt
    mpq_dir = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
    archs = [Arch(lbl, k, os.path.join(mpq_dir, lbl)) for lbl, k in CHAIN]

    def load_effective(rel_mpq_path):
        for a in archs:
            try:
                raw = read_mpq_file(a, rel_mpq_path)
                if raw is not None:
                    return a.label, raw
            except Exception:
                continue
        return None, None

    lines.append("\n## 5. 四档 MPQ 覆盖序解析（ItemData.slk / ItemFunc.txt / ItemAbilityFunc.txt）")
    for fname in (r"Units\ItemData.slk", r"Units\ItemFunc.txt", r"Units\ItemAbilityFunc.txt"):
        src, raw = load_effective(fname)
        h = hashlib.sha256(raw).hexdigest() if raw else "MISSING"
        lines.append(f"  {fname}: src={src} size={len(raw) if raw else 0} sha256={h}")
        chk(f"mpq_{os.path.basename(fname)}", raw is not None and len(raw) > 0, f"{src} {len(raw) if raw else 0}B")
        if raw and fname.endswith(".slk"):
            by_id = parse_slk(raw)
            first_row = next(iter(by_id.values())) if by_id else {}
            cols = list(first_row.keys())
            lines.append(f"    rows={len(by_id)} cols({len(cols)})={','.join(cols)}")
            chk("itemdata_rows_gt_100", len(by_id) > 100, str(len(by_id)))
            # Sample key items: ckng (Crown of Kings +5), phea (Potion of Healing), tgrh (Tome of Greater Experience), stwp (Scroll of Town Portal)
            for iid in ("ckng", "phea", "tgrh", "stwp", "ratf", "rde4"):
                r = by_id.get(iid)
                if r:
                    lines.append(
                        f"    sample[{iid}]: class={r.get('class')} Level={r.get('Level')} gold={r.get('goldcost')} "
                        f"uses={r.get('uses')} perishable={r.get('perishable')} powerup={r.get('powerup')} "
                        f"usable={r.get('usable')} droppable={r.get('droppable')} pawnable={r.get('pawnable')} "
                        f"abilList={r.get('abilList')} cooldownID={r.get('cooldownID')}"
                    )
            chk("itemdata_sample_ckng", "ckng" in by_id and by_id["ckng"].get("abilList") == "AIx5")

    passed = sum(1 for _, ok, _ in checks if ok)
    total = len(checks)
    lines.append(f"\n## 自检结果: {passed}/{total} PASS")
    for name, ok, det in checks:
        if not ok:
            lines.append(f"  FAIL: {name} ({det})")

    text = "\n".join(lines) + "\n"
    print(f"probe_e0309_item_static: {passed}/{total} PASS")
    if passed != total:
        for name, ok, det in checks:
            if not ok:
                print(f"  FAIL: {name} ({det})")
        sys.exit(1)

    if write_mode:
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
        print(f"WROTE {SUMMARY_OUT} sha256={sha}")


if __name__ == "__main__":
    main()
