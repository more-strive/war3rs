//! 表单控件渲染与布局辅助（E-0315 契约 C1–C5，2026-12-02 M15）。
//!
//! 为 [`super::layout::LayoutSolver`] 与 [`super::walk::FrameWalker`] 提供：
//! - **C1 自适应文本尺寸**：`TEXT` 节点无显式宽高时按 `CTextFrame::sub[6/7]`（`0x6f0a9b80` /
//!   `0x6f0a9770`）回退测量宽高（缺真实字体度量器时按 `Font` 字号与串长提供确定性估算，
//!   空串与零值统一走 `TEXT_MIN_EXTENT = 1e-7f`）；
//! - **C2 `CCheckBox` 勾选高亮**：解析 `CheckBoxCheckHighlight` /
//!   `CheckBoxDisabledCheckHighlight` 指向的 `HIGHLIGHT` 子帧的 `HighlightAlphaFile` 贴图；
//! - **C3 `CSlider` Thumb 动态锚点**：解析 `SliderThumbButtonFrame`，消费 `slider_thumb_offsets`
//!   按 `CSlider::slot66`（`0x6f0ab550`）动态定位水平 `LEFT→LEFT` / 垂直 `BOTTOM→BOTTOM`；
//! - **C4 `CPopupMenu` + `CMenu`**：`PopupTitleFrame` `SetAllPoints` 填满、`PopupArrowFrame`
//!   `RIGHT→RIGHT` 偏 `-PopupButtonInset`、展开态 `CMenu` 置顶背板/悬停高亮；
//! - **C5 `CEditBox` + `COptionsConfirmDialog`**：`0xaa000000` 全屏暗幕；输入框光标
//!   ＝光标帧出字描述 [`EditBoxCaretOverlay`]（`'|'` 字形，出字在 [`super::editbox`]）。

use std::collections::{HashMap, HashSet};

use crate::fdf::cframe::FrameId;
use crate::fdf::layout::TEXT_MIN_EXTENT;
use crate::fdf::tree::{FrameTree, Node, NodeKind};
use crate::fdf::Value;

/// 文本节点自适应宽高回调签名：`(node, text_override) -> [width_ui, height_ui]`。
///
/// 返回 FDF UI 域单位（`0.8×0.6` 空间）；任一分量为 `None` 时由 `text_factor_or_measured`
/// 回退至 [`TEXT_MIN_EXTENT`]（`1e-7f`）。
pub type TextSizeFn<'a> = dyn Fn(&Node) -> [Option<f32>; 2] + 'a;

/// 展开中的 `CPopupMenu` 置顶覆盖绘制描述（E-0315 事实④）。
///
/// **2026-12-06 M-TEXT-3 改接（被改旧行为注记，E-0334 增补契约 C11）**：悬停
/// 高亮 quad 的色通道自「`MenuTextHighlightColor`→`+0x204` 展包」（M-TEXT-2
/// 旧承载）改接**高亮子件色通道**（项 `+0x240/+0x244`→子件 `+0x28c`，色选
/// 悬停/非悬停——e0334 增补 C 节绘制站）；语料菜单两色恒 0（第二 ctor 清零
/// 站 0x6f0ac8b7/c1、四独立 setter 死体）⇒ 子件色 0 时**不画** quad。可见
/// 高亮仍走 `+0x1f8` 文字色通道（`+0x204` 经 C5 既有 statecolor 承载，本结构
/// 不再携带该色——`highlight_argb` 在 [`crate::glue::widgets::PopupMenuState`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct OpenPopupOverlay {
    /// 宿主 `CPopupMenu` 帧（用于定位弹出位置与获取内嵌 `CMenu` 样式）。
    pub popup_frame: FrameId,
    /// 菜单整体像素矩形 `[x0, y0, x1, y1]`（由 `CMenu::Layout` 算出）。
    pub menu_px: [f32; 4],
    /// 逐项像素矩形 `[x0, y0, x1, y1]`（按菜单项索引升序）。
    pub item_px: Vec<[f32; 4]>,
    /// 当前鼠标悬停或高亮项索引。
    pub hover_index: Option<usize>,
    /// 展开菜单背板面＝`CMenu` 节点 `ControlBackdrop` 指向的**子 BACKDROP 帧名**
    /// （E-0315 事实④ 模板链：`StandardPopupMenuMenuTemplate.ControlBackdrop`＝
    /// `StandardPopupMenuMenuBackdropTemplate` INHERITS
    /// `StandardBorderedButtonBackdropTemplate`——平铺背景＋八向角旗＋边文件，
    /// E-0223②③④ 九宫发射定谳；走查侧经 [`BackdropFace::of`] 单源消费）。
    /// 旧「MENU 节点直读 Backdrop*／整贴拉伸／实心深色」工程承载废止
    /// （2026-12-11 用户报障对版窗：面属性在 ControlBackdrop 子帧上，旧读法
    /// 恒缺席）。`None`＝宿主无 `ControlBackdrop`（原版=无背景面，不画）。
    pub backdrop_frame: Option<String>,
    /// 高亮子件活动色（ARGB `A<<24|R<<16|G<<8|B`——悬停 `[+0x240]`／非悬停
    /// `[+0x244]` 色选，E-0334 增补 C 节；**0＝语料恒值 ⇒ 悬停 quad 不画**，
    /// C11 改接）。纯核＝[`super::listbox_highlight_e0334b`]。
    pub highlight_child_color: u32,
    /// 展开项文本（`PopupMenuState.items`——`AddItem` 装填的显示串；与
    /// [`item_px`](Self::item_px) 同序。E-0334 事实④ P-A：项帧即文字帧，
    /// 出字走 [`super::popup_items`]）。
    pub texts: Vec<String>,
    /// 项字号（UI 单位；`CMenu+0x208`——`ResolutionMenu` 填充体恒覆写
    /// （E-0337 事实①），其余菜单 0 ⇒ 父链模板 `MasterFont 0.011`）。
    pub item_font_height: f32,
    /// 项文字悬停高亮色（`MenuTextHighlightColor` → 菜单 `+0x204` → 项 `+0x1f8`
    /// 文字色通道，E-0334 事实④；ctor 缺省白，语料模板 `0xFFFCD211`）。
    pub highlight_argb: u32,
}

