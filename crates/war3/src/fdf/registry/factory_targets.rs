//! E-0225 FDF 工厂静态面（WRAPPER/ASSEMBLY_DISPATCH 双 39 槽+TYPE_CTOR_ROWS 33 行+掩码合成）。

// ---- 事实①（被调通道/构造体直调计数锚） ----
/// 按槽工厂调用体（=frametype::SLOT_FACTORY_CALLER，同一锚双面）。
pub const SLOT_CALL_BODY: u32 = 0x6f07_8a00;
/// 默认/兜底工厂（33 注册厂之外唯一第四层；零直调集合成员）。
pub const DEFAULT_FACTORY: u32 = 0x6f07_3bc0;
/// 主表基址（=frametype::TABLE_VA）。
pub const MAIN_TABLE: u32 = 0x6f95_6ee8;
/// 槽 0 工厂字段=PTR_FUN_6f956eec（FUN_6f078a00 槽读式基址）。
pub const FACTORY_FIELD_TABLE: u32 = 0x6f95_6eec;
/// 主表注册型数。
pub const MAIN_TABLE_TYPES: usize = 33;
/// BASE 构造体及其全库直调计数（探针 D 节 E8 扫描；调用点=工厂带+父构造链）。
pub const BASE_CTOR: u32 = 0x6f06_f570;
pub const BASE_CTOR_DIRECT_CALLS: usize = 5;
/// FRAME 构造体（+0x100 清零执行者）及其直调计数。
pub const FRAME_CTOR: u32 = 0x6f06_f750;
pub const FRAME_CTOR_DIRECT_CALLS: usize = 8;
/// SIMPLEFRAME 构造体（SIMPLE 族根构造；根=BASE 不经 FRAME）及其直调计数。
pub const SIMPLEFRAME_CTOR: u32 = 0x6f06_fbf0;
pub const SIMPLEFRAME_CTOR_DIRECT_CALLS: usize = 5;
/// CONTROL/BUTTON 共用构造体（写入字面 4=CONTROL 位；BUTTON 无 own 位）。
pub const CONTROL_CTOR: u32 = 0x6f07_fe00;
pub const CONTROL_CTOR_DIRECT_CALLS: usize = 15;
/// TEXTBUTTON 构造体（额外置 BUTTON 位 8 | 自身位 0x100）。
pub const TEXTBUTTON_CTOR: u32 = 0x6f08_3ed0;
/// SIMPLEMESSAGEFRAME 构造体（无 own 位可置——事实⑦根源）。
pub const SIMPLEMESSAGEFRAME_CTOR: u32 = 0x6f08_e0d0;

/// def 节点字段：+0x48 位掩码（构造链 OR 写入）/ +0x2c 类型 id（BASE 构造存
/// param_1）——E-0027 相容检查两字段同源。
pub const DEF_OFF_TYPE_BITS: usize = 0x48;
pub const DEF_OFF_TYPE_ID: usize = 0x2c;
/// BASE 节点尺寸 0x50（不含 +0x100）/ COMPLEX 节点 0x104（恰含）——
/// 位 0x2 门=「有 +0x100 字段」的存在性守卫（字节级自洽）。
pub const BASE_NODE_SIZE: usize = 0x50;
pub const COMPLEX_NODE_SIZE: usize = 0x104;
/// FRAME 构造清零 dword 序号：`in_ECX[0x40]=0` → 字节偏移 0x100（事实②初始化）。
pub const FRAME_CTOR_ZERO_DWORD: usize = 0x40;

