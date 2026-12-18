//! glue 弹窗族结构化承载面（`glue::popupface`；E-0246 消费改写版）。
//!
//! 证据（E-0246 勘正后三层模型，纯消费零新 REA job）：
//! - **① 取串原语层**：`FUN_6f090b00` = **按名取串原语**（`get_string(key@ECX,
//!   dest@EDX, size@栈)`；RET 4；103B/体内恰 3 CALL——双表 0x6fbb9cd4→
//!   0x6fbb9cac 回退查+thunk 0x6f120634〔Ordinal_501 strncpy 族〕拷贝）。
//!   **旧「通用弹窗入口」定性为系统性误读**（E-0246 事实①；E-0121 未决④
//!   销案：值 {0x10..0x400}=缓冲容量非窗型）。
//! - **② 真弹窗链层**（E-0246 事实②）：DialogWar3 帧单例 `DAT_6fbe535c` ×
//!   显示编排 `FUN_6f29e8f0` × 关闭 `FUN_6f28db50`；真窗型域=模式选择
//!   `FUN_6f29c500` {0,1,2,3}（dialogbox-{message,error,question}.blp 模板表
//!   +三按钮组显隐）。
//! - **③ 响应 kind 层**（E-0246 事实③）：kind=显示时调用方自备令牌（存单例
//!   [0x5d]，关闭随 staging 回投 callback）；值域=各站点约定，非全局按钮
//!   枚举。E-0126「this[3]==0x200 窗型镜像」勘正=屏状态域 this+0xc。
//!
//! **本面边界**：显示链**证据已闭合**（事实②主体）；弹窗 UI 帧树构建
//! **已落码**（`dialog::face`：装配/显示/关闭/模态+GlueMgr 宿主接线——
//! 06df993c/1f09a83e）——沿留未决= [`DISPLAY_UI_RESIDUALS`] 结构化声明；
//! 站点是否真弹窗由是否接 `FUN_6f29e8f0`/SetText 判（[`DisplayLink`]）
//! ——多数站点=纯文案取值。

/// 按名取串原语 VA（FUN_6f090b00；E-0246 事实① 勘正定谳——与
/// [`crate::glue::cases::skirmish_play::FN_PLAY_GET_STRING`] 同址，测试互证）。
pub const FN_GET_STRING: u32 = 0x6f09_0b00;

/// 缓冲容量观测族（2 的幂；E-0246 §A/§B 站点三元组并集）。
/// 0x10=VR c0 跨分支前置提升变体、0x40=BNet 0x2a、0x20=VR4≡LS3 联机
/// 响应分支形（无独立取串调用点行）。
pub const BUFFER_SIZE_FAMILY: [u32; 7] = [0x10, 0x20, 0x40, 0x80, 0x100, 0x200, 0x400];

/// 取串原语查的双表（主表→回退表；FUN_6f06b030 查体×2 调用站）。
pub const STRING_TABLE_MAIN: u32 = 0x6fbb_9cd4;
pub const STRING_TABLE_FALLBACK: u32 = 0x6fbb_9cac;

/// 弹窗 UI 执行面沿留未决声明（UI 帧树构建已落 `dialog::face`〔06df993c/
/// 1f09a83e〕——本声明承载**仍 Pending 的子面**，不冒充整面闭合）。
///
/// 2026-12-18 批 e 消费更新（MENU-BTNCLICK-W）：原①「模板施加 FUN_6f0a62a0
/// 写方」**已闭**（E-0246 批 e 事实④——消费帧=[+0x190] DialogIcon、施加站
/// 0x6f29c51f/0x6f29c534、模板表[3]复用[1]）；原③「按钮三注册键与 kind 值
/// 对应」**已闭**（批 e 事实①③——三钮事件号 0 直挂宿主＋slot3 逐钮
/// close(kind OK=0/No=2/Yes=1, flag=1)）。余面：e0246 未决①（staging→事件
/// +0x14 搬运一跳——回投事件 kind 来源调用方显式承载）维持；未决⑥（缩放
/// 域业务名）维持。
pub const DISPLAY_UI_RESIDUALS: &str =
    "E-0246 UI 残留（2026-12-18 批 e 消费更新）：模板施加写方已闭（批 e 事实④：\
     消费帧=[+0x190] DialogIcon）；按钮注册键=未决⑤已闭（批 e 事实①③：事件号 0\
     ＋逐钮 kind OK0/No2/Yes1）；未决①（staging→+0x14 搬运一跳）维持；\
     缩放域业务名=未决⑥维持";

/// 站点的显示链关联（E-0246 事实④：是否真弹窗由是否接 FUN_6f29e8f0/SetText 判
/// ——多数站点=纯文案取值/帧设字，无弹窗环节）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayLink {
    /// 已证纯文案链（取串→strncpy 屏字段→SetText，零弹窗环节——VR c0）。
    TextOnly,
    /// 已证接显示链 FUN_6f29e8f0（体内直接调用站在档）。
    DialogChain,
    /// 取串站在档、后续链未逐体（多数站点——E-0246 未决③ 全谱沿留）。
    Unverified,
}

/// 取串站点所属域（glue 24 屏族 vs 对局内 ESC Panel 族——后者不属屏幕枚举）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopupDomain {
    /// glue 屏（屏枚举 + case 号 / 渲染前覆写槽）。
    Screen(u8),
    /// 对局内 ESC Panel 族（CEscMenu 三 Panel case 域；非 24 屏）。
    InGameEsc,
}

