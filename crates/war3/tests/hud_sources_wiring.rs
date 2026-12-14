//! HUD 地图 Misc 两源接线套件（HUD-EMIT-W3 R350 纯消费；证据全在档）。
//!
//! 向量源（机械转录，零臆写）：
//! - e0333 ⑥（语料事实）：两图 `war3mapMisc.txt` `[Misc]`＝
//!   `UpkeepUsage=10000×8`、无 `FoodCeiling` 键；三 MPQ `UI\MiscData.txt`
//!   两键皆无（安装域 fallback 走缺省表）。
//! - e0333 Q1②／emu §2（`evidence/summaries/e0333-hudres-emu.txt`）：
//!   FoodCeiling=[500]⇒300、[0]⇒1、[100]⇒100、[]⇒1；两源皆空 ⇒ 缺省表
//!   行（选择子 0/2/−1 ⇒ 90、1 ⇒ 100）。
//! - e0333 Q1③／emu §3：两源合成＝A 含键整体取 A 否则 B、越界补 0
//!   （B 八个 10000 ⇒ 表 [10000×8,0,0]；两源皆空、选择子 0 ⇒ 缺省行 0）。
//! - emu §4（地图表档位）：占用 0/1/100/10000 ⇒ 档 1、10001 ⇒ 9、
//!   20000 ⇒ 9；缺省两行 (50,80,41)=1、(50,80,81)=3、(40,70,41)=2。
//! - e0337 增补②（槽身份）：CMiscCustom `FUN_6f022420` +4="war3map" 域、
//!   +8="war3campaign" 域 ⇒ 产品源 A=war3map（emu registry+4=源 A 先探
//!   胜出，真字节 FUN_6f02ac00）。

use war3::game_hud::resources::food_cap::{self, Source};
use war3::game_hud::resources::misc_sources::HudMiscSources;
use war3::game_hud::resources::stations::{self, Env};
use war3::game_hud::resources::upkeep::{self, Sources};

/// 语料域（e0333 ⑥）：DotA 形覆盖档＝UpkeepUsage 在、FoodCeiling 不在。
const CORPUS_MISC: &str = "[Misc]\n\
     TradingIncSmall=0\n\
     TradingIncLarge=0\n\
     UpkeepUsage=10000,10000,10000,10000,10000,10000,10000,10000\n\
     ; 无 FoodCeiling 键\n";

/// 站面读数 cells（值表显式投影——state→域原值）。
fn cells_of(values: &[(i32, i32)]) -> impl Fn(i32) -> Option<i32> + '_ {
    move |state: i32| values.iter().find(|&&(s, _)| s == state).map(|&(_, v)| v)
}

fn env_with<'a>(
    table: &'a mut upkeep::TableCache,
    food: &'a mut food_cap::Cache,
    hud_misc: &'a HudMiscSources,
    texts: &'a dyn Fn(upkeep::TextKey) -> Option<String>,
) -> Env<'a> {
    Env {
        table,
        row_selector: 0,
        sources: hud_misc.upkeep_sources(),
        food,
        food_source: hud_misc.food_source(),
        texts,
        observer_name: "",
        name_size: 256,
    }
}

/// 无键文案闭包（档位域测试不消费文案面）。
fn no_texts(_: upkeep::TextKey) -> Option<String> {
    None
}

#[test]
fn t1_corpus_upkeep_present_food_absent() {
    let src = HudMiscSources::parse(Some(CORPUS_MISC));
    // FoodCeiling 键不在 ⇒ Absent（缺省表行路径——Q1②）。
    assert_eq!(
        src.food_source(),
        Source::Absent,
        "语料两图无 FoodCeiling 键＝Absent（e0333 ⑥）"
    );
    // UpkeepUsage=10000×8 ⇒ 源 A 列表；合成＝[10000×8,0,0]（emu §3 向量）。
    let got = upkeep::fill_table(0, src.upkeep_sources());
    let want = {
        let mut t = [0i32; 10];
        t[..8].copy_from_slice(&[10000; 8]);
        t
    };
    assert_eq!(got, want, "A=地图 UpkeepUsage ⇒ 表 [10000×8,0,0]（emu §3）");
}

