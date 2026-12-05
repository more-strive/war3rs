//! CONTROL 绑定趟与四态背板写方模型（E-0255 §1 消费；2026-11-17 P2 写码班
//! 线E，纯消费零新取证）。
//!
//! 消费链（证据 ID 全在库）：
//! - **E-0255 §1**（BACKDROP 施加体 0x6f0932b0 九域定谳 + CONTROL 绑定趟
//!   FUN_6f080680 体级 + 四态切换真身链）+ **E-0209 消费注记五**（每型施加
//!   表/CONTROL 预建带 asm/沿留① 收口标记）+ **E-0165**（DialogBackdrop
//!   机制级定谳——DIALOG 侧机制①②③ 已由
//!   [`super::apply_dialog_backdrop_mechanism`] 落码，本模块补 CONTROL 侧）。
//! - 语料对合（`evidence/summaries/hudbd-corpus.txt`）：EscMenuButtonTemplate
//!   五绑定（四 `Control*Backdrop` → BACKDROP 型子帧 + `ControlMouseOverHighlight`
//!   → HIGHLIGHT 型子帧）；GameResultDialog.fdf 三 GLUETEXTBUTTON INHERITS
//!   WITHCHILDREN 继承该模板（E-0177 §8 抽取全文）。
//!
//! 三面模型（写方落码；**显式不猜**清单见模块尾）：
//! 1. [`control_binding_trip`]——CONTROL 施加体构建期绑定趟：六槽 STRSET 读
//!    +型门+consumed 标记（[`ControlBindingSlot`]）；
//! 2. [`ControlButtonState`]——四态切换写方：CButtonFrame 旗标字/粘滞域/
//!    置位·清位原语 asm 形+变化→0x40090068 观察者分发事件记录；
//! 3. [`BACKDROP_RUNTIME_FIELD_WRITES`]——BACKDROP 施加体运行背板配置域写表
//!    +脏标（[`BACKDROP_DIRTY_FIELD_OFF`]）；
//! 4. [`ATTR_DOMAIN_WRITES`]（增补E 消费段，2026-11-17 W2 班线F）——ATTR
//!    域值直通 def 偏移全表+取值原语族（施加体读侧↔属性写侧双端对合）。
//! 5. [`four_state`]（E-0333 ⑥／契约 H7，2026-12-05 HUD-W 消费）——状态位
//!    写方全集（置位／清位／使能槽／变化槽）与位→面板帧映射 `FUN_6f0bf4f0`
//!    三段（收口下条「位义未逐位」）；
//! 6. [`text_color`]（E-0333 ⑥／契约 H8）——文本帧状态色选择与灰度体。
//!
//! **显式不猜**（未证域不落行为，只登记）：
//! - ~~旗标字各位→四态背板面帧的映射~~ **已收口**（E-0333 ⑥：
//!   `FUN_6f0bf4f0` 三段映射落 [`four_state`]；旧句「E-0255 §1 只证机制
//!   链，位义未逐位」止于 E-0255 范围——位义＝位 1 enabled／位 2 高亮／
//!   位 4 pushed，选板四态见 [`four_state::four_state`]）；
//! - vt+0xf0 内 `FUN_6f09cca0(0,0,0)` 臂（体未投=不透明步，事件面只记录
//!   「臂存在且形参三零」不伪造语义；E-0333 ⑥ 补其触发门＝变化位含 1 ∧
//!   悬停对象为本控件 ∧ ¬enabled，落 [`four_state::state_changed`]——体
//!   内部仍未投）；
//! - 第五/六槽语料属性名全对合（第五槽 HIGHLIGHT↔0x12 为语料型名对合标注，
//!   非引擎名录直证；第六槽属性名 E-0255 沿留⑥——模型恒空槽）；
//! - def 侧 STRSET 偏移→FDF 属性名全映射（E-0073 属性注册表域，沿留⑤）。

use crate::fdf::tree::{FrameTree, Node, NodeId, NodeKind};

pub mod four_state;
pub mod text_color;

