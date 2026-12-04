//! 运行期地形格读写与刷涂核（E-0314 契约 T1；Q1 静态＋真字节 825 读＋20 刷涂场景全闭）。

use crate::world_runtime::softfloat::soft_sub;

use super::{div32_trick, magic_i16, round4, trunc_from_bits, DEFAULT_CLAMP_MARGIN};

/// `GetTerrainType` JASS 入口。
pub const FN_GET_TERRAIN_TYPE: u32 = 0x6F1E_59C0;
/// `GetTerrainVariance` JASS 入口。
pub const FN_GET_TERRAIN_VARIANCE: u32 = 0x6F1E_5A10;
/// `GetTerrainCliffLevel` JASS 入口。
pub const FN_GET_TERRAIN_CLIFF_LEVEL: u32 = 0x6F1E_5920;
/// `SetTerrainType` JASS 入口。
pub const FN_SET_TERRAIN_TYPE: u32 = 0x6F1F_6C90;
/// 角点格键计算体 `FUN_6f7231a0`。
pub const FN_CORNER_KEY: u32 = 0x6F72_31A0;
/// 地图域钳制体 `FUN_6f02f150`。
pub const FN_WORLD_CLAMP: u32 = 0x6F02_F150;
/// 刷涂核 `FUN_6f71bf80`。
pub const FN_SET_TERRAIN_BRUSH: u32 = 0x6F71_BF80;
/// 内联默认变化权重抽取体 `FUN_6f7011a0`。
pub const FN_WEIGHTED_PICK: u32 = 0x6F70_11A0;
/// 渲染角点脏位通知锚 `FUN_6f742890`。
pub const FN_NOTIFY_CORNER_DIRTY: u32 = 0x6F74_2890;
/// 装载期尾段块后处理锚 `FUN_6f742250`。
pub const FN_TAIL_BLOCK_POST: u32 = 0x6F74_2250;
/// 装载期尾段过渡刷新锚 `FUN_6f723780`。
pub const FN_TAIL_TRANSITION_REFRESH: u32 = 0x6F72_3780;
/// 装载期尾段包围盒通知锚 `FUN_6f741c10`。
pub const FN_TAIL_BBOX_NOTIFY: u32 = 0x6F74_1C10;
/// `'NOTH'` 引擎序 fourCC（`bswap(0x4E4F5448)` = `0x48544F4E`）。
pub const FOURCC_NOTH_ENGINE: u32 = 0x4854_4F4E;

/// 0x1c 字节角点记录（`CTerrain+0xe4` 数组的单条镜像）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CornerRecord {
    /// `+0x00` 打包坐标 `(x9<<23) | (y9<<14) | z9`。
    pub rec0: u32,
    /// `+0x04` 格键（低 18 位 `& 0x3ffff`）。
    pub key_word: u32,
    /// `+0x08` `tile(0..3) | var(8..12) | level(16..19) | byteB(24..31)`。
    pub tile_word: u32,
    /// `+0x0c` 标志字（`bit0` 锁/`bit2` 过渡脏/`bit6=0x40` `'NOTH'`）。
    pub flags: u32,
    /// `+0x10..+0x1b` 其余三字（原样透传保留）。
    pub extra: [u32; 3],
}

impl CornerRecord {
    /// 按 `e0314_rig.py::set_corner` 精确格式构造一条角点记录。
    #[allow(clippy::too_many_arguments)]
    pub fn pack(
        col: u32,
        row: u32,
        w: u32,
        ox: f32,
        oy: f32,
        tile: u8,
        var: u8,
        level: u8,
        z9: u16,
        flags: u32,
        byte_b: u8,
    ) -> Self {
        let idx = (w + 1) * row + col;
        let x = ox + 128.0 * (col as f32);
        let y = oy + 128.0 * (row as f32);
        let x9 = ((x + 32768.0) / 128.0).floor() as u32;
        let y9 = ((y + 32768.0) / 128.0).floor() as u32;
        let rec0 = ((x9 & 0x1FF) << 23) | ((y9 & 0x1FF) << 14) | (u32::from(z9) & 0x1FF);
        let tile_word = u32::from(tile & 0x0F)
            | (u32::from(var & 0x1F) << 8)
            | (u32::from(level & 0x0F) << 16)
            | (u32::from(byte_b) << 24);
        Self {
            rec0,
            key_word: idx,
            tile_word,
            flags,
            extra: [0; 3],
        }
    }

