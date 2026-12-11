//! 区域 enter/leave 上游检测链（E-0267 消费；纯消费零新取证，2026-11-17）。
//!
//! 可执行转录（asm/.c 权威，`evidence/summaries/r3b-region_master.txt`+
//! e0267.md §4/§5）：跨格检测站 [`detect_cell_change`]（FUN_6f11c150=
//! NIpse::CPoPosCl 槽21：格坐标变更驱动）→标签过滤转发 [`tag_filter_relay`]
//! （FUN_6f03a3b0=CAgentBaseAbs 槽8：4CC 白名单）→region 路由
//! [`region_route`]（FUN_6f042c20 槽6）→enter/leave 派发
//! [`region_dispatch`]（FUN_6f0425e0/2630：provider 链门+source+静态单例
//! 填充）→region 树槽5 桶走查=火面移交（tick_exec `emit_region_event`，
//! E-0263 §3 下游）。
//!
//! 未闭边界（结构化，不猜不吞）：
//! - 量化体 FUN_6f053a90/FUN_6f052f30 体未档（E-0269 未决④邻域）→新格
//!   坐标=调用方显式输入；
//! - 空间注册侧 rect 写链未逐（e0267 未决③）→[`ProximityMap`] 条目=
//!   显式输入（挂接由调用方）；位图（mgr+0x98）=空查加速面不承载语义，
//!   模型=槽链遍历等价；引用计数 [obj+0x3c]=调用方管理；
//! - CAgentBaseAbs 族具体子类身份未决⑥→宿主=显式 id；[host+0x54] 持有
//!   形态未逐→转发目标=显式绑定输入（[`ProximityMap::bind_region`]）；
//! - 记录栈 8 满拒后的流向未逐句→模型=检测中止（保守面，报告承载）；
//! - enter 事件无动态 ctor 不对称（未决④）→事件单例=值记录非对象族。
//!
//! **派发接收方与 region 绑定（2026-12-11 REGION-EVENT-W 接线刀）**：引擎每条
//! 记录由当轮条目宿主的虚调送出——`[entry+0x30]宿主->vt+0x20(槽8)(&record)`
//! （§4 leave/enter 两道的调用形），record 本体只有 `{orp^,ucp`,tag,comp}` 四
//! dword，**接收方在调用点 ECX**。故 [`DetectRecord::host`]=记录携带的调用点
//! 接收方（非记录字段），region 目标=该宿主 `[+0x54]`（[`ProximityMap`] 对象
//! 域绑定，未决⑥显式输入）；记录→事件的接线=script_runtime
//! `tick_exec::region_wire`（[`crate::script_runtime::tick_exec::TickExecDomain::
//! wire_region_detect`]）。

// ===== 常量锚（e0267.md §2/§3/§4） =====

/// 跨格检测站（NIpse::CPoPosCl 槽21；vtable 0x6f96095c 直名）。
pub const FN_DETECT_STATION: u32 = 0x6f11_c150;
/// 标签过滤转发体（CAgentBaseAbs 槽8；vtable 0x6f95288c 直名）。
pub const FN_TAG_RELAY: u32 = 0x6f03_a3b0;
/// region 槽6 标签路由（CTriggerRegion vtable 0x6f952a00 槽6）。
pub const FN_REGION_ROUTE: u32 = 0x6f04_2c20;
/// enter 派发体（槽内 0x63702665 臂）。
pub const FN_DISPATCH_ENTER: u32 = 0x6f04_25e0;
/// leave 派发体（槽内 0x6370266c 臂）。
pub const FN_DISPATCH_LEAVE: u32 = 0x6f04_2630;
/// CTriggerRegion vtable（COL 0x6fa6c77c→TD 0x6fb7af90 直名；24 槽）。
pub const VT_CTRIGGER_REGION: u32 = 0x6f95_2a00;
/// enter 静态单例 .data 位（0x6fb597f0；键 0x401900c8@+8）。
pub const SINGLETON_ENTER: u32 = 0x6fb5_97f0;
/// leave 静态单例 .data 位（0x6fb59808；键 0x401900c9@+8）。
pub const SINGLETON_LEAVE: u32 = 0x6fb5_9808;
/// enter 订阅类别键（FUN_6f042c80 thunk `68 c8 00 19 40` 字节钉值）。
pub const ATTACH_KEY_ENTER: u32 = 0x4019_00c8;
/// leave 订阅类别键。
pub const ATTACH_KEY_LEAVE: u32 = 0x4019_00c9;
/// enter 事件记录 tag（4CC "e&pc"）。
pub const TAG_ENTER: u32 = 0x6370_2665;
/// leave 事件记录 tag（4CC "l&pc"）。
pub const TAG_LEAVE: u32 = 0x6370_266c;
/// record 头 dword（"orp^"——FUN_6f11c150 记录形）。
pub const RECORD_ORP: u32 = 0x5e70_726f;
/// record 第二 dword（"ucp`"）。
pub const RECORD_UCP: u32 = 0x6070_6375;
/// 记录栈容量（FUN_6f109680 八层满拒）。
pub const RECORD_STACK_CAP: usize = 8;

