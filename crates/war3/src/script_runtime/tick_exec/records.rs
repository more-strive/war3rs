//! 句柄域、对象记录及地图和呈现状态。

use std::collections::BTreeMap;

use crate::script_runtime::stream_vm::VmError;
use crate::world_runtime::misc_ui_flow::flow_save::VersionSupportedSlotGates;

/// Timer 对象句柄基（产品面区分：0x1000 起为触发器域句柄——引擎句柄=
/// 对象指针位型，产品=不透明身份分域）。
pub const TIMER_HANDLE_BASE: i32 = 0x4000_0000;

/// 事件句柄基（注册链第⑤步 `FUN_6f2651d0` Hevent 注册的产品面身份）：
/// 值=`基+注册序`（注册序=registry 记录 seq——HandleId 语义下仅需不透明
/// 唯一）。
pub const HEVENT_HANDLE_BASE: i32 = 0x5000_0000;

/// group 句柄基（CreateGroup 产品面身份——引擎=池对象〔FUN_6f1012b0(1)
/// →+0x54〕+`FUN_6f2651d0(obj,0)` 注册〔E-0211 增补U 体读〕；产品=不透明
/// 唯一身份，与 timer/hevent 分域；组操作族未实现=结构化拒）。
pub const GROUP_HANDLE_BASE: i32 = 0x6000_0000;

/// 组对象产品面（E-0269 §5 消费）：CreateGroup 产物=句柄+成员集；枚举
/// native（GroupEnumUnitsInRange 族）重建成员（引擎=组代理掩码重建）；
/// ForGroup 消费快照（FUN_6f275d90 成员链→动态数组+引用计数对）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupRecord {
    /// 成员单位句柄（枚举收集序；产品=世界单位集线性扫描序——引擎
    /// CProximityMap 空间序=E-0269 未决② 深体沿留，集合语义一致面）。
    pub members: Vec<i32>,
    /// E-0292 勘误对齐（w36 R16）：vt+0x5c=延迟关系解除请求登记槽——
    /// DestroyGroup=置一次性旗标（幂等静默），不立即除名容器（引擎真
    /// 回收=请求泵沿留未决①；已请求组后续枚举/ForGroup 仍命中=泵未跑
    /// 行为）。
    pub destroy_requested: bool,
}

/// ForGroup 待驱动计划（E-0269 §5 消费）：native 层登记（引擎=同步逐
/// 成员跳板 FUN_6f2123d0；产品=宿主 [`super::TickExecDomain::drive_forgroup`]
/// 显式排空——TimerStart handlerFunc 泵驱动同形先例）。
#[derive(Debug, Clone, PartialEq)]
pub struct ForgroupPlan {
    pub group: i32,
    /// 回调进入字（C 型 code 实参——FUN_6f269690 解析产物=0x0f 函数
    /// 引用槽值直用）。
    pub entry: u32,
    /// 成员快照（枚举时点事实；驱动时逐成员 AGILE 活性复检）。
    pub snapshot: Vec<i32>,
}

/// ForForce 调用输入（E-0211 Z-2 §4 F5、E-0269 补记九）。
/// VM 在场时同步走查，无 VM 时供宿主显式驱动。成员位在各次回调前活读。
#[derive(Debug, Clone, PartialEq)]
pub struct ForforcePlan {
    pub force: i32,
    pub entry: u32,
}

impl ForforcePlan {
    pub(super) fn contains_slot(&self, core: &super::TickExecCore, slot: i32) -> bool {
        core.forces
            .get(&self.force)
            .is_some_and(|force| force.mask & (1 << slot) != 0)
    }
}

/// 一次 ForGroup 成员回调执行记录。
#[derive(Debug, Clone, PartialEq)]
pub struct ForgroupMemberRun {
    pub group: i32,
    pub entry: u32,
    pub member: i32,
    pub outcome: Result<crate::script_runtime::stream_vm::VmExit, VmError>,
}

/// sound 句柄基（E-0211 增补X：CreateMIDISound 0x6f1de400/
/// CreateSoundFromLabel 0x6f1de980——会话域→声音系统派发→工厂
/// （FUN_6f21a980/6f21a720=E-0129 Miles 运行期域不建模）→`FUN_6f2651d0`
/// 句柄注册〔同幂等原语〕；产品=不透明唯一身份，与 timer/hevent/group
/// 分域）。
pub const SOUND_HANDLE_BASE: i32 = 0x7000_0000;

/// unit 句柄基（E-0211 增补Y：CreateUnit 0x6f1deef0——玩家解析
/// 〔FUN_6f1d03d0〕→单位工厂 FUN_6f630f20→`FUN_6f2651d0(uVar2,0)` 句柄
/// 注册；setter 族解析器=`FUN_6f1d1550`。产品=不透明唯一身份新分域；
/// 世界实体域=另立面〔E-0229/E-0231〕不混同）。
pub const UNIT_HANDLE_BASE: i32 = 0x8000_0000_u32 as i32;

/// location 句柄基（E-0253 事实面E：Location 0x6f1f0c10——AGILE 借出链→
/// `[obj+0x24]=x、[obj+0x28]=y` 直写→`FUN_6f2651d0(obj,1)` 句柄注册
/// **借出形第二实参=1**；解析器=FUN_6f1d0010。产品=不透明唯一身份新分域）。
pub const LOCATION_HANDLE_BASE: i32 = 0xC000_0000_u32 as i32;

/// timerdialog 句柄基（E-0253 事实面E：CreateTimerDialog 0x6f1deb90——timer
/// 解析器 FUN_6f1d0dd0→AGILE 借出→FUN_6f21a770 绑定→句柄注册→借出归还；
/// 产品=不透明唯一身份新分域。深体=timerdialog UI 域沿留）。
pub const TIMERDIALOG_HANDLE_BASE: i32 = 0xD000_0000_u32 as i32;

/// dialog 句柄基（E-0278 面①：DialogCreate 0x6f1dfa60——安全帧→
/// `FUN_6f0219f0()[+0x70]` 分配上下文→工厂 `FUN_6f1012b0(1)[+0x54]`→
/// **vt+0x1c ctor 虚调**→`[obj+4]` 引用计数+1→**vt+0x78 第二虚调**→
/// `FUN_6f1c3200+FUN_6f2651d0(obj,0)` 句柄注册——对象工厂+句柄借出形
/// （Location/TimerDialog 同制）；产品=不透明唯一身份新分域）。
pub const DIALOG_HANDLE_BASE: i32 = 0xE000_0000_u32 as i32;

