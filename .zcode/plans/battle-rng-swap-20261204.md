# RNG-SWAP-W 任务记录（2026-12-04，对局线·纯消费写码窗：JASS 随机核换对——E-0253 增补二候选池第 1–6 条）

## 目标

产品 `JassRng` 的元素下标读法（E-0253 §7，M1）换成真核：`FUN_6f199400` 对 `0x6f964e48` 随机表的**字节偏移**读法；补 `init(seed)` 与 JASS 流初态；`GetRandomInt`／`GetRandomReal`／`SetRandomSeed` 三臂按增补二·5／·6 落位；自指钉重钉。第 7 条（引擎 45 流与开局补料）只登记不落码。

## 开工核对（2026-12-04）

- `git fetch` 后：本机 `main`＝`4c0cc79f`（任务书引用的增补二提交，在当前 main）；`origin/main`＝`7b0fc312`（落后一笔，与任务书「本机 main 有、origin/main 尚无」一致）。E-ID 核对：`docs/evidence/e0253.md` 增补二全文在 HEAD；摘要三件 sha256 实测＝增补二·2 所载（`e0328-um18-rng-static.txt` `e0ffa3bb…09c11`、`e0328-um18-rng-emu.txt` `fe230651…709c03`、`e0328-um18-softfloat-vectors.txt` `509b6b8b…27ba2`，工作树与 `git show HEAD:` 同哈希）。
- 目标二进制：`testdata/WarcraftIIIFrozenThrone/Game.dll` `e04d1716…09c3a`、`War3.exe` `487622df…e0f2`，均吻合。
- 工作树：含他窗未提交在途——LAN 子屏消费窗（`menuflow/`、`glue/lansession*`、`glue/mapinfo*`、`menu_lan_subscreen_e0331.rs`）、ITEM2-EV（`docs/evidence/e0309.md`、对局台账 R81 节）、共享件 `docs/EVIDENCE.md`／`docs/TRACKS.md`。本窗不碰；正式验证数走隔离树。
- `scripts/window_stage.py sentinel --fix`：`clean (index == HEAD tree)`。
- 对局台账末节＝R83（RNG-EV 取证窗，`4c0cc79f`）：「换核写码窗待开」未被被动过；证据档无更新增补。

## 证据 ID 与依赖

- **E-0253 增补二**（`docs/evidence/e0253.md`，提交 `4c0cc79f`）：·1 定谳、·4 核逐句与五种子 32 步向量、·5 初始化与种子来源、·6 包装与端点向量、·8 换核候选池（＝本窗契约）、·9 未决。被作废读法：§7 元素下标读法、E-0269 §6「1088B＝272 dword」表长、`GetRandomInt`「双序含端点」、`GetRandomReal` 退化门 1.6e-7 与 `soft_add(frac, 0.0)`。
- 摘要：`evidence/summaries/e0328-um18-rng-{static,emu}.txt`、`e0328-um18-softfloat-vectors.txt`；探针 `evidence/parsers/probe_e0328_um18_rng_{static,emu}.py`（在库，未重跑；测试预期值运行期自摘要机械解析）。
- 关联在档：E-0322 Q6（粒子 61 词表、`init(0x12345678)` 索引字）、E-0306（精灵选序 RNG、`init(0x53705269)`）、E-0318 V6（`PlaceRandomUnit` 阈值 ∈ `[0, 总权)`）、E-0328 K-5／RNG-1..3（`init` 打包）。
- REA／运行期：零 job、零 `War3.exe` 启动或 attach。

## 查库结论与牵连面（换核波及的产品位点）

`git grep` 全库（`JassRng|jass_rng|StormRng|SpriteRng|RNG_TABLE|set_rng_state|set_random_seed|GetRandomInt|GetRandomReal|SetRandomSeed|self\.rng|rand_words`）：

