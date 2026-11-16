//! P2 伤害 native 入口契约——UnitDamageTarget/UnitDamagePoint 已证入口行为
//! （E-0240 消费刀，2026-11-16；纯消费零新取证）。
//!
//! 定位（任务边界）：**可执行入口契约**——参数门、解析失败短路、flags 组合、
//! dt 位掩码、[`WidgetDamageData`] 构造与 Point 双域分派全部按 E-0240 体级
//! 证据落码；承伤数值管线、空间枚举、延迟激发算法不在本刀（窄宿主接口
//! [`DamageHost`] 承接，域体归后续窗）。**不再增加 Pending 战斗壳**：本模块
//! 无 journal、无生命周期模型、无自动事件（与 `combat_rules`/`entity_store`
//! 战斗子层/`tick_consumers::BattleTickDomain` 并行分立，互不为证据）。
//!
//! 证据（全部在库）：
//! - E-0240 三入口体级+汇编（班A/B raw，`evidence/summaries/
//!   parallel-ev-damage-20261116_{a-entries,b-core}.txt`）：
//!   - UnitDamageTarget 0x6f1fab70：门序=单位解析〔FUN_6f1d1550，失败返 0
//!     且 widget 解析不被调〕→widget 解析〔FUN_6f1d17d0，失败返 0〕→
//!     damagetype≤0x80000000〔无符〕→attacktype≤7→weapontype≤0x18；
//!     flags=(attack?0x100:0)|(ranged?1:0)；dt 位掩码=1<<(dt&31)〔x86 SHL
//!     计数屏蔽〕；FUN_6f685690 建 [`WidgetDamageData`]+入口后写 +0x20
//!     attacktype；目标 vt+0x120 四实参〔out 初值 dword 0x100/结构/0/0〕；
//!     成功恒返 1（域结果零耦合——asm 0x6f1fabfd `MOV EAX,1` 紧随调用）。
//!   - UnitDamagePoint 0x6f1faa80：参数序=common.j 原文
//!     (whichUnit, delay, radius, x, y, amount, attack, ranged, attackType,
//!     damageType, weaponType)〔War3Patch 生效档 sha256 9cb04da1…；无 widget
//!     解析〕；门序=单位解析→damagetype→attacktype→weapontype；分岔=
//!     `COMISS 0.0,[delay]`+`JC`（asm 0x6f1faad4..e5）：delay≤0.0（含
//!     -0.0/-∞，CF=0）→即时域 FUN_6f6b19e0，delay>0.0（CF=1）**或 NaN**
//!     〔unordered 置 ZF=PF=CF=1〕→延迟域 FUN_6f1df4d0→FUN_6f6b3250；
//!     成功恒返 1。
//!   - WidgetDamageData 九域（FUN_6f685690 单一构造源）：+0x00 源/+0x04
//!     weapontype/+0x0c flags/+0x10 amount〔JASS real 指针形解引用〕/+0x14
//!     dt 位掩码/+0x18 0.0〔DAT_6fbb81d4 八字节钉值 00000000〕/+0x1c 0/
//!     +0x20 attacktype〔构造器写 0 后入口覆写〕；**+0x08 构造器与调用方均
//!     不写（栈未初始化域）——未闭合不承载，不猜零值**。
//! - E-0211 刀6/14 NATIVE_TABLE 行 546/547（注册签名面）+增补T Convert
//!   恒等族（attacktype/damagetype/weapontype=整值恒等——枚举域即门值域，
//!   入口不解码枚举名）。
//!
//! 红线（勿越）：
//! 1. 不实现空间枚举（FUN_6f661060 请求构造器/收集回调=E-0240 未决⑤）与
//!    延迟激发（0xd01c1 订阅消费者=未决⑥）——两域以 [`DamageHost`] 宿主
//!    方法承接，void 返回镜像原版 void 域；
//! 2. 不实现承伤管线（CUnit::ReceiveDamage 内部）与生命写入（落血=治疗槽
//!    vt+0x128 咽喉）——本刀零 HP 读写；未知 HP/护甲表/运行期初值
//!    （DAT_6fbb81d8 族静态恒 0=未决②）不以静态零值伪造；
//! 3. **不自动把 HP≤0 转成死亡事件**（致死判定在差报监听者域=未决①）；
//! 4. 不注册 JASS 主桥、不改世界推进顺序；
//! 5. flags 域内位（即时域 |0x40 等）归域体——入口只产 (0x100|1) 组合。

