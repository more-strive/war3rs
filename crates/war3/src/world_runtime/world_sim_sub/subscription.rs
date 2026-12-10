//! WS1／订阅原语与订阅面全表（定谳一；E-0231 增补（WSIM-EV）§WS1，R222
//! WSIM-W 纯消费写码窗——纯常量与结构化登记，零行为）。
//!
//! 权威面＝`docs/evidence/e0231.md` 增补（WSIM-EV）§WS1＋
//! `evidence/summaries/e0231-wsimsub-ev-static.txt` §A（直接站全表：E8 扫描＋
//! 站点定界，jmp 站 0、dword 字出现点 0，每站前 8 条上下文窗全量）与 §B
//! （订阅容器 vtable RTTI 全表）。**逐站事实机械摘自摘要站窗**（键/容器/间接
//! 源＝站窗指令直读；域分类＝详情档 §WS1 分类行）。
//!
//! **结构性定谳（§WS1）**：订阅容器全部是**宿主内嵌的 CAgentTimer 族对象**
//! （偏移带 +0x24/+0x34/+0x44/+0x84/+0xcc/+0x1c4/edi-0x154/esi+0x34）；订阅
//! 路径**不经** CSiDispatch 槽2 直订（负结论——槽2 体窗见
//! [`CSI_DISPATCH_VTABLES`] 注记）；JASS timer 容器=`CAgentTimerExtended`
//! vtable 0x6f952aa0，其槽2=0x6f0430d0（137 条订阅体；头段事实见
//! [`JASS_TIMER_CONTAINER`]）。
//!
//! **订阅原语体重钉（班十六）**：`FUN_6f0437e0` 体＝恰一 `call FUN_6f037ca0`
//! （显式源包装）＋间接 call（槽2 虚调形）×3（自检 c）。
//!
//! **落族闭死（WS7/WS9，R220/R221 取证窗）**：WS1 全部 23 站的订阅**全部走
//! 族1 Agile/Timer Dispatch 域**（`[mgr+0x40]` main 经 GameTick 门体、
//! `[mgr+0x44]` (l) 经 AsyncIdle 泵）——CAgentTimer 两类容器槽2 落族路由
//! （plain 0x6f042fc6／Extended 0x6f0430d0）＋vtable 立即数装填站全表
//! （plain 25／Extended 2，音效/ability/ability 邻接/buff·unit/AI 五带）见
//! [`CAgentTimerFamily`] 段；证据=`evidence/summaries/e0231-wsimsub2-ev-static.txt`
//! §B＋`evidence/summaries/e0231-wsimsub3-ev-static.txt` §A2。
//!
//! 缺席面（不落码）：`CAgentTimerEvent`（AgentRef.cpp，2 槽表）的精确角色＝
//! 低优沿留（R221 移交；非 FUN_6f0437e0 容器）；运行期订阅行为＝适用范围外。

/// 订阅原语（全表唯一被叫方；班十六重钉：体＝恰一 `call FUN_6f037ca0`＋
/// 槽2 间接 call ×3）。
pub const FN_SUBSCRIBE: u32 = 0x6f043_7e0;
/// 显式源包装（原语体内唯一直调 callee）。
pub const FN_SOURCE_WRAPPER: u32 = 0x6f037_ca0;

/// 宿主域四分类（详情档 §WS1 分类行；域定义键＝md 域头）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubDomain {
    /// JASS 触发器/计时器通道（E-0211/E-0327 在档互证；站窗内可见键
    /// 0x80204/0x80272）。
    JassChannel,
    /// 商店域（域键 0xd01c1——E-0309 互证；补货/上架计时全部走订阅原语，
    /// 源对象经 `[eax+0x330]` 虚取）。
    Store,
    /// buff 域（域键 0xd01c1/0xd01c4/0xd01e2——E-0327/E-0318 互证；源对象经
    /// `[eax+0x358]/[eax+0x35c]` 虚取）。
    Buff,
    /// AI 域（域键 0xd01bf——E-0330 G2 逐字节互证）。
    Ai,
}

