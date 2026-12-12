//! 屏 22 `CLoadingPlayerSlot` 玩家槽带（E-0287 增补 E-0287D 消费；屏 1 CLoading 宿主）。
//!
//! ①定位：屏 1 `CLoading` 槽55 `FUN_6f2bd430` 尾段按 `FUN_6f2eb0a0` 建玩家槽数组带，
//! 逐槽 `FUN_6f2ddcc0` 填装行（行＝`CLoadingPlayerSlot` 实例 0x17c，E-0013）；行内四子
//! 帧由行槽55 `FUN_6f2bda00` 按行玩家 id 粗键绑定；每帧 `FUN_6f2e7960` 消费就绪字节流，
//! 命中行 `[+0x178]` 即置就绪高亮。本模块落「四站绑定 + 数组带构造/填装 + 就绪消费 +
//! 释放分工」四段，不含进度值与计时器。
//!
//! ②证据锚：E-0287 增补事实⑤–⑪（`docs/evidence/e0287.md`；摘要
//! `evidence/summaries/e0287d-screen22-band.txt` 122/122 PASS 双跑同哈希；raw
//! `evidence/raw/out-20261209072208-e0287d-screen22-band-7x61.json` 的
//! `FUN_6f2ddcc0`/`FUN_6f2e8b10` 伪码＋callers 三投；`FUN_6f2e7960` 伪码在 E-0165-a raw）；
//! E-0165 §B2（屏 1 13 绑定/`+0x1e4` 旗标/数组带字段四件套）；E-0177 极性定案
//! （vt+0xd4=显／vt+0xd0=隐）；E-0163① 两级名字表（外层粗键→名→帧）；E-0124/E-0130
//! `Loading.fdf` 双档语料（顶层独立根 `LoadingPlayerSlot`，6 具名声明）。
//!
//! ③机械转录：偏移、名串、四站序、失败语义（miss 写回不回滚、创建者中止行）、
//! 显隐极性、锚与高度累计（`h-0.001875`）逐条按体级证据；**行高**（`vt[(行+0xb4)]+0x1c`
//! 度量）与**行名字**（`FUN_6f2e8970` 解析链）由调用方显式输入。
//!
//! ④未决（UNRESOLVED，本窗不猜）：
//! 1. `FUN_6f2afc10` 增长量子体未取——`+0x1c8==0` 时容量按「最小所需」承载并置
//!    `quantum_pending` 旗（实际 reserved 大小待证）。
//! 2. 行高度量体（布局 face `vt+0x1c`）未建模——显式输入。
//! 3. 行名字解析链 `FUN_6f2e8970`/`FUN_6f24a890(1)`/`FUN_6f2ddef0`（旗=1 格式化支）
//!    未逐体——名字显式输入，格式化支记 Pending。
//! 4. `vt+0xd8`（行创建中止支 `push 1; call [eax+0xd8]`）语义未证——中止后行帧留在
//!    帧树上，不销毁（不猜槽义）。
//! 5. `+0x25c` bit6 施加对（`FUN_6f2e8a40`）与 `FUN_6f2e88c0`/`FUN_6f3266a0` 未逐体
//!    ——行文本色/旗标字段值不建模。
//! 6. ~~同偏移冲突~~ **已闭合（E-0287 增补二事实⑬同源定谳，12-09 消费窗）**：
//!    E-0271③「标识队列」＝E-0287D「就绪 id 流」＝同一 `+0x1d0` 四元向量，元素=1
//!    字节会话槽号、两写站去重幂等；产品 `glue::loadingpump::LoadingQueue` 的
//!    `u32` 元素模型随证撤销（同窗）。
//! 7. ~~分档门体级未钉~~ **已闭合（增补二事实⑰）**：旗=（对局人数≠活跃队伍数）∨
//!    （观察者>1）；三趟=普通/裁判/观察者（原「封锁趟」勘正=裁判趟）。填装编排见
//!    [`loading_band_fill`]。
//! 8. ~~就绪流真生产方未钉~~ **已闭合（增补二事实⑬）**：双写站=事件观察者路
//!    （`0x4009007b`→槽3 case0）＋槽 11 轮询路（`FUN_6f2d82e0` 门→`FUN_6f30f170`），
//!    同一向量去重 append；本模块 [`LoadingBand::push_ready_identifier`]（观察者路）
//!    与 `glue::loadingpump` 轮询路入口承载。行名字解析链见
//!    [`loading_row_content`]（懒名/AI 基名/宽度分档）。