/// 4CC 标签白名单（FUN_6f03a3b0 15 tag 全表；e0267.md §4——成员身份
/// 语义=未决⑦，值=asm 直读）。
pub const TAG_WHITELIST: &[u32] = &[
    0x6370_2661,
    0x6370_2662,
    TAG_ENTER,
    TAG_LEAVE,
    0x6370_266f,
    0x6370_2671,
    0x6370_2677,
    0x6370_2678,
    0x6070_656f,
    0x6070_6570,
    0x6066_636c,
    0x606c_6b6c,
    0x6070_6965,
    0x6072_746c,
    0x706a_7e65,
];

/// [obj+0x40] 旗域（e0267.md §4：可通知/墓碑/enter 位）。
pub mod obj_flags {
    /// 可通知旗（与 FUN_6f0fa240 同旗域；清=跳过通知）。
    pub const NOTIFIABLE: u32 = 0x1000_0000;
    /// 墓碑（跳过）。
    pub const TOMBSTONE: u32 = 0x0200_0000;
    /// enter 位（FUN_6f0fa400 标记）。
    pub const ENTER_BIT: u32 = 0x0100_0000;
}

// ===== 空间索引（CProximityMap 结构面；e0267.md §5） =====

/// 空间索引（CProximityMap：格→条目链；宽 [mgr+0x3c]、槽头表 [mgr+0x28]、
/// 世代基 [mgr+0xb4]、记录栈 [mgr+0x210/+0x230]）。
///
/// 注册侧（rect→格挂接）=未决③：条目由调用方显式挂入 [`ProximityMap::attach`]；
/// 摘链=注销哨兵 [`ProximityMap::detach`]（FUN_6f1ae2b0 摘链+FUN_6f0fa210
/// 复检的模型面）。世代戳与 enter 位标记=[obj+0x38]/[obj+0x40] **对象域**
/// ——同对象跨格共享（多格区域在旧/新两 pass 重复出现时经双代标去重）。
#[derive(Debug, Clone, Default)]
pub struct ProximityMap {
    /// 世代基（mgr+0xb4；每轮检测 +1/+2 双代推进）。
    pub generation: u32,
    /// [obj+0x38] 世代戳（对象域，跨格共享）。
    stamps: std::collections::BTreeMap<u32, u32>,
    /// FUN_6f0fa400 enter 位标记面（对象域）。
    enter_marks: std::collections::BTreeSet<u32>,
    /// 记录栈（FUN_6f109680/6c0 push/pop；mgr+0x210 数组）。
    record_stack: Vec<u32>,
    /// 条目宿主 `[+0x54]` 目标对象（对象域；region 域成员=CTriggerRegion，
    /// e0267 §4；持有形态=未决⑥→显式绑定，见 [`Self::bind_region`]）。
    host_targets: std::collections::BTreeMap<u32, i32>,
    cells: std::collections::BTreeMap<(i32, i32), Vec<ProximityCellEntry>>,
}

