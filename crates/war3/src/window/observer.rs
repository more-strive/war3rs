//! 观察者子系统布局级产品化（`window::observer`，E-0133；零桥写码刀，
//! 纯消费在库证据 E-0115/E-0117①，接线契约 E-0101/E-0102/E-0104）。
//!
//! 证据链：`evidence/summaries/e0115-observer-layout.txt`（620 行指令级：
//! 槽5/派发/重排/释放/类别键族/插入体 0x6f056b10/单例 getter/池分配全录）
//! + `evidence/summaries/e0117-event-tail.txt`（聚合注册形态）
//! + `docs/evidence/e0115.md`/`e0117.md`/`e0133.md`。
//!
//! 结构（默认档纯契约模型；物理环链/侵入式池以语义模型承载，字段偏移
//! 钉死在 [`layout`]）：
//! - [`targets`]：新锚常量（VA/全局/类别键族）；复用 `pump::targets`
//!   既有 OBSERVER_* 锚；
//! - [`layout`]：包装件/真表/节点/handler/池字段偏移（事实①②⑤）；
//! - [`NodePool`]：节点池语义模型（空闲 LIFO/活跃计数）；
//! - [`Handlers`]：handler 对象 +4 引用计数（归零自删记录）；
//! - [`ObserverTable`]：真表模型（旗标/掩码/计数/桶；桶内注册序）；
//! - [`register_or_replace`]：槽2 插入体四路（事实③）；
//! - [`walk`]：派发体（事实④：回写先于回调/布尔或/消亡摘链/收尾门）；
//! - [`regrow_gate`]/[`ObserverTable::regrow`]：重排门与三步（事实⑥；
//!   rehash 体未解→节点挂起不重分布，显式未决）；
//! - [`lazy_get`]：宿主 +8 懒建单例（事实③前置）；
//! - [`category_key_family`]/[`aggregate_register`]：类别键族分流与聚合
//!   注册（事实⑦⑧）。
//!
//! **未证处不实现**（e0133.md 未决①②③已由 E-0141 零桥转录收口：
//! 插入收尾=inc word[+2]+jcc 重排、rehash=摘链重桶保序+消亡无条件回收、
//! 注销=双匹配软硬摘链+计数回绕减一、真表初值=0x400 打包——均已落模型）。
//! 剩余边界：`FUN_6f056d10` rehash 迭代器 init（遍历起点，模型以桶序
//! 承载）、`FUN_6f0566c0` 走查前置 helper 与走查域引用件、`FUN_6f056d60`
//! splice 体内部、handler 回调（槽3）逐句、运行期行为。

use std::collections::BTreeMap;
use std::collections::VecDeque;

use super::pump::GlueEvent;

/// 调用目标 VA/全局/常量锚（E-0115 摘要逐址；契约常量，不做 FFI）。
/// `pump::targets` 既有 OBSERVER_WALK/OBSERVER_REGROW/NODE_FREE 等锚
/// 不在此重复。
pub mod targets {
    // ---- 注册链（E-0115 事实③；摘要 §插入体/§单例 getter） ----
    /// 槽2 包装 `FUN_6f056af0`（`push 1; call FUN_6f0565e0; jmp 0x6f056b10`）。
    pub const SLOT2_WRAPPER: usize = 0x6F05_6AF0;
    /// 插入体 `0x6f056b10`（桶走查/替换去重/池分配/写序）。
    pub const SLOT2_INSERT_BODY: usize = 0x6F05_6B10;
    /// 真表懒建 getter `FUN_6f0565e0`（宿主 +8 空且 arg≠0 → 池建）。
    pub const TABLE_GETTER: usize = 0x6F05_65E0;
    /// 真表构造器 `FUN_6f055d30`（**体未转录**；初值未证→模型显式参数）。
    pub const TABLE_CTOR: usize = 0x6F05_5D30;
    /// 插入收尾 `FUN_6f0566b0`（ecx=真表；E-0141 定案：`inc word [真表+2]`
    /// + 条件跳重排 `FUN_6f055fd0`——插入路径亦触发重排检查）。
    pub const INSERT_TAIL_MAINT: usize = 0x6F05_66B0;
    /// 真表初值打包字 `mov [esi],0x400`（FUN_6f055d30：旗标 0/掩码 4/计数 0）。
    pub const TABLE_INIT_PACKED: u32 = 0x400;
    /// 注销收尾计数维护 `FUN_6f0562c0`（`add word [ecx+2], 0xffff` = u16
    /// 回绕减一；E-0141 定案）。
    pub const COUNT_DEC_HELPER: usize = 0x6F05_62C0;
    /// 注销续段 `0x6f056e20`（FUN_6f056e00 非空路尾跳目标；E-0141 转录）。
    pub const UNREGISTER_BODY: usize = 0x6F05_6E20;
    /// 派发走查前置 helper `FUN_6f0566c0`（走查域引用件供给；体未转录）。
    pub const WALK_PRE_HELPER: usize = 0x6F05_66C0;
    /// 哨兵拆链清理 `FUN_6f056d60`（派发收尾；体未转录）。
    pub const SENTINEL_SPLICE: usize = 0x6F05_6D60;
    /// 走查后 helper `FUN_6f0562d0`（体未转录）。
    pub const WALK_POST_HELPER: usize = 0x6F05_62D0;
    /// rehash 走查 `FUN_6f0567e0`（E-0141 定案：迭代器驱动逐节点摘链→
    /// 键&(新掩码−1) 重桶锚插保序；消亡节点无条件池回收——无旗标门）。
    pub const REHASH_WALK: usize = 0x6F05_67E0;

