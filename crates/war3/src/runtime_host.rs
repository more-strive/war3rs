//! 运行宿主（`runtime_host`）：自产运行入口的结构级宿主模块——**菜单 Play
//! 边沿 → 地图装载 → GameSession 会话持有 → HUD DrawList 呈现 → 退出返回**，
//! 并持有**正式世界域**（`world_runtime::WorldRuntime`+`tick_runtime::
//! TickRuntime`，运行时装配班）与旧 `WorldRuntime`/`TickConsumer` 世界接缝
//! 预留面并存（**不实现世界模拟**）。
//!
//! # 晋升与落位（2026-11-14 运行宿主班；接线=同日运行时装配班）
//!
//! - 本文件=宿主**唯一源**：自 `tests/game_host/game_host.rs`（d27a5aed 宿主
//!   装配班产物，彼班验收面全量保留）晋升入 `src/`。
//! - **lib.rs 已接线（2026-11-14 运行时装配班，按
//!   `.zcode/plans/plan-runtimehost-20261114.md` §接线请求 1 执行）**：
//!   `#[cfg(feature = "render")] pub mod runtime_host;` + 本文件 `use war3::`
//!   前缀机械改写 `crate::`；适配层 `tests/game_host/game_host.rs` 改一行
//!   `pub use war3::runtime_host::*;`（接线请求 2a），既有
//!   `game_host_chain` 套件零语义改动。
//! - `render` 在默认 feature 集（`default=["render"]`），默认构建即编。
//! - 模块零第三方依赖、零 `unsafe`，行为面全部消费既有库 API。
//!
//! # 性质与边界（先读）
//!
//! - **结构级集成，不宣称真实对局**：会话自主推进上限=`Phase::WaitWorld`
//!   （glue::ingame 口径）。本宿主**没有 Live 注入面**——不调用
//!   `GameSession::advance_to_live`，不构造 `LiveObservation`，不编造世界
//!   状态（世界推进/单位/战斗规则一律在库外，Unsupported 在册）。
//! - **世界接缝=预留面**（见下节）：`WorldRuntime`/`TickConsumer` 只定接缝
//!   形状，本模块（与整个库）不随附任何实现；`world_tick` 恒不触碰会话
//!   相位机——**WaitWorld 不被 tick 伪装成 Live**。
//! - 尚不支持的实际分支（安装根路径源 Play / 战役 .w3n / HUD 绑定语料失败
//!   / GPU 适配器不可得 / 对局域内重复 Play）一律**结构化失败结果**透出，
//!   不假成功。
//! - Play 请求字段面（审计结论，单一源=`glue::cases` 第十三面）：本链只消费
//!   `map_path`（请求对象 `+0x14` 路径缓冲，来源 `FUN_6f29be90`——具体路径值
//!   由菜单选图态显式供给，E-0229 面2 ⑤）与 `flags` 位 0x200（装载门位，
//!   `PLAY_REQUEST_GATE_BIT`≡`SESSION_GATE_BIT` 编译期互证）；引擎 9 参中
//!   其余 7 参语义 UNPROVEN 不建模（`PLAY_REQUEST_FIELDS` 表在 cases，不复制）。
//!
//! # 证据链（纯消费，零新取证；查库面=E-0212/E-0209/E-0216/E-0229/E-0177/
//! # E-0121 六面+下列原档）
//!
//! - **E-0229 面2 ⑤/⑧**：Skirmish Play→启动体静态链（Play 请求形/门位/
//!   屏态门 `FUN_6f0be360(1)`——宿主级建模为「对局域内不接受新 Play」）；
//! - **E-0212**：装载序全链与失败面（分流/存在门/容器门/锚③弃装=无部分
//!   状态残留）；**E-0228** 事实⑤（分派地图支运行期坐实）；
//! - **E-0209/E-0193 增补**：HUD 帧族 39 类绑定 + ctor 直建四帧首帧发射集
//!   （`HudRuntime::bind/first_frame`）；**E-0183①** 裸名纹理解析域；
//! - **E-0213 面②**：暂停/恢复命令对（输入泵 `GameInputPump` → 会话
//!   `submit`）；**E-0094④** 键面激活链（press→release→click）；
//! - **E-0177/E-0126**：离场链（GOM→结算屏→回主菜单，`ExitToMenu` 三段）；
//! - **E-0008/E-0121②**：菜单装载边沿（主菜单 DelayedWrite{2,1} 载入流
//!   自管）——**接线面**（接线请求见
//!   `.zcode/plans/plan-runtimehost-20261114.md`：menu_preview `pump_batch`
//!   LOADING 边沿→`menu_loading_edge`）；
//! - **E-0005**：缺省分辨率 800×600；**E-0216/E-0135**：walk_screen→DrawList
//!   与离屏 `FramePipeline` 参照渲染（机械像素验证口径）；
//! - **E-0130**：MPQ 覆盖序（HUD 资产域四档，链首中生效）；
//! - **E-0231**：正式世界域全链（运行时装配班接线，纯消费）——事实A 十三段
//!   世界启动编排（`worldstart`）/事实C 帧驱动时间戳链（显式输入，来源体
//!   FUN_6f14cd40 未证）/事实D 时钟泵 FUN_6f30ff00（`worldclock`）/事实F
//!   CNetSession 九转移站（`netsession`·`session_runtime`）/GameTick 消费链
//!   （`tick_runtime` 刀4）/消费方登记（`world_events`）；台账沿留「世界推进
//!   本体」仍为 Pending——正式世界域**不含**世界模拟/单位/战斗行为。
//! - **E-0231 台账沿留**：世界推进本体=「新取证面 GameTick 消费方」未开——
//!   旧世界接缝据此定级为预留面（零原版语义承载，见下节）。
//!
//! # 宿主状态与资源生命周期契约
//!
//! - **相位**：`Menu ↔ InGame`。`Menu`=glue 菜单域在位（宿主不持会话/HUD/
//!   纹理）；`InGame`=会话+HUD 在持（覆盖会话 Loading..BackToGlue 全程，
//!   退出完成后仍持至 `resume_menu`——期间 HUD 帧仍可产〔库内已知口径：
//!   BackToGlue 后 ctor 四帧照发〕）。
//! - **HUD 生命周期=会话绑定**：`begin_play` 成功→bind；`resume_menu`→HUD
//!   运行时+纹理缓存整体释放（对局域呈现域退场，E-0177 `SetScreen(2)` 收尾
//!   段的宿主级镜像；库内无「会话结束→卸载 HUD」面，由宿主自管）。
//! - **纹理缓存失效边界=表恒等**：HUD 帧纹理表与缓存键序恒等→复用；表变
//!   或缓存空（新会话首帧/释放后重建）→全量重建+`epoch+1`。**菜单资产域与
//!   HUD 资产域分立**：menu_preview 侧 `tex_cache` 按屏槽 0..24 持菜单屏
//!   载荷，本缓存只持 HUD 表——两域零共享；接线侧若启用 GpuUiRenderer
//!   跨帧 bind 缓存，跨域换表须 `set_texture_epoch`（menu_preview 现未启用
//!   该缓存，无既有义务——接线请求注记）。
//! - **世界域（正式+接缝双面）**：正式世界域（`world_runtime::WorldRuntime`
//!   +`tick_runtime::TickRuntime`）与旧接缝（`WorldRuntime`/`TickConsumer`
//!   Box）都在持；随 `resume_menu` 与会话/HUD/纹理整体释放（对局域资源域）；
//!   tick/帧计数跨会话单调保留（审计面，同 epoch 口径）。
//! - **GPU**：惰性 WARP（`force_fallback_adapter`，软件适配器确定性口径=
//!   game_hud_render_e0209 先例）；呈现路径=离屏 `FramePipeline`
//!   （`render_list_to_rgba8`，机械像素验证：调用方持读回字节做逐位恒等/
//!   sha256/覆盖数断言）。
//!
//! # 正式世界域（运行时装配班 2026-11-14：本仓正式模型的宿主驱动面）
//!
//! 任务链：**GameSession → [`GameHost::world_start`]（=
//! `world_runtime::WorldRuntime::world_start`，显式输入=旗标/隐藏实参/host 钩）
//! → SessionRuntime 九站（经 [`GameHost::world_runtime_mut`] 显式驱动：
//! NONE/JOINED/FAKED/STATE_3/PLAYING/PAUSING/PAUSED/存档暂停/复位——E-0231
//! 事实F）→ `worldclock::advance`（经 [`crate::world_runtime::WorldRuntime::
//! drive_tick`] 别名桥单一源= [`crate::tick_runtime::TickRuntime::drive`]
//! 单一泵，**时间戳显式输入，禁墙钟**）→ HUD 刷新（[`GameHost::hud_frame`]
//! =HudRuntime 真接口——`hud.update(session)`+`first_frame`+纹理缓存维护，
//! **非空回调冒充**；`WorldTickHost::hud_refresh` 通知钩与刷新本体分离）
//! → [`GameHost::world_tick_frame`] 记账**。
//!
//! - **Live 纪律（同接缝面，不可绕过）**：`world_tick_frame` 恒不触碰会话
//!   相位机；[`WorldTickFrame::session_phase`] 逐帧落档=机械审计锚（Live
//!   观测注入前恒 WaitWorld——模型态 `WorldPhase::Playing` 与 glue
//!   `Phase::Live` 分属两域，永不由宿主映射）。
//! - **速度分子/分母显式给值**（E-0231 未决⑨：[env+0x22b4]/[env+0x22b8]
//!   写方未证）：门开且未暂停时分母零=原版 #DE 位形，[
//!   `WorldFrameBlocked::SpeedDenominatorZero`] 结构化拒绝（对齐
//!   `world_runtime::AdvanceBlocked`），不补写不吞错。
//! - **Pending/Unsupported 显式**：世界模拟本体/JASS tick 执行=Pending、
//!   单位移动/寻路/战斗伤害/AI=Unsupported（登记单一源=[
//!   `crate::world_events`]——Pending 项无可执行钩，防空钩伪装消费）。
//! - 与旧接缝面**并存不互通**：`attach_world`/`world_tick`（无参）仍驱动
//!   `Box<dyn WorldRuntime>` 伪实现面（既有套件验收锚），正式域计数
//!   （`world_frames`）与接缝计数（`world_ticks`）分立。
//!
//! # 世界接缝（预留面：不实现世界模拟）
//!
//! - **证据状态**：原版世界推进本体（GameTick 消费方）为**未开取证面**
//!   （E-0231 台账沿留）；本节 trait/类型**零原版语义承载**——形状只为
//!   宿主侧结构级接缝，待世界模拟班按新证据定形；实现方由库外（后续班/
//!   集成侧）提供，本模块不随附任何实现（测试中的伪实现仅验证接缝行为）。
//! - **Live 纪律（不可绕过）**：live_state 来源纪律=HeadlessSelf 一票否决
//!   （E-0206 断点纪律+E-0104 环判据证伪直消费）——自建世界模型属模型
//!   自观测，**永不能成为合法 Live 观测来源**；宿主无 `advance_to_live`
//!   调用路径，`world_tick` 恒不触碰会话相位机（不调 submit、不写相位），
//!   会话相位在真实 Live 观测注入前恒 WaitWorld。`TickRecord::phase` 逐
//!   tick 落档=「WaitWorld 不被伪装成 Live」的机械审计面。
//!
//! # 拆分评估（PROJECT.md 行数规范）
//!
//! 本文件>500 行：单一宿主生命周期职责内聚（相位+资源域+正式世界域+接缝），
//! 档头契约文档占比大；后续若需拆分，按 事件域（HostEvent）/GPU 域
//! （present 面）/世界域（正式域+接缝）拆子模块（非本班阻塞）。

