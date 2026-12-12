//! 编队带 0x6f8a——组逐员下单与布点查询机械（E-0261 事实D/R-E 消费；W2 写码
//! 班线C，2026-11-17，纯消费零新取证）。
//!
//! **③定谳（E-0261）：编队散开=逐员布点查询（`FUN_6f8adb80`→`FUN_6f03c310`
//! →`FUN_6f03c3b0` 可视锁壳→`FUN_6f10ef30` 自由点搜索核），非逐员偏移表**；
//! CGroup 广播带（E-0250 事实I，`world_runtime::unit_orders` 模型层）全程
//! 同点透传零逐员偏移——两站并存分立。
//!
//! `FUN_6f8ad6e0`（组逐员下单）逐值转录：
//! - 退出门：`[员+0x20]` 字节位 0（dword idx 8）旗→退；当前单 `[员+0x24]`
//!   ==0xd004b→退；
//! - **布点链门**：`param_3 == this ∧ 订单id∈{0xd0012, 0xd0014}
//!   ∧ ([员+0x5c]&0x20000000==0 ∨ [员+0x200]>0)`＝{move,AImove}（注册表
//!   定谳〔WSIM-EV13 R256〕；值集 asm 不变）——attack（0xd000f）支
//!   **不入布点链**（`FUN_6f8a8ad0` 两支实投：0xd0014+组长=this+
//!   目标=&DAT_6fbb81d4 占位对；0xd000f+对点击单位=有目标单，点参=D4 占位）；
//! - **四连查目标改写链**（任一站命中即定）：
//!   1. `FUN_6f8adb80(0, 员)`——rectA=组长 +0x44/ownerA=组长 +0x34，中心=
//!      员现位（vt+0xb8 槽46 读）→命中→**保留原目标**（x,y 实参）；
//!   2. `FUN_6f8adb80(员, 0)`——rectA=员 +0x164，中心=**组长现位**
//!      （this+0x58/+0x60 直读）→命中→目标=组长现位；
//!   3. `FUN_6f89b4c0()` 选择锚存在∧`FUN_6f8adb80(员, 锚)`→目标=锚现位
//!      （vt+0xb8 读形）；
//!   4. `FUN_6f8a7200()` 焦点存在∧`FUN_6f8adb80(员, 焦点)`→目标=焦点现位；
//!   5. 全零→`FUN_6f5ea240()` 席位：非 0→`FUN_6f67e640(0, 席位, &D4, &D4)`
//!      +`FUN_6f662bf0(rv,1,1)` 后**直接返回**（终段派发不执行）；
//!      0→provider=`*(this+0)`（vt+0xb8 槽46 读形）目标；
//!   布点链走毕 `param_3` 清 0（终段=纯点单）；
//! - **终段派发**：`[员+0x194]==3 ∨ 当前单∈{0xd0003, 0xd0011}`→
//!   `FUN_6f656750()`+`FUN_6f67e640(0, arg2, &x, &y, 0, 0)`+
//!   `FUN_6f675d60(rv)`；否则去重门 `当前单!=订单id ∨ FUN_6f6690e0()!=arg2
//!   ∨ (arg2==0∧FUN_6f6690e0()!=0) ∨ [员+0x48]!=x ∨ [员+0x50]!=y`→
//!   `FUN_6f67e640(0, arg2, &x, &y, 0, 0)`+`FUN_6f662bf0(rv,1,1)`；
//!   全同→零动作。
//!
//! **勘误候选（E-0261 摘要 R-E 行）**：「四连查任一命中→订单目标改写为员
//! 自身现位」与伪码不合——q1 命中=**保留原目标**；q2 命中=**组长（this）
//! 现位**（in_ECX+0x58/60 直读，非员自身）；q3/q4=锚/焦点现位。落码以伪码
//! 为准，勘误登记归 e0261.md 消费注记。
//!
//! 布点查询布尔面（`FUN_6f8adb80` 逐值）：rectA=A==0→this+0x44 else A+0x164
//! （**注意 A 侧回退=this+0x44、B 侧回退亦=this+0x44**；`param_2+0x59`
//! dword 桥=+0x164）；ownerA=A==0→this+0x34 else A+0x34；中心=B==0→
//! {this+0x58, this+0x60, DAT_6fbb81d4} else B vt+0xxb8 读形；ownerB=
//! B+0x34（B==0→this+0x34）；`FUN_6f03c310(&中心, **5000**, rectA, ownerA,
//! rectB, ownerB, 0, FUN_6f668680() 编队旗)`≠−1。`FUN_6f03c310` 薄壳：
//! `FUN_6f03d790` 现位读+`FUN_6f03c3b0(0, 5000, …, 3, …, 2, 0, 旗)`；
//! 搜索壳半径=`param_2==0→0x80`（`FUN_6f03c3b0` 直证）。
//!
//! **Oracle 边界（如实）**：自由点搜索核 `FUN_6f10ef30`（18 callers）内部
//! 未逐句=有解性由 [`PlacementOracle`] 显式供给；`FUN_6f67e640`（投单）/
//! `FUN_6f662bf0`/`FUN_6f675d60`（收尾）/`FUN_6f6690e0`（当前单目标查询）/
//! `FUN_6f89b4c0`/`FUN_6f8a7200`/`FUN_6f5ea240` 内部未逐句=锚登记，值/对象
//! 由调用方供给。N3/N4/N9 沿留已闭账（E-0261 清账注记三〔WSIM-EV13 R256〕；
//! R257 落注）：N3 九读站三写站全他域＝零 record+0x3f8 'collision' 槽消费
//! 〔7 函数 8 站+1 not_in_proc——原「6 宿主」计数勘正在档〕；N4 两候选站
//! 甄别＝FUN_6f65acc0（vt+0x18 声效/槽位注册族）/FUN_6f686030（CDestructable-
//! Database dtor）——零 'formation' 值消费；N9 15 站＝UI 五订单宿主×3 钳制
//! 臂＋UI 分派注册带 0xa0010..0xa001e 收口（E-0262 沿留①挂接面收口）。
//! R258 对账注记（WSIM-EV14；R259 落注）＝N3 十三体/N4 两站/N9 五宿主独立
//! raw 复验 join 零新闭账零勘正（CMoveReq 构造行号逐宿主表 c1b0/c830/d360/
//! d910/e240＋ctor 计数 {3,2,2,3,2}＋枚举回调对 {共享 FUN_6f69b4d0＋逐宿主
//! 五异}＝清账注记三分派串钉补全表）——上句结论零受影响维持。
//!
//! 模型承载位：`DAT_6fbb81d4`（点第三域缺省；BSS N8）=显式供给；员/组长/
//! 锚/焦点矩形与 owner 域（+0x164/+0x44/+0x34）=宿主句柄键（模型不作几何）。

