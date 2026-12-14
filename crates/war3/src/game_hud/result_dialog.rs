//! 对局结果对话框族：显隐施加、变体/结果码与终局发射矩形（`impl HudRuntime` 分文件承载）。

use super::*;

impl HudRuntime {
    /// 显隐施加（单一规则：按当前快照相位求值；`vt+0xd4`=清位0 显 /
    /// `vt+0xd0`=置位0 隐——极性定谳 E-0177，位域=+0xb0 & 3 槽9 守卫同源，
    /// 只动位0 不碰位1〔极性定案只钉位0〕）。
    pub(super) fn apply_result_visibility(&mut self) {
        let shown = matches!(self.snapshot.phase, Phase::Ending);
        if let Some(frame) = self
            .bindings
            .iter()
            .find(|b| b.name == "GameResultDialog")
            .map(|b| b.frame)
        {
            if shown {
                self.arena.body_mut(frame).flags_c &= !1u32;
            } else {
                self.arena.body_mut(frame).flags_c |= 1;
            }
        }
    }

    // ─────────────────────────
    // 动态层·层 4b（按钮级变体面；E-0177 G2 FUN_6f3b3060 消费，2026-11-15）
    // ─────────────────────────

    /// 施加结果码变体（E-0177 G2：`FUN_6f34f2c0` 创建 GOM 后
    /// `FUN_6f3b3040(结果码,0,1,1) → FUN_6f3b3060` switch(p1) 0..3）。
    ///
    /// **结果码=显式外部输入**：原版来源=`FUN_6f1c3360(0)` 返回域逐值未证
    /// （E-0177 未决③）——不进 [`HudSnapshot`]，由调用方显式注入（对齐模块
    /// 边界「动态输入显式外部供给」）。码 ∉0..=3=switch 定义域外（default
    /// 支未在档）→ [`HudVariantError::UnprovenCode`]，状态不变不猜。
    ///
    /// 承载面（映射单一源=glue::gameover，不复制字面量）：
    /// - 三按钮显隐位：[`gameover::variant_visibility`]（Continue/Restart
    ///   按变体旗、Quit 恒显）经 [`gameover::GRD_BUTTONS`] wire 映射到帧名
    ///   （Confirm=Continue/DirectCode=Restart/Cancel=Quit）——极性与
    ///   [`Self::apply_result_visibility`] 同一承载（`vt+0xd4`=清位0 显/
    ///   `vt+0xd0`=置位0 隐，arena `flags_c` 位0）；
    /// - 变体态留存：[`Self::result_variant`]/[`Self::result_button_visibility`]
    ///   /[`Self::result_dialog_height`]（高度=纯值模型输出，**不注入几何**
    ///   ——0-quads 归因纪律：布局写方未证面不伪造）。
    ///
    /// 幂等（同码重复施加同值）；按钮帧不在场（绑定失败面）跳过——报告已
    /// 归因不猜补；与对话框级显隐独立（变体施加不门控相位——原版施加时机=
    /// GOM 创建期，时序由外部输入承载）。
    pub fn apply_result_variant(&mut self, code: u32) -> Result<(), HudVariantError> {
        let Some(v) = gameover::variant(code) else {
            return Err(HudVariantError::UnprovenCode(code));
        };
        let vis = gameover::variant_visibility(v);
        for b in gameover::GRD_BUTTONS {
            let Some(frame) = self.arena.find_child(b.name) else {
                continue; // 绑定失败面由报告承载，不猜补
            };
            if wire_shown(b.wire, vis) {
                self.arena.body_mut(frame).flags_c &= !1u32;
            } else {
                self.arena.body_mut(frame).flags_c |= 1;
            }
        }
        self.result_variant = Some(v);
        Ok(())
    }

    /// 已施加结果码变体（`None`=未施加）。
    pub fn result_variant(&self) -> Option<gameover::Variant> {
        self.result_variant
    }

    /// 三按钮可见性模型输出（=[`gameover::variant_visibility`] 单一源直算；
    /// 未施加=`None`）。
    pub fn result_button_visibility(&self) -> Option<gameover::Visibility> {
        self.result_variant.map(gameover::variant_visibility)
    }

    // ─────────────────────────
    // 动态层·层 4c（结果码投影接线，E-0255 §2 消费；2026-11-17）
    // ─────────────────────────

    /// 结果码投影（E-0255 §2 消费；读链 asm 级定谳升级 E-0177 未决③）：
    /// 值域 {0,1,2,3} 定谳（0=Continue/1=Restart/2=两者/3=仅 Quit——`[本机槽
    /// AGILE 域节点+0x78]` 原值，[`resources::game_result_code`] state 0
    /// 原值读通道）→ 缓存站模型（`FUN_6f3618f0`→`[CGameUI+0x3bc]+0x230`，
    /// [`Self::result_code_cache`]）→ GOM 变体链（`FUN_6f1c2a90` 入口→
    /// `FUN_6f34f2c0(结果码,0,1,1)` 创建+变体+显示＝既有层 4b
    /// [`Self::apply_result_variant`] 承载）。
    ///
    /// 与 [`Self::apply_result_variant`] 同源承载（wire 映射/极性/高度），本
    /// 入口补：①值域门升级为证据定谳面（[`resources::ResultCode::of`]）；
    /// ②缓存站模型在身（原值缓存，非变体投影）；③域外=结构化错误不猜
    /// （写方收窄沿留①：引擎侧 ≥3 直接写站未锁定，域外值不进任何状态）。
    /// 幂等（同码重复施加同值）。
    pub fn apply_result_code(&mut self, code: i32) -> Result<(), HudVariantError> {
        let Some(rc) = resources::ResultCode::of(code) else {
            return Err(HudVariantError::UnprovenCode(code as u32));
        };
        self.result_code_cache = Some(code);
        self.apply_result_variant(rc.0)
    }