/// 伤害面 native/域体锚与站点常量（E-0240 班A/B/D raw 钉值；只锚证据面，
/// 不承载行为断言）。
pub mod damage_va {
    /// `UnitDamageTarget(Hunit;Hwidget;RBBHattacktype;Hdamagetype;Hweapontype;)B`
    /// （E-0211 NATIVE_TABLE 行 547）。
    pub const UNIT_DAMAGE_TARGET: u32 = 0x6f1f_ab70;
    /// `UnitDamagePoint(Hunit;RRRRRBBHattacktype;Hdamagetype;Hweapontype;)B`
    /// （行 546）。
    pub const UNIT_DAMAGE_POINT: u32 = 0x6f1f_aa80;
    /// 单位句柄解析器（FUN_6f1d1550；句柄表 FUN_6f268380+分型获取+会话域门
    /// tag 0x2b61676c+引用计数——域体归宿主实现）。
    pub const RESOLVE_UNIT: u32 = 0x6f1d_1550;
    /// widget 句柄解析器（FUN_6f1d17d0，与单位解析器同形）。
    pub const RESOLVE_WIDGET: u32 = 0x6f1d_17d0;
    /// WidgetDamageData 单一构造源（FUN_6f685690）。
    pub const WIDGET_DAMAGE_DATA_CTOR: u32 = 0x6f68_5690;
    /// 即时范围域（FUN_6f6b19e0；Point delay≤0 分支目标——空间枚举未证）。
    pub const IMMEDIATE_AREA_DOMAIN: u32 = 0x6f6b_19e0;
    /// 延迟域跳板（FUN_6f1df4d0；radius/amount 解引用成对后转 FUN_6f6b3250）。
    pub const DEFERRED_AREA_TRAMPOLINE: u32 = 0x6f1d_f4d0;
    /// 延迟域体（FUN_6f6b3250；*delay≤0 回即时域——入口已保证不发生）。
    pub const DEFERRED_AREA_DOMAIN: u32 = 0x6f6b_3250;
    /// 延迟对象填充体（FUN_6f6b5b10；+0x90 计数 cap4/+0x94..+0xa0 参数/
    /// +0xa4/+0xa8 源归因/+0xb0..+0xb8 归因对）。
    pub const DEFERRED_FILL: u32 = 0x6f6b_5b10;
    /// 延迟伤害订阅入队（FUN_6f043700，键 0xd01c1——消费者未证=未决⑥）。
    pub const DEFERRED_SUBSCRIBE: u32 = 0x6f04_3700;
    /// 延迟域池分配标签 fourCC 0x64646d67（FUN_6f6b47e0 返回值钉值）。
    pub const DEFER_POOL_TAG: u32 = 0x6464_6d67;
    /// 延迟伤害订阅键（FUN_6f6b5b10 尾 FUN_6f043700(param_1,0xd01c1,obj,0,0)）。
    pub const DEFER_SUBSCRIBE_KEY: u32 = 0x000d_01c1;
    /// 承伤虚槽偏移（目标 vt+0x120；CWidget 基类槽=平凡默认，CUnit 覆写）。
    pub const VT_RECEIVE_DAMAGE: u32 = 0x120;
    /// 承伤调用 out 初值（入口预写 dword 0x100——位型 0x00000100，**非
    /// 256.0f** 的 denormal 位型，按 dword 原样传入）。
    pub const RECEIVE_OUT_INIT_BITS: u32 = 0x100;
    /// 两域注入共用站点常量（FUN_6f6b19e0 param_6/FUN_6f1df4d0 param_7；
    /// 域内 `(const & 0x7e0)==0` 恒真→恒走 case 0xb 枚举注入）。
    pub const AREA_DOMAIN_CONST: u32 = 0xfdd1_f00e;
    /// 入口 flags：attack 位（`CMOVNZ` 0x100）。
    pub const FLAG_ATTACK: u32 = 0x100;
    /// 入口 flags：ranged 位（`OR EAX,0x1`）。
    pub const FLAG_RANGED: u32 = 0x1;
}

/// 单位对象引用（解析器产物；宿主域身份）。`None`=解析失败（原版返 0 短路），
/// 构造不设额外域——引用空间归宿主。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UnitRef(u32);

