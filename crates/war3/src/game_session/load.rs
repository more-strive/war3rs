//! 装载管线域：LoadPolicy/LoadStage/SessionError/Transition/MapMetadata/TerrainInfo/ScriptInfo+Play 请求形（PlayRequest/LoadOrigin/LoadSession/StartOutcome/LoadFailure）+impl LoadSession::run 全链。
use super::*;

/// 默认必需基础文件集（产品面门，任务口径：w3i + j + w3e）。
///
/// 引擎侧必需面 UNPROVEN：装载核对 war3map.j **无字面锚**（E-0212 事实A5 负事实 +
/// 未决⑦——装载核装的是 common.j/blizzard.j）；w3i/w3e 走查缺档的引擎失败面
/// 只有部分锚（缺 w3u 等对象族=静默跳过，事实A12）。因此本表是**产品决策**，
/// 可经 [`LoadPolicy`] 放宽（如 DotA 重保护图无 war3map.j——其真机装载失败/成功
/// 双形态均在档 E-0228 事实⑤，本库不下断言）。`war3map.w3i` 恒必需=**产品规则**
/// （依据：FUN_6f6f0de0 .w3i 走查壳〔事实A3-10 称谓；缺 w3i 的引擎失败面未锚〕
/// + 会话元数据来源），表内行仅文档性。
pub const DEFAULT_BASE_FILES: &[&str] = &["war3map.w3i", "war3map.j", "war3map.w3e"];

/// 装载策略。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadPolicy {
    /// 必需基础文件集（名字须在 [`mapload::PROBE_NAMES`] 域内；w3i 恒必需见上）。
    pub base_files: &'static [&'static str],
}

impl LoadPolicy {
    /// Menu Play loads the terrain in the session before world startup (E-0250 C11/C22).
    /// The client bootstraps the map script separately through the effective archive chain.
    pub const MENU_PLAY: Self = Self {
        base_files: &["war3map.w3i", "war3map.w3e"],
    };
}

impl Default for LoadPolicy {
    fn default() -> Self {
        LoadPolicy {
            base_files: DEFAULT_BASE_FILES,
        }
    }
}

/// 纵向链阶段（失败定位用）。序=headless 模型序：各**相邻子段**有引擎锚
/// （分流最前=事实A1-1；尾缀门→开档→w3i 同属 FUN_6f6f1060 内部序=事实A3-10；
/// rotate→SHA-1=事实A2-7；双校验先于 w3e 地形走查=事实A2-6/A2-9）；
/// 「存在门先于开档」以锚②（FUN_6f2848d0 头段）为序依据——锚①（FUN_6f2850c0）
/// 在 -loadfile 链上位 FUN_6f287510 **尾段**、装载核之后（事实A1-5），不支撑
/// 本序；war3map.j 段为产品面（无引擎装载锚，未决⑦）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadStage {
    /// 定位（锚②启动体门：路径空 ∨ 档不存在 → 失败块）。
    Locate,
    /// 读档局 CSaveGame 读面（存档局路由前置面，LMLOAD-SAVEDGAME-W；
    /// 读原语域=E-0329③ `FUN_6f2dbb90` 同域——`FUN_6f2c5980` 体未取=洞登记，
    /// 产品不冒充其体内序）。
    ReadSave,
    /// 容器尾缀门 + HM3W/嵌套 MPQ 开档（FUN_6f702cd0 尾缀判定 + 弃装无部分残留锚③）。
    Open,
    /// war3map.w3i 读取与版本门（FUN_6f708620 ver≤25）。
    ReadInfo,
    /// 8 扩展名双校验（FUN_6f1c0680 rotate + FUN_6f1cccc0 SHA-1，缺档跳过）。
    Checksums,
    /// war3map.w3e 引擎读体（FUN_6f72ee70，版本门 [3,11]）。
    ReadTerrain,
    /// war3map.j 在档读取（VM 执行面 Pending；名字构造点未证，未决⑦）。
    ReadScript,
    /// 会话创建与初始化。
    CreateSession,
}

