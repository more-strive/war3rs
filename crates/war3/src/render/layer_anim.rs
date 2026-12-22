//! 模型逐部件层动画表——E-0303 契约 10（KMTF 层纹理翻页轨）、契约 11（TXAN 纹理动画矩阵）与契约 8（KMTA 层
//! alpha 动画）消费侧的纯数据核（wgpu 接线在 [`crate::render::model3d`]；`model3d.rs` 已超 1000 行，装载期建表与采样落本模块）。
//!
//! **证据契约（`docs/evidence/e0303.md`「落码契约（第 61 轮更新）」第 10 条；事实㉖–㉝）**：
//! - **启用**：模型任一层 KMTF 键数>0 才启用（预计数体 `FUN_6f775c90`→工厂实参 3→`[动画对象+0xc8]`）；
//!   否则全层恒用静态纹理号（记录环零次循环）。
//! - **记录**：含 KMTF 的模型每层一条记录（i＝层全局序号）；键时刻＝文件时刻（非全局轨）／文件时刻−首键时刻
//!   （全局轨，`e0302.md` 第 61 轮事实㉖）；线型不进记录。
//! - **采样**（每帧、逐层，含无 KMTF 键的层；`FUN_6f77c700→FUN_6f77d290`）：域内键数 n>1 ⇒ 帧 A 键值；
//!   n==1 ⇒ 该键值；n==0 ⇒ 0；整条轨无键 ⇒ 不写、沿留上一帧（初值＝层静态纹理号，装载期 `FUN_6f13ca00`）。
//!   已求值旗门与「不写沿留」合起来等价于逐帧直接取上式——不建模旗门。域规则与定位复用
//!   [`crate::render::anima::locate_u32`]／[`crate::render::anima::frame_ranges_u32`]。
//! - **消费**：层本帧有效纹理号→模型 TEXS 表取贴图（`FUN_6f12ede0`：节点纹理表按纹理号取，与当前贴图对象
//!   不同才换）。翻页候选贴图随静态贴图进同一张纹理表（同路径去重），由装配侧既有装载链解码。
//! - 验收：`tests/menu_layer_flipbook_e0303.rs`（`evidence/summaries/e0303-flipbook-emu.txt` K／K3／L 节）。
//!
//! **证据契约（`docs/evidence/e0303.md`「落码契约（第 62 轮更新）」第 11 条「消费侧」；事实㊱㊲㊴㊵㊹）**：
//! - 每趟逐层：`n = [贴图对象存在 ∧ UV 集号≠−1] + [第二通道项=0]`；n==1 ⇒ 单元 0：层标签＝(旗标 bit1 ? 11 :
//!   10+2×[纹理动画号≠−1])；标签≥12 ⇒ 该层纹理坐标施以矩阵 i（采样核 [`crate::render::anima::texanim_matrix`]），
//!   否则恒等。基无旗标位 0x10 的模型（非 `CModelComplex_`）恒等——产品只给菜单构造器建本表。
//! - 贴图 wrap 按 TEXS 旗标（`0x6f13c250`＋`FUN_6f0eb600`）：`bit0=WrapWidth→U Repeat`、
//!   `bit1=WrapHeight→V Repeat`，缺位取 `ClampToEdge`（四档采样器，2026-12-01 闭合落码）。
//! - 验收：`tests/menu_texanim_e0303.rs`（`evidence/summaries/e0303-txan-emu.txt` K／L 节）。
//!
//! **证据契约（`docs/evidence/e0303.md`「落码契约（第 59 轮更新）」第 8 条「层 alpha 动画 KMTA（写全）」；事实㉒㉓）**：
//! - 带 KMTA 键轨的层每层一条记录（记录 `+0x1c`＝层全局序号）；帧字节初值＝`quantize_byte(层静态 alpha)`（契约 7；
//!   无 KMTA 的层该初值永久有效）。
//! - 每帧（写方 `FUN_6f77c440`）：逐记录调标量采样器（缺省 1.0f；规则＝`e0302.md` 第 57 轮落码契约 3／5，产品
//!   [`crate::render::anima::sample_scalar`]）——**返 0 则本帧不写该字节**（轨键数==0；已求值旗置位且域内 n≤1——
//!   产品无状态求值恒给首遍值，与「首遍写定后驻留」等价）；否则 `v ← clamp[0,1]`、`帧字节 = quantize_byte(v)`。
//!   域内 n==0 而轨有键 ⇒ 写缺省 1.0（255）。
//! - 消费端合成不变：`out.A = 帧字节 × 基.A/255`（契约 7）。
//! - 验收：`tests/menu_layer_alpha_e0303.rs`（`evidence/summaries/e0303-kmta-emu.txt` D／G 节）。
//!
//! **边界（如实，未证处不外推）**：越界纹理号引擎无钳位（H 节合成例「表外读 0」，语料外不立契约）——产品按
//! 「无贴图＝灰阶垫」承载；记录构造体门「序列数==0 不建」为 asm 读法、摘要无执行断言，未建模（菜单语料 SEQS 非零）；
//! KMTF 文件线型>1 的切线域语料零样本；第二通道字段写方未逐（MDX 路径恒 0，不建模）；同层 KTAT＋KMTF 并存的
//! 消费序语料无例。对局实例消费 KMTF 和 KMTA，TXAN 仍由菜单构造启用。

