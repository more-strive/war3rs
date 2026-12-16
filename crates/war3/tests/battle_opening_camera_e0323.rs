//! 开局镜头接通验收（E-0323 增补 OPENING-A 消费，battle R419；纯消费零 REA job、
//! 零 War3.exe 启动/attach）。
//!
//! 覆盖（OPENING-A 逐阶段验收向量的「SetCameraBounds」「初始目标」两行）：
//! - `SetCameraBounds` 折叠核（E-0213 `FUN_6f345420` 四角变换+min/max 折叠，
//!   E-0211v `FUN_6f347ae0`/`FUN_6f347b80` 变换链定谳）：
//!   - 缺省 rotation=90° → 恒等变换 → DotA v6.83d main 唯一一处
//!     `SetCameraBounds(-7552,-7936,7552,7424,…)` 折叠为四界原值；
//!   - rotation=0°（a=π/2）→ 手工期望折叠（变换轴互换）；
//!   - native 臂：记录面保持＋`apply_bounds_corners` 施加＋`GetCameraBound*`
//!     折叠域读（W-⑤ 缺省 0.0 → 折叠值）。
//! - DotA 真图端到端（语料门，`game_client_dota_entry_e0211` 同 harness）：
//!   config 起点→`initialize_camera_from_player_start` 目标 (-6990,6840,0)→
//!   main 的 `SetCameraBounds` 折叠入边界→目标不被 main 扰动→界内钳制零扰动。
//!
//! 语料门：testdata 安装根（Game.dll+四 MPQ）或 DotA 缺失即 skip（带原因行）。
//! 单独验收时设置 WAR3_REQUIRE_DOTA_CORPUS=1，缺少任一文件必须失败。

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use script_bootstrap::{
    install_and_boot_config, load_and_compile_unit, run_main_at_world_start, ChainScriptStore,
    MainOutcome,
};
use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_entry::{ChainPhase, WorldEntryChain};
use war3::world_runtime::camera_fog::camera::{CameraBoundary, CameraState};
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// DotA 语料身份门（与 `tests/game_client_dota_entry_e0211.rs` 同集）。
const DOTA_SHA256: [&str; 2] = [
    "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c",
    "326d7ea8fb2bf20bd540259ebc3e80d398cf1be79fe1827691927c9008107495",
];

/// DotA main 唯一一处 SetCameraBounds 的八参（OPENING-A 摘要 L31；四 margin
/// 默认 0 → 两角重复式折叠同值）。
const DOTA_BOUNDS_ARGS: [f32; 8] = [
    -7552.0, -7936.0, 7552.0, 7424.0, -7552.0, 7424.0, 7552.0, -7936.0,
];

/// 折叠期望（缺省 rotation=90°→恒等变换）：+0x4d0=min_x/-7552、+0x4d8=max_x/
/// 7552、+0x4cc=min_y/-7936、+0x4d4=max_y/7424。
const DOTA_BOUNDS_EXPECTED: CameraBoundary = CameraBoundary {
    x_min: -7552.0,
    x_max: 7552.0,
    y_min: -7936.0,
    y_max: 7424.0,
};

fn missing_corpus(root: &Path, map: &Path) -> Option<PathBuf> {
    [
        "Game.dll",
        "war3.mpq",
        "War3x.mpq",
        "War3xLocal.mpq",
        "War3Patch.mpq",
    ]
    .iter()
    .map(|name| root.join(name))
    .chain(std::iter::once(map.to_owned()))
    .find(|path| !path.is_file())
}

