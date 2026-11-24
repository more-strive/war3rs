//! 装载尾部角点法线刷新环（E-0298 六期 T/七期 V/事实③ 消费刀，零新 job）。
//!
//! 证据链：
//! - **公式**（E-0298 六期 T，FUN_6f71f570 asm 全钉）：中心差分
//!   `dx = X(B) − X(A)`、`dz_x = z(B) − z(A)`（cliff 门=基记录 +0xc bit1，
//!   置位时 `z += full_z(带 cliff 旗记录优先)`）、Y 轴同构；
//!   `N = cross((dx, 0, dz_x), (0, dy, dz_y)) = (−dy·dz_x, −dx·dz_y, dx·dy)`；
//!   `inv = 1/sqrt(N·N)`（**除法形**非近似倒数）；`out = N · inv`。
//! - **邻域**（E-0298 七期 V，FUN_6f727b70）：3×3 列主序取指器；中心差分
//!   取用 `A = rec(col−1,row)`、`B = rec(col+1,row)`、`C = rec(col,row+1)`、
//!   `D = rec(col,row−1)`、基 `= rec(col,row)`。
//! - **装载尾部挂点**（E-0298 事实②③）：w3e 装载尾部
//!   `FUN_6f73cd30(0,0,0xffffffff,0xffffffff)` 全图角点 12B 法线刷新；
//!   逐角 `FUN_6f71f570(&local, col, row)` → 写 rec+0x10/+0x14/+0x18。
//! - **装载形态承载**（E-0300 增补四 P 翻案+E-0249 事实D/E-0298 事实② 字段
//!   展开）：dword0 = `X9<<23 | h14 | Y10<<14`，其中 **X9/Y10 = 逐角世界坐标
//!   量化，非原点常量**——dword0 打包在 FUN_6f733490 **逐 tile 循环体内**
//!   （asm 0x6f73358b–0x6f733626）：`DIV [width]` 余数=col、商=row；
//!   `X9 = trunc(((f32(col)×128.0 + origin_x) + 32768.0) × 0.0078125)`、
//!   `Y10 = trunc(((f32(row)×128.0 + origin_y) + 32768.0) × 0.0078125)`
//!   （FUN_6f7712e0 向零截断取低 dword）。X/Y 提取窗掩码 0x7fc000 = rec0
//!   bits23-31（X）/bits14-22（Y），各 9 位 ⇒ 解码 `128×(n−256)` = 128 网格
//!   上的角点世界坐标。装载形态下相邻角 X9/Y10 **恒差 1** ⇒ 内部角
//!   `dx ≡ dy ≡ 256`、`N = (−256·dz_x, −256·dz_y, 65536)`——**装载期法线
//!   即真值，无 NaN 退化**。E-0298 七期 W/九期 AB「x/y 窗=原点常量 ⇒ 全图
//!   NaN」主假说**证伪**（原点常量=循环体被打包误读为头处理）；七期 W
//!   「dy 仅随 h14 高 4 位变化」与消费注记四「dy≡0 ⇒ 全 NaN」两推论随之
//!   作废。位号勘正独立保留（Y 窗=掩码 0x7fc000 实义 bits14-22，非「bits10-22
//!   含 h14 高 4 位」）。
//! - **高度式**（E-0249，FUN_6f7279d0）：基面 `= f32((h14|0x22c000)<<9) −
//!   6144.0`（≡ h14×0.25 − 2048.0）；param=7（全加成）＝基面 + bit0
//!   `(byte10&0xf)×128.0 + (−256.0)`（DAT_6fbede6c 运行期值=语料裁决）
//!   + bit1 悬崖角型加成（'H'→+128.0 / 'R'→+64.0；**'S' 三档
//!   FUN_6f71cc30 未逐臂=沿留，0.0 承载**）+ bit2 附加层求和（ctx+4
//!   层表——装载期层表域未证=沿留，不计入）。
//!
//! 边界支（邻记录越界空指针→引擎跳块读缺省槽）未逐指令（E-0298 六期 T
//! 沿留）——本层边界角**跳过刷新（保持零初值）**，不伪造缺省槽行为。

