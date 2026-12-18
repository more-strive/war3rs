//! 第十五面装配族+CRT 桩带→IG 工厂+CAgent 24 槽+59 槽族（E-0178/E-0173/E-0084 装配链）。
// ---------------------------------------------------------------------------
// 第十五面：E-0178 通用对话框脚本域装配族（刀B，2026-11-12）。
//
// 消费：E-0178 H1（CDialogWar3 装配函数族定案 + 两层包装接线精化）/
// H2（CAgent vt 0x6f950bd0 24 槽逐槽定名，E-0084 未决④ 收口）/H3（网络
// 命令静态表；分发序结论登记，接线面沿留后续刀）/H4（59 槽族同基类判等
// =CDialog 单基类派生，E-0084 未决② 收口）。锚值出处=详情档
// docs/evidence/e0178.md 各节 + 自足摘要 evidence/summaries/e0178-{static,
// bridge}.txt（static §1-§6 / bridge §A1/A2/A4/B/C2/D/E；断言 66/66+51/51）。
//
// 勘误消费（E-0178 勘误候选三则，归归属窗复核处置——本段不代改 E-0084/
// E-0089 旧面）：FUN_6f04d0a0=通用哈希表构造器（全库 3819 个 E8 位点，
// 非脚本对象注册专器）；0x6f28fcf0 非单一装配入口（装配函数族 4 体）；
// 59 槽族=同基类（非平行演化）。上面第十四面之前的旧段（GENERATOR_
// FACTORIES 7 体/「装配入口」单数表述）按 E-0084 原口径保留。
// ---------------------------------------------------------------------------
use super::verify::{mismatch, unreadable};
use super::*;
use crate::pe::PeImage;
use crate::rtti::read_vtable;

/// 0x6f28fcf0 体 8 按名绑定对（E-0178 H1：static §D 名字位点 + bridge §A1
/// 伪码 8 连 `FUN_6f09ef40()`（E-0163 名字哈希查找原语）写
/// `in_ECX[99..0x6a]`）。
///
/// 序对齐判据：§A1 伪码写下标升序（99→0x6a，偏移 0x18c→0x1a8）↔ §D 位点
/// 地址升序（间隔恒 0x12），两组同为体内顺序流——逐对（位点，帧名，偏移）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssemblyBind {
    /// `mov ecx,<名串>` 指令位（static §D 扫描形态）。
    pub site_va: u32,
    /// 子帧名（DialogWar3.fdf 帧名）。
    pub name: &'static str,
    /// 查找结果写入宿主的成员偏移（§A1 伪码写下标×4）。
    pub member_offset: u32,
}

/// 0x6f28fcf0 体 8 绑定（H1「8 个按名绑定」；其中 3 名带 Backdrop 后缀）。
pub const CDIALOG_WAR3_BINDS: [AssemblyBind; 8] = [
    AssemblyBind {
        site_va: 0x6f28_fd54,
        name: "DialogText",
        member_offset: 0x18c,
    },
    AssemblyBind {
        site_va: 0x6f28_fd66,
        name: "DialogIcon",
        member_offset: 0x190,
    },
    AssemblyBind {
        site_va: 0x6f28_fd78,
        name: "DialogButtonOK",
        member_offset: 0x194,
    },
    AssemblyBind {
        site_va: 0x6f28_fd8a,
        name: "DialogButtonYes",
        member_offset: 0x198,
    },
    AssemblyBind {
        site_va: 0x6f28_fd9c,
        name: "DialogButtonNo",
        member_offset: 0x19c,
    },
    AssemblyBind {
        site_va: 0x6f28_fdae,
        name: "DialogButtonOKBackdrop",
        member_offset: 0x1a0,
    },
    AssemblyBind {
        site_va: 0x6f28_fdc0,
        name: "DialogButtonYesBackdrop",
        member_offset: 0x1a4,
    },
    AssemblyBind {
        site_va: 0x6f28_fdd2,
        name: "DialogButtonNoBackdrop",
        member_offset: 0x1a8,
    },
];

/// 兄弟装配体 3 具（E-0178 H1：装配函数族非单一入口；job-d resolve
/// 四位点归属实测——bridge §C2）。
pub const ASSEMBLY_SIBLINGS: [u32; 3] = [0x6f28_ff90, 0x6f29_0210, 0x6f29_02c0];

