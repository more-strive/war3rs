# 小地图点击/拖动运行态接线（MINIMAP-RUNTIME-W R652）

目标与范围：
- 第一阶段核验：`FUN_6f39a680` 重建链布局写站（`RebuildSlots::update_layout`）与
  `FUN_6f0d3340`/`6f1a85a0`/`6f1a9110` 相关已登记转录复核；三基矩阵实时构造所需
  `FUN_6f1a8330` 体/向量与三槽既有元素/初始化来源在已登记证据中缺失，按任务令
  不猜矩阵、不现场投新 REA job，登记取证需求后继续已有证据支持的独立功能。
- 第二阶段已落：小地图左键按下捕获、拖动连续世界目标换算、释放/离窗/失焦/模态
  解捕获、消费事件不穿透命令格与世界拾取、目标驱动 `WorldEntryChain::camera_pan_to`
  （`PanCameraTo` 产品面）。实时 M(+0x72c) 仍显式缺席：按下仍捕获并结构化打印
  `matrix=absent target=matrix-absent`，不猜造世界目标；待取证闭合后由调用方注入
  显式局部域矩阵即可走同一 `minimap_apply_target` 链路。
- 第三阶段：单位/建筑/英雄标记、玩家色/阵营关系、迷雾、视口框、ping、功能按钮
  的证据未闭合到运行期绘制/状态面（见下取证需求），本刀不造绘制/假数据。

取证需求（本窗登记，不猜测、不投新 REA job、不启动 War3.exe、不视觉判读）：
1. `FUN_6f1a8330`（68 条，sha16 `445402edc415a57b`）：需完整逐指令转录（操作数
   次序、交叉积与符号掩码写站）及至少已录黑盒向量的完整 9 元输出；现存
   minimap-emu §2 仅记首元素 `%.6g`（4 向量首元素与确定性），不足以重建矩阵。
2. `FUN_6f05a580`/`FUN_6f059a70` getter 体及矩形宽/高语义；三基矩阵槽
   `+0x654/+0x69c/+0x6e4` 在重建体未写元素的 ctor/初始化写入方。
3. 重建体 `+0x168/+0x16c`（及 `+0x170/+0x174`）投影界矩形与 rect A 的真实运行期
   来源：`FUN_6f3431f0`/`FUN_6f0622b0`/`FUN_6f029c50`/`FUN_6f76d940` 的已登记
   语义，以及地图边界、相机边界、地形尺寸与小地图矩形的已证关系。
4. 第三阶段动态层：单位/建筑/英雄点位字段与绘制序、玩家色/阵营映射、战争迷雾
   采样/遮罩、视口指示框绘制状态（`FUN_6f3b89f0` 及 `+0x750` 实时矩阵）、ping
   现有系统消费面、小地图功能按钮命中/状态；右键指令与目标选取条件证据未闭合。
5. 点击事件路由口径：已登记点击体 `FUN_6f3a4aa0` 左键走选取/小地图 ping，
   `PanCameraTo` 为拖拽事件 `0x10065` 相机移动体；本产品按任务要求左键按下与拖动
   均驱动 `camera_pan_to`，未伪造点击事件体或右键分支，差异如实记录。

实现：
- 新增 `crates/war3/src/game_hud/minimap/interaction.rs`：
  `MinimapScreenRect::from_host`（与 `frame_run::map_rect` 解算箱同源、ctx 像素
  y 向下）；`MinimapInputState`（捕获钮 `[+0x60c]` 产品承载；`press` 左键框内闭
  区间捕获、`drag` 捕获中原始坐标连续换算不钳制、`release` 仅同钮解捕获、
  `cancel_capture` 解捕获；世界目标经显式 `m_local` → `normbox_supply::supply`
  → `pan_target_supplied`（y 底向上 `host_h-y`），`MatrixAbsent`/`DegenerateBox`
  结构化缺席）。
- `crates/war3/src/game_hud/minimap.rs` 声明 `interaction` 模块。
- `crates/war3/src/bin/game_client/frame_run.rs`：`map_rect` 改调
  `MinimapScreenRect::from_host`，绘制与输入命中矩形单源。
- `crates/war3/src/bin/game_client/windowed.rs`：`ClientApp.minimap_input`
  （显式 `new(None)`）；`hud_left_click` 命中小地图→`press` 捕获并消费（不落命令
  购买/世界拾取，重复按下亦吞掉）；`CursorMoved` 捕获中→`drag` 连续调用
  `camera_pan_to`；左键释放→`release`；离窗/失焦/模态/非在局→`cancel_capture`；
  逐次 `MINIMAP-INPUT` 结构化行（不使用矩阵猜值）。
- 新增 `crates/war3/tests/hud_minimap_runtime_r652.rs` 6 测：800×600 中心/四角/
  非对称点显式矩阵换算；拖动连续/框外不钳制/异钮释放忽略；框外与右钮忽略及取消
  路径；矩阵缺席仍捕获且不派发；宽/竖/方投影界×800×600、1920×1080、600×900
  窗口分辨率的布局写站＋内容带中心/角/非对称点世界坐标；DotA v6.83d 两本地槽
  （近卫/天灾槽位）空脚本车道按显式夹具矩阵连续 `camera_pan_to` 写目标且选择集
  不变。

验证（定向；全量未跑（多窗口令），未打包、未推送、未建 worktree）：
- 严格语料 `WAR3_REQUIRE_DOTA_CORPUS=1`、`TMP/TEMP=.local/tmp`：
  `cargo test --locked -p war3 --features "render fontraster win32" --bin game_client
  --test battle_hud_e0333b --test cmdbar_sell_art_r532 --test game_hud_render_e0209
  --test hud_minimap_click_r351 --test hud_minimap_normbox_supply_r469
  --test hud_minimap_runtime_r652` →
  game_client 24（现主树含他窗在途 `top_hud_tests`；既有 15 基线同绿）／
  battle_hud_e0333b 12／cmdbar_sell_art_r532 3／game_hud_render_e0209 2／
  hud_minimap_click_r351 5／hud_minimap_normbox_supply_r469 8／
  hud_minimap_runtime_r652 6，合计 60 passed、0 failed、0 ignored，EXIT=0。
- `cargo check --locked -p war3 --bin game_client --features "render fontraster win32"`：
  Finished，EXIT=0（仅他窗 `world_build.rs` 未使用变量告警）。
- `rustfmt --check --edition 2021`：`interaction.rs`、`minimap.rs`、`frame_run.rs`、
  `hud_minimap_runtime_r652.rs` 通过；`windowed.rs` 本人改动段无 diff，余 3 处为
  他窗在途行。未实机点按（运行期依赖原版进程验证归 TR-HARNESS/人工）。
