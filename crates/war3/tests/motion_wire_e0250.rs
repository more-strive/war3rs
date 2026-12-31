//! 运动链装配期挂接 e2e（对局线整合窗，2026-11-26；纯消费零新 job；
//! 2026-11-30 增补五 C11／C13／C16 消费——B4 写码窗）。
//!
//! 消费 E-0250 消费注记四「登记给整合窗」：世界单位集（脚本序活性集）成员在
//! 落世界的同一站进入运动链，对局入口不靠手工挂接。
//!
//! 验收向量（任务记录 `.zcode/plans/battle-motion-wire-20261126.md` §6；
//! `.zcode/plans/battle-motion-mapdomain-20261130.md` §5 V-MD-11）：
//! - **V-W1／V-W2**：真图 Booty Bay，沿 `melee_parity_e2e_b8::b8_open` 的装配
//!   方式开到开跑站，库侧输入经 game_client 同一站 `assemble_prelude` 供给——
//!   世界里单位数＝运动链里单位数、可移动单位数两两相等；全程不调挂接面
//!   （不调 attach_unit、不调任何 `set_*`）；投递移动订单后逐帧位移与到达。
//!   **地图域矩形由入口对账站供给**（增补五 C11：会话地形→地形点表首／末
//!   记录角坐标 `(−12544,−6400)…(12032,5888)`，审计次行四个值）；钳制
//!   `FUN_6f02f150`＝每轴 `clamp(v, 下界, 上界−32)`——负坐标目标不再被钳到 0，
//!   到达点＝目标。（R36 的「到达 `(0, sy−32)`」是下界占位＋旧钳制读法的结局。）
//! - **V-W3**：对局中由脚本创建／移除的单位跟随世界单位集（自定义脚本叠加
//!   真图会话：具名运行站、帧内 timer 回调两站）。
//! - **V-W4**：两个 bin 与本文件源码不含手工挂接调用形（回归锁）。
//! - **V-W5**：域外的 CreateUnit 实参在挂接时过地图域钳制（增补五事实 AB／C13）。
//! - 另：对象库供给晚于挂接时的速度回填。
//!
//! 适用范围（增补五事实 AD）：链里的步进核＝弹道／驱动体的运动步进，在单位
//! 输入上自洽——不是引擎单位行走的还原口径。
//!
//! 对照=`melee_parity_e2e_b8::b8_motion_position_chain_real_map`（R35：测试
//! 代码手工挂入同一单位走同一条链）。

#![allow(dead_code)]

use std::cell::RefCell;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::jass::EXIT_COMPLETED;
use war3::mapload::MapArchive;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::netcmd::SendGateReadings;
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::objdb::{FieldValue, UnitObjDb};
use war3::script_runtime::boot::{self, FileStore, RunOutcome};
use war3::script_runtime::compiler::{compile_unit, CompileOptions, SourceFile};
use war3::script_runtime::stream_vm::{VmError, VmExit};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::tick_runtime::WorldTickHost;
use war3::world_entities::EntityId;
use war3::world_entry::WorldEntryChain;
use war3::world_order::UnitOrder;
use war3::world_runtime::motion_chain::MotionChainRow;
use war3::world_runtime::motion_dispatch::KEY_FOLLOW_UP_EJP;
use war3::world_runtime::motion_wire::{MotionWireAudit, FIELD_UMVS};
use war3::world_runtime::unit_orders::{OrderIntake, ORDER_MOVE, ORDER_REJECT_UNRECOGNIZED};
use war3::worldstart::WorldStartHost;

#[path = "motion_wire/region_events.rs"]
mod region_events;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const FRAME_MS: i32 = 25;

/// 从 MPQ 档内提取地图到临时盘（序号唯一路径防并行互踩）。
fn extract_map(archive: &str, inner: &str, tag: &str) -> Option<PathBuf> {
    let p = Path::new(CORPUS).join(archive);
    if !p.exists() {
        eprintln!("SKIP_ENV 语料缺席：{archive}");
        return None;
    }
    let mut arch = Archive::open(&p).ok()?;
    let crypt = CryptTable::new();
    let bytes = arch.read_file(&crypt, inner.as_bytes()).ok()?;
    let tmp = std::env::temp_dir().join(format!("motion_wire_{tag}_{}.w3m", std::process::id()));
    std::fs::write(&tmp, &bytes).expect("临时盘写入");
    Some(tmp)
}

/// 语料供给＝生效覆盖序（E-0044/E-0130：地图档链首＋安装根键降序——
/// `melee_parity_e2e_b8::EffectiveStore` 同构）；`script` 给定时替换
/// `war3map.j` 文本（自定义脚本叠加），common.j／blizzard.j 仍取生效份。
struct EffectiveStore {
    map: RefCell<MapArchive>,
    game: Vec<(&'static str, RefCell<Archive>)>,
    crypt: CryptTable,
    script: Option<Vec<u8>>,
}

impl EffectiveStore {
    fn open(map_path: &Path, script: Option<&str>) -> Self {
        let root = Path::new(CORPUS);
        let mut game = Vec::new();
        for (name, _k, _f) in war3::loader::installroot::ARCHIVE_OPEN_TABLE.iter() {
            let name: &str = name;
            let arch = Archive::open(&root.join(name)).expect("安装根档开档");
            game.push((name, RefCell::new(arch)));
        }
        game.reverse();
        EffectiveStore {
            map: RefCell::new(MapArchive::open(map_path).expect("HM3W 开档失败")),
            game,
            crypt: CryptTable::new(),
            script: script.map(|s| s.as_bytes().to_vec()),
        }
    }
}

impl FileStore for EffectiveStore {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        if let (Some(text), "war3map.j") = (&self.script, name) {
            return Some(text.clone());
        }
        if let Ok(bytes) = self.map.borrow_mut().read(name.as_bytes()) {
            return Some(bytes);
        }
        let nb = name.as_bytes();
        for (_, a) in &self.game {
            if let Ok(bytes) = a.borrow_mut().read_file(&self.crypt, nb) {
                return Some(bytes);
            }
        }
        None
    }
}

/// 运动驱动宿主：到期批处理三门全开（`[CGameUI+0x258]==0 ∧
/// `[DAT_6fbb82bc+0x3c]==0`——`melee_parity_e2e_b8::MotionHost` 同口径）。
struct WireHost {
    paused_04c: bool,
    now_sec: f32,
}

