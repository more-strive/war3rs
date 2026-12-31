//! 地形通行与形变＋Widget 生命与坐标运行时域（E-0314 首批契约 T1–T5 消费；
//! 2026-12-02 T2-W 写码窗，纯消费零新 REA job、零 War3.exe 启动）。
//!
//! 证据依据：`docs/evidence/e0314.md`（静态 234/234 + 真字节 190/190 PASS）与
//! `evidence/parsers/e0314_models.py`（逐指令位级参考模型）。
//!
//! # 子模块划分
//! - [`terrain_tile`]（**T1**）：角点格键 `FUN_6f7231a0`、地形三读、钳制
//!   `FUN_6f02f150`、刷涂核 `FUN_6f71bf80`、内联变化权重表 `FUN_6f7011a0` 与脏位记录。
//! - [`pathing_ops`]（**T2**）：8 项 `pathingtype` 掩码跳表、`SetTerrainPathable` /
//!   `IsTerrainPathable`（反转极性：阻挡=true），直接读写
//!   [`crate::world_runtime::motion_pathfind::PathGrid`] 同构格数组。
//! - [`deform`]（**T3**）：形变管理器 `CTerrain+0x790`、四高度函数（crater/ripple/
//!   wave/random）、逐帧推进 `FUN_6f73fa20`、求值/淡出 `FUN_6f73f7a0`、烘焙
//!   `FUN_6f7232a0` 与 `Stop`/`StopAll`。
//! - [`widget`]（**T4 / T5**）：四类虚槽（CUnit/CDestructable/CItem/CWidget）生命读写
//!   （dstr/item `0.4f + 0.001f` 致死门；不越界改动 E-0247 既有 `0.1f`）与坐标链
//!   `FUN_6f03d790`（provider 仿射×32＋域原点）。

use std::collections::BTreeMap;

use crate::mapload::WpmGrid;
use crate::world_runtime::motion_mapdomain::TerrainRectInput;
use crate::world_runtime::motion_pathfind::PathGrid;

pub mod deform;
pub mod pathing_ops;
pub mod terrain_tile;
pub mod widget;

pub use deform::{DeformEntry, DeformKind, DeformManager, DeformStepEvent, DeformStepKind};
pub use pathing_ops::{
    is_terrain_pathable, pathing_cell_of, pathing_mask, set_terrain_pathable, PATHING_MASK_TABLE,
};
pub use terrain_tile::{BrushResult, CornerRecord, TerrainDirtyLog, TerrainDomain, TerrainGrid};
pub use widget::{
    MiniFloatLife, UnitLifeStat, WidgetEvent, WidgetKind, WidgetPosAgent, WidgetRecord,
    DEATH_GATE_EPS, DEATH_GATE_LIFE,
};

// ===== 引擎常数位型锚（`e0314_models.py` 与静态摘要逐字核对） =====

/// `[0x6f95a588]` 单精度圆周率。
pub const F32_PI: f32 = f32::from_bits(0x4049_0fdb);
/// `[0x6fbb8238]` 地图域上界默认钳制边距（32.0f；真静态初始化体写入）。
pub const DEFAULT_CLAMP_MARGIN: f32 = f32::from_bits(0x4200_0000);

// ===== 共享底层取整与浮点原语（`e0314_models.py` 位级精确转录） =====

/// `FUN_6f052f30`：f32 位型向零截断为 `i32`（`|v| < 1.0` 返回 0）。
#[inline]
pub fn trunc_from_bits(v: u32) -> i32 {
    let e = ((v >> 23) & 0xFF) as i32;
    if e < 0x7F {
        return 0;
    }
    let m0 = (v & 0x007F_FFFF) | 0x0080_0000;
    let c = 0x96 - e;
    let m = if c >= 0 {
        if c >= 32 {
            0
        } else {
            m0 >> (c as u32)
        }
    } else {
        let sh = (-c) as u32;
        if sh >= 32 {
            0
        } else {
            m0.wrapping_shl(sh)
        }
    };
    let s: u32 = if (v >> 31) != 0 { u32::MAX } else { 0 };
    ((s ^ m).wrapping_sub(s)) as i32
}

