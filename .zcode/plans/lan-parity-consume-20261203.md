# LAN 对版纯消费窗（LAN-PARITY-W，2026-12-03，R100）

## 目标

用户回执「局域网截图与原版还差很多」并附原版 LAN 屏（屏 8 LocalMultiplayerJoin，2559×1440 全屏）参考截图。
把观感差换成机械读数，定因并消费在库证据落刀。

## 开工核

- 基点 `HEAD = a927d961`（取号前 `git fetch` 核对 origin/main 一致；sentinel clean）。
- `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 核吻合。
- 零 REA job、零 War3.exe 启动/attach；零桥反汇编直读 Game.dll（只读）+ 产物（menu_preview）离屏驱动取帧（PrintWindow，窗口移出可视区）。

## 机械定因（对拍配方与全部读数：`.local/lan-parity-20261203/`）

对拍双方：dist/menu-preview（5acbe048 产物）稳态帧 vs 用户原版截图。
工具（本目录，确定性像素分析，无视觉模型判读）：`drive_lan.py`（DPI 感知驱动器：PostMessage 鼠标+键盘、
PrintWindow 取帧、WAR3_DUMP_QUADS 全 quad 审计）、`regionstats.py`（十区 RGB 统计）、`textlines.py`
（标签黄字形连通域行 census）、`asciimap.py`（降采样亮度图）。角层语料普查探针（已删）读数存
`corner-census.log`。

### ①角层编排白名单滤除 LAN 四屏（本刀落）

- 现象：屏 8 全亮（P1 区 RGB 162/165/217 vs 原版 47/48/61）——3D 背景直透，暗色饰框整体缺失。
- 根因：`cornerseq.rs frame_sync_window` 屏沿白名单只含 8 非联机核心屏（M12「联机屏 P3 后置」边界），
  E-0325⑥ 已落表的 LAN 入场序列（8=`battlenetcustom(0xe)`、9/10=`battlenetcustomcreate(0xf)`、
  11=`multiplayerpregamechat(0xb)`）在窗口帧同步路径永不触发。
- 证据：E-0325⑥（四屏 slot30 序列）＋E-0306（编排器）＋角层语料普查（真语料 TL/TR 62 序列逐序列
  WARP 像素覆盖：TL BattlenetCustom Stand 250,620px x[0,427]、TR 201,686px x[426,799]——两板合计约
  94% 屏覆盖=暗色饰框本体；`REQ [14,0]→[40]`/`[15,0]→[43]`/`[11,0]→[53]` 匹配核验证）。

### ②文本发射镜像缺自适应宽高（本刀落）

- 现象：屏 8 静态文字全灭（标题 局域网游戏/玩家名/游戏：/设置标题·说明全缺），按钮文字正常。
- 定因探针（已删，配方可复现）：FDF 编译树节点文字本地化正常（`局域网游戏` 等）、可见旗标 0，但
  `frame_rect_px("GameListTitle"/...)` 全 `rect=None`；解出矩形的链均带显式宽高（CreateBackdrop）
  或走「无锚→父矩形」回退（CreateButtonText）。
- 根因：`atlas.rs TextLayoutMirror::solve_frame` 无 E-0315① `CTextFrame::sub[6/7]` 自适应宽高分支
  （frameui 主 walker M15 已接、发射镜像漏）——「单锚+无宽高」TEXT 帧 rect=None 被跳过，并级联拖死
  锚在标签上的 Value 帧（GameCreatorValue 等）。影响面含 Options/Skirmish 等全部静态标签。

### ③子屏未实例化（未落刀，登记未决）

- 现象：列表框内景 P3 RGB 46 vs 原版 20；右栏 MapInfoPane 三行标签+小地图框缺（原版 y214-256 三行）。
- 零桥实证（直读 Game.dll，待后续取证窗正式登记）：`CLocalMultiplayerJoin::slot55 (0x6f2bdd90)` 调
  `FUN_6f0909c0("ListBoxWar3"/"MapInfoPane"/"AdvancedOptionsDisplay")` 建子屏 → `FUN_6f0bd750(子屏+0xb4,
  容器帧+0xb4)` 锚装配（容器=`GameListContainer`/`MapInfoPaneContainer`/`AdvancedOptionsContainer` 按名查）；
  `FUN_6f0909c0`＝就绪门→工厂体 `0x6f090750`（构建器→FDF 装载→槽55）——与 E-0059③ 一致。
  `CMapInfoPane` 布局体 `0x6f2b3f50`（`Tick 0x6f2d8330` 脏标门后调用）：MinimapImage 锚位（[0x184] 录像门
  选锚 0/1、偏移 0.025/-0.0325）、`[0x194]` bit0=图标·名显隐、bit0x10/0x20/0x40/0x80=建议玩家数/地图大小/
  地形/描述四对标签·值显隐、逐对经放置体 `0x6f2de920`（值空→标签移列锚 7·x 取负参；值在→标签锚 1·
  x=0.0115/0.0125 两档）、行距常量 0.002×4.0。`Clear 0x6f2b1530` 七帧清空序在案。
- MPQ 侧：`MapInfoPane.fdf`（14 帧全量 dump 在 `.local/lan-parity-20261203/` 运行记录）、
  `AdvancedOptionsDisplay.fdf`（8 对标签·值）、`ListBoxWar3.fdf`（backdrop+滚动条）。

## 落码（纯消费，零新 E-ID）

1. `crates/war3/src/menuflow/cornerseq.rs`：`frame_sync_window` 白名单 + LAN 四屏；模块边界注记改写
   （Battle.net 族维持后置）。
2. `crates/war3/src/render/atlas.rs`：`TextLayoutMirror::solve_frame` 接 `is_text_frame` →
   `default_text_extent_ui` + `text_factor_or_measured`（与 frameui `LayoutSolver` 同契约；真实字形
   度量沿留未决）。
3. `crates/war3/tests/menu_lan_e0325.rs`：T6（窗口帧同步路径四屏入场 Birth 序列断言——锁白名单回归）、
   T7（静态标签矩形解出+级联 Value 帧，fontraster 门内）。

## 验证（实际输出）

- `menu_lan_e0325` **7/7**（新 T6/T7）。
- 受影响域 13 套件 **101/101**：font_atlas_e0224 11、font_menusel_e0275 22、font_shadow_e0234 4、
  game_client_menu 13、menu_all_screens_seq_e0306 5、menu_campaign_scroll_e0322 5、menu_corner_seq_e0306 7、
  menu_maplist_ui_e0317 5、menu_nav_e0270_e0271 9、menu_options_widgets_e0315 6、menu_skirmish_deep_e0321 4、
  menu_sp_closure_e0329 6、menu_sp_pages_e0320 4。
- `cargo test -p war3 --lib menuflow` **49/49**；`cargo check --workspace --all-targets` 零错误；rustfmt 绿。
- 产物重跑（target/release 重建后同驱动器）：屏 8 均值 113→44.6；十区对拍 P1/P2/P4/P5/P6/P8/P9/P10 全部
  落入原版 ±5 RGB；标签行位对齐（玩家名 y78 vs 74、游戏： y155 vs 148、创建者/速度 y271·288 vs 267·282）；
  `SEQ-REQUEST screen=8 tl/tr=Some(40)`（=SEQS[40] BattlenetCustom Birth，真语料）、9/10→`Some(43)`；
  `TEXT-EMIT screen=8 frames=11`（修前静态标签 0）。

## 续刀③（R101）：说明行折行（用户回执「换行了」）

- 定因：串没错（链序已取 War3Patch 生效串——25 字形 quad 审计实证）；估测盒宽两缺口
  （原始键估测＋`Font`/`FrameFont` 属性名 miss 恒 0.015 缺省）→盒宽 195px<真实 325px 折行。
- 落码：发射镜像 `text_measure` 实测回调（provider 同一推进源 max_width=∞：FUN_6f17fb90
  同语义）＋`text_font_height_ui` 兼查 `FrameFont`＋`walk_markup_rows_e0224` 升 pub(crate)。
- 验证：T8 单行锁（8/8）；13 套件 101/101；产物说明行单行 y508-519 h=11（原版 503.8-515.0）。

## 未决

- CJK 字形步进差（13 vs 9.4px/字；行宽 306 vs 235px——dfst 度量面差异）。
- ③子屏实例化刀：`ListBoxWar3`/`MapInfoPane`/`AdvancedOptionsDisplay`/`TeamSetup`（先补
  `0x6f2b3f50`/`0x6f2de920` 真字节取证登记，再消费；本窗零桥读数在案可直接引用）。
- 标签真实字形度量接入（估测承载：设置信息行折行差 1 行——估测盒宽窄于实测宽）。
- P7 左缘色调（9.7 vs 32.4，量级低）。
- `frame_sync_window` 返回的 `_fired` 接续事件窗口层未消费（沿留）。

## 文件清单

- `crates/war3/src/menuflow/cornerseq.rs`
- `crates/war3/src/render/atlas.rs`
- `crates/war3/tests/menu_lan_e0325.rs`
- `.zcode/plans/lan-parity-consume-20261203.md`（本档）
- `.zcode/plans/menu-parity-ledger.md`（第 100 节）
