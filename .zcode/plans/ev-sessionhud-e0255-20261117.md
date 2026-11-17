# 任务记录：W2 写码班线F 对局 HUD 会话接线刀（2026-11-17）

## 目标

game_client 会话相位接 HUD 动态面（纯消费零新 REA job）：
1. 会话相位→HUD 动态面接线（每 HUD 触点：相位快照→层 4 求值）；
2. 资源读数接线——值源=脚本车道 `TickExecCore.player_states`（W1-B 对接点，
   E-0245 写侧值表）；**W2-D 玩家资源域未收口**⇒ 显式输入构造投影态如实注记；
3. 结果码投影+Ending 链接线（读数站判据 `game_over_armed`→`apply_result_code`
   →层 4b 变体→层 4 Ending 显隐位）；
4. 验收=对局 HUD DrawList quad 计数>0 结构性证明（非截图）+Ending 显隐位
   断言；game_hud 族回归+新增会话接线测试。

## 证据 ID

- **E-0255**（部分证据，f5ead32e 消费面）：背板四态写方/资源读数链/结果码
  投影/0-quad 第三案=GRD 按钮布局哨兵——`game_hud/backdrop.rs`/`resources.rs`
  /层 4c 已在库，本刀消费不重实现；
- **E-0255 取证增补一**（bcee4a16）：AGILE 子格两极模型（session+0x58[slot]
  =容器+子格阵列 {+8 句柄,+0xc tag}；+0x50 gold/+0x60 lumber/+0xf0 胜负布尔
  格 R44·W1/+0x110·0x120 food 对/容器+0x0=真结果码格）+胜负布尔唯一写站
  FUN_6f24cf30（写 {0,1}+FUN_6f24d7b0 缓存刷联动，callers 3）+六键矩阵三列
  全谱（0x8026b..0x80270↔state{0,1,3,4,2,2}↔槽+0x280..0x294）+ATTR 域值直通
  全表+cover 链闭（格式串三则 "%u"/"%u/%u"/" %d"）；
- **E-0245**（写侧）：SetPlayerState ×10 编码值表=`script_runtime::tick_exec::
  TickExecCore.player_states`（W1-B 资源域对接点）；
- **E-0209/E-0177/E-0193**（HUD 帧族/GOM 变体/ctor 直建——game_hud 既有契约
  层，单一源消费不复制）。

## 资源/REA 依赖

零新 job。全消费在库证据；语料门=testdata 安装根+DotA v6.83d.w3x
（game_hud_e0209 同款）。

## 实现范围

- `crates/war3/src/game_hud/resources.rs`：增补一消费——AGILE 容器锚常量族
  （+0x58 容器数组/+0x0 结果码格/子格偏移表）+胜负布尔写站锚+六键矩阵槽列
  （键序槽偏移 [0x280,0x284,0x288,0x28c,0x294,0x290]——增补 D 表 ba10=0x8026f
  ↔+0x294 在 b930=0x80270↔+0x290 前）+钉值测试；
- `crates/war3/src/game_hud/backdrop.rs`：增补 E ATTR 域值直通表（布尔/浮点/
  键值域 def 偏移全表+取值原语族锚）+钉值测试；
- `crates/war3/src/bin/game_client/session_hud.rs`（新）：会话→HUD 接线——
  `ResourceProjection`（显式输入投影态/车道值表拷出快照两源）+`HudSessionLink`
  （apply：hud.update→resource_readout→game_over_armed→apply_result_code 一次
  性门）+`HudWiringReport`；
- `crates/war3/src/bin/game_client/main.rs`：三 HUD 触点接线（headless 末帧/
  finish_run/窗口化 ClientApp::frame）+HUD-WIRING 结构化行；
- `crates/war3/tests/game_hud_session_e0255.rs`（新）：会话接线套件（quad>0
  结构性+Ending 显隐位+结果码投影+域外结构化错误+幂等+缺席）。

## 未决项