    /// 转为与执行台一致的 7-dword 数组视图。
    #[inline]
    pub const fn as_dwords(&self) -> [u32; 7] {
        [
            self.rec0,
            self.key_word,
            self.tile_word,
            self.flags,
            self.extra[0],
            self.extra[1],
            self.extra[2],
        ]
    }

    /// 从 `rec0` 解码世界坐标 `(x, y)`（`e0314_models.py::corner_xy`）。
    #[inline]
    pub fn decode_xy(rec0: u32) -> (f32, f32) {
        let px = f32::from_bits(((rec0 >> 9) & 0x007F_C000) | 0x4780_0000) - 98304.0f32;
        let py = f32::from_bits((rec0 & 0x007F_C000) | 0x4780_0000) - 98304.0f32;
        (px, py)
    }

    /// 从 `rec0` 解码基面高度（`FUN_6f7232a0` 烘焙读法）。
    #[inline]
    pub fn decode_base_z(rec0: u32) -> f32 {
        f32::from_bits(((rec0 & 0x3FFF) | 0x0022_C000) << 9) - 6144.0f32
    }
}

/// 地图域矩形与钳制边距（`[0x6fbb82bc]+0x6c..+0x78`＋`[0x6fbb8238]`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerrainDomain {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
    pub margin: f32,
}

impl TerrainDomain {
    /// `FUN_6f02f150`：钳制 `(x, y)` 到 `[min, soft_sub(max, margin)]`。
    #[inline]
    pub fn clamp_xy(&self, x: f32, y: f32) -> (f32, f32) {
        let hx = soft_sub(self.max_x, self.margin);
        let hy = soft_sub(self.max_y, self.margin);
        let mut vx = if self.min_x <= x { x } else { self.min_x };
        if vx > hx {
            vx = hx;
        }
        let mut vy = if self.min_y <= y { y } else { self.min_y };
        if vy > hy {
            vy = hy;
        }
        (vx, vy)
    }
}

/// 渲染侧脏位与装载尾段观测日志（供测试与渲染桥核验）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TerrainDirtyLog {
    /// `FUN_6f742890(terrain, key, flags)` 记录列表（刷涂 `flags=4`，烘焙 `flags=1`）。
    pub corner_notifies: Vec<(u32, u32)>,
    /// `load_flag != 0` 时调用的尾段函数地址序列。
    pub tail_calls: Vec<u32>,
    /// `'NOTH'` 装载尾段写 `word[block+0x4c] |= 8` 的位记录。
    pub block_dirty_4c: u16,
}

/// 单次 `SetTerrainType` 刷涂改动摘要。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrushResult {
    /// 逐角改写项 `(row, col, tile_nibble, var_nibble, flags_lo16)`。
    pub changed: Vec<(u32, u32, Option<u8>, Option<u8>, u16)>,
    /// fourCC 查表结果：`None` 为空刷、`Some(-1)` 为未知或 `'NOTH'`、`Some(idx)` 为表下标。
    pub tile_index: Option<i32>,
}

/// `FUN_6f7011a0`：内联默认变化权重表抽取（`mgr+0xa0`，不按 tile 分）。
///
/// - 表计数 `<= 0` 恒返 `0`；
/// - `total = sum(weight)`，`span = total.wrapping_sub(1)`；
/// - `r = if span <= 0 { 1 } else { 1 + (rand_value % (span as u32)) as i32 }`；
/// - 返回首个累计权重 `>= r` 的 `value`，遍历尽返 `0`。
pub fn weighted_pick(table: &[(u32, i32)], count_gate: i32, rand_value: u32) -> u32 {
    if count_gate <= 0 || table.is_empty() {
        return 0;
    }
    let slice = &table[..table.len().min(count_gate as usize)];
    let mut total: i32 = 0;
    for &(_, wt) in slice {
        total = total.wrapping_add(wt);
    }
    let span = total.wrapping_sub(1);
    let r = if span <= 0 {
        1
    } else {
        1 + (rand_value % (span as u32)) as i32
    };
    let mut cum: i32 = 0;
    for &(val, wt) in slice {
        cum = cum.wrapping_add(wt);
        if r <= cum {
            return val;
        }
    }
    0
}

