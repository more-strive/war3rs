# 运行宿主班台账 2026-11-14（runtime_host：game_host 晋升正式模块+世界接缝预留）

任务书（用户直派）：把 `tests/game_host/` 中的结构级宿主整理成可被正式程序
消费的运行宿主。工作内容=①状态与资源生命周期抽到 `src/runtime_host.rs`
②保留 Menu/InGame、HUD 绑定、纹理 epoch、退出回收、结构化错误 ③预留
`WorldRuntime`/`TickConsumer` 接口（不实现世界模拟）④支持重复进入/失败回
Menu/退出后资源释放 ⑤现有 game_host 测试改为消费正式模块 ⑥不把 WaitWorld
伪装成 Live ⑦不改 menu_preview，向集成窗口提交明确接线点。允许文件=新增
`crates/war3/src/runtime_host.rs`+新增/迁移 tests+`tests/game_host/game_host.rs`
只做适配；lib.rs/Cargo.toml/menu_preview.rs 归集成窗口。交付边界=自产运行
入口能真实装配「菜单→会话→HUD→退出」，仍明确标注结构级。

## 查库面（先查库后动刀；命中即引用，零新 REA job）

- **E-0212**（装载序全链与失败面）/ **E-0209**（HUD 帧族 39 类绑定）/
  **E-0216**（呈现环参照口径）/ **E-0229**（Skirmish Play→启动体静态链，
  面2 ⑤/⑧）/ **E-0177**（离场链 GOM→结算屏→回主菜单）/ **E-0121**（菜单
  装载边沿）——六面均为 d27a5aed 宿主装配班已消费面，索引行核对在位，
  本班原样继承（模块档头证据链节逐条保留）。
- **E-0231 台账沿留**：世界推进本体=「新取证面 GameTick 消费方」未开——
  世界接缝据此定级为**预留面**（零原版语义承载），不得借接缝编造世界
  行为或 tick 语义。
- 接口审计（tests/game_host/game_host.rs @ d27a5aed，702 行全读）：
  GameHost/HostPhase/HostEvent×14/HostStartResult 六态/HostPresentError/
  PresentProof/ResumeMenuReport/HudTextureEntry/GpuDomain——行为面全部
  保留；本班只晋升+扩接缝。

## 实现范围

- **`crates/war3/src/runtime_host.rs`（新增，~880 行）**：宿主唯一源。
  原 d27a5aed 模块逐段晋升（行为/API/验收面零语义改动），新增：
  - **世界接缝预留面**：`WorldRuntime`（`tick(&mut self, &HudSnapshot) ->
    TickOutcome`）/`TickConsumer`（`consume(&mut self, &TickRecord)`）两
    trait + `TickOutcome{Advanced,Idle,Blocked(String)}`（实现方自述，宿主
    只记账不解释）+`TickRecord{tick,phase,outcome}`+`WorldTickError{NotInGame,
    NoWorld,SessionExited}`。**库不随附任何世界实现**。
  - 宿主面：`attach_world`/`attach_tick_consumer`（后到覆盖）/`world_attached`
    /`world_ticks`（跨会话单调=审计面）/`world_tick`——**恒不触碰会话相位
    机**（不调 `advance_to_live`/`submit`、不写相位），`TickRecord::phase`
    逐 tick 落档=「WaitWorld 不被 tick 伪装成 Live」机械审计面。
  - 生命周期扩展：世界域随 `resume_menu` 与会话/HUD/纹理整体释放
    （`ResumeMenuReport.world_released`）；`HostEvent` 增 `WorldTick`/
    `WorldBlocked` 两变体（十六变体）。
  - 档头重写：晋升与落位声明（lib.rs 未接线+E0433 前缀改写预告）/世界
    接缝节（证据状态+Live 纪律：HeadlessSelf 一票否决→自建世界模型永非
    合法 Live 观测来源）/拆分评估注记（>500 行单一职责内聚，事件域/GPU
    域/世界域拆分选项留集成窗口）。
- **`crates/war3/tests/game_host/game_host.rs`（适配层，702→18 行）**：
  `#[path = "../../src/runtime_host.rs"] pub mod runtime_host;`+全量
  re-export——既有套件零语义改动消费正式模块；零行为零契约（全在正式
  模块档头）。
- **`crates/war3/tests/game_host_chain_e0212_e0209.rs`（适配+增测）**：
  header 增晋升注记+验收面 6；label() 增 `world-tick`/`world-blocked` 两臂；
  新增第五测 `world_seam_reserved_ticks_never_disguise_live`（伪实现仅验证
  接缝行为）：Menu 相位门拒绝（含已接入仍拒）→Booty Bay 入局→三 tick
  （记账序 1..=3+结果透传 Advanced/Idle/Blocked+消费方同序+**逐 tick
  phase==WaitWorld**+live_entry None）→退出后 SessionExited→收尾
  world_released+tick 计数跨收尾单调→二轮进入不接世界=NoWorld（三错误
  变体全覆盖）→事件序断言。