use std::num::NonZeroUsize;
use std::path::PathBuf;

use crate::assetflow::decode_blp_bytes;
use crate::game_hud::{FirstFrameStats, HudAssetContext, HudRuntime};
use crate::game_input::{CommandRecord, GameInputPump, InputEvent};
use crate::game_session::{
    CommandResult, GameSession, HudSnapshot, LoadPolicy, LoadSession, LoadStage, PlayRequest,
    SessionCommand, StartOutcome, PLAY_REQUEST_GATE_BIT,
};
use crate::glue::ingame::Phase;
use crate::mapload::loadchain_flow::Branch;
use crate::render::frameui::DrawList;
use crate::render::pollster;
use crate::render::wgpu;
use crate::render::{rgba8_payload, upload_rgba8_mips, FramePipeline};

/// 缺省分辨率（E-0005 800×600；与 HudAssetContext 缺省同源）。
pub const HOST_DEFAULT_RESOLUTION: (u32, u32) = (800, 600);

/// 宿主应用级相位（菜单域/对局域二态；对局域内含会话全部相位段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostPhase {
    /// 菜单域在位：glue 屏持有方=菜单程序（menu_preview 接线后为彼 `Preview`）；
    /// 本宿主不持会话/HUD/纹理。
    Menu,
    /// 对局域在位：会话+HUD 在持（Loading..BackToGlue 全程）。
    InGame,
}

