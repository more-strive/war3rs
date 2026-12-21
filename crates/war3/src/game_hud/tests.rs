use super::*;

#[test]
fn domain_set_matches_39_mapping_union() {
    // 22 档=fdf_archive 去重；域集 27=22+5 模板/明细档。
    let mapped: std::collections::BTreeSet<&str> = crate::hudframes::FRAMES
        .iter()
        .map(|f| fdf_domain_path(f.name))
        .collect();
    assert_eq!(mapped.len(), 22, "39 名映射并集=22 档");
    for path in &mapped {
        assert!(HUD_FDF_DOMAIN.contains(path), "映射档 {path} 应在域集内");
    }
    assert_eq!(HUD_FDF_DOMAIN.len(), 27);
}

#[test]
fn emission_set_is_ctor_direct_four() {
    // ctor 直建 39 域内四帧（体序 0x6f34a920<0x6f34ac5f<0x6f34ac97<
    // 0x6f34b3aa）；第五直建帧 SimpleConsole 非 39 域；余 35 名 ctor
    // 期零实例化。
    assert_eq!(
        FIRST_FRAME_EMISSION,
        &[
            "ConsoleUI",
            "ResourceBarFrame",
            "UpperButtonBarFrame",
            "CinematicPanel"
        ]
    );
    for name in FIRST_FRAME_EMISSION {
        assert!(crate::hudframes::FRAMES.iter().any(|f| f.name == *name));
        assert!(crate::hudframes::fdf_archive(name).is_some());
    }
}

#[test]
fn ctor_hidden_set_matches_ctor_hide_table() {
    // 互证钉（2026-12-12 WORLD-BLANK 定因窗）：FIRST_FRAME_CTOR_HIDDEN=
    // CGAMEUI_CTOR_HIDE ∩ FIRST_FRAME_EMISSION（权威表=hudframes，
    // 本表=交集投影）；行与 CGAMEUI_CTOR_FRAMES 的 slot/name join 一致，
    // 隐藏站字节链取值见 hud_cinepanel_ctorhide_e0193_e0177 套件。
    let inter: Vec<&str> = crate::hudframes::CGAMEUI_CTOR_HIDE
        .iter()
        .filter(|h| FIRST_FRAME_EMISSION.contains(&h.name))
        .map(|h| h.name)
        .collect();
    assert_eq!(FIRST_FRAME_CTOR_HIDDEN, inter.as_slice());
    for h in crate::hudframes::CGAMEUI_CTOR_HIDE {
        let row = crate::hudframes::CGAMEUI_CTOR_FRAMES
            .iter()
            .find(|r| r.name == h.name)
            .unwrap_or_else(|| panic!("{} ∈ CGAMEUI_CTOR_FRAMES", h.name));
        assert_eq!(row.slot, h.slot, "{} slot join", h.name);
        assert!(
            matches!(row.kind, crate::hudframes::CtorFrameBuildKind::ByName(..)),
            "{} 为按名建帧行",
            h.name
        );
    }
}

#[test]
fn slot3_census_matches_registry_groups() {
    // 普查计数 ↔ hudframes 类级独立复算（slot3_kind 直读，互证非复制）。
    let names: Vec<&'static str> = crate::hudframes::FRAMES.iter().map(|f| f.name).collect();
    let c = slot3_census(&names);
    assert_eq!(c.frames, 39);
    let simple = crate::hudframes::FRAMES
        .iter()
        .filter(|f| crate::hudframes::slot3_kind(f) == crate::hudframes::Slot3Kind::SimpleFamily)
        .count();
    let shared = crate::hudframes::FRAMES
        .iter()
        .filter(|f| {
            !matches!(
                crate::hudframes::slot3_kind(f),
                crate::hudframes::Slot3Kind::SimpleFamily | crate::hudframes::Slot3Kind::Own
            )
        })
        .count();
    assert_eq!(c.layout_track, simple);
    assert_eq!(c.layout_track, 19, "E-0209② simple 族 19 类");
    assert_eq!(c.group_shared, shared);
    assert_eq!(c.group_shared, 8, "DialogFamily 4+Generic 2+Item73 2");
    assert_eq!(c.own_dispatch, 39 - 19 - 8);
    // 臂级：刀12 表 20 行全路由——Arm 12+占位 8（ScriptDialog 区间行
    // 计 1 臂，闭包 12 值域业务名未证=同一未证域）。
    assert_eq!(c.arms_shape, 12);
    assert_eq!(c.arms_placeholder, 8);
}

/// 39 名 → 域内路径（与 fdf_archive 档名对齐）。
fn fdf_domain_path(name: &str) -> &'static str {
    let (archive, _) = crate::hudframes::fdf_archive(name).expect("39/39 命中");
    HUD_FDF_DOMAIN
        .iter()
        .copied()
        .find(|p| p.ends_with(archive))
        .unwrap_or_else(|| panic!("档 {archive} 不在域集"))
}