/// job-d resolve 四位点 → 归属装配体（bridge §C2「resolve 名字带位点归属」）。
pub const ASSEMBLY_RESOLVE_SITES: [(u32, u32); 4] = [
    (0x6f28_ff99, 0x6f28_ff90),
    (0x6f29_0215, 0x6f29_0210),
    (0x6f29_0326, 0x6f29_02c0),
    (0x6f29_0450, 0x6f29_02c0),
];

/// 兄弟体名字带 18 处（static §D 其余位点；归属=每体首位点 resolve +
/// H1 正文点名三变体带；0x6f2902c0 体 12 处由 resolve 定界 0x6f290450 内推带）。
/// 元组：`(归属装配体 VA, 位点 VA, 帧名)`。
pub const ASSEMBLY_SIBLING_NAME_SITES: [(u32, u32, &str); 18] = [
    (0x6f28_ff90, 0x6f28_ff99, "ListScrollBar"),
    (0x6f28_ff90, 0x6f29_0069, "MapListScrollBar"),
    (0x6f28_ff90, 0x6f29_0135, "MapPreferenceScrollBar"),
    (0x6f29_0210, 0x6f29_0215, "ConfirmOKButton"),
    (0x6f29_0210, 0x6f29_0227, "ConfirmCancelButton"),
    (0x6f29_0210, 0x6f29_0239, "OptionsTimeoutValue"),
    (0x6f29_02c0, 0x6f29_0326, "GameplayPanel"),
    (0x6f29_02c0, 0x6f29_0338, "MouseScrollSlider"),
    (0x6f29_02c0, 0x6f29_034a, "MouseScrollDisableCheckBox"),
    (0x6f29_02c0, 0x6f29_035c, "KeyScrollSlider"),
    (0x6f29_02c0, 0x6f29_036e, "TooltipsCheckBox"),
    (0x6f29_02c0, 0x6f29_0380, "HealthBarsCheckBox"),
    (0x6f29_02c0, 0x6f29_0392, "SubgroupCheckBox"),
    (0x6f29_02c0, 0x6f29_03a4, "FormationToggleCheckBox"),
    (0x6f29_02c0, 0x6f29_03b6, "CustomKeysCheckBox"),
    (0x6f29_02c0, 0x6f29_03c8, "GamePortEditBox"),
    (0x6f29_02c0, 0x6f29_03da, "ChatSupportMenu"),
    (0x6f29_02c0, 0x6f29_03ec, "AutosaveReplayCheckBox"),
];

/// 名字带合计（E-0178 H1：static §D 26 处 = 8 绑定 + 兄弟 18）。
pub const ASSEMBLY_NAME_BAND_TOTAL: usize =
    CDIALOG_WAR3_BINDS.len() + ASSEMBLY_SIBLING_NAME_SITES.len();

// ---- 装配期三钮注册（E-0246 批 e 事实①，2026-12-18 MENU-BTNKEY-EV） ----
//
// slot55 装配体 0x6f28fcf0 内三注册站＝`FUN_6f0bf020(ECX=[esi+槽], push 0(事件号)/
// push esi(宿主)/push 1)`——逐钮以事件号 0 直挂宿主（控件标准通道原语硬编键
// 0x40090064==`glue::events::EventChannel::ControlStandard`）。ECX 装载点：首站=
// 守卫链中段 0x6f28fdfc（兼 [esi+0x194] 非零守卫），站 2/3=站间 0x6f28fe50/60
// 重装——Ghidra 伪码把 ECX（钮帧）丢失渲染 `FUN_6f0bf020(0,in_ECX,1)`＝「键
// usercall 伪影」本源（E-0178 §A1 同形解明）。

/// 一条装配期按钮注册站（批 e 事实①）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonRegSite {
    /// `call FUN_6f0bf020` 注册站 VA。
    pub call_va: u32,
    /// ECX（钮帧）装载站 VA（`mov ecx,[esi+member_offset]`）。
    pub ecx_load_va: u32,
    /// 钮帧宿主槽偏移（与 [`CDIALOG_WAR3_BINDS`] 同值单源）。
    pub member_offset: u32,
    /// 注册事件号（push 栈顶第一实参；三站同值 0）。
    pub event_no: u32,
    /// 对应 [`CDIALOG_WAR3_BINDS`] 槽位（2/3/4）。
    pub bind_slot: usize,
}

