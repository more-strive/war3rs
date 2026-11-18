//! 屏域算术表：FIRST/EXTENDED/LOADING/BNET_MAIN 批次+SUPPORTED/ALL/UNSUPPORTED/ROUTE_SCREENS（数据域单一可长）。

// ─────────────────────────
// 扩屏追加段（2026-11-13 P1 前端实装班续班·线三：屏幕扩展+音频接线刀；
// 纯消费零新取证，audio.rs 本体零改动）
// ─────────────────────────
//
// 证据（全部既有档，逐面消费）：
// - E-0123（Skirmish/Campaign/CustomCampaign/LMCreate 四屏 51 case 全表 +
//   游戏模式全局 DAT_6fb69028 三写点三值 + 离场旗标分档 LEAVE_FLAG_CASES
//   8 项 + 退场路/透传/孪生对锚）——[`crate::glue::cases`] 产品化表原样消费；
// - E-0125（LMJoin/GameChatroom 两屏 33 case；两屏均不写模式全局——负断言
//   在表，路由面自然不产生写事件）；
// - E-0126（ViewReplay/LoadSaved/ScoreScreen 三屏 36 事件 + 模式全局第四写点
//   族 {VR case6=4, LS case5=4, SS 退场族 0x11 哨兵} + Cancel 直切族参数 4 +
//   SS 退场族内序「音频停 FUN_6f76ecd0 → … → SetScreen → 写 0x11」）；
// - E-0008（SetScreen 状态机 + 24 屏枚举 + 描述符/音频槽表锚）；
// - E-0029/E-0129（屏→音频描述符表 + AudioDirector enter_screen/leave_screen
//   编排面 + SetScreen 体已证音频消费锚：SESSION_STORE/SCREEN_MUSIC_LOOKUP/
//   LOOP_FRAME/SESSION_INIT callers 命中 SetScreen 0x6f2e6520——事实④⑥⑩）；
// - E-0063（SetScreen 20 调用点：退场路 SetScreen 目标=字段驱动形态，
//   静态不定值——[`setscreen::CALLERS`] 分发体同址行承载字段偏移）；
// - E-0166（槽55 字段域只在 MM/SP/SS 三屏在表——SS 经既有
//   [`slot55::bind_table_for(12)`] 走既有装载面；余扩屏该域留缺省=
//   名绑定承载，证据缺口注记见 [`EXTENDED_BATCH`]）。
//
// **建模纪律（未证处不实现）**：
// - case 路由只消费 [`cases`] 既有查询表——handler=0/形状级/未定名项按表
//   如实承载（[`ExtEvent::CaseRouted`] 携 handler_va/confidence/source/summary
//   原样），不展开未证行为；
// - 退场路 SetScreen（handler==[`cases::FN_SETSCREEN`]）目标=字段驱动
//   （E-0063 变量点形态），静态无定值不猜——只登 [`ExtEvent::ExitSwitchArmed`]
//   + setscreen::CALLERS 字段偏移；
// - 槽21 取消族/落穿块/偏好写/弹窗/装备链等体语义不在本刀（case 表形状级
//   事件承载；运行期归对应刀面）；
// - **音频接线时序（2026-11-18 E-0273 事实③收口，旧「离屏停先行」假设作废）**：
//   FUN_6f2e6520 全体伪码复读（raw e94b）定谳——体内**无前置 leave**；音频=
//   工厂成功后的单段目标屏槽处理（描述符 -1 → FUN_6f33d870 停；有槽 → 版本化
//   查找 → 屏乐 NULL 补停/FUN_6f33b540 播 + 循环帧 FUN_6f2afb60 播后早退）。
//   `set_screen_with_audio` 按此证序实装；SS 退场族「音频停先于 SetScreen」
//   （E-0126 事实①③）=调用方侧序，不受影响。
//
// **DirectSwitch 音频序盘点注记（2026-11-13 P1 续三班线B；2026-11-18
// E-0277⑥ 事实定谳收口）**：route_case Cancel 直切族（VR/LS case1）经既有
// `switch_to` 切屏，不走 [`GlueMgr::set_screen_with_audio`]（路由面无 director
// 通道）——音频离屏停未前置（AUDIO-TRANSITION-SKIPPED 语义维持）。旧三未决
// **2026-11-18 E-0277⑥ 定谳收口**：①**FUN_6f76ecd0/6f76ed90=存档/回放 MPQ
// 槽重挂体（非音频）**（静态全局双槽 &DAT_6fbee150；Ordinal_252 关旧档+
// 条件 Ordinal_266 挂新档）——E-0126 事实①③「音频停」定性勘误、事实⑥
// 「会话门」=双档案槽管理；与 [`crate::audio::AudioDirector::leave_screen`]
// 建模源（E-0129 事实④/[`crate::audio::chain::SCREEN_MUSIC_STOP`]
// 0x6f33d870）**非同域非等价销案**。②**VR case1 直切体 FUN_6f2e4650 含
// 屏乐步**（LS FUN_6f2e4290 同构）：FUN_6f09dd80+清切屏挂起旗
// （_DAT_6fb662e8&=~1）+this+0x174=param_1(4)+FUN_6f7c0c20(0)+
// FUN_6f02a2f0(0) 音量+**FUN_6f3225f0 屏乐播放 tag 8(VR)/7(LS)**——直切体
// **无音乐停、无 FUN_6f76ecd0**（屏乐步=播放目标屏乐非停；LS case1 handler
// 体内 FUN_6f76ecd0=档案槽重挂非音频步）。③SS 退场族内序「音频停先于
// SetScreen」（E-0126 ①③）属哨兵特形路（不切屏），与直切族异路维持。leave
// 侧离屏停不可前置维持（menuflow INTERNAL-SWITCH 注记同步精化）。

