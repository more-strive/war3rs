//! 布局求值器（拉取式：按名字递归解依赖，环=哨兵失败）与内容定尺寸回退的单帧像素矩形。
//!
//! `(e′)` `CLayoutFrame` 域继承关系收口（E-0223 RENDER-EV-95 事实③，注记级零行为）：
//! `CLayoutFrame` 构造体 `FUN_6f0bc420` 全镜像 callers 恰 3——`CFrame`（`FUN_6f0a0b80`，
//! 多重继承次基 `@+0xb4`, `PMD=(180,-1,0)`，`CSimpleTop` 同持次基 `@+0xb4`）、
//! `CSimpleFrame`（`FUN_6f0b8c00`，单继承 `@+0`）与 `CSimpleRegion`（`FUN_6f0bf740`，
//! 单继承 `@+0`，`CSimpleTexture`/`CSimpleFontString`/`CUnitTip` 同基）；`CFrame_sub`
//! （`0x6f95a848`）9 槽覆写对照闭 `e0140` 未决 4（slot8 `FUN_6f0a1b70`＝`([CFrame+0x0c]>>3)&1`）。

use super::*;

/// 布局求值器（拉取式：按名字递归解依赖，环=哨兵失败）。
pub(super) struct LayoutSolver<'a> {
    pub(super) arena: &'a FrameArena,
    tree: &'a FrameTree,
    /// FDF 名 → 定义树节点（同名取最后声明；模块文档选型 5）。
    node_of: HashMap<&'a str, NodeId>,
    pub(super) scale: UiScale,
    pub(super) solved: HashMap<FrameId, Option<LayoutRect>>,
    solving: Vec<FrameId>,
    /// CSpriteFrame 内容定尺寸回退（E-0297 事实㉕；第 73 轮消费）：仅该帧、
    /// 且仅其宽/高因子×scale 为 0／NaN 时，宽/高取 `[宽, 高]`（UI 域单位）。
    size_fallback: Option<(FrameId, [Option<f32>; 2])>,
    /// C1（E-0315 事实①）：是否启用 `CTextFrame::sub[6/7]` 自适应文本宽高求解。
    enable_adaptive_text: bool,
    /// C1：可选外部文本测量回调（fontraster 真字形度量）。
    text_measurer: Option<&'a TextSizeFn<'a>>,
    /// C3（E-0315 事实③）：`Slider` 帧 → `(is_vertical, thumb_offset_ui)`。
    slider_thumbs: Option<&'a HashMap<FrameId, (bool, f32)>>,
}

impl<'a> LayoutSolver<'a> {
    pub(super) fn new_xy(arena: &'a FrameArena, tree: &'a FrameTree, scale: UiScale) -> Self {
        let mut node_of = HashMap::new();
        for node in tree.nodes() {
            if let Some(name) = node.name.as_deref() {
                node_of.insert(name, node.id);
            }
        }
        Self {
            arena,
            tree,
            node_of,
            scale,
            solved: HashMap::new(),
            solving: Vec::new(),
            size_fallback: None,
            enable_adaptive_text: false,
            text_measurer: None,
            slider_thumbs: None,
        }
    }

    pub(super) fn with_widgets(mut self, widgets: &'a WidgetRenderOverlay<'a>) -> Self {
        self.enable_adaptive_text = widgets.enable_adaptive_text || widgets.text_measurer.is_some();
        self.text_measurer = widgets.text_measurer;
        self.slider_thumbs = Some(&widgets.slider_thumbs);
        self
    }

