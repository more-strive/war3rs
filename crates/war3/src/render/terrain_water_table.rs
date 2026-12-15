//! 水层表装载映射（`Water.slk` → `WaterLevelInfo`；E-0300 增补十一 D／F.4 节消费·W13 写码窗；
//! 零新 REA job）。
//!
//! # 证据契约（Game.dll `e04d1716…` 真字节 `uc_emu32` 对拍；摘要
//! `evidence/summaries/e0300-w12-zbounds-predicates.txt` 四节，0 不符）
//!
//! | 体 | 式 | 本层转录 |
//! |---|---|---|
//! | 装载链 | `FUN_6f76e960`(w3e)→`6f72f180`→`6f702d60(...,6f743bf0)`→`6f743bf0`→`6f72ee70`→`FUN_6f72b160(1)`（扫 `byte[rec+0xc]&0x10` 有水才建）→`FUN_6f73bc40(ctx+0x308,1)`→`FUN_6f735030`（`TSGrowableArray<WaterLevelInfo>`，跨步 `0x17c`，写 `ctx+0x308/+0x30c/+0x310`，子构造 `FUN_6f70e1a0`）→`FUN_6f743ec0`→`6f727df0`→`6f719230`（`CWaterDB` `6f6c0810` 读 `TerrainArt\Water.slk`·51 列语料按名解析 49 列——AUDIO-EV23①）→`FUN_6f743420` | [`WaterSlkTable`]·[`WaterLevelInfo`]·[`has_water_corners`] |
//! | `FUN_6f6c6130(alphaMode)` | `{0→2, 1→3, 2→4, 3→5, 4→1, else→0}`（写 `WaterLevelInfo+0x154`＝传 `FUN_6f704950` 之 `fmt`/blend mode） | [`water_alpha_to_blend`] |
//! | `FUN_6f743420` 态掩码 | `+0x158 = (lighting != 0) ? 8 : 9`（`8`=开灯禁深写、`9`=关灯禁深写）；`+0x108 = height * 128.0`；`+0x10c = cells`；`minX/minY/maxX/maxY/rateX/rateY` 乘 `1/(cells*128.0)`（Z 轴不变）；`+0x140/+0x144` 按 `"%s%02d"` 装载 `numTex` 张纹理（失败退纯色 `0x400000c0`） | [`water_lighting_to_state`]·[`WaterLevelInfo::from_row`] |
//! | `FUN_6f743ec0`／`FUN_6f6c8d20` | `mode==2` 拼 `"%cDee"`、否则 `"%cSha"`（失败退 `'L'`）；**little-endian** 4CC 打包 `[+3]<<24 \| [+2]<<16 \| [+1]<<8 \| [+0]`（勘正 W12-5） | [`water_id_for_tileset`]·[`pack_fourcc_le`] |
//! | 岸波旗 `ctx+0x964/968/96c` | `964`=水波总开关（ctor `1`／setter `FUN_6f722210`）；`968`=悬崖岸波（`(w3i_flags>>11)&1` via `FUN_6f722100`）；`96c`=缓坡岸波（`(w3i_flags>>12)&1` via `FUN_6f7221e0`） | [`ShoreWaveFlags`] |
//! | 渲染入口 | 世界分派 `FUN_6f76f060` case 7→`FUN_6f714040`（`ctx+0x970&0x10` 门→`FUN_6f726500` 包围球→延迟回调 `0x6f743b20`→`FUN_6f737960`，排序队列优先级 `-100`） | 地址锚 |
//!
//! # 按名解析与列位映射＋岸波拼径真形（E-0134 增补 AUDIO-EV23 消费注记·2026-12-16）
//!
//! - **语料表头 join（定谳①）**：生效档 `War3X.mpq` `TerrainArt\Water.slk`（12863B，
//!   sha256 `8c5b8580…f699`）共 **51 列**＝引擎 49 名全在（49/49）＋表外恰两列
//!   {`waterID`@X1, `InBeta`@X51}；引擎索引→语料列位三段错位（`height` 0→X2／
//!   `impassable` 7→X3／mm 四色 44..47→X5..X8／`version` 48→X50），49 名无一与语料位
//!   重合＝**纯位置读法机械排除**（按位读 `height` 将取到 X1 行键串「LSha」）。
//! - **按名解析为唯一自洽读法**：机制佐证＝`CWaterDB` ctor（`FUN_6f6c0810`）头段 49 名
//!   表逐名环（`0x6f6c0850 mov esi,0x6fa510d8`／`0x6f6c0866 call FUN_6f6c5880`／
//!   `0x6f6c086e cmp esi,0x6fa5119c`·EV21 S1 复钉）＋`FUN_6f6c5880`＝按名注册体
//!   （[0x6f6c5880,0x6f6c58f8) ret 8·条目 0x6c 步长 {hash=`FUN_6f6ce7d0`(名)／value／
//!   名串≤0x64}＝名→列槽注册映射）；本层 [`WaterSlkTable::parse`] 按表头列名匹配取列
//!   ＝同构读法。字段注 `[N]`＝引擎列名表序（0 基），**非语料 X 位**。
//! - **岸波拼径真形（定谳②·勘误候选待 EV22 档裁定）**：Storm!Ordinal_578 调用站
//!   （站 `0x6f6e4dc9 push 0x6fa5308c`）fmt 常量字节钉 `b"%s\%s\%s%1d%s\0"`
//!   ——EV22②「'%s\%s\%s'」为截写，栈参 j 与 `'.mdl'`（`0x6f970c50`）非死参，实为
//!   %1d（变体号 j·单字符宽）与 %s（扩展名）的格式消费位＝真拼径
//!   **{shoreDir}\{shoreXFile}\{shoreXFile}{j}.mdl**（j∈[0,Var)＝`FUN_6f704ee0(0,计数)`
//!   随机域·Var 列计数即 j 域上界）；旁证常量 `0x6fa53070`='waterID'（行键列名）／
//!   `0x6fa53078`='TerrainArt\Water'（路径基·ctor push 对）。
//! - **真拼径可达性（定谳③·shoreslk [D] NO-HIT 翻案）**：四组 .mdx 全命中＝LSha
//!   `Shoreline0.mdx`→war3.mpq 1890B／OC `ShorelineOutsideCorner0.mdx`→1478B／
//!   IC `ShorelineInsideCorner0.mdx`→1159B／OSha `OutlandShoreline0.mdx`→War3X.mpq
//!   1179B；.mdl 形四组全零命中＝**语料存 .mdx**（NO-HIT 根因＝裸名+无变体号+无扩展名
//!   三缺，非资产缺失——E-0300 增补二十二 §5「资产名不在四档可达名集」结论按本条收窄）。
//! - **缺省值语义（定谳⑤·语料 18 行全 `*Sha`·零 Dee 行）**：`alphaMode` 全 0（→
//!   [`water_alpha_to_blend`] 档 2 全行）；`lighting` {0: DSha/CSha/GSha, 1: 余 15}；
//!   `cells` 全 2（→1/(cells×128)=1/256）；`texOffset` 全 0；min/max 六域全 0；
//!   rateX=rateY=8·rateZ=1；**revX=revY=1 全行＝往复模式恒开**（环绕模式零行）；
//!   height {−0.6×2, −0.7×14, −0.75×1, −1.5×1}；texRate {12×7, 15×11}；零 Dee 行＝
//!   `"%cSha"`/`"%cDee"` 双档行查找的 Dee 支在语料恒落空（e0300 L2347 行空回退链
//!   语料面闭合）。
//!
//! # 岸波精灵串列组装载链与列号公式（E-0134 增补 AUDIO-EV22①②③ 消费注记·2026-12-16 轮 51）
//!
//! - **装载环（定谳③）**：`Water.slk` 行装载尾段 `FUN_6f719230` 三组环（站 0x6f7193fd/06/14/21/
//!   3e/52/57/61）→ **行 `+0x184`＝三组计数、`+0x190`＝三组串基（`0x104`/串·`0x208`/组）**
//!   ＝组序 shoreS/shoreOC/shoreIC。
//! - **组计数取值体 `FUN_6f6e4e20`（定谳①）**：24 条 thiscall(ecx=行)·栈参组 i·ret 8；组→Var 列
//!   三臂 **`col_Var(i)=23+2i`**（i==0→23 shoreSVar／i==1→25 shoreOCVar／i==2→27 shoreICVar）尾跳
//!   行 vt 槽 6 整数取值体 `FUN_6f6cf0f0`；i∉{0,1,2} 返 0。
//! - **组串取值体 `FUN_6f6e4d10`（定谳②）**：84 条 thiscall(ecx=行)·栈参 {行,组 i,目的 buf,
//!   0x104,j}·ret 0x14；`j==-1` 臂→`FUN_6f704ee0(0,计数)` 随机变体（MSVCR120!`rand()%range+lo`）；
//!   vt 槽 5 字符串取值体 `FUN_6f6d0d30` 取 **col 21 `shoreDir`** 前缀；File 列三臂
//!   **`col_File(i)=22+2i`**（22 shoreSFile／24 shoreOCFile／26 shoreICFile）；尾 **Storm!Ordinal_578**
//!   （thunk 0x6f1205d4·站 0x6f6e4dd7）组装第 j 个精灵路径——真形（fmt `0x6fa5308c` 截写勘误候选）
//!   与语料 .mdx 可达性见上文 AUDIO-EV23 节定谳②③，消费端注记见
//!   [`crate::render::terrain_water_geom::shore_sprite`] 模块头拼径链节。
//! - **跨域 join（定谳③）**：`FUN_6f6f1c80`（tilesetSpecific 门预载走查器·e0281 域）同调两体（站
//!   0x6f6f1e74/0x6f6f1e9b·E0281-WALK-EV 轮 50 字节钉升格）＝其调用域侧归 e0281 窗；列号公式与
//!   工程侧列位对照见本模块头 AUDIO-EV23 节（`shoreSFile..shoreICVar`＝语料 X28..X33）。
//!
//! # 边界（如实）
//!
//! - 本模块闭合 `LayerTableLoad`（`Water.slk` 装载映射与 `+0x154/+0x158` 态式）；
//! - 水体每块网格几何、深度色 256 项 LUT、帧动画步进、岸波门与绘制提交全链已由 E-0300 增补十二
//!   （W14/W15）落入 [`crate::render::terrain_water_geom`] 并销案 `LayerRingBand`；岸波 MDX 精灵
//!   渲染子系统归独立精灵呈现面。

