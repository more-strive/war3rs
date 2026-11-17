//! P2 战争迷雾核心——雾图布局/三态判定/写核/开关门已证面（E-0259 消费刀，
//! 2026-11-17；纯消费零新取证）。
//!
//! 定位（任务边界）：**格坐标域核心模型**——[`FogOfWarMap`] 持黑掩/可见两张
//! u16 位图（每格一位/玩家槽，16 槽），布局（真实宽/补齐宽/log2 移位量）、
//! 初始化（黑掩 0xffff、可见 0）、三态判定、单格/矩形/整行/圆域（r≤2）写核
//! 与两枚开关门按 E-0259 体级证据逐语义转录。**世界坐标→格坐标的缩放域
//! 未证**（FUN_6f1ce680 的 +0x44/+0x70 域来自 FUN_6f76d960，变换常数不在
//! 库）——本模块一切 API 以格坐标为输入，缩放归调用方。
//!
//! 证据（全部在库；地址锚见 [`fog_va`]）：
//! - E-0259 事实①（e0259.md + 摘要 e0259-fog.txt + raw e/b/f/g/h）：
//!   - 布局（FUN_6f232eb0）：真实宽 +0x60/高 +0x6c；补齐宽 +0x64=宽≤2 时 2、
//!     否则 ≥宽 的最小 2 的幂（do-while 翻倍），+0x68=log2（行移位量）；
//!     `idx = (row << [+0x68]) + col`，**行 stride=补齐宽**（FUN_6f1f5180 行尾
//!     回退 `(+0x64 - x1) + x0` 同口径）。初始化：`+0x2c`（黑掩）全 0xffff、
//!     `+0x30`（可见）全 0、`+0x34`（噪点带）全 0；`+0x38`（高度带）**不在
//!     初始化循环内**（分配后未初始化，写方 FUN_6f2323c0=RNG）。内存序：
//!     +0x30 表居基、+0x2c/+0x34/+0x38 依次距 `cells*2 + 0x20` 字节
//!     （0x20=写核溢出松弛带，见「溢出语义」）。
//!   - 三态判定（FUN_6f1c3010，thiscall + 3 cdecl 参）：行选=
//!     `FogMaskEnable([this+0x10]) + 2*FogEnable([this+0x14])`；参序
//!     （压栈序）playerMask/黑掩位（`u16@+0x2c & 0xfff`）/可见位
//!     （`u16@+0x30 | 0xf000`）；分支 b0=`(可见位 & pm)!=0`、
//!     b1=`(pm & ~黑掩位)!=0`、b2=其余。判定表 .rdata `0x6f966160/170/180`
//!     三段 movdqa**降序**填栈（asm 0x6f1c3020..5f）——实现序
//!     `[4,4,4, 4,4,1, 4,2,2, 4,2,1]`（勘正②；本刀按 raw 字节独立重推导
//!     复核一致：栈基←@180=[4,4,4,4]、+0x10←@170=[4,1,4,2]、+0x20←@160=
//!     [2,4,2,1]，连续三元组=row0..3）。返回值=JASS FogState
//!     （1=MASKED/2=FOGGED/4=VISIBLE）。
//!   - 查询核（ret 0x10 四参 (x,y,_,playerMask)，共同前段 FUN_6f02f150 →
//!     FUN_6f1ce680 缩放+钳制）：IsFoggedToPlayer `FUN_6f1e7980`=`==2`、
//!     IsVisibleToPlayer `FUN_6f1e8ec0`=`==4`、IsMaskedToPlayer
//!     `FUN_6f1e7e70`=`==1`（dec/neg/sbb/inc 位技巧等价）。native handler
//!     （0x6f1e7a10 等）掩码=**本地玩家单槽位** `1 << (slot & 0x1f)`
//!     （Hplayer 实参未被消费——raw 体级观察）。
//! - E-0259 事实②（raw e/f）：写核四族，mode∈{1,2,4} 直通 FogState、其它
//!   值不动：
//!   - 单格 `FUN_6f1f5110(mode,mask,x,y)`：**x/y 只取低 8 位**（movzx 双侧，
//!     asm `0fb6d0/0fb6c0`），零钳制；mode1 黑掩`|=`+可见`&=~`、mode2 两表
//!     `&=~`、mode4 黑掩`&=~`+可见`|=`。
//!   - 矩形 `FUN_6f1f5180(mode,mask,x0,y0,x1,y1)`：x0/y0 有符下钳 0+无符
//!     上钳 w-1/h-1；**x1/y1 仅无符上钳（负值→钳到上界！）**；行门
//!     `y0<y1`、列门 `x0<x1`，两界**半开** `[x0,x1)×[y0,y1)`（外层 do-while
//!     计数 y1-y0 行、内层逐格计数 x1-x0 格——e0259.md「3×3」页旁注按体级
//!     应读 2×2，勘正候选归 e0259 窗）。
//!   - 整行 `FUN_6f233420/3360/570`（mode 1/2/4 同参形 `(row,start,end,mask)`）：
//!     行门=无符 `row<height`；start 有符下钳 0（**无上钳**）、end **有符**
//!     上钳 `≤w-1`（负值原样保留）；写入区间**含端** `[start,end]`——起点
//!     奇数补一格 + u32 对（`end` 偶数时对界 `end-1`）+ 偶数终点尾格；
//!     空段退化位形（end<start 且 end 偶数）仍写 start 一格（体级转录）。
//!   - 圆域 `FUN_6f1f4dd0(mode,mask,loc,r)`：中心经 FUN_6f1ce680（缩放+钳制
//!     臂，负值→0/超界→w-1/h-1，`~(v>>31)&max` 选择式）；`r==0` 整链跳过；
//!     `r==1` → 矩形(col-1,row-1,col+1,row+1)；`r==2` → 同矩形 + 四臂单格
//!     (col±2,row)/(col,row±2)（经单格核=u8 截断零钳制）；**else（含负
//!     radius）→ FUN_6f231ea0 扫描线半宽表路径**——半宽源=FUN_6f231e40
//!     缓存槽（DAT_6fbe47a8/47ac，3 dword 元素）内 FUN_6f2331d0 建造的
//!     u16 半宽数组，**该建造体与表值均不在库**（R-F 族空洞）→ 本模块
//!     [`RadiusSpanUnproven`] 结构化拒绝，不猜圆栅格化公式。
//! - E-0259 事实⑥/摘要（raw e/o）：开关门 `FUN_6f231d00(v)`（FogEnable）=
//!   v==0 时 memset 可见表 0（`(height<<shift)*2`=整表）后写 +0x14；
//!   `FUN_6f231d90(v,clear)`（FogMaskEnable）= v==0∧clear≠0 时 memset 黑掩
//!   表 0 后写 +0x10；native FogEnable/FogMaskEnable（0x6f1e0b70/0x6f1e0ba0）
//!   直通/固定 clear=0。两体尾调渲染通知族（FUN_6f233dc0 等）未建模
//!   （GPU 消费=Pending）。
//! - 掩码族：`FUN_6f2321d0(slot, flag)`=flag≠0 ? `u16(player+0x2e0)`（联盟
//!   位掩码，E-0245 域，宿主供给）: `1 << (slot & 0x1f)`（short 截断，槽
//!   16..31→0）。
//!
//! 溢出语义（模型裁定，两处依据）：单格/整行写核的索引可越出本行（u8 截断
//! 回绕、start 无上钳 spill）——落点仍在表内时按原版别名行为写入（可被查询
//! 观测）；越出整表（cells=padded*height）时原版落入每表 `+0x20` 字节堆松弛
//! 带（FUN_6f232eb0 `iVar1 = cells*2 + 0x20` 的存在解释），松弛带不可经任何
//! 查询核观测（查询坐标经钳制 ≤ 真实宽-1）——模型丢弃该写并在此声明。
//!
//! 红线（勿越）：
//! 1. 不实现 r≥3 圆域（半宽表 FUN_6f2331d0/FUN_6f2337c0 未证）、不猜圆栅格
//!    化（Bresenham/欧氏裁剪等一律不写）；
//! 2. 不实现单位视野写核 FUN_6f234710（视野半径赋值边=R-F1、+0x38 高度带
//!    遮挡门未闭）、每帧许可表 FUN_6f233e90、共享视野位（R-F3）——共享位
//!    关系按任务边界继续 Pending；
//! 3. 不建模 +0x34 噪点带/+0x38 高度带（RNG 填充与消费均未闭环）；
//! 4. 不实现雾渲染面（terrain 雾层/小地图/表镜像 FUN_6f233960）与开关门
//!    尾调通知族——GPU 消费 Pending；
//! 5. 不接 GameTick/世界推进：纯数据模型+显式输入，后续世界接线依赖见
//!    「消费接口」档注。

