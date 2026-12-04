//! `CAiPlayer`（`'AI-1'`）每玩家状态机——AI1/AI2/AI3 消费面。
//!
//! 落码依据 `docs/evidence/e0330.md` Q2（启动链/独立 VM/6 线程调度器）、
//! Q2.4（12 槽 LIFO 命令栈）、Q2.5（难度枚举与发布版空桩）、Q4.1（18 枚标志位表），
//! 以及 `evidence/summaries/e0330-ai-natives-{static,emu}.txt` 的 A/B/C 组真字节向量。
//!
//! **字段对齐原版 `CAiPlayer` 布局**（注释里写 `+0xNN` 便于对照反汇编；本实现用
//! 具名字段，不按偏移排布——内存布局无观测需求）。

use std::collections::BTreeMap;

use crate::script_runtime::stream_vm::VmResumeState;

use super::drive::ReturnCodeDisposition;

/// 每玩家 AI 状态键（原版 `[CAiPlayer+0x24]` player_slot，0..=15）。
pub type AiPlayerKey = i32;

/// `CAiThread::Run` 的 op 预算上限（`0x493e0`，E-0330 Q2.3）。
pub const AI_OP_LIMIT: u32 = 300_000;
/// 暂停 / op 耗尽后重排间隔（`0x6fbb81d8 = 1.0f` 秒，E-0330 Q2.3 / A12）。
pub const PAUSE_RETRY_SECONDS: f32 = 1.0;
/// 线程槽数（`+0x254..+0x29b`，步长 `0x0c`，E-0330 Q2.2/Q2.3）。
pub const AI_THREAD_SLOTS: usize = 6;
/// 12 槽命令栈容量（`+0x1dc` count，`+0x1e4` cmds，`+0x218` datas，E-0330 Q2.4）。
pub const AI_CMD_STACK_SLOTS: usize = 12;
/// 中立敌对玩家槽（`slot == 12` 时 `+0x2d0` 初值为 0，E-0330 Q2.2）。
pub const NEUTRAL_HOSTILE_SLOT: i32 = 12;
/// 非中立敌对玩家的 `+0x2d0` 默认值 `0x00080181 = 0x80000 | 0x100 | 0x80 | 0x1`
/// （E-0330 Q2.2 / Q4.1）。
pub const DEFAULT_FLAGS: u32 = 0x0008_0181;
/// 中立敌对玩家槽的 `+0x2d0` 初值。
pub const FLAG_NEUTRAL_HOSTILE: u32 = 0;

/// 编译单元/VM 推进步（`CAiThread::Run` 返回码域；E-0330 Q2.3）。
///
/// **R79 静态读法承载、未接线**：`CAiThread::Run@0x6f890960` 的返回码分叉零向量
/// （emu 探针把 `Run` 整体钩成替身）——驱动 [`super::drive`] 不调用
/// [`AiThread::on_vm_return`]，任何返回码都不重排（处置 Pending，见
/// [`ReturnCodeDisposition`]）。保留供既有钉测，去留待返回码向量后裁决。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadRunStep {
    /// VM 返回 1（正常完成）／其他返回码：线程结束不重排。
    Finished,
    /// VM 返回 2（超 op 限额）：排 `1.0s` 定时器 `0xd01bf`。
    OpLimitYield,
    /// VM 返回 3（`Sleep` 挂起）：按睡眠时长排 `0xd01bf`。
    Sleep,
}

/// 一次 VM 运行的观测结果（返回码＋已派发条数；原样落线程，不做处置）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreadRunExit {
    /// 解释器返回码（`1` 完成／`2` 超 op 预算／`5` 名查不中……原样透出）。
    pub code: u32,
    /// 已派发指令条数（op 预算对账面；名查不中为 0）。
    pub dispatched: u32,
}

/// 难度枚举（`ConvertAIDifficulty` 恒等映射：0=Newbie, 1=Normal, 2=Insane；
/// E-0330 Q2.5）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AiDifficulty {
    Newbie = 0,
    Normal = 1,
    Insane = 2,
}