/// 一次（屏, case）取串站点解析结果（纯查表 [`FETCH_SITES`]；屏域限定）。
pub fn outcome_at(screen: u8, case: Option<u32>) -> Option<&'static StringFetchSite> {
    FETCH_SITES
        .iter()
        .find(|s| s.domain == PopupDomain::Screen(screen) && s.case == case)
}

/// 一条取串站点（E-0246 §B 三元组钉值行 + 前窗各 E-ID 登记行合并）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StringFetchSite {
    pub domain: PopupDomain,
    /// case 号（None=非 case 通道：Options 槽11 渲染前覆写/CLoading 槽55 体/
    /// MainPanel 状态机行）。
    pub case: Option<u32>,
    /// 缓冲容量（PUSH imm 钉值；None=该站 size 跨分支前置提升未录——
    /// VR c0 形）。
    pub buffer_size: Option<u32>,
    /// 键串域（MOV ECX 字面→StringList 域键；空=键字面未 dump——前窗
    /// E-ID 登记行）。
    pub keys: &'static [&'static str],
    /// 触发条件（失败面/确认面/提示面——按证据行原文口径）。
    pub condition: &'static str,
    /// 显示链关联（[`DisplayLink`]）。
    pub display: DisplayLink,
    /// 出处证据 ID。
    pub source: &'static str,
}