#[test]
fn ending_emission_contract_interlocks() {
    // 动态发射契约表（层 4）：成员 ⊆ 39 名注册表域、有 FDF 映射且在
    // 域集内（顶层声明——GameResultDialog.fdf 顶层 DIALOG，E-0177 G2）。
    assert_eq!(ENDING_EMISSION, &["GameResultDialog"]);
    for name in ENDING_EMISSION {
        assert!(crate::hudframes::FRAMES.iter().any(|f| f.name == *name));
        let (archive, _) = crate::hudframes::fdf_archive(name).unwrap();
        assert!(HUD_FDF_DOMAIN.iter().any(|p| p.ends_with(archive)));
    }
    // 显隐极性单一源对拍（glue::gameover::frame_vt；模型承载=flags_c
    // 位0 取反=显示——0xd4 显/0xd0 隐定谳）。
    assert_eq!(crate::glue::gameover::frame_vt::SHOW, 0xd4);
    assert_eq!(crate::glue::gameover::frame_vt::HIDE, 0xd0);
    // GameResultDialog 槽3=0x6f3a01b0 本类分发器（Own；E-0177 引用既有
    // 档）——非 simple 布局轨，动态发射不涉布局提交。
    assert_eq!(
        crate::hudframes::slot3_kind(
            crate::hudframes::FRAMES
                .iter()
                .find(|f| f.name == "GameResultDialog")
                .unwrap()
        ),
        crate::hudframes::Slot3Kind::Own
    );
}

/// 层 4b 契约互锁（零语料）：GRD 三按钮 wire 全异（wire→可见性分量映射的
/// 键唯一性前提）+ 四变体码全量 wire 映射 ↔ glue::gameover 可见性单一源
/// 对拍（不复制字面量）+ 高度公式分量一致性。
#[test]
fn result_variant_wire_interlocks() {
    use crate::glue::gameover::{self, ButtonWire, Variant};

    // 三按钮 wire 全异（Confirm/DirectCode(0)/Cancel——E-0177 GRD 四绑定）。
    let wires: Vec<ButtonWire> = gameover::GRD_BUTTONS.iter().map(|b| b.wire).collect();
    for (i, w) in wires.iter().enumerate() {
        assert!(
            wires[..i]
                .iter()
                .all(|o| std::mem::discriminant(o) != std::mem::discriminant(w)),
            "GRD_BUTTONS[{i}] wire 变体应互异（映射键唯一性）：{w:?}"
        );
    }
    // Quit 恒显（E-0177 G2「Quit 恒显示」）。
    assert!(gameover::variant_visibility(Variant::QuitOnly).quit_button);

    // 四变体全量：wire 映射 ↔ variant_visibility 分量逐项对拍（映射错误即红）。
    for code in 0..=3u32 {
        let v = gameover::variant(code).expect("0..=3 全定义");
        let vis = gameover::variant_visibility(v);
        for b in gameover::GRD_BUTTONS {
            let shown = wire_shown(b.wire, vis);
            match b.wire {
                ButtonWire::Confirm => assert_eq!(shown, vis.continue_button),
                ButtonWire::DirectCode(c) => {
                    assert_eq!(c, 0, "Restart 直接投递码=0（E-0177）");
                    assert_eq!(shown, vis.restart_button);
                }
                ButtonWire::Cancel => assert_eq!(shown, vis.quit_button),
            }
        }
    }
    // 高度公式分量序（FUN_6f0bd7c0((重开+继续)*0.4+0.112)——参数序
    // restart,continue 与 getter 取分量一致）。
    assert_eq!(gameover::dialog_height(true, false), 0.4 + 0.112);
    assert_eq!(gameover::dialog_height(false, true), 0.4 + 0.112);
    assert_eq!(gameover::dialog_height(true, true), 0.8 + 0.112);
    assert_eq!(gameover::dialog_height(false, false), 0.112);
}

/// 刀C 契约互锁（零语料）：发射根锚表 ⊆ ENDING_EMISSION；锚 y=0.05f 位形
/// =e0177 增补 asm 字面 `0x3d4ccccd`（勘正 G2 文字 0.108f=0x3DDD70A4 不在体）。
#[test]
fn ending_root_anchor_contract() {
    assert!(!ENDING_ROOT_ANCHOR.is_empty());
    for (name, y) in ENDING_ROOT_ANCHOR {
        assert!(
            ENDING_EMISSION.contains(name),
            "锚契约成员 {name} 应在动态发射集内"
        );
        assert_eq!(
            y.to_bits(),
            0x3d4c_cccd,
            "{name} 锚 y=0.05f 位形（asm 定谳）"
        );
    }
    assert!(ENDING_ROOT_ANCHOR
        .iter()
        .any(|(n, _)| *n == "GameResultDialog"));
}

