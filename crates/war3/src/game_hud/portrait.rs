//! 对局肖像·单位信息条纯核（E-0333 Q3／落码契约 H16–H21；HUD-W 纯消费写码，
//! 2026-12-05；零 REA job）。
//!
//! - **H16 软浮点与生命比例**：乘／近似倒数／「安全除」三原语＝既有
//!   `world_runtime::softfloat`（E-0250 位级转录；执行台 portrait-emu §1–§3
//!   真字节逐例一致——本窗零重转录，原样再导出）；生命比例
//!   `FUN_6f398ff0`＝[`life_frac`]：上限与运行期 0.0f 单元（`[0x6fbb81d4]`，
//!   E-0250）相等 ⇒ 0.0f，否则 `life·recip(max)`。**「安全除」非 IEEE
//!   除法**（位型相等 ⇒ 1.0f；对 IEEE 商最大偏差 5 ulp、4000 组内不等 502
//!   组）——H16 路径不含 IEEE `/`。
//! - **H17 HP 文本色**：[`hp_color`]／[`hp_text_color`]（切片
//!   `0x6f3bbdb2..0x6f3bbe47`：比例走 H16；色段是 SSE 硬件算术 `subss`／
//!   `mulss`／`divss`，断点 0.6／0.3，`cvttss2si` 取低 8 位——0.3 处不连续）。
//! - **H18 肖像 SetUnit**：[`set_unit`]——门序／类型键／去抖／重装与上色链／
//!   双条显隐极性／回调挂接门／引用计数配平（流程模型：输出 [`SetUnitOp`]
//!   调用记录并改写肖像与 wrapper 两域的已证字段；不建帧、不画条）。
//! - **H19 Detail 索引**：[`detail_frame`]（跳转表 `0x6f398e30` 语义：0..6
//!   取帧、7 及以上 ⇒ 0）。
//! - **H20 Detail 切换**：[`switch_detail`]（去抖、隐旧显新调用序、
//!   `[+0x128]`／`[+0x12c]`、帧 `[+0x90]`）。
//! - **H21 外观定义查表**：[`appearance_path`]——既有 `FourccUiDefCache`
//!   （桶寻址 `h&mask`、节点 `[+4]`／`[+0x18]` 双字段比对、未命中建节点并调
//!   虚槽 0）之上读 `[节点+0x38]`（portraitModelPath）。
//!
//! **阻塞分支（不落）**：变体查询 `FUN_6f46f440` 内部、肖像文本刷新门与条
//! 几何、图标 Update 体内部、世界血条发射体（E-0264 未决①）——均以调用
//! 记录或显式输入表达；本模块不造任何屏上 quad。其中装载链／相机通道回调体／
//! 选择→脏标志调度链／Detail 分派体／图标 Update 调用站已由同日增补（Q-B）
//! 取证＝契约 C6，**HUD-W2 已消费**＝[`load_chain`]／[`handle_pool`]；
//! 仍阻塞＝变体查询体、肖像文本刷新门与条几何、SetUnit `+0x260` 忙位写方。
//!
//! **有意口径**：
//! - SetUnit 各支在出口前对 wrapper 引用 −1、归零调其虚表槽 0：忙位支由探针
//!   busy 例直证（调用序空而引用 2→1）；标签不符支由析构例直证（引用 1→0
//!   调析构）；清肖像支同式为共用出口块的建模，探针未断言其引用。空参支
//!   不解引用用（探针空参例零调用、未崩）。
//! - 模型帧两取值点（`FUN_6f0a3300(this)` 与 `(&[肖像+0x238])`）在探针
//!   替身下同回一值——[`SetUnitEnv`] 分两字段承载，不假定恒等。
//! - 引用赋值 `FUN_6f256b50` 探针替身只做 `*dst=*src`（不计引用）：本模型
//!   写 `[肖像+0x238]`；引用计数只含已证的重装 +1 与出口 −1。
//! - 查表桶数＝`FourccUiDefCache` 的 `BUCKETS` 参数（探针以合成掩码 7 执行；
//!   运行期 `[0x6fbe6138]` 未由本探针建立）。
//!
//! 验收＝`tests/battle_hud_e0333.rs`（portrait-emu §1–§10；portrait-static
//! §1／§3／§6 字节钉）。
//!
//! **HUD-W4 消费段（2026-12-07；增补（HUD-EV4）契约 D1/D2，R129→R130）**：
//! 双条刷新核＝[`bars`]（五门/懒建/修饰加数站序对/HP 上取整＋MP 直截断/缓存
//! 先写后比/宽门恰等/色段阈等——K8/K9/K10 承接）、忙位生命周期＝[`busy`]（写站
//! 0x6f3afd4d、清零站 0x6f3924a9、事件臂跳转表五臂、编排与触发壳、0x50068
//! 无条件／0x50069 条件投递）。上文「肖像文本刷新门与条几何」「SetUnit
//! `+0x260` 忙位写方」两条阻塞就此闭合；仍阻塞＝变体体逐式（未决④——标签
//! 常量与链遍历臂分工已闭）。[`set_unit`] 尾段 RefreshBars 站即引擎
//! `FUN_6f3bb8c0` 调用站，本窗起直接执行刷新核（`bars_out` 承载内部 op 面）；
//! 忙位门语义＝D2 生命周期。验收另见 `tests/battle_hud_e0333d.rs`。

