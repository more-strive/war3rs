# 对局空选 HUD

- 目标：玩家没有选中有效单位时移除单位相关的显示和点击目标。选中普通单位、酒馆或英雄时仍按对象的数据更新。验收覆盖冷启动空选、选中后清空、清空后重选，另核对固定底栏和小地图。
- 证据：E-0333 空选清理增补、E-0264 的 CInfoBar 构造锚、E-0209 ConsoleUI 资源布局、E-0328 DotA 本地选集。原版文件 SHA-256 已与项目基准核对。实际 MPQ 覆盖层与资产散列见静态摘要。
- 已确认：空选刷新调清信息栏，清理既有 Detail 后显专用背包遮盖；另有清 12 个命令按钮的完整例程。当前产品首帧通过 ConsoleUI FDF 发射固定底栏图块，向 HUD 投影了本地选集，但这两个显示路径尚未接合。
- 未决：CInfoBar 冷启动的 Detail 指针为空，清理函数会直接返回。需查构造结束后遮盖帧的初始显示状态与模板层排序，明确命令清理函数在普通开局和清选时的实际调用。空选不等于未买英雄，背包遮盖也不能由英雄身份单独决定。
- 本窗完成静态取证及登记，未修改产品代码。验证用 Python 解析固定二进制与 MPQ，不启动游戏。全量未跑（多窗口令）。

## 同窗实现契约

- 用户明确要求在本窗口实现并提交。按现有 HUD 世界快照确定空选，真实空选覆盖背包格，已解析对象或待解析选择都不发射遮盖。普通单位与英雄共用选择判断。HUD 静态底图仍走 ConsoleUI 布局。
- 遮盖纹理复用现有皮肤键解析。矩形取 E-0264/E-0333 中 CInfoBar 子对象的右下锚、宽高，UV 取已登记的遮盖值。冷启动以空选显示覆盖是本次产品规则。
- 验收输入为真实 DotA 菜单 Play 的空选快照、显式选择真实地图的非英雄酒馆、清除选择。核对遮盖材质路径与尺寸，核对首次与清空后绘制结果一致。

## 验证结果

- `cargo check -p war3 --features 'render fontraster win32' --bin game_client` 通过。严格语料下 `game_client` 12 通过、`game_hud_e0209` 8 通过、`hud_console_tex_e0209` 5 通过。更新一处旧测试的根节点数量断言，另按名核对早已挂载的 `EscMenuBackdrop`。
- DotA 无头 WARP 首帧 `PRESENTED quads=13 textures=8`，实际提交含一个新增遮盖面。窗口画面未逐像素对照，固定底栏贴图内的装饰线条仍可见。命令卡、背包和酒馆可交互内容仍由各功能域接入。全量未跑（多窗口令）。

## 2026-12-17 第二刀：选中态 HUD 呈现与控件命中

- 职责：只做 HUD 呈现与控件命中。输入=`WorldStateSnapshot.selection`（含 `selection_from_script`/`script_units`/`selected_unit_vitals`）经 `HudRuntime::apply_world` 投影的 `HudWorldData`/`SelectedEntityFace` 已有字段；不改变选择模型本身，不接商店购买。
- 证据 ID：E-0333 空选清理增补（`FUN_6f3a9d20`→`FUN_6f38f4c0` 清信息栏切索引 7＋显遮盖 `[+0x14c]`；`FUN_6f34e0c0` 清命令栏/信息栏/肖像；`FUN_6f38f300` 4×3 十二格清显示位/绑定；`FUN_6f37fc80` 命令栏 ctor 几何与 `FUN_6f37fe10`）、E-0264 CInfoBar 构造锚与 7 帧槽、`FUN_6f3b1220` 切 Detail、E-0209 SimpleInfoPanel.fdf（War3xLocal 生效档）、E-0328 DotA 本地选集、E-0183 皮肤键解析；静态摘要 `evidence/summaries/hud-empty-selection-static.txt`（sha256 `461fd462deeb92db01eb5664a0ca22a944fcf1e006ed51718522c2e80bb561a3`）。原版二进制基准哈希按既有核对记录（Game.dll `e04d1716…0c3a`、War3.exe `487622df…e0f2`）。
- 落码：
  - 新模块 `crates/war3/src/game_hud/selection.rs`：`SelectionClass` 分类（Empty/Pending/Unit/Building/Cargo/Group/Item/Destructable/Unsupported）、`SelectionRuntime`（CInfoBar `InfoBar` 七槽按名绑定、十二格 `CommandCell`、目标变化沿）、`sync_selection_state`（目标变化清命令栏；`portrait::switch_detail` 切索引并把活跃帧可见位镜像到 arena `flags_c` 位0，其余详情帧隐藏；幂等重施加零切换）、`selection_view`、`portrait_view`（经 `portrait::bars::refresh_bars` 派生 HP 上取整文本/色、MP 截断文本与 `MP_BASE_COLOR`；缺 `life/max_life` 或 `mana/max_mana`/`max_mana≤0` 保持缺席）、命令栏几何 `command_bar_rect`/`command_cell_rects`（ctor 宽高/BR 锚常数＋4 列×3 行均分）、`bind_command_cells`/`clear_command_cells`/`command_button_bounds`/`command_button_at`（半开区间）。
  - `game_hud.rs`/`bind.rs`/`first_frame.rs`：`apply_world` 落账后同步选中态；首帧在空选遮盖之后、结果对话框之前按活跃 Detail 帧发电（`SimpleInfoPanelUnitDetail` 等），空选/待解析/未知类不发射；空选遮盖条件与呈现快照按 `phase.is_in_game()` 门。
  - `tests/game_hud_world_e0209.rs`：旧测两处断言按既有空选遮盖产品规则更新（WaitWorld 空选基线 13 quad、选中/清空遮盖切换、BackToGlue 回 12 quad）。
