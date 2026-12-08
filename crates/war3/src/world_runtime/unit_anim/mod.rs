//! 单位动画链台架（E-0332 落码契约 3–7；事实④⑤⑥⑦⑧）——纯消费写码（2026-12-05 UANIM-W，对局线）。
//!
//! 一个单位精灵的动画运行态＝**请求环**（环记录 0x1c 步）＋**序列字** `[精灵+0x2c]`（0xfffe 待初始化／0xffff 环空／
//! 媒体序列号）＋**CAnim 动画对象时钟**（[`AnimClock`]）。每帧 `draw(now)`＝精灵绘制入口的动画段：
//!
//! 1. 速率 `[精灵+0x190]`→`[动画对象+0x48]`（`FUN_6f12fb80`）；
//! 2. 序列字 0xfffe ⇒ **序列初始化体** `FUN_6f183a30`：**入口清精灵旗 0x4000000、残值入第三参候选**（K4，
//!    e0336.md 增补（三）站 0x6f183a5d/a62）；环空 ⇒ 序列字 0xffff、置 SEQS[0]；否则按权重以全局精灵 RNG
//!    在环头记录候选中抽一媒体序列号（**单候选也抽一次**，F2）⇒ 通知槽 8（环头首 id）⇒ 记录旗 0x80／0x100／0x200 的
//!    旁路（速率通知／CAnim 旗 0x10 保存恢复——本面只登记 [`AnimSideEvent`]）⇒ **记录旗 0x800 并入第三参候选**
//!    （K4 站 0x6f183ad1/ad9——0x800 是记录旗非精灵旗）⇒ 记录旗 `&= ~0xac0` ⇒ 模型置序
//!    `FUN_6f12fa70(模型, 序列号, 第三参候选≠0 ? 8 : 0)`（K4 站 0x6f183b37–3f：`neg edi; sbb edi,edi; and edi,8`）⇒
//!    记录旗 0x40（随机起步）⇒ 计数槽 `[0x6fbe3d6c]=(旧值+0x6b)&0xff`、该序列时刻＝区间起点＋计数（置位帧不推进）；
//! 3. **显式时间推进核** `FUN_6f77a1e0(now=[0x6fbe3d70])`（[`AnimClock`]）⇒ **回绕核** `FUN_6f77ba30`：非循环命界钳位、
//!    置停活位、首次命界回调；循环真模回绕、每次回绕回调；
//! 4. 回调＝**队尾推进体** `FUN_6f183970`：循环回绕 ⇒ 队深 >1 弹头、否则重选重起；非循环结束 ⇒ 记录旗 0x400 或队深 >1
//!    弹头接后继、否则打滞留标 `0x1000000` 停末帧。保持门按「开」建模（单位侧登记方未取证，E-0332 未决 1）。
//!
//! **采样输入**（契约 7）＝（媒体序列号 `[动画对象+0x58]`，时间记录的绝对时刻，全局序列钟数组）——见
//! [`UnitAnim::sample_input`]；采样核在呈现侧（`render::anima::Skeleton::evaluate_in_sequence`）。
//!
//! **边界（如实，未证处不外推）**：
//! - 与菜单路径 `crate::seqreq::SequenceQueue` 的队尾语义不同（本面：循环头每圈回绕重选重起、旗 0x400＝非循环播完即弹头；
//!   菜单面沿 E-0306 事实㉑ 的旧读法不动）——两套并存，互不改写。
//! - 替换请求的「当前序列」取自精灵槽 16（`vt[0x40]`）：未初始化＝0xfffe（E-0306b F2 执行读数）；已初始化时的返回体未取证，
//!   本面按「环头记录首 id」承载（与首 id 同域可比的前提，推断级）——只影响 [`UnitAnim::notifies`] 审计流，无消费方。
//! - E-0336 消费（UANIM-3，2026-12-06）已落：深队列排队判据＝入队前环尾记录首候选的循环性、旗 bit12＝换头保尾／
//!   无 bit12＝截深 1、CAnim 旗 0x10 保存／恢复两体与初始化体接线、kind7＋kind8 每帧泵与两切换回调
//!   （[`switch`]）、生命周期四站消息驱动与出生两路（[`lifecycle`]）。仍不落：旧记录激活字的释放门、相位携带、
//!   零匹配请求在深队列上的截尾（`FUN_6f186590` 零候选支 `(旗&3)==0 ∧ 深>1` ⇒ 弹尾至深 1——只记）。
//! - E-0336 增补消费（UANIM-W4，2026-12-06）：K4 真字节定谳落码（e0336.md 增补（三）——第三参＝(入口精灵旗
//!   0x4000000 残值 ∨ 记录旗 0x800)?8:0 且入口清精灵旗；R100「置精灵旗 0x800」读法勘误，emu K1–K3 位级）。
//! - E-0336 增补（UANIM-EV5）面④ 消费（UANIM-W6，2026-12-08）：创建漏斗两入口同源——`CreateUnit` arm
//!   `FUN_6f1deef0` 续段与 `CreateUnitAtLoc` 包装 `FUN_6f1def50`（薄转发）同落 0x502 包装 `FUN_6f630f20`
//!   →共享体 `FUN_6f65a140`；成功创建＝出生→站立链＋**独立站立请求** `vt[0x8c](4,0,0)`
//!   （[`engine::UnitAnim::create_station`]）。0x502 是共享创建 kind（CreateUnit/CreateCorpse 同经此包装）。
//! - E-0336 增补（UANIM-EV6）面①–⑤ 消费（UANIM-W7，2026-12-08）：`CreateUnitByName`/`CreateUnitAtLocByName`
//!   （`0x6f1defd0`/`0x6f1defa0` 勘正与门序前置）、`PlaceRandomUnit`/`CreateBlightedGoldmine` 全 5 站补全、
//!   `RestoreUnit` 直调无尾站分流（[`present::DirectBirthStandPending`]）、句柄注册表与软浮点朝向归一
//!   （[`creation_chain`]）、首帧环可见态双组闭环、`init 块` 真实 SLK 链（[`init_slk`]，退役零缺省近似）。

