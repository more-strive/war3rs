//! 装载编排与忙位生命周期（E-0333 增补（HUD-EV4）契约 D2；HUD-W4 纯消费写码，
//! 2026-12-07；零 REA job）。
//!
//! - **证据锚**：E-0333（`docs/evidence/e0333.md`「增补（HUD-EV4）」Q8 节；摘要
//!   `evidence/summaries/e0333e-hud-ev4-{emu,static}.txt`——emu §5（事件臂
//!   S1a–S5）／§6（编排 O1–O8＋触发壳 O9–O11）、static §1（整函数钉）／§2
//!   （站位引证）／§3（引用普查）／§5（跳转表五臂））。验收向量机械引自摘要。
//! - **机械/语义转录**：忙位 `[肖像+0x260]`＝装载期当前 wrapper 指针——写站
//!   `0x6f3afd4d`（编排体 `FUN_6f3afd10`）与清零站 `0x6f3924a9`（清忙位体
//!   `FUN_6f3924a0`，字节 `c7 86 60 02 00 00 00 00 00 00`）为肖像族域
//!   （0x6f38f650..0x6f3c6eb0）内恰有的两站。装载完成＝编排尾段**无条件投
//!   0x50068→`[+0x200]`**＋**条件投 0x50069→`[+0x21c]`**（条件＝f2 有序非零
//!   ∧ f1>f2——`ucomiss f2,0`＋`lahf`＋`test ah,0x44`＋`jnp`＝有序等值才短路，
//!   再 `comiss f1,f2`＋`jbe`；NaN/等值/零值均不投）。事件臂 `FUN_6f3a0420`＝
//!   肖像 vt+0xc（dword 引用恰 `0x6f992308`；vt-only）跳转表 `0x6f3a0580`
//!   五臂；每例尾调 `FUN_6f0aac60` 恰一次。
//! - **显式未决/UNPROVEN 边界**（消费窗零取证）：0x50065/66/67 臂忙门外的余门
//!   （wrapper 解析 `FUN_6f037810`＋evt+0x10 同值）与叶体真体逐句（增补未决②
//!   ——叶体以 op 记录承载、余门＝显式输入）；`FUN_6f7c0480`/`FUN_6f7c0420`
//!   体级（未决③——投递/取消以 op 记录＋挂起槽状态承载）；`FUN_6f32ff90`/
//!   `FUN_6f186fc0` 两体（模型帧非 0 支）；分支装载 `FUN_6f3b3370`／壳尾段
//!   `FUN_6f357690`／重放链 `FUN_6f3afc70` 体级。本模块零屏上发射。
//!
//! 验收＝`tests/battle_hud_e0333d.rs`（emu §5–§6；static §2/§3/§5 行钉）。

use super::{Portrait, Wrapper};
use crate::glue::gameui::cine_state::{scene_channel, SceneChannel};

// ─────────────────────────
// VA 锚与常量（E-0333 增补（HUD-EV4）static §2／§3／§5）
// ─────────────────────────