/// dialog 按钮句柄基（E-0278 面①：DialogAddButton 0x6f1df9a0/
/// DialogAddQuitButton 0x6f1df9f0→按钮创建核 FUN_6f209cc0（FUN_6f21a300
/// 装配+FUN_6f220700 按钮对象取出）+句柄注册——**quit 旗=第三参 1/计分
/// 旗=第四参（AddQuitButton 形）**；产品=不透明唯一身份新分域）。
pub const DIALOG_BUTTON_HANDLE_BASE: i32 = 0xE100_0000_u32 as i32;

/// 单位对象记录面（E-0211 增补Y——工厂+四 setter 全记录承载；世界模拟
/// 域=Pending/Unsupported 红线不越）。
///
/// **E-0253 消费刀世界成型升级**：记录面=世界单位集承载（产品世界单位=
/// 本表非 removed 行；E-0250 位置提供者 +0x70/+0x74=现行 x/y、E-0253
/// 类型 id +0x30/owner vt+0xec 读侧全消费）。**落世界边已接线（2026-11-17
/// W2 线D=U-B6）**：每 CreateUnit 产物同步登记第三源实体
/// （[`crate::world_entities::EntitySource::ScriptUnit`]，账本=[`super::TickExecCore::world_store`]；句柄→实体锚=[`super::TickExecCore::unit_entity`]）；活性集=
/// 本表 removed 旗口径（引擎移除写方⑨沿留）。objdb 有效定义快照未集成=
/// 沿留（U-D1——模板=零字段共享）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct UnitRecord {
    /// CreateUnit 实参（owner=玩家槽；unit_id=fourCC 位型；x/y/face）。
    pub owner: i32,
    pub unit_id: i32,
    pub x: f32,
    pub y: f32,
    pub face: f32,
    /// SetUnitAcquireRange 0x6f1f7210（FUN_6f1d1550 解析→FUN_6f67a770）。
    pub acquire_range: Option<f32>,
    /// SetUnitState 0x6f1f7a80（**param<4 门**〔unitstate 枚举域〕→
    /// FUN_6f67c2b0(state,value)）；键=state 枚举值。
    pub states: BTreeMap<i32, f32>,
    /// SetResourceAmount 0x6f1f65e0（单位解析+会话 tag 门+FUN_6f66e8f0
    /// 类型门→FUN_6f67bc50）；E-0253 定谳=能力记录 **+0x6c dword**（
    /// FUN_6f46f440 GetOrAdd 同原语；**Harvest 族限定**——E-0256 勘误候选①
    /// ：BaseBuild 族 +0x6c=进度浮点域，异类同偏移），GetResourceAmount
    /// 同格读侧对偶。
    pub resource_amount: Option<i32>,
    /// IssueImmediateOrder 0x6f1e9080（FUN_6f1f1900 串→单查 miss 返 0→
    /// FUN_6f1e90a0=ById 尾）——产品记录 {串 id, 返值}；订单表域=E-0210
    /// 边界（查表 miss 面未建模 Y-③，恒 true 注记）。
    pub immediate_orders: Vec<(i32, bool)>,
    /// Constructed point orders accepted by Unit_SubmitOrder (E-0310 事实五).
    pub point_orders: Vec<crate::world_runtime::spell::issue_core::CtorArgs>,
    /// IssueTargetOrder 0x6f1e96a0（E-0278 面⑦：串查同上→FUN_6f1e96c0=
    /// unit+widget 双门→vt+0x64 位上下文虚调→FUN_6f1e9710 下发核〔CGameUI
    /// 门+FUN_6f399290 旗分流+FUN_6f680830/6f680620 入队+FUN_6f67e640/
    /// 6f662bf0 发射对〕）——产品记录 {串 id, 目标 widget 句柄, 返值}；
    /// 下发核深体=E-0210/E-0250 域沿留（同 Y-③ 恒 true 注记）。
    pub target_orders: Vec<(i32, i32, bool)>,
    /// RemoveUnit 0x6f1f2f80（E-0253：vt+0x84 槽+FUN_6f676f60(1,1)——
    /// **移除域写方⑨沿留**=记录形：标记移除；读侧语义未逐=沿留注记，
    /// 世界单位集口径=本旗 false 行）。
    pub removed: bool,
    /// 单位类型旗标域（IsUnitType 0x6f1e8cc0 case3/4：[unit+0x1fc]&2/&0xd
    /// ——E-0269 增补段 asm；缺省 0=全位清〔非建筑等〕，写方=objdb 有效
    /// 定义集成〔U-D1 沿留〕+运行期族）。
    pub type_flags_1fc: u32,
    /// [+0x158]/[+0x15c] 域（IsUnitType case 0x19/0x1a 的 >0 判）。
    pub field_158: i32,
    pub field_15c: i32,
    /// [unit+0x5c] 旗标域（E-0269f：IsUnitType case2 STRUCTURE=bit16、
    /// case0 HERO 排除位=bit30——job e0269f 体级）。E-0264：单位创建从
    /// 有效对象类型的 `isbldg` 置 bit16。
    pub flags_5c: u32,
    /// `byte[unit+0x20]` 首字段旗标域（E-0328 §2.1 读方＋E-0278 R529 定谳③
    /// 写方）：bit1=可选旗——`SelectUnit` 加选门读位〔e0328 §2.1；R529 定谳③
    /// 机器复钉 `test byte ptr [esi+0x20],2` @0x6f1f3d6e〕；写方＝
    /// `SetSelectable` `FUN_6f67a8c0`（CUnit vt slot40 直写 [esi+0x20] bit1·
    /// E8/E9=0 纯虚槽·R529 定谳③既档）；bit0=IsUnitHidden〔E-0264/E-0259
    /// 既档读方，写方沿留〕。**创建期供给**＝产品显式缺省（`create_unit_world`；
    /// R525 落码·R529 定谳④勘正后重述＝引擎创建链尾站 `FUN_6f6608c0(unit,1)`
    /// 走订单记录链为 no-op 零写站、引擎创建链不置可选旗；真供给＝R529 沿留⑤
    /// 未取证，供给源换装归其取证窗）。注意 `FUN_6f6608c0` 写站
    /// `or [esi+0x20],2` @0x6f6608ee 基址＝订单记录（CAbility 族实例·R529
    /// 定谳①②c），与本字段无机器 join（见 [`UnitRecord::ability_flags_20`]）。
    /// 旧承载 `class_bits_248 & 2`＝非同域站位（+0x248 分类位域）——本字段
    /// 承接后 `class_bits_248` 回归纯分类域。
    pub flags_20: u32,
    /// [unit+0x248] 分类位掩码（E-0269f：IsUnitType 分类组 case
    /// 9/10/14..20=表 0x6f966448 映射位测——9 项 dump 在档；缺省 0）。
    pub class_bits_248: u32,
    /// 能力记录域（键=abilityId fourCC）：UnitAddAbility 0x6f1fa510
    /// （FUN_6f46f440 查重——**已有→false 不重复施加门**；miss→添加链→
    /// 记录创建≠0）与 UnitMakeAbilityPermanent 0x6f1fafa0（miss→0；
    /// 命中 `[rec+0x38] += permanent?1:-1`——E-0253 permanent 引用计数）
    /// 的产品承载；值=permanent 计数（AddAbility 恒 0）。
    pub abilities: BTreeMap<i32, i32>,
    /// 英雄状态容器（E-0308 H1：`is_hero_unit_id(unit_id)` 为真时创建）。
    pub hero: Option<crate::world_runtime::hero::HeroState>,
    /// 英雄已学技能等级表（键=fourCC，值=1-based 等级，E-0308 H4）。
    pub hero_learned_abilities: BTreeMap<u32, u32>,
    /// 物品栏能力（E-0309 I2：`[CUnit+0x1f8]`＝'AInv' 快表槽的产品面；`None`＝
    /// 无库存——写方=objdb 集成沿留 U-D1，宿主/测试显式挂接）。
    pub inventory: Option<crate::world_runtime::item::inventory::AbilityInventory>,
    /// 能力订单记录旗域 `[订单记录+0x20]`（E-0278 R529 定谳①承载域定谳＝
    /// 勘正笔）：写站 `or dword ptr [esi+0x20],2` @0x6f6608ee（字节
    /// `83 4e 20 02`）／flag=0 支 `and ~2` @0x6f660936，基址 esi＝
    /// `FUN_6f044150` 返回＝[脚本体+0x54]＝订单记录＝CAbility 族实例
    /// （RTTI `.?AVCAbilityMove@@`＝e0250 事实J join）；链关＝条目掩码对
    /// `[脚本体+0x1dc]&[+0x1e0]`、条目自身 {+0x24,+0x28} 兼下一句柄对；
    /// vt+0xc8/c4 通知＝沿留；bit1 语义名＝沿留未定名（bit3 已档 e0250
    /// 事实A）。产品键控表（键=abilityId fourCC）＝条目域方向正确的产品
    /// 简化承载（引擎真值=逐订单记录实例字段）；旧「选区掩码走查」命名源
    /// ＝selection 误读链（R529 定谳②勘正·非单位可选旗域，与
    /// [`UnitRecord::flags_20`] 无机器 join）。缺省无行=0；`[订单记录+0x3c]`
    /// 门＝深体域沿留（缺省 0=门通过）。
    pub ability_flags_20: BTreeMap<i32, u32>,
    /// `CreateBlightedGoldmine`（FUN_6f1dd900，e0253 §3 消费注记四 C-GM-7/8）同次
    /// 创建的两体配对——仅闹鬼金矿 `'ugol'` 行有值：值＝隐藏的中立被动基座
    /// `'ngol'` 单位键（站 0x6f1dd93d 先建基座、0x6f1dd965 后建闹鬼矿；基座不
    /// 注册 JASS 句柄）。引擎挂接＝闹鬼矿查能力键 FUN_6f4b88a0(0,0,1,1) 得记录
    /// ≠0 才 FUN_6f4c7090(rec, 基座)——键 fourCC（E-0278 未决④）与三体未逐，
    /// **挂接成立与否未证**；本字段只登记配对事实，不代表能力记录已建。
    pub haunted_mine_base: Option<i32>,
}

