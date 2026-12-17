//! DotA v6.83d「施法与购物」世界态链核验（DOTA-CASTSHOP-W 续棒 2，2026-12-17）。
//!
//! 对应 `docs/DOTA_STATUS.md` §7 建议验证顺序第 4 步「施法与购物」的世界态面：施法
//! 事件/物品事件的登记面与回调、施法状态机的事件码序列与前置门、背包充能消耗。
//! 先例 `dota_firstattack_e0328`；台架 `tests/dota_lane/mod.rs`（本地槽＝1）。
//! spell/effect.rs 的效果体域（SPELLSLOT-EV 已落面）不取；JASS 回调域零触碰。
//!
//! # 证据契约（在库，零新取证）
//!
//! - **施法域**（E-0310 消费）：`spell::cast`——5 阶段×双码事件组（玩家桶
//!   `0x80310..0x80314`／单位桶 `0x80321..0x80325`，`CastEvents::player()`）与
//!   `CastMachine`（begin_channel 发 CHANNEL 事件、`cast>0` 排 `0xd01bb` 否则直接
//!   进阶段 2）；`spell::precast`——`phase_check(has_mana,on_cooldown)` 门与
//!   `start_cooldown`/`timer_remaining` 冷却面（`0.01f` 重排）。
//! - **购物域**（E-0309 消费）：`emit_item_event`（Drop/Pickup/Use 两键序玩家桶
//!   `0x80230..232`→单位桶 `0x80255..257`，在册门先于借出）；
//!   `set_item_charges@0x6f1f5b50`（charges≤0 夹 0 置 `0x1000` 哨兵）与
//!   `consume_charge`（decremented/use_event_emitted/destroyed 三态）。
//! - **脚本原文（原版文件解析数据）**：main L97129–97132（`FKO` 施法 EFFECT 登记
//!   块）、L97122–97127（`FYO` 物品 PICKUP/DROP/PAWN 登记块）；脚本侧总量
//!   `UMI(t,EVENT_PLAYER_UNIT_SPELL_*)`＝CHANNEL 5/CAST 49/EFFECT 379/FINISH 5/
//!   ENDCAST 3，物品 `UMI(t,EVENT_PLAYER_UNIT_{DROP,PICKUP,USE,PAWN}_ITEM)`＝6/12/
//!   2/3——运行期在册数（模式函数/未执行支不跑 main）的上界。
//!
//! # 验收输入/预期
//!
//! 输入全部是显式供给（与购买/首攻两刀同口径）：单位与物品由测试经 native 创建
//! （玩家操作产物的替身）；施法状态机/充能面由测试显式驱动。预期由在库执行链与
//! 脚本原文推出：
//!
//! - 登记面：main 后施法玩家桶 CAST 16 行（1 触发器）／EFFECT 154 行（10 触发器）／
//!   FINISH 16 行（1 触发器）／CHANNEL·ENDCAST 零行（脚本侧 5/3 处调用都在未执行
//!   分支）；施法单位桶全零；物品玩家桶 DROP 90 行（6 触发器）／PICKUP 138 行
//!   （9 触发器）／USE 32 行（2 触发器）；物品单位桶全零；PAWN 1 行（1 触发器）。
//! - 物品回调：Pickup 发射把 0x80231 的 138 行注册逐行真求值（零结构化失败）、
//!   0x80256 零注册短路。
//! - 充能契约：charges=2 三次消耗＝前两次 decremented+use_event_emitted、第三次
//!   双否；set_item_charges(0) 置 `0x1000` 哨兵。
//! - 施法状态机：玩家桶事件码序列 CHANNEL→CAST→EFFECT→FINISH→ENDCAST
//!   （0x80310..0x80314，cast=0 一口气形）；precast `phase_check` 真值表；
//!   `start_cooldown`→`timer_remaining` 递减面。
//! - **现状钉（缺口）**：施法事件只有登记面与状态机事件码收集（`CastMachine::
//!   emitted`），产品没有域层施法事件 fire 通道——0x80312 的 154 行在册触发器无从
//!   由施法链触发（验收位在档）。
//!
//! # 边界
//!
//! 只验世界态与显式驱动链：不验订单下发（Y-③ 沿首攻刀）、不验 spell/effect.rs
//! 效果体域、不宣称任意 DotA 技能可施放。`--nocapture` 输出 `SCRIPT`、`REG`、
//! `ITEM`、`CHARGE`、`CAST` 行。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

#[path = "dota_castshop/mod.rs"]
mod castshop;

use castshop::harness::*;
use castshop::pins::check_script;
use dota_lane::skip_or_fail;