/// 装配期三钮注册站（站序 OK→Yes→No＝槽位序 2/3/4；批 e 事实①）。
pub const CDIALOG_WAR3_BUTTON_REGS: [ButtonRegSite; 3] = [
    ButtonRegSite {
        call_va: 0x6f28_fe4b,
        ecx_load_va: 0x6f28_fdfc,
        member_offset: 0x194,
        event_no: 0,
        bind_slot: 2,
    },
    ButtonRegSite {
        call_va: 0x6f28_fe5b,
        ecx_load_va: 0x6f28_fe50,
        member_offset: 0x198,
        event_no: 0,
        bind_slot: 3,
    },
    ButtonRegSite {
        call_va: 0x6f28_fe6b,
        ecx_load_va: 0x6f28_fe60,
        member_offset: 0x19c,
        event_no: 0,
        bind_slot: 4,
    },
];

/// 弹窗按钮注册事件号（三站 push 栈顶同值；=slot3 门1 事件码闭环）。
pub const BUTTON_EVENT_NO: u32 = 0;

/// 主帧槽（§A1 伪码 `in_ECX[0x62]`，98×4=0x188）。
pub const CDIALOG_WAR3_MAINFRAME_OFFSET: u32 = 0x188;
/// 帧类型码（§A1 `FUN_6f0a66a0(iVar1,0,0x2ed)`；0x2ed=749，0x2ee=CDialog
/// ——E-0070 相邻档）。
pub const CDIALOG_WAR3_FRAME_TYPE: u32 = 0x2ed;
/// 分配尺寸（§A1 `Ordinal_401(0x2a4,"CDialogWar3.cpp",0x14b,0)`=676B）。
pub const CDIALOG_WAR3_ALLOC_SIZE: u32 = 0x2a4;
/// FDF 档名引用锚（E-0178 H1 引用 E-0007 语料行 24：顶层
/// `Frame "DIALOG" "DialogWar3"` Height 0.2 Width 0.35；不重读 MPQ）。
pub const DIALOGWAR3_FDF_PATH: &str = "UI\\FrameDef\\Glue\\DialogWar3.fdf";
/// 0x6f28fcf0 的唯一 dword 引用位（E-0178 H1：E8 直调零，经指针调用——
/// .rdata 0x6f97723c 处唯一 dword 引用；表属与消费方未逐句，**未决①沿留**）。
pub const CDIALOG_WAR3_PTR_REF_VA: u32 = 0x6f97_723c;

// ---- 两层包装接线（E-0178 H1 精化：CRT 桩带 → InstanceGenerator 全局带） ----

/// CRT 桩（static §4 机械解码，66/66 断言含 10×桩三件套）：每桩 16B 形
/// `call FUN_6f04d0a0`→`push <atexit-thunk>`→`mov dword [全局 IG 对象],
/// <IG vftable>`→`call 0x6f77121f`（atexit 注册）→`pop; ret`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IgStub {
    /// 被包装类名（=GENERATOR_PAIRS 同类行，两面互证）。
    pub class: &'static str,
    /// 桩标记位（static §4 `<--` 行口径）：`mov` 指令 imm32(vt) 字段位。
    pub stub_va: u32,
    /// 静态 InstanceGenerator 全局对象 VA（0x6fbe44xx/.data 带）。
    pub global_va: u32,
    /// IG vftable（=GENERATOR_PAIRS.gen_vt_va；3 槽，≠工厂体）。
    pub ig_vt_va: u32,
    /// atexit thunk VA（0x6f946xxx 带，stride 0x10）。
    pub thunk_va: u32,
}