/// 声音对象记录面（E-0211 增补X——创建侧两工厂+运行侧三派发全为记录
/// 承载；Miles 播放链=E-0129 域不建模）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SoundRecord {
    /// 工厂二态（FUN_6f21a980=MIDI/FUN_6f21a720=Label）。
    pub midi: bool,
    /// label 串 id（FUN_6f0516f0 RCString→cstr 消费链——产品存实参 id）。
    pub label_id: i32,
    /// fadeIn/fadeOut（MIDI 双参/Label 后二参同位）。
    pub fade_in: i32,
    pub fade_out: i32,
    /// Label 工厂三旗（SBBBII 中三 B）。
    pub looping: bool,
    pub is_3d: bool,
    pub stop_when_done: bool,
    /// StartSound 0x6f1f8180（FUN_6f1d0b50 解析成功→FUN_6f30ee60 门→
    /// FUN_6f222a00 派发）——记录面。
    pub started: bool,
    /// StopSound 0x6f1f8200（解析成功→FUN_6f22c100(fadeout, kill)）。
    pub stop_fadeout: bool,
    pub stop_kill: bool,
    /// KillSoundWhenDone 0x6f1efcb0（解析→FUN_6f21d3d0）。
    pub kill_when_done: bool,
}

// ===== E-0245 InitBlizzard 四族容器域（联盟/槽状态/Rect/Force+Filter）=====

/// force 句柄基（E-0245 事实面D：CreateForce 0x6f1ddfa0——AGILE 实例借出链
/// （E-0239 同链第五次互证）→`FUN_6f2651d0(实例,0)` 句柄注册〔幂等原语〕；
/// 产品=不透明唯一身份新分域，与 timer/hevent/group/sound/unit 分域）。
pub const FORCE_HANDLE_BASE: i32 = 0x9000_0000_u32 as i32;

/// filterfunc 句柄基（E-0245 事实面F：Filter 0x6f1e0720——code-id 哈希缓存
/// 命中同 wrapper 节点〔[ctx+0x210] 表=E-0211S Condition 叶缓存第二次互证〕
/// +每次调用新借出实例交换〔vt+0x7c 装码〕→`FUN_6f2651d0(实例,0)` 注册
/// ——**每次 Filter() 调用产新句柄**（新实例=新对象）；产品分域同上）。
pub const FILTER_HANDLE_BASE: i32 = 0xA000_0000_u32 as i32;

