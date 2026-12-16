//! Skirmish 地图列表浏览器（E-0316 契约 C1–C5 消费刀，2026-12-02 M16）。
//!
//! 纯消费零新取证——全部与 `probe_e0316_maplist_emu.py` 44/44 Unicorn 真字节对拍一致：
//! - **C1 状态**：目录/文件双链（头节点形 `{+4 next, +8 entry}` 的 Vec 承载）、条目
//!   `{+0x48 type, +0x4c name, +0x150 alt, +0x254..0x25c 尺寸域}`、`+0x658` 过滤模式、
//!   `+0x65c` 偏好 id（`<0x4f` 域）；
//! - **C2 装载**：`load_dir` 按 `\` 分词下行（首 token 消费不下行）→ `enumerate_fs`
//!   `"*"` 枚举（is-dir 位）→ 四档过滤 → 双链装填 → `select_by_path` 全路径回选；
//! - **C3 过滤**：mode0 地图档校验门（M16 最小门 `.w3m/.w3x`，`FUN_6f702cd0` 本体
//!   沿留）；mode1 `.w3z`（版本门 6059 形→存在性门）；mode2 `.w3g`；mode3 `.w3n`；
//!   目录 `.` 前缀跳过；`mode>3` 早退；
//! - **C4 交互**：`selected_path`（`entry+0x4c`）＋偏好回写（id<0x4f）；`scroll_align`
//!   三支公式（`max−line`／`max−line+visible−1`／窗内零调）＋脏标清除；
//! - **C5**：type 域 目录5/录像2/签名档4/战役3/地图缺省 供列表行呈现。

use crate::prefs::RuntimePreferences;

/// 条目 type：上级目录 `..`（E-0317 事实③④）。
pub const ENTRY_TYPE_PARENT_DIR: u32 = 6;
/// 条目 type：目录（E-0316 事实④）。
pub const ENTRY_TYPE_DIR: u32 = 5;
/// 条目 type：录像（mode2）。
pub const ENTRY_TYPE_REPLAY: u32 = 2;
/// 条目 type：签名档（mode1）。
pub const ENTRY_TYPE_SIGNED: u32 = 4;
/// 条目 type：战役（mode3）。
pub const ENTRY_TYPE_CAMPAIGN: u32 = 3;
/// 条目 type：自定义（UMS）地图文件（E-0317 事实④）。
pub const ENTRY_TYPE_MAP_UMS: u32 = 1;
/// 条目 type：普通对战地图文件（缺省 0）。
pub const ENTRY_TYPE_MAP: u32 = 0;

/// `MapListBox` 名称（E-0317 事实①：`CSkirmish+0x2e0` 按名建帧）。
pub const MAP_LIST_BOX_FRAME: &str = "MapListBox";
/// `MapListContainer` 宿主容器名（`CSkirmish::slot55` `0x6f2bfda0`）。
pub const MAP_LIST_CONTAINER_FRAME: &str = "MapListContainer";
/// `FileListFrame` 宿主容器名（CustomCampaign 6／ViewReplay 13／LoadSaved 14 共享，E-0320③）。
pub const FILE_LIST_CONTAINER_FRAME: &str = "FileListFrame";
/// `MapInfoPaneContainer` 宿主容器名（`CSkirmish::slot55` `0x6f2bfeb1`）。
pub const MAP_INFO_PANE_CONTAINER_FRAME: &str = "MapInfoPaneContainer";
/// `CampaignListBox` 布局常量（CampaignMenu 屏 7 `0x6f2bc80f..6f2bc865`；E-0320④）。
pub const CAMPAIGN_LIST_BOX_WIDTH_UI: f32 = f32::from_bits(0x3e8f_5c29); // 0.28f
pub const CAMPAIGN_LIST_BOX_HEIGHT_UI: f32 = f32::from_bits(0x3ec0_0000); // 0.375f
pub const CAMPAIGN_LIST_BOX_OFFSET_UI: [f32; 2] = [
    f32::from_bits(0xbc23_d70a), // -0.01f
    f32::from_bits(0x3c4c_cccd), // +0.0125f
];
/// `CampaignMenu` `DifficultySelect` 两项 UI 串表键（`0x6f2bc8cc`/`0x6f2bc8f5`；E-0320④）。
pub const CAMPAIGN_DIFFICULTY_KEYS: [&str; 2] = ["NORMAL", "HARD"];
/// Skirmish ctor 登记偏好 id 基址（`0x42 + clamp(version,0,1)`，E-0317 事实①勘正 E-0316①）。
pub const PREF_ID_BASE: u32 = 0x42;
/// LMCreate ctor 登记偏好 id 基址（`0x44 + clamp(version,0,1)`，E-0317 事实①）。
pub const PREF_ID_BASE_LMCREATE: u32 = 0x44;
/// BNCreate ctor 登记偏好 id 基址（`0x46 + clamp(version,0,1)`，E-0317 事实①）。
pub const PREF_ID_BASE_BNCREATE: u32 = 0x46;
/// 偏好 id 域上限（`<0x4f`，E-0316 事实②／E-0028 对合）。
pub const PREF_ID_DOMAIN_MAX: u32 = 0x4f;
/// ctor 版本钳制上限（`DAT_6fb592f0 ≤ 1` 取值否则 0）。
pub const CTOR_VERSION_CAP: u32 = 1;
/// mode1 版本门常数（`FUN_6f22faf0(buf, 0x17ab)`，E-0316 事实④）。
pub const MODE1_VERSION_GATE: u32 = 0x17ab;
/// 列表行高（UI 域，`CListBoxWar3+0x230 = 0.02f`，E-0169⑦）。
pub const ROW_HEIGHT_UI: f32 = 0.02;
/// 列表行图标与文本间距（UI 域，`DAT_6f97b46c = 0.015f` `0x3c75c28f`，E-0317④）。
pub const ROW_ICON_TEXT_PAD_UI: f32 = f32::from_bits(0x3c75_c28f);

