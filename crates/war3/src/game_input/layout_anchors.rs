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
}