// ---- 事实②（桥接链锚；E-0052 未决②收口/E-0059 未决⑤⑥收口） ----
/// +0x100 读方唯一 `FUN_6f090750`（空则惰性→(*builder)(param_2)→装配走查）。
pub const WRAP_READER: u32 = 0x6f09_0750;
/// 读方读取的构建器槽偏移：this+0x100（this=FUN_6f06aef0 名查节点）；
/// 与 E-0173 `IFD_OFF_GLUE_FACTORY` 同一偏移（装入/读取两侧同槽）。
pub const WRAP_SLOT_OFF: usize = 0x100;
/// FUN_6f090750 callers 恰四（job A）。
pub const WRAP_READER_CALLERS: [u32; 4] = [0x6f09_09c0, 0x6f09_4510, 0x6f09_57b0, 0x6f09_5cb0];
/// SetScreen 就绪门（FUN_6f06aef0 取名查节点→obj+0x48&2→FUN_6f090750；E-0059）。
pub const SETSCREEN_GATE: u32 = 0x6f09_09c0;
/// FRAMEHASHNODE 名查体（Ordinal_590 哈希/+0x1c 桶/+0x24 掩码/Ordinal_508 复核
/// →返节点本体）——E-0059 未决⑤收口：对象=名查节点，就绪位=def+0x48 位 1。
pub const NAME_LOOKUP: u32 = 0x6f06_aef0;
/// 空槽惰性解析体（raw 体在库：具名命中→*out=+0x1c、返+0x18；未中→包装表）。
pub const LAZY_RESOLVER: u32 = 0x6f09_0e30;
/// 具名模板哈希查（FUN_6f090e30 命中分支）。
pub const NAMED_TEMPLATE_LOOKUP: u32 = 0x6f09_2050;
/// 当前模板名取值（惰性入口 FUN_6f0516f0）。
pub const CURRENT_TEMPLATE_NAME: u32 = 0x6f05_16f0;
/// 具名模板节点：返值偏移 +0x18 / builder 出参偏移 +0x1c。
pub const NAMED_NODE_RET_OFF: usize = 0x18;
pub const NAMED_NODE_OUT_OFF: usize = 0x1c;
/// 建成后装配走查器（0x6f95a4a0[obj+0x2c] 按型分发，E-0168/E-0188）。
pub const ASSEMBLY_WALKER: u32 = 0x6f09_5a50;
/// 装配分发表基址（39 槽；[27..32] 恒空洞，[33..38] SIMPLE 族续段）。
pub const ASSEMBLY_DISPATCH_TABLE: u32 = 0x6f95_a4a0;
/// 分发索引字段：obj+0x2c（=def+0x2c 类型 id 同源）。
pub const ASSEMBLY_DISPATCH_ENTRY_OFF: usize = 0x2c;
/// 槽55(+0xdc) FDF 初始化 / 槽54(+0xd8)(1) 失败卸载（E-0008 切屏同槽三角自洽）。
pub const SLOT55_INIT_OFF: usize = 0xdc;
pub const SLOT54_UNLOAD_OFF: usize = 0xd8;
/// MENU 装配函数 FUN_6f094510（0 基槽 20；摘要「[21]」转写偏差见段注记）。
pub const MENU_ASSEMBLY: u32 = 0x6f09_4510;
/// MENU 装配在装配分发表的 0 基槽位（活档 0x6f95a4a0+20*4=0x6f094510）。
pub const MENU_ASSEMBLY_SLOT: usize = 20;
/// FRAME 装配函数 FUN_6f092a90（0 基槽 1；批量走查 FUN_6f0957b0 的 caller）。
pub const FRAME_ASSEMBLY: u32 = 0x6f09_2a90;
pub const FRAME_ASSEMBLY_SLOT: usize = 1;
/// 批量走查器（+0x44 子链逐 def+0x48&2 门→FUN_6f090750）。
pub const BATCH_WALKER: u32 = 0x6f09_57b0;
/// 同带走查器（callers 带=0x6f095xxx 同带）。
pub const SAME_BAND_WALKER: u32 = 0x6f09_5cb0;
/// 子帧链字段 def+0x44（批量走查遍历起点）与门掩码 def+0x48&2。
pub const CHILD_CHAIN_OFF: usize = 0x44;
pub const CHILD_GATE_MASK: u32 = 0x2;
/// MENU 装配内三门：+0x128（装配走查+0x168 载荷）/+0x12c、+0x130（两子件经
/// FUN_6f090750 实例化→FUN_6f0ac110/0ac160）——+0x12c 通道装配消费实证
/// （E-0173 未决①后半闭合）。
pub const MENU_PAYLOAD_GATE_OFF: usize = 0x128;
pub const MENU_PAYLOAD_OFF: usize = 0x168;
pub const MENU_CHILD_A_OFF: usize = 0x12c;
pub const MENU_CHILD_B_OFF: usize = 0x130;
pub const MENU_CHILD_A_POST: u32 = 0x6f0a_c110;
pub const MENU_CHILD_B_POST: u32 = 0x6f0a_c160;

