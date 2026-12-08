//! 三事件下游消费者——E-0231 事实G（取证班 2026-11-14 l-u）登记面的可执行
//! 消费模型（写码刀6，纯消费零新取证）。
//!
//! 事实G 定谳的三条下游链（全 .text 三键立即数扫描闭合——消费面仅此一组
//! handler，无第二注册）：
//!
//! - **注册/注销站 `FUN_6f3551a0`**（asm 定谳）：ECX!=0 注册支=三连通道注册
//!   体 `FUN_6f30ed20`（E-0229 事实M 同原语）——{0x6f34d430↔0x40090092}、
//!   {0x6f34d440↔0x40090093}、{0x6f34d3d0↔0x40090094}；ECX==0 注销支=
//!   `FUN_6f30f9a0`×3。callers={会话生命周期 FUN_6f1c1f20、终止提交
//!   FUN_6f1c2a10、暂停/ESC 恢复 UI 站 FUN_6f284b10/6f284c60}。
//! - **GameTick handler `FUN_6f34d430`**（未定义区 9B 桩：`ADD ECX,0x14; CALL
//!   0x6f02efc0; MOV EAX,1; RET`）→ `FUN_6f02efc0`＝**宿主B 常规档步进**
//!   （TIMER-EV2 ①：门 `[族+0x38]==0`→edx=[族+0x40]=堆0 指针、ecx=&dt 入口
//!   透传→微壳 FUN_6f0325c0→步进体 FUN_6f036e70；RNG 0x6fbc5fb0 三件套）。
//!   **族对业务语义已由 TIMER-EV2 ②③定谳**（收割体/通知体/周期重臂/重基体
//!   ——见 [`TimerDomain`]）。四步 walker 形 FUN_6f0325c0/600/5e0/620 →
//!   步进体 FUN_6f036e70/6f036fb0/6f036f10/6f037050 同形。
//! - **IdleTick handler `FUN_6f34d440`**：CGameUI getter（FUN_6f34f3a0）门 →
//!   `FUN_6f361830`=`CGameUI+0x238 += 载荷`（闲置秒累加器）→
//!   `FUN_6f175cf0()==1` → `FUN_6f175d00()`（二跳体未开=沿留 4）。
//! - **AsyncIdle handler `FUN_6f34d3d0`**：CGameUI 门 → `FUN_6f3617d0`=
//!   `CGameUI+0x23c += 载荷` + `+0x384 += 载荷` + **>3.0 →
//!   `FUN_6f36ffb0([game+0x28] word)`+清零**（3 秒周期闲置回调）→
//!   `[CGameUI+0x258]==0` → `FUN_6f02eef0`＝**宿主A 分层档步进**（TIMER-EV2
//!   ①：门 `[族+0x3c]==0`、t=*入口 ecx、`comiss t,[0x6fbb82d4]` 门→while 循环
//!   （edx=[族+0x44] 分层堆、ecx=&0x6fbb82d4 常量 dt、FUN_6f0325c0、RNG 两件
//!   套、`FUN_6f0528b0(t−dt)` ja 回环）——旧读「定时器到期批处理」精化；
//!   `[0x6fbb82d4]`＝BSS 常量 dt（零 .text disp32 写站＝运行期值源沿留）。
//!
//! 消费闭合态（E-0231 三态表更新建议执行，登记单一源=[`crate::world_events`]）：
//! idle-observers **Closed**（累加算术+阈值/门求值）；GameTick 下游**收窄
//! Pending**（链全通至四步，族对业务=新子系统面）；命令缓冲信用 **Closed**
//! （事实H：信用=泵消费字节数，写入站 `FUN_6f310c80 [slot×0x304+0x284]`，
//! 供给三路——本仓供给侧=`crate::netcmd::CommandRecordChain`）。
//!
//! 边界（勿越）：引擎侧门读数（CGameUI 在场/0x258 位/管理器 +0x38/+0x3c 位/
//! [game+0x28] word）一律经 [`crate::tick_runtime::WorldTickHost`] 显式供给，
//! 本模块不冒充宿主读数；未开体（二跳/族对/批内遍历）只记调用形状不实现。
//!
//! **战斗意图域（P2 战斗基础刀面 2026-11-16）**：模块尾「战斗意图域」节——
//! `BattleTickDomain` 挂 [`TickConsumers`]（第四下游模型）：模型层战斗状态机
//! （`entity_store` 战斗子层）的 GameTick 驱动面（意图 FIFO×逐子步应用×
//! Pending 事件产出；**非世界模拟本体复刻**——combat-damage Unsupported
//! 登记不变）。

use crate::world_runtime::motion_values::WALKER_TOL_BITS;
use crate::world_runtime::softfloat::{soft_add, soft_f32_to_i32, soft_fmod, soft_sub};
use crate::worldclock;

/// `CAgentTimerExtended` 分层钟链态（E-0231 增补（TIMER-EV2）④⑥；产品承载
/// ＝堆节点随行＋读面镜像，引擎侧在 Extended 对象旗面 word[+0x14]/[+0x16]
/// ——`CTimerWar3+0x38` 即 Extended word[+0x14] 对齐＝TIMER-ELAPSED-EV R144
/// 沿留「word[+0x38]≠0 位级」消费。单源定义在本模块＝`#[path]` 双编译域
/// 可见面；`timer_unit` 装填与 slot4/slot6 分层公式反向引用）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimerTierChain {
    /// word[+0x14] 层数基＝trunc(timeout)/120（idiv，word 16 位截断——emu
    /// E2b：timeout=250→2；周期实 fire 重装源 `word[+0x16]←word[+0x14]`）。
    pub base_014: u16,
    /// word[+0x16] 剩余层数（slot3 fire 体 `add word[+0x16],si`（si=0xffff）
    /// 逐层递减；==0 触发延展；slot6 读形主臂门）。
    pub remaining_016: u16,
    /// `[Extended+0x18]` 档余量＝soft_fmod(timeout,120.0)（fmod 核 12ulp 域
    /// ——emu E2b ≈9.99999；延展重插量＝FUN_6f043260 第3参）。
    pub mod_018: f32,
    /// 旗 bit4（0x10）分层臂使能面：true=档位节点（逐层翻转，slot3 早退无
    /// 分发）；false=延展后实 fire 节点（bit4 已清——0x6f043c20 分发面）。
    pub armed_bit4: bool,
}

