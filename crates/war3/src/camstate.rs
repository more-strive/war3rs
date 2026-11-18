//! 镜头与对局状态静态契约（E-0213 P2 写码刀3）。
//!
//! 证据锚：docs/evidence/e0213.md 三面（镜头消费链/暂停命令对/对局状态机）。
//! 全部为静态结构/调用形状/注册表/事件键/命令码字节面；运行期逐帧行为
//! （平移 tween 实测/暂停冻结/边界约束）沿留（档尾环境阻塞）。
//! Camera native 注册块形态 `push <sig>/mov edx,<name>/mov ecx,<fn>/call
//! 0x6f7e3710` 与 E-0172/E-0211 同构——测试侧零桥扫描自证。

// ===== 面一：JASS Camera native 注册双带（名→实现指针，band1 引擎 fn 表） =====

/// Camera native → 引擎实现（band1=FUN_6f1e9a50 注册带；band2=FUN_6f6f5d00
/// VM 名带恒派发器 0x6f70a0c0，不录指针）。注册块形态 `68 <sig>/ba <name>/
/// b9 <fn>/e8 <call 0x6f7e3710>`——测试侧全 .text 扫描自证。
///
/// 尾六行为本刀字节实证勘正（e0213.md 面①表后四行邻域解错格）：原表
/// 0x6f1dad30→"…ForceDuration" 族与 0x6f1dad60/90→"…Noise" 的映射整体错位；
/// 按 `ba` 名串对读 + Noise 两名反查（双带同构佐证）修正如上。
pub const CAMERA_NATIVES: [(&str, u32); 18] = [
    ("SetCameraBounds", 0x6f1f_4090),
    ("SetCameraPosition", 0x6f1f_4200),
    ("SetCameraQuickPosition", 0x6f1f_4250),
    ("ResetToGameCamera", 0x6f1f_3110),
    ("PanCameraTo", 0x6f1f_1950),
    ("PanCameraToTimed", 0x6f1f_19a0),
    ("PanCameraToWithZ", 0x6f1f_1a60),
    ("PanCameraToTimedWithZ", 0x6f1f_1a00),
    ("SetCameraField", 0x6f1f_4170),
    ("SetCameraTargetController", 0x6f1f_42f0),
    ("SetCameraOrientController", 0x6f1f_41b0),
    ("SetCameraRotateMode", 0x6f1f_4290),
    ("CameraSetupApply", 0x6f1d_ad30),
    ("CameraSetupApplyForceDuration", 0x6f1d_ad60),
    ("CameraSetupApplyForceDurationWithZ", 0x6f1d_ad90),
    ("CameraSetupApplyWithZ", 0x6f1d_adc0),
    ("CameraSetTargetNoise", 0x6f1d_abd0),
    ("CameraSetSourceNoise", 0x6f1d_aa90),
];

/// JASS native 注册器（E-0172/E-0211/E-0213 同构锚）。
pub const FN_NATIVE_REGISTER: u32 = 0x6f7e_3710;

// ===== 面一：镜头管理器（CGameUI+0x254）域与序 =====

/// SetCameraField 域 id 域：0..9（FUN_6f345760）。
pub const CAMERA_FIELD_COUNT: u32 = 10;

/// FUN_6f346a60 复位集（域 id 全序）：{1,7,3,4,5,2,0,6,8,9}。
pub const CAMERA_FIELD_RESET_ORDER: [u32; 10] = [1, 7, 3, 4, 5, 2, 0, 6, 8, 9];

/// CameraSetup 应用核（FUN_6f209f40）的施加 id 序：{0,1,7,6,2,3,4,5}。
pub const CAMERA_SETUP_APPLY_ORDER: [u32; 8] = [0, 1, 7, 6, 2, 3, 4, 5];

/// 角度域（SetCameraField 度旗时 ×π/180；timed 路径经 `FUN_6f3426a0` 同域化
/// 求差——{2,3,4,5} 走 `FUN_6f11fe70` 最短弧差、域 9 直接差）。
///
/// ⚠ 勘正候选（P2 摄像机刀 2026-11-16，消费在库 raw 复核：
/// `summaries/e0213-camera.txt` ⑧ 段 FUN_6f345760 全尸）：原 [2,4,5]+「域 7
/// 同形在档」系 float-case 字面量误读——Ghidra 以浮点字面量显示整型域 id
/// （`7.00649e-45`=int 5 被读作「域 7」、`4.2039e-45`=int 3 被漏读）。
/// 双路径（immediate/timed）一致定谳：角度域={2,3,4,5,9}（9 无 wrap）、
/// plain={0,1,6,7,8}。域 id→业务名对照仍=未决②沿留。
pub const CAMERA_FIELD_ANGLE_UNITS: [u32; 5] = [2, 3, 4, 5, 9];

/// 域是否角度量纲（施加时 ×π/180）。
pub fn camera_field_is_angle(field_id: u32) -> bool {
    CAMERA_FIELD_ANGLE_UNITS.contains(&field_id)
}

/// 默认镜头表常量（FUN_6f341350，ResetToGameCamera 底层）。
pub mod default_camera {
    /// 目标距离档值（`*(mgr+0x20)` 档位 + `*(mgr+0x24)*6` 选档；
    /// 0x12..0x15 档覆盖 332/335/304/311/318/325 族）。
    pub const TARGET_DISTANCE_STEPS: [f32; 4] = [1650.0, 1600.0, 1500.0, 1400.0];
    /// AoA 恒 90.0（local_68[0..5]）。
    pub const AOA: f32 = 90.0;
    /// FOV=5000.0f（field 1；位形 0x459c4000）。
    pub const FOV: f32 = 5000.0;
    /// FOV 位形（IEEE754 单精度）。
    pub const FOV_BITS: u32 = 0x459c_4000;
    /// 1200/1275/160 常量族（逐域施加参数）。
    pub const CONST_1200: f32 = 1200.0;
    pub const CONST_1275: f32 = 1275.0;
    pub const CONST_160: f32 = 160.0;
}

/// quickpos 环形缓冲（FUN_6f346210）：头 mod 容量、计数 min、元素 12B vec。
pub mod quickpos_ring {
    pub const HEAD: u32 = 0xa0;
    pub const COUNT: u32 = 0xa4;
    pub const CAPACITY: u32 = 0xac;
    pub const BASE: u32 = 0xb0;
    pub const ELEMENT_SIZE: usize = 0xc;
}

/// 管理器方法族 VA 表（体全在 e0213-e/l 摘要；消费窗对照锚）。
pub mod cam_mgr {
    pub const FN_MGR_GETTER: u32 = 0x6f34_da20; // [CGameUI+0x254] 单字段 getter（E-0184 同值）
    pub const FN_PAN_INSTANT: u32 = 0x6f34_4420; // 瞬移（速度=dist/3000.0 方向归一 tween）
    pub const FN_PAN_TIMED: u32 = 0x6f34_4750; // timed（duration<0.001 即时落）
    pub const FN_RESET: u32 = 0x6f34_4ca0;
    pub const FN_BOUNDS: u32 = 0x6f34_5420; // 四角变换+min/max 折叠 8 float
    pub const FN_POSITION: u32 = 0x6f34_6440; // 超界→监听器脏旗 [+0x3bc]+0x38c=1
    pub const FN_QUICKPOS: u32 = 0x6f34_6210;
    pub const FN_SET_FIELD: u32 = 0x6f34_5760; // (field_id,值,duration,度旗)
    /// SetCameraTargetController/SetCameraOrientController 两 native 共用
    /// （+0x44 引用计数 target/+0x48·0x4c 偏移/+0x50·0x58 x/y）。
    pub const FN_SET_TARGET_ORIENT: u32 = 0x6f34_5e70;
    pub const FN_ROTATE: u32 = 0x6f34_5c80;
    pub const FN_DEFAULT_TABLE: u32 = 0x6f34_1350; // 默认镜头表
    pub const FN_SETUP_APPLY: u32 = 0x6f20_9f40; // CameraSetup 应用核
}

// ===== 面一：平移驱动（事件键族与门链） =====

