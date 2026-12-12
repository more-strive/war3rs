//! P2 承伤数值管线——CUnit::ReceiveDamage 0x6f67dc40 门序的可执行转录（E-0240
//! 班H/I/J/L 消费 + E-0247/E-0248 死亡跨越边界；2026-11-17 消费刀，纯消费零新
//! 取证）。
//!
//! 定位（任务边界）：`damage.rs` 入口契约背后的**承伤计算**——从 vt+0x120 四实参
//! 形状到生命写终端/差报/死亡跨越的整条数值链。**不是模型层近似**：每步门序、
//! 位判定与算子选择全部按登记伪码落码；未闭合运行期域一律显式供给或结构化拒绝
//! （不吞调用、不拿磁盘零值/常识常数顶替）。
//!
//! ## 证据锚（全部在库）
//!
//! - **E-0240 班H**（`evidence/summaries/parallel-ev-damage-20261116_h-slots.txt`，
//!   FUN_6f67dc40 全伪码）——门序骨架：
//!   ①已死门 `[unit+0x5c]&0x100 → *out=0.0 返`（E-0247 §4：重复写零防线）；
//!   ②logging 门 `local_18 = q_6f66ea60(1)≠0 ∧ [0x5c]&0x2000000≠0`（1=跳过护甲
//!   公式+护甲类恒 4）；③dt 位掩码四魔数**位型精确相等**分类
//!   {0x2,0x4,0x800000,0x10000}+FUN_6f02a380(0) 配置门→bVar1/bVar2→豁免链
//!   vt+0x11c / [+0x15c]>0 / [+0x158]>0 命中即 *out=0.0 返；④近战反击钩
//!   （+0x5c bit4 ∧ 源在场 ∧ 包 flags&4==0 → FUN_6f677900，体未逐=意图）；
//!   ⑤修正器两轮：一轮掩码对 `[+0x1dc]&[+0x1e0]≠全一` 才走查（vt+0xf8 类别==1
//!   即时臂 vt+0xfc 原地改包；余类别聚位），**格挡位 flags&4**（一轮后判定），
//!   flags&2==0 通知域（FUN_6f3585d0/FUN_6f650fd0=意图），flags&0x10 吸收→
//!   零事件+返 0；⑥FUN_6f6357c0 终算步（钩意图）；⑦零量门（amount==0.0 ∨
//!   [unit+0x20] bit8 ∧ 包 flags&0x20==0 → 零事件+返 0）；⑧二轮按位 1..8
//!   升序取**每类首节点** vt+0xfc，改零即断；⑨夹取：负值∧attacktype≠0→0、
//!   上限 `min(amount, DAT_6fbb81d8)`；⑩护甲支（logging==0 ∧ dt==0x2→
//!   FUN_6f64fbf0）；⑪FUN_6f64d7f0 DamageBonus（≠cap 才记账）+Ethereal 带
//!   `[0x6fbec34c+attacktype*4]`（三重门）；⑫归因域切换（会话门+源在场→
//!   +0x268 旗对四分支）；⑬FUN_6f67f340 承伤通知（0x80234 在册门+对象级
//!   min(final, life) 封顶）；⑭落血门→vt+0x128 Heal(−final)→`*out=−实际`。
//! - **E-0240 班I**（`…_i-lethal.txt`）——护甲双模式 FUN_6f64fbf0 全伪码：
//!   `armor≥0`（含 −0.0）→「DefenseArmor」getter+乘/加/除软浮点链=乘数
//!   `1/(1+armor×DA)`（+1.0 常量操作数=链序推导，开放点 R-RD-4）；`armor<0`
//!   （含 NaN）→trunc 取负、`i≠−0x14 ∧ −i>0x13` 夹 0x14、`DAT_6fbec2f8[i]`
//!   表读（表=运行期初始化域=显式供给；NaN→INT_MIN 野索引=原版 UB=结构化
//!   拒绝）。软浮点：加 FUN_6f0529d0/减夹取 FUN_6f0528b0 全伪码。
//! - **E-0240 班I** FUN_6f64d7f0 全伪码——DamageBonus 惰初始化（DAT_6fb69e6c
//!   一次性旗）：七类键 `DamageBonus{Spells,Normal,Pierce,Siege,Magic,Chaos,Hero}`
//!   ×8 项落平坦表（基址带 0x6fbec328/348/368/388/3a8/3c8/3e8 +0x40..0x5c，
//!   展平基 0x6fbec368）+`EtherealDamageBonus`×7 **乱序槽映射**
//!   {cfg0→槽1,cfg1→2,cfg2→3,cfg3→4,cfg4→5,cfg5→0,cfg6→6}（槽带 0x6fbec34c）；
//!   查表 `*out=[0x6fbec368][armor_idx+attack_class*8]`（attack_class 实参=
//!   寄存器形登记不可见→取 packet.attack_type=链序推导，开放点 R-RD-2）。
//! - **E-0240 班J/L**（`…_j-field.txt`/`…_l-difftail.txt`）——生命写终端
//!   FUN_6f10e2c0 全伪码：软加→夹取 `[+0x80,+0x84]`（`min≤v` 才保留 v 否则取
//!   min 带；`max≤v ∧ v≠max` 才夹 max——**v==max 原值保留、NaN 取 min 带**）→
//!   写 `[+0x78]`→FUN_6f10e820（总门 `[prop+0x4f]&1==0`）→FUN_6f10d800
//!   `[prop+0x64]` 链逐监听 `vt+0x20(差报，报体满写窗 0x2C)`；FUN_6f652e30 Heal=读旧→软加→
//!   setter→CEvent 0xd01e6（FUN_6f6337a0）→读新→软减=实际；FUN_6f67b310
//!   SetLife=max(v,0.0)→setter（NaN→0.0）；FUN_6f65e010（0x80234 在册门
//!   FUN_6f0566d0+归因对+发射）；FUN_6f64cc20（掩码对门+vt+0x170 逐监听）；
//!   FUN_6f02a4b0 两级 getter 全伪码（自定义表在场 [+4]/[+8] 非零→命中才读；
//!   否则默认表，**缺省 0.0=DAT_6fbb81d4**）。
//! - **E-0247**（`docs/evidence/e0247.md`）——死亡跨越=差报监听者域（判定站
//!   FloatListener key=0xd019f dir=0 带下沿=**DAT_6fb593e0=0.4f**＋半宽
//!   **0.005f**〔`[0x6fbc5fd8]`，enters-band 判据体 `0x6f10e8c0`〕+守卫再检体
//!   FUN_6f470310 ≥1 支阻死→FUN_6f671540 置 0x100∪0x20）；落血后同位检查⇒
//!   0x100 位在写链内置位（观察者复位支以位==0 为门）。本刀复用
//!   [`crate::entity_store::death_gate_e0247`] 四参门（旧值/新值/armed/阻死；
//!   同证据单一源；`script_runtime::trigger_events::death_gate` 同证据，测试互证）。
//! - **E-0248**（`docs/evidence/e0248.md`）——FUN_6f03afb0=通用 float 属性
//!   setter（槽域解析→读旧→软浮点→夹取→写终端）；差报布局与 tag 与
//!   E-0247 §4 同值（「36B」记法勘正＝报体满写窗 0x2C〔+0..+0x28 共 11 dword〕，
//!   见 `docs/evidence/e0247.md` 勘误注记一(a)；E-0240 §⑤ 登记 9 dword 像见
//!   [`FloatDiffReport`]）。
//! - **E-0211 增补N**（`evidence/summaries/e0211n-binops.txt` §2，注册消费口径）：
//!   软浮点加/减/乘 FUN_6f0529d0/28b0/27e0=IEEE-754 binary32 标准语义=
//!   **宿主 f32**；**real 除 FUN_6f052af0=位同（含 ±0/相等）→恰 1.0f；否则
//!   b×近似倒数(c)**（FUN_6f053ff0 表法位保留，表 0x6f952fc0 起 1025×u32）——
//!   [`RECIP_TABLE`]/[`recip_approx`] 与 `script_runtime::stream_vm` 同源复制
//!   （表=read_bytes 直读转录；钉值互证 1.0/3.0→0x3EAAAAAB=既有 jass 套件同值）。
//!
//! ## 未闭合运行期域（显式供给=纪律，不拿磁盘零/常识常数顶替）
//!
//! 夹取上限 DAT_6fbb81d8（写方未证=E-0240 未决②）→[`RuntimeGlobals::cap_6fbb81d8`]；
//! 负护甲表 DAT_6fbec2f8[0..21]（写方未证）→[`RuntimeGlobals::negative_armor_table`]；
//! 友伤乘数 DAT_6fbb8248→[`RuntimeGlobals::friendly_mult_6fbb8248`]；
//! 玩家 +0x268 旗对→[`ReceiveDamageInputs`] 两字段（a/b=调用序，身份开放点
//! R-RD-3）；FUN_6f66ea60(1)/FUN_6f02a380(0)/FUN_6f6952xx/FUN_6f66e630/vt+0x11c
//! 查询体未逐→命名 bool 逐锚供给；GamePlay 常量表内容→[`GamePlaySource`] trait
//! （两级优先结构已证）。缺证环节→[`DamageBlocked::Unclosed`] 结构化拒绝。
//!
//! ## 开放点（登记债；详见任务记录 `.zcode/plans/dev-receive-damage-e0240.md`）
//!
//! R-RD-1 记账原语 FUN_6f6971c0 操作数接线 Ghidra 不透明（乘入 ctx+0x10=与
//! 「落血前重读携带乘积」自洽的唯一读法；ctx+0x18 第二写目标不承载）；
//! R-RD-2 attack_class 寄存器实参不可见（取 packet.attack_type）；R-RD-3 归因
//! 两旗 ECX 身份不可辨（结构四分支如实转录）；R-RD-4 护甲正支 +1.0 常量操作数；
//! R-RD-5 护甲记账包裹支（`M≤cap→FUN_6f0528b0(…)`/否则记 0.0）操作数不可见，
//! 本刀按记 M 直乘承载。
//!
//! ## 明确不覆盖（交付 G）
//!
//! 自动攻击启动/弹道、空间枚举（E-0240 未决⑤）、延迟伤害激发（未决⑥）、
//! 0x80234/0x80235/0x80259 触发器真实分发（=trigger_events 域）、死亡处理器
//! FUN_6f656da0 七步业务（赏金/尸体/旗标=运行期域）、对象级监听 vt+0x170 真实
//! 派发、近战反击 FUN_6f677900/FUN_6f3585d0/FUN_6f650fd0/FUN_6f6357c0（未决⑦族
//! =journal 意图面）、weapontype 消费点（未决③）、SetUnitState/SetWidgetLife/
//! KillUnit native 消费（体在档未消费）。