/// `CMapListBoxItem` 单行覆盖绘制描述（E-0317 契约 C2）。
#[derive(Debug, Clone, PartialEq)]
pub struct MapListRowOverlay {
    /// 整行像素矩形 `[x0, y0, x1, y1]`（行距 `0.02f * ui_scale`）。
    pub row_px: [f32; 4],
    /// 行图标像素矩形 `[x0, y0, x1, y1]`（`LEFT→LEFT`）。
    pub icon_px: [f32; 4],
    /// 行图标贴图路径（`0x6f9757fc` 7 项表）。
    pub icon_tex: &'static str,
    /// 是否处于选中态（显示 `+0x1f0` 高亮底框）。
    pub selected: bool,
    /// 选中高亮底框 RGBA（`DAT_6fb68ec0 = 0x990000ff`）。
    pub sel_bg_color: [f32; 4],
    /// 选中高亮 quad 的右界裁剪（屏幕像素 x；`None`＝不裁剪——旧承载）。
    ///
    /// 原版高亮＝`CHighlightFrame` `SetAllPoints` 铺满行帧（E-0317④ 补事实④），
    /// 行右缘＝容器右−`+0x204`（E-0169 增补 S9ROWS-EV 行锚式）＝运行期改锚后的
    /// 滚动条帧**右**缘——高亮矩形与滚动条帧带（模板宽 `Width 0.0165`，
    /// `StandardScrollBarTemplate`）完全重叠。子帧排序键＝`+0xa8`＝CLayer 构造
    /// 第三参升序、同键按创建序（E-0233/E-0304/E-0325 增补七事实㉔）；行帧
    /// ctor 链 `FUN_6f28d830→FUN_6f288a20→FUN_6f0bddc0` 三参全 `(parent,0,0)`
    /// ＝行 z=0（2026-12-15 零桥探针字节核），FDF 建帧 z＝走查携带值非 0（滚动条
    /// 在行上——原版目视序），故可见高亮带＝行带减滚动条帧带。本裁剪即「高亮
    /// 发射在滚动条之下」的等价承载：`x1 ≤ 滚动条帧左缘`。
    pub highlight_clip_x1_px: Option<f32>,
    /// 行标题文本（`entry+0x150`）。
    pub text: String,
    /// 行标题 RGBA（`0xffffffff`/`0xffffcc00`/`0xffaaaaaa`/`0xff666666`）。
    pub text_color: [f32; 4],
    /// 玩家数角标（仅 `type∈{0,1}` 有值）。
    pub badge: Option<String>,
    /// 行标题文本左沿距图标右沿的像素偏移（E-0317 增补 S9ROWS-EV Q7：屏 9 钉面＝
    /// `0.005f×ui_scale`，`3 LEFT→图标 5 RIGHT`；`None`＝旧承载 `ROW_ICON_TEXT_PAD_UI`
    /// ×0.35——屏 5/6/10/13/14 维持零变化）。
    pub text_pad_px: Option<f32>,
    /// 玩家数角标 RGBA（E-0317 增补 S9ROWS-EV Q7：屏 9 钉面＝`0xFFFCD211` 金；
    /// `None`＝旧承载白——发射站取值）。
    pub badge_color: Option<[f32; 4]>,
    /// 行标题阴影屏幕系位移 `[dx, dy]`（y-down；E-0317 增补 S9ROWS-EV Q7：屏 9 钉面＝
    /// `±0.002f×ui_scale` 经 `shadow_offset_e0234` 换算翻转，影色 `0xff000000`；
    /// `None`＝无影——旧承载）。
    pub text_shadow_delta_px: Option<[f32; 2]>,
    /// 玩家数角标阴影屏幕系位移 `[dx, dy]`（y-down；屏 9 钉面＝`±0.001f` 换算；
    /// `None`＝无影）。
    pub badge_shadow_delta_px: Option<[f32; 2]>,
}