/// rect 句柄基（E-0245 事实面C：Rect 0x6f1ef590——借出链取 rect 实例+min/max
/// 折叠+`FUN_6f2651d0(实例,0)` 注册；产品分域同上）。
pub const RECT_HANDLE_BASE: i32 = 0xB000_0000_u32 as i32;

/// force 容器记录面（E-0245 事实面D：成员承载=force 联盟域代理 **+0x78 位掩码**
/// 〔bit=玩家槽〕——FUN_6f209e10 置位/`FUN_6f227050` 清位/`FUN_6f21cd80` 位测
/// 三体同掩码；枚举=清零重建〔`FUN_6f211290`〕门=[player+0x270]≠0）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ForceRecord {
    /// 成员位掩码（16 槽域——bit=玩家槽）。
    pub mask: u32,
    /// 当前过滤器域〔代理+0x38〕（ForceEnumPlayers 非空 filter 装入——
    /// 求值 vt+0x78=界外依赖，产品=记录承载）。
    pub filter: Option<i32>,
    /// E-0292 勘误对齐（2026-12-07 R137）：DestroyForce=延迟关系解除请求登记
    /// （同 vt+0x5c 槽族），不立即除名容器。
    pub destroy_requested: bool,
}

/// 事件载荷 `CAgentPtr` 对（E-0328 增补二 Q1：`[evtData+0x2c/+0x30]` 单位级
/// 交互方、`[evtData+0x38/+0x3c]` 玩家级交互方——匹配臂 `0x6f668640` /
/// `0x6f248390` 读两 dword 后的判空与解析）。
///
/// 判空口径＝引擎 `(lo & hi) == -1`（`(-1,-1)` 哨兵；与
/// [`super::QueueTimerSlot::is_valid`] 同形）。产品以句柄承载 `lo`（对象身份），
/// `hi` 为伴字（引擎=引用计数/序别域，取值未逐字节——只在哨兵判式与
/// 「非空对必解析」两点上被消费）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AgentPtrPair {
    /// 低字（`[evt+0x2c]`／`[evt+0x38]`）。
    pub lo: i32,
    /// 伴字（`[evt+0x30]`／`[evt+0x3c]`）。
    pub hi: i32,
}

impl AgentPtrPair {
    /// 显式给定两字。
    pub const fn new(lo: i32, hi: i32) -> Self {
        Self { lo, hi }
    }

    /// 单身份对（两字同值——宿主/发射端显式填充形；`-1` 即哨兵）。
    pub const fn self_pair(handle: i32) -> Self {
        Self {
            lo: handle,
            hi: handle,
        }
    }

    /// 引擎判空：两字按位与全 1（`(-1,-1)`）。
    pub const fn is_null(self) -> bool {
        (self.lo & self.hi) == -1
    }
}

/// filterfunc 包装记录面（E-0245 事实面F：code-id 哈希缓存节点
/// node{+0 code_id, node[6] 当前实例}——同 code_id 重复调用命中同节点）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct FilterFuncRecord {
    /// JASS 函数进入字（code-id——vt+0x7c 装码实参）。
    pub code_id: i32,
    /// 缓存节点序（同 code_id 重复调用复用——引擎=node 复用+实例交换）。
    pub node_seq: u32,
}

/// rect 容器记录面（E-0245 事实面C：对象布局定谳 {+0x24 minY, +0x28 minX,
/// +0x2c maxY, +0x30 maxX} f32×4——构造体+四读侧对合；四输入先 min/max
/// 双对折叠再直写）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct RectRecord {
    pub min_y: f32,
    pub min_x: f32,
    pub max_y: f32,
    pub max_x: f32,
    /// E-0292 勘误对齐（2026-12-07 R137）：RemoveRect=延迟关系解除请求登记
    /// （同 vt+0x5c 槽族），不立即除名容器；几何更新站（SetRect/
    /// MoveRectTo 族整记录替换）须保留已有旗标。
    pub destroy_requested: bool,
}

/// location 容器记录面（E-0253 事实面E：Location 0x6f1f0c10——AGILE 借出
/// 实例 `{+0x24 x, +0x28 y}` f32×2 直写+句柄注册（借出形第二实参=1）；四
/// 读侧 GetLocationX/Y 0x6f1e3240/60 同偏移对偶，GetUnitLoc/GetStartLocation
/// Loc 复用同构）。解析失败四读恒返 0.0f（E-0253 §5 读侧定值）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct LocationRecord {
    pub x: f32,
    pub y: f32,
    /// E-0292 勘误对齐（w36 R16）：RemoveLocation=延迟关系解除请求登记
    /// （同 vt+0x5c 槽族），不立即除名容器。
    pub destroy_requested: bool,
}

/// timerdialog 容器记录面（E-0253 事实面E：CreateTimerDialog 0x6f1deb90
/// timer 门→绑定 FUN_6f21a770→句柄注册；**null timer 收纳**=BJ 用法面
/// 〔MeleeInitVictoryDefeat `CreateTimerDialog(null)`——无 timer 对话框；
/// E-0251 M1 AGILE 门 null 静默零崩溃注记〕；TimerDialogSetTitle 0x6f1f8ec0
/// 串域解析→FUN_6f3b44c0 UI 写方沿留=记录承载）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct TimerDialogRecord {
    /// 绑定 timer 句柄（None=null timer 用法面）。
    pub timer: Option<i32>,
    /// 标题串 id（Set 实参原样；None=未设置/null 串）。
    pub title_id: Option<i32>,
    /// 显示旗（E-0278 面⑤：TimerDialogDisplay 0x6f1f8de0——解析器
    /// FUN_6f1d0c90→显示核 FUN_6f22bea0：绑定 timer `FUN_6f214810()`≠0
    /// 门→`[ECX+0x34]=flag`+显/隐对 FUN_6f34d020/6f3553e0；**timer 未绑=
    /// 门不写**；UI 链沿留=记录承载）。
    pub displayed: Option<bool>,
    /// 剩余时间（E-0278 面⑤：TimerDialogSetRealTimeRemaining 0x6f1f8e00
    /// ——解析门+绑定 timer 门→FUN_6f3b2d90 核：>0.0→`[+0x198]=1,
    /// [+0x19c]=值`；≤0.0→双清零。None=未置或清零面）。
    pub real_time_remaining: Option<f32>,
}

