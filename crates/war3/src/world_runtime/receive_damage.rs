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
//!   `[prop+0x64]` 链逐监听 `vt+0x20(36B 差报)`；FUN_6f652e30 Heal=读旧→软加→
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
//!   setter（槽域解析→读旧→软浮点→夹取→写终端）；差报 36B 布局与 tag 与
//!   E-0247 §4 同值。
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

// ── 软浮点除（E-0211 增补N 注册口径；RECIP_TABLE/recip_approx 与
//    script_runtime::stream_vm 同源复制——表=read_bytes 直读转录） ──────────

/// 近似倒数表（0x6f952fc0 起 1025×u32；read_bytes 直读转录，stream_vm 同源）。
const RECIP_TABLE: [u32; 1025] = [
    0x00800000, 0x007fc011, 0x007f8041, 0x007f4091, 0x007f0100, 0x007ec190, 0x007e823e, 0x007e430c,
    0x007e03fa, 0x007dc506, 0x007d8632, 0x007d477d, 0x007d08e7, 0x007cca70, 0x007c8c17, 0x007c4ddd,
    0x007c0fc2, 0x007bd1c6, 0x007b93e8, 0x007b5628, 0x007b1887, 0x007adb04, 0x007a9d9f, 0x007a6057,
    0x007a232e, 0x0079e623, 0x0079a936, 0x00796c66, 0x00792fb4, 0x0078f31f, 0x0078b6a8, 0x00787a4e,
    0x00783e11, 0x007801f1, 0x0077c5ef, 0x00778a0a, 0x00774e41, 0x00771296, 0x0076d707, 0x00769b95,
    0x0076603f, 0x00762506, 0x0075e9e9, 0x0075aee9, 0x00757405, 0x0075393d, 0x0074fe92, 0x0074c402,
    0x0074898f, 0x00744f37, 0x007414fb, 0x0073dadb, 0x0073a0d6, 0x007366ee, 0x00732d20, 0x0072f36e,
    0x0072b9d8, 0x0072805c, 0x007246fc, 0x00720db7, 0x0071d48d, 0x00719b7e, 0x0071628a, 0x007129b1,
    0x0070f0f2, 0x0070b84e, 0x00707fc5, 0x00704756, 0x00700f02, 0x006fd6c8, 0x006f9ea9, 0x006f66a3,
    0x006f2eb8, 0x006ef6e7, 0x006ebf30, 0x006e8793, 0x006e5010, 0x006e18a7, 0x006de157, 0x006daa21,
    0x006d7305, 0x006d3c02, 0x006d0519, 0x006cce49, 0x006c9792, 0x006c60f5, 0x006c2a71, 0x006bf406,
    0x006bbdb4, 0x006b877b, 0x006b515b, 0x006b1b54, 0x006ae565, 0x006aaf90, 0x006a79d2, 0x006a442e,
    0x006a0ea2, 0x0069d92f, 0x0069a3d4, 0x00696e91, 0x00693966, 0x00690454, 0x0068cf5a, 0x00689a78,
    0x006865ae, 0x006830fb, 0x0067fc61, 0x0067c7df, 0x00679374, 0x00675f21, 0x00672ae6, 0x0066f6c2,
    0x0066c2b5, 0x00668ec1, 0x00665ae3, 0x0066271d, 0x0065f36e, 0x0065bfd6, 0x00658c55, 0x006558ec,
    0x00652599, 0x0064f25e, 0x0064bf39, 0x00648c2b, 0x00645934, 0x00642654, 0x0063f38a, 0x0063c0d7,
    0x00638e3a, 0x00635bb4, 0x00632944, 0x0062f6eb, 0x0062c4a8, 0x0062927b, 0x00626064, 0x00622e64,
    0x0061fc79, 0x0061caa5, 0x006198e6, 0x0061673e, 0x006135ab, 0x0061042e, 0x0060d2c7, 0x0060a175,
    0x00607039, 0x00603f13, 0x00600e02, 0x005fdd06, 0x005fac20, 0x005f7b50, 0x005f4a94, 0x005f19ee,
    0x005ee95d, 0x005eb8e1, 0x005e887b, 0x005e5829, 0x005e27ec, 0x005df7c4, 0x005dc7b1, 0x005d97b3,
    0x005d67ca, 0x005d37f5, 0x005d0835, 0x005cd889, 0x005ca8f2, 0x005c7970, 0x005c4a02, 0x005c1aa8,
    0x005beb63, 0x005bbc32, 0x005b8d15, 0x005b5e0d, 0x005b2f18, 0x005b0038, 0x005ad16b, 0x005aa2b3,
    0x005a740f, 0x005a457e, 0x005a1701, 0x0059e898, 0x0059ba43, 0x00598c02, 0x00595dd4, 0x00592fba,
    0x005901b3, 0x0058d3c0, 0x0058a5e0, 0x00587814, 0x00584a5a, 0x00581cb5, 0x0057ef22, 0x0057c1a3,
    0x00579437, 0x005766de, 0x00573998, 0x00570c65, 0x0056df45, 0x0056b238, 0x0056853e, 0x00565856,
    0x00562b82, 0x0055fec0, 0x0055d211, 0x0055a574, 0x005578ea, 0x00554c73, 0x0055200e, 0x0054f3bc,
    0x0054c77c, 0x00549b4e, 0x00546f33, 0x0054432a, 0x00541733, 0x0053eb4f, 0x0053bf7d, 0x005393bc,
    0x0053680e, 0x00533c72, 0x005310e8, 0x0052e56f, 0x0052ba09, 0x00528eb5, 0x00526372, 0x00523841,
    0x00520d22, 0x0051e214, 0x0051b718, 0x00518c2e, 0x00516155, 0x0051368e, 0x00510bd8, 0x0050e134,
    0x0050b6a1, 0x00508c1f, 0x005061af, 0x00503750, 0x00500d02, 0x004fe2c5, 0x004fb899, 0x004f8e7f,
    0x004f6475, 0x004f3a7d, 0x004f1096, 0x004ee6bf, 0x004ebcfa, 0x004e9345, 0x004e69a1, 0x004e400e,
    0x004e168b, 0x004ded1a, 0x004dc3b8, 0x004d9a68, 0x004d7128, 0x004d47f9, 0x004d1eda, 0x004cf5cc,
    0x004cccce, 0x004ca3e0, 0x004c7b03, 0x004c5236, 0x004c2979, 0x004c00cd, 0x004bd831, 0x004bafa4,
    0x004b8729, 0x004b5ebd, 0x004b3661, 0x004b0e15, 0x004ae5d9, 0x004abdad, 0x004a9591, 0x004a6d85,
    0x004a4589, 0x004a1d9c, 0x0049f5bf, 0x0049cdf2, 0x0049a635, 0x00497e87, 0x004956e9, 0x00492f5a,
    0x004907db, 0x0048e06b, 0x0048b90b, 0x004891bb, 0x00486a79, 0x00484347, 0x00481c25, 0x0047f511,
    0x0047ce0d, 0x0047a718, 0x00478033, 0x0047595c, 0x00473295, 0x00470bdc, 0x0046e533, 0x0046be98,
    0x0046980d, 0x00467191, 0x00464b23, 0x004624c5, 0x0045fe75, 0x0045d834, 0x0045b201, 0x00458bde,
    0x004565c9, 0x00453fc3, 0x004519cc, 0x0044f3e3, 0x0044ce08, 0x0044a83d, 0x0044827f, 0x00445cd1,
    0x00443730, 0x0044119e, 0x0043ec1b, 0x0043c6a5, 0x0043a13f, 0x00437be6, 0x0043569c, 0x0043315f,
    0x00430c31, 0x0042e712, 0x0042c200, 0x00429cfc, 0x00427807, 0x0042531f, 0x00422e46, 0x0042097a,
    0x0041e4bc, 0x0041c00d, 0x00419b6b, 0x004176d7, 0x00415251, 0x00412dd8, 0x0041096e, 0x0040e511,
    0x0040c0c1, 0x00409c80, 0x0040784c, 0x00405425, 0x0040300d, 0x00400c01, 0x003fe804, 0x003fc413,
    0x003fa031, 0x003f7c5b, 0x003f5893, 0x003f34d8, 0x003f112b, 0x003eed8b, 0x003ec9f8, 0x003ea673,
    0x003e82fb, 0x003e5f90, 0x003e3c32, 0x003e18e1, 0x003df59d, 0x003dd267, 0x003daf3d, 0x003d8c20,
    0x003d6911, 0x003d460e, 0x003d2319, 0x003d0030, 0x003cdd54, 0x003cba85, 0x003c97c3, 0x003c750d,
    0x003c5265, 0x003c2fc9, 0x003c0d3a, 0x003beab7, 0x003bc841, 0x003ba5d8, 0x003b837b, 0x003b612b,
    0x003b3ee8, 0x003b1cb1, 0x003afa86, 0x003ad868, 0x003ab657, 0x003a9451, 0x003a7259, 0x003a506c,
    0x003a2e8c, 0x003a0cb8, 0x0039eaf1, 0x0039c936, 0x0039a787, 0x003985e4, 0x0039644d, 0x003942c3,
    0x00392145, 0x0038ffd2, 0x0038de6c, 0x0038bd12, 0x00389bc4, 0x00387a82, 0x0038594c, 0x00383822,
    0x00381703, 0x0037f5f1, 0x0037d4eb, 0x0037b3f0, 0x00379301, 0x0037721e, 0x00375147, 0x0037307c,
    0x00370fbc, 0x0036ef08, 0x0036ce5f, 0x0036adc3, 0x00368d32, 0x00366cac, 0x00364c32, 0x00362bc4,
    0x00360b61, 0x0035eb0a, 0x0035cabe, 0x0035aa7e, 0x00358a49, 0x00356a1f, 0x00354a01, 0x003529ee,
    0x003509e7, 0x0034e9eb, 0x0034c9fa, 0x0034aa15, 0x00348a3a, 0x00346a6b, 0x00344aa7, 0x00342aef,
    0x00340b41, 0x0033eb9f, 0x0033cc08, 0x0033ac7b, 0x00338cfa, 0x00336d84, 0x00334e19, 0x00332eb9,
    0x00330f64, 0x0032f01a, 0x0032d0da, 0x0032b1a6, 0x0032927d, 0x0032735e, 0x0032544a, 0x00323541,
    0x00321643, 0x0031f750, 0x0031d867, 0x0031b989, 0x00319ab6, 0x00317bee, 0x00315d30, 0x00313e7d,
    0x00311fd4, 0x00310136, 0x0030e2a3, 0x0030c41a, 0x0030a59c, 0x00308728, 0x003068bf, 0x00304a60,
    0x00302c0b, 0x00300dc2, 0x002fef82, 0x002fd14d, 0x002fb322, 0x002f9502, 0x002f76ec, 0x002f58e0,
    0x002f3ade, 0x002f1ce7, 0x002efefa, 0x002ee117, 0x002ec33f, 0x002ea570, 0x002e87ac, 0x002e69f2,
    0x002e4c42, 0x002e2e9c, 0x002e1100, 0x002df36e, 0x002dd5e7, 0x002db869, 0x002d9af5, 0x002d7d8c,
    0x002d602c, 0x002d42d6, 0x002d258a, 0x002d0848, 0x002ceb10, 0x002ccde2, 0x002cb0bd, 0x002c93a3,
    0x002c7692, 0x002c598b, 0x002c3c8e, 0x002c1f9a, 0x002c02b0, 0x002be5d0, 0x002bc8fa, 0x002bac2d,
    0x002b8f6a, 0x002b72b1, 0x002b5601, 0x002b395b, 0x002b1cbe, 0x002b002b, 0x002ae3a2, 0x002ac722,
    0x002aaaab, 0x002a8e3e, 0x002a71da, 0x002a5580, 0x002a3930, 0x002a1ce8, 0x002a00aa, 0x0029e476,
    0x0029c84b, 0x0029ac29, 0x00299010, 0x00297401, 0x002957fb, 0x00293bfe, 0x0029200b, 0x00290421,
    0x0028e840, 0x0028cc68, 0x0028b099, 0x002894d4, 0x00287917, 0x00285d64, 0x002841ba, 0x00282619,
    0x00280a81, 0x0027eef2, 0x0027d36c, 0x0027b7ef, 0x00279c7b, 0x00278111, 0x002765af, 0x00274a56,
    0x00272f06, 0x002713be, 0x0026f880, 0x0026dd4b, 0x0026c21e, 0x0026a6fb, 0x00268be0, 0x002670ce,
    0x002655c5, 0x00263ac4, 0x00261fcc, 0x002604dd, 0x0025e9f7, 0x0025cf1a, 0x0025b445, 0x00259979,
    0x00257eb5, 0x002563fb, 0x00254948, 0x00252e9f, 0x002513fe, 0x0024f965, 0x0024ded6, 0x0024c44e,
    0x0024a9cf, 0x00248f59, 0x002474eb, 0x00245a86, 0x00244029, 0x002425d5, 0x00240b89, 0x0023f146,
    0x0023d70b, 0x0023bcd8, 0x0023a2ae, 0x0023888c, 0x00236e72, 0x00235461, 0x00233a58, 0x00232057,
    0x0023065f, 0x0022ec6e, 0x0022d287, 0x0022b8a7, 0x00229ecf, 0x00228500, 0x00226b39, 0x0022517a,
    0x002237c3, 0x00221e15, 0x0022046e, 0x0021ead0, 0x0021d13a, 0x0021b7ac, 0x00219e26, 0x002184a7,
    0x00216b31, 0x002151c3, 0x0021385d, 0x00211f00, 0x002105a9, 0x0020ec5b, 0x0020d315, 0x0020b9d7,
    0x0020a0a1, 0x00208773, 0x00206e4c, 0x0020552e, 0x00203c17, 0x00202308, 0x00200a01, 0x001ff102,
    0x001fd80a, 0x001fbf1b, 0x001fa633, 0x001f8d53, 0x001f747a, 0x001f5baa, 0x001f42e1, 0x001f2a20,
    0x001f1166, 0x001ef8b4, 0x001ee00a, 0x001ec768, 0x001eaecd, 0x001e963a, 0x001e7dae, 0x001e652a,
    0x001e4cad, 0x001e3439, 0x001e1bcb, 0x001e0365, 0x001deb07, 0x001dd2b0, 0x001dba61, 0x001da219,
    0x001d89d9, 0x001d71a0, 0x001d596f, 0x001d4145, 0x001d2922, 0x001d1107, 0x001cf8f3, 0x001ce0e7,
    0x001cc8e2, 0x001cb0e4, 0x001c98ee, 0x001c80ff, 0x001c6917, 0x001c5136, 0x001c395d, 0x001c218b,
    0x001c09c1, 0x001bf1fe, 0x001bda41, 0x001bc28c, 0x001baadf, 0x001b9338, 0x001b7b99, 0x001b6401,
    0x001b4c70, 0x001b34e6, 0x001b1d63, 0x001b05e8, 0x001aee73, 0x001ad706, 0x001abfa0, 0x001aa840,
    0x001a90e8, 0x001a7997, 0x001a624d, 0x001a4b0a, 0x001a33ce, 0x001a1c99, 0x001a056a, 0x0019ee43,
    0x0019d723, 0x0019c00a, 0x0019a8f8, 0x001991ec, 0x00197ae8, 0x001963ea, 0x00194cf3, 0x00193604,
    0x00191f1b, 0x00190838, 0x0018f15d, 0x0018da89, 0x0018c3bb, 0x0018acf4, 0x00189634, 0x00187f7b,
    0x001868c8, 0x0018521c, 0x00183b77, 0x001824d9, 0x00180e42, 0x0017f7b1, 0x0017e126, 0x0017caa3,
    0x0017b426, 0x00179db0, 0x00178740, 0x001770d8, 0x00175a75, 0x0017441a, 0x00172dc5, 0x00171776,
    0x0017012e, 0x0016eaed, 0x0016d4b2, 0x0016be7e, 0x0016a850, 0x00169229, 0x00167c08, 0x001665ee,
    0x00164fdb, 0x001639cd, 0x001623c7, 0x00160dc6, 0x0015f7cd, 0x0015e1d9, 0x0015cbec, 0x0015b606,
    0x0015a026, 0x00158a4c, 0x00157478, 0x00155eab, 0x001548e5, 0x00153324, 0x00151d6a, 0x001507b7,
    0x0014f209, 0x0014dc62, 0x0014c6c2, 0x0014b127, 0x00149b93, 0x00148605, 0x0014707d, 0x00145afc,
    0x00144581, 0x0014300c, 0x00141a9d, 0x00140534, 0x0013efd2, 0x0013da76, 0x0013c520, 0x0013afd0,
    0x00139a86, 0x00138542, 0x00137005, 0x00135acd, 0x0013459c, 0x00133071, 0x00131b4c, 0x0013062d,
    0x0012f114, 0x0012dc01, 0x0012c6f4, 0x0012b1ed, 0x00129cec, 0x001287f1, 0x001272fc, 0x00125e0e,
    0x00124925, 0x00123442, 0x00121f65, 0x00120a8e, 0x0011f5bd, 0x0011e0f2, 0x0011cc2d, 0x0011b76d,
    0x0011a2b4, 0x00118e00, 0x00117953, 0x001164ab, 0x00115009, 0x00113b6d, 0x001126d7, 0x00111247,
    0x0010fdbc, 0x0010e937, 0x0010d4b9, 0x0010c03f, 0x0010abcc, 0x0010975f, 0x001082f7, 0x00106e95,
    0x00105a39, 0x001045e2, 0x00103191, 0x00101d46, 0x00100901, 0x000ff4c1, 0x000fe087, 0x000fcc53,
    0x000fb824, 0x000fa3fb, 0x000f8fd8, 0x000f7bba, 0x000f67a2, 0x000f5390, 0x000f3f83, 0x000f2b7c,
    0x000f177a, 0x000f037e, 0x000eef88, 0x000edb97, 0x000ec7ab, 0x000eb3c6, 0x000e9fe5, 0x000e8c0b,
    0x000e7836, 0x000e6466, 0x000e509c, 0x000e3cd7, 0x000e2918, 0x000e155e, 0x000e01aa, 0x000dedfb,
    0x000dda52, 0x000dc6ae, 0x000db310, 0x000d9f77, 0x000d8be3, 0x000d7855, 0x000d64cc, 0x000d5149,
    0x000d3dcb, 0x000d2a53, 0x000d16df, 0x000d0371, 0x000cf009, 0x000cdca6, 0x000cc948, 0x000cb5ef,
    0x000ca29c, 0x000c8f4e, 0x000c7c06, 0x000c68c2, 0x000c5584, 0x000c424b, 0x000c2f18, 0x000c1bea,
    0x000c08c1, 0x000bf59d, 0x000be27e, 0x000bcf65, 0x000bbc51, 0x000ba942, 0x000b9638, 0x000b8334,
    0x000b7034, 0x000b5d3a, 0x000b4a45, 0x000b3755, 0x000b246b, 0x000b1185, 0x000afea5, 0x000aebc9,
    0x000ad8f3, 0x000ac622, 0x000ab356, 0x000aa08f, 0x000a8dcd, 0x000a7b10, 0x000a6859, 0x000a55a6,
    0x000a42f9, 0x000a3050, 0x000a1dac, 0x000a0b0e, 0x0009f874, 0x0009e5e0, 0x0009d351, 0x0009c0c6,
    0x0009ae41, 0x00099bc0, 0x00098945, 0x000976ce, 0x0009645c, 0x000951f0, 0x00093f88, 0x00092d25,
    0x00091ac7, 0x0009086e, 0x0008f61a, 0x0008e3cb, 0x0008d181, 0x0008bf3b, 0x0008acfb, 0x00089abf,
    0x00088889, 0x00087657, 0x0008642a, 0x00085201, 0x00083fde, 0x00082dbf, 0x00081ba6, 0x00080991,
    0x0007f781, 0x0007e575, 0x0007d36f, 0x0007c16d, 0x0007af70, 0x00079d78, 0x00078b84, 0x00077995,
    0x000767ab, 0x000755c6, 0x000743e6, 0x0007320a, 0x00072033, 0x00070e60, 0x0006fc93, 0x0006eaca,
    0x0006d905, 0x0006c746, 0x0006b58b, 0x0006a3d4, 0x00069223, 0x00068076, 0x00066ecd, 0x00065d2a,
    0x00064b8b, 0x000639f0, 0x0006285a, 0x000616c9, 0x0006053c, 0x0005f3b4, 0x0005e231, 0x0005d0b2,
    0x0005bf37, 0x0005adc2, 0x00059c50, 0x00058ae4, 0x0005797c, 0x00056818, 0x000556b9, 0x0005455e,
    0x00053408, 0x000522b7, 0x0005116a, 0x00050021, 0x0004eedd, 0x0004dd9e, 0x0004cc63, 0x0004bb2c,
    0x0004a9fa, 0x000498cc, 0x000487a3, 0x0004767e, 0x0004655e, 0x00045442, 0x0004432a, 0x00043217,
    0x00042108, 0x00040ffe, 0x0003fef8, 0x0003edf6, 0x0003dcf9, 0x0003cc01, 0x0003bb0c, 0x0003aa1c,
    0x00039930, 0x00038849, 0x00037766, 0x00036687, 0x000355ad, 0x000344d7, 0x00033405, 0x00032338,
    0x0003126f, 0x000301aa, 0x0002f0e9, 0x0002e02d, 0x0002cf75, 0x0002bec1, 0x0002ae12, 0x00029d67,
    0x00028cc0, 0x00027c1d, 0x00026b7f, 0x00025ae4, 0x00024a4e, 0x000239bd, 0x0002292f, 0x000218a6,
    0x00020821, 0x0001f7a0, 0x0001e723, 0x0001d6aa, 0x0001c636, 0x0001b5c5, 0x0001a559, 0x000194f1,
    0x0001848e, 0x0001742e, 0x000163d3, 0x0001537b, 0x00014328, 0x000132d9, 0x0001228e, 0x00011247,
    0x00010204, 0x0000f1c5, 0x0000e18b, 0x0000d154, 0x0000c122, 0x0000b0f3, 0x0000a0c9, 0x000090a3,
    0x00008081, 0x00007062, 0x00006048, 0x00005032, 0x00004020, 0x00003012, 0x00002008, 0x00001002,
    0x00000000,
];

