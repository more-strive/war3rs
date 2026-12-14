//! 边缘滚动方向码分派与双轴驱动契约模型（E-0213 增补 CAM-EDGE-EV3·battle
//! 台账 R346 消费，CAM-EDGE-W2 2026-12-14；消费窗零 REA job）。
//!
//! # 定位
//!
//! `CCameraWar3` vt[3]（[`drive_va::FN_DISPATCHER`]，vftable `0x6f98b37c+0xc`
//! 唯一数据引用，R339①）事件臂＝方向码 `{1,2,4,5,6,8,9,10}` 分派协议→
//! 滚动臂六门链→施加体 [`drive_va::FN_APPLY_DIR`]（四方向位分解→双轴驱动
//! [`drive_va::FN_Y_DRIVE`]/[`drive_va::FN_X_DRIVE`]＋is_mouse 边缘 8 方向光标支）。
//! 施加级（0.03s tween 重施加）与光标屏幕 xy 源链已由 [`super::edge_pan`]
//! ＋`game_input::cursor_source` 承载（R341）＝本模块补生产侧分派/施加/
//! 驱动环节。
//!
//! # 证据锚
//!
//! - `docs/evidence/e0213.md` 增补（CAM-EDGE-EV3 R346）①–⑨节；
//! - 同档 R339 增补②（FUN_6f343dd0 分派全形/FUN_6f342730 体级）；
//! - `evidence/summaries/cam-edge-ev3-20261214.txt`（207/207 PASS 双跑同
//!   哈希 `36595e01…ec743`；S1 cursor 跳表臂字节/S2 位分解与光标支/S3 双轴
//!   驱动体级/S4 MovementModifier/S6 码表/S7 六门链/S8 键盘四臂/S9 vt[3]
//!   直呼站全谱）；
//! - `evidence/parsers/probe_cam_edge_ev3_static.py` v2（sha256
//!   `adb9fc9f…244d`，模型来源）；
//! - join＝E-0323（sin/cos 勘正 `6f771fb6`=sin/`6f77212e`=cos）、E-0340
//!   增补二十九 C⑲（slot14 信号构造 0x1a0064/65/68）、E-0262 R346 增补
//!   （光标 token 语料注册表 FUN_6f3351a0）、E-0193/R339①
//!   （`[CGameUI+0x3bc]`=CWorldFrameWar3）。
//!
//! # UNPROVEN 边界（沿留不猜补）
//!
//! 1. `msg[+8]∈{1,2,4,5,6,8,9,10}` 方向码最终写站＝静态零直写命中＝
//!    运行期沿留（R346⑨a；生产端 slot14 构造/CDragScrollMode 转发链已闭
//!    ＝E-0340 C⑲，寄存器间接/堆写静态不可判定）——产品**不造方向码
//!    输入源**，本模型以显式输入承载。
//! 2. 双轴数值语义精校：θ=axis（Y）/axis−`[0x6fb696f8]`（X）直代系 R346
//!    现文机械转录；axis∈{0,1} 作弧度的运行期真值与 `FUN_6f3469c0`
//!    axis→±1.0f 对应向＝R346⑨(b) 他机沿留——模型 sign/bias 均**显式
//!    输入**承载，不落数值猜测。
//! 3. `[0x6fb696f8]`（X 轴相机朝向角偏置）运行期写方＝他机（R346⑨c）。
//! 4. 光标支 GPU 呈现/延迟光标栈环形缓冲体级＝光标域窗（e0262 R346 增补
//!    在档）；本模型只承载 FUN_6f342730 站序（push/pop/设 id/滚动态旗）。
//! 5. 键盘臂 `push 0/eax` 站级形态差异登记（R346③）；is_down 语义按
//!    R339②「0x40060064 按下/0x40060066 释放」承载。
//! 6. 运行期逐帧行为（边缘滚动实感/sin·cos 位级对拍/光标切换实感）＝
//!    环境阻塞（他机）。

// ===== VA 常量带（E-0213 R346 ①②④⑤⑥⑦；摘要 S1–S9 站面对拍锚） =====

/// 函数与站址带（测试侧 PE 直读逐值对拍；模块名 `drive_va` 避让
/// `edge_pan::va` glob 重导出同名冲突——cursor_source `cursor_va` 专名
/// 先例同型）。
pub mod drive_va {
    /// `FUN_6f343dd0`＝CCameraWar3 vt[3] 事件臂（1357B/102 块；vt
    /// `0x6f98b37c+0xc` 唯一数据引用；E8/E9 零站＝纯虚槽派发，R339①）。
    pub const FN_DISPATCHER: u32 = 0x6f34_3dd0;
    /// `CCameraWar3::vftable`（RTTI `.?AVCCameraWar3@@`，R339①）。
    pub const CAM_VT: u32 = 0x6f98_b37c;
    /// 方向码表 `@0x6f344328`（11B；R346①）。
    pub const CODE_TABLE: u32 = 0x6f34_4328;
    /// 跳表 `@0x6f344320`（8 项，slot0/slot1 两值；R346①）。
    pub const JUMP_TABLE: u32 = 0x6f34_4320;
    /// slot0＝滚动臂入口（0x6f343e54..0x6f343ebc 六门链；R346②）。
    pub const SCROLL_ARM: u32 = 0x6f34_3e54;
    /// slot1＝拒绝臂（`return 0`；code 3/7 与越界码；R346①）。
    pub const REJECT_ARM: u32 = 0x6f34_3f66;

