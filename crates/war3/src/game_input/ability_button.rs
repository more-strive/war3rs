//! 能力按钮事件臂与派发合同（E-0335 INPUT-EV2 增补 Q1 消费；纯核——基座
//! CAbilityButton 基类语义＋键表走查派发＋刷新侧链锚；92 派生类覆写体不
//! 在本刀，沿留）。
//!
//! # 证据链（INPUT-EV2 Q1；摘要 A/B 节 58 断言背书）
//!
//! - **基座=92 个能力派生类公共基**：vt=0x6f997a60（210 槽，slot3=
//!   0x6f4065e0）；`.text` 恰 92 个 `C7 06 [esi],vt` 基写站（派生 ctor 内联）。
//! - **事件臂合同（slot3=this=按钮；event）**：`ebx=[event+8]`→与
//!   **[vt+0x308]()（主键取值器）**对拍，命中→`call [vt+0x330]`；否则与
//!   **[vt+0x318]()（次键取值器）**对拍（哨兵 [0x6fa4a5d8]=0xd0142＝无次键），
//!   命中→`call [vt+0x334]`；他态返 0。基实现：+0x308/+0x318＝常量哨兵返回
//!   （真字节 A1 d8a5a46f C3，uc_emu32 G1/G2 过）；+0x330/+0x334＝转发
//!   [vt+0x338]=0x6f40a510（按下）／[vt+0x33c]=0x6f41d170（释放）。
//! - **按下/释放双态锁存**：`[this+0x20]&0x80`——按下臂置位→尾转 `[vt+0x340]`
//!   （基=thunk，派生覆写＝逐能力动作·沿留）；释放臂清位→`[vt+0x344]`；
//!   次键存在（+0x318≠哨兵）时 `[vt+0x1b8]()`→0x6f471d50(unit,obj)；尾
//!   `call 0x6f3e4860(this)` 刷新。宿主单位=[this+0x30]，空则 0x6f038ae0 补取。
//! - **禁用支直发链**（按下基体内；门＝[unit+0x5c]&0x100000 ∨ [unit+0x54]>0
//!   ∨ &0x200000）：`unit->vt+0xec(0,1,1)`（owner 槽）→**COrderImm_Ctor@
//!   0x6f673200(getter()，edx=owner)**→**0x6f674540(unit; order)** 提交
//!   （E-0310 事实五构造体同源）。
//! - **派发合同定谳**：键表走查体 0x6f056340（slot5 链 0x6f056300→0x6f056340）
//!   匹配节点（[node+4]==key）后**写 [事件+8]=节点+0xc（注册码）再
//!   `call [节点 vt+0xc]`＝slot3（ecx=事件）**——事件臂对拍对象＝注册码；
//!   主/次取值器区分按钮注册的双码；失效节点（[node+8]==0）摘链＋TRefCnt
//!   释放＋全局表 0x6fbb8784 移除。**INPUT-EV3 Q1/Q3 逐句精化**：命中不即停
//!   ——整桶走完；返回值=任一 handler 返非零；死门摘链=走查深度计数
//!   byte0==1 仅顶层（[`KeyTable::walk`] 承载）。
//! - **刷新侧链**：`call [vt+0x308]` 结果→edx 站 0x6f3d7c10→0x6f358b10（壳：
//!   CGameUI_Accessor 门）→0x6f34ed40：本机槽 FUN_6f1c3330→可选门
//!   FUN_6f272c50＋可见门 0x6f66e710→FindButton@0x6f398950（bar=[game+0x3c8]；
//!   未命中则信息条侧 0x6f3989b0）→0x6f3afe40(rec,0)＝rec 方法（arg0==0 释
//!   [rec+0x6d4]——INPUT-EV3 Q2 勘误，旧「按钮重绘」措辞撤）。
//! - **键事件布局**：CButtonFrame 槽3=0x6f0aac60——code=[e+8]∈{0x40060064,
//!   0x40090069}、键值=[e+0x10]（锚单一源=[`super::layout_anchors`]）。
//!
//! # 边界（未证不实现，沿留）
//!
//! - 92 派生类各自的 +0x340/+0x344 覆写体（逐能力动作语义）与「UI 点击命令
//!   按钮帧→构造触发码事件注入」的注入站——不建模，取值器读数=显式输入。
//! - 键表走查逐句已定谳（INPUT-EV3 Q1/Q3 执行台 B/C 节 13 向量＋静态 107
//!   断言）：命中不即停——整桶走完、返回=任一 handler 返非零、死节点摘链
//!   门=走查深度计数 byte0==1 仅顶层（嵌套只跳过）——容器模型见 [`KeyTable`]。
//!   扩容体 0x6f055fd0 迁移逐句未取证——只落触发条件不实现扩容（登记）。
//!   非匹配键死节点的逐节点死门序＝同门承载（C7/C8 向量为匹配键形，注记）。
//! - 热键字符→按钮触发码换算站与聊天互斥门写方未定位（E-0335 沿留③）。

