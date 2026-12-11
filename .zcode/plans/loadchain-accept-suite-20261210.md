# 任务档：E-0338 载图正式入口验收窗·套件侧（loadchain_e0338 --test 档）

- 日期：2026-12-10。提交：`9325e06e`（提交后复跑 10/10 绿）。
- **并行窗协调（重要）**：本任务存在并行双开窗——lib 侧 UI 点击链验收用例由并行窗
  认领（`menuflow.rs` tests 模块在途，任务档 `.zcode/plans/loadchain-accept-20261210.md`，
  其认领面＝menuflow.rs＋EVIDENCE E-0338 行＋TRACKS ⑧尾）。本窗取互补面＝--test 档
  套件增补（彼窗 lib-test 档在 scrollbar.rs 修复落库前不可编译运行，本窗面当时唯一
  可跑）。两窗文件级零交叠；e0338.md 验收注记本窗先落、互补说明已注记并行窗认领。

## 目标与基线

从产品已有本地地图启动入口（`MenuRuntime::loading_request_chain`，两生产调用点
Skirmish Play 臂 runtime.rs:1805／LAN StartGame 臂 :2529）推进到已证实的加载与
开战交接，补足跨模块回归。开工基线 HEAD `6234b74a`（会话中他窗推进至 `937108e2`，
本窗提交时重核基点未覆盖对方提交）；E-0338 消费实现 20d1a27d 已入库＝派发前置满足。

基准哈希（本机 testdata 实测，与 EVIDENCE 一致）：War3.exe
`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；Game.dll
`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。

## 证据 ID 与依赖（零新 REA job）

E-0338（e0338.md G1–G4；取证窗 ac5cb065）、E-0229 面2⑤⑦⑧、E-0231 事实B、E-0271
槽3 分支、E-0316 C5＋E-0321 C1（旗标打包）、E-0287 EV2 事实⑫（带门）、E-0238⑦
（+0x1f4=[+0x610]）。摘要 `evidence/summaries/e0338-loadchain.txt`（calls=31 err=0
复读）。产品依赖＝已落库 `glue/session_channel.rs`＋`game_session/loadchain.rs`＋
`glue/loadingpump.rs`＋`game_session::{LoadSession,PlayRequest}`＋`world_entry::WorldEntryChain`。

## 实现范围（V1–V10，套件 7→10 向量）

1. `formal_entry_gamestart_dispatch_and_station_domain`：键站适用域分域（发送形 7/
   注册形 1＝0x6f2859ae→FUN_6f2856d0/移除形 2＝0x6f2d58ba·0x6f2d71ab）＋单一键源
   三面对合（pump 键≡通道注册键≡桶 62）＋入口产出（布防旗）→尾面板布防→槽55 完成
   尾显式通知→通道派发单命中启动体 0x6f2848d0＋键域隔离（就绪门键 0x40090081→
   FUN_6f2847f0，E-0231 事实B）＋case1 注销不产生 GameStart 通知。
2. `formal_entry_readiness_gate_both_sides_cross_module`：就绪门两侧（正常侧建带＋
   就绪观察者＋就绪路落地＋执行体 RegularMap；存档局侧结构化拒绝＋SavedGame 不调
   装载核）；门位三常量同值 0x200 异域注记（请求 +0xc 装载门位 vs +0xa0 存档局位）。
3. `formal_entry_play_handover_to_world_chain_corpus`（语料门）：交接载荷形→
   `from_play_request`→`run`→Started(origin=MenuPlay gate_bit=true)→hud=Booty Bay→
   `WorldEntryChain::begin_world`（全门放行宿主）→`ChainPhase::WorldInitialized`
   （BootyBay 临时档提取，menuflow 接缝回归同法；seq 唯一防并行互踩）。

记账口径：静态调用形状（V1/键站域）与产品 headless 观察（game_client_menu bin 通道
既有回归）分开登记；测试从入口产出契约推进，不绕过入口重造内部调用。

## 验证结果（实际输出；全量未跑——多窗口令）

- `cargo test -p war3 --test loadchain_e0338`：**10 passed; 0 failed**（提交后复跑同绿）。
- 同域回归 `cargo test -p war3 --test game_client_menu`：**11 passed; 0 failed**（产品
  headless 菜单通道）。
- `cargo check -p war3`：Finished 干净（29 条既有 warning，零 error）。
- `rustfmt` 本文件收敛干净（含既有导入序规整，语义零改动；行尾纯 LF 保持）。
- `cargo test -p war3 --lib`（正式入口 UI 链既有回归所在档）：**编译失败＝他窗
  `textarea/scrollbar.rs:262` `super::anchors` 路径错**（b1610eaa 挡路面；本窗开工时
  已在库，会话末该窗修复在途未落）——归该窗，本窗不碰；menuflow lib 正式入口回归
  本次未能执行，待挡路面落库后由并行窗/后续窗补跑。
- `cargo test -p war3 --test game_client_entry`：**4 passed; 4 failed**——失败＝环境级
  读数交付（非本窗改动所致：该目标不含本窗文件；失败点 `booty_path` →
  game_client_entry.rs:55 `std::fs::write` code 5 PermissionDenied）：
  - 定性：**rust 进程写 `%TEMP%` 根目录一律 code 5**（独立 .local 探针复现；子目录写、
    python、bash 写均不受限；换全新 TEMP 目录、重编该测试目标均复现；Defender 服务
    0x800106ba 已死、RTP=False＝非 Defender）；同写法 2026-12-10 00:51 前成功
    （残留 booty 文件 mtime 为证），此间机器环境漂移。受影响面＝一切写 temp 根的
    rust 测试（e0211/camera_state 等套件残留文件显示同类写法）。
  - 处置建议（归归属窗/环境窗）：booty_path 改子目录写（本窗套件 handover 向量同款
    已绿可作先例）或机器侧排查策略；探针留在 `.local/e0338-acc/probe/` 可复跑。

## 改动范围

- `crates/war3/tests/loadchain_e0338.rs`（+334/−8：三向量＋头注验收批段＋rustfmt 规整）
- `docs/evidence/e0338.md`（验收注记节＋17 行）
- 本任务档（未提交，沿 `.zcode/plans/` 本地档惯例）。提交经 `window_stage.py commit`
  临时 index（9325e06e，files changed=2 回读核对）。

## 未决与沿留

- e0338.md 未决 1（通道接口 vt 实现体＋TLS 身份）/5（MM case0x16 fire 站）/8（跨线程
  时序）不建模不猜；+0x610 载荷＝显式输入（生产接线沿留）。
- 槽55 完成尾触发分支（slot55 体何支进尾段）沿留＝E-0124/E-0165 消费面。
- 本注记＝headless 工程验证口径；**原版一致性验收未做**（EVIDENCE 状态行口径不变，
  E-0338 状态列不动）。
- TRACKS ⑧尾与 EVIDENCE E-0338 行登记＝并行窗认领面，本窗未动（认领协调见档首）。