// ─────────────────────────
// `CListBoxWar3` ctor 值站与槽 72 布局体（E-0169 增补 S9ROWS-EV 闭未决④，2026-12-07
// S9ROWS-W 消费；向量＝`evidence/summaries/s9rows-ev-static.txt` Q1/Q2 段，站址
// ctor `FUN_6f288a90` 0x6f288ab0/b55/b5f/b69/b73/b7d/b87/b91、布局体 `FUN_6f28df10`）
// ─────────────────────────

/// 四向内缩（顶 `+0x200`／横向 `+0x204`＝行 x 与行宽 w−2×／底 `+0x208`＝容量与滚动条
/// 高减项／右 `+0x20c`＝滚动条 x）。ctor 四站全 `0x3c570a3d`＝0.013125f（事实⑦消费刀
/// 勘误 0.0125f 的字节再证）。
pub const LIST_BOX_INSET_UI: f32 = f32::from_bits(0x3c57_0a3d);
/// 行距增量 `+0x234`（ctor 0x6f288b91 站＝0.0f——行 y 步长＝行高＋0）。
pub const LIST_BOX_ROW_GAP_UI: f32 = 0.0;
/// 滚动条帧宽（UI 域；`StandardScrollBarTemplate` `Width 0.0165`，
/// `UI\FrameDef\Glue\StandardTemplates.fdf`——`MapListScrollBar`/`ListScrollBar`
/// 均 `INHERITS WITHCHILDREN` 本模板且无 Width 覆写，MapListBox.fdf/ListBoxWar3.fdf）。
pub const SCROLLBAR_WIDTH_UI: f32 = 0.0165;
/// 行项图标距行左沿偏移（SetPoint `3 LEFT→行 3 LEFT`，x=0.005f；E-0317 增补
/// S9ROWS-EV Q7 站 0x6f2943f7）。
pub const ROW_ITEM_ICON_OFFSET_UI: f32 = 0.005;
/// 行项图标距行左沿锚的 y 偏移（MIDDLELEFT→MIDDLELEFT，y=0.001f＝y-up 向上；同站）。
pub const ROW_ITEM_ICON_Y_OFFSET_UI: f32 = 0.001;
/// 行项图标见方（SetWidth/SetHeight 0.019f；站 0x6f294409/0x6f29441b）。
pub const ROW_ITEM_ICON_SIZE_UI: f32 = 0.019;
/// 显示名文本距图标右沿偏移（SetPoint `3 LEFT→图标 5 RIGHT`，x=0.005f；站
/// 0x6f2944c1——`ROW_ICON_TEXT_PAD_UI`(0.015f) 承载旧读数的钉值替换面）。
pub const ROW_ITEM_TEXT_GAP_UI: f32 = 0.005;

/// `CListBoxWar3` 槽 72 布局体几何纯核（`FUN_6f28df10`；E-0169 增补 S9ROWS-EV）。
///
/// 行锚公式：`SetPoint(0 TOPLEFT→容器 TOPLEFT, x=[+0x204], y=−([+0x200]+i×([+0x230]+[+0x234])))`、
/// `SetHeight([+0x230])`、`SetWidth(w−2×[+0x204])`；可见容量＝
/// `(h−[+0x208]−[+0x200])/([+0x230]+[+0x234])` 取整（负域 `1−x` 取负——非负域即
/// float→int 截断，站 0x6f28e000..e027）；滚动条 `SetHeight(h−[+0x208]−[+0x200])`＋
/// `SetPoint(2 TOPRIGHT→容器 TOPRIGHT, −[+0x20c], −[+0x200])`（取负＝xorps −0.0，
/// 站 0x6f28dfb2/0x6f28dff6）。
///
/// UI 域入参换像素：`×ui_scale`（800×600 下 ui_scale=1000，R115 对拍口径）。
pub mod listbox_layout {
    use super::{LIST_BOX_INSET_UI, LIST_BOX_ROW_GAP_UI, ROW_HEIGHT_UI, SCROLLBAR_WIDTH_UI};
    use crate::fdf::layout::UiScale;

    /// 可见行容量＝`(h−底内缩−顶内缩)/(行高+行距)` 截断（UI 域入参；非负域）。
    pub fn visible_cap_ui(h_ui: f32) -> usize {
        let denom = ROW_HEIGHT_UI + LIST_BOX_ROW_GAP_UI;
        ((h_ui - LIST_BOX_INSET_UI - LIST_BOX_INSET_UI) / denom).max(0.0) as usize
    }

