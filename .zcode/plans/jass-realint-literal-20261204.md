# JASS-REALINT-W：整数字面量写入 real 位型转换修正刀（对局台账 R91）

- 日期：2026-12-04；轨道：对局线（TR-BATTLE）；任务书＝本窗会话指令（STOPMAP-W R87「派刀输入 2」承接）
- 性质：纯消费写码修正刀（零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉模型）
- 开工基线：主目录混合树（他窗在途：AIDRIVE-CONT-W〔R90〕、LAN 子屏窗、菜单线）；执行期他窗先后落库，工作树收敛后提交基=aedd92ca（R90 双笔）；本窗只动 `compiler.rs`＋本窗测试＋两处波及钉值＋文档四处
- 目标二进制哈希核对（开工 sha256sum，一致）：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`

## 目标

修复普通近战脚本里整数字面量写入 real 后仍保留整数位型的问题：R87 在两张原版近战图四组样本中观察到补货延迟 120、清场半径 1500、找矿半径 2000 被按整数位型传给 real 消费方，计时器与区域枚举读到极小浮点数（如 120→1.68e-43、1500→2.102e-42）。E-0211 增补 K⑥ 已记录赋值矩阵 real←integer 要插转换，本刀把转换落到 compiler.rs 的全局初值、局部初值、set 写入三个入口。

## 证据 ID 与资源/REA 依赖（全消费，零新增）

- `docs/evidence/e0211.md` 增补 K⑥（`evidence/summaries/e0211k6-nulltype.txt` §2/§5②）：**Set 检查尾 FUN_6f7ebc30 赋值矩阵 `real←{4 插转换,5}`**（case 5|10）——本刀唯一行为依据。
- 本窗核读的既有 raw（零新投）：
  - `evidence/raw/out-20261117020844-e0211k6-c-chain-bllw.json`：FUN_6f7ebc30 全文——`case 5|10` 右值型==4 → `FUN_6f7e87b0(ctx,值)` 替换右值节点后放行；右值型≠4∧≠5 → 0x28 编译错。**与摘要一行差异如实注记**：摘要写「real←{4 插转换,5}」体原文一致。
  - `evidence/raw/out-20261117020222-e0211k6-b-checks2-nhh5.json`：FUN_6f7eb970（NodeCall 检查）逐参环**原文＝实参型==4∧形参型==5 → FUN_6f7eb3d0 插 NodeCast**——K⑥ 摘要 §1「int 形参∧real 实参」与原文方向相反，属勘误候选（归 E-0211 归属窗复核；本刀不涉 call 语境，不受影响）。
  - `evidence/raw/out-20261114073723-e0211k-c-codegen-xrj6.json`：FUN_6f7e9510（NodeCast vt+8 发射体）——子节点求值后原位发射 `0x17{a=reg,imm=0}`，结果型随子节点（NodeCast 节点 +0x10=5）。
  - `evidence/raw/out-20261114051519-e0211j-e-interp-y693.json`：解释器 `case 0x17`——`FUN_6f053b90()` 后 `slot+0x1c=5`＋`FUN_6f7ec660(5,值,0)`；`case 0x25` 整型 `wrapping_neg`／real 符号位异或。
  - `evidence/raw/out-20261115115619-e0211s-op17-ba8p.json`：FUN_6f053b90 全文＝截断式 i32→f32（`|v|` 前导零 nlz、`nlz−8` 移位、`&0x7fffff`、指数 `(0x9e−nlz)<<23`、符号位）。
- 交叉互证（库内既有消费）：E-0250 增补三/增补五（`softfloat::int_to_f32`＝FUN_6f053b90 同源转录＋浮点族无 IEEE 舍入定谳）；E-0328 §4.1 `I2R`（`0x6f1e7230→0x6f053b90`）＋M-I2R1/2 真字节（`i2r(-123456)=0xc7f12000`）；E-0211 增补N N⑤ 勘误（FUN_6f053b90≠0x17 装槽关联不成立——0x17 臂即调它，见 interp 原文）。
- 语料：`testdata/WarcraftIIIFrozenThrone`（本机 1.27）；E-0130 生效覆盖序（War3Patch 166,690/451,847B 胜者）；STOPMAP-W R87 语料闭包事实（real 声明＋整数字面量初值 26 条/非零 12 条）。
- R87 实现错误登记①（`.zcode/plans/melee-stopmap-20261203.md`）：本刀的直接派工来源。

## 实现范围（文件面）

- `crates/war3/src/script_runtime/compiler.rs`：
  - 新增证据位常量 `FN_CAST=0x6f7e9510`／`FN_SET_CHECK=0x6f7ebc30`／`FN_INT_TO_F32=0x6f053b90`；
  - 新增 `int_to_f32_bits`（FUN_6f053b90 自持同形转录——本模块 `#[path]` 零 crate 依赖双编译，不能引 `world_runtime::softfloat`；与库内 `int_to_f32` 同式）；
  - 新增 `match_int_literal_atom`／`try_match_int_literal_expr`／`parse_rhs_expr`：赋值语境右值若恰为「整数字面量＋一元负＋纯括号分组」构成的完整表达式（其后不接二元运算符）且目标型==KIND_REAL(5)，编译期按 FUN_6f053b90 逐位折叠为 `OP_LITERAL KIND_REAL`；
  - 四个调用点接 `parse_rhs_expr`：①局部声明初值（`local real x = 120`）；②set 标量写（`set r = 1500`）；③set 数组元素写（`set ra[0] = 120`——右值经数组支同端口）；④全局 `<init>` 初值（`declare_global`）。
