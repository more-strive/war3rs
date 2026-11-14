//! 游戏会话最小纵向链（P2 纵向·窗 2：地图装载 → GameSession 初始化 → 退出回 Glue；
//! 命令面班两刀追加：刀①暂停/恢复挂点+刀②Skirmish Play 请求接线）。
//!
//! 纯消费刀（零新取证）。证据全部在库：
//! - E-0212（装载序静态链 + war3map 格式面；数据面已产品化于 [`crate::mapload`]；
//!   分流三支=事实A1-1 静态转录）；
//! - E-0228（装载分派地图支运行期坐实〔0x8000 置位/暂存清零〕+ 锚①②失败面；
//!   Idle 支无运行期观察）；
//! - E-0190（-loadfile 暂存 `DAT_6fbe55a8` → 消费体路径）；
//! - E-0008/E-0193/E-0206（装载屏 `1=Loading`、CGameUI 构造期、无屏哨兵 `0x11`）；
//! - E-0177/E-0126（离场链：GOM → `SetScreen(0xc)` 结算屏 → 主菜单）；
//! - E-0213（刀①：面②暂停-恢复命令对 0xa0001/0xa0002——经 [`crate::glue::ingame`]
//!   刀B `pause()/resume()` 接入 [`GameSession::submit`]；面四暂停冻结=平移门链
//!   静态锚只作对应注记，运行期逐帧行为不下断言）+ E-0167/E-0192（暂停 UI 入口
//!   =EscMenuMainPanel `PauseButton` → 切换钮 `FUN_6f3a_53b0`，经 ingame 刀B 在库）；
//! - E-0229（刀②：面2 Skirmish Play→启动体静态链——菜单 Play 请求形
//!   〔FUN_6f2d8970 9 参请求对象〕接进 [`LoadSession`] 分流前置；装载门位
//!   0x200 与 mapload `SESSION_GATE_BIT` 跨模块互证锚编译期钉死；通道接收端
//!   派发环〔未决4〕未证不实现，显式 Pending）。
//! - E-0211（刀③：JASS 最小运行闭环消费——war3map.j 读取字节喂
//!   [`crate::script_runtime::ScriptRuntime`] 字节级入口（`from_map_script_bytes`，
//!   E-0211 消费注记预留接点）；最小面=扫描+native 三态+GetHandleId 唯一
//!   体级调用；完整 VM（编译器内环/执行器带/触发器=未决②④⑤）仍 Unsupported）。
//! - E-0229 增补四/五/六（对象数据刀：w3u 族对象文件→会话只读数据模型——
//!   [`MapObjectData`] 七槽〔描述符表扩展名单一源〕+辅对门双假设裁决
//!   〔`objdata::parse_object_file_auto`，门按对象库类型=消费注记二语料
//!   发现〕+语料钉值门表〔`objdata::CORPUS_AUX_GATE`：w3u/w3b 关、w3d/w3a
//!   开〕；apply/合入相 Unsupported 在册）。
//!
//! 本模块把 [`crate::mapload`]（数据面）与 [`crate::glue::ingame`]（相位机）接成一条
//! headless 可执行的会话链：定位 → 开档 → 校验读取基础文件 → 双校验 → 建会话
//! （玩家/地图元数据初始化）→ 显式退出态。**相位推进是时序模型断言**
//! （glue::ingame 既有口径），不是运行期执行声明——世界推进（Live）、脚本 VM、
//! 战斗规则一律不实现，见 [`pending_items`]。
//!
//! 边界（勿越）：
//! 1. 不实现真实战斗规则、单位模拟、世界推进；
//! 2. 不把静态解析器误称为游戏运行——headless 会话**自主推进**上限相位 =
//!    [`Phase::WaitWorld`]（与 glue::ingame「本机可验到的最高相位」同一口径）；
//!    [`Phase::Live`] 只能经 [`crate::live_state`] 观测门**显式注入**
//!    （[`GameSession::advance_to_live`]：他机探针/可见对照/用户证言；
//!    本机自观测与模型自身拒绝——E-0206 断点纪律 + E-0104 环判据证伪）；
//! 3. 运行期未知行为显式建模为 [`PendingKind::Pending`]（证据在库、headless 不可执行）
//!    或 [`PendingKind::Unsupported`]（引擎面未定谳/未取证，不得实现），不猜测。

use std::path::{Path, PathBuf};