    // ----- 滚动臂六门链站址（R346②；摘要 S7 字节钉） -----
    /// 门2 `[cam+0x30]==0`（mousescrolldisable 旗比对站）。
    pub const GATE2_MOUSESCROLLDISABLE: u32 = 0x6f34_3e6d;
    /// 门3 `[CGameUI+0x1ac]!=0`（在局旗站）。
    pub const GATE3_INGAME: u32 = 0x6f34_3e76;
    /// 门5 `[[CGameUI+0x24c]+0xa0]==0`（非框选站）。
    pub const GATE5_NOBOXSELECT: u32 = 0x6f34_3e92;
    /// 门6 `FUN_6f374ae0()==0`（非中键拖拽站）。
    pub const GATE6_NODRAG: u32 = 0x6f34_3eaf;
    /// 门1 体＝`FUN_6f3436b0`（[cam+0x464] 非零经 FUN_6f037350 句柄有效门，
    /// E8 恰 5；R339③）。
    pub const FN_HANDLE_GATE: u32 = 0x6f34_36b0;
    /// 门6 体＝`FUN_6f374ae0`（CGameUI+0x84 getter 拖拽进行旗；R335④）。
    pub const FN_DRAG_GATE: u32 = 0x6f37_4ae0;
    /// 鼠标滚动速度读站 `movss [esi+0x4fc]`（@0x6f343ebc；R336③ CGameUI
    /// 域真读者两体之一）。
    pub const SPEED_4FC_READ: u32 = 0x6f34_3ebc;

    // ----- 键盘臂四站（R346③；摘要 S8） -----
    /// 键值 `0x204`→dir 4 push 站。
    pub const KEY_ST_204: u32 = 0x6f34_4081;
    /// 键值 `0x207`→dir 2 push 站。
    pub const KEY_ST_207: u32 = 0x6f34_40ba;
    /// 键值 `0x206`→dir 8 push 站。
    pub const KEY_ST_206: u32 = 0x6f34_40e1;
    /// 键值 `0x205`→dir 1 push 站。
    pub const KEY_ST_205: u32 = 0x6f34_4109;

    // ----- 施加体 FUN_6f342730（297B；R339②/R346④） -----
    /// `FUN_6f342730`＝四方向位分解＋is_mouse 光标支（全 .text E8 恰 5 全在
    /// FUN_6f343dd0 内＝唯一宿主，R339②）。
    pub const FN_APPLY_DIR: u32 = 0x6f34_2730;
    /// 双轴 E8 站：`FUN_6f347970` 恰 2（摘要 S3）。
    pub const E8_Y_SITES: [u32; 2] = [0x6f34_2757, 0x6f34_2774];
    /// 双轴 E8 站：`FUN_6f343290` 恰 2（摘要 S3）。
    pub const E8_X_SITES: [u32; 2] = [0x6f34_278f, 0x6f34_27aa];
    /// 位分解门站（bit0(&1) 门；摘要 S2）。
    pub const BIT0_GATE: u32 = 0x6f34_2744;
    /// dir→cursor_id 跳表 `@0x6f34285c`（10 项 dir−1 索引；R346⑤勘定
    /// ev59e-b 伪码 `case 4: 10` 歧义＝十进制 0xa）。
    pub const CURSOR_JT: u32 = 0x6f34_285c;
    /// cursor 跳表汇合点（dir 3/7 汇合＝无光标切换；R346⑤）。
    pub const CURSOR_JT_CONVERGE: u32 = 0x6f34_2810;