// 订单 id move/attack 值单源＝E-0250 注册表钉（ORDER-CONST-W：WSIM-W12 R257
// 移交欠账单源化——布点链消费 move∈门值集 {0xd0012,0xd0014}、attack 支不入
// 布点链＝组右击对单位有目标单；值集 asm 直证不变〔WSIM-EV13 R256〕）。
// pub use 保两符号 formation_band:: 公共路径形态与改前一致（零 API 面变化；
// attack 支仅 tests 区消费）。
pub use super::unit_orders::{ORDER_ATTACK, ORDER_MOVE};

// ===== VA/常量锚（E-0261 raw 钉值；只锚证据面） =====

/// 组逐员下单体。
pub const FUN_GROUP_MEMBER_ORDER: u32 = 0x6f8a_d6e0;
/// 布点四连查体（布尔面）。
pub const FUN_PLACEMENT_FOUR_QUERY: u32 = 0x6f8a_db80;
/// 布点查询薄壳。
pub const FUN_PLACEMENT_QUERY: u32 = 0x6f03_c310;
/// 可视锁布点搜索壳。
pub const FUN_PLACEMENT_SEARCH_SHELL: u32 = 0x6f03_c3b0;
/// 自由点搜索核（18 callers；内部未逐句=Oracle 边界）。
pub const FUN_FREE_POINT_SEARCH_CORE: u32 = 0x6f10_ef30;
/// 组右击执行体。
pub const FUN_GROUP_RIGHT_CLICK: u32 = 0x6f8a_8ad0;
/// 投单原语。
pub const FN_ISSUE_ORDER: u32 = 0x6f67_e640;
/// 收尾原语 A（`FUN_6f662bf0(rv,1,1)`）。
pub const FN_FINALIZE_A: u32 = 0x6f66_2bf0;
/// 收尾原语 B 支（`FUN_6f656750`+`FUN_6f675d60`）。
pub const FN_FINALIZE_B_PRE: u32 = 0x6f65_6750;
pub const FN_FINALIZE_B_POST: u32 = 0x6f67_5d60;
/// 当前单目标查询（去重门；内部未逐句）。
pub const FN_CURRENT_ORDER_TARGET: u32 = 0x6f66_90e0;
/// 选择锚查询。
pub const FN_SELECTION_ANCHOR: u32 = 0x6f89_b4c0;
/// 焦点查询。
pub const FN_SELECTION_FOCUS: u32 = 0x6f8a_7200;
/// 席位查询。
pub const FN_SEAT_QUERY: u32 = 0x6f5e_a240;
/// 编队旗查询（E-0261 N4 翻正·WSIM-W11 对齐：FUN_6f668680＝序码→布点旗
/// 跳表映射体——ECX 0..0x3f→字节表 0x6f6686c0〔64B 值域 0..4；表值
/// 1/2/3→旗 6/4/2，0/4→旗 0〕→跳表 0x6f6686ac 四项；零 record+0x98 读形，
/// 旧「formation 字段 +0x98 消费候选」注记就此勘正）。值=宿主域供给维持；
/// +0x98 带内两候选站甄别已闭（E-0261 清账注记三〔WSIM-EV13 R256〕；R257
/// 落注）＝FUN_6f65acc0（CUnit 类子对象 [in_ECX+0x98]→vt+0x18 声效/槽位
/// 注册族）/FUN_6f686030（CDestructableDatabase dtor 释放 36 绑定 cell 名串）
/// ——不同记录类、零 'formation' 值消费＝N4 全闭。
pub const FN_FORMATION_FLAG: u32 = 0x6f66_8680;
/// 位置读槽 vt+0xb8（槽 46；E-0250 事实B 同源）+展开体。
pub const VT_POSITION_READ_SLOT: u32 = 0xb8;
pub const FN_POSITION_EXPAND: u32 = 0x6f03_b720;
/// 布点搜索半径（`FUN_6f8adb80` 实参直证）。
pub const PLACEMENT_RADIUS: i32 = 5000;
/// 搜索壳半径下限（`FUN_6f03c3b0`：`param_2==0→0x80`）。
pub const PLACEMENT_RADIUS_FLOOR: u32 = 0x80;
/// 订单 id：AImove（**注册表定谳 0xd0014=AImove 非 patrol**——E-0250 事实K
/// 沿留⑬收口〔WSIM-EV13 R256〕勘误升格：原注「0xd0014=patrol」两行倒置
/// 勘正；布点链门值集 {0xd0012,0xd0014} asm 直证不变＝{move,AImove}；组右击
/// `FUN_6f8a8ad0` 对成员实投 0xd0014＝AI/内置移动再投形。patrol=0xd0016 见
/// [`super::unit_orders::ORDER_PATROL`]）。
pub const ORDER_AI_MOVE: u32 = 0xd0014;
/// 当前单退出门值。
pub const ORDER_CURRENT_EXIT: u32 = 0xd004b;
/// 终段分支当前单值 {0xd0003, 0xd0011}（注册表定谳＝smart/attackonce——
/// WSIM-EV13 R256；值单源＝unit_orders 注册表钉 ORDER_SMART/ORDER_ATTACK_ONCE，
/// 布点链域命名保留＝ORDER-CONST-W 单源化 const join 形）。
pub const FINAL_BRANCH_CURRENT_A: u32 = super::unit_orders::ORDER_SMART;
pub const FINAL_BRANCH_CURRENT_B: u32 = super::unit_orders::ORDER_ATTACK_ONCE;
/// 员门位：`[员+0x5c]&0x20000000`（位在且 `[员+0x200]≤0`→布点链不入）。
pub const MEMBER_GATE_BIT: u32 = 0x2000_0000;
/// 点第三域缺省槽 `DAT_6fbb81d4`（BSS；N8=显式供给）。
pub const DAT_POINT_DEFAULT: u32 = 0x6fbb_81d4;

