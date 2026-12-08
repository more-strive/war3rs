//! 单位动画链的呈现宿主（E-0332 消费注记二：R100 台架挂进对局实体的产品接线面——2026-12-05 UANIM-2，对局线）。
//!
//! 职责（任务记录「呈现整合方案」(b)(c)）：
//! - **进程一份**＝引擎进程级槽位的承载：[`UnitAnimGlobals`]（全局精灵 RNG／随机起步计数槽／全局 OR 掩码）
//!   ＋逐在场单位一份 [`UnitAnimInstance`]（[`UnitAnim`]＋共享媒体 [`Rc`]`<[`UnitMedia`]>`＋装载钟读数）；
//! - **挂接＝建精灵**（S8.1–S8.2：`+0x8c(0,0,0)` 后 `+0x90(4,0,0)`，经 [`UnitAnim::build_sprite`]）；
//! - **挂接＝出生→站立消费**（E-0336 增补（一）：创建站（script 域 `CreateUnit`／`CreateUnitAtLoc` 臂）在
//!   [`UnitAttrState::birth_stand_pending`] 登记「创建站待施加」（并列生命周期请求队列——非 [`AnimRequest`] 族），
//!   [`UnitAnimHost::take_requests`] 取走后已挂接者当场施加、未挂接者暂存至首次挂接、媒体缺席者弃；
//!   施加＝同体初始化写入＋[`UnitAnim::create_station`]（出生→站立链＋0x502 包装体的独立 stand 请求
//!   `vt[0x8c](4,0,0)`——E-0336 增补（UANIM-EV5）面④），每单位恰一次）；
//! - **边界事件消费站**：[`UnitAttrState::take_anim_requests`] 取走 `AnimRequest` 一族，按既定桥映射施加
//!   （按索引→`request_index`；经 CUnit 槽重发→`set_tags`＋`slot_8c`；共核直交→`request_ids`）；
//! - **每帧推进**：逐实例 [`UnitAnim::draw`]`(now)`——`now`＝调用方显式交入的呈现帧时间戳（对局毫秒；
//!   引擎侧＝显式时间槽 `[0x6fbe3d70]`，其写站时序未取证＝E-0332 未决 4，本宿主不冒充）。
//!
//! 工程承载声明（未证处不外推）：
//! - 推进序＝句柄升序（引擎按精灵绘制序消耗全局 RNG；本序为确定性承载，非引擎时序断言）；
//! - 不可见实例照常推进（隐藏精灵是否推进未取证）；
//! - 挂接前入队的请求暂存至挂接（产品「单位下一帧入景」延迟的承接；引擎无此暂存），暂存**有界**
//!   （[`PENDING_MAX_AGE_STEPS`] 步内未挂接即弃）；媒体缺席（模型未解析／装载失败）单位的请求取走即弃
//!   （≙引擎漏斗 `FUN_6f6a0ae0`：精灵空媒体 ⇒ 返 0.0、不入环）；
//! - 装载钟策略 [`LoadClock`]：缺省 `AtAttach`（装载钟＝挂接站 `now` ⇒ 首绘 dt=0）；`Fixed` 为显式输入。
//!   引擎首帧 delta 真值沿留未决 4。
//! - 生命周期四站＝**消息驱动**入口 [`UnitAnimHost::post_message`]（E-0336 ⑤：CUnit 槽 +0xc 消息分派体选站、
//!   处理器内守卫；`[unit+0x5c]` 由调用方持有）；出生→站立 [`UnitAnimHost::birth_stand`]（E-0336 ⑥：第二站按返回
//!   时长选路）；切换回调登记 [`UnitAnimHost::arm_switch`]（三登记宿主块本体——块前的门与运行期调用节奏沿留，
//!   E-0336 未决 2）；单位侧输入面 [`UnitAnimHost::side_mut`]。四站的**发送方**（死亡转移体 `FUN_6f65ab50` 的条件树）
//!   与 vt+0x40／+0x1ac 的调用节奏不在本面——宿主不插调用点。

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use crate::world_entities::EntityId;
use crate::world_runtime::unit_attrs::{AnimRequest, UnitAttrState, UnitBirthStandPending};

use super::lifecycle::MessageOutcome;
use super::switch::{SideInitSources, UnitSide};
use super::{UnitAnim, UnitAnimGlobals, UnitMedia};

/// 暂存请求的存活步数上限（每经一次取用步且仍不可施加则计一步；超过即弃）。
pub const PENDING_MAX_AGE_STEPS: u32 = 2;