/// 扩屏段新增支持屏（E-0123/E-0125/E-0126 已产品化 case 语义屏族；枚举=
/// E-0008 描述符表物理序，逐屏依据见行注）。
pub const EXTENDED_BATCH: [u8; 9] = [
    5,  // Skirmish（E-0123 四屏 51 case；cases::SKIRMISH_CASES 15）
    6,  // CustomCampaignMenu（E-0123；cases::CUSTOM_CAMPAIGN_CASES 10）
    7,  // CampaignMenu（E-0123；cases::CAMPAIGN_CASES 11）
    8,  // LocalMultiplayerJoin（E-0125；cases::LM_JOIN_CASES 14）
    9,  // LocalMultiplayerCreate（E-0123；cases::LM_CREATE_CASES 15）
    11, // GameChatroom（E-0125；cases::GAME_CHATROOM_CASES 19）
    12, // ScoreScreenFrame（E-0126；cases::SCORE_SCREEN_CASES 15 + E-0166 ③ 槽55 表在案）
    13, // ViewReplayScreen（E-0126；cases::VIEW_REPLAY_CASES 10）
    14, // LoadSavedGameScreen（E-0126；cases::LOAD_SAVED_CASES 10）
];

/// 装载屏段（P2 纵向一刀·窗 1 补口；`1=Loading`）。
///
/// 此前该屏**既不在首批、也不在扩屏段，且未被写进「未扩屏」清单**——是清单
/// 的一处漏项（24 屏 − 首批 4 − 扩屏 9 = 11，而「未扩屏」只列了 10 屏）。
/// 装载屏是 P2 纵向路径必经环节（[`super::ingame::Phase::Loading`]），不补则
/// 「装载 → CGameUI 构造」这一刀在运行期无法落地。
///
/// 扩入依据（不比别的屏弱，反而更强）：E-0102 [`super::events`] 屏表 `[1]`
/// 记 `class=CLoading` / `frame_def=Loading` / **`registrations = &[]`**（槽55
/// 预载链不注册任何按钮，E-0064 槽55 6KB 面）＋ 槽3 = `NoSwitch`（无切屏 case）
/// ——**零按钮、零 case**，行为面是 24 屏里最小的一个，无需新取证；进度条本体
/// 归 E-0193（`LoadingBar` 进度链：`FUN_6f04efb0` 暗表按槽查询 / `FUN_6f158a30` 基）。
pub const LOADING_BATCH: [u8; 1] = [1];

/// BN 主屏扩入段（2026-11-14 Glue 扩屏班刀1：`15=BattleNetMainFrame`）。
///
/// 六面证据闭合（逐面核对记录）：
/// - **builder**：[`builders::BUILDERS`] [15] 行（0x6f2a4730 薄壳→ctor
///   0x6f2a6cc0，CBattleNetMain 0x2a8B；E-0013/E-0008 描述符 +4 同函数）；
/// - **根 FDF 名**：`BattleNetMainFrame` → `UI\FrameDef\Glue\BattleNetMain.fdf`
///   顶层 FRAME 在档（E-0124 顶层帧册 128 名）；
/// - **case**：E-0118 Main 26 路全表（[`crate::glue::bnet::MAIN_CASES`]
///   handler 单源 + [`cases::BNET_MAIN_CASES`] 语义元数据 join）；
/// - **输入**：E-0102 [15] 注册对 9 名（TOS/NewAccount/ChangePassword/
///   ChangeEmail/Logon/Agree/Disagree/OK/Cancel）+ direct 2；
/// - **音频槽**：主屏族 0..0x10 有槽（E-0008 描述符 +8；`Screens::audio_for`
///   数据面，槽名零硬编码）；
/// - **返回路径**：case 0x19 handler=SetScreen 核心（E-0118）× E-0063
///   CALLERS host 0x6f2d0db0 行 `esi+0x168` 字段驱动（切战役屏）——
///   [`ExtEvent::ExitSwitchArmed`] 形承载，静态不定值不切屏。
///
/// 槽55 字段域未对表（E-0166 只对 MM/SP/SS 三屏）——名绑定承载，同扩屏段
/// 8 屏口径。姊妹屏 16 BattleNetChatroom **不随本刀扩入**：其 case 表
/// （E-0118 8+3 空）与注册面（零控件注册，上冒族）虽在档，但 E-0063
/// SetScreen 20 调用点**零** host=0x6f2d0270 行——返回路径无锚，未闭合。
pub const BNET_MAIN_BATCH: [u8; 1] = [15];

