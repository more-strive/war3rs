//! 几何集、材质及其动画记录与分节解析。

use super::reader::{f32_at, read_vec3, u32_at};
use super::tracks::read_key_track;
use super::{layer_tracks, KeyTrackF32, MdlxError};

// ─────────────────────────
// 刀2：GEOS/MTLS/CAMS 全链转录（E-0235 补录 q..u 消费；主菜单场景首点灯前置）
// ─────────────────────────

/// 几何集（GEOS 内块族转录：FUN_6f82dc70→6f82de30 子块表→五读体+
/// FUN_6f82bd00 组段+FUN_6f82be60 UVAS；真档 MainMenu3d.mdx 33 集精确耗尽验证）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Geoset {
    /// VRTX：顶点位置（n×vec3）。
    pub positions: Vec<[f32; 3]>,
    /// NRMS：法线（n×vec3；与顶点等长）。
    pub normals: Vec<[f32; 3]>,
    /// PTYP：图元类型表（FUN_6f0f1370 提交站 case 0..5 消费面）。
    pub primitive_types: Vec<u32>,
    /// PCNT：每组索引数。
    pub primitive_counts: Vec<u32>,
    /// PVTX：面索引（u16；FUN_6f828d40 族 a980=×2 读体）。
    pub indices: Vec<u16>,
    /// GNDX：每顶点矩阵（骨）索引 u8（FUN_6f0f1370 蒙皮站字节消费实证）。
    pub matrix_indices: Vec<u8>,
    /// MTGC 数组（GEOS 定序表记录容器 +0x70，引擎标签 "group matrix counts"）。
    /// **归属勘正（2026-11-26 w44④ 对账）**：`FUN_6f749c10` 的组环**不读**本数组
    /// （其 `+0x58` 读的是 PCNT@+0x50——定序表字节钉 `e0300-w44d-static-pins-probe.py`；
    /// 原注「FUN_6f749c10 doc+0x58 ×4 步读」作废）。下述切片规则系本 crate 的
    /// 组链模型（E-0235 组链刀），非 FUN_6f749c10 语义。
    pub matrix_group_counts: Vec<u32>,
    /// MATS 数组（GEOS 定序表记录容器 +0x80，引擎标签 "matrices"；字段旧名
    /// `material_slots` 系误读勘正）。本 crate 组链模型：组 i 员=
    /// `matrix_nodes[off..off+matrix_group_counts[i]]`，运行偏移逐组累加；
    /// `FUN_6f749c10` 的 `+0x68` 读的是 PVTX@+0x60（同上归属勘正）。
    pub matrix_nodes: Vec<u32>,
    /// 尾直读段（FUN_6f82dc70 体：u32×3+f32+vec3×2）。**首 u32=材质索引**
    /// （写域 +0x90；三源定谳：消费体 FUN_6f749c10 `geoset[+0x90]×0xa4+
    /// 材质数组`+ROC 档 33 集 {0..30}<31 材质+_exp 档 18 集全<14——
    /// E-0235 刀3 定谳；早前「≠materialId 证伪」系快查脚本漏跳 MATS 载荷
    /// 的勘误在案）。
    pub tail: ([u32; 3], f32, [f32; 3], [f32; 3]),
    /// 组范围段（FUN_6f82bd00：`[count][n×(f32,vec3,vec3)]`，文件序 f32 在前；
    /// 存入记录 +0xb8 数组，内存布局 {+0 vec3,+0xc vec3,+0x18 f32}——2026-11-26
    /// w44④ 对账回读：E-0300 增补七 S 节「VRTX 0x1c/顶点交织」读法与之不符，
    /// 勘正候选归 E-0300 归属窗）。
    pub group_extents: Vec<(f32, [f32; 3], [f32; 3])>,
    /// UVAS：每集 UV（f32×2/顶点；FUN_6f8aeb40 读体+真档 3024=378×8 定宽）。
    pub uv_sets: Vec<Vec<[f32; 2]>>,
}