#[test]
fn t2_food_ceiling_list_clamp_and_default() {
    // emu §2：[500]⇒300、[0]⇒1、[100]⇒100、[]⇒1。
    for (raw, want) in [("[500]", 300), ("[0]", 1), ("[100]", 100), ("[]", 1)] {
        let text = format!("[Misc]\nFoodCeiling={}\n", &raw[1..raw.len() - 1]);
        let src = HudMiscSources::parse(Some(&text));
        assert!(
            matches!(src.food_source(), Source::List(_)),
            "键在 ⇒ List（{raw}）"
        );
        let got = food_cap::global_ceiling(0, src.food_source());
        assert_eq!(got, want, "FoodCeiling={raw} ⇒ 全局上限 {want}（emu §2）");
    }
    // 键不在 ⇒ 缺省表行：选择子 0 ⇒ 90、1 ⇒ 100（emu §2 两源皆空向量）。
    let absent = HudMiscSources::parse(Some(CORPUS_MISC));
    assert_eq!(food_cap::global_ceiling(0, absent.food_source()), 90);
    assert_eq!(food_cap::global_ceiling(1, absent.food_source()), 100);
    // 覆盖档缺席（None）＝两域皆空 ⇒ 同缺省。
    let none = HudMiscSources::parse(None);
    assert_eq!(food_cap::global_ceiling(0, none.food_source()), 90);
    assert_eq!(none.upkeep_sources(), Sources::EMPTY);
}

#[test]
fn t3_sources_absent_default_row() {
    let src = HudMiscSources::parse(None);
    assert_eq!(src.food_source(), Source::Absent);
    assert_eq!(src.upkeep_sources(), Sources::EMPTY);
    // 两源皆空、行选择子 0 ⇒ 缺省行 0 = [40,70,10000×8]（emu §3）。
    let got = upkeep::fill_table(0, src.upkeep_sources());
    assert_eq!(got, upkeep::DEFAULT_TABLE[0], "缺省行 0（emu §3）");
    assert_eq!(
        upkeep::fill_table(1, src.upkeep_sources()),
        upkeep::DEFAULT_TABLE[1]
    );
}

#[test]
fn t4_tier_with_corpus_table_and_default() {
    // 地图表 [10000×8]＋越界补 0（emu §4）：占用 0/1/100/10000 ⇒ 档 1、
    // 10001 ⇒ 9、20000 ⇒ 9。
    let src = HudMiscSources::parse(Some(CORPUS_MISC));
    let mut table = upkeep::TableCache::new();
    let mut food = food_cap::Cache::new();
    let env = env_with(&mut table, &mut food, &src, &no_texts);
    for (used, want) in [(0, 1), (1, 1), (100, 1), (10000, 1), (10001, 9), (20000, 9)] {
        let vals = [(11, 0), (5, used)];
        let cells = cells_of(&vals);
        let got = upkeep::station_tier(&cells, None, env.table, env.row_selector, env.sources)
            .expect("门格在场");
        assert_eq!(got, want, "地图表占用 {used} ⇒ 档 {want}（emu §4）");
    }
    // 缺省两行向量（emu §4）：行选择子 0=[40,70,…]；(50,80) 行经选择子 1。
    for (row, used, want) in [(0, 41, 2), (1, 41, 1), (1, 81, 3)] {
        let none = HudMiscSources::parse(None);
        let mut table = upkeep::TableCache::new();
        let mut food = food_cap::Cache::new();
        let mut env = env_with(&mut table, &mut food, &none, &no_texts);
        env.row_selector = row;
        let vals = [(11, 0), (5, used)];
        let cells = cells_of(&vals);
        let got = upkeep::station_tier(&cells, None, env.table, env.row_selector, env.sources)
            .expect("门格在场");
        assert_eq!(got, want, "选择子 {row} 占用 {used} ⇒ 档 {want}（emu §4）");
    }
}

