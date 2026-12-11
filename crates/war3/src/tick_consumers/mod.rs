//! 三事件下游消费者——E-0231 事实G（取证班 2026-11-14 l-u）登记面的可执行
//! 消费模型（写码刀6，纯消费零新取证；2026-12-08 TIMER-W5 消费 E-0231 增补
//! TIMER-EV4 落码契约 G1–G5）。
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
//!   **族对业务语义已由 TIMER-EV2 ②③ / EV3 / EV4 定谳**（两段收割夹重基的
//!   300s 纪元回绕机制——见 [`TimerDomain`]）。四步 walker 形 FUN_6f0325c0/600/
//!   5e0/620 → 步进体 FUN_6f036e70/6f036fb0/6f036f10/6f037050 100% 同构。
//! - **IdleTick handler `FUN_6f34d440`**：CGameUI getter（FUN_6f34f3a0）门 →
//!   `FUN_6f361830`=`CGameUI+0x238 += 载荷`（闲置秒累加器）→
//!   `FUN_6f175cf0()==1` → `FUN_6f175d00()`（二跳体未开=沿留 4）。
//! - **AsyncIdle handler `FUN_6f34d3d0`**：CGameUI 门 → `FUN_6f3617d0`=
//!   `CGameUI+0x23c += 载荷` + `+0x384 += 载荷` + **>3.0 →
//!   `FUN_6f36ffb0([game+0x28] word)`+清零**（3 秒周期闲置回调）→
//!   `[CGameUI+0x258]==0` → `FUN_6f02eef0`＝**宿主A 分层档步进**（TIMER-EV2
//!   ①＋TIMER-EV3 ⑦⑧：门 `[族+0x3c]==0`、299.0f 分块循环 `[0x6fbb82d4]`＋尾
//!   步进，见 [`va::FN_TIMER_EXPIRY_BATCH`]）。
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
//! **子模块组织（2026-12-08 TIMER-W5 按 `docs/PROJECT.md` 拆出同级子模块，
//! 主模块全量 `pub use` 零 API 变更）**：
//! - `anchors`：VA 锚表、位钉常量与 TIMER-EV4 G5 登记面五件（零行为）；
//! - `battle`：战斗意图域 [`BattleTickDomain`]（挂 [`TickConsumers`] 第四下游）。

use crate::math::softfloat::{soft_add, soft_f32_to_i32, soft_fmod, soft_sub};
use crate::world_runtime::motion_values::WALKER_TOL_BITS;
use crate::worldclock;

mod anchors;
mod battle;

pub use anchors::*;
pub use battle::*;

/// `CAgentTimerExtended` 分层钟链态（E-0231 增补（TIMER-EV2）④⑥＋TIMER-EV4
/// G2/G4；产品承载＝堆节点随行＋读面镜像，引擎侧在 Extended 对象旗面
/// `word[+0x14]/[+0x16]`——`CTimerWar3+0x38` 即 Extended `word[+0x14]` 对齐＝
/// TIMER-ELAPSED-EV R144 沿留「`word[+0x38]≠0` 位级」消费。单源定义在本模块＝
/// `#[path]` 双编译域可见面；`timer_unit` 装填与 slot4/slot6 分层公式反向引用）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimerTierChain {
    /// `word[+0x14]` 层数基＝`trunc(timeout)/120`（`idiv`，16 位截断 `u16`——
    /// emu E2b：`timeout=250→2`；EM3c：`timeout=-130→0xFFFF`；周期实 fire 重装源
    /// `word[+0x16]←word[+0x14]`）。
    pub base_014: u16,
    /// `word[+0x16]` 剩余层数（slot3 fire 体 `add word[+0x16],si`（`si=0xffff`）
    /// 逐层递减；`==0` 触发延展或臂D 直发；slot6 读形主臂门）。
    pub remaining_016: u16,
    /// `[Extended+0x18]` 档余量＝`soft_fmod(timeout, 120.0)`（EM3a 整除域全 `+0.0f`、
    /// EM3b 正域 170 点零负、EM3c `-130.0→0xC1200005`；延展重插量＝`FUN_6f043260`
    /// 第3参）。
    pub mod_018: f32,
    /// 旗 bit4（`0x10`）分层臂使能面：`true`=档位节点（逐层翻转，slot3 早退无
    /// 分发）；`false`=延展后实 fire 节点（bit4 已清——`0x6f043c20` 分发面）。
    pub armed_bit4: bool,
}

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