/// 地形角点管理器（`CTerrain` Q1 数据面镜像）。
#[derive(Debug, Clone)]
pub struct TerrainGrid {
    w: u32,
    h: u32,
    ox: f32,
    oy: f32,
    domain: TerrainDomain,
    records: Vec<CornerRecord>,
    /// 引擎序 tile 表（如 `Ldrt` 在表中存 `bswap(0x4C647274)` = `0x7472644C`）。
    tile_table: Vec<u32>,
    /// 内联默认变化权重表 `mgr+0xa0`（条目 `(value, weight)`；U-1 由宿主供给）。
    var_table: Vec<(u32, i32)>,
    /// 权重表计数门 `[mgr+0xa4]`（可设 `0`/`-1` 验证计数门）。
    var_count_gate: i32,
    /// `[terrain+0x938]` 粘滞脏旗。
    pub flag_938: u32,
    /// `[0x6fbed448]` 装载标志（运行期默认 0；U-2）。
    pub load_flag: u32,
    /// `[CTerrain+0x324]` 水体基色（E-0314 增补一 T6：`SetWaterBaseColor`
    /// `0x6f1f7d60` 无钳位打包写；构造器从静态只读全局 `[0x6fb6a508]` 复制的
    /// 默认值＝`0xFFFF_FFFF`，白色全不透明）。下游读点＝水色调制
    /// `FUN_6f72f6e0@0x6f72f71b`。
    pub water_base_color: u32,
    /// `[CTerrain+0x73c]` 水面形变开关（E-0314 增补一 T6：`SetWaterDeforms`
    /// `0x6f1f7da0` 32 位原样写、**不**归一化；构造器默认 `0`）。消费门
    /// `FUN_6f72f790@0x6f72f7cb`＝`cmp [edi+0x73c],0; je skip`（按非零判真）。
    pub water_deforms: u32,
    /// 渲染通知与尾段日志。
    pub dirty_log: TerrainDirtyLog,
}

/// `[CTerrain+0x324]` 初值源（`[0x6fb6a508]` 静态只读全局，E-0314 增补一）。
pub const WATER_BASE_COLOR_DEFAULT: u32 = 0xFFFF_FFFF;
/// `[CTerrain+0x73c]` 初值（`CTerrain::ctor@0x6f70c61a` 写 `0`）。
pub const WATER_DEFORMS_DEFAULT: u32 = 0;

/// `SetWaterBaseColor` 打包式（E-0314 增补一 T6，`0x6f1f7d63..8a`）：
/// `AARRGGBB`，逐参取低 8 位、**无钳位**。
pub const fn pack_water_base_color(red: i32, green: i32, blue: i32, alpha: i32) -> u32 {
    (((alpha as u32) & 0xFF) << 24)
        | (((red as u32) & 0xFF) << 16)
        | (((green as u32) & 0xFF) << 8)
        | ((blue as u32) & 0xFF)
}