use super::layout_anchors::{
    ABILITY_SENTINEL, CABILITYBUTTON_VT, CABILITY_SLOT3_EVENT_ARM, FN_FIND_BUTTON,
    FN_FIND_BUTTON_INFOBAR,
};

// ─────────────────────────
// 派发与直发链锚
// ─────────────────────────

/// 键表走查体（0x6f056340；slot5 链 0x6f056300→本体）。
pub const FN_KEY_TABLE_WALK: u32 = 0x6f05_6340;
/// 走查匹配站（0x6f056446：`ecx=事件; eax=[node+0xc]; [事件+8]=eax`）。
pub const WALK_MATCH_SITE: u32 = 0x6f05_6446;
/// 走查尾 call 站（0x6f056454：`call [node_vt+0xc]`＝slot3）。
pub const WALK_CALL_SITE: u32 = 0x6f05_6454;
/// 失效节点移除的键表全局（0x6fbb8784；INPUT-EV3 Q3＝节点释放池同址）。
pub const KEY_TABLE_GLOBAL: u32 = 0x6fbb_8784;
/// 注册体（FUN_6f056af0；ret 0xc）与内段（0x6f056b10——INPUT-EV3 Q1）。
pub const FN_REGISTER_BODY: u32 = 0x6f05_6af0;
pub const FN_REGISTER_INNER: u32 = 0x6f05_6b10;
/// 首节点钩（0x6f0566b0：`inc word[+2]` 桶键数＋byte0==0 才扩容检查）。
pub const FN_FIRST_NODE_HOOK: u32 = 0x6f05_66b0;
/// 扩容检查体（0x6f055fd0；桶数倍增、≤0x40 桶上限——**迁移逐句未取证**
/// ，INPUT-EV3 Q1/Q3：只落触发条件不实现扩容）。
pub const FN_RESIZE_CHECK: u32 = 0x6f05_5fd0;
/// 桶上限（0x40）。
pub const MAX_BUCKETS: usize = 0x40;
/// 走查深度入口钩（0x6f0566c0=`inc byte [容器]`）与出口钩（0x6f0562d0=dec）。
pub const FN_WALK_ENTER_HOOK: u32 = 0x6f05_66c0;
pub const FN_WALK_EXIT_HOOK: u32 = 0x6f05_62d0;
/// 走查死节点摘链门站（0x6f0563ea=`cmp byte [容器],1`——深度==1 才摘）。
pub const WALK_DEAD_GATE_SITE: u32 = 0x6f05_63ea;
/// 游标拆卸段（0x6f056d60——桶槽复原/空桶清零＋深度归 0 扩容检查）。
pub const FN_CURSOR_TEARDOWN: u32 = 0x6f05_6d60;
/// 节点分配池名站（0x6f056bd8 `push 0x6fb7b5c0`）与池名值（INPUT-EV3 Q3）。
pub const NODE_POOL_NAME_SITE: u32 = 0x6f05_6bd8;
pub const NODE_POOL_NAME: u32 = 0x6fb7_b5c0;
/// slot5 包装（0x6f056300）、slot4→slot5 转发（0x6f0562e0）、世界帧别名
/// thunk（0x6f0991f0＝slot15/17/18/19 表项）三形状体（INPUT-EV3 Q1/Q3）。
pub const FN_SLOT5_WRAP: u32 = 0x6f05_6300;
pub const FN_SLOT4_FORWARD: u32 = 0x6f05_62e0;
pub const FN_ALIAS_THUNK: u32 = 0x6f09_91f0;
/// slot4 转发槽偏移（`call [vt+0x14]`＝slot5 包装）。
pub const SLOT4_FORWARD_SLOT_OFF: u32 = 0x14;
/// 别名 thunk 戳记域（[事件+0xc]=this）。
pub const EVT_STAMP_OFF: u32 = 0xc;
/// slot5 注册链 E8 站总数（E8 恰 12 站全表——e0335.md「收窄登记与勘误候选」
/// ；构成＝CButtonFrame/CCheckBox ctor 各 1〔E-0108 注册对在档〕＋CGameUI
/// ctor 六自注册＋wf ctor 四注册）。
pub const SLOT5_REG_E8_STATIONS: usize = 12;
/// 模式对象不入 0x6f056af0 注册链（模式事件全经 [CGameUI+0x1b4] 转发）。
pub const MODE_OBJECTS_IN_REG_CHAIN: bool = false;
/// slot5 注册链 push 站全表（静态摘要 Q3 节机械解析；(注册码, 站 VA)；11 站
/// ＝CGameUI ctor 六自注册＋wf ctor 四注册＋CGameUI ctor 0x1a0066 push）。
pub const SLOT5_REG_PUSH_STATIONS: [(u32, u32); 11] = [
    (0x4006_0064, 0x6f34_a4fe),
    (0x4006_0066, 0x6f34_a511),
    (0x4006_0065, 0x6f34_a523),
    (0x4006_0067, 0x6f34_a535),
    (0x4005_00c8, 0x6f34_a547),
    (0x4004_0065, 0x6f34_a559),
    (0x001a_0064, 0x6f35_f94b),
    (0x001a_0065, 0x6f35_f95b),
    (0x001a_0068, 0x6f35_f96d),
    (0x4005_00c9, 0x6f35_f97f),
    (0x001a_0066, 0x6f34_b6ae),
];
/// wf slot2 虚调站（0x1a0066/67 经 wf.slot2＝vt+0x8）与虚调槽偏移、CGameUI
/// ctor 初始 handler push 1 站（INPUT-EV3 Q3）。
pub const WF_SLOT2_CALL_SITE: u32 = 0x6f34_b6ba;
pub const WF_SLOT2_VT_OFF: u32 = 0x8;
pub const CGAMEUI_INIT_HANDLER_PUSH_SITE: u32 = 0x6f34_b6d8;
/// COrderImm 构造体（0x6f673200；E-0310 事实五同源）。
pub const CORDER_IMM_CTOR: u32 = 0x6f67_3200;
/// 订单直发提交（0x6f674540(unit; order)）。
pub const FN_SUBMIT_ORDER: u32 = 0x6f67_4540;
/// 按下基体（0x6f40a510）与释放基体（0x6f41d170）。
pub const FN_PRESS_BODY: u32 = 0x6f40_a510;
pub const FN_RELEASE_BODY: u32 = 0x6f41_d170;
/// 次键存在时的单位调用（0x6f471d50(unit,obj)）。
pub const FN_SECONDARY_UNIT_CALL: u32 = 0x6f47_1d50;
/// 尾刷新（0x6f3e4860(this)）。
pub const FN_REFRESH_TAIL: u32 = 0x6f3e_4860;
/// 宿主单位空补取（0x6f038ae0）。
pub const FN_DEFAULT_UNIT_FETCH: u32 = 0x6f03_8ae0;

