//! 输入→镜头/命令队列总线（输入与命令域窗口·队列刀：把 [`super::GameInputPump`]
//! 的命令面接入 [`crate::netcmd::CommandOutbox`]/[`CommandRecordChain`] 与
//! 镜头暂存队列，形成可审计的「输入事件→镜头/命令队列」链，供后续
//! TickRuntime 消费）。
//!
//! 分层（既有模型零改动——`InputEvent`/`CommandRecord`/`GameInputPump`
//! 公开形状被他窗在用）：
//! - 输入侧：[`super::source`]（来源域+环记录/winit 归一化）→
//!   [`InputCommandBus::feed`]（本模块）→ 既有泵（会话 submit 语义保留）；
//! - 命令侧：`ToggleSubmitted`（Emitted）时**镜像入出站缓冲**（发送门读数
//!   显式供给）；`PanCommand` 入镜头暂存队列；
//! - 审计：总线 ledger 逐条记来源/去向（入队/拒绝原因/仅登记）。
//!
//! 边界：镜头平移原版=平移 tick 门内**即时施加**（E-0213 面③/面四，
//! FUN_6f27d450→tween，无排队在证）——[`CameraCommandQueue`] 为消费暂存面
//! （模型边界，非原版断言，台账 U7）；单机环回装配=宿主显式调用
//! [`crate::netcmd::CommandOutbox::flush_frame`]（U3）。

use super::source::{
    class_of_event, class_of_normalized, InputClass, InputOrigin, ModifierSnapshot,
    NormalizedInput, SourcedInput, StampedInput,
};
use super::{CommandRecord, GameInputPump, Outcome, PanCommandRecord, PanRoute, ToggleDirection};
use crate::camstate::{pause_vtables, GameCamera, PanOutcome};
use crate::game_session::{CommandResult, GameSession};
use crate::glue::evtrt::ActivateGate;
use crate::netcmd::{CommandOutbox, OutboundEntry, OutboxReject, SendGateReadings};

// ===== 镜头暂存队列 =====

/// 暂存的镜头平移命令（模型面：原版即时施加，本队列=消费暂存，U7）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QueuedPan {
    /// 总线序号（=泵 `CommandRecord.seq`）。
    pub seq: u32,
    pub record: PanCommandRecord,
    /// 输入来源。
    pub origin: InputOrigin,
}

/// 镜头命令队列（FIFO 暂存；drain 后历史留档）。
#[derive(Debug, Default)]
pub struct CameraCommandQueue {
    pending: Vec<QueuedPan>,
    drained: Vec<QueuedPan>,
}

impl CameraCommandQueue {
    pub fn new() -> Self {
        Self::default()
    }

    fn push(&mut self, item: QueuedPan) {
        self.pending.push(item);
    }

    pub fn pending(&self) -> &[QueuedPan] {
        &self.pending
    }

    /// 取走全部待消费项（FIFO 保序；副本入历史）。
    pub fn drain(&mut self) -> Vec<QueuedPan> {
        let out: Vec<QueuedPan> = self.pending.drain(..).collect();
        self.drained.extend(out.iter().copied());
        out
    }

    /// 已消费历史（保序）。
    pub fn drained(&self) -> &[QueuedPan] {
        &self.drained
    }
}

// ===== 总线 ledger =====

/// 总线审计行（每输入一条）。
#[derive(Debug, Clone, PartialEq)]
pub enum BusLedgerRow {
    /// 激活命令镜像入出站缓冲（回显字段来自泵结果；序号=出站条目 seq）。
    OutboundEnqueued {
        input_seq: u32,
        origin: InputOrigin,
        direction: ToggleDirection,
        outbound_seq: u32,
    },
    /// 激活命令被发送门拒（结构化原因）。
    OutboundRejected {
        input_seq: u32,
        origin: InputOrigin,
        direction: ToggleDirection,
        reason: OutboxReject,
    },
    /// 激活命令被会话拒（submit→Rejected；不再入出站——原版发送门三条件
    /// 与会话违例同族失败面，两处都留痕）。
    SessionRejected { input_seq: u32, origin: InputOrigin },
    /// 平移命令入镜头暂存队列。
    PanQueued { input_seq: u32, origin: InputOrigin },
    /// 平移冻结（三门链断——不入队，仅登记）。
    PanFrozenNoted { input_seq: u32, origin: InputOrigin },
    /// 非命令输入（登记/路由/UI 域——不入任何队列）。
    Noted { input_seq: u32, origin: InputOrigin },
    /// GameTick 只读消费（消费刀 2026-11-16：镜头暂存 FIFO 取走条数+出站
    /// 只读快照条数——读取不执行；见 [`InputCommandBus::tick_read`]）。
    TickRead {
        tick_index: u32,
        pans_drained: usize,
        outbound_pending: usize,
    },
}