    // ---- 全局池（E-0115 事实⑤） ----
    /// 节点全局池单例（插入体/派发体同池）。
    pub const NODE_POOL: usize = 0x6FBB_8784;
    /// 真表池（懒建 getter 用）。
    pub const TABLE_POOL: usize = 0x6FBB_8770;
    /// 重排换桶尺寸类双池基（free；池结构体 0x14B 按尺寸类索引）。
    pub const REGROW_POOL_FREE: usize = 0x6FBB_8798;
    /// 重排换桶尺寸类双池基（alloc）。
    pub const REGROW_POOL_ALLOC: usize = 0x6FBB_87AC;
    /// 节点调试名串（池分配 arg2）。
    pub const DEBUG_NAME_NODE: usize = 0x6FB7_B5C0;
    /// 桶表调试名串（重排换桶 arg2）。
    pub const DEBUG_NAME_BUCKETS: usize = 0x6FB7_B5E0;
    /// 真表调试名串（懒建分配 arg2）。
    pub const DEBUG_NAME_TABLE: usize = 0x6FB7_B5A0;
    /// CControl 主 vtable（槽2=+8 → FUN_6f056af0 活档直读锚）。
    pub const CCONTROL_VTABLE: usize = 0x6F95_CBF4;

    // ---- 重排门（E-0115 事实⑤/事实⑥） ----
    /// 负载上限：每桶平均 4 节点（`cmp 计数, 掩码*4`）。
    pub const REGROW_LOAD_PER_BUCKET: u32 = 4;
    /// 掩码上限 0x40（达上限不再倍增；最大生效掩码 0x3f）。
    pub const REGROW_MASK_CEILING: u8 = 0x40;

    // ---- 类别键族（E-0115 事实④ + E-0117 事实①） ----
    /// 标准控件类别键（桶键=fire 事件键域）。
    pub const KEY_CONTROL: u32 = 0x4009_0064;
    /// 兄弟类别键 0x40090065（包装 `FUN_6f0bf100`，体未逐指）。
    pub const KEY_SIBLING_65: u32 = 0x4009_0065;
    pub const SIBLING_65_WRAPPER: usize = 0x6F0B_F100;
    /// 兄弟类别键 0x40090066（包装 `FUN_6f0bf250`）。
    pub const KEY_SIBLING_66: u32 = 0x4009_0066;
    pub const SIBLING_66_WRAPPER: usize = 0x6F0B_F250;
    /// 兄弟类别键 0x4009006a（包装 `FUN_6f0bf0c0`）。
    pub const KEY_SIBLING_6A: u32 = 0x4009_006A;
    pub const SIBLING_6A_WRAPPER: usize = 0x6F0B_F0C0;
    /// 类别键族分流体 `FUN_6f0bf020`。
    pub const FAMILY_ROUTER: usize = 0x6F0B_F020;
    /// 注销原语 `FUN_6f056e00`（前段：宿主 +8 真表空门；续段 0x6f056e20
    /// ——双匹配〔值=0 通配〕/旗标==0 硬摘链 vs ≠0 软标记，E-0141 定案）。
    pub const UNREGISTER_PRIMITIVE: usize = 0x6F05_6E00;
    /// 聚合注册三位点（E-0117 事实①：宿主自挂标准控件键桶）。
    pub const AGGREGATE_SITES: [usize; 3] = [0x6F0B_27A1, 0x6F0B_3853, 0x6F0B_393C];

