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

/// 0x8026x 事件键族界（零桥 imm32 全库清单在档；**带定性勘正**＝昼夜/特效/
/// 定时器/观察者事件键逐键全表，非「边缘检测读点带」——E-0213 增补①，
/// CAM-EDGE-EV R335 证伪）。
pub const EVT_FAMILY_LO: u32 = 0x80258;
pub const EVT_FAMILY_HI: u32 = 0x80272;
/// 0x8026a＝**CAgentTimer 周期键**（E-0250 增补十二③ 勘误 c 裁定采纳：
/// CGameState+0x294 内嵌 timer 周期键，非「平移 tick 事件键」；臂体=行走链
/// 泵+镜头平移施加双消费并容）。唯一 imm32 站：imm32 操作数字段 @0x6f26de6f，
/// 承载 `push 0x8026a` 指令起始 @0x6f26de6e，∈注册对 FUN_6f26de60。
pub const EVT_PAN_TICK: u32 = 0x8026a;
pub const EVT_PAN_TICK_IMM_SITE: u32 = 0x6f26_de6f;
/// CGameUI 注销键（E-0177 在库，族内锚）。
pub const EVT_CGAMEUI_UNREGISTER: u32 = 0x80259;
/// 平移 tween 时长（FUN_6f27d450：FUN_6f344750(x,y,0.5f,0,0)）。
pub const PAN_TWEEN_SECS: f32 = 0.5;

/// 平移施加级链 VA（勘正序＝E-0213 增补③ R335 体级：FUN_6f26b620 门＝
/// 在局门→使能门→施加+第二级；**未暂停门在 FUN_6f27d450 四臂 OR 门链内**，
/// 非独立第三门；全链模型=[`edge_pan`]）。暂停冻结=三门链任一断即冻结的
/// 模型级读法维持 E-0213 面四原口径（运行期未证）。
pub mod pan_gates {
    pub const FN_IN_GAME_GATE: u32 = 0x6f30_e9a0; // [基址+0x610]==1
    pub const FN_PAN_APPLY: u32 = 0x6f27_d450; // 四臂 OR 门链（未暂停门=臂二）
    pub const FN_PAN_TICK_GATE: u32 = 0x6f26_b620; // 在局门→使能门 DAT_6fbe4fd0
    pub const FN_PAN_SECOND: u32 = 0x6f27_d6e0; // 选区/跟随刷新级
    pub const DAT_ENABLE: u32 = 0x6fbe_4fd0;
    /// **0.03f 周期常量**（E-0250 增补十二③ 勘误 a 裁定采纳：CRT thunk
    /// 0x6f001e00 唯一装填，非「平移事件槽」——FUN_6f27d450/6f27d6e0 的槽读
    /// ＝周期读入累加器 DAT_6fbe4fc4/fc8）。
    pub const DAT_SLOT: u32 = 0x6fbb_82c4;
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

// ── 子模块注记：暂停-恢复编排契约模型层与 GameCamera 运行态状态机各自成文件；
//    CAM-EV 补间引擎转录（注册表/求值核/FLT_MAX 哨兵门/旋转积分面，R225）自成
//    文件；CAM-EV2 .mdx 过场相机轨迹交接面（槽协议/模式机/回调体/装载链，
//    R229）自成文件；边缘滚动施加级契约（四原语/0.03s 施加级链/速度 setter，
//    CAM-EDGE-W R341 消费 CAM-EDGE-EV R335 ⑪落码契约）自成文件；中键拖拽滚屏
//    管理器全生命周期（CDragScrollManager 五态机/反投影核/slot3 join/vt 11 槽，
//    DRAGSCROLL-W 消费 E-0340 增补二十六–二十八落码契约）自成文件；相机跟随
//    pan 直连整合（FUN_6f34dae0 门链消费→PanCameraTo 产品面直连，CAMFOLLOW-W
//    消费 e0340:564＋e0328 R583 消费注记落码契约）自成文件；native 注册
//    表、镜头域序、平移事件键与暂停命令对留根 ──
mod cam_follow;
mod camera;
mod cinematic;
mod drag_scroll;
mod edge_pan;
mod edge_pan_drive;
mod key_scroll;
// 鼠标镜头平移（边缘滚动＋中键拖拽）：render 门内（view_proj 逆矩阵反投影
// 依赖 `render::model3d` 矩阵原语）。
#[cfg(feature = "render")]
mod mouse_pan;
mod pause_hosts;
mod tween_registry;

pub use cam_follow::*;
pub use camera::*;
pub use cinematic::*;
pub use drag_scroll::*;
pub use edge_pan::*;
pub use edge_pan_drive::*;
pub use key_scroll::*;
#[cfg(feature = "render")]
pub use mouse_pan::*;
pub use pause_hosts::*;
pub use tween_registry::*;