use crate::model::{
    FlipbookKey, FlipbookTrack, KeyTrackF32, MaterialLayer, MdlxModel, TextureAnimation,
};
use crate::render::anima::{
    frame_ranges, frame_ranges_u32, locate_u32, sample_scalar, texanim_matrix, texanim_ranges,
    SeqTime, TexAnimMat, TrackRange,
};
use crate::render::geoset_anim::visibility_byte;
use crate::render::team_colors::texture_slot::{TeamColorInput, KEY_TEAM_COLOR, KEY_TEAM_GLOW};

/// `globalSeqId==0xffffffff`＝非全局序列（轨头模板）。
const GSEQ_NONE: u32 = 0xffff_ffff;

/// 一层的翻页采样源（装载期建）。
#[derive(Clone, Debug, PartialEq)]
struct FlipSource {
    track: FlipbookTrack,
    /// 层静态纹理号（「不写沿留」的初值）。
    static_id: u32,
    /// 非全局轨的逐序列帧范围（全局轨＝空表）。
    ranges: Vec<TrackRange>,
}

/// 一层的纹理动画采样源（E-0303 契约 11；装载期建）：该层的 TXAN 记录与其三轨帧范围。
#[derive(Clone, Debug, PartialEq)]
struct TexAnimSource {
    anim: TextureAnimation,
    ranges: [Vec<TrackRange>; 3],
}

/// 一层的 alpha 采样源（E-0303 契约 8；装载期建）：该层的 KMTA 轨与其逐序列帧范围。
#[derive(Clone, Debug, PartialEq)]
struct AlphaSource {
    track: KeyTrackF32,
    /// 非全局轨的逐序列帧范围（全局轨＝空表）。
    ranges: Vec<TrackRange>,
}

/// 逐部件层动画表（部件序＝`ModelMesh::parts` 序；每部件关联对应的材质层）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayerAnimTable {
    flipbook_enabled: bool,
    world_tracks: bool,
    /// SEQS 逐条区间（非全局轨帧范围构造的序列表）。
    intervals: Vec<(u32, u32)>,
    /// GLBS 全局序列时长表（毫秒）。
    global_durs: Vec<u32>,
    /// 逐部件翻页源（None＝层无 KMTF 轨或层缺席）。
    flip: Vec<Option<FlipSource>>,
    /// 逐部件静态纹理号（无翻页写入时的沿留值）。
    static_ids: Vec<u32>,
    /// TEXS 下标→纹理表槽（None＝replaceable 贴图／越界／未入表）。
    tex_slot_of_id: Vec<Option<usize>>,
    /// TEXS 下标→wrap 旗标低 2 位（`TEXS.flags & 3`：`0x6f13c250` bit0=WrapWidth→S/U、bit1=WrapHeight→T/V）。
    tex_wrap_of_id: Vec<u8>,
    /// 翻页键首次登记进纹理表的槽数（装配日志用）。
    flip_texture_count: usize,
    /// 逐部件纹理动画源（E-0303 契约 11 消费侧条件；None＝该层恒等）。
    texanim: Vec<Option<TexAnimSource>>,
    /// 逐部件层 alpha 采样源（E-0303 契约 8；仅带 KMTA 键的层；None＝该层帧字节恒为初值）。
    alpha: Vec<Option<AlphaSource>>,
}

