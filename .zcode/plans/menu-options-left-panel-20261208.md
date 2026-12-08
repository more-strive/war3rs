# OPTIONS-LEFT-PANEL-W：选项页左侧面板/背景框同步与重进复位修复（纯消费写码窗，2026-12-08）

## 1. 目标

用户回执（附 `dist/menu-preview/menu_preview.exe` 截图）：**「菜单的选项进去，左侧的背景框没有显示出来」**（截图可见：右侧为 `游戏性(G)` / `图像(V)` / `声音(S)` / `确定(O)` / `取消(A)`；左侧直接画出了 `GameplayPanel` 的全部表单控件——“游戏性设置”、滑条、复选框、“游戏端口 6112”、“聊天支持 默认的”——但控件背后没有任何石质背景框）。

按原版 `Game.dll`（`e04d1716…`）与 `TopLeftPanel-Expansion.mdx` 已闭合证据，修复三处纯消费缺陷，使左侧子面板 UI 显隐、`OKButton` 初始禁用态与 TopLeft 角层 3D 背景框严格同步，并修复离开选项页二次重进时状态残留导致的底板锁死：

1. **入场三子面板全隐（与角层 `Options Stand` 同步）**：`OptionsWidgetsState::active_tab` 改为 `Option<u8>`（装配期初始化为 `None` 并调用 `sync_active_tab(arena, None)` 对 `GameplayPanel`/`VideoPanel`/`SoundPanel` 全部置隐藏位 `flags_c |= 1`，对齐 `COptionsMenu::slot55 FUN_6f2902c0` 对 `+0x1fc/+0x234/+0x26c` 三次 `vt+0xd0`）；`MenuRuntime::pump_batch` 撤除 `.unwrap_or(0)` 强制兜底，改为按 `self.rt.tab_seq.selected_tab.filter(|&t| t < 3)` 精确同步——入场未选 tab 时三面板全隐且 `GamePortEditBox` 文本/光标不发射、不命中；点击 `游戏性(G)`/`图像(V)`/`声音(S)`（`case 0/1/2`）后，`selected_tab` 变为 `Some(0/1/2)`，对应子面板与 TopLeft 背景框（`Options Morph`→`Options Stand Alternate`，`G[26..31]` 随骨骼 `Plane91` 沿 y 降落 `-0.598`）同步显现。
2. **离开选项页再重进时状态复位**：`MenuRuntime::enter_options_controls` 每次切入屏 3 均调用 `self.rt.tab_seq.unload()`（清 `selected_tab`/`current`/`pending` 为 `None`，对齐 `SetScreen FUN_6f2e6520` 重建 `COptionsMenu` 执行 ctor `[+0x16c]=3`）、`ow.sync_from_prefs(&mut self.rt.prefs)` 与 `ow.sync_active_tab(&mut self.rt.mgr.arena, None)`；彻底消除二次进选项时 `selected_tab` 残留旧值导致 `CornerSeqOrchestrator` 回到 `Options Stand` 且再点同 tab 被 `NoOpSameTab` 吞掉、底板永不弹出的缺陷。
3. **`OKButton` 初始禁用门（`COptionsMenu::slot55` `vt+0x10c(0)` → `slot3 case 0/1/2` `vt+0x10c(1)`）**：屏 3 且 `rt.tab_seq.selected_tab.is_none()` 时，`OKButton` 纳入渲染 `disabled_frames`（禁用背板＋文字灰化）与鼠标 `registered_candidates` 禁用门（不可点击）；点击任一 tab（`case 0/1/2`）后自动恢复可用。

## 2. 证据 ID 与资源 / REA 依赖

