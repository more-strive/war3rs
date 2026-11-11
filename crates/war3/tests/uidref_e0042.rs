//! E-0042：UI 资源引用闭包——66 档 FDF 逐档抽取引用，路径类逐项对四档做在档性判定。
//!
//! 全部期望值来自 `evidence/summaries/e0042-uidref.txt`（`probe_e0042_uidref.py` v3 的
//! 确定性产物）。探针走注释剥离 + 行扫描，本测试走 `fdf` AST；两套实现在同一组锚点上
//! 互证（v1→v3 的两处差异即由这组互证发现，见 E-0042 记录）。
//! 语料缺失 = 测试红（诚实失败），不做跳过。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use war3::fdf::{self, Document};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::uidref::{self, Presence, RefKind};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 覆盖序（E-0003：War3.mpq → War3X.mpq → War3XLocal.mpq → War3Patch.mpq）。
const ARCHIVES: [&str; 4] = ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"];

/// 语料外的 3 个模板档（IncludeFile 图指认，E-0010 §模板闭包）。
const TEMPLATE_DOCS: [&str; 3] = [
    "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
    "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
    "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
];

fn archive_path(name: &str) -> std::path::PathBuf {
    Path::new(INSTALL).join(name)
}

/// 66 档：(MPQ 内路径, AST)。toc 名单来自 war3.mpq 的 `FrameDef.toc`（E-0006 已验证抽取）。
fn corpus() -> Vec<(String, Document)> {
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&archive_path("war3.mpq")).expect("war3.mpq 打开失败");
    let toc = arch
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc 抽取失败");
    let names: Vec<String> = std::str::from_utf8(&toc)
        .expect("toc 应为 ASCII")
        .split_whitespace()
        .map(str::to_string)
        .collect();
    assert_eq!(names.len(), 63, "FrameDef.toc 名单数");

    let mut all = names;
    all.extend(TEMPLATE_DOCS.iter().map(|s| s.to_string()));

    let mut out = Vec::new();
    for name in all {
        let data = arch
            .read_file(&crypt, name.as_bytes())
            .unwrap_or_else(|e| panic!("{} 抽取失败: {e}", name));
        let text = std::str::from_utf8(&data).unwrap_or_else(|e| panic!("{} 非 UTF-8: {e}", name));
        let doc = fdf::parse(text).unwrap_or_else(|e| panic!("{} 解析失败: {e:?}", name));
        out.push((name, doc));
    }
    out
}

fn all_refs() -> Vec<war3::uidref::Ref> {
    let mut refs = Vec::new();
    for (name, doc) in corpus() {
        refs.extend(uidref::collect(&name, &doc));
    }
    refs
}

fn open_archives() -> Vec<Archive> {
    ARCHIVES
        .iter()
        .map(|n| Archive::open(&archive_path(n)).unwrap_or_else(|e| panic!("{n} 打开失败: {e}")))
        .collect()
}

#[test]
fn corpus_reference_histogram_matches_probe() {
    let refs = all_refs();

    // refs_total 559（含 IncludeFile 57 / 字体 86 / 路径 292 / 名字 124）
    assert_eq!(refs.len(), 559, "引用总数");

    let mut by_key: BTreeMap<&'static str, usize> = BTreeMap::new();
    for r in &refs {
        *by_key.entry(r.key.as_str()).or_insert(0) += 1;
    }
    let expect: &[(&str, usize)] = &[
        ("IncludeFile", 57),
        ("BackgroundArt", 15),
        ("BackdropBackground", 200),
        ("BackdropBottomFile", 4),
        ("BackdropCornerFile", 4),
        ("BackdropEdgeFile", 117),
        ("BackdropLeftFile", 4),
        ("BackdropRightFile", 4),
        ("BackdropTopFile", 4),
        ("HighlightAlphaFile", 36),
        ("File", 28),
        ("FrameFont", 77),
        ("Font", 9),
    ];
    assert_eq!(
        by_key.len(),
        expect.len(),
        "命中键集合须恰为 13 个: {by_key:?}"
    );
    for (k, n) in expect {
        assert_eq!(by_key.get(k).copied().unwrap_or(0), *n, "键 {k} 出现次数");
    }

    // 形态分布：路径 292（贴图 277 + 模型 15）/ 名字 124 / 字体名 86 / Include 57。
    let mut by_kind: BTreeMap<RefKind, usize> = BTreeMap::new();
    for r in &refs {
        *by_kind.entry(r.kind).or_insert(0) += 1;
    }
    assert_eq!(
        by_kind.get(&RefKind::TexturePath).copied().unwrap_or(0),
        277
    );
    assert_eq!(by_kind.get(&RefKind::ModelPath).copied().unwrap_or(0), 15);
    assert_eq!(
        by_kind.get(&RefKind::TextureName).copied().unwrap_or(0),
        124
    );
    assert_eq!(by_kind.get(&RefKind::FontName).copied().unwrap_or(0), 86);
    assert_eq!(by_kind.get(&RefKind::Include).copied().unwrap_or(0), 57);
    assert_eq!(
        by_kind.get(&RefKind::Unclassified).copied().unwrap_or(0),
        0,
        "不得出现无法归类项"
    );

    // 66 档里 63 档带引用（3 档无任何被抽键）。
    let files: BTreeSet<&str> = refs.iter().map(|r| r.source.as_str()).collect();
    assert_eq!(files.len(), 63, "带引用的语料档数");
}

