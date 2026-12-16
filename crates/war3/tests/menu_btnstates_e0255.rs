//! 菜单按钮交互态显示链消费（E-0255 取证增补二 事实①–⑧；菜单台账 R428）。
//!
//! 消费面＝[`war3::render::walk_screen_with_control_state_xy`]：
//! - 四态选板绑定面换绑（enabled∧pushed→`ControlPushedBackdrop`＝事实⑤
//!   [+0x1c0] 选板；¬enabled∧pushed→`ControlDisabledPushedBackdrop`＝[+0x1c8]）；
//! - 槽五 HIGHLIGHT 面发射（门=enabled∧hover＝事实⑤ child1 显门；单 quad
//!   填满宿主＝事实④ bd750；`HighlightAlphaFile`/`HighlightAlphaMode` ADD=3
//!   ＝事实⑧ 语料面）；
//! - `ButtonPushedTextOffset` def 值钉（事实⑥/⑧：Standard 链=-0.002/-0.003、
//!   EscMenu 链=0.002/-0.002；菜单侧运行期消费站未定位＝事实⑦沿留）。
//!
//! 语料门＝`testdata/WarcraftIIIFrozenThrone`（Game.dll `e04d1716…0c3a` 基线）；
//! 真档链＝FrameDef.toc→MainMenuFrame（同 `frameui_e0216` 配方）。全量未跑
//! （多窗口令）。

use std::path::Path;

use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::{LayoutRect, UiScale};
use war3::fdf::tree::{Definitions, FrameTree, Node};
use war3::fdf::value::ValueFaces;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;
use war3::render::{
    backdrop_background, control_mouse_over_highlight, control_state_backdrop4,
    highlight_alpha_file, highlight_alpha_mode, walk_screen_with_control_state_xy, DrawList,
};

mod common;
use common::sha256;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

const NORMAL_BG: &str = r"UI\Widgets\Glues\GlueScreen-Button1-BackdropBackground.blp";
const NORMAL_BORDER: &str = r"UI\Widgets\Glues\GlueScreen-Button1-BackdropBorder.blp";
const PUSHED_BORDER: &str = r"UI\Widgets\Glues\GlueScreen-Button1-BackdropBorder-Down.blp";
const DISABLED_BG: &str = r"UI\Widgets\Glues\GlueScreen-Button1-BackdropBackground-Disabled.blp";
const DISABLED_PUSHED_BORDER: &str =
    r"UI\Widgets\Glues\GlueScreen-Button1-BackdropBorder-DisabledDown.blp";
const HIGHLIGHT_TEX: &str = r"UI\Widgets\BattleNet\bnet-button01-highlight-mouse.blp";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn read_corpus_or_skip(path: &str, expect_sha: &str) -> Option<Vec<u8>> {
    let p = Path::new(INSTALL).join(path);
    if !p.exists() {
        println!("skip-with-reason：缺基准语料 {path}（真档链锚不适用）");
        return None;
    }
    let data = std::fs::read(&p).expect("读取失败");
    assert_eq!(hex(&sha256(&data)), expect_sha, "{path} 哈希与登记不符");
    Some(data)
}

/// 真档全链（FrameDef.toc→MainMenuFrame→arena；frameui_e0216 配方同源）。
fn menu_chain() -> Option<(FrameTree, FrameArena, FrameId)> {
    let game = read_corpus_or_skip("Game.dll", GAME_DLL_SHA256)?;
    if !Path::new(INSTALL).join("war3.mpq").exists() {
        println!("skip-with-reason：缺基准语料 war3.mpq（真档链锚不适用）");
        return None;
    }
    let pe = PeImage::parse(&game).expect("Game.dll PE 解析");
    let dfa = Dfa::from_pe(&pe).expect("DFA");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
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
    paths.extend(
        [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        ]
        .map(str::to_owned),
    );
    let defs = Definitions::from_archive(&mut archive, &crypt, &paths).expect("语料装载");
    let compiler = defs.compiler().expect("编译器");
    let tree = compiler
        .build("MainMenuFrame", &dfa, &faces)
        .expect("MainMenuFrame 定义树");
    let def_root = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root = arena.build_from_defs(&def_root);
    Some((tree, arena, root))
}

const HOST: LayoutRect = LayoutRect { c: [0.0, 0.0, 600.0, 800.0] };

