//! 对局选择域：选集存储/变更 + 控制组存储 + 选择族命令构造与 wire 序列化
//! （E-0262 消费刀，2026-11-17；纯消费零新取证）。
//!
//! 证据（全部在库；E-0262 事实②③ × E-0210 码表/发送链 × E-0250 事实F/G）：
//! - **选集容器=[player+0x34]**（双站 asm 对合：GroupEnumUnitsSelected
//!   FUN_6f1e6bf0 + 组唤回 FUN_6f379b40）；域布局：+0xc 保序成员链
//!   （节点 +4=next/+8=单位）、+0x1f8 计数域 B（getter FUN_6f272610）、
//!   +0x200 控制组链（CUnitSet 对象数组，每组一实例）。
//! - **12 格多选预算**（FUN_6f379120 头段：`0xc − [this+0x1f8]`；已在链
//!   成员逐员 +1 回填——FUN_6f272bc0 链游走比对原语）；提交原语
//!   FUN_6f373c00 尾段：applied=min(预算,过滤后成员数)、kind 字节==3 →
//!   预算强制 0xc、输出数组整体覆写=换选语义。
//! - **组域 0..10 十一组**（FUN_6f379b40 门 `10<组号` 拒）；组读取原语
//!   FUN_6f272340：`组号<10` 才分派快照通道——组 10=空（调用方零初始化
//!   保持，体级直读）。
//! - **0x16/0x17 wire=[u8 模式][u16 N][N×(u32,u32)]**——发侧
//!   FUN_6f314590/0x6f314340 与收侧 FUN_6f314250/0x6f314000 四体同形
//!   （本刀 raw 直读；**E-0250 事实F「尾随 [u32][u32]」勘误候选**：四体
//!   均止于数组对，e0210-commands.txt 表 2 载荷列的 read_dword,read_dword
//!   =数组对扁平记法，非两个额外尾随域）。
//! - **0x18 wire=[b@cmd+0x19][b@cmd+0x18]**（FUN_6f314500 发/FUN_6f3141d0
//!   收同序）；发送链：0x16 FUN_6f2735e0→FUN_6f69f7b0→FUN_6f69ad70、
//!   0x17 FUN_6f376360→FUN_6f69f5f0→FUN_6f699da0、0x18
//!   FUN_6f379b40→FUN_6f69f8d0→FUN_6f69a920（发送体 VA=
//!   [`netcmd::sendpaths`] 表单一源）。
//!
//! 边界（勿越，未证不实现）：
//! 1. 0x16 模式字节值域、0x18 双字节业务语义（泵 fire 体=通用观察者派发，
//!    引擎消费在观察者下游未闭）——载荷域按不透明 u8 承载；
//! 2. (u32,u32) 对域语义（构造体 FUN_6f2753f0 未取）——[`WirePair`] 不透明；
//! 3. 框选几何/子组切换/热键/点击优先级/命令卡交互=E-0262 未决①..⑧ 沿留，
//!    泵观察者注册边归移动取证窗；
//! 4. 输入起源（鼠标→快照构造）不闭——本模块只承-storage/命令面，不接
//!    route/input_ring/客户端入口（模型 API≠用户操作接线）。

use crate::netcmd::chain::{CommandOutbox, OutboundEntry, OutboxReject, SendGateReadings};

// ===== 引擎锚（E-0262 事实②③；测试字节/表锚单一源） =====

/// 选择应用体 FUN_6f379120(快照,mode,?,ctrlDword,?,?)（CGameUI+0x2a0 门→
/// 本机槽→12−现数预算→逐成员回填→提交原语）。
pub const FN_SELECTION_APPLY: u32 = 0x6f37_9120;
/// 选择提交原语 FUN_6f373c00(槽,快照,kindPtr,flag,预算,1,?,?,?)（applied=
/// min(预算,过滤后数)；*kindPtr==3 → 预算强制 0xc；输出数组覆写）。
pub const FN_SELECTION_COMMIT: u32 = 0x6f37_3c00;
/// 组唤回 UI 写方 FUN_6f379b40(组号)（三门→四全局清零→组读取→提交 kind=3
/// →0x18 wire 发送）。
pub const FN_GROUP_RECALL_UI: u32 = 0x6f37_9b40;
/// 组分配 UI 写方 FUN_6f376360（Ctrl+数字：引擎侧组链写+0x17 wire 双路径）。
pub const FN_GROUP_DEFINE_UI: u32 = 0x6f37_6360;
/// 组读取原语 FUN_6f272340(组号,&out)（`组号<10` 才分派快照通道）。
pub const FN_GROUP_READ: u32 = 0x6f27_2340;
/// 选集快照原语 FUN_6f275d90(out)（输出 {cap,count,arr,gran} 四槽）。
pub const FN_SELECTION_SNAPSHOT: u32 = 0x6f27_5d90;
/// 子群集快照原语 FUN_6f275b80(out)（CUnitSet 对象数组）。
pub const FN_SUBGROUP_SNAPSHOT: u32 = 0x6f27_5b80;
/// 计数域 B getter FUN_6f272610（`[this+0x1f8]` 现选中数）。
pub const FN_SELECTED_COUNT: u32 = 0x6f27_2610;
/// 链成员比对原语 FUN_6f272bc0（FUN_6f272c50 尾调；+0xc 链游走 node+8 比对）。
pub const FN_CHAIN_MEMBER: u32 = 0x6f27_2bc0;
/// 选择命令 wire 发送编排体 FUN_6f2735e0（23KB/52 callers）。
pub const FN_SELECTION_WIRE_ORCHESTRATOR: u32 = 0x6f27_35e0;
/// 四全局清零 FUN_6f677e90（DAT_6fbec284/288=0+DAT_6fb69e70/74=-1）。
pub const FN_GLOBALS_CLEAR: u32 = 0x6f67_7e90;

