//! 事件注册族+分发站——E-0211 增补P M② 消费（写码刀6，纯消费零新取证；
//! 摘要单一源=`evidence/summaries/e0211p-trigger2.txt` §2）。
//!
//! **注册链五步同构（21 native 全表，job-q 21 体）**：
//! ①`FUN_6f1d1410`（句柄→CTriggerWar3，'lga+' 型门）②逐参解码 thunk 族
//! ③**事件枚举值域门+键算术（键=0x80200+枚举）**④族专属订阅体
//! `FUN_6f25cXX`（TimerEvent=`FUN_6f25cce0` 单行转发 `FUN_6f0437e0(timeout,
//! 0x80204,trigger,periodic,0)`=源代理订阅原语·源 vt 槽2）⑤`FUN_6f278a00`
//! （AUEventRegNode 挂 trigger+0x28）→`FUN_6f2651d0`（Hevent 句柄注册）。
//! 对象参数族两枚**固定键**：TimerEvent 0x80204 / GameStateEvent 0x80268
//! （订阅带 FUN_6f25c6f0，激发=VM 写监视回调 B FUN_6f269860——E-0231 §8）；
//! 其余对象参数族键=源侧对象。21 名全桥接线=`tick_exec`（枚举实参位经
//! [`enum_arg_index`] 机械定位）。
//!
//! **分发站=`FUN_6f27b0b0`（CTriggerWar3 vt 槽3）**：事件对象{+8 键,+0xc 源}
//! →FUN_6f037350 解析目标触发器→'lga+' 型门+`[+0x20]==0` 使能门→**特例键
//! 0x80274：[trig+0x60] 递减 clamp≥0 返 1（不清栈不点火）**→源有效性门→
//! 上下文栈四压 {2,4,5,6=键−0x80200}→**`FUN_6f27c020` 点火**（[trig+0x58]++
//! →+0x64 单元 kind≠0 门→FUN_6f279170 评估→TEST→[trig+0x5c]++→
//! FUN_6f279d80(0) 动作环）→四退。
//!
//! **边界（勿越）**：
//! - **源侧 per-tick walker=E-0231 增补Q 定谳**（FUN_6f0370f0=族1 fire 体，
//!   [node+0x18] vt 槽3=分发站同槽）——本域仍**无自主触发面**：注册与分发
//!   全是显式调用；执行链接线（GameTick→四族→族1 fire→本域）=
//!   `crate::script_runtime::tick_exec`。
//! - 评估双通道：`EvalInput::Real`＝M① 真执行（折算环+七槽表）；kind↔ctor
//!   映射（P③）与双单元写方（P④）未闭——kind=触发器显式字段；boolexpr
//!   子树求值（P②，vt+0x78 各类型体未取）——条件在档=结构化
//!   [`DispatchOutcome::EvalBlocked`]。`EvalInput::Reading`＝读数面（既有）。
//! - 源有效性门公式（`[[源+0xc]+0x28]&[+0x24]==0xffffffff→0`）=源对象内部
//!   域未建模——读数显式供给。

use crate::script_runtime::trigger_host::{TrigObj, TriggerHost};

/// 注册/分发链锚（Game.dll 1.27，sha256 e04d1716…）。
#[allow(dead_code)] // 锚表=文档面
pub mod va {
    /// 句柄→CTriggerWar3 型门 `FUN_6f1d1410`（注册链第①步/分发站头段）。
    pub const FN_TYPE_GATE: u32 = 0x6f1d1410;
    /// TimerEvent 订阅体 `FUN_6f25cce0`（单行转发 FUN_6f0437e0）。
    pub const FN_SUB_TIMER: u32 = 0x6f25cce0;
    /// 源代理订阅原语 `FUN_6f0437e0`（源对象 vt 槽2 五参挂接；19 callers=
    /// 全族「向源注册」站）。
    pub const FN_SUBSCRIBE_PRIM: u32 = 0x6f0437e0;
    /// PlayerUnitEvent 订阅体 `FUN_6f25c8e0`（双虚调挂接形）。
    pub const FN_SUB_PLAYER_UNIT: u32 = 0x6f25c8e0;
    /// AUEventRegNode 挂链体 `FUN_6f278a00`（头插 trigger+0x28）。
    pub const FN_NODE_ATTACH: u32 = 0x6f278a00;
    /// Hevent 句柄注册 `FUN_6f2651d0`（注册链第⑤步尾）。
    pub const FN_HEVENT_REGISTER: u32 = 0x6f2651d0;
    /// game+0x1c 惰建 getter `FUN_6f1c3200`（注册链语境）。
    pub const FN_LAZY_GAME_1C: u32 = 0x6f1c3200;
    /// 分发站 `FUN_6f27b0b0`（CTriggerWar3 vt 槽3；1204B）。
    pub const FN_DISPATCH_STATION: u32 = 0x6f27b0b0;
    /// 点火体 `FUN_6f27c020`（47B：计数→kind 门→评估→执行计数→动作环）。
    pub const FN_FIRE: u32 = 0x6f27c020;
    /// 条件聚合器 `FUN_6f279170`（七槽跳表 @0x6f279210+0xa0；M①）。
    pub const FN_EVAL_AGGREGATOR: u32 = 0x6f279170;
    /// 单触发器条件全量求值环 `FUN_6f278bb0`（AND/OR 并行折无短路；M①）。
    pub const FN_EVAL_LOOP: u32 = 0x6f278bb0;
    /// 动作环 `FUN_6f279d80`（执行体=FUN_6f27a5e0）。
    pub const FN_ACTION_RING: u32 = 0x6f279d80;
    /// 上下文栈推 `FUN_6f26b980`（分发站四压 {2,4,5}）。
    pub const FN_CTX_PUSH: u32 = 0x6f26b980;
    /// 上下文栈推（键槽位 6）`FUN_6f26b920`。
    pub const FN_CTX_PUSH_KEY: u32 = 0x6f26b920;
}

