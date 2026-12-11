//! Options 屏（屏 3）表单控件全链运行态（E-0315 契约 C1–C5＋E-0289 偏好初值消费刀，M15）。
//!
//! 职责：
//! - 管理 `OptionsMenu` 三子面板（`GameplayPanel`/`VideoPanel`/`SoundPanel`）显隐同步；
//! - 持有全部 15 CheckBox、5 Slider、11 PopupMenu（8 静态 FDF `MenuItem`＋`ChatSupportMenu`＋
//!   `ResolutionMenu`＋`ProviderMenu`）、1 EditBox（`GamePortEditBox`，`max_chars=5`）与
//!   `OptionsConfirmDialog`（15s/1.0s 倒计时＋`0xaa000000` 暗幕）运行期状态；
//! - 产出 [`WidgetRenderOverlay`] 与文本覆写表供 `render::frameui` 实时绘制；
//! - 承接鼠标点击/悬停/拖拽、键盘字符/编辑键与每帧墙钟泵，产出偏好/派生同步动作。

use std::collections::{HashMap, HashSet};

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::layout::{LayoutRect, UiScale};
use crate::fdf::tree::{FrameTree, Node};
use crate::fdf::Value;
use crate::font::misc_ui::MiscUiConfig;
use crate::glue::evtrt::optsedit::texquality_derive;
use crate::glue::widgets::{
    match_display_mode, CheckBoxState, ConfirmOutcome, DisplayModeEntry, EditBoxState,
    OptionsConfirmState, PopupMenuState, SliderLayout, SliderState, OPTIONS_CONFIRM_SCRIM_ARGB,
};
use crate::prefs::RuntimePreferences;
use crate::render::frameui::{
    default_text_extent_ui, layout_px_rects_with_widgets_xy, node_f32_prop, node_str_prop,
    popup_menu_frame_name, popup_title_frame_name, resolve_editbox_font_height_in_tree,
    slider_thumb_frame_name, EditBoxTextOverlay, MarkupVAlign, OpenPopupOverlay, RuntimeText,
    RuntimeTextMap, WidgetRenderOverlay, SLOT9_GUARD_VISIBLE_MASK,
};

use super::lan::editbox_caret_overlay_xy;

/// Options 三子面板帧名（顺序对应 tab `0/1/2`：Gameplay/Video/Sound，E-0167 事实②）。
pub const OPTIONS_PANEL_NAMES: [&str; 3] = ["GameplayPanel", "VideoPanel", "SoundPanel"];

/// Options 全部 15 枚 CheckBox 与偏好 id 映射（E-0289 事实⑤ × `prefs/table.rs` 逐项核实）。
pub const OPTIONS_CHECKBOX_PREFS: [(&str, u32, Option<u32>); 15] = [
    ("MouseScrollDisableCheckBox", 0x28, None),
    ("TooltipsCheckBox", 0x2a, None),
    ("SubgroupCheckBox", 0x3b, None),
    ("FormationToggleCheckBox", 0x2d, None),
    ("CustomKeysCheckBox", 0x3d, None),
    ("HealthBarsCheckBox", 0x2b, None),
    ("AutosaveReplayCheckBox", 0x3f, None),
    ("SoundCheckBox", 0x1c, Some(0x08)),
    ("MusicCheckBox", 0x1a, Some(0x06)),
    ("AmbientCheckBox", 0x1e, Some(0x0b)),
    ("MovementCheckBox", 0x1f, None),
    ("SubtitlesCheckBox", 0x21, None),
    ("UnitCheckBox", 0x20, None),
    ("EnviroCheckBox", 0x19, None),
    ("PositionalCheckBox", 0x18, None),
];

/// Options 全部 5 枚 Slider 与偏好 id 映射（E-0289 事实⑤）。
pub const OPTIONS_SLIDER_PREFS: [(&str, u32, Option<u32>); 5] = [
    ("MouseScrollSlider", 0x27, None),
    ("KeyScrollSlider", 0x29, None),
    ("GammaSlider", 5, Some(0x0c)),
    ("SoundVolumeSlider", 0x1d, Some(0x09)),
    ("MusicVolumeSlider", 0x1b, Some(0x07)),
];

/// Options 静态/动态 PopupMenu 与偏好 id 映射（`ResolutionMenu` 走宿主显示模式表；
/// 选择维=E-0337 事实③四元组 (w,h,bpp,adapter=id3)）。
pub const OPTIONS_POPUP_PREFS: [(&str, Option<u32>, Option<u32>); 11] = [
    ("ChatSupportMenu", Some(0x4e), None),
    ("ResolutionMenu", None, Some(0x0d)),
    ("ModelDetailMenu", Some(6), None),
    ("AnimQualityMenu", Some(7), None),
    ("TextureQualityMenu", Some(8), Some(0x0e)),
    ("ParticlesMenu", Some(0xb), None),
    ("LightsMenu", Some(0xc), None),
    ("ShadowsMenu", Some(0xe), None),
    ("OcclusionMenu", Some(0xf), None),
    ("SpellFilterMenu", Some(0x15), None),
    ("ProviderMenu", Some(0x17), Some(0x0a)),
];

/// 无头验证用显示模式表（窗口装配走
/// [`super::host_display::enumerate_host_display_modes`] 宿主枚举，E-0337 契约 D1）。
pub const DEFAULT_DISPLAY_MODES: [DisplayModeEntry; 5] = [
    DisplayModeEntry {
        refresh: 60,
        width: 800,
        height: 600,
        bpp: 32,
    },
    DisplayModeEntry {
        refresh: 60,
        width: 1024,
        height: 768,
        bpp: 32,
    },
    DisplayModeEntry {
        refresh: 60,
        width: 1280,
        height: 960,
        bpp: 32,
    },
    DisplayModeEntry {
        refresh: 60,
        width: 1280,
        height: 1024,
        bpp: 32,
    },
    DisplayModeEntry {
        refresh: 60,
        width: 1600,
        height: 1200,
        bpp: 32,
    },
];

/// `ProviderMenu` 固定三项（E-0337 事实⑥：表 `0x6fb694b4` 3 项 × 5 槽，计数恒 3
/// `FUN_6f339d00`、取名 `FUN_6f339d10(i)` i≤2；能力位测只在选择处理弹窗面，
/// 三项恒装填）。名字为 .rdata 直读字节（0x6f989060/0x6f98909c/0x6f9890dc）。
pub const PROVIDER_MENU_ITEMS: [&str; 3] = [
    "Dolby Surround",
    "Miles Emulated 3D",
    "Creative Labs EAX2 (tm)",
];

/// `ResolutionMenu` 项字号恒覆写映射（`FUN_6f299570`，E-0337 事实①/契约 D2）：
/// 同组行数 >0x16(22) → `0x3c03126f`（紧凑档 ≈0.008），否则 `0x3c343958`（常规档
/// ≈0.011）。位型直铸避免十进制舍入漂移；p0 恒 0 ⇒ 同组=全表（行数=项数）。
pub fn resolution_menu_item_font_height(item_count: usize) -> f32 {
    f32::from_bits(if item_count > 0x16 {
        0x3c03_126f
    } else {
        0x3c34_3958
    })
}

/// 控件交互后交给 `MenuRuntime` 消费的副作用。
#[derive(Debug, Clone, PartialEq)]
pub enum OptionsWidgetEffect {
    /// 控件态改变并要求同步到 `rt.ok_values`（及直发 case 通道）。
    PrefEdited {
        pref_id: u32,
        value: i32,
        case: Option<u32>,
    },
    /// `TextureQualityMenu` (`case 0x0e`) 派生 `{9=miplevel, 10=texcolordepth}`。
    TextureQualityDerived {
        sel: i32,
        miplevel: i32,
        texcolordepth: i32,
    },
    /// `ResolutionMenu` (`case 0x0d`) 触发 15s 分辨率确认弹窗。
    ResolutionConfirmOpened {
        previous_mode: usize,
        pending_mode: usize,
    },
    /// `OptionsConfirmDialog` 确认/取消/超时回滚结果。
    ConfirmResolved(ConfirmOutcome),
    /// 仅视觉变化（展开/收起下拉、聚焦/光标变化等），需要 `refresh()`。
    VisualOnly,
}

