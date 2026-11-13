//! 对局 HUD 首帧结构接线（game_hud，消费 E-0209/E-0216/E-0130/E-0005 +
//! game_session 接口）。
//!
//! 结构级验收（任务口径）：无 panic、FrameTree 可构建（39 名）、DrawList 可
//! 生成、结构化帧数/quad 数/纹理数/缺失资源输出。真档语料
//! `testdata/WarcraftIIIFrozenThrone` + `testdata/DotA v6.83d.w3x`
//! （hudframes_e0209 同款 corpus 门：缺失 panic 不静默绿）。
//!
//! 无法验证而登记的部分（结构级边界）：视觉正确性（像素面归 frameui/
//! FramePipeline 既有锚）、运行期数值（发射集只含构造期直证成员），
//! 见 game_hud 模块文档未决①②③。

use std::path::Path;

use war3::game_hud::{FdfSource, HudAssetContext, HudBindError, HudRuntime};
use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
use war3::glue::ingame::Phase;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);

/// 真档会话（DotA 语料；策略=w3i 最小门——war3map.j/w3e 非本刀验收面，
/// LoadPolicy 产品面放宽先例见 game_session::DEFAULT_BASE_FILES 注记）。
fn real_session() -> war3::game_session::GameSession {
    let path = Path::new(DOTA);
    assert!(path.exists(), "缺基准语料 DotA v6.83d.w3x");
    let policy = LoadPolicy {
        base_files: &["war3map.w3i"],
    };
    match LoadSession::new(path, policy).run() {
        StartOutcome::Started(s) => s,
        other => panic!("DotA 会话链应 Started：{other:?}"),
    }
}

fn bound_runtime() -> HudRuntime {
    let session = real_session();
    match HudRuntime::bind(&session, HudAssetContext::new(CORPUS)) {
        Ok(rt) => rt,
        Err(e) => panic!("绑定失败：{e}"),
    }
}

/// 绑定层：FDF 域 27 档全载、39 名全建、无缺失无失败；生效源抽查对齐
/// E-0209 §①（覆盖序首中=登记生效源）。
#[test]
fn bind_full_domain_39_frames() {
    let rt = bound_runtime();
    let rep = rt.report();
    assert!(rep.archives_present.iter().all(|(_, p)| *p), "四档应在场");
    assert_eq!(rep.fdf_loaded.len(), 27, "域集 27 档全载");
    assert!(rep.fdf_missing.is_empty(), "缺失：{:?}", rep.fdf_missing);
    assert_eq!(rep.frames_bound, 39, "39 名全建（E-0209⑤ 39/39）");
    assert!(
        rep.frames_failed.is_empty(),
        "失败：{:?}",
        rep.frames_failed
    );
    assert!(rep.arena_frames > 39);

    // 生效源抽查（§① 权威）：War3xLocal 三档 + War3Patch 代表档。
    let source_of = |suffix: &str| -> String {
        rep.fdf_loaded
            .iter()
            .find(|s: &&FdfSource| s.path.ends_with(suffix))
            .map(|s: &FdfSource| s.source.clone())
            .unwrap_or_else(|| panic!("{suffix} 应在装载表"))
    };
    assert_eq!(source_of("AllianceDialog.fdf"), "War3xLocal.mpq");
    assert_eq!(source_of("SimpleInfoPanel.fdf"), "War3xLocal.mpq");
    assert_eq!(source_of("MultiBoard.fdf"), "War3xLocal.mpq");
    assert_eq!(source_of("ReplayPanel.fdf"), "War3xLocal.mpq");
    assert_eq!(source_of("ConsoleUI.fdf"), "War3Patch.mpq");
    assert_eq!(source_of("QuestDialog.fdf"), "War3Patch.mpq");

    // arena 拓扑：合成根 36 顶层子（39−3 嵌套）；顶层父=根、嵌套父=所属顶层；
    // 逐名可查。
    assert_eq!(rt.arena().children(rt.hud_root()).len(), 36);
    for b in rt.bindings() {
        if !b.nested {
            assert_eq!(
                rt.arena().parent(b.frame),
                Some(rt.hud_root()),
                "{} 父应为合成根",
                b.name
            );
            assert!(b.built_frames >= 1);
        } else {
            assert!(
                rt.arena().parent(b.frame).is_some(),
                "{} 嵌套帧父应在场（所属顶层子树内）",
                b.name
            );
        }
        assert_eq!(rt.arena().find_child(b.name), Some(b.frame));
        assert!(!b.source.is_empty(), "{} 生效源应有值", b.name);
    }
    // 绑定序=FRAMES 注册表序（hudframes::FRAMES 即证据表序）。
    let names: Vec<&str> = rt.bindings().iter().map(|b| b.name).collect();
    let expect: Vec<&str> = war3::hudframes::FRAMES.iter().map(|f| f.name).collect();
    assert_eq!(names, expect);

    // 共档对：SuspendDialog/SuspendPlayerSlot 同档同源；Quest 三名同档。
    assert_eq!(
        rt.binding("SuspendDialog").unwrap().archive,
        rt.binding("SuspendPlayerSlot").unwrap().archive
    );
    assert_eq!(
        rt.binding("QuestDialog").unwrap().archive,
        rt.binding("QuestItemListItem").unwrap().archive
    );
}

