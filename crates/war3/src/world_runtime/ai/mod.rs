//! E-0330 AI 脚本域 130 native（AI 入口 6 ＋ AI 专属 124）世界运行态。
//!
//! 严格按 `docs/evidence/e0330.md`（契约 AI1–AI5 与增补一契约 AI6–AI8、
//! `E-0211` 未决⑥ 正式闭合、未决 U-AI1..U-AI3 与增补末沿留 1–6）与四份摘要
//! `evidence/summaries/e0330-ai-{natives,deep}-{static,emu}.txt` 落码。
//!
//! 子模块：
//! - [`table`]：130 名权威表（名/签名/入口 VA/所属块/是否在 `common.ai` 声明）；
//! - [`player`]：`AiPlayerState`——三文件编译单元 `{common.j, common.ai, script}` 的
//!   启动登记、独立 VM、6 线程槽、`300,000` op 限额、
//!   `StartMeleeAI ≡ StartCampaignAI` 二次启动幂等忽略、`PauseCompAI` 有符号无下限
//!   引用计数、12 槽 LIFO 命令栈、16 枚 `CAiPlayer+0x2d0` 位开关与难度映射；
//! - [`drive`]：`AiThreadDrive`——线程驱动路径的直跑部分（装单元→独立 VM→
//!   `main` 首跑→返回码落线程）与 `0xd01bf` 显式事件入口；`Run` 的返回码处置、
//!   排程与重启留显式 Pending（E-0330 Q2.3）；
//! - [`captain`]：`CAiCaptain`——5 枚 `+0x6c` 位开关、攻防波 5 组变形别名、
//!   就绪度核 `CaptainReadiness ≡ CaptainReadinessHP`（不计法力，缺员 ×400）；
//! - [`economy`]：采集/生产/升级/计数/费用/城镇/扩张查询与 `SetProduce` 三路分流；
//! - [`tactical`]：AI6–AI8 深层战术面（选址放行门、扩张、野怪营地、队长战术、
//!   齐柏林运输链、心跳分发、守卫点、合并、敌基地、自杀）。
//!
//! **世界反馈边界**：选址几何评分、扩张权重、营地距离/路径成本、编队移动与装载执行、
//! 心跳深体等未取证内部一律经 [`AiTacticalWorld`] 委派或保留 `Pending`/`Unsupported`，
//! 不以合成输入或测试通过宣称原版功能完成。

pub mod captain;
pub mod drive;
pub mod economy;
pub mod nullctx;
pub mod player;
pub mod table;
pub mod tactical;
pub mod timer;

pub use captain::{
    AiCaptain, CaptainSide, CAPTAIN_FLAG_AMPHIBIOUS, CAPTAIN_FLAG_DISABLE_PATHING,
    CAPTAIN_FLAG_FULL, CAPTAIN_FLAG_RETREATING, CAPTAIN_FLAG_SMART_ARTILLERY, CAPTAIN_STATE_ATTACK,
    MISSING_UNIT_PENALTY, MORPH_ALIASES,
};
pub use drive::{
    AiCompiledUnit, AiScriptUnitSource, AiThreadDrive, AiUnitFailure, DriveNote, DrivePhase,
    DriveReport, ReturnCodeDisposition, ThreadDisposition,
};
pub use nullctx::{NullCtxClass, G10_NULLCTX_CLASS_124_SHA1};
pub use timer::{
    ThreadTimerPlan, ThreadTimers, TimerExpiry, AI_THREAD_TIMER_EVENT, TIMER_CHUNK_SECONDS,
    TIMER_MIN_SECONDS, TIMER_MIN_SECONDS_BITS,
};
pub use economy::{
    CostBook, ProduceRoute, TownMineProbe, UpgradeLevelBook, FREE_HERO_START,
    GOLD_MINE_ABIL_LEFT_0X6C,
};
pub use player::{
    AiDifficulty, AiPlayerKey, AiPlayerState, AiThread, AiThreadSlot, AiTownSpot, CmdStack,
    GuardPost, ThreadRunExit, ThreadRunStep, TimerOutcome, AI_CMD_STACK_SLOTS, AI_OP_LIMIT,
    AI_THREAD_SLOTS, AI_TOWN_SLOTS, DEFAULT_FLAGS, FLAG_BITS, FLAG_NEUTRAL_HOSTILE,
    NEUTRAL_HOSTILE_SLOT, PAUSE_RETRY_SECONDS,
};
pub use table::{E0330Family, E0330NativeSpec, E0330_NATIVES, NATIVES_130};
pub use tactical::{
    BuildGate, CampFilter, CreepCampFacts, HeartbeatEvent, MergeDecision, SuicidePlan,
    CREEP_DIST_HYSTERESIS_MAX, CREEP_DIST_HYSTERESIS_MIN, STAGE_RADIUS_THRESHOLD, TOWER_RADIUS,
};