/// 多选预算（12 格；FUN_6f379120 `0xc−现数` / 提交原语 kind==3 强制值）。
pub const SEL_BUDGET: u32 = 0xc;
/// 组号域上界（FUN_6f379b40 `10<组号` 拒——0..10 十一组）。
pub const GROUP_INDEX_MAX: u8 = 10;
/// 组读取分派上界（FUN_6f272340 `组号<10` 才走快照通道；组 10=空）。
pub const GROUP_READ_DISPATCH_MAX: u8 = 9;
/// 提交 kind 字节：预算强制值触发（FUN_6f373c00 `*param_3=='\x03'` 支；
/// FUN_6f379b40 组唤回恒传 3）。
pub const COMMIT_KIND_FORCE_BUDGET: u8 = 3;

// ===== 选集比较基值（E-0213 增补 BATTLE-REALIZE-EV R408 ①段1＋
// BATTLE-ORDREAL-EV R415 定谳① 消费·2026-12-16 BATTLE-PWIRE-W） =====

/// 选集比较值装配体（FUN_6f674250·161B·54 条·thiscall=unit·ret 4·
/// E8 恰 35 站 11 宿主全封闭选集域）。R408 定谳①：段1 基值＝
/// `test [unit+0x5c],0xc0000000` 置→[0x6fbb81c4]，否则缺省 *[0x6fbb81d4]；
/// 段2 FUN_6f672b30 门值装配、段3 hero 字母支差值（FUN_6f66aa60＋
/// FUN_6f66dfe0）、段4 句柄＋标签 0x6fbb829c 经 FUN_6f674300，合并链
/// FUN_6f0527e0/FUN_6f0529d0（0x6f05 带三原语体级未逐＝沿留）。
/// realize 走查体 FUN_6f271290 尾段四站构建「记录 vs 候选」比较值对
/// （ucomiss 首 dword 浮点＋`[ebx+0x30] vs [edi+0x30] jge` 平局决胜·
/// R408 定谳②）——本模块只承载段1 基值规则（字节级闭合段）。
pub const FN_SELECTION_COMPARE_ASSEMBLE: u32 = 0x6f67_4250;
/// 位旗单位基值沉底常量（[0x6fbb81c4]←0xfffe7960＝−100000·CRT thunk
/// 0x6f001d60 写入·R415 定谳①；R408「BSS tick 池」命名翻正候选在档）。
pub const SELECTION_COMPARE_FLAG_SINK: i32 = -100_000;
/// 缺省基值（[0x6fbb81d4] BSS 0 槽·CRT thunk 0x6f001a30 写 0·R415 定谳①）。
pub const SELECTION_COMPARE_DEFAULT: i32 = 0;
/// 位旗支掩码（`test [unit+0x5c],0xc0000000`＝bit31|30·FUN_6f674250 段1）。
pub const SELECTION_COMPARE_FLAGS_MASK: u32 = 0xc000_0000;

/// BSS 全局常量槽族（R415 定谳① thunk 族定谳：{槽址←写入 thunk 常量}）。
pub const BSS_CONSTANT_SLOTS: [(u32, i32); 6] = [
    (0x6fbb_81c4, -100_000),
    (0x6fbb_81c8, -10_000),
    (0x6fbb_81d0, -1),
    (0x6fbb_8294, 9_999),
    (0x6fbb_8298, 10_000),
    (0x6fbb_81f8, 9),
];

/// 选集比较基值（FUN_6f674250 段1 产品面·字节级闭合段）：位旗单位
/// （[unit+0x5c] bit31|30 任一置位）基值沉底 −100000，普通单位缺省 0。
/// 段2–段4（门值/hero 差值/句柄标签装配与 0x6f05 合并链）不在档体级＝
/// 不建模（R408 沿留②）。
pub fn selection_compare_base(flags_5c: u32) -> i32 {
    if flags_5c & SELECTION_COMPARE_FLAGS_MASK != 0 {
        SELECTION_COMPARE_FLAG_SINK
    } else {
        SELECTION_COMPARE_DEFAULT
    }
}

// ===== 选集存储与变更（[player+0x34] 域产品面） =====

/// 选集成员（引擎=CUnit 对象指针；模型以不透明 id 承载，不做句柄解析）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SelectionMember(pub u32);

/// 选集快照（FUN_6f275d90 输出 {cap,count,arr,gran} 四槽的产品面——
/// 保序成员数组；构造去重保首见=链域语义前置（引擎快照源自链游走）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectionSnapshot {
    members: Vec<SelectionMember>,
}

impl SelectionSnapshot {
    /// 由成员表构造（保序去重）。
    pub fn from_members(members: &[SelectionMember]) -> Self {
        let mut out: Vec<SelectionMember> = Vec::with_capacity(members.len());
        for m in members {
            if !out.contains(m) {
                out.push(*m);
            }
        }
        SelectionSnapshot { members: out }
    }

    pub fn len(&self) -> usize {
        self.members.len()
    }

    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    pub fn members(&self) -> &[SelectionMember] {
        &self.members
    }
}

/// 选集容器（[player+0x34]：+0xc 保序成员链+[this+0x1f8] 计数——
/// [`SelectionSet::apply`] 输出=min(预算,数) 成员整体覆写=换选语义）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectionSet {
    members: Vec<SelectionMember>,
}

/// 应用报告（FUN_6f379120→FUN_6f373c00 门序的审计面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApplyReport {
    /// 计算预算=`0xc−现数+快照内已在链成员数`（FUN_6f379120 头段）。
    pub budget: u32,
    /// 生效预算（kind==3 → 强制 0xc，FUN_6f373c00 尾段）。
    pub effective_budget: u32,
    /// 应用成员数=min(生效预算,快照数)。
    pub applied: u32,
    /// 超预算截断掉的成员数。
    pub dropped: u32,
    /// 四全局清零触发（FUN_6f379120：快照数>1 ∧ mode==0 → FUN_6f677e90）。
    pub globals_cleared: bool,
}

