//! 肖像双条刷新核 `FUN_6f3bb8c0`（E-0333 增补（HUD-EV4）契约 D1；HUD-W4 纯消费
//! 写码，2026-12-07；零 REA job）。
//!
//! - **证据锚**：E-0333（`docs/evidence/e0333.md`「增补（HUD-EV4）」Q7 节；摘要
//!   `evidence/summaries/e0333e-hud-ev4-{emu,static}.txt`——emu §1–§4（软加/
//!   上取整/截断三表＋双条全体 V1–V11）、static §1–§4（整函数钉/站位引证/
//!   引用普查/串与浮点常数）。验收向量全部机械引自摘要；勘误 K8（MP 刷新路零
//!   色写）/K9（`FUN_6f053510`＝上取整体，上文「/10」读法作废）/K10（MP 直截断）
//!   以本模块落码形态承接。
//! - **机械/语义转录**：五门连判（0x6f3bb8f0..0x6f3bb93d）→渲染态保存/设置→
//!   懒建（任一条槽空 ⇒ 两槽各重建，单块双条）→修饰求和（FUN_6f46f570 调用站，
//!   逐字段转录沿留＝消费按站序显式输入）→HP 段（存活门 FUN_6f66ea60＋wrapper
//!   位 8 ⇒ 跳；vt+0x12c 生命→软加×2→上取整→截断→缓存 `[+0x248]/[+0x24c]`
//!   无条件先写后比→两对全等短路→`"%u / %u"`→宽门 0.078125（jbe 恰等/无序
//!   保留）→色段 0.6/0.3 两臂→`FUN_6f0bfa30` 刷新路唯一色站）→MP 段（上限门
//!   FUN_6f03ae60(wrapper+0xb8) vs `[0x6fbb81d4]`→现值 FUN_6f03adf0→软加×2→
//!   直截断（无上取整）→缓存 `[+0x250]/[+0x254]`→`"%u / %u"`→宽门；**零色写**，
//!   色恒懒建底色）→渲染态恢复。浮点原语＝`soft_add`（FUN_6f0529d0）/
//!   `soft_ceil`（FUN_6f053510）/`soft_trunc`（＝`soft_f32_to_i32`，FUN_6f052f30）
//!   ——softfloat.rs 单源再导出，零重转录。
//! - **显式未决/UNPROVEN 边界**（消费窗零取证，缺口交取证窗）：修饰求和器
//!   逐字段转录沿留（增补未决①——本窗按站序对承载）；`soft_trunc` −inf 位形
//!   未单证（体 31 条已钉，逐式沿留）；非规范 NaN 载荷经 `soft_ceil` 的恒等性
//!   未单证；测宽 `FUN_6f0c0580`／懒建分配器回值＝显式输入（不建模）；本模块
//!   零屏上 quad（文本/色值＋op 面承载——HUD-W 以来的红线）。
//!
//! 验收＝`tests/battle_hud_e0333d.rs`（emu §1–§4；static §2/§4 行钉）。

use super::{hp_color, life_frac, Portrait, UnitView, UNIT_TAG, ZERO_IMAGE};
pub use crate::world_runtime::softfloat::{soft_add, soft_ceil, soft_f32_to_i32 as soft_trunc};

// ─────────────────────────
// VA 锚与常量（E-0333 增补（HUD-EV4）static §2／§4）
// ─────────────────────────