/// 按钮域偏移（raw 字面）。
pub mod button_layout {
    /// `[this+0x20]`＝双态锁存位域（0x80 位）。
    pub const STATE_OFF: u32 = 0x20;
    /// 锁存位掩码。
    pub const LATCH_BIT: u32 = 0x80;
    /// `[this+0x30]`＝宿主单位。
    pub const UNIT_OFF: u32 = 0x30;
    /// 单位域：`[unit+0x54]`（>0 直发门支二）。
    pub const UNIT_54_OFF: u32 = 0x54;
    /// 单位域：`[unit+0x5c]`（位 0x100000/0x200000 直发门支一/三）。
    pub const UNIT_5C_OFF: u32 = 0x5c;
    /// owner 虚槽（unit vt+0xec(0,1,1)）。
    pub const OWNER_SLOT_OFF: u32 = 0xec;
    /// 次键单位调用虚槽（[vt+0x1b8]()）。
    pub const SECONDARY_CALL_SLOT_OFF: u32 = 0x1b8;
    /// 按钮事件码域/键值域（[事件+8]/[事件+0x10]，layout_anchors 单一源）。
    pub const EVT_CODE_OFF: u32 = super::super::layout_anchors::KEY_EVT_CODE_OFF;
    pub const EVT_VALUE_OFF: u32 = super::super::layout_anchors::KEY_EVT_VALUE_OFF;
}

// ─────────────────────────
// 事件臂纯核
// ─────────────────────────

/// 事件臂输入（虚取值器读数＝调用方显式承载：派生类覆写为运行期值，基类=
/// 哨兵常量；布局锚引用 [`ABILITY_SENTINEL`] 单一源）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbilityArmInputs {
    /// `[vt+0x308]()` 主键取值器读数（未注册=哨兵 0xd0142）。
    pub primary_key: u32,
    /// `[vt+0x318]()` 次键取值器读数（==哨兵＝无次键）。
    pub secondary_key: u32,
    /// `[this+0x20]` 状态位（0x80=按住锁存）。
    pub state: u32,
}

impl Default for AbilityArmInputs {
    fn default() -> Self {
        AbilityArmInputs {
            primary_key: ABILITY_SENTINEL,
            secondary_key: ABILITY_SENTINEL,
            state: 0,
        }
    }
}

/// 事件臂裁决（slot3 合同三态＋锁存翻转＋尾转槽记录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbilityArmOutcome {
    /// 主键命中（[事件+8]==primary）→[vt+0x330]→按下/释放基体。
    Primary {
        /// 按下支（锁存位翻转为 1）。
        pressed: bool,
        /// 锁存翻转后的状态位。
        state_after: u32,
        /// 尾转槽偏移（按下=+0x340 / 释放=+0x344）。
        tail_slot: u32,
    },
    /// 次键命中（primary 未中 ∧ secondary≠哨兵 ∧ [事件+8]==secondary）→
    /// [vt+0x334]；次键存在时另有 [vt+0x1b8]() 单位调用边。
    Secondary {
        pressed: bool,
        state_after: u32,
        tail_slot: u32,
        /// [vt+0x1b8] 单位调用边（次键存在即真）。
        unit_call: bool,
    },
    /// 他态（双取值器皆未中）＝返 0。
    NoMatch,
}