/// Options 屏（屏 3）表单控件全链状态。
#[derive(Debug, Clone)]
pub struct OptionsWidgetsState {
    pub active_tab: Option<u8>,
    pub checkboxes: HashMap<FrameId, (String, u32, Option<u32>, CheckBoxState)>,
    pub sliders: HashMap<FrameId, (String, u32, Option<u32>, SliderState)>,
    pub popups: HashMap<FrameId, (String, Option<u32>, Option<u32>, PopupMenuState)>,
    pub editboxes: HashMap<FrameId, (String, u32, EditBoxState)>,
    pub display_modes: Vec<DisplayModeEntry>,
    pub committed_mode: usize,
    pub dragging_slider: Option<FrameId>,
    pub open_popup: Option<FrameId>,
    pub focused_editbox: Option<FrameId>,
    pub confirm: OptionsConfirmState,
    /// `OptionsConfirmDialog` 独立 FDF 子树（按名从 `OptionsMenu.fdf` 定义编译，居中展示）。
    pub confirm_tree: Option<FrameTree>,
    pub confirm_root: Option<FrameId>,
    /// 上一次渲染展开菜单时的逐项像素矩形缓存（供点击/悬停命中）。
    last_open_popup_rect: Option<([f32; 4], Vec<[f32; 4]>)>,
    resolution_release: Option<ResolutionRelease>,
    /// 文本帧自适应尺寸真测回调（E-0315 事实① `CTextFrame::sub[6/7]`＝真实字形
    /// 度量）。`fontraster` 运行期由 menuflow 接线——**与出字路径同一函数**
    /// （`render::text_extent_of`）；`None`＝无字体的测试档走内置确定性估测。
    /// 2026-12-04 选项对齐刀：旧形控件布局恒走英文键名估测，zh-CN 下滑条
    /// LEFT←「慢」RIGHT 锚比真测宽 15.6px（「快」标签压进滑条）。
    pub text_measurer: Option<TextMeasurerHandle>,
}

/// 真测回调句柄（`&'static TextSizeFn` 的 `Debug`/`Clone` 载体）——定义见
/// [`super::text_measurer`]（第 106 轮迁出共享；本路径保留供既有消费面）。
pub use super::text_measurer::TextMeasurerHandle;

#[derive(Debug, Clone, Copy)]
enum ResolutionRelease {
    Title(FrameId),
    Consumed,
}

impl OptionsWidgetsState {
    /// 装配期构建：从 `OptionsMenu` 帧树扫描全部表单控件，装载静态 `MenuItem` 并按 `prefs` 置初值。
    ///
    /// `host_modes`＝宿主显示模式表（E-0337 契约 D1；`super::host_display` 宿主枚举，
    /// headless/测试传 `None` 落 [`DEFAULT_DISPLAY_MODES`] 兜底）。
    pub fn assemble(
        arena: &mut FrameArena,
        tree: &FrameTree,
        prefs: &mut RuntimePreferences,
        resolve_str: &dyn Fn(&str) -> String,
        host_modes: Option<Vec<DisplayModeEntry>>,
    ) -> Self {
        let mut node_by_name: HashMap<&str, &Node> = HashMap::new();
        for node in tree.nodes() {
            if let Some(name) = node.name.as_deref() {
                node_by_name.insert(name, node);
            }
        }

        let mut checkboxes = HashMap::new();
        for &(name, pref_id, case) in &OPTIONS_CHECKBOX_PREFS {
            if let Some(fid) = arena.find_child(name) {
                checkboxes.insert(
                    fid,
                    (name.to_string(), pref_id, case, CheckBoxState::default()),
                );
            }
        }

        let mut sliders = HashMap::new();
        for &(name, pref_id, case) in &OPTIONS_SLIDER_PREFS {
            if let Some(fid) = arena.find_child(name) {
                let mut st = SliderState::default();
                if let Some(node) = node_by_name.get(name) {
                    if let Some(mn) = node_f32_prop(node, "SliderMinValue") {
                        st.min = mn;
                    }
                    if let Some(mx) = node_f32_prop(node, "SliderMaxValue") {
                        st.max = mx;
                    }
                    if let Some(step) = node_f32_prop(node, "SliderStepSize") {
                        st.set_step_size(step);
                    }
                    if let Some(init) = node_f32_prop(node, "SliderInitialValue") {
                        let _ = st.set_value(init, false);
                    }
                    if node
                        .properties
                        .iter()
                        .any(|p| p.name == "SliderLayoutVertical")
                    {
                        st.layout = SliderLayout::Vertical;
                    } else {
                        st.layout = SliderLayout::Horizontal;
                    }
                }
                sliders.insert(fid, (name.to_string(), pref_id, case, st));
            }
        }

        let (display_modes, source) = match host_modes {
            Some(modes) => (modes, "host"),
            None => (DEFAULT_DISPLAY_MODES.to_vec(), "headless-fixture"),
        };
        println!(
            "OPTIONS-DISPLAY-MODES source={source} projected={} first={}",
            display_modes.len(),
            display_modes
                .first()
                .map(|m| m.label())
                .unwrap_or_else(|| "-".into())
        );
        let mut popups = HashMap::new();
        for &(name, pref_id, case) in &OPTIONS_POPUP_PREFS {
            if let Some(fid) = arena.find_child(name) {
                let mut st = PopupMenuState::default();
                if let Some(node) = node_by_name.get(name) {
                    if let Some(inset) = node_f32_prop(node, "PopupButtonInset") {
                        st.button_inset = inset;
                    }
                    // 读取内嵌 CMenu 节点的样式与 FDF 静态 MenuItem（E-0315 事实④ `apply[21]`；
                    // 项字号/高亮色＝E-0334 事实④ C5——2026-12-05 M-TEXT-2 补站）。
                    if let Some(menu_name) = popup_menu_frame_name(node) {
                        if let Some(mnode) = node_by_name.get(menu_name) {
                            if let Some(ih) = node_f32_prop(mnode, "MenuItemHeight") {
                                st.item_height = ih;
                            }
                            if let Some(bd) = node_f32_prop(mnode, "MenuBorder") {
                                st.border = bd;
                            }
                            // `MenuFontHeight` → `FUN_6f0b3740`（`+0x208`；0＝未设走父链）。
                            if let Some(fh) = node_f32_prop(mnode, "MenuFontHeight") {
                                st.item_font_height = fh;
                            }
                            // `MenuTextHighlightColor` → `A<<24|R<<16|G<<8|B` →
                            // `FUN_6f0b3790`（`+0x204`；FDF 分量序 R G B [A]，缺省
                            // A=1.0——`FUN_6f08be70`，E-0334 事实④末条）。
                            if let Some(prop) = mnode
                                .properties
                                .iter()
                                .rev()
                                .find(|p| p.name == "MenuTextHighlightColor")
                            {
                                let comp = |i: usize| -> f32 {
                                    prop.values.get(i).and_then(val_f32).unwrap_or(1.0)
                                };
                                let byte = |c: f32| -> u32 { (c * 255.0) as u32 & 0xFF };
                                st.highlight_argb = byte(comp(3)) << 24
                                    | byte(comp(0)) << 16
                                    | byte(comp(1)) << 8
                                    | byte(comp(2));
                            }
                            for p in &mnode.properties {
                                if p.name == "MenuItem" {
                                    if let Some(Value::Str(raw)) = p.values.first() {
                                        // 第三值 n（语料全 −2 ⇒ 文件序尾插；位置规则见
                                        // [`PopupMenuState::add_item_at`]，E-0334 事实④）。
                                        let n = p
                                            .values
                                            .get(1)
                                            .and_then(val_f32)
                                            .map(|v| v as i32)
                                            .unwrap_or(-2);
                                        st.add_item_at(resolve_str(raw), n);
                                    }
                                }
                            }
                        }
                    }
                }
                if name == "ResolutionMenu" && st.items.is_empty() {
                    // FUN_6f299570 装填环（E-0337 事实①/契约 D1·D2）：项名=
                    // FUN_6f28da40 "%dx%dx%d"(宽,高,bpp) 全表尾插（p0 恒 0 ⇒
                    // 同组行=全表）；项字号随后恒覆写（>0x16 紧凑档）。行高
                    // `+0x1fc` 同站两分支恒覆写（0.008/0.011，E-0337 事实①
                    // 「否则同站写」；P-B——模板 MenuItemHeight 0.014 被压倒，
                    // 行数多时列表不再越出屏底）。
                    for dm in &display_modes {
                        st.add_item(dm.label());
                    }
                    st.item_font_height = resolution_menu_item_font_height(st.items.len());
                    st.item_height = resolution_menu_item_font_height(st.items.len());
                } else if name == "ChatSupportMenu" && st.items.is_empty() {
                    // FUN_6f299430 形（E-0337 增补 R141 §③/契约 E6）：键面活读
                    // ＝计数键 ChatFontCount＋逐键 ChatFontDisplayName<i>，查无
                    // 即空——缺省语料（计数 5 在档、逐键全无）＝空菜单。活读
                    // 装填在装配侧 `refill_chat_support_menu`（misc_ui 生效链
                    // 读数在屏 3 装配后才可用），此处保持零静态项。
                } else if name == "ProviderMenu" && st.items.is_empty() {
                    // FUN_6f339d00/d10 固定三项表（E-0337 事实⑥/契约 D5）。
                    for item in PROVIDER_MENU_ITEMS {
                        st.add_item(item.to_string());
                    }
                }
                popups.insert(fid, (name.to_string(), pref_id, case, st));
            }
        }

        let mut editboxes = HashMap::new();
        if let Some(fid) = arena.find_child("GamePortEditBox") {
            let mut st = EditBoxState::default();
            if let Some(node) = node_by_name.get("GamePortEditBox") {
                // C2 八属性写站的 FDF 读站（E-0334 事实②；INHERITS 施加后同名属性
                // 已入宿主节点——apply.rs 编译期消解）。语料三模板均无字体/文字
                // 属性 ⇒ 这些读站现多为零读数，站面按证据补齐。
                if let Some(bd) = node_f32_prop(node, "EditBorderSize") {
                    st.border_size = bd;
                }
                // 属性名＝`EditTextOffset`（E-0334 勘误候选 6：属性表 0x6f958914
                // token 0x15c；`EditTextInset` 是 `UpdateTextInset` 的方法名用词
                // ——2026-12-05 M-TEXT-2 改，M-CARET-W 未决 5 销案）。
                if let Some(prop) = node
                    .properties
                    .iter()
                    .rev()
                    .find(|p| p.name == "EditTextOffset")
                {
                    let x = prop.values.first().and_then(val_f32).unwrap_or(0.0);
                    let y = prop.values.get(1).and_then(val_f32).unwrap_or(0.0);
                    st.text_inset = [x, y];
                }
                // `EditMaxChars`（位 0x40 → `+0x1f0`）——slot55 硬值在其后施加
                // （apply 序＝E-0289 事实③）。
                if let Some(mc) = node_f32_prop(node, "EditMaxChars") {
                    st.set_max_chars(mc.max(0.0) as usize);
                }
                // `EditText`（位 0x10 → `FUN_6f0b0450(…,1)`→SetText；ctor 第 4 栈参
                // 同通道终态）。
                if let Some(t) = node_str_prop(node, "EditText") {
                    st.set_text(resolve_str(t));
                }
                // `EditTextHeight`（位 0x20 → `FUN_6f0b0500` 六帧同写＋`+0x24c`）。
                if let Some(h) = node_f32_prop(node, "EditTextHeight") {
                    st.set_text_height(h);
                }
            }
            // E-0289 事实③：`COptionsMenu::slot55` 对 `GamePortEditBox` 调 `FUN_6f0b05f0(5)`。
            st.set_max_chars(5);
            editboxes.insert(fid, ("GamePortEditBox".to_string(), 0x2f, st));
        }

        let mut this = Self {
            active_tab: None,
            checkboxes,
            sliders,
            popups,
            editboxes,
            display_modes,
            committed_mode: 0,
            dragging_slider: None,
            open_popup: None,
            focused_editbox: None,
            confirm: OptionsConfirmState::default(),
            confirm_tree: None,
            confirm_root: None,
            last_open_popup_rect: None,
            resolution_release: None,
            text_measurer: None,
        };
        this.sync_from_prefs(prefs);
        // 对齐 `COptionsMenu::slot55`（`FUN_6f2902c0`，E-0167②）对 `+0x1fc/+0x234/+0x26c`
        // 三次 `vt+0xd0` 隐藏与 ctor `[+0x16c]=3`（E-0016）：入场未选 tab 时三面板全隐。
        this.sync_active_tab(arena, None);
        this
    }

