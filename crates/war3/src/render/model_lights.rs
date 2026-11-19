//! 光源节点（LITE）求值带——E-0235 增补 aq..au 消费刀（w38）。
//!
//! 证据源（`docs/evidence/e0235.md` 增补·aq..au 事实㉚）：
//!
//! - **LITE 求值臂 `FUN_6f77daa0`**（db20 case2）：LITE 运行期记录经指针
//!   数组 `[[ctx+0x18]+node+0xa8·4]` 取址→`FUN_6f77a940` 可见度采样
//!   （记录 +0x28/+0x34 双轨域，**缺省 1.0**）→当前矩阵栈顶 3×4 整体
//!   拷贝至 `[[palette+0x24]+node+0xac·0x30]` **灯位带**（0x30 步=调色板
//!   条目步长）。
//! - **求值驱动链**：`FUN_6f77c260`（ctx+0x54 bit0x80 双入口选择）→
//!   `cc30/cab0` 走查器；callers=`FUN_6f12e900/6f12eb70`（渲染对象帧
//!   更新体）。
//! - **可见度门**：fb40 走查族 `0.0 < v` 门。
//! - **可见度量化 `FUN_6f77c440`**（asm）：`f = v·255 + 512`（f32）→
//!   位型读 `bits(f) >> 14` → 截 `i8` 写节点域（实测 0→0/0.25→63/
//!   0.5→127/1→255 线性 floor 级）。
//!
//! **边界声明（未证不实现；w40 R1 bb..bk 勘正）**：设备侧施加通道已定谳
//! ——区域灯走 `FUN_6f0e3410(idx, CGxuLight*)`→槽33（九 dword=灯对象
//! `[0..8]` 本体直传），`scene_lights` 模块承载；**模型 LITE 带与
//! CGxuLight 队列无直接对接**（静态引用穷尽负结论），模型灯（六 f32+
//! KLAI/KLAC/KLAS/KLAE 轨）→设备八灯环的值映射仍未证。本模块产出
//! 模型侧求值带（世界矩阵+可见度+值轨采样）供后续施加站消费；KLA 值
//! 的静态缺省（六 f32 域与各轨的配对）未证=仅轨采样值承载，不禁锢。

use crate::model::{LightNode, MdlxModel, NodeKind};
use crate::render::anima::{sample_track, PaletteEntry, Skeleton, Xform, IDENTITY};

/// LITE 求值带条目（daa0 臂输出+值轨采样的结构化承载）。
#[derive(Debug, Clone, PartialEq)]
pub struct LightBandEntry {
    pub node_id: u32,
    pub name: String,
    /// daa0：矩阵栈顶=节点世界变换（`Skeleton::evaluate` 同源）。
    pub world: Xform,
    /// 灯位带条目（palette+0x24 域 0x30 步承载；3×4 列主序）。
    pub palette: PaletteEntry,
    /// KLAV 可见度采样（FUN_6f77a940 缺省 1.0）。
    pub visibility: f32,
    /// fb40 走查族门 `0.0 < v`。
    pub visible_gate: bool,
    /// c440 位型量化字节（节点域写方；0..255）。
    pub visibility_byte: u8,
    /// KLAI 采样（无轨=None——静态缺省未证不禁锢）。
    pub intensity: Option<Vec<f32>>,
    /// KLBI 采样。
    pub intensity_b: Option<Vec<f32>>,
    /// KLAC 采样（dim3）。
    pub color: Option<Vec<f32>>,
    /// KLBC 采样（dim3）。
    pub color_b: Option<Vec<f32>>,
    /// KLAS 采样。
    pub atten_start: Option<Vec<f32>>,
    /// KLAE 采样。
    pub atten_end: Option<Vec<f32>>,
}

/// 可见度量化（FUN_6f77c440 asm 转录）：`bits(v·255 + 512) >> 14` 取低
/// 字节（原版 MOV DL 存 char=低 8 位承载；值域 0..255）。
///
/// 实测锚（e0235.md 事实㉗）：0→0/0.25→63/0.5→127/1→255（线性 floor 级）。
pub fn visibility_quantize(v: f32) -> u8 {
    let f = v * 255.0 + 512.0;
    (f.to_bits() >> 14) as u8
}

/// 采样（缺省值承载 FUN_6f77a940 族语义：无轨=缺省；LITE 可见度缺省
/// 1.0，值轨缺省未证=None）。
fn sample_or_none(track: &Option<crate::model::KeyTrackF32>, t: f32) -> Option<Vec<f32>> {
    track.as_ref().map(|tr| sample_track(tr, t))
}

fn sample_visibility(light: &LightNode, t: f32) -> f32 {
    match &light.visibility {
        Some(tr) => {
            let v = sample_track(tr, t);
            if v.is_empty() {
                1.0
            } else {
                v[0]
            }
        }
        None => 1.0,
    }
}

/// LITE 求值带（daa0 臂逐灯转录）。
///
/// `world_at(i)`=骨架求值结果取灯节点带位的世界变换（调用方持
/// `Vec<Xform>` 与带映射；本函数不重算骨架——单一求值源纪律）。
pub fn evaluate_light_band(
    model: &MdlxModel,
    skeleton: &Skeleton,
    world: &[Xform],
    t: f32,
) -> Vec<LightBandEntry> {
    let mut out = Vec::with_capacity(model.lights.len());
    for light in &model.lights {
        // 带位=骨架节点下标（Skeleton::build 十节 gen 全 id 带；名字零
        // 冲突前提与 anima 既有承载一致——同名时取首见）。
        let idx = skeleton.index_of(&light.node.name);
        let w = idx.and_then(|i| world.get(i).copied()).unwrap_or(IDENTITY);
        let vis = sample_visibility(light, t);
        out.push(LightBandEntry {
            node_id: light.node.object_id,
            name: light.node.name.clone(),
            world: w,
            palette: crate::render::anima::xform_to_palette_entry(&w),
            visibility: vis,
            visible_gate: 0.0 < vis,
            visibility_byte: visibility_quantize(vis),
            intensity: sample_or_none(&light.intensity, t),
            intensity_b: sample_or_none(&light.intensity_b, t),
            color: sample_or_none(&light.color, t),
            color_b: sample_or_none(&light.color_b, t),
            atten_start: sample_or_none(&light.atten_start, t),
            atten_end: sample_or_none(&light.atten_end, t),
        });
    }
    out
}

/// LITE 节点在骨架带中的下标审计（带外=dae0 灯位带不写=如实 None）。
pub fn light_band_index(skeleton: &Skeleton, light: &LightNode) -> Option<usize> {
    skeleton.index_of(&light.node.name)
}

/// NodeKind 门（LITE 求值带仅收 Light 节点——防御面，正常输入恒过）。
pub fn is_light_kind(kind: NodeKind) -> bool {
    matches!(kind, NodeKind::Light)
}
