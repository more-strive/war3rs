//! M2 世界辅助交互域（E-0328 §3 契约；2026-12-03 M2-W 消费，同日续作窗收口）。
//!
//! 字节级事实（`e0328-misc-ui-flow-static.txt` §3 锚点＋`e0328-misc-ui-flow-emu.txt`
//! `WG-1`/`WG-XY1..3`/`XP-1`，并引在档 E-0278 的荒地写方 `0x6f472160` 反编译体）：
//! - 荒地网格常数 `0x6fbede70=128.0f`（单格宽 `0x80`）、`0x6fbede74=64.0f`（半格
//!   偏移），荒地位 = 共享寻路格 **bit `0x20`**（复用
//!   `player_trig_geom::geom_region` 的格集与 `PATHING_BIT_BLIGHT`——单一真相）；
//!   `SetBlightLoc`/`SetBlight` 共用写方 `0x6f472160`：中心先按
//!   `v<0 ? -64 : +64` 加偏移再做 128 归一（＝E-0327 `align_blight_coord`）后入
//!   `0x6f473180(add,radius,&center,…)` 逐格核——**在半径内**以 128/64 格网步进；
//!   `SetBlightPoint` `0x6f472320 → 0x6f0304f0` 单格写；
//! - Waygate：五名 native 都先经 `0x6f3f8340` 取技能 ID `'Awrp'`（`0x41777270`），
//!   再 `0x6f46f440` 查能力实例，读槽句柄 `[abil+0x6c]`（合法域 **`1..=255`**）；
//!   传送门表条目 `12 B`（`id*3*4`）：`+0x00` bit0 = 激活位；
//!   `SetDestination` 乘 `[[table+0x1c]+0x68]` 后 `floor`（`0x6f053a90`→`0x6f052f30`）
//!   存整数格；`GetDestinationX/Y` 读 `(gx,gy)` 各加 **`0.5f`（`0x6fb593ec`）`** 对齐
//!   格中心再乘回、还原原点与 `×32` 标度（`WG-XY`：`(10.9,20.1)→(10.50,20.50)`、
//!   `(0,0)→(0.50,0.50)`、`(5.5,7.99)→(5.50,7.50)`——真字节向量以换算系数
//!   `[+0x64]/[+0x68]=1.0`、原点 0 为前提，见 [`WaygateTable`]）；
//! - 小地图：`PingMinimap`/`PingMinimapEx` 写 **16 槽环形缓冲** `[minimap+0x5d8/+0x5e0]`，
//!   `PingMinimapEx` 打包颜色 `0xFF000000 | R<<16 | G<<8 | B`（含 `extraEffects`）；
//!   偏好键 AllyColor=`0x38`、CreepCamp=`0x39`（读侧归一化 `val != 0`）；
//!   `SetAltMinimapIcon` 要求图标宽 `0x10`（16 px）；
//! - `IsSuspendedXP(unit)`：null、非英雄（`[unit+0x33]` 不在 `'A'..='Z'`）、或幻象
//!   （`[unit+0x5c] & 0x40000000`）一律返回 **`1`**；仅真英雄下钻读 `[CAbilityHero+0xec]`；
//! - `GetObjectName(id)`：查对象键 `"name"`，空/缺失回退 `"Default string"`。
//!
//! **边界**：小地图 Ping 动画、荒地地形纹理融合、世界指示器 3D 光圈均留渲染层消费
//! 本域数据表（不猜像素绘制）。`FUN_6f473180` 逐格判式（圆域按格中心到对齐中心
//! 的距离 ≤ 半径）与 Waygate 换算系数/原点还原体 `0x6f0310d0` 未逐字节转录，
//! 均按证据文字的最小读法承载并登记未决。

use std::collections::BTreeMap;

pub use crate::world_runtime::player_trig_geom::geom_region::{
    align_blight_coord, BLIGHT_HALF_STEP, BLIGHT_STEP,
};
use crate::world_runtime::softfloat::{soft_add, soft_mul, soft_sub};