// ===== 总线 =====

/// 带戳审计行（每条带戳喂入一行；`seq`=总线级输入序号单调 1 起，
/// `pump_seq`=泵 `CommandRecord.seq` 互链——两序号分立计数）。
#[derive(Debug, Clone, PartialEq)]
pub struct StampedAuditRow {
    pub seq: u32,
    pub ts_ms: i32,
    pub origin: InputOrigin,
    pub class: InputClass,
    pub modifiers: ModifierSnapshot,
    pub pump_seq: u32,
    pub disposition: StampDisposition,
}

/// 带戳行处置（**单一源派生自 ledger 末行**——不复制 feed 的判定逻辑；
/// 焦点失活类经 [`InputCommandBus::feed_normalized`] 专线升级）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StampDisposition {
    /// 命令镜像入出站缓冲（`outbound_seq`=出站条目序号）。
    CommandOutbound { outbound_seq: u32 },
    /// 出站发送门拒（原因=ledger 对应行/出站 journal）。
    OutboundRejected,
    /// 会话 submit 拒。
    SessionRejected,
    /// 平移入镜头暂存队列。
    PanQueued,
    /// 平移冻结（三门链）。
    PanFrozen,
    /// 登记/路由/UI 域/无会话命令（不入任何队列）。
    Noted,
    /// 焦点失活专线：效果域三锚（[`super::source::FOCUS_LOSS_EFFECTS`]）；
    /// `keyboard_mirror_cleared` 恒 false——**U2 键盘按下态清除写方未证，
    /// 模型不动泵键盘镜像**。
    FocusEffects { keyboard_mirror_cleared: bool },
}

/// GameTick 单次读取面：镜头暂存 FIFO 取走+出站只读快照+单位族只登记
/// （**不执行**）。镜头取走=U7 消费暂存面；出站不取走（环回装配
/// `flush_frame` 归宿主=U3）；单位操作族（0x10..=0x1e，E-0210 表1）输入
/// 起源未证——出站条目只入 `unexecuted_unit_orders`，本类型无执行 API。
#[derive(Debug, Clone, PartialEq)]
pub struct TickCommandRead {
    /// 读取序号（单调 1 起）。
    pub tick_index: u32,
    /// 最近带戳输入时间戳（无带戳输入=None）。
    pub ts_ms: Option<i32>,
    /// 会话暂停门读数（平移冻结锚①/实时门语境——只审计，读取不被门阻）。
    pub session_paused: bool,
    /// 本次取走的镜头平移（FIFO 保序，seq 严格升）。
    pub pans: Vec<QueuedPan>,
    /// 出站缓冲只读快照（不取走；条目序=入队序）。
    pub outbound_pending: Vec<OutboundEntry>,
    /// 单位操作族出站条目（(出站 seq, 子码)——只登记不执行）。
    pub unexecuted_unit_orders: Vec<(u32, u8)>,
    /// Unsupported 输入累计（泵记录 `Family::UnknownInput` 计数）。
    pub unsupported_inputs: u32,
    /// 顺序核对：出站 seq 严格单调 ∧ 本次取走 pans seq 严格单调。
    pub order_ok: bool,
}

/// 输入→镜头/命令队列总线。
#[derive(Debug, Default)]
pub struct InputCommandBus {
    pump: GameInputPump,
    outbox: CommandOutbox,
    camera: CameraCommandQueue,
    ledger: Vec<BusLedgerRow>,
    /// 总线级输入序号（带戳面；1 起）。
    stamp_seq: u32,
    stamps: Vec<StampedAuditRow>,
    /// GameTick 读取序号（1 起）。
    tick_index: u32,
}

impl InputCommandBus {
    pub fn new() -> Self {
        Self::default()
    }

    /// 出站缓冲（链装配/审计入口）。
    pub fn outbox(&mut self) -> &mut CommandOutbox {
        &mut self.outbox
    }

    /// 镜头暂存队列。
    pub fn camera(&mut self) -> &mut CameraCommandQueue {
        &mut self.camera
    }