/// `CEditBox` 光标帧 `+0x258` 出字描述（E-0315 契约 C5 光标面；帧身份/锚/色＝
/// E-0334 事实①②，单锚纵向派生＝E-0222 事实②）。原版光标＝内建 `CTextFrame`
/// 以主文字同字体画 `'|'`；帧求解与出字见 [`super::editbox`]。C10 滚动平移
/// （2026-12-06 M-TEXT-3）不入本结构——位移在发射站自正文承载解析后经
/// `editbox_caret_quads_scrolled` 传入（同一承载同一测宽源）。
#[derive(Debug, Clone, PartialEq)]
pub struct EditBoxCaretOverlay {
    /// 光标前缀——主文字 `+0x254` 的 `text[0..cursor)`；槽 66 以其单行宽作光标帧
    /// LEFT 槽的 x 偏移（`FUN_6f17fb90`，旗标 0xC000）。
    pub prefix: String,
    /// 文本容器 `+0x250` 像素矩形 `[左, 上, 右, 下]`（编辑框矩形按 `UpdateTextInset`
    /// 内缩；光标帧的相对帧兼裁切矩形）。
    pub container_px: [f32; 4],
    /// 主文字帧字号（UI 域 y 单位）——光标帧 `+0x258` 与 `+0x254` 同父链同字体。
    pub font_height_ui: f32,
    /// 光标帧主色（ctor `0xFFFFFFFF`；FDF `EditCursorColor` 覆写）。
    pub color: [f32; 4],
}

impl EditBoxCaretOverlay {
    /// 由光标帧可见位构建：`visible=false`（未聚焦或闪烁隐相）→ `None`。
    pub fn new(
        visible: bool,
        prefix: impl Into<String>,
        container_px: [f32; 4],
        font_height_ui: f32,
        color: [f32; 4],
    ) -> Option<Self> {
        visible.then(|| Self {
            prefix: prefix.into(),
            container_px,
            font_height_ui,
            color,
        })
    }
}

/// `CEditBox` 主文字帧 `+0x254` 出字描述（E-0334 C1／C4；2026-12-05 M-TEXT-2）。
///
/// ctor 终态＝柄 0／字号 0／JustV 2（BOTTOM）／JustH 0（LEFT）／主色白／文字
/// 旗标块含 `0x3008`（E-0334 事实①(b)）。帧只有 LEFT←容器 LEFT 单锚＋自适应
/// 单行尺寸 ⇒ 六求值器纵向以容器中线居中——单行（旗标 `IGNORENEWLINES`）下
/// 「容器矩形＋Middle」与原版自适应帧等价（M-CARET-W K5 同口径）。字体按
/// C6 父链：FDF `EditTextHeight` 未设 ⇒ 缺省档槽 0（[`EDITBOX_TEXT_FONT_HEIGHT_UI`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct EditBoxTextOverlay {
    /// 正文（`+0x254` 文本；运行期 `SetText` 回写面）。
    pub text: String,
    /// 文本容器 `+0x250` 像素矩形（`UpdateTextInset` 内缩；兼裁切语义承载）。
    pub container_px: [f32; 4],
    /// 字号（UI 域 y 单位）——`EditTextHeight` >0 取之（C6 分支 1），否则缺省档。
    pub font_height_ui: f32,
    /// 主色（ctor 白 `0xFFFFFFFF`；FDF `EditTextColor` 覆写——C2 位 4）。
    pub color: [f32; 4],
    /// C10 槽 66 滚动承载（2026-12-06 M-TEXT-3）：`Some`＝按槽 66 滚动状态机
    /// 求水平滚动并容器裁切（替换旧「正文不裁切不滚动」承载——E-0334 增补
    /// 契约 C10；正文单行不折行旗标 0x3008 不变）；`None`＝旧行为。
    pub scroll: Option<super::editbox_scroll_e0334b::EditBoxScrollCarrier>,
}