/// 一条格条目（mgr+0x78 链 8B/项；[entry+0x30] 宿主/[entry+0x38] 注销
/// 哨兵；[obj+0x40] 旗在 [`ProximityMap`] 对象域另存——attach 时拷入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProximityCellEntry {
    /// [entry+0x30] 宿主 id（CAgentBaseAbs 族；身份=未决⑥显式承载）。
    pub host: u32,
    /// [entry+0x38]=−1 注销哨兵。
    pub detached: bool,
    /// [obj+0x40] 旗快照（可通知/墓碑/enter 位）。
    pub flags_40: u32,
}

impl ProximityMap {
    pub fn new() -> Self {
        Self::default()
    }

    /// 条目挂入格（注册侧=显式输入；同对象可挂多格=多格区域覆盖）。
    pub fn attach(&mut self, cell: (i32, i32), host: u32, flags_40: u32) {
        self.cells
            .entry(cell)
            .or_default()
            .push(ProximityCellEntry {
                host,
                detached: false,
                flags_40,
            });
    }

    /// 注销哨兵（该对象全格条目标 −1）。
    pub fn detach(&mut self, host: u32) {
        for v in self.cells.values_mut() {
            for e in v.iter_mut() {
                if e.host == host {
                    e.detached = true;
                }
            }
        }
    }

    /// 宿主 `[+0x54]` 目标绑定（region 域成员；持有形态=E-0267 未决⑥→显式
    /// 输入）。`region=0`＝空句柄面（[`Self::host_region`] 读作未绑定——同
    /// 注册侧 region=0 缺席即返，e0267 §6）。
    pub fn bind_region(&mut self, host: u32, region: i32) {
        self.host_targets.insert(host, region);
    }

    /// 解绑（条目释放镜像 `FUN_6f0fa240` 的产品面——[entry+0x40] 旗清之外
    /// 的宿主级绑定清除；绑定本身=显式输入，动态写方未逐）。
    pub fn unbind_region(&mut self, host: u32) {
        self.host_targets.remove(&host);
    }

    /// 宿主 `[+0x54]` 目标读数（None=空/未绑定→白名单命中也不转发，
    /// 即 4CC 转发体的 `[this+0x54]` 目标面）。
    pub fn host_region(&self, host: u32) -> Option<i32> {
        match self.host_targets.get(&host).copied() {
            Some(r) if r != 0 => Some(r),
            _ => None,
        }
    }

    /// 格条目链（槽头→stride8 走查的模型面）。
    pub fn cell_entries(&self, cell: (i32, i32)) -> &[ProximityCellEntry] {
        self.cells.get(&cell).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// enter 位标记读面（FUN_6f0fa400 置位结果）。
    pub fn enter_marked(&self, host: u32) -> bool {
        self.enter_marks.contains(&host)
    }

    /// 世代戳读面（[obj+0x38]）。
    pub fn stamp_of(&self, host: u32) -> u32 {
        self.stamps.get(&host).copied().unwrap_or(0)
    }

    fn record_stack_push(&mut self, comp: u32) -> bool {
        if self.record_stack.len() >= RECORD_STACK_CAP {
            return false;
        }
        self.record_stack.push(comp);
        true
    }

    fn record_stack_pop(&mut self) {
        self.record_stack.pop();
    }
}

// ===== 跨格检测站（FUN_6f11c150 全链） =====

/// 位置组件检测态（comp：门 [comp+0xa8]/现行格 [comp+0xd0/+0xd4]/owner=
/// provider 链解析结果 [+0xc]→[[+0x30]]→[+0x54]——链形注记，源=显式）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PosCompDetect {
    /// [comp+0xa8] 门（0=不检测）。
    pub gate_a8: u32,
    /// [comp+0xd0/+0xd4] 现行格（None=初始哨兵 +0xc/+0x10=−1）。
    pub cell: Option<(i32, i32)>,
    /// provider 链 owner（进/出单位——派发体 source）。
    pub owner_unit: i32,
}

/// 一条转发记录（FUN_6f11c150 record 形：{orp^, ucp`, tag, comp}）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetectRecord {
    /// record+0 头 dword。
    pub head_orp: u32,
    /// record+4 第二 dword。
    pub head_ucp: u32,
    /// record+8 tag（TAG_ENTER/TAG_LEAVE）。
    pub tag: u32,
    /// record+0xc 位置组件 id。
    pub comp: u32,
    /// **派发接收方**＝当轮条目宿主 `[entry+0x30]`（`->vt+0x20` 槽8 调用点
    /// ECX；**非 record 字段**——record 本体仅四 dword，接收方在调用点）。
    pub host: u32,
}

