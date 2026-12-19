//! 对局鼠标/键路由分档（E-0335 Q3 鼠标路由全链 × E-0244 事实③ 消费；纯核
//! 模型——虚分派与宿主读数显式承载，零伪造调用）。
//!
//! # 证据链（全部在库）
//!
//! - **路由器=CLayerInputObserver 槽3=FUN_6f09b490**（E-0244 事实②③；零代码
//!   caller，唯一数据引用 0x6f95a6b8=本表 slot3）。按 `[事件+8]` 分档：
//!   `0x40040064/65`（键）、`0x400500c9..cd`（鼠标五码，跳表 0x6f09b790 五项
//!   →0x6f09b545/565/59c/5b8/5d4）、`0x40060064..68`（ESC 族）。
//! - **总门=[0x6fb662e8]**：键族臂用位 1（`&1`）、鼠标族臂（c8/c9/cb/cc/cd）
//!   用位 2（`&2`）；**ca（mousemove）臂顶层无门**、0x40040064/65 键臂与
//!   0x40060068 臂无总门（raw 体 FUN_6f09b490 逐句转录，E-0162 raw 复用件）。
//! - **三级输入目标优先序＝捕获[0x6fbb9d80]＞活动控件[0x6fbb9d90]＞接管者
//!   [0x6fbb9d8c]**（E-0335 口径；四个鼠标 helper FUN_6f09bc10/bc80/bbd0/bd40
//!   raw 体逐字同构：9d80 非零取之，否则默认 9d8c、9d90≠0 覆盖）。**E-0244
//!   事实③「80→8c→90」为嵌套 if 误读（勘误候选，归 E-0244 归属窗）**；
//!   `glue::mousehit::TargetChain` 序同波及（glue 菜单线本窗不碰，只登记）。
//! - **c9 臂**＝FUN_6f09bcc0：主 `call [vt+0x3c]`＋次 `[vt+0x94]/[vt+0x98]`
//!   （[事件+0x18]==0 门——E-0335 文本级；+0x94/+0x98=槽37/38，E-0101③
//!   槽域同址）；**c8 臂**＝FUN_6f09bb60：守卫 `(e+0x18 & ~e+0x14)==0`→
//!   接管激活支（9d90==0 ∧ e+0x18≠0 ∧ 9d8c≠0 → call [9d8c vt+0x1c](1)）→
//!   目标 `call [vt+0x38]`（slot14）；**ca 臂**＝FUN_6f09bc10：整事件 12
//!   dword 镜像 0x6fb6630c..338＋坐标缓存写（e+0x24 8 字节→9e04/08、
//!   9e0c=0x43f9ffdf 常量——E-0262 事实⑥ 拾取缓存同源）→`call [vt+0x40]`；
//!   cb/cc/cd→`[vt+0x44/0x48/0x4c]`。
//! - **键臂**：0x40040064→FUN_6f0cf660（屏整备）→目标 DAT_6fbb9d88→
//!   FUN_6f0996a0 广播（[vt+0xb4] 自身→子链 this[7]（+0x1c 首链头）→
//!   *(child+8) 先序递归）；0x40040065→目标 9d88→`[vt+0x10]`（slot4 fire）。
//!   ESC 族主臂（0x40060064）＝当前对象查找 FUN_6f099b70（9d7c＞9d98＞
//!   9d94＞9d88 嵌套同形）→槽50 查询 `[vt+0xc8]` 命中→`[vt+0x54]`（slot21）；
//!   槽49 `[vt+0xc4]`/模态 FUN_6f0576f0/接管者 FUN_6f09bd80/0x203 Tab 臂
//!   FUN_6f09bdb0〔焦点步进体＝E-0325 增补九勘正候选①，旧「双击」标签勘正〕→
//!   尾=键码查找 FUN_6f099b30(e+0x10)→`[vt+0x54]`；65 臂→
//!   `[vt+0x58]`、66→`[vt+0x5c]`、67→`[vt+0x50]`、68→`[vt+0x60]`。
//!
//! # 边界（未证不实现）
//!
//! - c9 次臂 [vt+0x94]/[vt+0x98] 与 c8 激活支**位形层已落**（menu 台账 R518
//!   [`bitform`] 子模：静态锚 e0244b-menu-ev3-static §S3/§S4＋验收 emu §E2/§E3
//!   九组合）且**指令表转录层已落**（menu 台账 R519 [`instr_table`] 子模：
//!   §S3/S4 逐体指令表站级转录——文本层本节门形注记承 E-0335 文本级原样
//!   保留）。
//! - [0x6fbb9d8c] 常驻输入目标的注册时机未证（E-0335 沿留）——目标读数全为
//!   调用方显式输入，本面不建模注册。
//! - 广播臂子链=调用方链域显式供给（首链头/next 域在帧对象上，构建写方
//!   未证——E-0244 hitwalk 同族边界）。