impl SubDomain {
    /// 域定义键（详情档 §WS1 域头机械转录；JASS 通道键按站注——两键均属
    /// TimerEvent 族在档键域）。
    pub fn domain_keys(self) -> &'static [u32] {
        match self {
            SubDomain::JassChannel => &[0x80204, 0x80272],
            SubDomain::Store => &[0xd01c1],
            SubDomain::Buff => &[0xd01c1, 0xd01c4, 0xd01e2],
            SubDomain::Ai => &[0xd01bf],
        }
    }
}

/// 一条直接订阅站（`call FUN_6f0437e0` 的 E8 站；字段值机械摘自摘要 §A）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubscriptionStation {
    /// call 站址（E8 指令地址）。
    pub site: u32,
    /// 宿主函数。
    pub host: u32,
    /// 宿主域分类。
    pub domain: SubDomain,
    /// 宿主域业务名（详情档 §WS1 分类行＋站窗注释锚）。
    pub name: &'static str,
    /// 订阅容器（宿主内嵌 CAgentTimer 族对象——结构性定谳；寄存器式偏移注记
    /// ＝站窗 `lea ecx, …`／`add ecx, …` 直读；未在窗内定界者如实注记）。
    pub container: &'static str,
    /// 事件键（站窗内 `push 0x…` 可读者＝Some；窗内未示＝None——不猜）。
    pub key: Option<u32>,
}

