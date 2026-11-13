//! CFrame 基族运行期对象模型（`fdf::cframe`，P1 线一刀①）。
//!
//! 证据：`docs/evidence/e0017.md`（2026-11-12 增补收口段 事实A/B/C：带逐体定界
//! ret+CC、层级链 TRefCnt→CObserver→CLayer→CFrame、SetParent/AddChild 侵入链表
//! 协议、SetAlpha 子帧传播、FDF 定义树侧挂接 FUN_6f071cf0、INI 装载链读侧、
//! CBattleNetGateways 状态对象）+ E-0021（CLayer 构造体体）+ E-0106/E-0055
//! （CObserver 12B 构造）+ E-0159/E-0101（TRefCnt +4 引用计数协议）+
//! E-0163/E-0166 §⑤（名字哈希查子帧两层拓扑：FUN_6f09ef40 纯查 / FUN_6f09f000
//! 步进器 / FUN_6f0a01d0 真查名层）+ E-0140/E-0116（+0xb4 副对象布局面
//! FUN_6f0bd7e0/FUN_6f0bd630）+ E-0026（INI 装载域/读键两跳）。
//!
//! 层级链与构造序（E-0017 事实A/增补①）：
//! ```text
//! TRefCnt（纯 RTTI 数据基，+4=引用计数，构造期不调基构造体）
//!   └─ CObserver ctor 0x6f055c90（23B：{vftable, +4=0, +8=0}）
//!       └─ CLayer ctor 0x6f097050（395B：CLayer::vftable + 链表头/树指针/
//!           哈希表 + 构造实参存 +0x24/+0xa8 + 尾调 SetParent）
//!           └─ CFrame ctor 0x6f0a0b80（355B ret 0xc：先调 CLayer ctor，
//!               再写双 vftable（+0 主表 / +0xb4 次表）、0x47-0x59 字段清零、
//!               构造期继承父 alpha：读父 +0x114 → 写自身 +0xb4 副对象）
//! ```
//!
//! **双层结构定案**（E-0017 增补②）：FDF 定义树（AUCHILDNODE@帧+0x40 头插，
//! FUN_6f071cf0）/ 运行时帧树（LAYERNODE@CLayer+0x18 头插，FUN_6f098390）。
//!
//! **未证处不实现**（e0017.md 残沿登记，不猜不补）：+0x148/+0x154 兄弟双链
//! 的写入/遍历方（本面只落析构摘链侧）；CLayer+0x78 第二对链表头消费方；
//! Storm provider 表；Ordinal_421 flags bit7；~~fade/blob 计数位~~
//! （**残沿⑤已闭** e0017v 事实V-A：+0x178/+0x17c/+0x188=fade 会话活跃
//! 三标志〔FUN_6f0aa030 尾置 1+SetAlpha 传播〕；FUN_6f09c7e0=AddChild
//! 订阅通知体 DAT_6fb662f8 扇出）；
//! 条件重排体；TRefCnt 之上基类层 dtor 逐体；Ordinal_590 哈希算法本体；
//! CDataStore/CRCString 句柄机制；~~注册表 blob 第二 int~~（**残沿⑥已闭
//! ·勘正** e0017v 事实V-B：=网关选中索引初值→对象+0x04，非计数）。
//! 对象身份以 arena 句柄承载（原版为堆指针+RTTI 双 vtable；句柄=工程存储
//! 策略，非原版内存形态，见 `FrameArena`）。

use super::tree::FrameTree;

// ─────────────────────────
// 活档锚常量（VA/偏移/AU 标签）
// ─────────────────────────

/// 构造/析构带逐体锚（E-0017 事实A，ret+CC 全界）。
pub mod targets {
    /// CFrame 构造 `FUN_6f0a0b80`（355B，ret 0xc）。
    pub const CFRAME_CTOR: u32 = 0x6f0a_0b80;
    /// CLayer 构造 `FUN_6f097050`（395B，ret 0xc；E-0021）。
    pub const CLAYER_CTOR: u32 = 0x6f09_7050;
    /// CObserver 构造 `FUN_6f055c90`（23B 全字节，ret 0）。
    pub const COBSERVER_CTOR: u32 = 0x6f05_5c90;
    /// 三 deleting dtor（slot1，统一 43B {call nd; flag&1→Ordinal_403; ret 4}）。
    pub const CFRAME_DTOR_DEL: u32 = 0x6f0a_11a0;
    pub const CLAYER_DTOR_DEL: u32 = 0x6f09_81e0;
    pub const COBSERVER_DTOR_DEL: u32 = 0x6f05_5f10;
    /// CFrame nd-dtor `0x6f0a0f00`（复写双 vtable；+0x140 经 6f04f1a0 释放；
    /// +0x160 Ordinal_403("CFrame.cpp",0x10d)；+0x148/+0x154 摘链；+0x120 计数释放）。
    pub const CFRAME_DTOR_ND: u32 = 0x6f0a_0f00;
    /// CLayer nd-dtor `0x6f097b60`（+0x18/+0x3c/+0x78 三链摘除+两处计数释放；
    /// 尾调 0x6f055de0）。
    pub const CLAYER_DTOR_ND: u32 = 0x6f09_7b60;
    /// CObserver dtor `0x6f055de0`（尾写 TRefCnt::vftable=TRefCnt 层新见锚）。
    pub const COBSERVER_DTOR: u32 = 0x6f05_5de0;

    /// `CFrame::SetAlpha`（次表 slot5 值传播体 `FUN_6f0a26b0`，ret 4）。
    pub const SET_ALPHA: u32 = 0x6f0a_26b0;
    /// 副对象设值体（写 +0x60/清 +0x54/插失效环；E-0140 槽5 同体）。
    pub const FACE_SET_VALUE: u32 = 0x6f0b_d7e0;
    /// 失效环惰性插环体（E-0140 ③；param≠0 且槽1 求值已成功 → 跳过）。
    pub const FACE_LOOP_INSERT: u32 = 0x6f0b_d630;
    /// `CLayer::SetParent FUN_6f09d2b0(父, 两标志)`。
    pub const SET_PARENT: u32 = 0x6f09_d2b0;
    /// `CLayer::AddChild FUN_6f098390`（唯一调用方=SetParent）。
    pub const ADD_CHILD: u32 = 0x6f09_8390;
    /// `RemoveChild FUN_6f09c840`（走 +0x1c 链按 node+0xc 匹配）。
    pub const REMOVE_CHILD: u32 = 0x6f09_c840;
    /// AddChild 通知体 `FUN_6f09c7e0`（**已证** e0017v 事实V-A：
    /// DAT_6fb662f8 订阅链扇出+池归还；行为面不实现=登记级）。
    pub const ADD_CHILD_NOTIFY: u32 = 0x6f09_c7e0;
    /// FDF 定义树侧挂接 `FUN_6f071cf0`（AUCHILDNODE@this+0x40 头插）。
    pub const DEF_TREE_ATTACH: u32 = 0x6f07_1cf0;
    /// CDataAllocator::Allocate `FUN_6f04d150`（池 {elemsize@+0,池参@+1,计数@+2,
    /// 空闲链@+3/+4}；"CDataAllocator.cpp" 新文件锚）。
    pub const ALLOCATOR_ALLOC: u32 = 0x6f04_d150;
    /// 池归还 `FUN_6f04d1f0`（RemoveChild 的 LAYERNODE 归还路）。
    pub const ALLOCATOR_FREE: u32 = 0x6f04_d1f0;
    /// 通用引用计数释放成员 `FUN_6f04f1a0`（+4 递减；归零 vtable[+4] 销毁；
    /// 全库约 260 直接调用点=引擎通用件）。
    pub const REFCOUNT_RELEASE: u32 = 0x6f04_f1a0;