use crate::render::terrain_block_bounds::WATER_FLAG_BIT;
use crate::render::terrain_normal::CornerRecordLoad;
use crate::slk::parse_slk;

// ── 地址与常量锚 ──

/// `FUN_6f72b160`（水层表初始化入口：扫角点 `flags12 & 0x10` 有水才建）。
pub const FN_WATER_LAYER_INIT: u32 = 0x6f72_b160;
/// `FUN_6f73bc40`（`ctx+0x308` 水层数组扩容包装）。
pub const FN_WATER_ARRAY_GROW: u32 = 0x6f73_bc40;
/// `FUN_6f735030`（`TSGrowableArray<WaterLevelInfo>` 重设尺寸，写 `ctx+0x308/+0x30c/+0x310`）。
pub const FN_WATER_ARRAY_RESIZE: u32 = 0x6f73_5030;
/// `FUN_6f70e1a0`（`WaterLevelInfo` 元素构造）。
pub const FN_WATER_ELEM_CTOR: u32 = 0x6f70_e1a0;
/// `FUN_6f743ec0`（tileset 字符＋模式→水 4CC，失败退 `'L'`）。
pub const FN_WATER_ID_FOR_TILESET: u32 = 0x6f74_3ec0;
/// `FUN_6f727df0`（按 4CC 获取 `CWaterDB` 行）。
pub const FN_WATER_DB_GET_ROW: u32 = 0x6f72_7df0;
/// `FUN_6f719230`（`CWaterDB` 行构造）。
pub const FN_WATER_DB_ROW_CTOR: u32 = 0x6f71_9230;
/// `FUN_6f6c0810`（`CWaterDB` 构造：开 `TerrainArt\Water.slk`）。
pub const FN_WATER_DB_CTOR: u32 = 0x6f6c_0810;
/// `FUN_6f6c6130`（`Water.slk alphaMode` → `blend_mode` 映射）。
pub const FN_WATER_ALPHA_TO_BLEND: u32 = 0x6f6c_6130;
/// `FUN_6f6c8d20`（4CC 串 → little-endian `u32`；W12-5）。
pub const FN_FOURCC_LE: u32 = 0x6f6c_8d20;
/// `FUN_6f743420`（从 `CWaterDB` 行填充 `WaterLevelInfo` 条目）。
pub const FN_WATER_POPULATE: u32 = 0x6f74_3420;
/// `FUN_6f714040`（水体渲染提交入口；`FUN_6f76f060` case 7）。
pub const FN_WATER_RENDER_SUBMIT: u32 = 0x6f71_4040;
/// `0x6f743b20`（水体排序队列延迟回调→`FUN_6f737960`）。
pub const FN_WATER_RENDER_CALLBACK: u32 = 0x6f74_3b20;
/// `FUN_6f737960`（层环单层绘制体）。
pub const FN_WATER_RING_DRAW: u32 = 0x6f73_7960;
/// `FUN_6f722210`（`ctx+0x964` 水波总开关 setter）。
pub const FN_SET_WAVES_ENABLED: u32 = 0x6f72_2210;
/// `FUN_6f722100`（`ctx+0x968` 悬崖岸波 setter）。
pub const FN_SET_CLIFF_SHORE_WAVES: u32 = 0x6f72_2100;
/// `FUN_6f7221e0`（`ctx+0x96c` 缓坡岸波 setter）。
pub const FN_SET_ROLLING_SHORE_WAVES: u32 = 0x6f72_21e0;

