//! float→byte 钳位与字段写面（段三：float_to_i64_crt/float_to_byte_crt/color_argb_dword+FieldError/FieldStore）。
use super::super::value::{pack_argb, ColorValue};
use super::masks::{mask_face, MaskSetter, SetterKind};
use super::rcstring::{str_setter_apply, HandleCell, RcPool, StrSetterMode};
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// 三、float→byte 钳位（E-0100 事实②：FUN_6f7712e0 CRT 转换体语义）。
// ---------------------------------------------------------------------------

/// CRT 风格 float→int64 转换（`FUN_6f7712e0`=**`__ftol2`**——E-0100 事实②
/// 读法经 E-0234 g..j 定谳确认：编译器内建 double→i64 位级原语〔0x433 指数
/// 带宽、**向零取整**〕；e1200 哈希建/d7e30 行数查/6f0d6990 链式三语境均普通
/// 转换点=「一体多用」幽灵问题销账〔E-0224 未决 e〕）。
///
/// `None` = NaN/溢出路径（原文调 `FUN_6f77147d` 后返回 0x8000…0000——但
/// 该体是否正常返回未证，返回值**不建模**，以 `None` 表「走回退路径」）。
/// 有限域内先 `trunc`（cvttss2sd 语义）再判 ±2^63 可表示域。
pub fn float_to_i64_crt(v: f32) -> Option<i64> {
    if v.is_nan() || v.is_infinite() {
        return None;
    }
    let t = v.trunc();
    // ±2^63 可表示域（f32 恰能表示 2^63；上界 2^63 本身超 i64 正域）。
    if t >= 9_223_372_036_854_775_808.0f32 || t < -9_223_372_036_854_775_808.0f32 {
        return None;
    }
    Some(t as i64)
}

/// float→byte 钳位（ARGB 包式字节 = **C 强转截断语义**，E-0100 事实②）：
/// int64 低 8 位（负值回绕、超 255 回绕——非 saturate）。
pub fn float_to_byte_crt(v: f32) -> Option<u8> {
    float_to_i64_crt(v).map(|i| (i & 0xFF) as u8)
}

// ---------------------------------------------------------------------------
// 四、颜色值消费面（E-0085 事实②文法层↔写侧接缝）。
// ---------------------------------------------------------------------------

/// 颜色四元组 → 单槽 ARGB dword（`(((r<<8|g)<<8|b)<<8|a)`，A 缺省 1.0 在文法层
/// [`super::value::parse_color`] 补齐）。分量经 [`float_to_byte_crt`] 钳位
/// （f64→f32 收窄＝原版 float 寄存器宽度）；任一分量走 NaN/溢出回退路径则
/// 整体 `None`。
pub fn color_argb_dword(c: &ColorValue) -> Option<u32> {
    let r = float_to_byte_crt(c.r as f32)?;
    let g = float_to_byte_crt(c.g as f32)?;
    let b = float_to_byte_crt(c.b as f32)?;
    let a = float_to_byte_crt(c.a as f32)?;
    Some(pack_argb(r, g, b, a))
}

// ---------------------------------------------------------------------------
// 五、值→字段应用面（契约常量×三态×钳位的汇合）。
// ---------------------------------------------------------------------------

/// 应用面错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldError {
    /// 值数与 setter 元数不符。
    Arity {
        setter_va: u32,
        expected: usize,
        got: usize,
    },
    /// 旗标-only 体（STRSET_FLAG 无值偏移行）收到值。
    NoValueSlots { setter_va: u32 },
    /// 值分量走 NaN/溢出回退路径（不落字段）。
    FloatFallback { setter_va: u32, index: usize },
}

/// 帧对象字段写面模型：旗标字/值槽 dword + RCString 句柄槽的偏移寻址存储。
///
/// 纯数据视图（不建模对象构造/vtable——运行时行为未证，doc 注记）；
/// 偏移语义全部来自 [`MASK_FACES`]/[`MASK_SETTERS`] 契约常量。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FieldStore {
    dwords: BTreeMap<u32, u32>,
    handles: BTreeMap<u32, HandleCell>,
    pool: RcPool,
}

impl FieldStore {
    /// 新建空存储。
    pub fn new() -> Self {
        Self::default()
    }

    /// 读 dword 槽（缺省 0）。
    pub fn dword(&self, off: u32) -> u32 {
        self.dwords.get(&off).copied().unwrap_or(0)
    }