/// 树形状抽查：ConsoleUI 顶层 SIMPLEFRAME（§② 型登记）；SimpleInfoPanel
/// 一名承载 15 帧（12 顶层+3 嵌套 SIMPLESTATUSBAR——嵌套者无独立树、帧在
/// 所属顶层子树内）。
#[test]
fn tree_shapes_match_registry() {
    let rt = bound_runtime();
    let console = rt.binding("ConsoleUI").unwrap();
    let tree = console.tree.as_ref().unwrap();
    let root = tree.node(tree.root()).unwrap();
    assert_eq!(root.name.as_deref(), Some("ConsoleUI"));
    match &root.kind {
        war3::fdf::tree::NodeKind::Frame { frame_type } => {
            assert_eq!(frame_type, "SIMPLEFRAME");
        }
        other => panic!("ConsoleUI 根应为 Frame：{other:?}"),
    }
    // SimpleInfoPanel 15 名全绑定且都指向同档。
    let sip: Vec<&str> = [
        "SimpleInfoPanelUnitDetail",
        "SimpleInfoPanelBuildingDetail",
        "SimpleInfoPanelCargoDetail",
        "SimpleInfoPanelIconDamage",
        "SimpleInfoPanelIconArmor",
        "SimpleInfoPanelIconRank",
        "SimpleInfoPanelIconFood",
        "SimpleInfoPanelIconGold",
        "SimpleInfoPanelIconHero",
        "SimpleInfoPanelIconAlly",
        "SimpleInfoPanelItemDetail",
        "SimpleInfoPanelDestructableDetail",
        "SimpleHeroLevelBar",
        "SimpleProgressIndicator",
        "SimpleBuildTimeIndicator",
    ]
    .to_vec();
    assert_eq!(sip.len(), 15);
    for n in sip {
        let b = rt.binding(n).unwrap_or_else(|| panic!("{n} 应绑定"));
        assert_eq!(b.archive, "SimpleInfoPanel.fdf");
        assert_eq!(b.source, "War3xLocal.mpq");
    }
    // 深度1 三名=嵌套声明：无独立树、arena 帧挂在某顶层子树内。
    for n in [
        "SimpleHeroLevelBar",
        "SimpleProgressIndicator",
        "SimpleBuildTimeIndicator",
    ] {
        let b = rt.binding(n).unwrap();
        assert!(b.nested, "{n} 应为嵌套声明（E-0209⑤ 深度1）");
        assert!(b.tree.is_none());
        assert!(rt.arena().alive(b.frame));
    }
}

/// 首帧（结构级）：发射集=ConsoleUI（E-0209① 唯一构造期直证）、DrawList
/// 生成、可重复调用同值、纹理全在场（缺失资源=空）。
#[test]
fn first_frame_structural() {
    let mut rt = bound_runtime();
    let (list, stats) = rt.first_frame();
    // 时序前置：LoadSession 全链后 CGameUI 已构造（§13：构造在装载屏期内）。
    assert!(stats.ui_built);
    assert_eq!(stats.phase, Some(Phase::WaitWorld));
    assert_eq!(stats.screen_enum, Some(war3::glue::setscreen::NO_SCREEN));
    assert_eq!(stats.emission, vec!["ConsoleUI"]);
    assert_eq!(stats.bound_frames, 39);
    assert_eq!(stats.arena_frames, rt.report().arena_frames);
    // DrawList 内部自洽：纹理下标都在表内。
    for q in &list.quads {
        assert!((q.texture as usize) < list.textures.len());
    }
    assert!(
        stats.missing_textures.is_empty(),
        "缺失纹理：{:?}",
        stats.missing_textures
    );
    // 可重复调用（纯走查）：二次调用逐位同值。
    let (list2, stats2) = rt.first_frame();
    assert_eq!(list, list2);
    assert_eq!(stats, stats2);
    // 结构化单行含全部计数字段。
    let line = stats.summary_line();
    assert!(line.contains("ui-built=true"));
    assert!(line.contains("emission=ConsoleUI"));
    assert!(line.contains("frames=39/"));
    assert!(line.contains(&format!("quads={}", stats.quads)));
    // 0 quad 的结构性归因（ConsoleUI=SIMPLEFRAME，simple 族无 Backdrop 纹理
    // 面——控制台皮肤走运行期代码路径，未决①域）：树内 BackdropBackground
    // 属性面计数=0 ⇒ walk 无纹理 quad 可发，非布局失败。
    let console = rt.binding("ConsoleUI").unwrap();
    let tree = console.tree.as_ref().unwrap();
    let textured = tree
        .nodes()
        .iter()
        .filter(|n| war3::render::backdrop_background(n).is_some())
        .count();
    assert_eq!(textured, 0, "ConsoleUI 树应无 Backdrop 纹理面（simple 族）");
    assert_eq!(stats.quads, 0);
    assert_eq!(stats.textures.len(), 0);
    println!("PROBE {} textured-nodes={}", line, textured);
}

/// 语料根不可用：结构化错误（不 panic）——Game.dll 缺失归 HudBindError::Pe。
#[test]
fn missing_corpus_reports_structured_error() {
    let session = real_session();
    let ctx = HudAssetContext::new("Z:\\war3-hud-nonexistent");
    match HudRuntime::bind(&session, ctx) {
        Err(HudBindError::Pe(why)) => {
            assert!(why.contains("Game.dll"), "归因 Game.dll：{why}");
        }
        Err(other) => panic!("缺语料根应 Err(Pe)，得：{other}"),
        Ok(_) => panic!("缺语料根不应绑定成功"),
    }
}