// ─────────────────────────
// 引擎锚（E-0255 §1 / E-0209 消费注记五 asm 定谳）
// ─────────────────────────

/// CONTROL 施加体（E-0209 每型施加表：`PTR_LAB_6f95a4a0[型序]` CONTROL 臂）。
pub const CONTROL_APPLY_BODY_VA: u32 = 0x6f09_2c50;
/// CONTROL 绑定趟（E-0255 §1 体级定谳；callers={CONTROL 施加体}唯一=构建期
/// 专用——E-0209 沿留① 本体收口）。
pub const CONTROL_BINDING_TRIP_VA: u32 = 0x6f08_0680;
/// BACKDROP 施加体（施加表 BACKDROP 臂；DIALOG 机制③ 纹理域直写同体）。
pub const BACKDROP_APPLY_BODY_VA: u32 = 0x6f09_32b0;
/// 纹理安装深层（九参主安装；背景空/缺→FUN_6f1974f0 品红缺省纹理站）。
pub const BACKDROP_TEXTURE_INSTALL_VA: u32 = 0x6f0a_6490;
/// 平铺变体安装（分支门 def+0x17c 非空臂）。
pub const BACKDROP_TILE_VARIANT_INSTALL_VA: u32 = 0x6f0a_62a0;
/// BACKDROP 分支门（def+0x17c：非空→平铺变体，空→九参主安装）。
pub const BACKDROP_TILE_BRANCH_GATE_OFF: u32 = 0x17c;
/// 四态背板预建体（E-0209 消费注记五：CControl.cpp:0x343/34c/355/35e 四站；
/// 每态 Ordinal_401(0x1dc) 建 CBackdropFrame→bd750 填满控件→vt+0xd0 隐藏）。
pub const CONTROL_PREBUILD_BODY_VA: u32 = 0x6f0b_e5a0;
/// 预建背板帧存储槽（控件 +0x1bc/+0x1c0/+0x1c4/+0x1c8，E-0209 消费注记五）。
pub const CONTROL_PREBUILT_STORAGE_OFF: [u32; 4] = [0x1bc, 0x1c0, 0x1c4, 0x1c8];

/// CButtonFrame 旗标字（E-0255 §1 四态切换状态字）。
pub const BUTTON_FLAG_WORD_OFF: u32 = 0x1d4;
/// CButtonFrame 粘滞域（置位/清位原语并入项；写方未逐=模型只读并入）。
pub const BUTTON_STICKY_DOMAIN_OFF: u32 = 0x1d8;
/// 置位原语（asm 形 `[+0x1d4] |= param|[+0x1d8]`；变化→vt+0xf0 虚调）。
pub const STATE_SET_PRIMITIVE_VA: u32 = 0x6f0b_e2d0;
/// 清位原语（对称 `(~param&old)|[+0x1d8]`）。
pub const STATE_CLEAR_PRIMITIVE_VA: u32 = 0x6f0b_f2f0;
/// 位测试谓词（`[+0x1d4]&p==p` 纯位测试——E-0255 §1 消费注记八销案标注）。
pub const STATE_BIT_TEST_VA: u32 = 0x6f0b_e360;
/// vt+0xf0（槽 60）＝四态显隐切换真身链首（read_bytes 0x6f95b408 钉定）。
pub const STATE_DISPATCH_SLOT_VA: u32 = 0x6f0b_efd0;
/// 观察者查询键（FUN_6f0be4f0→FUN_6f0566d0(0x40090068)；命中→DAT_6fb664c4）。
pub const OBSERVER_KEY_STATE_DISPATCH: u32 = 0x4009_0068;
/// 观察者查询原语（E-0177 事件注册/查询原语五体收口同体）。
pub const OBSERVER_QUERY_VA: u32 = 0x6f05_66d0;

// ─────────────────────────
// CONTROL 绑定趟（FUN_6f080680 模型）
// ─────────────────────────

