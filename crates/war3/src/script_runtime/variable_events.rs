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
/// `EvalInput::Real`（触发器 `gate_kind_064`/`eval_kind_048` 为 P③/P④
/// 边界显式输入——默认 0=kind 门关不评估，与引擎 kind==0 门同形）。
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
    subs.iter()
        .filter_map(|&sub| {
            // 槽30→比较核 FUN_6f1e0540（值/limit）；假→不产二段事件。
            if compare(sub.op_key, value, sub.limit) {
                // 真→栈构 CEvent{0x80202}→二段分发→分发站（既有实现复用）。
                let outcome = dispatch(host, sub.trigger, KEY_VAR_EVENT, true, EvalInput::Real);
                Some(VariableDispatchRecord {
                    subscription: sub,
                    outcome,
                })
            } else {
                None
            }
        })
        .collect()
}