    /// RTTI/vtable 锚（E-0017 事实A RTTI 字节链 TD→COL→vtable 零桥定案）。
    /// CFrame 主表 0x6f95a760（57 槽）+次表 0x6f95a848（off=0xb4，9 槽）。
    pub const CFRAME_VT_MAIN: u32 = 0x6f95_a760;
    pub const CFRAME_VT_SUB: u32 = 0x6f95_a848;
    /// CLayer 主表 0x6f95a5c0（55 槽）。
    pub const CLAYER_VT: u32 = 0x6f95_a5c0;
    /// CObserver 主表 0x6f95651c（6 槽）。
    pub const COBSERVER_VT: u32 = 0x6f95_651c;

    /// AU 内存标签（AddChild 分配 tag）`.?AULAYERNODE_CLayer@@`。
    pub const AU_LAYERNODE_TAG: usize = 0x6fb7_cc00;
    /// SetAlpha 走查节点 AU 标记（同 LAYERNODE 带）。

    // ---- 字段偏移（字节） ----
    /// TRefCnt 引用计数（+4；E-0159/E-0101；SetParent 新父 ++/旧父 --）。
    pub const OFF_REFCOUNT: usize = 0x4;
    /// CLayer 标志字 this+0xc（可见性 0x40 位继承宿主；+0xc&8=父链含 8 位源）。
    pub const OFF_LAYER_FLAGS: usize = 0xc;
    /// CLayer this+0x10（SetParent 可见性继承源：`this+0xc |= this+0x10 | 0x40`）。
    pub const OFF_LAYER_FLAGS10: usize = 0x10;
    /// CLayer 子链表头（+0x18）+首节点（+0x1c；LAYERNODE 头插）。
    pub const OFF_CHILD_HEAD: usize = 0x18;
    pub const OFF_CHILD_FIRST: usize = 0x1c;
    /// 父指针（this+0x20 = dword idx 8；E-0017 this[8] 定案）。
    pub const OFF_PARENT: usize = 0x20;
    /// CLayer 构造实参存放（dword 9/0x2a → +0x24/+0xa8；业务名未证）。
    pub const OFF_CTOR_ARG_A: usize = 0x24;
    pub const OFF_CTOR_ARG_B: usize = 0xa8;
    /// CLayer 自指树指针（dword 0x11/0x1a → +0x44/+0x68；E-0021）。
    pub const OFF_TREE_PTR_A: usize = 0x44;
    pub const OFF_TREE_PTR_B: usize = 0x68;
    /// CLayer 第二对侵入链表头（+0x78 区；E-0021；消费方=残沿②）。
    pub const OFF_CHAIN2_HEAD: usize = 0x78;
    /// CLayer nd-dtor 第三链头（+0x3c；三链摘除 0x18/0x3c/0x78）。
    pub const OFF_CHAIN3_HEAD: usize = 0x3c;
    /// 可见门控字段（控件 +0xb0 & 3；E-0101 `evtchain::targets` 同值）。
    pub const OFF_VISIBLE_GATE: usize = 0xb0;
    /// CFrame 次表（+0xb4 副对象：布局/alpha 面）。
    pub const OFF_SUB_FACE: usize = 0xb4;
    /// 副对象有效门（face+0x54；SetAlpha 清 0=待重算；E-0140 OFF_VALID 同值）。
    pub const OFF_FACE_VALID: usize = 0x54;
    /// 副对象尺度/alpha 槽（face+0x60 == 帧 +0x114；FUN_6f0bd7e0 写槽）。
    pub const OFF_FACE_SCALE: usize = 0x60;
    /// 帧 alpha 字段（+0x114 == face(+0xb4)+0x60 同槽；构造期父 alpha 继承源）。
    pub const OFF_ALPHA: usize = 0x114;
    /// CFrame 兄弟双链头（dword 0x52/0x55 → +0x148/+0x154；**残沿①**：
    /// 消费方未定位，收窄非帧树子容器；本面只落析构摘链侧）。
    pub const OFF_SIBLING_HEAD_A: usize = 0x148;
    pub const OFF_SIBLING_HEAD_B: usize = 0x154;
    /// CFrame 引用计数释放字段（+0x120；nd-dtor 释放点）。
    pub const OFF_RELEASE_120: usize = 0x120;
    /// CFrame 句柄释放字段（+0x140；nd-dtor 经 FUN_6f04f1a0）。
    pub const OFF_RELEASE_140: usize = 0x140;
    /// 定义树侧挂链头（帧 +0x40；AUCHILDNODE 头插）。
    pub const OFF_DEF_CHILD_HEAD: usize = 0x40;
    /// nd-dtor 编译单元锚：`Ordinal_403("CFrame.cpp", 0x10d)`。
    pub const ANCHOR_CFRAME_CPP_LINE: u32 = 0x10d;

    // ---- 名字哈希查子帧（E-0163 ①/E-0166 ⑤ 两层拓扑） ----
    /// 纯查入口 `FUN_6f09ef40`（`FUN_6f09f000(0,&out)` → 命中取 +0x18）。
    pub const FIND_CHILD: u32 = 0x6f09_ef40;
    /// 步进器 `FUN_6f09f000`（param_1=建入门/param_2=命中出参）。
    pub const NAME_STEPPER: u32 = 0x6f09_f000;
    /// GetOrAdd `FUN_6f09fa70`（通用核；调用方全景=E-0166 未决⑤沿留）。
    pub const NAME_GET_OR_ADD: u32 = 0x6f09_fa70;
    /// 真查名层 `FUN_6f0a01d0`（Ordinal_590 哈希→内层 TSHashTable）。
    pub const NAME_LOOKUP: u32 = 0x6f0a_01d0;
    /// 裸插入 `FUN_6f09fee0`（GetOrAdd+节点[0]=粗键）。
    pub const NAME_INSERT: u32 = 0x6f09_fee0;
    /// 空再造 `FUN_6f09ff60`。
    pub const NAME_RECREATE: u32 = 0x6f09_ff60;
    /// 外层粗键桶表/掩码全局（DAT_6fbb9ea4/DAT_6fbb9eac）。
    pub const OUTER_BUCKET_TABLE: usize = 0x6fbb_9ea4;
    pub const OUTER_BUCKET_MASK: usize = 0x6fbb_9eac;
    /// 槽55 调用恒 0 的外层粗键（E-0166 ⑤）。
    pub const COARSE_KEY_SLOT55: u32 = 0;
    /// 哈希名节点布局：node+0x00 哈希 / node+0x14 存名（dword idx 5）/
    /// node+0x18 帧指针（E-0163/E-0166 ⑤）。
    pub const NODE_OFF_HASH: usize = 0x00;
    pub const NODE_OFF_NAME: usize = 0x14;
    pub const NODE_OFF_FRAME: usize = 0x18;

