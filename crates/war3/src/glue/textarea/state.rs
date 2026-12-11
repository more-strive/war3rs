//! CTextArea 多行文本区·`TextAreaState` 运行态 impl（apply/append/parse/layout/scroll/frame/font；
//! 2026-12-11 自 `textarea.rs` 外移，impl 整段随迁）。

use super::*;

impl TextAreaState {
    /// `FUN_6f0b56e0` ctor 终态：`+0x1e4..+0x208` 十槽清零、行高/行距/内缩取缺省、
    /// `+0x21c=1`、`+0x228/+0x22c/+0x230=0`；内嵌滚动条 ctor 终态见
    /// [`ScrollBarState::new`]。
    pub fn new() -> Self {
        Self {
            line_height: CTOR_LINE_HEIGHT,
            line_gap: CTOR_LINE_GAP,
            inset: CTOR_INSET,
            max_lines: 0,
            scroll_tail_gate: CTOR_SCROLL_TAIL_GATE,
            line_strings: Vec::new(),
            ring_write_pos: 0,
            dirty: false,
            dirty_2: false,
            pending_parse: false,
            pending_scroll_tail: false,
            cache_text: None,
            font: TextAreaFont::Unset,
            scroll_child_name: None,
            scrollbar: ScrollBarState::new(),
            row_frame_count: 0,
            row_frames: Vec::new(),
            log: Vec::new(),
        }
    }

    /// `+0x1e8` 行串数。
    pub fn line_count(&self) -> u32 {
        self.line_strings.len() as u32
    }

    /// `+0x1f4` 行串环形写位。
    pub fn ring_write_pos(&self) -> u32 {
        self.ring_write_pos
    }

    /// `+0x230` 缓存文本。
    pub fn cache_text(&self) -> Option<&str> {
        self.cache_text.as_deref()
    }

    /// `+0x220` 脏位。
    pub fn dirty(&self) -> bool {
        self.dirty
    }

    /// `+0x224` 二次脏位。
    pub fn dirty_2(&self) -> bool {
        self.dirty_2
    }

    /// `+0x228` 待解析。
    pub fn pending_parse(&self) -> bool {
        self.pending_parse
    }

    /// `+0x22c` 待滚到尾。
    pub fn pending_scroll_tail(&self) -> bool {
        self.pending_scroll_tail
    }

    /// 行距步长 `行距 + 行高`（与 [`geometry`] 的 `row_step` 同式）。
    pub fn row_step(&self) -> f32 {
        self.line_gap + self.line_height
    }

    /// 行串按到达序（ring 未满＝槽序；已满＝自写位起环绕，最旧在前）。
    pub fn lines_in_order(&self) -> Vec<&str> {
        let n = self.line_strings.len();
        let full = self.max_lines != 0 && n as u32 >= self.max_lines;
        if !full {
            return self.line_strings.iter().map(String::as_str).collect();
        }
        let w = (self.ring_write_pos as usize).min(n);
        self.line_strings[w..]
            .iter()
            .chain(self.line_strings[..w].iter())
            .map(String::as_str)
            .collect()
    }