#[test]
fn path_references_and_presence_match_probe() {
    let refs = all_refs();
    let paths: BTreeSet<&str> = refs
        .iter()
        .filter(|r| matches!(r.kind, RefKind::TexturePath | RefKind::ModelPath))
        .map(|r| r.value.as_str())
        .collect();
    assert_eq!(paths.len(), 119, "唯一路径数");
    let blp = paths
        .iter()
        .filter(|p| p.to_ascii_lowercase().ends_with(".blp"))
        .count();
    let mdl = paths
        .iter()
        .filter(|p| p.to_ascii_lowercase().ends_with(".mdl"))
        .count();
    assert_eq!((blp, mdl), (108, 11), "路径按扩展名拆分");

    let crypt = CryptTable::new();
    let archives = open_archives();

    let mut exact = 0;
    let mut variant = Vec::new();
    let mut missing = Vec::new();
    for p in &paths {
        match uidref::presence(&archives, &crypt, p) {
            Presence::Exact { archive } => {
                assert!(archive < archives.len(), "档序号越界: {archive}");
                exact += 1;
            }
            Presence::Variant { archive, name } => {
                assert_eq!(archive, 0, "11 个 .mdx 候选全在 war3.mpq: {p}");
                assert_eq!(
                    name,
                    format!("{}.mdx", &p[..p.len() - 4]),
                    "候选名 = 换扩展名"
                );
                variant.push(p.to_string());
            }
            Presence::Missing => missing.push(p.to_string()),
        }
    }
    missing.sort();
    variant.sort();

    assert_eq!(exact, 88, "原名命中数");
    assert_eq!(variant.len(), 11, "仅 .mdx 候选命中数");

    // 缺失项必须给全名单（只给计数不算闭包）。
    const MISSING: [&str; 20] = [
        "UI\\Widgets\\ButtonBackGround.blp",
        "UI\\Widgets\\ButtonBottom.blp",
        "UI\\Widgets\\ButtonCorners.blp",
        "UI\\Widgets\\ButtonLeft.blp",
        "UI\\Widgets\\ButtonRight.blp",
        "UI\\Widgets\\ButtonTop.blp",
        "UI\\Widgets\\Glues\\GlueScreen-Button-BorderShort.blp",
        "UI\\Widgets\\Glues\\GlueScreen-PlayerButton-BorderRight.blp",
        "UI\\Widgets\\HeavyBorderBackGround.blp",
        "UI\\Widgets\\HeavyBorderBottom.blp",
        "UI\\Widgets\\HeavyBorderCorners.blp",
        "UI\\Widgets\\HeavyBorderLeft.blp",
        "UI\\Widgets\\HeavyBorderRight.blp",
        "UI\\Widgets\\HeavyBorderTop.blp",
        "UI\\Widgets\\LightBorderBackGround.blp",
        "UI\\Widgets\\LightBorderBottom.blp",
        "UI\\Widgets\\LightBorderCorners.blp",
        "UI\\Widgets\\LightBorderLeft.blp",
        "UI\\Widgets\\LightBorderRight.blp",
        "UI\\Widgets\\LightBorderTop.blp",
    ];
    assert_eq!(
        missing,
        MISSING.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        "缺失路径名单（只给计数不算闭包）"
    );

    // 11 个 .mdl → .mdx 现象（不是已证替换规则，见 E-0042 未决①）。
    const MDL_VARIANTS: [&str; 11] = [
        "UI\\Glues\\BattleNet\\BattleNetTeamLevelBar\\BattleNetTeamLevelBar.mdl",
        "UI\\Glues\\BattleNet\\BattlenetChatGlue\\CenterPanel.mdl",
        "UI\\Glues\\BattleNet\\BattlenetLoginGlue\\BattlenetLoginGlue.mdl",
        "UI\\Glues\\BattleNet\\BattlenetProfileLevelBar\\BattlenetProfileLevelBar.mdl",
        "UI\\Glues\\BattleNet\\BattlenetWorking\\BattlenetWorking.mdl",
        "UI\\Glues\\BattleNet\\ProgressBar\\BattlenetProgressBar.mdl",
        "UI\\Glues\\MainMenu\\WarCraftIIILogo\\WarCraftIIILogo.mdl",
        "UI\\Glues\\ScoreScreen\\ScoreScreen-Background\\ScoreScreen-Background.mdl",
        "UI\\Glues\\ScoreScreen\\ScoreScreen-Tabs\\ScoreScreen-Tabs.mdl",
        "UI\\Glues\\ScoreScreen\\ScoreScreen-TopBar\\ScoreScreen-TopBar.mdl",
        "UI\\Glues\\SinglePlayer\\Campaign-Fade\\Campaign-Fade.mdl",
    ];
    assert_eq!(
        variant,
        MDL_VARIANTS
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>(),
        ".mdl/.mdx 现象名单"
    );
}

