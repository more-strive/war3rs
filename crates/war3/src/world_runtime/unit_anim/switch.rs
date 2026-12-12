//! 切换回调登记宿主、两切换回调体与每帧泵（E-0336 事实②③；UANIM-3 消费——2026-12-06，对局线）。
//!
//! 证据契约（摘要 B6／C1–C3／D1；I pins；附录 U1／U4／U8／U9 执行读数）：
//! - **读出域**（速度访问体）：速率 `FUN_6f03d9f0`＝记录 `+0xc0` **位级 +0x02800000**（指数域≠0 时；指数域 0 不变）
//!   ＝原始×32；分量 `FUN_6f03d9b0`＝记录 `+0xc4` 原值。记录域写方沿留运行期——作显式输入 [`UnitSide`]。
//! - **走速注册体 `FUN_6f677d50(单位)`**：`[unit+0x1ec]==0` ⇒ `FUN_6f186f60(精灵, [unit+0x300])` 直写（体未登记）、
//!   不挂回调；否则按 `[unit+0x2f8]`～`[unit+0x2fc]` 的 **有序相等**（`ucomiss;lahf;test ah,44h;jp/jnp` 习语——jp 跳 ⇔
//!   非有序相等〔含 NaN〕、jnp 跳 ⇔ 有序相等）登记 **kind7**：相等⇒等速形 `FUN_6f67f1e0`、不等⇒混合形 `FUN_6f67f270`
//!   （上下文＝单位、浮点 −1.0f）。
//! - **切换回调登记宿主**三处（字节块同款）：kind 1 ← `FUN_6f67f540`（经 `FUN_6f18ecb0`）、kind 4 ← `FUN_6f67f510`
//!   （经 `FUN_6f18eb80`）——上下文＝单位、浮点 0.0f；kind 8 按同一习语：速度有序相等 ⇒ 站立回调 `FUN_6f64c6a0`、
//!   不等 ⇒ 行走回调 `FUN_6f64c780`（经 `FUN_6f18edb0`，浮点 0.0f）；随后 `FUN_6f677d50`。一次性登记的再武装＝宿主再调用。
//! - **等速形 `FUN_6f67f1e0`**：`*out=[unit+0x300]`；内层派 kind8（旧包装）返回 5 时：读出 r；`1.0f > r` ⇒ 跳过覆写；
//!   `[unit+0x2f8]` 与 0.0f **有序相等** ⇒ 跳过；否则 `out = r ÷ (FUN_6f185a40(精灵) × [unit+0x2f8])`（`mulss`／`divss`
//!   两步 float32）。
//! - **混合形 `FUN_6f67f270`**：同头；阈值＝`|r−[unit+0x2fc]| ≤ |r−[unit+0x2f8]|`（`comiss/jbe`，非序同走）取 `[unit+0x2fc]`、
//!   否则 `[unit+0x2f8]`；阈值有序等于 0.0f ⇒ 跳过；`out = r ÷ (因子 × 阈值)`（x87 `fmul/fdivr` 一步——以 f64 承载）。
//!   `FUN_6f185a40(精灵)` 语义未登记 ⇒ 显式输入 [`UnitSide::sprite_factor_185a40`]（`None`＝不写覆写、留审计事件）。
//! - **站立切换回调 `FUN_6f64c6a0(单位, edx=&cur, 浮点)`**：先 `[unit+0x1fc]==0x20` ⇒ swim 同步体返值；行进＝
//!   `读出 > 1.0f ∨ |分量| > 0.15f` ⇒ cur≠5 ⇒ `+0x8c(5,0x40,1)`、cur=5 ⇒ 尾段；静止 ⇒ cur=5 ⇒ `+0x8c(4,0,1)`、
//!   cur≠5 ⇒ 尾段。**行走切换回调 `FUN_6f64c780`**：分量门 0.01f；静止 ∧ cur=5 ⇒ 撤 fast(0x11)＋`+0x8c(4,0,1)`；
//!   静止 ∧ cur≠5 ⇒ 尾段；行进 ⇒ `fast = |读出−[unit+0x2fc]| ≤ |读出−[unit+0x2f8]|` 真加／假撤 fast，
//!   〔cur≠5 ∨ 标签表被改变〕⇒ `+0x8c(5,0x40,1)`，否则尾段。
//! - **尾段（两回调同形）**：未发请求 ∧ swim 同步体返真 ⇒ `FUN_6f677dd0(单位)`。
//! - **swim 同步 `FUN_6f64c650`**：`([unit+0x280]>>5)&1` 与「标签表含 'swim'(0x3c)」（查体 `FUN_6f66a710`＝布尔）失配 ⇒
//!   补／撤 0x3c 并返真；同步返假。
//! - **`FUN_6f677dd0(单位)`**：派 kind8（旧包装）返回 cur；`cur≠−2` ⇒ 暂存主标签、`[unit+0x2e0[0]]←cur`、
//!   `FUN_6f6a0ae0(单位, &标签, 数, 0x1000)`、复原主标签。
//! - **每帧泵**＝精灵绘制入口 `FUN_6f182300` 的两派发站（帧推进后、带基段前）：先派 kind7（走速查询——其注册回调
//!   内部再派 kind8），随后派 kind8（已消耗则只回读 cur）。出参预置 kind7 {1.0,1.0,1.0}、kind8 {0,0,0}。
//!
//! 边界（如实，未证处不外推）：三宿主块前的门（vt+0x40 宿主以 `FUN_6f185a50(精灵)` 与 1.0f 的有序相等门走速注册、
//! 以 `[unit+0x1ec]≠0` 门 kind8 块；另两宿主以一域值与 `[0x6fbb81d4]` 的非有序相等进块）由调用方承载——
//! [`UnitAnim::arm_switch`]＝门开后的登记块本体；泵的前置门（`FUN_6f139ae0` 结果≠0 ∨ arg3≠0；支甲另需
//! `arg2 < FUN_6f133600(模型)`）未建模——[`UnitAnim::draw`] 每帧恒派发；`FUN_6f76f9b0` 的倒序站 8→7 为另一宿主，不在本面。

