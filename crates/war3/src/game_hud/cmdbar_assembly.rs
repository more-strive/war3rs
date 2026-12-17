//! 命令卡装配骨架＋装配驱动链承载（E-0333 增补 CMD-BAR-EV2–7〔R423–R428
//! 五环全钉〕消费；可写刀①「命令卡产品接线＋装配骨架」；纯消费零 REA job
//! 零 War3.exe 启动/attach 零运行期探针 零视觉判读）。
//!
//! 装配驱动链五环（EV7 终段闭合＝R411 未决⑤ 主问）：
//! 选中/拾取 → 总控 [`MASTER_VA`] → P4 agent 获取（引用计数纪律）→
//! [`SINK_INSERT_VA`] sink 表插入 → P5 `inc [CGameUI+0x288]` 脏计数 →
//! 能力 Update 轮询 [`IS_DIRTY_WRAP_VA`] → 按钮内容重算。
//!
//! 各环证据锚：
//! - **ctor/12 键**（EV3，R424）：[`CTOR_VA`] 396B＝基构造→vt 装载→双子
//!   对象→网格布局 (3,4)→锚面族→**12 格循环（外环 esi 0..3 列×内环 edi
//!   0..2 行＝命令卡 3 行×4 列定谳）**：分配序 push {0, 0x16c, PDB tag,
//!   0x1b8}→分配→按钮 ctor→`[btn+0x90]=0`→`call [btn vt+0x64]`→挂父。
//! - **总控分相位**（EV5，R426）：七相位 P1..P7 相位锚（P4 [0x6f36616a,
//!   0x6f366440)＝unit/ability 域段＝引用计数 agent 获取×3＋sink 写入）；
//!   触发时机＝**拾取/拖选路径按需刷新候选**（EV4 定谳——对局宿主
//!   [`HOST_VA`] E8 callers 恰 10 站全落拾取/拖选域，非每帧编排）。
//! - **sink 有序状态表**（EV6，R427）：[`SINK_INSERT_VA`] 139B＝容量保证
//!   （delta 形·零 delta 早退 ret 8）→计数>2 才二分（24B 步距）→条目后移
//!   →新条目写入（ret 0x18 callee 清 24B）；sink 全局对象布局
//!   {+0xc 条目基/+0x14 重分配锚/+0x18 容量/+0x1c 计数}；全局对
//!   [`SINK_GLOBAL_A`]/[`SINK_GLOBAL_B`] 读写全落总控/析构带。
//! - **脏计数三原语**（EV7，R428）：[`DIRTY_INC_VA`]/[`DIRTY_DEC_VA`] 20B
//!   对＋[`DIRTY_RAW_INC_VA`] 6B＋[`IS_DIRTY_VA`] 12B thiscall 谓词＋
//!   [`IS_DIRTY_WRAP_VA`] 28B 全局包装（null 安全）＝`[CGameUI+0x288]`。
//! - **帧侧消费**（EV7）：[`IS_DIRTY_WRAP_VA`] E8 callers 恰 4 站全落能力
//!   更新域＝轮询 is_dirty→脏则重算按钮内容；**消费后清零站未取证**＝
//!   产品 is_dirty 维持只读谓词不清零（沿留）。
//!
//! 显式输入边界（沿留不猜）：总控 P1–P3/P5–P7 相位内业逐段沿留（本件只
//! 承载相位锚 journal）；四帧侧消费体（FUN_6f4a12b0/6f4af640/6f528cb0/
//! 6f570190）体级沿留＝按钮内容写边显式输入；sink 条目 24B 字段语义与
//! 比较器 [`SINK_COMPARE_VA`] 全形（串族键）＝沿留（条目 6 dword 字节块
//! 承载＋键序闭包显式输入）。**产品接线**＝重算臂消费 R337/R340 纯核
//! （[`crate::game_hud::cmdbar_bind`] 绑定判据／[`crate::game_hud::cmdbar_icon`]
//! 图标装载链）＝模型消费接线，非引擎调用序断言（引擎调用序归四消费体
//! 沿留面）。

// ─────────────────────────
// 锚与站址（字节钉——EV2–EV7）
// ─────────────────────────