/// 双条刷新体（＝[`super::BARS_VA`]，调用站宿主 `FUN_6f3a4900`／`FUN_6f3bd260`）。
pub const BARS_BODY_VA: u32 = 0x6f3b_b8c0;
/// 软加 `FUN_6f0529d0`（108 条钉；softfloat.rs `soft_add`）。
pub const SOFT_ADD_VA: u32 = 0x6f05_29d0;
/// 上取整体 `FUN_6f053510`（63 条钉；softfloat.rs `soft_ceil`）。
pub const SOFT_CEIL_VA: u32 = 0x6f05_3510;
/// 截断体 `FUN_6f052f30`（31 条钉；softfloat.rs `soft_f32_to_i32`）。
pub const SOFT_TRUNC_VA: u32 = 0x6f05_2f30;
/// 修饰求和器 `FUN_6f46f570`（438 条钉；E8 恰 6 站＝双条体 0x6f3bbc71＋五宿主）。
pub const AGG_SUM_VA: u32 = 0x6f46_f570;
/// 聚合对象构造体 `FUN_6f37e570`（0x5c 字节浮点槽聚合器；B=[ebp-0xbc] 先、
/// A=[ebp-0x118] 后）。
pub const AGG_CTOR_VA: u32 = 0x6f37_e570;
/// 渲染态保存 `FUN_6f0e3ab0`（6 out）。
pub const RENDER_SAVE_VA: u32 = 0x6f0e_3ab0;
/// 渲染态设置/恢复 `FUN_6f0e3980`（设置形 (0,1,0,1,0,1)；恢复值取自保存槽）。
pub const RENDER_SET_VA: u32 = 0x6f0e_3980;
/// 测宽体 `FUN_6f0c0580`（39 条钉；st0 回值）。
pub const MEASURE_VA: u32 = 0x6f0c_0580;
/// 格式文本写站 `FUN_6f0c1020`（接收者，串原样承载）。
pub const TEXT_WRITE_VA: u32 = 0x6f0c_1020;
/// 条色写站 `FUN_6f0bfa30`（双条体内恰 3 站＝懒建×2＋HP 刷新×1——K8 依据）。
pub const COLOUR_SET_VA: u32 = 0x6f0b_fa30;
/// 宽门阈 `[0x6f994eb8]`＝0.078125（位型 0x3da00000；jbe 含无序）。
pub const WIDTH_LIMIT_VA: u32 = 0x6f99_4eb8;
/// 宽门阈位型。
pub const WIDTH_LIMIT_BITS: u32 = 0x3da0_0000;
/// 宽门阈浮点值。
pub const WIDTH_LIMIT: f32 = 0.078_125;
/// HP 文本格式串 `"%u / %u"` @`0x6f9910e4`（wsprintf，buf 0x28；%u 无符号）。
pub const HP_TEXT_FORMAT_VA: u32 = 0x6f99_10e4;
/// 空串 @`0x6f950d90`（宽门超阈置空）。
pub const EMPTY_STR_VA: u32 = 0x6f95_0d90;
/// HP 缓存现值 `[+0x248]`。
pub const HP_CACHE_CUR_OFF: usize = 0x248;
/// HP 缓存上限 `[+0x24c]`。
pub const HP_CACHE_MAX_OFF: usize = 0x24c;
/// MP 缓存现值 `[+0x250]`。
pub const MP_CACHE_CUR_OFF: usize = 0x250;
/// MP 缓存上限 `[+0x254]`。
pub const MP_CACHE_MAX_OFF: usize = 0x254;
/// MP 现值读 `FUN_6f03adf0`（37 条钉；＝vt+0x12c 体内部读同体）。
pub const MANA_CUR_VA: u32 = 0x6f03_adf0;
/// 懒建分配体 `FUN_6f120628`（Storm #401；单块 0xc4B）。
pub const LAZY_ALLOC_VA: u32 = 0x6f12_0628;
/// 懒建单块字节数。
pub const LAZY_ALLOC_SIZE: u32 = 0xc4;
/// 懒建断言文件串 @`0x6f992dd8`（CPortraitButton.cpp）。
pub const LAZY_FILE_STR_VA: u32 = 0x6f99_2dd8;
/// 懒建①（HP）断言行。
pub const LAZY_ASSERT_LINE_HP: u32 = 0x1b1;
/// 懒建②（MP）断言行。
pub const LAZY_ASSERT_LINE_MP: u32 = 0x1bf;
/// 条渲染构造体 `FUN_6f0bfb10(父帧, 2, 0)`。
pub const LAZY_RENDER_CTOR_VA: u32 = 0x6f0b_fb10;
/// 懒建父帧 `[CGameUI+0x428]`。
pub const LAZY_PARENT_OFF: usize = 0x428;
/// 锚设置体 `FUN_6f0bd8a0`（slot0, 父帧, id6, x, y, 1）。
pub const LAZY_ANCHOR_VA: u32 = 0x6f0b_d8a0;
/// 宽设置体 `FUN_6f0bd960`。
pub const LAZY_WIDTH_SET_VA: u32 = 0x6f0b_d960;
/// 高设置体 `FUN_6f0bd7c0`。
pub const LAZY_HEIGHT_SET_VA: u32 = 0x6f0b_d7c0;
/// 懒建锚 x 位型 0x3e5b851f（0.21437500417232513）。
pub const LAZY_ANCHOR_X_BITS: u32 = 0x3e5b_851f;
/// 懒建 HP 锚 y 位型 0x3ce7d567（0.028300000354647636）。
pub const LAZY_ANCHOR_Y_HP_BITS: u32 = 0x3ce7_d567;
/// 懒建 MP 锚 y 位型 0x3c6147ae（0.013749999925494194）。
pub const LAZY_ANCHOR_Y_MP_BITS: u32 = 0x3c61_47ae;
/// 条宽位型（＝宽门阈同值 0.078125）。
pub const LAZY_BAR_WIDTH_BITS: u32 = 0x3da0_0000;
/// 条高位型 0x3c428f5c（0.011874999850988388）。
pub const LAZY_BAR_HEIGHT_BITS: u32 = 0x3c42_8f5c;
/// HP 条懒建底色 0xff23cd00。
pub const HP_BASE_COLOR: u32 = 0xff23_cd00;
/// MP 条懒建底色 0xffc3dbff（刷新路零色写 ⇒ 色恒此值——K8）。
pub const MP_BASE_COLOR: u32 = 0xffc3_dbff;
/// 材质附加体 `FUN_6f0bffc0`（0xee000000 族旗值）。
pub const LAZY_MATERIAL_VA: u32 = 0x6f0b_ffc0;
/// 材质附加旗位型。
pub const LAZY_MATERIAL_ARG_BITS: u32 = 0xee00_0000;
/// 字体比例 profile 读 `FUN_6f02a2f0`（键 'PortraitStats'；x87 回值）。
pub const FONT_PROFILE_VA: u32 = 0x6f02_a2f0;
/// 字体比例 profile 键串 @`0x6f992e2c`。
pub const FONT_PROFILE_KEY_VA: u32 = 0x6f99_2e2c;
/// 字体解析体 `FUN_6f324ad0('MasterFont', 比例)`。
pub const FONT_RESOLVE_VA: u32 = 0x6f32_4ad0;
/// 'MasterFont' 串 @`0x6f97756c`。
pub const MASTER_FONT_VA: u32 = 0x6f97_756c;
/// 字体＋比例写体 `FUN_6f0c0b40`。
pub const FONT_APPLY_VA: u32 = 0x6f0c_0b40;
/// HP 色块基值（刷新路；[-0x11c] 字节序 B/G/R/A）。
pub const HP_COLOR_BASE: u32 = 0xff00_ff00;

