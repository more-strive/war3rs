//! 输入三目标全局写站与 setter 纯核（E-0335 INPUT-EV3 增补 Q2 消费，
//! 2026-12-06 INPUT-W2；**静态字节钉级**——无执行台向量，落码与测试按静态
//! 转录，通知对=「通知调用序」显式输出零伪造调用）。
//!
//! # 证据链（e0335.md「增补（INPUT-EV3）」Q2——imm32 全档引用＋写形字节扫
//! 双通道；目标 sha256 `e04d1716…0c3a`）
//!
//! - **9d80 捕获（2 站）**：0x6f09c750（FUN_6f09c400 体内 `mov [m32],ecx`
//!   主 setter；e0334 E 节/E-0244 ⑥ 在档）＋0x6f09ddfc（FUN_6f09ddf0＝
//!   **条件清**：`eax=[9d80]; cmp eax,ecx; cmove eax,0; [9d80]=eax`——拆除体
//!   FUN_6f098f50 调用站 0x6f098f5e；INPUT-EV3 新发现第二写站）。
//! - **9d8c 接管者（3 站）**：0x6f099077（FUN_6f098f50 拆除体清 0）、
//!   0x6f09bf6b（FUN_6f09be30 清 0）、0x6f09cf59（**FUN_6f09cf40 接管者
//!   setter**：arg≠现值→旧≠0 `call [旧+0x8c]`（停用通知）→写→新≠0 尾跳
//!   `[新+0x88]`（激活通知）＝slot34/35 通知对）。
//! - **9d90 活动控件（3 站）**：0x6f099093（FUN_6f098f50 清 0）、0x6f09bd16
//!   （FUN_6f09bcc0＝c9 主派 helper 的清站）、0x6f09cfe9（FUN_6f09cfd0 槽7
//!   体＝E-0244 ⑥ 在档）。
//! - **9d94 全局焦点帧（2 站）**：0x6f0990af（FUN_6f098f50 清 0）＋
//!   0x6f09cef9（FUN_6f09cee0 setter＝e0334 未决8 在档：target==现值 no-op；
//!   旧≠0→通知 `[旧+0xa0]`（slot40）→写→新≠0→尾跳 `[新+0x9c]`（slot39））；
//!   FUN_6f09cf10（arg≠0→setter(this)；arg==0→全局==this 才清——条件清后
//!   转 setter）。
//! - **9d88 键广播目标（2 站）**：0x6f09ca06（**FUN_6f09c9f0 setter**：旧≠
//!   实参→旧≠0 `call [旧+0x74]`→写→新≠0 `call [新+0x70]`（slot28/29 通知
//!   对）→清缓存 [0x6fbb9e18]）＋0x6f09905b（FUN_6f099040 一带复位体清 0
//!   ——同体五连清 9d88/9d8c/9d90/9d94，9d80 经 FUN_6f09ddf0 外调）。
//!
//! # 边界（未证不实现）
//!
//! - **静态转录级**：五 setter 无执行台向量——控制流按 Q2 档文与 e0334
//!   未决8 原文转录，值面（运行期谁调 setter）未取证：本模块**不接调用方、
//!   不改读方**（`router_arms` 生效序 80＞90＞8c／键链 9d7c＞9d98＞9d94＞
//!   9d88 维持显式输入）。菜单线 `glue/evtchain.rs` 的拆除四联清承载不动
//!   （只读；本模块只落拆除/复位体锚不接）。
//! - 9d90 setter（FUN_6f09cfd0）通知面未在档——只落直写核（E-0244 ⑥＝写站
//!   域在档），不造通知序。
//! - 9d88 setter 的缓存清（0x6f09ca17）分支归属＝Q2 档文「旧≠实参→…→清
//!   [0x6fbb9e18]」整序列门内承载（字节站不证分支结构，静态转录并注记）。

// ─────────────────────────
// setter 体锚
// ─────────────────────────