/// 装载钟策略（[`UnitAnim::new`] 的 `load_clock_ms`：装载复位把 `[+0x4c]` 置为帧钟槽当时值）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LoadClock {
    /// 装载钟＝挂接站的 `now`（首绘 dt=0；产品缺省）。
    #[default]
    AtAttach,
    /// 显式装载钟（对局毫秒域；测试以 G0 台架值复现摘要向量）。
    Fixed(i32),
}

/// 活性集的一行：一个在场单位及其媒体（`None`＝媒体缺席：模型未解析／装载失败）。
#[derive(Debug, Clone)]
pub struct AnimUnit {
    pub entity: EntityId,
    /// JASS unit 句柄（`AnimRequest.unit` 同域）。
    pub handle: i32,
    pub media: Option<Rc<UnitMedia>>,
}

/// 逐实例动画状态（挂接后由宿主持有至离场）。
#[derive(Debug)]
pub struct UnitAnimInstance {
    pub entity: EntityId,
    /// 媒体（共享同一份——同模型各实例不重复构造）。
    pub media: Rc<UnitMedia>,
    pub anim: UnitAnim,
    /// 挂接时采用的装载钟读数。
    pub load_clock_ms: i32,
    /// 最近一次 `draw` 的返回值（端回调中止＝0）。
    pub last_ret: u32,
    /// 出生→站立已施加（创建站桥——每单位恰一次；E-0336 增补（一））。
    pub birth_stand_applied: bool,
}

/// 宿主计数（审计面；单调累加）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HostCounts {
    pub attached: u32,
    pub detached: u32,
    pub applied: u32,
    pub deferred: u32,
    pub dropped: u32,
    /// 推进次数（逐实例逐帧计）。
    pub advanced: u32,
    /// 出生→站立施加次数（创建站桥消费；每单位恰一次）。
    pub birth_stand_applied: u32,
    /// 出生→站立待施加在媒体缺席单位上的弃数。
    pub birth_stand_dropped: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Live {
    Attached,
    Medialess,
}

#[derive(Debug, Clone)]
struct Pending {
    request: AnimRequest,
    age: u32,
}

/// 单位动画链呈现宿主（进程一份）。
#[derive(Debug)]
pub struct UnitAnimHost {
    /// 全局面（全局精灵 RNG／随机起步计数槽／全局 OR 掩码）——`set_freeze_all` 等显式输入面。
    pub globals: UnitAnimGlobals,
    instances: BTreeMap<i32, UnitAnimInstance>,
    /// 最近一次对账的活性集（句柄→在场形态）。
    live: BTreeMap<i32, Live>,
    /// 挂接前入队、尚不可施加的请求（句柄→入队序）。
    pending: BTreeMap<i32, Vec<Pending>>,
    /// 出生→站立待施加、尚未挂接的登记（创建站桥暂存——首次挂接时消费）。
    birth_stand_deferred: BTreeMap<i32, UnitBirthStandPending>,
    load_clock: LoadClock,
    /// 计数（审计面）。
    pub counts: HostCounts,
}

impl Default for UnitAnimHost {
    fn default() -> Self {
        Self::new()
    }
}

/// 边界载荷的媒体在场侧消费（R100 既定桥映射）。
fn apply(a: &mut UnitAnim, media: &UnitMedia, req: &AnimRequest) {
    if let Some(index) = req.index {
        a.request_index(media, index, req.flag);
    } else if req.via_unit_slot {
        a.set_tags(req.ids.clone());
        a.slot_8c(media, req.ids[0], req.flag, 1);
    } else {
        a.request_ids(media, &req.ids, req.flag);
    }
}

/// 创建站的施加（E-0336 增补（一）＋增补（UANIM-EV5）面④；每单位恰一次——`birth_stand_applied` 旗防重）：
/// 同体 `FUN_6f66c930` 的初始化写入（R141 §(六) 勘正读法；来源＝登记载荷，缺省零＝近似
/// 非真值——块+0x6c 真值＝`FUN_6f65b3c0(记录)` 类型表项，显式输入沿留）→
/// `create_station`＝0x502 包装 `FUN_6f630f20` 的成功出口：出生→站立链（`FUN_6f66b7b0(记录,1,1)`，
/// 站 0x6f66ceb9）＋**独立站立请求** `vt[0x8c](4,0,0)`（站 0x6f630f45–51）。**裁定（消费注记二＋四）**：
/// 创建站的出生→站立与挂接时的 [`UnitAnim::build_sprite`]（建精灵体 `FUN_6f6a0d80` 的 S8.1–S8.2 两站）
/// 是**两次独立请求**——两体不同、站形不同（`(0,0x200,1)`→时长选路 vs `(0,0,0)`/`(4,0,0)`）；
/// 包装体的尾站 `(4,0,0)` 只在创建路径（0x502 包装）出现——`FUN_6f65a140` 其余 30 方无此站，
/// 故登记载荷语义＝「0x502 包装创建站」（不推广到共享体的全部调用方）。
fn apply_birth_stand(inst: &mut UnitAnimInstance, pending: &UnitBirthStandPending) {
    let src = SideInitSources {
        block_184: pending.init.block_184,
        block_188: pending.init.block_188,
        block_6c: pending.init.block_6c,
        bit4_set: pending.init.bit4_set,
    };
    inst.anim.side.apply_side_init(&src);
    inst.anim.create_station(&inst.media);
    inst.birth_stand_applied = true;
}