/// CCommandBar vt 基（EV2 复钉）。
pub const CMD_BAR_VT: u32 = 0x6f99_0030;
/// CCommandBar ctor（EV3 396B）。
pub const CTOR_VA: u32 = 0x6f37_fc80;
/// 基构造站体（EV3 `FUN_6f0ba4d0(parent)`）。
pub const BASE_CTOR_VA: u32 = 0x6f0b_a4d0;
/// vt 装载站（EV3 `mov [ebx],0x6f990030`）。
pub const VT_LOAD_STATION: u32 = 0x6f37_fcc3;
/// 子对象 ctor 对（EV3 `[+0x160]`/`[+0x188]`）。
pub const SUB_CTOR_A_VA: u32 = 0x6f37_e2d0;
pub const SUB_CTOR_B_VA: u32 = 0x6f37_e350;
/// 网格布局体（EV3 `FUN_6f0bb0f0(3,4)`）。
pub const GRID_LAYOUT_VA: u32 = 0x6f0b_b0f0;
/// 锚面族（EV3 bd960/bd7c0/bd8a0·E-0140/R437 join）。
pub const ANCHOR_BD960_VA: u32 = 0x6f0b_d960;
pub const ANCHOR_BD7C0_VA: u32 = 0x6f0b_d7c0;
pub const ANCHOR_BD8A0_VA: u32 = 0x6f0b_d8a0;
/// CCommandButton ctor（EV3 `(alloc, bar, 0)`）。
pub const BTN_CTOR_VA: u32 = 0x6f37_fe10;
/// 12 键分配站（EV3 `0x6f120628` 调用站）。
pub const BTN_ALLOC_STATION: u32 = 0x6f37_fd83;
/// 分配序 push 四值（EV3 字面）。
pub const BTN_ALLOC_PUSHES: [u32; 4] = [0, 0x16c, 0x6f99_00a0, 0x1b8];
/// 按钮槽清零偏移（EV3 `[btn+0x90]=0`）。
pub const BTN_ZERO90_OFF: u32 = 0x90;
/// 挂父体与站（EV3 `FUN_6f0ba730(1,parent,edi,1)`）。
pub const PARENT_ATTACH_VA: u32 = 0x6f0b_a730;
pub const PARENT_ATTACH_STATION: u32 = 0x6f37_fdc5;
/// UI 门与惰建代理（EV3 尾门形）。
pub const UI_GATE_VA: u32 = 0x6f30_e9a0;
pub const PROXY_LAZY_VA: u32 = 0x6f09_0a60;
/// 命令卡键数（EV3 3 行×4 列定谳）。
pub const BAR_ROWS: usize = 3;
pub const BAR_COLS: usize = 4;
pub const BAR_SLOTS: usize = BAR_ROWS * BAR_COLS;

/// 对局宿主（EV4/E-0333 ⑤ 总控调用宿主）。
pub const HOST_VA: u32 = 0x6f36_6950;
/// 总控（EV5 5252B/1403 条·`ret 0x14`＝5 栈参）。
pub const MASTER_VA: u32 = 0x6f36_55d0;
/// 触发时机 callee 名单（EV4＝对局宿主 E8 callers 恰 10 站·拾取/拖选域）。
pub const TRIGGER_CALLEES: [u32; 10] = [
    0x6f36_ec40,
    0x6f37_be80,
    0x6f36_45e0,
    0x6f36_4c40,
    0x6f36_7c70,
    0x6f37_2f10,
    0x6f37_a900,
    0x6f37_a900,
    0x6f3c_36b0,
    0x6f36_45e0,
];
/// 总控相位锚站（EV5 P1/P4/P7 代表站）。
pub const P1_PLAYER_SLOT_STATION: u32 = 0x6f36_5614;
pub const P1_TERRAIN_SAMPLE_STATION: u32 = 0x6f36_5a97;
/// P4 段界（EV5 unit/ability 域段）。
pub const P4_START: u32 = 0x6f36_616a;
pub const P4_END: u32 = 0x6f36_6440;
/// P4 agent 三 getter（EV5）。
pub const P4_AGENT_GETTERS: [u32; 3] = [0x6f21_4d20, 0x6f6b_d090, 0x6f63_4dd0];
/// P4 sink 写站与 release 站（EV5）。
pub const P4_SINK_STATIONS: [u32; 2] = [0x6f36_61d1, 0x6f36_6286];
pub const P4_RELEASE_STATION: u32 = 0x6f36_6204;