// ─────────────────────────
// 层 5 世界数据接线（零语料契约面+差分纯函数）
// ─────────────────────────

/// 六面元素契约互锁：元素计数=任务口径六面；帧域全部在 39 名注册表内
/// （E-0209⑤ 对档）；血条三帧=嵌套声明族（无独立树）；选择框/技能栏帧域
/// 空（代码建帧/引擎域）；六面 Pending 清单全部非空（未证数值不产出的
/// 纪律载体）。
#[test]
fn element_contracts_pin_six_faces() {
    assert_eq!(ELEMENT_CONTRACTS.len(), 6, "任务六面");
    let elements: Vec<HudElement> = ELEMENT_CONTRACTS.iter().map(|c| c.element).collect();
    assert_eq!(
        elements,
        vec![
            HudElement::UnitPanel,
            HudElement::HealthBar,
            HudElement::Selection,
            HudElement::ResourceBar,
            HudElement::SkillBar,
            HudElement::Hint,
        ],
        "序=任务口径序（单位面板/血条/选择框/资源栏/技能栏/提示）"
    );
    for c in ELEMENT_CONTRACTS {
        assert!(!c.pending.is_empty(), "{:?} 应有数据源未证清单", c.element);
        for name in c.frames {
            assert!(
                crate::hudframes::FRAMES.iter().any(|f| f.name == *name),
                "{:?} 帧域成员 {name} 应在 39 名注册表内",
                c.element
            );
            assert!(
                crate::hudframes::fdf_archive(name).is_some(),
                "{name} 应有 FDF 映射（E-0209⑤ 39/39）"
            );
        }
    }
    // 帧域计数钉值（E-0209⑤：SimpleInfoPanel.fdf 12 顶层+3 深度1；其余两
    // 单帧域+两空域）。
    let by = |e: HudElement| ELEMENT_CONTRACTS.iter().find(|c| c.element == e).unwrap();
    assert_eq!(by(HudElement::UnitPanel).frames.len(), 12);
    assert_eq!(by(HudElement::HealthBar).frames.len(), 3);
    assert_eq!(by(HudElement::ResourceBar).frames, &["ResourceBarFrame"]);
    assert_eq!(by(HudElement::Hint).frames, &["ConsoleUI"]);
    assert!(by(HudElement::Selection).frames.is_empty());
    assert!(by(HudElement::SkillBar).frames.is_empty());
    // 血条三帧=嵌套声明族（无独立树；帧实体在 SimpleInfoPanel 顶层子树内）。
    for name in HEALTH_BAR_FRAMES {
        let hit = crate::hudframes::FRAMES.iter().find(|f| f.name == *name);
        assert_eq!(
            crate::hudframes::slot3_kind(hit.unwrap()),
            crate::hudframes::Slot3Kind::SimpleFamily,
            "{name} 应属 simple 族（SIMPLESTATUSBAR=SimpleInfoPanel 内嵌）"
        );
    }
    // 六面帧域互不重叠（单位面板 12 顶层与血条 3 嵌套不同名；资源栏/提示
    // 单帧互异）。
    let mut all: Vec<&str> = ELEMENT_CONTRACTS
        .iter()
        .flat_map(|c| c.frames.iter().copied())
        .collect();
    all.sort_unstable();
    let total = all.len();
    all.dedup();
    assert_eq!(all.len(), total, "六面帧域不应重叠");
}