impl UnitAnimHost {
    pub fn new() -> Self {
        Self {
            globals: UnitAnimGlobals::new(),
            instances: BTreeMap::new(),
            live: BTreeMap::new(),
            pending: BTreeMap::new(),
            birth_stand_deferred: BTreeMap::new(),
            load_clock: LoadClock::AtAttach,
            counts: HostCounts::default(),
        }
    }

    pub fn set_load_clock(&mut self, load_clock: LoadClock) {
        self.load_clock = load_clock;
    }

    pub fn load_clock(&self) -> LoadClock {
        self.load_clock
    }

    /// 实例数。
    pub fn len(&self) -> usize {
        self.instances.len()
    }

    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    /// 在场实例的句柄（升序）。
    pub fn handles(&self) -> Vec<i32> {
        self.instances.keys().copied().collect()
    }

    /// 暂存请求数。
    pub fn pending_len(&self) -> usize {
        self.pending.values().map(Vec::len).sum()
    }

    pub fn get(&self, handle: i32) -> Option<&UnitAnimInstance> {
        self.instances.get(&handle)
    }

    pub fn get_mut(&mut self, handle: i32) -> Option<&mut UnitAnimInstance> {
        self.instances.get_mut(&handle)
    }

    /// 对账活性集：离场销毁、新到场挂接（＝建精灵，随后紧随施加其暂存请求）。返回本次挂接数。
    /// `now_ms`＝对账站时间戳（`AtAttach` 策略下即装载钟）。
    pub fn sync(&mut self, units: &[AnimUnit], now_ms: i32) -> usize {
        let present: BTreeSet<i32> = units.iter().map(|u| u.handle).collect();
        let gone: Vec<i32> = self
            .live
            .keys()
            .copied()
            .filter(|h| !present.contains(h))
            .collect();
        for h in &gone {
            self.live.remove(h);
            self.pending.remove(h);
            self.birth_stand_deferred.remove(h);
            if self.instances.remove(h).is_some() {
                self.counts.detached += 1;
            }
        }
        let mut attached = 0usize;
        for u in units {
            self.live.insert(
                u.handle,
                if u.media.is_some() {
                    Live::Attached
                } else {
                    Live::Medialess
                },
            );
            let Some(media) = u.media.clone() else {
                continue;
            };
            match self.instances.get_mut(&u.handle) {
                Some(inst) => inst.entity = u.entity,
                None => {
                    let load_clock_ms = match self.load_clock {
                        LoadClock::AtAttach => now_ms,
                        LoadClock::Fixed(v) => v,
                    };
                    let anim = UnitAnim::new(&media, load_clock_ms);
                    let mut inst = UnitAnimInstance {
                        entity: u.entity,
                        media,
                        anim,
                        load_clock_ms,
                        last_ret: 0,
                        birth_stand_applied: false,
                    };
                    inst.anim.build_sprite(&inst.media);
                    // 出生→站立消费（E-0336 增补（一）；首挂接时消费创建站登记——见 apply_birth_stand 裁定）。
                    if let Some(pending) = self.birth_stand_deferred.remove(&u.handle) {
                        apply_birth_stand(&mut inst, &pending);
                        self.counts.birth_stand_applied += 1;
                    }
                    if let Some(list) = self.pending.remove(&u.handle) {
                        let n = list.len() as u32;
                        for p in list {
                            apply(&mut inst.anim, &inst.media, &p.request);
                        }
                        self.counts.applied += n;
                    }
                    self.instances.insert(u.handle, inst);
                    attached += 1;
                }
            }
        }
        self.counts.attached += attached as u32;
        attached
    }

