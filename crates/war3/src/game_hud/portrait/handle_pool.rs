//! `'lga+'` 句柄池解析、相机通道回调、选择→脏链与信息面板分派（E-0333 增补
//! Q-B／契约 C6 消费；HUD-W2 纯消费写码窗，2026-12-06；零 REA job）。
//!
//! - **句柄解析体 `FUN_6f037350`**（47 条整钉；emu §2 七例）：池单例
//!   `[0x6fbe40a8]`＝`{+0xc 低表, +0x1c 低界, +0x2c 负表, +0x3c 负界}`。
//!   低路（ecx≥0）：越界（≥低界）或槽值≠−2 ⇒ 0；负路（ecx<0）：idx=ecx&
//!   0x7fffffff，越界（≥负界）或槽值≠−2 ⇒ 0（**两路槽值面同向——须 ==−2
//!   方继续**；汇编 je/jne 极性相反而行为同向，本窗按 47 条钉体逐句解码
//!   定谳，emu §2 七例全合）；条目＝`[表+i×8+4]`；命中＝条目≠0 ∧
//!   `[条目+0x18]==edx`（类型标签）⇒ 回条目，否则 0。**`[条目+0x18]`＝类型
//!   标签槽；对象自身 `[obj+0xc]=='lga+'`＝同一句柄系统的类型标签域**。
//! - **三字段域归属**（增补 Q-B）：`[wrapper+0x20]`＝单位状态位域
//!   （`IsUnitHidden`=&1，E-0259④ 同域；SetUnit 位 8 门）；`[wrapper+0x5c]&
//!   0x100`＝呈现抑制位域（E-0259 抑制门③同域）⇒ 清肖像；`[对象+0x20]≠0`
//!   ⇒ 不动（位级语义未逐位，域归属已证）。
//! - **相机通道回调**：`FUN_6f3a7760`（通道 6，29 条）＝解析
//!   `([wrapper+0xc],[wrapper+0x10])`→`[obj+0xc]=='lga+'`→`[obj+0x20]==0`→
//!   `FUN_6f6a0d30(wrapper)`→`FUN_6f18ead0(obj, 6)`→`[out]=eax`；
//!   `FUN_6f3a77b0`（通道 5，70 条）＝同门＋前置变体查询 `FUN_6f57b710`→
//!   `FUN_6f46f440`（非 0 ⇒ `[变体+0xa8]` 覆盖缺省 `[esi+0x30]`）→
//!   `FUN_6f18ead0(obj, 5)`。变体键的使用面＝op 记录（通道 5 覆盖缺省）。
//! - **选择→脏链**（只落调用序与字节门）：写方 `FUN_6f354fc0`（7 条；置
//!   `[CGameUI+0x26c]`）E8 调用站 30（选择事件源全集，0x6f23/24/25/34/35/38/
//!   39/3c 带）；消费体 `FUN_6f352bf0`（E8/E9 零、dword 恰 1＝.rdata 帧回调
//!   表站 `0x6f98c418`——每帧 handler 表注册进入，邻槽含 `FUN_6f0a22b0`＝
//!   CMinimap Update）；肖像总调度 `FUN_6f34e780`（恰 2 站：`FUN_6f352bf0`＋
//!   `FUN_6f3b4e60`）。
//! - **信息面板 Detail 分派 `FUN_6f3ad030`**（366 条；E8 恰 1 站＝
//!   `FUN_6f3a9d20`、dword 0）：五处 `FUN_6f3b1220` 调用索引＝**5/6/3/2/1**
//!   （Item/Destructable/Cargo/Building/Unit）；`'DisplayEnemyInventory'`
//!   （Misc，全档恰 1 串@0x6f98ea34）门＝`[world+0x334]`≠0；单位 `+0x5c` 位
//!   0x2000000/0x4000000 门。图标 Update `FUN_6f399720`/`FUN_6f3997c0` 各恰
//!   3 站（`FUN_6f39a510`／`FUN_6f3ac790`〔tooltip 邻体〕／`FUN_6f3b5010`）。
//!
//! 验收＝`tests/battle_hud_e0333b.rs`（portrait-emu §2；portrait-static §1–§3）。

use super::{CALLBACK5_VA, CALLBACK6_VA, UNIT_TAG, VARIANT_QUERY_VA};

/// 池单例 `[0x6fbe40a8]`（`resources::AGILE_HANDLE_TABLE_VA` 同单元——AGILE
/// 通用对象系统）。
pub const POOL_VA: u32 = 0x6fbe_40a8;
/// 解析体 `FUN_6f037350`（`super::RESOLVE_VA` 同值）。
pub const RESOLVE_BODY_VA: u32 = super::RESOLVE_VA;
/// 池低表槽 `+0xc`／低界 `+0x1c`。
pub const POOL_LOW_TABLE_OFF: usize = 0xc;
/// 池低界槽。
pub const POOL_LOW_BOUND_OFF: usize = 0x1c;
/// 池负表槽 `+0x2c`／负界 `+0x3c`（idx＝句柄&0x7fffffff）。
pub const POOL_NEG_TABLE_OFF: usize = 0x2c;
/// 池负界槽。
pub const POOL_NEG_BOUND_OFF: usize = 0x3c;
/// 槽有效标记（两路同向：槽≠−2 ⇒ 0；汇编 je/jne 极性相反）。
pub const SLOT_VALID: i32 = -2;
/// 条目类型标签槽 `[条目+0x18]`。
pub const ENTRY_TAG_OFF: usize = 0x18;
/// 条目步距 `×8`（`[表+i×8]`＝槽、`[表+i×8+4]`＝条目）。
pub const ENTRY_STRIDE: usize = 8;

