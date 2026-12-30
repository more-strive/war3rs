//! 定时器 native 与触发器事件注册。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::trigger_events::{
    self, enum_arg_index, registration_native, PlayerChatMatch, TriggerEventReject,
};
use crate::tick_consumers::{
    create_timer_e0231, get_expired_timer_e0231, timer_start_e0231, GetExpiredTimerOutcome,
};
use crate::world_runtime::softfloat::soft_sub;

use super::super::{FireTarget, TimerObject, TriggerJournalOp, HEVENT_HANDLE_BASE};
use super::{
    handle_arg, handle_slot, null_slot, player_slot_of, real_arg, unsupported, TickExecCore,
};

impl TickExecCore {
    /// FUN_6f2148d0（E-0231 增补（JGAP-EV）Q3）elapsed 读数核；remaining
    /// 读面深体＝FUN_6f215560（E-0231 增补（TIMER-ELAPSED-EV）①，全体
    /// 0x6f215560..0x6f21558d 21 条已闭）。
    ///
    /// 解析门＝`TickExecCore.timers`（CreateTimer 产物表）命中；miss→0.0f
    /// （0x6f1f8f50 入口 null→EAX=0 同形）。运行支门＝`[this+0x30]`(node)≠0
    /// ∧`[node+0x12]`bit0==0（产品=`rec.running`）→转发 `[this+0x24]`
    /// CAgentTimerExtended vt+0x18（slot6）形＝`remaining =
    /// soft_sub(due_time, family_now())`（`[node+4] − [时间源+0x40]`，时间源
    /// ＝族管理器单例 `[0x6fbb82bc]`+0x40）→`elapsed =
    /// soft_sub(timeout, remaining)`（vt+0x1c＝slot4−slot6，同软减
    /// 0x6f0528b0）。**暂停/未启动支＝FUN_6f215560 0x6f215584..0x6f21558d
    /// 单条 dword 直拷 `*out←[this+0x50]`（零算术零钳零位转换）**＝产品
    /// `rec.paused_remaining` 裸读＋外层软减 `soft_sub([+0x48], ·)`＝
    /// FUN_6f2148d0 暂停支同形。体内零钳形——负值原样保留（与
    /// `TimerExtRecord::remaining/elapsed` 的 E-0327 对拍钳位分立）。
    /// **未启动位型面（emu T2 钉）**：ctor `[+0x48]=[+0x50]=0.0f` →
    /// elapsed=soft_sub(0,0)=**−0.0f（位型 0x80000000）**＝引擎真值（软减
    /// 0−0 边界；数值==0.0 等价）——产品软核 `soft_addsub` ea==0→return
    /// bbits 位级同形复刻。`live_remaining_override`＝vt+0x18 显式注入面，
    /// 沿用既有约定。
    fn timer_elapsed_e0231(&self, handle: i32) -> f32 {
        if !self.timers.contains_key(&handle) {
            return 0.0;
        }
        let Some(rec) = self.player_trig_geom.timers_units.timer_ext.get(&handle) else {
            // CreateTimer 产物未 TimerStart＝引擎 ctor 0x6f201630 初值面
            // （E-0231 增补（TIMER-ELAPSED-EV）：[+0x48]=[+0x50]=
            // [0x6fbb81d4]=0.0f，emu T1 位级；非解析门 miss——句柄已解析，
            // null→EAX=0 位型仅 null 句柄面）：elapsed=soft_sub(0,0)=
            // −0.0f 位型 0x80000000（emu T2）。
            return soft_sub(0.0, 0.0);
        };
        let remaining = if rec.running {
            match rec.live_remaining_override {
                Some(ov) => ov,
                // 分层链相位（word[+0x16]≠0）＝slot6 主臂分层形（TIMER-EV2
                // ⑥ emu E2 位级）；word==0＝尾臂基类 due−堆钟（FUN_6f215560
                // →slot6 尾臂 0x6f0438c0 同形）。
                None if rec.tier_remaining_016 != 0 => {
                    rec.slot6_remaining_layered(self.family_now())
                }
                None => soft_sub(rec.due_time, self.family_now()),
            }
        } else {
            rec.paused_remaining
        };
        soft_sub(rec.timeout, remaining)
    }