/// 一轮检测产出（leave/enter 双道 relay 记录集）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DetectReport {
    /// 记录栈 push 成功位（false=八层满拒→检测中止保守面）。
    pub record_pushed: bool,
    /// leave 道（旧格剩项；三 entry 门后）。
    pub leave: Vec<DetectRecord>,
    /// enter 道（新格剩项）。
    pub enter: Vec<DetectRecord>,
    /// 双代标去重命中数（同对象旧/新两格两清）。
    pub deduped: usize,
    /// 墓碑跳过数（0x2000000 门）。
    pub tombstone_skipped: usize,
    /// 不可通知跳过数（0x10000000 门=清）。
    pub not_notifiable_skipped: usize,
    /// enter 位标记数（FUN_6f0fa400）。
    pub enter_bit_marked: usize,
    /// 检测后组件现行格（中止=不变）。
    pub new_cell: Option<(i32, i32)>,
}

/// 跨格检测（FUN_6f11c150 全链：门→格比较→记录栈→新旧格条目→世代戳
/// 双代标+三旗门→嵌套去重→leave/enter 双道→记录栈 pop+格更新）。
///
/// 序：`[comp+0xa8]==0`→零动作；新格==现行格→零动作（量化体未档→
/// new_cell=显式输入）；变更→记录栈 push（8 满拒→**检测中止**保守面——
/// 拒后流未逐句）；旧格 pass=对象域世代 +1 标记（未本轮标者入旧表；
/// 墓碑/不可通知跳过）；新格 pass=+2（旧表已标=**同对象两清去重**不入
/// 新表；未标者入新表+enter 位标记）；leave 道=旧表剩项过 `¬detached ∧
/// host≠0` 门产 `TAG_LEAVE` 记录（含被新 pass 去重者剔除）；enter 道同形
/// `TAG_ENTER`；pop+格坐标更新。
pub fn detect_cell_change(
    mgr: &mut ProximityMap,
    comp: &mut PosCompDetect,
    comp_id: u32,
    new_cell: (i32, i32),
) -> DetectReport {
    let mut report = DetectReport {
        new_cell: comp.cell,
        ..Default::default()
    };
    if comp.gate_a8 == 0 {
        return report;
    }
    if comp.cell == Some(new_cell) {
        return report;
    }
    if !mgr.record_stack_push(comp_id) {
        return report; // 八层满拒→中止（保守面）。
    }
    report.record_pushed = true;
    mgr.generation = mgr.generation.wrapping_add(1);
    let gen_old = mgr.generation;
    mgr.generation = mgr.generation.wrapping_add(1);
    let gen_new = mgr.generation;

    let old_cell = comp.cell;
    // pass 快照迭代（链走查读面与对象域写面分离）。
    fn live(m: &ProximityMap, cell: (i32, i32), rep: &mut DetectReport) -> Vec<ProximityCellEntry> {
        m.cell_entries(cell)
            .iter()
            .filter(|e| {
                if e.detached {
                    return false;
                }
                if e.flags_40 & obj_flags::TOMBSTONE != 0 {
                    rep.tombstone_skipped += 1;
                    return false;
                }
                if e.flags_40 & obj_flags::NOTIFIABLE == 0 {
                    rep.not_notifiable_skipped += 1;
                    return false;
                }
                true
            })
            .copied()
            .collect()
    }
    // 旧格 pass：对象域未本轮标→标 gen_old 入旧表。
    let mut old_list: Vec<u32> = Vec::new();
    if let Some(oc) = old_cell {
        for e in live(mgr, oc, &mut report) {
            let s = mgr.stamp_of(e.host);
            if s != gen_old && s != gen_new {
                mgr.stamps.insert(e.host, gen_old);
                old_list.push(e.host);
            }
        }
    }
    // 新格 pass：旧表已标（gen_old）→标 gen_new 两清去重；未标→入新表。
    let mut new_list: Vec<u32> = Vec::new();
    for e in live(mgr, new_cell, &mut report) {
        let s = mgr.stamp_of(e.host);
        if s == gen_old {
            mgr.stamps.insert(e.host, gen_new);
            report.deduped += 1;
            continue;
        }
        if s != gen_new {
            mgr.stamps.insert(e.host, gen_new);
            if e.flags_40 & obj_flags::ENTER_BIT != 0 {
                mgr.enter_marks.insert(e.host);
                report.enter_bit_marked += 1;
            }
            new_list.push(e.host);
        }
    }
    // 双道：¬detached∧host≠0 门（遍历承载 entry≠0；去重者剔除后产记录——
    // 记录携带调用点接收方=该条目的宿主，e0267 §4 `[entry+0x30]->vt+0x20`）。
    let rec = |tag: u32, host: u32| DetectRecord {
        head_orp: RECORD_ORP,
        head_ucp: RECORD_UCP,
        tag,
        comp: comp_id,
        host,
    };
    for host in &old_list {
        if mgr.stamp_of(*host) == gen_new {
            continue; // 新 pass 两清。
        }
        report.leave.push(rec(TAG_LEAVE, *host));
    }
    for host in &new_list {
        report.enter.push(rec(TAG_ENTER, *host));
    }
    mgr.record_stack_pop();
    comp.cell = Some(new_cell);
    report.new_cell = comp.cell;
    report
}