/// 迷雾面站点常量（E-0259 raw 钉值；只锚证据面，不承载行为断言）。
pub mod fog_va {
    /// 三态判定体（thiscall+3 cdecl；判定表 .rdata 三段 movdqa 装载）。
    pub const JUDGMENT_CORE: u32 = 0x6f1c_3010;
    /// 判定表 .rdata 基址（0x6f966160/170/180 三段，降序填栈）。
    pub const JUDGMENT_TABLE_RDATA: u32 = 0x6f96_6160;
    /// IsFoggedToPlayer 查询核（`==2`）。
    pub const QUERY_FOGGED_CORE: u32 = 0x6f1e_7980;
    /// IsVisibleToPlayer 查询核（`==4`）。
    pub const QUERY_VISIBLE_CORE: u32 = 0x6f1e_8ec0;
    /// IsMaskedToPlayer 查询核（`==1`）。
    pub const QUERY_MASKED_CORE: u32 = 0x6f1e_7e70;
    /// IsFoggedToPlayer native handler（掩码=本地玩家单槽位）。
    pub const QUERY_FOGGED_HANDLER: u32 = 0x6f1e_7a10;
    /// 初始化主路（补齐宽 do-while + 三表初值）。
    pub const INIT_MAIN: u32 = 0x6f23_2eb0;
    /// 单格写核（u8 截断索引；mode 1/2/4 三臂）。
    pub const WRITE_CELL: u32 = 0x6f1f_5110;
    /// 矩形写核（半开区间；x1/y1 仅无符上钳）。
    pub const WRITE_RECT: u32 = 0x6f1f_5180;
    /// 整行写核 mode1（黑掩 `|=`）。
    pub const WRITE_ROW_MASKED: u32 = 0x6f23_3420;
    /// 整行写核 mode2（两表 `&=~`）。
    pub const WRITE_ROW_FOGGED: u32 = 0x6f23_3360;
    /// 整行写核 mode4（可见 `|=`）。
    pub const WRITE_ROW_VISIBLE: u32 = 0x6f23_3570;
    /// 圆域写核（r==0/1/2 分派 + span 路由）。
    pub const WRITE_CIRCLE: u32 = 0x6f1f_4dd0;
    /// 扫描线 span 表建造（半宽源=FUN_6f2331d0 建造的 u16 数组——**未证**）。
    pub const SPAN_TABLE_BUILD: u32 = 0x6f23_1ea0;
    /// span 半宽缓存建造体（**不在库**：r≥3 圆域拒绝的缺失契约地址）。
    pub const SPAN_HALFWIDTH_BUILDER_MISSING: u32 = 0x6f23_31d0;
    /// FogEnable 开关门（v==0 → memset 可见表）。
    pub const SET_FOG_ENABLED: u32 = 0x6f23_1d00;
    /// FogMaskEnable 开关门（v==0∧clear → memset 黑掩表）。
    pub const SET_FOG_MASK_ENABLED: u32 = 0x6f23_1d90;
    /// FogEnable native handler（直通 FUN_6f231d00）。
    pub const FOG_ENABLE_HANDLER: u32 = 0x6f1e_0b70;
    /// FogMaskEnable native handler（固定 clear=0）。
    pub const FOG_MASK_ENABLE_HANDLER: u32 = 0x6f1e_0ba0;
    /// 世界→格缩放+钳制（缩放域=+0x44/+0x70 未证；钳制臂已转录）。
    pub const WORLD_TO_GRID: u32 = 0x6f1c_e680;
    /// 单槽位/联盟掩码取值体（`1<<(slot&0x1f)` / `player+0x2e0`）。
    pub const PLAYER_MASK_OF: u32 = 0x6f23_21d0;
}

