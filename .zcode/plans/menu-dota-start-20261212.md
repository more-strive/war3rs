# DOTA-START-W 任务记录（2026-12-12，菜单台账 R202）

## 目标

用户报障原话：「点击dota的开始游戏，没有倒计时，倒计时结束没有出现游戏界面的loading页，也没有进入游戏」。
本窗＝对发布包（`dist/game-client`，源提交 `afedef6d`）机械复现→定因→按在库证据修可证部分；倒计时等证据空洞面只登记移交，不猜造。

## 开工对账

- 基准哈希动前 certutil 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- HEAD `afedef6d`（本机领先 origin/main `e14153d3`，fetch 后远端无新提交）；菜单台账末节实读 R201＝顺延取 R202（收班前重读）。
- `git status` 他窗在途件：`render/frameui/walk.rs`、`render/mod.rs`（rustfmt 残留形）、`script_runtime/tick_exec/state.rs`、`audio/sm_console.rs`、`tests/audio_sm_console_e0279.rs`（音频窗在途域）、`plan-sess_30216a08` 会话件、`poltest-d9f2a.ps1`——零触碰零卷入。
- 零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读（像素只做数值统计）、零 unicorn/执行台。

## 复现（本机自产程序 game_client，离屏驱动）

`.local/pkg-r171-20261210/drive_a.py` 配方（窗口 y=-30000 离屏；800×600 设计坐标投点）对
`dist/game-client/game_client.exe` 走 主菜单→局域网→(输入玩家名)→创建游戏→Play→大厅→StartGameButton。
产物 `.local/dota-start-20261212/lan-a.log`（2079 行）＋`lan-a.drive.txt`：

```
MOUSE-CLICK-FIRED screen=11 case=0x0 btn=0 name=StartGameButton
SCREEN-SWITCHED from=11 to=1 path=lan-chatroom-start
LOADING-BAND host container=LoadingMeleePlayerContainer frame=14 gate=flags=0x1
LOADING-REQUEST-CHAIN map=Maps\DotA v6.83d.w3x flags=0x200 … game_start=armed
PLAY-REQUEST-REGISTERED source=lan-chatroom-start map=Maps\DotA v6.83d.w3x …
REFRESH-FRAME epoch=105 quads=23 textures=3          ← 装载屏只提交 1 帧
SUMMARY presented=1439 elapsed_ms=31824 …
MENU-EXIT outcome=play map=Maps\DotA v6.83d.w3x flags=0x200
MENU-PLAY-HANDOFF map=…\Maps\DotA v6.83d.w3x …
WINDOW-MODE fullscreen=true base=gfx-fullscreen-default-1 sw-fullscreen=false sw-window=false
SESSION-STARTED map=DotA v6.83d players=10 origin=menu-play
… SCENE-ENTITIES placed=5198 … SCRIPT-COMPILE words=1266408 … SCRIPT-MAIN ok code=1 … WORLD-STARTED rate_tier=0
GATE-CLOSED reason=no-open-gate …
MODE windowed=1 fullscreen=true activate-gate=blocked (winit event loop; …)
GPU-FAILED stage=event-loop kind=RecreationAttempt   ← 进程退出码 5
```

## 定因

1. **进不了游戏（根因，纯工程缺陷）**：菜单相位 `menuflow/window.rs:307` 已建 winit `EventLoop`；世界相位
   `bin/game_client/windowed.rs:742` 再建 ⇒ winit 0.30 每进程仅允许一个事件循环，第二次 `build()` 返
   `EventLoopError::RecreationAttempt` ⇒ `GPU-FAILED stage=event-loop` ⇒ 退出码 5。经菜单交接进世界的窗口模式链路
   在真机上此前从未跑通（R185/R190/LMLOAD 的 e2e 均为 lib 内断言，不建窗）。
2. **装载屏零停留**：装载帧泵（`MenuRuntime::pump_loading_tick`／`loading_complete`，E-0271④／EV2 事实⑮ 模型）
   在库内零生产调用点；窗口层 `window/frame.rs` 尾段以 `play_handoff.is_some()` 为菜单相位终止条件 ⇒ 切屏 1 的
   同帧即交接，装载屏只提交 1 帧。
3. **倒计时**：证据空洞（见下节），非实现缺陷可直接修的面。

## 证据 ID 与查库引用（零新 E-ID、零 REA job）

- **E-0338 G2/G3**（装载会话执行链）：7e 键 10 站表；启动体 `FUN_6f2848d0`＝路径门＋SetScreen(1)＋`FUN_6f1c5bb0`
  世界启动；体内自送 7e 站 `0x6f28490e`；G3-4「世界启动/初始化链内联周期性调泵门＝单线程增量帧维持」。
