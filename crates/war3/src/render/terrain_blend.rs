//! E-0252 地形混合域原语面（P2 写码班线D·D2 消费；纯函数零 wgpu）。
//!
//! 证据链（全部既有 E-ID，零新取证；全尸复读=逐项转录依据）：
//! - **桶判别**（E-0252 事实②3；raw b/d 双 raw 全尸）：
//!   [`bucket_of_coverage_byte`]=FUN_6f7250b0（dword 覆盖网格版：
//!   byte bit7→桶 16；常规支 {bit0→4,bit1→2,bit2→1,bit3→8} 位组合=桶
//!   0..15、全零→−1 跳过；替代支 bit4→{17,19 按 bit5}、bit5-only→18）；
//!   [`bucket_of_coverage_byte_dirty`]=FUN_6f725150（字节/脏区版：替代支
//!   优先 bit6→{17,19 按 bit7}、bit7-only→18；常规支 {bit1→4,bit2→2,
//!   bit3→1,bit5→8}）。
//!   **勘误候选（归 E-0252 归属窗）**：档文 ②3「bit5→桶 17/19、bit4→桶 18」
//!   与体级相反——全尸 `uVar2=(byte>>5)&1; if(byte>>4&1) return
//!   uVar2*2+0x11; if(uVar2) return 0x12`：bit4=门、bit5=17/19 选择位、
//!   bit5-only=18。本层按体级转录。
//! - **纯色桶纹理族**（E-0252 事实②5，assembly 级定谳）：FUN_6f703410
//!   （桶<0x16 ∧ 类<4 门→DAT_6fbed4e0[桶*4+类] 惰建）+FUN_6f703460 填参
//!   {色 dword=DAT_6fb6a558[类]、byte+3=DAT_6fa54518[类]}+flags=
//!   `(色&0xffffffc1)|1`（E-0046 [8] 语义：filter 档 1=LINEAR+双轴
//!   CLAMP+mip 链开）。**该 20 桶 mesh=纯色覆盖/显示层**（E-0252 勘正 1：
//!   非 tile 贴图地面 pass——tile 贴图地面设备绑定站=R-G1 沿留）。
//! - **角点纹理下标重映射环**（E-0252 事实①1；raw p 全尸）：
//!   [`remap_corner_texture_nibbles`]=FUN_6f73d020 尾段逐支转录（哨兵
//!   0xf 跳过/slot==−1∧idx≥count→nibble 清零/slot==−1∧idx<count→原样/
//!   否则低 4 位替换高 4 位保留）。装载前钳制（E-0249 事实D
//!   FUN_6f733490）：[`clamp_texture_index`]=`tileset_count≤nib→0`。
//! - **默认采样 flags 公式**（E-0252 事实③1）：[`terrain_default_flags`]
//!   `=(Storm!406()&0xce)|0xe`（bit{1,2,3}=1/bit{0,4,5}=0/bit{6,7}=
//!   Storm!406）→ 既有 texture::sampler_semantics LUT 单源消费
//!   （&3=2→min LUT[2]=0x2701 LINEAR_MIPMAP_NEAREST/mag LUT[2]=0x2601
//!   LINEAR；&4/&8→双轴 REPEAT）。**Storm!406=R-G4 沿留**——值域调用方
//!   显式供给（不猜）。
//! - **四角法线族**（E-0249 事实E；raw b 全尸）：[`corner_normal_family`]
//!   =FUN_6f72c2f0 param_3 支逐项转录（四角 12 浮点按 {c0=(0,0),
//!   c1=(1,0), c2=(0,1), c3=(1,1)} 权重双线性+1/sqrt 归一化）；
//!   [`bilinear_corner_z`]=param_3==0 支（min 基四角双线性+z 偏移累加，
//!   ±0.001 容差门）。**角点法线的生成公式=残留 R-G3**——本层输入=
//!   显式四角法线（调用方供给），不生成。
//! - **法线消费门**（E-0252 事实④2；raw c 全尸）：[`near_corner_gate`]
//!   =FUN_6f714520 近角门（|d|<4 或 |d−128|<4 双轴）；[`NORMAL_EPSILON`]
//!   =ε=2.3841858e-07（2^-23）回写门 [`normal_writeback_changed`]。
//! - **PTYP 顶点格式**（E-0252 事实②7/E-0249 事实E）：
//!   [`pack_geoset_vertex24`]=PTYP=2 地形 geoset 24B {pos3f+三 dword
//!   （角点 rec+0x10/14/18）}；[`pack_ptyp3_vertex`]=PTYP=3 交织 0x24
//!   {pos3f@0/normal3f@0xc/color u8×4@0x18（引擎序 BGRA，设备端
//!   [`shuffle_bgra_to_rgba`] 洗牌）/uv2f@0x1c}。**PTYP=2 绘制站=R-G2
//!   沿留**——本层只承载 wire format，不做光照方程（GL_LIGHTING 0xb50/
//!   GL_NORMALIZE 0xb57=契约常量锚，E-0106/E-0234 引用）。
//!
//! 沿留边界（不猜不实现）：子格覆盖网格的 w3e 写方=E-0249 R6/E-0252 勘正 3
//! （桶判别=显式 byte 输入）；tile 贴图地面 pass 设备绑定=R-G1；逐 tile
//! UV 映射=同域（消费面=中心纹素验证面，见 terrain_textured）。