use crate::mapload::w3e::W3eTileV11;

/// FUN_6f71f570（角点法线生成体）。
pub const FN_CORNER_NORMAL: u32 = 0x6f71_f570;
/// FUN_6f727b70（3×3 列主序邻域取指器）。
pub const FN_NEIGHBORHOOD: u32 = 0x6f72_7b70;
/// FUN_6f73cd30（装载尾部/重建带共用的角点法线刷新环）。
pub const FN_LOADTAIL_PASS: u32 = 0x6f73_cd30;
/// FUN_6f7279d0（角点高度读出）。
pub const FN_HEIGHT_READ: u32 = 0x6f72_79d0;
/// FUN_6f727a80（全加成 z thunk；RET 0x8、x87 ST(0) 返回）。
pub const FN_FULLZ_THUNK: u32 = 0x6f72_7a80;
/// 常量 [0x6fa59554] = 98304.0（X/Y 位域偏移）。
pub const CONST_XY_OFFSET: f32 = 98_304.0;
/// 常量 [0x6fa59548] = 6144.0（Z 位域偏移）。
pub const CONST_Z_OFFSET: f32 = 6_144.0;
/// 常量 [0x6fa5954c] = 32768.0（逐角坐标量化偏置；字节 00000047）。
pub const CONST_QUANT_BIAS: f32 = 32_768.0;
/// 常量 [0x6f952108] = 0.0078125（=1/128；逐角坐标量化标度；字节 0000003c）。
pub const CONST_QUANT_SCALE: f32 = 0.0078125;
/// DAT_6fb6a6a4 = 128.0（水层步进/悬崖 'H' 档共用源）。
pub const CONST_STEP_128: f32 = 128.0;
/// DAT_6fbede6c 运行期值（语料裁决 =−256.0；写方 0x6f74 带未逐体）。
pub const CONST_LAYER_ADDENDUM: f32 = -256.0;

/// FUN_6f733490 循环内单轴坐标量化（asm 0x6f73358b–0x6f7335c9 X 轴 /
/// 0x6f7335ce–0x6f733619 Y 轴同构）。`offset` = col（DIV 余数）或 row（商），
/// `origin` = 对应轴文件原点 f32。
///
/// 逐指令：CVTDQ2PD+修正表 `[0x6f9517c0]={0,2^32}` = 无符号 dword→double
/// （`SHR EDX,0x1f` 选表项）；CVTPD2PS→f32；`MULSS [0x6f95d80c]=128.0` →
/// `ADDSS origin` → `ADDSS [0x6fa5954c]=32768.0` → `MULSS [0x6f952108]=
/// 0.0078125`；`CALL FUN_6f7712e0` = float→int64 **向零截断**。
///
/// 返回 int64（调用方取低 dword=EAX）。NaN/±inf 走 FUN_6f7712e0 的
/// 0x6f77146b 门=`0x8000000000000000`（asm 直读）；越界阈 `[0x6fa5aad8]/
/// [0x6fa5aad0]` 未在档字节读——`|v|<2^63` 域内不达，沿留（Rust `as`
/// 饱和与引擎门仅在该未读阈外有差）。
pub fn quantize_corner_axis(offset: u32, origin: f32) -> i64 {
    let v = (offset as f64) as f32 * CONST_STEP_128 + origin + CONST_QUANT_BIAS;
    let v = v * CONST_QUANT_SCALE;
    if v.is_finite() {
        v as i64
    } else {
        i64::MIN
    }
}

/// 原点角（col=row=0）量化（E-0249 探针式 `n = (w + 32768)/128` 与 asm 同形；
/// world = 128×(n−256)）。返回 (X9, Y10)。
pub fn pack_origin(origin: (f32, f32)) -> (u32, u32) {
    (
        quantize_corner_axis(0, origin.0) as u32,
        quantize_corner_axis(0, origin.1) as u32,
    )
}