/// TEXS 下标→纹理表槽：replaceable==0＝同路径去重登记；replaceable==1／2 且有
/// [`TeamColorInput`]＝对应队色槽（e0279 增补（SPLAT-EV）B 节：匹配键 1=TeamColor、
/// 2=TeamGlow 由字节背书；TEAMCOLOR-W 消费，2026-12-06）；无队色输入＝None＝灰阶
/// （E-0235 刀3 回退维持）；其余 replaceable 值（站点键 0x15/0x16/0x1f/运行期键——
/// 纹理语义不在证据内）维持 None。
pub(crate) fn texture_slot_for(
    model: &MdlxModel,
    texture_id: u32,
    texture_paths: &mut Vec<String>,
    team: Option<&TeamColorInput>,
) -> Option<usize> {
    let tex = model.textures.get(texture_id as usize)?;
    match tex.replaceable {
        0 => {
            if let Some(pos) = texture_paths.iter().position(|p| *p == tex.path) {
                Some(pos)
            } else {
                texture_paths.push(tex.path.clone());
                Some(texture_paths.len() - 1)
            }
        }
        KEY_TEAM_COLOR => team.map(|t| t.color_slot),
        KEY_TEAM_GLOW => team.map(|t| t.glow_slot),
        _ => None,
    }
}

/// 已登记纹理的槽查找（不追加；队色键同 [`texture_slot_for`] 口径）。
fn registered_slot(
    model: &MdlxModel,
    texture_id: u32,
    texture_paths: &[String],
    team: Option<&TeamColorInput>,
) -> Option<usize> {
    let tex = model.textures.get(texture_id as usize)?;
    match tex.replaceable {
        0 => texture_paths.iter().position(|p| *p == tex.path),
        KEY_TEAM_COLOR => team.map(|t| t.color_slot),
        KEY_TEAM_GLOW => team.map(|t| t.glow_slot),
        _ => None,
    }
}