#[test]
fn texture_names_are_symbolic_not_paths() {
    let refs = all_refs();
    let names: BTreeSet<&str> = refs
        .iter()
        .filter(|r| r.kind == RefKind::TextureName)
        .map(|r| r.value.as_str())
        .collect();
    assert_eq!(names.len(), 56, "唯一贴图名数");
    for n in &names {
        assert!(!n.contains('\\'), "贴图名不应是路径: {n}");
        assert!(!n.contains('.'), "贴图名不应带扩展名: {n}");
    }
    // 抽样锚：语料实文出现过的名字（含 File 键与 EscMenu 的裸名 backdrop）。
    for probe in [
        "ConsoleTexture01",
        "BuildQueueBackdrop",
        "EscMenuBackground",
        "EscMenuBorder",
    ] {
        assert!(names.contains(probe), "缺少贴图名 {probe}");
    }
}

#[test]
fn font_names_match_probe() {
    let refs = all_refs();
    let fonts: BTreeSet<&str> = refs
        .iter()
        .filter(|r| r.kind == RefKind::FontName)
        .map(|r| r.value.as_str())
        .collect();
    // 字体名只有 3 个符号：名→TTF 的映射不在 FDF 语料内（E-0040 线取证）。
    let expect: BTreeSet<&str> = ["EscMenuTextFont", "InfoPanelTextFont", "MasterFont"]
        .into_iter()
        .collect();
    assert_eq!(fonts, expect);
}

#[test]
fn includes_resolve_in_base_archive() {
    let refs = all_refs();
    let includes: BTreeSet<&str> = refs
        .iter()
        .filter(|r| r.kind == RefKind::Include)
        .map(|r| r.value.as_str())
        .collect();
    assert_eq!(includes.len(), 3, "IncludeFile 唯一目标数");
    assert_eq!(
        includes,
        TEMPLATE_DOCS.into_iter().collect::<BTreeSet<&str>>()
    );

    let crypt = CryptTable::new();
    let arch = Archive::open(&archive_path("war3.mpq")).expect("war3.mpq 打开失败");
    for inc in &includes {
        assert!(
            arch.find(&crypt, inc.as_bytes()).is_some(),
            "IncludeFile 目标不在 war3.mpq: {inc}"
        );
    }
}

/// 首屏（CMainMenu 的 FDF）引用面：G2 契约的最小输入集。
#[test]
fn main_menu_first_screen_closure() {
    let refs = all_refs();
    let main: Vec<&war3::uidref::Ref> = refs
        .iter()
        .filter(|r| r.source == "UI\\FrameDef\\Glue\\MainMenu.fdf")
        .collect();
    assert_eq!(main.len(), 28, "MainMenu.fdf 引用总数");

    let mut by_key: BTreeMap<&str, usize> = BTreeMap::new();
    for r in &main {
        *by_key.entry(r.key.as_str()).or_insert(0) += 1;
    }
    assert_eq!(by_key.get("BackdropBackground").copied(), Some(7));
    assert_eq!(by_key.get("BackdropEdgeFile").copied(), Some(7));
    assert_eq!(by_key.get("BackgroundArt").copied(), Some(2));
    assert_eq!(by_key.get("FrameFont").copied(), Some(11));
    assert_eq!(by_key.get("IncludeFile").copied(), Some(1));

    // 首屏路径引用不得有真缺项（2 个模型走 .mdx 候选，记为未决而不是缺失）。
    let crypt = CryptTable::new();
    let archives = open_archives();
    let mut missing = Vec::new();
    for r in &main {
        if matches!(r.kind, RefKind::TexturePath | RefKind::ModelPath)
            && uidref::presence(&archives, &crypt, &r.value) == Presence::Missing
        {
            missing.push(r.value.clone());
        }
    }
    assert!(missing.is_empty(), "首屏存在缺失资源: {missing:?}");
}