/// 会话链错误（每条对应一个已锚定的引擎失败面或产品门）。
///
/// 路径空不设错误变体：引擎分流体对空值走 Idle 支（FUN_6f2c4c30 头段，
/// E-0212 事实A1-1），空路径在本链上表现为 [`StartOutcome::BranchRejected`]。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionError {
    /// 装载路径不存在（锚②启动体失败块；与锚① Ordinal_289 探测同形）。
    MapNotFound(PathBuf),
    /// 尾缀门失败：非 .w3m/.w3x（FUN_6f702cd0 + .w3n 判定皆不中 → 弃装）。
    NotMapContainer,
    /// 容器开档失败。HM3W magic/嵌套头校验=**产品面**（mapload 刀1 口径：引擎侧
    /// HM3W 魔法校验未取证）；「失败即整体弃装、无部分状态残留」=锚③（事实A3-10）。
    ContainerOpen(String),
    /// 必需基础文件缺档（产品必需门；按名开档 Ordinal_279 返 0 同形。注意与
    /// 事实A12 的区别：走查引擎对**非必需**对象族缺档是静默跳过，不是失败）。
    MissingFile(&'static str),
    /// 格式校验失败（w3i 版本门 / w3e 魔法与版本门）。
    Format(&'static str, MapFmtError),
    /// 存档读面失败（读档局路由前置面，LMLOAD-SAVEDGAME-W：容器层/内容层/
    /// 长度探测错误显式承载——真 deflate 档自描述长度域未证＝E-0119 未决⑤，
    /// 真版 `.w3z` 不猜不静默）。
    SaveRead(String),
}

impl SessionError {
    /// 错误说明（供断言消息与日志直用）。
    pub fn reason(&self) -> String {
        match self {
            SessionError::MapNotFound(p) => {
                format!("装载路径不存在（锚②存在门）：{}", p.display())
            }
            SessionError::NotMapContainer => "非地图容器尾缀（.w3m/.w3x/.w3n 皆不中）".into(),
            SessionError::ContainerOpen(e) => format!("容器开档失败（锚③弃装）：{e}"),
            SessionError::MissingFile(n) => format!("必需基础文件缺档：{n}"),
            SessionError::Format(n, e) => format!("格式校验失败 {n}：{e}"),
            SessionError::SaveRead(e) => format!("存档读面失败（CSaveGame 读域）：{e}"),
        }
    }
}

/// 一次状态转换记录（成功失败皆留痕，供 HUD/测试输出状态转换）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Transition {
    /// 装载分派支落定（FUN_6f2c4c30 classify）。
    Dispatched(Branch),
    /// 容器尾缀门通过（FUN_6f702cd0 族）。
    ContainerAccepted(ContainerKind),
    /// HM3W + 嵌套 MPQ 开档成功（Storm!268/291 面）。
    ContainerOpened,
    /// 一个基础文件按名读取成功。
    BaseFileRead { name: &'static str, len: usize },
    /// 8 扩展名双校验完成（present=在档参与数）。
    Checksums { present: usize, rotate: u32 },
    /// 对象数据文件在档读取（七槽之一；解析结局在
    /// [`GameSession::object_data`] 槽位；缺档不产生本记录——静默跳过=事实A12）。
    ObjectDataRead { ext: &'static str, len: usize },
    /// war3map.doo 放置记录档读取（在档才记；缺档=DooOutcome::Absent 结构化
    /// 缺席，引擎失败面未证不猜——解析结局在 [`GameSession::doo`]）。
    DooRead { len: usize, count: u32 },
    /// 读档局 CSaveGame 读面成功（存档局路由前置面，LMLOAD-SAVEDGAME-W；
    /// 槽面数＋嵌入地图路径〔`FUN_6f1c62b0` getter 域〕投影）。
    SaveRead { slots: usize, map_path: String },
    /// S5 存档局支安装记录落位（在场门/存档名安装/路径安装/名拷贝——值在
    /// [`GameSession::saved_game`] `install`；UNPROVEN 域见 savedgame 档头）。
    SavedGameInstall { save_name_present: bool },
    /// 相位机推进到新相位（glue::ingame 时序模型）。
    Phase(Phase),
    /// 会话创建（玩家数=w3i 段玩家项数）。
    SessionCreated { players: usize },
}

/// 地图元数据（全部来自已锚定的解析面；逐域语义 UNPROVEN 的以 raw 透出）。
#[derive(Debug, Clone, PartialEq)]
pub struct MapMetadata {
    /// HM3W 容器名（@8 z-string，六图锚）。
    pub container_name: Vec<u8>,
    /// HM3W 名后第一 u32 flags（E-0229 增补面3②；写翼源=w3i +0x440——语料
    /// 六图与 [`MapMetadata::w3i_flags`] 对拍，位语义未证）。
    pub hm3w_flags: u32,
    /// HM3W 名后第二 u32 玩家槽计数（FUN_6f6f0d20 对 w3i 玩家 `[+4]==1`
    /// 计数；战役支恒 1）——声明面=装载核写入值。
    pub hm3w_player_slots: u32,
    /// w3i 版本（版本门 ≤25 已过）。
    pub w3i_version: u32,
    /// w3i 首串域 `cstr_08`（@+8 max 0x6d）raw——**语义 UNPROVEN**（地图名候选，
    /// 常为 TRIGSTR_### 键；回落消费序=未决⑤变形，不猜）。
    pub w3i_name_cstr: Vec<u8>,
    /// w3i flags（+0x440；bit 语义面在库仅部分锚定，raw 透出）。
    pub w3i_flags: u32,
    /// E-0231a FUN_6f76ee40：w3i +0x444，世界装配时用于挂载 "%c.mpq"。
    pub w3i_tileset: Option<u8>,
    /// 玩家槽对（4×(u32,u32) @+0x420..+0x440）raw——逐字段语义 UNPROVEN。
    pub player_slots: [[Option<u32>; 2]; 4],
    /// 双校验值（rotate<<3 链 + SHA-1；装载核与启动体两处强制执行面，事实A4-16）。
    pub checksums: MapChecksums,
}

/// w3e 地形摘要（全量 tile 簇留在 [`mapload::W3eTerrain`]，HUD 只需摘要）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerrainInfo {
    pub version: u32,
    /// tileset 字母（@8 1B；v≥6）。
    pub tileset_letter: u8,
    /// 显式 tileset 装载旗（@9 u32；0=字母路径）。
    pub tileset_flag: u32,
    /// tileset id 数。
    pub tileset_ids: usize,
    /// 宽（引擎存 w-1，raw 口径）。
    pub width: u32,
    /// 高（引擎存 h-1，raw 口径）。
    pub height: u32,
    /// w3e v>10 头部双 u32＝文件原点 x/y 的 f32 位型（E-0249 事实：
    /// `FUN_6f733490` 读入后作逐角坐标量化的基准；v≤10 缺席）——
    /// `mapload::W3eTerrain::tail10` 原样。地图域矩形 `[Agile+0x6c..+0x78]`
    /// 来源（E-0250 增补五事实Z／C11：地形点表首／末记录角坐标）的文件侧输入，
    /// 对局线经 `world_runtime::motion_mapdomain::rect_of_terrain` 取用。
    pub origin: Option<(u32, u32)>,
}

/// 脚本面（仅字节在档事实；最小运行时见 [`GameSession::script_runtime`]，
/// 完整 VM 执行 Unsupported——见 [`pending_items`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScriptInfo {
    /// war3map.j 字节长。
    pub len: usize,
}