/// 编辑框光标色——FDF `EditCursorColor`（E-0334 事实②：`FUN_6f0b0210` 覆写 `+0x258`
/// 主色；打包 `A<<24|R<<16|G<<8|B`，各分量 `(int)(c×255)`；三值形第 4 分量缺省 1.0
/// ——事实④末条）。FDF 分量序 R G B [A]。节点无该属性＝ctor 白 `0xFFFFFFFF`。
pub fn editbox_cursor_color(node: Option<&Node>) -> [f32; 4] {
    let Some(prop) = node.and_then(|n| {
        n.properties
            .iter()
            .rev()
            .find(|p| p.name == "EditCursorColor")
    }) else {
        return [1.0; 4];
    };
    let comp = |i: usize, default: f32| -> f32 {
        prop.values
            .get(i)
            .and_then(|v| match v {
                Value::Num(s) => s.parse::<f32>().ok(),
                _ => None,
            })
            .unwrap_or(default)
    };
    let byte = |c: f32| (c * 255.0) as u8;
    [
        byte(comp(0, 1.0)) as f32 / 255.0,
        byte(comp(1, 1.0)) as f32 / 255.0,
        byte(comp(2, 1.0)) as f32 / 255.0,
        byte(comp(3, 1.0)) as f32 / 255.0,
    ]
}

/// 沿 FDF 树自指定帧（含自身）向上查找最近 `FrameFont` 声明的请求字号（UI 域 y 单位；
/// MENU-EV9 §A：`StandardFrameTemplate` / `BattleNetFrameTemplate` 经 `INHERITS` 拷贝
/// `FrameFont "MasterFont", 0.015, ""` 到 11 个本地屏根＋2 个 BN 屏根）。
pub fn ancestor_frame_font_height_ui(tree: &FrameTree, frame_name: &str) -> Option<f32> {
    let start = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some(frame_name))?;
    let mut cur = Some(start.id);
    while let Some(nid) = cur {
        let node = &tree.nodes()[nid.index()];
        if let Some(h) = node
            .properties
            .iter()
            .rev()
            .find(|p| p.name == "FrameFont")
            .and_then(|p| p.values.get(1))
            .and_then(|v| match v {
                Value::Num(s) => s.parse::<f32>().ok(),
                _ => None,
            })
            .filter(|h| *h > 0.0)
        {
            return Some(h);
        }
        cur = node.parent;
    }
    None
}

/// `CEditBox` 主文字帧 `+0x254` 字号求解（MENU-EV9 §A / 契约 MF-1）：
/// 1. `eb.text_height > 0.0`（`EditTextHeight` bit `0x20` → `FUN_6f0b0500` 写 `+0x34`）→
///    **分支 1** 压倒父链高（柄仍走父链）；
/// 2. 否则沿 `tree` 祖先链查 `FrameFont`（屏 3 `OptionsMenu` / 屏 8 `LocalMultiplayerJoin` 等
///    继承 `StandardFrameTemplate` `0.015`）→ **分支 2** 句柄量化回算高
///    （Y=600 → `0x3c75c290` / 15px，Y=768 → `0x3c733334` / 19px）；
/// 3. 否则（无模板裸根）→ **分支 4** 缺省槽 0 `0.012f`（`0x3c449ba6`）。
pub fn resolve_editbox_font_height_in_tree(
    eb: &crate::glue::widgets::EditBoxState,
    tree: &FrameTree,
    frame_name: &str,
    viewport_y: f32,
) -> f32 {
    let anc_h = ancestor_frame_font_height_ui(tree, frame_name);
    crate::font::screen_root_chain::resolve_editbox_font_height(eb.text_height, anc_h, viewport_y).1
}

/// `CMapInfoPane` 图标覆盖绘制描述（`AuthIcon` / `MaxPlayersIcon`，E-0317 契约 C4）。
#[derive(Debug, Clone, PartialEq)]
pub struct MapInfoIconOverlay {
    pub dst_px: [f32; 4],
    pub tex: &'static str,
}