/// 三事件 handler 链锚（Game.dll 1.27，sha256 e04d1716…）。
#[allow(dead_code)] // 锚表=文档面
pub mod va {
    /// 注册/注销站 `FUN_6f3551a0`（asm 定谳；三键 handler 唯一注册面）。
    pub const FN_HANDLER_STATION: u32 = 0x6f3551a0;
    /// 通道注册体 `FUN_6f30ed20`（E-0229 事实M 同原语；站内三连调）。
    pub const FN_CHANNEL_REGISTER: u32 = 0x6f30ed20;
    /// 通道注销体 `FUN_6f30f9a0`（注销支三连调）。
    pub const FN_CHANNEL_UNREGISTER: u32 = 0x6f30f9a0;
    /// GameTick handler 桩 `FUN_6f34d430`（9B：载荷指针→FUN_6f02efc0）。
    pub const FN_HANDLER_GAME_TICK: u32 = 0x6f34d430;
    /// IdleTick handler `FUN_6f34d440`。
    pub const FN_HANDLER_IDLE: u32 = 0x6f34d440;
    /// AsyncIdle handler `FUN_6f34d3d0`。
    pub const FN_HANDLER_ASYNC_IDLE: u32 = 0x6f34d3d0;
    /// CGameUI getter 门 `FUN_6f34f3a0`（两 idle handler 头段）。
    pub const FN_CGAMEUI_GETTER: u32 = 0x6f34f3a0;
    /// CGameUI 闲置累加 `FUN_6f361830`（+0x238 += 载荷）。
    pub const FN_IDLE_ACCUM_238: u32 = 0x6f361830;
    /// CGameUI 异步闲置累加 `FUN_6f3617d0`（+0x23c/+0x384 += 载荷）。
    pub const FN_ASYNC_ACCUM_23C: u32 = 0x6f3617d0;
    /// IdleTick 二跳门 `FUN_6f175cf0`（==1 才走 `FUN_6f175d00`；两体未开）。
    pub const FN_IDLE_SECOND_HOP_GATE: u32 = 0x6f175cf0;
    /// IdleTick 二跳体 `FUN_6f175d00`。
    pub const FN_IDLE_SECOND_HOP: u32 = 0x6f175d00;
    /// 3 秒周期闲置回调 `FUN_6f36ffb0`（实参=[game+0x28] word）。
    pub const FN_THREE_SEC_IDLE_CB: u32 = 0x6f36ffb0;
    /// 定时器步进门＝**宿主B 常规档步进** `FUN_6f02efc0`（[族+0x38]==0 放行
    /// ——TIMER-EV2 ①：edx=[族+0x40]=堆0、ecx=&dt 透传微壳）。
    pub const FN_TIMER_GATE: u32 = 0x6f02efc0;
    /// **宿主A 分层档步进** `FUN_6f02eef0`（[族+0x3c]==0 放行、ecx=&常量 dt、
    /// while 回环——旧读「定时器到期批处理」精化＝TIMER-EV2 ①）。TIMER-W4
    /// F4 全形注记（TIMER-EV3 ⑦⑧）：299 分块循环（`comiss t,[0x6fbb82d4]`→
    /// 微壳 FUN_6f0325c0(ecx=[族+0x44], &dt=&0x6fbb82d4)→RNG 0x68/0x110
    /// 两件套→soft_sub 读回 t−=299→ja 回环；t≤299→尾步进(&t) 不回环——
    /// EM8 t=600 位级：微壳恰 3 调 &dt=[BSS,BSS,&t]、dt=[299.0,299.0,2.0]）；
    /// 上游双域＝GameTick 9B 桩 0x6f34d433（add ecx,0x14 透传）→宿主B＋
    /// AsyncIdle handler 0x6f34d413（CGameUI 门→FUN_6f3617d0→宿主A）＋
    /// 显式配对步进三站（FUN_6f1c1f20 0x6f1c207d/87、FUN_6f2813ce
    /// 0x6f2813f8/402、FUN_6f2c3160 0x6f2c3270/7a——`mov ecx,0x6fb593bc;
    /// call 宿主B; mov ecx,0x6fb593bc; call 宿主A` 四指令交替形＝会话/装载
    /// 边界恒 dt 双族步进）。
    pub const FN_TIMER_EXPIRY_BATCH: u32 = 0x6f02eef0;
    /// CRT thunk→`[0x6fbb8268]`=**300.0f**（`mov edx,0x12c; mov
    /// ecx,0x6fbb8268; jmp FUN_6f053b90`——TIMER-W4 F3 值源初装源＝堆 ctor
    /// FUN_6f02c790 站 0x6f02c836 `[堆+0x48]←*第1参`，EM7 位型 0x43960000）。
    pub const FN_CRT_THUNK_VALUE_SRC_300: u32 = 0x6f001bf0;
    /// CRT thunk→`[0x6fbb82d4]`=**299.0f**（`mov edx,0x12b`——TIMER-W4 F4
    /// 宿主A 分层档块 dt，EM6 位型 0x43958000；写方闭合＝BSS disp32 接触站
    /// 恰 2 全 R＋imm32 全档恰 7）。
    pub const FN_CRT_THUNK_HOST_DT_299: u32 = 0x6f001e20;
    /// 值源维护四微壳 `0x6f036da0/db0/dc0/dd0`（TIMER-W4 F3：字节同形
    /// thiscall `[容器+0x44]←第1栈参` ret 4＝[堆+0x48] 间接寻址形坐实——
    /// EV2「疑经容器指针+0x44 形」终结；引用四通道全零＋导出表排除＝静态
    /// 不可达（运行期间接面）负结论带界＝产品值源=显式输入域登记）。
    pub const FN_VALUE_SRC_MICRO_SHELLS: [u32; 4] =
        [0x6f036da0, 0x6f036db0, 0x6f036dc0, 0x6f036dd0];
    /// 钟槽旁族四连 `0x6f036de0/df0/e00/e10`（TIMER-W4 F3 同域注记：`[容器
    /// +0x40]←*第1栈参`＝钟槽指针取值形——与值源微壳分立）。
    pub const FN_CLOCK_SLOT_SIDE_FAMILY: [u32; 4] =
        [0x6f036de0, 0x6f036df0, 0x6f036e00, 0x6f036e10];
    /// 堆对象 ctor `FUN_6f02c790`（TIMER-W4 F3：vt 硬写 0x6f952360/容器 vt
    /// 0x6f952358；`[堆+0x48]←*第1参` 初装站 0x6f02c836＋`[堆+0x40]←
    /// [0x6fbb81d4]=0.0f`）。
    pub const FN_HEAP_CTOR: u32 = 0x6f02c790;
    /// 值源初装 BSS 槽 `[0x6fbb8268]`（TIMER-W4 F3：CRT 0x6f001bf0 写方
    /// ＝300.0f；FUN_6f031ce0 双站 push＝堆0/堆1 同源）。
    pub const DAT_VALUE_SRC_BSS: u32 = 0x6fbb8268;
    /// 重臂延展 eps 钳常量 `[0x6fb59394]`＝1e-4f（TIMER-EV3 ②TIMER-W3 值域
    /// 勘正钉——raw `17 b7 d1 38`；位面=[`TIMER_REARM_EPS_BITS`]）。
    pub const DAT_REARM_EPS: u32 = 0x6fb59394;
    /// 会话/装载边界恒 dt 常量 `[0x6fb593bc]`＝0.1f（TIMER-W4 F4 注记——
    /// E-0327 §① 在档；三站显式配对步进 ecx 直载）。
    pub const DAT_SESSION_EDGE_DT: u32 = 0x6fb593bc;
    /// 步进微壳 `FUN_6f0325c0`（`mov edx,ecx; mov ecx,[ebp+8]; call
    /// FUN_6f036e70; ret 4`＝(ecx=&dt, edx=堆) 透传——TIMER-EV2 ①唯一直调方）。
    pub const FN_TIMER_STEP_MICRO: u32 = 0x6f0325c0;
    /// 定时器管理器单例指针 `DAT_6fbb82bc`（xrefs 233 站）。
    pub const DAT_TIMER_MANAGER: u32 = 0x6fbb82bc;
    /// `[0x6fbb81d4]`=0.0f 恒常量（BSS 零 .text 写站；TIMER-ELAPSED-EV ③）。
    pub const DAT_FAMILY_LIST_A: u32 = 0x6fbb81d4;
    /// `[0x6fbb82d4]`＝宿主A 常量 dt 源（BSS 零 .text 写站＝运行期值源沿留
    /// ——旧读「族列表头 B」精化＝TIMER-EV2 ①）。
    pub const DAT_FAMILY_LIST_B: u32 = 0x6fbb82d4;
    /// 弹出体四变体 `FUN_6f031fc0/6f0320d0/6f0321e0/6f0322f0`（二元最小堆
    /// pop+sift-down；键=[node+4] float 平键按 [node+0x14]——事实J）。
    pub const FN_HEAP_POP: [u32; 4] = [0x6f031fc0, 0x6f0320d0, 0x6f0321e0, 0x6f0322f0];
    /// 入堆 sift-up `FUN_6f032650`（ucomiss due 平键+序号 sbb tiebreak——
    /// TIMER-EV2 ② fire 收集契约「平局=序号」）。
    pub const FN_HEAP_INSERT: u32 = 0x6f032650;
    /// 「当前到期定时器」登记值槽 `[0x6fb59828]`（slot3 fire 体 0x6f043c20
    /// 写=node+0x1c 键值；接触站恰 4 枚全 W 零 R——TIMER-EV2 ⑤负结论带界）。
    pub const DAT_EXPIRED_REG_VALUE: u32 = 0x6fb59828;
    /// 「当前到期定时器」登记宿主槽 `[0x6fb59830]`（slot3 fire 体写=Extended）。
    pub const DAT_EXPIRED_REG_HANDLE: u32 = 0x6fb59830;
    /// 事件登记数组基 `[0x6fb59820]`（imm32 站 3 枚——TIMER-EV2 ⑤）。
    pub const DAT_EVENT_REG_ARRAY: u32 = 0x6fb59820;
    /// fire 体四变体 `FUN_6f0370f0/7140/7190/71e0`（族1=槽3 分发站/族2·3=
    /// 槽18/族4=直调 6f0fa680——事实J）。
    pub const FN_FIRE: [u32; 4] = [0x6f0370f0, 0x6f037140, 0x6f037190, 0x6f0371e0];
    /// 重臂体四 `FUN_6f036450/4c0/530/5a0`（周期重排；体语义未逐=形状）。
    pub const FN_REARM: [u32; 4] = [0x6f036450, 0x6f0364c0, 0x6f036530, 0x6f0365a0];
    /// 族4 直调回调 `FUN_6f0fa680`（非 JASS 面；业务身份未开）。
    pub const FN_FAMILY4_DIRECT: u32 = 0x6f0fa680;
}

/// GameTick 下游四步（walker → 步进体；事实G 同形族）。
#[allow(dead_code)] // 锚表=文档面
pub const TIMER_FOUR_STEPS: [(u32, u32); 4] = [
    (0x6f0325c0, 0x6f036e70),
    (0x6f032600, 0x6f036fb0),
    (0x6f0325e0, 0x6f036f10),
    (0x6f032620, 0x6f037050),
];

/// 四族族对（事实G；业务语义未开=取证班新沿留 1，锚表登记不实现）。
#[allow(dead_code)] // 锚表=文档面
pub const TIMER_FAMILY_PAIRS: [(u32, u32); 4] = [
    (0x6f035100, 0x6f034f90),
    (0x6f035150, 0x6f034fd0),
    (0x6f0351a0, 0x6f035010),
    (0x6f0351f0, 0x6f035050),
];

/// 三键 handler 表（FUN_6f3551a0 注册站的三连；键单一源=worldclock::key）。
pub const THREE_KEY_HANDLERS: [(u32, u32); 3] = [
    (worldclock::key::GAME_TICK, va::FN_HANDLER_GAME_TICK),
    (worldclock::key::IDLE_TICK, va::FN_HANDLER_IDLE),
    (worldclock::key::ASYNC_IDLE_TICK, va::FN_HANDLER_ASYNC_IDLE),
];

/// 按事件键查 handler VA（未注册/未知键=None）。
pub fn handler_for(handlers_registered: bool, key: u32) -> Option<u32> {
    if !handlers_registered {
        return None;
    }
    THREE_KEY_HANDLERS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, va)| *va)
}

