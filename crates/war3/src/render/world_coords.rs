//! 世界坐标关系面（E-0268 面④ 消费；纯消费零新取证，2026-11-18）——
//! E-0212 刀15「行/列映射=消费端 UNPROVEN」**闭合落码**。
//!
//! 可执行转录（e0268.md 面④/摘要）：格映射 [`corner_index`]（FUN_6f722900：
//! col=(x−x0)×0.0078125/row=(y−y0)×0.0078125——**0.0078125=1/128**；
//! 角点记录阵列=**行主序 行(y)×(W+1)+列(x)**；越界返 0xffffffff）
//! ×刷新带 [`refresh_vertex`]（FUN_6f714650/520：cell idx→(row,col)→
//! 四角基面高度〔无悬崖/层加成〕+角 0 世界位〔**原点公式双轴
//! −98304+(h14|0x22c000)<<9−6144**〕+近角门 min(|dx|,|dx−128|)<4∧
//! min(|dy|,|dy−128|)<4→双线性+法线支→**顶点 z 差 ≥2^-23 才回写**）
//! ×18 值循环域装配体 [`assemble_loop_domain`]（FUN_6f715510：idx%=0x12；
//! 0x10→0xf、0x11→0 哨兵映射；恒 |=0x100、真值 |=0x200）。
//!
//! 未闭边界（结构化）：双线性内层 FUN_6f72c2f0=E-0249/E-0252 在库算术的
//! 调用方注入；rec+0x10 法线首写体=沿留 R3′；刷新对象链(+0x1c)遍历=
//! 调用方域。

// ===== 常量锚（e0268.md 面④） =====

/// 格映射体（FUN_6f722900）。
pub const FN_CORNER_INDEX: u32 = 0x6f72_2900;
/// 刷新带采集环（FUN_6f714650）。
pub const FN_REFRESH_COLLECT: u32 = 0x6f71_4650;
/// 刷新带回写体（FUN_6f714520）。
pub const FN_REFRESH_WRITE: u32 = 0x6f71_4520;
/// 18 值循环域装配体（FUN_6f715510）。
pub const FN_LOOP_DOMAIN: u32 = 0x6f71_5510;
/// 格倒数（0.0078125=1/128——E-0250 1 格=128.0 双钉证同源）。
pub const CELL_INV: f32 = 0.0078_125;
/// 越界哨兵。
pub const OUT_OF_BOUNDS: u32 = 0xffff_ffff;
/// 原点公式双轴常量（−98304）。
pub const ORIGIN_BASE: f64 = -98304.0;
/// h14 或基（0x22c000——E-0249 高度位形）。
pub const H14_OR_BASE: u32 = 0x0022_c000;
/// 原点公式位移（<<9）。
pub const ORIGIN_SHIFT: u32 = 9;
/// 原点公式尾项（−6144）。
pub const ORIGIN_TAIL: f64 = -6144.0;
/// 近角门宽（<4）。
pub const NEAR_GATE: f32 = 4.0;
/// 格边半（128——|dx−128| 臂）。
pub const CELL_EDGE: f32 = 128.0;
/// 顶点 z 差回写阈（2^-23）。
pub const Z_WRITE_EPS: f32 = 2.384_185_8e-07;
/// 循环域模数（0x12=18）。
pub const LOOP_MOD: u32 = 0x12;

/// 格映射（FUN_6f722900：col=(x−x0)×1/128、row=(y−y0)×1/128；返回
/// 行主序角点 idx=行×(W+1)+列；越界=0xffffffff）。
pub fn corner_index(x: f32, y: f32, x0: f32, y0: f32, width_corners: u32) -> u32 {
    // 取整=floor（负侧越界安全形；asm 取整面未逐=注记——x<x0 任意小量
    // 归 −1 越界而非截断到 0）。
    let col = ((x - x0) * CELL_INV).floor() as i64;
    let row = ((y - y0) * CELL_INV).floor() as i64;
    if col < 0 || row < 0 || col >= width_corners as i64 {
        return OUT_OF_BOUNDS;
    }
    (row as u32)
        .wrapping_mul(width_corners)
        .wrapping_add(col as u32)
}

/// 角 0 世界位原点公式（双轴同式：−98304+(h14|0x22c000)<<9−6144）。
pub fn corner_world_axis(h14: u32) -> f64 {
    ORIGIN_BASE + f64::from((h14 | H14_OR_BASE) << ORIGIN_SHIFT) + ORIGIN_TAIL
}