use super::bind::{bind_row_scoped, BindEvent, FieldDomain};
use super::loading_targets as anchors;
use super::tables::{BindRow, BindTable};
use crate::fdf::cframe::{targets as cftargets, DefNode, FrameArena, FrameId};

// ─────────────────────────
// 屏 22 槽55 四站表（E-0287D 事实①⑤：名→查名→字段→接收类）
// ─────────────────────────

/// 行帧定义名（`FUN_6f0909c0` ECX＝此名；`Loading.fdf` 顶层独立根，E-0287D ⑩）。
pub const NAME_ROW: &str = "LoadingPlayerSlot";
pub const NAME_READY_HIGHLIGHT: &str = "LoadingPlayerSlotReadyHighlight";
pub const NAME_LEVEL: &str = "LoadingPlayerSlotLevel";
pub const NAME_NAME: &str = "LoadingPlayerSlotName";
pub const NAME_RACE: &str = "LoadingPlayerSlotRace";
/// 行内 `BACKDROP` 帧（非查名站；真档里三 `TEXT` 挂其下，E-0287D ⑩ 声明面）。
pub const NAME_BACKDROP: &str = "LoadingPlayerSlotBackdrop";

/// 四站字段域（`FUN_6f2bda00` 写站：`[this+off]=查名返回`，E-0287D ①）。
pub const FIELD_READY_HIGHLIGHT: u32 = 0x174;
pub const FIELD_LEVEL: u32 = 0x168;
pub const FIELD_NAME: u32 = 0x16c;
pub const FIELD_RACE: u32 = 0x170;

/// 屏 22 槽55 `FUN_6f2bda00`（E-0287 事实①：vtable 0x6f983570 槽55）。
pub const PLAYER_SLOT_SLOT55_VA: u32 = 0x6f2b_da00;
/// 行填装体 `FUN_6f2ddcc0`（E-0287D ④/⑧：`FUN_6f2e8b10` callers 之一）。
pub const HIGHLIGHT_CALLER_BUILD: u32 = 0x6f2d_dcc0;
/// 就绪高亮体 `FUN_6f2e8b10(v)`（v!=0→`[+0x174]` vt+0xd4 显／v==0→vt+0xd0 隐）。
pub const READY_HIGHLIGHT_BODY: u32 = 0x6f2e_8b10;
/// 行 `+0x178` 玩家 id（就绪流匹配键，E-0287D ⑤⑧）。
pub const OFF_ROW_PLAYER_ID: u32 = anchors::SLOT_PLAYER_ID;

/// 帧显隐虚槽（E-0177 定案：0xd4=显示／0xd0=隐藏；E-0287D ⑥ 同向）。
pub const VT_HIDE: usize = 0xd0;
pub const VT_SHOW: usize = 0xd4;

/// 行间距修正量（`FUN_6f2ddcc0` 尾：`y -= h-0.001875`／`acc += h-0.001875`）。
pub const ROW_SPACING: f32 = 0.001875;

