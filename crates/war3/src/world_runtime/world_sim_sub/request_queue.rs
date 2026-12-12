//! (l) 队内容注册面→执行域接线（E-0231 增补（WSIM-EV8 R239）§WS27＋增补
//! （WSIM-EV8B R240）增量消费；对局台账 R241 WSIM-W6 纯消费写码窗
//! 2026-12-11；R243 WSIM-W7 纯消费写码窗 2026-12-12 增补 WS29（WSIM-EV9
//! R242）臂内九件体级登记面——零 REA job、零新 E-ID、零 War3.exe 启动/
//! attach、零运行期探针、零视觉判读）。
//!
//! # 证据契约
//!
//! 权威面＝`docs/evidence/e0231.md`「增补（WSIM-EV8·R239）」§WS27（fire 三门
//! ＋堆级注册面封闭＋prov 条目类定谳＋回注闭环＋落码闭合判定）＋「增补
//! （WSIM-EV8B·R240）」（缺口1 九生产方收口／缺口2 孤儿体收口／判定升级）；
//! 期望值源＝`evidence/summaries/e0231-ev8-static.txt`（sha256 `a9178033…a5012`，
//! 56/56）＋`evidence/summaries/e0231-ev8b-static.txt`（sha256 `d6b6ae06…5e97`，
//! 82/82，双跑同哈希）＋raw 四件 `evidence/raw/out-2026121113{1253-ws16p…/
//! 1258-ws16q…/1655-ws16r…/2553-ws16s…}.json` sha256 直钉；探针
//! `probe_e0231ev8_static.py`／`probe_e0231ev8b_static.py`。
//!
//! # R239→R240 判定升级与本刀落码边界
//!
//! R239「落码闭合判定＝不闭合（缺口1 prov 九生产方＋缺口2 0x6f036490 归下一
//! 取证窗）」→ R240 两缺口全收口＝「任务②『队内容注册面→执行域』接线＝
//! **机制层静态闭合可达**；余留＝命名面非机制面，不阻塞消费写码窗落码」。
//! 本模块承载机制层闭合项：**条目/池槽布局**（条目字段＝
//! [`crate::world_runtime::motion_dispatch`] E-0250 事实W 单源 const join，零
//! 复制）＋**三族 fire 门站表**（族号=WS10/WS12 全景同序；shell/walker/
//! 弹环/车道槽= [`WS3_FIRE_CHAIN`]/[`WS12_LANE_BODIES`]/[`WS10_QUEUE_WALK_HOSTS`]
//! 单源，测试锁 join）＋**fire 门三旗决策与池 free 尾段行为核**（68B asm
//! 机械转录）＋**prov 九生产方注册形表与阈值分裂门**（R240）＋**prov 排队
//! 体/插入原语/池模板站面**（R239）＋**孤儿体登记**。
//!
//! 不承载（沿留）：静态道/键语义名（命名面——R240 判定明示不阻塞；三键
//! LE 值序读法勘正见 [`PROV_PRODUCER_FORMS`] 注）；`FUN_6f11eb30` param_1
//! 对象身份／int 写原语孪生 `0x6f039940` 与 d6xx 新站 `FUN_6f10d670` 体／
//! 三臂共有旁站对 `0x6f10ac50`/`0x6f10ae60` 体／`FUN_6f10dc00`/`FUN_6f10dff0`
//! （R242 沿留新面＝登记不取证归下一取证窗）；AI 域 `0x6f043670`（WS29 ⑧
//! 已定谳同族孪生关系，见 [`FN_INSERT_WRAPPER_F1_ORPHAN`] 注，本体仍沿留）；
//! tick 路钩接（`tick_consumers` 域外＝既有 `tick_exec`/`world_events` 接线
//! 位，本刀文件域不含）；运行期生产方（供给面显式——同
//! [`super::async_idle`] 口径）。

use crate::world_runtime::motion_dispatch;

// ── 条目/池槽布局（E-0250 事实W 单源 join＋R239 队列头槽形新面） ──

/// 条目 due 键槽（＝[`motion_dispatch::ENTRY_OFF_DUE`] join；首入堆包装/
/// 重插臂写站）。
pub const CSI_REQUEST_SLOT_DUE: u32 = motion_dispatch::ENTRY_OFF_DUE;
/// 条目队列回指针槽（＝[`motion_dispatch::ENTRY_OFF_QUEUE`] join；fire 门
/// 重插臂 `MOV ECX,[entry+0xc]` 与出队尾段 `MOV EDX,[entry+0xc]` 同读）。
pub const CSI_REQUEST_SLOT_QUEUE: u32 = motion_dispatch::ENTRY_OFF_QUEUE;
/// 条目旗槽（＝[`motion_dispatch::ENTRY_OFF_FLAGS`] join）。
pub const CSI_REQUEST_SLOT_FLAGS: u32 = motion_dispatch::ENTRY_OFF_FLAGS;
/// 条目对象槽（＝[`motion_dispatch::ENTRY_OFF_COMP`] 同偏位；prov 域装填站
/// ＝[`PROV_OBJECT_SLOT_FILL_STATIONS`]，族1/2/3 三门同读 `MOV ECX,[entry+0x18]`）。
pub const CSI_REQUEST_SLOT_OBJECT: u32 = motion_dispatch::ENTRY_OFF_COMP;
/// 周期旗（＝[`motion_dispatch::ENTRY_FLAG_PERIODIC`] join；prov 排队体
/// `[prov+0x4e]` bit0→置位＝fire 门续订第一旗对接，R239 四要素）。
pub const ENTRY_FLAG_PERIODIC: u32 = motion_dispatch::ENTRY_FLAG_PERIODIC;
/// 撤旗/派发抑制位（＝[`motion_dispatch::ENTRY_FLAG_SUPPRESS`] join；
/// prov 排队体旧条目撤旗写方同位）。
pub const ENTRY_FLAG_SUPPRESS: u32 = motion_dispatch::ENTRY_FLAG_SUPPRESS;
/// 入堆旗（＝[`motion_dispatch::ENTRY_FLAG_IN_HEAP`] join；首入堆包装/
/// 重插臂 `(flags&0xfffeffff)|0x20000` 置位）。
pub const ENTRY_FLAG_IN_HEAP: u32 = motion_dispatch::ENTRY_FLAG_IN_HEAP;
/// `word [entry+0x12]`＝旗 dword 高半（算术位形：0x12=0x10+2——fire 门
/// `MOVZX word [+0x12]` 取反判与 `SHR 0x10` 后取反判同指 bit16；位位 join
/// [`ENTRY_FLAG_SUPPRESS`]，旗在 fire 门处语义名＝R239/R240 沿留不猜）。
pub const FIRE_GATE_WORD_GATE_OFFSET: u32 = motion_dispatch::ENTRY_OFF_FLAGS + 2;
/// 池/队列头 free 链头槽（R239 WS27 新面：出队尾段 `[queue+0x38]` 头插）。
pub const CSI_REQUEST_POOL_FREE_HEAD_SLOT: u32 = 0x38;
/// 池/队列在用计数槽（出队尾段 `[queue+0x3c]`−−）。
pub const CSI_REQUEST_POOL_INUSE_COUNT_SLOT: u32 = 0x3c;
/// 池分配器上下文槽（prov 池 `+0x24`——R239 FUN_6f10aa60 asm）。
pub const CSI_REQUEST_POOL_ALLOC_CTX_SLOT: u32 = 0x24;
/// 池节点头域字节数（节点基=条目−4——4B 空闲链头域，E-0115 对合）。
pub const CSI_REQUEST_NODE_HEADER_BYTES: u32 = 4;

