# game_client 世界入口窗任务记录：DotA「进不去游戏界面」（2026-12-11）

写码窗：game_client 组合根/装载核/编译器缺陷刀。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 目标

用户报「现在还是没办法进入游戏界面」，附控制台尾段（`SCENE-CLIFFMODEL`／`SCENE-CLIFFBAND`／`SCENE-SPLATGRID`／`JASS-GATE state=no-source ok=false slots=10 local_slot=1`／`SCENE-ENTITIES placed=5198 … camera=fallback`）后进程无输出返回提示符（地图＝DotA v6.83d，菜单 Play 交接）。定位并修复其进不了世界相位的停点。

## 证据 ID 与依赖

- E-0211 增补J3：三文件单元＋config@装载核（FUN_6f1e99f0，调用点 0x6f1c61fb）先于 begin_world；第三脚本读面 FUN_6f1f0910＝先按名直查、后 `scripts\` 前缀回落（产品单源 `boot::load_with_scripts_fallback`）。
- E-0211 增补K：编译器（寄存器分配器形 FUN_6f7e99f0：取游标/置位/越过在用；数组写发射体 FUN_6f7e9e10）。
- E-0212：DotA 在档性矩阵（顶名 `war3map.j` ○）；本窗增补语料事实 `scripts\war3map.j` 在档（见 `docs/evidence/e0212.md` 消费注记四）。
- E-0231 事实A：世界启动十三段第 11 段 FUN_6f7e3200（JASS VM 会话建立）。
- E-0269 补记八：`GetPlayerName` 串 getter 链尾调体未逐（沿留）。
- 资源：`testdata/WarcraftIIIFrozenThrone`（安装根）、`testdata/DotA v6.83d.w3x`（sha256 `f7bbaad8…2140c`）。

## 根因（三处，逐处复现后修）

1. **编译器死循环（用户所见「无输出挂死」的直接原因）**：数组元素赋值 `0x14` 弹回索引的寄存器从不释放——`set a[i]=…` 每条漏 1 位；DotA `scripts\war3map.j` 第 9884 行起单函数数千条数组赋值，256 位图填满后 `Parser::alloc` 的 `while self.reg_used[next]` 不终止（CPU 空转、内存稳定、零输出）。前缀二分实测：前缀 310,204B 结束、310,253B 起超时，落点＝该函数体内。入库探针实测：函数 `ZE1` 含 1,232 条、`main` 含 3,445 条数组元素赋值（均超 256 位图）。
2. **`constant function` 顶层 Parse 拒**：编译器主循环只处理 `constant native`；DotA 第 29645 行起 80 处 `constant function` 落 `other`＝「单元顶层期望声明」。
3. **JASS 会话门读错源**：`jass_gate_from_source(session.script_runtime().source())` 在菜单 Play 最小装载策略（base_files=["war3map.w3i"]，提交 e7c48803）下恒得 `no-source/ok=false`——而脚本实际由 bootstrap 的 `scripts\` 回落链装载。即使编译通过，`begin_world` 也会在 JassSession 短路→`JASS-FAILED` 码 6。

附带发现（语料事实勘正）：DotA 并非「无 war3map.j」，而是顶名 hash 零命中、`scripts\war3map.j` 在档 3,169,637B（hash slot 230／block#808／flags 0x80010200／zlib 单扇区）。`game_session` 的脚本预读只查顶名，故 `--map` 直载亦落 ReadScript 失败。

## 实现范围

1. `script_runtime/compiler/stmt.rs`：数组元素赋值两支在 `0x12` 后 `free(new)`（弹回寄存器＝语句私有临时，写出即死）。
2. `script_runtime/compiler.rs`：`alloc()` 加 256 位图耗尽结构化拒（`note_unsupported("寄存器位图耗尽")`，引擎耗尽面未取证——不空转）；顶层 `constant function` 与 `constant native` 同形跳过（产品面语法，语料锚）。
3. `game_session/load.rs` ReadScript 段：顶名读失败后按引擎读面同序回落 `scripts\war3map.j`（两读皆失才 `MissingFile`；政策门语义不变）。
4. `bin/game_client/main.rs`：新增 `jass_gate_effective(session_gate, lane_installed, injected_closed)`；bootstrap 成功后取 `chain.script_lane_installed()` 算生效门并写回宿主，与快照不一致时落 `JASS-GATE-EFFECTIVE …` 行；诊断注入位一票关门。JASS-GATE 原行保留为会话快照诊断面。
5. 测试：
   - `tests/jass_compiler_e0211.rs`：＋`dense_array_writes_release_pop_register`（600 条）／＋`constant_function_modifier_compiles_and_runs`／＋`corpus_dota_scripts_fallback_unit_compiles`（语料身份门＋编译面钉值）；临时文件改走自建 TEMP 子目录。
   - `tests/game_session_e0212.rs`：`missing_script_fails_at_read_script_stage` 改由合成无脚本图承载（真 Booty Bay w3i/w3e＋零脚本成员；多成员合成 MPQ 写入器）＋新增 `dota_default_policy_loads_script_via_scripts_fallback`＋`shape()` 补 LMLOAD-SAVEDGAME 两变体穷尽臂（HEAD 既有编译红）＋临时文件改走自建 TEMP 子目录。
   - `tests/game_client_dota_entry_e0211.rs`（新）：菜单 Play 最小装载策略接缝——w3i 独装会话（快照空）→bootstrap 装车道→生效门取车道→`begin_world` 过终门（WorldInitialized）→main 受阻面如实断言。
   - `main.rs` 单元：＋`jass_gate_effective_follows_lane_then_session`。
6. 文档：`docs/evidence/e0212.md` 消费注记四（语料事实＋三处消费＋实测链＋未决）；`docs/EVIDENCE.md` E-0212 行增补列加引用 token「DotA 脚本名位勘正（12-11）」（第 5 格 156/160 字）。

## 验证结果（定向；全量未跑——多窗口令 2026-12-05）

- `cargo test -p war3 --test jass_compiler_e0211`：**42/42 绿**（含三新测；此前 5 条语料测因 TEMP 根写被拦在本机为红，改子目录后绿）。
- `cargo test -p war3 --test game_session_e0212`：**9/9 绿**（改写负例＋新正例）。
- `cargo test -p war3 --bin game_client`：**8/8 绿**（含生效门单元测）。
- `cargo test -p war3 --test game_client_script`：**7/7 绿**（TMP/TEMP 指向可写目录运行；两条 bin 级端到端确认 `--map` 路径不变）。
- `cargo test -p war3 --test game_client_entry`：**8/8 绿**（完整链 `JASS-GATE state=scanned ok=true`→`WORLD-STARTED`→`SCRIPT-MAIN ok`→`GATE-OPENED`→`PRESENTED`；`--jass-gate closed` 仍码 6）。
- 同域回归：`game_session_objdata_e0229` 5/5、`jass_runtime_e0211` 14/14、`mapload_e0212` 11/11、`game_client_ai_g12_e0330` 11/11、`jass_vm_exec_e0211` 7/7、`world_entry_script_e0231` 8/8。
- `game_client_dota_entry_e0211`（新接缝测）：**1/1 绿**（w3i 独装会话快照空→bootstrap 经 `scripts\` 回落装车道→config 码 1→`begin_world` 过终门＝WorldInitialized→main `Blocked`）。
- `evidence_index_format`：**6/6 绿**（E-0212 行增补列加 token 后整格 156/160、单段最长 49/50）。
- 对战图对照实跑（最终二进制，headless，`--map` 提取的 `(2)BootyBay.w3m`）：`SCRIPT-MAIN ok code=1`→帧循环→`PRESENTED quads=18 … world_instances=2011 unit_poses=59`（带/不带 `--open-gate` 两形均呈现；SUMMARY presented=1）。
- 语料探针入库：`evidence/parsers/probe_e0212_scripts_j.py` v1（零桥，共享读取器 `Arch`）双跑 stdout 同 sha256 `1fbfb95d944d11d1…`→摘要 `evidence/summaries/e0212-scripts-j.txt`；挂死锚实测＝函数 `ZE1`（行 8507..10137）1,232 条数组赋值、`main`（行 91235 起）3,445 条。
- `rustfmt --edition 2021 --check` 触及七文件 clean；`cargo build -p war3 --bin game_client` 通过（唯一 warning＝`prmaps_patrol.rs` `erefs` 既有面）。
- 端到端实跑（本机自产 bin，headless）：`SESSION-STARTED players=10`→`JASS-GATE state=scanned ok=true`→`SCRIPT-UNIT third=map:3169637`→`SCRIPT-COMPILE words=1266408`→`SCRIPT-CONFIG ok code=1`→`WORLD-STARTED`→`HERO-MISC installed override=present`→`SCRIPT-MAIN-BLOCKED`（码 8，不假开局）。

## 未决项（沿留，本窗不猜）

1. **`main@世界启动期` 受阻于运行期串模型**（DotA 仍进不了帧循环/游戏画面）：native 桥不产出运行期串——`GetPlayerName`（0x6f1e3d40）串 getter 链尾调体 FUN_6f1ea930 族未转录；`I2S`/`R2S`「运行期串堆不达桥」（平台沿留）。main 可达 457 个非地图调用名桥级分类（空参）＝ArmedOk 381／ArmedReject 12（10 个事件上下文 getter＋I2S/R2S）／TableUnsupported 0／NotInTable 64（Blizzard.j 函数）。
2. `constant function` 引擎侧 LR 规则锚未取（产品面语法）。
3. 数组写弹回寄存器的引擎侧释放无独立锚（推断依据＝原版可编译同脚本）。
4. 菜单 Play 路径无法无头驱动（偏好选中项需真实注册表）——接缝由库级测试钉住；在窗端到端归他机/用户手动。
5. 他窗面：`tests/game_session_pause_play_e0213_e0229.rs` 在 HEAD 因 `PlayRequest.game_type_flags` 新字段缺臂编译红（LMLOAD-SAVEDGAME-W 落库后），本窗未触碰。
6. 环境：rust 测试进程写 TEMP 根 code 5（项目记忆）——本窗只把触及的两个测试文件改走自建子目录，其余既有套件运行时以 `TMP`/`TEMP` 指向可写目录。

## 用户侧现状与操作建议

- DotA：不再挂死；数秒内以清晰结构化行退出（码 8）——已到 `WORLD-STARTED`，卡在 `main` 的运行期串模型（见未决 1）。按「不假开局」纪律，`main` 未完成前不会开跑站/进帧循环，因此**仍不会出现游戏画面**。
- 要现在看到游戏画面：用对战图。把 `war3.mpq` 内 `(2)BootyBay.w3m` 之类提取到安装根 `Maps\` 目录后走菜单 Skirmish→选图→Play，或命令行 `game_client --map <提取的 .w3m> --datadir <安装根>`（对战图 main 已可执行至完成码 1，见 `game_client_entry` 完整链测试）。
