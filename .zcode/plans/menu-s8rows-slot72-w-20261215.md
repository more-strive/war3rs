# MENU-SCROLL-W 屏 8 行几何钉面＋ListScrollBar slot-72 改锚＋屏 5/6/10/13/14 行几何钉面延伸写码窗（菜单台账 R390）

- **目标**：消费 menu 台账 R379 沿留①②（2cb27da8 登记·循环窗标注「写码面让渡写码窗」；R381③/R382③ 同面照录让渡，R383–R389 八轮均未消费＝本窗开工对账确认零重复）＝
  - ①屏 8（LMJoin `GameListContainer` 行）行几何钉面＋`ListScrollBar` slot-72 改锚接线（沿 R378 修复刀 04da2e25 先例模式：`highlight_clip_x1_px` 字段＋walk.rs `emit_overlays` 门＋钉面三件套配方）；
  - ②屏 5/6/10/13/14（`SkirmishMapListState` 共享六屏的其余五屏）行几何钉面延伸（同配方；高亮裁剪范围门 `None`＝旧承载零变化——此五屏产品无滚动条承载〔见未决 1〕，裁剪等价性前提不成立）。
- **身份核**（动前 certutil 实跑）：`War3.exe` `487622df…5e0f2` ／ `Game.dll` `e04d1716…0c3a` 一致；开工 HEAD `6eb3e5c4`（R389 三重 join 订正窗，菜单线）；台账末节现读 R389＝本窗顺延取 **R390** 零撞号。
- **证据 ID 与资源依赖**（全部在库，零 REA job 零零桥零 War3.exe 零运行期探针 零视觉判读）：
  - E-0169 增补（S9ROWS-EV）闭未决④：`CListBoxWar3` ctor 值站（四向内缩 `0x3c570a3d`=0.013125f×4／行高 `0x3ca3d70a`=0.02f／行距 0）＋槽 72 `FUN_6f28df10` 行锚公式与滚动条写站（`SetHeight(h−+0x208−+0x200)`＋`SetPoint(2 TOPRIGHT→容器 TOPRIGHT, −+0x20c, −+0x200)`）；
  - E-0317③：`CMapList` 虚表继承 `CListBoxWar3` 槽 70/71/72/83/84（槽 72 布局体继承未覆写，覆写仅槽 74 行工厂/槽 3 事件）＝屏 5/6/9/10/13/14 六屏列表共享 slot-72 布局；E-0316①（MapListBox＝CListBoxWar3 系子类）；E-0320②③（CMapList 共享骨架；屏 6/13/14 按名建 MapListBox 锚定 FileListFrame）；E-0323④（屏 10 LMLoad 同 FileListFrame 面）；
  - E-0331 事实②：屏 8 slot55（`0x6f2bdd90`）按名建 `ListBoxWar3` 锚定 `GameListContainer`（+0x1c8）；e0331 L165：屏 8 列表＝`CListBoxWar3` 族（SelectRow 槽 83）；
  - E-0325 增补十一（R378 补录循环节）：z 序裁定＝背板(z=0 先建)→行帧(z=0)→滚动条(z=走查携带值>0)＝滚动条画在行/高亮之上；行右缘＝容器右−`+0x204`＝滚动条帧右缘（SetPoint TOPRIGHT −`+0x20c` 同源同值 0.013125f）；
  - E-0317 增补补事实④＋消费注记三（R378）：高亮裁剪承载模式（`highlight_clip_x1_px` Some＝「高亮画在滚动条之下」等价可见结果）；
  - 语料钉（MPQ 链直读，产品装载同路）：`ListBoxWar3.fdf` `Frame "SCROLLBAR" "ListScrollBar" INHERITS WITHCHILDREN "StandardScrollBarTemplate" { SetPoint TOPRIGHT, "ListBoxWar3", TOPRIGHT, 0.0, 0.0 }`（FDF 锚 (0,0)≠slot-72 值 ⇒ 运行期改锚必要）；`StandardScrollBarTemplate Width 0.0165`（`SCROLLBAR_WIDTH_UI` 在库钉值）；`Skirmish.fdf` `MapListContainer`＝空 FRAME（屏 5 原生树无滚动条帧——slot55 运行期按名建 MapListBox 承载，产品未建＝未决 1）。
- **证据契约与验收输入/预期**：
  - 屏 8：容器矩形 `lr`（`GameListContainer`）下行 `i` 像素矩形＝`listbox_layout::row_rect_px_xy(lr, scale, i)`；可见容量＝`visible_cap_ui((lr[3]−lr[1])/scale.y)`；命中带＝四向内缩带（顶内缩带点击不命中／行 0 中心命中）；选中行高亮裁剪界＝`lr[2]−(LIST_BOX_INSET_UI+SCROLLBAR_WIDTH_UI)×scale.x`＝滚动条帧左缘（与 `scrollbar_placement_ui` 代数恒等）；`ListScrollBar` 写站后高＝`h_ui−2×0.013125`、TOPRIGHT 槽锚偏移 `(−0.013125, −0.013125)` 相对 `ListBoxWar3`；
  - 屏 5/6/10/13/14：行矩形/容量/命中带同上公式（六屏共享 CMapList 骨架）；高亮裁剪＝`None` 维持（旧承载零变化）；行标题/文本距/角标色/影＝屏 9 专属承载维持不变（不在 R379①② 字面）。
- **实现范围**：`menuflow/lan/join.rs`（屏 8 行几何/容量/命中带/裁剪）＋`menuflow/lan/subscreen.rs`（`LIST_SCROLL_BAR` 常量）＋`menuflow/runtime/refresh.rs`（屏 8/9 滚动条 slot-72 写站合并臂）＋`menuflow/maplist/{render,input,minimap}.rs`（六屏几何门延伸；屏 9 子件/标题钉面门维持）＋新套件 `tests/menu_s8rows_slot72_consume_e0169.rs`＋`tests/menu_s9rows_consume_e0169.rs` T1/T7 随证更新（屏 5 断言按新钉面改写）。
- **未决项**：
  1. 屏 5/6/10/13/14 列表背板＋滚动条承载（MapListBox 按名建帧锚定 `MapListContainer`/`FileListFrame` 证据在库＝e0317①/e0320③；产品子屏合成未建，本窗零建）＝沿留登记归下一刀；**本窗其高亮裁剪维持 None 即以此为准**（裁剪等价性以滚动条在场为前提，无滚动条时裁剪会平白截断高亮带＝反缺陷）；
  2. 屏 8 滚轮路由（`feed_wheel` 无 case 8 臂）＝旧承载维持，沿留（不在本刀面）；
  3. 屏 5/6/10/13/14 行子件钉面（图标 7 项表/角标色/影/文本距）与标题提取面＝屏 9 专属承载维持（证据同域可延伸＝沿留登记，非本刀面）；
  4. 屏 5/6/10/13/14 行字号键（`[FontHeights]`）＝R138 沿留照录维持（refresh.rs 行高派生旧承载零变化）。
- **验证口径**：多窗口令＝定向套件（本刀新套件＋`menu_s9rows_consume_e0169`/`menu_maplist_ui_e0317`/`menu_maplist_e0316`/`menu_lmcreate_widgets_e0325`/`menu_lan_subscreen_e0331`/`menu_lan_e0325` 同域回归）＋`cargo check -p war3`＋触面文件 rustfmt --check；全量未跑〔多窗口令〕如实注明。