    /// 按 E-0289 事实⑤（`FUN_6f295030`）与 E-0315 事实④（`FUN_6f29be20`）把偏好初值同步到全部控件态。
    pub fn sync_from_prefs(&mut self, prefs: &mut RuntimePreferences) {
        for (_, pref_id, _, cb) in self.checkboxes.values_mut() {
            let v = prefs.read_int(*pref_id);
            let _ = cb.set_checked(v != 0);
        }
        for (_, pref_id, _, sl) in self.sliders.values_mut() {
            let v = prefs.read_int(*pref_id).abs() as f32;
            let _ = sl.set_value(v, false);
        }
        // `FUN_6f29be20(w, h, bpp, p0组维)`（E-0315 事实④；E-0337 事实③④勘正：
        // id3=adapter 组维非 refresh；先选 0、四元组精确命中才改选、无近似回退）。
        let rw = prefs.read_int(0).max(0) as u32;
        let rh = prefs.read_int(1).max(0) as u32;
        let bpp = prefs.read_int(2).max(0) as u32;
        let adapter = prefs.read_int(3).max(0) as u32;
        let mode_idx = match_display_mode(&self.display_modes, rw, rh, bpp, adapter).unwrap_or(0);
        self.committed_mode = mode_idx;
        for (name, pref_id, _, pm) in self.popups.values_mut() {
            if name == "ResolutionMenu" {
                pm.select_item(mode_idx);
            } else if let Some(pid) = *pref_id {
                let v = prefs.read_int(pid).max(0) as usize;
                pm.select_item(v.min(pm.items.len().saturating_sub(1)));
            }
        }
        for (_, pref_id, eb) in self.editboxes.values_mut() {
            let v = prefs.read_int(*pref_id);
            eb.set_text(v.to_string());
        }
        self.open_popup = None;
        self.dragging_slider = None;
        self.blur_editbox();
    }

    /// 按当前选中的 tab 同步 `GameplayPanel`/`VideoPanel`/`SoundPanel` 可见守卫位。
    ///
    /// - `None`：对齐 `COptionsMenu` ctor（`[+0x16c]=3`，E-0016）与 `slot55`（`FUN_6f2902c0`
    ///   对 `+0x1fc/+0x234/+0x26c` 三次 `vt+0xd0`，E-0167②），三子面板全隐，同步与 TopLeft
    ///   角层 `Options Stand`（石板 `G[26..31]` `KGAO=0.0`，E-0306 增补二）一致。
    /// - `Some(t)`：仅第 `t.min(2)` 个面板可见，其余两面板隐藏。
    pub fn sync_active_tab(&mut self, arena: &mut FrameArena, tab: Option<u8>) {
        let next = tab.map(|t| t.min(2));
        self.active_tab = next;
        self.open_popup = None;
        self.dragging_slider = None;
        if next != Some(0) {
            self.blur_editbox();
        }
        for (idx, panel_name) in OPTIONS_PANEL_NAMES.iter().enumerate() {
            if let Some(fid) = arena.find_child(panel_name) {
                let body = arena.body_mut(fid);
                if next == Some(idx as u8) {
                    body.flags_c &= !SLOT9_GUARD_VISIBLE_MASK;
                } else {
                    body.flags_c |= 1;
                }
            }
        }
    }

    /// 同步 `GameplayPanel`/`VideoPanel`/`SoundPanel` 可见守卫位（仅 `tab` 面板可见）。
    pub fn sync_panel_visibility(&mut self, arena: &mut FrameArena, tab: u8) {
        self.sync_active_tab(arena, Some(tab));
    }

    /// 按控件名查当前状态（便于验收测试与诊断）。
    pub fn checkbox_checked(&self, name: &str) -> Option<bool> {
        self.checkboxes
            .values()
            .find(|(n, _, _, _)| n == name)
            .map(|(_, _, _, st)| st.is_checked())
    }