impl SelectionSet {
    pub fn new() -> Self {
        Self::default()
    }

    /// 选集快照（FUN_6f275d90）。
    pub fn snapshot(&self) -> SelectionSnapshot {
        SelectionSnapshot {
            members: self.members.clone(),
        }
    }

    /// 现选中数（FUN_6f272610=`[this+0x1f8]`）。
    pub fn count(&self) -> u32 {
        self.members.len() as u32
    }

    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// 成员在链判定（FUN_6f272bc0：+0xc 链游走 node+8 比对）。
    pub fn contains(&self, m: SelectionMember) -> bool {
        self.members.contains(&m)
    }

    pub fn members(&self) -> &[SelectionMember] {
        &self.members
    }

    /// 预算计算（FUN_6f379120 头段：`0xc−现数`+快照内已在链成员逐员回填）。
    pub fn budget_for(&self, incoming: &SelectionSnapshot) -> u32 {
        let overlap = incoming
            .members()
            .iter()
            .filter(|m| self.contains(**m))
            .count() as u32;
        SEL_BUDGET.saturating_sub(self.count()) + overlap
    }

    /// 应用快照=换选（FUN_6f379120→FUN_6f373c00：预算→截断→覆写；
    /// 快照数>1∧mode==0 → 四全局清零）。`kind`=提交原语 param_3 指向的
    /// kind 字节（FUN_6f379120 传 ctrl dword 第 3 字节）；kind==3 →
    /// 生效预算强制 0xc。
    pub fn apply(&mut self, incoming: &SelectionSnapshot, mode: u32, kind: u8) -> ApplyReport {
        let budget = self.budget_for(incoming);
        self.apply_with_budget(incoming, mode, kind, budget)
    }

    /// 显式预算应用（组唤回形：预算=组唤回读数而非头段公式——见
    /// [`recall`]）。
    pub fn apply_with_budget(
        &mut self,
        incoming: &SelectionSnapshot,
        mode: u32,
        kind: u8,
        budget: u32,
    ) -> ApplyReport {
        let effective_budget = if kind == COMMIT_KIND_FORCE_BUDGET {
            SEL_BUDGET
        } else {
            budget
        };
        let applied = (effective_budget.min(incoming.len() as u32)) as usize;
        self.members = incoming.members()[..applied].to_vec();
        ApplyReport {
            budget,
            effective_budget,
            applied: applied as u32,
            dropped: (incoming.len() - applied) as u32,
            globals_cleared: incoming.len() > 1 && mode == 0,
        }
    }
}

// ===== 控制组存储（+0x200 链 CUnitSet 对象数组） =====

/// 控制组存储（每组一个 CUnitSet 实例；0..10 十一组——组 10 读取恒空）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupStore {
    groups: [SelectionSnapshot; (GROUP_INDEX_MAX + 1) as usize],
}

impl Default for GroupStore {
    fn default() -> Self {
        GroupStore {
            groups: std::array::from_fn(|_| SelectionSnapshot::default()),
        }
    }
}

impl GroupStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// 组内容读取原语（FUN_6f272340：`组号<10` 才分派快照通道；组 10=
    /// 空——原体无分派支，调用方零初始化保持；组号>10=None 域外拒）。
    pub fn read(&self, index: u8) -> Option<SelectionSnapshot> {
        if index > GROUP_INDEX_MAX {
            return None;
        }
        if index > GROUP_READ_DISPATCH_MAX {
            return Some(SelectionSnapshot::default());
        }
        Some(self.groups[index as usize].clone())
    }

    /// 组内容写（引擎侧=+0x200 链 CUnitSet；写方 FUN_6f376360 双路径；
    /// 存储层按整组覆写承载——引擎写方组链变更段未逐句，后续证得合并
    /// 语义须回改）。
    pub fn assign(&mut self, index: u8, members: &[SelectionMember]) -> Option<()> {
        if index > GROUP_INDEX_MAX {
            return None;
        }
        self.groups[index as usize] = SelectionSnapshot::from_members(members);
        Some(())
    }
}

/// 组唤回门读数（FUN_6f379b40 三门：CGameUI+0x2a0 对局活跃 ∧
/// FUN_6f30e9a0()==0 非录像 ∧ 组号≤10；宿主显式供给）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecallGateReadings {
    /// CGameUI+0x2a0 对局活跃门。
    pub ui_active: bool,
    /// FUN_6f30e9a0() 非零=录像态（拒）。
    pub replay_active: bool,
    /// 模态窗门 FUN_6f0576f0() 返回非空（预算支：非空→`0xc−现数`，
    /// 空→`0xc`）。
    pub modal_gate_open: bool,
}

/// 组唤回拒绝原因（三门结构化）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecallReject {
    UiInactive,
    ReplayActive,
    /// 组号>10（FUN_6f379b40 `10<组号` 拒）。
    GroupIndexOutOfRange(u8),
}

/// 组唤回结果（读取→清零→按预算重选的审计面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecallOutcome {
    /// 组内容快照（FUN_6f272340 读出；组 10=空）。
    pub group: SelectionSnapshot,
    /// 组唤回预算（模态门开→`0xc−现数`，关→`0xc`——FUN_6f379b40 形，
    /// 无重选回填支）。
    pub budget: u32,
    /// 应用报告（提交 kind=3）。
    pub applied: ApplyReport,
    /// 四全局清零在读取前无条件触发（FUN_6f379b40 直证 FUN_6f677e90 先调）。
    pub globals_pre_cleared: bool,
}