// ── 桶判别（FUN_6f7250b0/FUN_6f725150 全尸转录） ──

/// 跳过桶（全零覆盖/替代支双位皆清；raw `0xffffffff`）。
pub const BUCKET_SKIP: u32 = 0xffff_ffff;
/// 高位特桶（bit7 dword 版 / bit4·bit5·bit6·bit7 替代支域）下界。
pub const BUCKET_SPECIAL_BASE: u32 = 0x10;

/// FUN_6f7250b0（dword 覆盖网格版）逐项转录。
///
/// `byte`=FUN_6f726960 抽取字节（低 8 位语义）；`alternate`=替代支
/// （ctx+0x972 bit0≠0 ∨ DAT_6fb6a628≠0——两门=引擎运行态，调用方显式
/// 供给；本层不持状态）。
pub fn bucket_of_coverage_byte(byte: u8, alternate: bool) -> u32 {
    // (char)uVar1 < 0 → bit7 → 桶 16。
    if byte & 0x80 != 0 {
        return BUCKET_SPECIAL_BASE;
    }
    if !alternate {
        let mut b = 0u32;
        if byte & 1 != 0 {
            b = 4;
        }
        if byte & 2 != 0 {
            b |= 2;
        }
        if byte & 4 != 0 {
            b |= 1;
        }
        if byte & 8 != 0 {
            b |= 8;
        }
        if b == 0 {
            b = BUCKET_SKIP;
        }
        b
    } else {
        let b5 = (u32::from(byte) >> 5) & 1;
        if (u32::from(byte) >> 4) & 1 != 0 {
            // bit4 门开：17（bit5 清）/19（bit5 置）。
            return b5 * 2 + 0x11;
        }
        if b5 != 0 {
            // bit5-only → 桶 18。
            return 0x12;
        }
        BUCKET_SKIP
    }
}

/// FUN_6f725150（字节/脏区版，ctx+0x1ac 数组）逐项转录。
///
/// 替代支优先判定（raw 语序：先 bit6/bit7 门，后常规组合）；常规支位集
/// 与 dword 版不同 {bit1→4, bit2→2, bit3→1, bit5→8}。
pub fn bucket_of_coverage_byte_dirty(byte: u8, alternate: bool) -> u32 {
    if alternate {
        if (byte >> 6) & 1 != 0 {
            // bit6 门开：17（bit7 清）/19（bit7 置）。
            return u32::from(byte & 0x80 != 0) * 2 + 0x11;
        }
        if byte & 0x80 != 0 {
            // bit7-only → 桶 18。
            return 0x12;
        }
    }
    let mut b = 0u32;
    if byte & 2 != 0 {
        b = 4;
    }
    if byte & 4 != 0 {
        b |= 2;
    }
    if byte & 8 != 0 {
        b |= 1;
    }
    if byte & 0x20 != 0 {
        b |= 8;
    }
    if b == 0 {
        b = BUCKET_SKIP;
    }
    b
}

// ── 纯色桶纹理族（FUN_6f703410/6f703460/6f0d1200 链；零桥钉值表） ──

/// 桶纹理色表 DAT_6fb6a558（8×u32；零桥字节钉定——通道序=原值直存，
/// 显示解释=设备端语义沿留）。
pub const BUCKET_COLOR_TABLE: [u32; 8] = [
    0x0000_0000, // 黑
    0x00ff_ffff, // 白
    0x00ff_0000,
    0x0000_ff00,
    0x0000_00ff,
    0x0040_4040,
    0x0080_8080,
    0x00c0_c0c0,
];

/// 桶纹理 α 表 DAT_6fa54518（4×u8；零桥字节钉定）。
pub const BUCKET_ALPHA_TABLE: [u8; 4] = [0x40, 0x80, 0xc0, 0xff];

