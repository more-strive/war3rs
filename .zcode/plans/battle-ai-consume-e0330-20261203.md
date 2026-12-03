# AI2-W：E-0330 AI 脚本域 130 native 纯消费写码窗（2026-12-03，对局线 R79）

## 目标

纯消费 `docs/evidence/e0330.md` 契约 AI1–AI5（R71）与增补一契约 AI6–AI8（R72），
把收官全表最后 **124 名 AI-only ＋ 6 名 AI 入口 = 130 名 native** 全部接入共享
JASS native 表（含 `DebugBreak`），实现每玩家 `AiPlayerState` 状态机、12 槽 LIFO
命令栈、难度映射、18 枚标志位、经济/采集/城镇/费用查询、攻防波与队长就绪度、
以及 AI6–AI8 战术深层面（选址放行门、扩张、野怪营地、队长战术、守卫点、合并、
敌基地、自杀）。

## 证据 ID

- **E-0330**（`docs/evidence/e0330.md`）：Q1–Q5 契约 AI1–AI5；增补一 Q1–Q3 契约 AI6–AI8；
  未决 U-AI1..U-AI3 与增补末沿留 6 项。
- 引用不重证：E-0211（1291 注册表＋未决⑥＝AI 运行期真分发注册表，本窗正式闭合）、
  E-0278 面⑥（`StartMeleeAI` 初分）、E-0130（`Scripts\common.ai` 生效覆盖序）、
  E-0250/E-0256/E-0258/E-0310/E-0318（世界反馈：寻路/生产/采集/订单/单位属性）。

## 资源 / REA 依赖

- 四份摘要（已核 SHA-256，测试侧钉值）：
  - `evidence/summaries/e0330-ai-natives-static.txt` = `34d2b1bc1b8dc2b32a41206b1ef8f4e66680c00c7d794a63c566e2f92338f8d8`（35/35）
  - `evidence/summaries/e0330-ai-natives-emu.txt` = `eff7f702be92ff1e13c27b842a17287aedfc556399004525d870558afe239b5b`（78/78）
  - `evidence/summaries/e0330-ai-deep-static.txt` = `d1b4baf578902e5a34847644389680c161da13f99ff127f52816f71b603a2ce4`（59/59）
  - `evidence/summaries/e0330-ai-deep-emu.txt` = `c3f359fc4badf31dad5c04f9b463bdee94d73d5e4676c27747aa020c557b46e7`（37/37）
- 探针：`evidence/parsers/probe_e0330_ai_{natives,deep}_{static,emu}.py`（零新 REA job、零 `War3.exe` 运行/attach）。
- 真档 `Scripts\common.ai`（War3Patch.mpq 98429 B，sha256 `29f51929…454818`）编译冒烟。

## 实现范围（独占文件面）

- 新增 `crates/war3/src/world_runtime/ai/`：
  - `mod.rs`（聚合根 `AiWorldState`＋130 名权威表＋SHA 锚＋`AiTacticalWorld` 委派面）
  - `player.rs`（`AiPlayerState`：独立三文件编译单元/6 线程槽/300k op/`0xd01bf` 重排/暂停计数
    ＋12 槽 LIFO 命令栈＋16 枚 `+0x2d0` 位开关＋难度映射＋标量槽）
  - `captain.rs`（`AiCaptain`：5 枚 `+0x6c` 位开关＋攻防波 5 组变形别名＋就绪度核）
  - `economy.rs`（采集/生产/升级/计数/费用/城镇/扩张查询）
  - `tactical.rs`（AI6–AI8：选址放行门/扩张/野营/队长战术/运输链/心跳分发/守卫点/合并/敌基地/自杀）
- 新增 `crates/war3/src/script_runtime/ai_natives.rs`（130 名分发入口）
  ＋ `ai_natives/` 子模块（`entry.rs`/`flags.rs`/`economy.rs`/`tactical.rs`）。
- 修改 `crates/war3/src/world_runtime.rs`、`crates/war3/src/script_runtime.rs`（模块注册）。
- 修改 `crates/war3/src/script_runtime/tick_exec.rs`（域字段＋`try_call_ai` 挂接＋
  既有 `StartMeleeAI` 拒臂替换）。
- 修改 `crates/war3/tests/native_coverage_audit_e0211.rs`（收官 1291 全表覆盖断言）。
- 新增 `crates/war3/tests/battle_ai_e0330.rs`（四摘要 SHA 锚＋78+37 真字节向量全对拍＋
  `common.ai` 编译冒烟）。
- 登记消费注记至 `docs/evidence/e0330.md`（HEAD blob ＋ 本窗增量）。

## 未决项（照 e0330.md 保留，不猜）

U-AI1（选址评分核 `0x6f88f2f0` 内部）、U-AI2（`CAiCaptain` 逐帧战术机与运输链执行体）、
U-AI3（周期心跳 `0x6f89b540` 回调体、`0x6f89ad00` case4 逐句），增补末沿留 1–6
（`0x6f890110` 权重、`0x6f897cc0` 节点字段、`0x6f8a7de0` sqrt 分支、`0x6f8a9eb0` ping 体、
`0x6f8ac550` 自杀回调体）。全部经 `AiTacticalWorld` trait 委派或显式 `Unsupported`，
不伪造评分/寻路/战斗结果。

