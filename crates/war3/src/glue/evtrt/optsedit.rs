//! Options 控件编辑通道（`0x400c0064` 直发族；E-0102 事实③ + E-0120 事实④）。
//!
//! **通道语义**：Options 三子页里的复选框/滑条/三态控件不是槽55 注册按钮——
//! 它们由控件族自身（`FUN_6f0ac5f0` 列族原语，类别键 `0x400c0064`）向屏槽3
//! 投递「case 号 + 控件值」，case 号即槽3 事件号（E-0120 事实④：直发 6/8/0xb；
//! E-0121④：case7/9/0xc 滑值应用、case0xe 三态 {9,10}）。
//!
//! **本模块只做对表**：case 号 → 偏好 id 集 + 值归一（Checkbox 二值）。真正
//! 状态序在 [`super::EventRuntime::options_control_edit`]。
//!
//! **未决沿留**（不猜）：
//! ① 控件名 → 偏好 id 对表缺（`fdf::slot55::BIND_TABLES` 12 屏不含 Options，
//!    E-0166 表集；E-0120 未决③ 设备枚举体未逐字段）——因此本通道以「case+值」
//!    为输入面，不做坐标命中映射；
//! ② case6/8/0xb 在 E-0120 摘要记「设备列表刷新族（偏好读）」、在 E-0121④ 记
//!    「写集 {0x1a,0x1c,0x1e}」——两表述不一，本面按「编辑只改控件缓存、OK 统一
//!    刷盘」承载（Cancel=重读存储放弃修改的语义约束，见 `options_cancel`）；
//! ③ 滑条范围/步长未登记（初值读数 0x1b=40/0x1d=100/5=30），原样承载不钳制；
//! ④ case0x0e 两值来源（模式 id/色深派生，E-0120 case13 `FUN_6f298630` 未逐句）
//!    ——载荷显式给定，不推断派生式。

/// 编辑控件类别（取值归一 + 语义注记用；kind 来源=E-0289⑤
/// `OPTIONS_INIT_SEQUENCE` 同 id 的 `PrefsInitKind`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditKind {
    /// 复选（`PrefsInitKind::Checkbox`）：控件值归一二值 0/1
    /// （E-0289⑤ `FUN_6f0be2d0/FUN_6f0bf2f0(0x20)` 选中/反选形）。
    Checkbox,
    /// 滑条（`PrefsInitKind::Slider`）：`FUN_6f7712e0` 取控件值，原样承载。
    Slider,
    /// 三态/派生对（case0xe：偏好 9/10 同源双值）。
    TernaryPair,
}

/// 单值控件对表（case → 偏好 id → 类别）。
///
/// 行序=case 升序；`0x0e` 不入本表（双值，见 [`OPTIONS_EDIT_PAIR`]）。
pub const OPTIONS_EDIT_SINGLE: [(u32, u32, EditKind); 6] = [
    (0x06, 0x1a, EditKind::Checkbox),
    (0x07, 0x1b, EditKind::Slider),
    (0x08, 0x1c, EditKind::Checkbox),
    (0x09, 0x1d, EditKind::Slider),
    (0x0b, 0x1e, EditKind::Checkbox),
    (0x0c, 5, EditKind::Slider),
];

/// 三态 case 与偏好 id 对（case0xe → {9,10}；E-0121④「三态{9,10}」）。
pub const OPTIONS_EDIT_PAIR: (u32, u32, u32) = (0x0e, 9, 10);

/// 控件值载荷（单值/派生对两形；错形=拒绝，不静默补零）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionsControlValue {
    /// 单值（复选/滑条/单选）。
    One(i32),
    /// 派生对（case0xe：偏好 9 与 10 同时给定）。
    Pair(i32, i32),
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

