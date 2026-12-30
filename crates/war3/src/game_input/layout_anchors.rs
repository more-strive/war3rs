//! 对局输入域布局锚（E-0335＋INPUT-EV2 增补消费；纯常量锚与写站清单，
//! 零行为——字节形只进测试断言，位型不进产品常量）。
//!
//! 证据（全部在库，零新取证）：
//! - **Q3 CWorldFrameWar3**：COL 0x6fa86bd8→TD 0x6fb8da98 `.?AVCWorldFrameWar3@@`；
//!   vt 基=0x6f98dcd0（57 槽全 .text，至 0x6f98ddb4 下一 COL）；E-0262 旧候选基
//!   0x6f98dcc0 实为 WaypointIndicator 1 槽表（勘误候选①）；ctor=FUN_6f35efb0
//!   （vt 写站 0x6f35f000/0x6f36031d 两站；E8 唯一调用站 0x6f34a34b＝CGameUI
//!   ctor 内，`mov [edi+0x3bc],eax`＝[CGameUI+0x3bc] 容器归属直证）；ctor 体
//!   双 vt 布局 `[this]=0x6f98dcd0`＋`[this+0xb4]=0x6f98ddb8`（副基类 vt）。
//! - **Q5 CSelectionWar3 ctor（INPUT-EV2 增补 Q5）**：ctor=0x6f26ed70（唯一 E8
//!   站 0x6f238867＝宿主 0x6f2387b0 多对象装配体）逐写站清单见
//!   [`SelectionCtorStation`]；**[+0x1bc..+0x1e0]＝内嵌 CUnitSet 子对象**
//!   （站 0x6f26ee57：[+0x1c4]=vt 0x6f970764）；哨兵组 `[+8]=&+8、[+0xc]=~&+8`
//!   ——勘误候选④ 翻回案＝E-0262 事实②「+0xc 链头」原文维持。
//! - **Q1 CCommandBar**：vt=0x6f990030（27 槽，vt[27]=0 表界，其后=PDB 源路径
//!   串带）；覆写仅 vt[2]=0x6f38a210（deleting dtor），主 vt 无键/鼠覆写；
//!   ctor=FUN_6f37fc80。记录侧（E-0310 增补二）＝bar=[game+0x3c8]、按钮记录
//!   表 bar+0x160、OrderTypeReg bar+0x188。
//! - **Q1 CAbilityButton（INPUT-EV2）**：vt=0x6f997a60（210 槽，slot210=下一
//!   COL 0x6fa8a5a0）；slot3=0x6f4065e0 事件臂；基类槽族 +308..+344 八槽逐值
//!   （[`ABILITY_SLOT_FAMILY`]）；92 个派生能力类 ctor 内联基写站（全 C7 06
//!   形）；哨兵 [0x6fa4a5d8]=0xd0142（未注册订单 id）。
//! - **键事件布局（INPUT-EV2 Q3）**：CButtonFrame 槽3=0x6f0aac60——
//!   code=[e+8]∈{0x40060064,0x40090069}、**键值=[e+0x10]**（0x20 空格／
//!   0x201→`vt+0xec(&rect{0.5,0.5})` 激活＋FUN_6f0be3a0(this,1)）。
//! - **命令按钮共享锚**：E-0333 HUD-EV6 F3（摘要
//!   `evidence/summaries/e0333g-hud-ev6-static.txt`）与 E-0335 HOTKEYTRIG-EV2
//!   G1③–⑤（`evidence/summaries/e0335-hotkeytrig2-ev.txt`）交叉引用同一刷新体
//!   FUN_6f3ac790 和按钮记录 +0x190/+0x188；HUD 旧公开路径再导出本件单源。
//!   仅承载已证地址、槽位与槽行数，不扩展行为或运行期接线。

// ─────────────────────────
// CWorldFrameWar3（Q3）
// ─────────────────────────

/// CWorldFrameWar3 vt 基（57 槽）。
pub const CWORLDFRAME_VT: u32 = 0x6f98_dcd0;
/// vt 槽数（vt[57]=0x6f98ddb4 下一 COL）。
pub const CWORLDFRAME_VT_SLOTS: usize = 57;
/// 副基类 vt（ctor 写 [this+0xb4]）。
pub const CWORLDFRAME_ALT_VT: u32 = 0x6f98_ddb8;
/// 副基类 vt 字段偏移（[this+0xb4]，字节 C7 86 B4 00 00 00 形）。
pub const CWORLDFRAME_ALT_VT_FIELD: u32 = 0xb4;
/// ctor（FUN_6f35efb0；E8 唯一调用站 0x6f34a34b）。
pub const CWORLDFRAME_CTOR: u32 = 0x6f35_efb0;
/// [CGameUI+0x3bc]＝世界帧容器归属域（E-0193a 槽号×4 规则 +0xef→0x3bc）。
pub const CGAMEUI_WORLDFRAME_FIELD: u32 = 0x3bc;

