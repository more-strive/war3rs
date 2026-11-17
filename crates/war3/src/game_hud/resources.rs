//! 对局 HUD 资源显示链与结果码读侧（E-0255 §2/§3 消费；2026-11-17 P2 写码
//! 班线E，纯消费零新取证）。
//!
//! 消费链（证据 ID 全在库）：
//! - **E-0255 §3**（资源→HUD 文本链 HUD 消费侧）：CResourceBar 全链——四
//!   `CResourceCover` **零 FDF 帧名全代码建帧**（`FUN_6f0c8ef0(0x6f993f28,0)`，
//!   与 ResourceBar.fdf 子帧 0 双侧吻合）；gold 读数站 `FUN_6f3b0e00` asm 链
//!   ＝结果码读（[本机槽域节点+0x78]）→**非零=已分胜负→改读资源条当前观察
//!   槽 `[+0x150]`**→`/10`（×10 编码态读侧）→Ordinal_578 格式化→
//!   `FUN_6f0c1020` cover 文本站；尾段 `[+0x158]!=0 ∧ [+0x15c]==[+0x134]`→
//!   `FUN_6f3ac2c0`＝**游戏结束 UI 触发站**（结果非零∧观察本 cover）；
//!   lumber 站 `FUN_6f3b1560` 同构；0x8026b..0x80270 六观察者键族+六域绑定
//!   state 索引 (0,1,3,4,2,2)；`FUN_6f354fc0` 脏标站。
//! - **E-0255 §2**（结果码会话域）：结果码=[本机槽 AGILE 域节点+0x78] 原值，
//!   值域 {0,1,2,3} 定谳（0=Continue/1=Restart/2=两者/3=仅 Quit）；
//!   `FUN_6f1c3360` 真形=48B 除数形转发（勘误 E-0231/E-0196）；GetPlayerState
//!   0x6f1e4080 体级——读侧 /10 与 E-0245 写侧 ×10 对称闭合；缓存站
//!   `FUN_6f3618f0`→`[CGameUI+0x3bc]+0x230`；写方=FUN_6f039900 原语+JASS
//!   `SetPlayerState(p,0,v)` 已证写方（E-0245 写链）。
//! - **E-0245**（写侧）：`SetPlayerState` {0xf,0x10}×10 汇编写死两支同乘 +
//!   {1,2} 再 ×10 且 >10⁷ 钳 10⁷——落码位=`script_runtime::tick_exec`
//!   `TickExecCore.player_states` 值表（**W1-B 资源域对接点**：
//!   `player_state(slot,state)` 读面同构）。
//! - **E-0255 §4**（槽55 对照）：HUD 数值面静态绑定锚=零——数据流入全经
//!   观察者事件+拉取式 tick 双通道（本模块=拉取式读面模型，无帧写方）。
//! - **E-0255 取证增补一**（2026-11-17 W2 班线F 消费段）：AGILE 子格两极
//!   模型锚（容器数组/子格偏移表/胜负布尔唯一写站——[`AGILE_CONTAINER_ARRAY_OFF`]
//!   族）+六键矩阵三列全谱（[`PLAYER_STATE_BIND_SLOTS`]/[`PLAYER_STATE_REG_BODIES`]）。
//!   会话接线消费方=`bin/game_client/session_hud`（值源=车道值表拷出快照或
//!   显式输入投影态——W2-D 玩家资源域未收口注记在彼处）。
//!
//! **显式不猜**（未证域不落行为）：
//! - gold↔state 1 / lumber↔state 2 的 cover 绑定为**结构性推断**（E-0255
//!   未决③：读数站 ECX 装载指令 Ghidra 吞；「各 cover 持状态域句柄」已
//!   标注推断）——模型以常量承载并标注；
//! - cover 文本站 `FUN_6f0c1020` 体与格式串 `DAT_6f964e34` 内容未提取
//!   （E-0255 沿留④）——**只产数值面，不产格式化文案**；
//! - cover[2]/[3] 刷新体未投（沿留④）——模型只承载 gold/lumber 两读数；
//! - 0x8026x 键族注册侧体与逐键键义（沿留⑦）——常量登记不落行为；
//! - 结果码 ≥3 的引擎侧直接写站（E-0255 §2 写方收窄沿留①）——JASS 写方
//!   已证，模型值源=资源域值表显式供给。

use crate::glue::gameover;

// ─────────────────────────
// 状态域索引与观察者键族（E-0245 写侧 / E-0255 §2/§3）
// ─────────────────────────

