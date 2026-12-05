//! E-0264 增补⑥ 属性提供者发布体纯核（FUN_6f67fc20 生命侧／FUN_6f67fd40 法力侧）。
//!
//! 证据锚（`docs/evidence/e0264.md` 增补节 ⑥＋`evidence/summaries/e0264b-emu.txt` §3
//! ＋探针 `evidence/parsers/probe_e0264b_emu.py` §3，执行台 9 例门序／实参／落点）：
//!
//! - **翻案定性**：E-0264 面⑤旧读「死亡期双属性清零站」**非清零语义**——两体是
//!   属性提供者发布体：门过→把当前值推送／建节点挂到属性容器；门败→只退订。
//! - **同构门序**（生命侧 6 例＋法力侧 3 例）：
//!   1. 死亡位（`[u+0x5c]&0x100`）→ **只退订** `FUN_6f3c64f0(&句柄字段)` 且句柄
//!      字段清零（hp-dead 例：退订替身不写内存而 `[u+0xb4]` 归零＝发布体自身清零）；
//!   2. 生命侧另 `[u+0x20]&0x40` ∧ 符号非负（hp-no40／hp-neg 例：门败同落退订支）；
//!      法力侧另 上限>0（`FUN_6f03ae60` 读 `[u+0xc0/0xc4]` 句柄对→`[prov+0x84]`；
//!      mp-cap0 例 cap=0 → 退订）；
//!   3. 句柄字段非零（[u+0xb4]／[u+0xd8] 已有节点）→ `FUN_6f045670(节点,&值)` 推送，
//!      句柄保持（hp-push 例：ECX=句柄值本身、无建表调用）；
//!   4. 句柄字段为零 → `FUN_6f03af40`（生命侧）／`FUN_6f404e60`（法力侧）
//!      `(容器 [u+0x98]／[u+0xb8],&out,&值,0x6fbb81d4)` 建节点，句柄存回
//!      [u+0xb4]／[u+0xd8]（hp-create／mp-create 例）。
//!   建节点产物 {vt=0x6f952910, 引用计数, −1, −1} 经 `FUN_6f0454d0` 入容器表
//!   （在建节点真体内发生；**容器表本体未取证，不在本刀实现**）。
//!
//! 边界（沿留）：句柄解析 FUN_6f037350／建节点两体内部未逐；`[u+0x20]&0x40` 位与
//! 「符号」只按位与符号位描述（语义命名未证）；法力侧值类型按面⑤原读 int 承载
//! （执行台 §3 未钉 MP 值内容）；发布值的消费方接线归 HUD／血条域。

/// 发布体（生命侧 `unit+0xb0`）。
pub const FN_PUBLISH_LIFE: u32 = 0x6f67_fc20;
/// 发布体（法力侧 `unit+0xd4`）。
pub const FN_PUBLISH_MANA: u32 = 0x6f67_fd40;
/// 退订原语（实参=&句柄字段；执行台 ECX=句柄字段址）。
pub const FN_UNSUBSCRIBE: u32 = 0x6f3c_64f0;
/// 推送原语（ECX=节点句柄值、栈=&值）。
pub const FN_PUSH: u32 = 0x6f04_5670;
/// 建节点原语（生命侧；体内部经 [`FN_TABLE_INSERT`] 入容器表）。
pub const FN_CREATE_LIFE: u32 = 0x6f03_af40;
/// 建节点原语（法力侧；同上）。
pub const FN_CREATE_MANA: u32 = 0x6f40_4e60;
/// 容器表登记原语（建节点体内调用；本体未取证=沿留）。
pub const FN_TABLE_INSERT: u32 = 0x6f04_54d0;
/// 句柄解析原语（[u+0xc0/0xc4] 句柄对→提供者；本体未逐=沿留）。
pub const FN_HANDLE_RESOLVE: u32 = 0x6f03_7350;
/// 法力上限读体（读 `[提供者+0x84]`；hero 域 regen 同族 +0x78..+0x84 stat provider）。
pub const FN_MANA_CAP: u32 = 0x6f03_ae60;
/// 建节点第 4 参缺省键（执行台逐例钉值）。
pub const CREATE_KEY_DEFAULT: u32 = 0x6fbb_81d4;
/// 发布节点虚表（节点形 {vt, 引用计数, −1, −1}；E-0264 增补 ⑥）。
pub const NODE_VTABLE: u32 = 0x6f95_2910;

