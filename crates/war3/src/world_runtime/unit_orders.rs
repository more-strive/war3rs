//! 单位命令执行域·接单模型层（E-0250 主班+增补班消费；P2 写码班线C
//! 2026-11-17 落码，2026-11-18 移动窗收缩为纯函数层）。
//!
//! 消费 E-0250 事实A/J/K 的接单集合与记录字段。**执行链已接线**：接单后
//! 的装载首施加/到期批处理驱动/复位站/位置单一源=
//! [`super::motion_chain::UnitCommandRuntime`]（运行时组装面）；
//! [`super::motion_exec`]（执行核）；本模块只承载无状态接单判定与记录
//! 模型（单一源，运行时与测试共用）。

// ===== VA/常量锚（E-0250 主班+增补班 raw 钉值；只锚证据面） =====

/// 点单推入原语（thiscall ECX=单位；事实A）。
pub const FN_PUSH_POINT: u32 = 0x6f68_0620;
/// 立即单推入原语（事实A）。
pub const FN_PUSH_IMMEDIATE: u32 = 0x6f68_0540;
/// 即时点单推入原语（事实A）。
pub const FN_PUSH_INSTANT_POINT: u32 = 0x6f68_06d0;
/// 移动订单执行挂点（thiscall ECX=运动组件；事实H）。
pub const FN_MOVE_EXEC_HOOK: u32 = 0x6f11_fde0;
/// 施加体（事实M）。
pub const FN_APPLY_STEP: u32 = 0x6f11_fba0;
/// 步进计算体（事实M 八步）。
pub const FN_STEP_MATH: u32 = 0x6f11_ff20;
/// 位置写链内层（事实B：+0x78/7c 写+vt 槽21 通知）。
pub const FN_POS_WRITE: u32 = 0x6f10_cb20;
/// 位置变更通知槽（提供者 vt+0x54=槽 21；事实B）。
pub const PROVIDER_NOTIFY_SLOT: u32 = 21;
/// 世界→格换算（事实D：col/row=round((x−X0)×1/128+0.5)）。
pub const FN_WORLD_TO_GRID: u32 = 0x6f72_31a0;
/// CAbilityMove vtable（RTTI 直证 TD 0x6fba9940→COL 0x6fabb644；事实J）。
pub const VT_CABILITY_MOVE: u32 = 0x6fa3_4fd8;
/// 订单名表 .rdata 基（事实K：attack@+0x00/move@+0x2c/patrol@+0x3c/
/// holdposition@+0x44/stop@+0x60…）。
pub const ORDER_NAME_TABLE: u32 = 0x6f9a_cac0;
/// 到期批处理（事实L：mgr+0x68/+0x110 时间键控队列三步族）。
pub const FN_DUE_BATCH: u32 = 0x6f02_eef0;
/// 运动内部事件键（事实L：FUN_6f773bf0 param_7→尾 FUN_6f039010 事件）。
pub const MOTION_EVENT_KEY: u32 = 0xd019c;
/// ε 吸附阈值 DAT_6fb59398（事实M 引值 9.77e-4）。
pub const SNAP_EPSILON: f32 = 9.77e-4;
/// BSS 运行期值锚（磁盘零镜像警示沿用 E-0240 口径——值=显式供给不入常量）：
/// `DAT_6fbc6a48`=步进门（量纲 Δt² 候选）、`DAT_6fbc6a4c`=邻域乘窗（R-UM-2）、
/// `FUN_6f1064a0` 返回+0x48=步长夹取成员（运行期域）。

