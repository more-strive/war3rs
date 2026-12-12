//! E-0287 增补（E-0287D）屏 22 `CLoadingPlayerSlot` 玩家槽带产品锚
//! （写码窗 menu-loading-player-slots-w，2026-12-09）。
//!
//! 证据权威面＝`docs/evidence/e0287.md` 增补段事实⑤–⑪；本测试消费的摘要
//! `evidence/summaries/e0287d-screen22-band.txt`（探针 122/122 PASS、双跑同哈希
//! `7e68ff60…ac3d0fef`）与 raw
//! `evidence/raw/out-20261209072208-e0287d-screen22-band-7x61.json`
//! （`FUN_6f2ddcc0`/`FUN_6f2e8b10` 伪码＋callers）；消费语料＝生效档
//! `War3xLocal.mpq` `UI\FrameDef\Glue\Loading.fdf`（4114B，
//! sha256 `ae5ed0b0…4b4d19`，E-0130 登记）。
//!
//! 钉值机械引用／模型逐句转录：四站名与字段、零注册、显隐极性（vt+0xd0=隐／
//! vt+0xd4=显，E-0177 定案）、`h-0.001875` 锚与高度累计、就绪游标语义均按
//! 体级证据；行高度量与行名字为显式输入（度量体/解析链未逐体）。
//! 边界：进度值、计时器注册、名字解析链、`vt+0xd8` 中止槽义不建模——见
//! `loading_band` 模块头未决表。消费窗零 REA job、零 War3.exe。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::cframe::{def_node_from_tree, DefNode, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::slot55::loading_band::{
    binding_station_def, BandEvent, BandPass, HighlightSource, LoadingBand, PlayerRecord,
    FIELD_LEVEL, FIELD_NAME, FIELD_RACE, FIELD_READY_HIGHLIGHT, NAME_BACKDROP, NAME_LEVEL,
    NAME_NAME, NAME_RACE, NAME_READY_HIGHLIGHT, NAME_ROW, OFF_ROW_PLAYER_ID, PLAYER_SLOT_SLOT55_VA,
    PLAYER_SLOT_TABLE, READY_HIGHLIGHT_BODY, ROW_SPACING, VT_HIDE, VT_SHOW,
};
use war3::fdf::tree::Definitions;
use war3::fdf::value::ValueFaces;
use war3::glue::overrides;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// 生效档 Loading.fdf（War3xLocal.mpq，E-0130/E-0165 同值）。
const LOADING_FDF_LOCAL_SHA256: &str =
    "ae5ed0b09aa64d9b93c55330c7dfe8d970f75d2e5f1f60bb1440653da76b4d19";
const LOADING_FDF_SIZE: usize = 4114;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn summary() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evidence/summaries/e0287d-screen22-band.txt");
    std::fs::read_to_string(&path).expect("读 E-0287D 摘要活档（git 管理档，应在仓库内）")
}

// ─────────────────────────
// 锚①：四站表身份与零注册（事实①⑤）
// ─────────────────────────

/// 表头三元组：屏号 22 / 类名 / 槽55 VA＝overrides 表同位锚（E-0287 事实①）。
#[test]
fn player_slot_table_identity() {
    assert_eq!(PLAYER_SLOT_TABLE.index, 22, "屏号＝builders 22 行");
    assert_eq!(PLAYER_SLOT_TABLE.class, "CLoadingPlayerSlot");
    assert_eq!(PLAYER_SLOT_TABLE.slot55_va, 0x6f2b_da00);
    assert_eq!(PLAYER_SLOT_SLOT55_VA, 0x6f2b_da00, "FUN_6f2bda00");
    assert_eq!(
        overrides::override_va(22, 55),
        Some(PLAYER_SLOT_SLOT55_VA),
        "E-0064 覆写表 22/55 同址"
    );
    assert_eq!(READY_HIGHLIGHT_BODY, 0x6f2e_8b10, "FUN_6f2e8b10 高亮体");
    assert_eq!(OFF_ROW_PLAYER_ID, 0x178, "行玩家 id 域（就绪匹配键）");
}

