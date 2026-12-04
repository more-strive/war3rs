//! 槽3 分发入口与八个对话框处理族（联盟/聊天/日志/计时/多面板/任务/脚本/过场）。

use super::*;

impl Slot3EventRuntime {
    /// 槽3 事件派发（顺序与动作见 `e0209d17-arm-bodies.txt` 各体）。
    pub fn dispatch(&mut self, name: &str, evt: u32, payload: &Slot3Payload) -> Slot3Outcome {
        let Some(class) = slot3_class(name) else {
            return Slot3Outcome::NotOwned {
                owner: name.to_string(),
                evt,
            };
        };
        let mut ctx = DispatchCtx {
            actions: Vec::new(),
            pending: Vec::new(),
        };
        let ret = match class {
            Slot3Class::AllianceSlot => self.alliance_slot(&mut ctx, evt, payload),
            Slot3Class::ChatDialog => self.chat_dialog(&mut ctx, evt, payload),
            Slot3Class::LogDialog => self.log_dialog(&mut ctx, evt, payload),
            Slot3Class::TimerDialog => self.timer_dialog(&mut ctx, evt, payload),
            Slot3Class::Multiboard => self.multiboard(&mut ctx, evt, payload),
            Slot3Class::QuestDialog => self.quest_dialog(&mut ctx, evt, payload),
            Slot3Class::ScriptDialog => self.script_dialog(&mut ctx, evt, payload),
            Slot3Class::CinematicPanel => self.cinematic_panel(&mut ctx, evt, payload),
        };
        match ret {
            DispatchRet::Handled(ret) => {
                let handler = handler_va(name, evt);
                self.log.extend(ctx.actions.iter().cloned());
                Slot3Outcome::Handled {
                    owner: name.to_string(),
                    evt,
                    handler,
                    ret,
                    actions: ctx.actions,
                    pending: ctx.pending,
                }
            }
            DispatchRet::NoHandler(ret) => Slot3Outcome::NoHandler {
                owner: name.to_string(),
                evt,
                ret,
            },
            DispatchRet::Delegated(to) => Slot3Outcome::Delegated {
                owner: name.to_string(),
                evt,
                to,
            },
        }
    }