use crate::world_runtime::attack_tail_slots::FourccUiDefCache;
pub use crate::world_runtime::softfloat::{soft_div, soft_mul, soft_rcp};

use super::minimap::cvttss2si;

/// 肖像双条刷新核 `FUN_6f3bb8c0`（增补（HUD-EV4）契约 D1；HUD-W4 消费，
/// 2026-12-07）。
pub mod bars;
/// 装载编排与忙位生命周期（增补（HUD-EV4）契约 D2；HUD-W4 消费，2026-12-07）。
pub mod busy;
/// `'lga+'` 句柄池解析、相机通道回调、选择→脏链与信息面板分派（增补
/// Q-B／契约 C6；HUD-W2 消费，2026-12-06）。
pub mod handle_pool;
/// 肖像模型装载链 `FUN_6f3b2ce0` 九步（增补 Q-B／契约 C6；HUD-W2 消费，
/// 2026-12-06）。
pub mod load_chain;

// ─────────────────────────
// H16 软浮点三原语与生命比例
// ─────────────────────────

/// 乘 `FUN_6f0527e0`（`soft_mul` 的被测体）。
pub const MUL_VA: u32 = 0x6f05_27e0;
/// 近似倒数 `FUN_6f053ff0`（`soft_rcp` 的被测体）。
pub const RECIP_VA: u32 = 0x6f05_3ff0;
/// 「安全除」`FUN_6f052af0`（`soft_div` 的被测体；位型相等 ⇒ 1.0f，否则
/// `b·recip(a)`——非 IEEE 除法）。
pub const DIV_VA: u32 = 0x6f05_2af0;
/// 倒数插值表 `0x6f952fc0`（.rdata，1025×u32，两表首尾相接）。
pub const RECIP_TABLE_VA: u32 = 0x6f95_2fc0;
/// 倒数表项数。
pub const RECIP_TABLE_LEN: usize = 1025;

/// 生命比例体 `FUN_6f398ff0`（ecx=unit，栈参 &out；ret 4）。
pub const LIFE_FRAC_VA: u32 = 0x6f39_8ff0;
/// 运行期 0.0f 单元 `[0x6fbb81d4]`（.data 原始末尾之后、像内无初值；运行期
/// 值引 E-0250）。
pub const ZERO_UNIT_VA: u32 = 0x6fbb_81d4;
/// `[0x6fbb81d4]` 运行期值。
pub const ZERO_IMAGE: f32 = 0.0;
/// CUnit 虚表。
pub const UNIT_VT: u32 = 0x6fa4_a704;
/// 生命取值虚槽 `vt+0x12c`（＝GetWidgetLife 同槽，E-0314 钳制式）。
pub const LIFE_GETTER_OFF: usize = 0x12c;
/// 生命上限取值虚槽 `vt+0x130`。
pub const MAX_LIFE_GETTER_OFF: usize = 0x130;

/// 生命比例 `FUN_6f398ff0`：上限与 0.0f（运行期单元）`comiss` 相等（±0；
/// NaN／无序亦走除）⇒ 0.0f；否则「安全除」`life·recip(max)`（无 IEEE 除）。
pub fn life_frac(life: f32, max: f32) -> f32 {
    if max == ZERO_IMAGE {
        return 0.0;
    }
    soft_div(life, max)
}

/// 上限读取 `FUN_6f03ae60`（ecx=stat 块，栈参 &out；ret 4）。
pub const MAX_STAT_VA: u32 = 0x6f03_ae60;
/// 句柄解析体 `FUN_6f037350`（ecx／edx＝句柄对）。
pub const RESOLVE_VA: u32 = 0x6f03_7350;
/// stat 块句柄对 `(块+8, 块+0xc)`。
pub const STAT_PAIR_OFF: (usize, usize) = (0x8, 0xc);
/// 提供者上限字段 `[提供者+0x84]`（生命上限与法力上限同字段；是否即
/// E-0314 钳制上界未对拍）。
pub const PROVIDER_MAX_STAT_OFF: usize = 0x84;

/// stat 块的句柄对 `(块+8, 块+0xc)`（`*out=[提供者+0x84]` 的解析入参）。
/// `block`＝stat 块起 dword 视图。
pub fn stat_pair(block: &[u32]) -> (u32, u32) {
    (block[STAT_PAIR_OFF.0 / 4], block[STAT_PAIR_OFF.1 / 4])
}