/// CGameUI 闲置累加器域（事实G idle-observers——Closed）。
///
/// 字段=引擎偏移注记；载荷单位=秒（时钟泵 Idle/AsyncIdle 事件载荷
/// `|ms|×0.001f`，worldclock::PAYLOAD_SCALE 单一源）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct IdleUi {
    /// `[CGameUI+0x238]` 闲置秒累加器（FUN_6f361830）。**帧宿主消费已接线**
    /// （E-0313 EV2 B 节＝`FUN_6f368480` 中段读→池₁ TextTag→环境总推进→帧尾
    /// 清零 `mov [esi+0x238],0` @0x6f368a51 字节钉；2026-12-07 FXHOST-W 接线
    /// ＝`world_entry::frame` 帧宿主步，门=cgameui_present）：每次 `frame`
    /// 成功后本字段归零＝消费面「读→推进→清零」三步。
    pub idle_secs_238: f32,
    /// `[CGameUI+0x23c]` 异步闲置秒累加器（FUN_6f3617d0）。
    pub async_secs_23c: f32,
    /// `[CGameUI+0x384]` 3 秒周期累加器（>3.0 → 回调+清零）。
    pub period_accum_384: f32,
    /// `FUN_6f36ffb0` 3 秒周期回调触发计数。
    pub three_sec_callbacks: u32,
}

/// IdleTick 消费报告（FUN_6f34d440 链可观察面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IdleTickDownstream {
    /// 累加后的 [CGameUI+0x238]。
    pub idle_secs_238: f32,
    /// 二跳调用形状（FUN_6f175cf0()==1 → FUN_6f175d00()；读数显式供给）。
    pub second_hop: bool,
}

/// AsyncIdleTick 消费报告（FUN_6f34d3d0 链可观察面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AsyncIdleDownstream {
    pub async_secs_23c: f32,
    pub period_accum_384: f32,
    /// 本次是否触发 3 秒周期回调（FUN_6f36ffb0([game+0x28] word)+清零）。
    pub three_sec_callback: bool,
    /// 本次回调实参（[game+0x28] word 读数；未触发=无意义零值）。
    pub three_sec_arg_028: u16,
    /// 定时器到期批处理调用形状（[CGameUI+0x258]==0 ∧ [管理器+0x3c]==0 →
    /// FUN_6f02eef0；批内族遍历=定时器管理器域本体 Pending，不实现）。
    pub timer_expiry_batch: bool,
}

/// 3 秒周期阈值（事实G：>3.0）。
pub const THREE_SEC_THRESHOLD: f32 = 3.0;

impl IdleUi {
    /// IdleTick 消费（FUN_6f34d440 → FUN_6f361830 → 二跳门）。
    ///
    /// `second_hop_armed`＝FUN_6f175cf0() 读数==1（体未开=沿留 4——读数显式
    /// 供给，本模型不判）。二跳体 FUN_6f175d00 语义未开——只记调用形状。
    pub fn on_idle_tick(&mut self, seconds: f32, second_hop_armed: bool) -> IdleTickDownstream {
        self.idle_secs_238 += seconds;
        IdleTickDownstream {
            idle_secs_238: self.idle_secs_238,
            second_hop: second_hop_armed,
        }
    }

    /// AsyncIdleTick 消费（FUN_6f34d3d0 → FUN_6f3617d0 → 3s 周期 → 批处理门）。
    ///
    /// `batch_gate_open`＝`[CGameUI+0x258]==0 ∧ [DAT_6fbb82bc+0x3c]==0` 两读数
    /// 的合取（调用方合成——两门读数同源供给）；`game_word_028`＝回调实参读数。
    pub fn on_async_idle(
        &mut self,
        seconds: f32,
        batch_gate_open: bool,
        game_word_028: u16,
    ) -> AsyncIdleDownstream {
        self.async_secs_23c += seconds;
        self.period_accum_384 += seconds;
        let mut cb = false;
        if self.period_accum_384 > THREE_SEC_THRESHOLD {
            self.period_accum_384 = 0.0;
            self.three_sec_callbacks += 1;
            cb = true;
        }
        AsyncIdleDownstream {
            async_secs_23c: self.async_secs_23c,
            period_accum_384: self.period_accum_384,
            three_sec_callback: cb,
            three_sec_arg_028: if cb { game_word_028 } else { 0 },
            timer_expiry_batch: batch_gate_open,
        }
    }
}

// ===== 定时器管理器域形状模型（事实J——四族结构下钻第一批；形状级零业务） =====

/// EvtSched 族基址布局（E-0231 z 轮零桥 asm 解码 6f02efc0）：族 2-4=内嵌
/// 数组 `[0x6fbc5fb0 槽值]+{0x14,0xBC,0x164}`，**步长恒 0xA8**；族 1=
/// `[mgr+0x40]` **指针间接**（与内嵌数组分立）。
pub const TIMER_FAMILY_STRIDE_E0231: u32 = 0xA8;
/// 族 2/3/4 相对基址（族 1=指针字段无相对基）。
pub const TIMER_FAMILY_OFFSETS_E0231: [u32; 3] = [0x14, 0xBC, 0x164];
/// 族 1 指针槽（静态管理器 0x6fbb82bc 对象的 +0x40 字段=0x6fbb82fc）。
pub const TIMER_FAMILY1_PTR_SLOT_E0231: u32 = 0x6fbb_82fc;
/// 四族数组基槽（`MOV ESI,[0x6fbc5fb0]`）。
pub const TIMER_FAMILY_ARRAY_SLOT_E0231: u32 = 0x6fbc_5fb0;

/// 回调形状（fire 体四变体的分派目标）。**模板格架终稿（E-0231 ad2 轮）**：
/// 队列=`NIpse::CSiDispatch<T,long>` 三实例——T=**CPrRelation/CPrBehavior/
/// CProximityMap**（PrMaps=ProximityMap 谜底）；族最小堆=`NTempest::
/// CPriorityQ<CSiRequest<T>*>`；**三层命名=Si 调度层×Pr 记录层×Tempest
/// 容器层**，族节点类=CSiRequest<T>。四族=Relation Dispatch、Relation (l)、
/// Behavior Dispatch、Behavior (l)（ac 轮调试名；族1=Relation〔JASS
/// trigger 对合〕/族4=Behavior (l)〔24 位句柄实体通知对合〕）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilyCallback {
    /// 族1（Relation Dispatch）：`[node+0x18]` vt+0xc（槽3）虚调=
    /// CTriggerWar3 分发站调用形状（FUN_6f27b0b0 同槽——**trigger 评估/
    /// 动作环不实现**，E-0211 P②/P③ 未闭）。
    DispatchStation,
    /// 族2（Relation Dispatch (l)）/族3（Behavior Dispatch）：vt+0x48
    /// （槽18）虚调（宿主类=NIpse::CRlAgent 域候选——节点类定名归后续）。
    VtSlot18,
    /// 族4（Behavior Dispatch (l)）：直调 `FUN_6f0fa680`——平铺 id 位集
    /// 分发器+`FUN_6f0fa7b0`=24 位句柄链实体通知域（E-0231 x..z 全解）。
    /// 非 JASS 面。
    Direct,
}

/// 定时器节点（事实J 节点布局——字段=引擎偏移注记）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimerNode {
    /// `[node+4]` 到期时刻（float，比较键）。
    pub due_04: f32,
    /// `[node+0x10]` 旗标：bit0=周期、bit16(0x20000)=在队。
    pub flags_010: u32,
    /// `[node+0x12]` 使能位（fire 门 bit0）。
    pub enabled_012: u16,
    /// `[node+0x14]` 序号（堆平键 tiebreak）。
    pub seq_014: u32,
    /// 族身份（模型输入：引擎侧由注册面派生——注册面未开=沿留）。
    pub callback: FamilyCallback,
    /// 周期（重臂用；**引擎 period 存储位未证**=模型输入注记）。
    pub period: f32,
    /// 分层钟链态（TimerStart 通道分层臂——TIMER-EV2 ④⑥；引擎链态在
    /// Extended 对象旗面＝产品节点随行等位；None=非分层）。
    pub tier: Option<TimerTierChain>,
}

/// 节点作废位（`[node+0x10] |= 0x10000`——`CAiThread::ScheduleTimer@0x6f892360`
/// 重排时对旧节点的作废标记；E-0330 增补二 T04 真字节）。作废节点仍会被堆
/// 弹出，但使能门不过＝**零 fire、零重臂**（与「单发入自由链」分边）。
pub const NODE_CANCELLED_FLAG_010: u32 = 0x0001_0000;

/// 重臂延展 eps 钳值 `[0x6fb59394]` raw `17 b7 d1 38`＝**1e-4f**（LE
/// 0x38D1B717；TIMER-EV3 ②TIMER-W3 值域勘正钉——E-0310 §⑤/E-0309 增补五
/// 查库三档命中＋本窗位级对合；接触站族=10 站全 R／4 函数）。末层延展量=
/// `amount=max(mod, 本值)`（FUN_6f043260 cmova 钳形；EM5 位级）。
pub const TIMER_REARM_EPS_BITS: u32 = 0x38D1_B717;

/// [`TIMER_REARM_EPS_BITS`] 的 f32 面位型对合常量（const 求值位型==位钉，
/// 测试机械锁）。
pub const TIMER_REARM_EPS: f32 = 1e-4;

/// 值源初装位型＝**300.0f**（0x43960000；TIMER-W4 F3——`[0x6fbb8268]`←CRT
/// 0x6f001bf0 edx=0x12c，EM7 位级；堆 ctor 经 FUN_6f031ce0 双站初装堆0/堆1）。
pub const VALUE_SOURCE_INIT_BITS: u32 = 0x4396_0000;

/// 宿主A 分层档块 dt 位型＝**299.0f**（0x43958000；TIMER-W4 F4——
/// `[0x6fbb82d4]`←CRT 0x6f001e20 edx=0x12b，EM6 位级；EM8 t=600→块序
/// [299.0,299.0,2.0]）。
pub const HOST_A_BLOCK_DT_BITS: u32 = 0x4395_8000;

/// 会话/装载边界恒 dt 位型＝**0.1f**（0x3DCCCCCD；TIMER-W4 F4——
/// `[0x6fb593bc]`，E-0327 §①；宿主A/B 三站显式配对步进 ecx 直载）。
pub const SESSION_EDGE_DT_BITS: u32 = 0x3DCC_CCCD;

