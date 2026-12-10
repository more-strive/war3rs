//! 持久 VM 会话、GameTick 定时器泵和组回调执行。

use std::collections::BTreeMap;

use crate::script_runtime::boot::{CompiledProgram, BOOT_OP_LIMIT};
use crate::script_runtime::stream_vm::{StreamVm, StringHeap, VarCell, VmError, VmSession};
use crate::script_runtime::trigger_events::{DispatchOutcome, KEY_TIMER_EVENT};
use crate::tick_consumers::{ExpiredTimerRegistration, FireReport, TimerDomain, EPOCH_WRAP_PERIOD};
use crate::world_runtime::world_sim_sub::prmaps_patrol::DispatchReport;

use super::{
    CtxSlot3, FireTarget, ForgroupMemberRun, TickExecCore, TriggerJournalOp, PLAYER_HANDLE_BASE,
};

// ===== 族2/3/4 派发执行位（GAME-TICK-W R226 接线；WS3_FIRE_CHAIN=接线蓝图） =====

/// 族2/3/4 派发形状（E-0231 增补（WSIM-EV）§WS3 全链表 fire 臂）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilyDispatchShape {
    /// 族2（Relation main）/族3（Behavior main）：`vt+0x48`（槽18）虚调——
    /// 实现者恰两类（WS2＋WS8 定谳）：`CBhPoBehavior` slot18=`0x6f102770`＝
    /// **ret 4 空桩**（引擎真值＝零可观察效应）／`CBhPoProjectile` slot18=
    /// `FUN_6f120440`＝唯一真体——产品转录单源=
    /// `world_runtime::motion_dispatch::vt48_dispatch`（E-0250 域），comp 队列
    /// 状态在 motion chain（本执行域无 comp 状态）⇒ 执行位=**委托登记**
    /// （本域零 vt48 执行、零伪造——单源纪律；world_sim_sub 模块头同注）。
    VtSlot48,
    /// 族4（PrMaps Optimizer）：fire 体 `FUN_6f0371e0` **直调** `FUN_6f0fa680`
    /// （tile id 变更旗位图分发器；WS8 全形＝代计数回绕守卫→组环×位图→
    /// 逐置位位巡检→走查后位图清零＝一次性变更旗）——真执行已接线=
    /// `PrMapsPatrol::dispatch_dirty_tiles`（[`TickExecCore::prmaps_patrol`]；
    /// 变更旗置位=宿主/测试显式输入面 `prmaps_mark_dirty_tile`，E-0267 注册
    /// 侧写方沿留）。
    DirectPatrol,
}

/// 族2/3/4 派发执行位（WS3_FIRE_CHAIN walk/步进/fire 有序表×WS10 主队身份
/// const join——零复制）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FamilyDispatchLane {
    /// 族壳（走查壳；GameTick 门体 `FUN_6f02efc0` 族序=族1→族2→族3→族4）。
    pub walk_shell: u32,
    /// 步进体（四族步进核 100% 同构——TIMER-EV4 G1）。
    pub step_body: u32,
    /// fire 体。
    pub fire_body: u32,
    /// 队列名（WS10 全景行直引）。
    pub queue_name: &'static str,
    /// 队列槽/偏移（族2/3/4 相对 `[0x6fbc5fb0]`）。
    pub queue_offset: u32,
    /// 派发形状。
    pub shape: FamilyDispatchShape,
}

/// 族序（0 基：0=族1）→派发执行位（族1=分立 DispatchStation/target 执行面
/// ＝None；族2/3/4 有值）。单源 join：walk/步进/fire=`WS3_FIRE_CHAIN[family]`、
/// 队列身份=`WS10_QUEUE_WALK_HOSTS[WS10_MAIN_QUEUE_ROW_BY_FAMILY[family]]`。
pub fn family_dispatch_lane(family: usize) -> Option<FamilyDispatchLane> {
    let row = *crate::tick_consumers::WS10_MAIN_QUEUE_ROW_BY_FAMILY.get(family)?;
    if family == 0 {
        // 族1=分发站执行面（execute_family1_fire）——执行位不在本表。
        return None;
    }
    let (walk_shell, step_body, fire_body) = crate::tick_consumers::WS3_FIRE_CHAIN[family];
    let (queue_name, queue_offset, _) = crate::tick_consumers::WS10_QUEUE_WALK_HOSTS[row];
    let shape = if family == 3 {
        FamilyDispatchShape::DirectPatrol
    } else {
        FamilyDispatchShape::VtSlot48
    };
    Some(FamilyDispatchLane {
        walk_shell,
        step_body,
        fire_body,
        queue_name,
        queue_offset,
        shape,
    })
}