/// x 的引擎近似倒数（FUN_6f053ff0 汇编逐指令转录——**按登记 raw
/// `out-20261114120649-job-curx` 修正形**：`MUL ECX`=32×32→64 全积，
/// `SUB EDI,EDX`=取高 32 位项）。
///
/// 勘误注记（登记债归 jass 归属窗）：`script_runtime::stream_vm`/`vm_exec`
/// 同名转录把高位项写成 `u32 环绕积 >> 16 >> 16`（恒 0=死码）——既有钉值
/// div(1,3)=0x3EAAAAAB 恰落 c=0 输入（mant 低 13 位为零→c=0→两形同值）未
/// 暴露；c≠0 输入两形分叉。本模块以 raw 汇编为准。
fn recip_approx(x: u32) -> u32 {
    let mant = x & 0x7f_ffff;
    let idx = (mant >> 13) as usize;
    let a = RECIP_TABLE[idx];
    let b = RECIP_TABLE[idx + 1];
    let m19 = mant.wrapping_shl(19);
    let c = ((((m19 >> 13) | m19) >> 13) | m19) as u32;
    // MUL ECX：EAX:EDX=(a−b)×c 全积；SUB EDI,EDX=高 32 位项。
    let product = (a.wrapping_sub(b)) as u64 * (c as u64);
    let high = (product >> 32) as u32;
    let mut edi = a.wrapping_sub(high).wrapping_sub(x & 0x7f80_0000);
    edi = edi.wrapping_add(0x7e80_0000);
    let ebx = (x & 0x8000_0000) | edi;
    let mask = (!(((edi.wrapping_add(0xff80_0000)) as i32) >> 31)) as u32;
    mask & ebx
}