    pub fn slider_value(&self, name: &str) -> Option<f32> {
        self.sliders
            .values()
            .find(|(n, _, _, _)| n == name)
            .map(|(_, _, _, st)| st.value)
    }

    pub fn popup_selected(&self, name: &str) -> Option<usize> {
        self.popups
            .values()
            .find(|(n, _, _, _)| n == name)
            .and_then(|(_, _, _, st)| st.selected)
    }

    pub fn popup_title(&self, name: &str) -> Option<&str> {
        self.popups
            .values()
            .find(|(n, _, _, _)| n == name)
            .map(|(_, _, _, st)| st.title_text())
    }

    pub fn editbox_text(&self, name: &str) -> Option<&str> {
        self.editboxes
            .values()
            .find(|(n, _, _)| n == name)
            .map(|(_, _, st)| st.text.as_str())
    }

    /// 构造供 `frameui::walk_screen_with_widgets` 消费的 [`WidgetRenderOverlay`]。
    pub fn build_render_overlay(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
    ) -> WidgetRenderOverlay<'static> {
        self.build_render_overlay_xy(arena, tree, root, host, UiScale::uniform(ui_scale))
    }

    /// 分轴定标版 [`Self::build_render_overlay`]（`ui_scale = (W/0.8, H/0.6)`）。
    pub fn build_render_overlay_xy(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
    ) -> WidgetRenderOverlay<'static> {
        let mut node_by_name: HashMap<&str, &Node> = HashMap::new();
        for n in tree.nodes() {
            if let Some(nm) = n.name.as_deref() {
                node_by_name.insert(nm, n);
            }
        }

        let mut checked_frames = HashSet::new();
        for (&fid, (_, _, _, cb)) in &self.checkboxes {
            if cb.is_checked() {
                checked_frames.insert(fid);
            }
        }

        // 先用自适应文本布局求一遍基础矩形，算出各 Slider Thumb 精确 UI 偏移与展开菜单坐标。
        let base_overlay = WidgetRenderOverlay::adaptive(self.text_measurer.map(|h| h.0));
        let base_rects =
            layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &base_overlay);
        let rect_map: HashMap<FrameId, [f32; 4]> = base_rects.into_iter().collect();

        let mut slider_thumbs = HashMap::new();
        for (&fid, (name, _, _, sl)) in &self.sliders {
            let Some(&sr) = rect_map.get(&fid) else {
                continue;
            };
            let is_vert = sl.layout == SliderLayout::Vertical;
            let slider_len_ui = if !is_vert {
                (sr[2] - sr[0]) / ui_scale.x
            } else {
                (sr[3] - sr[1]) / ui_scale.y
            };
            let thumb_len_ui = node_by_name
                .get(name.as_str())
                .and_then(|n| slider_thumb_frame_name(n))
                .and_then(|tn| node_by_name.get(tn))
                .and_then(|tn| {
                    if !is_vert {
                        tn.layout.width.map(|v| v as f32)
                    } else {
                        tn.layout.height.map(|v| v as f32)
                    }
                })
                .unwrap_or(0.016);
            let off_ui = sl.thumb_offset(slider_len_ui, thumb_len_ui);
            slider_thumbs.insert(fid, (is_vert, off_ui));
        }

        // 展开中 PopupMenu 的置顶几何（E-0315 事实④ `CMenu::Layout`）。
        let mut open_popup = None;
        self.last_open_popup_rect = None;
        if let Some(pfid) = self.open_popup {
            if let (Some(&pr), Some((pname, _, _, pm))) =
                (rect_map.get(&pfid), self.popups.get(&pfid))
            {
                if pm.open && !pm.items.is_empty() {
                    // 项宽估测口径沿留（项字号取 `MenuFontHeight`，缺省 0.011——
                    // 语料 `StandardPopupMenuMenuTemplate FrameFont "MasterFont",0.011`）。
                    let item_font = if pm.item_font_height > 0.0 {
                        pm.item_font_height
                    } else {
                        0.011
                    };
                    let item_ws: Vec<f32> = pm
                        .items
                        .iter()
                        .map(|s| (s.chars().count() as f32) * item_font * 0.6)
                        .collect();
                    let ml = pm.layout_menu(&item_ws);
                    let mw = ml.width * ui_scale.x;
                    let mh = ml.height * ui_scale.y;
                    let x0 = pr[0];
                    let y0 = pr[3]; // 紧贴 PopupMenu 底沿向下展开
                    let menu_px = [x0, y0, x0 + mw, y0 + mh];
                    let border_px_x = pm.border * ui_scale.x;
                    let border_px_y = pm.border * ui_scale.y;
                    let ih_px = pm.item_height * ui_scale.y;
                    let item_px: Vec<[f32; 4]> = (0..pm.items.len())
                        .map(|i| {
                            let iy0 = y0 + border_px_y + (i as f32) * ih_px;
                            [x0 + border_px_x, iy0, x0 + mw - border_px_x, iy0 + ih_px]
                        })
                        .collect();
                    // 展开菜单背板面＝CMenu 节点 `ControlBackdrop` 指向的**子
                    // BACKDROP 帧名**（E-0315 事实④ 模板链：
                    // `StandardPopupMenuMenuTemplate.ControlBackdrop`＝
                    // `StandardPopupMenuMenuBackdropTemplate` INHERITS
                    // `StandardBorderedButtonBackdropTemplate`——平铺背景
                    // `GlueScreen-Button1-BackdropBackground.blp`＋八向角旗
                    // `CornerSize 0.016`/`BackgroundSize 0.032`/`Insets 0.004×4`＋
                    // `EdgeFile` 九宫边；E-0223②③④ 九宫发射定谳，走查侧
                    // `emit_backdrop` 单源消费）。旧「从 MENU 节点直读
                    // `Backdrop*`」＝属性在 ControlBackdrop 子帧上恒缺席 ⇒
                    // 实心深色错面（2026-12-11 用户报障对版窗废止）。
                    let backdrop_frame = node_by_name
                        .get(pname.as_str())
                        .and_then(|n| popup_menu_frame_name(n))
                        .and_then(|mn| node_by_name.get(mn))
                        .and_then(|menu_node| node_str_prop(menu_node, "ControlBackdrop"))
                        .map(str::to_string);
                    self.last_open_popup_rect = Some((menu_px, item_px.clone()));
                    // C11 改接（2026-12-06 M-TEXT-3；被改旧行为注记）：悬停 quad
                    // 色通道＝高亮子件活动色——悬停 `[+0x240]`／非悬停 `[+0x244]`
                    // （e0334 增补 C 节色选站，纯核 `listbox_highlight_e0334b`）。
                    // 两色写方＝apply[15] `FUN_6f093ef0`（定义侧色块 def+0x1fc..
                    // +0x208 ×255 打包）——语料菜单两色恒 0（第二 ctor 清零站
                    // 0x6f0ac8b7/c1、四个独立 setter 全档零引用死体），且语料
                    // `MenuItem` 定义无该色块 ⇒ 恒 0＝证据值；FDF 读站（apply[15]
                    // 属性名未取证）登记沿留。子件色 0 ⇒ walk.rs 不画悬停 quad；
                    // 可见高亮仍走 `+0x1f8` 文字色通道（`highlight_argb`＝`+0x204`
                    // 既有 C5 承载，本结构不再携带展包）。
                    let (color_hover, color_rest) = (0u32, 0u32);
                    let highlight_child_color = if pm.hover_index.is_some() {
                        color_hover
                    } else {
                        color_rest
                    };
                    open_popup = Some(OpenPopupOverlay {
                        popup_frame: pfid,
                        menu_px,
                        item_px,
                        hover_index: pm.hover_index,
                        backdrop_frame,
                        highlight_child_color,
                        texts: pm.items.clone(),
                        item_font_height: pm.item_font_height,
                        highlight_argb: pm.highlight_argb,
                    });
                }
            }
        }

        // 可见中的 `CEditBox` 光标帧（`+0x258`＝`'|'` 字形帧；E-0315 C5 光标面收口）。
        // MENU-EV9 §A（契约 MF-1）：`OptionsMenu` 继承 `StandardFrameTemplate`（`MasterFont 0.015`）
        // ⇒ `GamePortEditBox` 字号走屏根分支 2 量化回算高（Y=600 `0x3c75c290` / 15px，
        // Y=768 `0x3c733334` / 19px），若 `EditTextHeight > 0` 则分支 1 压倒父链。
        let viewport_y = host.c[2] - host.c[0];
        let editbox_caret = self.focused_editbox.and_then(|efid| {
            let r = rect_map.get(&efid)?;
            let (name, _, eb) = self.editboxes.get(&efid)?;
            let font_h = resolve_editbox_font_height_in_tree(eb, tree, name, viewport_y);
            editbox_caret_overlay_xy(eb, name, tree, *r, ui_scale, font_h)
        });

        // 可见中的 `CEditBox` 主文字帧 `+0x254`（E-0334 C1/C4 ＋ 增补 MENU-EV9 §A 契约 MF-1：
        // 屏 3 `GamePortEditBox` 正文与光标共用屏根分支 2 量化字号／`EditTextHeight` 分支 1 压倒门）。
        // 可见门＝编辑框所在面板为当前 tab（走查叠层不读帧可见守卫）。
        let editbox_text = self.editbox_text_overlay(tree, &rect_map, ui_scale, viewport_y);

        let confirm_scrim = self.confirm.open.then(|| {
            let a = ((OPTIONS_CONFIRM_SCRIM_ARGB >> 24) & 0xff) as f32 / 255.0;
            [0.0, 0.0, 0.0, a]
        });

        let mut ov = WidgetRenderOverlay::adaptive(self.text_measurer.map(|h| h.0));
        ov.checked_frames = checked_frames;
        ov.slider_thumbs = slider_thumbs;
        ov.open_popup = open_popup;
        ov.confirm_scrim = confirm_scrim;
        ov.editbox_caret = editbox_caret;
        ov.editbox_text = editbox_text;
        // 下拉框标题文字（`SetText` 回写面——出字器消费）。
        ov.runtime_text = self.popup_title_runtime_text(arena, tree);
        ov
    }

    /// `GamePortEditBox` 主文字帧 `+0x254` 出字描述（E-0334 C1／C4 ＋ MENU-EV9 §A 契约 MF-1）。
    /// 字号＝`EditTextHeight` >0 取之（分支 1 压倒父链高），否则沿 `OptionsMenu` 屏根
    /// `StandardFrameTemplate` 继承链走分支 2 句柄量化回算高（Y=600 `0x3c75c290`/15px，
    /// Y=768 `0x3c733334`/19px；裸根才退缺省槽 0 `0.012f`）；色＝FDF `EditTextColor`
    /// （C2 位 4，ctor 白缺省）；旗标＝ctor `0x3008`（出字器固定，C1）。
    /// 所在面板非当前 tab ⇒ `None`（编辑框随面板隐藏）。
    fn editbox_text_overlay(
        &self,
        tree: &FrameTree,
        rect_map: &HashMap<FrameId, [f32; 4]>,
        ui_scale: UiScale,
        viewport_y: f32,
    ) -> Option<EditBoxTextOverlay> {
        let (fid, (_, _, eb)) = self.editboxes.iter().next()?;
        let r = *rect_map.get(fid)?;
        // 面板可见门：沿 FDF 树父链找编辑框所属面板（OPTIONS_PANEL_NAMES 之一），
        // 恰当前 tab 面板可见。父链上无面板＝全屏直挂（不过门）。
        if let Some(node) = tree
            .nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some("GamePortEditBox"))
        {
            let mut cur = node.parent;
            let mut panel_tab: Option<u8> = None;
            while let Some(pid) = cur {
                let p = &tree.nodes()[pid.index()];
                if let Some(idx) = OPTIONS_PANEL_NAMES
                    .iter()
                    .position(|nm| Some(*nm) == p.name.as_deref())
                {
                    panel_tab = Some(idx as u8);
                    break;
                }
                cur = p.parent;
            }
            if let Some(tab) = panel_tab {
                if self.active_tab != Some(tab) {
                    return None;
                }
            }
        }
        let node = tree
            .nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some("GamePortEditBox"));
        let font_height_ui =
            resolve_editbox_font_height_in_tree(eb, tree, "GamePortEditBox", viewport_y);
        // 主色（C2 `EditTextColor` 位 4 → `+0x254` 与 `+0x258` 同写——此处主文字
        // 帧 `+0x254` 面；ctor 缺省白）。
        let color = node
            .and_then(|n| {
                n.properties
                    .iter()
                    .rev()
                    .find(|p| p.name == "EditTextColor")
            })
            .map(|prop| {
                let comp = |i: usize| prop.values.get(i).and_then(val_f32).unwrap_or(1.0);
                [
                    comp(0),
                    comp(1),
                    comp(2),
                    if prop.values.len() >= 4 { comp(3) } else { 1.0 },
                ]
            })
            .unwrap_or([1.0; 4]);
        Some(EditBoxTextOverlay {
            text: eb.text.clone(),
            container_px: eb.container_rect_px_xy(r, ui_scale),
            font_height_ui,
            color,
            // C10 槽 66 滚动承载（2026-12-06 M-TEXT-3）：正文/光标共用；无槽 66
            // 持久态槽位（+0x22c/+0x168 对应字段未建）⇒ ctor 缺省种子＝工程承载
            // 近似（当前产品编辑框正文全文适配视口，scroll≡0 行为不变）——
            // 持久槽登记归后续窗（editbox.rs 模块注记）。
            scroll: Some(
                crate::render::frameui::editbox_scroll_e0334b::EditBoxScrollCarrier::from_editbox(
                    eb.text.len(),
                    eb.cursor,
                ),
            ),
        })
    }

    /// 各下拉框标题文字的运行期覆写表（E-0315 事实④：标题＝选中项文本——
    /// `FUN_6f0b41a0` 选中即 `SetText(FUN_6f0b2470(标题按钮), 项文本)`〔域 B `0x100` 未置〕，
    /// `AddItem` 首项回写同形）。落点＝标题按钮的 **TEXT 子帧**（`FUN_6f0b2470`＝
    /// `return [ECX+0x1e4]` 取字帧；按钮帧自身无文本）。垂直对齐＝MIDDLE：`CPopupMenu` ctor
    /// `0x6f0b38c0..0x6f0b38cf` 对该帧调 `FUN_6f0aa2b0(1)`（`rt+0x21c` 写＋脏 `+0x224`）。
    /// 字体经父链取按钮 `FrameFont`（出字器承载）。
    ///
    /// 编辑框 `GamePortEditBox` 文字不在本表（它不是按钮 TEXT 子帧）——其主文字
    /// 帧 `+0x254` ctor 终态已由 E-0334 事实①闭合（柄 0／字号 0／JustV 2／JustH 0／
    /// 白／旗标 0x3008），经 [`Self::editbox_text_overlay`] 通道出字
    /// （2026-12-05 M-TEXT-2）。
    fn popup_title_runtime_text(&self, arena: &FrameArena, tree: &FrameTree) -> RuntimeTextMap {
        let mut out = RuntimeTextMap::new();
        for (&pfid, (pname, _, _, pm)) in &self.popups {
            let title = pm.title_text();
            if title.is_empty() {
                continue;
            }
            if let Some(tfid) = popup_title_text_frame(arena, tree, pfid, pname) {
                out.insert(
                    tfid,
                    RuntimeText {
                        text: title.to_string(),
                        valign: Some(MarkupVAlign::Middle),
                    },
                );
            }
        }
        out
    }

    /// 鼠标按下（负责滑条开始拖拽、展开菜单外点击关闭、或拦截确认弹窗）。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_press(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
        x: f32,
        y: f32,
        now_secs: f64,
    ) -> Option<Vec<OptionsWidgetEffect>> {
        self.handle_mouse_press_xy(
            arena,
            tree,
            root,
            host,
            UiScale::uniform(ui_scale),
            x,
            y,
            now_secs,
        )
    }

    /// 分轴定标版 [`Self::handle_mouse_press`]。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_press_xy(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        x: f32,
        y: f32,
        now_secs: f64,
    ) -> Option<Vec<OptionsWidgetEffect>> {
        self.handle_mouse_press_impl(arena, tree, root, host, ui_scale, x, y, now_secs, false)
    }

    /// 窗口和无头路由提供成对边沿，分辨率标题在抬起时激活。
    #[allow(clippy::too_many_arguments)]
    pub(super) fn route_mouse_press_xy(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        x: f32,
        y: f32,
        now_secs: f64,
    ) -> Option<Vec<OptionsWidgetEffect>> {
        self.handle_mouse_press_impl(arena, tree, root, host, ui_scale, x, y, now_secs, true)
    }

    #[allow(clippy::too_many_arguments)]
    fn handle_mouse_press_impl(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        x: f32,
        y: f32,
        now_secs: f64,
        defer_resolution_title: bool,
    ) -> Option<Vec<OptionsWidgetEffect>> {
        self.resolution_release = None;
        // 1. 若确认弹窗打开：模态拦截（外部按键由 confirm_click 处理）。
        if self.confirm.open {
            return Some(Vec::new());
        }
        // 2. 若有展开的下拉菜单：优先处理菜单项点击或菜单外关闭。
        if let Some(pfid) = self.open_popup {
            if defer_resolution_title
                && self
                    .popups
                    .get(&pfid)
                    .is_some_and(|p| p.0 == "ResolutionMenu")
            {
                self.consume_resolution_release();
            }
            if let Some((menu_px, item_px)) = self.last_open_popup_rect.clone() {
                if point_in_rect(menu_px, x, y) {
                    if let Some(idx) = item_px.iter().position(|r| point_in_rect(*r, x, y)) {
                        return Some(self.apply_popup_pick(pfid, idx, now_secs));
                    }
                    return Some(vec![OptionsWidgetEffect::VisualOnly]);
                }
            }
            if let Some((_, _, _, pm)) = self.popups.get_mut(&pfid) {
                pm.close_menu();
            }
            self.open_popup = None;
            self.last_open_popup_rect = None;
            return Some(vec![OptionsWidgetEffect::VisualOnly]);
        }

        let overlay = self.build_render_overlay_xy(arena, tree, root, host, ui_scale);
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &overlay);
        let rect_map: HashMap<FrameId, [f32; 4]> = rects.iter().copied().collect();

        // 3. 命中 Slider（轨道或 Thumb）→ 立即按 FUN_6f0ab440 算值并进入拖拽态。
        for (&sfid, (sname, pref_id, case, sl)) in &mut self.sliders {
            let Some(&sr) = rect_map.get(&sfid) else {
                continue;
            };
            if !point_in_rect(sr, x, y) {
                continue;
            }
            let thumb_len_ui = tree
                .nodes()
                .iter()
                .find(|n| n.name.as_deref() == Some(sname.as_str()))
                .and_then(|n| slider_thumb_frame_name(n))
                .and_then(|tn| tree.nodes().iter().find(|n| n.name.as_deref() == Some(tn)))
                .and_then(|tn| {
                    if sl.layout == SliderLayout::Horizontal {
                        tn.layout.width.map(|v| v as f32)
                    } else {
                        tn.layout.height.map(|v| v as f32)
                    }
                })
                .unwrap_or(0.016);
            let ev = update_slider_from_px(sl, sr, thumb_len_ui, ui_scale, x, y);
            self.dragging_slider = Some(sfid);
            // 焦点舞步对合（MENU-FOCUS2-W；E-0244④ 槽14 基座门＋E-0325 增补六事实㉓）：
            // CSlider ctor 拇指＋滑条自身各 `push 0x80`（站 `0x6f0aaf41/0x6f0aaf86`＝
            // 域B bit7 置位站普查三类之一）⇒ 槽14 基座门（`0x6f0bec20`）→焦点舞步
            // `FUN_6f09cca0`→槽43 试接 `0x6f0beed0` 域B bit7 阻断→改派路＝环走查
            // 查得帧→`FUN_6f09cca0(查得,1,…)` 移交／查不得→ret 0 自拒＝零焦点写
            // （E-0325 增补九事实㉞＝查得帧＝焦点环链上从起点沿链步进的第一个
            // `(+0xb0)&3==0` 帧〔Tab 序号环序〕，非串边即时解析；屏 3 串环全按钮
            // ＝查得支落点域为按钮＝产品无按钮焦点面⇒可见面等价于编辑框失焦，
            // 查不得支＝编辑框保持——两支之界＝TABFOCUSNODE 环成员资格与逐帧
            // 低位态〔增补九沿留2/4 运行期展布沿留，MENU-FOCUS4-W R181 登记〕）
            // →旧焦点（编辑框）槽44 失焦＝`FUN_6f0b0260(0)` 光标隐。产品窄承载
            // ＝编辑框失焦（按查得支对合承载）。
            blur_focused_editbox(&mut self.editboxes, &mut self.focused_editbox);
            return Some(vec![OptionsWidgetEffect::PrefEdited {
                pref_id: *pref_id,
                value: ev.value.round() as i32,
                case: *case,
            }]);
        }

        // 4. 命中 CheckBox → 按 CCheckBox::slot59 翻转并通知。
        for (&cfid, (_, pref_id, case, cb)) in &mut self.checkboxes {
            let Some(&cr) = rect_map.get(&cfid) else {
                continue;
            };
            if point_in_rect(cr, x, y) {
                // 焦点舞步对合（MENU-FOCUS2-W）：CGlueCheckBoxWar3 ctor 无域B bit7 站
                // （置位站普查恰三类＝CSlider 拇指+滑条／CScrollBar inc+dec／屏 11
                // ChatTextArea，E-0325 增补六事实㉓）∧域A bit0 全控件 ctor 缺省 1
                // （站 `0x6f0bde98`）⇒ 槽14 舞步→槽43 试接接受（域A|=2）→焦点移交
                // 复选框→旧焦点槽44 失焦。
                blur_focused_editbox(&mut self.editboxes, &mut self.focused_editbox);
                if let Some(ev) = cb.click_toggle() {
                    return Some(vec![OptionsWidgetEffect::PrefEdited {
                        pref_id: *pref_id,
                        value: i32::from(ev.checked),
                        case: *case,
                    }]);
                }
                return Some(Vec::new());
            }
        }

        // 5. 命中 PopupMenu → 展开 CMenu（E-0315 事实④ slot3 接标题按钮
        // 0x40090064→`OpenMenu 0x6f0b4020`＝写 `min_width(+0x20c)` 并 Show；
        // 命中域＝CPopupMenu 控件矩形——可见蓝底 Backdrop 是装饰帧非控件）。
        for (&pfid, (pname, _, _, pm)) in &mut self.popups {
            let Some(&pr) = rect_map.get(&pfid) else {
                continue;
            };
            if point_in_rect(pr, x, y) {
                // 焦点舞步对合（MENU-FOCUS2-W）：CPopupMenu ctor 无域B bit7 站（普查恰
                // 三类外，E-0325 增补六事实㉓）⇒ 槽14 舞步→槽43 试接接受→焦点移交
                // 下拉控件→旧焦点槽44 失焦。
                blur_focused_editbox(&mut self.editboxes, &mut self.focused_editbox);
                if defer_resolution_title && pname == "ResolutionMenu" {
                    self.resolution_release = Some(ResolutionRelease::Title(pfid));
                    return Some(Vec::new());
                }
                let w_ui = (pr[2] - pr[0]) / ui_scale.x;
                let (items, enabled) = (pm.items.len(), pm.enabled);
                pm.open_menu(w_ui);
                println!(
                    "OPTIONS-POPUP-HIT tab={:?} name={pname} frame={} at=({x},{y}) rect={pr:?} enabled={enabled} items={items} open={}",
                    self.active_tab, pfid.0, pm.open
                );
                if pm.open {
                    self.open_popup = Some(pfid);
                }
                return Some(vec![OptionsWidgetEffect::VisualOnly]);
            }
        }

        // 6. 命中 EditBox → 获焦。
        for (&efid, (_, _, eb)) in &mut self.editboxes {
            let Some(&er) = rect_map.get(&efid) else {
                continue;
            };
            if point_in_rect(er, x, y) {
                // 命中按下＝槽 14 `FUN_6f0afa70` → `FUN_6f0b0260(编辑框, 1)`（光标立显、闪烁相位归零）。
                eb.set_focused(true);
                eb.move_end();
                self.focused_editbox = Some(efid);
                return Some(vec![OptionsWidgetEffect::VisualOnly]);
            }
        }
        // 焦点舞步形（MENU-FOCUS2-W；E-0244④）：非命中（空白处）零焦点写——屏根按下
        // ＝CSimpleFrame 槽14 `0x6f0b9b50` rect 自测（无子命中无舞步）／CScreenFrame
        // thunk 族尾跳 fire 重派发（E-0244④），均不变焦点；R169「屏 3 空白处点击焦点
        // 面」粗模型 `blur_editbox()` 撤销（R174 沿留项清账）。命中注册按钮/列表行的
        // 焦点移交由 `consume_click` 注册控件命中支承载（相位近似，`mouse.rs`）。
        None
    }

    /// 焦点编辑框失焦（`FUN_6f0b0260(编辑框, 0)`：光标帧隐、闪烁使能清零）。
    fn blur_editbox(&mut self) {
        blur_focused_editbox(&mut self.editboxes, &mut self.focused_editbox);
    }

    /// `consume_click` 注册控件命中支承载（MENU-FOCUS2-W）：屏 3 widget 层未命中落回
    /// 常规按钮链后，命中注册控件（按钮 ctor 无域B bit7 站＝E-0169④ ctor 站普查／
    /// E-0325 增补六事实㉓）⇒ 槽14 舞步焦点移交该控件→旧焦点槽44 失焦。相位近似＝
    /// 槽14 按下舞步以 click 配对承载（单响等价；drag-out 按下坐标同判，`mouse.rs`）。
    pub(super) fn blur_editbox_for_control_click(&mut self) {
        blur_focused_editbox(&mut self.editboxes, &mut self.focused_editbox);
    }

    /// 鼠标移动（拖拽滑条实时改值、展开菜单项悬停高亮）。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_move(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
        x: f32,
        y: f32,
    ) -> Option<Vec<OptionsWidgetEffect>> {
        self.handle_mouse_move_xy(arena, tree, root, host, UiScale::uniform(ui_scale), x, y)
    }

    /// 分轴定标版 [`Self::handle_mouse_move`]。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_move_xy(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        x: f32,
        y: f32,
    ) -> Option<Vec<OptionsWidgetEffect>> {
        if let Some(sfid) = self.dragging_slider {
            let overlay = self.build_render_overlay_xy(arena, tree, root, host, ui_scale);
            let rects =
                layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &overlay);
            if let Some(&(_, sr)) = rects.iter().find(|(id, _)| *id == sfid) {
                if let Some((sname, pref_id, case, sl)) = self.sliders.get_mut(&sfid) {
                    let thumb_len_ui = tree
                        .nodes()
                        .iter()
                        .find(|n| n.name.as_deref() == Some(sname.as_str()))
                        .and_then(|n| slider_thumb_frame_name(n))
                        .and_then(|tn| tree.nodes().iter().find(|n| n.name.as_deref() == Some(tn)))
                        .and_then(|tn| {
                            if sl.layout == SliderLayout::Horizontal {
                                tn.layout.width.map(|v| v as f32)
                            } else {
                                tn.layout.height.map(|v| v as f32)
                            }
                        })
                        .unwrap_or(0.016);
                    let prev = sl.value;
                    let ev = update_slider_from_px(sl, sr, thumb_len_ui, ui_scale, x, y);
                    if ev.value.to_bits() != prev.to_bits() {
                        return Some(vec![OptionsWidgetEffect::PrefEdited {
                            pref_id: *pref_id,
                            value: ev.value.round() as i32,
                            case: *case,
                        }]);
                    }
                }
            }
            return Some(Vec::new());
        }
        if let Some(pfid) = self.open_popup {
            if let Some((_, item_px)) = &self.last_open_popup_rect {
                let next_hover = item_px.iter().position(|r| point_in_rect(*r, x, y));
                if let Some((_, _, _, pm)) = self.popups.get_mut(&pfid) {
                    if pm.hover_index != next_hover {
                        pm.hover_index = next_hover;
                        return Some(vec![OptionsWidgetEffect::VisualOnly]);
                    }
                }
            }
        }
        None
    }

    /// 鼠标抬起结束滑条拖拽。
    pub fn handle_mouse_release(&mut self) -> bool {
        self.dragging_slider.take().is_some()
    }

    /// 已处理项目或确认框按下，抬起归同一控件。
    pub(super) fn consume_resolution_release(&mut self) {
        self.resolution_release = Some(ResolutionRelease::Consumed);
    }

    /// E-0315④：标题按钮完成一次同框点击后发 0x40090064。
    #[allow(clippy::too_many_arguments)]
    pub(super) fn handle_resolution_release(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        x: f32,
        y: f32,
    ) -> Option<Vec<OptionsWidgetEffect>> {
        let ResolutionRelease::Title(frame) = self.resolution_release.take()? else {
            return Some(Vec::new());
        };
        if self.active_tab != Some(1) {
            return Some(Vec::new());
        }
        let overlay = self.build_render_overlay_xy(arena, tree, root, host, ui_scale);
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &overlay);
        let Some((_, rect)) = rects
            .into_iter()
            .find(|&(id, r)| id == frame && point_in_rect(r, x, y))
        else {
            return Some(Vec::new());
        };
        let (_, _, _, popup) = self.popups.get_mut(&frame)?;
        popup.open_menu((rect[2] - rect[0]) / ui_scale.x);
        println!(
            "OPTIONS-RESOLUTION-HIT tab={:?} frame={} at=({x},{y}) rect={rect:?} enabled={} items={} open={}",
            self.active_tab, frame.0, popup.enabled, popup.items.len(), popup.open
        );
        if popup.open {
            self.open_popup = Some(frame);
        }
        Some(vec![OptionsWidgetEffect::VisualOnly])
    }

    /// 聚焦中 `EditBox` 字符输入（`slot20` `0x6f0af3b0`）。
    pub fn handle_char_input(&mut self, ch: char) -> Option<Vec<OptionsWidgetEffect>> {
        let efid = self.focused_editbox?;
        let (name, pref_id, eb) = self.editboxes.get_mut(&efid)?;
        // `GamePortEditBox` 仅接受数字字符（端口 0..65535）。
        if name == "GamePortEditBox" && !ch.is_ascii_digit() {
            return Some(Vec::new());
        }
        if !eb.insert_char(ch) {
            return Some(Vec::new());
        }
        let val = eb.text.parse::<i32>().unwrap_or(0);
        Some(vec![OptionsWidgetEffect::PrefEdited {
            pref_id: *pref_id,
            value: val,
            case: None,
        }])
    }

    /// 聚焦中 `EditBox` 特殊键（Backspace / Delete / Left / Right / Home / End / ESC）。
    pub fn handle_edit_key(&mut self, engine_key: u32) -> Option<Vec<OptionsWidgetEffect>> {
        let efid = self.focused_editbox?;
        if engine_key == 0x200 {
            // ESC（`0x200`）失焦：槽 21 → `FUN_6f0aecb0`＋槽 66 → `FUN_6f0b0260(编辑框, 0)`。
            self.blur_editbox();
            return Some(vec![OptionsWidgetEffect::VisualOnly]);
        }
        let (_, pref_id, eb) = self.editboxes.get_mut(&efid)?;
        match engine_key {
            0x202 => {
                if eb.backspace() {
                    let val = eb.text.parse::<i32>().unwrap_or(0);
                    Some(vec![OptionsWidgetEffect::PrefEdited {
                        pref_id: *pref_id,
                        value: val,
                        case: None,
                    }])
                } else {
                    Some(Vec::new())
                }
            }
            0x209 => {
                if eb.delete() {
                    let val = eb.text.parse::<i32>().unwrap_or(0);
                    Some(vec![OptionsWidgetEffect::PrefEdited {
                        pref_id: *pref_id,
                        value: val,
                        case: None,
                    }])
                } else {
                    Some(Vec::new())
                }
            }
            0x204 => {
                eb.move_left();
                Some(vec![OptionsWidgetEffect::VisualOnly])
            }
            0x206 => {
                eb.move_right();
                Some(vec![OptionsWidgetEffect::VisualOnly])
            }
            0x20a => {
                eb.move_home();
                Some(vec![OptionsWidgetEffect::VisualOnly])
            }
            0x20b => {
                eb.move_end();
                Some(vec![OptionsWidgetEffect::VisualOnly])
            }
            _ => None,
        }
    }

    /// 选定展开菜单中的某一项（公共逻辑：供鼠标点击与测试直调复用）。
    pub fn apply_popup_pick(
        &mut self,
        pfid: FrameId,
        idx: usize,
        now_secs: f64,
    ) -> Vec<OptionsWidgetEffect> {
        self.open_popup = None;
        self.last_open_popup_rect = None;
        let Some((name, pref_id, case, pm)) = self.popups.get_mut(&pfid) else {
            return Vec::new();
        };
        let Some(ev) = pm.pick_item(idx) else {
            return vec![OptionsWidgetEffect::VisualOnly];
        };
        let name = name.clone();
        let pref_id = *pref_id;
        let case = *case;
        if name == "ResolutionMenu" {
            let prev = self.committed_mode;
            self.confirm.open(prev, ev.index, now_secs);
            return vec![OptionsWidgetEffect::ResolutionConfirmOpened {
                previous_mode: prev,
                pending_mode: ev.index,
            }];
        }
        let mut effects = Vec::new();
        if let Some(pid) = pref_id {
            effects.push(OptionsWidgetEffect::PrefEdited {
                pref_id: pid,
                value: ev.index as i32,
                case,
            });
        }
        if name == "TextureQualityMenu" {
            if let Some((mip, depth)) = texquality_derive(ev.index as i32) {
                effects.push(OptionsWidgetEffect::TextureQualityDerived {
                    sel: ev.index as i32,
                    miplevel: mip,
                    texcolordepth: depth,
                });
            }
        }
        effects
    }

    /// 确认弹窗推进墙钟（每 1.0s 扣 1，归零回滚 `ResolutionMenu`）。
    pub fn pump_confirm(&mut self, now_secs: f64) -> Option<OptionsWidgetEffect> {
        let out = self.confirm.pump(now_secs)?;
        if let ConfirmOutcome::Reverted { restored_mode } = out {
            self.restore_resolution_selection(restored_mode);
        }
        Some(OptionsWidgetEffect::ConfirmResolved(out))
    }

    /// 确认弹窗点 OK（`case 0x17`）。
    pub fn confirm_resolution_ok(&mut self) -> Option<OptionsWidgetEffect> {
        let out = self.confirm.confirm()?;
        if let ConfirmOutcome::Confirmed { committed_mode } = out {
            self.committed_mode = committed_mode;
        }
        Some(OptionsWidgetEffect::ConfirmResolved(out))
    }

    /// 确认弹窗点 Cancel 或按 ESC（`case 0x18`）。
    pub fn confirm_resolution_cancel(&mut self) -> Option<OptionsWidgetEffect> {
        let out = self.confirm.cancel()?;
        if let ConfirmOutcome::Reverted { restored_mode } = out {
            self.restore_resolution_selection(restored_mode);
        }
        Some(OptionsWidgetEffect::ConfirmResolved(out))
    }

    fn restore_resolution_selection(&mut self, mode_idx: usize) {
        self.committed_mode = mode_idx;
        for (name, _, _, pm) in self.popups.values_mut() {
            if name == "ResolutionMenu" {
                pm.select_item(mode_idx);
            }
        }
    }

    /// `default_text_extent_ui` 对外直通，用于无 fontraster 测试验收。
    pub fn measure_text_node_ui(node: &Node) -> [Option<f32>; 2] {
        default_text_extent_ui(node, None)
    }

    /// 分辨率投影行五元组（E-0337 增补 R141 §⑤/契约 E2：OK 时 `FUN_6f29b260`
    /// 五连写值源＝投影数组取行 id0=w/id1=h/id2=bpp/id3=p0(adapter)/id4=refresh）。
    /// 产品投影＝恒等（装填序=全表同序，E1）⇒ 行=`display_modes[committed_mode]`；
    /// id3＝GDI 源行 `+0` 恒 0（E-0337 事实②：路径 0 行 +0=0 恒，adapter 记录域）。
    /// `None`＝显示表空（无行可写，结构化缺席不猜测）。
    pub fn resolution_ok_row(&self) -> Option<[i32; 5]> {
        let dm = self.display_modes.get(self.committed_mode)?;
        Some([
            dm.width as i32,
            dm.height as i32,
            dm.bpp as i32,
            0,
            dm.refresh as i32,
        ])
    }

    /// `ChatSupportMenu` 键面活读装填（E-0337 增补 R141 §③/契约 E6；装配侧
    /// misc_ui 生效链读数就绪后调用，先于偏好选择重同步）。产品承载＝原版
    /// fallback TXT 配置路径等价面；CMiscCustom 已装清单优先源＝写者未钉沿留
    /// （R141 残余②），不在本面。
    pub fn refill_chat_support_menu(&mut self, misc: &MiscUiConfig) {
        let items = chat_support_menu_items(misc);
        for (name, _, _, pm) in self.popups.values_mut() {
            if name == "ChatSupportMenu" && pm.items.is_empty() {
                for item in items.clone() {
                    pm.add_item(item);
                }
            }
        }
    }
}