impl UnitRef {
    /// 构造（宿主域任意 u32）。
    pub const fn new(raw: u32) -> Self {
        UnitRef(raw)
    }

    /// 原值。
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// widget 对象引用（同 [`UnitRef`] 口径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WidgetRef(u32);

impl WidgetRef {
    /// 构造（宿主域任意 u32）。
    pub const fn new(raw: u32) -> Self {
        WidgetRef(raw)
    }

    /// 原值。
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// WidgetDamageData 已证字段包（FUN_6f685690 构造+入口后写 +0x20；9 dword
/// 结构族名 `??_AUWidgetDamageData@@`）。域偏移在字段档注；**+0x08 原版
/// 构造器与调用方均不写（栈未初始化域）——未闭合不承载，不猜零值**。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WidgetDamageData {
    /// +0x00 源对象（构造器 param_3=解析出的单位对象）。
    pub source: UnitRef,
    /// +0x04 weapontype（构造器 param_5 原值；消费点未证=未决③）。
    pub weapon_type: u32,
    /// +0x0c flags（构造器 param_4=(attack?0x100:0)|(ranged?1:0)）。
    pub flags: u32,
    /// +0x10 amount（构造器解引用 JASS real 指针形；入口无 amount 门——
    /// 负值/零原样入包，量值判定归域体）。
    pub amount: f32,
    /// +0x14 dt 位掩码（构造器 param_2=1<<(damagetype&31)）。
    pub dt_bitmask: u32,
    /// +0x18 浮点槽（构造器写 DAT_6fbb81d4——八字节钉值 00000000=0.0）。
    pub slot_18: f32,
    /// +0x1c（构造器写 0）。
    pub slot_1c: u32,
    /// +0x20 attacktype（构造器写 0、入口汇编后写覆写——两步合一在此构造）。
    pub attack_type: u32,
}

impl WidgetDamageData {
    /// 按 FUN_6f685690 调用站点构造（参数序=构造器实参序：amount 指针形、
    /// dt 位掩码、源对象、flags、weapontype；+0x20 覆写在入口站点完成）。
    pub const fn new(
        source: UnitRef,
        weapon_type: u32,
        flags: u32,
        amount: f32,
        dt_bitmask: u32,
        attack_type: u32,
    ) -> Self {
        WidgetDamageData {
            source,
            weapon_type,
            flags,
            amount,
            dt_bitmask,
            slot_18: 0.0,
            slot_1c: 0,
            attack_type,
        }
    }
}

/// vt+0x120 承伤调用形状（UnitDamageTarget 站点四实参：out 指针/结构指针/
/// attack 旗/附加 float）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReceiveDamageCall {
    /// param_2=结构指针承载的 WidgetDamageData。
    pub packet: WidgetDamageData,
    /// param_3=attack 旗——**入口站点恒 false**（attack 布尔已折入 flags
    /// 0x100，不复用此参；即时域逐目标站点才传 flags&0x100）。
    pub attack_flag: bool,
    /// param_4=附加 float——入口站点恒 0.0。
    pub extra: f32,
    /// param_1=out 指针的入口预写初值（dword 0x100——位型非 256.0f）。
    pub out_init_bits: u32,
}

/// vt+0x120 槽已证输出契约（槽写 `*out=−实际应用值`、返实际应用值；CWidget
/// 基类平凡槽=amount 取反转治疗）。**入口对两者零消费**（asm 0x6f1fabfd
/// `MOV EAX,1` 紧随调用——native 返回与槽结果无耦合）；回执面仅供宿主审计
/// 与后续承伤管线窗。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReceiveDamageOutcome {
    /// 槽写后的 out 值。
    pub out_after: f32,
    /// 槽返回值（=实际应用量）。
    pub applied: f32,
}

/// 即时范围处理请求（FUN_6f6b19e0 调用站点形状——Point delay≤0 分支）。
/// 站点钉死注入常量不入语义字段：count=1、域参数 0xfdd1f00e
/// （[`damage_va::AREA_DOMAIN_CONST`]）、归因 -1、过滤器 null、尾三参
/// (0,1,0)——域体（空间枚举 case 0xb+逐目标应用）未证=未决⑤，归宿主。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImmediateAreaRequest {
    /// 源单位对象（param_7）。
    pub source: UnitRef,
    /// 点对 x（ECX 寄存器形解引用）。
    pub x: f32,
    /// 点对 y（EDX 寄存器形解引用）。
    pub y: f32,
    /// 有效半径（param_1 对首 float；{radius,amount} 对 count=1）。
    pub radius: f32,
    /// 伤害量（param_1 对次 float）。
    pub amount: f32,
    /// dt 位掩码（param_3）。
    pub dt_bitmask: u32,
    /// 入口 flags（param_4 原值 (0x100|1) 组合——域内 |0x40 归域体）。
    pub flags: u32,
    /// attacktype（param_5）。
    pub attack_type: u32,
}