use super::engine::{tag_add, tag_remove, TAG_FAST, TAG_STAND, TAG_SWIM, TAG_WALK};
use super::media::UnitMedia;
use super::ring::{FLAG_KEEP_TAIL_0X1000, FLAG_RANDOM_START};
use super::sprite_event::{
    EventCallback, EventOut, EVENT_KIND_KILL, EVENT_KIND_KILL_AUX, EVENT_KIND_SWITCH,
    EVENT_KIND_WALK_SPEED, EVENT_REISSUE_STOP,
};
use super::{AnimSideEvent, UnitAnim};

/// CUnit 虚表（vt+0x40／+0x1ac＝两登记宿主、+0x8c／+0x90＝两请求槽）。
pub const VT_UNIT: u32 = 0x6fa4_a704;
/// 站立切换回调。
pub const FN_STAND_SWITCH: u32 = 0x6f64_c6a0;
/// 行走切换回调。
pub const FN_WALK_SWITCH: u32 = 0x6f64_c780;
/// 走速注册体。
pub const FN_WALK_SPEED_REGISTER: u32 = 0x6f677_d50;
/// 走速直写体 `FUN_6f186f60`（体未登记）。
pub const FN_WALK_SPEED_DIRECT_WRITE: u32 = 0x6f186_f60;
/// 走速查询·等速形。
pub const FN_SPEED_QUERY_EQUAL: u32 = 0x6f67_f1e0;
/// 走速查询·混合形。
pub const FN_SPEED_QUERY_MIXED: u32 = 0x6f67_f270;
/// swim 同步体。
pub const FN_SWIM_SYNC: u32 = 0x6f64_c650;
/// 切换重发体。
pub const FN_SWITCH_REISSUE: u32 = 0x6f677_dd0;
/// 走速查询覆写臂的因子体 `FUN_6f185a40`（语义未登记）。
pub const FN_SPRITE_FACTOR: u32 = 0x6f18_5a40;
/// 切换回调登记宿主三处：`FUN_6f653220`（订单体尾段）、CUnit vt+0x40＝`FUN_6f673c30`、vt+0x1ac＝`FUN_6f66c930`。
/// （E-0340EV2 ②：`FUN_6f653220`＝CUnit 类型替换 morph/Chaos 实现体定谳——
/// 本表宿主记法维持；登记面见 `unit_attrs::morph_chain_va`。）
pub const SWITCH_HOSTS: [u32; 3] = [0x6f65_3220, 0x6f66_c930, 0x6f67_3c30];
/// 宿主块登记的两击杀回调：(kind, 回调地址)。
pub const HOST_KILL_CALLBACKS: [(u8, u32); 2] = [
    (EVENT_KIND_KILL_AUX, 0x6f67_f540),
    (EVENT_KIND_KILL, 0x6f67_f510),
];
/// 行进判定的速率门 `[0x6f950d8c]`（读出域）。
pub const SWITCH_RATE_GATE: f32 = 1.0;
/// 站立切换回调的分量门 `[0x6fa4d4d8]`。
pub const STAND_VEL_GATE: f32 = 0.15;
/// 行走切换回调的分量门 `[0x6f95be1c]`。
pub const WALK_VEL_GATE: f32 = 0.01;
/// 两切换回调尾段的前提值：`[unit+0x1fc]==0x20`。
pub const F1FC_SWIM_0X20: u32 = 0x20;
/// swim 状态位：`[unit+0x280]` bit5。
pub const F280_SWIM_BIT: u32 = 5;
/// 走速注册体的登记浮点：−1.0f。
pub const WALK_SPEED_REGISTER_FLOAT: f32 = -1.0;
/// `[unit+0x280]` bit4（初始化写入的 `FUN_6f679fd0(记录)` 位；e0336.md 增补（四））。
pub const F280_BIT4_0X10: u32 = 0x10;
/// `[unit+0x280]` bit5（swim 状态位）。
pub const F280_BIT5_0X20: u32 = 0x20;
/// swim 三站的清除掩码（全 .text 83/81 形扫描——e0336.md 增补（四））。
pub const F280_SWIM_CLEAR_MASK_0XDF: u32 = 0xdf;
/// swim bit5 写站宿主三体（R141 面⑤：FUN_6f655820 清站／FUN_6f666d50 查询支／FUN_6f67a860
/// 三入口族——形见 [`SwimWriteStation`]）。
pub const SWIM_WRITE_BODIES: [u32; 3] = [0x6f65_5820, 0x6f66_6d50, 0x6f67_a860];
/// FUN_6f67a860 三独立入口（R141 勘正＝e0336 增补（四）「置+清+置」表述勘正）：
/// 条件置入口／清入口／置入口。
pub const SWIM_ENTRIES_6F67A860: [u32; 3] = [0x6f67_a860, 0x6f67_a874, 0x6f67_a880];
/// FUN_6f655820 的唯一可见进入＝native 臂 `0x6f1db100` 尾跳
/// （`call FUN_6f76e610; mov cl,al; jmp FUN_6f655820`；注册对 edx=串 VA 0x6f96d3bc
/// ='ChooseRandomNPBuilding'、ecx=0x6f1db100——R141 面⑤；语义链存疑＝登记）。
pub const FN_SWIM_NATIVE_ARM: u32 = 0x6f1d_b100;
/// swim 判定量查询体 `FUN_6f631570`（'lga+' 容器旗双位查询组合——见 [`swim_gate_query`]）。
pub const FN_SWIM_GATE_QUERY: u32 = 0x6f63_1570;
/// 容器旗查询原语 `FUN_6f030eb0`（深体未转录＝显式输入沿留）。
pub const FN_CONTAINER_FLAG_QUERY: u32 = 0x6f03_0eb0;
/// 初始化写入体＝单位初始化体 `FUN_6f66c930`（站 0x6f66ce1b/2d/ca7c-daac）。
pub const FN_UNIT_INIT_BODY: u32 = 0x6f66_c930;
/// 初始化写入的类型选择子链（R141 面⑥站序全链：块+0x6c→[unit+0x1fc]→`FUN_6f668680`
/// 选择子查表→`FUN_6f03f510`(容器,N)→[rec+0xa8]→`FUN_6f115350` 高 2 位写）。
pub const SIDE_INIT_TYPE_CHAIN: [u32; 4] = [0x6f66_8680, 0x6f03_f510, 0x6f03_7350, 0x6f11_5350];
/// 块+0x6c 填充体＝`FUN_6f65b3c0(记录)`（类型表项；深体＝FUN_6f17a710 掩码＋
/// [0x6fbec494]/[0x6fbec48c] 表遍历未转录＝显式输入沿留——R141 面⑥）。
pub const FN_SIDE_INIT_TYPE_ENTRY: u32 = 0x6f65_b3c0;
/// 类型选择子表（byte 表，64 项——`side_type_selector` 的查表体；零桥直读与摘要行 1379 全等）。
pub const TYPE_SELECTOR_TABLE_VA: u32 = 0x6f66_86c0;
/// 选择子跳转表（5 项——零桥直读：{a6,94,9a,a0,a6} ⇒ byte→N＝[0,6,4,2,0]；
/// 摘要线性扫「74」＝错位边界伪影）。
pub const TYPE_SELECTOR_JUMP_VA: u32 = 0x6f66_86ac;
/// 初始化写入的 bit4 来源体。
pub const FN_SIDE_INIT_BIT4: u32 = 0x6f67_9fd0;

