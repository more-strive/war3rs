# P1 窗口与输入刀面——输入环四去向路由（2026-11-16）

## 目标

P1 窗口/输入线的**环排空去向补口**：此前 `InputRing` 排空只有一条去向
（`from_normalized` → `InputCommandBus::feed`，会话命令面），而 glue **页面
事件面**（TAB 焦点步进/Enter·Space 激活链/ESC 槽21）只由 bin 侧直连 winit
键码驱动、不经环；**关闭请求与焦点族在折叠处一律变 `InputEvent::Unknown`
注记**（「关闭面：退出链域」「效果域（掩码清零）」）——判定有、去处无。

本刀补两侧：①判定表（相位 × 键面 × 边沿 → 四去向）；②投递面（页面事件/
会话命令/离场链/焦点效果），并给 winit 宿主一条页面相位排空路。**零新 REA
job、零新 E-ID**（纯消费）。

## 查库与认领核对（先查库后动刀）

- `docs/EVIDENCE.md` E-0094 行「已验证；已落码（详见档）」、E-0174 行
  「落码待验（D7 输入回调表消费，11-14）；输入环供给面（11-16）；
  winit_host+game_client 输入接线（11-16）」——本刀落点=**两行开发列同一
  刀面续**，非新面。
- e0174.md 尾 11-16 认领块沿留：「真机三项（实窗输入序列对拍/独占全屏
  试探实录/Win32Ring 运行期接线）归 TR-HARNESS/他机；ESC→对局面板链键码域
  0x200（E-0167⑥）不造 VK 映射（既有注记不动）」——后半句是本刀必须守住
  的边界：**会话命令面**的 ESC 注记不动；页面面 ESC 走**既有键码门**
  `key_gate`（E-0174 D7 表内 ESC 行 `0x1B→0x200`），不是新造映射表。
- evtrt/kbdnav 沿留⑤项（PostMessage 0x28 接收侧/Space keydown 上游/ESC
  分发器门/MainMenu 槽21 分流宿主读数）本刀**不碰**：仍是调用方显式读数，
  路由层只按给值投递。
- TRACKS TR-WIN 认领：空（前刀「E-0174 消费·game_client 输入环接线」已收
  班）；本刀无他窗撞面（他窗在途=fdf/fields、font、glue/pageflow、
  screenmgr、render/atlas——均不在本刀白名单）。

## 证据契约（消费面全为既有 E-ID）

| 去向 | 证据 | 消费方式（单一源，零复制） |
|---|---|---|
| 页面 TAB 焦点步进 | E-0094④（TAB 双链体级 `window::dispatch`）、E-0117④（修饰键活读）、E-0169⑤（槽67 焦点极性） | `EventRuntime::tab_key` 既有面；读数=`KbdNavInput` 显式给；本层只做「按下→投递 / 重复·释放→注记」 |
| 页面激活链 | E-0094④（press→release→click、跳表激活 type 集、flags 0x40）、E-0101④（槽7）、E-0108④（槽3 键族） | 边沿态本层维护；门判定与激活链**全在** `EventRuntime::return_key/space_key` 内——本层不复制 |
| 页面 ESC | E-0167⑥（键码域 0x200→槽21）、E-0174 D7（键码门 `key_gate` ESC 行） | `key_gate(vk)==ESC_KEY_CODE` 才投递；逐屏分档由 `escape_key` 承载 |
| 会话命令 | E-0094④、E-0213 面②、E-0210（命令码域） | `SourcedInput::from_normalized`→总线/泵既有链（本层只判定 `SessionKey`） |
| 离场链 | E-0177（GOM 触发）、E-0126（SS 退场族）、E-0213 面② | `submit(ExitToMenu)` 单一门（三段原子序在 `GameSession::exit_to_menu`） |
| 焦点效果 | E-0174 D7（WM_ACTIVATE→掩码清零 `DAT_6fbdaa30`／WM_ACTIVATEAPP→空闲门写 `DAT_6fb673ec`／WM_CAPTURECHANGED 守卫==0→掩码清） | `apply_focus(&mut EngineInputState, …)`=三写方首处**可执行**承载（此前只有 `FOCUS_LOSS_EFFECTS` 注记表） |
| 鼠标/滚轮/字符/IME | E-0101⑥（鼠标点击不走 hwnd 解析器，反证） | 注记文案单一源=`source::no_session_note`（本刀把它公开复用，不另写一份） |
| 修饰键 | E-0117④（消费期活读非事件流） | `ModifierProbe` 只镜像进 `InputRouter::modifiers()` 审计快照，**不参任何门序** |