/// `CMapInfoPane` `MinimapImage` 已解码贴图叠层（E-0321③ / E-0329④；2026-12-08 R126）。
///
/// 与 [`MapInfoIconOverlay`] 分开：占位图标按静态资源路径取图，本项是**运行期解码产物**
/// （地图归档内 `war3mapPreview.*` / `war3mapMap.*` ＋`.mmp` 叠栅），载荷须由合成侧按
/// [`Self::tex_key`] 先插入纹理载荷缓存（`TEXTURE-LOADING-MISS` 面之外）。
#[derive(Debug, Clone, PartialEq)]
pub struct MapMinimapOverlay {
    pub dst_px: [f32; 4],
    /// 贴图身份键（`mapminimap://…`，载荷缓存键与 quad 引用同源）。
    pub tex_key: String,
    pub width: u32,
    pub height: u32,
    /// RGBA 8bit/通道载荷（`width*height*4`；上传域＝`Rgba8Unorm` 直传，E-0112 事实①）。
    pub payload: std::sync::Arc<Vec<u8>>,
}

/// 运行期文本覆写（原版 `CTextFrame::SetText`（`FUN_6f0aa130`，E-0275④ `+0x1e8`→`rt+0x1e4/1e8/1ec`
/// ＋脏位组）写入的文本缓冲——FDF 编译期 `Text` 之外由代码回写的文字面；出字器对覆写帧
/// 以 `text` 顶替 `Node.text`）。
#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeText {
    /// 运行期文本（已展开的显示串）。
    pub text: String,
    /// 垂直对齐覆写（`JustV` setter `FUN_6f0aa2b0`：`rt+0x21c=param`＋脏 `+0x224`，1=MIDDLE
    /// ——代码置位后写胜 FDF 声明）；`None`＝沿用 FDF `FontJustificationV`／构造缺省。
    pub valign: Option<super::MarkupVAlign>,
}

/// 运行期文本覆写表（帧句柄→覆写；帧池域＝传入叠层的那棵帧树）。
pub type RuntimeTextMap = HashMap<FrameId, RuntimeText>;

/// 表单控件运行期渲染叠加状态（E-0315 C1–C5 + E-0317 C2/C4，可选传入 `walk_screen_with_widgets`）。
#[derive(Default)]
pub struct WidgetRenderOverlay<'a> {
    /// C1：自适应文本宽高测量回调（`None` 时仍可启用内置缺省度量）。
    pub text_measurer: Option<&'a TextSizeFn<'a>>,
    /// C1：是否启用内置自适应文本宽高（`true` 时所有 `TEXT` 帧按 `CTextFrame::sub[6/7]` 求解）。
    pub enable_adaptive_text: bool,
    /// C2：已勾选的 `CHECKBOX`/`GLUECHECKBOX` 帧集。
    pub checked_frames: HashSet<FrameId>,
    /// C3：`Slider` 帧 → `(is_vertical, thumb_offset_ui)`，用于动态定位其 `SliderThumbButtonFrame`。
    pub slider_thumbs: HashMap<FrameId, (bool, f32)>,
    /// C4：展开中的 `CPopupMenu` 置顶菜单层（在主帧树之后发射）。
    pub open_popup: Option<OpenPopupOverlay>,
    /// C5：`COptionsConfirmDialog` 全屏暗幕颜色（`0xaa000000` → `[0,0,0,170/255]`）。
    pub confirm_scrim: Option<[f32; 4]>,
    /// C5：可见中的 `CEditBox` 光标帧出字描述（聚焦且非闪烁隐相时由控件叠层给出）。
    pub editbox_caret: Option<EditBoxCaretOverlay>,
    /// E-0334 C1/C4：可见中的 `CEditBox` 主文字帧 `+0x254` 出字描述（屏 3
    /// `GamePortEditBox` 正文；2026-12-05 M-TEXT-2）。
    pub editbox_text: Option<EditBoxTextOverlay>,
    /// E-0334 C10 槽 66 滚动承载携出面（2026-12-06 M-TEXT-3 接线）：屏 8/11
    /// 局域网编辑框主文字走 runtime 局域网直发站（非 `editbox_text` 站——两站
    /// 并存会双发），光标平移须与直发站**同一承载同一测宽源**——本字段携正文
    /// 出字描述（文本/容器/字号/滚动载体）供走查光标站位移解析（E-0334 增补
    /// A 节⑤：SetPoint x＝w 经滚动平移）；屏 3 光标位移读 `editbox_text` 自带
    /// 承载（本字段缺席）。`None`＝位移 0。
    pub editbox_scroll: Option<EditBoxTextOverlay>,
    /// E-0334 增补 MENU-EV9 §B（契约 MF-2）：编辑框显式字体路径（如屏 11
    /// `GameChatroom ChatEditBox` 经 `FUN_6f2a1f40` 解析的 `[ChatFonts]` 路径）；
    /// `Some(path)` 时光标/滚动测宽/正文统一按 `face_view_for_font_path(path)` 路由，
    /// `None` 走默认 `editbox_face_view()`（屏根继承／槽 0 dfst）。
    pub editbox_font_path: Option<String>,
    /// E-0317 C2：Skirmish `MapListBox` 可见行列表（高亮底框＋行图标＋文本数据）。
    pub map_list_rows: Vec<MapListRowOverlay>,
    /// E-0317 C4：Skirmish `MapInfoPane` 图标层（`AuthIcon`/`MaxPlayersIcon`）。
    pub map_info_icons: Vec<MapInfoIconOverlay>,
    /// E-0321③/E-0329④（2026-12-08 R126）：`MinimapImage` 已解码贴图叠层（屏 9 归档真图；
    /// 载荷按 `tex_key` 预先插入缓存，quad 与图标层同域发射）。空＝旧占位面。
    pub map_minimap: Vec<MapMinimapOverlay>,
    /// 运行期文本覆写表（`SetText` 回写面——出字器消费；走查侧布局不读）。
    pub runtime_text: RuntimeTextMap,
}

