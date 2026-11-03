# ADR-0009：GetLocalPlayer 本地路由定界——规范视点槽

日期：2026-11-03 ｜ 状态：已接受（语义定界；native 实现为后续独立刀，
等 interp.rs 壳缝空闲）

## 背景

第二十二刀后 GetLocalPlayer 是剩余最大桩面（6.83d `-ap` 165s 动态 ×16224）。
它同时是 §8 风险表点名的「同步/本地路由灰区」：答案影响脚本控制流，而
war3rs 的权威模拟只有**一份**规范执行——"本地是谁"没有天然答案。候选清单
已注明「ADR 定界先行再动刀」，本 ADR 即该定界。

### 引擎模型（决策的物理约束）

原版是锁步（lockstep）架构：每个客户端跑**同一份**脚本、收同样的命令流；
GetLocalPlayer 每端各答各的——**分叉是特性**。引擎契约：凡按 GetLocalPlayer
分叉并写入同步态（单位/资源/伤害/任一进回合计算的量）= desync，全体掉线。
图作者被此契约强制收敛：本地分叉只许做本地可见的 UI。

### DotA 6.83d 用法普查（war3map.j 319 处，2026-11-03 逐类清点）

| 类别 | 形状 | 处数 | 同步态风险 |
|---|---|---|---|
| 音效门 | `if GetLocalPlayer()==p then StartSound(s)`（含 PEI 包装、HM 静音位判据） | 主力 | 无（本地声音） |
| 浮字/文本 | `SetTextTagVisibility(t,true)` 门控；着色助手 `if …then set Q3O=色码+名+"｜r"` 返串（×17）；`DisplayTimedTextToPlayer(GetLocalPlayer(),…)` | 大宗 | 无（本地文本；着色助手的返串只喂显示） |
| 本地面板 | `LeaderboardDisplay(板,true)` 门控 ==p1——**面板显示位本来就是每端本地态**（对 leaderboard 记账域的语义注记） | 少量 | 无 |
| 小地图 Ping | `PingMinimapEx` 门控 | 少量 | 无 |
| 本地选择 | `ClearSelection()` 门控 ==GetOwningPlayer；`SelectUnitAddForPlayer`（带显式玩家参）配套 | 少量 | 无 |
| 本地槽写入 | `if GetLocalPlayer()==GetTriggerPlayer() then set RR0[自身槽]…`——每端只写自己的数组槽 | 少量 | 无（槽隔离惯用法） |
| 本地顶点色 | `==Player(i) then SetUnitVertexColor(选择圈,…)` ×10——同一单位的渲染态每端各异，引擎明许 | 10 | 无（本地渲染态） |
| 显示判据 | `IsUnitVisible(u,GetLocalPlayer())` / `IsPlayerAlly(GetLocalPlayer(),p)` 喂 UI 分支 | 少量 | 无 |
| **宿主同步门** | `if GetLocalPlayer()==WO then SyncStoredInteger(OS,键,值)` ——**全部 43 处 Sync\* 调用无一例外**挂此门：宿主端把本地值同步进 gamecache，全端收敛 | 43 | **是——但这是同步原语的正当用法**：恰好一门一端推值，多端推异值即 desync（引擎语义如此） |

反向验证：普查未发现任何 GetLocalPlayer 门控喂 CreateUnit/伤害/资源/命令
（唯一疑似命中是误报——`PEI(GetLocalPlayer(),音效路径)` 后一行的
SetPlayerState 作用于无关系的 p=BO[1]）。**引擎契约在真实语料上成立。**

## 决策：规范视点槽（canonical view slot）

war3rs 权威模拟 = 单份规范 VM 执行。GetLocalPlayer 在规范执行里返回**宿主
注入的固定玩家槽**：

1. **`Interp::set_local_player(slot)`**（宿主 API，默认槽 0）；native 臂返回
   该槽玩家句柄。桥侧 `ScriptedGame::with_local_player(slot)` 透传。
2. **确定性保持**：视点槽是初始化参数（同 RNG 种子纪律——同配置同结果），
   不进逐 tick 世界哈希；换视点槽 = 换初始化参数的另一次规范执行。
3. **UI 面记账不渲染**：普查表的 UI 各类在规范执行里落到既有记账域
   （声音/浮字/Ping 仍桩或记账；面板显示位入 leaderboard/multiboard 记账），
   与第二十二刀哲学一致——记账形状先于渲染消费（3.9 客户端壳吃事件流）。
4. **desync 红线 = 图 bug，如实执行**：若某图按视点分叉写同步态，规范执行
   按所选视点如实走一支并继续（原版该图会掉线；我们不做逐端重放去"修复"）。
5. **SyncStoredInteger 归 gamecache 域**（后续刀）：单规范执行里它退化为
   普通 gamecache 写（只有一门一端推值，收敛平凡成立）。本 ADR 只定
   GetLocalPlayer 的答案形状，不定 Sync 语义。
6. **客户端真 UI 走事件流，不重放脚本**：声音/Ping/浮字作为服务端事件下发，
   各客户端按自己的视点渲染——这是与原版「本地脚本分叉」的根本架构差异，
   有意为之（见备选否决①）。

**DotA 泵配置建议**：视点槽设为控制器槽（e2e 实证 WO 解析为 Player(1)），
使宿主同步门在规范执行里如原版般点火；2.6 真槽位落地后改由会话槽推导。

## 备选否决

1. **逐客户端脚本重放**（每端带自己的 local player 各跑一份 VM 取 UI 分支）
   ——否决：双份执行的漂移面就是原版 desync 问题本身的复刻；UI 桩本来无
   副作用可取；事件流以更小的面覆盖同一需求。
2. **硬编码恒 Player(0)**——否决：单值不可配会令宿主同步门（==WO=Player(1)）
   在规范执行里永不点火，synced 值永不落 gamecache——语义性错误；且观察位/
   回放等宿主场景需要换视点。
3. **恒答 DotA 控制器（WO）**——否决：把一张图的惯例写进 VM 语义；控制器
   槽是宿主层概念（2.6 槽位真值落地前的 e2e 便利），不是引擎语义。

## 后果

- **正**：头号桩可动刀（预计 ×16224 全出册，加权覆盖率再上一档）；UI 记账
  域有了统一的"视点"概念，leaderboard/multiboard 的显示位、声音门、Ping
  的语义都挂在同一根轴上；§8「灰区逐条 ADR」再销一条。
- **负**：规范执行的 UI 文本（如着色助手返串）取决于视点槽——记分板记账
  值是"该视点的渲染"而非"上帝视角渲染"，与原版每端各异的事实一致但需在
  3.9 消费侧明示；宿主须记得配视点槽（DotA：1）否则同步门静默不点火。
- **后续刀**：native 实现（`players.rs` 或独立小臂 + set_local_player 宿主
  API，等 interp.rs 壳缝空闲）→ gamecache 域（InitGameCache ×4/Store 族 +
  Sync 退化语义）→ 2.6 槽位真值（视点槽改由会话推导）。