/// 取串站点登记表（屏内按枚举/案例号序；E-0246 消费改写版——原
/// `REQUEST_SITES`+`SHAPE_ONLY_SITES` 合并升级：SHAPE_ONLY 七行全数
/// 补齐三元组契约，BNet 证伪行移出）。
pub const FETCH_SITES: [StringFetchSite; 25] = [
    // ── Loading（屏1；CLoading 槽55 体装载态门 setter switch p case0/1）──
    StringFetchSite {
        domain: PopupDomain::Screen(1),
        case: None,
        buffer_size: Some(0x80),
        keys: &[],
        condition: "CLoading 装载态门 setter（FUN_6f2e72b0(0/1)）switch p case0/1 取串",
        display: DisplayLink::Unverified,
        source: "E-0165 §B2 头尾组",
    },
    // ── MainMenu（屏2；E-0121 A 节逐行——键字面未 dump）──
    StringFetchSite {
        domain: PopupDomain::Screen(2),
        case: Some(0x05),
        buffer_size: Some(0x200),
        keys: &[],
        condition: "Credits 屏 CreditsFile_V%d 装载失败",
        display: DisplayLink::Unverified,
        source: "E-0114/E-0121",
    },
    StringFetchSite {
        domain: PopupDomain::Screen(2),
        case: Some(0x06),
        buffer_size: Some(0x200),
        keys: &[],
        condition: "隐藏测试地图直载失败",
        display: DisplayLink::Unverified,
        source: "E-0121 A 节",
    },
    StringFetchSite {
        domain: PopupDomain::Screen(2),
        case: Some(0x11),
        buffer_size: Some(0x200),
        keys: &[],
        condition: "查询+格式化取串（FUN_6f29d730 调用形状）",
        display: DisplayLink::Unverified,
        source: "E-0121 A 节",
    },
    StringFetchSite {
        domain: PopupDomain::Screen(2),
        case: Some(0x15),
        buffer_size: Some(0x100),
        keys: &[],
        condition: "注销×2 后 kind∈{0,5,其他} 分支（==1 注册支无取串）",
        display: DisplayLink::Unverified,
        source: "E-0121 A 节",
    },
    StringFetchSite {
        domain: PopupDomain::Screen(2),
        case: Some(0x18),
        buffer_size: Some(0x100),
        keys: &[],
        condition: "偏好应用路硬件兼容提示（声卡判定 FUN_6f339d80 族）",
        display: DisplayLink::Unverified,
        source: "E-0121 A 节",
    },
    StringFetchSite {
        domain: PopupDomain::Screen(2),
        case: Some(0x1c),
        buffer_size: Some(0x200),
        keys: &[],
        condition: "注销后 kind!=1 分支（==1→延迟切屏 8 支无取串）",
        display: DisplayLink::Unverified,
        source: "E-0121 A 节",
    },
    // ── OptionsMenu（屏3；槽11 渲染前覆写，非 case 通道）──
    StringFetchSite {
        domain: PopupDomain::Screen(3),
        case: None,
        buffer_size: Some(0x200),
        keys: &[],
        condition: "Options 槽11 渲染前覆写：偏好读+设备判定 FUN_6f339d80 族取串",
        display: DisplayLink::Unverified,
        source: "E-0064 事实②",
    },
    // ── SinglePlayerMenu（屏4；档案族）──
    StringFetchSite {
        domain: PopupDomain::Screen(4),
        case: Some(0x07),
        buffer_size: Some(0x200),
        keys: &[],
        condition: "添加档案 Ordinal_506 上限判定失败支",
        display: DisplayLink::Unverified,
        source: "E-0122",
    },
    StringFetchSite {
        domain: PopupDomain::Screen(4),
        case: Some(0x08),
        buffer_size: Some(0x200),
        keys: &[],
        condition: "删除档案确认（选中档+Ordinal_578 构串）",
        display: DisplayLink::Unverified,
        source: "E-0122",
    },
    // ── Skirmish（屏5；Play 失败面——FUN_6f29e8f0 错误框直接调用在档）──
    StringFetchSite {
        domain: PopupDomain::Screen(5),
        case: Some(0x0b),
        buffer_size: Some(0x200),
        keys: &[],
        condition: "Play 开始游戏装载失败面（FUN_6f2da110 内取串+错误框 FUN_6f29e8f0(0,0,0,4,1)）",
        display: DisplayLink::DialogChain,
        source: "E-0229 事实⑤",
    },
    // ── CustomCampaign（屏6；Campaign c0xf 孪生体——E-0246 §B 前两站全等）──
    StringFetchSite {
        domain: PopupDomain::Screen(6),
        case: Some(0x04),
        buffer_size: Some(0x100),
        keys: &["NETERROR_DEFAULTERROR", "ERROR_ID_INVALIDPARAMS"],
        condition: "装载参数失败面（@0x6f2d3af9/0x6f2d3b4b；Campaign c0xf 三元组级孪生）",
        display: DisplayLink::Unverified,
        source: "E-0246 §B/F7",
    },
    // ── Campaign（屏7；E-0246 §B 三站钉值）──
    StringFetchSite {
        domain: PopupDomain::Screen(7),
        case: Some(0x0f),
        buffer_size: Some(0x100),
        keys: &["NETERROR_DEFAULTERROR", "ERROR_ID_INVALIDPARAMS"],
        condition: "装载参数失败面（@0x6f2d3a09/0x6f2d3a5b 三站；647B 体）",
        display: DisplayLink::Unverified,
        source: "E-0123 事实③+E-0246 §E",
    },
    // ── LMJoin（屏8；E-0246 §B 三元组补齐——SHAPE_ONLY 消解）──
    StringFetchSite {
        domain: PopupDomain::Screen(8),
        case: Some(0x00),
        buffer_size: Some(0x200),
        keys: &["NETERROR_NOPLAYERNAMESPECIFIED"],
        condition: "Create 路（@0x6f2cd297；装载准备 FUN_6f2e4350+FUN_6f29e8f0 回退族）",
        display: DisplayLink::DialogChain,
        source: "E-0125+E-0246 §B/F1",
    },
    StringFetchSite {
        domain: PopupDomain::Screen(8),
        case: Some(0x01),
        buffer_size: Some(0x200),
        keys: &["NETERROR_NOPLAYERNAMESPECIFIED"],
        condition: "Load 路（@0x6f2d85c7；装载准备 FUN_6f2e4350）",
        display: DisplayLink::Unverified,
        source: "E-0125+E-0246 §B/F2",
    },
    StringFetchSite {
        domain: PopupDomain::Screen(8),
        case: Some(0x06),
        buffer_size: Some(0x200),
        keys: &["NETERROR_JOINGAMEFAILED"],
        condition: "退场族（@0x6f2d4e11；注销链 FUN_6f30fa20/30ecd0+FUN_6f7c0e00）",
        display: DisplayLink::Unverified,
        source: "E-0125+E-0246 §B/F3",
    },
    // ── LMCreate（屏9；E-0246 §B 补齐）──
    StringFetchSite {
        domain: PopupDomain::Screen(9),
        case: Some(0x04),
        buffer_size: None,
        keys: &["SLOW"],
        condition: "219B 体（@0x6f2e648e；key=SLOW 非错误文案域用法——K4）",
        display: DisplayLink::Unverified,
        source: "E-0123 事实⑤+E-0246 §B/F6",
    },
    StringFetchSite {
        domain: PopupDomain::Screen(9),
        case: Some(0x06),
        buffer_size: Some(0x200),
        keys: &["NETERROR_DEFAULTERROR", "ERROR_ID_GAMENOTFOUND"],
        condition: "Cancel 族 525B 体（@0x6f2d4098/0x6f2d40b0 双站）",
        display: DisplayLink::Unverified,
        source: "E-0123+E-0246 §B/F4/F5",
    },
    // ── ViewReplay（屏13；E-0246 §B 勘正：size=None+0x10 提升变体+零弹窗链）──
    StringFetchSite {
        domain: PopupDomain::Screen(13),
        case: Some(0x00),
        buffer_size: None,
        keys: &[],
        condition:
            "OK 开始回放装载准备==0 失败支（@0x6f29d06b dest=[EBP-0x14] key=0x6f979cb4 未 dump；\
                   PUSH 0x10 跨分支前置提升变体——旧 0x200 记值〔E-0126⑤〕按 E-0246 勘正；\
                   全链=取串→strncpy 屏字段→SetText 零弹窗）",
        display: DisplayLink::TextOnly,
        source: "E-0126 事实⑤+E-0246 §B/D5",
    },
    // ── BattleNet 主屏（屏15；E-0246 §B 新增两行）──
    StringFetchSite {
        domain: PopupDomain::Screen(15),
        case: Some(0x2a),
        buffer_size: Some(0x40),
        keys: &["BNET_NEWS_NEW_ITEM_COUNT"],
        condition: "新闻条目计数（@0x6f2d9a84 dest=[EBP-0x44] 64B；+FUN_6f28c3a0+SetText）",
        display: DisplayLink::TextOnly,
        source: "E-0246 §B/F9",
    },
    StringFetchSite {
        domain: PopupDomain::Screen(15),
        case: Some(0x2d),
        buffer_size: Some(0x80),
        keys: &["BNET_CHAT_INVITE_MESSAGE"],
        condition: "聊天邀请（@0x6f2dcf2b dest=[EBP-0x70]；+音带族 FUN_6f0b5a40）",
        display: DisplayLink::Unverified,
        source: "E-0246 §B/F10",
    },
    // ── 对局内 ESC Panel 族（非 24 屏）──
    StringFetchSite {
        domain: PopupDomain::InGameEsc,
        case: Some(0x01),
        buffer_size: Some(0x100),
        keys: &[],
        condition: "SaveGamePanel 存档重命名（SaveGameSaveButton）",
        display: DisplayLink::Unverified,
        source: "E-0167 A2-5/E-0192",
    },
    StringFetchSite {
        domain: PopupDomain::InGameEsc,
        case: Some(0x02),
        buffer_size: Some(0x100),
        keys: &[],
        condition: "SaveGamePanel 覆盖确认（SaveGameDeleteButton）",
        display: DisplayLink::Unverified,
        source: "E-0167 A2-5/E-0192",
    },
    StringFetchSite {
        domain: PopupDomain::InGameEsc,
        case: Some(0x08),
        buffer_size: Some(0x100),
        keys: &[],
        condition: "SaveGamePanel 断线路（FUN_6f30eda0+FUN_6f30f960 注销后）",
        display: DisplayLink::Unverified,
        source: "E-0192 事实④",
    },
    StringFetchSite {
        domain: PopupDomain::InGameEsc,
        case: None,
        buffer_size: Some(0x400),
        keys: &[],
        condition: "MainPanel +0x168 态6 终局+提示支（域查壳 FUN_6f0b2470→SetText）",
        display: DisplayLink::Unverified,
        source: "E-0167 A2/E-0192",
    },
];

