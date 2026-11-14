//! 对局 HUD 首帧结构接线（`game_hud`，P2 纵向·HUD 面）。
//!
//! 消费链（本刀零新取证，纯静态产品化）：
//! - **E-0209**（HUD 帧族 39 类）：事实② 39 类总表（[`crate::hudframes::FRAMES`]，
//!   本刀按名消费不复制）+ 事实⑤ 39 名↔FDF 生效档映射
//!   （[`crate::hudframes::fdf_archive`]）+ 事实① **ConsoleUI ctor 第二调用方
//!   `0x6f34a920` 落在 CGameUI ctor `FUN_6f349fa0` 体内**——发射集 ctor 直证
//!   成员之一（见 [`FIRST_FRAME_EMISSION`]）。
//! - **E-0193 事实③ + 2026-11-14 增补事实A/B/D**：CGameUI ctor 主体=代码
//!   建帧；39 项名→工厂表 ctor **全量两段注册但不消费**（勘正原「非全量
//!   遍历」读法），按名消费全经 `FUN_6f1c2a90` 惰建单站（事实D）；ctor 直
//!   建帧=**ConsoleUI（+0x108）与 CinematicPanel（+0x100，`FUN_6f0909c0`
//!   按名、名串 0x6f98b618，ctor 唯一按名直建）双帧**（事实B），余 37 名
//!   ctor 期零实例化——本刀不猜：**39 名全量做结构绑定**（解析+建树+挂
//!   arena），**发射只走 ctor 直建 39 域内四帧**（见模块尾「未决沿留」①）。
//! - **E-0130**：MPQ 覆盖序 CHAIN=War3Patch(8)→War3xLocal(3)→War3x(1)→
//!   war3(0)，**首个命中=生效档**——FDF/纹理解析按此规则行走（不硬拷生效
//!   源表：§① 登记的生效源即链首中结果，测试抽查对合）。
//! - **E-0216 / E-0222 / E-0223 / frameui**：`walk_screen` 槽9 序遍历 →
//!   [`DrawList`]（布局求值/纹理面/九宫边框全在既有层，本刀只接线）。
//! - **E-0209 刀E 增补段 + 刀G 增补**：simple 族 19 类槽3 共享面
//!   `0x6f0bd920`＝**布局矩形提交 setter**（E-0140② CLayoutFrame 槽3
//!   同体，E-0209③↔E-0140② 定性已钉；写入方=拉取式布局求值，无事件
//!   泵）——本刀消费 [`crate::hudframes::SimpleLayoutRuntime`]（布局域
//!   侧挂模型）与 [`crate::hudframes::route_slot3`]（39 名轨道路由）：
//!   19 名 ctor 形状登记 + 发射成员首帧宿主矩形注入（655b8c0a 待仲裁
//!   件②，派发裁定「消费」）。
//! - **E-0005**：缺省分辨率 800×600（首帧宿主矩形与 ui_scale 基准，
//!   frameui_e0216 同口径）。
//!
//! 输入接口（与「地图装载→GameSession」窗约定，2026-11-13）：
//! [`HudRuntime::bind`] 接收对端 [`crate::game_session::GameSession`]（经其
//! `hud_snapshot()` 取相位/屏号/暂停等稳定字段——对端模块已明记「消费面：
//! HUD 用 hud_snapshot」），渲染资产域（安装根+分辨率）由 [`HudAssetContext`]
//! 供给——安装资源不在会话数据面（会话=地图数据面+相位机），两域分立。
//!
//! 分层（本刀只做**结构级首帧**）：
//! 1. [`HudRuntime::bind`]——FDF 域装载（[`HUD_FDF_DOMAIN`] 27 档）→
//!   [`TreeCompiler`] → 39 名逐个建 [`FrameTree`] → [`DefNode`] 投影 →
//!   单一 [`FrameArena`] 挂合成根 [`HudRuntime::hud_root`]。
//! 2. [`HudRuntime::first_frame`]——发射集走查 → [`DrawList`] +
//!   [`FirstFrameStats`]（帧数/quad 数/纹理数/缺失资源）。
//! 3. 布局轨（消费刀增）：39 名绑定帧经 [`crate::hudframes::route_slot3`]
//!   路由普查（[`Slot3Census`]）+ simple 19 类布局域 ctor 形状登记 +
//!   发射成员宿主矩形注入（[`crate::hudframes::SimpleLayoutRuntime::apply_layout_rect`]）
//!   ——生效域计数入 [`FirstFrameStats`]。
//! 4. **动态层（会话驱动·结果状态面，2026-11-14 动态 HUD 班）**：
//!   [`HudRuntime::apply_snapshot`] 把 [`HudSnapshot`]（对端契约：
//!   `GameSession::hud_snapshot`）映射到 HUD 帧属性——证据契约四件
//!   （表=[`crate::hudframes::ENDING_EMISSION`]，链细节在彼处）：
//!   - **输入状态**：`snapshot.phase == Phase::Ending`（glue::ingame 相位
//!     语义即「离场中：GOM 已触发」——`Lifecycle::end_game` 后置位）；
//!   - **更新时机**：对齐原版 one-shot（`FUN_6f1c2a90` 对局结束 UI 入口
//!     →GOM 惰建+模态显）；模型按「当前快照相位」求值，幂等（同相位重复
//!     快照结果不变）；失活/离场隐藏（`FUN_6f391970(0)`）；
//!   - **目标帧/属性**：GameResultDialog 帧显示位（`vt+0xd4`=显示〔清
//!     +0xb0 位0〕/`vt+0xd0`=隐藏〔置位〕，E-0177 极性定案，模型承载=
//!     arena `flags_c` 位0——槽9 渲染守卫 `&3` 域同源）；非 Ending 相位
//!     隐藏位在身；
//!   - **DrawList 预期**：Ending=发射集含该成员（walk 执行）但子树**零纹理
//!     quad**——归因钉断言（语料级）：树内纹理面（GameResultBackdrop=
//!     EscMenuBackground/Border；按钮族 Backdrop）**零 FDF 布局输入**，尺寸
//!     写方=DIALOG `DialogBackdrop` 属性运行期机制（E-0165 splash 同款；
//!     framedef 0x153=t20 串属性只落定义侧）与 ControlBackdrop 机制——均
//!     未证不注入；root 位置锚=slot55 居中锚（`FUN_6f0bd8a0(4,this+0xb4,4,
//!     0,0.108f,1)`，E-0177 G2+E-0222③ y 原样写入）FDF 侧缺位，同因不注入
//!     ——DrawList 内容与非 Ending 逐位同值，动态面承载在**发射集成员表+
//!     帧显示位**；非 Ending=发射集回到 ctor 四帧+隐藏位在身。
//!   **暂停状态不消费**（显式注记）：E-0213 面②宿主=命令对发射+媒体停+
//!     `CGameUI+0x25c` 旗写，暂停→HUD 帧属性无直证链（SuspendDialog 族=
//!     玩家离场路驱动非暂停旗驱动）——不猜。
//!
//! 工程承载声明（不冒充原版）：合成根 `hud_root` 是**工程挂点**——原版 39
//! 帧挂 CGameUI 宿主域（E-0165 §⑤；宿主逐字段归属未证），本模型以一个无
//! 名 CFrame 根承载 39 名父子拓扑，供遍历/统计；不宣称原版存在同名对象。
//!
//! 未决沿留（本刀不闭合，逐条登记）：
//! ① 首帧发射集全集——ctor 面**已收口至直建 39 域内四帧**（ConsoleUI
//!   +ResourceBarFrame+UpperButtonBarFrame+CinematicPanel；E-0193 增补
//!   事实B/F+E-0225 事实③ SIMPLEFRAME 谱系门定谳，2026-11-14）；第五
//!   直建帧 SimpleConsole 非 39 域；余名（35）中 **GameResultDialog 一名
//!   已由动态层承载**（Ending 相位会话驱动发射，层 4；其余 34 名）发射
//!   时机=原版惰建单站 `FUN_6f1c2a90` 驱动（对局启动编排面），归运行期/
//!   会话编排刀。
//! ② 运行期数值面（资源数字/单位面板内容/技能/战斗规则）——任务范围外；
//!   动态层（层 4）只承载**快照可驱动**字段（相位），数值面不进 DrawList。
//! ③ 布局/动画/alpha 面全部未决项随 frameui 模块选型沿留（E-0216 模块
//!   文档选型 1-8）。
//! ④ SimpleBuildTimeIndicator 在 SimpleInfoPanel.fdf 两处同名声明（E-0209
//!   未决⑥）——TreeCompiler 按首个命中建树，装配取舍未证。
//! ⑤ 名字作用域（E-0116 未决）：单一 FrameArena 为平面名表，跨树同名后写
//!   覆盖（frameui 选型 5 同口径）；本刀发射集单树不受影响，多帧发射解锁
//!   （未决①）前须复核跨树同名面。
//! ⑥ HUD FDF 的 IncludeFile/模板跨域闭包未全量取证：域集含 5 档域内模板/
//!   明细档（EscMenuTemplates/InfoPanelTemplates/InfoPanel 三 Detail），
//!   若语料缺档即 [`HudBindReport::fdf_missing`] 如实上报，不猜补。
//! ⑦ simple 族布局轨沿留（本刀只做登记+发射成员宿主矩形注入）：FRAMENODE
//!   子代注册（bd8a0 施加侧 SetPoint→注册 0xf）未消费——提交时失效分发
//!   hits 恒空；未发射 18 名的矩形提交方（拉取式求值触发点——E-0209g
//!   5 直调点=五复合帧类覆写，simple 族 ctor 期触发未证）不伪造；+0x64
//!   通知门构造初值未证（刀E unresolved_e②——登记取 false=不触发未证
//!   通知，显式工程选择）。
//! ⑧ 裸名纹理解析——**已接线（E-0183① 消费，2026-11-14）**：直查未中
//!   的纹理名经 `assetflow::AssetFlow` 解析域回落（war3skins.txt 生效档=
//!   链首中；[Skins] 生产者+域门序既有产品面零重实现），命中记入
//!   [`FirstFrameStats::skins_resolved`]。**沿留**：原版首帧的种族节选择
//!   写方未证（ctx.skin 为显式输入；语料事实=四裸名键均在 [Default] 节
//!   〔Human 路径值〕+种族节三缺 EscMenuBlankBackground）。
//! ⑨ ~~结果屏按钮级变体输入缺失~~ **已接（层 4b，2026-11-15）**：E-0177 G2
//!   文案/按钮变体 `FUN_6f3b3060`（结果码 0..3 → Continue/Restart 显隐、
//!   Quit 恒显、高度自适应）——静态映射单一源=glue::gameover
//!   （`variant`/`variant_visibility`/`dialog_height`），HUD 侧经
//!   [`HudRuntime::apply_result_variant`] 承载（wire 映射=GRD_BUTTONS
//!   单一源）。**结果码=显式外部输入**：来源 `FUN_6f1c3360` 返回域逐值
//!   未证（E-0177 未决③）——不进快照字段，不猜产生方。沿留：按钮标签键
//!   域查（`FUN_6f0b2470`）与 GameResultText SetText 文案内容未证不注入；
//!   高度值=纯模型输出不注入几何（0-quads 纪律）。

