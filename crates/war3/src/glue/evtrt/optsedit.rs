//! Options 控件编辑通道（`0x400c0064` 直发族；E-0102 事实③ + E-0120 事实④
//! + E-0121④；**w37 第 1 轮判读收口**——case 体/注册段/名字表三方机械锚）。
//!
//! **通道语义**：Options 三子页里的直发控件（复选/滑条/菜单）由控件族自身
//! 向屏槽3 投递 case 号，case 号即槽3 事件号。控件名↔case↔偏好 id 对表
//! （原未决①，已闭）：注册段汇编（raw e0167d `0x6f290b8e..`：
//! `MOV ECX,[ESI+字段]`×payload——MusicCheckBox+0x278→6 …
//! TextureQualityMenu+0x244→0xe）× 字段名表（E-0167② 36 字段）×
//! case 体（raw e116a：apply id 逐 case）× 注册名表（E-0009：
//! 0x1a=music/0x1b=musicvolume/0x1c=sfx/0x1d=sfxvolume/0x1e=ambient/
//! 5=gamma/8=texquality/9=miplevel/10=texcolordepth）——产品面=
//! [`crate::fdf::slot55::OPTIONS_TABLE`]（14 行）+本模块点击语义表。
//!
//! **未决②裁决（E-0120 vs E-0121④ 表述冲突）**：case 体直证 case6/8/0xb=
//! `FUN_6f023310(0x1a/0x1c/0x1e, FUN_6f0be360(0x20))`——**编辑即运行期应用**
//! （`FUN_6f023310`=应用态机分派器；其设备 id 内部分支=E-0120「设备列表刷新
//! 族」标签来源，`FUN_6f023e00` 单例确保=「偏好读」标签来源）；E-0121④
//! 写集 id 归属体级确证。零注册表写/零落盘（Cancel 可恢复前提）维持成立。
//!
//! **未决④裁决（case0x0e 派生式）**：`FUN_6f298fe0` 体级——源=
//! TextureQualityMenu(+0x244) 选择档位（=偏好 8 texquality 值），派生
//! {9=miplevel, 10=texcolordepth}：档 0→(1,0x10)/档 1→(0,0x10)/档 2→
//! (0,0x20)；档外 no-op（默认 texquality=1⇒miplevel=0/texcolordepth=16
//! 与 E-0009 默认值表自洽）。原「Pair(a,b) 显式载荷」承载退役。
//!
//! **未决沿留**（不猜）：
//! ③ 滑条范围/步长未登记（初值读数 0x1b=40/0x1d=100/5=30），原样承载不钳制；
//! 滑条**拖动**改值面未建模（点击=原值应用承载，拖动输入归输入域后续）。

/// 编辑控件类别（取值归一 + 语义注记用；kind 来源=E-0289⑤
/// `OPTIONS_INIT_SEQUENCE` 同 id 的 `PrefsInitKind`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditKind {
    /// 复选（`PrefsInitKind::Checkbox`）：控件值归一二值 0/1
    /// （E-0289⑤ `FUN_6f0be2d0/FUN_6f0bf2f0(0x20)` 选中/反选形）。
    Checkbox,
    /// 滑条（`PrefsInitKind::Slider`）：`FUN_6f7712e0` 取控件值，原样承载。
    Slider,
}

/// 单值控件对表（case → 偏好 id → 类别）。
///
/// 行序=case 升序；`0x0e` 不入本表（档位派生，见 [`OPTIONS_EDIT_DERIVE`]）。
pub const OPTIONS_EDIT_SINGLE: [(u32, u32, EditKind); 6] = [
    (0x06, 0x1a, EditKind::Checkbox),
    (0x07, 0x1b, EditKind::Slider),
    (0x08, 0x1c, EditKind::Checkbox),
    (0x09, 0x1d, EditKind::Slider),
    (0x0b, 0x1e, EditKind::Checkbox),
    (0x0c, 5, EditKind::Slider),
];

/// 档位派生 case（case0xe：源 id 8 texquality〔TextureQualityMenu 选择〕
/// → 派生 {9 miplevel, 10 texcolordepth}；FUN_6f298fe0 体级）。
pub const OPTIONS_EDIT_DERIVE: (u32, u32, u32, u32) = (0x0e, 8, 9, 10);