    pub(super) fn node_of_frame(&self, frame: FrameId) -> Option<&'a Node> {
        if let Some(name) = self.arena.body(frame).fdf_name.as_deref() {
            if let Some(&id) = self.node_of.get(name) {
                return self.tree.node(id);
            }
        }
        // 匿名元素帧回退（CAM-CONSOLE 2026-12-12：Texture 语句面等无名帧——
        // `FrameBody::def_node` 定义节点直通道；名字查不可达时按装载链回填
        // 的树 id 解析）。
        let dn = self.arena.body(frame).def_node?;
        self.tree.node(dn)
    }

    /// FDF 名直查定义树节点（同名取最后声明——[`Self::node_of_frame`] 的
    /// 名字直查形）。展开菜单浮层背板面（E-0315 事实④ `ControlBackdrop`
    /// 绑定面）按名解析用。
    pub(super) fn node_of_name(&self, name: &str) -> Option<&'a Node> {
        self.node_of
            .get(name)
            .map(|&id| self.tree.node(id).expect("节点在树"))
    }

    /// 帧矩形（memo；环内再入 → `None`=哨兵失败）。
    pub(super) fn rect_of_frame(&mut self, frame: FrameId) -> Option<LayoutRect> {
        if let Some(cached) = self.solved.get(&frame) {
            return *cached;
        }
        if self.solving.contains(&frame) {
            return None; // 布局环＝重入检测失败（E-0143 重入卫兵语义同构）
        }
        self.solving.push(frame);
        let solved = self.solve_frame(frame);
        self.solving.pop();
        self.solved.insert(frame, solved);
        solved
    }

    /// 按名字解矩形（SetPoint 锚目标；名字面映射＝模块文档选型 5）。
    fn rect_of_name(&mut self, name: &str) -> Option<LayoutRect> {
        let frame = self.arena.find_child(name)?;
        self.rect_of_frame(frame)
    }

    fn solve_frame(&mut self, frame: FrameId) -> Option<LayoutRect> {
        let node = self.node_of_frame(frame)?;
        let inputs = &node.layout;
        // E-0222①③ 规范面：槽表 [Option<AnchorBinding>; 9] 按 **from** 索引
        // （bd8a0 `this+8+slot×4` 转录）；模板查找按 own-edge 模板 id 序扫槽、
        // 哨兵落穿（SlotQuadEval 引擎内，本层只供槽表）。
        let mut slots = [const { None }; ANCHOR_SLOT_COUNT];
        // SetAllPoints → 四角槽写（选型 4：对父帧矩形、零偏移；施加侧写方
        // 未证＝E-0140 未决⑤沿留；槽 0/2/6/8 恰入四边模板组＝四角显式锚
        // 全查中，E-0222② 槽表语义）。
        if inputs.set_all_points {
            let parent = self.arena.parent(frame)?;
            let relative = self.rect_of_frame(parent)?;
            for slot in [0usize, 2, 6, 8] {
                slots[slot] = Some(AnchorBinding {
                    anchor: slot as u32,
                    offset: [0.0; 2],
                    relative: Some(relative),
                });
            }
        }
        // SetPoint → from 槽写入（E-0222③：锚对象 id=**to**、偏移原样写入
        // 零变换；同槽后写者胜=bd8a0 旧锚注销释放覆写语义）。`from ≥ 9` 越界
        // 按丢弃（SlotQuadEval::from_layout_inputs 同口径；锚名表 0..9 不可达）。
        for p in &inputs.points {
            let relative = self.rect_of_name(&p.name);
            let slot = p.anchor_from;
            if slot < ANCHOR_SLOT_COUNT {
                slots[slot] = Some(AnchorBinding {
                    anchor: p.anchor_to as u32,
                    offset: [p.x as f32, p.y as f32],
                    relative,
                });
            }
        }
        // Anchor 单点语句（CAM-CONSOLE 2026-12-12；`Anchor A,x,y`＝E-0009 文法
        // Frame/Layer/Texture 域，树构建期已解析入 `inputs.anchor_points`）＝
        // 同槽父锚：from=to=A、relative=父帧（`FUN_6f0bd8a0` 六参原语形对合
        // 〔CAM-EV3 窗零桥体转录：[this+8+slot×4] 槽表、显式 relative 帧+to
        // 锚+offset+脏旗〕；FDF loader 侧调用站未逐句＝登记推断面）。声明序
        // 施加（SetPoint 先录、Anchor 后录）；父矩形不可达=丢弃（哨兵同族）。
        if !inputs.anchor_points.is_empty() {
            if let Some(parent_rect) = self.arena.parent(frame).and_then(|p| self.rect_of_frame(p))
            {
                for ap in &inputs.anchor_points {
                    if ap.slot < ANCHOR_SLOT_COUNT {
                        slots[ap.slot] = Some(AnchorBinding {
                            anchor: ap.slot as u32,
                            offset: [ap.x as f32, ap.y as f32],
                            relative: Some(parent_rect),
                        });
                    }
                }
            }
        }
        // C3/C4（E-0315 事实③④）：父控件隐式锚点注入
        // - Slider 的 SliderThumbButtonFrame：水平 LEFT(3)→LEFT(3) 偏 (+off,0)，垂直 BOTTOM(7)→BOTTOM(7) 偏 (0,+off)；
        // - PopupMenu 的 PopupTitleFrame：若无显式锚点则 SetAllPoints 填满父 PopupMenu（0x6f0b3845）；
        // - PopupMenu 的 PopupArrowFrame：若父有 PopupButtonInset 则写 RIGHT(5)→RIGHT(5) 偏 (-inset,0)（0x6f094790）。
        if let Some(parent_id) = self.arena.parent(frame) {
            let my_name = self.arena.body(frame).fdf_name.as_deref();
            if let (Some(my_name), Some(parent_node)) = (my_name, self.node_of_frame(parent_id)) {
                if matches!(node_frame_type(parent_node), Some("SLIDER" | "SCROLLBAR"))
                    && slider_thumb_frame_name(parent_node) == Some(my_name)
                {
                    if let Some(parent_rect) = self.rect_of_frame(parent_id) {
                        let (is_vertical, off_ui) = self
                            .slider_thumbs
                            .and_then(|m| m.get(&parent_id).copied())
                            .unwrap_or((false, 0.0));
                        slots = [const { None }; ANCHOR_SLOT_COUNT];
                        if !is_vertical {
                            slots[3] = Some(AnchorBinding {
                                anchor: 3,
                                offset: [off_ui, 0.0],
                                relative: Some(parent_rect),
                            });
                        } else {
                            slots[7] = Some(AnchorBinding {
                                anchor: 7,
                                offset: [0.0, off_ui],
                                relative: Some(parent_rect),
                            });
                        }
                    }
                } else if matches!(
                    node_frame_type(parent_node),
                    Some("POPUPMENU" | "GLUEPOPUPMENU")
                ) {
                    if popup_title_frame_name(parent_node) == Some(my_name)
                        && inputs.points.is_empty()
                        && !inputs.set_all_points
                    {
                        if let Some(parent_rect) = self.rect_of_frame(parent_id) {
                            for slot in [0usize, 2, 6, 8] {
                                slots[slot] = Some(AnchorBinding {
                                    anchor: slot as u32,
                                    offset: [0.0; 2],
                                    relative: Some(parent_rect),
                                });
                            }
                        }
                    } else if popup_arrow_frame_name(parent_node) == Some(my_name) {
                        if let (Some(inset), Some(parent_rect)) = (
                            popup_button_inset(parent_node),
                            self.rect_of_frame(parent_id),
                        ) {
                            slots[5] = Some(AnchorBinding {
                                anchor: 5,
                                offset: [-inset, 0.0],
                                relative: Some(parent_rect),
                            });
                        }
                    }
                }
            }
        }
        // CSpriteFrame 槽6/7 覆写（E-0297 事实㉕）与 CTextFrame 槽6/7 覆写（E-0315 事实①）：
        let content = match self.size_fallback {
            Some((id, ext)) if id == frame => ext,
            _ => [None, None],
        };
        let (width_factor, height_factor) = if self.enable_adaptive_text && is_text_frame(node) {
            let measured = match self.text_measurer {
                Some(measurer) => measurer(node),
                None => default_text_extent_ui(node, None),
            };
            (
                Some(crate::fdf::layout::text_factor_or_measured(
                    self.scale.x,
                    inputs.width.map(|v| v as f32),
                    measured[0],
                )),
                Some(crate::fdf::layout::text_factor_or_measured(
                    self.scale.y,
                    inputs.height.map(|v| v as f32),
                    measured[1],
                )),
            )
        } else {
            (
                crate::fdf::layout::factor_or_content(
                    self.scale.x,
                    inputs.width.map(|v| v as f32),
                    content[0],
                ),
                crate::fdf::layout::factor_or_content(
                    self.scale.y,
                    inputs.height.map(|v| v as f32),
                    content[1],
                ),
            )
        };
        let eval = SlotQuadEval {
            slots,
            width_factor,
            height_factor,
            scale: self.scale.x,
        };
        eval.solve_xy(self.scale.x, self.scale.y)
    }
}