/// 四站原序＋字段＋接收类＋四项零注册（E-0102 [22] `registrations=&[]`）。
#[test]
fn player_slot_table_four_stations() {
    let expanded: Vec<_> = PLAYER_SLOT_TABLE
        .rows
        .iter()
        .flat_map(|r| r.expand())
        .collect();
    let got: Vec<(&str, u32, &str)> = expanded
        .iter()
        .map(|r| {
            (
                r.name.as_str(),
                r.field.expect("四站均有字段域"),
                r.kind.as_str(),
            )
        })
        .collect();
    assert_eq!(
        got,
        vec![
            (NAME_READY_HIGHLIGHT, FIELD_READY_HIGHLIGHT, "HIGHLIGHT"),
            (NAME_LEVEL, FIELD_LEVEL, "TEXT"),
            (NAME_NAME, FIELD_NAME, "TEXT"),
            (NAME_RACE, FIELD_RACE, "TEXT"),
        ],
        "E-0287D 事实⑤ 原序：ReadyHighlight→Level→Name→Race"
    );
    assert_eq!(
        (FIELD_READY_HIGHLIGHT, FIELD_LEVEL, FIELD_NAME, FIELD_RACE),
        (0x174, 0x168, 0x16c, 0x170),
        "四字段偏移（事实①站序写回）"
    );
    for row in &expanded {
        assert_eq!(row.event, None, "{} 零事件注册", row.name);
        assert!(!row.enable_gate, "{} 无使能位", row.name);
        assert!(!row.column_channel, "{} 无注册通道", row.name);
    }
    // 极性槽号（E-0177 定案；事实⑥ 六类 vtable 对表同向）。
    assert_eq!((VT_HIDE, VT_SHOW), (0xd0, 0xd4));
}

/// 摘要活档对合：四站「名＋[this+字段]」逐条在 ①段落笔；⑤段就绪消费字节读。
#[test]
fn table_matches_band_summary() {
    let text = summary();
    assert!(text.contains("PASS=122 FAIL=0"), "探针断言合计行");
    for (name, field) in [
        (NAME_READY_HIGHLIGHT, FIELD_READY_HIGHLIGHT),
        (NAME_LEVEL, FIELD_LEVEL),
        (NAME_NAME, FIELD_NAME),
        (NAME_RACE, FIELD_RACE),
    ] {
        let needle = format!("[this+{field:#x}]");
        assert!(
            text.lines()
                .any(|l| l.contains(name) && l.contains(&needle)),
            "摘要 ①段缺「{name} → {needle}」"
        );
    }
    // 失败语义：任一门失败→ret 0（miss 不回滚）；成功→[+0x174] vt+0xd0。
    assert!(text.contains("任一门失败→ret 0"), "①段失败语义");
    assert!(text.contains("[+0x174 帧] vt+0xd0"), "①段成功语义");
    // ⑤段：逐字节读 +0x1d8、行匹配 +0x178、收尾游标=计数。
    for needle in [
        "b=[+0x1d8+idx]",
        "行 [+0x178]",
        "FUN_6f2e8b10(1)",
        "+0x1cc=+0x1d4",
        "0.001875",
    ] {
        assert!(text.contains(needle), "摘要 ⑤/④段缺「{needle}」");
    }
    // ⑥段：粗键=行玩家 id（勘误 E-0166⑤「槽55 调用恒 0」）。
    assert!(text.contains("粗键=行玩家 id"), "⑥段粗键定案");
    assert!(text.contains("每行独立名空间"), "⑥段名空间隔离");
}

// ─────────────────────────
// 锚②：生效 Loading.fdf 语料对合（事实⑩）
// ─────────────────────────

fn game_grammar() -> (Dfa, ValueFaces) {
    let p = Path::new(INSTALL).join("Game.dll");
    let bytes = std::fs::read(&p).expect("读 Game.dll");
    assert_eq!(
        hex(&sha256(&bytes)),
        GAME_DLL_SHA256,
        "Game.dll 哈希不符基准"
    );
    let pe = PeImage::parse(&bytes).expect("Game.dll PE 解析");
    (
        Dfa::from_pe(&pe).expect("DFA"),
        ValueFaces::from_pe(&pe).expect("ValueFaces"),
    )
}

/// 生效档语料（War3xLocal.mpq；explode 扇区，E-0166 ⑥ 工具注记）。
fn effective_loading_fdf() -> Vec<u8> {
    let mut archive =
        Archive::open(&Path::new(INSTALL).join("War3xLocal.mpq")).expect("War3xLocal.mpq");
    let crypt = CryptTable::new();
    archive
        .read_file(&crypt, b"UI\\FrameDef\\Glue\\Loading.fdf")
        .expect("生效档 Loading.fdf")
}