/// 屏 22 槽55 四行表（原序 ReadyHighlight→Level→Name→Race；四项零事件注册——
/// E-0102 [22] `registrations=&[]`，本表 `event` 全 `None`）。
pub const PLAYER_SLOT_TABLE: BindTable = BindTable {
    index: 22,
    class: "CLoadingPlayerSlot",
    slot55_va: PLAYER_SLOT_SLOT55_VA,
    rows: &[
        BindRow::Fixed {
            name: NAME_READY_HIGHLIGHT,
            event: None,
            field: Some(FIELD_READY_HIGHLIGHT),
            kind: "HIGHLIGHT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: NAME_LEVEL,
            event: None,
            field: Some(FIELD_LEVEL),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: NAME_NAME,
            event: None,
            field: Some(FIELD_NAME),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: NAME_RACE,
            event: None,
            field: Some(FIELD_RACE),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
    ],
};

// ─────────────────────────
// 事件面
// ─────────────────────────

/// 三趟填装（E-0287D ⑦＋增补二事实⑰ 定谳：普通／裁判／观察者——R149 的
/// 「封锁」承载名随勘正③更名 `Referee`，趟义=`[player+0x2a8]`≠0）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BandPass {
    Ordinary,
    Referee,
    Observer,
}

/// 就绪显来源（建时 `+0x268==1` 或就绪流广播）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighlightSource {
    /// `FUN_6f2ddcc0` 建时支（槽记录 `+0x268==1`）。
    BuildReady,
    /// `FUN_6f2e7960` 就绪流第 `index` 字节命中。
    ReadyStream { index: u32 },
}

/// 槽带事件（构造/填装/就绪/释放全序；执行方锚见各变体）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BandEvent {
    /// 行对象已建（`FUN_6f0909c0` 返回 0x17c 行；父＝容器 `+0x1b8`）。
    RowCreated {
        player_id: u8,
        pass: BandPass,
        frame: u32,
    },
    /// 四站挂接成功一例（名→字段→帧；引用计数 ++／旧值 -- 同 `bind_row`）。
    SubframeBound {
        player_id: u8,
        name: &'static str,
        field: u32,
        frame: u32,
    },
    /// 查名未命中（miss 返回 0 原样写回、不回滚；创建者据此中止行）。
    SubframeMissed { player_id: u8, name: &'static str },
    /// 行创建中止（槽55 ret 0；不入 `+0x1c4` 数组，行帧留树）。
    RowAborted {
        player_id: u8,
        frame: u32,
        missing: usize,
    },
    /// 成功尾虚调：`[+0x174]` vt+0xd0——置隐藏位（行初始未就绪）。
    ReadyHighlightHidden { player_id: u8, frame: u32 },
    /// 就绪显：`FUN_6f2e8b10(1)` → `[+0x174]` vt+0xd4（清位＋call 槽25）。
    ReadyHighlightShown {
        player_id: u8,
        frame: u32,
        source: HighlightSource,
    },
    /// 容量扩容（`+0x1bc`；量子 `+0x1c8` 向上取整；量子源未取时按最小所需承载）。
    CapacityGrown {
        from: u32,
        to: u32,
        quantum_pending: bool,
    },
    /// 带构造头预留（`FUN_6f2eb0a0` 首段：清点前三元清零→释放旧块→目标=计数
    /// (+0x1c0)+0xc 固定余量，容量不足即 `FUN_6f2df750` reserve——增补二事实⑦；
    /// 摘要 §7.S8 扩容桩一站）。
    ConstructionReserved { target: u32 },
    /// 就绪流去重后 append 一字节（增补二事实⑬：两写站同路；`slot_byte`=转换
    /// 出参槽号，miss `0xff` 同路承载——append 侧特判未逐支，见模块头未决）。
    ReadyAppended { slot_byte: u8 },
    /// 就绪流去重跳过（同槽号字节已在流内——事实⑬「同事件双路由不重复 append」）。
    ReadyDeduped { slot_byte: u8 },
    /// 就绪消费完成（游标 `+0x1cc` 推进至计数 `+0x1d4`）。
    ReadyConsumed { from: u32, to: u32 },
    /// 门 `+0x1e4≠0`（自定义装载屏资产在场路）：游标保留、零广播。
    ReadyGateClosed { cursor: u32, count: u32 },
    /// 持有者清空 `FUN_6f2b1190`（free 数组＋`+0x1bc/+0x1c0/+0x1c4` 三元清零）。
    Cleared { rows: usize },
    /// CLoading 删除析构 `FUN_6f2ab620` 两 tag 释放（`+0x1d8` 'E_'／`+0x1c4`）。
    Released { rows: usize, stream_bytes: usize },
    /// 带已释放后再用（结构化拒绝，不静默）。
    UseAfterRelease,
}

