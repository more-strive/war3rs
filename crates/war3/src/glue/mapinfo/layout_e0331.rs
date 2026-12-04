//! `CMapInfoPane` 布局写方（E-0331 增补节逐句转录：ctor `0x6f2a8090`／slot55 初始化写／
//! `Layout 0x6f2b3f50`／对放置体 `0x6f2de920`／`LoadMapInfo 0x6f2b35b0` 顶行定位）。
//!
//! 本模块是**纯数据面**：把布局体的每次调用转录成一条 [`PaneWrite`]，不碰帧树——落到
//! `menuflow::lan::subscreen::SubScreenInstance`（SetPoint／显隐位／宽）由 menuflow 侧完成，
//! glue 层不依赖 menuflow。复引：E-0317⑤（14 帧字段表）、E-0140（`FUN_6f0bd8a0`
//! `(this, slot, relative, id, x, y, invalidate)` 同槽后写胜）、E-0297/E-0070
//! （`FUN_6f0bd960`＝宽 setter `this+0x58`）、E-0222（九宫锚域）。
//!
//! 长度单位＝FDF UI 域（0.8×0.6；产品像素＝×`UI_SCALE`）。y 正向朝上（FDF `SetPoint` 同约定：
//! 负值向下）。
//!
//! **对象字段**（ctor `0x6f2a8090`）：
//!
//! | 字段 | ctor | 语义 |
//! | --- | --- | --- |
//! | `+0x180` | 0 | `MapDescValue` **多行截断最大高**（`LoadMapInfo` `0x6f2b3b8b`/`0x6f2b3bf5` 读：非零 ⇒ `FUN_6f2a23d0` 按该高截断；零 ⇒ `SStrCopy` 原样拷入）；屏 5 写 0.0625／屏 9 写 0.10625／屏 8/11 不写——`Layout` 体内零读 |
//! | `+0x184` | 1 | **纵排门**：`!=0` 小地图居中、行链挂 `MinimapImageBackdrop` 下沿；`==0` 小地图靠左、
//!   首行挂 `MinimapImage` 右侧。屏 5/8/9/11 无运行期写方 ⇒ 恒 1（非录像门——E-0331 原文读法勘正） |
//! | `+0x188/+0x18c/+0x190` | 0/2/2 | `Layout` 体内零读 |
//! | `+0x194` | 0xffff | 可见位：`1` 图标＋地图名／`0x10` 建议玩家／`0x20` 地图尺寸／`0x40` 地形／`0x80` 描述 |
//! | `+0x3a0` | 0 | 脏位（`Tick`：`!=0` ⇒ 调 `Layout`；`Layout` 入口清零） |
//! | `+0x3a8/+0x3ac` | 0.002 | 行距基（`+0x3ac`：`Layout` 内首对与描述对 ×4.0、中间两对原值；`LoadMapInfo` 顶行锚 `y=−[+0x3ac]`） |
//!
//! **slot55 初始化写**：`CMapInfoPane::slot55`（`0x6f2be7a0`，`@0x6f2be943`）四屏均置
//! `[+0x3a0]=1`；屏级槽 55 尾写——屏 5／9 只写 `+0x180`（留 `+0x194=0xffff`）；屏 8／11
//! `and [pane+0x194], ~0x80`（隐藏描述对）＋`[+0x3a0]=1`（重复置）。
//!
//! **`Layout`（`0x6f2b3f50`）调用序**：`[+0x3a0]=0` → 取根矩形（失败即返回）→ 门 `1`
//! （`MapNameValue`→`AuthIcon`→`MaxPlayersIcon` 显/隐）→ `MinimapImage` 清锚＋`SetPoint`
//! （纵排：槽 1↔宿主锚 1 `(0,−0.0325)`；横排：槽 0↔锚 0 `(0.025,−0.0325)`）→
//! `w2 = 宽 − MinimapImage 外廓 − 0.0375`（横排再 `w1 = w2`）→ 四对逐对：清标签锚 →
//! 位置位则显（对 4 先值后标签）＋`SetWidth(标签, w1)`＋`SetWidth(值, w1)`＋放置体，否则隐。
//!
//! **对放置体（`0x6f2de920`）**：`(this=标签布局, edx=&锚帧, mode=[+0x184], x, first)`——
//! - `first`（调用方局部，置 1 后仅首放置对进入）且 `mode==0`：槽 0↔锚帧锚 2 `(0.0125, 0)`（横排：首行在小地图右侧）；
//! - `first` 且 `mode!=0`：槽 1↔锚帧锚 7 `(0, 0.0115)`（纵排：首行上沿＝盖图下沿上方 0.0115），并清 `first`；
//! - 否则：槽 1↔锚帧锚 7 `(0, −x)`（上一行下沿向下 `x`）；
//! - 尾：`*edx = this`（锚帧回写＝级联）。E-0331 原文「值空／值在／标签空」三态读法系把
//!   `first` 局部指针误读为文本指针，以本节为准。
//!
//! **`LoadMapInfo` 顶行定位（`0x6f2b3c95..0x6f2b3ecc`，Q9）**：顶行三帧
//! （`MaxPlayersIcon`／`MapNameValue`／`AuthIcon`）的唯一布局写在此、不在 `Layout` 体内：
//! - 地图名文本为空 ⇒ 隐藏 `AuthIcon` 与 `MaxPlayersIcon`，不定位；
//! - 非空 ⇒ `half_base = (w_图标 + 0.0025 + w_名) × 0.5`（`w`＝帧宽 `vt+0x18`，`w_名`＝
//!   `FUN_6f17fb90(字体, 文本)` 串宽）；认证状态 `!= 2` ⇒ `shift = 0.5 × (w_认证 + 0.0025) + half_base`
//!   并显示 `AuthIcon`，`== 2` ⇒ `shift = (w_认证 + 0.0025) + half_base`（**真字节无 0.5 乘**，如实
//!   转录）并隐藏 `AuthIcon`；唯一锚写 `SetPoint(MaxPlayersIcon, 槽 0↔根锚 1, (−shift, −[+0x3ac]))`，
//!   再显示 `MaxPlayersIcon`。`MapNameValue`／`AuthIcon`／`MaxPlayersValue` 沿 FDF 静态链随动
//!   （名：LEFT←图标 RIGHT `(0.0025, 0)`；认证：LEFT←名 RIGHT `(0.0025, 0)`；玩家数：CENTER←图标 CENTER）。
//! 体内无清锚／宽／高 setter。

