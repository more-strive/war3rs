//! 对局 HUD 首帧结构接线（game_hud，消费 E-0209/E-0216/E-0130/E-0005 +
//! game_session 接口）。
//!
//! 结构级验收（任务口径）：无 panic、FrameTree 可构建（39 名）、DrawList 可
//! 生成、结构化帧数/quad 数/纹理数/缺失资源输出。布局轨验收（消费刀，
//! 仲裁件② 裁定「消费」）：slot3 路由普查 39 名、simple 19 类布局域 ctor
//! 登记、发射成员宿主矩形注入生效（0x6f0bd920 体序事件序）。真档语料
//! `testdata/WarcraftIIIFrozenThrone` + `testdata/DotA v6.83d.w3x`
//! （hudframes_e0209 同款 corpus 门：缺失 panic 不静默绿）。
//!
//! 无法验证而登记的部分（结构级边界）：视觉正确性（像素面归 frameui/
//! FramePipeline 既有锚）、运行期数值（发射集=构造期直证成员+动态层
//! 快照可驱动字段〔结果状态〕，数值面不进 DrawList），见 game_hud 模块
//! 文档未决①②③⑨。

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

/// CinematicPanel.fdf 语料结构钉值（E-0193 增补消费刀，2026-11-14 实测；
/// 供 first_frame_structural 逐成员 quad 归因——变更语料须复核）。
const CINE_BACKDROP_NODES: usize = 4; // Backdrop 属性面
const CINE_EXPECTED_QUADS: usize = 18; // E-0223 2026-12-01 CornerSize 勘误：2×9
const CINE_EXPECTED_TEXTURES: usize = 4;

fn bound_runtime() -> HudRuntime {
    let session = real_session();
    match HudRuntime::bind(&session, HudAssetContext::new(CORPUS)) {
        Ok(rt) => rt,
        Err(e) => panic!("绑定失败：{e}"),
    }
}