use std::path::PathBuf;

use crate::fdf::cframe::{def_node_from_tree, DefNode, FrameArena, FrameId};
use crate::fdf::dfa::Dfa;
use crate::fdf::layout::LayoutRect;
use crate::fdf::tree::TreeCompiler;
use crate::fdf::value::ValueFaces;
use crate::game_session::{GameSession, HudSnapshot};
use crate::glue::gameover::{self, ButtonWire};
use crate::glue::ingame::Phase;
use crate::hudframes::{route_slot3, SimpleLayoutRuntime, Slot3Route, ENDING_EMISSION};
use crate::mpq::{Archive, CryptTable};
use crate::pe::PeImage;
use crate::render::frameui::{walk_screen, DrawList};

// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::game_hud::* 经 re-export 路径零变） =====

pub mod context;
pub mod stats;

pub use context::*;
pub use stats::*;

/// MPQ 覆盖序（E-0130）：索引序=查找优先序（首个命中=生效档）。
pub const MPQ_CHAIN: [&str; 4] = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];

/// HUD FDF 域文档集（E-0209 §① `UI\FrameDef\UI\` 并集域全 27 档）：
/// 22 档=39 名映射并集（[`crate::hudframes::fdf_archive`] 去重）+ 5 档域内
/// 模板/明细档（EscMenuTemplates/InfoPanelTemplates/InfoPanel 三 Detail，
/// 模板闭包机械包含，未决⑥）。路径原样（MPQ 内反斜杠大写形态）。
pub const HUD_FDF_DOMAIN: &[&str] = &[
    "UI\\FrameDef\\UI\\AllianceDialog.fdf",
    "UI\\FrameDef\\UI\\AllianceSlot.fdf",
    "UI\\FrameDef\\UI\\ChatDialog.fdf",
    "UI\\FrameDef\\UI\\CinematicPanel.fdf",
    "UI\\FrameDef\\UI\\ConsoleUI.fdf",
    "UI\\FrameDef\\UI\\EscMenuMainPanel.fdf",
    "UI\\FrameDef\\UI\\EscMenuOptionsPanel.fdf",
    "UI\\FrameDef\\UI\\EscMenuSaveGamePanel.fdf",
    "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
    "UI\\FrameDef\\UI\\GameResultDialog.fdf",
    "UI\\FrameDef\\UI\\GameSaveSplashDialog.fdf",
    "UI\\FrameDef\\UI\\InfoPanelBuildingDetail.fdf",
    "UI\\FrameDef\\UI\\InfoPanelItemDetail.fdf",
    "UI\\FrameDef\\UI\\InfoPanelTemplates.fdf",
    "UI\\FrameDef\\UI\\InfoPanelUnitDetail.fdf",
    "UI\\FrameDef\\UI\\LeaderBoard.fdf",
    "UI\\FrameDef\\UI\\LogDialog.fdf",
    "UI\\FrameDef\\UI\\MultiBoard.fdf",
    "UI\\FrameDef\\UI\\QuestDialog.fdf",
    "UI\\FrameDef\\UI\\ReplayPanel.fdf",
    "UI\\FrameDef\\UI\\ResourceBar.fdf",
    "UI\\FrameDef\\UI\\ScriptDialog.fdf",
    "UI\\FrameDef\\UI\\SimpleInfoPanel.fdf",
    "UI\\FrameDef\\UI\\SuspendDialog.fdf",
    "UI\\FrameDef\\UI\\TimerDialog.fdf",
    "UI\\FrameDef\\UI\\UnresponsiveDialog.fdf",
    "UI\\FrameDef\\UI\\UpperButtonBar.fdf",
];