/// 绘制入口两出参的预置值（0x6f182447／0x6f18245c）：kind7 {1.0,1.0,1.0}、kind8 {0,0,0}（派发只改首字）。
pub const PUMP_PRESET: [EventOut; 2] = [
    EventOut {
        words: [0x3f80_0000; 3],
    },
    EventOut { words: [0; 3] },
];

/// 单位侧输入面（记录域与单位字段的写方沿留运行期——显式输入）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UnitSide {
    /// `[unit+0x1ec]`（走速注册体门：0 ⇒ 直写支）。
    pub f1ec: u32,
    /// `[unit+0x1fc]`（两切换回调尾段前提：==0x20）。
    pub f1fc: u32,
    /// `[unit+0x280]`（bit5＝swim 状态位）。
    pub f280: u32,
    /// `[unit+0x2f8]`：等速判据一侧／混合阈值低值。
    pub f2f8: f32,
    /// `[unit+0x2fc]`：等速判据另一侧／混合阈值高值。
    pub f2fc: f32,
    /// `[unit+0x300]`：走速查询默认值（直写支的直写实参）。
    pub f300: f32,
    /// 'lga' 记录 `+0xc0`（速率，存储域＝÷32）。
    pub lga_rate_c0: f32,
    /// 'lga' 记录 `+0xc4`（速度分量）。
    pub lga_vel_c4: f32,
    /// `FUN_6f185a40(精灵)` 因子（语义未登记）：`None`＝不写覆写、留审计事件。
    pub sprite_factor_185a40: Option<f32>,
}