    /// apply[24] `FUN_6f094840(def, this)`（体序：绑定趟 → 位 2 → 位 4 → 位 1 → 位 8）。
    ///
    /// 绑定趟（增补四事实⑥）：属性串非空 **且** `scrollbar_subframe` 命中（同名＋型 13）
    /// → `+0x19c`＝子定义、走查器施加其 `Width` 叶（`Some(w)`→[`ScrollBarState::width_factor`]
    /// 覆写 ctor 0.03）；属性有名而块内无 SCROLLBAR 子帧→清 `+0x19c`、不调走查器、
    /// 因子保持 ctor。
    pub fn apply_def(&mut self, def: &TextAreaDef) -> Vec<Apply24Step> {
        let mut steps = Vec::new();
        match (&def.scrollbar_name, &def.scrollbar_subframe) {
            (Some(name), Some(sub)) if !name.is_empty() => {
                self.scroll_child_name = Some(name.to_owned());
                if let Some(w) = sub.width {
                    self.scrollbar.width_factor = w;
                }
                steps.push(Apply24Step::BindScrollBar);
            }
            _ => {
                // 负例／属性缺席：apply[24] 首站清 `+0x19c`。
                self.scroll_child_name = None;
            }
        }
        if def.line_height.is_some() {
            self.line_height = def.line_height.unwrap_or_default();
            self.dirty = true;
            self.dirty_2 = true;
            steps.push(Apply24Step::SetLineHeight(self.line_height));
        }
        if def.line_gap.is_some() {
            self.line_gap = def.line_gap.unwrap_or_default();
            self.dirty = true;
            self.dirty_2 = true;
            steps.push(Apply24Step::SetLineGap(self.line_gap));
        }
        if def.inset.is_some() {
            self.inset = def.inset.unwrap_or_default();
            self.dirty = true;
            self.dirty_2 = true;
            steps.push(Apply24Step::SetInset(self.inset));
        }
        if let Some(n) = def.max_lines {
            self.set_max_lines(n);
            steps.push(Apply24Step::SetMaxLines(n));
        }
        steps
    }

    /// `FUN_6f0b64d0(maxLines)`（增补四事实⑦）：`+0x1f8=maxLines` → `FUN_6f0b5b10`
    /// （纯清空：缓存串＋行串环＋写位；**行框数组、MaxLines、旗位不动**）→ `+0x220=1`
    /// ——设 MaxLines 即清历史。
    pub fn set_max_lines(&mut self, max_lines: u32) {
        self.max_lines = max_lines;
        self.reset_rows();
        self.dirty = true;
    }

    /// `FUN_6f0b5b10`＝**纯清空**（增补四事实⑦ 定谳——消费注记三「清空／重建行」两读
    /// 翻面）：释放并清缓存串；释放行串环内全部串并清槽；`{容,数,据}` 三槽与写位
    /// `+0x1f4` 清零。行框数组（[`Self::row_frames`]）、MaxLines、旗位不动。
    pub fn reset_rows(&mut self) {
        self.line_strings.clear();
        self.ring_write_pos = 0;
        self.cache_text = None;
    }

    /// `FUN_6f0b5a40(new)`：入参空即返；缓存非空走拼接支、空走 `strdup` 支；尾置
    /// `+0x228=1`（待解析）、`+0x22c=1`（待滚到尾）。
    pub fn append(&mut self, new: &str) -> AppendTrace {
        if new.is_empty() {
            return AppendTrace {
                mode: AppendMode::EmptyInput,
            };
        }
        let mode = match self.cache_text.as_mut() {
            Some(old) => {
                let old_len = old.len();
                let buffer_len = old_len + new.len() + 2;
                old.push('\n');
                old.push_str(new);
                AppendMode::Realloc {
                    old_len,
                    new_len: new.len(),
                    buffer_len,
                }
            }
            None => {
                self.cache_text = Some(new.to_owned());
                AppendMode::Strdup { len: new.len() }
            }
        };
        self.pending_parse = true;
        self.pending_scroll_tail = true;
        AppendTrace { mode }
    }

    /// `FUN_6f0b6500(s)`：`FUN_6f0b5b10`（清空）→ `FUN_6f0b5a40(s)`。
    pub fn set_text(&mut self, s: &str) -> AppendTrace {
        self.reset_rows();
        self.append(s)
    }