/// 延迟排程请求（FUN_6f1df4d0→FUN_6f6b3250 入队形状——Point delay>0 分支；
/// 寄存器形**与即时域换位**：ECX=delay、EDX=x，y 走 param_1 指针形）。
/// 域体（池标签分配+FUN_6f6b5b10 填充+0xd01c1 订阅入队+到期激发）未证=
/// 未决⑥，归宿主。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeferredAreaRequest {
    /// 源单位对象（param_8）。
    pub source: UnitRef,
    /// 延迟秒（ECX 寄存器形；站点已保证 >0.0 或 NaN——NaN 亦走本分支，
    /// 激发判定归域体）。
    pub delay: f32,
    /// 点对 x（EDX 寄存器形）。
    pub x: f32,
    /// 点对 y（param_1 指针形）。
    pub y: f32,
    /// 有效半径（param_2 指针形解引用，FUN_6f1df4d0 本地成对后传域体）。
    pub radius: f32,
    /// 伤害量（param_3 指针形解引用）。
    pub amount: f32,
    /// dt 位掩码（param_4）。
    pub dt_bitmask: u32,
    /// 入口 flags（param_5）。
    pub flags: u32,
    /// attacktype（param_6）。
    pub attack_type: u32,
}

/// 伤害域窄宿主接口（四面：对象解析×2/承伤/即时范围/延迟排程）。
///
/// 纪律：**无默认实现**（实现方逐面显式作答，无默认成功面）；入口对
/// [`DamageHost::receive_damage`] 回执零消费、对两域 void 调用透传——
/// 原版域即 void，请求必达（入口无丢弃路径）。
pub trait DamageHost {
    /// 单位解析（FUN_6f1d1550 语义；`None`=解析失败→入口返 0 短路）。
    fn resolve_unit(&mut self, handle: u32) -> Option<UnitRef>;

    /// widget 解析（FUN_6f1d17d0 语义；`None`=解析失败→入口返 0 短路）。
    fn resolve_widget(&mut self, handle: u32) -> Option<WidgetRef>;

    /// 承伤调用（目标 vt+0x120；四实参形状见 [`ReceiveDamageCall`]）。
    /// 返回槽已证输出契约（入口零消费）。
    fn receive_damage(
        &mut self,
        target: WidgetRef,
        call: ReceiveDamageCall,
    ) -> ReceiveDamageOutcome;

    /// 即时范围处理（FUN_6f6b19e0 域；原版 void——空间枚举未证，宿主承接）。
    fn damage_area_immediate(&mut self, request: ImmediateAreaRequest);

    /// 延迟排程（FUN_6f1df4d0→FUN_6f6b3250 域；原版 void——激发体未证）。
    fn damage_area_deferred(&mut self, request: DeferredAreaRequest);
}

/// damagetype→位掩码（`MOV EAX,1; SHL EAX,CL`——x86 32 位移位计数屏蔽=
/// 低 5 位；damagetype 无符域 [0,0x80000000] 已由入口门保证）。
const fn dt_bitmask(damage_type: u32) -> u32 {
    1u32 << (damage_type & 31)
}

/// 入口 flags（`CMOVNZ` 0x100+`OR` 0x1——JASS 布尔非零即真）。
const fn entry_flags(attack: bool, ranged: bool) -> u32 {
    let mut flags = 0;
    if attack {
        flags |= damage_va::FLAG_ATTACK;
    }
    if ranged {
        flags |= damage_va::FLAG_RANGED;
    }
    flags
}