// ── 三族 fire 门站表（族号=WS10/WS12 全景同序；R239 WS27 callers 封闭） ──

/// 单族 fire 门侧站面（走查壳/walker/弹环/车道槽＝tick_consumers·tick_exec
/// 单源 [`WS3_FIRE_CHAIN`]/[`WS12_LANE_BODIES`]/[`WS10_QUEUE_WALK_HOSTS`]，
/// 本表不复制——测试锁 join）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FireGateFamily {
    /// fire 门体（68B；弹环 callers 恰 1＝本族弹环——执行域入口无旁路）。
    pub fire_gate: u32,
    /// 派发 vt 偏移（族1=槽3=`0x0c`／族2/3=槽18=`0x48`；对象槽
    /// [`CSI_REQUEST_SLOT_OBJECT`]，栈参=条目）。
    pub vt_dispatch_offset: u32,
    /// 本族弹环（fire 门唯一 caller；ws16q callees 双联＝弹环→pop core＋
    /// fire 门）。
    pub pop_loop: u32,
    /// 本族堆弹核（弹环 callees 双联另站；族2＝[`super::async_idle::FN_POP_CORE`]
    /// 同址 join）。
    pub pop_core: u32,
    /// 重插臂（fire 门续订支目标；callers=[对应 fire 门] 独占回注；族2/3＝
    /// [`super::async_idle::FN_REARM_F2`]/[`FN_REARM_F3`] 同址 join）。
    pub reinsert_arm: u32,
    /// sift-up 入堆核（首入包装/重插臂/插入原语三 caller——R239 堆级注册面
    /// 封闭；族2/3＝[`super::async_idle::FN_SIFT_UP_F2`]/[`FN_SIFT_UP_F3`]
    /// 同址 join）。
    pub sift_up_core: u32,
}

/// 三族 fire 门站表（族1=Agile/Timer trigger 域／族2=Relation·prov 域／
/// 族3=Behavior·comp 域；族4 无 (l) 伴队、fire=0x6f0371e0 直调分发器＝
/// [`WS3_FIRE_CHAIN`] 行 4 单源）。
pub const FIRE_GATE_FAMILIES: [FireGateFamily; 3] = [
    FireGateFamily {
        fire_gate: 0x6f03_70f0, // =tick_exec::va::FN_FAMILY1_FIRE join（测试锁）
        vt_dispatch_offset: 0x0c,
        pop_loop: 0x6f03_5100,
        pop_core: 0x6f03_1fc0,
        reinsert_arm: 0x6f03_6450,
        sift_up_core: 0x6f03_2650,
    },
    FireGateFamily {
        fire_gate: 0x6f03_7190,
        vt_dispatch_offset: 0x48,
        pop_loop: 0x6f03_51a0,
        pop_core: 0x6f03_21e0,
        reinsert_arm: 0x6f03_6530,
        sift_up_core: 0x6f03_27b0,
    },
    FireGateFamily {
        fire_gate: 0x6f03_7140,
        vt_dispatch_offset: 0x48,
        pop_loop: 0x6f03_5150,
        pop_core: 0x6f03_20d0,
        reinsert_arm: 0x6f03_64c0,
        sift_up_core: 0x6f03_2700,
    },
];

// ── fire 门三旗决策＋池 free 尾段（68B asm 机械转录行为核） ──

/// fire 门一步结局（三旗续订门逐位；出队/回注二歧）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireGateOutcome {
    /// 未过前门（弹出时撤旗 bit16 已置）＝不派发，直接出队。
    SuppressedDequeue,
    /// 派发后非周期（bit0==0）＝出队（池 free 回插尾段）。
    DispatchedDequeue,
    /// 派发回调置位撤旗（复门 `SHR 0x10` 取反判失败）＝出队。
    DispatchedCallbackSuppressedDequeue,
    /// 派发后周期 ∧ 未撤旗＝重插臂回注（[`FireGateFamily::reinsert_arm`]）。
    DispatchedRearm,
}

