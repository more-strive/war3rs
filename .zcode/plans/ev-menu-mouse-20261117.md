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

## 验证结果（收刀时回填）

（待回填）
