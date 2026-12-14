//! HUD 发射域接线·第二刀套件（HUD-EMIT-W2 R344 消费；2026-12-14；零 REA
//! job）。
//!
//! 权威面＝E-0333 Q1③（阈值/档位/文案四键）＋EV2 C2（UPKEEP_* 键值原文＝
//! GlobalStrings.fdf/InfoPanelStrings.fdf，War3Patch 生效档）＋E-0246 事实①
//! （双表回退查取）＋E-0294 事实④（STRLIST_CORPUS 三档语料锚）＋E-0255 §3
//! （读数站）。域快照扩展（CONSUMED_STATES {4,5,6,11}）＝bin 装配面（bin
//! 模块测试不可达——该面由 windowed 编译面承载，本套件直供 cells 闭包测
//! 站面全链）。命中域物理像素→ctx 空间映射＝T04 向量域（显式接线选择，
//! 非引擎语义断言）。**期望值绝不取自本实现输出**（UPKEEP 文本值＝语料直
//! 读断言存在性与非空；值面 zh-CN 带色标 E-0294④）。

mod common;

use std::path::Path;

use war3::game_hud::resources::food_cap;
use war3::game_hud::resources::stations::{self, Env};
use war3::game_hud::resources::tooltip_keys;
use war3::game_hud::resources::upkeep::{Sources, TableCache, TextKey};
use war3::game_hud::HudAssetContext;
use war3::game_hud::HudRuntime;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);
/// GlobalStrings.fdf 语料锚（getstr STRLIST_CORPUS[0]——e0294 事实④）。
const GLOBAL_SHA: &str = "8f15e34c8b05a915daa4c3f55c5e00b5eaae6f5a792992a88056ab09bd9552d7";
const GLOBAL_PATH: &str = "UI\\FrameDef\\GlobalStrings.fdf";
const INFO_PATH: &str = "UI\\FrameDef\\InfoPanelStrings.fdf";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn real_session() -> war3::game_session::GameSession {
    let path = Path::new(DOTA);
    assert!(path.exists(), "缺基准语料 DotA v6.83d.w3x");
    let policy = war3::game_session::LoadPolicy {
        base_files: &["war3map.w3i"],
    };
    match war3::game_session::LoadSession::new(path, policy).run() {
        war3::game_session::StartOutcome::Started(s) => s,
        other => panic!("DotA 会话链应 Started：{other:?}"),
    }
}

/// L10n 双表装载（windowed 装载面同构——hud 链首中→parse→域→双表）。
fn load_tables(rt: &mut HudRuntime) -> war3::glue::getstr::GetStringTables {
    let mut load = |path: &str| -> Option<war3::fdf::tree::StringDomain> {
        let raw = rt.read_bytes(path).ok()?;
        let text = String::from_utf8(raw).ok()?;
        war3::fdf::parse(&text).ok().map(|doc| {
            war3::fdf::tree::StringDomain::from_documents(std::iter::once(&doc))
                .expect("StringList 域构建")
        })
    };
    let main = load(GLOBAL_PATH).expect("T2 GlobalStrings 语料应命中");
    let fallback = load(INFO_PATH).expect("T2 InfoPanelStrings 语料应命中");
    war3::glue::getstr::GetStringTables::from_domains(&main, &fallback)
}

/// 显式格表直供 cells 闭包（域原值面——gold/lumber ×10 编码）。
fn cells_of(states: &[(i32, i32)]) -> impl Fn(i32) -> Option<i32> + '_ {
    move |state: i32| states.iter().find(|(s, _)| *s == state).map(|(_, v)| *v)
}

// ─────────────────────────
// T1 语料锚钉＋双表查取（UPKEEP_* 键面）
// ─────────────────────────

#[test]
fn t01_globalstrings_anchor_and_upkeep_keys() {
    let session = real_session();
    let mut rt = match HudRuntime::bind(&session, HudAssetContext::new(INSTALL)) {
        Ok(rt) => rt,
        Err(e) => panic!("绑定失败：{e}"),
    };
    let raw = rt
        .read_bytes(GLOBAL_PATH)
        .expect("T01 GlobalStrings 链首中（War3Patch 生效档 E-0130）");
    assert_eq!(
        hex(&common::sha256(&raw)),
        GLOBAL_SHA,
        "T01a STRLIST_CORPUS[0] sha256（e0294 事实④ 在档锚）"
    );
    let tables = load_tables(&mut rt);
    for name in ["UPKEEP_NONE", "UPKEEP_LOW", "UPKEEP_HIGH"] {
        let v = tables.get(name, 256).unwrap_or_default();
        assert!(!v.is_empty(), "T01b {name} 值非空（zh-CN 值面）");
    }
    for (key, name) in [
        (TextKey::None, "UPKEEP_NONE"),
        (TextKey::Low, "UPKEEP_LOW"),
        (TextKey::High, "UPKEEP_HIGH"),
    ] {
        assert_eq!(tooltip_keys::key_name(key), name, "T01c 键名映射 {name}");
        assert!(
            tables.get(&tooltip_keys::key_name(key), 256).is_some(),
            "T01d {name} 双表查取命中"
        );
    }
    assert_eq!(
        tooltip_keys::key_name(TextKey::HighN(2)),
        "UPKEEP_HIGH2",
        "T01e 第四键族格式（sprintf UPKEEP_HIGH%d 档−2）"
    );
}

