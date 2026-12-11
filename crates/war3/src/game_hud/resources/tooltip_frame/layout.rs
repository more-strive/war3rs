//! CToolTipWar3 tooltip 帧·`TipFrame` 构造/行集链/终局布局（`impl TipFrame` 分文件承载，
//! 2026-12-11 自 `tooltip_frame.rs` 外移，impl 整段随迁）。

use super::*;

impl TipFrame {
    /// 惰取 ctor 面（`FUN_6f34f8b0` 路径：alloc 0x188B → 派生 ctor → 锚）。
    /// 返回（帧, ctor op 序——静态钉级测试对钉）。`parent`＝基 ctor
    /// `[+0x124]`；`flag_param`≠0 ⇒ 子对象 0x160B 在场。
    pub fn construct(parent: u32, flag_param: u32) -> (Self, Vec<&'static str>) {
        let mut ops: Vec<&'static str> = Vec::new();
        ops.push("base_ctor");
        ops.push("derived_ctor");
        // 基 ctor：+0x174/178=0、+0x17c=1、+0x90=0、+0x84=8、旗族。
        let mut frame = Self {
            render1: RenderCell {
                render: SimpleRender::new(),
                height: 0.0,
                width_measure: 0.0,
                width: 0.0,
            },
            render2: RenderCell {
                render: SimpleRender::new(),
                height: 0.0,
                width_measure: 0.0,
                width: CTOR_WIDTH,
            },
            render3: RenderCell {
                render: SimpleRender::new(),
                height: 0.0,
                width_measure: 0.0,
                width: CTOR_WIDTH,
            },
            costs: std::array::from_fn(|_| RenderCell {
                render: SimpleRender::new(),
                height: 0.0,
                width_measure: 0.0,
                width: 0.0,
            }),
            icons: std::array::from_fn(|_| IconCell::default()),
            flag4: [FLAG4_INIT; 4],
            cost_flags: [COST_FLAG_INIT; 4],
            name_flag: 0,
            dirty: 0,
            // 基 ctor 置 +0x17c=1（BASE_17C_INIT），派生 ctor 清 0（E-0333
            // 增补 Q3：派生＝基构＋[tip]=vt＋[+0x184]/[+0x17c]=0）——终值 0。
            base_17c: 0,
            utip_flag: 0,
            parent,
            child: None,
            show_flag: 0,
            self_94: 0,
            field_84: FIELD_84_INIT,
            width: CTOR_WIDTH,
            height: 0.0,
            bg_present: true,
            bg: None,
            ctor_anchors: Vec::new(),
        };
        // 背景 0x34B（ToolTipBorder/ToolTipBackground→[bg+0x14]/[+0x20]，
        // alpha 0xff、+0x38=0.01、角值×4）→[+0xcc]。实例面＝ctor 缺省
        // （+0x38=0.025）→调用侧覆写终值（E-0333 增补（HUD-EV5）§E）。
        let mut bg = TooltipBg::ctor(BG_BORDER_NAME, BG_NAME);
        bg.install_call_site_overrides();
        frame.bg = Some(bg);
        ops.push("background_0x34B");
        // 渲染1（ToolTipName 白；锚 slot0 rel=tip id0 x=0.005 y=−0.005）。
        frame.render1.render.set_colour(COLOUR_WHITE);
        frame.ctor_anchors.push(CtorAnchor {
            target: "render1",
            slot: 0,
            rel: "tip",
            id: 0,
            x: RENDER1_ANCHOR_X.to_bits(),
            y_bits: LINE_ANCHOR_Y.to_bits(),
            inv: 1,
        });
        ops.push("render1");
        // 渲染2（ToolTipDesc 灰；锚 slot0 rel=渲染1 id6 y=−0.005）。
        frame.render2.render.set_colour(COLOUR_GREY);
        frame.ctor_anchors.push(CtorAnchor {
            target: "render2",
            slot: 0,
            rel: "render1",
            id: 6,
            x: 0,
            y_bits: LINE_ANCHOR_Y.to_bits(),
            inv: 1,
        });
        ops.push("render2");
        // 循环 i=0..3：成本渲染（金）＋图标（皮肤序 −1）＋旗族。ctor 锚链六站
        // 全量（E-0333 增补（HUD-EV5）§E static §2E）：icon i==0 (slot0,rel=
        // 渲染1,id6,0,−0.004)／icon i>0 (slot3,rel=成本渲染[i−1],id5,
        // 0.00625,0)／成本渲染[i] (slot3,rel=icon[i],id5,0.003125,0)。
        for i in 0..4usize {
            frame.costs[i].render.set_colour(COLOUR_GOLD);
            if i == 0 {
                frame.ctor_anchors.push(CtorAnchor {
                    target: "icon_0",
                    slot: 0,
                    rel: "render1",
                    id: 6,
                    x: 0,
                    y_bits: ICON0_ANCHOR_Y_BITS,
                    inv: 1,
                });
            } else {
                frame.ctor_anchors.push(CtorAnchor {
                    target: "icon_i",
                    slot: 3,
                    rel: "prev_cost",
                    id: 5,
                    x: ICON_STEP_X.to_bits(),
                    y_bits: 0,
                    inv: 1,
                });
            }
            frame.ctor_anchors.push(CtorAnchor {
                target: "cost_render_i",
                slot: 3,
                rel: "icon_i",
                id: 5,
                x: COST_ANCHOR_X.to_bits(),
                y_bits: 0,
                inv: 1,
            });
            ops.push("cost_render_i");
            ops.push("icon_i");
        }
        // 渲染3（白；锚 slot0 rel=渲染2 id6 y=−0.005）＋初值 " "＋宽 0.21。
        frame.render3.render.set_colour(COLOUR_WHITE);
        frame.ctor_anchors.push(CtorAnchor {
            target: "render3",
            slot: 0,
            rel: "render2",
            id: 6,
            x: 0,
            y_bits: LINE_ANCHOR_Y.to_bits(),
            inv: 1,
        });
        let init_rec = frame.render3.write_text(Some(RENDER3_INIT.as_bytes()));
        debug_assert_eq!(init_rec.interned, true, "ctor 空缓冲 ⇒ intern 拷贝");
        let _ = init_rec;
        ops.push("render3_init_space");
        ops.push("width_0.21_x3");
        // flag 参≠0 ⇒ 子对象 0x160B（锚 slot6 rel=tip id6）＋[+0x90]=0＋vt+0x64 隐。
        if flag_param != 0 {
            frame.child = Some(ChildCell { height: 0.0 });
            frame.ctor_anchors.push(CtorAnchor {
                target: "child",
                slot: CHILD_ANCHOR.0,
                rel: "tip",
                id: CHILD_ANCHOR.1,
                x: CHILD_ANCHOR_X_BITS,
                y_bits: CHILD_ANCHOR_Y.to_bits(),
                inv: 1,
            });
            ops.push("child_0x160B");
            ops.push("vt+0x64_hide");
        }
        (frame, ops)
    }

