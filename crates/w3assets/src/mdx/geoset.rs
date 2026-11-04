//! GEOS：网格几何（顶点 / 法线 / 三角形 / UV / 材质绑定）。
//!
//! 载荷是**自描述**的：`[u32 size][VRTX][u32 n][n×f32×3] …`，`size` **含自身 4 字节**，
//! 一个 GEOS chunk 里可以并列多个 geoset（战3 的单位普遍是身体/武器/盾牌各一个）。
//! 这条语义是实测定的：按「size 不含自身」走，第一个 geoset 结束后正好错开 4 字节，
//! 读到的是顶点坐标当成 size（Footman 的 5 个 geoset 会读成 17335 → 越界）。
//!
//! 块序对 v800 固定：VRTX / NRMS / PTYP / PCNT / PVTX / GNDX / MTGC / MATS，
//! 之后是一段**无 tag** 的固定尾部（materialId / selectionGroup / selectionFlags /
//! 包围球 / 包围盒 / 逐序列包围盒），再后面又是 tagged 块（UVAS / UVBS，v900 还有
//! TANG / SKIN）。本模块读到未知块就停——节点骨骼、切线不是 R1 要的东西，
//! 但必须停在块边界上，不能因此判死整份模型。

use w3formats::{FormatError, Reader, Result};

/// 单项数组的上限（防损坏文件的天量分配）
const MAX_ITEMS: usize = 1_000_000;
/// 逐序列包围盒：min[3] + max[3] + radius
const ANIM_BOUNDS: usize = 28;
/// 固定尾部：materialId + selectionGroup + selectionFlags + radius + min[3] + max[3]
const FIXED_TAIL: usize = 40;
/// UVBS 每个顶点的字节数（两个 f32）
const UV_STRIDE: usize = 8;

/// 一个 geoset：一次 draw call 的几何体，绑定到一条材质
#[derive(Debug, Clone, PartialEq)]
pub struct Geoset {
    pub vertices: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// 面类型分组（4 = 三角形）
    pub face_type_groups: Vec<u32>,
    /// 每组的面数
    pub face_groups: Vec<u32>,
    /// 三角形索引（每 3 个一个面）
    pub faces: Vec<u16>,
    /// 每个顶点属于哪个矩阵组（骨骼蒙皮用，R2 才消费）
    pub vertex_groups: Vec<u8>,
    /// 每个矩阵组包含几个矩阵
    pub matrix_groups: Vec<u32>,
    /// 矩阵组里的节点索引（对应 PIVT 顺序）
    pub matrix_indices: Vec<u32>,
    /// 绑定的材质下标（对应 MTLS 顺序）
    pub material_id: u32,
    pub selection_group: u32,
    pub selection_flags: u32,
    pub bounds_radius: f32,
    pub min_extent: [f32; 3],
    pub max_extent: [f32; 3],
    /// 第一套 UV（多套时只留第一套：战3 主材质都用 0 号）
    pub uvs: Vec<[f32; 2]>,
    /// 本 geoset 解析完后没吃掉的字节数（正常 0；v900+ 的 TANG/SKIN 会留在这里）
    pub trailing: usize,
}

impl Geoset {
    /// 三角形数（按 face_type 4 计）
    pub fn triangle_count(&self) -> usize {
        self.faces.len() / 3
    }

    /// 顶点包围盒（静态出图用它取景，不依赖 MDX 自带的包围球）
    pub fn bounds(&self) -> Option<([f32; 3], [f32; 3])> {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for v in &self.vertices {
            for i in 0..3 {
                lo[i] = lo[i].min(v[i]);
                hi[i] = hi[i].max(v[i]);
            }
        }
        (lo[0] <= hi[0]).then_some((lo, hi))
    }
}

/// 解 GEOS 载荷（可能含多个 geoset）
pub fn parse(payload: &[u8]) -> Result<Vec<Geoset>> {
    let mut r = Reader::new(payload);
    let mut out = Vec::new();
    while r.remaining() > 0 {
        let start = r.pos();
        let size = r.u32()? as usize;
        // size 含自身：至少 4 字节，且不能越过本 chunk
        if size < 4 || size - 4 > r.remaining() {
            return Err(FormatError::Invalid(format!(
                "GEOS 第 {} 个网格：size {size} 越界（剩余 {}）",
                out.len() + 1,
                r.remaining() + 4
            )));
        }
        let body = r.take(size - 4)?;
        out.push(one(body).map_err(|e| {
            FormatError::Invalid(format!(
                "GEOS 第 {} 个网格（@{start:#x}）：{e}",
                out.len() + 1
            ))
        })?);
    }
    Ok(out)
}

