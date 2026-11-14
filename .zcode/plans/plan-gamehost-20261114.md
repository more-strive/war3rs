# 集成宿主班台账 2026-11-14（game_host：菜单→装载→会话→HUD→退出装配）

任务书（用户直派）：把现有分散测试链装配到自产程序——已支持菜单动作→地图装载→
GameSession→HUD GPU 呈现→退出返回。性质=**结构级集成，不宣称真实对局；不注入
LiveObservation、不编造世界状态**。步骤=①审计四接缝 ②Play 字段证据面
③最小宿主状态与资源生命周期契约 ④独立宿主模块（会话持有/HUD 绘制/退出清理）
⑤资产域与纹理缓存失效边界 ⑥未支持分支结构化失败不假成功。
代码归属：独立宿主模块与集成测试归本窗；**menu_preview.rs、Cargo.toml、lib.rs
仅提交接线请求（见下节），由集成窗口执行**；不修改世界、脚本、对象库、
GpuUiRenderer 核心（本班零改动 lib/src——纯新增 tests 域两文件）。

## ① 接缝审计结论（2026-11-14 本窗，只读侦查+一手核读）

- **menu_preview**（`src/bin/menu_preview.rs` 1602 行，CODE_AUDIT:40 黑盒约束：
  拆分须逐字节等价/新职责入子目录/preview_runtime 装配序注释同步义务）：
  装载接缝=`pump_batch` 的 `DelayedWrite{screen:2, value:1}`→**LOADING-SKIP
  边沿**（L711-715，E-0121② 载入流自管）；呈现管线通用（`PreviewApp.frame`
  消费 `slots[cur]` DrawList+载荷经 `GpuUiRenderer`）；`tex_cache` 按屏槽
  0..24 惰性上传**永不失效**；未启用 epoch 跨帧缓存（`cache_epoch: None`）；
  与 game_session/game_hud/live_state **零引用**（use 面核读确认）。
- **LoadSession**（`game_session/load.rs`）：`from_play_request(PlayRequest,
  LoadPolicy)→run()` 全链；`StartOutcome` 四态结构化（Started/
  BranchRejected/Unsupported/Failed）；gate_bit=false→Unsupported（安装根
  探测支 FUN_6f76ed90，E-0229⑤/E-0212 锚①）；失败保留到失败点为止的
  转换记录（锚③弃装=无部分残留）。
- **HudRuntime**（`game_hud.rs`）：`bind(&GameSession, HudAssetContext)`——
  安装资源域（Game.dll+四 MPQ+27 FDF）与会话数据面**分立**；
  `first_frame()` 幂等可重复（BackToGlue 后 ctor 四帧照发=库内已知口径）；
  `read_texture_bytes`=渲染消费面；**纹理→GPU 桥接全在调用方**（本宿主承载）。
- **GameInput**（`game_input.rs`）：`GameInputPump::feed(&mut GameSession,
  InputEvent)→CommandRecord`（E-0094④ press→release→click 激活链+E-0213
  面② 暂停命令对）；src 内此前**零程序级消费者**（唯一=测试）——本宿主
  成为其首个程序级消费面。
- **live_state 纪律**：HeadlessSelf 一票否决（E-0206 断点纪律+E-0104 环判据
  证伪）；宿主侧结论=**不提供任何注入面**（无 advance_to_live 调用路径），
  会话停 WaitWorld 即本机上限。

## ② Play 请求字段证据面（哪些已证/哪些调用方显式供给）

- **已证**（E-0229 面2 ⑤，单一源=`glue::cases` 第十三面）：`map_path`=请求对象
  `+0x14` 路径缓冲（cap 0x104，来源 `FUN_6f29be90`）；`flags` 位 0x200=装载
  门位（`PLAY_REQUEST_GATE_BIT`≡`SESSION_GATE_BIT` 编译期互证钉死）。
- **调用方显式供给**（无证据不猜）：具体地图路径**值**（选图 UI 态=菜单域，
  bin 现无选图 UI——首版接线以显式路径承载）；`LoadPolicy`（产品面，
  `DEFAULT_BASE_FILES` 产品决策在档）。
- **未证不建模**：引擎 9 参中其余 7 参（`PLAY_REQUEST_FIELDS` 表在 cases
  不复制）；`param_3`(+0xc)≠旗标打包器产物(+0x10)——两域同名「旗标」不同源。

