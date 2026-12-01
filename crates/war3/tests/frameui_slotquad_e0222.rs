//! S2 SlotQuadEval 迁移语义锚（E-0222 消费刀：render/frameui.rs 六求值器引擎）。
//!
//! 证据：docs/evidence/e0222.md（①槽表按 from 索引+哨兵落穿、②六求值器精确
//! 算术、③SetPoint 写方=槽按 from 写入/锚对象 id=to/y 零翻转）+ E-0216（槽9
//! 绘制序 DrawList 面）+ E-0140/E-0143（anchor_x/anchor_y 九宫求值）。
//!
//! 断言面（循 frameui_e0216 真档先例；语料缺失显式 skip-with-reason）：
//! 1. **解锁**：E-0216 消费注记「中行/中列锚不可解帧」——真档 MainMenu.fdf
//!    `RealmSelectCancelBackdrop`（原文 `SetPoint RIGHT,"RealmSelectOKBackdrop",
//!    LEFT,−0.02,0`＝from 5/to 3）在旧 QuadEval 近似模型（匹配键=to）下正交轴
//!    无显式锚→哨兵失败不出 quad；迁移 SlotQuadEval（匹配键=from 槽）后经
//!    C3 显式（模板 {2,5,8}∩槽5）+MidY 显式（模板 {3,4,5}∩槽5）+反射/半尺寸
//!    derive 支出 quad（E-0222② 证据行归因）。
//! 2. **from≠to 链语义**：`BattleNetBackdrop` 族（from=2/to=8）矩形按 E-0222
//!    ②③：c2 显式=offY+相对帧 c0（末行 to 的 Y 求值）、c0=c2−h（edge_synth
//!    半尺寸支）、c1=2·MidX−c3（反射）——E-0216 观测的「约一钮高」垂直重叠
//!    消失（残留 0.005×800=4px 描边嵌套带）。
//! 3. **已证形不变**：from=to 帧（SP to=2、OK to=0）矩形与 E-0216 已证像素
//!    期望同值（容差 0.01；六求值器与旧近似在同锚形下逐支对合）。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, FrameTree};
use war3::fdf::value::ValueFaces;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;
use war3::render::{walk_screen, DrawList};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 语料门：基准目标在场即读+核哈希；缺失显式 skip-with-reason（frameui_e0216
/// 先例同款）。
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

/// 真档全链（FrameDef.toc→MainMenuFrame→arena；frameui_e0216 先例同款）。
fn menu_chain() -> Option<(FrameTree, FrameArena, FrameId)> {
    let Some(game) = read_corpus_or_skip("Game.dll", GAME_DLL_SHA256) else {
        return None;
    };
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
    assert_eq!(paths.len(), 63, "E-0010 TOC identity");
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

/// 主菜单 DrawList（宿主 800×600＝E-0005 默认分辨率；ui_scale=800；
/// frameui_e0216 先例同款）。
fn menu_draw_list(arena: &FrameArena, tree: &FrameTree, root: FrameId) -> DrawList {
    let host = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    walk_screen(arena, tree, root, host, 800.0, |node| {
        war3::render::backdrop_background(node).map(str::to_owned)
    })
}

/// 手算期望容差断言。
fn assert_dst(q: &war3::render::DrawQuad, expect: [f32; 4], label: &str) {
    for i in 0..4 {
        assert!(
            (q.dst[i] - expect[i]).abs() < 0.01,
            "{label} dst[{i}]={} 期望 {}（手算锚）",
            q.dst[i],
            expect[i]
        );
    }
}

/// 解锁断言（E-0216 消费注记「中行/中列锚不可解帧」随迁移生效）：
/// RealmSelectCancelBackdrop（from=5/to=3，真档 MainMenu.fdf 语料实例）出 quad。
///
/// 手算（E-0222②③ 语义，宿主 800×600、ui_scale=800；OK=c[264,165.6,304,293.6]）：
/// - c3（C3 显式，模板 {2,5,8}∩槽5）=anchor_x(to=3)=OK.c1+(−0.02×800)
///   =165.6−16=149.6（to=3 左列→相对帧左缘）；
/// - MidY（MidY 显式，模板 {3,4,5}∩槽5）=anchor_y(to=3)=(OK.c0+OK.c2)×0.5
///   =284（to=3 中行→相对帧 Y 中值）；
/// - c0（derive 半尺寸支 edge_synth(284,哨,−h)=284−20=264）、c2（反射支
///   2·MidY−c0=304）；c1（derive 反射支 2·MidX−c3，MidX=mid_synth(哨,c3,+w)
///   =c3−64）=c3−128=21.6。
/// - 像素（layout_to_px，顶行在上）：dst=[c1,600−c2,c3,600−c0]
///   =[21.6, 296.0, 149.6, 336.0]——与 OK 同垂直带、居其左侧 16px
///   （0.02×800，原文偏移）。
#[test]
fn slotquad_unlocks_mid_anchor_family() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    let list = menu_draw_list(&arena, &tree, root);
    // 87＝8 基线（六链式 Backdrop+OK+Cancel）+ControlBackdrop 绑定面 79
    // （E-0223 2026-12-01 CornerSize 勘误，见 frameui_e0216 注记）；Cancel
    // 与 OK 同承 StandardMenuSmallButtonBaseBackdrop=SmallBorder（末槽）。
    assert_eq!(
        list.quads.len(),
        87,
        "解锁后可解 textured 帧数（E-0222② MidX/MidY 模板+反射/半尺寸支+绑定面）"
    );
    assert_eq!(
        list.textures,
        vec![
            "UI\\Widgets\\Glues\\GlueScreen-Button1-Border.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Button1-BackdropBackground.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Button1-BackdropBorder.blp",
            "UI\\Widgets\\BattleNet\\bnet-mainmenu-options-up.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Button2-BackdropBorder.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Button1-SmallBorder.blp",
        ],
        "纹理表（绑定面刀扩 4 槽；Cancel 归 SmallBorder 末槽）"
    );
    let cancel = list
        .quads
        .iter()
        .find(|q| (q.dst[0] - 21.6).abs() < 0.01 && (q.dst[1] - 296.0).abs() < 0.01)
        .expect("RealmSelectCancelBackdrop 应出 quad（E-0216 不可解帧解锁）");
    assert_dst(cancel, [21.6, 296.0, 149.6, 336.0], "CancelBackdrop");
    assert_eq!(cancel.texture, 5, "SmallBorder 纹理槽（绑定面刀后=末槽）");
    let ok = list
        .quads
        .iter()
        .find(|q| (q.dst[0] - 165.6).abs() < 0.01 && (q.dst[1] - 296.0).abs() < 0.01)
        .expect("RealmSelectOKBackdrop quad");
    assert_dst(ok, [165.6, 296.0, 293.6, 336.0], "OKBackdrop");
    assert_eq!(ok.texture, 5);
    // 同垂直带 + 左侧 16px 间隙（SetPoint 偏移 −0.02×800）。
    assert!(
        (ok.dst[0] - cancel.dst[2] - 16.0).abs() < 0.01,
        "OK−Cancel 间隙"
    );
}