    // ---- 布局偏移（E-0115 事实①②⑤） ----
    /// 包装件 +8 真表指针（空门：空则槽5 返 0）。
    pub const WRAPPER_REAL_TABLE: usize = 0x8;
    /// 真表 +0 旗标字节（==1：派发摘消亡节点；==0：插入摘消亡+收尾允许重排）。
    pub const TABLE_FLAG: usize = 0x0;
    /// 真表 +1 掩码字节（桶索引 = 键 & (掩码−1)，掩码=桶数）。
    pub const TABLE_MASK: usize = 0x1;
    /// 真表 +2 计数 u16（派发收尾快照对比；写方=FUN_6f0566b0 反推）。
    pub const TABLE_COUNT: usize = 0x2;
    /// 真表 +4 桶表指针。
    pub const TABLE_BUCKETS: usize = 0x4;
    /// 节点 +0 环链 next（分配态=环链；池回收态复用为空闲链域）。
    pub const NODE_NEXT: usize = 0x0;
    /// 节点 +4 键（桶键比对）。
    pub const NODE_KEY: usize = 0x4;
    /// 节点 +8 handler 引用件（空=消亡节点）。
    pub const NODE_HANDLER: usize = 0x8;
    /// 节点 +0xC 载荷号（命中时回写 event+8）。
    pub const NODE_VALUE: usize = 0xC;
    /// handler 对象 +4 引用计数（注册 ++ / 换出 -- 归零自删）。
    pub const HANDLER_REFCOUNT: usize = 0x4;
    /// 池 +0 对象尺寸。
    pub const POOL_OBJ_SIZE: usize = 0x0;
    /// 池 +4 块内节点数。
    pub const POOL_BLOCK_COUNT: usize = 0x4;
    /// 池 +8 活跃计数（分配 ++ / 释放 --）。
    pub const POOL_ACTIVE: usize = 0x8;
    /// 池 +0xC 分配块链尾。
    pub const POOL_BLOCK_TAIL: usize = 0xC;
    /// 池 +0x10 空闲链头（弹出分配/入栈释放，LIFO）。
    pub const POOL_FREE_HEAD: usize = 0x10;
}

pub use targets::{
    HANDLER_REFCOUNT, NODE_HANDLER, NODE_KEY, NODE_NEXT, NODE_VALUE, TABLE_BUCKETS, TABLE_COUNT,
    TABLE_FLAG, TABLE_MASK, WRAPPER_REAL_TABLE,
};

/// 观察者面调用/效果记录（断言面；E-0115 摘要逐址事件）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    /// 节点池分配 `FUN_6f04d150`（携带池 memset 标志实参语义：插入体=0）。
    NodeAlloc,
    /// 节点池释放 `FUN_6f04d1f0`。
    NodeFree,
    /// handler 引用计数 ++（`inc [handler+4]`）。
    HandlerInc(u32),
    /// handler 引用计数 --（归零自删时携带 true）。
    HandlerDec(u32, bool),
    /// 观察者回调（handler id，回调时读到的 event+8——回写先于回调）。
    HandlerCallback(u32, u32),
    /// 消亡节点摘链（插入体旗标==0 路 / 派发体旗标==1 路）。
    DetachDead,
    /// 未命中收尾 `FUN_6f0566b0`（计数维护反推，未决①）。
    InsertTailMaint,
    /// 派发收尾重排门通过（旗标==0 ∧ 快照<当前）。
    WalkTailGate,
    /// 注销收尾计数维护 `FUN_6f0562c0`（+0xffff 回绕减一）。
    UnregisterTailMaint,
    /// 重排三步执行（旧掩码→新掩码；rehash 未解→节点挂起）。
    Regrow(u8, u8),
}

