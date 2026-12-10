//! 生产机械核心（E-0256 消费刀；纯消费零新取证，2026-11-18）。
//!
//! 可执行转录（e0256.md §二/§三/§五）：训练门序 [`train_gate`]
//! （FUN_6f3dffd0 六站+FUN_6f3e1c30 内四门——返码 {2,0xdd,0x20,0xb7,8,9,0}）
//! ×训练队列结构 [`TrainingQueue`]（CAbilityQueue 构造常量：容量 7+第二
//! 队列 7；建造/研究=单槽哨兵）×验价站 [`verify_cost`]（FUN_6f3dc780：
//! 现量/10 对金价/木价分层+Queue A 键特例 FUN_6f3dca00）×资源格
//! [`ResourceCells`]（state+0x80+i*0x10 格系：金 id9/+0x110、木 id10/
//! +0x120、食物占用 id1/+0x90；存储=显示×10、写钳 10⁷）×扣账原语
//! [`deduct`]（FUN_6f23db90 四支：0 扣短路/汇报百分比支/同盟分享支/
//! 单次写回+尾部统计）。
//!
//! 未闭边界（结构化，不猜不吞）：
//! - **训练/建造/研究的真扣账时机**（e0256 §5.4：db10/db50 65+32 caller
//!   零命中生产链——上层 0x6f1e90d0/FUN_6f651920 未分段=沿留②）——本模型
//!   验价与扣账分体（「先门→后扣」惯用形=调用方编排）；
//! - 槽写入站未定位（§9 负观察②）——入队写面=调用方显式；
//! - 同盟分享表（state+0x1e4 两列百分比）与统计计数（FUN_6f249140
//!   key 0x11/0x12/0x0e 族）=journal 承载不推导值域；
//! - 人口三站/科技前置两表/12 事件类=后续刀。

// ===== 常量锚（e0256.md §二/§三/§五） =====

/// 训练门序体（Queue +0x320）。
pub const FN_TRAIN_GATE: u32 = 0x6f3d_ffd0;
/// 真推入体（门序链尾：四门+验价站）。
pub const FN_TRAIN_PUSH: u32 = 0x6f3e_1c30;
/// 验价站（三族同体 FUN_6f3dc780；Queue 多一层 A 键特例=FUN_6f3dca00）。
pub const FN_VERIFY_COST: u32 = 0x6f3d_c780;
/// 扣账原语四支体（FUN_6f23db90；金 db10/木 db50 为 ×10/÷10 包装）。
pub const FN_DEDUCT: u32 = 0x6f23_db90;
/// CAbilityQueue 构造（容量常量直证）。
pub const FN_QUEUE_CTOR: u32 = 0x6f3c_c1f0;
/// 训练队列容量（构造 +0xa0=7；第二队列 +0x118=7）。
pub const QUEUE_CAPACITY: usize = 7;
/// 资源格：食物占用（id=1→state+0x90；FUN_6f23dac0 直证）。
pub const CELL_ID_FOOD_USED: u32 = 1;
/// 资源格：金（id=9→state+0x110；(id+0x10)<<4 对应）。
pub const CELL_ID_GOLD: u32 = 9;
/// 资源格：木（id=10→state+0x120）。
pub const CELL_ID_LUMBER: u32 = 10;
/// 写入钳（10⁷——CMP 0x989680 直证；存储域=显示值×10）。
pub const STORE_CLAMP: i64 = 10_000_000;

/// 训练门序返码（§二表）。
pub mod train_ret {
    /// 受理（验价过+推入）。
    pub const OK: u32 = 0;
    /// 单类预门（非 0xd0008/0xd000a 订单族）。
    pub const NOT_TRAIN_ORDER: u32 = 2;
    /// 归属/资格/清单/等级上限/前置/单位级门。
    pub const REJECTED: u32 = 0xdd;
    /// 容量门（第 7 槽 +0xbc 非空）。
    pub const QUEUE_FULL: u32 = 0x20;
    /// 生产态不符（vt+0x304==0）。
    pub const WRONG_STATE: u32 = 0xb7;
    /// 金不足（现量/10 < 金价）。
    pub const NO_GOLD: u32 = 8;
    /// 木不足。
    pub const NO_LUMBER: u32 = 9;
}

// ===== 训练队列（§三 构造常量） =====

/// 训练队列模型（+0x94 头三字/+0xa0 容量/+0xa4 起 7 槽；第二队列
/// +0x118 容量/+0x11c 起 7 槽；建造/研究类无容量常量=单槽哨兵语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrainingQueue {
    /// 主队列 7 槽（槽 0 在 +0xa4；None=空）。
    pub slots: [Option<u32>; QUEUE_CAPACITY],
    /// 第二队列 7 槽（+0x11c）。
    pub second: [Option<u32>; QUEUE_CAPACITY],
}

impl Default for TrainingQueue {
    fn default() -> Self {
        Self {
            slots: [None; QUEUE_CAPACITY],
            second: [None; QUEUE_CAPACITY],
        }
    }
}

impl TrainingQueue {
    /// 槽 0 占用谓词（FUN_6f3ff8c0：`return *(int*)(ECX+0xa4)!=0`）。
    pub fn slot0_occupied(&self) -> bool {
        self.slots[0].is_some()
    }