// ─────────────────────────
// 锚常量
// ─────────────────────────

/// c8/c9 臂位形层（E-0244 勘误节 L200「已取证未消费」位形对拍消费·menu 台账
/// R518）：c8 激活支有序两派发／c9 副派链三步＋清站副作用＋链2 无 90 项／
/// 副派门向量；静态锚＝e0244b-menu-ev3-static §S3/§S4·验收＝emu §E2/§E3。
mod bitform;
pub use bitform::{
    c8_activation_gate, c8_dispatch_steps, c9_dispatch, C9Dispatch, DispatchArg, DispatchSource,
    DispatchStep,
};

/// c8/c9 臂逐体指令表转录层（勘误节 L200 后半句「§S3/S4 逐体指令表未逐句
/// 落产品面」消费·menu 台账 R519·MENU-S34TRANS-W 窗）：§S3（c9 体七站）／
/// §S4（c8 体五站）站级转录＋链形/派发事实＋守卫公式——与位形层 join 归
/// `tests/menu_misc_ev3_consume3.rs`。
pub mod instr_table;

/// 路由器体（CLayerInputObserver 槽3；E-0244 事实②）。
pub const FN_ROUTER: u32 = 0x6f09_b490;
/// 总门全局（[0x6fb662e8]；位 1=键族门、位 2=鼠标族门）。
pub const GATE_GLOBAL: u32 = 0x6fb6_62e8;
/// 键族门位值（`&1`）。
pub const GATE_KEYS: u32 = 0x1;
/// 鼠标族门位值（`&2`）。
pub const GATE_MOUSE: u32 = 0x2;
/// 鼠标五码跳表（0x6f09b790 五项）。
pub const JUMP_TABLE: [u32; 5] = [
    0x6f09_b545,
    0x6f09_b565,
    0x6f09_b59c,
    0x6f09_b5b8,
    0x6f09_b5d4,
];

/// 鼠标事件码族（0x400500c8..cd；c8=守卫臂、c9..cd=五臂）。
pub mod mouse_codes {
    pub const C8_GUARD: u32 = 0x4005_00c8;
    pub const C9_PRESS: u32 = 0x4005_00c9;
    pub const CA_MOVE: u32 = 0x4005_00ca;
    pub const CB: u32 = 0x4005_00cb;
    pub const CC: u32 = 0x4005_00cc;
    pub const CD: u32 = 0x4005_00cd;
}

/// 键事件码族。
pub mod key_codes {
    pub const K64: u32 = 0x4004_0064;
    pub const K65: u32 = 0x4004_0065;
    pub const ESC_MAIN: u32 = 0x4006_0064;
    pub const E65: u32 = 0x4006_0065;
    pub const E66: u32 = 0x4006_0066;
    pub const E67: u32 = 0x4006_0067;
    pub const E68: u32 = 0x4006_0068;
}

/// 事件镜像静态缓冲基址（0x6fb6630c..338，12 dword；ca 臂）。
pub const MIRROR_BASE: u32 = 0x6fb6_630c;
/// 坐标缓存（DAT_6fbb9e04/08＝ca 臂写；E-0262 事实⑥ 拾取缓存同源）。
pub const POINT_CACHE: u32 = 0x6fbb_9e04;
/// 坐标缓存第三字常量（DAT_6fbb9e0c；raw 体字面 0x43f9ffdf）。
pub const POINT_CACHE_C: u32 = 0x6fbb_9e0c;
pub const POINT_CACHE_C_VALUE: u32 = 0x43f9_ffdf;

/// 三级目标全局（捕获/接管者/活动控件——**生效序＝80＞90＞8c**，见模块头）。
pub const GLOBAL_CAPTURE: u32 = 0x6fbb_9d80;
pub const GLOBAL_TAKEOVER: u32 = 0x6fbb_9d8c;
pub const GLOBAL_ACTIVE: u32 = 0x6fbb_9d90;
/// 键查找链全局（FUN_6f099b70 域：9d7c＞9d98＞9d94＞9d88）。
pub const GLOBAL_KEY_CURRENT: u32 = 0x6fbb_9d7c;
pub const GLOBAL_KEY_FOCUS: u32 = 0x6fbb_9d98;
pub const GLOBAL_KEY_94: u32 = 0x6fbb_9d94;
pub const GLOBAL_KEY_88: u32 = 0x6fbb_9d88;

