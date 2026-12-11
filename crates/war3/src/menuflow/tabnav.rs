//! FDF 域 Tab 环导航（MENU-TABNAV-W R179 消费刀；E-0325 增补八事实㉙
//! TabFocusNext 串通道＋TabFocusPush 上下文旗消费）。
//!
//! # 证据契约
//!
//! - **TabFocusNext 串通道**（`docs/evidence/e0325.md` 增补八事实㉙＋
//!   `evidence/summaries/e0325j-refocus-defocus-ev.txt` E1）：FDF 属性
//!   `TabFocusNext "帧名"`＝Tab 环下一帧声明；token `0x1d6`，解析 handler
//!   `FUN_6f074130`＝STRSET 族名串存储（E-0069 #16＝FRAME 型 token-switch-set
//!   表行；`evidence/summaries/e0085-value-semantics.txt` §五联表 0x6f074130 行
//!   ＝STRSET 站族 `0x6f075c80/0x6f075ea0/0x6f075ee0`＋RD_STRING `0x6f07f9c0`）。
//!   语料普查＝145 处/25 档（menuflow 屏域 12 档 50 处 5 Push；BN 族 67 处
//!   ＋EscMenu 三件 28 处＝P3/对局内域不在本面）。
//! - **Tab 环移交语义**（E-0061 键盘焦点全模型，`docs/evidence/e0061.md`）：
//!   `FUN_6f09cca0`＝焦点移交（旧焦点 `+0xb0` 失焦、候选 `+0xac` 试接、全局单
//!   焦点槽 `DAT_6fbb9d98`）；环节点 TABFOCUSNODE（`FUN_6f09a670` 哈希桶+id
//!   双索引插入、`node[+0xc]`=Tab 序号、`FUN_6f09c8c0` 重排 1,2,3…）。
//! - **TabFocusPush 上下文旗**（增补八 D1b/D2e/D4）：def+0xb4→frame-apply 头
//!   `FUN_6f0998e0`（站 `0x6f092aa9`）＝装键盘焦点上下文（KEYBOARDFOCUSCONTEXT
//!   ＋帧 `+0xb0|=0x10`，E-0061 闭环）；拆除体 `FUN_6f098f50` bit4→
//!   `FUN_6f09bf80` 上下文拆除＋清位。**运行期切换时序＝增补七沿留4/5 域沿留**
//!   （装配面在档、动态绑定沿留）——本面只登记声明与语义注记，零行为改动。
//! - **产品承载域**＝menuflow 编辑框焦点面（R178 对合承载同形）：Tab 按下→
//!   当前聚焦编辑框按 Next 声明移交（旧失焦；下一帧 `fdf_kind=="EDITBOX"` 时
//!   新获焦＝产品可承载域）。menuflow 屏域语料中「编辑框出发」对恰 3 行
//!   （表 [`EDITBOX_TAB_NEXT`]），三行目标帧全为按钮 ⇒ 移交在产品可见面＝
//!   编辑框失焦（零新焦点写＝R178 屏 9/10 一致承载先例）；「按钮→编辑框」
//!   支（屏 11 `CancelButton→ChatEditBox`／屏 4 `ProfileButton→
//!   NewProfileEditBox`）出发帧＝按钮＝产品无按钮焦点面＝不可承载域，环回
//!   边登记不造。Shift 反向遍历＝FDF 域无在档证据＝不造（E-0102 口径；
//!   E-0094 win32 域 Shift=backward 为另一域转录面，不混用）。
//! - **触发链（增补九事实㉜ 定谳闭合，MENU-FOCUS4-W R181 消费）**：Tab 键在
//!   FDF 帧域的运行期触发链＝VK_TAB→键码门 0x203（K11g）→主臂 0x203 分支
//!   （站 `0x6f09b661`→模态窗查询(0)→`FUN_6f09bdb0`＝Tab 臂焦点步进体〔callers
//!   恰 2＝主臂 `0x6f09b674`＋`0x6f09b717` 臂同形支 `0x6f09b737`；增补九勘正
//!   候选①＝旧「0x203 双击」标签勘正〕）→焦点环步进（`FUN_6f099d50/9cb0/9a70`）
//!   →`FUN_6f09cca0`；编辑框支＝槽21 `0x6f0af7b0` 对 0x203 走尾段 ret 0（不处理）
//!   ⇒落主臂＝编辑框聚焦按 Tab 仍走环步进移交。**Tab 臂体内零查名零串读＝
//!   「串解析」不在 Tab 即时路**（环数据源＝TabFocusDefault/Push/Current 旗＋
//!   TABFOCUSNODE 环＋注册记录延迟形〔事实㉛〕）——R179 对合承载（串语义＋
//!   移交语义）引擎形对合成立；产品触发点接线仍＝工程接线声明（两域互斥门，
//!   R178 同形；屏 3 表无行不承接落 E-0094 域既有面＝原两域关系未取证域）。
//!
//! # 机械/语义转录说明
//!
//! 表 [`EDITBOX_TAB_NEXT`] 为语料机械解析钉值（原始 FDF 文件解析＝证据源，
//! `focus4_tests` T1/T2 逐档复读对合；E1 普查计数 attribution 钉），
//! 非经验替代值。

