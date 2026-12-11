//! menuflow 在窗·背景模型动画态（`impl Model3dState` 分文件承载，2026-12-11 自 `window.rs` 外移）。

use super::*;

impl Model3dState {
    /// 建态＋构造期初始姿态。序列钟 Reset 于本帧（last=`now_ms`），同帧首推进
    /// dt=0（E-0302 契约「首帧 dt=0」）；`prev`=重建前的钟——surface 重配/尺寸
    /// 变化只重建渲染器、不重置动画（区间相同即沿用）；`offset_ms`=工程诊断初相
    /// （menu_preview `--time-offset`，默认 0=契约缺省态）；`initial_sequence`=
    /// 构造期活动序列（E-0306 M9：角层＝请求队列头 [`Self::switch_sequence`] 的
    /// 承载侧；背景与其余路径恒 0=SEQS[0]，E-0302 裁定范围）。
    pub(super) fn new(
        format: wgpu::TextureFormat,
        extent: [u32; 2],
        mut renderer: crate::render::Model3dRenderer,
        depth: wgpu::Texture,
        now_ms: u32,
        offset_ms: i64,
        prev: Option<crate::render::SeqClock>,
        initial_sequence: usize,
    ) -> Self {
        renderer.set_active_sequence(initial_sequence);
        // 序列钟随模型建：含逐全局序列累加钟（E-0302 第 57 轮契约 5——GLBS 时长表
        // 取自渲染器的 GEOA 表）。
        let clock = renderer.sequence_span().map(|span| match prev {
            Some(c) if c.span() == span => c,
            _ => crate::render::SeqClock::reset_at_phase_with_globals(
                span,
                i64::from(now_ms),
                offset_ms,
                renderer.global_sequences(),
            ),
        });
        match &clock {
            Some(c) => renderer.render_animated_in_sequence(c.frame_ms(), c.global_times()),
            None => renderer.render_animated(0.0),
        }
        Self {
            format,
            extent,
            renderer,
            depth,
            clock,
            last_particle_ms: None,
        }
    }

    /// 粒子帧间隔（秒，E-0322 C2）：首帧返回 `0.0`，此后为 `(now_ms - prev) * 0.001`。
    pub(super) fn particle_dt_secs(&mut self, now_ms: u32) -> f32 {
        let dt = match self.last_particle_ms {
            Some(prev) if now_ms > prev => (now_ms - prev) as f32 * 0.001,
            _ => 0.0,
        };
        self.last_particle_ms = Some(now_ms);
        dt
    }

    /// 本帧动画时刻（E-0302）＝`(帧内时间, 区间起点＋帧内时间)`（整数毫秒）：有序列
    /// 钟=推进一帧（同一 delta 同步推进全局序列累加钟）；无 SEQS=旧裸时间承载
    /// （二者同值）。
    pub(super) fn advance_anim(&mut self, now_ms: u32, offset_ms: f32) -> (i64, i64) {
        match &mut self.clock {
            Some(c) => {
                let s = c.advance(i64::from(now_ms));
                (s.frame_ms, s.t_abs_ms)
            }
            None => {
                let t = now_ms as f32 + offset_ms;
                (t as i64, t as i64)
            }
        }
    }

    /// 按本帧时刻推进渲染器动画。骨架蒙皮只在有骨架与绑定表时写；逐帧层动画（E-0303 契约 10 翻页轨的
    /// 有效纹理号，2026-11-28 M2 刀①）与 GEOA 可见度门不依赖骨架——无骨架模型同样推进（旧「无骨架不写」
    /// 的整函数早退会让这类模型的翻页与可见度停在构造期初值）。
    pub(super) fn render_animated(&mut self, frame_ms: i64) {
        if let Some(c) = &self.clock {
            self.renderer
                .render_animated_in_sequence(frame_ms, c.global_times());
        } else {
            self.renderer.render_animated(frame_ms as f32);
        }
    }

    /// 切换活动序列并重置序列钟（E-0306 增补节 M9：角层按屏序列——模型置序
    /// `FUN_6f12fa70(模型, 序号, …)` 承载形，事实⑭⑮；切换后首帧 dt=0＝E-0302
    /// 回绕核「切换后首帧门」同向）。GEOA 门、骨架键范围与逐全局序列钟随
    /// 活动序列整体换轨；切换当帧即重写姿态（同 [`Self::new`] 构造期形）。
    pub(super) fn switch_sequence(&mut self, seq: usize, now_ms: i64) {
        self.renderer.set_active_sequence(seq);
        if let Some(span) = self.renderer.sequence_span() {
            self.clock = Some(crate::render::SeqClock::reset_at_phase_with_globals(
                span,
                now_ms,
                0,
                self.renderer.global_sequences(),
            ));
        }
        // 切换当帧即写回最新序列的帧 alpha、翻页与蒙皮姿态（有/无骨架模型均走 animate，
        // 与 render_animated 口径一致——E-0307 事实⑦ 3）。
        match &self.clock {
            Some(c) => self
                .renderer
                .render_animated_in_sequence(c.frame_ms(), c.global_times()),
            None => self.renderer.render_animated(0.0),
        }
    }
}