/// 触发器事件源第二刀锚（E-0263：fire 核/分发宿主/死亡发射链/订阅类
/// 五族 vtable——文档面；消费执行面=`crate::script_runtime::tick_exec`
/// `emit_unit_death`）。
#[allow(dead_code)] // 锚表=文档面
pub mod va_e0263 {
    /// 全域激发核 `FUN_6f245080(key,source)`（49 callers）：Ordinal_401
    /// (0x14,"CPlayerWar3.cpp",0x76b) 构 CScriptEvent{+8=key,+0x10=source}
    /// +FUN_6f1c3200+FUN_6f26b980(3,this,0) ctx 压槽3+FUN_6f2651d0(source,1)
    /// 源对象句柄注册（GetTriggerUnit 族底座）+FUN_6f25bc60（tag "dcsw"
    /// 源活性门 vt+0x1c）→this->vt slot4(event) 分发→FUN_6f2662e0(句柄)
    /// 回收。this=分发宿主。
    pub const FN_FIRE_CORE: u32 = 0x6f24_5080;
    /// 死亡发射体 `FUN_6f65e170`（asm 钉：`MOV EBX,ECX;PUSH [ebp+8];
    /// PUSH EBX;CALL 0x6f668890;MOV ECX,EAX;CALL 0x6f242e80`——owner 玩家
    /// 记录直入 ECX=E-0247「全域带」读法精化勘正）。
    pub const FN_DEATH_EMIT: u32 = 0x6f65_e170;
    /// GetOwningPlayer 核 `FUN_6f668890`（E-0253 §3 互证）。
    pub const FN_GET_OWNING_PLAYER: u32 = 0x6f66_8890;
    /// 0x80214 键专用 wrapper `FUN_6f242e80`（gate FUN_6f0566d0(0x80214)
    /// →AGILE 借出链→填充→FUN_6f245080(0x80214,ctx)；唯一 caller=
    /// FN_DEATH_EMIT——键专用非通用）。
    pub const FN_KEY0214_WRAPPER: u32 = 0x6f24_2e80;
    /// 单位自桶发射原语 `FUN_6f65d6e0`（45 callers 连片——0x80235/0x8023d/
    /// 0x8023e/0x8024b/0x8024d 单位线走单位自桶）。
    pub const FN_UNIT_BUCKET_EMIT: u32 = 0x6f65_d6e0;
    /// widget 面素事件分发 `FUN_6f633650`（素 CEvent{0x80259,payload}+
    /// CEvent{0xd01a0}——KillUnit 轻路径同用）。
    pub const FN_WIDGET_RAW_DISPATCH: u32 = 0x6f63_3650;
    /// dedw notify `FUN_6f25e6d0`（门 0xd01a0→归因→CScriptEvent{0x80259}
    /// →sub 桶→trigger——订阅类 vtable 0x6F9737B8 槽3，E-0247 在库）。
    pub const FN_DEDW_NOTIFY: u32 = 0x6f25_e6d0;
    /// 击杀源玩家对填充 `FUN_6f67b560`（[evt+0x2c/0x30]——单位线死亡/in-range
    /// 借出 ctx 填充）。
    pub const FN_KILLER_PAIR_FILL: u32 = 0x6f67_b560;
    /// 源活性门 `FUN_6f25bc60`（tag "dcsw" vt+0x1c——fire 核内）。
    pub const FN_SOURCE_LIVENESS_DCSW: u32 = 0x6f25_bc60;
    /// 事件回收 `FUN_6f2662e0`（句柄）。
    pub const FN_EVENT_RECYCLE: u32 = 0x6f26_62e0;
    /// CObserver 槽4 路由体 `FUN_6f0562e0`（147B 全体=`this->vt[5](*(evt+8),
    /// evt)` 纯转发——E-0263 §5 体级：E-0094① 路由链形首次体级钉定）。
    pub const FN_OBSERVER_ROUTE_SLOT4: u32 = 0x6f05_62e0;
    /// 桶走查 `FUN_6f056340`（→node[2]->vt+0xC=CTriggerWar3 槽3 分发站——
    /// E-0101③/E-0231 af..ai 在库互证）。
    pub const FN_BUCKET_WALK: u32 = 0x6f05_6340;
    /// 在册门 `FUN_6f0566d0`（[this+8]!=0→FUN_6f056710(key,0) 桶查询——
    /// 零注册短路全族通用首门）。
    pub const FN_ENREGISTERED_GATE: u32 = 0x6f05_66d0;
    /// 订阅类五族 vtable（E-0263 §2 全表直读）：带类（PlayerEvent+
    /// PlayerUnitEvent 共用，slot7 "tvep"）。
    pub const VT_BAND_TVEP: u32 = 0x6f97_3e34;
    /// CUnitEventReg（单位线 UnitEvent/FilterUnitEvent，slot7 "tveu"；
    /// 类名串直读 @0x6f974430）。
    pub const VT_UNIT_TVEU: u32 = 0x6f97_43b8;
    /// CRegionEventReg（区域 enter/leave 共用；类名串直读 @0x6f974128）。
    pub const VT_REGION: u32 = 0x6f97_40b0;
    /// PlayerState 类（slot3 FUN_6f25f0b0；固定键 0x8020b notify 写方）。
    pub const VT_PLAYER_STATE: u32 = 0x6f97_3f70;
    /// CPlayerChatEvent（0x80210 聊天臂+0x80260 单例转发臂；类名串直读
    /// @0x6f973f38）。
    pub const VT_CHAT: u32 = 0x6f97_3ec0;
    /// UnitInRange 类（slot3=FUN_6f25f2a0 router→FUN_6f259eb0 真 notify）。
    pub const VT_IN_RANGE: u32 = 0x6f97_4014;
}