/// from≠to 链语义（E-0222②③）：ControlLayer 五链式 Backdrop（from=2/to=8）
/// 与 Exit（from=8/to=8）矩形按槽语义解出——E-0216「约一钮高」重叠消失。
///
/// 手算（宿主 800×600、ui_scale=800）：
/// - SP（from=2/to=2，同槽形＝已证形不变）：c2=600−0.110625×800=511.5、
///   c3=800−0.015×800=788、c1=c3−w=583.2、c0=c2−h=460.3
///   → dst=[583.2, 88.5, 788.0, 139.7]。
/// - BattleNet（from=2/to=8，E-0222 闭环例）：c2=anchor_y(to=8)=SP.c0+0.005×800
///   =464.3（末行 to 的 Y 求值=offY+相对帧 c0）、c3=anchor_x(to=8)=SP.c3+0=788、
///   c1=2·MidX−c3=788−204.8=583.2、c0=2·MidY−c2=c2−51.2=413.1
///   → dst=[583.2, 135.7, 788.0, 186.9]。
/// - 链步进：后钮顶=前钮底−4px（0.005×800 嵌套带）——每步 47.2px。
/// - Exit（from=8/to=8，同槽形＝已证形不变）：槽 8∈C0 模板 {6,7,8} 与 C3
///   模板 {2,5,8}——c0=anchor_y(to=8)=host.c0+0.05×800=40（末行 to=Y 求值）、
///   c2=c0+h=91.2；c3=anchor_x(to=8)=host.c3−12=788、c1=c3−192=596
///   → dst=[596, 508.8, 788, 560]（全在宿主内，无裁剪）。
#[test]
fn slotquad_chain_from_to_rect_e0222() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    let list = menu_draw_list(&arena, &tree, root);
    // 87＝8 基线+ControlBackdrop 绑定面 79（见 slotquad_unlocks_mid_anchor_family）。
    assert_eq!(list.quads.len(), 87);
    // SP：from=2/to=2 同槽形（已证形，容差内与 E-0216 期望同值）。
    let sp = list
        .quads
        .iter()
        .find(|q| (q.dst[0] - 583.2).abs() < 0.01 && (q.dst[1] - 88.5).abs() < 0.01)
        .expect("SinglePlayerBackdrop quad");
    assert_dst(sp, [583.2, 88.5, 788.0, 139.7], "SinglePlayerBackdrop");
    // BattleNet：E-0222 收口注记「SP 链 from=2/to=8」闭环锚。
    let bn = list
        .quads
        .iter()
        .find(|q| (q.dst[1] - 135.7).abs() < 0.01 && (q.dst[0] - 583.2).abs() < 0.01)
        .expect("BattleNetBackdrop quad");
    assert_dst(bn, [583.2, 135.7, 788.0, 186.9], "BattleNetBackdrop");
    // 五链式（SP/BattleNet/LAN/Options/Credits 同 x0=583.2）按顶 y 升序＝
    // 声明链序；步进=前底−4px。
    let mut chain: Vec<_> = list
        .quads
        .iter()
        .filter(|q| (q.dst[0] - 583.2).abs() < 0.01)
        .collect();
    chain.sort_by(|a, b| a.dst[1].total_cmp(&b.dst[1]));
    assert_eq!(chain.len(), 5, "五链式 Backdrop");
    for w in chain.windows(2) {
        assert!(
            (w[1].dst[1] - (w[0].dst[3] - 4.0)).abs() < 0.01,
            "链步进=前底−4px（to=8+offY 0.005×800）：{} → {}",
            w[0].dst[3],
            w[1].dst[1]
        );
    }
    // Exit：from=8/to=8 同槽形（已证形不变；槽 8∈{6,7,8}→c0 显式）。
    let exit = list
        .quads
        .iter()
        .find(|q| (q.dst[0] - 596.0).abs() < 0.01)
        .expect("ExitBackdrop quad");
    assert_dst(exit, [596.0, 508.8, 788.0, 560.0], "ExitBackdrop");
}