/// 装载编排体 `FUN_6f3afd10`（68 条钉；E8 调用站恰 1＝触发壳 0x6f355f2f）。
pub const ORCH_VA: u32 = 0x6f3a_fd10;
/// 忙位写站（`mov dword ptr [esi + 0x260], edi`；edi＝wrapper）。
pub const BUSY_WRITE_STATION: u32 = 0x6f3a_fd4d;
/// 清忙位体 `FUN_6f3924a0`（17 条钉；E8 调用站恰 1＝事件臂 0x50068 臂）。
pub const CLEAR_BUSY_VA: u32 = 0x6f39_24a0;
/// 忙位清零站（`mov dword ptr [esi + 0x260], 0`）。
pub const BUSY_ZERO_STATION: u32 = 0x6f39_24a9;
/// 事件分派体 `FUN_6f3a0420`（162 条钉＝肖像 vt+0xc；E8/E9 零＝vt-only）。
pub const DISPATCH_VA: u32 = 0x6f3a_0420;
/// 分派跳转表 `0x6f3a0580`（五臂）。
pub const DISPATCH_JUMP_TABLE: u32 = 0x6f3a_0580;
/// 跳转表臂：0x50065（忙门＋叶体 `FUN_6f3b5ca0`，2 参）。
pub const EVT_LEAF2: u32 = 0x5_0065;
/// 跳转表臂：0x50066（忙门＋叶体 `FUN_6f3b5e50`；双解析同值门）。
pub const EVT_LEAF0_A: u32 = 0x5_0066;
/// 跳转表臂：0x50067（忙门＋叶体 `FUN_6f3b5e50`；单解析无 evt 对比）。
pub const EVT_LEAF0_B: u32 = 0x5_0067;
/// 跳转表臂：0x50068（清忙位体——无忙门）。
pub const EVT_LOAD_DONE: u32 = 0x5_0068;
/// 跳转表臂：0x50069（取消 `[+0x21c]`＋`FUN_6f3afc70(p,[+0x260],0)` 重放）。
pub const EVT_ANIM_REPLAY: u32 = 0x5_0069;
/// 事件投递体 `FUN_6f7c0480`（86 站；体级未证＝op 面）。
pub const EVENT_POST_VA: u32 = 0x6f7c_0480;
/// 事件取消体 `FUN_6f7c0420`（62 站；体级未证＝op 面）。
pub const EVENT_CANCEL_VA: u32 = 0x6f7c_0420;
/// 动画状态应用 `FUN_6f3afc70`（58 条钉；E8 恰 2 站＝0x50069 臂＋编排体）。
pub const APPLY_ANIM_VA: u32 = 0x6f3a_fc70;
/// 叶体（2 参）`FUN_6f3b5ca0(p2, [evt+0x18]f, [evt+0x14])`（未决②）。
pub const LEAF2_VA: u32 = 0x6f3b_5ca0;
/// 叶体（0 参）`FUN_6f3b5e50(p2)`（未决②）。
pub const LEAF0_VA: u32 = 0x6f3b_5e50;
/// 分派尾调 `FUN_6f0aac60(p2, evt)`（每例恰一次）。
pub const DISPATCH_TAIL_VA: u32 = 0x6f0a_ac60;
/// 清忙位体尾调 `FUN_6f355080(CGameUI, 1)`。
pub const UI_NOTIFY_VA: u32 = 0x6f35_5080;
/// 触发壳 `FUN_6f355ef0`（61 条钉；E8 调用站恰 1＝FUN_6f1f4860@0x6f1f48a9）。
pub const TRIGGER_VA: u32 = 0x6f35_5ef0;
/// 分支装载 `FUN_6f3b3370([CGameUI+0x400], 7 栈参)`（体级未证＝op 面）。
pub const BRANCH_LOAD_VA: u32 = 0x6f3b_3370;
/// 壳尾段 `FUN_6f357690`（6 栈参；正常路恰一次）。
pub const SHELL_TAIL_VA: u32 = 0x6f35_7690;
/// 编排模型清空 `FUN_6f0a3a10(p, mgr=0, −1, 0)`。
pub const MODEL_CLEAR_VA: u32 = 0x6f0a_3a10;
/// 编排模型帧非 0 支体一 `FUN_6f32ff90`（体级未证＝op 面）。
pub const MODEL_SETUP1_VA: u32 = 0x6f32_ff90;
/// 编排模型帧非 0 支体二 `FUN_6f186fc0`（体级未证＝op 面）。
pub const MODEL_SETUP2_VA: u32 = 0x6f18_6fc0;
/// 偏好惰读入口 `FUN_6f023e00`→`FUN_6f023ed0`（偏好 0x21）。
pub const PREF_GET_VA: u32 = 0x6f02_3e00;
/// 事件队列槽 `[+0x1e4]`（清肖像取消站）。
pub const QUEUE_OFF_1E4: usize = 0x1e4;
/// 事件队列槽 `[+0x200]`（0x50068 投递站）。
pub const QUEUE_OFF_200: usize = 0x200;
/// 事件队列槽 `[+0x21c]`（0x50069 投递站）。
pub const QUEUE_OFF_21C: usize = 0x21c;
/// CGameUI 屏幕态 `[+0x180]`（∈{1,3} ⇒ 分支装载）。
pub const CGAMEUI_MODE_OFF: usize = 0x180;
/// CGameUI 偏好缓存 `[+0x28c]`（惰读 0x21）。
pub const CGAMEUI_PREF_OFF: usize = 0x28c;
/// CGameUI 肖像槽 `[+0x3f4]`（编排 this）。
pub const CGAMEUI_PORTRAIT_SLOT_OFF: usize = 0x3f4;
/// CGameUI 分支装载槽 `[+0x400]`。
pub const CGAMEUI_BRANCH_SLOT_OFF: usize = 0x400;
/// 触发壳惰读偏好 id。
pub const TRIGGER_PREF_ID: u32 = 0x21;

// ─────────────────────────
// D2 输入面与调用记录
// ─────────────────────────

