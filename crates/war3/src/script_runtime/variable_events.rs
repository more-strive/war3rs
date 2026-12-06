//! VariableEvent 源侧——E-0242 消费刀（2026-11-16；Game.dll 1.27 sha256
//! e04d1716…，链闭合判定见 `docs/evidence/e0242.md`）。
//!
//! **证据链（E-0242 §2/§3/§5/§6，体级）**：
//! - **注册**＝`TriggerRegisterVariableEvent` 0x6f1fa350（native 190
//!   `(Htrigger;SHlimitop;R)Hevent;`）：①型门 FUN_6f1d1410（句柄→
//!   CTriggerWar3）→填充体 FUN_6f25d0f0：[obj+0x34]=**limitop+0x80101**
//!   （比较键编码）、[obj+0x38]=FloatMini(limit)→FUN_6f26c4c0(串文，
//!   0x80268, this) 名注册（Ordinal_590 哈希+Ordinal_509 比名；名节点
//!   单例——**同串多次注册订阅并列桶内**）。native 体无枚举门（对象参数
//!   族）——limitop 越域不拒注册（比较核 switch 无 default→恒 0）。
//! - **写侧**＝解释器 case 0x12（数组写）值变化∧元素型==0xc（串）时
//!   前置回调B(旧串,EDX=1)/后置(新串,EDX=0)——接线在
//!   [`crate::script_runtime::stream_vm::NativeBridge::on_string_array_write`]；
//!   case 0x11（标量写）只调回调A＝**标量写不激发（负观察）**。
//! - **通知**＝回调B FUN_6f269860（asm 定谳）：域=*cookie→名查（**按串值
//!   内容**——注册名=varName 串文本 vs 被写串值，非变量名）→命中写
//!   [域+0x254]=值/[域+0x24c]=0x80268→evt=域+0x244→名节点事件源槽4→槽5→
//!   FUN_6f056340(0x80268) 桶分发→槽3 notify FUN_6f25f8b0（键门
//!   [evt+8]==0x80268→槽30 比较→真→栈构 CEvent{键 0x80202}→二段分发→
//!   本订阅对象桶 0x80202 内 trigger→CTriggerWar3 槽3 分发站）。
//!   miss=零通知（回调B TEST EAX/JZ 同形）。
//!
//! **产品边界**：二段分发复用 [`crate::script_runtime::trigger_events::dispatch`]
//! （分发站 FUN_6f27b0b0 转录；`EvalInput::Real`+源有效性读数 true＝
//! `tick_exec` 族1 fire 同口径）；动作环/评估经 [`TriggerHost`] 既有面。
//! 不另造触发器系统或通用观察者框架。载体域（CGameState +0x244 事件/
//! +0x24c 键/+0x254 值）以参数直供承载——域持久面无第二消费方（会话重建
//! FUN_6f26ce70 清名表已在档）。
//!
//! **沿留**：GameStateEvent（未决② 再分发键张力+listener 跨越通知体）；
//! 注销 thunk FUN_6f26e8b0 caller 与析构链（未决⑤）；Hevent 句柄铸造
//! （FUN_6f2651d0/CGameState+0x1a4 宿主）。均不在本刀。

use std::collections::BTreeMap;

use crate::script_runtime::trigger_events::{dispatch, DispatchOutcome, EvalInput};
use crate::script_runtime::trigger_host::{TrigObj, TriggerHost};

/// 写监视事件键（回调B：[域+0x24c]=0x80268——evt+8；notify 键门同值）。
/// 与 [`crate::script_runtime::trigger_events::KEY_GAME_STATE_EVENT`] 同一
/// 引擎键（CGameVarChangedEvent ctor 预置——键不随 gamestate 枚举算术）。
pub const KEY_VAR_CHANGED_EVENT: u32 = 0x80268;
/// 二段事件键（FUN_6f25f8b0：栈构 CEvent{local_18=0x80202}——订阅对象
/// 自身槽2 (0x80202,×2,trigger) 桶的再分发键；分发站 ctx 四压 {6,键−0x80200}。
pub const KEY_VAR_EVENT: u32 = 0x80202;
/// 比较键基（FUN_6f25d0f0：[obj+0x34]=limitop+0x80101——六键域 0x80101..0x80106）。
pub const LIMITOP_KEY_BASE: u32 = 0x80101;