// ---- 事实④（按型默认包装表） ----
/// DAT_6fb66230 表基址（FUN_6f090e30 未中回退 `*(&DAT_6fb66230+id*4)`）。
pub const WRAPPER_TABLE: u32 = 0x6fb6_6230;
/// 表槽宽 39（0..38；[33..38]=SIMPLE 族运行时 id 续段）。
pub const WRAPPER_TABLE_SLOTS: usize = 39;

// ---- 事实⑤（兜底表） ----
/// TSHashTable&lt;FRAMETYPETAGS,HASHKEY_NONE&gt; 对象基址（vftable 实锚；
/// E-0075 事实②标注勘误候选按档注记）。
pub const FALLBACK_TABLE_OBJ: u32 = 0x6fbb_9050;
/// 桶/掩码全局（对象 +0x1c/+0x24；读侧 FUN_6f0785b0 直读两址）。
pub const FALLBACK_BUCKETS: u32 = 0x6fbb_906c;
pub const FALLBACK_MASK: u32 = 0x6fbb_9074;
/// 空表构造体（raw 体：桶=0、掩码 in_ECX[9]=-1）与读侧体（CMP -1; JZ 短路）。
pub const FALLBACK_CTOR: u32 = 0x6f07_7a90;
pub const FALLBACK_READ_SIDE: u32 = 0x6f07_85b0;
/// 0x6fbb9050 全库 xrefs 恰五址（CRT 桩×2/析构带×2/EH×1；零业务引用）。
pub const FALLBACK_XREFS: [u32; 5] = [
    0x6f00_2900,
    0x6f00_290f,
    0x6f94_34f4,
    0x6f94_3505,
    0x6f8b_2670,
];
/// vftable 模板名实锚（Ghidra 名；E-0075 标注勘误候选按档注记）。
pub const FALLBACK_VFTABLE_NAME: &str = "TSHashTable<FRAMETYPETAGS,HASHKEY_NONE>";

// ---- 事实⑥（重复属性守卫） ----
/// 守卫体 FUN_6f078700；callsite 0x6f078678（`MOV ECX,[EBP+0x14]`）；宿主=
/// Frame 语句 FUN_6f07c2b0；错误面 FUN_6f07fa10（E-0085 在档）。
pub const DUPLICATE_GUARD: u32 = 0x6f07_8700;
pub const DUPLICATE_GUARD_CALLSITE: u32 = 0x6f07_8678;
pub const DUPLICATE_GUARD_HOST: u32 = 0x6f07_c2b0;
pub const DUPLICATE_ERROR_FACE: u32 = 0x6f07_fa10;
/// 行栈副本宽（0x101 dword=count+数组1..4）与段内 dword 偏移。
pub const GUARD_COPY_DWORDS: usize = 0x101;
pub const GUARD_OFF_COUNT: usize = 0x00;
pub const GUARD_OFF_TOKEN: usize = 0x01;
pub const GUARD_OFF_VALC: usize = 0x41;
pub const GUARD_OFF_VALB: usize = 0x81;
pub const GUARD_OFF_SEEN: usize = 0xc1;
/// 源行（DAT_6fbb898c+4+id*0x430 行内）三数组偏移与条目 valB 偏移。
pub const ROW_OFF_VALC: usize = 0x108;
pub const ROW_OFF_VALB: usize = 0x208;
pub const ROW_OFF_SEEN: usize = 0x308;
pub const ENTRY_OFF_VALB: usize = 0xc;

// ---- 事实⑦（bit==32 别名=全类型通用六条） ----
/// 六条 bit==32 静态条目 token（#164..#169；E-0066 建表器反汇编在档）。
pub const UNIVERSAL_BIT0_TOKENS: [u32; 6] = [0x1a5, 0x16b, 0x1d9, 0x173, 0x174, 0x170];
/// 六条目 fnA 处理器（与 token 同序）。
pub const UNIVERSAL_BIT0_FNA: [u32; 6] = [
    0x6f08_e2f0,
    0x6f08_e260,
    0x6f08_e580,
    0x6f08_e400,
    0x6f08_e510,
    0x6f08_e360,
];