/// 事件键基（键=0x80200+枚举；值域表=摘要 §2）。
pub const KEY_BASE: u32 = 0x80200;
/// TimerEvent 固定键（FUN_6f0437e0(timeout,**0x80204**,trigger,periodic,0)
/// ——GameEvent enum 4 槽位；=KEY_BASE+4）。
pub const KEY_TIMER_EVENT: u32 = 0x80204;
/// 特例递减键 0x80274（分发站：[trig+0x60] 递减 clamp≥0 返 1 不点火）。
pub const KEY_PENDING_DECREMENT: u32 = 0x80274;
/// GameEvent/PlayerEvent 特引键 0x8020c（两族特支锚）。
pub const KEY_SPECIAL_020C: u32 = 0x8020c;
/// GameStateEvent 固定键 0x80268（E-0231 §8/增补 af..ai）：订阅带
/// `FUN_6f25c6f0`←`TriggerRegisterGameStateEvent`（native 0x6f1f9650）；
/// 激发=VM 变量/数组写监视回调 B `FUN_6f269860`（名查→[域+0x254]=值+
/// [域+0x24c]=0x80268→vt 槽4）——与 TimerEvent 0x80204 同构配对（不随
/// gamestate 枚举算术）。
pub const KEY_GAME_STATE_EVENT: u32 = 0x80268;
/// WidgetDeath 固定键 0x80259（E-0247：EVENT_WIDGET_DEATH=ConvertWidgetEvent(89)
/// ——订阅类 tag "dedw"（0x77646564）、vtable 0x6F9737B8 槽3=FUN_6f25e6d0；
/// 注册链 FUN_6f25c350 asm 定谳：widget 桶挂 **0xd01a0**←sub
/// （FUN_6f635580(widget,sub,1) 三 push 钉定）、sub 自桶挂 0x80259←trigger
/// ——`TriggerRegisterDeathEvent` 0x6f1f9140 的产品键（对象参数族第三枚
/// 固定键））。
pub const KEY_WIDGET_DEATH: u32 = 0x80259;
/// UnitDeath 固定键 0x80235（E-0247：EVENT_UNIT_DEATH=ConvertUnitEvent(53)
/// =KEY_BASE+53——单位自桶两层挂接 FUN_6f25ce40；UnitEvent 门域
/// 0x34..=0x58 含 53）。
pub const KEY_UNIT_DEATH: u32 = 0x80235;
/// PlayerUnitDeath 固定键 0x80214（E-0247：ConvertPlayerUnitEvent(20)
/// =KEY_BASE+20——**分发宿主=owner 玩家对象桶**（E-0263 §5 asm 钉勘正
/// E-0247「全域带」读法：FUN_6f65e170→FUN_6f668890（GetOwningPlayer 核）
/// 返回值直入 ECX→FUN_6f242e80〔0x80214 键专用 wrapper，唯一 caller=死亡
/// 发射体 FUN_6f65e170〕）。
pub const KEY_PLAYER_UNIT_DEATH: u32 = 0x80214;

/// EnterRegion 固定键 0x80205（E-0263 §5/§8：注册核 FUN_6f25cbd0
/// enter(旗标 1)=FUN_6f042c80(0x401900c8,this)+trigger 挂固定键——键算术
/// 不适用=对象参数族第四枚固定键；=EVENT_PLAYER_ENTER_REGION 语义位，
/// 产品常量=登记面（**激发=Pending 红线**：上游检测站未闭，见
/// [`region_internal_keys`]——禁伪造点火））。
pub const KEY_ENTER_REGION: u32 = 0x80205;
/// EVENT_PLAYER_DEFEAT 键（0x80200+13；fire wrapper FUN_6f242050——
/// caller={6f24bee0〔RemovePlayer〕,6f35c7e0〔UI 弃权〕}，E-0266 §2a）。
pub const KEY_PLAYER_DEFEAT: u32 = 0x8020d;
/// EVENT_PLAYER_VICTORY 键（0x80200+14；fire wrapper FUN_6f244f90）。
pub const KEY_PLAYER_VICTORY: u32 = 0x8020e;
/// LeaveRegion 固定键 0x80206（E-0263 §5/§8：FUN_6f25cbd0 leave(旗标 0)
/// =FUN_6f042ca0(0x401900c9,this)+trigger 挂固定键；drain 体 FUN_6f259b80
/// 栈构 CScriptEvent{键=0x80206-(flag!=0)}——enter(1)→0x80205/
/// leave(0)→0x80206）。产品常量=登记面（激发=Pending 红线同上）。
pub const KEY_LEAVE_REGION: u32 = 0x80206;
/// PlayerStateEvent 固定键 0x8020b（E-0263 §5/§7：notify 体 FUN_6f25f0b0
/// 六键比较过门写 [this+0x34]=0x8020b+栈构 CScriptEvent{0x8020b}——键算术
/// 不适用=对象参数族第五枚固定键候选，=EVENT_PLAYER_STATE_LIMIT(11)
/// 语料✓。**本仓 event_key 未同步**：state 枚举→键算术模型重推导归
/// E-0211/E-0253 归属窗〔未决登记〕，常量先行钉值承载证据面）。
pub const KEY_PLAYER_STATE_EVENT: u32 = 0x8020b;
/// UnitInRange 固定键 0x8023d（E-0263 §5/§7：注册核 FUN_6f25cac0→
/// RangeListener 工厂 FUN_6f03ee40（"Position.cpp:0xb6"，0x10B 对象）→
/// FUN_6f045f20 注册+trigger 挂固定键=EVENT_UNIT_TARGET_IN_RANGE(61)
/// 语料✓；fire 站=FUN_6f65e830 单位桶分发）。
pub const KEY_UNIT_IN_RANGE: u32 = 0x8023d;

/// 死亡链内部键族（E-0247 事实面：三键分立+差报/分发/早警内部键——
/// 桶路由面=观察者桶〔E-0231 af..ai 同设施〕，不随 0x80200 键算术）。
pub mod death_internal_keys {
    /// widget 死亡通知（FUN_6f635580 监听者挂接第一键）。
    pub const WIDGET_DEATH_NOTIFY: u32 = 0xd01a0;
    /// 生命变化差报键（FUN_6f635610 监听者挂接；E-0240 float 差报同域）。
    pub const LIFE_CHANGED: u32 = 0xd01e6;
    /// 死亡分发执行键（FUN_6f676f60=0xd0164 唯一激发站；CUnit slot3
    /// case 0xd0164→FUN_6f67edd0 全执行）。
    pub const DEATH_DISPATCH: u32 = 0xd0164;
    /// 死亡早警带键（FloatListener dir=0 带下沿；**L=DAT_6fb593e0=0.4f、
    /// eps=0.005f〔0x6fbc5fd8〕**；双变体：监视族 ctor FUN_6f50bb70/单位自挂
    /// 早警臂 FUN_6f67ad90〔臂存 unit+0xa8〕）。
    pub const DEATH_EARLY_WARN: u32 = 0xd019f;
    /// 死亡守卫执行键（CUnit slot3 case 0xd019f→FUN_6f65c480 守卫型
    /// 「[+0x5c]bit0x100 已死门」）。
    pub const DEATH_GUARD: u32 = 0xd019f;
    /// 延迟键（buff ctor 三连挂 0xd01c1/0xd01c3/0xd019f——crossnotify）。
    pub const DELAY_ARM: u32 = 0xd01c1;
    /// 延迟臂伴键。
    pub const DELAY_ARM_C3: u32 = 0xd01c3;
    /// notify 门伴键（FUN_6f6bb960：0xd01c4→FUN_6f0434f0+vt+0x5c）。
    pub const NOTIFY_GATE_C4: u32 = 0xd01c4;
    /// 死亡分发带（0xd0153..=0xd0178——E-0247 站点普查带）。
    pub const DISPATCH_BAND: std::ops::RangeInclusive<u32> = 0xd0153..=0xd0178;
}