/// 差分纯函数（零语料）：首账/幂等/逐字段翻转/选择集进出与清空。
#[test]
fn world_diff_reports_field_deltas() {
    use crate::glue::ingame::screen::NO_SCREEN;
    use crate::world_entities::EntityId;

    fn snap(phase: Phase, paused: bool, exited: bool) -> crate::game_session::HudSnapshot {
        crate::game_session::HudSnapshot {
            phase,
            screen_enum: NO_SCREEN,
            paused,
            map_name: "Booty Bay".into(),
            w3i_version: 18,
            terrain: None,
            player_count: 2,
            exited,
        }
    }
    fn world(selection: &[u32], game_ms: i32, game_state: i32) -> HudWorldData {
        HudWorldData {
            selection: selection
                .iter()
                .map(|&id| SelectedEntityFace {
                    entity: EntityId::new(id),
                    obj_id: *b"XXXX",
                    placement: None,
                    unit: None,
                    vitals: None,
                    obj: None,
                    attrs: None,
                })
                .collect(),
            unresolved_selection: Box::new([]),
            clock: WorldClockFace {
                game_state,
                game_ms,
                ..Default::default()
            },
        }
    }

    // 首账：世界域免差分，会话域按快照基线（bind 基线=同相位）→仅 first_apply。
    let base_snap = snap(Phase::WaitWorld, false, false);
    let base_world = world(&[1, 2], 0, 0);
    let d = diff_world(Some(&base_snap), None, &base_snap, &base_world);
    assert!(d.first_apply);
    assert!(!d.is_empty(), "首账非空（first_apply 在身）");
    // 幂等：同数据重施加=空差分。
    let d = diff_world(Some(&base_snap), Some(&base_world), &base_snap, &base_world);
    assert!(d.is_empty(), "同数据重施加应空差分：{d:?}");
    // 相位翻转（WaitWorld→Ending）+屏枚举同值（无屏哨兵两侧同）。
    let end_snap = snap(Phase::Ending, false, false);
    let d = diff_world(Some(&base_snap), Some(&base_world), &end_snap, &base_world);
    assert_eq!(d.phase, Some((Phase::WaitWorld, Phase::Ending)));
    assert_eq!(d.screen_enum, None, "两侧无屏哨兵同值");
    assert!(!d.is_empty());
    // 暂停翻转+退出置位+时钟两读数推进。
    let mut s2 = snap(Phase::WaitWorld, true, true);
    s2.screen_enum = 0x0c;
    let w2 = world(&[1, 2], 5000, 4);
    let d = diff_world(Some(&base_snap), Some(&base_world), &s2, &w2);
    assert_eq!(d.paused, Some((false, true)));
    assert_eq!(d.exited, Some(true));
    assert_eq!(d.game_ms, Some((0, 5000)));
    assert_eq!(d.game_state, Some((0, 4)));
    assert_eq!(d.screen_enum, Some((NO_SCREEN, 0x0c)));
    // 选择集：加员/去员/清空（select_only 替换=旧全去+新全加）。
    let w3 = world(&[2, 7], 0, 0);
    let d = diff_world(Some(&base_snap), Some(&base_world), &base_snap, &w3);
    assert_eq!(d.selection_added, vec![EntityId::new(7)].into_boxed_slice());
    assert_eq!(
        d.selection_removed,
        vec![EntityId::new(1)].into_boxed_slice()
    );
    assert!(!d.selection_cleared);
    let w4 = world(&[], 0, 0);
    let d = diff_world(Some(&base_snap), Some(&base_world), &base_snap, &w4);
    assert!(d.selection_cleared);
    assert_eq!(
        d.selection_removed,
        vec![EntityId::new(1), EntityId::new(2)].into_boxed_slice()
    );
    assert!(d.selection_added.is_empty());
    // 退出回退（true→false）不报（一次性置位语义）。
    let d = diff_world(Some(&s2), Some(&w2), &base_snap, &w2);
    assert_eq!(d.exited, None, "退出回退不报（每会话一次）");
}

#[test]
fn quest_view_requires_enabled_and_discovered() {
    use crate::world_runtime::quest_board::quest::{self, QuestStore};
    let mut store = QuestStore::new();
    // First in list is required but undiscovered: must not block later
    // eligible quests (E-0311 Q1: 0x6f3a8050 shows details only when
    // discovered && enabled).
    let hidden = store.create_quest(true, false, true);
    let optional = store.create_quest(true, true, false);
    let required = store.create_quest(true, true, true);
    store.set_title(hidden, "hidden");
    store.set_title(optional, "optional");
    store.set_title(required, "required");
    assert_eq!(
        upper_dialog::first_quest_for_view(&store).map(|q| q.title.as_str()),
        Some("required")
    );
    assert!(store.set_flag(required, quest::FLAG_ENABLED, false));
    assert_eq!(
        upper_dialog::first_quest_for_view(&store).map(|q| q.title.as_str()),
        Some("optional")
    );
    assert!(store.set_flag(optional, quest::FLAG_DISCOVERED, false));
    assert_eq!(upper_dialog::first_quest_for_view(&store), None);
    assert!(store.set_flag(hidden, quest::FLAG_DISCOVERED, true));
    assert_eq!(
        upper_dialog::first_quest_for_view(&store).map(|q| q.title.as_str()),
        Some("hidden")
    );
}

// ─────────────────────────
// 层 6 顶部 HUD 端到端（E-0311 Q1 JASS 原生任务→任务板→HUD；E-0209 C4 屏上
// 发射态）——DotA 语料门（缺失时非 WAR3_REQUIRE_DOTA_CORPUS 静默跳过）。
// ─────────────────────────

/// DotA 语料就绪判定（同 `top_hud_tests` 口径：缺失时非强置语料环境即跳过）。
fn dota_corpus_ready() -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let root = data.join("WarcraftIIIFrozenThrone");
    let map = data.join("DotA v6.83d.w3x");
    if !root.join("Game.dll").is_file() || !map.is_file() {
        assert_ne!(
            std::env::var("WAR3_REQUIRE_DOTA_CORPUS").as_deref(),
            Ok("1")
        );
        eprintln!("SKIP_ENV missing DotA or baseline install");
        return None;
    }
    Some((root, map))
}

