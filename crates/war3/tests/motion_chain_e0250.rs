//! E-0250 运动步进链 e2e（2026-11-18 移动窗接线刀，纯消费零新 job）。
//!
//! **适用范围**（E-0250 增补五事实 AD，勘正候选 15；2026-11-30 改标）：本文件
//! 跑的步进核与 0xd019c 到期链是**弹道／驱动体的运动步进**——V-M8 与域面／
//! 编队用例证明的是「投射步进核在单位输入上自洽」，不是引擎单位行走的还原
//! 口径（单位行走＝路径带 CLrPath 族，未取证）。接单→装载→到期批处理的
//! **正式入口管线**与域面改写链（环回退／编队布点，E-0261）本身照常验收。
//!
//! **正式订单入口全程**（V-M8）：真图 Booty Bay 装载会话→开跑（join→
//! state3→playing）→`submit_unit_order`（E-0210 0x11 wire 22B）→出站门→
//! `flush_outbox`（0x1f 帧文法）→`frame` 内时钟泵信用→命令泵 fire（
//! FUN_6f30ada0 观察者对）→**MemberA 消费带收集**（FUN_6f216530 读法）→
//! 帧内排空→CGroup 广播（选择快照=F3 真档 doo 实体选择）→接单（
//! FUN_6f680620）→装载即时首施加（FUN_6f6b2c70）→逐帧 AsyncIdle 到期
//! 批处理（FUN_6f02eef0）→逐帧位置（provider 双域）→到达吸附+脱离。
//! 不直调 apply_step、不手工注入位置。
//!
//! 域面（V-M2/V-M3/编队）：w3e 可走性格（BlockingGrid）+格映射（E-0268
//! Booty Bay 原点钉值 x0=−12544/y0=−6400）+环回退修正+双员编队布点。

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::netcmd::SendGateReadings;
use war3::tick_runtime::{HudRefreshCause, WorldTickHost};
use war3::world_entry::WorldEntryChain;
use war3::world_order::UnitOrder;
use war3::world_runtime::motion_chain::{MotionChainCells, MotionChainRow, MotionDomainFace};
use war3::world_runtime::motion_exec::MotionCells;
use war3::world_runtime::pathing::pathable_type_mask;
use war3::world_runtime::unit_orders::{UnitOrderMasks, ORDER_MOVE, ORDER_STOP};
use war3::worldclock::ClockEvent;
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（序号唯一路径防并行互踩）。
fn booty_path(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("motion_chain_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

fn loaded_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

fn mk_chain(tag: &str) -> WorldEntryChain {
    WorldEntryChain::new(loaded_session(tag), NonZeroUsize::new(2).unwrap(), 1)
}

/// 全门放行宿主（运动面两门读数=true：[CGameUI+0x258]==0 ∧ [host+0x3c]==0
/// ——AsyncIdle 到期批处理门开）。
#[derive(Default)]
struct FullHost;

impl WorldStartHost for FullHost {
    fn world_init(&mut self) -> bool {
        true
    }
    fn gate_flag(&mut self) -> bool {
        true
    }
    fn session_switch_reset(&mut self) -> bool {
        true
    }
    fn gate_0x104(&mut self) -> bool {
        true
    }
    fn mapset_ready(&mut self) -> bool {
        true
    }
    fn jass_session(&mut self, _arg: u32, _extras_ok: bool) -> bool {
        true
    }
    fn rate_idx_param(&mut self) -> u32 {
        0
    }
    fn probe_0210a0(&mut self) -> bool {
        true
    }
    fn cgameui_present(&mut self) -> bool {
        true
    }
    fn in_game_mode(&mut self) -> bool {
        true
    }
    fn gfx_adapter_ok(&mut self) -> bool {
        true
    }
    fn has_pending_result(&mut self) -> bool {
        false
    }
}

impl WorldTickHost for FullHost {
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
    fn cgameui_present(&mut self) -> bool {
        true
    }
    fn command_chain_step(&mut self) -> Option<i32> {
        Some(25)
    }
    fn cgameui_258_zero(&mut self) -> bool {
        true
    }
    fn timer_batch_gate_3c(&mut self) -> bool {
        true
    }
    fn command_pump(&mut self, _event: ClockEvent) {}
    fn hud_refresh(&mut self, _cause: HudRefreshCause) {}
}

/// F3 开跑合法链。
fn open_gate(chain: &mut WorldEntryChain, host: &mut FullHost) {
    chain
        .begin_world(host, true, 0, 0)
        .expect("begin_world 全门放行");
    let desc = [0u32; 46];
    assert!(chain.net_join(host, 0, 1, true, &desc, 1, 7).unwrap());
    assert!(chain.net_event_state3(host, 0, 1).unwrap());
    assert!(chain.net_event_playing(host, 0, 1).unwrap());
}

fn open_db() -> war3::objdb::UnitObjDb {
    let mut chain = war3::objdb::EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    war3::objdb::UnitObjDb::load(&mut chain).expect("单位/物品族装载")
}

fn open_families() -> war3::entity_store::DooFamilyBands {
    let mut chain = war3::objdb::EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    war3::entity_store::DooFamilyBands::load(&mut chain).expect("族带装载")
}

/// 运动链 cell 组（BSS/运行期值显式供给；门 2 乘子 0.25=reach=速度·0.5s）。
fn motion_cells() -> MotionChainCells {
    MotionChainCells {
        motion: MotionCells {
            zero_cell: 0.0,
            step_gate: 0.25,
            tail_window: 1.0,
            cap_subtrahend: 0.0,
            quantum: 0.05,
        },
        p4: 1.0,
        p5: 1.0,
        // 地图域下界（E-0268 Booty Bay 原点钉值 x0=−12544/y0=−6400）；余量 0、
        // 上界未供给 ⇒ 钳制＝纯下界（入口对账站随后按会话地形供给完整矩形，
        // 目标均在域内——断言不受影响）。
        map_lo_x: -12544.0,
        map_lo_y: -6400.0,
        map_hi_x: None,
        map_hi_y: None,
        map_margin: 0.0,
    }
}

// ===== V-M8：正式入口全程（投射步进核在单位输入上：直线步进→到达→停止） =====

#[test]
fn formal_entry_steps_unit_input_across_real_map() {
    let mut chain = mk_chain("e2e");
    let mut host = FullHost;
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();

    // 运动链供给（W1-B 单位域=显式输入）+真档前置（doo 实体仓——选择门）。
    chain.set_motion_cells(motion_cells());
    let db = open_db();
    let families = open_families();
    chain.assemble_prelude(&db, &families);
    // 真档 doo 实体：首实体 id（E-0229 doo 放置域）。
    let entity = chain
        .prelude()
        .and_then(|p| p.entities.instances().next().map(|i| i.entity_id))
        .expect("Booty Bay doo 实体非空");
    let unit = entity.get();
    let start = [-12544.0 + 64.0 * 20.0, -6400.0 + 64.0 * 20.0];
    chain.unit_commands_mut().attach_unit(
        unit,
        UnitOrderMasks::open(1, 1),
        0,
        270.0,
        start[0],
        start[1],
    );
    // 选择该实体（选择域=广播成员；E-0262 [player+0x34] 本地槽承载）。
    assert!(chain.select_entity(entity), "真档 doo 实体可单选");

    // 正式提交：0x11 wire（订单 id+目标点）→出站门→出站缓冲。
    let target = [start[0] + 810.0, start[1]];
    let receipt = chain
        .submit_unit_order(
            UnitOrder::point_order(ORDER_MOVE, target[0], target[1]),
            &SendGateReadings::OPEN,
        )
        .expect("出站门放行");
    assert_eq!(receipt.code, 0x000a_0011);
    assert_eq!(receipt.payload.len(), 22, "E-0250 事实G wire=22B");

    // 装配环回（0x1f 帧文法；pump_flag=true→本机槽 1 带=全通——E-0210
    // 刀G 槽位透传：单位操作族经本机槽带到达消费带）。
    let record = chain.flush_outbox(0x1f, 0x42, 0, true).expect("非空缓冲");
    assert_eq!(record.frame, 0x1f);

    // 帧一：时钟泵信用→泵 fire→消费带收集→帧尾排空（接单+装载）。
    let ts0 = 25;
    let rep = chain.frame(&mut host, ts0).expect("走时门开");
    assert!(rep.cause.game_ticks >= 1, "泵 fire 需 GameTick 信用");
    let st = chain.unit_commands_mut();
    assert_eq!(
        st.order_of(unit).unwrap().current_id,
        ORDER_MOVE,
        "接单落记录"
    );
    assert_eq!(st.order_of(unit).unwrap().point, Some(target));
    // 帧内序=引擎序（fire〔turn 环〕→消费带同步→装载即时首施加→AsyncIdle
    // 到期批处理）：帧末位置=起点+速度·帧增量（vel 已装位、锚=装载时刻）。
    let v = st.velocity(unit).unwrap();
    assert!((v[0] - 270.0).abs() < 1.0 && v[1].abs() < 1e-2, "vel={v:?}");
    drop(st);

    // 逐帧：AsyncIdle 到期批处理驱动（dt=25ms）。
    let dt_ms = 25i32;
    let speed = 270.0f32;
    let mut last = start;
    let mut arrived = false;
    for i in 1..=140 {
        chain.frame(&mut host, ts0 + i * dt_ms).expect("帧驱动");
        // 时期=运动域世界帧时钟（帧 1 已推进一增量：装载锚=0）。
        let t = chain.unit_commands_ref().world_t();
        let p = chain.unit_position(unit).expect("位置单一源");
        let expect_x = start[0] + speed * t;
        if (p[0] - target[0]).abs() < 2.0 {
            // 到达（位置外插落点=目标；吸附施加按软浮点累加可差 1 ulp）。
            arrived = true;
            break;
        }
        assert!(
            (p[0] - expect_x).abs() < 4.0 && (p[1] - start[1]).abs() < 4.0,
            "i={i} t={t} p={p:?} expect_x={expect_x}"
        );
        last = p;
    }
    assert!(arrived, "140 帧（3.5s）内到达：last={last:?}");
    // 到达后：位置冻结+vel=0（再两帧收施加态）。
    chain.frame(&mut host, ts0 + 200 * dt_ms).ok();
    chain.frame(&mut host, ts0 + 201 * dt_ms).ok();
    let p = chain.unit_position(unit).unwrap();
    assert!((p[0] - target[0]).abs() < 2.0, "到达落点={p:?}");
    assert_eq!(
        chain.unit_commands_mut().velocity(unit).unwrap(),
        [0.0, 0.0],
        "到达后 vel=0"
    );
    assert!(chain
        .unit_commands_journal()
        .iter()
        .any(|r| matches!(r, MotionChainRow::ArrivalDetached { .. })));

    // 停止面（第二单）：新目标中途 stop→复位站冻结。
    let unit2_target = [start[0] + 900.0, start[1] + 300.0];
    chain
        .submit_unit_order(
            UnitOrder::point_order(ORDER_MOVE, unit2_target[0], unit2_target[1]),
            &SendGateReadings::OPEN,
        )
        .unwrap();
    chain.flush_outbox(0x1f, 0x42, 0, true);
    chain.frame(&mut host, ts0 + 210 * dt_ms).ok();
    for i in 211..216 {
        chain.frame(&mut host, ts0 + i * dt_ms).ok();
    }
    let before = chain.unit_position(unit).unwrap();
    assert!(before[0] > target[0], "第二单已前进：{before:?}");
    chain
        .submit_unit_order(
            UnitOrder::Basic {
                a: 0,
                b: 0,
                c: 0,
                d: 0,
            },
            &SendGateReadings::OPEN,
        )
        .ok(); // 0x10 占位（不消费）
               // stop 经立即族通道（消费带=0x11 only——立即单走 JASS/native 面：
               // 产品=直调接单面）。
    let out = chain
        .unit_commands_mut()
        .consume_immediate_command(ORDER_STOP, &[unit]);
    assert_eq!(
        out,
        vec![(
            unit,
            war3::world_runtime::unit_orders::OrderIntake::Accepted
        )]
    );
    for i in 217..227 {
        chain.frame(&mut host, ts0 + i * dt_ms).ok();
    }
    assert_eq!(
        chain.unit_position(unit),
        Some(before),
        "stop 后冻结（复位站）"
    );
    assert_eq!(
        chain
            .unit_commands_journal()
            .iter()
            .any(|r| matches!(r, MotionChainRow::ResetStation { .. })),
        true
    );
}

// ===== V-M2/V-M3：域面（w3e 可走性+环回退修正+不可达） =====

#[test]
fn domain_face_corrects_target_via_ring_fallback() {
    let mut chain = mk_chain("dom");
    let mut host = FullHost;
    open_gate(&mut chain, &mut host);

    chain.set_motion_cells(motion_cells());
    let x0 = -12544.0f32;
    let y0 = -6400.0f32;
    // 6×6 格面：全可走+格 (3,3) 阻挡。格中心口径（事实D）：col c 中心=
    // x0+128c−64。阈链取 mode 1（d=0→2×2 块探针——探 (3,3) 含阻挡格）。
    let mut cells = vec![0x00ff_ffffu32; 36];
    cells[3 * 6 + 3] = 0xff00_0000;
    let grid = Arc::new(war3::world_runtime::pathing::WalkabilityGrid::new(
        6, 6, cells,
    ));
    let face = MotionDomainFace {
        grid,
        origin: [x0, y0],
        engine_dims: (5, 5),
        query_mask: pathable_type_mask(0),
        target_bounds_max: [1.0e9, 1.0e9],
        body_mode: 1,
        speed_form: 1.5,
        thresholds: [1.0, 2.0, 3.0],
        budget: 8,
        output_form: 1,
        wall_offset_pair: [0.0, 0.0],
        formation_flag: 0,
        leader_rect_default: 0,
        leader_owner: 0,
    };
    chain.set_motion_domain_face(Some(face.clone()));
    let unit = 7101u32;
    // 起点=格 (0,0) 中心；目标=阻挡格 (3,3) 中心→环回退改写到邻块。
    let start = [x0 - 64.0, y0 - 64.0];
    chain.unit_commands_mut().attach_unit(
        unit,
        UnitOrderMasks::open(1, 1),
        0,
        100.0,
        start[0],
        start[1],
    );
    let blocked_center = [x0 + 3.0 * 128.0 - 64.0, y0 + 3.0 * 128.0 - 64.0];
    let out = chain.unit_commands_mut().consume_point_command(
        ORDER_MOVE,
        blocked_center[0],
        blocked_center[1],
        &[unit],
    );
    assert_eq!(
        out,
        vec![(
            unit,
            war3::world_runtime::unit_orders::OrderIntake::Accepted
        )]
    );
    let journal = chain.unit_commands_ref().journal().to_vec();
    assert!(
        journal
            .iter()
            .any(|r| matches!(r, MotionChainRow::TargetCorrected { gave_up: false, .. })),
        "环回退改写行：{journal:?}"
    );
    // 记录点=原始目标（记录域=推入原语写面）；运动朝修正点出发。
    assert_eq!(
        chain.unit_commands_ref().order_of(unit).unwrap().point,
        Some(blocked_center)
    );
    let v = chain.unit_commands_ref().velocity(unit).unwrap();
    assert!(v[0] != 0.0 || v[1] != 0.0, "装载朝修正点 v={v:?}");

    // 不可达：全域阻挡小格面+低预算→放弃站→装载中止不位移。
    let all_blocked = Arc::new(war3::world_runtime::pathing::WalkabilityGrid::new(
        2,
        2,
        vec![0xff00_0000; 4],
    ));
    let face2 = MotionDomainFace {
        grid: all_blocked,
        origin: [x0, y0],
        engine_dims: (1, 1),
        query_mask: pathable_type_mask(0),
        target_bounds_max: [1.0e9, 1.0e9],
        body_mode: 1,
        speed_form: 1.5,
        thresholds: [1.0, 2.0, 3.0],
        budget: 2,
        output_form: 1,
        wall_offset_pair: [0.0, 0.0],
        formation_flag: 0,
        leader_rect_default: 0,
        leader_owner: 0,
    };
    chain.set_motion_domain_face(Some(face2));
    let unit2 = 7102u32;
    chain.unit_commands_mut().attach_unit(
        unit2,
        UnitOrderMasks::open(1, 1),
        0,
        100.0,
        x0 - 64.0,
        y0 - 64.0,
    );
    chain
        .unit_commands_mut()
        .consume_point_command(ORDER_MOVE, x0 + 192.0, y0 + 192.0, &[unit2]);
    let journal = chain.unit_commands_ref().journal();
    assert!(
        journal
            .iter()
            .any(|r| matches!(r, MotionChainRow::CantPath { .. })),
        "放弃站行"
    );
    assert_eq!(
        chain.unit_commands_ref().velocity(unit2),
        Some([0.0, 0.0]),
        "装载中止"
    );
}

// ===== 编队布点：双员同目标散开（E-0261 ③ 模型面） =====

#[test]
fn formation_band_rewrites_member_targets() {
    let mut chain = mk_chain("fmt");
    let mut host = FullHost;
    open_gate(&mut chain, &mut host);
    chain.set_motion_cells(motion_cells());
    let x0 = -12544.0f32;
    let y0 = -6400.0f32;
    // 8×8 格面：仅格 (0,0) 阻挡（双员同起点=该格）——布点链 q1（员现位）
    // 失败→q2（组长现位）失败→q3/q4 缺席→全零+无席位=manager provider 位
    // （E-0261 逐值序）：目标改写=组长现位（≠原目标）。
    let mut cells = vec![0x00ff_ffffu32; 64];
    cells[0] = 0xff00_0000;
    let grid = Arc::new(war3::world_runtime::pathing::WalkabilityGrid::new(
        8, 8, cells,
    ));
    let face = MotionDomainFace {
        grid,
        origin: [x0, y0],
        engine_dims: (7, 7),
        query_mask: pathable_type_mask(0),
        target_bounds_max: [1.0e9, 1.0e9],
        body_mode: 1,
        speed_form: 1.5,
        thresholds: [1.0, 2.0, 3.0],
        budget: 8,
        output_form: 1,
        wall_offset_pair: [0.0, 0.0],
        formation_flag: 1,
        leader_rect_default: 0,
        leader_owner: 0,
    };
    chain.set_motion_domain_face(Some(face));
    for u in [7201u32, 7202u32] {
        chain.unit_commands_mut().attach_unit(
            u,
            UnitOrderMasks::open(1, 1),
            0,
            100.0,
            x0 - 64.0,
            y0 - 64.0,
        );
    }
    // 目标=格 (6,6) 中心（可走——环回退直查过；改写发生在布点链）。
    let target = [x0 + 6.0 * 128.0 - 64.0, y0 + 6.0 * 128.0 - 64.0];
    let out = chain.unit_commands_mut().consume_point_command(
        ORDER_MOVE,
        target[0],
        target[1],
        &[7201, 7202],
    );
    assert_eq!(out.len(), 2, "双员各一条接单行");
    let journal = chain.unit_commands_ref().journal().to_vec();
    let corrected = journal
        .iter()
        .filter(|r| matches!(r, MotionChainRow::TargetCorrected { .. }))
        .count();
    assert!(corrected >= 1, "布点改写行（manager 位）：{journal:?}");
    for u in [7201u32, 7202u32] {
        assert!(
            chain.unit_commands_ref().velocity(u).is_some(),
            "员 {u} 已装载"
        );
    }
}