/// vt 槽函数锚（slot n＝vt+4n）。
pub mod wf_slots {
    /// slot10=FUN_6f3683f0（逐鼠标事件世界拾取；0.12s 节流门 [+0x1c4]/[+0x390]）。
    pub const SLOT10_WORLD_PICKUP: u32 = 0x6f36_83f0;
    /// slot11=FUN_6f368480（状态更新：节流累积器复位＋选容器 UI 刷新）。
    pub const SLOT11_STATE_UPDATE: u32 = 0x6f36_8480;
    /// slot12=FUN_6f3681c0（光标刷新，21 形 FUN_6f363020 调用站全在其体内）。
    pub const SLOT12_CURSOR_REFRESH: u32 = 0x6f36_81c0;
    /// slot14=FUN_6f367c70（光标/信号总装＝0x1a0068 发送方）。
    pub const SLOT14_SIGNAL_ASSEMBLY: u32 = 0x6f36_7c70;
    /// slot16=FUN_6f368160（ca(move) 直达臂：CSelectionManager/CDragScrollManager）。
    pub const SLOT16_MOVE_ARM: u32 = 0x6f36_8160;
    /// 帧基 slot9=0x6f099210（「鼠标状态更新」序列调度体：连调 vt+0x2c→
    /// vt+0x30→vt+0x34）。
    pub const SLOT9_SEQ_DISPATCHER: u32 = 0x6f09_9210;
    /// slot10 体调用的矩形谓词（FUN_6f0bd460，E-0244 事实⑤ 同体）。
    pub const FN_RECT_PREDICATE: u32 = 0x6f0b_d460;
    /// slot10 门后的世界拾取下游（FUN_6f36ec40）。
    pub const FN_WORLD_PICKUP_DOWNSTREAM: u32 = 0x6f36_ec40;
    /// slot10 尾段矩形自测壳（FUN_6f0a22b0；CFrame 槽10，E-0297 事实㉓
    /// `add ecx,0xb4`→FUN_6f0bd460，`[+0x108]`＝`[+0xb4]+0x54` 有效标志）。
    pub const FN_CFRAME_SLOT10_RECT_SELFTEST: u32 = 0x6f0a_22b0;
    /// slot11 的时间槽对（E-0332 S5.1/5.2 同款：FUN_6f35ebe0/FUN_6f30d610/
    /// FUN_6f186d60）。
    pub const SLOT11_TIME_HELPERS: [u32; 3] = [0x6f35_ebe0, 0x6f30_d610, 0x6f18_6d60];
    /// 光标形状发射体（FUN_6f363020(kind,…)；E8 调用站恰 21 全在 slot12 体内）。
    pub const FN_CURSOR_SHAPE: u32 = 0x6f36_3020;
    /// 门翻转体两向共用的下游（FUN_6f36c240）。
    pub const FN_GATE_FLIP_HELPER: u32 = 0x6f36_c240;
    /// Enable*Select 邻域门翻转体（0x6f34ebd0；ret 0xc）。
    pub const FN_GATE_FLIP: u32 = 0x6f34_ebd0;
}

// ─────────────────────────
// 世界拾取门域锚（Q3 slot10 窗口；E-0313 FHDRV-EV3 §A 逐句）
// ─────────────────────────

/// wf 布局子对象基（slot10 两处矩形查询的 `this`＝`lea ecx,[esi+0xb4]`）。
pub const WF_LAYOUT_RECT_OFF: u32 = 0xb4;
/// 布局矩形有效标志（`[+0xb4]+0x54`；E-0297 事实㉓：已求值且与屏有交）。
pub const WF_LAYOUT_RECT_VALID_OFF: u32 = 0x54;
/// 鼠标事件坐标域（slot10 L1：u=[事件+0x24]／v=[事件+0x28]）。
pub const MOUSE_EVT_U_OFF: u32 = 0x24;
pub const MOUSE_EVT_V_OFF: u32 = 0x28;

// ─────────────────────────
// CSelectionWar3 ctor 写站清单（Q5）
// ─────────────────────────

/// CSelectionWar3 ctor（0x6f26ed70；唯一 E8 站 0x6f238867）。
pub const CSELECTION_CTOR: u32 = 0x6f26_ed70;
/// ctor 唯一 E8 调用站（宿主 0x6f2387b0 多对象装配体）。
pub const CSELECTION_CTOR_CALLER: u32 = 0x6f23_8867;
/// CSelectionWar3 vt（4 槽 {0x6f26f830, 0x6f26fb60, 0x6f2748e0, 0x6f271890}）。
pub const CSELECTION_VT: u32 = 0x6f974_a08;
/// CUnitSet vt（4 槽，与 CSelectionWar3 共 slot1..3＝公共基族）。
pub const CUNITSET_VT: u32 = 0x6f970_764;
/// 内嵌 CUnitSet 子对象基址（[选集对象+0x1bc..+0x1e0]；vt 字段=+0x1c4）。
pub const CUNITSET_EMBEDDED_BASE: u32 = 0x1bc;
/// 内嵌 CUnitSet vt 字段偏移（站 0x6f26ee57：[+0x1c4]=0x6f970764）。
pub const CUNITSET_VT_FIELD: u32 = 0x1c4;
/// 同步选表容器域（FUN_6f272110 读 [sel+0x1c0]；ctor 清零、运行期写入）。
pub const CSELECTION_SYNC_CONTAINER_FIELD: u32 = 0x1c0;

/// TSHashTable ctor 实参（+0x14 与 +0xdc 两表同构）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TsHashTableSpec {
    pub size: u32,
    pub gran: u32,
    pub hash_fn: u32,
    pub dtor: u32,
}