/// EQUAL ε（DAT_6fb59468=0x3456BF95 f32 位型钉值——FUN_6f1e0540 case 0x80103）。
pub const EPS_EQUAL: f32 = 2.0000000233721948e-07;
/// NOT_EQUAL 阈值（DAT_6fb59398=0x3A83126F——case 0x80106；与
/// `stream_vm::REAL_EQ_EPSILON` 同位常量〔FUN_6f03f960〕互证）。
pub const EPS_NOT_EQUAL: f32 = 0.0010000000474974513;

/// 六键比较核 FUN_6f1e0540（e-cmpcore 伪码逐 case 转录）。
///
/// 操作数＝(值=evt+0x10，limit=[obj+0x38])——按 §6 调用形对位（推导级
/// 注记）；软减 FUN_6f0528b0 取差后 ABS——产品=f32 直减（同标准语义，
/// 位保留）。**switch 无 default→未知键恒 0**（引擎无臂直落）。
///
/// 增补Z-2 真字节钉值对拍（Z-2§5 F0.jt/F6.cmpops/cmpfloat，2026-12-06——逐条
/// 相符零改）：跳表 0x6f1e0618 索引=op−0x80101、越界（0x80100）ja→0＝`_` 臂；
/// EQ＝|a−b|<ε2 严格（1e-9→1、2.5e-7→0）；NE＝|a−b|≥ε1 含等（0.002f32−0.001f32
/// 邻值差精确=ε1→1、1e-7/1e-4→0）；六 op 于 (6.0, 5.0)→[0,0,0,1,1,1]。
pub fn compare(op_key: u32, value: f32, limit: f32) -> bool {
    match op_key {
        // 0x80101 LESS_THAN：*ECX<=*EDX ∧ *EDX!=*ECX（≤∧≠）。
        0x80101 => value <= limit && limit != value,
        // 0x80102 LESS_THAN_OR_EQUAL：*ECX<=*EDX。
        0x80102 => value <= limit,
        // 0x80103 EQUAL：|值−limit|<ε₂ₑ₋₇。
        0x80103 => (value - limit).abs() < EPS_EQUAL,
        // 0x80104 GREATER_THAN_OR_EQUAL：*EDX<=*ECX。
        0x80104 => limit <= value,
        // 0x80105 GREATER_THAN：*EDX<=*ECX ∧ *ECX!=*EDX。
        0x80105 => limit <= value && value != limit,
        // 0x80106 NOT_EQUAL：|值−limit|≥ε₀.₀₀₁。
        0x80106 => (value - limit).abs() >= EPS_NOT_EQUAL,
        _ => false,
    }
}

/// 整数线槽 30 包装 CMP_INT `0x6f259e60`（GSVT 通知用；Z-2§5 F6.cmpint/cmpint2
/// 真字节，2026-12-06 钉值）：int→float 转换站 INT2F `0x6f053b90` 在**包装内**
/// （`new as f32` 与 INT2F 于已取证值域同位型——0/6/−3 位型钉见
/// `tests/battle_boolexpr_e0211/cmpint.rs`；大数舍入未取证不加断言）；**op==
/// 0x80106 早退恒真**（真体 [esi+0x34]==0x80106 即返 1——不转换不比较）。
pub fn compare_int_wrapped(op_key: u32, new: i32, limit: f32) -> bool {
    if op_key == LIMITOP_KEY_BASE + 5 {
        return true;
    }
    compare(op_key, new as f32, limit)
}