/// helper 体锚（E-0244 job b raw 逐句转录源）。
pub mod helpers {
    pub const FN_C8_GUARD: u32 = 0x6f09_bb60;
    pub const FN_C9_PRESS: u32 = 0x6f09_bcc0;
    pub const FN_CA_MOVE: u32 = 0x6f09_bc10;
    pub const FN_CB: u32 = 0x6f09_bc80;
    pub const FN_CC: u32 = 0x6f09_bbd0;
    pub const FN_CD: u32 = 0x6f09_bd40;
    pub const FN_KEY_TARGET_88: u32 = 0x6f09_9980;
    pub const FN_BROADCAST: u32 = 0x6f09_96a0;
    pub const FN_KEY_CURRENT: u32 = 0x6f09_9b70;
    pub const FN_KEY_FIND: u32 = 0x6f09_9b30;
    pub const FN_MODAL_QUERY: u32 = 0x6f05_76f0;
    pub const FN_TAKEOVER_CHECK: u32 = 0x6f09_bd80;
    pub const FN_DOUBLE_CLICK: u32 = 0x6f09_bdb0;
    pub const FN_SCREEN_NORMALIZE: u32 = 0x6f0c_f660;
}

// ─────────────────────────
// 事件快照与目标链
// ─────────────────────────

/// 路由器事件快照（raw 体字面域：体=事件 +0x04..+0x30 共 12 dword——
/// ca 臂镜像原料；派生访问器按 raw 读点标注域偏移）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InputEventSnapshot {
    /// 事件体 [e+0x04]..[e+0x30]（12 dword；body[0]=e+0x04 … body[11]=e+0x30）。
    pub body: [u32; 12],
}

impl InputEventSnapshot {
    /// `[事件+8]`＝分档码（body[1]）。
    pub fn code(&self) -> u32 {
        self.body[1]
    }
    /// `[事件+0x10]`＝键码域（body[3]）。
    pub fn key_code(&self) -> u32 {
        self.body[3]
    }
    /// `[事件+0x14]`＝钮掩码（body[4]）。
    pub fn bits(&self) -> u32 {
        self.body[4]
    }
    /// `[事件+0x18]`＝新按下位（body[5]）。
    pub fn new_bits(&self) -> u32 {
        self.body[5]
    }
    /// `[事件+0x24]`＝x（body[8]，f32 位型按值读）。
    pub fn x(&self) -> f32 {
        f32::from_bits(self.body[8])
    }
    /// `[事件+0x28]`＝y（body[9]）。
    pub fn y(&self) -> f32 {
        f32::from_bits(self.body[9])
    }
}

/// 三级输入目标读数（调用方显式供给；**生效序＝捕获＞活动控件＞接管者**——
/// raw 体嵌套 if 形状裁定的 E-0335 口径，见模块头勘误注）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InputTargets {
    /// [0x6fbb9d80] 捕获（FUN_6f09c6f0 setter 域）。
    pub capture: Option<u32>,
    /// [0x6fbb9d90] 活动控件（槽7 体写）。
    pub active: Option<u32>,
    /// [0x6fbb9d8c] 接管者（E-0059 广播⑩接管者全局）。
    pub takeover: Option<u32>,
}

/// 三级目标解析（raw 形：capture 非零直取；否则默认 takeover、active 非零
/// 覆盖；全空=None＝不派发）。五臂同构（E-0335；E-0244 事实③ 序勘误候选）。
pub fn resolve_target(t: &InputTargets) -> Option<u32> {
    if let Some(c) = t.capture {
        return Some(c);
    }
    t.active.or(t.takeover)
}

// ─────────────────────────
// 鼠标族分档（c8..cd）
// ─────────────────────────