/// 直接站全表 23 站（摘要 §A 站序＝站址升序；自检 a/b/c 在档）。
///
/// 上下文窗要点随行注记：软浮点超时链（0x6f053b90/0x6f052af0）＝Miles 站与
/// 0x6f27b3b0 站；周期位 1/0 双臂＝0x6f27be90 双站（0x6f27bee6 push 1／
/// 0x6f27befe push 0）；商店源虚取 `[eax+0x330]`（0x6f41c9e0 站容器 `edi-0x154`）；
/// buff 限时生命站 0x6f51542a＝buff vt+0x34c（E-0327 D4.3 同体；常量
/// 0x6fbb81d4 先行压栈）。
#[allow(dead_code)] // 登记表=文档面（消费锚；接线归后续整合窗）
pub const STATIONS: [SubscriptionStation; 23] = [
    // ── JASS 触发器/计时器通道（10 站；在库互证） ──
    SubscriptionStation {
        site: 0x6f222a32,
        host: 0x6f222a00,
        domain: SubDomain::JassChannel,
        name: "Miles StartSound 派发体（e0211x；软浮点超时链）",
        container: "esi+0x34",
        key: None,
    },
    SubscriptionStation {
        site: 0x6f227ebf,
        host: 0x6f227e90,
        domain: SubDomain::JassChannel,
        name: "ResumeTimer（E-0327 D1.3 同）",
        container: "ecx+0x24",
        key: Some(0x80272),
    },
    SubscriptionStation {
        site: 0x6f22c0b3,
        host: 0x6f22c070,
        domain: SubDomain::JassChannel,
        name: "TimerStart（timerelapsed C9 逐字节同）",
        container: "edi+0x24（[timer+0x24]）",
        key: Some(0x80204),
    },
    SubscriptionStation {
        site: 0x6f25ccf6,
        host: 0x6f25cce0,
        domain: SubDomain::JassChannel,
        name: "TriggerRegisterTimerEvent（e0211 同）",
        container: "ecx+0x34",
        key: Some(0x80204),
    },
    SubscriptionStation {
        site: 0x6f279ba6,
        host: 0x6f279950,
        domain: SubDomain::JassChannel,
        name: "动作环拆栈体（e0211-vm）",
        container: "edi+0x34",
        key: None,
    },
    SubscriptionStation {
        site: 0x6f279c4f,
        host: 0x6f279950,
        domain: SubDomain::JassChannel,
        name: "动作环拆栈体（e0211-vm）",
        container: "edi+0x34",
        key: None,
    },
    SubscriptionStation {
        site: 0x6f27b506,
        host: 0x6f27b3b0,
        domain: SubDomain::JassChannel,
        name: "trigger wait/queue 族（e0211p；软浮点超时链）",
        container: "edi+0x34",
        key: None,
    },
    SubscriptionStation {
        site: 0x6f27bcf4,
        host: 0x6f27bc80,
        domain: SubDomain::JassChannel,
        name: "trigger wait/queue 族（e0211p）",
        container: "ebx+0x34",
        key: None,
    },
    SubscriptionStation {
        site: 0x6f27bee6,
        host: 0x6f27be90,
        domain: SubDomain::JassChannel,
        name: "trigger wait/queue 族（e0211p；周期位 1 臂）",
        container: "edi+0x34",
        key: None,
    },
    SubscriptionStation {
        site: 0x6f27befe,
        host: 0x6f27be90,
        domain: SubDomain::JassChannel,
        name: "trigger wait/queue 族（e0211p；周期位 0 臂）",
        container: "edi+0x34",
        key: None,
    },
    // ── 商店域（6 站；键 0xd01c1＝域定义——E-0309 互证；站窗内键可见者逐站钉） ──
    SubscriptionStation {
        site: 0x6f3d871d,
        host: 0x6f3d85a0,
        domain: SubDomain::Store,
        name: "AddItemToStock（源 [eax+0x330] 虚取）",
        container: "ecx=[ebp+0x10]（栈载；偏移未在窗内定界）",
        key: None,
    },
    SubscriptionStation {
        site: 0x6f3d946d,
        host: 0x6f3d92f0,
        domain: SubDomain::Store,
        name: "unit stock（源 [eax+0x330] 虚取）",
        container: "ecx=[ebp+0x10]（栈载；偏移未在窗内定界）",
        key: None,
    },
    SubscriptionStation {
        site: 0x6f3e81b5,
        host: 0x6f3e80e0,
        domain: SubDomain::Store,
        name: "PostSale（源 [eax+0x330] 虚取）",
        container: "edi+0x1c4",
        key: None,
    },
    SubscriptionStation {
        site: 0x6f3fe86b,
        host: 0x6f3fe780,
        domain: SubDomain::Store,
        name: "item data init",
        container: "ecx=[ebp-8]（栈载）",
        key: Some(0xd01c1),
    },
    SubscriptionStation {
        site: 0x6f3fe9bb,
        host: 0x6f3fe8d0,
        domain: SubDomain::Store,
        name: "新登记宿主（WS1 本窗新登记）",
        container: "ecx=[ebp-8]（栈载）",
        key: Some(0xd01c1),
    },
    SubscriptionStation {
        site: 0x6f41ca82,
        host: 0x6f41c9e0,
        domain: SubDomain::Store,
        name: "起计时到点 vt+0x32c（源 [eax+0x330] 虚取）",
        container: "edi-0x154",
        key: None,
    },
    // ── buff 域（6 站；E-0327/E-0318 互证） ──
    SubscriptionStation {
        site: 0x6f51296f,
        host: 0x6f5128d0,
        domain: SubDomain::Buff,
        name: "buff 域（键 0xd01e2；源 [eax+0x358] 虚取）",
        container: "esi+0xcc",
        key: Some(0xd01e2),
    },
    SubscriptionStation {
        site: 0x6f5158c4,
        host: 0x6f515890,
        domain: SubDomain::Buff,
        name: "buff 域（键 0xd01e2；源 [eax+0x358] 虚取；周期位 0）",
        container: "esi+0xcc",
        key: Some(0xd01e2),
    },
    SubscriptionStation {
        site: 0x6f5158e6,
        host: 0x6f515890,
        domain: SubDomain::Buff,
        name: "buff 域（键 0xd01c1；源 [eax+0x35c] 虚取；周期位 1）",
        container: "esi+0xcc",
        key: Some(0xd01c1),
    },
    SubscriptionStation {
        site: 0x6f513a3e,
        host: 0x6f513a00,
        domain: SubDomain::Buff,
        name: "buff 域（键 0xd01c1；源 [eax+0x35c] 虚取）",
        container: "edi+0xcc",
        key: Some(0xd01c1),
    },
    SubscriptionStation {
        site: 0x6f513a90,
        host: 0x6f513a00,
        domain: SubDomain::Buff,
        name: "buff 域（键 0xd01c1；源 [eax+0x35c] 虚取）",
        container: "edi+0xcc",
        key: Some(0xd01c1),
    },
    SubscriptionStation {
        site: 0x6f51542a,
        host: 0x6f5153f0,
        domain: SubDomain::Buff,
        name: "buff vt+0x34c＝限时生命（E-0327 D4.3 同体；常量 0x6fbb81d4）",
        container: "edi+0x84",
        key: Some(0xd01c4),
    },
    // ── AI 域（1 站；E-0330 G2 逐字节互证） ──
    SubscriptionStation {
        site: 0x6f892373,
        host: 0x6f892360,
        domain: SubDomain::Ai,
        name: "CAiThread::ScheduleTimer",
        container: "ecx+0x44（this+0x44）",
        key: Some(0xd01bf),
    },
];