use crate::glue::ingame::{self, Lifecycle, PauseEmit, Phase, Sample, Step};
use crate::mapload::loadchain_flow::{self, Branch, ContainerKind};
use crate::mapload::{
    self, MapArchive, MapChecksums, MapFmtError, W3iInfo, W3iPlayer, W3I_SEGMENTS_FULL,
};
use crate::objdata;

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
    /// w3i 版本（版本门 ≤25 已过）。
    pub w3i_version: u32,
    /// w3i 首串域 `cstr_08`（@+8 max 0x6d）raw——**语义 UNPROVEN**（地图名候选，
    /// 常为 TRIGSTR_### 键；回落消费序=未决⑤变形，不猜）。
    pub w3i_name_cstr: Vec<u8>,
    /// w3i flags（+0x440；bit 语义面在库仅部分锚定，raw 透出）。
    pub w3i_flags: u32,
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
}

/// 脚本面（仅字节在档事实；最小运行时见 [`GameSession::script_runtime`]，
/// 完整 VM 执行 Unsupported——见 [`pending_items`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScriptInfo {
    /// war3map.j 字节长。
    pub len: usize,
}

// ===== 对象数据只读模型（E-0229 增补四/五/六 消费；2026-11-14 对象数据刀） =====
//
// 映射契约单一源=`crate::objdata`（w3u 族文件侧字段级转录 + 辅对门双假设
// 裁决 [`crate::objdata::parse_object_file_auto`] + 语料钉值门表
// [`crate::objdata::CORPUS_AUX_GATE`]）。本节只做会话层装配：按描述符表
// 七扩展名全探查（缺档=静默跳过=事实A12；在档=裁决入槽）。
//
// **只读边界**：apply/合入相（FUN_6f6e2c20/FUN_6f75b530 未逐体）不实现——
// 会话持有原始双表（原版/修改），不合并到标准库、不派生任何单位/技能行为
// （pending 在册）。

/// 对象数据槽位结局（在档三态 + 缺档）。
#[derive(Debug, Clone, PartialEq)]
pub enum ObjectDataOutcome {
    /// 缺档=静默跳过（事实A12：走查引擎对非必需对象族缺档静默跳过，非失败）。
    Absent,
    /// 双假设裁决命中（门按对象库类型=e0229 消费注记二；裁决面= objdata
    /// [`parse_object_file_auto`](crate::objdata::parse_object_file_auto)）。
    Loaded {
        /// 裁决命中的辅对门值。
        extended: bool,
        /// 双门同构命中（零修改条目形，门值不承载文件信息）。
        gate_indifferent: bool,
        file: Box<objdata::W3uFile>,
    },
    /// 在档但解析失败：结构化错误保留（引擎侧损坏文件失败面未证——不弃装、
    /// 不猜测，pending 在册）。
    ParseFailed(objdata::W3uParseError),
}

/// 对象数据槽位（一扩展名一槽；表序=objdata::DESCRIPTOR_RECORDS）。
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectDataSlot {
    /// 扩展名（含点；描述符表单一源）。
    pub ext: &'static str,
    /// 档案名（`"war3map"+ext`）。
    pub name: String,
    /// 在档字节长（`None`=缺档）。
    pub bytes_len: Option<usize>,
    pub outcome: ObjectDataOutcome,
}

impl ObjectDataSlot {
    /// 缺档槽（静默跳过语义，非错误）。
    pub fn absent(ext: &'static str) -> Self {
        ObjectDataSlot {
            ext,
            name: format!("war3map{ext}"),
            bytes_len: None,
            outcome: ObjectDataOutcome::Absent,
        }
    }

    /// 在档槽：字节 → 双假设裁决 → 结局（解析层纯函数，无档案依赖）。
    pub fn present(ext: &'static str, bytes: &[u8]) -> Self {
        let outcome = match objdata::parse_object_file_auto(bytes) {
            Ok(p) => ObjectDataOutcome::Loaded {
                extended: p.extended,
                gate_indifferent: p.gate_indifferent,
                file: Box::new(p.file),
            },
            Err(e) => ObjectDataOutcome::ParseFailed(e),
        };
        ObjectDataSlot {
            ext,
            name: format!("war3map{ext}"),
            bytes_len: Some(bytes.len()),
            outcome,
        }
    }
}

