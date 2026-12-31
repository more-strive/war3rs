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
//!   - **DrawList 预期（2026-11-15 刀C 起解锁——此前 0-quad 归因档见
//!     e0209 消费注记四/五）**：Ending=发射集含该成员且子树**出纹理 quad**
//!     ——e0209 消费注记五 定谳的可修口径五条已落码：
//!     机制①②③（bind 期 ctor 模拟）＝DIALOG 内建背板帧几何（bd750
//!     SetAllPoints 宿主）承载 [`apply_dialog_backdrop_mechanism`]——被
//!     `DialogBackdrop` 属性点名的子定义不产独立运行帧（绑定趟 consumed+
//!     实例化趟跳过），模型等价承载=该子节点布局置 set_all_points（父=
//!     对话框根）→ 求值得根矩形 → 纹理/九宫属性（属性面早就在节点上）即
//!     出 quad；机制④＝发射根矩形 [`ENDING_ROOT_ANCHOR`] 契约（Width/
//!     Height×scale + slot55 居中锚〔`FUN_6f0bd8a0(4,this+0xb4,4,0,0.05f,1)`，
//!     e0177 增补 asm 定谳——y 偏移 0x3d4ccccd=0.05f 勘正 0.108f〕+变体高度
//!     自适应 `FUN_6f0bd7c0((重开+继续)*0.4+0.112)`）；walk px 基=对话框
//!     矩形，发射后 [`translate_to_host`] 平移回屏坐标系。非 Ending=发射集
//!     回到 ctor 四帧+隐藏位在身（动态成员不发射）。
//!   **暂停状态不消费**（显式注记）：E-0213 面②宿主=命令对发射+媒体停+
//!     `CGameUI+0x25c` 旗写，暂停→HUD 帧属性无直证链（SuspendDialog 族=
//!     玩家离场路驱动非暂停旗驱动）——不猜。
//! 5. **世界数据接线层（层 5，2026-11-16 P2 HUD 数据接线刀）**：
//!   [`HudRuntime::apply_world`] 把真实 [`crate::world_state::WorldStateSnapshot`]
//!   ×[`crate::world_prelude::EntitySnapshot`]（实体仓）投影为
//!   [`HudWorldData`]（选择集实体面+时钟读数）落账，返回 [`HudDelta`]
//!   （增量差分——相位/屏/暂停/退出/时钟/选择集逐字段）。六面元素契约
//!   （单位面板/血条/选择框/资源栏/技能栏/提示↔帧域+数据源未证清单）
//!   =[`ELEMENT_CONTRACTS`] 单一源。**单一数据源不变式**：世界数据只在
//!   本运行时落账，HUD 帧态与 RenderFrame HUD pass 的 DrawList 均出自
//!   [`Self::first_frame`]；会话域字段仍经 [`Self::apply_snapshot`] 单通道
//!   施加（`apply_world` 内部路由不并轨）。数值纪律：无已证数据源域的
//!   元素（资源栏/技能栏/提示）与未证写方（面板切换/血条帧槽）只登记
//!   Pending，不产数值不进 DrawList。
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
//!   会话编排刀。**CinematicPanel ctor 期隐藏（2026-12-12 WORLD-BLANK
//!   定因窗，零新 REA job）**：CGameUI ctor 建帧站 0x6f34b3aa 之后随即对帧
//!   对象虚调 `vt+0xd0`（槽52=隐藏，E-0177 极性定谳；站点 0x6f34b3f0，
//!   权威表=[`crate::hudframes::CGAMEUI_CTOR_HIDE`]）——bind 期按
//!   [`FIRST_FRAME_CTOR_HIDDEN`] 置隐藏位，首帧零 quad（此前无条件发射
//!   两套过场黑边九宫 18 quad 盖满全屏＝用户报「进入游戏主界面什么内容
//!   都没有显示出来」的 HUD 侧定因）；**显示触发源（过场模式族）未取证**
//!   ＝只留显式输入面 [`HudRuntime::apply_cinematic_visibility`]，产品
//!   路径零调用点、不自发展示。
//! ② 运行期数值面——**资源数字已接（层 6，2026-11-17 E-0255 §3 消费刀）**：
//!   gold/lumber 读数站模型面=[`resources::resource_readout`]（值源=玩家状态
//!   域 ×10 编码值表 /10 读侧，W1-B 资源域对接=`script_runtime::tick_exec`
//!   `player_states` 值表；~~cover=零 FDF 帧名全代码建帧故无帧写方~~——
//!   E-0333 勘注：资源条四站盖是代码建帧，文本帧在条 `+0x124..+0x130`，
//!   写方已证）。**E-0333 消费（2026-12-05 HUD-W，契约 H1–H9）**：四读数站
//!   （gold/lumber/food/upkeep）文本与色值写方全集落
//!   [`resources::stations`]（门＝本机容器 OBSERVER 格，格式 `%u`／`%u/%u`），
//!   刷新链／联盟槽／悬停／四态背板／文本状态色见 [`resources`] 各子模块；
//!   **屏上文本发射仍无帧域承载（E-0209 沿留）——只落模型不造帧**。
//!   单位面板内容/技能/战斗规则仍任务范围外；
//!   动态层（层 4）只承载**快照可驱动**字段（相位）。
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
//! ⑨ ~~结果屏按钮级变体输入缺失~~ **已接（层 4b，2026-11-15）+值域定谳升级
//!   （层 4c，2026-11-17 E-0255 §2 消费刀）**：E-0177 G2 文案/按钮变体
//!   `FUN_6f3b3060`（结果码 0..3 → Continue/Restart 显隐、Quit 恒显、高度
//!   自适应）——静态映射单一源=glue::gameover（`variant`/`variant_visibility`/
//!   `dialog_height`），HUD 侧经 [`HudRuntime::apply_result_variant`] 承载
//!   （wire 映射=GRD_BUTTONS 单一源）。**E-0255 §2 定谳升级**：结果码=[本机
//!   槽 AGILE 域节点+0x78] 原值、值域 {0,1,2,3}（0=Continue/1=Restart/
//!   2=两者/3=仅 Quit）、`FUN_6f1c3360` 真形=48B 除数形（勘误 E-0231/E-0196
//!   旧读法；**E-0333 K1 再勘注**：取格后 idx∈{1,2} 再 `/10`、其余原值——
//!   [`resources::read_chain`]；读数站门＝OBSERVER 格非结果码〔K3〕）
//!   ——投影入口=[`HudRuntime::apply_result_code`]（值域门+缓存站
//!   模型 [`CGameUI+0x3bc]+0x230+变体链）；值源=资源域值表 state 0 原值读
//!   （[`resources::game_result_code`]；JASS `SetPlayerState(p,0,v)`=已证
//!   写方 E-0245+E-0255 §2 对称闭合；引擎侧 ≥3 直接写站=写方收窄沿留①
//!   仍显式外部供给不猜产生时机）。沿留：按钮标签键域查（`FUN_6f0b2470`）
//!   与 GameResultText SetText 文案内容未证不注入；高度值刀C 起驱动发射根
//!   矩形（`FUN_6f0bd7c0` 尺度 setter 写对话框高度——运行期写方已定谳，
//!   e0209 注记五④），FDF 布局声明面仍不伪造。