/// 节点池语义模型（FUN_6f04d150/1f0；块分配器 0x6f120628=CRT 边界不
/// 模型化）。空闲链 LIFO（释放入栈头/分配弹头）；分配时节点 +0/+8 清零
/// 由插入体显式指令承担（0x6f056bef-f5），模型构造侧等义。
#[derive(Debug, Clone, Default)]
pub struct NodePool {
    /// 空闲链（栈顶=+0x10 空闲链头）。
    pub free: Vec<u32>,
    /// 活跃计数（池 +8）。
    pub active: u32,
    next_fresh: u32,
}

impl NodePool {
    /// 分配（FUN_6f04d150：空闲弹出/空则新块）：+8 计数 ++。
    pub fn alloc(&mut self) -> u32 {
        let id = match self.free.pop() {
            Some(id) => id,
            None => {
                let id = self.next_fresh;
                self.next_fresh += 1;
                id
            }
        };
        self.active += 1;
        id
    }

    /// 释放（FUN_6f04d1f0：入栈 `[node]=[+0x10]; [+8]--; [+0x10]=node`）。
    pub fn free(&mut self, id: u32) {
        self.free.push(id);
        self.active = self.active.saturating_sub(1);
    }
}

/// handler 对象 +4 引用计数模型（写序 inc/dec 对与归零自删）。
#[derive(Debug, Clone, Default)]
pub struct Handlers {
    /// 对象 id → +4 计数。
    pub counts: BTreeMap<u32, u32>,
    /// 归零自删记录（raw `mov eax,[ecx]; call [eax]`）。
    pub deleted: Vec<u32>,
}

impl Handlers {
    /// `inc [handler+4]`（arg3 非零时）。
    pub fn inc(&mut self, id: u32) {
        *self.counts.entry(id).or_insert(0) += 1;
    }

    /// `dec [handler+4]`；归零触发 vt[0] 自删（返回 true）。
    pub fn dec(&mut self, id: u32) -> bool {
        let Some(c) = self.counts.get_mut(&id) else {
            return false;
        };
        *c = c.saturating_sub(1);
        if *c == 0 {
            self.counts.remove(&id);
            self.deleted.push(id);
            true
        } else {
            false
        }
    }
}

/// 真表节点（池分配；+0 环链以桶内位置承载，+4/+8/+0xC 如布局）。
/// `pool_id` 承载池分配身份（摘链回收的 freelist 复用依据；原版为同一
/// 块内存的 +0 复用，值模型以 id 等义承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node {
    pub key: u32,
    pub value: u32,
    pub handler: Option<u32>,
    pub pool_id: u32,
}

/// 真表模型（char\* 视图：+0 旗标/+1 掩码/+2 计数 u16/+4 桶表）。
///
/// 桶内 `Vec` 以**注册序**承载派发遍历序（哨兵法推论：走查从锚 next 起、
/// 锚=最新注册最后访问）；插入体查找序（最新优先）以逆序扫描承载。
#[derive(Debug, Clone)]
pub struct ObserverTable {
    /// +0 旗标字节（==1：派发体摘消亡节点；==0：插入体摘消亡+收尾允许
    /// 重排；其他值两面均保留）。
    pub flag: u8,
    /// +1 掩码字节（=桶数）。
    pub mask: u8,
    /// +2 计数 u16（写方=FUN_6f0566b0 反推，未决①）。
    pub count: u16,
    /// +4 桶表（桶索引 = 键 & (掩码−1)）。
    pub buckets: Vec<Vec<Node>>,
    /// 重排挂起节点（历史遗留字段：E-0141 前 rehash 未解时的降级承载；
    /// 现 regrow 真重分布，此字段恒空——保留以兼容既有构造面）。
    pub parked: Vec<Node>,
    /// 调用/效果记录（断言面）。
    pub calls: Vec<Call>,
}

/// 真表初值（FUN_6f055d30 定案：`mov [esi],0x400`——旗标 0/掩码 4/
/// 计数 0 打包；显式参数保留以覆盖非默认测试场景）。
#[derive(Debug, Clone, Copy)]
pub struct TableInit {
    pub flag: u8,
    pub mask: u8,
    pub count: u16,
}

impl TableInit {
    /// FUN_6f055d30 定案初值（0x400 逐字段解包）。
    pub const DEFAULT: TableInit = TableInit {
        flag: 0,
        mask: 4,
        count: 0,
    };
}