    /// AllianceSlot evt0/3 → FUN_6f39ed80（+0x174 门 + 双 0x20 谓词）。
    fn alliance_slot(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        match evt {
            0 | 3 => {
                let Slot3Payload::AllianceMode { flags, predicate } = payload else {
                    ctx.pending
                        .push("AllianceSlot evt0/3 载荷缺失（AllianceMode）");
                    return DispatchRet::Handled(1);
                };
                let enable =
                    *predicate && (flags & 0x100) == 0 && ((flags & 0x200) == 0 || *predicate);
                if enable {
                    if let Some(fr) = self.frame(Slot3FrameSlot::AllianceUnits) {
                        ctx.actions.push(Slot3Action::VtCall {
                            frame: fr,
                            vt: 0x10c,
                            arg: Some(1),
                        });
                    } else {
                        ctx.pending
                            .push("+0x194 UnitsCheckBox 帧未绑定（vt+0x10c(1)）");
                    }
                    paint_pair(ctx);
                    for (slot, res) in [
                        (Slot3FrameSlot::AllianceGold, "GoldText"),
                        (Slot3FrameSlot::AllianceLumber, "LumberText"),
                    ] {
                        if let Some(fr) = self.frame(slot) {
                            ctx.actions.push(Slot3Action::VtCall {
                                frame: fr,
                                vt: 0x10c,
                                arg: Some(1),
                            });
                        } else {
                            ctx.pending.push(match res {
                                "GoldText" => "+0x1a0 GoldText 帧未绑定（vt+0x10c(1)）",
                                _ => "+0x1a4 LumberText 帧未绑定（vt+0x10c(1)）",
                            });
                        }
                    }
                    self.state.alliance.gate = true;
                    ctx.actions.push(Slot3Action::StateBit {
                        bit: Slot3StateBit::AllianceGate,
                        value: 1,
                    });
                } else {
                    if *predicate {
                        ctx.actions.push(Slot3Action::Call {
                            va: 0x6f0b_f2f0,
                            args: [0x20, 0, 0, 0, 0],
                            argc: 1,
                        });
                        ctx.actions.push(Slot3Action::Call {
                            va: 0x6f0a_c320,
                            args: [0; 5],
                            argc: 0,
                        });
                        ctx.pending.push("6f0ac320 体语义未取证（谓词关闭尾调用）");
                    }
                    if let Some(fr) = self.frame(Slot3FrameSlot::AllianceUnits) {
                        ctx.actions.push(Slot3Action::VtCall {
                            frame: fr,
                            vt: 0x10c,
                            arg: Some(0),
                        });
                    } else {
                        ctx.pending
                            .push("+0x194 UnitsCheckBox 帧未绑定（vt+0x10c(0)）");
                    }
                    ctx.actions.push(Slot3Action::Call {
                        va: 0x6f38_f820,
                        args: [0; 5],
                        argc: 0,
                    });
                    ctx.pending.push("6f38f820 体语义未取证（关闭支）");
                    paint_pair(ctx);
                    for (slot, res) in [
                        (Slot3FrameSlot::AllianceGold, "GoldText"),
                        (Slot3FrameSlot::AllianceLumber, "LumberText"),
                    ] {
                        if let Some(fr) = self.frame(slot) {
                            ctx.actions.push(Slot3Action::VtCall {
                                frame: fr,
                                vt: 0x10c,
                                arg: Some(0),
                            });
                        } else {
                            ctx.pending.push(match res {
                                "GoldText" => "+0x1a0 GoldText 帧未绑定（vt+0x10c(0)）",
                                _ => "+0x1a4 LumberText 帧未绑定（vt+0x10c(0)）",
                            });
                        }
                    }
                    self.state.alliance.gate = false;
                    ctx.actions.push(Slot3Action::StateBit {
                        bit: Slot3StateBit::AllianceGate,
                        value: 0,
                    });
                }
                ctx.pending
                    .push("6f1c3330 实参=全局 DAT_6fbe4238+0x28（未取证）");
                ctx.pending
                    .push("6f324ad0/6f0a62a0 绘图体语义未取证（实参已按伪码记录）");
                DispatchRet::Handled(1)
            }
            1 | 2 => self.alliance_delta(ctx, evt, payload),
            _ => DispatchRet::NoHandler(1),
        }
    }

    /// AllianceSlot evt1/2 → FUN_6f3a5820（门 + 帧比较 + delta/上界/下溢）。
    fn alliance_delta(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        if !self.state.alliance.gate {
            return DispatchRet::NoHandler(0);
        }
        let Slot3Payload::AllianceDelta {
            frame,
            flag,
            cap_tenth,
        } = payload
        else {
            ctx.pending
                .push("AllianceSlot evt1/2 载荷缺失（AllianceDelta）");
            return DispatchRet::Handled(1);
        };
        let (resource, acc) = if Some(*frame) == self.frame(Slot3FrameSlot::AllianceGold) {
            (AllianceResource::Gold, self.state.alliance.gold_acc)
        } else if Some(*frame) == self.frame(Slot3FrameSlot::AllianceLumber) {
            (AllianceResource::Lumber, self.state.alliance.lumber_acc)
        } else {
            return DispatchRet::NoHandler(0);
        };
        let positive = if evt == 1 { *flag == 1 } else { *flag > 0 };
        let src = if self.state.alliance.source_selector_b {
            self.state.alliance.source_b
        } else {
            self.state.alliance.source_a
        };
        let mut delta = (positive as i32 * 2 - 1) * src;
        if acc + delta < 0 {
            ctx.actions.push(Slot3Action::AllianceSetter {
                resource,
                delta: -acc,
            });
            ctx.pending
                .push("setter 体（6f38d250/6f38d400）状态效果未取证");
            ctx.pending
                .push("6f1c3330 实参=全局 DAT_6fbe4238+0x28（未取证）");
            return DispatchRet::Handled(1);
        }
        if *cap_tenth < acc + delta {
            delta = *cap_tenth - acc;
        }
        ctx.actions
            .push(Slot3Action::AllianceSetter { resource, delta });
        ctx.pending
            .push("setter 体（6f38d250/6f38d400）状态效果未取证");
        ctx.pending
            .push("6f039860 上界读数与 DAT_6fbe6574/6578 累加域未取证");
        ctx.pending
            .push("6f1c3330 实参=全局 DAT_6fbe4238+0x28（未取证）");
        DispatchRet::Handled(1)
    }

