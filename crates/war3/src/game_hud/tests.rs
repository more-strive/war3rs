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
