//! 世界事件消费方登记——E-0231 五问题回答②「被调链」的产品化消费面清单。
//!
//! 本模块=静态登记档（零状态零行为）：每条消费项标注证据闭合状态、调用链
//! 锚与证据 ID。可执行消费由 [`crate::tick_runtime`] 承载（Closed 项）；
//! Pending/Unsupported 项**不提供可执行钩子**——防「空钩伪装消费」。
//!
//! 状态语义：
//! - `Closed`：静态证据闭合，且本仓模型已可执行消费（tick_runtime journal
//!   可审计；idle 下游=tick_consumers::IdleUi）。
//! - `Pending`：消费方存在性/链已证，但消费语义体未取（E-0231 未决①=
//!   下一取证面；2026-11-14 取证班三态表更新建议已执行——world-simulation-body
//!   收窄至定时器管理器域四步、jass-tick 落点定位）。
//! - `Unsupported`：无证据面（单位移动/寻路/战斗伤害/AI）——AGENTS 红线
//!   不实现，不猜回退。
//!
//! 落位：lib.rs 正式注册（刀5 集成）；消费者执行模型=crate::tick_consumers。

use crate::netsession;
use crate::worldclock;

/// 派发链与挂点锚（Game.dll 1.27，sha256 e04d1716…）。
#[allow(dead_code)] // 锚表=文档面
pub mod va {
    /// 事件入记录链派发器 `FUN_6f30ada0(env+8,&event)`（时钟泵三事件与存档
    /// 完成站 FUN_6f30b460 共用入口；E-0231 事实D/E-0219 事实①）。
    pub const FN_EVENT_DISPATCH: u32 = 0x6f30ada0;
    /// 记录链走查 `FUN_6f30ade0(env,mode)`（mode 0=泵首走查、1=补给步）。
    pub const FN_RECORD_WALK: u32 = 0x6f30ade0;
    /// 命令缓冲补给 `FUN_6f310f20`（=FUN_6f30ade0(1)→FUN_6f30bac0→
    /// FUN_6f30ade0(1)，e2219h raw；信用=泵消费字节数——事实H 闭环，
    /// 供给侧=记录链三路，产品面=`netcmd::CommandRecordChain`）。
    pub const FN_BUFFER_TOPUP: u32 = 0x6f310f20;
    /// 补给中段体 `FUN_6f30bac0`（体级语义未逐句=E-0231 增补段只定链形）。
    pub const FN_TOPUP_INNER: u32 = 0x6f30bac0;
    /// 主事件 switch `FUN_6f3098d0`（CNetEvent 实名构造族 1..0x31；case
    /// 0x1e/0x1f→泵宿主；E-0210 增补刀G 六段定性）。
    pub const FN_EVENT_SWITCH: u32 = 0x6f3098d0;
    /// turn 计量+泵宿主 `FUN_6f310c80`（0x1e→mode 0/0x1f→mode 1；+0x1c68
    /// 回合计数、玩家记录带 +0x284/+0x225c）。
    pub const FN_PUMP_HOST: u32 = 0x6f310c80;
    /// 命令泵 `FUN_6f3086a0`（68 分支；记录级语义=netcmd 域 E-0210 事实②）。
    pub const FN_COMMAND_PUMP: u32 = 0x6f3086a0;
    /// JASS VM 会话建立 `FUN_6f7e3200`（Jass.cpp:0x347/0x369；per-slot 上下文
    /// 重建+双回调装配，E-0231 事实A 第 11 段）。
    pub const FN_JASS_SESSION: u32 = 0x6f7e3200;
    /// JASS 会话回调 A `FUN_6f2698b0`（v..ad 勘正：写监视——句柄 id 引用
    /// 计数 ±，表 [ctx+0x19c]；调用方=解释器 case 0x11/0x12）。
    pub const FN_JASS_CB_A: u32 = 0x6f2698b0;
    /// JASS 会话回调 B `FUN_6f269860`（写监视：名查→[域+0x254]=值+
    /// [域+0x24c]=0x80268→vt 槽4 虚调；同上非 tick 执行站）。
    pub const FN_JASS_CB_B: u32 = 0x6f269860;
    /// 渲染根 `FUN_6f175550`（层回调挂接=E-0216；原版 HUD 刷新面——渲染分链
    /// 独立于时钟泵，E-0231 事实E）。
    pub const FN_RENDER_ROOT: u32 = 0x6f175550;
    /// CGameUI 每帧清理 `FUN_6f352bf0`（E-0213 面三——HUD 帧驱动侧锚）。
    pub const FN_CGAMEUI_FRAME_CLEAN: u32 = 0x6f352bf0;
    /// 三键 handler 注册/注销站 `FUN_6f3551a0`（E-0231 事实G；详细锚表=
    /// [`crate::tick_consumers::va`]——消费者模型单一源）。
    pub const FN_HANDLER_STATION: u32 = 0x6f3551a0;
}