/// PLAYER_STATE_GAME_RESULT（state 0＝[域节点+0x78] 原值读，E-0255 §2）。
pub const STATE_GAME_RESULT: i32 = 0;
/// PLAYER_STATE_GOLD（×10 编码域；E-0245 写侧/E-0255 §2 读侧对称）。
pub const STATE_GOLD: i32 = 1;
/// PLAYER_STATE_LUMBER（×10 编码域）。
pub const STATE_LUMBER: i32 = 2;
/// 0x8026b..0x80270 六观察者键族（玩家状态变化事件域；E-0255 §3——注销族
/// 三体asm 钉定 0x8026b/0x8026c/0x80270，六键连续区间；注册侧体沿留⑦）。
pub const PLAYER_STATE_OBSERVER_KEYS: [u32; 6] =
    [0x8026b, 0x8026c, 0x8026d, 0x8026e, 0x8026f, 0x80270];
/// 六域绑定 state 索引序（FUN_6f24baf0(0)/bc80(1)/bba0(3)/bd30(4)/b930(2)/
/// ba10(2)——E-0255 §3；索引 3/4 的业务名义域沿留⑦）。
pub const PLAYER_STATE_BIND_INDEX: [i32; 6] = [0, 1, 3, 4, 2, 2];

// ─────────────────────────
// AGILE 状态域容器锚（E-0255 取证增补一 增补A/B 消费，2026-11-17 W2 班线F）
// ─────────────────────────

/// 状态容器数组偏移（session+0x58[slot]=每玩家槽一个**容器**——增补A 两极
/// 模型：`FUN_6f1c3330(idx)`=`[ECX+0x58+idx*4]`；调用点只装 ECX，「Ghidra
/// 吞 ECX」真相=吞 `LEA ECX,[容器+子格偏移]`）。
pub const AGILE_CONTAINER_ARRAY_OFF: u32 = 0x58;
/// 容器 +0x0 子格=**真结果码格**（{0,1,2,3} 原值；mod=00 直形访问逃过 LEA
/// disp 扫描——读站 9 处全表在摘要项目 2 邻注，含触发器求值环 0x6f278bd8）。
pub const AGILE_RESULT_CELL_OFF: u32 = 0x0;
/// gold 子格偏移（R17；gold 站 asm 铁证 `LEA ECX,[EDI+0x50]`）。
pub const AGILE_GOLD_CELL_OFF: u32 = 0x50;
/// lumber 子格偏移（R17；同构 +0x60）。
pub const AGILE_LUMBER_CELL_OFF: u32 = 0x60;
/// 已分胜负布尔格偏移（R44·W1；gold 站结果码门=`LEA ECX,[EDI+0xf0]` 读）。
pub const AGILE_WIN_LOSS_CELL_OFF: u32 = 0xf0;
/// food 对偏移（used +0x110 / cap +0x120——写方 FUN_6f241d30 食物重算站 asm
/// 直证两写站）。
pub const AGILE_FOOD_CELL_OFF: (u32, u32) = (0x110, 0x120);
/// 胜负布尔格唯一写站（W1=FUN_6f24cf30；写值域 {0,1}=布尔置位/清零**非 ≥3
/// 结果赋值**；callers={6f24a7c0,6f24bee0,6f282510}——增补B 未决①收口）。
pub const WIN_LOSS_WRITE_VA: u32 = 0x6f24_cf30;
/// 布尔置位联动缓存刷（尾站 FUN_6f24d7b0=E-0255 §2 缓存站 FUN_6f3618f0
/// caller 表成员）。
pub const WIN_LOSS_CACHE_REFRESH_VA: u32 = 0x6f24_d7b0;
/// AGILE 句柄表 DAT_6fbe40a8=通用对象系统（增补B 定性：真结果码格零直写+
/// 7 站 resolve 全落对象/物品/多域函数——玩家状态容器只是其一个簇）。
pub const AGILE_HANDLE_TABLE_VA: u32 = 0x6fbe_40a8;

/// 六键矩阵句柄槽偏移（键序=[`PLAYER_STATE_OBSERVER_KEYS`]；增补D 三列全谱
/// 第三列——0x8026f→ba10 **+0x294** 在 0x80270→b930 +0x290 前，注册体序≠键序
/// 勘注）。逐键 fire 侧键义沿留①′（增补D）。
pub const PLAYER_STATE_BIND_SLOTS: [u32; 6] = [0x280, 0x284, 0x288, 0x28c, 0x294, 0x290];

/// 六键矩阵注册体 VA（增补D 表列一；键序对位）。
pub const PLAYER_STATE_REG_BODIES: [u32; 6] = [
    0x6f24_baf0, // 0x8026b / state 0 / +0x280
    0x6f24_bc80, // 0x8026c / state 1 / +0x284
    0x6f24_bba0, // 0x8026d / state 3 / +0x288
    0x6f24_bd30, // 0x8026e / state 4 / +0x28c
    0x6f24_ba10, // 0x8026f / state 2 / +0x294
    0x6f24_b930, // 0x80270 / state 2 / +0x290
];