/// 一次族 fire 的执行记录（分发站→点火→动作帧栈执行全链可观察面）。
#[derive(Debug, Clone, PartialEq)]
pub struct FireExecRecord {
    /// 所属族（0=族1 JASS 面＝外部指针槽队列；2/3/4 数值=Relation main/
    /// Behavior main/PrMaps Optimizer 非 JASS 面——WS3 勘误定名，E-0231
    /// 增补（WSIM-EV）§WS3）。
    pub family: u8,
    /// 到期节点序号。
    pub seq: u32,
    /// 到期时刻（秒域）。
    pub due: f32,
    /// 周期重臂（族1 周期位——FUN_6f036450 形状）。
    pub rearmed: bool,
    /// 订阅目标（None=裸节点〔宿主直注形状面〕——无执行）。
    pub target: Option<FireTarget>,
    /// 触发器通路的分发站结果（目标=触发器才有值）。
    pub dispatch: Option<DispatchOutcome>,
    /// 动作执行记录（进入字→退出；M④ 引擎形：返回值不收集/无条件续跑）。
    pub action_runs: Vec<(
        u32,
        Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    )>,
    /// 派发执行位（族2/3/4 接线面——GAME-TICK-W R226；族1=None＝分立
    /// DispatchStation/target 执行面）。
    pub lane: Option<FamilyDispatchLane>,
    /// 族4 变更旗位图分发执行结果（仅族4 成功时有值；None＋
    /// [`TriggerJournalOp::Family4PatrolRejected`] 边＝转录核结构化拒——
    /// 位图保持＝该批未消费）。
    pub patrol: Option<DispatchReport>,
}

/// 一次 GameTick 子步泵报告。
#[derive(Debug, Clone, PartialEq)]
pub struct TickExecReport {
    /// FUN_6f02efc0 门读数（false=[DAT_6fbb82bc+0x38]!=0 拦截——零步进）。
    pub gate_open: bool,
    /// 四族 fire 序（族序/到期序）。
    pub fires: Vec<FireExecRecord>,
}

/// GameTick 执行域（core=桥+四域状态；globals/strings=跨泵持久的 VM 会话域
/// ——Instance +0x285c 全局表/运行期串堆同位）。
pub struct TickExecDomain {
    /// 桥+四域状态（fire 期间被会话借用）。
    pub core: TickExecCore,
    pub(super) globals: BTreeMap<String, VarCell>,
    pub(super) strings: StringHeap,
    /// AI 线程驱动（E-0330 Q2.3 直跑部分；调用点＝[`Self::run_named_full`] 尾与
    /// [`Self::on_game_tick`] 尾）。
    pub ai_drive: crate::world_runtime::ai::drive::AiThreadDrive,
}

impl Default for TickExecDomain {
    fn default() -> Self {
        Self::new()
    }
}

impl TickExecDomain {
    pub fn new() -> Self {
        TickExecDomain {
            core: TickExecCore::new(),
            globals: BTreeMap::new(),
            strings: StringHeap::new(),
            ai_drive: crate::world_runtime::ai::drive::AiThreadDrive::new(),
        }
    }

    /// AI 线程驱动一步（宿主 run／帧泵尾调用点；宿主亦可显式再调）：为在册启动
    /// 请求装三文件单元并首跑待跑的 `"main"` 线程。AI 单元运行窗内桥读该单元的
    /// 字面量串表，返回后恢复宿主表。
    pub fn drive_ai_threads(&mut self) -> crate::world_runtime::ai::drive::DriveReport {
        let host_literals = std::mem::take(&mut self.core.literal_strings);
        let report = self.ai_drive.drive(&mut self.core);
        self.core.set_literal_strings(&host_literals);
        report
    }

    /// `0xd01bf` 线程定时事件显式入口（`CAiThread::OnTimer@0x6f8924a0`；A12 暂停门）。
    pub fn ai_thread_timer(
        &mut self,
        slot: i32,
        thread_idx: usize,
    ) -> crate::script_runtime::ai_natives::entry::ThreadTimerAction {
        let host_literals = std::mem::take(&mut self.core.literal_strings);
        let action = self.ai_drive.thread_timer(&mut self.core, slot, thread_idx);
        self.core.set_literal_strings(&host_literals);
        action
    }

    /// 世界活跃门写面（`CAiThread::OnTimer@0x6f8924a0` 首门——宿主在世界
    /// 建成后置真；世界未建时线程定时事件零执行零重排，T07）。
    pub fn set_ai_world_active(&mut self, active: bool) {
        self.core.set_ai_world_active(active);
    }