/// ctor 写站类别（结构化承载；字节形只进测试断言）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StationKind {
    /// 写 vt 立即数。
    Vtable(u32),
    /// 写 0。
    Zero,
    /// 写自身地址（哨兵组：[+8]=&+8）。
    SelfAddr,
    /// 写自身地址按位非（哨兵组：[+0xc]=~&+8）。
    NotSelfAddr,
    /// TSHashTable 子构造（实参=[`TsHashTableSpec`]）。
    TsHashTable(&'static TsHashTableSpec),
    /// 内嵌 CUnitSet 子对象（基址 +0x1bc，vt 字段 +0x1c4）。
    EmbeddedUnitSet,
}

/// 一条 ctor 写站（偏移＋类别；顺序＝ctor 体出现序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectionCtorStation {
    pub offset: u32,
    pub kind: StationKind,
}

const TS_HASH_SPEC: TsHashTableSpec = TsHashTableSpec {
    size: 0x14,
    gran: 0xa,
    hash_fn: 0x6f20_1830,
    dtor: 0x6f26_f3f0,
};

/// CSelectionWar3 ctor 逐写站清单（INPUT-EV2 Q5；顺序=ctor 体出现序）。
pub const CSELECTION_CTOR_STATIONS: [SelectionCtorStation; 13] = [
    SelectionCtorStation {
        offset: 0x00,
        kind: StationKind::Vtable(CSELECTION_VT),
    },
    SelectionCtorStation {
        offset: 0x04,
        kind: StationKind::Zero,
    },
    SelectionCtorStation {
        offset: 0x08,
        kind: StationKind::SelfAddr,
    },
    SelectionCtorStation {
        offset: 0x0c,
        kind: StationKind::NotSelfAddr,
    },
    SelectionCtorStation {
        offset: 0x10,
        kind: StationKind::Zero,
    },
    SelectionCtorStation {
        offset: 0x14,
        kind: StationKind::TsHashTable(&TS_HASH_SPEC),
    },
    SelectionCtorStation {
        offset: 0xdc,
        kind: StationKind::TsHashTable(&TS_HASH_SPEC),
    },
    SelectionCtorStation {
        offset: 0x1a4,
        kind: StationKind::Zero,
    },
    SelectionCtorStation {
        offset: 0x1a8,
        kind: StationKind::Zero,
    },
    SelectionCtorStation {
        offset: 0x1b0,
        kind: StationKind::Zero,
    },
    SelectionCtorStation {
        offset: 0x1b4,
        kind: StationKind::SelfAddr,
    },
    SelectionCtorStation {
        offset: 0x1b8,
        kind: StationKind::NotSelfAddr,
    },
    SelectionCtorStation {
        offset: CUNITSET_EMBEDDED_BASE,
        kind: StationKind::EmbeddedUnitSet,
    },
];

// ─────────────────────────
// CCommandBar（Q1）与 CAbilityButton（增补 Q1）
// ─────────────────────────

/// CCommandBar vt（27 槽；vt[27]=0 表界，其后=PDB 源路径串带）。
pub const CCOMMANDBAR_VT: u32 = 0x6f990_030;
/// vt 槽数（vt[27]=0 表界）。
pub const CCOMMANDBAR_VT_SLOTS: usize = 27;
/// 唯一覆写 vt[2]=deleting dtor（FUN_6f38a210；主 vt 无键/鼠覆写）。
pub const CCOMMANDBAR_VT2_DTOR: u32 = 0x6f38_a210;
/// CCommandBar ctor（FUN_6f37fc80；E8 站 1）。
pub const CCOMMANDBAR_CTOR: u32 = 0x6f37_fc80;
/// 命令栏宿主域（bar=[game+0x3c8]，E-0310 增补二记录侧；槽号×4 规则 +0xf2）。
pub const GAME_COMMANDBAR_FIELD: u32 = 0x3c8;
/// 按钮记录表（bar+0x160，E-0310 增补二）。
pub const CCOMMANDBAR_REC_TABLE: u32 = 0x160;
/// OrderTypeReg（bar+0x188，E-0310 增补二）。
pub const CCOMMANDBAR_ORDER_TYPE_REG: u32 = 0x188;
/// FindButton（FUN_6f398950；E8 站 30）。
pub const FN_FIND_BUTTON: u32 = 0x6f39_8950;
/// FindButton 未命中回落＝信息条侧（0x6f3989b0）。
pub const FN_FIND_BUTTON_INFOBAR: u32 = 0x6f39_89b0;

/// push 面 body 甲 `FUN_6f3ac790`（14 槽行；E-0333 HUD-EV6 F3，EV5 H⑧
/// 伪锚真身）；E-0335 HOTKEYTRIG-EV2 G1⑤ 的 tooltip 刷新体。
pub const PUSH_FACE_AC790: (u32, usize) = (0x6f3a_c790, 14);
/// CCommandBar 槽（接收者 `[button+0x190]`；E-0333 HUD-EV6 F3）；
/// E-0335 HOTKEYTRIG-EV2 G1③④ 的 record ability 指针槽。
pub const BAR_SLOT_OFF: usize = 0x190;
/// bar 尾写槽 `[button+0x188]`（uber=2／普通=1；E-0333 HUD-EV6 F3）；
/// E-0335 HOTKEYTRIG-EV2 G1⑤ 的 refresh 模式门。
pub const BAR_TAIL_TAG_OFF: usize = 0x188;