/// 0x8026x 事件键族界（零桥 imm32 全库清单在档）。
pub const EVT_FAMILY_LO: u32 = 0x80258;
pub const EVT_FAMILY_HI: u32 = 0x80272;
/// 平移 tick 事件键（唯一 imm32 站：imm32 操作数字段 @0x6f26de6f，
/// 承载 `push 0x8026a` 指令起始 @0x6f26de6e，∈注册对 FUN_6f26de60）。
pub const EVT_PAN_TICK: u32 = 0x8026a;
pub const EVT_PAN_TICK_IMM_SITE: u32 = 0x6f26_de6f;
/// CGameUI 注销键（E-0177 在库，族内锚）。
pub const EVT_CGAMEUI_UNREGISTER: u32 = 0x80259;
/// 平移 tween 时长（FUN_6f27d450：FUN_6f344750(x,y,0.5f,0,0)）。
pub const PAN_TWEEN_SECS: f32 = 0.5;

/// 平移门链序（FUN_6f30e9a0 在局门 → FUN_6f27d450 未暂停门 →
/// FUN_6f26b620 使能门；暂停冻结=三门链任一断即冻结）。
pub mod pan_gates {
    pub const FN_IN_GAME_GATE: u32 = 0x6f30_e9a0; // [基址+0x610]==1
    pub const FN_PAN_APPLY: u32 = 0x6f27_d450; // [gs+0x20]==0 未暂停门
    pub const FN_PAN_TICK_GATE: u32 = 0x6f26_b620; // DAT_6fbe4fd0 使能门
    pub const FN_PAN_SECOND: u32 = 0x6f27_d6e0; // 第二平移/跟随级
    pub const DAT_ENABLE: u32 = 0x6fbe_4fd0;
    pub const DAT_SLOT: u32 = 0x6fbb_82c4; // 平移事件槽（float 原子读）
}

// ===== 面二：暂停-恢复命令对 =====

/// CNetCommandPause/Unpause 命令码（FUN_6f3a53b0 汇编定案；对象+8 dword）。
pub const CMD_PAUSE: u32 = 0x0a_0001;
pub const CMD_UNPAUSE: u32 = 0x0a_0002;

/// 命令构造形状（FUN_6f27ed20/FUN_6f3011a0 同构）：
/// `{+0 vtable, +4=0, +8=param|0xa0000, +0xc=0, +0x10=2, +0x14 byte=状态,
///   +0x15=0}`；状态字节 1=暂停 / 2=恢复（FUN_6f3a53b0 栈构）。
pub const PAUSE_STATE_PAUSE: u8 = 1;
pub const PAUSE_STATE_RESUME: u8 = 2;

/// 发送门 FUN_6f30f1b0 判定：本人槽门 ∧ 终局拒发（`2 < 结果`）∧
/// 0x3ff(1024) 字节预算。
pub fn send_gate_blocks(result: u32) -> bool {
    result > 2
}

/// 发送门字节预算。
pub const SEND_BUDGET_BYTES: u32 = 0x3ff;

/// 暂停命令对 vtable（RTTI COL 链+Ghidra 直名双证）。
pub mod pause_vtables {
    pub const PAUSE: u32 = 0x6f97_5468;
    pub const UNPAUSE: u32 = 0x6f98_6d40;
    pub const FN_CTOR_PAUSE: u32 = 0x6f27_ed20;
    pub const FN_CTOR_UNPAUSE: u32 = 0x6f30_11a0;
    pub const FN_SEND_PAUSE: u32 = 0x6f27_df60;
    pub const FN_SEND_UNPAUSE: u32 = 0x6f34_96b0;
    /// UI 切换钮（`CMP [this+0x170],0` 翻转：0→Pause 支 / 非 0→Unpause 支）。
    pub const FN_UI_TOGGLE: u32 = 0x6f3a_53b0;
}

// ===== 面三：对局状态机（玩家表/结果域/状态魔数） =====

/// 玩家表元素 stride（TLS 槽 getter 链 → `[+0x10]+8` 基址）。
pub const PLAYER_STRIDE: u32 = 0x304;

/// 玩家元素域偏移（e0213.md 面三定案）。
pub mod player_field {
    /// +0x278：对局结果枚举（GAME_RESULT 域）。
    pub const RESULT: u32 = 0x278;
    /// +0x28c：聊天/消息旗标（门+写 +0x1f4 长度≤0x81、memcpy +0x1f6）。
    pub const CHAT_FLAG: u32 = 0x28c;
    /// +0x280：离场 netId（OnPostPlayerLeave 写）。
    pub const LEAVE_NET_ID: u32 = 0x280;
    /// +0x2dc：离场域 A（OnPostPlayerLeave 写 0xff）。
    pub const LEAVE_A: u32 = 0x2dc;
    /// +0x2dd：退场域（FUN_6f30d910：结果 5∥6 → 0xff）。
    pub const LEAVE_B: u32 = 0x2dd;
}

/// 状态对象域偏移。
pub mod state_field {
    /// +0x2288：状态 tag（拆除写 "NONE"）。
    pub const TAG: u32 = 0x2288;
    /// +0x610：在对局模式（`==1` 判在局——全体消费门）。
    pub const IN_GAME: u32 = 0x610;
    /// +0x22bc：对局暂停旗标（FUN_6f30eb20 异或翻转）。
    pub const PAUSE_FLAG: u32 = 0x22bc;
    /// +0x22c4：LANGID（偏好键族写入）。
    pub const LANG_ID: u32 = 0x22c4;
}

/// 状态 tag 魔数。
pub const STATE_TAG_NONE: u32 = 0x4e4f_4e45; // "NONE"（拆除态）
pub const STATE_TAG_POOL: u32 = 0x4c4f_4f50; // "POOL"
/// FUN_6f30e910：`!=POOL ∧ !=NONE` → 对局活。
pub fn state_tag_alive(tag: u32) -> bool {
    tag != STATE_TAG_NONE && tag != STATE_TAG_POOL
}

/// GAME_RESULT 域判别族（各消费体定案的判别式，语义名按形状注记；
/// 枚举值→业务名对照未证沿留——e0213.md 未决①）。
pub mod result {
    /// FUN_6f30e950：`>3` 判 game-over。
    pub fn is_game_over(v: u32) -> bool {
        v > 3
    }
    /// FUN_6f30f1b0：`2<v` 拒发（终局后禁发命令）。
    pub fn blocks_send(v: u32) -> bool {
        v > 2
    }
    /// FUN_6f30d910：`==5 ∨ ==6` 退场域（+0x2dd=0xff）。
    pub fn is_leave(v: u32) -> bool {
        v == 5 || v == 6
    }
    /// FUN_6f30e890：`<3` → return +0x28c（早局/未定）。
    pub fn is_early(v: u32) -> bool {
        v < 3
    }
    /// FUN_6f30e8e0：`!=0` 判已分胜负。
    pub fn is_decided(v: u32) -> bool {
        v != 0
    }
    /// FUN_6f1c9bb0：槽结果清位写 0xffffffff。
    pub const CLEARED: u32 = 0xffff_ffff;
    /// FUN_6f302160：记录复位写 1。
    pub const RESET: u32 = 1;
}

/// 聊天缓冲上限（+0x1f4 长度 ≤0x81、缓冲 +0x1f6）。
pub const CHAT_LEN_MAX: u32 = 0x81;

// ===== 面二增补（刀19，2026-11-13）：暂停-恢复编排契约模型层 =====
//
// 纯消费转录（零新取证）：宿主站直调/字段写/虚调/门链均按
// evidence/summaries/e0213-pause.txt ⑤「Pause/Unpause 13 宿主全体」与
// ⑦「发送包装 FUN_6f351d50/会话暂停对 FUN_6f284b10·c60/发送尾站 FUN_6f30f1b0」
// 伪码语序照录；E-0213 面二档文为导览。业务触发源/分支极性的业务名语义=沿留
// （e0213.md 未决），本层只录形状不猜语义。
//
// 体距：Esc 四站/恢复四站/切换钮=摘要 procedure_info 精确值；
// 会话带两站与中枢=扫描窗上限（body_bytes 为窗非精确体距，测试按窗核对）。
// `calls` 全集为测试侧机械核对基准（体内 E8 rel32 目标 ⊇ 伪码直调全集）。