/// war3map.doo 放置记录档结局（E-0229 勘误三/消费注记六 消费；解析器=
/// [`mapload::parse_doo_file`]——头 v∈{7,8} 门+逐记录变长步行〔行区条目表=
/// FUN_6f7571c0 转录〕+尾段结构化〔增补十三 事实D-2〕；字段具名=事实E-2）。
///
/// 引擎位相注记：doo 走查=世界初始化前置带邻站（FUN_6f76e800 读走查发起体→
/// FUN_6f770fe0("war3map") CDoodads 单例→FUN_6f756c00 走查壳→读体
/// FUN_6f7567e0——E-0229 增补十三 事实A-2/F-2），与本链对象数据同段（8.5 后、
/// CreateSession 前=headless 产品序）。**缺档引擎失败面未证**（对战图 doo∈
/// [`mapload::MELEE_BASELINE`] 恒在档；六图语料零缺档样本）——结构化缺席
/// 不猜失败语义，pending 在册。
#[derive(Debug, Clone, PartialEq)]
pub enum DooOutcome {
    /// 缺档（结构化缺席；引擎失败面未证——不猜，见类型注记）。
    Absent,
    /// 在档且解析成功（头+记录区+尾段结构化）。
    Loaded(Box<mapload::DooFile>),
    /// 在档但解析失败：结构化错误保留（同 [`ObjectDataOutcome::ParseFailed`]
    /// 纪律——不弃装不猜测）。
    ParseFailed(mapload::DooParseError),
}

impl DooOutcome {
    /// 记录数（缺档/解析失败=0）。
    pub fn record_count(&self) -> usize {
        match self {
            DooOutcome::Loaded(f) => f.records.len(),
            _ => 0,
        }
    }

    /// 已装载档引用（缺档/解析失败 None）。
    pub fn loaded(&self) -> Option<&mapload::DooFile> {
        match self {
            DooOutcome::Loaded(f) => Some(f),
            _ => None,
        }
    }
}

// ===== 刀②：菜单 Play 请求形（E-0229 面2 ⑤/⑧；2026-11-13 命令面班） =====
//
// 证据：FUN_6f2d8970=Skirmish Play 装载请求填充体（唯一 caller=FUN_6f2da110，
// 9 参 stdcall；字段族 9 行/路径缓冲 0x104/EvtTimer 布防对），与 E-0214
// FUN_6f2d8a60 家族契约同构；链全表单一源=`crate::glue::cases` 第十三面
// （SKIRMISH_PLAY_CHAIN/PLAY_REQUEST_FIELDS/PLAY_REQUEST_GATE_BIT，
// 572de224 刀F3）。本节只具名 headless 装载序实际消费的字段；其余 7 参
// 语义 UNPROVEN 不猜（raw 字段族表在 glue::cases，不复制）。