- 零 lib.rs/Cargo.toml/menu_preview.rs 改动（归属约束）；零新依赖；零 unsafe。

## 接线请求（集成窗口执行——本班未动这三文件；取代
## plan-gamehost-20261114.md §⑤-2 晋升条目，模块名定案 runtime_host）

1. **lib.rs**（一行，按字母序插 `pub mod rtti;` 与 `pub mod save;` 之间）：
   ```rust
   #[cfg(feature = "render")]
   pub mod runtime_host;
   ```
   同步机械改写 `src/runtime_host.rs` 内 11 处 `use war3::` → `use crate::`
   （crate 自名路径在 lib 内不可用，E0433 实测，d27a5aed 台账在案）。
2. **tests/game_host/game_host.rs**（接线后二选一，推荐 b）：
   a. 一行改 `pub use war3::runtime_host::*;`（保留适配层）；
   b. 删除本文件，`game_host_chain` 套件 `mod game_host;` 连同 `use
      game_host::…` 改 `use war3::runtime_host::…`——单源不再 `#[path]`
      双编译。
3. **Cargo.toml**：默认构建无必改（render 在 default）。卫生项可选：
   `[[test]] name = "game_host_chain_e0212_e0209" required-features = ["render"]`
   （--no-default-features 门纪律，仿 game_hud_e0209 行）。
4. **menu_preview.rs**（原 plan-gamehost §⑤-1 全条目继续有效，指向更新为
   本模块）：装载边沿 `DelayedWrite{2,1}`→`runtime_host::GameHost::
   menu_loading_edge`（`--map <path>` CLI 承载）；app 级相位 Menu/InGame；
   InGame 期消费宿主帧（HUD 表不入屏槽 0..24；跨帧 bind 缓存启用须
   `set_texture_epoch`）；退出边沿→`submit(ExitToMenu)`→`resume_menu()`→
   `switch_with_audio(2)`。CODE_AUDIT:40+preview_pack 双跑 stdout 确定性
   约束不变。**世界接缝注记**：menu_preview 接线不需要 WorldRuntime——
   预留面只对后续世界模拟班/集成侧有意义，bin 侧勿为「能动」接入伪世界。

## 未决项

- lib.rs/Cargo.toml/menu_preview 三文件接线（上节，集成窗口）。
- WorldRuntime/TickConsumer 语义定形=阻塞在「GameTick 消费方」新取证面
  （E-0231 沿留）；接缝形状（tick 粒度/快照投影/消费协议）随新证据可改，
  改动走证据循环。
- Live 观测：本机禁跑=明确阻塞（他机/用户通道）；宿主永无注入面（设计
  即纪律，world_tick 亦不得绕过）。
- 选图 UI 态（菜单域屏幕刀）与 HUD 帧循环动态面沿留同 d27a5aed 口径。

## 验证（WARP 配方=PATH 剥 Windows Kits 实跑）

- `cargo test -p war3 --test game_host_chain_e0212_e0209`：**5/5**（含
  晋升后全链①/重复进入②/失败七面③/双路径逐位恒等④回归+新增世界接缝
  ⑤；④过=宿主离屏==GpuUiRenderer 直绘逐位恒等在正式模块上复演）。
- `cargo check -p war3 --all-targets`：本班文件零警告（余警=既有基线族
  六处：devchain/glue_bnet/mapload/netcmd/p1_menu_chain/window_cursor，
  3ea9bdc7 在档口径）。
- rustfmt 三文件 clean。
- `./war3rs.ps1 test`（=cargo test --workspace，无 --no-fail-fast；日志
  `D:\Temp\runtimehost-full-test.log`）：在第九套件被 `baseline_corpus_
  audit_e0130` 截停（散文件 33↔36 在档漂移红，档面自指「走 E-0130
  重登记」，非本班面）。
- 全量补跑 `cargo test --workspace --no-fail-fast`（WARP 配方；日志
  `D:\Temp\runtimehost-full-noff.log`）：**154 套件 ok/1 FAILED，合计
  1409 过/1 挂**；唯一红=e0130 同上在档漂移——**红集=基线红真子集
  （render_e0135×3 环境族在 WARP 配方下转绿），零新红**；本班套件含于
  全量 5/5。
- 他窗在途（`src/objdb.rs` 修改+`src/entity_store.rs`/`src/world_
  entities.rs`/`tests/_probe_tmp.rs` 未跟踪）与本班零交叠：未触碰、
  未代提交（提交清单硬校验在案）。
- 本班零 lib 接线（模块未入 lib.rs），workspace 编译面=测试域单变量。