    /// 容量门读数（门序第 5 站：槽 +0xbc〔第 7 槽〕非空→0x20）。
    pub fn is_full(&self) -> bool {
        self.slots[QUEUE_CAPACITY - 1].is_some()
    }
}

// ===== 验价站（§5.1） =====

/// 验价输入（三族分支的金/木价对+现量——族分支体=数据域读数显式供给）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CostPair {
    /// 金价（显示域）。
    pub gold: i32,
    /// 木价（显示域）。
    pub lumber: i32,
}

/// A 键特例门（FUN_6f3dca00 Queue 附加层：`(id>>0x18)-0x41 < 0x1a` 且
/// 现金>0 → 直接返 0——id 高字节 ∈'A'..'Z' 族免验）。
pub fn a_key_bypass(target_id: u32, gold_display: i32) -> bool {
    (target_id >> 0x18).wrapping_sub(0x41) < 0x1a && gold_display > 0
}

/// 验价站（FUN_6f3dc780：`现量=存储/10`；`现量<金价→8`；`<木价→9`；
/// 否则 0。**只判不扣**——全链无写点）。
pub fn verify_cost(gold_stored: i64, lumber_stored: i64, cost: CostPair) -> u32 {
    if gold_stored / 10 < cost.gold as i64 {
        return train_ret::NO_GOLD;
    }
    if lumber_stored / 10 < cost.lumber as i64 {
        return train_ret::NO_LUMBER;
    }
    train_ret::OK
}

// ===== 资源格与扣账（§5.2/§5.3） =====

/// 玩家资源格组（金 id9/木 id10/食物占用 id1；存储=显示×10、写钳 10⁷）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceCells {
    /// 金（存储域）。
    pub gold: i64,
    /// 木（存储域）。
    pub lumber: i64,
    /// 食物占用（存储域；格 id=1）。
    pub food_used: i64,
}

impl Default for ResourceCells {
    fn default() -> Self {
        Self {
            gold: 0,
            lumber: 0,
            food_used: 0,
        }
    }
}

impl ResourceCells {
    /// 格读数（FUN_6f039860：格→句柄表解析→值对象+0x78——模型=直存）。
    pub fn cell(&self, id: u32) -> i64 {
        match id {
            CELL_ID_GOLD => self.gold,
            CELL_ID_LUMBER => self.lumber,
            CELL_ID_FOOD_USED => self.food_used,
            _ => 0,
        }
    }

    /// 格写（FUN_6f039900+钳：值变更通知 FUN_6f10d5d0(old,0)=journal 承载；
    /// 钳形 `CMP 0x989680`/`NOT EDX;AND`）。
    pub fn write_cell(&mut self, id: u32, value: i64, journal: &mut Vec<String>) {
        let clamped = value.clamp(-STORE_CLAMP, STORE_CLAMP);
        let old = self.cell(id);
        match id {
            CELL_ID_GOLD => self.gold = clamped,
            CELL_ID_LUMBER => self.lumber = clamped,
            CELL_ID_FOOD_USED => self.food_used = clamped,
            _ => return,
        }
        if old != clamped {
            journal.push(format!("cell{id}_changed:{old}->{clamped}"));
        }
    }

    /// 扣账原语（FUN_6f23db90 四支；金/木包装 db10/db50=`amount×10` 入/
    /// `÷10` 返——模型直接以显示域 amount 供给，内部 ×10）。
    ///
    /// 支序：`amount==0` 短路（零写零通知）；`report≠0` 汇报支
    /// 〔`(现量/1)*amount/100` 百分比形+track 统计——百分比域=journal〕；
    /// `share≠0` 同盟分享支〔逐槽递归余量分配——表值域未证=本模型单槽
    /// 形（无盟友=份额 0）〕；单次写回；尾部统计（key id+0xe 族=journal）。
    /// 返=写回后余量（显示域 ÷10）。
    pub fn deduct(
        &mut self,
        id: u32,
        amount: i32,
        report: bool,
        share: bool,
        journal: &mut Vec<String>,
    ) -> i32 {
        if amount == 0 {
            return 0; // 0 扣短路返 0（`TEST ESI,ESI; JNZ; XOR EAX,EAX; RET`）。
        }
        let stored_amount = amount as i64 * 10;
        let current = self.cell(id);
        let mut delta = stored_amount;
        if report {
            // 汇报支：(现量/1)*amount/100（IDIV 1+IMUL /100 魔数形）。
            delta = current / 1 * stored_amount / 100 / 10 * 10;
            journal.push(format!("report{id}:{}", delta));
            journal.push(format!("stat{:02x}", id + 0x10));
        }
        if share {
            // 同盟分享支（模型=无盟友单槽形：份额 0=全额自扣）。
            journal.push(format!("share{id}"));
        }
        let new_value = (current + delta).clamp(-STORE_CLAMP, STORE_CLAMP);
        self.write_cell(id, new_value, journal);
        journal.push(format!("stat{:02x}:tail", id + 0x0e));
        (self.cell(id) / 10) as i32
    }
}

// ===== 训练门序（§二） =====