/// 脚本对拍：FKO/FYO 两登记块＋脚本侧总量（上界）。
#[test]
fn dota_castshop_registration_blocks_match_script() {
    let script = match dota_lane::read_dota_script() {
        Ok(s) => s,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    check_script(&script);
}

/// 登记面：main 后施法五键双桶＋物品三键双桶＋PAWN 的在册行数/触发器数。
#[test]
fn dota_cast_and_item_event_registrations_at_main() {
    let mut lane = match lane_boot() {
        Some(l) => l,
        None => return,
    };
    open_gate(&mut lane);
    let r = registration_readings(&mut lane);
    eprintln!(
        "REG spell_p=({:?},{:?},{:?},{:?},{:?}) spell_u=({:?},{:?},{:?},{:?},{:?}) item_p=({:?},{:?},{:?}) item_u=({:?},{:?},{:?}) pawn={:?}",
        r.spell_cast_p,
        r.spell_effect_p,
        r.spell_finish_p,
        r.spell_channel_p,
        r.spell_endcast_p,
        r.spell_cast_u,
        r.spell_effect_u,
        r.spell_finish_u,
        r.spell_channel_u,
        r.spell_endcast_u,
        r.item_drop_p,
        r.item_pickup_p,
        r.item_use_p,
        r.item_drop_u,
        r.item_pickup_u,
        r.item_use_u,
        r.pawn
    );
    assert_eq!(r.spell_cast_p, (16, 1), "0x80311 在册（行,触发器）");
    assert_eq!(r.spell_effect_p, (154, 10), "0x80312 在册");
    assert_eq!(r.spell_finish_p, (16, 1), "0x80313 在册");
    assert_eq!(
        r.spell_channel_p,
        (0, 0),
        "0x80310 零在册（5 处调用都在未执行分支）"
    );
    assert_eq!(
        r.spell_endcast_p,
        (0, 0),
        "0x80314 零在册（3 处调用都在未执行分支）"
    );
    assert_eq!(r.spell_channel_u, (0, 0), "0x80321 零在册");
    assert_eq!(r.spell_cast_u, (0, 0), "0x80322 零在册");
    assert_eq!(r.spell_effect_u, (0, 0), "0x80323 零在册");
    assert_eq!(r.spell_finish_u, (0, 0), "0x80324 零在册");
    assert_eq!(r.spell_endcast_u, (0, 0), "0x80325 零在册");
    assert_eq!(r.item_drop_p, (90, 6), "0x80230 在册");
    assert_eq!(r.item_pickup_p, (138, 9), "0x80231 在册");
    assert_eq!(r.item_use_p, (32, 2), "0x80232 在册");
    assert_eq!(r.item_drop_u, (0, 0), "0x80255 零在册");
    assert_eq!(r.item_pickup_u, (0, 0), "0x80256 零在册");
    assert_eq!(r.item_use_u, (0, 0), "0x80257 零在册");
    assert_eq!(r.pawn, (1, 1), "0x8030F 在册（main L97125）");
}

/// 物品回调：Pickup 发射把 0x80231 的 138 行注册逐行真求值（零结构化失败），
/// 0x80256 零注册短路。
#[test]
fn dota_item_pickup_event_fires_script_triggers() {
    let mut lane = match lane_boot() {
        Some(l) => l,
        None => return,
    };
    open_gate(&mut lane);
    let (unit, item) = create_unit_with_item(&mut lane);
    let (report, journal) = emit_pickup(&mut lane, unit, item);
    eprintln!(
        "ITEM keys={:?} fails={}",
        report
            .keys
            .iter()
            .map(|k| (
                k.key,
                k.gate_short_circuit,
                k.dispatched.len(),
                k.action_runs.len()
            ))
            .collect::<Vec<_>>(),
        failure_reasons(&journal).len()
    );
    assert_eq!(report.keys.len(), 2, "Pickup 两键序");
    assert_eq!(report.keys[0].key, 0x80231, "玩家桶键");
    assert!(!report.keys[0].gate_short_circuit, "0x80231 有在册");
    assert_eq!(report.keys[0].dispatched.len(), 138, "0x80231 全量分发");
    assert!(
        report.keys[0].dispatched.iter().all(|(_, o)| matches!(
            o,
            war3::script_runtime::trigger_events::DispatchOutcome::Fired(_)
        )),
        "0x80231 全部分发站点火"
    );
    assert_eq!(report.keys[1].key, 0x80256, "单位桶键");
    assert!(report.keys[1].gate_short_circuit, "0x80256 零注册短路");
    assert!(
        failure_reasons(&journal).is_empty(),
        "物品发射窗内零结构化失败"
    );
}

/// 充能契约：charges=2 三次消耗＝前两次 decremented+use_event_emitted、第三次双否；
/// `set_item_charges(0)` 置 `0x1000` 哨兵（E-0309 Q1）。
#[test]
fn dota_item_charge_consumption_contract() {
    let mut item = new_item(fourcc_of("gold"));
    set_charges(&mut item, 2);
    assert_eq!(item.charges_84, 2, "charges 可写");
    let uses = std::cell::Cell::new(0);
    let a = consume(&mut item, |_| uses.set(uses.get() + 1));
    let b = consume(&mut item, |_| uses.set(uses.get() + 1));
    let c = consume(&mut item, |_| uses.set(uses.get() + 1));
    eprintln!(
        "CHARGE a={a:?} b={b:?} c={c:?} uses={} charges={}",
        uses.get(),
        item.charges_84
    );
    assert!(
        a.decremented && a.use_event_emitted && !a.destroyed,
        "第一次消耗"
    );
    assert!(
        b.decremented && b.use_event_emitted && !b.destroyed,
        "第二次消耗"
    );
    assert!(!c.decremented && !c.use_event_emitted, "第三次：零充能双否");
    assert_eq!(uses.get(), 2, "use 回调恰两次");
    assert_eq!(item.charges_84, 0, "充能耗尽归零");
    set_charges(&mut item, 0);
    assert!(
        item.charges_84 == 0 && item.flags_20 & 0x1000 != 0,
        "set_item_charges(0)＝夹 0＋0x1000 哨兵（E-0309 Q1）"
    );
}

/// 施法状态机：玩家桶五阶段事件码序列（cast=0 一口气形）＋precast 门真值表＋
/// 冷却 schedule 面。
#[test]
fn dota_cast_machine_emits_five_phase_events() {
    use war3::world_runtime::spell::precast;
    let (emitted, _flags) = run_cast_player();
    eprintln!("CAST emitted={emitted:?}");
    assert_eq!(
        emitted,
        vec![0x80310, 0x80311, 0x80312, 0x80313, 0x80314],
        "玩家桶五阶段事件码序（CHANNEL→CAST→EFFECT→FINISH→ENDCAST）"
    );
    // precast 门真值表（S3 `phase_check`）。
    assert!(precast::phase_check(true, false), "有蓝无冷却＝过");
    assert!(!precast::phase_check(false, false), "无蓝＝拒");
    assert!(!precast::phase_check(true, true), "冷却中＝拒");
    assert!(!precast::phase_check(false, true), "双拒");
    // 冷却 schedule 面：start_cooldown→timer_remaining 递减、on_cooldown_done 清。
    let mut abil = new_ability(0x4141_4242);
    let sched = precast::start_cooldown(&mut abil, 5.0);
    assert_eq!(sched.event, 0xD01_BE, "冷却排定事件 0xd01be（E-0310 S3）");
    assert!(
        abil.flags_20 & war3::world_runtime::spell::cast::ABIL_FLAG_BACKSWING == 0,
        "冷却旗不与后摇位混同"
    );
    precast::on_cooldown_done(&mut abil);
    assert!(
        abil.flags_20 & war3::world_runtime::spell::ability::ABIL_FLAG_ON_COOLDOWN == 0,
        "到点清冷却位"
    );
}

/// 施法事件发射通道验收位（2026-12-17）：施法 EFFECT 事件（0x80312）能触发 DotA
/// 在册触发器（154 行）真求值。当前红——产品没有域层施法事件 fire 通道（
/// `CastMachine::emitted` 只收集事件码），登记面与发射面断开。通道落码后去掉
/// `ignore`。
#[test]
#[ignore = "施法事件域层 fire 通道未建模：emitted 只收集事件码（见模块头）"]
fn dota_cast_effect_event_fires_script_triggers() {
    let mut lane = match lane_boot() {
        Some(l) => l,
        None => return,
    };
    open_gate(&mut lane);
    let (unit, _item) = create_unit_with_item(&mut lane);
    let (dispatched, journal) = emit_spell_effect(&mut lane, unit, 0x4141_4242);
    assert_eq!(dispatched.len(), 154, "0x80312 全量分发");
    assert!(dispatched.iter().all(|(_, o)| matches!(
        o,
        war3::script_runtime::trigger_events::DispatchOutcome::Fired(_)
    )));
    assert!(failure_reasons(&journal).is_empty(), "零结构化失败");
}