fn walk_states(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    hover: &[FrameId],
    pressed: &[FrameId],
) -> DrawList {
    walk_screen_with_control_state_xy(
        arena,
        tree,
        root,
        HOST,
        UiScale::uniform(800.0),
        |n| backdrop_background(n).map(str::to_owned),
        &[],
        hover,
        pressed,
        None,
        None,
    )
}

/// 按帧名取定义树节点（walker `node_of_frame` 同名解析面）。
fn node_by_name<'a>(tree: &'a FrameTree, name: &str) -> Option<&'a Node> {
    tree.nodes().iter().find(|n| n.name.as_deref() == Some(name))
}

fn num_at(node: &Node, prop: &str, i: usize) -> f32 {
    let v = node
        .properties
        .iter()
        .rev()
        .find(|p| p.name == prop)
        .unwrap_or_else(|| panic!("{prop} 应在档"));
    war3::fdf::value::value_float(
        v.values
            .get(i)
            .expect("{prop}[{i}] 应在档"),
    )
    .expect("float 值形（`f` 后缀按 strtof 语义剥离＝fdf::value_float 单源）") as f32
}

/// T0：五绑定/Offset 属性读取面钉值（E-0255 取证增补二 事实⑤⑥⑧——语料
/// `StandardButtonTemplate`（TEXTBUTTON，主菜单按钮 INHERITS 源）全档直对）。
#[test]
fn t0_button_binding_attrs_corpus_pins() {
    let Some((tree, _arena, _root)) = menu_chain() else {
        return;
    };
    let node = node_by_name(&tree, "SinglePlayerButton")
        .expect("按钮实例在树（INHERITS 施加后属性合并进实例节点）");
    // 四态选板绑定名。
    assert_eq!(
        control_state_backdrop4(node, true, false),
        Some("ButtonBackdropTemplate")
    );
    assert_eq!(
        control_state_backdrop4(node, true, true),
        Some("ButtonPushedBackdropTemplate")
    );
    assert_eq!(
        control_state_backdrop4(node, false, false),
        Some("ButtonDisabledBackdropTemplate")
    );
    // 禁用∧按压绑定缺席＝语料实测（StandardButtonTemplate 无
    // `ControlDisabledPushedBackdrop` 声明）——原版空槽不换面（[+0x1c8]=0
    // 选板体不切），产品以两态 pick 回退承载（walk.rs control_backdrop_face_node）。
    assert_eq!(control_state_backdrop4(node, false, true), None);
    // 槽五绑定＝HIGHLIGHT 子帧名（0x12 门↔型名对合）。
    assert_eq!(
        control_mouse_over_highlight(node),
        Some("ButtonMouseOverHighlightTemplate")
    );
    // HIGHLIGHT 面纹理/混合（StandardButtonMouseOverHighlightTemplate 语料）。
    let hi = node_by_name(&tree, "ButtonMouseOverHighlightTemplate")
        .or_else(|| node_by_name(&tree, "StandardButtonMouseOverHighlightTemplate"))
        .expect("HIGHLIGHT 模板在装载档");
    assert_eq!(highlight_alpha_file(hi), Some(HIGHLIGHT_TEX));
    assert_eq!(highlight_alpha_mode(hi), 3);
    // ButtonPushedTextOffset def 对（Standard 链=-0.002/-0.003；事实⑥ t8 def+0x19c/0x1a0）。
    assert!((num_at(node, "ButtonPushedTextOffset", 0) - (-0.002)).abs() < 1e-6);
    assert!((num_at(node, "ButtonPushedTextOffset", 1) - (-0.003)).abs() < 1e-6);
    // ControlStyle=悬停高亮旗（语料 `AUTOTRACK|HIGHLIGHTONMOUSEOVER`——事实⑧ 同名面）。
    let style = node
        .properties
        .iter()
        .rev()
        .find(|p| p.name == "ControlStyle")
        .expect("ControlStyle 在档");
    assert!(
        style
            .values
            .iter()
            .any(|v| matches!(v, war3::fdf::Value::Str(s) if s.contains("HIGHLIGHTONMOUSEOVER"))),
        "HIGHLIGHTONMOUSEOVER 旗在档"
    );
}

