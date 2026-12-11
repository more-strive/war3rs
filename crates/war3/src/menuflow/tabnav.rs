//! FDF 域 Tab 环模型＋按钮焦点面（MENU-FOCUS5-W R184 消费刀；E-0325 增补十
//! 事实㉟–㊴＋沿留带 全量可落码面消费；MENU-TABNAV-W R179 基座升级；
//! **MENU-FOCUS6-W R189＝E-0325 增补十一事实㊵㊶㊷ 三面再消费**：域A/域B 位名
//! 定谳（[`DOMAIN_A_FOCUS_ELIGIBLE_BIT`] 等）、slot66 四态名集＋注册体序
//! （[`BUTTON_TEXTURE_STATE_NAMES`]／[`BUTTON_STATE_REGISTRATION_ORDER`]）、
//! 外态读法勘正（[`button_state_index`] 四象限）＋双端容器哨兵模型
//! （[`AnchoredChainModel`]））。
//!
//! # 证据契约
//!
//! - **环边数据源＝TabFocusNext 注册记录**（`docs/evidence/e0325.md` 增补十事实㉟
//!   ＋`evidence/summaries/e0325l-tabring-ev.txt` §A，52 PASS，sha256
//!   `e5e3c1b5…441480`）：apply 期 arg3 端槽尾插注册记录（`0x6f092bd3`，node
//!   `{+0 prev/+4 next/+8 目标名/+0xc 自身名/+0x10 scope}`）→帧实例化尾
//!   `FUN_6f091430` 解析站（`[0x6f091430,0x6f091487)`；宿主唯一＝`FUN_6f090750`
//!   实例化尾，callers 恰 5）逐记录四门→`FUN_6f09ef40` 双查名→双非空→
//!   `FUN_6f09d040(目标帧,自身帧)` 环边挂接＋重排；**解析时机＝每帧实例化尾，
//!   非屏进入期**。产品对应＝语料机械解析静态表 [`TAB_RING_EDGES`]（原始 FDF
//!   `TabFocusNext` 属性逐对转录，menuflow 屏域 12 档 50 对＝R179 E1 attribution
//!   同源；新套件 `menu_tabring_e0325` 表↔语料逐屏机械对合）。
//! - **环构建五路模型**（事实㊱）逐路消费判定：
//!   1. **slot55 尾成对建环**（`push 后帧; mov ecx 前帧; call FUN_6f09d040` 链式
//!      接力＝ecx=前帧/arg=后帧逐边建环；callers 恰 35＝解析站 1＋屏带/对局带
//!      34）＝**登记不造**：每屏默认绑定序环边（逐屏 slot55 宿主帧名＝增补十
//!      沿留4 运行期展布域）无在档逐帧清单——产品环＝声明边表，默认环回边
//!      （开链端闭合边）缺席＝沿留（[`ring_next`] 未命中＝自拒承载，见下）。
//!   2. **apply 注册记录实例化尾解析**（事实㉟）＝**本表消费**（50 对声明边）。
//!   3. **TabFocusPush 装上下文** `FUN_6f09c170`（8890 清 TABFOCUSNODE 链→a670
//!      环插→a5a0(0) 释放→c8c0 重排→cca0 清焦；callers 恰 2＝`FUN_6f0998e0` 尾
//!      ＋`FUN_6f09bb60` 按下 helper）＝**声明面维持**（[`TAB_FOCUS_PUSH_HOSTS`]
//!      五行；运行期切换时序＝增补七沿留4/5 域沿留，零行为）。
//!   4. **槽26 拆除重建** `FUN_6f09bf80`＋**环首搬移** `FUN_6f09cd80`（TabFocus
//!      Default 通道；尾 `[esi+4]=this+0x3c`→c8c0 全环重排＝搬移后序号从新环
//!      首 1,2,3…）＝拆除支登记不造（产品屏装配静态）；环首搬移支＝**产品
//!      TabFocusDefault 初始激活承载**（R178 屏 8/11 ctor＋入屏装载重置＝Default
//!      帧聚焦落点；环序纯核 [`walk_declared_ring`] 测试钉消费）。
//!   5. **快捷键注册支** `FUN_6f09c760`（de10 注销→[esi+0x64]=edi→a670 插
//!      this+0x4c）＝登记面（快捷键表域另一容器，非 Tab 环行为面）。
//! - **环边原语与重排**（事实㊱）：`FUN_6f09d040(A,B)` 三支（未入环/半入环
//!   splice／双入环序门 `[B+0xc]` vs `[A+0xc]` Tab 序→`FUN_6f09ae00(1|2)`／
//!   `FUN_6f09b330` 后继走查插入）＝产品静态表无需合并语义（语料每帧恰一条
//!   出边，装配即定形）——不转录分支（登记）；`FUN_6f09c8c0` 重排＝node+0xc
//!   `1,2,3…`＝环序号纯核由 [`walk_declared_ring`] 步进序承载（E-0061 机制面）。
//! - **Tab 臂步进**（增补九事实㉜＋㉞，R181 消费在档）：VK_TAB→键码门 0x203
//!   （K11g：修饰键 VK 0x10/0x11/0x12→键码 0/1/2，Tab 恒 0x203 无修饰位）→
//!   主臂 0x203→`FUN_6f09bdb0` 环步进（9d50/9cb0/9a70；编辑框槽21 对 0x203
//!   ret 0 落主臂）→`FUN_6f09cca0` 移交；环走查谓词 `(+0xb0)&3==0` 首中即返＝
//!   **激活谓词＝沿留**（产品全环可激活承载）；查不得＝ret 0 自拒零焦点写。
//! - **按钮焦点面**（事实㊳，R179「登记不造」面补证闭合）：槽43 接受＝域A
//!   `+0x1d4|=2`（setter `FUN_6f0be2d0` 只-OR 合并＋值变化尾跳 `[vt+0xf0]`）→
//!   vt+0xf0 基体 `FUN_6f0befd0`（arg bit0 变∧全局单焦点槽 `[0x6fbb9d98]==this`
//!   ∧`FUN_6f0be360(this,1)==0`→`FUN_6f09cca0(0,0,0)` **自动失焦门**；恒
//!   `FUN_6f0be4f0`＝**0x40090068 事件 fire**（`FUN_6f0566d0` 查询→
//!   `[0x6fb664c4]` 事件门→`[vt+0x10]` 槽4 广播＝观察者面未登记＝通知契约不
//!   接线）＋slot66）→槽44 失焦 `FUN_6f0befa0`＝`push 2`→清位镜像
//!   `FUN_6f0bf2f0`（域A bit1 清）＋同通知。产品承载＝屏域按钮焦点槽（
//!   `MenuRuntime::focus_frame`，域A bit1 承载域）＋移交面 cca0 对合
//!   （旧失焦＋新接受）。可见效应＝**槽66 纹理状态索引选择器** `FUN_6f0aadd0`
//!   （`[0x6f0aadd0,0x6f0aae81)`）：外态 0x67/0x66＝域A bit2∧域B bit9 组合、
//!   内态 0x65（域A bit0 清＝禁用）／0x64（bit1∧bit4∧域B bit0＝焦点组合）＝
//!   纯核 [`button_state_index`] 机械转录（**0x64..0x67 纹理槽位名＝沿留3
//!   不接线**——产品按钮纹理态族无索引消费面）；自动失焦门纯核
//!   [`auto_unfocus_on_disable`]（位语义名沿留；产品按钮无活使能状态机＝
//!   登记不接线）。
//! - **Shift 销案核转**（事实㊴定谳）：主臂带 call 恰 19 零修饰键探针
//!   （`FUN_6f14d8b0` 零命中）＋Tab 臂/三走查体零探针＋FDF 焦点属性 token
//!   恰 5 臂无 Shift/反向 token＋步进无方向参＋K11g 键码门 ⇒ **Shift+Tab ≡ Tab
//!   （FDF 帧域）＝反向遍历静态无支持＝销案**。产品核转＝R179「不造反向臂」
//!   维持成立＋**移交门移除 Shift 位**（修饰键门原 `!r.shift` 支＝FDF 域臂无
//!   Shift 判定所否——聚焦编辑框 Shift+Tab 在原版走同一条 0x203 臂＝同移交；
//!   `!r.ctrl && !r.alt` 两支＝两域互斥门工程声明维持登记〔跨域关系未取证域，
//!   R178 先例〕）；E-0094 win32 域 Shift=backward 转录面＝另一域不混用维持。
//! - **增补十一三面再消费**（R189）：
//!   ① `slot66` 外态读法勘正（事实㊷ 定谳）＝**`0x67`(Down) 恰为「域A bit2 置
//!      ∧域B bit9 清」单象限**；`bit2` 清时无论 `bit9` 何态皆落 `0x66`(Up)——
//!      增补十事实㊳「bit2 置∨bit9 清⇒0x67」为**读法勘正候选**，本刀按定谳采纳
//!      （`menu_tabring_e0325` T4 向量 V1/V4 红转绿，见该套件注记）。
//!   ② `0x64..0x67` 名集定谳＝**{0x64 Hilighted, 0x65 Disabled, 0x66 Up, 0x67
//!      Down}**（表 `0x6f95cbc0` `{Hilighted→0x64, Disabled→0x65}` 消费方
//!      `FUN_6f0bf210`＋表 `0x6f95b2f0` `{Up→0x66, Down→0x67}` 消费方
//!      `FUN_6f0aad60` 按钮四态注册体）；第三表 `0x6f95b848`
//!      `{Checked→0x66, Unchecked→0x67, Depressed→0x68}` 消费方 `FUN_6f0ac630`
//!      ＝**CheckBox 域同索引空间按类分配**（[`CHECKBOX_TEXTURE_STATE_ROWS`]
//!      单列，不与按钮名集混表）。
//!   ③ 位名定谳（事实㊷）＝域A bit0 **焦点资格位**（E-0074 三线：ctor 缺省置／
//!      slot43 前门／vt+0xf0 自动失焦门；清＝禁用＝内态 `0x65`）＋bit1
//!      **激活·持焦显示位**（slot43 接受路 `push 2`→置／slot44 `push 2`→清）
//!      ＋bit2 按下位＋bit4 高亮·悬停位；域B bit9 **装配链位**（`0x200`）＋
//!      域B 位0 名沿留（`0x64` 三门之一）。增补十「焦点位（bit1）」措辞＝
//!      精化（资格＝bit0／激活显示＝bit1 两线并存）。
//!   ④ 双端容器哨兵形（事实㊶）＝[`AnchoredChainModel`]：栈上三 dword 头
//!      `{+0=0, +4=自指锚, +8=~自指锚}`＋尾插 splice＋消费首端 `[arg3+8]` 步进
//!      `node+4`、`jle`（负 ~锚）终止。产品承载＝[`TAB_RING_EDGES`] 声明序
//!      （＝apply 注册记录尾插序）——链序对合由 `menu_focusvis_e0325` 逐屏
//!      全表机械钉死（**零行为改动**：链/序号域是注册记录容器形，产品以声明
//!      序表等价承载，不建运行期链）。
//! - **增补十二⑥闭环再消费**（MENU-FOCUS8-W R196；E-0325 增补十二事实㊿）：
//!   域B bit9 的**位来源闭合**＝FDF `ControlStyle` 声明经
//!   `glue::ctrlrt::style::parse_control_style`（解析向 `FUN_6f0804b0`：名表
//!   `0x6f959b28` 11 项 `{名,旗标位,类位号}` 命中 OR 入 def 旗标字 `+0x18c`）→
//!   `glue::ctrlrt::style::transfer_style_bits`（装配步 `FUN_6f093e40`：
//!   `+0x18c` 的 `0x200`/`0x400` 条件置/清域B bit9/bit10）→本核
//!   [`button_state_index`] ⇒ **域B bit9＝按钮类域的 ControlStyle AUTODOWN**
//!   （类位 3）；位常量 [`DOMAIN_B_ASSEMBLY_BIT`] 改自
//!   `glue::ctrlrt::domain_b::ASSEMBLY_BIT9` 单源派生。全链入口
//!   [`button_state_from_style`]（声明串＋域A/域B 现值 → 外态/内态索引）。
//!   **语料钉值**（`menu_focus8_e0325` 生效链普查）：ControlStyle 值域恰三种子
//!   （旗标 `0x1`／`0x41`／`0x51`）、零 AUTODOWN/ATLEASTONE 声明 ⇒ 装配步对
//!   语料恒清位 ⇒ 按下外态恒 `0x67` Down。
//!
//! # 机械/语义转录说明
//!
//! [`TAB_RING_EDGES`] 为语料机械解析钉值（原始 FDF 文件解析＝证据源，
//! `menu_tabring_e0325` 套件逐屏全表↔语料机械对合；每屏裸名零冲突＝表键
//! 单源有效面）；[`EDITBOX_TAB_NEXT`] 三行＝本表编辑框出发行视图（R179 表
//! 保留，套件钉子集对合）。期望值绝不取自本实现输出（套件侧语料即证据源）。