// ─────────────────────────
// 行与带
// ─────────────────────────

/// 输入玩家记录（槽记录侧显式输入；对应原版 `param_1` 槽记录）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerRecord {
    /// 槽记录 `+0x30` 玩家 id（＝行粗键＝就绪流元素）。
    pub player_id: u8,
    /// 槽记录 `+0x268==1`：建时即就绪高亮（E-0287D ⑧）。
    pub ready_at_build: bool,
    /// 行名字（`FUN_6f2e8970` 输入侧；解析链未逐体，缺省 `None`＝不建模文本）。
    pub display_name: Option<String>,
}

impl PlayerRecord {
    pub fn new(player_id: u8) -> Self {
        Self {
            player_id,
            ready_at_build: false,
            display_name: None,
        }
    }

    pub fn ready_at_build(mut self, ready: bool) -> Self {
        self.ready_at_build = ready;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.display_name = Some(name.to_string());
        self
    }
}

/// 一行玩家槽（`CLoadingPlayerSlot` 实例；字段四站＋显隐态＋锚/高）。
#[derive(Debug, Clone, PartialEq)]
pub struct LoadingSlotRow {
    pub player_id: u8,
    pub pass: BandPass,
    /// 行对象（`FUN_6f2a7bb0` ctor；vtable [`anchors::PLAYER_SLOT_VT`]）。
    pub frame: FrameId,
    /// 行字段域（`+0x174/+0x168/+0x16c/+0x170`）。
    pub fields: FieldDomain,
    /// `+0xb0` bit0 取反面（E-0287D ⑥ 机制：置位=隐）。
    pub highlight_visible: bool,
    /// 锚 y（`FUN_6f0bd8a0` 第五实参＝累计 y 当前值）。
    pub y: f32,
    /// 行高（显式输入；原版＝`vt[(行+0xb4)]+0x1c`）。
    pub height: f32,
    /// 行名字（显式输入）。
    pub display_name: Option<String>,
}

impl LoadingSlotRow {
    pub fn field(&self, offset: u32) -> Option<FrameId> {
        self.fields.get(offset)
    }

    pub fn ready_highlight(&self) -> Option<FrameId> {
        self.field(FIELD_READY_HIGHLIGHT)
    }
}

/// 玩家槽带宿主（CLoading 属主；字段偏移见 [`anchors`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct LoadingBand {
    /// `+0x1b8` 容器帧（屏 1 `LoadingMeleePlayerContainer`）。
    container: Option<FrameId>,
    /// `+0x1c4` 指针数组／`+0x1c0` 计数（模型以行表承载）。
    pub rows: Vec<LoadingSlotRow>,
    /// `+0x1bc` 容量。
    pub capacity: u32,
    /// `+0x1c8` 增长量子（0＝原版走 `FUN_6f2afc10`，体未取）。
    pub growth_quantum: u32,
    /// `+0x1cc` 就绪游标。
    pub cursor: u32,
    /// `+0x1d8` 就绪 id 字节流（`+0x1d4` 计数＝`ready.len()`）。
    ready: Vec<u8>,
    /// 累计 y（`*param_2`）。
    pub y: f32,
    /// 累计高（`*param_3`；尾段 `FUN_6f0bd7c0` 重设容器高）。
    pub height_acc: f32,
    released: bool,
    pub log: Vec<BandEvent>,
}