/// 鼠标族分派结果（每事件恰一条；Noted=门关/目标空/守卫断——不静默）。
#[derive(Debug, Clone, PartialEq)]
pub enum MouseDispatch {
    /// c8 守卫臂（FUN_6f09bb60）：守卫过→目标 `[vt+0x38]`（slot14）；
    /// `takeover_activated`=接管激活支命中（9d90 空 ∧ 新按下 ∧ 接管者在→
    /// call [9d8c vt+0x1c](1)）。
    GuardArm {
        target: u32,
        takeover_activated: bool,
    },
    /// c9 按下臂：主 `[vt+0x3c]`；`secondary`=次臂触发（[事件+0x18]==0 门→
    /// [vt+0x94]/[vt+0x98]＝槽37/38）。
    PressArm { target: u32, secondary: bool },
    /// ca 移动臂：整事件 12 dword 镜像（→0x6fb6630c..338）＋坐标缓存写
    /// （9e04/08=事件 +0x24 8 字节、9e0c=0x43f9ffdf 常量）→目标 `[vt+0x40]`。
    MoveArm {
        target: u32,
        /// 镜像字（body 原样——12 dword 逐字写入）。
        mirrored: [u32; 12],
        /// 坐标缓存写（(x_bits, y_bits)＋常量字三写站）。
        point: [u32; 2],
    },
    /// cb/cc/cd 直派臂（`vtable_offset`∈{0x44,0x48,0x4c}）。
    SlotArm { target: u32, vtable_offset: u32 },
    /// 门关/目标空/守卫断＝结构化不派发。
    Noted { reason: &'static str },
}

/// 鼠标族分档（FUN_6f09b490 c8..cd 臂逐句转录；`gates`=[0x6fb662e8] 读数）。
pub fn route_mouse(ev: &InputEventSnapshot, gates: u32, targets: &InputTargets) -> MouseDispatch {
    match ev.code() {
        mouse_codes::C8_GUARD => {
            // c8 臂（FUN_6f09bb60）：总门 &2→守卫 (new & ~bits)==0→接管激活支
            // →目标链→slot14。
            if gates & GATE_MOUSE == 0 {
                return MouseDispatch::Noted {
                    reason: "c8 总门 &2 关",
                };
            }
            if ev.new_bits() & !ev.bits() != 0 {
                return MouseDispatch::Noted {
                    reason: "c8 守卫断（新按下位不在钮掩码内）",
                };
            }
            let takeover_activated =
                targets.active.is_none() && ev.new_bits() != 0 && targets.takeover.is_some();
            match resolve_target(targets) {
                Some(t) => MouseDispatch::GuardArm {
                    target: t,
                    takeover_activated,
                },
                None => MouseDispatch::Noted {
                    reason: "三级目标空",
                },
            }
        }
        mouse_codes::C9_PRESS => {
            if gates & GATE_MOUSE == 0 {
                return MouseDispatch::Noted {
                    reason: "c9 总门 &2 关",
                };
            }
            match resolve_target(targets) {
                Some(t) => MouseDispatch::PressArm {
                    target: t,
                    secondary: ev.new_bits() == 0,
                },
                None => MouseDispatch::Noted {
                    reason: "三级目标空",
                },
            }
        }
        mouse_codes::CA_MOVE => {
            // ca 臂顶层无门（raw 体：镜像写无条件→bc10 内亦无门）。
            match resolve_target(targets) {
                Some(t) => MouseDispatch::MoveArm {
                    target: t,
                    mirrored: ev.body,
                    point: [ev.body[8], ev.body[9]],
                },
                None => MouseDispatch::Noted {
                    reason: "三级目标空",
                },
            }
        }
        mouse_codes::CB => slot_arm(ev, gates, targets, 0x44),
        mouse_codes::CC => slot_arm(ev, gates, targets, 0x48),
        mouse_codes::CD => slot_arm(ev, gates, targets, 0x4c),
        _ => MouseDispatch::Noted {
            reason: "非鼠标族码",
        },
    }
}

fn slot_arm(
    _ev: &InputEventSnapshot,
    gates: u32,
    targets: &InputTargets,
    off: u32,
) -> MouseDispatch {
    if gates & GATE_MOUSE == 0 {
        return MouseDispatch::Noted {
            reason: "总门 &2 关",
        };
    }
    match resolve_target(targets) {
        Some(t) => MouseDispatch::SlotArm {
            target: t,
            vtable_offset: off,
        },
        None => MouseDispatch::Noted {
            reason: "三级目标空",
        },
    }
}

// ─────────────────────────
// 键族分档（0x40040064/65＋ESC 族 0x40060064..68）
// ─────────────────────────

/// 广播走查序（FUN_6f0996a0 raw 形：先序——节点先 `[vt+0xb4]`（槽45）后
/// 递归子链；子链=first_child（this[7]＝字节 +0x1c 首链头）→next
/// （*(child+8)）。链走查=调用方闭包显式供给（帧域构建写方未证）。
pub fn broadcast_walk<F, G>(root: u32, first_child: F, next: G) -> Vec<u32>
where
    F: Fn(u32) -> Option<u32>,
    G: Fn(u32) -> Option<u32>,
{
    fn rec<F, G>(node: u32, out: &mut Vec<u32>, fc: &F, nx: &G)
    where
        F: Fn(u32) -> Option<u32>,
        G: Fn(u32) -> Option<u32>,
    {
        out.push(node);
        let mut child = fc(node);
        while let Some(c) = child {
            rec(c, out, fc, nx);
            child = nx(c);
        }
    }
    let mut out = Vec::new();
    rec(root, &mut out, &first_child, &next);
    out
}

/// 键族当前对象读数（FUN_6f099b70 raw 形嵌套：9d7c＞9d98＞（默认 9d88、
/// 9d94≠0 覆盖）——与鼠标链同形嵌套 if，注意 9d94＞9d88）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeyTargets {
    pub current: Option<u32>,
    pub focus: Option<u32>,
    pub g94: Option<u32>,
    pub g88: Option<u32>,
}

pub fn resolve_key_target(t: &KeyTargets) -> Option<u32> {
    if let Some(c) = t.current {
        return Some(c);
    }
    if let Some(f) = t.focus {
        return Some(f);
    }
    t.g94.or(t.g88)
}