/// 组唤回（FUN_6f379b40 产品面：三门→四全局清零→组读取→按组唤回预算
/// 提交 kind=3）。0x18 wire 发送在唤回成功后由调用方经
/// [`enqueue_select_control_group`] 承载（原体 local_34==0 才发的条件面
/// 在引擎去重支内——发送条件语义未证，显式由调用方决定）。
pub fn recall(
    groups: &GroupStore,
    selection: &mut SelectionSet,
    index: u8,
    readings: &RecallGateReadings,
) -> Result<RecallOutcome, RecallReject> {
    if !readings.ui_active {
        return Err(RecallReject::UiInactive);
    }
    if readings.replay_active {
        return Err(RecallReject::ReplayActive);
    }
    if index > GROUP_INDEX_MAX {
        return Err(RecallReject::GroupIndexOutOfRange(index));
    }
    let group = groups.read(index).expect("组号已过域门");
    let budget = if readings.modal_gate_open {
        SEL_BUDGET.saturating_sub(selection.count())
    } else {
        SEL_BUDGET
    };
    // 预算截断在引擎循环侧（FUN_6f379b40 循环头 `if (local_20 == 0) break;`
    // ——预算 0 即刻断、非逐员扣减）；预算>0 → 全组成员进提交，kind==3 →
    // applied=min(0xc, 组员数)。
    let candidates: SelectionSnapshot = if budget == 0 {
        SelectionSnapshot::default()
    } else {
        group.clone()
    };
    let applied = selection.apply_with_budget(&candidates, 0, COMMIT_KIND_FORCE_BUDGET, budget);
    Ok(RecallOutcome {
        group,
        budget,
        applied,
        globals_pre_cleared: true,
    })
}

// ===== 选择族 wire 序列化（收发四体同形转录） =====

/// 0x16/0x17 数组载荷成员对（(u32,u32) stride 8 @cmd+0x24；**域语义未证**
/// ——构造体 FUN_6f2753f0 未取，不透明承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WirePair {
    pub a: u32,
    pub b: u32,
}

/// 选择族载荷编解码错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionWireError {
    /// 输入中途耗尽（need=缺字节数，have=余字节数）。
    Truncated { need: usize, have: usize },
    /// 全部字段后仍有残余。
    Trailing(usize),
}

impl std::fmt::Display for SelectionWireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Truncated { need, have } => {
                write!(f, "选择族载荷截断（需 {need} 余 {have}）")
            }
            Self::Trailing(n) => write!(f, "选择族载荷尾残余 {n}B"),
        }
    }
}

impl std::error::Error for SelectionWireError {}

/// 编码 0x16/0x17 数组载荷（发侧 FUN_6f314590/0x6f314340 转录：
/// `[u8←cmd+0x18][u16 N←cmd+0x20][N×(u32@+0,u32@+4)←cmd+0x24]`；
/// `mode`=不透明模式字节，值域未证）。
pub fn encode_selection_array_payload(mode: u8, pairs: &[WirePair]) -> Vec<u8> {
    let mut out = Vec::with_capacity(3 + pairs.len() * 8);
    out.push(mode);
    out.extend_from_slice(&(pairs.len() as u16).to_le_bytes());
    for p in pairs {
        out.extend_from_slice(&p.a.to_le_bytes());
        out.extend_from_slice(&p.b.to_le_bytes());
    }
    out
}

/// 解码 0x16/0x17 数组载荷（收侧 FUN_6f314250/0x6f314000 转录：
/// byte→cmd+0x18、word→N、N×{dword,dword}；截断/残余=结构化错误）。
pub fn decode_selection_array_payload(
    data: &[u8],
) -> Result<(u8, Vec<WirePair>), SelectionWireError> {
    let err_trunc = |need: usize, have: usize| SelectionWireError::Truncated { need, have };
    let Some((&mode, rest)) = data.split_first() else {
        return Err(err_trunc(1, 0));
    };
    if rest.len() < 2 {
        return Err(err_trunc(2, rest.len()));
    }
    let n = u16::from_le_bytes([rest[0], rest[1]]) as usize;
    let body = &rest[2..];
    let need = n * 8;
    if body.len() < need {
        return Err(err_trunc(need, body.len()));
    }
    let mut pairs = Vec::with_capacity(n);
    for i in 0..n {
        let chunk = &body[i * 8..i * 8 + 8];
        pairs.push(WirePair {
            a: u32::from_le_bytes(chunk[0..4].try_into().unwrap()),
            b: u32::from_le_bytes(chunk[4..8].try_into().unwrap()),
        });
    }
    let trailing = body.len() - need;
    if trailing != 0 {
        return Err(SelectionWireError::Trailing(trailing));
    }
    Ok((mode, pairs))
}

/// 编码 0x18 载荷（FUN_6f314500 转录：`[byte@cmd+0x19][byte@cmd+0x18]`
/// ——双字节业务语义未证，不透明承载）。
pub fn encode_select_control_group_payload(byte_19: u8, byte_18: u8) -> [u8; 2] {
    [byte_19, byte_18]
}

/// 解码 0x18 载荷（FUN_6f3141d0 转录：byte→cmd+0x19、byte→cmd+0x18）。
pub fn decode_select_control_group_payload(data: &[u8]) -> Result<(u8, u8), SelectionWireError> {
    if data.len() < 2 {
        return Err(SelectionWireError::Truncated {
            need: 2,
            have: data.len(),
        });
    }
    if data.len() > 2 {
        return Err(SelectionWireError::Trailing(data.len() - 2));
    }
    Ok((data[0], data[1]))
}

// ===== 选择族命令构造（→ CommandOutbox 既有队列接口） =====