    // ----- 双轴驱动（R346⑥；摘要 S3 体级） -----
    /// `FUN_6f347970`＝Y 轴驱动（槽基 `[cam+0x45c+axis*4]`）。
    pub const FN_Y_DRIVE: u32 = 0x6f34_7970;
    /// `FUN_6f343290`＝X 轴驱动（槽基 `[cam+0x454+axis*4]`）。
    pub const FN_X_DRIVE: u32 = 0x6f34_3290;
    /// `FUN_6f3469c0`＝axis→±1.0f 符号原语（ST(0)；字节钉 0xbf800000@+7/
    /// 0x3f800000@+18；axis→sign 对应向沿留 R346⑨b）。
    pub const FN_SIGN: u32 = 0x6f34_69c0;
    /// Y 速度基常量 `[0x6f951ea8]`＝3000.0f（PE 直读双常量之一）。
    pub const SPEED_BASE_Y: u32 = 0x6f95_1ea8;
    /// X 速度基常量 `[0x6f951eac]`＝3000.0f。
    pub const SPEED_BASE_X: u32 = 0x6f95_1eac;
    /// X 轴角偏置 `[0x6fb696f8]`（BSS 运行期相机朝向角偏置源；写方沿留
    /// R346⑨c）。
    pub const X_BIAS_DAT: u32 = 0x6fb6_96f8;
    /// sin 原语（E-0323 勘正 `FUN_6f771fb6`）。
    pub const FN_SIN: u32 = 0x6f77_1fb6;
    /// cos 原语（E-0323 勘正 `FUN_6f77212e`）。
    pub const FN_COS: u32 = 0x6f77_212e;
    /// tween 槽定位 `FUN_6f045740([cam+0x15c], &slot)`。
    pub const FN_TWEEN_LOCATE: u32 = 0x6f04_5740;
    /// `FUN_6f03e6e0`＝MovementModifier 创建（第一参 `[cam+0x1a4]`）。
    pub const FN_MOVE_APPLY: u32 = 0x6f03_e6e0;
    /// `FUN_6f0467f0`＝修饰符取消（FUN_6f037350 查→FUN_6f10c980 移除）。
    pub const FN_MOVE_CANCEL: u32 = 0x6f04_67f0;
    /// 修饰符注册表查 `FUN_6f037350`。
    pub const FN_REGISTRY_FIND: u32 = 0x6f03_7350;
    /// 修饰符注册表移除 `FUN_6f10c980`。
    pub const FN_REGISTRY_REMOVE: u32 = 0x6f10_c980;

    // ----- 光标支原语（R339②/R346④；摘要 S2 尾段） -----
    /// CGameUI 单例 getter `FUN_6f34f3a0`（尾段取 wf 前置）。
    pub const FN_CGAMEUI_GET: u32 = 0x6f34_f3a0;
    /// 清滚动着色 `FUN_6f36c240`。
    pub const FN_CURSOR_TINT_CLEAR: u32 = 0x6f36_c240;
    /// 延迟光标栈 push `FUN_6f369810(1,0,0)`。
    pub const FN_CURSOR_DELAY_PUSH: u32 = 0x6f36_9810;
    /// 设光标 `FUN_6f36d230(cursor_id,0,0)`。
    pub const FN_CURSOR_SET: u32 = 0x6f36_d230;
    /// 延迟光标栈弹 `FUN_6f3697c0`（停滚支）。
    pub const FN_CURSOR_DELAY_POP: u32 = 0x6f36_97c0;

    // ----- vt[3] 直呼站三件（R346 面①；登记面＝运行期信号域） -----
    /// `CCameraWar3` vt[3] 直呼站全谱恰 3（字节 `ff 52 0c`），全在
    /// CDragScrollMode slot3 尾跳三容器（转发域；msg[+8] 写站沿留 R346⑨a）。
    pub const VT3_CALL_SITES: [u32; 3] = [0x6f3a_0f8c, 0x6f3a_5ddc, 0x6f3a_6a55];
}

/// 对象偏移带（CCameraWar3 实例＝`[CGameUI+0x254]`，R339①勘正）。
pub mod slot {
    /// Y 轴双 tween 句柄槽基 `[cam+0x45c+axis*4]`。
    pub const Y_BASE: u32 = 0x45c;
    /// X 轴双 tween 句柄槽基 `[cam+0x454+axis*4]`。
    pub const X_BASE: u32 = 0x454;
    /// tween 槽定位第一参 `[cam+0x15c]`。
    pub const TWEEN_LIST: u32 = 0x15c;
    /// MovementModifier 创建第一参 `[cam+0x1a4]`。
    pub const MOVE_LIST: u32 = 0x1a4;
    /// 鼠标滚动速度因子 `[cam+0x4fc]`（mousescroll，R336② e0127 join）。
    pub const MOUSE_SPEED: u32 = 0x4fc;
    /// 键盘滚动速度因子 `[cam+0x500]`（keyscroll）。
    pub const KEY_SPEED: u32 = 0x500;
    /// mousescrolldisable 旗 `[cam+0x30]`（case 0x28 落槽）。
    pub const MOUSESCROLLDISABLE: u32 = 0x30;
    /// 模态门旗 `[cam+0x2c]`（!=0→分派体 return 0，R346①）。
    pub const MODAL_FLAG: u32 = 0x2c;
    /// 门1 句柄 `[cam+0x464]`（FUN_6f3436b0 句柄门）。
    pub const HANDLE_GATE: u32 = 0x464;
}