/// 按站址查站（未登记=None）。
#[allow(dead_code)]
pub fn station_by_site(site: u32) -> Option<&'static SubscriptionStation> {
    STATIONS.iter().find(|s| s.site == site)
}

/// 按宿主查站集（宿主可持多站——0x6f279950×2／0x6f27be90×2／0x6f3fe8d0 族…）。
#[allow(dead_code)]
pub fn stations_by_host(host: u32) -> Vec<&'static SubscriptionStation> {
    STATIONS.iter().filter(|s| s.host == host).collect()
}

/// CSiDispatch 命名 vtable 四张（摘要 §B RTTI 全表机械转录）：(vftable, RTTI
/// 名, 槽2 读数)。第四张 `?$CSiDispatch@VCAgentTimer@@K@@` 的「slot2=
/// 0x69542f65」＝**越表读噪声**（WS11/R221 定谳：0x6f952360 真实表＝仅
/// slot00=0x6f02e8f0，slot1 起即 `'Agl'` 名串字节——EV3 摘要 §D 前 24 槽全
/// 非文本），读数如实保留、不作槽位消费。
///
/// 负结论注记（§WS1）：订阅路径**不经** CSiDispatch 槽2 直订——三族槽2 体窗
/// 在档（0x6f106140/0x6f1061a0＝同形 18 条（call 0x6f1a6fd0→byte[ebp+8]&1 门
/// →Storm.dll!#403）；0x6f101fe0＝两指令 `mov eax,0x6f960e80; ret` 返回
/// CProximityMap 记录 vtable）。
#[allow(dead_code)]
pub const CSI_DISPATCH_VTABLES: [(u32, &'static str, u32); 4] = [
    (
        0x6f952360,
        ".?AV?$CSiDispatch@VCAgentTimer@@K@NIpse@@",
        0x69542f65,
    ),
    (
        0x6f960f44,
        ".?AV?$CSiDispatch@VCPrRelation@NIpse@@J@NIpse@@",
        0x6f106140,
    ),
    (
        0x6f960f64,
        ".?AV?$CSiDispatch@VCPrBehavior@NIpse@@J@NIpse@@",
        0x6f1061a0,
    ),
    (
        0x6f960f84,
        ".?AV?$CSiDispatch@VCProximityMap@NIpse@@K@NIpse@@",
        0x6f101fe0,
    ),
];

/// JASS timer 容器身份（摘要 §B 自检 d）：容器 vtable 0x6f952aa0
/// `.?AVCAgentTimerExtended@@`，槽2 体=0x6f0430d0（**137 条订阅体**；头段
/// 20 条窗：`[+0xc]` 门非零→`call 0x6f0434f0`（Extended 撤布防体——
/// tick_consumers::va::FN_EXTENDED_DISARM 同体）；`[ebp+0x18]`≠0→旗
/// `[+0x10]|=4`、`[ebp+0x14]`≠0→`|=2`；0x6f043102/0x6f043107 读
/// `[mgr+0x44]`/`[mgr+0x40]`＝族1 Agile/Timer Dispatch 域选路——WS7 落族
/// 路由同体互证、timerev2 D④ 互证）。
#[allow(dead_code)]
pub const JASS_TIMER_CONTAINER: (u32, u32, u32) = (0x6f952aa0, 0x6f0430d0, 137);

// ── WS7/WS9／CAgentTimer 族落族闭网（R220/R221 取证窗定谳消费） ──

/// CAgentTimer 族 vtable 全表 7 张（EV2 摘要 §B；TD 名含 'CAgentTimer'）：
/// 模板基建 4＋容器类 3。
#[allow(dead_code)]
pub const CAGENT_TIMER_FAMILY_VTABLES: [(&str, u32); 7] = [
    ("CMemBlockT", 0x6f952348),
    ("CDynTable", 0x6f952350),
    ("CPriorityQ", 0x6f952358),
    ("CSiDispatch", 0x6f952360),
    ("CAgentTimer", 0x6f95254c),
    ("CAgentTimerExtended", 0x6f952aa0),
    ("CAgentTimerEvent", 0x6f952acc),
];

/// 落族路由（WS7 定谳）：两类容器槽2 订阅体全部落 Agile/Timer Dispatch 对
/// （族1 域，`[mgr+0x40]`/`[mgr+0x44]`，main/(l) 由旗选路）——
/// plain 订阅体带站 0x6f042fc6（读 `[mgr]→+0x44→+0x40`＋`lea edx,[esi+0x40]`）、
/// Extended 订阅体 0x6f0430d0（0x6f043102/0x6f043107 读 `[mgr+0x44]`/`[mgr+0x40]`）。
#[allow(dead_code)]
pub const FALL_ROUTE_PLAIN_SUB_BODY: u32 = 0x6f042fc6;
/// 落族路由 Extended 侧（= [`JASS_TIMER_CONTAINER`] 槽2 同体）。
#[allow(dead_code)]
pub const FALL_ROUTE_EXTENDED_SUB_BODY: u32 = 0x6f0430d0;

/// plain `CAgentTimer`（0x6f95254c）vtable 立即数装填站 25（EV3 摘要 §A2
/// 宿主/偏移全表；带分类）：Agile/timer 核 2（0x6f038520/0x6f042e10，+0x0
/// 独立对象）｜音效带 3（+0x50）｜ability 带 3（+0x58/+0x6c）｜ability 邻接
/// 带 5（+0x6c/+0x4c/+0x60）｜buff/unit 带 12（+0x6c）｜AI 带 3（+0x44/+0x58/
/// +0x6c，E-0330 G2 CAiThread+0x44 同源互证）。
#[allow(dead_code)]
pub const CAGENT_TIMER_FILL_SITES_PLAIN: u32 = 25;
/// `CAgentTimerExtended`（0x6f952aa0）装填站 2：0x6f042e90（+0x0＝JASS timer
/// 独立对象）＋0x6f88b930（AI +0x44）。
#[allow(dead_code)]
pub const CAGENT_TIMER_FILL_SITES_EXTENDED: u32 = 2;

/// `CAgentTimerEvent`（0x6f952acc）＝**2 槽表**（slot0=0x6f031fb0 堆弹出族体/
/// slot1=0x6f042f00），表尾随行内名串 `AgentRef.cpp` 字节——**非**
/// FUN_6f0437e0 容器（槽2 无意义）；身份＝TimerEvent 记录对象侧（精确角色＝
/// 低优沿留）；vtable C7 形装填零站（装填经寄存器中转形，沿留注记）。
/// **产品取舍（GAME-TICK-W R226）＝不建模该记录对象**：JASS timer 面产品
/// 承载=TimerObject+TimerExtRecord（player_trig_geom 域），2 槽表无容器语义、
/// 精确角色未定谳——取舍理由与沿留面登记=[`PRODUCT_RETENTION_FACES`]。
#[allow(dead_code)]
pub const CAGENT_TIMER_EVENT_VTABLE: u32 = 0x6f952acc;

// ── 产品侧沿留面取舍登记（GAME-TICK-W R226 整合窗；R221/R222 移交件裁定落档） ──

/// 一条产品侧沿留面取舍（引擎面未定谳/未建模的**产品承载裁定**——登记面，
/// 非行为面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetentionFace {
    /// 沿留面名（引擎侧事实锚）。
    pub face: &'static str,
    /// 产品取舍（裁定＋理由＋证据锚）。
    pub ruling: &'static str,
}