/// 字段写站基址。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteBase {
    /// FUN_6f34f3a0 返回的 CGameUI 基址。
    CGameUI,
    /// 宿主 this。
    This,
    /// 前序调用返回对象（语境见 shape 注记）。
    RetObj,
    /// 全局 DAT（值=VA）。
    Dat(u32),
}

/// 编排宿主站（形状级；分支结构线性化进 `shape`，非 CFG 重建）。
#[derive(Clone, Copy, Debug)]
pub struct HostModel {
    pub name: &'static str,
    pub va: u32,
    /// procedure_info 体距（无登记者=扫描窗上限 0x300）。
    pub body_bytes: u32,
    /// 伪码直调全集（语序；含门内/分支内）。
    pub calls: &'static [u32],
    /// 发送核（暂停=FUN_6f27df60/恢复=FUN_6f3496b0；切换钮=0 双支）。
    pub send_core: u32,
    /// 常量字段写序（指针存留 shape 注记）。
    pub writes: &'static [(WriteBase, u16, u32)],
    /// this 域对象虚调（宿主偏移, vt 槽）。
    pub vcalls: &'static [(u16, u16)],
    /// 返回对象虚调（vt 槽）。
    pub vcalls_ret: &'static [u16],
    /// 伪码分支形状注记（门极性/支结构）。
    pub shape: &'static str,
}

/// EscMenu 域四暂停入口（e0213 面二宿主带；业务触发源=未决）。
pub const PAUSE_HOSTS: [HostModel; 4] = [
    HostModel {
        name: "EscPauseA",
        va: 0x6f38_ba80,
        body_bytes: 248,
        calls: &[
            0x6f0b_73b0,
            0x6f39_8520,
            0x6f39_1700,
            0x6f30_e910,
            0x6f30_e9a0,
            0x6f34_f3a0,
            0x6f33_bc20,
            0x6f27_df60,
            0x6f30_eb20,
            0x6f33_b500,
            0x6f3a_92f0,
        ],
        send_core: pause_vtables::FN_SEND_PAUSE,
        writes: &[(WriteBase::CGameUI, 0x25c, 1)],
        vcalls: &[(0x10, 0xd4), (0xc, 0xd4)],
        vcalls_ret: &[],
        shape: "DAT_6fbba0d0 门→0b73b0(4)→398520→391700→tag 门 6f30e910()==0→支1\
            〔vcall[this+0x10]+0xd4→6f30e9a0()==0→getter+媒体停 6f33bc20+发 6f27df60\
            +CGameUI+0x25c=1｜else 6f30eb20 旗标翻转〕；else〔6f33b500→6f3a92f0\
            →vcall[this+0xc]+0xd4〕",
    },
    HostModel {
        name: "EscPauseB",
        va: 0x6f38_bbf0,
        body_bytes: 302,
        calls: &[
            0x6f34_f3a0,
            0x6f0c_a020,
            0x6f36_9810,
            0x6f36_d230,
            0x6f30_e9a0,
            0x6f30_e910,
            0x6f33_bc20,
            0x6f27_df60,
            0x6f33_b500,
            0x6f30_e3c0,
            0x6f30_eb20,
            0x6f39_1920,
        ],
        send_core: pause_vtables::FN_SEND_PAUSE,
        writes: &[(WriteBase::CGameUI, 0x25c, 1), (WriteBase::This, 0x24, 1)],
        vcalls: &[],
        vcalls_ret: &[0xd4],
        shape: "getter→6f0ca020(1) 非 0→vcall[ret]+0xd4→[CGameUI+0x3bc]!=0 门→6f369810(1,0,0)\
            +6f36d230(0,0,0)→6f30e9a0()==0:〔6f30e910()==0→6f33bc20+发 6f27df60\
            +CGameUI+0x25c=1｜else 6f33b500〕｜else(6f30e9a0()!=0): 6f30e3c0()==0\
            →6f30eb20+this+0x24=1→尾 6f391920(1)",
    },
    HostModel {
        name: "EscPauseC",
        va: 0x6f38_bd50,
        body_bytes: 432,
        calls: &[
            0x6f34_f3a0,
            0x6f0b_73b0,
            0x6f39_1700,
            0x6f39_3530,
            0x6f36_9810,
            0x6f36_d230,
            0x6f09_09c0,
            0x6f0b_d8a0,
            0x6f30_e910,
            0x6f33_bc20,
            0x6f27_df60,
            0x6f30_e9a0,
            0x6f33_b500,
            0x6f34_f230,
            0x6f02_6190,
            0x6f3a_bde0,
        ],
        send_core: pause_vtables::FN_SEND_PAUSE,
        writes: &[
            (WriteBase::CGameUI, 0x25c, 1),
            (WriteBase::Dat(0x6fbe_4238), 0x3c4, 0),
        ],
        vcalls: &[(0xc, 0x08), (0xc, 0xd0), (0xc, 0xd4)],
        vcalls_ret: &[],
        shape: "getter→DAT_6fbba0d0 门→391700→393530(0)→369810/36d230→[this+0xc]==0 门\
            〔6f0909c0 帧建存 this+0xc（ret 指针存）→6f0bd8a0(4,CGameUI+0xb4,4,0,\
            0x3d83126f,1)→vcall[this+0xc]+0x08(0x1a00cb,0x1a00cb)→vcall[this+0xc]+0xd0〕\
            →tag 门 6f30e910()==0→6f33bc20+发 6f27df60→6f30e9a0()==0→CGameUI+0x25c=1\
            ｜else 6f33b500→6f34f230(0,1)→DAT_6fbe4238==0 惰性 6f026190（ret 指针存）\
            →[DAT_6fbe4238+0x3c4]=0→6f3abde0→vcall[this+0xc]+0xd4",
    },
    HostModel {
        name: "EscPauseD",
        va: 0x6f38_bf00,
        body_bytes: 275,
        calls: &[
            0x6f0b_73b0,
            0x6f39_8520,
            0x6f34_da20,
            0x6f34_6a60,
            0x6f39_1700,
            0x6f36_9810,
            0x6f36_d230,
            0x6f30_e910,
            0x6f27_df60,
            0x6f30_e9a0,
            0x6f34_ebd0,
        ],
        send_core: pause_vtables::FN_SEND_PAUSE,
        writes: &[(WriteBase::CGameUI, 0x25c, 1)],
        vcalls: &[(0xc, 0xd4)],
        vcalls_ret: &[],
        shape: "DAT_6fbba0d0 门→398520→[this+0xc] 非 0 且 byte[obj+0x2c]&3→vcall+0xd4\
            →6f34da20→6f346a60(1)→391700→369810/36d230→tag 门 6f30e910()==0\
            →发 6f27df60→6f30e9a0()==0→CGameUI+0x25c=1→6f34ebd0(0,0,1)（无媒体停调用）",
    },
];

/// 会话带玩家离场暂停路两站（raw j；`FUN_6f30f9a0(*this+0x10)` 门序）。
pub const SESSION_LEAVE_HOSTS: [HostModel; 2] = [
    HostModel {
        name: "SessLeavePauseA",
        va: 0x6f28_4b10,
        body_bytes: 0x300, // 扫描窗（体距未登记）
        calls: &[
            0x6f30_f9a0,
            0x6f2e_e6b0,
            0x6f34_f3a0,
            0x6f35_51a0,
            0x6f0e_2df0,
            0x6f30_e910,
            0x6f27_ed20,
            0x6f27_df60,
            0x6f1c_3330,
            0x6f30_de80,
            0x6f24_2830,
        ],
        send_core: pause_vtables::FN_SEND_PAUSE,
        writes: &[(WriteBase::RetObj, 0x270, 2)],
        vcalls: &[],
        vcalls_ret: &[0x18],
        shape: "6f30f9a0([this+0x10])→[+0x10]==0 门→6f2ee6b0 会话复位（E-0177 锚）→getter\
            →6f3551a0→vcall[ret]+0x18(1)→DAT_6fbe4238!=0 门→6f0e2df0()==0\
            →tag 门 6f30e910()==0→6f27ed20(1)+发 6f27df60→逐玩家 i<0xc: r=6f1c3330(i)\
            →[r+0x268]==0∧[r+0x270]==1→6f30de80()=='\\0'→6f242830+[r+0x270]=2",
    },
    HostModel {
        name: "SessLeavePauseB",
        va: 0x6f28_4c60,
        body_bytes: 0x300, // 扫描窗
        calls: &[
            0x6f30_f9a0,
            0x6f2e_e6b0,
            0x6f34_f3a0,
            0x6f35_51a0,
            0x6f1c_a740,
            0x6f0e_2df0,
            0x6f30_e910,
            0x6f27_ed20,
            0x6f27_df60,
            0x6f1c_3330,
            0x6f30_de80,
            0x6f24_2830,
        ],
        send_core: pause_vtables::FN_SEND_PAUSE,
        writes: &[(WriteBase::RetObj, 0x270, 2)],
        vcalls: &[],
        vcalls_ret: &[0x18],
        shape: "同 SessLeavePauseA 序，前置 6f1ca740；发送支门序一致\
            （6f0e2df0()==0→6f30e910()==0→6f27ed20(1)+发 6f27df60）",
    },
];