use crate::entity_store::{death_gate_e0247, DeathGateOutcome};
use crate::world_runtime::damage::{UnitRef, WidgetDamageData};

// ── 子模块注记：软浮点除、GamePlay 常量、护甲、生命域、管线输入域与 journal/结果域各自成文件；锚表与门序主体留根 ──
mod defense;
mod gameplay;
mod inputs;
mod journal;
mod life;
mod soft_div;

pub use defense::*;
pub use gameplay::*;
pub use inputs::*;
use journal::push_notify;
pub use journal::*;
pub use life::*;
pub use soft_div::*;
/// 承伤面域体/字段锚与站点常量（E-0240 班H/I/J/L raw 钉值；只锚证据面）。
#[allow(dead_code)] // 锚表=文档面
pub mod rd_va {
    /// `CUnit::ReceiveDamage`（vt+0x120 覆写体；CUnit vtable=0x6fa4a704）。
    pub const RECEIVE_DAMAGE_CUNIT: u32 = 0x6f67_dc40;
    /// DefenseArmor 双模式护甲（正支公式/负支表读）。
    pub const DEFENSE_ARMOR: u32 = 0x6f64_fbF0;
    /// DamageBonus 七类平坦表惰初始化+查表。
    pub const DAMAGE_BONUS: u32 = 0x6f64_d7f0;
    /// GamePlay 常量两级 getter（自定义表在场门→默认表）。
    pub const GAMEPLAY_GETTER: u32 = 0x6f02_a4b0;
    /// 通用 float 属性 setter（槽域解析→读旧→软浮点→夹取→写终端）。
    pub const FLOAT_SETTER: u32 = 0x6f03_afb0;
    /// 生命写终端（夹取 [+0x80,+0x84]→写 +0x78→差报）。
    pub const LIFE_WRITE_TERMINAL: u32 = 0x6f10_e2c0;
    /// 差报分发尾钩（总门 [prop+0x4f]&1）。
    pub const DIFF_DISPATCH: u32 = 0x6f10_e820;
    /// 差报监听者链走查（[prop+0x64] 链 vt+0x20）。
    pub const DIFF_WALK: u32 = 0x6f10_d800;
    /// `CUnit::Heal`（vt+0x128；落血=HP 唯一变更咽喉）。
    pub const HEAL_CUNIT: u32 = 0x6f65_2e30;
    /// `CUnit::SetLife`（vt+0x124；max(v,0)→setter）。
    pub const SET_LIFE_CUNIT: u32 = 0x6f67_b310;
    /// SetLife/Heal 共同尾钩（CEvent key=0xd01e6）。
    pub const CEVENT_LIFE_CHANGED: u32 = 0x6f63_37a0;
    /// 承伤通知（0x80234 事件+对象级监听 min(final,life) 封顶）。
    pub const DAMAGE_NOTIFY: u32 = 0x6f67_f340;
    /// 0x80234 事件发射体（在册门 FUN_6f0566d0）。
    pub const DAMAGE_EVENT_EMITTER: u32 = 0x6f65_e010;
    /// 对象级承伤监听通知（掩码对门+vt+0x170 逐监听）。
    pub const OBJECT_LISTENER_NOTIFY: u32 = 0x6f64_cc20;
    /// 侵入链表 walker（修正器链/对象监听链同设施）。
    pub const INTRUSIVE_WALKER: u32 = 0x6f04_4150;
    /// 软浮点加（FUN_6f0529d0=IEEE binary32 注册口径）。
    pub const SOFT_ADD: u32 = 0x6f05_29d0;
    /// 软浮点减夹取（FUN_6f0528b0）。
    pub const SOFT_SUB: u32 = 0x6f05_28b0;
    /// 软浮点乘（FUN_6f0527e0）。
    pub const SOFT_MUL: u32 = 0x6f05_27e0;
    /// real 除（FUN_6f052af0=位同→1.0f；否则 b×近似倒数）。
    pub const ENGINE_DIV: u32 = 0x6f05_2af0;
    /// 近似倒数表基址（1025×u32）。
    pub const RECIP_TABLE: u32 = 0x6f95_2fc0;
    /// 生命变化 CEvent 键。
    pub const KEY_LIFE_CHANGED: u32 = 0x000d_01e6;
    /// 承伤触发器族键。
    pub const KEY_DAMAGE_EVENT: u32 = 0x80234;
    /// 死亡早警带下沿锚（DAT_6fb593e0=0.4f，半宽 0.005f；门本体=entity_store::death_gate_e0247）。
    pub const EARLY_WARN_LIMIT_ADDR: u32 = 0x6fb5_93e0;
    /// CUnit vtable（对合 E-0240 已钉值）。
    pub const VTABLE_CUNIT: u32 = 0x6fa4_a704;
    // ── vtable 槽 ──
    /// vt+0x120 承伤槽。
    pub const VT_DAMAGE: u32 = 0x120;
    /// vt+0x124 生命写槽（SetLife）。
    pub const VT_SET_LIFE: u32 = 0x124;
    /// vt+0x128 治疗槽（落血咽喉）。
    pub const VT_HEAL: u32 = 0x128;
    /// vt+0x12C 生命读槽。
    pub const VT_LIFE_READ: u32 = 0x12c;
    /// vt+0x0f8 修正器类别查询槽。
    pub const VT_MODIFIER_CATEGORY: u32 = 0x0f8;
    /// vt+0x0fc 修正器原地改包槽。
    pub const VT_MODIFIER_APPLY: u32 = 0x0fc;
    /// vt+0x11c dt 豁免查询槽。
    pub const VT_IMMUNITY_QUERY: u32 = 0x11c;
    /// vt+0x170 对象级承伤监听槽。
    pub const VT_OBJECT_LISTENER: u32 = 0x170;
    // ── CUnit 字段偏移（班H 伪码 dword 索引×4 换算） ──
    /// +0x5c 旗标 dword（0x100 死亡位/bit4 反击/bit13 0x2000/bit25 0x2000000）。
    pub const OFF_FLAGS: u32 = 0x5c;
    /// +0x20 dword bit8（零量组合门）。
    pub const OFF_FLAG20: u32 = 0x20;
    /// +0x158 计数（bVar2 豁免/Ethereal 门）。
    pub const OFF_COUNTER_158: u32 = 0x158;
    /// +0x15c 计数（bVar1 豁免）。
    pub const OFF_COUNTER_15C: u32 = 0x15c;
    /// +0xE0 护甲值（float；FUN_6f64fbf0 实参）。
    pub const OFF_ARMOR: u32 = 0xe0;
    /// +0xE4 护甲类（DamageBonus armor_idx 源；logging 模式恒 4）。
    pub const OFF_ARMOR_CLASS: u32 = 0xe4;
    /// +0x1dc 修正器掩码 A。
    pub const OFF_MASK_A: u32 = 0x1dc;
    /// +0x1e0 修正器掩码 B。
    pub const OFF_MASK_B: u32 = 0x1e0;
    /// +0x94/+0x95 观察者归因对（−1,−1=复位值）。
    pub const OFF_OBS_A: u32 = 0x94;
    /// +0x95 观察者归因对第二 dword。
    pub const OFF_OBS_B: u32 = 0x98;
    /// 生命 stat 块 +0x78 当前值。
    pub const OFF_LIFE_VALUE: u32 = 0x78;
    /// 生命 stat 块 +0x80 下带。
    pub const OFF_LIFE_MIN: u32 = 0x80;
    /// 生命 stat 块 +0x84 上带。
    pub const OFF_LIFE_MAX: u32 = 0x84;
    /// 生命 stat 块 +0x4f 差报总门位（bit0=抑制）。
    pub const OFF_DIFF_GATE: u32 = 0x4f;
    /// 生命 stat 块 +0x64 差报监听者链头。
    pub const OFF_LISTENERS: u32 = 0x64;
    // ── 运行期初始化域（值=显式供给；地址只锚证据面） ──
    /// 负护甲表基（21×f32，idx∈[0,20]）。
    pub const NEG_ARMOR_TABLE: u32 = 0x6fbe_c2f8;
    /// EtherealDamageBonus 槽带基（7×f32，乱序槽映射）。
    pub const ETHEREAL_ARRAY: u32 = 0x6fbe_c34c;
    /// DamageBonus 平坦表展平基（56×f32=七类×8）。
    pub const BONUS_FLAT: u32 = 0x6fbe_c368;
    /// 夹取上限（运行期值；写方未证=E-0240 未决②）。
    pub const CAP_ADDR: u32 = 0x6fbb_81d8;
    /// 友伤域乘数（运行期值）。
    pub const FRIENDLY_MULT: u32 = 0x6fbb_8248;
    /// 零常量 DAT_6fbb81d4=0.0f（缺省/零事件值）。
    pub const ZERO_CONST: u32 = 0x6fbb_81d4;
}