    /// ChatDialog 分发器 case 0..3（default 直返 1）。
    fn chat_dialog(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        match evt {
            0 => {
                let Slot3Payload::ChatMessage { kind, text, extra } = payload else {
                    ctx.pending.push("ChatDialog evt0 载荷缺失（ChatMessage）");
                    return DispatchRet::Handled(1);
                };
                ctx.actions.push(Slot3Action::ChatForward {
                    kind: *kind,
                    text: text.clone(),
                    extra: *extra,
                });
                ctx.pending.push("6f38d030 体语义未取证（聊天投递）");
                DispatchRet::Handled(1)
            }
            1 => {
                let Slot3Payload::FrameTarget { frame } = payload else {
                    ctx.pending.push("ChatDialog evt1 载荷缺失（FrameTarget）");
                    return DispatchRet::Handled(1);
                };
                let radios = [
                    Slot3FrameSlot::ChatRadio0,
                    Slot3FrameSlot::ChatRadio1,
                    Slot3FrameSlot::ChatRadio2,
                    Slot3FrameSlot::ChatRadio3,
                ];
                for (i, slot) in radios.into_iter().enumerate() {
                    let on = self.frame(slot) == Some(*frame);
                    self.state.chat_predicates[i] = on;
                    ctx.actions
                        .push(Slot3Action::Predicate { index: i as u8, on });
                    if on {
                        self.state.chat_selected = Some(i as u8);
                        ctx.actions.push(Slot3Action::ChatIndex { index: i as u8 });
                    }
                }
                if let Some(menu) = self.frame(Slot3FrameSlot::ChatMenu) {
                    ctx.actions.push(Slot3Action::VtCall {
                        frame: menu,
                        vt: 0x10c,
                        arg: None,
                    });
                } else {
                    ctx.pending
                        .push("+0x1b8 ChatPlayerMenu 帧未绑定（vt+0x10c）");
                }
                ctx.pending
                    .push("0x20 谓词尾读入参未解（FUN_6f0be360(0x20) 返回值域）");
                DispatchRet::Handled(1)
            }
            2 => {
                let Slot3Payload::Scalar { value } = payload else {
                    ctx.pending.push("ChatDialog evt2 载荷缺失（Scalar）");
                    return DispatchRet::Handled(1);
                };
                if let Some(fr) = self.frame(Slot3FrameSlot::ChatHistoryGate) {
                    self.state.chat_history_value = *value;
                    ctx.actions.push(Slot3Action::GlobalSlot {
                        slot: Slot3GlobalSlot::ChatHistoryValue,
                        value: *value,
                    });
                    ctx.actions.push(Slot3Action::VtCall {
                        frame: fr,
                        vt: 0xc,
                        arg: Some(CHAT_HISTORY_VFTABLE as i32),
                    });
                } else {
                    ctx.pending
                        .push("+0x198 聊天历史帧未绑定（原始帧，未按名猜绑）");
                }
                DispatchRet::Handled(1)
            }
            3 => {
                ctx.pending
                    .push("evt3 +0x1a4=+0x168+[menu+0x1f0]*4 表索引未取证");
                DispatchRet::Handled(1)
            }
            _ => DispatchRet::NoHandler(1),
        }
    }