/// JASS dialog 记录面（E-0278 面①：DialogCreate 工厂 vt+0x1c ctor+句柄
/// 注册；DialogSetMessage 0x6f1dfbe0→FUN_6f22b910(dialog,串)＝
/// `FUN_6f2147e0()`≠0 门→FUN_6f3b1c30 UI 文本框写；DialogDisplay
/// 0x6f1dfb70＝**本地玩家门**〔`FUN_6f1c3330(*(u16*)(DAT_6fbe4238+0x28))`
/// 本地槽句柄≠解析句柄即静默〕+FUN_6f30e9a0()==0 门→显示核 FUN_6f22be40
/// ——UI 链〔FUN_6f357250 显示帧/销毁 thunk〕=glue 域沿留，产品=记录承载）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct DialogRecord {
    /// 消息串 id（SetMessage 实参原样；None=未设置）。
    pub message_id: Option<i32>,
    /// 按钮（添加序——AddButton/AddQuitButton 逐条 push）。
    pub buttons: Vec<DialogButtonRecord>,
    /// 显示旗（DialogDisplay 实参——本地玩家门后记录面；UI 链沿留）。
    pub displayed: Option<bool>,
}

/// dialog 按钮记录（E-0278 面①：AddButton=热键 param_3；AddQuitButton=
/// 热键 param_4+quit 旗（核第三参 1）+计分旗（核第四参=param_2））。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct DialogButtonRecord {
    /// 热键 int 实参。
    pub hotkey: i32,
    /// quit 按钮旗（AddQuitButton 恒 true）。
    pub quit: bool,
    /// 计分旗（AddQuitButton param_2；AddButton=None）。
    pub score_flag: Option<bool>,
}
/// 玩家科技树记录（E-0278 增补二 R10：CTechTree 域模型——per-fourCC
/// TTechTreeReg + 聚合计数器）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct TechTreeRecord {
    /// per-fourCC 登记（reg{+0x1c 活跃,+0x20 队列,+0x24 异态,+0x28 总数,
    /// +0x30 族旗 bit4 结构/bit8 第二}——FUN_6f211a10/21d400/20b240 域）。
    pub regs: BTreeMap<i32, TechTreeReg>,
    /// +0x54 在建结构数（bit4 族队列态——FUN_6f20b240/211a10 转换写）。
    pub queued_structures: i32,
    /// +0x58 完成结构数（bit4 族完成态）。
    pub done_structures: i32,
    /// +0x5c 第二族在建（bit8）。
    pub queued_second: i32,
    /// +0x60 第二族完成（bit8）。
    pub done_second: i32,
}

/// 单类型登记行（TTechTreeReg 形状）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TechTreeReg {
    /// +0x30 族旗（bit4=结构/bit8=第二族——GetOrAdd 分类门产物）。
    pub flags: u32,
    /// +0x1c 活跃数（211a10 param_2==0 转换 ++）。
    pub active_1c: i32,
    /// +0x20 队列数（211a10/20b240 -- 域）。
    pub queued_20: i32,
    /// +0x24 异态数。
    pub other_24: i32,
    /// +0x28 总数（211a10 ++/21d400 --）。
    pub total_28: i32,
}

impl TechTreeRecord {
    /// FUN_6f211a10（增/状态转换）：reg.total++；complete=true→
    /// [queued_20]--·[active_1c]++ 且 bit4→agg 54--·58++ / bit8→5c--·60++；
    /// false→[other_24]--（异态回收域）。聚合按 reg 族旗分族（FUN_6f211a10
    /// 对 +0x54/58 与 +0x5c/60 的 if/else 非互斥对偶——两族各自独立门，
    /// 此处按同形转录）。
    pub fn add_unit(&mut self, fourcc: i32, complete: bool) {
        let reg = self.regs.entry(fourcc).or_default();
        reg.total_28 += 1;
        let bit4 = reg.flags & 4 != 0;
        let bit8 = reg.flags & 8 != 0;
        if complete {
            reg.queued_20 -= 1;
            reg.active_1c += 1;
            if bit4 {
                self.queued_structures -= 1;
                self.done_structures += 1;
            }
            if bit8 {
                self.queued_second -= 1;
                self.done_second += 1;
            }
        } else {
            reg.other_24 -= 1;
        }
    }

    /// FUN_6f21d400（删）：reg.total--；bit4→58--/bit8→60--。
    pub fn remove_unit(&mut self, fourcc: i32) {
        let Some(reg) = self.regs.get_mut(&fourcc) else {
            return;
        };
        reg.total_28 -= 1;
        let bit4 = reg.flags & 4 != 0;
        let bit8 = reg.flags & 8 != 0;
        if bit4 {
            self.done_structures -= 1;
        }
        if bit8 {
            self.done_second -= 1;
        }
    }
}

/// 限时文本记录面（E-0278 面②：DisplayTimedTextFromPlayer 0x6f1dfd90＝
/// player 门→**玩家名前缀格式化**〔`FUN_6f24a890(1)+Ordinal_578(buf,0x400,
/// 串,1)`〕→`FUN_6f34f3a0(x,y,text,dur,-1)+FUN_6f357640` **HUD 控制台写对**
/// ；DisplayTimedTextToPlayer 0x6f1dfe70＝player 门+**本地玩家门**
/// FUN_6f249300（本地槽==player 槽比对）→同写对（无前缀）。写对深体=
/// HUD 域沿留，产品=记录承载；JASS real 按址传实参位=x/y/duration）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct TimedTextRecord {
    /// 投递玩家槽（解析成功面；ToPlayer=本地命中面）。
    pub player_slot: i32,
    /// 位置/时长实参。
    pub x: f32,
    pub y: f32,
    pub duration: f32,
    /// 文本串 id。
    pub text_id: i32,
    /// 玩家名前缀（FromPlayer=true；ToPlayer=false）。
    pub prefix_player_name: bool,
}

// ===== config/main 体面状态域（E-0211 增补V） =====