/// JASS FogState（common.j 枚举；判定表与写核 mode 同域）。
pub const FOG_OF_WAR_MASKED: i32 = 1;
/// JASS FogState：迷雾（已探索、当前不可见）。
pub const FOG_OF_WAR_FOGGED: i32 = 2;
/// JASS FogState：可见。
pub const FOG_OF_WAR_VISIBLE: i32 = 4;

/// 判定表实现序（勘正②；12 dword=行×(b0,b1,b2)，行=
/// `FogMaskEnable + 2*FogEnable`）。
const JUDGMENT_TABLE: [i32; 12] = [4, 4, 4, 4, 4, 1, 4, 2, 2, 4, 2, 1];

/// 三态查询结果（判定表产出域={1,2,4}）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FogState {
    /// 1=FOG_OF_WAR_MASKED（黑掩且无视野）。
    Masked,
    /// 2=FOG_OF_WAR_FOGGED（已探索非黑掩、无当前视野）。
    Fogged,
    /// 4=FOG_OF_WAR_VISIBLE（当前可见）。
    Visible,
}

impl FogState {
    /// JASS 整值（判定表原值）。
    pub const fn raw(self) -> i32 {
        match self {
            FogState::Masked => FOG_OF_WAR_MASKED,
            FogState::Fogged => FOG_OF_WAR_FOGGED,
            FogState::Visible => FOG_OF_WAR_VISIBLE,
        }
    }
}