    // ---- INI 装载链（E-0017 事实B/E-0026） ----
    /// INI 装载薄包装 `FUN_6f2f0810`（ret 8；param_2=装载源标志 0=bnserver/1=realms）。
    pub const INI_LOAD: u32 = 0x6f2f_0810;
    /// 第三装载入口 `FUN_6f2f0860`（ret 0xc；6f18b1c0 直接解析变体）。
    pub const INI_LOAD_THIRD: u32 = 0x6f2f_0860;
    /// 事件驱动重载宿主 `FUN_6f2cf0d0`（event+0x1c==1 门→清 +0x3b0→6f2f0860
    /// →成功→FUN_6f2e2fc0 注册表通道重载配套；FUN_6f2e2fc0 体=残沿③）。
    pub const INI_RELOAD_HOST: u32 = 0x6f2c_f0d0;
    /// 注册表装载器 `FUN_6f2f08a0`（842B；全库唯一调用方=0x6f2a7e20 CMainMenu ctor）。
    pub const REGISTRY_LOAD: u32 = 0x6f2f_08a0;
    /// 读键两跳：int 读 `FUN_6f18aff0`（6f1897b0 链表步进查值→6f18ac30 串转 int）/
    /// 串读 `FUN_6f18afb0`（E-0026）。VER/ZONE 走 aff0、地址/ENU 走 afb0。
    pub const INI_READ_INT: u32 = 0x6f18_aff0;
    pub const INI_READ_STR: u32 = 0x6f18_afb0;
    /// 装载域打开（param_2&0xff）`FUN_6f18b1d0`（E-0026）/直接解析变体 `FUN_6f18b1c0`。
    pub const FS_OPEN_LOAD_DOMAIN: u32 = 0x6f18_b1d0;
    pub const FS_OPEN_DIRECT: u32 = 0x6f18_b1c0;
    /// INI 解析器 `FUN_6f2f0560`（677B）。
    pub const INI_PARSER: u32 = 0x6f2f_0560;
    /// 版本门：VER ≥ 0x3e9(1001)（注册表 blob 与 INI 同源双面定案）。
    pub const VER_GATE: i32 = 0x3e9;
    /// bnserver-WAR3.ini / realms.ini 装载源标志（E-0017：0 / 1）。
    pub const SRC_BNSERVER: u32 = 0;
    pub const SRC_REALMS: u32 = 1;

    // ---- CBattleNetGateways 状态对象（E-0017 事实C） ----
    /// 对象大小 0x28B；存 CMainMenu+0x4a0（dword 0x128）。
    pub const GATEWAYS_SIZE: usize = 0x28;
    pub const GATEWAYS_HOST_FIELD: usize = 0x4a0;
    /// ctor `FUN_6f2a67c0`（72B：10×[ecx+off]=0）；分配锚
    /// `Ordinal_401(0x28,"…CMainMenu.cpp",0x15d)`。
    pub const GATEWAYS_CTOR: u32 = 0x6f2a_67c0;
    /// 选择 `FUN_6f2b6d90`（唯一调用方=FUN_6f2f0560；E-0106）。
    pub const GATEWAYS_SELECT: u32 = 0x6f2b_6d90;
    /// 池尾迁 `FUN_6f2ac600` / 临时池释放 `FUN_6f2a9e90` /
    /// 逐条目读 `FUN_6f2ac7b0`（双 0x100 串槽 +4/+0x104=E-0106 AUGATEWAY 516B）。
    pub const GATEWAY_POOL_APPEND: u32 = 0x6f2a_c600;
    pub const GATEWAY_POOL_FREE: u32 = 0x6f2a_9e90;
    pub const GATEWAY_ENTRY_READ: u32 = 0x6f2a_c7b0;
    /// AUGATEWAY 记录大小（516B）与串槽偏移（E-0106）。
    pub const AUGATEWAY_SIZE: usize = 0x204;
    pub const AUGATEWAY_OFF_ADDRESS: usize = 0x4;
    pub const AUGATEWAY_OFF_ENU: usize = 0x104;
    /// 装配带调用点（活档 E8 扫描全唯一性钉死；E-0017 事实C）。
    pub const GATEWAY_ASSEMBLY_SITES: [u32; 4] = [
        0x6f2a_802d, // ctor
        0x6f2a_8048, // 注册表
        0x6f2a_805e, // bnserver
        0x6f2a_8070, // realms
    ];
}

/// FLT_EPSILON 门（E-0017 增补②措辞；实参常量 = 2^-22，E-0140 [`super::layout`]
/// `RECT_EPS` 同体读法定案：FUN_6f0bd310/6f0bd7e0 常数 2.3841858e-07）。
pub const ALPHA_EPS: f32 = super::layout::RECT_EPS;

// ─────────────────────────
// 观察事件（断言面）
// ─────────────────────────

/// 对象模型观察事件（构造序/引用交接/传播/摘链全序；测试与消费方断言用）。
#[derive(Debug, Clone, PartialEq)]
pub enum FrameEvent {
    /// CObserver ctor：12B {vftable, +4=0, +8=0}。
    ObserverInit,
    /// CLayer ctor：vftable + 链表头自指 + 树指针 + 实参存放。
    LayerInit { arg_a: u32, arg_b: u32 },
    /// CLayer ctor 尾调 SetParent（父标志门 `(父+0xb0)&3`）。
    LayerTailSetParent { parent: Option<u32>, gate: u32 },
    /// CFrame ctor：双 vftable + 0x47-0x59 清零 + alpha 继承。
    FrameInit { vt_main: u32, vt_sub: u32 },
    /// 构造期 alpha 继承（父 +0x114 → 自身 face+0x60；父空=不继承）。
    AlphaInherited { from: Option<u32>, value: f32 },
    /// SetParent（FUN_6f09d2b0 全序：RemoveChild→计数交接→+0x20 写→AddChild）。
    SetParent {
        child: u32,
        old: Option<u32>,
        new: Option<u32>,
    },
    /// 引用计数交接（TRefCnt 协议：新父 ++ / 旧父 --）。
    RefTransfer {
        frame: u32,
        delta: i32,
        remaining: u32,
    },
    /// 旧父计数归零 → 虚槽0 释放（deleting dtor 43B 形）。
    ReleasedAtZero { frame: u32 },
    /// AddChild（LAYERNODE 头插 +0x18；子 +4 计数交接；FUN_6f09c7e0 通知=
    /// 残沿仅登记不实现）。
    AddChild { parent: u32, child: u32 },
    /// RemoveChild（走 +0x1c 链 node+0xc 匹配 → 节点池归还）。
    RemoveChild { parent: u32, child: u32 },
    /// `CFrame::SetAlpha`：ε 门通过（`|新−face+0x60| ≥ ε`）→ 设值/清有效门/
    /// 插失效环。
    AlphaSet { frame: u32, value: f32 },
    /// ε 门未通过（值等近，无动作）。
    AlphaGateBlocked { frame: u32, value: f32 },
    /// SetAlpha 子帧传播（逐子次表 slot5 递归）。
    AlphaPropagated { from: u32, to: u32 },
    /// 定义树侧挂接（FUN_6f071cf0：AUCHILDNODE@+0x40 头插）。
    DefAttach { parent: u32, child: u32 },
    /// 名字登记（插入侧；调用方全景=E-0166 未决⑤沿留，形状登记）。
    NameRegistered { name: String, frame: u32 },
    /// 名字命中（FUN_6f09ef40 纯查）。
    NameFound { name: String, frame: u32 },
    /// 析构（nd-dtor：链摘除 + 计数释放 + 编译单元锚 "CFrame.cpp",0x10d）。
    Destroyed { frame: u32 },
}

// ─────────────────────────
// 帧对象（arena 承载）
// ─────────────────────────

/// 帧句柄（arena 槽位；**工程存储策略，非原版堆指针**）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FrameId(pub u32);

/// LAYERNODE（CLayer::LAYERNODE；运行时帧树节点）。
/// 原版布局走查节点 {+8=next, +0xc=子对象}（SetAlpha walker）；分配自
/// CDataAllocator（tag [`targets::AU_LAYERNODE_TAG`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerNode {
    /// node+0x8 后继（链序下一个节点 id；None=链尾）。
    pub next: Option<usize>,
    /// node+0xc 子帧。
    pub child: FrameId,
}