fn one(body: &[u8]) -> Result<Geoset> {
    let mut r = Reader::new(body);

    let vertices = f32x3_block(&mut r, b"VRTX", "顶点")?;
    let normals = f32x3_block(&mut r, b"NRMS", "法线")?;
    let face_type_groups = u32_block(&mut r, b"PTYP", "面类型组")?;
    let face_groups = u32_block(&mut r, b"PCNT", "面数组")?;
    let (faces_bytes, face_count) = block(&mut r, b"PVTX", 2, "面索引")?;
    let mut faces = Vec::with_capacity(face_count);
    let mut fr = Reader::new(faces_bytes);
    for _ in 0..face_count {
        faces.push(fr.u16()?);
    }
    let (groups_bytes, _) = block(&mut r, b"GNDX", 1, "顶点组")?;
    let vertex_groups = groups_bytes.to_vec();
    let matrix_groups = u32_block(&mut r, b"MTGC", "矩阵组")?;
    let matrix_indices = u32_block(&mut r, b"MATS", "矩阵索引")?;

    // 固定尾部
    let tail = r.take(FIXED_TAIL)?;
    let mut tr = Reader::new(tail);
    let material_id = tr.u32()?;
    let selection_group = tr.u32()?;
    let selection_flags = tr.u32()?;
    let bounds_radius = tr.f32()?;
    let min_extent = tr.f32x3()?;
    let max_extent = tr.f32x3()?;
    let anim_count = r.count("逐序列包围盒", MAX_ITEMS)?;
    r.take(anim_count * ANIM_BOUNDS)?;

    // 后置 tagged 块：UVAS（UV 套数）/ UVBS（UV 坐标），其余（TANG/SKIN）不消费
    let mut uvs = Vec::new();
    let mut trailing = 0;
    while r.remaining() >= 8 {
        let tag = r.fourcc()?;
        let n = r.u32()? as usize;
        if n > MAX_ITEMS {
            return Err(FormatError::Invalid(format!(
                "后置块 {} 数量非法 {n}（剩余 {}）",
                String::from_utf8_lossy(&tag),
                r.remaining()
            )));
        }
        match &tag {
            // UVAS 只声明"有几套 UV"，**没有载荷**：数据全在紧随其后的 UVBS 里。
            // 按"有一份 u32 数组"去跳会正好错开 4 字节（实测 Footman 踩过）。
            b"UVAS" => {}
            b"UVBS" => {
                let bytes = r.take(n.checked_mul(UV_STRIDE).ok_or_else(overflow)?)?;
                if uvs.is_empty() {
                    let mut ur = Reader::new(bytes);
                    uvs = Vec::with_capacity(n);
                    for _ in 0..n {
                        uvs.push([ur.f32()?, ur.f32()?]);
                    }
                }
            }
            _ => {
                // 未知块（v900 的 TANG/SKIN…）：退回块头，记档后收工
                trailing = r.remaining() + 8;
                break;
            }
        }
    }

    finish(Geoset {
        vertices,
        normals,
        face_type_groups,
        face_groups,
        faces,
        vertex_groups,
        matrix_groups,
        matrix_indices,
        material_id,
        selection_group,
        selection_flags,
        bounds_radius,
        min_extent,
        max_extent,
        uvs,
        trailing,
    })
}

/// 收尾自检：索引规模必须自洽，否则画出来是乱刺
fn finish(g: Geoset) -> Result<Geoset> {
    if g.vertex_groups.len() != g.vertices.len() {
        return Err(FormatError::Invalid(format!(
            "顶点组 {} 个，与顶点 {} 个不等",
            g.vertex_groups.len(),
            g.vertices.len()
        )));
    }
    // 面组按**索引个数**计（不是三角面个数）：Footman 首网格 PCNT=864 而 PVTX 也是 864。
    // 先按"三角面"校验会得到 864*3 != 864 的假故障。
    let indices_expected: usize = g.face_groups.iter().map(|n| *n as usize).sum();
    if indices_expected != g.faces.len() {
        return Err(FormatError::Invalid(format!(
            "面组声明 {indices_expected} 个索引，实际 {} 个",
            g.faces.len()
        )));
    }
    let mats_expected: usize = g.matrix_groups.iter().map(|n| *n as usize).sum();
    if mats_expected != g.matrix_indices.len() {
        return Err(FormatError::Invalid(format!(
            "矩阵组声明 {mats_expected} 个矩阵，索引却有 {} 个",
            g.matrix_indices.len()
        )));
    }
    Ok(g)
}

fn overflow() -> FormatError {
    FormatError::Invalid("数组长度乘元素大小溢出".into())
}

/// 读一个 `<tag><u32 n><n×elem>` 块
fn block<'a>(
    r: &mut Reader<'a>,
    tag: &[u8; 4],
    elem: usize,
    what: &str,
) -> Result<(&'a [u8], usize)> {
    let got = r.fourcc()?;
    if &got != tag {
        return Err(FormatError::Invalid(format!(
            "期望 {what} 块 {}，实际 {}",
            String::from_utf8_lossy(tag),
            String::from_utf8_lossy(&got)
        )));
    }
    let n = r.count(what, MAX_ITEMS)?;
    let bytes = r.take(n.checked_mul(elem).ok_or_else(overflow)?)?;
    Ok((bytes, n))
}

fn f32x3_block(r: &mut Reader<'_>, tag: &[u8; 4], what: &str) -> Result<Vec<[f32; 3]>> {
    let (bytes, n) = block(r, tag, 12, what)?;
    let mut br = Reader::new(bytes);
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(br.f32x3()?);
    }
    Ok(out)
}

fn u32_block(r: &mut Reader<'_>, tag: &[u8; 4], what: &str) -> Result<Vec<u32>> {
    let (bytes, n) = block(r, tag, 4, what)?;
    let mut br = Reader::new(bytes);
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(br.u32()?);
    }
    Ok(out)
}