    /// 全局变量读面（〈init〉产物对账：PLAYER_COLOR_RED 等常量带；未初始化
    /// 单元照原样透出——调用方按 `initialized` 判）。
    pub fn global(&self, name: &str) -> Option<&VarCell> {
        self.globals.get(name)
    }

    /// 串 id→文本（增补V 消费面）：字面量域=编译器 symref 侧表（intern 表
    /// =字面量串表同体——增补R；[`StreamVm`] 私有 `string_text` 同形公共化，
    /// symtab 由调用方〔编译产物〕供给）；运行期域=会话串堆。引擎侧
    /// SetMapName 存 FUN_6f1fba20 解析后节点（TRIGSTR→wts 表）——解析链
    /// 归 mapload 窗，本面=产品消费侧文本解析。
    pub fn string_text(&self, symtab: &[String], id: i32) -> Option<String> {
        if id >= crate::script_runtime::stream_vm::RUNTIME_STRING_BASE {
            self.strings.get(id).map(str::to_string)
        } else {
            symtab.get(id as usize).cloned()
        }
    }

    /// 会话形态按名运行（宿主推进面——`<init>`/config/main/arming 函数；
    /// 与泵共用会话域〔全局表/串堆/桥〕——take/restore 分域保持跨泵持久）。
    pub fn run_named(
        &mut self,
        program: &CompiledProgram<'_>,
        name: &str,
    ) -> crate::script_runtime::boot::RunOutcome {
        self.run_named_full(program, name, false, BOOT_OP_LIMIT)
    }

    /// 按名运行全参形（run_init/op_limit 参数化——`config` 走 run_init=true
    /// 引擎形：〈init〉链先行各 [`BOOT_OP_LIMIT`]，E-0211 J3 FUN_6f1e99f0）。
    pub fn run_named_full(
        &mut self,
        program: &CompiledProgram<'_>,
        name: &str,
        run_init: bool,
        op_limit: u32,
    ) -> crate::script_runtime::boot::RunOutcome {
        // 桥内串 id 解析面：字面量 symtab 快照接线（E-0278m 消费——
        // 引擎 native 自读 VM 串域的产品对应面）。
        self.core.set_literal_strings(program.symbol_names);
        let mut session = VmSession {
            globals: std::mem::take(&mut self.globals),
            strings: std::mem::take(&mut self.strings),
            bridge: Some(&mut self.core),
        };
        let out = crate::script_runtime::boot::run_named_in(
            program,
            name,
            run_init,
            op_limit,
            &mut session,
        );
        let VmSession {
            globals, strings, ..
        } = session;
        self.globals = globals;
        self.strings = strings;
        // 宿主运行落档（journal——刀16）。
        let (ran, outcome) = match &out {
            crate::script_runtime::boot::RunOutcome::Ran { result, .. } => {
                (true, Some(result.clone()))
            }
            crate::script_runtime::boot::RunOutcome::FuncNotFound { .. } => (false, None),
        };
        self.core.journal_push(TriggerJournalOp::HostRun {
            name: name.to_string(),
            ran,
            outcome,
        });
        // AI 线程驱动调用点（宿主 run 返回后——native 臂内不可重入第二个 VM）。
        self.drive_ai_threads();
        out
    }