## 边界（勿越）

- **不判相位**：原版「glue 屏按键走页面分发器 / 对局内按键走 MainPanel 命令
  面」的相位门**读点未在库**（U-PHASE）⇒ `RoutePhase` 由调用方显式给。给错
  相位的后果结构化可见（会话相位下 TAB/ESC 变注记），不静默。
- **不造键面/键码**：键面=`evtrt::key_face`（只收 TAB/RETURN/SPACE/ESC）；
  ESC 键码=`key_gate`（D7 表）。两处不一致时注记拒绝，不兜底映射。
- **不复制门/链**：激活门、press→release→click、槽21 分档、离场三段全在
  既有面内执行；本层只按判定投递。
- **不改页面资源/JASS/地图解析/世界模拟**：本刀只触 `window`（只读引用）、
  `game_input`（新模块+两处公开面）、`input_ring`（排空访问器）、`glue`
  事件路由（只读消费 `evtrt` 公开 API）+ 测试。
- **不宣称可玩**：路由面只把输入送到既有消费方，零世界行为增量。

## 落码面

1. `crates/war3/src/game_input/route.rs`（新，约 640 行含测试）
   - `RoutePhase`/`RouteContext`（相位+激活门+TAB 读数+槽21 分流态）；
   - `Routed` 九去向（`PageFocusStep`/`Staged`/`PageActivate`/`PageEscape`/
     `SessionKey`/`Exit`/`Focus`/`Noted`/`Rejected`）+ `RouteReject` 三拒因；
   - `InputRouter`（页面相位激活边沿态 `[Return,Space]`+修饰键审计快照+
     journal，序号单调）；
   - 投递面：`apply_page`/`apply_focus`/`apply_exit`（离场链三段标签
     `EXIT_CHAIN_STAGES`）；
   - 注记文案常量九条（测试钉死，防文案漂移出证据口径）。
2. `crates/war3/src/input_ring.rs`：`drain_entries()`（保留 `NormalizedInput`
   变体面），`drain()` 复基于它（折叠序单一源）。
3. `crates/war3/src/game_input/winit_host.rs`：`drain_page(router, rt, index,
   ctx)`——页面相位排空路（**与 `frame()` 互斥**：同一条环只排空一次）。
4. `crates/war3/src/game_input/source.rs`：`no_session_note` 公开（注记单一
   源，路由层复用）。
5. `crates/war3/tests/input_route_e0094_e0174_e0117.rs`（新，10 测）：
   winit Tab→环→页排空→焦点迁移；Enter 边沿链→槽7→槽3→延迟切屏字段；
   激活门拦只拦投递不改判定；ESC 键码门→Options 槽21 执行面；焦点三写方落
   引擎状态；鼠标/滚轮零伪造命令；**记录后端等价**（`engine_input_wndproc`
   环→`normalize_ring`/`ring_key` ↔ winit 宿主构造器 逐字段同值+同去向）；
   会话相位 TAB/ESC 注记 + Space 命令对（真档 Booty Bay）+ 关闭→离场三段→
   重复关闭结构化拒绝；SC_CLOSE 同归离场；journal 保序同源。

## 真机运行期差异登记（不猜面台账，全部**未**以 headless 替代）