// ─────────────────────────
// D1 输入面与调用记录
// ─────────────────────────

/// 条别（HP＝`[+0x240]`／MP＝`[+0x244]`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarId {
    /// HP 条。
    Hp,
    /// MP 条。
    Mp,
}

impl BarId {
    /// emu 替身/站位域惯用名（V11 建帧序：HP 先 MP 后）。
    pub fn kind(self) -> &'static str {
        match self {
            BarId::Hp => "hp",
            BarId::Mp => "mp",
        }
    }
}

/// 修饰求和器四字段加数（FUN_6f46f570 聚合槽显式输入；逐字段转录沿留＝
/// 增补未决①）。各对按**站序**承载：`.0`＝先站（B 槽），`.1`＝后站（A 槽）——
/// HP 现值 0x6f3bbcca(B+0x38)/0x6f3bbcd7(A+0x38)、HP 上限 0x6f3bbd1e(B+0x40)/
/// 0x6f3bbd2b(A+0x40)、MP 现值 0x6f3bbecd(B+0x3c)/0x6f3bbeda(A+0x3c)、MP 上限
/// 0x6f3bbf1b(B+0x44)/0x6f3bbf28(A+0x44)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarAddends {
    /// HP 现值两加数（软加序）。
    pub hp_cur: (f32, f32),
    /// HP 上限两加数（软加序）。
    pub hp_max: (f32, f32),
    /// MP 现值两加数（软加序）。
    pub mp_cur: (f32, f32),
    /// MP 上限两加数（软加序）。
    pub mp_max: (f32, f32),
}