/// 门序读数面（各站的底层域读数=显式输入——族数据域体未逐不推导）。
#[derive(Debug, Clone, Copy)]
pub struct TrainGateInputs {
    /// 订单 id（第 1 站：非 0xd0008/0xd000a→2）。
    pub order_id: u32,
    /// 归属门（owner->vt+0xec 解析在场）。
    pub owner_resolved: bool,
    /// 生产资格（FUN_6f4004d0）。
    pub production_qualified: bool,
    /// 可生产清单命中（vt+0x33c 清单含目标 id）。
    pub in_build_list: bool,
    /// 等级上限门（FUN_6f6ad2e0<=FUN_6f6ac3c0→拒）。
    pub level_cap_reached: bool,
    /// 前置查询（FUN_6f248ab0(id,2,1)≠0→拒）。
    pub prerequisite_failed: bool,
    /// 单位级门（vt+0x308(id)==0→拒）。
    pub unit_level_gate: bool,
    /// 生产态门（vt+0x304(id)==0→0xb7）。
    pub production_state_ok: bool,
}

/// 训练门序（FUN_6f3dffd0 六站+FUN_6f3e1c30 四门全转录）。
///
/// 序：①单类预门（非训练族订单→2）→②归属（0xdd）→③资格（0xdd）→
/// ④清单未命中（0xdd）→⑤容量门（queue.is_full→0x20）→⑥族分支入
/// 推入体：等级上限→前置→单位级（0xdd）→生产态（0xb7）→验价站
/// 〔Queue=A 键特例+分层；金 8/木 9〕→0。
pub fn train_gate(
    input: &TrainGateInputs,
    queue: &TrainingQueue,
    cells: &ResourceCells,
    cost: CostPair,
) -> u32 {
    if input.order_id != 0xd0008 && input.order_id != 0xd000a {
        return train_ret::NOT_TRAIN_ORDER;
    }
    if !input.owner_resolved {
        return train_ret::REJECTED;
    }
    if !input.production_qualified {
        return train_ret::REJECTED;
    }
    if !input.in_build_list {
        return train_ret::REJECTED;
    }
    if queue.is_full() {
        return train_ret::QUEUE_FULL;
    }
    // 推入体四门。
    if input.level_cap_reached {
        return train_ret::REJECTED;
    }
    if input.prerequisite_failed {
        return train_ret::REJECTED;
    }
    if !input.unit_level_gate {
        return train_ret::REJECTED;
    }
    if !input.production_state_ok {
        return train_ret::WRONG_STATE;
    }
    // 验价站（Queue A 键特例层）。
    let gold_display = (cells.gold / 10) as i32;
    if a_key_bypass(0, gold_display) {
        // 目标 id 高字节 'A'..'Z' 族免验——调用方传 target_id 供判；本形
        // 以 0（非 A 族）保守恒不触发；真形见 train_gate_with_target。
    }
    verify_cost(cells.gold, cells.lumber, cost)
}

/// 训练门序（含 A 键特例目标 id 形——FUN_6f3dca00 Queue 层完整面）。
pub fn train_gate_with_target(
    input: &TrainGateInputs,
    queue: &TrainingQueue,
    cells: &ResourceCells,
    cost: CostPair,
    target_id: u32,
) -> u32 {
    if input.order_id != 0xd0008 && input.order_id != 0xd000a {
        return train_ret::NOT_TRAIN_ORDER;
    }
    if !input.owner_resolved || !input.production_qualified || !input.in_build_list {
        return train_ret::REJECTED;
    }
    if queue.is_full() {
        return train_ret::QUEUE_FULL;
    }
    if input.level_cap_reached || input.prerequisite_failed || !input.unit_level_gate {
        return train_ret::REJECTED;
    }
    if !input.production_state_ok {
        return train_ret::WRONG_STATE;
    }
    let gold_display = (cells.gold / 10) as i32;
    if a_key_bypass(target_id, gold_display) {
        return train_ret::OK; // A 键特例：现金>0 即免验。
    }
    verify_cost(cells.gold, cells.lumber, cost)
}

// ===== 人口（§六；e0256.md 面⑥） =====

/// 人口增减（FUN_6f23dac0 全式：cell=state+0x90 读→+delta→写；
/// **峰值只升不降**——`state+0x24c = max(峰值, 新值)`〔JBE skip 形〕。
/// **域勘正（2026-11-18 economy 消费刀）**：汇编 `ADD EAX,[EBP+8]` 直加
/// 无缩放——食物格=RAW 显示域（E-0256 §6「内部 ×10」句系推断性笔误；
/// E-0245 §6 ×10 四态={0xf,0x10}∪{1,2}，食物 4/5 不在其列，
/// GetPlayerState 读侧恒等互证）。无钳。
pub fn food_delta(cells: &mut ResourceCells, delta: i32, peak_stored: &mut i64) -> i32 {
    cells.food_used += delta as i64;
    if cells.food_used > *peak_stored {
        *peak_stored = cells.food_used; // 峰值记录（CMP/JBE skip——只升不降）。
    }
    cells.food_used as i32
}