/// fire 门三旗决策（FUN_6f037140 asm 逐位机械转录；族1/2/3 同构——仅派发
/// vt 偏移随族异，旗位面同形）：前门 `MOVZX word[+0x12];NOT;TEST AL,1`
/// （撤旗已置→不派发即出队）→vt 派发→`TEST AL,1`（周期）→`SHR 0x10;NOT;
/// TEST AL,1` 复门（派发回调可能置旗）→全过走重插臂，任一败落出队尾段。
///
/// `flags_at_pop`＝弹出时 `[entry+0x10]` 读数；`flags_after_dispatch`＝派发
/// 回调返回后的重读数（asm `MOV EAX,[ESI+0x10]` 第二次装载；无自改时传同值）。
pub fn fire_gate_decision(flags_at_pop: u32, flags_after_dispatch: u32) -> FireGateOutcome {
    if flags_at_pop & ENTRY_FLAG_SUPPRESS != 0 {
        return FireGateOutcome::SuppressedDequeue;
    }
    if flags_after_dispatch & ENTRY_FLAG_PERIODIC == 0 {
        return FireGateOutcome::DispatchedDequeue;
    }
    if flags_after_dispatch & ENTRY_FLAG_SUPPRESS != 0 {
        return FireGateOutcome::DispatchedCallbackSuppressedDequeue;
    }
    FireGateOutcome::DispatchedRearm
}

/// 出队=池 free 回插尾段视图（`[queue+0x38]` 头／`[queue+0x3c]` 计数读数）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueuePoolView {
    pub free_head: u32,
    pub inuse_count: u32,
}

/// 出队尾段结果（asm `LEA ECX,[ESI-0x4]`→`MOV [ECX],旧头`→`DEC [EDX+0x3c]`
/// →`MOV [EDX+0x38],ECX` 四站机械转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoolFreeTailResult {
    /// 节点基址（条目−[`CSI_REQUEST_NODE_HEADER_BYTES`]）。
    pub node_addr: u32,
    /// 写入节点 `[node]` 的旧 free 头值。
    pub stored_old_head: u32,
    /// 尾段后 `[queue+0x38]` 新头＝节点。
    pub new_free_head: u32,
    /// 尾段后 `[queue+0x3c]` 在用计数（−1；u32 回绕域同引擎 `DEC`）。
    pub new_inuse_count: u32,
}

/// 出队=池 free 回插尾段（68B asm 出队支机械转录；族1/2/3 同构）。
pub fn dequeue_pool_free_tail(queue: QueuePoolView, entry_addr: u32) -> PoolFreeTailResult {
    let node_addr = entry_addr.wrapping_sub(CSI_REQUEST_NODE_HEADER_BYTES);
    PoolFreeTailResult {
        node_addr,
        stored_old_head: queue.free_head,
        new_free_head: node_addr,
        new_inuse_count: queue.inuse_count.wrapping_sub(1),
    }
}

// ── 首入堆包装（R239：写 due 键＋旗形 0x20000＋sift-up；callers 双空） ──

/// 首入堆包装旗形掩码（`flags=(flags&0xfffeffff)|0x20000`：bit16 清＝撤旗清
/// ＋bit17 置＝入堆旗——R239/R240 两体同形）。
pub const INSERT_FLAGS_CLEAR_MASK: u32 = 0xfffe_ffff;
/// 首入堆包装置位旗（bit17＝[`ENTRY_FLAG_IN_HEAP`]）。
pub const INSERT_FLAGS_SET: u32 = 0x2_0000;

/// 族2 首入堆包装（FUN_6f036570；callers 双空＝间接进站——R239）。
pub const FN_INSERT_WRAPPER_F2: u32 = 0x6f03_6570;
/// 族3 首入堆包装（FUN_6f036500；callers 双空——R239）。
pub const FN_INSERT_WRAPPER_F3: u32 = 0x6f03_6500;
/// 族1 首入堆包装孤儿孪生体（FUN_6f036490；43B `[0x6f036490,0x6f0364ba)`——
/// **R240 缺口2 收口**：`[p+4]=*param_2` 显式 due 键写＋旗形 bit16 清/bit17
/// 置＋族1 sift-up＝族1 重插臂显式 due 孪生体；**callers=[]＝零直接引用站**
/// （孤儿形，`region_pool_inner::POOL_TAKE_SIMPLE_ORPHAN` 同款判据）。
///
/// **WS29 ⑧ 孤儿关系定谳（R242；R243 落注）＝同族孪生对、非同体**：AI 域
/// `FUN_6f043670`（127B）＝族1 堆首入包装体——`CSiRequest<CAgentTimer,K>`
/// 池标签（`s___AV__CSiRequest_VCAgentTimer__K_6fb7a8e0`）＝**池模板谱系+1
/// 第四族**（已知三族＝CProximityMap/CPrRelation/CPrBehavior）＋条目装填
/// `{+4=due,*param_4/+0x10=0x20000 旗/+0x18=param_1}`→族1 sift-up；callers
/// 恰 5=[0x6f042fc0,0x6f0430d0(StartCore),0x6f043260(排余段),0x6f0432c0,
/// 0x6f043b70(OnExpire)]＝e0330 G2 join（三站在档＋两新站）。本体
/// `FUN_6f036490`＝**显式 due 重插变体（零直接引用＝遗留构建变体候选第三
/// 实例**，与 WS27 三族重插臂平行＝族1 第四 sift-up 消费站但无生产方挂接；
/// `region_pool_inner::POOL_TAKE_SIMPLE` 判读同款）。两体本体级沿留。
pub const FN_INSERT_WRAPPER_F1_ORPHAN: u32 = 0x6f03_6490;
/// 孤儿孪生体体长（43B；R240 ws16s [2] info）。
pub const INSERT_WRAPPER_F1_ORPHAN_SIZE: u32 = 43;

// ── prov 域（族2）条目注册面：排队体／插入原语／池模板（R239 定谳） ──