use crate::glue::ctrlrt::style::{parse_control_style, transfer_style_bits};
use crate::glue::ctrlrt::DomainState;

/// menuflow 屏域「编辑框出发」TabFocusNext 行（语料机械解析钉值；
/// E1 attribution：SinglePlayerMenu.fdf x11／LocalMultiplayerJoin.fdf x4／
/// GameChatroom.fdf x3——三行目标帧全为按钮，R179 原样保留；
/// [`TAB_RING_EDGES`] 子集由套件钉死）。
pub const EDITBOX_TAB_NEXT: &[(u8, &str, &str)] = &[
    // 屏 4 `SinglePlayerMenu.fdf` ProfilePanel（sp_profile 头注 FDF 面同源）。
    (4, "NewProfileEditBox", "AddProfileButton"),
    // 屏 8 `LocalMultiplayerJoin.fdf`（环首边；五帧开链端回边＝默认环边域）。
    (8, "PlayerNameEditBox", "LoadButton"),
    // 屏 11 `GameChatroom.fdf`（三帧全环：Cancel→ChatEditBox 回边＝声明边）。
    (11, "ChatEditBox", "StartGameButton"),
];

/// menuflow 屏域 TabFocusNext 声明环边全表（E-0325 增补十事实㉟消费；语料
/// 机械解析钉值——原始 FDF `TabFocusNext` 属性 50 对逐行转录，menuflow 屏域
/// 12 档；声明序＝语料出现序＝apply 注册记录尾插序）。屏 2/3/5/8 为开链/
/// 分支形（开链端回边＝slot55 默认环边＝沿留4 不造）；屏 6/10/11/13/14 为
/// 声明全环；屏 4 十一帧声明全环；屏 12 双环段（ScoreScreen 主 2 环＋SaveReplay
/// 4 环含编辑框 `SaveReplayFileEditBox`＝产品屏 12 无焦点承载域）；屏 5
/// 双入边分支形（MapInfo/AdvancedOptions 两宿主同指向 CreateGameButton）。
/// 每帧恰一条出边＝查表单源（`ring_next` 唯一命中）。
pub const TAB_RING_EDGES: &[(u8, &str, &str)] = &[
    // 屏 2 MainMenu.fdf 五对（主链开链：MultiPlayerButton/ExitButton 无出边）。
    (2, "SinglePlayerButton", "MultiPlayerButton"),
    (2, "BattleNetButton", "LocalAreaNetworkButton"),
    (2, "LocalAreaNetworkButton", "OptionsButton"),
    (2, "OptionsButton", "CreditsButton"),
    (2, "CreditsButton", "ExitButton"),
    // 屏 3 OptionsMenu.fdf 六对（OptionsMenu 五链开链＋ConfirmDialog 互指环）。
    (3, "GameplayButton", "VideoButton"),
    (3, "VideoButton", "SoundButton"),
    (3, "SoundButton", "OKButton"),
    (3, "OKButton", "CancelButton"),
    (3, "ConfirmOKButton", "ConfirmCancelButton"),
    (3, "ConfirmCancelButton", "ConfirmOKButton"),
    // 屏 4 SinglePlayerMenu.fdf 十一对（十一帧声明全环：ProfileButton→NewProfileEditBox
    // 回边；语料声明序＝CancelPanel 行先于 MainPanel 链）。
    (4, "NewProfileEditBox", "AddProfileButton"),
    (4, "AddProfileButton", "DeleteProfileButton"),
    (4, "DeleteProfileButton", "SelectProfileButton"),
    (4, "SelectProfileButton", "CampaignButton"),
    (4, "CancelButton", "ProfileButton"),
    (4, "CampaignButton", "LoadSavedButton"),
    (4, "LoadSavedButton", "ViewReplayButton"),
    (4, "ViewReplayButton", "CustomCampaignButton"),
    (4, "CustomCampaignButton", "SkirmishButton"),
    (4, "SkirmishButton", "CancelButton"),
    (4, "ProfileButton", "NewProfileEditBox"),
    // 屏 5 Skirmish.fdf 三对（分支形：两宿主同指向 CreateGameButton）。
    (5, "MapInfoButton", "CreateGameButton"),
    (5, "AdvancedOptionsButton", "CreateGameButton"),
    (5, "PlayGameButton", "CancelButton"),
    // 屏 6 CustomCampaignMenu.fdf 两对（OK↔Cancel 互指环）。
    (6, "OKButton", "CancelButton"),
    (6, "CancelButton", "OKButton"),
    // 屏 8 LocalMultiplayerJoin.fdf 四对（五帧开链：CancelButton 无出边＝默认环边域）。
    (8, "PlayerNameEditBox", "LoadButton"),
    (8, "CreateButton", "JoinButton"),
    (8, "LoadButton", "CreateButton"),
    (8, "JoinButton", "CancelButton"),
    // 屏 9 LocalMultiplayerCreate.fdf 四对（分支形＋Play↔Cancel 互指段）。
    (9, "MapInfoButton", "CreateGameButton"),
    (9, "AdvancedOptionsButton", "CreateGameButton"),
    (9, "PlayButton", "CancelButton"),
    (9, "CancelButton", "PlayButton"),
    // 屏 10 LocalMultiplayerLoad.fdf 两对（OK↔Cancel 互指环）。
    (10, "OKButton", "CancelButton"),
    (10, "CancelButton", "OKButton"),
    // 屏 11 GameChatroom.fdf 三对（三帧声明全环：Cancel→ChatEditBox 回边）。
    (11, "ChatEditBox", "StartGameButton"),
    (11, "StartGameButton", "CancelButton"),
    (11, "CancelButton", "ChatEditBox"),
    // 屏 12 ScoreScreen.fdf 六对（双环段：主 2 环＋SaveReplay 4 环含编辑框）。
    (12, "ScoreScreenSaveReplayButton", "ScoreScreenOkButton"),
    (12, "ScoreScreenOkButton", "ScoreScreenSaveReplayButton"),
    (12, "SaveReplaySaveButton", "SaveReplayDeleteButton"),
    (12, "SaveReplayDeleteButton", "SaveReplayCancelButton"),
    (12, "SaveReplayCancelButton", "SaveReplayFileEditBox"),
    (12, "SaveReplayFileEditBox", "SaveReplaySaveButton"),
    // 屏 13 LoadSavedGameScreen.fdf 两对（OK↔Cancel 互指环）。
    (13, "OKButton", "CancelButton"),
    (13, "CancelButton", "OKButton"),
    // 屏 14 ViewReplayScreen.fdf 两对（OK↔Cancel 互指环）。
    (14, "OKButton", "CancelButton"),
    (14, "CancelButton", "OKButton"),
];

