//! 岸波 MDX 精灵条目链、逐帧推进与五类渲染树队列
//! （E-0300 增补十三 A–G 节消费·w44⑯ W17-W 写码窗；零新 REA job）。
//!
//! # 证据契约（Game.dll `e04d1716…`；摘要 `evidence/summaries/e0300-w16-shore-ribb-static.txt`，
//! sha256 `785c1c17…`，`PASS=123 / FAIL=0`）
//!
//! | 体 | 式与语义 | 本层转录 |
//! |---|---|---|
//! | `FUN_6f718780`→`6f731b10` | 岸波槽→`0x14` 条目 `{sprite_id, x, y, z, h}`；模型名空串跳过、非空仅作失败日志（`WESTRING_ERROR_NOFILE @0x6fa594d0`），精灵实例走默认模型 `0x6fb66e34`（`6f12a3c0(NULL)`）；经 `6f12fa50` 装序列回调 `6f743c40`（播完重播 `"stand"`）；追加体按粒度向上取整扩容并清 `+4/+8/+0xc` | [`ShoreSpriteEntry`]·[`ShoreEntryContainer`]·[`ShoreSpriteSlot`]·[`plan_shore_sprite_entry`] |
//! | `FUN_6f715110`→`6f12ef70`/`6f7231a0`/`6f12f270` | `steps = trunc(dt * 1000.0)` 毫秒整数步；先步进模型动画 `6f77a360`（返回 `false` 立即早退视为未完成）再判 `+0x94 bit4 (0x10)` 门并递归子节点/事件表；网格采样 `6f7231a0` 按 1/128 定点半值取偶（`65536.0` 偏置 `>>7`）返 18 位格值或越界 `-1`；高度解码 `0.25*((v>>9)&0x3FFF)-2048+water_h+extra_h+0.1` 写 `entry.z`；变换写入口 `6f12f270` 透传两未知标量不猜 | [`shore_steps_ms`]·[`shore_grid_cell_axis`]·[`sample_shore_grid`]·[`decode_shore_height`]·[`step_sprite_anim_tree`]·[`tick_shore_sprite_slots`] |
//! | `FUN_6f713c20`→`6f139190`→`6f137af0` | `6f721d60` 守卫后双层循环槽→`0x14` 条目逐条入 `6f139190`；先发 pass 0 主（`6f1375c0`），判 `bit4` 后依次发 pass 1（`0x68`）/pass 2（`0x4`）/pass 3（`0x164` RIBB）/pass 4（`0x24` 事件）＋子节点递归，统一经 `6f137af0` 按距观察点距离平方排入渲染队列（`0x18` 条目） | [`RenderQueueCategory`]·[`RenderQueueEntry`]·[`SpriteRenderNode`]·[`submit_sprite_render_tree`]·[`submit_shore_sprite_slots`] |
//!
//! # 边界（如实，不猜）
//!
//! - `FUN_6f77a360`（模型动画步进内部）与 `FUN_6f12e120`（两标量 `a4`/`a5` 物理语义）属增补十三
//!   待桥复核项：消费侧分别以显式步进回调与原样透传字段承载，不猜其内部逻辑。
//!
//! # 岸波模型名上游拼径链（E-0134 增补 AUDIO-EV22①②③＋AUDIO-EV23②③ 消费注记·2026-12-16）
//!
//! 本层 [`plan_shore_sprite_entry`]/[`ShoreSpriteCreation`] 的 `model_path` 即上游串列组装载链
//! 产物；链本体（CWaterDB 行串列组两体）不在本层建模（注记级对齐·零行为）：
//!
//! - **装载环（AUDIO-EV22③）**：`Water.slk` 行装载尾段 `FUN_6f719230` 三组环（站 0x6f7193fd/06/
//!   14/21/3e/52/57/61）→ **行 `+0x184`＝三组计数、`+0x190`＝三组串基（`0x104`/串·`0x208`/组）**
//!   ＝组序 shoreS/shoreOC/shoreIC。
//! - **组计数取值体 `FUN_6f6e4e20`（AUDIO-EV22①）**：组 i→Var 列三臂 **`col_Var(i)=23+2i`**
//!   （shoreSVar/shoreOCVar/shoreICVar）尾跳行 vt 槽 6 整数取值体 `FUN_6f6cf0f0`。
//! - **组串取值体 `FUN_6f6e4d10`（AUDIO-EV22②）**：`j==-1` 臂→`FUN_6f704ee0(0,计数)` 随机变体
//!   （MSVCR120!`rand()%range+lo`）；vt 槽 5 `FUN_6f6d0d30` 取 **col 21 `shoreDir`** 前缀；File 列
//!   **`col_File(i)=22+2i`**（shoreSFile/shoreOCFile/shoreICFile）；尾 **Storm!Ordinal_578**
//!   （thunk 0x6f1205d4·站 0x6f6e4dd7）组装第 j 个精灵路径。
//! - **真拼径真形（AUDIO-EV23② 勘误候选）**：fmt 常量 `0x6fa5308c` 字节钉 `b'%s\%s\%s%1d%s\0'`
//!   （EV22② 引文 `'%s\%s\%s'` 为截写·j 与 `'.mdl'` 为格式消费位）＝真拼径
//!   **{shoreDir}\{File}\{File}{j}.mdl**（j∈[0,Var)＝Var 列计数即 j 域上界）；旁证常量
//!   `0x6fa53070`='waterID'／`0x6fa53078`='TerrainArt\Water'。
//! - **语料可达性（AUDIO-EV23③）**：真形四组 .mdx 全命中（`Shoreline0`/`ShorelineOutsideCorner0`/
//!   `ShorelineInsideCorner0`→war3.mpq；`OutlandShoreline0`→War3X.mpq）·.mdl 形零命中＝**语料存
//!   .mdx**；Var=1 边界互证（j=1 零命中）。本层空 `model_path` 跳过＝上游 `[name]==0` 臂；按名
//!   解析与列位映射见 [`crate::render::terrain_water_table`]。

