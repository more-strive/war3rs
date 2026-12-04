//! E-0309 物品与库存系统 I1–I6＋增补一验收测试。
//!
//! 向量来源＝两源机械解析（零手抄期望值，见 [`vectors`]）：
//! - 输入＋期望＝`evidence/parsers/probe_e0309_item_emu.py` 的 Python 字面量表
//!   （`for … in [ … ]` 元组行与第 6 节的 `m.w32`/`m.call`/`chk` 语句序）；
//! - 期望＝`evidence/summaries/e0309-item-emu.txt` 的结果行（62/62 PASS）。
//! 两源期望逐项互拍后再对产品实现断言（v1–v9＝探针九节；v0＝总账 62）。
//! 真档面＝`evidence/summaries/e0309-item-static.txt` §1/§2/§3/§5（vtable 槽、
//! 类名串表、`GetManipulatedItem` 跳表、`Units\ItemData.slk` 覆盖序与样本行）。
//! 联调面＝英雄拾取/丢弃 `'AIab'` 物品→三围读写与 8 项衍生刷新；JASS 桥 e2e；
//! 物品事件 fire 窗口（`GetManipulatedItem` 读回）。
//!
//! 证据级注记：★＝真字节对拍向量；「静态 asm 级」断言的期望取自证据档陈述
//! （无真字节向量），均逐处注明。
//!
//! 文件布局：本文件＝公共装载面＋探针向量对拍（v0–v9）；[`vectors`]＝两源
//! 机械解析器；[`integration`]＝真档面／联调／JASS 桥 e2e／物品事件 fire 窗口。

mod common;

#[path = "battle_item_e0309/vectors.rs"]
mod vectors;

#[path = "battle_item_e0309/integration.rs"]
mod integration;

#[path = "battle_item_e0309/shopchain.rs"]
mod shopchain;

#[path = "battle_item_e0309/remain.rs"]
mod remain;

use war3::world_runtime::item::bonus;
use war3::world_runtime::item::inventory::{
    unit_can_add_item, unit_has_inventory, AbilityInventory, CanAddItemInput,
};
use war3::world_runtime::item::pool::ItemPool;
use war3::world_runtime::item::slk::{item_class_from_str, ITEM_CLASS_STRINGS};
use war3::world_runtime::item::{
    consume_charge, set_item_charges, ItemState, ITEM_FLAG_DROPPABLE, ITEM_FLAG_DROP_ON_DEATH,
    ITEM_FLAG_HIDDEN, ITEM_FLAG_INVULNERABLE, ITEM_FLAG_PAWNABLE, ITEM_FLAG_PERISHABLE,
    ITEM_FLAG_PICKED_UP_ONCE, ITEM_FLAG_POWERUP, ITEM_FLAG_USABLE, ITEM_FLAG_ZERO_CHARGES,
};

use vectors::{
    bonus_section, emu_summary_sections, static_summary_sections, EmuSummary, StaticSummary,
    Vectors, MPQ_CHAIN,
};

fn fourcc(s: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*s)
}

fn f(bits: u32) -> f32 {
    f32::from_bits(bits)
}

fn root() -> std::path::PathBuf {
    std::path::PathBuf::from(vectors::ROOT)
}

fn install_dir() -> std::path::PathBuf {
    root().join("testdata/WarcraftIIIFrozenThrone")
}