- **W2-D 玩家资源域未收口**（并行窗）：接线缝=显式输入投影态
  （`ResourceProjection`）；收口后改缝（本刀不猜域产出时机）；
- 资源读数格式化文案不产（E-0255 沿留④：格式串虽已提取〔"%u"〕，文本站
  cover 帧宿主=代码域零 FDF 帧——数值面透出即止）；
- 胜负布尔格（+0xf0）值域 {0,1} 锚定不接行为（读方 44 站逐站语义沿留①′；
  HUD 消费面无已证读点）；
- 引擎侧结果码 ≥3 直接写站=写方收窄沿留①（JASS SetPlayerState+布尔通道
  已证，投影态=显式输入）；
- Ending 输入态=投影规则构造显式注记（三步原子不可驻留，e0209 同口径）。

## 验证结果

- 冻结树单变量（HEAD a6c39e7b + 本刀五码件+四文档件；共享树线E render 域在途红挡 lib）：
  `war3rs.ps1 test` / `cargo test --workspace` **全量 239 套件 ok 零 FAILED exit 0**
  （含本刀 `game_hud_session_e0255` 6/6+`evidence_index_format` 5/5）。
- 分项：新套件 6/6（正常相位读数 /10+quad 钉值 14 结构性/结果码 3 投影一次性
  +QuitOnly 按钮+Ending 显隐位+quad 21/域外 44 不投缓存零扰动/缺席域 None/域
  快照两源标签/槽集去重）；game_hud 族回归 game_hud_e0209 8+game_hud_world 3
  +hud_backdrop_e0255 5+hud_slot3_events 5+game_hud_render 2+game_host_chain 5
  +bin game_client 18；lib 337（resources/backdrop 模块钉值测试在册）；邻接
  game_client_entry 7+game_client_script 7+input_mouse_click 2；共享树复核
  （本刀三套件）同绿。
- **既有红修复（归 E-0264 窗复核）**：E-0264 索引行增补列单段 71 字超 50
  （HEAD 即红=b147eca9 卷入形态）——本刀外科式缩列（0x44·0x48·0x278/Dotted/
  DecayTime 细节留 e0264.md 档），`evidence_index_format` 回绿。
- 多窗竞速实录：共享树四共享件（main.rs/TRACKS/EVIDENCE/——e0255.md 归本刀
  独占）均现他窗在途 hunks（线E TerrainLayer×3 hunk+线C TRACKS 行+E-0245/
  E-0250/E-0253/E-0260/E-0263 行）——提交走临时 index 配方（直造 blob+
  read-tree HEAD+CAS update-ref），只带本刀 hunks。
- 零新 REA job；rustfmt 四文件 LF 干净（本刀文件无 CRLF mass-diff）。

## 收班（2026-11-17 同窗续）

- **提交=6080f2c7**（consume: E-0255 对局 HUD 会话接线刀；临时 index 配方，九路径 892+/6−，父=ca6127ff）。落库时 HEAD 已被线D/线E/线B/E-0263 四窗推进（a6c39e7b→ca6127ff）——本刀 main.rs 八 hunk 相对收口后 HEAD 仍全属本刀（线E TerrainLayer 已入库故净化），TRACKS/EVIDENCE 从当前 HEAD 重建只带本刀行。
- **共享 index 陈旧 MM/D 形收口**：本刀落库后共享 index 遗留「本刀五文件 staged 删除」旧快照（卷入即整体回退本刀）——按线E 先例 `git reset`（mixed，工作树零损）收口；收口后共享 index 净空，worktree 只余线C（world_runtime/formation_band/order_validation 新件）与 .gitignore 在途。
- **E-0264 既有红落库路径**：本刀 worktree 缩列在验证后被并行窗 sweep 带入 HEAD（7f1c2a75 起）——`evidence_index_format` 在新 HEAD 回绿，归属注记归 E-0264 窗复核。
- worktree TRACKS 线E 行旧基回退删除事故在验证期即被他窗自修复；本提交从 HEAD 重建基线不携带该回退。