/// 事件臂合同（slot3=0x6f4065e0 逐句转录；`evt_key`=[事件+8]）。
pub fn handle_event(evt_key: u32, inp: &mut AbilityArmInputs) -> AbilityArmOutcome {
    let (matched_secondary, key) = if inp.primary_key != ABILITY_SENTINEL
        && inp.primary_key != 0
        && evt_key == inp.primary_key
    {
        (false, inp.primary_key)
    } else if inp.secondary_key != ABILITY_SENTINEL && evt_key == inp.secondary_key {
        (true, inp.secondary_key)
    } else {
        return AbilityArmOutcome::NoMatch;
    };
    let _ = key;
    let pressed = inp.state & button_layout::LATCH_BIT == 0;
    inp.state = if pressed {
        inp.state | button_layout::LATCH_BIT
    } else {
        inp.state & !button_layout::LATCH_BIT
    };
    let tail_slot = if pressed { 0x340 } else { 0x344 };
    if matched_secondary {
        AbilityArmOutcome::Secondary {
            pressed,
            state_after: inp.state,
            tail_slot,
            unit_call: true,
        }
    } else {
        AbilityArmOutcome::Primary {
            pressed,
            state_after: inp.state,
            tail_slot,
        }
    }
}

/// 禁用支直发门读数（按下基体 0x6f40a510 内的门段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DisabledDirectFireReadings {
    /// `[unit+0x5c]` 位域（0x100000/0x200000）。
    pub unit_flags_5c: u32,
    /// `[unit+0x54]`（>0 门支二）。
    pub unit_54: u32,
}

impl DisabledDirectFireReadings {
    /// 直发门：`[unit+0x5c]&0x100000 ∨ [unit+0x54]>0 ∨ [unit+0x5c]&0x200000`。
    pub fn gate_open(&self) -> bool {
        self.unit_flags_5c & 0x100_000 != 0
            || self.unit_54 > 0
            || self.unit_flags_5c & 0x200_000 != 0
    }
}

/// 直发链形状账（门过→owner 虚调→COrderImm 构造→提交；owner=调用方显式
/// 读数——`unit->vt+0xec(0,1,1)` 虚调用不冒充）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectFireRecord {
    pub owner: u32,
    /// 构造实参一＝取值器读数（[vt+0x308]/[vt+0x318] 命中臂值）。
    pub order_key: u32,
    pub ctor: u32,
    pub submit: u32,
}

impl DirectFireRecord {
    pub fn build(owner: u32, order_key: u32) -> Self {
        DirectFireRecord {
            owner,
            order_key,
            ctor: CORDER_IMM_CTOR,
            submit: FN_SUBMIT_ORDER,
        }
    }
}

// ─────────────────────────
// 键表容器与走查核（INPUT-EV3 Q1/Q3——环形桶＋游标＋深度计数）
// ─────────────────────────

/// 键表节点（环形桶链一节；引擎四域 {+0 next, +4 key, +8 obj, +0xc 注册码}
/// ——next=环形链由容器承载不显式存域；INPUT-EV3 Q1 站字节 0x6f056c18/22/
/// 42/25 钉）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyTableNode {
    /// `[node+4]`＝注册键（第 1 实参）。
    pub key: u32,
    /// `[node+8]`＝观察者对象（第 3 实参 TRefCnt 换持；**0＝死节点**）。
    pub obj: u32,
    /// `[node+0xc]`＝注册码（第 2 实参；命中→写 [事件+8]）。
    pub reg_code: u32,
}

/// 走查事件域承载（引擎=栈对象指针；模型=已证域显式承载——命中改写
/// [事件+8]〔C3〕、别名 thunk 戳记 [事件+0xc]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalkEvent {
    /// `[事件+8]`＝事件码（走查命中→改写为注册码，站 0x6f05644c）。
    pub code: u32,
    /// `[事件+0xc]`＝别名 thunk 戳记域（世界帧 slot15/17/18/19 表项写 this）。
    pub stamp_c: u32,
}

/// 键表容器（0x6f056340 的 this＝0x6f0565e0 惰建体；环形桶＋走查深度计数）。
///
/// 模型边界：扩容体 0x6f055fd0 迁移逐句未取证——桶集维持初始 1 桶
/// （emu B 形：byte[+1]=1⇒掩码 0 全落桶 0），扩容只落触发条件（登记）；
/// 环形链=Vec 桶序承载（空桶首插 node[0] 自环＝单元素桶的 Vec 同形状，
/// C2「一 circum 即出」＝每节点恰访一次）；处理器回调不可触表（游标防删
/// 链语义=引擎侧承载——模型遍历序稳定）。
#[derive(Debug, Clone, PartialEq)]
pub struct KeyTable {
    /// 桶集（桶数=byte[+1] 镜像；≤[`MAX_BUCKETS`]——扩容未实现见类型注）。
    pub buckets: Vec<Vec<KeyTableNode>>,
    /// 走查深度计数（容器 byte0；入口钩 [`FN_WALK_ENTER_HOOK`] inc／出口钩
    /// [`FN_WALK_EXIT_HOOK`] dec。测试可预置 1 模拟嵌套走查〔emu C8 形〕）。
    pub walk_depth: u8,
    /// 桶键数（word[+2]；首节点钩 [`FN_FIRST_NODE_HOOK`] inc——扩容检查
    /// 触发条件面）。
    pub bucket_keys: u32,
}