impl WorldStartHost for WireHost {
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

impl WorldTickHost for WireHost {
    fn timer_gate_38(&mut self) -> bool {
        true
    }
    fn timer_pause_bit_04c(&mut self) -> bool {
        self.paused_04c
    }
    fn timer_refresh_048(&mut self) -> f32 {
        self.now_sec
    }
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
    fn cgameui_present(&mut self) -> bool {
        true
    }
    fn cgameui_258_zero(&mut self) -> bool {
        true
    }
    fn timer_batch_gate_3c(&mut self) -> bool {
        true
    }
    fn command_chain_step(&mut self) -> Option<i32> {
        Some(50)
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {}
    fn hud_refresh(&mut self, _cause: war3::tick_runtime::HudRefreshCause) {}
}

/// 真图 Booty Bay 开到开跑站——`melee_parity_e2e_b8::b8_open` 同式（三文件编译
/// ＋车道＋〈init〉／config＋会话域输入＋begin_world＋main＋F3 三站），
/// `supply`＝库侧输入供给站（game_client 在 begin_world 之前调
/// `assemble_prelude`，同一位置）。main 非完成＝不开跑站，`Err`＝停点描述。
fn open_booty(
    host: &mut WireHost,
    map_tmp: &Path,
    tag: &str,
    supply: impl FnOnce(&mut WorldEntryChain),
) -> Result<WorldEntryChain, String> {
    let store = EffectiveStore::open(map_tmp, None);
    let unit = boot::load_script_unit(&store, "war3map.j")
        .unwrap_or_else(|e| panic!("{tag} 三文件单元装载失败: {e:?}"));
    let text = |b: &[u8]| std::str::from_utf8(b).expect("语料 UTF-8").to_string();
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[
            SourceFile {
                name: "common.j",
                text: &text(&unit.common_j),
            },
            SourceFile {
                name: "blizzard.j",
                text: &text(&unit.blizzard_j),
            },
            SourceFile {
                name: "war3map.j",
                text: &text(&unit.third),
            },
        ],
        &opts,
    )
    .unwrap_or_else(|e| panic!("{tag} 全量编译失败: {e:?}"));
    let session = match game_session::LoadSession::new(map_tmp, LoadPolicy::default()).run() {
        StartOutcome::Started(s) => s,
        other => panic!("{tag} 会话应成功，得 {other:?}"),
    };
    let mut chain = WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
    chain
        .install_script_lane(out.words, out.symbol_names)
        .expect("车道装载");
    match chain.script_run_named("<init>", false) {
        Some(RunOutcome::Ran {
            result: Ok(exit), ..
        }) => assert_eq!(exit.code, EXIT_COMPLETED, "{tag} 〈init〉至完成"),
        other => panic!("{tag} 〈init〉应完成：{other:?}"),
    }
    match chain.script_boot_config() {
        Some(RunOutcome::Ran {
            result: Ok(exit), ..
        }) => assert_eq!(exit.code, EXIT_COMPLETED, "{tag} config 码 1"),
        other => panic!("{tag} config 应完成：{other:?}"),
    }
    // main 之前：世界里没有单位，运动链里也没有（挂接面零手工挂入）。
    let before = chain.motion_wire_audit();
    assert_eq!(
        (before.world_units, before.chain_units),
        (0, 0),
        "{tag} main 前"
    );
    assert_eq!(before.totals.attached, 0, "{tag} main 前未挂入任何单位");