/// 地图对象数据存档（七槽全探查；只读模型）。
#[derive(Debug, Clone, PartialEq)]
pub struct MapObjectData {
    /// 七槽（表序=objdata::DESCRIPTOR_RECORDS：.w3u/.w3t/.w3a/.w3h/.w3q/.w3b/.w3d）。
    pub slots: Vec<ObjectDataSlot>,
}

impl MapObjectData {
    /// 从地图档案读七槽（探查名=`"war3map"+描述符表扩展名` 单一源；缺档=Absent，
    /// 在档=双假设裁决）。
    pub fn read_from(map: &mut MapArchive) -> Self {
        let slots = objdata::DESCRIPTOR_RECORDS
            .iter()
            .map(|rec| match map.read(format!("war3map{}", rec.ext).as_bytes()) {
                Ok(bytes) => ObjectDataSlot::present(rec.ext, &bytes),
                Err(_) => ObjectDataSlot::absent(rec.ext),
            })
            .collect();
        MapObjectData { slots }
    }

    /// 按扩展名取槽（扩展名域=描述符表七项；域外 `None`）。
    pub fn slot(&self, ext: &str) -> Option<&ObjectDataSlot> {
        self.slots.iter().find(|s| s.ext == ext)
    }

    /// 按扩展名取已装载文件（`None`=缺档或解析失败）。
    pub fn loaded(&self, ext: &str) -> Option<&objdata::W3uFile> {
        match &self.slot(ext)?.outcome {
            ObjectDataOutcome::Loaded { file, .. } => Some(file),
            _ => None,
        }
    }

    /// 在档槽数（Loaded+ParseFailed；缺档不计）。
    pub fn present_count(&self) -> usize {
        self.slots
            .iter()
            .filter(|s| s.bytes_len.is_some())
            .count()
    }
}

/// 未决/未支持面登记项。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingItem {
    pub kind: PendingKind,
    pub what: &'static str,
}

/// 未决分类：Pending=证据在库但 headless 不可执行；Unsupported=引擎面未定谳，不得实现。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingKind {
    Pending,
    Unsupported,
}

/// 本刀全部未决/未支持面（显式清单，不散落注释）。
pub fn pending_items() -> &'static [PendingItem] {
    const ITEMS: &[PendingItem] = &[
        PendingItem {
            kind: PendingKind::Pending,
            what: "世界推进/Live 相位运行期对拍：Live 进入端口=live_state 观测门\
                   （advance_to_live：他机探针/可见对照/用户证言注入，本机自观测\
                   拒绝——E-0206 断点纪律+E-0104 环判据证伪）；真实 LiveObservation\
                   采集未做，采集后逐帧行为对拍沿留",
        },
        PendingItem {
            kind: PendingKind::Unsupported,
            what: "war3map.j 完整 VM（编译器内环/执行器带/触发器=E-0211 未决②④⑤；\
                   名字构造点=未决⑦）：最小运行时已接（扫描+native 三态+\
                   GetHandleId 唯一体级），编译器执行不实现",
        },
        PendingItem {
            kind: PendingKind::Pending,
            what: "common.j/blizzard.j 库脚本装载（FUN_6f1ef8b0，E-0211 交叉）：\
                   需安装根基档面，最小链不接",
        },
        PendingItem {
            kind: PendingKind::Unsupported,
            what: "对局内命令域接入（netcmd 70 命令码面）：输入面=退出+暂停/恢复命令对\
                   （E-0213 面②），余显式 Unsupported",
        },
        PendingItem {
            kind: PendingKind::Unsupported,
            what: "战役支 .w3n/.w3f（FUN_6f6ec610 w3f 走查壳未取证，E-0212 未决⑩）",
        },
        PendingItem {
            kind: PendingKind::Unsupported,
            what: "录像支会话（FUN_6f2d8b50 装载入屏，E-0214 面另线）：分流显式拒绝",
        },
        PendingItem {
            kind: PendingKind::Unsupported,
            what: "战斗规则/单位模拟：无证据不实现（任务边界）",
        },
        PendingItem {
            kind: PendingKind::Pending,
            what: "TRIGSTR→wts 串表回落消费序（E-0212 未决⑤变形：wts 在档时消费序未取）",
        },
        PendingItem {
            kind: PendingKind::Pending,
            what: "w3i 逐域字段语义（未决③余半+段字段 stride 语义）：raw 透出不猜",
        },
        PendingItem {
            kind: PendingKind::Pending,
            what: "通道接收端派发环（E-0229 未决4：FUN_6f3119c0/FUN_6f311ae0 下游\
                   键→处理器注册表结构与泵站）：菜单 Play 请求接线止于装载分流\
                   前置，不建通道模型（发送值=函数指针入通道层为止）",
        },
        PendingItem {
            kind: PendingKind::Pending,
            what: "安装根路径源支（FUN_6f76ed90 探测=E-0212 锚①/E-0229 ⑤ 同形，\
                   失败返 0）：headless 无安装根，Play 请求装载门位清位走\
                   Unsupported（引擎支证据在库、环境面不可执行）",
        },
        PendingItem {
            kind: PendingKind::Unsupported,
            what: "对象数据 apply/合入相（FUN_6f6e2c20 apply 相与 FUN_6f75b530\
                   合入体未逐体，e0229 未决10）：会话只读装载原始双表（原版/\
                   修改），不合并入标准库、不派生单位/技能行为",
        },
        PendingItem {
            kind: PendingKind::Pending,
            what: "对象文件辅对门逐库实现（vt+0x14 七类虚实现未逐体，e0229\
                   增补六沿留）：门由语料钉值表（objdata::CORPUS_AUX_GATE：\
                   w3u/w3t/w3b 关、w3d/w3a 开）+双假设 auto 裁决承载；\
                   .w3h/.w3q 语料零样本",
        },
        PendingItem {
            kind: PendingKind::Pending,
            what: "对象文件在档但损坏的引擎失败面（未证）：headless 保留结构化\
                   错误（ObjectDataOutcome::ParseFailed 槽位）不弃装不猜测",
        },
    ];
    ITEMS
}