/// 宿主结构化事件（机械验证面：序=发生序，可整体断言）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostEvent {
    /// 菜单装载边沿被消费（E-0121② 载入流边沿 × E-0229⑤ 档内路径支）。
    MenuLoadingEdge { map: String, gate_bit: bool },
    /// 会话建立（装载链 Started；宿主开始持有）。
    SessionStarted {
        map_name: String,
        players: usize,
        phase: Phase,
    },
    /// HUD 绑定成功（E-0209 39 名域）。
    HudBound {
        frames: usize,
        arena_frames: usize,
        fdf_missing: usize,
    },
    /// HUD 绑定失败（语料级：Game.dll/编译器不可用）——宿主弃会话回 Menu。
    HudBindFailed { error: String },
    /// 装载失败（E-0212 失败面透传；无部分状态残留=锚③）。
    LoadFailed { stage: LoadStage, reason: String },
    /// 引擎有支、本库未支持（显式未实现，非错误）。
    LoadUnsupported { what: String },
    /// 分流非地图支（Replay/Idle：分流本身是引擎正确行为）。
    LoadBranchRejected { branch: Branch },
    /// 宿主级 Play 拒绝（屏态门 `FUN_6f0be360(1)` 宿主级建模：非菜单相位
    /// 不接受新 Play；或退出未 resume）。
    PlayRejected { reason: &'static str },
    /// 一帧 HUD DrawList 产出（epoch=当次纹理代表数）。
    HudFrame {
        quads: usize,
        textures: usize,
        epoch: u64,
    },
    /// 纹理降级（缺档/解码失败→1×1 透明占位保持下标对位；menu_preview
    /// 菜单屏同先例工程选择，结构化登记不静默）。
    TextureDegraded { path: String, reason: String },
    /// 一次离屏呈现完成（机械像素证据由调用方持读回字节计算）。
    Presented {
        run: u64,
        quads: usize,
        textures: usize,
        coverage: usize,
    },
    /// 呈现阻塞（结构化，不假成功）。
    PresentBlocked { reason: String },
    /// 退出链完成（`ExitToMenu` 三段新增相位）。
    ExitCompleted { phases: Vec<Phase> },
    /// 退出收尾：HUD/纹理/会话（含世界域）整体释放，回 Menu。
    MenuResumed {
        released_textures: usize,
        epoch_released: u64,
        sessions_total: u32,
    },
    /// 一次世界 tick 完成（预留接缝；结果=实现方自述，宿主只记账不解释）。
    WorldTick { tick: u64, outcome: TickOutcome },
    /// 世界 tick 被拒（预留接缝空置/相位门/会话已终结——结构化不假成功）。
    WorldBlocked { reason: &'static str },
}

/// 一次离屏呈现的标量证明（像素字节由返回值另持，供逐位/sha256 断言）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PresentProof {
    /// 呈现序号（宿主生命周期内单调递增）。
    pub run: u64,
    /// 当次纹理代表数（缓存重建代）。
    pub epoch: u64,
    /// DrawList quad 数。
    pub quads: usize,
    /// 纹理数。
    pub textures: usize,
    /// alpha>0 像素数（非空覆盖结构面）。
    pub coverage: usize,
}

/// 呈现阻塞（结构化失败）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostPresentError {
    /// 菜单相位无可呈现内容（宿主不持 HUD）。
    NoSession,
    /// WARP 软件适配器不可得（确定性口径；不回退硬适配器）。
    AdapterUnavailable(String),
    /// 渲染执行失败。
    RenderFailed(String),
}

/// 装载/接入结果（四态透传 + 宿主级拒绝；全部结构化）。
#[derive(Debug, Clone, PartialEq)]
pub enum HostStartResult {
    /// 成功入对局域（会话+HUD 在持；相位=装载链尾相位 WaitWorld）。
    Started {
        map_name: String,
        players: usize,
        phase: Phase,
    },
    /// 装载失败（E-0212 失败面；宿主留 Menu，无残留）。
    Failed {
        stage: LoadStage,
        reason: String,
        transitions: usize,
    },
    /// 引擎支未支持（安装根路径源 Play / 战役 .w3n 等）。
    Unsupported { what: String },
    /// 分流非地图支（Replay/Idle）。
    BranchRejected { branch: Branch },
    /// HUD 绑定失败（语料级；宿主弃会话留 Menu）。
    HudBindFailed { error: String },
    /// 宿主级拒绝（屏态门/退出未 resume）。
    Rejected { reason: &'static str },
}

/// 退出收尾报告（释放面机械验证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResumeMenuReport {
    /// 释放的 HUD 纹理条目数。
    pub released_textures: usize,
    /// 释放时代数（epoch 单调不重置）。
    pub epoch_released: u64,
    /// 累计会话数。
    pub sessions_total: u32,
    /// 世界域（正式域 WorldRuntime+TickRuntime，或接缝面 Box）是否随本收尾
    /// 释放（两域皆未接入=false）。
    pub world_released: bool,
}

/// HUD 纹理缓存条目（CPU 载荷；GPU 上传归呈现时逐次执行——释放语义由此
/// 平凡可验：缓存清空=释放）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HudTextureEntry {
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub payload: Vec<u8>,
}

// ── 世界接缝（预留面：不实现世界模拟；证据状态与 Live 纪律见模块头） ─────