/// 一条 VariableEvent 订阅（填充体 FUN_6f25d0f0 的产品面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VariableEventSubscription {
    /// 注册序（产品面对账位；引擎=AUEventRegNode 头插+Hevent 注册序）。
    pub seq: u32,
    /// 比较键（[obj+0x34]=limitop+0x80101——越域键不拒注册、比较恒 0）。
    pub op_key: u32,
    /// limit（[obj+0x38] FloatMini）。
    pub limit: f32,
    /// 目标触发器句柄（自身槽2 (0x80202,×2,trigger)——二段分发消费者）。
    pub trigger: i32,
}

/// 注册拒绝（注册链①型门——FUN_6f1d1410 失败形态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VariableEventReject {
    /// 句柄空/非 CTriggerWar3 对象。
    TriggerNotResolved,
}

/// VariableEvent 注册表（CGameState +0x21c 名注册表+名节点桶的产品面）。
///
/// 键＝**串值内容**（Ordinal_509 比名——注册名与被写串值同表同键）；
/// 同串多次注册＝名节点单例、订阅并列桶内（§9）。
#[derive(Debug, Default)]
pub struct VariableEventRegistry {
    nodes: BTreeMap<String, Vec<VariableEventSubscription>>,
    next_seq: u32,
}

impl VariableEventRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// 注册（native 190 产品面：①型门→[obj+0x34]/[obj+0x38] 填充→名注册）。
    ///
    /// `limitop`＝JASS limitop 枚举整值（0..5 常用；越域不拒——引擎 native
    /// 体无枚举门，比较核未知键恒 0）；`limit`＝比较阈值 real。
    pub fn register(
        &mut self,
        host: &TriggerHost,
        trigger: i32,
        var_name: &str,
        limitop: u32,
        limit: f32,
    ) -> Result<VariableEventSubscription, VariableEventReject> {
        // ①型门：句柄须解析为 CTriggerWar3（'lga+' 门的产品面=对象表查询）。
        if !matches!(host.object(trigger), Some(TrigObj::Trigger { .. })) {
            return Err(VariableEventReject::TriggerNotResolved);
        }
        self.next_seq += 1;
        let sub = VariableEventSubscription {
            seq: self.next_seq,
            op_key: LIMITOP_KEY_BASE.wrapping_add(limitop),
            limit,
            trigger,
        };
        self.nodes
            .entry(var_name.to_string())
            .or_default()
            .push(sub);
        Ok(sub)
    }

    /// 名节点订阅集（保序=注册序；对账面）。
    pub fn subscriptions_for(&self, name: &str) -> &[VariableEventSubscription] {
        self.nodes.get(name).map(Vec::as_slice).unwrap_or(&[])
    }

    /// 已注册名集合（保序；对账面——名节点单例核验）。
    pub fn watch_names(&self) -> Vec<&str> {
        self.nodes.keys().map(String::as_str).collect()
    }
}

/// 写监视命中订阅（槽30→比较核 FUN_6f1e0540〔值/limit〕真者——保序＝节点序；
/// 宿主层 [`notify_string_write`] 与臂内 fire 续体帧的目标环共用同一判定）。
pub fn hits_in<'a>(
    subs: &'a [VariableEventSubscription],
    value: f32,
) -> impl Iterator<Item = VariableEventSubscription> + 'a {
    subs.iter()
        .copied()
        .filter(move |sub| compare(sub.op_key, value, sub.limit))
}

/// 一次通知到一条订阅的二段分发结果（对账面——逐订阅分发站逐门结果）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VariableDispatchRecord {
    pub subscription: VariableEventSubscription,
    /// 分发站结果（二段键 [`KEY_VAR_EVENT`]——FUN_6f27b0b0 逐门）。
    pub outcome: DispatchOutcome,
}