/// CGameUI 对象偏移带（R346②；R339①双对象分立：cam=[CGameUI+0x254]）。
pub mod gameui {
    /// 在局旗 `[CGameUI+0x1ac]`（门3）。
    pub const IN_GAME_FLAG: u32 = 0x1ac;
    /// 框选/选择对象槽 `[CGameUI+0x24c]`。
    pub const SELECTION_OBJ: u32 = 0x24c;
    /// 框选环头 `[sel+0xa0]`（门5 非框选）。
    pub const SELECTION_BOX_OFF: u32 = 0xa0;
    /// CWorldFrameWar3 槽 `[CGameUI+0x3bc]`（光标支 wf 源；R339①勘正）。
    pub const WF_SLOT: u32 = 0x3bc;
}

/// CWorldFrameWar3 偏移带（光标支）。
pub mod worldframe {
    /// 滚动态旗 `[wf+0x1c0]`（active!=0→1／active==0→0；R346④）。
    pub const SCROLL_FLAG: u32 = 0x1c0;
    /// 延迟光标环形缓冲 `[wf+0x1b0]`（e0262 R346 增补在档）。
    pub const DELAY_RING: u32 = 0x1b0;
}

// ===== 字节钉（E-0213 R346 ①④⑤；摘要 S1/S6 PE 直读对拍锚） =====

/// 方向码表 11B `@0x6f344328`（索引=code−1；摘要 S6 全读）：
/// `{1,2,4,5,6,8,9,10}→0`＝slot0 滚动臂；`{3,7}→1`＝slot1 拒绝；
/// `code 11→139(0x8b)`＝逸出。
pub const CODE_TABLE_11B: [u8; 11] = [0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 139];

/// 方向码全集（四正向＋四对角；R346①）。
pub const DIRECTION_CODES: [u32; 8] = [1, 2, 4, 5, 6, 8, 9, 10];

/// 跳表 8 项 `@0x6f344320`（slot0/slot1 两值；R346①）。
pub const JUMP_TABLE_ITEMS: usize = 8;
/// 跳表 slot0＝滚动臂 VA。
pub const JUMP_SLOT_SCROLL: u32 = drive_va::SCROLL_ARM;
/// 跳表 slot1＝拒绝臂 VA。
pub const JUMP_SLOT_REJECT: u32 = drive_va::REJECT_ARM;

/// dir→cursor_id 全表（R346⑤勘定 ev59e-b 伪码歧义；跳表 `@0x6f34285c`
/// 10 项 dir−1 索引）。
pub const DIR_CURSOR_ID: [(u32, u32); 8] = [
    (1, 0xc),
    (2, 0xd),
    (4, 0xa),
    (5, 0xe),
    (6, 0x10),
    (8, 0xb),
    (9, 0xf),
    (10, 0x11),
];

/// cursor 跳表臂字节（8 臂 `mov esi,imm32`＋`jmp 0x6f342810`；尾臂 0x11
/// 直落 `8b cf`；摘要 S1 逐臂字节钉）。
pub const CURSOR_ARM_BYTES: [(u32, [u8; 7]); 8] = [
    (0x6f34_27da, [0xbe, 0x0c, 0x00, 0x00, 0x00, 0xeb, 0x2f]),
    (0x6f34_27e1, [0xbe, 0x0d, 0x00, 0x00, 0x00, 0xeb, 0x28]),
    (0x6f34_27e8, [0xbe, 0x0a, 0x00, 0x00, 0x00, 0xeb, 0x21]),
    (0x6f34_27ef, [0xbe, 0x0b, 0x00, 0x00, 0x00, 0xeb, 0x1a]),
    (0x6f34_27f6, [0xbe, 0x0e, 0x00, 0x00, 0x00, 0xeb, 0x13]),
    (0x6f34_27fd, [0xbe, 0x0f, 0x00, 0x00, 0x00, 0xeb, 0x0c]),
    (0x6f34_2804, [0xbe, 0x10, 0x00, 0x00, 0x00, 0xeb, 0x05]),
    (0x6f34_280b, [0xbe, 0x11, 0x00, 0x00, 0x00, 0x8b, 0xcf]),
];

/// `FUN_6f3469c0` 双常量字节钉（±1.0f 位型；R346⑥）。
pub const SIGN_NEG_BITS_1F: u32 = 0xbf80_0000;
pub const SIGN_POS_BITS_1F: u32 = 0x3f80_0000;
/// 双常量在 `FUN_6f3469c0` 体内的偏移（字节钉 @+7/@+18；R346⑥）。
pub const SIGN_NEG_AT: usize = 7;
pub const SIGN_POS_AT: usize = 18;