impl AiDifficulty {
    /// `MELEE_*` 返回值（`MeleeDifficulty`：0x8000 优先→1，次判 0x18000→3，
    /// 否则 2；E-0330 Q2.5 / B12–B15）。
    pub fn melee_code(flags: u32) -> i32 {
        if flags & FLAG_BITS[14] != 0 {
            // 0x8000 MELEE_NEWBIE 优先（含 both 位情形，B15）。
            1
        } else if flags & FLAG_BITS[15] != 0 {
            // 0x10000 MELEE_INSANE。
            3
        } else {
            2
        }
    }

    /// `CAiPlayer::Create` 的位写入（`0(Newbie)→|=0x8000`、`2(Insane)→|=0x10000`、
    /// `1(Normal)→均不置`；E-0330 Q2.5）。
    pub fn flag_bit(self) -> Option<u32> {
        match self {
            AiDifficulty::Newbie => Some(0x0000_8000),
            AiDifficulty::Insane => Some(0x0001_0000),
            AiDifficulty::Normal => None,
        }
    }
}

/// 16 枚 `CAiPlayer+0x2d0` 位开关的位值表（下标＝E-0330 Q4.1 表序）。
///
/// 0x01 采集使能｜0x04 SetNewHeroes｜0x08 SetHeroesFlee｜0x10 SetUnitsFlee｜
/// 0x20 SetGroupsFlee｜0x40 SetSlowChopping｜0x80 SetCaptainChanges｜0x100 GroupTimedLife｜
/// 0x200 SetTargetHeroes｜0x400 SetHeroesTakeItems｜0x800 SetPeonsRepair｜
/// 0x1000 SetIgnoreInjured｜0x2000 SetWatchMegaTargets｜0x4000 Melee 模式（极性反转）｜
/// 0x8000 MELEE_NEWBIE｜0x10000 MELEE_INSANE｜0x80000 SetRandomPaths｜
/// 0x200000 SetDefendPlayer｜0x400000 SetHeroesBuyItems。
pub const FLAG_BITS: [u32; 19] = [
    0x0000_0001, // 0 采集使能（StopGathering 清）
    0x0000_0004, // 1 SetNewHeroes
    0x0000_0008, // 2 SetHeroesFlee
    0x0000_0010, // 3 SetUnitsFlee
    0x0000_0020, // 4 SetGroupsFlee
    0x0000_0040, // 5 SetSlowChopping
    0x0000_0080, // 6 SetCaptainChanges
    0x0000_0100, // 7 GroupTimedLife
    0x0000_0200, // 8 SetTargetHeroes（联动 CAiUnit+0x28 bit5）
    0x0000_0400, // 9 SetHeroesTakeItems
    0x0000_0800, // 10 SetPeonsRepair
    0x0000_1000, // 11 SetIgnoreInjured
    0x0000_2000, // 12 SetWatchMegaTargets
    0x0000_4000, // 13 Melee 模式（SetMeleeAI 置 1／SetCampaignAI 清 0）
    0x0000_8000, // 14 MELEE_NEWBIE
    0x0001_0000, // 15 MELEE_INSANE
    0x0008_0000, // 16 SetRandomPaths
    0x0020_0000, // 17 SetDefendPlayer
    0x0040_0000, // 18 SetHeroesBuyItems
];

/// 12 槽 LIFO 命令栈（`CommandAI`／`CommandsWaiting`／`GetLastCommand`／
/// `GetLastData`／`PopLastCommand`；E-0330 Q2.4）。
///
/// 原版 `+0x1e0 + count*4` / `+0x214 + count*4` 的读法＝**取 `cmds[count-1]`**，
/// 即栈顶；满 12 静默丢弃；空栈 peek 返 `-1`；空栈 pop 不下溢。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CmdStack {
    cmds: Vec<i32>,
    datas: Vec<i32>,
}

impl CmdStack {
    pub fn new() -> Self {
        CmdStack {
            cmds: Vec::new(),
            datas: Vec::new(),
        }
    }

    /// `CommandAI`：`count == 12` 静默丢弃，否则压栈。
    pub fn push(&mut self, cmd: i32, data: i32) -> bool {
        if self.cmds.len() >= AI_CMD_STACK_SLOTS {
            return false;
        }
        self.cmds.push(cmd);
        self.datas.push(data);
        true
    }

