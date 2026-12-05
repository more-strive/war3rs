//! GameState 的读写与整数变化通知。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::FireStation;
use crate::script_runtime::variable_events::{GameStateLine, KEY_STATE_EVENT_SECOND_STAGE};

use super::super::TriggerJournalOp;
use super::{handle_arg, null_slot, real_arg, TickExecCore};

/// `SetIntegerGameState` 整数线二段通知的臂内 fire 站（VM 在场——条件叶经续体通道
/// 同步调码，E-0211 增补Z U1）：无站级收尾。
#[derive(Debug)]
pub(crate) struct GameStateWriteStation;

impl FireStation for GameStateWriteStation {
    fn name(&self) -> &str {
        "SetIntegerGameState"
    }

    fn anchor(&self) -> u32 {
        0x6f1f_5ac0
    }

    fn finish(self: Box<Self>, _core: &mut TickExecCore) -> Result<Slot, NativeUnsupported> {
        Ok(null_slot())
    }
}

impl TickExecCore {
    pub(super) fn call_game_state(
        &mut self,
        name: &str,
        args: &[Slot],
    ) -> Option<Result<Slot, NativeUnsupported>> {
        Some(match name {
            // ===== E-0248 GameState 写读四臂 =====
            // FUN_6f1f5ac0（Higamestate;I)V：格选择器 FUN_6f2676f0（id*0x10+
            // this+0x3c）→FUN_6f039900 直存 [格+0x78]+整数差报 FUN_6f10d5d0
            // （**值变化门**：同值零差报零通知）。整数线二段通知=差报→
            // notify→槽30 比较→CScriptEvent{[obj+0x34]}→分发站（E-0242/E-0248
            // 整数线全环——与 VariableEvent notify_string_write 同形）。
            "SetIntegerGameState" => {
                let state = handle_arg(args, 0);
                let value = handle_arg(args, 1);
                if let Some(diff) = self.game_states.set_integer(state, value) {
                    let old = diff.old as i32;
                    self.journal_push(TriggerJournalOp::GameStateWritten {
                        line: GameStateLine::Integer,
                        state,
                        old: diff.old,
                        new: diff.new,
                    });
                    if self.vm_attended() {
                        // 臂内（VM 在场）：命中订阅走续体帧——带叶条件的触发器
                        // 条件函数同步调码、真则动作在 0x15 尾执行；逐目标落
                        // Dispatched（帧内自记）（E-0211 增补Z U1 闭合）。
                        let hits: Vec<(i32, u32)> = self
                            .game_state_events
                            .integer_write_hits(state, value)
                            .map(|s| (s.trigger, KEY_STATE_EVENT_SECOND_STAGE))
                            .collect();
                        return Some(
                            self.fire_start_in_arm(Box::new(GameStateWriteStation), hits)
                                .map(|_| null_slot()),
                        );
                    }
                    // 整数线二段（E-0242/E-0248 全环）：差报→notify→槽30
                    // 比较→CScriptEvent{[obj+0x34]}→分发站；逐到达落
                    // Dispatched 边（dispatch 纯函数不自记）。
                    for rec in self.game_state_events.notify_integer_write(
                        &mut self.host,
                        state,
                        old,
                        value,
                    ) {
                        self.journal_push(TriggerJournalOp::Dispatched {
                            trigger: rec.subscription.trigger,
                            key: KEY_STATE_EVENT_SECOND_STAGE,
                            outcome: rec.outcome,
                        });
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1e2b30（Higamestate;)I：FUN_6f043d80 按 gamestate 索引
            // 取格值对——miss 恒 0。
            "GetIntegerGameState" => Ok(Slot {
                kind: slot_kind::INTEGER,
                value: self.game_states.integer(handle_arg(args, 0)),
            }),
            // FUN_6f1f4da0（Hfgamestate;R)V：格选择器 FUN_6f2676d0（id*0x10+
            // this+0x8）→FUN_6f03afb0 通用 float 属性 setter→FUN_6f10e2c0
            // float 差报（值变化门）。浮线承接=tvfg CFloatEventReg slot3 域
            // （发射沿留）——通知不自动。
            "SetFloatGameState" => {
                let state = handle_arg(args, 0);
                let value = real_arg(args, 1);
                if state == 2 {
                    self.fx_env.daynight.time_of_day = value;
                }
                if let Some(diff) = self.game_states.set_float(state, value) {
                    self.journal_push(TriggerJournalOp::GameStateWritten {
                        line: GameStateLine::Float,
                        state,
                        old: diff.old,
                        new: diff.new,
                    });
                }
                Ok(null_slot())
            }
            // FUN_6f1f9650 注册面=E-0242/E-0248 GameStateEventRegistry 专属
            // 模型（值域门 {0,1}/{2}/双桶挂接）；记录面沿 catch-all（桥测
            // 21 全桥语义护栏——rec/handle 序不变）。
            // FUN_6f1e2500（Hfgamestate)R：**param==2 特例**（=
            // GAME_STATE_TIME_OF_DAY）→槽取+float 读；param≠2 恒 0.0。
            // ==2 值源=会话注入面（增补X）优先、miss 落格面（SetFloat 写
            // ToD 格后可读回——两面同格域产品承载）。
            "GetFloatGameState" => {
                let state = handle_arg(args, 0);
                let v = if state == 2 {
                    self.float_game_states
                        .get(&state)
                        .copied()
                        .unwrap_or_else(|| self.game_states.float_(state))
                } else {
                    0.0
                };
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: v.to_bits() as i32,
                })
            }
            _ => return None,
        })
    }
}
