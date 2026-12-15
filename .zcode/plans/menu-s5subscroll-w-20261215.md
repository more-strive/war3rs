# MENU-SCROLL-W 续棒：五屏列表背板＋滚动条承载＋屏 8 滚轮路由写码窗（菜单台账 R394）

- **目标**：消费 R390 沿留①②（WATCHER 续棒令·本窗移交清单前两项）＝
  - ①屏 5/6/10/13/14 列表背板＋滚动条承载＝`MapListBox.fdf` 子屏（背板＋滚动条）产品承载落码（槽 55 按名建帧的运行期承载，屏 8/9 `LanSubScreens` 同构）；
  - ②屏 8 滚轮路由＝`feed_wheel` case 8 臂（房间列表＝`CListBoxWar3` 族，滚轮臂 E-0322④ 族）。
- **身份核**：开工 HEAD `7a80d975`（R393 复核注记后）；台账末节现读 R393＝本窗顺延取 **R394** 零撞号。
- **证据 ID 与资源依赖**（全部在库，零 REA job 零 War3.exe 零运行期探针 零视觉判读）：
  - E-0317①（屏 5 slot55 按名建 MapListBox 锚定 MapListContainer·字段 +0x2e0）；E-0320③（屏 6/13/14 三屏按名建 MapListBox 锚定 FileListFrame·统一接线模式）；E-0323④（屏 10 FileListFrame 面）；
  - E-0169 增补（槽 72 滚动条写站＝`SetHeight(h−+0x208−+0x200)`＋`SetPoint(TOPRIGHT, −+0x20c, −+0x200)`）＋E-0325 增补十一（z 序＝背板→行→滚动条＝底板批序）；R390/R391（六屏几何钉面与 ctor 负结论——本刀前提面）；
  - E-0322④（`CListBoxWar3` 滚轮臂族 `FUN_6f297b00`；`ListScrollState` 反向状态机＝5/6/9/10/13/14 同源承载，step=1、顶=cur=max、钳制 `[0,max]`）；
  - 语料：`MapListBox.fdf`（背板＋滚动条两帧）、`Skirmish.fdf` `MapListContainer`（0.31675×0.13375）、六/十三/十四屏 `FileListFrame`、`LocalMultiplayerLoad.fdf`。
- **实现范围**：
  - `menuflow/lan/subscreen.rs`：`SUBSCREEN_SPECS` 五屏单件扩展（9→14 行；屏 5 锚 `MapListContainer`，屏 6/10/13/14 锚 `FileListFrame`；**6/10/13/14 字段偏移未逐屏取证＝读数锚 0 占位**，字段表为证据读数锚不参与运行期逻辑）；
  - `menuflow/maplist.rs`＋`life.rs`：`SkirmishMapListState.subscreens` 字段（`LanSubScreens` 默认空）；
  - `menuflow/assemble.rs`：五站 `LanSubScreens::build(screen, …)`＋度量器接线；
  - `menuflow/runtime/refresh.rs`：滚动条 slot-72 写站五屏臂（`MapListScrollBar`·相对帧 `MAP_LIST_BOX`）＋子屏合成主 match 五屏臂＋度量器 or_else 臂＋`lan_list_screen` 底板批序门五屏（8/9 同构）；
  - `menuflow/maplist/render.rs`：**高亮裁剪范围门翻转 None→Some**（五屏滚动条在场＝「高亮画在滚动条之下」等价承载前提成立——R390 None 前提〔承载未建〕解除）；
  - `menuflow/lan.rs`＋`lan/join.rs`＋`mouse/hover.rs`：`LanJoinState.scroll`（`ListScrollState`）＋`handle_wheel/_xy`（槽 72 容量式）＋`feed_wheel` case 8 臂。
- **验收输入/预期**：屏 5 子屏编译树＝背板＋滚动条在册（**背板编译实例名＝父帧前缀重写形 `MapListBoxBackdrop`**——FDF 源名 `ListBoxBackdrop`→编译树重写，一次性探针机械对拍）；slot-72 写站读回（SetHeight h−2×0.013125 f32 域对拍＋TOPRIGHT 锚 −0.013125/−0.013125 相对 `MapListBox`）；五屏行裁剪界＝容器右−(0.013125+0.0165)×scale；屏 8 滚轮＝20 局容量 12 下滚一步 first_visible=1、钳制 8、顶态上滚位置不变、内容适配不消费。
- **未决项**：
  1. 屏 6/10/13/14 MapListBox 字段偏移未逐屏取证（读数锚 0 占位——归取证域窗按需补）；
  2. 列表框滚动条可见性门（内容适配时隐藏＝未取证；产品恒显＝屏 8/9 同口径维持）；
  3. R390 沿留③④（行子件钉面延伸/R138 字号键）与 R391/R392 沿留原样照录。
- **验证结果**（隔离树·HEAD=7a80d975 基·主树 cfg(test) 被 STARTGATE-W 续刀在途中间态红挡＝零代修；语料门＋testdata Junction 同前例）：
  - `menu_s8rows_slot72_consume_e0169` **7/7**（T4 五屏裁剪翻 Some＋T5 屏 8 滚轮钳制＋T6 屏 5 子屏承载＝新三测）；`menu_s9rows_consume_e0169` 8/8（T7 屏 5 段同翻）；`menu_lan_subscreen_e0331` 19/19（T2 规格表 9→14 行随证更新）；maplist_ui_e0317 5/5·maplist_e0316 5/5·sp_pages_e0320 4/4·campaign_scroll_e0322 5/5·lmcreate_widgets_e0325 6/6·lan_e0325 8/8；
  - lib menuflow 151/glue 222/render 162；`cargo check -p war3` EXIT=0；触面十二文件 rustfmt --check 绿（maplist.rs CRLF 保形）；
  - **全量未跑〔多窗口令〕**。
