//! OptionsWidgetsState·装配/偏好同步/读值（`impl OptionsWidgetsState` 分文件承载，E-0315 C1–C5）。

use super::*;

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
}