/// 单位类型粮耗/粮产查表（FUN_6f662900/6f662960：哈希表 DAT_6fbec48c
/// 节点 {+0x14 类型 id,+0x5c used,+0x60 made}；**miss→0**）。
pub fn unit_food(table: &std::collections::BTreeMap<u32, (i32, i32)>, type_id: u32) -> (i32, i32) {
    table.get(&type_id).copied().unwrap_or((0, 0))
}

/// SetUnitUseFood（0x6f1f7b40：归属→粮耗→food_delta(±used)）——
/// **幂等门=unit+0x64 bit 0x200**：位翻转才传导；置/清同时改 bit 0x100
/// （`|0x300` / `&!0x300`）。返回是否传导。
pub fn set_unit_use_food(
    unit_flags_64: &mut u32,
    use_food: bool,
    food_used_display: i32,
    cells: &mut ResourceCells,
    peak_stored: &mut i64,
) -> bool {
    let bit = 0x200u32;
    let already = *unit_flags_64 & bit != 0;
    if already == use_food {
        return false; // 幂等门：位无翻转零传导。
    }
    if use_food {
        *unit_flags_64 |= 0x300; // 0x200|0x100 同置。
        food_delta(cells, food_used_display, peak_stored);
    } else {
        *unit_flags_64 &= !0x300;
        food_delta(cells, -food_used_display, peak_stored);
    }
    true
}

// ===== 科技树前置（§七；e0256.md 面⑦） =====

/// 科技容器（FUN_6f211930 GetOrAdd：{mask@+0x28, table@+0x20}哈希表；
/// 新建节点按三族写类旗标 `+0x30 |= 2/4/8`——FUN_6f6ace60/6f32df80/
/// 6f66ec30）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TechTree {
    /// 条目（键=techId；值=旗标 +0x30）。
    pub entries: std::collections::BTreeMap<u32, u32>,
}

/// 三族类旗标（新建节点写面）。
pub mod tech_flags {
    /// FUN_6f6ace60 族（单位线）。
    pub const CLASS_UNIT_LINE: u32 = 2;
    /// FUN_6f32df80 族（建造线）。
    pub const CLASS_BUILD_LINE: u32 = 4;
    /// FUN_6f66ec30 族（升级/研究线）。
    pub const CLASS_UPGRADE_LINE: u32 = 8;
    /// 传播门：置=跳过依赖表遍历。
    pub const PROP_SKIP_DEPS: u32 = 0x20;
    /// 传播门：置=遍历第二表。
    pub const PROP_SECOND_TABLE: u32 = 8;
    /// 第二表递归时补写。
    pub const PROP_SECOND_MARK: u32 = 2;
}

impl TechTree {
    /// GetOrAdd（FUN_6f211930(techId, createIfMissing)：miss 且 create→
    /// 新节点写类旗标）。返回条目旗标（None=缺席且不建）。
    pub fn get_or_add(&mut self, tech_id: u32, create: bool, class_flag: u32) -> Option<u32> {
        if let Some(v) = self.entries.get(&tech_id) {
            return Some(*v);
        }
        if !create {
            return None;
        }
        self.entries.insert(tech_id, class_flag);
        Some(class_flag)
    }

    /// 前置传播（FUN_6f215f40(techId, flags)：`flags&0x20==0` 时遍历
    /// **依赖表**递归（flags 保持）；`flags&8` 时再遍历**第二表**递归
    /// （flags|=2）。依赖/第二表=调用方显式供给（requirements 数据源=
    /// 沿留⑤）。返回被访问的 (techId, 递归 flags) 序（journal 承载）。
    pub fn propagate(
        &mut self,
        tech_id: u32,
        flags: u32,
        deps_of: &dyn Fn(u32) -> Vec<u32>,
        second_of: &dyn Fn(u32) -> Vec<u32>,
        visited: &mut Vec<(u32, u32)>,
    ) {
        visited.push((tech_id, flags));
        if flags & tech_flags::PROP_SKIP_DEPS == 0 {
            for dep in deps_of(tech_id) {
                self.propagate(dep, flags, deps_of, second_of, visited);
            }
        }
        if flags & tech_flags::PROP_SECOND_TABLE != 0 {
            let sub = flags | tech_flags::PROP_SECOND_MARK;
            for dep in second_of(tech_id) {
                self.propagate(dep, sub, deps_of, second_of, visited);
            }
        }
    }
}

// ===== 建造入口与事件类锚（§四/§八；e0256.md 面④/⑧） =====

/// 建造验收放行码（IssueBuildOrderById 0x6f1e8fd0：FUN_6f651920 返回
/// **仅 0 或 0x45 两码放行**，其余全吞；15KB 体验收未分体=沿留②——
/// 扣费/前置/占地落点在体内未裁）。
pub mod build_accept {
    /// 受理。
    pub const OK: u32 = 0;
    /// 第二放行码（语义=验收体内部态，未裁）。
    #[allow(non_upper_case_globals)] // 名内嵌原版放行码字面 0x45
    pub const PASS_0x45: u32 = 0x45;
}

/// 建造入口门（IssueBuildOrderById 首段：验收码 ∈{0,0x45} 才走推入
/// 原语链 FUN_6f680620〔E-0250 域〕→**人口表侧记一次** FUN_6f662bf0
/// →返 1；推入非零或验收吞=返 0）。
pub fn build_order_gate(acceptance_code: u32, push_result: u32) -> bool {
    if acceptance_code != build_accept::OK && acceptance_code != build_accept::PASS_0x45 {
        return false; // 其余全吞（native 返 0）。
    }
    push_result == 0
}