impl TerrainGrid {
    /// 创建 `w × h` 格（`(w+1) × (h+1)` 角点）地形，默认 4 项常见 tile 与缺省权重表。
    pub fn new(w: u32, h: u32, ox: f32, oy: f32) -> Self {
        let mut records = Vec::with_capacity(((w + 1) * (h + 1)) as usize);
        for row in 0..=h {
            for col in 0..=w {
                records.push(CornerRecord::pack(col, row, w, ox, oy, 0, 0, 2, 128, 0, 0));
            }
        }
        let domain = TerrainDomain {
            min_x: ox,
            min_y: oy,
            max_x: ox + 128.0 * (w as f32),
            max_y: oy + 128.0 * (h as f32),
            margin: DEFAULT_CLAMP_MARGIN,
        };
        let default_tiles = [
            u32::from_be_bytes(*b"Ldrt").swap_bytes(),
            u32::from_be_bytes(*b"Ldro").swap_bytes(),
            u32::from_be_bytes(*b"VGrp").swap_bytes(),
            u32::from_be_bytes(*b"NotH").swap_bytes(),
        ];
        Self {
            w,
            h,
            ox,
            oy,
            domain,
            records,
            tile_table: default_tiles.to_vec(),
            var_table: Vec::new(),
            var_count_gate: 0,
            flag_938: 0,
            load_flag: 0,
            water_base_color: WATER_BASE_COLOR_DEFAULT,
            water_deforms: WATER_DEFORMS_DEFAULT,
            dirty_log: TerrainDirtyLog::default(),
        }
    }

    #[inline]
    pub const fn width(&self) -> u32 {
        self.w
    }

    #[inline]
    pub const fn height(&self) -> u32 {
        self.h
    }

    #[inline]
    pub const fn origin_x(&self) -> f32 {
        self.ox
    }

    #[inline]
    pub const fn origin_y(&self) -> f32 {
        self.oy
    }

    #[inline]
    pub const fn domain(&self) -> TerrainDomain {
        self.domain
    }

    #[inline]
    pub fn domain_mut(&mut self) -> &mut TerrainDomain {
        &mut self.domain
    }

    #[inline]
    pub fn records(&self) -> &[CornerRecord] {
        &self.records
    }

    #[inline]
    pub fn records_mut(&mut self) -> &mut [CornerRecord] {
        &mut self.records
    }

    #[inline]
    pub fn set_tile_table_jass(&mut self, fourccs: &[u32]) {
        self.tile_table = fourccs.iter().map(|v| v.swap_bytes()).collect();
    }

    #[inline]
    pub fn set_var_table(&mut self, table: Vec<(u32, i32)>, count_gate: i32) {
        self.var_table = table;
        self.var_count_gate = count_gate;
    }

    #[inline]
    pub fn corner_index(&self, col: u32, row: u32) -> usize {
        ((self.w + 1) * row + col) as usize
    }

    /// `FUN_6f7231a0`：世界坐标 → 角点格键（`& 0x3ffff`），越界返 `-1`。
    pub fn corner_key(&self, x: f32, y: f32) -> i32 {
        let fx = (x - self.ox) * 0.0078125f32 + 0.5f32;
        let fy = (y - self.oy) * 0.0078125f32 + 0.5f32;
        let col = i32::from(magic_i16(fx)) as u32;
        let row = i32::from(magic_i16(fy)) as u32;
        if col > self.w || row > self.h {
            return -1;
        }
        let idx = ((self.w + 1) * row + col) as usize;
        (self.records[idx].key_word & 0x3FFFF) as i32
    }

    /// 世界坐标 → 角点列/行（`FUN_6f7231a0` 同式 `*0.0078125 + 0.5` 后
    /// `magic_i16` 取整）；越界 `None`。
    ///
    /// E-0314 增补一 T6：`FUN_6f727660(deform, col, row)` 需按角点格取形变
    /// 高度，本函数给出该格坐标（与 [`Self::corner_key`] 同一取整体）。
    pub fn corner_cell(&self, x: f32, y: f32) -> Option<(u32, u32)> {
        let fx = (x - self.ox) * 0.0078125f32 + 0.5f32;
        let fy = (y - self.oy) * 0.0078125f32 + 0.5f32;
        let col = i32::from(magic_i16(fx)) as u32;
        let row = i32::from(magic_i16(fy)) as u32;
        (col <= self.w && row <= self.h).then_some((col, row))
    }

    fn cell_of_key(&self, key: u32) -> Option<&CornerRecord> {
        let stride = self.w + 1;
        let row = key / stride;
        let col = key % stride;
        if col > self.w || row > self.h {
            return None;
        }
        self.records.get((stride * row + col) as usize)
    }