fn dota_path() -> PathBuf {
    Path::new(CORPUS).join("../DotA v6.83d.w3x")
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len());
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn sr(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

fn assert_fold(state: &CameraState, expected: CameraBoundary, ctx: &str) {
    let b = state
        .boundary
        .unwrap_or_else(|| panic!("{ctx}: 边界应已折叠"));
    assert_eq!(b.x_min, expected.x_min, "{ctx}: x_min(+0x4d0)");
    assert_eq!(b.x_max, expected.x_max, "{ctx}: x_max(+0x4d8)");
    assert_eq!(b.y_min, expected.y_min, "{ctx}: y_min(+0x4cc)");
    assert_eq!(b.y_max, expected.y_max, "{ctx}: y_max(+0x4d4)");
}

/// 折叠核·恒等旋转（缺省 90°→a=0）：DotA 八参→四界原值（OPENING-A「四角
/// margin 默认 0 时即 -7552/-7936/7552/7424」）。
#[test]
fn bounds_fold_identity_rotation_dota_corners() {
    let mut cam = CameraState::new();
    assert_eq!(
        cam.fields[5],
        std::f32::consts::FRAC_PI_2,
        "缺省 ROTATION=90°"
    );
    assert!(cam.boundary.is_none(), "缺省无边界");
    cam.apply_bounds_corners(DOTA_BOUNDS_ARGS);
    assert_fold(&cam, DOTA_BOUNDS_EXPECTED, "恒等旋转折叠");
}

/// 折叠核·非缺省旋转（rotation=0°→a=FRAC_PI_2）：u≈−y、v≈x →
/// x∈[≈−7424,≈7936]、y∈[≈−7552,≈7552]（变换轴互换）。容差断言＝f32
/// `FRAC_PI_2` 略大于真 π/2（δ=4.37e-8）→ cos(a)≈−δ 非精确 0，逐角引入
/// |x|·δ≈3.3e-4 微差（f32 ulp 0.00049 域内）——引擎执行级同带此微差；
/// 本用例锁「折叠随旋转换轴」语义，非三角位级（位级=执行台沿留）。
#[test]
fn bounds_fold_zero_rotation_hand_computed() {
    let mut cam = CameraState::new();
    cam.fields[5] = 0.0;
    cam.apply_bounds_corners(DOTA_BOUNDS_ARGS);
    let b = cam.boundary.expect("折叠");
    assert!(
        (b.x_min - (-7424.0)).abs() < 0.001,
        "x_min≈−y 最小值 −7424（得 {}）",
        b.x_min
    );
    assert!(
        (b.x_max - 7936.0).abs() < 0.001,
        "x_max≈−y 最大值 7936（得 {}）",
        b.x_max
    );
    assert!(
        (b.y_min - (-7552.0)).abs() < 0.001,
        "y_min≈x 最小值 −7552（得 {}）",
        b.y_min
    );
    assert!(
        (b.y_max - 7552.0).abs() < 0.001,
        "y_max≈x 最大值 7552（得 {}）",
        b.y_max
    );
    // 与恒等折叠（x∈[−7552,7552]、y∈[−7936,7424]）明确不同＝折叠随旋转换轴。
    assert_ne!(b.x_min, DOTA_BOUNDS_EXPECTED.x_min);
    assert_ne!(b.y_min, DOTA_BOUNDS_EXPECTED.y_min);
}

/// native 臂：`SetCameraBounds` 记录面保持＋折叠施加＋`GetCameraBound*` 折叠
/// 域读（W-⑤ 显式输入优先；缺席→边界折叠；再缺席→0.0）。
#[test]
fn set_camera_bounds_native_applies_fold_and_getters() {
    let mut core = TickExecCore::new();
    // 折叠前：显式输入缺席→0.0（W-⑤ ctor 初值未证缺省维持）。
    let min_x = core.try_call("GetCameraBoundMinX", &[]);
    assert!(min_x.is_ok(), "GetCameraBoundMinX 可调");
    // DotA main 形调用（八参 real）。
    let args: Vec<Slot> = DOTA_BOUNDS_ARGS.iter().map(|&v| sr(v)).collect();
    core.try_call("SetCameraBounds", &args)
        .expect("SetCameraBounds 可调");
    // 记录面保持（呈现域消费不变）。
    assert_eq!(
        core.presentation().camera_bounds,
        Some(DOTA_BOUNDS_ARGS),
        "呈现域记录面保持"
    );
    // 折叠施加（相机边界四界）。
    assert_fold(
        &core.camera_fog().camera,
        DOTA_BOUNDS_EXPECTED,
        "native 折叠",
    );
    // GetCameraBound* 折叠域读：MinY=+0x4cc/MinX=+0x4d0/MaxY=+0x4d4/MaxX=+0x4d8。
    let read = |core: &mut TickExecCore, name: &str| -> f32 {
        f32::from_bits(core.try_call(name, &[]).expect(name).value as u32)
    };
    assert_eq!(read(&mut core, "GetCameraBoundMinY"), -7936.0, "+0x4cc");
    assert_eq!(read(&mut core, "GetCameraBoundMinX"), -7552.0, "+0x4d0");
    assert_eq!(read(&mut core, "GetCameraBoundMaxY"), 7424.0, "+0x4d4");
    assert_eq!(read(&mut core, "GetCameraBoundMaxX"), 7552.0, "+0x4d8");
}

/// 组合根 `ClientHost` 同形（`game_client_dota_entry_e0211` 同件）：全门放行。
struct LaneGateHost {
    jass: bool,
}

impl WorldStartHost for LaneGateHost {
    fn gate_flag(&mut self) -> bool {
        true
    }
    fn world_init(&mut self) -> bool {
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
        self.jass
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

/// DotA 真图端到端（OPENING-A「初始目标」「SetCameraBounds」两行的真图闭合）：
/// config 起点→相机目标 (-6990,6840,0)→main 的 SetCameraBounds 折叠→目标不被
/// main 扰动→界内钳制零扰动。
#[test]
fn dota_entry_applies_bounds_and_start_target() {
    let path = dota_path();
    if let Some(missing) = missing_corpus(Path::new(CORPUS), &path) {
        assert!(
            std::env::var_os("WAR3_REQUIRE_DOTA_CORPUS").as_deref() != Some("1".as_ref()),
            "严格验收缺少语料：{}",
            missing.display()
        );
        eprintln!("SKIP_ENV 缺少语料：{}", missing.display());
        return;
    }
    let blob = std::fs::read(&path).expect("读 DotA 语料");
    let got = hex(&common::sha256(&blob));
    assert!(
        DOTA_SHA256.contains(&got.as_str()),
        "DotA 语料身份漂移：{got}"
    );

    let policy = LoadPolicy {
        base_files: &["war3map.w3i"],
    };
    let session = match LoadSession::new(&path, policy).run() {
        StartOutcome::Started(s) => s,
        other => panic!("DotA 最小装载策略应起会话，得 {other:?}"),
    };
    let slots = NonZeroUsize::new(10).expect("槽数");
    let mut chain = WorldEntryChain::new(session, slots, 1);

    // 装载核期：三文件单元→车道→config（config 写十起点 Define+Force）。
    let map_str = path.to_str().expect("路径 UTF-8").to_string();
    let store = ChainScriptStore::open(Path::new(CORPUS), &path).expect("脚本档链开档");
    let unit = load_and_compile_unit(&store, &map_str, true).expect("DotA 三文件单元");
    let report = install_and_boot_config(&mut chain, unit).expect("config@装载核应完成");
    assert_eq!(report.exit_code, 1, "config 完成码==1");

    // 世界启动编排终门。
    let mut host = LaneGateHost {
        jass: chain.script_lane_installed(),
    };
    chain.register_tick_handlers();
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("生效门取车道——DotA 应过世界启动编排终门");
    assert_eq!(chain.chain_phase(), ChainPhase::WorldInitialized);

    // 开局镜头目标写站（world_build 站序同形：main 之前）。
    assert!(
        chain.initialize_camera_from_player_start(),
        "本地槽 1 的显式起点应在档（Define+Force 齐备）"
    );
    let cam = chain.camera_state().expect("车道在场");
    assert_eq!(
        cam.target_pos,
        [-6990.0, 6840.0, 0.0],
        "初始目标=起点 (-6990,6840)（OPENING-A 事实 A.5；FUN_6f3463b0 不钳制不调 Bounds）"
    );

    // main（世界启动期）：SetCameraBounds 唯一处折叠；目标不被 main 扰动
    // （脚本相机普查：SetCameraPosition 3 处均非 main 内联执行路径、
    // SetCameraField 0 处——OPENING-A 事实 A.8）。
    let main = run_main_at_world_start(&mut chain).expect("车道在场");
    assert!(
        matches!(main, MainOutcome::Completed { exit_code: 1, .. }),
        "DotA main 应完成：{main:?}"
    );

    // 边界折叠（main L91310 八参→恒等折叠四界）。
    let cam = chain.camera_state().expect("车道在场");
    assert_fold(cam, DOTA_BOUNDS_EXPECTED, "main SetCameraBounds 折叠");
    assert_eq!(
        cam.target_pos,
        [-6990.0, 6840.0, 0.0],
        "main 不扰动开局目标"
    );

    // 界内钳制零扰动（tick 读面＝渲染基线；ground_z headless 缺席=不采样）。
    assert_eq!(
        cam.tick_target_position(),
        [-6990.0, 6840.0, 0.0],
        "界内目标钳制零扰动"
    );

    // 呈现域记录面保持（main 的记录消费不变）。
    let exec = chain.script_exec_mut().expect("车道在场");
    assert_eq!(
        exec.core.presentation().camera_bounds,
        Some(DOTA_BOUNDS_ARGS),
        "呈现域记录面保持"
    );
}