/// ESC 族主臂（0x40060064）形状输入（虚查询/模态/接管者/0x203 Tab 臂/键码
/// 注册全为显式读数承载——宿主域不冒充）。
#[derive(Debug, Clone, Copy, Default)]
pub struct EscArmInputs {
    /// 当前对象（FUN_6f099b70 读数）。
    pub target: Option<u32>,
    /// 槽50 查询命中（[vt+0xc8]()≠0）。
    pub slot50_hit: bool,
    /// 槽49 查询命中（[vt+0xc4]()≠0）。
    pub slot49_hit: bool,
    /// 模态窗查询（FUN_6f0576f0()≠0）。
    pub modal_open: bool,
    /// 0x203（Tab 键码，E-0325 增补九勘正候选①）Tab 臂焦点步进体命中
    /// （FUN_6f09bdb0≠0；旧「双击」标签勘正）。
    pub tab_arm_hit: bool,
    /// 接管者检查命中（FUN_6f09bd80≠0）。
    pub takeover_hit: bool,
    /// 键码注册对象（FUN_6f099b30(e+0x10) 读数）。
    pub registered: Option<u32>,
}

/// ESC 族主臂结果（raw 控制流逐句转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscArmOutcome {
    /// 当前对象槽50 查询命中→`[vt+0x54]`（slot21）。
    Slot21 { target: u32 },
    /// 模态空∧接管者检查命中（FUN_6f09bd80）→吞（return）。
    TakeoverHandled,
    /// 0x203 Tab 臂焦点步进体命中→吞（return）。
    TabArmHandled,
    /// 尾=键码查找命中→`[vt+0x54]`（slot21）。
    Slot21Registered { target: u32 },
    /// 各查空＝零效果。
    Noop { reason: &'static str },
}

/// ESC 族主臂（0x40060064 臂 raw 控制流：门 &1→当前对象→槽50→槽49→
/// L633 模态/键值 2 短路→接管者检查→L661 0x203 Tab 臂→键码查找→slot21）。
pub fn route_esc_main(ev: &InputEventSnapshot, gates: u32, inp: &EscArmInputs) -> EscArmOutcome {
    if gates & GATE_KEYS == 0 {
        return EscArmOutcome::Noop {
            reason: "主臂门 &1 关",
        };
    }
    let mut goto_l633 = inp.target.is_none();
    if let Some(t) = inp.target {
        if inp.slot50_hit {
            return EscArmOutcome::Slot21 { target: t };
        }
        if inp.slot49_hit {
            goto_l633 = true;
        }
    }
    if goto_l633 && (!inp.modal_open || ev.key_code() == 2) {
        // L633 短路：模态空或键值==2 → 直落 L661。
        return esc_tail(ev, inp);
    }
    // 模态再读＋接管者检查（raw：FUN_6f0576f0()==0 ∧ FUN_6f09bd80≠0 → 吞）。
    if !inp.modal_open && inp.takeover_hit {
        return EscArmOutcome::TakeoverHandled;
    }
    esc_tail(ev, inp)
}

/// L661 尾段（0x203 Tab 臂→键码查找→slot21）。
fn esc_tail(ev: &InputEventSnapshot, inp: &EscArmInputs) -> EscArmOutcome {
    if ev.key_code() == 0x203 && inp.tab_arm_hit {
        return EscArmOutcome::TabArmHandled;
    }
    match inp.registered {
        Some(t) => EscArmOutcome::Slot21Registered { target: t },
        None => EscArmOutcome::Noop {
            reason: "键码注册对象空",
        },
    }
}

/// 键族分档总入口（0x40040064/65＋ESC 族五键；返回结构化分派记录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyDispatch {
    /// 0x40040064：屏整备（FUN_6f0cf660 副作用站）→目标 9d88→广播根。
    BroadcastRoot { target: u32 },
    /// 0x40040065：目标 9d88→`[vt+0x10]`（slot4 fire）。
    Fire { target: u32 },
    /// ESC 族臂：目标+槽偏移（0x54/0x58/0x5c/0x50/0x60）。
    EscSlot { target: u32, vtable_offset: u32 },
    /// ESC 主臂复合结果（0x40060064 专载——控制流见 [`route_esc_main`]）。
    EscMain(EscArmOutcome),
    /// 门关/目标空/键码查空＝结构化不派发。
    Noted { reason: &'static str },
}

/// ESC 族 65/66 臂共用形状输入（键码查找读数）。
#[derive(Debug, Clone, Copy, Default)]
pub struct EscSubInputs {
    pub target: Option<u32>,
    pub registered: Option<u32>,
    /// 0x203 Tab 臂焦点步进体命中读数（E-0325 增补九勘正候选①）。
    pub tab_arm_hit: bool,
}