/// 编排/清站替身面（显式输入——路径壳与模型帧查询回值、事件载荷与 CGameUI
/// 指针不建模）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoadEnv {
    /// 路径壳 `FUN_6f324cd0(wrapper)` 回值。
    pub path: u32,
    /// 模型帧查询 `FUN_6f0a3300(p)` 回值。
    pub model_frame: u32,
    /// 肖像自身标识（事件载荷；emu 268502784）。
    pub portrait_id: u32,
    /// CGameUI 指针（`FUN_6f355080` 实参）。
    pub cgameui: u32,
}

/// 触发壳的 CGameUI 读数面（显式输入）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GameUiView {
    /// `[CGameUI+0x180]` 屏幕态。
    pub mode: u32,
    /// `[CGameUI+0x28c]` 偏好缓存（`None` ⇒ 惰读＝PrefGet/PrefSet）。
    pub pref_cached: Option<u32>,
}

/// 事件分派输入面（evt 读数；余门＝显式输入）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PortraitEvent {
    /// 事件码（evt+8）。
    pub code: u32,
    /// `[evt+0x10]`（0x50065 同值门——门体未逐句＝显式输入）。
    pub arg_u10: u32,
    /// `[evt+0x14]`（0x50065 叶体第三参）。
    pub arg_u14: u32,
    /// `[evt+0x18]` f32（0x50065 叶体第二参）。
    pub arg_f18: f32,
    /// 忙门外的余门合取（0x50065/66/67——未决②＝显式输入）。
    pub gates_pass: bool,
    /// 叶体/尾调第一参 p2。
    pub p2: u32,
}

/// 忙位生命周期调用记录（序＝指令序；emu 替身序列按 [`BusyOp::kind`] 对名）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BusyOp {
    /// `FUN_6f7c0420(槽)`——挂起事件取消（槽偏移 0x1e4/0x200/0x21c）。
    Cancel(usize),
    /// `FUN_6f0a3a10(p, mgr=0, −1, 0)`——模型管理器清空＋`[+0x258]=0`。
    ModelClear,
    /// `FUN_6f0bf8d0(帧)`——条帧隐（自父链摘除；清肖像对 0x240/0x244）。
    Hide(u32),
    /// 旧 wrapper 引用 −1（归零调其虚表槽 0＝析构）。
    Unref {
        /// 是否触发析构。
        destroyed: bool,
    },
    /// `FUN_6f355080(CGameUI, 1)`——清忙位体尾调（S2e）。
    UiNotify {
        /// CGameUI 实参。
        cgameui: u32,
    },
    /// `FUN_6f7c0480(槽, f, 码, 载荷, 0)`——事件投递。
    Post {
        /// 队列槽偏移（0x200/0x21c）。
        slot_off: usize,
        /// 事件浮点字段（编排 f1/f2）。
        f: f32,
        /// 事件码。
        code: u32,
        /// 载荷＝肖像标识。
        payload: u32,
    },
    /// `FUN_6f3afc70(p, wrapper, flag)`——动画状态应用。
    ApplyAnim {
        /// wrapper 实参（编排＝新 wrapper；0x50069 臂＝忙位 `[+0x260]`）。
        wrapper: u32,
        /// flag 实参（编排＝`f2>0` seta；0x50069 臂＝0）。
        flag: u32,
    },
    /// `FUN_6f324cd0`——外观路径壳（编排步 2）。
    Path,
    /// `FUN_6f3b2ce0(肖像, 路径, a2)`——装载链（编排步 3；O5 站参）。
    LoadChain {
        /// 路径实参（＝[`LoadEnv::path`]）。
        path: u32,
        /// 第二实参（编排 a2＝`[ebp+0xc]`）。
        arg2: u32,
    },
    /// `FUN_6f0a3300(p)`——模型帧查询（编排步 6）。
    ModelFrame,
    /// `FUN_6f32ff90`＋`FUN_6f186fc0`——模型帧非 0 支两体（体级未证＝op 面）。
    ModelFrameSetup,
    /// `FUN_6f3b5ca0(p2, f, u)`——0x50065 臂叶体（未决②）。
    Leaf2 {
        /// p2。
        p: u32,
        /// `[evt+0x18]`。
        f: f32,
        /// `[evt+0x14]`。
        u: u32,
    },
    /// `FUN_6f3b5e50(p2)`——0x50066/67 臂叶体（未决②）。
    Leaf0 {
        /// p2。
        p: u32,
    },
    /// `FUN_6f0aac60(p2, evt)`——分派尾调（每例恰一次）。
    DispatchTail,
    /// `FUN_6f3b3370([CGameUI+0x400], 7 栈参)`——触发壳分支装载（体级未证）。
    BranchLoad,
    /// `FUN_6f357690`——触发壳尾段（6 栈参）。
    ShellTail,
    /// 偏好 0x21 惰读（`[CGameUI+0x28c]` 空 ⇒ `FUN_6f023e00`→`6f023ed0`）。
    PrefGet,
    /// 偏好读回写缓存。
    PrefSet,
}