    /// vt+0x74 盖记录 `FUN_6f3b4470`：盖≠0 ⇒ `[+0x124]=盖、[+0x178]=1`；
    /// 盖=0 ⇒ 两字段不动。返回是否写入。
    pub fn cover_set(&mut self, cover: u32) -> bool {
        if cover != 0 {
            self.parent = cover;
            self.dirty = 1;
            true
        } else {
            false
        }
    }

    /// vt+0x78 清行3旗（`FUN_6f38f800`）：`[+0x184]=0`。
    pub fn prep(&mut self) {
        self.utip_flag = 0;
    }

    /// 行集核 `FUN_6f3b3de0(tip, 行1, 行2, 成本1, 成本2, 成本3, prep旗, 尾参)`
    /// （第 6/7 栈参＝prep 旗/尾参；成本三值＝第 2..4 参）。op 序追加 `out`。
    ///
    /// 行1 NULL ⇒ 全跳（零记录）；prep 旗≠0 ⇒ vt+0x78（包装路恒 0）；行2
    /// 空 ⇒ 不写、旗不动（V4——旗为 0 初值时不可区分「清零写」与「不动」，
    /// 按「空则不写」承载）；成本 k 非零 ⇒ `"%d"` 格式化写 `[+0x130+4(k−1)]`
    /// ＋旗 `[+0x164+4k]=1`；尾调 vt+0x6c。
    pub fn row_core(
        &mut self,
        line1: Option<&[u8]>,
        line2: Option<&[u8]>,
        costs: [i32; 3],
        prep_flag: u32,
        tail: u32,
        out: &mut Vec<RowOp>,
    ) {
        let Some(l1) = line1 else {
            return; // 行1 NULL ⇒ 全跳
        };
        if prep_flag != 0 {
            out.push(RowOp::VtPrep);
            self.prep();
        }
        out.push(RowOp::Write(Render1, self.render1.write_text(Some(l1))));
        match line2 {
            Some(l2) if !l2.is_empty() => {
                let rec = self.render2.write_text(Some(l2));
                self.name_flag = 1;
                out.push(RowOp::Write(Render2, rec));
                out.push(RowOp::Flag(NAME_FLAG_OFF, 1));
            }
            _ => out.push(RowOp::SkipLine2),
        }
        for k in 1..=3usize {
            let c = costs[k - 1];
            if c != 0 {
                let text = c.to_string(); // wsprintf "%d"
                let rec = self.costs[k - 1].write_text(Some(text.as_bytes()));
                self.cost_flags[k] = 1; // 旗槽＝+0x164+4k（+1 偏移写方）
                out.push(RowOp::WriteCost(k - 1, rec));
                out.push(RowOp::Flag(COST_FLAG_OFF + 4 * k, 1));
            }
        }
        self.final_layout(tail, out); // 尾调 vt+0x6c(尾参)
    }