/// FUN_6f052af0（E-0211 增补N 注册口径）：位同（含 ±0/相等）→恰 1.0f；
/// 否则 b × 近似倒数(c)（非 IEEE 除的舍入差按位保留）。
pub fn engine_div_6f052af0(b: f32, c: f32) -> f32 {
    if b.to_bits() == c.to_bits() {
        return 1.0;
    }
    f32::from_bits(recip_approx(c.to_bits())) * b
}

// ── GamePlay 常量两级 getter（FUN_6f02a4b0 结构转录） ────────────────────

/// GamePlay 常量源（FUN_6f02a4b0 两级结构；表内容=运行期数据=实现方供给）。
pub trait GamePlaySource {
    /// FUN_6f021fb0 自定义表在场（[+4]/[+8] 非零任一）。
    fn custom_table_present(&self) -> bool;
    /// FUN_6f022250 命中（非零）→FUN_6f0221d0 读；None=miss（回落默认表）。
    fn custom_read(&self, key: &str, index: u32) -> Option<f32>;
    /// FUN_6f18b070 默认表读；None=缺省（引擎缺省值 0.0=DAT_6fbb81d4）。
    fn default_read(&self, key: &str, index: u32) -> Option<f32>;
}

/// FUN_6f02a4b0 转录：自定义表在场∧命中→自定义值；否则默认表；缺省 0.0。
pub fn gameplay_constant(src: &dyn GamePlaySource, key: &str, index: u32) -> f32 {
    if src.custom_table_present() {
        if let Some(v) = src.custom_read(key, index) {
            return v;
        }
    }
    src.default_read(key, index).unwrap_or(0.0)
}

