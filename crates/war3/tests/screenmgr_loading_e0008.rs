//! 装载屏（`1=Loading`）扩入支持面：证据检查 + 与 [`glue::ingame`] 相位机串联。
//!
//! 消费 E-ID（零新取证）：E-0102 [`events`] 屏表 `[1]`——`class=CLoading` /
//! `frame_def=Loading` / `registrations = &[]`（槽55 预载链不注册按钮，E-0064
//! 槽55 6KB 面）＋ 槽3 [`Slot3Cases::NoSwitch`]（**体在档** `0x6f2d1f00` 但无
//! switch case，非 `NotInvestigated` 占位）；E-0193（`LoadingBar` 进度链）；
//! E-0008（描述符表枚举 `1=Loading`；本测对合真档）。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::cframe::DefNode;
use war3::glue::events::{self, Slot3Cases};
use war3::glue::screenmgr::{self, BuildError, GlueMgr};
use war3::glue::{ingame, Screens};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn live_game_dll() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    data
}

/// 装载屏根 def（屏根由工厂建，子树空——装载屏无静态子帧面）。
fn empty_defs() -> DefNode {
    DefNode {
        fdf_kind: None,
        tree_id: None,
        name: None,
        children: vec![],
    }
}

fn ready_mgr() -> GlueMgr {
    let mut m = GlueMgr::new();
    m.set_ready();
    m
}

/// 支持面 16 屏且含装载屏；`EXTENDED_BATCH` 仍是 9 屏（新增走独立批次，不改旧表义）。
#[test]
fn loading_screen_enters_supported_set() {
    assert_eq!(screenmgr::LOADING_BATCH, [1]);
    // 2026-11-18 E-0270/E-0271 消费刀：10 LMLoad 经独立 LM_LOAD_BATCH 扩入（16）。
    assert_eq!(screenmgr::SUPPORTED_SCREENS.len(), 16);
    assert!(screenmgr::SUPPORTED_SCREENS.contains(&1));
    assert_eq!(screenmgr::EXTENDED_BATCH.len(), 9);
    // 支持面严格升序且无重复（构建门线性查表 + 文档口径都依赖此性）。
    let mut prev = None;
    for i in screenmgr::SUPPORTED_SCREENS {
        assert!(prev.map_or(true, |p| i > p), "支持面非升序或重复：{i}");
        prev = Some(i);
    }
}

/// 装载屏经工厂链可构建：`CLoading` 类、零控件、槽55 不绑定。
#[test]
fn loading_screen_builds_with_zero_controls() {
    let mut m = ready_mgr();
    let root = m.build_screen(1, Some(&empty_defs())).expect("装载屏构建");
    let s = m.screen(1).expect("屏对象应在位");
    assert_eq!(root, s.frame.0, "返回值即屏根帧号");
    assert_eq!(s.class, "CLoading");
    assert_eq!(s.index, 1);
    assert!(
        s.controls.is_empty(),
        "装载屏无按钮控件（E-0102 registrations=[]）"
    );
    assert!(s.field_domain.bound_count() == 0, "装载屏无槽55 字段域绑定");
    assert!(!s.unloaded);
}

/// 装载屏是 FDF 通道屏：不给 defs 必须显式 `FdfRequired`，不静默建空屏。
#[test]
fn loading_screen_requires_fdf() {
    let mut m = ready_mgr();
    assert_eq!(
        m.build_screen(1, None),
        Err(BuildError::FdfRequired(1)),
        "装载屏与 Title（纯代码屏）不同，必须有 FDF"
    );
}

/// 装载屏零 case 路由（`Slot3Cases::NoSwitch` 是「体在档但无 case」，非未查证占位）。
#[test]
fn loading_screen_has_no_case_routing() {
    let entry = events::SCREEN_EVENTS
        .iter()
        .find(|e| e.index == 1)
        .expect("E-0102 屏表应有 [1] Loading 行");
    assert_eq!(entry.class, "CLoading");
    assert_eq!(entry.frame_def, "Loading");
    assert!(entry.registrations.is_empty(), "槽55 预载链不注册按钮");
    assert_ne!(entry.slot3_va, 0, "槽3 体应在档");
    assert_eq!(
        events::SCREEN_SLOT3_CASES[1],
        Slot3Cases::NoSwitch,
        "装载屏槽3 无 switch case"
    );
    for code in [0u32, 1, 2, 3, 0x19, 0x21] {
        assert!(
            screenmgr::case_for_screen(1, code).is_none(),
            "装载屏不应路由 case {code:#x}"
        );
    }
}

/// 屏号与相位常量一致（[`ingame::screen::LOADING`]），且真档描述符表第 1 项即 Loading。
#[test]
fn loading_screen_index_matches_phase_and_binary() {
    assert_eq!(ingame::screen::LOADING, 1);
    let data = live_game_dll();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let screens = Screens::parse(&image).expect("描述符表解析失败");
    let desc = screens.descriptor(1).expect("枚举 1 应在描述符表内");
    assert_eq!(desc.title, "Loading");
    // 构建器与描述符表一致（E-0013 薄壳表 ↔ E-0008 描述符表跨表）。
    let b = war3::glue::builders::builder(1).expect("构建器表应有 [1]");
    assert_eq!(b.frame_def, "Loading");
    assert_eq!(b.builder_va, desc.builder_va, "构建器 VA 跨表不一致");
}

/// 纵向串联：主菜单 → 装载屏（真构建 + 切屏）→ 相位机判 Loading。
///
/// 这是 T3 窗 1「装载 → CGameUI 构造」在**运行期路径**上的最小可断言段：
/// 屏由 screenmgr 真建真切，相位由 ingame 依采样推进，两者屏号同源。
#[test]
fn vertical_menu_to_loading_matches_phase_model() {
    let mut m = ready_mgr();
    m.build_screen(2, Some(&empty_defs())).expect("主菜单构建");
    m.build_screen(1, Some(&empty_defs())).expect("装载屏构建");
    m.set_screen(2, 0).expect("切主菜单");
    assert_eq!(m.current, Some(2));

    m.set_screen(1, 0).expect("切装载屏");
    assert_eq!(m.current, Some(1));
    // 旧屏卸载（slot54）——E-0008 状态机。
    assert!(m.screen(2).map(|s| s.unloaded).unwrap_or(false));

    // 相位机：屏 1 + CGameUI 未构造 → Loading。
    let mut lc = ingame::Lifecycle::new();
    let steps = lc.absorb(&ingame::Sample {
        t_ms: 2270,
        screen_enum: ingame::screen::LOADING,
        ui_present: false,
        objects_ready: false,
        paused: false,
    });
    assert_eq!(steps, vec![ingame::Step::EnterLoading]);
    assert_eq!(lc.phase(), ingame::Phase::Loading);
    assert_eq!(lc.trace(), &[1]);
}