// ─────────────────────────
// H17 肖像 HP 文本色段
// ─────────────────────────

/// HP 文本色段切片（起于取对象、止于对 MP 条设色前；`FUN_6f3bb8c0` 内）。
pub const HP_COLOR_SLICE: (u32, u32) = (0x6f3b_bdb2, 0x6f3b_be47);
/// 色块初值（B=0、G=255、R=0、A=255）。
pub const HP_COLOR_INIT: u32 = 0xff00_ff00;
/// 断点 0.6f `[0x6f97b498]`。
pub const HP_HIGH: f32 = 0.6;
/// `[0x6f97b498]` 地址。
pub const HP_HIGH_VA: u32 = 0x6f97_b498;
/// 断点 0.3f `[0x6f96548c]`。
pub const HP_LOW: f32 = 0.3;
/// `[0x6f96548c]` 地址。
pub const HP_LOW_VA: u32 = 0x6f96_548c;
/// 低段除数 0.8f `[0x6f97b49c]`。
pub const HP_LOW_DIVISOR: f32 = 0.8;
/// `[0x6f97b49c]` 地址。
pub const HP_LOW_DIVISOR_VA: u32 = 0x6f97_b49c;
/// 高段 midpoint 0.5f `[0x6f950d88]`。
pub const HP_MID: f32 = 0.5;
/// `[0x6f950d88]` 地址。
pub const HP_MID_VA: u32 = 0x6f95_0d88;
/// 字节满值 255.0f `[0x6f956ab0]`。
pub const BYTE_MAX: f32 = 255.0;
/// `[0x6f956ab0]` 地址。
pub const BYTE_MAX_VA: u32 = 0x6f95_6ab0;
/// 2.0f `[0x6f95ad98]`。
pub const TWO: f32 = 2.0;
/// `[0x6f95ad98]` 地址。
pub const TWO_VA: u32 = 0x6f95_ad98;

/// 肖像 HP 文本色段输出：色块 dword 与比例位型。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HpText {
    /// 色块 `[ebp−0x11c]`（字节序 B、G、R、A）。
    pub color: u32,
    /// 生命比例 `[ebp−0x124]`（位型照存）。
    pub frac: f32,
}

/// 切片 `0x6f3bbdb2..0x6f3bbe47`：`frac=life_frac(life, max)` →
/// `color=hp_color(frac)`。
pub fn hp_text_color(life: f32, max: f32) -> HpText {
    let frac = life_frac(life, max);
    HpText {
        color: hp_color(frac),
        frac,
    }
}

/// HP 色段式（frac＝float32 值）：
/// `frac>0.6`：G=255、R=`trunc(255−((frac−0.5)·255)·2)&0xff`；否则
/// R=255、G=`trunc((frac÷d)·255)&0xff`，d＝0.6（`frac>0.3`）或 0.8（其余，
/// 含 NaN）——0.3 处不连续。色算术＝SSE 硬件运算（单次舍入）。
pub fn hp_color(frac: f32) -> u32 {
    let low8 = |x: f32| cvttss2si(x) & 0xff;
    let (r, g) = if frac > HP_HIGH {
        (low8(BYTE_MAX - (frac - HP_MID) * BYTE_MAX * TWO), 0xff)
    } else if frac > HP_LOW {
        (0xff, low8((frac / HP_HIGH) * BYTE_MAX))
    } else {
        (0xff, low8((frac / HP_LOW_DIVISOR) * BYTE_MAX))
    };
    0xff00_0000 | (r << 16) | (g << 8)
}

// ─────────────────────────
// H19／H20 信息条 Detail 索引与切换
// ─────────────────────────

/// CInfoBar 虚表（27 槽）。
pub const INFO_BAR_VT: u32 = 0x6f99_197c;
/// 按索引取 Detail 帧体 `FUN_6f398dd0`（ecx=CInfoBar，栈参 idx；ret 4）。
pub const DETAIL_GET_VA: u32 = 0x6f39_8dd0;
/// Detail 索引跳转表 `0x6f398e30`（八项：idx 0..6 取帧、7 ⇒ 0）。
pub const DETAIL_JUMP_TABLE_VA: u32 = 0x6f39_8e30;
/// 跳转表项数（`cmp edx, 7；ja → 0`）。
pub const DETAIL_JUMP_TABLE_LEN: usize = 8;
/// 取帧槽数（idx 0..6）。
pub const DETAIL_SLOTS: usize = 7;
/// 清除索引（跳转表末项 ⇒ 回 0；`FUN_6f38f4c0` 切到 7）。
pub const DETAIL_CLEAR_INDEX: u32 = 7;
/// Detail 帧槽首 `[this+0x12c+4·idx]`。
pub const DETAIL_FRAMES_OFF: usize = 0x12c;
/// 当前索引 `[this+0x128]`。
pub const DETAIL_INDEX_OFF: usize = 0x128;
/// 当前帧 `[this+0x12c]`（＝槽 0）。
pub const DETAIL_CURRENT_OFF: usize = 0x12c;
/// Detail 切换体 `FUN_6f3b1220`（ecx=CInfoBar，栈参 idx；ret 4）。
pub const SWITCH_DETAIL_VA: u32 = 0x6f3b_1220;
/// 帧显隐旗 `[帧+0x90]`。
pub const FRAME_FLAG_OFF: usize = 0x90;
/// 旗值：隐。
pub const FRAME_HIDDEN: u32 = 0;
/// 旗值：显。
pub const FRAME_SHOWN: u32 = 1;
/// 帧虚槽 `+0x64`（隐）。
pub const FRAME_HIDE_SLOT: usize = 0x64;
/// 帧虚槽 `+0x68`（显）。
pub const FRAME_SHOW_SLOT: usize = 0x68;

