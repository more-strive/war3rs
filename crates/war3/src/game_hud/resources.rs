//! 对局 HUD 资源显示链（E-0255 §2/§3 既有读面＋E-0333 ①–⑦ 消费；2026-12-05
//! HUD-W 纯消费零新取证）。
//!
//! 本文件＝既有读面（结果码门／StateReader／AGILE 锚常量）与 E-0333 子模块的
//! 声明行；E-0333 落码契约的落点：
//! - [`read_chain`]（H1）格读数链；[`food_cap`]（H2）食物上限；[`upkeep`]
//!   （H3）维护阈值表／档位／文案查表链；[`stations`]（H4）四读数站；
//!   [`chain`]（H5）刷新链；[`alliance`]（H6）联盟槽；[`hover`]（H9）悬停。
//! - 四态背板（H7）＝`game_hud::backdrop::four_state`；文本帧状态色（H8）＝
//!   `game_hud::backdrop::text_color`。
//!
//! 证据链（ID 全在库）：
//! - **E-0333 ①–⑦**（执行台 hudres-emu §1–§12＋字节钉 hudres-static）：资源
//!   值→文本帧写方全集、四态背板联动、联盟槽、悬停。
//! - **E-0255 §2**（结果码会话域）：结果码=[本机槽 AGILE 域节点+0x78] 原值，
//!   值域 {0,1,2,3} 定谳（0=Continue/1=Restart/2=两者/3=仅 Quit）；
//!   GetPlayerState 0x6f1e4080 体级读侧 /10 与 E-0245 写侧 ×10 对称闭合；缓存
//!   站 `FUN_6f3618f0`→`[CGameUI+0x3bc]+0x230`；写方=FUN_6f039900 原语+JASS
//!   `SetPlayerState(p,0,v)` 已证写方（E-0245 写链）。
//! - **E-0245**（写侧）：`SetPlayerState` {0xf,0x10}×10 汇编写死两支同乘 +
//!   {1,2} 再 ×10 且 >10⁷ 钳 10⁷——落码位=`script_runtime::tick_exec`
//!   `TickExecCore.player_states` 值表（**W1-B 资源域对接点**：
//!   `player_state(slot,state)` 读面同构）。
//! - **E-0255 取证增补一**：AGILE 子格两极模型锚（[`AGILE_CONTAINER_ARRAY_OFF`]
//!   族）+六键矩阵三列全谱（[`PLAYER_STATE_BIND_SLOTS`]／
//!   [`PLAYER_STATE_REG_BODIES`]）。会话接线消费方=`crate::game_hud::session_hud`。
//!
//! **被 E-0333 推翻的旧读法（勘误候选 K1／K3；旧锚逐处改注）**：
//! - K1：`FUN_6f1c3360`＝取格后 idx∈{1,2} 再 `/10`、其余原值（非「单调
//!   转发」）；[`divisor_shape`] 是其除数形，数值与 H1 一致（不改数值）；
//!   [`player_state_read`]（native GetPlayerState 体级，E-0255 §2）在 E-0333
//!   实测 idx 集上与 H1 逐值相等（`tests/battle_hud_e0333.rs`
//!   `k1_k3_product_side_dispositions` 对拍）；其 0xf／0x10 第二段属 native 体，
//!   不在 E-0333 范围——沿留。
//! - K3：读数站门＝本机容器 OBSERVER 格（`+0xf0`）——**非「结果码非零=已分
//!   胜负→改读观察槽」**；`FUN_6f3ac2c0`＝tooltip 构建体（站尾判据＝悬停旗 ∧
//!   悬停盖）——**非「游戏结束 UI 触发站」**；旧读数字段 `result`／
//!   `cover_local`／`game_over_armed` 撤出读数面（结果码读面另见
//!   [`game_result_code`]）。
//!
//! **显式不猜**（未证域不落行为）：
//! - 屏上文本发射：读数站只产文本与色值，现有帧域无文本帧承载（E-0209
//!   沿留）——不造帧；
//! - tooltip 构建体 `FUN_6f3ac2c0` 内部（E-0333 原未决⑥；已由同日增补契约
//!   C1–C3 取证，**HUD-W2 已消费**＝[`tooltip`] 构建／[`tooltip_keys`] 键面与
//!   两串表查表）——屏上帧承载仍缺（不造帧）；E-0333 增补（HUD-EV3）Q3
//!   tooltip 帧本体已取证，**HUD-W3 已消费**＝[`tooltip_frame`]（行集链/
//!   终局布局/处理器四门——构建体行集经 [`tooltip_frame::replay_build`] 进
//!   帧，仍不接屏上）；
//! - 资源条建帧契约（E-0333 增补 Q2，**HUD-W3 已消费**＝[`build_contract`]
//!   契约表＋FPS/mem 两帧参数与两站接收者落点）；FPS/mem 站正文逐句（
//!   E-0333 增补（HUD-EV5）§D/契约 E4，**HUD-W6 已消费**＝[`fps_mem`] 站
//!   模型）；
//! - 结果码 ≥3 的引擎侧直接写站（E-0255 §2 写方收窄沿留①）——JASS 写方
//!   已证，模型值源=资源域值表显式供给。