/// 「弹窗」标签证伪行（E-0246 事实④：BNet c1/c2/0xc/0xe 体内零调用——
/// 实为状态写+FUN_6f0b0450 音频族+FUN_6f2ddbd0；E-0118 语义表标签勘正，
/// [`crate::glue::bnet::semantics`] 消费注记）。
pub const DISPROVEN_POPUP_LABELS: [(u32, &str); 4] = [
    (0x01, "状态写+音频族（体内零取串/零弹窗调用）"),
    (0x02, "状态写+音频族（体内零取串/零弹窗调用）"),
    (0x0c, "状态写+音频族（体内零取串/零弹窗调用）"),
    (0x0e, "状态写+查名带（体内零取串/零弹窗调用）"),
];

// ─────────────────────────
// 非屏域调用方站点（E-0246 §B 六 caller 族——退出状态机/GOM/Chatroom/
// E-0212 装载；屏域站点见 FETCH_SITES）
// ─────────────────────────

/// 一条非屏域取串站点（调用方级——退出/重启状态机、GOM 结果屏、Chatroom
/// 门、E-0212 装载链）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallerFetchSite {
    /// 站点 VA（调用指令地址）。
    pub va: u32,
    /// 缓冲容量。
    pub buffer_size: u32,
    /// 目标缓冲（汇编 LEA EDX 形原文）。
    pub dest: &'static str,
    /// 键串。
    pub key: &'static str,
    /// 所属调用方族。
    pub caller: &'static str,
}

/// 非屏域取串站点登记表（E-0246 §B 前段 13 站钉值）。
pub const CALLER_SITES: [CallerFetchSite; 13] = [
    CallerFetchSite {
        va: 0x6f2d_7b91,
        buffer_size: 512,
        dest: "[EBP-0x204]",
        key: "ERROR_ID_DISCONNECT",
        caller: "Chatroom 门",
    },
    CallerFetchSite {
        va: 0x6f2e_5e85,
        buffer_size: 128,
        dest: "[EBP-0x84]",
        key: "UPDATE_FAILED",
        caller: "退出/重启状态机",
    },
    CallerFetchSite {
        va: 0x6f2e_5eac,
        buffer_size: 128,
        dest: "[EBP-0x84]",
        key: "PATCH_FAILED",
        caller: "退出/重启状态机",
    },
    CallerFetchSite {
        va: 0x6f2e_5ed3,
        buffer_size: 128,
        dest: "[EBP-0x84]",
        key: "OK",
        caller: "退出/重启状态机",
    },
    CallerFetchSite {
        va: 0x6f2e_5f3c,
        buffer_size: 128,
        dest: "[EBP-0x84]",
        key: "DOWNLOAD_SUCCESSFUL",
        caller: "退出/重启状态机",
    },
    CallerFetchSite {
        va: 0x6f2e_5f63,
        buffer_size: 128,
        dest: "[EBP-0x84]",
        key: "PATCH_RESTART",
        caller: "退出/重启状态机",
    },
    CallerFetchSite {
        va: 0x6f2e_5f8a,
        buffer_size: 128,
        dest: "[EBP-0x84]",
        key: "RESTART",
        caller: "退出/重启状态机",
    },
    CallerFetchSite {
        va: 0x6f2e_6004,
        buffer_size: 128,
        dest: "[EBP-0x84]",
        key: "DOWNLOADING_UPDATE",
        caller: "退出/重启状态机",
    },
    CallerFetchSite {
        va: 0x6f2e_602b,
        buffer_size: 128,
        dest: "[EBP-0x84]",
        key: "CANCEL",
        caller: "退出/重启状态机",
    },
    CallerFetchSite {
        va: 0x6f3b_310b,
        buffer_size: 128,
        dest: "[EBP-0x84]",
        key: "GAMEOVER_NEUTRAL",
        caller: "GOM 结果屏",
    },
    CallerFetchSite {
        va: 0x6f3b_3154,
        buffer_size: 128,
        dest: "[EBP-0x84]",
        key: "CONTINUE_PLAYING",
        caller: "GOM 结果屏",
    },
    CallerFetchSite {
        va: 0x6f3b_31fe,
        buffer_size: 128,
        dest: "[EBP-0x84]",
        key: "RESTART_MISSION",
        caller: "GOM 结果屏",
    },
    CallerFetchSite {
        va: 0x6f28_515b,
        buffer_size: 16,
        dest: "[ESI+0x118]",
        key: "LOCAL_PLAYER",
        caller: "E-0212 装载链（对象字段 dest 形）",
    },
];

