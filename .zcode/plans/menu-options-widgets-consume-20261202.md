# M15 菜单纯消费写码窗任务记录：选项页布局与通用表单控件全闭环（E-0315 C1–C5，2026-12-02）

- **目标**：纯消费 E-0315 契约 C1–C5（及既有 E-0289/E-0167/E-0272/E-0222/E-0244），完成第一站「选项页（`OptionsMenu`）全闭环」并立起可供所有子页面复用的通用表单控件基建（自适应 `TEXT` 布局 + `CCheckBox` + `CSlider` + `CPopupMenu`/`CMenu` + `CEditBox` + `COptionsConfirmDialog`）。
- **消费证据 ID**：**E-0315**（`docs/evidence/e0315.md` 契约 C1–C5；探针 `probe_e0315_options_widgets_emu.py` 64/64 PASS）；联用既有 E-0289（Options 控件对表与初值装载）、E-0167/E-0272（Options 三面板切换序与 ConfirmDialog 类面）、E-0222（`SlotQuadEval`）、E-0244（鼠标命中链）。零新 REA job、零启动 War3.exe。
- **开工基线**：`HEAD = 42942299`（E-0315 纯取证提交），`sentinel` clean；不触碰他窗在途文件。

## 证据契约与验收输入／预期（先于行为码落笔）

- **T1（C1 自适应文本宽高与 Options 三面板真矩形解算）**：
  - 合成测试：`SlotQuadEval` 经 `text_extent_or_fallback` 验证显式宽高优先、`< 2.3841858e-7f` 走测量值、空串与 `0.0f` 兜底 `1e-7f`（`0x33d6bf95`）。
  - 真语料测试：加载 `War3Patch.mpq` 的 `UI\FrameDef\Glue\OptionsMenu.fdf`，分别显示 `GameplayPanel` / `VideoPanel` / `SoundPanel`，断言三面板下全部核心控件（`GameplayOptionsTitle`、`MouseScrollSlider`、`MouseScrollDisableCheckBox`、`GamePortEditBox`、`ChatSupportMenu`、`VideoOptionsTitle`、`GammaSlider`、`ResolutionMenu`、`TextureQualityMenu`、`SoundOptionsTitle`、`SoundCheckBox`、`SoundVolumeSlider`、`MusicCheckBox`、`MusicVolumeSlider`、`ProviderMenu`）均解出非空合法像素矩形（`w > 0 && h > 0`，位于 800×600 屏内）。
- **T2（C2 `CCheckBox` 渲染与切换）**：
  - 状态机 4 态（启用未选→点击→置 `0x20` 发 `0x400c0064` payload=1 显 `CheckBoxCheckHighlight`；再点击→清 `0x20` 发 payload=0 双隐藏；禁用已选→显 `CheckBoxDisabledCheckHighlight`；禁用未选→双隐藏）与 Unicorn 向量逐项一致；
  - `frameui` 渲染测试：勾选态发射高亮 quad，未勾选不发射。
- **T3（C3 `CSlider` Thumb 定位与鼠标反算步进量化）**：
  - 7 组来自 `probe_e0315_options_widgets_emu.py` 的真字节对拍向量（水平/垂直/越界钳制/步进 round-half-away-from-zero/连续未步进/负域）逐位（`to_bits()`）与原版 `FUN_6f0ab440` 和 `vt[69]` 一致，且事件载荷恒为 `0x40100064`；
  - `frameui` 布局测试：调整 `MouseScrollSlider` 值 0→50→100，Thumb 矩形左沿按 `(sliderW - thumbW) * t` 平移。
- **T4（C4 `CPopupMenu` + `CMenu` 布局与交互＋Options 下拉填充）**：
  - `CMenu::Layout` 3 组向量（top-down、min_width 下界胜出、bottom-up）逐位与 `FUN_6f0b3430` 一致；
  - `match_display_mode` 与 `FUN_6f29be20` 逐项一致；
  - Options 屏装配后 8 个静态下拉框拥有非空本地化条目（`TextureQualityMenu` 3 项、`ModelDetailMenu` 3 项等），`ResolutionMenu` 填装模式列表；点开→选第 2 项→标题更新、发 `0x40130064`、菜单收起。