- **E-0271 事实③④＋增补**：CLoading 槽3 三分支（case1 `FUN_6f2d58b0` 预算消费／case2 `FUN_6f2cdba0` 完成体）；
  `remaining=+0x1f0−(now−+0x1ec)`；`arm_wait`；时间源 `FUN_6f154da0`=GetTickCount 毫秒→秒。
- **E-0287 增补二 事实⑫⑬⑮**：`+0x1e4` 三写站＝地图自带装载屏资产在场旗（勘误候选）；槽55 尾
  `FUN_6f30eda0(0x4009007e,1,…)`＝注册带 case 值 1（case1 先注销）；CEventTimer 族六体。
- **E-0238 ①②⑤⑦**：泵门 `FUN_6f2b3590`→泵体 `FUN_6f2b4fd0`；43 站时间片（世界启动链内联）；预算算式
  `clamp(Σ(文本长×0.1)+3.0, ≤300)`；未决⑤运行期时序未验收。
- **E-0165 §B2**：槽55 体 1448B；13 字段绑定表；`+0x1e4` 双分支显隐矩阵。
- **在库 raw 直读（`evidence/raw/out-20261116070630-e0238b-progresswriter-e7h7.json` 的
  `procedure_pseudo_code 0x6f2bd430`，ev_305dd72e…）**：槽55 体首句 `+0x1ec=now`；`+0x1e4` 门＝
  `FUN_6f76e060(0,0,0,…)!=0` 时路径缓冲空→0 否则→1；**预算 `+0x1f0` 只在 `+0x1e4!=0`（自定义装载屏）支内计算**
  （近战支不写＝ctor 清零 0.0）；自定义支三段文本 strlen（2048/13007/97 三缓冲）×0.1+3.0 封顶 300。
- **E-0325 事实⑦**（倒计时网络面在库）：Router 倒计时对 `0x6f8755a0`（`[router+0xe4]<2`→发 0x0A→置 3→发 0x0B）；
  client 收 0x0A→状态 5（`[client+0x80]&0x100000`→`0x6f8649c0(0x1388)` 定时）；收 0x0B→状态 6。
- **E-0139/E-0142**（`devchain::backend::fullscreen_select`）："Gfx Fullscreen" 基值默认 1＋`-window` 覆盖。

## 证据契约（本窗消费面）

| 面 | 契约 | 产品承载 |
|---|---|---|
| 单事件循环 | winit 0.30.13 每进程一 `EventLoop`（库约束，非行为面） | 组合根持唯一循环；菜单相位与世界相位为同一循环内的两个相位 |
| 装载屏在场 | 启动体尾 SetScreen(1) 后世界初始化期间装载屏在场（G3-4 内联泵门帧维持） | 交接在案后菜单窗口继续渲染屏 1，世界装配在此期间执行 |
| `+0x1ec` 写站 | 槽55 体首句 `+0x1ec=now` | 停留泵首帧记时刻（墙钟秒，与 `now` 同域） |
| case1 | GameStart `0x4009007e` 到达（启动体尾自送）：注销→预算消费→`remaining>0 ∧ [+0x1e4]!=0 ∧ 会话装载中`→起 tag2 定时；否则立即完成体 | 停留泵首帧执行一次 `pump_loading_tick(now, !world_ready, 0)` |
| case2 | 预算定时器到期→完成体 | 每帧检查 `budget_timer.deadline<=now`→`budget_timer_expired` |
| 窗口模式 | E-0012/E-0139：窗口/全屏启动时一次选定，菜单与对局同窗同模式 | 菜单窗口相位交接 ⇒ 世界沿用同一窗口（窗口化）；`--fullscreen` 显式仍走选择器全屏支 |

**读法声明（保守合取，不冒充已证）**：「装载屏何时拆除」的触发条件静态证据未给（E-0238 未决⑤／E-0338 未决8＝运行期
时序）。本窗承载＝世界装配完成即交接；**不加任何人为最短停留**。预算等待臂只约束进度条走满时长。

## 未决项／沿留移交（本窗不落码）

1. **倒计时 UI 面（证据空洞→待取证）**：在库仅网络层 0x0A/0x0B 与状态 5/6。缺：①Router 倒计时对 `0x6f8755a0`
   的分支结构（0x0A/0x0B 是否同体连发、中间 `vt+0x4c` 回调与 `0x6f86e3f0([+0x1f4])` 语义）；②`[client+0x80]&0x100000`
   旗语义与 `0x6f8649c0(5000ms)` 定时器的消费方；③倒计时显示面（所在屏/帧名/文本键/取消钮/数字帧）——FDF/资源面
   零证据；④host 本机 client 的倒计时呈现路径。归取证窗按「查库→投 job→登记」。