/// 纹理质量档位 → {miplevel, texcolordepth} 派生（FUN_6f298fe0：
/// sel==0→(1,0x10)/1→(0,0x10)/2→(0,0x20)；档外 None=handler no-op 形）。
pub fn texquality_derive(sel: i32) -> Option<(i32, i32)> {
    match sel {
        0 => Some((1, 0x10)),
        1 => Some((0, 0x10)),
        2 => Some((0, 0x20)),
        _ => None,
    }
}

/// 直发控件点击语义表（名 → case → 类别；OPTIONS_TABLE 同源对表的
/// 点击面视图——w37 判读收口：鼠标命中分发前置的控件侧行为查询）。
pub const OPTIONS_CLICK_CONTROLS: [(&str, u32, EditKind); 6] = [
    ("MusicCheckBox", 0x06, EditKind::Checkbox),
    ("MusicVolumeSlider", 0x07, EditKind::Slider),
    ("SoundCheckBox", 0x08, EditKind::Checkbox),
    ("SoundVolumeSlider", 0x09, EditKind::Slider),
    ("AmbientCheckBox", 0x0b, EditKind::Checkbox),
    ("GammaSlider", 0x0c, EditKind::Slider),
];

/// 控件值载荷（通道输入单值形；错域=拒绝，不静默补零）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionsControlValue {
    /// 单值（复选态/滑值/菜单档位选择）。
    One(i32),
}

/// 一次编辑落点（case 号 + 目标偏好 id + 归一后值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlEdit {
    pub case: u32,
    pub id: u32,
    pub value: i32,
}

impl ControlEdit {
    /// 控件态回写形态（与 [`super::ActionEvent::ControlEdited`] 同域）。
    pub fn to_ok_value(self) -> (u32, i32) {
        (self.id, self.value)
    }
}

/// 复选归一（`FUN_6f0be2d0/FUN_6f0bf2f0` 选中/反选二态：非零=选中）。
pub fn checkbox_normalize(v: i32) -> i32 {
    i32::from(v != 0)
}

/// case + 载荷 → 编辑落点集（`None`=通道外 case 或载荷域不匹配）。
///
/// 返回 `Some(空)` 不出现：命中即至少一条。case0xe 载荷=档位选择值，
/// 派生 {9,10} 双落点（FUN_6f298fe0 体级；档外 None）。
pub fn edits_for(case: u32, value: OptionsControlValue) -> Option<Vec<ControlEdit>> {
    if let Some(&(c, id, kind)) = OPTIONS_EDIT_SINGLE.iter().find(|r| r.0 == case) {
        let OptionsControlValue::One(raw) = value;
        let v = match kind {
            EditKind::Checkbox => checkbox_normalize(raw),
            EditKind::Slider => raw,
        };
        return Some(vec![ControlEdit {
            case: c,
            id,
            value: v,
        }]);
    }
    let (c, src, _id_a, _id_b) = OPTIONS_EDIT_DERIVE;
    if case == c {
        let OptionsControlValue::One(sel) = value;
        // 域校验（档外=handler no-op 形 → 通道拒收）；落点=源 id（菜单选择
        // 即偏好 8 控件态——ControlEdited 记选择值，{9,10} 派生归 dispatch 臂）。
        texquality_derive(sel)?;
        return Some(vec![ControlEdit {
            case: c,
            id: src,
            value: sel,
        }]);
    }
    None
}