/// 节点是否周期（bit0 ∧ ~bit16=0x20000——fire 体周期位判定）。
pub fn node_is_periodic(n: &TimerNode) -> bool {
    n.flags_010 & 0x1 != 0 && n.flags_010 & 0x2_0000 == 0
}

/// 节点使能门（`[+0x12]` bit0 ∧ 未作废）。
pub fn node_enabled(n: &TimerNode) -> bool {
    n.enabled_012 & 0x1 != 0 && n.flags_010 & NODE_CANCELLED_FLAG_010 == 0
}

/// 堆序比较（键=due_04 float；平键按 seq_014）。
fn heap_less(a: &TimerNode, b: &TimerNode) -> bool {
    if a.due_04 != b.due_04 {
        a.due_04 < b.due_04
    } else {
        a.seq_014 < b.seq_014
    }
}

/// 族对象状态（事实J 族对象布局的可执行子集）。
///
/// 族管理器单例 `[0x6fbb82bc]` 布局（E-0231 增补（TIMER-ELAPSED-EV）②定谳＋
/// TIMER-EV2 ①堆对象精化）：`[族+0x40]`/`[族+0x44]`＝**堆对象指针**（0x54
/// 字节堆0/堆1——FUN_6f031ce0 装载；堆布局 +0x10=data/+0x20=计数/+0x40=时刻/
/// +0x48=值源/+0x4c=暂停/+0x50=序号），即本结构字段的引擎侧承载在堆对象上
/// ＝「常规/分层档当前时刻、每步刷新值源、暂停位、序号计数器」读法精化
/// （TIMER-ELAPSED-EV ②宿主语义落堆对象，非推翻）——产品模型保持平铺承载。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimerFamilyState {
    /// `[+0xc]` 最小堆数组（弹出体四变体同形：二元堆 pop+sift-down）。
    pub heap: Vec<TimerNode>,
    /// `[+0x40]` 族当前时刻（步进全形推进见
    /// [`TimerDomain::step_family_with_dt`]——推进支尾写余差、空转支写 cand、
    /// 暂停帧不写；非旧读法「`[0x40]=[0x48]` 直拷」）。
    pub now_040: f32,
    /// 重基 tick 计数（TIMER-W4 F1 翻面——TIMER-EV3 ③ EM2 位级：重基体
    /// FUN_6f034f90 内 `[堆+0x44]++`＝预置 100→101；T6 pair2 钉＝重基体
    /// 调用推进支恰 1／空转 0／暂停 0 ⇒ 引擎 `+0x44`++ 发生窗=推进支）。
    /// 旧读「每 step_family 调用 +1（含暂停帧）／引擎步进体无此累加」勘误
    /// 退役（EM2 直接证伪后半句）。产品承载=推进支收割后 +1（=
    /// [`TimerDomain::step_family_with_dt`] 推进支；显式面
    /// [`TimerDomain::rebase_family`] 伴生 +1 同形）。
    ///
    /// 历史（TIMER-ELAPSED-EV ②）注记保留：注册体 `0x6f0430d0` 档位读
    /// `[esi+0x44]` 作 due 基准——两读法并存（重基 tick 与档位基准同址，
    /// 域级语义未闭＝沿留）。
    pub tick_count_044: u32,
}

/// 一次 fire 的可观察报告。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FireReport {
    /// 回调形状（使能门已过才有值）。
    pub callback: Option<FamilyCallback>,
    /// 周期重臂（重臂体形状——新 due=旧 due+period 软加，emu E6）。
    pub rearmed: bool,
    /// 单发入自由链（[+0x38] 头插+[+0x3c]++ 计数形状）。
    pub freed_to_freelist: bool,
    /// 到期节点序号（[node+0x14]——族1 fire→订阅目标解析键；刀2 接线面）。
    pub seq: u32,
    /// 到期时刻（[node+4] 弹出值）。
    pub due: f32,
    /// 档位翻转面（TIMER-EV2 ⑥ slot3 `0x6f043b70` 分层臂：word[+0x16]
    /// add si 递减路径）＝true 时无分发、无 [0x6fb59828/30] 登记写、无
    /// handler 通知（执行域抑制）。
    pub tier_flip: bool,
    /// 延展子节点映射传递面（TIMER-EV2 ⑥末层：FUN_6f043260 重插同 seq 沿承
    /// ——true 时单发回收后目标映射由子节点接续，执行域不摘 targets）。
    pub tier_extend_child: bool,
    /// fire 后该链 word[+0x16] 相位（TIMER-EV2 ⑥；None=非分层节点——执行域
    /// 据此同步 `TimerExtRecord.tier_remaining_016` 读面镜像）。
    pub tier_remaining_016: Option<u16>,
}

/// 定时器管理器域（四族；GameTick→FUN_6f02efc0 门→四步驱动——形状级）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimerDomain {
    /// 四族状态（族列表头 A/B 门=批处理体读数，此处按族全量持有）。
    pub families: [TimerFamilyState; 4],
    /// 自由链计数 `[+0x3c]`（单发回收++）。
    pub free_list_count: u32,
    /// fire 总数（观测面）。
    pub fires: u32,
    /// 族级值源刷新跟踪（`[族+0x48]` 上次读数；步进差分=dt 供给规则，
    /// 见 [`TimerDomain::step_family`]——产品供给面承载，非引擎字段；恢复侧
    /// =None，下次步进按对齐步）。
    pub last_refresh_048: [Option<f32>; 4],
}

/// 一次族步进的报告。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FamilyStepReport {
    /// fire 序列（到期序）。
    pub fired: Vec<FireReport>,
    /// 族对第一成员 `FUN_6f035100` 调用次数（emu T6 钉：推进支=2——
    /// `0x6f036eea` 值源推进后＋`0x6f036efe` 尾公共段；空转支=1——尾公共段；
    /// 暂停=0）。
    pub pair_6f035100_calls: u32,
    /// 族对第二成员 `FUN_6f034f90` 调用次数（emu T6 钉：推进支=1——
    /// `0x6f036ef1`；空转支=0；暂停=0）。
    pub pair_6f034f90_calls: u32,
}

impl TimerDomain {
    /// 插入面（注册面未开=模型/宿主显式输入；二元堆 sift-up 保持堆序——
    /// `FUN_6f032650` 同形：ucomiss due 平键＋序号 sbb tiebreak＝TIMER-EV2 ②
    /// fire 收集契约「平局=序号」）。
    pub fn insert(&mut self, family: usize, node: TimerNode) {
        let heap = &mut self.families[family].heap;
        heap.push(node);
        let mut i = heap.len() - 1;
        while i > 0 {
            let parent = (i - 1) / 2;
            if heap_less(&heap[i], &heap[parent]) {
                heap.swap(i, parent);
                i = parent;
            } else {
                break;
            }
        }
    }

    /// 弹出体（FUN_6f031fc0 族四变体同形）：pop+sift-down。
    fn heap_pop(heap: &mut Vec<TimerNode>) -> Option<TimerNode> {
        if heap.is_empty() {
            return None;
        }
        let top = heap[0];
        let last = heap.pop().expect("非空");
        if !heap.is_empty() {
            heap[0] = last;
            let mut i = 0;
            loop {
                let l = 2 * i + 1;
                let r = l + 1;
                let mut m = i;
                if l < heap.len() && heap_less(&heap[l], &heap[m]) {
                    m = l;
                }
                if r < heap.len() && heap_less(&heap[r], &heap[m]) {
                    m = r;
                }
                if m == i {
                    break;
                }
                heap.swap(i, m);
                i = m;
            }
        }
        Some(top)
    }