use crate::render::ribbon::NodeMat3x4;
use crate::render::terrain_cliff_shadow::decode_block_origin;
use crate::render::terrain_water_table::ShoreWaveFlags;

use super::anim_device::{build_sprite_trs_matrix, CNULL_STATUS_GLOBAL_VA, CNULL_STATUS_VFT_VA};
use super::{shore_waves_enabled, SHORE_HALF_CELL};

// ── 地址与常量锚（E-0300 增补十三 A–F） ──

/// `FUN_6f718780`（岸波槽→精灵实例→`0x14` 条目规划体）。
pub const FN_SHORE_SPRITE_PLAN: u32 = 0x6f71_8780;
/// `FUN_6f731b10`（`0x14` 岸波条目数组追加体）。
pub const FN_SHORE_ENTRY_APPEND: u32 = 0x6f73_1b10;
/// `FUN_6f715110`（岸波精灵逐帧推进体）。
pub const FN_SHORE_SPRITE_TICK: u32 = 0x6f71_5110;
/// `FUN_6f713c20`（岸波精灵槽→渲染树提交体）。
pub const FN_SHORE_SPRITE_SUBMIT: u32 = 0x6f71_3c20;
/// `FUN_6f7231a0`（世界坐标→1/128 半值取偶格采样体）。
pub const FN_SHORE_GRID_SAMPLE: u32 = 0x6f72_31a0;
/// `FUN_6f12a3c0`（精灵实例创建；岸波调用点压 `0` 走默认模型）。
pub const FN_SPRITE_CREATE: u32 = 0x6f12_a3c0;
/// `FUN_6f12fa50`（安装精灵序列结束回调→尾跳 `6f778410`）。
pub const FN_SPRITE_SET_ANIM_CB: u32 = 0x6f12_fa50;
/// `FUN_6f743c40`（岸波序列结束回调：重播 `"stand"`）。
pub const FN_SHORE_STAND_CALLBACK: u32 = 0x6f74_3c40;
/// `FUN_6f12ef70`（精灵动画树逐帧步进体）。
pub const FN_SPRITE_ANIM_TREE: u32 = 0x6f12_ef70;
/// `FUN_6f77a360`（模型动画步进体；内部待桥复核）。
pub const FN_MODEL_ANIM_STEP: u32 = 0x6f77_a360;
/// `FUN_6f12f270`（精灵变换写入口→`6f12e120`→`6f12f0a0`）。
pub const FN_SPRITE_SET_XFORM: u32 = 0x6f12_f270;
/// `FUN_6f12e120`（变换基矩阵生成体；两标量语义待桥复核）。
pub const FN_SPRITE_XFORM_BASIS: u32 = 0x6f12_e120;
/// `FUN_6f139190`（精灵五类渲染树遍历提交体）。
pub const FN_SPRITE_RENDER_TREE: u32 = 0x6f13_9190;
/// `FUN_6f1375c0`（渲染树 pass 0 主提交体）。
pub const FN_RENDER_PASS0_MAIN: u32 = 0x6f13_75c0;
/// `FUN_6f137540`（渲染树 pass 1，步长 `0x68`）。
pub const FN_RENDER_PASS1_0X68: u32 = 0x6f13_7540;
/// `FUN_6f1374c0`（渲染树 pass 2，步长 `0x4`）。
pub const FN_RENDER_PASS2_0X04: u32 = 0x6f13_74c0;
/// `FUN_6f137790`（渲染树 pass 3，步长 `0x164` RIBB 发射器）。
pub const FN_RENDER_PASS3_RIBB: u32 = 0x6f13_7790;
/// `FUN_6f137460`（渲染树 pass 4，步长 `0x24` 事件节点）。
pub const FN_RENDER_PASS4_EVENT: u32 = 0x6f13_7460;
/// `FUN_6f137af0`（按类别＋距离平方入渲染队列，`0x18` 条目）。
pub const FN_RENDER_QUEUE_PUSH: u32 = 0x6f13_7af0;