impl Geoset {
    /// 材质索引（尾首 u32；三源定谳见 `tail` 注记）。
    pub fn material_index(&self) -> u32 {
        self.tail.0[0]
    }

    /// 矩阵组切片族（**本 crate 组链模型**：组 i 员=
    /// `matrix_nodes[off..off+matrix_group_counts[i]]`，偏移逐组累加——
    /// 2026-11-26 w44④ 对账勘正：非 `FUN_6f749c10` 语义，其组环读 PTYP/PCNT/
    /// PVTX，见 `matrix_group_counts` 字段注）。
    /// `sum(MTGC) != MATS 数`＝表失配（语料三模型 54 集全等；失配=调用方
    /// 结构化拒绝面）。
    pub fn matrix_groups(&self) -> Option<Vec<&[u32]>> {
        let mut off = 0usize;
        let mut groups = Vec::with_capacity(self.matrix_group_counts.len());
        for &size in &self.matrix_group_counts {
            let size = size as usize;
            let end = off.checked_add(size)?;
            let slice = self.matrix_nodes.get(off..end)?;
            groups.push(slice);
            off = end;
        }
        if off != self.matrix_nodes.len() {
            return None;
        }
        Some(groups)
    }
}

/// 整数族键（KMTF 翻页轨帧）：`{time u32, 值 u32}`——值＝TEXS 纹理号的位型承载
/// （文件 dim1 键轨模板；E-0303 第 56 轮事实⑯、第 61 轮事实㉗）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlipbookKey {
    pub time: u32,
    pub value: u32,
}

/// KMTF 层纹理翻页轨（E-0303 第 61 轮落码契约 10）：引擎记录构造体把文件线型恒置 0
/// （`FUN_6f780a70@0x6f780aaa`）、整数插值体是 `ret 0x10` 空桩（事实㉙）⇒ 线型不进记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlipbookTrack {
    /// 0xffffffff=非全局序列；否则 GLBS 下标（消费语义见 `render::layer_anim`）。
    pub global_seq_id: u32,
    pub keys: Vec<FlipbookKey>,
}

/// 材质层（FUN_6f828c60 体转录：incl+6 字段＋子块族〔KMTF 翻页轨与 KMTA 层 alpha 轨经
/// `layer_tracks` 解析；其余子块跳段〕）。
///
/// 文件序→内存偏移（2026-11-26 w44④ 对账回读，raw e235r/e235q；`FUN_6f828c60`
/// 顺序读流）：`[incl][→+0x00][→+0x04][→+0x08 纹理下标][→+0x24]
/// [→+0x28 UV 集 id][→+0x44 f32]`，定长 0x1C 后＝`[KMTF][count][lineType]
/// [globalSeqId]`＋`{time, u32 纹理号}`×count（E-0303 第 61 轮事实㉝；真档字节
/// 核对＝`ocean_h` 30 键）。**字段语义（E-0303 事实㉕㊲㊹，2026-11-28 M2 刀②定读）**：
/// 层 `+0x24`＝**纹理动画号**（0xffffffff＝无；装载期 `FUN_6f13ca00@0x6f13caf0`
/// 写进趟记录 `+0xc`，层标签体 `FUN_6f13c270` 据此定标签 10／12）、层 `+0x28`＝
/// **UV 集 id**（`@0x6f13cb3d` 写进趟记录 `+0x14`，旗标 bit1 时取 −1；
/// `FUN_6f749c10` asm 0x6f749efd 亦读层 +0x28 选 `UVAS` 集）。旧名 `uv_slot`／
/// `alpha_u32` 系刀2 字段错位；为不扰动既有字面量构造点，字段名保持，正读法经
/// [`MaterialLayer::uv_set_id`]／[`MaterialLayer::tex_anim_id`] 取。
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialLayer {
    pub filter_mode: u32,
    pub shading_flags: u32,
    /// TEXS 贴图下标（层 +0x08）。
    pub texture_id: u32,
    /// 层 +0x24 域＝纹理动画号（文件第 4 u32；旧名 `uv_slot`——**不是** UV 集 id，
    /// 正读法见 [`Self::tex_anim_id`]）。
    pub uv_slot: u32,
    /// 层 +0x28 域＝UV 集 id（文件第 5 u32；旧名 `alpha_u32`——正读法见
    /// [`Self::uv_set_id`]）。
    pub alpha_u32: u32,
    pub alpha_f32: f32,
    /// KMTF 层纹理翻页轨（层 +0xc 轨；E-0303 契约 10）。None＝层无 KMTF 子块。
    pub flipbook: Option<FlipbookTrack>,
    /// KMTA 层 alpha 键轨（层 +0x2c 轨；E-0303 契约 8 解析侧——与 KGAO 同读体的
    /// dim1 标量轨，线型 0..3 同通用轨，线型>1 带切线）。None＝层无 KMTA 子块。
    pub alpha_track: Option<KeyTrackF32>,
}

