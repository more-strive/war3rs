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
//! - **高度式**（E-0249，FUN_6f7279d0；w43① 按增补五契约 4 落码角型链）：
//!   基面 `= f32((h14|0x22c000)<<9) − 6144.0`（≡ h14×0.25 − 2048.0）；
//!   param=7（全加成）＝基面 + bit0 `(byte10&0xf)×128.0 + (−256.0)`
//!   （DAT_6fbede6c 运行期值=语料裁决）+ bit1 悬崖角型加成
//!   （[`cliff_corner_addendum`]：角字符=[`corner_char`] 链计算——
//!   'H'∧gate→128/'R'→64/'S'→三档 {32,96,64}；**高度读出站第三参
//!   PUSH 0 ⇒ 'H' 档加成=0**，零桥字节 0x6f7279f1 复核）+ bit2 附加层
//!   （FUN_6f727660 位置分类==4 才加——`FUN_6f725e80` 体不在档，**空集
//!   形态**闭合：FUN_6f7279d0 门 `ctx+0x790≠0 ∧ [ctx+0x790]+0x1c>0` 空
//!   容器恒假 ⇒ 恒 0；非空域沿留）。
//! - **角型链**（w43①，E-0300 增补五契约 4；asm 全钉）：[`corner_is_high`]
//!   =FUN_6f72d1d0（4 记录 {(c−dx,r−dy)} cliff 旗层 min/max，min 初值=
//!   `layer_cap`=ctx+0x988 层号上限〔写方不在档=显式入参〕，记录域界=
//!   坐标 < ctx+0xb4/0xb8 即 ≤W−1/H−1，无符号 JNC——不含末列/末行）；
//!   [`corner_kind`]=FUN_6f727010（{−1 不适用,0 高侧,1 直边中点,2 拐角}，
//!   尾段分派表 asm 0x6f727189..0x6f7271ff）；[`corner_char`]=FUN_6f726e80
//!   （'A'/'B'/'H'/'L'/'R'/'S'/'!'）；[`corner_s_type`]=FUN_6f71cc30（四角位
//!   {0,2,6,8} L/H 三型+[`S_TYPE_TABLE`] 查表）。**勘正（连带）**：w42① 前
//!   的 `byte9==b'H'/b'R'` 字面读法作废——引擎角字符由链计算，非 byte9
//!   字面量（三图 byte9==0x48 命中 352/1756/1155 ≠ 链式 'H' 64）。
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
/// FUN_6f72d1d0（角高谓词；结果缓存位 rec+0xc bit10/11 不建模=重算形）。
pub const FN_CORNER_HIGH: u32 = 0x6f72_d1d0;
/// FUN_6f727010（L/R/S 判定 {−1,0,1,2}）。
pub const FN_CORNER_KIND: u32 = 0x6f72_7010;
/// FUN_6f726e80（角字符 'A'/'B'/'H'/'L'/'R'/'S'/'!'）。
pub const FN_CORNER_CHAR: u32 = 0x6f72_6e80;
/// FUN_6f71cc30（'S' 三型判定 {−1,0,1,2}）。
pub const FN_CORNER_S_TYPE: u32 = 0x6f71_cc30;
/// FUN_6f726f10（悬崖角型高度加成）。
pub const FN_CORNER_ADDENDUM: u32 = 0x6f72_6f10;
/// 'S' 型查表（0x6fa59590/0x6fa595a0 16B 连读；零桥 PE 直读钉值）。
pub const S_TYPE_TABLE: [i32; 8] = [0, 0, 0, 2, 2, 0, 2, 2];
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

    /// cliff 门位（本记录 +0xc bit1；FUN_6f726e80/6f72d1d0 的分类输入）。
    pub fn cliff_flag(&self) -> bool {
        self.flags12 & 0x2 != 0
    }

    /// 层号（byte10 低 nibble；FUN_6f72d1d0/6f727010 的 min/max 域）。
    pub fn layer(&self) -> u8 {
        self.byte10 & 0xf
    }
}

// ── 角型链（E-0300 增补五契约 4；w43① asm 全钉转录） ──

/// 记录域维（`records.len()/width`=行数；W/H=格数=引擎 ctx+0xb4/0xb8）。
fn grid_dims(records: &[CornerRecordLoad], width: usize) -> (usize, usize) {
    (width, records.len() / width)
}