impl KeyTable {
    /// 初始容器（1 桶＝emu B/C 形 byte[+1]=1）。
    pub fn new() -> Self {
        KeyTable {
            buckets: vec![Vec::new()],
            walk_depth: 0,
            bucket_keys: 0,
        }
    }

    /// 桶下标（0x6f056b10 形 `byte[a+1]-1 & key`＝桶数−1 掩码与 key；桶数
    /// 恒 2 的幂——当前模型恒 1 桶）。
    fn bucket_of(&self, key: u32) -> usize {
        ((self.buckets.len() as u32) - 1) as usize & key as usize
    }

    /// 注册体内段 0x6f056b10（[`FN_REGISTER_INNER`]＝FUN_6f056af0 内段；
    /// emu B1–B8 形）：桶下标掩码→空桶首插（node[0] 自环语义＝单元素桶）、
    /// 非空插桶头后（新.next=旧头.next、旧头.next=新——Vec 头插承载）；
    /// 节点四域落位；同 key 命中→[node+8] 换持（旧 −1、新 +1——TRefCnt 经
    /// `refs` 显式回调）＋+0xc 重写、跳过首节点钩；未命中新建→首节点钩
    /// （word[+2] 桶键数+1；byte0==0〔走查深度 0〕→扩容检查 0x6f055fd0
    /// 触发——触发条件面，不实现扩容）。
    ///
    /// 换持序＝retain(新)→release(旧)（B8 同 obj 形两序同效；异 obj 序未
    /// 单列向量，模型承载并注记）。同 key 命中查桶＝首键匹配（死节点槽
    /// 亦同——obj 态不做门，emu B8 为活节点形；非向量域注记）。
    pub fn register(
        &mut self,
        key: u32,
        reg_code: u32,
        obj: u32,
        refs: &mut dyn KeyTableRefs,
    ) -> RegisterOutcome {
        let bi = self.bucket_of(key);
        if let Some(node) = self.buckets[bi].iter_mut().find(|n| n.key == key) {
            // 同 key 命中：换持＋重写、跳过首节点钩（B8）。
            refs.retain(obj);
            let old = node.obj;
            node.obj = obj;
            node.reg_code = reg_code;
            if old != 0 {
                refs.release(old);
            }
            return RegisterOutcome::Replaced { bucket: bi };
        }
        // 未命中新建：插桶头后（空桶=首插自环形状）。
        self.buckets[bi].insert(0, KeyTableNode { key, obj, reg_code });
        refs.retain(obj);
        // 首节点钩 0x6f0566b0：inc word[+2]＋byte0==0 才扩容检查。
        self.bucket_keys += 1;
        let resize_check = self.walk_depth == 0;
        RegisterOutcome::Created {
            bucket: bi,
            resize_check,
        }
    }

    /// 走查体 0x6f056340（[`FN_KEY_TABLE_WALK`]；emu C1–C8 形）：入口钩
    /// inc→目标桶环形走查（**命中不即停——整桶走完**〔C2〕；每命中=注册码
    /// 改写 [事件+8]〔C3〕＋slot3 调用〔C4，经 `handler` 显式回调〕；返回
    /// 累积「任一 handler 返非零」〔C6〕）→出口钩 dec→游标拆卸（死节点
    /// 摘链落盘＋深度归 0 扩容检查触发面）。死节点（obj==0）逐节点死门：
    /// 深度==1（顶层）才摘〔C7〕、嵌套只跳过〔C8〕。
    pub fn walk(
        &mut self,
        key: u32,
        event: &mut WalkEvent,
        handler: &mut Slot3Handler,
    ) -> WalkReport {
        // 入口钩 0x6f0566c0（inc byte [容器]）。
        self.walk_depth = self.walk_depth.saturating_add(1);
        let top = self.walk_depth == 1;
        let bi = self.bucket_of(key);
        let mut rep = WalkReport {
            hits: Vec::new(),
            any_nonzero: false,
            unlinked: Vec::new(),
            resize_check: false,
        };
        // 桶游标拼接（bucket[0]:=&cursor、原头.next:=&cursor）的模型承载=
        // 桶序快照遍历（处理器不可触表——遍历序稳定，游标防删链=引擎侧）。
        let bucket_len = self.buckets[bi].len();
        let mut dead: Vec<usize> = Vec::new();
        for i in 0..bucket_len {
            let node = self.buckets[bi][i];
            if node.obj == 0 {
                // 死节点摘链门＝容器 byte0==1（站 0x6f0563ea）：顶层才摘、
                // 嵌套只跳过（C7/C8）。
                if top {
                    dead.push(i);
                }
                continue;
            }
            if node.key == key {
                // 命中：[事件+8]=[node+0xc]（站 0x6f05644c 写段）→slot3
                // （ecx=obj、栈=事件指针——模型入参=(obj, 改写后事件码)）。
                event.code = node.reg_code;
                rep.hits.push(node.reg_code);
                if handler(node.obj, node.reg_code) {
                    rep.any_nonzero = true;
                }
            }
            // 命中不即停——整桶走完（静态 0x6f05646a 链推进无跳出口）。
        }
        // 游标拆卸段 0x6f056d60：摘链落盘（引擎=遭遇站即摘；模型=拆卸段
        // 批量——处理器不可触表故遍历序不受影响，对向量面同效；C7 空桶=
        // 拆卸单节点支清零桶槽）。
        for i in dead.into_iter().rev() {
            rep.unlinked.push(self.buckets[bi].remove(i));
        }
        // 出口钩 0x6f0562d0（dec）＋深度归 0→扩容检查（word[+2] 对比语义=
        // 引擎实现域未取证；模型只承载「检查到达」）。
        self.walk_depth -= 1;
        if self.walk_depth == 0 {
            rep.resize_check = true;
        }
        rep
    }
}