/// 语料装载（FrameDef.toc 63 项＋三模板，E-0010 项数同现有装载链）。
fn definitions() -> (Dfa, ValueFaces, Definitions) {
    let (dfa, faces) = game_grammar();
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).expect("war3.mpq");
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc");
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .expect("TOC UTF-8")
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    assert_eq!(paths.len(), 63, "E-0010 TOC 项数");
    paths.extend(
        [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
        ]
        .map(str::to_owned),
    );
    let defs = Definitions::from_archive(&mut archive, &crypt, &paths).expect("语料装载");
    assert_eq!(defs.sources().len(), 66);
    (dfa, faces, defs)
}

/// 实际声明的（类型, 名）递归序。
fn walk_decls(node: &DefNode, out: &mut Vec<(String, String)>) {
    for child in &node.children {
        if let (Some(kind), Some(name)) = (&child.fdf_kind, &child.name) {
            out.push((kind.clone(), name.clone()));
        }
        walk_decls(child, out);
    }
}

/// 生效档 `LoadingPlayerSlot` 顶层独立根：6 声明（root＋5），绑定四站⊂声明；
/// 表＝声明去 Backdrop（四查名不含 Backdrop，事实⑩）。
#[test]
fn table_matches_effective_fdf_declarations() {
    let (dfa, faces, defs) = definitions();
    let data = effective_loading_fdf();
    assert_eq!(data.len(), LOADING_FDF_SIZE, "E-0130 尺寸 4114B");
    assert_eq!(
        hex(&sha256(&data)),
        LOADING_FDF_LOCAL_SHA256,
        "E-0130 全哈希"
    );

    let compiler = defs.compiler().expect("编译器");
    let tree = compiler
        .build(NAME_ROW, &dfa, &faces)
        .expect("LoadingPlayerSlot 定义树（生效档）");
    let node = def_node_from_tree(&tree, tree.root());
    assert_eq!(node.fdf_kind.as_deref(), Some("FRAME"));
    assert_eq!(node.name.as_deref(), Some(NAME_ROW));

    let mut decls = Vec::new();
    walk_decls(&node, &mut decls);
    assert_eq!(decls.len(), 5, "子树 5 具名声明（E-0287D ⑩ 6 含 root）");
    assert_eq!(
        decls,
        vec![
            ("HIGHLIGHT".to_string(), NAME_READY_HIGHLIGHT.to_string()),
            (
                "BACKDROP".to_string(),
                "LoadingPlayerSlotBackdrop".to_string()
            ),
            ("TEXT".to_string(), NAME_LEVEL.to_string()),
            ("TEXT".to_string(), NAME_NAME.to_string()),
            ("TEXT".to_string(), NAME_RACE.to_string()),
        ],
        "生效档声明原序（HIGHLIGHT→BACKDROP→3 TEXT）"
    );

    // 表四站 = 声明去 Backdrop，逐名逐类型。
    let expanded: Vec<_> = PLAYER_SLOT_TABLE
        .rows
        .iter()
        .flat_map(|r| r.expand())
        .collect();
    let bound: Vec<(String, String)> = decls
        .iter()
        .filter(|(_, n)| n != "LoadingPlayerSlotBackdrop")
        .cloned()
        .collect();
    assert_eq!(expanded.len(), bound.len());
    for (row, (kind, name)) in expanded.iter().zip(bound.iter()) {
        assert_eq!((&row.kind, &row.name), (kind, name), "表↔生效档声明对合");
    }
    // 缺省投影＝真档同构形（产品无 FDF 源时的形状）。
    let projection = binding_station_def();
    let mut proj_decls = Vec::new();
    walk_decls(&projection, &mut proj_decls);
    assert_eq!(proj_decls, decls, "投影声明面＝生效档声明面（含 Backdrop）");
}