    /// `FUN_6f0b6520`（增补四事实⑦ 门序＋增补五事实⑫ 行环成串体）：门＝矩形可取 ∧
    /// `+0x230` 非空→过门即清 `+0x228`；**断行输入宽＝行框宽同式**
    /// `((c3−c1)−sbw)−2×内缩−0.0165`（契约 C-HIST2-3；`sbw`＝
    /// [`ScrollBarState::width_factor`]——契约 C-HIST2-2 施加宽因子）；行环＝断行段
    /// （`FUN_6f17fc20` 承载）经 [`stage_row_strings`] 拼行缓冲（首段 strncpy／续行
    /// `|C` 携色、`0x200` 暂存帽、末色探针携色）后逐行入 ring（落槽＝strdup 全量，
    /// 写位自增 ≥MaxLines 回绕）；尾：缓存指针清零、置 `+0x220=1`。`split`＝断行段源
    /// （`(&str, 断行宽) → 行段序`〔[`RowSegment`]〕——行界延伸带定界与 lead 载体见
    /// [`rows`] 档头④1；宽为矩形入参同单位），由调用方注入。
    pub fn parse_lines(
        &mut self,
        rect: Option<[f32; 4]>,
        split: &mut dyn FnMut(&str, f32) -> Vec<RowSegment>,
    ) -> ParseTrace {
        if rect.is_none() || self.cache_text.is_none() {
            return ParseTrace {
                outcome: ParseOutcome::GateClosed {
                    rect_available: rect.is_some(),
                    cache_present: self.cache_text.is_some(),
                },
                lines: 0,
                wrapped: 0,
                over_cap_lines: 0,
            };
        }
        let rect = rect.unwrap_or_default();
        let layout = row_layout(
            rect,
            self.scrollbar.width_factor,
            self.line_height,
            self.line_gap,
            self.inset,
        );
        let cache = self.cache_text.take().unwrap_or_default();
        let segments = split(&cache, layout.row_width);
        // 事实⑫ 行环成串体：拼段（首段 strncpy／续行 |C 前缀＋strncat，0x200 帽）→
        // 末色探针携色（作用截断后缓冲）→ ring 落槽（strdup 全量）。
        let staged = stage_row_strings(&segments);
        let mut trace = ParseTrace {
            outcome: ParseOutcome::Parsed,
            lines: staged.len(),
            wrapped: 0,
            over_cap_lines: 0,
        };
        for row in staged {
            if row.truncated {
                trace.over_cap_lines += 1;
            }
            if self.push_line(row.text) {
                trace.wrapped += 1;
            }
        }
        self.dirty = true;
        // 过门即清 `+0x228`（增补四事实⑦ 门序）。
        self.pending_parse = false;
        trace
    }

    /// 行构建 `FUN_6f0b5c90`（增补四事实①；入口清 `+0x224`）：矩形 getter 失败早退
    /// （不置 `+0x220`）；成功则行预算 `n=floor(内高÷步长)`、行框容器按预算扩容
    /// （新槽清零＝逐行新建 `CTextFrame`）、尾置 `+0x220=1`。滚动条 `SetHeight(内高)`
    /// ＋施锚的矩形产物见 [`geometry::scroll_rect`]（发射侧消费）。
    pub fn layout_rows(&mut self, rect: Option<[f32; 4]>) {
        self.dirty_2 = false; // 入口清 +0x224
        let Some(rect) = rect else {
            return; // 矩形 getter 失败早退
        };
        let layout = row_layout(
            rect,
            self.scrollbar.width_factor,
            self.line_height,
            self.line_gap,
            self.inset,
        );
        self.row_frame_count = layout.rows.max(0) as usize;
        self.row_frames.resize(self.row_frame_count, None);
        self.dirty = true; // 尾 +0x220=1
    }

    /// `FUN_6f0b5c10` 环下标映射（增补四事实⑤）：`MaxLines≠0 ∧ 行串数≥MaxLines`→
    /// `写位＋逻辑行`（≥行串数减一次），否则即逻辑行（逻辑首行＝环[写位]）。
    pub fn ring_index(&self, logical: u32) -> u32 {
        let count = self.line_count();
        if self.max_lines != 0 && count >= self.max_lines {
            let idx = self.ring_write_pos + logical;
            if idx >= count {
                idx - count
            } else {
                idx
            }
        } else {
            logical
        }
    }

    /// `FUN_6f0b5c50` 首逻辑行（增补四事实⑤）：隐藏→0／显示→`(int)上限−(int)位`
    /// （位 0＝底/最新）。
    pub fn first_logical_row(&self) -> u32 {
        if !self.scrollbar.visible {
            return 0;
        }
        let first = cvttss2si_i32(self.scrollbar.upper) - cvttss2si_i32(self.scrollbar.pos);
        u32::try_from(first.max(0)).unwrap_or(0)
    }