/// 区域链登记（E-0263 §3/§8 全环体级；**2026-11-17 E-0267 消费刀收口
/// 零点火面**：上游检测站已闭并落码——检测链=`world_runtime::
/// region_detect`、火面=`tick_exec::emit_region_event`（region 绑定门
/// +filter 门→分发站→动作环）；键非 imm32 承载勘正=E-0267 勘误一
/// 〔job B 搜索换位错致伪零〕）。
///
/// 挂链全环（证据序）：注册（FUN_6f25cbd0——两 native 0x6f1f9390/0x6f1f97a0
/// 仅二 caller）→订阅挂接（类别键自节点=this->vt slot2(键,键,sub)）→某站
/// 以 CEvent{类别键} 分发至订阅（**未定位**）→router slot3 FUN_6f25f2d0
/// （键臂 {0x80275/0x401900c8/0x401900c9}）→FUN_6f259f90（payload 门+
/// filter [this+0x38] vt+0x78 门→AURegionEvent 节点〔分配串
/// s___AURegionEvent___6fb870fc 直读〕入 [this+0x54] 链+pending 键注册）→
/// 0x80275 notify→FUN_6f259b80（drain 全体：逐节点 slot 域解析+活性复检→
/// ctx 压槽0→**栈构 CScriptEvent{键=0x80206-(flag!=0)}**→FUN_6f668890
/// owner→vt slot4 分发→trigger→CTriggerWar3 槽3）。
pub mod region_internal_keys {
    /// enter 订阅挂接类别键（FUN_6f042c80 自节点注册）。
    pub const ATTACH_ENTER: u32 = 0x4019_00c8;
    /// leave 订阅挂接类别键（FUN_6f042ca0 自节点注册）。
    pub const ATTACH_LEAVE: u32 = 0x4019_00c9;
    /// pending 键（FUN_6f043700(&0.0f,0x80275,this,0,0)——AURegionEvent
    /// 节点入链后挂；=分发站特例键 [`KEY_PENDING_DECREMENT`] 0x80274
    /// 相邻族〔触发器待决域〕）。
    pub const PENDING_NOTIFY: u32 = 0x80275;
}

/// 事件枚举值域（摘要 §2 键/值域表逐行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventDomain {
    /// GameEvent：enum∈{0..=0xa, 0x100..=0x104}（另特引 0x8020c）。
    GameEvent,
    /// PlayerEvent：enum<0x100（另 0x8020c 特支）。
    PlayerEvent,
    /// PlayerUnitEvent：enum∈{0x12..=0x32, 0x10d..=0x117}。
    PlayerUnitEvent,
    /// UnitEvent/FilterUnitEvent：enum∈{0x3c..=0x57, 0x11e..=0x128}。
    UnitEvent,
    /// PlayerStateEvent：state<0x1a。
    PlayerStateEvent,
    /// UnitStateEvent：limitop<0x80106。
    UnitStateEvent,
    /// 对象参数族（无枚举域门——订阅体直收对象/实参；键=源侧承载，
    /// 已钉=TimerEvent 0x80204）。
    ObjectParam,
}

impl EventDomain {
    /// 值域判定（域内=true）。
    pub fn admits(&self, value: u32) -> bool {
        match self {
            EventDomain::GameEvent => {
                (0..=0xa).contains(&value) || (0x100..=0x104).contains(&value)
            }
            EventDomain::PlayerEvent => {
                // E-0263 §5 体级直读勘正（E-0253 已记同值✓）：门={0xb..0x11}
                // ∪{0x105..0x10c}——M② 摘要「enum<0x100」过宽（13..17=
                // DEFEAT..END_CINEMATIC 语料对合带+261..268 高带）。
                (0xb..=0x11).contains(&value) || (0x105..=0x10c).contains(&value)
            }
            EventDomain::PlayerUnitEvent => {
                // E-0263 §5 体级直读勘正（FUN_6f25ef50 带键门 0x33 互证，
                // native 体 `<0x21||==0x21`=≤）：门={0x12..0x33}∪{0x10d..0x118}
                // ——M② 表/E-0253 表尾 {0x12..0x32}/{0x10d..0x117} 各差一。
                (0x12..=0x33).contains(&value) || (0x10d..=0x118).contains(&value)
            }
            EventDomain::UnitEvent => {
                // E-0211 增补Y 体级勘正（0x6f1fa060 伪码双段范围检查直读）：
                // 引擎门=0x34..=0x58 ∪ 0x119..=0x129（M② 表扫域 0x3c..=0x57
                // ∪ 0x11e..=0x128 过窄——漏 0x34..0x3b/0x58/0x119..0x11d/
                // 0x129；common.j EVENT_UNIT_DEATH=53 即在补入带内）。
                (0x34..=0x58).contains(&value) || (0x119..=0x129).contains(&value)
            }
            EventDomain::PlayerStateEvent => value < 0x1a,
            EventDomain::UnitStateEvent => value < 0x80106,
            EventDomain::ObjectParam => true,
        }
    }
}