pub mod alliance;
pub mod build_contract;
pub mod chain;
pub mod command_bar;
pub mod food_cap;
pub mod fps_mem;
pub mod hover;
/// 地图 Misc 两源承载（E-0333 Q1②③源侧接线，HUD-EMIT-W3 消费，
/// 2026-12-14——CMiscCustom war3map 域 presence-aware 解析面）。
pub mod misc_sources;
pub mod read_chain;
/// 维护阈值表行选择子输入面（E-0333 增补 Q-C 契约直转录，R355——
/// 安装档探测＋回放支纯函数）。
pub mod row_selector;
pub mod stations;
pub mod tooltip;
pub mod tooltip_frame;
pub mod tooltip_keys;
pub mod upkeep;

use crate::glue::gameover;

// ─────────────────────────
// 状态域索引与观察者键族（E-0245 写侧 / E-0255 §2/§3 / E-0333 ④）
// ─────────────────────────

/// PLAYER_STATE_GAME_RESULT（state 0＝[域节点+0x78] 原值读，E-0255 §2）。
pub const STATE_GAME_RESULT: i32 = 0;
/// PLAYER_STATE_GOLD（×10 编码域；E-0245 写侧/E-0255 §2 读侧对称）。
pub const STATE_GOLD: i32 = 1;
/// PLAYER_STATE_LUMBER（×10 编码域）。
pub const STATE_LUMBER: i32 = 2;
/// 0x8026b..0x80270 六观察者键族（玩家状态变化事件域；E-0255 §3——注销族
/// 三体asm 钉定 0x8026b/0x8026c/0x80270，六键连续区间；E-0333 ④ 六键逐键
/// 绑定表见 [`chain::BINDS`]）。
pub const PLAYER_STATE_OBSERVER_KEYS: [u32; 6] =
    [0x8026b, 0x8026c, 0x8026d, 0x8026e, 0x8026f, 0x80270];
/// 六绑定体（FUN_6f24baf0/bc80/bba0/bd30/b930/ba10）的**注册参数序**（键序
/// 对位 0x8026b..0x80270）。E-0333 ④ 勘注：该参数＝分发器 `FUN_6f3a07d0`
/// 跳转表项号（分发码：0 黄金站／1 木材站／2 食物站／3·4 维护站），**非
/// PLAYER_STATE idx**——各键事件值所读格 idx 见 [`chain::EMITS`]；旧注「state
/// 索引」为 E-0255 增补D 读法（K3 同批，只改注）。常量名沿留（钉值）。
pub const PLAYER_STATE_BIND_INDEX: [i32; 6] = [0, 1, 3, 4, 2, 2];

// ─────────────────────────
// AGILE 状态域容器锚（E-0255 取证增补一 增补A/B 消费，2026-11-17 W2 班线F）
// ─────────────────────────