impl<'a> WidgetRenderOverlay<'a> {
    /// 自适应文本叠层（E-0315 事实①：`enable_adaptive_text` ＋ 真测回调在场即接；
    /// 回调缺席＝内置确定性估测回退）。
    pub fn adaptive(text_measurer: Option<&'a TextSizeFn<'a>>) -> Self {
        Self {
            text_measurer,
            enable_adaptive_text: true,
            ..Default::default()
        }
    }
}

/// 返回 `Frame` 节点的类型名（如 `"TEXT"`、`"SLIDER"`、`"GLUECHECKBOX"`）。
pub fn node_frame_type(node: &Node) -> Option<&str> {
    match &node.kind {
        NodeKind::Frame { frame_type } => Some(frame_type.as_str()),
        _ => None,
    }
}

/// 读取节点上单字符串属性的值（如 `CheckBoxCheckHighlight`、`SliderThumbButtonFrame` 等）。
pub fn node_str_prop<'a>(node: &'a Node, prop_name: &str) -> Option<&'a str> {
    node.properties
        .iter()
        .rev()
        .find(|p| p.name == prop_name)
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            Value::Str(s) | Value::Ident(s) => Some(s.as_str()),
            Value::Num(_) => None,
        })
}

/// 读取节点上单浮点属性的值（如 `PopupButtonInset`、`SliderMinValue` 等）。
pub fn node_f32_prop(node: &Node, prop_name: &str) -> Option<f32> {
    node.properties
        .iter()
        .rev()
        .find(|p| p.name == prop_name)
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            Value::Num(s) => s.parse::<f32>().ok(),
            _ => None,
        })
}

/// 读取 `TEXT` 节点 `Font` 属性中的字号（FDF UI 域高度，如 `Font "MasterFont", 0.013, ""` → `0.013`）。
pub fn text_font_height_ui(node: &Node) -> f32 {
    node.properties
        .iter()
        .rev()
        .find(|p| p.name == "FrameFont" || p.name == "Font")
        .and_then(|p| p.values.get(1))
        .and_then(|v| match v {
            Value::Num(s) => s.parse::<f32>().ok(),
            _ => None,
        })
        .filter(|h| *h > 0.0)
        .unwrap_or(0.015)
}

/// `CheckBox` 勾选态对应高亮子帧名（E-0315 事实②：`slot66` 启用→`CheckBoxCheckHighlight`，
/// 禁用→`CheckBoxDisabledCheckHighlight`）。
pub fn checkbox_highlight_frame_name<'a>(node: &'a Node, disabled: bool) -> Option<&'a str> {
    let key = if disabled {
        "CheckBoxDisabledCheckHighlight"
    } else {
        "CheckBoxCheckHighlight"
    };
    node_str_prop(node, key)
}

/// `HIGHLIGHT` 节点贴图路径读取（`HighlightAlphaFile`）。
pub fn highlight_alpha_file(node: &Node) -> Option<&str> {
    node_str_prop(node, "HighlightAlphaFile")
}

/// `Slider` 拇指按钮子帧名（`SliderThumbButtonFrame`）。
pub fn slider_thumb_frame_name(node: &Node) -> Option<&str> {
    node_str_prop(node, "SliderThumbButtonFrame")
}

/// `PopupMenu` 标题按钮子帧名（`PopupTitleFrame`）。
pub fn popup_title_frame_name(node: &Node) -> Option<&str> {
    node_str_prop(node, "PopupTitleFrame")
}