/// 绑定趟六槽 STRSET 读偏移与槽存储偏移（def 侧；E-0255 §1 清 `+0x170..+0x184`
/// 六槽→六次 STRSET 读）。
pub const CONTROL_STRSET_SLOTS: [(u32, u32); 6] = [
    (0x128, 0x170),
    (0x134, 0x174),
    (0x140, 0x178),
    (0x14c, 0x17c),
    (0x158, 0x180),
    (0x164, 0x184),
];

/// 前四槽型门（子型 `[子+0x2c]==7`＝BACKDROP 型序；E-0255 §1）。
pub const CONTROL_SLOT_GATE_BACKDROP: u32 = 7;
/// 第五槽型门（`==0x12`；语料型名对合=HIGHLIGHT——见
/// [`CONTROL_BIND_NAMES`] 注）。
pub const CONTROL_SLOT_GATE_HIGHLIGHT: u32 = 0x12;

/// 语料侧五绑定属性名（E-0209 沿留补录一 EscMenuButtonTemplate 五名；attr 码
/// 见 `framedef::attr_names` 0x147/0x148/0x149/0x14a/0x14c）。与六槽对合：
/// 前四名↔槽 1..4（BACKDROP 型门），第五名↔槽 5（HIGHLIGHT 语料型名↔0x12
/// 门=对合标注非引擎名录直证）；槽 6 属性名 E-0255 沿留⑥——模型恒空槽。
pub const CONTROL_BIND_NAMES: [&str; 5] = [
    "ControlBackdrop",
    "ControlPushedBackdrop",
    "ControlDisabledBackdrop",
    "ControlDisabledPushedBackdrop",
    "ControlMouseOverHighlight",
];

/// 绑定槽型门（[`ControlBindingSlot::gate`] 值域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlSlotGate {
    /// BACKDROP 型序门（槽 1..4）。
    Backdrop,
    /// 0x12 型序门（槽 5；语料对合=HIGHLIGHT）。
    Highlight,
    /// 门未在证据正文单独陈述（槽 6；E-0255 沿留⑥）。
    Unstated,
}

/// 一条绑定槽（[`control_binding_trip`] 产物行）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlBindingSlot {
    /// 槽序（0..6＝STRSET 读序）。
    pub slot: usize,
    /// def 侧 STRSET 读偏移。
    pub strset_off: u32,
    /// def 侧槽存储偏移。
    pub storage_off: u32,
    /// 语料侧绑定属性名（槽 6=None——沿留⑥）。
    pub bind_name: Option<&'static str>,
    /// 型门。
    pub gate: ControlSlotGate,
    /// 命中的子定义名（按名比对+型门全过；未命中=None）。
    pub bound_child: Option<String>,
    /// consumed 标记（引擎=子定义 +8=1，绑定趟命中即置；绑定子不产独立
    /// 运行帧——E-0209 消费注记五 机制①同语义 CONTROL 侧）。
    pub consumed: bool,
}

/// 語料侧型名→型门匹配（BACKDROP 子声明直等；0x12 门=HIGHLIGHT 型名对合
/// ——标注见 [`CONTROL_SLOT_GATE_HIGHLIGHT`]）。
fn gate_matches(gate: ControlSlotGate, frame_type: &str) -> bool {
    match gate {
        ControlSlotGate::Backdrop => frame_type == "BACKDROP",
        ControlSlotGate::Highlight => frame_type == "HIGHLIGHT",
        ControlSlotGate::Unstated => false, // 槽 6 不猜：恒不命中
    }
}