/// 传送门技能 fourCC `'Awrp'`（`0x41777270`）。
pub const FOURCC_AWRP: u32 = 0x4177_7270;
/// 格子中心偏移（`0x6fb593ec = 0.5f`）。
pub const CELL_CENTER_HALF: f32 = 0.5;
/// Waygate 槽合法域上界（`[abil+0x6c]` 1..=255）。
pub const WAYGATE_SLOT_MAX: i32 = 255;
/// 小地图 Ping 环槽数。
pub const MINIMAP_RING_SLOTS: usize = 16;
/// `SetAltMinimapIcon` 要求图标宽（px）。
pub const ALT_MINIMAP_ICON_WIDTH: i32 = 16;
/// `GetObjectName` 缺省回退串（`0x6f9882dc`）。
pub const DEFAULT_OBJECT_NAME: &str = "Default string";
/// 偏好键 AllyColorFilter。
pub const PREF_ALLY_COLOR_FILTER: i32 = 0x38;
/// 偏好键 CreepCampFilter。
pub const PREF_CREEP_CAMP_FILTER: i32 = 0x39;
/// `[unit+0x5c]` 幻象位。
pub const UNIT_FLAG_ILLUSION: u32 = 0x4000_0000;
/// `[unit+0x5c]` bit 17：资源能力门（`AddResourceAmount`）。
pub const UNIT_FLAG_RESOURCE: u32 = 1 << 17;
/// 英雄类型 id 首字节域（`'A'..='Z'`）。
pub const HERO_ID_TOP_RANGE: std::ops::RangeInclusive<u8> = b'A'..=b'Z';
/// `GetStartLocPrio*` 界检上界（`i,j < 12`）。
pub const START_LOC_PRIO_LIMIT: i32 = 12;
/// `SetBlight` 圆域单轴最大跨格（防极端半径在 headless 下无界循环；超出即截到
/// 宿主给出的地图格界）。
const BLIGHT_MAX_SPAN: i32 = 4096;

/// 单条小地图 Ping（`0x6f393280` 环形缓冲条目）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MinimapPing {
    /// 地图 x/y（原始实参；引擎经 `[+0x750..+0x770]` 变换并钳位——变换体未转录）。
    pub x: f32,
    pub y: f32,
    /// 时长实参（秒）。
    pub duration: f32,
    /// 打包颜色（`PingMinimapEx`：`0xFF000000|R<<16|G<<8|B`；`PingMinimap` 的
    /// 缺省色未在证据内——`None`）。
    pub color: Option<u32>,
    /// `PingMinimapEx` 的 `extraEffects`。
    pub extra_effects: bool,
    /// 写入序（环回卷计数，用于呈现层动画推进）。
    pub seq: u32,
}

/// 小地图域：16 槽环 + 偏好与图标门。
#[derive(Debug, Clone, PartialEq)]
pub struct MinimapState {
    pub ring: Vec<MinimapPing>,
    next_seq: u32,
    /// 偏好 `0x38` 原始值（`Get/SetAllyColorFilterState`；读侧归一化 `val != 0`）。
    /// 档案缺省未取证——未写前 `None`（读作未置）。
    pub ally_color_filter: Option<i32>,
    /// 偏好 `0x39` 原始值（`Get/SetCreepCampFilterState`；缺省同上未取证）。
    pub creep_camp_filter: Option<i32>,
    /// `SetAltMinimapIcon` 最近通过 16px 门的图标串 id。
    pub alt_icon: Option<i32>,
    /// `SetAltMinimapIcon` 被宽度门拒绝的次数。
    pub alt_icon_rejected: u32,
}

impl Default for MinimapState {
    fn default() -> Self {
        MinimapState {
            ring: Vec::with_capacity(MINIMAP_RING_SLOTS),
            next_seq: 0,
            ally_color_filter: None,
            creep_camp_filter: None,
            alt_icon: None,
            alt_icon_rejected: 0,
        }
    }
}

impl MinimapState {
    /// `PingMinimap(x,y,duration)`（缺省色未证——`color=None`）。
    pub fn ping(&mut self, x: f32, y: f32, duration: f32) {
        self.push(MinimapPing {
            x,
            y,
            duration,
            color: None,
            extra_effects: false,
            seq: self.next_seq,
        });
    }

    /// `PingMinimapEx(x,y,duration,r,g,b,extra)`：打包 `0xFF000000|R<<16|G<<8|B`。
    pub fn ping_ex(
        &mut self,
        x: f32,
        y: f32,
        duration: f32,
        r: i32,
        g: i32,
        b: i32,
        extra_effects: bool,
    ) {
        let color = 0xFF00_0000
            | (((r as u32) & 0xff) << 16)
            | (((g as u32) & 0xff) << 8)
            | ((b as u32) & 0xff);
        self.push(MinimapPing {
            x,
            y,
            duration,
            color: Some(color),
            extra_effects,
            seq: self.next_seq,
        });
    }

