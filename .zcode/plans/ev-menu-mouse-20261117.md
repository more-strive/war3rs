# ev-menu-mouse 2026-11-17（game_client 菜单鼠标输入刀）

## 目标

正式 game_client 菜单相位从「键盘四键面+结构预览」推进为**有真实鼠标输入反馈的前端**：
winit/脚本 CursorMoved·MouseInput → 现有归一化路由（E-0174 InputRouter）→ 布局命中
（E-0244×E-0222 接线面）→ `menu_button_click`（E-0244 事实⑦）→ 槽55→屏槽3 case 分发
（E-0102/E-0101）→ 可见状态更新（屏切换+弹窗显隐重走）。纯消费零新 REA job。

## 归属（用户令）

- **本窗可写**：`crates/war3/src/bin/game_client/menu.rs`、同目录 menu 子模块
  （`#[path]` 挂入 menu.rs，main.rs 零改动）、`crates/war3/tests/game_client_menu_mouse.rs`
  （新）、本任务档。
- **不可写**：`main.rs`（F 独占）、screenmgr/evtrt/mousehit 核心、Cargo 默认 features、
  render/anima.rs。接口请求（主入口参数/共享签名变化）：**无**（`--input-script` 文法
  已含 mouse/move/wheel token，直接复用）。

## 证据契约（消费面清单，全在库；登记 ID 即引用不复制事实）

| 消费面 | 证据 ID |
|---|---|
| 鼠标事件合成序（case7/8/9/12 钮掩码/视口钳制 ±1.0） | E-0244 事实①（`mousehit::press_mask/release_mask/clamp_to_viewport`） |
| 归一化输入+路由边沿链（press→release→click 同钮链/拒绝面） | E-0174（`game_input::route::InputRouter`/`RouteReject`） |
| 命中定位模型（三级目标链/矩形谓词闭区间/hitwalk 定谳） | E-0244 事实③④⑤+hitwalk 增补（`TargetChain/rect_contains/press_gate/click_gate`） |
| 普通菜单按钮完整路径 | E-0244 事实⑦（`menu_button_click`→`ClickFire` 0x40090064） |
| 布局矩形单一源（SlotQuadEval；倒 painter 序=工程承载注记） | E-0222 消费刀（`render::layout_px_rects`+`candidates_from_layout`） |
| 槽55 注册对→case（仅注册控件承接 fire） | E-0102/E-0101（`fdf::slot55::bind_table_for`+`EventRuntime::dispatch_case`） |
| 屏槽3 case 分发→切屏/延迟写 pump | E-0114/E-0121/E-0122/E-0064③（menu.rs 既有 pump_batch 复用） |
| 键盘面（tab/return/space/escape） | E-0094 族（menu.rs 既有 feed_face 不动） |
| DialogWar3 显示/关闭/模态查询 | E-0246 事实②③+消费刀（`dialog::face`+`GlueMgr::show/close_war3_dialog`+`is_modal`） |
| 取串双表（弹窗文案域） | E-0246 追记三（`getstr::GetStringTables`——沿留面，本刀不接） |
| 屏隐藏→重走出表 | E-0216 槽9 守卫位+dialog_face 消费侧闭环（flags_c&3 → walk 跳过） |
| 视觉直绘/GPU 面 | E-0216/E-0135 既有 menu.rs 装配不动 |

**候选矩形源=工程承载声明**（对齐任务令）：运行期子命中区表（0x18 步长 +0xc/+0x14）
为运行期构建面、FDF 域无（E-0244 hitwalk 定谳），构建写方未证 ⇒ 菜单面候选=布局求值
矩形（`layout_px_rects`，SlotQuadEval 单一源）∧ 槽55 已注册控件过滤——**显式工程承载，
不宣称等于原版命中表**（E-0244 消费刀已登记同形：「首命中即停语义两形一致」）。
不命中/错钮/拖出/禁用/模态各覆盖面均走已证链，鼠标≠Enter 替代不成立（Title 屏鼠标
点击=无注册控件→MOUSE-HIT-MISS，不触发 title-case1 切屏）。

## 实现范围