/// 键族分档（`gates`=[0x6fb662e8] 读数）。
pub fn route_key(
    ev: &InputEventSnapshot,
    gates: u32,
    kt: &KeyTargets,
    esc: &EscSubInputs,
) -> KeyDispatch {
    match ev.code() {
        key_codes::K64 => match kt.g88 {
            Some(t) => KeyDispatch::BroadcastRoot { target: t },
            None => KeyDispatch::Noted {
                reason: "0x40040064 目标 9d88 空",
            },
        },
        key_codes::K65 => match kt.g88 {
            Some(t) => KeyDispatch::Fire { target: t },
            None => KeyDispatch::Noted {
                reason: "0x40040065 目标 9d88 空",
            },
        },
        key_codes::ESC_MAIN => KeyDispatch::EscMain(route_esc_main_full(ev, gates, kt, esc)),
        key_codes::E65 => {
            if gates & GATE_KEYS == 0 {
                return KeyDispatch::Noted {
                    reason: "65 臂门 &1 关",
                };
            }
            // 65 臂：0x203 Tab 臂短路→键码查找→[vt+0x58]。
            if ev.key_code() == 0x203 && esc.tab_arm_hit {
                return KeyDispatch::Noted {
                    reason: "65 臂 Tab 臂命中吞",
                };
            }
            match esc.registered {
                Some(t) => KeyDispatch::EscSlot {
                    target: t,
                    vtable_offset: 0x58,
                },
                None => KeyDispatch::Noted {
                    reason: "65 臂键码查空",
                },
            }
        }
        key_codes::E66 => {
            if gates & GATE_KEYS == 0 {
                return KeyDispatch::Noted {
                    reason: "66 臂门 &1 关",
                };
            }
            match esc.registered {
                Some(t) => KeyDispatch::EscSlot {
                    target: t,
                    vtable_offset: 0x5c,
                },
                None => KeyDispatch::Noted {
                    reason: "66 臂键码查空",
                },
            }
        }
        key_codes::E67 => {
            if gates & GATE_KEYS == 0 {
                return KeyDispatch::Noted {
                    reason: "67 臂门 &1 关",
                };
            }
            match resolve_key_target(kt) {
                Some(t) => KeyDispatch::EscSlot {
                    target: t,
                    vtable_offset: 0x50,
                },
                None => KeyDispatch::Noted {
                    reason: "67 臂当前对象空",
                },
            }
        }
        // 68 臂无总门（raw 体无 &1 读）。
        key_codes::E68 => match resolve_key_target(kt) {
            Some(t) => KeyDispatch::EscSlot {
                target: t,
                vtable_offset: 0x60,
            },
            None => KeyDispatch::Noted {
                reason: "68 臂当前对象空",
            },
        },
        _ => KeyDispatch::Noted {
            reason: "非键族码"
        },
    }
}

