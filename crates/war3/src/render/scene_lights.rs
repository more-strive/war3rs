//! 区域灯计算站（CGxuLight 优先队列）——E-0235 增补 bb..bk 消费刀（w40 R2）。
//!
//! 证据源（`docs/evidence/e0235.md` 增补·bb..bi + bk asm 直读；
//! 摘要 `evidence/summaries/e0235-partlight-r1.txt`）：
//!
//! - **全局容器**：`DAT_6fbba15c` = `NTempest::CPriorityQ<CGxuLight*,
//!   CGxuLight>`（动态初始化器 FUN_6f002fb0：FUN_6f0cb500(0x20,0x20)+
//!   vftable 直标+atexit）；`DAT_6fbba150/154/158` = 计数/灯对象指针
//!   数组/容量；`DAT_6fbba178`=激活槽数、`0x6fbba1b4`=上次 tile 键、
//!   `0x6fbba1b8`=帧戳。**挂入站（Insert/创建）未取证**=本模块灯集为
//!   显式输入承载，不禁锢。
//! - **FUN_6f0cc650**（callers=0x6f13a510 批带+0x6f73a830 世界渲染带）：
//!   tile 键 `(iy<<0x10)|(ix&0xffff)`（floor((world+origin)·1/1024)；
//!   帧戳门 `[tile+0x28] != 0x6fbba1b8`）→ 逐灯强度 → 施加。
//! - **强度域（bk asm 直证，ESI=灯对象）**：位置 `[+0x8/+0xc/+0x10]`、
//!   强度 `[+0x20]`、基 `[+0x1c]`、写回 `[+0x28]`（截断 int）；衰减式
//!   `I = intensity/(d²·a + d·b + 1)`，d=|obs−pos|（Δ=参数−灯位，非
//!   tile 量化值）；a/b=**thunk FUN_6f0e3430 双出参**（设备通道全局
//!   系数对，取值站未细分=显式输入）；方向光特判 `pos==[0,0,1]` 跳过；
//!   `[1]==0` 支=恒强度 `I=intensity`。
//! - **施加序（键变化门）**：selected 前 n 灯逐槽 `FUN_6f0e3410(idx,
//!   light*)`（fastcall；thunk→设备槽33 整灯 setter，九 dword=灯对象
//!   `[0..8]` 本体直传）；`n..8` 补 `FUN_6f0e33f0(idx, 0)`（单域 setter
//!   收空=禁用槽）。逐灯后处理 FUN_6f0cc0e0 参数未证=不建模（注记）。
//!
//! **边界声明**：模型 LITE 求值带（`model_lights`）与 CGxuLight 队列
//! **无直接对接**（静态引用穷尽负结论，bb 批）；两路独立终于设备八灯环。

/// 设备灯槽环计数（cc650 施加环上界 `CMP ESI, 0x8`）。
pub const LIGHT_SLOT_COUNT_E0235: usize = 8;

/// tile 量化倒数（cc650：`(world+origin)·0.0009765625` floor；1024 倒数）。
pub const TILE_SCALE_E0235: f32 = 1.0 / 1024.0;

/// CGxuLight 灯对象（cc650/bg 批伪码 + bk 批 asm 域表）。
///
/// dword 域序=设备槽33 九 dword 源（`[0..8]` 整体直传）；`[5]/[6]`
/// 消费未证（保留位型）；`[10]`=tile 帧计算写回（不进九 dword）。
#[derive(Debug, Clone, PartialEq)]
pub struct CgxuLight {
    /// `[0]!=0` 启用门。
    pub enabled: bool,
    /// `[1]!=0` 衰减门（false=恒强度支）。
    pub atten_gate: bool,
    /// `[2]/[3]/[4]`（asm `[ESI+0x8/+0xc/+0x10]`）世界位置。
    pub pos: [f32; 3],
    /// `[5]` 未证域（九 dword 组成，位型保留）。
    pub unk_5: u32,
    /// `[6]` 未证域。
    pub unk_6: u32,
    /// `[7]`（asm `[ESI+0x1c]`）基值。
    pub base: f32,
    /// `[8]`（asm `[ESI+0x20]`）强度。
    pub intensity: f32,
    /// `[10]`（asm `[ESI+0x28]`）帧计算写回（截断 int）。
    pub computed: i32,
}

/// 方向光特判（cc650：`[2]==0.0 && [3]==0.0 && [4]==1.0`→跳过）。
pub fn is_directional(light: &CgxuLight) -> bool {
    light.pos == [0.0, 0.0, 1.0]
}

/// 衰减系数对（thunk FUN_6f0e3430 双出参；设备通道全局值=显式输入）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttenCoeffs {
    /// d² 系数（asm `[ESP+0x34]`）。
    pub a: f32,
    /// d 系数（asm `[ESP+0x38]`）。
    pub b: f32,
}

/// tile 键（cc650：`floor((world+origin)·1/1024)` → `(iy<<0x10)|(ix&0xffff)`）。
pub fn tile_key(world: [f32; 2], origin: f32) -> u32 {
    let ix = ((world[0] + origin) * TILE_SCALE_E0235).floor() as i32;
    let iy = ((world[1] + origin) * TILE_SCALE_E0235).floor() as i32;
    ((iy as u32) << 0x10) | ((ix as u32) & 0xffff)
}