/// DAT_6fb66230 按型默认包装表 39 槽全景（事实④；探针 B 节 v1.1 全 dump，
/// tests/fdf_factory_e0225.rs 活档逐槽对读钉死）。[0]/[2]/[38]=0=真无默认包装；
/// [27..32]=0×6=注册槽 id 空间洞（SIMPLE 族走运行时 id 33..38，未决③推断）。
pub const WRAPPER_TABLE_VALUES: [u32; 39] = [
    0x0000_0000, // [0]  BASE（真无）
    0x6f0a_1760, // [1]  FRAME → Ordinal_401(0x168,"CFrame.cpp",0xe2)→ctor FUN_6f0a0b80
    0x0000_0000, // [2]  CONTROL（真无）
    0x6f08_e670, // [3]  BUTTON（FrameDef.cpp 行48 CButtonFrame）
    0x6f08_ecb0, // [4]  SPRITE（行84 CSpriteFrame）
    0x6f08_ed40, // [5]  MESSAGE（行87 CMessageFrame）
    0x6f08_edd0, // [6]  TEXT（跳板→FUN_6f0a9560 CTextFrame，E-0168 合）
    0x6f08_e700, // [7]  BACKDROP（行51 CBackdropFrame）
    0x6f08_e790, // [8]  TEXTBUTTON（跳板→FUN_6f0b2230 CTextButtonFrame）
    0x6f08_e7a0, // [9]  CHECKBOX（行57 CCheckBox）
    0x6f08_e830, // [10] EDITBOX（CEditBox.h:0xa8→ctor FUN_6f0ae290）
    0x6f08_e8c0, // [11] SLIDER（行63 CSlider）
    0x6f08_e950, // [12] SCROLL（行66 CScrollFrame）
    0x6f08_e9e0, // [13] SCROLLBAR（行69 CScrollBar）
    0x6f08_ea70, // [14] RADIOGROUP（行72 CRadioGroup）
    0x6f08_eb00, // [15] LISTBOXITEM（行75 CListBoxItem）
    0x6f08_eb90, // [16] LISTBOX（行78 CListBox）
    0x6f08_ec20, // [17] STATUSBAR（行81 CStatusBar）
    0x6f08_ee70, // [18] HIGHLIGHT（CHighlightFrame.h:0x47→ctor FUN_6f0a66a0）
    0x6f08_ede0, // [19] MODEL（行93 CModelFrame）
    0x6f08_ef00, // [20] DIALOG（行99 CDialog）
    0x6f08_ef90, // [21] MENU（行102 CMenu）
    0x6f08_f020, // [22] POPUPMENU（行105 CPopupMenu）
    0x6f08_f0b0, // [23] CHATDISPLAY（行108 CChatDisplay）
    0x6f08_f140, // [24] TEXTAREA（行111 CTextArea）
    0x6f08_f1d0, // [25] LISTBUTTON（行114 CListButton）
    0x6f08_f260, // [26] SIMPLETOP（行117 CSimpleTop）
    0x0000_0000, // [27] SIMPLEFRAME（注册槽洞——运行时 id 33）
    0x0000_0000, // [28] SIMPLEGRID（洞——运行时 id 34）
    0x0000_0000, // [29] SIMPLEBUTTON（洞——运行时 id 35）
    0x0000_0000, // [30] SIMPLECHECKBOX（洞——运行时 id 36）
    0x0000_0000, // [31] SIMPLESTATUSBAR（洞——运行时 id 37）
    0x0000_0000, // [32] SIMPLEMESSAGEFRAME（洞——运行时 id 38）
    0x6f08_f2f0, // [33] CSimpleFrame（行121；FUN_6f0b8c00=vftable 直锚）
    0x6f08_f370, // [34] CSimpleGrid（行124）
    0x6f08_f3f0, // [35] CSimpleButton（行127）
    0x6f08_f470, // [36] CSimpleCheckbox（行130）
    0x6f08_f4f0, // [37] CSimpleStatusBar（行133；FUN_6f0bbfa0 链上）
    0x0000_0000, // [38] SIMPLEMESSAGEFRAME 运行时 id——真无默认包装
];