/// 门序位常量（班H 伪码立即数）。
pub mod gates {
    /// CUnit +0x5c bit8=死亡位（首门=重复写零防线；写链内置位=E-0247）。
    pub const FLAG_DEAD: u32 = 0x100;
    /// CUnit +0x5c bit2（byte+0x17&4）=近战反击使能。
    pub const FLAG_COUNTERATTACK: u32 = 0x4;
    /// CUnit +0x5c bit13=落血窗瞬置位（前置 OR/后置条件清）。
    pub const FLAG_0X2000: u32 = 0x2000;
    /// CUnit +0x5c bit25=logging 门联因子。
    pub const FLAG_STATS: u32 = 0x0200_0000;
    /// 包 flags bit1（0x2）==0 才进通知域。
    pub const CTX_FLAG_2: u32 = 0x2;
    /// 包 flags bit2（0x4）=格挡位（一轮修正器后判定）。
    pub const CTX_FLAG_4: u32 = 0x4;
    /// 包 flags bit3（0x8）=0x2000 瞬置域使能。
    pub const CTX_FLAG_8: u32 = 0x8;
    /// 包 flags bit4（0x10）=吸收→零事件+返 0。
    pub const CTX_FLAG_10: u32 = 0x10;
    /// 包 flags bit5（0x20）=+0x20 bit8 组合门否定位。
    pub const CTX_FLAG_20: u32 = 0x20;
    /// 包 flags bit6（0x40）=FUN_6f650fd0 意图门。
    pub const CTX_FLAG_40: u32 = 0x40;
    /// 包 flags bit9（0x200）=FUN_6f3585d0 意图否定位。
    pub const CTX_FLAG_200: u32 = 0x200;
    /// dt 位掩码==0x2（位型精确相等）=护甲支判定位。
    pub const DT_BIT_ARMOR: u32 = 0x2;
    /// dt 位掩码四魔数（位型精确相等分类=豁免检查跳过带）。
    pub const DT_MAGIC_MASKS: [u32; 4] = [0x2, 0x4, 0x0080_0000, 0x0001_0000];
    /// 修正器二轮类别位域（1..9 升序）。
    pub const MODIFIER_ROUND2_BITS: u32 = 0x1fe;
}
/// CUnit::ReceiveDamage 门序全转录。
///
/// 参数序=`state`（单位域像，含生命周期旗/护甲/掩码/生命域）、`globals`
/// （运行期全局+惰缓存）、`gameplay`（GamePlay 常量源）、`inputs`（逐调用
/// 查询/旗标）、`modifiers`（修正器链，切片序=走查序）、`packet`（vt+0x120
/// param_2 的 WidgetDamageData——原地承载修正器/记账改写）。
///
/// 返回：`Ok`=落血完成（含死亡跨越三态）；`Err`=门序拒绝或结构化未闭合拒绝
/// （状态除 journal 注记外零变化——修正器臂的包改写与 flags 意图如实保留）。
#[allow(clippy::too_many_arguments)]
pub fn receive_damage(
    state: &mut UnitDamageState,
    globals: &mut RuntimeGlobals,
    gameplay: &dyn GamePlaySource,
    inputs: &ReceiveDamageInputs,
    modifiers: &mut [&mut dyn DamageModifier],
    packet: &mut WidgetDamageData,
) -> Result<DamageApplied, DamageRefused> {
    let mut journal: Vec<RdStep> = Vec::new();

    // ── 门①：已死防线（班H 首门；E-0247 §4）。
    if state.flags_0x5c & gates::FLAG_DEAD != 0 {
        return Err(DamageRefused {
            blocked: DamageBlocked::DeadGate,
            journal,
        });
    }

    // ── 门②：logging 门（local_18 = q66ea60≠0 ∧ +0x5c&0x2000000≠0）；
    //    护甲类 local_20：local_18==0→+0xE4，else 恒 4。
    let skip_armor_mode = inputs.q_66ea60_nonzero && state.flags_0x5c & gates::FLAG_STATS != 0;
    let armor_class: i32 = if skip_armor_mode {
        4
    } else {
        state.armor_class_e4
    };

    // ── 门③：dt 分类（四魔数位型精确相等+配置门）→豁免链。
    let dt_bits = packet.dt_bitmask;
    let (bv1, bv2) = if inputs.q_02a380_nonzero {
        (
            inputs.q_6f695270_nonzero || inputs.q_6f6952a0_nonzero,
            inputs.q_6f6952b0_nonzero || inputs.q_6f695300_nonzero,
        )
    } else if gates::DT_MAGIC_MASKS.contains(&dt_bits) {
        (false, false)
    } else {
        (true, false)
    };
    if bv1 {
        if state.vt_11c_hit {
            return Err(DamageRefused {
                blocked: DamageBlocked::DtImmunity {
                    class: DtImmunityClass::Class1,
                    source: ImmunitySource::Vt11c,
                },
                journal,
            });
        }
        if state.counter_15c > 0 {
            return Err(DamageRefused {
                blocked: DamageBlocked::DtImmunity {
                    class: DtImmunityClass::Class1,
                    source: ImmunitySource::Counter15c,
                },
                journal,
            });
        }
    } else if bv2 && state.counter_158 > 0 {
        return Err(DamageRefused {
            blocked: DamageBlocked::DtImmunity {
                class: DtImmunityClass::Class2,
                source: ImmunitySource::Counter158,
            },
            journal,
        });
    }

    // ── 门④：近战反击钩（意图；体未逐）。
    if state.flags_0x5c & gates::FLAG_COUNTERATTACK != 0
        && packet.source.get() != 0
        && packet.flags & gates::CTX_FLAG_4 == 0
    {
        journal.push(RdStep::CounterattackHook {
            source: packet.source,
        });
    }

    // ── 门⑤：修正器一轮（掩码对≠全一才走查；类别==1 即时臂；余聚位）。
    let mut pending_bits: u32 = 0;
    if state.mask_1dc & state.mask_1e0 != 0xffff_ffff {
        for node in modifiers.iter() {
            let cat = node.category();
            if cat == 1 {
                node.apply(packet);
                journal.push(RdStep::ModifierApplied {
                    round: 1,
                    category: 1,
                });
            } else if cat != 0 {
                pending_bits |= 1u32 << (cat & 31);
            }
        }
    }

    // ── 门⑥：格挡位（一轮修正器后判定）。
    if packet.flags & gates::CTX_FLAG_4 != 0 {
        return Err(DamageRefused {
            blocked: DamageBlocked::BlockFlag,
            journal,
        });
    }

    // ── 门⑦：flags&2==0 通知域（意图面）。
    if packet.flags & gates::CTX_FLAG_2 == 0 {
        let mut u12 = false;
        if packet.flags & gates::CTX_FLAG_200 == 0
            && packet.source.get() != 0
            && inputs.q_66e630_nonzero
        {
            u12 = true;
            journal.push(RdStep::AcquireNotify);
        }
        if packet.flags & gates::CTX_FLAG_40 == 0 {
            journal.push(RdStep::CallForHelpIntent { with_acquire: u12 });
        }
    }

    // ── 门⑧：吸收位→零事件+返 0。
    let source_present = packet.source.get() != 0;
    if packet.flags & gates::CTX_FLAG_10 != 0 {
        push_notify(&mut journal, inputs, state, source_present, 0.0);
        journal.push(RdStep::ZeroDamageEvent);
        return Err(DamageRefused {
            blocked: DamageBlocked::AbsorbFlag,
            journal,
        });
    }

    // ── 门⑨：终算步（钩意图）。
    journal.push(RdStep::PreFinalStep);

    // ── 门⑩：零量门。
    let unit_flag8 = state.byte_20_bit8;
    let zero_packet = packet.amount == 0.0;
    let unit_flag_gate = unit_flag8 && packet.flags & gates::CTX_FLAG_20 == 0;
    if zero_packet || unit_flag_gate {
        push_notify(&mut journal, inputs, state, source_present, 0.0);
        journal.push(RdStep::ZeroDamageEvent);
        return Err(DamageRefused {
            blocked: DamageBlocked::ZeroAmount {
                zero_packet,
                unit_flag_gate,
            },
            journal,
        });
    }

    // ── 门⑪：修正器二轮（位 1..8 升序、每类首节点 vt+0xfc；改零即断）。
    if pending_bits != 0 {
        for cat in 1..9u32 {
            if pending_bits & (1u32 << cat) != 0 && state.mask_1dc & state.mask_1e0 != 0xffff_ffff {
                if let Some(idx) = modifiers.iter().position(|n| n.category() == cat) {
                    modifiers[idx].apply(packet);
                    journal.push(RdStep::ModifierApplied {
                        round: 2,
                        category: cat,
                    });
                    if packet.amount == 0.0 {
                        push_notify(&mut journal, inputs, state, source_present, 0.0);
                        journal.push(RdStep::ZeroDamageEvent);
                        return Err(DamageRefused {
                            blocked: DamageBlocked::ModifierZeroed { category: cat },
                            journal,
                        });
                    }
                }
            }
        }
    }

    // ── 夹取：负值∧attacktype≠0→0；上限 min(·, DAT_6fbb81d8)。
    let mut clamped = packet.amount;
    if clamped < 0.0 && packet.attack_type != 0 {
        clamped = 0.0;
    }
    if globals.cap_6fbb81d8 <= clamped {
        clamped = globals.cap_6fbb81d8;
    }

    // ── 护甲支（logging==0 ∧ dt 位型==0x2）→FUN_6f64fbf0→记账乘入包。
    let mut armor_multiplier = None;
    if !skip_armor_mode && dt_bits == gates::DT_BIT_ARMOR {
        let m = defense_armor_multiplier(state.armor_e0, globals, gameplay).map_err(|r| {
            DamageRefused {
                blocked: DamageBlocked::Unclosed(r),
                journal: journal.clone(),
            }
        })?;
        armor_multiplier = Some(m);
        // 记账→ctx+0x10（FUN_6f6971c0 链序推导=R-RD-1；ctx+0x18 第二写不承载）。
        packet.amount *= m;
    }

    // ── DamageBonus（≠cap 才记账）。
    let mut bonus_multiplier = None;
    {
        let b = globals
            .bonus
            .damage_bonus(gameplay, armor_class, packet.attack_type)
            .map_err(|r| DamageRefused {
                blocked: DamageBlocked::Unclosed(r),
                journal: journal.clone(),
            })?;
        if b != globals.cap_6fbb81d8 {
            bonus_multiplier = Some(b);
            packet.amount *= b;
        }
    }

    // ── Ethereal（源==0 ∨ 配置门 ∨ q66e630）∧ +0x158>0 ∧ 值≠cap。
    let mut ethereal_multiplier = None;
    if packet.source.get() == 0 || inputs.q_02a380_nonzero || inputs.q_66e630_nonzero {
        if state.counter_158 > 0 {
            let e = globals.bonus.ethereal_bonus(gameplay, packet.attack_type);
            if e != globals.cap_6fbb81d8 {
                ethereal_multiplier = Some(e);
                packet.amount *= e;
            }
        }
    }

    // ── 终值（班H 伪码形）：`final = (重读 ctx+0x10 ≤ 夹取值) ? 夹取值 : 重读值`
    //    = max(乘积, min(原量, cap))。cap 运行期值=未决②（显式供给）；
    //    cap=0 读法唯一自洽：正量=伤害不封顶（乘积直过）、负量=治疗增幅封顶原量。
    let mut final_amount = packet.amount;
    if packet.amount <= clamped {
        final_amount = clamped;
    }

    // ── 归因域切换（会话门∧源在场；+0x268 旗对四分支）。
    if inputs.session_gate_04efb0_record_flag2 && packet.source.get() != 0 {
        let (fa, fb) = (inputs.record_flag_a_268, inputs.record_flag_b_268);
        if fa == 0 {
            if fb != 0 {
                let mult = globals.friendly_mult_6fbb8248.ok_or(DamageRefused {
                    blocked: DamageBlocked::Unclosed(NumericRefusal::FriendlyMultiplierNotSupplied),
                    journal: journal.clone(),
                })?;
                final_amount *= mult;
            }
        } else if fb == 0 {
            final_amount = 0.0;
        }
    }

    // ── 承伤通知（FUN_6f67f340(&final, attack)）。
    push_notify(&mut journal, inputs, state, source_present, final_amount);

    // ── 落血门（重读 ctx+0x10；旗组合互补门）。
    let write_gate =
        packet.amount != 0.0 && (!unit_flag8 || packet.flags & gates::CTX_FLAG_20 != 0);
    if !write_gate {
        return Err(DamageRefused {
            blocked: DamageBlocked::LifeWriteGateClosed,
            journal,
        });
    }

    // 预写簿记（+0x2000 瞬置 / 观察者归因写意图）。
    let mut clear_2000_after = false;
    if packet.flags & gates::CTX_FLAG_8 != 0 && !inputs.q_66ea60_nonzero {
        clear_2000_after = (state.flags_0x5c >> 13) & 1 == 0;
        state.flags_0x5c |= gates::FLAG_0X2000;
        journal.push(RdStep::Flags2000Set);
    }
    let mut reset_pair_after = false;
    if (state.obs_pair_94_95.0 & state.obs_pair_94_95.1) == -1 || state.observer_chain_empty {
        reset_pair_after = true;
        let handle = if inputs.extra == 0.0 {
            packet.source.get()
        } else {
            inputs.extra.to_bits()
        };
        journal.push(RdStep::AttributionPairWrite { handle });
    }

    // ── 落血：vt+0x128 Heal(−final)（写终端夹取+差报→CEvent→实际）。
    let heal = life_heal(&mut state.life, -final_amount);
    let report = FloatDiffReport {
        new: heal.written,
        old: heal.old,
    };
    journal.push(RdStep::LifeWritten {
        outcome: heal,
        report,
        diff_suppressed_4f: state.life.diff_suppressed_4f,
        listener_count_64: state.life.listener_count_64,
    });
    journal.push(RdStep::CEvent01e6);

    // ── 死亡跨越（E-0247：判定站=监听者域 0.4f±0.005f 带进入+阻死观察者；
    // 本刀=门复用；armed 前提=旧值 > 上沿 0x3ECF_5C29〔未决⑦ 滞回写方未证〕）。
    let armed = heal.old > crate::entity_store::DEATH_GATE_BAND_UPPER;
    let death = death_gate_e0247(heal.old, heal.written, armed, inputs.resist_watcher);
    journal.push(RdStep::DeathCrossing { outcome: death });

    // ── 后置簿记（位==0 支：0x2000 条件清+观察者对复位；Died=写链内置位形）。
    if state.flags_0x5c & gates::FLAG_DEAD == 0 && death != DeathGateOutcome::Died {
        if clear_2000_after {
            state.flags_0x5c &= !gates::FLAG_0X2000;
            journal.push(RdStep::Flags2000Cleared);
        }
        if reset_pair_after {
            state.obs_pair_94_95 = (-1, -1);
            journal.push(RdStep::ObserverPairReset);
        }
    }

    let out_after = -heal.actual;
    Ok(DamageApplied {
        out_after,
        applied: -heal.actual,
        final_amount,
        armor_multiplier,
        bonus_multiplier,
        ethereal_multiplier,
        clamped,
        death,
        journal,
    })
}