/// 近角门（FUN_6f714520 头：param_3∧min(|dx|,|dx−128|)<4∧
/// min(|dy|,|dy−128|)<4）。
pub fn near_corner_gate(dx: f32, dy: f32) -> bool {
    (dx.abs().min((dx - CELL_EDGE).abs()) < NEAR_GATE)
        && (dy.abs().min((dy - CELL_EDGE).abs()) < NEAR_GATE)
}

/// 顶点 z 回写判定（**z 差 ≥2^-23 才回写**；返 Some(新 z) 或 None）。
pub fn z_write_gate(old_z: f32, new_z: f32) -> Option<f32> {
    if (new_z - old_z).abs() >= Z_WRITE_EPS {
        Some(new_z)
    } else {
        None
    }
}

/// 18 值循环域装配（FUN_6f715510：idx%=0x12；0x10→0xf、0x11→0 哨兵
/// 映射；恒 |=0x100、真值 |=0x200）。
pub fn assemble_loop_domain(idx: u32, truth: bool) -> u32 {
    let m = idx % LOOP_MOD;
    let mapped = match m {
        0x10 => 0x0f,
        0x11 => 0x00,
        v => v,
    };
    let mut out = mapped | 0x100;
    if truth {
        out |= 0x200;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corner_index_row_major_and_bounds() {
        // Booty Bay 钉值（e0268 面④ 验收向量 2）：x0=−12544/y0=−6400，
        // W=193 → 角点 W+1=194；行主序 idx=行×194+列。
        let (x0, y0) = (-12544.0f32, -6400.0f32);
        assert_eq!(corner_index(x0, y0, x0, y0, 194), 0);
        assert_eq!(corner_index(x0 + 128.0, y0, x0, y0, 194), 1, "col=1");
        assert_eq!(corner_index(x0, y0 + 128.0, x0, y0, 194), 194, "行步长=W+1");
        // 复合：row=2/col=3→2×194+3。
        assert_eq!(
            corner_index(x0 + 3.0 * 128.0, y0 + 2.0 * 128.0, x0, y0, 194),
            2 * 194 + 3
        );
        // 越界。
        assert_eq!(corner_index(x0 - 1.0, y0, x0, y0, 194), OUT_OF_BOUNDS);
        assert_eq!(
            corner_index(x0 + 194.0 * 128.0, y0, x0, y0, 194),
            OUT_OF_BOUNDS
        );
    }

    #[test]
    fn origin_formula_pinned() {
        // 双轴同式：−98304+(h14|0x22c000)<<9−6144。h14=0 → 0x22c000<<9。
        let v = corner_world_axis(0);
        assert_eq!(v, -98304.0 + f64::from(0x0022_c000u32 << 9) - 6144.0);
        // h14 增量步进（h14 每 +1 → +512 世界单位）。
        let v2 = corner_world_axis(1);
        assert!((v2 - v - 512.0).abs() < 1e-9);
    }

    #[test]
    fn near_gate_and_z_write() {
        // 近角门：双轴均需 min(|d|,|d−128|)<4。
        assert!(near_corner_gate(0.0, 0.0));
        assert!(near_corner_gate(127.0, 1.0), "|dx−128|=1<4");
        assert!(!near_corner_gate(4.0, 0.0), "恰 4 不过（<4 严）");
        assert!(!near_corner_gate(64.0, 0.0), "中点远角");
        // z 回写阈 2^-23。
        assert_eq!(z_write_gate(0.0, 1.0), Some(1.0));
        assert_eq!(z_write_gate(0.0, 1.0e-8), None, "<2^-23 不回写");
        assert_eq!(
            z_write_gate(0.0, 2.384_185_8e-07),
            Some(2.384_185_8e-07),
            "恰阈过（≥）"
        );
    }

    #[test]
    fn loop_domain_mapping() {
        // 模 0x12；哨兵 0x10→0xf/0x11→0；恒 0x100/真值 0x200。
        assert_eq!(assemble_loop_domain(5, false), 0x105);
        assert_eq!(assemble_loop_domain(5, true), 0x305);
        assert_eq!(assemble_loop_domain(0x10, false), 0x10f, "哨兵 0x10→0xf");
        assert_eq!(assemble_loop_domain(0x11, false), 0x100, "哨兵 0x11→0");
        assert_eq!(assemble_loop_domain(0x12, false), 0x100, "idx%=0x12→0");
        assert_eq!(assemble_loop_domain(0x1b, true), 0x309, "0x1b%0x12=9");
    }
}