    /// fire 体四变体（FUN_6f0370f0 族）：使能门→回调形状→周期位（重臂返）
    /// →否则单发入自由链。返回值第二元＝重臂/延展节点（收割体在 fire 体回调
    /// 内即时重装填——TIMER-EV2 ② 同收割可重弹）。
    ///
    /// 分层链态机（TIMER-EV2 ⑥ slot3 `0x6f043b70`；T3-3c）：
    /// - armed 档位节点：`add word[+0x16],si`（si=0xffff）递减；≠0＝层间翻转
    ///   （早退面——无分发无登记写；旧节点经 FUN_6f0370f0 后检 bit0=1/bit16=
    ///   0→FUN_6f036450 泛形重臂 due=堆钟+node+8=120）；==0＝末层→mod>0 延展
    ///   子节点（FUN_6f043260 重插 due=堆钟+mod，amount=**max(mod,eps)**）＋
    ///   撤旧（`or 0x10000`→free）；mod==0→同延展面 eps 钳（[0x6fb59394]=
    ///   **1e-4f**——TIMER-EV3 ②TIMER-W3 值域勘正翻面，旧「产品承载 0.0」
    ///   退役）；mod<0→**jb 直发＋清零 one-shot（FUN_6f0434f0）＋free**
    ///   （臂D——TIMER-EV3 ⑥ EM4d 位级，产品 2026-12-08 TIMER-W4 新落）。
    /// - 非 armed（延展后实 fire）：`0x6f043c20` 分发面；bit1（Extended 周期
    ///   位）→word14≠0 时 word[+0x16]←word[+0x14] 重装＋bit4＋重插 due=堆钟
    ///   +120（eps 门 cmova 恒不取）＋撤旧→free；bit1==0→FUN_6f0434f0 撤布防
    ///   ＋free。
    /// - 泛形（非分层）：周期位→FUN_6f036450 重臂 due=soft_add(旧 due,
    ///   node+8)（emu E6＝19.5=9.5+10.0 位级——周期 due 链精确累加）；否则
    ///   单发入自由链。
    fn fire_one(&mut self, node: TimerNode) -> (FireReport, Option<TimerNode>) {
        let seq = node.seq_014;
        let due = node.due_04;
        if !node_enabled(&node) {
            // 使能门不过：不 fire。回收位形未证=不猜（既不重臂也不入链）。
            return (
                FireReport {
                    callback: None,
                    rearmed: false,
                    freed_to_freelist: false,
                    seq,
                    due,
                    tier_flip: false,
                    tier_extend_child: false,
                    tier_remaining_016: None,
                },
                None,
            );
        }
        self.fires += 1;
        if let Some(chain) = node.tier {
            if chain.armed_bit4 {
                let remaining = chain.remaining_016.wrapping_sub(1);
                if remaining != 0 {
                    // 层间翻转：泛形重臂（due=堆钟+120）＋相位同步。
                    let mut n = node;
                    n.tier = Some(TimerTierChain {
                        remaining_016: remaining,
                        ..chain
                    });
                    n.due_04 = soft_add(due, n.period);
                    return (
                        FireReport {
                            callback: Some(node.callback),
                            rearmed: true,
                            freed_to_freelist: false,
                            seq,
                            due,
                            tier_flip: true,
                            tier_extend_child: false,
                            tier_remaining_016: Some(remaining),
                        },
                        Some(n),
                    );
                }
                // 臂D（TIMER-EV3 ⑥ emu EM4d 位级）：末层 mod<0＝comiss jb→
                // **直发**（无延展：0x6f043670 零调用）＋清零 one-shot
                // FUN_6f0434f0(ecx=Extended)＝撤布防→free（与非周期臂同回收
                // 形）＋9828=键写站（分发面执行＝execute 层 FireTarget::Timer
                // 正常臂承载）。word[+0x16] 处理 EMU4d 未报＝不猜（报告面
                // tier_remaining_016=None，读面镜像不写）。
                if chain.mod_018 < 0.0 {
                    self.free_list_count += 1;
                    return (
                        FireReport {
                            callback: Some(node.callback),
                            rearmed: false,
                            freed_to_freelist: true,
                            seq,
                            due,
                            tier_flip: false,
                            tier_extend_child: false,
                            tier_remaining_016: None,
                        },
                        None,
                    );
                }
                // 末层：延展子节点（同 seq 沿承——引擎 [族+0x50]++ 新 seq 的
                // target 映射等位注记）＋旧节点撤（0x10000）→free。延展量=
                // **amount=max(mod, eps)**（TIMER-EV3 ②TIMER-W3 值域勘正钉：
                // [0x6fb59394]=1e-4f 位型 0x38D1B717——旧「mod==0→产品承载
                // 0.0 登记面」翻面退役；EM5 三向量：0.0→1e-4f／5e-5→1e-4f
                // 向上钳／2.0→2.0 不动；EM4b 端到端 mod==0 延展 amount=eps）。
                let amount = if chain.mod_018 > TIMER_REARM_EPS {
                    chain.mod_018
                } else {
                    TIMER_REARM_EPS
                };
                let mut child = node;
                child.due_04 = soft_add(due, amount);
                child.period = chain.mod_018; // node+8=延展量（FUN_6f043670 第3参落点）
                child.tier = Some(TimerTierChain {
                    remaining_016: 0,
                    armed_bit4: false,
                    ..chain
                });
                return (
                    FireReport {
                        callback: Some(node.callback),
                        rearmed: false,
                        freed_to_freelist: true,
                        seq,
                        due,
                        tier_flip: true,
                        tier_extend_child: true,
                        tier_remaining_016: Some(0),
                    },
                    Some(child),
                );
            }
            // 延展后实 fire（bit4 已清）＝分发面。
            if node_is_periodic(&node) {
                // 周期重装：word[+0x16]←word[+0x14]＋bit4＋重插 due=堆钟+120。
                let mut n = node;
                n.due_04 = soft_add(due, 120.0);
                n.period = 120.0;
                n.tier = Some(TimerTierChain {
                    remaining_016: chain.base_014,
                    armed_bit4: true,
                    ..chain
                });
                return (
                    FireReport {
                        callback: Some(node.callback),
                        rearmed: true,
                        freed_to_freelist: false,
                        seq,
                        due,
                        tier_flip: false,
                        tier_extend_child: false,
                        tier_remaining_016: Some(chain.base_014),
                    },
                    Some(n),
                );
            }
            // 非周期：FUN_6f0434f0 撤布防→free（旧节点面）。
            self.free_list_count += 1;
            return (
                FireReport {
                    callback: Some(node.callback),
                    rearmed: false,
                    freed_to_freelist: true,
                    seq,
                    due,
                    tier_flip: false,
                    tier_extend_child: false,
                    tier_remaining_016: Some(0),
                },
                None,
            );
        }
        if node_is_periodic(&node) {
            let mut n = node;
            n.due_04 = soft_add(due, n.period);
            (
                FireReport {
                    callback: Some(node.callback),
                    rearmed: true,
                    freed_to_freelist: false,
                    seq,
                    due,
                    tier_flip: false,
                    tier_extend_child: false,
                    tier_remaining_016: None,
                },
                Some(n),
            )
        } else {
            self.free_list_count += 1;
            (
                FireReport {
                    callback: Some(node.callback),
                    rearmed: false,
                    freed_to_freelist: true,
                    seq,
                    due,
                    tier_flip: false,
                    tier_extend_child: false,
                    tier_remaining_016: None,
                },
                None,
            )
        }
    }

    /// 族步进（供给包装）：`src_048`=值源 `[族+0x48]` 读数供给。
    ///
    /// 供给包装对位（TIMER-EV2 ①契约 1）：引擎 `FUN_6f036e70` 的 dt＝调用方
    /// 显式参——唯一直调方 FUN_6f0325c0 微壳透传（ecx=&dt, edx=堆），上游两
    /// 宿主＝宿主B FUN_6f02efc0 常规档（edx=[族+0x40]=堆0、ecx=&dt 入口透传）
    /// ＋宿主A FUN_6f02eef0 分层档（ecx=&[0x6fbb82d4] 常量 dt——BSS 零 .text
    /// 写站＝运行期值源沿留；TIMER-W4 F4 定谳＝CRT 0x6f001e20 写 299.0f，
    /// 299 分块循环/尾步进全形见 va::FN_TIMER_EXPIRY_BATCH 注记）；[堆+0x48]
    /// 值源静态 disp32 写站零命中＝供给链上游沿留（间接寻址域）——**TIMER-W4
    /// F3 定谳升级**：值源链双层闭合＝初装 300.0f（堆 ctor FUN_6f02c790
    /// `[堆+0x48]←*第1参`←FUN_6f031ce0 双站 push 0x6fbb8268←CRT 0x6f001bf0，
    /// EM7 位级）＋维护=四微壳 0x6f036da0/db0/dc0/dd0 `[容器+0x44]←arg`
    /// （静态零引用带界＝运行期间接面；钟槽旁族 0x6f036de0/df0/e00/e10 同域
    /// 注记）。**产品值源=显式输入域登记非引擎写方建模**（本参 `src_048`
    /// 即宿主侧显式读数供给——引擎四微壳运行期实际调用者=沿留固有界）。
    /// **产品「dt=值源刷新差分」＝产品供给规则确认非引擎算子**：有上次读数
    /// 则 `dt=src_048−prev`，首步对齐 `dt=src_048−now_040`。显式 dt 走
    /// [`Self::step_family_with_dt`]（emu 对拍入口）。宿主A/B 上游
    /// GameTick/AsyncIdleTick 事件链＋三站显式配对步进（ecx=0.1f 恒 dt——
    /// [`va::DAT_SESSION_EDGE_DT`]）＝会话/装载边界双族步进注记（F4）。
    pub fn step_family(
        &mut self,
        family: usize,
        paused_bit_04c: bool,
        src_048: f32,
    ) -> FamilyStepReport {
        let dt = match self.last_refresh_048[family] {
            Some(prev) => src_048 - prev,
            None => src_048 - self.families[family].now_040,
        };
        self.last_refresh_048[family] = Some(src_048);
        self.step_family_with_dt(family, paused_bit_04c, src_048, dt)
    }