/// 圆域 r≥3 拒绝（模型层结构化 Pending，非原版返回值）：扫描线半宽表建造体
/// [`fog_va::SPAN_HALFWIDTH_BUILDER_MISSING`] 与表值均不在证据库（E-0259
/// R-F 族空洞）——不按算法惯例补齐圆栅格化。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RadiusSpanUnproven {
    /// 被拒绝的半径（原版 else 臂收一切 ≠0/1/2 值，含负数）。
    pub radius: i32,
}

/// 战争迷雾图（格坐标域；两张 u16 位图=黑掩/可见，每格一位于玩家槽）。
///
/// 消费接口（后续世界接线依赖）：
/// - 尺寸输入=地图格宽/高（原版源 +0x60/+0x6c 经 FUN_6f052f30 读偏好域，
///   世界侧供给）；两开关=显式输入（原版新对局默认值写方未证，不猜）；
/// - 玩家掩码=调用方组（单槽位 [`single_bit_mask`] 或联盟位掩码
///   `player+0x2e0`，E-0245 域宿主供给）；
/// - 世界坐标→格坐标缩放（FUN_6f1ce680 的 +0x44/+0x70 域）未证——调用方
///   自行缩放后给格坐标；本模块只承担该体的钳制臂语义。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FogOfWarMap {
    /// 真实宽（+0x60）。
    width: i32,
    /// 补齐宽（+0x64；2 的幂，≥2）。
    padded_width: u32,
    /// log2(补齐宽)（+0x68；行移位量，`(byte)&0x1f` 域）。
    shift: u32,
    /// 高（+0x6c）。
    height: i32,
    /// 黑掩位图（+0x2c 表；初值全 0xffff）。
    black: Vec<u16>,
    /// 可见位图（+0x30 表；初值全 0）。
    vis: Vec<u16>,
    /// FogMaskEnable（+0x10）。
    fog_mask_enabled: bool,
    /// FogEnable（+0x14）。
    fog_enabled: bool,
}