/// 双速度基常量＝3000.0f（`[0x6f951ea8]`/`[0x6f951eac]` PE 直读；R346⑥）。
pub const SPEED_BASE: f32 = 3000.0;
/// 3000.0f 位型（IEEE754 单精度＝0x453b8000）。
pub const SPEED_BASE_BITS: u32 = 0x453b_8000;

/// dir bit→(轴域, axis) 位分解表（R339②/R346④；摘要 S2 业务名注记）：
/// bit0→Y up 槽(axis=1)／bit1→Y down 槽(axis=0)／bit2→X left 槽(axis=0)／
/// bit3→X right 槽(axis=1)。
pub const BIT_AXIS_MAP: [(u32, AxisDomain, u32); 4] = [
    (1, AxisDomain::Y, 1),
    (2, AxisDomain::Y, 0),
    (4, AxisDomain::X, 0),
    (8, AxisDomain::X, 1),
];

// ===== MovementModifier 面（R346⑥；摘要 S4） =====

/// MovementModifier 创建/取消承载常量（`FUN_6f03e6e0` 内 `Ordinal_401`
/// 工厂＋vt/RTTI 面.face）。
pub mod modifier {
    /// 工厂尺寸 `0x10`（`Ordinal_401(0x10, 0x6f9529d8, 0xc7)`）。
    pub const SIZE_0X10: u32 = 0x10;
    /// 工厂第二参 `0x6f9529d8`（`Ordinal_401(0x10, ·, 0xc7)`；RTTI 语义
    /// 名沿留——**非 VT−4 COL**：`VT−4` 读数=`0x6fa6c67c`（零桥直读钉
    /// [`RTTI_COL_6FA6C67C`]）。
    pub const FACTORY_ARG2_6F9529D8: u32 = 0x6f95_29d8;
    /// RTTI 完整对象定位器（`VT−4` PE 直读；零桥探针链走查锚）。
    pub const RTTI_COL_6FA6C67C: u32 = 0x6fa6_c67c;
    /// RTTI 类型描述符（`COL+0xc` PE 直读；`+8`=类名 cstr）。
    pub const RTTI_TD_6FB7AEB0: u32 = 0x6fb7_aeb0;
    /// vtable `0x6f9529b8`（RTTI 直证）。
    pub const VT_6F9529B8: u32 = 0x6f95_29b8;
    /// 工厂第三参 tag `0xc7`。
    pub const FACTORY_TAG: u32 = 0xc7;
    /// RTTI 类名。
    pub const RTTI_NAME: &str = ".?AVMovementModifier@@";
    /// vtable 前 6 槽（R346⑥）。
    pub const VT_SLOTS_6: [u32; 6] = [
        0x6f03_1fb0,
        0x6f03_b980,
        0x6f04_3e10,
        0x6f04_3d80,
        0x6f04_3e40,
        0x6f04_3e60,
    ];
    /// 初值 `[+4]=0`。
    pub const INIT_FIELD_4: i32 = 0;
    /// 初值 `[+8]=-1`。
    pub const INIT_FIELD_8: i32 = -1;
    /// 初值 `[+0xc]=-1`。
    pub const INIT_FIELD_C: i32 = -1;
    /// `FUN_6f03e6e0` 第五参 `DAT_6fbb81d4`（运行期源；宿主读数承载，
    /// 施加级 [`super::edge_pan`] band 同址）。
    pub const APPLY_ARG5_DAT: u32 = 0x6fbb_81d4;
    /// 取消体 `FUN_6f0467f0` 第二参同源。
    pub const CANCEL_ARG2_DAT: u32 = 0x6fbb_81d4;
}

// ===== 分派协议（FUN_6f343dd0 caseD_1；R346①） =====

/// 方向码分派结局（`FUN_6f343dd0` caseD_1 带；R346①）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchOutcome {
    /// 模态门 `[cam+0x2c]!=0`→分派体首站 `return 0`（R346①）。
    ModalGate,
    /// slot0＝滚动臂 `0x6f343e54`（码表值 0；code∈{1,2,4,5,6,8,9,10}）。
    ScrollArm,
    /// slot1＝拒绝臂 `0x6f343f66`（`return 0`；码表值 1＝code 3/7；越界码
    /// `dec edi; cmp edi,9; ja` 同落此臂——code 0 或 code>10）。
    Reject,
    /// 码表值 `0x8b` 逸出（表值事实：`CODE_TABLE_11B[10]=139`）。**控制流
    /// 并录**：`cmp edi,9; ja` 范围检查下 code 11（edi=10）落 ja→拒绝臂，
    /// idx10 为控制流不可达条目——两面张力沿留登记归取证窗（本模型控制
    /// 流优先，`dispatch_event` 不产出此变体）。
    Escape,
    /// `code>=0x21`＝分派体其余 case 臂域（键盘 0x40060064/66、滚轮
    /// 0x400500cd、旋转 0x208/0x209 等——R339②「同体余臂」；键盘臂由
    /// [`keyboard_dir`] 单独承载）。
    OtherCaseBand,
}

