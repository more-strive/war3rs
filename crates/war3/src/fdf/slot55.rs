//! 槽55 绑定机制（`fdf::slot55`，P1 线一刀②）。
//!
//! 证据：`docs/evidence/e0070.md`（事实① 槽55 助手族机制闭环：FUN_6f09ef40
//! 顺序消费/查子帧 + FUN_6f09c700 FDF 节点→屏幕持有者登记 + 逐屏按钮族三步
//! 「创建→CControlSet 挂链→事件接线」）+ E-0163（① FUN_6f09f000 步进器体
//! 定案=名字哈希查子帧、③ Hilighted 装载表 @0x6f95cbc0 2 条 +NULL 终止、
//! 槽63 do-while 遍历、FUN_6f18e490 intern 登记体）+ E-0166（三屏槽55 字段级
//! 三元组全表 MM15/SP19/SS32 + 字段写站形「帧指针引用计数 ++→旧值 --/零释放
//! →[this+off]=帧」+ 查名机制寄存器流：名字走 ECX、外层粗键恒 0）+
//! E-0165（§B2 CLoading 槽55 `FUN_6f2bd430` 残面：13 顺序绑定对表〔勘误
//! E-0124「×11」〕+ 三段非空门 + `+0x1e4` 双分支矩阵 + CLoadingPlayerSlot
//! 数组带全链）+ E-0101（注册对三步链：查子控件→CControlSet 集挂→
//! FUN_6f0bf020(事件,屏,1)）。
//!
//! 装配全序（E-0166 事实①/②）：
//! ```text
//! 屏槽55 loader（逐屏覆写体）
//!   ├─ FUN_6f09c700 公共头：FDF 节点→屏幕持有者登记（node[6]=this）
//!   ├─ 查名族 FUN_6f2c3840(名,id,使能)/FUN_6f2c38c0(名,id) / 裸查 FUN_6f09ef40
//!   │     └─ 帧指针引用计数 ++（+4）→ 旧值 --/零释放 → [this+off]=帧
//!   ├─ FUN_6f0bf020(id, this, 1) 事件注册（注册对名→事件号）
//!   └─ vt+0x10c(使能态) / FUN_6f7c0920 音频挂接（helper 三参变体）
//! ```
//!
//! **未证处不实现**：外层粗键非 0 用户集与 FUN_6f09fee0/6f09fa70 调用方全景
//! （E-0166 未决⑤）；Hilighted/Disabled 值 0x64/0x65 的消费方（0x18 带名→值
//! 注册表的读方未证——本面只落装载与 intern 面）；SS 动态数组 +0x264 消费方
//! 遍历；vt+0x10c 使能位与 DAT_6fbe55a8 显示门业务语义；`FUN_6f029ab0()`
//! 返回值业务名（网关/BN 可用性候选，未逐句）；CLoading LoadingBar 进度值
//! 写方（E-0165 未决③，E-0206 收窄中——运行期，不实现不猜）；帧显隐
//! vt+0xd0/vt+0xd4 的**极性**（E-0165 §⑥ 原口径「0xd0 显」与 E-0177 勘误
//! 候选「0xd4=显示/0xd0=隐藏」相反，归归属窗复核——矩阵只落槽位形状级）。
//! 字段偏移全部按 E-0166/E-0165 对表原样转录，不推广到未对表屏。

use super::cframe::{FrameArena, FrameId};

// ─────────────────────────
// 活档锚常量
// ─────────────────────────

/// 槽55 机制锚（E-0070/E-0163/E-0166）。
pub mod targets {
    /// 公共头 `FUN_6f09c700`：名字哈希桶表（DAT_6fbb9dc0/9dc8）查/建后
    /// node[6]=this——FDF 节点→屏幕持有者登记（与查名步进器两表并存，E-0163 ②）。
    pub const HOLDER_REGISTER: u32 = 0x6f09_c700;
    /// 屏幕持有者登记桶表/掩码全局（DAT_6fbb9dc0/DAT_6fbb9dc8）。
    pub const HOLDER_BUCKET_TABLE: usize = 0x6fbb_9dc0;
    pub const HOLDER_BUCKET_MASK: usize = 0x6fbb_9dc8;
    /// 持有者节点 [6]=屏幕（dword idx 6）。
    pub const HOLDER_NODE_SCREEN: usize = 6;

    /// helper 三参变体 `FUN_6f2c3840(名,id,使能态)`：查名+注册+vt+0x10c(使能)
    /// +FUN_6f7c0920 音频挂接（MainMenu/BNMain 用）。
    pub const HELPER_THREE_PARAM: u32 = 0x6f2c_3840;
    /// helper 变体 `FUN_6f2c38c0(名,id)`：查名+注册（无使能位；SP 用）。
    pub const HELPER_NO_ENABLE: u32 = 0x6f2c_38c0;
    /// 音频挂接 `FUN_6f7c0920`（CControlSet 集加挂；E-0101 事实①——E-0070
    /// 「音频挂接」假设已由 E-0163 勘误为 CControlSet 挂链）。
    pub const CONTROL_SET_ADD: u32 = 0x6f7c_0920;
    /// 事件注册原语 `FUN_6f0bf020(id, 屏, 1)`（0x40090064 标准通道）。
    pub const EVENT_REGISTER: u32 = 0x6f0b_f020;
    /// 列族注册原语 `FUN_6f0ac5f0`（0x400c0064；SS 列族/TeamsButton）。
    pub const EVENT_REGISTER_COLUMN: u32 = 0x6f0a_c5f0;
    /// 禁用/显示调用形状（vt+0x10c / vt+0xd0；SS ReplaySavedButton）。
    pub const VT_ENABLE_OFF: usize = 0x10c;
    pub const VT_SHOW_OFF: usize = 0xd0;