/// 订单 id：未/尾（记录 +0x24 0xffffffff；事实A）。
pub const ORDER_NONE: u32 = 0xffff_ffff;
/// 订单 id：move（点集成员；赋值规则已闭＝E-0250 事实K 沿留⑬收口〔WSIM-EV13
/// R256〕：注册表 FUN_6f46a570 348 对机械提取 move=0xd0012 维持）。
pub const ORDER_MOVE: u32 = 0xd0012;
/// 订单 id：stop（**注册表定谳 stop=0xd0004**——E-0250 事实K 沿留⑬收口
/// 〔WSIM-EV13 R256〕：注册体 FUN_6f46a570 348 对机械提取＋E-0310 同表互证
/// ＋[`crate::world_runtime::spell::orders`]「停单 0xd0004」在档同形；
/// `FUN_6f680540` 0xd0004＝死亡门支〔`[u+0x5c]&0x100` 在→0xdd，活单位受理
/// 不入队〕。旧注「stop=0xd0005 恒受理」名↔id 张力就此裁定＝勘正成立）。
pub const ORDER_STOP: u32 = 0xd0004;
/// 订单 id：内置恒受理单（0xd0005；**注册表未名**〔0xd0005..0xd000b 未名
/// 清单——同上收口〕；`FUN_6f680540` 前置门恒受理不入队＝asm 直证；非
/// stop——旧「stop=0xd0005」标注勘正为内置支）。
pub const ORDER_BUILTIN_ACCEPT: u32 = 0xd0005;
/// 订单 id：holdposition（**注册表定谳 holdposition=0xd0019**——同上收口
/// 勘误升格：原注「0xd0016=holdposition/0xd0014=patrol」两行倒置勘正；
/// 立即插队接受集成员〔vt+0x304=FUN_6f5de320 asm；0xd0019∉点集∈立即集——
/// V10 位形与 holdposition 语义对合〕）。
pub const ORDER_HOLD: u32 = 0xd0019;
/// 订单 id：patrol（**注册表定谳 patrol=0xd0016**——同上勘误；点单插队
/// 接受集成员〔vt+0x300 asm〕；布点链门值集 {0xd0012,0xd0014} 不含 patrol
/// ＝asm 直证形不变——0xd0014=AImove 见
/// [`super::formation_band::ORDER_AI_MOVE`]）。
pub const ORDER_PATROL: u32 = 0xd0016;
/// 订单 id：smart（**注册表定谳 smart=0xd0003**——同上收口；点单插队/owner
/// 支集成员；终段 B 支当前单值之一）。
pub const ORDER_SMART: u32 = 0xd0003;
/// 订单 id：attack（**注册表定谳 attack=0xd000f**——同上收口；点集成员∉
/// 立即集＝asm 直证；对单位右击实投形——formation_band 旧「smart=0xd000f」
/// 标注就此勘正）。
pub const ORDER_ATTACK: u32 = 0xd000f;
/// 订单 id：attackonce（**注册表定谳 0xd0011**——同上收口；终段 B 支当前单
/// 值之一）。
pub const ORDER_ATTACK_ONCE: u32 = 0xd0011;

/// 点单插队接受集（vt+0x300=FUN_6f5de360；事实J/V10）。
pub const POINT_INSERT_SET: &[u32] = &[
    0xd0012, 0xd0014, 0xd0016, 0xd0017, 0xd0002, 0xd0003, 0xd000f,
];
/// 立即单插队接受集（vt+0x304=FUN_6f5de320；事实J/V10）。
pub const IMMEDIATE_INSERT_SET: &[u32] = &[0xd0019, 0xd0012, 0xd0016, 0xd0017];
/// 点单 owner 支集（vt+0x25c 基推入失败 ∧ id∈此集→owner vt+0xec→FUN_6f1ccf30
/// 校验→0/0xdd；校验体未逐句=Unclosed 臂）。
pub const POINT_OWNER_SUPPORT_SET: &[u32] = &[0xd0002, 0xd0003, 0xd000f];
/// 立即单 owner 支集（vt+0x264 同构；事实J）。
pub const IMMEDIATE_OWNER_SUPPORT_SET: &[u32] = &[0xd0012, 0xd0016, 0xd0017, 0xd0019];

/// 返码：受理。
pub const ORDER_ACCEPTED: u32 = 0;
/// 返码：能力层拒（插队失败 ∧ vt+0x268 队空谓词假；事实J 三码分层）。
pub const ORDER_REJECT_CAPABILITY: u32 = 0xb8;
/// 返码：消费层计数解码拒（rec+0x3c/40/44；计数写方=沿留⑫）。
pub const ORDER_REJECT_QUEUE_COUNT: u32 = 0xb9;
/// 返码：未识别（掩码门关/不在接受集/owner 校验败/0xd0004 死亡门；事实A/J/K）。
pub const ORDER_REJECT_UNRECOGNIZED: u32 = 0xdd;

// ===== 订单记录（CAbilityMove 族模型） =====

/// CAbilityMove 订单记录模型（事实A SOrder 形+事实J 类定谳；字段名=偏移）。
#[derive(Debug, Clone, PartialEq)]
pub struct CUnitOrderRecord {
    /// +0x24 当前订单 id（0xffffffff=无/尾）。
    pub current_id: u32,
    /// +0x48/+0x4c 订单点 x/y（点单推入写面；立即单不写点=登记级缺席）。
    pub point: Option<[f32; 2]>,
    /// +0x3c/+0x40/+0x44 队列计数三槽（**写方=沿留⑫未逐句**——模型不增减，
    /// 审计承载位；0xb9 消费层计数拒码在本模型不可达=如实登记）。
    pub queue_counts: [u32; 3],
    /// +0x14/+0x18 链两域（`FUN_6f11fde0` 拷入运动组件 +0x68/+0x6c）。
    pub chain: [u32; 2],
}

impl Default for CUnitOrderRecord {
    fn default() -> Self {
        Self {
            current_id: ORDER_NONE,
            point: None,
            queue_counts: [0; 3],
            chain: [ORDER_NONE; 2],
        }
    }
}