/// 相机回调门链体（通道 6）`FUN_6f3a7760`（`super::CALLBACK6_VA` 同值）。
pub const CAM_CB6_VA: u32 = CALLBACK6_VA;
/// 相机回调门链体（通道 5）`FUN_6f3a77b0`。
pub const CAM_CB5_VA: u32 = CALLBACK5_VA;
/// 通道读体 `FUN_6f18ead0(obj, 通道)`。
pub const CHANNEL_READ_VA: u32 = 0x6f18_ead0;
/// 回调门前置体 `FUN_6f6a0d30(wrapper)`（两回调同门尾）。
pub const CB_GATE_VA: u32 = 0x6f6a_0d30;
/// 变体查询前置 `FUN_6f57b710`（→`FUN_6f46f440`）。
pub const VARIANT_QUERY_PRE_VA: u32 = 0x6f57_b710;
/// 变体查询体 `FUN_6f46f440`（`super::VARIANT_QUERY_VA` 同值；体未证）。
pub const VARIANT_QUERY_BODY_VA: u32 = VARIANT_QUERY_VA;
/// 变体键槽 `[变体+0xa8]`（非 0 覆盖缺省 `[esi+0x30]`）。
pub const VARIANT_KEY_OFF: usize = 0xa8;
/// 缺省键槽 `[esi+0x30]`。
pub const DEFAULT_KEY_OFF: usize = 0x30;

/// 脏标志写方 `FUN_6f354fc0`（置 `[CGameUI+0x26c]`；E8 调用站 30）。
pub const DIRTY_SET_VA: u32 = 0x6f35_4fc0;
/// CGameUI 脏标志槽 `+0x26c`。
pub const CGAMEUI_DIRTY_OFF: u32 = 0x26c;
/// 脏链消费体 `FUN_6f352bf0`（E8/E9 零；dword 恰 1）。
pub const DIRTY_POLL_VA: u32 = 0x6f35_2bf0;
/// 帧回调表站（.rdata）`0x6f98c418`（消费体唯一 dword 引用；邻槽含 CMinimap
/// Update `FUN_6f0a22b0`）。
pub const FRAME_CALLBACK_TABLE_SITE: u32 = 0x6f98_c418;
/// 帧回调表邻槽：CMinimap Update。
pub const FRAME_CALLBACK_NEIGHBOR: u32 = 0x6f0a_22b0;
/// 肖像总调度 `FUN_6f34e780`（恰 2 站）。
pub const PORTRAIT_SCHED_VA: u32 = 0x6f34_e780;
/// 肖像总调度第二宿主 `FUN_6f3b4e60`。
pub const PORTRAIT_SCHED_OTHER_VA: u32 = 0x6f3b_4e60;
/// 脏链写方调用站数（静态钉值：选择事件源全集 30 站）。
pub const DIRTY_SET_CALLERS: usize = 30;
/// 脏链写方调用站宿主带前缀（0x6f23/24/25/34/35/38/39/3c）。
pub const DIRTY_SET_CALLER_BANDS: [u32; 8] = [
    0x6f23, 0x6f24, 0x6f25, 0x6f34, 0x6f35, 0x6f38, 0x6f39, 0x6f3c,
];

/// 信息面板 Detail 分派体 `FUN_6f3ad030`（E8 恰 1 站、dword 0）。
pub const DETAIL_DISPATCH_VA: u32 = 0x6f3a_d030;
/// 分派体唯一宿主＝信息面板总刷新 `FUN_6f3a9d20`。
pub const PANEL_REFRESH_VA: u32 = 0x6f3a_9d20;
/// 五站 Detail 索引（`FUN_6f3b1220` 调用序）：Item/Destructable/Cargo/Building/Unit。
pub const DETAIL_INDICES: [u32; 5] = [5, 6, 3, 2, 1];
/// Detail 切换体 `FUN_6f3b1220`（`super::SWITCH_DETAIL_VA` 同值）。
pub const DETAIL_SWITCH_VA: u32 = super::SWITCH_DETAIL_VA;
/// `'DisplayEnemyInventory'` 串（Misc；全档恰 1@.rdata）。
pub const ENEMY_INVENTORY_KEY_VA: u32 = 0x6f98_ea34;
/// 敌方物品栏门槽 `[world+0x334]`。
pub const ENEMY_INVENTORY_GATE_OFF: u32 = 0x334;
/// 单位 `+0x5c` 门位（分派体内两门）。
pub const UNIT_FLAG_BITS: [u32; 2] = [0x0200_0000, 0x0400_0000];
/// 图标 Update 体 A `FUN_6f399720`（恰 3 站）。
pub const ICON_UPDATE_A_VA: u32 = 0x6f39_9720;
/// 图标 Update 体 B `FUN_6f3997c0`（恰 3 站）。
pub const ICON_UPDATE_B_VA: u32 = 0x6f39_97c0;
/// 图标 Update 三宿主。
pub const ICON_UPDATE_HOSTS: [u32; 3] = [0x6f39_a510, 0x6f3a_c790, 0x6f3b_5010];