- **T5（C5 `CEditBox` 内缩/编辑＋`COptionsConfirmDialog` 15s 倒计时闭环）**：
  - `CEditBox` `text_clip_offset` 与 `FUN_6f0ae8e0` 逐位一致，`GamePortEditBox` `max_chars=5` 拒绝第 6 字符，支持插入/Backspace/Delete/方向键/Home/End；
  - 分辨率切换触发 `OptionsConfirmDialog`：暗幕 `0xaa000000` 可见、倒计时初值 `15`、推进 `1.0s × 15` 归零自动触发回滚（case `0x18`）；点确认（case `0x17`）提交新模式并关闭暗幕弹窗。
- **T6（`menuflow` 端到端 Options 闭环）**：
  - 进 Options 屏 → 切三个 Tab 验证面板显隐切换 → 点复选框/拖滑条/改下拉框/编辑端口 → 点 OK 写回偏好；再次进入修改后点 Cancel 完整回滚全部控件值。

## 实现范围

1. `crates/war3/src/fdf/layout.rs`：新增 `TEXT_ZERO_EPS`、`TEXT_MIN_EXTENT`、`text_extent_or_fallback` 与 `SlotQuadEval` 常量导出。
2. `crates/war3/src/glue/widgets.rs`（＋`glue/mod.rs`）：通用表单控件核心状态机与公式（`CheckBoxState` / `SliderState` / `PopupMenuState` / `MenuState` / `EditBoxState` / `OptionsConfirmState` / `match_display_mode`）。
3. `crates/war3/src/render/frameui.rs`＋`crates/war3/src/render/frameui/widgets.rs`：`LayoutSolver` 接入 `TextSizeMeasurer` 与动态 Thumb 锚点覆写；`FrameWalker` 支持 CheckBox 勾选高亮叠加、PopupMenu 标题/展开 `CMenu` 置顶层、EditBox 文本内缩/光标、ConfirmDialog 暗幕与居中框。
4. `crates/war3/src/menuflow/options_widgets.rs`＋`menuflow/{mod,assemble,runtime,mouse,window}.rs`：Options 三面板显隐同步、表单控件初值装配与交互（点击/拖动/下拉/键入/15s 确认弹窗）、OK/Cancel 同步与回滚。
5. `crates/war3/tests/menu_options_widgets_e0315.rs`：验收套件 T1–T6（先红后绿）。

## 验证实测结果（2026-12-02）

- 新验收套件 `menu_options_widgets_e0315`：**6 passed / 0 failed / 0 ignored**（同时捕获并修复两处真实缺陷：① `fdf/apply.rs` 补入 `MenuItem` 免合并重复语句白名单；② `render/frameui.rs` 对 `builtin://`/`atlas://` 合成纹理跳过 `.blp` 后缀补全）
- 同域 11 套件（`menu_options_widgets_e0315`/`layout_e0143`/`frameui_e0216`/`frameui_slotquad_e0222`/`p0_pages_e0163_e0167_e0194`/`dialog_replay_e0272`/`menu_nav_e0270_e0271`/`menu_all_screens_seq_e0306`/`menu_timer_wallclock_e0270`/`game_client_menu`/`evidence_index_format`）：**79 passed / 0 failed / 0 ignored**
- lib 单元（`fdf::apply`/`fdf::layout`/`menuflow`/`glue::evtrt`）：**64 passed / 0 failed / 0 ignored**
- `--features war3/fontraster`（`frameui_e0216`/`game_client_menu`/`menu_options_widgets_e0315`）：**25 passed / 0 failed / 0 ignored**
- `cargo check --workspace --all-targets`（默认＋`war3/render war3/fontraster`）：EXIT=0
- `./war3rs.ps1 build`：**EXIT=0**（release 56.16s）
- 行尾核验：`menuflow/runtime.rs` 纯 CRLF（1845/0），`render/frameui.rs` 纯 LF（0/1092）