impl Default for BarAddends {
    fn default() -> Self {
        BarAddends {
            hp_cur: (0.0, 0.0),
            hp_max: (0.0, 0.0),
            mp_cur: (0.0, 0.0),
            mp_max: (0.0, 0.0),
        }
    }
}

/// 刷新核环境面（emu 替身承载域——显式输入，不建模渲染/分配器）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarEnv {
    /// 懒建父帧 `[CGameUI+0x428]`。
    pub parent_frame: u32,
    /// 字体比例（profile 'PortraitStats'；x87 回值，emu 注入 1.0）。
    pub font_scale: f32,
    /// HP 站测宽回值（`FUN_6f0c0580`）。
    pub width_hp: f32,
    /// MP 站测宽回值（`FUN_6f0c0580`）。
    pub width_mp: f32,
    /// 懒建 HP 槽分配回值（`[+0x240]` 写入值）。
    pub alloc_hp_frame: u32,
    /// 懒建 MP 槽分配回值（`[+0x244]` 写入值）。
    pub alloc_mp_frame: u32,
    /// 修饰加数。
    pub addends: BarAddends,
}

impl Default for BarEnv {
    fn default() -> Self {
        BarEnv {
            parent_frame: 0,
            font_scale: 1.0,
            width_hp: 0.0,
            width_mp: 0.0,
            alloc_hp_frame: 0,
            alloc_mp_frame: 0,
            addends: BarAddends::default(),
        }
    }
}

/// 刷新核单位读数面（真字节＝门/存活/量化/截断/软加/色段/生命比例；替身面＝
/// vt 读与 FUN_6f03adf0/6f03ae60 回值——显式输入）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarUnit {
    /// 门③④⑤解析记录面（`None`＝解析空）。
    pub record: Option<UnitView>,
    /// 存活门 FUN_6f66ea60（真字节＝`[unit+0x5c]&0x10000` 门）。
    pub alive: bool,
    /// wrapper 位 8（test byte [esi+0x20], 8——HP 段跳对象与门⑤记录对象分立，
    /// 探针 setup_case 实证）。
    pub hide_hp: bool,
    /// vt+0x12c 生命读（单 out）。
    pub life: f32,
    /// vt+0x130 上限读（单 out）。
    pub max_life: f32,
    /// MP 上限门读 FUN_6f03ae60(wrapper+0xb8)。
    pub mana_gate: f32,
    /// MP 现值读 FUN_6f03adf0。
    pub mana_cur: f32,
    /// MP 上限值读 FUN_6f03ae60(wrapper+0xb8)（文本值）。
    pub mana_max: f32,
}

/// SetUnit 尾段刷新站的 D1 输入集（引擎在 `FUN_6f3bb8c0` 站内自取；产品显式
/// 输入。解析记录/存活门/位 8/法力上限门由 SetUnit 流程同源字段派生——
/// `set_unit` 构造完整 [`BarUnit`]，本面只载剩余环境）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarInputs {
    /// 刷新核环境面。
    pub env: BarEnv,
    /// vt+0x12c 生命读。
    pub life: f32,
    /// vt+0x130 上限读。
    pub max_life: f32,
    /// MP 现值读 `FUN_6f03adf0`。
    pub mana_cur: f32,
}