/// 速率读出 `FUN_6f03d9f0`：记录 `+0xc0` 位级 +0x02800000（指数域≠0 时；指数域 0〔零／非规格化〕不变）。
pub fn rate_readout(stored: f32) -> f32 {
    let bits = stored.to_bits();
    f32::from_bits(bits.wrapping_add(if bits & 0x7f80_0000 != 0 {
        0x0280_0000
    } else {
        0
    }))
}

/// `ucomiss; lahf; test ah,0x44` 习语的相等性判定：jnp 跳 ⇔ 有序相等（NaN 不等；±0 相等）。
///
/// `test ah,0x44` 取 ZF∪PF 后自行重算奇偶：结果 0 位或 2 位（非序：ZF=PF=CF=1 ⇒ 0x44）⇒ 偶 ⇒ jp 跳；
/// 仅 ZF（相等）⇒ 1 位 ⇒ 奇 ⇒ jnp 跳。即 jp ⇔ 非有序相等。
pub fn ordered_equal(a: f32, b: f32) -> bool {
    a == b
}

/// `FUN_6f66c930` 初始化写入的来源面（E-0336 增补 UANIM-EV6 面⑤ C-EV6-5 终裁——推翻 R141「帧栈残留」与
/// R124「缺省零近似」：四字段均由 `UnitData.slk`/`UnitUI.slk` 经 [`super::init_slk::UnitInitTable`] 确定性填充，
/// 仅 `unit_id` 未命中类型表时退 `0`/`0.0f`）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SideInitSources {
    /// init 块 `+0x184`（→ `[unit+0x2f8]`；站 `0x6f66ce1b`）← `FUN_6f65aea0@0x6f65b0ad fstp` ← `UnitUI.slk` `"walk"`（`FUN_6f680d40`）。
    pub block_184: f32,
    /// init 块 `+0x188`（→ `[unit+0x2fc]`；站 `0x6f66ce27`）← `FUN_6f65aea0@0x6f65b0bc fstp` ← `UnitUI.slk` `"run"`（`FUN_6f6786e0`）。
    pub block_188: f32,
    /// init 块 `+0x6c`（→ `[unit+0x1fc]`；站 `0x6f66cda7..cdac`）← `FUN_6f65aea0@0x6f65b00b` ← `UnitData.slk` `"movetp"`（`FUN_6f65b3c0`）。
    pub block_6c: u32,
    /// `FUN_6f679fd0(记录)` 读数（→ `[unit+0x280]` bit4；站 `0x6f66ca02`）← `UnitUI.slk` `"scaleBull"`（int≠0）。
    pub bit4_set: bool,
}