    supply(&mut chain);
    {
        let exec = chain.script_exec_mut().expect("车道在场");
        let map_host = exec.core.map_host_mut();
        map_host.slot_states.insert(0, 1);
        map_host.slot_states.insert(1, 1);
        map_host.races.insert(0, 1);
        map_host.races.insert(1, 2);
        map_host.version = Some(1);
    }
    chain.register_tick_handlers();
    chain
        .begin_world(host, true, 0, 0)
        .unwrap_or_else(|e| panic!("{tag} world start 失败: {e:?}"));
    let main_outcome: Result<VmExit, VmError> = match chain.script_run_named("main", false) {
        Some(RunOutcome::Ran { result, .. }) => result,
        other => panic!("{tag} main 异常：{other:?}"),
    };
    match &main_outcome {
        Ok(exit) if exit.code == EXIT_COMPLETED => {}
        Ok(exit) => return Err(format!("main 码 {}", exit.code)),
        Err(e) => return Err(format!("{e:?}")),
    }
    let desc = [0u32; DESCRIPTOR_DWORDS];
    let gate_opened = chain.net_join(host, 0, 1, true, &desc, 1, 7).is_ok()
        && chain.net_event_state3(host, 0, 1).is_ok()
        && chain.net_event_playing(host, 0, 1).is_ok();
    assert!(gate_opened, "{tag} 开跑站链应全过");
    Ok(chain)
}

fn open_db() -> UnitObjDb {
    let mut chain = war3::objdb::EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    UnitObjDb::load(&mut chain).expect("单位族装载")
}

fn open_families() -> war3::entity_store::DooFamilyBands {
    let mut chain = war3::objdb::EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    war3::entity_store::DooFamilyBands::load(&mut chain).expect("族带装载")
}

/// 对象库 `umvs` 标准值的独立读（`melee_parity_e2e_b8::unit_move_speed` 同式；
/// 不经运动链——对拍挂接面给链的速度）。脚本侧 `unit_id`＝大端四字，对象库行
/// 键取其大端字节；字段键＝JASS 四字面量位型。
fn unit_move_speed(db: &UnitObjDb, type_id: i32) -> Option<i32> {
    let id = type_id.to_be_bytes();
    match db.standard_field(&id, FIELD_UMVS) {
        Ok(FieldValue::Int(v)) => Some(v),
        _ => None,
    }
}

type Picked = (EntityId, i32, f32, f32, i32);

/// 玩家 `owner` 的首个可移动活性单位（句柄升序＝`units` 迭代序；umvs>0——
/// 建筑为 0）。读的是车道单位记录与对象库，不经运动链。
fn pick_player_unit(chain: &mut WorldEntryChain, db: &UnitObjDb, owner: i32) -> Option<Picked> {
    let exec = chain.script_exec_mut().expect("车道在场");
    let core = &exec.core;
    let mut pick = None;
    for (&handle, rec) in core.units() {
        if rec.removed || rec.owner != owner {
            continue;
        }
        let Some(speed) = unit_move_speed(db, rec.unit_id).filter(|v| *v > 0) else {
            continue;
        };
        let Some(entity) = core.world_entity_of(handle) else {
            continue;
        };
        pick = Some((entity, handle, rec.x, rec.y, speed));
        break;
    }
    pick
}

/// 0x11 正式提交→出站缓冲→环回入链（E-0250 事实G wire 22B）。
fn submit_move(chain: &mut WorldEntryChain, target: [f32; 2]) {
    let receipt = chain
        .submit_unit_order(
            UnitOrder::point_order(ORDER_MOVE, target[0], target[1]),
            &SendGateReadings::OPEN,
        )
        .expect("出站门放行");
    assert_eq!(receipt.code, 0x000a_0011);
    assert_eq!(receipt.payload.len(), 22, "E-0250 事实G wire=22B");
    let record = chain.flush_outbox(0x1f, 0x42, 0, true).expect("非空缓冲");
    assert_eq!(record.frame, 0x1f);
}

/// 走帧；每帧位置对拍「起点＋方向·速度·Δt」（Δt＝运动域世界帧时钟相对起步
/// 时刻的增量；容差 2.0——`b8_motion_position_chain_real_map` 同口径），直到
/// 到达并脱离。`first_frame`＝起始帧号（帧时间戳＝帧号×25ms；前面已走过的
/// 帧不计入时间戳与时钟）。返回（步数，末帧号，最大偏差）。
fn drive_to_arrival(
    chain: &mut WorldEntryChain,
    host: &mut WireHost,
    first_frame: i32,
    unit: u32,
    start: [f32; 2],
    speed: f32,
    arrival: [f32; 2],
    budget: usize,
) -> (usize, i32, f32) {
    let delta = [arrival[0] - start[0], arrival[1] - start[1]];
    let dist = (delta[0] * delta[0] + delta[1] * delta[1]).sqrt();
    let dir = [delta[0] / dist, delta[1] / dist];
    // 运动域世界帧时钟相对起步时刻的增量（前面已走过的帧不计）。
    let t0 = chain.unit_commands_ref().world_t();
    let mut max_err = 0.0f32;
    let mut last_t = 0.0f32;
    let mut last_pos = start;
    let mut frames = 0usize;
    let mut arrived = false;
    for i in 1..=budget {
        let frame = first_frame + i as i32 - 1;
        host.now_sec = frame as f32 * FRAME_MS as f32 / 1000.0;
        chain.frame(host, frame * FRAME_MS).expect("帧应过");
        frames = i;
        let t = chain.unit_commands_ref().world_t() - t0;
        let p = chain.unit_position(unit).expect("位置单一源");
        assert!(t >= last_t, "运动域世界帧时钟单调：t={t} last={last_t}");
        last_t = t;
        last_pos = p;
        let landed = (p[0] - arrival[0]).abs() < 1e-2 && (p[1] - arrival[1]).abs() < 1e-2;
        let detached = chain
            .unit_commands_journal()
            .iter()
            .any(|r| matches!(r, MotionChainRow::ArrivalDetached { unit: u, .. } if *u == unit));
        if landed && chain.unit_commands_ref().velocity(unit) == Some([0.0, 0.0]) && detached {
            arrived = true;
            break;
        }
        let expect = [start[0] + dir[0] * speed * t, start[1] + dir[1] * speed * t];
        let err = ((p[0] - expect[0]).powi(2) + (p[1] - expect[1]).powi(2)).sqrt();
        max_err = max_err.max(err);
        assert!(
            err < 2.0,
            "i={i} t={t} p={p:?} expect={expect:?}（起点+方向·速度·Δt）"
        );
    }
    assert!(
        arrived,
        "{budget} 帧内未到达：frames={frames} last_t={last_t} last_pos={last_pos:?} \
         arrival={arrival:?} audit={:?}",
        chain.motion_wire_audit()
    );
    (frames, first_frame + frames as i32 - 1, max_err)
}

fn has_row(journal: &[MotionChainRow], f: impl Fn(&MotionChainRow) -> bool) -> bool {
    journal.iter().any(f)
}

/// 活性单位按（owner，类型四字）计数（日志用——世界单位集的构成）。
fn unit_histogram(chain: &mut WorldEntryChain) -> Vec<((i32, String), usize)> {
    let exec = chain.script_exec_mut().expect("车道在场");
    let mut hist: std::collections::BTreeMap<(i32, String), usize> = Default::default();
    for rec in exec.core.units().values() {
        if rec.removed {
            continue;
        }
        *hist
            .entry((
                rec.owner,
                String::from_utf8_lossy(&rec.unit_id.to_be_bytes()).into_owned(),
            ))
            .or_default() += 1;
    }
    hist.into_iter().collect()
}

fn assert_counts_agree(tag: &str, a: &MotionWireAudit) {
    eprintln!(
        "{tag} audit:\n{}",
        war3::world_runtime::motion_wire::audit_lines(a)
    );
    assert_eq!(
        a.world_units, a.chain_units,
        "{tag} 世界里单位数＝运动链里单位数"
    );
    assert_eq!(
        a.world_movable, a.chain_movable,
        "{tag} 世界里可移动单位数＝运动链里可移动单位数"
    );
    assert_eq!(a.foreign_in_chain, 0, "{tag} 链内无手工挂入行");
}

// ===== V-W1／V-W2：真图零手工挂接——入链、地图域供给、逐帧位移、到达 =====

/// 真图 Booty Bay：开跑站后世界里每个单位都在运动链里（没人调挂接面）；
/// 地图域矩形已由入口对账站供给；投递移动订单后单位逐帧位移并到达目标。
///
/// **地图域**（增补五 C11／C13）：`[Agile+0x6c..+0x78]`＝会话地形（宽高＋
/// w3e 头部原点）→地形点表首／末记录角坐标 `T(n)=128·(n−256)`＝
/// `(−12544,−6400)…(12032,5888)`；钳制 `FUN_6f02f150`＝每轴
/// `clamp(v, 下界, 上界−32)`。Booty Bay 玩家 0 的起始单位在负 x 区——起点
/// `(−8256,1568)` 不被钳制，目标 `(sx+512, sy)` 在域内，到达点＝目标。
#[test]
fn real_map_units_enter_chain_and_move_without_manual_attach() {
    let Some(map) = extract_map("war3.mpq", "(2)BootyBay.w3m", "booty") else {
        return;
    };
    let mut host = WireHost {
        paused_04c: false,
        now_sec: 0.0,
    };
    let db = open_db();
    let families = open_families();
    let mut chain = open_booty(&mut host, &map, "booty_wire", |chain| {
        // 库侧输入供给站（game_client 同一站、同一时点：begin_world 之前）。
        chain.assemble_prelude(&db, &families);
    })
    .expect("Booty Bay main 码 1、开跑站全过");
    let _ = std::fs::remove_file(&map);

    // V-W1：覆盖读数——世界单位集与运动链逐数相等；速度源已就位、零未解。
    // 世界单位数钉值沿用 `melee_world_units_e0253.rs`：main 完整跑完后 71＝
    // CreateAllUnits 59（war3map.j 预置中立单位）＋StartingUnits 12（玩家 0/1
    // 各一主城＋五工人）；并以车道活性集计数作独立读数对拍。
    let audit = chain.motion_wire_audit();
    assert_counts_agree("booty_wire 开跑站", &audit);
    eprintln!(
        "booty_wire units by owner/type: {:?}",
        unit_histogram(&mut chain)
    );
    assert_eq!(
        audit.world_units, 71,
        "Booty Bay main 后世界单位集（E-0253 钉值：CreateAllUnits 59＋StartingUnits 12）"
    );
    assert_eq!(
        audit.totals.attached, audit.world_units,
        "每个单位恰挂入一次"
    );
    assert!(audit.world_movable > 0, "世界里可移动单位非空");
    assert!(audit.speed_source, "对象库速度表已供给");
    assert_eq!(audit.speed_unresolved, 0);
    assert!(!audit.domain_face, "域面缺席＝零修正");
    assert_eq!(
        audit.world_units,
        chain.script_exec_mut().unwrap().core.world_unit_count(),
        "世界单位集计数＝车道活性集计数（独立读数）"
    );

    // 审计两行（V-MD-11）：次行＝地图域矩形已供给，给出下界与上界四个值；
    // 「世界里可移动单位数」与「运动链里单位数」两数相等（上方
    // `assert_counts_agree`）。
    let lines = chain.motion_wire_audit_lines();
    let mut it = lines.lines();
    let first = it.next().unwrap();
    let second = it.next().unwrap();
    assert!(it.next().is_none(), "恰两行：{lines}");
    assert!(
        first.contains(&format!(
            "world_units={} world_movable={} chain_units={} chain_movable={}",
            audit.world_units, audit.world_movable, audit.chain_units, audit.chain_movable
        )),
        "{first}"
    );
    assert!(!audit.map_lo_placeholder, "{second}");
    assert_eq!(audit.map_lo, [-12544.0, -6400.0], "下界＝T(首记录角坐标)");
    assert_eq!(
        audit.map_hi,
        Some([12032.0, 5888.0]),
        "上界＝T(末记录角坐标)"
    );
    assert!(second.contains("map_lo=(-12544,-6400) 已供给"), "{second}");
    assert!(second.contains("map_hi=(12032,5888)"), "{second}");
    assert!(!second.contains("占位"), "{second}");
    let cells = *chain.unit_commands_ref().cells();
    assert_eq!(cells.map_margin, 32.0, "余量静态初值（钳制上界 −32）");
    assert_eq!(
        chain.unit_commands_ref().map_domain().map(|r| r.x_max),
        Some(12032.0)
    );

    // 单位取自车道记录与对象库（不经运动链）；挂接面给链的位置＝放置事实、
    // 速度＝umvs、行未移除。
    let (entity, _handle, sx, sy, speed) =
        pick_player_unit(&mut chain, &db, 0).expect("Booty Bay 玩家 0 的可移动起始单位");
    let unit = entity.get();
    let speed = speed as f32;
    eprintln!("booty_wire pick start=({sx}, {sy}) speed={speed}");
    assert_eq!(
        chain.unit_position(unit),
        Some([sx, sy]),
        "未调挂接面：位置单一源已可答＝放置事实"
    );
    let row = chain
        .unit_commands_ref()
        .unit_rows()
        .find(|(u, _, _)| *u == unit)
        .expect("单位已在运动链里");
    assert_eq!(row.1, speed, "链内速度＝对象库 umvs");
    assert!(!row.2, "未移除");
    assert!(chain.select_entity(entity), "脚本单位可单选");

    // V-W2：正式入口投递移动订单→逐帧位移→到达→冻结。地图域矩形已供给、
    // 目标在钳制域内：负坐标目标不再被钳到 0（增补五 C11／C13），到达点＝目标。
    let target = [sx + 512.0, sy];
    assert!(
        target[0] < 0.0 && target[1] > 0.0,
        "场景前提：目标 x 为负（旧占位下界会钳到 0）"
    );
    assert!(
        target[0] >= -12544.0 && target[0] <= 12000.0 && target[1] <= 5856.0,
        "场景前提：目标在钳制域 [下界, 上界−32] 内"
    );
    submit_move(&mut chain, target);
    let arrival = target;
    let (frames, end_frame, max_err) = drive_to_arrival(
        &mut chain,
        &mut host,
        1,
        unit,
        [sx, sy],
        speed,
        arrival,
        6000,
    );
    assert!(frames > 8, "位置链帧数={frames}");
    assert!(max_err < 2.0, "逐帧最大偏差={max_err}");

    // 到达后：位置冻结。
    let frozen_at = end_frame;
    for k in 1..=5i32 {
        host.now_sec = (frozen_at + k) as f32 * FRAME_MS as f32 / 1000.0;
        chain.frame(&mut host, (frozen_at + k) * FRAME_MS).ok();
    }
    let frozen = chain.unit_position(unit).expect("位置单一源");
    assert!(
        (frozen[0] - arrival[0]).abs() < 1e-2 && (frozen[1] - arrival[1]).abs() < 1e-2,
        "到达后冻结：frozen={frozen:?} arrival={arrival:?}"
    );

    let journal = chain.unit_commands_journal();
    assert!(has_row(journal, |r| matches!(
        r,
        MotionChainRow::Intake {
            unit: u,
            outcome: OrderIntake::Accepted,
            ..
        } if *u == unit
    )));
    assert!(has_row(journal, |r| matches!(
        r,
        MotionChainRow::LoaderApplied { unit: u, .. } if *u == unit
    )));
    assert!(has_row(journal, |r| matches!(
        r,
        MotionChainRow::DueTargetPrestep {
            unit: u,
            follow_up: Some(_),
            ..
        } if *u == unit
    )));
    assert!(has_row(journal, |r| matches!(
        r,
        MotionChainRow::ArrivalDetached { unit: u, .. } if *u == unit
    )));
    // 后续请求条目到期走 vt+0x48 第二支：摘 comp+0x20 槽、监听者缺席不通知
    // （增补五 C16）。
    assert!(has_row(journal, |r| matches!(
        r,
        MotionChainRow::DueSchedDetachNotify {
            unit: u,
            code: KEY_FOLLOW_UP_EJP,
            detached: Some(_),
            notify: None,
        } if *u == unit
    )));
    // 全程走完后覆盖读数不变（对账幂等：走动过的单位不被重挂回放置事实）。
    let after = chain.motion_wire_audit();
    assert_counts_agree("booty_wire 到达后", &after);
    assert_eq!(
        after.totals.attached, audit.totals.attached,
        "无重挂：累计挂入不变"
    );
    eprintln!(
        "booty_wire arrived: frames={frames} dist={:.1} speed={speed} max_err={max_err:.4} arrival={arrival:?}",
        ((arrival[0] - sx).powi(2) + (arrival[1] - sy).powi(2)).sqrt()
    );
}

// ===== V-W8：单位行走链并行挂接＋位置读穿（增补六 C18／C20／C21／C22） =====

/// 真图 Booty Bay（E-0250 增补六落码契约 C18..C22 消费；2026-12-01 对局线写码窗）：
///
/// - **挂接**（C18）：审计行「世界里可移动／运动链里可移动／行走链里可移动」
///   三数相等，行走链里单位数＝运动链里单位数；读穿两数（C20）。
/// - **读穿**（C20）：**未接单单位回退放置事实**（脚本读侧读数＝单位记录
///   `x/y` 逐位不变；C22 写回后两读数一致）；经行走链订单面给玩家 0 首个
///   可移动单位下 C19 直线单（目标 `(sx+512, sy)`、速度 190＝umvs、半径＝
///   CPoPosCl 复位缺省 0.8）后，该单位 `unit_position` 改由行走链 provider 现位
///   作答，脚本读侧（`TickExecCore::unit_position`）与实体快照
///   （`script_units_face`）逐位同值。挂接位 `W2P(放置位)` 的往返对非格点坐标
///   不逐位恒等（截断式软浮点，ulp 级）——未在管单位不冒读。
/// - **引擎单位行走到点＝入半径即停、不吸附**（C19：到点位距目标 <0.8×32 且
///   >0；弹道步进链旧承载的「到达点＝目标 exact」不同）；到点后一帧簇清空、
///   此后冻结。
/// - **零再施加**（C21）：0x11 未投，弹道步进链对该单位零接单零施加；行走链
///   全程不经弹道核。
#[test]
fn walk_chain_attaches_and_reads_through() {
    let Some(map) = extract_map("war3.mpq", "(2)BootyBay.w3m", "booty_walk") else {
        return;
    };
    let mut host = WireHost {
        paused_04c: false,
        now_sec: 0.0,
    };
    let db = open_db();
    let families = open_families();
    let mut chain = open_booty(&mut host, &map, "booty_walk", |chain| {
        chain.assemble_prelude(&db, &families);
    })
    .expect("Booty Bay main 码 1、开跑站全过");
    let _ = std::fs::remove_file(&map);

    // 三数相等＋读穿两数（开跑站：无单位接单 ⇒ 全读放置事实）。
    let audit = chain.motion_wire_audit();
    assert_counts_agree("booty_walk 开跑站", &audit);
    assert_eq!(
        audit.walk_units, audit.chain_units,
        "行走链里单位数＝运动链里单位数"
    );
    assert_eq!(
        audit.walk_movable, audit.chain_movable,
        "行走链里可移动＝运动链里可移动"
    );
    assert_eq!(
        (audit.read_through_units, audit.placement_fact_units),
        (0, audit.world_units)
    );
    assert_eq!(audit.totals.writebacks, 0, "Booty Bay 预置单位无域外放置");
    let lines = chain.motion_wire_audit_lines();
    let first = lines.lines().next().unwrap();
    assert!(
        first.contains(&format!(
            "chain_movable={} walk_units={} walk_movable={}",
            audit.chain_movable, audit.walk_units, audit.walk_movable
        )),
        "{first}"
    );
    assert!(
        first.contains(&format!(
            "read_through=0 placement_facts={}",
            audit.world_units
        )),
        "{first}"
    );

    let placements: Vec<(EntityId, i32, [f32; 2])> = {
        let core = &chain.script_exec_mut().expect("车道在场").core;
        core.units()
            .iter()
            .filter(|(_, r)| !r.removed)
            .filter_map(|(&h, r)| core.world_entity_of(h).map(|e| (e, h, [r.x, r.y])))
            .collect()
    };
    assert_eq!(placements.len(), audit.walk_units);
    {
        // 行走链挂接位＝W2P(放置位)：全体活性单位已挂、未接单；provider 现位
        // 与放置位相差在截断式软浮点往返的 ulp 级内（非格点坐标不逐位恒等）。
        let walk = chain.unit_walk_ref();
        for &(entity, _, xy) in &placements {
            assert!(walk.is_attached(entity.get()), "已挂入行走链");
            assert!(!walk.is_engaged(entity.get()), "未接单");
            let p = walk.position_world(entity.get()).expect("provider 现位");
            assert!(
                (p[0] - xy[0]).abs() <= 4e-3 && (p[1] - xy[1]).abs() <= 4e-3,
                "挂接位往返：{p:?} vs {xy:?}"
            );
        }
    }
    {
        // 脚本读侧（GetUnitX/Y/Loc、范围枚举读同一函数）：未在管单位回退放置
        // 事实，逐位不变。
        let core = &chain.script_exec_mut().expect("车道在场").core;
        for &(_, h, xy) in &placements {
            assert_eq!(core.unit_position(h), Some(xy), "未在管＝放置事实");
        }
    }

    let (entity, handle, sx, sy, speed) =
        pick_player_unit(&mut chain, &db, 0).expect("Booty Bay 玩家 0 的可移动起始单位");
    let unit = entity.get();
    assert_eq!(speed, 190, "C19 同单位（农民 umvs=190）");
    let target = [sx + 512.0, sy];
    assert_eq!(target, [-7744.0, 1568.0], "C19 合成目标");
    // 行走链订单面（FUN_6f03d3e0→尾站）：0x11 正式入口不投——弹道步进链零接单。
    assert!(
        chain.unit_walk_mut().issue_move(unit, target),
        "行走下单受理"
    );
    assert!(chain.unit_walk_ref().is_engaged(unit));
    assert!(chain.unit_walk_ref().cluster_present(unit));
    {
        // 读穿两数随接单翻转：1 个在管、其余仍读放置事实。
        let a = chain.motion_wire_audit();
        assert_eq!(
            (a.read_through_units, a.placement_fact_units),
            (1, audit.world_units - 1)
        );
        assert_eq!(a.walk_units, a.chain_units);
    }
    {
        let walk = chain.unit_walk_ref();
        let p = walk.provider_of(unit).expect("行走链 provider");
        assert_eq!(
            p.cap(),
            190.0 / 32.0,
            "cap＝umvs÷32（[Agile+0x80] 未供给＝不钳）"
        );
        assert_eq!(p.accel, p.cap(), "accel＝cap（设速度体同值）");
        assert_eq!(
            p.radius, 0.8,
            "半径＝CPoPosCl 复位缺省（订单路径半径推导未接）"
        );
    }

    let mut arrived_frame = None;
    let mut frames_run = 0i32;
    // 走帧：每帧读穿对拍 C19 直线前 9 行（e0250.md 契约 C19 所列世界 x，容差同
    // C19 直线 0.0503）。产品第 i 帧＝执行台「帧 i−1」（第一步只装速、位置读数
    // 仍在起点——锚定后 vel·syn=0）。
    const C19_X: [f32; 9] = [
        -8256.0,
        -8251.25000,
        -8246.50098,
        -8241.75098,
        -8237.00195,
        -8232.25195,
        -8227.50293,
        -8222.75293,
        -8218.00391,
    ];
    for i in 1..=140 {
        host.now_sec = i as f32 * FRAME_MS as f32 / 1000.0;
        chain.frame(&mut host, i * FRAME_MS).expect("帧应过");
        frames_run = i;
        let p = chain.unit_position(unit).expect("位置单一源（读穿）");
        if let Some(want) = C19_X.get(i as usize - 1) {
            assert!(
                (p[0] - want).abs() <= 0.0503 && (p[1] - sy).abs() <= 0.0503,
                "帧 {i}：p={p:?} C19 世界 x={want}"
            );
        }
        // 脚本读侧与实体快照＝同一读穿值（逐位）。
        let core = &chain.script_exec_mut().expect("车道在场").core;
        assert_eq!(
            core.unit_position(handle),
            Some(p),
            "GetUnitX/Y/Loc 读侧同值"
        );
        let snapshot = chain.world_state();
        let row = snapshot
            .script_units
            .units
            .iter()
            .find(|u| u.entity == entity)
            .expect("实体快照行");
        assert_eq!([row.x, row.y], p, "实体快照读面同值");
        if chain.unit_walk_ref().arrived_frame(unit).is_some() {
            arrived_frame = Some(i);
            break;
        }
    }
    let arrived_frame = arrived_frame.expect("140 帧内到点（C19：到点帧 103）");
    eprintln!("booty_walk arrived: frame={arrived_frame} frames_run={frames_run}");
    let stopped = chain.unit_position(unit).expect("位置单一源");
    let gap = ((target[0] - stopped[0]).powi(2) + (target[1] - stopped[1]).powi(2)).sqrt();
    assert!(
        gap > 0.0 && gap <= 0.8 * 32.0,
        "到点＝入半径即停、不吸附：gap={gap}"
    );
    assert_eq!(chain.unit_position(unit), Some(stopped));
    {
        let walk = chain.unit_walk_ref();
        assert!(walk.cluster_present(unit), "到点帧簇仍在");
        assert_eq!(
            walk.record_of(unit).unwrap().flags & 0x0001_0000,
            0x0001_0000,
            "记录旗到点位"
        );
        assert_eq!(
            walk.provider_of(unit).unwrap().vel(),
            [0.0, 0.0],
            "到点帧速度归零"
        );
    }
    // 下一帧簇清空；此后冻结。
    let k = frames_run + 1;
    host.now_sec = k as f32 * FRAME_MS as f32 / 1000.0;
    chain.frame(&mut host, k as i32 * FRAME_MS).expect("帧应过");
    assert!(
        !chain.unit_walk_ref().cluster_present(unit),
        "到点后一帧簇清空"
    );
    for j in 1..=5i32 {
        host.now_sec = (k + j) as f32 * FRAME_MS as f32 / 1000.0;
        chain.frame(&mut host, (k + j) * FRAME_MS).expect("帧应过");
    }
    assert_eq!(chain.unit_position(unit), Some(stopped), "到点后冻结");
    {
        let walk = chain.unit_walk_ref();
        assert_eq!(walk.totals().orders, 1);
        assert_eq!(walk.totals().arrivals, 1);
        assert_eq!(walk.totals().cluster_clears, 1);
    }
    // 零再施加（C21）：弹道步进链对该单位零接单、零速度；其余单位读穿位不动。
    assert_eq!(chain.unit_commands_ref().velocity(unit), Some([0.0, 0.0]));
    assert!(!chain
        .unit_commands_journal()
        .iter()
        .any(|r| matches!(r, MotionChainRow::Intake { unit: u, .. } if *u == unit)));
    {
        // 其余单位仍未在管：脚本读侧读数＝放置事实（逐位不动）。
        let core = &chain.script_exec_mut().expect("车道在场").core;
        for &(entity2, h, xy) in &placements {
            if entity2 != entity {
                assert_eq!(core.unit_position(h), Some(xy), "其余单位不动");
            }
        }
    }
    // 覆盖读数不变（对账幂等）。
    let after = chain.motion_wire_audit();
    assert_counts_agree("booty_walk 到达后", &after);
    assert_eq!(after.walk_units, after.chain_units);
}

// ===== V-W3：对局中创建／移除的单位跟随世界单位集 =====

/// 自定义脚本（叠加真图会话）：`wire_spawn`＝具名运行站——造一个同站即移除的
/// 单位、两个留存单位、起一个 0.5s 一次性 timer；`wire_tick`＝帧内回调——再造
/// 一个单位并移除正在走动的 `gw_doomed`。
const WIRE_SCRIPT: &str = r#"
globals
    unit gw_keep = null
    unit gw_doomed = null
    timer gw_timer = null
endglobals

function wire_tick takes nothing returns nothing
    call CreateUnit(Player(0), 'hfoo', -5000.0, 500.0, 0.0)
    call RemoveUnit(gw_doomed)
endfunction

function wire_spawn takes nothing returns nothing
    local unit ephemeral = null
    set ephemeral = CreateUnit(Player(1), 'hfoo', 100.0, 100.0, 0.0)
    call RemoveUnit(ephemeral)
    set gw_keep = CreateUnit(Player(0), 'hpea', -4096.0, 0.0, 0.0)
    set gw_doomed = CreateUnit(Player(1), 'hfoo', 200.0, 300.0, 0.0)
    set gw_timer = CreateTimer()
    call TimerStart(gw_timer, 0.5, false, function wire_tick)
endfunction
"#;

fn open_overlay(
    host: &mut WireHost,
    map_tmp: &Path,
    db: &UnitObjDb,
    script: &str,
) -> WorldEntryChain {
    let store = EffectiveStore::open(map_tmp, Some(script));
    let unit = boot::load_script_unit(&store, "war3map.j").expect("叠加脚本三文件单元装载");
    let text = |b: &[u8]| std::str::from_utf8(b).expect("语料 UTF-8").to_string();
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[
            SourceFile {
                name: "common.j",
                text: &text(&unit.common_j),
            },
            SourceFile {
                name: "blizzard.j",
                text: &text(&unit.blizzard_j),
            },
            SourceFile {
                name: "war3map.j",
                text: &text(&unit.third),
            },
        ],
        &opts,
    )
    .expect("叠加脚本全量编译");
    let session = match game_session::LoadSession::new(map_tmp, LoadPolicy::default()).run() {
        StartOutcome::Started(s) => s,
        other => panic!("会话应成功，得 {other:?}"),
    };
    let mut chain = WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
    chain
        .install_script_lane(out.words, out.symbol_names)
        .expect("车道装载");
    chain.assemble_prelude(db, &open_families());
    chain.register_tick_handlers();
    chain
        .begin_world(host, true, 0, 0)
        .expect("world start 失败");
    let desc = [0u32; DESCRIPTOR_DWORDS];
    assert!(
        chain.net_join(host, 0, 1, true, &desc, 1, 7).is_ok()
            && chain.net_event_state3(host, 0, 1).is_ok()
            && chain.net_event_playing(host, 0, 1).is_ok(),
        "开跑站链应全过"
    );
    chain
}