/// `TerrainArt\Water.slk` 归档内路径（生效档 `War3X.mpq` 12863B——AUDIO-EV23①；
/// 覆盖序下 war3.mpq 47 列旧 RoC 版被盖，见 E-0300 增补二十二 §5）。
pub const WATER_SLK_PATH: &str = "TerrainArt\\Water.slk";
/// `WaterLevelInfo` 条目跨步（字节）。
pub const WATER_LEVEL_INFO_STRIDE: usize = 0x17c;
/// 水纹理装载失败回落纯色（`0x400000c0`）。
pub const WATER_FALLBACK_SOLID_COLOR: u32 = 0x4000_00c0;
/// 水体排序队列提交优先级（`FUN_6f1390c0`）。
pub const WATER_SORT_PRIORITY: i32 = -100;
/// `CWaterDB` 列名表长度（`0x6fa510d8..0x6fa5119c`，49 列；ctor 经 `FUN_6f6c5880`
/// 按名注册——AUDIO-EV23①）。语料 `Water.slk` 51 列＝49 名全在＋表外两列
/// {`waterID`@X1, `InBeta`@X51}。
pub const WATER_DB_COLUMN_COUNT: usize = 49;
/// 水面高度换算系数（`height × 128.0`）。
pub const WATER_HEIGHT_SCALE: f32 = 128.0;

