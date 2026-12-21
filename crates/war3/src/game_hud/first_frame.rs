//! 首帧装配：发射集走查合并 DrawList、槽3 路由普查与宿主矩形注入（`impl HudRuntime` 分文件承载）。

use super::*;

impl HudRuntime {
    /// 首帧（结构级+布局轨+动态层）：发射集逐帧走查（槽9 序，E-0216）合并
    /// DrawList + 39 名槽3 路由普查 + 发射成员宿主矩形注入（仲裁件②
    /// 裁定「消费」）+ 结果屏动态发射（层 4：显示位在身时
    /// [`ENDING_EMISSION`] 成员追加发射）。发射集外 34 名**不发射**（未决
    /// 沿留①——非「隐藏」，是证据未及：余名归 `FUN_6f1c2a90` 惰建编排面；
    /// GameResultDialog 一名已由动态层承载）。可重复调用（不改 arena 帧拓扑
    /// 与显隐位；`&mut` 仅为布局轨提交与纹理在场核验读档——重复提交同
    /// 矩形/同快照不改生效计数）。
    ///
    /// 时序前置：CGameUI 已构造（lifecycle.ui_built，§13 实测构造发生在装载
    /// 屏期内）；未构造的会话（如 Glue 相位）不发射——空 DrawList + 空发射
    /// 集如实返回（普查/登记计数仍报，布局生效=0）。
    ///
    /// 宿主矩形=资产上下文分辨率（LayoutRect c=[底0, 左0, 顶高, 右宽]，
    /// frameui 顶行在上换算基准）；定标=`UiScale::from_host(&host)`（E-0235
    /// 定标勘误 `x = W/0.8, y = H/0.6`，800×600 下 `1000.0`——与菜单线单源
    /// 对齐；勘正旧 `scale = width` 致 `ConsoleUI.fdf` 0.8 满宽底/顶带在屏中
    /// 裂开 20% 缺口，HUD-CONSOLEFIX 2026-12-14 R329）。
    ///
    /// 布局轨提交值=发射根矩形四分量（`ResourceBarFrame` 消费 E-0333 C-EV10-5
    /// `0x6f34_ac85` 右上角锚 2↔2 矩形，其余首帧成员沿整屏 `host`）。
    pub fn first_frame(&mut self) -> (DrawList, FirstFrameStats) {
        self.first_frame_with_menu(None)
    }

    pub fn first_frame_with_menu(
        &mut self,
        menu: Option<esc_menu::MenuView>,
    ) -> (DrawList, FirstFrameStats) {
        self.first_frame_with_controls(menu, None)
    }