/// TabFocusPush 声明宿主（menuflow 屏域 5 处，语料机械解析钉值；E1 attribution：
/// Skirmish/LoadSavedGameScreen/ViewReplayScreen/CustomCampaignMenu 四档屏根
/// x1＋LocalMultiplayerJoin 屏根 x1）。R179 原样（事实㊱ 路三＝声明面维持；
/// `FUN_6f09c170` 装上下文序列＝E-0055 摘要序逐指令坐实在档；运行期切换时序
/// ＝增补七沿留4/5 域沿留——本表只登记声明面，测试钉消费）。
pub const TAB_FOCUS_PUSH_HOSTS: &[(u8, &str)] = &[
    (5, "Skirmish"),
    (13, "LoadSavedGameScreen"),
    (14, "ViewReplayScreen"),
    (6, "CustomCampaignMenu"),
    (8, "LocalMultiplayerJoin"),
];

// ─────────────────────────
// 域A（+0x1d4）／域B（+0x1cc）位名（E-0325 增补十一事实㊷ 定谳）
// ─────────────────────────

/// 域A 位0＝**焦点资格位**（E-0074 三线：ctor 缺省置 1／slot43 前门／
/// vt+0xf0 自动失焦门；`FUN_6f0be360(this,1)` 读法）。清位＝禁用＝slot66 内态
/// `0x65`（事实㊷ 字节坐实）。
pub const DOMAIN_A_FOCUS_ELIGIBLE_BIT: u32 = 1 << 0;
/// 域A 位1＝**激活·持焦显示位**（slot43 接受路 `push 2`→`FUN_6f0be2d0` 置／
/// slot44 `FUN_6f0befa0` `push 2`→`FUN_6f0bf2f0` 清；E-0169 fact③ 对合）。
pub const DOMAIN_A_ACTIVE_FOCUS_BIT: u32 = 1 << 1;
/// 域A 位2＝按下位（`0x6f0aadd0` 外态门；E-0169 既档）。
pub const DOMAIN_A_PRESSED_BIT: u32 = 1 << 2;
/// 域A 位4＝高亮·悬停位（`0x64` 三门之一；E-0169 既档／E-0275⑤ 悬停域）。
pub const DOMAIN_A_HILIGHT_BIT: u32 = 1 << 4;
/// 域B 位0（`0x1cc`）：名沿留（事实㊷ `0x64` 三门之一，只钉门位不钉业务名）。
pub const DOMAIN_B_LOW_BIT: u32 = 1 << 0;
/// 域B 位9＝**装配链位**（`0x200`；E-0169 既档；slot66 行为＝置位时按下态
/// 回落 `0x66`）。**位来源**（E-0325 增补十二事实㊿ 定谳）＝FDF `ControlStyle`
/// 旗标字 `+0x18c` 的 `0x200` 经装配步 `FUN_6f093e40` 置/清——按钮类域名
/// **AUTODOWN**（名表 `0x6f959b28` 类位 3；同位异名 SHIFTDESELECT@15／
/// EXCLUSIVE@14 按帧类域分流）；单源＝`glue::ctrlrt::domain_b::ASSEMBLY_BIT9`。
pub const DOMAIN_B_ASSEMBLY_BIT: u32 = crate::glue::ctrlrt::domain_b::ASSEMBLY_BIT9;