/// Play 请求装载门位（E-0229 面2 ⑤：`FUN_6f2d8970` 门 `param_3 & 0x200`——
/// 置位→`Ordinal_289(0,path,1)` 档内路径探测 / 清位→`FUN_6f76ed90()` 安装根
/// 探测；与 E-0212 锚① `FUN_6f2850c0` 同形）。
///
/// **跨模块互证锚（编译期钉死）**：glue::cases `PLAY_REQUEST_GATE_BIT` ≡
/// mapload `loadchain_flow::SESSION_GATE_BIT`——两窗独立登记同值 0x200
/// （572de224 / e0212 装载序班），位值漂移即编译红。
pub const PLAY_REQUEST_GATE_BIT: u32 = crate::glue::cases::PLAY_REQUEST_GATE_BIT;
const _: () = assert!(
    crate::glue::cases::PLAY_REQUEST_GATE_BIT == loadchain_flow::SESSION_GATE_BIT,
    "Play 装载门位与 mapload SESSION_GATE_BIT 跨模块互证锚破坏"
);

/// 菜单 Play 请求形（Skirmish 屏 Play → `FUN_6f2da110` → `FUN_6f2d8970`
/// 9 参装载请求对象的 headless 投影，E-0229 面2 ⑤/⑧）。
///
/// 只具名本链消费的两项：
/// - `map_path`：请求对象 `+0x14` 路径缓冲（容量 0x104=`crate::glue::cases::
///   PLAY_REQUEST_PATH_CAP`；来源=`FUN_6f29be90` 地图路径）；
/// - `flags`：`param_3` 原值（落请求对象 `+0xc`）。注意与 `param_4`（旗标
///   打包器 `FUN_6f2c1510` 产物，落 `+0x10`）分立——两域同名「旗标」不同源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayRequest {
    /// 地图路径（分流/存在门/容器链的链输入；读档源=存档路径，路由前置面
    /// 消费后链输入切换为存档嵌入地图路径——LMLOAD-SAVEDGAME-W）。
    pub map_path: PathBuf,
    /// `param_3` 原值（位 0x200=装载门位，见 [`PLAY_REQUEST_GATE_BIT`]）。
    pub flags: u32,
    /// 会话装配 game-type flags（`[setup+0xa0]` 域；字段名=E-0331 Q10b 在档）。
    ///
    /// 值域（E-0338 增补 LMLOAD-EV S3 双形表）：LAN 读档源直调形=**0x200 字面**
    /// （`menuflow::lmload_e0338::LM_LOAD_FLAGS_LITERAL`＝存档局位）；LAN 创房
    /// 源=**1**（`LAN_HOST_ENTRY_FORMS[0].flags`）；Skirmish 9 参形全值 UNPROVEN
    /// （E-0126 未决⑥沿留）——产品传 0＝bit9 清（带门证据：常规局建玩家带
    /// ——E-0287 EV2 事实⑫ `stat+0xa0` bit9==0 才建带），只承载 bit9 事实不
    /// 冒充全值。装载执行体消费=bit9（`[ecx+0xa0]&0x200` 存档局门，E-0338
    /// G3-2）；与 `flags`（`+0xc` 装载门位）**同值 0x200 异域**（E-0338 验收
    /// 注记口径维持）。
    pub game_type_flags: u32,
}

impl PlayRequest {
    /// 装载门位是否置位（`flags & PLAY_REQUEST_GATE_BIT != 0`）。
    pub fn gate_bit(&self) -> bool {
        self.flags & PLAY_REQUEST_GATE_BIT != 0
    }
}

/// 装载来源（刀②：Play 请求接进分流前置后，-loadfile 与菜单 Play 两源可辨）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadOrigin {
    /// -loadfile 暂存路径（E-0190 `DAT_6fbe55a8` → 消费体）。
    LoadFile,
    /// 菜单 Play 请求（E-0229 面2 Skirmish Play 链）。载荷=装载门位是否置位
    /// （置位=档内路径探测形 / 清位=安装根探测形，见 [`PlayRequest::gate_bit`]）。
    MenuPlay { gate_bit: bool },
}

/// 装载会话驱动器：一次 run 走完整条纵向链（headless）。
#[derive(Debug)]
pub struct LoadSession {
    map_path: PathBuf,
    policy: LoadPolicy,
    origin: LoadOrigin,
    /// 会话装配 game-type flags（`[setup+0xa0]` 域；bit9=存档局门——
    /// `savedgame::SAVED_GAME_GATE_BIT` 单源，E-0338 G3-2）。
    game_type_flags: u32,
}