    /// LogDialog：evt0 直写全局 + 帧 vt+0xc；其余直返 1。
    fn log_dialog(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        if evt != 0 {
            return DispatchRet::NoHandler(1);
        }
        let Slot3Payload::Scalar { value } = payload else {
            ctx.pending.push("LogDialog evt0 载荷缺失（Scalar）");
            return DispatchRet::Handled(1);
        };
        if let Some(fr) = self.frame(Slot3FrameSlot::LogFrame) {
            self.state.log_value = *value;
            ctx.actions.push(Slot3Action::GlobalSlot {
                slot: Slot3GlobalSlot::LogValue,
                value: *value,
            });
            ctx.actions.push(Slot3Action::VtCall {
                frame: fr,
                vt: 0xc,
                arg: Some(LOG_VFTABLE as i32),
            });
        } else {
            ctx.pending
                .push("+0x168 日志帧未绑定（原始帧，未按名猜绑）");
        }
        DispatchRet::Handled(1)
    }

    /// TimerDialog 0x1a012d：分发器递减 +0x19c → 臂体显示值三选一。
    fn timer_dialog(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        if evt != EVT_TIMER_TICK {
            return DispatchRet::NoHandler(1);
        }
        let Slot3Payload::TimerTick { delta, fourcc_gate } = payload else {
            ctx.pending.push("TimerDialog 载荷缺失（TimerTick）");
            return DispatchRet::Handled(1);
        };
        let ticked = self.frame(Slot3FrameSlot::TimerGate).is_some();
        if ticked {
            let from = self.state.timer_remaining;
            let to = from - *delta;
            self.state.timer_remaining = to;
            ctx.actions.push(Slot3Action::TimerCount { from, to });
            ctx.actions.push(Slot3Action::TimerDisplay {
                value: to,
                source: TimerValueSource::Counter,
            });
            DispatchRet::Handled(1)
        } else if self.frame(Slot3FrameSlot::TimerSource).is_some() && *fourcc_gate {
            ctx.actions.push(Slot3Action::Call {
                va: 0x6f21_5560,
                args: [0; 5],
                argc: 0,
            });
            ctx.pending
                .push("FUN_6f215560 外部取值体未取证（四码命中支；显示值未生成）");
            DispatchRet::Handled(1)
        } else {
            ctx.actions.push(Slot3Action::TimerDisplay {
                value: 0.0,
                source: TimerValueSource::Zero,
            });
            DispatchRet::Handled(1)
        }
    }

    /// Multiboard 折叠/展开/重建（体见 [16]/[17]/[18]）。
    fn multiboard(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        match evt {
            EVT_MULTIBOARD_FOLD | EVT_MULTIBOARD_EXPAND => {
                let Slot3Payload::Multiboard { fourcc_gate } = payload else {
                    ctx.pending
                        .push("Multiboard 折叠/展开载荷缺失（Multiboard）");
                    return DispatchRet::Handled(1);
                };
                let fold = evt == EVT_MULTIBOARD_FOLD;
                ctx.actions.push(Slot3Action::EmitReissue {
                    evt: if fold {
                        EVT_MULTIBOARD_EXPAND
                    } else {
                        EVT_MULTIBOARD_FOLD
                    },
                });
                if fold {
                    self.push_visibility(ctx, Slot3FrameSlot::MultiboardBackdrop, false);
                    self.push_visibility(ctx, Slot3FrameSlot::MultiboardList, false);
                    paint_multiboard(ctx);
                    self.set_collapsed(ctx, true);
                    self.multiboard_host(ctx, *fourcc_gate, 1);
                    multiboard_tail(ctx, true);
                } else {
                    paint_multiboard(ctx);
                    self.push_visibility(ctx, Slot3FrameSlot::MultiboardBackdrop, true);
                    self.push_visibility(ctx, Slot3FrameSlot::MultiboardList, true);
                    self.set_collapsed(ctx, false);
                    self.multiboard_host(ctx, *fourcc_gate, 0);
                    multiboard_tail(ctx, false);
                }
                DispatchRet::Handled(1)
            }
            EVT_MULTIBOARD_REBUILD => {
                let Slot3Payload::MultiboardRebuild { gate } = payload else {
                    ctx.pending
                        .push("Multiboard 重建载荷缺失（MultiboardRebuild）");
                    return DispatchRet::Handled(1);
                };
                if *gate {
                    ctx.pending
                        .push("6f3c1420 重建体（12 槽位掩码/行色表）未逐项取证");
                    ctx.actions.push(Slot3Action::Call {
                        va: 0x6f3c_0140,
                        args: [0; 5],
                        argc: 0,
                    });
                }
                ctx.actions.push(Slot3Action::Call {
                    va: 0x6f77_1125,
                    args: [0; 5],
                    argc: 0,
                });
                DispatchRet::Handled(1)
            }
            _ => DispatchRet::NoHandler(1),
        }
    }