/// CInfoBar 的 Detail 消费面（`[+0x128]` 与七帧槽 `[+0x12c..+0x148]`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InfoBar {
    /// 当前索引 `[+0x128]`。
    pub index: u32,
    /// 七帧槽 `[this+0x12c+4·idx]`（槽 0＝当前帧 `[+0x12c]`）。
    pub frames: [u32; DETAIL_SLOTS],
}

/// `FUN_6f398dd0(idx)`：idx 0..6 ⇒ `[this+0x12c+4·idx]`；7 及以上（含
/// 0xffffffff）⇒ 0。
pub fn detail_frame(bar: &InfoBar, idx: u32) -> u32 {
    match idx as usize {
        i if i < DETAIL_SLOTS => bar.frames[i],
        _ => 0,
    }
}

/// Detail 切换的帧调用记录（帧虚槽；旗 `[+0x90]` 由 [`switch_detail`] 直写）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailOp {
    /// 隐（虚槽 +0x64）。
    Hide(u32),
    /// 显（虚槽 +0x68）。
    Show(u32),
}

/// Detail 帧旗标宿主（`[帧+0x90]`；未登记帧不写）。
pub trait FrameFlags {
    /// 帧 `frame` 的旗槽。
    fn flag(&mut self, frame: u32) -> Option<&mut u32>;
}

fn set_flag(flags: &mut impl FrameFlags, frame: u32, value: u32) {
    if let Some(f) = flags.flag(frame) {
        *f = value;
    }
}

/// Detail 切换 `FUN_6f3b1220(idx)`：`idx==[+0x128]` 或 `idx==0` ⇒ 不动；
/// 否则旧帧（`[+0x12c]` 非 0）`[+0x90]=0`、虚槽 +0x64；新帧＝
/// `FUN_6f398dd0(idx)`、`[+0x128]=idx`、`[+0x12c]=新帧`；新帧非 0 ⇒
/// `[+0x90]=1`、虚槽 +0x68。
pub fn switch_detail(
    bar: &mut InfoBar,
    idx: u32,
    flags: &mut impl FrameFlags,
    out: &mut Vec<DetailOp>,
) {
    if idx == bar.index || idx == 0 {
        return;
    }
    let old = bar.frames[0];
    if old != 0 {
        set_flag(flags, old, FRAME_HIDDEN);
        out.push(DetailOp::Hide(old));
    }
    let new = detail_frame(bar, idx);
    bar.index = idx;
    bar.frames[0] = new;
    if new != 0 {
        set_flag(flags, new, FRAME_SHOWN);
        out.push(DetailOp::Show(new));
    }
}

// ─────────────────────────
// H21 单位外观定义查表
// ─────────────────────────

/// 查表体 `FUN_6f327020`（ecx=键 4CC，edx=表对象）。
pub const LOOKUP_VA: u32 = 0x6f32_7020;
/// 哈希体 `FUN_6f17a710`（`HASHKEY_4CC::Hash`；产品位级实现＝
/// `attack_tail_slots::hash_4cc`）。
pub const HASH_VA: u32 = 0x6f17_a710;
/// 四键哈希表 `0x6f964420`（16×int）。
pub const HASH_LUT_VA: u32 = 0x6f96_4420;
/// 桶基址单元 `[0x6fbe6130]`（BSS 运行期值）。
pub const BUCKETS_PTR_VA: u32 = 0x6fbe_6130;
/// 桶掩码单元 `[0x6fbe6138]`（BSS 运行期值；探针合成 7）。
pub const MASK_VA: u32 = 0x6fbe_6138;
/// 桶长 `×12`。
pub const BUCKET_STRIDE: usize = 12;
/// 节点管理器 `0x6fbe6114`（`FUN_6f32d970` 首实参）。
pub const NODE_MGR_VA: u32 = 0x6fbe_6114;
/// 未命中建节点体 `FUN_6f32d970(0x6fbe6114, h, 0, 0)`（ret 12）。
pub const NODE_ALLOC_VA: u32 = 0x6f32_d970;
/// 节点哈希字段 `[节点+4]`。
pub const NODE_HASH_OFF: usize = 0x4;
/// 节点键字段 `[节点+0x18]`。
pub const NODE_KEY_OFF: usize = 0x18;
/// 节点路径字段 `[节点+0x38]`（portraitModelPath）。
pub const NODE_PATH_OFF: usize = 0x38;
/// 路径壳 `FUN_6f324cd0(ecx=类型 id)`＝`[节点+0x38]`。
pub const PATH_SHELL_VA: u32 = 0x6f32_4cd0;
/// 表对象实参 'portraitModelPath'（`0x6f98a938`，e0333 ⑤）。
pub const PORTRAIT_MODEL_PATH_NAME_VA: u32 = 0x6f98_a938;