/// ESC 主臂（复用 [`route_esc_main`] 形状，读数自键链派生）。
fn route_esc_main_full(
    ev: &InputEventSnapshot,
    gates: u32,
    kt: &KeyTargets,
    esc: &EscSubInputs,
) -> EscArmOutcome {
    let inp = EscArmInputs {
        target: resolve_key_target(kt),
        slot50_hit: false,
        slot49_hit: false,
        modal_open: false,
        tab_arm_hit: esc.tab_arm_hit,
        takeover_hit: false,
        registered: esc.registered,
    };
    // 当前对象在册时槽50/49/模态/接管者读数=显式查询域——完整复合输入经
    // [`route_esc_main`] 供给；本入口只承载「对象空」常态域（模态窗/接管者
    // 读数缺省=关）。
    route_esc_main(ev, gates, &inp)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(code: u32, key: u32, bits: u32, new_bits: u32) -> InputEventSnapshot {
        let mut body = [0u32; 12];
        body[1] = code;
        body[3] = key;
        body[4] = bits;
        body[5] = new_bits;
        InputEventSnapshot { body }
    }

    /// 三级目标生效序＝捕获＞活动控件＞接管者（E-0335 契约行为面；raw 四
    /// helper 嵌套 if 形状裁定）。
    #[test]
    fn target_priority_capture_over_active_over_takeover() {
        let all = InputTargets {
            capture: Some(0xAA),
            active: Some(0xBB),
            takeover: Some(0xCC),
        };
        assert_eq!(resolve_target(&all), Some(0xAA));
        let no_capture = InputTargets {
            capture: None,
            active: Some(0xBB),
            takeover: Some(0xCC),
        };
        assert_eq!(
            resolve_target(&no_capture),
            Some(0xBB),
            "活动控件覆盖接管者"
        );
        let only_takeover = InputTargets {
            capture: None,
            active: None,
            takeover: Some(0xCC),
        };
        assert_eq!(resolve_target(&only_takeover), Some(0xCC));
        assert_eq!(resolve_target(&InputTargets::default()), None);
    }

    /// c8 臂：守卫与接管激活支（FUN_6f09bb60 raw 形）。
    #[test]
    fn c8_guard_and_takeover_activation() {
        // 守卫断（新按下位不在掩码内）。
        let bad = ev(mouse_codes::C8_GUARD, 0, 0b01, 0b10);
        let t = InputTargets {
            capture: None,
            active: Some(1),
            takeover: None,
        };
        assert!(matches!(
            route_mouse(&bad, GATE_MOUSE, &t),
            MouseDispatch::Noted { .. }
        ));
        // 无活动控件＋新按下＋接管者在→接管激活支。
        let good = ev(mouse_codes::C8_GUARD, 0, 0b01, 0b01);
        let t2 = InputTargets {
            capture: None,
            active: None,
            takeover: Some(7),
        };
        match route_mouse(&good, GATE_MOUSE, &t2) {
            MouseDispatch::GuardArm {
                target,
                takeover_activated,
            } => {
                assert_eq!(target, 7);
                assert!(takeover_activated);
            }
            other => panic!("意外 {other:?}"),
        }
        // 门关。
        assert!(matches!(
            route_mouse(&good, 0, &t2),
            MouseDispatch::Noted { .. }
        ));
    }

    /// c9 次臂门（[事件+0x18]==0）与 ca 臂镜像/坐标缓存写。
    #[test]
    fn c9_secondary_and_ca_mirror() {
        let t = InputTargets {
            capture: None,
            active: Some(3),
            takeover: None,
        };
        // 新按下位==0 → 次臂触发。
        let press = ev(mouse_codes::C9_PRESS, 0, 0b01, 0);
        match route_mouse(&press, GATE_MOUSE, &t) {
            MouseDispatch::PressArm { target, secondary } => {
                assert_eq!(target, 3);
                assert!(secondary);
            }
            other => panic!("意外 {other:?}"),
        }
        // 新按下位≠0 → 仅主臂。
        let press2 = ev(mouse_codes::C9_PRESS, 0, 0b01, 0b01);
        match route_mouse(&press2, GATE_MOUSE, &t) {
            MouseDispatch::PressArm { secondary, .. } => assert!(!secondary),
            other => panic!("意外 {other:?}"),
        }
        // ca：镜像 12 dword 原样＋坐标写。
        let mut move_ev = ev(mouse_codes::CA_MOVE, 0, 0, 0);
        move_ev.body[8] = 100.0f32.to_bits();
        move_ev.body[9] = 200.0f32.to_bits();
        match route_mouse(&move_ev, 0, &t) {
            MouseDispatch::MoveArm {
                target,
                mirrored,
                point,
            } => {
                assert_eq!(target, 3);
                assert_eq!(mirrored, move_ev.body);
                assert_eq!(point, [100.0f32.to_bits(), 200.0f32.to_bits()]);
            }
            other => panic!("意外 {other:?}"),
        }
        // cb/cc/cd 槽偏移。
        for (code, off) in [
            (mouse_codes::CB, 0x44u32),
            (mouse_codes::CC, 0x48),
            (mouse_codes::CD, 0x4c),
        ] {
            match route_mouse(&ev(code, 0, 0, 0), GATE_MOUSE, &t) {
                MouseDispatch::SlotArm {
                    target,
                    vtable_offset,
                } => {
                    assert_eq!(target, 3);
                    assert_eq!(vtable_offset, off);
                }
                other => panic!("意外 {other:?}"),
            }
        }
    }

    /// 键族：0x40040064/65 目标=9d88；ESC 族五键槽偏移与门。
    #[test]
    fn key_family_arms() {
        let kt = KeyTargets {
            current: None,
            focus: None,
            g94: None,
            g88: Some(9),
        };
        let esc = EscSubInputs {
            target: None,
            registered: Some(11),
            tab_arm_hit: false,
        };
        assert_eq!(
            route_key(&ev(key_codes::K64, 0, 0, 0), 0, &kt, &esc),
            KeyDispatch::BroadcastRoot { target: 9 }
        );
        assert_eq!(
            route_key(&ev(key_codes::K65, 0, 0, 0), 0, &kt, &esc),
            KeyDispatch::Fire { target: 9 }
        );
        // 66 臂目标＝键码注册对象（FUN_6f099b30(e+0x10)）。
        match route_key(&ev(key_codes::E66, 0, 0, 0), GATE_KEYS, &kt, &esc) {
            KeyDispatch::EscSlot {
                target,
                vtable_offset,
            } => {
                assert_eq!(target, 11);
                assert_eq!(vtable_offset, 0x5c);
            }
            other => panic!("意外 {other:?}"),
        }
        // 67 臂目标＝当前对象查找（FUN_6f099b70＝kt 链）。
        match route_key(&ev(key_codes::E67, 0, 0, 0), GATE_KEYS, &kt, &esc) {
            KeyDispatch::EscSlot {
                target,
                vtable_offset,
            } => {
                assert_eq!(target, 9);
                assert_eq!(vtable_offset, 0x50);
            }
            other => panic!("意外 {other:?}"),
        }
        // 68 无总门。
        assert!(matches!(
            route_key(&ev(key_codes::E68, 0, 0, 0), 0, &kt, &esc),
            KeyDispatch::EscSlot { .. }
        ));
        // 门关注记。
        assert!(matches!(
            route_key(&ev(key_codes::E66, 0, 0, 0), 0, &kt, &esc),
            KeyDispatch::Noted { .. }
        ));
    }

    /// ESC 主臂控制流（raw 逐句：槽50→槽49→L633 短路→接管者→0x203 Tab 臂→键码）。
    #[test]
    fn esc_main_control_flow() {
        let mut e = ev(key_codes::ESC_MAIN, 0, 0, 0);
        e.body[3] = 0x200;
        let inp = EscArmInputs {
            target: Some(5),
            slot50_hit: true,
            ..Default::default()
        };
        assert_eq!(
            route_esc_main(&e, GATE_KEYS, &inp),
            EscArmOutcome::Slot21 { target: 5 }
        );
        // 对象空＋模态空→尾段键码。
        let inp2 = EscArmInputs {
            target: None,
            registered: Some(8),
            ..Default::default()
        };
        assert_eq!(
            route_esc_main(&e, GATE_KEYS, &inp2),
            EscArmOutcome::Slot21Registered { target: 8 }
        );
        // 键值==2 短路（L633）→尾段键码（0x203=Tab 键码臂；E-0325 增补九勘正候选①）。
        let e2 = {
            let mut e = ev(key_codes::ESC_MAIN, 2, 0, 0);
            e.body[3] = 2;
            e
        };
        let inp3 = EscArmInputs {
            target: None,
            tab_arm_hit: true,
            registered: Some(8),
            ..Default::default()
        };
        assert_eq!(
            route_esc_main(&e2, GATE_KEYS, &inp3),
            EscArmOutcome::Slot21Registered { target: 8 }
        );
        // 0x203 Tab 臂命中吞。
        let e3 = {
            let mut e = ev(key_codes::ESC_MAIN, 0, 0, 0);
            e.body[3] = 0x203;
            e
        };
        assert_eq!(
            route_esc_main(&e3, GATE_KEYS, &inp3),
            EscArmOutcome::TabArmHandled
        );
        // 接管者检查可达域＝当前对象在∧槽50/49 双未中∧模态空∧命中→吞
        //（raw：对象空时 L633 模态空即短路 L661，接管者检查不达）。
        let inp4 = EscArmInputs {
            target: Some(5),
            slot50_hit: false,
            slot49_hit: false,
            modal_open: false,
            tab_arm_hit: false,
            takeover_hit: true,
            registered: Some(8),
        };
        assert_eq!(
            route_esc_main(&e, GATE_KEYS, &inp4),
            EscArmOutcome::TakeoverHandled
        );
        // 对象空∧模态空＝L633 直落尾段（接管者检查不达——键码尾查）。
        let inp5 = EscArmInputs {
            target: None,
            modal_open: false,
            takeover_hit: true,
            registered: Some(8),
            ..Default::default()
        };
        assert_eq!(
            route_esc_main(&e, GATE_KEYS, &inp5),
            EscArmOutcome::Slot21Registered { target: 8 }
        );
        // 门关注记。
        assert!(matches!(
            route_esc_main(&e, 0, &inp),
            EscArmOutcome::Noop { .. }
        ));
    }

    /// 广播走查序＝先序（节点先于子链；子链 first→next）。
    #[test]
    fn broadcast_preorder() {
        // root -> 子链 [a -> b]（next 链）。
        let order = broadcast_walk(
            1,
            |n| if n == 1 { Some(10) } else { None },
            |n| if n == 10 { Some(11) } else { None },
        );
        assert_eq!(order, vec![1, 10, 11]);
    }

    /// 键查找链嵌套序（9d7c＞9d98＞9d94＞9d88——9d94 覆盖默认 9d88）。
    #[test]
    fn key_target_nested_priority() {
        let t = KeyTargets {
            current: Some(1),
            focus: Some(2),
            g94: Some(3),
            g88: Some(4),
        };
        assert_eq!(resolve_key_target(&t), Some(1));
        assert_eq!(
            resolve_key_target(&KeyTargets {
                current: None,
                focus: Some(2),
                g94: Some(3),
                g88: Some(4)
            }),
            Some(2)
        );
        assert_eq!(
            resolve_key_target(&KeyTargets {
                current: None,
                focus: None,
                g94: Some(3),
                g88: Some(4)
            }),
            Some(3),
            "9d94≠0 覆盖默认 9d88（raw 嵌套 if 形）"
        );
        assert_eq!(
            resolve_key_target(&KeyTargets {
                current: None,
                focus: None,
                g94: None,
                g88: Some(4)
            }),
            Some(4)
        );
    }
}