/// 静态探针摘要文件 SHA-256（`evidence/summaries/e0330-ai-natives-static.txt`，35/35）。
pub const E0330_NATIVES_STATIC_SHA256: &str =
    "34d2b1bc1b8dc2b32a41206b1ef8f4e66680c00c7d794a63c566e2f92338f8d8";
/// 真字节探针摘要文件 SHA-256（`evidence/summaries/e0330-ai-natives-emu.txt`，78/78）。
pub const E0330_NATIVES_EMU_SHA256: &str =
    "eff7f702be92ff1e13c27b842a17287aedfc556399004525d870558afe239b5b";
/// 增补一静态探针摘要 SHA-256（`evidence/summaries/e0330-ai-deep-static.txt`，59/59）。
pub const E0330_DEEP_STATIC_SHA256: &str =
    "d1b4baf578902e5a34847644389680c161da13f99ff127f52816f71b603a2ce4";
/// 增补一真字节探针摘要 SHA-256（`evidence/summaries/e0330-ai-deep-emu.txt`，37/37）。
pub const E0330_DEEP_EMU_SHA256: &str =
    "c3f359fc4badf31dad5c04f9b463bdee94d73d5e4676c27747aa020c557b46e7";

/// 入口 VA 指纹（`e0330-ai-natives-static.txt` 规范串逐行排序）。
pub const AI_ENTRY_6_VA_SHA1: &str = "d7d4263fd92acd5e8595ed415a0d5417c406453b";
pub const AI_ONLY_124_VA_SHA1: &str = "26222b6914c383d519dbb4fc80126e870e09e718";
pub const AI_ALL_130_VA_SHA1: &str = "5c2a30a285337142a2f30e02c84f46322d074d59";
/// 增补一深层锚点指纹（`e0330-ai-deep-static.txt`）。
pub const AI_DEEP_NATIVE_ANCHORS_SHA1: &str = "9d7e43d15adddaf5354fc15fab00e28c37acb3d3";

/// 生效 `Scripts\common.ai` 字节数与 SHA-256（War3Patch.mpq，E-0130 覆盖序）。
pub const COMMON_AI_SIZE: usize = 98_429;
pub const COMMON_AI_SHA256: &str =
    "29f51929ff3c09988a77748dbefea319b72b32bf4bb1a5f6997760a621454818";

/// 真运行期 AI 注册块 `0x6f892dc0..0x6f89376b`（124 名，0 桩）。
pub const TRUE_AI_REGISTRAR_START: u32 = 0x6F89_2DC0;
/// 语法/编译校验占位块起点 `0x6f6f5d00`（1291 名全绑空桩 `0x6f70a0c0`）。
pub const SYNTAX_STUB_REGISTRAR_START: u32 = 0x6F6F_5D00;
/// 空桩体 `xor eax,eax; ret`（`33 c0 c3`）。
pub const STUB_FN_VA: u32 = 0x6F70_A0C0;

/// 7 枚 AI Agent RTTI 4CC（`0x6f892d90`）。
pub const AGENT_4CC_PLAYER: u32 = 0x4149_2D31; // 'AI-1' CAiPlayer
pub const AGENT_4CC_UNIT: u32 = 0x4149_2D55; // 'AI-U' CAiUnit
pub const AGENT_4CC_TOWN_SPOT: u32 = 0x4149_7473; // 'AIts' CAiTownSpot
pub const AGENT_4CC_CREEP_SPOT: u32 = 0x4149_6373; // 'AIcs' CAiCreepSpot
pub const AGENT_4CC_GUARD_POST: u32 = 0x4149_6770; // 'AIgp' CAiGuardPost
pub const AGENT_4CC_CAPTAIN: u32 = 0x4149_2D43; // 'AI-C' CAiCaptain
pub const AGENT_4CC_THREAD: u32 = 0x4149_7472; // 'AItr' CAiThread

/// AI 心跳事件 id 带（`0x6f89df90`：`id - 0xd01a0 <= 0x25`）。
pub const EVT_BASE: u32 = 0xD01_A0;
/// `0xd01c4` 属越界→default（立即返 0、零分发）。
pub const EVT_RETRY_BUILD: u32 = 0xD01_C4;
/// `0xd01bf`：线程定时重排（`CAiThread::OnTimer`）。
pub const EVT_THREAD_TIMER: u32 = 0xD01_BF;
/// `0xd01c2`：敌基地扫描 / 自杀定时。
pub const EVT_ENEMY_SCAN: u32 = 0xD01_C2;