    /// 读句柄槽（缺省空句柄）。
    pub fn handle(&self, off: u32) -> HandleCell {
        self.handles
            .get(&off)
            .copied()
            .unwrap_or(HandleCell { cur: 0 })
    }

    /// 引用计数池只读访问。
    pub fn pool(&self) -> &RcPool {
        &self.pool
    }

    fn set_bit(&mut self, flag_off: u32, bit: u32) {
        *self.dwords.entry(flag_off).or_insert(0) |= bit;
    }

    /// MASK_SET{1,2,4} 应用：旗标字置位 + 值槽依序直存（值=dword 实参，
    /// 编码未证不解释）。
    pub fn apply_mask_values(
        &mut self,
        setter: &MaskSetter,
        values: &[u32],
    ) -> Result<(), FieldError> {
        match setter.kind {
            SetterKind::MaskSet1 | SetterKind::MaskSet2 | SetterKind::MaskSet4 => {}
            SetterKind::StrSetFlag | SetterKind::Intern => {
                return Err(FieldError::NoValueSlots {
                    setter_va: setter.va,
                });
            }
        }
        if values.len() != setter.value_offs.len() {
            return Err(FieldError::Arity {
                setter_va: setter.va,
                expected: setter.value_offs.len(),
                got: values.len(),
            });
        }
        let flag_off = mask_face(setter.face)
            .expect("setter.face 必在 MASK_FACES")
            .flag_off;
        self.set_bit(flag_off, setter.bit);
        for (off, v) in setter.value_offs.iter().zip(values) {
            self.dwords.insert(*off, *v);
        }
        Ok(())
    }

    /// STRSET_FLAG 应用：三态 AssignFlag（句柄落在调用方自备槽——证据只记
    /// 旗标位，值偏移未全列；句柄三态本体见 [`str_setter_apply`]）+ 旗标置位。
    /// 返回是否落了新值。
    pub fn apply_strset_flag(
        &mut self,
        setter: &MaskSetter,
        handle_off: u32,
        text: Option<u32>,
    ) -> bool {
        let flag_off = mask_face(setter.face)
            .expect("setter.face 必在 MASK_FACES")
            .flag_off;
        let mut word = self.dwords.get(&flag_off).copied().unwrap_or(0);
        let cell = self
            .handles
            .entry(handle_off)
            .or_insert(HandleCell { cur: 0 });
        let assigned = str_setter_apply(
            &mut self.pool,
            cell,
            StrSetterMode::AssignFlag,
            text,
            Some((&mut word, setter.bit)),
        );
        self.dwords.insert(flag_off, word);
        assigned
    }

    /// INTERN 应用：串 intern 落句柄槽（0x6f0820e0 无位；0x6f085430 条件位
    /// ——`param!=0` 才置位）。
    pub fn apply_intern(&mut self, setter: &MaskSetter, param: u32, interned: u32) {
        let flag_off = mask_face(setter.face)
            .expect("setter.face 必在 MASK_FACES")
            .flag_off;
        if setter.kind != SetterKind::Intern {
            return; // 非 INTERN 体不适用
        }
        let cell = self
            .handles
            .entry(setter.value_offs[0])
            .or_insert(HandleCell { cur: 0 });
        self.pool.rc_assign(cell, interned);
        if setter.bit != 0 && (!setter.bit_conditional || param != 0) {
            self.set_bit(flag_off, setter.bit);
        }
    }

    /// 颜色 ARGB dword 落单槽（块文法面——b770 +0x4c 形：值经
    /// [`color_argb_dword`] 钳位包式后整体落 dword）。
    pub fn apply_color_dword(&mut self, off: u32, argb: u32) {
        self.dwords.insert(off, argb);
    }

    /// 浮点值→单值槽直存（经 [`float_to_i64_crt`] 语义转换；NaN/溢出回退路径
    /// → [`FieldError::FloatFallback`]，不落字段）。
    pub fn apply_float_to_dword(
        &mut self,
        setter: &MaskSetter,
        value: f32,
    ) -> Result<(), FieldError> {
        let Some(i) = float_to_i64_crt(value) else {
            return Err(FieldError::FloatFallback {
                setter_va: setter.va,
                index: 0,
            });
        };
        self.apply_mask_values(setter, &[i as u32])
    }
}