/// 缺省投影与生效档 `LoadingPlayerSlot` 子树**同构**：root 2 直接子帧
/// （ReadyHighlight＋Backdrop）、Backdrop 下 3 TEXT（Level/Name/Race）。
#[test]
fn projection_matches_effective_fdf_shape() {
    let (dfa, faces, defs) = definitions();
    let compiler = defs.compiler().expect("编译器");
    let tree = compiler
        .build(NAME_ROW, &dfa, &faces)
        .expect("LoadingPlayerSlot 定义树");
    let real = def_node_from_tree(&tree, tree.root());

    fn shape(n: &DefNode, depth: usize, out: &mut Vec<(usize, Option<String>, Option<String>)>) {
        out.push((depth, n.fdf_kind.clone(), n.name.clone()));
        for c in &n.children {
            shape(c, depth + 1, out);
        }
    }
    let mut proj_shape = Vec::new();
    shape(&binding_station_def(), 0, &mut proj_shape);
    let mut real_shape = Vec::new();
    shape(&real, 0, &mut real_shape);
    assert_eq!(proj_shape, real_shape, "投影与真档逐层（深度/类型/名）同构");
    assert_eq!(
        proj_shape
            .iter()
            .filter(|(d, _, _)| *d == 1)
            .map(|(_, kind, name)| (kind.as_deref(), name.as_deref()))
            .collect::<Vec<_>>(),
        vec![
            (Some("HIGHLIGHT"), Some(NAME_READY_HIGHLIGHT)),
            (Some("BACKDROP"), Some(NAME_BACKDROP)),
        ],
        "行根直接子序"
    );
    assert_eq!(
        proj_shape
            .iter()
            .filter(|(d, _, _)| *d == 2)
            .map(|(_, _, name)| name.clone().unwrap())
            .collect::<Vec<_>>(),
        vec![NAME_LEVEL, NAME_NAME, NAME_RACE],
        "Backdrop 下三 TEXT 名序"
    );
}

/// 真档帧树：容器帧 `LoadingMeleePlayerContainer`（+0x1b8）在编译树内。
#[test]
fn real_loading_tree_has_player_container() {
    let (dfa, faces, defs) = definitions();
    let compiler = defs.compiler().expect("编译器");
    let tree = compiler
        .build("Loading", &dfa, &faces)
        .expect("Loading 定义树");
    let node = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let _root = arena.build_from_defs(&node);
    let container = arena
        .find_child("LoadingMeleePlayerContainer")
        .expect("+0x1b8 容器（13 绑定表末项）");
    assert_eq!(
        arena.body(container).fdf_kind.as_deref(),
        Some("FRAME"),
        "容器帧类型"
    );
}

// ─────────────────────────
// 锚③：逐行绑定（全在场/缺项/建时就绪/隔离/锚高）
// ─────────────────────────

/// 真档同构投影去掉某一具名声明（递归删；嵌套层同理）。
fn row_def_without(name: &str) -> DefNode {
    fn prune(n: &mut DefNode, name: &str) {
        n.children.retain(|c| c.name.as_deref() != Some(name));
        for c in &mut n.children {
            prune(c, name);
        }
    }
    let mut def = binding_station_def();
    prune(&mut def, name);
    def
}

fn container_arena() -> (FrameArena, FrameId) {
    let mut arena = FrameArena::new();
    let defs = DefNode {
        fdf_kind: Some("FRAME".into()),
        tree_id: None,
        name: Some("Loading".into()),
        children: vec![DefNode {
            fdf_kind: Some("FRAME".into()),
            tree_id: None,
            name: Some("LoadingMeleePlayerContainer".into()),
            children: vec![],
        }],
    };
    let _root = arena.build_from_defs(&defs);
    let c = arena
        .find_child("LoadingMeleePlayerContainer")
        .expect("容器");
    (arena, c)
}

fn bound_count(events: &[BandEvent]) -> usize {
    events
        .iter()
        .filter(|e| matches!(e, BandEvent::SubframeBound { .. }))
        .count()
}

/// 四站全在场：四写回＋成功尾虚调隐藏 ReadyHighlight（行初始未就绪）。
#[test]
fn append_row_full_present_hides_highlight() {
    let (mut arena, c) = container_arena();
    let mut band = LoadingBand::new(Some(c));
    let events = band.append_row(&mut arena, BandPass::Ordinary, &PlayerRecord::new(3), 0.02);
    assert_eq!(bound_count(&events), 4, "四站全绑");
    let names: Vec<&'static str> = events
        .iter()
        .filter_map(|e| match e {
            BandEvent::SubframeBound { name, .. } => Some(*name),
            _ => None,
        })
        .collect();
    assert_eq!(
        names,
        vec![NAME_READY_HIGHLIGHT, NAME_LEVEL, NAME_NAME, NAME_RACE],
        "站序＝表序"
    );
    let hide = events
        .iter()
        .filter(|e| matches!(e, BandEvent::ReadyHighlightHidden { .. }))
        .count();
    assert_eq!(hide, 1, "成功尾虚调 vt+0xd0 一次");
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, BandEvent::ReadyHighlightShown { .. })),
        "未就绪行不显示（E-0287D ⑥ 裁决：构建成功＝隐藏）"
    );
    assert_eq!(band.rows.len(), 1);
    let row = &band.rows[0];
    assert_eq!(row.player_id, 3);
    assert!(!row.highlight_visible);
    for f in [FIELD_READY_HIGHLIGHT, FIELD_LEVEL, FIELD_NAME, FIELD_RACE] {
        assert!(row.field(f).is_some(), "+{f:#x} 已挂");
    }
    // 行帧挂在容器下（FUN_6f0909c0 父=+0x1b8）。
    assert_eq!(arena.parent(row.frame), Some(c));
    assert_eq!(
        arena.body(row.frame).vt_main,
        war3::fdf::slot55::loading_targets::PLAYER_SLOT_VT,
        "行对象 vtable 0x6f983570"
    );
}