    fn push(&mut self, mut p: MinimapPing) {
        p.seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1);
        if self.ring.len() >= MINIMAP_RING_SLOTS {
            self.ring.remove(0);
        }
        self.ring.push(p);
    }

    /// `SetAltMinimapIcon(icon)`：图标宽须为 16 px，否则拒。
    pub fn set_alt_icon(&mut self, icon_id: i32, width: i32) -> bool {
        if width != ALT_MINIMAP_ICON_WIDTH {
            self.alt_icon_rejected += 1;
            return false;
        }
        self.alt_icon = Some(icon_id);
        true
    }

    /// `GetAllyColorFilterState`：读侧归一化 `val != 0`（未置读作未开）。
    pub fn get_ally_color_filter(&self) -> bool {
        self.ally_color_filter.is_some_and(|v| v != 0)
    }

    pub fn set_ally_color_filter(&mut self, val: i32) {
        self.ally_color_filter = Some(val);
    }

    pub fn get_creep_camp_filter(&self) -> bool {
        self.creep_camp_filter.is_some_and(|v| v != 0)
    }

    pub fn set_creep_camp_filter(&mut self, val: i32) {
        self.creep_camp_filter = Some(val);
    }
}

/// 传送门单槽（12 B 条目）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WaygateEntry {
    /// `+0x00` bit0 激活位（`0x6f111950`/`0x6f1112c0`）。
    pub active: bool,
    /// 目标格 `(gx, gy)`（`floor` 后整数格；`WaygateGetDestinationX/Y` 读并 `+0.5f`）。
    pub gx: i32,
    pub gy: i32,
}

/// 传送门表（`[CPathingMap+0x250]`，条目数组 `[table+0x3c]` 步长 12 B，槽 1..=255）。
///
/// **换算中性模型**：`WaygateSetDestination` 的 `×[[table+0x1c]+0x68]`、
/// `WaygateGetDestination*` 的 `×[[table+0x1c]+0x64]`＋原点还原 `0x6f0310d0`
/// （`×32` 标度）未转录；真字节向量 `WG-XY1..3` 以两系数 =1.0、原点 =0 前提
/// 取得，本域即按该前提落码（实参直取 `floor`、读回 `+0.5f`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WaygateTable {
    pub entries: BTreeMap<i32, WaygateEntry>,
}

impl WaygateTable {
    /// 槽合法性（`[abil+0x6c]` 合法域 `1..=255`）。
    #[inline]
    pub fn slot_ok(slot: i32) -> bool {
        1 <= slot && slot <= WAYGATE_SLOT_MAX
    }

    fn entry(&mut self, slot: i32) -> Option<&mut WaygateEntry> {
        if !Self::slot_ok(slot) {
            return None;
        }
        Some(self.entries.entry(slot).or_default())
    }

    /// `WaygateActivate(unit, on)`：写激活位（单位能力 bit 0xb 的同步写由桥落
    /// `UnitRecord.flags_5c`，本域只落表位）。
    pub fn set_active(&mut self, slot: i32, active: bool) -> bool {
        match self.entry(slot) {
            Some(e) => {
                e.active = active;
                true
            }
            None => false,
        }
    }

    /// `WaygateIsActive(unit)`：读 bit0。
    pub fn is_active(&self, slot: i32) -> bool {
        Self::slot_ok(slot) && self.entries.get(&slot).is_some_and(|e| e.active)
    }

    /// `WaygateSetDestination(unit,x,y)`：`floor` 存整数格。
    pub fn set_destination(&mut self, slot: i32, gx: i32, gy: i32) -> bool {
        match self.entry(slot) {
            Some(e) => {
                e.gx = gx;
                e.gy = gy;
                true
            }
            None => false,
        }
    }

    /// `WaygateGetDestinationX/Y`：读整数格各 `+0.5f` 对齐格中心（未写过的合法槽
    /// 读表项零值，同式得 `(0.5, 0.5)`）。
    pub fn destination(&self, slot: i32) -> Option<(f32, f32)> {
        if !Self::slot_ok(slot) {
            return None;
        }
        let e = self.entries.get(&slot).copied().unwrap_or_default();
        Some((
            soft_add(e.gx as f32, CELL_CENTER_HALF),
            soft_add(e.gy as f32, CELL_CENTER_HALF),
        ))
    }
}