/// `FUN_6f053a90`：向 −∞ 取整（输入/输出均为 f32 位型）。
#[inline]
pub fn floor_bits(v: u32) -> u32 {
    let e = (((v >> 23) & 0xFF) as i32) - 0x7F;
    if e < 0 {
        return if ((v >> 31) & 1) != 0 && (v << 1) != 0 {
            (-1.0f32).to_bits()
        } else {
            0.0f32.to_bits()
        };
    }
    if e >= 0x17 {
        return v;
    }
    let mask = ((0x8000_0000u32 as i32) >> (e + 8)) as u32;
    if ((v >> 31) & 1) == 0 {
        return v & mask;
    }
    let m = ((v & 0x007F_FFFF).wrapping_add(!mask)) & mask;
    let carry = m >> 23;
    let mant = m & 0x007F_FFFF;
    let exp = ((v >> 23) & 0xFF).wrapping_add(carry);
    (exp << 23) | mant | 0x8000_0000
}

/// 浮点 ÷32 指数位域减法技巧（`(v >= 0x3000000) ? v - 0x2800000 : 0`，无符号比较）。
#[inline]
pub const fn div32_trick(v: u32) -> u32 {
    if v >= 0x0300_0000 {
        v.wrapping_sub(0x0280_0000)
    } else {
        0
    }
}

/// `FUN_6f03d790` 浮点 ×32 技巧：指数域非零才加 `0x02800000`，零/非正规保持原样。
#[inline]
pub const fn grow32(v: u32) -> u32 {
    if (v & 0x7F80_0000) != 0 {
        v.wrapping_add(0x0280_0000)
    } else {
        v
    }
}

/// `FUN_6f7231a0` 取整技巧：`|v| + 65536.0 → (bits>>7)&0x7fff`，逻辑右移 31 位还原符号（负值不取负）。
#[inline]
pub fn magic_i16(fx: f32) -> i16 {
    let sign = (fx.to_bits() >> 31) & 1;
    let r = fx.abs() + 65536.0f32;
    let k0 = (r.to_bits() >> 7) & 0x7FFF;
    let k = (k0 ^ sign).wrapping_sub(sign);
    (k & 0xFFFF) as i16
}

/// `FUN_6f7329d0`：C 式截断除法 `(a + 2) / 4`（负数先 +3）。
#[inline]
pub const fn round4(a: i32) -> i32 {
    let mut v = a.wrapping_add(2);
    if v < 0 {
        v = v.wrapping_add(3);
    }
    v >> 2
}

/// `FUN_6f7712e0`：向零截断取低 dword（NaN / ±inf → 0）。
#[inline]
pub fn cvt_i32(x: f32) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    // 经 i64 中转截断低 32 位，对齐 Python `i32(int(x))` 与 x87 `__ftol2` 低 dword 语义。
    let v = (x as f64).trunc();
    if v >= (i64::MIN as f64) && v <= (i64::MAX as f64) {
        (v as i64) as i32
    } else {
        0
    }
}

/// SSE `cvttss2si`：向零截断；NaN / ±inf / 越界 → `i32::MIN`（`0x8000_0000`）。
#[inline]
pub fn trunc_div_neg(v: f32) -> i32 {
    if !v.is_finite() {
        return i32::MIN;
    }
    let t = (v as f64).trunc();
    if t < (i32::MIN as f64) || t > (i32::MAX as f64) {
        return i32::MIN;
    }
    t as i32
}

/// SSE `divss`：0/0 返回负静默 NaN `0xFFC0_0000`，非零 ÷0 返回 ±inf。
#[inline]
pub fn sdiv(a: f32, b: f32) -> f32 {
    if b == 0.0 {
        if a == 0.0 {
            return f32::from_bits(0xFFC0_0000);
        }
        return if a > 0.0 {
            f32::INFINITY
        } else {
            f32::NEG_INFINITY
        };
    }
    a / b
}

/// `clamp01`：按引擎 `comiss` 分支序（NaN 经 `!(v < 1.0)` 落入 `1.0`）。
#[inline]
pub fn clamp01(v: f32) -> f32 {
    if !(v < 1.0) {
        1.0
    } else if !(v > 0.0) {
        0.0
    } else {
        v
    }
}