/// 写监视通知（回调B FUN_6f269860→槽4→槽5→FUN_6f056340(0x80268) 桶分发→
/// 槽3 notify FUN_6f25f8b0→槽30 比较核→二段 CEvent{0x80202}→分发站）。
///
/// `text`＝被写**串值内容**（内容匹配——名查 FUN_6f26b810 Ordinal_509 比名，
/// 非变量名）；`replaced_out`＝true→事件值 1（旧串替换出·前置 EDX=1）/
/// false→0（新串写入·后置 EDX=0）。值以浮点 0.0/1.0 入比较（§9 验收
/// 口径——整→浮转换站点未逐=U-VE-2）。名查 miss＝零通知（引擎同形）；
/// notify 键门 [evt+8]==0x80268 在本路结构性成立（evt 键恒
/// [`KEY_VAR_CHANGED_EVENT`]——回调B 单一构造方）。源有效性门读数 true
/// ＝本域注册源在档（`tick_exec` 族1 fire 同口径）；评估
/// `EvalInput::Real`（两枚 kind＝类型级来源 [`crate::world_runtime::boolexpr::
/// TriggerKindSource`]＋fire 门统计值——E-0211 增补Z C8，旧注「`gate_kind_064`/
/// `eval_kind_048` 逐触发器显式输入、默认 0」作废；本路宿主层 realm 无 VM 在场，
/// 条件叶＝结构化停 `EvalBlocked`，零条件触发器照常点火）。
pub fn notify_string_write(
    registry: &VariableEventRegistry,
    host: &mut TriggerHost,
    text: &str,
    replaced_out: bool,
) -> Vec<VariableDispatchRecord> {
    // 名查（域+0x21c 表内容匹配）；miss=零通知。
    let Some(subs) = registry.nodes.get(text) else {
        return Vec::new();
    };
    // evt={+8=0x80268, +0x10=值}——[域+0x254]=EDX/[域+0x24c]=键的参数直供承载。
    let value = if replaced_out { 1.0f32 } else { 0.0f32 };
    hits_in(subs, value)
        .map(|sub| {
            // 真→栈构 CEvent{0x80202}→二段分发→分发站（既有实现复用）。
            let outcome = dispatch(host, sub.trigger, KEY_VAR_EVENT, true, EvalInput::Real);
            VariableDispatchRecord {
                subscription: sub,
                outcome,
            }
        })
        .collect()
}

// ===== GameStateEvent 面（E-0248 消费刀 2026-11-17；三层键分立+格写侧
// +浮线 notify 模型+整数线二段合流；档=`docs/evidence/e0248.md`+crossnotify
// 增补）=====

/// 输入通知键（三层键第①层=listener 工厂键；e0248 §键张力裁决）。
pub mod notify_input_keys {
    /// 整数线输入通知键（IntegerListener 桶——与 VariableEvent 回调B 同键）。
    pub const INTEGER: u32 = 0x80268;
    /// 浮点线下界跨越键（FloatListener 下界臂）。
    pub const FLOAT_LOWER: u32 = 0x80102;
    /// 浮点线上界跨越键（FloatListener 上界臂）。
    pub const FLOAT_UPPER: u32 = 0x80104;
    /// EQUAL 注册期定向键（FUN_6f256c10 重挂臂：读当前值定向
    /// 0x80102/0x80104——notify 门不收本键）。
    pub const FLOAT_EQUAL: u32 = 0x80103;
    /// 比较键基（[obj+0x34]=limitop+0x80101——与 VariableEvent 填充同域）。
    pub const LIMITOP_BASE: u32 = 0x80101;
}