/// 装配分发表 0x6f95a4a0 39 槽全景（事实②装配走查分发面；探针 C 节全 dump，
/// 测试活档对读钉死）。[27..32] 恒空洞；[33..38]=SIMPLE 族运行时 id 续段
/// （E-0188「27+6=33 型」读法勘误候选按档注记：同一索引空间续段，非独立二表）。
pub const ASSEMBLY_DISPATCH_TABLE_VALUES: [u32; 39] = [
    0x6f09_2a80, // [0]
    0x6f09_2a90, // [1]  FRAME 装配
    0x6f09_2c50, // [2]
    0x6f09_2e60, // [3]
    0x6f09_2e70, // [4]
    0x6f09_2f70, // [5]
    0x6f09_2fd0, // [6]
    0x6f09_32b0, // [7]
    0x6f09_3690, // [8]
    0x6f09_3730, // [9]
    0x6f09_37d0, // [10]
    0x6f09_3a60, // [11]
    0x6f09_3c10, // [12]
    0x6f09_3ca0, // [13]
    0x6f09_3e40, // [14]
    0x6f09_3ef0, // [15]
    0x6f09_4010, // [16]
    0x6f09_4110, // [17]
    0x6f09_4210, // [18]
    0x6f09_43d0, // [19]
    0x6f09_4510, // [20] MENU 装配（摘要「[21]」转写偏差，活档为准）
    0x6f09_45a0, // [21]
    0x6f09_46d0, // [22]
    0x6f09_47a0, // [23]
    0x6f09_4840, // [24]
    0x6f09_4920, // [25]
    0x6f09_4960, // [26]
    0x0000_0000, // [27] 空洞
    0x0000_0000, // [28] 空洞
    0x0000_0000, // [29] 空洞
    0x0000_0000, // [30] 空洞
    0x0000_0000, // [31] 空洞
    0x0000_0000, // [32] 空洞
    0x6f09_49b0, // [33] SIMPLE 族运行时 id 续段（0x6f95a524，xrefs 全库空）
    0x6f09_4a00, // [34]
    0x6f09_4a80, // [35]
    0x6f09_4b50, // [36]
    0x6f09_4ba0, // [37]
    0x6f09_4be0, // [38]
];

/// 一条 33 型构造链行（事实③；raw 伪码逐行溯源——OR 字面量与父构造调用序）。
///
/// `chain` = 祖先类型槽位序（先根后叶；其位由各自构造体写入）；`writes` = 本行
/// 构造体执行路径上的 +0x48 OR 字面量（执行序；共用构造体的字面计入共用两行）。
/// 掩码合成见 [`compose_mask`]；掩码终值以 raw 字面合成为准（摘要 SIMPLE 族五行
/// 十六进制转写与 raw 不符，段注记在档）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CtorRow {
    /// 注册槽位 id（0..32；= BASE 构造存 +0x2c 的字面实参）。
    pub slot: usize,
    /// 类型名（主表名，E-0015/E-0030）。
    pub name: &'static str,
    /// 构造体 VA（工厂带内直调目标；BUTTON/CONTROL 共用）。
    pub ctor_va: u32,
    /// 祖先构造链（槽位序；SIMPLE 族根=BASE 不经 FRAME）。
    pub chain: &'static [usize],
    /// 本构造体 OR 字面量（执行序）。
    pub writes: &'static [u32],
}