/// `0x64..0x67` 按钮纹理状态名集（E-0325 增补十一事实㊷ 定谳）＝
/// `{0x64 Hilighted, 0x65 Disabled, 0x66 Up, 0x67 Down}`（表 `0x6f95cbc0`
/// `{Hilighted→0x64, Disabled→0x65}` 消费方 `FUN_6f0bf210`＋表 `0x6f95b2f0`
/// `{Up→0x66, Down→0x67}` 消费方 `FUN_6f0aad60`）。**纹理槽位名沿留**：产品
/// 按钮纹理态族无索引通道（承载面登记见 [`button_state_index`] 档）。
pub const BUTTON_TEXTURE_STATE_NAMES: &[(u8, &str)] = &[
    (0x64, "Hilighted"),
    (0x65, "Disabled"),
    (0x66, "Up"),
    (0x67, "Down"),
];

/// 按钮四态注册体序（`FUN_6f0aad60`＝先 `FUN_6f0bf210(arg)` 走
/// `{Hilighted, Disabled}`（`0x6f95cbc0`）→ 直走 `{Up, Down}`（`0x6f95b2f0`）；
/// 两条 `{名指针, 值}` 对逐条 `FUN_6f18e490` intern）。**注册序＝本表序**，
/// 名→值映射与 [`BUTTON_TEXTURE_STATE_NAMES`] 同源。
pub const BUTTON_STATE_REGISTRATION_ORDER: [&str; 4] = ["Hilighted", "Disabled", "Up", "Down"];