/// 二段脚本键（三层键第②层；e0248：Variable=硬编码 0x80202（FUN_6f25f8b0）/
/// 状态族=[this+0x34]（FUN_6f25ed00）/联盟=硬编码 0x8020c（FUN_6f25e560））。
pub const KEY_STATE_EVENT_SECOND_STAGE: u32 = KEY_VAR_EVENT;
/// 浮点线追加注册桶键（FUN_6f25c670 追加挂 0x80203——**不经 notify 发射**
/// 〔双桶裁决 e0248 增补〕；产品=登记面承载）。
pub const KEY_FLOAT_APPEND_BUCKET: u32 = 0x80203;
/// CFloatEventReg notify 承接体 ε 门（DAT_6fb59398=0x3A83126F——与
/// [`EPS_NOT_EQUAL`] 同位常量；EQUAL 支滞回检查）。
pub const FLOAT_NOTIFY_EPS: f32 = EPS_NOT_EQUAL;
/// 触发器承接桶=填充尾挂桶 [obj+0x30]（浮 wrapper param_5 覆写例：gs==2→
/// 0x80106；缺省=[obj+0x34]——产品按订阅 `fill_tail_key` 记录承载）。
pub const FILL_TAIL_GS2_EXAMPLE: u32 = 0x80106;

/// tvfg 类真名与 vtable（e0248 增补三重直证：vftable 0x6F973B78/RTTI
/// `.?AVCFloatEventReg@@`@0x6fb87288/类名串@0x6f973bf4；31 槽）。
pub const TFVG_VTABLE: u32 = 0x6F97_3B78;
/// tvfg 静态初始化注册站（FUN_6f260480：单例 DAT_6fbe4cc0+"tvef"族→"tvfg"
/// tag→FUN_6f0308c0；tvsg=FUN_6f2604e0、tveu=FUN_6f260680 同构）。
pub const FN_TFVG_REGISTER: u32 = 0x6f26_0480;

/// GameState 格写差报（整数差报 FUN_6f10d5d0 / float 差报 FUN_6f10e2c0——
/// **值变化门**：同值零差报）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GameStateDiff {
    /// igamestate/fgamestate 枚举 id。
    pub state: i32,
    /// 旧值（首次写=从 0 起——格 ctor 零初值产品面）。
    pub old: f32,
    /// 新值（整数线以整值入、float 位型承载=产品注记）。
    pub new: f32,
    /// 线别（整数=FUN_6f10d5d0 int tag 面/浮点=FUN_6f10e2c0）。
    pub line: GameStateLine,
}

/// GameState 双线（CGameState ctor Float::vftable 0x6f96fd60（+0x5c）/
/// Integer::vftable 0x6f96fd88（+0x80）分域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStateLine {
    /// 整数线（igamestate）。
    Integer,
    /// 浮点线（fgamestate）。
    Float,
}

/// GameState 格容器（格选择器 FUN_6f2676f0/6f2676d0=id*0x10+this+0x3c/+8 的
/// 产品面：两线分表，格值=[格+0x78]）。
#[derive(Debug, Default)]
pub struct GameStateStore {
    integers: BTreeMap<i32, i32>,
    floats: BTreeMap<i32, f32>,
    diffs: Vec<GameStateDiff>,
}