/// CONTROL 绑定趟模型（FUN_6f080680 消费；语料载体=属性名→子定义按名比对
/// +型门）。对 `tree` 内 `root_id`（CONTROL 族定义节点）按六槽序产出绑定槽：
/// 属性值（绑定面帧名）命中直接子定义且型门过 ⇒ `bound_child`+`consumed`
/// （引擎=子定义指针存槽+子 +8=1）；未命中槽保持空（如实登记）。
///
/// 引擎注记：绑定趟清六槽后逐槽 STRSET 读+子链扫描（Ordinal_508 名比对），
/// 命中即停（`consumed` 子不再被实例化趟建立——E-0209 消费注记五 机制①）。
/// 本模型为定义侧普查（bind 期），不建帧不置 arena 位。
pub fn control_binding_trip(tree: &FrameTree, root_id: NodeId) -> Vec<ControlBindingSlot> {
    let Some(root) = tree.node(root_id) else {
        return Vec::new();
    };
    let mut slots = Vec::with_capacity(CONTROL_STRSET_SLOTS.len());
    for (i, &(strset_off, storage_off)) in CONTROL_STRSET_SLOTS.iter().enumerate() {
        let bind_name = CONTROL_BIND_NAMES.get(i).copied();
        let gate = match i {
            0..=3 => ControlSlotGate::Backdrop,
            4 => ControlSlotGate::Highlight,
            _ => ControlSlotGate::Unstated,
        };
        // 属性值=绑定面帧名（语料形 `ControlBackdrop "ButtonBackdropTemplate"`）。
        let wanted = bind_name.and_then(|name| {
            root.properties
                .iter()
                .find(|p| p.name == name)
                .and_then(|p| p.values.first())
                .and_then(|v| match v {
                    crate::fdf::Value::Str(s) => Some(s.as_str()),
                    _ => None,
                })
        });
        // 子链按名比对+型门（引擎=Ordinal_508 名比对+子型[0x2c] 门）。
        let bound_child = wanted.and_then(|name| {
            root.children.iter().find_map(|&child| {
                let Some(child) = tree.node(child) else {
                    return None;
                };
                let NodeKind::Frame { frame_type } = &child.kind else {
                    return None;
                };
                if child.name.as_deref() == Some(name) && gate_matches(gate, frame_type) {
                    Some(name.to_string())
                } else {
                    None
                }
            })
        });
        slots.push(ControlBindingSlot {
            slot: i,
            strset_off,
            storage_off,
            bind_name,
            gate,
            consumed: bound_child.is_some(),
            bound_child,
        });
    }
    slots
}

// ─────────────────────────
// 四态切换写方（CButtonFrame 旗标带模型）
// ─────────────────────────

/// 四态切换分发事件（vt+0xf0 链记录；asm 形逐字段，见字段注）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateDispatch {
    /// 变化前旗标字。
    pub flags_before: u32,
    /// 变化后旗标字。
    pub flags_after: u32,
    /// 分发链锚（vt+0xf0 槽60 体=FUN_6f0befd0）。
    pub dispatch_slot_va: u32,
    /// 观察者查询键（0x40090068；命中→DAT_6fb664c4=同键）。
    pub observer_key: u32,
    /// bit0 特殊臂在形（`param&1 ∧ DAT_6fbb9d98==this ∧ !位测试(1)`→
    /// `FUN_6f09cca0(0,0,0)`——体未投=不透明步如实登记，不伪造语义）。
    pub bit0_arm_present: bool,
}

/// CButtonFrame 四态旗标带模型（+0x1d4 旗标字/+0x1d8 粘滞域；置位
/// [`STATE_SET_PRIMITIVE_VA`]/清位 [`STATE_CLEAR_PRIMITIVE_VA`] asm 形转录）。
///
/// 事件面：旗标字变化 ⇒ [`StateDispatch`]（vt+0xf0→观察者查询 0x40090068
/// →`vt[0]` 分发——E-0255 §1 四态显隐切换真身链）。**E-0333 ⑥ 勘注**：位→
/// 面板帧映射已由 [`four_state`]（`FUN_6f0bf4f0` 三段）收口；本模型保留为
/// 旗标带与分发事件的既有读面（完整写方含能力位／四态槽／引用计数＝
/// [`four_state::ControlState`]），不选面。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ControlButtonState {
    flags: u32,
    sticky: u32,
}

impl ControlButtonState {
    /// 置位原语（FUN_6f0be2d0 asm 形：`flags |= mask|sticky`）。
    /// 返回 `Some(分发事件)`＝旗标字变化（vt+0xf0 虚调条件）。
    pub fn set_state(&mut self, mask: u32) -> Option<StateDispatch> {
        let before = self.flags;
        self.flags |= mask | self.sticky;
        self.changed(before)
    }