/// 首帧发射集（结构级）：**ctor 直建帧·39 名域内四帧**（ctor 体序；权威
/// 表=[`crate::hudframes::CGAMEUI_CTOR_FRAMES`]）——
/// ① `ConsoleUI`（E-0209①：ctor `0x6f383f10` 第二调用方 `0x6f34a920`，
/// this+0x108，体序 0x6f34a920）；
/// ② `ResourceBarFrame`／③ `UpperButtonBarFrame`（E-0193 增补事实F：
/// FUN_6f090a60 门控惰建代理站点 0x6f34ac5f/0x6f34ac97，名串
/// 0x6f98b658/0x6f98b644；门=帧定义 +0x48 位 0x8000000=**SIMPLEFRAME
/// 谱系位**——E-0225 事实③ 定谳：构造链逐级 OR own 槽位的静态谱系属性
/// 非运行条件，语料声明型 SIMPLEFRAME 全对合；通道=def+0x12c 工厂）；
/// ④ `CinematicPanel`（E-0193 增补事实B：`FUN_6f0909c0` 站点 0x6f34b3aa、
/// 名串 0x6f98b618；门=+0x48&2=FRAME 谱系位〔E-0059 就绪门同位〕，语料
/// 声明型 FRAME 对合）。第五直建帧 SimpleConsole（体序最先 0x6f34a87d）
/// 非 39 名域=本模块绑定面外。其余 35 名 ctor 期零实例化（E-0193 增补
/// 事实A/D：39 名表 ctor 只注册不消费，按名消费全经 `FUN_6f1c2a90`
/// 惰建单站）。
pub const FIRST_FRAME_EMISSION: &[&str] = &[
    "ConsoleUI",
    "ResourceBarFrame",
    "UpperButtonBarFrame",
    "CinematicPanel",
];

/// 槽3 路由普查实参（evt=0）：**仅轨道分类输入**——SimpleFamily/GroupShared
/// 两类结果与 evt 无关（刀E 路由闭合测试钉定）；Own 类 evt 相关臂不构成
/// 事件时序断言（首帧无已证事件生产方），臂级计数另走已证 case 臂
/// （[`slot3_dispatch`] 表行=证明在档的分发位）逐臂路由。
pub(crate) const SLOT3_CENSUS_EVT: u32 = 0;

// ─────────────────────────
// 槽3 路由普查（布局轨消费刀增）