/// TRefCnt 回调面（换持=显式输入承载——B7 obj TRefCnt +1〔5→6〕；同 key
/// 换出旧值 −1〔归零释放语义在实现侧〕）。
pub trait KeyTableRefs {
    /// 对象引用 +1（注册换持入边）。
    fn retain(&mut self, obj: u32);
    /// 对象引用 −1（被换出边）。
    fn release(&mut self, obj: u32);
}

/// 注册裁决（0x6f056b10 两路；B1/B8）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterOutcome {
    /// 未命中新建（节点四域落位＋首节点钩）；`resize_check`=byte0==0
    /// （走查深度 0）→扩容检查 0x6f055fd0 触发（触发条件面——迁移未取证
    /// 不实现，桶数维持）。
    Created { bucket: usize, resize_check: bool },
    /// 同 key 命中换持（[node+8] 换持＋+0xc 重写；跳过首节点钩；eax=
    /// 注册码残值——模型=无钩无扩容检查）。
    Replaced { bucket: usize },
}

/// slot3 走查处理器（显式回调：引擎=`call [node vt+0xc]`，ecx=obj、栈=事件
/// 指针〔[事件+8] 已改写〕——模型入参=(obj, 改写后事件码)，返回=handler
/// 返回值；虚调用不冒充）。
pub type Slot3Handler<'h> = dyn FnMut(u32, u32) -> bool + 'h;

/// 走查报告（0x6f056340 逐站承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkReport {
    /// 命中站序列（调用序；每站=注册码改写值〔C3〕）。
    pub hits: Vec<u32>,
    /// 返回值＝任一 handler 返非零（C6）。
    pub any_nonzero: bool,
    /// 顶层（深度==1）摘除的死节点（遭遇序；嵌套只跳过〔C7/C8〕）。
    pub unlinked: Vec<KeyTableNode>,
    /// 尾段深度归 0→扩容检查到达（word[+2] 涨→0x6f055fd0 的门=引擎实现域
    /// 未取证；模型=检查到达旗，不实现扩容）。
    pub resize_check: bool,
}

// ─────────────────────────
// slot5 包装／slot4 转发／别名 thunk（INPUT-EV3 Q1/Q3 三形状）
// ─────────────────────────

/// slot5 包装宿主（0x6f056300 的 this：{+4 锁计, +8 表指针}）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Slot5Host {
    /// `[this+4]`（inc→走查→dec；归零→slot0 回调）。
    pub lock: u32,
    /// `[this+8]`＝键表（None＝容器空→返 0 形不走查）。
    pub table: Option<KeyTable>,
}

impl Slot5Host {
    /// slot5 包装（0x6f056300 逐句）：[this+8]==0→None（引擎返 0 形不走查）；
    /// lock+=1→walk→lock−=1；归零→`on_slot0`（[this vt+0] 显式回调）→
    /// 返 Some(走查返回值)。
    pub fn slot5(
        &mut self,
        key: u32,
        event: &mut WalkEvent,
        handler: &mut Slot3Handler,
        on_slot0: &mut dyn FnMut(),
    ) -> Option<bool> {
        let table = self.table.as_mut()?;
        self.lock += 1;
        let rep = table.walk(key, event, handler);
        self.lock -= 1;
        let ret = rep.any_nonzero;
        if self.lock == 0 {
            on_slot0();
        }
        Some(ret)
    }
}