/// 下拉框标题按钮的 TEXT 子帧句柄（`PopupTitleFrame` 名→下拉框子帧→其 `TEXT` 子帧；
/// 对位原版 `CTextButtonFrame+0x1e4` 取字帧 `FUN_6f0b2470`）。
fn popup_title_text_frame(
    arena: &FrameArena,
    tree: &FrameTree,
    pfid: FrameId,
    popup_name: &str,
) -> Option<FrameId> {
    let tname = popup_title_frame_name(
        tree.nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some(popup_name))?,
    )?;
    let button = arena
        .children(pfid)
        .into_iter()
        .find(|c| arena.body(*c).fdf_name.as_deref() == Some(tname))?;
    arena
        .children(button)
        .into_iter()
        .find(|c| arena.body(*c).fdf_kind.as_deref() == Some("TEXT"))
}

fn val_f32(v: &Value) -> Option<f32> {
    match v {
        Value::Num(s) => s.parse::<f32>().ok(),
        _ => None,
    }
}

/// `ChatSupportMenu` 装填纯核（`FUN_6f299430` 形，E-0337 增补 R141 §③/契约 E6）：
/// 计数＝`[ChatFonts] ChatFontCount`（`FUN_6f02a380` 配置路径），逐 `i∈0..count`
/// 查 `ChatFontDisplayName<i>`（`FUN_6f2a1fb0` 键名拼装→取值）；查得尾插、查无
/// 跳过——缺省语料（计数在档、逐键全无）＝空表（原版缺省静态面）。键序按
/// 索引升序（misc_ui 解析侧已排序）。
pub fn chat_support_menu_items(misc: &MiscUiConfig) -> Vec<String> {
    (0..misc.chat_font_count)
        .filter_map(|i| {
            misc.chat_font_display_names
                .iter()
                .find(|(k, _)| *k == i)
                .map(|(_, v)| v.clone())
        })
        .collect()
}