/// AUCHILDNODE（定义树侧挂节点；16B {+0,+4,+8,+0xc=子帧}，E-0051 截断体
/// 增补：+0/+4/+8 语义未证，保留原样不解释）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuChildNode {
    /// +0xc 子帧。
    pub child: FrameId,
    /// +0/+4/+8（语义未证，恒 0 承载；不冒充已证字段）。
    pub unmodeled: [u32; 3],
}

/// +0xb4 副对象（布局/alpha 面；E-0140 CLayoutFace 同构字段：有效门 +0x54、
/// 尺度/alpha +0x60——CFrame 复用尺度槽存 alpha，帧 +0x114 与 face+0x60 同槽）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubFace {
    /// face+0x54 有效门（SetAlpha 清 0=待重算；矩形提交置 1）。
    pub valid: bool,
    /// face+0x60 尺度/alpha 槽（== 帧 +0x114）。
    pub value: f32,
}

/// 一帧对象体（CFrame 基族；偏移见 [`targets`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct FrameBody {
    /// +0x00 主 vtable（构造带写入；CFrame 基线 [`targets::CFRAME_VT_MAIN`]，
    /// 派生类由工厂传各自主表——屏族见 `glue::vtables`、控件族见 `glue::controls`）。
    pub vt_main: u32,
    /// +0xb4 次表（CFrame 构造带双写立即数；派生类同工位）。
    pub vt_sub: u32,
    /// +0x04 TRefCnt 引用计数。
    pub refcount: u32,
    /// +0x0c 标志字（0x40 可见位继承宿主；+0xc&8=父链 8 位源）。
    pub flags_c: u32,
    /// +0x10 继承源字（SetParent：`flags_c |= flags_10 | 0x40`）。
    pub flags_10: u32,
    /// +0x18/+0x1c 运行时子链（LAYERNODE 头插序）。
    pub children: Vec<LayerNode>,
    /// +0x20 父指针。
    pub parent: Option<FrameId>,
    /// +0x24/+0xa8 构造实参（业务名未证，原样承载）。
    pub ctor_arg_a: u32,
    pub ctor_arg_b: u32,
    /// +0xb4 副对象。
    pub face: SubFace,
    /// +0x40 定义树侧挂链（AUCHILDNODE 头插序）。
    pub def_children: Vec<AuChildNode>,
    /// +0x148/+0x154 兄弟双链头存在位（构造自指形态；写入/遍历方=残沿①，
    /// 只落析构摘链侧）。
    pub sibling_heads: bool,
    /// FDF 名（定义树来源；`None` = 纯代码建帧）。
    pub fdf_name: Option<String>,
    /// FDF 类型串（Frame 类型/元素类名；工厂按类型路由——`GLUE*` 经派生表
    /// 兜底归控件族，E-0030/E-0053 事实⑥；`None` = 纯代码建帧）。
    pub fdf_kind: Option<String>,
}

impl FrameBody {
    /// +0x114 alpha 读（face+0x60 同槽）。
    pub fn alpha(&self) -> f32 {
        self.face.value
    }
}

#[derive(Debug, Default)]
struct FrameSlot {
    body: Option<FrameBody>,
}

/// 帧对象 arena（工程承载：原版为堆对象+双 vtable；此处以槽表+观察事件承载
/// 全同语义面）。
///
/// 名字哈希查子帧注册表挂 arena（原版为全局单表
/// DAT_6fbb9ea4/9eac 外层 + 内层 TSHashTable；模型单表承载，外层粗键恒
/// [`targets::COARSE_KEY_SLOT55`]）。
#[derive(Debug, Default)]
pub struct FrameArena {
    slots: Vec<FrameSlot>,
    /// 名字→帧注册表（FUN_6f0a01d0 真查名层模型：名→节点{+0x14 名,+0x18 帧}；
    /// Ordinal_590 哈希算法未证→以精确名比对承载，双层拓扑保留：
    /// 外层粗键桶在模型中退化为单桶）。
    name_nodes: Vec<(String, FrameId)>,
    pub log: Vec<FrameEvent>,
}

impl FrameArena {
    pub fn new() -> Self {
        Self::default()
    }

    fn slot(&self, id: FrameId) -> &FrameBody {
        self.slots[id.0 as usize]
            .body
            .as_ref()
            .expect("帧句柄悬空（已释放）")
    }

    fn slot_mut(&mut self, id: FrameId) -> &mut FrameBody {
        self.slots[id.0 as usize]
            .body
            .as_mut()
            .expect("帧句柄悬空（已释放）")
    }

    pub fn body(&self, id: FrameId) -> &FrameBody {
        self.slot(id)
    }

    /// 字段直改面（运行期行为模型/测试用；业务写面优先走具名原语）。
    pub fn body_mut(&mut self, id: FrameId) -> &mut FrameBody {
        self.slot_mut(id)
    }

    pub fn alive(&self, id: FrameId) -> bool {
        self.slots
            .get(id.0 as usize)
            .is_some_and(|s| s.body.is_some())
    }

    /// 名字查帧（FUN_6f09ef40 纯查语义：未命中返 `None`，不建入）。
    pub fn find_child(&self, name: &str) -> Option<FrameId> {
        self.name_nodes
            .iter()
            .find(|(n, _)| n == name)
            .map(|&(_, id)| id)
    }

    /// 名字登记（FUN_6f09fee0/FUN_6f09fa70 建入侧形状；同名覆盖即
    /// node 原地复用语义的等义承载）。**插入端调用方全景未证**（E-0166
    /// 未决⑤沿留）——本原语供 FDF 装载链使用，语义以「登记后纯查可命中」
    /// 为契约。
    pub fn register_child_name(&mut self, name: &str, frame: FrameId) {
        if let Some(slot) = self.name_nodes.iter_mut().find(|(n, _)| n == name) {
            slot.1 = frame;
        } else {
            self.name_nodes.push((name.to_string(), frame));
        }
        self.log.push(FrameEvent::NameRegistered {
            name: name.to_string(),
            frame: frame.0,
        });
    }

    /// 引用计数 ++（TRefCnt 协议）。
    pub fn ref_inc(&mut self, id: FrameId) {
        self.slot_mut(id).refcount += 1;
        self.log.push(FrameEvent::RefTransfer {
            frame: id.0,
            delta: 1,
            remaining: self.slot(id).refcount,
        });
    }

    /// 引用计数 --；归零触发虚槽0 释放（deleting dtor 43B 形 → nd-dtor）。
    /// 返回是否发生释放。
    pub fn ref_dec(&mut self, id: FrameId) -> bool {
        self.slot_mut(id).refcount = self.slot(id).refcount.saturating_sub(1);
        let remaining = self.slot(id).refcount;
        self.log.push(FrameEvent::RefTransfer {
            frame: id.0,
            delta: -1,
            remaining,
        });
        if remaining == 0 {
            self.destroy(id);
            true
        } else {
            false
        }
    }