/// 退出终态（显式退出状态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitState {
    /// 离场链闭环回到 glue 主菜单（E-0177 GOM → 结算屏 → E-0126 SS 退场族收尾）。
    BackToGlue,
}

/// 输入窗口可提交的会话命令（退出+暂停/恢复命令对；其余显式 Unsupported）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionCommand {
    /// 退出回主菜单（GOM 模态链）。
    ExitToMenu,
    /// 刀①：暂停（`CNetCommandPause` 命令码 0xa0001/状态字节 1，E-0213 面②）。
    ///
    /// 挂点=仲裁结论（655b8c0a 待仲裁件①，2026-11-13 编排窗移交）：
    /// **`game_session.submit`**——宿主编排序不复制进会话层，会话只透传
    /// 命令对发射（[`crate::camstate`] 刀19 宿主模型单一源，不并轨）。
    Pause,
    /// 刀①：恢复（`CNetCommandUnpause` 命令码 0xa0002/状态字节 2，E-0213 面②）。
    Unpause,
    /// 其它任何命令——占位显式拒绝，防误把未实现面当已支持。
    Other(&'static str),
}

/// 命令提交结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandResult {
    /// 退出链完成：本次新增的相位段（终态 BackToGlue）。
    Exited(Vec<Phase>),
    /// 刀①：暂停/恢复命令已发射（三元组单一源=glue::ingame `PAUSE_EMIT`/
    /// `RESUME_EMIT`〔canon=camstate 刀3 常量〕；`emit.cmd` 0xa0001/0xa0002
    /// 区分方向）。
    Emitted(PauseEmit),
    /// 未实现面（含 [`SessionCommand::Other`] 全集）。
    Unsupported(&'static str),
    /// 相位机违例（glue::ingame Violation 包装）。
    Rejected(&'static str),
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
    /// 地图路径（分流/存在门/容器链的链输入）。
    pub map_path: PathBuf,
    /// `param_3` 原值（位 0x200=装载门位，见 [`PLAY_REQUEST_GATE_BIT`]）。
    pub flags: u32,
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

/// headless 游戏会话：数据面元数据 + 相位机 + 退出态。
///
/// 消费面：HUD 用 [`GameSession::hud_snapshot`]；输入窗口用 [`GameSession::submit`]。
#[derive(Debug)]
pub struct GameSession {
    metadata: MapMetadata,
    terrain: Option<TerrainInfo>,
    script: Option<ScriptInfo>,
    /// JASS 最小脚本运行时（E-0211 消费刀③接线：装载段字节级入口喂入；
    /// 未装载政策=empty——`invoke_script_once` 得 NoScript·Absent）。
    script_runtime: crate::script_runtime::ScriptRuntime,
    players: Vec<W3iPlayer>,
    player_count_declared: Option<u32>,
    /// 对象数据七槽存档（E-0229 增补四/五 消费；只读模型——
    /// [`GameSession::object_data`]）。
    object_data: MapObjectData,
    lifecycle: Lifecycle,
    transitions: Vec<Transition>,
    phase_history: Vec<Phase>,
    origin: LoadOrigin,
    exit_state: Option<ExitState>,
    /// Live 进入登记（None=未注入；经 [`GameSession::advance_to_live`]）。
    live_entry: Option<crate::live_state::LiveEntryRecord>,
    /// 录像记录器（E-0214 事实③ 记录链接点，刀C；None=未开录）。
    recorder: Option<crate::replay::Recorder>,
}

impl LoadSession {
    /// 从装载路径建驱动器（路径来源=-loadfile 暂存或 UI 选择，E-0190）。
    pub fn new(map_path: impl Into<PathBuf>, policy: LoadPolicy) -> Self {
        LoadSession {
            map_path: map_path.into(),
            policy,
            origin: LoadOrigin::LoadFile,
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
        }
    }

    pub fn policy(&self) -> &LoadPolicy {
        &self.policy
    }

    pub fn map_path(&self) -> &Path {
        &self.map_path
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
            });
            tr.push(Transition::BaseFileRead {
                name: "war3map.w3e",
                len,
            });
        }

        // 8. war3map.j（策略必需时；字节喂 JASS 最小运行时——E-0211 消费刀③
        //    接线：from_map_script_bytes 字节级入口〔读取+扫描+native 三态〕；
        //    完整 VM 面 Unsupported——未决②④⑤⑦）。
        let mut script = None;
        let mut script_runtime = crate::script_runtime::ScriptRuntime::empty();
        if policy.base_files.contains(&"war3map.j") {
            let raw = match map.read(b"war3map.j") {
                Ok(b) => b,
                Err(_) => {
                    return StartOutcome::Failed(LoadFailure {
                        stage: LoadStage::ReadScript,
                        error: SessionError::MissingFile("war3map.j"),
                        transitions: tr,
                    });
                }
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
                tr.push(Transition::ObjectDataRead {
                    ext: slot.ext,
                    len,
                });
            }
        }

        // 9. 建会话：数据面初始化 + 相位机时序推进（Glue→Loading→WaitWorld；
        //    construct_ui=时序模型断言〔CGameUI 于装载屏期内构造，§13 实测〕，
        //    非 UI 实体构造声明；WaitWorld 即 headless 自主推进上限，Live 只经
        //    live_state 观测门显式注入——GameSession::advance_to_live）。
        let players = w3i.segments.players.items.clone();
        let player_count_declared = w3i.segments.players.count;
        let metadata = MapMetadata {
            container_name: map.header.map_name.clone(),
            w3i_version: w3i.version,
            w3i_name_cstr: w3i.cstr_08.clone(),
            w3i_flags: w3i.flags,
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
            lifecycle,
            transitions: tr,
            phase_history,
            origin,
            exit_state: None,
            live_entry: None,
            recorder: None,
        })
    }
}