    /// `CommandsWaiting`：`count`。
    pub fn len(&self) -> usize {
        self.cmds.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cmds.is_empty()
    }

    /// `GetLastCommand`：空栈返 `-1`，否则 `cmds[count-1]`。
    pub fn last_command(&self) -> i32 {
        self.cmds.last().copied().unwrap_or(-1)
    }

    /// `GetLastData`：空栈返 `-1`，否则 `datas[count-1]`。
    pub fn last_data(&self) -> i32 {
        self.datas.last().copied().unwrap_or(-1)
    }

    /// `PopLastCommand`：仅 `count > 0` 时 `dec count`（空栈无下溢）。
    pub fn pop(&mut self) {
        if !self.cmds.is_empty() {
            self.cmds.pop();
            self.datas.pop();
        }
    }
}

/// 线程运行态（`CAiThread`；`[+0x2c]` 指所属 `CAiPlayer`、`[+0x40]` 线程槽号）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AiThread {
    /// 目标 code（0＝`"main"`；`EvalHeroSkill` 用 `[CAiPlayer+0x40]` 英雄回调）。
    pub code: u32,
    /// 槽号 0..5。
    pub slot: usize,
    /// 是否已挂起等待定时器（`[+0x30]` 等待位的产品面）：返回码 2/3 置、
    /// 定时事件放行时清。**线程槽恒占用**——`Run` 永不销毁线程、永不清
    /// `[CAiPlayer+0x254+slot*0xc]`（S1.5–S1.7 两通道负证）。
    pub waiting: bool,
    /// 挂起剩余秒数（显示记录，不改值语义）。
    pub sleep_remaining: f32,
    /// 已消耗 op 计数（诊断/审计面，不参与门控）。
    pub ops_used: u32,
    /// 最近一次 `Sleep (R)` 的请求时长（native 臂原样记到当前线程；时序＝
    /// **先**置挂起旗**后**写本字段——`P01–P03` 严格写序）。
    pub sleep_requested: Option<f32>,
    /// `[thread+0x28]` 睡眠时长（`FloatStat::Set` 写入面）——返回码 3 的
    /// `ScheduleTimer(&[thread+0x28])` 取值来源（D03/D09/T01）。
    pub sleep_duration: f32,
    /// 已执行的运行次数（首跑 1 次，之后每次唤醒/续跑各 1 次）。
    pub runs: u32,
    /// 续跑次数（自保存位置起跑的累计；`R04` 续跑优先）。
    pub resumes: u32,
    /// `<init>` 链实际执行次数（`run_init` 门＋续跑跳过——`R01/R02/R04`）。
    pub init_runs: u32,
    /// 最近一次 VM 运行的观测结果（返回码原样落位；处置见
    /// [`Self::return_code_disposition`]；结构化失败时不变）。
    pub last_exit: Option<ThreadRunExit>,
    /// 挂起/预算耗尽时的保存位置（`FUN_6f7e2fa0`：`ret∈{2,3,4}` 保 pc 与
    /// 双帧；其余复原旧 pc 并弹帧＝本字段清空）。
    pub resume: Option<VmResumeState>,
}

impl AiThread {
    pub fn new(code: u32) -> Self {
        AiThread {
            code,
            slot: 0,
            waiting: false,
            sleep_remaining: 0.0,
            ops_used: 0,
            sleep_requested: None,
            sleep_duration: 0.0,
            runs: 0,
            resumes: 0,
            init_runs: 0,
            last_exit: None,
            resume: None,
        }
    }

    /// `CAiThread::Run@0x6f890960` 对最近返回码的处置（§3.1 分叉）：
    /// 返 2→排 `1.0s`（`0x6fbb81d8`）；返 3→按 `[thread+0x28]` 排；其余
    /// 码不重排（线程槽仍占用）。未跑过（无返回码）为 `None`。
    pub fn return_code_disposition(&self) -> Option<ReturnCodeDisposition> {
        self.last_exit
            .map(|e| ReturnCodeDisposition::of(e.code, self.sleep_duration))
    }