    /// 构造链 TRefCnt→CObserver→CLayer→CFrame（E-0017 事实A 逐层序）。
    ///
    /// `parent` 非空时：CLayer ctor 尾调 SetParent（父标志门 `(父+0xb0)&3`）
    /// → 引用交接 + AddChild；CFrame ctor 末段继承父 alpha（父 +0x114 →
    /// 自身 face+0x60）。`vt_main`/`vt_sub` 为构造带双写（派生类工厂传各自
    /// 主/次表；CFrame 基线见 [`targets::CFRAME_VT_MAIN`]）。
    pub fn frame_new(
        &mut self,
        parent: Option<FrameId>,
        layer_arg_a: u32,
        layer_arg_b: u32,
        vt_main: u32,
        vt_sub: u32,
        fdf_name: Option<&str>,
    ) -> FrameId {
        // CObserver ctor（0x6f055c90：12B 三字段）。
        self.log.push(FrameEvent::ObserverInit);
        // CLayer ctor（0x6f097050）。
        self.log.push(FrameEvent::LayerInit {
            arg_a: layer_arg_a,
            arg_b: layer_arg_b,
        });
        let id = FrameId(self.slots.len() as u32);
        self.slots.push(FrameSlot {
            body: Some(FrameBody {
                vt_main,
                vt_sub,
                refcount: 0,
                flags_c: 0,
                flags_10: 0,
                children: Vec::new(),
                parent: None,
                ctor_arg_a: layer_arg_a,
                ctor_arg_b: layer_arg_b,
                face: SubFace {
                    valid: false,
                    value: 0.0,
                },
                def_children: Vec::new(),
                sibling_heads: true, // 0x52/0x55 自指双链头构造形态
                fdf_name: fdf_name.map(str::to_owned),
                fdf_kind: None,
            }),
        });
        // CFrame ctor（0x6f0a0b80）：双 vftable + 0x47-0x59 清零（模型字段
        // 初始即零值承载）+ alpha 继承。
        self.log.push(FrameEvent::FrameInit { vt_main, vt_sub });
        if let Some(p) = parent {
            let gate = self.slot(p).visible_gate_bits();
            self.log.push(FrameEvent::LayerTailSetParent {
                parent: Some(p.0),
                gate,
            });
            self.set_parent(id, Some(p));
            // 构造期 alpha 继承：父帧 +0x114 → 自身 +0xb4 face（E-0017 增补②
            // 字节定案 movss xmm0,[eax+0x114] + lea ecx,[esi+0xb4]）。
            let value = self.slot(p).alpha();
            self.face_set_value(id, value);
            self.log.push(FrameEvent::AlphaInherited {
                from: Some(p.0),
                value,
            });
        }
        id
    }

    /// `CLayer::SetParent FUN_6f09d2b0(新父, 两标志)` 全序模型：
    /// ① 旧父非空 → RemoveChild(旧父, this)；② 新父 +4 计数++、旧父 +4 计数--，
    /// 归零虚槽0 释放；③ this+0x20 = 新父；④ AddChild（唯一调用方=SetParent）；
    /// ⑤ 可见性 0x40 位按父辈继承（父+0xc&8 或父链含 8 位 →
    /// `this+0xc |= this+0x10 | 0x40`）。
    pub fn set_parent(&mut self, child: FrameId, new_parent: Option<FrameId>) {
        let old = self.slot(child).parent;
        if let Some(old) = old {
            self.remove_child(old, child);
            self.ref_dec(old);
        }
        if let Some(p) = new_parent {
            self.ref_inc(p);
        }
        self.slot_mut(child).parent = new_parent;
        self.log.push(FrameEvent::SetParent {
            child: child.0,
            old: old.map(|f| f.0),
            new: new_parent.map(|f| f.0),
        });
        if let Some(p) = new_parent {
            self.add_child(p, child);
            self.inherit_visibility(child, p);
        }
    }

    /// 可见性 0x40 位父辈继承（E-0017 增补②）。
    fn inherit_visibility(&mut self, child: FrameId, parent: FrameId) {
        let p_flags = self.slot(parent).flags_c;
        let mut chain_has_8 = (p_flags & 8) != 0;
        let mut walk = self.slot(parent).parent;
        while let Some(a) = walk {
            if (self.slot(a).flags_c & 8) != 0 {
                chain_has_8 = true;
            }
            walk = self.slot(a).parent;
        }
        if chain_has_8 {
            let f10 = self.slot(child).flags_10;
            self.slot_mut(child).flags_c |= f10 | 0x40;
        }
    }

    /// `AddChild FUN_6f098390`：LAYERNODE 头插 +0x18、子 +4 计数交接。
    /// FUN_6f09c7e0 通知与条件重排=残沿（仅登记，不实现行为）。
    fn add_child(&mut self, parent: FrameId, child: FrameId) {
        self.ref_inc(child);
        let node = LayerNode {
            next: None, // 模型以 Vec 头插承载链序；node+8 由 Vec 序承载
            child,
        };
        self.slot_mut(parent).children.insert(0, node);
        self.log.push(FrameEvent::AddChild {
            parent: parent.0,
            child: child.0,
        });
    }

    /// `RemoveChild FUN_6f09c840`：走 +0x1c 链按 node+0xc 匹配 → 节点移除
    /// （LAYERNODE vt 槽0 释放 → FUN_6f04d1f0 池归还，模型以移除承载）。
    pub fn remove_child(&mut self, parent: FrameId, child: FrameId) -> bool {
        let children = &mut self.slot_mut(parent).children;
        if let Some(pos) = children.iter().position(|n| n.child == child) {
            children.remove(pos);
            self.log.push(FrameEvent::RemoveChild {
                parent: parent.0,
                child: child.0,
            });
            true
        } else {
            false
        }
    }

    /// 副对象设值体（FUN_6f0bd7e0 形状：写 face+0x60 / 清 face+0x54 /
    /// 插失效环——环插入为 [`super::layout`] 面语义，此处只落本帧字段）。
    fn face_set_value(&mut self, id: FrameId, value: f32) {
        let face = &mut self.slot_mut(id).face;
        face.value = value;
        face.valid = false;
    }

    /// `CFrame::SetAlpha FUN_6f0a26b0`（次表 slot5）：
    /// `|新 − face+0x60| ≥ ε` 才动作（写值/清有效门/插环），随后走查子链
    /// （this−0x98 = 帧+0x1c）逐子经 +0xb4 次表 slot5 递归传播。
    pub fn set_alpha(&mut self, id: FrameId, value: f32) {
        let current = self.slot(id).face.value;
        if ALPHA_EPS > (value - current).abs() {
            self.log
                .push(FrameEvent::AlphaGateBlocked { frame: id.0, value });
            return;
        }
        self.face_set_value(id, value);
        self.log.push(FrameEvent::AlphaSet { frame: id.0, value });
        // 子链传播：LAYERNODE 链序逐子次表 slot5（+0x14）虚调。
        let children: Vec<FrameId> = self.slot(id).children.iter().map(|n| n.child).collect();
        for c in children {
            self.log.push(FrameEvent::AlphaPropagated {
                from: id.0,
                to: c.0,
            });
            self.set_alpha(c, value);
        }
    }

    /// FDF 定义树侧挂接（FUN_6f071cf0：AUCHILDNODE@+0x40 头插）。
    pub fn def_attach(&mut self, parent: FrameId, child: FrameId) {
        let node = AuChildNode {
            child,
            unmodeled: [0; 3],
        };
        self.slot_mut(parent).def_children.insert(0, node);
        self.log.push(FrameEvent::DefAttach {
            parent: parent.0,
            child: child.0,
        });
    }

    /// nd-dtor（0x6f0a0f00/0x6f097b60/0x6f055de0 链）：复写双 vtable、
    /// +0x148/+0x154 兄弟双链摘除（析构侧）、CLayer 三链摘除、计数释放、
    /// "CFrame.cpp",0x10d 锚。
    pub fn destroy(&mut self, id: FrameId) {
        if !self.alive(id) {
            return;
        }
        // 复写双 vtable（CFrame nd-dtor 入口行为；派生类复写自身表——
        // 模型不动值）；+0x148/+0x154 兄弟双链摘除与 CLayer 三链摘除为
        // 槽表随帧消亡承载；"CFrame.cpp",0x10d 锚在 Destroyed 事件注释面。
        self.log.push(FrameEvent::Destroyed { frame: id.0 });
        self.slots[id.0 as usize].body = None;
    }