    /// 清位原语（FUN_6f0bf2f0 对称形：`flags = (!mask&old)|sticky`）。
    pub fn clear_state(&mut self, mask: u32) -> Option<StateDispatch> {
        let before = self.flags;
        self.flags = (!mask & before) | self.sticky;
        self.changed(before)
    }

    /// 位测试谓词（FUN_6f0be360：`flags&mask==mask`）。
    pub fn has(&self, mask: u32) -> bool {
        self.flags & mask == mask
    }

    /// 旗标字读面（+0x1d4 原值）。
    pub fn flags(&self) -> u32 {
        self.flags
    }

    /// 粘滞域写面（+0x1d8 写方未逐=显式输入）。
    pub fn set_sticky(&mut self, sticky: u32) {
        self.sticky = sticky;
    }

    fn changed(&self, before: u32) -> Option<StateDispatch> {
        (self.flags != before).then(|| StateDispatch {
            flags_before: before,
            flags_after: self.flags,
            dispatch_slot_va: STATE_DISPATCH_SLOT_VA,
            observer_key: OBSERVER_KEY_STATE_DISPATCH,
            bit0_arm_present: true,
        })
    }
}

// ─────────────────────────
// BACKDROP 施加体运行背板配置域写表（0x6f0932b0 asm 定谳）
// ─────────────────────────

/// 运行背板（E-0209 注记五「+0x1b8..0x1d8 九域直写」逐域）配置域写表：
/// `(运行域偏移, def 源域偏移, 写门)`——E-0255 §1 asm 级：
/// +0x1b8←def+0x11c（门 def+0x110 bit0）/+0x1bc←def+0x120（门 bit1）/
/// +0x1c0←def+0x188/+0x1c4←def+0x190/+0x1c8..+0x1d4←def 浮点
/// +0x128/+0x12c/+0x130/+0x124（任一非零才写）。
pub const BACKDROP_RUNTIME_FIELD_WRITES: [(&str, u32, u32, &str); 8] = [
    ("+0x1b8", 0x1b8, 0x11c, "门 def+0x110 bit0"),
    ("+0x1bc", 0x1bc, 0x120, "门 def+0x110 bit1"),
    ("+0x1c0", 0x1c0, 0x188, ""),
    ("+0x1c4", 0x1c4, 0x190, ""),
    ("+0x1c8", 0x1c8, 0x128, "浮点·任一非零才写"),
    ("+0x1cc", 0x1cc, 0x12c, "浮点"),
    ("+0x1d0", 0x1d0, 0x130, "浮点"),
    ("+0x1d4", 0x1d4, 0x124, "浮点"),
];

/// 运行背板脏标域（三处写 1——E-0255 §1）。
pub const BACKDROP_DIRTY_FIELD_OFF: u32 = 0x1d8;

/// BACKDROP def STRSET 六读偏移与域角色（+0x134=背景贴图名；+0x140/14c/158/
/// 164/170=边缘五件——角色标注出自施加体读序语境；偏移→FDF 属性名全映射
/// 归 E-0073 域沿留⑤，本表不映射）。
pub const BACKDROP_DEF_STRSET_READS: [(u32, &str); 6] = [
    (0x134, "背景贴图名"),
    (0x140, "边缘件"),
    (0x14c, "边缘件"),
    (0x158, "边缘件"),
    (0x164, "边缘件"),
    (0x170, "边缘件"),
];

// ─────────────────────────
// ATTR 域值直通表（E-0255 取证增补一 增补E 消费，2026-11-17 W2 班线F）
// ─────────────────────────

/// ATTR 取值原语族（增补E：一级 handler 体级取值三原语）。
pub const ATTR_READ_STRING_VA: u32 = 0x6f07_f9c0; // 串值
pub const ATTR_READ_FLOAT_VA: u32 = 0x6f07_f8b0; // 浮点值
pub const ATTR_READ_TAIL_VA: u32 = 0x6f07_f860; // 收尾恒值（0x2c）