/// DamageBonus/Ethereal 惰初始化缓存（FUN_6f64d7f0：DAT_6fb69e6c 一次性旗——
/// 首查全量填充后不再刷新；表基 0x6fbec368 平坦 56 项+0x6fbec34c 七槽乱序带）。
#[derive(Debug, Clone, PartialEq)]
pub struct BonusCache {
    initialized: bool,
    /// 展平表：`flat[attack_class*8 + armor_idx]`（原版 `[base][armor_idx+class*8]`）。
    flat: [f32; 56],
    /// Ethereal 槽带（按 attacktype 直索引；槽序=乱序映射后的内存像）。
    ethereal: [f32; 7],
}

impl Default for BonusCache {
    fn default() -> Self {
        BonusCache {
            initialized: false,
            flat: [0.0; 56],
            ethereal: [0.0; 7],
        }
    }
}

/// EtherealDamageBonus 乱序槽映射（班I 伪码逐行）：cfg0→槽1/1→2/2→3/3→4/4→5/
/// 5→0/6→6（槽=attacktype 直索引位）。
const ETHEREAL_CFG_TO_SLOT: [usize; 7] = [1, 2, 3, 4, 5, 0, 6];

/// 七类 DamageBonus 键（班I 伪码逐名）。
const DAMAGE_BONUS_KEYS: [&str; 7] = [
    "DamageBonusSpells",
    "DamageBonusNormal",
    "DamageBonusPierce",
    "DamageBonusSiege",
    "DamageBonusMagic",
    "DamageBonusChaos",
    "DamageBonusHero",
];