    /// 子帧链序（运行时帧树，LAYERNODE 头插序）。
    pub fn children(&self, id: FrameId) -> Vec<FrameId> {
        self.slot(id).children.iter().map(|n| n.child).collect()
    }

    /// 父指针（+0x20）。
    pub fn parent(&self, id: FrameId) -> Option<FrameId> {
        self.slot(id).parent
    }
}

impl FrameBody {
    /// 可见门控位（+0xb0 & 3；模型以 flags_c 低 2 位承载门控语义源）。
    pub fn visible_gate_bits(&self) -> u32 {
        self.flags_c & 3
    }
}

// ─────────────────────────
// 定义树 → 帧对象树（FUN_6f071cf0 装载侧）
// ─────────────────────────

/// 定义树投影节点（[`FrameTree`] 的轻量形状：Frame/Element→帧；Layer=声明
/// 容器**非 CFrame**（E-0116 明记），折叠提升——其帧子挂最近帧祖先。折叠为
/// 工程最小闭合选择（Layer 子帧在运行时树的宿主归属未逐体取证），登记沿留）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefNode {
    /// FDF 类型串（`Frame` 类型 / `Texture`/`String` 元素类名；Layer 折叠后为 `None`）。
    pub fdf_kind: Option<String>,
    pub name: Option<String>,
    pub children: Vec<DefNode>,
}

/// [`FrameTree`] 节点 → 投影（Layer 折叠；Frame/Element 保留原名原类型）。
pub fn def_node_from_tree(tree: &FrameTree, id: super::tree::NodeId) -> DefNode {
    use super::tree::NodeKind;
    let node = tree.node(id).expect("定义树节点存在");
    let (kind, name, keep) = match &node.kind {
        NodeKind::Frame { frame_type } => (Some(frame_type.clone()), node.name.clone(), true),
        NodeKind::Element(k) => (Some(k.as_str().to_string()), node.name.clone(), true),
        NodeKind::Layer => (None, node.name.clone(), false),
    };
    let mut out = DefNode {
        fdf_kind: keep.then_some(kind).flatten(),
        name,
        children: Vec::new(),
    };
    for &child in &node.children {
        let sub = def_node_from_tree(tree, child);
        if sub.fdf_kind.is_none() {
            // Layer 折叠：帧孙提升为本帧子（多层连续折叠同形递归）。
            out.children.extend(sub.children);
        } else {
            out.children.push(sub);
        }
    }
    out
}

impl FrameArena {
    /// 从定义树投影构建帧对象树（FDF 装载链模型）：逐节点构造链
    /// [`FrameArena::frame_new`]（父=帧祖先）→ 名字登记 → 定义树侧挂接
    /// （FUN_6f071cf0：AUCHILDNODE 头插）。返回根帧。
    ///
    /// 帧构造取 CFrame 基线双表（屏/控件派生类工厂传各自主/次表——见
    /// `glue::vtables`/`glue::controls`；FDF 类型→运行时类的路由在工厂侧）。
    pub fn build_from_defs(&mut self, root: &DefNode) -> FrameId {
        let kind = root.fdf_kind.clone().unwrap_or_default();
        let id = self.frame_new(
            None,
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            root.name.as_deref(),
        );
        self.slot_mut(id).fdf_kind = Some(kind);
        if let Some(name) = &root.name {
            self.register_child_name(name, id);
        }
        for child in &root.children {
            self.build_child(id, child);
        }
        id
    }

    /// 在既有父帧下挂定义树投影子树（屏对象根=CScreenFrame 族帧，FDF 子帧
    /// 挂其下；FUN_6f071cf0 定义树侧挂 + 运行时 SetParent 同工位）。返回
    /// 顶层新帧（Layer 折叠节点不产生新帧）。
    pub fn attach_defs(&mut self, parent: FrameId, node: &DefNode) -> Vec<FrameId> {
        let mut out = Vec::new();
        for child in &node.children {
            let id = self.build_child(parent, child);
            if id != parent {
                out.push(id);
            }
        }
        out
    }

    fn build_child(&mut self, parent: FrameId, node: &DefNode) -> FrameId {
        // Layer 折叠（fdf_kind=None）：不建帧，子提升挂最近帧祖先（E-0116：
        // Layer 声明容器非 CFrame）。
        if node.fdf_kind.is_none() {
            for child in &node.children {
                self.build_child(parent, child);
            }
            return parent;
        }
        let kind = node.fdf_kind.clone().unwrap_or_default();
        let id = self.frame_new(
            Some(parent),
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            node.name.as_deref(),
        );
        self.slot_mut(id).fdf_kind = Some(kind);
        if let Some(name) = &node.name {
            self.register_child_name(name, id);
        }
        self.def_attach(parent, id);
        for child in &node.children {
            self.build_child(id, child);
        }
        id
    }
}

// ─────────────────────────
// CBattleNetGateways 状态对象（E-0017 事实C）
// ─────────────────────────

/// AUGATEWAY 记录（516B；+4 address[256] / +0x104 ENU[256] 双 0x100 串槽；
/// ZONE int 读序在 address 之后（FUN_6f2ac7b0：token→+4→ZONE int→token→+0x104），
/// **字段偏移未证**——模型不落偏移只落读序值）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuGateway {
    pub address: [u8; targets::AUGATEWAY_SIZE - targets::AUGATEWAY_OFF_ADDRESS],
    pub enu: [u8; targets::AUGATEWAY_SIZE - targets::AUGATEWAY_OFF_ENU],
    /// ZONE 整型（读序第三位；偏移未证）。
    pub zone: i32,
}

impl Default for AuGateway {
    /// 双 0x100 串槽零填充（ctor 形态）。
    fn default() -> Self {
        AuGateway {
            address: [0; targets::AUGATEWAY_SIZE - targets::AUGATEWAY_OFF_ADDRESS],
            enu: [0; targets::AUGATEWAY_SIZE - targets::AUGATEWAY_OFF_ENU],
            zone: 0,
        }
    }
}

/// 池头（4 dword {cap,count,base,粒度}；E-0017/E-0106）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GatewayPool {
    pub cap: u32,
    pub count: u32,
    pub entries: Vec<AuGateway>,
    pub gran: u32,
}

/// CBattleNetGateways 状态对象（0x28B POD；存 CMainMenu+0x4a0；
/// ctor FUN_6f2a67c0 全零构造——非多态纯编译单元，无 RTTI/vtable）。
#[derive(Debug, Clone, PartialEq)]
pub struct BattleNetGateways {
    /// +0x00 VER。
    pub ver: i32,
    /// +0x04 当前网关索引（-1=无）。
    pub selected: i32,
    /// +0x08 池头（bnserver+注册表域）。
    pub bnserver: GatewayPool,
    /// +0x18 第二池头（realms 域）。
    pub realms: GatewayPool,
}

impl Default for BattleNetGateways {
    /// ctor FUN_6f2a67c0 形状：10 dword 全零。
    fn default() -> Self {
        BattleNetGateways {
            ver: 0,
            selected: 0,
            bnserver: GatewayPool::default(),
            realms: GatewayPool::default(),
        }
    }
}