/// `[unit+0x280]` bit5 的 swim 写站全集（**R141 面⑤勘正形**——v3 体转录；e0336.md 增补（四）
/// 旧读法「FUN_666d50＝置+清／FUN_67a860＝置+清+置」退役＝表述勘正）。
///
/// 触发形（R141 面⑤定谳，调用方沿留——不造生产调用方）：[`SwimWriteStation::QueryBranch6f666d50`]
/// ＝**每读出**（FUN_666d50 相机管理器域读出原语 36 E8 方广泛调用，swim 同步泵挂在读出站）；
/// [`SwimWriteStation::Clear6f655820`]＝native 臂 [`FN_SWIM_NATIVE_ARM`] 尾跳（注册名
/// 'ChooseRandomNPBuilding'，语义链存疑＝登记）；三入口族＝运行期间接面（零 E8/零 imm32/
/// 零 dword＝调用方沿留）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwimWriteStation {
    /// `FUN_6f655820` 清站：体 0x590 站 0x6f655db0 `and 0xDF`（唯一可见进入＝native 臂尾跳）。
    Clear6f655820,
    /// `FUN_6f666d50` 0x142 支（站 0x6f666e89 `call FUN_6f631570; test eax; je 清`）：
    /// 查询≠0 ⇒ `or 0x20`（站 0x6f666e92）、==0 ⇒ `and 0xDF`（站 0x6f666e9b）。
    QueryBranch6f666d50 {
        /// `FUN_6f631570` 返值≠0（组合读数见 [`swim_gate_query`]——容器旗显式输入）。
        query_nonzero: bool,
    },
    /// `FUN_6f67a860` 条件置入口（`cmp [ebp+8],0; je 0x6f67a874`）：arg≠0 ⇒ `or 0x20`
    /// （站 0x6f67a869）、arg==0 ⇒ 落入清入口。
    CondEntry6f67a860 {
        /// 栈参≠0。
        arg_nonzero: bool,
    },
    /// `FUN_6f67a874` 清入口：`and 0xffffffdf`（ret 4）。
    ClearEntry6f67a874,
    /// `FUN_6f67a880` 置入口：`or 0x20`（ret）。
    SetEntry6f67a880,
}

/// `FUN_6f631570`＝'lga+' 容器旗双位查询组合（swim 判定量）：
/// 首查询 `FUN_6f030eb0(容器,&x,2,0)`（旗 2）、次查询 `FUN_6f030eb0(容器,&x,0x40,0)`（旗 0x40），
/// **返 1 ⇔ 首查询≠0 ∧ 次查询==0**（v3 体 dump 0x6f631594..9d：`test esi; je 出口;
/// test eax; jne 出口; mov eax,1`）。
///
/// 勘误候选（归 E-0336 归属窗复核）：e0336.md §(五) prose「esi==0 ∧ eax≠0 返 1」（＝位 2 清∧
/// 位 0x40 置）与体 dump **反极性**——本窗按体 dump 落码（手抄读法让位字节转录）。
/// 容器＝`[unit+0x164]`（产品无承载）＋`FUN_6f030eb0` 深体未转录 ⇒ 两查询读数显式输入。
pub fn swim_gate_query(bit2_query_nonzero: bool, bit40_query_nonzero: bool) -> bool {
    bit2_query_nonzero && !bit40_query_nonzero
}

/// 类型选择子 byte→N 映射（跳转表 `0x6f6686ac` 5 项零桥直读：
/// entry = {0x6f6686a6(N=0), 0x6f668694(N=6), 0x6f66869a(N=4), 0x6f6686a0(N=2), 0x6f6686a6(N=0)}）。
pub const SELECTOR_BYTE_TO_N: [u32; 5] = [0, 6, 4, 2, 0];

/// 类型选择子 64 项 byte 表（`0x6f6686c0` 直读；id15→2、id31→3、余大分 4/0/1——摘要行 1379 全等）。
pub const TYPE_SELECTOR_TABLE: [u8; 64] = [
    0, 1, 4, 0, 4, 4, 4, 0, 4, 4, 4, 4, 4, 4, 4, 2, // 0..15
    4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 3, // 16..31
    4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, // 32..47
    4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 0, // 48..63
];