impl BonusCache {
    /// 惰初始化（一次性：DAT_6fb69e6c 旗形——首查填充 56+7 项，后续读缓存）。
    fn ensure(&mut self, gameplay: &dyn GamePlaySource) {
        if self.initialized {
            return;
        }
        for (class, key) in DAMAGE_BONUS_KEYS.iter().enumerate() {
            for idx in 0..8u32 {
                self.flat[class * 8 + idx as usize] = gameplay_constant(gameplay, key, idx);
            }
        }
        for (cfg, slot) in ETHEREAL_CFG_TO_SLOT.iter().enumerate() {
            self.ethereal[*slot] = gameplay_constant(gameplay, "EtherealDamageBonus", cfg as u32);
        }
        self.initialized = true;
    }

    /// 已初始化？（审计面——ensure 由查表路径自驱）。
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// FUN_6f64d7f0 查表：`[0x6fbec368][armor_idx + attack_class*8]`。
    ///
    /// attack_class=packet.attack_type（入口域 0..7；开放点 R-RD-2）。armor_idx
    /// （unit+0xE4）=无界运行期值：idx<0 或 ≥56=原版野读域→结构化拒绝；
    /// 56 内跨界（如 armor_idx=9 读到 Normal 带）按平坦表如实承载。
    pub fn damage_bonus(
        &mut self,
        gameplay: &dyn GamePlaySource,
        armor_idx: i32,
        attack_class: u32,
    ) -> Result<f32, NumericRefusal> {
        self.ensure(gameplay);
        let idx = armor_idx as i64 + attack_class as i64 * 8;
        if idx < 0 || idx >= 56 {
            return Err(NumericRefusal::DamageBonusIndexOutOfRange { index: idx });
        }
        Ok(self.flat[idx as usize])
    }

    /// Ethereal 槽带查表：`[0x6fbec34c + attacktype*4]`；attacktype=7 越出七槽
    /// 带读 0x6fbec368=平坦表首项（原版内存布局如实承载）。
    pub fn ethereal_bonus(&mut self, gameplay: &dyn GamePlaySource, attack_class: u32) -> f32 {
        self.ensure(gameplay);
        match attack_class {
            0..=6 => self.ethereal[attack_class as usize],
            _ => self.flat[0],
        }
    }
}

// ── 护甲双模式（FUN_6f64fbf0 转录） ─────────────────────────────────────

/// 数值域未闭合拒绝（结构化；不吞调用不假定通过）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NumericRefusal {
    /// 负护甲表 DAT_6fbec2f8 未供给（运行期初始化域，写方未证=E-0240 未决②）。
    NegativeArmorTableNotSupplied,
    /// NaN 护甲：原版走负支、trunc→INT_MIN、`i≠−0x14 ∧ −i>19` 双不命中→
    /// `DAT_6fbec2f8[INT_MIN]` 野表索引=不可转录 UB→结构化拒绝。
    NanArmorWildTableIndex,
    /// 护甲取负夹取后仍出表带（如 −∞ 护甲；原版野读域）。
    NegativeArmorIndexOutOfRange { index: i32 },
    /// DamageBonus 查表索引越出平坦 56 项带（armor_idx 无界运行期值；原版野读域）。
    DamageBonusIndexOutOfRange { index: i64 },
    /// 友伤域切换分支触发而 DAT_6fbb8248 未供给。
    FriendlyMultiplierNotSupplied,
}