/// 3×3 邻域（FUN_6f727b70）：**列主序** `(dx+1)*3+(dy+1)`（dx=列偏移、
/// dy=行偏移）；越界=None（引擎空指针）。界=坐标 ≤ W/H（含末列/末行）。
fn neighborhood9(
    records: &[CornerRecordLoad],
    width: usize,
    c: usize,
    r: usize,
) -> [Option<usize>; 9] {
    let (w, h) = grid_dims(records, width);
    let (cw, ch) = (w - 1, h - 1);
    let mut out = [None; 9];
    for (dx, dy) in [
        (-1i32, -1i32),
        (0, -1),
        (1, -1),
        (-1, 0),
        (0, 0),
        (1, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
    ] {
        let x = c as i32 + dx;
        let y = r as i32 + dy;
        if (0..=cw as i32).contains(&x) && (0..=ch as i32).contains(&y) {
            out[(dx + 1) as usize * 3 + (dy + 1) as usize] = Some(y as usize * width + x as usize);
        }
    }
    out
}

/// FUN_6f72d1d0（角高谓词，计算路径；W12-2 按增补十一 B.5 真字节勘正）：
/// 对四个邻格 `(x,y) = (c−dx, r−dy)`（无符号 `x < W, y < H`，不含末列/末行）
/// 逐格检查**该格全部 4 角** `{(x,y), (x+1,y), (x,y+1), (x+1,y+1)}` 中带 cliff 旗者的
/// 层号 min/max → `(min ≠ max) ∧ 本角层 == max`。
///
/// `layer_cap`=min 初值（引擎 `ctx+0x988` 层号上限）；缓存位（`rec+0xc` bit10/11）不建模。
pub fn corner_is_high(
    records: &[CornerRecordLoad],
    width: usize,
    c: usize,
    r: usize,
    layer_cap: u8,
) -> bool {
    let (w, h) = grid_dims(records, width);
    let (cw, ch) = (w - 1, h - 1);
    let mut mn = u32::from(layer_cap);
    let mut mx = 0u32;
    for (dx, dy) in [(0usize, 0usize), (1, 0), (0, 1), (1, 1)] {
        let Some(x) = c.checked_sub(dx) else { continue };
        let Some(y) = r.checked_sub(dy) else { continue };
        if x >= cw || y >= ch {
            continue;
        }
        for (ox, oy) in [(0usize, 0usize), (1, 0), (0, 1), (1, 1)] {
            let rec = &records[(y + oy) * width + (x + ox)];
            if rec.cliff_flag() {
                let lv = u32::from(rec.layer());
                mn = mn.min(lv);
                mx = mx.max(lv);
            }
        }
    }
    mn != mx && u32::from(records[r * width + c].layer()) == mx
}

/// FUN_6f727010（L/R/S 判定）：`−1`=不适用（非 cliff 记录/3×3 全同层/
/// cliff 层差>1/双侧层异且全域层差>1）、`0`=高侧（is_high）、`1`=直边中点、
/// `2`=拐角。
///
/// 尾段分派表（asm 0x6f727189..0x6f7271ff）：`p1`=左右对（(c−1,r)/(c+1,r)
/// 双 cliff 且层异）、`p3`=上下对（(c,r−1)/(c,r+1)）；`ra`=3×3 全层差、
/// `rc`=cliff 层差；all=3×3 全 cliff：¬p1∧¬p3→2（!all→0）、单侧→(ra≤1?1:−1)、
/// 双侧→(ra≤1?2:−1)。
pub fn corner_kind(
    records: &[CornerRecordLoad],
    width: usize,
    c: usize,
    r: usize,
    layer_cap: u8,
) -> i32 {
    let i = r * width + c;
    if !records[i].cliff_flag() {
        return -1;
    }
    if corner_is_high(records, width, c, r, layer_cap) {
        return 0;
    }
    let n = neighborhood9(records, width, c, r);
    let mut all_cliff = true;
    let self_lv = u32::from(records[i].layer());
    let (mut mn, mut mx) = (self_lv, self_lv);
    let (mut mnc, mut mxc) = (self_lv, self_lv);
    for &p in &n {
        let Some(j) = p else {
            all_cliff = false;
            continue;
        };
        let lv = u32::from(records[j].layer());
        mn = mn.min(lv);
        mx = mx.max(lv);
        if records[j].cliff_flag() {
            mnc = mnc.min(lv);
            mxc = mxc.max(lv);
        } else {
            all_cliff = false;
        }
    }
    let ra = mx - mn;
    let rc = mxc - mnc;
    if all_cliff && ra == 0 {
        return -1;
    }
    if rc > 1 {
        return -1;
    }
    let lv_of = |p: Option<usize>| -> Option<u32> { p.map(|j| u32::from(records[j].layer())) };
    let cliff_of =
        |p: Option<usize>| -> bool { p.map(|j| records[j].cliff_flag()).unwrap_or(false) };
    let p1 = cliff_of(n[1]) && cliff_of(n[7]) && lv_of(n[1]) != lv_of(n[7]);
    let p3 = cliff_of(n[3]) && cliff_of(n[5]) && lv_of(n[3]) != lv_of(n[5]);
    let side = ra <= 1;
    match (p1, p3) {
        (false, false) => {
            if all_cliff {
                2
            } else {
                0
            }
        }
        (true, true) => {
            if side {
                2
            } else {
                -1
            }
        }
        _ => {
            if side {
                1
            } else {
                -1
            }
        }
    }
}

/// FUN_6f726e80（角字符）：非 cliff→`(is_high? 'B':'A')`；cliff∧is_high→'H'；
/// 否则 kind {0,1,2}→`'L','R','S'`，其余 `'!'`。
pub fn corner_char(
    records: &[CornerRecordLoad],
    width: usize,
    c: usize,
    r: usize,
    layer_cap: u8,
) -> u8 {
    let i = r * width + c;
    let high = corner_is_high(records, width, c, r, layer_cap);
    if !records[i].cliff_flag() {
        return if high { b'B' } else { b'A' };
    }
    if high {
        return b'H';
    }
    match corner_kind(records, width, c, r, layer_cap) {
        0 => b'L',
        1 => b'R',
        2 => b'S',
        _ => b'!',
    }
}

/// FUN_6f71cc30（'S' 三型判定）：kind≠2→−1；3×3 邻域任一空→−1；四角位
/// {0,2,6,8} 角字符计 L/H 三型（L1H3/L2H2/L3H1，其余计数→−1）+位置
/// lastL/lastH 查 [`S_TYPE_TABLE`] 比对——L1H3→位置 `ch[1+3a]=='R' ∧
/// ch[3+b]=='R' ∧ ch[7−3a]=='H'` ⇒ `(ch[5−b]=='H')?1:−1`；L2H2→
/// `ch[8−3a−b]=='L' ∧ 四边全 'R'` ⇒ 2；L3H1→位置 lastH 查表
/// `ch[1+3a]=='R' ∧ ch[3+b]=='R' ∧ ch[7−3a]=='L'` ⇒
/// `(ch[5−b]=='L')?0:−1`。
pub fn corner_s_type(
    records: &[CornerRecordLoad],
    width: usize,
    c: usize,
    r: usize,
    layer_cap: u8,
) -> i32 {
    if corner_kind(records, width, c, r, layer_cap) != 2 {
        return -1;
    }
    let n = neighborhood9(records, width, c, r);
    let mut ch = [0u8; 9];
    for (k, &p) in n.iter().enumerate() {
        let Some(j) = p else { return -1 };
        // 注意：邻域下标=列主序 (dx+1)*3+(dy+1)；asm 的 chars 同序填充。
        ch[k] = corner_char(records, width, j % width, j / width, layer_cap);
    }
    let corners = [ch[0], ch[2], ch[6], ch[8]];
    let count = |v: u8| corners.iter().filter(|&&x| x == v).count();
    let last_of = |v: u8| -> i32 {
        (0..4i32)
            .filter(|&k| corners[k as usize] == v)
            .max()
            .unwrap_or(-1)
    };
    let (nl, nh) = (count(b'L'), count(b'H'));
    let at = |i: i32| -> u8 { ch[i as usize] };
    if nl == 1 && nh == 3 {
        let last_l = last_of(b'L');
        let a = S_TYPE_TABLE[2 * last_l as usize];
        let b = S_TYPE_TABLE[2 * last_l as usize + 1];
        if at(1 + 3 * a) == b'R' && at(3 + b) == b'R' && at(7 - 3 * a) == b'H' {
            return if at(5 - b) == b'H' { 1 } else { -1 };
        }
        return -1;
    }
    if nl == 2 && nh == 2 {
        let last_l = last_of(b'L');
        let a = S_TYPE_TABLE[2 * last_l as usize];
        let b = S_TYPE_TABLE[2 * last_l as usize + 1];
        if at(8 - 3 * a - b) == b'L'
            && at(1) == b'R'
            && at(7) == b'R'
            && at(3) == b'R'
            && at(5) == b'R'
        {
            return 2;
        }
        return -1;
    }
    if nl == 3 && nh == 1 {
        let last_h = last_of(b'H');
        let a = S_TYPE_TABLE[2 * last_h as usize];
        let b = S_TYPE_TABLE[2 * last_h as usize + 1];
        if at(1 + 3 * a) == b'R' && at(3 + b) == b'R' && at(7 - 3 * a) == b'L' {
            return if at(5 - b) == b'L' { 0 } else { -1 };
        }
        return -1;
    }
    -1
}

/// FUN_6f726f10（悬崖角型高度加成）：`'H'∧height_gate→128.0`、`'R'→64.0`、
/// `'S'→stype {0,1,2}→{32.0,96.0,64.0}`、其余（含 'H' 无门）→0.0。
///
/// 引擎两个调用站（FUN_6f7279d0 高度读出/法线公式）第三参均 **PUSH 0**
/// （零桥字节 0x6f7279f1 复核）——`height_gate=false` 为语料形态；参数保留
/// 以承载 asm 第三参语义。
pub fn cliff_corner_addendum(
    records: &[CornerRecordLoad],
    width: usize,
    c: usize,
    r: usize,
    layer_cap: u8,
    height_gate: bool,
) -> f32 {
    match corner_char(records, width, c, r, layer_cap) {
        b'H' if height_gate => CONST_STEP_128,
        b'R' => 64.0,
        b'S' => match corner_s_type(records, width, c, r, layer_cap) {
            0 => CONST_STEP_128 * 0.25,
            1 => CONST_STEP_128 * 0.75,
            2 => CONST_STEP_128 * 0.5,
            _ => 0.0,
        },
        _ => 0.0,
    }
}

/// 形变容器门读数（`[ctx+0x790]` 面；E-0300 增补十七 §B-1 bit2 门＋§E 限制 2/3：
/// 判「容器是否等价空」必须读 `[+0x1c]` 与条目计数，不能只看指针非空）。
///
/// 产品形态＝**空集三态**（摘要 B5 前三态：指针 NULL／`[+0x1c]=0`／计数 0
/// ⇒ bit2 恒 `0.0`）；非空域（1 活跃层 `+1.0`／B6 合成 `−255.0`）沿留＝
/// [`z_at_mask`] 显式违例不静默零。载体＝
/// [`crate::render::splat_host::DeformationContainer`]。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeformationGate {
    /// `[ctx+0x790]` 非空。
    pub present: bool,
    /// `[container+0x1c]` 门计数。
    pub field_1c: u32,
    /// `[container+0x4]` 条目计数（增补十八 §B 求和站计数槽）。
    pub entry_count: u32,
}