/// player 句柄基（Player native 产品面身份——引擎=host+0x58 槽表读+FUN_6f2651d0
/// 幂等注册：同对象返既有句柄〔哈希查体级钉定〕，句柄值基 0x100000；产品=
/// 稳定身份分域，同槽幂等=PLAYER_HANDLE_BASE+index）。
pub const PLAYER_HANDLE_BASE: i32 = 0x3000_0000;

/// 起始位置记录（FUN_6f1cd480 体：记录基=host+index*0x2c——x@+0xac/
/// y@+0xb0（real 位型间接读）/已定义旗@+0xd0=1）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StartLocationRecord {
    pub x: f32,
    pub y: f32,
    /// `[base+0xd0]=1`（DefineStartLocation 写 1——"已定义"旗如实承载）。
    pub defined: bool,
    /// 记录 +0xbc prio 数组条目数（SetStartLocPrioCount 0x6f1f6b40→
    /// FUN_6f1cbf10〔ECX 折叠〕→FUN_6f1cb550 重定尺寸器——容器机械沿留
    /// W-③，产品=计数承载，同 SetTeams 重定尺寸器先例）。
    pub prio_count: Option<i32>,
    /// 记录 +0xbc 指针数组 8B 条目 {对方槽, 优先级}（FUN_6f1cbf30：
    /// entry=[rec+0xbc]+index*8；native 级门=四参 <0xc,<0xc,<0xc,<3）。
    pub prio: Vec<(i32, i32)>,
}

/// 玩家槽对象写域记录面（E-0211 增补W B 表：FUN_6f1d03d0 解析成功前提
/// 下的对象偏移承载；解析失败=静默 no-op——产品=玩家句柄域判别近似 W-④）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PlayerSlotRecord {
    /// 对象 +0x274（SetPlayerStartLocation 0x6f1f6300）。
    pub start_location: i32,
    /// 区分脚本显式分配起点 0 与记录默认值 0。
    pub start_location_assigned: bool,
    /// 对象 +0x264（SetPlayerColor 0x6f1f60d0）。
    pub color: i32,
    /// 对象 +0x268（SetPlayerController 0x6f1f60f0；尾调 FUN_6f24d8a0
    /// 会话聚合位掩码源未取=W-② 沿留不建模）。
    pub controller: i32,
    /// 对象 +0x25c（SetPlayerRacePreference 0x6f1f62a0 位合并
    /// `(old^new)&0x40^new`——bit6=RACE_PREF_USER_SELECTABLE(64) 取旧值
    /// 保留；SetPlayerRaceSelectable 0x6f1f62d0 独占写 bit6）。
    pub race_flags: u32,
    /// SetPlayerTeam 0x6f1f63e0→FUN_6f1bf6b0(team, 槽字节)——队伍成员
    /// 登记容器体沿留 W-③，产品=记录承载。
    pub team: Option<i32>,
}

impl PlayerSlotRecord {
    pub(in crate::script_runtime) fn assign_start_location(&mut self, index: i32) {
        self.start_location = index;
        self.start_location_assigned = true;
    }
}