    /// 是否处于「可被定时事件唤醒」的挂起态。
    pub fn is_suspended(&self) -> bool {
        self.waiting && self.resume.is_some()
    }

    /// R79 静态读法（未接线——见 [`ThreadRunStep`]）：`CAiThread::Run` 收尾判定
    /// （E-0330 Q2.3）：`OpLimit`→排 `1.0s`；`Sleep`→按睡眠时长排；其余→线程结束
    /// 不重排。
    pub fn on_vm_return(&mut self, step: ThreadRunStep, sleep_seconds: f32) -> Option<f32> {
        match step {
            ThreadRunStep::OpLimitYield => {
                self.waiting = true;
                self.sleep_remaining = PAUSE_RETRY_SECONDS;
                Some(PAUSE_RETRY_SECONDS)
            }
            ThreadRunStep::Sleep => {
                self.waiting = true;
                self.sleep_remaining = sleep_seconds;
                Some(sleep_seconds)
            }
            ThreadRunStep::Finished => {
                self.waiting = false;
                self.sleep_remaining = 0.0;
                None
            }
        }
    }

    /// `CAiThread::OnTimer` 门（E-0330 Q2.3 / A12）：`ai.pause_count != 0`
    /// （**含负值**）→重排 `1.0s` 不执行；否则放行。
    pub fn on_timer(&mut self, pause_count: i32) -> TimerOutcome {
        if pause_count != 0 {
            TimerOutcome::Reschedule(PAUSE_RETRY_SECONDS)
        } else {
            self.waiting = false;
            TimerOutcome::Run
        }
    }
}

/// `CAiThread::OnTimer` 结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimerOutcome {
    /// 重排（秒数）。
    Reschedule(f32),
    /// 放行执行。
    Run,
}

/// 线程槽表（`StartThread` 扫描首个空位，满 6 槽静默丢弃；E-0330 Q2.3）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AiThreadSlot {
    threads: [Option<AiThread>; AI_THREAD_SLOTS],
}

impl AiThreadSlot {
    pub fn new() -> Self {
        AiThreadSlot {
            threads: Default::default(),
        }
    }

    /// `StartThread`：首个空槽；**满 6 槽返回 `None`（静默丢弃）**。
    pub fn start(&mut self, code: u32) -> Option<usize> {
        for (i, slot) in self.threads.iter_mut().enumerate() {
            if slot.is_none() {
                let mut t = AiThread::new(code);
                t.slot = i;
                *slot = Some(t);
                return Some(i);
            }
        }
        None
    }

    pub fn thread(&self, idx: usize) -> Option<&AiThread> {
        self.threads.get(idx).and_then(Option::as_ref)
    }

    pub fn thread_mut(&mut self, idx: usize) -> Option<&mut AiThread> {
        self.threads.get_mut(idx).and_then(Option::as_mut)
    }

    /// 结束线程（VM 非重排返回码）。
    pub fn finish(&mut self, idx: usize) {
        if let Some(s) = self.threads.get_mut(idx) {
            *s = None;
        }
    }

    /// 当前存活线程数。
    pub fn active(&self) -> usize {
        self.threads.iter().filter(|s| s.is_some()).count()
    }
}