impl GameStateStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// 整数格写（SetIntegerGameState 0x6f1f5ac0→格选址→FUN_6f039900 直存
    /// [格+0x78]+整数差报**值变化门**；同值=None 零差报）。
    pub fn set_integer(&mut self, state: i32, value: i32) -> Option<GameStateDiff> {
        let old = self.integers.get(&state).copied().unwrap_or(0);
        if old == value {
            return None;
        }
        self.integers.insert(state, value);
        let diff = GameStateDiff {
            state,
            old: old as f32,
            new: value as f32,
            line: GameStateLine::Integer,
        };
        self.diffs.push(diff);
        Some(diff)
    }

    /// 浮点格写（SetFloatGameState 0x6f1f4da0→格选址→FUN_6f03afb0 通用
    /// float 属性 setter→FUN_6f10e2c0 float 差报值变化门）。
    pub fn set_float(&mut self, state: i32, value: f32) -> Option<GameStateDiff> {
        let old = self.floats.get(&state).copied().unwrap_or(0.0);
        if old == value {
            return None;
        }
        self.floats.insert(state, value);
        let diff = GameStateDiff {
            state,
            old,
            new: value,
            line: GameStateLine::Float,
        };
        self.diffs.push(diff);
        Some(diff)
    }

    /// 整数格读（GetIntegerGameState 0x6f1e2b30→FUN_6f043d80 按索引取格
    /// 值对；miss 恒 0）。
    pub fn integer(&self, state: i32) -> i32 {
        self.integers.get(&state).copied().unwrap_or(0)
    }

    /// 浮点格读（GetFloatGameState 0x6f1e2500 的通用格面；==2
    /// GAME_STATE_TIME_OF_DAY 特例=会话注入面〔tick_exec 承载〕）。
    pub fn float_(&self, state: i32) -> f32 {
        self.floats.get(&state).copied().unwrap_or(0.0)
    }

    /// 差报带（保序=写序；承接体真发射=vt+0x20 域侧沿留——通知不自动）。
    pub fn diffs(&self) -> &[GameStateDiff] {
        &self.diffs
    }
}

/// CFloatEventReg notify 承接体模型（slot3=FUN_6f25e970：门
/// `[evt+8]∈{0x80101,0x80102,0x80104,0x80105}`；非 EQUAL 支直发
/// CScriptEvent{键=[this+0x30]} 经 slot4；EQUAL 注册=注册期定向不入门）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatNotifyOutcome {
    /// 跨越直发（承接桶键=订阅 `fill_tail_key`——[this+0x30] 记录面）。
    DirectEmit,
    /// 输入键在门外（0x80103 EQUAL 注册期已定向/其他键零承接）。
    OutOfGate,
}

/// 浮线 notify 门（纯判定；`_value`=滞回检查分离承载〔
/// [`float_notify_hysteresis`]〕；换向重挂=FUN_6f03aeb0 反向臂 0x80102↔
/// 0x80104+ε 门 `|值|<FLOAT_NOTIFY_EPS`——注册对象状态迁移，产品=门判定
/// 与滞回检查分离承载，重挂边=订阅记录改写不在此函数）。
pub fn float_notify_gate(input_key: u32, _value: f32) -> FloatNotifyOutcome {
    match input_key {
        0x80101 | 0x80102 | 0x80104 | 0x80105 => FloatNotifyOutcome::DirectEmit,
        _ => FloatNotifyOutcome::OutOfGate,
    }
}

/// 滞回 ε 门（EQUAL 支：|值|<DAT_6fb59398→门内〔承接体原文〕）。
pub fn float_notify_hysteresis(value: f32) -> bool {
    value.abs() < FLOAT_NOTIFY_EPS
}

/// 一条 GameStateEvent 订阅（`TriggerRegisterGameStateEvent` 0x6f1f9650 的
/// 产品面；e0242 §GameStateEvent 主链：**值域门 {0,1}=整数线 IntegerListener
/// /{2}=浮点线 FloatListener 键 0x80103 方向自适应/>2 拒**）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GameStateEventSubscription {
    pub seq: u32,
    /// whichState（igamestate 枚举值：0/1 整数线；2 浮点线）。
    pub which_state: i32,
    /// 比较键（[obj+0x34]=limitop+0x80101——状态族二段键缺省域）。
    pub op_key: u32,
    /// limit（FloatMini）。
    pub limit: f32,
    /// 触发器承接桶键（填充尾挂 [obj+0x30]；缺省=[obj+0x34]——本模型以
    /// op_key 承载缺省形，gs==2 覆写例 0x80106 见常量）。
    pub fill_tail_key: u32,
    /// 目标触发器句柄。
    pub trigger: i32,
}

/// GameStateEvent 注册拒绝。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStateEventReject {
    /// FUN_6f1d1410 型门：句柄空/非 CTriggerWar3。
    TriggerNotResolved,
    /// whichState>2 值域门（e0242：>2 拒）。
    OutOfDomain { which_state: i32 },
}