/// 装载形态角点记录（0x1c 记录的消费域子集；E-0249 事实 FUN_6f733490
/// 循环内打包 + FUN_6f743820 字段展开）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CornerRecordLoad {
    /// dword0 = `X9<<23 | h14 | Y10<<14`（X9/Y10=逐角坐标量化，见
    /// [`quantize_corner_axis`]）。
    pub rec0: u32,
    /// dword1 = `idx | short_b<<18`（低 18 位=线性 idx）。
    pub rec1: u32,
    /// byte8 = flag&0xf（纹理下标；钳制前原值）。
    pub byte8: u8,
    /// byte9 = cliff 角型字符（'H'/'R'/'S' 域）。
    pub byte9: u8,
    /// byte10（bit0 加成域 `(byte10&0xf)×128.0` 的源）。
    pub byte10: u8,
    /// +0xc u16 旗（bit1=0x2=cliff 门——FUN_6f71f570 的加成触发位）。
    pub flags12: u16,
}

impl CornerRecordLoad {
    /// 从 w3e tile 字段 + 逐角坐标组装（FUN_6f733490 + FUN_6f743820 读序）。
    ///
    /// `idx` = 线性 tile 序，`width` = DIV 除数（w3e 宽，须非零——引擎
    /// `DIV [EBP-4]` 除零=处理器异常，本层整数除零同样不静默），
    /// `origin` = 文件双 float 原点 (x, y)。
    ///
    /// 打包按 asm 次序：`ESI=X9<<23 | h14`→`AND 0xff803fff`（清 Y 窗）→
    /// `OR Y10<<14`。X9/Y10 为 9 位域 `[0,512)` 时无损；越界=引擎同形位
    /// 混叠（X9 高位溢出丢弃、Y10 高位串入 X 窗），如实转录不修正。
    pub fn from_w3e(idx: u32, width: u32, tile: &W3eTileV11, origin: (f32, f32)) -> Self {
        // 0x6f73358d–0x6f733592：`MOV EAX,EDI; DIV [EBP-4]` → 商=row、余数=col。
        let (row, col) = (idx / width, idx % width);
        let x9 = quantize_corner_axis(col, origin.0) as u32;
        let y10 = quantize_corner_axis(row, origin.1) as u32;
        let rec0 = (((x9 << 23) | (tile.ground14() as u32)) & 0xff80_3fff) | (y10 << 14);
        let rec1 = tile.short_b_shifted18() | (idx & 0x3_ffff);
        let mut flags12: u16 = 0;
        if tile.short_b_bit14() {
            flags12 |= 0x80;
        }
        if tile.flag_bit4() {
            flags12 |= 0x2;
        }
        if tile.flag_bit5() {
            flags12 |= 0x4;
        }
        if tile.flag_bit6() {
            flags12 |= 0x10;
        }
        if tile.flag_bit7() {
            flags12 |= 0x40;
        }
        Self {
            rec0,
            rec1,
            byte8: tile.level_nibble(),
            byte9: tile.byte9,
            byte10: tile.byte10,
            flags12,
        }
    }

    /// X 提取窗（`rec0>>9 & 0x7fc000` = bits23-31；E-0249 三站同构提取式，
    /// E-0300 J2 `FUN_6f740ac0` 位置流同式）→ 角点世界 x = `128×(X9−256)`。
    pub fn decode_x(&self) -> f32 {
        f32::from_bits(((self.rec0 >> 9) & 0x7f_c000) | 0x4780_0000) - CONST_XY_OFFSET
    }

    /// Y 提取窗（`rec0 & 0x7fc000` = bits14-22 = Y10 域）→ 角点世界 y =
    /// `128×(Y10−256)`。
    pub fn decode_y(&self) -> f32 {
        f32::from_bits((self.rec0 & 0x7f_c000) | 0x4780_0000) - CONST_XY_OFFSET
    }

    /// Z 位域（bits0-13 = h14；位变换 ≡ h14×0.25 − 2048.0）。
    pub fn decode_z(&self) -> f32 {
        f32::from_bits((self.rec0 & 0x3fff | 0x22_c000) << 9) - CONST_Z_OFFSET
    }