    /// 总线 ledger（保序）。
    pub fn ledger(&self) -> &[BusLedgerRow] {
        &self.ledger
    }

    /// 泵记录直读（透传既有审计面）。
    pub fn records(&self) -> &[CommandRecord] {
        self.pump.records()
    }

    /// 喂入一条来源化输入：泵语义零改动（激活链/门序/submit 全在
    /// [`GameInputPump`]），命令镜像/暂存/ledger 在本层追加。
    ///
    /// `send_readings`=发送门读数（宿主显式供给——引擎外域；会话 submit
    /// 已成功的命令在出站侧仍按 raw 三条件判定，两道门各自留痕）。
    pub fn feed(
        &mut self,
        session: &mut GameSession,
        src: SourcedInput,
        send_readings: &SendGateReadings,
    ) -> CommandRecord {
        let origin = src.origin;
        let rec = self.pump.feed(session, src.event);
        match &rec.outcome {
            Outcome::ToggleSubmitted {
                direction, result, ..
            } => match result {
                CommandResult::Emitted(_) => {
                    match self.enqueue_toggle(*direction, origin, send_readings) {
                        Some(entry) => self.ledger.push(BusLedgerRow::OutboundEnqueued {
                            input_seq: rec.seq,
                            origin,
                            direction: *direction,
                            outbound_seq: entry.seq,
                        }),
                        None => {
                            // enqueue 失败的拒绝原因已在出站 journal；总线行承载之。
                            let reason = self
                                .outbox
                                .journal()
                                .iter()
                                .rev()
                                .find_map(|e| match e {
                                    crate::netcmd::OutboxEvent::Rejected { reason, .. } => {
                                        Some(*reason)
                                    }
                                    _ => None,
                                })
                                .expect("拒绝路径必有 journal 行");
                            self.ledger.push(BusLedgerRow::OutboundRejected {
                                input_seq: rec.seq,
                                origin,
                                direction: *direction,
                                reason,
                            });
                        }
                    }
                }
                CommandResult::Rejected(_) => self.ledger.push(BusLedgerRow::SessionRejected {
                    input_seq: rec.seq,
                    origin,
                }),
                CommandResult::Unsupported(_) | CommandResult::Exited(_) => {
                    self.ledger.push(BusLedgerRow::Noted {
                        input_seq: rec.seq,
                        origin,
                    })
                }
            },
            Outcome::PanCommand(p) => {
                self.camera.push(QueuedPan {
                    seq: rec.seq,
                    record: *p,
                    origin,
                });
                self.ledger.push(BusLedgerRow::PanQueued {
                    input_seq: rec.seq,
                    origin,
                });
            }
            Outcome::PanFrozen(_) => {
                self.ledger.push(BusLedgerRow::PanFrozenNoted {
                    input_seq: rec.seq,
                    origin,
                });
            }
            _ => {
                self.ledger.push(BusLedgerRow::Noted {
                    input_seq: rec.seq,
                    origin,
                });
            }
        }
        rec
    }

    /// 切换命令镜像入出站缓冲（构造/发送对单一源=camstate `pause_vtables`；
    /// 零载荷族：Pause/Unpause wire 载荷为空）。
    fn enqueue_toggle(
        &mut self,
        direction: ToggleDirection,
        origin: InputOrigin,
        readings: &SendGateReadings,
    ) -> Option<OutboundEntry> {
        let (sub, path, send_core) = match direction {
            ToggleDirection::Pause => (
                0x01,
                "切换钮 FUN_6f3a53b0 暂停支（CMP [this+0x170],0）",
                pause_vtables::FN_SEND_PAUSE,
            ),
            ToggleDirection::Unpause => (
                0x02,
                "切换钮 FUN_6f3a53b0 恢复支",
                pause_vtables::FN_SEND_UNPAUSE,
            ),
        };
        self.outbox
            .enqueue(sub, &[], origin.label(), path, send_core, readings)
            .ok()
    }

    // ── 带戳输入面（消费刀 2026-11-16：时间戳/来源/序号审计三元组） ──

    /// 带戳喂入一条输入（泵/ledger 语义零改动=既有 [`InputCommandBus::feed`]
    /// 单一链；本层只追加带戳审计行）。
    pub fn feed_stamped(
        &mut self,
        session: &mut GameSession,
        stamped: StampedInput,
        send_readings: &SendGateReadings,
    ) -> CommandRecord {
        let origin = stamped.inner.origin;
        let class = class_of_event(&stamped.inner.event);
        self.feed_stamped_with_class(session, stamped, class, origin, send_readings)
    }