/// 四项分别缺失：miss 写回不回滚（其余三项仍挂）、行创建中止、不入数组。
#[test]
fn append_row_missing_station_aborts() {
    for missing in [NAME_READY_HIGHLIGHT, NAME_LEVEL, NAME_NAME, NAME_RACE] {
        let (mut arena, c) = container_arena();
        let mut band = LoadingBand::new(Some(c));
        let def = row_def_without(missing);
        let events = band.append_row_with_def(
            &mut arena,
            BandPass::Ordinary,
            &PlayerRecord::new(5),
            0.02,
            Some(&def),
        );
        let missed: Vec<&'static str> = events
            .iter()
            .filter_map(|e| match e {
                BandEvent::SubframeMissed { name, .. } => Some(*name),
                _ => None,
            })
            .collect();
        assert_eq!(missed, vec![missing], "缺项上报限该站");
        assert_eq!(bound_count(&events), 3, "{missing} 缺时其余三项仍写回");
        let aborts: Vec<(u8, usize)> = events
            .iter()
            .filter_map(|e| match e {
                BandEvent::RowAborted { missing, .. } => Some((5, *missing)),
                _ => None,
            })
            .collect();
        assert_eq!(aborts, vec![(5, 1)], "{missing} 缺→槽55 ret 0→行中止");
        assert!(band.rows.is_empty(), "中止行不入 +0x1c4 数组");
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, BandEvent::ReadyHighlightHidden { .. })),
            "失败支不执行尾虚调"
        );
    }
}

/// 建时就绪（+0x268==1）：隐藏后显（FUN_6f2e8b10(1) 建时支）。
#[test]
fn append_row_build_ready_shows_after_hide() {
    let (mut arena, c) = container_arena();
    let mut band = LoadingBand::new(Some(c));
    let events = band.append_row(
        &mut arena,
        BandPass::Ordinary,
        &PlayerRecord::new(2).ready_at_build(true),
        0.02,
    );
    let seq: Vec<&str> = events
        .iter()
        .filter_map(|e| match e {
            BandEvent::ReadyHighlightHidden { .. } => Some("hide"),
            BandEvent::ReadyHighlightShown { source, .. } => {
                assert_eq!(*source, HighlightSource::BuildReady);
                Some("show")
            }
            _ => None,
        })
        .collect();
    assert_eq!(seq, vec!["hide", "show"], "先隐（槽55）后就绪显（+0x268）");
    assert!(band.rows[0].highlight_visible);
}

/// 两行同名隔离：粗键=行玩家 id（E-0287D 事实⑥）；帧互异、父子各归各行。
#[test]
fn two_rows_same_names_are_isolated() {
    let (mut arena, c) = container_arena();
    let mut band = LoadingBand::new(Some(c));
    band.append_row(&mut arena, BandPass::Ordinary, &PlayerRecord::new(3), 0.02);
    band.append_row(&mut arena, BandPass::Ordinary, &PlayerRecord::new(7), 0.02);
    assert_eq!(band.rows.len(), 2);

    let name3 = arena.find_child_scoped(3, NAME_NAME).expect("行 3 名帧");
    let name7 = arena.find_child_scoped(7, NAME_NAME).expect("行 7 名帧");
    assert_ne!(name3, name7, "同名两行取到不同帧");
    // 真档嵌套形：三 TEXT 父＝本行 Backdrop（非行根）。
    let backdrop3 = arena
        .find_child_scoped(3, NAME_BACKDROP)
        .expect("行 3 Backdrop");
    let backdrop7 = arena
        .find_child_scoped(7, NAME_BACKDROP)
        .expect("行 7 Backdrop");
    assert_eq!(
        arena.parent(name3),
        Some(backdrop3),
        "名帧归行 3 的 Backdrop"
    );
    assert_eq!(
        arena.parent(name7),
        Some(backdrop7),
        "名帧归行 7 的 Backdrop"
    );
    assert_eq!(arena.parent(backdrop3), Some(band.rows[0].frame));
    assert_eq!(arena.parent(backdrop7), Some(band.rows[1].frame));
    assert_ne!(backdrop3, backdrop7, "同名两行取到不同 Backdrop");
    // 全局桶（槽55 旧形粗键=0）不被行名污染。
    assert_eq!(arena.find_child(NAME_NAME), None, "无作用域查名不命中行名");
    // 四站各自按粗键命中各自行。
    for (id, row) in [(3u32, &band.rows[0]), (7u32, &band.rows[1])] {
        for (name, field) in [
            (NAME_READY_HIGHLIGHT, FIELD_READY_HIGHLIGHT),
            (NAME_LEVEL, FIELD_LEVEL),
            (NAME_NAME, FIELD_NAME),
            (NAME_RACE, FIELD_RACE),
        ] {
            assert_eq!(
                arena.find_child_scoped(id, name),
                row.field(field),
                "行 {id} 的 {name} 归属本行"
            );
        }
    }
}