/// 生产事件类 12 锚（§八表：起/完/取消 × 训练/建造/升级/研究——
/// vtable/构造区/三引用站；纯锚面，行为体=后续取证）。
pub mod prod_events {
    /// CPlayerUnitTrainStart。
    pub const TRAIN_START_VT: u32 = 0x6f97_275c;
    /// CPlayerUnitTrainFinish。
    pub const TRAIN_FINISH_VT: u32 = 0x6f97_2854;
    /// CPlayerUnitTrainCancel。
    pub const TRAIN_CANCEL_VT: u32 = 0x6f97_27d8;
    /// CPlayerUnitConstructStart。
    pub const CONSTRUCT_START_VT: u32 = 0x6f97_2094;
    /// CPlayerUnitConstructFinish。
    pub const CONSTRUCT_FINISH_VT: u32 = 0x6f97_2110;
    /// CPlayerUnitConstructCancel。
    pub const CONSTRUCT_CANCEL_VT: u32 = 0x6f97_218c;
    /// CPlayerUnitUpgradeStart。
    pub const UPGRADE_START_VT: u32 = 0x6f97_2284;
    /// CPlayerUnitUpgradeFinish。
    pub const UPGRADE_FINISH_VT: u32 = 0x6f97_2300;
    /// CPlayerUnitUpgradeCancel。
    pub const UPGRADE_CANCEL_VT: u32 = 0x6f97_237c;
    /// CPlayerUnitResearchStart。
    pub const RESEARCH_START_VT: u32 = 0x6f97_24f0;
    /// CPlayerUnitResearchFinish（e0256.md §八表）。
    pub const RESEARCH_FINISH_VT: u32 = 0x6f97_256c;
    /// CPlayerUnitResearchCancel（e0256.md §八表）。
    pub const RESEARCH_CANCEL_VT: u32 = 0x6f97_25e8;

    /// 生产事件键基址（key = 0x80200 + common.j 枚举；E-0256 增补八 §8.5）。
    pub const EVENT_KEY_BASE: u32 = 0x80200;
    /// 英雄复活开始事件键（排程站三臂 `0x6f4184a0` → `0x6f65cf30`）。
    pub const EVENT_UNIT_HERO_REVIVE_START_KEY: u32 = 0x80251;
    /// 英雄复活开始发射站。
    pub const FN_EMIT_HERO_REVIVE_START: u32 = 0x6f65_cf30;
    /// 十一座发射站共同的事件订阅查询门（`push <key>; mov ecx,<owner|unit>; call 0x6f0566d0`）。
    pub const FN_EVENT_SUBSCRIBE_GATE: u32 = 0x6f05_66d0;
    /// 十一座发射站共同的事件广播终站（世界侧消费者归未决 U-PO1）。
    pub const FN_EVENT_BROADCAST: u32 = 0x6f65_d6e0;

    /// 单座生产事件发射站锚（E-0256 增补八 §8.5：key = 0x80200 + enum_id）。
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ProdEventEmission {
        /// 事件键（`0x80240..=0x8024a`）。
        pub key: u32,
        /// `common.j` 事件枚举值（`64..=74`）。
        pub enum_id: u32,
        /// 事件名称（`EVENT_UNIT_*`）。
        pub name: &'static str,
        /// 发射站函数入口 VA。
        pub emitter_va: u32,
        /// 静态直调主要调用站 VA（`None` = 经 jmp/间接调用）。
        pub primary_caller_va: Option<u32>,
    }

    /// 十一座生产事件发射站完整表（E-0256 增补八 §8.5；0x80240..=0x8024a）。
    pub const PROD_EVENT_EMITTERS: [ProdEventEmission; 11] = [
        ProdEventEmission {
            key: 0x80240,
            enum_id: 64,
            name: "EVENT_UNIT_CONSTRUCT_CANCEL",
            emitter_va: 0x6f65_ddf0,
            primary_caller_va: None,
        },
        ProdEventEmission {
            key: 0x80241,
            enum_id: 65,
            name: "EVENT_UNIT_CONSTRUCT_FINISH",
            emitter_va: 0x6f65_df00,
            primary_caller_va: Some(0x6f40_a762),
        },
        ProdEventEmission {
            key: 0x80242,
            enum_id: 66,
            name: "EVENT_UNIT_UPGRADE_START",
            emitter_va: 0x6f66_0350,
            primary_caller_va: Some(0x6f58_833f),
        },
        ProdEventEmission {
            key: 0x80243,
            enum_id: 67,
            name: "EVENT_UNIT_UPGRADE_CANCEL",
            emitter_va: 0x6f66_0110,
            primary_caller_va: Some(0x6f58_9e92),
        },
        ProdEventEmission {
            key: 0x80244,
            enum_id: 68,
            name: "EVENT_UNIT_UPGRADE_FINISH",
            emitter_va: 0x6f66_0230,
            primary_caller_va: Some(0x6f58_a011),
        },
        ProdEventEmission {
            key: 0x80245,
            enum_id: 69,
            name: "EVENT_UNIT_TRAIN_START",
            emitter_va: 0x6f65_fff0,
            primary_caller_va: Some(0x6f41_878a),
        },
        ProdEventEmission {
            key: 0x80246,
            enum_id: 70,
            name: "EVENT_UNIT_TRAIN_CANCEL",
            emitter_va: 0x6f65_fdb0,
            primary_caller_va: Some(0x6f3d_d937),
        },
        ProdEventEmission {
            key: 0x80247,
            enum_id: 71,
            name: "EVENT_UNIT_TRAIN_FINISH",
            emitter_va: 0x6f65_fed0,
            primary_caller_va: Some(0x6f3f_0733),
        },
        ProdEventEmission {
            key: 0x80248,
            enum_id: 72,
            name: "EVENT_UNIT_RESEARCH_START",
            emitter_va: 0x6f65_f080,
            primary_caller_va: Some(0x6f41_8743),
        },
        ProdEventEmission {
            key: 0x80249,
            enum_id: 73,
            name: "EVENT_UNIT_RESEARCH_CANCEL",
            emitter_va: 0x6f65_ee40,
            primary_caller_va: Some(0x6f3d_d88e),
        },
        ProdEventEmission {
            key: 0x8024a,
            enum_id: 74,
            name: "EVENT_UNIT_RESEARCH_FINISH",
            emitter_va: 0x6f65_ef60,
            primary_caller_va: Some(0x6f3f_0564),
        },
    ];