/// 外观定义节点的消费面：`[节点+0x38]`（portraitModelPath 指针；0＝无）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AppearanceDef {
    /// `[节点+0x38]`。
    pub portrait_model_path: u32,
}

/// `FUN_6f324cd0(类型 id)`＝`[节点+0x38]`：命中直读、零调用；未命中 ⇒
/// `FUN_6f327020` 建节点（`FUN_6f32d970(0x6fbe6114,h,0,0)`）、`[+4]=h`、
/// `[+0x18]=键`、调虚槽 0（`init`）后读。回 `(路径, 是否新建)`。
pub fn appearance_path<const B: usize>(
    cache: &mut FourccUiDefCache<AppearanceDef, B>,
    key: u32,
    init: impl FnOnce(u32) -> AppearanceDef,
) -> (u32, bool) {
    let (node, created) = cache.lookup_or_init(key, init);
    (node.portrait_model_path, created)
}

// ─────────────────────────
// H18 肖像 SetUnit
// ─────────────────────────

/// CPortraitButton 虚表（73 槽）。
pub const PORTRAIT_VT: u32 = 0x6f99_22fc;
/// SetUnit 槽 `vt+0x110`（dword 引用恰 `0x6f99240c` ⇒ 只经虚表派发进入）。
pub const SET_UNIT_SLOT_OFF: usize = 0x110;
/// SetUnit 体 `FUN_6f3bd260`（ecx=肖像，栈参 wrapper、force；ret 8）。
pub const SET_UNIT_VA: u32 = 0x6f3b_d260;
/// 忙位字段 `[肖像+0x260]`。
pub const BUSY_OFF: usize = 0x260;
/// 对象字段 `[肖像+0x238]`。
pub const OBJECT_OFF: usize = 0x238;
/// 类型键字段 `[肖像+0x23c]`。
pub const TYPE_KEY_OFF: usize = 0x23c;
/// HP 条帧 `[肖像+0x240]`。
pub const HP_FRAME_OFF: usize = 0x240;
/// MP 条帧 `[肖像+0x244]`。
pub const MP_FRAME_OFF: usize = 0x244;
/// 对象标签字段 `[对象+0xc]`。
pub const UNIT_TAG_OFF: usize = 0xc;
/// 对象标签 `'lga+'`（`0x2b61676c`；＝句柄系统类型标签域——E-0333 增补 Q-B：
/// `FUN_6f037350` 双表解析、条目 `+0x18` 标签槽；解析体归增补契约 C6，本窗
/// 未转录）。
pub const UNIT_TAG: u32 = 0x2b61_676c;
/// 对象旗标字段 `[对象+0x20]`（非 0 ⇒ 不动）。
pub const UNIT_FLAG_OFF: usize = 0x20;
/// wrapper 旗标字段 `[wrapper+0x5c]`。
pub const WRAPPER_HIDE_FLAGS_OFF: usize = 0x5c;
/// 清肖像位 `[wrapper+0x5c]&0x100`。
pub const WRAPPER_HIDE_FLAG: u32 = 0x100;
/// wrapper 旗标字段 `[wrapper+0x20]`。
pub const WRAPPER_FLAGS_20_OFF: usize = 0x20;
/// HP 条隐位 `[wrapper+0x20]&8`（存活时生效）。
pub const WRAPPER_HIDE_BAR_BIT: u32 = 8;
/// wrapper 句柄对 `[wrapper+0xc]`／`[wrapper+0x10]`。
pub const WRAPPER_HANDLE_PAIR_OFF: usize = 0xc;
/// 查色实参 `[wrapper+0x24]`（字节）。
pub const WRAPPER_COLOR_ARG_OFF: usize = 0x24;
/// wrapper 类型键字段 `[wrapper+0x30]`。
pub const WRAPPER_TYPE_KEY_OFF: usize = 0x30;
/// wrapper 引用计数 `[wrapper+4]`。
pub const WRAPPER_REFS_OFF: usize = 4;
/// wrapper 查色虚槽 `+0x64`。
pub const WRAPPER_COLOR_SLOT: usize = 0x64;
/// 法力上限 stat 块 `wrapper+0xb8`（`FUN_6f03ae60(wrapper+0xb8)`；句柄对在
/// `wrapper+0xc0`／`[+0xc4]`）。
pub const MANA_STAT_BLOCK_OFF: usize = 0xb8;
/// 变体类型键字段 `[变体+0xa8]`。
pub const VARIANT_KEY_OFF: usize = 0xa8;
/// 变体查询体 `FUN_6f46f440`（内部未证）。
pub const VARIANT_QUERY_VA: u32 = 0x6f46_f440;
/// 变体查询栈实参（语义未证）。
pub const VARIANT_QUERY_ARG: u32 = 0x4155_6e50;
/// 清肖像体 `FUN_6f38f650`。
pub const CLEAR_VA: u32 = 0x6f38_f650;
/// 模型装载体 `FUN_6f3b2ce0(路径, 0)`（内部链未证＝阻塞）。
pub const LOAD_VA: u32 = 0x6f3b_2ce0;
/// 装载第二实参（恒 0）。
pub const LOAD_FLAGS: u32 = 0;
/// 存 wrapper 体 `FUN_6f3aeeb0`。
pub const KEEP_VA: u32 = 0x6f3a_eeb0;
/// 模型帧取值体 `FUN_6f0a3300`。
pub const MODEL_FRAME_VA: u32 = 0x6f0a_3300;
/// 所有者色体 `FUN_6f339390(帧, 色)`。
pub const OWNER_COLOR_VA: u32 = 0x6f33_9390;
/// 顶点色体 `FUN_6f184f00(帧, 0, 0, 0)`。
pub const VERTEX_COLOR_VA: u32 = 0x6f18_4f00;
/// 引用赋值体 `FUN_6f256b50(&[肖像+0x238], wrapper)`。
pub const ASSIGN_VA: u32 = 0x6f25_6b50;
/// 双条刷新体 `FUN_6f3bb8c0`。
pub const BARS_VA: u32 = 0x6f3b_b8c0;
/// 存活查询体 `FUN_6f66ea60`（栈实参 1）。
pub const ALIVE_VA: u32 = 0x6f66_ea60;
/// 存活查询栈实参。
pub const ALIVE_QUERY_ARG: u32 = 1;
/// 隐体 `FUN_6f0bf8d0`（自父链摘除）。
pub const HIDE_VA: u32 = 0x6f0b_f8d0;
/// 显体 `FUN_6f0bfa70`（挂入父链）。
pub const SHOW_VA: u32 = 0x6f0b_fa70;
/// 回调注册体（通道 6）`FUN_6f18edb0(帧, 6, 0x6f3a7760, &[肖像+0x238], 0)`。
pub const LISTEN6_VA: u32 = 0x6f18_edb0;
/// 回调注册体（通道 5）`FUN_6f18ec00(帧, 5, 0x6f3a77b0, &[肖像+0x238], 0)`。
pub const LISTEN5_VA: u32 = 0x6f18_ec00;
/// 相机通道回调体 6 `0x6f3a7760`（内部未证）。
pub const CALLBACK6_VA: u32 = 0x6f3a_7760;
/// 相机通道回调体 5 `0x6f3a77b0`（内部未证）。
pub const CALLBACK5_VA: u32 = 0x6f3a_77b0;