/// CheckBox 域纹理状态行（表 `0x6f95b848` `{Checked→0x66, Unchecked→0x67,
/// Depressed→0x68}`，消费方 `FUN_6f0ac630`；事实㊷ 定谳）。**同索引空间按类
/// 分配**：`0x68` 只在本域出现，不入按钮名集（[`BUTTON_TEXTURE_STATE_NAMES`]）。
pub const CHECKBOX_TEXTURE_STATE_ROWS: &[(&str, u8)] =
    &[("Checked", 0x66), ("Unchecked", 0x67), ("Depressed", 0x68)];

/// 双端链链接端点（容器锚／负锚哨兵／记录节点）。
///
/// 编码来源＝事实㊶：容器＝栈上三 dword 头 `{+0=0, +4=自指锚(&+4),
/// +8=~自指锚}`；`+4` 为尾端指针（空链＝锚自身）、`+8` 为消费首端；记录
/// `{+0 prev, +4 next}`；末记录 `next = ~锚`（负值编码）＝消费步进 `jle`
/// 终止（E-0163「空态=~锚 负值终止」同族）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainLink {
    /// 容器自指锚（`+4=&+4` 初值；空链旧端）。
    Anchor,
    /// 负锚哨兵（`+8=~&+4`；`~anchor` 负值）。
    NegAnchor,
    /// 记录节点（0 起索引）。
    Node(u32),
}