/// 锚与高度累计：y 逐行递减、acc 逐行累加，步长 `h-0.001875`。
#[test]
fn anchor_and_height_accumulate() {
    let (mut arena, c) = container_arena();
    let mut band = LoadingBand::new(Some(c));
    let heights = [0.02f32, 0.03, 0.04];
    for (i, h) in heights.iter().enumerate() {
        band.append_row(
            &mut arena,
            BandPass::Ordinary,
            &PlayerRecord::new(10 + i as u8),
            *h,
        );
    }
    let step = |h: f32| h - ROW_SPACING;
    assert_eq!(band.rows[0].y, 0.0, "首行锚 y=累计起点 0");
    assert_eq!(band.rows[1].y, -step(heights[0]));
    assert_eq!(band.rows[2].y, -(step(heights[0]) + step(heights[1])));
    let acc: f32 = heights.iter().map(|h| step(*h)).sum();
    assert!((band.height_acc - acc).abs() < 1e-9, "累计高=Σ(h-0.001875)");
    assert!((band.y + acc).abs() < 1e-9, "y 与累计高同量反向");
    assert_eq!(band.rows[1].height, heights[1], "行高=显式输入");
}

/// 容量：量子未装（+0x1c8==0 → FUN_6f2afc10 体未取）按最小所需承载并标记；
/// 量子已装时按原版「向上取整到量子倍数」。
#[test]
fn capacity_growth_quantum() {
    let (mut arena, c) = container_arena();
    let mut band = LoadingBand::new(Some(c));
    let ev = band.append_row(&mut arena, BandPass::Ordinary, &PlayerRecord::new(1), 0.02);
    assert!(
        ev.contains(&BandEvent::CapacityGrown {
            from: 0,
            to: 1,
            quantum_pending: true,
        }),
        "量子源未取＝最小所需 + pending 旗"
    );

    let (mut arena2, c2) = container_arena();
    let mut band2 = LoadingBand::new(Some(c2));
    band2.growth_quantum = 4;
    let mut last = Vec::new();
    for id in 0..5u8 {
        last = band2.append_row(
            &mut arena2,
            BandPass::Ordinary,
            &PlayerRecord::new(id),
            0.02,
        );
    }
    assert!(
        last.contains(&BandEvent::CapacityGrown {
            from: 4,
            to: 8,
            quantum_pending: false,
        }),
        "第 5 行：needed=5，量子 4 → 上取整 8"
    );
    assert_eq!(band2.capacity, 8);
    assert_eq!(band2.rows.len(), 5);
}

// ─────────────────────────
// 锚④：就绪消费（事实⑨ `FUN_6f2e7960` 全序）
// ─────────────────────────