use std::path::PathBuf;

use crate::fdf::cframe::{def_node_from_tree, DefNode, FrameArena, FrameId};
use crate::fdf::dfa::Dfa;
use crate::fdf::layout::{LayoutRect, UiScale};
use crate::fdf::tree::TreeCompiler;
use crate::fdf::value::ValueFaces;
use crate::game_session::{GameSession, HudSnapshot};
use crate::glue::gameover::{self, ButtonWire};
use crate::glue::ingame::Phase;
use crate::hudframes::{
    route_slot3, SimpleLayoutRuntime, Slot3Action, Slot3EventRuntime, Slot3FrameSlot, Slot3Outcome,
    Slot3Payload, Slot3Route, ENDING_EMISSION,
};
use crate::mpq::{Archive, CryptTable};
use crate::pe::PeImage;
use crate::render::frameui::{walk_screen_with_widgets_xy, DrawList};

// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::game_hud::* 经 re-export 路径零变） =====

pub mod backdrop;
pub mod context;
pub mod data;
pub mod emission;
pub mod minimap;
pub mod portrait;
pub mod portrait_face;
pub mod resources;
pub mod selection;
pub mod selection_info;
/// 会话 HUD 发射面（HudSessionLink／domain_snapshot／EmissionInputs；
/// 2026-12-28 O-4 由 bin/game_client 迁入 lib）。
pub mod session_hud;
pub mod simple_render;
pub mod stats;