/// 肖像消费面字段（SetUnit 触及的 `[肖像+…]`；D1 缓存对与 D2 挂起槽随
/// HUD-W4 增列——同一引擎对象的 +0x238..+0x260 域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Portrait {
    /// 忙位 `[+0x260]`（非 0 ⇒ 不动；D2＝装载期当前 wrapper 指针——写站
    /// 0x6f3afd4d／清零站 0x6f3924a9，`busy::`）。
    pub busy: u32,
    /// 对象 `[+0x238]`。
    pub object: u32,
    /// 类型键 `[+0x23c]`。
    pub type_key: u32,
    /// HP 条帧 `[+0x240]`。
    pub hp_frame: u32,
    /// MP 条帧 `[+0x244]`。
    pub mp_frame: u32,
    /// HP 缓存对 `[+0x248]/[+0x24c]`（D1 先写后比）。
    pub hp_cache: (u32, u32),
    /// MP 缓存对 `[+0x250]/[+0x254]`（D1 先写后比）。
    pub mp_cache: (u32, u32),
    /// 模型管理器槽 `[+0x258]`（D2 清站写 0）。
    pub mgr: u32,
    /// 挂起事件 `[+0x1e4]`（D2 清肖像取消站）。
    pub pending_1e4: u32,
    /// 挂起事件 `[+0x200]`（0x50068 投递站）。
    pub pending_200: u32,
    /// 挂起事件 `[+0x21c]`（0x50069 投递站）。
    pub pending_21c: u32,
}

