//! 施加与驱动方法族：装载首施加、逐单位施加、到期泵与站点复位。

use super::*;

impl UnitCommandRuntime {
    /// 装载首施加：订单点→地图域钳制（FUN_6f02f150）→apply_step。
    /// 返回=吸附臂触发（到达判据）。
    pub(super) fn loader_apply(&mut self, unit: u32, order_id: u32, point: [f32; 2]) -> bool {
        let target = map_domain_clamp(point, &self.cells);
        let fire_t = self.world_t;
        self.apply_for_unit(unit, order_id, target, fire_t)
            .unwrap_or(false)
    }

    /// 对一单位执行一次施加（FUN_6f773bf0 执行侧+fba0 全序）。
    ///
    /// comp+0x1c／+0x20 两指针槽以条目 serial 身份持有（增补四事实W——
    /// 预步、重臂、摘链均按 serial 定位，Vec 弹出不再漂移）；provider 锚帧由
    /// 仿射写尾同步（C10）。返回=吸附臂触发。
    fn apply_for_unit(
        &mut self,
        unit: u32,
        order_id: u32,
        target: [f32; 2],
        fire_t: f32,
    ) -> Option<bool> {
        let cells = self.cells;
        let node = ClockNode {
            anchor: fire_t,
            anchor_frame: 0,
            rate: 0.0,
        };
        let UnitCommandRuntime { units, queue, .. } = self;
        let st = units.get_mut(&unit)?;
        if st.removed {
            return None;
        }
        let args = ApplyArgs {
            opx: st.comp.z_basis,
            speed: st.speed,
            target: [target[0], target[1], st.comp.z_target],
            p4: cells.p4,
            p5: cells.p5,
            comp_id: unit,
        };
        let ApplyOutcome { snapped, .. } = apply_step(
            &mut st.comp,
            &mut st.provider,
            queue,
            &node,
            &args,
            &cells.motion,
        );
        let _ = order_id;
        Some(snapped)
    }

    // ── 驱动（FUN_6f02eef0 到期批处理+FUN_6f036f10 walker〔comp 队列=族3，
    // WS12 复钉/WS15 勘正〕+延迟体） ──

    /// 一次驱动（AsyncIdle 到期批处理门开时调用；t=秒域帧增量）。
    ///
    /// 序：世界帧时钟 +=t→泵（FUN_6f02eef0：宿主门+快环量子切分+尾段；本
    /// 模型单队列——队选位 [comp+0x14] bit31 的 mgr+0xbc/mgr+0x110 分流=
    /// 单队列承载注记〔E-0284 G11 负观察定谳：OR×6+BTS×6 十二形全库
    /// 零命中=无独立置位站，单队列承载维持〕。增补四 C7：默认 comp 队列在
    /// 引擎里由 GameTick 门体驱动、不切量子——缺省 `quantum=299.0` 使快环
    /// 零轮，与该位形等价）→walker 弹出到期（FUN_6f036f10）→派发门分类
    /// （FUN_6f037140）→vt+0x48 目标体→延迟体（FUN_6f6b2480：计数递减→
    /// 终局/再施加，见 `motion_exec::deferred_step`——读订单点→地图域钳制→
    /// 再施加→尾发射 FUN_6f039010(0xd019c,id)）→到达脱离判定（吸附+
    /// 脱离双门产品承载）。每轮点火时刻=该轮 walk 的 now（帧内精确）。
    pub fn drive(&mut self, host_gate_3c: u32, t: f32) {
        if host_gate_3c != 0 {
            self.journal.push(MotionChainRow::Pump(PumpStep::GateSkip));
            return;
        }
        // 暂停门（[queue+0x4c]&1）：世界帧时钟随暂停冻结——引擎位形=时钟
        // 停摆（E-0213 PAUSED→时钟泵跳过）⇒syn 外插冻结、walker 零动作。
        if self.queue.paused() {
            return;
        }
        let cells = self.cells.motion;
        let t_end = soft_add(self.world_t, t);
        self.world_t = t_end;
        let mut t_rem = t;
        // 退化守卫：quantum ≤ 零元（未供给 cell 的默认位形）不切量子——
        // 直接走尾段单步（引擎运行期值恒正；产品防默认位形死循环）。
        while cells.quantum > cells.zero_cell && t_rem > cells.quantum {
            let fired = self.queue.walk(cells.quantum, &cells);
            t_rem = soft_sub(t_rem, cells.quantum);
            self.journal
                .push(MotionChainRow::Pump(PumpStep::QuantumRound(vec![
                    fired.len()
                ])));
            let fire_t = soft_sub(t_end, t_rem);
            self.process_fired(fired, fire_t);
        }
        if !(t_rem < cells.zero_cell) {
            let fired = self.queue.walk(t_rem, &cells);
            self.journal
                .push(MotionChainRow::Pump(PumpStep::TailRemainder(vec![
                    fired.len()
                ])));
            let fire_t = t_end;
            self.process_fired(fired, fire_t);
        } else {
            self.journal
                .push(MotionChainRow::Pump(PumpStep::TailBelowZero));
        }
    }

