//! 接单方法族：点单/立即单消费、环回退修正与单员接单收尾。

use super::*;
use crate::script_runtime::tick_exec::TickExecCore;
use crate::world_runtime::motion_walk::UnitWalkRuntime;
use crate::world_runtime::unit_attrs::predicates::is_unit_in_range_xy;
use crate::world_runtime::unit_orders::ORDER_ATTACK;

impl UnitCommandRuntime {
    /// E-0257: an explicit attack retains its widget for subsequent range checks.
    pub(crate) fn consume_attack_target(
        &mut self, unit: u32, widget: i32, point: [f32; 2], range: f32,
    ) {
        let Some(state) = self.units.get_mut(&unit) else { return };
        if push_point_order(&state.masks, &mut state.order, ORDER_ATTACK, point[0], point[1])
            == OrderIntake::Accepted
        {
            self.attack_targets.insert(unit, AttackPursuit { widget, range, aim: None });
        }
    }

    pub(crate) fn advance_attack_pursuit(
        &mut self,
        core: &TickExecCore,
        wire: &crate::world_runtime::motion_wire::MotionWireState,
        walk: &std::cell::RefCell<UnitWalkRuntime>,
    ) {
        // Collect positions before borrowing the walk provider mutably.
        let position = |unit| {
            let record = core.units().get(&unit)?;
            (!record.removed && record.flags_5c & 0x100 == 0)
                .then(|| core.unit_position(unit)).flatten()
        };
        self.attack_targets.retain(|&unit, pursuit| {
            let live_positions = wire.script_handle(unit).and_then(position).zip(position(pursuit.widget));
            let Some((from, to)) = live_positions else {
                walk.borrow_mut().reset_station(unit);
                return false;
            };
            if is_unit_in_range_xy(from, to[0], to[1], pursuit.range) {
                pursuit.aim = None;
                let mut walk = walk.borrow_mut();
                if walk.cluster_present(unit) {
                    walk.reset_station(unit);
                }
            } else if self.units.get(&unit).is_some_and(|state| state.speed > 0.0) {
                let mut walk = walk.borrow_mut();
                let aim_in_range = pursuit.aim.is_some_and(|aim| {
                    is_unit_in_range_xy(aim, to[0], to[1], pursuit.range)
                });
                if (!aim_in_range || !walk.cluster_present(unit)) && walk.issue_move(unit, to) {
                    pursuit.aim = Some(to);
                }
            }
            true
        });
    }

    // ── 接单（消费带模型层：CGroup 广播语义） ────────────────────────

    /// 点单命令消费，受理的移动单交给弹道步进模型。
    pub fn consume_point_command(
        &mut self,
        order_id: u32,
        x: f32,
        y: f32,
        units: &[u32],
    ) -> Vec<(u32, OrderIntake)> {
        self.consume_point_command_with_walk(order_id, x, y, units, None)
    }

    /// 选组广播 FUN_6f2110e0→FUN_6f216530→FUN_6f680620。正式本地开局
    /// 供给行走链，将受理并校正的移动单交给 FUN_6f03d3e0 的实现。
    pub(crate) fn consume_point_command_with_walk(
        &mut self,
        order_id: u32,
        x: f32,
        y: f32,
        units: &[u32],
        mut walk: Option<&mut UnitWalkRuntime>,
    ) -> Vec<(u32, OrderIntake)> {
        if self.domain_face.is_some() && order_id == ORDER_MOVE && units.len() > 1 {
            // 域面多员：编队布点改写（FUN_6f8ad6e0 逐员）+环回退修正。
            return self.consume_point_command_domain(order_id, x, y, units, walk);
        }
        // 单员：域面在场=环回退修正（FUN_6f11b410→FUN_6f0f6940）；缺席=恒等。
        let mut out = Vec::with_capacity(units.len());
        for &unit in units {
            let outcome = match self.units.get_mut(&unit) {
                Some(st) => push_point_order(&st.masks, &mut st.order, order_id, x, y),
                None => continue,
            };
            let correction = self.ring_correct([x, y]);
            out.push(self.intake_one(
                unit,
                order_id,
                [x, y],
                outcome,
                correction,
                walk.as_deref_mut(),
            ));
        }
        out
    }