- JASS 流在产品里的步进点只有两处：`tick_exec.rs` 的 `GetRandomInt`／`GetRandomReal` 臂；写方＝`set_rng_state`（宿主/测试注入）与 `SetRandomSeed` 臂。其余随机域（英雄称谓 `DomainTables::rand_words`、物品池阈值）走宿主注入字，未接 JASS 流。
- **文件面外牵连①（必改）**：`script_runtime/unit_attrs_natives/q5_q6.rs` `PlaceRandomUnit` 按旧 `GetRandomReal` 的 `[low+span, low+2·span)` 值域做了 `soft_sub(out, total)` 折回（E-0318 消费注记二 V6）。值域改正为 `[low, low+span)` 后该折回把阈值变成负数 ⇒ 多项池恒中首项。处置＝阈值取 `GetRandomReal(0, total)` 原值（依据：E-0318 ⑨／V6「阈值区间 `[0,总权)`」× 增补二·6）。
- **文件面外牵连②（预期红面）**：`tests/battle_misc_ui_flow_e0328_bridge.rs:1257` 钉 `SetRandomSeed(12345)` 调后值＝`0x3039`／`0x7cc4385c`（＝`init` 态）——真字节调后＝`init(seed)` 步进一次（增补二·5，执行 E7：`{a04d0406, 78b82040}`），须改正向。
- `tests/jass_compiler_e0211.rs` 只核桥收到的实参位型，不核返回值，不受影响。`tests/menu_particles_e0326.rs` 用 `StormRng::new`／`.idx_packed`／`RNG_TABLE_E0322`——`render::particle2::StormRng` 的公开形状保持不变（只换内部委托），该测试零触碰。

## 契约与验收输入/预期（先于行为码）

| 面 | 预期来源 | 落点 |
|---|---|---|
| 表＝`0x6f964e48` 起 64 词 | 增补二·4（前 256 B sha256 `ab809fa1…129f`；前 244 B `6f63efe3…1e67eed`） | 新测试 |
| `init(seed)` | 增补二·5；执行 E1 钉 `init(0x53705269)`／`init(0x12345678)`；E-0328 RNG-1..3 | 新测试 |
| 核 32 步×五种子＋末状态 | 增补二·4；执行 E2 | 新测试 |
| 自指状态 `{1, 0x040c181c}` 8 步＋末状态 `{a2ea0640, a0804430}` | 执行 E2 | 新测试＋`jass_enum_rng_e0269` |
| 非对齐读三态 | 执行 E3 | 新测试 |
| `GetRandomInt` 十行向量＋端点沿＋五种子×{(1,10),(0,1)} | 增补二·6；执行 E5 | 新测试＋`jass_enum_rng_e0269` |
| `GetRandomReal` 五行位型＋退化门三例＋自指 `0x4086e5ef` | 增补二·6；执行 E6 | 新测试＋`jass_enum_rng_e0269` |
| `SetRandomSeed` 调后 JASS 流五种子 | 增补二·5；执行 E7 | 新测试＋`battle_misc_ui_flow_e0328{,_bridge}` |
| 软浮点三原语 2000 行 | `e0328-um18-softfloat-vectors.txt` | 新测试 |

预期值全部在测试运行期解析摘要原文（摘要内容以 sha256 锚住），不手抄。

## 落码面（实际）