use std::fmt;

/// 九宫锚点 id（E-0222：`id%3`=列、`id/3`=行；0 TOPLEFT、1 TOPCENTER、2 TOPRIGHT、
/// 3 MIDDLELEFT、4 CENTER、5 MIDDLERIGHT、6 BOTTOMLEFT、7 BOTTOMCENTER、8 BOTTOMRIGHT）。
pub const ANCHOR_TOPLEFT: usize = 0;
pub const ANCHOR_TOPCENTER: usize = 1;
pub const ANCHOR_TOPRIGHT: usize = 2;
pub const ANCHOR_BOTTOMCENTER: usize = 7;

/// `+0x194` 位 1：`MapNameValue`／`AuthIcon`／`MaxPlayersIcon` 三帧显隐门。
pub const SHOW_BIT_ICONS_NAME: u16 = 0x1;
/// `+0x194` 位 4：`SuggestedPlayersLabel`/`SuggestedPlayersValue` 显隐门。
pub const SHOW_BIT_SUGGESTED: u16 = 0x10;
/// `+0x194` 位 5：`MapSizeLabel`/`MapSizeValue` 显隐门。
pub const SHOW_BIT_MAP_SIZE: u16 = 0x20;
/// `+0x194` 位 6：`MapTilesetLabel`/`MapTilesetValue` 显隐门。
pub const SHOW_BIT_TILESET: u16 = 0x40;
/// `+0x194` 位 7：`MapDescLabel`/`MapDescValue` 显隐门。
pub const SHOW_BIT_DESC: u16 = 0x80;