/// 9d80 捕获主 setter 体（FUN_6f09c400；站 0x6f09c750 `mov [m32],ecx`）。
pub const FN_CAPTURE_SETTER_BODY: u32 = 0x6f09_c400;
/// 9d80 捕获主 setter 写站。
pub const CAPTURE_SET_SITE: u32 = 0x6f09_c750;
/// 9d80 条件清体（FUN_6f09ddf0；站 0x6f09ddfc `A3` 形——INPUT-EV3 新发现）。
pub const FN_CAPTURE_COND_CLEAR: u32 = 0x6f09_ddf0;
pub const CAPTURE_COND_CLEAR_SITE: u32 = 0x6f09_ddfc;
/// 9d8c 接管者 setter（FUN_6f09cf40；站 0x6f09cf59 `89 35` 形）。
pub const FN_TAKEOVER_SETTER: u32 = 0x6f09_cf40;
pub const TAKEOVER_SET_SITE: u32 = 0x6f09_cf59;
/// 9d90 活动控件 setter（FUN_6f09cfd0 槽7 体；站 0x6f09cfe9 `89 35` 形；
/// E-0244 ⑥ 在档）。
pub const FN_ACTIVE_SETTER: u32 = 0x6f09_cfd0;
pub const ACTIVE_SET_SITE: u32 = 0x6f09_cfe9;
/// 9d94 全局焦点帧 setter（FUN_6f09cee0；站 0x6f09cef9 `89 35` 形；e0334
/// 未决8 在档）与条件清包装体（FUN_6f09cf10）。
pub const FN_FOCUS_SETTER: u32 = 0x6f09_cee0;
pub const FOCUS_SET_SITE: u32 = 0x6f09_cef9;
pub const FN_FOCUS_COND: u32 = 0x6f09_cf10;
/// 9d88 键广播目标 setter（FUN_6f09c9f0；站 0x6f09ca06 `89 35` 形）与尾清
/// 缓存站（0x6f09ca17）、缓存全局（[0x6fbb9e18]）。
pub const FN_KEY_BROADCAST_SETTER: u32 = 0x6f09_c9f0;
pub const KEY_BROADCAST_SET_SITE: u32 = 0x6f09_ca06;
pub const KEY_BROADCAST_CACHE_CLEAR_SITE: u32 = 0x6f09_ca17;
pub const KEY_BROADCAST_CACHE: u32 = 0x6fbb_9e18;
/// 拆除体（FUN_6f098f50——清 9d8c/9d90/9d94＋经 FUN_6f09ddf0 外调清 9d80，
/// 外调站 0x6f098f5e；E-0244＝caller 槽54 FUN_6f0a1870。菜单线 glue/evtchain.rs
/// 已有拆除四联清承载——本模块只落锚不接）。
pub const FN_DEMOLITION: u32 = 0x6f09_8f50;
pub const DEMOLITION_COND_CLEAR_SITE: u32 = 0x6f09_8f5e;
/// 复位体（FUN_6f099040 一带；五连清 9d88/9d8c/9d90/9d94＋9d80 经
/// FUN_6f09ddf0 外调——9d88 清站 0x6f09905b）。
pub const FN_RESET: u32 = 0x6f09_9040;
pub const RESET_9D88_CLEAR_SITE: u32 = 0x6f09_905b;
/// 9d8c 拆除侧第二清体（FUN_6f09be30；站 0x6f09bf6b）。
pub const FN_TAKEOVER_CLEAR2: u32 = 0x6f09_be30;
pub const TAKEOVER_CLEAR2_SITE: u32 = 0x6f09_bf6b;
/// 9d90 c9 主派 helper 清体（FUN_6f09bcc0；站 0x6f09bd16）。
pub const FN_ACTIVE_CLEAR_HELPER: u32 = 0x6f09_bcc0;
pub const ACTIVE_CLEAR_HELPER_SITE: u32 = 0x6f09_bd16;

/// 通知槽偏移（9d8c 停用/激活＝slot35/34；9d94 旧/新＝slot40/39〔e0334
/// 未决8〕；9d88 旧/新＝slot29/28）。
pub const TAKEOVER_OFF_DEACTIVATE: u32 = 0x8c;
pub const TAKEOVER_OFF_ACTIVATE: u32 = 0x88;
pub const FOCUS_OFF_OLD: u32 = 0xa0;
pub const FOCUS_OFF_NEW: u32 = 0x9c;
pub const KEY_BROADCAST_OFF_OLD: u32 = 0x74;
pub const KEY_BROADCAST_OFF_NEW: u32 = 0x70;

// ─────────────────────────
// 写站清单（Q2 静态全集；五全局 12 站）
// ─────────────────────────

/// 写形（Q2 字节形四类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WriteForm {
    /// `mov [m32],ecx`（89 0D）。
    StoreEcx,
    /// `mov [m32],eax`（A3——FUN_6f09ddf0 条件清尾站）。
    StoreEax,
    /// `mov [m32],esi`（89 35）。
    StoreEsi,
    /// `mov [m32],0`（C7 05 imm32,0——清 0 形）。
    StoreZero,
}

/// 一条写站（Q2 静态全集行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteStation {
    /// 写站 VA。
    pub site: u32,
    /// 所属体（FUN_ VA）。
    pub body: u32,
    /// 字节形。
    pub form: WriteForm,
}

/// 9d80 捕获写站（2 站；全址 router_arms::GLOBAL_CAPTURE）。
pub const CAPTURE_WRITE_STATIONS: [WriteStation; 2] = [
    WriteStation {
        site: CAPTURE_SET_SITE,
        body: FN_CAPTURE_SETTER_BODY,
        form: WriteForm::StoreEcx,
    },
    WriteStation {
        site: CAPTURE_COND_CLEAR_SITE,
        body: FN_CAPTURE_COND_CLEAR,
        form: WriteForm::StoreEax,
    },
];