impl ObserverTable {
    /// 按显式初值构造（桶数=mask）。
    pub fn new(init: TableInit) -> Self {
        ObserverTable {
            flag: init.flag,
            mask: init.mask,
            count: init.count,
            buckets: vec![Vec::new(); init.mask as usize],
            parked: Vec::new(),
            calls: Vec::new(),
        }
    }

    /// 桶索引（`movzx edx,byte[+1]; dec edx; and edx,键`——mask=0 时
    /// 32 位 dec 回绕 0xFFFFFFFF，与 raw 同形）。
    pub fn bucket_index(&self, key: u32) -> usize {
        (key & (self.mask as u32).wrapping_sub(1)) as usize
    }
}

/// 注册结果（插入体四路）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterOutcome {
    /// 未命中：池分配+环插入+写序+收尾（FUN_6f0566b0）。
    Inserted,
    /// 同键异 handler：在位替换（节点不移动）。
    Replaced { old_handler: u32 },
    /// 同键同 handler：去重（载荷号照写；无新节点、无收尾）。
    DedupUpdated,
}

/// 槽2 注册插入体（0x6f056b10 三参：arg1 键/arg2 载荷号/arg3 handler；
/// E-0101 `control.slot2(0x40090064,号,屏)` 三参逐位对合）。
///
/// 四路（事实③）：同键同 handler 去重（载荷照写+inc/dec 对）→ 同键异
/// handler 在位替换 → 未命中池分配+环插入（新节点成为桶锚）+写序+收尾
/// 计数维护；走查中消亡节点在**旗标==0** 时顺手摘链+池回收（与派发体
/// 旗标==1 相反）。
pub fn register_or_replace(
    table: &mut ObserverTable,
    pool: &mut NodePool,
    handlers: &mut Handlers,
    key: u32,
    value: u32,
    handler: Option<u32>,
) -> RegisterOutcome {
    let idx = table.bucket_index(key);
    // 插入体走查：从锚（最新注册）起沿环一圈——逆序扫描承载；消亡节点
    // 顺手摘链（旗标==0）。
    let mut detach: Vec<u32> = Vec::new(); // 待回收 pool_id（借用期外释放）
    let mut outcome = None;
    {
        let bucket = &mut table.buckets[idx];
        let mut i = bucket.len();
        while i > 0 {
            i -= 1;
            let node = bucket[i];
            match node.handler {
                None => {
                    // 消亡节点：旗标==0 摘链+池回收（0x6f056b5c-ba9）；
                    // 旗标≠0 保留跳过（goto 0x6f056bc4）。
                    if table.flag == 0 {
                        table.calls.push(Call::DetachDead);
                        bucket.remove(i);
                        detach.push(node.pool_id);
                        table.calls.push(Call::NodeFree);
                    }
                }
                Some(h) if handler == Some(h) && node.key == key => {
                    // 同键同 handler（0x6f056bc0 je）：去重——载荷照写+inc/dec 对
                    //（同对象净零；原计数 0 时 inc→dec→0 触发自删，如实承载）。
                    bucket[i].value = value;
                    handlers.inc(h);
                    table.calls.push(Call::HandlerInc(h));
                    let deleted = handlers.dec(h);
                    table.calls.push(Call::HandlerDec(h, deleted));
                    outcome = Some(RegisterOutcome::DedupUpdated);
                    break;
                }
                Some(_) if node.key == key => {
                    // 同键异 handler（[ebp-8]=1 找到标记）：在位替换，落到写序。
                    outcome = Some(RegisterOutcome::Replaced {
                        old_handler: node.handler.unwrap_or(0),
                    });
                    break;
                }
                Some(_) => {
                    // 键不匹配：继续走查。
                }
            }
        }
    }
    for id in detach {
        pool.free(id); // FUN_6f04d1f0（池 0x6fbb8784）
    }
    match outcome {
        // 走查环内只会产生去重/替换两路；Inserted 由未命中路收尾生成。
        Some(RegisterOutcome::Inserted) => unreachable!("walk loop never yields Inserted"),
        Some(RegisterOutcome::DedupUpdated) => RegisterOutcome::DedupUpdated,
        Some(RegisterOutcome::Replaced { old_handler }) => {
            let node = &mut table.buckets[idx].last_mut().unwrap();
            let events = write_sequence(handlers, node, key, value, handler);
            table.calls.extend(events);
            RegisterOutcome::Replaced { old_handler }
        }
        None => {
            // 未命中：池分配（池 0x6fbb8784、memset 标志 0+显式清 +0/+8）
            // → 环插入（新节点=锚）→ 写序 → 收尾 FUN_6f0566b0。
            let pool_id = pool.alloc();
            table.calls.push(Call::NodeAlloc);
            let mut node = Node {
                key: 0,
                value: 0,
                handler: None, // [edi]=0,[edi+8]=0（0x6f056bef-f5）
                pool_id,
            };
            let events = write_sequence(handlers, &mut node, key, value, handler);
            table.calls.extend(events);
            table.buckets[idx].push(node);
            table.count = table.count.saturating_add(1); // FUN_6f0566b0：inc word[真表+2]（E-0141 逐指）
            table.calls.push(Call::InsertTailMaint);
            table.regrow(pool); // FUN_6f0566b0 尾 jcc FUN_6f055fd0：插入路径重排检查（重排体自判门）
            RegisterOutcome::Inserted
        }
    }
}

