//! CMainMenu RealmSelect 子面显隐（2026-11-29 第 68 节消费刀；E-0166 槽55 汇编＋
//! E-0177 显隐极性＋E-0114 case 0xe/0xf＋E-0273 事实②——零新 REA job，字节锚
//! 零桥直读 Game.dll 基准盘面）。
//!
//! 原版序：主菜单屏构造尾（槽55 `FUN_6f2be270`）查名 `RealmSelect`→+0x220 →
//! `FUN_6f09ca50(帧,0,0)`〔SetAlpha，不传播〕→ 槽52（`vt+0xd0`＝隐藏，
//! E-0177 极性）。此后只有 case 0xe（realm 模式进入链 `FUN_6f2af360(1)` 布防
//! 的 tag 0xe 到期）槽53 显示、case 0xf（退出链 tag 0xf）槽52 再隐藏。
//! 同构对照＝ControlLayer（+0x21c）：槽55 同式隐藏，入场槽30 `0x6f2d7be0`
//! 布防 tag 0x18 → case 0x18 槽53 显示。
//!
//! E-0166 事实① 表当年把槽52 读作「显示」（早于 E-0177 极性定案）⇒ 产品自早期
//! 版本起把该子树（含「确定／取消」两钮、区域列表）常驻画在主菜单左中部。
//!
//! 模型承载：只写 RealmSelect 帧自身 `flags_c` 低 2 位（与
//! [`crate::glue::screenmgr::GlueMgr::show_war3_dialog`] 的屏隐同承载）；后代
//! 不写位——槽9 守卫（[`crate::fdf::frameflags::SLOT9_GUARD_VISIBLE_MASK`]）使
//! 整棵子树退出绘制与 `layout_px_rects` 命中。
//!
//! 沿留（不实现）：realm 模式进入链本体（case 2/0x12/0x13→`FUN_6f2ec560`→
//! `FUN_6f2af360` 布防 tag 0xe/0xf 的定时器泵；`FUN_6f2dac00` 的门是 RealmButton
//! 〔+0x22c〕`+0x1d4` 位 0 而非 RealmSelect 可见位）；ControlLayer 初始隐＋入场
//! 定时 0x18 显示（产品现行＝入场即显示，稳态相同）。

use super::*;

/// 活档锚（Game.dll 基准 sha256 `e04d1716…b09d0c3a`；字节门＝
/// `tests/menu_realmselect_e0166.rs`）。
pub mod realm_va {
    /// CMainMenu 槽55 装载体。
    pub const SLOT55_VA: u32 = 0x6f2b_e270;
    /// 槽55 RealmSelect 隐藏站（序列首 `PUSH 0; PUSH 0`；`+0x0d`＝
    /// `MOV ECX,[EBX+0x220]`、`+0x13`＝`CALL FUN_6f09ca50`、`+0x20`＝
    /// `CALL [EAX+0xd0]`）。
    pub const SLOT55_HIDE_SITE: u32 = 0x6f2b_e601;
    /// RealmSelect 字段。
    pub const REALM_SELECT_FIELD: u32 = 0x220;
    /// 名字串（查名实参）。
    pub const REALM_SELECT_NAME: u32 = 0x6f98_5448;
    /// CMainMenu 槽3 分发体与跳转表。
    pub const SLOT3_VA: u32 = 0x6f2d_2410;
    pub const SLOT3_JUMP_TABLE: u32 = 0x6f2d_27a4;
    /// case 0xe／0xf 的 case 体首址（跳转表项）。
    pub const CASE_SHOW_SITE: u32 = 0x6f2d_2499;
    pub const CASE_HIDE_SITE: u32 = 0x6f2d_2504;
    /// case 体内的槽调用站（`CALL [EAX+0xd4]`／`CALL [EAX+0xd0]`）。
    pub const SHOW_CALL_SITE: u32 = 0x6f2d_24c1;
    pub const HIDE_CALL_SITE: u32 = 0x6f2d_251f;
    /// realm 模式切换体 `FUN_6f2ec560`（E-0273 事实②）。
    pub const REALM_MODE_BODY: u32 = 0x6f2e_c560;
    /// 布防体 `FUN_6f2af360`（进入＝tag 0xe／退出＝tag 0xf）。
    pub const REALM_ARM_BODY: u32 = 0x6f2a_f360;
    /// RealmSelectOK／Cancel 处理体（case 2·0x12 共体／case 0x13）。
    pub const OK_HANDLER: u32 = 0x6f2d_ac00;
    pub const CANCEL_HANDLER: u32 = 0x6f2d_abd0;
    /// case 0xe 的音频描述符装载体（`FUN_6f3222b0(帧,vol,this,0x1a)`）。
    pub const ENTER_DESC_VA: u32 = 0x6f32_22b0;
}