impl BusyOp {
    /// emu 替身序列名（O1 编排序 `['cancel','store_model','path','loadchain',
    /// 'apply','model_frame','post']`、O11 `['pref_get','pref_set','op6']`、
    /// O9 `['leaf7']`、S1a `['tail']` 等；`None`＝无替身站）。
    pub fn kind(&self) -> Option<&'static str> {
        match self {
            BusyOp::Cancel(_) => Some("cancel"),
            BusyOp::ModelClear => Some("store_model"),
            BusyOp::Path => Some("path"),
            BusyOp::LoadChain { .. } => Some("loadchain"),
            BusyOp::ApplyAnim { .. } => Some("apply"),
            BusyOp::ModelFrame => Some("model_frame"),
            BusyOp::Post { .. } => Some("post"),
            BusyOp::Leaf2 { .. } => Some("leaf2"),
            BusyOp::Leaf0 { .. } => Some("leaf0"),
            BusyOp::DispatchTail => Some("tail"),
            BusyOp::BranchLoad => Some("leaf7"),
            BusyOp::ShellTail => Some("op6"),
            BusyOp::PrefGet => Some("pref_get"),
            BusyOp::PrefSet => Some("pref_set"),
            _ => None,
        }
    }
}

// ─────────────────────────
// D2 生命周期
// ─────────────────────────

/// 清肖像体 `FUN_6f38f650`（30 条钉）：`[+0x260]≠0` ⇒ 早退（零 op）；否则取消
/// `[+0x1e4]`→模型清空＋`[+0x258]=0`→隐双条→旧 wrapper 引用 −1（归零析构）→
/// `[+0x238]=0`。`old_wrapper`＝`[+0x238]` 旧值承载面（`None`＝槽空零引用面）。
pub fn clear_portrait(p: &mut Portrait, old_wrapper: Option<&mut Wrapper>, out: &mut Vec<BusyOp>) {
    if p.busy != 0 {
        return;
    }
    out.push(BusyOp::Cancel(QUEUE_OFF_1E4));
    p.pending_1e4 = 0;
    out.push(BusyOp::ModelClear);
    p.mgr = 0;
    out.push(BusyOp::Hide(p.hp_frame));
    out.push(BusyOp::Hide(p.mp_frame));
    let destroyed = match old_wrapper {
        Some(w) => {
            w.refs = w.refs.wrapping_sub(1);
            w.refs == 0
        }
        None => false,
    };
    out.push(BusyOp::Unref { destroyed });
    p.object = 0;
}

/// 装载编排 `FUN_6f3afd10`（68 条钉）：清肖像→路径→装载链→动画应用
/// （flag＝`f2>0` seta，NaN ⇒ 0）→**忙位写 `[+0x260]`=wrapper**（站
/// 0x6f3afd4d）→模型帧查询（非 0 ⇒ 两体 op 面）→**无条件投 0x50068→`[+0x200]`**
/// →**条件投 0x50069→`[+0x21c]`**（f2 有序非零 ∧ f1>f2——NaN/等值/零值不投）。
pub fn load_orchestration(
    p: &mut Portrait,
    old_wrapper: Option<&mut Wrapper>,
    wrapper: u32,
    a2: u32,
    f1: f32,
    f2: f32,
    env: &LoadEnv,
    out: &mut Vec<BusyOp>,
) {
    clear_portrait(p, old_wrapper, out);
    out.push(BusyOp::Path);
    out.push(BusyOp::LoadChain {
        path: env.path,
        arg2: a2,
    });
    out.push(BusyOp::ApplyAnim {
        wrapper,
        flag: u32::from(f2 > 0.0),
    });
    p.busy = wrapper;
    out.push(BusyOp::ModelFrame);
    if env.model_frame != 0 {
        out.push(BusyOp::ModelFrameSetup);
    }
    out.push(BusyOp::Post {
        slot_off: QUEUE_OFF_200,
        f: f1,
        code: EVT_LOAD_DONE,
        payload: env.portrait_id,
    });
    p.pending_200 = env.portrait_id;
    // 条件投递：ucomiss f2,0 + lahf + test ah,0x44 + jnp（有序非零才续）；
    // comiss f1,f2 + jbe（无序/等值不投）。NaN 比较全 false ⇒ 不投。
    if (f2 > 0.0 || f2 < 0.0) && f1 > f2 {
        out.push(BusyOp::Post {
            slot_off: QUEUE_OFF_21C,
            f: f2,
            code: EVT_ANIM_REPLAY,
            payload: env.portrait_id,
        });
        p.pending_21c = env.portrait_id;
    }
}