impl DeformationGate {
    /// 缺席读数（指针 NULL）。
    pub const ABSENT: Self = Self {
        present: false,
        field_1c: 0,
        entry_count: 0,
    };

    /// 空集形态判定（B5 前三态任一）。
    #[must_use]
    pub const fn empty_set(&self) -> bool {
        !self.present || self.field_1c == 0 || self.entry_count == 0
    }
}

/// `FUN_6f727a80(rec, mask)` 三路合成（E-0300 增补十七 §B-1 逐式；执行台
/// B1–B7 空集域向量＋C4/C5 真档对拍——产品承载 `DAT_6fbede6c` 裁定③态
/// 运行期值 `−256.0`，未初始化域（B1/B2、C4 未初始化行）沿留不承载）：
///
/// ```text
/// z  = f32(((rec[0] & 0x3fff) | 0x22c000) << 9) - 6144.0    # 基面 ≡ h14*0.25−2048
/// if mask & 1:  z += (rec[10] & 0xf) * 128.0 + (−256.0)     # 常数项只在 bit0 路
/// if mask & 2:  z += FUN_6f726f10(col, row, 0)              # 第三参 0 站
/// if mask & 4:  z += FUN_6f727660(col, row)                 # 门＝容器非空∧[+0x1c]>0
/// ```
///
/// bit2 门空集三态（[`DeformationGate::empty_set`]）⇒ 恒 `0.0`；非空域＝
/// 契约违例 panic（条目生产方静态未定，增补十七 §F①——不造静默零）。
///
/// # Panics
/// `mask` 含 bit2 且形变容器门开（非空域）时——该域沿留，显式违例。
pub fn z_at_mask(
    records: &[CornerRecordLoad],
    width: usize,
    idx: usize,
    layer_cap: u8,
    mask: u32,
    deformation: &DeformationGate,
) -> f32 {
    let (c, r) = (idx % width, idx / width);
    let rec = &records[idx];
    let mut z = rec.decode_z();
    if mask & 1 != 0 {
        z += f32::from(rec.layer()) * CONST_STEP_128 + CONST_LAYER_ADDENDUM;
    }
    if mask & 2 != 0 {
        z += cliff_corner_addendum(records, width, c, r, layer_cap, false);
    }
    if mask & 4 != 0 {
        assert!(
            deformation.empty_set(),
            "bit2 非空形变容器域沿留（增补十七 §E 限制 2/3；B5 +1.0/B6 −255.0 不承载）"
        );
    }
    z
}