| 编号 | 差异/空洞 | 本刀处置 |
|---|---|---|
| U-PHASE | 相位门读点（哪个全局/屏字段决定按键进页面分发器还是命令面）未证 | 相位=调用方显式输入；不猜读点 |
| U-REPEAT-TAB | `WM_KEYDOWN` 自动重复对 TAB 步进的语义未证（E-0094④ 只证单次分发序） | 重复**不步进**+注记（模型边界，非原版断言） |
| U-REPEAT-ACT | 激活键重复键在原版分发器逐消息处理未证 | 与 `GameInputPump` 同款：无 release 不构成新激活 |
| U-ESC-EDGE | ESC 在 KEYDOWN 还是 KEYUP 面路由未证（E-0167⑥ 只证键码域与槽21） | 按 KEYDOWN 侧；释放/重复=注记 |
| U-ESC-LINK | D7 键码门输出 `0x200` → glue 帧族键通道 `0x40060064` 的**物理接线**未证 | 同值域接续（`key_gate==ESC_KEY_CODE`），命中投递、不命中注记，不加第二张映射表 |
| U-FOCUS-WINIT | 焦点三效果是**引擎输入状态**（Win32 环域）写方；winit 宿主域无同一状态实例 | `apply_focus` 只在调用方持有 `EngineInputState` 处执行；winit 路径保留效果判定（审计可见）无写入。两路径是否等价=**他机验收项**（只读探针通道，本机不跑 war3.exe） |
| U-CLOSE-SYS | SC_CLOSE 与 WM_CLOSE 是否共用同一退出决策未证 | 同归 `Routed::Exit`（`sys` 区分）、`apply_exit` 同门 |
| U-WIN32RING | `Win32Ring` 来源的运行期采集接线（真 wndproc 实窗）未证 | 仍归 TR-HARNESS/他机；本刀只做**记录后端离线等价**（`engine_input_wndproc` 记录 IO 驱动） |

上述八项**一律不写"已还原"**：路由层对每一项都以「结构化注记/显式输入」
承载，真机读数到位后只需替换读数来源，不改判定表形状。

## 未决项（留给归属窗，不在本刀）

- 相位门读点取证（新 REA job 候选，属取证窗）；
- 列表步行帧焦点联动宿主（evtrt 沿留②）——本层只承载 `ListStep` 序；
- Space keydown→槽3 上游接线（evtrt 沿留③）——本层以 release 投递；
- MainMenu 槽21 四路分流宿主态（`+0x5d8`/栈尾值）仍是调用方读数。

## 验证结果

见提交说明与 `docs/TRACKS.md` TR-WIN 行（隔离工作树 `war3rs-wt-route`
@HEAD+本刀文件，`CARGO_TARGET_DIR=target-route`；共享树另窗在途改动不入）。

### 提交与复验（2026-11-16，提交 `6b4b0c11`，基 `8f6228f1`）

- 提交：11 文件（本刀 6 代码/测试 + 2 证据档 + 1 任务记录 + EVIDENCE/TRACKS
  各走 `PATH=BLOB` 直造通道），`git show --stat` 回读 files changed=11。
  区间核对：`git diff 4f239c9e 8f6228f1` 对本刀六个代码/测试文件零改动，
  故隔离树结论对提交基线等价。
- **提交字节复验**（工作树重置到 `6b4b0c11` 后重跑，非隔离树旧字节）：
  `--lib game_input::route` 8/8；九个邻域套件 115 例全绿
  （input_route 10 / game_input 23 / ctrlrt_kbdnav 19 / input_cmdqueue 18 /
  window_input_wndproc 15 / input_stamped_tickread 11 / window_pump_backend 8 /
  client_input_winit 7 / input_ring 4）。
- **全量** `./war3rs.ps1 test`（=`cargo test --workspace`，无 `--no-fail-fast`）
  → 在首个红目标 `game_host_chain_e0212_e0209` 停（2 例 `AdapterUnavailable`：
  wgpu 取不到 WARP/DX12 适配器＝本机环境）。同树加 `--no-fail-fast` 取全景：
  **200 目标 / 1915 过 / 7 挂**＝既有基线 6（`game_host_chain` 2 环境、
  `render_e0135` 3 白名单、`runtime_assembly_e0231` 1 既有）+ 1 例
  `objdb_e0229::effective_missing_and_failure_paths`（`MapArchive::open`
  UnexpectedEof；单独复跑 4/4 绿＝该套件临时容器按 pid 命名、同进程多线程
  仍撞名的**既有 flake**，与本刀零交集）。本刀零新增红。
- `cargo fmt --check -p war3`：报红文件全属他窗（`game_hud`/`hudframes/slot3_events`/
  `glue/pageface`·`pageflow`/`world_state`·`world_order`/`p1_page_flow_state` 等），
  **本刀六个文件均不在列**。