/// prov 排队体（FUN_6f109e40；R239 四要素：旧条目 `[prov+0x1c]`→
/// `[旧+0x10]|=0x10000` 撤旗＋选域 [`FN_PROV_ENQUEUE_SELECT`]＋`[域+0x50]++`
/// 序号＋eps 钳 [`PROV_ENQUEUE_EPS_CELL`]＋`[prov+0x4e]` bit0→
/// `[entry+0x10]|=1` 周期旗置位＝fire 门续订第一旗对接）。
pub const FN_PROV_ENQUEUE: u32 = 0x6f10_9e40;
/// prov 排队体选域体（FUN_6f108da0；`test [attr+0x14],0x80000000` 桶位形
/// ——camstate tween_registry 同址位形转录 join）。
pub const FN_PROV_ENQUEUE_SELECT: u32 = 0x6f10_8da0;
/// prov 排队体 eps 钳 cell（DAT_6fb59394）。
pub const PROV_ENQUEUE_EPS_CELL: u32 = 0x6fb5_9394;
/// prov 宿主周期旗槽（`[prov+0x4e]` bit0→条目周期旗；R239 四要素）。
pub const PROV_PERIOD_FLAG_SLOT: u32 = 0x4e;
/// prov 宿主旧条目槽（`[prov+0x1c]`——撤旗写站）。
pub const PROV_OLD_ENTRY_SLOT: u32 = 0x1c;
/// prov 插入原语＝CSiRequest&lt;CPrRelation&gt; 构造入堆体（FUN_6f10aa60；
/// 127B asm：池标签 [`PROV_POOL_TAG`] PUSH／prov 池 [`CSI_REQUEST_POOL_FREE_HEAD_SLOT`]/
/// [`CSI_REQUEST_POOL_INUSE_COUNT_SLOT`]/[`CSI_REQUEST_POOL_ALLOC_CTX_SLOT`] 槽形/
/// 入堆核=族2 sift-up；`[entry+0x18]`=调用方栈0 实参＝对象指针槽装填站
/// [`PROV_OBJECT_SLOT_FILL_STATIONS`]；`RET 0x14`——R239 定谳）。
pub const FN_PROV_INSERT_PRIMITIVE: u32 = 0x6f10_aa60;
/// prov 池 RTTI 名串地址（`CSiRequest<CPrRelation,…>` 池标签 0x6fb7f040）。
pub const PROV_POOL_TAG: u32 = 0x6fb7_f040;
/// prov 对象指针槽装填站对（`MOV [entry+0x18]`，调用方栈0 实参）。
pub const PROV_OBJECT_SLOT_FILL_STATIONS: [u32; 2] = [0x6f10_aaa7, 0x6f10_aaaa];
/// prov 插入原语 callers 恰 6 全列表（R239 计数＋R240 ws16q 全站化）：排队体
/// ＋WS24 表内三站＋两新站＋**交叉站两枚**（0x6f11eb30／0x6f11f280）。
/// **WS29 ⑨ 交叉站定谳（R242；R243 落注）**：0x6f11f280＝E-0323 增补⑹属性
/// 动画推进体**在档命中即引零重证**（选桶→entry+0x40 软加 delta→脏旗
/// 0x10000→inc [entry+0x50]→FUN_6f10aa60 观察者登记）；0x6f11eb30＝prov 道
/// +0xbc 槽域重排队体体级新（363B `[0x6f11eb30,0x6f11ec9a)`；callers=[]＝
/// **纯虚槽进入形——E-0323「期刊化族」定位在档→非孤儿判定**〔与
/// [`FN_INSERT_WRAPPER_F1_ORPHAN`] 遗留候选区分〕；头部 FUN_6f10b7c0 锚同步
/// ＝[prov+0x94]/[+0x98] 双请求槽第二写站→九槽链式软加 [prov+0xc0..0xe0]
/// stride4→drain→[prov+0x9c] provider 行为数组头容器〔e0250 L743 join〕→
/// 选桶→FUN_6f10aa60 重排队→周期旗 `[条目+0x10]|=1` 门→**[prov+0xbc]=条目**
/// ＝WS24「+0xbc 槽域变体」写站坐实；param_1 对象身份沿留）。
pub const PROV_INSERT_CALLERS: [u32; 6] = [
    0x6f10_9e40,
    0x6f10_a380,
    0x6f10_a3f0,
    0x6f10_a830,
    0x6f11_eb30,
    0x6f11_f280,
];
/// mgr 单例（＝[`motion_dispatch::MOTION_MANAGER`] join——prov 静道宿主基址）。
pub const MOTION_MANAGER: u32 = motion_dispatch::MOTION_MANAGER;
/// mgr 内嵌静态道偏移对（R240：`&DAT_6fbc5fcc`/`&DAT_6fbc5fd4`＝基址+0x1c/
/// +0x24 算术对合；业务名＝沿留命名面）。
pub const PROV_STATIC_LANE_FAR_OFFSETS: [u32; 2] = [0x1c, 0x24];

// ── prov 排队体九生产方注册形表（R240 缺口1 收口；ws16r 三站＋ws16s 六站） ──

/// 九生产方首参形（[entry+0x18] 值源类谱系＝prov 域道对象全谱——R240）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProvLaneForm {
    /// 全局静态道（&DAT_…）。
    StaticLane(u32),
    /// 宿主内嵌道（obj+偏移）。
    EmbeddedLane(u32),
    /// 调用方 param_1 直转。
    CallerParam,
    /// 本地钳值（min(|…|, `DAT_6fbb81e4`)）。
    ClampedLocal,
    /// 阈值分裂（远 due→静态道＋双旗置位；近 due→调用方 param_1）。
    ThresholdSplit { far_static_lane: u32 },
}

/// 九生产方注册形（body＋首参形＋站面短注；九站全 `(目标,0)` 即时重排形）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProvProducerForm {
    pub body: u32,
    pub form: ProvLaneForm,
    pub note: &'static str,
}