    pub fn first_frame_with_controls(
        &mut self,
        menu: Option<esc_menu::MenuView>,
        upper: Option<UpperButtonInput>,
    ) -> (DrawList, FirstFrameStats) {
        let host = LayoutRect {
            c: [0.0, 0.0, self.ctx.height as f32, self.ctx.width as f32],
        };
        let scale = UiScale::from_host(&host);
        // CInfoBar 矩形（屏像素）：Detail 子树走查宿主（E-0264 ctor 补读位型，
        // `selection::info_bar_rect` 单源——SimpleInfoPanel*Detail 帧的
        // SetAllPoints 在原版树里填 CInfoBar，不在整屏）。屏像素 [x0,y0,x1,y1]
        // → engine y-up 形 c=[底,左,顶,右]（同 [`UiScale::from_host`] 宿主形）。
        let ib_px = selection::info_bar_rect(self.ctx.width as f32, self.ctx.height as f32);
        let info_bar_rect_px = LayoutRect {
            c: [
                self.ctx.height as f32 - ib_px[3],
                ib_px[0],
                self.ctx.height as f32 - ib_px[1],
                ib_px[2],
            ],
        };
        // 普查（纯函数，bind 面事实——与发射门无关）。
        let names: Vec<&'static str> = self.bindings.iter().map(|b| b.name).collect();
        let census = slot3_census(&names);
        let mut list = DrawList::default();
        let mut walked: Vec<&'static str> = Vec::new();
        if self.ui_built {
            for name in FIRST_FRAME_EMISSION {
                let anchored = self.first_frame_anchored_rect(name, host, scale);
                // 字段局部借用（bindings/arena/slot3_layout 不相交——布局轨
                // 提交需要 &mut slot3_layout）。
                let Some(b) = self.bindings.iter().find(|b| b.name == *name) else {
                    continue; // 发射集成员绑定失败：frames_failed 已归因，不猜补
                };
                let Some(tree) = b.tree.as_ref() else {
                    // 嵌套声明无独立树（当前发射集无此类；防御性跳过=未决①域内
                    // 嵌套成员的发射须先解所属子树走查面）。
                    continue;
                };
                walked.push(name);
                let walk_rect = anchored.unwrap_or(host);
                let mut sub = walk_screen_with_widgets_xy(
                    &self.arena,
                    tree,
                    b.frame,
                    walk_rect,
                    scale,
                    bg_resolver,
                    &[],
                    None,
                    None,
                );
                if *name == "ResourceBarFrame" {
                    self.upper_skin.apply_icons(&mut sub.textures);
                }
                if let Some(rect) = anchored {
                    translate_to_host(&mut sub, &rect, &host);
                }
                merge_draw_list(&mut list, sub);
                // 布局轨提交：发射成员已登记 simple 族布局域 → 首帧宿主矩形
                // 注入（0x6f0bd920 体序模型）；未登记=非 simple 类，不提交。
                if self.slot3_layout.state(b.frame).is_some() {
                    self.slot3_layout.apply_layout_rect(b.frame, walk_rect.c);
                }
            }
            if self.snapshot.phase.is_in_game()
                && self.world_data().is_some_and(|world| {
                    world.selection.is_empty() && world.unresolved_selection.is_empty()
                })
            {
                // E-0333 empty selection cover. Its frame is anchored at
                // the bottom right at (0.6, 0), with size 0.128 by 0.175.
                let texture = list.textures.len() as u32;
                list.textures
                    .push("ConsoleInventoryCoverTexture.blp".into());
                list.texture_flags.push(0x11);
                list.texture_modes.push(2);
                list.quads.push(crate::render::frameui::DrawQuad {
                    dst: [
                        (0.6 - 0.128) * scale.x,
                        self.ctx.height as f32 - 0.175 * scale.y,
                        0.6 * scale.x,
                        self.ctx.height as f32,
                    ],
                    uv: [0.31640625, 0.0, 1.0, 1.0],
                    uv_corners: None,
                    texture,
                    color: [1.0; 4],
                    frame_alpha: 1.0,
                    z: None,
                });
            }
            // 选中态对象详情（E-0264 CInfoBar Detail 当前帧；E-0333 2026-12-17
            // 消费窗）：仅局内且当前 Detail 帧可见时发射（空选/清空/待解析/
            // 未知类＝隐藏不发射）。走查宿主＝CInfoBar 矩形（E-0264 ctor 补读
            // 相对锚/宽高位型，[`selection::info_bar_rect`] 单源；八个 Detail
            // 索引槽帧=CInfoBar ctor 按名建齐→SetAllPoints 填 CInfoBar——
            // E-0333 增补 2026-12-17 §L144；此前整屏 host 会把 `Anchor TOP`
            // 的 SimpleNameValue 顶到屏顶＝「单位信息区域内容位置」缺口）。
            // 置于结果屏之前：模态对话框仍最上层。
            if self.snapshot.phase.is_in_game() {
                if let Some((name, fid)) = self.selection_detail_emission() {
                    if let Some(b) = self
                        .bindings
                        .iter()
                        .find(|b| b.name == name && b.frame == fid)
                    {
                        if let Some(tree) = b.tree.as_ref() {
                            walked.push(name);
                            let mut sub = walk_screen_with_widgets_xy(
                                &self.arena,
                                tree,
                                b.frame,
                                info_bar_rect_px,
                                scale,
                                bg_resolver,
                                &[],
                                None,
                                None,
                            );
                            // 走查宿主=信息栏矩形（发射域相对其原点）→ 平移回
                            // 屏坐标系（锚定成员同形，[`translate_to_host`]）。
                            translate_to_host(&mut sub, &info_bar_rect_px, &host);
                            merge_draw_list(&mut list, sub);
                        }
                    }
                }
            }
            // 动态发射（会话驱动·结果状态面，层 4）：GameResultDialog 显示位
            // 在身（Ending 相位 apply_snapshot 已 vt+0xd4 语义清位0）→ 子树
            // 发射（E-0177：原版=GOM 惰建+模态显 one-shot；模型=结构恒在场，
            // 以显示位承载动态面——隐藏位在身时 walk 守卫亦会跳过该子树，
            // 显示位门控与守卫双保险同源）。发射集=ENDING_EMISSION（契约表
            // 单一源）。
            //
            // 发射根矩形（机制④，刀C）：锚契约成员（[`ENDING_ROOT_ANCHOR`]）
            // 以对话框矩形为 walk 宿主（根矩形/裁剪/px 基三合一），发射后
            // [`translate_to_host`] 平移回屏坐标系；表外成员沿宿主矩形。
            if self.result_dialog_visible() {
                for &name in ENDING_EMISSION {
                    let Some(b) = self.bindings.iter().find(|b| b.name == name) else {
                        continue; // 契约成员绑定失败：报告已归因，不猜补
                    };
                    let Some(tree) = b.tree.as_ref() else {
                        continue; // 嵌套声明无独立树（当前契约集无此类，防御性）
                    };
                    walked.push(name);
                    match self.ending_emission_rect_xy(name, host, scale) {
                        Some(rect) => {
                            let mut sub = walk_screen_with_widgets_xy(
                                &self.arena,
                                tree,
                                b.frame,
                                rect,
                                scale,
                                bg_resolver,
                                &[],
                                None,
                                None,
                            );
                            translate_to_host(&mut sub, &rect, &host);
                            merge_draw_list(&mut list, sub);
                        }
                        None => {
                            let sub = walk_screen_with_widgets_xy(
                                &self.arena,
                                tree,
                                b.frame,
                                host,
                                scale,
                                bg_resolver,
                                &[],
                                None,
                                None,
                            );
                            merge_draw_list(&mut list, sub);
                        }
                    }
                }
            }
        }
        if let Some(upper) = upper.filter(|_| self.ui_built) {
            if let Some(frame) = self.indicator_frame() {
                frame.append(&mut list, scale, self.ctx.height as f32);
            }
            self.append_upper_buttons(&mut list, upper);
        }
        if let Some(menu) = menu.filter(|_| self.ui_built) {
            self.append_esc_menu(&mut list, host, scale, menu);
        }
        // 纹理在场核验：链四档直查 → 未中者经裸名解析域回落（E-0183①：
        // FDF 裸名→war3skins.txt 键→皮肤值路径→变体逐个在档检查；域门=
        // ctx.skin）。读出即弃，只做在场性；解析命中记录 (裸名→变体路径)。
        // 键序=先原样再补名逆形式：DrawList 纹理名经 frameui 入表端补名
        // （E-0223⑤：名缺 '.' 补 '.blp'）后携带完成名，而 war3skins 键空间
        // =裸名（E-0183① 三样例直等实证）——两域键形不同，完成名 miss 后
        // 按 '.blp' 剥离（仅剥离后无点的形，=补名规则的逆）再查一次。
        let mut missing_textures = Vec::new();
        let mut skins_resolved: Vec<(String, String)> = Vec::new();
        for path in &list.textures {
            // 绑定期归档/皮肤域不变：每条路径只做一次在场核验，后续帧直接
            // 复用结论（Direct／Resolved／Missing）。原实现每帧把全部 HUD
            // 纹理重新解压读档后丢弃，是单帧最大固定开销。
            let presence = match self.texture_presence.get(path) {
                Some(cached) => cached.clone(),
                None => {
                    let probed = self.probe_texture_presence(path);
                    self.texture_presence.insert(path.clone(), probed.clone());
                    probed
                }
            };
            match presence {
                TexturePresence::Direct => {}
                TexturePresence::Resolved(resolved) => {
                    skins_resolved.push((path.clone(), resolved));
                }
                TexturePresence::Missing => missing_textures.push(path.clone()),
            }
        }
        // 解析命中重映射：DrawList 纹理表的裸名条目替换为解析路径（消费者
        // 〔渲染层〕拿到即真实资产路径；quad.texture 下标随重建保持指向，
        // 重映射后再去重——merge_draw_list 同形语义）。未解析条目原样保留
        // （缺失面由 missing_textures 承载）。
        if !skins_resolved.is_empty() {
            let mut new_textures: Vec<String> = Vec::with_capacity(list.textures.len());
            let mut new_flags: Vec<u8> = Vec::with_capacity(list.textures.len());
            let mut new_modes: Vec<u8> = Vec::with_capacity(list.textures.len());
            let mut index_map: Vec<u32> = Vec::with_capacity(list.textures.len());
            for (i, path) in list.textures.iter().enumerate() {
                let resolved = skins_resolved
                    .iter()
                    .find(|(k, _)| k == path)
                    .map(|(_, v)| v.clone())
                    .unwrap_or_else(|| path.clone());
                let flag = list.texture_flags.get(i).copied().unwrap_or(0x11);
                let mode = list.texture_modes.get(i).copied().unwrap_or(0);
                if let Some(pos) = new_textures.iter().enumerate().position(|(j, p)| {
                    p == &resolved && new_flags[j] == flag && new_modes[j] == mode
                }) {
                    index_map.push(pos as u32);
                } else {
                    index_map.push(new_textures.len() as u32);
                    new_textures.push(resolved);
                    new_flags.push(flag);
                    new_modes.push(mode);
                }
            }
            for q in list.quads.iter_mut() {
                q.texture = index_map[q.texture as usize];
            }
            list.textures = new_textures;
            list.texture_flags = new_flags;
            list.texture_modes = new_modes;
        }
        // 生效域计数：登记面（ctor 形状）与生效面（已提交=+0x54 置位）。
        let layout_registered = self
            .bindings
            .iter()
            .filter(|b| self.slot3_layout.state(b.frame).is_some())
            .count();
        let layout_effective = self
            .bindings
            .iter()
            .filter(|b| self.slot3_layout.state(b.frame).is_some_and(|s| s.valid))
            .count();
        let stats = FirstFrameStats {
            phase: Some(self.snapshot.phase),
            screen_enum: Some(self.snapshot.screen_enum),
            ui_built: self.ui_built,
            emission: walked,
            bound_frames: self.bindings.len(),
            arena_frames: self.report.arena_frames,
            quads: list.quads.len(),
            textures: list.textures.clone(),
            missing_textures,
            skins_resolved,
            slot3: census,
            layout_registered,
            layout_effective,
            result_dialog_visible: self.result_dialog_visible(),
            ctor_hidden: FIRST_FRAME_CTOR_HIDDEN
                .iter()
                .copied()
                .filter(|name| {
                    self.bindings
                        .iter()
                        .find(|b| b.name == *name)
                        .is_some_and(|b| self.arena.body(b.frame).flags_c & 1 == 1)
                })
                .collect(),
            result_variant: self.result_variant,
            result_code_cache: self.result_code_cache,
        };
        (list, stats)
    }