/// 锚头自哨兵双端链模型（E-0325 增补十一事实㊶ 定谳机械转录；`FUN_6f0909c0`
/// 容器头初始化＋apply 插入段 `[0x6f092b60,0x6f092bd6]`＋`FUN_6f091430` 消费
/// 首端形）。
///
/// **承载对合**：产品不建运行期链（[`TAB_RING_EDGES`] 声明序表承载）——本模型
/// 的用途＝把「尾插序＝声明序」这件事机械钉死：按声明序 `push_tail` 后
/// [`Self::walk`] 必须逐元复现声明序（`menu_focusvis_e0325` 逐屏全表对合），
/// 首插语义（旧端＝锚自身 ⇒ `[锚+4]=[arg3+8]=head` 写）与负锚终止亦在案。
/// RTTI 实名锚＝`.?AUSHORTCUTREGNODE@@`／`TSExplicitList`／
/// `TSHashTable<USHORTCUTREGNODE>`（事实㊶ 正面证实）。
#[derive(Debug, Clone)]
pub struct AnchoredChainModel {
    /// 逐记录 `(prev=+0, next=+4)`。
    nodes: Vec<(ChainLink, ChainLink)>,
    names: Vec<String>,
    /// 容器 `+8`＝消费首端（初值负锚）。
    head: ChainLink,
    /// 容器 `+4`＝尾端（初值自指锚）。
    end: ChainLink,
}

impl AnchoredChainModel {
    /// 空链态＝容器头 `{+0=0, +4=自指锚, +8=~自指锚}`。
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            names: Vec::new(),
            head: ChainLink::NegAnchor,
            end: ChainLink::Anchor,
        }
    }

    /// 容器 `+4`（尾端）现值。
    pub fn end_link(&self) -> ChainLink {
        self.end
    }

    /// 容器 `+8`（消费首端）现值。
    pub fn head_link(&self) -> ChainLink {
        self.head
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// 尾插一条记录（apply 插入段逐条转录）：`node.prev=[arg3+4]`（尾端）／
    /// `node.next=[旧端+4]`（旧端＝锚自身时即容器 `+8`＝首端）／`[旧端+4]=new`
    /// （经锚写＝首插 `head` 写）／尾写 `[arg3+4]=new`。返回新记录索引。
    pub fn push_tail(&mut self, name: &str) -> u32 {
        let idx = self.nodes.len() as u32;
        // node+0 = [arg3+4]（当前尾端）；node+4 = [旧端+4]。
        let next_of_end = match self.end {
            ChainLink::Anchor => self.head,
            ChainLink::Node(j) => self.nodes[j as usize].1,
            ChainLink::NegAnchor => ChainLink::NegAnchor,
        };
        self.nodes.push((self.end, next_of_end));
        // [旧端+4] = new：旧端＝锚 ⇒ 写容器 +8（首插 head）；否则改前驱 next。
        match self.end {
            ChainLink::Anchor => self.head = ChainLink::Node(idx),
            ChainLink::Node(j) => self.nodes[j as usize].1 = ChainLink::Node(idx),
            ChainLink::NegAnchor => {}
        }
        // [arg3+4] = new（尾端写）。
        self.end = ChainLink::Node(idx);
        self.names.push(name.to_string());
        idx
    }

    /// 消费走查（`FUN_6f091430` 首端＋步进形）：首端 `[arg3+8]` 起，逐记录
    /// `node+4` 步进，`jle`（负 ~锚）终止。返回序＝记录名序。
    pub fn walk(&self) -> Vec<&str> {
        let mut out = Vec::new();
        let mut cur = self.head;
        // 防御帽＝记录数（模型无环；超帽即异常面，按终止处理）。
        for _ in 0..=self.nodes.len() {
            match cur {
                ChainLink::Node(j) => {
                    out.push(self.names[j as usize].as_str());
                    let next = self.nodes[j as usize].1;
                    // `jle` 终止：下一端点非正（负锚）即停。
                    if next == ChainLink::NegAnchor {
                        return out;
                    }
                    cur = next;
                }
                // 空链（首端＝负锚）或异常端点＝终止。
                ChainLink::Anchor | ChainLink::NegAnchor => return out,
            }
        }
        out
    }
}