/// `0x6fb66e34`：`CNullStatus` 空状态对象（E-0300 增补十四勘误②：非默认精灵模型；保留旧常量名兼容）。
pub const DEFAULT_SPRITE_MODEL_GLOBAL_VA: u32 = CNULL_STATUS_GLOBAL_VA;
/// 岸波重播序列字面串（`0x6f95b1a4`）。
pub const STAND_SEQ_NAME: &str = "stand";
/// 岸波条目步长（`0x14` = 20 字节：`{sprite, x, y, z, h}`）。
pub const SHORE_ENTRY_STRIDE: usize = 0x14;
/// `dt` 转毫秒系数（`[0x6f95668c]` = `1000.0`）。
pub const SHORE_DT_TO_MS: f32 = 1000.0;
/// `FUN_6f7231a0` 网格倒数（`[0x6f952108]` = `1/128 = 0.0078125`）。
pub const SHORE_GRID_INV: f32 = 0.0078125;
/// `FUN_6f7231a0` 半格偏置（`[0x6f950d88]` = `0.5`）。
pub const SHORE_GRID_HALF: f32 = 0.5;
/// `FUN_6f7231a0` 1/128 定点半值取偶偏置（`[0x6fa59550]` = `65536.0`，`0x47800000`）。
pub const SHORE_GRID_BIAS: f32 = 65536.0;
/// `FUN_6f715110` 高度解码偏置（`[0x6fa59548]` = `6144.0`）。
pub const SHORE_HEIGHT_BIAS: f32 = 6144.0;
/// `FUN_6f715110` 高度抬升量（`[0x6f96fc34]` = `0.1f`）。
pub const SHORE_HEIGHT_EPS: f32 = 0.1;
/// 精灵实例 `+0x94` 可渲染/子树步进门（`bit4 = 0x10`）。
pub const SPRITE_FLAG_RENDERABLE: u32 = 0x10;
/// 子节点表步长（`+0xc8`，`0xc` 字节）。
pub const SPRITE_CHILD_STRIDE: usize = 0xc;
/// 事件表步长（`+0xac`，`0x24` 字节）。
pub const SPRITE_EVENT_STRIDE: usize = 0x24;
/// 渲染树五类子表步长常量。
pub const RENDER_PASS1_STRIDE: usize = 0x68;
pub const RENDER_PASS2_STRIDE: usize = 0x4;
pub const RENDER_PASS3_RIBB_STRIDE: usize = 0x164;
pub const RENDER_PASS4_EVENT_STRIDE: usize = 0x24;
/// 渲染队列记录步长（`FUN_6f137af0`，`0x18` 字节）。
pub const RENDER_QUEUE_ENTRY_STRIDE: usize = 0x18;

// ── 1. 0x14 岸波条目与槽→条目链（FUN_6f718780 → 6f731b10） ──

/// `0x14` 字节岸波精灵条目（`{CSprite* sprite; f32 x, y, z; f32 angle_rad;}`）。
///
/// W18-EV 增补十四勘误①：`+0x10` 为传入 `FUN_6f12f270` 绕 Z 旋转弧度 `angle_rad`（非高度标量 `h`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShoreSpriteEntry {
    /// `+0x00`：精灵实例句柄/标识。
    pub sprite_id: u32,
    /// `+0x04`：世界 X（初始 `decode_origin_x(rec0) + 64.0`）。
    pub x: f32,
    /// `+0x08`：世界 Y（初始 `decode_origin_y(rec0) + 64.0`）。
    pub y: f32,
    /// `+0x0c`：世界 Z（`FUN_6f715110` 逐帧回写解码高度）。
    pub z: f32,
    /// `+0x10`：绕 Z 轴旋转弧度 `angle_rad`（传 `FUN_6f12f270`→`FUN_6f12e120`）。
    pub angle_rad: f32,
}