/// 一条网关语料（解析器 [`targets::INI_PARSER`] 读序投影：VER/ZONE 走
/// [`targets::INI_READ_INT`]、地址/ENU 走 [`targets::INI_READ_STR`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewayEntry {
    pub address: String,
    pub zone: i32,
    pub enu: String,
}

impl BattleNetGateways {
    /// INI 装载入口模型（FUN_6f2f0810 ret 8 形状）：装载域打开 →
    /// [`targets::INI_PARSER`] 解析 → VER≥[`targets::VER_GATE`] 门 →
    /// 入池（source=0→bnserver 池 / 1→realms 池）。门未过=拒绝不落池。
    pub fn load_ini(&mut self, source: u32, ver: i32, entries: &[GatewayEntry]) -> bool {
        let passed = ver >= targets::VER_GATE;
        self.ver = ver;
        if !passed {
            return false;
        }
        let pool = match source {
            targets::SRC_BNSERVER => &mut self.bnserver,
            _ => &mut self.realms,
        };
        Self::load_into(pool, entries);
        true
    }

    /// 注册表装载模型（FUN_6f2f08a0 两段式 Ordinal_421 惯用法之后）：解码
    /// 得 VER + 条目序列（blob 逐字段机制/CDataStore 侧=残沿，模型收解码
    /// 结果），VER 门同源，入 bnserver+注册表域池。返回门通过与否。
    pub fn load_registry(&mut self, ver: i32, entries: &[GatewayEntry]) -> bool {
        let passed = ver >= targets::VER_GATE;
        self.ver = ver;
        if !passed {
            return false;
        }
        Self::load_into(&mut self.bnserver, entries);
        true
    }

    fn load_into(pool: &mut GatewayPool, entries: &[GatewayEntry]) {
        for e in entries {
            let mut g = AuGateway::default();
            let bytes = e.address.as_bytes();
            let n = bytes.len().min(g.address.len());
            g.address[..n].copy_from_slice(&bytes[..n]);
            let bytes = e.enu.as_bytes();
            let n = bytes.len().min(g.enu.len());
            g.enu[..n].copy_from_slice(&bytes[..n]);
            g.zone = e.zone;
            pool.entries.push(g);
            pool.count += 1;
        }
    }
}

// ─────────────────────────
// 残沿登记（不实现，e0017.md 沿留原样）
// ─────────────────────────

/// 残沿清单（e0017.md 增补段未决原样；实现面不触碰）。
pub mod residual {
    /// ① CFrame +0x148/+0x154 两对链表头消费方（收窄：非帧树子容器；
    /// 本面闭合析构摘链侧）。
    pub const SIBLING_CHAIN_CONSUMERS: [usize; 2] = [0x148, 0x154];
    /// ② CLayer+0x78 第二对链表头消费方。
    pub const CLAYER_CHAIN2_CONSUMER: usize = 0x78;
    /// ③ FUN_6f2e2fc0 体（重载配套注册表通道）。
    pub const INI_RELOAD_REGISTRY_PATH: u32 = 0x6f2e_2fc0;
    /// ④ 6f2f0860 的 param_2 与 6f18b1c0 直接解析变体域语义。
    pub const INI_THIRD_ENTRY_PARAM2_UNRESOLVED: u32 = 0x6f2f_0860;
    /// ⑤ CFrame ctor 6f0bc420（GS cookie 子）与拆卸带逐体。
    pub const CFRAME_GS_CTOR: u32 = 0x6f0b_c420;
    /// AddChild 通知体与条件重排（E-0017 残沿⑤前半）。
    pub const ADD_CHILD_NOTIFY_BODY: u32 = 0x6f09_c7e0;
    /// 通知 fade/blob 计数位（+0x178/+0x17c/+0x188 置 1 语义）。
    pub const NOTIFY_FADE_FIELDS: [usize; 3] = [0x178, 0x17c, 0x188];
    /// Storm provider 表（0x15041000-0x15041030 thunk 逐项身份）。
    pub const STORM_PROVIDER_TABLE: (usize, usize) = (0x1504_1000, 0x1504_1030);
    /// Ordinal_421 flags bit7（0x80 自身位未在解码窗消费）。
    pub const ORDINAL_421_FLAG_BIT7: u32 = 0x80;
    /// 注册表 blob 第二 int（**已证·勘正** e0017v 事实V-B：=网关选中索引
    /// 初值→对象+0x04，非计数；常量名保留历史，语义以注释为准）。
    pub const REGISTRY_BLOB_SECOND_INT: &str = "local_250=INTSTR02→对象+0x04 选中索引";
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 构造链事件序（TRefCnt→CObserver→CLayer→CFrame；E-0017 事实A）。
    #[test]
    fn ctor_chain_event_order() {
        let mut a = FrameArena::new();
        let root = a.frame_new(
            None,
            9,
            0x2a,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            None,
        );
        assert_eq!(
            a.log,
            vec![
                FrameEvent::ObserverInit,
                FrameEvent::LayerInit {
                    arg_a: 9,
                    arg_b: 0x2a
                },
                FrameEvent::FrameInit {
                    vt_main: targets::CFRAME_VT_MAIN,
                    vt_sub: targets::CFRAME_VT_SUB
                },
            ]
        );
        assert_eq!(a.body(root).ctor_arg_a, 9);
        assert_eq!(a.body(root).ctor_arg_b, 0x2a);
    }

    /// 带父构造：SetParent 全序 + alpha 继承（父 +0x114 → 自身 face）。
    #[test]
    fn ctor_with_parent_inherits_alpha_and_refs() {
        let mut a = FrameArena::new();
        let p = a.frame_new(
            None,
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            None,
        );
        a.log.clear();
        a.set_alpha(p, 0.75);
        a.log.clear();
        let c = a.frame_new(
            Some(p),
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            None,
        );
        // 事件序（跳过 ctor 三段 ObserverInit/LayerInit/FrameInit）：
        // LayerTailSetParent → RefTransfer(父++) → SetParent → RefTransfer(子++)
        // → AddChild → AlphaInherited。
        let tail = &a.log[3..];
        assert!(matches!(tail[0], FrameEvent::LayerTailSetParent { .. }));
        assert!(matches!(tail[1], FrameEvent::RefTransfer { delta: 1, .. }));
        assert!(matches!(
            tail[2],
            FrameEvent::SetParent {
                new: Some(_),
                old: None,
                ..
            }
        ));
        assert!(matches!(tail[4], FrameEvent::AddChild { .. }));
        assert!(matches!(
            tail[5],
            FrameEvent::AlphaInherited {
                from: Some(_),
                value: 0.75,
            }
        ));
        assert_eq!(a.body(p).alpha(), 0.75);
        assert_eq!(a.body(c).alpha(), 0.75);
        assert_eq!(a.body(p).refcount, 1);
        assert_eq!(a.body(c).refcount, 1);
        // 运行时树：父的子链头插含 c；父指针 +0x20。
        assert_eq!(a.children(p), vec![c]);
        assert_eq!(a.parent(c), Some(p));
    }

    /// SetParent 换父：旧父 RemoveChild+计数--、新父计数++（TRefCnt 交接）。
    #[test]
    fn set_parent_retransfer() {
        let mut a = FrameArena::new();
        let p1 = a.frame_new(
            None,
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            None,
        );
        let p2 = a.frame_new(
            None,
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            None,
        );
        let c = a.frame_new(
            Some(p1),
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            None,
        );
        a.log.clear();
        a.set_parent(c, Some(p2));
        assert!(matches!(
            a.log.iter().find(|e| matches!(e, FrameEvent::RemoveChild { .. })),
            Some(FrameEvent::RemoveChild { parent, child })
                if *parent == p1.0 && *child == c.0
        ));
        assert!(!a.alive(p1), "旧父计数归零释放");
        assert_eq!(a.children(p2), vec![c]);
        assert_eq!(a.body(p2).refcount, 1);
    }