/// 消费项证据闭合状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsumerStatus {
    /// 静态证据闭合且本仓已可执行消费（tick_runtime 承载，journal 可审计）。
    Closed,
    /// 消费方存在性/链已证但消费语义体未取（下一取证面）。
    Pending,
    /// 无证据——按 AGENTS 红线不实现（单位移动/寻路/战斗伤害/AI）。
    Unsupported,
}

/// 一条消费方登记（静态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConsumerEntry {
    /// 消费方名（登记档唯一键）。
    pub name: &'static str,
    pub status: ConsumerStatus,
    /// 调用链锚（VA/形态）。
    pub chain: &'static str,
    /// 证据 ID 与出处。
    pub evidence: &'static str,
}

/// 每事件键的消费方登记（键=worldclock::key 三事件+存档完成）。
pub fn consumers_for(key: u32) -> &'static [ConsumerEntry] {
    match key {
        worldclock::key::GAME_TICK => &[
            ConsumerEntry {
                name: "record-chain-dispatch",
                status: ConsumerStatus::Closed,
                chain: "FUN_6f30ada0(env+8,&evt)——事件入记录链（所有事件公共入口）",
                evidence: "E-0231 事实D；E-0219 事实①",
            },
            ConsumerEntry {
                name: "command-pump-chain",
                status: ConsumerStatus::Closed,
                chain: "FUN_6f3098d0(case 0x1e/0x1f)→FUN_6f310c80→FUN_6f3086a0",
                evidence: "E-0231 五问题②（已证序）；E-0219 事实①；E-0210 事实②",
            },
            ConsumerEntry {
                name: "session-state-turn-tail",
                status: ConsumerStatus::Closed,
                chain: "FUN_6f312740(PAUSED) 时钟泵 turn 尾（状态 5→6）",
                evidence: "E-0231 事实F4/F1",
            },
            ConsumerEntry {
                name: "world-simulation-body",
                status: ConsumerStatus::Pending,
                chain: "GameTick handler FUN_6f34d430（9B 桩）→FUN_6f02efc0 门 [管理器+0x38]==0→定时器管理器域四步（6f036e70/6f036fb0/6f036f10/6f037050）→四族 fire 体 FUN_6f0370f0/7140/7190/71e0——**四族结构/最小堆/fire 形状已建模（tick_consumers::TimerDomain，形状级零业务：族1 回调=分发站调用形状、trigger 评估不实现）**；注册面（TimerCreate 带）与族2/3/4 业务身份未开（沿留）——无行为实现红线",
                evidence: "E-0231 事实G+raw u；v..ad 事实J（刀11 形状建模）",
            },
            ConsumerEntry {
                name: "jass-tick-execution",
                status: ConsumerStatus::Closed,
                chain: "链级已接线真执行（tick_exec 接线泵刀：world_entry ScriptLane 车道→tick_runtime GameTick 子步钩 script_game_tick→TickExecDomain 泵——门→四步→族1 fire FUN_6f0370f0→分发站 FUN_6f27b0b0→点火 FUN_6f27c020→动作环→JASS 帧栈；TimerStart 双通道/TriggerRegisterTimerEvent 同键 **0x80204** 注册面在 tick_exec 执行域；**无独立执行站**=事实K 定谳承载；单一定时器管理器域〔车道在场=形状域不双步〕；native 覆盖边界=触发器域+Timer 五体+GetHandleId 恒等，其余 Unsupported{fn_va} 禁静默；条件评估受 E-0211 P②/P③ 约束=结构化停；VM 双回调=变量/数组写监视〔勘正，非 tick 执行站〕；TimerGetElapsed 计算体未逐=结构化拒）",
                evidence: "E-0231 事实G/J/K+四问②；E-0211 增补P/Q；tick_exec 班 f65c3ce0+接线泵刀",
            },
            ConsumerEntry {
                name: "unit-movement",
                status: ConsumerStatus::Unsupported,
                chain: "无证据（世界模拟本体未开）",
                evidence: "E-0231 未决①",
            },
            ConsumerEntry {
                name: "pathing",
                status: ConsumerStatus::Unsupported,
                chain: "无证据（世界模拟本体未开）",
                evidence: "E-0231 未决①",
            },
            ConsumerEntry {
                name: "combat-damage",
                status: ConsumerStatus::Unsupported,
                chain: "无证据（世界模拟本体未开）",
                evidence: "E-0231 未决①",
            },
            ConsumerEntry {
                name: "ai",
                status: ConsumerStatus::Unsupported,
                chain: "无证据（世界模拟本体未开）",
                evidence: "E-0231 未决①",
            },
        ],
        worldclock::key::IDLE_TICK => &[
            ConsumerEntry {
                name: "record-chain-dispatch",
                status: ConsumerStatus::Closed,
                chain: "FUN_6f30ada0(env+8,&evt)",
                evidence: "E-0231 事实D",
            },
            ConsumerEntry {
                name: "idle-observers",
                status: ConsumerStatus::Closed,
                chain: "FUN_6f34d440→FUN_6f361830（CGameUI+0x238 += 载荷）→FUN_6f175cf0()==1→FUN_6f175d00()（二跳两体未开=沿留 4——调用形状登记）；执行模型=tick_consumers::IdleUi",
                evidence: "E-0231 事实G+raw n/p（三态表更新建议执行）",
            },
        ],
        worldclock::key::ASYNC_IDLE_TICK => &[
            ConsumerEntry {
                name: "record-chain-dispatch",
                status: ConsumerStatus::Closed,
                chain: "FUN_6f30ada0(env+8,&evt)",
                evidence: "E-0231 事实D",
            },
            ConsumerEntry {
                name: "idle-observers",
                status: ConsumerStatus::Closed,
                chain: "FUN_6f34d3d0→FUN_6f3617d0（CGameUI+0x23c/+0x384 += 载荷）→>3.0：FUN_6f36ffb0([game+0x28] word)+清零→[CGameUI+0x258]==0→FUN_6f02eef0 到期批处理（批内=定时器管理器域本体 Pending）；执行模型=tick_consumers::IdleUi",
                evidence: "E-0231 事实G+raw n/p（三态表更新建议执行）",
            },
        ],
        netsession::va::KEY_SAVE_COMPLETE => &[
            ConsumerEntry {
                name: "record-chain-dispatch",
                status: ConsumerStatus::Closed,
                chain: "FUN_6f30ada0（存档完成站 FUN_6f30b460 站内派发）",
                evidence: "E-0231 事实F3",
            },
            ConsumerEntry {
                name: "save-flow-observer",
                status: ConsumerStatus::Pending,
                chain: "存档流程消费方未取",
                evidence: "E-0210 事实②（save/录像带在档，消费序未逐段）",
            },
        ],
        _ => &[],
    }
}