## ③ 最小宿主状态与资源生命周期契约（实现=tests/game_host/game_host.rs 模块头）

- 相位 `Menu↔InGame` 二态；InGame 覆盖会话 Loading..BackToGlue 全程
  （退出后持至 resume_menu，期间 HUD 帧仍可产）。
- HUD 生命周期=会话绑定：begin_play 成功→bind；resume_menu→HUD 运行时+
  纹理缓存+会话**整体释放**（E-0177 `SetScreen(2)` 收尾段的宿主级镜像；
  库内无「会话结束→卸载 HUD」面，宿主自管）。
- 纹理缓存失效边界=**表恒等**：帧纹理表与缓存键序恒等→复用（重复帧零重建，
  测试①正向验证）；表变/缓存空（新会话/释放后）→全量重建+`epoch+1`（单调
  不重置）。菜单资产域（menu_preview tex_cache 按屏槽）与 HUD 域（本缓存）
  **零共享**；接线侧若启用 GpuUiRenderer 跨帧缓存，跨域换表须
  `set_texture_epoch`（现 bin 未启用=无既有义务）。
- GPU=惰性 WARP（force_fallback_adapter+DeviceType::Cpu 断言，确定性口径=
  game_hud_render_e0209 先例）；呈现=离屏 `FramePipeline::
  render_list_to_rgba8`，返回 (PresentProof, 像素字节)——像素归调用方做
  逐位恒等/sha256/覆盖断言（机械像素验证）。
- 未支持分支结构化六态：Started/Failed{stage,reason,transitions}/
  Unsupported/BranchRejected/HudBindFailed/Rejected（屏态门
  `FUN_6f0be360(1)` 宿主级建模=非菜单相位不收新 Play）；呈现阻塞
  NoSession/AdapterUnavailable/RenderFailed 同样结构化（事件面
  PresentBlocked 在册）。

## ④ 实现范围

- `crates/war3/tests/game_host/game_host.rs`（新增，702 行，其中档头契约文档
  约 150 行）：GameHost 完整承载（上节契约）+HostEvent 十四变体事件全录
  （机械事件验证面）。落位 tests 域=归属约束的直接产物（lib.rs 不可触→
  模块经 `#[path]` 入测试 crate 编译验证；`war3::` 前缀测试 crate 直用）。
  行数规范评估（PROJECT.md >500 优先评估拆分）：单一宿主生命周期职责内聚，
  晋升 src/ 时若集成窗口需要可按 事件域/GPU 域 拆子模块（接线请求注记）。
- `crates/war3/tests/game_host_chain_e0212_e0209.rs`（新增，686 行）四测：
  ①全链（BootyBay 全政策：门位清位先验 Unsupported→正链 Started@WaitWorld
  →**不注入 Live 机械断言**〔live_entry None/相位恒 WaitWorld〕→HUD 首帧
  emission 四帧+表恒等复用→Return press→release=Pause〔泵进会话〕→呈现×2
  逐位恒等→ExitToMenu 三段→重复退出 Rejected→resume_menu 释放报告→
  Menu 态全 None/Err 面→事件序断言）②重复进入（Booty→DotA 两轮全周期：
  轮间缓存空/重建 2/epoch 2/sessions_total 2/两轮 released_textures 对账）
  ③失败与未支持七面（缺图 Locate/Replay 分流/Idle 空路径/.w3n 战役/空安装根
  HudBindFailed 弃会话/对局域重复 Play 屏态门拒/未 resume 拒——全部结构化+
  宿主零残留）④双路径逐位恒等（DotA 14 quads 语料钉值+coverage 38526 回填；
  宿主离屏==GpuUiRenderer 直绘）。
- 零 lib/src 改动；零新依赖；零 unsafe。

## ⑤ 接线请求（集成窗口执行——本窗未动这三文件）