/// 分帧追加：只消费未读段；未知 id 无匹配仍推进；重复 id 重复广播。
#[test]
fn ready_stream_incremental_unknown_and_duplicate() {
    let (mut arena, c) = container_arena();
    let mut band = LoadingBand::new(Some(c));
    band.append_row(&mut arena, BandPass::Ordinary, &PlayerRecord::new(3), 0.02);
    band.append_row(&mut arena, BandPass::Ordinary, &PlayerRecord::new(7), 0.02);

    assert!(band.consume_ready(0).is_empty(), "无就绪字节零动作");

    assert_eq!(band.push_ready(&[3]), 1);
    let ev = band.consume_ready(0);
    assert_eq!(
        ev,
        vec![
            BandEvent::ReadyHighlightShown {
                player_id: 3,
                frame: band.rows[0].ready_highlight().unwrap().0,
                source: HighlightSource::ReadyStream { index: 0 },
            },
            BandEvent::ReadyConsumed { from: 0, to: 1 },
        ]
    );
    assert!(band.rows[0].highlight_visible);
    assert!(!band.rows[1].highlight_visible);
    assert_eq!(band.cursor, 1);

    // 未知 id：无匹配行，游标仍推进（原版遍历后无条件写 +0x1cc=+0x1d4）。
    assert_eq!(band.push_ready(&[9]), 2);
    let ev = band.consume_ready(0);
    assert_eq!(ev, vec![BandEvent::ReadyConsumed { from: 1, to: 2 }]);

    // 重复 id：去重不入流（E-0287EV2 事实⑬ 两写站去重幂等；R149 直 extend
    // 承载随证勘正——重复字节不再入流，只广播一次）。
    assert_eq!(band.push_ready(&[7, 7]), 3, "去重幂等：同槽号不重复 append");
    let ev = band.consume_ready(0);
    let shows: Vec<(u8, u32)> = ev
        .iter()
        .filter_map(|e| match e {
            BandEvent::ReadyHighlightShown {
                player_id,
                source: HighlightSource::ReadyStream { index },
                ..
            } => Some((*player_id, *index)),
            _ => None,
        })
        .collect();
    assert_eq!(shows, vec![(7, 2)], "重复字节单次广播（去重后）");
    assert_eq!(band.cursor, 3);
    // 已消费段不重放。
    assert!(band.consume_ready(0).is_empty());
}

/// 门 `+0x1e4`：非 0（自定义装载屏资产在场路）保留游标零广播；重开续消费。
#[test]
fn ready_gate_closed_preserves_cursor() {
    let (mut arena, c) = container_arena();
    let mut band = LoadingBand::new(Some(c));
    band.append_row(&mut arena, BandPass::Ordinary, &PlayerRecord::new(3), 0.02);
    band.push_ready(&[3]);
    let ev = band.consume_ready(1);
    assert_eq!(
        ev,
        vec![BandEvent::ReadyGateClosed {
            cursor: 0,
            count: 1,
        }]
    );
    assert_eq!(band.cursor, 0, "门关不动游标");
    assert!(!band.rows[0].highlight_visible);
    let ev = band.consume_ready(0);
    assert_eq!(
        ev.last(),
        Some(&BandEvent::ReadyConsumed { from: 0, to: 1 }),
        "重开从原游标续消费"
    );
    assert!(band.rows[0].highlight_visible);
}

// ─────────────────────────
// 锚⑤：释放分工（事实⑪）+ 重建零脏引用
// ─────────────────────────

/// 持有者清空：数组与三元清零，行帧归帧树（不销毁）。
#[test]
fn clear_drops_references_not_frames() {
    let (mut arena, c) = container_arena();
    let mut band = LoadingBand::new(Some(c));
    band.append_row(&mut arena, BandPass::Ordinary, &PlayerRecord::new(3), 0.02);
    band.push_ready(&[3]);
    band.consume_ready(0);
    let row_frame = band.rows[0].frame;
    assert_eq!(band.clear(), vec![BandEvent::Cleared { rows: 1 }]);
    assert!(band.rows.is_empty());
    assert_eq!((band.capacity, band.cursor), (0, 0));
    assert!(
        arena.alive(row_frame),
        "行对象本体由帧树持有（不随清空销毁）"
    );
    assert!(!band.is_released(), "清空≠删除");
}

/// 带删除：两 tag 释放后报废（再用=结构化拒绝）；同容器重建从零起算。
#[test]
fn release_then_rebuild_has_no_dirty_refs() {
    let (mut arena, c) = container_arena();
    let mut band = LoadingBand::new(Some(c));
    band.append_row(&mut arena, BandPass::Ordinary, &PlayerRecord::new(3), 0.02);
    band.append_row(&mut arena, BandPass::Ordinary, &PlayerRecord::new(7), 0.02);
    band.push_ready(&[3, 7]);
    let row_frame = band.rows[0].frame;
    assert_eq!(
        band.release(),
        vec![BandEvent::Released {
            rows: 2,
            stream_bytes: 2,
        }]
    );
    assert!(band.is_released());
    assert_eq!(band.ready_count(), 0, "+0x1d8 流已释放");
    assert_eq!(
        band.consume_ready(0),
        vec![BandEvent::UseAfterRelease],
        "释放后消费=结构化拒绝"
    );
    assert_eq!(
        band.append_row(&mut arena, BandPass::Ordinary, &PlayerRecord::new(4), 0.02),
        vec![BandEvent::UseAfterRelease]
    );
    assert!(arena.alive(row_frame), "行帧仍归帧树");

    // 重建（新 CLoading 带）：无旧行/旧游标/旧流残留。
    let mut fresh = LoadingBand::new(Some(c));
    let ev = fresh.append_row(&mut arena, BandPass::Ordinary, &PlayerRecord::new(4), 0.02);
    assert_eq!(bound_count(&ev), 4);
    assert_eq!(fresh.rows.len(), 1);
    assert_eq!(fresh.cursor, 0);
    assert_eq!(fresh.ready_count(), 0);
    assert_eq!(fresh.rows[0].y, 0.0, "锚起算不复用旧累计");
}