/// 单位在车道里的实体锚（按放置坐标找；`removed` 行一并搜——同站即移除的
/// 单位只存在于已移除行）。
fn entity_at(chain: &mut WorldEntryChain, x: f32, y: f32) -> Option<(EntityId, i32)> {
    let exec = chain.script_exec_mut().expect("车道在场");
    let core = &exec.core;
    core.units()
        .iter()
        .find(|(_, rec)| rec.x == x && rec.y == y)
        .and_then(|(&h, _)| core.world_entity_of(h).map(|e| (e, h)))
}

fn units_at(chain: &mut WorldEntryChain, x: f32, y: f32) -> usize {
    chain
        .script_exec_mut()
        .unwrap()
        .core
        .units()
        .values()
        .filter(|r| !r.removed && r.x == x && r.y == y)
        .count()
}

/// 具名运行站与帧内回调站造／删的单位：进世界单位集即入运动链，移除即走
/// E-0264 停单承载；同站创建即移除的单位从未入链。
#[test]
fn units_created_or_removed_during_game_follow_the_world_set() {
    let Some(map) = extract_map("war3.mpq", "(2)BootyBay.w3m", "booty_overlay") else {
        return;
    };
    let mut host = WireHost {
        paused_04c: false,
        now_sec: 0.0,
    };
    let db = open_db();
    let mut chain = open_overlay(&mut host, &map, &db, WIRE_SCRIPT);
    let _ = std::fs::remove_file(&map);

    // 站 0：开跑站后世界里零单位、链里零单位；地图域矩形已先于任何单位供给
    // （增补五 C11：对账站随同供给）。
    let a0 = chain.motion_wire_audit();
    assert_counts_agree("overlay 开跑站", &a0);
    assert_eq!((a0.world_units, a0.chain_units), (0, 0));
    assert_eq!(
        (a0.map_lo, a0.map_hi),
        ([-12544.0, -6400.0], Some([12032.0, 5888.0]))
    );

    // 站 1：具名运行——单位落世界的同一站入链。
    match chain.script_run_named("wire_spawn", false) {
        Some(RunOutcome::Ran {
            result: Ok(exit), ..
        }) => assert_eq!(exit.code, EXIT_COMPLETED, "wire_spawn 至完成"),
        other => panic!("wire_spawn 异常：{other:?}"),
    }
    let a1 = chain.motion_wire_audit();
    assert_counts_agree("overlay 具名运行后", &a1);
    assert_eq!(a1.world_units, 2, "留存两个（同站即移除的不计）");
    assert_eq!(a1.totals.attached, 2, "同站创建即移除的单位从未入链");
    let (keep_id, _) = entity_at(&mut chain, -4096.0, 0.0).expect("gw_keep");
    let (doomed_id, _) = entity_at(&mut chain, 200.0, 300.0).expect("gw_doomed");
    let (ephemeral_id, _) = entity_at(&mut chain, 100.0, 100.0).expect("同站即移除单位的已移除行");
    let keep = keep_id.get();
    let doomed = doomed_id.get();
    assert_eq!(chain.unit_position(keep), Some([-4096.0, 0.0]));
    assert_eq!(chain.unit_position(doomed), Some([200.0, 300.0]));
    assert!(
        chain.unit_position(ephemeral_id.get()).is_none(),
        "同站即移除＝从未入链"
    );

    // gw_doomed 走起来（正 x 目标，在地图域内）；0.5s timer 到期前在途。
    // 期望线＝起点→到达点（目标在钳制域内不变——增补五 C11；R36「目标减
    // 地图域余量 32.0」是旧钳制读法）。
    let hfoo = i32::from_be_bytes(*b"hfoo");
    let hfoo_speed = unit_move_speed(&db, hfoo)
        .filter(|v| *v > 0)
        .expect("hfoo umvs") as f32;
    let doomed_start = [200.0f32, 300.0f32];
    let doomed_arrival = [2000.0f32, 300.0f32];
    let leg = [
        doomed_arrival[0] - doomed_start[0],
        doomed_arrival[1] - doomed_start[1],
    ];
    let leg_len = (leg[0] * leg[0] + leg[1] * leg[1]).sqrt();
    let dir = [leg[0] / leg_len, leg[1] / leg_len];
    assert!(chain.select_entity(doomed_id));
    submit_move(&mut chain, [2000.0, 300.0]);
    let mut tick_frame = None;
    let mut pos_at_tick = None;
    for i in 1..=80 {
        host.now_sec = i as f32 * FRAME_MS as f32 / 1000.0;
        chain.frame(&mut host, i * FRAME_MS).expect("帧应过");
        if units_at(&mut chain, -5000.0, 500.0) == 1 {
            tick_frame = Some(i);
            pos_at_tick = chain.unit_position(doomed);
            break;
        }
        // timer 到期前：gw_doomed 逐帧位移（起点＋方向·速度·t，容差 2.0）。
        let t = chain.unit_commands_ref().world_t();
        let p = chain.unit_position(doomed).expect("在途单位位置单一源");
        let expect = [
            doomed_start[0] + dir[0] * hfoo_speed * t,
            doomed_start[1] + dir[1] * hfoo_speed * t,
        ];
        let err = ((p[0] - expect[0]).powi(2) + (p[1] - expect[1]).powi(2)).sqrt();
        assert!(err < 2.0, "i={i} t={t} p={p:?} expect={expect:?}");
    }
    let tick_frame = tick_frame.expect("80 帧内 timer 回调应造出新单位");
    let removed_at = pos_at_tick.expect("移除点");
    eprintln!("overlay tick_frame={tick_frame} doomed_at_tick={removed_at:?}");
    assert!(
        removed_at[0] > doomed_start[0] + 1.0,
        "移除前已在途：{removed_at:?}"
    );
    assert!(
        removed_at[0] < doomed_arrival[0] - 1.0,
        "移除发生在到达前：{removed_at:?}"
    );

    // 站 2：帧内回调——新单位入链；在途单位被移除→停单承载（速度清零、
    // 位置冻结在移除点）。
    let (new_id, _) = entity_at(&mut chain, -5000.0, 500.0).expect("帧内回调造出的单位");
    assert_eq!(chain.unit_position(new_id.get()), Some([-5000.0, 500.0]));
    assert_eq!(chain.unit_commands_ref().velocity(doomed), Some([0.0, 0.0]));
    let a2 = chain.motion_wire_audit();
    assert_counts_agree("overlay 回调后", &a2);
    assert_eq!(a2.world_units, 2, "gw_keep＋帧内新单位");
    assert_eq!(a2.totals.attached, 3);
    assert_eq!(a2.totals.removed, 1);
    let journal = chain.unit_commands_journal();
    assert!(has_row(journal, |r| matches!(
        r,
        MotionChainRow::UnitRemoved { unit: u } if *u == doomed
    )));
    assert!(has_row(journal, |r| matches!(
        r,
        MotionChainRow::ResetStation { unit: u, .. } if *u == doomed
    )));
    assert!(
        !has_row(journal, |r| matches!(
            r,
            MotionChainRow::ArrivalDetached { unit: u, .. } if *u == doomed
        )),
        "移除的单位不再到达"
    );
    for k in 1..=12 {
        host.now_sec = (tick_frame + k) as f32 * FRAME_MS as f32 / 1000.0;
        chain
            .frame(&mut host, (tick_frame + k) * FRAME_MS)
            .expect("帧应过");
    }
    assert_eq!(
        chain.unit_position(doomed),
        Some(removed_at),
        "移除后位置冻结在移除点"
    );
    let a3 = chain.motion_wire_audit();
    assert_counts_agree("overlay 再走 12 帧", &a3);
    assert_eq!((a3.totals.attached, a3.totals.removed), (3, 1), "对账幂等");
}