/// 双条刷新调用记录（序＝指令序；emu 替身序列按 [`BarOp::kind`] 对名）。
#[derive(Debug, Clone, PartialEq)]
pub enum BarOp {
    /// 渲染态保存 `FUN_6f0e3ab0`（6 out；替身承载）。
    RenderSave,
    /// 渲染态设置 `FUN_6f0e3980(0,1,0,1,0,1)`。
    RenderSet,
    /// 条帧懒建（每条一 op；单块双条——两槽任一空 ⇒ 两 op）：alloc 0xc4
    /// （断言 CPortraitButton.cpp 0x1b1/0x1bf）→`FUN_6f0bfb10(父帧,2,0)`→锚
    /// (slot0,父帧,id6,x,y)→宽 0.078125→高 0x3c428f5c→底色（HP 0xff23cd00／
    /// MP 0xffc3dbff）→材质→字体链（'PortraitStats'→'MasterFont'→写）。
    LazyBuild(BarId),
    /// 修饰求和 `FUN_6f46f570(wrapper,&A,&B)`（前置 `FUN_6f37e570`×2 ctor——
    /// B=[ebp-0xbc] 先、A=[ebp-0x118] 后）。
    Aggregate,
    /// 文本写 `FUN_6f0c1020(条, 串)`（wsprintf 产物原样承载；`""`＝宽门置空）。
    Text(BarId, String),
    /// 条色写 `FUN_6f0bfa30(条, dword)`（刷新路仅 HP 站——K8）。
    Colour(BarId, u32),
    /// MP 上限门读 `FUN_6f03ae60(wrapper+0xb8)`（comiss `[0x6fbb81d4]` 前）。
    ManaMaxGate,
    /// MP 现值读 `FUN_6f03adf0`。
    ManaCurRead,
    /// MP 上限值读 `FUN_6f03ae60(wrapper+0xb8)`（文本值）。
    ManaMaxRead,
    /// 渲染态恢复 `FUN_6f0e3980`（值取自保存槽）。
    RenderRestore,
}

impl BarOp {
    /// emu 替身序列名（V2/V3/V7a/V8a 实测列；`None`＝无替身站）。
    pub fn kind(&self) -> Option<&'static str> {
        match self {
            BarOp::RenderSave => Some("save6"),
            BarOp::RenderSet | BarOp::RenderRestore => Some("set6"),
            BarOp::LazyBuild(_) => None,
            BarOp::Aggregate => Some("aggregate"),
            BarOp::Text(..) => Some("text"),
            BarOp::Colour(..) => Some("colour"),
            BarOp::ManaMaxGate | BarOp::ManaMaxRead => Some("mana_max"),
            BarOp::ManaCurRead => Some("mana_cur"),
        }
    }
}

// ─────────────────────────
// D1 刷新核
// ─────────────────────────

/// HP 量化链：`trunc(ceil(life + 加数1 + 加数2))`（软加两站→上取整→截断——
/// 站 0x6f3bbcbc/0x6f3bbcca/0x6f3bbcd7/0x6f3bbce4/0x6f3bbceb）。
fn hp_quant(v: f32, addends: (f32, f32)) -> u32 {
    let s = soft_add(soft_add(v, addends.0), addends.1);
    soft_trunc(soft_ceil(s)) as u32
}

/// MP 量化链：`trunc(v + 加数1 + 加数2)`（软加两站→直截断，无上取整——K10；
/// 站 0x6f3bbea5/0x6f3bbecd/0x6f3bbeda/0x6f3bbee1）。
fn mp_quant(v: f32, addends: (f32, f32)) -> u32 {
    let s = soft_add(soft_add(v, addends.0), addends.1);
    soft_trunc(s) as u32
}