    fn push_visibility(&self, ctx: &mut DispatchCtx, slot: Slot3FrameSlot, shown: bool) {
        if let Some(fr) = self.frame(slot) {
            ctx.actions
                .push(Slot3Action::FrameVisibility { frame: fr, shown });
        } else {
            let why = match slot {
                Slot3FrameSlot::MultiboardBackdrop => "+0x198 MultiboardBackdrop 帧未绑定",
                _ => "+0x1a8 MultiboardListContainer 帧未绑定",
            };
            ctx.pending.push(why);
        }
    }

    fn set_collapsed(&mut self, ctx: &mut DispatchCtx, collapsed: bool) {
        self.state.multiboard_collapsed = Some(collapsed);
        ctx.actions.push(Slot3Action::StateBit {
            bit: Slot3StateBit::MultiboardCollapsed,
            value: collapsed as u32,
        });
    }

    fn multiboard_host(&mut self, ctx: &mut DispatchCtx, fourcc_gate: bool, value: u32) {
        if self.frame(Slot3FrameSlot::MultiboardHost).is_some() && fourcc_gate {
            self.state.multiboard_host_clip = Some(value);
            ctx.actions.push(Slot3Action::HostClip { value });
        } else if self.frame(Slot3FrameSlot::MultiboardHost).is_none() {
            ctx.pending.push("+0x168 宿主帧未绑定（原始帧，四码门）");
        }
    }

    /// QuestDialog 0x1a00ca/0x1a00c9/evt8/0x40060064。
    fn quest_dialog(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        match evt {
            EVT_QUEST_OPEN | EVT_QUEST_CLOSE => {
                let Slot3Payload::Quest { found } = payload else {
                    ctx.pending.push("QuestDialog 开/关载荷缺失（Quest）");
                    return DispatchRet::Handled(1);
                };
                for _ in 0..2 {
                    ctx.actions.push(Slot3Action::Call {
                        va: 0x6f3b_ef50,
                        args: [0; 5],
                        argc: 0,
                    });
                }
                ctx.pending.push("6f3bef50 体语义未取证（双调用）");
                if *found {
                    ctx.pending
                        .push("FUN_6f399450 返回对象 +0x4c=1 直写（对象未取证）");
                }
                let arg = (evt == EVT_QUEST_CLOSE) as u32;
                ctx.actions.push(Slot3Action::QuestMirrorArg { arg });
                ctx.pending.push("6f3a8050 体语义未取证（镜像实参已记录）");
                for slot in [Slot3FrameSlot::QuestFrameA, Slot3FrameSlot::QuestFrameB] {
                    if let Some(fr) = self.frame(slot) {
                        ctx.actions.push(Slot3Action::VtCall {
                            frame: fr,
                            vt: 0x12c,
                            arg: None,
                        });
                    } else {
                        ctx.pending.push(match slot {
                            Slot3FrameSlot::QuestFrameA => "+0x17c 任务帧未绑定（vt+0x12c）",
                            _ => "+0x18c 任务帧未绑定（vt+0x12c）",
                        });
                    }
                }
                DispatchRet::Handled(1)
            }
            EVT_QUEST_ITEM_CLICK => {
                ctx.actions
                    .push(Slot3Action::StackCEvent { code: 0x1a_00cb });
                ctx.actions.push(Slot3Action::VtDispatch { vt: 0x10 });
                DispatchRet::Handled(1)
            }
            EVT_QUEST_KEY => {
                let Slot3Payload::Key { code } = payload else {
                    ctx.pending.push("QuestDialog 键载荷缺失（Key）");
                    return DispatchRet::Handled(1);
                };
                match *code {
                    0x200 => {
                        ctx.actions.push(Slot3Action::Call {
                            va: 0x6f33_b500,
                            args: [0; 5],
                            argc: 0,
                        });
                        ctx.actions.push(Slot3Action::Call {
                            va: 0x6f34_f3a0,
                            args: [0; 5],
                            argc: 0,
                        });
                        ctx.actions.push(Slot3Action::Call {
                            va: 0x6f35_6e50,
                            args: [0; 5],
                            argc: 0,
                        });
                        ctx.pending.push("6f33b500/6f34f3a0 体语义未取证");
                        ctx.pending
                            .push("6f356e50 读他对象 +0x1b8/+0x1bc/+0x1c4（this 未取证）");
                        DispatchRet::Handled(1)
                    }
                    0x201 => {
                        ctx.actions.push(Slot3Action::Call {
                            va: 0x6f33_b500,
                            args: [0; 5],
                            argc: 0,
                        });
                        ctx.actions
                            .push(Slot3Action::StackCEvent { code: 0x1a_00cb });
                        ctx.actions.push(Slot3Action::VtDispatch { vt: 0x10 });
                        ctx.pending.push("6f33b500 体语义未取证");
                        DispatchRet::Handled(1)
                    }
                    _ => DispatchRet::NoHandler(0),
                }
            }
            _ => DispatchRet::NoHandler(1),
        }
    }