// ─────────────────────────
// 真弹窗链（E-0246 事实②③——显示/关闭/模态）
// ─────────────────────────

/// 显示编排体 VA（FUN_6f29e8f0；`kind 令牌 p1, callback p2, p3, p4, p5；
/// 帧类@ECX, 文案@EDX`）。
pub const DIALOG_DISPLAY_VA: u32 = 0x6f29_e8f0;
/// 关闭体 VA（FUN_6f28db50；`kind@ECX, flag@EDX`）。
pub const DIALOG_CLOSE_VA: u32 = 0x6f28_db50;
/// 模式选择体 VA（FUN_6f29c500；param∈{0,1,2,3}）。
pub const DIALOG_MODE_SELECT_VA: u32 = 0x6f29_c500;
/// 模态查询体 VA（FUN_6f292320）。
pub const DIALOG_MODAL_QUERY_VA: u32 = 0x6f29_2320;
/// 弹窗帧单例槽（DAT_6fbe535c；懒建，引用=30 站）。
pub const DIALOG_SINGLETON_SLOT: u32 = 0x6fbe_535c;
/// 弹窗帧名（'DialogWar3'@0x6f9780d4；E-0178 FDF 档同帧闭环）。
pub const DIALOG_FRAME_NAME: &str = "DialogWar3";
/// 弹窗 FDF 档（E-0178 装配函数族八名绑定源）。
pub const DIALOG_FDF_PATH: &str = "UI\\FrameDef\\Glue\\DialogWar3.fdf";
/// 模式模板表（@0x6f97587c 四指针；模式 3 复用 1 的模板）。
pub const DIALOG_MODE_TEMPLATES: [&str; 4] = [
    "ui\\widgets\\glues\\dialogbox-message.blp",
    "ui\\widgets\\glues\\dialogbox-error.blp",
    "ui\\widgets\\glues\\dialogbox-question.blp",
    "ui\\widgets\\glues\\dialogbox-error.blp",
];
/// 关闭回投 staging 槽（{+0xc=单例, +8=保存 kind, +0x10=ECX}）。
pub const DIALOG_CLOSE_STAGING_SLOT: u32 = 0x6fb6_8f00;
/// 关闭回投事件键（事件描述符 +0x1c——slot3 case 族键）。
pub const DIALOG_CLOSE_EVENT_KEY: u32 = 0x4009_0064;
/// 关闭回投处理器表（描述符 +0x14=0x6f95cd30 三联组；哨=0x6f031fb0
/// @E-0062 同址）。
pub const DIALOG_CLOSE_HANDLER_TABLE: u32 = 0x6f95_cd30;
/// 显示缩放字面（FUN_6f0bd7c0(max(MIN, 取值+BIAS))——业务名未证=未决⑥）。
pub const DIALOG_SCALE_MIN: f32 = 0.1613;
pub const DIALOG_SCALE_BIAS: f32 = 0.1333_75;

/// 按钮组显隐编排（+0x1a0/+0x1a4/+0x1a8 三按钮组帧；E-0246 事实②）：
/// 模式 0/1/3=A 显 B/C 隐；模式 2=A 隐 B/C 显。返回 `[A, B, C]` 可见位。
pub const fn dialog_button_visibility(mode: u8) -> [bool; 3] {
    match mode & 3 {
        0 | 1 | 3 => [true, false, false],
        _ => [false, true, true],
    }
}

/// 模态查询谓词（FUN_6f292320：单例≠0 ∧ (+0xb0&3)==0 ∧ [+0x170]==3——
/// 即模式 3〔error 模板〕为模态门面；输入=三域显式值）。
pub const fn dialog_modal_visible(
    singleton_present: bool,
    b0_and_3: u32,
    stored_mode: u32,
) -> bool {
    singleton_present && b0_and_3 == 0 && stored_mode == 3
}

// ─────────────────────────
// 响应处理器形状（E-0126 事实⑦ 孪生对 + MainMenu kind 分流族；
// E-0246 事实③ kind=站点约定令牌模型勘正）
// ─────────────────────────

/// kind 判别器（`param+0x14` 分流值的结构化承载——E-0246 事实③：值域=
/// 站点约定令牌非全局枚举；分支命中序=表序，`Rest` 恒兜底）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KindMatcher {
    /// 单值判别（伪码 `== N`）。
    Eq(u32),
    /// 多值命中（伪码 `0/5` 形）。
    AnyOf(&'static [u32]),
    /// 兜底支（伪码「其他」/「0/5/其他」补集形）。
    Rest,
}

impl KindMatcher {
    /// 观测 kind 命中判定（纯函数；`Rest` 恒真）。
    pub fn matches(&self, observed: u32) -> bool {
        match self {
            Self::Eq(k) => *k == observed,
            Self::AnyOf(ks) => ks.contains(&observed),
            Self::Rest => true,
        }
    }
}