    /// 行 i 的像素矩形（容器像素矩形＋ui_scale；序 `[x0, y0, x1, y1]`）：
    /// `x=+0x204`、`w=w−2×+0x204`、`y=+0x200+i×(+0x230++0x234)`、`h=+0x230`。
    pub fn row_rect_px(container_px: [f32; 4], ui_scale: f32, i: usize) -> [f32; 4] {
        row_rect_px_xy(container_px, UiScale::uniform(ui_scale), i)
    }

    /// 分轴定标版 [`row_rect_px`]（横向内缩乘 `scale.x`，纵向内缩/行高/行距乘 `scale.y`）。
    pub fn row_rect_px_xy(container_px: [f32; 4], scale: UiScale, i: usize) -> [f32; 4] {
        let inset_x = LIST_BOX_INSET_UI * scale.x;
        let inset_y = LIST_BOX_INSET_UI * scale.y;
        let row_h = ROW_HEIGHT_UI * scale.y;
        let gap = LIST_BOX_ROW_GAP_UI * scale.y;
        let x0 = container_px[0] + inset_x;
        let x1 = container_px[2] - inset_x;
        let y0 = container_px[1] + inset_y + (i as f32) * (row_h + gap);
        [x0, y0, x1, y0 + row_h]
    }

    /// 滚动条几何（UI 域入参）：`(高, x 偏移, y 偏移)`＝`(h−+0x208−+0x200, −+0x20c,
    /// −+0x200)`——SetPoint `2 TOPRIGHT→容器 TOPRIGHT` 的两个取负偏移随高一并出参。
    pub fn scrollbar_placement_ui(h_ui: f32) -> (f32, f32, f32) {
        (
            h_ui - LIST_BOX_INSET_UI - LIST_BOX_INSET_UI,
            -LIST_BOX_INSET_UI,
            -LIST_BOX_INSET_UI,
        )
    }

    /// 选中高亮 quad 的滚动条帧带右界裁剪（像素 x；仅滚动条可见性门 SHOW 后
    /// 状态施加——E-0169 增补三 行窗段定谳 active 支行帧本身收窄到滚动条帧左缘
    /// ⇒ 本界退化为行右缘恒等（保留作带缘文档）；hidden 支行帧全宽无带 ⇒
    /// 发射侧 clip=None，见 `row_rect_px_xy_scrolled`）。退化形（裁剪界不大于
    /// 行左缘）由发射站的 `x1 > x0` 门兜底。
    pub fn highlight_clip_x1_px(container_right_px: f32, scale: UiScale) -> f32 {
        container_right_px - (LIST_BOX_INSET_UI + SCROLLBAR_WIDTH_UI) * scale.x
    }

    /// slot-71 行窗段行内容宽（UI 域；E-0169 增补三 行窗段，站 0x6f28e8da/df/e3）：
    /// `行宽参 = w − (2×+0x204 [+ 滚动条帧宽])`——滚动条帧在场且可见+启用
    /// （`[sb+0xb0]&3==0`＝slot-71 可见性门 SHOW 后状态，增补二）时减布局节点
    /// `vt[+0x18]` 宽 getter 返值（＝模板 `Width 0.0165`，E-0325 增补十一语料钉）；
    /// 滚动条缺席或隐/禁（`&3!=0`）时不减（0x6f28e8ce-d6 无滚动条支＝E-0317④
    /// 行宽算式 w−2×内缩原形）。表达式序＝引擎 `(inset+inset[+sbw])` 后 `w−`。
    pub fn row_content_width_ui(container_w_ui: f32, scrollbar_active: bool) -> f32 {
        let sub = LIST_BOX_INSET_UI
            + LIST_BOX_INSET_UI
            + (if scrollbar_active {
                SCROLLBAR_WIDTH_UI
            } else {
                0.0
            });
        container_w_ui - sub
    }

    /// slot-71 行窗段行矩形（像素域；`FUN_6f0bd960` SetWidth 承载，站 0x6f28e968）：
    /// 基矩形＝[`row_rect_px_xy`]（槽 72 SetWidth w−2×+0x204）；`scrollbar_active`
    /// （可见性门 SHOW 后 `[sb+0xb0]&3==0`＝count>visible_cap）时右缘收窄
    /// −滚动条帧宽×scale.x；行内容宽 ≤0 时引擎不调 SetWidth（`0.0 < local_c` 门）
    /// ＝保持槽 72 基宽（回退支）。
    pub fn row_rect_px_xy_scrolled(
        container_px: [f32; 4],
        scale: UiScale,
        i: usize,
        scrollbar_active: bool,
    ) -> [f32; 4] {
        let base = row_rect_px_xy(container_px, scale, i);
        if !scrollbar_active {
            return base;
        }
        let w_ui = (container_px[2] - container_px[0]) / scale.x;
        if row_content_width_ui(w_ui, true) <= 0.0 {
            return base;
        }
        [
            base[0],
            base[1],
            base[2] - SCROLLBAR_WIDTH_UI * scale.x,
            base[3],
        ]
    }