    /// GameTick 子步泵（FUN_6f34d430 桩→FUN_6f02efc0 门→四步 walker→四族
    /// 步进体→族1 fire→分发站→点火→动作环→JASS 帧栈执行）。
    ///
    /// 读数（GAME-TICK-W R226 引擎真值形供给修正——AI-REDRESS-W R224 移交
    /// 消化）：`gate_open`=[管理器+0x38]==0；`paused`=[族+0x4c]&1（四族同读
    /// ——步进体同形）；`now`=GameTick 世界秒（**dt 供给域**——逐族
    /// `dt=now−上次读数`、首步对齐 `now−now_040`）；步进核值源=`[堆+0x48]`＝
    /// **固定 300.0f 纪元回绕周期**（TIMER-EV4 G1＝
    /// `tick_consumers::EPOCH_WRAP_PERIOD`；CRT `0x6f001bf0` 初装＋值源维护
    /// 四微壳 `.reloc` 六通道全零死模板＝运行期零写方）⇒ 推进支只在族钟真跨
    /// 300.0f 纪元时走，子 300 场景＝空转支纯推进（TIMER-EV2 ② 空转支弹出基
    /// =cand 引擎真值沿守；族钟/dues 恒绝对域——fire 时刻与旧供给逐点等价，
    /// 差异仅在真跨纪元帧的重基侧＝引擎形）。旧「值源=推进读数」供给把首
    /// tick 判成推进支（`src<=cand` 恒等式成立）＝重基逐 tick 平移族钟至相对
    /// 域，与 handler 窗重排的绝对域 due、空转支 cand 基三者相撞＝
    /// `battle_ai_drive_e0330` 两红根源（R224 三因子裁决）。
    ///
    /// **候选 A（收割窗执行＝引擎真值形）**：族1 handler 在收割循环内执行
    /// （TIMER-EV2 ②「收割体在 fire 体回调内即时重装填——同收割可重弹」；
    /// R224 根源裁决＝引擎真值下缝不存在「handler 同收割内执行→重排被重基
    /// 平移」）——handler 重排/新订节点即时入堆：被同支重基平移（推进支）或
    /// 同收割重弹（due≤阈值）。W3「收集先于执行」建模分歧就此翻案；wrap
    /// 场景 handler 窗重排引擎真值形（EMU EM2 对拍）＝沿留登记。VM 面承载
    /// ＝活核/活堆/会话域 `mem::take` 换入临时域（[`Self::execute_family1_fire`]
    /// 持整 [`TickExecDomain`]）、收割回调返回即换出——状态零漂移。
    /// per-fire 堆钟等位（emu E3「fire 窗堆钟=被弹节点 due」）＝回调窗内
    /// `now_040=fire.due`、窗后还原步进核值（尾写由步进核承载）。
    ///
    /// **族2/3/4＝派发执行位接线**（GAME-TICK-W R226；蓝图=`WS3_FIRE_CHAIN`
    /// 有序表）：族2/3=`vt+0x48` 槽18——执行位边落档＋委托登记（单源
    /// `motion_dispatch::vt48_dispatch`，comp 队列状态在 motion chain，本域
    /// 零伪造执行）；族4=直调 `FUN_6f0fa680` 真执行＝变更旗位图一次性消费
    /// （转录核 `dispatch_dirty_tiles`；结构化拒＝旗保持）。
    pub fn on_game_tick(
        &mut self,
        program: &CompiledProgram<'_>,
        gate_open: bool,
        paused: bool,
        now: f32,
    ) -> TickExecReport {
        // 泵入口落档（门/暂停/时刻读数三参数——含门关帧）。
        self.core.journal_push(TriggerJournalOp::Tick {
            gate_open,
            paused,
            now,
        });
        if !gate_open {
            return TickExecReport {
                gate_open: false,
                fires: Vec::new(),
            };
        }
        // 步进读数（引擎真值形供给）：dt=now−上次读数（逐族）；值源=纪元
        // 周期常量（EPOCH_WRAP_PERIOD）。
        let mut dts = [0.0f32; 4];
        for family in 0..4usize {
            dts[family] = match self.core.timer_domain.last_refresh_048[family] {
                Some(prev) => now - prev,
                None => now - self.core.timer_domain.families[family].now_040,
            };
            self.core.timer_domain.last_refresh_048[family] = Some(now);
        }
        let mut fires = Vec::new();
        // ── 族1（JASS 面）：收割窗执行（候选 A）。活域/活核换入临时域承载
        //    VM 面——收割回调（[`tick_consumers::TimerDomain::
        //    step_family_with_exec`] 每弹即调）返回即换出。
        {
            let mut td = std::mem::take(&mut self.core.timer_domain);
            let mut g = std::mem::take(&mut self.globals);
            let mut s = std::mem::take(&mut self.strings);
            let mut a = std::mem::take(&mut self.ai_drive);
            let mut exec = |tdm: &mut TimerDomain, fire: &FireReport| {
                // 活核换入（self.core → live；占位核回填 self）。
                let mut live = std::mem::replace(&mut self.core, TickExecCore::new());
                live.timer_domain = std::mem::replace(tdm, TimerDomain::default());
                // 族 fire 落档（到期序——堆平键=注册序 tiebreak，事实J；
                // 分发站/动作环逐边=execute_family1_fire 内落档）。
                live.journal_push(TriggerJournalOp::TimerFire {
                    family: 0,
                    node_seq: fire.seq,
                    due: fire.due,
                    rearmed: fire.rearmed,
                    freed: fire.freed_to_freelist,
                });
                // per-fire 堆钟等位（emu E3）：handler 窗 [堆+0x40]=被弹节点
                // due；窗后还原步进核值（收割中=推进支 src/carry、空转支 cand）。
                let prev_now = live.timer_domain.families[0].now_040;
                live.timer_domain.families[0].now_040 = fire.due;
                let mut domain = TickExecDomain {
                    core: live,
                    globals: std::mem::take(&mut g),
                    strings: std::mem::take(&mut s),
                    ai_drive: std::mem::take(&mut a),
                };
                // 族1 fire 执行（分发站→点火→动作环→JASS 帧栈；handler 内
                // TimerStart/AI 重排即时入活堆＝同收割可重弹/被重基平移）。
                let rec = domain.execute_family1_fire(program, fire);
                let TickExecDomain {
                    mut core,
                    globals: g2,
                    strings: s2,
                    ai_drive: a2,
                } = domain;
                core.timer_domain.families[0].now_040 = prev_now;
                // 活堆/活核换出（占位域随临时壳丢弃）。
                *tdm = std::mem::replace(&mut core.timer_domain, TimerDomain::default());
                self.core = core;
                g = g2;
                s = s2;
                a = a2;
                fires.push(rec);
            };
            let _family1_step =
                td.step_family_with_exec(0, paused, EPOCH_WRAP_PERIOD, dts[0], &mut exec);
            // 活域/会话域归位（收割中重排节点已入 td；家族钟尾值=步进核尾写）。
            self.core.timer_domain = td;
            self.globals = g;
            self.strings = s;
            self.ai_drive = a;
        }
        // ── 族2/3/4（Relation main/Behavior main/PrMaps Optimizer——WS3 勘误
        //    定名，非 JASS 面）：形状步进＋派发执行位接线。
        for family in 1..4usize {
            let step = self.core.timer_domain.step_family_with_dt(
                family,
                paused,
                EPOCH_WRAP_PERIOD,
                dts[family],
            );
            for f in step.fired {
                // 族 fire 落档（到期序——堆平键=注册序 tiebreak，事实J）。
                self.core.journal_push(TriggerJournalOp::TimerFire {
                    family: family as u8,
                    node_seq: f.seq,
                    due: f.due,
                    rearmed: f.rearmed,
                    freed: f.freed_to_freelist,
                });
                // 派发执行位边（GAME-TICK-W R226 接线）。
                let lane = family_dispatch_lane(family).expect("族2/3/4 恒有执行位");
                self.core.journal_push(TriggerJournalOp::FamilyDispatch {
                    family: family as u8,
                    walk_shell: lane.walk_shell,
                    step_body: lane.step_body,
                    fire_body: lane.fire_body,
                    queue_name: lane.queue_name,
                    queue_offset: lane.queue_offset,
                    shape: lane.shape,
                });
                // 族4 真执行：fire 体 FUN_6f0371e0 直调 FUN_6f0fa680＝变更旗
                // 一次性消费（走查后清零；同 tick 后续族4 fire=空趟＝WS8 形）。
                let mut patrol = None;
                if family == 3 {
                    let report = {
                        let core = &mut self.core;
                        core.prmaps_patrol
                            .dispatch_dirty_tiles(&mut core.prmaps_entities)
                    };
                    match report {
                        Ok(rep) => {
                            self.core.journal_push(TriggerJournalOp::Family4Patrol {
                                patrolled: rep.patrolled.iter().map(|(id, _)| *id).collect(),
                                groups_cleared: rep.groups_cleared,
                                gen_wrapped: rep.gen_wrapped,
                            });
                            patrol = Some(rep);
                        }
                        Err(error) => {
                            // 结构化拒：未走查组位图不清＝旗保持＝该批未消费。
                            self.core
                                .journal_push(TriggerJournalOp::Family4PatrolRejected {
                                    family: family as u8,
                                    error,
                                });
                        }
                    }
                }
                fires.push(FireExecRecord {
                    family: family as u8,
                    seq: f.seq,
                    due: f.due,
                    rearmed: f.rearmed,
                    target: None,
                    dispatch: None,
                    action_runs: Vec::new(),
                    lane: Some(lane),
                    patrol,
                });
            }
        }
        // AI 线程驱动调用点（帧泵尾；重启/排程 Pending——只推进未跑过线程的首跑）。
        self.drive_ai_threads();
        TickExecReport {
            gate_open: true,
            fires,
        }
    }

