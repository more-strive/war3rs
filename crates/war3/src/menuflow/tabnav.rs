//! FDF 域 Tab 环模型＋按钮焦点面（MENU-FOCUS5-W R184 消费刀；E-0325 增补十
//! 事实㉟–㊴＋沿留带 全量可落码面消费；MENU-TABNAV-W R179 基座升级）。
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
//!
//! # 机械/语义转录说明
//!
//! [`TAB_RING_EDGES`] 为语料机械解析钉值（原始 FDF 文件解析＝证据源，
//! `menu_tabring_e0325` 套件逐屏全表↔语料机械对合；每屏裸名零冲突＝表键
//! 单源有效面）；[`EDITBOX_TAB_NEXT`] 三行＝本表编辑框出发行视图（R179 表
//! 保留，套件钉子集对合）。期望值绝不取自本实现输出（套件侧语料即证据源）。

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
/// （屏 11 三帧全环／屏 4 十二帧全环／屏 8 五帧开链／屏 12 双环段）。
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
/// `[0x6f0aadd0,0x6f0aae81)` 机械转录；位语义名＝沿留3 不越证）：
/// - **外态**：域A bit2 置∨域B bit9 清→`0x67`；bit2∧bit9→`0x66`（D8 全支）。
/// - **内态**：域A bit0 清→`0x65`（禁用）；bit0 置∧bit1∧bit4∧域B bit0→
///   `0x64`（焦点组合）；余支→`None`（摘要只钉两支＝余支索引未登记不猜）。
///
/// 取样形＝`FUN_6f186590(ebx,&[ebp-8],1|2,0)`（双态并取）＝产品零消费面
/// （0x64..0x67 纹理槽位名＝沿留3；产品按钮纹理态族无索引通道＝登记不接线）。
pub fn button_state_index(domain_a: u32, domain_b: u32) -> (u8, Option<u8>) {
    let outer = if (domain_a >> 2) & 1 == 1 || (domain_b >> 9) & 1 == 0 {
        0x67
    } else {
        0x66
    };
    let inner = if domain_a & 1 == 0 {
        Some(0x65)
    } else if (domain_a >> 1) & 1 == 1 && (domain_a >> 4) & 1 == 1 && domain_b & 1 == 1 {
        Some(0x64)
    } else {
        None
    };
    (outer, inner)
}

/// 自动失焦门纯核（事实㊳ vt+0xf0 基体 `FUN_6f0befd0` 站 `0x6f0beff4` 机械
/// 转录）：arg bit0 变 ∧ 全局单焦点槽 `[0x6fbb9d98]==this` ∧
/// `FUN_6f0be360(this,1)==0`（使能位现值清＝`+0x1d4` bit0 屏蔽 1 测试零；
/// 位语义名＝沿留，业务读法「聚焦按钮使能位变化且现值禁用→失焦」为
/// D9 内态 0x65 禁用同位对合推定）→`FUN_6f09cca0(0,0,0)`。产品零接线面
/// （按钮无活使能状态机＝登记；接线入口＝使能态写方到位后消费）。
pub fn auto_unfocus_on_disable(
    bit0_changed: bool,
    is_global_focus_slot: bool,
    enabled_now: bool,
) -> bool {
    bit0_changed && is_global_focus_slot && !enabled_now
}