/// ATTR 域值直通 def 偏移全表（增补E 零间接定谳；施加体九域读侧↔属性写侧
/// 双端对合——读侧=[`BACKDROP_RUNTIME_FIELD_WRITES`]，写侧=本表）。
/// `(属性名, attr 码, def 写偏移, 写形)`：
/// - 布尔域 `=1`；浮点四浮点族 `+0x124..+0x130`（BackgroundInsets）；
/// - `BackgroundSize`/`CornerSize` 共 `def+0x110` 位域（`|=2`/`|=1`）+值域；
/// - `ControlShortcutKey`=首字符大写化键码；`ControlStyle`=名表解析
///   （0x6f959b28 指针表 11 项×0xc，Ordinal_508 逐名比对，首名锚
///   PTR_s_AUTODOWN 族）。
pub const ATTR_DOMAIN_WRITES: [(&str, u32, u32, &str); 10] = [
    ("TileBackground", 0x122, 0x118, "=1"),
    (
        "BackgroundInsets",
        0x123,
        0x124,
        "四浮点→+0x124/128/12c/130",
    ),
    ("CornerFlags", 0x125, 0x114, "FUN_6f082e90() 解析"),
    ("CornerSize", 0x126, 0x110, "|=1 +0x11c=v"),
    ("BackgroundSize", 0x127, 0x110, "|=2 +0x120=v"),
    ("HalfSides", 0x12c, 0x188, "=1"),
    ("BlendAll", 0x12d, 0x18c, "=1"),
    ("Mirrored", 0x12f, 0x190, "=1"),
    ("ControlStyle", 0x146, 0x18c, "名表解析"),
    ("ControlShortcutKey", 0x14d, 0x188, "首字符大写化→键码"),
];

/// CONTROL 画布属性（ControlArt→FUN_6f080c80——装配域非直写域，单列）。
pub const ATTR_CONTROL_ART_VA: u32 = 0x6f08_0c80;
/// ControlStyle 名表（指针表 11 项×0xc；Ordinal_508 名比对）。
pub const ATTR_STYLE_NAME_TABLE_VA: u32 = 0x6f95_9b28;

/// 运行背板配置面（语料载体值+运行域写表引用；施加到预建/内建背板帧——
/// FDF 背板子帧不产独立运行帧，E-0209 消费注记五 机制①③）。
#[derive(Debug, Clone, PartialEq)]
pub struct BackdropRuntimeConfig {
    /// 背景贴图名（def +0x134 STRSET 读↔语料 `BackdropBackground` 值——
    /// 语料侧同名域对合标注，非引擎名录直证）。
    pub background: Option<String>,
    /// 边缘文件名（语料 `BackdropEdgeFile`；五件全映射沿留⑤）。
    pub edge_file: Option<String>,
    /// 脏标（+0x1d8=1 施加即置）。
    pub dirty: bool,
}

/// 背板子定义→运行背板配置面（语料载体读取；空定义返 `None`——施加体
/// STRSET 空回落 0x6f950d90 空串的模型面=无配置）。
pub fn backdrop_runtime_config(node: &Node) -> Option<BackdropRuntimeConfig> {
    let read = |name: &str| -> Option<String> {
        node.properties
            .iter()
            .find(|p| p.name == name)
            .and_then(|p| p.values.first())
            .and_then(|v| match v {
                crate::fdf::Value::Str(s) => Some(s.clone()),
                _ => None,
            })
    };
    let background = read("BackdropBackground");
    let edge_file = read("BackdropEdgeFile");
    if background.is_none() && edge_file.is_none() {
        return None;
    }
    Some(BackdropRuntimeConfig {
        background,
        edge_file,
        dirty: true,
    })
}