pub mod clock;
pub mod creation_chain;
pub mod engine;
pub mod init_slk;
pub mod jass;
pub mod lifecycle;
pub mod media;
pub mod present;
pub mod ring;
pub mod sprite_event;
pub mod switch;
pub mod wordtable;

pub use clock::AnimClock;
pub use media::{UnitMedia, UnitSeqMeta};
pub use ring::RingRecord;

use crate::seqreq::SpriteRng;

use self::ring::{BY_INDEX_FIRST_ID, SEQ_WORD_EMPTY, SEQ_WORD_PENDING};
use self::sprite_event::{EventOut, SpriteEvent, EVENT_KINDS};
use self::switch::UnitSide;

/// 建精灵体四写后的精灵旗标（`FUN_6f6a0d80`：构造 `|0x400000`→`|0x3000000`→`|7`→`|0x40000`；S4.6／G0）。
pub const SPRITE_FLAGS_UNIT: u32 = 0x0344_0007;
/// 精灵旗标位：置位时置序第三参含 8（该帧 dt=0；写方未取证，E-0332 未决 2——缺省未置）。
pub const SPRITE_FLAG_0X4000000: u32 = 0x0400_0000;
/// 随机起步计数槽步长与有效位（`[0x6fbe3d6c]=(旧值+0x6b)&0xff`）。
pub const RANDOM_START_STEP: u32 = 0x6b;
pub const RANDOM_START_SLOT_MASK: u32 = 0xff;
/// 单位标签表容量（加次标签体 `FUN_6f64c440`：count ≥ 6 ⇒ 拒）。
pub const UNIT_TAG_TABLE_CAP: usize = 6;

/// 全局面（进程级槽位）：全局精灵 RNG `[0x6fbe4044]`、随机起步计数槽 `[0x6fbe3d6c]`、全局 OR 掩码 `[0x6fbee63c]`
/// （三槽静态初值 0，S5.5）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitAnimGlobals {
    pub rng: SpriteRng,
    /// 随机起步计数槽（低 8 位有效）。
    pub random_start_counter: u32,
    /// 全局 OR 掩码（`FUN_6f77a400(ecx≠0)` 置 bit3＝全部动画对象冻结、ecx=0 清除）。
    pub or_mask: u32,
}

impl Default for UnitAnimGlobals {
    fn default() -> Self {
        Self::new()
    }
}

impl UnitAnimGlobals {
    /// 起始态：RNG 按 CRT 静态初始化播种（`0x53705269` ⇒ `[53705269, 387c2070]`，A4）、两槽 0。
    pub fn new() -> Self {
        Self {
            rng: SpriteRng::default(),
            random_start_counter: 0,
            or_mask: 0,
        }
    }