// ===== 接单执行体 =====

/// 一次接单的结局（引擎返码+未闭臂结构化登记）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderIntake {
    /// 受理（返码 0）。
    Accepted,
    /// 拒（返码 0xb8/0xb9/0xdd；层别见常量档）。
    Rejected(u32),
    /// 未闭臂（登记不实现，不冒充返码）：owner 支校验体 FUN_6f1ccf30 未逐句。
    OwnerSupportUnclosed,
}

/// 点单推入（`FUN_6f680620` 模型；E-0250 事实A 门序+事实J 插队集）。
///
/// 判定序：掩码门 `[u+0x1e0]&[u+0x1dc]!=0xffffffff`（关→0xdd，V4）→
/// vt+0x25c 基推入=插队虚调用 vt+0x300（id∈集→受理写记录；id∉集→0xdd）→
/// owner 支集成员=Unclosed（校验体未逐句）→其余=0xdd。
pub fn push_point_order(
    masks: &UnitOrderMasks,
    record: &mut CUnitOrderRecord,
    order_id: u32,
    x: f32,
    y: f32,
) -> OrderIntake {
    if masks.mask_1e0 & masks.mask_1dc == 0xffff_ffff {
        return OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED);
    }
    if POINT_INSERT_SET.contains(&order_id) {
        record.current_id = order_id;
        record.point = Some([x, y]);
        return OrderIntake::Accepted;
    }
    if POINT_OWNER_SUPPORT_SET.contains(&order_id) {
        return OrderIntake::OwnerSupportUnclosed;
    }
    OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED)
}

/// 立即单推入（`FUN_6f680540` 模型；事实A/K 前置门+事实J 插队集；id 定谳
/// ＝E-0250 事实K 注册表收口〔WSIM-EV13 R256〕——stop=0xd0004/内置=0xd0005）。
///
/// 前置门：0xd0005=**内置恒受理不入队**（队列/记录零触碰）；0xd0004=stop
/// 死亡门 `[u+0x5c]&0x100`（位在→0xdd，活单位受理不入队）；其余→vt+0x264
/// 基推入（id∉集→0xdd；owner 支集成员=Unclosed）。返回 `(结局, 是否触及
/// 记录)`——stop 活单位受理且不写记录（队列零触碰=asm 直证）。
pub fn push_immediate_order(
    death_flags_5c: u32,
    record: &mut CUnitOrderRecord,
    order_id: u32,
) -> (OrderIntake, bool) {
    if order_id == ORDER_BUILTIN_ACCEPT {
        return (OrderIntake::Accepted, false);
    }
    if order_id == ORDER_STOP {
        if death_flags_5c & 0x100 != 0 {
            return (OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED), false);
        }
        return (OrderIntake::Accepted, false);
    }
    if IMMEDIATE_INSERT_SET.contains(&order_id) {
        record.current_id = order_id;
        return (OrderIntake::Accepted, true);
    }
    if IMMEDIATE_OWNER_SUPPORT_SET.contains(&order_id) {
        return (OrderIntake::OwnerSupportUnclosed, false);
    }
    (OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED), false)
}

// ===== 单位侧掩码对（C1 契约） =====

/// 单位订单掩码对（C1 契约：+0x1dc/+0x1e0；0xffffffff=关）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitOrderMasks {
    /// +0x1dc。
    pub mask_1dc: u32,
    /// +0x1e0。
    pub mask_1e0: u32,
}

impl Default for UnitOrderMasks {
    /// 引擎关断位形（0xffffffff 掩码对=门关；事实A「0xffffffff=关」）。
    fn default() -> Self {
        Self {
            mask_1dc: 0xffff_ffff,
            mask_1e0: 0xffff_ffff,
        }
    }
}