    /// **Hilighted 装载表 @0x6f95cbc0**：8B 记录对 `{dword 名指针, dword 值}`，
    /// 恰 2 条 +NULL 名指针终止（E-0163 ③）。表头名串 "Hilighted"@0x6f95cbd8、
    /// "Disabled"@0x6f95cbe4。
    pub const HILIGHT_TABLE_VA: u32 = 0x6f95_cbc0;
    pub const HILIGHT_NAME_VA: u32 = 0x6f95_cbd8;
    pub const DISABLED_NAME_VA: u32 = 0x6f95_cbe4;
    /// 表记录值：Hilighted→0x64(100)、Disabled→0x65(101)。
    pub const SKIN_VALUE_HILIGHTED: u32 = 0x64;
    pub const SKIN_VALUE_DISABLED: u32 = 0x65;
    /// 槽63 遍历体 `FUN_6f0bf210`（do-while：i*8 步进，终止查 PTR[i*2]==0）。
    pub const SKIN_TABLE_WALK: u32 = 0x6f0b_f210;
    /// intern 登记体 `FUN_6f18e490`（Ordinal_590 取键→FUN_6f18dc30 GetOrAdd→
    /// node[0]=键；node[5] 变更释放旧柄+intern 新串；node[6]=值）。
    pub const SKIN_INTERN: u32 = 0x6f18_e490;
    /// 0x18 带 GetOrAdd `FUN_6f18dc30`（与 E-0149 五孪生同构异带）。
    pub const SKIN_GET_OR_ADD: u32 = 0x6f18_dc30;
    /// 版本化资产名格式（E-0166 ①：WarCraftIIILogo "MainMenuLogo_V%d" 经
    /// FUN_6f324ad0→vt+0xe8 安装）。
    pub const LOGO_INSTALL_VT_OFF: usize = 0xe8;
    /// BattleNet 可用门 `FUN_6f029ab0`（返回值业务名=未决②沿留）。
    pub const BATTLE_NET_GATE: u32 = 0x6f02_9ab0;
}

// ─────────────────────────
// E-0166 三屏三元组表（测试锚，原样转录）
// ─────────────────────────

/// 一条槽55 装载行（E-0166 三元组：名字→事件 id→字段偏移→FDF 帧）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindRow {
    /// 固定名行（helper 族带事件 id；裸查族无事件）。
    Fixed {
        name: &'static str,
        /// helper 族事件 id（`Some`）；裸查族 `None`。
        event: Option<u32>,
        /// 字段偏移（`None` = 锚点装配临时柄不入字段，E-0166 ①RealmListContainer）。
        field: Option<u32>,
        /// FDF 帧类型（非 FDF 行 = "非FDF"）。
        kind: &'static str,
        /// helper 三参变体（使能态 vt+0x10c；MainMenu/裸查带门行）。
        enable_gate: bool,
        /// 注册通道（默认标准 0x40090064；SS 列族/TeamsButton 走列族）。
        column_channel: bool,
    },
    /// 批名循环行（ScoreScreen：`名%d` ×count，字段基址+步进，事件基值+步进）。
    Loop {
        name_fmt: &'static str,
        count: u32,
        field_base: u32,
        field_stride: u32,
        event_base: u32,
        event_stride: u32,
        kind: &'static str,
        column_channel: bool,
    },
}

impl BindRow {
    /// 展开为逐字段行（Loop 展开；Fixed 原样单行）。
    pub fn expand(&self) -> Vec<ExpandedRow> {
        match self {
            BindRow::Fixed {
                name,
                event,
                field,
                kind,
                enable_gate,
                column_channel,
            } => {
                vec![ExpandedRow {
                    name: (*name).to_string(),
                    event: *event,
                    field: *field,
                    kind: (*kind).to_string(),
                    enable_gate: *enable_gate,
                    column_channel: *column_channel,
                }]
            }
            BindRow::Loop {
                name_fmt,
                count,
                field_base,
                field_stride,
                event_base,
                event_stride,
                kind,
                column_channel,
            } => (0..*count)
                .map(|i| ExpandedRow {
                    name: name_fmt.replace("%d", &i.to_string()),
                    event: Some(event_base + i * event_stride),
                    field: Some(field_base + i * field_stride),
                    kind: (*kind).to_string(),
                    enable_gate: false,
                    column_channel: *column_channel,
                })
                .collect(),
        }
    }
}

/// 展开后的装载行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpandedRow {
    pub name: String,
    pub event: Option<u32>,
    pub field: Option<u32>,
    pub kind: String,
    pub enable_gate: bool,
    pub column_channel: bool,
}

/// 一屏的槽55 装载表（E-0166 ①②③ 原序转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindTable {
    /// 屏枚举（builders 序）。
    pub index: u8,
    /// 屏类（E-0064 RTTI 定名）。
    pub class: &'static str,
    /// 槽55 覆写体 VA（= overrides 槽55 行同址交叉锚）。
    pub slot55_va: u32,
    pub rows: &'static [BindRow],
}