/// 每玩家 AI 状态（`CAiPlayer` 的具名投影）。
#[derive(Debug, Clone, PartialEq)]
pub struct AiPlayerState {
    /// `+0x24` player_slot（0..15）。
    pub slot: i32,
    /// `+0x2d0` 标志位。
    pub flags: u32,
    /// `+0x1d4` replacement_count（初值 3；`SetReplacementCount`）。
    pub replacement_count: i32,
    /// `+0x1d8` pause_count（**有符号无下限**引用计数）。
    pub pause_count: i32,
    /// `+0x40` hero_levels_code（`SetHeroLevels` 写入）。
    pub hero_levels_code: u32,
    /// `+0x19c` next_expansion_spot（初值 `-1`）。
    pub next_expansion_spot: i32,
    /// `+0x1b8..0x1c7` town_spot_idx[4]（初值全 `-1`）。
    pub town_spot_idx: [i32; AI_TOWN_SLOTS],
    /// `+0x2ec` enemy_base_searching（`StartGetEnemyBase` 置 1）。
    pub enemy_base_searching: i32,
    /// `+0x2e4` 敌基地候选节点头（`AiTacticalWorld` 供给）。
    pub enemy_base_list: i32,
    /// `+0x2f0/+0x2f4/+0x2fc/+0x300` 最佳/基础槽（`-1` 复位）。
    pub enemy_base_best: i32,
    pub enemy_base_base: i32,
    pub enemy_base_slot_a: i32,
    pub enemy_base_slot_b: i32,
    /// `+0x308/+0x30c` 最佳距离（`0xf423f` 复位＝999999）。
    pub enemy_base_best_dist_a: i32,
    pub enemy_base_best_dist_b: i32,
    /// 12 槽 LIFO 命令栈。
    pub cmds: CmdStack,
    /// 6 线程槽。
    pub threads: AiThreadSlot,
    /// `+0x29c` cur_thread_idx（当前执行线程槽号；`CAiThread::Run` 保存/切换——
    /// 驱动在运行窗内按在档 `Run` 伪码形切换/恢复）。
    pub cur_thread_idx: i32,
    /// `+0x248` 是否已编译脚本（二次 `StartScript` 静默忽略）。
    pub script_compiled: bool,
    /// `+0x24c` 独立 VM 实例代号（0＝未创建；启动后非零）。
    pub vm_instance: u32,
    /// `StartMeleeAI／StartCampaignAI` 的脚本名实参（`CAiPlayer::StartScript`
    /// `0x6f8a0b00(param_1)`；驱动据此向宿主供给面取三文件单元）。运行期串
    /// 不达桥时为 `None`（装载必败 `NameUnavailable`，不猜名）。
    pub script_name: Option<String>,
    /// `+0x34` 当前学技回调英雄（`SetCurrentHero`）。
    pub cur_hero: Option<i32>,
    /// `+0x164` 城镇受威胁指示单位（`TownThreatened` 判非空）。
    pub town_threatened: Option<i32>,
    /// `+0x2a0` alliance_target（`SetAllianceTarget`）。
    pub alliance_target: Option<i32>,
    /// `+0x2ac` Attack 队长句柄（CAiCaptain）。
    pub attack_captain: Option<i32>,
    /// `+0x2b8` Defense 队长句柄。
    pub defense_captain: Option<i32>,
    /// `+0x2c8` 学技回调已置（哨兵）。
    pub hero_skill_callback_pending: bool,
    /// 玩家族（`[CPlayerWar3+0x260]`：1 HU/2 Orc/3 UD/4 NE；显式输入）。
    pub race: i32,
    /// 玩家对象 `+0x70` 免费英雄数（`GetUnit*Cost` 英雄免费槽门；显式输入）。
    pub free_heroes: i32,
    /// 采集位图：键=AI 单位句柄，值=该单位 `+0x28` 采集旗（bit0 现采金/bit1 现采木；
    /// `ClearHarvestAI` 轮转 bit0→bit2、bit1→bit3）。
    pub harvest_flags: BTreeMap<i32, u32>,
    /// 城镇数据：键=town 索引 0..3（`AiTownSpot` 投影）。
    pub towns: BTreeMap<usize, AiTownSpot>,
    /// 守卫点链表（`+0x1c8`；AI8 `FillGuardPosts`/`ReturnGuardPosts`）。
    pub guard_posts: Vec<GuardPost>,
    /// 自杀目标记录（`0xd01c2` 定时器注册前落账；AI8）。
    pub suicide_target: Option<i32>,
    // ===== 英雄回调（`GetHeroId`/`GetHeroLevelAI`；AI3）=====
    /// `cur_hero` 类型 4CC（`GetHeroId` 非变形分支）。
    pub cur_hero_fourcc: u32,
    /// 英雄等级（`GetHeroLevelAI`：`lvl + 2 - pts`）。
    pub hero_level: i32,
    /// 未花技能点（`GetHeroLevelAI`）。
    pub unspent_skill_pts: i32,
    /// 是否变形中（`+0x190` 匹配）。
    pub morph_matches: bool,
    /// 原始英雄 4CC（`+0x18c`；变形中返回）。
    pub original_hero: u32,
    /// `SetProduce` 循环的显式注入面：下一次 `AddProduce` 是否失败（测试/宿主任意控制。）
    pub produce_fail_next: bool,
}