/// 方向码分派（`FUN_6f343dd0` caseD_1 机械转录；R346①）。
///
/// `cam_paused`＝`[cam+0x2c]` 模态旗读数（!=0→`return 0`）。码表 11B 含
/// `idx10=0x8b` 表值事实，而 `cmp edi,9; ja` 范围检查下 code 11（edi=10）
/// 控制流落拒绝臂＝两面并录（控制流优先，见 [`DispatchOutcome::Escape`]).
pub fn dispatch_event(code: u32, cam_paused: bool) -> DispatchOutcome {
    if cam_paused {
        return DispatchOutcome::ModalGate;
    }
    if code >= 0x21 {
        return DispatchOutcome::OtherCaseBand;
    }
    // dec edi; cmp edi,9; ja 0x6f343f66（拒绝臂）——code 0 或 code>10。
    let idx = code.wrapping_sub(1);
    if idx > 9 {
        return DispatchOutcome::Reject;
    }
    match CODE_TABLE_11B[idx as usize] {
        0 => DispatchOutcome::ScrollArm,
        1 => DispatchOutcome::Reject,
        0x8b => DispatchOutcome::Escape,
        v => unreachable!("码表值域 {{0,1,139}} PE 钉（摘要 S6），意外值 {v}"),
    }
}

// ===== 滚动臂六门链（R346②；摘要 S7 字节钉） =====

/// 滚动臂六门读数（各臂宿主读数显式承载；`active==0` 停滚直落不经门——
/// R339②「active==0 停滚直落调用」）。`Default`＝六门全关（全阻断基态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScrollGates {
    /// 门1 `FUN_6f3436b0()==0`（`[cam+0x464]` 句柄门；true=返 0）。
    pub handle_gate_zero: bool,
    /// 门2 `[cam+0x30]==0`（mousescrolldisable 旗 @0x6f343e6d；true=未禁用）。
    pub mousescroll_enabled: bool,
    /// 门3 `[CGameUI+0x1ac]!=0`（在局旗 @0x6f343e76）。
    pub in_game: bool,
    /// 门4 当前模式 vt+0x18 返==0（R346②「local_8==0」）。
    pub mode_gate_zero: bool,
    /// 门5 `[[CGameUI+0x24c]+0xa0]==0`（非框选 @0x6f343e92）。
    pub not_box_select: bool,
    /// 门6 `FUN_6f374ae0()==0`（非拖拽 @0x6f343eaf）。
    pub not_dragging: bool,
}

/// 六门链判别（全过后才施加；R346② 门序转录）。
pub fn scroll_arm_gates_pass(g: &ScrollGates) -> bool {
    g.handle_gate_zero
        && g.mousescroll_enabled
        && g.in_game
        && g.mode_gate_zero
        && g.not_box_select
        && g.not_dragging
}

// ===== 键盘臂（R346③；摘要 S8） =====

/// 键盘方向键消息（R339②：0x40060064 按下／0x40060066 释放）。
pub const KEY_MSG_DOWN: u32 = 0x4006_0064;
/// 键盘方向键释放消息。
pub const KEY_MSG_UP: u32 = 0x4006_0066;

/// 键值→dir 位映射（R346③：`0x204→4`／`0x205→1`／`0x206→8`／`0x207→2`）。
pub const KEY_DIR_MAP: [(u32, u32); 4] = [(0x204, 4), (0x205, 1), (0x206, 8), (0x207, 2)];

/// 键值→push 站 VA（R346③ 四站站址）。
pub const KEY_STATIONS: [(u32, u32); 4] = [
    (0x204, drive_va::KEY_ST_204),
    (0x207, drive_va::KEY_ST_207),
    (0x206, drive_va::KEY_ST_206),
    (0x205, drive_va::KEY_ST_205),
];

/// 键值→dir（不在四键集→None）。
pub fn keyboard_dir(key: u32) -> Option<u32> {
    KEY_DIR_MAP.iter().find(|(k, _)| *k == key).map(|(_, d)| *d)
}

// ===== 双轴驱动（FUN_6f347970/FUN_6f343290；R346⑥） =====

/// 轴域（Y=`FUN_6f347970` 槽基 0x45c；X=`FUN_6f343290` 槽基 0x454）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxisDomain {
    /// Y 轴（上下分量）。
    Y,
    /// X 轴（左右分量）。
    X,
}