/// 33 型构造链全表（事实③；链/字面=job A+B 32 体 raw 伪码逐行溯源）。
pub const TYPE_CTOR_ROWS: [CtorRow; 33] = [
    CtorRow {
        slot: 0,
        name: "BASE",
        ctor_va: 0x6f06_f570,
        chain: &[],
        writes: &[0x1],
    },
    CtorRow {
        slot: 1,
        name: "FRAME",
        ctor_va: 0x6f06_f750,
        chain: &[0],
        writes: &[0x2],
    },
    CtorRow {
        slot: 2,
        name: "CONTROL",
        ctor_va: 0x6f07_fe00,
        chain: &[0, 1, 4],
        writes: &[0x4],
    },
    CtorRow {
        slot: 3,
        name: "BUTTON",
        ctor_va: 0x6f07_fe00,
        chain: &[0, 1, 4],
        writes: &[0x4],
    },
    CtorRow {
        slot: 4,
        name: "SPRITE",
        ctor_va: 0x6f08_0e50,
        chain: &[0, 1],
        writes: &[0x10],
    },
    CtorRow {
        slot: 5,
        name: "MESSAGE",
        ctor_va: 0x6f08_1200,
        chain: &[0, 1],
        writes: &[0x20],
    },
    CtorRow {
        slot: 6,
        name: "TEXT",
        ctor_va: 0x6f08_1530,
        chain: &[0, 1, 4, 2],
        writes: &[0x40],
    },
    CtorRow {
        slot: 7,
        name: "BACKDROP",
        ctor_va: 0x6f08_2490,
        chain: &[0, 1, 19],
        writes: &[0x80],
    },
    CtorRow {
        slot: 8,
        name: "TEXTBUTTON",
        ctor_va: 0x6f08_3ed0,
        chain: &[0, 1, 4, 2],
        writes: &[0x8, 0x100],
    },
    CtorRow {
        slot: 9,
        name: "CHECKBOX",
        ctor_va: 0x6f08_4340,
        chain: &[0, 1, 4, 2],
        writes: &[0x200],
    },
    CtorRow {
        slot: 10,
        name: "EDITBOX",
        ctor_va: 0x6f08_48f0,
        chain: &[0, 1, 4, 2],
        writes: &[0x400],
    },
    CtorRow {
        slot: 11,
        name: "SLIDER",
        ctor_va: 0x6f08_5530,
        chain: &[0, 1, 4, 2],
        writes: &[0x800],
    },
    CtorRow {
        slot: 12,
        name: "SCROLL",
        ctor_va: 0x6f08_5e10,
        chain: &[0, 1],
        writes: &[0x1000],
    },
    CtorRow {
        slot: 13,
        name: "SCROLLBAR",
        ctor_va: 0x6f08_6110,
        chain: &[0, 1, 4, 2, 11],
        writes: &[0x2000],
    },
    CtorRow {
        slot: 14,
        name: "RADIOGROUP",
        ctor_va: 0x6f08_6930,
        chain: &[0, 1, 4, 2],
        writes: &[0x4000],
    },
    CtorRow {
        slot: 15,
        name: "LISTBOXITEM",
        ctor_va: 0x6f08_7ee0,
        chain: &[0, 1, 4, 2, 6],
        writes: &[0x8000],
    },
    CtorRow {
        slot: 16,
        name: "LISTBOX",
        ctor_va: 0x6f08_8380,
        chain: &[0, 1, 4, 2],
        writes: &[0x10000],
    },
    CtorRow {
        slot: 17,
        name: "STATUSBAR",
        ctor_va: 0x6f08_9ff0,
        chain: &[0, 1, 4],
        writes: &[0x20000],
    },
    CtorRow {
        slot: 18,
        name: "HIGHLIGHT",
        ctor_va: 0x6f08_a540,
        chain: &[0, 1],
        writes: &[0x40000],
    },
    CtorRow {
        slot: 19,
        name: "MODEL",
        ctor_va: 0x6f08_af40,
        chain: &[0, 1],
        writes: &[0x80000],
    },
    CtorRow {
        slot: 20,
        name: "DIALOG",
        ctor_va: 0x6f08_b1a0,
        chain: &[0, 1],
        writes: &[0x100000],
    },
    CtorRow {
        slot: 21,
        name: "MENU",
        ctor_va: 0x6f08_b7d0,
        chain: &[0, 1, 4, 2],
        writes: &[0x200000],
    },
    CtorRow {
        slot: 22,
        name: "POPUPMENU",
        ctor_va: 0x6f08_c150,
        chain: &[0, 1, 4, 2],
        writes: &[0x400000],
    },
    CtorRow {
        slot: 23,
        name: "CHATDISPLAY",
        ctor_va: 0x6f08_c810,
        chain: &[0, 1, 4, 2],
        writes: &[0x800000],
    },
    CtorRow {
        slot: 24,
        name: "TEXTAREA",
        ctor_va: 0x6f08_ce40,
        chain: &[0, 1, 4, 2],
        writes: &[0x1000000],
    },
    CtorRow {
        slot: 25,
        name: "LISTBUTTON",
        ctor_va: 0x6f08_d420,
        chain: &[0, 1, 4, 2],
        writes: &[0x2000000],
    },
    CtorRow {
        slot: 26,
        name: "SIMPLETOP",
        ctor_va: 0x6f08_d5a0,
        chain: &[0, 1],
        writes: &[0x4000000],
    },
    CtorRow {
        slot: 27,
        name: "SIMPLEFRAME",
        ctor_va: 0x6f06_fbf0,
        chain: &[0],
        writes: &[0x8000000],
    },
    CtorRow {
        slot: 28,
        name: "SIMPLEGRID",
        ctor_va: 0x6f08_d630,
        chain: &[0, 27],
        writes: &[0x10000000],
    },
    CtorRow {
        slot: 29,
        name: "SIMPLEBUTTON",
        ctor_va: 0x6f08_d7e0,
        chain: &[0, 27],
        writes: &[0x20000000],
    },
    CtorRow {
        slot: 30,
        name: "SIMPLECHECKBOX",
        ctor_va: 0x6f08_ddb0,
        chain: &[0, 27, 29],
        writes: &[0x40000000],
    },
    CtorRow {
        slot: 31,
        name: "SIMPLESTATUSBAR",
        ctor_va: 0x6f08_df70,
        chain: &[0, 27],
        writes: &[0x80000000],
    },
    CtorRow {
        slot: 32,
        name: "SIMPLEMESSAGEFRAME",
        ctor_va: 0x6f08_e0d0,
        chain: &[0, 27],
        writes: &[],
    },
];