/// 清忙位体 `FUN_6f3924a0`（17 条钉）：`[+0x260]=0`（站 0x6f3924a9）→取消
/// `[+0x200]`/`[+0x21c]`→清肖像体（真跑）→`FUN_6f355080(CGameUI,1)`。
pub fn clear_busy(
    p: &mut Portrait,
    old_wrapper: Option<&mut Wrapper>,
    env: &LoadEnv,
    out: &mut Vec<BusyOp>,
) {
    p.busy = 0;
    out.push(BusyOp::Cancel(QUEUE_OFF_200));
    p.pending_200 = 0;
    out.push(BusyOp::Cancel(QUEUE_OFF_21C));
    p.pending_21c = 0;
    clear_portrait(p, old_wrapper, out);
    out.push(BusyOp::UiNotify {
        cgameui: env.cgameui,
    });
}

/// 事件分派 `FUN_6f3a0420(p2, evt)`（肖像 vt+0xc）：0x50065/66/67 忙门
/// （busy≠0 ⇒ 叶不调）＋余门（显式输入）→叶体 op；0x50068 →清忙位体
/// （**无忙门**）；0x50069 →取消 `[+0x21c]`＋`FUN_6f3afc70(p2,[+0x260],0)`；
/// 未知码直落尾调。每例尾调 `FUN_6f0aac60` 恰一次。
pub fn dispatch_event(
    p: &mut Portrait,
    old_wrapper: Option<&mut Wrapper>,
    evt: &PortraitEvent,
    env: &LoadEnv,
    out: &mut Vec<BusyOp>,
) {
    match evt.code {
        EVT_LEAF2 => {
            if p.busy == 0 && evt.gates_pass {
                out.push(BusyOp::Leaf2 {
                    p: evt.p2,
                    f: evt.arg_f18,
                    u: evt.arg_u14,
                });
            }
        }
        EVT_LEAF0_A | EVT_LEAF0_B => {
            if p.busy == 0 && evt.gates_pass {
                out.push(BusyOp::Leaf0 { p: evt.p2 });
            }
        }
        EVT_LOAD_DONE => clear_busy(p, old_wrapper, env, out),
        EVT_ANIM_REPLAY => {
            out.push(BusyOp::Cancel(QUEUE_OFF_21C));
            p.pending_21c = 0;
            out.push(BusyOp::ApplyAnim {
                wrapper: p.busy,
                flag: 0,
            });
        }
        _ => {}
    }
    out.push(BusyOp::DispatchTail);
}

/// 触发壳 `FUN_6f355ef0`（61 条钉）：`[CGameUI+0x180]∈{1,3}` ⇒ 分支装载
/// （无编排无壳尾段，O9）；否则偏好 0x21 惰读（空缓存 ⇒ PrefGet/PrefSet）→
/// wrapper≠0 ⇒ 编排（ecx=`[CGameUI+0x3f4]`）＋壳尾段（恰一次）；wrapper=0 ⇒
/// 编排不调、壳尾段照跑（O11）。
///
/// 模式门单源＝[`scene_channel`]（E-0246 批 v 后端模式门——`cmp eax,1; je`
/// ／`cmp eax,3; je`→旁路臂；const join 自 `glue::gameui::cine_state` 定义
/// 源，e0246 消费注记·批 v 范围外候选①，2026-12-19 R556 单源化落码；
/// 等价性先由套件 gameui_cine_state_e0246v V6 对拍钉死，依赖方向
/// game_hud→glue 既有先例·glue 侧零反向引用）。
pub fn load_trigger(
    p: &mut Portrait,
    old_wrapper: Option<&mut Wrapper>,
    ui: &GameUiView,
    wrapper: u32,
    a2: u32,
    f1: f32,
    f2: f32,
    env: &LoadEnv,
    out: &mut Vec<BusyOp>,
) {
    if scene_channel(ui.mode as i32) == SceneChannel::Bypass {
        out.push(BusyOp::BranchLoad);
        return;
    }
    if ui.pref_cached.is_none() {
        out.push(BusyOp::PrefGet);
        out.push(BusyOp::PrefSet);
    }
    if wrapper != 0 {
        load_orchestration(p, old_wrapper, wrapper, a2, f1, f2, env, out);
    }
    out.push(BusyOp::ShellTail);
}