/// GameStateEvent 注册表（浮 wrapper FUN_6f25c670 双桶挂接的产品面：
/// 追加桶 0x80203+填充尾挂桶 [obj+0x30]——承接=尾挂桶，追加桶不发射）。
#[derive(Debug, Default)]
pub struct GameStateEventRegistry {
    subscriptions: Vec<GameStateEventSubscription>,
    next_seq: u32,
}

impl GameStateEventRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// 注册（①型门→值域门 {0,1,2}→填充 {op_key/limit/尾挂键}→双桶挂接记录）。
    pub fn register(
        &mut self,
        host: &TriggerHost,
        trigger: i32,
        which_state: i32,
        limitop: u32,
        limit: f32,
    ) -> Result<GameStateEventSubscription, GameStateEventReject> {
        if !matches!(host.object(trigger), Some(TrigObj::Trigger { .. })) {
            return Err(GameStateEventReject::TriggerNotResolved);
        }
        if which_state > 2 {
            return Err(GameStateEventReject::OutOfDomain { which_state });
        }
        let op_key = notify_input_keys::LIMITOP_BASE.wrapping_add(limitop);
        let fill_tail_key = if which_state == 2 {
            // gs==2 覆写例（e0248 §②：param_5 覆写 0x80106——仅此一例在档）。
            FILL_TAIL_GS2_EXAMPLE
        } else {
            op_key
        };
        self.next_seq += 1;
        let sub = GameStateEventSubscription {
            seq: self.next_seq,
            which_state,
            op_key,
            limit,
            fill_tail_key,
            trigger,
        };
        self.subscriptions.push(sub);
        Ok(sub)
    }

    /// 订阅集（保序=注册序）。
    pub fn subscriptions(&self) -> &[GameStateEventSubscription] {
        &self.subscriptions
    }

    /// 整数线写通知的命中订阅（槽30 CMP_INT 包装真者——保序＝注册序；臂内 fire
    /// 续体帧的目标环取自此面，与 [`Self::notify_integer_write`] 同一判定）。
    /// 整数线比较经 [`compare_int_wrapped`]（CMP_INT 0x6f259e60——NE 早退＋
    /// INT2F 转换在包装内；Z-2§5 F6.cmpint/cmpint2，2026-12-06 钉值）。
    pub fn integer_write_hits(
        &self,
        state: i32,
        new: i32,
    ) -> impl Iterator<Item = GameStateEventSubscription> + '_ {
        self.subscriptions
            .iter()
            .filter(move |s| s.which_state == state)
            .copied()
            .filter(move |s| compare_int_wrapped(s.op_key, new, s.limit))
    }

    /// 整数线写通知（差报 FUN_6f10d5d0→notify→槽30 比较（整→浮站点未逐
    /// =U-VE-2 同注记，`new as f32`）→二段 CScriptEvent{[obj+0x34]}→
    /// 分发站——与 [`notify_string_write`] 同形合流）。订阅匹配=which_state
    /// 即被写 igamestate 枚举（{0,1} 整数线）；浮线承接=tvfg slot3 域，
    /// 发射沿留不在此路。
    pub fn notify_integer_write(
        &self,
        host: &mut TriggerHost,
        state: i32,
        _old: i32,
        new: i32,
    ) -> Vec<VariableDispatchRecord> {
        self.integer_write_hits(state, new)
            .map(|s| {
                let outcome = dispatch(
                    host,
                    s.trigger,
                    KEY_STATE_EVENT_SECOND_STAGE,
                    true,
                    EvalInput::Real,
                );
                VariableDispatchRecord {
                    subscription: VariableEventSubscription {
                        seq: s.seq,
                        op_key: s.op_key,
                        limit: s.limit,
                        trigger: s.trigger,
                    },
                    outcome,
                }
            })
            .collect()
    }
}