2. **`+0x1e4` 生产输入**：值源＝地图元数据装载屏路径非空（w3i `+0x44c` 串，语料锚 DotA 实读 `LoadingScreen.mdx`；
   引擎写方链 `FUN_6f76e060`→0x104 缓冲体级未逐）。本窗 `loading_active` 沿用 rt 既有值（未接）。
3. **预算文本源**（三段装载文本：2048/13007/97 缓冲的取串链）与近战支预算=0 的支路：沿留（既有「文本源沿留」项）。
4. **装载屏呈现内容**：本机装载屏首帧 `quads=23 textures=3`（自定义装载屏背景/标题/正文/进度条值→画面接线面）。
5. **装载屏拆除条件**（运行期时序，他机）与原版各站耗时分布（E-0238 未决⑤）。
6. **装载与世界装配串行化**：本窗世界装配在装载屏在场期同步执行（装配期间不重绘）；原版＝世界初始化链内联泵门逐站重绘。

## 实现范围

库（`crates/war3/src/menuflow/`）：

- `loading_hold.rs`（新）——`LoadingHold` 停留泵：首帧 `+0x1ec` 写站→case1 预算消费一次（GameStart 到达形）→
  每帧 tag2 定时到期检查→case2 完成体；`MenuRuntime::loading_hold_on_screen`；3 单测。
- `runtime/loading.rs`——新增 `loading_budget_timer_expired`（到期 thunk 增量结构化行）。
- `window.rs`——`MenuApp` 增 `hosted`/`handoff_hold`/`world_ready`/`loading_hold`/`last_hold_step`；`FrameExit`＋
  `frame_exit_decision`；汇总行抽 `print_window_summary`／`print_menu_exit_play`；`run_windowed`（自建循环的非托管形）
  行为与输出面不变。
- `window/frame.rs`——主帧尾退出判定改走 `frame_exit_decision`；Hold 分支每帧驱动停留泵。
- `window/phase.rs`（新）——`MenuWindowPhase` 托管菜单相位：`ApplicationHandler` 四事件臂原样转发 `MenuApp`；
  交接取走（汇总行＋`MENU-EXIT outcome=play`）／`world_ready`／窗口句柄交出（GFX 释放）／退出码（输出面与
  `run_windowed` 逐行等价）；2 单测。
- `menuflow.rs`——`pub mod loading_hold`、`pub use window::MenuWindowPhase`、`assemble_window_phase`（不建事件循环）。

组合根（`crates/war3/src/bin/game_client/`）：

- `world_build.rs`（新，622 行）——`launch_world`＝原 `real_main` 0b–5 段按行号机械搬出（`.local/dota-start-20261212/
  gen_world_body.py`＋`gen_world_build.py`：函数体零手抄，仅 `return EXIT_X;`→`return Err(EXIT_X);`、
  `Err(code) => return code`→`Err(code)`、选择器实参 `args.sw_window`→`args.sw_window || hosted_window` 三类机械改写）；
  `WorldLaunch` 产物。>500 行评估：世界装配线性单流程沿原段序整段随迁，按段拆函数归后续组织窗。
- `phase.rs`（新）——`PhaseApp`（本进程唯一 `ApplicationHandler`：菜单相位→`about_to_wait` 取交接→同步世界装配→
  放行→复用窗口切世界相位）＋`run_windowed_menu`（本进程唯一一次 `EventLoop::builder().build()`）。
- `windowed.rs`——`WindowSource{Create,Reuse}`；`ClientApp` 复用窗口支（IME 复位到世界窗口原状）；
  `client_app`／`finish_windowed`／`print_windowed_mode`／`window_gpu_failed` 抽出；`run_windowed` 只服务 `--map` 直进。
- `main.rs`（1176→672 行）——`menu_config`／`resolve_handoff`／`print_menu_play_handoff`／`run_headless_menu`／
  `enter_frame_loop`；`real_main` 三入口分派（`--map` 直进／在窗菜单托管／无头菜单）。无头路径与 `--map` 直进路径的
  装配序、结构化行与退出码不变。

行为变化（仅经在窗菜单相位进世界这一条链）：世界相位不再二次建事件循环；装载屏在屏 1 在场至世界装配完成；
世界沿用菜单窗口（窗口化）；`WINDOW-MODE` 行输出面不变（经菜单交接时选择器实参等价 `-window`）。

## 验证结果（实际输出）

- `cargo check -j 2 -p war3 --lib --bin game_client --features render --message-format short`：`exit=0`、零 warning
  （`.local/dota-start-20261212/check-final.txt`；改前基线同形 bin 目标 `exit=0` 零 warning＝`check-baseline.txt`）。
- rustfmt：十个触及文件在临时副本上 `rustfmt --edition 2021 --emit stdout` 比对全 clean（`fmt-check-1.txt`；
  副本法＝把 `mod x;` 行换成同名空内联模块防递归，原树零写入）。