/// 启动结果：四态显式（成功/分流拒绝/未支持支/失败）。
#[derive(Debug)]
pub enum StartOutcome {
    /// 成功入会话。
    Started(GameSession),
    /// 分流非地图支（Replay/Idle）：不建会话、不报错——分流本身是引擎正确行为。
    BranchRejected { branch: Branch },
    /// 引擎有此支但本库未支持（显式未实现，非错误）。
    Unsupported { what: &'static str },
    /// 失败：阶段 + 原因 + 到失败为止的转换记录。
    Failed(LoadFailure),
}

#[derive(Debug)]
pub struct LoadFailure {
    pub stage: LoadStage,
    pub error: SessionError,
    pub transitions: Vec<Transition>,
}

impl LoadSession {
    /// 从装载路径建驱动器（路径来源=-loadfile 暂存或 UI 选择，E-0190）。
    pub fn new(map_path: impl Into<PathBuf>, policy: LoadPolicy) -> Self {
        LoadSession {
            map_path: map_path.into(),
            policy,
            origin: LoadOrigin::LoadFile,
            game_type_flags: 0,
        }
    }

    /// 刀②：从菜单 Play 请求建驱动器（Skirmish Play 链→装载分流前置接点，
    /// E-0229 面2 ⑧）。
    ///
    /// 引擎静态链序（拓扑序，非运行期声明）：Play 处理器门〔可见门
    /// `FUN_6f0be360(1)`/地图门 `FUN_6f292200`——屏态门，本模型不建模〕→
    /// 旗标打包 `FUN_6f2c1510` → 请求填充 `FUN_6f2d8970`（**装载门位
    /// 0x200 在此选路径源**）→ 通道通知 `FUN_6f30eda0(*this,0)+
    /// FUN_6f30e610()` → 会话命令通道 0x4009xxxx 键族 → 启动编排
    /// `FUN_6f2856d0` → 键 0x4009007e 二选一 → 启动体 `FUN_6f2848d0`
    /// （=装载序起点；`crate::glue::cases::GAME_SESSION_STAGE_ANCHORS`
    /// Locate 行同体）。
    ///
    /// **通道段折并**（显式建模边界，不猜）：接收端派发环未证（E-0229
    /// 未决4）——headless 模型把「请求登记→通道→启动体」折并为直达装载序
    /// （classify→存在门→容器链，即既有 [`LoadSession::run`] 全链），不建
    /// 通道模型（[`pending_items`] 在册）。
    pub fn from_play_request(req: PlayRequest, policy: LoadPolicy) -> Self {
        let gate_bit = req.gate_bit();
        LoadSession {
            map_path: req.map_path,
            policy,
            origin: LoadOrigin::MenuPlay { gate_bit },
            game_type_flags: req.game_type_flags,
        }
    }

    pub fn policy(&self) -> &LoadPolicy {
        &self.policy
    }

    pub fn map_path(&self) -> &Path {
        &self.map_path
    }

    /// 会话装配 game-type flags（`[setup+0xa0]` 域；bit9=存档局门位——
    /// 读档源 0x200 字面／LAN 创房源 1／常规局 bit9 清，见
    /// [`PlayRequest::game_type_flags`] 值域注记）。
    pub fn game_type_flags(&self) -> u32 {
        self.game_type_flags
    }

    /// 装载来源（刀②：-loadfile 与菜单 Play 两源可辨）。
    pub fn origin(&self) -> LoadOrigin {
        self.origin
    }