    /// 弹出条目处理（派发门 FUN_6f037140＋vt+0x48 目标体＋延迟体
    /// FUN_6f6b2480 再施加承载＋尾发射）。
    fn process_fired(&mut self, fired: Vec<QueueEntry>, fire_t: f32) {
        let cells = self.cells;
        let node = ClockNode {
            anchor: fire_t,
            anchor_frame: 0,
            rate: 0.0,
        };
        for e in fired {
            match dispatch_outcome(&e) {
                DispatchOutcome::SuppressedOld => {
                    self.journal
                        .push(MotionChainRow::SuppressedOld { unit: e.comp });
                }
                DispatchOutcome::Fired | DispatchOutcome::FiredReinsert => {
                    let unit = e.comp;
                    // bit0 置（周期位）∧bit16 清→派发后重插臂 FUN_6f0364c0
                    // （增补四已转录）；运动定时条目 bit0 恒 0，本链不可达。
                    let reinsert = matches!(dispatch_outcome(&e), DispatchOutcome::FiredReinsert);
                    let UnitCommandRuntime {
                        units,
                        queue,
                        journal,
                        ..
                    } = self;
                    let Some(st) = units.get_mut(&unit) else {
                        continue;
                    };
                    // vt+0x48 目标体（FUN_6f120440；增补四 C6＋增补五 C16）。
                    // 本链条目只有定时条目（argc=0）与 'e~jp' 后续请求条目
                    // （argc=fourCC）：后者走第二支——摘 comp+0x20 槽＋通知。
                    let outcome = vt48_dispatch(
                        &e,
                        unit,
                        &mut st.comp,
                        Some(&mut st.provider),
                        queue,
                        &node,
                        &cells.motion,
                    );
                    match outcome {
                        Vt48Outcome::Prestep(pre) => {
                            journal.push(MotionChainRow::DueTargetPrestep {
                                unit,
                                follow_up: pre.follow_up_created,
                            });
                        }
                        Vt48Outcome::DetachNotify { detached, notify } => {
                            journal.push(MotionChainRow::DueSchedDetachNotify {
                                unit,
                                code: e.argc,
                                detached,
                                notify,
                            });
                            // 非定时条目：到此为止（不重臂、不再施加、不发射）。
                            continue;
                        }
                    }
                    if reinsert {
                        let mut again = e;
                        self.queue.reinsert_364c0(&mut again);
                        continue;
                    }
                    // —— 延迟体再施加的产品承载（CMissileBounce +0xBC，节拍
                    // 未证；见模块头注）——
                    let order = st.order.clone();
                    let removed = st.removed;
                    self.journal.push(MotionChainRow::DueFired {
                        unit,
                        order_id: order.current_id,
                        world_t: fire_t,
                    });
                    if removed {
                        continue;
                    }
                    if order.current_id == ORDER_NONE {
                        // 记录空：目标解析 miss→vt+0xa8 终局（E-0284 G8
                        // 定谳：FUN_6f6b36a0 形 miss 支）；this vt+0xa0
                        // 自带点回退仅存于目标点选取段（iVar4==0 支），
                        // 记录消解后不再施加。
                        self.detach(unit);
                        continue;
                    }
                    let Some(point) = order.point else {
                        // 无点订单（hold/驻守族）：停走承载=复位站
                        // 6f11da90（E-0261；stop 同门），不位移。（原
                        // 「行为带 6f651920」引用经 E-0284 增补二 G3 判读
                        // 勘正退役：6f651920=AUPlacement 放置批量体。）
                        self.reset_station(unit);
                        continue;
                    };
                    if !self.units.get(&unit).is_some_and(|s| s.speed > 0.0) {
                        // R-UM-1 沿留承载：零/负速不施加不位移；脱离防 1e-4
                        // 空转（速度恢复后经新订单重启）。
                        self.journal.push(MotionChainRow::ZeroSpeedHeld {
                            unit,
                            order_id: order.current_id,
                        });
                        self.detach(unit);
                        continue;
                    }
                    let target = map_domain_clamp(point, &self.cells);
                    let snapped = self.apply_for_unit(unit, order.current_id, target, fire_t);
                    // 尾发射（FUN_6f039010(this,0xd019c,id)）。
                    self.journal.push(MotionChainRow::MotionEventEmitted {
                        unit,
                        key: KEY_MOTION_EVENT,
                        order_id: order.current_id,
                    });
                    if snapped == Some(true) {
                        // 到达：吸附（位置=目标、vel=0）+脱离双门产品承载；
                        // 记录消解（行为带 G3 未档——张力如实登记）。
                        let pos = self.position_at(unit, fire_t).unwrap_or(target);
                        self.detach(unit);
                        self.journal.push(MotionChainRow::ArrivalDetached {
                            unit,
                            position: pos,
                        });
                        if let Some(st) = self.units.get_mut(&unit) {
                            st.order.current_id = ORDER_NONE;
                            st.order.point = None;
                        }
                    }
                }
            }
        }
    }