    /// FUN_6f7279d0 param=7（全加成）域值：基面 + bit0 水层 + bit1 悬崖
    /// 角型（'H'/'R' 在库两档；'S' 三档沿留 0.0）。bit2 附加层（ctx+4
    /// 层表求和）装载期域未证=沿留不计入。
    pub fn full_z(&self) -> f32 {
        let mut z = self.decode_z();
        z += (self.byte10 & 0xf) as f32 * CONST_STEP_128 + CONST_LAYER_ADDENDUM;
        match self.byte9 {
            b'H' => z += CONST_STEP_128,
            b'R' => z += 64.0,
            // 'S' 三档（FUN_6f71cc30：+32|96|64）未逐臂=沿留。
            _ => {}
        }
        z
    }
}

/// cliff 门位（基记录 +0xc bit1；E-0298 六期 T）。
fn cliff_gate(rec: &CornerRecordLoad) -> bool {
    rec.flags12 & 0x2 != 0
}

/// FUN_6f71f570 逐指令转录（公式 asm 全钉；见模块文档）。
///
/// `base`=基记录（邻域中心）；`(a, b)`=X 轴对；`(c, d)`=Y 轴对。
/// cliff 门=**基记录** +0xc bit1；置位时 z 加成的参数记录=邻记录自身
/// 带 cliff 旗者优先，否则基记录（六期 T「+0xc bit1 选 EBX/EAX，否则
/// 基记录 EDI」）。
pub fn corner_normal(
    base: &CornerRecordLoad,
    a: &CornerRecordLoad,
    b: &CornerRecordLoad,
    c: &CornerRecordLoad,
    d: &CornerRecordLoad,
) -> [f32; 3] {
    let gate = cliff_gate(base);
    let with_addendum = |rec: &CornerRecordLoad, other: &CornerRecordLoad| -> f32 {
        let mut z = rec.decode_z();
        if gate {
            let sel = if cliff_gate(other) { other } else { base };
            z += sel.full_z();
        }
        z
    };
    let dx = b.decode_x() - a.decode_x();
    let dy = c.decode_y() - d.decode_y();
    let dz_x = with_addendum(b, a) - with_addendum(a, b);
    let dz_y = with_addendum(c, d) - with_addendum(d, c);
    let nx = -dy * dz_x;
    let ny = -dx * dz_y;
    let nz = dx * dy;
    let inv = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt();
    [nx * inv, ny * inv, nz * inv]
}

/// 装载尾部全图法线刷新（FUN_6f73cd30 rect=全图）。
///
/// 角点寻址 `idx = row×(w+1) + col`——**注意**：w3e tile 簇为 w×h（每
/// tile 一记录，`FUN_6f743820` 逐条展开）；引擎角点数组亦 w×h 布局
/// （`FUN_6f718a70` 角点寻址 `row×(w+1)+col` 的 (w+1) 口径=渲染层角点
/// 域；装载记录域=w×h，两域差一列/行=装载记录即「角点矩阵左上块」，
/// 边界列/行无记录——与 FUN_6f727b70 越界空指针对合）。
///
/// 边界角（col=0/w−1、row=0/h−1）邻域越界=跳过刷新（保持 `[0.0;3]`
/// 初值；引擎跳块读缺省槽未逐指令=沿留）。
///
/// 返回逐记录法线（装载形态=逐角坐标真值；内部角 `dx≡dy≡256`，无 NaN）。
pub fn loadtail_normal_pass(
    corners: &[CornerRecordLoad],
    width: usize,
    height: usize,
) -> Vec<[f32; 3]> {
    let mut out = vec![[0.0f32; 3]; corners.len()];
    debug_assert_eq!(corners.len(), width * height);
    for row in 0..height {
        for col in 0..width {
            if col == 0 || row == 0 || col + 1 >= width || row + 1 >= height {
                continue;
            }
            let at = |c: usize, r: usize| &corners[r * width + c];
            let base = at(col, row);
            let n = corner_normal(
                base,
                at(col - 1, row), // A
                at(col + 1, row), // B
                at(col, row + 1), // C
                at(col, row - 1), // D
            );
            out[row * width + col] = n;
        }
    }
    out
}