// ── 纯映射原语 ──

/// `FUN_6f6c6130`：`Water.slk[5] alphaMode` → 混合模式 `blend_mode`（写入 `+0x154`）。
///
/// 映射：`{0→2, 1→3, 2→4, 3→5, 4→1, else→0}`，值域完全落入 6 档合法表 `0..=5`。
/// （`[5]`＝引擎列名表序；语料全行 0→档 2——AUDIO-EV23⑤。）
pub const fn water_alpha_to_blend(alpha_mode: u32) -> u32 {
    match alpha_mode {
        0 => 2,
        1 => 3,
        2 => 4,
        3 => 5,
        4 => 1,
        _ => 0,
    }
}

/// `FUN_6f743420@0x6f743505..14`：`Water.slk[6] lighting` → 设备态 `record_mask`（写入 `+0x158`）。
///
/// `lighting != 0` → `8`（开灯禁深写），否则 `9`（关灯禁深写）。
/// （`[6]`＝引擎列名表序；语料 {0: DSha/CSha/GSha, 1: 余 15}→`8`/`9` 二档——AUDIO-EV23⑤。）
pub const fn water_lighting_to_state(lighting: u32) -> u32 {
    if lighting != 0 {
        8
    } else {
        9
    }
}

/// `FUN_6f6c8d20`：4 字节 4CC 按 **little-endian** 打包为 `u32`
/// （`[3]<<24 | [2]<<16 | [1]<<8 | [0]`；勘正 W12-5，非 big-endian）。
pub const fn pack_fourcc_le(bytes: [u8; 4]) -> u32 {
    u32::from_le_bytes(bytes)
}

/// 拼出 tileset 对应的 4 字节水 ID：`mode == 2` → `"%cDee"`，否则 `"%cSha"`。
///
/// 语料面（AUDIO-EV23⑤）：18 行全 `*Sha`·零 Dee 行＝`"%cDee"` 支在语料恒落空
/// （e0300 L2347 行空回退链语料面闭合）。
pub const fn water_id_bytes(tileset_char: u8, mode: u32) -> [u8; 4] {
    if mode == 2 {
        [tileset_char, b'D', b'e', b'e']
    } else {
        [tileset_char, b'S', b'h', b'a']
    }
}

/// `FUN_6f743ec0` → `FUN_6f6c8d20`：tileset 字符＋模式 → little-endian 4CC `u32`。
pub const fn water_id_for_tileset(tileset_char: u8, mode: u32) -> u32 {
    pack_fourcc_le(water_id_bytes(tileset_char, mode))
}

/// `FUN_6f72b160` 前置门：角点数组中是否存在任一 `byte[rec+0xc] & 0x10 != 0` 的水域角。
pub fn has_water_corners(records: &[CornerRecordLoad]) -> bool {
    records.iter().any(|r| r.flags12 & WATER_FLAG_BIT != 0)
}

// ── 岸波旗（ctx+0x964/968/96c） ──

/// `CTerrain` 岸波与水波开关旗（`ctx+0x964 / +0x968 / +0x96c`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShoreWaveFlags {
    /// `ctx+0x964`：水波总开关（`FUN_6f70be00` ctor 置 `1`；setter `FUN_6f722210`）。
    pub waves_enabled: bool,
    /// `ctx+0x968`：悬崖岸波（`FUN_6f76e960@0x6f76ea43..57` 取 `(w3i_flags >> 11) & 1` via `FUN_6f722100`）。
    pub cliff_shore_waves: bool,
    /// `ctx+0x96c`：缓坡岸波（`FUN_6f76e960@0x6f76ea5c..70` 取 `(w3i_flags >> 12) & 1` via `FUN_6f7221e0`）。
    pub rolling_shore_waves: bool,
}

impl ShoreWaveFlags {
    /// 从地图信息 `w3i_flags` 构造（`waves_enabled` 沿 ctor 缺省 `true`）。
    pub const fn from_w3i_flags(w3i_flags: u32) -> Self {
        Self {
            waves_enabled: true,
            cliff_shore_waves: ((w3i_flags >> 11) & 1) != 0,
            rolling_shore_waves: ((w3i_flags >> 12) & 1) != 0,
        }
    }

