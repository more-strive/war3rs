//! E-0253 U-B6 世界成型消费 e2e（W2 写码班线D，2026-11-17 纯消费零新 job）。
//!
//! 消费证据：`docs/evidence/e0253.md` §3 工厂调用面（CreateUnit 0x6f1deef0
//! 三段/CreatEntityAtLoc 薄包装略）+§13 main 推进判定+`e0250.md` C1
//! UnitState 快照域（位置提供者 +0x70/+0x74、owner +0x30）+`e0251.md` M1
//! null 走向全谱。落世界边=`world_entities::EntitySource::ScriptUnit`
//! 第三源（脚本工厂路径，与 w3u/doo 另立面不混同）+`TickExecCore::
//! world_store` 放置账本（每调用每实例；活性集口径仍=removed 旗行）。
//!
//! 三 melee 图 headless：
//! 1. **桥级落世界面**（TickExecCore 直调——ScriptUnit 事实/零字段模板/
//!    句柄→实体锚/null 零登记/RemoveUnit 账本口径）；
//! 2. **双图钉值+oracle**（Booty Bay 59/Plunder Isle 75——main 码 1 后世界
//!    实体数==世界单位集数；样本 type/owner/x/y/face 钉值；store↔记录面
//!    全集逐行对合；Plunder war3mapUnits.doo oracle 77=2 sloc+75 同图同值
//!    〔Booty 同式对拍=melee_world_units_e0253 在库，不重跑〕）；
//! 3. **第三图 main 完成面**（Lost Temple：NewSoundEnvironment 0x6f1f15b0
//!    记录臂补齐〔E-0269 §7 两调用薄包装〕后 main 码 1——doo 113 记录
//!    =4 sloc+109 单位，CreateAllUnits 109+StartingUnits 双槽 12=121；
//!    环境串记录解析回 "Default"。**K⑥ 旧记录勘误**：55bbab79 文记
//!    chain_hash=0xda9fd8 不可复现（现 HEAD 实测 0x63a3963d），归
//!    K⑥/E-0251 归属窗核）；
//! 4. **零注入自然入口面**（slot state/race/version 全宿主初值——main 码
//!    1 但 StartingUnits 槽门不命中，Booty 只落 CreateAllUnits 59）。
//!    此面机械钉住会话域供给缺口（E-0245 未决④等），与注入面分别验收。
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
use war3::jass::slot_kind;
use war3::jass::EXIT_COMPLETED;
use war3::mapload::{parse_units_doo_file, MapArchive};
use war3::mpq::{Archive, CryptTable};
use war3::script_runtime::boot::{self, FileStore, RunOutcome};
use war3::script_runtime::stream_vm::{NativeBridge, VmError, VmExit};
use war3::script_runtime::tick_exec::{
    sig_argc, TickExecCore, LOCATION_HANDLE_BASE, PLAYER_HANDLE_BASE,
};
use war3::world_entities::ScriptUnitFacts;
use war3::world_entry::WorldEntryChain;
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 三 melee 图语料源（档名+容器档；Lost Temple=War3x.mpq .w3m——TFT 散名
/// 对战图，e0130 覆盖序扫描在档；(4)LostTemple.w3m/.w3x 双版并存，本套件
/// 取 .w3m=e0212 同源）。
const MELEE_MAPS: [(&str, &str); 3] = [
    ("(2)BootyBay.w3m", "war3.mpq"),
    ("(2)PlunderIsle.w3m", "war3.mpq"),
    ("(4)LostTemple.w3m", "War3x.mpq"),
];