/// 句柄池消费面（低/负两表各为 `(槽值, 条目)` 对；条目标签由 `entry_tag`
/// 解析闭包承载——内存模型面）。
#[derive(Debug, Clone, Copy)]
pub struct HandlePool<'a> {
    /// 低表（`[pool+0xc]`）。
    pub low: &'a [(i32, u32)],
    /// 低界（`[pool+0x1c]`）。
    pub low_bound: usize,
    /// 负表（`[pool+0x2c]`）。
    pub neg: &'a [(i32, u32)],
    /// 负界（`[pool+0x3c]`）。
    pub neg_bound: usize,
}

/// 句柄解析体 `FUN_6f037350(ecx=句柄, edx=标签)`。两路：越界或槽值≠−2 ⇒ 0；
/// 条目＝`[表+i×8+4]`；命中＝条目≠0 ∧ `[条目+0x18]==标签`。
pub fn resolve(pool: &HandlePool, entry_tag: impl Fn(u32) -> u32, handle: u32, tag: u32) -> u32 {
    let negative = (handle as i32) < 0;
    let (table, bound, idx) = if negative {
        (pool.neg, pool.neg_bound, (handle & 0x7fff_ffff) as usize)
    } else {
        (pool.low, pool.low_bound, handle as usize)
    };
    if idx >= bound {
        return 0;
    }
    let Some(&(slot, entry)) = table.get(idx) else {
        return 0;
    };
    if slot != SLOT_VALID || entry == 0 || entry_tag(entry) != tag {
        return 0;
    }
    entry
}

/// 相机回调调用记录面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CamCbOp {
    /// 句柄解析 `FUN_6f037350([wrapper+0xc], [wrapper+0x10])`。
    Resolve(u32, u32),
    /// 变体查询前置（通道 5 独有；`FUN_6f57b710`→`FUN_6f46f440`）。
    VariantQuery,
    /// 回调门前置 `FUN_6f6a0d30(wrapper)`。
    Gate(u32),
    /// 通道读 `FUN_6f18ead0(obj, 通道)`（缺省键面：`[esi+0x30]`；通道 5 非 0
    /// 变体键覆盖——`variant`＝`Some([变体+0xa8])`）。
    ChannelRead(u32, u32, Option<u32>),
    /// `[out]=eax`（写值＝通道读回值；模型不造通道语义）。
    WriteOut,
}

/// 相机回调 wrapper 消费面（wrapper 标识＋`[wrapper+0xc]`/`[+0x10]` 句柄对）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CamCbWrapper {
    /// wrapper 标识（门前置实参面）。
    pub id: u32,
    /// 句柄对。
    pub handle_pair: (u32, u32),
}

/// 相机通道回调（通道 6）`FUN_6f3a7760`：解析→`'lga+'` 标签→`[obj+0x20]==0`
/// →门前置→通道读→`[out]=eax`。`obj_tag`/`obj_flags20`＝解析回值对象的消费
/// 面；`obj`＝`None`＝解析空（无后续）。
#[allow(clippy::too_many_arguments)]
pub fn camera_cb6(wrapper: &CamCbWrapper, obj: Option<(u32, u32, u32)>, out: &mut Vec<CamCbOp>) {
    camera_cb(wrapper, obj, None, 6, out);
}

/// 相机通道回调（通道 5）`FUN_6f3a77b0`：同门＋前置变体查询（非 0 ⇒
/// `[变体+0xa8]` 覆盖缺省）→通道读。
#[allow(clippy::too_many_arguments)]
pub fn camera_cb5(
    wrapper: &CamCbWrapper,
    obj: Option<(u32, u32, u32)>,
    variant_key: Option<u32>,
    out: &mut Vec<CamCbOp>,
) {
    camera_cb(wrapper, obj, variant_key, 5, out);
}

fn camera_cb(
    wrapper: &CamCbWrapper,
    obj: Option<(u32, u32, u32)>,
    variant_key: Option<u32>,
    channel: u32,
    out: &mut Vec<CamCbOp>,
) {
    out.push(CamCbOp::Resolve(
        wrapper.handle_pair.0,
        wrapper.handle_pair.1,
    ));
    let Some((obj_id, obj_tag, obj_flags20)) = obj else {
        return;
    };
    if obj_tag != UNIT_TAG || obj_flags20 != 0 {
        return;
    }
    if variant_key.is_some() {
        out.push(CamCbOp::VariantQuery);
    }
    out.push(CamCbOp::Gate(wrapper.id));
    out.push(CamCbOp::ChannelRead(obj_id, channel, variant_key));
    out.push(CamCbOp::WriteOut);
}