- `crates/war3/tests/jass_compiler_e0211.rs`：新增 3 测（39/39）——
  - `real_assignment_int_literal_three_entries_emission_and_run`：三入口 120/1500/2000 发射序断言（KIND_REAL 0x42f00000/0x44bb8000/0x44fa0000）＋同值 integer/形参/原生 real/-0.0 对照＋运行期读回；
  - `real_assignment_int_literal_negative_and_precision_boundaries`：负字面量（-0/-120/--120/括号）、四种进制、字符字面量、2^24 精度界（16777216/16777217/16777219 截断≠IEEE 偶舍）、i32±MAX/MIN，共 19 样本×3 入口，与 `softfloat::int_to_f32` 逐位对拍；复合表达式 `1 + 2` 左操作数保 KIND_INTEGER；`set real = null` 0x28 矩阵拒不变；
  - `corpus_effective_melee_real_constants_and_events`：Booty Bay＋Lost Temple 有效覆盖份（E-0130 字节长钉值）编译 `bj_STOCK_RESTOCK_INITIAL_DELAY`（120）／`bj_MELEE_CLEAR_UNITS_RADIUS`（1500）／`bj_MELEE_MINE_SEARCH_RADIUS`（2000）及 30/500/3500 同域常量产物＝KIND_REAL；跑至 boot:main 采集 `Family1Armed.due`／`GroupEnumCollected.radius` 精确命中 120.0f/1500.0f/2000.0f 且无 subnormal 残留。
- 波及钉值更新（本刀合法波及，他窗未在途此两文件）：
  - `crates/war3/tests/game_client_script.rs`：words 69592→**69588**（Booty）、注释与断言 70662→**70658**（Plunder）；
  - `crates/war3/tests/world_entry_script_e0231.rs`：words 45226→**45222**。
  - 差额=每图恒 4 字（2 条指令）＝blizzard.j 内两处「负整字面量→real 赋值」：引擎形 `0x0c(b=4)+0x25+0x17` 三条 → 本侧折叠为单条 `0x0c(b=5)`。**槽态逐位等价**（可观察面 {kind 5, value bits} 相同），非逐字节发射对等＝K⑥ null 消费同款「有意偏差」登记。
- 未碰（按任务书边界）：`stream_vm.rs`／`tick_exec.rs`／指令格式（AI 续跑窗属主）；`tests/stopmap/`／`melee_stopmap_e0269`／停点表（停点窗属主）；`docs/EVIDENCE.md` 索引行（他窗在途，账目随收班 blob 构造）；函数实参/返回值/任意表达式的隐式转换（见未决①）。

## 前后读数（任务书验收②；合入后对拍预期交停点窗）

旧码基线（复现跑，`--nocapture` 实录）：

| 图 | 常量产物 | Family1Armed.due | GroupEnumCollected.radius | count |
|---|---|---|---|---|
| booty/lt 同 | bj_STOCK_RESTOCK_INITIAL_DELAY=(4, 0x78)；CLEAR=(4, 0x5dc)；MINE=(4, 0x7d0) | (seq7, **1.68e-43**, bits=120) | (seq3/4, **2.102e-42**, bits=1500)、(seq5/6, **2.803e-42**, bits=2000) | 全 0 |
| lt | 同上逐位同 | 同上 | 同上 | 5（R87 停点面同域） |

新码读数（三测绿后实录）：

| 图 | 常量产物 | Family1Armed.due | GroupEnumCollected.radius | count |
|---|---|---|---|---|
| booty | 全部 (5, 0x42f00000/0x44bb8000/0x44fa0000/0x41f00000/0x43fa0000/0x455ac000) | (seq7, **120.0**, bits=0x42f00000) | **1500.0**/1500.0、**2000.0**/2000.0（bits 0x44bb8000/0x44fa0000） | 1 |
| lt | 同 booty 逐位同 | 同 booty | 同 booty | 5 |

**合入后 stopmap 对拍预期（交停点窗）**：R87 读数异常面 4 键 24 行应清零——`Family1Armed.due` 由 bits=120（帧 -2）变 bits=0x42f00000（=120.0f）；`TimerFire.due` 由 bits=120（帧 0 即 fire）变 120.0f 且**首现帧后移到游戏时 120s（≈帧 4800）**——旧码定时器当帧误触发一次的面消失，长跑内 fire 次数预期 -1；`GroupEnumCollected.radius` 由 bits=1500/2000 变 1500.0f/2000.0f。comp 场景两停点行（D-NOTE/A-UNDRIVEN）随 AI 续跑窗（R90）改形，非本刀面。

