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
//! 触发器事件**源侧**三态档=[`trigger_sources`]（刀16 建表 21 行；
//! 2026-11-17 E-0263 第二刀消费窗扩张=证据面 11 Closed/7 Pending/
//! 3 Unsupported；同日 E-0267 消费刀收口区域两行=**13 Closed/5 Pending/
//! 3 Unsupported**——死亡族=emit_unit_death、区域族=region_detect+
//! emit_region_event 可执行通路；聊天=近闭 Pending 零点火面）。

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
                chain: "GameTick handler FUN_6f34d430（9B 桩）→FUN_6f02efc0 门 [管理器+0x38]==0→按 WS10 七队列全景走查四主队（族1=[mgr+0x40] Agile/Timer Dispatch/Queue、族2=[0x6fbc5fb0]+0x14 Ipse/Relation Dispatch/Queue、族3=+0xbc Ipse/Behavior Dispatch/Queue、族4=+0x164 Ipse/PrMaps Optimizer/Queue——门体 lea 序 {0x14,0xbc,0x164}；每队列=族壳→步进→fire＝WS3_FIRE_CHAIN 有序表：族1=0x6f0325c0/6f036e70/6f0370f0、族2=0x6f032600/6f036fb0/6f037190、族3=0x6f0325e0/6f036f10/6f037140、族4=0x6f032620/6f037050/6f0371e0）→四族 fire：族1=分发站（jass-tick-execution 行 Closed 承载；收割窗执行＝TIMER-EV2② 同收割可重弹，GAME-TICK-W R226 候选 A）、族2/3=vt+0x48 槽18（CBhPoBehavior ret4 空桩／CBhPoProjectile 真体＝委托 motion chain 单源——执行位边已接线）、族4=直调 FUN_6f0fa680（tile id 变更旗位图一次性消费＝dispatch_dirty_tiles 真执行已接线）；产品承载=TimerDomain families[0..3]（形状级最小堆/fire 全形）＋tick_exec 执行位；步进值源=[堆+0x48] 固定 300.0f 纪元回绕周期（TIMER-EV4 G1）；(l) 伴队三件（族1(l)=mgr+0x44 双趟／族2(l)=+0x68／族3(l)=+0x110）走 AsyncIdle 泵 FUN_6f02eef0、重建体 FUN_6f035f30 冲刷族2(l)/族3(l)（各双趟）——(l) 队承载=world_sim_sub::async_idle AsyncIdlePump＋rebuild_flush（WS12/WS13 体级转录，R231；内容注册面沿留——见 seven_queue_panorama）；注册面（TimerCreate 带）未开（沿留）——订阅通道 23 站全落族1 域（WS7/WS9）",
                evidence: "E-0231 事实G/J/K+raw u；v..ad 事实J（刀11 形状建模）；WSIM-EV/EV2/EV3 §WS1–WS11（§WS10 七队列全景）＋WSIM-W 消费注记（GAME-TICK-W R226 接线）",
            },
            ConsumerEntry {
                name: "jass-tick-execution",
                status: ConsumerStatus::Closed,
                chain: "链级已接线真执行（tick_exec 接线泵刀：world_entry ScriptLane 车道→tick_runtime GameTick 子步钩 script_game_tick→TickExecDomain 泵——门→四步→族1 fire FUN_6f0370f0→分发站 FUN_6f27b0b0→点火 FUN_6f27c020→动作环→JASS 帧栈；TimerStart 双通道/TriggerRegisterTimerEvent 同键 **0x80204** 注册面在 tick_exec 执行域；**无独立执行站**=事实K 定谳承载；单一定时器管理器域〔车道在场=形状域不双步〕；native 覆盖边界=触发器域+Timer 五体+GetHandleId 恒等，其余 Unsupported{fn_va} 禁静默；条件评估受 E-0211 P②/P③ 约束=结构化停；VM 双回调=变量/数组写监视〔勘正，非 tick 执行站〕；TimerGetElapsed 读数=FUN_6f2148d0 核（E-0231 增补（JGAP-EV）Q3 落码，负值保留）；**触发器事件 journal=tick_exec 域逐边落档〔注册/监听挂载/fire/分发站/动作环——单调 seq+回放确定性在测，刀16〕**）",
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
                chain: "FUN_6f34d3d0→FUN_6f3617d0（CGameUI+0x23c/+0x384 += 载荷）→>3.0：FUN_6f36ffb0([game+0x28] word)+清零→[CGameUI+0x258]==0→FUN_6f02eef0 到期批处理（WS10 七队列全景：泵走查三 (l) 队＝族1(l) mgr+0x44 双趟＋族2(l) +0x68＋族3(l) +0x110；重建体 FUN_6f035f30 冲刷族2(l)/族3(l) 各双趟＝泵面伴生走查宿主；批内=定时器管理器域本体 Pending——(l) 队承载=world_sim_sub::async_idle AsyncIdlePump（WS12 泵/走查体级，R231）＋rebuild_flush 冲刷执行域（WS13），见 seven_queue_panorama）；执行模型=tick_consumers::IdleUi",
                evidence: "E-0231 事实G+raw n/p（三态表更新建议执行）；WSIM-EV3 §WS10（GAME-TICK-W R226 注记）",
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

/// 七队列×走查宿主×产品承载全景行（WS10 重排登记——GAME-TICK-W R226 整合
/// 窗对账结论落档；R231 WSIM-W2 起 (l) 队/重建冲刷承载位升级）。
///
/// 队列身份单源＝`tick_consumers::WS10_QUEUE_WALK_HOSTS`（队列名/槽/走查宿
/// 主三列 const join，本表不复制）；本表登记的是**产品侧**两列：承载（模型/
/// 转录核锚）与执行位/接线面。逐队列产品建模完备性：四主队（GameTick 门体）
/// 承载+执行位在案；三 (l) 队（AsyncIdle 泵＋重建体 `FUN_6f035f30` 冲刷）
/// ＝R231 起 `world_sim_sub::async_idle`/`rebuild_flush` 形状级承载（WS12/
/// WS13 泵/走查/冲刷体级转录）——**内容注册面与执行域接线沿留**＝`Pending`
/// 维持（不伪造内容侧）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueuePanoramaRow {
    /// 队列名（WS10 全景行直引）。
    pub queue: &'static str,
    /// 槽/偏移（族1 对=`AGILE_DATA+0x40/+0x44`；族2/3/4 对相对 `[0x6fbc5fb0]`）。
    pub slot: u32,
    /// 走查宿主（WS10 定谳行）。
    pub walk_host: &'static str,
    /// 产品承载（模型/转录核锚）。
    pub carrier: &'static str,
    /// 执行位/接线面（GAME-TICK-W R226 后）。
    pub execution: &'static str,
    /// 产品建模完备性（`Closed`=承载＋执行位可执行消费；`Pending`=形状级/
    /// 委托登记/缺席登记）。
    pub status: ConsumerStatus,
}