/// FUN_6f64fbf0（DefenseArmor 双模式；返回=承伤乘数）。
///
/// - `armor ≥ 0.0`（含 −0.0；NaN 比较不取≤）：`engine_div(1.0, 1.0 + armor×DA)`
///   （乘/加=宿主 f32 增补N 注册口径；除=FUN_6f052af0 位保留；DA=两级 getter
///   「DefenseArmor」index 0；+1.0 操作数=链序推导 R-RD-4）。
/// - `armor < 0`（或 NaN）：`i = −trunc(armor)`；`trunc≠−0x14 ∧ i>0x13 → i=0x14`
///   （trunc==−20 时例外不夹——两路同落表[20]，例外语义冗余如实转录）；NaN→
///   trunc=INT_MIN 野索引=拒绝；出带→拒绝。
pub fn defense_armor_multiplier(
    armor: f32,
    globals: &RuntimeGlobals,
    gameplay: &dyn GamePlaySource,
) -> Result<f32, NumericRefusal> {
    if 0.0f32 <= armor {
        // 正支：乘/加/除三连（班I 伪码 FUN_6f0527e0→FUN_6f0529d0→FUN_6f052af0）。
        let da = gameplay_constant(gameplay, "DefenseArmor", 0);
        let prod = armor * da;
        let sum = 1.0f32 + prod;
        Ok(engine_div_6f052af0(1.0, sum))
    } else {
        // 负支（含 NaN）。
        if armor.is_nan() {
            return Err(NumericRefusal::NanArmorWildTableIndex);
        }
        let table = globals
            .negative_armor_table
            .as_ref()
            .ok_or(NumericRefusal::NegativeArmorTableNotSupplied)?;
        let trunc = armor as i32; // FUN_6f052f30=C cast 截断（in-range 同形）
        let mut idx = trunc.wrapping_neg();
        // 班I 伪码：`if (iVar2 != -0x14 && 0x13 < iVar3) iVar3 = 0x14;`
        if trunc != -0x14 && idx > 0x13 {
            idx = 0x14;
        }
        if idx < 0 || idx > 0x14 as i32 {
            return Err(NumericRefusal::NegativeArmorIndexOutOfRange { index: idx });
        }
        Ok(table[idx as usize])
    }
}

// ── 生命域（stat 块 +0x78/+0x80/+0x84/+0x4f/+0x64） ─────────────────────

/// 生命 stat 块模型（FUN_6f10e2c0 写终端的字段像；全部显式供给）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LifeStat {
    /// +0x78 当前值。
    pub value_78: f32,
    /// +0x80 下带（夹取下界）。
    pub min_band_80: f32,
    /// +0x84 上带（夹取上界）。
    pub max_band_84: f32,
    /// +0x4f bit0=差报抑制总门（FUN_6f10e820 总门 `[prop+0x4f]&1==0` 才走查）。
    pub diff_suppressed_4f: bool,
    /// +0x64 监听者链计数（链体=watcher 域=G；计数仅审计承载）。
    pub listener_count_64: u32,
}

impl LifeStat {
    /// 生命域（value 显式；min/max 带显式——不预设 0/上限值）。
    pub fn new(value: f32, min_band: f32, max_band: f32) -> Self {
        LifeStat {
            value_78: value,
            min_band_80: min_band,
            max_band_84: max_band,
            diff_suppressed_4f: false,
            listener_count_64: 0,
        }
    }
}

/// 写终端夹取（FUN_6f10e2c0 位形转录）：`min≤v` 才保留 v 否则取 min 带；
/// `max≤v ∧ v≠max` 才夹 max（v==max 原值保留）；NaN 取 min 带。
pub fn clamp_band_6f10e2c0(v: f32, min: f32, max: f32) -> f32 {
    if min <= v {
        if max <= v && v != max {
            max
        } else {
            v
        }
    } else {
        min
    }
}

/// 一次生命写的可观察面（FUN_6f652e30 Heal/FUN_6f67b310 SetLife 契约）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LifeWriteOutcome {
    /// 写前值（FUN_6f03adf0 读旧）。
    pub old: f32,
    /// setter 请求值（夹取前）。
    pub requested: f32,
    /// 写终端落账值（夹取后 +0x78）。
    pub written: f32,
    /// 实际应用量（FUN_6f0528b0 软减=written−old；宿主 f32 注册口径）。
    pub actual: f32,
}

/// `CUnit::Heal`（vt+0x128；落血咽喉）转录：new=old+delta（软加=宿主 f32）→
/// 写终端（夹取+落账）→CEvent 0xd01e6 由调用方 journal 承载→actual=written−old。
pub fn life_heal(stat: &mut LifeStat, delta: f32) -> LifeWriteOutcome {
    let old = stat.value_78;
    let requested = old + delta;
    let written = clamp_band_6f10e2c0(requested, stat.min_band_80, stat.max_band_84);
    stat.value_78 = written;
    LifeWriteOutcome {
        old,
        requested,
        written,
        actual: written - old,
    }
}

/// `CUnit::SetLife`（vt+0x124）转录：max(v,0.0)（NaN→0.0）→写终端。
pub fn life_set(stat: &mut LifeStat, value: f32) -> LifeWriteOutcome {
    let old = stat.value_78;
    let requested = if 0.0 < value { value } else { 0.0 };
    let written = clamp_band_6f10e2c0(requested, stat.min_band_80, stat.max_band_84);
    stat.value_78 = written;
    LifeWriteOutcome {
        old,
        requested,
        written,
        actual: written - old,
    }
}

/// 36B float 差报（E-0240 §⑤+E-0247 §4 同值布局）：
/// `{tag×3, new, 0, 0, old, 0, 0, −1, −1}`。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloatDiffReport {
    pub new: f32,
    pub old: f32,
}

impl FloatDiffReport {
    /// float 族 tag×3（0x5e70726f/0x6072656c/0x60726c64）。
    pub const TAG: [u32; 3] = [0x5e70_726f, 0x6072_656c, 0x6072_6c64];

    /// 9 dword 全量（36B wire 像）。
    pub fn dwords(&self) -> [u32; 9] {
        [
            Self::TAG[0],
            Self::TAG[1],
            Self::TAG[2],
            self.new.to_bits(),
            0,
            0,
            self.old.to_bits(),
            0xffff_ffff,
            0xffff_ffff,
        ]
    }
}

// ── 管线输入域（显式供给） ──────────────────────────────────────────────