    /// 族1 fire 执行（FUN_6f0370f0→[node+0x18] vt 槽3=分发站）。
    fn execute_family1_fire(
        &mut self,
        program: &CompiledProgram<'_>,
        fire: &FireReport,
    ) -> FireExecRecord {
        let seq = fire.seq;
        let target = self.core.targets.get(&seq).copied();
        if let Some(FireTarget::Timer { handle }) = target {
            // 链首 due 与 word[+0x16] 相位同步（TIMER-EV2 ⑥：分层链读面镜像
            // ——引擎 word[+0x16] 在 Extended 对象，产品=TimerExtRecord 字段
            // 随 fire 跟随）。
            if let Some(rec) = self
                .core
                .player_trig_geom
                .timers_units
                .timer_ext
                .get_mut(&handle)
            {
                rec.due_time = fire.due;
                if let Some(rem) = fire.tier_remaining_016 {
                    rec.tier_remaining_016 = rem;
                }
            }
        }
        if fire.tier_flip {
            // 档位翻转/末层延展早退面（TIMER-EV2 ⑥：slot3 0x6f043b70 分层臂
            // word[+0x16]--≠0 路径 0x6f043cee 早退）＝无 [0x6fb59828/30] 写、
            // 无分发、无 handler 通知、无 ctx 槽；延展子节点（同 seq 沿承）
            // 由收割后续弹（tier_extend_child=映射传递不摘 targets）。
            if fire.freed_to_freelist && !fire.tier_extend_child {
                self.core.targets.remove(&seq);
            }
            return FireExecRecord {
                family: 0,
                seq,
                due: fire.due,
                rearmed: fire.rearmed,
                target,
                dispatch: None,
                action_runs: Vec::new(),
                lane: None,
                patrol: None,
            };
        }
        // 「当前到期定时器」全局登记写站（E-0231 增补（TIMER-ELAPSED-EV）
        // 关联面＋TIMER-EV2 ④⑤定谳：Extended 槽3 fire 体 0x6f043b70
        // @0x6f043c20/25 写 [0x6fb59828]=node+0x1c＝键值承载（emu E2b 位级
        // 0x80204＝TimerStart 通道事件键——None 显式输入面退役）/
        // [0x6fb59830]=Extended 回调对象——TimerStart 通道专用
        // （TriggerRegisterTimerEvent 通道宿主=CTriggerWar3 分发站无此写、
        // AI 线程=产品面）。读方（GetExpiredTimer 非槽5 通道）沿留。
        if let Some(FireTarget::Timer { handle }) = target {
            self.core.expired_timer_registration = Some(ExpiredTimerRegistration {
                expiry_value_01c: Some(crate::tick_consumers::TIMER_SELF_SUBSCRIPTION_KEY_E0231),
                extended_handle: handle,
            });
        }
        let mut record = FireExecRecord {
            family: 0,
            seq,
            due: fire.due,
            rearmed: fire.rearmed,
            target,
            dispatch: None,
            action_runs: Vec::new(),
            lane: None,
            patrol: None,
        };
        if fire.freed_to_freelist {
            // 单发回收：目标映射随节点回收（周期位重臂保留=续订）。
            self.core.targets.remove(&seq);
        }
        match target {
            Some(FireTarget::Trigger {
                trigger,
                source_handle,
            }) => {
                // ctx 四压 {2,trig,0}/{4,源,1}/{5,源句柄,1}/{6,键−0x80200}
                // ——槽 5 读回面：fire 期间置、收口清。槽 3：timer 线压栈面
                // 在档证据未及 → Undetermined（E-0211 增补Z-2 C12 红线——
                // 来源未定禁静默 0，GetTriggerPlayer 读方拒）。
                let saved_slot3 = self.core.ctx_slot3;
                self.core.ctx_slot3 = CtxSlot3::Undetermined;
                self.core.ctx_slot5 = Some(source_handle);
                // 分发站→点火（域层 realm：条件函数真求值——槽 2 窗口在内）→
                // 动作环；源有效性门读数：本域注册源在档（引擎内部域未建模）。
                let (outcome, action_runs) =
                    self.fire_trigger(program, trigger, KEY_TIMER_EVENT, true);
                // 分发站逐门结果落档（journal——刀16）在 fire_trigger 内。
                record.action_runs = action_runs;
                self.core.ctx_slot3 = saved_slot3;
                self.core.ctx_slot5 = None;
                record.dispatch = Some(outcome);
            }
            Some(FireTarget::Timer { handle }) => {
                // E-0231 事实K 执行链：族1 fire→分发站→fire→动作环——timer
                // 对象域的分发站/fire 门（timer 类布局）未转录（未决⑨）→
                // handlerFunc 直执行（K 链动作环等位）。
                // PauseTimer 到期抑制门（E-0269 补记十：paused 旗→handler
                // 不执行——引擎先于到期挂起 vs 产品到期抑制=观察面一致；
                // 周期重臂抑制沿留）。
                let paused = self
                    .core
                    .timers
                    .get(&handle)
                    .map(|t| t.paused)
                    .unwrap_or(false);
                if paused {
                    return record;
                }
                let entry = self
                    .core
                    .timers
                    .get(&handle)
                    .and_then(|t| t.handler_entry)
                    .unwrap_or(0);
                self.core.ctx_slot5 = Some(handle);
                if entry != 0 {
                    let r = self.run_entry(program, entry);
                    // handlerFunc 直执行落档（TimerStart 通路——与 fire 通路
                    // ActionRun 分边可辨）。
                    self.core.journal_push(TriggerJournalOp::TimerHandlerRun {
                        handle,
                        entry,
                        outcome: r.clone(),
                    });
                    record.action_runs.push((entry, r));
                }
                self.core.ctx_slot5 = None;
            }
            Some(FireTarget::AiThread { slot, thread }) => {
                // AI 线程定时（`ScheduleTimer@0x6f892360`→族 1 一次性
                // `0xd01bf`）：先分块推进（中间段零 fire 重排），末段才投
                // `CAiThread::OnTimer`（世界活跃门＋暂停门＋Run）。
                if !self.core.ai_world_active() {
                    // T07：世界未活跃→零执行零重排（事件被吞，计划丢弃）。
                    self.ai_drive.timers.discard(seq);
                    return record;
                }
                let fired = self
                    .ai_drive
                    .on_thread_timer_expiry(&mut self.core, seq, fire.due);
                if fired {
                    self.ai_drive.thread_timer(&mut self.core, slot, thread);
                }
            }
            None => {
                // 裸节点（宿主直注——tick_runtime 形状测试面）：无执行。
            }
        }
        record
    }