/// 桶类越界（FUN_6f703410 门：桶<0x16 ∧ 类<4；越界=0 返回的承载面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BucketTextureError {
    bucket: u32,
    class: u8,
}

/// 纯色桶纹理填参（FUN_6f703460 填参面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BucketTextureSpec {
    /// 色 dword（DAT_6fb6a558[类]，原值直存）。
    pub color_dword: u32,
    /// α 字节（DAT_6fa54518[类]→对象 byte+3）。
    pub alpha_byte: u8,
    /// 纹理 flags（`(色&0xffffffc1)|1`——E-0046 [8]：filter 档
    /// 1=LINEAR+双轴 CLAMP+mip 链开）。
    pub flags: u32,
}

/// (桶,类)→纯色桶纹理填参（惰建语义：调用方持缓存；越界=None——
/// FUN_6f703410 门返 0 的结构化承载，不静默）。
pub fn bucket_texture_spec(bucket: u32, class: u8) -> Option<BucketTextureSpec> {
    if bucket >= BUCKET_SPECIAL_BASE + 4 || class >= 4 {
        return None;
    }
    let color = BUCKET_COLOR_TABLE[class as usize];
    Some(BucketTextureSpec {
        color_dword: color,
        alpha_byte: BUCKET_ALPHA_TABLE[class as usize],
        flags: (color & 0xffff_ffc1) | 1,
    })
}

// ── 角点纹理下标：钳制+重映射环 ──

/// 装载期钳制（E-0249 事实D FUN_6f733490）：`tileset_count ≤ nib → 0`。
pub fn clamp_texture_index(nib: u8, tileset_count: usize) -> u8 {
    if tileset_count <= nib as usize {
        0
    } else {
        nib & 0xf
    }
}

/// 重映射环索引越界（引擎读 slot 表 v<16 全域；表短于 16=调用方输入
/// 缺陷——结构化拒，不静默不猜）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemapTableError {
    index: usize,
    table_len: usize,
}

/// FUN_6f73d020 尾段重映射环逐项转录（E-0252 事实①1；raw p 全尸）。
///
/// `nibbles`=角点记录 entry+8 低 4 位域序列（高 4 位保留原值——引擎
/// `rec ^ ((rec ^ slot) & 0xf)` 同形）；`slot_table`=CTextureListUndoable
/// slot 表（i32，−1=未装载）；`texture_count`=ctx+0xf0 装载计数。
/// 分支序照抄：哨兵 0xf 跳过→slot==−1∧idx≥count→清低 4 位→slot==−1
/// ∧idx<count→原样→其余→低 4 位替换。
pub fn remap_corner_texture_nibbles(
    nibbles: &mut [u8],
    slot_table: &[i32],
    texture_count: usize,
) -> Result<(), RemapTableError> {
    for nib in nibbles.iter_mut() {
        let v = (*nib & 0xf) as usize;
        if v == 0xf {
            continue; // 哨兵：引擎跳过（remap 前置门）。
        }
        let Some(&slot) = slot_table.get(v) else {
            return Err(RemapTableError {
                index: v,
                table_len: slot_table.len(),
            });
        };
        if slot == -1 {
            if texture_count <= v {
                // 清低 4 位（raw `& 0xf0`）。
                *nib = *nib & 0xf0;
            }
            // idx<count：原样（raw 无写）。
        } else {
            // 低 4 位替换（raw XOR 形等价）。
            *nib = (*nib & 0xf0) | (slot as u8 & 0xf);
        }
    }
    Ok(())
}

// ── 默认采样 flags 公式（E-0252 事实③1） ──

/// 地图文理默认 flags 公式：`(Storm!406()&0xce)|0xe`。
///
/// `storm406_bits`=Storm!406 查询值的低字节承载（**Storm!406 语义=R-G4
/// 沿留**——值域调用方显式供给，本层不注入缺省值）。返回值经
/// [`crate::render::texture::sampler_semantics`] LUT 单源消费：
/// `&3=2`→min LINEAR_MIPMAP_NEAREST(0x2701)/mag LINEAR(0x2601)、
/// `&4|&8`→双轴 REPEAT(0x2901)、`&0x10=0`→mip 链开（E-0252 ③1 定谳形）。
pub fn terrain_default_flags(storm406_bits: u8) -> u8 {
    (storm406_bits & 0xce) | 0x0e
}