    /// `FUN_6f0ab3b0(滚动条, 值, 通知)` SetPosition：钳 `[下限 +0x1ec, 上限 +0x1f0]`
    /// 写位 `+0x1f4`→`vt+0x108`（`slot66 FUN_6f0ab550` 滑块重排）；通知非零再经
    /// `FUN_6f0ab060` 发 `0x40100064` → `FUN_6f0b6000` 置 `+0x220=1`（重填行标，
    /// 一次；由下一次帧更新消耗）。增补五事实⑬ 定谳。
    pub fn set_scroll_position(&mut self, value: f32, notify: bool) {
        let clamped = value.max(self.scrollbar.lower).min(self.scrollbar.upper);
        self.scrollbar.pos = clamped;
        if notify {
            self.log
                .push(format!("SB-SETPOSITION pos={clamped} notify=1"));
            self.on_global_event(SCROLL_CHILD_EVENT);
        }
    }

    /// `CTextArea` 全局事件槽 `FUN_6f0b6000`（thiscall；增补五事实⑬＋增补六事实⑳ 头
    /// `[0x6f0b6000,0x6f0b6041)`）：事件 id＝`0x40100064`（值变更）→ `+0x220=1`；
    /// 事件号 0（滚轮/转发）→ `wheel_scroll`（`[事件+0x2c]` delta 臂）；其余 id 返假。
    /// ctor 第二注册原语 `FUN_6f0bf290(0,this,1)` 绑的是 `0x4009006b`（GameListDelete
    /// 转发桶，token=0），不是本槽。
    pub fn on_global_event(&mut self, event_id: u32) -> bool {
        if event_id != SCROLL_CHILD_EVENT {
            return false;
        }
        self.dirty = true;
        self.log.push(format!(
            "CTEXTAREA-GLOBAL-EVENT id=0x{event_id:08x} +0x220=1 refill"
        ));
        true
    }

    /// CScrollBar slot3 接收站 `FUN_6f0aba60`（增补六事实⑱ C-SB2-3）：分派
    /// `[事件+8]`（token 写回域）——`0x40110064`→`SetPosition(pos+step, notify=1)`＋
    /// 武装；`0x40110065`→`−step`＋武装；`0x40110066`→撤武装；事件号 0→`vt+0x4c`
    /// 转发（0x4009006b，含 `+0x2c` 域）；default→尾跳拇指拖拽 `FUN_6f0ab260`
    /// （E-0315③ 既档；产品拖拽通道沿既有承载，本模型只登记分派面）。
    pub fn scrollbar_slot3(&mut self, token: u32) -> ScrollBarSlot3Outcome {
        match token {
            BTN_TOKEN_INC => {
                let v = self.scrollbar.pos + self.scrollbar.step_size;
                self.set_scroll_position(v, true);
                self.scrollbar.arm();
                ScrollBarSlot3Outcome::StepInc
            }
            BTN_TOKEN_DEC => {
                let v = self.scrollbar.pos - self.scrollbar.step_size;
                self.set_scroll_position(v, true);
                self.scrollbar.arm();
                ScrollBarSlot3Outcome::StepDec
            }
            BTN_TOKEN_RELEASE => {
                self.scrollbar.disarm();
                ScrollBarSlot3Outcome::ReleaseNotify
            }
            0 => ScrollBarSlot3Outcome::WheelForward,
            _ => ScrollBarSlot3Outcome::ThumbDrag,
        }
    }

    /// 自动重复泵＝CScrollBar slot11 `FUN_6f0abb20`（增补六事实⑱ C-SB2-4）：
    /// 基座更新门 `FUN_6f0a3680`（显式入参 `base_update`——e0325f 既档帧基座更新门，
    /// 模型不猜其逐实例谓词）为真→每帧重复体 `FUN_6f0abd20(dt)`；过门重发一步走
    /// `SetPosition(new, notify=1)` 单源（钳位＋通知）。方向判 `inc_pressed`＝钮 A
    /// 域A bit2（`FUN_6f0be360([+0x1fc], 4)`，槽14 所置——调用方相位域 owner）。
    /// 返回是否重发一步。
    pub fn scrollbar_repeat_pump(&mut self, dt: f32, base_update: bool, inc_pressed: bool) -> bool {
        if !base_update {
            return false;
        }
        match self.scrollbar.repeat_tick(dt, inc_pressed) {
            Some(v) => {
                self.set_scroll_position(v, true);
                true
            }
            None => false,
        }
    }