/// 9d8c 接管者写站（3 站；全址 router_arms::GLOBAL_TAKEOVER）。
pub const TAKEOVER_WRITE_STATIONS: [WriteStation; 3] = [
    WriteStation {
        site: DEMOLITION_CLEAR_8C,
        body: FN_DEMOLITION,
        form: WriteForm::StoreZero,
    },
    WriteStation {
        site: TAKEOVER_CLEAR2_SITE,
        body: FN_TAKEOVER_CLEAR2,
        form: WriteForm::StoreZero,
    },
    WriteStation {
        site: TAKEOVER_SET_SITE,
        body: FN_TAKEOVER_SETTER,
        form: WriteForm::StoreEsi,
    },
];

/// 9d90 活动控件写站（3 站；全址 router_arms::GLOBAL_ACTIVE）。
pub const ACTIVE_WRITE_STATIONS: [WriteStation; 3] = [
    WriteStation {
        site: DEMOLITION_CLEAR_90,
        body: FN_DEMOLITION,
        form: WriteForm::StoreZero,
    },
    WriteStation {
        site: ACTIVE_CLEAR_HELPER_SITE,
        body: FN_ACTIVE_CLEAR_HELPER,
        form: WriteForm::StoreZero,
    },
    WriteStation {
        site: ACTIVE_SET_SITE,
        body: FN_ACTIVE_SETTER,
        form: WriteForm::StoreEsi,
    },
];

/// 9d94 全局焦点帧写站（2 站；全址 router_arms::GLOBAL_KEY_94）。
pub const FOCUS_WRITE_STATIONS: [WriteStation; 2] = [
    WriteStation {
        site: DEMOLITION_CLEAR_94,
        body: FN_DEMOLITION,
        form: WriteForm::StoreZero,
    },
    WriteStation {
        site: FOCUS_SET_SITE,
        body: FN_FOCUS_SETTER,
        form: WriteForm::StoreEsi,
    },
];

/// 9d88 键广播目标写站（2 站；全址 router_arms::GLOBAL_KEY_88）。
pub const KEY_BROADCAST_WRITE_STATIONS: [WriteStation; 2] = [
    WriteStation {
        site: KEY_BROADCAST_SET_SITE,
        body: FN_KEY_BROADCAST_SETTER,
        form: WriteForm::StoreEsi,
    },
    WriteStation {
        site: RESET_9D88_CLEAR_SITE,
        body: FN_RESET,
        form: WriteForm::StoreZero,
    },
];

/// 拆除体三直清站（9d8c/9d90/9d94——FUN_6f098f50 同体 C7 05 形；Q2 拆除侧）。
pub const DEMOLITION_CLEAR_8C: u32 = 0x6f09_9077;
pub const DEMOLITION_CLEAR_90: u32 = 0x6f09_9093;
pub const DEMOLITION_CLEAR_94: u32 = 0x6f09_90af;

// ─────────────────────────
// setter 纯核（静态转录级）
// ─────────────────────────

/// 通知调用（引擎=虚调用/尾跳 `[obj+vt_off]`；模型=显式输出清单——零伪造
/// 调用，槽语义=vt_off/4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotifyCall {
    /// 通知对象。
    pub obj: u32,
    /// vt 偏移（[`TAKEOVER_OFF_DEACTIVATE`] 族——见常量注）。
    pub vt_off: u32,
}

/// setter 裁决（通知对面共形；`written`=写站是否执行——值写由调用方按
/// `cell` 终态读取，模型把全局域做成入出参零复制）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetterOutcome {
    pub written: bool,
    pub notifies: Vec<NotifyCall>,
}

impl SetterOutcome {
    fn idle() -> Self {
        SetterOutcome {
            written: false,
            notifies: Vec::new(),
        }
    }
}

/// 9d80 捕获主 setter 纯核（0x6f09c750 `mov [m32],ecx` 直写；无通知面在档
/// ——静态转录级）。`cell`=None≡0（全局指针域 0=空；下同）。
pub fn capture_set(cell: &mut Option<u32>, new: u32) -> SetterOutcome {
    *cell = if new == 0 { None } else { Some(new) };
    SetterOutcome {
        written: true,
        notifies: Vec::new(),
    }
}

/// 9d80 条件清纯核（FUN_6f09ddf0 逐句静态转录：`eax=[9d80]; cmp eax,ecx;
/// cmove eax,0; [9d80]=eax`——**现值==实参才清 0**，否则保持；返回=是否清）。
pub fn capture_cond_clear(cell: &mut Option<u32>, arg: u32) -> bool {
    if cell.unwrap_or(0) == arg {
        *cell = None;
        true
    } else {
        false
    }
}