/// 地图文理默认采样器描述（E-0252 ③ 契约面——LUT 链单源薄封装；
/// wgpu 承载差异〔LINEAR_MIPMAP_NEAREST→(Linear,Nearest) 拆轴〕沿
/// texture::sampler_descriptor 既档注记）。
pub fn terrain_sampler_descriptor(storm406_bits: u8) -> wgpu::SamplerDescriptor<'static> {
    let sem = crate::render::texture::sampler_semantics(terrain_default_flags(storm406_bits));
    crate::render::texture::sampler_descriptor(&sem)
}

// ── 四角法线族+z 双线性（FUN_6f72c2f0 全尸转录） ──

/// FUN_6f72c2f0 入口容差门（±0.001；raw 字面）。
pub const BILINEAR_TOLERANCE: f32 = 0.001;
/// 法线回写 ε 门（FUN_6f714520：2.3841858e-07=2^-23）。
pub const NORMAL_EPSILON: f32 = 2.384_185_8e-07;

/// cell 内分数坐标容差门（raw：`(-0.001≤fx≤1.001) ∧ (-0.001≤fy≤1.001)`）。
pub fn bilinear_in_tolerance(fx: f32, fy: f32) -> bool {
    (-BILINEAR_TOLERANCE <= fx)
        && (fx <= 1.0 + BILINEAR_TOLERANCE)
        && (-BILINEAR_TOLERANCE <= fy)
        && (fy <= 1.0 + BILINEAR_TOLERANCE)
}

/// FUN_6f72c2f0 param_3==0 支（z 双线性）逐项转录。
///
/// `corners_z`=[c0,c1,c2,c3]（角偏移表 DAT_6fa583c4/d4 序=(0,0),(1,0),
/// (0,1),(1,1)）；`z_offset`=入参 z 偏移（`param_1[2]` 累加位）。
/// 门外=None（raw：整段 no-op）；权重=min 基 `(ci−min)·wi` 四项+min。
pub fn bilinear_corner_z(fx: f32, fy: f32, corners_z: &[f32; 4], z_offset: f32) -> Option<f32> {
    if !bilinear_in_tolerance(fx, fy) {
        return None;
    }
    let c0 = corners_z[0];
    let mut min = c0;
    if corners_z[1] < min {
        min = corners_z[1];
    }
    if corners_z[2] < min {
        min = corners_z[2];
    }
    if corners_z[3] < min {
        min = corners_z[3];
    }
    let (ox, oy) = (1.0 - fx, 1.0 - fy);
    Some(
        (c0 - min) * oy * ox
            + min
            + (corners_z[1] - min) * oy * fx
            + (corners_z[2] - min) * fy * ox
            + (corners_z[3] - min) * fy * fx
            + z_offset,
    )
}

/// FUN_6f72c2f0 param_3≠0 支（四角法线族）逐项转录。
///
/// `corners_n`=四角法线 [c0,c1,c2,c3]×(nx,ny,nz)（12 浮点列序=p5[0..11]）；
/// 权重（raw 项序）：c0=oy·ox、c1=oy·fx、c2=fy·ox、c3=fy·fx；归一化=
/// `1/sqrt(n·n)`（raw sqrt 精确形）。**输入=显式四角法线——角点法线的
/// 生成公式=R-G3 沿留，本层不生成**。门外=None。
pub fn corner_normal_family(fx: f32, fy: f32, corners_n: &[[f32; 3]; 4]) -> Option<[f32; 3]> {
    if !bilinear_in_tolerance(fx, fy) {
        return None;
    }
    let (ox, oy) = (1.0 - fx, 1.0 - fy);
    let nx = corners_n[3][0] * fy * fx
        + corners_n[2][0] * fy * ox
        + corners_n[1][0] * oy * fx
        + corners_n[0][0] * oy * ox;
    let ny = corners_n[3][1] * fy * fx
        + corners_n[2][1] * fy * ox
        + corners_n[1][1] * oy * fx
        + corners_n[0][1] * oy * ox;
    let nz = corners_n[3][2] * fy * fx
        + corners_n[2][2] * fy * ox
        + corners_n[1][2] * oy * fx
        + corners_n[0][2] * oy * ox;
    let inv = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt();
    Some([nx * inv, ny * inv, nz * inv])
}

// ── 法线消费门（FUN_6f714520 全尸转录） ──

/// 近角门（FUN_6f714520：|d|<4 或 |d−128|<4 双轴；128=cell 世界步长）。
pub fn near_corner_gate(dx: f32, dy: f32) -> bool {
    let gx = f32::min(dx.abs(), (dx - 128.0).abs());
    let gy = f32::min(dy.abs(), (dy - 128.0).abs());
    gx < 4.0 && gy < 4.0
}