/// 世界运行时接缝（预留面）：一 tick=一次对会话快照只读投影的推进调用。
///
/// 本 trait 零原版语义承载（GameTick 消费方取证面未开）；实现方由库外
/// 提供，本模块不随附任何实现。
pub trait WorldRuntime {
    /// 推进一 tick。返回值=实现方自述结果（宿主原样记账转发，不校验不
    /// 解释——结构级信任面；`Advanced` 非世界正确性断言）。
    fn tick(&mut self, snapshot: &HudSnapshot) -> TickOutcome;
}

/// tick 消费方接缝（预留面）：世界 tick 的下游记录者（审计/回放/统计面；
/// 实现方库外提供）。
pub trait TickConsumer {
    /// 消费一条 tick 记账（序=宿主 tick 序；只读）。
    fn consume(&mut self, record: &TickRecord);
}

/// 一次世界 tick 的结果（实现方自述；宿主只记账）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TickOutcome {
    /// 实现方声明本 tick 已推进（非世界正确性断言）。
    Advanced,
    /// 实现方声明本 tick 无推进（未就绪/等待输入等）。
    Idle,
    /// 实现方结构化拒绝（世界模型内部阻塞）。
    Blocked(String),
}

/// tick 记账行（机械审计面：`phase`=tick 时会话相位——预留接缝纪律下恒
/// WaitWorld，可逐条断言）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickRecord {
    /// tick 序（宿主生命周期内 1 起单调，跨会话不重置=审计面）。
    pub tick: u64,
    /// tick 时会话相位（只读投影；Live 纪律断言锚）。
    pub phase: Phase,
    /// 实现方自述结果。
    pub outcome: TickOutcome,
}

/// 世界 tick 结构化拒绝。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldTickError {
    /// 菜单相位无世界域（宿主不持会话）。
    NotInGame,
    /// 未接入世界运行时（接缝空置）。
    NoWorld,
    /// 退出链已完成，世界随会话终结（待 `resume_menu` 释放）。
    SessionExited,
}

// ── 正式世界域（运行时装配班 2026-11-14；纪律见模块头同名节） ────────────

/// 一次正式世界帧的报告（一次显式时间戳驱动的世界域链产物）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldTickFrame {
    /// 世界帧序（宿主生命周期内 1 起单调，跨会话不重置=审计面）。
    pub frame: u64,
    /// 本帧时间戳（显式输入；本链无墙钟读取）。
    pub ts_ms: i32,
    /// 世界相位投影（`world_runtime` 模型面；WaitWorld=编排未过终门）。
    pub world_phase: crate::world_runtime::WorldPhase,
    /// 会话相位（glue 相位机只读投影——机械审计锚：Live 观测注入前恒
    /// WaitWorld，模型态永不映射为 `Phase::Live`）。
    pub session_phase: Phase,
    /// tick 消费链报告（走时门/事件成因/补给步；journal 在
    /// [`GameHost::tick_runtime`] 侧跨帧累积）。
    pub drive: crate::tick_runtime::DriveReport,
    /// HUD 刷新是否实跑（经 [`GameHost::hud_frame`]=HudRuntime 真接口）。
    pub hud_refreshed: bool,
    /// 刷新帧 quad 数（未刷新=0）。
    pub hud_quads: usize,
}

/// 正式世界帧结构化拒绝。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldFrameBlocked {
    /// 菜单相位无世界域（宿主不持会话）。
    NotInGame,
    /// 退出链已完成，世界随会话终结（待 `resume_menu` 释放）。
    SessionExited,
    /// 正式世界域未接入（`attach_world_runtime` 空置）。
    NoWorldRuntime,
    /// 速度分母 [env+0x22b8]==0 位形（E-0231 未决⑨ 写方未证；对齐
    /// `world_runtime::AdvanceBlocked`——原版 `DIV` 无零保护，模型层拒绝，
    /// 状态零变更）。
    SpeedDenominatorZero,
}

/// 世界启动编排结构化拒绝（宿主门+编排短路点透传）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldStartError {
    /// 菜单相位无世界域（宿主不持会话）。
    NotInGame,
    /// 正式世界域未接入。
    NoWorldRuntime,
    /// 编排短路（E-0231 事实A 六短路点；已执行段状态写保留在 game 域）。
    Failed(crate::worldstart::WorldStartFailure),
}

/// GPU 域（惰性建立；FramePipeline 无生命周期参数可整体持有）。
struct GpuDomain {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: FramePipeline,
}

/// 运行宿主：会话持有 + HUD 绘制 + 退出清理 + 世界接缝（用法序见模块头契约）。
pub struct GameHost {
    install_root: PathBuf,
    width: u32,
    height: u32,
    phase: HostPhase,
    session: Option<GameSession>,
    hud: Option<HudRuntime>,
    hud_list: Option<DrawList>,
    cache: Vec<HudTextureEntry>,
    epoch: u64,
    rebuilds: u32,
    sessions_total: u32,
    session_exited: bool,
    input: GameInputPump,
    gpu: Option<GpuDomain>,
    events: Vec<HostEvent>,
    present_runs: u64,
    world: Option<Box<dyn WorldRuntime>>,
    tick_consumer: Option<Box<dyn TickConsumer>>,
    world_ticks: u64,
    /// 正式世界域（运行时装配班）：三模型正式持有体（直接持有正式
    /// `world_runtime::WorldRuntime`——非 trait 接缝）；随 `resume_menu`
    /// 整体释放。
    world_rt: Option<crate::world_runtime::WorldRuntime>,
    /// 正式 tick 消费链（与 `world_rt` 同一 attach 建立/同一收尾释放；
    /// journal 跨帧累积）。
    ticks_rt: Option<crate::tick_runtime::TickRuntime>,
    /// 正式世界帧计数（宿主生命周期单调，跨会话不重置=审计面）。
    world_frames: u64,
}

impl GameHost {
    /// 新建宿主（缺省分辨率 800×600，E-0005；皮肤门关——原版首帧种族节
    /// 选择写方未证，不设=E-0183① 显式输入口径）。
    pub fn new(install_root: impl Into<PathBuf>) -> Self {
        Self::with_resolution(
            install_root,
            HOST_DEFAULT_RESOLUTION.0,
            HOST_DEFAULT_RESOLUTION.1,
        )
    }