/// 一条响应分支（判别值原文 + 结构化判别器 + 动作形状；不猜执行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResponseBranch {
    /// `param+0x14`（kind）判别值原文（"==1"/"==5"/"0/5"/"其他" 等）。
    pub kind: &'static str,
    /// 结构化判别器（与 `kind` 原文同义；回投路径消费面）。
    pub matcher: KindMatcher,
    /// 分支动作形状（按证据行原文口径；E-0246 后「弹窗 0xNNN」=
    /// 取串缓冲容量）。
    pub action: &'static str,
}

/// 一个弹窗响应处理器（注销对 + kind 三分支族）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PopupResponseSite {
    /// 处理器体 VA（孪生对取首；对值见 `twin_pair`）。
    pub handler_va: u32,
    /// 孪生对第二体 VA（无孪生=None）。
    pub twin_pair: Option<u32>,
    /// 承载位（屏, case）。
    pub sites: &'static [(u8, u32)],
    pub branches: &'static [ResponseBranch],
    pub source: &'static str,
}

/// 弹窗响应处理器登记表（E-0126 事实⑦ 两孪生对 + MainMenu 三 kind 分流；
/// E-0246 勘正注记见各分支文案）。
pub const RESPONSE_SITES: [PopupResponseSite; 5] = [
    // VR case4 ≡ LS case3（弹窗确认路孪生；token 集全等）
    PopupResponseSite {
        handler_va: 0x6f2c_c180,
        twin_pair: Some(0x6f2c_b820),
        sites: &[(13, 0x04), (14, 0x03)],
        branches: &[
            ResponseBranch {
                kind: "==1",
                matcher: KindMatcher::Eq(1),
                action: "this+0xc==0x200（屏状态域——E-0246 勘正非窗型镜像）→CSaveGame 构造+\
                         FUN_6f22fb40+FUN_6f283320(0x200 联机形)；其他→取串 0x20+FUN_6f283320(9 参形)",
            },
            ResponseBranch {
                kind: "==5",
                matcher: KindMatcher::Eq(5),
                action: "取串 0x100",
            },
            ResponseBranch {
                kind: "其他",
                matcher: KindMatcher::Rest,
                action: "取串+FUN_6f29e8f0 显示+FUN_6f30d6f0+FUN_6f7c0e00(3)",
            },
        ],
        source: "E-0126 事实⑦+E-0246 事实③",
    },
    // VR case5 ≡ LS case4（弹窗路孪生）
    PopupResponseSite {
        handler_va: 0x6f2d_3e60,
        twin_pair: Some(0x6f2d_3b90),
        sites: &[(13, 0x05), (14, 0x04)],
        branches: &[
            ResponseBranch {
                kind: "0/5",
                matcher: KindMatcher::AnyOf(&[0, 5]),
                action: "取串 0x100",
            },
            ResponseBranch {
                kind: "==1",
                matcher: KindMatcher::Eq(1),
                action: "FUN_6f30eda0+FUN_6f30f960 注销（无取串）",
            },
            ResponseBranch {
                kind: "其他",
                matcher: KindMatcher::Rest,
                action: "取串+FUN_6f7c0e00(3)",
            },
        ],
        source: "E-0126 事实⑦+E-0246 事实③",
    },
    // MainMenu case0x14（档案面；Partial——kind 其余值未逐句）
    PopupResponseSite {
        handler_va: 0x6f2c_bb40,
        twin_pair: None,
        sites: &[(2, 0x14)],
        branches: &[
            ResponseBranch {
                kind: "==1 且 this+0xc==0x200",
                matcher: KindMatcher::Eq(1),
                action: "档案面调用（this+0xc=屏状态域联机会话形——E-0246 勘正非窗型镜像；\
                         kind==1 外另有 this+0xc 守卫，判别器只承载 kind 面）",
            },
            ResponseBranch {
                kind: "其余值",
                matcher: KindMatcher::Rest,
                action: "未逐句（E-0121 Partial 沿留）",
            },
        ],
        source: "E-0121 A 节+E-0246 事实③",
    },
    // MainMenu case0x15
    PopupResponseSite {
        handler_va: 0x6f2d_3c80,
        twin_pair: None,
        sites: &[(2, 0x15)],
        branches: &[
            ResponseBranch {
                kind: "==1",
                matcher: KindMatcher::Eq(1),
                action: "注册（无取串）",
            },
            ResponseBranch {
                kind: "0/5/其他",
                matcher: KindMatcher::Rest,
                action: "取串 0x100+FUN_6f29e8f0 显示",
            },
        ],
        source: "E-0121 A 节+E-0246 事实③",
    },
    // MainMenu case0x1c
    PopupResponseSite {
        handler_va: 0x6f2c_c960,
        twin_pair: None,
        sites: &[(2, 0x1c)],
        branches: &[
            ResponseBranch {
                kind: "==1",
                matcher: KindMatcher::Eq(1),
                action: "延迟切屏 +0x250=8 LocalMultiplayerJoin（无取串）",
            },
            ResponseBranch {
                kind: "其他",
                matcher: KindMatcher::Rest,
                action: "取串 0x200",
            },
        ],
        source: "E-0121 A 节+E-0246 事实③",
    },
];

/// 按屏查取串站点（glue 屏域；对局内域不返回）。
pub fn requests_for_screen(screen: u8) -> impl Iterator<Item = &'static StringFetchSite> {
    FETCH_SITES
        .iter()
        .filter(move |s| s.domain == PopupDomain::Screen(screen))
}

