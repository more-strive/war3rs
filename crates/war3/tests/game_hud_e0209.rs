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
const CINE_EXPECTED_QUADS: usize = 14;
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
    // 裸名纹理（EscMenu 族模板名，非文件路径）：直查不中→经 war3skins.txt
    // 解析域回落（E-0183① 映射链；生效档=链首中 War3Patch.mpq 副本，E-0130/
    // E-0040）。四键均在 [Default] 节（Human 路径值；CinematicBorder/EscMenuBorder
    // 与 E-0183 Border 族钉值吻合）——门关（skin=None）即全解析，缺失清单空。
    assert!(
        stats.missing_textures.is_empty(),
        "缺失纹理：{:?}",
        stats.missing_textures
    );
    assert_eq!(
        stats.skins_resolved,
        vec![
            (
                "EscMenuBackground".to_string(),
                "UI\\Widgets\\EscMenu\\Human\\human-options-menu-background.blp".to_string()
            ),
            (
                "CinematicBorder".to_string(),
                "UI\\Widgets\\EscMenu\\Human\\human-cinematic-border.blp".to_string()
            ),
            (
                "EscMenuBlankBackground".to_string(),
                "UI\\Widgets\\EscMenu\\Human\\blank-background.blp".to_string()
            ),
            (
                "EscMenuBorder".to_string(),
                "UI\\Widgets\\EscMenu\\Human\\human-options-menu-border.blp".to_string()
            ),
        ],
        "裸名→[Default] 节值（生效档语料钉值）"
    );
    // 解析重映射后：DrawList 纹理表=真实资产路径（渲染层直用），stats 同源。
    let resolved_paths: Vec<String> = stats
        .skins_resolved
        .iter()
        .map(|(_, v)| v.clone())
        .collect();
    assert_eq!(list.textures, resolved_paths);
    assert_eq!(stats.textures, list.textures);
    // 可重复调用（纯走查）：二次调用逐位同值。
    let (list2, stats2) = rt.first_frame();
    assert_eq!(list, list2);
    assert_eq!(stats, stats2);
    // 结构化单行含全部计数字段。
    let line = stats.summary_line();
    assert!(line.contains("ui-built=true"));
    assert!(line.contains("emission=ConsoleUI,ResourceBarFrame,UpperButtonBarFrame,CinematicPanel"));
    assert!(line.contains("frames=39/"));
    assert!(line.contains(&format!("quads={}", stats.quads)));
    // 布局轨消费计数（仲裁件② 裁定「消费」）：普查+生效域。
    assert!(line.contains("skins-resolved=4"));
    assert!(line.contains("slot3-routed=39"));
    assert!(line.contains("layout-track=19"));
    assert!(line.contains("layout-eff=3/19"));
    // 逐发射成员 quad 归因（结构事实，语料级）：ConsoleUI=SIMPLEFRAME，simple
    // 族无 Backdrop 纹理面（控制台皮肤走运行期代码路径）——树内
    // BackdropBackground 属性面计数=0 ⇒ 该成员零纹理 quad；CinematicPanel
    // 的 Backdrop 面计数与 quad 数按语料结构钉值（下方断言）。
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
    assert_eq!(stats.quads, CINE_EXPECTED_QUADS);
    assert_eq!(stats.textures.len(), CINE_EXPECTED_TEXTURES);
    println!(
        "PROBE {} textured-nodes={}/{}",
        line, textured, cine_textured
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
    assert_eq!(
        get("CinematicBorder"),
        r"UI\Widgets\EscMenu\Orc\orc-cinematic-border.blp"
    );
    assert_eq!(
        get("EscMenuBorder"),
        r"UI\Widgets\EscMenu\Orc\orc-options-menu-border.blp"
    );
    assert_eq!(
        get("EscMenuBackground"),
        r"UI\Widgets\EscMenu\Orc\orc-options-menu-background.blp"
    );
    assert_eq!(
        get("EscMenuBlankBackground"),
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
    assert_eq!(base_stats.quads, CINE_EXPECTED_QUADS, "基线=ctor 四帧");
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
    // ── 0 quads 归因钉断言（结构事实，语料级——沿 ConsoleUI 0-quad 先例）──
    // GameResultDialog 树内全部纹理面（BackdropBackground 节点）零 FDF 布局
    // 输入：GameResultBackdrop 尺寸=DIALOG 的 DialogBackdrop 属性**运行期机制**
    // （E-0165 splash 同款「DialogBackdrop 属性同名绑定」；framedef 0x153=t20
    // 串属性只落定义侧，不落帧布局）；按钮族 Backdrop=EscMenuButtonTemplate
    // 空体声明（ControlBackdrop 机制同族）。布局写方未证 ⇒ 求值环哨兵失败 ⇒
    // 零纹理 quad；root 位置锚=slot55 居中锚（FUN_6f0bd8a0(4,this+0xb4,4,0,
    // 0.108f,1)，E-0177 G2+E-0222③ y 原样写入）FDF 侧缺位，同因不注入。
    assert_eq!(
        end_stats.quads, base_stats.quads,
        "动态成员子树零纹理 quad（布局写方未证不伪造，归因见上注）"
    );
    assert_eq!(end_list, base_list, "DrawList 内容与基线逐位同值（零贡献）");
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
        assert!(
            n.layout.points.is_empty() && !n.layout.set_all_points,
            "纹理面 {} 应零 FDF 布局输入（0-quad 归因）",
            n.name.as_deref().unwrap_or("?")
        );
    }
    assert!(
        end_stats.missing_textures.is_empty(),
        "缺失纹理：{:?}",
        end_stats.missing_textures
    );
    // 纹理面：基线纹理全保留（动态成员零贡献 ⇒ 纹理表不变）。
    for t in &base_list.textures {
        assert!(end_list.textures.contains(t), "基线纹理 {t} 应保留");
    }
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