    /// 结果码会话缓存读面（`None`=未施加；值=state 0 原值，非变体投影）。
    pub fn result_code_cache(&self) -> Option<i32> {
        self.result_code_cache
    }

    /// 对话框高度自适应值（E-0177 G2：`FUN_6f0bd7c0((重开+继续)*0.4+0.112)`——
    /// 变体施加期驱动发射根矩形〔刀C，运行期写方定谳 e0209 注记五④〕；
    /// 未施加=`None`）。
    pub fn result_dialog_height(&self) -> Option<f32> {
        self.result_variant.map(|v| {
            let vis = gameover::variant_visibility(v);
            gameover::dialog_height(vis.restart_button, vis.continue_button)
        })
    }

    /// Ending 动态发射根矩形（机制④，e0209 消费注记五；刀C）：
    /// `Width/Height×scale` 居中于宿主中心 + slot55 锚 y 偏移
    /// （[`ENDING_ROOT_ANCHOR`] 契约）；高度=变体施加期取
    /// [`Self::result_dialog_height`]（`FUN_6f0bd7c0` 尺度 setter 运行期
    /// 写方定谳），未施加取 FDF 声明 Height。锚契约表外成员/根缺
    /// Width/Height=返回 `None`（沿宿主矩形发射，不猜）。
    pub fn ending_emission_rect(
        &self,
        name: &str,
        host: LayoutRect,
        scale: f32,
    ) -> Option<LayoutRect> {
        self.ending_emission_rect_xy(name, host, UiScale::uniform(scale))
    }

    /// 分轴定标版 [`Self::ending_emission_rect`]（E-0235 定标勘误 `UiScale::from_host`：
    /// `x = W/0.8, y = H/0.6`；4:3 下与单尺度 `1000.0@800×600` 逐位等价）。
    pub fn ending_emission_rect_xy(
        &self,
        name: &str,
        host: LayoutRect,
        scale: UiScale,
    ) -> Option<LayoutRect> {
        let &(_, anchor_y) = ENDING_ROOT_ANCHOR.iter().find(|(n, _)| *n == name)?;
        let b = self.bindings.iter().find(|b| b.name == name)?;
        let tree = b.tree.as_ref()?;
        let root = tree.node(tree.root())?;
        let width = root.layout.width? as f32 * scale.x;
        let height_factor = match self.result_variant {
            Some(_) => self.result_dialog_height()?,
            None => root.layout.height? as f32,
        };
        let height = height_factor * scale.y;
        // slot55 居中锚：own 中心 ↔ 宿主中心 + (0, y×scale.y)（E-0222③ 偏移
        // 原样写入后经求值器 scale 换算——SetPoint 偏移同一约定）。
        let cx = (host.c[1] + host.c[3]) / 2.0;
        let cy = (host.c[0] + host.c[2]) / 2.0 + anchor_y * scale.y;
        Some(LayoutRect {
            c: [
                cy - height / 2.0,
                cx - width / 2.0,
                cy + height / 2.0,
                cx + width / 2.0,
            ],
        })
    }

    /// 首帧发射成员的显式锚定根矩形（HUD-CONSOLEFIX 2026-12-14，R329）：
    /// - `ResourceBarFrame`：E-0333 C-EV10-5 定谳（`CGameUI` ctor 站
    ///   [`frame_chain::RESOURCE_BAR_ANCHOR_SITE`] `0x6f34_ac85`）把栏体锚点 2
    ///   （上右）钉定到 `CGameUI+0xb4` 锚点 2（上右）偏移 `(0,0)`；宽高取
    ///   `ResourceBar.fdf` 声明值（`0.33828125 × 0.0218`）经 `scale` 换算。
    /// - 其余首帧发射成员（`ConsoleUI`/`UpperButtonBarFrame`/`CinematicPanel`）
    ///   返回 `None`（沿整屏 `host` 发射）。
    pub(super) fn first_frame_anchored_rect(
        &self,
        name: &str,
        host: LayoutRect,
        scale: UiScale,
    ) -> Option<LayoutRect> {
        if name != "ResourceBarFrame" {
            return None;
        }
        let b = self.bindings.iter().find(|b| b.name == name)?;
        let tree = b.tree.as_ref()?;
        let root = tree.node(tree.root())?;
        let width = root.layout.width? as f32 * scale.x;
        let height = root.layout.height? as f32 * scale.y;
        let [right, top] = frame_chain::anchor_point(host.c, 2, (0.0, 0.0), 1.0, false)?;
        Some(LayoutRect {
            c: [top - height, right - width, top, right],
        })
    }
}