    /// `FUN_6f721d60`：岸波总开关 `waves_enabled && (cliff_shore_waves || rolling_shore_waves)`。
    pub const fn any_active(self) -> bool {
        self.waves_enabled && (self.cliff_shore_waves || self.rolling_shore_waves)
    }
}

// ── Water.slk 解析与 WaterLevelInfo 装载映射 ──

/// `TerrainArt\Water.slk` 单行（`CWaterDB` 装载消费子集）。
///
/// 字段注 `[N]`＝引擎列名表序（`0x6fa510d8..`，0 基）——**非语料 X 位**（引擎索引→
/// 语料列位错位·AUDIO-EV23①）；本层解析按表头列名匹配取列（[`WaterSlkTable::parse`]）。
/// 语料另有 `impassable`(X3)／mm 四色(X5..X8)／`shoreDir`(X27)／岸波 File/Var 六列
/// （`shoreSFile..shoreICVar`·引擎列 22..27·语料 X28..X33）／`version`(X50)／`InBeta`(X51)
/// 列不在本子集（岸波 File/Var 列供拼径真形与串列组装载链＝列号公式 col_Var(i)=23+2i／
/// col_File(i)=22+2i——见模块头注 AUDIO-EV22 节与 AUDIO-EV23 节定谳②③）。
#[derive(Debug, Clone, PartialEq)]
pub struct WaterSlkRow {
    /// 行键 4CC（如 `*b"LSha"`；语料 X1 `waterID` 列＝引擎 49 名表外列·值=行键恒等
    /// ——AUDIO-EV23①⑤）。
    pub water_id: [u8; 4],
    /// `[0] height`（引擎列名表序 0·语料 X2；SLK 原始值，乘 `128.0` 后入
    /// `WaterLevelInfo+0x108`。语料值域 {−0.6×2, −0.7×14, −0.75×1, −1.5×1}
    /// ——AUDIO-EV23⑤）。
    pub height: f32,
    /// `[1] texFile`（引擎列 1·语料 X4；纹理路径前缀，按 `"%s%02d"` 拼接）。
    pub tex_file: String,
    /// `[2] numTex`（引擎列 2·语料 X9；帧纹理张数。语料 45 帧 `Water00..44.blp`
    /// 全命中＝.blp 语料面——AUDIO-EV23④）。
    pub num_tex: u32,
    /// `[3] texRate`（引擎列 3·语料 X10；语料值域 {12×7, 15×11}——AUDIO-EV23⑤）。
    pub tex_rate: f32,
    /// `[4] texOffset`（引擎列 4·语料 X11；语料全行 0——AUDIO-EV23⑤）。
    pub tex_offset: u32,
    /// `[5] alphaMode`（引擎列 5·语料 X12；SLK 原始整数，经 `FUN_6f6c6130` 映到
    /// `+0x154`。语料全行 0→档 2——AUDIO-EV23⑤）。
    pub alpha_mode: u32,
    /// `[6] lighting`（引擎列 6·语料 X13；非零→`8`、零→`9` 入 `+0x158`。语料
    /// {0: DSha/CSha/GSha, 1: 余 15}——AUDIO-EV23⑤）。
    pub lighting: u32,
    /// `[8] cells`（引擎列 8·语料 X14；UV 缩放周期格数，写入 `+0x10c`。语料全行 2
    /// ——AUDIO-EV23⑤）。
    pub cells: u32,
    /// `[9..11] minX/minY/minZ`（引擎列名表序·语料 X15..X17——探针 POS_MAP chk
    /// 49/49 PASS·AUDIO-EV23①；语料全行 0——AUDIO-EV23⑤）。
    pub min_xyz: [f32; 3],
    /// `[12..14] maxX/maxY/maxZ`（引擎列名表序·语料 X18..X20——探针 POS_MAP chk
    /// 49/49 PASS·AUDIO-EV23①；语料全行 0——AUDIO-EV23⑤）。
    pub max_xyz: [f32; 3],
    /// `[15..17] rateX/rateY/rateZ`（引擎列名表序·语料 X21..X23——探针 POS_MAP chk
    /// 49/49 PASS·AUDIO-EV23①；语料 rateX=rateY=8·rateZ=1 全行——AUDIO-EV23⑤）。
    pub rate_xyz: [f32; 3],
    /// `[18]/[19] revX/revY`（引擎列 18/19·语料 X24/X25——探针 POS_MAP chk 49/49
    /// PASS·AUDIO-EV23①；UV 往复旗——`FUN_6f715270` 钳界翻向支选择。语料全行
    /// 1＝往复模式恒开、环绕模式零行——AUDIO-EV23⑤）。
    pub rev_x: bool,
    pub rev_y: bool,
    /// `[28..31] Smin_A/Smin_R/Smin_G/Smin_B`（CWaterDB 列名表 `0x6fa510d8..`
    /// 第 28–31 列·语料 X34..X37——探针 POS_MAP chk 49/49 PASS·AUDIO-EV23①；
    /// mm 四色（引擎 44..47）错位至 X5..X8·AUDIO-EV23①）按
    /// `FUN_6f6cd9a0` 装载形打包＝`A<<24|R<<16|G<<8|B`
    /// （行对象 `+0x170`＝SMin——`FUN_6f72b270` LUT 浅水段起点色。语料
    /// `Smin_A` {10×17, 255×1(OSha)}——AUDIO-EV23⑤）。
    pub s_min_argb: u32,
    /// `[32..35] Smax_A/R/G/B`（引擎列名表 32–35·语料 X38..X41——探针 POS_MAP
    /// chk 49/49 PASS·AUDIO-EV23①；行对象 `+0x174`＝SMax——浅水段终点色）。
    pub s_max_argb: u32,
    /// `[36..39] Dmin_A/R/G/B`（引擎列名表 36–39·语料 X42..X45——探针 POS_MAP
    /// chk 49/49 PASS·AUDIO-EV23①；行对象 `+0x178`＝DMin——深水段起点色）。
    pub d_min_argb: u32,
    /// `[40..43] Dmax_A/R/G/B`（引擎列名表 40–43·语料 X46..X49——探针 POS_MAP
    /// chk 49/49 PASS·AUDIO-EV23①；行对象 `+0x17c`＝DMax——深水段终点色）。
    pub d_max_argb: u32,
}