/// 命令/订单码常量（native 产品面）。
pub const ORDER_CAPTAIN_HOME: i32 = 0xD0012;
pub const ORDER_ZEP_BOARD: i32 = 0xD004B;
pub const ORDER_GROUP_MOVE_A: i32 = 0xD0196;
pub const ORDER_GROUP_MOVE_B: i32 = 0xD0198;
pub const ORDER_HOLD: i32 = 0xD0014;
pub const ORDER_MERGE_A: i32 = 0xD00AD;
pub const ORDER_MERGE_B: i32 = 0xD021B;
pub const ORDER_SUICIDE: i32 = 0xD000E;

/// 4CC 常量（建造/技能/营地/金矿）。
pub const FOURCC_ZEPPELIN: u32 = 0x6E7A_6570; // 'nzep'
pub const FOURCC_ZEPPELIN_CREATE: i32 = 0x6E67_6164; // 'ngad'
pub const FOURCC_LOAD_ABILITY: u32 = 0x6C73_6541; // 'lseA'
pub const FOURCC_HAUNTED_GOLD_MINE: u32 = 0x7567_6F6C; // 'ugol'
pub const FOURCC_ENTANGLED_GOLD_MINE: u32 = 0x6567_6F6C; // 'egol'
pub const FOURCC_GOLD_MINE: u32 = 0x6E67_6F6C; // 'ngol'
pub const FOURCC_GOLD_ABILITY: u32 = 0x4167_6F6C; // 'Agol'
pub const FOURCC_ENEMY_BASE_CLASS: u32 = 0x6C67_612B; // 'lga+'

/// 世界反馈委派面：AI 深层行为中**未取证内部**（选址评分/扩张权重/营地路径成本/
/// 编队移动/装载执行/心跳深体）经此 trait 交接给世界层，绝不在此伪造结果。
///
/// 默认实现全部返回 `None`/`Pending`（=调用方按 `Pending` 记录，不产数值）。
/// 世界层（E-0250 寻路/E-0256 生产/E-0310 订单/E-0318 单位属性）实现方按已证接口
/// 供给，未接时保持 `Pending`。
pub trait AiTacticalWorld {
    /// 建造选址 `0x6f88f2f0` 评分核（内部未取证——U-AI1）：返回候选点位或 `None`。
    fn score_build_site(&mut self, _ai: AiPlayerKey, _unit_id: i32) -> Option<(f32, f32)> {
        None
    }

    /// 扩张点评估 `0x6f890110` 逐项权重（内部未取证）：返回金矿余量或 `None`。
    fn expansion_gold_left(&mut self, _ai: AiPlayerKey, _spot: i32) -> Option<i32> {
        None
    }

    /// 野怪营地距离/路径成本（接 E-0250 世界位置与寻路层）：返回距离或 `None`。
    fn creep_camp_distance(
        &mut self,
        _ai: AiPlayerKey,
        _unit_x: f32,
        _unit_y: f32,
        _camp_x: f32,
        _camp_y: f32,
    ) -> Option<f32> {
        None
    }

    /// 编队移动执行（接 E-0250 订单层）：消费 `0xd0012`/`0xd0196`/`0xd0198` 等订单。
    fn issue_group_order(&mut self, _ai: AiPlayerKey, _order: i32, _x: f32, _y: f32) -> bool {
        false
    }

    /// 装载/运输执行（接 E-0250）：消费 `0xd004b` 上船单。
    fn issue_transport_order(&mut self, _ai: AiPlayerKey, _unit: i32, _order: i32) -> bool {
        false
    }

    /// 敌基地候选扫描回调 `0x6f89b540`/`0x6f897cc0`（内部未取证）：返回最佳基地或 `None`。
    fn scan_enemy_base(&mut self, _ai: AiPlayerKey) -> Option<i32> {
        None
    }

    /// 自杀/自杀群回调 `0x6f8ac550`（内部未取证）：返回是否已下发。
    fn suicide_target(&mut self, _ai: AiPlayerKey, _target: i32) -> bool {
        false
    }
}

/// 空委派适配器：全部 `Pending`（未接世界层时的显式缺省）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TacticalWorldAdapter;
impl AiTacticalWorld for TacticalWorldAdapter {}