// ===== 标签过滤转发（FUN_6f03a3b0）与 region 路由/派发 =====

/// 转发结局（4CC 白名单门）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelayOutcome {
    /// 命中白名单→[this+0x54] 目标槽6 (键, record) 转发。
    Forwarded { tag: u32, target_bound: bool },
    /// 未命中（记录丢弃）。
    NotWhitelisted(u32),
}

/// 标签过滤转发（FUN_6f03a3b0=CAgentBaseAbs 槽8）：键=[record+8] 过 4CC
/// 白名单→命中则 `[this+0x54]->vt+0x18（槽6）(键,record)`。
/// `target_bound`= [+0x54] 目标非空（region 绑定在场——持有形态未决⑥）。
pub fn tag_filter_relay(record: &DetectRecord, target_bound: bool) -> RelayOutcome {
    if TAG_WHITELIST.contains(&record.tag) {
        RelayOutcome::Forwarded {
            tag: record.tag,
            target_bound,
        }
    } else {
        RelayOutcome::NotWhitelisted(record.tag)
    }
}

/// region 事件种类（FUN_6f042c20 槽6 两臂）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionEventKind {
    /// 0x63702665→FUN_6f0425e0。
    Enter,
    /// 0x6370266c→FUN_6f042630。
    Leave,
}

impl RegionEventKind {
    /// CScriptEvent 固定键（drain 体 `键=0x80206-(flag!=0)`）。
    pub fn script_key(self) -> u32 {
        match self {
            RegionEventKind::Enter => 0x80205,
            RegionEventKind::Leave => 0x80206,
        }
    }
}

/// region 路由（FUN_6f042c20：param_1 tag 两臂；其余 tag 无动作）。
pub fn region_route(tag: u32) -> Option<RegionEventKind> {
    match tag {
        TAG_ENTER => Some(RegionEventKind::Enter),
        TAG_LEAVE => Some(RegionEventKind::Leave),
        _ => None,
    }
}

/// 派发产出事件（静态单例填充：{键, source, ECX=region}）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionDispatchEvent {
    /// 单例键（enter=0x401900c8/leave=0x401900c9）。
    pub attach_key: u32,
    /// source（进/出单位=provider 链 [+0xc]→[[+0x30]]→[+0x54] 解析；模型=
    /// comp.owner_unit 显式承载）。
    pub source_unit: i32,
    /// region（ECX 入单例 +0x14 extra 槽）。
    pub region: u32,
}

