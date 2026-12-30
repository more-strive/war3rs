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

/// E-0334 MENU-EV3 Q6 §X1（docs/evidence/e0334.md）。
/// CTextFrame ctor vtable 钉（§X1.vt：`mov [esi],0x6f95bcbc`@0x6f0ae2cf）。
pub const TEXTFRAME_CTOR_VT: u32 = 0x6f95_bcbc;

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