/// 0x16 UnitSelectionModify（E-0210 码表 0xa0016）。
pub const SUBCODE_SELECTION_MODIFY: u8 = 0x16;
/// 0x17 UnitDefineControlGroup（0xa0017）。
pub const SUBCODE_DEFINE_CONTROL_GROUP: u8 = 0x17;
/// 0x18 UnitSelectControlGroup（0xa0018）。
pub const SUBCODE_SELECT_CONTROL_GROUP: u8 = 0x18;

/// 入队来源标签（本模块域）。
const ORIGIN: &str = "game_input::selection";

/// 子码→发送体 VA（[`crate::netcmd::sendpaths`] 表单一源查表）。
fn send_body_va(subcode: u8) -> u32 {
    crate::netcmd::sendpaths::send_path_by_command(subcode)
        .next()
        .unwrap_or_else(|| panic!("选择族子码 {subcode:#04x} 不在 SEND_PATHS 表"))
        .body_va
}

/// 入队 0x16 UnitSelectionModify（发送链
/// FUN_6f2735e0→FUN_6f69f7b0→FUN_6f69ad70）。
pub fn enqueue_selection_modify(
    outbox: &mut CommandOutbox,
    mode: u8,
    pairs: &[WirePair],
    readings: &SendGateReadings,
) -> Result<OutboundEntry, OutboxReject> {
    let payload = encode_selection_array_payload(mode, pairs);
    outbox.enqueue(
        SUBCODE_SELECTION_MODIFY,
        &payload,
        ORIGIN,
        "FUN_6f2735e0→FUN_6f69f7b0→FUN_6f69ad70",
        send_body_va(SUBCODE_SELECTION_MODIFY),
        readings,
    )
}

/// 入队 0x17 UnitDefineControlGroup（发送链
/// FUN_6f376360→FUN_6f69f5f0→FUN_6f699da0）。
pub fn enqueue_define_control_group(
    outbox: &mut CommandOutbox,
    mode: u8,
    pairs: &[WirePair],
    readings: &SendGateReadings,
) -> Result<OutboundEntry, OutboxReject> {
    let payload = encode_selection_array_payload(mode, pairs);
    outbox.enqueue(
        SUBCODE_DEFINE_CONTROL_GROUP,
        &payload,
        ORIGIN,
        "FUN_6f376360→FUN_6f69f5f0→FUN_6f699da0",
        send_body_va(SUBCODE_DEFINE_CONTROL_GROUP),
        readings,
    )
}

