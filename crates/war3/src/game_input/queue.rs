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

use super::source::{InputOrigin, SourcedInput};
use super::{CommandRecord, GameInputPump, Outcome, PanCommandRecord, ToggleDirection};
use crate::camstate::pause_vtables;
use crate::game_session::{CommandResult, GameSession};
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
}

// ===== 总线 =====

/// 输入→镜头/命令队列总线。
#[derive(Debug, Default)]
pub struct InputCommandBus {
    pump: GameInputPump,
    outbox: CommandOutbox,
    camera: CameraCommandQueue,
    ledger: Vec<BusLedgerRow>,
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