/// 岸波精灵实例化审计记录（`FUN_6f718780` 建实例＋装回调；W18-EV 增补十四勘误②正名）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShoreSpriteCreation {
    /// 传 `ecx` 进 `FUN_6f12a3c0 → FUN_6f128270` 的真实岸波 MDX 路径（空串跳过）＝上游串列组
    /// 装载链产物（模块头拼径链节＝AUDIO-EV22②③/AUDIO-EV23②③ 消费注记）。
    pub model_path: String,
    /// `6f12a3c0(ecx=model_path, status=NULL)` 缺省落回的 `CNullStatus` 全局地址（`0x6fb66e34`）。
    pub null_status_va: u32,
    /// `CNullStatus` 虚表地址（`0x6f96176c`）。
    pub null_status_vtbl_va: u32,
    /// 经 `6f12fa50` 安装的序列回调地址（`0x6f743c40`）。
    pub anim_callback: u32,
    /// 序列回调重播的序列名（`"stand"`）。
    pub replay_sequence: &'static str,
}

/// `FUN_6f731b10`：`0x14` 字节岸波条目容器（头 `{cap, used, grow}`）。
#[derive(Debug, Clone, PartialEq)]
pub struct ShoreEntryContainer {
    /// `+0x00`：当前容量。
    pub cap: usize,
    /// `+0x04`：已用条目数。
    pub used: usize,
    /// `+0x0c`：扩容粒度（按粒度向上取整，至少 1）。
    pub grow: usize,
    /// `+0x08`：底层槽数组（前 `used` 项有效）。
    pub entries: Vec<ShoreSpriteEntry>,
}

impl ShoreEntryContainer {
    /// 构造指定初始容量与增长粒度的岸波条目容器。
    pub fn new(cap: usize, grow: usize) -> Self {
        Self {
            cap,
            used: 0,
            grow: grow.max(1),
            entries: vec![
                ShoreSpriteEntry {
                    sprite_id: 0,
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                    angle_rad: 0.0,
                };
                cap
            ],
        }
    }

    /// `FUN_6f731b10`：若 `used + 1 > cap` 按粒度向上取整扩容；分配新槽并把 `+4/+8/+0xc` 清零，
    /// 返回可写槽引用（调用方写入 `sprite_id`、`x/y/z`、`angle_rad`）。
    pub fn append_slot(&mut self) -> &mut ShoreSpriteEntry {
        let needed = self.used + 1;
        if needed > self.cap {
            let grain = self.grow.max(1);
            let new_cap = needed.div_ceil(grain) * grain;
            self.entries.resize(
                new_cap,
                ShoreSpriteEntry {
                    sprite_id: 0,
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                    angle_rad: 0.0,
                },
            );
            self.cap = new_cap;
        }
        let idx = self.used;
        self.used += 1;
        let slot = &mut self.entries[idx];
        slot.x = 0.0;
        slot.y = 0.0;
        slot.z = 0.0;
        slot
    }

    /// 有效条目切片（`0..used`）。
    pub fn active_entries(&self) -> &[ShoreSpriteEntry] {
        &self.entries[..self.used]
    }

    /// 可变有效条目切片（`0..used`）。
    pub fn active_entries_mut(&mut self) -> &mut [ShoreSpriteEntry] {
        &mut self.entries[..self.used]
    }
}

/// 单个岸波槽记录（`ctx+0x110/+0x114` 指向的记录 `+0x44/+0x48`）。
#[derive(Debug, Clone, PartialEq)]
pub struct ShoreSpriteSlot {
    /// 槽 ID。
    pub slot_id: u32,
    /// 该槽下的 `0x14` 岸波条目容器。
    pub container: ShoreEntryContainer,
}

/// `FUN_6f7189f4..a49`：岸波条目 XY 位置解码（格原点 `+ 64.0` 半格偏置）。
pub fn decode_shore_plan_xy(rec0: u32) -> [f32; 2] {
    let [ox, oy] = decode_block_origin(rec0);
    [ox + SHORE_HALF_CELL, oy + SHORE_HALF_CELL]
}

/// `FUN_6f718780`→`6f731b10`：按槽内 MDX 模型路径与角点记录追加一条 `0x14` 岸波精灵条目。
///
/// - `model_path` 为空时直接跳过返 `None`（原版 `[name] == 0` 跳过）；
/// - 非空时经 `6f12a3c0(ecx=model_path, status=NULL → CNullStatus 0x6fb66e34)` 加载真实模型，
///   并安装 `"stand"` 重播回调 `0x6f743c40`。
#[allow(clippy::too_many_arguments)]
pub fn plan_shore_sprite_entry(
    slot: &mut ShoreSpriteSlot,
    model_path: &str,
    sprite_id: u32,
    rec0: u32,
    water_z: f32,
    angle_rad: f32,
) -> Option<ShoreSpriteCreation> {
    if model_path.is_empty() {
        return None;
    }
    let [x, y] = decode_shore_plan_xy(rec0);
    let entry = slot.container.append_slot();
    entry.sprite_id = sprite_id;
    entry.x = x;
    entry.y = y;
    entry.z = water_z;
    entry.angle_rad = angle_rad;
    Some(ShoreSpriteCreation {
        model_path: model_path.to_string(),
        null_status_va: CNULL_STATUS_GLOBAL_VA,
        null_status_vtbl_va: CNULL_STATUS_VFT_VA,
        anim_callback: FN_SHORE_STAND_CALLBACK,
        replay_sequence: STAND_SEQ_NAME,
    })
}