1. `ScreenVisual` 持 `FrameTree`+root+载荷缓存（path→mip0）→ 事件后可重走刷新
   （`VISUAL-REFRESH` 行）；`visual_epoch` bump → MenuApp tex_cache 失效。
2. 窗口定径 800×600（E-0005 宿主模型=坐标一致性工程承载）；winit CursorMoved→
   clamp 缓存（case9）；MouseInput→`host_mouse_button`→`InputRouter::route`（页面相位
   RouteContext）→`apply_page_mouse_click`→dispatch→pump_batch。
3. headless：脚本 `mouse/move/wheel` token 消费（同链）；结构化行
   MOUSE-MOVE/PRESS/CLICK-IN/REJECT/HIT-MISS/CLICK-NONE/CLICK-FIRED/WHEEL。
4. 屏闭合审计行 `SCREEN-CLOSURE`（events_registered/name_missed/textures_ok/missing）
   + `MOUSE-CANDIDATES` 候选表（可操作控件清单=交付物）。
5. DialogWar3：装配（compiler.build("DialogWar3")+build_war3_dialog）+显隐宿主+
   模态阻挡门（dialog visible ⇒ 键鼠输入 DIALOG-BLOCK，屏输入死=[0x5f] 模型）+
   关闭回投沿留行（E-0246 未决① 不猜）。
6. bin 单测（语料门）：点击切换/错钮/不命中/拖出/Title 无效/模态阻挡+重走 quads
   恢复；集成测试 `game_client_menu_mouse.rs` 子进程脚本向量。

## 验收输入/预期（机械可复核）

- `./war3rs.ps1 test --test game_client_menu_mouse`（语料在=全绿；语料缺=skip 带原因行）
- `cargo test -p war3 --bin game_client`（新增 6 语料门单测）
- 门开：`cargo test --features fontraster --test game_client_menu`（TEXT-EMIT 行在）
  + 门关：default（TEXT-EMIT-SKIPPED 行在）
- 触及套件回归：mousehit_e0244/input_mouse_click/dialog_face_e0246/game_client_menu/
  client_input_winit_e0174 + `cargo check --all-targets` 零错误零新警
- 预期锚：SP 按钮点击 → `CASE-DISPATCHED screen=2 case=0x0` → `SCREEN-SWITCHED
  from=2 to=4`；错钮 → 拒绝行+零 dispatch；模态显示期点击 → DIALOG-BLOCK+零 dispatch

## 未决项/补证请求（精确登记，不猜）

1. **子命中区表运行期写方**（E-0244 hitwalk 增补面）：+0xc/+0x14/0x18 步记录的
   写入者与时机未证——请求：FUN_6f0cb000 所在对象的表写方 callers 批量取证。
   补证后菜单候选可从布局承载升级为真表扫描。
2. **FUN_6f139360 判定核矩形承载**：判定核是矩形还是形状测试未逐——影响非矩形
   控件（圆钮/异形）命中精度。
3. **运行期 CControl 使能/接受钮集写方**（+0x1d4 bit0/+0x1e0）：FDF 无面——菜单面
   使能恒 true 承载（禁用门在 mousehit::press_gate 已证，库测试锁）；运行期写方
   取证后接线。
4. **hover 语义逐句**（MouseEnter/Leave 覆写带→DAT_6fbb9d90）：悬停视觉反馈未接。
5. **E-0246 未决①** staging→事件 +0x14 搬运一跳：弹窗关闭回投→屏槽3 case 分发
   未接（回投载荷结构化行承载）。
6. **E-0246 未决⑤** 弹窗按钮 kind↔键对应：DialogButtonOK/Yes/No 点击面未接
   （模板写方同未决）。
7. **拖出取消逐句**（E-0244 未决②）：拖出统一按点击失败承载（同钮校验失败面），
   取消细分未接。
8. **滚轮 case12**：菜单面无已证消费方（滚动列表未接线）——MOUSE-WHEEL 登记行。
9. **屏 5..15**：构建/支持域在 screenmgr 但 case 分发产品化止于 0/2/3/4——菜单相位
   交互域=首批四屏（不宣称 15 屏可用）。