    /// 全局 OR 掩码开关体 `FUN_6f77a400`：`on` ⇒ `or [0x6fbee63c], 8`；否则 `and ~8`（G8）。
    pub fn set_freeze_all(&mut self, on: bool) {
        if on {
            self.or_mask |= clock::OR_MASK_FREEZE;
        } else {
            self.or_mask &= !clock::OR_MASK_FREEZE;
        }
    }
}

/// 序列初始化体对记录旗的旁路与单位侧机制的审计事件（机制面只登记，行为未建模的以载荷注明）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimSideEvent {
    /// CUnit 槽 +0x8c 的 mode≠0 支：`vt[0x98]()`（`FUN_6f6356e0`，订单相关性通知；体未逐——E-0336 ④ 钉值级）。
    OrderNotify,
    /// 记录旗 0x80：初始化后 `vt[0x2c](1.0f)`（速率通知）。
    RateNotify,
    /// 记录旗 0x800 的旁路。**K4 勘误后不再发射**（e0336.md 增补（三）：0x800 是记录旗非精灵旗，真字节把它并入
    /// 置序第三参候选、不清不置精灵旗标——R100「置精灵旗标 0x800」读法作废；枚举臂保留作审计面占位，
    /// 旧向量解析遇它按 K4 改判）。
    SpriteFlagOr(u32),
    /// 走速注册体的直写支 `FUN_6f186f60(精灵, [unit+0x300])`（体未登记）：载荷＝`[unit+0x300]` 位型。
    WalkSpeedDirectWrite(u32),
    /// 走速查询覆写臂的因子 `FUN_6f185a40(精灵)` 未登记且未给显式输入 ⇒ 不写覆写。
    SpeedOverrideUnmodelled,
    /// 旗 0x10 恢复体 `FUN_6f1330d0(模型, edx)` 在初始化体的调用：(站, 实参 edx≠0, 返回值)。
    FlagRestore {
        station: RestoreStation,
        set: bool,
        returned: u32,
    },
    /// 以地址身份登记的回调（体未登记）被派发：(kind, 回调地址)。
    OpaqueDispatch { kind: u8, callback: u32 },
}

/// 旗 0x10 恢复体在初始化体里的两站。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestoreStation {
    /// 置序前（实参＝记录旗 `0x100 ∧ ¬0x200`）。
    PreSet,
    /// 置序后（实参＝保存值≠0）。
    PostSet,
}

/// 采样输入（契约 7）：当前媒体序列号、该序列时间记录的绝对时刻、全局序列钟数组（与 GLBS 时长表同序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampleInput<'a> {
    pub seq: usize,
    pub t_abs_ms: i64,
    pub global_durs: &'a [u32],
    pub global_times: &'a [u32],
}

/// 单位精灵的动画运行态（请求环＋序列字＋动画对象时钟＋单位标签表＋精灵事件表＋单位侧输入面）。
#[derive(Debug, Clone, PartialEq)]
pub struct UnitAnim {
    pub(crate) tags: Vec<u32>,
    records: Vec<RingRecord>,
    seq_word: u16,
    sprite_rate: f32,
    sprite_flags: u32,
    sprite_flag_0x4000000: bool,
    hold_gate_open: bool,
    clock: AnimClock,
    /// 槽 8（`vt[0x20]`）通知流：环头记录首 id／`-1`。
    notifies: Vec<i32>,
    side_events: Vec<AnimSideEvent>,
    /// 精灵事件表 `[精灵+0x10][kind]`（kind0..8）。
    events: [SpriteEvent; EVENT_KINDS],
    /// 单位侧输入面（记录域读数／`[unit+0x1ec]`／`[unit+0x1fc]`／`[unit+0x280]`／`[unit+0x2f8..0x304]`／查询因子）。
    pub side: UnitSide,
    /// 槽 `+0x8c`／`+0x90` 入口调用审计流（取走即清）。
    slot_calls: Vec<engine::SlotCall>,
    /// 请求体 `FUN_6f186590` 入口审计流：(ids, 旗)（取走即清）。
    request_log: Vec<(Vec<u32>, u32)>,
    /// 最近一帧泵的两出参（初值＝绘制入口的预置值，见 [`switch::PUMP_PRESET`]）。
    pump_out: [EventOut; 2],
}