// ─────────────────────────
// HudRuntime
// ─────────────────────────

/// HUD 运行时（结构级）：一次 [`bind`] 装载全域，[`first_frame`] 可重复调用
pub struct HudRuntime {
    ctx: HudAssetContext,
    snapshot: HudSnapshot,
    ui_built: bool,
    arena: FrameArena,
    hud_root: FrameId,
    bindings: Vec<HudFrameBinding>,
    report: HudBindReport,
    /// simple 族布局轨运行时（刀E 模型承载：19 名布局域登记+发射成员
    /// 提交；仲裁件②裁定「消费」）。
    slot3_layout: SimpleLayoutRuntime,
    /// 结果屏按钮级变体态（层 4b；`None`=未施加——结果码=显式外部输入，
    /// 见 [`Self::apply_result_variant`]）。GOM/对话框一次性生命周期——
    /// 施加后留存至下次施加（无复位证据，不猜复位）。
    result_variant: Option<gameover::Variant>,
    /// 覆盖序在场档案（供纹理在场核验；序=查找序）。
    archives: Vec<(String, Archive)>,
    crypt: CryptTable,
    /// 裸名纹理解析域（war3skins.txt 装载产物；`None`=生效档缺
    /// UI\war3skins.txt——裸名保持缺失上报）。E-0183① 消费。
    skins: Option<crate::assetflow::AssetFlow>,
}