/// 状态容器数组偏移（session+0x58[slot]=每玩家槽一个**容器**——增补A 两极
/// 模型：`FUN_6f1c3330(idx)`=`[ECX+0x58+idx*4]`；调用点只装 ECX，「Ghidra
/// 吞 ECX」真相=吞 `LEA ECX,[容器+子格偏移]`）。
pub const AGILE_CONTAINER_ARRAY_OFF: u32 = 0x58;
/// 容器 +0x0 子格（E-0255 增补A：读站 9 处 `LEA ECX,[容器+0x0]` 直形访问）。
/// **E-0333 ① 勘注**：状态格公式＝`容器+0x40+idx×16`（GAME_RESULT 格在
/// +0x40，见 [`read_chain::cell_offset`]）——+0x0 读站与该公式的关系 E-0333
/// 未裁定（登记于 e0333 消费注记，归 E-0255 归属窗）。
pub const AGILE_RESULT_CELL_OFF: u32 = 0x0;
/// gold 子格偏移（R17；gold 站 asm 铁证 `LEA ECX,[EDI+0x50]`＝idx 1 格）。
pub const AGILE_GOLD_CELL_OFF: u32 = 0x50;
/// lumber 子格偏移（R17；同构 +0x60＝idx 2 格）。
pub const AGILE_LUMBER_CELL_OFF: u32 = 0x60;
/// +0xf0 格偏移（R44·W1）。**E-0333 ①／K3 勘注**：+0xf0＝
/// `PLAYER_STATE_OBSERVER`(11) 格——读数站门所读（`lea ecx,[edi+0xf0]`）；
/// 「已分胜负布尔」为旧名（写站 FUN_6f24cf30 值域 {0,1} 与观察者格身份的
/// 对应归 E-0255 归属窗裁决）。常量名沿留（钉值）。
pub const AGILE_WIN_LOSS_CELL_OFF: u32 = 0xf0;
/// 旧注「food 对（used +0x110 / cap +0x120）」。**E-0333 ① 勘注**：+0x110／
/// +0x120＝`GOLD_UPKEEP_RATE`(13)／`LUMBER_UPKEEP_RATE`(14) 格（发射站 kind 2／
/// 3 的事件值源，见 [`chain::EMITS`]）；食物三格＝+0x90（占用 idx 5）／+0x80
/// （供给 idx 4）／+0xa0（上限 idx 6）。常量名沿留（钉值），语义按 E-0333。
pub const AGILE_FOOD_CELL_OFF: (u32, u32) = (0x110, 0x120);
/// +0xf0 格唯一写站（W1=FUN_6f24cf30；写值域 {0,1}；callers={6f24a7c0,
/// 6f24bee0,6f282510}——增补B 未决①收口）。
pub const WIN_LOSS_WRITE_VA: u32 = 0x6f24_cf30;
/// 置位联动缓存刷（尾站 FUN_6f24d7b0=E-0255 §2 缓存站 FUN_6f3618f0
/// caller 表成员）。
pub const WIN_LOSS_CACHE_REFRESH_VA: u32 = 0x6f24_d7b0;
/// AGILE 句柄表 DAT_6fbe40a8=通用对象系统（增补B 定性：真结果码格零直写+
/// 7 站 resolve 全落对象/物品/多域函数——玩家状态容器只是其一个簇）。
pub const AGILE_HANDLE_TABLE_VA: u32 = 0x6fbe_40a8;

/// 六键矩阵句柄槽偏移（键序=[`PLAYER_STATE_OBSERVER_KEYS`]；增补D 三列全谱
/// 第三列——0x8026f→ba10 **+0x294** 在 0x80270→b930 +0x290 前，注册体序≠键序
/// 勘注；E-0333 ④ 六行同值）。逐键 fire 侧键义沿留①′（增补D）。
pub const PLAYER_STATE_BIND_SLOTS: [u32; 6] = [0x280, 0x284, 0x288, 0x28c, 0x294, 0x290];

/// 六键矩阵注册体 VA（增补D 表列一；键序对位）。
pub const PLAYER_STATE_REG_BODIES: [u32; 6] = [
    0x6f24_baf0, // 0x8026b / 分发码 0 / +0x280
    0x6f24_bc80, // 0x8026c / 分发码 1 / +0x284
    0x6f24_bba0, // 0x8026d / 分发码 3 / +0x288
    0x6f24_bd30, // 0x8026e / 分发码 4 / +0x28c
    0x6f24_ba10, // 0x8026f / 分发码 2 / +0x294
    0x6f24_b930, // 0x80270 / 分发码 2 / +0x290
];