// ─────────────────────────
// 锚⑥：真档帧树上的整环（容器＋行子树来自生效 FDF）
// ─────────────────────────

/// 生效档 `Loading` 编译树取容器 → 真 `LoadingPlayerSlot` 子树投影建行 →
/// 四站命中 → 就绪广播；行帧挂容器、子帧按行粗键隔离。
#[test]
fn real_tree_rows_bind_and_light() {
    let (dfa, faces, defs) = definitions();
    let compiler = defs.compiler().expect("编译器");
    let tree = compiler
        .build("Loading", &dfa, &faces)
        .expect("Loading 定义树");
    let mut arena = FrameArena::new();
    let _root = arena.build_from_defs(&def_node_from_tree(&tree, tree.root()));
    let container = arena
        .find_child("LoadingMeleePlayerContainer")
        .expect("+0x1b8 容器");

    let row_tree = compiler
        .build(NAME_ROW, &dfa, &faces)
        .expect("LoadingPlayerSlot 定义树");
    let row_def = def_node_from_tree(&row_tree, row_tree.root());

    let mut band = LoadingBand::new(Some(container));
    for (i, id) in [1u8, 4u8].iter().enumerate() {
        let ev = band.append_row_with_def(
            &mut arena,
            BandPass::Ordinary,
            &PlayerRecord::new(*id),
            0.02 + i as f32 * 0.001,
            Some(&row_def),
        );
        assert_eq!(bound_count(&ev), 4, "真档子树四站全绑");
        assert!(
            !ev.iter().any(|e| matches!(e, BandEvent::RowAborted { .. })),
            "真档声明齐全不中止"
        );
    }
    // 行帧是容器的子帧（`FUN_6f0909c0` 父=+0x1b8）。
    let kids = arena.children(container);
    for row in &band.rows {
        assert!(kids.contains(&row.frame), "行帧挂容器");
        // 真档行子树嵌套形：root 两直接子帧（ReadyHighlight＋Backdrop），
        // 三 TEXT 挂 Backdrop 下（生效档 `Loading.fdf` 实测）。
        let coarse = u32::from(row.player_id);
        let sub = arena.children(row.frame);
        assert_eq!(sub.len(), 2, "行根 2 直接子帧（ReadyHighlight＋Backdrop）");
        let backdrop = arena
            .find_child_scoped(coarse, NAME_BACKDROP)
            .expect("行内 Backdrop 帧（粗键登记同作用域）");
        assert!(sub.contains(&backdrop), "Backdrop 属本行");
        let texts: Vec<FrameId> = arena.children(backdrop);
        assert_eq!(texts.len(), 3, "Backdrop 下三 TEXT（Level/Name/Race）");
        for offset in [FIELD_LEVEL, FIELD_NAME, FIELD_RACE] {
            let f = row.field(offset).expect("站字段已写");
            assert!(texts.contains(&f), "三 TEXT 父＝Backdrop（真档嵌套）");
        }
        assert_eq!(
            arena.find_child_scoped(coarse, NAME_NAME),
            row.field(FIELD_NAME)
        );
    }
    // 就绪广播：只亮 4 号行。
    band.push_ready(&[4]);
    let ev = band.consume_ready(0);
    let shown: Vec<u8> = ev
        .iter()
        .filter_map(|e| match e {
            BandEvent::ReadyHighlightShown { player_id, .. } => Some(*player_id),
            _ => None,
        })
        .collect();
    assert_eq!(shown, vec![4]);
    assert!(!band.rows[0].highlight_visible);
    assert!(band.rows[1].highlight_visible);
    let highlighted = band.rows[1].ready_highlight().expect("+0x174");
    assert_eq!(
        arena.parent(highlighted),
        Some(band.rows[1].frame),
        "高亮帧属本行"
    );
}