/// `comiss` 链夹取（`lo > v → lo`；`v > hi → hi`；NaN 原样保留）。
#[inline]
pub fn clamp3(v: f32, lo: f32, hi: f32) -> f32 {
    if lo > v {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

/// 对局地形通行/形变＋Widget 聚合根（由 `TickExecCore` 持有，单源接入 JASS 桥）。
#[derive(Debug, Clone)]
pub struct TerrainWidgetState {
    pub terrain: TerrainGrid,
    pub pathing: PathGrid,
    map_pathing_domain: Option<TerrainDomain>,
    pub pf_blocked_d0: bool,
    pub pf_query_flag_d4: u32,
    pub deform: DeformManager,
    pub widgets: BTreeMap<i32, WidgetRecord>,
    /// JASS 域原点 `[Agile+0x6c/+0x70]`（默认与地形原点同步）。
    pub domain_origin: (f32, f32),
    /// `SetTerrainType` 中 `variation == -1` 时的 CRT `rand()` 输入值。
    pub brush_rand_value: u32,
    /// `SetTerrainType` `'NOTH'` 修饰键态（默认 `false`）。
    pub brush_ctrl_down: bool,
}

impl Default for TerrainWidgetState {
    fn default() -> Self {
        Self::new_with_terrain(TerrainGrid::new(15, 11, -1024.0, -768.0))
    }
}

impl TerrainWidgetState {
    /// 按给定地形格网构造完整域状态（同步建立 `4W × 4H` 通行格网）。
    pub fn new_with_terrain(terrain: TerrainGrid) -> Self {
        let pw = terrain.width().saturating_mul(4);
        let ph = terrain.height().saturating_mul(4);
        let origin = (terrain.origin_x(), terrain.origin_y());
        Self {
            terrain,
            pathing: PathGrid::new(pw, ph),
            map_pathing_domain: None,
            pf_blocked_d0: false,
            pf_query_flag_d4: 0,
            deform: DeformManager::new(),
            widgets: BTreeMap::new(),
            domain_origin: origin,
            brush_rand_value: 0,
            brush_ctrl_down: false,
        }
    }

    /// 装配世界启动期的 MP3W 格网（E-0298 事实⑥、E-0250 C11）。
    pub(crate) fn install_map_pathing(&mut self, terrain: TerrainRectInput, wpm: &WpmGrid) -> bool {
        let Some((x, y)) = terrain.origin else {
            return false;
        };
        let pathing_size = |corners: u32| corners.checked_sub(1)?.checked_mul(4);
        if !x.is_finite()
            || !y.is_finite()
            || pathing_size(terrain.width) != Some(wpm.width)
            || pathing_size(terrain.height) != Some(wpm.height)
        {
            return false;
        }
        let Some((rect, grid)) = terrain.rect().zip(PathGrid::from_wpm(wpm)) else {
            return false;
        };
        self.pathing = grid;
        self.map_pathing_domain = Some(TerrainDomain {
            min_x: rect.x_min,
            min_y: rect.y_min,
            max_x: rect.x_max,
            max_y: rect.y_max,
            margin: DEFAULT_CLAMP_MARGIN,
        });
        true
    }

    /// 运行时通行格网的世界坐标域。
    pub(crate) fn pathing_domain(&self) -> TerrainDomain {
        self.map_pathing_domain
            .unwrap_or_else(|| self.terrain.domain())
    }

    /// 以寻路掩码查询已装配地图格网的一格（E-0250 C25）。
    pub(crate) fn map_pathing_cell_passable(&mut self, point: [f32; 2], mask: u32) -> Option<bool> {
        let dom = self.map_pathing_domain?;
        let [x, y] = point;
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        // 先检查格域，避免超大有限坐标在引擎整数转换时绕回域内。
        if !(dom.min_x..dom.max_x).contains(&x) || !(dom.min_y..dom.max_y).contains(&y) {
            return Some(false);
        }
        let (col, row) = pathing_cell_of(x, y, dom.min_x, dom.min_y);
        let mut ctx = crate::world_runtime::motion_pathfind::PassableContext::new(mask);
        Some(self.pathing.cell_passable(col, row, &mut ctx))
    }

    /// 登记一个 Widget（CUnit/CDestructable/CItem/CWidget）。
    pub fn register_widget(&mut self, handle: i32, record: WidgetRecord) {
        self.widgets.insert(handle, record);
    }
}