/// `FUN_6f668680` 全模型（类型表项→选择子 N）：`dec ecx; cmp 0x3f; ja→N=0`（项 0/越界 ⇒ 0）；
/// `movzx eax, byte [ecx-1+表]`；`jmp [byte*4+跳转表]` ⇒ N∈{0,2,4,6}（byte→N 见
/// [`SELECTOR_BYTE_TO_N`]）。
///
/// 输入 `type_entry`＝init 块+0x6c（`FUN_6f65b3c0(记录)` 类型表项——显式输入，深体沿留）。
pub fn side_type_selector(type_entry: u32) -> u32 {
    if type_entry == 0 || type_entry > 64 {
        return 0;
    }
    SELECTOR_BYTE_TO_N[TYPE_SELECTOR_TABLE[(type_entry - 1) as usize] as usize]
}

/// `FUN_6f115350` 写形（移动记录+0x88 高 2 位）：`[rec+0x88] = ([rec+0x88]&0x3fffffff) |
/// ((slot&0xff)<<30)`（体转录；slot＝`FUN_6f03f510` 的 `N>>1` 槽直通——`FUN_6f037350`
/// callee 不清栈形）。`FUN_6f115350` 头段另有 `FUN_6f114e90(this,−1,1,0,1)` 调用＝未钉只登记；
/// 池解析（`FUN_6f037350`/`[rec+0xa8]`）＝显式输入沿留（'lga+' 池产品无承载）。
pub fn movement_record_apply_slot(rec_88: u32, slot: u32) -> u32 {
    (rec_88 & 0x3fff_ffff) | ((slot & 0xff) << 30)
}

impl UnitSide {
    /// 初始化写入（`FUN_6f66c930`；站 `0x6f66ce1b/27/ca02/cda7..cdac`；EV6 面⑤ C-EV6-5）：
    /// `[unit+0x2f8]`←`UnitUI.slk` `"walk"`（`blk+0x184`）、`[unit+0x2fc]`←`UnitUI.slk` `"run"`（`blk+0x188`）、
    /// `[unit+0x1fc]`←`UnitData.slk` `"movetp"`（`blk+0x6c`）、`[unit+0x280]` bit4←`UnitUI.slk` `"scaleBull"`。
    /// 真值由 [`super::init_slk::UnitInitTable`] 供给（仅未命中类型表时退 `0`/`0.0f`）。
    pub fn apply_side_init(&mut self, src: &SideInitSources) {
        self.f2f8 = src.block_184;
        self.f2fc = src.block_188;
        self.f1fc = src.block_6c;
        if src.bit4_set {
            self.f280 |= F280_BIT4_0X10;
        } else {
            self.f280 &= !F280_BIT4_0X10;
        }
    }

    /// swim bit5 写站纯函数（R141 面⑤勘正形——e0336d 摘要 v3 体转录；触发形见
    /// [`SwimWriteStation`] 文档，显式触发输入，不造调用方）。
    pub fn apply_swim_write_station(&mut self, station: SwimWriteStation) {
        match station {
            SwimWriteStation::Clear6f655820 => {
                self.f280 &= !F280_SWIM_CLEAR_MASK_0XDF;
            }
            SwimWriteStation::QueryBranch6f666d50 { query_nonzero } => {
                if query_nonzero {
                    // 站 0x6f666e92：or [esi+0x280],0x20。
                    self.f280 |= F280_BIT5_0X20;
                } else {
                    // 站 0x6f666e9b：and [esi+0x280],0xffffffdf。
                    self.f280 &= !F280_SWIM_CLEAR_MASK_0XDF;
                }
            }
            SwimWriteStation::CondEntry6f67a860 { arg_nonzero } => {
                if arg_nonzero {
                    // 站 0x6f67a869：or 0x20 后 ret 4。
                    self.f280 |= F280_BIT5_0X20;
                } else {
                    // je 0x6f67a874：落入清入口。
                    self.f280 &= !F280_SWIM_CLEAR_MASK_0XDF;
                }
            }
            SwimWriteStation::ClearEntry6f67a874 => {
                self.f280 &= !F280_SWIM_CLEAR_MASK_0XDF;
            }
            SwimWriteStation::SetEntry6f67a880 => {
                self.f280 |= F280_BIT5_0X20;
            }
        }
    }