/// HUD 快照（一次采样的全部稳定字段；供 HUD/预览渲染消费）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HudSnapshot {
    /// 会话相位（glue::ingame Phase）。
    pub phase: Phase,
    /// 当前 glue 屏枚举投影（对局内含 Ending→0x11 无屏哨兵；Glue/Loading/结算→屏号）。
    pub screen_enum: u32,
    /// 暂停旗（相位机镜像；刀①起显式命令面 `submit(Pause/Unpause)` 可翻转——
    /// E-0213 面②命令对，judge 采样口径同源；headless 新会话初值恒 false）。
    pub paused: bool,
    /// HM3W 容器名（lossy 文本）。
    pub map_name: String,
    /// w3i 版本。
    pub w3i_version: u32,
    /// 地形摘要（策略不含 w3e 时为 None）。
    pub terrain: Option<TerrainInfo>,
    /// 玩家项数（w3i 段表）。
    pub player_count: usize,
    /// 是否已退出回主菜单。
    pub exited: bool,
}

impl GameSession {
    pub fn phase(&self) -> Phase {
        self.lifecycle.phase()
    }

    pub fn metadata(&self) -> &MapMetadata {
        &self.metadata
    }

    pub fn terrain(&self) -> Option<TerrainInfo> {
        self.terrain
    }

    pub fn script(&self) -> Option<ScriptInfo> {
        self.script
    }