- **目标二进制锚**（静态核验，零 REA job）：
  - `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **已登记消费证据（全部在库，零新 REA job、零新 E-ID）**：
  - `E-0016`（`evidence/summaries/e0016-ctors.txt` L323–363：`COptionsMenu` ctor `FUN_6f288df0` 初始化 `in_ECX[0x5b]`=`[+0x16c]=3` 无选中 tab、`[+0x1e4]=0`、`[+0x1e8]=0`）
  - `E-0064` / `E-0120` / `E-0167`（`docs/evidence/e0167.md` 事实①②、`e0120.md` 事实③、`evidence/raw/out-20261110134412-e64a-overrides-nrdw.json`：`COptionsMenu::slot55 FUN_6f2902c0` 对 `+0x1fc GameplayPanel`/`+0x234 VideoPanel`/`+0x26c SoundPanel` 与 `+0x17c OptionsControlLayer` 全调 `vt+0xd0` 隐藏、对 `+0x29c OKButton` 调 `vt+0x10c(0)` 禁用；`slot3 0x6f296850` 全指令复核——`case 0x15` 仅 `vt+0xd4` 显示 `OptionsControlLayer`、`case 0x14` 仅置离场旗标、`case 0/1/2` 前缀 `OKButton->vt+0x10c(1)` 并调用 `FUN_6f29cb60(0/1/2)`；`FUN_6f29cb60` 全镜像 E8/E9/指针仅 3 站即三 tab 按钮；`FUN_6f099610` 子可见传播仅改 bit1 不清子帧自身隐藏 bit0）
  - `E-0289`（`docs/evidence/e0289.md` 事实③⑤：`slot55` 控件初始化与偏好装载）
  - `E-0306`（`docs/evidence/e0306.md` 增补二事实㉓、`evidence/summaries/e0306c-screens-seq-emu.txt`：`slot30 0x6f297b70→FUN_6f29b650` 入场层 4 `{23,0} Options Birth → {23,2} Options Stand`；点 tab 走 `FUN_6f28c790(1)` 层 1 TopLeft `{23,3} Options Morph → {23,2,4} Options Stand Alternate`；真语料 `War3x.mpq!UI\Glues\SpriteLayers\Expansion\TopLeftPanel-Expansion.mdx` 左侧选项石板 `G[26..31]`〔骨骼 `Plane91`〕在 `seq[56..58]` `KGAO=0.0`，在 `seq[59..60]` 静态 alpha=`1.0` 且 `Plane91` KGTR 沿 y 降落 `-0.598` 到 `y=[0.086, 0.526]`）
  - `E-0315`（`docs/evidence/e0315.md` 事实①、消费注记一二三：三子面板为纯显隐分组容器）
  - `E-0008` / `E-0064`（`CGlueMgr::SetScreen FUN_6f2e6520` 每次切屏销毁旧屏并新建 `COptionsMenu`）
- **纪律声明**：纯消费写码窗——零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉模型/OCR/截图推断、不建 Git worktree。

## 3. 实现范围

- `crates/war3/src/menuflow/options_widgets.rs`：
  - `OptionsWidgetsState.active_tab: Option<u8>`（装配初值 `None`）；
  - 新增 `pub fn sync_active_tab(&mut self, arena: &mut FrameArena, tab: Option<u8>)`（`None` 时隐藏全部三子面板并失焦编辑框；`Some(t)` 时仅显对应面板，离开 tab 0 时自动失焦编辑框）；保留既有 `pub fn sync_panel_visibility(&mut self, arena: &mut FrameArena, tab: u8)` 委托 `sync_active_tab(arena, Some(tab))` 维持既有测试兼容；
  - `assemble()` 末尾调用 `this.sync_active_tab(arena, None)`；
  - `editbox_text_overlay()` 面板可见门改判 `self.active_tab != Some(tab)`。
- `crates/war3/src/menuflow/runtime.rs`：
  - `enter_options_controls()` 补 `self.rt.tab_seq.unload()`、`ow.sync_from_prefs(&mut self.rt.prefs)` 与 `ow.sync_active_tab(&mut self.rt.mgr.arena, None)`；
  - `pump_batch()` 屏 3 同步改用 `let tab = self.rt.tab_seq.selected_tab.filter(|&t| t < 3);` 并调用 `ow.sync_active_tab(&mut self.rt.mgr.arena, tab)`；
  - `walk_and_load_with_widgets()` 增加 `options_ok_disabled: bool`（屏 3 且 `tab_seq.selected_tab.is_none()` 时将 `OKButton` 加入 `disabled_frames`）。
- `crates/war3/src/menuflow/mouse.rs`：
  - `registered_candidates()` 屏 3 且 `m.rt.tab_seq.selected_tab.is_none()` 时将 `OKButton` 置 `enabled = false`（与渲染禁用面同源）。
- `crates/war3/src/menuflow.rs`（库内测试更新与新增）：
  - `options_edit_ok_persist_and_reenter_readback` 与 `options_edit_cancel_discards_and_zero_store` 在点 `OKButton` 前先点 `SoundButton`（原版 `0x1a`/`0x1b` 属 Sound 子页控件且 `OKButton` 须先点 tab 启用）；
  - 新增回归测试验证：① 入场屏 3 三子面板全隐 + `OKButton` 禁用 + 左侧无控件/无编辑框文本；② 点击 `GameplayButton` 后 `GameplayPanel` 显现 + `OKButton` 启用 + `CornerSeqOrchestrator` 切到 `Options Morph (59)` → `Options Stand Alternate (60)`；③ 离开选项页再重进时 `tab_seq.selected_tab` 复位 `None`、三子面板复隐、`OKButton` 复禁，再次点击 `GameplayButton` 可正常触发 `Options Morph (59)` 不再被 `NoOpSameTab` 吞掉。
- `crates/war3/tests/font_cellplace_e0150.rs`：
  - `options_control_layout_and_text_emission_agree` 显式调用 `ow.sync_panel_visibility(&mut arena, 0)` 展开 GameplayPanel 后再测量其子控件矩形（此前依赖 `assemble()` 违规抢先展开 tab 0 的缺陷）。
- `crates/war3/tests/menu_options_widgets_e0315.rs`：
  - 增补入场全隐断言（`OptionsWidgetsState::assemble` 构造后 `active_tab == None`、三子面板全带隐藏位、左侧无 `GamePortEditBox` 文本叠层）。
- 账目与文档：`docs/evidence/e0315.md` 消费注记、共享档 `docs/EVIDENCE.md` / `docs/TRACKS.md` / `.zcode/plans/menu-parity-ledger.md` 走最新 `HEAD` `PATH=BLOBFILE` 提交。

## 4. 未决项（沿留，不越界不猜测）

1. `COptionsMenu` 点击 tab 后的 1.0 s 动画定时延迟（`FUN_6f28c790(1)` 布防 `CEventTimer tag 0x11`，到期后 `case 0x11` 才 `vt+0xd4` 显示子面板＋淡入 `FUN_6f3222b0`，以及切换 tab 时先淡出旧面板 `0xf`→收起角层 `0x12`→再降落展开 `0x11` 的三段墙钟泵）仍沿留为当前「点击 tab 即同步显子面板＋触发角层展开」承载，归后续定时器动画耦合刀；本刀解决核心缺陷「入场无底板却悬空画控件」「重进底板锁死」「入场 `OKButton` 未禁用」。
2. `OptionsControlLayer` 入场 `Options Birth`（1.0 s）期间先隐藏、完播回调 `case 0x15` 才显示淡入的入场淡入时序沿留，不随本刀扩面。

## 5. 验证结果

验证环境：干净 `HEAD` 快照隔离树 `.local/opt-backdrop-fix-20261208/tree`（`git archive c6cd8dfa`＋`testdata`/`evidence` NTFS Junction）＋独立 `CARGO_TARGET_DIR=.local/opt-backdrop-fix-20261208/target`（`CARGO_NET_OFFLINE=true`），避免与主目录在途并行窗交叉污染：

- `cargo check -p war3 --lib --bins`：EXIT=0（零新增告警）
- `cargo check -p war3 --features "render fontraster win32" --bin menu_preview`：EXIT=0（零新增告警）
- 定向套件 9 组 **137/137 全绿**（EXIT=0）：
  - `cargo test -p war3 --lib menuflow::`：**79/79**（含新回归测试 `options_entry_hides_left_panels_disables_ok_and_reentry_resets_tab_seq`，及 `options_ok_saves_write_set_to_store`／`options_edit_ok_persist_and_reenter_readback`／`options_edit_cancel_discards_and_zero_store`）
  - `cargo test -p war3 --test menu_options_widgets_e0315`：**6/6**（含 `t1` 入场全隐断言）
  - `cargo test -p war3 --test menu_text_emission_e0315`：**2/2**
  - `cargo test -p war3 --test menu_editbox_caret_e0315`：**8/8**
  - `cargo test -p war3 --test menu_all_screens_seq_e0306`：**5/5**
  - `cargo test -p war3 --test game_client_menu_mouse`：**9/9**
  - `cargo test -p war3 --test menu_text_e0334`：**13/13**
  - `cargo test -p war3 --features "render fontraster" --test font_cellplace_e0150`：**7/7**
  - `cargo test -p war3 --features "render fontraster" --test menu_text_emission_e0315`：**8/8**
- 换基最新 `HEAD`（`74b8fa75`，含 R132 `LAN-CHATROOM-W`）隔离树复验：`cargo check -p war3 --lib --bins` 与 `--features "render fontraster win32" --bin menu_preview` 均 EXIT=0；`--lib menuflow::` **79/79**、`menu_options_widgets_e0315` **6/6**、`game_client_menu_mouse` **9/9**、索引格式门 `evidence_index_format`（对本刀 `BLOBFILE` 产物）**5/5 EXIT=0**
- **全量未跑（多窗口令 2026-12-05）**。