/// CRT 桩 10 处 ↔ 10 类型静态 InstanceGenerator 全局对象（static §4 表）。
pub const IG_CRT_STUBS: [IgStub; 10] = [
    IgStub {
        class: "CAlliances",
        stub_va: 0x6f00_68bc,
        global_va: 0x6fbe_44c8,
        ig_vt_va: 0x6f96_fe94,
        thunk_va: 0x6f94_6190,
    },
    IgStub {
        class: "CDialogButton",
        stub_va: 0x6f00_6949,
        global_va: 0x6fbe_46b0,
        ig_vt_va: 0x6f97_0e1c,
        thunk_va: 0x6f94_61c0,
    },
    IgStub {
        class: "CQuestItem",
        stub_va: 0x6f00_6b89,
        global_va: 0x6fbe_4650,
        ig_vt_va: 0x6f97_0298,
        thunk_va: 0x6f94_6280,
    },
    IgStub {
        class: "CQuestManager",
        stub_va: 0x6f00_6bb9,
        global_va: 0x6fbe_4638,
        ig_vt_va: 0x6f97_043c,
        thunk_va: 0x6f94_6290,
    },
    IgStub {
        class: "CQuest",
        stub_va: 0x6f00_6be9,
        global_va: 0x6fbe_4680,
        ig_vt_va: 0x6f97_03b0,
        thunk_va: 0x6f94_62a0,
    },
    IgStub {
        class: "CScriptDialogWar3",
        stub_va: 0x6f00_6c49,
        global_va: 0x6fbe_46c8,
        ig_vt_va: 0x6f97_0ea8,
        thunk_va: 0x6f94_62c0,
    },
    IgStub {
        class: "CTimerDialogWar3",
        stub_va: 0x6f00_6cd9,
        global_va: 0x6fbe_4714,
        ig_vt_va: 0x6f97_11f0,
        thunk_va: 0x6f94_62f0,
    },
    IgStub {
        class: "CAllianceEventReg",
        stub_va: 0x6f00_7ab9,
        global_va: 0x6fbe_4c00,
        ig_vt_va: 0x6f97_368c,
        thunk_va: 0x6f94_6830,
    },
    IgStub {
        class: "CDialogButtonEventReg",
        stub_va: 0x6f00_7b79,
        global_va: 0x6fbe_4c48,
        ig_vt_va: 0x6f97_3854,
        thunk_va: 0x6f94_6870,
    },
    IgStub {
        class: "CDialogEventReg",
        stub_va: 0x6f00_7bd9,
        global_va: 0x6fbe_4c78,
        ig_vt_va: 0x6f97_3954,
        thunk_va: 0x6f94_6890,
    },
];

/// atexit 注册族函数（static §4：10 桩尾 `call 0x6f77121f`）。
pub const ATEXIT_REGISTER_VA: u32 = 0x6f77_121f;
/// atexit thunk 带首址（E-0178 H1：0x6f946190 起，stride 0x10；
/// 形=`mov ecx,<全局+4>`+`jmp <IG 析构>`——析构内嵌哈希表子对象）。
pub const ATEXIT_THUNK_BAND_BASE: u32 = 0x6f94_6190;
/// thunk 跳转的 IG 析构体（static §4b 首例 `jmp 0x6f04d0e0`）。
pub const IG_THUNK_DESTRUCTOR_VA: u32 = 0x6f04_d0e0;
/// FUN_6f04d0a0 全 .text E8 调用位点数（static §5：3819 处——E-0178 精化
/// 判读：通用哈希表构造器〔E-0071 桶夹紧 min(4,arg1)/min(1,arg2)〕，
/// 非脚本对象注册专器）。
pub const HASH_CTOR_E8_SITE_COUNT: usize = 3819;

/// InstanceGenerator thiscall 构造器独立副本（bridge §A2 10 体伪码：
/// `FUN_6f04d0a0(imm,param_1)` + `*in_ECX=InstanceGenerator<T>::vftable`；
/// 静态调用方=[]且全库 dword 引用零——未被桩调用，零静态引用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IgFactory {
    pub class: &'static str,
    /// 函数体 VA（前 7 体=E-0084 事实④ GENERATOR_FACTORIES；后 3 体=E-0178
    /// H1 增补 0x6f254330/0x6f2543b0/0x6f2543f0）。
    pub va: u32,
    /// `FUN_6f04d0a0` 首参 imm（§A2 伪码逐体转录；E-0178 H1 对 CAlliances
    /// 0xd8 判读：min(4,imm)=4 桶——10 体 imm 均≥4，桶夹紧后同 4 桶×1 上限）。
    pub ctor_imm: u32,
}