impl LoadingBand {
    /// 建带（`FUN_6f2eb0a0` 清点前三元清零态：`+0x1bc/+0x1c0/+0x1c4`）。
    pub fn new(container: Option<FrameId>) -> Self {
        Self {
            container,
            rows: Vec::new(),
            capacity: 0,
            growth_quantum: 0,
            cursor: 0,
            ready: Vec::new(),
            y: 0.0,
            height_acc: 0.0,
            released: false,
            log: Vec::new(),
        }
    }

    pub fn container(&self) -> Option<FrameId> {
        self.container
    }

    pub fn ready_count(&self) -> u32 {
        self.ready.len() as u32
    }

    pub fn is_released(&self) -> bool {
        self.released
    }

    pub fn row_of(&self, player_id: u8) -> Option<&LoadingSlotRow> {
        self.rows.iter().find(|r| r.player_id == player_id)
    }

    /// 填装一行（`FUN_6f2ddcc0` 全序）。
    ///
    /// 序：建行（`FUN_6f0909c0`，父＝容器）→ push_back（`+0x1bc` 容量门/量子向上取整
    /// →`FUN_6f2df750`）→ 四站绑定（粗键＝行玩家 id）→ 全部命中才入数组并走成功尾
    /// 虚调 `vt+0xd0`（隐）→ `+0x268==1` 再 `FUN_6f2e8b10(1)`（显）→ 锚
    /// `FUN_6f0bd8a0` 与 `h-0.001875` 高度累计。
    ///
    /// 任一项缺：四站已命中项照常写回（miss=0 不回滚），`RowAborted` 后不入数组，
    /// 行帧留树（`vt+0xd8` 槽义未证）。
    pub fn append_row(
        &mut self,
        arena: &mut FrameArena,
        pass: BandPass,
        record: &PlayerRecord,
        row_height: f32,
    ) -> Vec<BandEvent> {
        self.append_row_with_def(arena, pass, record, row_height, None)
    }