/// prov 排队体九生产方注册形表（R240 缺口1 逐站 decompile 收口；caller 集＝
/// [`FN_PROV_ENQUEUE`] callers 恰九）。
pub const PROV_PRODUCER_FORMS: [ProvProducerForm; 9] = [
    ProvProducerForm {
        body: 0x6f04_4dc0,
        form: ProvLaneForm::StaticLane(0x6fb5_93bc),
        note: "'agl' 订阅宿主：句柄解析 'agl'(0x2b61676c) 门＋vt+0x1c 订阅底座虚调＋[obj+0x48]=param_2",
    },
    ProvProducerForm {
        body: 0x6f04_5040,
        form: ProvLaneForm::CallerParam,
        note: "包装 API：单行转调 (param_1,0)",
    },
    ProvProducerForm {
        body: 0x6f10_ad60,
        form: ProvLaneForm::EmbeddedLane(0x44),
        note: "刷新扇出：[obj+0x4c]|=0x200000 窗＋bit19(0x80000)→自道＋'geb^'(0x5e626567；LE 值序读法，WS28 'beg^' 记法勘正) 三键臂＋旗清 0xffdfffff",
    },
    ProvProducerForm {
        body: 0x6f10_c440,
        form: ProvLaneForm::ThresholdSplit {
            far_static_lane: 0x6fbc_5fcc,
        },
        note: "阈值分裂孪生·近支：清 [obj+0x4c] 0x10000＋清旧条目 bit0→(param_1,0)",
    },
    ProvProducerForm {
        body: 0x6f10_c5b0,
        form: ProvLaneForm::EmbeddedLane(0x44),
        note: "写 due 重排：[obj+0x44]=*param_1→(obj+0x44,0)",
    },
    ProvProducerForm {
        body: 0x6f10_d240,
        form: ProvLaneForm::EmbeddedLane(0x58),
        note: "'ler^'(0x5e72656c；LE 值序读法，WS28 'rel^' 记法勘正) 键对臂：'geb^'→计数转装 [obj+0x60]=[obj+0x5c]；'gis^'(0x5e736967)→位合并域 [FUN_6f10d4a0()+0x78]（getter 三体之一，WS29 ①）＋FUN_6f10d5d0 发射（WS29 ②）→撤销体",
    },
    ProvProducerForm {
        body: 0x6f10_db90,
        form: ProvLaneForm::EmbeddedLane(0x54),
        note: "'ler^' 键对臂孪生：'geb^'→计数转装 [obj+0x5c]=[obj+0x58]；float 写终端 FUN_6f10e2c0＋getter FUN_6f10e1c0 消费（WS29 ③ call face）",
    },
    ProvProducerForm {
        body: 0x6f10_e380,
        form: ProvLaneForm::ClampedLocal,
        note: "距离监视：撤旧→|soft_sub([obj+0x7c],零元)|≥DAT_6fb59470＋符号门→量化体 FUN_6f10e9e0（WS29 ⑤ 体级；callers 恰 1 私有）→钳 DAT_6fbb81e4",
    },
    ProvProducerForm {
        body: 0x6f10_e450,
        form: ProvLaneForm::ThresholdSplit {
            far_static_lane: 0x6fbc_5fd4,
        },
        note: "阈值分裂孪生·近支（与 FUN_6f10c440 同构异道）",
    },
];

/// 阈值分裂门阈值 cell（DAT_6fb59478——远 due 分界；与
/// `async_idle::WALKER_TOL_CELL`(0x6fb59470) 相邻异址，有意不合并）。
pub const PROV_FAR_DUE_THRESHOLD_CELL: u32 = 0x6fb5_9478;
/// 阈值分裂门（FUN_6f10c440/FUN_6f10e450 伪码 `DAT_6fb59478 <= *param_1`
/// IEEE ≤ 形机械转录）：true=远 due→转投静态道＋`[obj+0x4c]|=0x10000`＋旧
/// 条目 `[旧+0x10]|=1` 周期旗置位；false=近 due→双旗清＋(param_1,0) 直排。
/// NaN 域＝引擎 comiss 无序支未逐（沿留，向量面外）。
pub const fn prov_far_due(due: f32, threshold: f32) -> bool {
    threshold <= due
}

// ── WS29 prov 臂内九件体级登记面（WSIM-EV9 R242 取证；WSIM-W7 R243 消费
//    落注；纯登记面——engine 域不建模，维持 R231/R233 取舍） ──
//
// 权威面＝`docs/evidence/e0231.md` 增补（WSIM-EV9·R242）§WS29 ①②⑤⑥⑧⑨；
// 期望值源＝`evidence/summaries/e0231-ev9-static.txt`（sha256 `d2f37fcf…25a5`，
// 159/159 双跑同哈希）＋raw 四件 `evidence/raw/out-20261211{224031-ws16t…/
// 224036-ws16u…/224040-ws16v…/224622-ws16w…}.json`；探针
// `evidence/parsers/probe_e0231ev9_static.py`。三臂报体满写窗＝raw ws16w
// asm 全列表逐站机械解码（报基址=`LEA EDX,[EBP-0x30]` 传参站），钉值不经
// 产品代码。

/// TARGET 槽 getter 三体（FUN_6f10d4a0/6f10e1d0/6f10e1c0——各 4B
/// `MOV EAX,[ECX+0x40];RET` 字节全等三独立实例；`[obj+0x40]`＝臂1 目标域＝
/// E-0247/crossnotify 在档 `[watcher+0x40]`＝TARGET 对合；同形异址＝E-0250
/// 软减族「同算法独立体」判读第三实例）。
pub const PROV_TARGET_GETTER_TRIPLE: [u32; 3] = [0x6f10_d4a0, 0x6f10_e1d0, 0x6f10_e1c0];
/// getter 体长（三体各 4B）。
pub const PROV_TARGET_GETTER_SIZE: u32 = 4;
/// getter 读槽（`[ECX+0x40]`＝TARGET 域）。
pub const PROV_TARGET_GETTER_SLOT: u32 = 0x40;
/// getter 返回站三（各体 `RET`＝入口+3；raw ws16w asm）。
pub const PROV_TARGET_GETTER_RET_STATIONS: [u32; 3] = [0x6f10_d4a3, 0x6f10_e1d3, 0x6f10_e1c3];