/// CMainMenu 槽55 FUN_6f2be270 三元组全表（E-0166 事实①，15 条）。
pub const MAIN_MENU_TABLE: BindTable = BindTable {
    index: 2,
    class: "CMainMenu",
    slot55_va: 0x6f2b_e270,
    rows: &[
        BindRow::Fixed {
            name: "SinglePlayerButton",
            event: Some(0),
            field: Some(0x224),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "BattleNetButton",
            event: Some(1),
            field: Some(0x228),
            kind: "GLUETEXTBUTTON",
            enable_gate: true,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LocalAreaNetworkButton",
            event: Some(3),
            field: Some(0x230),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "OptionsButton",
            event: Some(4),
            field: Some(0x234),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "CreditsButton",
            event: Some(5),
            field: Some(0x238),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "ExitButton",
            event: Some(12),
            field: Some(0x23c),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "RealmSelectOKButton",
            event: Some(18),
            field: Some(0x240),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "RealmSelectCancelButton",
            event: Some(19),
            field: Some(0x244),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "RealmButton",
            event: None,
            field: Some(0x22c),
            kind: "GLUEBUTTON",
            enable_gate: true,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "ControlLayer",
            event: None,
            field: Some(0x21c),
            kind: "FRAME",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "WarCraftIIILogo",
            event: None,
            field: Some(0x20c),
            kind: "SPRITE",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "RealmSelect",
            event: None,
            field: Some(0x220),
            kind: "FRAME",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "RealmListContainer",
            event: None,
            field: None,
            kind: "FRAME",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "CTextFrame(代码建)",
            event: None,
            field: Some(0x24c),
            kind: "非FDF",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "子屏递归工厂",
            event: None,
            field: Some(0x248),
            kind: "非FDF",
            enable_gate: false,
            column_channel: false,
        },
    ],
};

/// CSinglePlayerMenu 槽55 FUN_6f2bf6c0 三元组全表（E-0166 事实②，19 条）。
pub const SINGLE_PLAYER_TABLE: BindTable = BindTable {
    index: 4,
    class: "CSinglePlayerMenu",
    slot55_va: 0x6f2b_f6c0,
    rows: &[
        BindRow::Fixed {
            name: "CancelButton",
            event: Some(6),
            field: Some(0x2bc),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "CampaignButton",
            event: Some(0),
            field: Some(0x294),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadSavedButton",
            event: Some(1),
            field: Some(0x298),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "ViewReplayButton",
            event: Some(2),
            field: Some(0x29c),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "SkirmishButton",
            event: Some(3),
            field: Some(0x2a4),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "CustomCampaignButton",
            event: Some(4),
            field: Some(0x2ac),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "AddProfileButton",
            event: Some(7),
            field: Some(0x284),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "DeleteProfileButton",
            event: Some(8),
            field: Some(0x288),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "SelectProfileButton",
            event: Some(9),
            field: Some(0x28c),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "CancelPanel",
            event: None,
            field: Some(0x2b8),
            kind: "FRAME",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "MainPanel",
            event: None,
            field: Some(0x290),
            kind: "FRAME",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "ProfileNameText",
            event: None,
            field: Some(0x2b4),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "ProfileButton",
            event: None,
            field: Some(0x2b0),
            kind: "GLUEBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "ViewReplayBackdrop",
            event: None,
            field: Some(0x2a0),
            kind: "BACKDROP",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "SkirmishBackdrop",
            event: None,
            field: Some(0x2a8),
            kind: "BACKDROP",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "ProfilePanel",
            event: None,
            field: Some(0x278),
            kind: "FRAME",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "NewProfileEditBox",
            event: None,
            field: Some(0x27c),
            kind: "EDITBOX",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "ProfileListContainer",
            event: None,
            field: None,
            kind: "FRAME",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "子屏递归工厂",
            event: None,
            field: Some(0x280),
            kind: "非FDF",
            enable_gate: false,
            column_channel: false,
        },
    ],
};