/// 真档会话+安装根对（皮肤域门测试用：独立会话重绑）。
fn bound_session() -> (war3::game_session::GameSession, &'static str) {
    (real_session(), CORPUS)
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
    // DIALOG 背板机制施加数（刀C 机制①②③ bind 期 ctor 模拟）：39 名域内
    // DIALOG 型顶层声明恰六处（AllianceDialog/GameSaveSplashDialog/
    // GameResultDialog/SuspendDialog/UnresponsiveDialog/ScriptDialog——
    // E-0209② 59+9 CDialog 族+E-0209⑤ 型表）全中语料不变量门。
    assert_eq!(
        rep.dialog_backdrops_applied, 6,
        "DIALOG 型顶层六处 DialogBackdrop 机制全施加"
    );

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

    // 36 个 HUD 顶层绑定，另有独立挂载的对局菜单背景。
    let roots = rt.arena().children(rt.hud_root());
    assert_eq!(roots.len(), 37);
    assert!(roots.iter().any(|&frame| {
        rt.arena().body(frame).fdf_name.as_deref() == Some("EscMenuBackdrop")
    }));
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

/// 首帧（结构级）：发射集=ctor 直证双帧（ConsoleUI〔E-0209①〕+CinematicPanel
/// 〔E-0193 增补事实B：ctor 唯一按名直建〕）、DrawList 生成、可重复调用同值、
/// 纹理全在场（缺失资源=空）。
#[test]
fn first_frame_structural() {
    let mut rt = bound_runtime();
    let (list, stats) = rt.first_frame();
    // 时序前置：LoadSession 全链后 CGameUI 已构造（§13：构造在装载屏期内）。
    assert!(stats.ui_built);
    assert_eq!(stats.phase, Some(Phase::WaitWorld));
    assert_eq!(stats.screen_enum, Some(war3::glue::setscreen::NO_SCREEN));
    assert_eq!(
        stats.emission,
        vec![
            "ConsoleUI",
            "ResourceBarFrame",
            "UpperButtonBarFrame",
            "CinematicPanel"
        ]
    );
    // 与权威表互证：hudframes CGAMEUI_CTOR_FRAMES 过滤 39 名域=同序同员。
    let from_authority: Vec<&str> = war3::hudframes::CGAMEUI_CTOR_FRAMES
        .iter()
        .filter(|f| war3::hudframes::FRAMES.iter().any(|x| x.name == f.name))
        .map(|f| f.name)
        .collect();
    assert_eq!(
        war3::game_hud::FIRST_FRAME_EMISSION,
        from_authority,
        "发射集=ctor 直建帧的 39 域过滤（体序）"
    );
    assert_eq!(stats.bound_frames, 39);
    assert_eq!(stats.arena_frames, rt.report().arena_frames);
    // DrawList 内部自洽：纹理下标都在表内。
    for q in &list.quads {
        assert!((q.texture as usize) < list.textures.len());
    }
    // ── ctor 期初始隐藏（2026-12-12 WORLD-BLANK 定因窗；零新 REA job）──
    // CGameUI ctor 建帧站 0x6f34b3aa 之后随即对 CinematicPanel 虚调 vt+0xd0
    // （隐藏，E-0177 极性；站点 0x6f34b3f0，权威表 hudframes::
    // CGAMEUI_CTOR_HIDE）⇒ 首帧零 quad/零纹理；发射集成员表不变（走查照旧，
    // 隐藏由槽9 守卫 `&3!=0` 跳过整棵子树承载）。
    assert_eq!(
        stats.ctor_hidden,
        vec!["CinematicPanel"],
        "ctor 期隐藏成员（FIRST_FRAME_CTOR_HIDDEN）"
    );
    assert!(
        !rt.cinematic_panel_visible(),
        "CinematicPanel ctor 隐藏位在身"
    );
    // ── 首帧基线（CAM-CONSOLE 2026-12-12 再勘正；CAM-EV3 ⑦ 语料定谳＝
    // Texture 语句面在帧定义声明侧，产品 emission 接线后首帧=控制台基线）：
    // ConsoleUI 9 面（ConsoleTexture01..04，ALPHAKEY）＋ResourceBarFrame 3
    // 图标＝12 quad；UpperButtonBar 0（SIMPLEBUTTON NormalTexture 面机制
    // 未接线＝沿留）；CinematicPanel 隐藏 0。裸名 7 键全经 war3skins [Default]
    // 解析（E-0183① 链＋值侧名字完成）。
    const CONSOLE_BASE_QUADS: usize = 12;
    const CONSOLE_BASE_TEXTURES: usize = 7;
    assert_eq!(
        stats.quads, CONSOLE_BASE_QUADS,
        "ctor 四帧首帧 quad（CinematicPanel 隐藏；控制台+资源条基线）"
    );
    assert_eq!(list.textures.len(), CONSOLE_BASE_TEXTURES);
    assert_eq!(
        stats.skins_resolved.len(),
        CONSOLE_BASE_TEXTURES,
        "裸名 7 键全解析记录"
    );
    assert!(stats.missing_textures.is_empty());
    let (list2, stats2) = rt.first_frame();
    assert_eq!(list, list2, "隐藏态首帧可重复调用逐位同值");
    assert_eq!(stats, stats2);
    let base_line = stats.summary_line();
    assert!(base_line.contains("quads=12"));
    assert!(base_line.contains("ctor-hidden=CinematicPanel"));
    assert!(base_line.contains("skins-resolved=7"));
    // ── 显式显示输入面（引擎原语 vt+0xd4；产品路径零调用点——显示触发源
    //    〔过场模式族〕未取证）：结构验收以显式显示态驱动 CinematicPanel
    //    发射结构（E-0223 2026-12-01 CornerSize 勘误：2×9 九宫）与裸名皮肤
    //    解析链（E-0183①）——下方裸名面断言即显式显示态。
    rt.apply_cinematic_visibility(true);
    assert!(rt.cinematic_panel_visible(), "显式显示=清 +0xb0 位0");
    let (cine_list, cine_stats) = rt.first_frame();
    assert_eq!(cine_stats.emission, stats.emission, "发射集成员表不变");
    assert_eq!(cine_stats.phase, stats.phase);
    assert!(cine_stats.ctor_hidden.is_empty(), "显示后出 ctor 隐藏表");
    for q in &cine_list.quads {
        assert!((q.texture as usize) < cine_list.textures.len());
    }
    // 裸名纹理（EscMenu 族模板名，非文件路径）：DrawList 经 frameui 入表端
    // 补名（E-0223⑤：名缺 '.' 补 '.blp'）携带完成名 → 链四档直查不中→经
    // war3skins.txt 解析域回落（E-0183① 映射链，键空间=裸名——完成名 miss 后
    // 按补名逆形式查询；生效档=链首中 War3Patch.mpq 副本，E-0130/E-0040）。
    // 四键均在 [Default] 节（Human 路径值；CinematicBorder/EscMenuBorder 与
    // E-0183 Border 族钉值吻合）——门关（skin=None）即全解析，缺失清单空；
    // 重映射键形=DrawList 完成名（'.blp'），值=皮肤路径不变。
    assert!(
        cine_stats.missing_textures.is_empty(),
        "缺失纹理：{:?}",
        cine_stats.missing_textures
    );
    assert_eq!(
        cine_stats.skins_resolved,
        vec![
            // 控制台基线 7 键（CAM-CONSOLE：Console 族值无扩展名→值侧名字
            // 完成后命中；键序=arena 子链头插序＝声明逆序〔04→01＋Supply→
            // Gold〕，E-0193 头插序先例）。
            (
                "ConsoleTexture04.blp".to_string(),
                "UI\\Console\\Human\\HumanUITile04.blp".to_string()
            ),
            (
                "ConsoleTexture03.blp".to_string(),
                "UI\\Console\\Human\\HumanUITile03.blp".to_string()
            ),
            (
                "ConsoleTexture02.blp".to_string(),
                "UI\\Console\\Human\\HumanUITile02.blp".to_string()
            ),
            (
                "ConsoleTexture01.blp".to_string(),
                "UI\\Console\\Human\\HumanUITile01.blp".to_string()
            ),
            (
                "SupplyIcon.blp".to_string(),
                "UI\\Feedback\\Resources\\ResourceSupply.blp".to_string()
            ),
            (
                "LumberIcon.blp".to_string(),
                "UI\\Feedback\\Resources\\ResourceLumber.blp".to_string()
            ),
            (
                "GoldIcon.blp".to_string(),
                "UI\\Feedback\\Resources\\ResourceGold.blp".to_string()
            ),
            // CinematicPanel 显式显示态四键（原钉值不变）。
            (
                "EscMenuBackground.blp".to_string(),
                "UI\\Widgets\\EscMenu\\Human\\human-options-menu-background.blp".to_string()
            ),
            (
                "CinematicBorder.blp".to_string(),
                "UI\\Widgets\\EscMenu\\Human\\human-cinematic-border.blp".to_string()
            ),
            (
                "EscMenuBlankBackground.blp".to_string(),
                "UI\\Widgets\\EscMenu\\Human\\blank-background.blp".to_string()
            ),
            (
                "EscMenuBorder.blp".to_string(),
                "UI\\Widgets\\EscMenu\\Human\\human-options-menu-border.blp".to_string()
            ),
        ],
        "裸名→[Default] 节值（生效档语料钉值）"
    );
    // 解析重映射后：DrawList 纹理表=真实资产路径（渲染层直用），stats 同源。
    let resolved_paths: Vec<String> = cine_stats
        .skins_resolved
        .iter()
        .map(|(_, v)| v.clone())
        .collect();
    assert_eq!(cine_list.textures, resolved_paths);
    assert_eq!(cine_stats.textures, cine_list.textures);
    // 可重复调用（纯走查）：二次调用逐位同值。
    let (cine_list2, cine_stats2) = rt.first_frame();
    assert_eq!(cine_list, cine_list2);
    assert_eq!(cine_stats, cine_stats2);
    // 结构化单行含全部计数字段。
    let line = cine_stats.summary_line();
    assert!(line.contains("ui-built=true"));
    assert!(line.contains("emission=ConsoleUI,ResourceBarFrame,UpperButtonBarFrame,CinematicPanel"));
    assert!(line.contains("frames=39/"));
    assert!(line.contains(&format!("quads={}", cine_stats.quads)));
    // 布局轨消费计数（仲裁件② 裁定「消费」）：普查+生效域。
    assert!(line.contains("skins-resolved=11"));
    assert!(line.contains("slot3-routed=39"));
    assert!(line.contains("layout-track=19"));
    assert!(line.contains("layout-eff=3/19"));
    // 逐发射成员 quad 归因（结构事实，语料级；CAM-CONSOLE 勘正注：ConsoleUI
    // 树仍无 Backdrop 属性面（原 0-quad 归因句的准确部分），但 Texture 语句
    // 面 9 站＝帧定义声明侧（CAM-EV3 ⑦ 语料定谳）已由 emission 接线——
    // 控制台基线 12 quad 见首段；CinematicPanel 的 Backdrop 面计数与 quad
    // 数按语料结构钉值（下方断言）。
    let console = rt.binding("ConsoleUI").unwrap();
    let tree = console.tree.as_ref().unwrap();
    let textured = tree
        .nodes()
        .iter()
        .filter(|n| war3::render::backdrop_background(n).is_some())
        .count();
    assert_eq!(textured, 0, "ConsoleUI 树应无 Backdrop 纹理面（simple 族）");
    let cine = rt.binding("CinematicPanel").unwrap();
    let cine_tree = cine.tree.as_ref().unwrap();
    let cine_textured = cine_tree
        .nodes()
        .iter()
        .filter(|n| war3::render::backdrop_background(n).is_some())
        .count();
    // CinematicPanel.fdf 语料结构：BackdropBackground 面计数钉值（E-0193
    // 增补消费刀，2026-11-14 语料实测；变更语料须复核此断言）。
    assert_eq!(
        cine_textured, CINE_BACKDROP_NODES,
        "CinematicPanel 树 Backdrop 面计数"
    );
    assert_eq!(
        cine_stats.quads,
        CINE_EXPECTED_QUADS + CONSOLE_BASE_QUADS,
        "显式显示态=控制台基线+CinematicPanel 九宫"
    );
    assert_eq!(
        cine_stats.textures.len(),
        CINE_EXPECTED_TEXTURES + CONSOLE_BASE_TEXTURES
    );
    // 可逆：显式隐藏输入（vt+0xd0）⇒ 回 ctor 隐藏态，DrawList 与基线逐位同值。
    rt.apply_cinematic_visibility(false);
    assert!(!rt.cinematic_panel_visible());
    let (back_list, back_stats) = rt.first_frame();
    assert_eq!(back_list, list, "隐藏恢复基线逐位同值");
    assert_eq!(back_stats, stats);
    println!(
        "PROBE base={} shown={} textured-nodes={}/{}",
        base_line, line, textured, cine_textured
    );
}

/// 布局轨消费（仲裁件② 裁定「消费」；消费刀）：slot3 普查 39 名、simple
/// 19 布局域 ctor 登记、发射成员（ConsoleUI）宿主矩形注入生效（0x6f0bd920
/// 体序事件序）、未发射 18 名保持 ctor 零态（运行期写方未证不伪造）、提交
/// 幂等（重复调用统计同值）。
#[test]
fn first_frame_slot3_layout_track() {
    use war3::hudframes::{SimpleLayoutEvent as E, Slot3Kind};

    let mut rt = bound_runtime();
    let simple: Vec<&str> = war3::hudframes::FRAMES
        .iter()
        .filter(|f| war3::hudframes::slot3_kind(f) == Slot3Kind::SimpleFamily)
        .map(|f| f.name)
        .collect();
    assert_eq!(simple.len(), 19);

    // 绑定期：19 名布局域全登记（ctor 形状——矩形零承载/+0x54 零清）。
    // 含嵌套声明三名（帧实体随所属子树建出，arena 存活即登记）。
    for n in &simple {
        let b = rt.binding(n).unwrap_or_else(|| panic!("{n} 应绑定"));
        let st = rt
            .slot3_layout()
            .state(b.frame)
            .unwrap_or_else(|| panic!("{n} 布局域应已登记"));
        assert!(!st.valid, "{n} ctor 零态（未发射不提交）");
        assert_eq!(st.rect, [0.0; 4]);
        assert!(!st.notify_gate, "{n} +0x64 门未证取 false（不伪造）");
    }

    let (_list, stats) = rt.first_frame();
    // 普查：帧级轨道 19/8/12（39 全路由）；臂级 Arm 12+显式占位 8。
    assert_eq!(stats.slot3.frames, 39);
    assert_eq!(stats.slot3.layout_track, 19);
    assert_eq!(stats.slot3.group_shared, 8);
    assert_eq!(stats.slot3.own_dispatch, 12);
    assert_eq!(stats.slot3.arms_shape, 12);
    assert_eq!(stats.slot3.arms_placeholder, 8);
    // 生效域：登记 19、生效 3（发射集 simple 族三成员：ConsoleUI/
    // ResourceBarFrame/UpperButtonBarFrame——ctor 直建+SIMPLEFRAME 谱系，
    // 宿主矩形注入提交；route_slot3 SimpleFamily 实测）。
    assert_eq!(stats.layout_registered, 19);
    assert_eq!(stats.layout_effective, 3);

    // ConsoleUI 状态：宿主矩形四分量已存（E-0005 缺省 800×600 →
    // c=[底0, 左0, 顶600, 右800]）+槽4 getter 面（+0x54=1 上报）。
    let console = rt.binding("ConsoleUI").unwrap().frame;
    let st = rt.slot3_layout().state(console).unwrap();
    assert!(st.valid);
    assert_eq!(st.rect, [0.0, 0.0, 600.0, 800.0]);
    assert_eq!(
        rt.slot3_layout().rect(console),
        Some([0.0, 0.0, 600.0, 800.0])
    );

    // 其余 16 名仍 ctor 零态（提交方=拉取式求值触发点未证，不伪造提交）。
    let emitted_simple = ["ConsoleUI", "ResourceBarFrame", "UpperButtonBarFrame"];
    for n in &simple {
        if emitted_simple.contains(n) {
            continue;
        }
        let b = rt.binding(n).unwrap();
        assert!(
            !rt.slot3_layout().state(b.frame).unwrap().valid,
            "{n} 未发射不应生效"
        );
    }

    // 事件序（0x6f0bd920 体序①..③；④ +0x64 门=false 不触发）：首帧恰三事件。
    // mask：old=[0;4]→new=[0,0,600,800]——c2 位 0x3+c3 位 0xa+跨度位 0x20/0x10
    // +旧零跨度 |=0xf ⇒ 0x3f（槽0 位掩码纯函数语义，E-0140②）。
    let mine: Vec<&E> = rt
        .slot3_layout()
        .log
        .iter()
        .filter(|e| match e {
            E::CommitValidated { frame }
            | E::InvalidationDispatch { frame, .. }
            | E::RectStored { frame, .. }
            | E::ExtraNotify { frame } => *frame == console.0,
        })
        .collect();
    assert_eq!(mine.len(), 3, "恰体序①②③（门=false 无④）");
    assert_eq!(mine[0], &E::CommitValidated { frame: console.0 });
    assert_eq!(
        mine[1],
        &E::InvalidationDispatch {
            frame: console.0,
            mask: 0x3f,
            hits: vec![], // FRAMENODE 子代注册未消费（未决⑦）——hits 恒空
        }
    );
    assert_eq!(
        mine[2],
        &E::RectStored {
            frame: console.0,
            rect: [0.0, 0.0, 600.0, 800.0],
        }
    );

    // 提交幂等：二次调用统计逐位同值（生效计数不随重复提交增长）。
    let (_list2, stats2) = rt.first_frame();
    assert_eq!(stats, stats2);
    assert_eq!(stats2.layout_effective, 3);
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

/// 裸名纹理解析域门（E-0183①/E-0156② 消费）：皮肤节开=种族节优先、缺键
/// 回落 [Default]（assetreg::resolve_name 门序）；语料事实=种族节三缺
/// EscMenuBlankBackground（仅 [Default] 有）。
#[test]
fn first_frame_skins_domain_gate() {
    let (session, root) = bound_session();
    let ctx = HudAssetContext::new(&root).with_skin("Orc");
    let mut rt = HudRuntime::bind(&session, ctx).unwrap();
    // CinematicPanel ctor 期隐藏（2026-12-12 WORLD-BLANK 定因窗）⇒ 裸名解析
    // 域门的发射源改由显式显示输入驱动（vt+0xd4 语义；产品路径零调用点）。
    rt.apply_cinematic_visibility(true);
    let (_list, stats) = rt.first_frame();
    assert!(stats.missing_textures.is_empty());
    let get = |n: &str| -> String {
        stats
            .skins_resolved
            .iter()
            .find(|(k, _)| k == n)
            .unwrap()
            .1
            .clone()
    };
    // [Orc] 节三键（orc 路径值）+ EscMenuBlankBackground 缺键回落 [Default]。
    // 键形=DrawList 完成名（E-0223⑤ 补名；解析查询键=补名逆形式裸名）。
    assert_eq!(
        get("CinematicBorder.blp"),
        r"UI\Widgets\EscMenu\Orc\orc-cinematic-border.blp"
    );
    assert_eq!(
        get("EscMenuBorder.blp"),
        r"UI\Widgets\EscMenu\Orc\orc-options-menu-border.blp"
    );
    assert_eq!(
        get("EscMenuBackground.blp"),
        r"UI\Widgets\EscMenu\Orc\orc-options-menu-background.blp"
    );
    assert_eq!(
        get("EscMenuBlankBackground.blp"),
        "UI\\Widgets\\EscMenu\\Human\\blank-background.blp"
    );
}

/// 动态层（层 4·结果状态面；E-0177 G1/G2 + E-0193 增补节三/四）：快照
/// phase→GameResultDialog 显隐位（`vt+0xd4`=显/`vt+0xd0`=隐——模型承载=
/// arena `flags_c` 位0）→发射集动态成员。**DrawList 预期=内容零差**（子树
/// 零纹理 quad，归因=DialogBackdrop/ControlBackdrop 运行期布局写方未证+
/// slot55 居中锚 FDF 缺位——见测试内归因断言块）；动态面承载在发射集成员
/// 表+帧显示位。
///
/// 真会话三段：WaitWorld（隐藏位在身+ctor 四帧基线）→ `submit(ExitToMenu)`
/// 原子三步穿 Ending（glue::ingame 语义：end_game=「GOM 已触发」）→
/// BackToGlue（离场闭环=隐藏恢复）。Ending 中间态不可驻留（三步原子），
/// 按投影规则（Ending→NO_SCREEN）构造该输入态——被测面=快照→帧属性映射，
/// 输入构造显式注记非运行期数据伪造。
#[test]
fn ending_result_dialog_dynamic_emission() {
    use war3::game_session::{CommandResult, HudSnapshot, SessionCommand};
    use war3::glue::ingame::screen::NO_SCREEN;

    let mut session = real_session();
    let mut rt = HudRuntime::bind(&session, HudAssetContext::new(CORPUS)).unwrap();

    // ── 绑定期（WaitWorld）：非 Ending ⇒ 隐藏位在身（vt+0xd0 语义）。──
    let (base_list, base_stats) = rt.first_frame();
    assert_eq!(base_stats.phase, Some(Phase::WaitWorld));
    assert!(!base_stats.result_dialog_visible);
    assert_eq!(base_stats.emission.len(), 4);
    // 基线=ctor 四帧（2026-12-12 WORLD-BLANK 定因窗：CinematicPanel ctor 期
    // vt+0xd0 隐藏；CAM-CONSOLE 再勘正：控制台 Texture 面 9＋资源条图标 3
    // ＝12 quad 基线；Ending 动态成员 GameResultBackdrop 增量发射面）。
    assert_eq!(
        base_stats.quads, 12,
        "基线=ctor 四帧（控制台基线 12；CinematicPanel ctor 隐藏）"
    );
    assert_eq!(base_stats.ctor_hidden, vec!["CinematicPanel"]);
    let gr = rt.binding("GameResultDialog").unwrap().frame;
    assert!(
        rt.arena().body(gr).flags_c & 1 == 1,
        "非 Ending 相位隐藏位在身（+0xb0 位0=vt+0xd0）"
    );

    // ── 真实离场链：ExitToMenu 原子三步，穿 Ending（相位语义即 GOM 触发）。──
    match session.submit(SessionCommand::ExitToMenu) {
        CommandResult::Exited(phases) => assert_eq!(
            phases,
            vec![Phase::Ending, Phase::ScoreScreen, Phase::BackToGlue],
            "离场三段（E-0177 GOM→SetScreen(0xc)→回主菜单）"
        ),
        other => panic!("离场链应 Exited：{other:?}"),
    }

    // ── 退出后（BackToGlue）：GOM 失活+SS 退场族收尾 ⇒ 隐藏恢复基线。──
    rt.update(&session);
    let (post_list, post_stats) = rt.first_frame();
    assert_eq!(post_stats.phase, Some(Phase::BackToGlue));
    assert!(!post_stats.result_dialog_visible);
    assert_eq!(post_stats.emission, base_stats.emission);
    assert_eq!(post_stats.quads, base_stats.quads);
    assert_eq!(post_list, base_list, "隐藏态 DrawList 与基线逐位同值");

    // ── Ending 态（输入构造见上注）：显示位在身+动态发射。──
    let ending_snap = HudSnapshot {
        phase: Phase::Ending,
        screen_enum: NO_SCREEN,
        ..session.hud_snapshot()
    };
    rt.apply_snapshot(&ending_snap);
    let (end_list, end_stats) = rt.first_frame();
    assert_eq!(end_stats.phase, Some(Phase::Ending));
    assert_eq!(end_stats.screen_enum, Some(NO_SCREEN));
    assert!(
        end_stats.result_dialog_visible,
        "Ending ⇒ vt+0xd4 显示位在身"
    );
    assert!(rt.arena().body(gr).flags_c & 1 == 0, "显示位=清 +0xb0 位0");
    assert_eq!(
        end_stats.emission,
        vec![
            "ConsoleUI",
            "ResourceBarFrame",
            "UpperButtonBarFrame",
            "CinematicPanel",
            "GameResultDialog"
        ],
        "ctor 四帧+动态成员（序=ctor 体序在前，动态集在后）"
    );
    // ── 解锁钉断言（E-0223 2026-12-01 CornerSize 勘误＋HUD-CONSOLEFIX R329
    // E-0235 UiScale::from_host 勘误：`800×600` 下定标 `800/0.8=1000.0`）──
    // GameResultBackdrop：BackdropCornerSize=0.048×1000=48.0、BackgroundSize=0.128×1000=128.0，
    // 对话框高 0.192×1000=192.0>2×48.0 ⇒ 1 背景+8 边框片（UL/UR/BL/BR/L/R/T/B）全发射；
    // 中心 cx=400, cy_up=300+0.05×1000=350 ⇒ rect_px=[232,154,568,346]。
    assert_eq!(
        end_stats.quads, 21,
        "Ending=控制台基线 12+GameResultBackdrop 9（1 背景+8 边框片；CAM-CONSOLE 勘正）"
    );
    let close = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.01);
    // 对话框片起点=控制台基线 12 之后（CAM-CONSOLE 基线勘正；槽9 序=ctor 体序在前）。
    let expected_dst: [[f32; 4]; 9] = [
        [242.0, 164.0, 558.0, 336.0], // 背景片=insets 10 内缩
        [232.0, 154.0, 280.0, 202.0], // UL 角（48×48）
        [520.0, 154.0, 568.0, 202.0], // UR 角
        [232.0, 298.0, 280.0, 346.0], // BL 角
        [520.0, 298.0, 568.0, 346.0], // BR 角
        [232.0, 199.6, 280.0, 300.4], // L 竖边（0.95×48=45.6 内缩）
        [520.0, 199.6, 568.0, 300.4], // R 竖边
        [280.0, 154.0, 520.0, 202.0], // T 横边（1.0×48 内缩）
        [280.0, 298.0, 520.0, 346.0], // B 横边
    ];
    for (i, want) in expected_dst.iter().enumerate() {
        assert!(
            close(end_list.quads[12 + i].dst, *want),
            "背板片 {i} dst={:?} 期望 {want:?}",
            end_list.quads[12 + i].dst
        );
    }
    // 背景片 uv=平铺倍数（W/102.4 × H/102.4；BackdropTileBackground
    // + BackgroundSize 0.128×800）。
    let uv = end_list.quads[12].uv;
    assert!(close(uv, [0.0, 0.0, 2.625, 1.5]), "背景片 uv={uv:?}");
    let gr_tree = rt
        .binding("GameResultDialog")
        .unwrap()
        .tree
        .as_ref()
        .unwrap();
    let textured: Vec<_> = gr_tree
        .nodes()
        .iter()
        .filter(|n| war3::render::backdrop_background(n).is_some())
        .collect();
    assert!(
        !textured.is_empty(),
        "树内应有纹理面（GameResultBackdrop〔EscMenuBackground〕）"
    );
    for n in &textured {
        // 纹理面分两形（归因结构，语料级；E-0255 §1 消费刀改写）：
        // - 机制②载体（GameResultBackdrop：DialogBackdrop 属性点名子）=
        //   声明面零 SetPoint + bind 期注入 set_all_points 在身；
        // - 其余纹理面（按钮族 CONTROL 绑定面帧）=CONTROL 绑定趟 consumed
        //   承载（E-0255 §1：六槽绑定+型门命中=子定义不产独立运行帧，四态
        //   预建背板 bd750 填满控件=几何恒取控件宿主矩形）——in-situ 零贡献
        //   的归因=按钮布局链哨兵失败（GLUETEXTBUTTON SetPoint 依赖链未解）
        //   +consumed 零布局输入语义，非「机制未取证」；结构 quad 证明
        //   （9 quads 钉值）见 hud_backdrop_e0255。
        if n.name.as_deref() == Some("GameResultBackdrop") {
            assert!(
                n.layout.points.is_empty() && n.layout.set_all_points,
                "机制②载体：声明面零 SetPoint 且注入在身"
            );
        } else {
            // CONTROL 绑定面普查在身（父 CONTROL 定义节点的绑定趟 consumed
            // =本面帧名命中；E-0255 §1 模型）。
            let parent_id = n.parent.expect("按钮面帧有父（CONTROL 定义节点）");
            let trip = war3::game_hud::backdrop::control_binding_trip(gr_tree, parent_id);
            assert!(
                trip.iter()
                    .any(|s| s.bound_child.as_deref() == n.name.as_deref()),
                "{} 应为 CONTROL 绑定趟命中面（consumed 承载）",
                n.name.as_deref().unwrap_or("?")
            );
            assert!(
                n.layout.points.is_empty()
                    && !n.layout.set_all_points
                    && n.layout.width.is_none()
                    && n.layout.height.is_none(),
                "CONTROL 绑定面 {} 应零布局输入（预建承载=几何取控件宿主矩形）",
                n.name.as_deref().unwrap_or("?")
            );
        }
    }
    assert!(
        end_stats.missing_textures.is_empty(),
        "缺失纹理：{:?}",
        end_stats.missing_textures
    );
    // 纹理面（CAM-CONSOLE 基线勘正后）：基线=控制台 7 键（Console 4＋图标 3，
    // [Default] 节值）；Ending 增 GameResultBackdrop 两皮肤键——全表 9 键，
    // 键序=发射序（控制台头插序在前、对话框属性序在后）。
    assert_eq!(base_list.textures.len(), 7, "基线纹理=控制台 7 键");
    assert_eq!(
        end_list.textures,
        vec![
            "UI\\Console\\Human\\HumanUITile04.blp".to_string(),
            "UI\\Console\\Human\\HumanUITile03.blp".to_string(),
            "UI\\Console\\Human\\HumanUITile02.blp".to_string(),
            "UI\\Console\\Human\\HumanUITile01.blp".to_string(),
            "UI\\Feedback\\Resources\\ResourceSupply.blp".to_string(),
            "UI\\Feedback\\Resources\\ResourceLumber.blp".to_string(),
            "UI\\Feedback\\Resources\\ResourceGold.blp".to_string(),
            "UI\\Widgets\\EscMenu\\Human\\human-options-menu-background.blp".to_string(),
            "UI\\Widgets\\EscMenu\\Human\\human-options-menu-border.blp".to_string(),
        ],
        "Ending 纹理表=控制台 7 键+GameResultBackdrop 两皮肤键"
    );
    // DrawList 内部自洽：纹理下标都在表内。
    for q in &end_list.quads {
        assert!((q.texture as usize) < end_list.textures.len());
    }
    // 幂等：同快照重复 first_frame 逐位同值。
    let (end_list2, end_stats2) = rt.first_frame();
    assert_eq!(end_list, end_list2);
    assert_eq!(end_stats, end_stats2);

    // ── 回落：真会话快照再施加（BackToGlue）⇒ 隐藏恢复基线（可逆）。──
    rt.update(&session);
    let (back_list, back_stats) = rt.first_frame();
    assert!(!back_stats.result_dialog_visible);
    assert!(rt.arena().body(gr).flags_c & 1 == 1);
    assert_eq!(back_list, base_list);
    assert_eq!(back_stats.quads, base_stats.quads);
    println!(
        "PROBE ENDING-DYNAMIC quads {}->{} textures {}->{} emission 4->5",
        base_stats.quads,
        end_stats.quads,
        base_stats.textures.len(),
        end_stats.textures.len()
    );
}

/// 动态层·层 4b（按钮级变体面，2026-11-15；E-0177 G2 `FUN_6f3b3060` 消费）：
/// **结果码=显式外部输入**（来源 `FUN_6f1c3360` 返回域未证=E-0177 未决③，
/// 不进快照字段）→ 三按钮显隐位（wire 映射单一源=glue::gameover GRD_BUTTONS；
/// 极性=vt+0xd4 清位0 显/vt+0xd0 置位隐，与层 4 对话框级同一承载）+高度值
/// （刀C 起驱动发射根矩形——`FUN_6f0bd7c0` 尺度 setter 运行期写方定谳）。
/// DrawList 预期=变体高度为唯一几何差面（按钮族 Backdrop=EscMenuButtonTemplate
/// 空体声明——变体不动按钮布局）；码域外=结构化错误不猜（switch default
/// 支未在档）。
#[test]
fn ending_result_variant_button_layer() {
    use war3::game_hud::HudVariantError;
    use war3::game_session::HudSnapshot;
    use war3::glue::gameover::{self, Variant};
    use war3::glue::ingame::screen::NO_SCREEN;

    let session = real_session();
    let mut rt = HudRuntime::bind(&session, HudAssetContext::new(CORPUS)).unwrap();

    // Ending 态输入（同 ending_result_dialog_dynamic_emission 注记：三步原子
    // 不可驻留，按投影规则构造输入态——被测面=结果码→帧属性映射）。
    let ending_snap = HudSnapshot {
        phase: Phase::Ending,
        screen_enum: NO_SCREEN,
        ..session.hud_snapshot()
    };
    rt.apply_snapshot(&ending_snap);
    let (base_list, base_stats) = rt.first_frame();
    assert!(base_stats.result_dialog_visible);
    assert_eq!(base_stats.result_variant, None, "未施加变体");

    // 三按钮帧在 arena（FDF 树内子帧，名查=slot55 同名绑定面）。
    let buttons: Vec<(u32, war3::fdf::cframe::FrameId)> = gameover::GRD_BUTTONS
        .iter()
        .map(|b| {
            (
                b.field_off,
                rt.arena()
                    .find_child(b.name)
                    .unwrap_or_else(|| panic!("FDF 按钮帧 {} 应在 arena", b.name)),
            )
        })
        .collect();
    assert_eq!(buttons.len(), 3);
    // 基线（未施加变体）：三按钮 flags 位0 全 0（FDF 无显隐声明=构造零值=
    // 显示；walk 守卫 &3 不拦）。
    for &(_, f) in &buttons {
        assert_eq!(rt.arena().body(f).flags_c & 1, 0);
    }

    // 发射根矩形（机制④锚数学直证，刀C）：FDF 高 0.192——
    // cx=400/cy=300+0.05×800=340；W=268.8/H=153.6 → c=[263.2,265.6,416.8,534.4]。
    use war3::fdf::layout::LayoutRect;
    let host = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let close4 = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4);
    let rect = rt
        .ending_emission_rect("GameResultDialog", host, 800.0)
        .expect("锚契约成员");
    assert!(
        close4(rect.c, [263.2, 265.6, 416.8, 534.4]),
        "FDF 声明高 0.192 矩形：{:?}",
        rect.c
    );
    assert!(rt.ending_emission_rect("ConsoleUI", host, 800.0).is_none());

    // ── 变体 3=仅 Quit：Continue/Restart 隐藏（+0x170/+0x174 位0 置位）、
    //    Quit 恒显（+0x178 清位）——E-0177 G2 switch(p1) 3 档。──
    rt.apply_result_variant(3).expect("变体 3");
    assert_eq!(rt.result_variant(), Some(Variant::QuitOnly));
    assert_eq!(
        rt.result_button_visibility(),
        Some(gameover::variant_visibility(Variant::QuitOnly)),
        "可见性=glue::gameover 单一源直算"
    );
    for (field_off, f) in &buttons {
        let hidden = rt.arena().body(*f).flags_c & 1 == 1;
        match *field_off {
            0x170 | 0x174 => assert!(hidden, "field +{field_off:#x} 应隐藏"),
            0x178 => assert!(!hidden, "Quit 恒显"),
            off => panic!("未知按钮字段 +{off:#x}（GRD_BUTTONS 表外）"),
        }
    }
    // 高度自适应值（FUN_6f0bd7c0((0+0)*0.4+0.112)）：刀C 起驱动发射根矩形。
    let h = rt.result_dialog_height().unwrap();
    assert!((h - 0.112).abs() < 1e-6, "QuitOnly 高度=0.112，得 {h}");
    let rect = rt
        .ending_emission_rect("GameResultDialog", host, 800.0)
        .unwrap();
    assert!(
        close4(rect.c, [295.2, 265.6, 384.8, 534.4]),
        "QuitOnly 矩形 H=0.112×800=89.6（cy=340 保持）：{:?}",
        rect.c
    );
    // DrawList：CornerSize=48.0（scale=1000），矮框 H=112.0>2×48.0 ⇒ 全 9 片（基线 12+9；
    // 2026-12-12 CinematicPanel ctor 隐藏勘正＋CAM-CONSOLE 基线勘正＋R329 UiScale 勘正）。
    let (v3_list, v3_stats) = rt.first_frame();
    assert_eq!(v3_stats.quads, 21);
    // 对话框片起点=控制台基线 12 之后；cy_up=350, H=112 ⇒ y_px=[194,306], insets 10 ⇒ [242,204,558,296]。
    assert!(
        close4(v3_list.quads[12].dst, [242.0, 204.0, 558.0, 296.0]),
        "QuitOnly 背景片 dst={:?}",
        v3_list.quads[12].dst
    );
    assert_ne!(v3_list, base_list, "变体高度=几何差面（0.192→0.112）");
    assert_eq!(v3_stats.emission, base_stats.emission, "发射集成员表不变");
    assert_eq!(v3_stats.result_variant, Some(Variant::QuitOnly));
    // 幂等：同码重复施加逐位同值。
    rt.apply_result_variant(3).unwrap();
    let (v3b_list, v3b_stats) = rt.first_frame();
    assert_eq!(v3b_list, v3_list);
    assert_eq!(v3b_stats, v3_stats);

    // ── 变体 2=两者：三按钮全显（0x170/0x174/0x178 全清位）；高度 0.912。──
    rt.apply_result_variant(2).expect("变体 2");
    for &(_, f) in &buttons {
        assert_eq!(rt.arena().body(f).flags_c & 1, 0, "ContinueAndRestart 全显");
    }
    let h = rt.result_dialog_height().unwrap();
    assert!((h - 0.912).abs() < 1e-6, "两者高度=0.912，得 {h}");
    let rect = rt
        .ending_emission_rect("GameResultDialog", host, 800.0)
        .unwrap();
    assert!(
        close4(rect.c, [-24.8, 265.6, 704.8, 534.4]),
        "两者矩形 H=0.912×800=729.6（越屏段归合成器裁剪，不预裁）：{:?}",
        rect.c
    );
    let (v2_list, v2_stats) = rt.first_frame();
    // 对话框片起点=控制台基线 12 之后；cy_up=350, H=912 ⇒ y_px=[-206,706], insets 10 ⇒ [242,-196,558,696]。
    assert!(
        close4(v2_list.quads[12].dst, [242.0, -196.0, 558.0, 696.0]),
        "两者背景片 dst={:?}",
        v2_list.quads[12].dst
    );
    assert_eq!(v2_stats.result_variant, Some(Variant::ContinueAndRestart));

    // ── 码域外（E-0177 未决③：产生方返回域未证；switch default 支未在档）：
    //    结构化错误+状态不变（保持变体 2）。──
    assert_eq!(
        rt.apply_result_variant(4),
        Err(HudVariantError::UnprovenCode(4))
    );
    assert_eq!(rt.result_variant(), Some(Variant::ContinueAndRestart));
    for &(_, f) in &buttons {
        assert_eq!(rt.arena().body(f).flags_c & 1, 0, "错误施加不改动状态");
    }

    // ── 相位回落（真会话 BackToGlue）：对话框隐藏位在身（层 4）⇒ 动态成员
    //    不发射=回到 ctor 四帧基线（18 quads）；变体态留存（GOM/对话框
    //    一次性生命周期，无复位证据不猜复位）。──
    rt.update(&session);
    let (back_list, back_stats) = rt.first_frame();
    assert!(!back_stats.result_dialog_visible);
    assert_eq!(
        back_stats.result_variant,
        Some(Variant::ContinueAndRestart),
        "变体态不随相位复位"
    );
    assert_eq!(
        back_stats.quads, 12,
        "隐藏 ⇒ 回 ctor 四帧基线（CAM-CONSOLE 控制台基线 12；CinematicPanel 隐藏）"
    );
    assert_eq!(back_list.quads.len(), 12);

    println!(
        "PROBE RESULT-VARIANT fdf-height=0.192 quit-only-height=0.112 both-height=0.912 quads {}->{} bg-dst-y0 191.2->223.2",
        base_stats.quads, v3_stats.quads
    );
}