/// case + 载荷 → 编辑落点集（`None`=通道外 case 或载荷形不匹配）。
///
/// 返回 `Some(空)` 不出现：命中即至少一条。
pub fn edits_for(case: u32, value: OptionsControlValue) -> Option<Vec<ControlEdit>> {
    if let Some(&(c, id, kind)) = OPTIONS_EDIT_SINGLE.iter().find(|r| r.0 == case) {
        let Some(raw) = (match value {
            OptionsControlValue::One(v) => Some(v),
            OptionsControlValue::Pair(..) => None,
        }) else {
            return None;
        };
        let v = match kind {
            EditKind::Checkbox => checkbox_normalize(raw),
            EditKind::Slider | EditKind::TernaryPair => raw,
        };
        return Some(vec![ControlEdit { case: c, id, value: v }]);
    }
    let (c, id_a, id_b) = OPTIONS_EDIT_PAIR;
    if case == c {
        let OptionsControlValue::Pair(a, b) = value else {
            return None;
        };
        return Some(vec![
            ControlEdit {
                case: c,
                id: id_a,
                value: a,
            },
            ControlEdit {
                case: c,
                id: id_b,
                value: b,
            },
        ]);
    }
    None
}

/// 通道 case 是否在编辑域（`MOUSE-*`/输入流拒收时的结构化判据）。
pub fn is_edit_case(case: u32) -> bool {
    OPTIONS_EDIT_SINGLE.iter().any(|r| r.0 == case) || case == OPTIONS_EDIT_PAIR.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkbox_normalizes_to_binary() {
        // 复选二态（E-0296⑤ 选中/反选）；非零=1。
        assert_eq!(edits_for(0x06, OptionsControlValue::One(1)).unwrap()[0].value, 1);
        assert_eq!(edits_for(0x06, OptionsControlValue::One(7)).unwrap()[0].value, 1);
        assert_eq!(edits_for(0x06, OptionsControlValue::One(0)).unwrap()[0].value, 0);
    }

    #[test]
    fn slider_keeps_raw_value() {
        let e = edits_for(0x07, OptionsControlValue::One(40)).unwrap();
        assert_eq!((e[0].id, e[0].value), (0x1b, 40));
        let e = edits_for(0x0c, OptionsControlValue::One(0)).unwrap();
        assert_eq!((e[0].id, e[0].value), (5, 0));
    }

    #[test]
    fn ternary_pair_requires_pair_payload() {
        assert!(edits_for(0x0e, OptionsControlValue::One(1)).is_none());
        let e = edits_for(0x0e, OptionsControlValue::Pair(3, 2)).unwrap();
        assert_eq!(e.len(), 2);
        assert_eq!((e[0].id, e[0].value), (9, 3));
        assert_eq!((e[1].id, e[1].value), (10, 2));
    }

    #[test]
    fn single_case_rejects_pair_payload() {
        assert!(edits_for(0x06, OptionsControlValue::Pair(1, 0)).is_none());
        // 通道外 case（tab/OK/Cancel/相位）=None，不冒充编辑。
        for case in [0u32, 1, 2, 3, 4, 0x0a, 0x0d, 0x0f, 0x11, 0x12, 0x16, 0x18] {
            assert!(edits_for(case, OptionsControlValue::One(1)).is_none(), "{case:#x}");
        }
    }

    #[test]
    fn edit_cases_match_write_set() {
        // 对表覆盖=E-0121④ 写集 8 项（0x1a,0x1b,0x1c,0x1d,0x1e,5,9,10）。
        let mut ids: Vec<u32> = OPTIONS_EDIT_SINGLE.iter().map(|r| r.1).collect();
        ids.extend([OPTIONS_EDIT_PAIR.1, OPTIONS_EDIT_PAIR.2]);
        ids.sort_unstable();
        let mut want = crate::glue::cases::OPTIONS_PREF_WRITE_SET.to_vec();
        want.sort_unstable();
        assert_eq!(ids, want);
        assert!(is_edit_case(0x0e));
        assert!(!is_edit_case(0x03));
    }
}