/// 世界辅助交互域（资源/尸体/指示器/守卫位/密度/随机池）。
///
/// 队伍数、起始位优先级、人口占用等读数的真相在既有域（`map_host.teams`、
/// `map_host.start_locations[..].prio`、`unit_attrs` 类型数据）——本结构不留副本。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MiscWorldState {
    /// `AddIndicator` 写到 `[CWorldFrame+0x378]` 的 8 槽指示器数组（步长 `0x18`）；
    /// 值=`(widget, argb)`，滑窗保留最近 8 条。
    pub indicators: Vec<IndicatorRecord>,
    /// `CreateCorpse` 请求记录（状态事件 `0xd015a/9/8`→转尸体 `0x6f6607d0` 的
    /// 效果归世界单位状态域——本域只记创建与弧度实参）。
    pub corpses: Vec<CorpseRecord>,
    /// `RemoveGuardPosition`/`RemoveAllGuardPositions` 对 `[player+0x2d4]` 守卫位表
    /// 的清除记录（单机/AI 宿主侧数据面；`RemoveAll` 记 `-slot-1`）。
    pub guard_positions_removed: Vec<i32>,
    /// `GetCreatureDensity`/`SetCreatureDensity`（`[[CGameState+0x30]+0x49]`）——
    /// 地图装载写方未接入，未写前 `None`（native 读作 0，与 `GetTeams` 等同注记）。
    pub creature_density: Option<i32>,
    /// `GetResourceDensity`/`SetResourceDensity`（`[[CGameState+0x30]+0x4a]`）。
    pub resource_density: Option<i32>,
    /// `GetWorldBounds` 最近构造的 rect 句柄。
    pub world_bounds_rect: Option<i32>,
    /// `ChooseRandomCreep` 显式候选池 `(unit_id, level)`（U-M7：元数据链
    /// `[0x6fbec47c]` 与气候符 `Storm!#571` 过滤装载源未证——宿主按气候已过
    /// 的候选显式供给）。
    pub creep_pool: Vec<(i32, i32)>,
    /// `ChooseRandomNPBuilding` 显式候选池（U-M7）。
    pub npc_building_pool: Vec<i32>,
    /// `SetAltMinimapIcon` 图标实测宽度（`None`＝未解析图标宽——按 16 px 门放行注记）。
    pub alt_icon_width: Option<i32>,
    /// `GetSaveBasicFilename` 在 `0x80303` 事件窗内读的存档路径——事件对象内
    /// 该路径的字段偏移未证，宿主显式注入。
    pub save_event_path: Option<String>,
}

/// `AddIndicator` 槽数（`[CWorldFrame+0x378]` 8 槽）。
pub const INDICATOR_SLOTS: usize = 8;

/// `AddIndicator` 单条（`0x6f364120` 写 8 槽数组，步长 `0x18`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndicatorRecord {
    pub widget: i32,
    /// ARGB 打包。
    pub argb: u32,
}

/// `CreateCorpse` 记录（度转弧 `0x3c8efa35` 后创建单位→转尸体）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CorpseRecord {
    /// 创建所得单位句柄（0＝玩家解析失败/未创建）。
    pub handle: i32,
    pub player_slot: Option<i32>,
    pub unit_id: i32,
    pub x: f32,
    pub y: f32,
    /// 弧度（度 × `0x3c8efa35`＝π/180，[`corpse_facing_rad`]）。
    pub facing_rad: f32,
}

/// `CreateCorpse` 的度→弧系数（`[0x6fb5943c] = 0x3c8efa35`，盘上常量）。
pub const DEG2RAD_CORPSE: f32 = f32::from_bits(0x3c8e_fa35);

/// `CreateCorpse` 朝向：`0x6f1ddad5` 调软浮点乘 `FUN_6f0527e0`（截断式）——
/// E-0328 增补一真字节 `CORPSE-01..11`（如 `90° → 0x3fc90fda`，IEEE 就近为
/// `0x3fc90fdb`；`270° → 0x4096cbe3` 对 `…e4`）：此调用点确走软浮点通道。
#[inline]
pub fn corpse_facing_rad(face_deg: f32) -> f32 {
    soft_mul(face_deg, DEG2RAD_CORPSE)
}

/// `AddIndicator(widget,r,g,b,a)` 的 ARGB 打包（与 `dialog_text::pack_argb` 同式）。
#[inline]
pub fn indicator_argb(r: i32, g: i32, b: i32, a: i32) -> u32 {
    ((a as u32 & 0xff) << 24)
        | ((r as u32 & 0xff) << 16)
        | ((g as u32 & 0xff) << 8)
        | (b as u32 & 0xff)
}