/// 恢复四入口（EscMenu 域对称站；媒体恢复族+恢复核）。
pub const RESUME_HOSTS: [HostModel; 4] = [
    HostModel {
        name: "ResumeA",
        va: 0x6f39_07a0,
        body_bytes: 232,
        calls: &[
            0x6f0b_74c0,
            0x6f39_8520,
            0x6f39_2180,
            0x6f30_e910,
            0x6f30_e9a0,
            0x6f34_96b0,
            0x6f30_e3c0,
            0x6f30_eb20,
        ],
        send_core: pause_vtables::FN_SEND_UNPAUSE,
        writes: &[],
        vcalls: &[(0xc, 0xd0), (0x10, 0xd0)],
        vcalls_ret: &[],
        shape: "DAT_6fbba0d0 门→0b74c0(4)→398520→6f392180 媒体恢复→tag 门 6f30e910()!=0\
            →vcall[this+0xc]+0xd0 ret｜vcall[this+0x10]+0xd0→6f30e9a0()==0\
            →6f30e910()==0→发 6f3496b0｜else 6f30e3c0()!=0→6f30eb20",
    },
    HostModel {
        name: "ResumeB",
        va: 0x6f39_0910,
        body_bytes: 329,
        calls: &[
            0x6f0b_74c0,
            0x6f34_f3a0,
            0x6f36_97c0,
            0x6f36_c240,
            0x6f0c_a020,
            0x6f39_1920,
            0x6f30_e9a0,
            0x6f30_e910,
            0x6f34_96b0,
            0x6f30_e3c0,
            0x6f30_eb20,
            0x6f34_f8b0,
            0x6f34_f820,
        ],
        send_core: pause_vtables::FN_SEND_UNPAUSE,
        writes: &[
            (WriteBase::RetObj, 0x1c4, 1),
            (WriteBase::This, 0x24, 0),
            (WriteBase::RetObj, 0x24, 0),
        ],
        vcalls: &[],
        vcalls_ret: &[0xd0, 0xd4, 0x64],
        shape: "getter→[CGameUI+0x3bc]!=0 门→6f3697c0+6f36c240+[r+0x1c4]=1→6f0ca020(1) 非 0\
            →[CGameUI+0x1ac]==0?vcall[ret]+0xd0:vcall[ret]+0xd4→6f391920(0)\
            →6f30e9a0()==0→6f30e910()==0→发 6f3496b0｜else 6f30e3c0()!=0∧[this+0x24]!=0\
            →6f30eb20+[this+0x24]=0→6f34f8b0/6f34f820 尾站〔[r+0x24]=0+vcall[ret]+0x64 ×2〕",
    },
    HostModel {
        name: "ResumeC",
        va: 0x6f39_0a80,
        body_bytes: 175,
        calls: &[
            0x6f0b_74c0,
            0x6f39_8520,
            0x6f36_97c0,
            0x6f39_2180,
            0x6f30_e910,
            0x6f34_96b0,
        ],
        send_core: pause_vtables::FN_SEND_UNPAUSE,
        writes: &[],
        vcalls: &[(0xc, 0xd0)],
        vcalls_ret: &[],
        shape: "DAT_6fbba0d0 门→vcall[this+0xc]+0xd0→398520→6f3697c0→398520→6f392180\
            →tag 门 6f30e910()==0→发 6f3496b0",
    },
    HostModel {
        name: "ResumeD",
        va: 0x6f39_0b30,
        body_bytes: 189,
        calls: &[
            0x6f0b_74c0,
            0x6f39_8520,
            0x6f36_97c0,
            0x6f39_2180,
            0x6f34_ebd0,
            0x6f30_e910,
            0x6f34_96b0,
        ],
        send_core: pause_vtables::FN_SEND_UNPAUSE,
        writes: &[],
        vcalls: &[(0xc, 0xd0)],
        vcalls_ret: &[],
        shape: "DAT_6fbba0d0 门→398520→[this+0xc]!=0 门→vcall[this+0xc]+0xd0→6f3697c0\
            →6f392180→6f34ebd0(1,0,0)→tag 门 6f30e910()==0→发 6f3496b0",
    },
];

/// 编排中枢 FUN_6f351d50（this=CGameUI，param=命令对象；+0x10=暂停旗读）。
pub const HUB: HostModel = HostModel {
    name: "PauseHub",
    va: 0x6f35_1d50,
    body_bytes: 0x300, // 扫描窗
    calls: &[
        0x6f34_2ef0,
        0x6f36_2120,
        0x6f36_c240,
        0x6f36_d230,
        0x6f30_e910,
        0x6f30_e9a0,
        0x6f27_ed20,
        0x6f27_df60,
        0x6f30_11a0,
        0x6f34_96b0,
        0x6f30_e3c0,
        0x6f30_eb20,
        0x6f35_5620,
        0x6f39_c920,
    ],
    send_core: 0, // 双支（暂停 6f27df60/恢复 6f3496b0 皆构造后直调）
    writes: &[(WriteBase::RetObj, 0x1c0, 0), (WriteBase::RetObj, 0x1c4, 1)],
    vcalls: &[],
    vcalls_ret: &[],
    shape: "[CGameUI+0x254]!=0 门→6f342ef0→r=[CGameUI+0x3bc]→param+0x10==0（暂停支）\
        〔r!=0→6f362120+6f36c240+[r+0x1c0]=0+6f36d230(0,0,0)〕｜else（恢复支）\
        〔r!=0→6f36c240+[r+0x1c4]=1〕→tag 门 6f30e910()==0→6f30e9a0()==0:\
        〔暂停支 6f27ed20(1)+6f27df60｜恢复支 [CGameUI+0x25c]==0∧[+0x260]==0 双零门\
        →6f3011a0(2)+6f3496b0〕｜else（非对局）:〔暂停支 6f30e3c0()==0→6f30eb20｜\
        恢复支 双零门→6f355620()!=0∧6f39c920()!=0→ret 1；6f30e3c0()!=0→6f30eb20〕",
};

/// UI 切换钮（+0x170 翻转状态机；vtable 双引用站）。
pub const TOGGLE: HostModel = HostModel {
    name: "UiToggle",
    va: 0x6f3a_53b0,
    body_bytes: 197,
    calls: &[pause_vtables::FN_SEND_PAUSE, pause_vtables::FN_SEND_UNPAUSE],
    send_core: 0, // 双支
    writes: &[],
    vcalls: &[(0x190, 0x10c)],
    vcalls_ret: &[],
    shape: "[this+0x170]==0→6f27df60（Pause 支）｜else→6f3496b0（Unpause 支）\
        →尾 vcall[[this+0x190]]+0x10c(0)（面板禁用；0x190=帧指针域）",
};

/// 全部编排站遍历（暂停四+会话带二+恢复四+中枢+切换钮）。
pub fn pause_family_hosts() -> impl Iterator<Item = &'static HostModel> {
    PAUSE_HOSTS
        .iter()
        .chain(SESSION_LEAVE_HOSTS.iter())
        .chain(RESUME_HOSTS.iter())
        .chain(std::iter::once(&HUB))
        .chain(std::iter::once(&TOGGLE))
}