    pub(super) fn call_timers(
        &mut self,
        name: &str,
        args: &[Slot],
    ) -> Option<Result<Slot, NativeUnsupported>> {
        Some(match name {
            // PauseTimer 0x6f1f1b00（E-0269 补记九/十：门 FUN_6f1d0dd0
            // miss→静默；核 6f2227f0=vt+0x4c(node,1) 队列挂起——产品=
            // paused 旗+到期抑制〔fire 路径门〕；周期重臂抑制=沿留）。
            "PauseTimer" => {
                let h = handle_arg(args, 0);
                if let Some(t) = self.timers.get_mut(&h) {
                    t.paused = true;
                    crate::script_runtime::player_trig_geom_natives::sync_legacy_timer_pause(
                        self, h,
                    );
                }
                Ok(null_slot())
            }

            // FUN_6f25cce0→FUN_6f0437e0(timeout,0x80204,trigger,periodic,0)
            // （增补P M②）：注册链五步中的①型门/③值域门经 registry；
            // ②④步=引擎源对象挂接——产品面=族1 节点+隐式源句柄（注册产物
            // Hevent=源句柄承载）。
            "TriggerRegisterTimerEvent" => {
                let t = handle_arg(args, 0);
                let timeout = real_arg(args, 1);
                let periodic = args.get(2).map(|s| s.value != 0).unwrap_or(false);
                let rec = match self
                    .registry
                    .register(&self.host, name, t, None, None, None)
                {
                    Ok(rec) => rec,
                    Err(_) => {
                        // ①型门拒（Q1：0x6f1f9d60 继承形 null 支直 ret，
                        // EAX=解析器 null=0＝空事件句柄；门后零写副作用）。
                        // 本名恒在表（UnknownNative 不可达）、对象参数族无值域
                        // 门——可达拒=型门独一；返回值映射在 native 边界，底层
                        // TriggerEventReject::TriggerNotResolved 门沿守。
                        self.journal_push(TriggerJournalOp::RegistrationRejected {
                            native: "TriggerRegisterTimerEvent",
                            va: registration_native("TriggerRegisterTimerEvent")
                                .expect("注册族表内名")
                                .va,
                        });
                        return Some(Ok(handle_slot(0)));
                    }
                };
                let source = self.alloc_timer_handle();
                let seq = self.next_node_seq();
                // 触发器通道（FUN_6f25cce0 注册体；E-0264 增补十二裁定＝订阅
                // 容器 CTimerEventReg+0x34 内嵌 CAgentTimerExtended——与
                // TimerStart 同一 slot2 体 0x6f0430d0，层装填/eps 钳同形）。
                let face =
                    timer_start_e0231(self.family_now(), timeout, periodic, seq, true, false);
                let due = face.node.due_04;
                self.targets.insert(
                    seq,
                    FireTarget::Trigger {
                        trigger: t,
                        source_handle: source,
                    },
                );
                self.timer_domain.insert(0, face.node);
                self.journal_push(TriggerJournalOp::Registered {
                    native: "TriggerRegisterTimerEvent",
                    key: rec.key,
                    trigger: t,
                    handle: source,
                });
                self.journal_push(TriggerJournalOp::Family1Armed {
                    node_seq: seq,
                    due,
                    periodic,
                });
                Ok(handle_slot(source))
            }
            // 注册族其余 20 名（e0211p §2 五步同构）：①型门/③值域门经
            // FUN_6f1fa060（Htrigger;Hunit;Hunitevent)Hevent：型门（单位解析
            // FUN_6f1d1550 失败返 0 面=世界单位域缺席不建模 Y-②——源句柄
            // 不验证，与 catch-all 其余注册族记录面同形）
            // FUN_6f1d1410+单位解析 FUN_6f1d1550（失败**返 0 非错**）→
            // **unitevent 值域门**（0x34..=0x58 ∪ 0x119..=0x129——体级范围
            // 转录；common.j EVENT_UNIT_DEATH=53/ATTACKED=62 域内对合）→
            // FUN_6f25ce40(trigger,unit,**event+0x80200**,0)（=M② 注册族
            // 同构键式）→FUN_6f278a00+FUN_6f2651d0(0,1)——返事件句柄。
            "TriggerRegisterUnitEvent" => {
                let t = handle_arg(args, 0);
                let u = handle_arg(args, 1);
                let event = handle_arg(args, 2);
                let _ = u;
                let in_domain = (0x34..=0x58).contains(&event) || (0x119..=0x129).contains(&event);
                if !in_domain {
                    return Some(Ok(handle_slot(0)));
                }
                match self
                    .registry
                    .register(&self.host, name, t, Some(event as u32), None, None)
                {
                    Ok(rec) => {
                        let handle = HEVENT_HANDLE_BASE + rec.seq as i32;
                        self.journal_push(TriggerJournalOp::Registered {
                            native: "TriggerRegisterUnitEvent",
                            key: rec.key,
                            trigger: t,
                            handle,
                        });
                        Ok(handle_slot(handle))
                    }
                    Err(_) => {
                        // ①型门拒（Q1：0x6f1fa060 门拒→`xor eax,eax`→返 0
                        // ＝空事件句柄；门后零写副作用）。值域外早返已先行
                        // （上方 in_domain——返面同形空句柄）；返回值映射在
                        // native 边界，底层门沿守。
                        self.journal_push(TriggerJournalOp::RegistrationRejected {
                            native: "TriggerRegisterUnitEvent",
                            va: registration_native("TriggerRegisterUnitEvent")
                                .expect("注册族表内名")
                                .va,
                        });
                        Ok(handle_slot(0))
                    }
                }
            }
            // registry（枚举实参按签名机械定位——enum_arg_index，缺参
            // 以 0xFFFF_FFFF 落值域外拒）；⑤记录；②④步=源对象挂接
            // （FUN_6f0437e0 源 vt 槽2——源域未建模）→产品面=注册记录+
            // Hevent 句柄（FUN_6f2651d0）。无自主触发面（沿守）。
            _ if registration_native(name).is_some() => {
                let nat = registration_native(name).expect("守内");
                let t = handle_arg(args, 0);
                let enum_value = enum_arg_index(nat)
                    .map(|i| args.get(i).map(|s| s.value as u32).unwrap_or(u32::MAX));
                // 区域族实参（TriggerRegisterEnter/LeaveRegion(trigger,region,
                // filter)——[reg+0x34]/[reg+0x38] 落位面=E-0267 §6）；PlayerEvent
                // 族 whichPlayer(args[1])=源玩家槽绑定（E-0266 RemovePlayer
                // 火面按玩家过滤）。
                let mut binds = trigger_events::EventBinds::default();
                if name == "TriggerRegisterEnterRegion" || name == "TriggerRegisterLeaveRegion" {
                    binds.region = Some(handle_arg(args, 1));
                    binds.filter = Some(handle_arg(args, 2));
                }
                if matches!(
                    name,
                    "TriggerRegisterPlayerEvent"
                        | "TriggerRegisterPlayerStateEvent"
                        | "TriggerRegisterPlayerAllianceChange"
                        | "TriggerRegisterPlayerChatEvent"
                ) {
                    binds.player = player_slot_of(handle_arg(args, 1));
                }
                if name == "TriggerRegisterPlayerChatEvent" {
                    binds.chat = Some(PlayerChatMatch {
                        pattern_id: handle_arg(args, 2),
                        exact_match: handle_arg(args, 3) != 0,
                    });
                }
                let reg_result = self
                    .registry
                    .register_binds(&self.host, name, t, enum_value, binds);
                // 区域族缺席即返（FUN_6f25cbd0 region=0 不注册——E-0267 §6）：
                // 静默返空句柄（JASS native 无异常面；缺席即返≠失败中止——
                // 引擎侧返值未逐句=空句柄承载）。
                if matches!(reg_result, Err(TriggerEventReject::RegionAbsent)) {
                    self.journal_push(TriggerJournalOp::RegistrationRejected {
                        native: nat.name,
                        va: nat.va,
                    });
                    return Some(Ok(handle_slot(0)));
                }
                let rec = match reg_result {
                    Ok(rec) => {
                        // E-0242/E-0248：GameStateEvent 注册面双登记（专属
                        // Registry 值域门/双桶模型+记录面沿桥）。型门拒=Q1
                        // 继承形返空句柄（防御位：前置 register_binds 同检已挡，
                        // 实际不可达）；值域门沿守结构化拒。
                        if name == "TriggerRegisterGameStateEvent" {
                            let which = handle_arg(args, 1);
                            let limitop = handle_arg(args, 2) as u32;
                            if let Err(e) = self.game_state_events.register(
                                &self.host,
                                t,
                                which,
                                limitop,
                                real_arg(args, 3),
                            ) {
                                self.journal_push(TriggerJournalOp::RegistrationRejected {
                                    native: nat.name,
                                    va: nat.va,
                                });
                                match e {
                                    crate::script_runtime::variable_events::GameStateEventReject::TriggerNotResolved => {
                                        // Q1（继承形）：门拒→返空事件句柄，
                                        // GameState 专属登记不落。
                                        return Some(Ok(handle_slot(0)));
                                    }
                                    crate::script_runtime::variable_events::GameStateEventReject::OutOfDomain { .. } => {
                                        return Some(Err(unsupported(
                                            name,
                                            "GameStateEvent 值域门拒（whichState>2——引擎侧失败返面未取证）",
                                            nat.va,
                                        )));
                                    }
                                }
                            }
                        }
                        rec
                    }
                    Err(TriggerEventReject::TriggerNotResolved) => {
                        // ①型门拒（Q1 21 站定谳：门拒→返 0＝空事件句柄——
                        // 15 显式 xor/3 继承形直 ret/3 区域族双解析 join xor；
                        // 门后零写副作用 SEH 序言除外）。返回值映射在 native
                        // 边界，底层 TriggerEventReject 门沿守。
                        self.journal_push(TriggerJournalOp::RegistrationRejected {
                            native: nat.name,
                            va: nat.va,
                        });
                        return Some(Ok(handle_slot(0)));
                    }
                    Err(e) => {
                        // 未知名不造面／值域门结构化拒沿守（区域缺席已前置返）。
                        self.journal_push(TriggerJournalOp::RegistrationRejected {
                            native: nat.name,
                            va: nat.va,
                        });
                        let what = match e {
                            TriggerEventReject::UnknownNative => "注册族表缺名（不造面）",
                            TriggerEventReject::Domain(_) => {
                                "注册链③值域门拒（枚举实参在值域外/缺失——引擎侧失败返面未取证）"
                            }
                            // 型门拒=上方专臂、区域缺席=前置早返——均不可达。
                            TriggerEventReject::TriggerNotResolved
                            | TriggerEventReject::RegionAbsent => unreachable!("前置臂已处理"),
                        };
                        return Some(Err(unsupported(name, what, nat.va)));
                    }
                };
                let handle = HEVENT_HANDLE_BASE + rec.seq as i32;
                self.journal_push(TriggerJournalOp::Registered {
                    native: nat.name,
                    key: rec.key,
                    trigger: t,
                    handle,
                });
                Ok(handle_slot(handle))
            }
            // FUN_6f1deab0（E-0231 K）：生成器槽7+句柄注册类型 1。
            "CreateTimer" => {
                let h = self.alloc_timer_handle();
                let _face = create_timer_e0231(h as u32);
                self.timers.insert(
                    h,
                    TimerObject {
                        handler_entry: None,
                        started: false,
                        paused: false,
                        destroy_requested: false,
                    },
                );
                Ok(handle_slot(h))
            }
            // FUN_6f1f8fe0→FUN_6f22c070 四步（E-0231 K）：①惰建 ②handlerFunc
            // 登记 ③[timer+0x44](timeout,1) 排程 ④0x80204 自订阅。
            "TimerStart" => {
                let h = handle_arg(args, 0);
                let timeout = real_arg(args, 1);
                let periodic = args.get(2).map(|s| s.value != 0).unwrap_or(false);
                let entry = args.get(3).map(|s| s.value as u32).unwrap_or(0);
                let Some(timer) = self.timers.get_mut(&h) else {
                    // 解析门 FUN_6f1d0dd0 失败面：引擎返 0——产品同形。
                    return Some(Ok(null_slot()));
                };
                let already = timer.started;
                timer.handler_entry = Some(entry);
                timer.started = true;
                timer.paused = false;
                let seq = self.next_node_seq();
                // Extended 通道（TimerStart→FUN_6f0430d0）：分层臂装填＋soft
                // due 算子（TIMER-EV2 ⑥④ emu E2b）。
                let face =
                    timer_start_e0231(self.family_now(), timeout, periodic, seq, already, true);
                let due = face.node.due_04;
                self.targets.insert(seq, FireTarget::Timer { handle: h });
                self.timer_domain.insert(0, face.node);
                crate::script_runtime::player_trig_geom_natives::sync_legacy_timer_start(
                    self,
                    h,
                    timeout,
                    periodic,
                    due,
                    face.node.tier,
                );
                // 监听挂载落档（④自订阅通道——FUN_6f0437e0 同原语）。
                self.journal_push(TriggerJournalOp::Family1Armed {
                    node_seq: seq,
                    due,
                    periodic,
                });
                Ok(null_slot())
            }
            // FUN_6f1e2410 双路（E-0231 K）：到期域路 [域+0x20] 写方未证
            // （va::FN_EXPIRED_CONTEXT）——产品恒走会话参槽 5 路（=分发站
            // ctx 四压的槽 5）；无 fire 上下文=0。
            "GetExpiredTimer" => {
                let slot5 = self.ctx_slot5;
                let outcome = get_expired_timer_e0231(
                    None,
                    slot5.map(|v| v as u32).unwrap_or(0),
                    slot5.is_some(),
                );
                match outcome {
                    GetExpiredTimerOutcome::ExpiredContext { timer, .. } => {
                        Ok(handle_slot(timer as i32))
                    }
                    GetExpiredTimerOutcome::SessionSlot5 { value } => Ok(handle_slot(value as i32)),
                }
            }
            // FUN_6f1f8f50→FUN_6f2148d0 elapsed 核（E-0231 增补（JGAP-EV）
            // Q3 定谳）：解析门 miss→0.0f；运行支 remaining=soft_sub(due,now)
            // →elapsed=soft_sub(timeout,remaining)（两次 f32 软减、负结果
            // 保留）；暂停/未启动支读产品显式剩余（+0x50）同式外层软减。
            "TimerGetElapsed" => {
                let value = self.timer_elapsed_e0231(handle_arg(args, 0));
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: value.to_bits() as i32,
                })
            }

            // FUN_6f1df790（E-0292 定谳，拒面解锁）：解析门 FUN_6f1d0dd0
            // 三重静默门（句柄 miss→静默；句柄表 [ctx+0x19c] 12B/句柄基
            // 0x100000→条目 vt+0x1c 借出失败→静默；代理桶 {+0xc,+0x10}
            // null/≠lga+/+0x20 已设→静默）→尾跳 [CTimerWar3 vt+0x5c]=
            // 0x6f0385d0（槽23 全族继承基表非销毁体）→0x6f10a830 登记
            // 一次性 CSiRequest\<VPrRelation\> 延迟关系解除请求。**引擎
            // 无立即容器除名/排程取消**（真回收=请求泵 E-0292 未决①）
            // ——产品=destroy_requested 一次性旗标（幂等静默）。
            "DestroyTimer" => {
                if let Some(t) = self.timers.get_mut(&handle_arg(args, 0)) {
                    t.destroy_requested = true;
                }
                Ok(null_slot())
            }
            _ => return None,
        })
    }
}