/// `'AUnP'` 记录创建链五站（增补（HUD-EV7）契约 G2；HUD-W8 消费，
/// 2026-12-08——InstanceGenerator 模板供给对位）。
pub mod aunp_factory;
/// 命令卡按钮记录绑定链（E-0335 增补（HUD-PRESENT-EV）面 B；R340 消费，
/// 2026-12-14——vt 30 dword 全表钉＋绑定/解绑/清帧逐句门序）。
pub mod cmdbar_bind;
pub mod cmdbar_icon;
pub mod cmdbar_assembly;
pub mod cmdbar_emit_chain;
pub mod cmdbar_emit_core;
/// 通用命令卡计划面（CMD-CARD-W 2026-12-22：能力源→十二格计划纯函数，
/// 能量圈/非销售单位通用绑定数据面）。
pub mod cmdbar_cards;
mod cmdbar_movement;

/// 载货占用界面 COccupUI/COccupGrid 纯核（E-0264 增补八/九/十；COCCUP-W 消费，2026-12-16——slot28 六门与钳制锚定＋COccupGrid 点亮/增容几何＋载货实例两算法＋'Adro' 落点规则）。
pub mod coccup;
/// fdf 帧名工厂注册/查找/实例化链＋资源栏矩形缺省面（增补（HUD-EV7）
/// 契约 G3；HUD-W8 消费，2026-12-08——双表精化＋屏上锚负结论承载）。
pub mod frame_chain;
/// CFrame 槽14 事件派发机械（增补（HUD-EV7）契约 G1；HUD-W8 消费，
/// 2026-12-08——单帧派发/树走查两进入形＋thunk 带三形）。
pub mod frame_slot14;
/// 深体 FUN_6f3655d0 结构面（增补（HUD-EV7）契约 G4；HUD-W8 消费，
/// 2026-12-08——七表惰初始化＋网格查询族＋四路派发＋结果 {1,2,3}）。
pub mod panel_ctrl;
pub mod simple_button;
/// CSimpleStatusBar ctor 常量与 COccupUI 池归属（E-0264 增补六面 D；R340
/// 消费，2026-12-14——100.0f/50.0f 位型钉＋池归属定谳登记面）。
pub mod statusbar;
/// tip 提示域链（E-0333 增补（HUD-TIP-EV63）契约 ①；HUD-TIP-W 消费，2026-12-14——getter 子生/普通惰取/离开面/getter 分支/war3skins 语料表）。
pub mod tip_chain;
/// UpperButtonBar 构造带＋显帧原语＋按钮路由（E-0209 增补面 C；R340 消费，
/// 2026-12-14——双表钉＋域帧槽切换器逐句＋case 表）。
pub mod upper_buttonbar;
pub mod cine_gate;

pub use context::*;
pub use data::*;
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

/// 首帧发射集内的 **ctor 期初始隐藏成员**（CGameUI ctor 体序内直建后随即
/// `vt+0xd0` 隐藏——权威表=[`crate::hudframes::CGAMEUI_CTOR_HIDE`]，本表=
/// 该表 ∩ [`FIRST_FRAME_EMISSION`]，模块单测钉互证）。模型承载=bind 期置
/// arena `flags_c` 位0（E-0177 极性：`vt+0xd0`=置位隐；槽9 守卫 `&3!=0`
/// 跳过整棵子树——与层 4 结果屏隐藏位同一承载），首帧零 quad。
pub const FIRST_FRAME_CTOR_HIDDEN: &[&str] = &["CinematicPanel"];

/// 槽3 路由普查实参（evt=0）：**仅轨道分类输入**——SimpleFamily/GroupShared
/// 两类结果与 evt 无关（刀E 路由闭合测试钉定）；Own 类 evt 相关臂不构成
/// 事件时序断言（首帧无已证事件生产方），臂级计数另走已证 case 臂
/// （[`slot3_dispatch`] 表行=证明在档的分发位）逐臂路由。
pub(crate) const SLOT3_CENSUS_EVT: u32 = 0;