/// 暂停编排域常量（伪码读/写站偏移照录；业务名未证不猜）。
pub mod pause_flags {
    /// CGameUI+0x25c：暂停发送支写 1（四暂停入口）。
    pub const CGAMEUI_PAUSE_SENT: u16 = 0x25c;
    /// CGameUI+0x260：中枢恢复支双零门之二（与 0x25c 成对）。
    pub const CGAMEUI_HUB_RESUME_GATE_B: u16 = 0x260;
    /// CGameUI+0x1ac：ResumeB 显隐分支读。
    pub const CGAMEUI_PANEL_VIS: u16 = 0x1ac;
    /// minimap 对象旗（+0x1c0 暂停支写 0 / +0x1c4 恢复支写 1；+0x3bc=对象指针域）。
    pub const CGAMEUI_MINIMAP_PAUSE: u16 = 0x1c0;
    pub const CGAMEUI_MINIMAP_RESUME: u16 = 0x1c4;
    pub const CGAMEUI_LISTENER_OBJ: u16 = 0x3bc;
    /// EscPauseC 帧建绑定键（6f0bd8a0 imm 0x3d83126f；宿主域 CGameUI+0xb4）。
    pub const ESC_PANEL_BIND_KEY: u32 = 0x3d83_126f;
    /// 会话带逐玩家记录域（+0x268==0 ∧ +0x270==1 → 写 2；扫描 0..0xc 槽）。
    pub const PLAYER_RECORD_A: u16 = 0x268;
    pub const PLAYER_RECORD_B: u16 = 0x270;
    pub const PLAYER_RECORD_DONE: u32 = 2;
    pub const SLOT_SCAN_COUNT: u32 = 0xc;
    /// 切换钮域（+0x170 翻转 / +0x190 帧指针 / vt+0x10c 禁用槽）。
    pub const TOGGLE_STATE: u16 = 0x170;
    pub const TOGGLE_FRAME_PTR: u16 = 0x190;
    pub const TOGGLE_DISABLE_VT: u16 = 0x10c;
    /// 面板小旗（EscPauseB 写 1 ↔ ResumeB 清 0；this 域）。
    pub const PANEL_FLAG: u16 = 0x24;
}

/// 切换钮支选择（+0x170==0→暂停支发送核；非 0→恢复支发送核）。
pub fn toggle_branch(panel_state: u32) -> u32 {
    if panel_state == 0 {
        pause_vtables::FN_SEND_PAUSE
    } else {
        pause_vtables::FN_SEND_UNPAUSE
    }
}

/// 引擎暂停旗标翻转形（FUN_6f30eb20：`+0x22bc = (+0x22bc==0)`；读取=FUN_6f30e3c0）。
pub fn pause_flag_flip(cur: u32) -> u32 {
    (cur == 0) as u32
}

/// 媒体停族（暂停入口直调）↔ 媒体恢复族（恢复入口直调）——档文对称定性为族级；
/// 逐名一对一映射未证（不猜）。
pub const MEDIA_STOP_FAMILY: [u32; 2] = [0x6f33_bc20, 0x6f33_b500];
pub const MEDIA_RESUME_FAMILY: [u32; 2] = [0x6f39_2180, 0x6f36_97c0];
/// FUN_6f391920 偏好应用实参对（EscPauseB=1 / ResumeB=0；伪码实参）。
pub const AUDIO_PREF_ARG_PAUSE: u32 = 1;
pub const AUDIO_PREF_ARG_RESUME: u32 = 0;

/// 发送门 FUN_6f30f1b0 原始门形（raw j 伪码语序转录）：
/// 进入追加路径 = (发送槽==[状态+0x610]) ∧ (2 < [槽*0x304+0x278]) ∧ (vt+0x24 查询量!=0)；
/// 预算窗（0x3ff 溢出处理/0x400 内落写）与 E-0210 事实④同构。
///
/// ⚠ 勘误候选（归刀3/归属窗复核）：e0213 面二「2<x（已终局→拒发）」标注与 raw
/// 控制流方向相反——raw 为三条件全真才进追加（E-0210「turn 门 >2」同向）。
/// `+0x278` 值域业务语义=未决沿留；本函数只转录形状不改判语。
pub fn send_gate_proceeds(slot_match: bool, record: u32, queried_nonempty: bool) -> bool {
    slot_match && record > 2 && queried_nonempty
}

// ===== P2 摄像机刀（2026-11-16）：GameCamera 运行态状态机 =====
//
// 证据锚（零新 REA job，全部消费在库 raw：`evidence/summaries/e0213-camera.txt`
// ⑤⑧ 段函数体全尸 + docs/evidence/e0235.md 刀5/刀10 + E-0189）：
// - FUN_6f344420（pan 瞬移）/FUN_6f344750（pan timed）：常速线性运动——
//   速度基 3000.0 单位/s（duration=dist/3000）、timed 版 duration<0.001 或
//   dist<0.001 即时落位（vec z=0）、with_z 差向量 z motion（+0x1e0 挂点、
//   +0x1cc=1）；
// - FUN_6f345760（域施加）：见 [`CAMERA_FIELD_ANGLE_UNITS`] 勘正注；越界域
//   =default 臂静默 no-op；FUN_6f341600(field,duration,rate) 建线性域 tween；
// - FUN_6f341350（默认表）：gear(+0x20)+sub(+0x24)×6 两段选档——field 0/2
//   ← {304,311,318,325,332,335}（gear<6 选 gear 档、≥6 归 0 档）、field 5
//   ← {1650,1600,1500,1400,332,335}（idx=gear+sub×6，<0x12 取 90.0）角度化、
//   field 1=5000.0、field 3=0x3f9c61ab、field 4/6=0、fields 8/9=
//   FUN_6f02a2f0(gear)（体未取→显式供给；域 9 度旗 1）；
// - FUN_6f346210（quickpos 环：头+1 mod 容量、计数 min、12B vec、+0x9c=0）；
// - FUN_6f345420（边界折叠：minY@+0x4cc/minX@+0x4d0/maxY@+0x4d4/maxX@+0x4d8
//   +8 float 角点存储；四角变换 FUN_6f347ae0 体未取→**已变换角点注入**）；
// - FUN_6f344ca0（reset：复位域序→清 target/旗标→gear/sub 清零→默认表）。
//
// **Pending（未证不实现，结构化注记）**：
// - pan tick 目标映射 FUN_6f666d50 **已体级（E-0254 事实D）已消费**=
//   [`ManagerTargetCache`]（管理器目标点缓存读出/刷新原语域语义）；输入面
//   保持显式 {x,y} 载荷（game_input 未决① 同口径）；
// - 边缘滚动输入读点（0x6f265xxx-0x6f267xxx 激发带逐体未取——E-0213
//   未决①）——不实现光标边缘检测；
// - 边界钳制施加 FUN_6f347210 体未取——只落折叠存储面；
// - 视图矩阵组装（位置/域值→eye/at）未取——render 侧只接通道（E-0235
//   CAMS 键轨动画面走 render/model3d）；
// - 域 id 业务名（未决②）、齿轮写方（滚轮缩放路径未取）、旋转模式推进体
//   （FUN_6f345c80 当前值读点 FUN_6f3431c0/343150 与 DAT_6fbb81d4 值未取）；
// - motion 对象逐帧消费体未取——advance 按建参运动学（常速线性、终点=
//   构造钉死）直推；运行期逐帧行为沿留（档尾环境阻塞）。
//
// FUN_6f346ff0/FUN_6f347330（pan/set_position/reset 前置族）体未取：按
// 调用点形状承载为「清平移运动」（新 motion 替换旧）；FUN_6f342890 读点
// 未取：z motion 起点按「当前 z」承载（差向量形状+native WithZ 参数序）。

/// 域线性 tween（FUN_6f341600 建参 `(field, duration, delta/duration)`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldTween {
    pub from: f32,
    pub delta: f32,
    pub elapsed: f32,
    pub duration: f32,
}

// ===== 管理器目标点缓存（FUN_6f666d50，E-0254 事实D 消费·刀4 C4） =====