/// 工厂 10 体（bridge §A2）。
pub const IG_FACTORIES: [IgFactory; 10] = [
    IgFactory {
        class: "CAlliances",
        va: 0x6f1f_dca0,
        ctor_imm: 0xd8,
    },
    IgFactory {
        class: "CDialogButton",
        va: 0x6f1f_dd20,
        ctor_imm: 0x3c,
    },
    IgFactory {
        class: "CQuest",
        va: 0x6f1f_dea0,
        ctor_imm: 0x58,
    },
    IgFactory {
        class: "CQuestItem",
        va: 0x6f1f_dec0,
        ctor_imm: 0x34,
    },
    IgFactory {
        class: "CQuestManager",
        va: 0x6f1f_dee0,
        ctor_imm: 0x3c,
    },
    IgFactory {
        class: "CScriptDialogWar3",
        va: 0x6f1f_df20,
        ctor_imm: 0x40,
    },
    IgFactory {
        class: "CTimerDialogWar3",
        va: 0x6f1f_df80,
        ctor_imm: 0x3c,
    },
    IgFactory {
        class: "CAllianceEventReg",
        va: 0x6f25_4330,
        ctor_imm: 0x54,
    },
    IgFactory {
        class: "CDialogButtonEventReg",
        va: 0x6f25_43b0,
        ctor_imm: 0x38,
    },
    IgFactory {
        class: "CDialogEventReg",
        va: 0x6f25_43f0,
        ctor_imm: 0x38,
    },
];

/// IG vtable 3 槽样本（E-0178 H1「IG vtable 3 槽≠工厂」static 外快验：
/// IG<CAlliances> vt 0x6f96fe94 槽值——与工厂体地址无一是同一函数）。
pub const IG_VT_CALLIANCES_SLOTS: [u32; 3] = [0x6f21_2a50, 0x6f20_e940, 0x6f20_c400];

// ---- CAgent vt 0x6f950bd0 24 槽（E-0178 H2，E-0084 未决④ 收口） ----

/// CAgent 单槽（槽值 + 形状级定名；定名=伪码+互证锚，逐句语义未证——
/// 槽 6/14/15/20/21/23 内层按未决③续刀）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgentSlot {
    pub va: u32,
    pub name: &'static str,
}

/// CAgent 24 槽静态表（E-0178 H2 表；槽值=static §1 零桥直读）。
pub const CAGENT_VT_SLOTS: [AgentSlot; 24] = [
    AgentSlot {
        va: 0x6f02_18c0,
        name: "析构链（虚调槽7→全局 FUN_6f0219f0→+0x70 对象虚调槽1）",
    },
    AgentSlot {
        va: 0x6f02_1630,
        name: "标量删除析构",
    },
    AgentSlot {
        va: 0x6f05_6af0,
        name: "观察者桶注册/注销（CObserver 系通用；CAdManager 第二表槽2 同函数）",
    },
    AgentSlot {
        va: 0x6f02_1bb0,
        name: "空体（return 0）",
    },
    AgentSlot {
        va: 0x6f05_62e0,
        name: "事件转发壳（事件+8 载荷→虚调槽5；CAdManager 第二表槽4 同函数）",
    },
    AgentSlot {
        va: 0x6f05_6300,
        name: "fire 公共入口（E-0102 CControl 槽4 同函数）",
    },
    AgentSlot {
        va: 0x6f03_8eb0,
        name: "JASS 方法分发器（0x2b61676c 门+param_1 四字符码 switch）",
    },
    AgentSlot {
        va: 0x6f03_8b90,
        name: "类型 ID getter（return 0x2b616761）",
    },
    AgentSlot {
        va: 0x6f03_85c0,
        name: "空体（return 0）",
    },
    AgentSlot {
        va: 0x6f03_84d0,
        name: "转发壳（→虚调槽10）",
    },
    AgentSlot {
        va: 0x6f03_84f0,
        name: "空体（return 0）",
    },
    AgentSlot {
        va: 0x6f03_8bb0,
        name: "空体（return）",
    },
    AgentSlot {
        va: 0x6f03_8ba0,
        name: "空体（return）",
    },
    AgentSlot {
        va: 0x6f03_8610,
        name: "空体（return）",
    },
    AgentSlot {
        va: 0x6f03_90d0,
        name: "重销毁带（虚调槽18+引用释放）",
    },
    AgentSlot {
        va: 0x6f03_8c60,
        name: "广播遍历带（虚调槽19+嵌套计数循环）",
    },
    AgentSlot {
        va: 0x6f02_1bc0,
        name: "空体（return）",
    },
    AgentSlot {
        va: 0x6f02_17a0,
        name: "空体（return）",
    },
    AgentSlot {
        va: 0x6f02_1ce0,
        name: "空体（return）",
    },
    AgentSlot {
        va: 0x6f02_1b20,
        name: "空体（return）",
    },
    AgentSlot {
        va: 0x6f03_9300,
        name: "注册/注销带",
    },
    AgentSlot {
        va: 0x6f03_8da0,
        name: "观察者链遍历广播",
    },
    AgentSlot {
        va: 0x6f02_19b0,
        name: "类型名 getter（return \"CAgent\"，自证）",
    },
    AgentSlot {
        va: 0x6f03_85d0,
        name: "JASS 状态查询/重建（0x2b61676c 门+帧计数 +0x50）",
    },
];