    /// 域面多员路径：编队布点逐员改写（FUN_6f8ad6e0）→逐员环回退修正
    /// （FUN_6f0f6940）→接单+装载。席位/旗退支=该员不投单（如实）。
    fn consume_point_command_domain(
        &mut self,
        order_id: u32,
        x: f32,
        y: f32,
        units: &[u32],
        mut walk: Option<&mut UnitWalkRuntime>,
    ) -> Vec<(u32, OrderIntake)> {
        let face = self.domain_face.clone().expect("域面在场");
        let leader = units[0];
        let leader_pos = self
            .order_position(leader, walk.as_deref())
            .unwrap_or([x, y]);
        let ctx = GroupOrderContext {
            leader_rect_default: face.leader_rect_default,
            leader_owner: face.leader_owner,
            leader_position: leader_pos,
            manager_provider_position: leader_pos,
            selection_anchor: None,
            selection_focus: None,
            seat: None,
            current_order_target: None,
            point_default: self.cells.motion.zero_cell,
            formation_flag: face.formation_flag,
        };
        let mut oracle = GridPlacementOracle {
            grid: &face.grid,
            origin: face.origin,
            dims: face.engine_dims,
            query_mask: face.query_mask,
        };
        let mut out = Vec::with_capacity(units.len());
        for &unit in units {
            // 布点改写链（leader_arg==this 键=调用方约定：首员=组长）。
            let member = MemberOrderFields {
                unit: UnitRef::new(
                    unit,
                    self.order_position(unit, walk.as_deref())
                        .unwrap_or([0.0, 0.0]),
                    0,
                    0,
                ),
                flags_20: 0,
                current_order: self
                    .units
                    .get(&unit)
                    .map_or(ORDER_NONE, |s| s.order.current_id),
                gate_5c: 0,
                field_200: 0,
                field_194: 0,
                stored_point: [self.cells.motion.zero_cell; 2],
            };
            let target = match group_member_order(
                &member,
                order_id,
                Some(leader),
                Some(leader),
                x,
                y,
                &ctx,
                &mut oracle,
            ) {
                MemberOrderOutcome::Dispatched { target, .. } => Some(target),
                MemberOrderOutcome::SeatIssued { .. } => Some([x, y]),
                MemberOrderOutcome::NotIssued(_) => None,
            };
            let Some(target) = target else {
                // 旗退/当前单退支：该员不投单（引擎如实）。
                continue;
            };
            let outcome = match self.units.get_mut(&unit) {
                Some(st) => push_point_order(&st.masks, &mut st.order, order_id, x, y),
                None => continue,
            };
            let correction = self.ring_correct(target);
            let one = self.intake_one(
                unit,
                order_id,
                target,
                outcome,
                correction,
                walk.as_deref_mut(),
            );
            out.push(one);
        }
        out
    }

    fn order_position(&self, unit: u32, walk: Option<&UnitWalkRuntime>) -> Option<[f32; 2]> {
        walk.filter(|w| w.is_engaged(unit))
            .and_then(|w| w.position_world(unit))
            .or_else(|| self.position(unit))
    }

    /// 环回退目标修正（FUN_6f11b410→FUN_6f0f6940 产品面；格面缺席=恒等）。
    fn ring_correct(&self, point: [f32; 2]) -> ([f32; 2], bool) {
        let Some(face) = &self.domain_face else {
            return (point, false);
        };
        let args = RingFallbackArgs {
            target: point,
            target_bounds_max: face.target_bounds_max,
            body_mode: face.body_mode,
            speed_form: face.speed_form,
            thresholds: face.thresholds,
            budget: face.budget,
            predicate: None,
            output_form: face.output_form,
            wall_offset_pair: face.wall_offset_pair,
        };
        let mut flag = 0u32;
        let mut probe = WalkabilityProbe::new(&face.grid, face.query_mask);
        let to_cell = |wx: f32, wy: f32| {
            world_to_grid(
                wx,
                wy,
                face.origin[0],
                face.origin[1],
                face.engine_dims.0,
                face.engine_dims.1,
            )
            .map(|(c, r)| (c as i64, r as i64))
        };
        match ring_fallback(&args, &mut flag, &mut probe, &to_cell) {
            RingFallbackResult::TargetDirect(p)
            | RingFallbackResult::RingPoint(p)
            | RingFallbackResult::WallOffset(p) => (p, false),
            // 放弃站（预算耗尽）：回调 0=装载中止（FUN_6f11b550 返 0 形）；
            // 目标不改动（不伪造回退点）。
            RingFallbackResult::GiveUp => (point, true),
            // 模式 0 未证臂：结构化不位移判定（同模块口径）。
            RingFallbackResult::UnprovenArm => (point, true),
        }
    }

    /// 点单命令消费（目标修正+装载；FUN_6f11b410 下单路径产品面）。
    ///
    /// `correct` = 环回退修正闭包（`order_validation::ring_fallback` 组装=
    /// 调用方；`(corrected, gave_up)`——gave_up=true=放弃站〔预算耗尽〕，
    /// 返回点=贴墙近似/环上格点两形）。受理且移动族→修正→装载首施加。
    pub fn consume_point_command_with_probe(
        &mut self,
        order_id: u32,
        x: f32,
        y: f32,
        units: &[u32],
        correct: &mut dyn FnMut(u32, [f32; 2]) -> ([f32; 2], bool),
    ) -> Vec<(u32, OrderIntake)> {
        let mut out = Vec::with_capacity(units.len());
        for &unit in units {
            let outcome = match self.units.get_mut(&unit) {
                Some(st) => push_point_order(&st.masks, &mut st.order, order_id, x, y),
                None => continue,
            };
            let correction = correct(unit, [x, y]);
            out.push(self.intake_one(unit, order_id, [x, y], outcome, correction, None));
        }
        out
    }