    /// 引用计数归零 → 虚槽0 释放（帧消亡，句柄悬空）。
    #[test]
    fn refcount_zero_releases() {
        let mut a = FrameArena::new();
        let p = a.frame_new(
            None,
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            None,
        );
        let c = a.frame_new(
            Some(p),
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            None,
        );
        assert!(a.alive(c));
        // 释放父（其上子引用已随 set_parent 挂 1）：父计数 1→0 → ReleasedAtZero。
        assert!(a.ref_dec(p));
        assert!(!a.alive(p));
        assert!(matches!(a.log.last(), Some(FrameEvent::Destroyed { .. })));
        // 子仍存活（自身计数 1 来自 AddChild 交接）。
        assert!(a.alive(c));
    }

    /// SetAlpha：ε 门 + 子帧传播递归（E-0017 增补② FUN_6f0a26b0 语义）。
    #[test]
    fn set_alpha_gate_and_propagation() {
        let mut a = FrameArena::new();
        let root = a.frame_new(
            None,
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            None,
        );
        let c1 = a.frame_new(
            Some(root),
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            None,
        );
        let c2 = a.frame_new(
            Some(root),
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            None,
        );
        a.set_alpha(root, 1.0);
        a.log.clear();
        // ε 内（< 2^-22）不动作。
        a.set_alpha(root, 1.0 + 1e-9);
        assert!(matches!(a.log[0], FrameEvent::AlphaGateBlocked { .. }));
        // 超门：设值 + 逐子传播（头插序 c2 先于 c1）。
        a.set_alpha(root, 0.25);
        let propagated: Vec<(u32, u32)> = a
            .log
            .iter()
            .filter_map(|e| match e {
                FrameEvent::AlphaPropagated { from, to } => Some((*from, *to)),
                _ => None,
            })
            .collect();
        assert_eq!(propagated, vec![(root.0, c2.0), (root.0, c1.0)]);
        assert_eq!(a.body(c1).alpha(), 0.25);
        assert_eq!(a.body(c2).alpha(), 0.25);
        assert!(!a.body(root).face.valid, "SetAlpha 清有效门（face+0x54=0）");
    }

    /// 名字查子帧：纯查未命中返 None；登记后命中（E-0163 ①定案语义；
    /// 帧构造不自动登记——建入端调用方全景未证=E-0166 未决⑤）。
    #[test]
    fn find_child_pure_query() {
        let mut a = FrameArena::new();
        assert_eq!(a.find_child("Nope"), None);
        let f = a.frame_new(
            None,
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            Some("SinglePlayerButton"),
        );
        assert_eq!(
            a.find_child("SinglePlayerButton"),
            None,
            "未登记不命中（纯查不建入）"
        );
        a.register_child_name("SinglePlayerButton", f);
        assert_eq!(a.find_child("SinglePlayerButton"), Some(f));
        // 同名重登记（GetOrAdd 在位复用语义）。
        let g = a.frame_new(
            None,
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            None,
        );
        a.register_child_name("SinglePlayerButton", g);
        assert_eq!(a.find_child("SinglePlayerButton"), Some(g));
    }

    /// 定义树→帧对象树：双层挂接（LAYERNODE 运行时树 / AUCHILDNODE 定义树）
    /// 与 Layer 折叠。
    #[test]
    fn build_from_defs_two_layer_attach() {
        let defs = DefNode {
            fdf_kind: Some("FRAME".into()),
            name: Some("MainMenuFrame".into()),
            children: vec![
                DefNode {
                    fdf_kind: Some("SPRITE".into()),
                    name: Some("WarCraftIIILogo".into()),
                    children: vec![],
                },
                DefNode {
                    fdf_kind: None, // Layer 折叠
                    name: Some("ControlLayer".into()),
                    children: vec![DefNode {
                        fdf_kind: Some("GLUETEXTBUTTON".into()),
                        name: Some("OptionsButton".into()),
                        children: vec![],
                    }],
                },
            ],
        };
        let mut a = FrameArena::new();
        let root = a.build_from_defs(&defs);
        let logo = a.find_child("WarCraftIIILogo").unwrap();
        let button = a.find_child("OptionsButton").unwrap();
        // 运行时树：按钮父=根（Layer 折叠提升）。
        assert_eq!(a.parent(button), Some(root));
        assert_eq!(a.parent(logo), Some(root));
        // 定义树侧挂：根 +0x40 链头插序（后挂在前：按钮后挂 → 头位）。
        let def_children: Vec<u32> = a
            .body(root)
            .def_children
            .iter()
            .map(|n| n.child.0)
            .collect();
        assert_eq!(def_children, vec![button.0, logo.0]);
        // 类型串记录（工厂路由输入）。
        assert_eq!(a.body(button).fdf_kind.as_deref(), Some("GLUETEXTBUTTON"));
        assert_eq!(a.body(root).fdf_kind.as_deref(), Some("FRAME"));
    }

    /// 可见性 0x40 位父辈继承（父链含 8 位 → 子 flags_c |= flags_10|0x40）。
    #[test]
    fn visibility_bit_inheritance() {
        let mut a = FrameArena::new();
        let p = a.frame_new(
            None,
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            None,
        );
        a.body_mut(p).flags_c = 8;
        let c = a.frame_new(
            Some(p),
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            None,
        );
        a.body_mut(c).flags_10 = 0x2;
        // 触发再挂接继承（SetParent 路径）。
        let p2 = a.frame_new(
            None,
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            None,
        );
        a.body_mut(p2).flags_c = 8;
        a.set_parent(c, Some(p2));
        assert_eq!(a.body(c).flags_c & 0x40, 0x40);
        assert_eq!(a.body(c).flags_c & 0x2, 0x2);
    }

    /// CBattleNetGateways：装载序（注册表→bnserver→realms 无条件）与 VER 门。
    #[test]
    fn gateways_load_sequence_and_ver_gate() {
        // CMainMenu ctor 装配序模型：①注册表优先→②返回 0 才 bnserver→③realms 无条件。
        let mut gw = BattleNetGateways::default();
        let reg_ok = gw.load_registry(
            1001,
            &[GatewayEntry {
                address: "uswest.battle.net".into(),
                zone: 1,
                enu: "USEast".into(),
            }],
        );
        let bn_ok = !reg_ok;
        let _ = gw.load_ini(targets::SRC_BNSERVER, 1001, &[]);
        let realms_ok = gw.load_ini(
            targets::SRC_REALMS,
            1001,
            &[GatewayEntry {
                address: "localhost".into(),
                zone: 0,
                enu: "Local".into(),
            }],
        );
        assert!(reg_ok);
        assert!(
            !bn_ok,
            "注册表成功则跳过 bnserver INI（E-0017 事实C 装载序）"
        );
        assert!(realms_ok, "realms 无条件装载");
        assert_eq!(gw.bnserver.count, 1);
        assert_eq!(gw.realms.count, 1);
        // VER 门：< 1001 拒绝。
        let mut gw2 = BattleNetGateways::default();
        assert!(!gw2.load_registry(1000, &[]));
        assert!(!gw2.load_ini(targets::SRC_BNSERVER, 0x3e8, &[]));
        // 门通过边界：恰 0x3e9。
        let mut gw3 = BattleNetGateways::default();
        assert!(gw3.load_ini(targets::SRC_BNSERVER, targets::VER_GATE, &[]));
    }
}