/// 空体槽 10 个（E-0178 H2：3/8/10/11/12/13/16/17/18/19；实质槽 14 个）。
pub const CAGENT_EMPTY_SLOTS: [usize; 10] = [3, 8, 10, 11, 12, 13, 16, 17, 18, 19];

/// 槽6 分发器四字符码 case 域（bridge §B slot6 伪码：param_1 switch；
/// 语义名未证——与 0x2b616761/0x2b61676c 同属 JASS 类型 ID 命名空间，
/// **未决③沿留**）。
pub const CAGENT_DISPATCH_CASES: [u32; 5] = [
    0x6370_2661,
    0x6370_2662,
    0x6070_656f,
    0x6070_6965,
    0x6072_746c,
];

/// CAgent 基类链（static §1 COL+0x10 CHD 解析：CAgent←CObserver←TRefCnt
/// ——E-0017 构造层链另一支；CAgent 无 CLayer/CFrame，非帧类）。
pub const CAGENT_BASE_CHAIN: [&str; 3] = [".?AVCAgent@@", ".?AVCObserver@@", ".?AVTRefCnt@@"];

// ---- 59 槽族同基类判等（E-0178 H4，E-0084 未决② 收口） ----

/// 基类 vtable 登记行（static §2 正向链；非 34 类注册表成员，独立登记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BaseVtRow {
    pub name: &'static str,
    pub raw_name: &'static str,
    pub td_va: u32,
    pub col_va: u32,
    pub vt_va: u32,
    pub slots: usize,
}

/// CDialog 基表（TD 0x6fb7d230→COL 0x6fa6f144 off=0→vt 0x6f95b71c，59 槽）。
pub const CDIALOG_BASE: BaseVtRow = BaseVtRow {
    name: "CDialog",
    raw_name: ".?AVCDialog@@",
    td_va: 0x6fb7_d230,
    col_va: 0x6fa6_f144,
    vt_va: 0x6f95_b71c,
    slots: 59,
};

/// CFrame 基表（TD 0x6fb7cf98→COL 0x6fa6eb34 off=0→vt 0x6f95a760，57 槽）。
pub const CFRAME_BASE: BaseVtRow = BaseVtRow {
    name: "CFrame",
    raw_name: ".?AVCFrame@@",
    td_va: 0x6fb7_cf98,
    col_va: 0x6fa6_eb34,
    vt_va: 0x6f95_a760,
    slots: 57,
};

/// CFrame→CDialog 增量恰三槽（static §2 末行：前 57 槽同值 54/57）：
/// `(槽, CFrame 值, CDialog 值)`——「族共享槽3/27」的真身=CDialog 基类
/// 对 CFrame 的覆写（E-0165/E-0070「族共享」表述的机制根）。
pub const CFRAME_TO_CDELTA_DELTAS: [(usize, u32, u32); 3] = [
    (1, 0x6f0a_11a0, 0x6f0a_bf00),  // 析构对
    (3, 0x6f09_b470, 0x6f0a_c020),  // 0x40120064/65 二分支族分发器
    (27, 0x6f0a_1f40, 0x6f0a_c050), // E-0102 QuickReplay s3=0x6f0ac020 cases=0 相邻带
];