    /// 归一化输入带戳喂入（`SourcedInput::from_normalized` 单一折叠 + 带戳
    /// 审计；焦点失活/鼠标/修饰键探针等 `NormalizedInput` 族保留独立类面，
    /// 焦点失活类专线 `FocusEffects` 处置）。
    pub fn feed_normalized(
        &mut self,
        session: &mut GameSession,
        origin: InputOrigin,
        norm: NormalizedInput,
        ts_ms: i32,
        modifiers: ModifierSnapshot,
        gate: &ActivateGate,
        send_readings: &SendGateReadings,
    ) -> CommandRecord {
        let class = class_of_normalized(&norm);
        let inner = SourcedInput::from_normalized(origin, norm, *gate);
        self.feed_stamped_with_class(
            session,
            StampedInput::new(ts_ms, modifiers, inner),
            class,
            origin,
            send_readings,
        )
    }

    /// 带戳喂入实现（类面调用方供给——归一化路径保留折叠前的丰富分类）。
    fn feed_stamped_with_class(
        &mut self,
        session: &mut GameSession,
        stamped: StampedInput,
        class: InputClass,
        origin: InputOrigin,
        send_readings: &SendGateReadings,
    ) -> CommandRecord {
        let rec = self.feed(session, stamped.inner, send_readings);
        // 处置单一源=ledger 末行（feed 每入必产恰一行）。
        let disposition = match self.ledger().last().expect("feed 必产 ledger 行") {
            BusLedgerRow::OutboundEnqueued { outbound_seq, .. } => {
                StampDisposition::CommandOutbound {
                    outbound_seq: *outbound_seq,
                }
            }
            BusLedgerRow::OutboundRejected { .. } => StampDisposition::OutboundRejected,
            BusLedgerRow::SessionRejected { .. } => StampDisposition::SessionRejected,
            BusLedgerRow::PanQueued { .. } => StampDisposition::PanQueued,
            BusLedgerRow::PanFrozenNoted { .. } => StampDisposition::PanFrozen,
            // 焦点失活类在 Noted 行上升格为专线处置（U2 注记承载）。
            BusLedgerRow::Noted { .. } => {
                if class == InputClass::FocusLoss {
                    StampDisposition::FocusEffects {
                        keyboard_mirror_cleared: false,
                    }
                } else {
                    StampDisposition::Noted
                }
            }
            BusLedgerRow::TickRead { .. } => unreachable!("feed 不产 TickRead 行"),
        };
        self.stamp_seq += 1;
        self.stamps.push(StampedAuditRow {
            seq: self.stamp_seq,
            ts_ms: stamped.ts_ms,
            origin,
            class,
            modifiers: stamped.modifiers,
            pump_seq: rec.seq,
            disposition,
        });
        rec
    }

    /// 带戳审计 journal（保序；序号单调）。
    pub fn stamp_journal(&self) -> &[StampedAuditRow] {
        &self.stamps
    }

    // ── GameTick 只读消费面（读取≠执行：无证单位行为零执行面） ──

    /// GameTick 读取（幂等面：镜头队列二读空；出站快照可重复读直至宿主
    /// `flush_frame` 取走）。**命令信用审计在链侧**（`ChainMetering::
    /// credit_of`——链由 world_entry 持有，本面不并轨）。
    pub fn tick_read(&mut self, session: &GameSession) -> TickCommandRead {
        self.tick_index += 1;
        let pans = self.camera.drain();
        let outbound_pending: Vec<OutboundEntry> = self.outbox.entries().to_vec();
        let order_ok = outbound_pending.windows(2).all(|w| w[0].seq < w[1].seq)
            && pans.windows(2).all(|w| w[0].seq < w[1].seq);
        let unsupported_inputs = self
            .pump
            .records()
            .iter()
            .filter(|r| r.family == super::Family::UnknownInput)
            .count() as u32;
        self.ledger.push(BusLedgerRow::TickRead {
            tick_index: self.tick_index,
            pans_drained: pans.len(),
            outbound_pending: outbound_pending.len(),
        });
        TickCommandRead {
            tick_index: self.tick_index,
            ts_ms: self.stamps.last().map(|r| r.ts_ms),
            session_paused: session.lifecycle().paused(),
            pans,
            unexecuted_unit_orders: outbound_pending
                .iter()
                .filter(|e| crate::netcmd::is_unit_order(e.subcode))
                .map(|e| (e.seq, e.subcode))
                .collect(),
            outbound_pending,
            unsupported_inputs,
            order_ok,
        }
    }