/// LMLoad 扩入段（2026-11-18 E-0270/E-0271 消费刀：`10=LocalMultiplayerLoad`）。
///
/// 六面证据闭合（逐面核对记录）：
/// - **builder**：[`builders::BUILDERS`] [10] 行（CLocalMultiplayerLoad，
///   E-0013/E-0008 描述符同序）；
/// - **根 FDF 名**：`LocalMultiplayerLoad` → `UI\FrameDef\Glue\
///   LocalMultiplayerLoad.fdf` 顶层 FRAME 在档（E-0124 首屏语料普查行 64）；
/// - **case**：E-0273 事实⑥ D1 八 case 全表（[`crate::glue::cases::
///   LM_LOAD_CASES`]——raw FUN_6f2d22f0 伪码逐行同址）；
/// - **输入**：E-0102[10] 注册对 2 名（OKButton→0/CancelButton→1）⊆ 八 case 集；
/// - **返回路径**：case1 `FUN_6f2e4410(8)` 延迟写（消费点=case7
///   `SetScreen([esi+0x178])`——E-0063 CALLERS 0x6f2d23a1 行）+槽21 N 表
///   `overrides::CANCEL_TARGETS` (10,8) 行在库互证；
/// - **音频槽**：主屏族 0..0x10 有槽（E-0008 描述符 +8）。
///
/// 槽55 字段域未对表（E-0243 八屏表无 10 号；E-0064 记槽55 体=FUN_6f2be0e0
/// OK/CancelButton）——名绑定承载，同 BN Main 15 口径。
pub const LM_LOAD_BATCH: [u8; 1] = [10];

/// 全支持屏（首批 [`FIRST_BATCH`] ∪ 扩屏段 [`EXTENDED_BATCH`] ∪ 装载屏
/// [`LOADING_BATCH`] ∪ BN 主屏 [`BNET_MAIN_BATCH`] ∪ LMLoad
/// [`LM_LOAD_BATCH`]；构建门用）。
///
/// 未扩屏清单已从注释升为常量 [`UNSUPPORTED_SCREENS`]（`1=Loading` 漏项正是
/// 「清单只写在注释里，漏一屏没有任何东西会报错」的后果）；两表与
/// [`ALL_SCREENS`] 的互补闭合由 `tests/screenmgr_closure_e0008.rs` 钉死。
///
/// 扩屏 9 屏槽55 字段域：SS（12）走 E-0166 三元组表、扩屏八页（5/6/7/8/9/
/// 11/13/14）走 E-0243 扩表（`fdf::slot55::tables_ext`——2026-11-17 消费刀
/// 接入 [`slot55::bind_table_for`]）；**BN Main（15）仍未对表**（构建时该域
/// 留缺省、名绑定承载，证据缺口如实注记不补造）。
pub const SUPPORTED_SCREENS: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

/// 24 屏全集（E-0008 描述符表物理序 = E-0013 [`builders::BUILDERS`] 同序号）。
///
/// 清单算术的基准面：`SUPPORTED_SCREENS ∪ UNSUPPORTED_SCREENS == ALL_SCREENS`
/// 且两两不相交。任何新屏加入、任何一屏漏登记，都会让等式断裂——这是把
/// 「人肉计数」换成「测试计数」的落点。
pub const ALL_SCREENS: [u8; 24] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
];