/// 事件键计算（键算术=0x80200+枚举；对象参数族直收实参）。
///
/// Err=值域门外（注册链第③步拒绝形态）。对象参数族固定键（E-0263 §5
/// 定谳 3→7 枚，均不随 0x80200 算术）：TimerEvent 0x80204（第④步订阅体
/// 直收 timeout/periodic，枚举槽位=4）/ GameStateEvent 0x80268（VM 写监视
/// 回调 B 激发）/ DeathEvent 0x80259 / EnterRegion 0x80205 / LeaveRegion
/// 0x80206 / UnitInRange 0x8023d / PlayerAllianceChange 0x8020c（注册核
/// FUN_6f25c2d0 trigger 挂固定键——E-0263 §7）；PlayerStateEvent 0x8020b
/// 固定键候选**本仓未同步**（键模型重推导归 E-0211/E-0253 归属窗——
/// [`KEY_PLAYER_STATE_EVENT`] 注记）。
pub fn event_key(
    native: &RegistrationNative,
    enum_value: Option<u32>,
) -> Result<Option<u32>, DomainReject> {
    if native.domain == EventDomain::ObjectParam {
        return Ok(match native.name {
            "TriggerRegisterTimerEvent" => Some(KEY_TIMER_EVENT),
            "TriggerRegisterGameStateEvent" => Some(KEY_GAME_STATE_EVENT),
            // E-0247：widget 死亡线=固定键 0x80259（注册链 FUN_6f25c350
            // 双桶挂接——widget 桶 0xd01a0←sub、sub 自桶挂 0x80259←trigger）。
            "TriggerRegisterDeathEvent" => Some(KEY_WIDGET_DEATH),
            // E-0263 §5/§8：区域两族固定键（FUN_6f25cbd0 enter/leave 旗标
            // 分支——激发面=Pending 红线 [`region_internal_keys`]，登记面
            // 键值如实钉定）。
            "TriggerRegisterEnterRegion" => Some(KEY_ENTER_REGION),
            "TriggerRegisterLeaveRegion" => Some(KEY_LEAVE_REGION),
            // E-0263 §5/§7：in-range 固定键（FUN_6f25cac0→RangeListener
            // 工厂→FUN_6f045f20 注册+trigger 挂 0x8023d）。
            "TriggerRegisterUnitInRange" => Some(KEY_UNIT_IN_RANGE),
            // E-0263 §7：联盟核 FUN_6f25c2d0 trigger 挂固定键 0x8020c
            // （=EVENT_PLAYER_ALLIANCE_CHANGED(12) 语料✓）。
            "TriggerRegisterPlayerAllianceChange" => Some(KEY_SPECIAL_020C),
            _ => None,
        });
    }
    let Some(v) = enum_value else {
        return Err(DomainReject::MissingEnum);
    };
    if !native.domain.admits(v) {
        return Err(DomainReject::OutOfDomain {
            domain: native.domain,
            value: v,
        });
    }
    Ok(Some(KEY_BASE.wrapping_add(v)))
}

/// 值域拒绝（注册链第③步）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainReject {
    /// 枚举域族缺枚举实参。
    MissingEnum,
    /// 枚举值在族值域外。
    OutOfDomain { domain: EventDomain, value: u32 },
}

/// 一行注册族 native（21 全表；VA=`evidence/summaries/e0211-natives.txt`
/// E1 表 fn 列）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegistrationNative {
    pub name: &'static str,
    /// native 分发体 VA（0x6f1f9xxx 带）。
    pub va: u32,
    pub domain: EventDomain,
}

/// 注册族 21 全表（job-q batch 逐体；排版=摘要 §2 值域表对照）。
#[rustfmt::skip]
pub const REGISTRATION_FAMILY: [RegistrationNative; 21] = [
    RegistrationNative { name: "TriggerRegisterVariableEvent",          va: 0x6f1f_a350, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterTimerEvent",             va: 0x6f1f_9d60, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterTimerExpireEvent",       va: 0x6f1f_9e20, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterGameStateEvent",         va: 0x6f1f_9650, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterDialogEvent",            va: 0x6f1f_92d0, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterDialogButtonEvent",      va: 0x6f1f_9210, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterGameEvent",              va: 0x6f1f_9570, domain: EventDomain::GameEvent },
    RegistrationNative { name: "TriggerRegisterPlayerStateEvent",       va: 0x6f1f_9b40, domain: EventDomain::PlayerStateEvent },
    RegistrationNative { name: "TriggerRegisterPlayerEvent",            va: 0x6f1f_9a20, domain: EventDomain::PlayerEvent },
    RegistrationNative { name: "TriggerRegisterPlayerUnitEvent",        va: 0x6f1f_9c60, domain: EventDomain::PlayerUnitEvent },
    RegistrationNative { name: "TriggerRegisterPlayerAllianceChange",   va: 0x6f1f_9880, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterPlayerChatEvent",        va: 0x6f1f_9950, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterUnitStateEvent",         va: 0x6f1f_a260, domain: EventDomain::UnitStateEvent },
    RegistrationNative { name: "TriggerRegisterDeathEvent",             va: 0x6f1f_9140, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterUnitEvent",              va: 0x6f1f_a060, domain: EventDomain::UnitEvent },
    RegistrationNative { name: "TriggerRegisterFilterUnitEvent",        va: 0x6f1f_9470, domain: EventDomain::UnitEvent },
    RegistrationNative { name: "TriggerRegisterUnitInRange",            va: 0x6f1f_a170, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterEnterRegion",            va: 0x6f1f_9390, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterLeaveRegion",            va: 0x6f1f_97a0, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterTrackableHitEvent",      va: 0x6f1f_9ee0, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterTrackableTrackEvent",    va: 0x6f1f_9fa0, domain: EventDomain::ObjectParam },
];

/// 按名查注册族行（缺席=None）。
pub fn registration_native(name: &str) -> Option<&'static RegistrationNative> {
    REGISTRATION_FAMILY.iter().find(|n| n.name == name)
}

/// 枚举实参位（注册链第②步逐参解码 thunk 的产品面定位）：按 NATIVE_TABLE
/// 签名（E1 表 sig 列）内该族枚举型 handle token 的首次出现序号机械定位
/// ——GameEvent=`Hgameevent`@1；PlayerEvent=`Hplayerevent`@2；
/// PlayerUnitEvent=`Hplayerunitevent`@2；UnitEvent/FilterUnitEvent=
/// `Hunitevent`@2；PlayerStateEvent=`Hplayerstate`@2；
/// UnitStateEvent=`Hunitstate`@2。对象参数族（含 TimerEvent/
/// GameStateEvent 两枚固定键族）无枚举实参=None。
pub fn enum_arg_index(native: &RegistrationNative) -> Option<usize> {
    let token = match native.domain {
        EventDomain::GameEvent => "gameevent",
        EventDomain::PlayerEvent => "playerevent",
        EventDomain::PlayerUnitEvent => "playerunitevent",
        EventDomain::UnitEvent => "unitevent",
        EventDomain::PlayerStateEvent => "playerstate",
        EventDomain::UnitStateEvent => "unitstate",
        EventDomain::ObjectParam => return None,
    };
    let sig = crate::jass::native(native.name)?.sig;
    handle_token_index(sig, token)
}