/// Ending 动态发射根矩形锚契约（e0209 消费注记五 机制④；刀C）：
/// `(成员名, slot55 居中锚 y 偏移)`——GameResultDialog slot55 `FUN_6f395940`
/// 头段 asm 定谳（e0177 增补）：`bd8a0(own+0xb4, slot=4 中心, relative=
/// CGameUI+0xb4 中心, id=4, x=0, y=0x3d4ccccd=0.05f, inv=1)`——own 中心 ↔
/// 宿主中心 + (0, 0.05f)（E-0222③ y 原样写入零符号变换）。**锚值为逐对话框
/// slot55 证据**（其余 DIALOG 的锚未投取证）——表只录 asm 钉定成员；表外
/// 成员沿宿主矩形发射（既有通例，不猜锚值）。
pub const ENDING_ROOT_ANCHOR: &[(&str, f32)] = &[("GameResultDialog", 0.05)];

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
    esc_backdrop: Option<(crate::fdf::tree::FrameTree, FrameId)>,
    upper_multiplayer: bool,
    upper_skin: upper_skin::UpperSkin,
    indicator: time_indicator::Indicator,
    quest_view: upper_dialog::QuestView,
    report: HudBindReport,
    /// simple 族布局轨运行时（刀E 模型承载：19 名布局域登记+发射成员
    /// 提交；仲裁件②裁定「消费」）。
    slot3_layout: SimpleLayoutRuntime,
    /// 槽3 本类事件派发运行期（E-0209③/刀17/G 增补消费；帧槽按偏移键控，
    /// 仅 slot55 命名帧在 bind 期按名绑定，原始帧留空不猜）。
    slot3_events: Slot3EventRuntime,
    /// 结果屏按钮级变体态（层 4b；`None`=未施加——结果码=显式外部输入，
    /// 见 [`Self::apply_result_variant`]）。GOM/对话框一次性生命周期——
    /// 施加后留存至下次施加（无复位证据，不猜复位）。
    result_variant: Option<gameover::Variant>,
    /// 结果码会话缓存（层 4c；E-0255 §2 缓存站模型：`FUN_6f3618f0`→
    /// `[CGameUI+0x3bc]+0x230` 写=[本机槽域节点+0x78] 原值——`None`=未施加）。
    result_code_cache: Option<i32>,
    /// 世界数据态（层 5；`None`=尚未施加世界快照——bind 期不产世界面，
    /// 由调用方 [`Self::apply_world`] 首账）。
    world: Option<HudWorldData>,
    /// 选中态呈现运行期（CInfoBar Detail 七槽＋命令栏十二格；由
    /// [`Self::apply_world`] 同步，E-0333 2026-12-17 消费窗）。
    selection: selection::SelectionRuntime,
    builtin_commands: Vec<(usize, cmdbar_cards::CardCell)>,
    /// 覆盖序在场档案（供纹理在场核验；序=查找序）。
    archives: Vec<(String, Archive)>,
    crypt: CryptTable,
    /// 裸名纹理解析域（war3skins.txt 装载产物；`None`=生效档缺
    /// UI\war3skins.txt——裸名保持缺失上报）。E-0183① 消费。
    skins: Option<crate::assetflow::AssetFlow>,
    /// 纹理在场核验缓存（路径→核验结果）。`archives`/`skins` 自 bind 后
    /// 不再变更（归档与皮肤域是绑定期只读面），故同一路径的「四档直查
    /// 命中／皮肤域解析落点／缺失」结论在运行期稳定；缓存使 `first_frame*`
    /// 每帧走查不再重复读取并解压整张纹理（原版纹理注册表 E-0223
    /// `FUN_6f197450` 同属「一次注册、按名取用」的缓存语义）。
    texture_presence: std::collections::HashMap<String, TexturePresence>,
    /// 纹理在场核验的归档读取尝试次数（命中/未中逐档计数；缓存命中不增）。
    /// 用于诊断与回归钉定「重复首帧不再读档」。
    texture_verify_reads: u64,
}

/// 纹理在场核验结论（`first_frame_with_controls` 逐帧走查只查缓存）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TexturePresence {
    /// 覆盖序四档直查命中（原路径即真实资产路径）。
    Direct,
    /// 裸名经皮肤域解析命中，值为完成后的变体路径（重映射目标）。
    Resolved(String),
    /// 四档与皮肤域（含变体）均未命中（保持缺失上报）。
    Missing,
}

// ── 子模块注记：HudRuntime 的绑定族、对局结果对话框族与首帧装配以分文件 impl 承载；资源链常量、结构体、访问器、槽3 桥与自由辅助函数留根 ──
mod bind;
pub mod esc_menu;
pub mod first_frame;
mod result_dialog;
mod upper_button_draw;
mod upper_skin;
pub mod time_indicator;
mod upper_dialog;
pub use upper_dialog::UpperDialog;
pub use upper_button_draw::UpperButtonInput;