    /// 均匀定标版 [`row_rect_px_xy_scrolled`]。
    pub fn row_rect_px_scrolled(
        container_px: [f32; 4],
        ui_scale: f32,
        i: usize,
        scrollbar_active: bool,
    ) -> [f32; 4] {
        row_rect_px_xy_scrolled(
            container_px,
            UiScale::uniform(ui_scale),
            i,
            scrollbar_active,
        )
    }
}

/// 行项图标像素矩形（行矩形＋ui_scale；`3 MIDDLELEFT→行 3 MIDDLELEFT` 偏 (0.005, 0.001)
/// ＋0.019f 见方——E-0317 增补 S9ROWS-EV Q7 站 0x6f2943f7：图标**左沿**＝行左沿＋0.005f，
/// 垂直中心＝行垂直中心−0.001f（y-up 取负入屏幕系））。
pub fn listbox_row_icon_rect_px(row_px: [f32; 4], ui_scale: f32) -> [f32; 4] {
    listbox_row_icon_rect_px_xy(row_px, crate::fdf::layout::UiScale::uniform(ui_scale))
}

/// 分轴定标版 [`listbox_row_icon_rect_px`]（X 偏移/宽乘 `scale.x`，Y 偏移/高乘 `scale.y`）。
pub fn listbox_row_icon_rect_px_xy(
    row_px: [f32; 4],
    scale: crate::fdf::layout::UiScale,
) -> [f32; 4] {
    let left = row_px[0] + ROW_ITEM_ICON_OFFSET_UI * scale.x;
    let cy = (row_px[1] + row_px[3]) * 0.5 - ROW_ITEM_ICON_Y_OFFSET_UI * scale.y;
    let w = ROW_ITEM_ICON_SIZE_UI * scale.x;
    let h = ROW_ITEM_ICON_SIZE_UI * scale.y;
    let half_h = h * 0.5;
    [left, cy - half_h, left + w, cy + half_h]
}

/// 显示名文本左沿像素 x（图标右沿＋`ROW_ITEM_TEXT_GAP_UI`；`3 LEFT→图标 5 RIGHT`，
/// E-0317 增补 S9ROWS-EV Q7）。
pub fn listbox_row_text_origin_px(icon_px: [f32; 4], ui_scale: f32) -> f32 {
    listbox_row_text_origin_px_xy(icon_px, crate::fdf::layout::UiScale::uniform(ui_scale))
}

/// 分轴定标版 [`listbox_row_text_origin_px`]（横向间距乘 `scale.x`）。
pub fn listbox_row_text_origin_px_xy(icon_px: [f32; 4], scale: crate::fdf::layout::UiScale) -> f32 {
    icon_px[2] + ROW_ITEM_TEXT_GAP_UI * scale.x
}

/// 一条地图列表条目（`+0x48/+0x4c/+0x150/+0x254..0x264` 承载面）。
///
/// `name`＝**全路径**（`FUN_6f29be90` 直接返 `entry+0x4c`；回选 strncmp 亦以
/// 全路径比对）；显示名由 `FUN_6f76dfc0` 域提取（以 `title` 承载，`entry+0x150`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapEntry {
    pub entry_type: u32,
    pub name: String,
    /// 列表行显示名（`entry+0x150`；缺省＝去目录文件名）。
    pub title: String,
    pub alt: String,
    /// 玩家数角标（`+0x254`，仅 `type∈{0,1}` 显示；E-0317④）。
    pub players: u32,
    /// 尺寸域（`+0x258/+0x25c`：mode1 签名档低/高 32 位；其余 0）。
    pub size_low: u32,
    pub size_high: u32,
    /// 版本/资料片门字段（`+0x260/+0x264`，缺省 `-1` 兼容；E-0317④）。
    pub ver_a: i32,
    pub ver_b: i32,
}

impl MapEntry {
    pub fn is_dir(&self) -> bool {
        self.entry_type == ENTRY_TYPE_DIR || self.entry_type == ENTRY_TYPE_PARENT_DIR
    }
}

/// `CMapList::vt[3]`（`0x6f2966d0`）双击跳转表分流结果（E-0317 事实③）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapListDoubleClickAction {
    /// 无选中条目。
    None,
    /// 文件项（`type ∈ 0..=4`）：委派基类触发事件 8（Skirmish case0xb Play）。
    PlayFile,
    /// 目录项（`type == 5`）：按 `entry+0x150` 下行进入子目录。
    DescendDir(String),
    /// 上级目录项（`type == 6`）：触发 `FUN_6f292190` 目录上行。
    DirUp,
}

/// 过滤模式（`+0x658` 0..3；E-0316 事实④ 双跳表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterMode {
    /// 地图档（mode0；`FUN_6f702cd0` 校验门，M16 最小门=扩展名）。
    Maps,
    /// 签名档 `.w3z`（mode1）。
    SignedReplay,
    /// 录像 `.w3g`（mode2）。
    Replay,
    /// 战役 `.w3n`（mode3）。
    Campaign,
}

impl FilterMode {
    pub fn from_index(v: u32) -> Option<Self> {
        Some(match v {
            0 => Self::Maps,
            1 => Self::SignedReplay,
            2 => Self::Replay,
            3 => Self::Campaign,
            _ => return None,
        })
    }