    /// 滚轮臂＝`FUN_6f0b6000` 事件号 0 支（增补六事实⑲⑳ C-SB2-5；`FUN_6f0b6430`/
    /// `FUN_6f0b6460` 体转录）：delta<0→`FUN_6f0b6430`＝`SetPosition(−step, 1)` 下滚
    /// 一行；delta≥0→`FUN_6f0b6460`＝+step 上滚。聊天滚动条 step=1.0（I16）⇒一步一行。
    /// 滚轮悬停滚动条与悬停文本区两路同一臂（滚动条侧经 0x4009006b 转发汇合）。
    pub fn wheel_scroll(&mut self, delta: i32) {
        if delta < 0 {
            let v = self.scrollbar.pos - self.scrollbar.step_size;
            self.set_scroll_position(v, true);
        } else {
            let v = self.scrollbar.pos + self.scrollbar.step_size;
            self.set_scroll_position(v, true);
        }
    }

    /// 键盘滚动臂 `FUN_6f0b6070`（增补六事实⑲ C-SB2-5）：键码 `[事件+0x10]−0x205`
    /// 跳表 `0x6f0b60e4` 九项——`0x205`↑→+step、`0x207`↓→−step、`0x20a` Home→位=上限、
    /// `0x20b` End→位=下限、`0x20c` PgUp→位+行框数、`0x20d` PgDn→位−行框数、
    /// `0x206/0x208/0x209`→ret 0（跳表外同 no-op）；滚动交互小体
    /// （`FUN_6f0b63b0/63f0/6490/64b0`）皆尾调 `SetPosition(…, notify=1)`。返回跳表
    /// 是否命中（`ret 0` 臂＝假）。
    ///
    /// **屏 11 静态不可达（增补七事实㉒㉓定谳，MENU-EV13 R170；MENU-ORDER-W R172 落注）**：
    /// 键盘臂到达链体级逐证＝主臂 `0x6f09b5f0` 经当前对象 getter `FUN_6f099b70`
    /// （9d7c 键捕获＞9d98 焦点＞9d94/9d88 兜底）→槽21 交付；屏 11 内本臂无静态可达
    /// 路径——焦点写站唯一 `FUN_6f09cca0`＋ChatTextArea 域B bit7 置位〔slot55 站窗
    /// `0x6f2bcea5-b0` 焦点改派旗；CTextArea ctor 零域B 写〕⇒ 焦点舞步对文本区恒走
    /// 改派路不自取；ChatTextArea 无 TabFocus FDF 属性（增补一语料：仅 ChatEditBox 有
    /// `TabFocusDefault; TabFocusNext "StartGameButton"`）⇒ Tab 链不含文本区；模态哈希/
    /// 键盘捕获无静态绑定站（运行期域沿留）⇒ 方向键/HOME/END/PgUp/PgDn 恒达
    /// ChatEditBox（槽21 覆写 `0x6f0af7b0` 键码−2 跳表＝E-0315⑤ 族）。**转录面保留
    /// 不拆不接**：he/BN 域 textarea 或未来证据推翻时按本链接线（runtime 域无调用方）。
    pub fn keyboard_scroll(&mut self, key: u32) -> bool {
        let step = self.scrollbar.step_size;
        match key {
            0x205 => {
                let v = self.scrollbar.pos + step;
                self.set_scroll_position(v, true);
                true
            }
            0x207 => {
                let v = self.scrollbar.pos - step;
                self.set_scroll_position(v, true);
                true
            }
            0x20a => {
                let v = self.scrollbar.upper;
                self.set_scroll_position(v, true);
                true
            }
            0x20b => {
                let v = self.scrollbar.lower;
                self.set_scroll_position(v, true);
                true
            }
            0x20c => {
                let v = self.scrollbar.pos + self.row_frame_count as f32;
                self.set_scroll_position(v, true);
                true
            }
            0x20d => {
                let v = self.scrollbar.pos - self.row_frame_count as f32;
                self.set_scroll_position(v, true);
                true
            }
            0x206 | 0x208 | 0x209 => false,
            _ => false,
        }
    }