    /// 排空动作进入字（动作环 FUN_6f27a5e0 引擎形：链表走序、虚调槽 7 同步
    /// 执行、**返回值不收集/无条件续跑**——M④）。逐条弹取：嵌套
    /// TriggerExecute 在条内 0x15 尾即时排空（重入协议=嵌套动作环形）。
    pub(super) fn drain_action_entries(
        &mut self,
        program: &CompiledProgram<'_>,
    ) -> Vec<(
        u32,
        Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    )> {
        let mut runs = Vec::new();
        while let Some(entry) = self.core.host.pop_pending_action_entry() {
            let r = self.run_entry(program, entry);
            // 动作环单条执行落档（journal——刀16）。
            self.core.journal_push(TriggerJournalOp::ActionRun {
                entry,
                outcome: r.clone(),
            });
            runs.push((entry, r));
        }
        runs
    }

    /// 单条进入字执行（帧栈面：压运行边界帧+独立 op 预算=FUN_6f7f1a20 调用
    /// 局部计数同形；会话域〔全局表/串堆〕跨泵持久——take/restore 借用分域）。
    fn run_entry(
        &mut self,
        program: &CompiledProgram<'_>,
        entry: u32,
    ) -> Result<crate::script_runtime::stream_vm::VmExit, VmError> {
        run_core_entry(
            &mut self.core,
            &mut self.globals,
            &mut self.strings,
            program,
            entry,
        )
    }