/// `PopupMenu` 箭头按钮子帧名（`PopupArrowFrame`）。
pub fn popup_arrow_frame_name(node: &Node) -> Option<&str> {
    node_str_prop(node, "PopupArrowFrame")
}

/// `PopupMenu` 内嵌菜单子帧名（`PopupMenuFrame`）。
pub fn popup_menu_frame_name(node: &Node) -> Option<&str> {
    node_str_prop(node, "PopupMenuFrame")
}

/// `PopupMenu` 右侧按钮内缩值（`PopupButtonInset`）。
pub fn popup_button_inset(node: &Node) -> Option<f32> {
    node_f32_prop(node, "PopupButtonInset")
}

/// 节点是否为 `TEXT` 族帧（需走 `CTextFrame::sub[6/7]` 自适应尺寸）。
pub fn is_text_frame(node: &Node) -> bool {
    node_frame_type(node) == Some("TEXT")
}

// ─────────────────────────
// C7：CTextButtonFrame 内建文字帧习语（E-0334 事实⑥，2026-12-05 M-TEXT-2）
// ─────────────────────────

/// 内建文字帧旗标字位 1（命中测试跳过位——`+0xc`）。
pub const FRAME_FLAG_HIT_SKIP: u32 = 0x2;

/// `CTextButtonFrame` ctor 习语（`FUN_6f0b2010`@`0x6f0b20df`，字节
/// `8B8EE40100008B411083C80209410C`＝`[内帧+0xc] |= [内帧+0x10] | 2`）：内建
/// 文字帧旗标字获得其 `+0x10` 模板位＋位 1（按钮帧自身 `+0xc` 不含位 1——
/// D-s 双通道：ctor 真体域 +0xc 写站唯一作用于内帧＋执行台按钮自身终态）。
/// M-TEXT-W 未决⑤所记偏移 `inner+0x30 |= inner+0x34 | 2` 勘正。
pub fn text_button_inner_flags_idiom(inner_flags_c: u32, inner_flags_10: u32) -> u32 {
    inner_flags_c | (inner_flags_10 | FRAME_FLAG_HIT_SKIP)
}

/// 命中测试跳过判（`FUN_6f0996e0`：`+0xc` 位 1 置位的帧自身不作命中目标——
/// 子帧遍历后、矩形判定前 `0x6f09983e test byte ptr [edi+0xc],2`／`0x6f099842
/// jne`，字节 `F6470C02`／`7516`）。产品命中域＝声明候选表（E-0244）不逐帧
/// 走查，TEXT 子帧天然不在候选内——本判为习语的纯核承载。
pub fn inner_text_frame_hit_skippable(flags_c: u32) -> bool {
    flags_c & FRAME_FLAG_HIT_SKIP != 0
}

// ─────────────────────────
// C4：EditTextFrame TEXT 子帧通道映射（E-0334 事实② 通道＋事实③ 语料面，
// 2026-12-05 M-TEXT-2；接线点登记——本地屏带 EditTextFrame 的三件
// 〔SinglePlayerMenu NewProfileEditBox／ScoreScreen SaveReplayFileEditBox／
// EscMenuSaveGamePanel SaveGameFileEditBox〕尚未有承载屏）
// ─────────────────────────

/// `EditTextFrame` 通道下 `+0x254` 的文字面终态（E-0334 事实②：TEXT 定义
/// `apply`→基座→FRAME 施加→尾段 SetFont；JustH 被尾段 `FUN_6f0a9fc0(+0x254,0)`
/// **强制 0**——TEXT 定义给 1 亦被覆写）。
#[derive(Debug, Clone, PartialEq)]
pub struct EditTextFrameFace {
    /// FrameFont 首参＝柄落 `+0x254` 的字体名（恒等绑定输入）。
    pub font_name: Option<String>,
    /// FrameFont 次参＝字号（`+0x34`；TEXT 定义 FontHeight）。
    pub font_height: Option<f32>,
    /// FontColor（ctor 白缺省）。
    pub color: [f32; 4],
    /// FontFlags 含 FIXEDSIZE（语料三文字模板均带）。
    pub fixed_size: bool,
    /// JustV＝TEXT 定义值（语料模板无对齐属性 ⇒ 构造 0=TOP）。
    pub just_v: u32,
    /// JustH＝尾段强制 0（LEFT）。
    pub just_h: u32,
}

