//! 对局 HUD 世界数据接线验收（层 5，2026-11-16 P2 HUD 数据接线刀；
//! 消费 E-0209②⑤/E-0229 勘误三+增补十三/E-0235②/world_state/game_session
//! 契约——零新取证）。
//!
//! 三面验收（任务口径）：
//! 1. **实体选择**——真档 Booty Bay 前置快照（war3map.doo 2011 条）→
//!    [`WorldEntryChain::select_entity`] → [`HudRuntime::apply_world`]：
//!    被选实体面携带仓侧真值（对象 id/放置七浮点/生命值百分比），
//!    DrawList 零扰动（数据面无已证帧写方=不写帧属性纪律）；
//! 2. **状态变化**——增量差分逐字段（相位/暂停两层/时钟两读数/选择集），
//!    同数据重施加=空差分（幂等）；
//! 3. **退出结算**——真实离场链穿 Ending 的世界快照路由（`apply_world`
//!    单通道：会话域字段经 `apply_snapshot` 施加→层 4 结果屏动态发射+
//!    层 4b 结算变体——世界数据与帧态同一运行时=单一数据源）。
//!
//! 边界（不宣称）：选择面/资源数值/技能栏/提示的**帧写方未证**——本套件
//! 只验数据接线（[`war3::game_hud::ELEMENT_CONTRACTS`] Pending 清单承载）；
//! 血条=造物 life_percent 数据透出（E-0229 增补十三 事实C-2），消费帧未证
//! 不写。
//!
//! 语料门：war3.mpq（Booty Bay 真档链+HUD 安装域同根）缺失即 panic。

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::entity_store::DooFamilyBands;
use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::game_session::{self, CommandResult, LoadPolicy, SessionCommand, StartOutcome};
use war3::glue::ingame::screen::NO_SCREEN;
use war3::glue::ingame::Phase;
use war3::netsession::{self, DESCRIPTOR_DWORDS};
use war3::objdb::{EffectChain, UnitObjDb};
use war3::tick_runtime::WorldTickHost;
use war3::world_entities::{EntityId, EntitySource};
use war3::world_entry::WorldEntryChain;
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
    let tmp = std::env::temp_dir().join(format!("hud_world_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// 装载完成的会话（Booty Bay；w3i+j+w3e 缺省产品面政策）。
fn loaded_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

/// 入口链（2 槽、本机槽 1——world_entry/world_state 测试基线同形）。
fn mk_chain(tag: &str) -> WorldEntryChain {
    WorldEntryChain::new(loaded_session(tag), NonZeroUsize::new(2).unwrap(), 1)
}

fn open_db() -> UnitObjDb {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    UnitObjDb::load(&mut chain).expect("单位/物品族装载")
}

fn open_families() -> DooFamilyBands {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    DooFamilyBands::load(&mut chain).expect("族带装载")
}

/// 全门放行宿主（world_state 测试基线同形）。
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
    fn command_chain_step(&mut self) -> Option<i32> {
        Some(25)
    }
    fn command_pump(&mut self, _event: ClockEvent) {}
}

/// F3 开跑合法链：join→state3→playing（world_state 测试基线同形）。
fn open_gate(chain: &mut WorldEntryChain, host: &mut FullHost) {
    let desc = [0u32; DESCRIPTOR_DWORDS];
    assert!(chain.net_join(host, 0, 1, true, &desc, 1, 7).unwrap());
    assert!(chain.net_event_state3(host, 0, 1).unwrap());
    assert!(chain.net_event_playing(host, 0, 1).unwrap());
    assert!(chain.world().clock_gate_open());
}

/// 绑定 HUD 运行时（安装根=同语料根：HUD FDF 域与 Booty Bay 同源）。
fn bind_hud(chain: &WorldEntryChain) -> HudRuntime {
    match HudRuntime::bind(chain.session(), HudAssetContext::new(CORPUS)) {
        Ok(rt) => rt,
        Err(e) => panic!("HUD 绑定失败：{e}"),
    }
}

// ===== 面一：实体选择 → 真实 EntityStore 数据接线 =====

/// 真档选择链：Booty Bay doo 实体（带生命域造物）→ select_entity →
/// apply_world 落账——实体面逐字段对拍仓侧真值；选择面变化零扰动 DrawList
/// （无已证帧写方——数据只落 [`war3::game_hud::HudWorldData`]）。
#[test]
fn entity_selection_wires_real_store_data() {
    let mut chain = mk_chain("sel");
    let db = open_db();
    let families = open_families();
    chain.assemble_prelude(&db, &families);
    assert_eq!(
        chain.world_state().entities.placed,
        2011,
        "Booty Bay doo 基线"
    );

    let mut rt = bind_hud(&chain);
    // 首账：WaitWorld、选择集空。
    let d = rt.apply_world(&chain.world_state(), chain.prelude().map(|p| &p.entities));
    assert!(d.first_apply, "首账标记");
    assert!(d.selection_added.is_empty() && d.selection_removed.is_empty());
    let (base_list, base_stats) = rt.first_frame();
    assert_eq!(base_stats.emission.len(), 4, "ctor 四帧基线");

    // 选一个带生命域的造物（行区字节 ≠0xff——E-0229 增补十三 事实C-2）。
    // 提取仓侧真值为 owned（后续 chain 可变借用不跨借用）。
    let (target_id, target_obj, target_placement, target_family, target_record, target_life) = {
        let entities = &chain.prelude().unwrap().entities;
        let inst = entities
            .instances()
            .find(|inst| {
                matches!(
                    &inst.source,
                    EntitySource::Doo { fields, .. } if fields.row.life_percent != 0xff
                )
            })
            .expect("Booty Bay 应有带生命域造物（语料 {0x00 枯木,0x64 全生命} 钉值）");
        let EntitySource::Doo {
            definition,
            record_index,
            fields,
        } = &inst.source
        else {
            unreachable!("筛选面=doo 来源");
        };
        use war3::world_entities::DooDefinitionRef;
        let family = match definition {
            DooDefinitionRef::FamilyBand(f) => Some(*f),
            DooDefinitionRef::MapObject { .. } => None,
        };
        (
            inst.entity_id,
            inst.obj_id,
            fields.placement,
            family,
            *record_index,
            fields.row.life_percent,
        )
    };
    assert!(chain.select_entity(target_id), "存在性门应过");

    let d = rt.apply_world(&chain.world_state(), chain.prelude().map(|p| &p.entities));
    assert_eq!(
        d.selection_added,
        vec![target_id].into_boxed_slice(),
        "新入选择集"
    );
    assert!(!d.first_apply);

    // 实体面逐字段对拍仓侧真值（放置七浮点+生命值百分比——事实E-2/C-2）。
    let wd = rt.world_data().expect("世界数据已落账");
    assert!(wd.unresolved_selection.is_empty());
    assert_eq!(wd.selection.len(), 1);
    let face = &wd.selection[0];
    assert_eq!(face.entity, target_id);
    assert_eq!(face.obj_id, target_obj, "对象 id=doo 记录 type_id");
    let pf = face.placement.as_ref().expect("doo 来源放置面");
    assert_eq!(pf.record_index, target_record);
    assert_eq!(pf.x, target_placement.x);
    assert_eq!(pf.y, target_placement.y);
    assert_eq!(pf.z, target_placement.z);
    assert_eq!(pf.rotation, target_placement.rotation);
    assert_eq!(
        pf.scale,
        [
            target_placement.scale_x,
            target_placement.scale_y,
            target_placement.scale_z,
        ]
    );
    // 生命域：≠0xff 造物透出 [0,100] 原值；族带命中与定义门证据一致。
    assert_eq!(pf.life_percent, Some(target_life));
    assert_eq!(pf.family, target_family);
    // 血条数据入口（唯一已证生命域数据；消费帧未证不写——契约面承载）。
    let health: Vec<_> = wd.health_bar_faces().map(|(_, life)| life).collect();
    assert_eq!(health, vec![target_life]);

    // 选择面变化：空选背包遮盖退出（E-0333 空选产品规则）；详情帧只在
    // 已证当前帧存在时发射（E-0333 2026-12-17 选中态呈现窗；造物族按
    // Doodad/Destructable 分类，Doodad 当前无详情帧数据保持不发射）。
    let (sel_list, sel_stats) = rt.first_frame();
    let view = rt.selection_view().expect("选中态呈现快照");
    assert!(!view.cover, "已解析选择不显示背包遮盖");
    assert!(
        sel_list.textures.iter().all(|p| !p
            .to_ascii_lowercase()
            .ends_with("uitile-inventorycover.blp")),
        "已解析选择 DrawList 不含遮盖纹理"
    );
    assert_ne!(sel_list, base_list, "选择切换改变遮盖发射");
    assert!(sel_stats.missing_textures.is_empty(), "{sel_stats:?}");
    let expected_detail = view.detail_frame.is_some();
    assert_eq!(
        sel_stats.emission.len(),
        if expected_detail { 5 } else { 4 },
        "已解析选择发射集（详情帧按分类）"
    );
    // 幂等：同快照重施加=空差分。
    let d = rt.apply_world(&chain.world_state(), chain.prelude().map(|p| &p.entities));
    assert!(d.is_empty(), "同数据重施加应空差分：{d:?}");

    // 清空选择：removed+cleared。
    chain.clear_selection();
    let d = rt.apply_world(&chain.world_state(), chain.prelude().map(|p| &p.entities));
    assert!(d.selection_cleared);
    assert_eq!(d.selection_removed, vec![target_id].into_boxed_slice());
    let (clear_list, _) = rt.first_frame();
    assert!(
        clear_list.textures.iter().any(|p| p
            .to_ascii_lowercase()
            .ends_with("uitile-inventorycover.blp")),
        "清空后空选遮盖恢复"
    );
    assert_eq!(clear_list, base_list, "清空后 DrawList 回空选基线");

    // 防御面：实体仓缺席（None）时选择集入 unresolved（结构化不 panic）。
    // 快照来源=SelectionModel 时选择集恒空——人工构造选择含未知 id 的快照。
    let mut snap = chain.world_state();
    snap.selection = vec![EntityId::new(u32::MAX)];
    let d = rt.apply_world(&snap, None);
    assert_eq!(
        d.selection_added,
        vec![EntityId::new(u32::MAX)].into_boxed_slice()
    );
    let wd = rt.world_data().unwrap();
    assert_eq!(
        wd.unresolved_selection,
        vec![EntityId::new(u32::MAX)].into_boxed_slice()
    );
    assert!(wd.selection.is_empty());
}

// ===== 面二：状态变化 → 增量差分 =====

/// 真档状态链：开跑（GAME_STATE→PLAYING）→世界帧（game_ms 推进）→暂停
/// 命令对（会话镜像）+暂停旗标层（0x22bc）——逐字段差分；同数据重施加
/// 空差分（幂等）。
#[test]
fn state_changes_report_incremental_delta() {
    let mut chain = mk_chain("delta");
    let mut rt = bind_hud(&chain);
    let mut host = FullHost::default();

    // 基线账（WaitWorld、时钟零态）。
    let d = rt.apply_world(&chain.world_state(), None);
    assert!(d.first_apply);
    let base_clock = rt.world_data().unwrap().clock;
    assert_eq!(base_clock.game_state, chain.world().session_gate_state());

    // 开跑合法链：GAME_STATE→PLAYING（E-0231 事实D 域）。
    open_gate(&mut chain, &mut host);
    assert_eq!(
        chain.world().session_gate_state(),
        netsession::state::PLAYING
    );
    let d = rt.apply_world(&chain.world_state(), None);
    assert_eq!(
        d.game_state,
        Some((base_clock.game_state, netsession::state::PLAYING)),
        "GAME_STATE 转移"
    );

    // 世界帧：游戏毫秒推进（走时门开——[env+0x1c70] 5ms 子步累加）。
    chain.frame(&mut host, 25).expect("走时门开应可驱动");
    let d = rt.apply_world(&chain.world_state(), None);
    let ms = rt.world_data().unwrap().clock.game_ms;
    assert!(ms > 0, "帧驱动后 game_ms>0（实测 {ms}）");
    assert_eq!(d.game_ms, Some((0, ms)));

    // 暂停命令对（会话镜像层）+暂停旗标层（0x22bc）两层并列。
    match chain.session_mut().submit(SessionCommand::Pause) {
        CommandResult::Emitted(_) => {}
        other => panic!("暂停应发射：{other:?}"),
    }
    chain.flip_pause_flag();
    let d = rt.apply_world(&chain.world_state(), None);
    assert_eq!(d.paused, Some((false, true)), "会话暂停镜像翻转");
    assert_eq!(d.paused_flag_22bc, Some((0, 1)), "旗标层翻转");
    // 相位无转移（WaitWorld 驻留）。
    assert_eq!(d.phase, None);

    // 恢复。
    match chain.session_mut().submit(SessionCommand::Unpause) {
        CommandResult::Emitted(_) => {}
        other => panic!("恢复应发射：{other:?}"),
    }
    chain.flip_pause_flag();
    let d = rt.apply_world(&chain.world_state(), None);
    assert_eq!(d.paused, Some((true, false)));
    assert_eq!(d.paused_flag_22bc, Some((1, 0)));

    // 幂等：无变化重施加=空差分。
    let d = rt.apply_world(&chain.world_state(), None);
    assert!(d.is_empty(), "同状态重施加应空差分：{d:?}");
}

// ===== 面三：退出结算 → 世界数据单通道路由 =====

/// 真档离场链：ExitToMenu 原子三段穿 Ending——`apply_world` 路由（会话域
/// 字段经 apply_snapshot 单通道→层 4 结果屏动态发射+层 4b 结算变体）；
/// Ending 中间态=显式投影构造（离场链原子不可驻留，game_hud_e0209 同口径
/// 注记）；回落真实快照=隐藏恢复+DrawList 回基线。
#[test]
fn exit_settlement_routes_through_world_data() {
    let mut chain = mk_chain("exit");
    let mut rt = bind_hud(&chain);

    // 基线账（WaitWorld）。
    let d = rt.apply_world(&chain.world_state(), None);
    assert!(d.first_apply);
    assert!(!rt.result_dialog_visible());
    let (base_list, base_stats) = rt.first_frame();
    // ctor 四帧基线（2026-12-12 WORLD-BLANK 定因窗：CinematicPanel ctor 期
    // vt+0xd0 隐藏⇒零 quad）。
    assert_eq!(
        base_stats.quads, 13,
        "ctor 四帧基线 12（E-0223 2026-12-01 CornerSize 勘误：CinematicPanel 18；ctor 隐藏后首帧零 quad）＋空选背包遮盖 1（E-0333 空选产品规则）"
    );

    // 真实离场链：原子三段（E-0177 GOM→SetScreen(0xc)→E-0126 收尾）。
    match chain.session_mut().submit(SessionCommand::ExitToMenu) {
        CommandResult::Exited(phases) => assert_eq!(
            phases,
            vec![Phase::Ending, Phase::ScoreScreen, Phase::BackToGlue]
        ),
        other => panic!("离场链应 Exited：{other:?}"),
    }
    let d = rt.apply_world(&chain.world_state(), None);
    assert_eq!(d.phase, Some((Phase::WaitWorld, Phase::BackToGlue)));
    assert_eq!(d.exited, Some(true), "退出置位一次性");
    assert!(!rt.result_dialog_visible(), "已回 Glue=隐藏位在身");

    // Ending 中间态（显式投影构造——三步原子不可驻留；帧态与既有
    // ending_result_dialog_dynamic_emission 同契约）。
    let mut ending = chain.world_state();
    ending.hud.phase = Phase::Ending;
    ending.hud.screen_enum = NO_SCREEN;
    let d = rt.apply_world(&ending, None);
    assert_eq!(d.phase, Some((Phase::BackToGlue, Phase::Ending)));
    assert!(d.exited.is_none(), "退出已置位不重报");
    assert!(rt.result_dialog_visible(), "Ending ⇒ 显示位在身（层 4）");
    let (end_list, end_stats) = rt.first_frame();
    assert_eq!(end_stats.emission.len(), 5, "ctor 四帧+动态成员");
    assert_eq!(
        end_stats.quads, 21,
        "层 4 解锁钉值（基线 0+背板 1+8 边框片）"
    );

    // 结算变体（层 4b；结果码=显式外部输入——E-0177 未决③ 产生方未证）。
    // 码 0=ContinueOnly：高度 0.512×800=409.6，CornerSize=38.4 下与默认高同为全 9 片
    // （18+9=27），几何 dst 随高度变更。
    rt.apply_result_variant(0).expect("码 0 在定义域");
    let (var_list, var_stats) = rt.first_frame();
    assert!(var_stats.result_variant.is_some());
    assert_eq!(
        var_stats.quads, 21,
        "ContinueOnly 全 9 片（基线 12+9；CAM-CONSOLE 勘正）"
    );
    assert_ne!(var_list, end_list, "变体高度 0.512≠0.192 ⇒ dst 变");

    // 回落真实快照（离场后相位 BackToGlue 非局内）：隐藏恢复+详情/遮盖均不
    // 发射，DrawList 回 ctor 四帧基线（12 quad，比 WaitWorld 空选基线少遮盖）；
    // stats 的 result_variant 留存=层 4b 无复位证据口径。
    let d = rt.apply_world(&chain.world_state(), None);
    assert_eq!(d.phase, Some((Phase::Ending, Phase::BackToGlue)));
    assert!(!rt.result_dialog_visible());
    let (back_list, back_stats) = rt.first_frame();
    let mut expected = base_list.clone();
    let cover_pos = expected
        .textures
        .iter()
        .position(|p| p.to_ascii_lowercase().ends_with("uitile-inventorycover.blp"))
        .expect("空选基线含遮盖纹理");
    expected.quads.retain(|q| q.texture as usize != cover_pos);
    expected.textures.remove(cover_pos);
    expected.texture_flags.remove(cover_pos);
    expected.texture_modes.remove(cover_pos);
    for q in &mut expected.quads {
        if q.texture as usize > cover_pos {
            q.texture -= 1;
        }
    }
    assert_eq!(back_list, expected, "回落=DrawList 回 non-ingame 基线");
    assert_eq!(back_stats.quads, base_stats.quads - 1);
    assert_eq!(back_stats.emission, base_stats.emission);
}