/// 管理器域读面（FUN_6f666d50 的四个虚调/直调依赖抽象——测试注入域源；
/// 引擎侧=管理器〔CGameUI+0x254〕vt 槽族）。
pub trait ManagerDomainRead {
    /// 基点读出（FUN_6f03b720(&out)——out[0]=x/out[1]=y）。
    fn base_point(&mut self, out: &mut [f32; 2]);
    /// 宽度读出（vt+0xb8()→vt+0x1c(&w)）。
    fn width(&mut self, out: &mut f32);
    /// 目标重查（vt+0xe4(&xy, 0xffffffff, &flag, flag)——**返 z**；
    /// flag 入参=force、出参=重查旗）。
    fn requery_target(&mut self, xy: &mut [f32; 2], flag: &mut u32) -> f32;
    /// 可玩域判定（FUN_6f631570(x,y)!=0——以**基点**坐标判定）。
    fn playable(&mut self, x: f32, y: f32) -> bool;
    /// 状态块读出（vt+0x1b8(&block, &x)——9 dword）。
    fn state_block(&mut self, block: &mut [u32; 9], x: f32);
}

/// 管理器目标点缓存（FUN_6f666d50 直译——域语义模型）。
///
/// 缓存域（管理器 +0xa0..+0xad）：旗标/+0xa1..+0xa4 目标 xyzw/+0xa5..+0xad
/// 状态块。刷新序（体级，raw `out-20261117042742-e0251_b-pantick-readers`）：
/// 基点→w 读出→疑变门（`0.01 <= |cache.x−x| ∨ 0.01 <= |cache.y−y|`）∧
/// w 变门（`0.001 <= |w−cache.w|`）→ force∨疑变：重查（z=返值；bit1=重查旗；
/// bit5=可玩域）→ 疑变∨w 变：状态块→回写缓存→出 (x,y,z) 12B。
pub struct ManagerTargetCache {
    flags: u32,
    target: [f32; 4],
    state_block: [u32; 9],
}

impl ManagerTargetCache {
    /// bit1=重查旗（vt+0xe4 出参）。
    pub const FLAG_REQUERY: u32 = 0x2;
    /// bit5=可玩域（FUN_6f631570 判定）。
    pub const FLAG_PLAYABLE: u32 = 0x20;

    /// 全零初值（管理器 ctor 清零带口径）。
    pub fn new() -> Self {
        ManagerTargetCache {
            flags: 0,
            target: [0.0; 4],
            state_block: [0; 9],
        }
    }

    /// 旗标读面。
    pub fn flags(&self) -> u32 {
        self.flags
    }

    /// 缓存目标读面（x/y/z/w）。
    pub fn target(&self) -> [f32; 4] {
        self.target
    }

    /// 状态块读面。
    pub fn state_block(&self) -> &[u32; 9] {
        &self.state_block
    }

    /// 读出/刷新（FUN_6f666d50 体级直译；返回目标 (x,y,z) 三元组）。
    pub fn refresh<D: ManagerDomainRead>(&mut self, d: &mut D, force: bool) -> [f32; 3] {
        let mut base = [0.0f32; 2];
        d.base_point(&mut base);
        let mut xy = base;
        // z：缓存值（重查支被返值覆写）。
        let mut z = self.target[2];
        let mut w = 0.0f32;
        d.width(&mut w);
        let w_changed = 0.001 <= (w - self.target[3]).abs();
        let suspect =
            0.01 <= (self.target[0] - base[0]).abs() || 0.01 <= (self.target[1] - base[1]).abs();
        if force || suspect {
            let mut flag = force as u32;
            z = d.requery_target(&mut xy, &mut flag);
            self.flags = if flag == 0 {
                self.flags & !Self::FLAG_REQUERY
            } else {
                self.flags | Self::FLAG_REQUERY
            };
            // 可玩域以基点坐标判定（体级：FUN_6f631570(local_24, local_20)）。
            self.flags = if d.playable(base[0], base[1]) {
                self.flags | Self::FLAG_PLAYABLE
            } else {
                self.flags & !Self::FLAG_PLAYABLE
            };
            if !suspect && !w_changed {
                // force-only 且 w 未变：跳状态块（LAB_6f666ea6→ee2 支）。
                self.target = [xy[0], xy[1], z, w];
                return [xy[0], xy[1], z];
            }
        } else if !w_changed {
            // 双门皆静（LAB_6f666ea6→ee2 支）：跳状态块，仍回写缓存（尾段
            // 统一写回口径——缓存 x/y 取基点新值、z 取缓存、w 取新值）。
            self.target = [xy[0], xy[1], z, w];
            return [xy[0], xy[1], z];
        }
        // 疑变∨w 变：状态块刷新（vt+0x1b8）。
        let mut block = [0u32; 9];
        d.state_block(&mut block, xy[0]);
        self.state_block = block;
        self.target = [xy[0], xy[1], z, w];
        [xy[0], xy[1], z]
    }
}

impl Default for ManagerTargetCache {
    fn default() -> Self {
        Self::new()
    }
}

/// 平移常速运动（FUN_6f03e6e0 建参 `(velocity, duration)`→挂 +0x464）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanMotion {
    pub velocity: [f32; 2],
    pub target: [f32; 2],
    pub elapsed: f32,
    pub duration: f32,
}

/// z 向常速运动（FUN_6f03af40 差向量建参→挂 +0x1e0）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZMotion {
    pub from: f32,
    pub target: f32,
    pub elapsed: f32,
    pub duration: f32,
}

/// quickpos 环（FUN_6f346210；容量初值未证→构造显式供给）。
#[derive(Debug, Clone, PartialEq)]
pub struct QuickposRing {
    pub capacity: u32,
    /// +0xa0 头（写后位置）。
    pub head: u32,
    /// +0xa4 计数（min 封顶）。
    pub count: u32,
    /// +0xb0 起元素（12B vec）。
    pub entries: Vec<[f32; 3]>,
    /// +0x9c 写 0（作用未证，照录）。
    pub flag_9c: bool,
}

/// 边界折叠态（FUN_6f345420 存储面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraBounds {
    /// +0x4cc。
    pub min_y: f32,
    /// +0x4d0。
    pub min_x: f32,
    /// +0x4d4。
    pub max_y: f32,
    /// +0x4d8。
    pub max_x: f32,
    /// +0x550..+0x56c 已变换角点原序（钳制施加未证——只存储）。
    pub corners: [[f32; 2]; 4],
}

/// 平移结果（raw 双体分支形状）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PanOutcome {
    /// 常速运动建起（duration=建参；速度=3000 单位/s〔FUN_6f344420〕或
    /// dist/duration〔FUN_6f344750〕——由 duration 值承载）。
    Motion {
        duration_ms_per_s: f32,
        with_z: bool,
    },
    /// 即时落位（dist<0.001 或 timed duration<0.001；vec z=0）。
    Settled,
}

/// 域施加结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldOutcome {
    /// 即时写（FUN_6f03afb0/FUN_6f045720）。
    Set,
    /// 线性 tween 建起（FUN_6f341600）。
    Tween,
    /// 越界域（raw default 臂 return——静默 no-op）。
    NoOp,
}

/// 默认表选档越界（idx=gear+sub×6 ≥0x18：raw 为栈越界读——模型结构化拒绝，
/// 不模拟 UB）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefaultTableIndexError(pub u32);

/// 镜头状态机（CGameUI+0x254 管理器运行态模型）。
///
/// 构造=显式供给初值（管理器 ctor 未取证——零默认参数：位置/gear/环容量
/// 全部调用方给，不按常见 RTS 行为猜）。
#[derive(Debug, Clone, PartialEq)]
pub struct GameCamera {
    /// FUN_6f03b630 落位点（vec；即时落位支写 z=0）。
    pub position: [f32; 3],
    /// 域 0..9 引擎值（角度域=度旗转换后的量纲；业务名未决②）。
    pub fields: [f32; 10],
    field_tweens: [Option<FieldTween>; 10],
    pan_motion: Option<PanMotion>,
    z_motion: Option<ZMotion>,
    /// +0x1cc（写点=建 z motion 时 1 / reset 0；其余清点未证）。
    pub z_tween_flag: bool,
    /// +0x20（默认表主选档；写方未证→显式供给）。
    pub gear: u32,
    /// +0x24（×6 权重副选档；写方未证→显式供给）。
    pub sub_gear: u32,
    /// +0x44 引用计数 target（FUN_6f345e70 建拆；单位解析 FUN_6f1d1550
    /// 未建模——实体域 id 显式承载）。
    pub target_controller: Option<u32>,
    quickpos: Option<QuickposRing>,
    /// 折叠存储面（钳制施加未证）。
    pub bounds: Option<CameraBounds>,
}