    /// ScriptDialog：[0xf0103,0xf010e] 项选择；越界转基类。
    fn script_dialog(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        let in_range = evt > 0xf_0102 && evt - SCRIPT_ITEM_BASE < 0xc;
        if !in_range {
            return DispatchRet::Delegated(0x6f0a_c020);
        }
        let idx = evt - SCRIPT_ITEM_BASE;
        let Slot3Payload::Script { fourcc_gate } = payload else {
            ctx.pending.push("ScriptDialog 载荷缺失（Script）");
            return DispatchRet::Handled(1);
        };
        if self.frame(Slot3FrameSlot::ScriptFrame).is_some() && *fourcc_gate {
            self.state.script_item_index = Some(idx);
            ctx.actions
                .push(Slot3Action::ScriptItemIndex { index: idx });
        } else if self.frame(Slot3FrameSlot::ScriptFrame).is_none() {
            ctx.pending.push("+0x16c 脚本帧未绑定（原始帧，四码门）");
        }
        ctx.actions.push(Slot3Action::VtDispatch { vt: 0xd0 });
        ctx.actions.push(Slot3Action::Call {
            va: 0x6f34_f3a0,
            args: [0; 5],
            argc: 0,
        });
        ctx.actions.push(Slot3Action::Call {
            va: 0x6f35_6e50,
            args: [0; 5],
            argc: 0,
        });
        ctx.pending.push("6f222600 体语义未取证（项选择）");
        ctx.pending.push("6f34f3a0 体语义未取证");
        ctx.pending
            .push("6f356e50 读他对象 +0x1b8/+0x1bc/+0x1c4（this 未取证）");
        DispatchRet::Handled(1)
    }

    /// CinematicPanel evt0 → 6f392740；evt1 → 6f3afbb0(+0x1b4,0,0)。
    fn cinematic_panel(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        _payload: &Slot3Payload,
    ) -> DispatchRet {
        match evt {
            0 => {
                ctx.actions.push(Slot3Action::Call {
                    va: 0x6f39_2740,
                    args: [0; 5],
                    argc: 0,
                });
                ctx.pending.push("6f392740 体语义未取证");
                DispatchRet::Handled(1)
            }
            1 => {
                if let Some(fr) = self.frame(Slot3FrameSlot::CinematicFrame) {
                    ctx.actions.push(Slot3Action::Call {
                        va: 0x6f3a_fbb0,
                        args: [fr.0 as i32, 0, 0, 0, 0],
                        argc: 3,
                    });
                    ctx.pending
                        .push("6f3afbb0 体语义未取证（过场对白帧实参已记录）");
                } else {
                    ctx.pending.push("+0x1b4 过场帧未绑定（原始帧）");
                }
                DispatchRet::Handled(1)
            }
            _ => DispatchRet::NoHandler(1),
        }
    }
}