// ===== 参与者模型 =====

/// 单位引用（布点链参与者；位置=vt+0xb8 槽46 读形展开=现位）。
#[derive(Debug, Clone, PartialEq)]
pub struct UnitRef {
    /// 身份键（调用方域）。
    pub id: u32,
    /// 现位（vt+0xb8→`FUN_6f03b720` 展开形；组长支=this+0x58/60 直读同形）。
    pub position: [f32; 2],
    /// 碰撞矩形句柄（+0x164；宿主对象键，模型不作几何）。
    pub rect: u32,
    /// owner 域（+0x34）。
    pub owner: u32,
}

impl UnitRef {
    pub fn new(id: u32, position: [f32; 2], rect: u32, owner: u32) -> Self {
        Self {
            id,
            position,
            rect,
            owner,
        }
    }
}

/// 布点查询面（`FUN_6f8adb80`→`FUN_6f03c310` 布尔面模型）。
///
/// 有解性=调用方供给（自由点搜索核 `FUN_6f10ef30` 内部未逐句=Oracle 边界，
/// 禁伪造搜索体）。
pub trait PlacementOracle {
    /// 一次布点搜索（中心/半径/双方矩形+owner/编队旗）是否有解。
    fn placement_exists(&mut self, query: &PlacementQuery) -> bool;
}

/// 一次布点搜索输入（`FUN_6f03c310(&中心,5000,rectA,ownerA,rectB,ownerB,0,旗)`）。
#[derive(Debug, Clone, PartialEq)]
pub struct PlacementQuery {
    /// 中心（B 现位/组长现位直读形）。
    pub center: [f32; 2],
    /// 半径（实投 5000；壳内 `0→0x80` 钳=直证）。
    pub radius: i32,
    /// rectA/ownerA（A 侧==0→组长 +0x44/+0x34）。
    pub rect_a: u32,
    pub owner_a: u32,
    /// rectB/ownerB（B 侧==0→组长 +0x44/+0x34）。
    pub rect_b: u32,
    pub owner_b: u32,
    /// 编队旗（`FUN_6f668680()`；值=宿主域显式供给）。
    pub formation_flag: u32,
}