impl MaterialLayer {
    /// 层 +0x28＝UV 集 id（`FUN_6f749c10` asm 0x6f749efd–0x6f749f23 据此取
    /// `UVAS[集]` 逐顶点 UV；E-0303 事实㊲：装载期同值写进趟记录 `+0x14`）。
    pub fn uv_set_id(&self) -> u32 {
        self.alpha_u32
    }

    /// 层 +0x24＝纹理动画号（0xffffffff＝无；E-0303 事实㉕㊲㊹——模型 TXAN 表下标）。
    pub fn tex_anim_id(&self) -> u32 {
        self.uv_slot
    }

    /// 层 +0x24 域原值（＝[`Self::tex_anim_id`]；保留旧访问器名）。
    pub fn field_24(&self) -> u32 {
        self.uv_slot
    }
}

/// 材质（FUN_6f828d40 体：incl+2 字段+LYRS{count,n×层}；层内非键轨块跳段）。
#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    pub priority: u32,
    pub flags1: u32,
    pub layers: Vec<MaterialLayer>,
}

/// 几何集动画（GEOA：FUN_6f82dd50 节体+FUN_6f82bd70 读体——**无 gen 核**：
/// `[incl][alpha f32][flags u32][color vec3][geosetId u32]`+KGAC（dim3
/// 色，FUN_6f82ab80=与 KLAC 同读体）/KGAO（dim1 alpha，FUN_6f826dc0=与
/// KCVS/KLAV 同读体）子块族。原版对键轨读体返 0 调用点不检（无逐键错误
/// 串）——本面按结构化错误等价承载（有效档行为恒等）。
#[derive(Debug, Clone, PartialEq)]
pub struct GeosetAnimation {
    pub alpha: f32,
    pub flags: u32,
    /// 静态色（真档字节定标带：0.505882=129/255 等——模式注记非断言）。
    pub color: [f32; 3],
    /// 关联几何集下标（真档 5..32<33 全落界内）。
    pub geoset_id: u32,
    /// KGAC 色键轨（dim3）。
    pub color_track: Option<KeyTrackF32>,
    /// KGAO alpha 键轨（dim1）。
    pub alpha_track: Option<KeyTrackF32>,
}

/// 纹理动画（TXAN：FUN_6f82a1c0——**无 gen 核**：`[incl u32]`+KTAR
/// 「rotkeys of texanim」（dim4，FUN_6f81bb20）/KTAS「scalekeys」（dim3，
/// FUN_6f81bc30）/KTAT「transkeys」（dim3，FUN_6f81bd40）子块族+未知
/// 跳段；0x48 槽步、非节点域〔无 id 表注册〕；越界「TexAnim」）。
#[derive(Debug, Clone, PartialEq)]
pub struct TextureAnimation {
    pub rotation: Option<KeyTrackF32>,
    pub scale: Option<KeyTrackF32>,
    pub translation: Option<KeyTrackF32>,
}

// ─────────────────────────
// GEOS/MTLS/CAMS 节解析（局部游标；线格式=真档精确耗尽验证形）
// ─────────────────────────