/// CUnit `+0xb0`：生命侧发布值（f32；执行台钉 4 字节位型直传）。
pub const OFF_LIFE_VALUE: u32 = 0xb0;
/// CUnit `+0xb4`：生命侧节点句柄字段（0=未建）。
pub const OFF_LIFE_NODE: u32 = 0xb4;
/// CUnit `+0xd4`：法力侧发布值（面⑤原读 int）。
pub const OFF_MANA_VALUE: u32 = 0xd4;
/// CUnit `+0xd8`：法力侧节点句柄字段（0=未建）。
pub const OFF_MANA_NODE: u32 = 0xd8;
/// CUnit `+0x98`：生命侧属性容器字段。
pub const OFF_LIFE_CONTAINER: u32 = 0x98;
/// CUnit `+0xb8`：法力侧属性容器字段。
pub const OFF_MANA_CONTAINER: u32 = 0xb8;
/// CUnit `+0xc0/0xc4`：stat provider 句柄对（=+0xb4 锚 +0xc/+0x10，FUN_6f03ae60 读）。
pub const OFF_PROVIDER_PAIR: u32 = 0xc0;

/// 死亡位（`[u+0x5c]` bit 0x100；E-0318 同位名 [`crate::world_runtime::unit_attrs::unit_flags_5c::DECAY_GUARD_100`]）。
pub const FLAG_DEATH: u32 = 0x0100;
/// 生命侧发布门位（`[u+0x20]` bit 0x40）。
pub const FLAG_LIFE_PUBLISH: u32 = 0x0040;

/// 发布侧别（值／句柄／容器三场偏移成组）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishSlot {
    /// 生命侧：值 [u+0xb0]（f32）、句柄 [u+0xb4]、容器 [u+0x98]。
    Life,
    /// 法力侧：值 [u+0xd4]、句柄 [u+0xd8]、容器 [u+0xb8]。
    Mana,
}

impl PublishSlot {
    /// 节点句柄字段偏移（[u+0xb4]／[u+0xd8]）。
    pub fn node_offset(self) -> u32 {
        match self {
            PublishSlot::Life => OFF_LIFE_NODE,
            PublishSlot::Mana => OFF_MANA_NODE,
        }
    }

    /// 属性容器字段偏移（[u+0x98]／[u+0xb8]）。
    pub fn container_offset(self) -> u32 {
        match self {
            PublishSlot::Life => OFF_LIFE_CONTAINER,
            PublishSlot::Mana => OFF_MANA_CONTAINER,
        }
    }

    /// 建节点原语（生命侧 FUN_6f03af40／法力侧 FUN_6f404e60）。
    pub fn create_fn(self) -> u32 {
        match self {
            PublishSlot::Life => FN_CREATE_LIFE,
            PublishSlot::Mana => FN_CREATE_MANA,
        }
    }

    /// 发布体站（生命侧 FUN_6f67fc20／法力侧 FUN_6f67fd40）。
    pub fn publish_fn(self) -> u32 {
        match self {
            PublishSlot::Life => FN_PUBLISH_LIFE,
            PublishSlot::Mana => FN_PUBLISH_MANA,
        }
    }
}

/// 发布值（侧别决定变体；执行台只钉生命侧 4 字节位型直传）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AttrValue {
    /// 生命侧 [u+0xb0]（f32）。
    Life(f32),
    /// 法力侧 [u+0xd4]（E-0264 面⑤原读 int；执行台 §3 未钉 MP 值内容=沿留）。
    Mana(i32),
}

/// 发布体单次调用落点（§3 九例三落点）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishOutcome {
    /// 门失败（死亡位或侧门）→ 退订＋句柄字段清零。
    Unsubscribed,
    /// 句柄已有节点 → 推送，句柄保持。
    Pushed,
    /// 句柄为零 → 建节点＋句柄存回。
    Created,
}

/// 发布体四原语宿（显式输入承载）。
///
/// 容器表本体（FUN_6f0454d0 登记的目标表结构）未取证——由实现方在
/// [`AttrPublishEnv::create`] 内部承载或显式拒面，纯核不触碰容器表。
pub trait AttrPublishEnv {
    /// `FUN_6f3c64f0` 退订（实参=&句柄字段；执行台 ECX=句柄字段址）。
    fn unsubscribe(&mut self, slot: PublishSlot);
    /// `FUN_6f045670` 推送（ECX=节点句柄值、栈=&值）。
    fn push(&mut self, slot: PublishSlot, node: u32, value: AttrValue);
    /// `FUN_6f03af40`（生命侧）／`FUN_6f404e60`（法力侧）建节点并回句柄；
    /// 体内部经 `FUN_6f0454d0` 入容器表（本体未取证=沿留）。
    fn create(&mut self, slot: PublishSlot, value: AttrValue) -> u32;
}

/// 生命侧发布体 `FUN_6f67fc20` 纯核。
///
/// 输入：`flags_5c`＝[u+0x5c]（死亡位）、`flags_20`＝[u+0x20]（0x40 门位）、
/// `life`＝[u+0xb0]（f32 符号位判读）、`node`＝[u+0xb4] 句柄字段（读写）。
pub fn publish_life(
    env: &mut dyn AttrPublishEnv,
    flags_5c: u32,
    flags_20: u32,
    life: f32,
    node: &mut u32,
) -> PublishOutcome {
    let gate = (flags_20 & FLAG_LIFE_PUBLISH) != 0 && !life.is_sign_negative();
    publish_core(
        env,
        PublishSlot::Life,
        (flags_5c & FLAG_DEATH) != 0,
        gate,
        AttrValue::Life(life),
        node,
    )
}

