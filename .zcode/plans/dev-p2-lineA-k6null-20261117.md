# dev-p2-lineA-k6null 2026-11-17（K⑥ 空句柄语义消费刀——main() 全程）

## 目标

P2 写码班线A：K⑥ NodeNull 语境型未决消费——jass VM null 域落码，解除
game_client/script_bootstrap EXIT_SCRIPT=8 受阻，真实语料 melee 图 main() 执行至
完成码 1；复活 entry ①⑤⑥ 悬置 e2e。写码窗=纯消费零新 REA job。

## 消费（查库→引用，零新取证）

| 消费面 | 证据 | 产品承载 |
|---|---|---|
| null 基型 id=2/发射器读节点型/0x13 提交域门/编组 'H' 透传/0x11 重铸/0x1a 值等/Set 矩阵 | E-0211 增补K⑥（e0211k6-nulltype.txt §2/§3/§4/§5/§6） | `script_runtime/compiler.rs` null 发射臂+Set 矩阵拒+`stream_vm.rs` 0x11 注记 |
| M1 AGILE 解析门三类缺省（返 0/返 5/静默 void）/解释器臂补录/'H' 透传全谱 | E-0251（nullgate-census） | tick_exec 既有臂 null 面复证+jass_compiler u1..u4 断言 |
| ForceEnumPlayers null filter 免疫重建（槽状态门）/四族容器 | E-0245（+消费刀 03f06830） | main 码 1 全链（All_PLAYERS 掩码 0=slot_states 空实测） |
| 死亡/GameState 域 main 停点链 | E-0247/E-0248（8fa08cef） | main 执行带内既有臂零改复证 |
| 生效链/bootstrap 停点登记 R-SB-1..5 | ev-script-bootstrap-20261117 任务档 | R-SB-1/5 闭；余 2/3/4 照旧 |

## 实现范围（六文件，零 bin/核心域越界）

1. `script_runtime/compiler.rs`：null 发射 `b=0→KIND_NULL(2)`（K⑥ §6 唯一必改；
   有意偏差登记=引擎 call 语境注入形参 id，本侧恒 2，四消费路径逐条等价 §7⑦）；
   Set 矩阵拒（scalar set+local 初值两站：integer/real/boolean←孤 null 字面量=
   编译错 0x28 体行为同形；文案张力 §7① 归 E-0211 归属窗不动）；KIND_NULL 常量
   新增（KIND_HANDLE=2 误名勘误候选不归本窗，注记在档）。
2. `script_runtime/stream_vm.rs`：0x11 臂重铸等价注记（注释面——引擎 committed 2→
   声明型重铸 vs 本侧 cell 声明型+0x0e 指令 b 域回装=观察等价）。VM 门/编组/比较
   各臂经 E-0251 定谳④逐臂核对=零改（已引擎同形）。
3. `tests/jass_compiler_e0211.rs`：+5 测（u1 发射序 b=2〔含 type 声明前导+尾默认
   返回 kind 0 既有锚区分〕/u1' ForceEnumPlayers(g,null) 'H' 透传 {2,0} 实录/
   u2 h==null 值等真路径/u3 string null set 重铸读回/u4 矩阵拒四例/0x13 提交域门
   负对照=手写 kind 0 压栈仍拒码 6）。
4. `tests/game_client_script.rs`：bin 测改写（受阻钉值→main ok code=1 完整钉值：
   chain_hash=0x8dca80b4+words=69592 编译钉值+GATE-CLOSED+不宣称可玩红线沿守）+
   新增第二 melee 图测（PlunderIsle chain_hash=0x531fe96c/words=70662/--open-gate
   →GAME_STATE_PLAYING+game_ticks=21 钉值）。
5. `tests/game_client_entry.rs`：①改写全链复活（main 码 1+开跑站+呈现+exit 0+
   playable=false 红线沿守）；⑤输入采集/配对 e2e 复活（4 token 入队+
   pause_outbound=2）；⑥blocked 门对照（入队 2·出站 0——门差=出站语义面实测，
   推翻本窗开工假设「blocked=不入队」如实改写）。
6. `tests/world_entry_script_e0231.rs`：war3_game 旧链 needle 推进
   （main code=6→code=1——e0211k6 §6 验证口径本刀承接）+冒烟门后未达面按
   main 完成带实测改写（rects=2 InitMapRects 已执行/ALL_PLAYERS 掩码 0 缘由改写
   =槽状态门空/科技·槽位·速度·版本=执行带内无写方沿留）。

## 未决项（本窗不闭）

- KIND_HANDLE=2 命名勘误（2=null 基型、7=handle 族基 id）——归 E-0211 归属窗
  （本窗以 KIND_NULL 承载，未动既有常量）。
- 0x23/0x24 错误表文案↔检查体行为张力——归 E-0211 归属窗（K⑥ §7①）。
- ALL_PLAYERS 掩码=会话槽状态注入（slot_states 空→0）——会话/大厅域沿留。
- 第七 filter（LivingPlayerUnitsOfTypeIdFilter）编译器静默丢弃面——编译器窗在档。
- R-SB-2/3/4（timer-clock 值源/档级键全序/war3_game 单档来源统一）照旧。
- E-0251 N-1..N-8 照旧（本刀零取证）。

## 验证结果（实际输出）

- 冻结树单变量（worktree @7ffc3a12+本刀文件；共享树他窗在途挡 lib——E0382
  world_order 域归在途窗，归因在案）：
  - jass_compiler_e0211 **36/36**（含新 5 测）；evidence_index_format **5/5**
    （EVIDENCE 行改后回归绿）。
  - game_client_script **7/7**（bin Booty Bay main 码 1 钉值+PlunderIsle 第二图）。
  - game_client_entry **7/7**（①⑤⑥ 复活+②③④⑦ 不变）。
  - world_entry_script **8/8**（needle 推进+冒烟实测改写）。
  - 全量 `-p war3`：**231 套件 2171 过/0 挂**（余警均他窗既有面在档白名单形）。
- bin 实跑钉值（K⑥ 修复后新态）：Booty Bay SCRIPT-UNIT chain_hash=0x8dca80b4
  +SCRIPT-MAIN ok code=1；PlunderIsle chain_hash=0x531fe96c/words=70662+
  SCRIPT-MAIN ok code=1+GATE-OPENED state=GAME_STATE_PLAYING+game_ticks=21；
  LostTemple chain_hash=0xda9fd8+SCRIPT-MAIN ok code=1（三图互证非单图特调）。
- rustfmt 触及六文件 clean（--edition 2021）。

## 收口

- 提交=本刀六文件+docs（EVIDENCE 两行/TRACKS 两处/e0211.md·e0251.md 消费注记）+
  任务档（本档+script-bootstrap 档 R-SB 尾注）。共享树他窗在途面（world_order/
  netcmd/render/game_hud 等 30 文件）零触碰零卷入——外科式 pathspec 暂存+
  commit 前 `git diff --cached --stat` 硬校验。