/// 签名内 `H<token>` 形参序号（0 基；`;`/空格跳过、单字母各一参——与
/// `tick_exec::sig_argc` 同文法）。
fn handle_token_index(sig: &str, token: &str) -> Option<usize> {
    let body = &sig[1..sig.find(')')?];
    let b = body.as_bytes();
    let (mut idx, mut i) = (0usize, 0usize);
    while i < b.len() {
        match b[i] {
            b';' | b' ' => i += 1,
            b'H' => {
                let start = i + 1;
                i = start;
                while i < b.len() && b[i].is_ascii_lowercase() {
                    i += 1;
                }
                if &body[start..i] == token {
                    return Some(idx);
                }
                idx += 1;
            }
            b'B' | b'C' | b'I' | b'R' | b'S' | b'V' => {
                i += 1;
                idx += 1;
            }
            _ => i += 1,
        }
    }
    None
}

/// 一条注册记录（注册链五步的产品面产物：键+触发器+序号；区域族=
/// E-0267 §6 增 region/filter 落位——FUN_6f25cbd0 [reg+0x34]/[reg+0x38]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriggerEventRegistration {
    /// 注册序（返回句柄序=Hevent 注册序的产品面）。
    pub seq: u32,
    /// 注册 native 行。
    pub native: &'static RegistrationNative,
    /// 事件键（对象参数族=None=源侧承载）。
    pub key: Option<u32>,
    /// 目标触发器句柄。
    pub trigger: i32,
    /// 区域族 region 句柄（[reg+0x34]；仅 TriggerRegisterEnter/LeaveRegion
    /// 非 None——E-0267 §6）。
    pub region: Option<i32>,
    /// 区域族 filter 句柄（[reg+0x38]；None=未带 filter）。
    pub filter: Option<i32>,
    /// PlayerEvent 族源玩家槽绑定（TriggerRegisterPlayerEvent/StateEvent/
    /// AllianceChange 的 whichPlayer 实参——fire 桶按源玩家过滤，E-0266
    /// RemovePlayer 火面消费）。
    pub player: Option<i32>,
}

/// 注册绑定参数组（区域/玩家族的源对象实参——native 桥侧统一装配）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EventBinds {
    /// 区域句柄（[reg+0x34]；region=0=缺席即返拒）。
    pub region: Option<i32>,
    /// 区域 filter 句柄（[reg+0x38]）。
    pub filter: Option<i32>,
    /// PlayerEvent 族源玩家槽。
    pub player: Option<i32>,
}

/// 注册拒绝（结构化；对应注册链①③步门）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerEventReject {
    /// 未在注册族 21 表（不造面）。
    UnknownNative,
    /// FUN_6f1d1410 型门：句柄空/非触发器对象。
    TriggerNotResolved,
    /// 值域门（第③步）。
    Domain(DomainReject),
    /// 区域族缺席即返（FUN_6f25cbd0 region=0 不注册——E-0267 §6）。
    RegionAbsent,
}

/// 触发器事件注册表（注册侧模型；分发侧=dispatch）。
#[derive(Debug, Default)]
pub struct TriggerEventRegistry {
    registrations: Vec<TriggerEventRegistration>,
}

impl TriggerEventRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// 注册（注册链五步可执行面：①型门→③值域门+键算术→⑤记录）。
    ///
    /// `enum_value`=枚举域族实参（对象参数族=None）；`region`/`filter`=
    /// 区域族实参落位（[reg+0x34]/[reg+0x38]——E-0267 §6；region=0 缺席
    /// 即返拒）；第②④步（解码 thunk/订阅体）=引擎侧源对象挂接，产品面以
    /// 键+句柄记录承载（订阅原语 FUN_6f0437e0=源 vt 槽2，源域未建模；
    /// 区域族=thunk FUN_6f042c80/ca0 挂 region 树——E-0267 勘误二）。
    pub fn register(
        &mut self,
        host: &TriggerHost,
        native_name: &str,
        trigger: i32,
        enum_value: Option<u32>,
        region: Option<i32>,
        filter: Option<i32>,
    ) -> Result<TriggerEventRegistration, TriggerEventReject> {
        self.register_binds(
            host,
            native_name,
            trigger,
            enum_value,
            EventBinds {
                region,
                filter,
                player: None,
            },
        )
    }

    /// 绑定参数组注册（主面；见 [`TriggerEventRegistry::register`]）。
    pub fn register_binds(
        &mut self,
        host: &TriggerHost,
        native_name: &str,
        trigger: i32,
        enum_value: Option<u32>,
        binds: EventBinds,
    ) -> Result<TriggerEventRegistration, TriggerEventReject> {
        let Some(native) = registration_native(native_name) else {
            return Err(TriggerEventReject::UnknownNative);
        };
        // ①型门：句柄须解析为 CTriggerWar3（'lga+' 门的产品面=对象表查询）。
        if !matches!(host.object(trigger), Some(TrigObj::Trigger { .. })) {
            return Err(TriggerEventReject::TriggerNotResolved);
        }
        // 区域族缺席即返（FUN_6f25cbd0 region=0 不注册——E-0267 §6）。
        if let Some(r) = binds.region {
            if r == 0 {
                return Err(TriggerEventReject::RegionAbsent);
            }
        }
        let key = event_key(native, enum_value).map_err(TriggerEventReject::Domain)?;
        let seq = self.registrations.len() as u32 + 1;
        let rec = TriggerEventRegistration {
            seq,
            native,
            key,
            trigger,
            region: binds.region,
            filter: binds.filter,
            player: binds.player,
        };
        self.registrations.push(rec);
        Ok(rec)
    }

    /// 注册记录（保序）。
    pub fn registrations(&self) -> &[TriggerEventRegistration] {
        &self.registrations
    }

    /// 按事件键查注册（分发站入口对账：该键下的目标触发器集）。
    pub fn registered_for(&self, key: u32) -> Vec<i32> {
        self.registrations
            .iter()
            .filter(|r| r.key == Some(key))
            .map(|r| r.trigger)
            .collect()
    }

    /// 区域族 region 绑定门（E-0267 §6/§4：仅注册该 region 的行入桶——
    /// pending 前 [reg+0x34] 绑定门的产品面）。
    pub fn registered_for_region(&self, key: u32, region: i32) -> Vec<&TriggerEventRegistration> {
        self.registrations
            .iter()
            .filter(|r| r.key == Some(key) && r.region == Some(region))
            .collect()
    }

    /// PlayerEvent 族源玩家绑定门（E-0266 消费：DEFEAT/VICTORY fire 桶按
    /// whichPlayer 过滤——引擎 per-player 事件对象域的产品面）。
    pub fn registered_for_player(&self, key: u32, player: i32) -> Vec<&TriggerEventRegistration> {
        self.registrations
            .iter()
            .filter(|r| r.key == Some(key) && r.player == Some(player))
            .collect()
    }
}