    /// 检视/构造面：直写 `+0x22c`（原版为可写内存；追加器置 1、滚到底/填行两支清）。
    pub fn set_pending_scroll_tail(&mut self, v: bool) {
        self.pending_scroll_tail = v;
    }

    /// 滚到底/填行 `FUN_6f0b6180`（增补四事实⑤；帧更新体第三标所驱，入口清 `+0x220`）。
    ///
    /// 四支：①隐藏且溢出＝溢出起步（上限＝`行串数−行框数`；位＝`+0x21c≠0 ? 0 : 上限`；
    /// `vt+0xd4` 显示）；②隐藏且未溢出＝直接填行（保持隐藏）；③显示且不再溢出＝位钳到
    /// 上限后隐藏；④显示且溢出＝旧上限≠新上限才写上限并进调整支——`+0x21c≠0 ∧ 位＝0`
    /// （在底）→清 `+0x22c`（跟随最新）；`+0x22c` 仍在→清标、位＝`min(位＋Δ上限, 新上限)`
    /// （同一批行在视）。填行：行框 k 显示→取环下标 [`Self::ring_index`](`[`Self::first_logical_row`]＋k`)
    /// →填串；余框隐藏。
    pub fn scroll_fill(&mut self) {
        self.dirty = false; // 入口清 +0x220
        let count = self.line_count();
        let frames = self.row_frame_count as u32;
        let overflow = count > frames;
        let upper_new = count.saturating_sub(frames) as f32;
        match (self.scrollbar.visible, overflow) {
            (false, true) => {
                self.scrollbar.upper = upper_new;
                let target = if self.scroll_tail_gate != 0 {
                    0.0
                } else {
                    upper_new
                };
                self.set_scroll_position(target, false);
                self.scrollbar.visible = true;
            }
            (false, false) => {} // 直接填行，保持隐藏
            (true, false) => {
                let clamped = self
                    .scrollbar
                    .pos
                    .max(self.scrollbar.lower)
                    .min(self.scrollbar.upper);
                self.scrollbar.pos = clamped;
                self.scrollbar.visible = false;
            }
            (true, true) => {
                let old_upper = self.scrollbar.upper;
                if old_upper != upper_new {
                    self.scrollbar.upper = upper_new;
                    if self.scroll_tail_gate != 0 && self.scrollbar.pos == 0.0 {
                        // 在底：跟随最新（不调整）。
                        self.pending_scroll_tail = false;
                    } else if self.pending_scroll_tail {
                        // 视区保持：同一批行在视。
                        self.pending_scroll_tail = false;
                        let moved = self.scrollbar.pos + (upper_new - old_upper);
                        self.scrollbar.pos = moved.min(upper_new);
                    }
                }
            }
        }
        // 填行：行框 k ← ring[首逻辑行＋k]；余框隐藏。
        let first = self.first_logical_row();
        for k in 0..self.row_frame_count {
            let logical = first + k as u32;
            if logical < count {
                let idx = self.ring_index(logical) as usize;
                self.row_frames[k] = self.line_strings.get(idx).cloned();
            } else {
                self.row_frames[k] = None;
            }
        }
    }

    /// 帧更新体 `FUN_6f0b6120`（增补四事实③ 定谳序；契约 C-HIST2-5）：
    /// `+0x224`→行构建（入口清 `+0x224`、尾置 `+0x220`）→`+0x228`→行解析（过门清
    /// `+0x228`、尾置 `+0x220`）→`+0x220`→滚到底/填行（入口清 `+0x220`）→基座
    /// `FUN_6f0a3680`（模型无操作）。`rect`＝文本区已求值矩形（消费点拉取——
    /// 宽/高 setter 惰性语义见 [`LazyRect`]）。
    pub fn frame_update(
        &mut self,
        rect: Option<[f32; 4]>,
        split: &mut dyn FnMut(&str, f32) -> Vec<RowSegment>,
    ) {
        if self.dirty_2 {
            self.layout_rows(rect);
        }
        if self.pending_parse {
            self.parse_lines(rect, split);
        }
        if self.dirty {
            self.scroll_fill();
        }
    }

