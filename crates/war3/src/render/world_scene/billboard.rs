//! 放置装饰的逐实例看板。E-0302 事实①⑪㉔、契约 6–10、事实 69；E-0326 驱动站。
//! FUN_6f77cc30 / FUN_6f77fb40 在实例根上求朝向，FUN_6f77b8a0 独立推进全局轨。
//! 世界绘制对象的动画对象经克隆工厂 FUN_6f785b30 → Reset（FUN_6f7781c0）：
//! 逐序列激活字清零且克隆链零置序列 ⇒ 每序列时间不推进（`FUN_6f77ba30` 激活
//! 字门直接返回），仅全局 GLBS 轨（灯晕缩放脉动）随帧钟推进 ⇒ 逐序列时间
//! 冻结在区间起点（[`SeqClock::frozen_with_globals`]），沿用世界展示序列。

use crate::render::anima::{Facing, SeqTime};
use crate::render::entity_render::skin_palette;
use crate::render::{SeqClock, SequenceSpan};

use super::{ModelFace, ModelTransform};

impl ModelFace {
    pub(super) fn has_billboard(&self) -> bool {
        self.skeleton.as_ref().is_some_and(|sk| {
            self.vertex_nodes
                .palette_members
                .iter()
                .flatten()
                .flatten()
                .any(|&i| {
                    // 绑定到普通骨骼的网格也可能继承父节点的看板朝向。
                    let mut next = Some(i);
                    for _ in 0..sk.node_count() {
                        let Some(index) = next else { break };
                        if sk.node_flags(index) & 0x38 != 0 {
                            return true;
                        }
                        next = sk.parent_index(index);
                    }
                    false
                })
        })
    }

    /// 返回实例局部坐标，供与普通姿态相同的裁剪和 MVP 使用。
    pub fn doodad_pose(
        &self,
        placement: &ModelTransform,
        forward: [f32; 3],
        seq: usize,
        now_ms: i32,
    ) -> Option<Vec<[f32; 3]>> {
        let sk = self.skeleton.as_ref()?;
        let span = SequenceSpan::from_sequence(self.model.sequences.get(seq)?);
        let clock = SeqClock::frozen_with_globals(span, i64::from(now_ms), sk.global_sequences());
        let ctx = SeqTime {
            seq,
            t_abs: clock.t_abs_ms(),
            global_durs: clock.global_sequences(),
            global_times: clock.global_times(),
        };
        // 先在相对放置原点的世界轴上求姿态，避免减去大坐标损失精度。
        // 根的平移恒由实例 MVP 施加，Rz 和 S 在打包前撤回，不能重复变换。
        if placement.scale.contains(&0.0) {
            return None;
        }
        let mut root = placement.matrix();
        root[12..15].fill(0.0);
        let facing = Facing { c: forward, root };
        let world = sk.evaluate_facing(&ctx, &facing);
        let palette: Vec<_> = self
            .vertex_nodes
            .palette_members
            .iter()
            .map(|band| sk.bone_palette_band(band, &world, &facing))
            .collect();
        let mut positions = skin_palette(&self.vertex_nodes, &self.mesh.vertices, &palette);
        let [sx, sy, sz] = placement.scale;
        let (s, c) = placement.rotation_z.sin_cos();
        for p in &mut positions {
            let [x, y, z] = *p;
            *p = [(x * c + y * s) / sx, (y * c - x * s) / sy, z / sz];
        }
        Some(positions)
    }
}