    /// 按事件键（`0x80240..=0x8024a`）查发射站。
    pub fn emitter_by_key(key: u32) -> Option<&'static ProdEventEmission> {
        PROD_EVENT_EMITTERS.iter().find(|e| e.key == key)
    }

    /// 按 `common.j` 事件枚举（`64..=74`）查发射站。
    pub fn emitter_by_enum(enum_id: u32) -> Option<&'static ProdEventEmission> {
        PROD_EVENT_EMITTERS.iter().find(|e| e.enum_id == enum_id)
    }
}

/// 生产队列家族虚表长度勘正与计时器门常量（E-0256 增补八 §8.3/§8.6）。
pub mod prod_vtable_bounds {
    /// `CAbilityQueue` 虚表基址（表长 ≥ `+0x368`，`+0x364 = 0x6f405ac0` 仍在 `.text`）。
    pub const VT_CABILITY_QUEUE: u32 = 0x6f9a_95e4;
    pub const VT_CABILITY_QUEUE_MIN_LEN: u32 = 0x368;
    pub const VT_CABILITY_QUEUE_SLOT_364: u32 = 0x6f40_5ac0;
    /// `CAbilityBuildQueue` 虚表基址（止于 `+0x33c`，`+0x340` 起为 `CAbilityResearch` 邻接区）。
    pub const VT_CABILITY_BUILD_QUEUE: u32 = 0x6f9a_9d68;
    pub const VT_CABILITY_BUILD_QUEUE_END: u32 = 0x33c;
    /// `CAbilityResearch` 虚表基址（止于 `+0x32c`）。
    pub const VT_CABILITY_RESEARCH: u32 = 0x6f9a_a0f0;
    pub const VT_CABILITY_RESEARCH_END: u32 = 0x32c;
    /// 计时器启动门阈值常量 `0x6fb59468`（`2.00000002e-07f`，非 `0.01f`）。
    pub const DAT_TIMER_RESTART_EPS: u32 = 0x6fb5_9468;
    pub const TIMER_RESTART_EPS_BITS: u32 = 0x3456_bf95;
    /// `+0xc0` 内嵌 7×12B 计时器容器初始化体与槽步长。
    pub const FN_TIMER_CONTAINER_INIT: u32 = 0x6f3c_a7e0;
    pub const TIMER_CONTAINER_OFFSET: u32 = 0xc0;
    pub const TIMER_SLOT_STRIDE: u32 = 12;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs() -> TrainGateInputs {
        TrainGateInputs {
            order_id: 0xd0008,
            owner_resolved: true,
            production_qualified: true,
            in_build_list: true,
            level_cap_reached: false,
            prerequisite_failed: false,
            unit_level_gate: true,
            production_state_ok: true,
        }
    }

