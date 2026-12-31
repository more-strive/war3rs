//! tick 消费方宿主接口（`WorldTickHost`）。

use super::*;

/// tick 消费方宿主接口（TickConsumer；沿 ClockHost/SessionHost 命名惯例，
/// 与他窗 runtime_host 的零语义 `TickConsumer` 集成接缝不同名不同层——
/// 适配请求见台账轮次 5）。
///
/// 时钟侧/会话站侧未证体=转发钩（默认空/常值，语义不猜）；消费面钩=
/// Closed 项的接线点。Pending 项（世界模拟本体/JASS tick 执行）**不在本
/// trait**——见 `world_events` 登记档。
#[allow(unused_variables)]
pub trait WorldTickHost {
    // ── 时钟侧外域（ClockHost 转发） ────────────────────────────────
    /// FUN_6f30ade0(env,0)：泵首记录链走查。
    fn record_walk(&mut self) {}
    /// 本槽对局结果（终局冲刷门输入；默认 0=门恒关）。
    fn slot_result(&mut self) -> i32 {
        0
    }
    /// FUN_6f310f20 一步：记录链推进并发放缓冲信用（ms）；None=无记录可补
    /// （缓冲枯竭=实际冻结通路）。**信用语义已闭环**（E-0231 事实H）：信用=
    /// 命令泵 FUN_6f3086a0 消费字节数，写入站=FUN_6f310c80
    /// `[slot×0x304+0x284]+=consumed`；供给侧三路（回放/文件流、
    /// NetGameLoadSource、活网消息带）——产品面=`netcmd::CommandRecordChain::
    /// command_chain_step`（钩位对合，槽 0 信用即本缓冲）。
    fn command_chain_step(&mut self) -> Option<i32> {
        None
    }
    /// FUN_6f312490 提供者泵（F4 定谳；体已录 raw e0231j）。
    fn provider_pump(&mut self) {}
    /// FUN_6f312a40 分块出站冲刷（F4 定谳）。
    fn outbound_flush(&mut self) {}
    /// FUN_6f2877b0/7c0 速率因子（默认 1）。
    fn rate_factor(&mut self) -> i32 {
        1
    }
    /// DAT_6fbe56e0 GameTick float 载荷（运行期全局，映像零；只读面）。
    fn game_tick_payload(&self) -> f32 {
        0.0
    }
    /// FUN_6f154d30 墙钟（看门狗用；每趟至多两读）。
    fn now_wall(&mut self) -> u32 {
        0
    }
    // ── 会话站侧外域（SessionHost 转发） ────────────────────────────
    /// FUN_6f30c230(who)!=0：发起者可暂停判定。
    fn can_pause(&mut self, who: u8) -> bool {
        false
    }
    /// 暂停计数 +1（暂停站 count 支）。
    fn bump_pause_counter(&mut self, who: u8) {}
    /// FUN_6f306e60 网槽字节。
    fn net_slot(&mut self, a: u8, b: u32) -> u8 {
        0
    }
    /// FUN_6f3121c0 状态 3 站前置体。
    fn state3_prelude(&mut self) {}
    /// 存档暂停站尾清理。
    fn clear_pending_arrays(&mut self) {}
    /// CNetEventSaveComplete（键 0x40090096）派发。
    fn dispatch_save_complete(&mut self, slot: i32, param: u32, resumed: i32) {}
    /// SetGameState 拒绝支日志（FUN_6f3129f0）。
    fn reject_log(&mut self, from: i32, to: i32) {}
    /// 回调非 kind==1 支。
    fn event_else(&mut self) {}
    /// 复位站尾 FUN_6f30c9d0(0)。
    fn reset_tail(&mut self) {}
    // ── 消费面（Closed 项接线点） ───────────────────────────────────
    /// GameTick 下游命令泵链（FUN_6f3098d0→FUN_6f310c80→FUN_6f3086a0；
    /// 记录级语义=netcmd 域，宿主按需接 parse/处置）。
    fn command_pump(&mut self, event: ClockEvent) {}
    /// HUD 快照刷新通知（宿主契约：每 drive 一发；原版=渲染分链独立，
    /// 接线归集成窗）。
    fn hud_refresh(&mut self, cause: HudRefreshCause) {}
    /// Notify the GameReady (0x4009007f) subscriber after the session station.
    /// A successful callback returns true once its Glue exit is complete and
    /// the three tick handlers may be installed (E-0342 B1).
    fn on_game_ready(&mut self, pump_slot: u8) -> bool {
        false
    }
    /// Route accepted 0x11 movement orders to the unit walk provider.
    fn use_unit_walk_for_point_orders(&self) -> bool {
        false
    }
    // ── 下游消费者门读数（E-0231 事实G；引擎外域读数显式供给，默认关） ──
    /// CGameUI getter 门（FUN_6f34f3a0；两 idle handler 头段）。默认 false
    /// =无 CGameUI → idle 下游不消费。
    fn cgameui_present(&mut self) -> bool {
        false
    }
    /// IdleTick 二跳门 `FUN_6f175cf0()==1` 读数（体未开=沿留 4）。
    fn idle_second_hop_armed(&mut self) -> bool {
        false
    }
    /// `[CGameUI+0x258]==0` 读数（AsyncIdle 到期批处理门之一）。
    fn cgameui_258_zero(&mut self) -> bool {
        false
    }
    /// `[DAT_6fbb82bc+0x3c]==0` 读数（到期批处理门之二；管理器单例域）。
    /// **零开极性**（E-0342 C2/D3/E1）：原版 `[mgr+0x3c]==0` 为门开；本 bool
    /// 参数是「读数为 0」谓词——`true`=门开放行批处理，`false`=门关（默认关）。
    fn timer_batch_gate_3c(&mut self) -> bool {
        false
    }
    /// `[DAT_6fbb82bc+0x38]==0` 读数（GameTick 定时器步进门 FUN_6f02efc0）。
    /// **零开极性**（E-0342 C2/D3/E1）：原版 `[mgr+0x38]==0` 为门开；本 bool
    /// 参数是「读数为 0」谓词——`true`=门开放行四步，`false`=门关（默认关）。
    /// 与 `timer_batch_gate_3c` 独立（GameTick 主定时器与 AsyncIdle 批处理各门）。
    fn timer_gate_38(&mut self) -> bool {
        false
    }
    /// `[game+0x28]` word 读数（FUN_6f36ffb0 3s 周期回调实参；域语义未开）。
    fn game_word_028(&mut self) -> u16 {
        0
    }
    // ── 观察者→站分发体读数（E-0231 事实L；ae 轮定谳三体语义在档，
    //    引擎外域读数显式供给，默认=缺席位形） ─────────────────────────
    /// `FUN_6f249330()` 门读数（`selected`=FUN_6f1c3330 已选的槽——发送者
    /// 或观战者；默认 0）。
    fn observer_gate_2a8(&mut self, selected: u8) -> i32 {
        let _ = selected;
        0
    }
    /// `FUN_6f30df40()` 观察槽发起者字节 [slot+0x2dd]（ae 轮定谳；默认
    /// -1=无发起者在档——暂停支放行位形）。
    fn observer_pauser_02dd(&mut self) -> i8 {
        -1
    }
    /// `FUN_6f30e060()` 速率档门 tier≤2（ae 轮定谳；默认 true=放行）。
    fn observer_rate_tier_gate(&mut self) -> bool {
        true
    }
    /// `[CGameUI+0x260]` 当前值（外层门恢复侧；默认 0=已恢复态）。
    fn cgameui_0260(&mut self) -> i32 {
        0
    }
    /// `[CGameUI+0x3bc]!=0`（小地图对象在场；默认 false）。
    fn cgameui_minimap_present(&mut self) -> bool {
        false
    }
    /// `[CGameUI+0x228]!=0`（尾体 FUN_6f3b2760 门；默认 false）。
    fn cgameui_tail_228(&mut self) -> bool {
        false
    }
    // ── 定时器管理器域读数（事实J 四步体：[timer+0x4c]&1 暂停位与 +0x48
    //    每步刷新值源——读数显式供给，默认=不暂停+0.0〔空转零 fire〕） ──
    /// `[timer+0x4c]&1` 暂停位（四步步进体门）。
    fn timer_pause_bit_04c(&mut self) -> bool {
        false
    }
    /// 产品形状定时器域的 `src_048` 供给读数（`TimerDomain::step_family`
    /// 值源参数；单位=秒域 float——与 GameTick 载荷 |ms|×0.001 同单位族）。
    /// **E-0342 增补 E1/E2 校正**：原版 `0x6fbb81d4`=0.0f、`0x6fb593bc`=0.1f、
    /// `0x6fbb82d4`=299.0f 皆只读常量；`[族+0x48]` 是 ctor 周期阈值
    /// （`0x6fbb8268`=300.0f 初装），`[族+0x40]` 是按调用方 delta 累加的
    /// 累加器（主路径 delta=0.1f 常量、AsyncIdle 批处理按 299.0f 分块），
    /// 无隐藏全局可变钟。本钩为显式输入；不得因 0x1c 到达顺势打开诊断
    /// `--timer-clock` 或造隐式墙钟。
    fn timer_refresh_048(&mut self) -> f32 {
        0.0
    }
    /// Cumulative time supplied to the GameTick timer consumer.
    fn timer_game_tick_now(&mut self, _game_ms: i32) -> f32 {
        self.timer_refresh_048()
    }
    /// **运动到期批处理**（E-0250 事实H/L：FUN_6f02eef0=AsyncIdle 下游，
    /// 批处理门 `[CGameUI+0x258]==0 ∧ [DAT_6fbb82bc+0x3c]==0` 开时以帧
    /// 增量秒驱动单位运动队列）。默认空=无运动运行时（消费方=
    /// world_entry 桥接 unit_commands 域）。
    fn motion_due_batch(&mut self, seconds: f32) {
        let _ = seconds;
    }
    /// E-0267 行走推进的可选区域检测供给。世界入口在同一运动站采集位置并回传报告。
    fn region_position_tracking(
        &mut self,
    ) -> Option<crate::script_runtime::tick_exec::RegionPositionTracking<'_>> {
        None
    }
    /// **执行域车道**：GameTick 子步的真实脚本执行（E-0231 事实G/J/K——
    /// 门已由 [`Self::timer_gate_38`] 单一读过，本钩只在门开后被调）。
    /// 在场（`Some`）=定时器管理器域由执行域**单一推进**（DAT_6fbb82bc
    /// 单例纪律），本运行时形状域不步进；`None`=无车道，回落既有形状面。
    /// `paused`/`now`=与形状车道同一读数（[`Self::timer_pause_bit_04c`]/
    /// [`Self::timer_refresh_048`] 的既有供给）。
    fn script_game_tick(&mut self, paused: bool, now: f32) -> Option<ScriptTickSummary> {
        let _ = (paused, now);
        None
    }
    // ── Save 观察者臂读数（FUN_6f251820；e0231ad+ae 定谳，默认=臂不动作/
    //    对象在位位形） ──────────────────────────────────────────────
    /// `FUN_6f30e090()` 可存档门（默认 false=臂不动作；公式在档
    /// [slot+0x2e0]==0∧tag∈{POOL,NONE}∨发起者[+0x3c]==0——域外成分多）。
    fn save_arm_gate(&mut self) -> bool {
        false
    }
    /// `DAT_6fbe4238!=0` game 单例在（默认 true——链上下文 game 恒安置）。
    fn game_singleton_present(&mut self) -> bool {
        true
    }
    /// `FUN_6f1c3200()!=0` game+0x1c 惰建在（默认 true）。
    fn game_001c_present(&mut self) -> bool {
        true
    }
    /// `FUN_6f30e9a0()` 在局门 [env+0x610]==1（默认 false → 0x104 面走）。
    fn in_game_mode_0610(&mut self) -> bool {
        false
    }
    /// `FUN_6f1c3330(sender)!=0` 发送者槽记录选择成功（默认 true）。
    fn sender_record_ok(&mut self, _sender: u8) -> bool {
        true
    }
}