impl UnitOrderMasks {
    /// 开门位形（位掩码对可过门；`a & b != 0xffffffff`）。值=调用方显式供给。
    pub fn open(a: u32, b: u32) -> Self {
        Self {
            mask_1dc: a,
            mask_1e0: b,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_sets_are_disjoint_per_evidence() {
        // V10：0xd0012∈点集∧立即集；0xd0019∉点集∈立即集；0xd000f∈点集∉立即集。
        assert!(POINT_INSERT_SET.contains(&ORDER_MOVE));
        assert!(IMMEDIATE_INSERT_SET.contains(&ORDER_MOVE));
        assert!(!POINT_INSERT_SET.contains(&0xd0019));
        assert!(IMMEDIATE_INSERT_SET.contains(&0xd0019));
        assert!(POINT_INSERT_SET.contains(&0xd000f));
        assert!(!IMMEDIATE_INSERT_SET.contains(&0xd000f));
        // 注册表定谳位形（E-0250 事实K 沿留⑬收口〔WSIM-EV13 R256〕）：
        // holdposition=0xd0019∈立即集∧∉点集；patrol=0xd0016∈点集∧∈立即集。
        assert!(!POINT_INSERT_SET.contains(&ORDER_HOLD));
        assert!(IMMEDIATE_INSERT_SET.contains(&ORDER_HOLD));
        assert!(POINT_INSERT_SET.contains(&ORDER_PATROL));
        assert!(IMMEDIATE_INSERT_SET.contains(&ORDER_PATROL));
    }

    #[test]
    fn order_registry_names_e0250k_ev13() {
        // E-0250 事实K 沿留⑬收口（WSIM-EV13 R256）：注册表 FUN_6f46a570 348 对
        // 机械提取九钉（勘误 patrol/holdposition/AImove 三行升格）。
        assert_eq!(ORDER_SMART, 0xd0003);
        assert_eq!(
            ORDER_STOP, 0xd0004,
            "注册表 stop=0xd0004（旧 0xd0005 张力裁定）"
        );
        assert_eq!(ORDER_BUILTIN_ACCEPT, 0xd0005, "注册表 0xd0005 未名内置支");
        assert_eq!(ORDER_MOVE, 0xd0012);
        assert_eq!(
            super::super::formation_band::ORDER_AI_MOVE,
            0xd0014,
            "0xd0014=AImove 非 patrol"
        );
        assert_eq!(
            ORDER_PATROL, 0xd0016,
            "注册表 patrol=0xd0016（两行倒置勘正）"
        );
        assert_eq!(
            ORDER_HOLD, 0xd0019,
            "注册表 holdposition=0xd0019（两行倒置勘正）"
        );
        assert_eq!(ORDER_ATTACK, 0xd000f);
        assert_eq!(ORDER_ATTACK_ONCE, 0xd0011);
    }

    #[test]
    fn move_order_intake_path() {
        let mut rec = CUnitOrderRecord::default();
        // 掩码门开→点集受理→记录写 id/点。
        assert_eq!(
            push_point_order(
                &UnitOrderMasks::open(0xf3f3_f3f3, 0xf3f3_f3f3),
                &mut rec,
                ORDER_MOVE,
                100.0,
                0.0
            ),
            OrderIntake::Accepted
        );
        assert_eq!(rec.current_id, ORDER_MOVE);
        assert_eq!(rec.point, Some([100.0, 0.0]));
        assert_eq!(rec.chain, [ORDER_NONE, ORDER_NONE], "链域=记录 +0x14/18");
        // 掩码门关→0xdd（V4）。
        let mut rec2 = CUnitOrderRecord::default();
        assert_eq!(
            push_point_order(&UnitOrderMasks::default(), &mut rec2, ORDER_MOVE, 5.0, 5.0),
            OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED)
        );
        // 未知 id→0xdd。
        assert_eq!(
            push_point_order(&UnitOrderMasks::open(1, 1), &mut rec, 0xd999, 5.0, 5.0),
            OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED)
        );
    }

    #[test]
    fn stop_and_hold_intake_paths() {
        let mut rec = CUnitOrderRecord::default();
        // hold=0xd0019（注册表 holdposition——EV13 勘误升格）：立即集受理
        // （写 current_id；点面不写=登记级缺席）。
        let (o, touched) = push_immediate_order(0, &mut rec, ORDER_HOLD);
        assert_eq!(o, OrderIntake::Accepted);
        assert!(touched);
        assert_eq!(rec.current_id, ORDER_HOLD);
        assert_eq!(rec.point, None);
        // stop=0xd0004：死亡门活臂受理不入队（记录零触碰）。
        let mut rec2 = CUnitOrderRecord::default();
        let (o, touched) = push_immediate_order(0, &mut rec2, ORDER_STOP);
        assert_eq!(o, OrderIntake::Accepted);
        assert!(!touched, "队列零触碰");
        assert_eq!(rec2.current_id, ORDER_NONE);
        // stop 死亡门：旗在→0xdd。
        let mut rec3 = CUnitOrderRecord::default();
        let (o, _) = push_immediate_order(0x100, &mut rec3, ORDER_STOP);
        assert_eq!(o, OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED));
        // 内置 0xd0005：恒受理不入队（注册表未名——EV13）。
        let mut rec4 = CUnitOrderRecord::default();
        let (o, _) = push_immediate_order(0, &mut rec4, ORDER_BUILTIN_ACCEPT);
        assert_eq!(o, OrderIntake::Accepted);
        assert_eq!(rec4.current_id, ORDER_NONE);
        // 未知 id→0xdd。
        let (o, _) = push_immediate_order(0, &mut rec, 0xd888);
        assert_eq!(o, OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED));
    }
}