/// 双轴句柄槽镜像（`[cam+0x45c/0x460]`/`[cam+0x454/0x458]`；句柄=
/// MovementModifier 实例引用，产品承载为非零标记位）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AxisDrive {
    /// Y 轴双槽（axis 0/1）。
    pub y_handles: [u32; 2],
    /// X 轴双槽（axis 0/1）。
    pub x_handles: [u32; 2],
}

/// 单轴驱动步结果（`FUN_6f347970`/`FUN_6f343290` 体级机械转录）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AxisStep {
    /// 槽偏移（`[cam+slot_off]`；Y=`0x45c+axis*4`／X=`0x454+axis*4`）。
    pub slot_off: u32,
    /// 施加速度 `v=sign×3000.0f×speed`（active 步）。
    pub v: f32,
    /// θ（Y=axis 直代／X=axis−bias；R346⑥现文转录，数值语义沿留 ⑨b）。
    pub theta: f32,
    /// 轴位移分量（Y=`sinθ·v`／X=`cosθ·v`；引擎原语
    /// [`drive_va::FN_SIN`]/[`drive_va::FN_COS`]，E-0323 勘正在档）。
    pub delta: f32,
    /// 步前槽句柄是否非零（active==0 步：注册表查有→真移除）。
    pub had_handle: bool,
    /// 动作。
    pub action: AxisAction,
}

/// 单轴步动作（R346⑥ 双支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxisAction {
    /// active!=0：`FUN_6f03e6e0([cam+0x1a4], &X, &Y, &out, DAT_6fbb81d4)`
    /// 创建 MovementModifier→句柄写回槽。
    ApplyModifier,
    /// active==0：`FUN_6f0467f0(句柄, DAT_6fbb81d4)`（FUN_6f037350 注册表
    /// 查→FUN_6f10c980 移除；句柄零＝查无空转）＋清槽 0。
    CancelAndClear,
}

impl AxisDrive {
    /// Y 轴驱动步（`FUN_6f347970`；θ=axis 直代——R346⑨b 数值语义沿留，
    /// `sign`＝`FUN_6f3469c0(axis)` 返值显式输入承载）。
    pub fn y_drive(&mut self, axis: u32, active: bool, sign: f32, speed: f32) -> AxisStep {
        self.step(AxisDomain::Y, axis, active, sign, speed, 0.0)
    }

    /// X 轴驱动步（`FUN_6f343290`；θ=axis−bias——`bias`＝`[0x6fb696f8]`
    /// 运行期读数显式输入；写方沿留 R346⑨c）。
    pub fn x_drive(
        &mut self,
        axis: u32,
        active: bool,
        sign: f32,
        speed: f32,
        bias: f32,
    ) -> AxisStep {
        self.step(AxisDomain::X, axis, active, sign, speed, bias)
    }

    fn step(
        &mut self,
        domain: AxisDomain,
        axis: u32,
        active: bool,
        sign: f32,
        speed: f32,
        bias: f32,
    ) -> AxisStep {
        let idx = (axis != 0) as usize;
        let base = match domain {
            AxisDomain::Y => slot::Y_BASE,
            AxisDomain::X => slot::X_BASE,
        };
        let slot_off = base + axis * 4;
        let handles = match domain {
            AxisDomain::Y => &mut self.y_handles,
            AxisDomain::X => &mut self.x_handles,
        };
        let had_handle = handles[idx] != 0;
        if active {
            // v=sign×[0x6f951ea8/0x6f951eac]×speed（双 3000.0f 直读）；
            // θ=axis（Y）/axis−bias（X）；Y=sinθ·v／X=cosθ·v（R346⑥）。
            let v = sign * SPEED_BASE * speed;
            let theta = if domain == AxisDomain::X {
                axis as f32 - bias
            } else {
                axis as f32
            };
            let delta = if domain == AxisDomain::X {
                theta.cos() * v
            } else {
                theta.sin() * v
            };
            handles[idx] = modifier::VT_6F9529B8; // 非零句柄标记承载
            AxisStep {
                slot_off,
                v,
                theta,
                delta,
                had_handle,
                action: AxisAction::ApplyModifier,
            }
        } else {
            handles[idx] = 0;
            AxisStep {
                slot_off,
                v: 0.0,
                theta: 0.0,
                delta: 0.0,
                had_handle,
                action: AxisAction::CancelAndClear,
            }
        }
    }
}

// ===== 施加体 FUN_6f342730（R339②/R346④⑤） =====

/// 光标支状态镜像（`is_mouse!=0` 时承载；R339②「is_mouse!=0 时承载边缘
/// 滚动 8 方向光标切换」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScrollCursorState {
    /// `[wf+0x1c0]` 滚动态旗。
    pub scroll_flag: bool,
    /// 延迟光标栈深度镜像（`FUN_6f369810` push／`FUN_6f3697c0` 弹）。
    pub delay_depth: u32,
    /// 当前设光标 id（`FUN_6f36d230(cursor_id,0,0)`）。
    pub cursor_id: Option<u32>,
}

