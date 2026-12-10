//! 持久 VM 会话、GameTick 定时器泵和组回调执行。

use std::collections::BTreeMap;

use crate::script_runtime::boot::{CompiledProgram, BOOT_OP_LIMIT};
use crate::script_runtime::stream_vm::{StreamVm, StringHeap, VarCell, VmError, VmSession};
use crate::script_runtime::trigger_events::{DispatchOutcome, KEY_TIMER_EVENT};
use crate::tick_consumers::{ExpiredTimerRegistration, FireReport};

use super::{
    CtxSlot3, FireTarget, ForgroupMemberRun, TickExecCore, TriggerJournalOp, PLAYER_HANDLE_BASE,
};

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
    /// 读数：`gate_open`=[管理器+0x38]==0；`paused`=[族+0x4c]&1（四族同读
    /// ——步进体同形）；`now`=族 +0x48 值源（秒域，GameTick 载荷同域——
    /// 写方未证=显式输入）。族1 fire→订阅目标解析（seq）；**族2/3/4=非
    /// JASS 面**（形状记账零执行）。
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
        let mut fires = Vec::new();
        for family in 0..4usize {
            let step = self.core.timer_domain.step_family(family, paused, now);
            if step.fired.is_empty() {
                continue;
            }
            // 收割窗堆钟等位（TIMER-EV2 ②③ emu E3：handler 执行窗
            // [堆+0x40]=被弹节点 due＝收割临时推进；窗后恢复步进核尾值——
            // 推进支=余差/空转支=cand（FUN_6f036efb 尾写）。引擎收割=临时推进
            // ＋收尾快照恢复＋尾写；产品 handler 执行在步进核返回后＝执行域
            // per-fire 等位（读数差定谳消费：handler 内族钟读数基=精确 due）。
            // 建模面登记：handler 内新注册节点不参与同收割重弹（收集先于执行
            // ——引擎同收割可重弹面沿留）。
            let tail = self.core.timer_domain.families[family].now_040;
            for f in step.fired.iter().copied() {
                self.core.timer_domain.families[family].now_040 = f.due;
                // 族 fire 落档（到期序——堆平键=注册序 tiebreak，事实J）。
                self.core.journal_push(TriggerJournalOp::TimerFire {
                    family: family as u8,
                    node_seq: f.seq,
                    due: f.due,
                    rearmed: f.rearmed,
                    freed: f.freed_to_freelist,
                });
                if family == 0 {
                    // execute_family1_fire 内建 family=0（族1 JASS 面）。
                    fires.push(self.execute_family1_fire(program, &f));
                } else {
                    // 族2/3/4（Relation main/Behavior main/PrMaps Optimizer——
                    // WS3 勘误定名，非 JASS 面）：形状记账。
                    fires.push(FireExecRecord {
                        family: family as u8,
                        seq: f.seq,
                        due: f.due,
                        rearmed: f.rearmed,
                        target: None,
                        dispatch: None,
                        action_runs: Vec::new(),
                    });
                }
            }
            self.core.timer_domain.families[family].now_040 = tail;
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