impl Default for AnchoredChainModel {
    fn default() -> Self {
        Self::new()
    }
}

/// 状态索引→按钮名（[`BUTTON_TEXTURE_STATE_NAMES`] 单源查表）。
pub fn button_state_name(index: u8) -> Option<&'static str> {
    BUTTON_TEXTURE_STATE_NAMES
        .iter()
        .find(|(i, _)| *i == index)
        .map(|(_, n)| *n)
}

/// Tab 臂移交查表（编辑框出发行视图；R179 原样承载域）。
///
/// 未命中＝`None`（屏不在表域／聚焦帧无 Next 声明）——调用方按原样登记，
/// 不猜环外目标。
pub fn editbox_next_target(screen: u8, focused_fdf_name: &str) -> Option<&'static str> {
    EDITBOX_TAB_NEXT
        .iter()
        .find(|(s, host, _)| *s == screen && *host == focused_fdf_name)
        .map(|(_, _, target)| *target)
}

/// Tab 环步进出边查表（事实㉟ 声明环边单源；环走查 `FUN_6f099cb0` 步进
/// `n=[B+n+4]` 的声明视图）。每帧恰一条出边＝唯一命中；`None`＝无声明出边
/// （环外帧＝查不得臂；开链端＝默认环边沿留域）——调用方按自拒承载
/// （事实㉞ 查不得→ret 0 零焦点写对合）。
pub fn ring_next(screen: u8, host: &str) -> Option<&'static str> {
    TAB_RING_EDGES
        .iter()
        .find(|(s, h, _)| *s == screen && *h == host)
        .map(|(_, _, t)| *t)
}

/// 声明环成员资格（出边宿主∨入边目标）。环外帧（如屏 3 `GamePortEditBox`）
/// ＝Tab 臂走查查不得域（自拒承载面）。
pub fn ring_is_member(screen: u8, name: &str) -> bool {
    TAB_RING_EDGES
        .iter()
        .any(|(s, h, t)| *s == screen && (*h == name || *t == name))
}

/// 声明环步进走查纯核（事实㊱ c8c0 重排序的步进序承载＋`FUN_6f099cb0` 终止
/// 条件「回起点」对合）：从 `start` 沿声明出边走查，返回走查序（首元=start）
/// 与闭合旗——`closed=true`＝下一出边回到 start（声明全环）；`false`＝开链端
/// （无出边＝默认环边沿留域）或防御截断（64 步帽＝语料异常面）。测试钉消费
/// （屏 11 三帧全环／屏 4 十一帧全环〔R184 勘正：11 对闭链＝11 帧〕／屏 8 五帧
/// 开链／屏 12 双环段）。
pub fn walk_declared_ring(screen: u8, start: &'static str) -> (Vec<&'static str>, bool) {
    let mut out = vec![start];
    let mut cur = start;
    for _ in 0..64 {
        let Some(n) = ring_next(screen, cur) else {
            return (out, false);
        };
        if n == start {
            return (out, true);
        }
        if out.contains(&n) {
            return (out, false);
        }
        out.push(n);
        cur = n;
    }
    (out, false)
}