    /// ForGroup 计划排空（E-0269 §5 消费：跳板 FUN_6f2123d0 逐成员等位
    /// ——压 ctx 槽 10→run entry→弹槽 10；嵌套 ForGroup=新计划入队尾，
    /// 本循环自然排空）。走查形对齐（E-0211 增补Z-2 Z-2§4／C11，2026-12-06
    /// BOOLEXPR-4）：**调用时快照**（登记时点 members.clone()＝引擎
    /// FUN_6f275d90 新数组+逐项引用——走查中 GroupAddUnit 的新成员不访，
    /// F5.snap）；**逐项活门**（驱动时活性复检=removed 旗行跳过、其后成员
    /// 照走＝引擎句柄表项 −2 已销门 F5.livegate 的产品承载——活性集口径）；
    /// **无断走**（跳板恒返 1＝全成员必执行，E-0269；F5.break0 的走查核
    /// 内部 0 断走门在原生路径不可达——裁定见 collections.rs ForGroup 臂
    /// 注释）；成员 run 结局（含 Err＝引擎跳板「非零错误走 FUN_6f7e3900 后
    /// 仍恒返 1」形）不影响走查续行。
    pub fn drive_forgroup(&mut self, program: &CompiledProgram<'_>) -> Vec<ForgroupMemberRun> {
        let mut runs = Vec::new();
        while !self.core.forgroup_pending.is_empty() {
            let plan = self.core.forgroup_pending.remove(0);
            for member in plan.snapshot {
                let alive = self
                    .core
                    .units
                    .get(&member)
                    .map(|r| !r.removed)
                    .unwrap_or(false);
                if !alive {
                    continue;
                }
                self.core.ctx_slot10 = Some(member);
                let outcome = self.run_entry(program, plan.entry);
                self.core.ctx_slot10 = None;
                self.core.journal_push(TriggerJournalOp::ForGroupMemberRun {
                    group: plan.group,
                    entry: plan.entry,
                    member,
                    outcome: outcome.clone(),
                });
                runs.push(ForgroupMemberRun {
                    group: plan.group,
                    entry: plan.entry,
                    member,
                    outcome,
                });
            }
        }
        runs
    }