// ===== V-W5：域外放置位在挂接时过地图域钳制（增补五事实 AB／C13） =====

/// 三个放置位：x 低于下界、y 高于上界、域内。
const CLAMP_SCRIPT: &str = r#"
function clamp_spawn takes nothing returns nothing
    call CreateUnit(Player(0), 'hfoo', -20000.0, 500.0, 0.0)
    call CreateUnit(Player(1), 'hfoo', 0.0, 9999.0, 0.0)
    call CreateUnit(Player(0), 'hfoo', -7744.0, 1568.0, 0.0)
endfunction
"#;

/// 域外的 CreateUnit 实参：挂接位＝放置事实过地图域钳制（放置体
/// `FUN_6f635de0` 第①步 `FUN_6f02f150`——每轴 `clamp(v, 下界, 上界−32)`）：
/// x 低于下界 → −12544，y 高于上界−32 → 5856；域内实参不变。**钳制后终值写回
/// 单位记录**（增补六事实 AL／落码契约 C22——放置体第⑤步 `*a2=pt.x; *a3=pt.y`
/// @0x6f635ebc／0x6f635ec2：放置后坐标才是单位位置的来源；R38 的「两读数
/// 不一致」登记项随之销）；邻位搜索②与碰撞调整③未取证，不落。
#[test]
fn out_of_domain_placement_is_clamped_at_attach() {
    let Some(map) = extract_map("war3.mpq", "(2)BootyBay.w3m", "booty_clamp") else {
        return;
    };
    let mut host = WireHost {
        paused_04c: false,
        now_sec: 0.0,
    };
    let db = open_db();
    let mut chain = open_overlay(&mut host, &map, &db, CLAMP_SCRIPT);
    let _ = std::fs::remove_file(&map);

    // 供给先于任何单位入链：零单位时矩形已在链内。
    let a0 = chain.motion_wire_audit();
    assert_counts_agree("clamp 开跑站", &a0);
    assert_eq!(
        (a0.map_lo, a0.map_hi),
        ([-12544.0, -6400.0], Some([12032.0, 5888.0]))
    );

    match chain.script_run_named("clamp_spawn", false) {
        Some(RunOutcome::Ran {
            result: Ok(exit), ..
        }) => assert_eq!(exit.code, EXIT_COMPLETED, "clamp_spawn 至完成"),
        other => panic!("clamp_spawn 异常：{other:?}"),
    }
    let a1 = chain.motion_wire_audit();
    assert_counts_agree("clamp 具名运行后", &a1);
    assert_eq!(a1.world_units, 3);
    assert_eq!(a1.totals.attached, 3);
    // 第⑤步终值写回：两个域外实参各写回一次。
    assert_eq!(a1.totals.writebacks, 2, "钳制后写回单位记录（C22）");

    // 单位按「记录里的钳制后坐标」找到（终值已写回描述块）。
    let (below, _) = entity_at(&mut chain, -12544.0, 500.0).expect("x 钳到下界的单位");
    let (above, _) = entity_at(&mut chain, 0.0, 5856.0).expect("y 钳到上界的单位");
    let (inside, _) = entity_at(&mut chain, -7744.0, 1568.0).expect("域内单位");
    assert_eq!(
        chain.unit_position(below.get()),
        Some([-12544.0, 500.0]),
        "x 钳到下界"
    );
    assert_eq!(
        chain.unit_position(above.get()),
        Some([0.0, 5856.0]),
        "y 钳到上界−32"
    );
    assert_eq!(
        chain.unit_position(inside.get()),
        Some([-7744.0, 1568.0]),
        "域内不变"
    );

    // 写回已接：单位记录＝钳制后终值，与位置单一源同值（两读数一致）。
    let raw = {
        let core = &chain.script_exec_mut().expect("车道在场").core;
        core.units()
            .values()
            .filter(|r| !r.removed)
            .map(|r| (r.x, r.y))
            .collect::<Vec<_>>()
    };
    assert!(raw.contains(&(-12544.0, 500.0)), "记录＝钳制终值：{raw:?}");
    assert!(raw.contains(&(0.0, 5856.0)), "记录＝钳制终值：{raw:?}");
    assert!(!raw.contains(&(-20000.0, 500.0)), "实参不再残留：{raw:?}");
    assert!(!raw.contains(&(0.0, 9999.0)), "实参不再残留：{raw:?}");
    // 脚本读侧（增补六 C20 读穿）与位置单一源逐位同值。
    let core = &chain.script_exec_mut().expect("车道在场").core;
    for (unit, want) in [
        (below, [-12544.0, 500.0]),
        (above, [0.0, 5856.0]),
        (inside, [-7744.0, 1568.0]),
    ] {
        assert_eq!(core.unit_position(unit_handle(core, unit)), Some(want));
    }
    let face = chain.world_state().script_units;
    for (unit, want) in [
        (below, [-12544.0, 500.0]),
        (above, [0.0, 5856.0]),
        (inside, [-7744.0, 1568.0]),
    ] {
        let row = face
            .units
            .iter()
            .find(|u| u.entity == unit)
            .expect("实体快照行");
        assert_eq!([row.x, row.y], want, "实体快照读面与单一源同值");
    }
}