    /// 执行整条纵向链。序=headless 模型序（锚位注记见 [`LoadStage`]）：
    /// 分流（FUN_6f2c4c30）→ 存在门（锚②）→ 尾缀门+开档（FUN_6f702cd0+
    /// FUN_6f6f1060）→ w3i → 双校验 → w3e → j → 建会话。
    /// 每步留一条 [`Transition`]；任一门失败即止（无部分会话残留——锚③弃装语义）。
    pub fn run(self) -> StartOutcome {
        let LoadSession {
            map_path,
            policy,
            origin,
            game_type_flags,
        } = self;
        let mut tr: Vec<Transition> = Vec::new();
        // 刀②前置：装载门位清位支=安装根路径源（FUN_6f2d8970 门 else 支
        // `FUN_6f76ed90()` 探测=E-0212 锚①同形，失败返 0）。headless 无
        // 安装根，显式 Unsupported（引擎支证据在库、环境面不可执行；
        // 置位支=档内路径探测 `Ordinal_289(0,path,1)` 形，路径即本链输入）。
        if origin == (LoadOrigin::MenuPlay { gate_bit: false }) {
            return StartOutcome::Unsupported {
                what: "菜单 Play 安装根路径源支（FUN_6f76ed90 探测面；headless 无\
                       安装根——E-0212 锚①/E-0229 ⑤ 同形）",
            };
        }
        // 存档局路由前置面（装载执行体 `FUN_6f282fc0` 存档局支：门
        // `[ecx+0xa0]&0x200`——E-0338 G3-2＋LMLOAD-EV S5；LMLOAD-SAVEDGAME-W
        // 2026-12-11）。置位支=不调装载核的常规图输入面：链输入切换为存档
        // 嵌入地图路径（`FUN_6f1c62b0` getter 域＝S5 `FUN_6f051310(getter)`
        // 安装面的产品承载），启动体开档链两态共用（LMLOAD-EV S3 屏 1 通用
        // 切入臂注记核）。S5 安装记录值域与 UNPROVEN 边界见
        // [`savedgame`] 档头（`+0x3e4/+0x379/+0x37c/+0x430` 值域未决③不造）。
        let mut map_path = map_path;
        let mut saved_face: Option<savedgame::SavedGameSessionFace> = None;
        if game_type_flags & savedgame::SAVED_GAME_GATE_BIT != 0 {
            // 存在门（锚②同门——启动体两态共用路径门；输入=交接存档路径）。
            if !map_path.exists() {
                return StartOutcome::Failed(LoadFailure {
                    stage: LoadStage::Locate,
                    error: SessionError::MapNotFound(map_path.clone()),
                    transitions: tr,
                });
            }
            // CSaveGame 读面（E-0329③ `FUN_6f2dbb90` 同原语域——CSaveGame 构造
            // →`FUN_6f22fb40(path)` 读；`FUN_6f2c5980` 体未取＝洞登记，产品不
            // 冒充其体内序。真 deflate 档/内容层错误显式失败不猜——E-0119
            // 未决⑤，真版 `.w3z` 不静默）。
            let bytes = match std::fs::read(&map_path) {
                Ok(b) => b,
                Err(e) => {
                    return StartOutcome::Failed(LoadFailure {
                        stage: LoadStage::ReadSave,
                        error: SessionError::SaveRead(format!("存档读取失败：{e}")),
                        transitions: tr,
                    });
                }
            };
            let content = match crate::save::read_savegame_auto_len(&bytes) {
                Ok((_archive, c)) => c,
                Err(e) => {
                    return StartOutcome::Failed(LoadFailure {
                        stage: LoadStage::ReadSave,
                        // SavegameError 无 Display（save 域错误面既有形态）——
                        // Debug 面承载（失败原因可读性由 reason 前缀补）。
                        error: SessionError::SaveRead(format!("{e:?}")),
                        transitions: tr,
                    });
                }
            };
            let embedded = savedgame::embedded_map_path(&content);
            if embedded.is_empty() {
                return StartOutcome::Failed(LoadFailure {
                    stage: LoadStage::ReadSave,
                    error: SessionError::SaveRead(
                        "存档缺嵌入地图路径（HM3W 容器名域空——FUN_6f1c62b0 getter 域）".into(),
                    ),
                    transitions: tr,
                });
            }
            let install = savedgame::setup_install(&map_path, &content);
            tr.push(Transition::SaveRead {
                slots: content.slots.len(),
                map_path: embedded.clone(),
            });
            tr.push(Transition::SavedGameInstall {
                save_name_present: install.save_name_present,
            });
            // 链输入切换（S5 `FUN_6f051310(getter)` 安装面产品承载）。
            map_path = PathBuf::from(embedded);
            saved_face = Some(savedgame::SavedGameSessionFace { install, content });
        }
        // 路径字节口径：classify/尾缀门只做空与尾缀比较，lossy 不影响判定。
        let path_bytes = map_path.to_string_lossy().into_owned().into_bytes();

        // 1. 分流（FUN_6f2c4c30 classify；三支=事实A1-1 静态转录，地图支
        //    运行期坐实=E-0228 事实⑤）：仅地图支继续。
        let branch = loadchain_flow::classify(&path_bytes);
        match branch {
            Branch::Map => tr.push(Transition::Dispatched(branch)),
            other => {
                return StartOutcome::BranchRejected { branch: other };
            }
        }

        // 2. 存在门（锚② FUN_6f2848d0 头段：路径空 ∨ 档不存在 → 失败块；
        //    锚① 在 -loadfile 链上位装载核之后，不支撑此序，见 LoadStage 注记）。
        if !map_path.exists() {
            return StartOutcome::Failed(LoadFailure {
                stage: LoadStage::Locate,
                error: SessionError::MapNotFound(map_path.clone()),
                transitions: tr,
            });
        }

        // 3. 容器尾缀门（FUN_6f702cd0 .w3m/.w3x + .w3n 判定；皆不中=弃装）。
        let kind = match loadchain_flow::container_kind(&path_bytes) {
            Some(k @ (ContainerKind::W3m | ContainerKind::W3x)) => k,
            Some(ContainerKind::W3n) => {
                return StartOutcome::Unsupported {
                    what: "战役支 .w3n（FUN_6f6ec610 w3f 走查壳；E-0212 未决⑩未取证）",
                };
            }
            None => {
                return StartOutcome::Failed(LoadFailure {
                    stage: LoadStage::Open,
                    error: SessionError::NotMapContainer,
                    transitions: tr,
                });
            }
        };
        tr.push(Transition::ContainerAccepted(kind));

        // 4. 开档（HM3W + 嵌套 MPQ@0x200；锚③失败=整体弃装）。
        let mut map = match MapArchive::open(&map_path) {
            Ok(m) => m,
            Err(e) => {
                return StartOutcome::Failed(LoadFailure {
                    stage: LoadStage::Open,
                    error: SessionError::ContainerOpen(e.to_string()),
                    transitions: tr,
                });
            }
        };
        tr.push(Transition::ContainerOpened);

        // 5. war3map.w3i（挂载门锚 FUN_6f6f0de0；恒必需）；版本门在解析内
        //    （FUN_6f708620 ver>25 → W3iVersionRejected）。
        let info_raw = match map.read(b"war3map.w3i") {
            Ok(b) => b,
            Err(_) => {
                return StartOutcome::Failed(LoadFailure {
                    stage: LoadStage::ReadInfo,
                    error: SessionError::MissingFile("war3map.w3i"),
                    transitions: tr,
                });
            }
        };
        let w3i_len = info_raw.len();
        let w3i: W3iInfo = match mapload::parse_w3i_info(&info_raw, W3I_SEGMENTS_FULL) {
            Ok(d) => d,
            Err(e) => {
                return StartOutcome::Failed(LoadFailure {
                    stage: LoadStage::ReadInfo,
                    error: SessionError::Format("war3map.w3i", e),
                    transitions: tr,
                });
            }
        };
        tr.push(Transition::BaseFileRead {
            name: "war3map.w3i",
            len: w3i_len,
        });

        // 6. 双校验（装载核序 rotate → SHA-1；缺档跳过=引擎 iVar2 门；两处强制面事实A4-16）。
        let checksums = match mapload::map_checksums(&mut map) {
            Ok(c) => c,
            Err(e) => {
                return StartOutcome::Failed(LoadFailure {
                    stage: LoadStage::Checksums,
                    error: SessionError::ContainerOpen(e.to_string()),
                    transitions: tr,
                });
            }
        };
        tr.push(Transition::Checksums {
            present: checksums.present.len(),
            rotate: checksums.rotate,
        });

        // 7. war3map.w3e（策略必需时；引擎读体=世界初始化 FUN_6f72f180 走查，
        //    魔法/版本门在解析内）。
        let mut terrain = None;
        if policy.base_files.contains(&"war3map.w3e") {
            let raw = match map.read(b"war3map.w3e") {
                Ok(b) => b,
                Err(_) => {
                    return StartOutcome::Failed(LoadFailure {
                        stage: LoadStage::ReadTerrain,
                        error: SessionError::MissingFile("war3map.w3e"),
                        transitions: tr,
                    });
                }
            };
            let len = raw.len();
            let t = match mapload::parse_w3e_terrain(&raw) {
                Ok(t) => t,
                Err(e) => {
                    return StartOutcome::Failed(LoadFailure {
                        stage: LoadStage::ReadTerrain,
                        error: SessionError::Format("war3map.w3e", e),
                        transitions: tr,
                    });
                }
            };
            terrain = Some(TerrainInfo {
                version: t.version,
                tileset_letter: t.tileset_letter,
                tileset_flag: t.tileset_flag,
                tileset_ids: t.tileset_ids.len(),
                width: t.width,
                height: t.height,
                origin: t.tail10,
            });
            tr.push(Transition::BaseFileRead {
                name: "war3map.w3e",
                len,
            });
        }

        // 8. war3map.j（策略必需时；字节喂 JASS 最小运行时——E-0211 消费刀③
        //    接线：from_map_script_bytes 字节级入口〔读取+扫描+native 三态〕；
        //    完整 VM 面 Unsupported——未决②④⑤⑦）。
        //    读面=引擎第三脚本读面同序（E-0211 增补J3 `FUN_6f1f0910`＝先按名
        //    直查、后 `scripts\` 前缀回落，与 `boot::load_with_scripts_fallback`
        //    同一顺序）：保护图把脚本放在 `scripts\war3map.j`——DotA v6.83d 语料
        //    顶名 hash 零命中、`scripts\` 名 3,169,637B 在档。顶名在档的普通图
        //    行为不变（首查即中）。
        let mut script = None;
        let mut script_runtime = crate::script_runtime::ScriptRuntime::empty();
        if policy.base_files.contains(&"war3map.j") {
            let raw = match map.read(b"war3map.j") {
                Ok(b) => b,
                Err(_) => match map.read(b"scripts\\war3map.j") {
                    Ok(b) => b,
                    Err(_) => {
                        return StartOutcome::Failed(LoadFailure {
                            stage: LoadStage::ReadScript,
                            error: SessionError::MissingFile("war3map.j"),
                            transitions: tr,
                        });
                    }
                },
            };
            script_runtime = crate::script_runtime::ScriptRuntime::adopt(
                crate::script_runtime::ScriptRuntime::from_map_script_bytes(&raw),
            );
            script = Some(ScriptInfo { len: raw.len() });
            tr.push(Transition::BaseFileRead {
                name: "war3map.j",
                len: raw.len(),
            });
        }

        // 8.5 对象数据七槽（E-0229 描述符表七扩展名全探查；缺档=静默跳过
        //     =事实A12，在档=双假设裁决——e0229 增补四/五。装载位相=headless
        //     产品序：引擎侧对象数据走查在世界初始化前置带〔FUN_6f76e800→
        //     FUN_6f756c00，先于 WaitWorld〕，与本链 ReadScript 后、CreateSession
        //     前同段。只读模型：apply/合入相 Unsupported〔pending 在册〕，
        //     不派生任何单位行为）。
        let object_data = MapObjectData::read_from(&mut map);
        for slot in &object_data.slots {
            if let Some(len) = slot.bytes_len {
                tr.push(Transition::ObjectDataRead { ext: slot.ext, len });
            }
        }

        // 8.7 war3map.doo 放置记录档（E-0229 勘误三 读体 FUN_6f7567e0；
        //     引擎位相=世界初始化前置带邻站〔FUN_6f76e800 族〕，同对象数据段。
        //     缺档=结构化缺席——对战图 doo∈MELEE_BASELINE 恒在档，六图语料零
        //     缺档样本，引擎失败面未证不猜；在档损坏=结构化错误保留）。
        let doo = match map.read(b"war3map.doo") {
            Ok(bytes) => {
                let len = bytes.len();
                match mapload::parse_doo_file(&bytes) {
                    Ok(f) => {
                        tr.push(Transition::DooRead {
                            len,
                            count: f.header.count,
                        });
                        DooOutcome::Loaded(Box::new(f))
                    }
                    Err(e) => DooOutcome::ParseFailed(e),
                }
            }
            Err(_) => DooOutcome::Absent,
        };

        // 9. 建会话：数据面初始化 + 相位机时序推进（Glue→Loading→WaitWorld；
        //    construct_ui=时序模型断言〔CGameUI 于装载屏期内构造，§13 实测〕，
        //    非 UI 实体构造声明；WaitWorld 即 headless 自主推进上限，Live 只经
        //    live_state 观测门显式注入——GameSession::advance_to_live）。
        let players = w3i.segments.players.items.clone();
        let player_count_declared = w3i.segments.players.count;
        let metadata = MapMetadata {
            container_name: map.header.map_name.clone(),
            hm3w_flags: map.header.flags,
            hm3w_player_slots: map.header.player_slot_count,
            w3i_version: w3i.version,
            w3i_name_cstr: w3i.cstr_08.clone(),
            w3i_flags: w3i.flags,
            w3i_tileset: w3i.byte_444,
            player_slots: w3i.player_slots,
            checksums,
        };
        let mut lifecycle = Lifecycle::new();
        let mut phase_history = vec![Phase::Glue];
        // 顺序违例=编程错误（fresh 相位机按契约序驱动），panic 即 bug 面。
        lifecycle
            .dispatch(Branch::Map)
            .expect("fresh 相位机 dispatch 不可能违例");
        lifecycle
            .enter_loading()
            .expect("已 dispatch(Map) 后 enter_loading 不可能违例");
        lifecycle
            .construct_ui()
            .expect("装载屏期内 construct_ui 不可能违例");
        lifecycle
            .enter_no_screen()
            .expect("ui 已构造后 enter_no_screen 不可能违例");
        phase_history.push(Phase::Loading);
        phase_history.push(Phase::WaitWorld);
        for p in &phase_history[1..] {
            tr.push(Transition::Phase(*p));
        }
        tr.push(Transition::SessionCreated {
            players: players.len(),
        });

        StartOutcome::Started(GameSession {
            metadata,
            terrain,
            script,
            script_runtime,
            players,
            player_count_declared,
            object_data,
            doo,
            lifecycle,
            transitions: tr,
            phase_history,
            origin,
            saved_game: saved_face,
            exit_state: None,
            live_entry: None,
            recorder: None,
        })
    }
}
