//! 槽55 三屏绑定表（E-0166 三元组：MAIN_MENU/SINGLE_PLAYER/SCORE_SCREEN 原样转录+行类型）。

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