impl WaterSlkRow {
    /// 首帧纹理路径（`"%s%02d"` 第 0 帧——`FUN_6f743420` 装载形；空 texFile
    /// 或 `numTex==0` = None→设备层回退纯色 `0x400000c0`）。
    ///
    /// 语料互证（AUDIO-EV23④）：45 帧 `ReplaceableTextures\Water\Water00..44.blp`
    /// 全命中（war3.mpq）、OSha `TeamColor00.blp` 命中、`Water00.tga` 零命中＝
    /// 帧扩展名 .blp 语料面。
    pub fn texture_name0(&self) -> Option<String> {
        if self.tex_file.is_empty() || self.num_tex == 0 {
            None
        } else {
            Some(format!("{}{:02}", self.tex_file, 0))
        }
    }
}

impl WaterSlkRow {
    /// 帧动画参数（`WaterLevelInfo` 缩放形：min/max/rate × `1/(cells×128)`
    /// X/Y 道（z 道不缩放——`FUN_6f743420` +0x110..+0x130 装载形）＋rev 旗
    /// ＋帧计数/起始/速率）。
    pub fn water_anim_params(&self) -> crate::render::terrain_water_geom::WaterAnimParams {
        let inv = if self.cells == 0 {
            0.0f32
        } else {
            1.0 / (self.cells as f32 * WATER_HEIGHT_SCALE)
        };
        crate::render::terrain_water_geom::WaterAnimParams {
            max_xyz: [
                self.max_xyz[0] * inv,
                self.max_xyz[1] * inv,
                self.max_xyz[2],
            ],
            min_xyz: [
                self.min_xyz[0] * inv,
                self.min_xyz[1] * inv,
                self.min_xyz[2],
            ],
            rate_xyz: [
                self.rate_xyz[0] * inv,
                self.rate_xyz[1] * inv,
                self.rate_xyz[2],
            ],
            rev_x: self.rev_x,
            rev_y: self.rev_y,
            num_tex: self.num_tex as i32,
            tex_offset: self.tex_offset as i32,
            tex_rate: self.tex_rate,
        }
    }
}

/// 四色列装载打包（`FUN_6f6e4c40/6f6e4c20/6f6ca080/6f6ca060`→
/// `FUN_6f6cd9a0`）：`(A<<8|R)<<8|G)<<8|B`——R/G/B 三列+A 列（-1=缺省
/// `0xff` 由装载器内联非此通用形——本层四色列恒在档，显式取值）。
pub fn pack_argb(a: u32, r: u32, g: u32, b: u32) -> u32 {
    ((a << 8 | r) << 8 | g) << 8 | b
}