/// 光标支结局（R346④ 尾段站序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorArmOutcome {
    /// active!=0：`FUN_6f36c240()`（清滚动着色）→`FUN_6f369810(1,0,0)`
    /// （延迟光标 push）→`FUN_6f36d230(cursor_id,0,0)`→`[wf+0x1c0]=1`。
    ScrollCursor { cursor_id: u32 },
    /// active==0：`[wf+0x1c0]=0`＋`FUN_6f3697c0()`（弹延迟光标）。
    StopCursor,
    /// `is_mouse==0`：光标支不承载（键盘臂）。
    NotMouse,
}

/// 施加体步全结局（位分解四臂＋光标支）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirApplyOutcome {
    /// 四方向位驱动步（位未置＝None；序＝[`BIT_AXIS_MAP`] 表序）。
    pub axes: [Option<AxisStep>; 4],
    /// 光标支结局。
    pub cursor: CursorArmOutcome,
}

/// `FUN_6f342730(dir_mask, active, speed, is_mouse)` 体级机械转录
/// （R339②/R346④⑤）。
///
/// `sign_of(axis_domain, axis)`＝`FUN_6f3469c0(axis)` 返值注入器（axis→
/// ±1.0f 对应向沿留 R346⑨b＝显式输入承载）；X 轴 `bias`＝`[0x6fb696f8]`
/// 运行期读数（R346⑨c）。
pub fn apply_direction(
    dir: u32,
    active: bool,
    speed: f32,
    is_mouse: bool,
    bias: f32,
    sign_of: impl Fn(AxisDomain, u32) -> f32,
    drive: &mut AxisDrive,
    cursor: &mut ScrollCursorState,
) -> DirApplyOutcome {
    let mut axes = [const { None }; 4];
    for (i, (bit, domain, axis)) in BIT_AXIS_MAP.iter().enumerate() {
        if dir & bit != 0 {
            let sign = sign_of(*domain, *axis);
            axes[i] = Some(match domain {
                AxisDomain::Y => drive.y_drive(*axis, active, sign, speed),
                AxisDomain::X => drive.x_drive(*axis, active, sign, speed, bias),
            });
        }
    }
    let cursor_out = if !is_mouse {
        CursorArmOutcome::NotMouse
    } else if active {
        // active!=0：dir→cursor_id 跳表（dir 3/7 汇合点无光标切换＝None）；
        // FUN_6f36c240()→FUN_6f369810(1,0,0)→FUN_6f36d230(id,0,0)→旗=1。
        if let Some(id) = dir_cursor_id(dir) {
            cursor.scroll_flag = true;
            cursor.delay_depth += 1;
            cursor.cursor_id = Some(id);
            CursorArmOutcome::ScrollCursor { cursor_id: id }
        } else {
            CursorArmOutcome::NotMouse
        }
    } else {
        cursor.scroll_flag = false;
        cursor.delay_depth = cursor.delay_depth.saturating_sub(1);
        CursorArmOutcome::StopCursor
    };
    DirApplyOutcome {
        axes,
        cursor: cursor_out,
    }
}

/// dir→cursor_id（跳表 10 项 dir−1 索引；dir 3/7→None＝汇合点无光标切换，
/// R346⑤）。
pub fn dir_cursor_id(dir: u32) -> Option<u32> {
    if dir == 0 || dir > 10 {
        return None;
    }
    DIR_CURSOR_ID
        .iter()
        .find(|(d, _)| *d == dir)
        .map(|(_, id)| *id)
}

// ===== 滚动臂宿主编排（FUN_6f343dd0 滚动臂 0x6f343e54..0x6f343ebc） =====

/// 滚动臂步（R339②/R346②）：
///
/// - `active==0`（释放/停止事件）：**不经六门**，直落施加体（停滚）；
/// - `active!=0`：六门链全过才施加（门败＝不施加）。
///
/// 门败/放行均不隐含施加结果——施加由调用方以 [`apply_direction`] 承载
/// （产品模型把宿主读数显式化）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollArmRoute {
    /// 停滚直落（active==0；不经门）。
    StopDirect,
    /// 六门全过→施加。
    Apply,
    /// 门败→不施加（R346② 门序：六门链为与门）。
    GateBlocked,
}

/// 滚动臂路由判别（active 语义＋六门链）。
pub fn scroll_arm_route(active: bool, gates: &ScrollGates) -> ScrollArmRoute {
    if !active {
        ScrollArmRoute::StopDirect
    } else if scroll_arm_gates_pass(gates) {
        ScrollArmRoute::Apply
    } else {
        ScrollArmRoute::GateBlocked
    }
}