    /// 该模式接受的文件扩展名（mode0 双扩展；其余单扩展）。
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Maps => &[".w3m", ".w3x"],
            Self::SignedReplay => &[".w3z"],
            Self::Replay => &[".w3g"],
            Self::Campaign => &[".w3n"],
        }
    }
}

/// 滚动对位结果（`FUN_6f29b710` 三支；E-0316 事实③ Q5）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScrollAlign {
    /// 窗内：零 SetValue（仅清脏标）。
    InView,
    /// 行在窗上方：SetValue(max − line)。
    Above { value: f32 },
    /// 行在窗下方：SetValue(max − line + visible − 1)。
    Below { value: f32 },
}

/// Skirmish 地图列表浏览器状态机（E-0316 契约 C1–C4）。
#[derive(Debug, Clone, PartialEq)]
pub struct SkirmishMapBrowser {
    /// 当前目录（`+0x348`，`\` 分隔、尾带分隔符）。
    pub current_dir: String,
    /// 子路径增量（`+0x44c`，分词下行累计；装载尾并入 current_dir）。
    pub sub_path: String,
    /// 过滤模式（`+0x658`）。
    pub filter_mode: FilterMode,
    /// 偏好 id（`+0x65c`）。
    pub pref_id: u32,
    /// 目录链（type=5）。
    pub dir_entries: Vec<MapEntry>,
    /// 文件链（type≠5）。
    pub file_entries: Vec<MapEntry>,
    /// 选中条目在文件链中的下标（`+0x1f4` 包装的 Vec 承载）。
    pub selected: Option<usize>,
    /// 统一行下标（`[dir_entries..., file_entries...]`；支持目录行选中，E-0317）。
    pub selected_row: Option<usize>,
    /// 当前目录嵌套深度（`+0x550` 目录下行层数，`FUN_6f292190` 上行判据，E-0317③）。
    pub dir_depth: u32,
    /// 滚动脏标（`+0x21c`）。
    pub scroll_dirty: bool,
    /// 就绪双旗（`+0x23c/+0x240`）。
    pub ready: bool,
    /// 条目总数计数（`+0x550` 历史承载位）。
    pub total_added: u32,
}

impl Default for SkirmishMapBrowser {
    fn default() -> Self {
        Self {
            current_dir: String::new(),
            sub_path: String::new(),
            filter_mode: FilterMode::Maps,
            pref_id: 0,
            dir_entries: Vec::new(),
            file_entries: Vec::new(),
            selected: None,
            selected_row: None,
            dir_depth: 0,
            scroll_dirty: false,
            ready: false,
            total_added: 0,
        }
    }
}

impl SkirmishMapBrowser {
    /// ctor 登记形（`FUN_6f2a16f0(this, id, store=1, autoload=0)`，E-0316 事实①）：
    /// 只登记偏好 id，不装载。
    pub fn register_pref_id(&mut self, version: u32) {
        let clamped = if version <= CTOR_VERSION_CAP {
            version
        } else {
            0
        };
        self.pref_id = PREF_ID_BASE + clamped;
    }

    /// `CLocalMultiplayerCreate::slot55`（`0x6f2bdd3c..0x6f2bdd5a`；E-0317① / E-0323③）：
    /// 登记局域网建房地图列表偏好 id（`0x44 + (if version <= 1 { version } else { 0 })`，TFT 下 `0x45`）。
    pub fn register_pref_id_lm_create(&mut self, version: u32) {
        let clamped = if version <= CTOR_VERSION_CAP {
            version
        } else {
            0
        };
        self.pref_id = PREF_ID_BASE_LMCREATE + clamped;
    }

    /// `FUN_6f2922c0`：列表空判（`[+0x550]==0` → 1）。
    pub fn is_empty(&self) -> bool {
        self.total_added == 0
    }

    /// mode0 地图档校验门（M16 最小门＝`.w3m/.w3x` 扩展名；`FUN_6f702cd0`
    /// 本体＝Storm#590/MPQ 开档域，沿留）。
    pub fn map_gate_ok(name: &str) -> bool {
        let lower = name.to_ascii_lowercase();
        lower.ends_with(".w3m") || lower.ends_with(".w3x")
    }

    /// `FUN_6f28b570` 过滤门（E-0316 契约 C3）：`(name, is_dir) → accept`。
    /// 目录另走 `.` 前缀跳过；`record` 尺寸域由调用方装填。
    pub fn filter_accept(&self, name: &str, is_dir: bool) -> bool {
        if name.is_empty() {
            return false;
        }
        if is_dir {
            return !name.starts_with('.');
        }
        match self.filter_mode {
            FilterMode::Maps => Self::map_gate_ok(name),
            other => {
                let exts = other.extensions();
                let lower = name.to_ascii_lowercase();
                exts.iter().any(|e| lower.ends_with(e))
            }
        }
    }

    /// `FUN_6f2920f0` 分词下行：`+0x44c` 追加 `token\`、就绪双旗置位、`++dir_depth`。
    pub fn descend_token(&mut self, token: &str) {
        if self.sub_path.is_empty() {
            self.sub_path = format!("{token}\\");
        } else {
            self.sub_path.push_str(token);
            self.sub_path.push('\\');
        }
        self.dir_depth += 1;
        self.ready = true;
        self.total_added += 1;
    }