/// CScoreScreen 槽55 FUN_6f2bed30 三元组全表（E-0166 事实③；批名族三组 +
/// TeamsButton 列族 + 常规直发族）。
pub const SCORE_SCREEN_TABLE: BindTable = BindTable {
    index: 12,
    class: "CScoreScreen",
    slot55_va: 0x6f2b_ed30,
    rows: &[
        BindRow::Fixed {
            name: "ScoreScreenPageTab",
            event: None,
            field: Some(0x24c),
            kind: "MODEL",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "ScoreScreenBackground",
            event: None,
            field: Some(0x250),
            kind: "MODEL",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "ScoreScreenTeamsButton",
            event: Some(10),
            field: Some(0x1f4),
            kind: "GLUECHECKBOX",
            enable_gate: false,
            column_channel: true,
        },
        BindRow::Fixed {
            name: "ScoreScreenTabTextSelected",
            event: None,
            field: Some(0x258),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "ScoreScreenSaveReplayButton",
            event: Some(0xb),
            field: Some(0x280),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "ScoreScreenReplaySavedButton",
            event: None,
            field: Some(0x284),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "ScoreScreenOkButton",
            event: Some(0xd),
            field: Some(0x278),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "ScoreScreenTeamColorButton",
            event: Some(0xe),
            field: Some(0x27c),
            kind: "GLUEBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "ScoreScreenElapsedTimeValue",
            event: None,
            field: Some(0x28c),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Loop {
            name_fmt: "ScoreScreenTabButton%d",
            count: 4,
            field_base: 0x1b8,
            field_stride: 4,
            event_base: 0,
            event_stride: 1,
            kind: "BUTTON",
            column_channel: false,
        },
        BindRow::Loop {
            name_fmt: "ScoreScreen5ColumnButton%d",
            count: 5,
            field_base: 0x1cc,
            field_stride: 4,
            event_base: 5,
            event_stride: 1,
            kind: "GLUECHECKBOX",
            column_channel: true,
        },
        BindRow::Loop {
            name_fmt: "ScoreScreen4ColumnButton%d",
            count: 4,
            field_base: 0x1e4,
            field_stride: 4,
            event_base: 5,
            event_stride: 1,
            kind: "GLUECHECKBOX",
            column_channel: true,
        },
    ],
};

// ─────────────────────────
// E-0165 CLoading 槽55 残面（13 顺序绑定对表 + 三段门 + 0x1e4 矩阵 +
// CLoadingPlayerSlot 数组带；`FUN_6f2bd430` 1448B/43 块——E-0064「6,057B」
// 勘误候选）
// ─────────────────────────

/// E-0165 §B2 CLoading 面锚（CLoadingPlayerSlot 数组带全链 + 槽55 体/旗标）。
pub mod loading_targets {
    /// 槽55 装载体 `FUN_6f2bd430`（= overrides 表 Loading 槽55 行；体
    /// 1448B 单段 43 块 0x6f2bd430..0x6f2bd9d7）。
    pub const SLOT55_VA: u32 = 0x6f2b_d430;
    pub const SLOT55_BODY_BYTES: u32 = 1448;
    /// `+0x1e4` 自定义装载屏资产在场旗标（近战路=0/自定义战役路=1）。
    pub const OFF_CUSTOM_PRESENT: u32 = 0x1e4;
    /// 旗标写方会话查询 `FUN_6f76e060(0,0,0)!=0` →（装载屏路径缓冲
    /// local_3e24<0 且 local_3e20[0]==0）?0:1 → this+0x1e4。
    pub const CUSTOM_PRESENT_WRITER: u32 = 0x6f76_e060;

    // —— CLoadingPlayerSlot 数组带全链（E-0165 §B2 指定空洞闭合） ——
    /// 数组带构造体 `FUN_6f2eb0a0`（4365 字符伪码：玩家清点 FUN_6f1c8400×N
    /// （N=*(DAT_6fbe4238+0x9c)）+槽清点 FUN_6f1c3330(0..0xc)+观察者计数
    /// → FUN_6f090b00(0x20) → 旧数组释放（+0x1c4）→ 扩容 → 逐槽构造）。
    pub const BAND_CTOR: u32 = 0x6f2e_b0a0;
    /// 观察者计数 `FUN_6f039860`（raw e0165-a/摘要=0x6f039860，与 E-0196/
    /// E-0213 观察者族同址互证；e0165.md 正文「6f039660」为笔误——勘误候选）。
    pub const OBSERVER_COUNT: u32 = 0x6f03_9860;
    /// CLoadingPlayerSlot ctor `FUN_6f2a7bb0`（CFrame 基
    /// `FUN_6f0a0b80(p,0,0)` + 双写 vftable）。
    pub const PLAYER_SLOT_CTOR: u32 = 0x6f2a_7bb0;
    /// `CLoadingPlayerSlot::vftable`。
    pub const PLAYER_SLOT_VT: u32 = 0x6f98_3570;
    /// 容器扩容原语 `FUN_6f2df750`（Ordinal_405 realloc 尝试→Ordinal_401
    /// 分配回退→min(old,new) 指针拷贝→Ordinal_403 释放旧）。
    pub const CONTAINER_GROW: u32 = 0x6f2d_f750;
    /// 扩容余量：新容量 = count+0xc。
    pub const GROW_SLACK: u32 = 0xc;
    /// new[] tag 串 `.PAVCLoadingPlayerSlot@@`（三 tag 位点 0x6f2df767/782/7c0
    /// 同函数）。
    pub const RTTI_TAG_VA: usize = 0x6fb8_9d48;
    pub const RTTI_TAG: &str = ".PAVCLoadingPlayerSlot@@";
    /// 消费体 `FUN_6f2e7960`（槽11 每帧第二被调；`+0x1e4==0` 门）。
    pub const CONSUMER_EVERY_FRAME: u32 = 0x6f2e_7960;
    /// 就绪高亮体 `FUN_6f2e8b10(1)`（体未取，E-0165 未决⑥）。
    pub const READY_HIGHLIGHT: u32 = 0x6f2e_8b10;

    // —— 字段四件套+1（E-0064 字段面至此全部有名，E-0165 §B2 定名） ——
    /// `+0x1c0` 槽数。
    pub const OFF_SLOT_COUNT: u32 = 0x1c0;
    /// `+0x1c4` 数组（CLoadingPlayerSlot* 容器；dtor 槽1 0x6f2ae0c0 与
    /// 删除析构 0x6f2ab620 均按 tag 释放）。
    pub const OFF_SLOT_ARRAY: u32 = 0x1c4;
    /// `+0x1cc` ready 游标（消费体尾部游标=计数清空驱动）。
    pub const OFF_READY_CURSOR: u32 = 0x1cc;
    /// `+0x1d4` ready 计数。
    pub const OFF_READY_COUNT: u32 = 0x1d4;
    /// `+0x1d8` ready 字节流（dtor 释放 tag 'E_'）。
    pub const OFF_READY_STREAM: u32 = 0x1d8;
    /// 槽对象玩家 id 域（消费体：ready 字节流 [i] 与 [+0x1c4][j]+0x178 匹配）。
    pub const SLOT_PLAYER_ID: u32 = 0x178;

    // —— 拆除族 ——
    /// CLoading 删除析构 `FUN_6f2ab620`（两 tag 释放+FUN_6f7c02e0 计时器
    /// 注销+基析构）。
    pub const CLOADING_DTOR_DEL: u32 = 0x6f2a_b620;
    /// 持有者删除析构 `FUN_6f2ad1e0`。
    pub const HOLDER_DTOR_DEL: u32 = 0x6f2a_d1e0;
    /// 持有者清空体 `FUN_6f2b1190`。
    pub const HOLDER_CLEAR: u32 = 0x6f2b_1190;
    /// 两个 23B 数组删除小体（REA 未建函数、零桥字节定案：
    /// `mov eax,[ecx+8]; test; jz; push 0; push -2; push tag; push eax;
    /// call 0x6f1205ce`——vector deleting dtor 形）。
    pub const ARRAY_DELETE_THUNKS: [u32; 2] = [0x6f2a_9780, 0x6f2a_9de0];
}

/// CLoading 槽55 `FUN_6f2bd430` 顺序绑定表（E-0165 §B2 13 对，原序）。
///
/// 纯查族：13 站全为裸查 `FUN_6f09ef40`（名字走 ECX），**零事件注册/零使能
/// 位/零注册通道**——CLoading 无按钮。名↔字段 = Loading.fdf 'Loading' 子树
/// 声明序（e0124 帧树↔E-0165 语料重取逐名一致）；顶层 'LoadingPlayerSlot'
/// 独立帧**不入**本表（玩家槽数组带按名另取，`loading_targets::BAND_CTOR`）。
/// 绑定区间 +0x188..+0x1b8 步 4 恰 13 槽位（含 `+400` 十进制形=+0x190）。
pub const LOADING_TABLE: BindTable = BindTable {
    index: 1,
    class: "CLoading",
    slot55_va: 0x6f2b_d430,
    rows: &[
        BindRow::Fixed {
            name: "LoadingBackground",
            event: None,
            field: Some(0x188),
            kind: "SPRITE",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingBar",
            event: None,
            field: Some(0x18c),
            kind: "SPRITE",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingBarText",
            event: None,
            field: Some(0x190),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingCustomPanel",
            event: None,
            field: Some(0x194),
            kind: "FRAME",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingTitleText",
            event: None,
            field: Some(0x198),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingSubtitleText",
            event: None,
            field: Some(0x19c),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingText",
            event: None,
            field: Some(0x1a0),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingMeleePanel",
            event: None,
            field: Some(0x1a4),
            kind: "FRAME",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "MinimapImage",
            event: None,
            field: Some(0x1a8),
            kind: "SPRITE",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingMeleeMapName",
            event: None,
            field: Some(0x1ac),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingMeleeGameTypeLabel",
            event: None,
            field: Some(0x1b0),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingMeleeGameTypeValue",
            event: None,
            field: Some(0x1b4),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingMeleePlayerContainer",
            event: None,
            field: Some(0x1b8),
            kind: "FRAME",
            enable_gate: false,
            column_channel: false,
        },
    ],
};

/// `FUN_6f2bd430` 三段非空门（raw e64a 伪码机械形状）：段1 绑
/// +0x188/+0x18c/+0x190 → 门查全非空才段2（+0x194..+0x1a0）→ 门查才段3
/// （+0x1a4..+0x1b8）；任一门失败即整体短路（尾收 FUN_6f771125 退出）。
/// 段1 通过后段2 前另有 LoadingBar vt+0xe8 版本化名安装与
/// `FUN_6f2e72b0(0)` 装载态门 setter（this+0x168 写方）——段间动作体，
/// 非 CControlSet 面，不落事件流。
pub const LOADING_STAGE_GATES: [&[u32]; 3] = [
    &[0x188, 0x18c, 0x190],
    &[0x194, 0x198, 0x19c, 0x1a0],
    &[0x1a4, 0x1a8, 0x1ac, 0x1b0, 0x1b4, 0x1b8],
];

/// 按 `FUN_6f2bd430` 三段门形状执行 [`LOADING_TABLE`]：逐段绑定、段间门
/// 查（原版语义：查名返 0 写 0 → 门见 0 短路——模型以「字段未绑」承载 0，
/// 门失败后的段不再尝试）。
pub fn bind_loading_staged(domain: &mut FieldDomain, arena: &mut FrameArena) -> Vec<BindEvent> {
    let rows: Vec<ExpandedRow> = LOADING_TABLE.rows.iter().flat_map(|r| r.expand()).collect();
    let mut out = Vec::new();
    let mut cursor = 0usize;
    for gate in LOADING_STAGE_GATES {
        for row in &rows[cursor..cursor + gate.len()] {
            out.extend(bind_row(domain, arena, row, false));
        }
        cursor += gate.len();
        if gate.iter().any(|off| domain.get(*off).is_none()) {
            break;
        }
    }
    out
}

/// `+0x1e4` 双分支单条帧虚调（**形状级**：只落帧名/字段/槽位号，不标显/隐
/// ——极性归 E-0177 勘误候选复核窗，见模块头「未证处不实现」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadingVtCall {
    pub name: &'static str,
    pub field: u32,
    pub vt_off: usize,
}