/// T1：常态走查＝常态面在档、态差量贴图零入表。
#[test]
fn t1_normal_walk_face_textures() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    let list = walk_states(&arena, &tree, root, &[], &[]);
    assert!(
        list.textures.iter().any(|t| t.ends_with(NORMAL_BG)),
        "常态背景贴图应入表（E-0223 消费注记二既档面）"
    );
    assert!(
        list.textures.iter().any(|t| t.ends_with(NORMAL_BORDER)),
        "常态边框贴图应入表"
    );
    assert!(
        !list.textures.iter().any(|t| t.ends_with(PUSHED_BORDER)),
        "常态走查零按压边框"
    );
    assert!(
        !list.textures.iter().any(|t| t.ends_with(DISABLED_BG)),
        "常态走查零禁用贴图"
    );
    assert!(
        !list
            .textures
            .iter()
            .any(|t| t.ends_with("bnet-button01-highlight-mouse.blp")),
        "常态走查零高亮贴图"
    );
}

/// T2：悬停走查＝HIGHLIGHT 面（单 quad 填满宿主＋texture_modes 档 3）。
#[test]
fn t2_hover_emits_highlight_face() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    let button = arena
        .find_child("SinglePlayerButton")
        .expect("SinglePlayerButton 不在 MainMenuFrame 树（语料面漂移？）");
    let base = walk_states(&arena, &tree, root, &[], &[]);
    let hovered = walk_states(&arena, &tree, root, &[button], &[]);
    // 贴图差量＝恰一 HIGHLIGHT 纹理新入表，模式档=ADD 3。
    let hi_idx = hovered
        .textures
        .iter()
        .position(|t| t.ends_with("bnet-button01-highlight-mouse.blp"))
        .expect("悬停走查应发射 HIGHLIGHT 贴图");
    assert_eq!(
        hovered.texture_modes[hi_idx], 3,
        "HighlightAlphaMode ADD=3（E-0085⑤/E-0100；语料事实⑧）"
    );
    assert!(
        !base
            .textures
            .iter()
            .any(|t| t.ends_with("bnet-button01-highlight-mouse.blp")),
        "非悬停零高亮"
    );
    // 携该纹理的 quad 恰 1（原版=惰性建后单 quad 直发——事实④）。
    let quads: Vec<_> = hovered
        .quads
        .iter()
        .filter(|q| q.texture == hi_idx as u32)
        .collect();
    assert_eq!(quads.len(), 1, "HIGHLIGHT 面=单 quad");
    // 几何=填满宿主矩形（bd750 SetAllPoints——事实④；∩全屏裁剪有正面积）。
    let q = quads[0];
    assert!(
        (q.dst[2] - q.dst[0]).abs() > 1.0 && (q.dst[3] - q.dst[1]).abs() > 1.0,
        "高亮 quad 有正面积 dst={:?}",
        q.dst
    );
    assert!(
        q.dst[0] >= 0.0 && q.dst[1] >= 0.0 && q.dst[2] <= 800.0 && q.dst[3] <= 600.0,
        "高亮 quad 在宿主内 dst={:?}",
        q.dst
    );
    // UV=全矩形（FILETEXTURE 拉伸——E-0100 FILETEXTURE=3）。
    assert_eq!(q.uv, [0.0, 0.0, 1.0, 1.0]);
}

/// T3：按压走查＝换绑 Pushed 绑定面（差量=边框贴图 -Down——语料事实⑧族）。
/// 同屏其余按钮维持常态面（对照=常态边框 quad 数下降、按压边框 quad 数>0）。
#[test]
fn t3_pressed_swaps_to_pushed_face() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    let button = arena.find_child("SinglePlayerButton").expect("按钮在树");
    let base = walk_states(&arena, &tree, root, &[], &[]);
    let pressed = walk_states(&arena, &tree, root, &[], &[button]);
    let count = |list: &DrawList, suffix: &str| -> usize {
        list.quads
            .iter()
            .filter(|q| {
                list.textures
                    .get(q.texture as usize)
                    .is_some_and(|t| t.ends_with(suffix))
            })
            .count()
    };
    let normal_base = count(&base, NORMAL_BORDER);
    let normal_pressed = count(&pressed, NORMAL_BORDER);
    let pushed = count(&pressed, PUSHED_BORDER);
    assert!(pushed > 0, "按压走查应出 -Down 边框 quad");
    assert!(
        normal_pressed < normal_base,
        "按压钮的常态边框 quad 应退场（base={normal_base} pressed={normal_pressed}）"
    );
}