impl HudRuntime {
    /// 绑定（接收 GameSession + 渲染资产域 → 装载→建树→挂 arena）。
    /// 逐档/逐名缺失进 [`HudBindReport`]；语料根不可用（Game.dll 缺失/
    /// 编译器失败）返 [`HudBindError`]。
    pub fn bind(session: &GameSession, ctx: HudAssetContext) -> Result<Self, HudBindError> {
        // 引擎侧字面依据：Game.dll → DFA + 值面（frameui_e0216 同装载链）。
        let game_path = ctx.install_root.join("Game.dll");
        let game = std::fs::read(&game_path)
            .map_err(|e| HudBindError::Pe(format!("{}：{e}", game_path.display())))?;
        let pe = PeImage::parse(&game).map_err(|e| HudBindError::Pe(format!("{e:?}")))?;
        let dfa = Dfa::from_pe(&pe).map_err(|e| HudBindError::Pe(format!("{e:?}")))?;
        let faces = ValueFaces::from_pe(&pe).map_err(|e| HudBindError::Pe(format!("{e:?}")))?;

        // 覆盖序开档（在场性入报告；缺档如实记录，链上其余档继续）。
        let crypt = CryptTable::new();
        let mut archives = Vec::new();
        let mut report = HudBindReport::default();
        for name in MPQ_CHAIN {
            let path = ctx.install_root.join(name);
            let present = path.exists();
            report.archives_present.push((name, present));
            if present {
                let arc = Archive::open(&path)
                    .map_err(|e| HudBindError::Pe(format!("{name} 打开失败：{e}")))?;
                archives.push((name.to_string(), arc));
            }
        }

        // 裸名纹理解析域（E-0183① 映射链：FDF 裸名→war3skins.txt 键→皮肤
        // 值路径；生效档=链首中〔E-0130：War3Patch.mpq 副本，E-0040 注册
        // 值〕）：war3skins.txt 首中读取 → `assetflow::AssetFlow` 装载
        // （[Skins] 生产者+域门序，既有产品面零重实现）；域门=ctx.skin。
        // 缺档/开流失败=解析域 None（裸名保持缺失上报，不猜补）。
        let mut skins = None;
        let mut skins_bytes = None;
        for (_source, arc) in archives.iter_mut() {
            if let Ok(data) = arc.read_file(&crypt, b"UI\\war3skins.txt") {
                skins_bytes = Some(data);
                break;
            }
        }
        if let Some(bytes) = skins_bytes {
            let paths: Vec<PathBuf> = MPQ_CHAIN
                .iter()
                .map(|n| ctx.install_root.join(n))
                .filter(|p| p.exists())
                .collect();
            if let Ok(mut flow) = crate::assetflow::AssetFlow::open(&paths) {
                flow.install_skins_content(&bytes);
                flow.set_active_skin(ctx.skin.as_deref());
                skins = Some(flow);
            }
        }

        // FDF 域装载：逐档链首中（E-0130 规则行走；缺失记录不致命——
        // 后续建树失败会以原因归因）。
        let mut documents = Vec::new();
        for path in HUD_FDF_DOMAIN {
            let mut hit: Option<(String, Vec<u8>)> = None;
            for (source, arc) in archives.iter_mut() {
                if let Ok(data) = arc.read_file(&crypt, path.as_bytes()) {
                    hit = Some((source.clone(), data));
                    break;
                }
            }
            match hit {
                Some((source, data)) => {
                    let text = String::from_utf8(data)
                        .map_err(|e| HudBindError::Compiler(format!("{path} 非 UTF-8：{e}")))?;
                    let doc = crate::fdf::parse(&text).map_err(|e| {
                        HudBindError::Compiler(format!("{path} 解析失败：{} {}", e.line, e.message))
                    })?;
                    report.fdf_loaded.push(FdfSource {
                        path: (*path).to_string(),
                        source,
                    });
                    documents.push(doc);
                }
                None => report.fdf_missing.push((*path).to_string()),
            }
        }

        // 编译器：一次建表 39 名共用（frameui_e0216 先例）。
        let compiler =
            TreeCompiler::new(documents).map_err(|e| HudBindError::Compiler(e.to_string()))?;

        // 39 名绑定（两遍，序保持 FRAMES 注册表序）：
        // 遍一=顶层声明建树（TreeCompiler::resolved 只含顶层 Frame 声明）→
        // DefNode 投影 → 挂合成根；遍二=嵌套声明名（build 不可达）回 arena
        // 名字查找——其帧实体已随所属顶层帧子树建出（E-0209⑤ 深度1 三名；
        // SimpleBuildTimeIndicator 同名双声明=后建覆盖，未决④）。
        let mut arena = FrameArena::new();
        let hud_root = arena.frame_new(
            None,
            0,
            0,
            crate::fdf::cframe::targets::CFRAME_VT_MAIN,
            crate::fdf::cframe::targets::CFRAME_VT_SUB,
            None, // 工程挂点不占名（模块头声明）
        );
        let source_of_archive = |archive: &str, report: &HudBindReport| -> String {
            report
                .fdf_loaded
                .iter()
                .find(|s| s.path.ends_with(archive))
                .map(|s| s.source.clone())
                .unwrap_or_default()
        };
        let mut slots: Vec<Option<HudFrameBinding>> = Vec::with_capacity(39);
        let mut nested_pending: Vec<usize> = Vec::new();
        for f in crate::hudframes::FRAMES {
            let (archive, _) = crate::hudframes::fdf_archive(f.name)
                .unwrap_or_else(|| panic!("{} 无 FDF 映射（E-0209⑤ 39/39 应命中）", f.name));
            let built = match compiler.build(f.name, &dfa, &faces) {
                Ok(tree) => tree,
                Err(_) => {
                    // 先占位（嵌套声明候选），遍二裁决。
                    slots.push(None);
                    nested_pending.push(slots.len() - 1);
                    continue;
                }
            };
            let def_root = def_node_from_tree(&built, built.root());
            let built_frames = count_def_frames(&def_root);
            // 包装为无名 Layer 折叠容器 → attach_defs 把帧本身挂 hud_root 下
            // （attach_defs 只走 children，直接传帧节点会丢帧自身）。
            let wrapper = DefNode {
                fdf_kind: None,
                name: None,
                children: vec![def_root],
            };
            let ids = arena.attach_defs(hud_root, &wrapper);
            let frame = *ids.last().expect("attach_defs 至少建一帧");
            slots.push(Some(HudFrameBinding {
                name: f.name,
                tree: Some(built),
                frame,
                archive,
                source: source_of_archive(archive, &report),
                built_frames,
                nested: false,
            }));
        }
        // 遍二：嵌套声明名按 arena 名字查找（顶层全建后执行，不依赖 FRAMES 序）。
        for &i in &nested_pending {
            let f = &crate::hudframes::FRAMES[i];
            let (archive, _) = crate::hudframes::fdf_archive(f.name).expect("上面已命中");
            match arena.find_child(f.name) {
                Some(frame) => {
                    // 后代帧数（信息面；不含自身——自身已计入顶层子树）。
                    let built_frames = count_subtree(&arena, frame).saturating_sub(1);
                    slots[i] = Some(HudFrameBinding {
                        name: f.name,
                        tree: None,
                        frame,
                        archive,
                        source: source_of_archive(archive, &report),
                        built_frames,
                        nested: true,
                    });
                }
                None => {
                    let why = format!("非顶层声明且所属顶层帧子树内无此名（嵌套声明解析失败）");
                    report.frames_failed.push((f.name.to_string(), why));
                }
            }
        }
        let bindings: Vec<HudFrameBinding> = slots.into_iter().flatten().collect();
        report.frames_bound = bindings.len();
        // arena 总数=合成根+顶层子树帧数（嵌套名的 built_frames 不重复计入）。
        report.arena_frames = 1 + bindings
            .iter()
            .filter(|b| !b.nested)
            .map(|b| b.built_frames)
            .sum::<usize>();

        // simple 族 19 类布局域登记（ctor 侧形状：矩形零承载/+0x54 零清——
        // 类级直证=E-0209② 总表 slot3=0x6f0bd920；刀E SimpleLayoutRuntime
        // 承载，含嵌套声明三名——帧实体已随所属子树建出）。notify_gate
        // 构造初值未证（刀E unresolved_e②）——取 false：不触发未证的
        // 体序④ 额外通知（显式工程选择，不伪造 +0x64≠0 行为）。
        let mut slot3_layout = SimpleLayoutRuntime::new();
        for b in &bindings {
            if let Slot3Route::SimpleFamilyLayout = route_slot3(b.name, SLOT3_CENSUS_EVT) {
                slot3_layout.register(&arena, b.frame, b.name, false);
            }
        }

        let snapshot = session.hud_snapshot();
        let ui_built = session.lifecycle().ui_built();
        let mut rt = HudRuntime {
            ctx,
            snapshot,
            ui_built,
            arena,
            hud_root,
            bindings,
            report,
            slot3_layout,
            result_variant: None,
            archives,
            crypt,
            skins,
        };
        // 绑定期显隐初值=按绑定快照相位求值（动态层·层 4 的同一规则；
        // 非 Ending 会话——如装载链尾 WaitWorld——结果屏隐藏位在身）。
        rt.apply_result_visibility();
        Ok(rt)
    }

    /// 绑定期资产上下文。
    pub fn asset_context(&self) -> &HudAssetContext {
        &self.ctx
    }

    /// 绑定期 HUD 快照（GameSession::hud_snapshot 存档）。
    pub fn snapshot(&self) -> &HudSnapshot {
        &self.snapshot
    }

    pub fn arena(&self) -> &FrameArena {
        &self.arena
    }

    /// 合成根（工程挂点；39 名顶层帧的父）。
    pub fn hud_root(&self) -> FrameId {
        self.hud_root
    }

    pub fn bindings(&self) -> &[HudFrameBinding] {
        &self.bindings
    }

    pub fn binding(&self, name: &str) -> Option<&HudFrameBinding> {
        self.bindings.iter().find(|b| b.name == name)
    }

