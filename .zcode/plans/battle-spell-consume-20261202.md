# S2-W 写码窗任务记录：对局线非攻击技能/施法与订单下发 E-0310 契约 S1–S6 消费（2026-12-02）

- **窗口身份**：S2-W（纯消费写码窗；零 REA job、零 War3.exe 启动/attach）
- **开工基线**：`git fetch` 后 `HEAD == 67b59a4bd4ac060b8b9975fc830082e87bcfe0ef`（分支 main）；工作树仅两个他窗在途未跟踪文件 `evidence/parsers/probe_e0317_maplist_ui_emu.py`、`evidence/summaries/e0317-maplist-ui-emu.txt`（不碰）。开工时另有 he 窗 cargo 进程在跑（PID 62596，不动其进程）。
- **目标二进制**：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（开工实测与登记吻合）
- **消费证据 ID**：E-0310（`docs/evidence/e0310.md` 首批可落码契约 S1–S6；对局台账 R47「下一刀」＝本刀）。查库命中直接引用（不重取证）：E-0211（native 1291 表/事件 `+0x80200` 键算术）、E-0250（移动订单链 `0x6f1e94b0`）、E-0253 §3（三入口概览）、E-0257 增补六（`FindAbility 0x6f46f440`）、E-0308（英雄学技）、E-0309（物品充能 `CItem_ConsumeCharge@0x6f63df90`）。
- **资源/摘要依赖**（sha256 开工实测，与 e0310.md 登记吻合）：
  - `evidence/parsers/probe_e0310_spell_static.py` sha256 `6fe23f55b0377925f3beaa83f3da6608cc69e0c8eb50347b5874674efc97722b`
  - `evidence/parsers/probe_e0310_spell_emu.py` sha256 `9fb4ad7beec262b8a9d4a769968cf165ca5bd15ab7a9cde206fb1a59dc455c0f`
  - `evidence/summaries/e0310-spell-static.txt` sha256 `a8f6fc8de2e473e3cbf7d1e9492f5da8f438bcd51a7c34b0a0bd42ebcc36336d`（140/140 PASS）
  - `evidence/summaries/e0310-spell-emu.txt` sha256 `c53dd8a8a6d686fb604640ba3839c72dbd8368a4a969de6461be8c589e97189d`（101/101 PASS）
  - 真档 `War3Patch.mpq\Units\AbilityData.slk`（828693B/799 行×95 列，sha `ddc36080…31cec`）、`Units\AbilityMetaData.slk`（216026B/748 行，sha `42249bc5…5b3f6`）
- **多窗隔离**：主目录共享文件（`world_runtime.rs`/`script_runtime.rs`/`tick_exec.rs`/`docs/*`）以最新 HEAD 为基，增量锚点施加器单点定义（隔离树模式叠到 `.local/s2w-iso/`，blob 模式从 HEAD blob 产 LF blob）；验证在隔离树跑，提交用 `window_stage.py commit` 的 `路径=blob文件`。台账轮号按先落库者顺延让号。

## 实现范围（只认 E-0310 S1–S6；U-S1..U-S4 保留显式边界）

1. `world_runtime/spell/`（按职责拆子模块）：
   - `data.rs`（S1）：`AbilityData.slk`/`AbilityMetaData.slk` 四档覆盖序行视图、`CAbilityDefData` stride-0x68逐级参数（targs/Cast/Dur/HeroDur/Cost/Cool/Area/Rng/DataA..I/UnitID/BuffID/EfctID）、越界返 0/`null def maxLevel=1`
   - `ability.rs`（S1/S2）：`CAbility` 字段布局（`+0x20` 标志/`+0x34` fourCC/`+0x38` 永久计数/`+0x3c·40·44` 三重禁用/`+0x4c` targs/`+0x50` 0-based 等级/`+0x54` def）、7 硬编码槽＋链表 `FindAbility`、`UnitAddAbility` 查重/`UnitRemoveAbility`、`Get/Set/Inc(max+1)/Dec` 等级、永久引用计数、玩家禁用表（默认可用=1）
   - `precast.rs`（S3）：`AAsp_vt3dc_PreCheck` 全 7 路错误码（`0xdd/0xd1/0xd2/0xb9/0xb8/0x54/0x00`）、`StartCooldown`（bit9=0x200/0xd01be）、`UnitResetCooldown`（>0.01f 重排 0.01f）、`OnCooldownDone`、`PhaseCheck`
   - `cast.rs`（S4）：5 阶段状态机 `CHANNEL→CAST→EFFECT(扣蓝→vt+0x394 钩→冷却)→FINISH→ENDCAST(物品充能)`、打断 `0xd0144` 跳过 FINISH、`OnEffectCostCD` 三支时序；U-S1 超距追击/U-S2 引导波次以显式回调钩承载
   - `events.rs`（S5）：10 枚施法事件双码（玩家 0x80310..314/单位 0x80321..325）、9 个 `GetSpell*`、'AAsm' 校验与非施法事件 null 门
   - `orders.rs`（S6）：348 条静态订单名↔ID 表（真字节 PE 提取）、`IssueImmediate/Point/TargetOrder*` 门控与目标降级、`0`/`0xdc` 允许门、500 队列上限、`GetIssuedOrderId`（6 事件码+0xd0142 哨兵）/`GetUnitCurrentOrder`、`vt+0x248` 最小优先级路由；U-S3 变体显式 Unsupported
2. `script_runtime/spell_natives.rs`：已闭合 native 接入 `TickExecCore`（最小状态字段＋一行 `try_call_spell` 分发）；`world_runtime.rs`/`script_runtime.rs` 注册。
3. 验收测试 `crates/war3/tests/battle_spell_e0310.rs`＋子模块：101 组真字节向量机械对拍（exp 从探针原文抽取，不手抄）、真档 SLK 解析、JASS 桥正向/null 门/native 覆盖、348 订单表真字节提取对拍；`native_coverage_audit_e0211.rs` 增技能/订单族锁数断言。

## 未决项（证据空洞，不猜测填补；登记于 e0310.md 消费注记一）

- **U-S1**：超距追击子订单接缝（未证，显式 Unsupported）
- **U-S2**：引导/持续施法通道波次（未证，显式回调钩边界）
- **U-S3**：`GetOrderFlags@0x6f399290` 标志表与 `IssueBuild/Neutral/Instant/Group*Order` 变体（未证，显式 Unsupported）
- **U-S4**：300+ 具体派生技能 `vt+0x394` 效果体与 fourCC 工厂绑定表（未证，抽象回调钩边界）

## 验证结果（收班回填）

- 先红后绿：待回填
- 聚焦口径：待回填
- 提交与远端：待回填