    /// `SetWaterBaseColor@0x6f1f7d60`（E-0314 增补一 T6）：写 `[CTerrain+0x324]`。
    ///
    /// 打包式逐参取低 8 位（`0x6f1f7d63..8a` 三个 `movzx reg, al` ＋
    /// `shl ecx, 8; or ecx, eax`），**无 `[0,255]` 钳位**——真字节
    /// `Q3-COL-*`（`(256,257,513,258)→0x02000101`、`(-1,-2,-3,-4)→0xfcfffefd`、
    /// `(256,512,768,1024)→0x00000000`）实证截断而非饱和。
    pub fn set_water_base_color(&mut self, red: i32, green: i32, blue: i32, alpha: i32) -> u32 {
        let packed = pack_water_base_color(red, green, blue, alpha);
        self.water_base_color = packed;
        packed
    }

    /// `SetWaterDeforms@0x6f1f7da0`（E-0314 增补一 T6）：`mov dword ptr
    /// [CTerrain+0x73c], val` **32 位原样**（不归一化；真字节 `Q3-DEF-*`
    /// `0/1/42/-1/0x100` 逐位落槽）。
    pub fn set_water_deforms(&mut self, value: u32) {
        self.water_deforms = value;
    }

    /// 形变门判真面（`FUN_6f72f790@0x6f72f7cb` 的 `cmp [edi+0x73c],0; je`）。
    pub const fn water_deforms_enabled(&self) -> bool {
        self.water_deforms != 0
    }

    /// `GetTerrainType@0x6f1e59c0`：返 JASS 大端序 fourCC（越界/越表返 `0`）。
    pub fn get_terrain_type(&self, x: f32, y: f32) -> u32 {
        let key = self.corner_key(x, y);
        if key == -1 {
            return 0;
        }
        let Some(rec) = self.cell_of_key(key as u32) else {
            return 0;
        };
        let t = (rec.tile_word & 0x0F) as usize;
        self.tile_table.get(t).map(|v| v.swap_bytes()).unwrap_or(0)
    }

    /// `GetTerrainVariance@0x6f1e5a10`。
    pub fn get_terrain_variance(&self, x: f32, y: f32) -> i32 {
        let key = self.corner_key(x, y);
        if key == -1 {
            return 0;
        }
        self.cell_of_key(key as u32)
            .map(|rec| ((rec.tile_word >> 8) & 0x1F) as i32)
            .unwrap_or(0)
    }

    /// `GetTerrainCliffLevel@0x6f1e5920`（经 `FUN_6f02f150` 钳制与四分之一格 `round4`）。
    pub fn get_terrain_cliff_level(&self, x: f32, y: f32) -> i32 {
        let (vx, vy) = self.domain.clamp_xy(x, y);
        let ix = trunc_from_bits(div32_trick(soft_sub(vx, self.domain.min_x).to_bits())) as u32;
        let iy = trunc_from_bits(div32_trick(soft_sub(vy, self.domain.min_y).to_bits())) as u32;
        let w1 = (self.w + 1) * 4;
        let h1 = (self.h + 1) * 4;
        if ix >= w1 || iy >= h1 {
            return -1;
        }
        let c = round4(ix as i32) as u32;
        let r = round4(iy as i32) as u32;
        let idx = ((self.w + 1).wrapping_mul(r).wrapping_add(c)) as usize;
        self.records
            .get(idx)
            .map(|rec| ((rec.tile_word >> 16) & 0x0F) as i32)
            .unwrap_or(-1)
    }