    /// 族步进核＝`FUN_6f036e70(ecx=&dt, edx=族)` 全形（E-0231 增补
    /// （TIMER-ELAPSED-EV）② emu T6 位级定谳＋TIMER-EV2 ②弹出成员归属定谳）：
    ///
    /// - 暂停门 `byte[族+0x4c]&1` → eax=1 **零步进零 fire 且 `+0x40` 不写**
    ///   （`0x6f036e79` jne 直跳尾；emu T6a）；
    /// - `cand = soft_add([族+0x40], dt)`（`0x6f0529d0` 软定点加核）；
    /// - 值源 ≤ cand → **推进支**：`carry=soft_sub(cand, 值源)`、ε 门
    ///   `[0x6fb59470]`（=8.00000009e-07，位型 0x3556bf95——E-0250 钉，单源
    ///   `WALKER_TOL_BITS`）冲零后 `[族+0x40]←值源`（`0x6f036ee7`，fire 前）
    ///   →族对 `FUN_6f035100`/`FUN_6f034f90`→尾 `[族+0x40]←carry`（余差，
    ///   `0x6f036efb`）；
    /// - 值源 > cand → **空转支**：尾 `[族+0x40]←cand`，族对仅尾公共段
    ///   `FUN_6f035100`（`0x6f036efe` 恰 1 次）。
    ///
    /// `src_048`=值源读数（供给）。**fire 收割基（弹出成员归属——TIMER-EV2
    /// ②定谳）＝进入快照：推进支=值源、空转支=cand**——「空转支 fire 晚一个
    /// 步进增量」差异面证否（空转支下 due∈(cand,值源] 节点零 fire，cand 追上
    /// 后到期）；e0231.md:187「两支同=值源」旧读退役。
    pub fn step_family_with_dt(
        &mut self,
        family: usize,
        paused_bit_04c: bool,
        src_048: f32,
        dt: f32,
    ) -> FamilyStepReport {
        // F1 翻面（TIMER-EV3 ③ EM2）：[堆+0x44] tick++ 在重基体内＝推进支
        // 恰 1（T6 pair2 钉）——暂停/空转/门关帧零累加（旧「入口含暂停帧」
        // 退役）。
        if paused_bit_04c {
            return FamilyStepReport {
                fired: Vec::new(),
                pair_6f035100_calls: 0,
                pair_6f034f90_calls: 0,
            };
        }
        let cand = soft_add(self.families[family].now_040, dt);
        let (fired, pair_1, pair_2) = if src_048 <= cand {
            // 推进支：余差=cand−值源（软减）；ε 门冲零（`0x6f036ec0..ee2`
            // comiss/cmova [0x6fbb81d4]）。
            let mut carry = soft_sub(cand, src_048);
            let carry_abs = f32::from_bits(soft_sub(carry, 0.0).to_bits() & 0x7fff_ffff);
            if f32::from_bits(WALKER_TOL_BITS) > carry_abs {
                carry = 0.0; // [0x6fbb81d4]=+0.0f
            }
            self.families[family].now_040 = src_048; // 0x6f036ee7 推进站（fire 前）
            let fired = self.collect_and_fire(family, src_048);
            // 重基体调用窗（0x6f036ef1 站＝收割后/尾写前——T6 站序）：tick++
            // 伴生位（EM2 位级）。主链堆平移沿留（见 rebase_family）。
            self.families[family].tick_count_044 += 1;
            self.families[family].now_040 = carry; // 0x6f036efb 尾推=余差
            (fired, 2, 1)
        } else {
            // 空转支：尾推 cand（`0x6f036efb` 同站）；收割基=cand（TIMER-EV2
            // ②弹出成员归属——`0x6f036efe` 尾公共段恰 1 次）。
            self.families[family].now_040 = cand;
            let fired = self.collect_and_fire(family, cand);
            (fired, 1, 0)
        };
        FamilyStepReport {
            fired,
            pair_6f035100_calls: pair_1,
            pair_6f034f90_calls: pair_2,
        }
    }

    /// 到期收割＋fire＝`FUN_6f035100` 收割体全形（TIMER-EV2 ② static C3 转录
    /// ＋emu E3 位级；T3-2a）。弹根循环比较基＝**进入快照**（`threshold`=
    /// 推进支语境值源／空转支语境 cand——`step_family_with_dt` 传参），出环门
    /// `comiss 快照,due; jb 出`＝due>快照退；每弹即时 [`Self::fire_one`]
    /// （重臂/延展在 fire 体回调内＝同循环重装填，可被本收割再弹——引擎同形）；
    /// 收尾快照恢复＋尾写由 [`Self::step_family_with_dt`] 既有形承载（收割窗内
    /// `now_040` 不回写——handler 执行窗堆钟由执行域 per-fire 等位＝emu E3
    /// 「fire 窗堆钟=被弹节点 due」）。fire 序=堆序沿守；平局=序号
    /// （[`Self::insert`] FUN_6f032650 同形）。FUN_6f034f90 重基体读法勘正
    /// （TIMER-EV3 ③）：「node.due←data[0]」退役＝`node.due←soft_sub(due,
    /// 值源)`（data[0] 三原语零写零读＝分配遗留槽，值域沿留对象消解）——
    /// 行为承载见 [`Self::rebase_family`]。
    fn collect_and_fire(&mut self, family: usize, threshold: f32) -> Vec<FireReport> {
        let mut fired = Vec::new();
        loop {
            let top_due = self.families[family].heap.first().map(|n| n.due_04);
            let Some(top_due) = top_due else { break };
            if top_due > threshold {
                break;
            }
            let node = Self::heap_pop(&mut self.families[family].heap).expect("首元素恒在");
            let (report, rearm) = self.fire_one(node);
            fired.push(report);
            if let Some(n) = rearm {
                self.insert(family, n);
            }
        }
        fired
    }

    /// 重基体 `FUN_6f034f90` 位级读法的**显式输入面**（TIMER-W4 F1——
    /// TIMER-EV3 ③ EM2 真字节对拍：`node.due←soft_sub(node.due, 值源)`；
    /// 软减 0x6f0528b0 返回 eax=&dst＝`mov eax,[eax]` 读回差值，EV2
    /// 「←data[0]」读法退役）＋`[堆+0x44] tick++` 伴生（EM2：预置 100→101；
    /// count 不变＝纯标量平移不触堆序）。返回平移节点数。
    ///
    /// **不自动挂接 step 主链（沿留）**：引擎调用窗＝推进支收割后
    /// （0x6f036ef1 站——T6 站序 0x6f036ee7→eea→ef1→efb），但收割后堆 due
    /// 相对化的**下一轮比较域自洽**（值源域语义＝增量/绝对/混合）在档证据
    /// 未覆盖——主链自动平移会破坏 R169 已对拍面（收割基=值源/cand 的域
    /// 匹配），登记未决项。本面供显式对拍与宿主侧显式输入。
    pub fn rebase_family(&mut self, family: usize, value_src: f32) -> usize {
        let heap = &mut self.families[family].heap;
        for node in heap.iter_mut() {
            node.due_04 = soft_sub(node.due_04, value_src);
        }
        self.families[family].tick_count_044 += 1;
        heap.len()
    }
}

/// 「当前到期定时器」全局登记写站承载（E-0231 增补（TIMER-ELAPSED-EV）
/// 关联面＋TIMER-EV2 ④⑤定谳：Extended 槽3 fire 体 `0x6f043b70`
/// @`0x6f043c20/25` 写 `[0x6fb59828]=node+0x1c`／`[0x6fb59830]=Extended
/// 回调对象`——TimerStart 通道 family1 fire 现场写；档位翻转早退
/// （`0x6f043cee`）无此写）。**node+0x1c＝键值承载**（emu E2b 真跑位级
/// 0x00080204＝TimerStart 通道事件键——TIMER-ELAPSED-EV T5「到期值任钉」
/// 读法勘正落定）。产品写站=执行域车道 `execute_family1_fire` 的
/// `FireTarget::Timer` 分支实 fire（tier_flip 抑制）；读方（GetExpiredTimer
/// 非槽5 通道）＝沿留未接线。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExpiredTimerRegistration {
    /// `[0x6fb59828]`＝`node+0x1c` 键值 dword（TimerStart 通道=
    /// [`TIMER_SELF_SUBSCRIPTION_KEY_E0231`]=0x80204）。
    pub expiry_value_01c: Option<u32>,
    /// `[0x6fb59830]`＝Extended 回调对象（产品=定时器句柄承载）。
    pub extended_handle: i32,
}

/// 定时器管理器域登记面（GameTick 下游——收窄 Pending）。
///
/// 链已全通（桩→门→四步同形）但族对业务语义未开（取证班新沿留 1＝世界
/// 模拟本体）：本结构只记**调用形状计数**，无任何行为；族列表内容=运行期
/// 状态未建模，族对调用次数不可知（恒 0 记账）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TimerDomainTap {
    /// `FUN_6f02efc0` 门放行次数（每 GameTick 子步至多一次）。
    pub gate_passes: u32,
    /// 门拦截次数（[DAT_6fbb82bc+0x38]!=0）。
    pub gate_blocks: u32,
    /// 四步步进体调用形状计数（每放行=4 walker+4 步进体）。
    pub step_shapes: u32,
}

/// GameTick 下游消费报告（FUN_6f34d430 桩 → FUN_6f02efc0 门）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameTickDownstream {
    /// 门是否放行。
    pub gate_open: bool,
}

impl TimerDomainTap {
    /// GameTick 子步消费（门读数显式供给；步进体=调用形状登记）。
    pub fn on_game_tick(&mut self, gate_open: bool) -> GameTickDownstream {
        if gate_open {
            self.gate_passes += 1;
            self.step_shapes += TIMER_FOUR_STEPS.len() as u32;
        } else {
            self.gate_blocks += 1;
        }
        GameTickDownstream { gate_open }
    }
}

/// 三事件下游消费者聚合（[`crate::tick_runtime::TickRuntime`] 持有）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TickConsumers {
    /// 三键 handler 是否已注册（FUN_6f3551a0 注册站翻转；默认未注册=会话
    /// 生命周期编排 FUN_6f1c1f20 侧的显式动作）。
    pub handlers_registered: bool,
    /// CGameUI 闲置累加器域（idle-observers——Closed）。
    pub idle_ui: IdleUi,
    /// 定时器管理器域登记面（GameTick 下游——收窄 Pending）。
    pub timer_tap: TimerDomainTap,
    /// 定时器管理器域形状模型（事实J——四族/最小堆/fire 形状；零业务）。
    pub timer_domain: TimerDomain,
    /// 战斗意图域（P2 战斗基础刀面——模型层战斗状态机的 GameTick 驱动面；
    /// 状态本体在 EntityStateLayer 战斗子层）。
    pub battle: BattleTickDomain,
}

impl TickConsumers {
    /// 事件键 → handler VA（未注册=None；FUN_6f3551a0 注册面单一源）。
    pub fn handler_for(&self, key: u32) -> Option<u32> {
        handler_for(self.handlers_registered, key)
    }
}

// ===== Timer native 注册/读回面（事实K——JASS native 五体；形状级零 VM） =====