pub(super) fn parse_geosets(section: &[u8], out: &mut Vec<Geoset>) -> Result<(), MdlxError> {
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        if p + 4 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let incl = u32_at(section, p) as usize;
        let gs_end = p + incl;
        if gs_end > len {
            return Err(MdlxError::SectionLengthOverrun {
                tag: u32::from_le_bytes(*b"GEOS"),
                offset: p,
                length: incl as u32,
            });
        }
        p += 4;
        let mut gs = Geoset::default();
        while p + 8 <= gs_end {
            let tag = &section[p..p + 4];
            let count = u32_at(section, p + 4) as usize;
            p += 8;
            match tag {
                b"VRTX" => {
                    for _ in 0..count {
                        gs.positions.push(read_vec3(section, &mut p)?);
                    }
                }
                b"NRMS" => {
                    for _ in 0..count {
                        gs.normals.push(read_vec3(section, &mut p)?);
                    }
                }
                b"PTYP" => {
                    for _ in 0..count {
                        gs.primitive_types.push(u32_at(section, p));
                        p += 4;
                    }
                }
                b"PCNT" => {
                    for _ in 0..count {
                        gs.primitive_counts.push(u32_at(section, p));
                        p += 4;
                    }
                }
                b"PVTX" => {
                    for _ in 0..count {
                        gs.indices
                            .push(u16::from_le_bytes([section[p], section[p + 1]]));
                        p += 2;
                    }
                }
                b"GNDX" => {
                    for _ in 0..count {
                        gs.matrix_indices.push(section[p]);
                        p += 1;
                    }
                }
                b"MTGC" => {
                    for _ in 0..count {
                        gs.matrix_group_counts.push(u32_at(section, p));
                        p += 4;
                    }
                }
                // MATS 后跟尾直读段+组范围段（FUN_6f82dc70/bd00 体序）。
                b"MATS" => {
                    for _ in 0..count {
                        gs.matrix_nodes.push(u32_at(section, p));
                        p += 4;
                    }
                    let a = [
                        u32_at(section, p),
                        u32_at(section, p + 4),
                        u32_at(section, p + 8),
                    ];
                    let f = f32_at(section, p + 12);
                    p += 16;
                    let bmin = read_vec3(section, &mut p)?;
                    let bmax = read_vec3(section, &mut p)?;
                    gs.tail = (a, f, bmin, bmax);
                    let m = u32_at(section, p) as usize;
                    p += 4;
                    for _ in 0..m {
                        let gf = f32_at(section, p);
                        p += 4;
                        let gmin = read_vec3(section, &mut p)?;
                        let gmax = read_vec3(section, &mut p)?;
                        gs.group_extents.push((gf, gmin, gmax));
                    }
                }
                b"UVAS" => {
                    for _ in 0..count {
                        if &section[p..p + 4] != b"UVBS" {
                            return Err(MdlxError::Truncated { offset: p });
                        }
                        let n = u32_at(section, p + 4) as usize;
                        p += 8;
                        let mut set = Vec::with_capacity(n);
                        for _ in 0..n {
                            set.push([f32_at(section, p), f32_at(section, p + 4)]);
                            p += 8;
                        }
                        gs.uv_sets.push(set);
                    }
                }
                // GNAM 等未知内块：计数字段按字节长跳段（语料无出现；
                // FUN_6f81e7f0 跳段原语同义）。
                _ => p += count,
            }
        }
        p = gs_end;
        out.push(gs);
    }
    Ok(())
}