/// 玩家状态域读面（W1-B 资源域对接：`script_runtime::tick_exec::
/// TickExecCore::player_state(slot,state) -> Option<i32>` 同构——AGILE +0x78
/// 值槽承载的值表读）。
pub type StateReader<'a> = dyn Fn(i32, i32) -> Option<i32> + 'a;

// ─────────────────────────
// 读侧编码闭包（E-0255 §2 读链体级；E-0333 K1 对拍）
// ─────────────────────────

/// 除数形（`lea ecx,[x-1]; and ecx,0xfffffff7; add ecx,0xa`——
/// **x∈{1,2}→10，否则（含 x=0 的无符号回绕）→1**）。E-0333 ① 定谳：这是格
/// 读取壳 `FUN_6f1c3360` 的除数（取格后 idx∈{1,2} 再 `/10`、其余原值——
/// hudres-emu §1），非「`FUN_6f039860()` 单调转发」；勘误 E-0231
/// 「/(param_1>1?8:10)」与 E-0196/E-0177「160B 单调转发壳」两读法不成立。
/// 数值与 H1 一致（不改数值）；H1 落点＝[`read_chain::cell_value`]。
pub fn divisor_shape(param: i32) -> i32 {
    if param == 1 || param == 2 {
        10
    } else {
        1
    }
}

/// GetPlayerState 读侧编码闭包（native `0x6f1e4080` 体级逐段转录，E-0255
/// §2——与格读取壳 `FUN_6f1c3360` 是两体）：第一段 `raw /
/// divisor_shape(state)`；第二段仅 state∈{0xf,0x10} 时再
/// `/ divisor_shape(state-0xe)`（asm 逐段：`(-(uint)(1<param_2-0xf)&
/// 0xFFFFFFF7)+10`＝除数形以 `param_2-0xf` 置换 `x-1` 位 → x=param_2-0xe，
/// 域内 {0xf,0x10}→{1,2}→10）。**读侧 /10 与 E-0245 写侧 ×10 对称闭合**：
/// state 0=GAME_RESULT 原值读；state {1,2}=GOLD/LUMBER /10；state
/// {0xf,0x10}=GATHERED /10（第二段站）。E-0333 实测 idx 集
/// {0,1,2,3,4,13,14} 上与 H1 逐值相等（`k1_k3_product_side_dispositions`）。
pub fn player_state_read(raw: i32, state: i32) -> i32 {
    let mut v = raw / divisor_shape(state);
    if state == 0xf || state == 0x10 {
        v /= divisor_shape(state - 0xe);
    }
    v
}

/// 结果码读通道（state 0 原值读——除数 1）。值域 {0,1,2,3}（E-0255 §2 定谳）
/// 由消费方 [`ResultCode`] 门承载。
pub fn game_result_code(local_slot: i32, read: &StateReader) -> Option<i32> {
    read(local_slot, STATE_GAME_RESULT)
}

// ─────────────────────────
// 结果码门（E-0255 §2）
// ─────────────────────────

/// 结果码语义（E-0255 §2 值域定谳；映射单一源=[`gameover::variant`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResultCode(pub u32);

impl ResultCode {
    /// 值域门 {0,1,2,3}（E-0255 §2 定谳；域外=未证不猜）。
    pub fn of(code: i32) -> Option<Self> {
        (0..=3).contains(&code).then_some(Self(code as u32))
    }

    /// GOM 变体（映射单一源=glue::gameover，不复制字面量）。
    pub fn variant(self) -> gameover::Variant {
        gameover::variant(self.0).expect("0..=3 全定义")
    }

    /// 结果非零。**E-0333 K3 勘注**：旧注「gold 读数站改读观察槽的条件」被
    /// 推翻（门＝本机容器 OBSERVER 格）；非零结果码的屏上投影时机未证（E-0209
    /// 未决①）——`crate::game_hud::session_hud` 腿三以显式工程判据承载。
    pub fn decided(self) -> bool {
        self.0 != 0
    }
}