/// ctor：`[+0x194]=0xffff`（五门全开）。
pub const SHOW_BITS_CTOR: u16 = 0xffff;
/// ctor：`[+0x3a8]/[+0x3ac]=0x3b03126f`（`0.002f`）。
pub const ROW_GAP_CTOR: f32 = 0.002;
/// `Layout`：`MinimapImage` `SetPoint` 的 y 偏移（`0xbd051eb8`＝`-0.0325`）。
pub const MINIMAP_Y_OFFSET: f32 = -0.0325;
/// `Layout`：横排支 `MinimapImage` `SetPoint` 的 x 偏移（`0x3ccccccd`＝`0.025`）。
pub const MINIMAP_X_OFFSET_HORIZONTAL: f32 = 0.025;
/// `Layout`：`w2 = 宽 − 外廓 − 0.0375`（`0x6f986370`）。
pub const WIDTH_TRIM_HORIZONTAL: f32 = 0.0375;
/// 对放置体：纵排首行偏移（`0x6f986364`＝`0.0115`）。
pub const PAIR_FIRST_VERTICAL_OFFSET: f32 = 0.0115;
/// 对放置体：横排首行偏移（`0x6f986368`＝`0.0125`）。
pub const PAIR_FIRST_HORIZONTAL_OFFSET: f32 = 0.0125;
/// `LoadMapInfo` 顶行：图标/地图名/认证图标两段间距（`0x6f97b454`＝`0.0025f`；与
/// `MapInfoPane.fdf` 两处静态链 `SetPoint LEFT, …, RIGHT, 0.0025, 0.0` 同值）。
pub const TOP_ROW_ICON_GAP: f32 = 0.0025;
/// `LoadMapInfo` 顶行门：认证状态 `[ebp-0x3db4] == 2` ⇒ 无认证图标（隐藏 `AuthIcon`，
/// 且 `shift` 不乘 0.5——真字节 `0x6f2b3d80` 支无 `mulss`，如实转录）。
pub const AUTH_STATUS_NO_ICON: u32 = 2;

/// `CMapInfoPane` 布局触及的 14 帧之一（对象字段偏移＝E-0317⑤；帧名＝`MapInfoPane.fdf`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaneFrame {
    AuthIcon,
    MaxPlayersIcon,
    MaxPlayersValue,
    MapNameValue,
    MinimapImage,
    MinimapImageBackdrop,
    SuggestedPlayersLabel,
    SuggestedPlayersValue,
    MapSizeLabel,
    MapSizeValue,
    MapTilesetLabel,
    MapTilesetValue,
    MapDescLabel,
    MapDescValue,
}

impl PaneFrame {
    /// `MapInfoPane.fdf` 帧名（子屏编译树内按键）。
    pub const fn name(self) -> &'static str {
        match self {
            Self::AuthIcon => "AuthIcon",
            Self::MaxPlayersIcon => "MaxPlayersIcon",
            Self::MaxPlayersValue => "MaxPlayersValue",
            Self::MapNameValue => "MapNameValue",
            Self::MinimapImage => "MinimapImage",
            Self::MinimapImageBackdrop => "MinimapImageBackdrop",
            Self::SuggestedPlayersLabel => "SuggestedPlayersLabel",
            Self::SuggestedPlayersValue => "SuggestedPlayersValue",
            Self::MapSizeLabel => "MapSizeLabel",
            Self::MapSizeValue => "MapSizeValue",
            Self::MapTilesetLabel => "MapTilesetLabel",
            Self::MapTilesetValue => "MapTilesetValue",
            Self::MapDescLabel => "MapDescLabel",
            Self::MapDescValue => "MapDescValue",
        }
    }

    /// 屏对象内指向该帧的字段偏移（`CMapInfoPane`；E-0317⑤ 表）。
    pub const fn field(self) -> u32 {
        match self {
            Self::AuthIcon => 0x3bc,
            Self::MaxPlayersIcon => 0x3c0,
            Self::MaxPlayersValue => 0x3c4,
            Self::MapNameValue => 0x3c8,
            Self::MinimapImage => 0x3cc,
            Self::MinimapImageBackdrop => 0x3d0,
            Self::SuggestedPlayersLabel => 0x3d4,
            Self::MapSizeLabel => 0x3d8,
            Self::MapTilesetLabel => 0x3dc,
            Self::MapDescLabel => 0x3e0,
            Self::SuggestedPlayersValue => 0x3e4,
            Self::MapSizeValue => 0x3e8,
            Self::MapTilesetValue => 0x3ec,
            Self::MapDescValue => 0x3f0,
        }
    }
}

impl fmt::Display for PaneFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// `SetPoint` 的相对帧：子屏根（`edi=esi+0xb4`）或级联锚帧（`*edx`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneAnchor {
    Pane,
    Frame(PaneFrame),
}