/// 宿主契约登记（非事件键绑定：本仓接线的通知面；原版对应面在 chain 注记）。
pub fn host_contracts() -> &'static [ConsumerEntry] {
    &[
        ConsumerEntry {
            name: "hud-refresh-notification",
            status: ConsumerStatus::Closed,
            chain: "宿主契约：每 drive 一发刷新通知——原版 HUD 刷新在渲染分链独立（FUN_6f09be30→FUN_6f175550；CGameUI 每帧清理 FUN_6f352bf0），非 GameTick 驱动",
            evidence: "E-0231 事实E；E-0213 面三",
        },
        ConsumerEntry {
            name: "jass-session-hook-registration",
            status: ConsumerStatus::Closed,
            chain: "挂点登记（FUN_6f7e3200 双回调登记可查询；v..ad 勘正：回调=解释器 case 0x11/0x12 变量/数组写监视，非 tick 执行站——tick 期执行仍 Pending，见 GAME_TICK 表）",
            evidence: "E-0231 事实A 第 11 段+事实K 勘正（四问②）",
        },
        ConsumerEntry {
            name: "observer-save-arm",
            status: ConsumerStatus::Closed,
            chain: "泵 fire 0x06→观察者对→FUN_6f251820 Save 臂：FUN_6f30e090 可存档门→FUN_6f30ef30 存档暂停站（ret==0∧CGameUI→分发体 (1,0xff,1,0,0) UI 本地回退不调站）→game∧001c→FUN_6f266b00(cmd+0x18)=[game+0x3e8]=0+FUN_6f266e10(0x80303,0)（GameEvent 消费方未建模=形状）→在局门==0→6f2a2070(0x104)→簿记对→尾体；执行模型=cmd_observer::save_arm_plan+world_entry 帧尾",
            evidence: "E-0231 事实L+e0231ad raw 全伪码+ae 定谳（刀10 消费）",
        },
        ConsumerEntry {
            name: "observer-station-dispatch",
            status: ConsumerStatus::Closed,
            chain: "泵 fire 0x01/0x02→FUN_6f30ada0 观察者对（接口类名=沿留 1）→FUN_6f354240 分发体（CGameUI thiscall：判定 [CGameUI+0x258] 写/站体路由仅 sender≠0xff——0xff=UI 本地暂停只写 CGameUI 域）→FUN_6f30d880(local_170==0)/FUN_6f30d910 站体→SetGameState(5/4)；执行模型=cmd_observer+world_entry 帧尾路由",
            evidence: "E-0231 事实L（v..ad 轮）+raw x/ad；刀7 沿留①解禁",
        },
    ]
}