/// 实体→JASS 句柄（车道 `unit_entity` 映射的逆查；辅助）。
fn unit_handle(core: &TickExecCore, entity: war3::world_entities::EntityId) -> i32 {
    core.units()
        .keys()
        .copied()
        .find(|h| core.world_entity_of(*h) == Some(entity))
        .expect("实体在活性集")
}

// ===== 对象库供给晚于挂接：速度和碰撞半径回填 =====

/// `b8_open` 原式（不供给对象库）开到开跑站：单位照样入链，速度未解＝0、
/// 订单接收门关（移动订单拒 `0xdd`）；对象库到位后同一站回填速度，未动过的
/// 可移动单位换开门位形，随后同一订单入口可走。
#[test]
fn object_db_supplied_after_units_backfills_speed_and_collision_radius() {
    let Some(map) = extract_map("war3.mpq", "(2)BootyBay.w3m", "booty_late") else {
        return;
    };
    let mut host = WireHost {
        paused_04c: false,
        now_sec: 0.0,
    };
    let mut chain =
        open_booty(&mut host, &map, "booty_late", |_| {}).expect("Booty Bay main 码 1、开跑站全过");
    let _ = std::fs::remove_file(&map);

    // 速度源未供给：覆盖照常完整，速度全未解（可移动数读作 0）。
    let a0 = chain.motion_wire_audit();
    assert_counts_agree("booty_late 未供给对象库", &a0);
    let n = a0.world_units;
    assert_eq!(
        n, 71,
        "Booty Bay main 后世界单位集（E-0253 钉值：CreateAllUnits 59＋StartingUnits 12）"
    );
    assert!(!a0.speed_source);
    assert_eq!(a0.speed_unresolved, n);
    assert_eq!((a0.world_movable, a0.chain_movable), (0, 0));

    let db = open_db();
    let (entity, handle, sx, sy, speed) =
        pick_player_unit(&mut chain, &db, 0).expect("Booty Bay 玩家 0 的可移动起始单位");
    let unit = entity.get();
    let object_id = chain.script_exec_mut().unwrap().core.units()[&handle]
        .unit_id
        .to_be_bytes();
    let FieldValue::Real(collision) = db
        .standard_field(&object_id, u32::from_le_bytes(*b"ucol"))
        .expect("起始单位 collision 字段")
    else {
        panic!("collision 应为浮点值");
    };
    assert_eq!(
        chain
            .unit_walk_ref()
            .provider_of(unit)
            .unwrap()
            .collision_radius,
        None
    );
    assert!(chain.select_entity(entity));
    // 门关：移动订单被拒（工程承载的保守位形），单位不动。
    submit_move(&mut chain, [sx + 512.0, sy]);
    for i in 1..=4 {
        host.now_sec = i as f32 * FRAME_MS as f32 / 1000.0;
        chain.frame(&mut host, i * FRAME_MS).expect("帧应过");
    }
    assert_eq!(chain.unit_position(unit), Some([sx, sy]), "门关：单位未动");
    assert!(has_row(chain.unit_commands_journal(), |r| matches!(
        r,
        MotionChainRow::Intake {
            unit: u,
            outcome: OrderIntake::Rejected(code),
            ..
        } if *u == unit && *code == ORDER_REJECT_UNRECOGNIZED
    )));

    // 对象库到位：同一供给站回填。
    chain.install_unit_object_db(&db);
    {
        let walk = chain.unit_walk_ref();
        let provider = walk.provider_of(unit).unwrap();
        assert_eq!(provider.collision_radius, Some(collision.max(1.0) / 32.0));
        assert_eq!(provider.radius, 0.8);
    }
    // 此入口只装配了地形域，未安装地图 WPM。缺省空网格不能作为单位通行结果。
    assert_eq!(chain.unit_pathing_cell_passable(unit, [sx, sy]), None);
    let a1 = chain.motion_wire_audit();
    assert_counts_agree("booty_late 供给对象库后", &a1);
    assert!(a1.speed_source);
    assert_eq!(a1.speed_unresolved, 0);
    assert!(a1.world_movable > 0);
    assert_eq!(a1.totals.speed_backfilled, n);
    assert_eq!(a1.totals.attached, n, "回填不新增挂入");
    assert_eq!(
        chain
            .unit_commands_ref()
            .unit_rows()
            .find(|(u, _, _)| *u == unit)
            .map(|r| r.1),
        Some(speed as f32),
        "链内速度已回填＝umvs"
    );

    // 同一订单入口：现在可走——逐帧位移到目标（地图域已供给；前面「门关」段
    // 已走 4 帧，帧号从 5 起）。
    submit_move(&mut chain, [sx + 512.0, sy]);
    let arrival = [sx + 512.0, sy];
    let (frames, _end_frame, max_err) = drive_to_arrival(
        &mut chain,
        &mut host,
        5,
        unit,
        [sx, sy],
        speed as f32,
        arrival,
        6000,
    );
    assert!(frames > 8, "位置链帧数={frames}");
    assert!(max_err < 2.0, "逐帧最大偏差={max_err}");
    eprintln!("booty_late arrived: frames={frames} max_err={max_err:.4} arrival={arrival:?}");
}

