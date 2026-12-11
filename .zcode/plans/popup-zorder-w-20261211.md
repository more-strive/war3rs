# 弹层 z 序修复刀（2026-12-11 用户报障「下拉菜单没有把下面的选项盖住」）

## 目标

选项屏（屏 3）展开分辨率等下拉菜单时，弹出菜单背板要**盖住**其下方被遮挡行的一切内容
（含标题文字），仅菜单项文字在背板之上——对齐原版置顶菜单层序。

## 证据 ID 与依赖

- E-0315 C4／事实④：`CMenu::Layout`（FUN_6f0b3430）锚几何＋「主帧树走查完毕后按序叠画
  展开中 CPopupMenu 的 CMenu 浮层」既有契约（walk.rs 文档原文）——本刀把该契约对文字
  发射段补齐实现。
- E-0334 事实④（CListBoxItem 项帧即文字帧／高亮 `+0x1f8` 通道）＋ E-0337 事实①
  （ResolutionMenu 装填环＋行高 `+0x1fc` 恒覆写 0.008/0.011）——项文字站/几何不改动，
  仅移动背板发射时点。
- E-0223②③④（九宫发射 `emit_backdrop` 单源）——背板面发射体原样外移，零语义变化。
- 零新 REA job、零 War3.exe 启动/attach。本机运行验证仅自产 menu_preview（离屏驱动）。

## 根因（用户截图＋本机复现 QUAD 序实证）

两段式承载（quad 走查先、字形发射后）下，popup 背板臂随走查段 `emit_overlays` 先发，
屏文字发射段（`emit_screen_text_quads_with_state_xy`，零弹层遮挡感知）其后追加 ⇒
被弹层盖住的下拉行标题文字（中/开/高…）穿透背板叠印在弹层项文字上。
QUAD 实证（before 最终帧）：弹层背板九宫片 #143–150、弹层矩形内穿透字形 #174；
穿透亮字块像素养数 before=5 → 修复后=0。

## 实现范围

1. `render/frameui/walk.rs`：popup 臂从 `emit_overlays` 摘出为 `FrameWalker::emit_open_popup`
   （体原样）；新增后置发射站 `emit_open_popup_overlay_after_text[_xy]`（fresh solver 仅作
   名查，几何用叠层携出 menu_px/item_px）。
2. `menuflow/runtime/walk.rs`：层序接序＝屏文字 → 光标/编辑框主文字 → **菜单背板** →
   菜单项文字；fontraster 门关与 font 缺席两门角补同站发射（等价旧臂无条件性）。
   `skin_cb`/`lookup` 提升到函数域。
3. `render/mod.rs`：两新站再导出。
4. `tests/menu_options_widgets_e0315.rs`：C 面测试随合同更新——walk 不再携带 popup 臂，
   测试改走查后接后置站续同一 DrawList。

## 验证结果

（定向口径，多窗令——全量未跑）
- `cargo check -p war3 --features render,fontraster,win32`：过（余警=他窗在途件既有
  unused import，非本刀面）。
- 定向套件＋同域回归全绿（0 failed）：`--lib resolution` 6 过；integration 八套
  menu_options_widgets_e0315 7／menu_popup_items_e0334 5／menu_resolution_popup_e0337b 5／
  menu_maplist_ui_e0317 5／menu_skirmish_deep_e0321 4／menu_lan_subscreen_e0331 19／
  menu_lan_e0325 8／menu_sp_pages_e0320 4。合计 63 过 0 挂。
- 自产 menu_preview 离屏对拍（drive_popup.py，win32 GDI 24 模式表）：修复前穿透亮字块 5 →
  修复后 0；弹层项文字 quad 在背板之后（#448+ vs 背板 #322–330）＝板上可见。
  首轮 after 捕捉帧项文字呈残条——两轮纹理表逐项一致、quad 参数全同、GPU 批严格保序，
  与背板 z 序无关（图集页边界既有抖动/捕捉面，见未决①）；按用户令不再追加重拍。

## 未决项（非本刀面，登记沿留）

1. 图集页边界抖动（既有）：final 帧项字形跨 run 在 page0/page1 间漂移（before=page1、
   after2=page0，同 cell 坐标）；页分配依赖屏面字形总量与 FPS 叠层时序，边界处 fragile。
   after2 一轮实拍项文字呈残条、疑采到稀疏单元——两轮纹理表逐项一致、quad 参数全同、
   GPU 批严格保序，与背板 z 序无关；重拍稳定后如仍复现，另立字形图集刀登记（字形发射
   站面归 E-0334/E-0224 消费域，不在本刀范围）。
2. `confirm_scrim`（确认弹窗全屏暗幕）仍在走查段发射＝主屏文字不随暗幕变暗——与弹层
   同类两段式层序面，用户未报障，登记沿留。
3. 同屏多弹层/弹层与确认弹窗同开的面未取证（本刀几何单弹层与既有鼠标面一致）。