    pub fn report(&self) -> &HudBindReport {
        &self.report
    }

    /// 读纹理字节（链首中=覆盖序；渲染消费面——解析重映射后的真实路径
    /// 即可直接读取）。
    pub fn read_texture_bytes(&mut self, path: &str) -> std::io::Result<Vec<u8>> {
        for (_source, arc) in self.archives.iter_mut() {
            if let Ok(data) = arc.read_file(&self.crypt, path.as_bytes()) {
                return Ok(data);
            }
        }
        Err(std::io::Error::other(format!("链四档全不命中：{path}")))
    }

    /// simple 族布局轨运行时（刀E 模型侧挂面；登记态/提交事件序可查）。
    pub fn slot3_layout(&self) -> &SimpleLayoutRuntime {
        &self.slot3_layout
    }

    // ─────────────────────────
    // 动态层（会话驱动·结果状态面，层 4；E-0177 G1/G2 + E-0193 增补节三/四）
    // ─────────────────────────

    /// 快照驱动的 HUD 帧属性更新（证据契约见模块文档层 4；契约表=
    /// [`ENDING_EMISSION`]）。
    ///
    /// 当前承载面（结果状态）：`phase==Ending` ⇒ GameResultDialog 显示位
    /// 在身（`vt+0xd4` 语义=清 +0xb0 位0）；其余相位 ⇒ 隐藏位在身
    /// （`vt+0xd0` 语义=置位）。幂等：同相位快照重复施加结果不变。
    pub fn apply_snapshot(&mut self, snap: &HudSnapshot) {
        self.snapshot = snap.clone();
        self.apply_result_visibility();
    }

    /// 会话驱动便捷入口（快照=对端契约 `GameSession::hud_snapshot`）。
    pub fn update(&mut self, session: &GameSession) {
        self.apply_snapshot(&session.hud_snapshot());
    }

    /// 结果屏显示位读取（模型承载=arena `flags_c` 位0 取反；帧不在场=
    /// false——绑定失败面由报告承载，不猜补）。
    pub fn result_dialog_visible(&self) -> bool {
        self.binding("GameResultDialog")
            .map(|b| self.arena.body(b.frame).flags_c & 1 == 0)
            .unwrap_or(false)
    }

    /// 显隐施加（单一规则：按当前快照相位求值；`vt+0xd4`=清位0 显 /
    /// `vt+0xd0`=置位0 隐——极性定谳 E-0177，位域=+0xb0 & 3 槽9 守卫同源，
    /// 只动位0 不碰位1〔极性定案只钉位0〕）。
    fn apply_result_visibility(&mut self) {
        let shown = matches!(self.snapshot.phase, Phase::Ending);
        if let Some(frame) = self
            .bindings
            .iter()
            .find(|b| b.name == "GameResultDialog")
            .map(|b| b.frame)
        {
            if shown {
                self.arena.body_mut(frame).flags_c &= !1u32;
            } else {
                self.arena.body_mut(frame).flags_c |= 1;
            }
        }
    }

    // ─────────────────────────
    // 动态层·层 4b（按钮级变体面；E-0177 G2 FUN_6f3b3060 消费，2026-11-15）
    // ─────────────────────────

    /// 施加结果码变体（E-0177 G2：`FUN_6f34f2c0` 创建 GOM 后
    /// `FUN_6f3b3040(结果码,0,1,1) → FUN_6f3b3060` switch(p1) 0..3）。
    ///
    /// **结果码=显式外部输入**：原版来源=`FUN_6f1c3360(0)` 返回域逐值未证
    /// （E-0177 未决③）——不进 [`HudSnapshot`]，由调用方显式注入（对齐模块
    /// 边界「动态输入显式外部供给」）。码 ∉0..=3=switch 定义域外（default
    /// 支未在档）→ [`HudVariantError::UnprovenCode`]，状态不变不猜。
    ///
    /// 承载面（映射单一源=glue::gameover，不复制字面量）：
    /// - 三按钮显隐位：[`gameover::variant_visibility`]（Continue/Restart
    ///   按变体旗、Quit 恒显）经 [`gameover::GRD_BUTTONS`] wire 映射到帧名
    ///   （Confirm=Continue/DirectCode=Restart/Cancel=Quit）——极性与
    ///   [`Self::apply_result_visibility`] 同一承载（`vt+0xd4`=清位0 显/
    ///   `vt+0xd0`=置位0 隐，arena `flags_c` 位0）；
    /// - 变体态留存：[`Self::result_variant`]/[`Self::result_button_visibility`]
    ///   /[`Self::result_dialog_height`]（高度=纯值模型输出，**不注入几何**
    ///   ——0-quads 归因纪律：布局写方未证面不伪造）。
    ///
    /// 幂等（同码重复施加同值）；按钮帧不在场（绑定失败面）跳过——报告已
    /// 归因不猜补；与对话框级显隐独立（变体施加不门控相位——原版施加时机=
    /// GOM 创建期，时序由外部输入承载）。
    pub fn apply_result_variant(&mut self, code: u32) -> Result<(), HudVariantError> {
        let Some(v) = gameover::variant(code) else {
            return Err(HudVariantError::UnprovenCode(code));
        };
        let vis = gameover::variant_visibility(v);
        for b in gameover::GRD_BUTTONS {
            let Some(frame) = self.arena.find_child(b.name) else {
                continue; // 绑定失败面由报告承载，不猜补
            };
            if wire_shown(b.wire, vis) {
                self.arena.body_mut(frame).flags_c &= !1u32;
            } else {
                self.arena.body_mut(frame).flags_c |= 1;
            }
        }
        self.result_variant = Some(v);
        Ok(())
    }

    /// 已施加结果码变体（`None`=未施加）。
    pub fn result_variant(&self) -> Option<gameover::Variant> {
        self.result_variant
    }