    /// 行集包装 `FUN_6f3b3f40(tip, 行1, 行2, 行3, 成本1, 成本2, 成本3, 尾参)`。
    /// 行1 NULL ⇒ 全链零记录（V3）；vt+0x78 恰一次；行3 非空 ⇒ 写渲染3＋
    /// `[+0x184]=1`；尾调核 **(行1, 行2, 成本1, 成本2, 0, 0, 尾参)**——自身
    /// 成本3 参不转发、prep 旗恒 0（字节钉站面）。
    pub fn row_set(
        &mut self,
        line1: Option<&[u8]>,
        line2: Option<&[u8]>,
        line3: Option<&[u8]>,
        costs: [i32; 3],
        tail: u32,
        out: &mut Vec<RowOp>,
    ) {
        if line1.is_none() {
            return; // 行1 NULL ⇒ 全链零记录（V3：vt 调用/写站/显隐全无）
        }
        out.push(RowOp::VtPrep);
        self.prep(); // vt+0x78 恰一次；[+0x184]=0
        match line3 {
            Some(l3) if !l3.is_empty() => {
                let rec = self.render3.write_text(Some(l3));
                self.utip_flag = 1;
                out.push(RowOp::Write(Render3, rec));
                out.push(RowOp::Flag(UTIP_FLAG_OFF, 1));
            }
            // 行3 空串门＝行2 同形承载（V4 只向量了行2 面——注记）。
            _ => out.push(RowOp::SkipLine3),
        }
        // FUN_6f3b3de0(tip, 行1, 行2, 成本1, 成本2, 0, 0, 尾参)
        self.row_core(line1, line2, [costs[0], costs[1], 0], 0, tail, out);
    }