    /// 显式分辨率版。
    pub fn with_resolution(install_root: impl Into<PathBuf>, width: u32, height: u32) -> Self {
        GameHost {
            install_root: install_root.into(),
            width,
            height,
            phase: HostPhase::Menu,
            session: None,
            hud: None,
            hud_list: None,
            cache: Vec::new(),
            epoch: 0,
            rebuilds: 0,
            sessions_total: 0,
            session_exited: false,
            input: GameInputPump::new(),
            gpu: None,
            events: Vec::new(),
            present_runs: 0,
            world: None,
            tick_consumer: None,
            world_ticks: 0,
            world_rt: None,
            ticks_rt: None,
            world_frames: 0,
        }
    }

    // ── 查询面 ─────────────────────────

    pub fn phase(&self) -> HostPhase {
        self.phase
    }

    /// 会话引用（Menu 相位=None）。
    pub fn session(&self) -> Option<&GameSession> {
        self.session.as_ref()
    }

    /// 最近 HUD 快照便捷面。
    pub fn snapshot(&self) -> Option<HudSnapshot> {
        self.session.as_ref().map(GameSession::hud_snapshot)
    }

    /// 事件全录（序=发生序）。
    pub fn events(&self) -> &[HostEvent] {
        &self.events
    }

    /// 纹理代表数（跨帧 bind 缓存消费方接线面：跨域换表须换 epoch）。
    pub fn texture_epoch(&self) -> u64 {
        self.epoch
    }

    /// 当前纹理缓存条目（HUD 域专用；菜单域载荷在菜单程序侧）。
    pub fn texture_entries(&self) -> &[HudTextureEntry] {
        &self.cache
    }

    /// 缓存重建计数（新会话绑定/表变更各计一次）。
    pub fn texture_rebuilds(&self) -> u32 {
        self.rebuilds
    }

    /// 累计会话数。
    pub fn sessions_total(&self) -> u32 {
        self.sessions_total
    }

    /// 最近一帧 HUD DrawList（`hud_frame` 存档；直绘消费方对拍用）。
    pub fn last_draw_list(&self) -> Option<&DrawList> {
        self.hud_list.as_ref()
    }

    /// 退出链是否已完成（待 resume）。
    pub fn session_exited(&self) -> bool {
        self.session_exited
    }

    /// 世界运行时是否在持（预留接缝）。
    pub fn world_attached(&self) -> bool {
        self.world.is_some()
    }

    /// 累计世界 tick 数（宿主生命周期单调，跨会话不重置=审计面）。
    pub fn world_ticks(&self) -> u64 {
        self.world_ticks
    }

    /// 正式世界运行时引用（`attach_world_runtime` 未接入=None）。
    pub fn world_runtime(&self) -> Option<&crate::world_runtime::WorldRuntime> {
        self.world_rt.as_ref()
    }

    /// 正式世界运行时可变引用——站体驱动面（SessionRuntime 九站/时钟域显式
    /// 给值：速度分子分母写方未证〔E-0231 未决⑨〕，调用方按证据显式置位）。
    pub fn world_runtime_mut(&mut self) -> Option<&mut crate::world_runtime::WorldRuntime> {
        self.world_rt.as_mut()
    }

    /// 正式 tick 消费链引用（journal 审计面；未接入=None）。
    pub fn tick_runtime(&self) -> Option<&crate::tick_runtime::TickRuntime> {
        self.ticks_rt.as_ref()
    }

    /// 正式 tick 消费链可变引用（journal 清理/挂点登记面）。
    pub fn tick_runtime_mut(&mut self) -> Option<&mut crate::tick_runtime::TickRuntime> {
        self.ticks_rt.as_mut()
    }

    /// 累计正式世界帧数（宿主生命周期单调，跨会话不重置=审计面）。
    pub fn world_frames(&self) -> u64 {
        self.world_frames
    }

    // ── 装载边沿（菜单动作接缝） ─────────────────────────

    /// 菜单装载边沿（E-0121② 载入流自管边沿 × E-0229⑤ 档内路径支）：门位
    /// 置位、路径=菜单选图态显式供给。接线后由 menu_preview `pump_batch` 的
    /// `DelayedWrite{screen:2, value:1}` 边沿调用（接线请求在案）。
    pub fn menu_loading_edge(
        &mut self,
        map_path: impl Into<PathBuf>,
        policy: LoadPolicy,
    ) -> HostStartResult {
        let map_path = map_path.into();
        self.events.push(HostEvent::MenuLoadingEdge {
            map: map_path.to_string_lossy().into_owned(),
            gate_bit: true,
        });
        self.begin_play(
            PlayRequest {
                map_path,
                flags: PLAY_REQUEST_GATE_BIT,
            },
            policy,
        )
    }

    /// Play 通用入口（可构造门位清位=安装根路径源支→库内既有结构化
    /// Unsupported，透传不假成功）。
    pub fn begin_play(&mut self, req: PlayRequest, policy: LoadPolicy) -> HostStartResult {
        // 屏态门宿主级建模（E-0229 ⑧ Play 处理器门 FUN_6f0be360(1)——屏态
        // 门在库不建模，宿主以相位承载：非菜单相位不接受新 Play）。
        if self.phase != HostPhase::Menu {
            self.events.push(HostEvent::PlayRejected {
                reason: "对局域在位不接受新 Play（屏态门 FUN_6f0be360(1) 宿主级建模）",
            });
            return HostStartResult::Rejected {
                reason: "对局域在位不接受新 Play（屏态门 FUN_6f0be360(1) 宿主级建模）",
            };
        }
        match LoadSession::from_play_request(req, policy).run() {
            StartOutcome::Started(session) => {
                let map_name = session.hud_snapshot().map_name;
                let players = session.hud_snapshot().player_count;
                let phase = session.phase();
                // HUD 绑定（安装资源域分立供给，E-0209 输入接口契约）。
                let ctx = HudAssetContext::new(&self.install_root)
                    .with_resolution(self.width, self.height);
                match HudRuntime::bind(&session, ctx) {
                    Ok(hud) => {
                        let report = hud.report();
                        self.events.push(HostEvent::SessionStarted {
                            map_name: map_name.clone(),
                            players,
                            phase,
                        });
                        self.events.push(HostEvent::HudBound {
                            frames: report.frames_bound,
                            arena_frames: report.arena_frames,
                            fdf_missing: report.fdf_missing.len(),
                        });
                        self.session = Some(session);
                        self.hud = Some(hud);
                        self.sessions_total += 1;
                        self.phase = HostPhase::InGame;
                        HostStartResult::Started {
                            map_name,
                            players,
                            phase,
                        }
                    }
                    Err(e) => {
                        // 语料级失败：结构化弃会话（锚③无部分残留的宿主级
                        // 镜像——无会话无 HUD 无缓存增量）。
                        self.events.push(HostEvent::HudBindFailed {
                            error: e.to_string(),
                        });
                        HostStartResult::HudBindFailed {
                            error: e.to_string(),
                        }
                    }
                }
            }
            StartOutcome::Failed(f) => {
                let reason = f.error.reason();
                self.events.push(HostEvent::LoadFailed {
                    stage: f.stage,
                    reason: reason.clone(),
                });
                HostStartResult::Failed {
                    stage: f.stage,
                    reason,
                    transitions: f.transitions.len(),
                }
            }
            StartOutcome::Unsupported { what } => {
                self.events.push(HostEvent::LoadUnsupported {
                    what: what.to_string(),
                });
                HostStartResult::Unsupported {
                    what: what.to_string(),
                }
            }
            StartOutcome::BranchRejected { branch } => {
                self.events.push(HostEvent::LoadBranchRejected { branch });
                HostStartResult::BranchRejected { branch }
            }
        }
    }