impl FogOfWarMap {
    /// 构造=FUN_6f232eb0 布局+初始化转录（两开关=显式输入）。零维未观察到
    /// 原版处理位形（尺寸源域无门证据），模型要求 ≥1。
    pub fn new(width: i32, height: i32, fog_mask_enabled: bool, fog_enabled: bool) -> Self {
        assert!(
            width >= 1 && height >= 1,
            "fog: 零/负维未证位形（FUN_6f052f30 源域无门）"
        );
        // 第 5 步：补齐宽（宽≤2 → 2/移位 1；否则 ≥宽 的最小 2 的幂）。
        let (padded_width, shift) = if width > 2 {
            let mut pw: u32 = 2;
            let mut s: u32 = 1;
            while (pw as i64) < width as i64 {
                pw *= 2;
                s += 1;
            }
            (pw, s)
        } else {
            (2, 1)
        };
        let cells = padded_width as usize * height as usize;
        FogOfWarMap {
            width,
            padded_width,
            shift: shift & 0x1f,
            height,
            // 第 7 步三表初值（+0x38 高度带不在初始化循环内——未建模）。
            black: vec![0xffff; cells],
            vis: vec![0; cells],
            fog_mask_enabled,
            fog_enabled,
        }
    }

    /// 真实宽（+0x60）。
    pub const fn width(&self) -> i32 {
        self.width
    }

    /// 高（+0x6c）。
    pub const fn height(&self) -> i32 {
        self.height
    }

    /// 补齐宽（+0x64；行 stride）。
    pub const fn padded_width(&self) -> u32 {
        self.padded_width
    }

    /// log2(补齐宽)（+0x68；行移位量）。
    pub const fn shift_log2(&self) -> u32 {
        self.shift
    }

    /// FogEnable（+0x14；IsFogEnabled 取链 `[0x6fbe4238]+0x34 → +0x14`）。
    pub const fn fog_enabled(&self) -> bool {
        self.fog_enabled
    }

    /// FogMaskEnable（+0x10）。
    pub const fn fog_mask_enabled(&self) -> bool {
        self.fog_mask_enabled
    }

    /// 单槽位玩家掩码（FUN_6f2321d0 非联盟臂；short 截断——槽 16..31→0；
    /// 查询 native handler 亦用此形取本地玩家位）。
    pub const fn single_bit_mask(slot: u8) -> u16 {
        (1u32 << (slot & 0x1f)) as u16
    }

    /// 三态判定（FUN_6f1c3010 + 查询核前段的钳制臂；格坐标）。
    ///
    /// 钳制=FUN_6f1ce680 末段（无符上界比较+`~(v>>31)&max` 选择式：负值→0、
    /// 超界→w-1/h-1）；缩放域未证故入口即格坐标。`player_mask` 位域含槽
    /// 12..15 时命中可见位 `|0xf000` 哨兵（恒 b0）——原版行为原样保留。
    pub fn state_at(&self, col: i32, row: i32, player_mask: u16) -> FogState {
        let col = clamp_to_edge(col, self.width - 1);
        let row = clamp_to_edge(row, self.height - 1);
        let idx = ((row as usize) << self.shift) + col as usize;
        // 压栈三参：playerMask / 黑掩位（&0xfff）/ 可见位（|0xf000）。
        let black_bits = self.black[idx] & 0x0fff;
        let vis_bits = self.vis[idx] | 0xf000;
        // 行选 = FogMaskEnable + 2*FogEnable；分支序 b0/b1/b2。
        let row_sel = (self.fog_mask_enabled as usize) + 2 * (self.fog_enabled as usize);
        let slot = if (vis_bits & player_mask) != 0 {
            0
        } else if (player_mask & !black_bits) != 0 {
            1
        } else {
            2
        };
        let raw = JUDGMENT_TABLE[row_sel * 3 + slot];
        match raw {
            FOG_OF_WAR_MASKED => FogState::Masked,
            FOG_OF_WAR_FOGGED => FogState::Fogged,
            _ => FogState::Visible,
        }
    }

    /// IsFoggedToPlayer 查询核（FUN_6f1e7980：判定结果 `==2`）。
    pub fn is_fogged_to_player(&self, col: i32, row: i32, player_mask: u16) -> bool {
        self.state_at(col, row, player_mask) == FogState::Fogged
    }

    /// IsVisibleToPlayer 查询核（FUN_6f1e8ec0：判定结果 `==4`）。
    pub fn is_visible_to_player(&self, col: i32, row: i32, player_mask: u16) -> bool {
        self.state_at(col, row, player_mask) == FogState::Visible
    }