/// AI 域聚合根——`ai_natives` 唯一读写面。
///
/// 持有：每玩家 [`AiPlayerState`]（含线程/命令栈/标志/城镇/守卫点）、
/// 攻防队长 [`AiCaptain`]、成本簿 [`CostBook`]／升级簿 [`UpgradeLevelBook`]、
/// 全局运行期常量（阶段半径 `[0x6fbf1930]`、世界运行门 `[world+0x3e0]`）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AiWorldState {
    pub players: std::collections::BTreeMap<AiPlayerKey, AiPlayerState>,
    pub attack_captain: AiCaptain,
    pub defense_captain: AiCaptain,
    pub cost_book: CostBook,
    pub upgrade_book: UpgradeLevelBook,
    /// 阶段半径全局常量 `[0x6fbf1930]`（运行期 cell；缺省 0.0 需宿主注入）。
    pub stage_radius: f32,
    /// 世界运行门 `[0x6fbe4238 + 0x3e0]`（缺省 false）。
    pub world_running: bool,
    /// VM 代号分发序（每玩家独立 VM；`AiPlayerState::start_script` 消费）。
    pub next_vm_instance: u32,
    /// 当前执行线程所属 AI 玩家槽（原版 `[0x6fbf1854]→CAiThread+0x2c` 的**读方**
    /// 产品面：`GetAiPlayer`／`SetNewHeroes`／`WaitGetEnemyBase` 等桥在 native 调用窗
    /// 内读它）。写方＝[`drive::AiThreadDrive`] 的运行窗（进入置、退出恢复）；
    /// 引擎 `[0x6fbf1854]` 的写站未取证（任务记录 G4），不在此宣称等价。
    pub current_slot: Option<i32>,
    /// `UnitInvis` 视野可见性探针（键=单位句柄；缺省不可见→视为可见，世界层供给）。
    pub visibility_probe: std::collections::BTreeMap<i32, bool>,
    /// `IsTowered` 半径内可攻建筑计数探针（键=单位句柄；世界层供给）。
    pub tower_probe: std::collections::BTreeMap<i32, i32>,
    // ===== 经济查询显式输入面（世界层/科技树供给；缺省零态）=====
    /// `CountQueued`（键=(AI 槽, unit id)；`CAiPlayer::CountQueued` 产品面）。
    pub queued: std::collections::BTreeMap<(i32, i32), i32>,
    /// `GetTechCount`（键=(AI 槽, id, mask)；mask ∈ {0x30 已完成, 0x36 队列}）。
    pub tech_count: std::collections::BTreeMap<(i32, i32, i32), i32>,
    /// `CountTownUnits`（键=(AI 槽, town, unit id, only_done)）。
    pub town_unit_counts: std::collections::BTreeMap<(i32, i32, i32), i32>,
    /// `CountMerging`（键=AI 槽）。
    pub count_merging: std::collections::BTreeMap<i32, i32>,
    /// `GetExpansionX/Y` 的当前扩张点坐标（`None`＝无扩张 → 返 -1）。
    pub expansion_spot: Option<(f32, f32)>,
    /// 采集下发记录（审计面；`HarvestGold/Wood` → `AddHarvest(town, peons, is_gold)`）。
    pub harvest_log: Vec<(i32, i32, i32, u32)>,
    /// `ClearHarvestAI` 位轮转记录（审计面）。
    pub clear_harvest_log: Vec<(i32, u32, u32)>,
    /// 野怪营地普查表（`GetCreepCamp` 数据源；世界层供给）。
    pub creep_camps: Vec<crate::world_runtime::ai::CreepCampFacts>,
    /// `AddProduce` 下发记录（审计面；FillGuardPosts/SetProduce）。
    pub produce_calls: Vec<(i32, i32, i32, i32)>,
    /// 守卫点回单记录（审计面）。
    pub return_orders: Vec<(i32, i32, i32)>,
    /// `PurchaseZeppelin` 齐柏林句柄分发序。
    pub next_zeppelin_handle: i32,
    /// 阶段内谓词（`0x6f8a8390` 结果；世界层供给）。
    pub stage_active: bool,
    /// 单位句柄→新生句柄（`0x6f2651d0(unit,0)` 产品面；世界层供给表）。
    pub unit_handle_map: std::collections::BTreeMap<i32, i32>,
    /// 句柄查询结果表（键=(AI 槽, native 名)；`GetBuilding`/`GetEnemyBase` 等）。
    pub handle_queries: std::collections::BTreeMap<(i32, String), i32>,
    /// 订单请求队列（`(槽, 订单码, 参 A, 参 B)`；ConvertUnits/自杀/剔除 等交世界层）。
    pub order_requests: Vec<(i32, i32, i32, i32)>,
    /// `CreepsOnMap` 显式输入（中立敌对单位存在性；世界层供给）。
    pub creeps_on_map: bool,
    /// `IgnoredUnits` 计数（键=AI 槽；世界层供给）。
    pub ignored_units: std::collections::BTreeMap<i32, i32>,
}