/// `Layout` 体内一次布局调用的转录。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PaneWrite {
    /// `vt+0xd4`（显示）。
    Show(PaneFrame),
    /// `vt+0xd0`（隐藏）。
    Hide(PaneFrame),
    /// `FUN_6f0bcb50(帧布局, 1)`：清全部锚并置脏。
    ClearPoints(PaneFrame),
    /// `FUN_6f0bd8a0(帧布局, slot, relative, id, x, y, 1)`。
    SetPoint {
        frame: PaneFrame,
        /// 本帧锚点槽（from）。
        slot: usize,
        /// 相对帧锚点（to）。
        id: usize,
        relative: PaneAnchor,
        x: f32,
        y: f32,
    },
    /// `FUN_6f0bd960(帧布局, width)`。
    SetWidth { frame: PaneFrame, width: f32 },
}

/// `CMapInfoPane` 与布局相关的对象字段（ ctor 缺省值见 [`Self::CTOR`]）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapInfoPaneLayout {
    /// `[+0x184]`：`!=0` 纵排。
    pub vertical: bool,
    /// `[+0x180]`：`MapDescValue` 多行截断最大高（屏 5＝0.0625／屏 9＝0.10625；其余 0）。
    pub offset_180: f32,
    /// `[+0x194]`：可见位。
    pub show_bits: u16,
    /// `[+0x3a0]`：脏位（`Tick` 消费）。
    pub dirty: bool,
    /// `[+0x3ac]`：行距基。
    pub row_gap: f32,
}

impl Default for MapInfoPaneLayout {
    fn default() -> Self {
        Self::CTOR
    }
}

impl MapInfoPaneLayout {
    /// ctor `0x6f2a8090`：`[+0x180]=0`、`[+0x184]=1`、`[+0x194]=0xffff`、`[+0x3a0]=0`、`[+0x3ac]=0.002`。
    pub const CTOR: Self = Self {
        vertical: true,
        offset_180: 0.0,
        show_bits: SHOW_BITS_CTOR,
        dirty: false,
        row_gap: ROW_GAP_CTOR,
    };

    /// `CMapInfoPane::slot55`（`0x6f2be7a0`）：`@0x6f2be943` 置 `[+0x3a0]=1`（四屏公共步）。
    pub fn apply_pane_slot55_init(&mut self) {
        self.dirty = true;
    }

    /// 屏级槽 55 构造尾初始化写（紧随 [`Self::apply_pane_slot55_init`]）。返回该屏是否有写
    /// （屏 5/8/9/11）。
    ///
    /// - 屏 5：`[+0x180]=0.0625f`；
    /// - 屏 9：`[+0x180]=0.10625f`；
    /// - 屏 8／11：`and [+0x194], 0xffffff7f`＋`[+0x3a0]=1`。
    pub fn apply_slot55_init(&mut self, screen: u8) -> bool {
        match screen {
            5 => self.offset_180 = 0.0625,
            9 => self.offset_180 = 0.10625,
            8 | 11 => {
                self.show_bits &= !SHOW_BIT_DESC;
                self.dirty = true;
            }
            _ => return false,
        }
        true
    }

    /// `Tick`（`0x6f2d8330`）：`[+0x3a0]!=0` ⇒ 调 `Layout`（入口清脏）。
    pub fn tick_wants_layout(&self) -> bool {
        self.dirty
    }

    /// `Tick` 的 `Layout` 支（脏则清脏并产出写序列；不脏＝空序列）。实参见 [`layout_writes`]。
    pub fn tick(
        &mut self,
        root_rect_ok: bool,
        pane_width: f32,
        minimap_extent: f32,
    ) -> Vec<PaneWrite> {
        if !self.dirty {
            return Vec::new();
        }
        let out = layout_writes(self, root_rect_ok, pane_width, minimap_extent);
        self.dirty = false;
        out
    }

    /// 某屏槽 55 构造尾之后的对象字段（ctor＋`CMapInfoPane::slot55` 公共步＋屏级尾写；
    /// 四屏构造尾均为脏态）。屏 5/8/9/11 的 `+0x194` 无运行期调整写方——E-0331 增补未决①
    /// ——故是该屏的常量态。非实例化屏返回 ctor 态。
    pub fn for_screen(screen: u8) -> Self {
        let mut st = Self::CTOR;
        if st.apply_slot55_init(screen) {
            st.apply_pane_slot55_init();
        }
        st
    }
}