    /// JASS 最小脚本运行时（E-0211 消费刀③）：war3map.j 扫描+native 三态+
    /// 调用分派（唯一体级=GetHandleId）；未装载政策得 empty 运行时。
    pub fn script_runtime(&self) -> &crate::script_runtime::ScriptRuntime {
        &self.script_runtime
    }

    /// 会话单次脚本调用（可记录结果：扫描摘要+受控 GetHandleId 探测；
    /// 幂等——「调用一次」语义由本会话消费面保证）。
    pub fn invoke_script_once(&mut self) -> crate::script_runtime::SessionRecord {
        self.script_runtime.invoke_once()
    }

    /// w3i 段玩家项（stride 0x84 解析产物 raw；逐字段语义 UNPROVEN）。
    pub fn players(&self) -> &[W3iPlayer] {
        &self.players
    }

    /// w3i 段声明的玩家计数（EOF 软缺省截断时与 items 数可能不一致，如实双透出）。
    pub fn player_count_declared(&self) -> Option<u32> {
        self.player_count_declared
    }

    /// 对象数据七槽存档（E-0229 增补四/五 消费；只读模型——原始双表，不合并不
    /// 执行；缺档=静默跳过，在档损坏=结构化错误保留槽位）。
    pub fn object_data(&self) -> &MapObjectData {
        &self.object_data
    }

    /// 相位机引用（探针采样回放/高级消费面）。
    pub fn lifecycle(&self) -> &Lifecycle {
        &self.lifecycle
    }

    /// 装载期状态转换全录（含失败前置段——失败路径见 [`LoadFailure::transitions`]）。
    pub fn transitions(&self) -> &[Transition] {
        &self.transitions
    }

    /// 相位史（含初值 Glue）。
    pub fn phase_history(&self) -> &[Phase] {
        &self.phase_history
    }

    /// 退出终态（None=未退出）。
    pub fn exit_state(&self) -> Option<ExitState> {
        self.exit_state
    }

    /// HUD 快照。
    ///
    /// 屏枚举投影：装载屏/结算屏/主菜单=相位机 record 语义直映；
    /// Ending 期 GOM 模态仍叠在对局屏上（E-0177：`SetScreen(0xc)` 属
    /// `enter_score_screen` 段，GOM 在先），投影沿用无屏哨兵。
    pub fn hud_snapshot(&self) -> HudSnapshot {
        let phase = self.phase();
        let screen_enum = match phase {
            Phase::Glue => ingame::screen::MAIN_MENU,
            Phase::Loading => ingame::screen::LOADING,
            Phase::WaitWorld | Phase::Live | Phase::Ending => ingame::screen::NO_SCREEN,
            Phase::ScoreScreen => ingame::screen::SCORE_SCREEN,
            Phase::BackToGlue => ingame::screen::MAIN_MENU,
        };
        HudSnapshot {
            phase,
            screen_enum,
            paused: self.lifecycle.paused(),
            map_name: String::from_utf8_lossy(&self.metadata.container_name).into_owned(),
            w3i_version: self.metadata.w3i_version,
            terrain: self.terrain,
            player_count: self.players.len(),
            exited: self.exit_state.is_some(),
        }
    }

    /// 装载来源（刀②；-loadfile 与菜单 Play 两源可辨）。
    pub fn origin(&self) -> LoadOrigin {
        self.origin
    }

    /// Live 进入登记（None=未注入）。
    pub fn live_entry(&self) -> Option<crate::live_state::LiveEntryRecord> {
        self.live_entry
    }

    /// WaitWorld → Live：**观测门注入**（2026-11-14 会话窗，纯消费刀）。
    ///
    /// 契约单一源=[`crate::live_state`]：门求值（来源纪律——本机自观测/
    /// 模型自身拒绝〔E-0206 断点纪律+E-0104 环判据证伪〕+ 三引擎判据字段
    /// 〔objects_ready/in_game_mode/state_tag，canon=camstate〕）→
    /// [`Lifecycle::world_start`]（转移单一源，前置 WaitWorld 自带兜底）。
    /// 成功后簿记：相位史/转换记录追加 Live + [`live_entry`] 留存
    /// （来源与时戳可审计）。
    ///
    /// **这不是运行期声明**：Live 置入=「外部观测记录被接受」，会话内没有
    /// 世界推进内容（tick/单位/规则 Unsupported 在册）；采样路径
    /// （[`GameSession::absorb_sample`]）**不会**自动推进 Live——模型
    /// 不得自推断（glue::ingame 边界 1）。
    pub fn advance_to_live(
        &mut self,
        obs: crate::live_state::LiveObservation,
    ) -> Result<crate::live_state::LiveEntryRecord, crate::live_state::LiveEntryError> {
        let rec = crate::live_state::enter_live(&mut self.lifecycle, obs)?;
        self.phase_history.push(Phase::Live);
        self.transitions.push(Transition::Phase(Phase::Live));
        self.live_entry = Some(rec);
        Ok(rec)
    }