/// 玩家状态域读面（W1-B 资源域对接：`script_runtime::tick_exec::
/// TickExecCore::player_state(slot,state) -> Option<i32>` 同构——AGILE +0x78
/// 值槽承载的值表读）。
pub type StateReader<'a> = dyn Fn(i32, i32) -> Option<i32> + 'a;

// ─────────────────────────
// 读侧编码闭包（E-0255 §2 读链体级）
// ─────────────────────────

/// 除数形转发真形（FUN_6f1c3360 48B 体，E-0255 §2 勘误定案）：
/// `FUN_6f039860() / ((-(uint)(1<x-1U)&0xFFFFFFF7)+10)`——**x∈{1,2}→10，
/// 否则（含 x=0 的无符号回绕）→1**。勘误 E-0231「/(param_1>1?8:10)」与
/// E-0196/E-0177「160B 单调转发壳」两读法不成立。
pub fn divisor_shape(param: i32) -> i32 {
    if param == 1 || param == 2 {
        10
    } else {
        1
    }
}

/// GetPlayerState 读侧编码闭包（0x6f1e4080 体级逐段转录，E-0255 §2）：
/// 第一段 `raw / divisor_shape(state)`；第二段仅 state∈{0xf,0x10} 时
/// `再 / divisor_shape(state-0xe)`（asm 逐段：`(-(uint)(1<param_2-0xf)&
/// 0xFFFFFFF7)+10`＝除数形以 `param_2-0xf` 置换 `x-1` 位 → x=param_2-0xe，
/// 域内 {0xf,0x10}→{1,2}→10）。
/// **读侧 /10 与 E-0245 写侧 ×10 对称闭合**：state 0=GAME_RESULT 原值读；
/// state {1,2}=GOLD/LUMBER /10；state {0xf,0x10}=GATHERED /10（第二段站）。
pub fn player_state_read(raw: i32, state: i32) -> i32 {
    let mut v = raw / divisor_shape(state);
    if state == 0xf || state == 0x10 {
        v /= divisor_shape(state - 0xe);
    }
    v
}

/// 结果码读通道（gold 读数站首段/FUN_6f1c2a90 同源）：state 0 原值读
/// （除数 1——`divisor_shape(0)==1` 无符号回绕臂）。值域 {0,1,2,3}
/// （E-0255 §2 定谳）由消费方 [`ResultCode`] 门承载。
pub fn game_result_code(local_slot: i32, read: &StateReader) -> Option<i32> {
    read(local_slot, STATE_GAME_RESULT)
}

// ─────────────────────────
// 资源读数链（gold/lumber 读数站模型）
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

    /// 结果非零=已分胜负（gold 读数站改读观察槽的条件，E-0255 §3）。
    pub fn decided(self) -> bool {
        self.0 != 0
    }
}

/// 资源读数（gold/lumber 读数站 `FUN_6f3b0e00`/`FUN_6f3b1560` 模型面；
/// **数值面非文案面**——格式串未提取，见模块头「显式不猜」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceReadout {
    /// 本机槽（宿主 +0x28 word，读链首段实参）。
    pub local_slot: i32,
    /// 资源条当前观察槽（`[CResourceBar+0x150]`——模型显式输入，缺省=本机
    /// 槽；玩家切换广播 `FUN_6f3b2860` 换值域）。
    pub observed_slot: i32,
    /// 观察槽==本机槽（`[+0x15c]==[+0x134]` 观察本 cover 判据）。
    pub cover_local: bool,
    /// 结果码（读链首段原值）。
    pub result: i32,
    /// gold 显示值（×10 编码态读侧 /10；**结构性推断标注**：gold↔state 1）。
    pub gold: i32,
    /// lumber 显示值（同上；lumber↔state 2 推断标注）。
    pub lumber: i32,
    /// 游戏结束触发站判据（`FUN_6f3ac2c0` 尾段：结果非零∧观察本 cover——
    /// 事件面布尔；触发体未投=E-0255 沿留⑧，不落后续行为）。
    pub game_over_armed: bool,
}