/// slot4 形转发（0x6f0562e0 逐句：静态摘要 Q1 域序 `8B 45 08 8B 11 50 FF 70
/// 08 FF 52 14`＝读事件→`push 事件; push [事件+8]; call [vt+0x14]`）。
/// 返回=（转发 key＝调用时 [事件+8] 现值——引擎先 push 旧码再走查改写；
/// 槽偏移 0x14）。事件指针由调用方传递（模型零伪造指针）。
pub fn slot4_forward(event: &WalkEvent) -> (u32, u32) {
    (event.code, SLOT4_FORWARD_SLOT_OFF)
}

/// 别名 thunk（0x6f0991f0 逐句：静态摘要 Q1 `8B 45 08 89 48 0C … FF→
/// 0x6f0562e0`）＝[事件+0xc]=this 戳记后转 slot4。返回同 [`slot4_forward`]。
pub fn alias_thunk(this: u32, event: &mut WalkEvent) -> (u32, u32) {
    event.stamp_c = this;
    slot4_forward(event)
}

// ─────────────────────────
// 刷新侧链
// ─────────────────────────

/// 刷新链形状账（[vt+0x308] 结果→edx 站→壳→主链五站→FindButton→重绘）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefreshRecord {
    /// FindButton 命中的按钮记录（rec；未命中=None→信息条侧回落边）。
    pub found_rec: Option<u32>,
    /// 是否走了信息条回落（0x6f3989b0）。
    pub infobar_fallback: bool,
    pub find_button: u32,
    pub repaint: u32,
}

/// 刷新侧链（门读数=调用方显式承载：本机槽可选/可见门与 bar 域读数；
/// `bar`=[game+0x3c8] 读数（None=门关即整链不触发）。查找域=`candidates`
/// （按钮记录表 bar+0x160 域的显式投影）。
pub fn refresh_side(bar: Option<u32>, candidates: &[u32], wanted: u32) -> Option<RefreshRecord> {
    let bar = bar?;
    let _ = bar;
    // 可选门/可见门=宿主读数（ FUN_6f272c50/0x6f66e710 调用域未闭——调用方
    // 过门后才进本面，此处不复制门判定）。
    let found = candidates.iter().find(|&&r| r == wanted).copied();
    Some(RefreshRecord {
        found_rec: found,
        infobar_fallback: found.is_none(),
        find_button: FN_FIND_BUTTON,
        repaint: super::layout_anchors::FN_BUTTON_REPAINT,
    })
}