// ─────────────────────────
// T2 读数站全链（显式格表→Env→四帧真值）
// ─────────────────────────

#[test]
fn t02_stations_readout_full_chain() {
    let session = real_session();
    let mut rt = match HudRuntime::bind(&session, HudAssetContext::new(INSTALL)) {
        Ok(rt) => rt,
        Err(e) => panic!("绑定失败：{e}"),
    };
    let tables = load_tables(&mut rt);
    // 显式格表（e0255 同法）：gold 5000/lumber 2500（×10 读侧→500/250）＋
    // food used 10/cap 90＋observer 0（本机玩家）。
    // PLAYER_STATE：4=FOOD_CAP（供给）／5=FOOD_USED（占用）／6=CEILING。
    let cells = cells_of(&[(1, 5000), (2, 2500), (4, 90), (5, 10), (6, 300), (11, 0)]);
    let texts = |key: TextKey| tables.get(&tooltip_keys::key_name(key), 256);
    let mut table = TableCache::new();
    let mut food_cache = food_cap::Cache::new();
    let mut env = Env {
        table: &mut table,
        row_selector: 0,
        sources: Sources::EMPTY,
        food: &mut food_cache,
        food_source: food_cap::Source::Absent,
        texts: &texts,
        observer_name: "",
        name_size: 256,
    };
    let readout = stations::readout(&cells, None, &mut env).expect("T02 读数站应在场");
    assert_eq!(readout.gold, "500", "T02a gold（×10 读侧）");
    assert_eq!(readout.lumber, "250", "T02b lumber");
    assert_eq!(readout.food, "10/90", "T02c 食物 %u/%u");
    assert_eq!(readout.food_color, stations::COLOR_NORMAL, "T02d 常态白");
    assert_eq!(
        readout.upkeep_tier, 1,
        "T02e 档 1（10 食物对缺省表 [50,80…]）"
    );
    let upkeep_none = tables.get("UPKEEP_NONE", 256).unwrap_or_default();
    assert!(
        !upkeep_none.is_empty() && readout.upkeep == upkeep_none,
        "T02f 维护文案=第一键语料值"
    );
}

// ─────────────────────────
// T3 超上限红路径＋档位推进
// ─────────────────────────

#[test]
fn t03_over_cap_colour_and_tier() {
    let session = real_session();
    let mut rt = match HudRuntime::bind(&session, HudAssetContext::new(INSTALL)) {
        Ok(rt) => rt,
        Err(e) => panic!("绑定失败：{e}"),
    };
    let tables = load_tables(&mut rt);
    // 超上限：used 51 > cap 50（缺省表行 0 首档 50）⇒ 红＋档 2（第二键）。
    // readout 全函数读四站＝Gold/Lumber 格也在场。
    let cells = cells_of(&[(1, 5000), (2, 2500), (4, 50), (5, 51), (6, 300), (11, 0)]);
    let texts = |key: TextKey| tables.get(&tooltip_keys::key_name(key), 256);
    let mut table = TableCache::new();
    let mut food_cache = food_cap::Cache::new();
    let mut env = Env {
        table: &mut table,
        row_selector: 0,
        sources: Sources::EMPTY,
        food: &mut food_cache,
        food_source: food_cap::Source::Absent,
        texts: &texts,
        observer_name: "",
        name_size: 256,
    };
    let readout = stations::readout(&cells, None, &mut env).expect("T03 读数站应在场");
    assert_eq!(readout.food_color, stations::COLOR_OVER, "T03a 超上限红");
    assert_eq!(readout.upkeep_tier, 2, "T03b 档 2（51>50 首档）");
    let upkeep_low = tables.get("UPKEEP_LOW", 256).unwrap_or_default();
    assert!(
        !upkeep_low.is_empty() && readout.upkeep == upkeep_low,
        "T03c 维护文案=第二键语料值"
    );
}

// ─────────────────────────
// T4 命中域映射核（winit 物理像素→ctx 空间——显式接线选择向量；
// host_px 系 ctx 空间＝cover_rects 同坐标系前提）
// ─────────────────────────

#[test]
fn t04_cursor_ctx_mapping_vectors() {
    use war3::game_hud::first_frame::cursor_to_ctx_px;
    // 1600×1200 物理窗→800×600 ctx＝比例 0.5；光标角点→ctx 角点。
    assert_eq!(
        cursor_to_ctx_px([1600, 1200], [1600, 1200], [800.0, 600.0]),
        [800.0, 600.0],
        "T04a 双倍窗→ctx 角点（比例 0.5）"
    );
    // 同分辨率窗＝比例 1（直通）。
    assert_eq!(
        cursor_to_ctx_px([400, 300], [800, 600], [800.0, 600.0]),
        [400.0, 300.0],
        "T04b 同分辨率直通"
    );
    // 零尺寸窗守卫＝比例 1（缺席如实，非引擎语义断言）。
    assert_eq!(
        cursor_to_ctx_px([10, 20], [0, 0], [800.0, 600.0]),
        [10.0, 20.0],
        "T04c 零尺寸守卫"
    );
}