/// 插入体写序（0x6f056c18-42）：`+4=键` → `+0xC=载荷号` → arg3 非零
/// `inc [handler+4]` → 旧 handler 非零 `dec` 归零自删 → `+8=arg3`。
/// 返回调用/效果事件（由调用方入记录）。
fn write_sequence(
    handlers: &mut Handlers,
    node: &mut Node,
    key: u32,
    value: u32,
    handler: Option<u32>,
) -> Vec<Call> {
    let mut events = Vec::with_capacity(2);
    node.key = key;
    node.value = value;
    if let Some(h) = handler {
        handlers.inc(h);
        events.push(Call::HandlerInc(h));
    }
    if let Some(old) = node.handler {
        let deleted = handlers.dec(old);
        events.push(Call::HandlerDec(old, deleted));
    }
    node.handler = handler;
    events
}

/// 派发回调脚本步（`HandlerOutcome` 同 E-0104 模型语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkOutcome {
    /// 仅返回值。
    Done(bool),
    /// 回调期间重入注册（真表计数 +1——FUN_6f0566b0 效果的测试侧注入；
    /// 真实重入走 [`register_or_replace`]）后返回。
    Reenter(bool),
}

/// 观察者哈希派发（`FUN_6f056340(key, event)`，ecx=真表；事实④）。
///
/// - 快照 `[ebp-0x20]=word[真表+2]`；
/// - 哨兵法遍历=**注册序**（走查从锚 next 起、锚最后访问）；
/// - 命中：`event+8=节点+0xC`（回写**先于**回调）→ `handler vt+0xC(event)`
///   → 返回值布尔或累积（`cmovne`，任一非 0 → 1），遍历不中断；
/// - 消亡节点（handler==0）：旗标==1 摘链+池回收；旗标≠1 跳过；
/// - 收尾：旗标==0 ∧ 快照<当前计数 → 重排（内层门 [`regrow_gate`]）。
pub fn walk(
    table: &mut ObserverTable,
    pool: &mut NodePool,
    key: u32,
    ev: &mut GlueEvent,
    script: &mut VecDeque<WalkOutcome>,
) -> bool {
    let snapshot = table.count;
    let idx = table.bucket_index(key);
    let mut any = false;
    let mut detach: Vec<u32> = Vec::new();
    let mut i = 0;
    while i < table.buckets[idx].len() {
        let node = table.buckets[idx][i];
        match node.handler {
            None => {
                if table.flag == 1 {
                    // 0x6f0563ef-43c：摘链（前驱接后继）+池回收。
                    table.calls.push(Call::DetachDead);
                    table.buckets[idx].remove(i);
                    detach.push(node.pool_id);
                    table.calls.push(Call::NodeFree);
                    continue; // 已移除，不前进
                }
                // 旗标≠1：保留跳过（goto LAB_6f05646a）。
            }
            Some(h) if node.key == key => {
                // 0x6f056446-54：回写先于回调。
                ev.key = node.value;
                let seen = ev.key;
                table.calls.push(Call::HandlerCallback(h, seen));
                let outcome = script.pop_front().unwrap_or(WalkOutcome::Done(false));
                let ret = match outcome {
                    WalkOutcome::Done(ret) => ret,
                    WalkOutcome::Reenter(ret) => {
                        table.count = table.count.saturating_add(1);
                        ret
                    }
                };
                any |= ret;
            }
            Some(_) => {
                // 键不匹配：跳过。
            }
        }
        i += 1;
    }
    for id in detach {
        pool.free(id); // FUN_6f04d1f0（池 0x6fbb8784）
    }
    // 收尾门（0x6f0564a3-b3）：旗标==0 ∧ 快照<当前 → FUN_6f055fd0。
    if table.flag == 0 && snapshot < table.count {
        table.calls.push(Call::WalkTailGate);
        table.regrow(pool);
    }
    any
}