    /// 发射域帧面（HUD-EMIT-W R342 消费入口）：资源栏宿主矩形屏上锚＝
    /// `first_frame_anchored_rect("ResourceBarFrame",…)`（E-0333 C-EV10-5
    /// 锚 2↔2＋`ResourceBar.fdf` 0.33828125×0.0218 经 `UiScale::from_host`，
    /// R329 落码面）经 **LayoutRect→屏像素转换**（`layout_rect_to_screen_px`
    /// ——engine y-up `c=[底,左,顶,右]` → emission `anchor_point_px` y-down
    /// `[x0,y0,x1,y1]`）。`ui_scale`/`y_scale`＝`UiScale::from_host`
    /// （E-0235 x=W/0.8、y=H/0.6）。绑定缺席（未 bind/未建树）＝`None`
    /// 结构化缺席——调用方 `EmissionInputs::absent()` 如实。
    pub fn resource_bar_emission_frame(&self) -> Option<HudEmissionFrame> {
        let host = LayoutRect {
            c: [0.0, 0.0, self.ctx.height as f32, self.ctx.width as f32],
        };
        let scale = UiScale::from_host(&host);
        let rect = self.first_frame_anchored_rect("ResourceBarFrame", host, scale)?;
        Some(HudEmissionFrame {
            host_px: layout_rect_to_screen_px(rect.c, self.ctx.height as f32),
            ui_scale: scale.x,
            y_scale: scale.y,
            ctx_size: [self.ctx.width as f32, self.ctx.height as f32],
        })
    }
}