/// CButtonFrame 纹理状态索引选择器纯核（事实㊳ slot66 `FUN_6f0aadd0`
/// `[0x6f0aadd0,0x6f0aae81)` 机械转录；**外态读法按增补十一事实㊷ 定谳勘正**，
/// 位名按事实㊷ 定名，纹理槽位名沿留）：
/// - **外态**（[ebp-8]，`count=1` 时唯一取样）：`0x67`(Down) **恰为**
///   域A bit2 置 ∧ 域B bit9 清 单象限；其余三相（bit2 清×任意 bit9／bit2 置
///   ∧bit9 置）皆 `0x66`(Up)。站序＝`be360(4)`→`test esi` `je 0x6f0aae17`
///   （默认 `0x66`）／`bit2` 置→`0x67`（`0x6f0aae0c`）→`bit9` 置则回落
///   `0x66`。**增补十「bit2 置∨bit9 清⇒0x67」为读法勘正候选**（`bit2` 清×
///   `bit9` 清象限实为 `0x66`——`menu_tabring_e0325` T4 V1/V4 红转绿）。
/// - **内态**（[ebp-4]，`count=2` 时并入取样数组）：域A bit0 清→`0x65`
///   （Disabled，`0x6f0aae2f`）；bit0 置∧bit1∧bit4∧域B 位0→`0x64`
///   （Hilighted 焦点组合，`0x6f0aae5f`）；余支→`None`（摘要只钉两支＝余支
///   索引未登记不猜）。
///
/// 名集＝[`BUTTON_TEXTURE_STATE_NAMES`]（`{Hilighted, Disabled, Up, Down}`），
/// 注册体序＝[`BUTTON_STATE_REGISTRATION_ORDER`]。取样形＝
/// `FUN_6f186590(ebx,&[ebp-8],1|2,0)`（双态并取）＝产品零消费面（**接线评估**：
/// 产品按钮纹理态承载＝两态名绑定族 `ControlBackdrop`／`ControlDisabledBackdrop`
/// （`render::frameui::control_state_backdrop`，按禁用集选态）＋CheckBox 勾选
/// 高亮子件；**四态索引通道未建**（纹理槽位名沿留）⇒ 登记不接线，接线入口＝
/// 按钮纹理态族建索引通道后消费本核。域B bit9 位来源已由
/// [`button_state_from_style`] 闭合（R196）；四态索引通道仍未建 ⇒ 本核零
/// 运行期消费方维持。
pub fn button_state_index(domain_a: u32, domain_b: u32) -> (u8, Option<u8>) {
    let pressed = domain_a & DOMAIN_A_PRESSED_BIT != 0;
    let assembled = domain_b & DOMAIN_B_ASSEMBLY_BIT != 0;
    let outer = if pressed && !assembled { 0x67 } else { 0x66 };
    let inner = if domain_a & DOMAIN_A_FOCUS_ELIGIBLE_BIT == 0 {
        Some(0x65)
    } else if domain_a & DOMAIN_A_ACTIVE_FOCUS_BIT != 0
        && domain_a & DOMAIN_A_HILIGHT_BIT != 0
        && domain_b & DOMAIN_B_LOW_BIT != 0
    {
        Some(0x64)
    } else {
        None
    };
    (outer, inner)
}

/// ⑥闭环中段（E-0325 增补十二事实㊿）：`ControlStyle` 声明串 → 域B 现值。
/// 解析向（`parse_control_style`）→装配步（`transfer_style_bits` 对 bit9/bit10
/// **置或清**，粘滞域取零），其余域B 位原样保留。
pub fn assemble_domain_b_from_style(control_style: &str, domain_b: u32) -> u32 {
    let mut state = DomainState {
        b_cur: domain_b,
        ..DomainState::default()
    };
    transfer_style_bits(parse_control_style(control_style), &mut state);
    state.b_cur
}

/// ⑥全链闭环入口（E-0325 增补十二事实㊿）：FDF `ControlStyle` 声明串＋域A/域B
/// 现值 → 槽66 外态/内态索引（＝[`button_state_index`]）。语料全域零 AUTODOWN
/// 声明 ⇒ 域B bit9 恒清 ⇒ 按下外态恒 `0x67`；声明含 AUTODOWN 时按下回落
/// `0x66`。
pub fn button_state_from_style(
    domain_a: u32,
    domain_b: u32,
    control_style: &str,
) -> (u8, Option<u8>) {
    button_state_index(
        domain_a,
        assemble_domain_b_from_style(control_style, domain_b),
    )
}

/// 自动失焦门纯核（事实㊳ vt+0xf0 基体 `FUN_6f0befd0` 站 `0x6f0beff4` 机械
/// 转录）：arg bit0 变 ∧ 全局单焦点槽 `[0x6fbb9d98]==this` ∧
/// `FUN_6f0be360(this,1)==0`→`FUN_6f09cca0(0,0,0)`。
///
/// **位名按增补十一事实㊷ 定谳精化**：第三门读的 `+0x1d4` bit0＝
/// [`DOMAIN_A_FOCUS_ELIGIBLE_BIT`]（**焦点资格位**，非「使能位」别名；E-0074
/// 三线：ctor 缺省置 1／slot43 前门／本门）——资格清＝禁用＝slot66 内态
/// `0x65`（`FUN_6f0be360(this,1)` 读法同位对合），业务读法「聚焦帧资格位变化
/// 且现值为清（不可聚焦）→自动失焦」成立；域A bit1（激活显示位）不在本门。
///
/// 产品零接线面（按钮无活资格/禁用状态机＝登记；接线入口＝聚焦帧资格位写方
/// 到位后消费）。
pub fn auto_unfocus_on_disable(
    bit0_changed: bool,
    is_global_focus_slot: bool,
    eligible_now: bool,
) -> bool {
    bit0_changed && is_global_focus_slot && !eligible_now
}