impl HudRuntime {
    /// Installed command profiles for movement orders supported by the local runtime.
    pub fn builtin_commands(&self) -> &[(usize, cmdbar_cards::CardCell)] {
        &self.builtin_commands
    }

    /// 资产上下文及当前 HUD 视口。
    pub fn asset_context(&self) -> &HudAssetContext {
        &self.ctx
    }

    /// 同步有效客户区。最小化时保留最近的可绘制尺寸。
    pub fn resize_viewport(&mut self, width: u32, height: u32) {
        if width != 0 && height != 0 {
            self.ctx.width = width;
            self.ctx.height = height;
        }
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
    /// 纹理在场核验累计读档次数（缓存命中不增加；回归钉定用）。
    pub fn texture_verify_reads(&self) -> u64 {
        self.texture_verify_reads
    }

    pub fn read_texture_bytes(&mut self, path: &str) -> std::io::Result<Vec<u8>> {
        for (_source, arc) in self.archives.iter_mut() {
            if let Ok(data) = arc.read_file(&self.crypt, path.as_bytes()) {
                return Ok(data);
            }
        }
        Err(std::io::Error::other(format!("链四档全不命中：{path}")))
    }

    /// 读档案文件原始字节（链首中=覆盖序；泛化读面——纹理域见
    /// [`Self::read_texture_bytes`]；HUD-EMIT-W R342 消费＝字体域
    /// `Fonts\\*.ttf` 供给，menuflow 装配核
    /// `assemble_font_reads` 读取闭包注入）。
    pub fn read_bytes(&mut self, path: &str) -> std::io::Result<Vec<u8>> {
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
    // 槽3 事件派发（E-0209③/刀17/G 增补消费；2026-11-16）
    // ─────────────────────────

    /// 槽3 事件运行期（绑定/状态/动作留痕）。
    pub fn slot3_events(&self) -> &Slot3EventRuntime {
        &self.slot3_events
    }

    /// 槽3 副作用状态快照。
    pub fn slot3_event_state(&self) -> &crate::hudframes::Slot3EventState {
        self.slot3_events.state()
    }

    /// 原始偏移帧显式绑定（无命名帧——如 Timer +0x198、Log +0x168——由
    /// 调用方持帧喂入；不按名猜绑）。
    pub fn bind_slot3_frame(&mut self, slot: Slot3FrameSlot, frame: FrameId) {
        self.slot3_events.bind(slot, frame);
    }

    pub fn bind_slot3_frame_by_name(&mut self, slot: Slot3FrameSlot, name: &str) -> bool {
        match self.arena.find_child(name) {
            Some(frame) => {
                self.slot3_events.bind(slot, frame);
                true
            }
            None => false,
        }
    }

    /// Alliance 外部读数注入（金/木累加十分位 + 双源值）。
    pub fn seed_slot3_alliance(
        &mut self,
        gold_acc: i32,
        lumber_acc: i32,
        source_a: i32,
        source_b: i32,
    ) {
        self.slot3_events
            .seed_alliance(gold_acc, lumber_acc, source_a, source_b);
    }

    /// Timer 剩余秒注入（+0x19c 初值）。
    pub fn seed_slot3_timer(&mut self, remaining: f32) {
        self.slot3_events.seed_timer(remaining);
    }

    /// 槽3 事件派发：运行期求动作 → 显隐动作落 arena `flags_c` 位0
    /// （`vt+0xd0`=置位隐 / `vt+0xd4`=清位显，E-0177 极性）。其余动作
    /// 只留痕（被调体语义未证者记 pending，不伪造执行）。
    pub fn dispatch_slot3(&mut self, name: &str, evt: u32, payload: &Slot3Payload) -> Slot3Outcome {
        let outcome = self.slot3_events.dispatch(name, evt, payload);
        for action in outcome.actions() {
            if let Slot3Action::FrameVisibility { frame, shown } = action {
                if !self.arena.alive(*frame) {
                    continue;
                }
                if *shown {
                    self.arena.body_mut(*frame).flags_c &= !1u32;
                } else {
                    self.arena.body_mut(*frame).flags_c |= 1;
                }
            }
        }
        outcome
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

    // ─────────────────────────
    // ctor 期初始隐藏成员（CGameUI ctor 直建后随即 vt+0xd0；2026-12-12
    // WORLD-BLANK 定因窗——权威表 hudframes::CGAMEUI_CTOR_HIDE）
    // ─────────────────────────

    /// ctor 期初始隐藏施加（bind 期一次）：[`FIRST_FRAME_CTOR_HIDDEN`] 成员
    /// 根帧置 `flags_c` 位0（`vt+0xd0` 隐藏语义；槽9 守卫 `&3!=0` 跳过整棵
    /// 子树）。幂等（置位）；成员绑定失败（报告已归因）跳过不猜补。
    fn apply_ctor_hidden_visibility(&mut self) {
        for &name in FIRST_FRAME_CTOR_HIDDEN {
            if let Some(frame) = self
                .bindings
                .iter()
                .find(|b| b.name == name)
                .map(|b| b.frame)
            {
                self.arena.body_mut(frame).flags_c |= 1;
            }
        }
    }

    /// CinematicPanel 显示位读取（模型承载=根帧 `flags_c` 位0 取反；帧不在场=
    /// false——绑定失败面由报告承载，不猜补）。ctor 初值＝隐藏
    /// （[`FIRST_FRAME_CTOR_HIDDEN`]）。
    pub fn cinematic_panel_visible(&self) -> bool {
        self.binding("CinematicPanel")
            .map(|b| self.arena.body(b.frame).flags_c & 1 == 0)
            .unwrap_or(false)
    }

    /// CinematicPanel 显隐**显式输入面**（引擎原语：`shown`＝`vt+0xd4` 清位0
    /// 显／否则 `vt+0xd0` 置位0 隐——E-0177 极性，与结果屏同一承载）。
    ///
    /// **触发源未取证**：原版显示面（过场模式族）的触发链不在库，本模型不
    /// 自发展示；产品路径零调用点（首帧恒 ctor 隐藏态）。本入口供显式输入
    /// 承载与结构验收（面板九宫/裸名皮肤解析面的发射结构钉值由套件以显式
    /// 显示态驱动）——非运行期行为声明。幂等。
    pub fn apply_cinematic_visibility(&mut self, shown: bool) {
        if let Some(frame) = self
            .bindings
            .iter()
            .find(|b| b.name == "CinematicPanel")
            .map(|b| b.frame)
        {
            let flags = &mut self.arena.body_mut(frame).flags_c;
            if shown {
                *flags &= !1u32;
            } else {
                *flags |= 1;
            }
        }
    }

    /// HUD 显隐四态发射门消费（E-0328 增补四③＋极性裁定 2026-12-19 R556＝
    /// E-0246 批 u SEQ_6f356480 逐站机器读数——`CinematicUiState.
    /// interface_state` `[CGameUI+0x180]` 四态到发射面的门控：
    /// 3=hidden→CinematicPanel 显〔引擎隐藏支 `vt+0xd4`〕、4=shown→隐
    /// 〔显示支 `vt+0xd0`〕、0=引擎默认未证与 1/2=补间中态→不动〔补间完成
    /// 迁移另走 [`Self::apply_fade_complete`]——完成链 R558 已闭〕）。
    /// 唯一已证映射显隐面=
    /// CinematicPanel（帧槽偏移到帧名映射未证＝其余帧面不推断——
    /// journal 面见 [`cine_gate::show_interface_ops`]）。幂等。
    pub fn apply_interface_state_gate(
        &mut self,
        ui: &crate::world_runtime::misc_ui_flow::CinematicUiState,
    ) -> (crate::game_hud::cine_gate::FirstFrameGate, &'static str) {
        let (gate, why) = crate::game_hud::cine_gate::gate_first_frame(ui.interface_state);
        match gate {
            crate::game_hud::cine_gate::FirstFrameGate::Emit => self.apply_cinematic_visibility(true),
            crate::game_hud::cine_gate::FirstFrameGate::Suppress => {
                self.apply_cinematic_visibility(false);
            }
            _ => {}
        }
        (gate, why)
    }

    /// 补间完成链消费（E-0328 增补三十七 E3 闭链·R561 落码）：CFadeTimer
    /// tick 超时→收尾终值施写→完成事件→id0x1e 桩（态写回 2→4/其余→3·
    /// panel_gate 帧 alpha≠0xff→施隐）。触发时机=补间完成事件（显式输入
    /// 驱动——引擎 tick 分派机 `FUN_6f057d50` 桶循环＝timer 域沿留，产品
    /// 不自建时钟）。`ui` 为显式输入（态写回落记录面）；`frame_alpha` 为
    /// 收尾终值施写后的帧 alpha 字节（终值 0xff/0 钉死·见
    /// `cine_gate::FadeTweenRecord::finish_alpha`）。返（写回态, 是否施隐）。
    pub fn apply_fade_complete(
        &mut self,
        ui: &mut crate::world_runtime::misc_ui_flow::CinematicUiState,
        frame_alpha: u8,
    ) -> (i32, bool) {
        let outcome = crate::game_hud::cine_gate::event30_stub(ui, frame_alpha);
        if outcome.panel_hidden_applied {
            self.apply_cinematic_visibility(false);
        }
        (outcome.state_written, outcome.panel_hidden_applied)
    }

    // ─────────────────────────
    // 世界数据接线层（层 5，2026-11-16 P2 HUD 数据接线刀）
    // ─────────────────────────

    /// 世界快照施加（层 5 单一入口）：把真实
    /// [`crate::world_state::WorldStateSnapshot`] ×实体仓投影为
    /// [`HudWorldData`] 落账 + 增量差分（[`HudDelta`]）。
    ///
    /// 单一数据源不变式：会话域字段（`snapshot.hud`）经
    /// [`Self::apply_snapshot`] 同一通道施加（层 4 动态层求值随之发生，
    /// 不并轨）；世界域字段（选择集/时钟）只落 [`Self::world_data`]
    /// （本运行时=HUD 与 RenderFrame HUD pass 的共同上游）。幂等：同数据
    /// 重施加=空差分。绘制阶段从最新选集读取空选遮盖的显示状态。
    ///
    /// `entities=None`（未装配前置快照）时选择集全部入
    /// [`HudWorldData::unresolved_selection`]（结构化缺席不猜）。
    pub fn apply_world(
        &mut self,
        snapshot: &crate::world_state::WorldStateSnapshot,
        entities: Option<&crate::world_prelude::EntitySnapshot>,
    ) -> HudDelta {
        let new = world_data(snapshot, entities);
        // 差分基线先取（快照基线=在身会话快照；世界基线=前账，首施加 None）。
        let delta = diff_world(
            Some(&self.snapshot),
            self.world.as_ref(),
            &snapshot.hud,
            &new,
        );
        // 会话域单通道施加（层 4 求值内联）。
        self.apply_snapshot(&snapshot.hud);
        self.world = Some(new);
        self.sync_selection_state();
        delta
    }

    /// 世界数据态（层 5 落账面；`None`=尚未施加世界快照）。
    pub fn world_data(&self) -> Option<&HudWorldData> {
        self.world.as_ref()
    }

    /// 结果屏显示位读取（模型承载=arena `flags_c` 位0 取反；帧不在场=
    /// false——绑定失败面由报告承载，不猜补）。
    pub fn result_dialog_visible(&self) -> bool {
        self.binding("GameResultDialog")
            .map(|b| self.arena.body(b.frame).flags_c & 1 == 0)
            .unwrap_or(false)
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

/// 纹理解析器（walk_screen 统一实参：定义节点 → BackdropBackground 裸名／
/// CSimpleTexture 面裸名〔CAM-CONSOLE 2026-12-12：File 三读器接入——
/// ConsoleUI/ResourceBar/UpperButtonBar Texture 语句面，CAM-EV3 ⑦ 语料定谳；
/// 裸名→war3skins 解析仍走既有重映射层〕）。
fn bg_resolver(node: &crate::fdf::tree::Node) -> Option<String> {
    crate::render::backdrop_background(node)
        .or_else(|| crate::render::frameui::texture_face_file(node))
        .map(str::to_owned)
}

/// 子 DrawList px 坐标系回平移（walk px 基=传入 host 参数——对话框矩形发射
/// 的 dst 平移回屏系；dx=左差、dy=顶差，[`crate::render::frameui`] 的
/// `layout_to_px` 轴换算互逆推导）。
fn translate_to_host(list: &mut DrawList, from: &LayoutRect, to: &LayoutRect) {
    let dx = from.c[1] - to.c[1];
    let dy = to.c[2] - from.c[2];
    for q in &mut list.quads {
        q.dst[0] += dx;
        q.dst[1] += dy;
        q.dst[2] += dx;
        q.dst[3] += dy;
    }
}

/// DIALOG `DialogBackdrop` 属性值读取（framedef 0x153=t20 串属性只落定义侧；
/// [`crate::render::frameui::control_backdrop`] 同型访问器）。
fn dialog_backdrop_name(root: &crate::fdf::tree::Node) -> Option<String> {
    let crate::fdf::tree::NodeKind::Frame { frame_type } = &root.kind else {
        return None;
    };
    if frame_type != "DIALOG" {
        return None;
    }
    root.properties
        .iter()
        .find(|p| p.name == "DialogBackdrop")
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            crate::fdf::Value::Str(s) => Some(s.clone()),
            _ => None,
        })
}

/// DIALOG 背板机制施加（机制①②③，e0209 消费注记五 定谳；bind 期=ctor
/// 模拟）：CDialog ctor 内建背板帧 + `FUN_6f0bd750(背板+0xb4, 对话框+0xb4,1)`
/// =SetAllPoints 填满对话框——被 `DialogBackdrop` 属性点名的子定义**不产
/// 独立运行帧**（绑定趟 consumed+实例化趟跳过=机制①），其纹理/九宫属性
/// 施加到内建背板帧（机制③，属性面已在节点）。模型等价承载=把该子节点
/// 布局置 `set_all_points`（父=对话框根→求值得根矩形=机制②几何）。
///
/// 门：仅当点名子节点为根直接子且**零布局输入**（points/set_all_points/
/// width/height 全空——语料不变量「DIALOG 背板子帧无布局输入」，86 档
/// 20/20）；既有布局输入者不覆写（未证形态不碰）。返回施加数（审计面）。
fn apply_dialog_backdrop_mechanism(bindings: &mut [HudFrameBinding]) -> usize {
    let mut applied = 0;
    for b in bindings.iter_mut() {
        let Some(tree) = b.tree.as_mut() else {
            continue; // 嵌套声明无独立树（CDialog 族均为顶层声明）
        };
        let root_id = tree.root();
        let Some(name) = tree.node(root_id).and_then(dialog_backdrop_name) else {
            continue;
        };
        let target = tree
            .nodes()
            .iter()
            .find(|n| {
                n.name.as_deref() == Some(name.as_str())
                    && n.parent == Some(root_id)
                    && n.layout.points.is_empty()
                    && !n.layout.set_all_points
                    && n.layout.width.is_none()
                    && n.layout.height.is_none()
            })
            .map(|n| n.id);
        let Some(id) = target else {
            continue;
        };
        tree.node_mut(id)
            .expect("目标节点刚扫描在树")
            .layout
            .set_all_points = true;
        applied += 1;
    }
    applied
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

/// 合并 DrawList（quads 顺序拼接=发射集序；纹理表去重、下标重映射，
/// `texture_flags` 与 `texture_modes` 同下标随表——HUD-CONSOLEFIX 2026-12-14
/// R329 补齐 `texture_modes` 随表，防 ALPHAKEY/BLEND/ADD 在合并后退化为 0）。
fn merge_draw_list(into: &mut DrawList, from: DrawList) {
    if into.texture_flags.len() < into.textures.len() {
        into.texture_flags.resize(into.textures.len(), 0x11);
    }
    if into.texture_modes.len() < into.textures.len() {
        into.texture_modes.resize(into.textures.len(), 0);
    }
    let mut remap = Vec::with_capacity(from.textures.len());
    for (i, path) in from.textures.iter().enumerate() {
        let index = match into.textures.iter().position(|p| p == path) {
            Some(pos) => pos as u32,
            None => {
                into.textures.push(path.clone());
                into.texture_flags
                    .push(from.texture_flags.get(i).copied().unwrap_or(0x11));
                into.texture_modes
                    .push(from.texture_modes.get(i).copied().unwrap_or(0));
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

/// 子树内按 FDF 名查帧（槽3 命名帧绑定用：限定所属类帧子树，避免平面
/// 名表跨树同名误绑）。
fn find_descendant(arena: &FrameArena, root: FrameId, name: &str) -> Option<FrameId> {
    if arena.body(root).fdf_name.as_deref() == Some(name) {
        return Some(root);
    }
    arena
        .children(root)
        .into_iter()
        .find_map(|c| find_descendant(arena, c, name))
}

#[cfg(test)]
mod tests;