/// CAbilityButton vt（210 槽；92 派生能力类公共基座）。
pub const CABILITYBUTTON_VT: u32 = 0x6f997_a60;
/// vt 槽数（slot210=下一 COL 0x6fa8a5a0）。
pub const CABILITYBUTTON_VT_SLOTS: usize = 210;
/// slot3 事件臂（0x6f4065e0）。
pub const CABILITY_SLOT3_EVENT_ARM: u32 = 0x6f40_65e0;
/// 派生类 ctor 内联基写站数（全 C7 06 [esi],vt 形）。
pub const CABILITY_DERIVED_STATIONS: usize = 92;

/// CAbilityButton 基类槽族（vt+偏移 → 基实现 VA；INPUT-EV2 A 节八槽逐值）。
/// 顺序＝(+0x308, +0x318, +0x330, +0x334, +0x338, +0x33c, +0x340, +0x344)。
pub const ABILITY_SLOT_FAMILY_OFFSETS: [u32; 8] =
    [0x308, 0x318, 0x330, 0x334, 0x338, 0x33c, 0x340, 0x344];
/// 基类槽族逐值（与 [`ABILITY_SLOT_FAMILY_OFFSETS`] 位序对齐）。
pub const ABILITY_SLOT_FAMILY_VALUES: [u32; 8] = [
    0x6f40_9480, // +0x308 主键取值器基体（常量哨兵返回）
    0x6f41_d120, // +0x318 次键取值器基体（常量哨兵返回）
    0x6f40_5a10, // +0x330 主键命中转发
    0x6f40_5ab0, // +0x334 次键命中转发
    0x6f40_a510, // +0x338 按下基体（双态锁存＋禁用支直发）
    0x6f41_d170, // +0x33c 释放基体（清 0x80 位对称体）
    0x6f3e_a1d0, // +0x340 按下尾转基（thunk；派生覆写＝逐能力动作·本刀沿留）
    0x6f3e_a220, // +0x344 释放尾转基（thunk；同上沿留）
];

/// 哨兵值（未注册订单 id；[0x6fa4a5d8] 静态读数）。
pub const ABILITY_SENTINEL: u32 = 0xd0142;
/// 哨兵存储地址。
pub const ABILITY_SENTINEL_ADDR: u32 = 0x6fa4_a5d8;

// ─────────────────────────
// 键事件布局（增补 Q3）与刷新侧锚
// ─────────────────────────

/// 键事件码域偏移（[事件+8]=码）。
pub const KEY_EVT_CODE_OFF: u32 = 0x8;
/// 键值域偏移（[事件+0x10]=键值）。
pub const KEY_EVT_VALUE_OFF: u32 = 0x10;
/// CButtonFrame 槽3 键臂（0x6f0aac60）。
pub const CBUTTONFRAME_SLOT3_KEY: u32 = 0x6f0a_ac60;
/// CButtonFrame 键臂受理码族（{0x40060064, 0x40090069}）。
pub const KEY_EVT_CODES: [u32; 2] = [0x4006_0064, 0x4009_0069];
/// 空格键值（0x20）与激活键值（0x201）。
pub const KEY_VALUE_SPACE: u32 = 0x20;
pub const KEY_VALUE_ACTIVATE: u32 = 0x201;
/// 键臂激活虚槽（vt+0xec＝槽59，E-0244 槽59 同址）与点击通知 fire
/// （FUN_6f0be3a0，E-0244 事实⑥ 同体）。
pub const SLOT59_ACTIVATE_OFF: u32 = 0xec;
pub const FN_FIRE_CLICK: u32 = 0x6f0b_e3a0;
/// 键臂未受理码转发体（0x6f09b470）。
pub const FN_KEY_FORWARD: u32 = 0x6f09_b470;

/// 刷新侧链锚（INPUT-EV2 B 节）：壳（CGameUI_Accessor 门）→0x6f34ed40 主链。
pub const FN_REFRESH_SHELL: u32 = 0x6f35_8b10;
pub const FN_REFRESH_BODY: u32 = 0x6f34_ed40;
/// 本机槽遍历（FUN_6f1c3330）。
pub const FN_LOCAL_SLOT: u32 = 0x6f1c_3330;
/// 可选判定门（FUN_6f272c50＝thunk→0x6f272bc0 体，E-0328）。
pub const FN_SELECTABLE_GATE: u32 = 0x6f27_2c50;
/// 可见门（FUN_6f66e710）。
pub const FN_VISIBLE_GATE: u32 = 0x6f66_e710;
/// rec 方法（0x6f3afe40(rec,0)：arg0==0 释 [rec+0x6d4]——INPUT-EV3 Q2 勘误
/// 「非按钮重绘」；常量名沿 INPUT-W 旧名不改避免波及消费方，只勘本注释；
/// 与 CCommandButton vt[12] 路同体）。
pub const FN_BUTTON_REPAINT: u32 = 0x6f3a_fe40;
/// [vt+0x308] 结果→edx 站（0x6f3d7c10；0x6f358b10 E8 站 4 之一）。
pub const REFRESH_EDX_SITE: u32 = 0x6f3d_7c10;

// ─────────────────────────
// 输入域 / 世界渲染选圈域边界登记（E-0313 INPUT-FHDRV-EV2 C-EV2-1；零 render/ 改动）
// ─────────────────────────