    /// 每读出触发形接线（`FUN_6f666d50` 0x142 支）：读出原语每次读出 → `FUN_6f631570` 查询
    /// →置/清 bit5。两查询读数（`FUN_6f030eb0` 旗 2／旗 0x40）显式输入——'lga+' 容器旗产品
    /// 无承载（R124「只登记不落」维持）。返回 `FUN_6f631570` 组合读数。
    pub fn swim_readout_write(&mut self, bit2_nonzero: bool, bit40_nonzero: bool) -> bool {
        let gate = swim_gate_query(bit2_nonzero, bit40_nonzero);
        self.apply_swim_write_station(SwimWriteStation::QueryBranch6f666d50 {
            query_nonzero: gate,
        });
        gate
    }
}

impl UnitAnim {
    /// 走速注册体 `FUN_6f677d50(单位)`。
    pub fn register_walk_speed(&mut self) {
        if self.side.f1ec == 0 {
            // FUN_6f186f60(精灵, [unit+0x300]) 直写——体未登记，只留审计事件。
            self.side_events.push(AnimSideEvent::WalkSpeedDirectWrite(
                self.side.f300.to_bits(),
            ));
            return;
        }
        let callback = if ordered_equal(self.side.f2f8, self.side.f2fc) {
            EventCallback::SpeedQueryEqual
        } else {
            EventCallback::SpeedQueryMixed
        };
        self.register_event(EVENT_KIND_WALK_SPEED, callback, WALK_SPEED_REGISTER_FLOAT);
    }

    /// 切换回调登记宿主块本体（三宿主同款字节块；块前的门由调用方承载）：kind 1／kind 4 两击杀回调（地址身份登记）、
    /// kind 8 按速度有序相等习语登记站立／行走回调、走速注册。一次性登记的再武装＝再调用本入口。
    pub fn arm_switch(&mut self) {
        for (kind, callback) in HOST_KILL_CALLBACKS {
            self.register_event(kind, EventCallback::Opaque(callback), 0.0);
        }
        let callback = if ordered_equal(self.side.f2f8, self.side.f2fc) {
            EventCallback::StandSwitch
        } else {
            EventCallback::WalkSwitch
        };
        self.register_event(EVENT_KIND_SWITCH, callback, 0.0);
        self.register_walk_speed();
    }

    /// 每帧泵：绘制入口的两派发站——先 kind7（走速查询，其回调内部再派 kind8）后 kind8。
    /// 返回两出参（首字＝记录 cur；后两字＝绘制入口的预置值 [`PUMP_PRESET`]）。
    pub fn pump(&mut self, media: &UnitMedia) -> [EventOut; 2] {
        let mut out = PUMP_PRESET;
        out[0].words[0] = self.dispatch_event(media, EVENT_KIND_WALK_SPEED).out.words[0];
        out[1].words[0] = self.dispatch_event(media, EVENT_KIND_SWITCH).out.words[0];
        out
    }

    /// 走速查询·等速形 `FUN_6f67f1e0(单位, edx=&out)`。
    pub(super) fn speed_query_equal(&mut self, media: &UnitMedia) -> f32 {
        let out = self.side.f300;
        if self.dispatch_event_cur(media, EVENT_KIND_SWITCH) != TAG_WALK as i32 {
            return out;
        }
        let r = rate_readout(self.side.lga_rate_c0);
        if SWITCH_RATE_GATE > r || ordered_equal(self.side.f2f8, 0.0) {
            return out;
        }
        match self.side.sprite_factor_185a40 {
            Some(factor) => r / (factor * self.side.f2f8),
            None => {
                self.side_events
                    .push(AnimSideEvent::SpeedOverrideUnmodelled);
                out
            }
        }
    }

    /// 走速查询·混合形 `FUN_6f67f270(单位, edx=&out)`。
    pub(super) fn speed_query_mixed(&mut self, media: &UnitMedia) -> f32 {
        let out = self.side.f300;
        if self.dispatch_event_cur(media, EVENT_KIND_SWITCH) != TAG_WALK as i32 {
            return out;
        }
        let r = rate_readout(self.side.lga_rate_c0);
        if SWITCH_RATE_GATE > r {
            return out;
        }
        let (lo, hi) = (self.side.f2f8, self.side.f2fc);
        let threshold = if (r - hi).abs() > (r - lo).abs() {
            lo
        } else {
            hi
        };
        if ordered_equal(threshold, 0.0) {
            return out;
        }
        match self.side.sprite_factor_185a40 {
            // x87 `fmul [阈值]; fdivr [读出]`：积在扩展精度下精确（两 float32 之积 ≤ 48 位），商一步取整到 float32。
            Some(factor) => (f64::from(r) / (f64::from(factor) * f64::from(threshold))) as f32,
            None => {
                self.side_events
                    .push(AnimSideEvent::SpeedOverrideUnmodelled);
                out
            }
        }
    }