## 验证结果（收刀实跑，2026-11-17）

- **bin 语料门单测 18/18**（`cargo test -p war3 --bin game_client`；新增 9）：
  点击切换 SP（fire 0x40090064→case0→DelayedWrite{2,4}→切屏）/错钮断裂
  （release-without-press 拒绝）/右键门拒（accept 0b1）/不命中/拖出/Title
  惰性（零触发——不以鼠标=Enter 替代）/弹窗模态门+重走出表恢复（hidden
  quads<base、close 后==base）/移动钳制 ±1.0/焦点清链。
- **集成 7/7**（`tests/game_client_menu_mouse.rs` 子进程脚本向量）：探针
  MOUSE-CANDIDATES 行取 SinglePlayerButton[594,127,773,158]/OptionsButton
  [594,304,773,335]→点击/错钮/不命中/拖出/滚轮/移动六向量全过。
- **触及回归 12 套件 85 过**（default 门）：game_client_menu 4、menu_mouse 7、
  mousehit_e0244、input_mouse_click、dialog_face、client_input_winit、
  slot55_ext、slot55_loading、screenmgr_ext、screenmgr_closure、p1_menu_chain
  + bin 18。
- **fontraster 门开**：bin 18/18+game_client_menu 4/4+真档 bin 直跑 FONT ok+
  TEXT-EMIT（屏2 84 字形 quads/屏3 52/屏4 92）；**门关**：TEXT-EMIT-SKIPPED
  三行+MOUSE-CANDIDATES 照常。
- **check --all-targets 零错误零新警**（menu_mouse 两 dead_code=机制面
  cfg_attr(not(test)) 注记收口）；rustfmt 触及三件 clean。
- **提交**：74f295b6（临时 index 配方+update-ref CAS，共享 TRACKS 仅外科
  暂存本窗认领行；他窗 world_runtime/TRACKS 在途 hunk 未卷入）。
- **发现一笔（刀内修）**：出字 quads 携绝对纹理下标（原版发射 pattern），
  merge_list 相对重映射会越界——图集页改回列表尾附直扩（fontraster 门开
  测试捕获）。

## 交付清单（2026-11-17 收刀态）

- **可操作屏/控件**（headless+在窗同链）：首批四屏中 Title（鼠标惰性）/
  MainMenu（RealmSelectOK 0x12、RealmSelectCancel 0x13、SinglePlayer 0x0、
  BattleNet 0x1、LocalAreaNetwork 0x3、Options 0x4 六钮+键盘四键面）/
  Options/SinglePlayer（屏构建+键鼠面在链；case 分发按 evtrt 产品化域）。
  屏 5..15=screenmgr 支持域但 case 分发未产品化——**不宣称 15 屏可用**。
- **支持输入**：键 TAB/RETURN/SPACE/ESC（既有键面）+鼠标左/中/右/X1/X2
  按下-抬起（同钮链/拒绝面/命中链）+移动（case9 钳制缓存）+滚轮（登记行）+
  焦点丢失（掩码清链）。
- **未接分支**：滚轮消费方（case12 臂）、hover 视觉（MouseEnter/Leave 带）、
  控件使能/接受钮集运行期（恒 true/0b1 承载）、拖出取消逐句、弹窗按钮点击
  （E-0246 未决⑤）、弹窗关闭回投→屏槽3 分发（未决①）、屏 5..15 case 面、
  GameTick/会话面（菜单相位外，沿原界）。
- **供 G 调用的菜单动作输出**：`MOUSE-CLICK-FIRED screen/case/btn/name`、
  `CASE-DISPATCHED`、`SCREEN-SWITCHED from/to/path`、`SCREENSET
  final-current=N`、`MOUSE-TALLY`、`MOUSE-CANDIDATES`（机器可读控件矩形）、
  `SCREEN-CLOSURE`（逐屏对账）、`DIALOG-*`（弹窗生命周期）、`REFRESH-FRAME
  epoch/quads/textures`（可见状态版本号）。
- **补证请求（九项）**：见上方未决项/补证请求节（子命中区表写方为首）。