- **单源核**（`script_runtime/jass_rng.rs` 重写）：`RNG_TABLE`（64 词）＋`TableRng::{from_seed, from_state, next_u32}`（`step_back`＝四计数器减步长、负则加回绕常量；`table_read`＝字节偏移处取小端 4 字节，可非对齐）＋`JassRng`（`from_seed`、`after_set_random_seed`＝`init(seed)` 步进一次、`Default`＝`init(0x69707365)`＝常量 `JASS_STREAM_BOOT_SEED`；`new`／`value`／`index_word`／`next` 保留）。读址上界：任意索引字节 ≤251、初始化态 ≤0xf0（执行 E3），4 字节读恒在 256 B 表内，故不加掩码。
- **委托方（只改引用，公开形状与逻辑不变）**：`render::particle2::StormRng`——`RNG_TABLE_E0322` 改为 `RNG_TABLE[..61]` 的常量视图，`new`／`next_u32` 委托；`glue::seqreq::SpriteRng`——删本地 64 词表字面量，`core: TableRng`，`from_seed`／`state`／`next_u32` 委托。等价证据：`init` 对全部 2³² 种子与两处旧式（`SpriteRng` 魔数式、粒子式）穷举对拍不符 0（`.local/rng-swap-20261204/scratch/init_equiv.rs`，输出 `seeds=4294967296 mismatches=0`）；步进对齐偏移下的读法与旧式逐字相同，五种子 32 步向量四取用方逐一过。
- **`tick_exec.rs`**（任务书面内）：缺省态一行 `JassRng::new(0, 0)`→`JassRng::default()`；`GetRandomInt` 臂——公式不变，span 改回绕安全（`(-2147483648, 2147483647)`→`span+1＝0` 恒首参、仍步进）；`GetRandomReal` 臂——`soft_add(frac, -1.0)`、门 `2.0e-7`（按值定义；位型 `0x3456bf95`／`0xbf800000` 只在 `jass_rng` 单测断言），算术保持 `world_runtime::softfloat`；`set_rng_state` 体不变、注记改实。
- **`SetRandomSeed`**：`world_runtime::misc_ui_flow::math_str::set_random_seed` 改返调后 JASS 流状态；桥臂 `script_runtime/misc_ui_flow_natives/math_str.rs` 体不变只改注记。
- **文件面外（U-S1）**：`PlaceRandomUnit` 阈值折回撤除；`battle_misc_ui_flow_e0328_bridge.rs` 调后钉改正向。
- **重钉**：`tests/jass_enum_rng_e0269.rs`（头注改依增补二；8 步值、零态首步、`GetRandomInt` 六步 `[1,2,8,8,5,6]`、`GetRandomReal` `0x4086e5ef` 与装配式 oracle、倒序值域 `[10,19]`）、`tests/battle_misc_ui_flow_e0328.rs`（RNG-1..3 改钉 `JassRng::from_seed` 打包；U-M18 偏差钉 `rng_step0_adjudication_storm_model_vs_jass_rng` 改正向 `rng_step0_true_bytes_storm_rng_and_jass_stream`，新增调后五向量）。
- **新套件** `tests/jass_rng_core_e0253.rs`（15 测）：`table_is_64_banked_words`、`particle_table_is_a_view_of_the_single_source`（render）、`init_matches_true_bytes`、`initialized_offsets_stay_in_reachable_domain`、`step32_five_seeds_via_single_source`、`self_state_eight_steps`、`unaligned_byte_offset_reads`、`batch_and_long_run`、`get_random_int_true_bytes`、`get_random_real_true_bytes`、`get_random_real_degenerate_gate`、`set_random_seed_post_state`、`jass_stream_default_is_process_start_state`、`softfloat_primitives_match_true_bytes`、`place_random_unit_threshold_is_session_draw`。
- **候选池 7**：不落码（见未决 U-S3／U-S4）。

## 验证结果

全部在隔离树取数：`git archive dbbf6c89`＋本窗文件（独立 `target/`，`testdata` Junction），日志 `.local/rng-swap-20261204/`。

### 先红后绿

重钉测试对旧核（HEAD 的 `crates/`＋重钉后的测试文件）跑出值级红，日志 `red-run.log`：

| 测试 | 红 | 依据 |
|---|---|---|
| `battle_misc_ui_flow_e0328_bridge::math_and_string_bridge` | `SetRandomSeed(12345)` 调后值 旧 `0x3039`／真 `0xa04d0406` | 增补二·5（执行 E7） |
| `jass_enum_rng_e0269::rng_step_sequence_bits` | 自指状态第 2 步值 旧 `0x45b82243`／真 `0x1d8c5687` | 增补二·4（执行 E2） |
| `jass_enum_rng_e0269::get_random_int_bridge` | 第 2 抽旧 3／真 2 | 增补二·6（执行 E5） |
| `jass_enum_rng_e0269::get_random_real_bridge` | 位型旧 `0x40c6e5ef`／真 `0x4086e5ef` | 增补二·6（执行 E6） |

换核＋落臂后全绿（见下）。

### 定向与自查