    /// swim 同步体 `FUN_6f64c650(单位)`：状态位与标签表 0x3c 失配 ⇒ 补／撤并返真；同步返假。
    pub fn swim_sync(&mut self) -> bool {
        let bit = (self.side.f280 >> F280_SWIM_BIT) & 1 == 1;
        if self.tags.contains(&TAG_SWIM) == bit {
            return false;
        }
        if bit {
            tag_add(&mut self.tags, TAG_SWIM);
        } else {
            tag_remove(&mut self.tags, TAG_SWIM);
        }
        true
    }

    /// 切换重发体 `FUN_6f677dd0(单位)`：派 kind8 返回 cur；`cur≠−2` ⇒ 以 cur 暂代主标签经漏斗以旗 0x1000 重发
    /// （保队换头——不扰动队列其余），复原主标签。
    pub fn reissue_switch(&mut self, media: &UnitMedia) {
        let cur = self.dispatch_event_cur(media, EVENT_KIND_SWITCH);
        if cur == EVENT_REISSUE_STOP {
            return;
        }
        let saved = self.tags.first().copied();
        if let Some(main) = self.tags.first_mut() {
            *main = cur as u32;
        }
        self.funnel(media, FLAG_KEEP_TAIL_0X1000);
        if let (Some(main), Some(saved)) = (self.tags.first_mut(), saved) {
            *main = saved;
        }
    }

    /// 站立切换回调 `FUN_6f64c6a0(单位, edx=&cur, 浮点)`。`cur`＝回调可见的局部 cur；返回是否发了槽请求。
    pub fn stand_switch(&mut self, media: &UnitMedia, cur: i32) -> bool {
        let mut synced = false;
        if self.side.f1fc == F1FC_SWIM_0X20 {
            synced = self.swim_sync();
        }
        let rate = rate_readout(self.side.lga_rate_c0);
        let moving = rate > SWITCH_RATE_GATE || self.side.lga_vel_c4.abs() > STAND_VEL_GATE;
        let walk = TAG_WALK as i32;
        let issued = if moving {
            if cur == walk {
                false
            } else {
                self.slot_8c(media, TAG_WALK, FLAG_RANDOM_START, 1);
                true
            }
        } else if cur == walk {
            self.slot_8c(media, TAG_STAND, 0, 1);
            true
        } else {
            false
        };
        if !issued && synced {
            self.reissue_switch(media);
        }
        issued
    }

    /// 行走切换回调 `FUN_6f64c780(单位, edx=&cur, 浮点)`。返回是否发了槽请求。
    pub fn walk_switch(&mut self, media: &UnitMedia, cur: i32) -> bool {
        let mut synced = false;
        if self.side.f1fc == F1FC_SWIM_0X20 {
            synced = self.swim_sync();
        }
        let rate = rate_readout(self.side.lga_rate_c0);
        let moving = rate > SWITCH_RATE_GATE || self.side.lga_vel_c4.abs() > WALK_VEL_GATE;
        let walk = TAG_WALK as i32;
        let issued = if !moving {
            if cur != walk {
                false
            } else {
                tag_remove(&mut self.tags, TAG_FAST);
                self.slot_8c(media, TAG_STAND, 0, 1);
                true
            }
        } else {
            // fast = |读出−[unit+0x2fc]| ≤ |读出−[unit+0x2f8]|：真则加 fast、否则撤。
            let fast = !((rate - self.side.f2fc).abs() > (rate - self.side.f2f8).abs());
            let changed = if fast {
                tag_add(&mut self.tags, TAG_FAST)
            } else {
                tag_remove(&mut self.tags, TAG_FAST)
            };
            if cur != walk || changed {
                self.slot_8c(media, TAG_WALK, FLAG_RANDOM_START, 1);
                true
            } else {
                false
            }
        };
        if !issued && synced {
            self.reissue_switch(media);
        }
        issued
    }
}
