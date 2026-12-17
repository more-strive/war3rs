//! DotA v6.83d「击杀与死亡结算」世界态链核验（DOTA-KILLSETTLE-W，2026-12-17）。
//!
//! 对应 `docs/DOTA_STATUS.md` §5「补刀、反补、击杀结算、建筑摧毁、兵线变化｜
//! 待验证」行的首段验收面：从单位死亡事件追踪至地图规则（死亡处理器/击杀计分）
//! 与击杀归因。先例 `dota_firstattack_e0328`／`dota_lane_spawn_e0328`；台架
//! `tests/dota_lane/mod.rs`（本地槽 1）。
//!
//! # 证据契约（在库，零新取证——E-0318 增补三节消费）
//!
//! - **IsUnitType case1 DEAD 臂**（E-0318 增补 BATTLE-DEADARM-EV R444，2026-12-17）：
//!   跳表 `0x6f1e8e14` case1→`0x6f1e8cf2`＝`jmp [eax+0x13c]` 虚调尾跳；CUnit vt
//!   `0x6fa4a704`+0x13c 槽＝叶体 `0x6f671fc0` 10B/4 条＝`mov eax,[ecx+0x5c]/shr
//!   eax,8/and eax,1/ret`——**DEAD 谓词＝`flags_5c>>8&1`（bit0x100 旗标读）**；
//!   与 E-0247 死亡处理器写侧 `+0x5c|=0x100|0x20`（⑥旗标步）同 dword 单源对合
//!   （读侧 bit8＝写侧 0x100）。R445（BATTLE-DEADVT-EV）：CUnit 无 RTTI 派生类
//!   覆写分叉——`flags_5c>>8&1` 对全部单位对象有效。null unit→0；默认臂（ut>
//!   0x1a）→0。
//! - **GetKillingUnit `0x6f1e2dc0`**（E-0318 增补 R444 字节全臂 86B/30 条＋
//!   R447 BATTLE-DEADTAILS-EV 链尾全闭）：键门双桶 {0x80214,0x80235}（不匹配→
//!   0，asm XOR/RET 直证）→匹配臂＝killer 解析体（unit 线 evt+0x2c/0x30＝
//!   `0x6f668640`、player 线 evt+0x38/0x3c＝`0x6f248390`→共享解析 `0x6f044150`
//!   →tag 体 `0x6f037350`→wrap `0x6f2651d0` 句柄注册）。**无 killer／无效
//!   killer＝返 0 非拒**（引擎 pair{-1,-1}→解析 0→wrap(0) 同型）。产品消费面
//!   ＝死亡 fire 窗口击杀源槽 `ctx_event_killer`（发射侧 killer 句柄在发射时
//!   已知，不复刻引擎槽 5/解析链——R447 消费语义收口）。
//! - **死亡发射面**：`emit_unit_death`（E-0247 三键契约 0x80214→0x80235→
//!   0x80259 引擎序；fire 核 FUN_6f245080 转录＋分发站）——killer 由发射侧
//!   供给并写入死亡 fire 窗口（本刀落码：发射窗置、收口清）。
//! - **脚本原文（原版文件解析数据，权威输入）**：DotA v6.83d `scripts\war3map.j`
//!   击杀结算消费面——死亡触发器 `DG`（L93496–93500：BO[0]/CO[0]/DO 三玩家
//!   `EVENT_PLAYER_UNIT_DEATH` 注册＋动作 `UP1`）；`UP1` 击杀计分臂
//!   `C[pid(GetOwningPlayer(GetKillingUnit()))]+1`（L12565，`DO=Player(12)` 分支）；
//!   英雄击杀结算 `OPO` 读入 `GetDyingUnit/GetKillingUnit/GetOwningPlayer`
//!   （L13231–13233，赏金/资源/播报链头）；死亡闸 `IC1`＝
//!   `GetUnitTypeId(u)<1 or IsUnitType(u,UNIT_TYPE_DEAD)`（L4484——出兵前奏
//!   `SXO→IC1` 与其他调用站的共用判据）；`GetKillingUnit` 全脚本 198 站／46 函数。
//!
//! # 验收输入/预期
//!
//! 输入全部显式供给（先例口径）：两名英雄/野怪由测试经 `CreateUnit` 创建（玩家
//! 输入产物的替身）；击杀源句柄由发射侧 killer 参数显式供给；死亡旗标由
//! `set_unit_flags_5c` 直注（测试/宿主显式面——E-0247 死亡处理器写侧值）。预期：
//!
//! - 脚本对拍：IC1/UP1/OPO/DG 四块逐行钉值＋GetKillingUnit 198 站总量。
//! - IsUnitType DEAD 世界态：活性单位→0；注入死亡处理器写面值
//!   `0x100|0x20|0x200`→1；位选择性（仅 0x200/仅 0x20→0、仅 0x100→1）；
//!   null 句柄→0。
//! - GetKillingUnit 读侧：死亡双桶键＋killer 句柄→killer；killer 缺席→0
//!   （非拒）；非死亡键→0；无 fire 窗→0；同窗 GetDyingUnit 沿源槽。
//! - 死亡发射窗（killer 有/无两形）：三键序与在册分发钉值（202/45）＋发射窗
//!   零结构化拒（原两拒点 GetKillingUnit/IsUnitType DEAD 落码后翻面——firstattack
//!   套件拒因现状钉同刀清空）。
//!
//! # 显式输入与已登记缺口
//!
//! - **死亡旗标写方**：产品死亡处理器（attack_chain `death_process` ⑥步
//!   `flags_5c|=0x100|0x20`）作用于执行链显式输入域 `AttackTargetFace`，世界态
//!   `UnitRecord` 的死亡旗标接线（承伤管线→世界态记录同步）未建模——本套件
//!   DEAD 旗用 `set_unit_flags_5c` 直注（测试/宿主面，写侧值=E-0247 证据）。
//! - **击杀结算脚本值面不取**：UP1 计分数组 `C[]`、OPO 赏金/资源链（玩家资源
//!   写方 `O0O`/`UT1`）的世界态效果依赖脚本变量读出面与更深 handler 走查——
//!   本套件断言发射窗零拒与读侧契约，脚本值面归后续结算域窗（沿留）。
//! - **killer=None 全窗**：OPO 对 null killer 有脚本级回退（L13271/L13325
//!   `AB1=I6O`）；发射窗 killer=None 形零拒为运行期实测断言（见测试④）。
//!
//! # 边界
//!
//! 只验读侧契约与发射窗世界态：不验赏金数值链（OPO 内业）、不验补刀/反补判定
//! （脚本血量比较面）、不验建筑摧毁与兵线后续生成（出兵面=lane 套件）、不验
//! 世界态死亡旗标写方接线（上列缺口）。`--nocapture` 输出 `SCRIPT`、`DEAD`、
//! `KILL`、`EMIT` 行。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

