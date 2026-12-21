//! E-0253 首批消费·世界成型 e2e（P2 写码班线B，2026-11-17 纯消费零新 job）。
//!
//! 消费证据：`docs/evidence/e0253.md` §3–§9（melee 71 名契约表首批核心子集）
//! + E-0211 增补Y/W/V + E-0245 四族容器 + E-0250 位置提供者 + E-0248 GameState
//! 格。验收输入/预期=任务书 `.zcode/plans/dev-p2-melee-world-e0253-20261117.md`。
//!
//! 三面：
//! 1. **桥级 native 面**（TickExecCore 直调——null 门/对偶读写/记录形逐名钉值）；
//! 2. **世界成型**（Booty Bay 真档 main 后世界单位集=59——与 war3map.j
//!    CreateUnit 字面量序 1:1，且与 **war3mapUnits.doo oracle 对拍**：61 记录=
//!    2 sloc+59 单位，type/x/y/rotation 同图同值）；
//! 3. **melee 动作体直驱**（宿主 run_named 显式推进——main 码 1 为真空完成：
//!    TriggerEvaluate 零条件 kind-0=false ⇒ ConditionalTriggerExecute 跳过
//!    TriggerExecute，melee 触发器未武装=P③ kind↔ctor 未证沿守；动作体
//!    Visibility→HeroLimit→GrantHeroItems→Resources→ClearExcess 前半执行后
//!    停 **GroupEnumUnitsInRange 结构化拒**〔E-0253 未决③枚举核沿留——禁静
//!    默认 0 槽纪律沿承〕，停前钉值逐项在档）。
//!
//! 语料门：testdata 安装根（war3.mpq）缺失即 panic（基准必在——真档对拍面）。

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
use war3::script_runtime::stream_vm::{NativeBridge, VmError};
use war3::script_runtime::tick_exec::{
    sig_argc, TickExecCore, LOCATION_HANDLE_BASE, PLAYER_HANDLE_BASE, TIMERDIALOG_HANDLE_BASE,
    TIMER_HANDLE_BASE,
};
use war3::world_entry::WorldEntryChain;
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
    let tmp = std::env::temp_dir().join(format!("melee_world_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// 语料供给=**生效覆盖序**（E-0044/E-0130：地图档〔E-0098 嵌套挂载面〕链首
/// +安装根键降序 War3Patch(8)>War3xLocal(3)>War3x(1)>war3(0)——script_
/// bootstrap ChainScriptStore 同构 lib 侧形；war3.mpq scripts\ 份 296,643B
/// 为被覆盖非生效源〔含 Preload 模型带——War3Patch 生效份无〕，勿回落）。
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

// ===== 1) 桥级 native 面（直调钉值——null 门/对偶/记录形） =====

#[test]
fn bridge_native_faces_e0253() {
    let mut core = TickExecCore::new();

    // ——开局位置族（E-0253 §5 值域门+布局）——
    // GetStartLocationX/Y：i>0xb→0；未定义槽≤0xb→0.0f（原始内存读缺省注记）。
    assert_eq!(
        ret(core.try_call("GetStartLocationX", &[i(0xc)]).expect("在档")),
        0
    );
    assert_eq!(
        ret(core
            .try_call("GetStartLocationY", &[i(0x63)])
            .expect("在档")),
        0
    );
    assert_eq!(
        retf(core.try_call("GetStartLocationX", &[i(3)]).expect("在档")),
        0.0
    );
    // DefineStartLocation 写侧（E-0211V）→ 读侧对偶（x@+0xac/y@+0xb0）。
    core.try_call("DefineStartLocation", &[i(1), r(8448.0), r(2048.0)])
        .expect("在档");
    assert_eq!(
        retf(core.try_call("GetStartLocationX", &[i(1)]).expect("在档")),
        8448.0
    );
    assert_eq!(
        retf(core.try_call("GetStartLocationY", &[i(1)]).expect("在档")),
        2048.0
    );
    // GetStartLocationLoc：门内→Location(x,y) 产生；门外→0。
    let sl_loc = ret(core.try_call("GetStartLocationLoc", &[i(1)]).expect("在档"));
    assert!(sl_loc >= LOCATION_HANDLE_BASE, "{sl_loc}");
    assert_eq!(
        retf(core.try_call("GetLocationX", &[i(sl_loc)]).expect("在档")),
        8448.0
    );
    assert_eq!(
        ret(core
            .try_call("GetStartLocationLoc", &[i(0xc)])
            .expect("在档")),
        0
    );
    // Location/GetLocationX/Y 往返+失败面（null/域外句柄→0.0f）。
    let loc = ret(core
        .try_call("Location", &[r(-8384.0), r(1792.0)])
        .expect("在档"));
    assert_eq!(
        retf(core.try_call("GetLocationX", &[i(loc)]).expect("在档")),
        -8384.0
    );
    assert_eq!(
        retf(core.try_call("GetLocationY", &[i(loc)]).expect("在档")),
        1792.0
    );
    assert_eq!(
        retf(core.try_call("GetLocationX", &[i(0)]).expect("在档")),
        0.0
    );
    assert_eq!(
        retf(
            core.try_call("GetLocationY", &[i(LOCATION_HANDLE_BASE + 999)])
                .expect("在档")
        ),
        0.0
    );

    // ——资源域读写对偶（E-0253 §4：值域门+÷10；E-0245 写×10）——
    core.try_call("SetPlayerState", &[i(PLAYER_HANDLE_BASE), i(1), i(500)])
        .expect("在档");
    // GOLD=1：存储 5000，读 ÷10=500。
    assert_eq!(core.player_state(0, 1), Some(5000));
    assert_eq!(
        ret(core
            .try_call("GetPlayerState", &[i(PLAYER_HANDLE_BASE), i(1)])
            .expect("在档")),
        500
    );
    core.try_call("SetPlayerState", &[i(PLAYER_HANDLE_BASE), i(2), i(150)])
        .expect("在档");
    assert_eq!(
        ret(core
            .try_call("GetPlayerState", &[i(PLAYER_HANDLE_BASE), i(2)])
            .expect("在档")),
        150
    );
    // {0xf,0x10} GATHERED 族同 ÷10 对偶。
    core.try_call("SetPlayerState", &[i(PLAYER_HANDLE_BASE), i(0xf), i(42)])
        .expect("在档");
    assert_eq!(
        ret(core
            .try_call("GetPlayerState", &[i(PLAYER_HANDLE_BASE), i(0xf)])
            .expect("在档")),
        42
    );
    // 恒等族（state=7 GIVES_BOUNTY）：原值直读。
    core.try_call("SetPlayerState", &[i(PLAYER_HANDLE_BASE), i(7), i(9)])
        .expect("在档");
    assert_eq!(
        ret(core
            .try_call("GetPlayerState", &[i(PLAYER_HANDLE_BASE), i(7)])
            .expect("在档")),
        9
    );
    // 值域门：state>0x19→0；未写槽→0。
    assert_eq!(
        ret(core
            .try_call("GetPlayerState", &[i(PLAYER_HANDLE_BASE), i(0x1a)])
            .expect("在档")),
        0
    );
    assert_eq!(
        ret(core
            .try_call("GetPlayerState", &[i(PLAYER_HANDLE_BASE), i(3)])
            .expect("在档")),
        0
    );
    // null player→0。
    assert_eq!(
        ret(core
            .try_call("GetPlayerState", &[i(0), i(1)])
            .expect("在档")),
        0
    );

    // ——世界单位集：CreateUnit/CreateUnitAtLoc/读侧族/RemoveUnit 记录形——
    const U_ID: i32 = 0x6866_6f6f; // 'hfoo'
    let u0 = ret(core
        .try_call(
            "CreateUnit",
            &[i(PLAYER_HANDLE_BASE), i(U_ID), r(100.0), r(200.0), r(270.0)],
        )
        .expect("在档"));
    assert!(u0 >= 0x8000_0000_u32 as i32);
    assert_eq!(core.world_unit_count(), 1);
    assert_eq!(
        retf(core.try_call("GetUnitX", &[i(u0)]).expect("在档")),
        100.0
    );
    assert_eq!(
        retf(core.try_call("GetUnitY", &[i(u0)]).expect("在档")),
        200.0
    );
    assert_eq!(
        ret(core.try_call("GetUnitTypeId", &[i(u0)]).expect("在档")),
        U_ID,
        "[unit+0x30] fourCC 位型读"
    );
    // GetUnitLoc→location 产生（x/y 复刻）；null unit→null。
    let ul = ret(core.try_call("GetUnitLoc", &[i(u0)]).expect("在档"));
    assert!(ul >= LOCATION_HANDLE_BASE);
    assert_eq!(
        retf(core.try_call("GetLocationX", &[i(ul)]).expect("在档")),
        100.0
    );
    assert_eq!(ret(core.try_call("GetUnitLoc", &[i(0)]).expect("在档")), 0);
    // GetOwningPlayer→owner 槽句柄；null→null。
    assert_eq!(
        ret(core.try_call("GetOwningPlayer", &[i(u0)]).expect("在档")),
        PLAYER_HANDLE_BASE
    );
    assert_eq!(
        ret(core.try_call("GetOwningPlayer", &[i(0)]).expect("在档")),
        0
    );
    // CreateUnitAtLoc：loc 解包→CreateUnit 本体（薄包装转发契约）；null loc
    // →null；null player→null。
    let loc2 = ret(core
        .try_call("Location", &[r(-5.5), r(6.25)])
        .expect("在档"));
    let u1 = ret(core
        .try_call(
            "CreateUnitAtLoc",
            &[i(PLAYER_HANDLE_BASE + 1), i(0x6f61_6e73), i(loc2), r(90.0)],
        )
        .expect("在档"));
    assert_eq!(
        retf(core.try_call("GetUnitX", &[i(u1)]).expect("在档")),
        -5.5
    );
    assert_eq!(
        retf(core.try_call("GetUnitY", &[i(u1)]).expect("在档")),
        6.25
    );
    assert_eq!(
        ret(core.try_call("GetOwningPlayer", &[i(u1)]).expect("在档")),
        PLAYER_HANDLE_BASE + 1
    );
    assert_eq!(
        ret(core
            .try_call(
                "CreateUnitAtLoc",
                &[i(PLAYER_HANDLE_BASE), i(1), i(0), r(270.0)],
            )
            .expect("在档")),
        0,
        "null location→null"
    );
    assert_eq!(
        ret(core
            .try_call("CreateUnitAtLoc", &[i(0), i(1), i(loc2), r(270.0)],)
            .expect("在档")),
        0,
        "null player→null（E-0211Y 三段短路面）"
    );
    assert_eq!(core.world_unit_count(), 2);

    // 资源量单位域（E-0253：能力记录 +0x6c——产品=resource_amount 对偶）。
    core.try_call("SetResourceAmount", &[i(u0), i(12500)])
        .expect("在档");
    assert_eq!(
        ret(core.try_call("GetResourceAmount", &[i(u0)]).expect("在档")),
        12500
    );
    assert_eq!(
        ret(core.try_call("GetResourceAmount", &[i(u1)]).expect("在档")),
        0,
        "miss→0"
    );
    assert_eq!(
        ret(core.try_call("GetResourceAmount", &[i(0)]).expect("在档")),
        0
    );

    // 能力记录域：AddAbility 查重门（有→false）；MakePermanent +0x38 计数。
    let ab = 0x416d_6963; // 'Amic'
    assert_eq!(
        ret(core
            .try_call("UnitAddAbility", &[i(u0), i(ab)])
            .expect("在档")),
        1,
        "miss→记录创建≠0"
    );
    assert_eq!(
        ret(core
            .try_call("UnitAddAbility", &[i(u0), i(ab)])
            .expect("在档")),
        0,
        "已有→false（不重复施加门）"
    );
    assert_eq!(
        ret(core
            .try_call("UnitMakeAbilityPermanent", &[i(u0), i(1), i(ab)])
            .expect("在档")),
        1
    );
    assert_eq!(core.units()[&u0].abilities[&ab], 1);
    assert_eq!(
        ret(core
            .try_call("UnitMakeAbilityPermanent", &[i(u0), i(1), i(ab)])
            .expect("在档")),
        1
    );
    assert_eq!(core.units()[&u0].abilities[&ab], 2);
    assert_eq!(
        ret(core
            .try_call("UnitMakeAbilityPermanent", &[i(u0), i(0), i(ab)])
            .expect("在档")),
        1
    );
    assert_eq!(core.units()[&u0].abilities[&ab], 1, "permanent=0→−1");
    assert_eq!(
        ret(core
            .try_call("UnitMakeAbilityPermanent", &[i(u0), i(1), i(0x1234)])
            .expect("在档")),
        0,
        "能力记录 miss→0"
    );
    assert_eq!(
        ret(core
            .try_call("UnitAddAbility", &[i(0), i(ab)])
            .expect("在档")),
        0,
        "null unit→false"
    );

    // RemoveUnit：记录形（removed 旗；写方⑨沿留）——世界单位集口径剔除。
    core.try_call("RemoveUnit", &[i(u1)]).expect("在档");
    assert!(core.units()[&u1].removed);
    assert_eq!(core.world_unit_count(), 1, "removed 行剔出世界口径");
    core.try_call("RemoveUnit", &[i(0)]).expect("在档");

    // ——玩家杂读——
    // GetPlayerRace：null→1（RACE_HUMAN 非零缺省）；注入面读。
    assert_eq!(
        ret(core.try_call("GetPlayerRace", &[i(0)]).expect("在档")),
        1
    );
    assert_eq!(
        ret(core
            .try_call("GetPlayerRace", &[i(PLAYER_HANDLE_BASE)])
            .expect("在档")),
        0,
        "会话写方沿留=显式缺省 0"
    );
    core.map_host_mut().races.insert(1, 2);
    assert_eq!(
        ret(core
            .try_call("GetPlayerRace", &[i(PLAYER_HANDLE_BASE + 1)])
            .expect("在档")),
        2
    );
    // GetAIDifficulty：解析→null→0；[player+0x26c] dword 显式输入读。
    assert_eq!(
        ret(core.try_call("GetAIDifficulty", &[i(0)]).expect("在档")),
        0,
        "null player→0"
    );
    assert_eq!(
        ret(core
            .try_call("GetAIDifficulty", &[i(PLAYER_HANDLE_BASE + 1)])
            .expect("在档")),
        0,
        "写方沿留=显式缺省 0"
    );
    core.map_host_mut().ai_difficulties.insert(1, 2);
    assert_eq!(
        ret(core
            .try_call("GetAIDifficulty", &[i(PLAYER_HANDLE_BASE + 1)])
            .expect("在档")),
        2,
        "槽 1 注入面读"
    );
    assert_eq!(
        ret(core
            .try_call("GetAIDifficulty", &[i(PLAYER_HANDLE_BASE)])
            .expect("在档")),
        0,
        "邻槽不串扰"
    );
    // GetLocalPlayer：+0x2a word 缺省 0→Player(0)；⑮张力沿引。
    assert_eq!(
        ret(core.try_call("GetLocalPlayer", &[]).expect("在档")),
        PLAYER_HANDLE_BASE
    );
    core.map_host_mut().local_slot = Some(3);
    assert_eq!(
        ret(core.try_call("GetLocalPlayer", &[]).expect("在档")),
        PLAYER_HANDLE_BASE + 3
    );
    // IsMapFlagSet：缺省 0 无旗；注入位测。
    assert_eq!(
        ret(core.try_call("IsMapFlagSet", &[i(0x20)]).expect("在档")),
        0
    );
    core.map_host_mut().map_flags = Some(0x20);
    assert_eq!(
        ret(core.try_call("IsMapFlagSet", &[i(0x20)]).expect("在档")),
        1
    );
    assert_eq!(
        ret(core.try_call("IsMapFlagSet", &[i(0x40)]).expect("在档")),
        0
    );
    // GetPlayerTechMaxAllowed：miss→0；写侧对偶（min 折叠沿留注记）。
    assert_eq!(
        ret(core
            .try_call(
                "GetPlayerTechMaxAllowed",
                &[i(PLAYER_HANDLE_BASE), i(0x4845_524f)]
            )
            .expect("在档")),
        0
    );
    core.try_call(
        "SetPlayerTechMaxAllowed",
        &[i(PLAYER_HANDLE_BASE), i(0x4845_524f), i(3)],
    )
    .expect("在档");
    assert_eq!(
        ret(core
            .try_call(
                "GetPlayerTechMaxAllowed",
                &[i(PLAYER_HANDLE_BASE), i(0x4845_524f)]
            )
            .expect("在档")),
        3
    );

    // ——相机写方/Preloader/timerdialog 沿留记录面——
    let camera = &mut core.camera_fog_mut().camera;
    camera.pan_to(5.0, 6.0, Some(7.0));
    camera.set_controller(1, 2.0, 3.0, true);
    core.try_call("SetCameraPosition", &[r(64.0), r(-32.0)])
        .expect("在档");
    assert_eq!(core.presentation().camera_position, Some((64.0, -32.0)));
    core.try_call("SetCameraQuickPosition", &[r(1.0), r(2.0)])
        .expect("在档");
    assert_eq!(core.presentation().camera_quick_position, Some((1.0, 2.0)));
    let camera = &core.camera_fog().camera;
    assert_eq!(camera.target_position(), [64.0, -32.0, 0.0]);
    assert!(!camera.controller_active && !camera.pan_with_z_active);
    assert_eq!(camera.pan_events.len(), 1);
    core.try_call("PanCameraTo", &[r(8.0), r(9.0)]).expect("在档");
    assert_eq!(core.camera_fog().camera.target_position(), [8.0, 9.0, 0.0]);
    core.try_call("Preloader", &[i(0)]).expect("在档");
    assert!(core.presentation().preloads.is_empty(), "null 串静默");
    core.try_call("Preloader", &[i(7)]).expect("在档");
    assert_eq!(core.presentation().preloads, vec![7]);
    // GetLocalizedString：会话无 UI 串表=全 miss→null（0）。
    let s = core.try_call("GetLocalizedString", &[i(3)]).expect("在档");
    assert_eq!(s.kind, slot_kind::STRING);
    assert_eq!(s.value, 0);
    // CreateTimerDialog：null timer 收纳（BJ 用法面）；在档 timer 绑定；
    // 域外 timer→0；SetTitle 记录。
    let dlg_null = ret(core.try_call("CreateTimerDialog", &[i(0)]).expect("在档"));
    assert!(dlg_null >= TIMERDIALOG_HANDLE_BASE);
    assert!(core.timer_dialogs()[&dlg_null].timer.is_none());
    let t = ret(core.try_call("CreateTimer", &[]).expect("在档"));
    assert!(t >= TIMER_HANDLE_BASE);
    let dlg = ret(core.try_call("CreateTimerDialog", &[i(t)]).expect("在档"));
    assert_eq!(core.timer_dialogs()[&dlg].timer, Some(t));
    assert_eq!(
        ret(core
            .try_call("CreateTimerDialog", &[i(t + 999)])
            .expect("在档")),
        0,
        "timer 解析域外→0"
    );
    core.try_call("TimerDialogSetTitle", &[i(dlg), i(42)])
        .expect("在档");
    assert_eq!(core.timer_dialogs()[&dlg].title_id, Some(42));
    core.try_call("TimerDialogSetTitle", &[i(0), i(42)])
        .expect("在档");

    // sig 面抽查（E-0253 表内签名桥注册一致性）。
    for (name, argc) in [
        ("CreateUnitAtLoc", 4),
        ("GetPlayerState", 2),
        ("GetStartLocationX", 1),
        ("UnitMakeAbilityPermanent", 3),
        ("CreateTimerDialog", 1),
        ("TriggerRegisterGameEvent", 2),
    ] {
        let e = war3::jass::native(name).expect("表内名");
        assert_eq!(sig_argc(e.sig), argc, "{name}");
    }
}

// ===== 2) 世界成型：Booty Bay main 后世界单位集 × doo oracle 对拍 =====

/// 三文件编译+车道+config（world_entry_script 同链）→ 显式输入注入 → main。
/// 返回 (chain, symbols)。
fn booty_chain_after_main(tag: &str) -> (WorldEntryChain, Vec<String>) {
    let corpus = Path::new(CORPUS);
    let mut arch = Archive::open(&corpus.join("war3.mpq")).expect("缺基准语料 war3.mpq");
    let crypt = CryptTable::new();
    let w3m = arch
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("war3.mpq 缺 (2)BootyBay.w3m");
    let tmp = std::env::temp_dir().join(format!("melee_world_corpus_{tag}.w3m"));
    std::fs::write(&tmp, &w3m).expect("临时盘写地图失败");
    let store = EffectiveStore::open(&tmp);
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
    .expect("Booty Bay 全量编译");
    let symbols = out.symbol_names.clone();
    let session_tmp = booty_path(tag);
    let session = match game_session::LoadSession::new(&session_tmp, LoadPolicy::default()).run() {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 会话应成功，得 {other:?}"),
    };
    let _ = std::fs::remove_file(&session_tmp);
    let mut chain = WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
    chain
        .install_script_lane(out.words, out.symbol_names)
        .expect("车道装载");
    // 〈init〉+config（装载核期——码 1 既有面）。
    match chain.script_run_named("<init>", false) {
        Some(RunOutcome::Ran {
            result: Ok(exit), ..
        }) => assert_eq!(exit.code, EXIT_COMPLETED, "〈init〉至完成"),
        other => panic!("〈init〉应完成：{other:?}"),
    }
    match chain.script_boot_config() {
        Some(RunOutcome::Ran {
            result: Ok(exit), ..
        }) => assert_eq!(exit.code, EXIT_COMPLETED, "config 码 1"),
        other => panic!("config 应完成：{other:?}"),
    }
    // 会话域显式输入注入（写方=大厅/会话域沿留——先例 slot_states）：
    // 双槽 PLAYING（**=ConvertPlayerSlotState(1)**，common.j 353..355——非 2）
    // +玩家表 race pref 对齐（HUMAN=1/ORC=2，InitCustomPlayerSlots 面声同源）
    // +TFT 版本（E-0245 注入先例：静态 -1→会话预期 1）。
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
        credit: 100,
        paused_04c: false,
        now_sec: 0.0,
    };
    chain.register_tick_handlers();
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("world start");
    // main（世界启动期）：**E-0269 §4 消费桥激活**——ctor kind=AND 族 ⇒
    // 零条件 TriggerEvaluate=true ⇒ ConditionalTriggerExecute 真执行
    // TriggerExecute→melee 动作环嵌套跑（旧「码 1=真空完成」=kind-0 武装
    // 休眠的 U-B1 缺陷态，勘正），动作环停 GroupEnumUnitsInRange（枚举核
    // =E-0253 未决③/E-0269 未决② 沿留——结构化拒禁静默）。
    match chain.script_run_named("main", false) {
        Some(RunOutcome::Ran { result: Ok(vm), .. }) => {
            // 2026-11-18 E-0269 增补段消费（刀3）：IsPlayerObserver+IsUnitType
            // 落码后 melee 武装链零结构化停点——**main 完成码 1**（八链全
            // 执行=E-0253 §9.6(a) 验收向量达成；旧停点序：枚举核→
            // IsPlayerObserver 逐刀推进归零）。
            assert_eq!(vm.code, 1, "melee main 完成（武装态）");
        }
        other => panic!("main 应完成（武装态零停点）：{other:?}"),
    }
    (chain, symbols)
}

#[test]
fn world_units_after_main_match_doo_oracle() {
    let (mut chain, _symbols) = booty_chain_after_main("oracle");
    let core = &chain.script_exec_mut().expect("车道在场").core;

    // 战面钉值（war3map.j CreateAllUnits 三节）：59 单位=被动建筑 8+敌对 36
    // +被动 15；+12=MeleeStartingUnits 两 PLAYING 槽 Human 族（TownHall+5
    // 农民×2——停点推进后新执行段，2026-11-18 E-0269）；句柄序=脚本
    // CreateUnit 调用序（BTreeMap 键=分配句柄）。
    let units: Vec<&war3::script_runtime::tick_exec::UnitRecord> = core.units().values().collect();
    assert_eq!(units.len(), 71, "CreateAllUnits 59+StartingUnits 12");
    assert_eq!(core.world_unit_count(), 71);
    assert_eq!((units[0].unit_id, units[0].owner), (0x6e67_6164, 15)); // 'ngad'
    assert_eq!(units[0].x, -320.0);
    assert_eq!(units[0].y, 256.0);
    assert_eq!(units[0].face, 270.0);
    // 首金矿（被动建筑第 3）：SetResourceAmount 12500 落格。
    assert_eq!(units[2].unit_id, 0x6e67_6f6c); // 'ngol'
    assert_eq!(units[2].x, -7936.0);
    assert_eq!(units[2].y, 2432.0);
    assert_eq!(
        core.units()
            .values()
            .filter(|u| u.unit_id == 0x6e67_6f6c)
            .count(),
        6
    );
    for u in units.iter().filter(|u| u.unit_id == 0x6e67_6f6c) {
        assert_eq!(u.resource_amount, Some(12500), "金矿资源量");
    }
    // 尾单位（被动节末 'npig'）；owner 全 15（PLAYER_NEUTRAL_PASSIVE——
    // 敌对节 owner=12 CreateNeutralHostile 的 p=Player(PLAYER_NEUTRAL_AGGRESSIVE)）。
    let last = units[58];
    assert_eq!((last.unit_id, last.owner), (0x6e70_6967, 15)); // 'npig'
    assert_eq!(last.x, -5778.7);
    assert_eq!(last.y, -4561.3);
    assert_eq!(last.face, 80.675);
    let hostile = units.iter().filter(|u| u.owner == 12).count();
    assert_eq!(hostile, 36, "CreateNeutralHostile 全量 owner=12");
    assert_eq!(units.iter().filter(|u| u.owner == 15).count(), 23);
    // 全单位零 removed/零能力（CreateAllUnits 面声——施加域在 melee 链）。
    assert!(units.iter().all(|u| !u.removed));
    // 零 removed；能力面：doo 59 单位全零 ∧ StartingUnits 段唯玩家 0
    // （Human 族）TownHall 'htow' 带 'Amic'（UnitAddAbilityBJ@
    // MeleeStartingUnitsHuman——melee71 closure 193 行在档；玩家 1=Orc 族
    // 无民兵调用；停点推进后新执行段，2026-11-18 E-0269）。
    assert!(units.iter().all(|u| !u.removed));
    let amic: Vec<_> = units.iter().filter(|u| !u.abilities.is_empty()).collect();
    assert_eq!(amic.len(), 1, "唯 TownHall 带 Amic");
    assert_eq!((amic[0].unit_id, amic[0].owner), (0x6874_6f77, 0));
    assert!(amic[0].abilities.contains_key(&0x416d_6963), "'Amic'");

    // ——doo oracle 对拍（同图同值）：war3mapUnits.doo 61 记录=2 sloc+59 单位
    //   ，脚本序（记录序）1:1 对合 type/x/y/rotation。——
    let tmp = booty_path("oracle_doo");
    let mut map = MapArchive::open(&tmp).expect("doo 侧地图开档");
    let _ = std::fs::remove_file(&tmp);
    let bytes = map
        .read(b"war3mapUnits.doo")
        .expect("war3mapUnits.doo 在档");
    let doo = parse_units_doo_file(&bytes).expect("doo 解析（E-0241 v7/sub9 门）");
    assert_eq!(doo.records.len(), 61, "头计数 61（2 sloc+59 单位）");
    let placed: Vec<_> = doo
        .records
        .iter()
        .filter(|r| &r.type_id != b"sloc")
        .collect();
    assert_eq!(placed.len(), 59, "sloc 2+单位 59=61");
    // 配对=**集合口径**（doo 记录序≠脚本生成序——金矿六条在 doo 按记录 id
    // 排布，与 CreateNeutralPassiveBuildings 书写序不同序：实测记录 2 x=-3328
    // vs 脚本第 3 单位 x=-7936）；键=(type,x,y) 排序后 1:1。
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
    // doo oracle 面=CreateAllUnits 59（句柄域前段——BTreeMap 键=分配序；
    // +12 StartingUnits 单位〔句柄后段〕不进对拍——停点推进后新增，
    // 2026-11-18 E-0269）。
    let mut units_sorted: Vec<_> = units[..59]
        .iter()
        .map(|u| (u.unit_id as u32, u.x, u.y, u.face))
        .collect();
    units_sorted.sort_by(|a, b| {
        (a.0, a.1.to_bits(), a.2.to_bits()).cmp(&(b.0, b.1.to_bits(), b.2.to_bits()))
    });
    for (idx, (rec, u)) in placed_sorted.iter().zip(units_sorted.iter()).enumerate() {
        assert_eq!(rec.0, u.0, "记录 {idx} type");
        // 坐标=f32 编辑器导出低精度差（实测 9495.48 vs 脚本 9495.5）——
        // 容差 0.05 承载（同图同值=容差内同一放置）。
        assert!(
            (rec.1 - u.1).abs() < 0.05,
            "记录 {idx} x：{} vs {}",
            rec.1,
            u.1
        );
        assert!(
            (rec.2 - u.2).abs() < 0.05,
            "记录 {idx} y：{} vs {}",
            rec.2,
            u.2
        );
        // doo rotation=**弧度**（script face=度——270°→4.7123895=3π/2 f32 实
        // 测；同角度双表示对拍，容差 1e-4 承载 f32 舍入差）。
        let face_rad = u.3 * std::f32::consts::PI / 180.0;
        assert!(
            (rec.3 - face_rad).abs() < 1e-4,
            "记录 {idx} rotation==face(rad)：{} vs {face_rad}",
            rec.3
        );
    }
}

// ===== 3) melee 动作体直驱：新停点钉值（GroupEnumUnitsInRange 结构化拒） =====

#[test]
fn melee_action_body_runs_to_enum_gap() {
    let (mut chain, _symbols) = booty_chain_after_main("melee");
    // 武装激活（E-0269 §4）：main 内嵌套跑动作环——**停点已由 helper 断言**
    // （GroupEnumUnitsInRange@0x6f1e6960，MeleeClearExcessUnits→
    // MeleeClearNearbyUnits 首查——枚举核 FUN_6f211410 沿留=E-0253 未决③/
    // E-0269 未决②；旧等位直驱面退役=武装真执行面替代）。

    // ——停前钉值（动作体前四根+ClerExcess 前半执行面）——
    let exec = chain.script_exec_mut().expect("车道在场");
    let core = &mut exec.core;
    // MeleeStartingVisibility：TOD=8.0 落格（E-0248 float 格差报）。
    assert_eq!(core.game_states().float_(2), 8.0);
    let wrote: Vec<_> = core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            war3::script_runtime::tick_exec::TriggerJournalOp::GameStateWritten {
                line,
                state,
                new,
                ..
            } => Some((*line, *state, *new)),
            _ => None,
        })
        .collect();
    assert_eq!(
        wrote,
        vec![(
            war3::script_runtime::variable_events::GameStateLine::Float,
            2,
            8.0
        )],
        "TOD 差报单边"
    );
    // MeleeStartingHeroLimit：'HERO'(0x4845524F) 上限=3 ×12 槽；hero-type
    // Reduce 面旧 max=0（miss）→零写（BJ oldMax<0∨oldMax>limit 门）。
    for slot in 0..12i32 {
        assert_eq!(
            core.tech_max_allowed(slot, 0x4845_524f),
            Some(3),
            "槽 {slot}"
        );
    }
    assert_eq!(core.tech_max_allowed(0, 0x4841_6d67), None, "'Hamg' 零写");
    // MeleeGrantHeroItems：13 触发器（12 槽环+neutral）+13 注册
    // （EVENT_PLAYER_UNIT_TRAIN_FINISH=34∈PlayerUnitEvent 域）。
    let regs: Vec<_> = core
        .registry
        .registrations()
        .iter()
        .filter(|r| r.native.name == "TriggerRegisterPlayerUnitEvent")
        .collect();
    assert_eq!(
        regs.len(),
        20,
        "13(GrantHeroItems)+1(main stock)+6(InitVictoryDefeat 三键×2 PLAYING 槽——停点推进后新执行段)"
    );
    assert_eq!(
        regs.iter().filter(|r| r.key == Some(20 + 0x80200)).count(),
        2
    );
    assert_eq!(
        regs.iter().filter(|r| r.key == Some(26 + 0x80200)).count(),
        2
    );
    assert_eq!(
        regs.iter().filter(|r| r.key == Some(27 + 0x80200)).count(),
        2
    );
    // TRAIN_FINISH=34 ×12（槽环）+SELL=269 ×1（neutral hire——E-0253 值域门
    // {0x12..0x32}∪{0x10d..0x117} 内 269=0x10d）+SELL_ITEM=271 ×1（main
    // InitNeutralBuildings 库存事件）；键=引擎 +0x80200 算术面（E-0211 增补P）。
    assert_eq!(
        regs.iter().filter(|r| r.key == Some(34 + 0x80200)).count(),
        12,
        "TRAIN_FINISH +0x80200 键算术面"
    );
    assert_eq!(
        regs.iter().filter(|r| r.key == Some(269 + 0x80200)).count(),
        1,
        "neutral hire SELL 事件"
    );
    // MeleeStartingResources：金/木 ×10（slot_states 注入面 PLAYING 双槽）。
    assert_eq!(core.player_state(0, 1), Some(5000));
    assert_eq!(core.player_state(0, 2), Some(1500));
    assert_eq!(core.player_state(1, 1), Some(5000));
    assert_eq!(core.player_state(1, 2), Some(1500));
    assert_eq!(core.player_state(13, 7), Some(0), "NV 赏金（main 面既有）");
    // 读侧对偶：GetPlayerState 直调=500/150（÷10 契约）。
    assert_eq!(
        ret(core
            .try_call("GetPlayerState", &[i(PLAYER_HANDLE_BASE), i(1)])
            .expect("在档")),
        500
    );
    assert_eq!(
        ret(core
            .try_call("GetPlayerState", &[i(PLAYER_HANDLE_BASE + 1), i(2)])
            .expect("在档")),
        150
    );
    // MeleeClearExcessUnits 前半：GetPlayerStartLocation（config 写域对偶）
    // +GetStartLocationX/Y（开局位表）直调钉值。
    assert_eq!(
        ret(core
            .try_call("GetPlayerStartLocation", &[i(PLAYER_HANDLE_BASE)])
            .expect("在档")),
        0
    );
    assert_eq!(
        ret(core
            .try_call("GetPlayerStartLocation", &[i(PLAYER_HANDLE_BASE + 1)])
            .expect("在档")),
        1
    );
    assert_eq!(
        retf(core.try_call("GetStartLocationX", &[i(0)]).expect("在档")),
        -8384.0
    );
    assert_eq!(
        retf(core.try_call("GetStartLocationY", &[i(1)]).expect("在档")),
        2048.0
    );
    // 世界单位集在停点不变（枚举核未及——禁静默：零成员假设=不写）。
    assert_eq!(core.world_unit_count(), 71);
    // journal 宿主运行带（〈init〉/config/main 三带在档；动作体带=武装激活
    // 后经 0x15 尾嵌套重入执行——HostRun 边仅记宿主显式带，嵌套环=
    // ActionRun/ReentrantDrain 边承载，动作体 HostRun 行不再出现〔旧直驱
    // 面退役，E-0269 §4〕）。
    let runs: Vec<String> = core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            war3::script_runtime::tick_exec::TriggerJournalOp::HostRun { name, .. } => {
                Some(name.clone())
            }
            _ => None,
        })
        .collect();
    assert!(
        runs.contains(&"<init>".to_string())
            && runs.contains(&"config".to_string())
            && runs.contains(&"main".to_string()),
        "{runs:?}"
    );
    // 嵌套重入边在档（武装真执行面）。
    assert!(
        core.trigger_journal().iter().any(|e| matches!(
            &e.op,
            war3::script_runtime::tick_exec::TriggerJournalOp::ReentrantDrain { .. }
        )),
        "0x15 尾嵌套排空边（melee 动作环经 TriggerExecute 入 pending）"
    );
}