    /// 输入面：提交一条会话命令。
    ///
    /// 已支持三面：
    /// - [`SessionCommand::ExitToMenu`]：离场链（GOM 触发 → 结算屏 → 回主菜单，
    ///   E-0177/E-0126）；
    /// - [`SessionCommand::Pause`]/[`SessionCommand::Unpause`]（刀①，挂点=仲裁
    ///   结论 2026-11-13：`game_session.submit`）：透传 [`Lifecycle::pause`]/
    ///   [`Lifecycle::resume`]（acab12f 刀B 在库），发射记录单一源=`PAUSE_EMIT`/
    ///   `RESUME_EMIT`（canon=camstate 刀3 常量）。**暂停冻结静态锚**（E-0213
    ///   面四：平移门链 [`crate::camstate::pan_gates`]——在局门→`[gs+0x20]==0`
    ///   未暂停门→使能门，任一断即冻结）只作对应注记；headless 模型只录命令对
    ///   发射与旗镜像（judge 口径 `+0x25c`/`+0x260`），**运行期逐帧冻结不下
    ///   断言**（未决沿留）。
    ///
    /// 其余全集显式 Unsupported。
    pub fn submit(&mut self, cmd: SessionCommand) -> CommandResult {
        match cmd {
            SessionCommand::ExitToMenu => self.exit_to_menu(),
            SessionCommand::Pause => match self.lifecycle.pause() {
                Ok(emit) => CommandResult::Emitted(emit),
                Err(v) => CommandResult::Rejected(v.reason()),
            },
            SessionCommand::Unpause => match self.lifecycle.resume() {
                Ok(emit) => CommandResult::Emitted(emit),
                Err(v) => CommandResult::Rejected(v.reason()),
            },
            SessionCommand::Other(what) => CommandResult::Unsupported(what),
        }
    }

    /// 刀①：采样路径透传（时序步=glue::ingame 双轨口径）。
    ///
    /// 显式发射（`submit(Pause/Unpause)`）与采样观测（`absorb`）是两条驱动
    /// 路径：发射已翻旗后，同向采样不再派生翻转步（无翻转可观测）；未发射时
    /// 对局相位内的旗翻转采样派生 [`Step::PauseObserved`]/
    /// [`Step::ResumeObserved`]（judge 口径，非对局相位不判）。
    pub fn absorb_sample(&mut self, s: &Sample) -> Vec<Step> {
        self.lifecycle.absorb(s)
    }