// ===== 定时器管理器域形状模型（事实J＋TIMER-EV2/EV3/EV4 体级定谳） =====

/// 回调形状（fire 体四变体的分派目标）。**族映射 WS3 勘误终局（E-0231 增补
/// （WSIM-EV）§WS3——班十九「族1=Relation Dispatch／族4=Behavior Dispatch
/// (l)」名串序↔走查偏移序错位翻案；R222 WSIM-W 消费）**：队列为
/// `NIpse::CSiDispatch<T,long>` 五实例——族2（mgr+0x14）=`Ipse/Relation
/// Dispatch/Queue`（main）、族3（mgr+0xBC）=`Ipse/Behavior Dispatch/Queue`
/// （main）、族4（mgr+0x164）=`Ipse/PrMaps Optimizer/Queue`、mgr+0x68/+0x110
/// 为 "(l)" 副本（AsyncIdle 泵驱动）；族1=五队列之外的**外部指针槽队列**
/// （`[AGILE_DATA+0x40]`=`[0x6fbb82fc]`）。模板格架（Si 调度层×Pr 记录层×
/// Tempest 容器层、族节点类=CSiRequest<T>）维持 ad2 轮终稿——班二十原语
/// 模板归属（0x6f1033f0=Relation／0x6f103320=Behavior／0x6f1034c0=PrMaps，
/// T=CPrRelation/CPrBehavior/CProximityMap、PrMaps=ProximityMap 谜底、族最
/// 小堆=`NTempest::CPriorityQ<CSiRequest<T>*>`）经 §WS3 确认本身正确。
/// 四族全链表=[`crate::tick_consumers::WS3_FIRE_CHAIN`]。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilyCallback {
    /// 族1（外部指针槽队列）：`[node+0x18]` vt+0xc（槽3）虚调=
    /// CTriggerWar3 分发站调用形状（FUN_6f27b0b0 同槽——**trigger 评估/
    /// 动作环不实现**，E-0211 P②/P③ 未闭）。
    DispatchStation,
    /// 族2（Relation main）/族3（Behavior main）：vt+0x48（槽18）虚调——
    /// **实现者恰两类**（WSIM-EV WS2 定谳）：`CBhPoBehavior`
    /// （slot18=0x6f102770＝**WS8 勘定 ret 4 空桩**）／`CBhPoProjectile`
    /// （slot18=0x6f120440＝唯一真体，E-0250 C6 互证）；基表 +0x44=purecall，
    /// 单位侧 SmartPosition 无 +0x48＝单位不占 Behavior 队列。
    VtSlot18,
    /// 族4（PrMaps Optimizer）：直调 `FUN_6f0fa680`——tile id 变更旗分发器
    /// →`FUN_6f0fa7b0`＝按平铺 id 实体句柄链 LRU/代数巡检（WSIM-EV WS4＋WS8
    /// 定谳；逐指令转录＝`world_runtime::world_sim_sub::prmaps_patrol`）。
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
/// 族管理器单例 `[0x6fbb82bc]`（`.?AUAGILE_DATA@@`）布局（E-0231 增补
/// （TIMER-ELAPSED-EV）②定谳＋TIMER-EV2 ①堆对象精化＋TIMER-EV4 G1 纪元回绕
/// 定谳）：`[族+0x40]`/`[族+0x44]`＝**堆对象指针**（0x54 字节堆0/堆1——
/// `FUN_6f031ce0` 装载；堆布局 `+0x10=data`/`+0x20=计数`/`+0x40=纪元内局部时刻`/
/// `+0x44=纪元跨越计数`/`+0x48=固定 300.0f 纪元回绕周期`/`+0x4c=暂停`/`+0x50=序号`）。
/// 产品模型保持平铺承载。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimerFamilyState {
    /// `[+0xc]` 最小堆数组（弹出体四变体同形：二元堆 pop+sift-down）。
    pub heap: Vec<TimerNode>,
    /// `[+0x40]` 族纪元内当前时刻（步进全形推进见
    /// [`TimerDomain::step_family_with_dt`]——推进支先设值源做收割①、重基后设
    /// 余差 `carry` 做收割②、空转支写 `cand`、暂停帧不写）。
    pub now_040: f32,
    /// `[+0x44]` **纪元跨越计数**（TIMER-EV4 G1 / EM2 精化定谳：原「重基 tick
    /// 计数」标签精化为纪元跨越计数——重基体 `FUN_6f034f90` 每次将剩余节点 `due`
    /// 减去纪元周期 `[+0x48]` 时伴生 `[堆+0x44]++`；推进支跨界帧恰 +1，空转/
    /// 暂停/门关帧零累加；EM2a/b 位级：帧 1 跨越 300.0f 后 `epoch 0→1`，帧 2
    /// 空转支 `epoch=1` 保持）。
    ///
    /// 历史（TIMER-ELAPSED-EV ②）注记保留：注册体 `0x6f0430d0` 档位读
    /// `[esi+0x44]` 作基址偏移（`AGILE_DATA+0x44`＝分层堆1 指针，与堆对象内部
    /// `+0x44` 纪元计数属不同结构）。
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
    /// 触发当下 `[堆+0x44]` 纪元号（TIMER-EV4 G1 / EM2 位级：收割①＝旧纪元，
    /// 重基后收割②＝新纪元 `epoch+1`）。
    pub epoch_044: u32,
    /// 档位翻转面（TIMER-EV2 ⑥ slot3 `0x6f043b70` 分层臂：word[+0x16]
    /// add si 递减路径）＝true 时无分发、无 [0x6fb59828/30] 登记写、无
    /// handler 通知（执行域抑制）。
    pub tier_flip: bool,
    /// 延展子节点映射传递面（TIMER-EV2 ⑥末层：FUN_6f043260 重插同 seq 沿承
    /// ——true 时单发回收后目标映射由子节点接续，执行域不摘 targets）。
    pub tier_extend_child: bool,
    /// fire 后该链 `word[+0x16]` 相位写面（TIMER-EV2 ⑥＋TIMER-EV4 G2 / EM4：
    /// `Some(v)`＝引擎对 `word[+0x16]` 有写/递减语义并落终态 `v`〔分层臂A/B/C/
    /// 分层臂D 非周期 `Some(0)`／分层臂D 周期 `Some(base_014)`〕；`None`＝
    /// 引擎全程零触 `word[+0x16]`〔非分层节点及 `bit4=0` 非周期直发面〕——
    /// 执行域据此同步 `TimerExtRecord.tier_remaining_016` 读面镜像）。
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
    /// fire 序列（到期序；推进支依次合并收割①与重基后收割②）。
    pub fired: Vec<FireReport>,
    /// 族对第一成员 `FUN_6f035100` 调用次数（emu T6 / EM2 钉：推进支=2——
    /// `0x6f036eea` 收割①＋`0x6f036efe` 重基后收割②；空转支=1——尾公共段；
    /// 暂停=0）。
    pub pair_6f035100_calls: u32,
    /// 族对第二成员 `FUN_6f034f90` 调用次数（emu T6 / EM2 钉：推进支=1——
    /// `0x6f036ef1` 重基；空转支=0；暂停=0）。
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
    /// 分层链态机（TIMER-EV2 ⑥ slot3 `0x6f043b70`＋TIMER-EV3 ②⑥＋**TIMER-EV4
    /// G2 / H1 / EM4a·EM4b 位钉**）：
    /// - armed 档位节点（`bit4=1`）：`0x6f043bcb` `add word[+0x16],si`（`si=0xffff`）
    ///   先行递减：
    ///   - 臂A（`≠0`）：层间翻转早退无分发，泛形重臂 `due=soft_add(due, period)`，
    ///     `tier_remaining_016=Some(remaining)`；
    ///   - 臂D（`==0 ∧ mod<0`）：`0x6f043be4 jb 0x6f043c20` 直达分发面——
    ///     - 周期支（EM4b）：`0x6f043c5b` 重装 `word[+0x16]←word[+0x14]`、bit4 回置
    ///       （`ext+0x10=0x12`）、`FUN_6f043670` 重插 `amount=120.0f`（`0x42F00000`），
    ///       `tier_remaining_016=Some(chain.base_014)`；
    ///     - 非周期支（EM4a）：调 `FUN_6f0434f0` 清 `[+0xc]/[+8]/[+0x10]&=~6`、置
    ///       node `0x10000`、owner 净 −1、**零触 `word[+0x16]` 与 bit4** ⇒ 终态
    ///       `word[+0x16]==0`（`tier_remaining_016=Some(0)`，旧 TIMER-W4 `None` 占位
    ///       退役）；
    ///   - 臂B（`==0 ∧ mod≥0`）：末层延展子节点 `amount=max(mod, 1e-4f)`，旧节点
    ///     离队→free，`tier_remaining_016=Some(0)`。
    /// - 非 armed（`bit4=0`）：跳过 `0x6f043bcb` 直入 `0x6f043c20` 分发面——
    ///   - 臂C（周期且 `base_014≠0`）：`word[+0x16]←word[+0x14]`＋bit4 回置＋重插
    ///     `due=soft_add(due, 120.0)`，`tier_remaining_016=Some(chain.base_014)`；
    ///   - 非周期（延展后实 fire 或非分层臂D `bit4=0`）：`0x6f043bcb` 未执行且
    ///     `FUN_6f0434f0` 零触 `word[+0x16]` ⇒ `tier_remaining_016=None`（零写）；
    /// - 泛形（`tier=None`，非分层）：`word[+0x16]` 全程零触（`tier_remaining_016=None`），
    ///   周期重臂 `due=soft_add(due, period)`，单发入自由链。
    fn fire_one(&mut self, node: TimerNode, epoch_044: u32) -> (FireReport, Option<TimerNode>) {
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
                    epoch_044,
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
                    // 臂A（层间翻转）：泛形重臂（due=堆钟+120）＋相位同步。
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
                            epoch_044,
                            tier_flip: true,
                            tier_extend_child: false,
                            tier_remaining_016: Some(remaining),
                        },
                        Some(n),
                    );
                }
                // 分层臂D（TIMER-EV4 G2 / H1 / EM4a·EM4b 位钉）：入口 0x6f043bcb
                // 已将 word[+0x16] 减至 0；mod<0 经 0x6f043be4 jb 直达 0x6f043c20
                // 分发面（零延展）。
                if chain.mod_018 < 0.0 {
                    if node_is_periodic(&node) {
                        // EM4b 臂D 周期终态：0x6f043c5b word[+0x16]←word[+0x14]、
                        // bit4 回置（ext+0x10=0x12）、FUN_6f043670 重插 amount=120.0f。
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
                                epoch_044,
                                tier_flip: false,
                                tier_extend_child: false,
                                tier_remaining_016: Some(chain.base_014),
                            },
                            Some(n),
                        );
                    }
                    // EM4a 臂D 非周期终态：FUN_6f0434f0 清 [+0xc]/[+8]/[+0x10]&=~6、
                    // 置 node 离队旗、owner 净 −1、零触 word[+0x16] 与 bit4 ⇒ 终态=0。
                    self.free_list_count += 1;
                    return (
                        FireReport {
                            callback: Some(node.callback),
                            rearmed: false,
                            freed_to_freelist: true,
                            seq,
                            due,
                            epoch_044,
                            tier_flip: false,
                            tier_extend_child: false,
                            tier_remaining_016: Some(0),
                        },
                        None,
                    );
                }
                // 臂B（末层延展）：mod≥0 → amount=max(mod, eps=1e-4f)，重插 child
                // （armed_bit4=false）＋旧节点撤（0x10000）→free。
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
                        epoch_044,
                        tier_flip: true,
                        tier_extend_child: true,
                        tier_remaining_016: Some(0),
                    },
                    Some(child),
                );
            }
            // bit4==0（延展后实 fire 或非分层 bit4=0）：跳过 0x6f043bcb，直入 0x6f043c20。
            if node_is_periodic(&node) && chain.base_014 != 0 {
                // 臂C（周期重装）：word[+0x16]←word[+0x14]＋bit4＋重插 due=堆钟+120。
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
                        epoch_044,
                        tier_flip: false,
                        tier_extend_child: false,
                        tier_remaining_016: Some(chain.base_014),
                    },
                    Some(n),
                );
            }
            if !node_is_periodic(&node) {
                // 非周期实 fire（含非分层 bit4=0）：0x6f043bcb 未执行且 FUN_6f0434f0
                // 零触 word[+0x16] ⇒ tier_remaining_016=None（保持原值零写）。
                self.free_list_count += 1;
                return (
                    FireReport {
                        callback: Some(node.callback),
                        rearmed: false,
                        freed_to_freelist: true,
                        seq,
                        due,
                        epoch_044,
                        tier_flip: false,
                        tier_extend_child: false,
                        tier_remaining_016: None,
                    },
                    None,
                );
            }
            // bit4==0 且 base_014==0 的非分层周期节点：落入下方泛形周期臂（word16 零触）。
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
                    epoch_044,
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
                    epoch_044,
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
    /// 供给包装对位（TIMER-EV2 ①＋TIMER-W4 F3/F4＋TIMER-EV4 G1/E1）：引擎
    /// `FUN_6f036e70` 的 `dt` 为调用方显式参，`[堆+0x48]` 为固定 300.0f 纪元回绕
    /// 周期（CRT `0x6f001bf0`→`[0x6fbb8268]`→`FUN_6f02c790` 初装；四微壳
    /// `0x6f036da0..dd0` 全 DLL `.reloc` 六通道全零＝死模板定性）。
    /// **产品「dt=值源刷新差分」＝产品供给规则确认非引擎算子**：有上次读数
    /// 则 `dt=src_048−prev`，首步对齐 `dt=src_048−now_040`。显式 `dt` 走
    /// [`Self::step_family_with_dt`]（EM2/T6 对拍入口）。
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

    /// 族步进·**收割窗执行形**（GAME-TICK-W R226＋AI-REDRESS-W R224 移交消化
    /// ——候选 A＝引擎真值形）：与 [`Self::step_family_with_dt`] 同一步进核，
    /// 唯一差异＝**每弹即调 `exec`**（族1 handler 在收割循环内执行——
    /// TIMER-EV2 ②「收割体在 fire 体回调内即时重装填——同收割可重弹」：
    /// handler 重排/新订节点即时入堆，被同支重基平移（推进支）或同收割重弹
    /// （due≤阈值）。R224 根源裁决＝W3「收集先于执行」建模分歧使 handler 窗
    /// 重排节点逃逸重基平移＝下一 tick 永不到期）。`exec` 签名交还
    /// `&mut TimerDomain`＝回调内可订堆（执行域经活域换入/换出承载 VM 面）；
    /// per-fire 堆钟等位（emu E3「fire 窗堆钟=被弹节点 due」）由回调方承载。
    pub fn step_family_with_exec(
        &mut self,
        family: usize,
        paused_bit_04c: bool,
        src_048: f32,
        dt: f32,
        exec: &mut dyn FnMut(&mut TimerDomain, &FireReport),
    ) -> FamilyStepReport {
        self.step_family_impl(family, paused_bit_04c, src_048, dt, exec)
    }

    /// 族步进核＝`FUN_6f036e70(ecx=&dt, edx=族)` 全形（E-0231 增补
    /// （TIMER-ELAPSED-EV）② T6 ＋ TIMER-EV2 ② ＋ **TIMER-EV4 G1 / EM2 300s 纪元
    /// 回绕两段收割夹重基全序闭合**；四族 `0x6f036e70/6f10/6fb0/7050` 100% 同构）：
    ///
    /// - 暂停门 `byte[族+0x4c]&1` → `eax=1` **零步进零 fire 且 `+0x40` 不写**
    ///   （`0x6f036e79` jne 直跳尾；emu T6a）；
    /// - `cand = soft_add([族+0x40], dt)`（`0x6f0529d0` 软浮点加核）；
    /// - `src_048 <= cand` → **推进支（跨纪元全序六步）**：
    ///   1. `carry = soft_sub(cand, src_048)`＋ε 门 `[0x6fb59470]`（`WALKER_TOL_BITS`
    ///      `= 0x3556bf95 ≈ 8e-7`），`carry_abs < ε` 冲 `+0.0f`（`[0x6fbb81d4]`，EM2c）；
    ///   2. `[族+0x40] ← src_048`（`0x6f036ee7`）；
    ///   3. **收割①** `collect_and_fire(family, src_048)`（`0x6f036eea`，旧纪元 `due ≤ src_048`）；
    ///   4. **重基** [`Self::rebase_family`]（`0x6f036ef1`，剩余节点 `due ← soft_sub(due, src_048)`
    ///      ＋ `[族+0x44]++` 纪元跨越计数）；
    ///   5. `[族+0x40] ← carry`（`0x6f036efb`，新纪元局部余差）；
    ///   6. **收割②** `collect_and_fire(family, carry)`（`0x6f036efe`，新纪元平移域 `due ≤ carry`，
    ///      合并两趟 `fired`；周期 `≤ dt` 节点可同帧跨纪元双发——EM2a 位级）；
    /// - `src_048 > cand` → **空转支**：`[族+0x40] ← cand`，单趟 `collect_and_fire(family, cand)`
    ///   （`0x6f036efe` 恰 1 次，EM2b / T6b）。
    pub fn step_family_with_dt(
        &mut self,
        family: usize,
        paused_bit_04c: bool,
        src_048: f32,
        dt: f32,
    ) -> FamilyStepReport {
        let mut no_exec: &mut dyn FnMut(&mut TimerDomain, &FireReport) = &mut |_, _| {};
        self.step_family_impl(family, paused_bit_04c, src_048, dt, &mut no_exec)
    }

    /// 步进核本体（[`Self::step_family_with_dt`] 与 [`Self::step_family_with_exec`]
    /// 单一源；`exec`＝每弹收割窗回调——[`Self::step_family_with_exec`] 文档）。
    fn step_family_impl(
        &mut self,
        family: usize,
        paused_bit_04c: bool,
        src_048: f32,
        dt: f32,
        exec: &mut dyn FnMut(&mut TimerDomain, &FireReport),
    ) -> FamilyStepReport {
        if paused_bit_04c {
            return FamilyStepReport {
                fired: Vec::new(),
                pair_6f035100_calls: 0,
                pair_6f034f90_calls: 0,
            };
        }
        let cand = soft_add(self.families[family].now_040, dt);
        let (fired, pair_1, pair_2) = if src_048 <= cand {
            // ① 推进支余差与 ε 冲零门（0x6f036ec0..ee2，comiss/cmova [0x6fbb81d4]）。
            let mut carry = soft_sub(cand, src_048);
            let carry_abs = f32::from_bits(soft_sub(carry, 0.0).to_bits() & 0x7fff_ffff);
            if f32::from_bits(WALKER_TOL_BITS) > carry_abs {
                carry = 0.0; // [0x6fbb81d4]=+0.0f
            }
            // ② [族+0x40] ← 值源（0x6f036ee7）。
            self.families[family].now_040 = src_048;
            // ③ 收割①（0x6f036eea，旧纪元 due <= 值源）。
            let mut fired = self.collect_and_fire_exec(family, src_048, exec);
            // ④ 重基（0x6f036ef1：剩余节点 due -= 值源 ＋ 纪元跨越计数 +1）。
            self.rebase_family(family, src_048);
            // ⑤ [族+0x40] ← carry（0x6f036efb，新纪元余差）。
            self.families[family].now_040 = carry;
            // ⑥ 收割②（0x6f036efe，新纪元平移域 due <= carry；合并两趟 fired）。
            fired.extend(self.collect_and_fire_exec(family, carry, exec));
            (fired, 2, 1)
        } else {
            // 空转支：尾推 cand（0x6f036efb 同站）；单收割基=cand（0x6f036efe 恰 1 次）。
            self.families[family].now_040 = cand;
            let fired = self.collect_and_fire_exec(family, cand, exec);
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
    /// 推进支收割①值源／收割② carry／空转支 cand——`step_family_with_dt` 传参），
    /// 出环门 `comiss 快照,due; jb 出`＝due>快照退；每弹即时 [`Self::fire_one`]
    /// ＋**收割窗回调 `exec`**（候选 A＝引擎形：TIMER-EV2 ②「收割体在 fire 体
    /// 回调内即时重装填——同收割可重弹」——handler 重排节点即时入堆、可被本
    /// 收割再弹／被同支重基平移）＋重臂/延展节点重装填（可被本收割再弹——引擎
    /// 同形）；收尾快照恢复＋尾写由步进核既有形承载。fire 序=堆序沿守；
    /// 平局=序号（[`Self::insert`] `FUN_6f032650` 同形）。
    fn collect_and_fire_exec(
        &mut self,
        family: usize,
        threshold: f32,
        exec: &mut dyn FnMut(&mut TimerDomain, &FireReport),
    ) -> Vec<FireReport> {
        let epoch_044 = self.families[family].tick_count_044;
        let mut fired = Vec::new();
        loop {
            let top_due = self.families[family].heap.first().map(|n| n.due_04);
            let Some(top_due) = top_due else { break };
            if top_due > threshold {
                break;
            }
            let node = Self::heap_pop(&mut self.families[family].heap).expect("首元素恒在");
            let (report, rearm) = self.fire_one(node, epoch_044);
            // 收割窗回调（候选 A）：fire 体回调形状（事实J「使能门→回调形状→
            // 周期位」——回调先于重臂装填＝引擎序）。
            exec(self, &report);
            if let Some(n) = rearm {
                self.insert(family, n);
            }
            fired.push(report);
        }
        fired
    }

    /// 重基体 `FUN_6f034f90` 全形（TIMER-EV3 ③ EM2 ＋ **TIMER-EV4 G1 / EM2 主链
    /// 正式挂接**）：对堆内全部剩余节点执行 `node.due_04 = soft_sub(node.due_04,
    /// value_src)`（纯标量平移不触堆序、`count` 不变），并伴生 `[堆+0x44]++`
    /// （纪元跨越计数递增）。返回平移节点数。
    ///
    /// 本面现由 [`Self::step_family_with_dt`] 推进支在收割①与收割②之间直接调用
    /// （`0x6f036ef1` 站），同时保留 `pub` 供独立对拍与宿主显式调用。
    pub fn rebase_family(&mut self, family: usize, value_src: f32) -> usize {
        let heap = &mut self.families[family].heap;
        for node in heap.iter_mut() {
            node.due_04 = soft_sub(node.due_04, value_src);
        }
        self.families[family].tick_count_044 += 1;
        heap.len()
    }

    /// 堆级弹环（E-0231 增补（WSIM-EV4）§WS13 族1 堆级释放形——重建冲刷
    /// `FUN_6f035f30` 第五趟：族1 两队**不走查壳**（0x6f0325c0 零调用），堆
    /// 对象销毁前以自身钟 `[堆+0x40]` 跑弹环 `FUN_6f035100`）。收割核与
    /// [`Self::collect_and_fire_exec`] 同源（进入快照=自身钟；重臂节点重插
    /// 同主链形——`due'=due+period>钟` 出环收敛）；无步进无重基。
    pub fn ring_drain_at_local_clock(&mut self, family: usize) -> Vec<FireReport> {
        let clock = self.families[family].now_040;
        self.collect_and_fire_exec(family, clock, &mut |_, _| {})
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
/// 引擎侧序号源未证）。`extended_channel`＝注册通道选择（TIMER-EV2 ⑥④＋
/// TIMER-EV4 H2 / G4）：`true`＝Extended 通道（`TimerStart→FUN_6f0430d0`——
/// `due` 算子 `soft_add` ＋ **分层臂装填**：`w = (soft_f32_to_i32(timeout) / 120)
/// as u16`〔`0x6f043126 idiv 120 → 0x6f043133` 16 位截断 → `0x6f04313f movzx`
/// → `0x6f043150 cmp ecx,1; jb`〕，`w != 0`→tier 装填〔`base=rem=w`、
/// `mod=soft_fmod(timeout,120.0)`、`due=soft_add(now,120.0)`、`period=120.0`、
/// `armed_bit4=true`；EM3c 负超时 `-130.0` 得 `w=0xFFFF`、`mod=0xC1200005`〕；
/// `w == 0`→`due=soft_add(now,timeout)`）；`false`＝触发器通道
/// （`TriggerRegisterTimerEvent→FUN_6f25cce0`——沿旧 `now+timeout`，`tier=None`）。
pub fn timer_start_e0231(
    now: f32,
    timeout: f32,
    periodic: bool,
    seq: u32,
    already_initialized: bool,
    extended_channel: bool,
) -> TimerStartFace {
    let tier = extended_channel
        .then(|| (soft_f32_to_i32(timeout) / 120) as u16)
        .filter(|&w| w != 0)
        .map(|w| TimerTierChain {
            base_014: w,
            remaining_016: w,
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