/// 产品侧沿留面取舍登记四件（GAME-TICK-W R226 整合窗对账裁定；R221 移交
/// 三件＋WS8 一件）：
/// ①`CAgentTimerEvent` 2 槽表（WS9/R221 移交①）：产品不建模记录对象——
///   2 槽表非订阅容器（槽2 无意义）、精确角色未定谳；JASS timer 面=
///   TimerObject+TimerExtRecord 承载已足（TimerStart/GetExpiredTimer 通路
///   Closed）；
/// ②`CAgentTimerEvent` vtable 寄存器中转装填形（R221 移交③，C7 零站）：
///   产品不建模装填形态——装填面属引擎对象生命周期（构造侧），产品容器域
///   已按 vtable 身份登记（本表）；
/// ③`FUN_6f03e790` 内 `&mgr+0x40` 读面精确用途（R221 移交②，WS11 已判＝
///   运动域请求执行体，订阅面假设证否）：产品不建模——运动域请求面=
///   E-0250 motion 域（族1 队指针 consult 读面无产品语义承载）；
/// ④`CBhPoBehavior` comp 惰建包装器面（WS8）：产品不建模——comp 创建链=
///   间接/惰建面零直接站（WS8 双通道负结论）；vt+0x48 空桩=零可观察效应
///   （dispatch48.rs 登记在案），派发执行位=委托登记（tick_exec lane）。
#[allow(dead_code)]
pub const PRODUCT_RETENTION_FACES: [RetentionFace; 4] = [
    RetentionFace {
        face: "CAgentTimerEvent 2 槽表（WS9/R221 移交①——TimerEvent 记录对象侧）",
        ruling: "产品不建模记录对象：2 槽表非订阅容器（槽2 无意义）、精确角色未定谳（低优沿留）；JASS timer 面=TimerObject+TimerExtRecord 承载已足（TimerStart/GetExpiredTimer 通路 Closed）",
    },
    RetentionFace {
        face: "CAgentTimerEvent vtable 寄存器中转装填形（R221 移交③——C7 零站）",
        ruling: "产品不建模装填形态：装填面属引擎对象生命周期（构造侧）；产品容器域已按 vtable 身份登记（CAGENT_TIMER_FAMILY_VTABLES）",
    },
    RetentionFace {
        face: "FUN_6f03e790 &mgr+0x40 读面精确用途（R221 移交②——WS11 判＝运动域请求执行体，订阅面假设证否）",
        ruling: "产品不建模：运动域请求面=E-0250 motion 域（族1 队指针 consult 读面无产品语义承载）；订阅面假设已证否（WS11）",
    },
    RetentionFace {
        face: "CBhPoBehavior comp 惰建包装器面（WS8——ctor 0x6f0fbc20 零直接站＋零指针字）",
        ruling: "产品不建模：comp 创建链=间接/惰建面（WS8 双通道负结论）；slot18 ret4 空桩=零可观察效应（dispatch48 登记在案），族2/3 派发执行位=委托登记（tick_exec lane，R226）",
    },
];

/// 订阅容器偏移带（结构性定谳——宿主内嵌 CAgentTimer 族对象；八种站窗偏移
/// 形态机械转录）。
#[allow(dead_code)]
pub const CONTAINER_OFFSET_BAND: [&str; 8] = [
    "+0x24",
    "+0x34",
    "+0x44",
    "+0x84",
    "+0xcc",
    "+0x1c4",
    "edi-0x154",
    "esi+0x34",
];