/// sink 有序表插入体（EV6 139B·`ret 0x18`）。
pub const SINK_INSERT_VA: u32 = 0x6f36_3400;
/// 容量保证体（EV6 delta 形·零 delta 早退 ret 8）。
pub const SINK_CAPACITY_VA: u32 = 0x6f36_4ef0;
/// 比较器（EV6 串族键·全形沿留）。
pub const SINK_COMPARE_VA: u32 = 0x6f36_4f80;
/// sink 全局对（EV6 站谱＝读写全落总控/析构带）。
pub const SINK_GLOBAL_A: u32 = 0x6fbe_64fc;
pub const SINK_GLOBAL_B: u32 = 0x6fbe_64dc;
/// sink 族构造位图与析构桩带（EV6）。
pub const SINK_FLAG_BITMAP: u32 = 0x6fbe_644c;
pub const SINK_DTOR_STUBS_VA: u32 = 0x6f8d_b570;
/// 面板脏计数 inc/dec 对＋raw inc（EV6/EV7）。
pub const DIRTY_INC_VA: u32 = 0x6f35_9d40;
pub const DIRTY_DEC_VA: u32 = 0x6f35_8930;
pub const DIRTY_RAW_INC_VA: u32 = 0x6f35_9bc0;
/// is_dirty 谓词与全局包装（EV7）。
pub const IS_DIRTY_VA: u32 = 0x6f35_9fe0;
pub const IS_DIRTY_WRAP_VA: u32 = 0x6f35_9ff0;
/// `CGameUI+0x288` 脏计数槽。
pub const CGAMEUI_DIRTY_OFF: u32 = 0x288;
/// 帧侧四消费站（EV7＝能力/按钮 Update 侧轮询）。
pub const CONSUMER_STATIONS: [u32; 4] = [0x6f4a_1380, 0x6f4a_f77b, 0x6f52_8d6a, 0x6f57_025d];

// ─────────────────────────
// ctor 装配（EV3 12 键循环逐站 journal）
// ─────────────────────────

/// ctor 装配 journal op（站级转录）。
#[derive(Debug, Clone, PartialEq)]
pub enum AssembleOp {
    /// 基构造（站 0x6f37fcb1 形）。
    BaseCtor,
    /// vt 装载（站 [`VT_LOAD_STATION`]）。
    VtLoad,
    /// 子对象 ctor（`[+0x160]`/`[+0x188]`）。
    SubCtor { slot_off: u32, va: u32 },
    /// 网格布局 (3,4)。
    GridLayout,
    /// 锚面族三条。
    Anchor { va: u32 },
    /// 按钮分配（push 四值＋分配站）。
    BtnAlloc { col: usize, row: usize },
    /// 按钮 ctor＋`[btn+0x90]=0`＋`call [btn vt+0x64]`。
    BtnCtor,
    /// 挂父（第三参=内环 edi 行号）。
    ParentAttach { row: usize },
    /// 尾门＋惰建代理＋`[+0x15c]` 槽。
    TailGate { proxy_taken: bool },
}

/// ctor 装配转录（EV3 12 键循环：外环 esi 列 0..4×内环 edi 行 0..3；
/// `proxy_taken`＝尾门 `FUN_6f30e9a0()==0` 显式输入）。
pub fn assemble_command_bar(proxy_taken: bool) -> Vec<AssembleOp> {
    let mut ops = vec![
        AssembleOp::BaseCtor,
        AssembleOp::VtLoad,
        AssembleOp::SubCtor {
            slot_off: 0x160,
            va: SUB_CTOR_A_VA,
        },
        AssembleOp::SubCtor {
            slot_off: 0x188,
            va: SUB_CTOR_B_VA,
        },
        AssembleOp::GridLayout,
    ];
    for va in [ANCHOR_BD960_VA, ANCHOR_BD7C0_VA, ANCHOR_BD8A0_VA] {
        ops.push(AssembleOp::Anchor { va });
    }
    // 12 格循环（外环 esi=列 0..4×内环 edi=行 0..3）。
    for col in 0..BAR_COLS {
        for row in 0..BAR_ROWS {
            ops.push(AssembleOp::BtnAlloc { col, row });
            ops.push(AssembleOp::BtnCtor);
            ops.push(AssembleOp::ParentAttach { row });
        }
    }
    ops.push(AssembleOp::TailGate { proxy_taken });
    ops
}

// ─────────────────────────
// 总控分相位骨架（EV5 相位锚＋P4 agent 纪律）
// ─────────────────────────