/// 选圈贴地每帧同步归属边界登记（仅锚定类主 vtable 身份与域划分；选圈渲染实现归
/// 世界渲染/选圈窗，不在 `slot10` 输入域内）。
pub mod world_render_boundary {
    /// `.?AVCSelectable@@` 主 vtable（107 槽；COL `0x6fac29b0` / TD `0x6fbada34`）。
    pub const VT_CSELECTABLE: u32 = 0x6fa4_a118;
    pub const VT_CSELECTABLE_SLOTS: usize = 107;
    /// `.?AVCItem@@` 主 vtable（110 槽；COL `0x6fac2ab8` / TD `0x6fbadad4`；
    /// 表末 `@0x6fa4a4a4` 紧邻串 `"ItemShadowFile"` 非表名）。
    pub const VT_CITEM: u32 = 0x6fa4_a2ec;
    pub const VT_CITEM_SLOTS: usize = 110;
    /// `.?AVCDestructable@@` 主 vtable（109 槽；COL `0x6fac97f0` / TD `0x6fbb1bc0`）。
    pub const VT_CDESTRUCTABLE: u32 = 0x6fa4_ffbc;
    pub const VT_CDESTRUCTABLE_SLOTS: usize = 109;
    /// `.?AVCUnit@@` 主 vtable（118 槽；COL `0x6fac2c58` / TD `0x6fbadc1c`）。
    pub const VT_CUNIT: u32 = 0x6fa4_a704;
    pub const VT_CUNIT_SLOTS: usize = 118;

    /// `CSelectable/CItem/CDestructable` 共享 `slot96`/`slot104`（双圈槽 `[+0x44/+0x48]`）。
    pub const FN_CSELECTABLE_SLOT96: u32 = 0x6f63_7630;
    pub const FN_CSELECTABLE_SLOT104: u32 = 0x6f63_7730;
    /// `CUnit` 覆写 `slot96`/`slot104`（三圈槽 `[+0x44/+0x278/+0x48]`）。
    pub const FN_CUNIT_SLOT96: u32 = 0x6f67_a920;
    pub const FN_CUNIT_SLOT104: u32 = 0x6f68_0050;

    /// 每帧世界同步主链（`CWorldFrameWar3::slot11 FUN_6f368480 @0x6f36884c` 唯一 E8 站）：
    /// 归属世界渲染/选圈窗，与 `slot10` 输入拾取隔离。
    pub const FN_WORLD_BATCH_SYNC: u32 = 0x6f36_8e90;
    pub const SITE_SLOT11_CALL_BATCH_SYNC: u32 = 0x6f36_884c;
    pub const FN_SYNC_UNIT: u32 = 0x6f37_0920;
    pub const FN_SYNC_DESTRUCTABLE: u32 = 0x6f36_f950;
    pub const FN_SYNC_ITEM: u32 = 0x6f37_0160;
}

// ─────────────────────────
// CGhostImage（'+wgh'）类布局锚（E-0213 增补 CTARGET-TAIL-EV R398 ctor/vt＋
// CTARGET-TAIL-EV2 R400 九槽体级＋BATTLE-ORDREAL-EV R416 聚合终表；2026-12-16
// BATTLE-PWIRE-W 消费落码）——纯常量锚与布局表，零行为。
// ─────────────────────────

/// `'+wgh'` 动态类型 id（`0x2b776768`；slot7 id getter `mov eax,0x2b776768;ret`）。
pub const GHOST_IMAGE_TYPE_ID: u32 = 0x2b77_6768;
/// ctor（FUN_6f6bc900·209B·SEH·thiscall 零栈参；换装站 0x6f6bc957＝全引擎
/// imm32 恰 1）；基构造双 call（FUN_6f055c90×2＝本体与 +0x14 子对象均
/// CObserver 域）。
pub const GHOST_IMAGE_CTOR: u32 = 0x6f6b_c900;
/// ctor 基阶段 vt 写站（`[this]=0x6f950bd0` CControl 基 vt·站 0x6f6bc939）。
pub const GHOST_IMAGE_BASE_VT: u32 = 0x6f95_0bd0;
/// 换装后主 vt（ctor 站 0x6f6bc957 装 `0x6fa50c78`；26 槽 +0x68 尾·表尾
/// slot26=0x6fa50cdc 处非 .text）。
pub const GHOST_IMAGE_VT: u32 = 0x6fa5_0c78;
/// vt 槽数（+0x68 表尾）。
pub const GHOST_IMAGE_VT_SLOTS: usize = 26;