/// menuflow 屏域「编辑框出发」TabFocusNext 行（语料机械解析钉值；
/// E1 attribution：SinglePlayerMenu.fdf x11／LocalMultiplayerJoin.fdf x4／
/// GameChatroom.fdf x3——三行目标帧全为按钮，见档头承载域注记）。
pub(crate) const EDITBOX_TAB_NEXT: &[(u8, &str, &str)] = &[
    // 屏 4 `SinglePlayerMenu.fdf` ProfilePanel（sp_profile 头注 FDF 面同源；
    // 十二帧环：NewProfileEditBox→AddProfile→Delete→Select→Campaign→LoadSaved
    // →ViewReplay→CustomCampaign→Skirmish→Cancel→ProfileButton→回环，测试钉）。
    (4, "NewProfileEditBox", "AddProfileButton"),
    // 屏 8 `LocalMultiplayerJoin.fdf`（四帧环：PlayerNameEditBox→LoadButton
    // →CreateButton→JoinButton→CancelButton，环回边按钮态不可承载）。
    (8, "PlayerNameEditBox", "LoadButton"),
    // 屏 11 `GameChatroom.fdf`（三帧环：ChatEditBox→StartGameButton→
    // CancelButton→ChatEditBox，环回边按钮态不可承载）。
    (11, "ChatEditBox", "StartGameButton"),
];

/// Tab 臂移交查表（当前屏＋聚焦编辑框 FDF 名→`TabFocusNext` 目标帧名）。
///
/// 未命中＝`None`（屏不在表域／聚焦帧无 Next 声明）——调用方按原样登记，
/// 不猜环外目标。
pub(crate) fn editbox_next_target(screen: u8, focused_fdf_name: &str) -> Option<&'static str> {
    EDITBOX_TAB_NEXT
        .iter()
        .find(|(s, host, _)| *s == screen && *host == focused_fdf_name)
        .map(|(_, _, target)| *target)
}

/// TabFocusPush 声明宿主（menuflow 屏域 5 处，语料机械解析钉值；E1 attribution：
/// Skirmish/LoadSavedGameScreen/ViewReplayScreen/CustomCampaignMenu 四档屏根
/// x1＋LocalMultiplayerJoin 屏根 x1）。
///
/// 语义＝frame-apply 期 `FUN_6f0998e0` 装键盘焦点上下文（E-0061
/// `+0xb0|=0x10` 闭环）；运行期切换时序＝增补七沿留4/5 域沿留——产品装配
/// 期零行为（本表只登记声明面，测试钉消费；`allow(dead_code)`＝声明面
/// 登记常量，产品行为面无消费方＝有意保留，evtctx 先例）。
#[allow(dead_code)]
pub(crate) const TAB_FOCUS_PUSH_HOSTS: &[(u8, &str)] = &[
    (5, "Skirmish"),
    (13, "LoadSavedGameScreen"),
    (14, "ViewReplayScreen"),
    (6, "CustomCampaignMenu"),
    (8, "LocalMultiplayerJoin"),
];