/// `+0x1e4` 双分支帧调用矩阵（E-0165 §B2；raw e64a 伪码 94/95/133 与
/// 137/138 行机械定案，字段归属按 13 绑定表——e0165.md 正文矩阵括号内
/// 字段偏移系笔误，E-0177 勘误候选已按绑定表勘正）。
///
/// - `custom_present=false` 近战路：MeleePanel vt+0xd4 → CustomPanel
///   vt+0xd0 → MinimapImage vt+0xd0（第三调在玩家槽数组带构造之后）。
/// - `custom_present=true` 自定义/战役路：MeleePanel vt+0xd0 →
///   CustomPanel vt+0xd4（无 MinimapImage 调用）。
///
/// 旗标写方=运行期会话/路径缓冲（`loading_targets::CUSTOM_PRESENT_WRITER`），
/// 本函数不写旗标、只按代入值给出调用形状。
pub fn loading_visibility_calls(custom_present: bool) -> &'static [LoadingVtCall] {
    const MELEE: [LoadingVtCall; 3] = [
        LoadingVtCall {
            name: "LoadingMeleePanel",
            field: 0x1a4,
            vt_off: 0xd4,
        },
        LoadingVtCall {
            name: "LoadingCustomPanel",
            field: 0x194,
            vt_off: 0xd0,
        },
        LoadingVtCall {
            name: "MinimapImage",
            field: 0x1a8,
            vt_off: 0xd0,
        },
    ];
    const CUSTOM: [LoadingVtCall; 2] = [
        LoadingVtCall {
            name: "LoadingMeleePanel",
            field: 0x1a4,
            vt_off: 0xd0,
        },
        LoadingVtCall {
            name: "LoadingCustomPanel",
            field: 0x194,
            vt_off: 0xd4,
        },
    ];
    if custom_present {
        &CUSTOM
    } else {
        &MELEE
    }
}