/// 入队 0x18 UnitSelectControlGroup（发送链
/// FUN_6f379b40→FUN_6f69f8d0→FUN_6f69a920）。
pub fn enqueue_select_control_group(
    outbox: &mut CommandOutbox,
    byte_19: u8,
    byte_18: u8,
    readings: &SendGateReadings,
) -> Result<OutboundEntry, OutboxReject> {
    let payload = encode_select_control_group_payload(byte_19, byte_18);
    outbox.enqueue(
        SUBCODE_SELECT_CONTROL_GROUP,
        &payload,
        ORIGIN,
        "FUN_6f379b40→FUN_6f69f8d0→FUN_6f69a920",
        send_body_va(SUBCODE_SELECT_CONTROL_GROUP),
        readings,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(id: u32) -> SelectionMember {
        SelectionMember(id)
    }

    fn snap(ids: &[u32]) -> SelectionSnapshot {
        SelectionSnapshot::from_members(&ids.iter().map(|&i| m(i)).collect::<Vec<_>>())
    }

    #[test]
    fn apply_budget_refund_and_truncation() {
        // 空集：applied=0、globals 门假（快照数>1 不满足）。
        let mut sel = SelectionSet::new();
        let r = sel.apply(&snap(&[]), 0, 0);
        assert_eq!(r.applied, 0);
        assert_eq!(r.budget, SEL_BUDGET);
        assert!(!r.globals_cleared);

        // 重复回填：现 3 员、快照含 2 旧员+4 新员 → budget=9+2=11 全量应用。
        sel.apply(&snap(&[1, 2, 3]), 0, 0);
        let r = sel.apply(&snap(&[1, 2, 10, 11, 12, 13]), 0, 0);
        assert_eq!(r.budget, 9 + 2);
        assert_eq!(r.applied, 6);
        assert_eq!(sel.members(), &[m(1), m(2), m(10), m(11), m(12), m(13)]);

        // 数量边界：满员 12 → 新快照 5 新员预算 0 → applied=0；提交原语尾段
        // 输出数组=截断快照（空）——applied==0 时引擎中段保持/清空行为未
        // 转录（未决⑥），模型按尾段输出语义承载。
        let mut full = SelectionSet::new();
        full.apply(&snap(&(1..=12u32).collect::<Vec<_>>()), 0, 0);
        let r = full.apply(&snap(&[100, 101, 102, 103, 104]), 0, 0);
        assert_eq!(r.budget, 0);
        assert_eq!(r.applied, 0);
        assert_eq!(r.dropped, 5);
        assert!(full.is_empty());

        // 截断：现 8 员、快照 6 新员 → budget=4 → applied=4 保序取前 4。
        let mut sel8 = SelectionSet::new();
        sel8.apply(&snap(&(1..=8u32).collect::<Vec<_>>()), 0, 0);
        let r = sel8.apply(&snap(&[20, 21, 22, 23, 24, 25]), 0, 0);
        assert_eq!(r.budget, 4);
        assert_eq!(r.applied, 4);
        assert_eq!(r.dropped, 2);
        assert_eq!(sel8.members(), &[m(20), m(21), m(22), m(23)]);
    }

    #[test]
    fn apply_replace_removes_absent_members_and_mode_gate() {
        // 移除：换选后旧成员不在新快照即移出（提交原语整体覆写）。
        let mut sel = SelectionSet::new();
        sel.apply(&snap(&[1, 2, 3]), 0, 0);
        sel.apply(&snap(&[3, 4]), 0, 0);
        assert_eq!(sel.members(), &[m(3), m(4)]);

        // 空快照=清空。
        sel.apply(&snap(&[]), 0, 0);
        assert!(sel.is_empty());

        // mode 门：快照数>1 ∧ mode==0 → 清零；mode!=0 不清。
        let mut s1 = SelectionSet::new();
        let r = s1.apply(&snap(&[7, 8]), 0, 0);
        assert!(r.globals_cleared);
        let mut s2 = SelectionSet::new();
        let r = s2.apply(&snap(&[7, 8]), 1, 0);
        assert!(!r.globals_cleared);
        // 单员快照恒不清零。
        let mut s3 = SelectionSet::new();
        let r = s3.apply(&snap(&[7]), 0, 0);
        assert!(!r.globals_cleared);
    }

    #[test]
    fn apply_kind3_forces_budget() {
        // kind==3 → 生效预算强制 12（FUN_6f373c00 `*param_3=='\x03'` 支）。
        let mut sel = SelectionSet::new();
        sel.apply(&snap(&(1..=10u32).collect::<Vec<_>>()), 0, 0);
        let r = sel.apply(&snap(&[30, 31, 32, 33]), 0, COMMIT_KIND_FORCE_BUDGET);
        assert_eq!(r.budget, 2); // 计算预算 12−10
        assert_eq!(r.effective_budget, SEL_BUDGET);
        assert_eq!(r.applied, 4);
    }

    #[test]
    fn group_store_domain_and_group10_empty() {
        let mut g = GroupStore::new();
        assert!(g.assign(0, &[m(1), m(2)]).is_some());
        assert!(g.assign(GROUP_READ_DISPATCH_MAX, &[m(9)]).is_some());
        // 组 10：可写可读但读取通道恒空（FUN_6f272340 无分派支）。
        assert!(g.assign(GROUP_INDEX_MAX, &[m(5), m(6)]).is_some());
        assert_eq!(g.read(GROUP_INDEX_MAX), Some(SelectionSnapshot::default()));
        // 组号>10 域外。
        assert!(g.assign(11, &[m(1)]).is_none());
        assert!(g.read(11).is_none());
        assert_eq!(g.read(0).unwrap().members(), &[m(1), m(2)]);

        // 快照构造去重保首见。
        let s = SelectionSnapshot::from_members(&[m(1), m(2), m(1)]);
        assert_eq!(s.members(), &[m(1), m(2)]);
    }

    #[test]
    fn recall_gates_budget_and_kind3() {
        let mut g = GroupStore::new();
        g.assign(3, &[m(11), m(12), m(13)]);
        let open = RecallGateReadings {
            ui_active: true,
            replay_active: false,
            modal_gate_open: false,
        };

        // 三门拒绝面。
        let mut sel = SelectionSet::new();
        assert_eq!(
            recall(
                &g,
                &mut sel,
                3,
                &RecallGateReadings {
                    ui_active: false,
                    replay_active: false,
                    modal_gate_open: false,
                }
            ),
            Err(RecallReject::UiInactive)
        );
        assert_eq!(
            recall(
                &g,
                &mut sel,
                3,
                &RecallGateReadings {
                    ui_active: true,
                    replay_active: true,
                    modal_gate_open: false,
                }
            ),
            Err(RecallReject::ReplayActive)
        );
        assert_eq!(
            recall(&g, &mut sel, 11, &open),
            Err(RecallReject::GroupIndexOutOfRange(11))
        );

        // 模态门关 → 预算=12（无重选回填支）。
        let mut sel = SelectionSet::new();
        sel.apply(&snap(&[1, 2]), 0, 0);
        let out = recall(&g, &mut sel, 3, &open).unwrap();
        assert_eq!(out.budget, SEL_BUDGET);
        assert!(out.globals_pre_cleared);
        assert_eq!(sel.members(), &[m(11), m(12), m(13)]);

        // 模态门开 → 预算=12−现数（>0 → 全组应用，提交 kind=3）。
        let mut sel2 = SelectionSet::new();
        sel2.apply(&snap(&[1, 2]), 0, 0);
        let out = recall(
            &g,
            &mut sel2,
            3,
            &RecallGateReadings {
                ui_active: true,
                replay_active: false,
                modal_gate_open: true,
            },
        )
        .unwrap();
        assert_eq!(out.budget, SEL_BUDGET - 2);
        assert_eq!(sel2.members(), &[m(11), m(12), m(13)]);

        // 模态门开 ∧ 现数满 12 → 预算 0 → 循环即刻断 → 空选。
        let mut sel4 = SelectionSet::new();
        sel4.apply(&snap(&(1..=12u32).collect::<Vec<_>>()), 0, 0);
        let out = recall(
            &g,
            &mut sel4,
            3,
            &RecallGateReadings {
                ui_active: true,
                replay_active: false,
                modal_gate_open: true,
            },
        )
        .unwrap();
        assert_eq!(out.budget, 0);
        assert_eq!(out.applied.applied, 0);
        assert!(sel4.is_empty());

        // 组员>12 → 提交 kind=3 → applied=min(12, 组员数)。
        let many: Vec<SelectionMember> = (20..=35u32).map(m).collect();
        g.assign(5, &many);
        let mut sel5 = SelectionSet::new();
        let out = recall(&g, &mut sel5, 5, &open).unwrap();
        assert_eq!(out.applied.applied, SEL_BUDGET);
        assert_eq!(sel5.count(), SEL_BUDGET);
        assert_eq!(sel5.members()[0], m(20));

        // 组 10 唤回=空选（读取通道空）。
        g.assign(GROUP_INDEX_MAX, &[m(5)]);
        let mut sel3 = SelectionSet::new();
        sel3.apply(&snap(&[1]), 0, 0);
        let out = recall(&g, &mut sel3, GROUP_INDEX_MAX, &open).unwrap();
        assert!(out.group.is_empty());
        assert!(sel3.is_empty());
    }

    #[test]
    fn wire_codec_vectors_and_roundtrip() {
        // 0x16/0x17 字节钉值：[u8][u16 LE][N×(u32,u32) LE]。
        let pairs = [
            WirePair {
                a: 0x0403_0201,
                b: 0x0807_0605,
            },
            WirePair {
                a: 1,
                b: 0xffff_ffff,
            },
        ];
        let bytes = encode_selection_array_payload(2, &pairs);
        assert_eq!(
            bytes,
            vec![
                0x02, 0x02, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x01, 0x00, 0x00,
                0x00, 0xff, 0xff, 0xff, 0xff
            ]
        );
        let (mode, back) = decode_selection_array_payload(&bytes).unwrap();
        assert_eq!(mode, 2);
        assert_eq!(back, pairs);

        // 空对：N=0 三字节载荷。
        assert_eq!(
            encode_selection_array_payload(0, &[]),
            vec![0x00, 0x00, 0x00]
        );
        assert_eq!(
            decode_selection_array_payload(&[0x00, 0x00, 0x00]).unwrap(),
            (0, vec![])
        );

        // 错误面：截断/尾残余。
        assert_eq!(
            decode_selection_array_payload(&[]),
            Err(SelectionWireError::Truncated { need: 1, have: 0 })
        );
        assert_eq!(
            decode_selection_array_payload(&[0x01, 0x01]),
            Err(SelectionWireError::Truncated { need: 2, have: 1 })
        );
        assert_eq!(
            decode_selection_array_payload(&[0x01, 0x01, 0x00, 0xaa]),
            Err(SelectionWireError::Truncated { need: 8, have: 1 })
        );
        assert_eq!(
            decode_selection_array_payload(&[0x01, 0x00, 0x00, 0xbb]),
            Err(SelectionWireError::Trailing(1))
        );

        // 0x18：[b19][b18] 序（收发同序，FUN_6f314500/0x6f3141d0）。
        assert_eq!(encode_select_control_group_payload(3, 1), [3, 1]);
        assert_eq!(
            decode_select_control_group_payload(&[3, 1]).unwrap(),
            (3, 1)
        );
        assert_eq!(
            decode_select_control_group_payload(&[3]),
            Err(SelectionWireError::Truncated { need: 2, have: 1 })
        );
        assert_eq!(
            decode_select_control_group_payload(&[3, 1, 0]),
            Err(SelectionWireError::Trailing(1))
        );
    }

    #[test]
    fn selection_to_command_byte_chain() {
        use crate::netcmd::chain::ChainRecord;
        use crate::netcmd::SEND_LIMIT_BYTES;
        use crate::replay;

        // 选择状态 → 0x16 命令 → 出站 → 链记录字节链。
        let mut sel = SelectionSet::new();
        sel.apply(&snap(&[1, 2, 3]), 0, 0);
        let snap = sel.snapshot();
        let pairs: Vec<WirePair> = snap
            .members()
            .iter()
            .map(|m| WirePair { a: m.0, b: 0 })
            .collect();
        let mut outbox = CommandOutbox::new();
        let entry = enqueue_selection_modify(&mut outbox, 0, &pairs, &SendGateReadings::OPEN)
            .expect("门开入队");
        assert_eq!(entry.subcode, SUBCODE_SELECTION_MODIFY);
        assert_eq!(entry.code, crate::netcmd::code(SUBCODE_SELECTION_MODIFY));
        assert_eq!(entry.code, 0x000a_0016);
        assert_eq!(entry.name, "UnitSelectionModify");
        assert_eq!(entry.origin, ORIGIN);
        assert_eq!(entry.send_core_va, 0x6f69_ad70); // SEND_PATHS 0x16 行
        assert_eq!(entry.payload, encode_selection_array_payload(0, &pairs));

        // flush_frame：命令流=[子码][载荷]，批次=[键][len u16][流]。
        let rec: ChainRecord = outbox
            .flush_frame(replay::SUBCODE_TIME_EVENT, 0x01, 0, false)
            .expect("0x1e 帧装配");
        let mut want_stream = vec![SUBCODE_SELECTION_MODIFY];
        want_stream.extend_from_slice(&encode_selection_array_payload(0, &pairs));
        let mut want = vec![0x01u8];
        want.extend_from_slice(&(want_stream.len() as u16).to_le_bytes());
        want.extend_from_slice(&want_stream);
        assert_eq!(rec.data, want);

        // 0x17/0x18 入队链与发送体 VA 锚（SEND_PATHS 单一源）。
        let mut ob2 = CommandOutbox::new();
        let e17 =
            enqueue_define_control_group(&mut ob2, 1, &pairs, &SendGateReadings::OPEN).unwrap();
        assert_eq!(e17.code, 0x000a_0017);
        assert_eq!(e17.name, "UnitDefineControlGroup");
        assert_eq!(e17.send_core_va, 0x6f69_9da0);
        let e18 = enqueue_select_control_group(&mut ob2, 3, 1, &SendGateReadings::OPEN).unwrap();
        assert_eq!(e18.code, 0x000a_0018);
        assert_eq!(e18.name, "UnitSelectControlGroup");
        assert_eq!(e18.send_core_va, 0x6f69_a920);
        assert_eq!(e18.payload, [3, 1]);

        // 0x400 数据量门：选择族载荷逐条累计越限拒绝。
        let mut ob3 = CommandOutbox::new();
        let big: Vec<WirePair> = (0..u16::MAX)
            .map(|i| WirePair {
                a: i as u32,
                b: i as u32,
            })
            .collect();
        let mut rejected = None;
        for _ in 0..64 {
            match enqueue_selection_modify(&mut ob3, 0, &big, &SendGateReadings::OPEN) {
                Ok(_) => {}
                r @ Err(OutboxReject::BudgetExceeded { .. }) => {
                    rejected = r.err();
                    break;
                }
                Err(e) => panic!("非预算拒绝：{e:?}"),
            }
        }
        let Some(OutboxReject::BudgetExceeded {
            buffered, limit, ..
        }) = rejected
        else {
            panic!("0x400 预算门未触发");
        };
        assert!(buffered <= SEND_LIMIT_BYTES && limit == SEND_LIMIT_BYTES);

        // 发送门关：三族同拒（turn 门读数）。
        let mut ob4 = CommandOutbox::new();
        let closed = SendGateReadings {
            state_record: 2,
            ..SendGateReadings::OPEN
        };
        assert!(matches!(
            enqueue_selection_modify(&mut ob4, 0, &[], &closed),
            Err(OutboxReject::TurnGateNotOpen { .. })
        ));
        assert!(matches!(
            enqueue_define_control_group(&mut ob4, 0, &[], &closed),
            Err(OutboxReject::TurnGateNotOpen { .. })
        ));
        assert!(matches!(
            enqueue_select_control_group(&mut ob4, 0, 0, &closed),
            Err(OutboxReject::TurnGateNotOpen { .. })
        ));
    }

    #[test]
    fn anchors_match_sendpaths_and_evidence() {
        // 发送体 VA 单一源：SEND_PATHS 表行（0x16 Direct/0x17 Collapsed/0x18 Direct）。
        for (sub, va) in [
            (SUBCODE_SELECTION_MODIFY, 0x6f69_ad70u32),
            (SUBCODE_DEFINE_CONTROL_GROUP, 0x6f69_9da0),
            (SUBCODE_SELECT_CONTROL_GROUP, 0x6f69_a920),
        ] {
            assert_eq!(send_body_va(sub), va);
            let row = crate::netcmd::sendpaths::send_path_by_command(sub)
                .next()
                .unwrap();
            assert_eq!(row.command.unwrap().1, sub);
            assert_eq!(row.band, crate::netcmd::sendpaths::SendBand::Unit);
        }
        // 序列化助手 VA（发侧三体）。
        assert_eq!(
            crate::netcmd::sendpaths::send_path_by_command(SUBCODE_SELECTION_MODIFY)
                .next()
                .unwrap()
                .pack_call,
            Some(0x6f31_4590)
        );
        assert_eq!(
            crate::netcmd::sendpaths::send_path_by_command(SUBCODE_DEFINE_CONTROL_GROUP)
                .next()
                .unwrap()
                .pack_call,
            Some(0x6f31_4340)
        );
        assert_eq!(
            crate::netcmd::sendpaths::send_path_by_command(SUBCODE_SELECT_CONTROL_GROUP)
                .next()
                .unwrap()
                .pack_call,
            Some(0x6f31_4500)
        );
        // 引擎锚（E-0262 事实②③）。
        assert_eq!(FN_SELECTION_APPLY, 0x6f37_9120);
        assert_eq!(FN_SELECTION_COMMIT, 0x6f37_3c00);
        assert_eq!(FN_GROUP_RECALL_UI, 0x6f37_9b40);
        assert_eq!(FN_GROUP_DEFINE_UI, 0x6f37_6360);
        assert_eq!(FN_GROUP_READ, 0x6f27_2340);
        assert_eq!(FN_SELECTION_SNAPSHOT, 0x6f27_5d90);
        assert_eq!(FN_SUBGROUP_SNAPSHOT, 0x6f27_5b80);
        assert_eq!(FN_SELECTED_COUNT, 0x6f27_2610);
        assert_eq!(FN_CHAIN_MEMBER, 0x6f27_2bc0);
        assert_eq!(FN_SELECTION_WIRE_ORCHESTRATOR, 0x6f27_35e0);
        assert_eq!(FN_GLOBALS_CLEAR, 0x6f67_7e90);
        // 域常量。
        assert_eq!(SEL_BUDGET, 12);
        assert_eq!(GROUP_INDEX_MAX, 10);
        assert_eq!(GROUP_READ_DISPATCH_MAX, 9);
        assert_eq!(COMMIT_KIND_FORCE_BUDGET, 3);
    }

    #[test]
    fn selection_compare_base_rule() {
        // FUN_6f674250 段1（R408 ①＋R415 定谳①）：位旗沉底 −100000／缺省 0
        assert_eq!(FN_SELECTION_COMPARE_ASSEMBLE, 0x6f67_4250);
        assert_eq!(SELECTION_COMPARE_FLAGS_MASK, 0xc000_0000);
        assert_eq!(SELECTION_COMPARE_FLAG_SINK, -100_000);
        assert_eq!(SELECTION_COMPARE_DEFAULT, 0);
        assert_eq!(selection_compare_base(0), 0);
        assert_eq!(selection_compare_base(0x4000_0000), -100_000, "bit30");
        assert_eq!(selection_compare_base(0x8000_0000), -100_000, "bit31");
        assert_eq!(selection_compare_base(0xc000_0000), -100_000, "双位");
        assert_eq!(
            selection_compare_base(0x1_0000 | 0x200_0000),
            0,
            "低带位旗不触发（bit16/bit25 非位旗支）"
        );
        // BSS 常量槽族（R415 ① thunk 族六槽）
        assert_eq!(
            BSS_CONSTANT_SLOTS,
            [
                (0x6fbb_81c4, -100_000),
                (0x6fbb_81c8, -10_000),
                (0x6fbb_81d0, -1),
                (0x6fbb_8294, 9_999),
                (0x6fbb_8298, 10_000),
                (0x6fbb_81f8, 9),
            ]
        );
    }
}