/// TimerStart 自订阅键（事实K：FUN_6f0437e0(timeout,**0x80204**,timer,
/// periodic,0)——与 TriggerRegisterTimerEvent 的 FUN_6f25cce0 同原语同键）。
/// =`script_runtime::trigger_events::KEY_TIMER_EVENT` 的本模块钉值对合常量
/// （`#[path]` 双编译域无 crate 根就地产值；两侧各自测试锁 0x80204=传递对合）。
pub const TIMER_SELF_SUBSCRIPTION_KEY_E0231: u32 = 0x80204;

/// CreateTimer（0x6f1deab0）注册形状：SEH+FUN_6f0219f0→[+0x70] 虚域→
/// FUN_6f038b20/FUN_6f1012b0(1)→生成器 [ctx+0x54] 虚调槽7→FUN_6f02fbf0 门→
/// 引用计数 [gen+4]++→FUN_6f1c3200（game+0x1c 惰建）→**FUN_6f2651d0(gen,1)
/// 句柄注册类型 1**→计数平衡释放。`handle`=注册产物句柄 id（模型输入——
/// 引擎侧由句柄表分配，分配序未证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreateTimerFace {
    /// 生成器 [ctx+0x54] vt 槽7 虚调形状（与 M⑥ wrapper 同构）。
    pub generator_slot7: bool,
    /// 引用计数 [gen+4]++。
    pub refcount_inc: bool,
    /// FUN_6f2651d0(gen, **1**)——句柄注册类型 1（GetExpiredTimer 重注册=0 对偶）。
    pub handle_registered_type_1: bool,
    /// 计数平衡释放（尾段）。
    pub balanced_release: bool,
    /// 注册产物句柄 id（透传）。
    pub handle: u32,
}

/// CreateTimer native（0x6f1deab0）决策面。
pub fn create_timer_e0231(handle: u32) -> CreateTimerFace {
    CreateTimerFace {
        generator_slot7: true,
        refcount_inc: true,
        handle_registered_type_1: true,
        balanced_release: true,
        handle,
    }
}

/// TimerStart（0x6f1f8fe0(timeout,periodic,handlerFunc)→FUN_6f22c070）四步
/// 注册决策：①`[timer+0x40]==0`→FUN_6f20d9a0(0,0,0) 惰建（输入
/// `already_initialized`）；②FUN_6f1f5650(handlerFunc) JASS 回调登记；
/// ③`([timer+0x44])(timeout,1)` 引擎排程；④FUN_6f0437e0(timeout,**0x80204**,
/// timer,periodic,0) 自订阅——**与 TriggerRegisterTimerEvent 的
/// FUN_6f25cce0 同原语同键**（跨模块对合常量
/// [`TIMER_SELF_SUBSCRIPTION_KEY_E0231`]）。
///
/// 注册产物=**族1 节点**（callback=DispatchStation——事实K：JASS 定时器
/// 执行骑四族到期→族1 fire vt 槽3→分发站）；due=now+timeout、periodic=
/// bit0（bit16 在队生命周期未证=不落码，沿刀11 约定）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimerStartFace {
    /// ① 惰建步触发（[timer+0x40]==0 时）。
    pub lazy_init_040: bool,
    /// ② JASS 回调登记（FUN_6f1f5650）。
    pub jass_handler_registered: bool,
    /// ③ 引擎排程（[timer+0x44](timeout,1)）。
    pub engine_schedule_044: bool,
    /// ④ 自订阅键（FUN_6f0437e0(timeout,key,timer,periodic,0)——恒
    /// 0x80204=KEY_TIMER_EVENT）。
    pub self_subscription_key: u32,
    /// 注册产物节点（族1/DispatchStation）。
    pub node: TimerNode,
}

/// TimerStart native（0x6f1f8fe0）决策面。`seq`=节点序号（模型输入——
/// 引擎侧序号源未证）。`extended_channel`＝注册通道选择（TIMER-EV2 ⑥④；
/// T3-3b）：true＝Extended 通道（TimerStart→FUN_6f0430d0——due 算子
/// `soft_add`〔0x6f0430d0∈FUN_6f0529d0 调用方全域〕＋**分层臂装填**：N=
/// `soft_f32_to_i32(timeout)/120`（idiv 形，word 16 位截断）≠0→tier 装
/// （word[+0x14]=word[+0x16]=N、[Ext+0x18]=`soft_fmod(timeout,120)`、
/// **due=堆钟+120＝档位翻转点——非堆钟+timeout**、node+8=120 档步长落点、
/// 旗 bit4）；N==0→due=soft_add(堆钟,timeout)）；false＝触发器通道
/// （TriggerRegisterTimerEvent→FUN_6f25cce0——注册算术本窗证据未及＝沿旧
/// `now+timeout`，tier=None）。
///
/// emu E2b 位级钉：timeout=250/堆钟=100→due=220.0、node+8=120.0、
/// node+0x1c=键 0x80204、word[+0x14]=word[+0x16]=2、[Ext+0x18]≈9.99999。
pub fn timer_start_e0231(
    now: f32,
    timeout: f32,
    periodic: bool,
    seq: u32,
    already_initialized: bool,
    extended_channel: bool,
) -> TimerStartFace {
    let tier = extended_channel
        .then(|| soft_f32_to_i32(timeout) / 120)
        .filter(|&n| n != 0)
        .map(|n| TimerTierChain {
            base_014: n as u16,
            remaining_016: n as u16,
            mod_018: soft_fmod(timeout, 120.0),
            armed_bit4: true,
        });
    let due_04 = if extended_channel {
        if tier.is_some() {
            soft_add(now, 120.0)
        } else {
            soft_add(now, timeout)
        }
    } else {
        now + timeout
    };
    TimerStartFace {
        lazy_init_040: !already_initialized,
        jass_handler_registered: true,
        engine_schedule_044: true,
        self_subscription_key: TIMER_SELF_SUBSCRIPTION_KEY_E0231,
        node: TimerNode {
            due_04,
            flags_010: if periodic { 0x1 } else { 0 },
            enabled_012: 1,
            seq_014: seq,
            callback: FamilyCallback::DispatchStation,
            period: if tier.is_some() { 120.0 } else { timeout },
            tier,
        },
    }
}

/// GetExpiredTimer（0x6f1e2410，96B 手工解码）双路决策：FUN_6f1e5d70 到期
/// 上下文查询非 0→`[结果+0x20]` 到期定时器+**FUN_6f2651d0(esi,0) 重注册**
/// （类型 0——与 CreateTimer 的类型 1 对偶）；0→FUN_6f26b670(ctx,**5**) 会话
/// 参槽 5 读（=分发站 ctx 四压 {2,4,5=源句柄,6} 的槽 5——JASS 侧读回本次
/// fire 的定时器句柄）→FUN_6f1c0dd0 解析门→槽值/0。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GetExpiredTimerOutcome {
    /// 到期上下文路：到期定时器句柄+重注册（类型 0）。
    ExpiredContext { timer: u32, reregistered: bool },
    /// 会话参槽 5 路：解析门过=槽值 / 门拒或无槽=0。
    SessionSlot5 { value: u32 },
}

/// GetExpiredTimer native（0x6f1e2410）决策面。`expired_timer`=FUN_6f1e5d70
/// 到期域产物（None=域 0）；`slot5_value`/`slot5_resolves`=参槽 5 读值与
/// FUN_6f1c0dd0 解析门读数。
pub fn get_expired_timer_e0231(
    expired_timer: Option<u32>,
    slot5_value: u32,
    slot5_resolves: bool,
) -> GetExpiredTimerOutcome {
    match expired_timer {
        Some(timer) => GetExpiredTimerOutcome::ExpiredContext {
            timer,
            reregistered: true,
        },
        None => GetExpiredTimerOutcome::SessionSlot5 {
            value: if slot5_resolves { slot5_value } else { 0 },
        },
    }
}

/// TimerGetElapsed（0x6f1f8f50）解析门面：解析值透传。
///
/// FUN_6f2148d0 计算核已由 E-0231 增补（JGAP-EV）Q3 定谳并落在
/// `tick_exec::native::timers`（`timer_elapsed_e0231`：运行支
/// `soft_sub(timeout, soft_sub(due, now))`；暂停/未启动支对显式剩余同式软减）。
/// 本函数保留「解析门→FUN_6f2148d0 出参」的纯透传形状，不再承载计算。
pub fn timer_get_elapsed_e0231(resolved: Option<f32>) -> Option<f32> {
    resolved
}

/// DestroyTimer（0x6f1df790）决策面：解析门→**尾跳 vt+0x5c（槽23
/// 共享体 0x6f0385d0）**（E-0292 定谳勘正旧「销毁链」读法：槽23=
/// **PrRelation 延迟关系解除请求登记薄壳**——CTimerWar3/CForce/
/// CRectWar3 三表继承直证；Destroy* 家族同槽；幂等门=代理桶+0x20）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DestroyTimerFace {
    /// 槽23 共享 PrRelation 请求登记体尾跳形状（vt+0x5c）。
    pub shared_slot23_relation_request: bool,
}

/// DestroyTimer native（0x6f1df790）决策面。
pub fn destroy_timer_e0231() -> DestroyTimerFace {
    DestroyTimerFace {
        shared_slot23_relation_request: true,
    }
}

// ===== 战斗意图域（P2 战斗基础刀面 2026-11-16；GameTick 驱动+Pending 事件） =====
//
// 接线位：本域挂在 [`TickConsumers`]（GameTick 下游消费者聚合——E-0231 事实G
// 的第四个下游模型）。**引擎链位注记**：原版战斗推进在世界模拟本体
// （E-0231 未决①，`world_events::combat-damage`=Unsupported 在册）——本域
// **不是该本体的复刻**，而是模型层战斗状态机（`entity_store` 战斗子层）的
// GameTick 驱动面：意图 FIFO × 逐子步应用 × Pending 事件产出。
// tick_runtime 泵的自动接线=接缝沿留（归 tick_runtime 单写者窗；当前由
// 宿主/测试显式调用 [`BattleTickDomain::on_game_tick`]）。
//
// **双编译域约束**：`tick_runtime_e0231` 套件以 `#[path]` 本地编译本模块
// ——本节**自含**（实体=u32 整值=EntityId 值域；层经 [`BattleLayer`] 窄
// trait 驱动，实现在 `entity_store` 侧=单向依赖，不新增本模块 crate 级依赖）。

