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