    #[test]
    fn train_gate_sequence_and_codes() {
        let q = TrainingQueue::default();
        let cells = ResourceCells {
            gold: 10_000, // 显示 1000
            lumber: 10_000,
            food_used: 0,
        };
        let cost = CostPair {
            gold: 100,
            lumber: 50,
        };
        // 全门过+验价过=0。
        assert_eq!(train_gate(&inputs(), &q, &cells, cost), 0);
        // 逐站返码。
        let mut i = inputs();
        i.order_id = 0xd0002;
        assert_eq!(train_gate(&i, &q, &cells, cost), 2, "单类预门");
        let mut i = inputs();
        i.owner_resolved = false;
        assert_eq!(train_gate(&i, &q, &cells, cost), 0xdd, "归属门");
        let mut i = inputs();
        i.in_build_list = false;
        assert_eq!(train_gate(&i, &q, &cells, cost), 0xdd, "清单未命中");
        let mut i = inputs();
        i.level_cap_reached = true;
        assert_eq!(train_gate(&i, &q, &cells, cost), 0xdd, "等级上限");
        let mut i = inputs();
        i.prerequisite_failed = true;
        assert_eq!(train_gate(&i, &q, &cells, cost), 0xdd, "前置");
        let mut i = inputs();
        i.unit_level_gate = false;
        assert_eq!(train_gate(&i, &q, &cells, cost), 0xdd, "单位级门");
        let mut i = inputs();
        i.production_state_ok = false;
        assert_eq!(train_gate(&i, &q, &cells, cost), 0xb7, "生产态");
        // 容量门：第 7 槽非空。
        let mut qf = TrainingQueue::default();
        qf.slots[QUEUE_CAPACITY - 1] = Some(1);
        assert!(qf.is_full());
        assert_eq!(train_gate(&inputs(), &qf, &cells, cost), 0x20);
        // 验价：金/木分层。
        let poor = ResourceCells {
            gold: 999, // 显示 99<100
            lumber: 10_000,
            food_used: 0,
        };
        assert_eq!(train_gate(&inputs(), &q, &poor, cost), 8, "金不足");
        let no_wood = ResourceCells {
            gold: 10_000,
            lumber: 499, // 显示 49<50
            food_used: 0,
        };
        assert_eq!(train_gate(&inputs(), &q, &no_wood, cost), 9, "木不足");
    }

    #[test]
    fn queue_struct_and_slot0() {
        let q = TrainingQueue::default();
        assert!(!q.slot0_occupied());
        let mut q2 = q;
        q2.slots[0] = Some(7);
        assert!(q2.slot0_occupied(), "FUN_6f3ff8c0 槽 0 谓词");
        assert!(!q2.is_full(), "槽 0 占用≠容量满");
    }

    #[test]
    fn verify_cost_domain_and_a_key() {
        // ×10 域：存储 1000=显示 100；价 100 恰过。
        assert_eq!(
            verify_cost(
                1000,
                1000,
                CostPair {
                    gold: 100,
                    lumber: 100
                }
            ),
            0
        );
        assert_eq!(
            verify_cost(
                999,
                1000,
                CostPair {
                    gold: 100,
                    lumber: 100
                }
            ),
            8
        );
        // 价 0 恒过（§5.5：价 0 不短路）。
        assert_eq!(verify_cost(0, 0, CostPair { gold: 0, lumber: 0 }), 0);
        // A 键特例：id 高字节 'A'..'Z' 且现金>0。
        assert!(a_key_bypass(u32::from_be_bytes(*b"A000"), 5));
        assert!(
            !a_key_bypass(u32::from_be_bytes(*b"hpea"), 5),
            "小写非 A 键族"
        );
        assert!(
            !a_key_bypass(u32::from_be_bytes(*b"A000"), 0),
            "现金 0 不免验"
        );
        // 全链形：A 键目标+现金>0=免验受理。
        let cells = ResourceCells {
            gold: 10,
            lumber: 0,
            food_used: 0,
        };
        assert_eq!(
            train_gate_with_target(
                &inputs(),
                &TrainingQueue::default(),
                &cells,
                CostPair {
                    gold: 100,
                    lumber: 100
                },
                u32::from_be_bytes(*b"A000"),
            ),
            0,
            "A 键特例免验"
        );
    }

    #[test]
    fn build_gate_two_pass_codes_and_event_anchors() {
        // 验收两码放行+推入零才过；其余全吞。
        assert!(build_order_gate(build_accept::OK, 0));
        assert!(build_order_gate(build_accept::PASS_0x45, 0));
        assert!(!build_order_gate(0x20, 0), "验收其余码吞");
        assert!(!build_order_gate(0, 1), "推入非零=native 返 0");
        // 12 事件类锚钉值（§八表抽查）。
        assert_eq!(prod_events::TRAIN_START_VT, 0x6f97_275c);
        assert_eq!(prod_events::TRAIN_FINISH_VT, 0x6f97_2854);
        assert_eq!(prod_events::CONSTRUCT_START_VT, 0x6f97_2094);
        assert_eq!(prod_events::RESEARCH_START_VT, 0x6f97_24f0);
    }

    #[test]
    fn food_delta_and_peak_monotonic() {
        // 增减+峰值只升不降（FUN_6f23dac0 CMP/JBE skip 形；RAW 域——
        // 2026-11-18 勘正：无 ×10）。
        let mut c = ResourceCells {
            gold: 0,
            lumber: 0,
            food_used: 0,
        };
        let mut peak = 0i64;
        assert_eq!(food_delta(&mut c, 5, &mut peak), 5);
        assert_eq!(peak, 5, "峰值=新值（RAW 域）");
        assert_eq!(food_delta(&mut c, 3, &mut peak), 8);
        assert_eq!(peak, 8);
        assert_eq!(food_delta(&mut c, -6, &mut peak), 2);
        assert_eq!(peak, 8, "回落不降峰");
    }