    /// 三按钮可见性模型输出（=[`gameover::variant_visibility`] 单一源直算；
    /// 未施加=`None`）。
    pub fn result_button_visibility(&self) -> Option<gameover::Visibility> {
        self.result_variant.map(gameover::variant_visibility)
    }

    /// 对话框高度自适应值（E-0177 G2：`FUN_6f0bd7c0((重开+继续)*0.4+0.112)`——
    /// 纯值模型输出，**不注入几何**：FDF 布局写方未证面沿立〔0-quads 归因〕；
    /// 未施加=`None`）。
    pub fn result_dialog_height(&self) -> Option<f32> {
        self.result_variant.map(|v| {
            let vis = gameover::variant_visibility(v);
            gameover::dialog_height(vis.restart_button, vis.continue_button)
        })
    }

    /// 首帧（结构级+布局轨+动态层）：发射集逐帧走查（槽9 序，E-0216）合并
    /// DrawList + 39 名槽3 路由普查 + 发射成员宿主矩形注入（仲裁件②
    /// 裁定「消费」）+ 结果屏动态发射（层 4：显示位在身时
    /// [`ENDING_EMISSION`] 成员追加发射）。发射集外 34 名**不发射**（未决
    /// 沿留①——非「隐藏」，是证据未及：余名归 `FUN_6f1c2a90` 惰建编排面；
    /// GameResultDialog 一名已由动态层承载）。可重复调用（不改 arena 帧拓扑
    /// 与显隐位；`&mut` 仅为布局轨提交与纹理在场核验读档——重复提交同
    /// 矩形/同快照不改生效计数）。
    ///
    /// 时序前置：CGameUI 已构造（lifecycle.ui_built，§13 实测构造发生在装载
    /// 屏期内）；未构造的会话（如 Glue 相位）不发射——空 DrawList + 空发射
    /// 集如实返回（普查/登记计数仍报，布局生效=0）。
    ///
    /// 宿主矩形=资产上下文分辨率（LayoutRect c=[底0, 左0, 顶高, 右宽]，
    /// frameui 顶行在上换算基准）；ui_scale=宽（E-0005 缺省 800；单一尺度=
    /// frameui 选型 6 沿留）。
    ///
    /// 布局轨提交值=宿主矩形四分量（发射根矩形=宿主矩形，E-0216⑤ 与
    /// walk 同值同源——不另造布局参数；E-0209g：+0x44..+0x50 写入方=
    /// 拉取式布局求值，本刀以槽3 提交面承载首帧注入，求值瀑布面沿留）。
    pub fn first_frame(&mut self) -> (DrawList, FirstFrameStats) {
        let host = LayoutRect {
            c: [0.0, 0.0, self.ctx.height as f32, self.ctx.width as f32],
        };
        let scale = self.ctx.width as f32;
        // 普查（纯函数，bind 面事实——与发射门无关）。
        let names: Vec<&'static str> = self.bindings.iter().map(|b| b.name).collect();
        let census = slot3_census(&names);
        let mut list = DrawList::default();
        let mut walked: Vec<&'static str> = Vec::new();
        if self.ui_built {
            for name in FIRST_FRAME_EMISSION {
                // 字段局部借用（bindings/arena/slot3_layout 不相交——布局轨
                // 提交需要 &mut slot3_layout）。
                let Some(b) = self.bindings.iter().find(|b| b.name == *name) else {
                    continue; // 发射集成员绑定失败：frames_failed 已归因，不猜补
                };
                let Some(tree) = b.tree.as_ref() else {
                    // 嵌套声明无独立树（当前发射集无此类；防御性跳过=未决①域内
                    // 嵌套成员的发射须先解所属子树走查面）。
                    continue;
                };
                walked.push(name);
                let sub = walk_screen(&self.arena, tree, b.frame, host, scale, |node| {
                    crate::render::backdrop_background(node).map(str::to_owned)
                });
                merge_draw_list(&mut list, sub);
                // 布局轨提交：发射成员已登记 simple 族布局域 → 首帧宿主矩形
                // 注入（0x6f0bd920 体序模型）；未登记=非 simple 类，不提交。
                if self.slot3_layout.state(b.frame).is_some() {
                    self.slot3_layout.apply_layout_rect(b.frame, host.c);
                }
            }
            // 动态发射（会话驱动·结果状态面，层 4）：GameResultDialog 显示位
            // 在身（Ending 相位 apply_snapshot 已 vt+0xd4 语义清位0）→ 子树
            // 发射（E-0177：原版=GOM 惰建+模态显 one-shot；模型=结构恒在场，
            // 以显示位承载动态面——隐藏位在身时 walk 守卫亦会跳过该子树，
            // 显示位门控与守卫双保险同源）。发射集=ENDING_EMISSION（契约表
            // 单一源）。
            if self.result_dialog_visible() {
                for &name in ENDING_EMISSION {
                    let Some(b) = self.bindings.iter().find(|b| b.name == name) else {
                        continue; // 契约成员绑定失败：报告已归因，不猜补
                    };
                    let Some(tree) = b.tree.as_ref() else {
                        continue; // 嵌套声明无独立树（当前契约集无此类，防御性）
                    };
                    walked.push(name);
                    let sub = walk_screen(&self.arena, tree, b.frame, host, scale, |node| {
                        crate::render::backdrop_background(node).map(str::to_owned)
                    });
                    merge_draw_list(&mut list, sub);
                }
            }
        }
        // 纹理在场核验：链四档直查 → 未中者经裸名解析域回落（E-0183①：
        // FDF 裸名→war3skins.txt 键→皮肤值路径→变体逐个在档检查；域门=
        // ctx.skin）。读出即弃，只做在场性；解析命中记录 (裸名→变体路径)。
        let mut missing_textures = Vec::new();
        let mut skins_resolved: Vec<(String, String)> = Vec::new();
        for path in &list.textures {
            let mut hit = false;
            for (_source, arc) in self.archives.iter_mut() {
                if arc.read_file(&self.crypt, path.as_bytes()).is_ok() {
                    hit = true;
                    break;
                }
            }
            if !hit {
                if let Some(flow) = self.skins.as_mut() {
                    if let crate::assetreg::ResolveOutcome::Hit(value) = flow.resolve(path) {
                        for variant in crate::assetflow::AssetFlow::split_variants(&value) {
                            let mut vhit = false;
                            for (_source, arc) in self.archives.iter_mut() {
                                if arc.read_file(&self.crypt, variant.as_bytes()).is_ok() {
                                    vhit = true;
                                    break;
                                }
                            }
                            if vhit {
                                skins_resolved.push((path.clone(), variant.to_string()));
                                hit = true;
                                break;
                            }
                        }
                    }
                }
            }
            if !hit {
                missing_textures.push(path.clone());
            }
        }
        // 解析命中重映射：DrawList 纹理表的裸名条目替换为解析路径（消费者
        // 〔渲染层〕拿到即真实资产路径；quad.texture 下标随重建保持指向，
        // 重映射后再去重——merge_draw_list 同形语义）。未解析条目原样保留
        // （缺失面由 missing_textures 承载）。
        if !skins_resolved.is_empty() {
            let mut new_textures: Vec<String> = Vec::with_capacity(list.textures.len());
            let mut index_map: Vec<u32> = Vec::with_capacity(list.textures.len());
            for path in &list.textures {
                let resolved = skins_resolved
                    .iter()
                    .find(|(k, _)| k == path)
                    .map(|(_, v)| v.clone())
                    .unwrap_or_else(|| path.clone());
                if let Some(pos) = new_textures.iter().position(|p| p == &resolved) {
                    index_map.push(pos as u32);
                } else {
                    index_map.push(new_textures.len() as u32);
                    new_textures.push(resolved);
                }
            }
            for q in list.quads.iter_mut() {
                q.texture = index_map[q.texture as usize];
            }
            list.textures = new_textures;
        }
        // 生效域计数：登记面（ctor 形状）与生效面（已提交=+0x54 置位）。
        let layout_registered = self
            .bindings
            .iter()
            .filter(|b| self.slot3_layout.state(b.frame).is_some())
            .count();
        let layout_effective = self
            .bindings
            .iter()
            .filter(|b| self.slot3_layout.state(b.frame).is_some_and(|s| s.valid))
            .count();
        let stats = FirstFrameStats {
            phase: Some(self.snapshot.phase),
            screen_enum: Some(self.snapshot.screen_enum),
            ui_built: self.ui_built,
            emission: walked,
            bound_frames: self.bindings.len(),
            arena_frames: self.report.arena_frames,
            quads: list.quads.len(),
            textures: list.textures.clone(),
            missing_textures,
            skins_resolved,
            slot3: census,
            layout_registered,
            layout_effective,
            result_dialog_visible: self.result_dialog_visible(),
            result_variant: self.result_variant,
        };
        (list, stats)
    }
}