    /// 取用一步：施加已挂接单位的请求；媒体缺席的弃；尚未入活性集的暂存（有界——每经一步计一步，
    /// 超过 [`PENDING_MAX_AGE_STEPS`] 即弃）。同时取走创建站的出生→站立登记（已挂接者当场施加、
    /// 未挂接者暂存至首次挂接、媒体缺席者弃）。
    pub fn take_requests(&mut self, attrs: &mut UnitAttrState) {
        let mut expired = Vec::new();
        for (h, list) in &mut self.pending {
            for p in list.iter_mut() {
                p.age += 1;
            }
            if list.iter().any(|p| p.age > PENDING_MAX_AGE_STEPS) {
                expired.push(*h);
            }
        }
        for h in expired {
            self.counts.dropped += self.pending.remove(&h).map_or(0, |l| l.len() as u32);
        }
        for (h, pending) in attrs.take_birth_stand_pending() {
            match self.instances.get_mut(&h) {
                Some(inst) if !inst.birth_stand_applied => {
                    apply_birth_stand(inst, &pending);
                    self.counts.birth_stand_applied += 1;
                }
                Some(_) => {}
                None if self.live.get(&h) == Some(&Live::Medialess) => {
                    self.counts.birth_stand_dropped += 1;
                }
                None => {
                    self.birth_stand_deferred.insert(h, pending);
                }
            }
        }
        for (unit, request) in attrs.take_anim_requests() {
            match self.instances.get_mut(&unit) {
                Some(inst) => {
                    apply(&mut inst.anim, &inst.media, &request);
                    self.counts.applied += 1;
                }
                None if self.live.get(&unit) == Some(&Live::Medialess) => self.counts.dropped += 1,
                None => {
                    self.pending
                        .entry(unit)
                        .or_default()
                        .push(Pending { request, age: 0 });
                    self.counts.deferred += 1;
                }
            }
        }
    }

    /// 逐实例推进一帧（句柄升序）。返回推进的实例数。
    pub fn advance(&mut self, now_ms: i32) -> usize {
        let globals = &mut self.globals;
        let mut n = 0usize;
        for inst in self.instances.values_mut() {
            inst.last_ret = inst.anim.draw(globals, &inst.media, now_ms);
            n += 1;
        }
        self.counts.advanced += n as u32;
        n
    }

    /// 呈现帧一步＝对账挂接 → 取用施加 → 逐实例 `draw(now_ms)`。
    pub fn step(&mut self, units: &[AnimUnit], attrs: &mut UnitAttrState, now_ms: i32) {
        self.sync(units, now_ms);
        self.take_requests(attrs);
        self.advance(now_ms);
    }

    /// 生命周期消息入口（E-0336 ⑤）：`id`＝`[msg+8]` 消息 id，`flags_5c`＝`[unit+0x5c]`（调用方持有——
    /// 未挂接时不动）。返回分派结果；未挂接 `None`。
    pub fn post_message(
        &mut self,
        handle: i32,
        id: u32,
        flags_5c: &mut u32,
    ) -> Option<MessageOutcome> {
        let inst = self.instances.get_mut(&handle)?;
        Some(inst.anim.post_message(&inst.media, id, flags_5c))
    }

    /// 出生→站立切换体 `FUN_6f66b7b0`（E-0336 ⑥；S8.22–S8.23）：`arg1_nonzero`＝arg1≠0 门，第二站按返回时长选路。
    /// 返回首站时长（秒）；arg1==0 或未挂接 ⇒ `None`。
    pub fn birth_stand(&mut self, handle: i32, arg1_nonzero: bool) -> Option<f32> {
        let inst = self.instances.get_mut(&handle)?;
        inst.anim.request_birth_stand(&inst.media, arg1_nonzero)
    }

    /// 切换回调登记宿主块本体（E-0336 ②）：kind 1／kind 4 击杀回调、kind 8 站立／行走回调（速度有序相等习语）、
    /// 走速注册。一次性登记的再武装＝再调用。返回假＝句柄未挂接。
    pub fn arm_switch(&mut self, handle: i32) -> bool {
        match self.instances.get_mut(&handle) {
            Some(inst) => {
                inst.anim.arm_switch();
                true
            }
            None => false,
        }
    }

    /// 单位侧输入面（读出域记录值／`[unit+0x1ec]`／`[unit+0x2f8..0x304]`／走速查询因子——写方沿留运行期，显式输入）。
    pub fn side_mut(&mut self, handle: i32) -> Option<&mut UnitSide> {
        self.instances
            .get_mut(&handle)
            .map(|inst| &mut inst.anim.side)
    }
}