/// UnitDamageTarget（0x6f1fab70；sig `(Hunit;Hwidget;RBBHattacktype;
/// Hdamagetype;Hweapontype;)B`）。参数序=common.j 原文。
///
/// 门序（asm 0x6f1fab70 钉死）：单位解析→widget 解析→damagetype 无符域
/// [0,0x80000000]→attacktype 0..7→weapontype 0..0x18；任一失败返
/// `false`（解析失败时后续解析/承伤均不发生）。全过→构造
/// [`WidgetDamageData`]→目标承伤槽调用（[`ReceiveDamageCall`] 四实参
/// 形状）→恒返 `true`（无中段拒绝；回执零消费）。
#[allow(clippy::too_many_arguments)]
pub fn unit_damage_target(
    host: &mut dyn DamageHost,
    unit_handle: u32,
    target_widget_handle: u32,
    amount: f32,
    attack: bool,
    ranged: bool,
    attack_type: u32,
    damage_type: u32,
    weapon_type: u32,
) -> bool {
    // asm 0x6f1fab7a：单位解析先行；失败即返（widget 解析不被调）。
    let Some(source) = host.resolve_unit(unit_handle) else {
        return false;
    };
    // asm 0x6f1fab8e：widget 解析；失败即返（零承伤）。
    let Some(target) = host.resolve_widget(target_widget_handle) else {
        return false;
    };
    // asm 0x6f1fab9c..b5：三类型门（damagetype→attacktype→weapontype）。
    if damage_type > 0x8000_0000 || attack_type > 7 || weapon_type > 0x18 {
        return false;
    }
    let flags = entry_flags(attack, ranged);
    let packet = WidgetDamageData::new(
        source,
        weapon_type,
        flags,
        amount,
        dt_bitmask(damage_type),
        attack_type,
    );
    // asm 0x6f1fabf7：目标 vt+0x120 四实参（out 初值 0x100/结构/0/0）；
    // 回执零消费——紧随 MOV EAX,1。
    let _ = host.receive_damage(
        target,
        ReceiveDamageCall {
            packet,
            attack_flag: false,
            extra: 0.0,
            out_init_bits: damage_va::RECEIVE_OUT_INIT_BITS,
        },
    );
    true
}

/// UnitDamagePoint（0x6f1faa80；sig `(Hunit;RRRRRBBHattacktype;
/// Hdamagetype;Hweapontype;)B`）。参数序=common.j 原文
/// (whichUnit, delay, radius, x, y, amount, attack, ranged, attackType,
/// damageType, weaponType)——**无 widget 解析**。
///
/// 门序（asm 0x6f1faa8a..b8）：单位解析→damagetype 无符域
/// [0,0x80000000]→attacktype 0..7→weapontype 0..0x18；任一失败返
/// `false`。分岔（`COMISS 0.0,[delay]`+`JC`，asm 0x6f1faad4..e5）：
/// `delay<=0.0`（含 -0.0/-∞；NaN 比较不取≤）→即时域请求；否则（>0.0
/// **或 NaN**——unordered 亦置 CF=1）→延迟排程请求。两分支均恒返
/// `true`；空间枚举/延迟激发算法不实现（[`DamageHost`] 承接）。
#[allow(clippy::too_many_arguments)]
pub fn unit_damage_point(
    host: &mut dyn DamageHost,
    unit_handle: u32,
    delay: f32,
    radius: f32,
    x: f32,
    y: f32,
    amount: f32,
    attack: bool,
    ranged: bool,
    attack_type: u32,
    damage_type: u32,
    weapon_type: u32,
) -> bool {
    // asm 0x6f1faa8a：单位解析先行；失败即返。
    let Some(source) = host.resolve_unit(unit_handle) else {
        return false;
    };
    // asm 0x6f1faa9f..b8：三类型门。
    if damage_type > 0x8000_0000 || attack_type > 7 || weapon_type > 0x18 {
        return false;
    }
    let flags = entry_flags(attack, ranged);
    let dt = dt_bitmask(damage_type);
    // COMISS+JC 等价形：`delay<=0.0` 为假 ⇔ 0.0<delay 或 unordered(NaN)
    // ——两者都取延迟分支（与原版 CF=1 跳转逐位对齐）。
    if delay <= 0.0 {
        host.damage_area_immediate(ImmediateAreaRequest {
            source,
            x,
            y,
            radius,
            amount,
            dt_bitmask: dt,
            flags,
            attack_type,
        });
    } else {
        host.damage_area_deferred(DeferredAreaRequest {
            source,
            delay,
            x,
            y,
            radius,
            amount,
            dt_bitmask: dt,
            flags,
            attack_type,
        });
    }
    true
}