impl LayerAnimTable {
    /// 以模型与逐部件层 0 建（`ModelMesh::build` 调用）：建翻页源、把翻页候选贴图登记进 `texture_paths`。
    /// `team`＝队色输入（TEAMCOLOR-W 消费：replaceable==1/2 的翻页候选与槽查找
    /// 取对应队色槽；None＝无输入＝灰阶回退维持，E-0303 口径不变）。
    pub fn build(
        model: &MdlxModel,
        part_layers: &[Option<&MaterialLayer>],
        texture_paths: &mut Vec<String>,
        team: Option<&TeamColorInput>,
    ) -> Self {
        let flipbook_enabled = model
            .materials
            .iter()
            .flat_map(|m| m.layers.iter())
            .any(|l| l.flipbook.as_ref().is_some_and(|t| !t.keys.is_empty()));
        let intervals: Vec<(u32, u32)> = model.sequences.iter().map(|s| s.interval).collect();
        let mut flip_texture_count = 0usize;
        let mut flip = Vec::with_capacity(part_layers.len());
        let mut static_ids = Vec::with_capacity(part_layers.len());
        for layer in part_layers {
            let Some(layer) = layer else {
                flip.push(None);
                static_ids.push(u32::MAX);
                continue;
            };
            static_ids.push(layer.texture_id);
            let Some(track) = &layer.flipbook else {
                flip.push(None);
                continue;
            };
            // 翻页候选贴图进纹理表（越界纹理号不入表 ⇒ 槽 None＝灰阶垫；队色键
            // 同 texture_slot_for 口径——有输入取队色槽、无输入 None）。
            for key in &track.keys {
                if (key.value as usize) < model.textures.len() {
                    let before = texture_paths.len();
                    texture_slot_for(model, key.value, texture_paths, team);
                    flip_texture_count += usize::from(texture_paths.len() > before);
                }
            }
            let ranges = if track.global_seq_id == GSEQ_NONE {
                frame_ranges_u32(&track.keys, &intervals)
            } else {
                Vec::new()
            };
            flip.push(Some(FlipSource {
                track: track.clone(),
                static_id: layer.texture_id,
                ranges,
            }));
        }
        let tex_slot_of_id: Vec<Option<usize>> = (0..model.textures.len() as u32)
            .map(|id| registered_slot(model, id, texture_paths, team))
            .collect();
        let tex_wrap_of_id: Vec<u8> = model.textures.iter().map(|t| (t.flags & 3) as u8).collect();
        let texanim: Vec<Option<TexAnimSource>> = part_layers
            .iter()
            .map(|layer| layer.and_then(|l| texanim_source(model, l, &tex_slot_of_id)))
            .collect();
        let alpha: Vec<Option<AlphaSource>> = part_layers
            .iter()
            .map(|layer| {
                layer
                    .and_then(|l| l.alpha_track.as_ref())
                    .filter(|t| !t.frames.is_empty())
                    .map(|track| AlphaSource {
                        track: track.clone(),
                        ranges: if track.global_seq_id == GSEQ_NONE {
                            frame_ranges(&track.frames, &intervals)
                        } else {
                            Vec::new()
                        },
                    })
            })
            .collect();
        Self {
            flipbook_enabled,
            world_tracks: false,
            intervals,
            global_durs: model.global_sequences.clone(),
            flip,
            static_ids,
            tex_slot_of_id,
            tex_wrap_of_id,
            flip_texture_count,
            texanim,
            alpha,
        }
    }

    pub(crate) fn into_world_tracks(mut self) -> Self {
        self.texanim.clear();
        self.world_tracks = true;
        self
    }

    pub(crate) fn world_tracks(&self) -> bool {
        self.world_tracks
    }

    /// 是否有部件带 KMTA 层 alpha 键轨（E-0303 契约 8）。
    pub fn has_layer_alpha(&self) -> bool {
        self.alpha.iter().any(Option::is_some)
    }

    /// 部件本帧的层 alpha 帧字节（契约 8 写方 `FUN_6f77c440` 的无状态形）：`Some(byte)`＝本帧写入；
    /// `None`＝不写（层无 KMTA 键轨，或采样器返 0——首遍写定后驻留；产品无状态求值下后者只在零键轨出现）。
    pub fn layer_alpha(&self, part: usize, ctx: &SeqTime) -> Option<u8> {
        let src = self.alpha.get(part)?.as_ref()?;
        sample_scalar(&src.track, &src.ranges, &self.intervals, ctx, 1.0).map(visibility_byte)
    }

    /// 模型含 KMTF 键轨（启用门）。
    pub fn flipbook_enabled(&self) -> bool {
        self.flipbook_enabled
    }

    /// 翻页键首次登记进纹理表的槽数。
    pub fn flipbook_texture_count(&self) -> usize {
        self.flip_texture_count
    }

    /// 是否有部件取纹理动画矩阵（E-0303 契约 11）。
    pub fn has_texanim(&self) -> bool {
        self.texanim.iter().any(Option::is_some)
    }

    /// GLBS 全局序列时长表（毫秒；[`SeqTime`] 的构造输入）。
    pub fn global_durs(&self) -> &[u32] {
        &self.global_durs
    }

    /// 部件数。
    pub fn part_count(&self) -> usize {
        self.flip.len()
    }