/// `LoadMapInfo` 顶行定位（`0x6f2b3c95..0x6f2b3ecc`；见模块档头）。
///
/// - `map_name_empty`：刚写入 `MapNameValue` 的地图名是否为空（`0x6f2b3c95` 门）；
/// - `w_max_players_icon`／`w_auth_icon`：两图标帧宽（`vt+0x18` 出参）；
/// - `w_name_text`：地图名串宽（`FUN_6f17fb90(字体, 文本)`）；
/// - `auth_status`：认证状态 `[ebp-0x3db4]`（`2`＝无图标）；
/// - `row_gap`：`[+0x3ac]`（锚 `y` 取负）。
///
/// 写序＝调用序：`AuthIcon` 显/隐 → 唯一锚写 → `MaxPlayersIcon` 显示。贴图更新
/// （`FUN_6f0a62a0`，按缓存的类别变化才调）不属布局写，由调用方按显示快照落贴图。
pub fn top_row_writes(
    map_name_empty: bool,
    w_max_players_icon: f32,
    w_name_text: f32,
    auth_status: u32,
    w_auth_icon: f32,
    row_gap: f32,
) -> Vec<PaneWrite> {
    if map_name_empty {
        return vec![
            PaneWrite::Hide(PaneFrame::AuthIcon),
            PaneWrite::Hide(PaneFrame::MaxPlayersIcon),
        ];
    }
    let half_base = (w_max_players_icon + TOP_ROW_ICON_GAP + w_name_text) * 0.5;
    let auth_plus_gap = w_auth_icon + TOP_ROW_ICON_GAP;
    let shift_x = if auth_status != AUTH_STATUS_NO_ICON {
        auth_plus_gap * 0.5 + half_base
    } else {
        auth_plus_gap + half_base
    };
    vec![
        if auth_status != AUTH_STATUS_NO_ICON {
            PaneWrite::Show(PaneFrame::AuthIcon)
        } else {
            PaneWrite::Hide(PaneFrame::AuthIcon)
        },
        PaneWrite::SetPoint {
            frame: PaneFrame::MaxPlayersIcon,
            slot: ANCHOR_TOPLEFT,
            id: ANCHOR_TOPCENTER,
            relative: PaneAnchor::Pane,
            x: -shift_x,
            y: -row_gap,
        },
        PaneWrite::Show(PaneFrame::MaxPlayersIcon),
    ]
}

/// 对放置体 `FUN_6f2de920`（见模块档头）。
///
/// `anchor`＝级联锚帧（进出参：调用后＝本标签）；`first`＝调用方「首放置对」局部（置 1 后
/// 首次非横排进入即清零）；`x`＝调用方传入的行距（`[+0x3ac]` 或 ×4.0）。
pub fn place_pair(
    label: PaneFrame,
    anchor: &mut PaneFrame,
    vertical: bool,
    x: f32,
    first: &mut bool,
    out: &mut Vec<PaneWrite>,
) {
    let (slot, id, dx, dy) = if *first {
        // 两首行支都把调用方局部清零（`mov dword ptr [eax], 0`）。
        *first = false;
        if vertical {
            (
                ANCHOR_TOPCENTER,
                ANCHOR_BOTTOMCENTER,
                0.0,
                PAIR_FIRST_VERTICAL_OFFSET,
            )
        } else {
            (
                ANCHOR_TOPLEFT,
                ANCHOR_TOPRIGHT,
                PAIR_FIRST_HORIZONTAL_OFFSET,
                0.0,
            )
        }
    } else {
        (ANCHOR_TOPCENTER, ANCHOR_BOTTOMCENTER, 0.0, -x)
    };
    out.push(PaneWrite::SetPoint {
        frame: label,
        slot,
        id,
        relative: PaneAnchor::Frame(*anchor),
        x: dx,
        y: dy,
    });
    *anchor = label;
}