/// 由 TEXT 定义节点取 `EditTextFrame` 通道文字面（`node`＝按 `EditTextFrame`
/// 名解析到的同文件 TEXT 定义〔INHERITS 已编译消解〕）。通道体序：节点 `+0x8`
/// ＝1（已消费）→ 走查器 TEXT apply → 尾段 SetFont——本函数承载**终态读面**，
/// 不建帧。
pub fn editbox_text_frame_face(text_def: &Node) -> EditTextFrameFace {
    let frame_font = node_str_prop(text_def, "FrameFont");
    let font_height = text_def
        .properties
        .iter()
        .rev()
        .find(|p| p.name == "FrameFont" || p.name == "FontHeight")
        .and_then(|p| p.values.get(1))
        .and_then(|v| match v {
            Value::Num(s) => s.parse::<f32>().ok(),
            _ => None,
        });
    let color = text_def
        .properties
        .iter()
        .rev()
        .find(|p| p.name == "FontColor")
        .map(|prop| {
            let f = |i: usize| {
                prop.values
                    .get(i)
                    .and_then(|v| match v {
                        Value::Num(s) => s.parse::<f32>().ok(),
                        _ => None,
                    })
                    .unwrap_or(1.0)
            };
            [
                f(0),
                f(1),
                f(2),
                if prop.values.len() >= 4 { f(3) } else { 1.0 },
            ]
        })
        .unwrap_or([1.0; 4]);
    let fixed_size = text_def
        .properties
        .iter()
        .rev()
        .find(|p| p.name == "FontFlags")
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            Value::Str(s) => Some(s.split_whitespace().any(|t| t == "FIXEDSIZE")),
            _ => None,
        })
        .unwrap_or(false);
    let just_v = text_def
        .properties
        .iter()
        .rev()
        .find(|p| p.name == "FontJustificationV")
        .and_then(|p| p.values.first())
        .map(|v| match v {
            Value::Ident(s) => match s.as_str() {
                "JUSTIFYMIDDLE" => 1u32,
                "JUSTIFYBOTTOM" => 2,
                _ => 0,
            },
            Value::Num(s) => s.parse::<i32>().unwrap_or(0).clamp(0, 2) as u32,
            _ => 0,
        })
        .unwrap_or(0);
    EditTextFrameFace {
        font_name: frame_font.map(str::to_string),
        font_height,
        color,
        fixed_size,
        just_v,
        just_h: 0,
    }
}

/// 内置确定性文本自适应尺寸估算（UI 域单位；在未提供真实字形测量器或无 `fontraster` 特性时使用）。
///
/// 严格对齐 `CTextFrame::sub[6/7]`（E-0315 事实①）：
/// - 空串返回 `[Some(TEXT_MIN_EXTENT), Some(TEXT_MIN_EXTENT)]`；
/// - 非空串单行宽按字符视觉宽估算（ASCII 约 `0.55 * font_h`，宽字符约 `1.0 * font_h`），
///   高度取 `lines * font_h`（含显式 `\n`/`|n` 断行）。
pub fn default_text_extent_ui(node: &Node, resolved_text: Option<&str>) -> [Option<f32>; 2] {
    let text = resolved_text.or_else(|| node_str_prop(node, "Text"));
    let Some(s) = text else {
        return [Some(TEXT_MIN_EXTENT), Some(TEXT_MIN_EXTENT)];
    };
    if s.is_empty() {
        return [Some(TEXT_MIN_EXTENT), Some(TEXT_MIN_EXTENT)];
    }
    let font_h = text_font_height_ui(node);
    let mut max_line_w = 0.0f32;
    let mut cur_w = 0.0f32;
    let mut lines = 1usize;
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '\n' {
            max_line_w = max_line_w.max(cur_w);
            cur_w = 0.0;
            lines += 1;
            i += 1;
            continue;
        }
        if ch == '|' && i + 1 < chars.len() {
            let next = chars[i + 1];
            if next == 'n' || next == 'N' {
                max_line_w = max_line_w.max(cur_w);
                cur_w = 0.0;
                lines += 1;
                i += 2;
                continue;
            }
            if (next == 'c' || next == 'C') && i + 10 <= chars.len() {
                i += 10;
                continue;
            }
            if next == 'r' || next == 'R' {
                i += 2;
                continue;
            }
        }
        let adv = if ch.is_ascii() {
            font_h * 0.55
        } else {
            font_h * 1.0
        };
        cur_w += adv;
        i += 1;
    }
    max_line_w = max_line_w.max(cur_w);
    let w = if max_line_w > 0.0 {
        max_line_w
    } else {
        TEXT_MIN_EXTENT
    };
    let h = (lines as f32) * font_h;
    [Some(w), Some(if h > 0.0 { h } else { TEXT_MIN_EXTENT })]
}