impl UnitAnim {
    /// 建立单位精灵（次序同引擎）：装载复位把 `[+0x4c]` 置为**帧钟槽当时值** `load_clock_ms`（与首个对局毫秒异域 ⇒
    /// 首帧 delta＝两者之差，E-0332 未决 4）；标签表初值 `[0]`（CUnit 尾段初始化 `FUN_6f67f060`：`+0x2d8=1`）；
    /// 序列字 0xfffe；速率 1.0；精灵旗标 [`SPRITE_FLAGS_UNIT`]；精灵事件表取 ctor 初值。
    pub fn new(media: &UnitMedia, load_clock_ms: i32) -> Self {
        Self {
            tags: vec![0],
            records: Vec::new(),
            seq_word: SEQ_WORD_PENDING,
            sprite_rate: 1.0,
            sprite_flags: SPRITE_FLAGS_UNIT,
            sprite_flag_0x4000000: false,
            hold_gate_open: true,
            clock: AnimClock::reset(media.len(), &media.global_durs, load_clock_ms),
            notifies: Vec::new(),
            side_events: Vec::new(),
            events: std::array::from_fn(|k| SpriteEvent::new(k as u8)),
            side: UnitSide::default(),
            slot_calls: Vec::new(),
            request_log: Vec::new(),
            pump_out: switch::PUMP_PRESET,
        }
    }

    // ───── 读数面 ─────

    /// 单位标签表（`unit+0x2e0[]`：主标签在前）。
    pub fn tags(&self) -> &[u32] {
        &self.tags
    }

    /// 请求环（自头至尾）。
    pub fn records(&self) -> &[RingRecord] {
        &self.records
    }

    /// 环深。
    pub fn depth(&self) -> usize {
        self.records.len()
    }

    /// 序列字 `[精灵+0x2c]`（0xfffe 待初始化／0xffff 环空／媒体序列号）。
    pub fn seq_word(&self) -> u16 {
        self.seq_word
    }

    /// 动画对象时钟。
    pub fn clock(&self) -> &AnimClock {
        &self.clock
    }

    /// 动画对象时钟（可写——旗 0x10 两体等的显式输入面）。
    pub fn clock_mut(&mut self) -> &mut AnimClock {
        &mut self.clock
    }

    /// 当前媒体序列号（序列字为 0xfffe／0xffff 时 `None`）。
    pub fn seq(&self) -> Option<usize> {
        match self.seq_word {
            SEQ_WORD_PENDING | SEQ_WORD_EMPTY => None,
            s => Some(usize::from(s)),
        }
    }

    /// 槽 8 通知流（审计面；取走即清）。
    pub fn take_notifies(&mut self) -> Vec<i32> {
        std::mem::take(&mut self.notifies)
    }

    /// 旁路事件流（审计面；取走即清）。
    pub fn take_side_events(&mut self) -> Vec<AnimSideEvent> {
        std::mem::take(&mut self.side_events)
    }

    /// 槽 `+0x8c`／`+0x90` 入口调用流（审计面；取走即清）。
    pub fn take_slot_calls(&mut self) -> Vec<engine::SlotCall> {
        std::mem::take(&mut self.slot_calls)
    }

    /// 请求体 `FUN_6f186590` 入口流 (ids, 旗)（审计面；取走即清）。
    pub fn take_request_log(&mut self) -> Vec<(Vec<u32>, u32)> {
        std::mem::take(&mut self.request_log)
    }

    /// 环头记录旗的手工置位（读数夹具用——对拍替换路保头旗的行为）。
    pub fn set_head_record_flags(&mut self, flags: u32) {
        if let Some(head) = self.records.first_mut() {
            head.flags = flags;
        }
    }

    /// 精灵旗标。
    pub fn sprite_flags(&self) -> u32 {
        self.sprite_flags
    }

    /// 采样输入（契约 7）：（媒体序列号， 时间记录的绝对时刻, 全局钟数组）。序列字非媒体序列号时 `None`。
    /// 标签表整体同步（媒体在场侧消费脚本域 `AddUnitAnimationProperties` 的重发载荷＝当时整张标签表，
    /// `AnimRequest::via_unit_slot`；S8.38）。媒体无关侧的标签真身在 `UnitAttrRecord::anim_tags`。
    pub fn set_tags(&mut self, tags: Vec<u32>) {
        self.tags = tags;
    }