/// FindButton 信息条回落体锚（0x6f3989b0；layout_anchors 单一源再导出）。
pub const FN_INFOBAR_FALLBACK: u32 = FN_FIND_BUTTON_INFOBAR;
/// CAbilityButton vt 锚（layout_anchors 单一源再导出——行为模块零复制）。
pub const VT: u32 = CABILITYBUTTON_VT;
/// slot3 事件臂锚。
pub const SLOT3: u32 = CABILITY_SLOT3_EVENT_ARM;

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试用 TRefCnt 台账（[`KeyTableRefs`] 显式回调承载）。
    #[derive(Default)]
    struct RefTally {
        retained: Vec<u32>,
        released: Vec<u32>,
    }

    impl KeyTableRefs for RefTally {
        fn retain(&mut self, obj: u32) {
            self.retained.push(obj);
        }
        fn release(&mut self, obj: u32) {
            self.released.push(obj);
        }
    }

    /// 事件臂合同：主键命中→Primary；次键命中→Secondary+单位调用边；
    /// 双未中→NoMatch；锁存位两向翻转。
    #[test]
    fn event_arm_contract() {
        // 主键命中。
        let mut inp = AbilityArmInputs {
            primary_key: 0x11,
            secondary_key: 0x22,
            state: 0,
        };
        match handle_event(0x11, &mut inp) {
            AbilityArmOutcome::Primary {
                pressed,
                state_after,
                tail_slot,
            } => {
                assert!(pressed);
                assert_eq!(state_after, button_layout::LATCH_BIT);
                assert_eq!(tail_slot, 0x340);
            }
            other => panic!("意外 {other:?}"),
        }
        // 再喂同键=释放支（清位→尾转 +0x344）。
        match handle_event(0x11, &mut inp) {
            AbilityArmOutcome::Primary {
                pressed,
                state_after,
                tail_slot,
            } => {
                assert!(!pressed);
                assert_eq!(state_after, 0);
                assert_eq!(tail_slot, 0x344);
            }
            other => panic!("意外 {other:?}"),
        }
        // 主键未中+次键在册且命中→Secondary+单位调用。
        let mut inp2 = AbilityArmInputs {
            primary_key: 0x33,
            secondary_key: 0x44,
            state: 0,
        };
        match handle_event(0x44, &mut inp2) {
            AbilityArmOutcome::Secondary {
                pressed,
                unit_call,
                tail_slot,
                ..
            } => {
                assert!(pressed);
                assert!(unit_call);
                assert_eq!(tail_slot, 0x340);
            }
            other => panic!("意外 {other:?}"),
        }
        // 次键=哨兵（无次键）→NoMatch。
        let mut inp3 = AbilityArmInputs {
            primary_key: 0x33,
            secondary_key: ABILITY_SENTINEL,
            state: 0,
        };
        assert_eq!(handle_event(0x44, &mut inp3), AbilityArmOutcome::NoMatch);
        // 双未中。
        assert_eq!(handle_event(0x55, &mut inp3), AbilityArmOutcome::NoMatch);
        // 基类读数（双哨兵）恒 NoMatch。
        let mut base = AbilityArmInputs::default();
        assert_eq!(handle_event(0xd0142, &mut base), AbilityArmOutcome::NoMatch);
    }

    /// 禁用支直发门真值表（三支或）。
    #[test]
    fn disabled_direct_fire_gate_truth_table() {
        let r = DisabledDirectFireReadings::default();
        assert!(!r.gate_open());
        assert!(DisabledDirectFireReadings {
            unit_flags_5c: 0x100_000,
            unit_54: 0
        }
        .gate_open());
        assert!(DisabledDirectFireReadings {
            unit_flags_5c: 0,
            unit_54: 1
        }
        .gate_open());
        assert!(DisabledDirectFireReadings {
            unit_flags_5c: 0x200_000,
            unit_54: 0
        }
        .gate_open());
        // 位不在门集内不开。
        assert!(!DisabledDirectFireReadings {
            unit_flags_5c: 0x1,
            unit_54: 0
        }
        .gate_open());
        // 直发链形状账。
        let rec = DirectFireRecord::build(7, 0x11);
        assert_eq!(rec.ctor, CORDER_IMM_CTOR);
        assert_eq!(rec.submit, FN_SUBMIT_ORDER);
    }

    /// 键表走查（INPUT-W2 改锚——INPUT-EV3 Q1/Q3 定谳：容器模型 KeyTable，
    /// 旧平铺切片「首个命中定谳」形撤除；向量机械对拍在新套件
    /// battle_input_e0335b S3/S4）：命中改写事件码/死节点顶层摘链/无键空报。
    #[test]
    fn dispatch_walk_contract() {
        let mut refs = RefTally::default();
        let mut t = KeyTable::new();
        assert_eq!(
            t.register(0x10, 0xa0010, 0xf00, &mut refs),
            RegisterOutcome::Created {
                bucket: 0,
                resize_check: true
            }
        );
        let mut ev = WalkEvent {
            code: 0x1122,
            stamp_c: 0,
        };
        let mut calls: Vec<(u32, u32)> = Vec::new();
        let rep = t.walk(0x10, &mut ev, &mut |obj, code| {
            calls.push((obj, code));
            false
        });
        assert_eq!(ev.code, 0xa0010, "命中写 [事件+8]=注册码");
        assert_eq!(calls, vec![(0xf00, 0xa0010)]);
        assert_eq!(rep.hits, vec![0xa0010]);
        assert!(!rep.any_nonzero);
        // 失效节点（obj=0）顶层走查摘链。
        t.buckets[0][0].obj = 0;
        let rep2 = t.walk(0x10, &mut ev, &mut |_, _| false);
        assert_eq!(rep2.unlinked.len(), 1, "死节点摘链");
        assert!(t.buckets[0].is_empty(), "空桶清零");
        // 无同键节点＝空报（旧 Miss 形的容器承载）。
        let rep3 = t.walk(0x11, &mut ev, &mut |_, _| false);
        assert!(rep3.hits.is_empty() && !rep3.any_nonzero);
    }

    /// 刷新侧链：命中重绘/未命中信息条回落/bar 空整链不触发。
    #[test]
    fn refresh_side_chain() {
        let rec = refresh_side(Some(0x3c80), &[1, 2], 2).expect("bar 在");
        assert_eq!(rec.found_rec, Some(2));
        assert!(!rec.infobar_fallback);
        assert_eq!(
            rec.repaint,
            crate::game_input::layout_anchors::FN_BUTTON_REPAINT
        );
        let miss = refresh_side(Some(0x3c80), &[1], 9).expect("bar 在");
        assert!(miss.infobar_fallback);
        assert_eq!(miss.find_button, FN_FIND_BUTTON);
        assert!(refresh_side(None, &[1], 1).is_none());
    }

    /// 锚单一源交叉（本模块零复制 VA 常量——全部引 layout_anchors 或本地
    /// 新锚；本地新锚与他类不混淆）。
    #[test]
    fn anchors_single_source() {
        assert_eq!(VT, CABILITYBUTTON_VT);
        assert_eq!(SLOT3, CABILITY_SLOT3_EVENT_ARM);
        assert_eq!(FN_INFOBAR_FALLBACK, FN_FIND_BUTTON_INFOBAR);
        assert_ne!(FN_KEY_TABLE_WALK, super::super::modes::FN_MODE_BASE_CTOR);
        // 布局域偏移自洽。
        assert_eq!(button_layout::STATE_OFF, 0x20);
        assert_eq!(button_layout::LATCH_BIT, 0x80);
        assert_eq!(button_layout::EVT_CODE_OFF, 0x8);
        assert_eq!(button_layout::EVT_VALUE_OFF, 0x10);
    }
}
