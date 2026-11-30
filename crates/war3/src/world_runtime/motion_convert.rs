//! 世界域↔provider 域换算位级（E-0250 增补五事实 AA；落码契约 C12 消费，
//! 2026-11-30 B4 写码窗，纯消费零新取证）。
//!
//! asm 权威＝`evidence/summaries/e0250g-agile-asm.txt`（七节位形全库扫描＋
//! 代表体 `FUN_6f773630`／`FUN_6f773860`；验收向量＝十二节 12.4）：
//!
//! - **provider 单位＝世界单位÷32、原点＝地图矩形左下角**（`[Agile+0x6c/0x70]`，
//!   [`super::motion_mapdomain`]）。GetUnitX/Y 核心 `FUN_6f03d790` 即 provider→世界。
//! - **世界→provider**（六指令紧邻形，全库 150 站／63 函数）：软减下界
//!   `FUN_6f0528b0` 后 `lea rC,[rX−0x3000000]; xor/and rC,rX; add rX,0xfd800000;
//!   sar rC,0x1f; not rC; and rC,rX`——软减位型经 `lea` 借位翻号者冲零，其余
//!   指数域减 5。该六指令与 E-0284 G1 已转录的
//!   [`super::motion_exec::clamp_bits`] 同式，本模块直接复用、不另写第二份。
//! - **provider→世界**（五指令，全库 48 站／25 函数）：`and rC,0x7f800000;
//!   neg rC; sbb rC,rC; and rC,0x2800000; add rC,rY`——指数域非零则位型加
//!   0x02800000（×32），零／次正规原样；随后软加下界 `FUN_6f0529d0`。
//! - 进 provider 前多先过地图域钳制 `FUN_6f02f150`（`FUN_6f773630`／
//!   `FUN_6f773bf0` 同序）——钳制在 [`super::motion_mapdomain`]。
//!
//! 承载边界：运动链仍以世界单位显式供给直入（E-0284 G1 既定口径——时间量
//! `dist/speed` 对整体缩放不变）；本模块只落换算原语与位级向量，不改链的单位
//! 承载。位形扫描只认紧邻形（编译器插入其它指令的变体不在表内）。

use super::motion_exec::clamp_bits;
use super::softfloat::{soft_add, soft_sub};

// ===== VA 锚（事实AA 代表体） =====

/// 关系子对象：世界点→provider 点（减下界、÷2⁵；两轴各一组六指令）。
pub const FN_WORLD_TO_PROVIDER: u32 = 0x6f77_3630;
/// 关系子对象：provider 点→世界点（×32 加下界；两轴各一组五指令）。
pub const FN_PROVIDER_TO_WORLD: u32 = 0x6f77_3860;
/// 投射包装器施加体（六组六指令：目标点／速度等五参全经同一缩放）。
pub const FN_MOTION_DISPATCH: u32 = 0x6f77_3bf0;
/// GetUnitX/Y 核心（provider 现位 ×32 加下界）。
pub const FN_GET_UNIT_XY_CORE: u32 = 0x6f03_d790;

/// 指数域加/减 5 的位型跨度（5<<23）。
pub const EXP5_BITS: u32 = 0x0280_0000;
/// 世界→provider 六指令的借位探针常量（6<<23）。
pub const W2P_PROBE_BITS: u32 = 0x0300_0000;

// ===== provider→世界五指令（位型域） =====

/// provider→世界五指令（位型域）：`and rC,0x7f800000; neg rC; sbb rC,rC;
/// and rC,0x2800000; add rC,rY`。`neg` 对非零值置 CF、`sbb rC,rC` 得 −CF ⇒
/// 指数域非零加 0x02800000，否则原样（零／次正规不放大）。
pub fn grow_exp5(bits: u32) -> u32 {
    let exp_nonzero = bits & 0x7f80_0000 != 0;
    bits.wrapping_add(if exp_nonzero { EXP5_BITS } else { 0 })
}

// ===== 两向换算（轴／点） =====

/// 世界→provider 单轴：软减下界，再过六指令位形（`clamp_bits`）。
pub fn world_to_provider_axis(world: f32, lo: f32) -> f32 {
    clamp_bits(soft_sub(world, lo))
}

/// provider→世界单轴：五指令（×32），再软加下界。
pub fn provider_to_world_axis(provider: f32, lo: f32) -> f32 {
    soft_add(f32::from_bits(grow_exp5(provider.to_bits())), lo)
}

/// 世界点→provider 点。
pub fn world_to_provider(world: [f32; 2], lo: [f32; 2]) -> [f32; 2] {
    [
        world_to_provider_axis(world[0], lo[0]),
        world_to_provider_axis(world[1], lo[1]),
    ]
}

/// provider 点→世界点。
pub fn provider_to_world(provider: [f32; 2], lo: [f32; 2]) -> [f32; 2] {
    [
        provider_to_world_axis(provider[0], lo[0]),
        provider_to_world_axis(provider[1], lo[1]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grow_exp5_branches() {
        // 指数域 0（零／次正规／±0）：原样。
        assert_eq!(grow_exp5(0), 0);
        assert_eq!(grow_exp5(0x8000_0000), 0x8000_0000);
        assert_eq!(grow_exp5(0x0000_0001), 0x0000_0001);
        // 指数域非零：+5<<23（位型直加，符号位不动；指数域 0xfe→0xff 也不特判）。
        assert_eq!(grow_exp5(0x0080_0000), 0x0300_0000);
        assert_eq!(grow_exp5(0x3f80_0000), 0x4200_0000, "1.0×32");
        assert_eq!(grow_exp5(0xbf00_0000), 0xc180_0000, "−0.5×32");
        assert_eq!(grow_exp5(0x7f00_0000), 0x8180_0000, "asm 同形：加法不特判");
    }

    #[test]
    fn w2p_reuses_clamp_bits_form() {
        let lo = -12544.0f32;
        // 与六指令位形逐位同式：软减结果过 clamp_bits。
        let sub = soft_sub(-8256.0, lo).to_bits();
        let c = sub.wrapping_sub(W2P_PROBE_BITS) ^ sub;
        let a = sub.wrapping_add(EXP5_BITS.wrapping_neg());
        let expect = ((!((c as i32) >> 31)) as u32) & a;
        assert_eq!(world_to_provider_axis(-8256.0, lo).to_bits(), expect);
        // 产物 12.4 钉值：(−8256, −12544 下界) → provider 134.0。
        assert_eq!(world_to_provider_axis(-8256.0, lo).to_bits(), 0x4306_0000);
        assert_eq!(provider_to_world_axis(134.0, lo), -8256.0);
    }
}