/// 掩码合成规则（事实③）：链槽位位（`1<<(槽位&0x1f)`，E-0027 相容检查同式）∪
/// 体内 OR 字面量。BASE 位 0 恒在（别名机制前提，事实⑦）。
pub fn compose_mask(chain: &[usize], writes: &[u32]) -> u32 {
    let mut m = 0u32;
    for &s in chain {
        m |= 1u32.wrapping_shl((s as u32) & 31);
    }
    for &w in writes {
        m |= w;
    }
    m
}

/// 一行的 +0x48 掩码终值（[`TYPE_CTOR_ROWS`] 行）。
pub fn row_mask(row: &CtorRow) -> u32 {
    compose_mask(row.chain, row.writes)
}

/// E-0027 相容检查读式（两字段同源闭合）：`(目标+0x48) & (1<<((目标+0x2c)&0x1f))`
/// 非零即相容。槽位 32 经 `&0x1f` 别名命中位 0——BASE 恒置位 0 ⇒ 恒相容
/// （事实⑦别名机制的相容检查侧）。
pub fn compat_gate(type_bits: u32, type_id: usize) -> bool {
    type_bits & (1u32.wrapping_shl((type_id as u32) & 31)) != 0
}

/// 建表器位过滤别名（事实⑦）：`test mask,1<<(bit&31)`——bit==32 → 1<<0。
/// SIMPLEMESSAGEFRAME（槽 32）无 own 位可置，其条目以本别名落到全体型
/// （BASE 恒置位 0 ⇒ 全类型通用六条）。
pub fn alias_bit(bit: u32) -> u32 {
    1u32.wrapping_shl(bit & 31)
}

/// 包装表槽查询（原式 `*(&DAT_6fb66230+id*4)`）。`Some(0)`=真无默认包装
/// （运行时 id 0/2/38）；`Some(va)`=包装体 VA；`None`=越出 39 槽（id 空间
/// 未决③面——原版读越界，不建模）。
pub fn wrapper_at(runtime_id: usize) -> Option<u32> {
    WRAPPER_TABLE_VALUES.get(runtime_id).copied()
}

/// 注册槽位 → 运行时 id（**表几何强推断=e0225 未决③**：注册槽 0..26 同槽；
/// 27..32 → +6 落 [33..38] 续段。SIMPLE 族运行时 id 写入点未定位，推断仅由
/// 两表几何支撑——调用方不得作已证语义消费）。
pub fn runtime_id_of_registration(reg_slot: usize) -> Option<usize> {
    match reg_slot {
        0..=26 => Some(reg_slot),
        27..=32 => Some(reg_slot + 6),
        _ => None,
    }
}

/// 真无默认包装三型（事实④；E-0052 未决③「8 型」修正=勘误候选①承载）。
pub const TRUE_NO_WRAPPER: [&str; 3] = ["BASE", "CONTROL", "SIMPLEMESSAGEFRAME"];

/// 兜底分支命中判据（事实⑤读侧 `CMP EAX,-1; JZ 跳过`）：掩码==-1 即短路。
/// 活档运行时掩码恒 -1（构造 FUN_6f077a90 写入；静态文件字节=初始化前零态）
/// ⇒ 兜底分支静态永不命中。
pub fn fallback_branch_taken(mask: i32) -> bool {
    mask != -1
}