/// 整数差报发射体（FUN_6f10d5d0；132B `[0x6f10d5d0,0x6f10d653)`；E-0247
/// 「整数差报孪生」体级收口＋E-0248/E-0255 命中对合）：值变化门
/// `param_1==[this+0x78]` 即不发（站 [`PROV_INT_EMITTER_GATE_STATION`]）→
/// 报体满写窗 [`PROV_REPORT_WINDOW_BYTES`]（0x2C＝+0..+0x28）：+0=
/// 'orp^'(0x5e70726f)／+4='glf`'(0x60666c67)／+8='clf`'(0x60666c63)〔'`'
/// 0x60 尾族＝E-0267 §4 同域〕／+0xc=this／+0x10=param_1 旧值／+0x14..
/// +0x20 零（MOVDQU 站 [`PROV_INT_EMITTER_ZERO_STATION`]）／+0x24/+0x28=−1；
/// 直投支 `param_2!=0`→`target->vt+0x20(&报)`（站
/// [`PROV_INT_EMITTER_DIRECT_STATION`]）／走查支→`FUN_6f10d800(&报)`（站
/// [`PROV_INT_EMITTER_WALK_STATION`]＝E-0240 差报分发 join）；RET 0x8；栈
/// cookie DAT_6fb6a774（E-0169 join）。
pub const FN_PROV_INT_EMITTER: u32 = 0x6f10_d5d0;
/// 整数差报发射体体长（132B）。
pub const PROV_INT_EMITTER_SIZE: u32 = 132;
/// 值变化门站（`param_1==[this+0x78]` 等值即不发）。
pub const PROV_INT_EMITTER_GATE_STATION: u32 = 0x6f10_d5e6;
/// 报头首键写站（'orp^'；'glf`'/'clf`' 随后同形）。
pub const PROV_INT_EMITTER_HEAD_STATION: u32 = 0x6f10_d5eb;
/// 报中段 16B 零写 MOVDQU 站。
pub const PROV_INT_EMITTER_ZERO_STATION: u32 = 0x6f10_d617;
/// 直投站（`param_2!=0` 门后 `CALL [target->vt+0x20]`）。
pub const PROV_INT_EMITTER_DIRECT_STATION: u32 = 0x6f10_d628;
/// 走查支调用站（`CALL FUN_6f10d800`＝E-0240 差报分发 join）。
pub const PROV_INT_EMITTER_WALK_STATION: u32 = 0x6f10_d63f;
/// 差报报体满写窗字节数（0x2C＝+0..+0x28 十一 dword——WS29 B2/B5 机械解码；
/// E-0247 增补二「36B 差报」记法勘正＝`e0247.md` 勘误注记一 (a)）。
pub const PROV_REPORT_WINDOW_BYTES: u32 = 0x2c;
/// 发射体 callers 恰 4（AGILE int 写原语 0x6f039900＝E-0255 在档＋int 写
/// 原语孪生新站 0x6f039940＋'ler^' 键对臂 0x6f10d240＋d6xx 新站
/// 0x6f10d670——后两体与孪生新站体级沿留）。
pub const PROV_INT_EMITTER_CALLERS: [u32; 4] = [0x6f03_9900, 0x6f03_9940, 0x6f10_d240, 0x6f10_d670];

/// float 写终端体级（FUN_6f10e2c0；98B `[0x6f10e2c0,0x6f10e321)`；E-0240
/// 写终端/E-0248 通用 float setter/E-0308 写回命中对合）：**新面＝头部收敛
/// 提交前置 CALL [`FN_PROV_LIVE_COMMIT`]**（站
/// [`PROV_FLOAT_SETTER_HEAD_STATION`]）→旧值 `[this+0x78]`→`[EBP-0x4]`→
/// 软加核 `FUN_6f0529d0`（站 [`PROV_FLOAT_SETTER_SOFTADD_STATION`]）→夹取
/// COMISS 对＋CMOVA（[+0x80,+0x84]；NaN 域＝两 COMISS 均不命中写软加原
/// 值）→写回 `[this+0x78]`→float 差报 `FUN_6f10e820(&现值,&旧值,0)`（站
/// [`PROV_FLOAT_SETTER_REPORT_STATION`]＝E-0240 差报尾钩 join）；RET 0x4。
pub const FN_PROV_FLOAT_SETTER: u32 = 0x6f10_e2c0;
/// float 写终端体长（98B）。
pub const PROV_FLOAT_SETTER_SIZE: u32 = 98;
/// 头部收敛提交前置调用站。
pub const PROV_FLOAT_SETTER_HEAD_STATION: u32 = 0x6f10_e2c8;
/// 软加核调用站（`CALL FUN_6f0529d0`；ECX=&param 槽,EDX=&[+0x78]）。
pub const PROV_FLOAT_SETTER_SOFTADD_STATION: u32 = 0x6f10_e2de;
/// 夹取 COMISS/CMOVA 站三（下界/上界 [+0x80,+0x84]；NaN 域写软加原值）。
pub const PROV_FLOAT_SETTER_CLAMP_STATIONS: [u32; 3] = [0x6f10_e2f7, 0x6f10_e2fa, 0x6f10_e305];
/// 钳值写回站（`[this+0x78]`=钳值）。
pub const PROV_FLOAT_SETTER_WRITEBACK_STATION: u32 = 0x6f10_e30c;
/// float 差报尾站（`CALL FUN_6f10e820(&现值,&旧值,0)`＝E-0240 join）。
pub const PROV_FLOAT_SETTER_REPORT_STATION: u32 = 0x6f10_e315;
/// float 写终端 callers 恰 3（0x6f03afb0＝E-0248 通用 float setter 在档）。
pub const PROV_FLOAT_SETTER_CALLERS: [u32; 3] = [0x6f03_afb0, 0x6f03_b0f0, 0x6f10_db90];