/// 重排门（FUN_6f055fd0 内层门，两处跳出 0x6f056007/0f 的非跳出合取）：
/// 触发 = 计数 ≥ 掩码×4 ∧ 掩码 < 0x40（负载上限 4/桶、掩码上限 0x3f）。
pub fn regrow_gate(count: u16, mask: u8) -> bool {
    (count as u32) >= (mask as u32) * targets::REGROW_LOAD_PER_BUCKET
        && mask < targets::REGROW_MASK_CEILING
}

impl ObserverTable {
    /// 重排三步（FUN_6f055fd0 门内）：释放旧桶表（free 池）→ 分配新桶表
    /// （alloc 池、memset=1）→ 掩码倍增（`add bl,bl`）→ rehash 走查
    /// `FUN_6f0567e0`（E-0141 定案：迭代器驱动逐节点摘链 → 键&(新掩码−1)
    /// 重桶锚插**保注册序**；消亡节点〔handler==0〕无条件池回收——无旗标门）。
    ///
    /// 遍历起点=FUN_6f056d10 迭代器 init 未转录：模型以桶序（0..n）承载，
    /// 对单新桶内节点次序的影响仅在跨旧桶合并时（边界记录于 e0141.md）。
    pub fn regrow(&mut self, pool: &mut NodePool) {
        if !regrow_gate(self.count, self.mask) {
            return;
        }
        let old_mask = self.mask;
        let all: Vec<Node> = self.buckets.drain(..).flatten().collect(); // 旧桶表释放（FUN_6f04d1f0）
        self.mask = self.mask.wrapping_mul(2); // add bl,bl（门内 mask<0x40 → ≤0x7e）
        self.buckets = vec![Vec::new(); self.mask as usize]; // 新桶表（FUN_6f04d150 memset=1）
        let mut freed = Vec::new();
        for node in all {
            match node.handler {
                None => {
                    // rehash 消亡路（0x6f056810-830）：无条件回收（无旗标门）
                    freed.push(node.pool_id);
                    self.calls.push(Call::NodeFree);
                }
                Some(_) => {
                    // 重桶锚插（0x6f05683a-85b）：键&(新掩码−1)
                    let idx = (node.key & (self.mask as u32).wrapping_sub(1)) as usize;
                    self.buckets[idx].push(node);
                }
            }
        }
        for id in freed {
            pool.free(id); // FUN_6f04d1f0（池 0x6fbb8784）
        }
        self.calls.push(Call::Regrow(old_mask, self.mask));
    }
}

/// 宿主 +8 真表懒建（FUN_6f0565e0(this, arg)：宿主槽空且 arg≠0 → 真表池
/// 0x6fbb8770 分配 + FUN_6f055d30 构造（初值显式给定）→ 挂宿主 +8；
/// 否则直取。arg=0 且空 → 返 None 不建）。
#[derive(Debug, Clone, Default)]
pub struct ObserverHost {
    /// 宿主 +8（真表指针域；None=空）。
    pub table: Option<ObserverTable>,
}

/// 懒建 getter 形状（`push 1` 调用面=恒建；arg=0 形用于空探）。
pub fn lazy_get(
    host: &mut ObserverHost,
    create: bool,
    init: TableInit,
) -> Option<&mut ObserverTable> {
    if host.table.is_none() && create {
        host.table = Some(ObserverTable::new(init));
    }
    host.table.as_mut()
}