/// 9d8c 接管者 setter 纯核（FUN_6f09cf40 逐句静态转录）：**实参≠现值才动**
/// ——旧≠0→通知 `[旧+0x8c]`（停用）→写→新≠0→尾跳通知 `[新+0x88]`（激活）
/// ＝slot34/35 通知对。
pub fn takeover_set(cell: &mut Option<u32>, new: u32) -> SetterOutcome {
    let old = cell.unwrap_or(0);
    let mut out = SetterOutcome::idle();
    if new == old {
        return out; // 实参==现值——体不走（Q2：arg≠[9d8c] 门）
    }
    if old != 0 {
        out.notifies.push(NotifyCall {
            obj: old,
            vt_off: TAKEOVER_OFF_DEACTIVATE,
        });
    }
    *cell = if new == 0 { None } else { Some(new) };
    out.written = true;
    if new != 0 {
        out.notifies.push(NotifyCall {
            obj: new,
            vt_off: TAKEOVER_OFF_ACTIVATE,
        });
    }
    out
}

/// 9d90 活动控件 setter 纯核（FUN_6f09cfd0 槽7 体 0x6f09cfe9 `89 35` 直写；
/// E-0244 ⑥＝写站域在档、**通知面未在档不造**——静态转录级）。
pub fn active_set(cell: &mut Option<u32>, new: u32) -> SetterOutcome {
    *cell = if new == 0 { None } else { Some(new) };
    SetterOutcome {
        written: true,
        notifies: Vec::new(),
    }
}

/// 9d94 全局焦点帧 setter 纯核（FUN_6f09cee0；e0334 未决8 原文转录＋Q2 站
/// 钉）：target==现值 no-op；否则旧≠0→通知 `[旧+0xa0]`（slot40）→写→新≠0
/// →尾跳通知 `[新+0x9c]`（slot39）。
pub fn focus_set(cell: &mut Option<u32>, target: u32) -> SetterOutcome {
    let old = cell.unwrap_or(0);
    let mut out = SetterOutcome::idle();
    if target == old {
        return out; // target==old no-op（e0334 未决8）
    }
    if old != 0 {
        out.notifies.push(NotifyCall {
            obj: old,
            vt_off: FOCUS_OFF_OLD,
        });
    }
    *cell = if target == 0 { None } else { Some(target) };
    out.written = true;
    if target != 0 {
        out.notifies.push(NotifyCall {
            obj: target,
            vt_off: FOCUS_OFF_NEW,
        });
    }
    out
}

/// 9d94 条件清包装纯核（FUN_6f09cf10；e0334 未决8＋Q2「arg==0 条件清后转
/// setter」）：arg≠0→setter(this)；arg==0→全局==this 才清（非持有者＝
/// setter no-op 门同效）。
pub fn focus_cond(cell: &mut Option<u32>, this: u32, arg: u32) -> SetterOutcome {
    if arg != 0 {
        return focus_set(cell, this);
    }
    if cell.unwrap_or(0) == this {
        focus_set(cell, 0)
    } else {
        SetterOutcome::idle()
    }
}

/// 9d88 setter 裁决（通知对＋尾清缓存）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyBroadcastOutcome {
    pub written: bool,
    pub notifies: Vec<NotifyCall>,
    /// 尾段清缓存 [0x6fbb9e18]（站 0x6f09ca17；Q2 档文整序列门内承载——
    /// 分支结构字节站不证，静态转录注记）。
    pub cache_9e18_cleared: bool,
}

/// 9d88 键广播目标 setter 纯核（FUN_6f09c9f0 逐句静态转录）：**旧≠实参才动**
/// ——旧≠0→通知 `[旧+0x74]`（slot29）→写→新≠0→通知 `[新+0x70]`（slot28）
/// →清缓存 [0x6fbb9e18]。
pub fn key_broadcast_set(cell: &mut Option<u32>, new: u32) -> KeyBroadcastOutcome {
    let old = cell.unwrap_or(0);
    let mut out = KeyBroadcastOutcome {
        written: false,
        notifies: Vec::new(),
        cache_9e18_cleared: false,
    };
    if new == old {
        return out; // 旧==实参——体不走
    }
    if old != 0 {
        out.notifies.push(NotifyCall {
            obj: old,
            vt_off: KEY_BROADCAST_OFF_OLD,
        });
    }
    *cell = if new == 0 { None } else { Some(new) };
    out.written = true;
    if new != 0 {
        out.notifies.push(NotifyCall {
            obj: new,
            vt_off: KEY_BROADCAST_OFF_NEW,
        });
    }
    out.cache_9e18_cleared = true;
    out
}