1. **menu_preview.rs**（`pump_batch` L711-715 LOADING-SKIP 边沿）：
   - 边沿替换为宿主接入：`DelayedWrite{2,1}`→构造 `PlayRequest{map_path,
     flags: PLAY_REQUEST_GATE_BIT}`→`host.menu_loading_edge(map_path, policy)`；
     地图路径首版建议以 `--map <path>` CLI 参数承载（bin 现无选图 UI；选图
     屏归后续菜单域刀）；Started→app 级相位 InGame，失败/未支持→既有结构化
     行打印+留菜单。
   - 阶段状态机：`Preview` 增 app 级相位（Menu/InGame）；InGame 期
     `PreviewApp.frame()` 改消费宿主帧（host 呈现或 host DrawList+载荷经
     tex_cache 旁路槽——HUD 表不入屏槽 0..24）；HUD 域纹理缓存失效边界=
     host.texture_epoch（若届时启用跨帧 bind 缓存须 set_texture_epoch）。
   - 退出返回：ESC 域属 UI 不进 submit（game_input 边界在库）；对局退出边沿
     →`host.submit(ExitToMenu)`→`host.resume_menu()`→`switch_with_audio(2)`
     回主菜单（BackToGlue 投影=屏 2，两屏已构建）。
   - 约束（CODE_AUDIT:40+preview_pack）：新职责入 `bin/menu_preview/` 子目录
     不 append 单文件；preview_pack **双跑 stdout 逐字节相等**断言——新阶段
     结构化行须确定性（时间/适配器噪声行禁入 stdout，探针走 stderr 或固定值）；
     `tests/preview_runtime_e0008_e0094.rs` 装配序复刻注释同步。
2. **lib.rs**：晋升 `tests/game_host/game_host.rs`→`src/game_host.rs` 后加
   `#[cfg(feature = "render")] pub mod game_host;`（game_hud 同门——宿主依赖
   game_hud+render 面）；**路径前缀 `war3::`→`crate::` 机械改写**（crate 自名
   路径在 lib 内不可用——本窗实测 E0433）；本套件 `#[path]` include 相应改
   `use war3::game_host`（或保留 tests 副本走 lib 面双编译——建议改 lib 面
   单源）。晋升后宿主即对 menu_preview 可见。
3. **Cargo.toml**：无必改（本班测试走默认 render 门自动发现；宿主零新依赖、
   晋升亦无新依赖）。
4. 可选后续（非本链阻塞）：AudioDirector.session_present 承载会话在场
   （E-0129 交接面，bin 已有字段）；Live 观测注入=他机/用户通道（本机禁跑
   在档），宿主永无注入面。

## 未决项

- 选图 UI 态（Skirmish 地图列表→路径值）未落码——菜单域屏幕刀；首版接线以
  显式路径承载（见接线请求 1）。
- HUD 帧循环=重放式（同相位快照幂等），无逐帧动画/运行期数值面
  （game_hud 未决①②在册，归 E-0193 惰建编排面/数值面刀）。
- Ending 动态发射在链内的呈现差=发射集成员表+显示位（0 quads 归因=
  DialogBackdrop/ControlBackdrop 写方未证，game_hud 未决②沿留）。
- Live 观测：本机禁跑=明确阻塞（他机/用户通道）；宿主无注入面（设计即纪律）。

## 验证

- 新套件 `game_host_chain_e0212_e0209` **4/4**（WARP 配方=PATH 剥 Windows Kits
  后实跑；未剥=适配器 NotFound 环境族——呈现面走结构化 AdapterUnavailable/
  skip-with-reason 不假成功，配方记忆在档）：
  - 机械像素钉值（双 run 逐位恒等前提下）：quads=14 textures=4
    **coverage=38526** sha256=104ac15ea872b52149be48e42dd449fbd723854ef
    022889af2e4fe89e08dd272（Booty/DotA **同值**=HUD 发射集地图无关的实测
    确认；quads=14 与 game_hud_render_e0209 语料钉值同源；coverage 为本窗
    WARP 在场回填钉值，④已断言）。
  - 宿主离屏==GpuUiRenderer 直绘**逐位恒等**（④）；双 run 逐位恒等（①）。
  - 机械事件验证：HostEvent 全录序断言（edge→started→hud-bound→hud-frame→
    exit→resumed；presented×2）。
- rustfmt 触及文件 clean；`cargo check --test game_host_chain_e0212_e0209`
  零错零警。
- 全量 `cargo test --workspace --no-fail-fast`（WARP 配方；日志
  D:\Temp\gamehost-full-test.log）：**149 套件=148 ok/1 FAILED，合计 1351 过**；
  唯一红=`baseline_corpus_audit_e0130`（散文件 36→33 语料漂移——**在档既有红**，
  2026-11-14 已登记归 E-0130 重登记循环，勿抢改常量；非本窗面）；render_e0135
  在 WARP 配方下 8/8 转绿（配方记忆在档）——**红集=基线红（e0130+
  render_e0135×3 白名单）的真子集，零新红**；本班套件含于全量 4/4。