/// 内容定尺寸回退后的单帧像素矩形（CSpriteFrame 槽6/7 覆写，E-0297 事实㉕；
/// 第 73 轮）：`content`＝该帧内容包围盒 `[宽, 高]`（UI 域单位，已乘内容
/// scale）——仅当帧自身宽/高因子×scale 为 0／NaN 时顶替，其余帧不受影响。
/// 像素空间＝[`layout_px_rects`] 同选型 3（`[x0,y0,x1,y1]` 顶行在上，相对宿主
/// 原点；未与屏求交——引擎在提交面求交，原点对 (c1, c0) 不受其影响）。
pub fn layout_px_rect_with_content(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: f32,
    frame: FrameId,
    content: [Option<f32>; 2],
) -> Option<[f32; 4]> {
    layout_px_rect_with_content_xy(
        arena,
        tree,
        root,
        host_rect,
        UiScale::uniform(ui_scale),
        frame,
        content,
    )
}

/// 分轴定标版 [`layout_px_rect_with_content`]（`ui_scale = (W/0.8, H/0.6)`）。
pub fn layout_px_rect_with_content_xy(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: UiScale,
    frame: FrameId,
    content: [Option<f32>; 2],
) -> Option<[f32; 4]> {
    let mut solver = LayoutSolver::new_xy(arena, tree, ui_scale);
    solver.solved.insert(root, Some(host_rect));
    solver.size_fallback = Some((frame, content));
    solver
        .rect_of_frame(frame)
        .map(|r| layout_to_px(&r, &host_rect))
}
