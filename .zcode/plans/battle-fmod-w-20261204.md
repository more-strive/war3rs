# FMOD-W：E-0330 增补三 FUN_6f053df0 软 fmod 核转录落码＋两处消费点替换（2026-12-04 纯消费写码窗）

## 目标

消费 E-0330 增补三（提交 `67ac4014`）：把 `FUN_6f053df0`（软浮点 `fmod`）及其子体按 §1 位级模型转录进
`world_runtime/softfloat.rs`，替换两处消费点——AI 线程定时器余量（销 U-AIC1）与物品补货计时尾段
（E-0309 I24）——并补齐 §4 的 CAgentTimer 分段/到期契约 5 条。零 REA job、零新 E-ID、零 War3.exe 启动/attach。

## 开工核对（2026-12-04）

- `git fetch` 后 HEAD＝origin/main＝`70213a2f`；任务书引用的 `67ac4014` 在本地与远端 main 均为祖先。
- 目标二进制：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、
  `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（现算，一致）。
- 证据指纹：`evidence/summaries/e0330-fmod-vectors.txt` 文件 sha256 `3ae192ad267dc1aecbd503dc096b89858b94557e1a19ae64512c5ed48e6e852f`、
  `evidence/parsers/probe_e0330_fmod.py` sha256 `f17ef27ed4a0956e72ddd5d0d6a52562862ec349342944cb6f6b6c972055f9a0`（与增补三 §0 钉值一致）。
- 台账末节 R95「未决」点名 `restock_timer::split_chunks` 待按增补三位级模型替换；R93＝FMODEV 取证。本节轮号取 **R96**（提交前重取 HEAD 与盘面再核）。
- 工作树他窗在途（不碰）：`crates/war3/src/script_runtime/compiler.rs`、`compiler/{expr,lexer,stmt}.rs`；`.zcode/plans/parallel-development-prompts-2026120{3,4b,4c}.md`。

## 证据 ID 与资源/REA 依赖

| 面 | 证据 | 用到的内容 |
|---|---|---|
| 软 fmod 核 | E-0330 增补三 §1（`FUN_6f053df0` 契约与五子体）、§2（12 ulp 归因）、§3（72 条位级向量）、摘要 `e0330-fmod-vectors.txt` | `soft_fmod`/`soft_frac` 转录形；验收向量预期值**机械解析摘要**取 |
| f32→i32 截断转换 `FUN_6f052f30` | E-0330 增补三 §1（S4：纯位操作截断、无 FPCW 依赖）＋**在库 asm** E-0269 job e0269b（`evidence/raw/out-20261118001923-e0269b-arm2-5vfo.json`，`procedure_assembly 0x6f052f30`） | `0x96−exp` 移位、x86 移位对 32 取模、符号 XOR/SUB；库内已有同体转录 `motion_angle::fixed_trunc`（E-0269）与 `jass_math::f32_to_fix`（私有）——本窗在 softfloat.rs 落同形并以同源锁测试对 `fixed_trunc` |
| rcp／乘／加／减 | 既有 `softfloat::{soft_rcp, soft_mul, soft_add, soft_sub}`（E-0250 增补三、E-0253 增补二、e0211n §2；`RCP_TABLE` 已在库） | 复用，不重转录表 |
| CAgentTimer 分段/到期 | E-0330 增补三 §4（契约 5 条）、摘要 T1–T4、§5 消费口径；增补二 G2／`e0330-drive-emu.txt` T01–T07（`deadline = soft_add(fam1.now, step)`） | `ai/timer.rs` 改 StartCore 形；OnExpire 尾段门 |
| 物品 I24 | E-0309 增补五 事实五（Arm/Cancel/GetRemaining 契约不变）＋`evidence/summaries/e0309-item2-emu.txt` Q5-TMR 组 | `split_chunks` tail 同核；Q5-TMR-LONG-250.5 真字节值机械解析入测 |
| 跨探针钉（只核不改） | E-0250 事实AV（`motion_cluster::normalize_facing`）、E-0328 K-7（`misc_ui_flow::world_aux::blight_cell_of`） | Q4c 两位型、SetBlightPoint 两位型与软 fmod 核对 |

REA：本窗零 job（任务书红线）。

## 证据契约与验收输入/预期（写码前定）

1. **软 fmod 核**＝探针 `fmod_model` 逐句：`ay=|y|`→`q=soft_mul(x, soft_rcp(ay))`→`f=frac(q)`→`out=soft_mul(f, ay)`；
   `out<=0`（含 −0）且 `−ay>=out`→`soft_add(out, −ay)`；`out>=ay`→`soft_sub(out, ay)`。
   `frac`：`e<0` 直返；`e>=23` 返 0；否则 `soft_sub(q, q & (0x80000000 sar (e+8)))`。
   验收＝摘要 Sec V 全谱 72 条：输入由标签按探针构造规则机械解码，预期位型取摘要 `= 0x…`；另锁摘要内容 sha256。
2. **CAgentTimer 分段**（§4.1–4.3）：`chunks = int(dur) idiv int(120.0f)`（截断转换＋有符号整除，存低 16 位字）、`tail = soft_fmod(dur,120.0f)`；
   入队步长 `chunks>=1`（**无符号**）→`max(120.0f,1e-4f)`，`chunks==0`→`max(tail,1e-4f)`；头部**无** dur 钳位。
   验收＝摘要 T1–T4（`chunks`/`tail`/步长/`dl` 全部机械解析）。
3. **到期链**（§4.4–4.5）：`rem` 归零→`tail<0.0f` 直接 fire；`tail>=0.0f` 排余段 `max(tail,1e-4f)`；整倍数（tail=+0.0）两次到期后排 `0.0001f` 微段、再一次到期才 fire。
   验收＝T2（240.0s）＋V3 整倍数 20 条逐条走到期链。
4. **物品 I24**：`Arm/Cancel/GetRemaining` 契约不变，仅 tail 位型换核。验收＝`e0309-item2-emu.txt` Q5-TMR 五行机械解析对 `AgentTimer`。
5. **旧锚处置**（逐处注明依据）：
   - `tests/battle_ai_drive_e0330.rs` R90 的 12 ulp 偏差钉 `0x4128_0000`（两处）→ 增补三 §3 V1 核钉 `0x4128000c`；
   - `item/restock_timer.rs` 内联 IEEE fmod 契约测试（`250.5→10.5` 等）→ 增补三 §1/§3；
   - `ai/timer.rs` 模头「已知偏差 U-AIC1」段与 `dur<=0` 先钳 0.0001f 的读法（增补二 G2④）→ 增补三 §4.3 修订（钳位只在入队步长）；
   - `restock_timer.rs` 模头「证据缺口：`0x6f053df0` 未取证」段 → 已由增补三闭合。
6. **不入本窗的行为**：§6 未决①（NaN/Inf 输入域）——`soft_fmod`/`soft_frac` 不写 NaN/Inf 分支，按位级模型机械延伸，**不作行为宣称**、测试不覆盖；
   定时器入口不再保留旧注「NaN 亦落此支（引擎 comiss 判非正同形）」——其依据（增补二 G2④ 的 `dur<=0` 钳位）已被 §4.3 修订，非有限入参的引擎行为登记为未决。

## 裁决：负 dur（<−120，§4.3／T4）——选「按原样认知」

依据：T4 已把入口态钉死（`int(-150)/120` idiv 商 −1→字 `0xFFFF`、无符号比较走分块路径、首段 120.0s、tail `0xc1f00000`=−30），
S5a 钉机制、S6 钉 `tail<0.0f` 到期不排余段、T06 钉逐段递减。原版**不拒绝**该输入，「显式拒绝」会造出原版没有的行为；
按原样认知只是把这些已钉事实机械组合（字截断→无符号比较→逐段递减→负 tail 不排余段直接 fire）。
落码＝`split_chunks` 返回 `(idiv 商 as u16, tail)`，消费方以 `u16 >= 1` 无符号比较；测试以 T4 行的 `word 0xFFFF` 为循环次数机械走完到期链。
该域为合同域外（§4.3 原文「仅供边界认知」），不作为功能宣称。

## 同刀内按既有证据对齐的一项（非任务书点名，报告里单列）

`ai/timer.rs` 的 deadline 原为 IEEE `now + segment`；增补二 G2⑤ 与增补三 §4.4 钉为 `soft_add(fam.now, step)`。
换核后余量 `0x4128000c` 在 240 处的 IEEE 和是 `250.50002`、软加（截断）是 `250.5`——不换会锁进一个与证据相反的唤醒时刻，故一并改为 `soft_add`。

## 实现范围

- (a) `crates/war3/src/world_runtime/softfloat.rs`：新增 `soft_f32_to_i32`（FUN_6f052f30）、`soft_frac`（FUN_6f053b30）、`soft_fmod`（FUN_6f053df0）；复用 `soft_rcp`/`RCP_TABLE`/`soft_mul`/`soft_add`/`soft_sub`，不新增对 `script_runtime` 的依赖。
- (b) `crates/war3/src/world_runtime/ai/timer.rs`：`schedule` 改 StartCore 分段形；`on_expire` 补尾段门（`tail>=0.0f` 排 `max(tail,1e-4f)`）。
- (c) `crates/war3/src/world_runtime/item/restock_timer.rs`：`split_chunks` 同核；入队步长两臂提成共用函数。
- (d) 运动域 `normalize_facing`、E-0328 `blight_cell_of`：不动，只核。
- 测试：新 `crates/war3/tests/battle_fmod_e0330.rs`；改 `tests/battle_ai_drive_e0330.rs`、`item/restock_timer.rs` 内联测试。
- 文档：`docs/evidence/e0330.md`／`e0309.md` 文末消费注记；`docs/EVIDENCE.md` 仅 E-0330／E-0309 两行；`docs/TRACKS.md` 仅 TR-BATTLE 己句；台账文末追加一节。

## 未决项

1. **NaN/Inf 输入域**（增补三 §6 未决①）：`soft_fmod`／`soft_frac` 不设分支、不测、不宣称。取证空洞＝`ScheduleTimer(NaN/±Inf)` 的
   `chunks/tail/步长`（`FUN_6f052f30` 对非有限入参的位操作结果、`soft_fmod` 在 NaN/Inf 上的 rcp／frac 臂）与 `soft_fmod` 的 NaN/Inf 向量谱。
2. **中间段重排的 deadline 形**（`OnExpire` 的 `rem>=1` 臂）未单独钉——沿增补二 G2⑤ 的 `soft_add(fam.now, step)` 插入形。
3. **`FUN_6f052f30` 三份同体转录**（`softfloat::soft_f32_to_i32`／`motion_angle::fixed_trunc`／`jass_math::f32_to_fix` 私有）与
   **`CAgentTimer` 核寄居 `item::restock_timer`**（AI 定时器反向依赖 item 模块）——归并候选，本窗不越界重构（同源锁测试已把前两份钉在一起）。
4. `motion_walk_step.rs:45/217/456/477` 的 `|hdg|>=2π` 归一化「`FUN_6f053df0` 未转录→保持原值」——现可消费 `soft_fmod`，归运动域写码窗（本窗不碰 `motion_*`）。
5. 补货 native 尚未接 `AgentTimer::arm`（`split_chunks` 入口已就位）；`AgentTimer` 模型只覆盖 Arm／Cancel／GetDuration／GetRemaining，到期链产品面在 `ai::timer::ThreadTimers::on_expire`。
6. `tests/battle_ai_drive_e0330.rs` 在 HEAD 即非 rustfmt 干净态——本窗只手排新增段、未对该文件跑 rustfmt（避免整文件格式噪声卷入）。
7. U-AIC2（线程定时未入 `world_state` 存档线）／U-AIC3／U-AIC4 未动。

## 验证结果（聚焦口径，全量归 GATE-V）

执行环境：主目录直跑、共享 `target/`（混合树＝HEAD `70213a2f`＋他窗 `script_runtime/compiler*` 在途＋本窗文件；其后 HEAD 前移的 `8d02208c`／`03cd756a` 仅动文档）。
工具链 `D:\c-migrated`（rustc 1.100.0）；命令形与 `war3rs.ps1` 同指纹（`cargo test --workspace --test <套件>`）；输出重定向落盘 `.local/fmod-w-20261204/`，不接管道。

- **红证（先于行为码）**：
  - `t1-red.txt`：新套件首编 2 个 E0308（测试代码自身解构写法），修正后进入红测（exit 101）。
  - `t2-red.txt`：新套件 `battle_fmod_e0330` **5 过 4 败**（exit 101）——`thread_timer_matches_t1_t4_pins`（T1 tail 得 `0x41280000`）、
    `integer_multiples_take_min_micro_segment_before_fire`（旧码 `120.0` 不分块）、`agent_timer_arm_matches_t1_t4_pins`、
    `agent_timer_matches_e0309_q5_tmr_vectors`（`split_chunks(250.5)` IEEE 10.5、Q5-TMR rem1=110.5）。
  - `t4-drive-red.txt`：`battle_ai_drive_e0330` **19 过 1 败**（exit 101）——`long_sleep_splits_into_chunks_then_remainder`（:666，R90 的 12 ulp 偏差钉）。
- **绿**：
  - `t3-green.txt`：`battle_fmod_e0330` **9/9**（exit 0）。
  - `t5-focused.txt`：同域 **145/145**（exit 0）——`battle_ai_drive_corpus_e0330` 4/4、`battle_ai_drive_e0330` 21/21（新增 `integer_multiple_sleep_takes_micro_segment_before_wake`）、
    `battle_ai_e0330` 56/56、`battle_fmod_e0330` 9/9、`battle_item_e0309` 40/40、`game_client_ai_g12_e0330` 11/11、`melee_stopmap_e0269` 4/4。
  - `t6-lib.txt`：`cargo test --workspace --lib -- world_runtime::item world_runtime::softfloat world_runtime::ai::timer` **66/66**（853 filtered；exit 0）。
  - `t7-check.txt`：`cargo check --workspace --all-targets` **exit 0**；警告定位到本窗五个文件的计数＝0（全工作区既有警告未动）。
  - 单文件 `rustfmt --check`：`softfloat.rs`／`ai/timer.rs`／`item/restock_timer.rs`／`tests/battle_fmod_e0330.rs` 四件 exit 0。
  - 索引行列字数：`evidence_index_format` **5/5**（`t8-index.txt`，exit 0；本窗只改 E-0330／E-0309 两行，新增段 24／14／19／33 字）。
- **口径**：用户 2026-12-04 令「不要跑全部的，多窗在进行开发，只确认当前窗口的」——全量 `./war3rs.ps1 test`／`build` **未跑**，归 GATE-V；
  全量基线引 GATE-V 读数（隔离树 `70213a2f`＝365 块 3923/1/0，唯一红＝既有菜单 WARP）。
- **不宣称**：U-AIC1＝产品余量位型已与真字节同值（`0x4128000c`）并有全谱 72 条位级锁；NaN/Inf 域与上列未决不作还原完成宣称。