// ── 2. 网格采样（FUN_6f7231a0）、高度解码与逐帧体（FUN_6f715110） ──

/// `FUN_6f71512d..139`：`steps = trunc(dt * 1000.0)` 毫秒整数步（`cvttss2si`）。
pub fn shore_steps_ms(dt: f32) -> i32 {
    (dt * SHORE_DT_TO_MS) as i32
}

/// `FUN_6f7231a0` 单轴定点格坐标计算：
/// `t = delta * (1/128) + 0.5`，经 `65536.0` 定点半值取偶（ULP = 1/128）再 `>> 7` 取整。
pub fn shore_grid_cell_axis(delta: f32) -> i32 {
    let t = delta * SHORE_GRID_INV + SHORE_GRID_HALF;
    let a = t.abs();
    let k = (SHORE_GRID_BIAS + a)
        .to_bits()
        .wrapping_sub(SHORE_GRID_BIAS.to_bits());
    let c = ((k & 0x7fff) >> 7) as i32;
    if t < 0.0 {
        -c
    } else {
        c
    }
}

/// `FUN_6f7231a0(this, &pos)`：世界坐标 `(x, y)` 采样岸线角点表（步长 28B 取 `+4`），
/// 越界（无符号 `cx > cols || cy > rows`）返回 `-1`，否则返回 `table[(cols+1)*cy + cx] & 0x3FFFF`。
pub fn sample_shore_grid(
    x: f32,
    y: f32,
    x0: f32,
    y0: f32,
    cols: u32,
    rows: u32,
    rec1_table: &[u32],
) -> i32 {
    let cx = shore_grid_cell_axis(x - x0);
    let cy = shore_grid_cell_axis(y - y0);
    if (cx as u32) > cols || (cy as u32) > rows {
        return -1;
    }
    let idx = (cols as usize + 1) * (cy as usize) + (cx as usize);
    match rec1_table.get(idx) {
        Some(&v) => (v & 0x3_ffff) as i32,
        None => -1,
    }
}

/// `FUN_6f7151d7..216`：岸波精灵 Z 高度解码：
/// `0.25 * ((v >> 9) & 0x3FFF) - 2048.0 + water_h + extra_h + 0.1`
/// （与 asm 位式 `f32::from_bits((v & 0x7ffe00) | 0x45800000) - 6144.0 + water_h + extra_h + 0.1` 逐位等价）。
pub fn decode_shore_height(v: u32, water_h: f32, extra_h: f32) -> f32 {
    let base = f32::from_bits((v & 0x007f_fe00) | 0x4580_0000) - SHORE_HEIGHT_BIAS;
    base + water_h + extra_h + SHORE_HEIGHT_EPS
}

/// 精灵事件表条目（`+0xac`，步长 `0x24`；`FUN_6f12ef70` 步进期触发）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpriteEventEntry {
    /// `+0x10`：回调函数标识。
    pub callback_id: u32,
    /// `+0x18`：回调上下文参数。
    pub callback_arg: u32,
    /// `+0x20`：非零激活标志。
    pub active: bool,
}

/// 精灵动画树节点（`FUN_6f12ef70` 消费面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpriteAnimNode {
    /// 精灵句柄。
    pub sprite_id: u32,
    /// `+0x98`：模型句柄。
    pub model_id: u32,
    /// `+0x94`：精灵旗标（`bit4 = 0x10` 门控子树与事件表）。
    pub flags: u32,
    /// `+0xc8` 子节点表（步长 `0xc`）＋`+0xd4` 逐子可见字节（`0/1/2`；非 0 视为可见/待步进）。
    pub children: Vec<(u8, SpriteAnimNode)>,
    /// `+0xac` 事件表（步长 `0x24`）。
    pub events: Vec<SpriteEventEntry>,
}

/// 动画树步进事件回调触发记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriggeredSpriteEvent {
    pub sprite_id: u32,
    pub callback_id: u32,
    pub callback_arg: u32,
}