/// 总控相位（EV5 P1..P7；内业逐段沿留＝锚 journal 承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterPhase {
    /// P1 头段（玩家槽＋地形采样）。
    P1Head,
    /// P2/P3 中段块（内业沿留）。
    P2Block,
    P3Block,
    /// P4 unit/ability 域段（agent 获取×3＋sink 写入）。
    P4UnitAbility,
    /// P5 四面板块（脏计数 inc/dec 对＋四域函数）。
    P5Panels,
    /// P6 四臂（内业沿留）。
    P6Arms,
    /// P7 尾段（CGameUI getter→自递归）。
    P7Tail,
}

/// P4 agent 生命周期 op（EV5 引用计数纪律形）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentOp {
    /// getter 获取＋`[obj+4]++`。
    Acquire { getter: u32 },
    /// sink 写入（24B 栈结构）。
    SinkWrite { station: u32 },
    /// 消费后 `dec [obj+4]`＋`call [vt]` release。
    Release,
}

/// 总控相位骨架（journal＝相位锚＋P4 agent 生命周期纪律；内业显式输入）。
pub fn master_control_phases() -> Vec<(MasterPhase, Vec<AgentOp>)> {
    let p4 = P4_AGENT_GETTERS
        .iter()
        .flat_map(|g| {
            let mut v = vec![AgentOp::Acquire { getter: *g }];
            // sink 写站序（EV5 站 0x6f3661d1→0x6f366286）与 agent 数对合：
            // P4 三 sink 写入按站序分配。
            v.push(AgentOp::SinkWrite {
                station: P4_SINK_STATIONS[0],
            });
            v.push(AgentOp::Release);
            v
        })
        .collect();
    vec![
        (MasterPhase::P1Head, Vec::new()),
        (MasterPhase::P2Block, Vec::new()),
        (MasterPhase::P3Block, Vec::new()),
        (MasterPhase::P4UnitAbility, p4),
        (MasterPhase::P5Panels, Vec::new()),
        (MasterPhase::P6Arms, Vec::new()),
        (MasterPhase::P7Tail, Vec::new()),
    ]
}

// ─────────────────────────
// sink 有序状态表（EV6 逐句模型）
// ─────────────────────────

/// sink 插入 journal op。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SinkInsertOp {
    /// 零 delta 早退（`ret 8`）。
    ZeroDeltaEarlyReturn,
    /// 容量保证（计数+delta>容量 → 重分配锚）**后续插入**（引擎单调用
    /// ＝保证与插入同序完成——首插形）。
    GrowThenInsert {
        old_cap: usize,
        inner: Box<SinkInsertOp>,
    },
    /// 顺序插入（计数≤2）。
    SequentialInsert { index: usize },
    /// 二分插入（计数>2·24B 步距）。
    BinaryInsert { index: usize },
}

/// sink 全局对象（EV6 布局 {+0xc 条目基/+0x14 重分配锚/+0x18 容量/+0x1c
/// 计数}；条目=24B 字节块＝6 dword 承载·字段语义沿留）。`capacity`＝
/// 显式语义域（引擎 `[+0x18]` dword——`Vec::capacity` 是 allocator 域
/// 非语义承载）；**扩容策略未取证＝最小保证承载**（`len+delta`）。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SinkStateTable {
    entries: Vec<[u32; 6]>,
    capacity: usize,
}

impl SinkStateTable {
    /// 条目计数（`[+0x1c]`）。
    pub fn count(&self) -> usize {
        self.entries.len()
    }

    /// 容量保证独立面（EV6 [`SINK_CAPACITY_VA`] `FUN_6f364ef0`＝
    /// `FUN_6f363400` 前置调用·实参 (0,1) 形）；`delta=0`＝零增量早退
    /// （`ret 8` 防御形·P4 写入形恒 1）。返＝重分配是否发生。
    pub fn ensure_capacity(&mut self, delta: usize) -> bool {
        if delta == 0 {
            return false;
        }
        if self.entries.len() + delta > self.capacity {
            self.capacity = self.entries.len() + delta;
            true
        } else {
            false
        }
    }

    /// 有序插入（[`SINK_INSERT_VA`] 逐句；`key_less`＝比较器键序显式输入
    /// ——引擎键＝条目首字段串族，比较器全形沿留）。`delta`＝容量保证
    /// 增量（P4 写入形＝1）。容量保证与插入同调用完成（引擎形）；计数
    /// ≤2 走简单链入支（EV6 `dec edi; cmp edi,1; jbe`＝count−1≤1）。
    pub fn insert(
        &mut self,
        entry: [u32; 6],
        delta: usize,
        key_less: &dyn Fn(&[u32; 6], &[u32; 6]) -> bool,
    ) -> SinkInsertOp {
        if delta == 0 {
            return SinkInsertOp::ZeroDeltaEarlyReturn;
        }
        let old_cap = self.capacity;
        let grew = self.ensure_capacity(delta);
        let inner = self.insert_ordered(entry, key_less);
        if grew {
            SinkInsertOp::GrowThenInsert {
                old_cap,
                inner: Box::new(inner),
            }
        } else {
            inner
        }
    }