## 未决项（空洞如实登记，交取证窗/属主窗）

1. **函数实参/返回值/任意表达式的隐式 int→real 转换未落**：引擎 NodeCall 检查（FUN_6f7eb970）对「实参 int∧形参 real」插 NodeCast（0x17→FUN_6f053b90）；本刀只覆盖三赋值入口的整数字面量。实参为非常量表达式（变量读/调用结果）或 real 形参传 int 时仍按整数位型透传（现存实测案例：R90 窗 `real_arg` 修复的 `Sleep(2)` 同族面）。**落码面需编辑共享 VM**（stream_vm 实现 `0x17` 臂＝截断式 i32→f32＋槽型置 5，或编译器在 call/return/二元语境插发射）——归 AI 续跑窗（stream_vm/tick_exec/指令格式属主）按 K⑥ 摘要 §1 勘误复核后处置；本刀零触碰。
2. **K⑥ 摘要 §1「int 形参∧real 实参」与 raw 原文（实参 4∧形参 5）方向相反**＝勘误候选，归 E-0211 归属窗复核（不影响本刀：本刀消费的是 Set 矩阵 FUN_6f7ebc30，原文与摘要一致）。
3. **FUN_6f7e87b0（Set real←int 转换插入体）体未取**（K⑥ §7③ 沿留）：本刀据「Set 矩阵插转换→NodeCast→0x17→FUN_6f053b90」链条消费，插体自身字节未转录；若后续取证发现插体非 NodeCast 形，可观察契约（槽态 {5, bits}）不变，发射形注记随证据勘误。
4. blizzard.j 负整→real 两处赋值的**源行定位**未逐条指认（words 差额 4 字=2 处由发射层实测钉死；逐行定位 informational，未再投 job）。
5. R87 登记②（`GetPlayerController` 缺省 0/5）、③（登记面陈旧文案）非本刀面，原样沿留。

## 验证结果（实际输出）
- 定向：`cargo test --workspace --test jass_compiler_e0211` **39 passed / 0 failed**（旧码基线：新增 3 测全红——`(4,120)` vs `(5,0x42f00000)`、语料常量 6 键×2 图全 (4,·)、事件 4 键 subnormal 实录；新码全绿）。
- 同域回归（22 套件，全绿）：jass_stream 19／jass_vm_exec 7／jass_runtime 14／jass_trigger 5／jass_enum_rng 19／jass_tick_exec 18／game_client_script **7**（钉值更新后）／game_client_entry 7／world_entry_script **8**（钉值更新后）／world_formation_melee 4／melee_world_units 3／death_source 6／region_fire 5／trigger_journal 5／battle_ai_e0330 56／battle_ai_drive_e0330 20／battle_ai_drive_corpus 4／game_client_ai_g12 11／melee_parity_e2e_b8 4。
- `cargo check --workspace --all-targets`：0 error；rustfmt 四文件 clean。
- 全量门 `./war3rs.ps1 test`：EXIT=101（fail-fast 202 块停；唯一红=`menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`＝R89 同款既有菜单线红，非本刀面）；`--no-fail-fast` 全量补跑：**363 块 3889 passed／1 failed**（唯一红=同一 WARP；R89 基线 363 块 3869/1——零新红，+20 测=本窗 3 测＋R90 窗与停点窗新增）。
- `./war3rs.ps1 build`：**EXIT=0**（release 40.93s）。
- `evidence_index_format`：5/5（EVIDENCE.md E-0211 行增补 token `real←int 字面量三入口消费（R91，12-04 详档）` 复核过）。
- 本窗改动面零新增 warning（18 条 lib warning＝HEAD 既有）。

## 收尾记录（2026-12-04）

- 落库提交 `b9335194`（基 aedd92ca＝R90 双笔；9 文件 825+/14−：源码 1＋测试 3＋证据档 1＋索引/轨道 2＋台账 1＋任务记录 1）。`git show --stat` 核对恰本窗清单；逐文件 blob sha256 与工作树一致 9/9。
- 推送 `4cd45434..b9335194 main -> main`（`git ls-remote origin main` 同哈希）——含同班他窗四提交（R90 AIDRIVE-CONT-W×2、LAN-STATSTRING-Q10 回填、STOPMAP-G12-W×2）一并发布，各自提交信息完整自见。
- `.local/jass-real-lit-20261204/` 保留件：`full_test.log`／`full_test_nofailfast.log`／`build.log`（三门日志）＋`warm1.log`＋`commit-msg.txt`／`backfill-msg.txt`；其余中间件已清理（任务记录内前后读数即基线/修正实录，语料临时件测试自清理）。
- 记忆条目：`war3rs-jass-realint-literal-r91-20261204`（INDEX-battle 首行）。
- 余下：无（未决 5 项见上文，各归取证窗/属主窗/停点窗）。