/// DotA 会话（`LoadSession` 直达，同 `game_hud_session_e0255::real_session` 形）。
fn corpus_session(map: &std::path::Path) -> crate::game_session::GameSession {
    let policy = crate::game_session::LoadPolicy {
        base_files: &["war3map.w3i"],
    };
    match crate::game_session::LoadSession::new(map, policy).run() {
        crate::game_session::StartOutcome::Started(s) => s,
        other => panic!("DotA 会话链应 Started：{other:?}"),
    }
}

/// JASS 原生任务 75 桥 → `QuestBoardState` → `HudRuntime` 任务视图/任务按钮
/// 端到端（E-0311 Q1；脚本桥先例 `quest_board_e0311::bridge::core`——
/// `TickExecCore::new`＋字面量串表＋本地槽；零 REA job、零启动器）。
#[test]
fn quest_natives_flow_into_top_hud() {
    use crate::jass::slot_kind;
    use crate::script_runtime::stream_vm::{NativeBridge, Slot};
    use crate::script_runtime::tick_exec::TickExecCore;

    let Some((root, map)) = dota_corpus_ready() else {
        return;
    };
    let session = corpus_session(&map);
    let hud = &mut HudRuntime::bind(&session, HudAssetContext::new(root)).expect("bind HUD");

    let mut core = TickExecCore::new();
    core.set_literal_strings(&[
        "".to_owned(),
        "TRIGSTR_9001".to_owned(),
        "TRIGSTR_9002".to_owned(),
        "q2\u{6807}\u{9898}".to_owned(),
    ]);
    core.map_host_mut().local_slot = Some(1);
    let s = |id| Slot {
        kind: slot_kind::STRING,
        value: id,
    };
    let yes = Slot {
        kind: slot_kind::BOOLEAN,
        value: 1,
    };
    let no = Slot {
        kind: slot_kind::BOOLEAN,
        value: 0,
    };
    let call = |core: &mut TickExecCore, name: &str, args: &[Slot]| -> Slot {
        core.try_call(name, args)
            .unwrap_or_else(|e| panic!("{name} 桥调用失败：{e:?}"))
    };

    // ⓪ world_build.rs 同序两站：load_upper_skin → install_board_strings
    //    （launch_world 同形序；地图 WTS 真实条目经 TRIGSTR 写面原样入店，
    //    DotA war3map.wts 实际键值对拍，不手抄）。
    hud.load_upper_skin(&map);
    hud.install_board_strings(core.quest_board_mut());
    {
        let (idx, text) = {
            let boards = core.quest_board();
            assert!(!boards.wts.is_empty(), "DotA 地图 WTS 经 install_board_strings 装载非空");
            let (&idx, text) = boards.wts.iter().next().unwrap();
            (idx, text.clone())
        };
        let lit = Slot {
            kind: slot_kind::STRING,
            value: core.strings.intern(&format!("TRIGSTR_{idx}")),
        };
        let h0 = call(&mut core, "CreateQuest", &[]);
        call(&mut core, "QuestSetTitle", &[h0, lit]);
        let id = *core.quest_board().quests.order().last().unwrap();
        assert_eq!(
            core.quest_board().quests.quest(id).unwrap().title,
            text.as_str(),
            "地图 WTS 真实条目 idx={idx} 经 install_board_strings 写时展开"
        );
        call(&mut core, "DestroyQuest", &[h0]);
    }

    // ① CreateQuest（0x6f1de5f0）：EnableQuestBtn(1)＋flag_3c4＋尾插 → 任务
    //    按钮启用经 sync_quests 进 upper_enabled(0)。
    let h1 = call(&mut core, "CreateQuest", &[]);
    {
        let boards = core.quest_board();
        assert!(boards.hud.quest_button_enabled);
        assert!(boards.hud.quest_log_flag_3c4);
    }
    hud.sync_quests(core.quest_board());
    assert!(hud.upper_enabled(0));

    // ② QuestSetTitle/QuestSetDescription 写 `TRIGSTR_` 形串：经任务板 WTS
    //    供给面写时展开（E-0311；WTS＝测试注册条目，先例
    //    `quest_board_e0311::bridge`），再经 sync_quests 进任务视图。
    core.quest_board_mut()
        .wts
        .insert(9001, "\u{53d1}\u{73b0}\u{54e8}\u{5175}".to_owned());
    core.quest_board_mut()
        .wts
        .insert(9002, "\u{54e8}\u{5175}\u{63cf}\u{8ff0}".to_owned());
    call(&mut core, "QuestSetTitle", &[h1, s(1)]);
    call(&mut core, "QuestSetDescription", &[h1, s(2)]);
    {
        let id = *core.quest_board().quests.order().last().unwrap();
        let q = core.quest_board().quests.quest(id).unwrap();
        assert_eq!(q.title, "\u{53d1}\u{73b0}\u{54e8}\u{5175}");
        assert_eq!(q.description, "\u{54e8}\u{5175}\u{63cf}\u{8ff0}");
    }
    core.quest_board_mut().hud.quest_dialog_open = true;
    hud.sync_quests(core.quest_board());
    assert_eq!(hud.quest_view.text().0, "\u{53d1}\u{73b0}\u{54e8}\u{5175}");
    assert_eq!(hud.quest_view.text().1, "\u{54e8}\u{5175}\u{63cf}\u{8ff0}");

    // ③ 选首与回退：`0x6f3a8050` 先过滤 ENABLED∧DISCOVERED 再 required 先；
    //    无合格任务 ⇒ 标题/描述清空。非 TRIGSTR 串原样入视图。
    let h2 = call(&mut core, "CreateQuest", &[]);
    call(&mut core, "QuestSetTitle", &[h2, s(3)]);
    hud.sync_quests(core.quest_board());
    assert_eq!(
        hud.quest_view.text().0,
        "\u{53d1}\u{73b0}\u{54e8}\u{5175}",
        "序内首个必选任务在视图"
    );
    call(&mut core, "QuestSetEnabled", &[h1, no]);
    hud.sync_quests(core.quest_board());
    assert_eq!(
        hud.quest_view.text().0,
        "q2\u{6807}\u{9898}",
        "h1 退出资格 ⇒ required 回退 h2"
    );
    call(&mut core, "QuestSetDiscovered", &[h2, no]);
    hud.sync_quests(core.quest_board());
    assert_eq!((hud.quest_view.text()), ("", ""), "无合格任务 ⇒ 视图清空");

    // ④ DestroyQuest（0x6f1df710）：销毁任务退出候选集；视图回退剩余任务。
    call(&mut core, "QuestSetDiscovered", &[h2, yes]);
    hud.sync_quests(core.quest_board());
    assert_eq!(hud.quest_view.text().0, "q2\u{6807}\u{9898}");
    call(&mut core, "DestroyQuest", &[h1]);
    assert_eq!(core.quest_board().quests.order().len(), 1, "销毁移除候选");
    call(&mut core, "DestroyQuest", &[h2]);
    hud.sync_quests(core.quest_board());
    assert_eq!(hud.quest_view.text().0, "", "全部销毁 ⇒ 视图清空");

    // ⑤ ForceQuestDialogUpdate（0x6f1e0e20）：关框只置 quest_dialog_dirty；
    //    开框重建＋清脏＋计数。
    let h3 = call(&mut core, "CreateQuest", &[]);
    call(&mut core, "QuestSetTitle", &[h3, s(3)]);
    core.quest_board_mut().hud.quest_dialog_open = false;
    let (rebuilds0, force0) = {
        let b = core.quest_board();
        (b.hud.quest_dialog_rebuilds, b.hud.force_update_calls)
    };
    call(&mut core, "ForceQuestDialogUpdate", &[]);
    {
        let b = core.quest_board();
        assert_eq!(b.hud.force_update_calls, force0 + 1);
        assert_eq!(b.hud.quest_dialog_rebuilds, rebuilds0, "关框不重建");
        assert!(b.hud.quest_dialog_dirty, "关框只置挂起重build");
    }
    core.quest_board_mut().hud.quest_dialog_open = true;
    call(&mut core, "ForceQuestDialogUpdate", &[]);
    {
        let b = core.quest_board();
        assert_eq!(b.hud.quest_dialog_rebuilds, rebuilds0 + 1, "开框重建");
        assert!(!b.hud.quest_dialog_dirty, "重建清脏");
    }
    hud.sync_quests(core.quest_board());
    assert_eq!(hud.quest_view.text().0, "q2\u{6807}\u{9898}");

    // ⑥ FlashQuestDialogButton（0x6f1e08a0）：开框不新启动闪烁；关框启动
    //    闪烁旗＋计数（启停动画归 HUD 线，不在证据内不推断）。
    {
        let b = core.quest_board_mut();
        b.hud.quest_button_flashing = false;
        b.hud.flash_btn_calls = 0;
        b.hud.quest_log_modified_plays = 0;
    }
    core.quest_board_mut().hud.quest_dialog_open = true;
    call(&mut core, "FlashQuestDialogButton", &[]);
    {
        let b = core.quest_board();
        assert!(b.hud.quest_button_enabled);
        assert!(!b.hud.quest_button_flashing, "开框不新启动闪烁");
        assert_eq!(
            (b.hud.flash_btn_calls, b.hud.quest_log_modified_plays),
            (1, 1)
        );
    }
    core.quest_board_mut().hud.quest_dialog_open = false;
    call(&mut core, "FlashQuestDialogButton", &[]);
    {
        let b = core.quest_board();
        assert!(b.hud.quest_button_flashing, "关框启动闪烁");
        assert_eq!(b.hud.flash_btn_calls, 2);
    }

    // ⑦ 边界：关框 sync 保持旧视图（重开时刷新）；重开＋sync 无合格清空。
    call(&mut core, "DestroyQuest", &[h3]);
    hud.sync_quests(core.quest_board());
    assert_eq!(
        hud.quest_view.text().0,
        "q2\u{6807}\u{9898}",
        "关框 sync 保持旧视图"
    );
    core.quest_board_mut().hud.quest_dialog_open = true;
    hud.sync_quests(core.quest_board());
    assert_eq!(hud.quest_view.text().0, "", "重开＋sync ⇒ 无合格清空");
}