/// 法力侧发布体 `FUN_6f67fd40` 纯核。
///
/// 输入：`flags_5c`＝[u+0x5c]（死亡位）、`mana_cap`＝`FUN_6f03ae60` 的读数
/// （[u+0xc0/0xc4] 句柄对→[prov+0x84]，调用方先读）、`mana`＝[u+0xd4]、
/// `node`＝[u+0xd8] 句柄字段（读写）。
pub fn publish_mana(
    env: &mut dyn AttrPublishEnv,
    flags_5c: u32,
    mana_cap: f32,
    mana: i32,
    node: &mut u32,
) -> PublishOutcome {
    publish_core(
        env,
        PublishSlot::Mana,
        (flags_5c & FLAG_DEATH) != 0,
        mana_cap > 0.0,
        AttrValue::Mana(mana),
        node,
    )
}

/// 同构门序核（两体唯一分岔＝侧别与侧门谓词）。
fn publish_core(
    env: &mut dyn AttrPublishEnv,
    slot: PublishSlot,
    dead: bool,
    gate: bool,
    value: AttrValue,
    node: &mut u32,
) -> PublishOutcome {
    // 门序①②：死亡位→只退订；侧门败→同落退订支（hp-no40/hp-neg/mp-cap0 例）。
    // 退订后句柄字段清零（hp-dead 例钉：替身不写内存而字段归零）。
    if dead || !gate {
        env.unsubscribe(slot);
        *node = 0;
        return PublishOutcome::Unsubscribed;
    }
    // 门序③：句柄已有节点 → 推送，句柄保持（hp-push 例 ECX=句柄值本身）。
    if *node != 0 {
        env.push(slot, *node, value);
        return PublishOutcome::Pushed;
    }
    // 门序④：句柄为零 → 建节点＋句柄存回（hp-create/mp-create 例）。
    *node = env.create(slot, value);
    PublishOutcome::Created
}

/// 死亡衔接（产品侧入口＝[`state::kill_unit`](super::state::kill_unit)）。
///
/// 原版退订站＝死亡处理器 `FUN_6f656da0` 调 FUN_6f67fc20／FUN_6f67fd40（E-0264
/// 面⑤ callee 级＋增补 ⑥：死亡位→只退订）。产品把该两站衔接在死亡入口：
/// 对两侧各记两跳（发布体站＋退订原语站）并把句柄字段清零；**不清任何属性值**
/// （生命值域归 E-0240 生命链、法力值域归 hero 域——翻案结论：死亡期不清零）。
pub fn death_unsubscribe(state: &mut super::UnitAttrState, unit: i32) {
    let (mut life_node, mut mana_node) = match state.records.get(&unit) {
        Some(r) => (r.life_attr_node, r.mana_attr_node),
        None => (0, 0),
    };
    {
        let mut env = DeathUnsubEnv { state, unit };
        // 死亡位=1 → 门序①直接落退订支；侧门实参不参与判读（置 0／0.0 占位）。
        let _ = publish_life(&mut env, FLAG_DEATH, 0, 0.0, &mut life_node);
        let _ = publish_mana(&mut env, FLAG_DEATH, 0.0, 0, &mut mana_node);
    }
    // 只在单位记录已存在时回写句柄清零（两值本就为 0；不为未登记单位凭空建档）。
    if state.records.contains_key(&unit) {
        let rec = state.record_or_default_mut(unit);
        rec.life_attr_node = life_node;
        rec.mana_attr_node = mana_node;
    }
}

/// 死亡路记录宿（只走退订支；push／create 门序不达——落空占位非行为面）。
struct DeathUnsubEnv<'a> {
    state: &'a mut super::UnitAttrState,
    unit: i32,
}

impl AttrPublishEnv for DeathUnsubEnv<'_> {
    fn unsubscribe(&mut self, slot: PublishSlot) {
        let node = match self.state.records.get(&self.unit) {
            Some(r) if slot == PublishSlot::Life => r.life_attr_node,
            Some(r) => r.mana_attr_node,
            None => 0,
        };
        self.state.push_trace(
            "attr_publish_station",
            slot.publish_fn(),
            self.unit,
            &[node],
        );
        self.state.push_trace(
            "attr_unsubscribe",
            FN_UNSUBSCRIBE,
            self.unit,
            &[slot.node_offset(), node],
        );
    }

    fn push(&mut self, _slot: PublishSlot, _node: u32, _value: AttrValue) {
        // 死亡路不达（门序先行退订）。
    }

    fn create(&mut self, _slot: PublishSlot, _value: AttrValue) -> u32 {
        // 死亡路不达（门序先行退订）。
        0
    }
}