impl GameCamera {
    /// 构造（零默认：初值全显式；域表清零+无 tween）。
    pub fn new(
        position: [f32; 3],
        gear: u32,
        sub_gear: u32,
        quickpos_capacity: Option<u32>,
    ) -> Self {
        Self {
            position,
            fields: [0.0; 10],
            field_tweens: [None; 10],
            pan_motion: None,
            z_motion: None,
            z_tween_flag: false,
            gear,
            sub_gear,
            target_controller: None,
            quickpos: quickpos_capacity.map(|capacity| QuickposRing {
                capacity,
                head: 0,
                count: 0,
                entries: vec![[0.0; 3]; capacity as usize],
                flag_9c: true,
            }),
            bounds: None,
        }
    }

    /// 平移瞬移（FUN_6f344420(x,y,z,with_z)）：清 target/运动→dist≥0.001
    /// 建 3000 单位/s 常速运动（with_z 附 z motion），否则即时落位。
    pub fn pan_instant(&mut self, x: f32, y: f32, z: f32, with_z: bool) -> PanOutcome {
        self.target_controller = None;
        self.clear_pan_motions();
        let dx = x - self.position[0];
        let dy = y - self.position[1];
        let dist = (dx * dx + dy * dy).sqrt();
        if 0.001 <= dist.abs() {
            let duration = dist / 3000.0;
            let inv = 1.0 / duration;
            if with_z {
                self.z_motion = Some(ZMotion {
                    from: self.position[2],
                    target: z,
                    elapsed: 0.0,
                    duration,
                });
                self.z_tween_flag = true;
            }
            self.pan_motion = Some(PanMotion {
                velocity: [dx * inv, dy * inv],
                target: [x, y],
                elapsed: 0.0,
                duration,
            });
            PanOutcome::Motion {
                duration_ms_per_s: duration,
                with_z,
            }
        } else {
            // raw 即时落位 vec={x,y,0}（FUN_6f341a70 构造 z=0 分量）。
            self.position = [x, y, 0.0];
            PanOutcome::Settled
        }
    }

    /// 平移 timed（FUN_6f344750(x,y,duration,z,with_z)）：清 target
    /// （+0x44 引用计数拆+0x50/+0x58 清零）→duration<0.001 或 dist<0.001
    /// 即时落位（z 支不施加——raw 提前 return）；否则常速运动+可选 z motion。
    pub fn pan_timed(&mut self, x: f32, y: f32, duration: f32, z: f32, with_z: bool) -> PanOutcome {
        self.target_controller = None;
        self.clear_pan_motions();
        if duration.abs() < 0.001 {
            self.position = [x, y, 0.0];
            return PanOutcome::Settled;
        }
        let dx = x - self.position[0];
        let dy = y - self.position[1];
        let dist = (dx * dx + dy * dy).sqrt();
        if dist.abs() < 0.001 {
            self.position = [x, y, 0.0];
            return PanOutcome::Settled;
        }
        let inv = 1.0 / duration;
        if with_z {
            self.z_motion = Some(ZMotion {
                from: self.position[2],
                target: z,
                elapsed: 0.0,
                duration,
            });
            self.z_tween_flag = true;
        }
        self.pan_motion = Some(PanMotion {
            velocity: [dx * inv, dy * inv],
            target: [x, y],
            elapsed: 0.0,
            duration,
        });
        PanOutcome::Motion {
            duration_ms_per_s: duration,
            with_z,
        }
    }

    /// 位置直写（FUN_6f346440(x,y)）：清 target→落位 vec {x,y,0}→位移量超
    /// 阈值时监听器脏旗（`[CGameUI+0x3bc]+0x38c=1`；阈值=DAT_6fbb8288 值
    /// 未证→显式供给）。边界钳制 FUN_6f347210 未证——不施加（Pending）。
    /// 返回值=true 即脏旗写 1。
    pub fn set_position(&mut self, x: f32, y: f32, displacement_threshold: f32) -> bool {
        self.target_controller = None;
        self.clear_pan_motions();
        let (ox, oy) = (self.position[0], self.position[1]);
        self.position = [x, y, 0.0];
        let disp = ((x - ox) * (x - ox) + (y - oy) * (y - oy)).sqrt();
        displacement_threshold < disp
    }

    /// 域施加（FUN_6f345760(field,value,duration,degrees)）：越界=no-op；
    /// duration<0.001=即时（先清该域 tween=FUN_6f346ae0，角度域度旗×π/180）；
    /// 否则建线性 tween（差=同域化 target−cur；{2,3,4,5} 最短弧、9 直接差
    /// ——wrap 归一化算法体 FUN_6f11fe70 未取，模型取 ±π 规范承载）。
    pub fn set_field(
        &mut self,
        field: u32,
        value: f32,
        duration: f32,
        degrees: bool,
    ) -> FieldOutcome {
        if field >= CAMERA_FIELD_COUNT {
            return FieldOutcome::NoOp;
        }
        let f = field as usize;
        if duration.abs() < 0.001 {
            self.field_tweens[f] = None;
            self.fields[f] = if camera_field_is_angle(field) && degrees {
                (value * std::f32::consts::PI) / 180.0
            } else {
                value
            };
            return FieldOutcome::Set;
        }
        let cur = self.fields[f];
        let target = if camera_field_is_angle(field) && degrees {
            (value * std::f32::consts::PI) / 180.0
        } else {
            value
        };
        let delta = if camera_field_is_angle(field) {
            if field == 9 {
                target - cur // raw：域 9 直接差（无 FUN_6f11fe70 wrap）
            } else {
                wrap_pi(target - cur) // FUN_6f11fe70 最短弧差（算法体未取）
            }
        } else {
            target - cur
        };
        self.field_tweens[f] = Some(FieldTween {
            from: cur,
            delta,
            elapsed: 0.0,
            duration,
        });
        FieldOutcome::Tween
    }

    /// 域 tween 快照（审计面）。
    pub fn field_tween(&self, field: u32) -> Option<FieldTween> {
        self.field_tweens.get(field as usize).copied().flatten()
    }

    /// 默认镜头表（FUN_6f341350(duration,reset_first) 施加序 0..9——域 7
    /// 不施加（raw 无 7 调用）；`f89`=FUN_6f02a2f0(gear) 查表值〔体未取→
    /// 显式供给 (field8, field9)〕）。
    pub fn apply_default_table(
        &mut self,
        duration: f32,
        f89: [f32; 2],
    ) -> Result<(), DefaultTableIndexError> {
        const FIELD0_STEPS: [f32; 6] = [304.0, 311.0, 318.0, 325.0, 332.0, 335.0];
        const FIELD5_STEPS: [f32; 6] = [1650.0, 1600.0, 1500.0, 1400.0, 332.0, 335.0];
        const AOA_90: f32 = 90.0;
        let gear = self.gear;
        // idx0=gear<6 ? gear : 0（`-(gear<6)&gear`）；field 0/2 共源。
        let idx0 = if gear < 6 { gear } else { 0 };
        let v0 = FIELD0_STEPS[idx0.min(5) as usize];
        // fVar2=tbl[idx2]，idx2=gear+sub×6；<0x12 → tbl[0]=90.0；≥0x18 栈越界
        // 读（raw UB）——模型结构化拒绝。
        let idx2 = gear.wrapping_add(self.sub_gear.wrapping_mul(6));
        let fvar2 = if idx2 < 0x12 {
            AOA_90
        } else if idx2 < 0x18 {
            FIELD5_STEPS[(idx2 - 0x12) as usize]
        } else {
            return Err(DefaultTableIndexError(idx2));
        };
        self.set_field(0, v0, duration, false);
        self.set_field(1, f32::from_bits(default_camera::FOV_BITS), duration, false);
        self.set_field(2, (v0 * std::f32::consts::PI) / 180.0, duration, false);
        self.set_field(3, f32::from_bits(0x3f9c_61ab), duration, false);
        self.set_field(4, 0.0, duration, false);
        self.set_field(5, (fvar2 * std::f32::consts::PI) / 180.0, duration, false);
        self.set_field(6, 0.0, duration, false);
        self.set_field(8, f89[0], duration, false);
        self.set_field(9, f89[1], duration, true); // raw：域 9 度旗 1
        Ok(())
    }