/// 屏上发射态（E-0209 C4）：禁用 Quests 悬停无 ADD 高亮、行选按状态机
/// （禁用 row2、Pushed row1、启用 row0）；ADD 高亮＝row3＋模式 3。
#[test]
fn upper_button_draw_states_and_hover_gating() {
    let Some((root, map)) = dota_corpus_ready() else {
        return;
    };
    let session = corpus_session(&map);
    let hud = &mut HudRuntime::bind(&session, HudAssetContext::new(root)).expect("bind HUD");
    hud.resize_viewport(800, 600);
    let bounds = hud.upper_button_bounds();
    assert!(bounds.iter().all(Option::is_some), "{bounds:?}");
    let (quests, menu) = (bounds[0].unwrap(), bounds[1].unwrap());
    let center = |r: [f32; 4]| [(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0];
    let slice = |row: usize| {
        let (l, r, t, b) = upper_buttonbar::STATE_SLICES[row];
        [l, t, r, b]
    };
    // 顶部四钮 quad 以 dst=按钮矩形识别（发射层会把裸名纹理重映射为真实
    // 资产路径——first_frame skins_resolved 重映射，纹理名不可作过滤键）。
    let bound_set: Vec<[f32; 4]> = bounds.iter().flatten().copied().collect();
    let btn_quads = |list: &DrawList| -> Vec<crate::render::frameui::DrawQuad> {
        list.quads
            .iter()
            .filter(|q| bound_set.iter().any(|b| *b == q.dst))
            .cloned()
            .collect()
    };

    // ① 新绑定初态＝Quests 禁用（C1 装配站 `disable_quests` 恰 1）：悬停其
    //    上不出 ADD 高亮（hover 门 `upper_enabled`），Quests 切片=row2。
    assert!(!hud.upper_enabled(0));
    let (list, _) = hud.first_frame_with_controls(
        None,
        Some(UpperButtonInput {
            cursor: Some(center(quests)),
            pressed: None,
        }),
    );
    let btn = btn_quads(&list);
    assert_eq!(btn.len(), 4, "禁用钮悬停无 ADD 高亮：{btn:?}");
    assert!(btn.iter().any(|q| q.dst == quests && q.uv == slice(2)));
    assert!(
        btn.iter()
            .all(|q| list.texture_modes[q.texture as usize] == 0),
        "无 ADD 模式纹理"
    );

    // ② pressed 输入打在禁用 Quests 上仍=row2（CSimpleButton 按下门
    //    `[+0x138]!=0`：禁用不进 Pushed）。
    let (list, _) = hud.first_frame_with_controls(
        None,
        Some(UpperButtonInput {
            cursor: None,
            pressed: Some(0),
        }),
    );
    let btn2 = btn_quads(&list);
    assert_eq!(btn2.len(), 4);
    assert!(btn2.iter().any(|q| q.dst == quests && q.uv == slice(2)));

    // ③ 启用 Quests＋悬停/按下 Menu：四钮＋第 5 枚 ADD 高亮（row3＋模式 3）；
    //    Menu pressed=row1；启用 Quests=row0。
    let mut boards = crate::world_runtime::quest_board::QuestBoardState::new();
    boards.create_quest();
    hud.sync_quests(&boards);
    assert!(hud.upper_enabled(0));
    let (list, _) = hud.first_frame_with_controls(
        None,
        Some(UpperButtonInput {
            cursor: Some(center(menu)),
            pressed: Some(1),
        }),
    );
    let btn3 = btn_quads(&list);
    assert_eq!(btn3.len(), 5, "启用钮悬停＝四钮＋ADD 高亮");
    assert!(btn3.iter().any(|q| {
        q.dst == menu
            && q.uv == slice(3)
            && list.texture_modes[q.texture as usize] == upper_buttonbar::HIGHLIGHT_ALPHA_MODE_ADD
    }));
    assert!(btn3.iter().any(|q| q.dst == menu && q.uv == slice(1)));
    assert!(btn3.iter().any(|q| q.dst == quests && q.uv == slice(0)));
}

/// 文本层状态断言（E-0209 C4 三色＋Pushed 偏移＋禁用键选择）：合成串域把
/// 启用键 `KEY_QUESTS`（窄 "II"）与禁用键 `QUESTS`（宽 "WWWW"）区分开，
/// 键选择经标签宽度可观察；偏移/颜色按常量位值机械断言。
#[cfg(feature = "fontraster")]
#[test]
fn upper_button_text_colors_offsets_and_disabled_key_selection() {
    let Some((root, map)) = dota_corpus_ready() else {
        return;
    };
    let session = corpus_session(&map);
    let hud = &mut HudRuntime::bind(&session, HudAssetContext::new(root)).expect("bind HUD");
    hud.resize_viewport(800, 600);

    let mut doc = crate::fdf::Document::default();
    doc.stmts.push(crate::fdf::Stmt::StringList(
        [
            ("KEY_QUESTS", "II"),
            ("QUESTS", "WWWW"),
            ("KEY_MENU", "MM"),
            ("KEY_ALLIES", "AA"),
            ("KEY_CHAT", "CC"),
            ("KEY_LOG", "LL"),
        ]
        .iter()
        .map(|(k, v)| crate::fdf::StringListEntry {
            ident: (*k).to_owned(),
            values: vec![crate::fdf::Value::Str((*v).to_owned())],
        })
        .collect(),
    ));
    let domain = crate::fdf::tree::StringDomain::from_documents([&doc]).unwrap();
    let strings = crate::glue::getstr::GetStringTables::from_domains(
        &domain,
        &crate::fdf::tree::StringDomain::default(),
    );
    let font =
        crate::menuflow::assemble::font::assemble_font_reads(&mut |p| hud.read_bytes(p)).unwrap();
    let mut provider = crate::render::atlas::AtlasGlyphProvider::new(font.cache, font.atlas, 0)
        .with_font_file(font.file);
    if let Some(cache) = font.cjk_cache {
        provider = provider.with_cjk_cache(cache);
    }

    let quests = hud.upper_button_bounds()[0].unwrap();
    let input = |pressed| UpperButtonInput {
        cursor: None,
        pressed,
    };
    fn quests_quads<'a>(
        quads: &'a [crate::render::frameui::DrawQuad],
        quests: &[f32; 4],
    ) -> Vec<&'a crate::render::frameui::DrawQuad> {
        quads
            .iter()
            .filter(|q| q.dst[0] < quests[2] && quests[0] < q.dst[2])
            .collect()
    }
    let span_x = |quads: &[&crate::render::frameui::DrawQuad]| {
        quads.iter().map(|q| q.dst[2]).fold(f32::MIN, f32::max)
            - quads.iter().map(|q| q.dst[0]).fold(f32::MAX, f32::min)
    };
    let text =
        |hud: &HudRuntime, pressed| hud.upper_button_text(input(pressed), &provider, &strings);

    // 禁用（新绑定初态）：键=QUESTS（宽）＋色=Disabled(0.4,0.4,0.4)；
    // pressed 输入不应用 Pushed 偏移（禁用不进 Pushed）。
    let off = text(hud, None);
    let off_q = quests_quads(&off, &quests);
    assert!(!off_q.is_empty(), "禁用 Quests 文本行在");
    assert!(
        off_q.iter().all(|q| q.color == [0.4, 0.4, 0.4, 1.0]),
        "Disabled 三色模板"
    );
    let off_span = span_x(&off_q);
    let pushed = text(hud, Some(0));
    let pushed_q = quests_quads(&pushed, &quests);
    assert_eq!(pushed_q.len(), off_q.len());
    for (a, b) in off_q.iter().zip(pushed_q.iter()) {
        assert_eq!(a.dst, b.dst, "禁用不应用 Pushed 偏移");
    }

    // 启用：键=KEY_QUESTS（窄）＋色=Normal 白；宽度差即禁用键选择可观察。
    let mut boards = crate::world_runtime::quest_board::QuestBoardState::new();
    boards.create_quest();
    hud.sync_quests(&boards);
    let on = text(hud, None);
    let on_q = quests_quads(&on, &quests);
    assert!(
        on_q.iter().all(|q| q.color == [1.0, 1.0, 1.0, 1.0]),
        "Normal 三色模板"
    );
    let on_span = span_x(&on_q);
    assert!(
        on_span < off_span,
        "启用=KEY_QUESTS(II) 禁用=QUESTS(WWWW) ⇒ 禁用键选择可观察：{on_span} vs {off_span}"
    );

    // 启用＋pressed：整矩形 Pushed 偏移 (0.001,-0.001)·(sx,sy)=1000 ⇒
    // 四分量各 +1.0px（C4 `ButtonPushedTextOffset` 位型）。
    let on_pushed = text(hud, Some(0));
    let onp_q = quests_quads(&on_pushed, &quests);
    assert_eq!(onp_q.len(), on_q.len());
    for (a, b) in on_q.iter().zip(onp_q.iter()) {
        for k in 0..4 {
            assert!(
                (b.dst[k] - (a.dst[k] + 1.0)).abs() < 1e-3,
                "Pushed 偏移 +0.001×1000：{k}"
            );
        }
    }
}