/// 城镇槽数（`town_spot_idx[4]`，E-0330 Q3.4）。
pub const AI_TOWN_SLOTS: usize = 4;

/// `CAiTownSpot` 投影（`'AIts'`：`+0x48` 大厅、`+0x54` 主金矿、`+0x60` 副金矿；
/// E-0330 Q3.4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AiTownSpot {
    pub hall: Option<i32>,
    pub primary_mine: Option<i32>,
    pub secondary_mine: Option<i32>,
    /// 主金矿剩余金量（`CAbilityGoldMine+0x6c`；世界层供给）。
    pub primary_mine_left: i32,
    /// 副金矿剩余金量。
    pub secondary_mine_left: i32,
    /// `TownWithMine` 种族分流探针（世界层供给存活/建造位与 fourCC）。
    pub mine_probe: Option<crate::world_runtime::ai::economy::TownMineProbe>,
}

/// 守卫点节点（`CAiGuardPost`；`+0x34` unit id、`+0x38` subagent、`+0x44` assigned、
/// `+0x48` next；E-0330 增补一 Q3.3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GuardPost {
    pub unit_id: i32,
    pub subagent: Option<i32>,
    pub assigned: i32,
    /// `[unit+0x194]`（`ReturnGuardPosts` 门：`== 0` 才回单）。
    pub return_marker: i32,
}

impl AiPlayerState {
    /// 新建每玩家状态（`CAiPlayer::Create` 初值；E-0330 Q2.2）。
    pub fn new(slot: i32) -> Self {
        let flags = if slot == NEUTRAL_HOSTILE_SLOT {
            FLAG_NEUTRAL_HOSTILE
        } else {
            DEFAULT_FLAGS
        };
        AiPlayerState {
            slot,
            flags,
            replacement_count: 3,
            pause_count: 0,
            hero_levels_code: 0,
            next_expansion_spot: -1,
            town_spot_idx: [-1; AI_TOWN_SLOTS],
            enemy_base_searching: 0,
            enemy_base_list: 0,
            enemy_base_best: -1,
            enemy_base_base: -1,
            enemy_base_slot_a: -1,
            enemy_base_slot_b: -1,
            enemy_base_best_dist_a: 0xF423F,
            enemy_base_best_dist_b: 0xF423F,
            cmds: CmdStack::new(),
            threads: AiThreadSlot::new(),
            cur_thread_idx: -1,
            script_compiled: false,
            vm_instance: 0,
            script_name: None,
            cur_hero: None,
            town_threatened: None,
            alliance_target: None,
            attack_captain: None,
            defense_captain: None,
            hero_skill_callback_pending: false,
            race: 0,
            free_heroes: 0,
            harvest_flags: BTreeMap::new(),
            towns: BTreeMap::new(),
            guard_posts: Vec::new(),
            suicide_target: None,
            cur_hero_fourcc: 0,
            hero_level: 0,
            unspent_skill_pts: 0,
            morph_matches: false,
            original_hero: 0,
            produce_fail_next: false,
        }
    }

    /// `CAiPlayer::Create` 应用难度位（E-0330 Q2.5）。
    pub fn apply_difficulty(&mut self, d: AiDifficulty) {
        if let Some(bit) = d.flag_bit() {
            self.flags |= bit;
        }
    }

    /// 通用位开关 setter（15 枚简单标志；`SetMeleeAI`/`SetCampaignAI` 的 `0x4000`
    /// 极性反转单独走 [`Self::set_melee`]）。
    pub fn set_flag(&mut self, bit: u32, on: bool) {
        if on {
            self.flags |= bit;
        } else {
            self.flags &= !bit;
        }
    }

    pub fn has_flag(&self, bit: u32) -> bool {
        self.flags & bit != 0
    }

    /// `SetMeleeAI` 置 `0x4000`，`SetCampaignAI` 清 `0x4000`（**极性反转**；
    /// E-0330 Q4.1 / C16）。
    pub fn set_melee(&mut self, melee: bool) {
        self.set_flag(FLAG_BITS[13], melee);
    }