    /// IsMaskedToPlayer 查询核（FUN_6f1e7e70：dec/neg/sbb/inc ≡ `==1`）。
    pub fn is_masked_to_player(&self, col: i32, row: i32, player_mask: u16) -> bool {
        self.state_at(col, row, player_mask) == FogState::Masked
    }

    /// 单格写核（FUN_6f1f5110；x/y 低 8 位截断、零钳制、mode∈{1,2,4} 外
    /// 不动）。截断回绕的越行别名按原版保留；越出整表（原版堆松弛带）丢弃
    /// （见档头「溢出语义」）。
    pub fn write_cell(&mut self, fog_state: i32, mask: u16, x: i32, y: i32) {
        let x8 = (x as u32 & 0xff) as usize;
        let y8 = (y as u32 & 0xff) as usize;
        let idx = (y8 << self.shift) + x8;
        self.apply_index(fog_state, mask, idx);
    }

    /// 矩形写核（FUN_6f1f5180；**半开** `[x0,x1)×[y0,y1)`）。x0/y0 有符下钳
    /// 0+无符上钳；x1/y1 仅无符上钳（负值→上界，非空段）；倒置区间（钳后
    /// x0≥x1 或 y0≥y1）零写入。u32 快路径（16 格块+跨表重叠守卫）为优化面，
    /// 值语义=逐格，此处按值语义转录。
    pub fn write_rect(&mut self, fog_state: i32, mask: u16, x0: i32, y0: i32, x1: i32, y1: i32) {
        let wmax = self.width - 1;
        let hmax = self.height - 1;
        let x0 = if x0 < 0 {
            0
        } else if (wmax as u32) < (x0 as u32) {
            wmax
        } else {
            x0
        };
        let y0 = if y0 < 0 {
            0
        } else if (hmax as u32) < (y0 as u32) {
            hmax
        } else {
            y0
        };
        let x1 = if (wmax as u32) < (x1 as u32) {
            wmax
        } else {
            x1
        };
        let y1 = if (hmax as u32) < (y1 as u32) {
            hmax
        } else {
            y1
        };
        if !(y0 < y1) {
            return;
        }
        for row in y0..y1 {
            if !(x0 < x1) {
                continue;
            }
            for col in x0..x1 {
                let idx = ((row as usize) << self.shift) + col as usize;
                self.apply_index(fog_state, mask, idx);
            }
        }
    }

    /// 整行写核（FUN_6f233420/3360/570 同参形；mode 分派由调用方给
    /// `fog_state`）。行门=无符 `row<height`；start 有符下钳 0（无上钳——
    /// spill 越行按原版别名保留）；end **有符**上钳 `≤w-1`（负值原样）；
    /// 写入区间**含端**：起点奇数补格 + u32 对界（end 偶数→end-1）成对写 +
    /// 偶数终点尾格（空段退化位形下尾格仍落 start——体级转录，不修）。
    pub fn write_row(&mut self, fog_state: i32, mask: u16, row: i32, start: i32, end: i32) {
        if (row as u32) >= (self.height as u32) {
            return;
        }
        let mut start = start;
        if start < 0 {
            start = 0;
        }
        let mut end = end;
        if self.width - 1 <= end {
            end = self.width - 1;
        }
        let row_base = (row as usize) << self.shift;
        let odd = (start as u32) & 1;
        if odd != 0 {
            let idx = row_base + start as usize;
            self.apply_index(fog_state, mask, idx);
        }
        // u32 对界：end 偶数 → 对界 end-1（回绕算术，负 end 同原版）。
        let end_u = end as u32;
        let aligned = end_u.wrapping_sub(!end_u & 1) as i32;
        let mut i = start.wrapping_add(odd as i32);
        if i < aligned {
            let pairs = (aligned.wrapping_sub(i).wrapping_sub(1) >> 1).wrapping_add(1);
            for _ in 0..pairs {
                let idx = row_base + i as usize;
                self.apply_index(fog_state, mask, idx);
                let idx = idx + 1;
                self.apply_index(fog_state, mask, idx);
                i = i.wrapping_add(2);
            }
        }
        if !end_u & 1 != 0 {
            let idx = row_base + i as usize;
            self.apply_index(fog_state, mask, idx);
        }
    }