/// T4：禁用∧按压＝Standard 链空槽回落（`ControlDisabledPushedBackdrop` 绑定
/// 缺席＝语料实测；原版选板体 [+0x1c8]==0 不切＝当前面维持＝禁用面——产品
/// 两态 pick 回退承载；EscMenu 链的 DisabledPushed 全档面归 e0255 事实⑧钉）。
#[test]
fn t4_disabled_pressed_falls_back_to_disabled_face() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    let button = arena.find_child("SinglePlayerButton").expect("按钮在树");
    let list = walk_screen_with_control_state_xy(
        &arena,
        &tree,
        root,
        HOST,
        UiScale::uniform(800.0),
        |n| backdrop_background(n).map(str::to_owned),
        &[button],
        &[],
        &[button],
        None,
        None,
    );
    assert!(
        list.textures.iter().any(|t| t.ends_with(DISABLED_BG)),
        "禁用∧按压回落=禁用面背景"
    );
    assert!(
        !list.textures.iter().any(|t| t.ends_with(PUSHED_BORDER)),
        "禁用∧按压零启用按压边框"
    );
    assert!(
        !list
            .textures
            .iter()
            .any(|t| t.ends_with(DISABLED_PUSHED_BORDER)),
        "禁用∧按压零 DisabledPushed 边框（Standard 链绑定缺席）"
    );
}

/// T5：禁用∧悬停＝零 HIGHLIGHT（门=enabled∧hover——事实⑤ 隐支）。
#[test]
fn t5_disabled_hover_no_highlight() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    let button = arena.find_child("SinglePlayerButton").expect("按钮在树");
    let list = walk_screen_with_control_state_xy(
        &arena,
        &tree,
        root,
        HOST,
        UiScale::uniform(800.0),
        |n| backdrop_background(n).map(str::to_owned),
        &[button],
        &[button],
        &[],
        None,
        None,
    );
    assert!(
        !list
            .textures
            .iter()
            .any(|t| t.ends_with("bnet-button01-highlight-mouse.blp")),
        "禁用悬停零高亮面（隐支）"
    );
}

/// T6：EscMenu 链钉值复证（事实⑧：EscMenuButtonTemplate Offset=0.002f -0.002f、
/// 槽五绑定=ButtonMouseOverHighlightTemplate；War3Patch 生效档覆盖装载面——
/// E-0130 生效链＝键降序 Patch 先查）。
#[test]
fn t6_esc_menu_chain_offset_pin() {
    let Some(game) = read_corpus_or_skip("Game.dll", GAME_DLL_SHA256) else {
        return;
    };
    let pe = PeImage::parse(&game).expect("PE 解析");
    let dfa = Dfa::from_pe(&pe).expect("DFA");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
    let crypt = CryptTable::new();
    if !Path::new(INSTALL).join("War3Patch.mpq").exists() {
        println!("skip-with-reason：缺 War3Patch.mpq（EscMenu 模板生效档钉值面）");
        return;
    }
    let mut patch = Archive::open(&Path::new(INSTALL).join("War3Patch.mpq")).expect("patch");
    // 生效档单文档装载（EscMenuButtonTemplate 无外部 INHERITS 依赖——语料
    // 实测 EscMenuTemplates.fdf 自含其模板族）。
    let defs = Definitions::from_archive(
        &mut patch,
        &crypt,
        ["UI\\FRAMEDEF\\UI\\ESCMENUTEMPLATES.FDF"],
    )
    .expect("EscMenuTemplates.fdf（War3Patch 生效档）装载");
    let compiler = defs.compiler().expect("编译器");
    let tree = compiler
        .build("EscMenuButtonTemplate", &dfa, &faces)
        .expect("EscMenuButtonTemplate 定义树（War3Patch 生效档）");
    let root_node = tree.node(tree.root()).expect("根节点");
    assert_eq!(
        control_mouse_over_highlight(&root_node),
        Some("ButtonMouseOverHighlightTemplate"),
        "EscMenu 槽五绑定（E-0255 取证增补一 槽五对合复证）"
    );
    assert!((num_at(&root_node, "ButtonPushedTextOffset", 0) - 0.002).abs() < 1e-6);
    assert!((num_at(&root_node, "ButtonPushedTextOffset", 1) - (-0.002)).abs() < 1e-6);
}