fn sha256_hex(data: &[u8]) -> String {
    let d = common::sha256(data);
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// 证据文本档的内容哈希：先 CRLF→LF 归一化再算（钉值＝内容而非行尾——隔离树经
/// `git archive`（autocrlf=true）导出为 CRLF；LF 检出下与字节哈希相同）。
fn sha256_lf(data: &[u8]) -> String {
    let mut norm = Vec::with_capacity(data.len());
    let mut i = 0usize;
    while i < data.len() {
        if data[i] == b'\r' && data.get(i + 1) == Some(&b'\n') {
            i += 1;
            continue;
        }
        norm.push(data[i]);
        i += 1;
    }
    sha256_hex(&norm)
}

/// 载入两源并互拍 sha256（证据档钉值）；返回 (探针向量, 摘要节)。
fn load_emu() -> (Vectors, EmuSummary) {
    let probe_path = root().join(vectors::EMU_PROBE_REL);
    let sum_path = root().join(vectors::EMU_SUMMARY_REL);
    let probe_bytes =
        std::fs::read(&probe_path).unwrap_or_else(|e| panic!("读 {probe_path:?}：{e}"));
    let sum_bytes = std::fs::read(&sum_path).unwrap_or_else(|e| panic!("读 {sum_path:?}：{e}"));
    assert_eq!(
        sha256_lf(&probe_bytes),
        vectors::EMU_PROBE_SHA256,
        "探针档 sha256 偏离钉值（向量源漂移）"
    );
    assert_eq!(
        sha256_lf(&sum_bytes),
        vectors::EMU_SUMMARY_SHA256,
        "emu 摘要 sha256 偏离 E-0309 增补一登记值"
    );
    (
        Vectors::parse(&String::from_utf8_lossy(&probe_bytes)),
        emu_summary_sections(&String::from_utf8_lossy(&sum_bytes)),
    )
}

fn load_static() -> StaticSummary {
    let p = root().join(vectors::STATIC_SUMMARY_REL);
    let bytes = std::fs::read(&p).unwrap_or_else(|e| panic!("读 {p:?}：{e}"));
    assert_eq!(
        sha256_lf(&bytes),
        vectors::STATIC_SUMMARY_SHA256,
        "static 摘要 sha256 偏离 E-0309 增补一登记值"
    );
    let probe_path = root().join(vectors::STATIC_PROBE_REL);
    let probe = std::fs::read(&probe_path).unwrap_or_else(|e| panic!("读 {probe_path:?}：{e}"));
    assert_eq!(
        sha256_lf(&probe),
        vectors::STATIC_PROBE_SHA256,
        "static 探针源 sha256 偏离钉值"
    );
    static_summary_sections(
        &String::from_utf8_lossy(&bytes),
        &String::from_utf8_lossy(&probe),
    )
}

fn corpus_present() -> bool {
    MPQ_CHAIN.iter().any(|m| install_dir().join(m).is_file())
}

fn inv(cap: u32, level_slots: f32) -> AbilityInventory {
    AbilityInventory::new(cap, level_slots)
}

// ===== v0 总账：两源断言总数＝摘要自检 62 =====

#[test]
fn v0_vector_accounting_matches_summary() {
    let (v, s) = load_emu();
    let bonus_calls = bonus_section(&v.probe_source);
    let bonus_checks: usize = bonus_calls.iter().map(|c| c.chks.len()).sum();
    let total = v.item_class.len()
        + 2 * v.set_charges.len()
        + v.has_inventory.len()
        + v.get_size.len()
        + v.can_add.len()
        + bonus_checks
        + 5 // §7：count + 两槽 (id, weight)
        + 3 * v.consume.len()
        + v.pick.len()
        + 2; // §9：移除后 count + slot0
    assert_eq!(total, s.self_check.0 as usize, "向量总数须等于探针自检分子");
    assert_eq!(s.self_check, (62, 62));
    assert_eq!(s.bonus.len(), bonus_checks);
    assert_eq!(s.bonus.len(), 10);
    // 两源每节条数互拍。
    assert_eq!(v.item_class.len(), s.item_class.len());
    assert_eq!(v.set_charges.len(), s.set_charges.len());
    assert_eq!(v.has_inventory.len(), s.has_inventory.len());
    assert_eq!(v.get_size.len(), s.get_size.len());
    assert_eq!(v.can_add.len(), s.can_add.len());
    assert_eq!(v.consume.len(), s.consume.len());
    assert_eq!(v.pick.len(), s.pick.len());
}

// ===== v1 §1 CItemClass 串→枚举（9 断言）＋static §2 类名串表 =====

#[test]
fn v1_item_class_from_strings() {
    let (v, s) = load_emu();
    for (i, (input, exp_py)) in v.item_class.iter().enumerate() {
        let (label, exp_txt) = &s.item_class[i];
        assert_eq!(input, label, "两源输入不等（#{i}）");
        assert_eq!(*exp_py, *exp_txt, "两源期望不等：{label:?}");
        // 探针：None→空指针（0），其余按 ASCII 串写入后调 0x6F63A8E0。
        let got = item_class_from_str(input.as_deref());
        assert_eq!(i64::from(got), *exp_txt, "item_class_{label:?}");
    }
    // static §2：七个类名串（含原版拼写 'miscellanous'）与产品串表逐字对拍。
    if !corpus_present() {
        return;
    }
    let st = load_static();
    let table = &st.item_class_strings;
    assert_eq!(table.len(), 7);
    assert_eq!(
        table.iter().map(|(_, s)| s.as_str()).collect::<Vec<_>>(),
        ITEM_CLASS_STRINGS.to_vec(),
        "类名串表（static §2）"
    );
    for (idx, name) in table {
        assert_eq!(
            u32::from(item_class_from_str(Some(name))),
            *idx,
            "class[{idx}]={name}"
        );
    }
}

// ===== v2 §2 SetItemCharges 夹紧与 0x1000 哨兵（6 断言） =====

#[test]
fn v2_set_item_charges_clamp_and_sentinel() {
    let (v, s) = load_emu();
    for (i, (chg_in, exp_py_chg, exp_py_bit)) in v.set_charges.iter().enumerate() {
        let (in_txt, exp_txt_chg, exp_txt_bit) = s.set_charges[i];
        assert_eq!(
            (*chg_in, *exp_py_chg, *exp_py_bit),
            (in_txt, exp_txt_chg, exp_txt_bit),
            "两源不等"
        );
        // 探针初态：[ITEM+0x20]=0x200、[ITEM+0x84]=99。
        let mut item = ItemState::new(0, 0.0, 0.0);
        item.flags_20 = 0x200;
        item.charges_84 = 99;
        set_item_charges(&mut item, *chg_in as i32);
        let bit12 = (item.flags_20 >> 12) & 1;
        assert_eq!(
            i64::from(item.charges_84),
            exp_txt_chg,
            "set_charges_{chg_in}_val"
        );
        assert_eq!(i64::from(bit12), exp_txt_bit, "set_charges_{chg_in}_bit12");
        // 位 9（usable）在三次调用后保持（探针只读 bit12；其余位不被触碰）。
        assert_ne!(item.flags_20 & ITEM_FLAG_USABLE, 0);
    }
}

// ===== v3 §3 Unit_HasInventory 五态（5 断言） =====

#[test]
fn v3_unit_has_inventory_five_states() {
    let (v, s) = load_emu();
    for (i, row) in v.has_inventory.iter().enumerate() {
        let (label_txt, exp_txt) = &s.has_inventory[i];
        assert_eq!(&row.label, label_txt, "两源 label 不等");
        assert_eq!(row.exp, *exp_txt, "两源期望不等：{label_txt}");
        let ainv = inv(6, 6.0).with_vt268(row.vt268 != 0);
        let got = unit_has_inventory(row.flags, row.inv_non_null.then_some(&ainv));
        assert_eq!(u32::from(got), *exp_txt, "has_inv_{label_txt}");
    }
    // 10 标志位常量钉值（E-0309 Q1：0x1..0x2000 十枚）。
    assert_eq!(
        [
            ITEM_FLAG_HIDDEN,
            ITEM_FLAG_INVULNERABLE,
            ITEM_FLAG_PERISHABLE,
            ITEM_FLAG_DROP_ON_DEATH,
            ITEM_FLAG_PICKED_UP_ONCE,
            ITEM_FLAG_USABLE,
            ITEM_FLAG_DROPPABLE,
            ITEM_FLAG_POWERUP,
            ITEM_FLAG_ZERO_CHARGES,
            ITEM_FLAG_PAWNABLE,
        ],
        [0x1, 0x8, 0x40, 0x80, 0x100, 0x200, 0x400, 0x800, 0x1000, 0x2000]
    );
}

// ===== v4 §4 AInv_GetSize 容量钳制（4 断言） =====

#[test]
fn v4_ainv_get_size_clamp() {
    let (v, s) = load_emu();
    for (i, (lv, cap, exp_py)) in v.get_size.iter().enumerate() {
        let (lv_txt, cap_txt, exp_txt) = s.get_size[i];
        assert_eq!(
            (*lv, *cap, *exp_py),
            (lv_txt, cap_txt, exp_txt as i64),
            "两源不等"
        );
        // 探针：[AINV+0x50]=0、[AINV+0x6c]=cap；level_slots 经 0x6F3F7410 写 f32。
        assert_eq!(
            u32::from(inv(*cap as u32, *lv as f32).get_size()),
            exp_txt,
            "ainv_size_{lv_txt}_{cap_txt}"
        );
    }
}

// ===== v5 §5 Unit_CanAddItem 六路返回码（6 断言） =====

#[test]
fn v5_unit_can_add_item_six_codes() {
    let (v, s) = load_emu();
    let mut distinct = std::collections::BTreeSet::new();
    for (i, row) in v.can_add.iter().enumerate() {
        let (label_txt, exp_txt) = &s.can_add[i];
        assert_eq!(&row.label, label_txt, "两源 label 不等");
        assert_eq!(row.exp, *exp_txt, "两源期望不等：{label_txt}");
        let ainv = inv(6, 6.0);
        let got = unit_can_add_item(&CanAddItemInput {
            flags_5c: row.uflags,
            inventory: row.inv_non_null.then_some(&ainv),
            skip_check: row.skip,
            is_powerup: row.pwr,
            strict_full: row.strict,
            probes: war3::world_runtime::item::inventory::CanAddProbes {
                can_carry_6528a0: row.c8a0 != 0,
                ainv_can_powerup: row.cpwr != 0,
                ainv_is_full: row.full != 0,
                powerup_vt98_error: false,
            },
        });
        assert_eq!(u32::from(got), *exp_txt, "can_add_{label_txt}");
        distinct.insert(got);
    }
    // 六路返回码常量与全部互异（0x00/0x12/0x98/0xd4/0xd6/0x11）。
    use war3::world_runtime::item::inventory as inv_mod;
    assert_eq!(
        distinct,
        [
            inv_mod::CAN_ADD_OK,
            inv_mod::CAN_ADD_NO_INVENTORY,
            inv_mod::CAN_ADD_FLAG_100,
            inv_mod::CAN_ADD_CARRY_CHECK,
            inv_mod::CAN_ADD_POWERUP_DISABLED,
            inv_mod::CAN_ADD_FULL,
        ]
        .into_iter()
        .collect()
    );
    assert_eq!(distinct.len(), 6);
}

// ===== v6 §6 物品属性加成 vt+0x2d4 绿字写入槽（10 断言） =====

#[test]
fn v6_bonus_vt2d4_write_slots() {
    let (v, s) = load_emu();
    let calls = bonus_section(&v.probe_source);
    let txt = &s.bonus;
    // 两源展平：py 侧 chk 序 × txt 侧 (+0xNN)=VALUE 序逐项对齐。
    let py_pairs: Vec<(u32, u32, String)> = calls
        .iter()
        .flat_map(|c| {
            c.chks
                .iter()
                .map(move |k| (k.buf_off, k.exp_bits, k.name.clone()))
        })
        .collect();
    assert_eq!(py_pairs.len(), txt.len(), "两源断言数不等");
    let mut idx = 0usize;
    let mut bodies = Vec::new();
    for call in &calls {
        let mem = &call.abil_writes;
        let get = |off: u32| -> u32 { *mem.get(&off).unwrap_or(&0) };
        let ability: bonus::BonusAbility = match call.va {
            0x6F53_D100 => bonus::BonusAbility::AttributeBonus(bonus::AttributeBonusState {
                agi_8c: get(bonus::ATTR_BONUS_OFF_AGI) as i32,
                int_90: get(bonus::ATTR_BONUS_OFF_INT) as i32,
                str_94: get(bonus::ATTR_BONUS_OFF_STR) as i32,
            }),
            0x6F53_D510 => bonus::BonusAbility::AttributeModSkill(bonus::AttributeModSkillState {
                agi_80: get(bonus::ATTR_MOD_OFF_AGI) as i32,
                int_84: get(bonus::ATTR_MOD_OFF_INT) as i32,
                str_88: get(bonus::ATTR_MOD_OFF_STR) as i32,
            }),
            0x6F53_D920 => bonus::BonusAbility::DefenseBonus(bonus::DefenseBonusState {
                value_88: f(get(bonus::SINGLE_OFF_88)),
            }),
            0x6F53_D960 => bonus::BonusAbility::MoveSpeedBonus(bonus::MoveSpeedBonusState {
                value_88: f(get(bonus::SINGLE_OFF_88)),
            }),
            0x6F53_D0C0 => bonus::BonusAbility::AttackSpeedBonus(bonus::AttackSpeedBonusState {
                value_88: f(get(bonus::SINGLE_OFF_88)),
            }),
            other => panic!("探针第 6 节出现未登记的体地址 {other:#x}"),
        };
        bodies.push(ability.body_va());
        // 探针每次调用前 BUF1 清零 0x80 字节。
        let mut buf = bonus::UnitBonusBuffer::default();
        ability.write_2d4(&mut buf);
        let flat: [(u32, u32); 9] = [
            (0x04, buf.atk0_04 as u32),
            (0x08, buf.atk1_08 as u32),
            (0x1c, buf.attack_speed_1c.to_bits()),
            (0x20, buf.attack_speed_20.to_bits()),
            (0x24, buf.defense_24.to_bits()),
            (0x28, buf.move_speed_28.to_bits()),
            (0x50, buf.str_50 as u32),
            (0x54, buf.agi_54 as u32),
            (0x58, buf.int_58 as u32),
        ];
        for chk in &call.chks {
            let (off_txt, exp_txt, label_txt) = &txt[idx];
            assert_eq!(
                (chk.buf_off, chk.exp_bits),
                (*off_txt, *exp_txt),
                "两源期望不等 #{idx}"
            );
            let got = flat
                .iter()
                .find(|(o, _)| *o == chk.buf_off)
                .map(|(_, v)| *v)
                .unwrap_or(0);
            assert_eq!(got, chk.exp_bits, "{}（buf+{:#x}）", label_txt, chk.buf_off);
            idx += 1;
        }
        // 未被本体写入的槽保持零（真字节体只写自己的槽——探针每次清 BUF1）。
        for (off, val) in flat {
            if !call.chks.iter().any(|k| k.buf_off == off) {
                assert_eq!(val, 0, "体 {:#x} 越槽写入 +{off:#x}", call.va);
            }
        }
    }
    assert_eq!(
        bodies,
        [
            bonus::FN_VT2D4_ATTRIBUTE_BONUS,
            bonus::FN_VT2D4_ATTRIBUTE_MOD_SKILL,
            bonus::FN_VT2D4_DEFENSE_BONUS,
            bonus::FN_VT2D4_MOVE_SPEED_BONUS,
            bonus::FN_VT2D4_ATTACK_SPEED_BONUS,
        ]
    );
    // 'AIab'/'Aamk' fourCC（U-I2：vt+0x1c 精确返回值）。
    assert_eq!(bonus::FOURCC_AIAB, fourcc(b"AIab"));
    assert_eq!(bonus::FOURCC_AAMK, fourcc(b"Aamk"));
    // 基类 0x6f3fa600＝单指令 ret 8 空桩：不写任何槽。
    let mut buf = bonus::UnitBonusBuffer::default();
    bonus::BonusAbility::Base.write_2d4(&mut buf);
    assert_eq!(buf, bonus::UnitBonusBuffer::default());
}

// ===== v7 §7 ItemPool_Add 新增与同键覆写（5 断言） =====

#[test]
fn v7_item_pool_add_and_overwrite() {
    let (v, s) = load_emu();
    assert_eq!(v.pool_add.len(), 3);
    let mut pool = ItemPool::new();
    for (iid, w) in &v.pool_add {
        pool.add_item_type(*iid, *w);
    }
    let t = &s.pool_add;
    assert_eq!(pool.len() as u32, t.count, "pool_count");
    let e = pool.entries();
    assert_eq!(e[0].item_id, t.slot0_id, "pool_slot0_id");
    assert_eq!(e[0].weight.to_bits(), t.slot0_w, "pool_slot0_w");
    assert_eq!(e[1].item_id, t.slot1_id, "pool_slot1_id");
    assert_eq!(e[1].weight.to_bits(), t.slot1_w, "pool_slot1_w");
    // py 输入复核：第三条是同键覆写（ckng 1.5→4.0），phea 保持 2.5。
    assert_eq!(v.pool_add[0].0, v.pool_add[2].0, "探针第三项须为同键覆写");
    assert_eq!(f(t.slot0_w), v.pool_add[2].1);
}

// ===== v8 §8 增补一 U-I1 CItem_ConsumeCharge 四态（12 断言） =====

#[test]
fn v8_consume_charge_four_states() {
    let (v, s) = load_emu();
    for (i, row) in v.consume.iter().enumerate() {
        let txt = &s.consume[i];
        assert_eq!(row.label, txt.0, "两源 label 不等");
        assert_eq!(
            (row.exp_chg, row.exp_ev, row.exp_des),
            (txt.1, txt.2, txt.3),
            "两源期望不等：{}",
            row.label
        );
        // 探针：[ITEM+0x20]=flg、[ITEM+0x54]=销毁子对象、[ITEM+0x84]=chg0、
        // [ITEM+0x8c]=1、[ITEM+0x90]=2（持有者解析经 0x6F044150）。
        let mut item = ItemState::new(0, 0.0, 0.0);
        item.flags_20 = row.flg;
        item.charges_84 = row.chg0;
        item.owner_8c = Some(7);
        let mut use_events = 0u32;
        let out = consume_charge(&mut item, |owner| {
            assert_eq!(owner, Some(7), "持有者经 [item+0x8c..+0x90] 解析");
            use_events += 1;
        });
        assert_eq!(
            i64::from(out.use_event_emitted),
            txt.2,
            "consume_{}_ev",
            row.label
        );
        assert_eq!(
            i64::from(use_events),
            txt.2,
            "consume_{}_ev 回调计数",
            row.label
        );
        assert_eq!(
            i64::from(item.charges_84),
            txt.1,
            "consume_{}_chg",
            row.label
        );
        assert_eq!(
            i64::from(item.destroyed),
            txt.3,
            "consume_{}_des",
            row.label
        );
    }
    // 非无限次且 charges<=0：直接返回（证据档语句；向量未覆盖）——不递减、不发事件、不销毁。
    let mut item = ItemState::new(0, 0.0, 0.0);
    item.flags_20 = ITEM_FLAG_PERISHABLE | ITEM_FLAG_USABLE;
    item.charges_84 = 0;
    let out = consume_charge(&mut item, |_| panic!("不应到达发射步"));
    assert_eq!(out, Default::default());
    assert_eq!(item.charges_84, 0);
}

// ===== v9 §9 增补一 U-I4 ItemPool 抽取与移除（5 断言） =====

#[test]
fn v9_place_random_pick_and_remove() {
    let (v, s) = load_emu();
    assert_eq!(v.pick.len(), s.pick.len());
    // 探针池态承接 §7：slot0=(ckng,4.0)、slot1=(phea,2.5)，total=6.5。
    let mut pool = ItemPool::new();
    for (iid, w) in &v.pool_add {
        pool.add_item_type(*iid, *w);
    }
    for (i, (r, exp_py)) in v.pick.iter().enumerate() {
        let (r_txt, exp_txt) = s.pick[i];
        assert_eq!((r.to_bits(), *exp_py), (r_txt, exp_txt), "两源不等");
        assert_eq!(pool.place_random_pick(*r), Some(exp_txt), "pool_pick_r_{r}");
    }
    // Remove('ckng') → slot0 变 phea，count=1（保序左移覆盖）。
    assert!(pool.remove_item_type(v.remove_id));
    assert_eq!(pool.len() as u32, s.after_remove.0, "pool_after_remove_cnt");
    assert_eq!(
        pool.entries()[0].item_id,
        s.after_remove.1,
        "pool_after_remove_slot0"
    );
    // 移除不存在键：无命中不改表（"线性查找"未命中=无动作）。
    assert!(!pool.remove_item_type(fourcc(b"zzzz")));
    assert_eq!(pool.len(), 1);
    assert!(!pool.is_empty());
}