/// 分发站可观察面（FUN_6f27b0b0 逐门结果）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchOutcome {
    /// FUN_6f037350 解析失败/型门不过（事件对象 +0xc 源→目标触发器链断）。
    TriggerNotResolved,
    /// `[trig+0x20]!=0` 使能门挡。
    Disabled,
    /// 特例键 0x80274：待决计数递减 clamp≥0，返 1（不清栈不点火）。
    PendingDecrement { remaining: i32 },
    /// 源有效性门挡（`[[源+0xc]+0x28]&[+0x24]==0xffffffff`——读数供给）。
    SourceInvalid,
    /// 点火完成（FUN_6f27c020 全序）。
    Fired(FireReport),
    /// 真评估结构化停（P② boolexpr vt+0x78 求值体未取；计数 ++ 已按引擎序
    /// 先行落账——点火头 ++ 先于评估）。
    EvalBlocked { what: &'static str, anchor: u32 },
}

/// 点火报告（FUN_6f27c020 计数/门/动作环）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FireReport {
    /// [trig+0x58] 求值计数（点火头 ++ 后）。
    pub eval_count_058: u32,
    /// +0x64 单元 kind≠0 门（Real=触发器 `gate_kind_064` 字段；false=不评估
    /// 不执行）。
    pub kind_gate_open: bool,
    /// FUN_6f279170 评估是否执行（kind 门开才走）。
    pub evaluated: bool,
    /// 评估结果（TEST 位；true=过执行门）。
    pub eval_passed: bool,
    /// [trig+0x5c] 执行计数（TEST 过后 ++）。
    pub exec_count_05c: u32,
    /// 动作环推入动作数（FUN_6f279d80(0)→pending）。
    pub actions_queued: usize,
}

/// 点火体评估输入（FUN_6f27c020 的 kind 门+FUN_6f279170 评估供给面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalInput {
    /// 读数供给（宿主/既有测试面）：`gate_kind`=[trig+0x64] 单元算子码读数
    /// （P③ 未决不推导）；`result`=聚合器返回值读数。
    Reading { gate_kind: u8, result: bool },
    /// 真评估（M① 已闭）：gate kind=触发器 `gate_kind_064` 字段；评估=
    /// [`TriggerHost::aggregate`]（FUN_6f278bb0 折算环+FUN_6f279170 七槽表
    /// 真执行；条件在档=P② 结构化停）。
    Real,
}

/// 分发站（FUN_6f27b0b0→FUN_6f27c020 可执行转录）。
///
/// `source_valid`=源有效性门读数（源对象内部域未建模——读数供给）。
/// **无自主触发面**——本函数只被显式调用（源侧 walker=E-0231 增补Q 定谳
/// FUN_6f0370f0；消费接线=`crate::script_runtime::tick_exec`）。
pub fn dispatch(
    host: &mut TriggerHost,
    target_trigger: i32,
    event_key: u32,
    source_valid: bool,
    eval: EvalInput,
) -> DispatchOutcome {
    // 解析+型门（FUN_6f037350→'lga+'）——读面一次绑定。
    let (flag_020, pending_060, eval_count, exec_count, gate_kind_field) =
        match host.trigger_mut(target_trigger) {
            Some(TrigObj::Trigger {
                flag_020,
                pending_060,
                gate_kind_064,
                eval_count_058,
                exec_count_05c,
                ..
            }) => (
                *flag_020,
                *pending_060,
                *eval_count_058,
                *exec_count_05c,
                *gate_kind_064,
            ),
            _ => return DispatchOutcome::TriggerNotResolved,
        };
    // 使能门（[+0x20]==0 放行）。
    if flag_020 != 0 {
        return DispatchOutcome::Disabled;
    }
    // 特例键 0x80274：待决计数递减 clamp≥0，返 1 不点火。
    if event_key == KEY_PENDING_DECREMENT {
        let remaining = (pending_060 - 1).max(0);
        if let Some(TrigObj::Trigger { pending_060, .. }) = host.trigger_mut(target_trigger) {
            *pending_060 = remaining;
        }
        return DispatchOutcome::PendingDecrement { remaining };
    }
    // 源有效性门（读数供给）。
    if !source_valid {
        return DispatchOutcome::SourceInvalid;
    }
    // 上下文栈四压 {2,trig,0}/{4,源,1}/{5,源句柄,1}/{6,键−0x80200}（形状
    // 登记；栈域未建模；槽 5 读回消费=GetExpiredTimer——tick_exec 承载）
    // → 点火体 FUN_6f27c020：**[+0x58]++ 先行**（引擎序：++→kind 门→评估）。
    let new_eval_count = eval_count + 1;
    if let Some(TrigObj::Trigger { eval_count_058, .. }) = host.trigger_mut(target_trigger) {
        *eval_count_058 = new_eval_count;
    }
    let (gate_kind, eval_result) = match eval {
        EvalInput::Reading { gate_kind, result } => (gate_kind, result),
        EvalInput::Real => {
            if gate_kind_field != 0 {
                match host.aggregate(target_trigger, new_eval_count) {
                    Ok(result) => (gate_kind_field, result),
                    Err(e) => {
                        return DispatchOutcome::EvalBlocked {
                            what: e.what,
                            anchor: e.anchor,
                        }
                    }
                }
            } else {
                (gate_kind_field, false)
            }
        }
    };
    let kind_gate_open = gate_kind != 0;
    let (evaluated, eval_passed) = if kind_gate_open {
        // FUN_6f279170 评估；TEST 位=执行门。
        (true, eval_result)
    } else {
        (false, false)
    };
    // 聚合器全支写 [trig+0x74]=result（M①；勘正：原实现仅 TEST 过写——评估
    // 执行即写）。Real 面 aggregate 内已写；Reading 面在此补写。
    if evaluated {
        if matches!(eval, EvalInput::Reading { .. }) {
            if let Some(TrigObj::Trigger {
                last_result_074, ..
            }) = host.trigger_mut(target_trigger)
            {
                *last_result_074 = i32::from(eval_result);
            }
        }
    }
    let mut new_exec_count = exec_count;
    let mut actions_queued = 0;
    if evaluated && eval_passed {
        new_exec_count += 1;
        if let Some(TrigObj::Trigger { exec_count_05c, .. }) = host.trigger_mut(target_trigger) {
            *exec_count_05c = new_exec_count;
        }
        // 动作环 FUN_6f279d80(0)——与 TriggerExecute 同环（pending 推入）。
        actions_queued = host.push_actions_for_fire(target_trigger);
    }
    DispatchOutcome::Fired(FireReport {
        eval_count_058: new_eval_count,
        kind_gate_open,
        evaluated,
        eval_passed,
        exec_count_05c: new_exec_count,
        actions_queued,
    })
}