/// `FUN_6f12ef70(sprite, steps)`：精灵动画树步进。
///
/// 严格执行原版门序：**先**调用 `step_model(model_id, steps)`（`FUN_6f77a360`），
/// 返回 `false` 时立即早退返回 `false`（视为未完成，不检查 `bit4`）；
/// 否则再检查 `flags & 0x10`，未置位即返回 `true`，置位后递归可见子节点并触发激活事件条目。
pub fn step_sprite_anim_tree(
    node: &SpriteAnimNode,
    steps: i32,
    step_model: &mut impl FnMut(u32, i32) -> bool,
    triggered_events: &mut Vec<TriggeredSpriteEvent>,
) -> bool {
    if !step_model(node.model_id, steps) {
        return false;
    }
    if node.flags & SPRITE_FLAG_RENDERABLE == 0 {
        return true;
    }
    for (vis_byte, child) in &node.children {
        if *vis_byte != 0 {
            let _ = step_sprite_anim_tree(child, steps, step_model, triggered_events);
        }
    }
    for ev in &node.events {
        if ev.active {
            triggered_events.push(TriggeredSpriteEvent {
                sprite_id: node.sprite_id,
                callback_id: ev.callback_id,
                callback_arg: ev.callback_arg,
            });
        }
    }
    true
}

/// `FUN_6f12f270` → `FUN_6f12e120` → `FUN_6f12f0a0` 精灵变换写入口调用记录（W18-EV 增补十四 B 节正名）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShoreSpriteXformWrite {
    /// 精灵句柄。
    pub sprite_id: u32,
    /// 更新后的世界坐标 `[x, y, z]`。
    pub position: [f32; 3],
    /// `entry[+0x10]` 绕 Z 旋转弧度 `angle_rad`（勘误①：非缩放/高度标量）。
    pub angle_rad: f32,
    /// 旋转轴常量 `(0, 0, 1)`。
    pub axis: [f32; 3],
    /// 单位缩放实参 `1.0f`。
    pub unit_scale: f32,
    /// `FUN_6f12e120` 构建的精确 `T(pos)·R(axis, angle_rad)·S(1.0)` 列主 3×4 矩阵。
    pub mat: NodeMat3x4,
    /// `FUN_6f12f0a0` 参 `a4` 真身：相机眼位 `const C3Vector* cam_eye`（相机槽 7）。
    pub cam_eye: [f32; 3],
    /// `FUN_6f12f0a0` 参 `a5` 真身：相机目标 `const C3Vector* cam_target`（相机槽 8）。
    pub cam_target: [f32; 3],
}

/// `FUN_6f715110` 逐帧推进产出。
#[derive(Debug, Clone, PartialEq)]
pub struct ShoreTickReport {
    /// 本帧毫秒步数 `trunc(dt * 1000.0)`。
    pub steps_ms: i32,
    /// 动画树返回未完成（早退 0）的条目数。
    pub incomplete_anim_count: usize,
    /// 网格采样越界（返回 `-1`）的条目数。
    pub out_of_bounds_samples: usize,
    /// 经 `FUN_6f12f270` 写出的变换记录。
    pub xform_writes: Vec<ShoreSpriteXformWrite>,
    /// 动画树触发的事件记录。
    pub triggered_events: Vec<TriggeredSpriteEvent>,
}

/// `FUN_6f715110` 岸波逐帧体：
/// 1. 经 `FUN_6f721d60` 守卫；
/// 2. `steps = trunc(dt * 1000.0)`；
/// 3. 逐槽逐 `0x14` 条目：步进动画树 `6f12ef70` → 采样网格 `6f7231a0` → 解码高度回写 `entry.z`
///    → 写变换 `6f12f270`（`T·R(Z, entry.angle_rad)·S(1.0)` 并透传相机槽 7/8 `cam_eye`/`cam_target`）。
#[allow(clippy::too_many_arguments)]
pub fn tick_shore_sprite_slots(
    flags: ShoreWaveFlags,
    dt: f32,
    x0: f32,
    y0: f32,
    cols: u32,
    rows: u32,
    rec1_table: &[u32],
    water_h: f32,
    extra_h: f32,
    cam_eye: [f32; 3],
    cam_target: [f32; 3],
    slots: &mut [ShoreSpriteSlot],
    mut resolve_anim_node: impl FnMut(u32) -> Option<SpriteAnimNode>,
    mut step_model: impl FnMut(u32, i32) -> bool,
) -> ShoreTickReport {
    let steps_ms = shore_steps_ms(dt);
    let mut report = ShoreTickReport {
        steps_ms,
        incomplete_anim_count: 0,
        out_of_bounds_samples: 0,
        xform_writes: Vec::new(),
        triggered_events: Vec::new(),
    };
    if !shore_waves_enabled(flags) {
        return report;
    }

    for slot in slots.iter_mut() {
        for entry in slot.container.active_entries_mut() {
            if let Some(anim_node) = resolve_anim_node(entry.sprite_id) {
                let done = step_sprite_anim_tree(
                    &anim_node,
                    steps_ms,
                    &mut step_model,
                    &mut report.triggered_events,
                );
                if !done {
                    report.incomplete_anim_count += 1;
                }
            }
            let sampled = sample_shore_grid(entry.x, entry.y, x0, y0, cols, rows, rec1_table);
            if sampled < 0 {
                report.out_of_bounds_samples += 1;
                continue;
            }
            entry.z = decode_shore_height(sampled as u32, water_h, extra_h);
            let pos = [entry.x, entry.y, entry.z];
            let axis = [0.0, 0.0, 1.0];
            let mat = build_sprite_trs_matrix(pos, axis, entry.angle_rad, 1.0);
            report.xform_writes.push(ShoreSpriteXformWrite {
                sprite_id: entry.sprite_id,
                position: pos,
                angle_rad: entry.angle_rad,
                axis,
                unit_scale: 1.0,
                mat,
                cam_eye,
                cam_target,
            });
        }
    }
    report
}