/// 单位承伤域像（班H 伪码字段×宿主供给；旗标位语义见 [`gates`]）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitDamageState {
    /// +0x5c 旗标 dword（0x100 死亡位/bit4 反击/bit13 0x2000/bit25 stats）。
    pub flags_0x5c: u32,
    /// +0x20 byte bit8（零量组合门）。
    pub byte_20_bit8: bool,
    /// +0x158 计数（bVar2 豁免/Ethereal 门）。
    pub counter_158: i32,
    /// +0x15c 计数（bVar1 豁免）。
    pub counter_15c: i32,
    /// vt+0x11c 查询结果（模型无 vtable——bool 显式供给）。
    pub vt_11c_hit: bool,
    /// +0xE0 护甲值（FUN_6f64fbf0 实参）。
    pub armor_e0: f32,
    /// +0xE4 护甲类（DamageBonus armor_idx；logging 模式恒 4）。
    pub armor_class_e4: i32,
    /// +0x1dc 掩码 A（链使能：A&B≠全一才走查）。
    pub mask_1dc: u32,
    /// +0x1e0 掩码 B。
    pub mask_1e0: u32,
    /// +0x94/+0x95 观察者归因对（双 −1 或链空→归因写+复位支）。
    pub obs_pair_94_95: (i32, i32),
    /// 观察者链空（FUN_6f044150()==0；模型层 bool 供给）。
    pub observer_chain_empty: bool,
    /// 生命域。
    pub life: LifeStat,
}

impl UnitDamageState {
    /// 在世单位域（flags/计数/掩码全显式；生命域显式）。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        flags_0x5c: u32,
        counter_158: i32,
        counter_15c: i32,
        armor_e0: f32,
        armor_class_e4: i32,
        mask_1dc: u32,
        mask_1e0: u32,
        life: LifeStat,
    ) -> Self {
        UnitDamageState {
            flags_0x5c,
            byte_20_bit8: false,
            counter_158,
            counter_15c,
            vt_11c_hit: false,
            armor_e0,
            armor_class_e4,
            mask_1dc,
            mask_1e0,
            obs_pair_94_95: (-1, -1),
            observer_chain_empty: true,
            life,
        }
    }
}

/// 运行期全局域（值全部显式供给——静态镜像全零不可伪造=E-0240 未决②）。
#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeGlobals {
    /// 夹取上限 DAT_6fbb81d8（运行期值）。
    pub cap_6fbb81d8: f32,
    /// 友伤域乘数 DAT_6fbb8248（分支触发时必须已供给）。
    pub friendly_mult_6fbb8248: Option<f32>,
    /// 负护甲表 DAT_6fbec2f8[0..21]（负支触发时必须已供给）。
    pub negative_armor_table: Option<[f32; 21]>,
    /// DamageBonus/Ethereal 惰初始化缓存（FUN_6f64d7f0 一次性旗形）。
    pub bonus: BonusCache,
}

impl RuntimeGlobals {
    /// 全显式构造（无缺省成功面）。
    pub fn new(cap_6fbb81d8: f32) -> Self {
        RuntimeGlobals {
            cap_6fbb81d8,
            friendly_mult_6fbb8248: None,
            negative_armor_table: None,
            bonus: BonusCache::default(),
        }
    }
}

/// 逐调用查询/旗标输入（体未逐域逐锚命名供给——不假定通过）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReceiveDamageInputs {
    /// FUN_6f66ea60(1)≠0（logging 门联因子）。
    pub q_66ea60_nonzero: bool,
    /// FUN_6f02a380(0)≠0（dt 分类配置门）。
    pub q_02a380_nonzero: bool,
    /// FUN_6f695270()≠0（配置路径 bVar1 因子）。
    pub q_6f695270_nonzero: bool,
    /// FUN_6f6952a0()≠0（bVar1 因子）。
    pub q_6f6952a0_nonzero: bool,
    /// FUN_6f6952b0()≠0（bVar2 因子）。
    pub q_6f6952b0_nonzero: bool,
    /// FUN_6f695300()≠0（bVar2 因子）。
    pub q_6f695300_nonzero: bool,
    /// FUN_6f66e630(unit)≠0（通知域/Ethereal 门因子）。
    pub q_66e630_nonzero: bool,
    /// 会话门（FUN_6f04efb0→[mgr+0x10]≠0 ∧ byte+4&2≠0——归因域切换前置）。
    pub session_gate_04efb0_record_flag2: bool,
    /// FUN_6f668890()+0x268 第一读（调用序 a；身份开放点 R-RD-3）。
    pub record_flag_a_268: u32,
    /// FUN_6f668890()+0x268 第二读（调用序 b）。
    pub record_flag_b_268: u32,
    /// 0x80234 在册（FUN_6f0566d0 门——false=事件域静默）。
    pub event_80234_registered: bool,
    /// 阻死观察者（守卫再检体 FUN_6f470310 ≥1 支——E-0247）。
    pub resist_watcher: bool,
    /// vt+0x120 param_3 attack 旗。
    pub attack_flag: bool,
    /// vt+0x120 param_4 附加 float（归因写回退源；入口站点恒 0.0）。
    pub extra: f32,
}

impl ReceiveDamageInputs {
    /// 查询全 false 基形（=「全部未供给」的显式起点；免疫路径按门如实拒）。
    pub fn none() -> Self {
        ReceiveDamageInputs {
            q_66ea60_nonzero: false,
            q_02a380_nonzero: false,
            q_6f695270_nonzero: false,
            q_6f6952a0_nonzero: false,
            q_6f6952b0_nonzero: false,
            q_6f695300_nonzero: false,
            q_66e630_nonzero: false,
            session_gate_04efb0_record_flag2: false,
            record_flag_a_268: 0,
            record_flag_b_268: 0,
            event_80234_registered: false,
            resist_watcher: false,
            attack_flag: false,
            extra: 0.0,
        }
    }
}

/// 修正器节点（vt+0xf8/vt+0xfc 双槽宿主像；切片序=侵入链走查序，切片尾=链尾）。
pub trait DamageModifier {
    /// vt+0xf8 类别（0=跳过；1=一轮即时臂；2..8=二轮位；>8 位域越出 1..9 不进二轮）。
    fn category(&self) -> u32;
    /// vt+0xfc 原地改包（一轮/二轮同形）。
    fn apply(&self, packet: &mut WidgetDamageData);
}