/// 逐灯强度计算+写回（帧戳门内环转录）。
///
/// - `!enabled` 或方向光特判 → 不写（`computed` 原样保留）。
/// - `!atten_gate` → `computed = trunc(intensity + base)`。
/// - 否则 `d=|obs−pos|`、`I = intensity/(d²·a + d·b + 1)`、
///   `computed = trunc(I + base)`（CVTTSS2SI 截断语义）。
pub fn evaluate_tile_intensity(light: &mut CgxuLight, obs: [f32; 3], coeffs: AttenCoeffs) {
    if !light.enabled || is_directional(light) {
        return;
    }
    let i = if !light.atten_gate {
        light.intensity
    } else {
        let dx = obs[0] - light.pos[0];
        let dy = obs[1] - light.pos[1];
        let dz = obs[2] - light.pos[2];
        let d2 = dx * dx + dy * dy + dz * dz;
        let d = d2.sqrt();
        light.intensity / (d2 * coeffs.a + d * coeffs.b + 1.0)
    };
    light.computed = (i + light.base) as i32;
}

/// 施加槽动作（键变化门两 thunk 的结构化投影）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotApply {
    /// `FUN_6f0e3410(idx, light_ptr)`——整灯施加（→设备槽33，九 dword
    /// =`[0..8]` 本体直传）。
    SetLight { slot: usize, light: usize },
    /// `FUN_6f0e33f0(idx, 0)`——单域 setter 收空=禁用槽（→槽34 域）。
    Disable { slot: usize },
}

/// 施加序（cc650 键变化门）：前 `selected` 灯逐槽整灯施加；补满至
/// 8 槽禁用。`selected` 来自 tile 邻域选择器 FUN_6f0cbfa0 产物
/// （`puVar3[7]`，钳 `DAT_6fbba178−1`）=调用方显式输入。
pub fn slot_apply_order(selected: usize) -> Vec<SlotApply> {
    let n = selected.min(LIGHT_SLOT_COUNT_E0235);
    let mut out = Vec::with_capacity(LIGHT_SLOT_COUNT_E0235);
    for i in 0..n {
        out.push(SlotApply::SetLight { slot: i, light: i });
    }
    for i in n..LIGHT_SLOT_COUNT_E0235 {
        out.push(SlotApply::Disable { slot: i });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directional_special_case_skips() {
        let mut l = CgxuLight {
            enabled: true,
            atten_gate: true,
            pos: [0.0, 0.0, 1.0],
            unk_5: 0,
            unk_6: 0,
            base: 5.0,
            intensity: 100.0,
            computed: 0,
        };
        evaluate_tile_intensity(&mut l, [500.0, 500.0, 0.0], AttenCoeffs { a: 0.5, b: 0.25 });
        assert_eq!(l.computed, 0, "方向光特判不写 computed");
    }

    #[test]
    fn disabled_gate_skips() {
        let mut l = CgxuLight {
            enabled: false,
            atten_gate: true,
            pos: [3.0, 4.0, 0.0],
            unk_5: 0,
            unk_6: 0,
            base: 0.0,
            intensity: 100.0,
            computed: 7,
        };
        evaluate_tile_intensity(&mut l, [0.0; 3], AttenCoeffs { a: 1.0, b: 1.0 });
        assert_eq!(l.computed, 7);
    }

    #[test]
    fn constant_intensity_branch() {
        let mut l = CgxuLight {
            enabled: true,
            atten_gate: false,
            pos: [30.0, 40.0, 0.0],
            unk_5: 0,
            unk_6: 0,
            base: 2.0,
            intensity: 97.5,
            computed: 0,
        };
        evaluate_tile_intensity(&mut l, [0.0; 3], AttenCoeffs { a: 9.0, b: 9.0 });
        assert_eq!(
            l.computed, 99,
            "恒强度支=(int)(intensity+base)，衰减系数不参与"
        );
    }

    #[test]
    fn attenuation_exact_value() {
        // d=5（3-4-5 三角）：I=100/(25·0.5+5·0.25+1)=100/14；+base 0.5。
        let mut l = CgxuLight {
            enabled: true,
            atten_gate: true,
            pos: [3.0, 4.0, 0.0],
            unk_5: 0,
            unk_6: 0,
            base: 0.5,
            intensity: 100.0,
            computed: 0,
        };
        evaluate_tile_intensity(&mut l, [0.0; 3], AttenCoeffs { a: 0.5, b: 0.25 });
        let expected = (100.0f32 / 14.0 + 0.5) as i32;
        assert_eq!(l.computed, expected, "精确衰减值+截断写回");
    }

    #[test]
    fn slot_apply_order_shapes() {
        assert_eq!(
            slot_apply_order(0),
            (0..8)
                .map(|i| SlotApply::Disable { slot: i })
                .collect::<Vec<_>>(),
            "0 灯=8 槽全禁用（goto 补槽段）"
        );
        let three = slot_apply_order(3);
        assert_eq!(three.len(), 8);
        assert_eq!(three[0], SlotApply::SetLight { slot: 0, light: 0 });
        assert_eq!(three[2], SlotApply::SetLight { slot: 2, light: 2 });
        assert_eq!(three[3], SlotApply::Disable { slot: 3 });
        assert_eq!(three[7], SlotApply::Disable { slot: 7 });
        assert!(slot_apply_order(8)
            .iter()
            .all(|a| matches!(a, SlotApply::SetLight { .. })));
        // 越界钳制：>8 按 8 处理（调用方输入异常防御；原版上界=puVar3[7]≤8）。
        assert_eq!(slot_apply_order(9).len(), 8);
    }

    #[test]
    fn tile_key_lands() {
        // (2049.0, 1024.0)，origin=0 → ix=2、iy=1 → 键 0x00010002。
        assert_eq!(tile_key([2049.0, 1024.0], 0.0), 0x0001_0002);
        // 负向：(-1.0, -1.0) → ix=-1(0xffff 截断)、iy=-1(<<16 保留符号位)。
        let k = tile_key([-1.0, -1.0], 0.0);
        assert_eq!(k, ((-1i32 as u32) << 0x10) | ((-1i32 as u32) & 0xffff));
    }
}