/// 单位 wrapper 消费面字段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wrapper {
    /// wrapper 自身（与 `[肖像+0x238]` 比对的标识）。
    pub id: u32,
    /// 句柄对 `[wrapper+0xc]`／`[+0x10]`（解析体实参）。
    pub handle_pair: (u32, u32),
    /// 查色实参 `[wrapper+0x24]`（字节）。
    pub color_arg: u32,
    /// 类型键 `[wrapper+0x30]`。
    pub type_key: u32,
    /// 旗标 `[wrapper+0x5c]`。
    pub flags_5c: u32,
    /// 旗标 `[wrapper+0x20]`。
    pub flags_20: u32,
    /// 法力上限句柄对（stat 块 `wrapper+0xb8` 的 `+8`／`+0xc`）。
    pub mana_pair: (u32, u32),
    /// 引用计数 `[wrapper+4]`。
    pub refs: u32,
}

/// 解析体 `FUN_6f037350` 回值对象的消费面（0＝解析空）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitView {
    /// 标签 `[对象+0xc]`（须＝`'lga+'`）。
    pub tag: u32,
    /// 旗标 `[对象+0x20]`（非 0 ⇒ 不动）。
    pub flags_20: u32,
}

/// SetUnit 宿主侧输入（探针替身面的回值）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SetUnitEnv {
    /// 变体查询非 0 ⇒ `[变体+0xa8]`；`None` ⇒ 类型键取 `[wrapper+0x30]`。
    pub variant_key: Option<u32>,
    /// 路径壳回值（装载首实参）。
    pub path: u32,
    /// 模型帧取值（`FUN_6f0a3300(this)`）。
    pub model_frame: u32,
    /// 模型帧取值（`FUN_6f0a3300(&[肖像+0x238])`）。
    pub stored_model_frame: u32,
    /// 查色回值（wrapper 虚槽 +0x64）。
    pub color_object: u32,
    /// 存活查询回值非 0（尾段显隐门与 D1 HP 段存活门同体 FUN_6f66ea60）。
    pub alive: bool,
    /// 上限法力 `FUN_6f03ae60(wrapper+0xb8)`＝`[提供者+0x84]`（尾段 MP 显隐门
    /// 与 D1 MP 上限门同读单源）。
    pub max_mana: f32,
    /// 双条刷新站 D1 输入集（HUD-W4；[`bars::BarInputs`]）。
    pub bars: bars::BarInputs,
}

/// SetUnit 调用记录面（序＝指令序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetUnitOp {
    /// 句柄解析 `FUN_6f037350(句柄对)`。
    Resolve(u32, u32),
    /// 变体查询 `FUN_6f46f440(0x41556E50)`。
    VariantQuery,
    /// 清肖像 `FUN_6f38f650(肖像)`。
    Clear,
    /// 取路径 `FUN_6f324cd0(类型键)`。
    Path,
    /// 模型装载 `FUN_6f3b2ce0(路径, 0)`。
    Load(u32, u32),
    /// 存 wrapper `FUN_6f3aeeb0`。
    Keep,
    /// 模型帧取值 `FUN_6f0a3300(肖像)`。
    ModelFrame,
    /// 查色（wrapper 虚槽 +0x64，实参 `[wrapper+0x24]`）。
    QueryColor(u32),
    /// 所有者色 `FUN_6f339390(帧, 色)`。
    OwnerColor(u32, u32),
    /// 顶点色 `FUN_6f184f00(帧, 0, 0, 0)`。
    VertexColor,
    /// 换对象 `FUN_6f256b50(&[肖像+0x238], wrapper)`。
    AssignObject,
    /// 双条刷新 `FUN_6f3bb8c0(肖像)`。
    RefreshBars,
    /// 存活查询 `FUN_6f66ea60(…, 1)`。
    AliveQuery,
    /// 隐 `FUN_6f0bf8d0(帧)`。
    Hide(u32),
    /// 显 `FUN_6f0bfa70(帧)`。
    Show(u32),
    /// 模型帧取值 `FUN_6f0a3300(&[肖像+0x238])`。
    StoredModelFrame,
    /// 挂回调（通道 6）`FUN_6f18edb0(帧, 6, 0x6f3a7760, &[肖像+0x238], 0)`。
    Listen6,
    /// 挂回调（通道 5）`FUN_6f18ec00(帧, 5, 0x6f3a77b0, &[肖像+0x238], 0)`。
    Listen5,
    /// 析构（wrapper 虚表槽 0；引用归零）。
    Destroy(u32),
}