    /// `FUN_6f292190` 目录上行（E-0317 事实③）：深度 0 早退返 false；深度 1 清 `sub_path`；
    /// 深度 >1 去末段子目录；置就绪双旗。
    pub fn dir_up(&mut self) -> bool {
        if self.dir_depth == 0 {
            return false;
        }
        self.dir_depth -= 1;
        if self.dir_depth == 0 {
            self.sub_path.clear();
        } else {
            let trimmed = self.sub_path.trim_end_matches('\\');
            match trimmed.rfind('\\') {
                Some(pos) => {
                    self.sub_path.truncate(pos + 1);
                }
                None => self.sub_path.clear(),
            }
        }
        self.ready = true;
        true
    }

    /// 重新枚举当前 `current_dir + sub_path`（下行/上行后重建双链；`dir_depth>0` 时首位插 `..` type=6）。
    pub fn reload_current(
        &mut self,
        scan_dir: &dyn Fn(&str) -> std::io::Result<Vec<(String, bool)>>,
    ) -> bool {
        self.ready = false;
        let scan_root = format!("{}{}", self.current_dir, self.sub_path);
        let Ok(listing) = scan_dir(&scan_root) else {
            return false;
        };
        self.dir_entries.clear();
        self.file_entries.clear();
        if self.dir_depth > 0 {
            self.dir_entries.push(MapEntry {
                entry_type: ENTRY_TYPE_PARENT_DIR,
                name: format!("{scan_root}.."),
                title: "..".to_string(),
                alt: "..".to_string(),
                players: 0,
                size_low: 0,
                size_high: 0,
                ver_a: -1,
                ver_b: -1,
            });
        }
        for (name, is_dir) in listing {
            if !self.filter_accept(&name, is_dir) {
                continue;
            }
            let full = format!("{scan_root}{name}");
            let entry = MapEntry {
                entry_type: if is_dir {
                    ENTRY_TYPE_DIR
                } else {
                    match self.filter_mode {
                        FilterMode::Maps => ENTRY_TYPE_MAP,
                        FilterMode::SignedReplay => ENTRY_TYPE_SIGNED,
                        FilterMode::Replay => ENTRY_TYPE_REPLAY,
                        FilterMode::Campaign => ENTRY_TYPE_CAMPAIGN,
                    }
                },
                name: full,
                title: name.clone(),
                alt: name,
                players: 0,
                size_low: 0,
                size_high: 0,
                ver_a: -1,
                ver_b: -1,
            };
            self.total_added += 1;
            if entry.is_dir() {
                self.dir_entries.push(entry);
            } else {
                self.file_entries.push(entry);
            }
        }
        self.ready = true;
        self.selected = None;
        self.selected_row = None;
        true
    }

    /// `FUN_6f29ba20` 目录下行＋FS 枚举＋双链装填（E-0316 契约 C2）。
    ///
    /// `scan_dir`＝目录 FS 扫描闭包（返回 `(name, is_dir)` 列表；生产接
    /// `std::fs::read_dir`，测试注入合成树）。分词模型＝首 token 消费不下行、
    /// 中间 token 逐个下行、末 token（文件名）不下行。返回是否成功。
    pub fn load_dir(
        &mut self,
        dirpath: &str,
        scan_dir: &dyn Fn(&str) -> std::io::Result<Vec<(String, bool)>>,
    ) -> bool {
        if dirpath.is_empty() {
            return false;
        }
        // 分词下行（探针 Q2-1 模型：首 token 消费不下行、末 token＝文件名
        // 不下行、中间 token 逐个下行）。
        let tokens: Vec<&str> = dirpath.split('\\').filter(|t| !t.is_empty()).collect();
        self.sub_path.clear();
        self.dir_depth = 0;
        for token in tokens.iter().skip(1).take(tokens.len().saturating_sub(2)) {
            self.descend_token(token);
        }
        // 当前目录＝首 token（根域）＋已下行子路径。
        self.current_dir = tokens
            .first()
            .map(|root| format!("{root}\\"))
            .unwrap_or_default();
        // 枚举重建（`FUN_6f2a1500`：拼 `+0x348 + +0x44c` → `"*"` 扫描）。
        self.ready = false;
        let scan_root = format!("{}{}", self.current_dir, self.sub_path);
        let Ok(listing) = scan_dir(&scan_root) else {
            return false;
        };
        self.dir_entries.clear();
        self.file_entries.clear();
        for (name, is_dir) in listing {
            if !self.filter_accept(&name, is_dir) {
                continue;
            }
            let full = format!("{scan_root}{name}");
            let entry = MapEntry {
                entry_type: if is_dir {
                    ENTRY_TYPE_DIR
                } else {
                    match self.filter_mode {
                        FilterMode::Maps => ENTRY_TYPE_MAP,
                        FilterMode::SignedReplay => ENTRY_TYPE_SIGNED,
                        FilterMode::Replay => ENTRY_TYPE_REPLAY,
                        FilterMode::Campaign => ENTRY_TYPE_CAMPAIGN,
                    }
                },
                name: full,
                title: name.clone(),
                alt: name,
                players: 0,
                size_low: 0,
                size_high: 0,
                ver_a: -1,
                ver_b: -1,
            };
            self.total_added += 1;
            if entry.is_dir() {
                self.dir_entries.push(entry);
            } else {
                self.file_entries.push(entry);
            }
        }
        self.ready = true;
        // 按全路径回选（`FUN_6f120682` 命中 → `vt+0x14c(idx,1)`）。
        self.selected = self.file_entries.iter().position(|e| e.name == dirpath);
        self.selected_row = self.selected.map(|i| self.dir_entries.len() + i);
        true
    }