/// 四屏表集合（E-0166 三屏 + E-0165 CLoading；余 20 屏未对表=沿留不转录）。
pub const BIND_TABLES: [BindTable; 4] = [
    MAIN_MENU_TABLE,
    SINGLE_PLAYER_TABLE,
    SCORE_SCREEN_TABLE,
    LOADING_TABLE,
];

/// 按屏枚举取装载表。
pub fn bind_table_for(index: u8) -> Option<&'static BindTable> {
    BIND_TABLES.iter().find(|t| t.index == index)
}

// ─────────────────────────
// 绑定执行器（字段域 + 事件对）
// ─────────────────────────

/// 字段域（屏对象字段槽；E-0166 写站形承载：`[this+off]=帧`）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct FieldDomain {
    fields: Vec<(u32, Option<FrameId>)>,
}

impl FieldDomain {
    pub fn new() -> Self {
        Self::default()
    }

    /// 字段当前帧（`None` = 空槽/未绑）。
    pub fn get(&self, offset: u32) -> Option<FrameId> {
        self.fields
            .iter()
            .find(|(off, _)| off == &offset)
            .and_then(|(_, f)| *f)
    }

    fn slot(&mut self, offset: u32) -> &mut Option<FrameId> {
        if let Some(pos) = self.fields.iter().position(|(off, _)| off == &offset) {
            &mut self.fields[pos].1
        } else {
            self.fields.push((offset, None));
            let last = self.fields.last_mut().expect("刚插入");
            &mut last.1
        }
    }

    /// 已占字段数（装载完整性断言面）。
    pub fn bound_count(&self) -> usize {
        self.fields.iter().filter(|(_, f)| f.is_some()).count()
    }
}

/// 绑定单步效果（E-0166 写站形 + E-0101 注册对）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindEvent {
    /// 字段挂接成功：帧指针引用计数 ++ → 旧值 --/零释放 → [this+off]=帧。
    FieldAttached {
        name: String,
        offset: u32,
        frame: u32,
        previous: Option<u32>,
    },
    /// 旧字段帧计数归零释放。
    OldFieldReleased { frame: u32 },
    /// 查名未命中（裸查/helper 查名返 0；装载序短路的门控形态如实上报）。
    NameMissed { name: String },
    /// 事件注册对（名→事件号→通道；执行方=注册原语 0x6f0bf020/0x6f0ac5f0）。
    EventRegistered {
        name: String,
        event: u32,
        column_channel: bool,
    },
    /// 使能态调用（vt+0x10c(使能)；BattleNet 可用门 `FUN_6f029ab0()==0` 形态）。
    EnableSet { name: String, enabled: bool },
    /// 显示调用（vt+0xd0；SS ReplaySavedButton 形态）。
    Shown { name: String },
}

/// 执行一条展开行（查名→字段挂接→事件注册→使能/显示形状）。
///
/// `battle_net_usable` 为 `FUN_6f029ab0()==0` 的代入值（业务名未决②沿留）。
pub fn bind_row(
    domain: &mut FieldDomain,
    arena: &mut FrameArena,
    row: &ExpandedRow,
    battle_net_usable: bool,
) -> Vec<BindEvent> {
    let mut out = Vec::new();
    let Some(frame) = arena.find_child(&row.name) else {
        out.push(BindEvent::NameMissed {
            name: row.name.clone(),
        });
        return out;
    };
    if let Some(offset) = row.field {
        let previous = domain.get(offset);
        arena.ref_inc(frame);
        if let Some(old) = previous {
            if arena.ref_dec(old) {
                out.push(BindEvent::OldFieldReleased { frame: old.0 });
            }
        }
        let _ = domain.slot(offset).insert(frame);
        out.push(BindEvent::FieldAttached {
            name: row.name.clone(),
            offset,
            frame: frame.0,
            previous: previous.map(|f| f.0),
        });
    }
    if let Some(event) = row.event {
        out.push(BindEvent::EventRegistered {
            name: row.name.clone(),
            event,
            column_channel: row.column_channel,
        });
    }
    if row.enable_gate {
        let enabled = battle_net_usable;
        out.push(BindEvent::EnableSet {
            name: row.name.clone(),
            enabled,
        });
    }
    out
}

/// 执行一张装载表（表序逐行；E-0166 三屏原序）。
pub fn bind_table(
    domain: &mut FieldDomain,
    arena: &mut FrameArena,
    table: &BindTable,
    battle_net_usable: bool,
) -> Vec<BindEvent> {
    let mut out = Vec::new();
    for row in table.rows {
        for expanded in row.expand() {
            out.extend(bind_row(domain, arena, &expanded, battle_net_usable));
        }
    }
    out
}

// ─────────────────────────
// Hilighted/Disabled 装载表 + intern 注册表（E-0163 ③）
// ─────────────────────────

/// 皮肤装载表静态内容（@0x6f95cbc0 活档 2 条 +NULL 终止；E-0163 ③）。
pub const SKIN_TABLE: [(&str, u32); 2] = [
    ("Hilighted", targets::SKIN_VALUE_HILIGHTED),
    ("Disabled", targets::SKIN_VALUE_DISABLED),
];

/// 槽63 do-while 装载模型（FUN_6f0bf210：i*8 步进、终止查名指针==0）。
/// 返回 (名, 值) 装载序（= [`SKIN_TABLE`] 原序）。
pub fn load_skin_table() -> Vec<(&'static str, u32)> {
    SKIN_TABLE.to_vec()
}