    /// 圆域写核（FUN_6f1f4dd0 格坐标转录）。中心经 FUN_6f1ce680 钳制臂；
    /// `r==0` 整链跳过；`r==1` → 矩形(col-1,row-1,col+1,row+1)（半开=2×2）；
    /// `r==2` → 同矩形+四臂单格 (col±2,row)/(col,row±2)；**其它 radius（含
    /// 负数）→ 扫描线 span 路径，半宽表建造体不在库 → 结构化拒绝**。
    pub fn set_fog_state_radius(
        &mut self,
        fog_state: i32,
        mask: u16,
        col: i32,
        row: i32,
        radius: i32,
    ) -> Result<(), RadiusSpanUnproven> {
        let col = clamp_to_edge(col, self.width - 1);
        let row = clamp_to_edge(row, self.height - 1);
        match radius {
            0 => Ok(()),
            1 => {
                self.write_rect(fog_state, mask, col - 1, row - 1, col + 1, row + 1);
                Ok(())
            }
            2 => {
                self.write_rect(fog_state, mask, col - 1, row - 1, col + 1, row + 1);
                self.write_cell(fog_state, mask, col - 2, row);
                self.write_cell(fog_state, mask, col + 2, row);
                self.write_cell(fog_state, mask, col, row - 2);
                self.write_cell(fog_state, mask, col, row + 2);
                Ok(())
            }
            r => Err(RadiusSpanUnproven { radius: r }),
        }
    }

    /// FogEnable 开关门（FUN_6f231d00 + native 0x6f1e0b70 直通）：
    /// v=false 时 memset 可见表 0（`(height<<shift)*2`=整表）后落旗。
    /// 渲染通知尾调族（FUN_6f233dc0 等）未建模（GPU 消费 Pending）。
    pub fn set_fog_enabled(&mut self, v: bool) {
        if !v {
            self.vis.iter_mut().for_each(|c| *c = 0);
        }
        self.fog_enabled = v;
    }

    /// FogMaskEnable 开关门（FUN_6f231d90；native 0x6f1e0ba0 固定
    /// clear=false）：v=false ∧ clear=true 时 memset 黑掩表 0 后落旗。
    pub fn set_fog_mask_enabled(&mut self, v: bool, clear_black_table: bool) {
        if !v && clear_black_table {
            self.black.iter_mut().for_each(|c| *c = 0);
        }
        self.fog_mask_enabled = v;
    }

    /// 按表索引施加 mode 写（FUN_6f1f5110 三臂值语义；索引越出整表=原版
    /// 堆松弛带 → 丢弃，见档头「溢出语义」）。
    fn apply_index(&mut self, fog_state: i32, mask: u16, idx: usize) {
        let Some(cell_b) = self.black.get_mut(idx) else {
            return;
        };
        let cell_v = &mut self.vis[idx];
        match fog_state {
            FOG_OF_WAR_MASKED => {
                *cell_b |= mask;
                *cell_v &= !mask;
            }
            FOG_OF_WAR_FOGGED => {
                *cell_b &= !mask;
                *cell_v &= !mask;
            }
            FOG_OF_WAR_VISIBLE => {
                *cell_b &= !mask;
                *cell_v |= mask;
            }
            _ => {}
        }
    }
}

/// FUN_6f1ce680 钳制臂（无符上界比较+`~(v>>31)&max` 算术右移选择式：
/// 负值→0、超界→max；max≥0 前提由调用方保证）。
fn clamp_to_edge(v: i32, max: i32) -> i32 {
    if (max as u32) < (v as u32) {
        !(v >> 31) & max
    } else {
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_arm_matches_ce680_select_form() {
        // ~(v>>31)&max 选择式：负→0、超界→max、界内原值。
        assert_eq!(clamp_to_edge(-5, 7), 0);
        assert_eq!(clamp_to_edge(0, 7), 0);
        assert_eq!(clamp_to_edge(7, 7), 7);
        assert_eq!(clamp_to_edge(9, 7), 7);
        assert_eq!(clamp_to_edge(i32::MIN, 7), 0);
    }
}