/// `FUN_6f8adb80(A,B)` 模型：A/B==None→组长侧回退（rect=this+0x44 形）。
pub fn placement_exists(
    oracle: &mut dyn PlacementOracle,
    leader_rect_default: u32,
    leader_owner: u32,
    leader_position: &[f32; 2],
    a: Option<&UnitRef>,
    b: Option<&UnitRef>,
    formation_flag: u32,
) -> bool {
    let (rect_a, owner_a) = match a {
        Some(u) => (u.rect, u.owner),
        None => (leader_rect_default, leader_owner),
    };
    let (center, rect_b, owner_b) = match b {
        Some(u) => (u.position, u.rect, u.owner),
        None => (*leader_position, leader_rect_default, leader_owner),
    };
    oracle.placement_exists(&PlacementQuery {
        center,
        radius: PLACEMENT_RADIUS,
        rect_a,
        owner_a,
        rect_b,
        owner_b,
        formation_flag,
    })
}

// ===== 组逐员下单（FUN_6f8ad6e0 模型） =====

/// 组单上下文（this 管理对象域+宿主查询结果；全部显式供给）。
#[derive(Debug, Clone, PartialEq)]
pub struct GroupOrderContext {
    /// this 侧缺省矩形/owner（+0x44/+0x34 回退域）。
    pub leader_rect_default: u32,
    pub leader_owner: u32,
    /// 组长现位（this+0x58/+0x60 直读域）。
    pub leader_position: [f32; 2],
    /// `*(this+0)` provider 读形（vt+0xb8 槽46+展开；全零+无席位支用）。
    pub manager_provider_position: [f32; 2],
    /// `FUN_6f89b4c0()` 选择锚（None=0）。
    pub selection_anchor: Option<UnitRef>,
    /// `FUN_6f8a7200()` 焦点（None=0）。
    pub selection_focus: Option<UnitRef>,
    /// `FUN_6f5ea240()` 席位（None=0）。
    pub seat: Option<u32>,
    /// `FUN_6f6690e0()` 当前单目标查询（去重门用；None=0）。
    pub current_order_target: Option<u32>,
    /// `DAT_6fbb81d4` 缺省点值（BSS N8=显式供给）。
    pub point_default: f32,
    /// 编队旗（`FUN_6f668680()` 值）。
    pub formation_flag: u32,
}

/// 布点链目标来源（改写链站别；审计/钉值锚）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetSource {
    /// q1 命中=保留原目标（x,y 实参）。
    OriginalTarget,
    /// q2 命中=组长现位（this+0x58/60 直读）。
    LeaderPosition,
    /// q3 命中=选择锚现位。
    SelectionAnchorPosition,
    /// q4 命中=焦点现位。
    SelectionFocusPosition,
    /// 全零+无席位=manager provider 读形。
    ManagerProviderPosition,
}

/// 终段收尾形。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finalizer {
    /// `FUN_6f656750()`+投单+`FUN_6f675d60(rv)`（`[员+0x194]==3`∨当前单
    /// ∈{0xd0003,0xd0011} 支）。
    FinalizeB,
    /// 投单+`FUN_6f662bf0(rv,1,1)`（去重门过支/席位支）。
    FinalizeA,
    /// 去重门全同→零动作。
    None,
}

/// 组逐员下单结局。
#[derive(Debug, Clone, PartialEq)]
pub enum MemberOrderOutcome {
    /// 未投单：旗退（`[员+0x20]` 位 0）/当前单 0xd004b 退。
    NotIssued(NotIssuedReason),
    /// 席位支投单（直接返回，终段不执行）：`FUN_6f67e640(0,席位,&D4,&D4)`。
    SeatIssued { seat: u32, default_point: f32 },
    /// 终段投单/零动作。
    Dispatched {
        /// 改写后目标点。
        target: [f32; 2],
        /// 目标来源（布点链站别；门败=OriginalTarget 原目标）。
        source: TargetSource,
        /// 投单 arg2（布点链清 0=None；attack 支=对目标单位 id）。
        target_unit: Option<u32>,
        /// 收尾形。
        finalizer: Finalizer,
        /// 去重门判定（finalizer==None 时 true=全同零动作）。
        dedup_suppressed: bool,
    },
}

/// 未投单原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotIssuedReason {
    /// `[员+0x20]` 字节位 0（dword idx 8）旗在。
    MemberFlagExit,
    /// 当前单 `[员+0x24]==0xd004b`。
    CurrentOrderExit,
}