/// cg vt 0x6fa50c78 全 26 槽逐值（R398 逐槽＋R400 九槽体级＋R399 slot17 翻正
/// ＋R416 共享族贴形聚合终表；slot25＝折叠清零带中段死槽伪影标注）。
pub const GHOST_IMAGE_VT_TABLE: [u32; GHOST_IMAGE_VT_SLOTS] = [
    0x6f02_18c0, // slot0 Release 型转发
    0x6f6b_ca70, // slot1 析构对偶（SEH 形）
    0x6f05_6af0, // slot2 CControl 注册原语（PAGEBIND-FIRE-EV join）
    0x6f02_1bb0, // slot3 恒 0 空桩（xor eax,eax;ret 4·R416 贴形）
    0x6f05_62e0, // slot4 CControl fire 转发（E-0094 join）
    0x6f05_6300, // slot5 CControl fire 守卫（E-0094 join）
    0x6f03_8eb0, // slot6 [0x6fbb82bc] 定时器管理器单例门（SEH·R416 贴形）
    0x6f6b_d100, // slot7 'hgw+' 0x2b776768 类型 id getter
    0x6f6b_cd20, // slot8 [this+0x30] Position 包装（0x1160 事件·R400）
    0x6f6b_cc70, // slot9 Position 包装（Position slot3 绑 agent·R400）
    0x6f6b_cca0, // slot10 Position 包装（inc eax·R400）
    0x6f03_8bb0, // slot11 CControl 共享谓词族（R416 贴形）
    0x6f03_8ba0, // slot12 ret 4 直接桩 3B（R416 贴形）
    0x6f6b_cf00, // slot13 [esi+0x2c] 模型资源释放体
    0x6f6b_da60, // slot14 模型装配/参数同步（set 族·R400）
    0x6f6b_d4a0, // slot15 模型装载/参数回读（get 族·R400）
    0x6f6b_d850, // slot16 位置/效果应用体（R400）
    0x6f6b_ccb0, // slot17 +0x20 子对象 RefMini 转储槽（add ecx,0x20 尾跳
    // 0x6f043ff0＝RefMini 引用对迷你转储体·R399 称谓翻正在档）
    0x6f6b_db70, // slot18 +0x20/24/28 set 对偶（R400）
    0x6f6b_d690, // slot19 +0x20/24/28 get 对偶（R400）
    0x6f03_9300, // slot20 CControl 域共享族（SEH·R416 贴形）
    0x6f03_8da0, // slot21 CControl 域共享族（SEH·R416 贴形）
    0x6f6b_d0a0, // slot22 返 slot25 表项址（mov eax,0x6fa50cdc;ret）
    0x6f6b_cd80, // slot23 挂接对象双型重验（word+0x48 bit10 门·SEH·R400）
    0x6f6b_d110, // slot24 克隆消费（e0300 在档）
    0x6f68_4743, // slot25 折叠清零带中段死槽伪影（R398 标注·静态未见 +0x64 虚调站）
];

/// cg 字段带逐槽偏移业务名（R416 字段带终表；ctor 布局 +0x60 尾）。
pub mod ghost_fields {
    /// +0x0c/+0x10＝−1 句柄对（ctor 初值）。
    pub const OFF_HANDLE_PAIR: u32 = 0x0c;
    /// +0x14＝CObserver 子对象（ctor 双 call 第二）。
    pub const OFF_OBSERVER_SUB: u32 = 0x14;
    /// +0x18＝引用计数（ctor inc）。
    pub const OFF_REFCOUNT: u32 = 0x18;
    /// +0x20/+0x24＝−1 句柄对＝RefMini 引用对（slot17 转储槽对合）。
    pub const OFF_REFMINI_A: u32 = 0x20;
    pub const OFF_REFMINI_B: u32 = 0x24;
    /// +0x2c＝模型路径槽（e0279 队色回调 [ecx+0x2c]＋slot13 释放体双 join）。
    pub const OFF_MODEL_PATH: u32 = 0x2c;
    /// +0x30＝内嵌 Position 位置包装器（vt 0x6f98b2ec 8 槽·E-0250 join）。
    pub const OFF_POSITION: u32 = 0x30;
    /// +0x40＝模型参数带槽 1（R400 slot14 set FUN_6f04e0b0/slot15 读）。
    pub const OFF_MODEL_PARAM1: u32 = 0x40;
    /// +0x44＝克隆链句柄（e0300 slot24 克隆链写站域 join）。
    pub const OFF_CLONE_HANDLE: u32 = 0x44;
    /// word+0x48＝队色/挂接旗字（低 8 位=队色槽号 e0279／bit10=持有物品挂接旗
    /// R400 slot23 门／bit8=静态面零站死位候选·双通道负结论）。
    pub const OFF_TEAM_COLOR_WORD: u32 = 0x48;
    /// word+0x4a＝第二 16 位参（与 +0x48 成对处理·R400）。
    pub const OFF_WORD_4A: u32 = 0x4a;
    /// +0x50/+0x54/+0x58/+0x5c＝模型参数带槽 2..5。
    pub const OFF_MODEL_PARAM2: u32 = 0x50;
    pub const OFF_MODEL_PARAM3: u32 = 0x54;
    pub const OFF_MODEL_PARAM4: u32 = 0x58;
    pub const OFF_MODEL_PARAM5: u32 = 0x5c;
    /// +0x60＝布局尾（−1·站 0x6f6bc9b9）。
    pub const OFF_LAYOUT_TAIL: u32 = 0x60;
}

/// cg word+0x48 位域收敛（R416 勘误①② 后实际位域）。
pub mod ghost_word48 {
    /// 低 8 位＝队色槽号（e0279 `word[+0x48]&0xff`→FUN_6f324c90→FUN_6f339390）。
    pub const LOW8_TEAM_SLOT_MASK: u32 = 0xff;
    /// bit10（0x400）＝持有物品挂接旗（slot23 门＋⑨臂两站精读均 0x400·
    /// R416 勘误①「bit10/bit8」记法勘正）。
    pub const BIT10_HOLD_ITEM: u32 = 0x400;
    /// bit8（0x100）＝静态不可达死位候选（全 .text 直接立即数形双通道零站·
    /// R416 勘误②；reg 掩码形数据流未穷举＝保守口径·语义沿留他机）。
    pub const BIT8_DEAD_CANDIDATE: u32 = 0x100;
}