    /// 终局布局 `vt+0x6c`＝`FUN_6f3bc700(tip, 尾参)`（op 序追加 `out`；返回
    /// shown 对数）。
    pub fn final_layout(&mut self, tail: u32, out: &mut Vec<RowOp>) -> usize {
        // 子对象按尾参显/隐（FUN_6f3a9190/6f399fd0——向量缺席，child 缺席＝
        // 无记录；在场 ⇒ 记显/隐 op，高度项按 getter 显式输入）。
        if self.child.is_some() {
            out.push(if tail != 0 {
                RowOp::ChildShow
            } else {
                RowOp::ChildHide
            });
        }
        // 显示环 i=0..3：旗==0 ⇒ 跳过且游标不推进；≠0 ⇒ 按当前游标成对消耗。
        let mut cursor = 0usize;
        for i in 0..4usize {
            if self.cost_flags[i] == 0 {
                continue;
            }
            let name = ICON_NAMES[cursor];
            if self.icons[cursor].skin_seq != cursor as i32 {
                self.icons[cursor].skin_seq = cursor as i32;
                out.push(RowOp::IconTexture(cursor, name));
            }
            out.push(RowOp::Show(ShownKind::Icon(cursor)));
            out.push(RowOp::Show(ShownKind::CostRender(cursor)));
            cursor += 1;
        }
        let shown = cursor;
        // 隐藏环自 shown 起：每对图标先、渲染后。
        for j in shown..4usize {
            out.push(RowOp::Hide(ShownKind::Icon(j)));
            out.push(RowOp::Hide(ShownKind::CostRender(j)));
        }
        // 渲染2 重锚（shown≠0 ⇒ rel=图标0，否则渲染1）＋显。
        let rel2 = if shown != 0 { Rel::Icon0 } else { Rel::Render1 };
        out.push(RowOp::Anchor {
            target: AnchorTarget::Render2,
            slot: 0,
            rel: rel2,
            id: 6,
            x: 0.0,
            y: LINE_ANCHOR_Y,
            inv: 1,
        });
        out.push(RowOp::Show(ShownKind::Render2));
        // 渲染3 重锚（[+0x174]≠0 ⇒ rel=渲染2，否则 shown≠0 ⇒ 图标0，否则
        // 渲染1）＋显。slot/x/y/inv 未被向量钉——按 ctor 形状承载（注记）。
        let rel3 = if self.name_flag != 0 {
            Rel::Render2
        } else if shown != 0 {
            Rel::Icon0
        } else {
            Rel::Render1
        };
        out.push(RowOp::Anchor {
            target: AnchorTarget::Render3,
            slot: 0,
            rel: rel3,
            id: 6,
            x: 0.0,
            y: LINE_ANCHOR_Y,
            inv: 1,
        });
        out.push(RowOp::Show(ShownKind::Render3));
        // 宽＝max(测宽(渲染1), 0.20999999344348907)+0.01（f32 逐步舍入）。
        let w = self.render1.width_measure.max(MIN_WIDTH) + PADDING;
        self.width = w;
        out.push(RowOp::SetWidth(w.to_bits()));
        // 高＝渲染1 高＋(shown≠0?成本行高:0)＋子对象高＋(行2?渲染2 高+0.005:0)
        // ＋(行3?渲染3 高+0.005:0)+0.01（f32 逐步舍入；子项先各自舍入再加）。
        let rowh = if shown != 0 { COST_ROW_HEIGHT } else { 0.0 };
        let childh = self.child.map(|c| c.height).unwrap_or(0.0);
        let mut h = self.render1.height + rowh;
        h += childh;
        if self.name_flag != 0 {
            h += self.render2.height + ROW_GAP;
        }
        if self.utip_flag != 0 {
            h += self.render3.height + ROW_GAP;
        }
        h += PADDING;
        self.height = h;
        out.push(RowOp::SetHeight(h.to_bits()));
        self.dirty = 1;
        out.push(RowOp::Flag(DIRTY_OFF, 1));
        shown
    }

    /// 显门 `vt+0x68`＝`FUN_6f0ba100`：`[+0x90]≠0 ∧ 父[+0x94]≠0 ∧ 自身
    /// [+0x94]==0`。`parent_94`＝父帧 +0x94 读数（显式输入）。
    pub fn show_gate(&self, parent_94: u32) -> bool {
        self.show_flag != 0 && parent_94 != 0 && self.self_94 == 0
    }

    /// 隐门 `vt+0x64`＝`FUN_6f0b96b0`：`[+0x94]≠0`。
    pub fn hide_gate(&self) -> bool {
        self.self_94 != 0
    }
}