/// 通道 case 是否在编辑域（`MOUSE-*`/输入流拒收时的结构化判据）。
pub fn is_edit_case(case: u32) -> bool {
    OPTIONS_EDIT_SINGLE.iter().any(|r| r.0 == case) || case == OPTIONS_EDIT_DERIVE.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkbox_normalizes_to_binary() {
        // 复选二态（E-0296⑤ 选中/反选）；非零=1。
        assert_eq!(
            edits_for(0x06, OptionsControlValue::One(1)).unwrap()[0].value,
            1
        );
        assert_eq!(
            edits_for(0x06, OptionsControlValue::One(7)).unwrap()[0].value,
            1
        );
        assert_eq!(
            edits_for(0x06, OptionsControlValue::One(0)).unwrap()[0].value,
            0
        );
    }

    #[test]
    fn slider_keeps_raw_value() {
        let e = edits_for(0x07, OptionsControlValue::One(40)).unwrap();
        assert_eq!((e[0].id, e[0].value), (0x1b, 40));
        let e = edits_for(0x0c, OptionsControlValue::One(0)).unwrap();
        assert_eq!((e[0].id, e[0].value), (5, 0));
    }

    #[test]
    fn texquality_derives_miplevel_and_colordepth() {
        // FUN_6f298fe0 体级：档 0→(1,0x10)/1→(0,0x10)/2→(0,0x20)；档外拒。
        assert_eq!(texquality_derive(0), Some((1, 0x10)));
        assert_eq!(texquality_derive(1), Some((0, 0x10)));
        assert_eq!(texquality_derive(2), Some((0, 0x20)));
        assert_eq!(texquality_derive(3), None);
        assert_eq!(texquality_derive(-1), None);
        // 通道落点=源 id（菜单选择=偏好 8 控件态；{9,10} 派生归 dispatch 臂）。
        let e = edits_for(0x0e, OptionsControlValue::One(2)).unwrap();
        assert_eq!(e.len(), 1);
        assert_eq!((e[0].id, e[0].value), (8, 2));
        // 档外（handler no-op 形）=None，不静默补零。
        assert!(edits_for(0x0e, OptionsControlValue::One(3)).is_none());
        // 默认档自洽：texquality=1 ⇒ miplevel=0/texcolordepth=16（E-0009 默认值表）。
        assert_eq!(texquality_derive(1), Some((0, 0x10)));
    }

    #[test]
    fn single_case_rejects_out_of_domain() {
        // 通道外 case（tab/OK/Cancel/相位/Provider·Resolution 直发行）=None，
        // 不冒充编辑（0x0a/0x0d 体=刷新/一次性门，非偏好编辑）。
        for case in [0u32, 1, 2, 3, 4, 0x0a, 0x0d, 0x0f, 0x11, 0x12, 0x16, 0x18] {
            assert!(
                edits_for(case, OptionsControlValue::One(1)).is_none(),
                "{case:#x}"
            );
        }
    }

    #[test]
    fn edit_cases_match_write_set() {
        // 对表覆盖=E-0121④ 写集 8 项（0x1a,0x1b,0x1c,0x1d,0x1e,5,9,10）。
        let mut ids: Vec<u32> = OPTIONS_EDIT_SINGLE.iter().map(|r| r.1).collect();
        ids.extend([OPTIONS_EDIT_DERIVE.2, OPTIONS_EDIT_DERIVE.3]);
        ids.sort_unstable();
        let mut want = crate::glue::cases::OPTIONS_PREF_WRITE_SET.to_vec();
        want.sort_unstable();
        assert_eq!(ids, want);
        assert!(is_edit_case(0x0e));
        assert!(!is_edit_case(0x03));
    }

    #[test]
    fn click_controls_match_options_table() {
        // 点击语义表与槽55 OPTIONS_TABLE 同源对合（w37 判读收口：六直发
        // 编辑控件的名↔case 必须在 13 屏绑定表中，且复选/滑条类别一致）。
        let table = crate::fdf::slot55::bind_table_for(3).expect("OPTIONS_TABLE 在册");
        for (name, case, kind) in OPTIONS_CLICK_CONTROLS {
            let row = table
                .rows
                .iter()
                .find_map(|r| match r {
                    crate::fdf::slot55::BindRow::Fixed {
                        name: n,
                        event: Some(e),
                        ..
                    } if *n == name => Some(*e),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{name} 不在 OPTIONS_TABLE"));
            assert_eq!(row, case, "{name} case 对合");
            let expect = match kind {
                EditKind::Checkbox => "CHECKBOX",
                EditKind::Slider => "SLIDER",
            };
            assert!(
                table.rows.iter().any(|r| matches!(
                    r,
                    crate::fdf::slot55::BindRow::Fixed { name: n, kind: k, .. } if *n == name && *k == expect
                )),
                "{name} kind={expect} 对合"
            );
        }
    }
}