    /// 统一行总数（目录项＋文件项）。
    pub fn row_count(&self) -> usize {
        self.dir_entries.len() + self.file_entries.len()
    }

    /// 按统一行号读取条目（先 `dir_entries` 后 `file_entries`）。
    pub fn entry_at(&self, row: usize) -> Option<&MapEntry> {
        if row < self.dir_entries.len() {
            self.dir_entries.get(row)
        } else {
            self.file_entries.get(row - self.dir_entries.len())
        }
    }

    /// 当前统一选中条目。
    pub fn selected_entry(&self) -> Option<&MapEntry> {
        if let Some(row) = self.selected_row {
            self.entry_at(row)
        } else {
            self.selected.and_then(|i| self.file_entries.get(i))
        }
    }

    /// `FUN_6f292200` 合法地图选中谓词（E-0317 事实②）：选中条目存在、路径非空且 `type∉{5,6}`。
    pub fn has_valid_map_selection(&self) -> bool {
        self.selected_entry()
            .is_some_and(|e| !e.name.is_empty() && !e.is_dir())
    }

    /// 选中统一行（支持目录行与文件行；文件行且 `pref_id<0x4f` 时回写偏好并返回路径）。
    pub fn select_row(&mut self, row: usize, store: &mut RuntimePreferences) -> Option<String> {
        if row >= self.row_count() {
            return None;
        }
        self.selected_row = Some(row);
        if row < self.dir_entries.len() {
            self.selected = None;
            return None;
        }
        let file_idx = row - self.dir_entries.len();
        self.select_and_write_back(file_idx, store)
    }

    /// `FUN_6f29b820`（E-0317 事实①）：先试偏好装载；若未命中（空或回选失败），
    /// 自动选中首条非目录项（跳过 `type∈{5,6}`）并置滚动脏标。
    pub fn autoload_or_fallback(
        &mut self,
        prefs: &mut RuntimePreferences,
        scan_dir: &dyn Fn(&str) -> std::io::Result<Vec<(String, bool)>>,
    ) -> bool {
        let pref_path = prefs.read_text(self.pref_id).unwrap_or_default();
        if !pref_path.is_empty() && self.load_dir(&pref_path, scan_dir) && self.selected.is_some() {
            return true;
        }
        // 未命中：按链序选首条非目录项（`type != 5 && type != 6`）
        for row in 0..self.row_count() {
            if let Some(e) = self.entry_at(row) {
                if !e.is_dir() {
                    self.selected_row = Some(row);
                    self.selected = row.checked_sub(self.dir_entries.len());
                    self.scroll_dirty = true;
                    return true;
                }
            }
        }
        false
    }

    /// `CMapList::vt[3]`（`0x6f2966d0`）双击跳转表分流（E-0317 事实③）。
    pub fn double_click_action(&self) -> MapListDoubleClickAction {
        let Some(e) = self.selected_entry() else {
            return MapListDoubleClickAction::None;
        };
        match e.entry_type {
            0..=4 => MapListDoubleClickAction::PlayFile,
            ENTRY_TYPE_DIR => MapListDoubleClickAction::DescendDir(e.title.clone()),
            ENTRY_TYPE_PARENT_DIR => MapListDoubleClickAction::DirUp,
            _ => MapListDoubleClickAction::None,
        }
    }

    /// 选中条目的全路径（`FUN_6f29be90` 返 `entry+0x4c`；无选中返 None）。
    pub fn selected_path(&self) -> Option<&str> {
        self.selected
            .and_then(|i| self.file_entries.get(i))
            .map(|e| e.name.as_str())
    }

    /// 选中变化＋偏好回写（`FUN_6f29be90`：id < 0x4f 时 `FUN_6f023e00(id, path)`）。
    /// 返回新选中路径；`store`＝偏好写入闭包（生产=RuntimePreferences::write_str 域）。
    pub fn select_and_write_back(
        &mut self,
        index: usize,
        store: &mut RuntimePreferences,
    ) -> Option<String> {
        let path = self.file_entries.get(index)?.name.clone();
        self.selected = Some(index);
        self.selected_row = Some(self.dir_entries.len() + index);
        if self.pref_id < PREF_ID_DOMAIN_MAX {
            let id = self.pref_id;
            store.write_text(id, Some(&path));
        }
        Some(path)
    }