/// ε 回写门（raw：`2.3841858e-07 ≤ |old−new|` 才回写）。
pub fn normal_writeback_changed(old_z: f32, new_z: f32) -> bool {
    NORMAL_EPSILON <= (old_z - new_z).abs()
}

// ── PTYP 顶点 wire format ──

/// PTYP=2 地形 geoset 顶点步长（24B：pos3f+三 dword——E-0249 事实E
/// FUN_6f7178d0 顶点 {C3Vector pos+角点 rec+0x10/14/18}）。
pub const GEOSPTYP2_VERTEX_STRIDE: usize = 24;

/// PTYP=2 顶点打包（LE：pos 12B+三 dword 12B；**绘制站=R-G2 沿留**——
/// wire format 消费面，非渲染声明）。
pub fn pack_geoset_vertex24(pos: [f32; 3], extra: [u32; 3]) -> [u8; 24] {
    let mut out = [0u8; 24];
    out[0..4].copy_from_slice(&pos[0].to_le_bytes());
    out[4..8].copy_from_slice(&pos[1].to_le_bytes());
    out[8..12].copy_from_slice(&pos[2].to_le_bytes());
    out[12..16].copy_from_slice(&extra[0].to_le_bytes());
    out[16..20].copy_from_slice(&extra[1].to_le_bytes());
    out[20..24].copy_from_slice(&extra[2].to_le_bytes());
    out
}

/// PTYP=3 交织顶点步长（0x24=36B——E-0252 事实②8 FUN_6f0f1a40 设备端
/// 解码形：glVertexPointer/glNormalPointer/glColorPointer/glTexCoordPointer
/// 同 stride）。
pub const PTYP3_VERTEX_STRIDE: usize = 0x24;
/// PTYP=3 域偏移（pos3f@0/normal3f@0xc/color u8×4@0x18/uv2f@0x1c）。
pub const PTYP3_OFF_NORMAL: usize = 0xc;
/// color 域偏移（u8×4，引擎序=BGRA；设备端洗牌见 [`shuffle_bgra_to_rgba`]）。
pub const PTYP3_OFF_COLOR: usize = 0x18;
/// uv 域偏移（2f）。
pub const PTYP3_OFF_UV: usize = 0x1c;
/// GL_NORMALIZE（E-0252 事实④3：FUN_6f0f1a40 glEnable 0xb57；契约常量锚）。
pub const GL_NORMALIZE: u32 = 0xb57;
/// GL_LIGHTING（E-0234 勘正常量锚；E-0106 光照域引用）。
pub const GL_LIGHTING: u32 = 0xb50;

/// PTYP=3 顶点打包（pos 3f+normal 3f+color 4B〔引擎序 BGRA 原样〕+uv 2f，
/// 36B LE）。
pub fn pack_ptyp3_vertex(
    pos: [f32; 3],
    normal: [f32; 3],
    color_bgra: [u8; 4],
    uv: [f32; 2],
) -> [u8; PTYP3_VERTEX_STRIDE] {
    let mut out = [0u8; PTYP3_VERTEX_STRIDE];
    out[0..4].copy_from_slice(&pos[0].to_le_bytes());
    out[4..8].copy_from_slice(&pos[1].to_le_bytes());
    out[8..12].copy_from_slice(&pos[2].to_le_bytes());
    out[PTYP3_OFF_NORMAL..PTYP3_OFF_NORMAL + 4].copy_from_slice(&normal[0].to_le_bytes());
    out[PTYP3_OFF_NORMAL + 4..PTYP3_OFF_NORMAL + 8].copy_from_slice(&normal[1].to_le_bytes());
    out[PTYP3_OFF_NORMAL + 8..PTYP3_OFF_NORMAL + 12].copy_from_slice(&normal[2].to_le_bytes());
    out[PTYP3_OFF_COLOR..PTYP3_OFF_COLOR + 4].copy_from_slice(&color_bgra);
    out[PTYP3_OFF_UV..PTYP3_OFF_UV + 4].copy_from_slice(&uv[0].to_le_bytes());
    out[PTYP3_OFF_UV + 4..PTYP3_OFF_UV + 8].copy_from_slice(&uv[1].to_le_bytes());
    out
}