/// cg 借出体同构异型双实例（R398 ③定谳）：模板 CAgentPtr<T> 双实例。
pub mod ghost_borrow {
    /// `CAgentPtr<CGhostImage>` 借出体（id 源＝FUN_6f6bd090 取 'hgw+'；
    /// 站 0x6f1fdadf）。
    pub const FN_BORROW_GHOST: u32 = 0x6f1f_daa0;
    /// `CAgentPtr<CUnit>` 借出体（同构异型·唯一差异 id 源＝FUN_6f667470 取
    /// 'u3w+'·站 0x6f1b96cf；e0279 在档）。
    pub const FN_BORROW_UNIT: u32 = 0x6f1b_9690;
}

/// cg +0x30 内嵌 Position vt（0x6f98b2ec·8 槽·E-0250 包装器族 join 收口；
/// ctor imm 直写＝轻量内嵌形态）。
pub const GHOST_IMAGE_POSITION_VT: u32 = 0x6f98_b2ec;
/// Position vt 8 槽逐值（slot8=0 终止·E-0250 L695/L840 双档对合）。
pub const GHOST_IMAGE_POSITION_VT_TABLE: [u32; 8] = [
    0x6f03_1fb0, // slot0 Release 型转发
    0x6f34_0fa0, // slot1
    0x6f04_3e10, // slot2 位置原语域
    0x6f04_3d80, // slot3 绑 agent 槽位（E-0250 在档）
    0x6f04_3e40, // slot4 位置原语域
    0x6f04_3e60, // slot5 位置原语域
    0x6f03_f380, // slot6
    0x6f03_d880, // slot7
];

/// cg 模型域配套锚（R400 九槽体级 callee·按需消费位）。
pub mod ghost_model_anchors {
    /// slot14 set 族原语 {word+0x48/4a→6f04e050·+0x50→6f04e1d0·
    /// +0x54/+0x58/+0x5c→6f04e110·+0x40→6f04e0b0}（R400）。
    pub const FN_SET_WORD48: u32 = 0x6f04_e050;
    pub const FN_SET_PARAM1: u32 = 0x6f04_e0b0;
    pub const FN_SET_PARAM2: u32 = 0x6f04_e1d0;
    pub const FN_SET_PARAM3_5: u32 = 0x6f04_e110;
    /// slot15 get 族原语 {6f04d420×2·6f04d4f0·6f04d490·6f04d460}（R400）。
    pub const FN_GET_WORD48: u32 = 0x6f04_d420;
    pub const FN_GET_PARAM2: u32 = 0x6f04_d4f0;
    pub const FN_GET_PARAM3_5: u32 = 0x6f04_d490;
    pub const FN_GET_PARAM1: u32 = 0x6f04_d460;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 槽族八值逐位对合（摘要 B 节「基类槽族 +308..+344 八槽逐值」的常量域
    /// 自洽面；逐值机械解析对拍在 tests/battle_input_e0335.rs）。
    #[test]
    fn ability_slot_family_shape() {
        assert_eq!(ABILITY_SLOT_FAMILY_OFFSETS.len(), 8);
        assert_eq!(ABILITY_SLOT_FAMILY_VALUES.len(), 8);
        // 基类槽族首尾（哨兵返回体与尾转基）与文档位序一致。
        assert_eq!(ABILITY_SLOT_FAMILY_OFFSETS[0], 0x308);
        assert_eq!(ABILITY_SLOT_FAMILY_OFFSETS[7], 0x344);
        assert_eq!(ABILITY_SLOT_FAMILY_VALUES[4], 0x6f40_a510); // 按下基体
        assert_eq!(ABILITY_SLOT_FAMILY_VALUES[5], 0x6f41_d170); // 释放基体
    }

    /// CSelectionWar3 ctor 写站清单结构自洽：vt 站首、双 TSHashTable 同构、
    /// 内嵌 CUnitSet 收尾、哨兵组两对（+8/+0xc 与 +0x1b4/+0x1b8）。
    #[test]
    fn selection_ctor_stations_shape() {
        assert_eq!(CSELECTION_CTOR_STATIONS[0].offset, 0x00);
        assert_eq!(
            CSELECTION_CTOR_STATIONS[0].kind,
            StationKind::Vtable(CSELECTION_VT)
        );
        assert_eq!(
            CSELECTION_CTOR_STATIONS[5].kind,
            StationKind::TsHashTable(&TS_HASH_SPEC)
        );
        assert_eq!(CSELECTION_CTOR_STATIONS[6].offset, 0xdc, "第二表同构实参");
        // 哨兵组两对。
        assert_eq!(CSELECTION_CTOR_STATIONS[2].kind, StationKind::SelfAddr);
        assert_eq!(CSELECTION_CTOR_STATIONS[3].kind, StationKind::NotSelfAddr);
        assert_eq!(CSELECTION_CTOR_STATIONS[10].offset, 0x1b4);
        assert_eq!(CSELECTION_CTOR_STATIONS[11].kind, StationKind::NotSelfAddr);
        // 内嵌 CUnitSet 收尾。
        let last = CSELECTION_CTOR_STATIONS.last().expect("非空");
        assert_eq!(last.kind, StationKind::EmbeddedUnitSet);
        assert_eq!(last.offset, CUNITSET_EMBEDDED_BASE);
    }