    /// TEXS 下标→纹理表槽（None＝灰阶）。
    pub fn texture_slot_of_id(&self, texture_id: u32) -> Option<usize> {
        self.tex_slot_of_id
            .get(texture_id as usize)
            .copied()
            .flatten()
    }

    /// TEXS 下标→wrap 旗标低 2 位（bit0=WrapWidth→S/U、bit1=WrapHeight→T/V；越界默认 3）。
    pub fn texture_wrap_of_id(&self, texture_id: u32) -> u8 {
        self.tex_wrap_of_id
            .get(texture_id as usize)
            .copied()
            .unwrap_or(3)
    }

    /// 部件本帧的有效纹理号（契约 10 采样；未启用／无键层＝静态纹理号）。
    pub fn effective_texture_id(&self, part: usize, ctx: &SeqTime) -> u32 {
        if !self.flipbook_enabled {
            return self.static_ids.get(part).copied().unwrap_or(0);
        }
        match self.flip.get(part).and_then(Option::as_ref) {
            Some(src) => sample_flipbook(src, &self.intervals, ctx),
            None => self.static_ids.get(part).copied().unwrap_or(0),
        }
    }

    /// 部件本帧有效纹理号对应的纹理表槽（None＝灰阶）。
    pub fn effective_texture_slot(&self, part: usize, ctx: &SeqTime) -> Option<usize> {
        self.texture_slot_of_id(self.effective_texture_id(part, ctx))
    }

    /// 部件的静态纹理号（层 `texture_id`；翻页未写入时的沿留值）。部件越界／层缺席＝0。
    pub fn static_texture_id(&self, part: usize) -> u32 {
        self.static_ids.get(part).copied().unwrap_or(0)
    }

    /// 部件本帧的纹理动画 3×4 矩阵（E-0303 契约 11「消费侧」：层标签≥12 ⇒ 施以矩阵 i，否则恒等＝`None`）。
    pub fn uv_matrix(&self, part: usize, ctx: &SeqTime) -> Option<TexAnimMat> {
        let src = self.texanim.get(part)?.as_ref()?;
        Some(texanim_matrix(&src.anim, &src.ranges, &self.intervals, ctx))
    }
}

/// E-0303 契约 11「消费侧」条件（事实㊲㊹）：层纹理动画号≠−1 且在模型 TXAN 范围内、贴图在（TEXS replaceable==0）、
/// UV 集号≠−1、旗标无 bit1 ⇒ 该层每趟取矩阵；其余 `None`（恒等）。
fn texanim_source(
    model: &MdlxModel,
    layer: &MaterialLayer,
    tex_slot_of_id: &[Option<usize>],
) -> Option<TexAnimSource> {
    let id = layer.tex_anim_id();
    if id == GSEQ_NONE || layer.uv_set_id() == GSEQ_NONE || layer.shading_flags & 0x2 != 0 {
        return None;
    }
    if !tex_slot_of_id.get(layer.texture_id as usize)?.is_some() {
        return None;
    }
    let anim = model.texture_animations.get(id as usize)?;
    Some(TexAnimSource {
        anim: anim.clone(),
        ranges: texanim_ranges(
            anim,
            &model
                .sequences
                .iter()
                .map(|s| s.interval)
                .collect::<Vec<_>>(),
        ),
    })
}

/// 翻页轨采样（整数采样体 `FUN_6f77d290` 的无状态形）：无键 ⇒ 不写、沿留（静态纹理号）；域内无键 ⇒ 0；
/// 否则帧 A 键值。
fn sample_flipbook(src: &FlipSource, sequences: &[(u32, u32)], ctx: &SeqTime) -> u32 {
    let keys: &[FlipbookKey] = &src.track.keys;
    if keys.is_empty() {
        return src.static_id;
    }
    match locate_u32(keys, src.track.global_seq_id, &src.ranges, sequences, ctx) {
        None => 0,
        Some(site) => keys[site.a].value,
    }
}
