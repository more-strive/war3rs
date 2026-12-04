//! 跨分节复用的浮点键轨记录与读取。

use super::reader::{f32_at, u32_at};
use super::MdlxError;

// ─────────────────────────
// 刀4：节点域+键轨（E-0235 事实⑦ 消费；动画面解析半边）
// ─────────────────────────

/// 浮点族键轨帧（模板族同构转录：`{time u32, dim×f32[, inTan+outTan 当
/// lineType>1]}`；文件记录步长 dim4=0x14/0x34、dim3=0x10/0x28——
/// FUN_6f81bb20（KGRT）/6f81bc30（KGSC）/6f81bd40（KGTR）读体）。
#[derive(Debug, Clone, PartialEq)]
pub struct KeyFrameF32 {
    pub time: u32,
    /// 值（KGTR/KGSC dim3、KGRT dim4）。
    pub values: Vec<f32>,
    /// 切线（lineType>1 时 in+out 连排，len=2×dim；否则空）。
    pub tangents: Vec<f32>,
}

/// 浮点族键轨（`[count u32][lineType u32][globalSeqId u32]`+帧；
/// count==0 或步长×count 越节余量=读体返 0→节错误面。运行期帧槽步长
/// dim4=0xd dword/dim3=10 dword 属分配族 FUN_6f81e5d0/e690/e740，不入
/// 解析面）。
#[derive(Debug, Clone, PartialEq)]
pub struct KeyTrackF32 {
    pub line_type: u32,
    /// 0xffffffff=非全局序列；否则 GLBS 下标（消费语义归动画面）。
    pub global_seq_id: u32,
    pub frames: Vec<KeyFrameF32>,
}

impl KeyTrackF32 {
    /// 维数（首帧值宽；KGTR/KGSC=3、KGRT=4；count==0 为错误面不入产物）。
    pub fn dim(&self) -> usize {
        self.frames.first().map_or(0, |f| f.values.len())
    }
}

// ─────────────────────────
// 节点域解析（刀4；FUN_6f81d7b0 gen 核+FUN_6f82f6e0/6f832300 节体序）
// ─────────────────────────

/// 浮点族键轨读体（FUN_6f81bb20/bc30/bd40 同构面）。三门=读体返 0 面：
/// 节余量<8（头门）、count==0、步长×count 越节余量（帧校验门）。
pub(super) fn read_key_track(
    section: &[u8],
    p: &mut usize,
    consumed: &mut usize,
    dim: usize,
    subtag: u32,
) -> Result<KeyTrackF32, MdlxError> {
    if section.len() - *p < 8 {
        return Err(MdlxError::GenObjectKeyRead { subtag, offset: *p });
    }
    let count = u32_at(section, *p) as u64;
    *p += 4;
    *consumed += 4;
    if count == 0 {
        return Err(MdlxError::GenObjectKeyRead {
            subtag,
            offset: *p - 4,
        });
    }
    let line_type = u32_at(section, *p);
    *p += 4;
    *consumed += 4;
    let global_seq_id = u32_at(section, *p);
    *p += 4;
    *consumed += 4;
    let with_tan = line_type > 1;
    // 文件记录步长（dim4=0x14/0x34、dim3=0x10/0x28 同式）。
    let stride = 4 + (dim * 4 * (1 + usize::from(with_tan) * 2)) as u64;
    let remaining = (section.len() - *p) as u64;
    if stride * count > remaining {
        return Err(MdlxError::GenObjectKeyRead { subtag, offset: *p });
    }
    let mut frames = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let time = u32_at(section, *p);
        *p += 4;
        let mut values = Vec::with_capacity(dim);
        for d in 0..dim {
            values.push(f32_at(section, *p + d * 4));
        }
        *p += dim * 4;
        let mut tangents = Vec::new();
        if with_tan {
            tangents = Vec::with_capacity(dim * 2);
            for d in 0..(dim * 2) {
                tangents.push(f32_at(section, *p + d * 4));
            }
            *p += dim * 8;
        }
        *consumed += stride as usize;
        frames.push(KeyFrameF32 {
            time,
            values,
            tangents,
        });
    }
    Ok(KeyTrackF32 {
        line_type,
        global_seq_id,
        frames,
    })
}