    // ── 平移施加面（P2 摄像机刀 2026-11-16：暂存队列→GameCamera） ──

    /// 平移暂存队列施加到镜头状态机：每条 `PanCommand` 按 FUN_6f27d450
    /// 尾段 `FUN_6f344750(x,y,0.5f,0,0)` 形状调用 [`GameCamera::pan_timed`]
    /// （0.5s tween=[`crate::camstate::PAN_TWEEN_SECS`] 单一源）。
    /// `FallbackDuration` 支（`DAT_6fbb81cc` 值未证）→结构化跳过登记不施加。
    /// 与 [`Self::tick_read`] 同源 drain（先到先得——两读取空 pending）。
    pub fn apply_pans_to_camera(&mut self, cam: &mut GameCamera) -> Vec<PanApply> {
        self.camera
            .drain()
            .into_iter()
            .map(|q| {
                let outcome = match q.record.route {
                    PanRoute::Tween { .. } => cam.pan_timed(
                        q.record.x,
                        q.record.y,
                        crate::camstate::PAN_TWEEN_SECS,
                        0.0,
                        false,
                    ),
                    PanRoute::FallbackDuration { .. } => PanOutcome::Settled, // 未施加承载位
                };
                let applied = matches!(q.record.route, PanRoute::Tween { .. });
                PanApply {
                    seq: q.seq,
                    applied,
                    outcome,
                }
            })
            .collect()
    }
}

/// 平移施加行（总线序号+施加判定）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanApply {
    /// 总线序号（=泵 `CommandRecord.seq`）。
    pub seq: u32,
    /// true=已按 tween 施加；false=备用时长支（DAT 值未证——未施加登记）。
    pub applied: bool,
    /// 施加结果（未施加行为 `Settled` 占位）。
    pub outcome: PanOutcome,
}

// ===== 队列契约表（审计锚；形状独立于 INPUT_CONTRACT 不动他窗面） =====

/// 队列链契约行（标签→VA/常量锚；测试机械核对）。
pub struct QueueContractRow {
    pub label: &'static str,
    pub evidence: &'static [&'static str],
    pub chain: &'static [(&'static str, u32)],
}

/// 出站→记录链→回合计量→信用 契约链（E-0210 ④+刀G × E-0219 ①② × E-0231 D）。
pub const OUTBOUND_CHAIN_CONTRACT: QueueContractRow = QueueContractRow {
    label: "输入命令→出站缓冲→记录链→泵→回合计量→命令缓冲信用",
    evidence: &["E-0210", "E-0219", "E-0231"],
    chain: &[
        (
            "发送原语 FUN_6f30f1b0（turn 门/0x400 上限/缓冲追加）",
            crate::netcmd::FN_SEND,
        ),
        (
            "记录链走查 FUN_6f30ade0（[env+0xf40] 链表遍历）",
            0x6f30_ade0,
        ),
        ("记录链装填 FUN_6f30bac0（0x1e/0x1f 帧支）", 0x6f30_bac0),
        (
            "缓冲补给 FUN_6f310f20（FUN_6f30ff00 turn 环调）",
            0x6f31_0f20,
        ),
        (
            "泵宿主 FUN_6f310c80（回合计量：槽 0→[env+0x1c68]+=1；消费字节→+0x284）",
            crate::netcmd::FN_PUMP_HOST,
        ),
        (
            "命令泵 FUN_6f3086a0（68 分支；返回消费字节数）",
            crate::netcmd::FN_PUMP,
        ),
        (
            "回合计数域 [env+0x1c68]",
            crate::netcmd::turn_metering::ROUND_COUNT,
        ),
        (
            "命令缓冲信用域（玩家域 +0x284；槽 0 记录=env 域别名）",
            crate::netcmd::turn_metering::PLAYER_CONSUMED,
        ),
        (
            "折叠哈希域 [env+0x2258]（mode!=0：×7+消费>>3）",
            crate::netcmd::turn_metering::FOLD_HASH,
        ),
    ],
};