/// 0x18 带 intern 注册表模型（FUN_6f18e490 语义：node[0]=键、node[5]=名、
/// node[6]=值；node[5] 变更时释放旧柄 intern 新串——模型以节点替换承载）。
#[derive(Debug, Default, PartialEq)]
pub struct SkinRegistry {
    nodes: Vec<(String, u32)>,
    /// 释放旧柄记录（Ordinal_403 释放形状）。
    pub released: Vec<String>,
}

impl SkinRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// intern 登记形状（Ordinal_590 取键→GetOrAdd→node[6]=值；同名替换
    /// 记旧名释放）。原键 = Ordinal_590(name)（算法未证）→模型以精确名比对。
    pub fn intern(&mut self, name: &str, value: u32) {
        if let Some(node) = self.nodes.iter_mut().find(|(n, _)| n == name) {
            if node.1 != value {
                self.released.push(node.0.clone());
                node.1 = value;
            }
        } else {
            self.nodes.push((name.to_string(), value));
        }
    }

    /// 装载整表（槽63 do-while 顺序）。
    pub fn load(&mut self) {
        for (name, value) in load_skin_table() {
            self.intern(name, value);
        }
    }

    pub fn value_of(&self, name: &str) -> Option<u32> {
        self.nodes.iter().find(|(n, _)| n == name).map(|&(_, v)| v)
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arena_with_buttons() -> (FrameArena, Vec<FrameId>) {
        let mut a = FrameArena::new();
        let names = [
            "SinglePlayerButton",
            "BattleNetButton",
            "LocalAreaNetworkButton",
            "OptionsButton",
            "CreditsButton",
            "ExitButton",
            "RealmSelectOKButton",
            "RealmSelectCancelButton",
            "RealmButton",
            "ControlLayer",
            "WarCraftIIILogo",
            "RealmSelect",
            "RealmListContainer",
            "CTextFrame(代码建)",
            "子屏递归工厂",
        ];
        let root = a.build_from_defs(&super::super::cframe::DefNode {
            fdf_kind: Some("FRAME".into()),
            name: Some("MainMenuFrame".into()),
            children: names
                .iter()
                .map(|n| super::super::cframe::DefNode {
                    fdf_kind: Some("GLUETEXTBUTTON".into()),
                    name: Some((*n).to_string()),
                    children: vec![],
                })
                .collect(),
        });
        let mut ids: Vec<FrameId> = names
            .iter()
            .map(|n| a.find_child(n).expect("按钮已登记"))
            .collect();
        ids.push(root);
        (a, ids)
    }

    /// MM 表展开行数：15 条 Fixed = 15 展开行（E-0166 事实① 全表）。
    #[test]
    fn main_menu_table_shape() {
        let expanded: Vec<_> = MAIN_MENU_TABLE
            .rows
            .iter()
            .flat_map(|r| r.expand())
            .collect();
        assert_eq!(expanded.len(), 15);
        // helper 八对事件号（E-0102 MainMenu 注册集 {0,1,3,4,5,12,18,19}）。
        let events: Vec<u32> = expanded.iter().filter_map(|r| r.event).collect();
        assert_eq!(events, vec![0, 1, 3, 4, 5, 12, 18, 19]);
        // BattleNet 门行恰 2（BattleNetButton+RealmButton）。
        assert_eq!(expanded.iter().filter(|r| r.enable_gate).count(), 2);
        // 临时柄不入字段（RealmListContainer field=None）。
        assert!(expanded
            .iter()
            .any(|r| r.name == "RealmListContainer" && r.field.is_none()));
    }

    /// SP 表 19 条 + 事件集（E-0102 SP {0,1,2,3,4,6,7,8,9}）。
    #[test]
    fn single_player_table_shape() {
        let expanded: Vec<_> = SINGLE_PLAYER_TABLE
            .rows
            .iter()
            .flat_map(|r| r.expand())
            .collect();
        assert_eq!(expanded.len(), 19);
        let mut events: Vec<u32> = expanded.iter().filter_map(|r| r.event).collect();
        events.sort();
        assert_eq!(events, vec![0, 1, 2, 3, 4, 6, 7, 8, 9]);
    }

    /// SS 表展开：Loop 4+5+4 展开（E-0166 ③：列族 id 5..9、tab 0..3、双循环共享界）。
    #[test]
    fn score_screen_table_expansion() {
        let expanded: Vec<_> = SCORE_SCREEN_TABLE
            .rows
            .iter()
            .flat_map(|r| r.expand())
            .collect();
        // 9 Fixed + 13 Loop 展开行。
        assert_eq!(expanded.len(), 9 + 4 + 5 + 4);
        // tab 循环：事件 0..3、字段 +0x1b8+i*4。
        let tab0 = expanded
            .iter()
            .find(|r| r.name == "ScoreScreenTabButton0")
            .unwrap();
        assert_eq!(tab0.event, Some(0));
        assert_eq!(tab0.field, Some(0x1b8));
        let tab3 = expanded
            .iter()
            .find(|r| r.name == "ScoreScreenTabButton3")
            .unwrap();
        assert_eq!(tab3.event, Some(3));
        assert_eq!(tab3.field, Some(0x1b8 + 3 * 4));
        // 列族：事件 5..9（列族通道）。
        let col4 = expanded
            .iter()
            .find(|r| r.name == "ScoreScreen5ColumnButton4")
            .unwrap();
        assert_eq!(col4.event, Some(9));
        assert!(col4.column_channel);
        // TeamsButton 列族事件 10。
        let teams = expanded
            .iter()
            .find(|r| r.name == "ScoreScreenTeamsButton")
            .unwrap();
        assert_eq!(teams.event, Some(10));
        assert!(teams.column_channel);
    }

    /// 绑定执行：字段挂接写站形（新帧 ++、旧帧 --；零释放仅当旧帧无其余引用）。
    #[test]
    fn bind_row_field_attach_and_miss() {
        let (mut arena, ids) = arena_with_buttons();
        let (sp, bn) = (ids[0], ids[1]);
        let mut domain = FieldDomain::new();
        let row = ExpandedRow {
            name: "SinglePlayerButton".into(),
            event: Some(0),
            field: Some(0x224),
            kind: "GLUETEXTBUTTON".into(),
            enable_gate: false,
            column_channel: false,
        };
        let out = bind_row(&mut domain, &mut arena, &row, false);
        assert_eq!(
            out,
            vec![
                BindEvent::FieldAttached {
                    name: "SinglePlayerButton".into(),
                    offset: 0x224,
                    frame: sp.0,
                    previous: None,
                },
                BindEvent::EventRegistered {
                    name: "SinglePlayerButton".into(),
                    event: 0,
                    column_channel: false,
                },
            ]
        );
        assert_eq!(domain.get(0x224), Some(sp));
        assert_eq!(arena.body(sp).refcount, 2); // 树挂 1 + 字段挂 1
                                                // 重绑同槽：旧帧 --（树引用仍在→不归零不释放）；新帧 ++。
        let row_bn = ExpandedRow {
            name: "BattleNetButton".into(),
            event: Some(1),
            field: Some(0x224),
            kind: "GLUETEXTBUTTON".into(),
            enable_gate: false,
            column_channel: false,
        };
        let out = bind_row(&mut domain, &mut arena, &row_bn, false);
        assert_eq!(domain.get(0x224), Some(bn));
        assert!(!out.contains(&BindEvent::OldFieldReleased { frame: sp.0 }));
        assert_eq!(arena.body(sp).refcount, 1);
        assert_eq!(arena.body(bn).refcount, 2);
        // 零释放路：无树引用的孤立帧绑后再被顶掉 → 计数归零释放。
        let lone = arena.frame_new(
            None,
            0,
            0,
            super::super::cframe::targets::CFRAME_VT_MAIN,
            super::super::cframe::targets::CFRAME_VT_SUB,
            Some("LoneFrame"),
        );
        arena.register_child_name("LoneFrame", lone);
        let row_lone = ExpandedRow {
            name: "LoneFrame".into(),
            event: None,
            field: Some(0x300),
            kind: "FRAME".into(),
            enable_gate: false,
            column_channel: false,
        };
        let _ = bind_row(&mut domain, &mut arena, &row_lone, false);
        assert_eq!(arena.body(lone).refcount, 1);
        // bn 顶掉 lone（0x300 槽重绑）。
        let row_bn_300 = ExpandedRow {
            name: "BattleNetButton".into(),
            event: None,
            field: Some(0x300),
            kind: "GLUETEXTBUTTON".into(),
            enable_gate: false,
            column_channel: false,
        };
        let out = bind_row(&mut domain, &mut arena, &row_bn_300, false);
        assert_eq!(domain.get(0x300), Some(bn));
        assert!(out.contains(&BindEvent::OldFieldReleased { frame: lone.0 }));
        assert!(!arena.alive(lone), "旧字段帧计数归零释放（零其余引用）");
        // 查名未命中。
        let miss = ExpandedRow {
            name: "NoSuchButton".into(),
            event: None,
            field: Some(0x310),
            kind: "FRAME".into(),
            enable_gate: false,
            column_channel: false,
        };
        assert_eq!(
            bind_row(&mut domain, &mut arena, &miss, false),
            vec![BindEvent::NameMissed {
                name: "NoSuchButton".into()
            }]
        );
    }

    /// MM 全表执行（全 15 名在树；BattleNet 门代入）：14 字段域挂接
    /// （RealmListContainer 临时柄不入字段）+ 8 事件对 + 2 使能形状。
    #[test]
    fn bind_main_menu_table_full() {
        let (mut arena, _) = arena_with_buttons();
        let mut domain = FieldDomain::new();
        let out = bind_table(&mut domain, &mut arena, &MAIN_MENU_TABLE, false);
        let attached = out
            .iter()
            .filter(|e| matches!(e, BindEvent::FieldAttached { .. }))
            .count();
        assert_eq!(attached, 14, "15 行中 RealmListContainer 为临时柄不入字段");
        assert_eq!(domain.bound_count(), 14);
        assert_eq!(
            out.iter()
                .filter(|e| matches!(e, BindEvent::EventRegistered { .. }))
                .count(),
            8
        );
        // 门行使能态：FUN_6f029ab0()==0 代入=false（BN 不可用）。
        assert!(out.contains(&BindEvent::EnableSet {
            name: "BattleNetButton".into(),
            enabled: false,
        }));
        assert!(out.contains(&BindEvent::EnableSet {
            name: "RealmButton".into(),
            enabled: false,
        }));
        assert_eq!(
            out.iter()
                .filter(|e| matches!(e, BindEvent::NameMissed { .. }))
                .count(),
            0
        );
    }

    /// 皮肤装载表 + intern（E-0163 ③：恰 2 条、值 0x64/0x65、NULL 终止后无项）。
    #[test]
    fn skin_table_and_intern() {
        let table = load_skin_table();
        assert_eq!(table, vec![("Hilighted", 0x64), ("Disabled", 0x65)]);
        let mut reg = SkinRegistry::new();
        reg.load();
        assert_eq!(reg.len(), 2);
        assert_eq!(reg.value_of("Hilighted"), Some(0x64));
        assert_eq!(reg.value_of("Disabled"), Some(0x65));
        // 同名重登记变值：旧柄释放形状。
        reg.intern("Hilighted", 0x66);
        assert_eq!(reg.value_of("Hilighted"), Some(0x66));
        assert_eq!(reg.released, vec!["Hilighted".to_string()]);
        assert_eq!(reg.len(), 2);
    }
}