/// `WaterLevelInfo` 装载后条目（`FUN_6f743420` 填充结果；原版跨步 `0x17c`）。
#[derive(Debug, Clone, PartialEq)]
pub struct WaterLevelInfo {
    /// `+0x108`：水面世界基高（`height * 128.0`）。
    pub height_world: f32,
    /// `+0x10c`：格数（`cells`）。
    pub cells: u32,
    /// `+0x110..+0x118`：`(minX*inv, minY*inv, minZ)`，`inv = 1/(cells*128.0)`。
    pub min_xyz: [f32; 3],
    /// `+0x11c..+0x124`：`(maxX*inv, maxY*inv, maxZ)`。
    pub max_xyz: [f32; 3],
    /// `+0x128..+0x130`：`(rateX*inv, rateY*inv, rateZ)`。
    pub rate_xyz: [f32; 3],
    /// `+0x140`：纹理帧数（`numTex`）。
    pub num_tex: u32,
    /// `+0x144`：按 `"%s%02d"` 展开的纹理路径序列（空路径或装载失败由设备层退 `0x400000c0`）。
    pub texture_names: Vec<String>,
    /// `+0x14c`：`texOffset`。
    pub tex_offset: u32,
    /// `+0x150`：`texRate`。
    pub tex_rate: f32,
    /// `+0x154`：传 `FUN_6f704950` 之 `fmt`/blend mode（`FUN_6f6c6130(alphaMode)`，值域 `0..=5`）。
    pub blend_mode: u32,
    /// `+0x158`：传 `FUN_6f704950` 之 `EDX`/record mask（`lighting != 0 ? 8 : 9`）。
    pub record_mask: u32,
}

impl WaterLevelInfo {
    /// `FUN_6f743420`：由 `Water.slk` 行构造 `WaterLevelInfo`。
    pub fn from_row(row: &WaterSlkRow) -> Self {
        let height_world = row.height * WATER_HEIGHT_SCALE;
        let inv = if row.cells == 0 {
            0.0f32
        } else {
            1.0f32 / (row.cells as f32 * WATER_HEIGHT_SCALE)
        };
        let min_xyz = [row.min_xyz[0] * inv, row.min_xyz[1] * inv, row.min_xyz[2]];
        let max_xyz = [row.max_xyz[0] * inv, row.max_xyz[1] * inv, row.max_xyz[2]];
        let rate_xyz = [
            row.rate_xyz[0] * inv,
            row.rate_xyz[1] * inv,
            row.rate_xyz[2],
        ];
        let texture_names = (0..row.num_tex)
            .map(|i| format!("{}{i:02}", row.tex_file))
            .collect();
        Self {
            height_world,
            cells: row.cells,
            min_xyz,
            max_xyz,
            rate_xyz,
            num_tex: row.num_tex,
            texture_names,
            tex_offset: row.tex_offset,
            tex_rate: row.tex_rate,
            blend_mode: water_alpha_to_blend(row.alpha_mode),
            record_mask: water_lighting_to_state(row.lighting),
        }
    }
}

/// `Water.slk` 解析错误面。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WaterTableError {
    /// SLK 语法解析失败。
    SlkParse(String),
    /// 缺少必需列。
    MissingColumn(&'static str),
}

impl std::fmt::Display for WaterTableError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SlkParse(e) => write!(f, "Water.slk 解析失败：{e}"),
            Self::MissingColumn(c) => write!(f, "Water.slk 缺列 {c}"),
        }
    }
}

impl std::error::Error for WaterTableError {}

/// 解析后的 `TerrainArt\Water.slk` 表（物理行序）。
#[derive(Debug, Clone, PartialEq)]
pub struct WaterSlkTable {
    rows: Vec<WaterSlkRow>,
}

impl WaterSlkTable {
    /// 解析 `TerrainArt\Water.slk` 原始字节。
    pub fn parse(bytes: &[u8]) -> Result<Self, WaterTableError> {
        let doc = parse_slk(bytes).map_err(|e| WaterTableError::SlkParse(e.to_string()))?;
        let (max_row, max_col) = doc.extent();
        let col = |name: &'static str| -> Result<usize, WaterTableError> {
            for c in 0..=max_col {
                if doc
                    .column_name(c)
                    .map(|n| n == name.as_bytes())
                    .unwrap_or(false)
                {
                    return Ok(c);
                }
            }
            Err(WaterTableError::MissingColumn(name))
        };
        let c_height = col("height")?;
        let c_tex_file = col("texFile")?;
        let c_num_tex = col("numTex")?;
        let c_tex_rate = col("texRate")?;
        let c_tex_offset = col("texOffset")?;
        let c_alpha_mode = col("alphaMode")?;
        let c_lighting = col("lighting")?;
        let c_cells = col("cells")?;
        let c_min_x = col("minX")?;
        let c_min_y = col("minY")?;
        let c_min_z = col("minZ")?;
        let c_max_x = col("maxX")?;
        let c_max_y = col("maxY")?;
        let c_max_z = col("maxZ")?;
        let c_rev_x = col("revX")?;
        let c_rev_y = col("revY")?;
        let c_rate_x = col("rateX")?;
        let c_rate_y = col("rateY")?;
        let c_rate_z = col("rateZ")?;
        // 四色列（CWaterDB 列名表 0x6fa510d8.. 第 28–43 列；ev49-b/c/d 取证）。
        let col8 = |name: &'static str| -> Result<usize, WaterTableError> { col(name) };
        let c_sa = col8("Smin_A")?;
        let c_sr = col8("Smin_R")?;
        let c_sg = col8("Smin_G")?;
        let c_sb = col8("Smin_B")?;
        let c_xa = col8("Smax_A")?;
        let c_xr = col8("Smax_R")?;
        let c_xg = col8("Smax_G")?;
        let c_xb = col8("Smax_B")?;
        let c_da = col8("Dmin_A")?;
        let c_dr = col8("Dmin_R")?;
        let c_dg = col8("Dmin_G")?;
        let c_db = col8("Dmin_B")?;
        let c_ta = col8("Dmax_A")?;
        let c_tr = col8("Dmax_R")?;
        let c_tg = col8("Dmax_G")?;
        let c_tb = col8("Dmax_B")?;