    /// ForForce 计划排空（E-0269 补记九：逐成员压 ctx 槽 11→run entry→
    /// 弹——GetEnumPlayer 字节直证读侧；E-0245「压槽 8」张力注记维持）。
    /// 走查核＝**活掩码位**（E-0211 增补Z-2 Z-2§4 F5.forforce：引擎
    /// 0x6f2121a0 逐位活走查——每步按「大于当前位的最低置位」活读力掩码，
    /// 臂内 ForceRemovePlayer／ForceAddPlayer 即时生效〔清位跳过〕，掩码
    /// 清空／无更大置位即止）。臂内**增位**一向无向量覆盖（Z-2§4 只钉臂内
    /// 清位）——本式按「逐位活读」同式处理＝契约文本推导、非向量（增位在
    /// 当前位之下不复访、之上即入走查）。
    pub fn drive_forforce(&mut self, program: &CompiledProgram<'_>) -> Vec<ForgroupMemberRun> {
        let mut runs = Vec::new();
        while !self.core.forforce_pending.is_empty() {
            let plan = self.core.forforce_pending.remove(0);
            let mut current: i32 = -1;
            loop {
                let mask = self
                    .core
                    .forces
                    .get(&plan.force)
                    .map(|r| r.mask)
                    .unwrap_or(0);
                let Some(slot) = ((current + 1)..16).find(|&s| mask & (1u32 << s) != 0) else {
                    break;
                };
                current = slot;
                let member = PLAYER_HANDLE_BASE.wrapping_add(slot);
                self.core.ctx_slot11 = Some(member);
                let outcome = self.run_entry(program, plan.entry);
                self.core.ctx_slot11 = None;
                self.core.journal_push(TriggerJournalOp::ForGroupMemberRun {
                    group: plan.force,
                    entry: plan.entry,
                    member,
                    outcome: outcome.clone(),
                });
                runs.push(ForgroupMemberRun {
                    group: plan.force,
                    entry: plan.entry,
                    member,
                    outcome,
                });
            }
        }
        runs
    }
}

/// 单条进入字执行的自由函数形（[`TickExecDomain::run_entry`] 同体）——域层触发器
/// realm 的叶调码复用（E-0211 增补Z C2：条件函数与动作环同一执行面）。op 预算＝
/// 调码壳预算 [`crate::script_runtime::stream_vm::CALL_SHELL_OP_LIMIT`]（C13，
/// 2026-12-07：引擎调码壳 FUN_6f1bfac0 第 3 栈参明写 0x493e0＝300000——域层叶与
/// 动作环单条进入字共面同预算；数值与 [`BOOT_OP_LIMIT`] 同值）。
pub(super) fn run_core_entry(
    core: &mut TickExecCore,
    globals: &mut BTreeMap<String, VarCell>,
    strings: &mut StringHeap,
    program: &CompiledProgram<'_>,
    entry: u32,
) -> Result<crate::script_runtime::stream_vm::VmExit, VmError> {
    use crate::script_runtime::stream_vm::CALL_SHELL_OP_LIMIT;
    core.set_literal_strings(program.symbol_names);
    let mut session = VmSession {
        globals: std::mem::take(globals),
        strings: std::mem::take(strings),
        bridge: Some(core),
    };
    let result = {
        let mut vm = StreamVm::new(program.words, program.loaded, entry as usize)
            .with_symbols(&program.symbol_names)
            .with_session(&mut session);
        vm.run(CALL_SHELL_OP_LIMIT)
    };
    let VmSession {
        globals: session_globals,
        strings: session_strings,
        ..
    } = session;
    *globals = session_globals;
    *strings = session_strings;
    result
}