    /// ring 追加一行；返回是否走覆写支。
    fn push_line(&mut self, line: String) -> bool {
        if self.max_lines != 0 && self.line_strings.len() as u32 >= self.max_lines {
            if self.ring_write_pos >= self.max_lines {
                self.ring_write_pos = 0;
            }
            let pos = self.ring_write_pos as usize;
            self.line_strings[pos] = line;
            self.ring_write_pos += 1;
            true
        } else {
            self.line_strings.push(line);
            self.ring_write_pos = self.line_strings.len() as u32;
            false
        }
    }

    /// `FUN_6f09ce60(face, h, flags)`（契约 C2）：释放旧柄 → `FUN_6f099ac0` 建新柄 →
    /// 写 `+0x30` → 尾 `[vt+0x7c]` 广播；**零 `+0x34` 写**。`resolve`＝句柄解析源
    /// （名、请求字号→柄），由调用方注入。请求字号非正时落
    /// [`TextAreaFont::RequestHeightUnresolved`]（档头未决 6）。
    pub fn set_font(
        &mut self,
        face: &str,
        request_height: f32,
        resolve: &mut dyn FnMut(&str, f32) -> FontHandle,
    ) -> Vec<SetFontStep> {
        if !(request_height > 0.0) {
            self.font = TextAreaFont::RequestHeightUnresolved {
                face: face.to_owned(),
                request_height,
            };
            self.log.push(format!(
                "CTEXTAREA-FONT-UNRESOLVED face={face} request_height={request_height}"
            ));
            return Vec::new();
        }
        let old = match &self.font {
            TextAreaFont::Applied { handle, .. } => Some(*handle),
            _ => None,
        };
        let resolved = resolve(face, request_height);
        let steps = set_font_plan(old, face, resolved);
        self.font = TextAreaFont::Applied {
            handle: resolved,
            face: face.to_owned(),
            request_height,
        };
        steps
    }

    /// 行框出字像素高（`CGxFont+0x1b0`，句柄创建期量化 `FUN_6f0e1200` 形——
    /// [`screen_root_quantized_height_ui`]）；字体未解返回 `None`。
    pub fn row_font_px_height(&self, viewport_y: f32) -> Option<u32> {
        match &self.font {
            TextAreaFont::Applied { request_height, .. } => {
                Some(screen_root_quantized_height_ui(*request_height, viewport_y).0)
            }
            _ => None,
        }
    }

    /// 行框出字字号父链（`FUN_6f0999d0`，事实⑤；行框不带字体、止于本帧）：
    /// 本帧 `+0x34` 未写、柄非 0 → 分支 2 回算高；建柄失败（柄 0）→ 上行 `ancestors`；
    /// 字体未解返回 `None`。
    pub fn row_font_selection_with(
        &self,
        ancestors: &[FrameHeightFacet],
        viewport_y: f32,
    ) -> Option<FontHeightSelection> {
        let TextAreaFont::Applied { handle, .. } = &self.font else {
            return None;
        };
        let handle_pxh = if handle.is_valid() {
            let px = self.row_font_px_height(viewport_y)?;
            Some((*handle, px))
        } else {
            None
        };
        Some(resolve_font_height(
            FrameHeightFacet {
                size: FONT_SIZE_34_UNWRITTEN,
                handle_pxh,
            },
            ancestors,
            viewport_y,
        ))
    }

    /// [`Self::row_font_selection_with`] 的无祖先形（屏根 `GameChatroom` 无
    /// `StandardFrameTemplate`，E-0334 MENU-EV9 §A）。
    pub fn row_font_selection(&self, viewport_y: f32) -> Option<FontHeightSelection> {
        self.row_font_selection_with(&[], viewport_y)
    }
}