/// 会话宿主单例 `DAT_6fbe4238` 产品面（增补V 五体共域定谳：SetPlayers/
/// Player/SetTeams/DefineStartLocation/SetMapName 族同宿主 thiscall）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct MapHostState {
    /// host+0x44 dword（SetPlayers 0x6f1f64a0 直写——字节消歧 24B）。
    pub players: Option<i32>,
    /// host+0x98 队伍数组子域计数（SetTeams 0x6f1f6b70→FUN_6f1cbb20 重定
    /// 尺寸器 this[1]——增=新槽 0x10 步进清零/减=FUN_6f1bbec0 逐槽析构；
    /// 产品=计数承载，容器机械不建模）。
    pub teams: Option<i32>,
    /// 地图信息对象（*(host+0x30)）+0x48 **byte**（SetGamePlacement
    /// 0x6f1f56a0：`mov al,[ebp+8]; mov [ecx+0x48],al`——低字节承载）。
    pub placement: Option<i32>,
    /// 地图信息对象+0x4（SetMapName 0x6f1f5f20：串 id→FUN_6f1fba20 解析链
    /// →FUN_6f051310 RCString 引用赋值 setter）。**产品=实参串 id 原样**：
    /// 引擎存解析后节点（TRIGSTR_ 前缀→FUN_6f6d0fa0 atoi 后缀→FUN_6f6d0ca0
    /// wts 表查，miss→DAT_6f950d90=空串；非 TRIGSTR→原 cstr）——解析链与
    /// wts 表域归 mapload 串表面（本刀白名单外），文本经
    /// [`super::TickExecDomain::string_text`] 消费侧解析。
    pub name_id: Option<i32>,
    /// 地图信息对象+0x10（SetMapDescription 0x6f1f5e90 同形双体）。
    pub description_id: Option<i32>,
    /// 起始位置记录表（FUN_6f1cd480——无界检查如实：引擎索引越界=host
    /// 域外原始写 UB，产品=BTreeMap 承载任意 index）。
    pub start_locations: BTreeMap<i32, StartLocationRecord>,
    /// 玩家槽写域（E-0211 增补W：键=槽号；FUN_6f1d03d0 解析+对象偏移记录面）。
    pub players_state: BTreeMap<i32, PlayerSlotRecord>,
    /// host+0x30 地图信息对象+0x34（GetGameTypeSelected 0x6f1e2790 字节
    /// 直读：`mov eax,[host]; mov eax,[eax+0x30]; mov eax,[eax+0x34];
    /// and eax,~8`——GAME_TYPE_BLIZ=8 位被剥；+0x34 写方=map load
    /// 域未取 W-①，产品=显式输入，缺省 0〔六分支无一命中→InitGenericPlayerSlots
    /// else 空〕）。
    pub game_type_selected: Option<i32>,
    // ===== E-0245 会话域读面（写方均沿留=显式输入先例 game_type_selected） =====
    /// 玩家对象 **+0x270** 槽状态（GetPlayerSlotState 0x6f1e3fe0 dword 原样
    /// 返回；ForceEnumPlayers 枚举门≠0 同字段双消费互证）。写方=会话/大厅
    /// 运行域未取（未决④）——显式输入，缺省=空槽 EMPTY(0)（解析失败返 0
    /// 同值）。
    pub slot_states: BTreeMap<i32, i32>,
    /// 玩家对象 **+0x268** 会话注入面（GetPlayerController 0x6f1e3cc0 dword
    /// 返回；SetPlayerController 写域已建模=players_state 记录。对象初值/
    /// 会话写方未证〔未决④〕——显式输入；读序=players_state 记录优先
    /// 〔config 带后写覆盖〕，缺省=5〔MAP_CONTROL_NONE，与解析失败返面
    /// 同值——注记近似〕）。
    pub session_controllers: BTreeMap<i32, i32>,
    /// host+0x30 地图信息对象 **+0x47 byte**（GetGameSpeed 0x6f1e2780 字节
    /// 直读；V 档 placement@+0x48 邻位）。写方=装载/大厅域沿留——显式输入
    /// 缺省 0（MAP_SPEED_SLOWEST）。
    pub game_speed: Option<i32>,
    /// **host+0x34 对象**（雾旗域第四对象——新事实）+0x14 dword
    /// （IsFogEnabled 0x6f1e7960）。写方=会话域沿留——显式输入缺省 0
    /// （返回原 dword，JASS B 非 0 即真）。
    pub fog_enabled: Option<i32>,
    /// 同对象 **+0x10 dword**（IsFogMaskEnabled 0x6f1e7970）。
    pub fog_mask_enabled: Option<i32>,
    /// 全局版本 dword **[0x6fb592f0]**（VersionGet 0x6f1fb6d0 单 mov 读）。
    /// **静态镜像=0xffffffff（-1 哨兵）如实**；运行期写方=版本/模式域沿留
    /// ——显式注入面（Booty Bay TFT 会话预期注入 1；-1≠0 同走 V1 分支）。
    pub version: Option<i32>,
    /// 版本支持表 **`[ver*4 + 0x6fbb80e0]`**（VersionSupported 0x6f1fb6e0 直读两
    /// 格）。该址落 `.data` **原始数据之外**（加载为零的未初始化尾段）。运行期
    /// 写方已取证（E-0319 增补 JGAP-EV Q8：`FUN_6f029960` 初始化站，写门序＝
    /// 记录命中→`index<version`→版本串匹配，阈值 `[1,2]`）——本字段＝**调用方
    /// 显式注入表**（优先、不被初始化推导覆盖）；未注入时会话版本＋
    /// [`version_supported_gates`] 齐备则按初始化写门从零表推导，任一缺失
    /// 结构化拒（native 分列原因）。
    pub version_supported: Option<[i32; 2]>,
    /// `FUN_6f029960` 初始化循环两槽的门输入（记录命中 `FUN_6f1206dc`／版本串
    /// 匹配 `FUN_6f0545c0`）——Storm 依赖段沿留（记录名表 `[0x6fb592d0]`、匹配
    /// 三元 `[0x6fb592d8]` 静态内容与两 callee 深体未入档）的宿主显式输入面
    /// （E-0319 增补 JGAP-EV Q8；自动接线所缺字段＝记录注册表装载与版本串解析
    /// 域，取证补齐前经 `map_host_mut` 注入）。显式注入表在场时本面不参与。
    pub version_supported_gates: Option<[VersionSupportedSlotGates; 2]>,
    /// SetAllItemTypeSlots 0x6f1f3e60（单 callee 转发 FUN_6f412550——物品栏
    /// 槽布局域体未取=依赖接口；产品=记录形）。
    pub item_type_slots: Option<i32>,
    /// SetAllUnitTypeSlots 0x6f1f3e70（转发 FUN_6f4125a0——库存槽布局域）。
    pub unit_type_slots: Option<i32>,
    // ===== E-0253 读侧显式输入面（写方=会话/大厅域沿留——先例 slot_states） =====
    /// 玩家对象 **+0x260** race（GetPlayerRace 0x6f1e3d70 dword 读；缺省
    /// **0**=显式输入缺省注记——引擎对象初值/会话写方未证；解析失败缺省
    /// =1（RACE_HUMAN 非零缺省，E-0253 §6 体级）。玩家表 race pref 对齐
    /// 值由宿主注入（Booty Bay={0:1,1:2}）。
    pub races: BTreeMap<i32, i32>,
    /// 玩家对象 **+0x26c** AI 难度（GetAIDifficulty 0x6f1e1500 dword 读；
    /// 解析失败=0，E-0253 §6 体级）。对象初值/会话写方未证——显式输入，
    /// 缺省=空表（读 miss→0 同解析失败面；melee 图配置不写此域，仅 AI
    /// 槽消费——Blizzard.j MeleeAI 难度分档三值驱动）。
    pub ai_difficulties: BTreeMap<i32, i32>,
    /// host+0x30 地图信息对象 **+0x38 位域 dword**（IsMapFlagSet 0x6f1e7e50
    /// 位测——E-0253 新域事实）。写方=map load/会话域沿留——显式输入缺省 0
    /// （无旗置位：MAP_RANDOM_HERO 等全 unset）。
    pub map_flags: Option<u32>,
    /// **[host+0x2a] word**（GetLocalPlayer 0x6f1e3150=FUN_6f30e990→word 读
    /// ——E-0253 字节直读）。**⑮ 张力沿引**：与 E-0245 §2「本机槽 ushort
    /// [host+0x28]」邻位双 word 并存候选，裁决归 E-0245/E-0211 归属窗——
    /// 产品取 +0x2a 面（本档字节直读优先）。写方=会话域沿留——显式输入
    /// 缺省 0。
    pub local_slot: Option<i32>,
}

/// GetCameraMargin 偏好输入（FUN_6f02a380 偏好 int getter 双路的产品面：
/// 内存覆盖表路 FUN_6f022250/偏好读路 FUN_6f18aff0——运行期用户配置，
/// 静态无值=显式输入；缺省 0〔asm `PUSH 0x0`〕）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CameraMarginsPrefs {
    /// 键 "left"@0x6f967050（t=0 臂——common.j CAMERA_MARGIN_LEFT=0）。
    pub left: Option<i32>,
    /// 键 "right"@0x6f967068（t=1）。
    pub right: Option<i32>,
    /// 键 "top"@0x6f967070（t=2）。
    pub top: Option<i32>,
    /// 键 "bottom"@0x6f967074（t=3）。
    pub bottom: Option<i32>,
}