    /// 同 [`Self::append_row`]，行子树按给定 FDF 定义树投影建入（`Some`＝真实
    /// `Loading.fdf` 顶层 `LoadingPlayerSlot` 子树；`None`＝[`binding_station_def`]
    /// 四站投影）。
    ///
    /// 原版行＝按 FDF 定义仿制（6 具名声明：root＋HIGHLIGHT＋BACKDROP＋3 TEXT），
    /// 四查名不含 Backdrop（E-0287D ⑩）；缺声明即 miss → 行创建中止。
    pub fn append_row_with_def(
        &mut self,
        arena: &mut FrameArena,
        pass: BandPass,
        record: &PlayerRecord,
        row_height: f32,
        row_def: Option<&DefNode>,
    ) -> Vec<BandEvent> {
        if self.released {
            return vec![BandEvent::UseAfterRelease];
        }
        let mut out = Vec::new();
        let coarse = u32::from(record.player_id);
        // 行对象：CLoadingPlayerSlot ctor（vtable 0x6f983570，E-0287 事实①）。
        let row_frame = arena.frame_new(
            self.container,
            0,
            0,
            anchors::PLAYER_SLOT_VT,
            cftargets::CFRAME_VT_SUB,
            Some(NAME_ROW),
        );
        arena.body_mut(row_frame).fdf_kind = Some(NAME_ROW.to_string());
        out.push(BandEvent::RowCreated {
            player_id: record.player_id,
            pass,
            frame: row_frame.0,
        });
        // 行子树建入（FDF 投影／四站投影）＋粗键登记（E-0287D 事实⑥ 每行名空间）。
        let fallback;
        let def = match row_def {
            Some(d) => d,
            None => {
                fallback = binding_station_def();
                &fallback
            }
        };
        instantiate_children(arena, row_frame, coarse, def);
        let expanded: Vec<_> = PLAYER_SLOT_TABLE
            .rows
            .iter()
            .flat_map(|r| r.expand())
            .collect();
        // push_back 容量门（`+0x1bc` < 计数+1）。
        let needed = self.rows.len() as u32 + 1;
        if self.capacity < needed {
            let from = self.capacity;
            let quantum_pending = self.growth_quantum == 0;
            let mut target = needed;
            if !quantum_pending {
                let q = self.growth_quantum;
                if needed % q != 0 {
                    target = needed + (q - needed % q);
                }
            }
            self.capacity = target;
            out.push(BandEvent::CapacityGrown {
                from,
                to: target,
                quantum_pending,
            });
        }
        // 四站绑定（粗键＝行玩家 id；E-0287D 事实⑥ 每行独立名空间）。
        let mut fields = FieldDomain::new();
        let mut missing = 0usize;
        for row in &expanded {
            let label = row
                .field
                .and_then(field_name)
                .expect("四站字段全在静态名域（表即本模块常量）");
            let step = bind_row_scoped(&mut fields, arena, row, false, coarse);
            for e in step {
                match e {
                    BindEvent::FieldAttached { offset, frame, .. } => {
                        out.push(BandEvent::SubframeBound {
                            player_id: record.player_id,
                            name: label,
                            field: offset,
                            frame,
                        })
                    }
                    BindEvent::NameMissed { .. } => {
                        missing += 1;
                        out.push(BandEvent::SubframeMissed {
                            player_id: record.player_id,
                            name: label,
                        });
                    }
                    _ => {}
                }
            }
        }
        let highlight = fields.get(FIELD_READY_HIGHLIGHT);
        if missing > 0 {
            out.push(BandEvent::RowAborted {
                player_id: record.player_id,
                frame: row_frame.0,
                missing,
            });
            return out;
        }
        // 成功尾虚调：隐藏 ReadyHighlight（行初始未就绪；E-0287D ⑥ 裁决）。
        let mut visible = false;
        if let Some(frame) = highlight {
            out.push(BandEvent::ReadyHighlightHidden {
                player_id: record.player_id,
                frame: frame.0,
            });
            // 建时就绪支（槽记录 +0x268==1）→ FUN_6f2e8b10(1)。
            if record.ready_at_build {
                visible = true;
                out.push(BandEvent::ReadyHighlightShown {
                    player_id: record.player_id,
                    frame: frame.0,
                    source: HighlightSource::BuildReady,
                });
            }
        }
        // 锚（`FUN_6f0bd8a0(0, 容器+0xb4, 0,0, 累计y, 1)`）与高度累计。
        let y = self.y;
        let step = row_height - ROW_SPACING;
        self.y -= step;
        self.height_acc += step;
        self.rows.push(LoadingSlotRow {
            player_id: record.player_id,
            pass,
            frame: row_frame,
            fields,
            highlight_visible: visible,
            y,
            height: row_height,
            display_name: record.display_name.clone(),
        });
        out
    }

    /// 带构造头预留（`FUN_6f2eb0a0` 首段，增补二事实⑦）：三元清零→释放旧块→
    /// 目标=`+0x1c0` 计数+0xc 固定余量，容量不足即 reserve（摘要 §7.S8 扩容桩
    /// 一站）。返回预留事件；容量已达目标则 `None`。
    pub fn construction_reserve(&mut self) -> Option<BandEvent> {
        if self.released {
            return Some(BandEvent::UseAfterRelease);
        }
        let target = self.rows.len() as u32 + 0xc;
        if self.capacity < target {
            self.capacity = target;
            return Some(BandEvent::ConstructionReserved { target });
        }
        None
    }

    /// 就绪流追加（生产方写 `+0x1d4`/`+0x1d8` 的显式入口）。
    ///
    /// 去重幂等（增补二事实⑬：两写站同路「槽号去重后字节 append」；R149 的
    /// 直 extend 承载随证勘正）——同槽号字节已在流内即跳过。
    pub fn push_ready(&mut self, ids: &[u8]) -> u32 {
        if self.released {
            return self.ready_count();
        }
        for &id in ids {
            if !self.ready.contains(&id) {
                self.ready.push(id);
            }
        }
        self.ready_count()
    }