    // ── HUD 绘制面 ─────────────────────────

    /// 产一帧 HUD：快照更新→first_frame→纹理缓存维护（表恒等失效）。
    /// Menu 相位=None；InGame 相位恒 Some（库内已知口径：退出后 ctor 四帧
    /// 照发——动态面承载在发射集成员表+显示位）。
    pub fn hud_frame(&mut self) -> Option<(DrawList, FirstFrameStats)> {
        if self.phase != HostPhase::InGame {
            return None;
        }
        let (list, stats) = {
            let session = self
                .session
                .as_ref()
                .expect("InGame 相位 session 恒在（begin_play 契约）");
            let hud = self
                .hud
                .as_mut()
                .expect("InGame 相位 hud 恒在（begin_play 契约）");
            hud.update(session);
            hud.first_frame()
        };
        self.refresh_texture_cache(&list);
        self.events.push(HostEvent::HudFrame {
            quads: list.quads.len(),
            textures: list.textures.len(),
            epoch: self.epoch,
        });
        self.hud_list = Some(list.clone());
        Some((list, stats))
    }

    /// 纹理缓存维护（表恒等→复用；表变/缓存空→全量重建+epoch+1）。
    fn refresh_texture_cache(&mut self, list: &DrawList) {
        let same = self.cache.len() == list.textures.len()
            && self
                .cache
                .iter()
                .zip(list.textures.iter())
                .all(|(e, p)| &e.path == p);
        if same {
            return;
        }
        let hud = self
            .hud
            .as_mut()
            .expect("InGame 相位 hud 恒在（begin_play 契约）");
        let mut entries = Vec::with_capacity(list.textures.len());
        for path in &list.textures {
            let entry = (|| -> Option<HudTextureEntry> {
                let raw = hud.read_texture_bytes(path).ok()?;
                let surface = decode_blp_bytes(&raw, 0).ok()?;
                let payload = rgba8_payload(&surface.pixels, 0).ok()?;
                Some(HudTextureEntry {
                    path: path.clone(),
                    width: surface.width,
                    height: surface.height,
                    payload,
                })
            })();
            match entry {
                Some(e) => entries.push(e),
                None => {
                    self.events.push(HostEvent::TextureDegraded {
                        path: path.clone(),
                        reason: "读档/解码/载荷失败".into(),
                    });
                    entries.push(HudTextureEntry {
                        path: path.clone(),
                        width: 1,
                        height: 1,
                        payload: vec![0, 0, 0, 0],
                    });
                }
            }
        }
        self.cache = entries;
        self.epoch += 1;
        self.rebuilds += 1;
    }

    // ── 输入/命令面 ─────────────────────────

    /// 会话命令直提（InGame 相位；Menu=None）。退出完成时置 `session_exited`
    /// 并留 `ExitCompleted` 事件。
    pub fn submit(&mut self, cmd: SessionCommand) -> Option<CommandResult> {
        if self.phase != HostPhase::InGame {
            return None;
        }
        let session = self
            .session
            .as_mut()
            .expect("InGame 相位 session 恒在（begin_play 契约）");
        let result = session.submit(cmd);
        if let CommandResult::Exited(phases) = &result {
            self.session_exited = true;
            self.events.push(HostEvent::ExitCompleted {
                phases: phases.clone(),
            });
        }
        Some(result)
    }

    /// 输入事件经泵进会话（E-0094④/E-0213 面②；InGame 相位专用——菜单键
    /// 属菜单域（glue::evtrt），宿主不代持）。返回该事件的命令记录。
    pub fn feed_input(&mut self, ev: InputEvent) -> Option<CommandRecord> {
        if self.phase != HostPhase::InGame {
            return None;
        }
        let session = self
            .session
            .as_mut()
            .expect("InGame 相位 session 恒在（begin_play 契约）");
        Some(self.input.feed(session, ev))
    }

    /// 输入泵记录（审计面）。
    pub fn input_records(&self) -> &[CommandRecord] {
        self.input.records()
    }

    // ── 世界接缝（预留面：不实现世界模拟） ─────────────────────────

    /// 接入世界运行时（后到覆盖=先前实例整体释放，结构级换装）。任意相位
    /// 可接入；tick 仅 InGame 执行；随 `resume_menu` 整体释放。
    pub fn attach_world(&mut self, runtime: Box<dyn WorldRuntime>) {
        self.world = Some(runtime);
    }

    /// 接入 tick 消费方（后到覆盖同上；随 `resume_menu` 整体释放）。
    pub fn attach_tick_consumer(&mut self, consumer: Box<dyn TickConsumer>) {
        self.tick_consumer = Some(consumer);
    }