    /// 保序插入主体（简单链入/二分两支）。
    fn insert_ordered(
        &mut self,
        entry: [u32; 6],
        key_less: &dyn Fn(&[u32; 6], &[u32; 6]) -> bool,
    ) -> SinkInsertOp {
        // 计数≤2 才简单链入（EV6 `dec edi; cmp edi,1; jbe`＝count−1≤1）。
        if self.entries.len() <= 2 {
            let index = self
                .entries
                .iter()
                .position(|e| key_less(&entry, e))
                .unwrap_or(self.entries.len());
            self.entries.insert(index, entry);
            return SinkInsertOp::SequentialInsert { index };
        }
        let mut lo = 0usize;
        let mut hi = self.entries.len();
        while lo < hi {
            let mid = (lo + hi) / 2;
            if key_less(&entry, &self.entries[mid]) {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        self.entries.insert(lo, entry);
        SinkInsertOp::BinaryInsert { index: lo }
    }

    /// 条目读面（审计）。
    pub fn entries(&self) -> &[[u32; 6]] {
        &self.entries
    }
}

// ─────────────────────────
// 面板脏计数（EV7 三原语）＋帧侧消费轮询
// ─────────────────────────

/// `CGameUI+0x288` 脏计数槽（产品承载）。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PanelDirty {
    count: u32,
}

impl PanelDirty {
    /// inc（[`DIRTY_INC_VA`]/[`DIRTY_RAW_INC_VA`] 形）。
    pub fn inc(&mut self) {
        self.count += 1;
    }
    /// dec（[`DIRTY_DEC_VA`] 形；引擎 dec 无下钳证据——u32 回绕如实）。
    pub fn dec(&mut self) {
        self.count = self.count.wrapping_sub(1);
    }
    /// is_dirty（[`IS_DIRTY_VA`]＝`[+0x288]≠0`；只读谓词·消费后清零站
    /// 未取证＝不清）。
    pub fn is_dirty(&self) -> bool {
        self.count != 0
    }
    /// 计数读面（审计）。
    pub fn count(&self) -> u32 {
        self.count
    }
}

/// 单键重算产物（消费 R337/R340 纯核的模型面）。
#[derive(Debug, Clone, PartialEq)]
pub struct RebuildOp {
    /// 键位（行/列）。
    pub row: usize,
    pub col: usize,
    /// 绑定链出口（[`cmdbar_bind::BindOutcome`]）。
    pub bind: crate::game_hud::cmdbar_bind::BindOutcome,
    /// 图标装载决策（[`cmdbar_icon::SlotBind`] 正常/禁用两槽）。
    pub icon_normal: crate::game_hud::cmdbar_icon::SlotBind,
    pub icon_disabled: crate::game_hud::cmdbar_icon::SlotBind,
}

/// 重算臂输入（按钮内容写边＝显式输入——四消费体沿留；本函数只承载
/// 轮询→重算的驱动面与纯核消费接线）。
#[derive(Debug, Clone, PartialEq)]
pub struct RebuildInputs {
    /// 每键记录绑定输入（None＝解绑形）。
    pub bind_rec: [Option<crate::game_hud::cmdbar_bind::BindRec>; BAR_SLOTS],
    /// vt+0x2dc 取值闭包（R343 B1 终裁＝冷却剩余秒·显式输入）。
    pub value_of: u32,
    /// 接受查询（`FUN_6f02fbf0` 出参·显式输入）。
    pub accept_query: bool,
    /// 每键图标路径/禁用目录与加载出参（显式输入）。
    pub icon_path: [&'static str; BAR_SLOTS],
    pub icon_dir: &'static str,
    pub icon_inputs: [crate::game_hud::cmdbar_icon::IconLoadInputs; BAR_SLOTS],
}

/// 帧侧消费轮询（EV7 终段：`is_dirty` 真才重算；12 键逐键消费绑定/图标
/// 纯核＝产品接线面）。**is_dirty 只读不清**（消费后清零站未取证＝沿留）。
pub fn poll_and_rebuild(
    dirty: &PanelDirty,
    bindings: &mut [crate::game_hud::cmdbar_bind::CmdButtonBinding; BAR_SLOTS],
    inputs: &RebuildInputs,
) -> Vec<RebuildOp> {
    let mut ops = Vec::new();
    if !dirty.is_dirty() {
        return ops;
    }
    for slot in 0..BAR_SLOTS {
        let row = slot / BAR_COLS;
        let col = slot % BAR_COLS;
        let bind = bindings[slot].bind(
            inputs.bind_rec[slot].clone(),
            &|_| inputs.value_of,
            inputs.accept_query,
        );
        let (normal, disabled, _path) = crate::game_hud::cmdbar_icon::load_chain(
            inputs.icon_path[slot],
            inputs.icon_dir,
            &inputs.icon_inputs[slot],
        );
        ops.push(RebuildOp {
            row,
            col,
            bind,
            icon_normal: normal,
            icon_disabled: disabled,
        });
    }
    ops
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assemble_journal_shape() {
        let ops = assemble_command_bar(false);
        assert_eq!(ops.len(), 5 + 3 + BAR_SLOTS * 3 + 1);
        assert!(matches!(ops[0], AssembleOp::BaseCtor));
        assert!(matches!(ops[1], AssembleOp::VtLoad));
        let allocs: Vec<_> = ops
            .iter()
            .filter(|o| matches!(o, AssembleOp::BtnAlloc { .. }))
            .collect();
        assert_eq!(allocs.len(), BAR_SLOTS, "12 键");
        assert_eq!(
            BTN_ALLOC_PUSHES,
            [0, 0x16c, 0x6f99_00a0, 0x1b8],
            "分配序四 push（EV3 字面）"
        );
    }

    #[test]
    fn sink_table_insert_shape() {
        let key = |a: &[u32; 6], b: &[u32; 6]| a[0] < b[0];
        let mut t = SinkStateTable::default();
        assert_eq!(
            t.insert([9; 6], 0, &key),
            SinkInsertOp::ZeroDeltaEarlyReturn,
            "零 delta 早退"
        );
        let e = |k: u32| [k, 0, 0, 0, 0, 0];
        // 容量保证与插入同调用完成（引擎形＝首插 GrowThenInsert；P4 写入
        // 形 delta=1＝FUN_6f364ef0(0,1) 字面）。
        assert!(
            matches!(
                &t.insert(e(3), 1, &key),
                SinkInsertOp::GrowThenInsert { inner, .. }
                    if matches!(inner.as_ref(), SinkInsertOp::SequentialInsert { .. })
            ),
            "首插＝GrowThenInsert 内层 SequentialInsert（引擎形）"
        );
        assert!(
            matches!(
                &t.insert(e(1), 1, &key),
                SinkInsertOp::GrowThenInsert { inner, .. }
                    if matches!(inner.as_ref(), SinkInsertOp::SequentialInsert { index: 0 })
            ),
            "len=1 顺序插（count−1≤1 门）"
        );
        assert!(matches!(
            t.insert(e(2), 1, &key),
            SinkInsertOp::GrowThenInsert {
                inner,
                ..
            } if matches!(inner.as_ref(), SinkInsertOp::SequentialInsert { index: 1 })
        ));
        assert!(matches!(
            t.insert(e(5), 1, &key),
            SinkInsertOp::GrowThenInsert {
                inner,
                ..
            } if matches!(inner.as_ref(), SinkInsertOp::BinaryInsert { index: 3 })
        ));
        assert_eq!(
            t.entries().iter().map(|x| x[0]).collect::<Vec<_>>(),
            [1, 2, 3, 5],
            "键序升序"
        );
    }

    #[test]
    fn dirty_and_poll_shape() {
        let mut d = PanelDirty::default();
        assert!(!d.is_dirty());
        d.inc();
        assert!(d.is_dirty());
        d.dec();
        assert_eq!(d.count(), 0);
        d.inc();
        let mut bindings: [_; BAR_SLOTS] = Default::default();
        let inputs = RebuildInputs {
            bind_rec: Default::default(),
            value_of: 5,
            accept_query: true,
            icon_path: [""; BAR_SLOTS],
            icon_dir: "",
            icon_inputs: Default::default(),
        };
        let ops = poll_and_rebuild(&d, &mut bindings, &inputs);
        assert_eq!(ops.len(), BAR_SLOTS, "脏→12 键重算");
        assert_eq!(d.count(), 1, "is_dirty 只读不清（消费后清零站未取证）");
    }
}