/// live 值收敛提交体（FUN_6f10ea90；WS29 新体；体长未在摘要钉＝沿留）：
/// `FUN_6f10d790` live 读（E-0323 ⑸ 读链中间站）→软乘 `FUN_6f0527e0`
/// （rate `[+0x7c]`）→软加 `FUN_6f0529d0`（`[+0x78]`）→钳 `[+0x80,+0x84]`→
/// `[+0x78]`=钳值→尾调 [`PROV_LIVE_COMMIT_TAIL`] 提交体＝E-0323 ⑹「slot→
/// attr 快照回写」对合坐实（WS24 d7e0 callers 三站之一）；与
/// [`FN_PROV_QUANTIZER`] 头三站同算法形＝同族第三实例。
pub const FN_PROV_LIVE_COMMIT: u32 = 0x6f10_ea90;
/// 收敛提交尾调目标（FUN_6f10d7e0＝E-0323 ⑹ 提交体）。
pub const PROV_LIVE_COMMIT_TAIL: u32 = 0x6f10_d7e0;

/// 量化体体级（FUN_6f10e9e0；175B `[0x6f10e9e0,0x6f10ea8e)`；距离监视
/// [`PROV_PRODUCER_FORMS`] 第 7 站私有——callers 恰 1）：域门 COMISS 对
/// （下界≤param_2≤上界 `[+0x80,+0x84]`；站对
/// [`PROV_QUANTIZER_DOMAIN_STATIONS`]→JC 出域；**NaN 入参 CF=1→出域支**）
/// `*param_1=[`[`PROV_QUANTIZER_OUT_OF_BAND_CELL`]`]`（BSS 槽＝e0250 L328
/// 零镜像留界同款）→主支＝`FUN_6f10d790` live 读→软乘→软加→CMOVA 钳→
/// 钳值覆写 `[EBP+0xc]`→软减 `FUN_6f0528b0`（站
/// [`PROV_QUANTIZER_SOFTSUB_STATION`]，EDX=param_2 原值指针；栈参双推
/// `&[+0x7c]`/`&[EBP+0xc]`＝**操作数序候选登记，机械对拍前不定谳**——
/// R242 沿留）→尾 `FUN_6f052af0` 规格化→`*param_1` 出参；RET 0x8。
pub const FN_PROV_QUANTIZER: u32 = 0x6f10_e9e0;
/// 量化体体长（175B）。
pub const PROV_QUANTIZER_SIZE: u32 = 175;
/// 域门 COMISS 站对（下界/上界）。
pub const PROV_QUANTIZER_DOMAIN_STATIONS: [u32; 2] = [0x6f10_e9f8, 0x6f10_ea02];
/// 出域支写站（`*param_1=[0x6fbb81d0]` BSS 槽）。
pub const PROV_QUANTIZER_OUT_OF_BAND_STATION: u32 = 0x6f10_ea74;
/// 出域支 BSS 槽（e0250 L328 零镜像留界同款）。
pub const PROV_QUANTIZER_OUT_OF_BAND_CELL: u32 = 0x6fbb_81d0;
/// 软减调用站（FUN_6f0528b0；EDX=param_2 原值指针＋双栈推＝操作数序候选）。
pub const PROV_QUANTIZER_SOFTSUB_STATION: u32 = 0x6f10_ea55;
/// 量化体 callers 恰 1（距离监视私有）。
pub const PROV_QUANTIZER_CALLERS: [u32; 1] = [0x6f10_e380];

/// 'ler^'² 差报三分投体级（WS29 ⑥；E-0247/crossnotify 命中对合；三体报头
/// 同形 +0/+4='ler^'(0x5e72656c)×2——**LE 值序读法，WS28 ⑥⑦ 'rel^' 记法
/// 勘正＝`e0231.md` 勘误注记一**；报体满写窗＝[`PROV_REPORT_WINDOW_BYTES`]）。
/// **1/0 位＝报 +0x10**（自投/臂2=0、臂1=1）；**报 +0xc=this 指针**（臂2/臂1
/// 写 ECX、自投写 0）＝E-0247「+0xc=1/0」读法勘正锚（`e0247.md` 勘误注记
/// 一 (b)）。三体：[`FN_PROV_LER_DISPATCH_SELF`]＝自投体（报+8=param_1/
/// +0x14=param_2/尾双 −1；`this->vt+0x20(&报)` 无空门；RET 0x8）／
/// [`FN_PROV_LER_DISPATCH_ARM2`]＝臂2 直投体（+0x18=param_3；目标
/// `[this+0x30]` 空门后 `目标->vt+0x20`；RET 0xc）／
/// [`FN_PROV_LER_DISPATCH_ARM1`]＝臂1 直投体（目标 `[this+0x40]`＝
/// crossnotify「[[watcher+0x40]]->vt+0x20」精确对合；RET 0xc）。
pub const FN_PROV_LER_DISPATCH_SELF: u32 = 0x6f10_af00;
/// 臂2 直投体（目标槽 `[this+0x30]`）。
pub const FN_PROV_LER_DISPATCH_ARM2: u32 = 0x6f10_ace0;
/// 臂1 直投体（目标槽 `[this+0x40]`＝TARGET 域）。
pub const FN_PROV_LER_DISPATCH_ARM1: u32 = 0x6f10_ade0;
/// 三体体长（自投 116B／臂2 118B／臂1 118B）。
pub const PROV_LER_DISPATCH_SIZES: [u32; 3] = [116, 118, 118];
/// 自投体报头 'ler^'² 写站对（报+0/+4；臂2/臂1 同值异站
/// 0x6f10ad05/0x6f10ad0c、0x6f10ae05/0x6f10ae0c）。
pub const PROV_LER_DISPATCH_SELF_HEAD_STATIONS: [u32; 2] = [0x6f10_af22, 0x6f10_af29];
/// 1/0 位写站三（报+0x10：自投=0／臂2=0／臂1=1——站序同
/// [`PROV_LER_DISPATCH_SIZES`]）。
pub const PROV_LER_DISPATCH_BIT10_STATIONS: [u32; 3] = [0x6f10_af37, 0x6f10_ad13, 0x6f10_ae13];
/// 报+0xc=this 写站对（臂2/臂1 写 ECX；自投该槽写 0＝站 0x6f10af30）。
pub const PROV_LER_DISPATCH_THIS_SLOT_STATIONS: [u32; 2] = [0x6f10_acf9, 0x6f10_adf9];
/// 报基址装载站对（`LEA EDX,[EBP-0x30]`＝满写窗 0x2C 机械锚）。
pub const PROV_LER_DISPATCH_BASE_LEA_STATIONS: [u32; 3] = [0x6f10_af13, 0x6f10_ad3f, 0x6f10_ae3f];
/// 自投体 callers 恰 3。
pub const PROV_LER_DISPATCH_SELF_CALLERS: [u32; 3] = [0x6f10_ac50, 0x6f10_ad60, 0x6f10_ae60];
/// 臂2 直投体 callers 恰 5（0x6f10a8d0＝挂接臂2 在档；0x6f10af80＝e0278
/// 摘 list1 站）。
pub const PROV_LER_DISPATCH_ARM2_CALLERS: [u32; 5] = [
    0x6f10_a8d0,
    0x6f10_ac50,
    0x6f10_ad60,
    0x6f10_ae60,
    0x6f10_af80,
];
/// 臂1 直投体 callers 恰 5（0x6f10a920＝挂接臂1 在档；0x6f10afe0＝e0278
/// 摘 list2 站）。
pub const PROV_LER_DISPATCH_ARM1_CALLERS: [u32; 5] = [
    0x6f10_a920,
    0x6f10_ac50,
    0x6f10_ad60,
    0x6f10_ae60,
    0x6f10_afe0,
];
/// 三臂共有 caller 双站（新旁站对；体未逐＝R242 沿留归下一取证窗）。
pub const PROV_LER_DISPATCH_SHARED_CALLERS: [u32; 2] = [0x6f10_ac50, 0x6f10_ae60];