/// 组逐员下单成员域（`FUN_6f8ad6e0` 读取面；字段名=偏移）。
#[derive(Debug, Clone, PartialEq)]
pub struct MemberOrderFields {
    /// 单位引用（id/现位/矩形/owner）。
    pub unit: UnitRef,
    /// `[员+0x20]` 字节（位 0=旗退）。
    pub flags_20: u8,
    /// 当前单 `[员+0x24]`。
    pub current_order: u32,
    /// `[员+0x5c]`（布点链门位 0x20000000）。
    pub gate_5c: u32,
    /// `[员+0x200]`（门 OR 支：>0 整形）。
    pub field_200: i32,
    /// `[员+0x194]`（终段 ==3 支）。
    pub field_194: u32,
    /// `[员+0x48]/[员+0x50]` 存量单点（去重门比对域）。
    pub stored_point: [f32; 2],
}

/// 组逐员下单（`FUN_6f8ad6e0(员, 订单id, 组长参, x, y)` 模型）。
///
/// 逐值序见模块档。`leader_arg`==this（`ctx` 身份键=调用方约定：两 None=
/// 同体）时布点链运行；attack 支不入链。`this_key`/`leader_arg` 用 `Option`
/// 键承载（Some=id；None=None 值参）。
pub fn group_member_order(
    member: &MemberOrderFields,
    order_id: u32,
    leader_arg: Option<u32>,
    this_key: Option<u32>,
    x: f32,
    y: f32,
    ctx: &GroupOrderContext,
    oracle: &mut dyn PlacementOracle,
) -> MemberOrderOutcome {
    // 退出门。
    if member.flags_20 & 1 != 0 {
        return MemberOrderOutcome::NotIssued(NotIssuedReason::MemberFlagExit);
    }
    if member.current_order == ORDER_CURRENT_EXIT {
        return MemberOrderOutcome::NotIssued(NotIssuedReason::CurrentOrderExit);
    }
    let mut target = [x, y];
    let mut source = TargetSource::OriginalTarget;
    let mut arg2 = leader_arg;
    // 布点链门：组长参==this ∧ move/AImove ∧ 员门。
    let gate_pass = leader_arg == this_key
        && (order_id == ORDER_MOVE || order_id == ORDER_AI_MOVE)
        && ((member.gate_5c & MEMBER_GATE_BIT == 0) || member.field_200 > 0);
    if gate_pass {
        let member_ref = &member.unit;
        // q1：(0, 员)——rectA/ownerA=组长缺省，中心=员现位。
        let q1 = placement_exists(
            oracle,
            ctx.leader_rect_default,
            ctx.leader_owner,
            &ctx.leader_position,
            None,
            Some(member_ref),
            ctx.formation_flag,
        );
        if !q1 {
            // q2：(员, 0)——中心=组长现位直读。
            let q2 = placement_exists(
                oracle,
                ctx.leader_rect_default,
                ctx.leader_owner,
                &ctx.leader_position,
                Some(member_ref),
                None,
                ctx.formation_flag,
            );
            if q2 {
                target = ctx.leader_position;
                source = TargetSource::LeaderPosition;
            } else {
                // q3/q4：锚/焦点存在∧布点命中。
                let anchor_hit = ctx
                    .selection_anchor
                    .as_ref()
                    .map(|a| {
                        placement_exists(
                            oracle,
                            ctx.leader_rect_default,
                            ctx.leader_owner,
                            &ctx.leader_position,
                            Some(member_ref),
                            Some(a),
                            ctx.formation_flag,
                        )
                    })
                    .unwrap_or(false);
                if anchor_hit {
                    let a = ctx.selection_anchor.as_ref().unwrap();
                    target = a.position;
                    source = TargetSource::SelectionAnchorPosition;
                } else {
                    let focus_hit = ctx
                        .selection_focus
                        .as_ref()
                        .map(|f| {
                            placement_exists(
                                oracle,
                                ctx.leader_rect_default,
                                ctx.leader_owner,
                                &ctx.leader_position,
                                Some(member_ref),
                                Some(f),
                                ctx.formation_flag,
                            )
                        })
                        .unwrap_or(false);
                    if focus_hit {
                        let f = ctx.selection_focus.as_ref().unwrap();
                        target = f.position;
                        source = TargetSource::SelectionFocusPosition;
                    } else {
                        // 全零→席位支。
                        if let Some(seat) = ctx.seat {
                            return MemberOrderOutcome::SeatIssued {
                                seat,
                                default_point: ctx.point_default,
                            };
                        }
                        // 无席位→manager provider 读形。
                        target = ctx.manager_provider_position;
                        source = TargetSource::ManagerProviderPosition;
                    }
                }
            }
        }
        arg2 = None; // 布点链走毕 param_3 清 0。
    }
    // 终段派发。
    if member.field_194 == 3
        || member.current_order == FINAL_BRANCH_CURRENT_A
        || member.current_order == FINAL_BRANCH_CURRENT_B
    {
        MemberOrderOutcome::Dispatched {
            target,
            source,
            target_unit: arg2,
            finalizer: Finalizer::FinalizeB,
            dedup_suppressed: false,
        }
    } else {
        // 去重门：当前单同 id ∧ 当前单目标同 arg2 ∧（arg2==0→查询 0）∧
        // 存量点同 (x,y)（原实参比对，非改写目标）→零动作。
        let cur_target = ctx.current_order_target;
        let same_target_unit = if arg2.is_some() {
            cur_target == arg2
        } else {
            cur_target.is_none() || cur_target == Some(0)
        };
        let dedup = member.current_order == order_id
            && same_target_unit
            && member.stored_point[0] == x
            && member.stored_point[1] == y;
        if dedup {
            MemberOrderOutcome::Dispatched {
                target,
                source,
                target_unit: arg2,
                finalizer: Finalizer::None,
                dedup_suppressed: true,
            }
        } else {
            MemberOrderOutcome::Dispatched {
                target,
                source,
                target_unit: arg2,
                finalizer: Finalizer::FinalizeA,
                dedup_suppressed: false,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    /// 脚本化布点 Oracle：逐查询按脚本应答（前端序贯消费；穷尽=全 false）。
    #[derive(Default)]
    struct ScriptedOracle {
        outcomes: VecDeque<bool>,
        queries: Vec<PlacementQuery>,
    }

    impl ScriptedOracle {
        fn script(outcomes: &[bool]) -> Self {
            Self {
                outcomes: outcomes.iter().copied().collect(),
                queries: Vec::new(),
            }
        }
    }

    impl PlacementOracle for ScriptedOracle {
        fn placement_exists(&mut self, query: &PlacementQuery) -> bool {
            self.queries.push(query.clone());
            self.outcomes.pop_front().unwrap_or(false)
        }
    }

    fn member(id: u32, pos: [f32; 2]) -> MemberOrderFields {
        MemberOrderFields {
            unit: UnitRef::new(id, pos, 0x1640 + id, 0x34),
            flags_20: 0,
            current_order: 0xffff_ffff,
            gate_5c: 0,
            field_200: 0,
            field_194: 0,
            stored_point: [f32::NAN, f32::NAN],
        }
    }

    fn ctx(leader_pos: [f32; 2]) -> GroupOrderContext {
        GroupOrderContext {
            leader_rect_default: 0x4400,
            leader_owner: 0x3400,
            leader_position: leader_pos,
            manager_provider_position: [77.0, 88.0],
            selection_anchor: None,
            selection_focus: None,
            seat: None,
            current_order_target: None,
            point_default: 0.0,
            formation_flag: 1,
        }
    }

    #[test]
    fn exit_gates_fire_before_anything() {
        let mut o = ScriptedOracle::default();
        let c = ctx([0.0, 0.0]);
        // 旗退。
        let mut m = member(1, [100.0, 100.0]);
        m.flags_20 = 0x1;
        let out = group_member_order(&m, ORDER_AI_MOVE, Some(9), Some(9), 5.0, 6.0, &c, &mut o);
        assert_eq!(
            out,
            MemberOrderOutcome::NotIssued(NotIssuedReason::MemberFlagExit)
        );
        // 当前单 0xd004b 退。
        let mut m2 = member(2, [100.0, 100.0]);
        m2.current_order = ORDER_CURRENT_EXIT;
        let out2 = group_member_order(&m2, ORDER_AI_MOVE, Some(9), Some(9), 5.0, 6.0, &c, &mut o);
        assert_eq!(
            out2,
            MemberOrderOutcome::NotIssued(NotIssuedReason::CurrentOrderExit)
        );
        assert!(o.queries.is_empty(), "退出门先行零布点查询");
    }

    #[test]
    fn attack_order_skips_placement_chain() {
        // 0xd000f（attack——注册表定谳〔EV13〕，旧 smart 标注勘正）不入布点链
        // （门=0xd0012/0xd0014）→终段原目标+arg2=组长参。
        let mut o = ScriptedOracle::default();
        let c = ctx([10.0, 20.0]);
        let m = member(3, [100.0, 100.0]);
        let out = group_member_order(&m, ORDER_ATTACK, Some(42), Some(9), 0.0, 0.0, &c, &mut o);
        match out {
            MemberOrderOutcome::Dispatched {
                target,
                source,
                target_unit,
                finalizer,
                dedup_suppressed,
            } => {
                assert_eq!(target, [0.0, 0.0], "原目标实参（&D4 占位值）");
                assert_eq!(source, TargetSource::OriginalTarget);
                assert_eq!(target_unit, Some(42), "attack 支=对目标单位（0xd000f）");
                assert_eq!(finalizer, Finalizer::FinalizeA);
                assert!(!dedup_suppressed);
            }
            _ => panic!("attack 支应走终段派发"),
        }
        assert!(o.queries.is_empty(), "attack 支零布点查询");
    }

    #[test]
    fn q1_hit_keeps_original_target() {
        // q1 命中→保留原目标（勘误候选面：非「改写自身现位」）。
        let mut o = ScriptedOracle::script(&[true]);
        let c = ctx([10.0, 20.0]);
        let m = member(4, [100.0, 100.0]);
        let out = group_member_order(
            &m,
            ORDER_AI_MOVE,
            Some(9),
            Some(9),
            300.0,
            400.0,
            &c,
            &mut o,
        );
        match out {
            MemberOrderOutcome::Dispatched {
                target,
                source,
                target_unit,
                ..
            } => {
                assert_eq!(target, [300.0, 400.0]);
                assert_eq!(source, TargetSource::OriginalTarget);
                assert_eq!(target_unit, None, "布点链走毕 arg2 清 0");
            }
            _ => panic!("应终段派发"),
        }
        // 查询形状：A=None（rect=组长缺省）、B=员（中心=员现位）。
        assert_eq!(o.queries.len(), 1);
        assert_eq!(o.queries[0].center, [100.0, 100.0]);
        assert_eq!(o.queries[0].rect_a, 0x4400);
        assert_eq!(o.queries[0].rect_b, 0x1640 + 4);
        assert_eq!(o.queries[0].radius, PLACEMENT_RADIUS);
    }

    #[test]
    fn q1_miss_q2_hit_rewrites_leader_position() {
        // q1 败→q2 命中→目标=组长现位（this+0x58/60 直读形）。
        let mut o = ScriptedOracle::script(&[false, true]);
        let c = ctx([10.0, 20.0]);
        let m = member(5, [100.0, 100.0]);
        let out = group_member_order(&m, ORDER_MOVE, Some(9), Some(9), 300.0, 400.0, &c, &mut o);
        match out {
            MemberOrderOutcome::Dispatched { target, source, .. } => {
                assert_eq!(target, [10.0, 20.0], "组长现位（in_ECX+0x58/60）");
                assert_eq!(source, TargetSource::LeaderPosition);
            }
            _ => panic!("应终段派发"),
        }
        // q2 形状：A=员、B=None（中心=组长现位直读）。
        assert_eq!(o.queries[1].center, [10.0, 20.0]);
        assert_eq!(o.queries[1].rect_a, 0x1640 + 5);
    }

    #[test]
    fn anchor_focus_positions_take_over() {
        // q1/q2 败→锚命中→目标=锚现位；锚败→焦点命中→目标=焦点现位。
        let mut c = ctx([10.0, 20.0]);
        c.selection_anchor = Some(UnitRef::new(30, [500.0, 600.0], 0xaa, 0x34));
        c.selection_focus = Some(UnitRef::new(40, [700.0, 800.0], 0xbb, 0x34));
        let m = member(6, [100.0, 100.0]);
        // 焦点支：q1/q2/q3 败 → q4 命中。
        let mut o = ScriptedOracle::script(&[false, false, false, true]);
        let out = group_member_order(&m, ORDER_AI_MOVE, Some(9), Some(9), 0.0, 0.0, &c, &mut o);
        match out {
            MemberOrderOutcome::Dispatched { target, source, .. } => {
                assert_eq!(target, [700.0, 800.0], "焦点现位");
                assert_eq!(source, TargetSource::SelectionFocusPosition);
            }
            _ => panic!("应终段派发"),
        }
        // 锚命中支：q3=true。
        let mut o2 = ScriptedOracle::script(&[false, false, true]);
        let out2 = group_member_order(&m, ORDER_AI_MOVE, Some(9), Some(9), 0.0, 0.0, &c, &mut o2);
        match out2 {
            MemberOrderOutcome::Dispatched { target, source, .. } => {
                assert_eq!(target, [500.0, 600.0], "锚现位");
                assert_eq!(source, TargetSource::SelectionAnchorPosition);
            }
            _ => panic!("应终段派发"),
        }
        // q4 形状：A=员、B=焦点。
        assert_eq!(o.queries.len(), 4);
        assert_eq!(o.queries[3].center, [700.0, 800.0]);
        assert_eq!(o.queries[3].rect_b, 0xbb);
    }

    #[test]
    fn all_miss_seat_branch_returns_early() {
        // 四连全零+席位→席位支投单直接返回（终段不执行）。
        // 锚/焦点存在=四连查全发（None 时引擎短路零查询）。
        let mut c = ctx([10.0, 20.0]);
        c.seat = Some(77);
        c.point_default = 3.5;
        c.selection_anchor = Some(UnitRef::new(30, [500.0, 600.0], 0xaa, 0x34));
        c.selection_focus = Some(UnitRef::new(40, [700.0, 800.0], 0xbb, 0x34));
        let m = member(7, [100.0, 100.0]);
        let mut o = ScriptedOracle::script(&[false, false, false, false]);
        let out = group_member_order(&m, ORDER_MOVE, Some(9), Some(9), 0.0, 0.0, &c, &mut o);
        assert_eq!(
            out,
            MemberOrderOutcome::SeatIssued {
                seat: 77,
                default_point: 3.5
            }
        );
        assert_eq!(o.queries.len(), 4, "四连查穷尽");
        assert_eq!(o.queries[2].center, [500.0, 600.0], "q3=锚现位");
        assert_eq!(o.queries[3].center, [700.0, 800.0], "q4=焦点现位");
        // 无席位→manager provider 读形。
        c.seat = None;
        let mut o2 = ScriptedOracle::script(&[false, false, false, false]);
        let out2 = group_member_order(&m, ORDER_MOVE, Some(9), Some(9), 0.0, 0.0, &c, &mut o2);
        match out2 {
            MemberOrderOutcome::Dispatched { target, source, .. } => {
                assert_eq!(target, [77.0, 88.0]);
                assert_eq!(source, TargetSource::ManagerProviderPosition);
            }
            _ => panic!("应终段派发"),
        }
    }

    #[test]
    fn dedup_gate_suppresses_same_order() {
        // 去重门：当前单同 id∧同目标单位（None 面）∧存量点同实参→零动作。
        let mut o = ScriptedOracle::script(&[true]); // q1 命中=原目标 (300,400)
        let c = ctx([10.0, 20.0]);
        let mut m = member(8, [100.0, 100.0]);
        m.current_order = ORDER_AI_MOVE;
        m.stored_point = [300.0, 400.0];
        let out = group_member_order(
            &m,
            ORDER_AI_MOVE,
            Some(9),
            Some(9),
            300.0,
            400.0,
            &c,
            &mut o,
        );
        match out {
            MemberOrderOutcome::Dispatched {
                finalizer,
                dedup_suppressed,
                ..
            } => {
                assert_eq!(finalizer, Finalizer::None);
                assert!(dedup_suppressed);
            }
            _ => panic!("应终段派发"),
        }
        // 存量点异→FinalizeA 投单。
        m.stored_point = [1.0, 2.0];
        let out2 = group_member_order(
            &m,
            ORDER_AI_MOVE,
            Some(9),
            Some(9),
            300.0,
            400.0,
            &c,
            &mut o,
        );
        match out2 {
            MemberOrderOutcome::Dispatched {
                finalizer,
                dedup_suppressed,
                ..
            } => {
                assert_eq!(finalizer, Finalizer::FinalizeA);
                assert!(!dedup_suppressed);
            }
            _ => panic!("应终段派发"),
        }
        // field_194==3 支→FinalizeB。
        m.field_194 = 3;
        let out3 = group_member_order(
            &m,
            ORDER_AI_MOVE,
            Some(9),
            Some(9),
            300.0,
            400.0,
            &c,
            &mut o,
        );
        match out3 {
            MemberOrderOutcome::Dispatched { finalizer, .. } => {
                assert_eq!(finalizer, Finalizer::FinalizeB);
            }
            _ => panic!("应终段派发"),
        }
    }

    #[test]
    fn member_gate_bit_and_leader_mismatch_skip_chain() {
        // 门位在∧field_200≤0→布点链不入（原目标+arg2=组长参不清）。
        let mut o = ScriptedOracle::default();
        let c = ctx([10.0, 20.0]);
        let mut m = member(9, [100.0, 100.0]);
        m.gate_5c = MEMBER_GATE_BIT;
        m.field_200 = 0;
        let out = group_member_order(
            &m,
            ORDER_AI_MOVE,
            Some(9),
            Some(9),
            300.0,
            400.0,
            &c,
            &mut o,
        );
        match out {
            MemberOrderOutcome::Dispatched {
                target,
                target_unit,
                ..
            } => {
                assert_eq!(target, [300.0, 400.0]);
                assert_eq!(target_unit, Some(9), "门败路径 arg2 不清 0");
            }
            _ => panic!("应终段派发"),
        }
        assert!(o.queries.is_empty());
        // 组长参≠this→链不入。
        let out2 = group_member_order(
            &m,
            ORDER_AI_MOVE,
            Some(42),
            Some(9),
            300.0,
            400.0,
            &c,
            &mut o,
        );
        match out2 {
            MemberOrderOutcome::Dispatched { target_unit, .. } => {
                assert_eq!(target_unit, Some(42));
            }
            _ => panic!("应终段派发"),
        }
        assert!(o.queries.is_empty());
    }
}