/// SetUnit `FUN_6f3bd260(肖像, wrapper, force)`：门序（忙位→空参→解析空→
/// 标签→`[对象+0x20]`→隐位清肖像→变体键→去抖）→ 重装与上色链 → 尾段（换
/// 对象、类型键、双条刷新、HP／MP 条显隐、回调挂接）→ 出口引用 −1、归零
/// 调析构。`unit`＝解析体回值（`None`＝空）。`bars_out`＝尾段 RefreshBars 站
/// 的 D1 刷新核内部 op 面（HUD-W4；站本体仍是 [`SetUnitOp::RefreshBars`]）。
pub fn set_unit(
    portrait: &mut Portrait,
    wrapper: Option<&mut Wrapper>,
    unit: Option<UnitView>,
    env: &SetUnitEnv,
    force: u32,
    out: &mut Vec<SetUnitOp>,
    bars_out: &mut Vec<bars::BarOp>,
) {
    let Some(w) = wrapper else {
        return;
    };
    if portrait.busy == 0 {
        run(portrait, w, unit, env, force, out, bars_out);
    }
    w.refs = w.refs.wrapping_sub(1);
    if w.refs == 0 {
        out.push(SetUnitOp::Destroy(w.id));
    }
}

fn run(
    portrait: &mut Portrait,
    w: &mut Wrapper,
    unit: Option<UnitView>,
    env: &SetUnitEnv,
    force: u32,
    out: &mut Vec<SetUnitOp>,
    bars_out: &mut Vec<bars::BarOp>,
) {
    out.push(SetUnitOp::Resolve(w.handle_pair.0, w.handle_pair.1));
    let Some(unit) = unit else {
        return;
    };
    if unit.tag != UNIT_TAG || unit.flags_20 != 0 {
        return;
    }
    if w.flags_5c & WRAPPER_HIDE_FLAG != 0 {
        out.push(SetUnitOp::Clear);
        return;
    }
    out.push(SetUnitOp::VariantQuery);
    let type_key = env.variant_key.unwrap_or(w.type_key);
    let same = force == 0 && portrait.object == w.id && portrait.type_key == type_key;
    if !same {
        out.push(SetUnitOp::Path);
        out.push(SetUnitOp::Load(env.path, LOAD_FLAGS));
        w.refs = w.refs.wrapping_add(1);
        out.push(SetUnitOp::Keep);
        // 门取帧 `FUN_6f0a3300(this)`（非 0 才走上色链；0 亦照取）。
        out.push(SetUnitOp::ModelFrame);
        if env.model_frame != 0 {
            out.push(SetUnitOp::QueryColor(w.color_arg));
            out.push(SetUnitOp::ModelFrame);
            out.push(SetUnitOp::OwnerColor(env.model_frame, env.color_object));
            out.push(SetUnitOp::ModelFrame);
            out.push(SetUnitOp::VertexColor);
        }
    }
    portrait.object = w.id;
    out.push(SetUnitOp::AssignObject);
    portrait.type_key = type_key;
    out.push(SetUnitOp::RefreshBars);
    // D1 双条刷新核（增补（HUD-EV4）契约 D1；站＝FUN_6f3bb8c0 调用站）。解析
    // 记录/存活门/位 8/法力上限门与尾段显隐门同源单取——引擎在刷新体内自行
    // 再解析/再读（门③ `FUN_6f037350`、存活门 `FUN_6f66ea60`、上限门
    // `FUN_6f03ae60(wrapper+0xb8)`），模型共用已证读面。
    let bu = bars::BarUnit {
        record: Some(unit),
        alive: env.alive,
        hide_hp: w.flags_20 & WRAPPER_HIDE_BAR_BIT != 0,
        life: env.bars.life,
        max_life: env.bars.max_life,
        mana_gate: env.max_mana,
        mana_cur: env.bars.mana_cur,
        mana_max: env.max_mana,
    };
    bars::refresh_bars(portrait, &bu, &env.bars.env, bars_out);
    // HP 条帧 `[+0x240]`：存活 ∧ `[wrapper+0x20]&8` ⇒ 隐；否则显。
    out.push(SetUnitOp::AliveQuery);
    if env.alive && w.flags_20 & WRAPPER_HIDE_BAR_BIT != 0 {
        out.push(SetUnitOp::Hide(portrait.hp_frame));
    } else {
        out.push(SetUnitOp::Show(portrait.hp_frame));
    }
    // MP 条帧 `[+0x244]`：`comiss 上限法力, 0.0f；jbe → 隐`。
    out.push(SetUnitOp::Resolve(w.mana_pair.0, w.mana_pair.1));
    if env.max_mana > ZERO_IMAGE {
        out.push(SetUnitOp::Show(portrait.mp_frame));
    } else {
        out.push(SetUnitOp::Hide(portrait.mp_frame));
    }
    out.push(SetUnitOp::StoredModelFrame);
    if env.stored_model_frame != 0 {
        out.push(SetUnitOp::Listen6);
        out.push(SetUnitOp::Listen5);
    }
}