/// 59 槽族一行（static §2 差分全表：主/次表 VA、vs CDialog 基表差分槽位、
/// 次表槽2 adjustor thunk）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Family59Row {
    pub name: &'static str,
    /// 主表 VA（59 槽）。
    pub main_vt_va: u32,
    /// +0xb4 次表 VA（9 槽）。
    pub secondary_vt_va: u32,
    /// vs CDialog 基表差分槽位 `(槽, 覆写值)`。
    pub overrides: &'static [(usize, u32)],
    /// 次表槽2（adjustor thunk `sub ecx,0xb4; jmp <本类析构>`）。
    pub secondary_thunk2: u32,
}

/// 六类 59 槽族（static §2；判等定案=非差分槽 57 个全与 CDialog 基表一致
/// →**CDialog 单基类派生，非平行演化**）。E-0070「QuickReplay 覆写 4 处
/// {1,3,27,55}」对合：槽3/27 本就是 CDialog 基表值（对 57 屏族基线才显为覆写）。
pub const FAMILY_59: [Family59Row; 6] = [
    Family59Row {
        name: "CGameResultDialog",
        main_vt_va: 0x6f99_0c08,
        secondary_vt_va: 0x6f99_0cf8,
        overrides: &[(1, 0x6f38_a3c0), (3, 0x6f3a_01b0), (55, 0x6f39_5940)],
        secondary_thunk2: 0x6f38_9962,
    },
    Family59Row {
        name: "CGameSaveSplashDialog",
        main_vt_va: 0x6f99_03e8,
        secondary_vt_va: 0x6f99_04d8,
        overrides: &[(1, 0x6f38_a3f0), (55, 0x6f39_5a50)],
        secondary_thunk2: 0x6f38_996d,
    },
    Family59Row {
        name: "CQuickReplayConfirmDialog",
        main_vt_va: 0x6f98_3b78,
        secondary_vt_va: 0x6f98_3c68,
        overrides: &[(1, 0x6f2a_e450), (55, 0x6f2b_e960)],
        secondary_thunk2: 0x6f2a_d011,
    },
    Family59Row {
        name: "CQuickReplayDialog",
        main_vt_va: 0x6f98_3a60,
        secondary_vt_va: 0x6f98_3b50,
        overrides: &[(1, 0x6f2a_e480), (55, 0x6f2b_ea50)],
        secondary_thunk2: 0x6f2a_d01c,
    },
    Family59Row {
        name: "CSuspendDialog",
        main_vt_va: 0x6f99_4314,
        secondary_vt_va: 0x6f99_4404,
        overrides: &[(1, 0x6f38_b390), (55, 0x6f39_8010)],
        secondary_thunk2: 0x6f38_9a3e,
    },
    Family59Row {
        name: "CUnresponsiveDialog",
        main_vt_va: 0x6f99_4a90,
        secondary_vt_va: 0x6f99_4b80,
        overrides: &[(1, 0x6f38_b6a0), (55, 0x6f39_82a0)],
        secondary_thunk2: 0x6f38_9a75,
    },
];

/// CGameResultDialog 槽3 覆写体（bridge §A4：`event+8==0 → FUN_6f3a5940();
/// else → FUN_6f0ac020()`——零码事件本类处理、非零码落族共享；59 槽族内
/// 唯一非 {1,55} 覆写）。
pub const GAMERESULT_SLOT3_VA: u32 = 0x6f3a_01b0;
/// 槽3 零码事件处理体（体未逐句，**未决⑥沿留**）。
pub const GAMERESULT_SLOT3_ZERO_EVENT_VA: u32 = 0x6f3a_5940;
/// CGameResultDialog 槽55 覆写体（§A4：4 按名绑定 +0x16c/+0x170/+0x174/
/// +0x178+守卫+FUN_6f0be300(0x80)×3+FUN_6f0ac110(+0x178)+FUN_6f0bf020 注册
/// +FUN_6f0ac160(+0x170)；四帧名与 GameResultDialog.fdf 对表=未决⑥）。
pub const GAMERESULT_SLOT55_VA: u32 = 0x6f39_5940;
/// CGameResultDialog 构造体（§A4：CDialog 基构造 FUN_6f0abdc0+双 vtable 写，
/// 与 Splash 同构）。
pub const GAMERESULT_CTOR_VA: u32 = 0x6f38_0910;