/// FUN_6f7279d0 param=7（全加成）单角：基面 + bit0 `(byte10&0xf)×128−256` +
/// bit1 角型加成（gate=0 站）+ bit2 附加层（**空集形态**恒 0——门
/// `ctx+0x790≠0∧[+0x1c]>0` 空容器恒假；非空域沿留，需门读数请走
/// [`z_at_mask`]）。
pub fn full_z_at(records: &[CornerRecordLoad], width: usize, idx: usize, layer_cap: u8) -> f32 {
    z_at_mask(records, width, idx, layer_cap, 7, &DeformationGate::ABSENT)
}

/// 全图 full z（FUN_6f727a80 thunk ×逐角）。
pub fn full_z_pass(records: &[CornerRecordLoad], width: usize, layer_cap: u8) -> Vec<f32> {
    (0..records.len())
        .map(|i| full_z_at(records, width, i, layer_cap))
        .collect()
}

/// cliff 门位（基记录 +0xc bit1；E-0298 六期 T）。
fn cliff_gate(rec: &CornerRecordLoad) -> bool {
    rec.flags12 & 0x2 != 0
}

/// FUN_6f71f570 逐指令转录（公式 asm 全钉；见模块文档）。
///
/// `(base, a, b, c, d)`=基记录（邻域中心）与 X 轴对 (A,B)/Y 轴对 (C,D) 的
/// 记录数组下标；`z_full`=逐记录全加成 z（[`full_z_pass`] 产物——
/// FUN_6f727a80(rec,7) 按记录自身位置求值，与配对无关）。cliff 门=**基
/// 记录** +0xc bit1；置位时 z 加成的参数记录=邻记录自身带 cliff 旗者优先，
/// 否则基记录（六期 T「+0xc bit1 选 EBX/EAX，否则基记录 EDI」）。
pub fn corner_normal(
    records: &[CornerRecordLoad],
    base: usize,
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    z_full: &[f32],
) -> [f32; 3] {
    let gate = cliff_gate(&records[base]);
    let with_addendum = |rec: usize, other: usize| -> f32 {
        let mut z = records[rec].decode_z();
        if gate {
            let sel = if cliff_gate(&records[other]) {
                other
            } else {
                base
            };
            z += z_full[sel];
        }
        z
    };
    let dx = records[b].decode_x() - records[a].decode_x();
    let dy = records[c].decode_y() - records[d].decode_y();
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
/// 角点寻址 `idx = row×w + col`（w3e tile 簇 w×h=记录域；w43① 起角型
/// 加成=链式 [`cliff_corner_addendum`]——'H' 档 PUSH 0 站加成 0，'R'→64）。
/// 边界角（col=0/w−1、row=0/h−1）邻域越界=跳过刷新（保持 `[0.0;3]`
/// 初值；引擎跳块读缺省槽未逐指令=沿留）。
pub fn loadtail_normal_pass(
    corners: &[CornerRecordLoad],
    width: usize,
    height: usize,
    layer_cap: u8,
) -> Vec<[f32; 3]> {
    let mut out = vec![[0.0f32; 3]; corners.len()];
    debug_assert_eq!(corners.len(), width * height);
    let z_full = full_z_pass(corners, width, layer_cap);
    for row in 0..height {
        for col in 0..width {
            if col == 0 || row == 0 || col + 1 >= width || row + 1 >= height {
                continue;
            }
            let at = |c: usize, r: usize| r * width + c;
            let (ia, ib) = (at(col - 1, row), at(col + 1, row));
            let (ic, id) = (at(col, row + 1), at(col, row - 1));
            let ibase = at(col, row);
            out[ibase] = corner_normal(corners, ibase, ia, ib, ic, id, &z_full);
        }
    }
    out
}
