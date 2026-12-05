//! 食物上限（E-0333 ②／落码契约 H2；HUD-W 纯消费写码，2026-12-05）。
//!
//! `FUN_6f247ce0`＝min(供给格 `+0x80`, 上限格 `+0xa0`, `FUN_6f029ec0()`)。
//! 全局上限惰取：地图 Misc `FoodCeiling` 钳 `[1,300]`；两源皆空取缺省表
//! `0x6f951e90`=`[90,100]`——行选择子 1 ⇒ 行 1（100）、其余（0／2／−1／7）⇒
//! 行 0（90）；像内哨兵 `[0x6fb5930c]`=−1（缓存复位 `FUN_6f02b330` 写 −1）。
//!
//! **有意口径**：
//! - 行选择子 `[0x6fb592f0]` 的上游语义、两源（注册表 A／B）的对象身份未证
//!   （E-0333 未决）——模型取显式输入 [`Source`]，不绑定具体配置源；
//! - 地图侧 `FoodCeiling` 列表的解析面不在本模块（`world_runtime::economy::
//!   food_ceiling` 的缺省档仍取显式输入——接线归其归属窗）。
//!
//! 验收＝`tests/battle_hud_e0333.rs`（hudres-emu §2）。

/// 食物上限读原语 `FUN_6f247ce0`。
pub const READ_FOOD_CAP_VA: u32 = 0x6f24_7ce0;
/// 全局上限惰取体 `FUN_6f029ec0`。
pub const GLOBAL_CEILING_VA: u32 = 0x6f02_9ec0;
/// 缺省表（2 int）。
pub const DEFAULT_TABLE_VA: u32 = 0x6f95_1e90;
/// 缓存哨兵槽。
pub const CACHE_VA: u32 = 0x6fb5_930c;
/// 缓存复位体（写 −1）。
pub const CACHE_RESET_VA: u32 = 0x6f02_b330;
/// 供给格偏移（idx 4）。
pub const SUPPLY_CELL_OFF: usize = 0x80;
/// 上限格偏移（idx 6）。
pub const CEILING_CELL_OFF: usize = 0xa0;

/// 缺省表 `0x6f951e90`（hudres-emu §2 头行；Game.dll 字节门）。
pub const DEFAULT_TABLE: [i32; 2] = [90, 100];
/// 缓存哨兵（像内初值）。
pub const SENTINEL: i32 = -1;
/// 全局上限钳制域。
pub const CLAMP_RANGE: [i32; 2] = [1, 300];

/// 地图 Misc 源的 `FoodCeiling` 键（键在／不在与列表内容为显式输入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source<'a> {
    /// 两源皆无该键 ⇒ 取缺省表行。
    Absent,
    /// 键在，列表为首值源（空列表 ⇒ 读得 0 ⇒ 钳到 1）。
    List(&'a [i32]),
}

/// 行选择子→缺省表行（`cmp dword ptr [0x6fb592f0], 1`：1 ⇒ 行 1，其余 ⇒ 行 0）。
pub const fn default_row(row_selector: i32) -> usize {
    (row_selector == 1) as usize
}

/// 全局上限一次求值（不缓存）：地图源钳 `[1,300]`，缺源取缺省表行。
pub fn global_ceiling(row_selector: i32, source: Source) -> i32 {
    match source {
        Source::List(list) => list
            .first()
            .copied()
            .unwrap_or(0)
            .clamp(CLAMP_RANGE[0], CLAMP_RANGE[1]),
        Source::Absent => DEFAULT_TABLE[default_row(row_selector)],
    }
}

/// 缓存（哨兵 −1；首读求值后驻留，复位体写回 −1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cache {
    value: i32,
}

impl Cache {
    /// 哨兵态。
    pub const fn new() -> Self {
        Self { value: SENTINEL }
    }

    /// 缓存复位体 `FUN_6f02b330`（写 −1）。
    pub fn reset(&mut self) {
        self.value = SENTINEL;
    }

    /// 已求值（哨兵已清）。
    pub const fn filled(&self) -> bool {
        self.value != SENTINEL
    }

    /// 当前缓存值（哨兵态为 −1）。
    pub const fn value(&self) -> i32 {
        self.value
    }

    /// 惰取：`mov eax,[0x6fb5930c]; cmp eax,-1`——非哨兵直返缓存，否则求值
    /// 并写回。
    pub fn get(&mut self, row_selector: i32, source: Source) -> i32 {
        if !self.filled() {
            self.value = global_ceiling(row_selector, source);
        }
        self.value
    }
}

impl Default for Cache {
    fn default() -> Self {
        Self::new()
    }
}

/// 食物上限＝min(供给格, 上限格, 全局上限)（三格皆原值，不 `/10`）。
pub fn food_cap(supply_cell: i32, ceiling_cell: i32, global: i32) -> i32 {
    supply_cell.min(ceiling_cell).min(global)
}