// ─────────────────────────
// 资源读数（gold/lumber 读数站模型面，E-0333 ④）
// ─────────────────────────

/// 资源读数（gold/lumber 读数站 `FUN_6f3b0e00`/`6f3b1560` 模型面；**数值面
/// 非文案面**——完整四站文本面见 [`stations`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceReadout {
    /// 本机槽（宿主 +0x28 word，门所读容器）。
    pub local_slot: i32,
    /// 资源条当前观察槽（`[CResourceBar+0x150]`——模型显式输入，缺省=本机
    /// 槽；玩家切换广播 `FUN_6f3b2860` 换值域）。
    pub observed_slot: i32,
    /// 读数站门（本机容器 OBSERVER 格≠0 ⇒ 四站读观察槽容器）。观察槽＝本机
    /// 槽时两容器同一、门格不需读 ⇒ `None`。
    pub observer: Option<bool>,
    /// gold 显示值（黄金读原语 `/10`）。
    pub gold: i32,
    /// lumber 显示值（木材读原语 `/10`）。
    pub lumber: i32,
}

/// 读数站模型（纯函数）：值源=资源域值表（[`StateReader`]）。
///
/// asm 链（E-0333 ④，hudres-emu §7 执行台）：①门＝本机容器 OBSERVER 格
/// （`lea ecx,[edi+0xf0]`→`FUN_6f039860`）：=0 读本机容器、≠0 读观察槽容器
/// （`[条+0x150]`）；②黄金／木材读原语＝格原值 `/10`。值域缺槽（读面
/// `None`）=结构化缺席（不猜 0）。
pub fn resource_readout(
    local_slot: i32,
    observed_slot: Option<i32>,
    read: &StateReader,
) -> Option<ResourceReadout> {
    let observed = observed_slot.unwrap_or(local_slot);
    let (observer, value_slot) = if observed == local_slot {
        (None, local_slot)
    } else {
        let gate = read(local_slot, read_chain::PS_OBSERVER)? != 0;
        (Some(gate), if gate { observed } else { local_slot })
    };
    let gold = read(value_slot, STATE_GOLD).map(read_chain::read_gold)?;
    let lumber = read(value_slot, STATE_LUMBER).map(read_chain::read_lumber)?;
    Some(ResourceReadout {
        local_slot,
        observed_slot: observed,
        observer,
        gold,
        lumber,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// 资源域值表 fixture（W1-B 对接同构：键=(槽,state)）。
    fn table(entries: &[(i32, i32, i32)]) -> impl Fn(i32, i32) -> Option<i32> + '_ {
        let map: BTreeMap<(i32, i32), i32> =
            entries.iter().map(|&(s, st, v)| ((s, st), v)).collect();
        move |slot, state| map.get(&(slot, state)).copied()
    }

    #[test]
    fn divisor_shape_evidence_form() {
        // FUN_6f1c3360 除数形：x∈{1,2}→10，否则（含 0 回绕）→1（E-0333 ①）。
        assert_eq!(divisor_shape(0), 1);
        assert_eq!(divisor_shape(1), 10);
        assert_eq!(divisor_shape(2), 10);
        assert_eq!(divisor_shape(3), 1);
        assert_eq!(divisor_shape(-1), 1);
        // 勘误对照：E-0231 旧读法「param_1>1→8」不成立（3→1 非 8）。
        assert_ne!(divisor_shape(3), 8);
    }

    #[test]
    fn player_state_read_symmetric_with_write_side() {
        // 写侧（E-0245 tick_exec SetPlayerState）：{0xf,0x10}×10；{1,2}×10×10
        // 钳 10⁷。读侧对称 roundtrip：
        // state 1：写 5000 存域（500×10=5000）→读 /10=500。
        assert_eq!(player_state_read(5000, STATE_GOLD), 500);
        // state 2 同构。
        assert_eq!(player_state_read(2500, STATE_LUMBER), 250);
        // state 0=GAME_RESULT 原值读（除数 1）。
        assert_eq!(player_state_read(3, STATE_GAME_RESULT), 3);
        // GATHERED（第二段站）：写侧单段 ×10 → 读侧经第二段 /10 闭合。
        assert_eq!(player_state_read(5000, 0xf), 500);
        assert_eq!(player_state_read(7500, 0x10), 750);
        // 普通整数域 state（除数 1×1）原值。
        assert_eq!(player_state_read(7, 3), 7);
    }

    #[test]
    fn resource_readout_follows_observer_gate() {
        // E-0333 ④（hudres-emu §7）：门＝本机容器 OBSERVER 格（idx 11）——
        // 门=0 读本机容器；观察槽＝本机槽 ⇒ 门不读（None）。
        let read = table(&[(0, 0, 0), (0, 1, 5000), (0, 2, 2500)]);
        let r = resource_readout(0, None, &read).expect("全槽在域");
        assert_eq!((r.gold, r.lumber, r.observer), (500, 250, None));
        assert_eq!(r.observed_slot, 0);
        // 门≠0 ⇒ 读观察槽容器。
        let read = table(&[
            (0, 11, 1),
            (0, 1, 1000),
            (0, 2, 2000),
            (1, 1, 9000),
            (1, 2, 3000),
        ]);
        let r = resource_readout(0, Some(1), &read).unwrap();
        assert_eq!((r.observed_slot, r.observer), (1, Some(true)));
        assert_eq!((r.gold, r.lumber), (900, 300), "门≠0 ⇒ 观察槽容器");
        // 门=0 ⇒ 仍读本机容器（观察槽不读）。
        let read = table(&[
            (0, 11, 0),
            (0, 0, 3),
            (0, 1, 1000),
            (0, 2, 2000),
            (1, 1, 9000),
        ]);
        let r = resource_readout(0, Some(1), &read).unwrap();
        assert_eq!((r.gold, r.lumber, r.observer), (100, 200, Some(false)));
        // 观察槽＝本机槽：门格缺席亦读数（两容器同一）。
        let read = table(&[(2, 1, 10), (2, 2, 40)]);
        let r = resource_readout(2, Some(2), &read).unwrap();
        assert_eq!((r.gold, r.lumber, r.observer), (1, 4, None));
    }

    #[test]
    fn readout_structurally_absent_on_missing_domain() {
        // 值域缺槽=结构化缺席（不猜 0）：观察槽≠本机而门格缺→None；gold 缺→None。
        let read = table(&[(0, 2, 100), (1, 1, 5)]);
        assert!(resource_readout(0, Some(1), &read).is_none(), "门格缺");
        let read = table(&[(0, 2, 100)]);
        assert!(resource_readout(0, None, &read).is_none(), "gold 缺");
    }

    #[test]
    fn result_code_domain_gate() {
        // 值域 {0,1,2,3} 定谳（E-0255 §2）；域外不猜。
        assert!(ResultCode::of(0).is_some());
        assert!(ResultCode::of(3).is_some());
        assert!(ResultCode::of(4).is_none());
        assert!(ResultCode::of(-1).is_none());
        // 变体映射单一源对拍（glue::gameover 不复制字面量）。
        assert_eq!(ResultCode(3).variant(), gameover::Variant::QuitOnly);
        assert_eq!(ResultCode(0).variant(), gameover::Variant::ContinueOnly);
        // decided=非零。
        assert!(!ResultCode(0).decided());
        assert!(ResultCode(3).decided());
    }

    #[test]
    fn observer_key_family_pins() {
        // 六观察者键族（E-0255 §3：asm 钉定 0x8026b/0x8026c/0x80270+连续区间）。
        assert_eq!(PLAYER_STATE_OBSERVER_KEYS[0], 0x8026b);
        assert_eq!(PLAYER_STATE_OBSERVER_KEYS[1], 0x8026c);
        assert_eq!(PLAYER_STATE_OBSERVER_KEYS[5], 0x80270);
        assert_eq!(PLAYER_STATE_OBSERVER_KEYS.len(), 6);
        // 六绑定体注册参数序（FUN_6f24baxx 六站实参＝分发码，E-0333 ④）。
        assert_eq!(PLAYER_STATE_BIND_INDEX, [0, 1, 3, 4, 2, 2]);
        assert_eq!(chain::BINDS.map(|b| b.code), PLAYER_STATE_BIND_INDEX);
        assert_eq!(chain::EMIT_KEYS, PLAYER_STATE_OBSERVER_KEYS);
    }

    #[test]
    fn agile_container_anchors_pins() {
        // 增补A 两极模型锚：容器数组/+0x0 子格/gold/lumber/+0xf0 格/「food 对」
        // （语义按 E-0333 ① 改注：+0xf0＝OBSERVER 格；+0x110/+0x120＝维护费率格）。
        assert_eq!(AGILE_CONTAINER_ARRAY_OFF, 0x58);
        assert_eq!(AGILE_RESULT_CELL_OFF, 0x0);
        assert_eq!(AGILE_GOLD_CELL_OFF, 0x50);
        assert_eq!(AGILE_LUMBER_CELL_OFF, 0x60);
        assert_eq!(AGILE_WIN_LOSS_CELL_OFF, 0xf0);
        assert_eq!(AGILE_FOOD_CELL_OFF, (0x110, 0x120));
        assert_eq!(
            read_chain::cell_offset(STATE_GOLD) as u32,
            AGILE_GOLD_CELL_OFF
        );
        assert_eq!(
            read_chain::cell_offset(STATE_LUMBER) as u32,
            AGILE_LUMBER_CELL_OFF
        );
        assert_eq!(
            read_chain::cell_offset(read_chain::PS_OBSERVER) as u32,
            AGILE_WIN_LOSS_CELL_OFF
        );
        assert_eq!(
            read_chain::cell_offset(read_chain::PS_GOLD_UPKEEP_RATE) as u32,
            0x110
        );
        assert_eq!(
            read_chain::cell_offset(read_chain::PS_LUMBER_UPKEEP_RATE) as u32,
            0x120
        );
        // 增补B +0xf0 格唯一写站+缓存刷联动+AGILE 通用对象系统定性。
        assert_eq!(WIN_LOSS_WRITE_VA, 0x6f24_cf30);
        assert_eq!(WIN_LOSS_CACHE_REFRESH_VA, 0x6f24_d7b0);
        assert_eq!(AGILE_HANDLE_TABLE_VA, 0x6fbe_40a8);
    }

    #[test]
    fn six_key_matrix_three_columns_pins() {
        // 增补D 三列全谱：键↔注册体↔槽（键序对位；ba10=0x8026f↔+0x294 在
        // b930=0x80270↔+0x290 前——注册体序≠键序勘注）。
        assert_eq!(
            PLAYER_STATE_BIND_SLOTS,
            [0x280, 0x284, 0x288, 0x28c, 0x294, 0x290]
        );
        assert_eq!(
            PLAYER_STATE_REG_BODIES,
            [
                0x6f24_baf0,
                0x6f24_bc80,
                0x6f24_bba0,
                0x6f24_bd30,
                0x6f24_ba10,
                0x6f24_b930
            ]
        );
        // 三列互证：键序下注册参数列与增补D 表逐行对合（0x8026f→2/0x80270→2）。
        assert_eq!(PLAYER_STATE_BIND_INDEX[4], 2);
        assert_eq!(PLAYER_STATE_BIND_INDEX[5], 2);
        assert_eq!(
            PLAYER_STATE_BIND_SLOTS.len(),
            PLAYER_STATE_OBSERVER_KEYS.len()
        );
        assert_eq!(
            PLAYER_STATE_REG_BODIES.len(),
            PLAYER_STATE_OBSERVER_KEYS.len()
        );
        // E-0333 ④ 对合：键序视角的注册体／监听槽／分发码与六绑定行同值。
        for (k, key) in PLAYER_STATE_OBSERVER_KEYS.iter().enumerate() {
            let b = chain::BINDS.iter().find(|b| b.key == *key).unwrap();
            assert_eq!(PLAYER_STATE_REG_BODIES[k], b.bind_va, "键 {key:#x}");
            assert_eq!(PLAYER_STATE_BIND_SLOTS[k], b.listen_off, "键 {key:#x}");
            assert_eq!(PLAYER_STATE_BIND_INDEX[k], b.code, "键 {key:#x}");
        }
    }
}
