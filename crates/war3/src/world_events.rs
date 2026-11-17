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
//! - `Unsupported`：无证据面——AGENTS 红线不实现，不猜回退。（单位移动/
//!   pathing 两行已于 2026-11-17 依 E-0250 升 `Pending`：证据面在档+执行模型
//!   在册〔world_runtime::unit_orders/pathing 可走性面〕，终边未全闭；战斗
//!   伤害/AI 仍 Unsupported。）
//!
//! 落位：lib.rs 正式注册（刀5 集成）；消费者执行模型=crate::tick_consumers。
//! 触发器事件**源侧**三态档=[`trigger_sources`]（刀16：注册族 21 行——
//! TimerEvent 唯一 Closed 源/Pending 无自主激发/Unsupported 红线）。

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
                chain: "链级已接线真执行（tick_exec 接线泵刀：world_entry ScriptLane 车道→tick_runtime GameTick 子步钩 script_game_tick→TickExecDomain 泵——门→四步→族1 fire FUN_6f0370f0→分发站 FUN_6f27b0b0→点火 FUN_6f27c020→动作环→JASS 帧栈；TimerStart 双通道/TriggerRegisterTimerEvent 同键 **0x80204** 注册面在 tick_exec 执行域；**无独立执行站**=事实K 定谳承载；单一定时器管理器域〔车道在场=形状域不双步〕；native 覆盖边界=触发器域+Timer 五体+GetHandleId 恒等，其余 Unsupported{fn_va} 禁静默；条件评估受 E-0211 P②/P③ 约束=结构化停；VM 双回调=变量/数组写监视〔勘正，非 tick 执行站〕；TimerGetElapsed 计算体未逐=结构化拒；**触发器事件 journal=tick_exec 域逐边落档〔注册/监听挂载/fire/分发站/动作环——单调 seq+回放确定性在测，刀16〕**）",
                evidence: "E-0231 事实G/J/K+四问②；E-0211 增补P/Q；tick_exec 班 f65c3ce0+接线泵刀+刀16 journal",
            },
            ConsumerEntry {
                name: "unit-movement",
                status: ConsumerStatus::Pending,
                chain: "订单下发链+步进执行链已证（E-0250 事实A/H/L/M）：泵 fire（FUN_6f30ada0 宿主+4/+0x10 双槽 vt[+0x10]）→CGroup 消费带（FUN_6f216530/600/3f0）→推入原语（FUN_6f680620/540/6d0）→CAbilityMove 记录（vt 0x6fa34fd8 七槽）→到期批处理（FUN_6f02eef0 三步族→FUN_6f6b6700→FUN_6f773bf0→FUN_6f11fde0/FUN_6f11fba0 施加→FUN_6f10cb20 写位+vt 槽21 通知）；步进尾段/中段/软开方/通知同步未闭合（0xd019c/ε 仅证据锚）；接单审计=world_runtime::unit_orders（tick 仅 Pending，零运动执行）；终边未闭=观察者对象身份（沿留⑪）+重臂周期（R-UC-2）+中段合成边（R-UM-1）",
                evidence: "E-0231 未决①；E-0250 主班+增补班（事实A/H/I/J/K/L/M）",
            },
            ConsumerEntry {
                name: "pathing",
                status: ConsumerStatus::Pending,
                chain: "可走性查询面已证（E-0250 事实D/E/N）：world→格 FUN_6f7231a0（1 格=128.0）/类型→掩码 FUN_6f1e3be0/格项 u32 高字节位面∧低 24 连通域链/查询器 FUN_6f0f5100（点/横纵程/环 8 邻/向型探针四类采样器穷尽消费面）；**寻路主算法体=未见（消费面穷尽级）**——查询模型=pathing::WalkabilityGrid 三态结局；CantPath 事件类锚在档（沿留⑭）；已证链零可走性消费不足以补齐运动算法，执行仍 Pending",
                evidence: "E-0231 未决①；E-0250 主班（事实D/E）+增补班（事实N）",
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

/// 触发器事件**源侧**三态登记（2026-11-16 刀16 触发器事件源班；与
/// [`consumers_for`] 的消费侧登记分立）。
///
/// 注册侧 21 native 五步链全闭（E-0211 增补P M②：①型门→②解码 thunk→
/// ③值域门+键算术（键=0x80200+枚举）→④族专属订阅体 FUN_6f25cXX→
/// ⑤AUEventRegNode 挂 trigger+0x28+Hevent 注册；产品面=
/// `crate::script_runtime::trigger_events::REGISTRATION_FAMILY`）。本表
/// 回答另一侧——「每个注册族的事件**从哪里来**」：
/// - `Closed`：源已证且产品已接线（**唯一**=TimerEvent：族1 fire 体
///   FUN_6f0370f0〔[node+0x18] vt 槽3=分发站——增补Q P① 定谳〕骑
///   GameTick，双通道〔订阅体 FUN_6f25cce0/TimerStart ④自订阅
///   FUN_6f22c070〕，`tick_exec` 域真执行+journal 落档）；
/// - `Pending`：发射/激发链或所属域**静态在档**但消费语义未取（产品
///   **无自主激发面**——注册+显式分发 only）；
/// - `Unsupported`：源=无证据域（单位行为/区域进出判定/世界交互——与
///   GAME_TICK 表 Unsupported 四项同源红线），不实现不猜。
///
/// **顺序纪律**：触发顺序只按证据序——族最小堆（到期 [node+4]+注册序
/// [node+0x14] 平键 tiebreak，E-0231 事实J）+动作添加序（动作环走序）；
/// **不以 JASS API 名序或经验序断言**（任务红线）。
pub fn trigger_sources() -> &'static [ConsumerEntry] {
    &[
        // ── Pending：VM 写监视激发面在档、匹配语义未证 ──────────────
        ConsumerEntry {
            name: "TriggerRegisterVariableEvent",
            status: ConsumerStatus::Pending,
            chain: "对象参数族；激发面=VM 变量/数组写监视回调 B FUN_6f269860（解释器 case 0x11/0x12 调用——名查→[域+0x254]=值+[域+0x24c]=键→vt 槽4 虚调）静态在档；变量名匹配/界限语义与运行期面未证——无自主激发",
            evidence: "E-0231 v..ad 四问②勘正+增补 af..ai §8；E-0211 增补P M②/Q 沿留",
        },
        // ── Closed：唯一已证且已接线源 ─────────────────────────────
        ConsumerEntry {
            name: "TriggerRegisterTimerEvent",
            status: ConsumerStatus::Closed,
            chain: "族1 fire 体 FUN_6f0370f0（[node+0x18] vt 槽3=分发站 FUN_6f27b0b0——源侧 walker 定谳）←FUN_6f0437e0(timeout,0x80204,trigger,periodic,0) 订阅原语；执行链=GameTick 泵→四步→族1 fire→分发站→点火→动作环（tick_exec 域真执行+触发器事件 journal）",
            evidence: "E-0211 增补Q（P①）/增补P M②；E-0231 事实J/K；tick_exec 班+刀16 journal",
        },
        ConsumerEntry {
            name: "TriggerRegisterTimerExpireEvent",
            status: ConsumerStatus::Pending,
            chain: "对象参数族（timer 到期挂接）；订阅体源侧未逐——族1 walker 定谳仅证 TimerEvent 键 0x80204 双通道，本族激发路未证",
            evidence: "E-0211 增补P M②（订阅体族 FUN_6f25cXX 未逐体）；增补Q",
        },
        ConsumerEntry {
            name: "TriggerRegisterGameStateEvent",
            status: ConsumerStatus::Pending,
            chain: "固定键 0x80268（订阅带 FUN_6f25c6f0）；激发链静态在档=VM 写监视回调 B FUN_6f269860（名查→[域+0x254]=值+[域+0x24c]=0x80268→vt 槽4 虚调）；匹配语义（名查表/limitop 评估）与运行期面未证——无自主激发",
            evidence: "E-0231 增补 af..ai §8-2/v..ad 四问②；E-0211 增补Q 续二",
        },
        ConsumerEntry {
            name: "TriggerRegisterDialogEvent",
            status: ConsumerStatus::Pending,
            chain: "源=对话框 UI 交互（E-0089 对话框域在档——确认弹窗族）；事件发射体未取",
            evidence: "E-0089/E-0121；E-0211 增补P M②（源侧未开）",
        },
        ConsumerEntry {
            name: "TriggerRegisterDialogButtonEvent",
            status: ConsumerStatus::Pending,
            chain: "源=对话框按钮点击（同上 UI 域）；发射体未取",
            evidence: "E-0089；E-0211 增补P M②（源侧未开）",
        },
        ConsumerEntry {
            name: "TriggerRegisterGameEvent",
            status: ConsumerStatus::Pending,
            chain: "键=0x80200+枚举（域 {0..=0xa,0x100..=0x104}）；已证发射站两处=FUN_6f266ae0〔发 0x80300=+0x100，世界启动尾段 game+0x3e8 清零伴发〕+FUN_6f266b00→FUN_6f266e10(0x80303,0)〔Save 臂〕——发射→订阅触发器派发的消费链未建模",
            evidence: "E-0231 事实A 尾四体/ae 定谳 4/刀10；E-0211 增补P M②",
        },
        ConsumerEntry {
            name: "TriggerRegisterPlayerStateEvent",
            status: ConsumerStatus::Pending,
            chain: "注册链已闭（state<0x1a 值域门）；玩家状态变更发射面未取证（订阅体源域未建模）",
            evidence: "E-0211 增补P M②；源侧未开",
        },
        ConsumerEntry {
            name: "TriggerRegisterPlayerEvent",
            status: ConsumerStatus::Pending,
            chain: "注册链已闭（enum<0x100 值域门）；玩家对象事件发射面未取证（订阅体 FUN_6f25cXX 源域未建模）",
            evidence: "E-0211 增补P M②；源侧未开",
        },
        // ── Unsupported：源=无证据域（单位行为/交互——红线不实现） ──
        ConsumerEntry {
            name: "TriggerRegisterPlayerUnitEvent",
            status: ConsumerStatus::Unsupported,
            chain: "源=单位域事件（世界模拟本体未决①+单位行为域零证据——GAME_TICK 表 Unsupported 四项同源）",
            evidence: "E-0231 未决①；world_events GAME_TICK 表",
        },
        ConsumerEntry {
            name: "TriggerRegisterPlayerAllianceChange",
            status: ConsumerStatus::Pending,
            chain: "源=联盟变更（玩家域命令/逻辑）；发射面未取证",
            evidence: "E-0211 增补P M②（源侧未开）",
        },
        ConsumerEntry {
            name: "TriggerRegisterPlayerChatEvent",
            status: ConsumerStatus::Pending,
            chain: "源=玩家聊天命令（网络命令域：泵 68 分支表在档）；聊天文本→订阅族分发链未取",
            evidence: "E-0210 事实②；E-0211 增补P M②",
        },
        ConsumerEntry {
            name: "TriggerRegisterUnitStateEvent",
            status: ConsumerStatus::Unsupported,
            chain: "源=单位状态变更（单位域零证据）",
            evidence: "E-0231 未决①；world_events GAME_TICK 表",
        },
        ConsumerEntry {
            name: "TriggerRegisterDeathEvent",
            status: ConsumerStatus::Unsupported,
            chain: "源=单位死亡（combat-damage 域零证据）",
            evidence: "E-0231 未决①；world_events combat-damage Unsupported",
        },
        ConsumerEntry {
            name: "TriggerRegisterUnitEvent",
            status: ConsumerStatus::Unsupported,
            chain: "源=单位域事件（世界模拟本体未决①+单位行为域零证据）",
            evidence: "E-0231 未决①；world_events GAME_TICK 表",
        },
        ConsumerEntry {
            name: "TriggerRegisterFilterUnitEvent",
            status: ConsumerStatus::Unsupported,
            chain: "源=单位域事件（同 TriggerRegisterUnitEvent——过滤器形同域）",
            evidence: "E-0231 未决①；world_events GAME_TICK 表",
        },
        ConsumerEntry {
            name: "TriggerRegisterUnitInRange",
            status: ConsumerStatus::Unsupported,
            chain: "源=单位位置/接近判定（unit-movement 域零证据）",
            evidence: "E-0231 未决①；world_events unit-movement Unsupported",
        },
        ConsumerEntry {
            name: "TriggerRegisterEnterRegion",
            status: ConsumerStatus::Unsupported,
            chain: "源=单位进出区域判定（unit-movement 域零证据）",
            evidence: "E-0231 未决①；world_events unit-movement Unsupported",
        },
        ConsumerEntry {
            name: "TriggerRegisterLeaveRegion",
            status: ConsumerStatus::Unsupported,
            chain: "源=单位进出区域判定（unit-movement 域零证据）",
            evidence: "E-0231 未决①；world_events unit-movement Unsupported",
        },
        ConsumerEntry {
            name: "TriggerRegisterTrackableHitEvent",
            status: ConsumerStatus::Unsupported,
            chain: "源=世界交互（trackable 域零证据）",
            evidence: "E-0231 未决①；AGENTS 红线（无证据不实现）",
        },
        ConsumerEntry {
            name: "TriggerRegisterTrackableTrackEvent",
            status: ConsumerStatus::Unsupported,
            chain: "源=世界交互（trackable 域零证据）",
            evidence: "E-0231 未决①；AGENTS 红线（无证据不实现）",
        },
    ]
}