/// 七队列全景（行序＝`WS10_QUEUE_WALK_HOSTS`；GAME-TICK-W R226 对账清单落
/// 档；R231 WSIM-W2：三 (l) 队与重建冲刷按 WS12/WS13 补形状级承载——
/// `world_sim_sub::async_idle`/`rebuild_flush`；内容侧仍 Pending）。
pub fn seven_queue_panorama() -> Vec<QueuePanoramaRow> {
    use crate::tick_consumers::WS10_QUEUE_WALK_HOSTS;
    // 产品承载/执行位登记（按 WS10 行序；队列身份三列从单源 join）。
    const CARRIER_EXEC: [(&str, &str, ConsumerStatus); 7] = [
        (
            "TimerDomain families[0]（形状级最小堆/fire 全形，tick_consumers）＋订阅通道 23 站全落本域（WS7/WS9）",
            "族1 fire=分发站 vt 槽3——tick_exec execute_family1_fire 真执行（jass-tick-execution 行 Closed）；收割窗执行＝TIMER-EV2② 同收割可重弹（R226 候选 A）",
            ConsumerStatus::Closed,
        ),
        (
            "world_sim_sub::async_idle AsyncIdlePump.lanes[0]（WS12 泵/走查体级承载，R231——走查力学=TimerDomain 单源步进核复用；内容注册面=沿留）",
            "走查宿主=AsyncIdle 泵 FUN_6f02eef0（双趟 0x6f02ef20/0x6f02ef82＝量子趟+尾段趟，R231 泵模型）；内容执行域沿留",
            ConsumerStatus::Pending,
        ),
        (
            "TimerDomain families[1]（形状级）",
            "族2 fire=vt+0x48 槽18（CBhPoBehavior ret4 空桩／CBhPoProjectile 真体＝委托 motion chain 单源）——tick_exec 执行位边 FamilyDispatch（R226 接线）",
            ConsumerStatus::Pending,
        ),
        (
            "world_sim_sub::async_idle AsyncIdlePump.lanes[1]（同族1(l)——WS12 承载，R231）",
            "走查宿主=泵＋重建体 FUN_6f035f30（双趟 0x6f036056/0x6f036087＝rebuild_flush 趟2，R231 执行域模型）；内容执行域沿留",
            ConsumerStatus::Pending,
        ),
        (
            "TimerDomain families[2]（形状级）＋E-0250 类型#1 comp 队列单队列承载（motion chain——mgr+0xbc 门体驱动/mgr+0x110 泵驱动，bit31 队选位）",
            "族3 fire=vt+0x48（同族2）——tick_exec 执行位边；comp 体真执行=motion chain drive（vt48_dispatch）",
            ConsumerStatus::Pending,
        ),
        (
            "world_sim_sub::async_idle AsyncIdlePump.lanes[2]（WS12 承载，R231）＋motion chain 单队列承载＝E-0250 C7（泵面内容载体）",
            "motion_due_batch（tick_runtime AsyncIdle 钩）→ChainHostBridge.drive；重建体 FUN_6f035f30 冲刷（双趟 0x6f0360b8/0x6f0360ec＝rebuild_flush 趟4，R231 执行域模型）",
            ConsumerStatus::Pending,
        ),
        (
            "TimerDomain families[3]（形状级）＋prmaps_patrol 转录核（分发器/巡检体/复检体全形）执行域实例=TickExecCore.prmaps_patrol",
            "族4 fire 直调 FUN_6f0fa680——真执行已接线 dispatch_dirty_tiles（变更旗位图显式输入面 prmaps_mark_dirty_tile；E-0267 注册侧写方＝R231 geom_region 写链锚消费）",
            ConsumerStatus::Closed,
        ),
    ];
    WS10_QUEUE_WALK_HOSTS
        .iter()
        .zip(CARRIER_EXEC.iter())
        .map(
            |((queue, slot, walk_host), (carrier, execution, status))| QueuePanoramaRow {
                queue,
                slot: *slot,
                walk_host,
                carrier,
                execution,
                status: *status,
            },
        )
        .collect()
}