/// 发射域帧面（屏像素坐标；HUD-EMIT-W R342）。
pub struct HudEmissionFrame {
    /// 资源栏宿主矩形 `[x0,y0,x1,y1]`（屏坐标，顶行在上——emission
    /// `anchor_point_px` 序）。
    pub host_px: [f32; 4],
    /// UI 单尺度（`UiScale.x`＝W/0.8）。
    pub ui_scale: f32,
    /// 全局 Y 尺度（`UiScale.y`＝H/0.6）。
    pub y_scale: f32,
    /// 上下文分辨率 `[宽,高]`（HUD-EMIT-W2 R343 命中域接线——winit 光标
    /// 物理像素→ctx 空间映射基准）。
    pub ctx_size: [f32; 2],
}

/// engine 矩形（`LayoutRect c=[底0,左0,顶高,右宽]`——first_frame 域 y-up
/// 形）→ 屏像素矩形 `[x0,y0,x1,y1]`（y-down，emission 域）。`screen_h`＝
/// 上下文高度（y 翻转基准）。纯函数（套件 T1 向量域）。
pub fn layout_rect_to_screen_px(c: [f32; 4], screen_h: f32) -> [f32; 4] {
    [c[1], screen_h - c[2], c[3], screen_h - c[0]]
}

/// winit 客户域物理像素→ctx 空间像素（命中域发射输入核——显式接线选择：
/// `host_px` 系 ctx 空间（[`layout_rect_to_screen_px`] 以上下文高度翻转），
/// 光标读数须同空间比对方可进 emission 域 `cover_hit_step` 的矩形谓词）。
/// 零尺寸窗守卫＝比例 1（首帧未布局等缺席如实，非引擎语义断言）。纯函数
/// （套件 T04 向量域）。
pub fn cursor_to_ctx_px(
    cursor_px: [i32; 2],
    window_size: [u32; 2],
    ctx_size: [f32; 2],
) -> [f32; 2] {
    let sx = if window_size[0] == 0 {
        1.0
    } else {
        ctx_size[0] / window_size[0] as f32
    };
    let sy = if window_size[1] == 0 {
        1.0
    } else {
        ctx_size[1] / window_size[1] as f32
    };
    [cursor_px[0] as f32 * sx, cursor_px[1] as f32 * sy]
}