    /// 就绪流 append 一字节（去重；两写站共用原语——事实⑬）。`None`＝带已释放。
    pub fn append_ready_identifier(
        &mut self,
        record: &super::ready_route::PumpRecordHashRow,
        identifier: u8,
    ) -> Option<BandEvent> {
        if self.released {
            return None;
        }
        let slot_byte = super::ready_route::convert_ready_identifier(record, identifier);
        if self.ready.contains(&slot_byte) {
            Some(BandEvent::ReadyDeduped { slot_byte })
        } else {
            self.ready.push(slot_byte);
            Some(BandEvent::ReadyAppended { slot_byte })
        }
    }

    /// 就绪流观察者路入口（槽3 case0 `FUN_6f2da460` 全序，增补二事实⑬）：标识
    /// 字节→`FUN_6f30e020` 换槽号→去重 append→投递（`FUN_6f2e7960` 广播）。
    ///
    /// `gate`＝`+0x1e4` 地图自带装载屏在场旗（非 0＝投递门关，游标保留——广播
    /// 支 [`Self::consume_ready`] 同门）；`record`＝泵记录哈希行（会话侧显式
    /// 输入，见 [`super::ready_route`]）。返回 append＋广播两级事件。
    pub fn push_ready_identifier(
        &mut self,
        record: &super::ready_route::PumpRecordHashRow,
        identifier: u8,
        gate: u32,
    ) -> Vec<BandEvent> {
        if self.released {
            return vec![BandEvent::UseAfterRelease];
        }
        let mut out = Vec::new();
        if let Some(ev) = self.append_ready_identifier(record, identifier) {
            out.push(ev);
        }
        out.extend(self.consume_ready(gate));
        out
    }

    /// 就绪消费（`FUN_6f2e7960` 全序）。
    ///
    /// 门 `+0x1e4==0` ∧ 计数 `+0x1d4≠0` ∧ 游标 `+0x1cc<+0x1d4` 全过才逐字节广播；
    /// 每字节遍历全部行，行 `+0x178` 命中即 `FUN_6f2e8b10(1)`；收尾游标＝计数
    /// （不重复广播）。门关保留游标。
    ///
    /// `custom_present_gate`＝`+0x1e4`（自定义装载屏资产在场旗标，E-0165 §B2——
    /// 非 0 即自定义/战役路，`FUN_6f2d82e0` 槽 11 同门跳过本消费）。
    pub fn consume_ready(&mut self, custom_present_gate: u32) -> Vec<BandEvent> {
        if self.released {
            return vec![BandEvent::UseAfterRelease];
        }
        let count = self.ready_count();
        if custom_present_gate != 0 {
            return vec![BandEvent::ReadyGateClosed {
                cursor: self.cursor,
                count,
            }];
        }
        if count == 0 || self.cursor >= count {
            return Vec::new();
        }
        let from = self.cursor;
        let mut out = Vec::new();
        let mut idx = from;
        while idx < count {
            let id = self.ready[idx as usize];
            for row in self.rows.iter_mut() {
                if row.player_id != id {
                    continue;
                }
                let Some(frame) = row.fields.get(FIELD_READY_HIGHLIGHT) else {
                    continue;
                };
                row.highlight_visible = true;
                out.push(BandEvent::ReadyHighlightShown {
                    player_id: row.player_id,
                    frame: frame.0,
                    source: HighlightSource::ReadyStream { index: idx },
                });
            }
            idx += 1;
        }
        self.cursor = count;
        out.push(BandEvent::ReadyConsumed { from, to: count });
        out
    }

