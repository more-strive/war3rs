//! chat 事件域（玩家聊天注册 + 模式选择指令管道）。
//!
//! 第十七刀。选型续数据驱动：真图 TriggerRegisterPlayerChatEvent×394 /
//! GetEventPlayerChatString×56——DotA 模式选择（-ap/-cm…）与全部玩家指令
//! （-test、-load…）都挂在这族上；泵 e2e 点名"真·周期出兵需模式选择
//! 指令族"（w3cli/tests/dota_map.rs），本刀即那个缺口。
//!
//! 语义锁（语料实证，patch_common.j:1261-1270）：
//! - `TriggerRegisterPlayerChatEvent(trigger, player, chatMessageToDetect,
//!   exactMatchOnly)`——注册按玩家，模式串 + 精确开关；
//! - 官方注释亲证两读取的语义：ChatString = "**the actual string they
//!   typed in**"、ChatStringMatched = "**the string that you registered
//!   for**"——Matched 恒等于注册串（非命中子串），exact/prefix 皆然；
//! - chat 事件**无 Convert 常量族**（与 region 事件同规）→ 事件内
//!   GetTriggerEventId 答 null。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - 匹配判据：exact = 全等；非 exact = **前缀命中**（参数名语义 +
//!   社区共识——`-load` 注册命中 "-load 1234"）；
//! - 分发序 = 注册序（同域共识）；同一玩家多条注册逐一触发、
//!   他家玩家互不触发；
//! - 点火 = 宿主聊天管线调 [`Interp::fire_player_chat`]（桥/服务端收到
//!   玩家指令时调——模式选择的入口）；已销毁触发器注册悬挂空转
//!   （与 expire 绑定同规）。

use std::rc::Rc;

use crate::value::{Handle, Value};
use crate::ExecError;

/// chat 上下文（GetEventPlayerChatString/Matched 的读取面；
/// 定义随 Firing 存储侧在 sched，门面在 chat 域）
pub use super::sched::ChatCtx;

pub(crate) struct ChatReg {
    pub(crate) trigger: Handle,
    pub(crate) player: Handle,
    pub(crate) pattern: Rc<str>,
    pub(crate) exact: bool,
}

/// 聊天注册表（注册序 Vec = 分发序依据；确定性纪律）
pub(crate) struct ChatTable {
    regs: Vec<ChatReg>,
}

impl ChatTable {
    pub(crate) fn new() -> Self {
        Self { regs: Vec::new() }
    }

    pub(crate) fn add_reg(&mut self, reg: ChatReg) {
        self.regs.push(reg);
    }

    /// 命中快照（先快照后执行：回调里可再注册，不迭代活表）。
    /// (触发器, 注册串) 序列，注册序——注册串即 Matched 应答（语料注释）
    pub(crate) fn regs_matching(&self, player: Handle, msg: &str) -> Vec<(Handle, Rc<str>)> {
        self.regs
            .iter()
            .filter(|r| {
                r.player == player
                    && (r.exact && &*r.pattern == msg || !r.exact && msg.starts_with(&*r.pattern))
            })
            .map(|r| (r.trigger, r.pattern.clone()))
            .collect()
    }
}

impl Default for ChatTable {
    fn default() -> Self {
        Self::new()
    }
}

/// 命中 chat 域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let r = |v: Value| Some(Ok(v));
    match name {
        "TriggerRegisterPlayerChatEvent" => {
            let (Some(t), Some(p)) = (handle(0), handle(1)) else {
                return r(Value::Null); // null 参/已销毁触发器：不挂（防御）
            };
            if it.sched.trigger(t).is_none() {
                return r(Value::Null);
            }
            let pattern = match args.get(2) {
                Some(Value::Str(s)) => s.clone(),
                _ => Rc::from(""),
            };
            let exact = args.get(3).is_some_and(Value::as_bool);
            it.chat.add_reg(ChatReg {
                trigger: t,
                player: p,
                pattern,
                exact,
            });
            // 返回独立 event 对象句柄（与各注册 native 同规）
            r(Value::Handle(it.alloc_handle()))
        }
        // 聊天上下文（事件外读空串——constant native 零值语义）
        "GetEventPlayerChatString" => r(Value::Str(
            it.sched
                .chat_ctx()
                .map_or_else(|| Rc::from(""), |c| c.msg.clone()),
        )),
        "GetEventPlayerChatStringMatched" => r(Value::Str(
            it.sched
                .chat_ctx()
                .map_or_else(|| Rc::from(""), |c| c.matched.clone()),
        )),
        _ => None,
    }
}

/// 聊天事件分发（宿主聊天管线调 [`Interp::fire_player_chat`]）：按注册序
/// 逐条触发命中注册；上下文带注册玩家 + 全串 + 注册串
pub(crate) fn fire_player_chat(
    it: &mut super::Interp<'_>,
    player: Handle,
    msg: &str,
) -> Result<(), ExecError> {
    for (t, pattern) in it.chat.regs_matching(player, msg) {
        it.sched.push_firing(super::Firing {
            trigger: Some(t),
            player: Some(player),
            chat: Some(ChatCtx {
                msg: Rc::from(msg),
                matched: pattern,
            }),
            ..Default::default()
        });
        let res = super::triggers::fire(it, t);
        it.sched.pop_firing();
        res?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
