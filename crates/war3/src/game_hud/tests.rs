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