    /// `MeleeDifficulty`（E-0330 Q2.5 / B12–B15）。
    pub fn melee_difficulty(&self) -> i32 {
        AiDifficulty::melee_code(self.flags)
    }

    /// `PauseCompAI`：`+0x1d8` **有符号无下限**引用计数（`true→inc`、`false→dec`；
    /// E-0330 Q2.2 / A11）。
    pub fn pause(&mut self, pause: bool) {
        if pause {
            self.pause_count += 1;
        } else {
            self.pause_count -= 1;
        }
    }

    /// `SetReplacementCount`（`+0x1d4`；C18）。
    pub fn set_replacement_count(&mut self, n: i32) {
        self.replacement_count = n;
    }

    /// `SetHeroLevels`（`+0x40`；C19）。
    pub fn set_hero_levels(&mut self, code: u32) {
        self.hero_levels_code = code;
    }

    /// `CAiPlayer::StartScript`（E-0330 Q1.2）：已编译→**二次启动静默忽略**；
    /// 否则记录独立 VM 代号并在槽 0 登记 `"main"` 线程（`code==0`，`FUN_6f89dc10(0)`）。
    /// 三文件单元 `{common.j, common.ai, script}` 由驱动在首跑时装载——本处只登记。
    ///
    /// 返回 `true`＝本次真正启动（首次），`false`＝幂等忽略。
    pub fn start_script(&mut self, vm_instance: u32) -> bool {
        if self.script_compiled {
            return false;
        }
        self.script_compiled = true;
        self.vm_instance = vm_instance;
        self.threads.start(0);
        true
    }

    /// `StartThread`（`code`；满 6 槽静默丢弃）。
    pub fn start_thread(&mut self, code: u32) -> Option<usize> {
        self.threads.start(code)
    }

    /// `GetAiPlayer`（`0x6f88f280`）：有效 AI agent → 本槽，否则 `-1`
    /// （E-0330 B10/B11 由调用方决定有效性）。
    pub fn get_ai_player(&self) -> i32 {
        self.slot
    }

    /// `SetAllianceTarget`（`+0x2a0`；广播至盟友槽 0..11 由世界层负责）。
    pub fn set_alliance_target(&mut self, unit: Option<i32>) {
        self.alliance_target = unit;
    }

    /// `ClearHarvestAI` 位轮转：`bit0(现采金)→bit2(曾采金)` 清 bit0、
    /// `bit1(现采木)→bit3(曾采木)` 清 bit1（E-0330 Q3.1 / D07）。
    pub fn clear_harvest_bits(&mut self) -> Vec<(i32, u32, u32)> {
        let mut out = Vec::new();
        for (&unit, flag) in self.harvest_flags.iter_mut() {
            let before = *flag;
            let mut after = *flag;
            if after & 0x1 != 0 {
                after |= 0x4;
                after &= !0x1;
            }
            if after & 0x2 != 0 {
                after |= 0x8;
                after &= !0x2;
            }
            *flag = after;
            out.push((unit, before, after));
        }
        out
    }

    /// `StopGathering`：清 `+0x2d0` bit0（`0x01`）。
    pub fn stop_gathering(&mut self) {
        self.flags &= !FLAG_BITS[0];
    }

    /// `WaitGetEnemyBase`（`0x6f895be0`）：返回 `+0x2ec`（E-0330 增补一 Q3.6 / W01）。
    pub fn wait_get_enemy_base(&self) -> i32 {
        self.enemy_base_searching
    }

    /// `StartGetEnemyBase` 的槽复位（E-0330 增补一 Q3.6 / E01）。
    pub fn reset_enemy_base_slots(&mut self) {
        self.enemy_base_best = -1;
        self.enemy_base_base = -1;
        self.enemy_base_slot_a = -1;
        self.enemy_base_slot_b = -1;
        self.enemy_base_best_dist_a = 0xF423F;
        self.enemy_base_best_dist_b = 0xF423F;
        self.enemy_base_searching = 1;
    }
}

impl Default for AiPlayerState {
    fn default() -> Self {
        AiPlayerState::new(0)
    }
}