/// 注销原语（`FUN_6f056e00` 前段宿主 +8 真表空门 → 续段 `0x6f056e20`；
/// E-0141 定案）。
///
/// 哨兵走查双匹配：`node.key == key` ∧（`value == 0` **通配** ∨
/// `value == node.handler`——0x6f056ed6-eed）；命中单节点即停：
/// - **旗标==0**（硬摘链，0x6f056f2c-66f）：handler 引用计数 dec（归零
///   自删）→ 摘链（FUN_6f056d60 splice）→ 池回收；
/// - **旗标≠0**（软标记，0x6f056f71-98f）：handler 引用计数 dec → 节点
///   +8 置空（`mov [ebx],0`）成为消亡节点——物理节点保留，待后续插入/
///   派发体摘链回收。
///
/// 走查中消亡节点在旗标==0 时顺手摘链+回收（同插入体）；收尾命中时调
/// `FUN_6f0562c0` 计数回绕减一。返回是否命中。
pub fn unregister(
    table: &mut ObserverTable,
    pool: &mut NodePool,
    handlers: &mut Handlers,
    key: u32,
    value: u32,
) -> bool {
    let idx = table.bucket_index(key);
    let mut freed: Vec<u32> = Vec::new();
    let mut hit = false;
    let mut i = 0;
    while i < table.buckets[idx].len() {
        let node = table.buckets[idx][i];
        match node.handler {
            None => {
                // 消亡节点：旗标==0 顺手摘链+回收（0x6f056e7a-c9，同插入体）
                if table.flag == 0 {
                    table.calls.push(Call::DetachDead);
                    table.buckets[idx].remove(i);
                    freed.push(node.pool_id);
                    table.calls.push(Call::NodeFree);
                    continue;
                }
                i += 1; // 旗标≠0 保留
            }
            Some(h) => {
                let matched = node.key == key && (value == 0 || value == h);
                if matched {
                    hit = true;
                    let deleted = handlers.dec(h); // 两路共通 dec（0x6f056f4c/771）
                    table.calls.push(Call::HandlerDec(h, deleted));
                    if table.flag == 0 {
                        // 硬摘链+池回收
                        table.buckets[idx].remove(i);
                        freed.push(node.pool_id);
                        table.calls.push(Call::NodeFree);
                    } else {
                        // 软标记：+8 置空成消亡节点（0x6f056f85）
                        table.buckets[idx][i].handler = None;
                    }
                    break; // 单一匹配即停（[ebp-0x10]=1 退出路）
                }
                i += 1;
            }
        }
    }
    for id in freed {
        pool.free(id);
    }
    if hit {
        // FUN_6f0562c0：add word[真表+2], 0xffff（u16 回绕减一）
        table.count = table.count.wrapping_sub(1);
        table.calls.push(Call::UnregisterTailMaint);
    }
    hit
}

/// 类别键族分流（`FUN_6f0bf020(this,arg1,arg2,arg3)`，事实⑦）：
/// arg2∧arg3 全非零 → 槽2 注册展开 `slot2(0x40090064, arg1, arg2)`；
/// 任一为零 → 注销原语 `FUN_6f056e00(0x40090064, arg2)`（体未转录→
/// 调用形状记录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilyAction {
    /// `vt[2](0x40090064, arg1, arg2)`（CControl 主 vt +8=FUN_6f056af0）。
    Register { key: u32, value: u32, handler: u32 },
    /// `FUN_6f056e00(0x40090064, arg2)`（注销原语——E-0141 定案，模型见
    /// [`unregister`]：双匹配/通配/软硬摘链）。
    Unregister { key: u32, value: u32 },
}

pub fn category_key_family(arg1: u32, arg2: Option<u32>, arg3: bool) -> FamilyAction {
    match (arg2, arg3) {
        (Some(handler), true) => FamilyAction::Register {
            key: targets::KEY_CONTROL,
            value: arg1,
            handler,
        },
        _ => FamilyAction::Unregister {
            key: targets::KEY_CONTROL,
            value: arg2.unwrap_or(0),
        },
    }
}

/// 聚合注册形态（E-0117 事实①：`FUN_6f0bf020(宿主,0x40090064,宿主,1)`
/// 三位点）——载荷号=键（非屏分发型的事件号），fire 时 event+8 覆写为
/// 0x40090064，宿主槽3 按事件其余字段（+0x14/+0x24/+0x28）分支。
pub fn aggregate_register(host: u32) -> FamilyAction {
    category_key_family(targets::KEY_CONTROL, Some(host), true)
}