/// 战斗意图（显式输入；攻击间隔/伤害公式/目标获取规则零取证——不自动产生；
/// `entity`/`unit` 等字段=u32 实体值=EntityId 整值）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BattleIntent {
    /// 初始化生命（初值+上限审计面）。
    InitLife {
        entity: u32,
        life: f32,
        life_max: Option<f32>,
    },
    /// 设置生命（SetWidgetLife/SetUnitState 数据面）。
    SetLife { entity: u32, value: f32 },
    /// 施加伤害（攻击者=GetKillingUnit 数据面承载；amount=显式输入）。
    Damage {
        attacker: Option<u32>,
        target: u32,
        amount: f32,
    },
    /// KillUnit 面。
    Kill { unit: u32, source: Option<u32> },
    /// RemoveUnit 面。
    Remove { unit: u32 },
    /// 绑定攻击目标。
    BindTarget { attacker: u32, target: u32 },
    /// 解绑攻击目标。
    ClearTarget { attacker: u32 },
}

/// 战斗事件种类（引擎事件枚举值↔common.j 常量映射未取证——种类=模型面命名，
/// 不携带引擎键；键算术面见 `script_runtime::trigger_events` 既有证据）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleEventKind {
    /// 受伤（对应 GetEventDamage/GetEventDamageSource 数据面 natives 在档）。
    Damaged,
    /// 死亡（TriggerRegisterDeathEvent 注册族在档；**源侧激发未证**）。
    Death,
    /// 移除（RemoveUnit 面）。
    Removed,
}

/// 战斗 Pending 事件（模型边界产物：引擎事件源侧 walker 未取证——**不自动
/// 点火**；触发器接线=显式消费，通知承载=`script_runtime::trigger_host::
/// BattleEventNotice`〔lib 域同 crate，pub 字段直构〕）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BattlePendingEvent {
    /// 领域事件序（=产出它的战斗 journal seq——对账单一源）。
    pub journal_seq: u32,
    pub kind: BattleEventKind,
    /// 实体（u32=EntityId 整值）。
    pub entity: u32,
    /// 攻击者（死亡事件=GetKillingUnit 数据面；伤害事件=GetEventDamageSource）。
    pub source: Option<u32>,
    /// 伤害量（仅 Damaged）。
    pub amount: Option<f32>,
    /// Pending 原因（结构化单一文案）。
    pub reason: &'static str,
}

/// 一次 GameTick 的战斗域报告（确定性：同意图序列+同层 ⇒ 同报告；战斗计数
/// 不入报告——调用方直接读层 `battle_counts`，单一源）。
#[derive(Debug, Clone, PartialEq)]
pub struct BattleTickReport {
    /// 本域 tick 计数（驱动后值）。
    pub tick: u32,
    /// 应用成功数。
    pub applied: usize,
    /// 结构化拒绝数（层 journal 记 Rejected 行）。
    pub rejected: usize,
    /// 本次产出的 Pending 事件（顺序=应用序）。
    pub events: Vec<BattlePendingEvent>,
    /// 本 tick 时戳（显式输入回显）。
    pub ts_ms: i32,
}

/// 战斗层驱动窄接口（tick_consumers 侧定义；`EntityStateLayer` 在 entity_store
/// 侧实现——层拒绝原因以稳定名透出，结构化拒绝面在层自身 API）。
pub trait BattleLayer {
    /// init_life（拒绝=稳定原因名）。
    fn battle_layer_init_life(
        &mut self,
        entity: u32,
        life: f32,
        life_max: Option<f32>,
    ) -> Result<(), &'static str>;
    /// set_life。
    fn battle_layer_set_life(&mut self, entity: u32, value: f32) -> Result<(), &'static str>;
    /// apply_damage → Ok(是否致死)。
    fn battle_layer_damage(
        &mut self,
        source: Option<u32>,
        target: u32,
        amount: f32,
    ) -> Result<bool, &'static str>;
    /// kill_unit。
    fn battle_layer_kill(&mut self, unit: u32, source: Option<u32>) -> Result<(), &'static str>;
    /// remove_unit。
    fn battle_layer_remove(&mut self, unit: u32) -> Result<(), &'static str>;
    /// bind_attack_target。
    fn battle_layer_bind(&mut self, attacker: u32, target: u32) -> Result<(), &'static str>;
    /// clear_attack_target（幂等）。
    fn battle_layer_clear(&mut self, attacker: u32);
    /// 战斗 journal 末行 seq（0=空——Pending 事件对账键）。
    fn battle_layer_last_seq(&self) -> u32;
}

/// 战斗意图域（FIFO 队列+Pending 事件池+计数；状态本体在
/// `entity_store::EntityStateLayer` 战斗子层——单一归属）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BattleTickDomain {
    queue: Vec<BattleIntent>,
    pending: Vec<BattlePendingEvent>,
    /// tick 计数（每 on_game_tick +1）。
    pub ticks: u32,
    /// 累计应用数。
    pub applied_total: u32,
    /// 累计拒绝数。
    pub rejected_total: u32,
}

impl BattleTickDomain {
    /// 入队（FIFO；驱动序=入队序）。
    pub fn submit(&mut self, intent: BattleIntent) {
        self.queue.push(intent);
    }

    /// 待应用意图数（审计面）。
    pub fn queued(&self) -> usize {
        self.queue.len()
    }

    /// 未消费 Pending 事件（审计面）。
    pub fn pending_events(&self) -> &[BattlePendingEvent] {
        &self.pending
    }

    /// 取走全部 Pending 事件（触发器/观察者消费面）。
    pub fn take_pending_events(&mut self) -> Vec<BattlePendingEvent> {
        std::mem::take(&mut self.pending)
    }

    /// GameTick 子步驱动：FIFO 逐条经 [`BattleLayer`] 应用到战斗子层；每条
    /// 状态变化产出 Pending 事件（Damaged/Death/Removed；`journal_seq`=层
    /// 战斗 journal 末行 seq——对账单一源）。拒绝不中断队列（继续下一条
    /// ——确定性承载）。
    pub fn on_game_tick<L: BattleLayer>(&mut self, layer: &mut L, ts_ms: i32) -> BattleTickReport {
        /// Pending 事件构造（reason=模型边界单一文案）。
        fn pending_event(
            journal_seq: u32,
            kind: BattleEventKind,
            entity: u32,
            source: Option<u32>,
            amount: Option<f32>,
        ) -> BattlePendingEvent {
            BattlePendingEvent {
                journal_seq,
                kind,
                entity,
                source,
                amount,
                reason: "engine event source-side walker unproven (E-0231 未决①) — model pending",
            }
        }

        self.ticks += 1;
        let queue = std::mem::take(&mut self.queue);
        let mut applied = 0usize;
        let mut rejected = 0usize;
        let mut events = Vec::new();
        for intent in queue {
            match intent {
                BattleIntent::InitLife {
                    entity,
                    life,
                    life_max,
                } => {
                    if layer.battle_layer_init_life(entity, life, life_max).is_ok() {
                        applied += 1;
                    } else {
                        rejected += 1;
                    }
                }
                BattleIntent::SetLife { entity, value } => {
                    if layer.battle_layer_set_life(entity, value).is_ok() {
                        applied += 1;
                    } else {
                        rejected += 1;
                    }
                }
                BattleIntent::Damage {
                    attacker,
                    target,
                    amount,
                } => match layer.battle_layer_damage(attacker, target, amount) {
                    Ok(killed) => {
                        applied += 1;
                        events.push(pending_event(
                            layer.battle_layer_last_seq(),
                            BattleEventKind::Damaged,
                            target,
                            attacker,
                            Some(amount),
                        ));
                        if killed {
                            events.push(pending_event(
                                layer.battle_layer_last_seq(),
                                BattleEventKind::Death,
                                target,
                                attacker,
                                None,
                            ));
                        }
                    }
                    Err(_) => rejected += 1,
                },
                BattleIntent::Kill { unit, source } => {
                    if layer.battle_layer_kill(unit, source).is_ok() {
                        applied += 1;
                        events.push(pending_event(
                            layer.battle_layer_last_seq(),
                            BattleEventKind::Death,
                            unit,
                            source,
                            None,
                        ));
                    } else {
                        rejected += 1;
                    }
                }
                BattleIntent::Remove { unit } => {
                    if layer.battle_layer_remove(unit).is_ok() {
                        applied += 1;
                        events.push(pending_event(
                            layer.battle_layer_last_seq(),
                            BattleEventKind::Removed,
                            unit,
                            None,
                            None,
                        ));
                    } else {
                        rejected += 1;
                    }
                }
                BattleIntent::BindTarget { attacker, target } => {
                    if layer.battle_layer_bind(attacker, target).is_ok() {
                        applied += 1;
                    } else {
                        rejected += 1;
                    }
                }
                BattleIntent::ClearTarget { attacker } => {
                    layer.battle_layer_clear(attacker);
                    applied += 1;
                }
            }
        }
        self.applied_total += applied as u32;
        self.rejected_total += rejected as u32;
        self.pending.extend_from_slice(&events);
        BattleTickReport {
            tick: self.ticks,
            applied,
            rejected,
            events,
            ts_ms,
        }
    }
}