/// RealmSelect 帧名（MainMenu.fdf 实名；E-0166 事实①）。
pub const REALM_SELECT_FRAME: &str = "RealmSelect";
/// case 0xe＝显示、case 0xf＝隐藏（E-0114）。
pub const CASE_SHOW: u32 = 0x0e;
pub const CASE_HIDE: u32 = 0x0f;

/// case 号→RealmSelect 可见性（槽3 内联块：0xe 槽53／0xf 槽52；其余 case 不触）。
pub const fn visibility_for_case(case: u32) -> Option<bool> {
    match case {
        CASE_SHOW => Some(true),
        CASE_HIDE => Some(false),
        _ => None,
    }
}

/// 隐藏位＝槽9 守卫可见掩码（`flags_c` 低 2 位）。
///
/// 2026-12-07 架构刀 R1：来源改指无 `render` 门的 `fdf::frameflags`（本模块不受
/// render 门约束，原引用使 `--no-default-features` 无法编译）；值不变。
const HIDDEN_BITS: u32 = crate::fdf::frameflags::SLOT9_GUARD_VISIBLE_MASK;

/// 结构化拒绝（不静默）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RealmSelectError {
    /// arena 内无此名帧（原版此处无空指针门——查名失败即崩；产品以结构化
    /// 错误上交装配面）。
    FrameMissing,
}

fn realm_select(
    arena: &crate::fdf::cframe::FrameArena,
) -> Result<crate::fdf::cframe::FrameId, RealmSelectError> {
    arena
        .find_child(REALM_SELECT_FRAME)
        .ok_or(RealmSelectError::FrameMissing)
}

/// RealmSelect 当前隐藏位。
pub fn is_hidden(arena: &crate::fdf::cframe::FrameArena) -> Result<bool, RealmSelectError> {
    let id = realm_select(arena)?;
    Ok(arena.body(id).flags_c & HIDDEN_BITS != 0)
}

/// RealmSelect 子树帧数（含自身；诊断行用）。
pub fn subtree_size(arena: &crate::fdf::cframe::FrameArena) -> Result<usize, RealmSelectError> {
    let id = realm_select(arena)?;
    let mut stack = vec![id];
    let mut n = 0;
    while let Some(cur) = stack.pop() {
        n += 1;
        stack.extend(arena.children(cur));
    }
    Ok(n)
}

/// 槽55 初始化隐藏（屏构造尾；主菜单屏按需构造——每次切入屏 2 重走）。
///
/// 返回值＝可见性是否发生变化。
pub fn apply_slot55_init(
    arena: &mut crate::fdf::cframe::FrameArena,
) -> Result<bool, RealmSelectError> {
    set_visibility(arena, false)
}

/// 槽3 case 0xe／0xf 的显隐消费（case 外＝`Ok(None)` 零效果）。
pub fn apply_case(
    arena: &mut crate::fdf::cframe::FrameArena,
    case: u32,
) -> Result<Option<bool>, RealmSelectError> {
    match visibility_for_case(case) {
        Some(visible) => set_visibility(arena, visible).map(Some),
        None => Ok(None),
    }
}

/// 写 RealmSelect 自身隐藏位（后代不写）。返回值＝可见性是否发生变化。
fn set_visibility(
    arena: &mut crate::fdf::cframe::FrameArena,
    visible: bool,
) -> Result<bool, RealmSelectError> {
    let id = realm_select(arena)?;
    let body = arena.body_mut(id);
    let before = body.flags_c & HIDDEN_BITS;
    if visible {
        body.flags_c &= !HIDDEN_BITS;
    } else {
        body.flags_c |= HIDDEN_BITS;
    }
    Ok(before != body.flags_c & HIDDEN_BITS)
}

impl EventRuntime {
    /// CMainMenu case 0xe／0xf 的 RealmSelect 显隐（槽3 内联块消费面；
    /// 日志＝[`ActionEvent::FrameVisibility`]）。
    pub fn realm_select_visibility(&mut self, case: u32) -> Result<Option<bool>, RealmSelectError> {
        let Some(visible) = visibility_for_case(case) else {
            return Ok(None);
        };
        let changed = set_visibility(&mut self.mgr.arena, visible)?;
        self.log.push(ActionEvent::FrameVisibility {
            screen: 2,
            frame: REALM_SELECT_FRAME.to_owned(),
            visible,
            site_va: if visible {
                realm_va::SHOW_CALL_SITE
            } else {
                realm_va::HIDE_CALL_SITE
            },
        });
        Ok(Some(changed))
    }
}