/// 档内 melee 图提取到临时盘（序号唯一路径防并行互踩）。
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
    let tmp = std::env::temp_dir().join(format!("world_formation_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// 语料供给=**生效覆盖序**（E-0044/E-0130：地图档链首+安装根键降序
/// War3Patch(8)>War3xLocal(3)>War3x(1)>war3(0)——melee_world_units_e0253
/// EffectiveStore 同构 lib 侧形；war3.mpq scripts\ 份为被覆盖非生效源）。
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
    credit: u32,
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

fn retf(v: war3::script_runtime::stream_vm::Slot) -> f32 {
    f32::from_bits(v.value as u32)
}

/// 三文件编译+车道+〈init〉/config+会话域显式输入注入+begin_world+main。
/// main 结局=Ok(exit)（完成码 1）或 Err（结构化停点——NativeUnsupported
/// 等，禁静默纪律面）。返回 (chain, main 结局)。
fn melee_chain_after_main(map_tmp: &Path, tag: &str) -> (WorldEntryChain, Result<VmExit, VmError>) {
    melee_chain_after_main_with(map_tmp, tag, true)
}

/// `inject=false`＝零注入自然入口面（slot state/race/version 全走宿主
/// 初值——正式会话域写方未取，见 E-0253 未决④归属；两口径分别验收）。
fn melee_chain_after_main_with(
    map_tmp: &Path,
    tag: &str,
    inject: bool,
) -> (WorldEntryChain, Result<VmExit, VmError>) {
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
    // 会话域显式输入注入（melee_world_units_e0253 同式）：双槽 PLAYING
    // （=ConvertPlayerSlotState(1)，common.j 353..355）+race pref 对齐+TFT
    // 版本（E-0245 注入先例）；写方=大厅/会话域沿留（先例 slot_states）。
    if inject {
        let exec = chain.script_exec_mut().expect("车道在场");
        let host = exec.core.map_host_mut();
        host.slot_states.insert(0, 1);
        host.slot_states.insert(1, 1);
        host.races.insert(0, 1);
        host.races.insert(1, 2);
        host.version = Some(1);
    }
    let mut host = ExecHost {
        credit: 100,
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

// ===== 1) 桥级落世界面（TickExecCore 直调——ScriptUnit 实体/锚/账本口径） =====

#[test]
fn bridge_world_formation_faces_e0253() {
    let mut core = TickExecCore::new();

    // CreateUnit：句柄+落世界实体（E-0211Y 三段过门后事实——null 短路在
    // 解析门，实体=工厂产物登记）。
    const U_ID: i32 = 0x6866_6f6f; // 'hfoo'
    let u0 = ret(core
        .try_call(
            "CreateUnit",
            &[i(PLAYER_HANDLE_BASE), i(U_ID), r(100.0), r(200.0), r(270.0)],
        )
        .expect("在档"));
    assert!(u0 >= 0x8000_0000_u32 as i32);
    assert_eq!(core.world_unit_count(), 1);
    assert_eq!(core.world_store().len(), 1, "落世界账本同记");
    let eid = core
        .world_entity_of(u0)
        .expect("句柄→实体锚（落世界边单一源）");
    let inst = core.world_store().entity(eid).expect("锚在仓");
    assert_eq!(
        inst.obj_id, *b"hfoo",
        "obj_id=fourCC be_bytes（doo 类型域同构）"
    );
    assert_eq!(
        inst.source_file(),
        war3::world_entities::SCRIPT_UNIT_SOURCE_FILE
    );
    assert_eq!(inst.map_source(), None);
    assert_eq!(inst.placement_fields(), None);
    assert_eq!(
        inst.script_unit_facts(),
        Some(&ScriptUnitFacts {
            handle: u0,
            owner: 0,
            x: 100.0,
            y: 200.0,
            face: 270.0,
        }),
        "放置事实五域原值（E-0250 C1 契约级直证）"
    );
    // 零字段模板（objdb 有效定义快照=U-D1 沿留——放置事实 raw 在源）。
    let tpl = core.world_store().template(inst.template_id).expect("模板");
    assert!(tpl.fields.is_empty() && tpl.bindings.is_empty());
    assert_eq!(core.world_store().by_object(b"hfoo").len(), 1);
    assert_eq!(core.world_store().template_count(), 1);

    // CreateUnitAtLoc：loc 解包→同落世界边（薄包装转发契约，E-0253 §3）。
    let loc = ret(core
        .try_call("Location", &[r(-5.5), r(6.25)])
        .expect("在档"));
    assert!(loc >= LOCATION_HANDLE_BASE);
    let u1 = ret(core
        .try_call(
            "CreateUnitAtLoc",
            &[i(PLAYER_HANDLE_BASE + 1), i(0x6e67_6f6c), i(loc), r(90.0)],
        )
        .expect("在档"));
    assert_eq!(core.world_store().len(), 2);
    let inst1 = core
        .world_store()
        .entity(core.world_entity_of(u1).expect("锚"))
        .expect("仓");
    assert_eq!(
        inst1.script_unit_facts(),
        Some(&ScriptUnitFacts {
            handle: u1,
            owner: 1,
            x: -5.5,
            y: 6.25,
            face: 90.0,
        }),
        "x/y=location {{+0x24,+0x28}} 解包原值"
    );

    // null 面（E-0251 M1）：null player→null unit→零登记；null loc→同。
    assert_eq!(
        ret(core
            .try_call("CreateUnit", &[i(0), i(U_ID), r(1.0), r(2.0), r(3.0)])
            .expect("在档")),
        0
    );
    assert_eq!(
        ret(core
            .try_call(
                "CreateUnitAtLoc",
                &[i(PLAYER_HANDLE_BASE), i(1), i(0), r(270.0)]
            )
            .expect("在档")),
        0
    );
    assert_eq!(core.world_store().len(), 2, "null 短路零登记");

    // RemoveUnit：活性集剔除（removed 旗），账本保留（移除写方⑨沿留=账本
    // 为落世界时点事实）。
    core.try_call("RemoveUnit", &[i(u1)]).expect("在档");
    assert!(core.units()[&u1].removed);
    assert_eq!(core.world_unit_count(), 1);
    assert_eq!(core.world_store().len(), 2, "账本不移除（写方未证不猜）");
    assert!(core.world_entity_of(u1).is_some(), "锚保留");

    // sig 面抽查（桥注册一致性）。
    for (name, argc) in [("CreateUnit", 5), ("CreateUnitAtLoc", 4)] {
        let e = war3::jass::native(name).expect("表内名");
        assert_eq!(sig_argc(e.sig), argc, "{name}");
    }
}

// ===== 2) 双图钉值+Plunder doo oracle（main 码 1 后世界成型面） =====

/// 全集对合：每 CreateUnit 产物=记录面行+落世界实体行逐域同值（同图同值
/// 机械面——BTreeMap 句柄序稳定）。
fn assert_store_matches_units(core: &TickExecCore) {
    assert_eq!(
        core.world_store().len(),
        core.world_unit_count(),
        "账本数==活性集数（main 面零 RemoveUnit 前提）"
    );
    for (h, rec) in core.units() {
        let eid = core
            .world_entity_of(*h)
            .unwrap_or_else(|| panic!("句柄 {h:#x} 落世界锚缺失"));
        let inst = core.world_store().entity(eid).expect("锚在仓");
        assert_eq!(
            inst.script_unit_facts(),
            Some(&ScriptUnitFacts {
                handle: *h,
                owner: rec.owner,
                x: rec.x,
                y: rec.y,
                face: rec.face,
            }),
            "句柄 {h:#x} 放置事实逐域同值"
        );
        assert_eq!(inst.obj_id, rec.unit_id.to_be_bytes());
    }
}

/// doo oracle 对拍（集合口径——doo 记录序≠脚本书写序，键=(type,x,y) 排序
/// 1:1；rotation=弧度 vs face=度双表示，容差同 melee_world 先例）。
fn assert_doo_oracle(
    map_path: &Path,
    tag: &str,
    core: &TickExecCore,
    xy_tol: f32,
    doo_span: usize,
) {
    let mut map = MapArchive::open(map_path).expect("doo 侧地图开档");
    let bytes = map
        .read(b"war3mapUnits.doo")
        .expect("war3mapUnits.doo 在档");
    let doo = parse_units_doo_file(&bytes).expect("doo 解析（E-0241 门）");
    let placed: Vec<_> = doo
        .records
        .iter()
        .filter(|r| &r.type_id != b"sloc")
        .collect();
    assert_eq!(
        placed.len(),
        doo_span,
        "{tag} sloc 外记录==CreateAllUnits 段（头计数含 2 sloc；2026-11-18 E-0269 停点推进后账本含 StartingUnits 后段=doo_span 外）"
    );
    let mut placed_sorted: Vec<_> = placed
        .iter()
        .map(|r| {
            (
                u32::from_be_bytes(r.type_id),
                r.placement.x,
                r.placement.y,
                r.placement.rotation,
            )
        })
        .collect();
    placed_sorted.sort_by(|a, b| {
        (a.0, a.1.to_bits(), a.2.to_bits()).cmp(&(b.0, b.1.to_bits(), b.2.to_bits()))
    });
    let mut units_sorted: Vec<_> = core
        .units()
        .values()
        .take(doo_span)
        .map(|u| (u.unit_id as u32, u.x, u.y, u.face))
        .collect();
    units_sorted.sort_by(|a, b| {
        (a.0, a.1.to_bits(), a.2.to_bits()).cmp(&(b.0, b.1.to_bits(), b.2.to_bits()))
    });
    for (idx, (rec, u)) in placed_sorted.iter().zip(units_sorted.iter()).enumerate() {
        assert_eq!(rec.0, u.0, "{tag} 记录 {idx} type");
        assert!(
            (rec.1 - u.1).abs() < xy_tol,
            "{tag} 记录 {idx} x：{} vs {}",
            rec.1,
            u.1
        );
        assert!(
            (rec.2 - u.2).abs() < xy_tol,
            "{tag} 记录 {idx} y：{} vs {}",
            rec.2,
            u.2
        );
        let face_rad = u.3 * std::f32::consts::PI / 180.0;
        assert!(
            (rec.3 - face_rad).abs() < 1e-4,
            "{tag} 记录 {idx} rotation==face(rad)：{} vs {face_rad}",
            rec.3
        );
    }
}

#[test]
fn melee_maps_world_units_pins_and_oracle() {
    // ——Booty Bay：59 单位（战面钉值=melee_world_units_e0253 在库同源；
    //    本套件聚焦落世界账本面+doo oracle 不重跑——Booty 对拍在库）。——
    {
        let tmp = melee_path(MELEE_MAPS[0].0, MELEE_MAPS[0].1, "booty");
        let (mut chain, main_outcome) = melee_chain_after_main(&tmp, "booty");
        // E-0269 §4 武装激活：main 嵌套 melee 动作环；2026-11-18 E-0269
        // §5/§6 消费刀后停点推进至 IsPlayerObserver（InitVictoryDefeat
        // else 支——E-0253 §7 未决⑯ 沿留）；途中 StartingUnits 12 单位
        // 落账本（59+12=71——两 PLAYING 槽 Human/Orc 族）。
        match main_outcome {
            Ok(vm) => {
                // 2026-11-18 E-0269 增补段消费（刀3）：melee 武装链
                // 零结构化停点——main 完成码 1。
                assert_eq!(vm.code, 1, "main 完成（武装态）");
            }
            other => panic!("Booty main 应完成（武装态零停点）：{other:?}"),
        }
        let core = &chain.script_exec_mut().expect("车道在场").core;
        assert_eq!(core.world_unit_count(), 71);
        assert_eq!(core.world_store().len(), 71);
        // 样本钉值（war3map.j CreateAllUnits 三节；与在库套件同源同值）。
        let units: Vec<&war3::script_runtime::tick_exec::UnitRecord> =
            core.units().values().collect();
        assert_eq!(
            (units[0].unit_id, units[0].owner),
            (0x6e67_6164, 15),
            "'ngad' 被动建筑首"
        );
        assert_eq!(
            (units[0].x, units[0].y, units[0].face),
            (-320.0, 256.0, 270.0)
        );
        assert_eq!(
            units.iter().filter(|u| u.unit_id == 0x6e67_6f6c).count(),
            6,
            "'ngol'×6"
        );
        assert_eq!(units.iter().filter(|u| u.owner == 12).count(), 36);
        assert_eq!(units.iter().filter(|u| u.owner == 15).count(), 23);
        assert_store_matches_units(core);
        assert_doo_oracle(&tmp, "booty", core, 0.05, 59);
        drop(core);
        let _ = std::fs::remove_file(&tmp);
    }
    // ——Plunder Isle：75 单位（W2 线D 实测钉值）+doo oracle 77=2 sloc+75。
    {
        let tmp = melee_path(MELEE_MAPS[1].0, MELEE_MAPS[1].1, "plunder");
        let (mut chain, main_outcome) = melee_chain_after_main(&tmp, "plunder");
        // 同 Booty：停点推进至 IsPlayerObserver（2026-11-18 E-0269 §5/§6
        // 消费刀）；账本 75+12=87（StartingUnits 两 PLAYING 槽）。
        match main_outcome {
            Ok(vm) => {
                // 2026-11-18 E-0269 增补段消费（刀3）：melee 武装链
                // 零结构化停点——main 完成码 1。
                assert_eq!(vm.code, 1, "main 完成（武装态）");
            }
            other => panic!("Plunder main 应完成（武装态零停点）：{other:?}"),
        }
        let core = &chain.script_exec_mut().expect("车道在场").core;
        assert_eq!(core.world_unit_count(), 87);
        assert_eq!(core.world_store().len(), 87);
        let units: Vec<&war3::script_runtime::tick_exec::UnitRecord> =
            core.units().values().collect();
        // 金矿六矿（owner=15 被动，face 恒 270——钉值逐矿）。
        for (idx, u) in units.iter().take(6).enumerate() {
            assert_eq!(u.unit_id, 0x6e67_6f6c, "矿 {idx} 'ngol'");
            assert_eq!(u.owner, 15, "矿 {idx} owner");
            assert_eq!(u.face, 270.0, "矿 {idx} face");
        }
        let ngol_xy = [
            (4224.0, 5440.0),
            (1920.0, 2752.0),
            (-1856.0, -2944.0),
            (-4160.0, -6080.0),
            (-4288.0, 6080.0),
            (4480.0, -6656.0),
        ];
        for (idx, u) in units.iter().take(6).enumerate() {
            assert_eq!((u.x, u.y), ngol_xy[idx], "矿 {idx} 坐标");
        }
        // 'ngme'×2（64,-1472）/(-192,1280) owner=15。
        assert_eq!(units[6].unit_id, 0x6e67_6d65, "'ngme' 1");
        assert_eq!(
            (units[6].x, units[6].y, units[6].owner),
            (64.0, -1472.0, 15)
        );
        assert_eq!(units[7].unit_id, 0x6e67_6d65, "'ngme' 2");
        assert_eq!(
            (units[7].x, units[7].y, units[7].owner),
            (-192.0, 1280.0, 15)
        );
        // 尾单位（敌对节末 'ngns'——W2 线D 实测）。
        let last = units[74];
        assert_eq!(
            (last.unit_id, last.owner),
            (0x6e67_6e73, 12),
            "'ngns' 敌对末"
        );
        assert_eq!(
            (last.x, last.y, last.face),
            (3801.4, -1709.1, 275.565),
            "尾单位钉值（f32 原值）"
        );
        // owner 分布：被动 15×8（6 矿+2 ngme）+敌对 12×67。
        assert_eq!(units.iter().filter(|u| u.owner == 15).count(), 8);
        assert_eq!(units.iter().filter(|u| u.owner == 12).count(), 67);
        assert_store_matches_units(core);
        // doo oracle：77 记录=2 sloc+75 单位——同图同值（机械对拍）。
        let doo = {
            let mut map = MapArchive::open(&tmp).expect("doo 侧开档");
            let bytes = map.read(b"war3mapUnits.doo").expect("units.doo 在档");
            parse_units_doo_file(&bytes).expect("doo 解析")
        };
        assert_eq!(doo.records.len(), 77, "头计数 77（2 sloc+75 单位）");
        assert_doo_oracle(&tmp, "plunder", core, 0.1, 75);
        drop(core);
        let _ = std::fs::remove_file(&tmp);
    }
}

// ===== 3) 第三图 main 完成面（NewSoundEnvironment 记录面补齐后） =====

#[test]
fn lost_temple_main_completes_with_sound_environment_record() {
    let tmp = melee_path(MELEE_MAPS[2].0, MELEE_MAPS[2].1, "temple");
    let (mut chain, main_outcome) = melee_chain_after_main(&tmp, "temple");
    // E-0269 §7 记录面消费：NewSoundEnvironment 0x6f1f15b0=两调用薄包装
    // （串访问+声音环境施加域），无门无返回——臂落码后 main 全链完成码 1。
    match main_outcome {
        Ok(vm) => assert_eq!(vm.code, 1, "Lost Temple main 完成码 1"),
        other => panic!("Lost Temple main 应完成（记录面已补）：{other:?}"),
    }
    // 记录面：环境串 id 解析回 "Default"（LT main call[2] 实参——E-0269 §7
    // 探针 §③）；不产声音句柄（Create* 族另面）。
    let symbols = chain.script_symbols().expect("symtab 在档").to_vec();
    let exec = chain.script_exec_mut().expect("车道在场");
    let env = exec
        .core
        .sound_environment()
        .expect("NewSoundEnvironment 记录面在场");
    assert_eq!(
        exec.string_text(&symbols, env).as_deref(),
        Some("Default"),
        "环境串文本"
    );
    // 记录面零副作用：再调一次不改变声音对象集（SetAmbient 链已建记录）。
    let before = exec.core.sounds().len();
    assert!(before > 0, "LT main 声音创建面在档");
    exec.core
        .try_call("NewSoundEnvironment", &[i(env)])
        .expect("记录臂在档");
    assert_eq!(exec.core.sounds().len(), before, "环境设置不产声音对象");
    let core = &exec.core;
    // 世界成型：doo 113 记录=4 sloc+109 单位→CreateAllUnits 109+StartingUnits
    // 双槽 12=121（与 Booty 59+12/Plunder 75+12 同口径）。
    assert_eq!(core.world_unit_count(), 121);
    assert_eq!(core.world_store().len(), 121);
    let doo = {
        let mut map = MapArchive::open(&tmp).expect("doo 侧开档");
        let bytes = map.read(b"war3mapUnits.doo").expect("units.doo 在档");
        parse_units_doo_file(&bytes).expect("doo 解析")
    };
    assert_eq!(doo.records.len(), 113, "头计数 113（4 sloc+109 单位）");
    assert_doo_oracle(&tmp, "temple", core, 0.1, 109);
    drop(core);
    let _ = std::fs::remove_file(&tmp);
}

// ===== 4) 零注入自然入口面（会话域供给缺口如实钉住） =====

/// `inject=false`＝正式入口自然供给：slot state/race/version 全走宿主
/// 初值（slot_states miss→0 EMPTY、races miss→0、version=None→引擎静态
/// -1）。MeleeStartingUnits 的 PLAYING 门因此不命中——三 melee 图均只落
/// CreateAllUnits 部分（59/75/109）。此面**不是通过**：它机械钉住
/// “会话域写方未取”缺口（E-0245 未决④=slot state 写方；race +0x260
/// 写方 FUN_6f1c7fe0=E-0209 域；版本运行期写方未取），供取证窗补证；
/// 注入面（上三方测试）与之分别验收，互不替代。
#[test]
fn natural_entry_without_session_injection_stops_at_slot_state_gap() {
    let tmp = melee_path(MELEE_MAPS[0].0, MELEE_MAPS[0].1, "booty_natural");
    let (mut chain, main_outcome) = melee_chain_after_main_with(&tmp, "booty_natural", false);
    match main_outcome {
        Ok(vm) => assert_eq!(
            vm.code, 1,
            "main 完成（停点面=StartingUnits 槽门不命中，非错误）"
        ),
        other => panic!("自然入口 main 应完成：{other:?}"),
    }
    let core = &chain.script_exec_mut().expect("车道在场").core;
    // 59=war3map.j CreateAllUnits 全量；12 起始单位缺席（双槽 EMPTY）。
    assert_eq!(core.world_unit_count(), 59, "自然面=CreateAllUnits 59");
    assert_eq!(core.world_store().len(), 59);
    let slots: Vec<i32> = (0..2)
        .map(|s| core.map_host().slot_states.get(&s).copied().unwrap_or(0))
        .collect();
    assert_eq!(slots, vec![0, 0], "slot state 未供给（EMPTY）");
    assert_eq!(
        core.map_host().races.get(&0).copied().unwrap_or(0),
        0,
        "race 未供给（对象初值 0，非 GetPlayerRace 解析失败缺省 1）"
    );
    assert_eq!(core.map_host().version, None, "版本未供给（引擎静态 -1）");
    assert_store_matches_units(core);
    assert_doo_oracle(&tmp, "booty_natural", core, 0.05, 59);
    drop(core);
    let _ = std::fs::remove_file(&tmp);
}