/// 触发器事件**源侧**三态登记（2026-11-16 刀16 触发器事件源班建表；
/// 2026-11-17 E-0263 触发器事件源第二刀消费窗扩张——证据面口径 11
/// Closed/7 Pending/3 Unsupported，与 [`consumers_for`] 的消费侧登记
/// 分立）。
///
/// 注册侧 21 native 五步链全闭（E-0211 增补P M②：①型门→②解码 thunk→
/// ③值域门+键算术（键=0x80200+枚举）→④族专属订阅体 FUN_6f25cXX→
/// ⑤AUEventRegNode 挂 trigger+0x28+Hevent 注册；产品面=
/// `crate::script_runtime::trigger_events::REGISTRATION_FAMILY`）。本表
/// 回答另一侧——「每个注册族的事件**从哪里来**」：
/// - `Closed`（E-0263 §6 证据面口径+产品通路面）：源→注册→fire 静态链
///   **全环闭合**，且产品 fire 通路在档——死亡族=`tick_exec::
///   emit_unit_death` 可执行通路（fire 核 FUN_6f245080 转录+分发站+动作环
///   真执行，journal 逐边落档，e2e 钉值）；VariableEvent/GameStateEvent=
///   激发面产品已接线（VM 写监视通道）；其余行=注册面接线+fire 核同构
///   通路锚在档。**世界侧自主激发体归 [`consumers_for`] GAME_TICK 表各
///   行**（combat-damage Unsupported 红线不动——源侧表与消费侧表分立）；
/// - `Pending`：链近闭但**唯一空洞未闭**（EnterRegion/LeaveRegion=上游
///   检测站 imm 零命中；PlayerChatEvent=派发体 FUN_6f2526c0 未逐）或
///   发射/激发链静态在档消费语义未取（TimerExpire/Dialog/DialogButton/
///   GameEvent）——**产品零点火面，禁伪造点火**；
/// - `Unsupported`：源=无证据域（单位状态变更/trackable 世界交互——
///   AGENTS 红线不实现，不猜回退）。
///
/// **顺序纪律**：触发顺序只按证据序——族最小堆（到期 [node+4]+注册序
/// [node+0x14] 平键 tiebreak，E-0231 事实J）+观察者桶走查（FUN_6f056340
/// ——产品面=注册序迭代，引擎桶节点序未钉=未决登记）+动作添加序（动作
/// 环走序）；**不以 JASS API 名序或经验序断言**（任务红线）。
pub fn trigger_sources() -> &'static [ConsumerEntry] {
    &[
        // ── Closed（11 行：E-0263 §6 证据面全环+产品通路面） ────────
        ConsumerEntry {
            name: "TriggerRegisterTimerEvent",
            status: ConsumerStatus::Closed,
            chain: "族1 fire 体 FUN_6f0370f0（[node+0x18] vt 槽3=分发站 FUN_6f27b0b0——源侧 walker 定谳）←FUN_6f0437e0(timeout,0x80204,trigger,periodic,0) 订阅原语；执行链=GameTick 泵→四步→族1 fire→分发站→点火→动作环（tick_exec 域真执行+触发器事件 journal）",
            evidence: "E-0211 增补Q（P①）/增补P M②；E-0231 事实J/K；tick_exec 班+刀16 journal",
        },
        ConsumerEntry {
            name: "TriggerRegisterVariableEvent",
            status: ConsumerStatus::Closed,
            chain: "对象参数族；激发面=VM 变量/数组写监视回调 B FUN_6f269860（解释器 case 0x11/0x12 调用——名查→[域+0x254]=值+[域+0x24c]=键→vt 槽4 虚调）——E-0242 链闭合+消费已接线（stream_vm 写监视通道真执行）；E-0263 §4 对照=与八族共用 CObserver 基座设施（slot0/2/4/5/21 八类共表——族间无独立机制）",
            evidence: "E-0242 主班+消费注记；E-0263 §4/§6；E-0231 v..ad 四问②勘正+增补 af..ai §8",
        },
        ConsumerEntry {
            name: "TriggerRegisterGameStateEvent",
            status: ConsumerStatus::Closed,
            chain: "固定键 0x80268（订阅带 FUN_6f25c6f0）；激发链=整数/浮点 stat 写差报（FUN_6f10d5d0/FUN_6f10e2c0 值变化门）→差报→notify→CScriptEvent{0x80268}→trigger——E-0248 整数线全环+消费已接线（game_state_events 注册表+GameStateWritten journal 差报边）",
            evidence: "E-0248 主班+消费刀；E-0263 §4/§6（CObserver 基座同设施对照）",
        },
        ConsumerEntry {
            name: "TriggerRegisterDeathEvent",
            status: ConsumerStatus::Closed,
            chain: "固定键 0x80259（widget 面）：注册链 FUN_6f25c350 双桶挂接（widget 桶 0xd01a0←sub/sub 自桶 0x80259←trigger）→发射=FUN_6f633650 素 CEvent{0xd01a0}→dedw notify FUN_6f25e6d0（门→归因→CScriptEvent{0x80259}）→sub 桶→**FUN_6f0562e0 CObserver 槽4 纯转发（147B 体级——E-0263 §5 补链）**→FUN_6f056340 桶走查→CTriggerWar3 槽3 分发站；产品=emit_unit_death 可执行通路（fire 核 FUN_6f245080 转录+分发站+动作环——journal DeathEmitted/DeathFireCore/Dispatched/ActionRun，e2e 钉值）",
            evidence: "E-0247 主班（三键族+death_gate 消费）+crossnotify 增补；E-0263 §1/§5/§6",
        },
        ConsumerEntry {
            name: "TriggerRegisterUnitEvent",
            status: ConsumerStatus::Closed,
            chain: "键=0x80200+枚举（门域 {0x34..0x58}∪{0x119..0x129}——EVENT_UNIT_DEATH=53 域内）；CUnitEventReg 全环（vtable 0x6f9743b8 slot3=FUN_6f25f5a0 notify 体级+类名直读）——死亡/攻击/订单/InRange 发射站+45 单位线 wrapper（FUN_6f65d6e0 单位自桶发射原语）普查带；产品=死亡面 emit_unit_death 可执行通路（0x80235 单位自桶——e2e 钉值）；攻击（FUN_6f65dbb0）/订单（FUN_6f65e5e0/6f65fb80）发射站锚在档=fire 核同构通路（世界侧上游体归 consumers_for 表 combat-damage/E-0210 域）",
            evidence: "E-0263 §1/§2/§5/§6（vtable 全表+wrapper 普查）；E-0211 增补Y（门域勘正）",
        },
        ConsumerEntry {
            name: "TriggerRegisterFilterUnitEvent",
            status: ConsumerStatus::Closed,
            chain: "键=0x80200+枚举（同 UnitEvent 域）；filter 通道闭=CUnitEventReg notify FUN_6f25f5a0 内 filter [this+0x44] vt+0x78 评估（与 UnitEvent 惰建 FUN_6f258d60 同域——E-0263 §2 体级）；产品注记=filter boolexpr 子树求值=P② 结构化停（fire 通路 filter 门读数供给，与条件聚合器同约束）",
            evidence: "E-0263 §2/§6（filter [this+0x44] 通道）；E-0211 增补P M②",
        },
        ConsumerEntry {
            name: "TriggerRegisterUnitInRange",
            status: ConsumerStatus::Closed,
            chain: "固定键 0x8023d（本刀 event_key 同步）：注册核 FUN_6f25cac0→RangeListener 工厂 FUN_6f03ee40（\"Position.cpp:0xb6\"，0x10B 对象）→FUN_6f045f20 注册+trigger 挂 0x8023d；fire 站=FUN_6f65e830（gate→借出 ctx→FUN_6f67c1e0/FUN_6f67b560→FUN_6f65d6e0 单位桶分发）；上游=FUN_6f477a50 唯一 caller（能力/目标执行站=E-0210 域——世界侧归 consumers_for 表）；产品=注册面接线+fire 核同构通路锚",
            evidence: "E-0263 §2/§5/§7（订阅类 UnitInRange vtable 0x6f974014）；E-0211 增补P M②",
        },
        ConsumerEntry {
            name: "TriggerRegisterPlayerStateEvent",
            status: ConsumerStatus::Closed,
            chain: "全环（E-0263 §2/§7 体级）：stat 写差报→IntegerListener 工厂薄包装 FUN_6f24bde0（通知键=0 与 notify 门 [evt+8]==0 对合✓）→notify FUN_6f25f0b0（玩家槽对有效性门+六键比较 FUN_6f1e0540 vs limit）→[this+0x34]=0x8020b 写+CScriptEvent{0x8020b}→FUN_6f25ef50 派发→trigger；**固定键 0x8020b 候选**（EVENT_PLAYER_STATE_LIMIT(11) 语料✓——本仓 event_key 键算术模型未同步=未决登记归 E-0211/E-0253 归属窗）；产品=注册面接线+fire 核同构通路锚",
            evidence: "E-0263 §2/§5/§6/§7（PlayerState 类 vtable 0x6f973f70）；E-0211 增补P M②",
        },
        ConsumerEntry {
            name: "TriggerRegisterPlayerEvent",
            status: ConsumerStatus::Closed,
            chain: "键=0x80200+枚举（值域门勘正候选 {0xb..0x11}∪{0x105..0x10c}——E-0263 §5 体级直读/E-0253 同值✓；本仓 EventDomain 未同步=未决登记）；带类共用订阅（vtable 0x6f973e34 slot3=FUN_6f25ef50 本体——PlayerEvent 键 0x8020b..0x80211 非带键跳过 unit 臂直落尾段派发✓）+47 键 owner 玩家桶 wrapper 带（E-0263 §5 asm 钉）；胜负/离场上游站锚在档（FUN_6f24bee0 槽状态写站/FUN_6f2831b0 族会话域）——产品=注册面接线+fire 核同构通路锚（会话结算面归 consumers_for 域）",
            evidence: "E-0263 §2/§5/§6/§7；E-0211 增补P M②",
        },
        ConsumerEntry {
            name: "TriggerRegisterPlayerUnitEvent",
            status: ConsumerStatus::Closed,
            chain: "键=0x80200+枚举（值域门勘正候选 {0x12..0x33}∪{0x10d..0x118}——FUN_6f25ef50 带键门 0x33 互证/E-0263 §5；本仓 EventDomain 未同步=未决登记）；分发宿主=**owner 玩家对象桶**（E-0263 §5 asm 钉勘正 E-0247「全域带」读法：FUN_6f65e170→FUN_6f668890 返回值直入 ECX→FUN_6f242e80 键专用 wrapper）；死亡面（0x80214）=emit_unit_death 可执行通路（e2e 钉值——三键序首键）；攻击（0x80212+0x8023e 双线 FUN_6f65dbb0）/订单（0x80226+0x8024b/0x80228+0x8024d 双线）上游站锚在档=线A/E-0210 域",
            evidence: "E-0263 §1/§2/§5/§6（带类 vtable+分发宿主 asm 钉）；E-0247 发射链",
        },
        ConsumerEntry {
            name: "TriggerRegisterPlayerAllianceChange",
            status: ConsumerStatus::Closed,
            chain: "固定键 0x8020c（本刀 event_key 同步；注册核 FUN_6f25c2d0=player 槽对+FUN_6f25c6f0(this,alliancetype,5→0x80106,limit=0.0f)+trigger 挂 0x8020c——E-0263 §7 体级）；写侧交叉证实全环（SetPlayerAlliance 置位/清位支 FUN_6f209b80/226de0：1<<(type&0x1f) 掩码→态代理〔玩家域+id*0x10+0x38〕FUN_6f039860/039900 整数 stat 写对→差报→CAllianceEventReg notify FUN_6f25e560→CEvent{0x8020c}→trigger）；产品=注册面接线（E-0245 联盟域位掩码）+差报面=E-0248 写侧链同体",
            evidence: "E-0263 §4/§6/§7（联盟写侧交叉证实）；E-0245 四族容器域；E-0248",
        },
        // ── Pending（7 行：近闭空洞/域在档消费语义未取——零点火面） ──
        ConsumerEntry {
            name: "TriggerRegisterTimerExpireEvent",
            status: ConsumerStatus::Pending,
            chain: "对象参数族（timer 到期挂接）；订阅体源侧未逐——族1 walker 定谳仅证 TimerEvent 键 0x80204 双通道，本族激发路未证（E-0263 §6 保持）",
            evidence: "E-0211 增补P M②（订阅体族 FUN_6f25cXX 未逐体）；增补Q；E-0263 §6",
        },
        ConsumerEntry {
            name: "TriggerRegisterDialogEvent",
            status: ConsumerStatus::Pending,
            chain: "源=对话框 UI 交互（E-0089 对话框域在档——确认弹窗族）；事件发射体未取（E-0263 §6 保持）",
            evidence: "E-0089/E-0121；E-0211 增补P M②（源侧未开）；E-0263 §6",
        },
        ConsumerEntry {
            name: "TriggerRegisterDialogButtonEvent",
            status: ConsumerStatus::Pending,
            chain: "源=对话框按钮点击（同上 UI 域）；发射体未取（E-0263 §6 保持）",
            evidence: "E-0089；E-0211 增补P M②（源侧未开）；E-0263 §6",
        },
        ConsumerEntry {
            name: "TriggerRegisterGameEvent",
            status: ConsumerStatus::Pending,
            chain: "键=0x80200+枚举（域 {0..=0xa,0x100..=0x104}）；已证发射站两处=FUN_6f266ae0〔发 0x80300=+0x100，世界启动尾段 game+0x3e8 清零伴发〕+FUN_6f266b00→FUN_6f266e10(0x80303,0)〔Save 臂〕——发射→订阅触发器派发的消费链未建模（E-0263 §6 保持）",
            evidence: "E-0231 事实A 尾四体/ae 定谳 4/刀10；E-0211 增补P M②；E-0263 §6",
        },
        ConsumerEntry {
            name: "TriggerRegisterPlayerChatEvent",
            status: ConsumerStatus::Pending,
            chain: "**近闭（E-0263 §6）**：类实名 CPlayerChatEvent 直读（@0x6f973f38）+vtable 0x6f973ec0 全表+slot3=FUN_6f25edc0 双臂（0x80210=EVENT_PLAYER_CHAT(16) 聊天匹配臂——串读+Ordinal_501/579+匹配体 FUN_6f25d160/FUN_6f050cb0 按 [this+0x4c] 臂选；0x80260 臂=FUN_6f248020 单例门→FUN_6f25ef50 转发）；**唯一空洞=命中派发体 FUN_6f2526c0 未逐**（E-0263 未决②）——零点火面",
            evidence: "E-0263 §2/§6（CPlayerChatEvent 全表直读）；E-0210 事实②；E-0211 增补P M②",
        },
        ConsumerEntry {
            name: "TriggerRegisterEnterRegion",
            status: ConsumerStatus::Closed,
            chain: "全环（E-0267 收口）：上游=跨格检测站 FUN_6f11c150（格坐标变更驱动→八层记录栈→新旧格条目〔对象域双代标去重+三旗门〕→enter 道 tag 0x63702665）→白名单转发 FUN_6f03a3b0（4CC 15 tag）→region 槽6 路由 FUN_6f042c20→派发 FUN_6f0425e0（provider 链门+source+静态单例 0x6fb597f0）→region 树槽5 桶走查→router FUN_6f25f2d0→FUN_6f259f90 pending→drain FUN_6f259b80（CScriptEvent{0x80205}）→trigger；产品面=`world_runtime::region_detect`（检测链）+`tick_exec::emit_region_event`（region 绑定门 [reg+0x34]+filter 门 [reg+0x38]→分发站→动作环，journal 逐边，e2e 钉值）；量化体/空间注册侧未档=格坐标与 ProximityMap 条目显式输入",
            evidence: "E-0267 §2/§3/§4/§5/§6；E-0263 §3/§5/§8（下游沿用）；E-0211 增补P M②",
        },
        ConsumerEntry {
            name: "TriggerRegisterLeaveRegion",
            status: ConsumerStatus::Closed,
            chain: "全环（E-0267 收口，同 EnterRegion 链）：检测站 leave 道 tag 0x6370266c→路由→派发 FUN_6f042630（静态单例 0x6fb59808）→region 树→drain FUN_6f259b80（CScriptEvent{键=0x80206-(flag!=0)}=leave→0x80206）→trigger；产品面=同 enter（`emit_region_event` 单键版+绑定/filter 门）；Exit 动态 ctor FUN_6f042310 在档",
            evidence: "E-0267 §3/§4/§6；E-0263 §3/§8；E-0211 增补P M②",
        },
        // ── Unsupported（3 行：源=无证据域红线不实现） ──────────────
        ConsumerEntry {
            name: "TriggerRegisterUnitStateEvent",
            status: ConsumerStatus::Unsupported,
            chain: "源=单位状态变更（单位域零证据——E-0263 §6 未涉保持）",
            evidence: "E-0231 未决①；world_events GAME_TICK 表；E-0263 §6",
        },
        ConsumerEntry {
            name: "TriggerRegisterTrackableHitEvent",
            status: ConsumerStatus::Unsupported,
            chain: "源=世界交互（trackable 域零证据——E-0263 §6 未涉保持）",
            evidence: "E-0231 未决①；AGENTS 红线（无证据不实现）；E-0263 §6",
        },
        ConsumerEntry {
            name: "TriggerRegisterTrackableTrackEvent",
            status: ConsumerStatus::Unsupported,
            chain: "源=世界交互（trackable 域零证据——E-0263 §6 未涉保持）",
            evidence: "E-0231 未决①；AGENTS 红线（无证据不实现）；E-0263 §6",
        },
    ]
}