/// 未支持屏（`24 − 16 = 8` 屏；构建门显式 `UnimplementedScreen`，不静默）。
///
/// 逐屏未扩理由（扩屏纪律：不猜未证行为——缺的是 **`cases::CaseEntry` 语义
/// 表**或**返回路径锚**，不是证据空白；**2026-11-18 E-0277 消费刀升级注记**：
/// 17/18/19/20 四屏的证据面已闭合或接线，清单为「构建面未扩」非「证据空白」）：
/// - 16 BattleNetChatroom（11 号，E-0118 表 8+3 空消费在 [`super::bnet`]）：
///   **返回路径未闭合**——E-0063 SetScreen 20 调用点零 host=0x6f2d0270 行；
///   **E-0277③ 体级负结论维持**（八 case handler 体全解零切屏原语——退场
///   经外域〔BN 状态机/对局链〕驱动=**待外部**）；
/// - 17 QuickReplayDialog / 18 QuickReplayConfirmDialog：**E-0277① 定谳=模态
///   创建族非 SetScreen 描述符路径**（17..23 对话框族不经 SetScreen 入场；
///   0x11 哨兵命名空间与屏枚举零冲突）——建模归 [`crate::glue::qrmodal`]
///   （槽位/事件对/锚五参+观看最近回放触发链+MM case8 接线在库），**非待证
///   屏**（描述符表占位成员；扩屏无意义=NoSwitch 对话框）；
/// - 19 TeamSetup（11 号）/ 20 PlayerSlot（6 号）：**E-0277② handler 体语义
///   已转录**（[`crate::glue::teamsetup`] 模块+evtrt dispatch 19/20 接线在
///   库）；扩屏=对局内子屏的入场面（对局链域）沿留；
/// - 21 TeamColorMenu / 22 LoadingPlayerSlot / 23 MinimapImage：NoSwitch
///   控件级屏（无 switch 体）；**slot55 对表未证**（E-0243 扩表八页不含
///   21/22/23）=待取证。
///
/// 屏名以 [`builders::BUILDERS`] `frame_def` 为准（本表只存枚举号，名字由
/// 测试跨表对合）。
pub const UNSUPPORTED_SCREENS: [u8; 8] = [16, 17, 18, 19, 20, 21, 22, 23];

/// 16..23 逐屏处置枚举（D1 机械验面单一源；2026-11-18 菜单驱动窗第 2 轮——
/// 与上方逐屏注记同步维护）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenDisposition {
    /// 退场经外域（BN 状态机/对局链）驱动——体级负结论（E-0277③）＝待外部。
    ExternalDomainExit,
    /// 模态创建族非 SetScreen 屏（E-0277① 定谳；建模归 [`crate::glue::qrmodal`]）
    /// ——非待证屏。
    ModalNotScreen,
    /// handler 体语义已转录+evtrt dispatch 接线在库（E-0277②→
    /// [`crate::glue::teamsetup`]）；扩屏=对局链入场面沿留。
    WiredPendingBuild,
    /// slot55 对表已证+注册面零交互（E-0287：21=direct(5) 通道注册+零名
    /// 绑定/22 四子帧零注册/23 空桩）——非待证屏；扩屏 build=按需沿留
    /// （三屏无 builder 行）。
    Slot55Verified,
}

/// 16..23 处置表（与 [`UNSUPPORTED_SCREENS`] 同序）。
pub const UNSUPPORTED_DISPOSITIONS: [ScreenDisposition; 8] = [
    ScreenDisposition::ExternalDomainExit, // 16 BattleNetChatroom
    ScreenDisposition::ModalNotScreen,     // 17 QuickReplayDialog
    ScreenDisposition::ModalNotScreen,     // 18 QuickReplayConfirmDialog
    ScreenDisposition::WiredPendingBuild,  // 19 TeamSetup
    ScreenDisposition::WiredPendingBuild,  // 20 PlayerSlot
    ScreenDisposition::Slot55Verified,     // 21 TeamColorMenu（E-0287）
    ScreenDisposition::Slot55Verified,     // 22 LoadingPlayerSlot（E-0287）
    ScreenDisposition::Slot55Verified,     // 23 MinimapImage（E-0287）
];

/// case 路由查表域（[`GlueMgr::route_case`] 背后 `case_for_screen` 的实际覆盖集）。
///
/// = [`EXTENDED_BATCH`] 9 屏 ∪ [`BNET_MAIN_BATCH`] 1 屏（15 BN Main 走
/// [`cases::bnet_main_case`] join 表）∪ [`LM_LOAD_BATCH`] 1 屏（10 走
/// [`cases::lm_load_case`] 物理表，2026-11-18 E-0270/E-0271 消费刀扩入）。
/// 域面三分（这是第二个「支持域 ≠ 覆盖面」的清单）：
/// - 2/3/4 首批三屏：case 语义走 [`crate::glue::evtrt`] 事件运行期通道，
///   不进 [`case_for_screen`]（既有口径：`route_case(2, _)` 给 `UnknownCase`）；
/// - 0 Title / 1 Loading：零 case 屏（E-0102 屏表 `registrations=[]` + 槽3
///   `NoSwitch`）；
/// - 5..15（除 10 已入、无缺）：本表十一屏，逐屏有 `cases::*_CASES` 物理
///   表（15 为 bnet handler 单源 join 表）。
///
/// 断言：`case_for_screen` 有表 ⇔ 屏 ∈ 本表。若将来给首批屏接查表而忘登记
/// 本表（或反之），测试 `screenmgr_closure_e0008::route_domain_matches_
/// lookup_table` 会挂。
pub const ROUTE_SCREENS: [u8; 11] = [5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