    fn exit_to_menu(&mut self) -> CommandResult {
        if self.exit_state.is_some() {
            return CommandResult::Rejected("已退出（离场链每会话一次）");
        }
        let mut added = Vec::new();
        // 离场三段（glue::ingame 显式 API；E-0177 GOM → SetScreen(0xc) → E-0126 收尾）。
        let steps: [fn(&mut Lifecycle) -> Result<(), ingame::Violation>; 3] = [
            Lifecycle::end_game,
            Lifecycle::enter_score_screen,
            Lifecycle::return_to_menu,
        ];
        for op in steps {
            match op(&mut self.lifecycle) {
                Ok(()) => {
                    self.phase_history.push(self.lifecycle.phase());
                    self.transitions
                        .push(Transition::Phase(self.lifecycle.phase()));
                    added.push(self.lifecycle.phase());
                }
                Err(v) => {
                    return CommandResult::Rejected(v.reason());
                }
            }
        }
        self.exit_state = Some(ExitState::BackToGlue);
        CommandResult::Exited(added)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_registry_is_explicit() {
        let items = pending_items();
        assert!(items.len() >= 8, "未决面清单不得为空壳");
        // 战斗规则与 war3map.j VM 必须在册（任务边界硬门）。
        assert!(items.iter().any(|i| i.what.contains("战斗规则")));
        assert!(items
            .iter()
            .any(|i| i.what.contains("war3map.j") && i.kind == PendingKind::Unsupported));
        // 世界推进=Pending（非 Unsupported：证据在库，headless 不可执行）。
        assert!(items
            .iter()
            .any(|i| i.what.contains("世界推进") && i.kind == PendingKind::Pending));
    }

    #[test]
    fn default_policy_and_constants() {
        assert_eq!(
            LoadPolicy::default().base_files,
            &["war3map.w3i", "war3map.j", "war3map.w3e"]
        );
        assert!(DEFAULT_BASE_FILES.contains(&"war3map.w3i"));
        // 政策名必须在探查表域内。
        for n in DEFAULT_BASE_FILES {
            assert!(mapload::PROBE_NAMES.contains(n), "{n} 不在 PROBE_NAMES");
        }
    }

    #[test]
    fn error_reasons_are_traceable() {
        let e = SessionError::MissingFile("war3map.j");
        assert!(e.reason().contains("war3map.j"));
        let e = SessionError::Format("war3map.w3e", MapFmtError::W3eVersionOutside { got: 12 });
        assert!(e.reason().contains("war3map.w3e"));
        let e = SessionError::MapNotFound(PathBuf::from("X:\\missing.w3m"));
        assert!(e.reason().contains("missing.w3m"));
    }
}

// ===== 录像记录接点（刀C；E-0214 事实③ 记录链 × E-0219 外层格式——只加调用面） =====
//
// 引擎链：FUN_6f3098d0 命令字节 0x1b ∧ 记录态 → FUN_6f2f3000("TempReplay.w3g",
// 魔数, 0x1b, 0x17ab|旗标) 开录 → 块追加（0x1e/0x1f 帧+泵批次链）→ 头落盘 →
// 落位 Replay\LastReplay.w3g（FUN_6f3122c0，挂于 CNetData 末段 FUN_6f311f50(0)）。
// 编排本体在 [`crate::replay::Recorder`]；本接点只透传调用面，不动既有结构。

impl GameSession {
    /// 录像记录：开录（步骤①②③）。触发门=命令字节 0x1b（玩家离开族，
    /// FUN_6f3098d0；不中即不开录）。`replay_dir`=None 纯内存；Some 则
    /// TempReplay.w3g/Replay\LastReplay.w3g 落盘于该目录（测试用临时目录）。
    pub fn start_replay_record(
        &mut self,
        trigger_command: u8,
        magic: u32,
        build_flag: bool,
        replay_dir: Option<PathBuf>,
    ) -> Result<(), crate::replay::RecordError> {
        let mut recorder = crate::replay::Recorder::new();
        recorder.begin(replay_dir.as_deref(), trigger_command, magic, build_flag)?;
        self.recorder = Some(recorder);
        Ok(())
    }

    /// 录像记录：提交一条命令批次记录（0x1e/0x1f 泵驱动帧；载荷=批次链
    /// [发送者键][命令流长][命令流]，E-0219 定谳②）。命令流字节作为输入，
    /// 命令域解析归 netcmd/E-0210 面，不在此消费。未开录=状态门错误。
    pub fn record_command_batch(
        &mut self,
        subcode: u8,
        sender_key: u8,
        commands: &[u8],
    ) -> Result<(), crate::replay::RecordError> {
        self.recorder
            .as_mut()
            .ok_or(crate::replay::RecordError::State(
                crate::replay::RecorderState::Idle,
            ))?
            .push_command_batch(
                subcode,
                &[crate::replay::BatchInput {
                    sender_key,
                    commands,
                }],
            )
    }

    /// 录像记录：结束落盘（步骤④⑤：头落盘→分片冲刷占位→LastReplay 落位
    /// +复位）。引擎挂于 CNetData 会话末段；产品面显式收口（不自动挂
    /// submit(ExitToMenu)）。产物经严格读侧自检（round-trip 面）。
    pub fn finish_replay_record(
        &mut self,
    ) -> Result<crate::replay::RecordOutcome, crate::replay::RecordError> {
        self.recorder
            .as_mut()
            .ok_or(crate::replay::RecordError::State(
                crate::replay::RecorderState::Idle,
            ))?
            .finish()
    }

    /// 录像记录器引用（状态/五步序留痕检查面）。
    pub fn replay_recorder(&self) -> Option<&crate::replay::Recorder> {
        self.recorder.as_ref()
    }
}