impl MiscWorldState {
    /// `AddIndicator(widget,r,g,b,a)`：8 槽滑窗（步长 `0x18` 的数组语义）。
    pub fn add_indicator(&mut self, widget: i32, r: i32, g: i32, b: i32, a: i32) {
        let argb = indicator_argb(r, g, b, a);
        if self.indicators.len() >= INDICATOR_SLOTS {
            self.indicators.remove(0);
        }
        self.indicators.push(IndicatorRecord { widget, argb });
    }

    /// `RemoveGuardPosition(unit)`：清该单位守卫位。
    pub fn remove_guard_position(&mut self, unit: i32) {
        self.guard_positions_removed.push(unit);
    }

    /// `RemoveAllGuardPositions(player)`：清该玩家全部守卫位（`[player+0x2d4]`）。
    pub fn remove_all_guard_positions(&mut self, player_slot: i32) {
        self.guard_positions_removed.push(-player_slot - 1);
    }
}

/// `SetBlightPoint`/圆域的世界点→128 格下标：`floor(v / 128.0f)`——**产品近似
/// （U-M12），非原版判式**。E-0328 只钉到 `SetBlightPoint → 0x6f472320 → 0x6f0304f0`
/// 单格写 bit `0x20`；读盘（E-0328 增补一静态摘录）见 `0x6f472320` 实际先做
/// `t = v + 64.0f`、`fmod(t, 128.0f)`（`0x6f053df0`）软浮点对齐，并读地形角点记录
/// （`0x6f724e60`）与 `[game+0x34]` 网格对象的原点/缩放（`0x6f1ce680`）换算下标后
/// 交 `0x6f473a70`——对齐式与网格对象字段取值均未取证，本式不保证与原版同格。
#[inline]
pub fn blight_cell_of(x: f32, y: f32) -> (i32, i32) {
    (
        (x / BLIGHT_STEP).floor() as i32,
        (y / BLIGHT_STEP).floor() as i32,
    )
}

/// `SetBlightPoint` 对齐形格量化（BLIGHT-W2 R160 C-B3 消费）：E-0328 增补一
/// 静态摘录「`FUN_6f472320` 先做 `t=v±64` 归一＋`fmod(t,128)` 对齐」（对齐式
/// 在案）＋R160 `0x6f1ce680` 变换核定谳 `cell=int((v−origin)×invScale)`——
/// 产品合成形：两轴先 [`align_blight_coord`]（`±64/128` 归一，单源
/// geom_region），对齐坐标再 `/128` 整除取格（origin=0/invScale=1/128 缩放
/// 形；网格对象字段**运行期值域**沿留＝blight_core GridGeom 显式输入注记）。
/// 非对齐世界点与 `blight_cell_of`（floor 直接量化，fmod 分解测试锚——语义
/// 不动）在格上可差 `{0,1}`：原版核走对齐形，本式为忠实面。
#[inline]
pub fn blight_cell_aligned(x: f32, y: f32) -> (i32, i32) {
    use crate::world_runtime::player_trig_geom::geom_region::align_blight_coord;
    (
        (align_blight_coord(x) / BLIGHT_STEP) as i32,
        (align_blight_coord(y) / BLIGHT_STEP) as i32,
    )
}