    /// 单员接单收尾（修正 journal+零速门+装载；gave_up=装载中止——
    /// FUN_6f11b550 返 0 形：回调败=下单带不装载，单位不动）。
    fn intake_one(
        &mut self,
        unit: u32,
        order_id: u32,
        original: [f32; 2],
        outcome: OrderIntake,
        (corrected, gave_up): ([f32; 2], bool),
        walk: Option<&mut UnitWalkRuntime>,
    ) -> (u32, OrderIntake) {
        let speed_ok = self.units.get(&unit).is_some_and(|s| s.speed > 0.0);
        let not_removed = self.units.get(&unit).is_some_and(|s| !s.removed);
        if outcome == OrderIntake::Accepted {
            self.attack_targets.remove(&unit);
        }
        // E-0257 增补八：空 widget 的 attack 经 0xd016b 进入单位行走链。
        let loads_motion = order_id == ORDER_MOVE || (order_id == ORDER_ATTACK && walk.is_some());
        if outcome == OrderIntake::Accepted && loads_motion && !speed_ok {
            // R-UM-1 沿留承载：零/负速不装载（零臂+吸附合成面未闭，不瞬移）。
            self.journal
                .push(MotionChainRow::ZeroSpeedHeld { unit, order_id });
        }
        let load = outcome == OrderIntake::Accepted
            && loads_motion
            && speed_ok
            && not_removed
            && !gave_up;
        if corrected != original {
            self.journal.push(MotionChainRow::TargetCorrected {
                unit,
                from: original,
                to: corrected,
                gave_up,
            });
        }
        if gave_up {
            self.journal.push(MotionChainRow::CantPath {
                unit,
                fallback: original,
            });
        }
        if load {
            if let Some(walk) = walk {
                walk.issue_move(unit, corrected);
            } else {
                let snapped = self.loader_apply(unit, order_id, corrected);
                self.journal.push(MotionChainRow::LoaderApplied {
                    unit,
                    order_id,
                    snapped,
                });
            }
        }
        self.journal.push(MotionChainRow::Intake {
            unit,
            point_intake: true,
            order_id,
            outcome: outcome.clone(),
        });
        (unit, outcome)
    }

    /// 立即单命令消费（FUN_6f2163f0→FUN_6f680540；stop〔0xd0004——注册表
    /// 定谳 WSIM-EV13 R256〕死亡门活臂受理不入队→复位站 6f11da90 停走——
    /// 行为带触发链 G3 未档，机制体已转录承载）。
    pub fn consume_immediate_command(
        &mut self,
        order_id: u32,
        units: &[u32],
    ) -> Vec<(u32, OrderIntake)> {
        self.consume_immediate_command_with_walk(order_id, units, None)
    }

    /// Consume an immediate order and reset the active walking provider on stop/hold.
    pub fn consume_immediate_command_with_walk(
        &mut self,
        order_id: u32,
        units: &[u32],
        mut walk: Option<&mut UnitWalkRuntime>,
    ) -> Vec<(u32, OrderIntake)> {
        let mut out = Vec::with_capacity(units.len());
        for &unit in units {
            let outcome = match self.units.get_mut(&unit) {
                Some(st) => push_immediate_order(st.death_flags_5c, &mut st.order, order_id).0,
                None => continue,
            };
            if outcome == OrderIntake::Accepted
                && matches!(order_id, ORDER_STOP | super::super::unit_orders::ORDER_HOLD)
            {
                // stop（0xd0004 死亡门活臂受理不入队）与 hold（0xd0019 立即
                // 集写记录——id 定谳＝E-0250 事实K 注册表收口〔WSIM-EV13
                // R256〕）的停走触发同属行为带 6f651920（G3 未档）——机制体
                // =复位站 6f11da90 同一承载（不位移）；hold 记录域保持（点
                // 残留=引擎写方未证，不代清）。
                self.attack_targets.remove(&unit);
                self.reset_station(unit);
                if let Some(walk) = walk.as_deref_mut() {
                    walk.reset_station(unit);
                }
            }
            self.journal.push(MotionChainRow::Intake {
                unit,
                point_intake: false,
                order_id,
                outcome: outcome.clone(),
            });
            out.push((unit, outcome));
        }
        out
    }

    // ── 装载即时首施加（FUN_6f6b2c70→FUN_6f6b6700→FUN_6f773bf0→fba0） ──
}