/// 按（屏, case）查响应处理器站点（回投路径消费面第一跳）。
pub fn response_site_at(screen: u8, case: u32) -> Option<&'static PopupResponseSite> {
    RESPONSE_SITES
        .iter()
        .find(|s| s.sites.contains(&(screen, case)))
}

/// 响应 kind 分流（回投路径消费面第二跳：观测事件 kind → 命中分支；
/// 命中序=表序，`Rest` 兜底——各站点表尾恒有兜底支）。
///
/// 观测 kind 的**来源**（关闭 staging → 事件 +0x14 的搬运一跳）=
/// e0246 未决①，调用方以显式输入承载不猜。
pub fn response_dispatch(site: &PopupResponseSite, observed_kind: u32) -> &ResponseBranch {
    site.branches
        .iter()
        .find(|b| b.matcher.matches(observed_kind))
        .expect("各站点表尾恒有 KindMatcher::Rest 兜底支")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 取串原语 VA 与 skirmish_play 表同址（跨模块单一源互证）。
    #[test]
    fn get_string_va_cross_module() {
        assert_eq!(
            FN_GET_STRING,
            crate::glue::cases::skirmish_play::FN_PLAY_GET_STRING
        );
    }

    /// 缓冲容量值域闭合：登记表实参 ⊆ 观测族。
    #[test]
    fn buffer_sizes_in_family() {
        for s in FETCH_SITES.iter() {
            if let Some(sz) = s.buffer_size {
                assert!(
                    BUFFER_SIZE_FAMILY.contains(&sz),
                    "登记容量 {sz:#x} 不在观测族",
                );
            }
        }
        for s in CALLER_SITES.iter() {
            assert!(
                BUFFER_SIZE_FAMILY.contains(&s.buffer_size),
                "调用方容量 {:#x} 不在观测族",
                s.buffer_size
            );
        }
    }

    /// 调用点域有效性：glue 屏域的屏枚举在支持域内。
    #[test]
    fn screen_domains_valid() {
        let mut domains = FETCH_SITES.iter().map(|s| s.domain);
        for d in domains.by_ref() {
            if let PopupDomain::Screen(i) = d {
                assert!(
                    crate::glue::screenmgr::SUPPORTED_SCREENS.contains(&i),
                    "屏 {i} 不在支持域"
                );
            }
        }
    }

    /// E-0246 钉值锚：LMJ/LMC/Campaign/CCamp/BNet 键+容量；VR c0 勘正。
    #[test]
    fn e0246_pinned_sites() {
        let lmj0 = outcome_at(8, Some(0x00)).expect("LMJ c0");
        assert_eq!(lmj0.buffer_size, Some(0x200));
        assert_eq!(lmj0.keys, &["NETERROR_NOPLAYERNAMESPECIFIED"]);
        assert_eq!(lmj0.display, DisplayLink::DialogChain);
        let lmc6 = outcome_at(9, Some(0x06)).expect("LMC c6");
        assert_eq!(
            lmc6.keys,
            &["NETERROR_DEFAULTERROR", "ERROR_ID_GAMENOTFOUND"]
        );
        let camp = outcome_at(7, Some(0x0f)).expect("Campaign c0xf");
        assert_eq!(camp.buffer_size, Some(0x100));
        // CCamp c4 与 Campaign c0xf 三元组级孪生（键+容量同）。
        let ccamp = outcome_at(6, Some(0x04)).expect("CCamp c4");
        assert_eq!(
            (ccamp.buffer_size, ccamp.keys),
            (camp.buffer_size, camp.keys),
            "E-0246 F7 孪生全等"
        );
        let bnet2a = outcome_at(15, Some(0x2a)).expect("BNet 0x2a");
        assert_eq!(
            (bnet2a.buffer_size, bnet2a.keys),
            (Some(0x40), &["BNET_NEWS_NEW_ITEM_COUNT"][..])
        );
        let vr0 = outcome_at(13, Some(0x00)).expect("VR c0");
        assert_eq!(vr0.buffer_size, None, "size 跨分支前置提升（0x10 变体）");
        assert_eq!(vr0.display, DisplayLink::TextOnly, "零弹窗链勘正");
    }

    /// 响应孪生对值与 cases 表常量同址（跨模块单一源互证）。
    #[test]
    fn response_twins_cross_module() {
        use crate::glue::cases::{TWIN_POPUP_CONFIRM_VR_LS, TWIN_POPUP_RESULT_VR_LS};
        let confirm = RESPONSE_SITES
            .iter()
            .find(|s| s.sites.contains(&(13, 0x04)))
            .expect("VR4 响应行在场");
        assert_eq!(
            (confirm.handler_va, confirm.twin_pair),
            (TWIN_POPUP_CONFIRM_VR_LS.0, Some(TWIN_POPUP_CONFIRM_VR_LS.1))
        );
        let result = RESPONSE_SITES
            .iter()
            .find(|s| s.sites.contains(&(13, 0x05)))
            .expect("VR5 响应行在场");
        assert_eq!(
            (result.handler_va, result.twin_pair),
            (TWIN_POPUP_RESULT_VR_LS.0, Some(TWIN_POPUP_RESULT_VR_LS.1))
        );
    }

    /// 请求解析三态（E-0246 后：命中=具体站点；无行=None；对局内域隔离）。
    #[test]
    fn outcome_at_three_states() {
        assert!(outcome_at(2, Some(0x05)).is_some());
        assert_eq!(
            outcome_at(2, Some(0x05)).unwrap().buffer_size,
            Some(0x200),
            "旧「窗型」列改载缓冲容量"
        );
        // 非 case 通道行（Loading 槽55 体 / Options 槽11 渲染覆写）。
        assert_eq!(outcome_at(1, None).unwrap().buffer_size, Some(0x80));
        assert_eq!(outcome_at(3, None).unwrap().buffer_size, Some(0x200));
        // BNet 新增两行。
        assert!(outcome_at(15, Some(0x2a)).is_some());
        assert!(outcome_at(15, Some(0x2d)).is_some());
        // 无取串行。
        assert_eq!(outcome_at(2, Some(0x00)), None);
        assert_eq!(outcome_at(1, Some(0x00)), None);
        // 对局内 ESC 域不出现在屏域解析（域隔离）。
        assert_eq!(outcome_at(4, Some(0x01)), None);
    }

    /// 显示链域：模式模板/按钮组/模态谓词（E-0246 事实②钉值）。
    #[test]
    fn dialog_chain_anchors() {
        assert_eq!(DIALOG_FRAME_NAME, "DialogWar3");
        assert_eq!(
            DIALOG_MODE_TEMPLATES[2],
            "ui\\widgets\\glues\\dialogbox-question.blp"
        );
        assert_eq!(
            DIALOG_MODE_TEMPLATES[3], DIALOG_MODE_TEMPLATES[1],
            "模式 3 复用 1 模板"
        );
        assert_eq!(
            dialog_button_visibility(0),
            [true, false, false],
            "模式 0：A 显 B/C 隐"
        );
        assert_eq!(
            dialog_button_visibility(2),
            [false, true, true],
            "模式 2：A 隐 B/C 显"
        );
        assert_eq!(
            dialog_button_visibility(3),
            [true, false, false],
            "模式 3：A 显 B/C 隐"
        );
        assert!(dialog_modal_visible(true, 0, 3));
        assert!(!dialog_modal_visible(true, 0, 0));
        assert!(!dialog_modal_visible(true, 2, 3));
        assert!(!dialog_modal_visible(false, 0, 3));
        assert_eq!(DIALOG_CLOSE_EVENT_KEY, 0x4009_0064);
        assert_eq!(DIALOG_CLOSE_HANDLER_TABLE, 0x6f95_cd30);
    }

    /// BNet c1/c2/0xc/0xe 证伪行与语义表改写行同集（跨模块一致性）。
    #[test]
    fn disproven_labels_cover_bnet_rows() {
        let cases: Vec<u32> = DISPROVEN_POPUP_LABELS.iter().map(|(c, _)| *c).collect();
        assert_eq!(cases, vec![0x01, 0x02, 0x0c, 0x0e]);
    }

    /// kind 判别器三型命中语义（Eq/AnyOf/Rest）。
    #[test]
    fn kind_matcher_semantics() {
        assert!(KindMatcher::Eq(1).matches(1));
        assert!(!KindMatcher::Eq(1).matches(5));
        assert!(KindMatcher::AnyOf(&[0, 5]).matches(0));
        assert!(KindMatcher::AnyOf(&[0, 5]).matches(5));
        assert!(!KindMatcher::AnyOf(&[0, 5]).matches(2));
        assert!(KindMatcher::Rest.matches(0));
        assert!(KindMatcher::Rest.matches(u32::MAX));
    }

    /// 回投路径两跳（response_site_at → response_dispatch）：孪生对同站
    /// 点+逐 kind 分流命中（E-0126 事实⑦/E-0246 事实③——分支命中序=表序）。
    #[test]
    fn response_dispatch_two_hops() {
        // 第一跳：孪生对两承载位同站点。
        let vr4 = response_site_at(13, 0x04).expect("VR4 站点");
        let ls3 = response_site_at(14, 0x03).expect("LS3 站点");
        assert_eq!(vr4.handler_va, ls3.handler_va, "孪生对同站点");
        // 第二跳：==1 确认支 / ==5 / 其他兜底。
        assert_eq!(response_dispatch(vr4, 1).kind, "==1");
        assert_eq!(response_dispatch(vr4, 5).kind, "==5");
        assert_eq!(response_dispatch(vr4, 2).kind, "其他");
        // VR5：0/5 多值支先于 ==1 命中（表序）。
        let vr5 = response_site_at(13, 0x05).expect("VR5 站点");
        assert_eq!(response_dispatch(vr5, 0).kind, "0/5");
        assert_eq!(response_dispatch(vr5, 5).kind, "0/5");
        assert_eq!(response_dispatch(vr5, 1).kind, "==1");
        assert_eq!(response_dispatch(vr5, 3).kind, "其他");
        // MainMenu 三族。
        assert_eq!(response_site_at(2, 0x15).unwrap().branches[0].kind, "==1");
        assert_eq!(
            response_dispatch(response_site_at(2, 0x1c).unwrap(), 1).kind,
            "==1"
        );
        assert_eq!(
            response_dispatch(response_site_at(2, 0x1c).unwrap(), 4).kind,
            "其他"
        );
        // 无站点承载位=None（如 MM case0x05 无响应行）。
        assert!(response_site_at(2, 0x05).is_none());
    }

    /// 各站点表尾恒有 Rest 兜底支（response_dispatch expect 前置契约）。
    #[test]
    fn response_sites_rest_fallback_invariant() {
        for site in RESPONSE_SITES.iter() {
            assert!(
                site.branches.iter().any(|b| b.matcher == KindMatcher::Rest),
                "站点 {:#x} 缺 Rest 兜底支",
                site.handler_va
            );
        }
    }
}