/// FUN_6f078700 行栈副本模型（事实⑥；0x101 dword=count+数组1..4）。
///
/// - `tokens`（数组1）= 块内已登记 token；
/// - `valc`（数组2，源行 +0x108）= 死列（无消费方，170 条恒 0——如实保留）；
/// - `valb`（数组3，源行 +0x208、条目 +0xc）= 块内可重复旗标（E-0069 未决②
///   修正=勘误候选②承载）；
/// - `seen`（数组4，源行 +0x308 建表器恒 0 写入）= 运行时已出现位图。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttrRowCopy {
    tokens: Vec<u32>,
    valc: Vec<u32>,
    valb: Vec<u32>,
    seen: Vec<u32>,
}

impl AttrRowCopy {
    /// 由源行三列建副本（seen 恒零起——建表器恒 0 写入的运行时起点）。
    /// 三列长度必须一致；空行合法（count=0，守卫恒放行）。
    pub fn new(tokens: Vec<u32>, valc: Vec<u32>, valb: Vec<u32>) -> Self {
        assert_eq!(
            tokens.len(),
            valc.len(),
            "数组1/数组2 列长不一致（0x101 dword 副本布局破坏）"
        );
        assert_eq!(
            tokens.len(),
            valb.len(),
            "数组1/数组3 列长不一致（0x101 dword 副本布局破坏）"
        );
        let seen = vec![0u32; tokens.len()];
        Self {
            tokens,
            valc,
            valb,
            seen,
        }
    }

    /// 数组1 长度（=副本 [0] dword）。
    pub fn count(&self) -> usize {
        self.tokens.len()
    }

    /// 数组2 死列只读（无消费方——保留字节事实，不参与判定）。
    pub fn valc(&self) -> &[u32] {
        &self.valc
    }

    /// 数组4 已出现位图只读（运行时状态观测面）。
    pub fn seen(&self) -> &[u32] {
        &self.seen
    }

    /// FUN_6f078700 体（job C raw 伪码逐句）：token 线性查（count 尽→未命中，
    /// 放行）；命中 i：`seen[i]!=0 && valb[i]==0` → 拒（返 false，→FUN_6f07fa10
    /// duplicate 错误面）；否则 `seen[i]=1` 放行（返 true）。
    pub fn duplicate_guard(&mut self, token: u32) -> bool {
        if self.tokens.is_empty() {
            return true;
        }
        let Some(i) = self.tokens.iter().position(|&t| t == token) else {
            return true;
        };
        if self.seen[i] != 0 && self.valb[i] == 0 {
            return false;
        }
        self.seen[i] = 1;
        true
    }
}

/// FUN_6f090e30 惰性解析结果（事实②；raw 体两分支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LazyResolve {
    /// 具名模板 FUN_6f092050 命中：返节点+0x18、*out=节点+0x1c。
    NamedTemplate { ret_node_18: u32, out_node_1c: u32 },
    /// 未中：按型默认包装表 DAT_6fb66230[运行时 id]（值 0=真无默认包装——
    /// 该型 def 不走表默认，e0225 事实②c）。
    DefaultTable(u32),
}

/// FUN_6f090750 读 +0x100 的源（事实②三装入通道的读取侧模型）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrapSource {
    /// +0x100 已装值：GLUE 变体换装（E-0173 [`install_channels`] 通道 a）或
    /// 先前惰性解析结果——读方短路，不走惰性。
    Installed(u32),
    /// +0x100 空：惰性解析（通道 b）。
    Lazy(LazyResolve),
}

/// 读 +0x100 模型（事实②）：已装值短路；空槽走 FUN_6f090e30 两分支。
/// `runtime_id` 越出 39 槽返 `None`（表外 id 空间未决③，不建模）。
pub fn resolve_wrap(
    installed: Option<u32>,
    named_hit: Option<(u32, u32)>,
    runtime_id: usize,
) -> Option<WrapSource> {
    if let Some(va) = installed {
        return Some(WrapSource::Installed(va));
    }
    if let Some((ret18, out1c)) = named_hit {
        return Some(WrapSource::Lazy(LazyResolve::NamedTemplate {
            ret_node_18: ret18,
            out_node_1c: out1c,
        }));
    }
    wrapper_at(runtime_id).map(|v| WrapSource::Lazy(LazyResolve::DefaultTable(v)))
}