    /// 复位（FUN_6f344ca0(duration)，ResetToGameCamera 底层）：复位域集
    /// （FUN_6f346a60(1)——先清运动族〔FUN_6f346ff0 形状〕+逐域清 tween，
    /// 序=[`CAMERA_FIELD_RESET_ORDER`]）→清 target/旗标（+0x5c/+0x1e4/
    /// +0x31c/+0x1cc）→FUN_6f347330(0) 清平移→gear/sub 清零→默认表。
    /// position 不动（raw 读回写回净零——FUN_6f342890 读点未取注记）。
    pub fn reset(&mut self, duration: f32, f89: [f32; 2]) -> Result<(), DefaultTableIndexError> {
        self.clear_pan_motions();
        for f in CAMERA_FIELD_RESET_ORDER {
            self.field_tweens[f as usize] = None;
        }
        self.target_controller = None;
        self.z_tween_flag = false;
        self.gear = 0;
        self.sub_gear = 0;
        self.apply_default_table(duration, f89)
    }

    /// quickpos 环推入（FUN_6f346210(x,y)）：头+1 mod 容量、计数 min 封顶、
    /// 12B vec 写头位、+0x9c=0。容量未初始化（构造 None）=结构化拒绝。
    pub fn push_quickpos(&mut self, x: f32, y: f32) -> Result<(), &'static str> {
        let ring = self
            .quickpos
            .as_mut()
            .ok_or("quickpos 容量未初始化（环 ctor 未取证——构造显式供给）")?;
        ring.head = (ring.head + 1) % ring.capacity;
        ring.count = (ring.count + 1).min(ring.capacity);
        ring.entries[ring.head as usize] = [x, y, 0.0];
        ring.flag_9c = false;
        Ok(())
    }

    /// quickpos 快照（FUN_6f209f40 瞬移支读 +0xa4/+0xa8 两 float 作目标——
    /// 与环 count 域 +0xa4 重叠存疑不猜，快照只投影已证域）。
    pub fn quickpos(&self) -> Option<&QuickposRing> {
        self.quickpos.as_ref()
    }

    /// 边界折叠（FUN_6f345420：**已变换**角点注入——四角变换 FUN_6f347ae0
    /// 体未取→调用方供给变换后角点；折叠=点 0 起逐点 min/max）。
    pub fn set_bounds(&mut self, transformed_corners: [[f32; 2]; 4]) {
        let (mut min_y, mut min_x, mut max_y, mut max_x) = (
            transformed_corners[0][1],
            transformed_corners[0][0],
            transformed_corners[0][1],
            transformed_corners[0][0],
        );
        for c in &transformed_corners[1..] {
            if c[1] <= min_y {
                min_y = c[1];
            }
            if c[0] <= min_x {
                min_x = c[0];
            }
            if max_y <= c[1] {
                max_y = c[1];
            }
            if max_x <= c[0] {
                max_x = c[0];
            }
        }
        self.bounds = Some(CameraBounds {
            min_y,
            min_x,
            max_y,
            max_x,
            corners: transformed_corners,
        });
    }

    /// 状态推进（时间源=调用方显式 dt 秒——帧时钟纪律；dt≤0 幂等 no-op）。
    /// motion 对象逐帧消费体未取——按建参运动学直推：常速线性、elapsed≥
    /// duration 封顶落终点（终点=建参构造钉死）。
    pub fn advance(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        if let Some(m) = &mut self.pan_motion {
            m.elapsed += dt;
            if m.elapsed >= m.duration {
                self.position[0] = m.target[0];
                self.position[1] = m.target[1];
                self.pan_motion = None;
            } else {
                self.position[0] += m.velocity[0] * dt;
                self.position[1] += m.velocity[1] * dt;
            }
        }
        if let Some(z) = &mut self.z_motion {
            z.elapsed += dt;
            if z.elapsed >= z.duration {
                self.position[2] = z.target;
                self.z_motion = None;
            } else {
                self.position[2] = z.from + (z.target - z.from) * (z.elapsed / z.duration);
            }
        }
        for f in 0..10 {
            if let Some(t) = &mut self.field_tweens[f] {
                t.elapsed += dt;
                if t.elapsed >= t.duration {
                    self.fields[f] = t.from + t.delta;
                    self.field_tweens[f] = None;
                } else {
                    self.fields[f] = t.from + t.delta * (t.elapsed / t.duration);
                }
            }
        }
    }

    /// 平移运动快照（审计面）。
    pub fn pan_motion(&self) -> Option<PanMotion> {
        self.pan_motion
    }

    /// z 运动快照（审计面）。
    pub fn z_motion(&self) -> Option<ZMotion> {
        self.z_motion
    }

    /// FUN_6f347330(0)/FUN_6f346ff0 前置族承载：清平移/z 运动（体未取，
    /// 按调用点形状「新 motion 替换旧」承载）。
    fn clear_pan_motions(&mut self) {
        self.pan_motion = None;
        self.z_motion = None;
    }
}

/// 角度差 ±π 规范（FUN_6f11fe70 最短弧差——算法体未取，形状承载）。
fn wrap_pi(d: f32) -> f32 {
    let tau = 2.0 * std::f32::consts::PI;
    let mut r = d % tau;
    if r > std::f32::consts::PI {
        r -= tau;
    } else if r < -std::f32::consts::PI {
        r += tau;
    }
    r
}

/// 旋转模式形状（FUN_6f345c80(x,y,z,rate,duration)：目标点存 +0x488/
/// +0x490，当前值（FUN_6f3431c0/343150 读点未取→显式供给）差向量
/// cur−input 存 +0x494/+0x49c/+0x4a0/+0x4a8；推进体未取——只落形状，
/// 角度随时间变化 Pending）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RotateShape {
    pub target_point: [f32; 3],
    /// +0x494 族：cur_a − target（FUN_6f3431c0 侧）。
    pub delta_a: [f32; 3],
    /// +0x4a0 族：cur_b − target（FUN_6f343150 侧）。
    pub delta_b: [f32; 3],
}

/// 旋转模式写入（差向量照录 raw 符号向 cur−input）。
pub fn rotate_mode_shape(target: [f32; 3], cur_a: [f32; 3], cur_b: [f32; 3]) -> RotateShape {
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    RotateShape {
        target_point: target,
        delta_a: sub(cur_a, target),
        delta_b: sub(cur_b, target),
    }
}

/// 旋转 tween 门（FUN_6f345c80 尾段：`DAT_6fbb81d4 < duration` → motion
/// tween，否则即时 FUN_6f03afb0；DAT 值未证→`floor` 显式供给）。
pub fn rotate_tween_takes_motion(duration: f32, floor: f32) -> bool {
    floor < duration
}

/// 渲染通道投影（呈现层只读面——视图矩阵组装未证：eye/at 推导 Pending，
/// 通道携带已证域值与位置）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraRenderFace {
    pub position: [f32; 3],
    pub fields: [f32; 10],
    pub gear: u32,
    pub sub_gear: u32,
    /// 平移运动在场（帧组装审计位）。
    pub pan_active: bool,
    pub bounds: Option<CameraBounds>,
}

impl GameCamera {
    /// 渲染通道快照（每帧可调；零副作用）。
    pub fn render_face(&self) -> CameraRenderFace {
        CameraRenderFace {
            position: self.position,
            fields: self.fields,
            gear: self.gear,
            sub_gear: self.sub_gear,
            pan_active: self.pan_motion.is_some(),
            bounds: self.bounds,
        }
    }
}