impl AiWorldState {
    pub fn new() -> Self {
        AiWorldState::default()
    }

    /// 取或建每玩家状态（惰性；`CAiPlayer::Create` 初值）。
    pub fn player(&mut self, slot: i32) -> &mut AiPlayerState {
        self.players
            .entry(slot)
            .or_insert_with(|| AiPlayerState::new(slot))
    }

    pub fn player_if(&self, slot: i32) -> Option<&AiPlayerState> {
        self.players.get(&slot)
    }

    /// `StartCampaignAI ≡ StartMeleeAI`（E-0330 Q1 关键勘正：`0x6f895040` 从不读
    /// `is_melee`）——两入口**完全等价**，只做 `StartScript` 并返回是否首次启动。
    ///
    /// `script`＝脚本名实参（`FUN_6f8a0b00(param_1)`）；本处只登记启动请求，
    /// 线程首跑由驱动在宿主 run／帧泵返回后推进。VM 代号自 1 起——引擎实例句柄
    /// 非零才启线程（在档 `StartScript` 伪码 `[+0x24c] != 0 → FUN_6f89dc10(0)`），
    /// 0 留作「未创建」。
    pub fn start_ai_script(&mut self, slot: i32, script: Option<String>) -> bool {
        let vm = self.next_vm_instance.wrapping_add(1);
        let started = {
            let p = self.player(slot);
            if p.start_script(vm) {
                p.script_name = script;
                true
            } else {
                false
            }
        };
        if started {
            self.next_vm_instance = self.next_vm_instance.wrapping_add(1);
        }
        started
    }

    /// `SetSmartArtillery`：**双队长**同置 bit `0x800`（E-0330 Q4.1 / C20）。
    pub fn set_smart_artillery(&mut self, on: bool) {
        self.attack_captain.set_smart_artillery(on);
        self.defense_captain.set_smart_artillery(on);
    }

    /// `GetMinesOwned`/`GetGoldOwned`：4 城 × 2 矿汇总（(矿数, 总金量)）。
    pub fn mines_and_gold(&self) -> (i32, i32) {
        let mut slot_mines = [[None; 2]; crate::world_runtime::ai::AI_TOWN_SLOTS];
        let Some(p) = self.current_slot.and_then(|s| self.player_if(s)) else {
            return economy::mines_and_gold(&slot_mines);
        };
        for (idx, town) in &p.towns {
            if *idx < crate::world_runtime::ai::AI_TOWN_SLOTS {
                if town.primary_mine.is_some() {
                    slot_mines[*idx][0] = Some(town.primary_mine_left);
                }
                if town.secondary_mine.is_some() {
                    slot_mines[*idx][1] = Some(town.secondary_mine_left);
                }
            }
        }
        economy::mines_and_gold(&slot_mines)
    }

    /// 句柄查询（`GetBuilding` 等；缺省 `None`＝世界层未供给）。
    pub fn handle_query(&self, slot: i32, name: &str) -> Option<i32> {
        self.handle_queries.get(&(slot, name.to_string())).copied()
    }

    /// 句柄查询显式注入（世界层供给面）。
    pub fn set_handle_query(&mut self, slot: i32, name: &str, handle: i32) {
        self.handle_queries.insert((slot, name.to_string()), handle);
    }

    /// `GetCreepCamp` 命中单位→句柄（`0x6f2651d0(unit, 0)`；缺省返单位本身）。
    pub fn handle_for_unit(&self, unit: i32) -> i32 {
        self.unit_handle_map.get(&unit).copied().unwrap_or(unit)
    }

    /// `TownWithMine` 探针表（按城镇序；世界层供给存活/建造位，缺省 `None`）。
    pub fn town_mine_probes(&self, slot: i32) -> Vec<Option<economy::TownMineProbe>> {
        let mut out = vec![None; crate::world_runtime::ai::AI_TOWN_SLOTS];
        if let Some(p) = self.player_if(slot) {
            for (idx, town) in &p.towns {
                if let Some(probe) = town.mine_probe {
                    if *idx < out.len() {
                        out[*idx] = Some(probe);
                    }
                }
            }
        }
        out
    }
}