/// CONTROL 族定义树绑定普查：逐节点跑 [`control_binding_trip`]，返回
/// `(定义名, 绑定槽表)`（bind 期审计面；语料门=任一绑定名在身——GLUE 族
/// 派生帧的 declared 型名与引擎型序的映射沿 frametype 派生表，定义树侧以
/// 属性面承载 CONTROL 族判定）。
pub fn control_binding_census(tree: &FrameTree) -> Vec<(&str, Vec<ControlBindingSlot>)> {
    let mut out = Vec::new();
    for node in tree.nodes() {
        // CONTROL 族判定=语料属性面（任一绑定名在身；型序→施加表 CONTROL 臂
        // 的引擎侧判据为 def 型序，定义树侧以属性面承载）。
        let has_binding = CONTROL_BIND_NAMES
            .iter()
            .any(|n| node.properties.iter().any(|p| p.name == *n));
        if has_binding {
            out.push((
                node.name.as_deref().unwrap_or(""),
                control_binding_trip(tree, node.id),
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_machine_asm_shaped_primitives() {
        // 置位 asm 形：flags |= mask|sticky；变化→分发事件（vt+0xf0 链）。
        let mut st = ControlButtonState::default();
        let d1 = st.set_state(0x1).expect("0→0x1 应变化");
        assert_eq!(d1.flags_before, 0);
        assert_eq!(d1.flags_after, 1);
        assert_eq!(d1.observer_key, OBSERVER_KEY_STATE_DISPATCH);
        assert_eq!(d1.dispatch_slot_va, STATE_DISPATCH_SLOT_VA);
        assert!(d1.bit0_arm_present);
        // 同位重置=无变化（vt+0xf0 虚调条件=变化才调）。
        assert!(st.set_state(0x1).is_none());
        // 清位对称形：(~mask&old)|sticky。
        let d2 = st.clear_state(0x1).expect("清位应变化");
        assert_eq!(d2.flags_after, 0);
        // 粘滞域并入：置位/清位两侧都并入 sticky（asm 形逐字段）。
        st.set_sticky(0x8);
        let d3 = st
            .set_state(0x0)
            .expect("mask 0 仍并入粘滞域（|=0|0x8）→0x8 变化");
        assert_eq!((d3.flags_before, d3.flags_after), (0, 0x8));
        st.clear_state(0x8);
        assert_eq!(st.flags(), 0x8, "清位并入粘滞域（(~m&old)|sticky）");
        st.set_state(0x2);
        assert_eq!(st.flags(), 0xa, "置位并入粘滞域（|=m|sticky）");
        // 位测试谓词（FUN_6f0be360）。
        assert!(st.has(0x2 | 0x8));
        assert!(!st.has(0x1));
    }

    #[test]
    fn write_tables_asm_faithful() {
        // 运行域写表八域+脏标+六读钉值（E-0255 §1 asm 定谳）。
        assert_eq!(BACKDROP_RUNTIME_FIELD_WRITES.len(), 8);
        assert_eq!(
            BACKDROP_RUNTIME_FIELD_WRITES[0],
            ("+0x1b8", 0x1b8, 0x11c, "门 def+0x110 bit0")
        );
        assert_eq!(BACKDROP_RUNTIME_FIELD_WRITES[1].2, 0x120);
        assert_eq!(BACKDROP_RUNTIME_FIELD_WRITES[4].2, 0x128);
        assert_eq!(BACKDROP_RUNTIME_FIELD_WRITES[7].2, 0x124);
        assert_eq!(BACKDROP_DIRTY_FIELD_OFF, 0x1d8);
        assert_eq!(BACKDROP_DEF_STRSET_READS[0], (0x134, "背景贴图名"));
        assert_eq!(BACKDROP_DEF_STRSET_READS.len(), 6);
        assert_eq!(BACKDROP_TILE_BRANCH_GATE_OFF, 0x17c);
        // 绑定趟偏移族+型门+预建存储槽+旗标带偏移钉值。
        assert_eq!(
            CONTROL_STRSET_SLOTS,
            [
                (0x128, 0x170),
                (0x134, 0x174),
                (0x140, 0x178),
                (0x14c, 0x17c),
                (0x158, 0x180),
                (0x164, 0x184)
            ]
        );
        assert_eq!(CONTROL_SLOT_GATE_BACKDROP, 7);
        assert_eq!(CONTROL_SLOT_GATE_HIGHLIGHT, 0x12);
        assert_eq!(CONTROL_PREBUILT_STORAGE_OFF, [0x1bc, 0x1c0, 0x1c4, 0x1c8]);
        assert_eq!(BUTTON_FLAG_WORD_OFF, 0x1d4);
        assert_eq!(BUTTON_STICKY_DOMAIN_OFF, 0x1d8);
        // 语料五绑定名（E-0209 沿留补录一）+ 引擎锚（E-0255 §1）。
        assert_eq!(
            CONTROL_BIND_NAMES,
            [
                "ControlBackdrop",
                "ControlPushedBackdrop",
                "ControlDisabledBackdrop",
                "ControlDisabledPushedBackdrop",
                "ControlMouseOverHighlight"
            ]
        );
        assert_eq!(CONTROL_BINDING_TRIP_VA, 0x6f08_0680);
        assert_eq!(CONTROL_APPLY_BODY_VA, 0x6f09_2c50);
        assert_eq!(BACKDROP_APPLY_BODY_VA, 0x6f09_32b0);
        assert_eq!(CONTROL_PREBUILD_BODY_VA, 0x6f0b_e5a0);
        assert_eq!(STATE_SET_PRIMITIVE_VA, 0x6f0b_e2d0);
        assert_eq!(STATE_CLEAR_PRIMITIVE_VA, 0x6f0b_f2f0);
        assert_eq!(STATE_BIT_TEST_VA, 0x6f0b_e360);
        assert_eq!(STATE_DISPATCH_SLOT_VA, 0x6f0b_efd0);
        assert_eq!(OBSERVER_QUERY_VA, 0x6f05_66d0);
    }

    #[test]
    fn attr_domain_writes_pins() {
        // 增补E 域值直通全表（零间接）：10 行钉值+取值原语族+名表锚。
        assert_eq!(ATTR_DOMAIN_WRITES.len(), 10);
        assert_eq!(
            ATTR_DOMAIN_WRITES[0],
            ("TileBackground", 0x122, 0x118, "=1")
        );
        assert_eq!(
            ATTR_DOMAIN_WRITES[1],
            (
                "BackgroundInsets",
                0x123,
                0x124,
                "四浮点→+0x124/128/12c/130"
            )
        );
        assert_eq!(
            ATTR_DOMAIN_WRITES[3],
            ("CornerSize", 0x126, 0x110, "|=1 +0x11c=v")
        );
        assert_eq!(
            ATTR_DOMAIN_WRITES[4],
            ("BackgroundSize", 0x127, 0x110, "|=2 +0x120=v")
        );
        assert_eq!(
            ATTR_DOMAIN_WRITES[8],
            ("ControlStyle", 0x146, 0x18c, "名表解析")
        );
        assert_eq!(
            ATTR_DOMAIN_WRITES[9],
            ("ControlShortcutKey", 0x14d, 0x188, "首字符大写化→键码")
        );
        // 取值原语族（串值/浮点值/收尾恒值）+CONTROL 画布装配+Style 名表。
        assert_eq!(ATTR_READ_STRING_VA, 0x6f07_f9c0);
        assert_eq!(ATTR_READ_FLOAT_VA, 0x6f07_f8b0);
        assert_eq!(ATTR_READ_TAIL_VA, 0x6f07_f860);
        assert_eq!(ATTR_CONTROL_ART_VA, 0x6f08_0c80);
        assert_eq!(ATTR_STYLE_NAME_TABLE_VA, 0x6f95_9b28);
        // 双端对合：写侧 BackgroundSize/CornerSize 位域（+0x110）与施加体
        // 读侧 def+0x110 位测同域（读侧表 BACKDROP_RUNTIME_FIELD_WRITES 门
        // 域 def+0x110 bit0/bit1——CornerSize=bit0/BackgroundSize=bit1）。
        assert_eq!(ATTR_DOMAIN_WRITES[3].2, 0x110);
        assert_eq!(ATTR_DOMAIN_WRITES[4].2, 0x110);
    }
}