impl HudRuntime {
    /// 单路径纹理在场探测：覆盖序四档直查 → 未中经皮肤域回落（E-0183①：
    /// FDF 裸名→war3skins.txt 键→皮肤值路径→变体逐个在档检查；域门=
    /// ctx.skin）。仅由 `first_frame_with_controls` 在缓存未命中时调用。
    fn probe_texture_presence(&mut self, path: &str) -> TexturePresence {
        for (_source, arc) in self.archives.iter_mut() {
            self.texture_verify_reads += 1;
            if arc.read_file(&self.crypt, path.as_bytes()).is_ok() {
                return TexturePresence::Direct;
            }
        }
        // 皮肤解析先产出候选完成名（释放 flow 借用后再查归档）。
        let mut candidates: Vec<String> = Vec::new();
        if let Some(flow) = self.skins.as_mut() {
            let mut outcome = flow.resolve(path);
            if matches!(outcome, crate::assetreg::ResolveOutcome::Miss) {
                if let Some(bare) = path
                    .strip_suffix(".blp")
                    .filter(|s| !s.is_empty() && !s.contains('.'))
                {
                    outcome = flow.resolve(bare);
                }
            }
            if let crate::assetreg::ResolveOutcome::Hit(value) = outcome {
                for variant in crate::assetflow::AssetFlow::split_variants(&value) {
                    // 值侧名字完成（CAM-CONSOLE 2026-12-12；E-0223⑤
                    // `FUN_6f0c11e0` 名缺 '.' 补 '.blp' 端锚——皮肤值也是
                    // 注册名：war3skins Console 族值无扩展名〔语料
                    // `UI\Console\Human\HumanUITile01` 形〕，EscMenu 族
                    // 值自带 .blp——完成名检索前置）。
                    for cand in [variant, &format!("{variant}.blp")] {
                        if variant.contains('.') && cand != variant {
                            continue;
                        }
                        candidates.push(cand.to_string());
                    }
                }
            }
        }
        for cand in &candidates {
            for (_source, arc) in self.archives.iter_mut() {
                self.texture_verify_reads += 1;
                if arc.read_file(&self.crypt, cand.as_bytes()).is_ok() {
                    return TexturePresence::Resolved(cand.clone());
                }
            }
        }
        TexturePresence::Missing
    }
}