    #[test]
    fn set_unit_use_food_idempotent_gate() {
        // 幂等门=bit 0x200：重复同向零传导；翻转才传导±；bit 0x100 同变。
        let mut f: u32 = 0;
        let mut c = ResourceCells::default();
        let mut peak = 0i64;
        assert!(set_unit_use_food(&mut f, true, 2, &mut c, &mut peak));
        assert_eq!(f & 0x300, 0x300, "置=|0x300");
        assert_eq!(c.food_used, 2, "RAW 域（2026-11-18 勘正）");
        assert!(
            !set_unit_use_food(&mut f, true, 2, &mut c, &mut peak),
            "幂等"
        );
        assert_eq!(c.food_used, 2, "重复零传导");
        assert!(set_unit_use_food(&mut f, false, 2, &mut c, &mut peak));
        assert_eq!(f & 0x300, 0, "清=&!0x300");
        assert_eq!(c.food_used, 0, "反向传导");
        assert_eq!(peak, 2, "峰值保留");
    }

    #[test]
    fn unit_food_table_miss_zero() {
        let mut t = std::collections::BTreeMap::new();
        t.insert(u32::from_be_bytes(*b"hpea"), (1, 0));
        assert_eq!(unit_food(&t, u32::from_be_bytes(*b"hpea")), (1, 0));
        assert_eq!(unit_food(&t, 0xdead), (0, 0), "miss→0");
    }

    #[test]
    fn tech_tree_get_or_add_and_propagation() {
        let mut tt = TechTree::default();
        assert_eq!(
            tt.get_or_add(7, true, tech_flags::CLASS_UNIT_LINE),
            Some(tech_flags::CLASS_UNIT_LINE)
        );
        assert_eq!(
            tt.get_or_add(7, true, tech_flags::CLASS_BUILD_LINE),
            Some(2),
            "既有条目旗标保持"
        );
        assert_eq!(tt.get_or_add(9, false, 4), None, "缺席不建");
        // 传播：flags=0（无 0x20）→依赖表递归；无 8→第二表零遍历。
        let mut visited = Vec::new();
        tt.propagate(
            1,
            0,
            &|id| if id == 1 { vec![2, 3] } else { vec![] },
            &|_| vec![99],
            &mut visited,
        );
        assert_eq!(
            visited,
            vec![(1, 0), (2, 0), (3, 0)],
            "依赖表递归+第二表零遍历"
        );
        // flags|8：第二表递归且 flags|=2；flags|0x20：跳过依赖表。
        let mut v2 = Vec::new();
        tt.propagate(
            1,
            tech_flags::PROP_SECOND_TABLE,
            &|id| if id == 1 { vec![2] } else { vec![] },
            &|id| if id == 1 { vec![5] } else { vec![] },
            &mut v2,
        );
        assert_eq!(
            v2,
            vec![(1, 8), (2, 8), (5, 8 | tech_flags::PROP_SECOND_MARK)],
            "第二表 flags|=2"
        );
        let mut v3 = Vec::new();
        tt.propagate(
            1,
            tech_flags::PROP_SKIP_DEPS,
            &|id| if id == 1 { vec![2] } else { vec![] },
            &|_| vec![],
            &mut v3,
        );
        assert_eq!(v3, vec![(1, 0x20)], "0x20 门=跳过依赖表");
    }

    #[test]
    fn resource_cells_deduct_forms() {
        let mut c = ResourceCells {
            gold: 10_000,
            lumber: 0,
            food_used: 0,
        };
        let mut j = Vec::new();
        // 0 扣短路：零写零通知。
        let before = c.gold;
        let r = c.deduct(CELL_ID_GOLD, 0, false, false, &mut j);
        assert_eq!(c.gold, before);
        assert!(j.is_empty(), "0 扣=零 journal");
        assert_eq!(r, 0, "返 0（XOR EAX,EAX 勘正）");
        // 负扣（惯用形：验价过→负值扣金 db10(-cost)）。
        let mut j = Vec::new();
        c.deduct(CELL_ID_GOLD, -100, false, false, &mut j);
        assert_eq!(c.gold, 9_000, "扣 100 显示=存储 −1000");
        assert!(
            j.iter().any(|s| s.starts_with("cell9_changed")),
            "值变更通知行"
        );
        // 写钳 10⁷。
        c.write_cell(CELL_ID_GOLD, 20_000_000, &mut j);
        assert_eq!(c.gold, STORE_CLAMP, "钳 10⁷");
        c.write_cell(CELL_ID_GOLD, -20_000_000, &mut j);
        assert_eq!(c.gold, -STORE_CLAMP);
        // 汇报支：amount=50 → (现量)*50/100 百分比形。
        let mut c2 = ResourceCells {
            gold: 10_000,
            lumber: 0,
            food_used: 0,
        };
        let mut j2 = Vec::new();
        c2.deduct(CELL_ID_GOLD, 50, true, false, &mut j2);
        assert!(j2.iter().any(|s| s.starts_with("report9")), "汇报行");
        assert!(
            j2.iter().any(|s| s.starts_with("stat19")),
            "track 统计 key id+0x10"
        );
        // 木格与食物格独立。
        let mut c3 = ResourceCells {
            gold: 0,
            lumber: 5_000,
            food_used: 30,
        };
        let mut j3 = Vec::new();
        c3.deduct(CELL_ID_LUMBER, -10, false, false, &mut j3);
        assert_eq!(c3.lumber, 4_900);
        assert_eq!(c3.food_used, 30, "格独立零波及");
    }
}