    /// 世界 tick（预留接缝执行面，纪律见模块头「世界接缝」节）：推进一单位
    /// 世界模型步。**恒不触碰会话相位机**——不调 `advance_to_live`/`submit`、
    /// 不写相位；会话相位在真实 Live 观测注入前恒 WaitWorld，
    /// `TickRecord::phase` 逐 tick 落档供机械断言（**WaitWorld 不被 tick
    /// 伪装成 Live**）。
    pub fn world_tick(&mut self) -> Result<TickRecord, WorldTickError> {
        if self.phase != HostPhase::InGame {
            let reason = "菜单相位无世界域（宿主不持会话）";
            self.events.push(HostEvent::WorldBlocked { reason });
            return Err(WorldTickError::NotInGame);
        }
        if self.session_exited {
            let reason = "退出链已完成，世界随会话终结（待 resume_menu 释放）";
            self.events.push(HostEvent::WorldBlocked { reason });
            return Err(WorldTickError::SessionExited);
        }
        let Some(world) = self.world.as_mut() else {
            let reason = "未接入世界运行时（接缝空置）";
            self.events.push(HostEvent::WorldBlocked { reason });
            return Err(WorldTickError::NoWorld);
        };
        let snapshot = self
            .session
            .as_ref()
            .expect("InGame 相位 session 恒在（begin_play 契约）")
            .hud_snapshot();
        let outcome = world.tick(&snapshot);
        self.world_ticks += 1;
        let record = TickRecord {
            tick: self.world_ticks,
            phase: snapshot.phase,
            outcome: outcome.clone(),
        };
        if let Some(consumer) = self.tick_consumer.as_mut() {
            consumer.consume(&record);
        }
        self.events.push(HostEvent::WorldTick {
            tick: record.tick,
            outcome: record.outcome.clone(),
        });
        Ok(record)
    }

    // ── 正式世界域（运行时装配班：链序与纪律见模块头同名节） ──────────────

    /// 接入正式世界域（后到覆盖=先前实例整体释放）：显式输入=玩家表槽数
    /// （表长静态未证=调用方给定，slot 0=env 同体记录恒在）+本机槽
    /// [env+0x610]（「在局模式/本机玩家槽」两读法张力=E-0231 未决⑧；写方
    /// 未证=显式给值）。任意相位可接入；驱动仅 InGame；随 `resume_menu`
    /// 与会话/HUD 整体释放。
    pub fn attach_world_runtime(&mut self, slots: NonZeroUsize, local_slot_0610: i32) {
        self.world_rt = Some(crate::world_runtime::WorldRuntime::new(
            slots,
            local_slot_0610,
        ));
        self.ticks_rt = Some(crate::tick_runtime::TickRuntime::new());
    }

    /// 世界启动编排（E-0231 事实A 十三段，显式输入=旗标 0x80000/两隐藏实参/
    /// host 钩）：委托持有的 [`crate::world_runtime::WorldRuntime::world_start`]。
    /// 成功=终门过（速率档施加到时钟域）；失败=六短路点之一（已执行段状态
    /// 写保留在 game 域）。**不触碰会话相位机**。
    pub fn world_start(
        &mut self,
        host: &mut dyn crate::worldstart::WorldStartHost,
        flag_0x80000: bool,
        hidden_ecx: u32,
        hidden_edx: u32,
    ) -> Result<(), WorldStartError> {
        if self.phase != HostPhase::InGame {
            return Err(WorldStartError::NotInGame);
        }
        let Some(world) = self.world_rt.as_mut() else {
            return Err(WorldStartError::NoWorldRuntime);
        };
        world
            .world_start(host, flag_0x80000, hidden_ecx, hidden_edx)
            .map_err(WorldStartError::Failed)
    }

    /// 一次正式世界帧（任务链：SessionRuntime 站态 → `worldclock::advance`
    /// （经 [`crate::world_runtime::WorldRuntime::drive_tick`] 别名桥单一源=
    /// `TickRuntime::drive` 单一泵）→ HUD 刷新 → 本记账）。
    ///
    /// - **时间戳显式输入**（`ts_ms`；本链无墙钟读取——原版驱动=E-0231
    ///   事实C 回调链 FUN_6f14cd40 未证，值由调用方给）。
    /// - **HUD 刷新=HudRuntime 真接口**（内部 [`GameHost::hud_frame`]：
    ///   `hud.update(session)`+`first_frame`+纹理缓存维护；外域钩
    ///   `WorldTickHost::hud_refresh` 只是通知，与刷新本体分离）。
    /// - **恒不触碰会话相位机**：[`WorldTickFrame::session_phase`] 逐帧落档
    ///   ——Live 观测注入前恒 WaitWorld（**WaitWorld/模型态不被伪装成
    ///   `Phase::Live`** 的机械审计锚）。
    /// - 事件面复用 [`HostEvent::WorldTick`]/[`HostEvent::WorldBlocked`]（变体
    ///   集被既有套件穷举锁定）；结果映射=plan-world-run 台账轮次 6 契约：
    ///   门关（WaitWorld/WorldInitialized）或无 GameTick=Idle，Playing 且有
    ///   GameTick=Advanced。
    pub fn world_tick_frame(
        &mut self,
        host: &mut dyn crate::tick_runtime::WorldTickHost,
        ts_ms: i32,
    ) -> Result<WorldTickFrame, WorldFrameBlocked> {
        if self.phase != HostPhase::InGame {
            let reason = "菜单相位无世界域（宿主不持会话）";
            self.events.push(HostEvent::WorldBlocked { reason });
            return Err(WorldFrameBlocked::NotInGame);
        }
        if self.session_exited {
            let reason = "退出链已完成，世界随会话终结（待 resume_menu 释放）";
            self.events.push(HostEvent::WorldBlocked { reason });
            return Err(WorldFrameBlocked::SessionExited);
        }
        let (Some(world), Some(ticks)) = (self.world_rt.as_mut(), self.ticks_rt.as_mut()) else {
            let reason = "正式世界域未接入（attach_world_runtime 空置）";
            self.events.push(HostEvent::WorldBlocked { reason });
            return Err(WorldFrameBlocked::NoWorldRuntime);
        };
        let drive = match world.drive_tick(ticks, host, ts_ms) {
            Ok(report) => report,
            Err(crate::world_runtime::AdvanceBlocked::SpeedDenominatorZero) => {
                let reason =
                    "速度分母零（E-0231 未决⑨：[env+0x22b8] 写方未证；AdvanceBlocked 拒绝）";
                self.events.push(HostEvent::WorldBlocked { reason });
                return Err(WorldFrameBlocked::SpeedDenominatorZero);
            }
        };
        let world_phase = world.phase();
        // HUD 刷新（HudRuntime 真接口——非空回调；InGame 恒 Some）。
        let (hud_refreshed, hud_quads) = match self.hud_frame() {
            Some((_, stats)) => (true, stats.quads),
            None => (false, 0),
        };
        self.world_frames += 1;
        let session_phase = self
            .session
            .as_ref()
            .expect("InGame 相位 session 恒在（begin_play 契约）")
            .phase();
        let outcome = match world_phase {
            crate::world_runtime::WorldPhase::Playing if drive.cause.game_ticks > 0 => {
                TickOutcome::Advanced
            }
            _ => TickOutcome::Idle,
        };
        self.events.push(HostEvent::WorldTick {
            tick: self.world_frames,
            outcome,
        });
        Ok(WorldTickFrame {
            frame: self.world_frames,
            ts_ms,
            world_phase,
            session_phase,
            drive,
            hud_refreshed,
            hud_quads,
        })
    }