/// `SetBlight(player,x,y,radius,add)` 圆域格集——**产品近似（U-M12），非原版判据**。
/// 原版链 `0x6f1f3f20 → 0x6f02f150(域钳) → 0x6f472160（E-0278 在档外层伪码：中心
/// `v<0 ? −64 : +64` 对齐后 `fmod 128` 归一）→ 0x6f473180`（「blight tile 核」，体未
/// 转录；读盘见其按半径/`128.0f`/`64.0f`/`3.0f` 软浮点对齐后分多支，经
/// `0x6f473a70` 逐段写且带邻格边距）。本近似（证据文字「在半径内以 128/64 格网步进」
/// 的最小读法）：中心＝两轴各做 128 对齐（`+64/−64` 归一），候选格＝对齐中心 ± 半径的
/// 包围盒，判据＝格中心 `(gx·128+64, gy·128+64)` 到对齐中心的距离平方 ≤ 半径平方。
/// `bounds`＝宿主给的地图 128 格界 `(min_gx,min_gy,max_gx,max_gy)`——寻路格网只覆盖
/// 地图，界外格无可观测写，截到界内防无界循环。
pub fn blight_disc_cells(
    cx: f32,
    cy: f32,
    radius: f32,
    bounds: Option<(i32, i32, i32, i32)>,
) -> Vec<(i32, i32)> {
    let mut cells = Vec::new();
    if !(radius > 0.0) || radius.is_nan() || radius.is_infinite() {
        return cells;
    }
    let ax = align_blight_coord(cx);
    let ay = align_blight_coord(cy);
    let half = BLIGHT_HALF_STEP;
    let mut lo_x = ((ax - radius) / BLIGHT_STEP).floor() as i32;
    let mut hi_x = ((ax + radius) / BLIGHT_STEP).floor() as i32;
    let mut lo_y = ((ay - radius) / BLIGHT_STEP).floor() as i32;
    let mut hi_y = ((ay + radius) / BLIGHT_STEP).floor() as i32;
    let clamp_span = |lo: &mut i32, hi: &mut i32, center: f32| {
        if hi.saturating_sub(*lo) > BLIGHT_MAX_SPAN {
            let c = (center / BLIGHT_STEP).floor() as i32;
            *lo = c.saturating_sub(BLIGHT_MAX_SPAN / 2);
            *hi = c.saturating_add(BLIGHT_MAX_SPAN / 2);
        }
    };
    clamp_span(&mut lo_x, &mut hi_x, ax);
    clamp_span(&mut lo_y, &mut hi_y, ay);
    if let Some((b0, b1, b2, b3)) = bounds {
        lo_x = lo_x.max(b0);
        lo_y = lo_y.max(b1);
        hi_x = hi_x.min(b2);
        hi_y = hi_y.min(b3);
    }
    let r2 = soft_mul(radius, radius);
    for gy in lo_y..=hi_y {
        for gx in lo_x..=hi_x {
            let px = soft_add(soft_mul(gx as f32, BLIGHT_STEP), half);
            let py = soft_add(soft_mul(gy as f32, BLIGHT_STEP), half);
            let dx = soft_sub(px, ax);
            let dy = soft_sub(py, ay);
            let d2 = soft_add(soft_mul(dx, dx), soft_mul(dy, dy));
            if d2 <= r2 {
                cells.push((gx, gy));
            }
        }
    }
    cells
}

/// `ChooseRandomCreep` 候选过滤（文字「按等级/非英雄首字节」）：类型 id 首字节
/// 不在 `'A'..='Z'` 且等级相等。气候符 `Storm!#571` 过滤归宿主池（U-M7）。
pub fn creep_candidate(unit_id: i32, level: i32, want_level: i32) -> bool {
    let top = (unit_id as u32 >> 24) as u8;
    !HERO_ID_TOP_RANGE.contains(&top) && level == want_level
}

/// `RNG_RangeIndex@0x6f675f30`：`候选[(rand × n) >> 32]`（与 `ChooseRandomItem`
/// 同核；空池→0 且调用方不取随机数）。
pub fn range_index_pick(pool: &[i32], rand: u32) -> i32 {
    if pool.is_empty() {
        return 0;
    }
    let idx = ((rand as u64 * pool.len() as u64) >> 32) as usize;
    pool[idx.min(pool.len() - 1)]
}

/// `IsSuspendedXP` 判定（`XP-1` 四态：null→1、非英雄→1、幻象→1、真英雄→下钻值）。
///
/// `hero_suspended` = 真英雄下钻 `0x6f66eac0` 读 `[CAbilityHero+0xec]` 的产品面；
/// 非真英雄时该参数不参与。
#[inline]
pub fn is_suspended_xp(
    unit_present: bool,
    unit_type_top: Option<u8>,
    flags_5c: u32,
    hero_suspended: bool,
) -> bool {
    if !unit_present {
        return true;
    }
    let is_hero = unit_type_top.is_some_and(|t| HERO_ID_TOP_RANGE.contains(&t));
    if !is_hero {
        return true;
    }
    if flags_5c & UNIT_FLAG_ILLUSION != 0 {
        return true;
    }
    hero_suspended
}

/// `GetObjectName` 回退（空/缺失 → `"Default string"`）。
#[inline]
pub fn object_name_or_default(name: Option<&str>) -> &str {
    match name {
        Some(s) if !s.is_empty() => s,
        _ => DEFAULT_OBJECT_NAME,
    }
}

/// `GetSaveBasicFilename` 的去扩展名（`Storm.dll!#570`＝`strrchr`——E-0037 增补/
/// E-0048 导出锚在档）：截到最后一个 `.` 之前；无 `.` 原样。搜索字符按 E-0328
/// 「去扩展名」读法取 `'.'`（是否另剥目录未证——不做）。
pub fn strip_extension(path: &str) -> &str {
    match path.rfind('.') {
        Some(i) => &path[..i],
        None => path,
    }
}