    /// `SetTerrainType@0x6f1f6c90 → FUN_6f71bf80` 刷涂核（Q1-b 20 场景逐 dword 闭合）。
    #[allow(clippy::too_many_arguments)]
    pub fn set_terrain_type(
        &mut self,
        x: f32,
        y: f32,
        terrain_type: u32,
        variation: i32,
        area: i32,
        shape: i32,
        rand_value: u32,
        ctrl_down: bool,
    ) -> BrushResult {
        let tid = terrain_type.swap_bytes();
        if tid == 0 {
            return BrushResult {
                changed: Vec::new(),
                tile_index: None,
            };
        }
        let (vx, vy) = if tid == FOURCC_NOTH_ENGINE {
            (x - 64.0f32, y - 64.0f32)
        } else {
            (x, y)
        };
        let key = self.corner_key(vx, vy);
        let tidx: i32 = if tid == FOURCC_NOTH_ENGINE {
            -1
        } else {
            self.tile_table
                .iter()
                .position(|&v| v == tid)
                .map(|i| i as i32)
                .unwrap_or(-1)
        };
        if key == -1 || area <= 0 {
            return BrushResult {
                changed: Vec::new(),
                tile_index: Some(tidx),
            };
        }
        let idx = key as u32;
        let stride = self.w + 1;
        let row_c = (idx / stride) as i32;
        let col_c = (idx % stride) as i32;
        let c0 = (col_c - area + 1).max(0) as u32;
        let c1 = (col_c + area - 1).min(self.w as i32) as u32;
        let r0 = (row_c - area + 1).max(0) as u32;
        let r1 = (row_c + area - 1).min(self.h as i32) as u32;
        let is_circle = shape == 0;
        let flag19 = !ctrl_down;
        let mut changed = Vec::new();
        for r in r0..=r1 {
            for c in c0..=c1 {
                let ci = (stride * r + c) as usize;
                let rec = self.records[ci];
                if (rec.flags & 1) != 0 {
                    continue;
                }
                let dx = (c as i32 - col_c) as f32;
                let dy = (r as i32 - row_c) as f32;
                let d = ((dy * dy + dx * dx) as f64).sqrt() as f32;
                let t = if area > 1 { d / ((area - 1) as f32) } else { d };
                if is_circle && t > 1.0f32 {
                    continue;
                }
                let (new_tile_word, new_flags, tix_use, var_use) = if tid == FOURCC_NOTH_ENGINE {
                    let word = if flag19 {
                        rec.flags | 0x40
                    } else {
                        rec.flags & !0x40
                    };
                    let nf = (rec.flags & 0xFFFF_0000) | (word & 0xFFFF);
                    (rec.tile_word, nf, None, None)
                } else {
                    let b8 = (rec.tile_word & 0xFFFF_FFF0) | ((tidx as u32) & 0x0F);
                    let var = if variation != -1 {
                        variation as u32
                    } else {
                        weighted_pick(&self.var_table, self.var_count_gate, rand_value)
                    };
                    let b9 = (b8 & 0xFFFF_E0FF) | ((var & 0x1F) << 8);
                    let word = rec.flags & !0x04;
                    let nf = (rec.flags & 0xFFFF_0000) | (word & 0xFFFF);
                    (b9, nf, Some((tidx as u8) & 0x0F), Some((var as u8) & 0x1F))
                };
                if (new_tile_word & 0x0F) == (rec.tile_word & 0x0F)
                    && ((new_tile_word >> 8) & 0x1F) == ((rec.tile_word >> 8) & 0x1F)
                    && (new_flags & 0xFFFF) == (rec.flags & 0xFFFF)
                {
                    continue;
                }
                self.records[ci].tile_word = new_tile_word;
                self.records[ci].flags = new_flags;
                let k = rec.key_word & 0x3FFFF;
                self.dirty_log.corner_notifies.push((k, 4));
                self.flag_938 = 1;
                changed.push((r, c, tix_use, var_use, (new_flags & 0xFFFF) as u16));
            }
        }
        if !changed.is_empty() && self.load_flag != 0 {
            if tid == FOURCC_NOTH_ENGINE {
                self.dirty_log.block_dirty_4c |= 8;
                self.dirty_log.tail_calls.push(FN_TAIL_BLOCK_POST);
            }
            self.dirty_log.tail_calls.push(FN_TAIL_TRANSITION_REFRESH);
            self.dirty_log.tail_calls.push(FN_TAIL_BBOX_NOTIFY);
        }
        BrushResult {
            changed,
            tile_index: Some(tidx),
        }
    }
}