    /// 持有者清空（`FUN_6f2b1190`：free [X+8]＋三元 +0x1bc/+0x1c0/+0x1c4 清零）。
    ///
    /// 行对象归帧树（容器子帧），本带只放弃引用——不销毁帧。
    pub fn clear(&mut self) -> Vec<BandEvent> {
        let rows = self.rows.len();
        self.rows.clear();
        self.capacity = 0;
        self.cursor = 0;
        vec![BandEvent::Cleared { rows }]
    }

    /// 带删除（`FUN_6f2ab620` 删除析构两 tag：`+0x1d8` 流 'E_' ＋ `+0x1c4` 数组）。
    ///
    /// 之后本带报废（再用＝[`BandEvent::UseAfterRelease`]）；行帧仍由帧树销毁。
    pub fn release(&mut self) -> Vec<BandEvent> {
        if self.released {
            return vec![BandEvent::UseAfterRelease];
        }
        let rows = self.rows.len();
        let stream_bytes = self.ready.len();
        self.clear();
        self.ready.clear();
        self.released = true;
        vec![BandEvent::Released { rows, stream_bytes }]
    }
}

fn field_name(offset: u32) -> Option<&'static str> {
    match offset {
        FIELD_READY_HIGHLIGHT => Some(NAME_READY_HIGHLIGHT),
        FIELD_LEVEL => Some(NAME_LEVEL),
        FIELD_NAME => Some(NAME_NAME),
        FIELD_RACE => Some(NAME_RACE),
        _ => None,
    }
}

/// 行子树投影（缺 FDF 源时的行子树形状）：与生效档 `Loading.fdf` 顶层
/// `LoadingPlayerSlot` 子树**同构**——root 两直接子帧（`ReadyHighlight`＋`Backdrop`），
/// 三 `TEXT`（Level/Name/Race）挂 `Backdrop` 下（真档嵌套形，实测于生效档编译树，
/// 见 `tests/slot55_loading_band_e0287d::projection_matches_effective_fdf_shape`）；
/// 四查名站名序仍为 ReadyHighlight→Level→Name→Race。Backdrop 非查名站，只作父帧。
pub fn binding_station_def() -> DefNode {
    let leaf = |offset: u32, kind: &str| DefNode {
        fdf_kind: Some(kind.to_string()),
        name: field_name(offset).map(str::to_string),
        children: Vec::new(),
        tree_id: None,
    };
    DefNode {
        fdf_kind: Some("FRAME".to_string()),
        name: Some(NAME_ROW.to_string()),
        children: vec![
            leaf(FIELD_READY_HIGHLIGHT, "HIGHLIGHT"),
            DefNode {
                fdf_kind: Some("BACKDROP".to_string()),
                name: Some(NAME_BACKDROP.to_string()),
                children: vec![
                    leaf(FIELD_LEVEL, "TEXT"),
                    leaf(FIELD_NAME, "TEXT"),
                    leaf(FIELD_RACE, "TEXT"),
                ],
                tree_id: None,
            },
        ],
        tree_id: None,
    }
}

/// 定义树投影 → 帧对象子树（`FUN_6f071cf0` 装载侧的建入形：命名帧登记在行粗键下）。
///
/// Layer 声明折叠（E-0116：Layer 非 CFrame——子提升挂最近帧祖先）。
fn instantiate_children(arena: &mut FrameArena, parent: FrameId, coarse: u32, node: &DefNode) {
    for child in &node.children {
        let Some(kind) = child.fdf_kind.as_deref() else {
            instantiate_children(arena, parent, coarse, child);
            continue;
        };
        let Some(name) = child.name.as_deref() else {
            continue;
        };
        let id = arena.frame_new(
            Some(parent),
            0,
            0,
            cftargets::CFRAME_VT_MAIN,
            cftargets::CFRAME_VT_SUB,
            Some(name),
        );
        arena.body_mut(id).fdf_kind = Some(kind.to_string());
        arena.register_child_name_scoped(coarse, name, id);
        instantiate_children(arena, id, coarse, child);
    }
}