/// 六类 59 槽族主表活档判等（static §2 差分复现）：读 CDialog 基表 59 槽，
/// 每类主表逐槽比对——覆写槽==登记值、其余槽==基表。返回通过类数（6）。
///
/// 任一非覆写槽偏离基表即判失败（同基类判等的机械内容）。
pub fn verify_fifty_nine_family(pe: &PeImage<'_>) -> Result<usize, DialogVerifyError> {
    let base = read_vtable(pe, CDIALOG_BASE.vt_va)
        .map_err(|_| unreadable("CDialog", "base_vtable", CDIALOG_BASE.vt_va))?;
    if base.slots.len() != CDIALOG_BASE.slots {
        return Err(mismatch(
            "CDialog",
            "base_vtable",
            format!("{} 槽", CDIALOG_BASE.slots),
            format!("{} 槽", base.slots.len()),
        ));
    }
    for row in FAMILY_59.iter() {
        let vt = read_vtable(pe, row.main_vt_va)
            .map_err(|_| unreadable(row.name, "main_vtable", row.main_vt_va))?;
        if vt.slots.len() != CDIALOG_BASE.slots {
            return Err(mismatch(
                row.name,
                "main_vtable",
                format!("{} 槽", CDIALOG_BASE.slots),
                format!("{} 槽", vt.slots.len()),
            ));
        }
        for (i, &actual) in vt.slots.iter().enumerate() {
            let expect = base.slots[i];
            match row.overrides.iter().find(|(s, _)| *s == i) {
                Some(&(_, over)) if over == actual => {}
                Some(&(_, over)) => {
                    return Err(mismatch(
                        row.name,
                        "override",
                        format!("槽{i}={over:#x}"),
                        format!("{actual:#x}"),
                    ));
                }
                None if expect == actual => {}
                None => {
                    return Err(mismatch(
                        row.name,
                        "same_base",
                        format!("槽{i}={expect:#x}（CDialog 基表）"),
                        format!("{actual:#x}"),
                    ));
                }
            }
        }
    }
    Ok(FAMILY_59.len())
}

/// 六类次表（9 槽）互差分活档复现（static §2：以 CQuickReplayDialog 次表
/// 为基，各类次表仅槽2 异==登记 adjustor thunk，其余 8 槽全等）。
/// 返回通过类数（6）。
pub fn verify_fifty_nine_secondary(pe: &PeImage<'_>) -> Result<usize, DialogVerifyError> {
    let base_row = FAMILY_59
        .iter()
        .find(|r| r.name == "CQuickReplayDialog")
        .expect("QuickReplay 基行");
    let base = read_vtable(pe, base_row.secondary_vt_va)
        .map_err(|_| unreadable(base_row.name, "secondary", base_row.secondary_vt_va))?;
    if base.slots.len() != 9 {
        return Err(mismatch(
            base_row.name,
            "secondary",
            "9 槽",
            format!("{} 槽", base.slots.len()),
        ));
    }
    for row in FAMILY_59.iter() {
        let vt = read_vtable(pe, row.secondary_vt_va)
            .map_err(|_| unreadable(row.name, "secondary", row.secondary_vt_va))?;
        if vt.slots.len() != 9 {
            return Err(mismatch(
                row.name,
                "secondary",
                "9 槽",
                format!("{} 槽", vt.slots.len()),
            ));
        }
        if vt.slots[2] != row.secondary_thunk2 {
            return Err(mismatch(
                row.name,
                "secondary_thunk2",
                format!("{:#x}", row.secondary_thunk2),
                format!("{:#x}", vt.slots[2]),
            ));
        }
        for i in 0..9 {
            if i != 2 && vt.slots[i] != base.slots[i] {
                return Err(mismatch(
                    row.name,
                    "secondary",
                    format!("槽{i}={:#x}（QuickReplay 基）", base.slots[i]),
                    format!("{:#x}", vt.slots[i]),
                ));
            }
        }
    }
    Ok(FAMILY_59.len())
}