// ── journal/结果域 ──────────────────────────────────────────────────────

/// 管线步骤 journal（意图面+数值面审计序；G 按行接线真实域）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RdStep {
    /// 近战反击钩意图（FUN_6f677900；体未逐=E-0240 未决⑦族）。
    CounterattackHook { source: UnitRef },
    /// 修正器臂执行（round=1/2；category=vt+0xf8 值）。
    ModifierApplied { round: u8, category: u32 },
    /// FUN_6f3585d0 意图（flags&2==0 域，bit9 清∧源在场∧q66e630）。
    AcquireNotify,
    /// FUN_6f650fd0 意图（flags&0x40 门；体=源侧枚举请求域）。
    CallForHelpIntent { with_acquire: bool },
    /// FUN_6f6357c0 终算步意图（定位域；零数值效应在档）。
    PreFinalStep,
    /// 零值承伤事件意图（FUN_6f67f340(&0.0, attack)——含 0x80234 在册门+监听面）。
    ZeroDamageEvent,
    /// 0x80234 事件意图（在册门过；value=final）。
    DamageEvent80234 { value: f32 },
    /// 对象级监听通知意图（vt+0x170；capped=min(value, life@notify 时)）。
    ObjectListenerNotify { capped: f32 },
    /// 写终端落账（含 36B 差报 wire 像+抑制门/监听计数审计）。
    LifeWritten {
        outcome: LifeWriteOutcome,
        report: FloatDiffReport,
        diff_suppressed_4f: bool,
        listener_count_64: u32,
    },
    /// CEvent 0xd01e6 尾钩意图（FUN_6f6337a0；SetLife/Heal 共同）。
    CEvent01e6,
    /// 死亡跨越门（E-0247 三态；=entity_store::death_gate_e0247 复用）。
    DeathCrossing { outcome: DeathGateOutcome },
    /// +0x5c 0x2000 瞬置。
    Flags2000Set,
    /// +0x5c 0x2000 条件清（前置位清才清）。
    Flags2000Cleared,
    /// 观察者归因写意图（FUN_6f206680；handle=extra≠0 时 extra 位型 else packet.source）。
    AttributionPairWrite { handle: u32 },
    /// 观察者归因对复位意图（+0x94/+0x95←−1,−1）。
    ObserverPairReset,
}

/// 门序拒绝（各早退=状态零变化；`*out=0.0f` 覆写 out 初值 0x100 的位形由
/// out_after/Blocked 承载）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DamageBlocked {
    /// 已死门（+0x5c&0x100；E-0247 重复写零防线）。
    DeadGate,
    /// dt 豁免链命中。
    DtImmunity {
        class: DtImmunityClass,
        source: ImmunitySource,
    },
    /// 格挡位（flags&4，一轮修正器后判定）。
    BlockFlag,
    /// 吸收位（flags&0x10；零事件已 journal）。
    AbsorbFlag,
    /// 零量门（amount==0.0 ∨ +0x20 bit8∧flags&0x20==0；零事件已 journal）。
    ZeroAmount {
        zero_packet: bool,
        unit_flag_gate: bool,
    },
    /// 二轮修正器改零（amount==0.0 断链）。
    ModifierZeroed { category: u32 },
    /// 落血门关闭（重读 amount==0 ∨ 旗组合负；不可达位形=如实编码）。
    LifeWriteGateClosed,
    /// 数值域未闭合（结构化拒绝——不吞调用不假定通过）。
    Unclosed(NumericRefusal),
}

/// dt 豁免类（bVar1/bVar2 分类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DtImmunityClass {
    /// bVar1（vt+0x11c/+0x15c 链）。
    Class1,
    /// bVar2（+0x158 链）。
    Class2,
}

/// 豁免命中源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImmunitySource {
    /// vt+0x11c 查询命中。
    Vt11c,
    /// +0x15c 计数>0。
    Counter15c,
    /// +0x158 计数>0。
    Counter158,
}

/// 管线成功面（`*out` 最终值=−实际应用量；各乘数与 journal 全审计承载）。
#[derive(Debug, Clone, PartialEq)]
pub struct DamageApplied {
    /// `*param_1` 最终值（=−实际应用量；门序早退时为 Err 面）。
    pub out_after: f32,
    /// 实际应用量（=−写侧 actual；CUnit 体 void 只写 out——同值审计位）。
    pub applied: f32,
    /// 通知面 final（归因域切换后值）。
    pub final_amount: f32,
    /// 护甲乘数（支未触发=None）。
    pub armor_multiplier: Option<f32>,
    /// DamageBonus 乘数（门未过=None）。
    pub bonus_multiplier: Option<f32>,
    /// Ethereal 乘数（门未过=None）。
    pub ethereal_multiplier: Option<f32>,
    /// 夹取值（min(负值夹零, cap)）。
    pub clamped: f32,
    /// 死亡跨越三态。
    pub death: DeathGateOutcome,
    /// 全序 journal。
    pub journal: Vec<RdStep>,
}

/// 管线拒绝面（journal 携带至拒绝点为止的全序）。
#[derive(Debug, Clone, PartialEq)]
pub struct DamageRefused {
    pub blocked: DamageBlocked,
    pub journal: Vec<RdStep>,
}

/// 承伤通知面（FUN_6f67f340 体转录：0x80234 在册门→事件意图；attack∧源在场∧
/// 掩码对→min(value, life@now) 封顶监听意图）。`source_present`=packet.source≠0。
fn push_notify(
    journal: &mut Vec<RdStep>,
    inputs: &ReceiveDamageInputs,
    state: &UnitDamageState,
    source_present: bool,
    value: f32,
) {
    if inputs.event_80234_registered {
        journal.push(RdStep::DamageEvent80234 { value });
    }
    if inputs.attack_flag && source_present && state.mask_1dc & state.mask_1e0 != 0xffff_ffff {
        let life_now = state.life.value_78;
        // 班I FUN_6f67f340：`final < life ∨ final == life`→取 final，否则取 life=min。
        let capped = if value < life_now || value == life_now {
            value
        } else {
            life_now
        };
        journal.push(RdStep::ObjectListenerNotify { capped });
    }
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