// ── 执行域链 join（R239 在档闭合三族；本模块零复制单源） ──

/// 族1 执行域目标＝CTriggerWar3 分发站（vt 槽3；join
/// `trigger_events::va::FN_DISPATCH_STATION`——e0211 P① 执行链全通在档）。
pub const F1_DISPATCH_JOIN: u32 = crate::script_runtime::trigger_events::va::FN_DISPATCH_STATION;
/// 族1 fire 门（join `tick_exec::va::FN_FAMILY1_FIRE`——E-0211 增补Q 源侧
/// walker 定谳同址）。
pub const F1_FIRE_JOIN: u32 = crate::script_runtime::tick_exec::va::FN_FAMILY1_FIRE;
/// 族3（comp）执行域目标＝vt 槽18 真体（join
/// `motion_dispatch::FN_VT48_TARGET`——CBhPoProjectile；CBhPoBehavior slot18=
/// ret 4 空桩＝[`crate::world_runtime::world_sim_sub::dispatch48::CBH_PO_BEHAVIOR_SLOT18`]）。
pub const F3_COMP_SLOT18_JOIN: u32 = motion_dispatch::FN_VT48_TARGET;
/// comp 到期回注闭环零元写站（FUN_6f11df40；callers 恰 [`COMP_ENQUEUE_ZERO_CELL_CALLERS`]
/// ＝[`motion_dispatch::ensure_follow_up_3a0`] 单源进站；'e~jp' 键 join
/// [`motion_dispatch::KEY_FOLLOW_UP_EJP`]）。
pub const COMP_ENQUEUE_ZERO_CELL: u32 = 0x6f11_df40;
/// comp 零元写站 callers 恰 1（ws16q [1]）。
pub const COMP_ENQUEUE_ZERO_CELL_CALLERS: [u32; 1] = [0x6f12_03a0];
/// comp 镜像兄弟体（FUN_6f11dfc0；callers 恰 [`COMP_MIRROR_SIBLING_CALLERS`]；
/// 体未逐＝沿留——ws16q [2] 新站化）。
pub const COMP_MIRROR_SIBLING: u32 = 0x6f11_dfc0;
/// comp 镜像兄弟体 callers 恰 2（ws16q [2]）。
pub const COMP_MIRROR_SIBLING_CALLERS: [u32; 2] = [0x6f11_fba0, 0x6f12_0130];
/// comp 入堆核（FUN_6f11e410；callers 恰 [`COMP_SIFT_UP_CALLERS`]——R239
/// 「WS24 表内＋0x6f11e140 新站」全站化）。
pub const COMP_SIFT_UP: u32 = 0x6f11_e410;
/// comp 入堆核 callers 恰 4（ws16q [4]）。
pub const COMP_SIFT_UP_CALLERS: [u32; 4] = [0x6f11_df40, 0x6f11_dfc0, 0x6f11_e140, 0x6f11_e1d0];
/// 族4 执行域＝直调分发器（join `prmaps_patrol::FN_FAMILY4_DISPATCHER`——
/// 族4 无 (l) 伴队，执行位已接线）。
pub const F4_DISPATCH_JOIN: u32 =
    crate::world_runtime::world_sim_sub::prmaps_patrol::FN_FAMILY4_DISPATCHER;

// ── 交叉互证与负普查（R240；登记面） ──

/// CBhPoProjectile vt+0x0c＝0x6f11f730（ws16r read_bytes `30f7116f`；
/// =`dispatch48::VFT_CBH_PO_PROJECTILE`+0x0c 槽＝`motion_dispatch::COMP_VT_0C_RESET`
/// 双源互证——**复位域非绑定体**：comp 不经 vt+0x0c 进句柄绑定，R240）。
pub const CBH_PO_PROJECTILE_VT0C_CROSS: u32 = motion_dispatch::COMP_VT_0C_RESET;
/// 句柄域 bit31 立即形写方双形全域零命中（R240 §G：`81 /r [reg+0x14],
/// 0x80000000` 组七形＋`C7 /0 [reg+0x14],0x80000000` 形七形，.text 9,752,576B
/// 全覆盖）——铸位源＝`region_pool_inner::FN_HANDLE_ALLOC` 负域
/// `OR EAX,0x80000000` 铸位＋ctor −1 哨兵（判读候选＝句柄域符号位；
/// ws16p/q 十四 pattern 零命中，测试直钉 raw）。登记面：位型负普查零建模。
pub const HANDLE_BIT31_IMM_FORM_PATTERNS: u32 = 14;