#[test]
fn t5_station_readout_end_to_end_wired() {
    // 站面端到端（HUD-EMIT-W2 R344 链＋R350 源侧）：黄金 12345（读侧 /10
    // ⇒ "1234"）、木材 250（⇒ "25"）、占用 60、上限格 50、上限格上限 60、
    // FoodCeiling=[500] ⇒ 全局 300 ⇒ cap=min(50,60,300)=50 ⇒ "60/50" 红。
    let text =
        "[Misc]\nFoodCeiling=500\nUpkeepUsage=10000,10000,10000,10000,10000,10000,10000,10000\n";
    let src = HudMiscSources::parse(Some(text));
    let mut table = upkeep::TableCache::new();
    let mut food = food_cap::Cache::new();
    let texts = |key: upkeep::TextKey| match key {
        upkeep::TextKey::None => Some("无维修费用".to_string()),
        _ => None,
    };
    let mut env = env_with(&mut table, &mut food, &src, &texts);
    let cells = cells_of(&[(1, 12345), (2, 250), (4, 50), (5, 60), (6, 60), (11, 0)]);
    let out = stations::readout(&cells, None, &mut env).expect("全格在场");
    assert_eq!(out.gold, "1234", "黄金读侧 /10（E-0333 ①）");
    assert_eq!(out.lumber, "25");
    assert_eq!(out.food, "60/50", "占用>上限 ⇒ %u/%u（E-0333 ④）");
    assert_eq!(out.food_color, stations::COLOR_OVER, "超上限红（E-0333 ④）");
    // 维护档：占用 60 对地图表 [10000×8,0,…] ⇒ 档 1 ⇒ 第一键文案。
    assert_eq!(out.upkeep_tier, 1, "占用 60 < 首阈 10000 ⇒ 档 1");
    assert_eq!(out.upkeep, "无维修费用", "档 1 ⇒ 第一键（C2 键名族）");
}

#[test]
fn t6_parse_section_gate_and_edges() {
    // 节门：键在 [Misc] 外不收（引擎 INI 节域读——xp.rs 同形惯式）。
    let text = "[Hero]\nFoodCeiling=999\n[Misc]\nUpkeepUsage=7\n";
    let src = HudMiscSources::parse(Some(text));
    assert_eq!(src.food_source(), Source::Absent, "节外键不收");
    let got = upkeep::fill_table(0, src.upkeep_sources());
    assert_eq!(got[0], 7, "[Misc] UpkeepUsage=7 ⇒ 表首元 7");
    // 注释行与空值：FoodCeiling=（空）⇒ List(&[]) ⇒ 首元 0 ⇒ 钳 1。
    let text = "; comment\n\n[Misc]\nFoodCeiling=\n";
    let src = HudMiscSources::parse(Some(text));
    assert_eq!(
        food_cap::global_ceiling(0, src.food_source()),
        1,
        "空列表 ⇒ 钳 1（emu §2）"
    );
    // 非数值项跳过＝既有解析惯式（xp.rs parse_i32_list 同形）。
    let text = "[Misc]\nUpkeepUsage=40,x,70\n";
    let src = HudMiscSources::parse(Some(text));
    let got = upkeep::fill_table(0, src.upkeep_sources());
    assert_eq!(&got[..2], &[40, 70], "非数值项跳过");
}

#[test]
fn t7_misc_sources_structured_line() {
    let src = HudMiscSources::parse(Some(CORPUS_MISC));
    assert_eq!(
        src.line(),
        "food_ceiling=off upkeep_usage=on",
        "语料域结构化行（e0333 ⑥）"
    );
    assert_eq!(
        HudMiscSources::parse(None).line(),
        "food_ceiling=off upkeep_usage=off"
    );
}