#[path = "dota_killsettle/mod.rs"]
mod killsettle;

use dota_lane::{read_dota_script, skip_or_fail};
use killsettle::pins::check_script;
use killsettle::{
    create_unit, emit_death_events, failure_reasons, failure_reasons_verbose, killsettle_boot,
    open_gate, slot, ATTACKER_KIND, TARGET_KIND,
};
use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::NativeBridge;
use war3::script_runtime::tick_exec::TickExecCore;

/// 攻击者创建位（负坐标侧近卫出生域——先例 firstattack 同域）。
const ATTACKER_AT: [f32; 2] = [-6000.0, 6000.0];
/// 目标创建位（相邻位）。
const TARGET_AT: [f32; 2] = [-5900.0, 6000.0];

/// 脚本对拍：死亡结算链消费面（IC1/UP1/OPO/DG）逐行钉值＋GetKillingUnit 总量。
#[test]
fn dota_killsettle_script_death_consumers_match_script() {
    let script = match read_dota_script() {
        Ok(s) => s,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    // 机械总量（jass_corpus 同口径——期望值由语料机械推出，不抄实跑读数）。
    let sites = dota_lane::script_call_sites(&script, "GetKillingUnit");
    let fns = crate::common::jass_corpus::jass_functions(&script)
        .into_iter()
        .filter(|(_, lines)| {
            lines.iter().any(|l| {
                crate::common::jass_corpus::call_site_names(l)
                    .iter()
                    .any(|n| *n == "GetKillingUnit")
            })
        })
        .count();
    eprintln!("SCRIPT GetKillingUnit sites={sites} fns={fns}");
    check_script(&script, sites, fns);
}

/// IsUnitType case1 DEAD 世界态（E-0318 R444 契约：`flags_5c>>8&1`）。
#[test]
fn dota_killsettle_is_unit_type_dead_world_state() {
    let mut lane = match killsettle_boot() {
        Some(l) => l,
        None => return,
    };
    open_gate(&mut lane);
    let (attacker, victim) = {
        let a = create_unit(&mut lane, ATTACKER_KIND, 1, ATTACKER_AT);
        let v = create_unit(&mut lane, TARGET_KIND, 7, TARGET_AT);
        (a, v)
    };
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let is_dead = |core: &mut TickExecCore, h: i32| -> i32 {
        core.try_call(
            "IsUnitType",
            &[slot(slot_kind::HANDLE, h), slot(slot_kind::INTEGER, 1)],
        )
        .expect("IsUnitType 过桥")
        .value
    };
    // 活性面：创建初值 flags_5c=0 →DEAD=0。
    assert_eq!(is_dead(&mut exec.core, attacker), 0, "活性攻击者 DEAD=0");
    assert_eq!(is_dead(&mut exec.core, victim), 0, "活性目标 DEAD=0");
    // 死亡处理器写面值（E-0247 ⑥步 +0x5c|=0x100|0x20＋腐化就绪 0x200 同 dword）。
    exec.core.set_unit_flags_5c(victim, 0x100 | 0x20 | 0x200);
    assert_eq!(
        is_dead(&mut exec.core, victim),
        1,
        "死亡处理器写面值→DEAD=1"
    );
    // 位选择性：bit8 之外的死亡链旗标不翻 DEAD。
    exec.core.set_unit_flags_5c(victim, 0x200);
    assert_eq!(
        is_dead(&mut exec.core, victim),
        0,
        "仅腐化就绪 0x200→DEAD=0"
    );
    exec.core.set_unit_flags_5c(victim, 0x20);
    assert_eq!(is_dead(&mut exec.core, victim), 0, "仅 0x20→DEAD=0");
    exec.core.set_unit_flags_5c(victim, 0x100);
    assert_eq!(is_dead(&mut exec.core, victim), 1, "仅 0x100→DEAD=1");
    // null 句柄→0（unit 解析失败→false）。
    assert_eq!(is_dead(&mut exec.core, 0), 0, "null 句柄 DEAD=0");
    eprintln!("DEAD world-state pins ok");
}

/// GetKillingUnit 读侧契约（E-0318 R444/R447：键门双桶＋killer 发射侧供给＋
/// 无 killer 返 0 非拒）——合成 fire 窗（宿主/测试显式注入面）。
#[test]
fn dota_killsettle_killing_unit_read_side_contract() {
    let mut lane = match killsettle_boot() {
        Some(l) => l,
        None => return,
    };
    open_gate(&mut lane);
    let (attacker, victim) = {
        let a = create_unit(&mut lane, ATTACKER_KIND, 1, ATTACKER_AT);
        let v = create_unit(&mut lane, TARGET_KIND, 7, TARGET_AT);
        (a, v)
    };
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let read = |core: &mut TickExecCore, name: &str| -> i32 {
        core.try_call(name, &[]).expect("读侧 native 过桥").value
    };
    // 死亡双桶键＋killer 句柄→killer。
    exec.core.set_event_ctx(0x80214, victim);
    exec.core.set_event_ctx_killer(Some(attacker));
    assert_eq!(
        read(&mut exec.core, "GetKillingUnit"),
        attacker,
        "0x80214 窗 killer 句柄直读"
    );
    assert_eq!(read(&mut exec.core, "GetDyingUnit"), victim, "同窗源槽沿读");
    exec.core.set_event_ctx(0x80235, victim);
    assert_eq!(
        read(&mut exec.core, "GetKillingUnit"),
        attacker,
        "0x80235 窗 killer 句柄直读"
    );
    // killer 缺席→0（无 killer 返 0 非拒——引擎 pair{-1,-1} 同型）。
    exec.core.set_event_ctx_killer(None);
    assert_eq!(
        read(&mut exec.core, "GetKillingUnit"),
        0,
        "无 killer→0 非拒"
    );
    // killer=0（无效句柄）→0。
    exec.core.set_event_ctx_killer(Some(0));
    assert_eq!(read(&mut exec.core, "GetKillingUnit"), 0, "无效 killer→0");
    // 非死亡键（攻击键 0x80212）→0（键门）。
    exec.core.set_event_ctx(0x80212, victim);
    exec.core.set_event_ctx_killer(Some(attacker));
    assert_eq!(read(&mut exec.core, "GetKillingUnit"), 0, "非死亡键→0");
    // 无 fire 窗→0（收口清）。
    exec.core.clear_event_ctx();
    assert_eq!(read(&mut exec.core, "GetKillingUnit"), 0, "无 fire 窗→0");
    eprintln!("KILL read-side contract ok");
}

/// 死亡发射窗（真实 fire 窗）：三键序/在册分发钉值＋零结构化拒（killer 有/无
/// 两形）——原 GetKillingUnit/IsUnitType DEAD 两拒点落码后翻面。
#[test]
fn dota_killsettle_death_emission_window_settles_without_rejects() {
    let mut lane = match killsettle_boot() {
        Some(l) => l,
        None => return,
    };
    open_gate(&mut lane);
    let attacker = create_unit(&mut lane, ATTACKER_KIND, 1, ATTACKER_AT);
    let victim = create_unit(&mut lane, TARGET_KIND, 7, TARGET_AT);
    let victim2 = create_unit(&mut lane, TARGET_KIND, 7, [-5800.0, 6000.0]);

    // killer=Some（击杀归因形）。
    let (emit_a, journal_a) = emit_death_events(&mut lane, victim, Some(attacker));
    eprintln!(
        "EMIT killer=Some keys={:?}",
        emit_a
            .keys
            .iter()
            .map(|k| (k.key, k.dispatched.len(), k.action_runs.len()))
            .collect::<Vec<_>>()
    );
    assert_eq!(emit_a.keys.len(), 3, "死亡三键");
    assert_eq!(emit_a.keys[0].key, 0x80214, "owner 玩家桶");
    assert_eq!(emit_a.keys[0].dispatched.len(), 202, "0x80214 全量分发");
    assert!(
        emit_a.keys[0].action_runs.len() >= 1,
        "0x80214 死亡处理器动作真执行"
    );
    assert_eq!(emit_a.keys[1].key, 0x80235, "单位自桶");
    assert_eq!(emit_a.keys[1].dispatched.len(), 45, "0x80235 全量分发");
    assert_eq!(emit_a.keys[2].key, 0x80259, "widget 面");
    let rejects_a = failure_reasons(&journal_a);
    eprintln!(
        "EMIT killer=Some rejects={rejects_a:?} verbose={:?}",
        failure_reasons_verbose(&journal_a)
    );
    assert_eq!(
        rejects_a,
        Vec::<(&'static str, String)>::new(),
        "死亡发射窗（killer=Some）零结构化拒——原两拒点 E-0318 R444 落码后翻面"
    );

    // killer=None（无归因形——OPO 脚本级回退 AB1=I6O；GetKillingUnit 返 0 非拒）。
    let (emit_b, journal_b) = emit_death_events(&mut lane, victim2, None);
    eprintln!(
        "EMIT killer=None keys={:?}",
        emit_b
            .keys
            .iter()
            .map(|k| (k.key, k.dispatched.len(), k.action_runs.len()))
            .collect::<Vec<_>>()
    );
    assert_eq!(emit_b.keys.len(), 3, "死亡三键（killer=None）");
    assert_eq!(
        emit_b.keys[0].dispatched.len(),
        202,
        "0x80214 全量分发（None 形）"
    );
    let rejects_b = failure_reasons(&journal_b);
    eprintln!(
        "EMIT killer=None rejects={rejects_b:?} verbose={:?}",
        failure_reasons_verbose(&journal_b)
    );
    assert_eq!(
        rejects_b,
        Vec::<(&'static str, String)>::new(),
        "死亡发射窗（killer=None）零结构化拒——无 killer 返 0 非拒（E-0318 R444 契约）"
    );
}
