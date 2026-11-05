//! TXAN：贴图动画——UV 的平移 / 旋转 / 缩放
//!
//! 战3 里"会动的水""翻滚的岩浆""转起来的法阵""冷却遮罩扫过"全靠这一块：
//! 材质层用 `TextureAnimationId` 指到一条动画，动画自己带三条轨道。
//!
//! # 骨架（真语料实证，2026-11-05，68 个带 TXAN 的模型逐个走完）
//!
//! 与多数 chunk 不同，TXAN **没有总数**，是若干个「自描述条目」首尾相接：
//!
//! ```text
//! 条目：  u32 inclusiveSize      ← 覆盖自己这 4 字节，条目边界由它定
//!         { KTAT | KTAR | KTAS }  ← 每条轨道自己带 tag，出现几条算几条
//! ```
//!
//! wowdev wiki 写的是 `u32 numTexAnims` 打头，但 TFT 的 v800 真字节不是：
//! `DefendCaster.mdx` 第一个 u32 是 **84**（整块载荷长度）、紧随其后就是
//! `KTAT`；`MortarMissile.mdx` 是 **380**（第一条动画的长度，另有两条接在
//! 后面凑满 924）。按"总数"去读会把 84 当成 84 条动画。条目边界已经由
//! inclusiveSize 给出，所以总数本来也不需要。
//!
//! # 三条轨道的值宽不一样（这条最容易踩）
//!
//! | 轨道 | 含义 | 每帧值 | 依据 |
//! |---|---|---|---|
//! | `KTAT` | 平移 | `vec3` | 16 字节/帧（线性） |
//! | `KTAR` | 旋转 | **四元数 `vec4`** | 见下 |
//! | `KTAS` | 缩放 | `vec3` | 16 字节/帧（线性） |
//!
//! `KTAR` 的 2007 年文档写的是"单个 FLOAT（角度）"，但语料里它不是：
//! `UI-Cooldown-Indicator.mdx` 的第一帧四字节是 `0, 0, 0, 1.0`——恒等旋转
//! 的四元数，不可能是角度；`SpellShieldCaster.mdx` 的 Hermite 关键帧整段是
//! 三组完全相同的 `(0.00436, 0, 0, -0.99999)`，正好是「值 + inTan + outTan」
//! 的 4 分量形态（每帧 52 字节）。按单 float 实现时，3320 个模型里有 **12 个
//! 报条目尾部对不上**，而这 12 个正是全部带 `KTAR` 的模型——误差与假设一一
//! 对应，不是巧合。

use w3formats::{FormatError, Reader, Result};

use super::track::{self, Track};

/// 一条贴图动画：三条轨道各自可空（空 = 该维度不动）
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextureAnim {
    /// `KTAT`：UV 平移，单位是"一次平铺"（1.0 = 整张贴图宽度）
    pub translation: Track<[f32; 3]>,
    /// `KTAR`：UV 旋转，四元数 `(x, y, z, w)`
    pub rotation: Track<[f32; 4]>,
    /// `KTAS`：UV 缩放（战3 里几乎恒为等比）
    pub scaling: Track<[f32; 3]>,
}

impl TextureAnim {
    /// 三条轨道都空：这条动画什么也不做（调用方应回退到恒等变换）
    pub fn is_empty(&self) -> bool {
        self.translation.is_empty() && self.rotation.is_empty() && self.scaling.is_empty()
    }

    /// `frame`（毫秒，模型时间轴）处的三项分量；缺轨道按"不动"补默认值。
    ///
    /// 用 [`Track::eval`]（越界夹端点）而不是 `eval_in_range`：贴图动画常常
    /// 只写在 Stand 里，其余序列按端点保持静止，比"回到恒等"更接近原版。
    pub fn at(&self, frame: f32) -> ([f32; 3], [f32; 4], [f32; 3]) {
        (
            self.translation.eval(frame).unwrap_or([0.0; 3]),
            self.rotation.eval(frame).unwrap_or([0.0, 0.0, 0.0, 1.0]),
            self.scaling.eval(frame).unwrap_or([1.0; 3]),
        )
    }
}

/// 解 TXAN 载荷
pub fn parse(payload: &[u8]) -> Result<Vec<TextureAnim>> {
    let mut r = Reader::new(payload);
    let mut out = Vec::new();
    while r.remaining() > 0 {
        let start = r.pos();
        let size = r.u32()? as usize;
        if size < 4 || start + size > payload.len() {
            return Err(FormatError::Invalid(format!(
                "TXAN 条目在 {start} 声明 {size} 字节，超出载荷（{} 字节）",
                payload.len()
            )));
        }
        // 条目边界已知 → 用子 Reader 读，越界会立刻报错而不是吃到下一条
        let body = &payload[start + 4..start + size];
        out.push(parse_entry(body)?);
        r.take(size - 4)?;
    }
    Ok(out)
}

/// 解一条动画：轨道自带 tag，出现几条读几条
fn parse_entry(body: &[u8]) -> Result<TextureAnim> {
    let mut br = Reader::new(body);
    let mut anim = TextureAnim::default();
    // 每条轨道至少 16 字节头
    while br.remaining() >= track::HEAD_LEN {
        let head = track::read_head(&mut br)?;
        match &head.tag {
            b"KTAT" => anim.translation = track::vec3(&mut br, &head)?,
            b"KTAR" => anim.rotation = track::quat(&mut br, &head)?,
            b"KTAS" => anim.scaling = track::vec3(&mut br, &head)?,
            // 未来版本新增的轨道：条目边界已知，丢掉剩下部分比整份模型解不动好
            _ => break,
        }
    }
    Ok(anim)
}
