//! E-0253 U-D3 世界读侧+HUD 数据接缝 e2e（2026-11-17 写码窗，纯消费零新 job）。
//!
//! 消费证据：`docs/evidence/e0253.md` 消费注记二（ScriptUnit 第三源/活性集
//! =removed 旗行/账本=落世界时点事实不移除）+§3 工厂调用面+`e0250.md` C1
//! （位置/owner 域）+`game_hud/data.rs` 单一数据源纪律（223db05d）。
//! 接缝：`world_state::script_units_face`（TickExecCore 活记录投影——每次
//! 现算零持久副本）×`WorldEntryChain::world_state` 接线×`select_entity` 门
//! 扩展（doo 前置仓∪脚本活性集）×`game_hud::data::world_data` 脚本面解析
//! （doo 先→script miss 补→unresolved）。
//!
//! 验收（任务口径）：Booty Bay 59/Plunder Isle 75 跨接口身份与字段一致
//! （快照行==UnitRecord==ScriptUnitFacts 三方对合）；Lost Temple 在
//! NewSoundEnvironment 记录臂补齐（E-0269 §7）后 main 码 1——读面
//! 121 行（CreateAllUnits 109+起始 12）同样三方对合。
//! 生命/速度/模板域不携带（U-D1/U-D2 沿留不补默认行为）。
//!
//! 语料门：testdata 安装根（war3.mpq/War3x.mpq）缺失即 panic（基准必在）。

#![allow(dead_code)]

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use std::cell::RefCell;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use compiler::{compile_unit, CompileOptions, SourceFile};
use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::jass::{slot_kind, EXIT_COMPLETED};
use war3::mapload::MapArchive;
use war3::mpq::{Archive, CryptTable};
use war3::script_runtime::boot::{self, FileStore, RunOutcome};
use war3::script_runtime::stream_vm::{NativeBridge, VmError, VmExit};
use war3::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use war3::world_entities::{EntityId, ScriptUnitFacts};
use war3::world_entry::WorldEntryChain;
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const MELEE_MAPS: [(&str, &str); 3] = [
    ("(2)BootyBay.w3m", "war3.mpq"),
    ("(2)PlunderIsle.w3m", "war3.mpq"),
    ("(4)LostTemple.w3m", "War3x.mpq"),
];