// ===== V-W4：入口零手工挂接回归锁 =====

/// 递归收集 `src/bin` 下全部 Rust 源文件（路径，源码）。
fn bin_sources() -> Vec<(PathBuf, String)> {
    fn walk(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .expect("读 src/bin")
            .map(|e| e.expect("目录项"))
            .collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|x| x == "rs") {
                let text = std::fs::read_to_string(&path).expect("读 bin 源文件");
                out.push((path, text));
            }
        }
    }
    let mut out = Vec::new();
    walk(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join("bin"),
        &mut out,
    );
    out
}

/// 全部 bin 与本文件的源码不含手工挂接调用形（挂接只发生在
/// `world_runtime::motion_wire` 的对账里）。调用形按片段拼出，本测试源码
/// 自身不落完整字面。
#[test]
fn entries_never_call_manual_attach() {
    let banned = [
        [".attach", "_unit("].concat(),
        [".set", "_motion_cells("].concat(),
        [".set", "_motion_domain_face("].concat(),
        [".set", "_unit_speed("].concat(),
        [".remove", "_unit("].concat(),
        [".set", "_cells("].concat(),
    ];
    let mut sources = bin_sources();
    assert!(sources.len() >= 5, "bin 源文件数={}", sources.len());
    sources.push((
        PathBuf::from("tests/motion_wire_e0250.rs"),
        include_str!("motion_wire_e0250.rs").to_string(),
    ));
    for banned in &banned {
        for (path, src) in &sources {
            assert!(
                !src.contains(banned.as_str()),
                "{} 含手工挂接调用形 {banned}",
                path.display()
            );
        }
    }
}