/// `Layout`（`0x6f2b3f50`）逐句转录。
///
/// - `st`：对象字段（`vertical`／`show_bits`／`row_gap`）；
/// - `pane_width`：根矩形宽（`vt+0x10` 出参 `[ebp-0x10]−[ebp-0x18]`）；
/// - `minimap_extent`：`MinimapImage` `vt+0x18` 出参（仅横排支参与 `w2`）。
///
/// 调用即清脏（`[+0x3a0]=0`）；根矩形取不到（`vt+0x10` 返 0）＝空序列。
/// 四对的 `ClearPoints(标签)` 不受门控（置位/清位两支都先清锚）。
pub fn layout_writes(
    st: &MapInfoPaneLayout,
    root_rect_ok: bool,
    pane_width: f32,
    minimap_extent: f32,
) -> Vec<PaneWrite> {
    let mut out = Vec::new();
    if !root_rect_ok {
        return out;
    }
    let bit = |b: u16| st.show_bits & b != 0;
    // 门 1：图标＋地图名（调用序 MapNameValue→AuthIcon→MaxPlayersIcon）。
    for f in [
        PaneFrame::MapNameValue,
        PaneFrame::AuthIcon,
        PaneFrame::MaxPlayersIcon,
    ] {
        out.push(if bit(SHOW_BIT_ICONS_NAME) {
            PaneWrite::Show(f)
        } else {
            PaneWrite::Hide(f)
        });
    }
    // MinimapImage：清锚＋双支 SetPoint。
    out.push(PaneWrite::ClearPoints(PaneFrame::MinimapImage));
    out.push(if st.vertical {
        PaneWrite::SetPoint {
            frame: PaneFrame::MinimapImage,
            slot: ANCHOR_TOPCENTER,
            id: ANCHOR_TOPCENTER,
            relative: PaneAnchor::Pane,
            x: 0.0,
            y: MINIMAP_Y_OFFSET,
        }
    } else {
        PaneWrite::SetPoint {
            frame: PaneFrame::MinimapImage,
            slot: ANCHOR_TOPLEFT,
            id: ANCHOR_TOPLEFT,
            relative: PaneAnchor::Pane,
            x: MINIMAP_X_OFFSET_HORIZONTAL,
            y: MINIMAP_Y_OFFSET,
        }
    });
    // w2 = 宽 − 外廓 − 0.0375；横排 w1 = w2。
    let w2 = pane_width - minimap_extent - WIDTH_TRIM_HORIZONTAL;
    let w1 = if st.vertical { pane_width } else { w2 };
    let mut first = true;
    let mut anchor = if st.vertical {
        PaneFrame::MinimapImageBackdrop
    } else {
        PaneFrame::MinimapImage
    };
    // 四对（门, 标签, 值, 行距, 值先显）。
    let pairs: [(u16, PaneFrame, PaneFrame, f32, bool); 4] = [
        (
            SHOW_BIT_SUGGESTED,
            PaneFrame::SuggestedPlayersLabel,
            PaneFrame::SuggestedPlayersValue,
            st.row_gap * 4.0,
            false,
        ),
        (
            SHOW_BIT_MAP_SIZE,
            PaneFrame::MapSizeLabel,
            PaneFrame::MapSizeValue,
            st.row_gap,
            false,
        ),
        (
            SHOW_BIT_TILESET,
            PaneFrame::MapTilesetLabel,
            PaneFrame::MapTilesetValue,
            st.row_gap,
            false,
        ),
        (
            SHOW_BIT_DESC,
            PaneFrame::MapDescLabel,
            PaneFrame::MapDescValue,
            st.row_gap * 4.0,
            true,
        ),
    ];
    for (gate, label, value, gap, value_first) in pairs {
        out.push(PaneWrite::ClearPoints(label));
        if !bit(gate) {
            out.push(PaneWrite::Hide(label));
            out.push(PaneWrite::Hide(value));
            continue;
        }
        if value_first {
            out.push(PaneWrite::Show(value));
            out.push(PaneWrite::Show(label));
        } else {
            out.push(PaneWrite::Show(label));
            out.push(PaneWrite::Show(value));
        }
        out.push(PaneWrite::SetWidth {
            frame: label,
            width: w1,
        });
        out.push(PaneWrite::SetWidth {
            frame: value,
            width: w1,
        });
        place_pair(label, &mut anchor, st.vertical, gap, &mut first, &mut out);
    }
    out
}