// ===== 死亡链执行序模型（E-0247 消费刀 2026-11-17；档=
// `docs/evidence/e0247.md`+crossnotify 增补）=====

/// 死亡处理器 `FUN_6f656da0` 全序七步（E-0247 事实面：停单→剥离→赏金→
/// SetLife→尸体→旗标→发射——**模型面**：逐步语义/域依赖按档注记，非
/// 可执行转录〔赏金=单位赏金哈希表 FUN_6f662900+整数 GameState 写；尸体/
/// 旗标=运行期域未建模〕）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeathChainStep {
    /// 停单（当前命令终止）。
    HaltOrders,
    /// 剥离（buff/光环摘除——光环监视族 FUN_6f4e4420/FUN_6f4ecf80 三连挂/摘）。
    StripBuffs,
    /// 赏金（FUN_6f662900 单位赏金哈希表读+FUN_6f039860 当前值读→
    /// FUN_6f039900 差值写=整数 GameState 消费互证；**零 id*0x10 算术**=
    /// 通用 stat 写路径非 native 格选址器）。
    Bounty,
    /// SetLife(0.0/上限)（vt+0x128 落血槽=E-0240 同域）。
    SetLifeZero,
    /// 尸体（corpse 域——运行期未建模）。
    Corpse,
    /// 旗标（[+0x5c]|=0x100 死亡位∪|=0x20）。
    DeathFlag,
    /// 0x80235 发射（FUN_6f65d6e0 ECX=单位自桶+FUN_6f67b560
    /// [evt+0x2c/0x30]=击杀源玩家对）。
    EmitUnitDeath,
}

/// 全序（引擎序=枚举序）。
pub const DEATH_CHAIN_STEPS: [DeathChainStep; 7] = [
    DeathChainStep::HaltOrders,
    DeathChainStep::StripBuffs,
    DeathChainStep::Bounty,
    DeathChainStep::SetLifeZero,
    DeathChainStep::Corpse,
    DeathChainStep::DeathFlag,
    DeathChainStep::EmitUnitDeath,
];

/// KillUnit 轻路径（FUN_6f652940：SetLife(0.0)+FUN_6f633650 素事件族
/// {CEvent{0x80259}+CEvent{0xd01a0}}，**无全处理器七步**）。
pub const FN_KILLUNIT_LIGHT: u32 = 0x6f65_2940;

/// 死亡发射键集（E-0247 发射链：单位死亡=**0x80214 全域带→0x80235 单位
/// 自桶**两键〔FUN_6f65e170(this=垂死单位,param_1=击杀源)→FUN_6f242e80
/// →FUN_6f65d6e0〕+widget 面 0x80259〔素 CEvent 经 FUN_6f633650→dedw
/// notify FUN_6f25e6d0→sub 桶→trigger〕——单位=widget 子类双面并发）。
pub fn death_emission_keys(unit_face: bool) -> &'static [u32] {
    if unit_face {
        &[KEY_PLAYER_UNIT_DEATH, KEY_UNIT_DEATH, KEY_WIDGET_DEATH]
    } else {
        &[KEY_WIDGET_DEATH]
    }
}

/// 死亡判定门（crossnotify＋增补三 K-1 勘误：生命进入 **0.4f±0.005f** 容差带
/// （DAT_6fb593e0 带下沿 + `[0x6fbc5fd8]` 半宽，判据体
/// FloatListener_EntersBand@0x6f10e8c0 `dir=0`）→守卫再检体 FUN_6f470310
/// （1..4 轮观察者链 FUN_6f044150 vt+0x274 族 id/vt+0x278 谓词匹配=
/// **阻死效应存在则阻断**）→0 支才入 FUN_6f671540→[+0x5c]|=0x100∪
/// |=0x20→死亡全序）。
///
/// 产品=纯判定（阻死观察者=`resist` 显式输入——运行期 buff 链宿主域；
/// `armed`＝带内滞回位，消费侧前提「旧值 > 上沿」——写方未证，E-0247 未决⑦）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DeathGate {
    /// 未触发带进入判据（旧值带外且新值 > 0.405f，或带内滞回未 armed）——无死亡面。
    AboveEarlyWarn,
    /// 触发判据但阻死观察者命中（守卫再检体≥1 支）——阻断，生命保持。
    BlockedByWatcher,
    /// 触发判据且零阻死→死亡全序（0x100|0x20 位置位+七步）。
    Died,
}

/// 带下沿（DAT_6fb593e0=0.4f 位型 `0x3ECC_CCCD` 钉值）。
pub const DEATH_EARLY_WARN_LIMIT: f32 = f32::from_bits(0x3ECC_CCCD);

/// 容差带半宽（`[0x6fbc5fd8]`=0.005f 位型 `0x3BA3_D70A` 钉值）。
pub const DEATH_EARLY_WARN_EPS: f32 = f32::from_bits(0x3BA3_D70A);

/// 带上沿（0.405f 位型 `0x3ECF_5C29`）。
pub const DEATH_EARLY_WARN_UPPER: f32 = f32::from_bits(0x3ECF_5C29);

/// 带进入判据（纯函数；`direction=0` 支）。
pub fn death_band_fire(life_before: f32, life_after: f32, armed: bool) -> bool {
    let near = |x: f32| (x - DEATH_EARLY_WARN_LIMIT).abs() < DEATH_EARLY_WARN_EPS;
    let upper_ok = if near(life_before) {
        armed
    } else {
        life_before > DEATH_EARLY_WARN_LIMIT
    };
    upper_ok && (near(life_after) || life_after < DEATH_EARLY_WARN_LIMIT)
}

/// 死亡判定门（纯函数）。
pub fn death_gate(
    life_before: f32,
    life_after: f32,
    armed: bool,
    resist_watcher: bool,
) -> DeathGate {
    if !death_band_fire(life_before, life_after, armed) {
        DeathGate::AboveEarlyWarn
    } else if resist_watcher {
        DeathGate::BlockedByWatcher
    } else {
        DeathGate::Died
    }
}