- 定向 9 套（`targeted-6.log`）：`jass_rng_core_e0253` 15/15、`jass_enum_rng_e0269` 19/19、`battle_misc_ui_flow_e0328` 30/30、`battle_misc_ui_flow_e0328_bridge` 11/11、`menu_particles_e0326` 8/8、`menu_all_screens_seq_e0306` 5/5、`menu_corner_seq_e0306` 7/7、`battle_unit_attrs_e0318` 7/7、`jass_compiler_e0211` 36/36——**138 过／0 败**。
- `cargo test --workspace --lib`：**888 过／0 败**（`lib-1.log`；含 `jass_rng` 模块单测 2）。
- `cargo check --workspace --all-targets`：**0 错**（`check-1.log`）；本窗文件面唯一警＝`tick_exec.rs:4630` `drop(&mut)`，HEAD 既有、非本窗行。
- rustfmt（单文件 `--edition 2021 --check`，11 件）：10 件零 diff；`tick_exec.rs` 两处（L2236／L2389）在 HEAD 版本上同位同数＝既有、未触（任务书面内只许动三臂与缺省态一行）。

### 正式数（隔离树，收班）

- 预热：`cargo test --workspace --no-run` 循环第 8 轮收敛（前 7 轮各有个别测试 exe LNK1104，名单逐轮不同）。
- `./war3rs.ps1 test`：EXIT=101——**199 块 2592 过／1 败／0 忽略**，首红＝既有 WARP `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（fail-fast 止于该套件；相对 AI-DRIVE-W 基线 `1c8edd83` 的 198 块 2575/1 恰 +1 块 +17 例＝本窗新套件 15＋模块单测 2）。
- `cargo test --workspace --no-fail-fast`：EXIT=101——**360 块 3827 过／1 败／0 忽略**，唯一红＝同一 WARP（相对 AI-DRIVE-W 基线 359 块 3810/1 恰 +1 块 +17 例，零新红）
- `cargo test --workspace --lib`：**888 过／0 败**（EXIT=0）
- `./war3rs.ps1 build`：EXIT=0（`Finished release` 1m 31s）
- 提交件终检（正式数之后只动了文档；叠加最终 `docs/EVIDENCE.md` 后，隔离树 `final-check.log`）：`evidence_index_format` 5/5＋定向 9 套 138/0。

### 红面定性

全量回归里唯一的红＝既有 WARP（`menu_panel_alpha_fix_e0307`，未裁决，照实留，与本窗无关——该套件不依赖 `script_runtime`）。换核预期偏差共 4 条（上表），全部改正向且各注依据节号；无「拿不准」项，无回归。

## 未决项与待用户裁决

- **U-S1（待裁决，不阻塞）**：文件面外改动两处——`script_runtime/unit_attrs_natives/q5_q6.rs`（牵连①，行为修正）与 `tests/battle_misc_ui_flow_e0328_bridge.rs`（牵连②，测试钉）。本窗按「换核预期偏差改正向」落最小改动并在此点名；用户若要求文件面从严，这两处可单独回退（回退①须同时回退 `jass_rng_core_e0253::place_random_unit_threshold_is_session_draw`）。
- **U-S2（登记不改）**：JASS 流在原版是进程级单例（`[0x6fbc5fb0]`，同进程所有 VM 共用）；产品仍按 `TickExecCore` 实例各一份。同进程并存多个 `TickExecCore` 且都调 `GetRandom*` 时与原版不同。改进程级单例须动 `tick_exec.rs` 结构与线程安全面，超出本窗「三臂＋缺省态一行」。
- **U-S3（登记不改）**：开局补料（`0x6f280690`／`0x6f280340`：地图旗 `0x8000` 用定值 `'war3'`，否则开局累加器）后置（候选池 7；累加器来源 U-R1 未证）。承载前，缺省初态 `init(0x69707365)` 只对应「进程启动、未调 `SetRandomSeed`、未开局补料」这一段。
- **U-S4（登记不改）**：JASS 流的其余直取站在产品里未接通——称谓串池分配器（`0x6f26c8a0`，E-0308）、地形形变（`0x6f770cb2`，E-0314）、`CItemPool::PlaceRandomItem`（`0x6f222875`，E-0309）、函数 `0x6f1cc1b0`／`0x6f57d920`；引擎 45 流（`0x6f675f30`）亦未承载。
- **U-S5（登记不改）**：`PlaceRandomUnit` 的会话抽取沿用「总权 ≤ 0 不抽」门；原版池核 `0x6f222910` 在总权极小（`|0−total| < 2.0e-7f`）时是否仍步进，E-0318 未列向量。
- 沿用增补二·9：U-R1..U-R6。

## 收班

- HEAD 漂移：开工 `4c0cc79f`→提交前 `dbbf6c89`（其间 `9ac2f6dc`〔RNG-EV 任务记录回填〕、`dbbf6c89`〔ITEM2-EV 增补五〕两笔均纯文档、不触本窗文件）；隔离树建自 `dbbf6c89`。提交前 `git fetch`：`origin/main`＝本机 HEAD＝`dbbf6c89`，开工基 `4c0cc79f` 已在 origin/main 可见。
- 轮号：取 **R85**——R84 已被 REMAIN7-EV 在盘面认领（`e0328.md`／`e0314.md`／`docs/EVIDENCE.md`／对局台账的未提交在途稿均写「R84」，HEAD 尚无）。
- 共享件提交形：blob＝`git show HEAD:`＋本窗增量；盘面＝现盘面＋本窗增量（`e0328.md`、`docs/EVIDENCE.md`、对局台账盘面含 REMAIN7-EV 在途内容，照留不卷入；`e0253.md` 盘面因 `claim` 追加成混合行尾，blob 自 HEAD 字节重建后写回盘面）。施加脚本 `.local/rng-swap-20261204/apply_docs.py`（每锚恰一次断言）。
- 提交：主提交 `ec92a2b0`（代码＋文档一笔，`scripts/window_stage.py commit`，18 件：11 个 Rust 文件＋本记录按路径、6 份共享文档走 BLOBFILE；`git show --stat` 回读相符，提交后六个 BLOBFILE 件均报 `SKIP-WORKTREE-SYNC`——盘面或已等于新 blob，或载有 REMAIN7-EV 在途内容，均未被覆盖）。推送：`git push origin main` rc=0（经全局配置代理，`dbbf6c89..ec92a2b0`），推后 `git fetch` 核对 `origin/main`＝本机 HEAD＝`ec92a2b0`（ahead/behind 0/0）。逐档核对（盘面 vs 新 HEAD）：`e0253.md`／`e0269.md` 盘面＝HEAD；`e0328.md`／`docs/EVIDENCE.md`／对局台账盘面只多 REMAIN7-EV 在途内容；`docs/TRACKS.md` 盘面＝HEAD＋REMAIN7-EV 在途句（其已叠在本窗 R85 句之后）。
- `.local/rng-swap-20261204/`（3.6M）：保留日志（`red-run.log`、`targeted-6.log`、`lib-1.log`、`check-1.log`、`official-*.log`、`final-check.log`、`no-run-1..8.log`）、`scratch/init_equiv.rs`（等价对拍源）、`apply_docs.py`／`fill_task_record.py`／`blob_hunks.py` 与 `docs/` 下的 blob 样本；隔离树 `iso/`（273M，先以 `rmjunction.ps1` 删 `testdata` Junction，`testdata` 实物未动）与独立 `target/`（12G）已删，`rm` rc=0 零残留。

## 文件面

- 计划内：`crates/war3/src/script_runtime/jass_rng.rs`、`script_runtime/tick_exec.rs`、`script_runtime/misc_ui_flow_natives/math_str.rs`、`world_runtime/misc_ui_flow/math_str.rs`、`render/particle2.rs`、`glue/seqreq.rs`、`tests/jass_enum_rng_e0269.rs`、`tests/battle_misc_ui_flow_e0328.rs`、`tests/jass_rng_core_e0253.rs`（新）；证据侧 `docs/evidence/e0253.md`／`e0269.md`／`e0328.md` 文末；`docs/EVIDENCE.md` 三行（E-0253／E-0269／E-0328 增补列，E-0253 开发列）、`docs/TRACKS.md` 三行、对局台账 R85 节、本记录。
- 文件面外（换核牵连，见 U-S1）：`crates/war3/src/script_runtime/unit_attrs_natives/q5_q6.rs`、`crates/war3/tests/battle_misc_ui_flow_e0328_bridge.rs`。