// ── 3. 五类渲染树队列（FUN_6f713c20 → 6f139190 → 6f137af0） ──

/// `FUN_6f139190` 五类 pass 枚举（`+0x04` 队列类别）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum RenderQueueCategory {
    /// 类别 0：主 pass（`FUN_6f1375c0`，门前无条件执行）。
    Main = 0,
    /// 类别 1：`[+0xdc]/[+0xe0]`，步长 `0x68`（`FUN_6f137540`）。
    Pass1Stride68 = 1,
    /// 类别 2：`[+0xe8]/[+0xec]`，步长 `0x4`（`FUN_6f1374c0`）。
    Pass2Stride04 = 2,
    /// 类别 3：`[+0xf4]/[+0xf8]`，步长 `0x164` `RIBB` 丝带发射器（`FUN_6f137790`）。
    Pass3Ribbon = 3,
    /// 类别 4：`[+0xa8]/[+0xac]`，步长 `0x24` 事件节点（`FUN_6f137460`）。
    Pass4Event = 4,
}

/// 渲染树单个子项（挂载在 pass 1–4 列表中）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderPassObject {
    /// 对象句柄/索引（队列 `+0x0c`）。
    pub object_id: u32,
    /// 对象世界位置（用于计算相对观察点 `0x6fbc6bd8..e0` 的距离平方）。
    pub position: [f32; 3],
}

/// 精灵渲染树节点（`FUN_6f139190` 输入树）。
#[derive(Debug, Clone, PartialEq)]
pub struct SpriteRenderNode {
    /// 本节点精灵句柄。
    pub sprite_id: u32,
    /// `+0x94` 旗标（`bit4 = 0x10` 控制 pass 1–4）。
    pub flags: u32,
    /// 主 pass 世界位置。
    pub position: [f32; 3],
    /// pass 1 对象列表（步长 `0x68`）。
    pub pass1_items: Vec<RenderPassObject>,
    /// pass 2 对象列表（步长 `0x4`）。
    pub pass2_items: Vec<RenderPassObject>,
    /// pass 3 `RIBB` 丝带发射器列表（步长 `0x164`，关联 `render::ribbon`）。
    pub pass3_ribbons: Vec<RenderPassObject>,
    /// pass 4 事件节点列表（步长 `0x24`）。
    pub pass4_events: Vec<RenderPassObject>,
    /// `+0xc8` 子节点列表（步长 `0xc`＋兄弟链 `+4`）。
    pub children: Vec<SpriteRenderNode>,
}

/// `FUN_6f137af0` 渲染队列条目（`0x18` 字节：`+0x04` 类别、`+0x08` 距离平方、`+0x0c` 对象）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderQueueEntry {
    /// `+0x04`：pass 类别（0..=4）。
    pub category: RenderQueueCategory,
    /// `+0x08`：相对观察点 `0x6fbc6bd8..e0` 的距离平方。
    pub dist_sq: f32,
    /// `+0x0c`：渲染对象句柄。
    pub object_id: u32,
}

/// `FUN_6f137af0`：计算相对观察点的距离平方并压入渲染队列。
pub fn push_render_queue(
    queue: &mut Vec<RenderQueueEntry>,
    object_id: u32,
    category: RenderQueueCategory,
    position: [f32; 3],
    observer: [f32; 3],
) {
    let dx = position[0] - observer[0];
    let dy = position[1] - observer[1];
    let dz = position[2] - observer[2];
    let dist_sq = dx * dx + dy * dy + dz * dz;
    queue.push(RenderQueueEntry {
        category,
        dist_sq,
        object_id,
    });
}