        let mut rows = Vec::new();
        for r in 1..=max_row {
            let Some(id_cell) = doc.cell(0, r) else {
                continue;
            };
            if id_cell.value.len() != 4 {
                continue;
            }
            let mut water_id = [0u8; 4];
            water_id.copy_from_slice(id_cell.value);
            let text = |c: usize| -> String {
                doc.cell(c, r)
                    .map(|x| String::from_utf8_lossy(x.value).into_owned())
                    .unwrap_or_default()
            };
            let parse_f32 = |c: usize| -> f32 { text(c).trim().parse().unwrap_or(0.0) };
            let parse_u32 = |c: usize| -> u32 { text(c).trim().parse().unwrap_or(0) };
            rows.push(WaterSlkRow {
                water_id,
                height: parse_f32(c_height),
                tex_file: text(c_tex_file),
                num_tex: parse_u32(c_num_tex),
                tex_rate: parse_f32(c_tex_rate),
                tex_offset: parse_u32(c_tex_offset),
                alpha_mode: parse_u32(c_alpha_mode),
                lighting: parse_u32(c_lighting),
                cells: parse_u32(c_cells),
                min_xyz: [parse_f32(c_min_x), parse_f32(c_min_y), parse_f32(c_min_z)],
                max_xyz: [parse_f32(c_max_x), parse_f32(c_max_y), parse_f32(c_max_z)],
                rate_xyz: [
                    parse_f32(c_rate_x),
                    parse_f32(c_rate_y),
                    parse_f32(c_rate_z),
                ],
                rev_x: parse_u32(c_rev_x) != 0,
                rev_y: parse_u32(c_rev_y) != 0,
                s_min_argb: pack_argb(
                    parse_u32(c_sa),
                    parse_u32(c_sr),
                    parse_u32(c_sg),
                    parse_u32(c_sb),
                ),
                s_max_argb: pack_argb(
                    parse_u32(c_xa),
                    parse_u32(c_xr),
                    parse_u32(c_xg),
                    parse_u32(c_xb),
                ),
                d_min_argb: pack_argb(
                    parse_u32(c_da),
                    parse_u32(c_dr),
                    parse_u32(c_dg),
                    parse_u32(c_db),
                ),
                d_max_argb: pack_argb(
                    parse_u32(c_ta),
                    parse_u32(c_tr),
                    parse_u32(c_tg),
                    parse_u32(c_tb),
                ),
            });
        }
        Ok(Self { rows })
    }

    /// 行数。
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// 空表判定。
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// 全部行（物理行序）。
    pub fn rows(&self) -> &[WaterSlkRow] {
        &self.rows
    }

    /// 按 4CC 字节查找行。
    pub fn row(&self, id: &[u8; 4]) -> Option<&WaterSlkRow> {
        self.rows.iter().find(|r| &r.water_id == id)
    }

    /// 按 `FUN_6f743ec0` 规则查找：先试 `(tileset_char, mode)`，未命中回落 `'L'`。
    ///
    /// 语料面（AUDIO-EV23⑤）：18 行全 `*Sha`·零 Dee 行＝`mode==2` 主查（`%cDee`）
    /// 与回落查（`LDee`）均落空返 `None`；引擎侧 Dee 支恒落空由 e0300 L2347
    /// 行空回退链承载。
    pub fn lookup_with_fallback(&self, tileset_char: u8, mode: u32) -> Option<&WaterSlkRow> {
        let primary = water_id_bytes(tileset_char, mode);
        self.row(&primary)
            .or_else(|| self.row(&water_id_bytes(b'L', mode)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapping_primitives_match_e0300_suppl11() {
        assert_eq!(water_alpha_to_blend(0), 2);
        assert_eq!(water_alpha_to_blend(1), 3);
        assert_eq!(water_alpha_to_blend(2), 4);
        assert_eq!(water_alpha_to_blend(3), 5);
        assert_eq!(water_alpha_to_blend(4), 1);
        assert_eq!(water_alpha_to_blend(5), 0);
        assert_eq!(water_lighting_to_state(1), 8);
        assert_eq!(water_lighting_to_state(0), 9);
        assert_eq!(water_id_for_tileset(b'L', 1), 0x6168_534c);
        assert_eq!(water_id_for_tileset(b'L', 2), 0x6565_444c);
    }
}