impl CameraMarginsPrefs {
    /// GetCameraMargin(t)（0x6f1e1a20）：四臂跳表@0x6f1e1a74 读键串→
    /// FUN_6f02a380(section="CameraMargins"@0x6f967058, 键, 缺省 0)→
    /// `CVTDQ2PS × MULSS [0x6f95d80c=128.0f]`；t>3 default 臂 EAX=0（XOR
    /// 先行）→0.0。
    pub fn margin(self, margin_type: i32) -> f32 {
        let v = match margin_type {
            0 => self.left,
            1 => self.right,
            2 => self.top,
            3 => self.bottom,
            _ => Some(0), // default 臂：EAX 已 XOR 清零——×128.0=0.0。
        }
        .unwrap_or(0);
        (v as f32) * 128.0
    }
}

/// SetMapMusic 记录（0x6f1f5ef0→JMP FUN_6f33ce60：`DAT_6fbe5d80=fadeRate`
/// 直写+Ordinal_501("Music") 域 intern；播放链=E-0129 事实④ FUN_6f33b540
/// 环——运行期域不建模）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapMusicState {
    /// music 串 id（FUN_6f0516f0 访问前实参）。
    pub music_id: i32,
    /// random 位（`CMP [EBP+0xc],0`）。
    pub random: bool,
    /// fadeRate **位型**（random≠0→`CMOVNZ ESI,-1`=0xFFFFFFFF；否则=
    /// fadeInInterval 实参位型——DAT_6fbe5d80 直写值）。
    pub fade_bits: u32,
}

/// 呈现域记录面（SetDayNightModels/SetMapMusic/SetCameraBounds——引擎
/// 深层域=光照回调族/播放链/相机运行期矩阵，均不建模=记录面沿守）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PresentationState {
    /// day 模型串 id（FUN_6f366f10 param_1 非 0 支——[game+0x3bc] 光照域
    /// [+0x338] 惰建+回调对 FUN_6f18ed70/6f18ecb0 安装）。
    pub day_model_id: Option<i32>,
    /// night 模型串 id（对称支 [+0x33c]）。
    pub night_model_id: Option<i32>,
    pub music: Option<MapMusicState>,
    /// SetCameraBounds 8 输入浮点（FUN_6f345420：四角 FUN_6f347ae0 变换→
    /// min/max 折叠存 +0x4cc..+0x4d8+四角 +0x550..+0x56c——变换=运行期
    /// 角度矩阵〔FUN_6f347b80：π/2−θ 覆写〕静态不可折算，产品=输入记录）。
    pub camera_bounds: Option<[f32; 8]>,
    // ===== E-0253 相机写方/Preloader 沿留记录面 =====
    /// SetCameraPosition 0x6f1f4200（CGameUI 双门→FUN_6f346440——相机主
    /// 写方体未逐=沿留归 camstate/camctx 窗；产品=输入记录）。
    pub camera_position: Option<(f32, f32)>,
    /// SetCameraQuickPosition 0x6f1f4250（无门直调 FUN_6f34da20+FUN_6f346210
    /// 第二写方——实参形吞警戒，业务语义沿留；产品=输入记录）。
    pub camera_quick_position: Option<(f32, f32)>,
    /// Preloader 0x6f1f2190 串 id 序（FUN_6f048c10 装载原语双调+关联装载带
    /// ——E-0221 Preload 域沿留；产品=实参串 id 记录；null/空串静默不入表）。
    pub preloads: Vec<i32>,
}

/// 族1 订阅目标（[node+0x18] 分发站宿主对象的产品面——E-0231 事实J：
/// 族1 fire 虚调 vt 槽3=CTriggerWar3 分发站同槽）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireTarget {
    /// TriggerRegisterTimerEvent 订阅：目标触发器+隐式源句柄（订阅缺省源
    /// this[2] 计数共享——E-0231 x..y；产品=隐式源句柄，ctx 槽 5 读回面）。
    Trigger { trigger: i32, source_handle: i32 },
    /// TimerStart 自订阅：timer 对象（handlerFunc 通道——E-0231 事实K）。
    Timer { handle: i32 },
    /// AI 线程定时（`CAiThread::ScheduleTimer@0x6f892360`→E-0231 族 1 的
    /// 一次性 `0xd01bf` 投递；E-0330 增补二 §3.2／T01–T07）。`slot`=拥有者
    /// 玩家槽、`thread`=线程槽号——fire 时投到 `CAiThread::OnTimer@0x6f8924a0`
    /// （世界活跃门＋暂停门），不是 JASS 订阅面。
    AiThread { slot: i32, thread: usize },
}

/// Timer 对象（FUN_6f20d9a0 惰建于 [timer+0x40] 子对象+FUN_6f1f5650
/// handlerFunc 落 [子对象+0x24]——ae/af..ai 轮布局勘正后的产品面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimerObject {
    /// FUN_6f1f5650 登记的 JASS 回调进入字（None=未登记）。
    pub handler_entry: Option<u32>,
    /// [timer+0x40] 惰建+排程已发生（TimerStart ①③ 步幂等面）。
    pub started: bool,
    /// PauseTimer 0x6f1f1b00（E-0269 补记十：核 6f2227f0=vt+0x4c(node,1)
    /// 队列挂起虚调——产品=到期抑制旗；引擎=先于到期挂起，产品=到期抑制
    /// ——观察面一致〔无 ResumeTimer native，重挂=TimerStart 重排〕；
    /// **周期重臂抑制=沿留**，需 timer_domain 深集成）。
    pub paused: bool,
    /// DestroyTimer 0x6f1df790（E-0292 定谳）：解析门三重静默门（句柄
    /// miss/代理桶 {+0xc,+0x10} null·≠lga+·+0x20 已设）→尾跳
    /// [CTimerWar3 vt+0x5c]=0x6f0385d0（槽23 全族继承基表——CTimerWar3/
    /// CForce/CRectWar3 三表直证）→0x6f10a830 登记一次性
    /// CSiRequest\<VPrRelation\> 延迟关系解除请求（幂等门=桶+0x20）。
    /// **引擎无立即容器除名/排程取消**（真回收=请求泵，未取证=
    /// E-0292 未决①）——产品=一次性旗标，不除名 timers（后续
    /// TimerGetElapsed/PauseTimer 仍命中=泵未跑行为）；重复
    /// DestroyTimer 静默（幂等）。
    pub destroy_requested: bool,
}