/// 按钮接线→变体可见性分量（E-0177 GRD 三绑定 wire 语义：Confirm=Continue
/// 旗/DirectCode=Restart 旗/Cancel=Quit 恒显——表单一源
/// =[`gameover::GRD_BUTTONS`]，本映射为 wire 枚举上的穷尽 match）。
fn wire_shown(wire: ButtonWire, vis: gameover::Visibility) -> bool {
    match wire {
        ButtonWire::Confirm => vis.continue_button,
        ButtonWire::DirectCode(_) => vis.restart_button,
        ButtonWire::Cancel => vis.quit_button,
    }
}

/// 结果码变体施加错误（层 4b）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudVariantError {
    /// 结果码 ∉ 0..=3：`FUN_6f3b3060` switch(p1) 定义域外（default 支未在档；
    /// 码产生方 `FUN_6f1c3360` 返回域未证=E-0177 未决③）——不猜，状态不变。
    UnprovenCode(u32),
}

impl std::fmt::Display for HudVariantError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnprovenCode(code) => {
                write!(
                    f,
                    "结果码 {code} 超变体定义域 0..=3（E-0177 未决③：产生方返回域未证）"
                )
            }
        }
    }
}

impl std::error::Error for HudVariantError {}

/// 合并 DrawList（quads 顺序拼接=发射集序；纹理表去重、下标重映射）。
fn merge_draw_list(into: &mut DrawList, from: DrawList) {
    let mut remap = Vec::with_capacity(from.textures.len());
    for (i, path) in from.textures.iter().enumerate() {
        let index = match into.textures.iter().position(|p| p == path) {
            Some(i) => i as u32,
            None => {
                into.textures.push(path.clone());
                into.texture_flags
                    .push(from.texture_flags.get(i).copied().unwrap_or(0x11));
                (into.textures.len() - 1) as u32
            }
        };
        remap.push(index);
    }
    for mut quad in from.quads {
        quad.texture = remap[quad.texture as usize];
        into.quads.push(quad);
    }
}

/// DefNode 投影建帧计数（Layer 折叠后：fdf_kind=Some 的节点数）。
fn count_def_frames(node: &DefNode) -> usize {
    let self_count = usize::from(node.fdf_kind.is_some());
    self_count + node.children.iter().map(count_def_frames).sum::<usize>()
}

/// arena 运行时子树帧计数（含自身；LAYERNODE 子链递归）。
fn count_subtree(arena: &FrameArena, id: FrameId) -> usize {
    1 + arena
        .children(id)
        .into_iter()
        .map(|c| count_subtree(arena, c))
        .sum::<usize>()
}

#[cfg(test)]
mod tests;