    /// `FUN_6f29b710` 滚动对位三支（E-0316 契约 C4；E-0316 事实③ Q5 真字节向量）。
    ///
    /// `first_visible`＝`FUN_6f291b10()` 首可见行；`line`＝`[+0x1f8]` 目标行；
    /// `visible`＝`[+0x224]`；`slider_max`＝滚动条 `[+0x1f0]`。返回裁决并清脏标。
    pub fn scroll_align(
        &mut self,
        first_visible: u32,
        line: u32,
        visible: u32,
        slider_max: f32,
    ) -> ScrollAlign {
        let out = if line < first_visible {
            ScrollAlign::Above {
                value: slider_max - line as f32,
            }
        } else if line > first_visible + visible.saturating_sub(1) {
            ScrollAlign::Below {
                value: slider_max - line as f32 + (visible - 1) as f32,
            }
        } else {
            ScrollAlign::InView
        };
        self.scroll_dirty = false;
        out
    }

    /// `FUN_6f29e5b0(mode)` 共享列表初始化（CustomCampaign 6／LoadSaved 14／ViewReplay 13；E-0320②）：
    /// 设 `filter_mode`、禁写偏好（`pref_id=0x4f`）、填模式根目录、清子路径与深度、复位就绪旗。
    pub fn init_mode(
        &mut self,
        mode: FilterMode,
        profile_name: Option<&str>,
        is_multiplayer: bool,
    ) {
        self.filter_mode = mode;
        self.pref_id = PREF_ID_DOMAIN_MAX;
        self.current_dir = mode_root_dir(mode, profile_name, is_multiplayer);
        self.sub_path.clear();
        self.dir_depth = 0;
        self.total_added = 0;
        self.dir_entries.clear();
        self.file_entries.clear();
        self.selected = None;
        self.selected_row = None;
        self.ready = true;
    }

    /// 枚举当前模式根目录，并在 `auto_select_idx1 && row_count() > 1` 时自动选下标 1
    /// （CustomCampaign/LoadSaved/ViewReplay `cmp [ecx+0x1f0], 1; jbe` 统一门；E-0320③）。
    pub fn load_mode_root(
        &mut self,
        scan_dir: &dyn Fn(&str) -> std::io::Result<Vec<(String, bool)>>,
        auto_select_idx1: bool,
    ) -> bool {
        let ok = self.reload_current(scan_dir);
        if ok && auto_select_idx1 && self.row_count() > 1 {
            self.selected_row = Some(1);
            self.selected = 1usize.checked_sub(self.dir_entries.len());
        }
        ok
    }
}

/// `FUN_6f2910d0`＋`FUN_6f2a2070` 四模式目录根表（闭 E-0243 未决③；E-0320①）：
/// - mode 0：`Maps\`
/// - mode 1：`Save\Multiplayer\`（多人）／`Save\<Profile>\`（活跃档案）／`Save\WorldEdit\`（无档案回退）
/// - mode 2：`Replay\`
/// - mode 3：`Campaigns\`
pub fn mode_root_dir(mode: FilterMode, profile_name: Option<&str>, is_multiplayer: bool) -> String {
    match mode {
        FilterMode::Maps => "Maps\\".to_string(),
        FilterMode::SignedReplay => {
            if is_multiplayer {
                "Save\\Multiplayer\\".to_string()
            } else if let Some(prof) = profile_name.filter(|s| !s.is_empty()) {
                format!("Save\\{prof}\\")
            } else {
                "Save\\WorldEdit\\".to_string()
            }
        }
        FilterMode::Replay => "Replay\\".to_string(),
        FilterMode::Campaign => "Campaigns\\".to_string(),
    }
}

/// `CampaignMenu`（屏 7 `0x6f2bc926..0x6f2bc93d`）档案难度→`DifficultySelect` 下标映射（E-0320④）：
/// 仅 `raw == 2` 映射至下标 1（`HARD`），其余（0/1/3 等）均映射至下标 0（`NORMAL`）。
pub fn campaign_difficulty_from_profile(raw: u32) -> usize {
    if raw == 2 {
        1
    } else {
        0
    }
}

/// `CampaignMenu`（屏 7）运行期状态（`DifficultySelect` 两项下拉＋战役列表选态；E-0320④）。
#[derive(Debug, Clone, PartialEq)]
pub struct CampaignMenuState {
    pub difficulty: crate::glue::widgets::PopupMenuState,
    pub selected_campaign: Option<usize>,
}

impl CampaignMenuState {
    /// 按 `CampaignMenu::slot55`（`0x6f2bc8c1..0x6f2bc93d`）装配 `NORMAL`/`HARD` 两项并按档案难度初选。
    pub fn new(resolve_str: &dyn Fn(&str) -> String, profile_difficulty: u32) -> Self {
        let mut difficulty = crate::glue::widgets::PopupMenuState::default();
        for key in CAMPAIGN_DIFFICULTY_KEYS {
            difficulty.add_item(resolve_str(key));
        }
        let idx = campaign_difficulty_from_profile(profile_difficulty);
        let _ = difficulty.pick_item(idx);
        Self {
            difficulty,
            selected_campaign: None,
        }
    }

    pub fn sync_from_profile(&mut self, profile_difficulty: u32) {
        let idx = campaign_difficulty_from_profile(profile_difficulty);
        let _ = self.difficulty.pick_item(idx);
    }

    pub fn difficulty_index(&self) -> usize {
        self.difficulty.selected.unwrap_or(0)
    }
}