/// 双条刷新 `FUN_6f3bb8c0`：五门连判（任一败 ⇒ 全跳＝零 op）→渲染态保存/设置→
/// 懒建（任一条槽空 ⇒ 两槽各重建）→修饰求和→HP 段→MP 段→渲染态恢复。
/// 缓存 `[+0x248..+0x254]` 无条件先写后比；两对全等 ⇒ 文本/宽门/色段全跳
/// （缓存仍重写）。`%u` 渲染＝u32 无符号（0x80000000 ⇒ "2147483648"）。
pub fn refresh_bars(p: &mut Portrait, unit: &BarUnit, env: &BarEnv, out: &mut Vec<BarOp>) {
    // 门① 忙位（0x6f3bb8f0；V1a——渲染态保存都不到）。
    if p.busy != 0 {
        return;
    }
    // 门② wrapper 空（0x6f3bb8fd；V1b）。
    if p.object == 0 {
        return;
    }
    // 门③ 句柄解析空（0x6f3bb911；V1c）。
    let Some(rec) = unit.record else {
        return;
    };
    // 门④ 'lga+' 标签（0x6f3bb920；V1d）。
    if rec.tag != UNIT_TAG {
        return;
    }
    // 门⑤ 解析记录状态域（0x6f3bb939；V1e——对象＝池解析记录，与 HP 段位 8
    // 测试对象（wrapper）分立）。
    if rec.flags_20 != 0 {
        return;
    }
    out.push(BarOp::RenderSave);
    out.push(BarOp::RenderSet);
    // 懒建（0x6f3bb9a7/0x6f3bb9b0——任一空 ⇒ 两槽各重建；emu V11）。
    if p.hp_frame == 0 || p.mp_frame == 0 {
        out.push(BarOp::LazyBuild(BarId::Hp));
        out.push(BarOp::LazyBuild(BarId::Mp));
        p.hp_frame = env.alloc_hp_frame;
        p.mp_frame = env.alloc_mp_frame;
    }
    // 修饰求和（0x6f3bbc4d/0x6f3bbc58 ctor＋0x6f3bbc71 求和器）。
    out.push(BarOp::Aggregate);
    hp_segment(p, unit, env, out);
    mp_segment(p, unit, env, out);
    out.push(BarOp::RenderRestore);
}

/// HP 段（0x6f3bbc80..0x6f3bbe54）：存活∧位 8 ⇒ 跳（缓存不动，V7a）；否则
/// 量化两链→缓存先写后比→全等短路→文本→宽门→色段（刷新路唯一色站）。
fn hp_segment(p: &mut Portrait, unit: &BarUnit, env: &BarEnv, out: &mut Vec<BarOp>) {
    if unit.alive && unit.hide_hp {
        return;
    }
    let old = p.hp_cache;
    let cur = hp_quant(unit.life, env.addends.hp_cur);
    let max = hp_quant(unit.max_life, env.addends.hp_max);
    p.hp_cache = (cur, max);
    if cur == old.0 && max == old.1 {
        return;
    }
    out.push(BarOp::Text(
        BarId::Hp,
        format!("{} / {}", cur, max),
    ));
    if env.width_hp > WIDTH_LIMIT {
        out.push(BarOp::Text(BarId::Hp, String::new()));
    }
    // 色段（0x6f3bbdbf..0x6f3bbe54；frac＝FUN_6f398ff0 真链＝life_frac）。
    let frac = life_frac(unit.life, unit.max_life);
    out.push(BarOp::Colour(BarId::Hp, hp_color(frac)));
}

/// MP 段（0x6f3bbe6c..0x6f3bbf99）：上限门 ≤0/NaN ⇒ 全跳（V8a/V8b）；量化两链
/// **直截断（无上取整，K10）**→缓存先写后比→全等短路→文本→宽门；**零色写**
/// （K8——色恒懒建底色 0xffc3dbff）。
fn mp_segment(p: &mut Portrait, unit: &BarUnit, env: &BarEnv, out: &mut Vec<BarOp>) {
    out.push(BarOp::ManaMaxGate);
    if !(unit.mana_gate > ZERO_IMAGE) {
        return;
    }
    out.push(BarOp::ManaCurRead);
    let cur = mp_quant(unit.mana_cur, env.addends.mp_cur);
    out.push(BarOp::ManaMaxRead);
    let max = mp_quant(unit.mana_max, env.addends.mp_max);
    let old = p.mp_cache;
    p.mp_cache = (cur, max);
    if cur == old.0 && max == old.1 {
        return;
    }
    out.push(BarOp::Text(
        BarId::Mp,
        format!("{} / {}", cur, max),
    ));
    if env.width_mp > WIDTH_LIMIT {
        out.push(BarOp::Text(BarId::Mp, String::new()));
    }
}