/// enter/leave 派发（FUN_6f0425e0/2630：thunk 门 `[comp+0xc]→[[+0x30]]≠0`→
/// source=`[*([+0x30])+0x54]`→填静态单例→region 槽5 桶走查移交）。
///
/// 门败（provider 链断）→None（零派发）；`provider_chain_bound`=显式输入
/// （链形 [+0xc]→[+0x30] 在场；体未逐句=显式边界注记）。
pub fn region_dispatch(
    kind: RegionEventKind,
    region: u32,
    comp: &PosCompDetect,
    provider_chain_bound: bool,
) -> Option<RegionDispatchEvent> {
    if !provider_chain_bound {
        return None;
    }
    Some(RegionDispatchEvent {
        attach_key: match kind {
            RegionEventKind::Enter => ATTACH_KEY_ENTER,
            RegionEventKind::Leave => ATTACH_KEY_LEAVE,
        },
        source_unit: comp.owner_unit,
        region,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comp(gate: u32, cell: Option<(i32, i32)>) -> PosCompDetect {
        PosCompDetect {
            gate_a8: gate,
            cell,
            owner_unit: 7,
        }
    }

    #[test]
    fn detect_gates_and_cell_update() {
        let mut mgr = ProximityMap::new();
        // 门关/同格：零动作。
        let mut c = comp(0, None);
        let r = detect_cell_change(&mut mgr, &mut c, 1, (0, 0));
        assert!(!r.record_pushed && r.leave.is_empty() && r.enter.is_empty());
        let mut c = comp(1, Some((0, 0)));
        let r = detect_cell_change(&mut mgr, &mut c, 1, (0, 0));
        assert!(r.leave.is_empty() && r.enter.is_empty());
        assert_eq!(c.cell, Some((0, 0)));
    }

    #[test]
    fn detect_record_stack_cap_aborts() {
        // 八层满拒→检测中止保守面（无格更新）。
        let mut mgr = ProximityMap::new();
        for _ in 0..crate::world_runtime::region_detect::RECORD_STACK_CAP {
            mgr.record_stack_push(0xFFFF);
        }
        mgr.attach((1, 0), 21, obj_flags::NOTIFIABLE);
        let mut c = comp(1, Some((0, 0)));
        let r = detect_cell_change(&mut mgr, &mut c, 9, (1, 0));
        assert!(!r.record_pushed);
        assert!(r.enter.is_empty());
        assert_eq!(c.cell, Some((0, 0)), "中止=格不更新");
    }

    #[test]
    fn detect_leave_enter_channels_and_gates() {
        // 旧格 A：可通知×2+墓碑+不可通知；新格 B：可通知×1——跨格=
        // leave 两道、enter 一道、双跳过计数、格更新。
        let mut mgr = ProximityMap::new();
        mgr.attach((0, 0), 11, obj_flags::NOTIFIABLE);
        mgr.attach((0, 0), 12, obj_flags::NOTIFIABLE);
        mgr.attach((0, 0), 13, obj_flags::NOTIFIABLE | obj_flags::TOMBSTONE);
        mgr.attach((0, 0), 14, 0);
        mgr.attach((1, 0), 21, obj_flags::NOTIFIABLE);
        let mut c = comp(1, Some((0, 0)));
        let r = detect_cell_change(&mut mgr, &mut c, 9, (1, 0));
        assert!(r.record_pushed);
        assert_eq!(r.leave.len(), 2, "A 剩两项");
        assert!(r.leave.iter().all(|x| x.tag == TAG_LEAVE));
        assert_eq!(r.enter.len(), 1);
        assert_eq!(r.enter[0].tag, TAG_ENTER);
        assert_eq!(r.tombstone_skipped, 1);
        assert_eq!(r.not_notifiable_skipped, 1);
        assert_eq!(c.cell, Some((1, 0)), "pop+格更新");
    }

    #[test]
    fn detect_multicell_region_dedup() {
        // 同对象（多格区域）覆盖旧/新两格→双代标两清，零 leave/enter。
        let mut mgr = ProximityMap::new();
        mgr.attach((0, 0), 31, obj_flags::NOTIFIABLE);
        mgr.attach((1, 0), 31, obj_flags::NOTIFIABLE); // 同 host 跨两格
        let mut c = comp(1, Some((0, 0)));
        let r = detect_cell_change(&mut mgr, &mut c, 9, (1, 0));
        assert_eq!(r.deduped, 1, "同对象两清");
        assert!(r.leave.is_empty() && r.enter.is_empty(), "区域内移动零道");
        // enter 位标记：新格独占对象带 ENTER_BIT→FUN_6f0fa400 面。
        let mut mgr2 = ProximityMap::new();
        mgr2.attach((1, 0), 32, obj_flags::NOTIFIABLE | obj_flags::ENTER_BIT);
        let mut c2 = comp(1, Some((0, 0)));
        let r2 = detect_cell_change(&mut mgr2, &mut c2, 9, (1, 0));
        assert_eq!(r2.enter_bit_marked, 1);
        assert!(mgr2.enter_marked(32));
    }

    #[test]
    fn detach_sentinel_suppresses_channel() {
        // 注销哨兵（[entry+0x38]=−1）→旧格剩项不产 leave。
        let mut mgr = ProximityMap::new();
        mgr.attach((0, 0), 41, obj_flags::NOTIFIABLE);
        mgr.detach(41);
        let mut c = comp(1, Some((0, 0)));
        let r = detect_cell_change(&mut mgr, &mut c, 9, (1, 0));
        assert!(r.leave.is_empty(), "注销哨兵门");
    }

    #[test]
    fn records_carry_call_site_host_and_region_binding() {
        // 记录携带调用点接收方（条目宿主）；宿主 [+0x54] 绑定=对象域显式输入。
        let mut mgr = ProximityMap::new();
        mgr.attach((0, 0), 51, obj_flags::NOTIFIABLE);
        mgr.attach((1, 0), 52, obj_flags::NOTIFIABLE);
        mgr.bind_region(51, 0x2F50_0001);
        mgr.bind_region(52, 0x2F50_0002);
        let mut c = comp(1, Some((0, 0)));
        let r = detect_cell_change(&mut mgr, &mut c, 9, (1, 0));
        assert_eq!(r.leave.len(), 1);
        assert_eq!(r.leave[0].host, 51, "leave 记录接收方=旧格条目宿主");
        assert_eq!(r.enter.len(), 1);
        assert_eq!(r.enter[0].host, 52, "enter 记录接收方=新格条目宿主");
        assert_eq!(mgr.host_region(51), Some(0x2F50_0001));
        assert_eq!(mgr.host_region(52), Some(0x2F50_0002));
        // region=0＝空句柄面→未绑定；解绑同效。
        mgr.bind_region(51, 0);
        assert_eq!(mgr.host_region(51), None, "region=0 空目标");
        mgr.unbind_region(52);
        assert_eq!(mgr.host_region(52), None, "解绑");
    }

    #[test]
    fn relay_whitelist_and_route_dispatch() {
        let r_enter = DetectRecord {
            head_orp: RECORD_ORP,
            head_ucp: RECORD_UCP,
            tag: TAG_ENTER,
            comp: 9,
            host: 0x21,
        };
        assert_eq!(
            tag_filter_relay(&r_enter, true),
            RelayOutcome::Forwarded {
                tag: TAG_ENTER,
                target_bound: true
            }
        );
        let r_bad = DetectRecord {
            tag: 0xdead_beef,
            ..r_enter
        };
        assert_eq!(
            tag_filter_relay(&r_bad, true),
            RelayOutcome::NotWhitelisted(0xdead_beef)
        );
        assert_eq!(region_route(TAG_ENTER), Some(RegionEventKind::Enter));
        assert_eq!(region_route(TAG_LEAVE), Some(RegionEventKind::Leave));
        assert_eq!(region_route(0x6370_2661), None, "白名单成员≠路由臂");
        let c = comp(1, Some((0, 0)));
        let ev = region_dispatch(RegionEventKind::Enter, 0x77, &c, true).unwrap();
        assert_eq!(ev.attach_key, ATTACH_KEY_ENTER);
        assert_eq!(ev.source_unit, 7);
        assert_eq!(ev.region, 0x77);
        assert_eq!(RegionEventKind::Enter.script_key(), 0x80205);
        assert_eq!(RegionEventKind::Leave.script_key(), 0x80206);
        assert!(region_dispatch(RegionEventKind::Enter, 0x77, &c, false).is_none());
    }
}