/// 档内 melee 图提取到临时盘（序号唯一路径防并行互踩；线D 同式）。
fn melee_path(archive_name: &str, container: &str, tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join(container);
    assert!(src.exists(), "缺基准语料 {container}");
    let mut archive = Archive::open(&src).expect("容器档打开失败");
    let crypt = CryptTable::new();
    let blob = archive
        .read_file(&crypt, archive_name.as_bytes())
        .unwrap_or_else(|e| panic!("{container}:{archive_name} 提取失败: {e}"));
    let tmp = std::env::temp_dir().join(format!("world_read_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// 语料供给=生效覆盖序（E-0044/E-0130；world_formation 同构）。
struct EffectiveStore {
    map: RefCell<MapArchive>,
    game: Vec<(&'static str, RefCell<Archive>)>,
    crypt: CryptTable,
}

impl EffectiveStore {
    fn open(map_path: &Path) -> Self {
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
        }
    }
}

impl FileStore for EffectiveStore {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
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

struct ExecHost {
    paused_04c: bool,
    now_sec: f32,
}

impl WorldStartHost for ExecHost {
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

impl war3::tick_runtime::WorldTickHost for ExecHost {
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
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {}
    fn hud_refresh(&mut self, _cause: war3::tick_runtime::HudRefreshCause) {}
}

fn i(v: i32) -> war3::script_runtime::stream_vm::Slot {
    war3::script_runtime::stream_vm::Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

fn r(v: f32) -> war3::script_runtime::stream_vm::Slot {
    war3::script_runtime::stream_vm::Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

fn ret(v: war3::script_runtime::stream_vm::Slot) -> i32 {
    v.value
}

/// 三文件编译+车道+〈init〉/config+会话域显式输入注入+begin_world+main
/// （线D world_formation 同式；main 结局=Ok 或结构化停）。
fn melee_chain_after_main(map_tmp: &Path, tag: &str) -> (WorldEntryChain, Result<VmExit, VmError>) {
    let store = EffectiveStore::open(map_tmp);
    let unit = boot::load_script_unit(&store, "war3map.j").expect("三文件单元");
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
    {
        let exec = chain.script_exec_mut().expect("车道在场");
        let host = exec.core.map_host_mut();
        host.slot_states.insert(0, 1);
        host.slot_states.insert(1, 1);
        host.races.insert(0, 1);
        host.races.insert(1, 2);
        host.version = Some(1);
    }
    let mut host = ExecHost {
        paused_04c: false,
        now_sec: 0.0,
    };
    chain.register_tick_handlers();
    chain
        .begin_world(&mut host, true, 0, 0)
        .unwrap_or_else(|e| panic!("{tag} world start 失败: {e:?}"));
    let main_outcome = match chain.script_run_named("main", false) {
        Some(RunOutcome::Ran { result, .. }) => result,
        other => panic!("{tag} main 异常：{other:?}"),
    };
    (chain, main_outcome)
}

/// 三方对合：快照行（活记录投影）==UnitRecord==ScriptUnitFacts——
/// 跨接口身份与字段一致（单一数据源机械面）。
fn assert_face_matches_records(chain: &mut WorldEntryChain) {
    let core = &chain.script_exec_mut().expect("车道在场").core;
    let face = war3::world_state::script_units_face(core);
    assert_eq!(
        face.units.len(),
        core.world_unit_count(),
        "活性集行数==世界单位集数"
    );
    assert_eq!(face.ledger, core.world_store().len(), "账本数==落世界仓数");
    for row in &face.units {
        let rec = core
            .units()
            .get(&row.handle)
            .unwrap_or_else(|| panic!("句柄 {:#x} 活记录缺失", row.handle));
        assert!(!rec.removed, "活性集内出现 removed 行 {:#x}", row.handle);
        assert_eq!(row.obj_id, rec.unit_id.to_be_bytes());
        assert_eq!(row.owner, rec.owner);
        assert_eq!((row.x, row.y, row.face), (rec.x, rec.y, rec.face));
        let inst = core
            .world_store()
            .entity(row.entity)
            .unwrap_or_else(|| panic!("实体锚 {} 不在仓", row.entity.get()));
        assert_eq!(
            inst.script_unit_facts(),
            Some(&ScriptUnitFacts {
                handle: row.handle,
                owner: rec.owner,
                x: rec.x,
                y: rec.y,
                face: rec.face,
            }),
            "句柄 {:#x} 三方对合（快照==记录==放置事实）",
            row.handle
        );
    }
}

// ===== A1) 投影口径（TickExecCore 直调：活性集/账本/removed 旗） =====

#[test]
fn projection_face_joins_live_records_and_removed_flag() {
    let mut core = TickExecCore::new();
    let u0 = ret(core
        .try_call(
            "CreateUnit",
            &[
                i(PLAYER_HANDLE_BASE),
                i(0x6866_6f6f),
                r(100.0),
                r(200.0),
                r(270.0),
            ],
        )
        .expect("在档"));
    let u1 = ret(core
        .try_call(
            "CreateUnit",
            &[
                i(PLAYER_HANDLE_BASE + 1),
                i(0x6e67_6f6c),
                r(-5.5),
                r(6.25),
                r(90.0),
            ],
        )
        .expect("在档"));
    let face = war3::world_state::script_units_face(&core);
    assert_eq!((face.units.len(), face.ledger), (2, 2));
    let row0 = face.units[0];
    assert_eq!(row0.handle, u0);
    assert_eq!(row0.entity, core.world_entity_of(u0).expect("锚"));
    assert_eq!(row0.obj_id, *b"hfoo");
    assert_eq!(
        (row0.owner, row0.x, row0.y, row0.face),
        (0, 100.0, 200.0, 270.0)
    );
    // RemoveUnit：活性集收缩（removed 旗口径），账本不动（U-D2 移除写方
    // 沿留——账本=落世界时点事实）。
    core.try_call("RemoveUnit", &[i(u1)]).expect("在档");
    let face = war3::world_state::script_units_face(&core);
    assert_eq!(face.units.len(), 1, "活性集剔除 removed 行");
    assert_eq!(face.ledger, 2, "账本不移除（写方未证不猜）");
    assert_eq!(face.units[0].handle, u0);
    // 车道未装（chain 侧）空面。
    let empty = war3::world_state::ScriptUnitsFace::empty();
    assert_eq!((empty.units.len(), empty.ledger), (0, 0));
}

// ===== A2/A3) 双图跨接口一致（main 码 1 后世界读面） =====

#[test]
fn booty_bay_world_read_face_cross_interface() {
    let tmp = melee_path(MELEE_MAPS[0].0, MELEE_MAPS[0].1, "booty");
    let (mut chain, main_outcome) = melee_chain_after_main(&tmp, "booty");
    // E-0269 §4 武装激活+§5/§6 消费刀停点推进（2026-11-18）：main 停
    // IsPlayerObserver；账本 59+12=71（StartingUnits 两 PLAYING 槽）。
    match main_outcome {
        Ok(vm) => {
            // 2026-11-18 E-0269 增补段消费（刀3）：melee 武装链
            // 零结构化停点——main 完成码 1。
            assert_eq!(vm.code, 1, "main 完成（武装态）");
        }
        other => panic!("Booty main 应停枚举核（武装态）：{other:?}"),
    }
    assert_face_matches_records(&mut chain);
    let snap = chain.world_state();
    assert_eq!(snap.script_units.units.len(), 71);
    assert_eq!(snap.script_units.ledger, 71, "main 面零 RemoveUnit");
    // 首行钉值（线D 在库同源：'ngad' 被动建筑首）。
    let first = &snap.script_units.units[0];
    assert_eq!(first.obj_id, *b"ngad");
    assert_eq!(first.owner, 15);
    assert_eq!((first.x, first.y, first.face), (-320.0, 256.0, 270.0));
    drop(chain);
    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn plunder_isle_world_read_face_pins() {
    let tmp = melee_path(MELEE_MAPS[1].0, MELEE_MAPS[1].1, "plunder");
    let (mut chain, main_outcome) = melee_chain_after_main(&tmp, "plunder");
    // 同 Booty：停点推进至 IsPlayerObserver（账本 75+12=87）。
    match main_outcome {
        Ok(vm) => {
            // 2026-11-18 E-0269 增补段消费（刀3）：melee 武装链
            // 零结构化停点——main 完成码 1。
            assert_eq!(vm.code, 1, "main 完成（武装态）");
        }
        other => panic!("Plunder main 应停枚举核（武装态）：{other:?}"),
    }
    assert_face_matches_records(&mut chain);
    let snap = chain.world_state();
    assert_eq!(snap.script_units.units.len(), 87);
    // 金矿六矿钉值（线D 在库同源逐矿）。
    let ngol_xy = [
        (4224.0, 5440.0),
        (1920.0, 2752.0),
        (-1856.0, -2944.0),
        (-4160.0, -6080.0),
        (-4288.0, 6080.0),
        (4480.0, -6656.0),
    ];
    for (idx, row) in snap.script_units.units.iter().take(6).enumerate() {
        assert_eq!(row.obj_id, *b"ngol", "矿 {idx}");
        assert_eq!(row.owner, 15, "矿 {idx} owner");
        assert_eq!(row.face, 270.0, "矿 {idx} face");
        assert_eq!((row.x, row.y), ngol_xy[idx], "矿 {idx} 坐标");
    }
    drop(chain);
    let _ = std::fs::remove_file(&tmp);
}

// ===== A4) HUD 读侧（选择门扩展+world_data 脚本面解析） =====

#[test]
fn hud_selection_reads_script_units() {
    let tmp = melee_path(MELEE_MAPS[0].0, MELEE_MAPS[0].1, "booty");
    let (mut chain, main_outcome) = melee_chain_after_main(&tmp, "booty");
    match main_outcome {
        Ok(vm) => {
            // 2026-11-18 E-0269 增补段消费（刀3）：melee 武装链
            // 零结构化停点——main 完成码 1。
            assert_eq!(vm.code, 1, "main 完成（武装态）");
        }
        other => panic!("main 应完成（武装态零停点）：{other:?}"),
    }
    // 快照投影行（活记录单一源）→选择门（doo 前置仓未装配=纯脚本路径）。
    let first = chain.world_state().script_units.units[0];
    assert!(
        chain.select_entity(first.entity),
        "脚本单位实体过选择门（活性集内）"
    );
    let snap = chain.world_state();
    assert_eq!(snap.selection, vec![first.entity], "选择模型落账");
    assert_eq!(snap.script_units.units.len(), 71, "读侧面不随选择扰动");
    // HUD 世界数据投影（entities=None：doo 前置仓未装配——脚本面解析）。
    let wd = war3::game_hud::data::world_data(&snap, None);
    assert_eq!(wd.unresolved_selection.len(), 0);
    assert_eq!(wd.selection.len(), 1);
    let sel = &wd.selection[0];
    assert_eq!(sel.entity, first.entity);
    assert_eq!(sel.obj_id, *b"ngad");
    assert!(sel.placement.is_none(), "非 doo 来源无放置面");
    assert_eq!(sel.unit.as_ref(), Some(&first), "四域读面==快照投影行");
    assert_eq!(wd.selected_unit_faces().count(), 1);
    // 未知 id：门拒（选择集不变）。
    assert!(!chain.select_entity(EntityId::new(9999)), "仓外 id 拒");
    assert_eq!(
        chain.world_state().selection,
        vec![first.entity],
        "拒后选择集不变"
    );
    // 清空选择→零 unit 面。
    chain.clear_selection();
    let wd = war3::game_hud::data::world_data(&chain.world_state(), None);
    assert!(wd.selection.is_empty());
    assert_eq!(wd.selected_unit_faces().count(), 0);
    drop(chain);
    let _ = std::fs::remove_file(&tmp);
}

// ===== A5) Lost Temple 完成面（环境记录臂补齐后） =====

#[test]
fn lost_temple_world_read_face_after_sound_environment_arm() {
    let tmp = melee_path(MELEE_MAPS[2].0, MELEE_MAPS[2].1, "temple");
    let (mut chain, main_outcome) = melee_chain_after_main(&tmp, "temple");
    // E-0269 §7 记录面补齐后：Lost Temple main 码 1，读侧不再是空面。
    match main_outcome {
        Ok(vm) => assert_eq!(vm.code, 1, "main 完成（环境记录臂补齐后）"),
        other => panic!("Lost Temple main 应完成：{other:?}"),
    }
    assert_face_matches_records(&mut chain);
    let snap = chain.world_state();
    assert_eq!(
        snap.script_units.units.len(),
        121,
        "CreateAllUnits 109+起始 12"
    );
    assert_eq!(snap.script_units.ledger, 121);
    // 首行钉值：'ngol' 金矿（被动 15）——doo 序首。
    let first = &snap.script_units.units[0];
    assert_eq!(first.obj_id, *b"ngol");
    assert_eq!(
        (first.owner, first.x, first.y, first.face),
        (15, -7360.0, 7296.0, 270.0)
    );
    drop(chain);
    let _ = std::fs::remove_file(&tmp);
}