/// 焦点编辑框失焦（`FUN_6f0b0260(编辑框, 0)`：光标帧隐、闪烁使能清零）。字段级入参——
/// 调用点多持 `self.sliders`／`self.checkboxes`／`self.popups` 的可变借用，整 `self` 借用冲突。
fn blur_focused_editbox(
    editboxes: &mut HashMap<FrameId, (String, u32, EditBoxState)>,
    focused: &mut Option<FrameId>,
) {
    if let Some(prev) = focused.take() {
        if let Some((_, _, eb)) = editboxes.get_mut(&prev) {
            eb.set_focused(false);
        }
    }
}

fn point_in_rect(r: [f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3]
}

fn update_slider_from_px(
    sl: &mut SliderState,
    sr: [f32; 4],
    thumb_len_ui: f32,
    ui_scale: UiScale,
    px_x: f32,
    px_y: f32,
) -> crate::glue::widgets::SliderChangeEvent {
    if sl.layout == SliderLayout::Horizontal {
        let slider_len = (sr[2] - sr[0]) / ui_scale.x;
        let coord = (px_x - sr[0]) / ui_scale.x;
        sl.set_value_from_coord(coord, 0.0, slider_len, thumb_len_ui)
    } else {
        let slider_len = (sr[3] - sr[1]) / ui_scale.y;
        // 像素 y 向下，布局 y 向上：底沿在 sr[3]
        let coord = (sr[3] - px_y) / ui_scale.y;
        sl.set_value_from_coord(coord, 0.0, slider_len, thumb_len_ui)
    }
}