- **未做**（如实）：
  1. 新增单测 5 个（`loading_hold` 3＋`frame_exit_decision` 1＋`window_source` 1）**未执行**，且其 `cfg(test)` 目标
     未经 cargo 编译覆盖（用户令停构建后只跑了不含 `cfg(test)` 的 check）；测试代码逐调用人工核对可见性与
     trait bound（`PartialEq`/`Debug`/`Copy`、NLL 借用）。班中自审改回一处自身错断言（满标度直投计数 0→1）。
  2. 触及域回归套件未跑（`menuflow::` lib、`game_client_entry`、`loadchain_e0338`、`menu_lan_e0325` 等）。
  3. **修复后的「点开始游戏→进游戏」链路未实跑**（没有任何含本修复的 exe 在窗口上跑过）。
  4. 全量未跑（多窗口令 2026-12-05）。
- **运行期未验证风险点**：
  - (a) 同一窗口句柄上重建 wgpu surface（旧 `Instance` 的 surface 落地后在新 `Instance` 上 `create_surface`）——
    既有代码无先例。若实测失败，回退＝`MenuWindowPhase::take_window` 返回 `None`（世界相位自建窗口分支已在）。
  - (b) `about_to_wait` 内同步世界装配阻塞事件循环（复现日志读数：发布包 DotA 装配 <1s）。
  - (c) 装载屏停留时长＝产品世界装配耗时（原版＝原版世界初始化耗时，更久）。

## 构建受阻与副作用（如实；用户令后已停）

- release 构建（与发布包同特性集 `render fontraster win32`）五次尝试均在 `freetype-sys` build script 重跑处失败：
  cargo 环境下 `cl … error D8050 无法执行 c1.dll`；手工复现同环境同命令＝
  `c1: fatal error C1083: 无法打开包括文件 "…\_CL_xxxx": Permission denied`（`build-release-4vv.txt`／`-5bash.txt`）。
- 探针定位（`.local/dota-start-20261212/build_env_probe.py`）：**同一** `build_script_build.exe` 在 `target\` 内原路径
  运行失败、拷到 `D:\Temp` 下运行完全成功；TEMP 位置无关（`D:\Temp` 子目录与 C 盘用户 Temp 子目录均同样失败）
  ⇒ 拦截按可执行文件路径（`target\` 下）生效，属本机环境现象（与在册「target 内禁执行测试 exe／新编 rust exe
  写盘受限」同族，成因未定，不归因）。
- **副作用（须告知后续出包窗）**：首次失败尝试使 cargo 把 release 构建链上 freetype-sys→freetype→war3 四个指纹文件
  置 dirty（0 字节，2026-12-12 10:49）：`build/freetype-sys/df1ddeb86fa63155/fingerprint/run-build-script-build-script-build`、
  `build/freetype-sys/7c5d4dc87b00ab09/fingerprint/lib-freetype_sys`、`build/freetype/08ea7c68afa75028/fingerprint/lib-freetype`、
  `build/war3/b3513a8bc515defb/fingerprint/lib-war3`。dirty 原因行＝`the env variable VCINSTALLDIR changed`（首次尝试经
  `.local/split-w-20261211/msvc_cargo.cmd`，该包装设 VCINSTALLDIR，与 12-03 成功记录的 `VCINSTALLDIR=None` 不同）。
  此前出包命中 12-03 缓存、不触发 build script；**此后下一次 release 出包（同特性集）会重跑 freetype-sys build
  script，在当前机器状态下会失败**。debug 侧未受影响（debug freetype-sys 指纹仍 fresh）。恢复路径＝让该 build script
  成功跑一次（出包同环境且 cl 不被拦时），或 `CARGO_TARGET_DIR` 指到 `target\` 之外冷编一次（探针证明不在
  `target\` 下的可执行文件可正常调 cl）——按用户令本窗未再构建。
- 用户令（2026-12-12）：「不要重复打包占内存了」——已停；探针临时目录 `D:\Temp\dota-cl` 已删。

## 交接（后续窗口入口）

1. **实跑验收**（须先解决 release 构建受阻）：离屏驱动配方 `.local/dota-start-20261212/drive_dota.py`（点开始游戏后
   密集截图＋非黑像素/颜色数统计）。验收读数＝日志无 `GPU-FAILED`、出现 `LOADING-HOLD-ENTER`／`PHASE world-assembled`／
   `WINDOW-REUSED`／`PHASE-HANDOFF menu->world`、世界相位出帧至预算、退出码 0。
2. **倒计时 UI 面**：纯取证窗（查库→投 job→登记，见「未决项」1）。
3. **装载屏呈现面**：`+0x1e4` 值源、预算文本源、自定义装载屏背景/标题/正文/进度条值→画面（见「未决项」2–4）。