- 实际验收范围（全部输入为显式快照，测试名与模块头注明）：新套件 `crates/war3/tests/hud_selection_state_e0333.rs` 3 测——①开局空选：遮盖 quad/纹理/UV/矩形发射，详情帧不发射，肖像缺席，命令零绑定零命中，全待解析选择不发射遮盖；②普通单位 `hfoo` 读数 100/250、40/80，酒馆 `n008` 无 vitals 双读数缺席，非整读数 HP 13/51、MP 3/10，`max_mana=0` MP 缺席，详情帧 `SimpleInfoPanelUnitDetail` 入发射集且纹理无缺失；③A→B→清空→重选 A：详情帧 Show/Hide、肖像读数切换、命令绑定命中随目标变化清空并重建、半开区间边界、幂等重施加。真实 DotA 菜单 Play 遮盖切换继续由 `game_client::world_build` 既有产品测试核对。
- 验证：`cargo check -p war3 --features 'render fontraster win32' --bin game_client` 通过。定向套件（exe 复制出工作树执行以避开本机工作树可执行文件写临时目录受限）：新套件 3/3；同域回归 `game_hud_e0209` 8、`game_hud_world_e0209` 3、`game_hud_session_e0255` 7、`hud_minimap_click_r351` 3、`hud_emission_wiring_r340` 3、`hud_emission_wiring2_r342` 4、`hud_slot3_events_e0209` 5、`hud_cinepanel_ctorhide_e0193_e0177` 3、`hud_backdrop_e0255` 5、`hud_console_tex_e0209` 5、`hud_coccup_e0264` 18、`hud_row_selector_wiring` 3、`hud_sources_wiring` 7、`game_hud_render_e0209` 2；`game_client` 定向 `match_menu::tests`（F10 局内菜单）2/2 与 `world_build::tests::dota_menu_play_submits_twelve_taverns_to_the_scene` 1/1。全量未跑（多窗口令）。
- 未决项（已登记，未猜补）：
  1. CCommandBar 为代码建帧域（39 名注册表外），命令卡帧对象/纹理发射与命令内容装配链数据源未建模；本窗仅承载十二格清空/显式绑定/几何命中输入面。
  2. 命令栏网格形参序（4 列×3 行 vs 行优先/列优先）与锚常数语义（E-0333 CMD-BAR-EV3 未决②）；本窗取 ctor 4×3 事实＋均分几何，呈现与命中同源。
  3. `FUN_6f34e0c0` 清命令栏/信息栏/肖像与普通开局空选分支的联动时机；本窗把命令栏清理挂选集目标变化/清空沿。
  4. 信息栏 Detail 面板内部文字/字段写方（单位名、属性、建筑/载货/物品/组详情内容）与 Building/Cargo/Item 分类判别字段（当前投影只可判脚本单位/多选/Destructable）；Group 索引 4 无注册帧。
  5. 肖像模型外观路径与类型键（`portraitModelPath`/SetUnit 外观链）无数据源；条纹理/几何帧绑定未建模，本窗只透出读数。
  6. CInfoBar 冷启动 Detail 指针为空/遮盖初始显示与模板层排序（前刀沿留）；`ConsoleInventoryNoCapacity` 切换未接线；空选与英雄身份无关。
  7. Destructable 详情帧发射依赖对象族；Booty Bay 既有测试目标造物分类沿用投影读数。