/// 读数站模型（纯函数）：值源=资源域值表（[`StateReader`]）。
///
/// asm 链（E-0255 §3 gold 站）：①`FUN_6f1c3330(本机槽)→FUN_6f039860()`＝
/// 结果码读；②非零=已分胜负→改读 `FUN_6f1c3330([+0x150])` 观察槽（未结束
/// 读本机槽）；③`FUN_6f039860() /10`＝×10 编码态读侧；④尾段观察本 cover
/// 判据→触发站布尔。值域缺槽（读面 None）=结构化缺席（不猜 0）。
pub fn resource_readout(
    local_slot: i32,
    observed_slot: Option<i32>,
    read: &StateReader,
) -> Option<ResourceReadout> {
    let result = game_result_code(local_slot, read)?;
    let observed = observed_slot.unwrap_or(local_slot);
    let cover_local = observed == local_slot;
    let decided = ResultCode::of(result).map(|c| c.decided()).unwrap_or(true);
    // 结果码域外（值表被写方越域污染）按「已分胜负」保守读观察槽——域门
    // 在 ResultCode::of 消费侧另有结构化面（本函数不 panic 不猜 0）。
    let value_slot = if decided { observed } else { local_slot };
    let gold = read(value_slot, STATE_GOLD).map(|v| player_state_read(v, STATE_GOLD))?;
    let lumber = read(value_slot, STATE_LUMBER).map(|v| player_state_read(v, STATE_LUMBER))?;
    Some(ResourceReadout {
        local_slot,
        observed_slot: observed,
        cover_local,
        result,
        gold,
        lumber,
        game_over_armed: decided && cover_local,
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
        // FUN_6f1c3360 真形：x∈{1,2}→10，否则（含 0 回绕）→1。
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
    fn resource_readout_follows_gold_station_chain() {
        // 未结束（结果 0）：读本机槽；/10 读侧。
        let read = table(&[(0, 0, 0), (0, 1, 5000), (0, 2, 2500)]);
        let r = resource_readout(0, None, &read).expect("全槽在域");
        assert_eq!(r.result, 0);
        assert!(r.cover_local);
        assert!(!r.game_over_armed, "未结束不触发");
        assert_eq!(r.gold, 500);
        assert_eq!(r.lumber, 250);
        assert_eq!(r.observed_slot, 0);
        // 已分胜负（结果 3）∧观察本 cover：值改读观察槽（==本机槽）+触发站
        // 判据在身。
        let read = table(&[(0, 0, 3), (0, 1, 8000), (0, 2, 0)]);
        let r = resource_readout(0, None, &read).unwrap();
        assert_eq!(r.gold, 800);
        assert!(r.game_over_armed, "结果非零∧观察本 cover");
        // 已分胜负∧观察他槽：值读观察槽，触发站判据不成立（观察非本 cover）。
        let read = table(&[(0, 0, 1), (1, 1, 9000), (1, 2, 3000), (0, 1, 1000)]);
        let r = resource_readout(0, Some(1), &read).unwrap();
        assert_eq!(r.observed_slot, 1);
        assert!(!r.cover_local);
        assert_eq!(r.gold, 900, "非零→改读观察槽 [+0x150]");
        assert_eq!(r.lumber, 300, "观察槽 lumber 同源读");
        assert!(!r.game_over_armed);
        // 观察槽显式 None=本机槽缺省。
        let read = table(&[(2, 0, 0), (2, 1, 10), (2, 2, 40)]);
        let r = resource_readout(2, None, &read).unwrap();
        assert_eq!(r.gold, 1);
        assert_eq!(r.lumber, 4);
    }

    #[test]
    fn readout_structurally_absent_on_missing_domain() {
        // 值域缺槽=结构化缺席（不猜 0）：结果码缺→None；gold 缺→None。
        let read = table(&[(0, 2, 100)]);
        assert!(resource_readout(0, None, &read).is_none(), "结果码缺");
        let read = table(&[(0, 0, 0), (0, 2, 100)]);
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
        // decided=非零（gold 站改读观察槽条件）。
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
        // 六域绑定 state 索引序（FUN_6f24baxx 六站实参）。
        assert_eq!(PLAYER_STATE_BIND_INDEX, [0, 1, 3, 4, 2, 2]);
    }

    #[test]
    fn agile_container_anchors_pins() {
        // 增补A 两极模型锚：容器数组/+0x0 结果码格/gold/lumber/胜负布尔/food 对。
        assert_eq!(AGILE_CONTAINER_ARRAY_OFF, 0x58);
        assert_eq!(AGILE_RESULT_CELL_OFF, 0x0);
        assert_eq!(AGILE_GOLD_CELL_OFF, 0x50);
        assert_eq!(AGILE_LUMBER_CELL_OFF, 0x60);
        assert_eq!(AGILE_WIN_LOSS_CELL_OFF, 0xf0);
        assert_eq!(AGILE_FOOD_CELL_OFF, (0x110, 0x120));
        // 增补B 胜负布尔唯一写站+缓存刷联动+AGILE 通用对象系统定性。
        assert_eq!(WIN_LOSS_WRITE_VA, 0x6f24_cf30);
        assert_eq!(WIN_LOSS_CACHE_REFRESH_VA, 0x6f24_d7b0);
        assert_eq!(AGILE_HANDLE_TABLE_VA, 0x6fbe_40a8);
    }

    #[test]
    fn six_key_matrix_three_columns_pins() {
        // 增补D 三列全谱：键↔state↔槽（键序对位；ba10=0x8026f↔+0x294 在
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
        // 三列互证：键序下 state 列与增补D 表逐行对合（0x8026f→2/0x80270→2）。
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
    }
}