/// `FUN_6f139190`：五类 pass 收集＋子节点递归。
///
/// 发射顺序严格为：`0 (Main)` →（`flags & 0x10 != 0` 时）`1 (0x68)` → `2 (0x4)` →
/// `3 (0x164 RIBB)` → `4 (0x24 Event)` → 子节点递归。
pub fn submit_sprite_render_tree(
    node: &SpriteRenderNode,
    observer: [f32; 3],
    queue: &mut Vec<RenderQueueEntry>,
) {
    push_render_queue(
        queue,
        node.sprite_id,
        RenderQueueCategory::Main,
        node.position,
        observer,
    );
    if node.flags & SPRITE_FLAG_RENDERABLE != 0 {
        for obj in &node.pass1_items {
            push_render_queue(
                queue,
                obj.object_id,
                RenderQueueCategory::Pass1Stride68,
                obj.position,
                observer,
            );
        }
        for obj in &node.pass2_items {
            push_render_queue(
                queue,
                obj.object_id,
                RenderQueueCategory::Pass2Stride04,
                obj.position,
                observer,
            );
        }
        for obj in &node.pass3_ribbons {
            push_render_queue(
                queue,
                obj.object_id,
                RenderQueueCategory::Pass3Ribbon,
                obj.position,
                observer,
            );
        }
        for obj in &node.pass4_events {
            push_render_queue(
                queue,
                obj.object_id,
                RenderQueueCategory::Pass4Event,
                obj.position,
                observer,
            );
        }
    }
    for child in &node.children {
        submit_sprite_render_tree(child, observer, queue);
    }
}

/// 按距观察点距离平方排序渲染队列（从远到近降序或按调用方指定方向；此处提供稳定距离平方排序助手）。
pub fn sort_render_queue_by_dist_sq_desc(queue: &mut [RenderQueueEntry]) {
    queue.sort_by(|a, b| b.dist_sq.total_cmp(&a.dist_sq));
}

/// `FUN_6f713c20`：经 `FUN_6f721d60` 守卫后，双层循环槽→`0x14` 条目，对每条目调 `FUN_6f139190`。
pub fn submit_shore_sprite_slots(
    flags: ShoreWaveFlags,
    slots: &[ShoreSpriteSlot],
    observer: [f32; 3],
    mut resolve_render_node: impl FnMut(&ShoreSpriteEntry) -> Option<SpriteRenderNode>,
) -> Vec<RenderQueueEntry> {
    if !shore_waves_enabled(flags) {
        return Vec::new();
    }
    let mut queue = Vec::new();
    for slot in slots {
        for entry in slot.container.active_entries() {
            if let Some(node) = resolve_render_node(entry) {
                submit_sprite_render_tree(&node, observer, &mut queue);
            }
        }
    }
    queue
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_cell_half_to_even_and_height_equivalence() {
        // 1.9992 -> (t ≈ 1.9992 + 0.5) 不应走简单截断；验证半值取偶定点语义。
        // 对应 W16：delta = 128 * (1.9992 - 0.5) ≈ 191.8976 -> t ≈ 1.9992 -> 2
        let d_19992 = (1.9992f32 - 0.5) * 128.0;
        assert_eq!(shore_grid_cell_axis(d_19992), 2);
        // t = 1.5 -> 65536.0 + 1.5 精确表示 -> (192 >> 7) = 1
        assert_eq!(shore_grid_cell_axis(128.0), 1);

        // 高度解码位式与 0.25 乘法式逐位等价
        for sample in [0u32, 0x0200, 0x1_2345, 0x3_ffff, 0x7f_fe00] {
            let bit_h = decode_shore_height(sample, 12.5, -3.25);
            let mul_h = 0.25f32 * (((sample >> 9) & 0x3fff) as f32) - 2048.0 + 12.5 - 3.25 + 0.1;
            assert_eq!(bit_h.to_bits(), mul_h.to_bits());
        }
    }

    #[test]
    fn entry_container_grows_and_zeros_xyz() {
        let mut c = ShoreEntryContainer::new(1, 2);
        let e0 = c.append_slot();
        e0.sprite_id = 10;
        e0.x = 1.0;
        e0.y = 2.0;
        e0.z = 3.0;
        e0.angle_rad = 1.5;
        assert_eq!((c.cap, c.used), (1, 1));
        let e1 = c.append_slot();
        assert_eq!((e1.x, e1.y, e1.z), (0.0, 0.0, 0.0));
        e1.sprite_id = 20;
        assert_eq!((c.cap, c.used), (2, 2));
    }
}