    pub fn sample_input(&self) -> Option<SampleInput<'_>> {
        let seq = self.seq()?;
        let t_abs_ms = i64::from(self.clock.times.get(seq)?.time_ms);
        Some(SampleInput {
            seq,
            t_abs_ms,
            global_durs: &self.clock.global_durs,
            global_times: &self.clock.global_times,
        })
    }

    /// 本帧**呈现用**采样输入（契约 7 定义的域：媒体序列号＝动画对象 `[+0x58]` 态字节＝[`AnimClock::seq`]，
    /// 时刻＝该序列时间记录）。与 [`Self::sample_input`] 的唯一差别在**序列字 0xfffe 的回绕／弹头帧**：
    /// 精灵序列字已回 0xfffe（下一帧绘制入口才初始化后继），而动画对象的序列与其时间记录仍是旧序列——
    /// 该帧按旧序列的时间记录呈现（G2／G3／G4 的 `sw=fffe` 行 `idx`＝旧序列、`t`＝回绕后时刻）。
    /// 序列号越动画对象时间记录表 ⇒ `None`。
    pub fn render_sample_input(&self) -> Option<SampleInput<'_>> {
        let seq = self.clock.seq();
        let t_abs_ms = i64::from(self.clock.times.get(seq)?.time_ms);
        Some(SampleInput {
            seq,
            t_abs_ms,
            global_durs: &self.clock.global_durs,
            global_times: &self.clock.global_times,
        })
    }

    // ───── 写入面（旗标／速率／门） ─────

    /// 速率写 `[精灵+0x190]`（下一帧绘制经 `FUN_6f12fb80` 交 `[动画对象+0x48]`；G6）。
    pub fn set_sprite_rate(&mut self, rate: f32) {
        self.sprite_rate = rate;
    }

    /// 精灵旗标位 0x4000000（置序第三参含 8 的门；写方未取证——显式输入）。
    pub fn set_sprite_flag_0x4000000(&mut self, on: bool) {
        self.sprite_flag_0x4000000 = on;
        if on {
            self.sprite_flags |= SPRITE_FLAG_0X4000000;
        } else {
            self.sprite_flags &= !SPRITE_FLAG_0X4000000;
        }
    }

    /// 保持门（`[精灵+0x6c]!=0 ∧ vt[0x6c]()==0` ⇒ 队尾回调早返）。单位侧登记方未取证（E-0332 未决 1）——缺省门开；
    /// `open=false` 只作 G12 读数的显式输入。
    pub fn set_hold_gate_open(&mut self, open: bool) {
        self.hold_gate_open = open;
    }

    /// 暂停开关 `FUN_6f12f6e0(模型, edx≠0)` 的单位精灵承载：置 CAnim 旗 bit3 ⇒ delta=0；`[+0x4c]` 仍取当前毫秒（G7）。
    pub fn set_paused(&mut self, on: bool) {
        self.clock.set_paused(on);
    }

    /// 全局序列钟推进体 `FUN_6f77b8a0(动画对象, delta)` 的直调面（G10：负 delta 的无符号除法语义）。
    pub fn advance_global_clocks(&mut self, delta_ms: i32) {
        self.clock.advance_global_clocks(delta_ms);
    }

    // ───── 请求（契约 3；事实④） ─────

    /// 序列请求体 `FUN_6f186590(精灵, ids, (数, 旗))`。返回首候选时长（秒）；零匹配 0.0（新记录弹出、环不变——
    /// 深队列上的截尾支未落，见模头）。
    pub fn request_ids(&mut self, media: &UnitMedia, ids: &[u32], flag: u32) -> f32 {
        let flag = flag & ring::REQUEST_FLAG_MASK;
        self.request_log.push((ids.to_vec(), flag));
        let cands = ring::resolve_candidates(media, ids, flag);
        if cands.is_empty() {
            return 0.0;
        }
        let first_id = ids[0] as i32;
        let duration = media.seqs[cands[0]].duration_sec();
        self.commit(
            RingRecord {
                flags: flag & ring::RECORD_FLAG_MASK,
                first_id,
                candidates: cands,
            },
            flag,
            media,
        );
        duration
    }

    /// 按索引体 `FUN_6f186820(精灵, idx, 旗)`：记录首 id −2、候选 `[idx]`；`idx ≥ 序列数`（无符号）⇒ 记录弹出、返 0.0。
    pub fn request_index(&mut self, media: &UnitMedia, index: u32, flag: u32) -> f32 {
        if index as usize >= media.len() {
            return 0.0;
        }
        let flag = flag & ring::REQUEST_FLAG_MASK;
        let duration = media.seqs[index as usize].duration_sec();
        self.commit(
            RingRecord {
                flags: flag & ring::RECORD_FLAG_MASK,
                first_id: BY_INDEX_FIRST_ID,
                candidates: vec![index as usize],
            },
            flag,
            media,
        );
        duration
    }

    /// 请求体的入环（A12 pins；E6–E8、D；E-0336 ⑦：G1–G4、附录 U3）。
    fn commit(&mut self, rec: RingRecord, flag: u32, media: &UnitMedia) {
        if flag & ring::FLAG_QUEUE_BITS != 0 {
            // 排队：判据＝**入队前环尾记录**（下标 [精灵+0x36]）首候选为循环且无 bit1 ⇒ 新记录当场弹出
            // （`FUN_6f184260`；E-0336 ⑦ 定谳——E-0306 事实㉑「队头」读法证伪）。
            let tail_looping = self
                .records
                .last()
                .and_then(|r| r.candidates.first().copied())
                .and_then(|c| media.get(c))
                .is_some_and(UnitSeqMeta::looping);
            let head_held = self
                .records
                .first()
                .is_some_and(|r| r.flags & ring::RECORD_FLAG_COMPLETED_HOLD != 0);
            self.records.push(rec);
            if head_held {
                // 环头带滞留标 ⇒ 先弹头、序列字 0xfffe、通知 −1。
                self.records.remove(0);
                self.seq_word = SEQ_WORD_PENDING;
                self.notify(-1);
            }
            if tail_looping && flag & ring::FLAG_FORCE_LOOP_ENQUEUE == 0 {
                self.records.pop();
            }
        } else if flag & ring::FLAG_KEEP_TAIL_0X1000 != 0 {
            // 替换·保队换头（旗 bit12；0x6f18677f–0x6f1867c5）：环头内容换为新请求、**环头旗保持旧值**、尾保留；
            // 序列字 0xfffe、当前序列首 id 变则通知 −1。环空 ⇒ 新记录独占（引擎此处环头指针为空，无向量）。
            let current = self.current_first_id();
            let head_flags = self.records.first().map_or(0, |r| r.flags);
            let first_id = rec.first_id;
            if self.records.is_empty() {
                self.records.push(rec);
            } else {
                self.records[0] = rec;
                self.records[0].flags = head_flags;
            }
            self.seq_word = SEQ_WORD_PENDING;
            if current != first_id {
                self.notify(-1);
            }
        } else {
            // 替换·截队换头（无 bit12 ⇒ `while 深>1 弹尾`——旧头弃、新记录独占；E-0336 ⑦ 定谳）：序列字 0xfffe、
            // 当前序列首 id 变则通知 −1。
            let current = self.current_first_id();
            let first_id = rec.first_id;
            self.records.clear();
            self.records.push(rec);
            self.seq_word = SEQ_WORD_PENDING;
            if current != first_id {
                self.notify(-1);
            }
        }
    }

    /// 精灵槽 16（`vt[0x40]`）的承载：环空／待初始化 ⇒ 0xfffe（`-2`）；否则环头记录首 id（推断级，见模头）。
    fn current_first_id(&self) -> i32 {
        if self.records.is_empty() || self.seq().is_none() {
            BY_INDEX_FIRST_ID
        } else {
            self.records[0].first_id
        }
    }

    fn notify(&mut self, id: i32) {
        self.notifies.push(id);
    }

    // ───── 每帧（契约 4／5／6） ─────

    /// 精灵绘制入口的动画段（`FUN_6f182300` 走旗位 0x40000 支）：返回 Draw 返回值——端回调中止（保持门关）为 0。
    /// `now`＝显式时间槽 `[0x6fbe3d70]`（对局毫秒）。帧推进之后走**每帧泵**（两派发站 0x6f182499／0x6f1824a9：
    /// 先 kind7 后 kind8——E-0336 ②；出参留 [`Self::last_pump`]）。
    pub fn draw(&mut self, g: &mut UnitAnimGlobals, media: &UnitMedia, now: i32) -> u32 {
        // FUN_6f12fb80：[精灵+0x190]→[动画对象+0x48]。
        self.clock.rate = self.sprite_rate;
        if self.seq_word == SEQ_WORD_PENDING {
            self.init_sequence(g, media);
        }
        let ret = self.advance(g.or_mask, now, media);
        self.pump_out = self.pump(media);
        ret
    }

    /// 最近一帧泵的两出参（首字＝记录 cur；后两字＝绘制入口的预置值 kind7 {1.0,1.0,1.0}、kind8 {0,0,0}）。
    pub fn last_pump(&self) -> [EventOut; 2] {
        self.pump_out
    }

    /// 序列初始化体 `FUN_6f183a30`（序列字 0xfffe 支；A11 pins、F1／F2、G4 前置、G5；E-0336 ⑦ 旗 0x10 两体接线——
    /// 附录 U5B／U5C；E-0336 增补（三）K4 真字节——emu K1–K3 位级）：**入口清精灵旗 0x4000000、残值入第三参候选**；
    /// 记录旗含 0x300 ⇒ 置序前恢复（实参＝`0x100 ∧ ¬0x200`）、置序后恢复（实参＝保存值≠0）；记录旗 0x800 并入
    /// 第三参候选；随机起步在两站之后。
    pub fn init_sequence(&mut self, g: &mut UnitAnimGlobals, media: &UnitMedia) {
        // 入口：保存体 FUN_6f134be0（模型在 ⇒ 读动画对象旗 0x10；环空支同样经过、不恢复）。
        let saved = self.clock.save_flag_0x10();
        // K4（站 0x6f183a5d `and eax,0xfbffffff`＋0x6f183a62 `and edi,0x4000000`）：入口清精灵旗 0x4000000、残值入 edi。
        let sprite_residual = if self.sprite_flag_0x4000000 {
            SPRITE_FLAG_0X4000000
        } else {
            0
        };
        self.set_sprite_flag_0x4000000(false);
        let Some(head) = self.records.first().cloned() else {
            // 环深 0：序列字 0xffff、置 SEQS[0]。
            self.seq_word = SEQ_WORD_EMPTY;
            self.clock.set_sequence(media, 0, 0);
            return;
        };
        // FUN_6f1a2f40：环头候选按权重抽一媒体序列号（单候选也抽一次）。
        let weights = media.weights();
        let Some(seq) = g.rng.select_candidate(&head.candidates, &weights) else {
            return;
        };
        self.seq_word = seq as u16;
        self.notify(head.first_id);
        if head.flags & ring::FLAG_RATE_NOTIFY != 0 {
            self.side_events.push(AnimSideEvent::RateNotify);
        }
        // K4（站 0x6f183ad1 `and eax,0x800`＋0x6f183ad9 `or edi,eax`）：记录旗 0x800 并入第三参候选
        // （0x800 是记录旗非精灵旗——R100「置精灵旗标 0x800」读法勘误，e0336.md 增补（三）；不再发 SpriteFlagOr）。
        let mut third_candidate = sprite_residual;
        if head.flags & ring::FLAG_SPRITE_0X800 != 0 {
            third_candidate |= ring::FLAG_SPRITE_0X800;
        }
        self.records[0].flags &= !ring::INIT_CLEARED_FLAGS;
        // K4（站 0x6f183b37–3f `neg edi; sbb edi,edi; and edi,8`）：第三参 ∈ {0,8}。
        let third = if third_candidate != 0 { 0x8 } else { 0 };
        let restores = head.flags & (ring::FLAG_SAVE_0X100 | ring::FLAG_RESTORE_0X200) != 0;
        if restores {
            // 置序前：实参＝记录旗 0x100 ∧ ¬0x200（0x300 ⇒ 0）。
            let set = head.flags & ring::FLAG_SAVE_0X100 != 0
                && head.flags & ring::FLAG_RESTORE_0X200 == 0;
            let returned = self.clock.restore_flag_0x10(set);
            self.side_events.push(AnimSideEvent::FlagRestore {
                station: RestoreStation::PreSet,
                set,
                returned,
            });
        }
        self.clock.set_sequence(media, seq, third);
        if restores {
            // 置序后：实参＝保存值≠0。
            let set = saved != 0;
            let returned = self.clock.restore_flag_0x10(set);
            self.side_events.push(AnimSideEvent::FlagRestore {
                station: RestoreStation::PostSet,
                set,
                returned,
            });
        }
        if head.flags & ring::FLAG_RANDOM_START != 0 {
            g.random_start_counter =
                g.random_start_counter.wrapping_add(RANDOM_START_STEP) & RANDOM_START_SLOT_MASK;
            self.clock
                .set_sequence_time(media, seq, g.random_start_counter as i32);
        }
    }

    /// 显式时间推进核 `FUN_6f77a1e0`＋回绕核 `FUN_6f77ba30`（A6／A7 pins；G1–G11）。
    fn advance(&mut self, or_mask: u32, now: i32, media: &UnitMedia) -> u32 {
        let c = &mut self.clock;
        // 1. 旗 bit0x20 ⇒ dt_f=0 并清位；否则 dt_f = float32(int32(now − [+0x4c])) × 1.0f。
        let dt_f = if c.flags & clock::ANIM_FLAG_ZERO_DT != 0 {
            c.flags &= !clock::ANIM_FLAG_ZERO_DT;
            0.0
        } else {
            now.wrapping_sub(c.last_ms) as f32 * 1.0
        };
        // 2. [+0x4c] = now（恒写）。
        c.last_ms = now;
        // 3.–4. 暂停门 `(旗 | [0x6fbee63c]) & 8`——掩码只参与判定、**不回写** `[+0x54]`（E-0300 W18 A；
        //    A14 pins：`FUN_6f77a400(0)` 只清掩码槽，若回写则 bit3 冻结粘住，与 G8b 清后帧 dt=16 相悖）。
        let paused = (c.flags | or_mask) & clock::ANIM_FLAG_PAUSED != 0;
        let delta = if paused {
            0
        } else {
            clock::round_half_away(c.rate * dt_f)
        };
        c.delta_ms = delta;
        // 5. 旗含 0x80 ⇒ 全局序列钟推进（FUN_6f77b8a0）。
        if c.flags & clock::ANIM_FLAG_HAS_GLOBALS != 0 {
            c.advance_global_clocks(delta);
        }
        // 6. t = 时间记录.时刻 − 区间.起点 + delta ⇒ 回绕核。
        let seq = c.seq();
        let Some(meta) = media.get(seq) else {
            return 1;
        };
        let Some(rec) = c.times.get_mut(seq) else {
            return 1;
        };
        if rec.word & clock::TIME_WORD_ACTIVE_MASK == 0 {
            // 激活字门：低 31 位为 0 ⇒ 返 1（不推进）。
            return 1;
        }
        let start = meta.start_ms as i32;
        let len = meta.len_i32();
        let t = rec.time_ms.wrapping_sub(start).wrapping_add(delta);
        let forward = c.rate >= 0.0;
        let (frame, hit) = clock::wrap_frame(t, len, meta.looping(), forward);
        let mut callback = false;
        if meta.non_looping {
            if hit {
                // 命界 ⇒ +4 置 bit31、钳 [0, len]；首次命界（bit31 原为清）才回调。
                callback = rec.word & clock::TIME_WORD_ENDED == 0;
                rec.word |= clock::TIME_WORD_ENDED;
            } else {
                rec.word &= !clock::TIME_WORD_ENDED;
            }
        } else {
            callback = hit;
        }
        rec.time_ms = start.wrapping_add(frame);
        if callback && !self.queue_tail(media) {
            // 端回调中止 ⇒ 回绕核返 0 ⇒ 推进核返 0 ⇒ 该帧 Draw 返回 0。
            return 0;
        }
        1
    }

    /// 队尾推进体 `FUN_6f183970`（A10 pins；G1–G4、G12／G13）。返回假＝保持门关的早返（回调返回 0）。
    fn queue_tail(&mut self, media: &UnitMedia) -> bool {
        // 先过保持门：vt[0x68]()（[精灵+0x6c]!=0）非零且 vt[0x6c]() 为零 ⇒ 直接返回（eax=0）。
        if !self.hold_gate_open {
            return false;
        }
        // 序列字 ≤ −1（0xffff／0xfffe）⇒ 不动。
        let Some(seq) = self.seq() else {
            return true;
        };
        let looping = media.get(seq).is_some_and(UnitSeqMeta::looping);
        if looping {
            // 循环序列在自己的回绕帧：队深 >1 ⇒ 弹头；队深 ≤1 ⇒ 重选、自区间起点重起。两者皆序列字 0xfffe＋通知 −1。
            if self.records.len() > 1 {
                self.records.remove(0);
            }
            self.seq_word = SEQ_WORD_PENDING;
            self.notify(-1);
        } else if !self.records.is_empty()
            && (self.records[0].flags & ring::FLAG_POP_AT_END != 0 || self.records.len() > 1)
        {
            // 非循环命界：记录旗 0x400 或队深 >1 ⇒ 弹头接后继。
            self.records.remove(0);
            self.seq_word = SEQ_WORD_PENDING;
            self.notify(-1);
        } else if let Some(head) = self.records.first_mut() {
            // 队深 ≤1 且无 0x400 ⇒ 打滞留标、停在末帧。
            head.flags |= ring::RECORD_FLAG_COMPLETED_HOLD;
        }
        true
    }
}