    /// 脱离（到达/消解：该单位的**定时条目**撤队＋comp+0x1c 清）。后续请求
    /// 条目（comp+0x20，键 'e~jp'）不撤——引擎里无到达即取消它的证据，留到
    /// 到期走 vt+0x48 第二支（摘 comp+0x20 槽＋监听者通知，增补五 C16；journal
    /// 行 `DueSchedDetachNotify`）；本槽 `sched_entry` 脱离时不清（仅
    /// FUN_6f11e040 摘）。
    fn detach(&mut self, unit: u32) {
        self.queue
            .entries
            .retain(|e| !(e.comp == unit && e.slot == EntrySlot::Timer));
        self.queue.next_due = self
            .queue
            .entries
            .first()
            .map(|e| e.due)
            .unwrap_or(f32::MAX);
        if let Some(st) = self.units.get_mut(&unit) {
            st.comp.timer_entry = None;
        }
    }

    // ── 复位站/移除/暂停（FUN_6f11da90/E-0264 停单/queue+0x4c bit0） ──

    /// 复位站（FUN_6f11da90；**this=provider**——增补五事实 AE.3：四调用站 this
    /// 均＝provider，勘正候选 14 成立；落码契约 C17）：`bf30(prov,{零元−vel},1)`
    /// 再锚定＋速度清零→`[prov+0xc4]`／`[prov+0xc0]`←零元→按实参的后续支。
    ///
    /// **承载位形（行为不改）**：`+0xc0/+0xc4` 是 **provider 字段**，不是 comp
    /// 快照槽（R35 的读法——asm `mov [ebx+0xc4]` 的 ebx 是 this=provider）；产品
    /// 现把这次清零落在 `comp.snap_slots`、持有者旗记在 `owner_flag`，本刀只改
    /// 注记——改承载＝行为面变更，另立。待发条目撤队=停走的产品承载（引擎触发
    /// 链=行为带 G3 未档）。
    pub fn reset_station(&mut self, unit: u32) {
        let world_t = self.world_t;
        let cells = self.cells.motion;
        let node = ClockNode {
            anchor: world_t,
            anchor_frame: 0,
            rate: 0.0,
        };
        let Some(st) = self.units.get_mut(&unit) else {
            return;
        };
        if st.removed {
            return;
        }
        let base = st.provider.affine_write([0.0, 0.0], &node, &cells, false);
        let d = [
            soft_sub(cells.zero_cell, st.provider.vel[0]),
            soft_sub(cells.zero_cell, st.provider.vel[1]),
        ];
        st.provider.vel = [
            soft_add(st.provider.vel[0], d[0]),
            soft_add(st.provider.vel[1], d[1]),
        ];
        st.provider.anchor = world_t;
        // 承载位形未改（见函数档注）：引擎写的是 provider +0xc0/+0xc4。
        st.comp.snap_slots = [cells.zero_cell; 2];
        st.owner_flag |= RESET_OWNER_FLAG;
        self.journal
            .push(MotionChainRow::ResetStation { unit, base });
        // 待发条目撤队（停走产品承载）；comp+0x1c 清（+0x20 后续请求槽沿引擎
        // 语义不清——仅 FUN_6f11e040 摘）。
        self.queue.entries.retain(|e| e.comp != unit);
        self.queue.next_due = self
            .queue
            .entries
            .first()
            .map(|e| e.due)
            .unwrap_or(f32::MAX);
        st.comp.timer_entry = None;
    }

    /// 单位移除（死亡/销毁：E-0264 死亡处理器「停单」+订单队列清空面）。
    ///
    /// 序=复位站（速度清零+再锚定）→removed 位置（后续 drive 零效、位置
    /// =最后值、接单面照常记录域但零执行）。
    pub fn remove_unit(&mut self, unit: u32) {
        self.reset_station(unit);
        if let Some(st) = self.units.get_mut(&unit) {
            st.removed = true;
            st.order = CUnitOrderRecord::default();
        }
        self.journal.push(MotionChainRow::UnitRemoved { unit });
    }

    /// 暂停门（[queue+0x4c] bit0；walker 暂停门=零动作）。写方链=E-0213
    /// 暂停主通路（PLAYING→PAUSING→turn 边界→PAUSED）——产品=调用方
    /// 显式翻转。
    pub fn set_paused(&mut self, paused: bool) {
        if paused {
            self.queue.flags_4c |= 1;
        } else {
            self.queue.flags_4c &= !1;
        }
        self.journal.push(MotionChainRow::PauseGateSet { paused });
    }
}