    // ── 退出清理面 ─────────────────────────

    /// 退出收尾（要求 `ExitToMenu` 已完成）：HUD 运行时+纹理缓存+会话+世界域
    /// （正式域+接缝面）整体释放，回 Menu。epoch/tick/帧计数单调不重置
    /// （代数可审计）。
    pub fn resume_menu(&mut self) -> Result<ResumeMenuReport, &'static str> {
        if self.phase != HostPhase::InGame {
            return Err("菜单相位无可收尾");
        }
        if !self.session_exited {
            return Err("退出链未完成（先 submit(ExitToMenu)）");
        }
        let world_released = self.world.is_some() || self.world_rt.is_some();
        let report = ResumeMenuReport {
            released_textures: self.cache.len(),
            epoch_released: self.epoch,
            sessions_total: self.sessions_total,
            world_released,
        };
        self.session = None;
        self.hud = None;
        self.hud_list = None;
        self.cache.clear();
        self.session_exited = false;
        self.world = None;
        self.tick_consumer = None;
        self.world_rt = None;
        self.ticks_rt = None;
        self.phase = HostPhase::Menu;
        self.events.push(HostEvent::MenuResumed {
            released_textures: report.released_textures,
            epoch_released: report.epoch_released,
            sessions_total: report.sessions_total,
        });
        Ok(report)
    }

    // ── GPU 呈现面 ─────────────────────────

    /// 离屏呈现当前 HUD 帧（内部先 `hud_frame` 取新帧）：WARP 软件适配器
    /// +`FramePipeline::render_list_to_rgba8`（E-0216/E-0135 参照口径）。
    /// 返回 (标量证明, 读回像素字节)——像素由调用方做逐位恒等/sha256/覆盖
    /// 断言（机械像素验证，不做观感推断）。
    pub fn present_hud(&mut self) -> Result<(PresentProof, Vec<u8>), HostPresentError> {
        if self.phase != HostPhase::InGame {
            self.events.push(HostEvent::PresentBlocked {
                reason: "菜单相位无可呈现内容".into(),
            });
            return Err(HostPresentError::NoSession);
        }
        let Some((list, stats)) = self.hud_frame() else {
            self.events.push(HostEvent::PresentBlocked {
                reason: "HUD 帧不可得".into(),
            });
            return Err(HostPresentError::NoSession);
        };
        self.ensure_gpu()?;
        let GpuDomain {
            device,
            queue,
            pipeline,
        } = self.gpu.as_ref().expect("ensure_gpu 后恒在");
        let mut textures = Vec::with_capacity(self.cache.len());
        for e in &self.cache {
            textures.push(upload_rgba8_mips(
                device,
                queue,
                e.width,
                e.height,
                &[(0, e.payload.clone())],
            ));
        }
        let pixels = pipeline
            .render_list_to_rgba8(device, queue, &list, &textures, self.width, self.height)
            .map_err(|e| {
                let reason = format!("render_list_to_rgba8: {e:?}");
                self.events.push(HostEvent::PresentBlocked {
                    reason: reason.clone(),
                });
                HostPresentError::RenderFailed(reason)
            })?;
        self.present_runs += 1;
        let coverage = pixels.chunks_exact(4).filter(|px| px[3] > 0).count();
        let proof = PresentProof {
            run: self.present_runs,
            epoch: self.epoch,
            quads: stats.quads,
            textures: stats.textures.len(),
            coverage,
        };
        self.events.push(HostEvent::Presented {
            run: proof.run,
            quads: proof.quads,
            textures: proof.textures,
            coverage,
        });
        Ok((proof, pixels))
    }

    /// 惰性 GPU 域（WARP 软件适配器；不可得=结构化阻塞不假成功）。
    fn ensure_gpu(&mut self) -> Result<(), HostPresentError> {
        if self.gpu.is_some() {
            return Ok(());
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::None,
            force_fallback_adapter: true,
            compatible_surface: None,
            apply_limit_buckets: false,
        }));
        let adapter = match adapter {
            Ok(a) => a,
            Err(e) => {
                let reason = format!("WARP 适配器不可得：{e:?}");
                self.events.push(HostEvent::PresentBlocked {
                    reason: reason.clone(),
                });
                return Err(HostPresentError::AdapterUnavailable(reason));
            }
        };
        let info = adapter.get_info();
        if info.device_type != wgpu::DeviceType::Cpu {
            let reason = format!("要求软件适配器（确定性口径），枚举到 {info:?}");
            self.events.push(HostEvent::PresentBlocked {
                reason: reason.clone(),
            });
            return Err(HostPresentError::AdapterUnavailable(reason));
        }
        let (device, queue) =
            match pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())) {
                Ok(pair) => pair,
                Err(e) => {
                    let reason = format!("request_device 失败：{e:?}");
                    self.events.push(HostEvent::PresentBlocked {
                        reason: reason.clone(),
                    });
                    return Err(HostPresentError::AdapterUnavailable(reason));
                }
            };
        let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
        self.gpu = Some(GpuDomain {
            device,
            queue,
            pipeline,
        });
        Ok(())
    }
}