/// BGRA→RGBA 字节洗牌（FUN_6f0f1a40 设备端 dword 洗牌承载；DAT_6fbc5f74
/// 计数域=引擎循环面沿留）。
pub fn shuffle_bgra_to_rgba(bgra: [u8; 4]) -> [u8; 4] {
    [bgra[2], bgra[1], bgra[0], bgra[3]]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FUN_6f7250b0 全支钉值（raw 体逐支）。
    #[test]
    fn bucket_dword_all_branches() {
        // bit7 → 桶 16（先于一切）。
        assert_eq!(bucket_of_coverage_byte(0x80, false), 0x10);
        assert_eq!(bucket_of_coverage_byte(0xff, true), 0x10);
        // 常规支位组合 {bit0→4,bit1→2,bit2→1,bit3→8}。
        assert_eq!(bucket_of_coverage_byte(0x00, false), BUCKET_SKIP);
        assert_eq!(bucket_of_coverage_byte(0x01, false), 4);
        assert_eq!(bucket_of_coverage_byte(0x02, false), 2);
        assert_eq!(bucket_of_coverage_byte(0x04, false), 1);
        assert_eq!(bucket_of_coverage_byte(0x08, false), 8);
        assert_eq!(bucket_of_coverage_byte(0x0f, false), 15);
        assert_eq!(bucket_of_coverage_byte(0x05, false), 5); // bit0+bit2
                                                             // 替代支：bit4 门 → 17/19（按 bit5）；bit5-only → 18；双清 → skip。
        assert_eq!(bucket_of_coverage_byte(0x10, true), 17); // bit4, ¬bit5
        assert_eq!(bucket_of_coverage_byte(0x30, true), 19); // bit4+bit5
        assert_eq!(bucket_of_coverage_byte(0x20, true), 18); // bit5 only
        assert_eq!(bucket_of_coverage_byte(0x00, true), BUCKET_SKIP);
        // 高位 5（bit5）在常规支不参与（位掩码只 0..3）。
        assert_eq!(bucket_of_coverage_byte(0x20, false), BUCKET_SKIP);
    }

    /// FUN_6f725150 全支钉值（raw 体逐支；替代支优先+常规位集不同）。
    #[test]
    fn bucket_dirty_all_branches() {
        // 替代支：bit6 门 → 17/19（按 bit7）；bit7-only → 18。
        assert_eq!(bucket_of_coverage_byte_dirty(0x40, true), 17);
        assert_eq!(bucket_of_coverage_byte_dirty(0xc0, true), 19);
        assert_eq!(bucket_of_coverage_byte_dirty(0x80, true), 18);
        // 常规支 {bit1→4,bit2→2,bit3→1,bit5→8}（bit0/bit4 不参与）。
        assert_eq!(bucket_of_coverage_byte_dirty(0x00, false), BUCKET_SKIP);
        assert_eq!(bucket_of_coverage_byte_dirty(0x02, false), 4);
        assert_eq!(bucket_of_coverage_byte_dirty(0x04, false), 2);
        assert_eq!(bucket_of_coverage_byte_dirty(0x08, false), 1);
        assert_eq!(bucket_of_coverage_byte_dirty(0x20, false), 8);
        assert_eq!(bucket_of_coverage_byte_dirty(0x01, false), BUCKET_SKIP);
        assert_eq!(bucket_of_coverage_byte_dirty(0x10, false), BUCKET_SKIP);
        // 非替代支下 bit7/bit6 落常规支不参与 → skip。
        assert_eq!(bucket_of_coverage_byte_dirty(0x80, false), BUCKET_SKIP);
    }

    /// 纯色桶纹理表钉值（零桥字节）+flags 公式+越界面。
    #[test]
    fn bucket_texture_tables_pinned() {
        let spec = bucket_texture_spec(0, 0).unwrap();
        assert_eq!(spec.color_dword, 0x0000_0000);
        assert_eq!(spec.alpha_byte, 0x40);
        assert_eq!(spec.flags, 0x0000_0001); // (0&0xffffffc1)|1
        let spec = bucket_texture_spec(3, 1).unwrap();
        assert_eq!(spec.color_dword, 0x00ff_ffff);
        assert_eq!(spec.alpha_byte, 0x80);
        assert_eq!(spec.flags, (0x00ff_ffff & 0xffff_ffc1) | 1);
        // 类 2：红 dword+α c0→flags c1 形（raw {0x41,0x81,0xc1,0xc1} 族）。
        let spec = bucket_texture_spec(16, 2).unwrap();
        assert_eq!(spec.color_dword, 0x00ff_0000);
        assert_eq!(spec.alpha_byte, 0xc0);
        assert_eq!(spec.flags & 3, 1, "filter 档 1=LINEAR");
        assert_eq!(spec.flags & 0xc, 0, "双轴 CLAMP");
        // 越界：桶≥0x14/类≥4 → None（FUN_6f703410 门返 0 承载）。
        assert_eq!(bucket_texture_spec(0x14, 0), None);
        assert_eq!(bucket_texture_spec(0, 4), None);
        // 桶 19（0x13）=界内特殊域末位。
        assert!(bucket_texture_spec(0x13, 3).is_some());
    }

    /// 重映射环全支钉值（raw 体逐支：哨兵/−1 双态/替换/高位保留）。
    #[test]
    fn remap_loop_all_branches() {
        // 表=[0,−1,2,−1,4,5,6,7,8,9,10,11,12,13,14,15]，count=4。
        let table: [i32; 16] = [0, -1, 2, -1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        let mut nibs = [0x00, 0x01, 0x02, 0x03, 0x0f, 0x04, 0x81, 0xf2];
        remap_corner_texture_nibbles(&mut nibs, &table, 4).unwrap();
        assert_eq!(nibs[0], 0x00, "slot=0 → 0");
        assert_eq!(nibs[1], 0x01, "slot=−1 ∧ idx1<count4 → 原样");
        assert_eq!(nibs[2], 0x02, "slot=2 → 2");
        assert_eq!(nibs[3], 0x03, "slot=−1 ∧ idx3<count4 → 原样（未清）");
        assert_eq!(nibs[4], 0x0f, "哨兵 0xf 跳过");
        assert_eq!(nibs[5], 0x04, "slot=4 → 4");
        assert_eq!(
            nibs[6], 0x81,
            "idx=1 slot=−1 ∧1<count → 原样（高位+低位不动）"
        );
        assert_eq!(nibs[7], 0xf2, "哨兵（低 4 位 0xf）跳过，高位原样");
        // idx≥count 的 −1 → 清低 4 位（v=3 落 table[3]=−1）。
        let mut nibs = [0x03, 0x33];
        remap_corner_texture_nibbles(&mut nibs, &table, 2).unwrap();
        assert_eq!(nibs[0], 0x00, "idx3≥count2 且 slot=−1 → 低 4 位清");
        assert_eq!(nibs[1], 0x30, "高位保留，低 4 位清");
        // 表短于 16 且 nibble 出表界：结构化拒（引擎读满 16 域）。
        let mut nibs = [0x02];
        assert_eq!(
            remap_corner_texture_nibbles(&mut nibs, &[-1], 1),
            Err(RemapTableError {
                index: 2,
                table_len: 1
            })
        );
    }

    /// 钳制（FUN_6f733490）钉值。
    #[test]
    fn clamp_pinned() {
        assert_eq!(clamp_texture_index(5, 6), 5);
        assert_eq!(clamp_texture_index(6, 6), 0, "count≤nib → 0");
        assert_eq!(clamp_texture_index(15, 6), 0);
        assert_eq!(clamp_texture_index(0xf | 0x20, 6), 0, "只钳低 4 位域值");
    }

    /// 采样 flags 公式+LUT 链钉值（E-0252 ③1：0x0e→min LUT[2]/mag LUT[2]/
    /// 双轴 REPEAT/mip 开）。
    #[test]
    fn default_flags_and_sampler_contract() {
        assert_eq!(terrain_default_flags(0), 0x0e);
        assert_eq!(terrain_default_flags(0xff), 0xce | 0xe);
        // Storm!406 高位经 &0xce 面只保留 bit6/7（承载注记）。
        assert_eq!(terrain_default_flags(0x80), 0x8e);
        let sem = crate::render::texture::sampler_semantics(terrain_default_flags(0));
        assert_eq!(sem.min, crate::render::texture::FilterChoice::MipmapNearest);
        assert_eq!(sem.mag, crate::render::texture::FilterChoice::Linear);
        assert_eq!(sem.wrap_s, crate::render::texture::WrapChoice::Repeat);
        assert_eq!(sem.wrap_t, crate::render::texture::WrapChoice::Repeat);
        assert!(!sem.single_layer, "&0x10=0 → mip 链开");
        let d = terrain_sampler_descriptor(0);
        assert_eq!(d.min_filter, wgpu::FilterMode::Linear);
        assert_eq!(d.mag_filter, wgpu::FilterMode::Linear);
        assert_eq!(d.mipmap_filter, wgpu::MipmapFilterMode::Nearest);
        assert_eq!(d.address_mode_u, wgpu::AddressMode::Repeat);
        assert_eq!(d.address_mode_v, wgpu::AddressMode::Repeat);
    }

    /// 四角法线族+z 双线性钉值（raw 项序+权重对合）。
    #[test]
    fn bilinear_and_normal_family_pinned() {
        // z 双线性：四角 [10,20,30,40]，fx=0,fy=0 → c0；fx=1,fy=0 → c1。
        let cz = [10.0, 20.0, 30.0, 40.0];
        assert_eq!(bilinear_corner_z(0.0, 0.0, &cz, 2.0), Some(12.0));
        assert_eq!(bilinear_corner_z(1.0, 0.0, &cz, 0.0), Some(20.0));
        assert_eq!(bilinear_corner_z(0.0, 1.0, &cz, 0.0), Some(30.0));
        assert_eq!(bilinear_corner_z(1.0, 1.0, &cz, 0.0), Some(40.0));
        assert_eq!(bilinear_corner_z(0.5, 0.5, &cz, 0.0), Some(25.0));
        // 容差门：±0.001 界内通过、界外 None。
        assert!(bilinear_corner_z(0.0009, 0.0, &cz, 0.0).is_some());
        assert_eq!(bilinear_corner_z(1.0011, 0.0, &cz, 0.0), None);
        // 法线族：四角同向 → 单位化恒等；不同向 → 权重混合+单位长。
        let up = [[0.0, 0.0, 1.0]; 4];
        assert_eq!(corner_normal_family(0.5, 0.5, &up), Some([0.0, 0.0, 1.0]));
        let mixed = [
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
        ];
        let n = corner_normal_family(0.25, 0.25, &mixed).unwrap();
        // 权重 c0=oy·ox=0.75·0.75=0.5625 → n=(0.5625,0,0)/0.5625=(1,0,0)。
        assert!((n[0] - 1.0).abs() < 1e-6);
        let n = corner_normal_family(0.0, 0.0, &mixed).unwrap();
        assert_eq!(n, [1.0, 0.0, 0.0]);
        // 容差门同形。
        assert_eq!(corner_normal_family(2.0, 0.0, &up), None);
    }

    /// 近角门+ε 回写门钉值（FUN_6f714520 raw 形）。
    #[test]
    fn normal_gates_pinned() {
        assert!(near_corner_gate(0.0, 128.0));
        assert!(near_corner_gate(3.9, 124.2));
        assert!(!near_corner_gate(4.0, 0.0), "<4 开区间（raw fVar5<4.0）");
        assert!(!near_corner_gate(0.0, 64.0));
        assert!(normal_writeback_changed(1.0, 1.0 + NORMAL_EPSILON));
        assert!(!normal_writeback_changed(1.0, 1.0 + NORMAL_EPSILON * 0.5));
        assert_eq!(NORMAL_EPSILON, 2.384_185_8e-07);
    }

    /// PTYP wire format 钉值（24B/36B 布局+洗牌）。
    #[test]
    fn ptyp_wire_formats_pinned() {
        let v = pack_geoset_vertex24([1.5, -2.5, 3.5], [0x11, 0x22, 0x33]);
        assert_eq!(v.len(), GEOSPTYP2_VERTEX_STRIDE);
        assert_eq!(&v[0..4], &1.5f32.to_le_bytes());
        assert_eq!(&v[12..16], &0x11u32.to_le_bytes());
        assert_eq!(&v[20..24], &0x33u32.to_le_bytes());
        let v = pack_ptyp3_vertex(
            [1.0, 2.0, 3.0],
            [0.0, 1.0, 0.0],
            [0x11, 0x22, 0x33, 0x44],
            [0.25, 0.75],
        );
        assert_eq!(v.len(), PTYP3_VERTEX_STRIDE);
        assert_eq!(PTYP3_VERTEX_STRIDE, 0x24);
        assert_eq!(
            &v[PTYP3_OFF_COLOR..PTYP3_OFF_COLOR + 4],
            &[0x11, 0x22, 0x33, 0x44]
        );
        assert_eq!(&v[PTYP3_OFF_UV..PTYP3_OFF_UV + 4], &0.25f32.to_le_bytes());
        assert_eq!(
            shuffle_bgra_to_rgba([0x11, 0x22, 0x33, 0x44]),
            [0x33, 0x22, 0x11, 0x44]
        );
        // 契约常量锚（E-0252 ④3/E-0234）。
        assert_eq!(GL_NORMALIZE, 0xb57);
        assert_eq!(GL_LIGHTING, 0xb50);
    }
}
