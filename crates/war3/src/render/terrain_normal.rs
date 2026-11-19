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
//! - **装载形态承载**（E-0298 九期 AB 主假说+E-0249 事实）：dword0 =
//!   `X9<<23 | h14 | Y10<<14`，其中 **X9/Y10 = 原点常量**（FUN_6f733490
//!   头处理一次打包；FUN_6f7712e0 float→int）。X/Y 提取窗掩码 0x7fc000
//!   = rec0 bits23-31（X）/bits14-22（Y）——恰为 X9/Y10 打包域；装载
//!   形态下两窗恒常量 ⇒ `dx ≡ dy ≡ 0` ⇒ `N ≡ 0` ⇒ `inv = inf` ⇒
//!   **out = NaN 全图退化**（主假说机械推论，如实承载不静默修正）。
//!   法线真值域=编辑期（x/y 窗被编辑带改写后）；与 rec+0x10 渲染消费
//!   （E-0268 面②5 cell 装配边缘直拷）的张力=**E-0298 七期 W 位号写法
//!   勘正候选**（「Y 窗 bits10-22 含 h14 高 4 位」→掩码实义 bits14-22，
//!   七期 W「dy 仅随 h14 高 4 位变化」随之改「dy≡0」；x/y 带终判=
//!   设备窗面沿留）。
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
/// DAT_6fb6a6a4 = 128.0（水层步进/悬崖 'H' 档共用源）。
pub const CONST_STEP_128: f32 = 128.0;
/// DAT_6fbede6c 运行期值（语料裁决 =−256.0；写方 0x6f74 带未逐体）。
pub const CONST_LAYER_ADDENDUM: f32 = -256.0;

/// 原点整型标度（E-0249 探针量化式：`n = (w + 32768)/128`；world =
/// 128×(n−256)）。返回 (X9, Y10)。
pub fn pack_origin(origin: (f32, f32)) -> (u32, u32) {
    let x9 = (origin.0 / 128.0) as i32 + 256;
    let y10 = (origin.1 / 128.0) as i32 + 256;
    (x9 as u32, y10 as u32)
}

/// 装载形态角点记录（0x1c 记录的消费域子集；E-0249 事实 FUN_6f733490
/// 打包 + FUN_6f743820 字段展开）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CornerRecordLoad {
    /// dword0 = `X9<<23 | h14 | Y10<<14`（X9/Y10=原点常量）。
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
    /// 从 w3e tile 字段 + 原点常量组装（FUN_6f733490 + FUN_6f743820 读序）。
    pub fn from_w3e(idx: u32, tile: &W3eTileV11, origin: (u32, u32)) -> Self {
        let (x9, y10) = origin;
        let rec0 = (x9 << 23) | (tile.ground14() as u32) | (y10 << 14);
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

    /// X 提取窗（bits19-31；E-0298 七期 W / E-0249 原点提取式）。
    pub fn decode_x(&self) -> f32 {
        f32::from_bits(((self.rec0 >> 9) & 0x7f_c000) | 0x4780_0000) - CONST_XY_OFFSET
    }

    /// Y 提取窗（掩码 0x7fc000 = bits14-22 = Y10 域；装载形态恒常量）。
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
/// 返回逐记录法线（NaN/±x 退化形如实承载，见模块文档）。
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