## 前条件与开工核对

- 任务书前置：待 M2-W（E-0328 非 AI 六族消费）合入 origin/main 后独占 `tick_exec.rs`。
- 收尾实测（2026-12-03 17:3x）：`origin/main` HEAD = `8e74fe6f`（storm 提交），
  **M2-W 仍未入库**（`world_runtime/misc_ui_flow/`、`misc_ui_flow_natives.rs`、
  `battle_misc_ui_flow_e0328.rs` 仍是未跟踪文件；共享四文件的两窗改动混排）。
- 用户 2026-12-03 17:31 明确「已经没有开发窗口在开发了」，遂由本窗收口：
  先移出 M2-W 在途文件、按 HEAD blob + 本窗增量构造提交，验证后提交；
  M2-W 的在途内容原样保留回工作区（本窗不代提交、不删除）。

## 验证结果

2026-12-03 收尾（隔离态：HEAD `8e74fe6f` + 本窗文件，工作树 M2-W 在途改动已移出）：

- `cargo test --workspace --test battle_ai_e0330`：**55/55 通过**（52 → 新增 3：
  `e0_natives_emu_78_vectors`、`e0_deep_emu_37_vectors`、
  `corpus_three_file_unit_compiles_and_runs_in_vm`）。
- `native_coverage_audit_e0211`：13/13（AI 两族 130 名清零 + 130 权威表全 ArmedOk）。
- `evidence_index_format`：5/5。
- `cargo check --workspace --all-targets` 退出码 0。
- `rustfmt --edition 2021 --check --config skip_children=true`：AI 新文件与测试全通过；
  共享文件 `script_runtime.rs`/`tick_exec.rs`/`world_runtime.rs` 的既有格式差异非本窗引入
  （与 M2-W/P2-W 在途行混排，未整文件重排）。
- 全量 `war3rs.ps1 test`/`build` **未跑**（本窗为单刀收尾，按聚焦口径）。

### 本轮补的缺口

1. **78 + 37 真字节向量逐条对拍**：两条测试按摘要 ID（A01–D28 / A01–Z02）逐条断言，
   末尾核对向量总数 78/37 与 ID 唯一性——不再只钉摘要行数。
2. **三文件编译单元 + 独立 VM 正常入口**：War3Patch.mpq 取 `common.j`(451847B) 与
   `common.ai`(98429B)，按 `common.j → common.ai → script` 拼接序 `compile_unit`；
   装载后同一 `VmSession`（独立 VM/全局表）依次跑 `<init>`、`ai_smoke_run`、
   `ai_smoke_read`，断言 native 副作用落域（CommandAI 入栈 7、StartMeleeAI 置
   `+0x248`、读回 207）。编译告警面如实打印：`words=18894 symbols=1429 unsupported=1081`
   （1081 为编译器对 common.j/common.ai 既有 `note_unsupported`，不影响本冒烟路径）。
3. **三处保真修正**（本轮发现，均有向量依据）：
   - `GetAiPlayer` 无当前线程（`current_slot=None`）返 `-1`（B11）；
   - `SetNewHeroes`/`SetReplacementCount` 空 `g_curAiThread` 全程 no-op（C17）；
   - `SetProduce` 记录 `produce_calls`（D02：qty=3 三次 AddProduce；
     元组 `(槽, unit, peon=0, town)` 与 FillGuardPosts 同形）。

### 提交口径与共享文件

- 共享文件按「HEAD blob + 本窗增量」构造：`script_runtime.rs`（仅 `pub mod ai_natives;`）、
  `world_runtime.rs`（仅 `pub mod ai;`）、`tick_exec.rs`（仅 ai 字段/new/ai()/ai_mut()/
  `try_call_ai` 挂接）、`native_coverage_audit_e0211.rs`（AI 清零块）。
- **不含 M2-W 在途行**（misc_ui_flow 模块/字段/桥、E-0328 审计块）与 P2-W 的
  `player_trig_geom_natives.rs` 可见性一行。
- **HEAD 既有红修复**：R78（`4665b706`）源码已入库但审计计数行未随提交——
  HEAD 上 `spell_ability_family_armed_27`/`order_family_armed_32` 恒红。
  本次按已入库行为补成 32/32、38/38 两行（仅计数与注释），
  不涉及 M2-W 的「对话/文本 40/40」与 E-0328 六族块。

### 仍未满足 / 沿留

- 全表 `TableUnsupported` 仍 35（物品 33、地形/水面 2）——不在本窗文件面，
  全表零 unsupported 断言未落。
- U-AI1..U-AI3 与增补末沿留 1–6 仍经 `AiTacticalWorld` 委派或 Pending。
- 主目录全量门未跑；M2-W 收口后需在合并态复跑一次聚焦四件套。

收尾状态：已提交（本窗文件面）。复核仅更新本任务记录。