pub(super) fn parse_materials(section: &[u8], out: &mut Vec<Material>) -> Result<(), MdlxError> {
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let incl = u32_at(section, p) as usize;
        let m_end = p + incl;
        if m_end > len {
            return Err(MdlxError::SectionLengthOverrun {
                tag: u32::from_le_bytes(*b"MTLS"),
                offset: p,
                length: incl as u32,
            });
        }
        p += 4;
        let priority = u32_at(section, p);
        let flags1 = u32_at(section, p + 4);
        p += 8;
        let mut mat = Material {
            priority,
            flags1,
            layers: Vec::new(),
        };
        while p + 8 <= m_end {
            let tag = &section[p..p + 4];
            let count = u32_at(section, p + 4) as usize;
            p += 8;
            if tag == b"LAYS" {
                for _ in 0..count {
                    let lincl = u32_at(section, p) as usize;
                    let (flipbook, alpha_track) = layer_tracks::parse_tracks(section, p, lincl)?;
                    let layer = MaterialLayer {
                        filter_mode: u32_at(section, p + 4),
                        shading_flags: u32_at(section, p + 8),
                        texture_id: u32_at(section, p + 12),
                        uv_slot: u32_at(section, p + 16),
                        alpha_u32: u32_at(section, p + 20),
                        alpha_f32: f32_at(section, p + 24),
                        flipbook,
                        alpha_track,
                    };
                    mat.layers.push(layer);
                    p += lincl;
                }
            } else {
                p += count;
            }
        }
        p = m_end;
        out.push(mat);
    }
    Ok(())
}

/// GEOA 节（FUN_6f82dd50/6f82bd70 转录：`[incl][alpha][flags][color]
/// [geosetId]`+KGAC/KGAO 子块族；消费越 incl=「GeosetAnim keys」面）。
pub(super) fn parse_geoset_animations(
    section: &[u8],
    out: &mut Vec<GeosetAnimation>,
) -> Result<(), MdlxError> {
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let incl = u32_at(section, p) as usize;
        let rec_start = p;
        p += 4;
        let mut consumed = 4usize;
        if p + 24 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let alpha = f32_at(section, p);
        let flags = u32_at(section, p + 4);
        let color = [
            f32_at(section, p + 8),
            f32_at(section, p + 12),
            f32_at(section, p + 16),
        ];
        let geoset_id = u32_at(section, p + 20);
        p += 24;
        consumed += 24;
        let mut anim = GeosetAnimation {
            alpha,
            flags,
            color,
            geoset_id,
            color_track: None,
            alpha_track: None,
        };
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            match subtag {
                // KGAC（色 dim3）。
                0x4341_474b => {
                    anim.color_track =
                        Some(read_key_track(section, &mut p, &mut consumed, 3, subtag)?)
                }
                // KGAO（alpha dim1）。
                0x4f41_474b => {
                    anim.alpha_track =
                        Some(read_key_track(section, &mut p, &mut consumed, 1, subtag)?)
                }
                // 未知子块跳段（FUN_6f81e7f0 钳制跳段同义）。
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    consumed += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                    consumed += skip;
                }
            }
            if consumed > incl {
                return Err(MdlxError::GenObjectKeysOverrun {
                    tag: u32::from_le_bytes(*b"GEOA"),
                    offset: p,
                });
            }
        }
        out.push(anim);
        p = rec_start + consumed;
    }
    Ok(())
}

/// TXAN 节（FUN_6f82a1c0 转录：`[incl]`+KTAR/KTAS/KTAT 子块族；无 gen 核）。
pub(super) fn parse_texture_animations(
    section: &[u8],
    out: &mut Vec<TextureAnimation>,
) -> Result<(), MdlxError> {
    let tag = u32::from_le_bytes(*b"TXAN");
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let incl = u32_at(section, p) as usize;
        let rec_start = p;
        p += 4;
        let mut consumed = 4usize;
        let mut anim = TextureAnimation {
            rotation: None,
            scale: None,
            translation: None,
        };
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            let (dim, field): (usize, &mut Option<KeyTrackF32>) = match subtag {
                0x5241_544b => (4, &mut anim.rotation),    // KTAR
                0x5341_544b => (3, &mut anim.scale),       // KTAS
                0x5441_544b => (3, &mut anim.translation), // KTAT
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    consumed += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                    consumed += skip;
                    if consumed > incl {
                        return Err(MdlxError::GenObjectKeysOverrun { tag, offset: p });
                    }
                    continue;
                }
            };
            *field = Some(read_key_track(section, &mut p, &mut consumed, dim, subtag)?);
            if consumed > incl {
                return Err(MdlxError::GenObjectKeysOverrun { tag, offset: p });
            }
        }
        out.push(anim);
        p = rec_start + consumed;
    }
    Ok(())
}