    /// 布局锚交叉域：CCommandBar 记录侧域（E-0310）与 CAbilityButton 基座
    /// （INPUT-EV2）互不混淆；槽函数锚与行为模块引用同源。
    #[test]
    fn anchors_cross_domain() {
        assert_eq!(CCOMMANDBAR_VT_SLOTS, 27);
        assert_eq!(CABILITYBUTTON_VT_SLOTS, 210);
        assert_eq!(CABILITY_DERIVED_STATIONS, 92);
        // 世界帧容器归属（E-0193a 槽号×4：+0xef→0x3bc）。
        assert_eq!(CGAMEUI_WORLDFRAME_FIELD, 0x3bc);
        // 命令栏宿主域（+0xf2→0x3c8）。
        assert_eq!(GAME_COMMANDBAR_FIELD, 0x3c8);
        // 世界帧 slot 系锚不与他类混淆。
        assert_ne!(wf_slots::SLOT10_WORLD_PICKUP, wf_slots::SLOT11_STATE_UPDATE);
        assert_eq!(CWORLDFRAME_VT_SLOTS, 57);
    }

    /// CGhostImage 布局锚形（R416 聚合终表）：vt 表槽数、类型 id、字段带
    /// 偏移单调、word+0x48 位域收敛、双借出体互异、Position vt 表形。
    #[test]
    fn ghost_image_layout_shape() {
        assert_eq!(GHOST_IMAGE_TYPE_ID, 0x2b77_6768);
        assert_eq!(GHOST_IMAGE_CTOR, 0x6f6b_c900);
        assert_eq!(GHOST_IMAGE_BASE_VT, 0x6f95_0bd0);
        assert_eq!(GHOST_IMAGE_VT, 0x6fa5_0c78);
        assert_eq!(GHOST_IMAGE_VT_SLOTS, 26);
        assert_eq!(GHOST_IMAGE_VT_TABLE.len(), 26);
        // 具名槽贴形（R416 聚合）
        assert_eq!(GHOST_IMAGE_VT_TABLE[2], 0x6f05_6af0);
        assert_eq!(GHOST_IMAGE_VT_TABLE[3], 0x6f02_1bb0);
        assert_eq!(GHOST_IMAGE_VT_TABLE[7], 0x6f6b_d100);
        assert_eq!(GHOST_IMAGE_VT_TABLE[13], 0x6f6b_cf00);
        assert_eq!(GHOST_IMAGE_VT_TABLE[17], 0x6f6b_ccb0);
        assert_eq!(GHOST_IMAGE_VT_TABLE[22], 0x6f6b_d0a0);
        assert_eq!(GHOST_IMAGE_VT_TABLE[24], 0x6f6b_d110);
        assert_eq!(GHOST_IMAGE_VT_TABLE[25], 0x6f68_4743);
        // 字段带偏移单调（ctor 布局 +0x60 尾）
        assert!(ghost_fields::OFF_HANDLE_PAIR < ghost_fields::OFF_OBSERVER_SUB);
        assert!(ghost_fields::OFF_OBSERVER_SUB < ghost_fields::OFF_REFMINI_A);
        assert!(ghost_fields::OFF_REFMINI_B < ghost_fields::OFF_MODEL_PATH);
        assert!(ghost_fields::OFF_MODEL_PATH < ghost_fields::OFF_POSITION);
        assert!(ghost_fields::OFF_POSITION < ghost_fields::OFF_MODEL_PARAM1);
        assert!(ghost_fields::OFF_MODEL_PARAM1 < ghost_fields::OFF_CLONE_HANDLE);
        assert!(ghost_fields::OFF_CLONE_HANDLE < ghost_fields::OFF_TEAM_COLOR_WORD);
        assert!(ghost_fields::OFF_WORD_4A < ghost_fields::OFF_MODEL_PARAM2);
        assert!(ghost_fields::OFF_MODEL_PARAM5 < ghost_fields::OFF_LAYOUT_TAIL);
        assert_eq!(ghost_fields::OFF_LAYOUT_TAIL, 0x60);
        // word+0x48 位域收敛（R416 勘误①②）
        assert_eq!(ghost_word48::LOW8_TEAM_SLOT_MASK, 0xff);
        assert_eq!(ghost_word48::BIT10_HOLD_ITEM, 0x400);
        assert_eq!(ghost_word48::BIT8_DEAD_CANDIDATE, 0x100);
        // 双借出体互异（同构异型）
        assert_ne!(ghost_borrow::FN_BORROW_GHOST, ghost_borrow::FN_BORROW_UNIT);
        // Position vt 表形（8 槽·slot3 绑 agent）
        assert_eq!(GHOST_IMAGE_POSITION_VT, 0x6f98_b2ec);
        assert_eq!(GHOST_IMAGE_POSITION_VT_TABLE.len(), 8);
        assert_eq!(GHOST_IMAGE_POSITION_VT_TABLE[3], 0x6f04_3d80);
        // 模型域 set/get 对偶互异
        assert_ne!(
            ghost_model_anchors::FN_SET_WORD48,
            ghost_model_anchors::FN_GET_WORD48
        );
    }
}
