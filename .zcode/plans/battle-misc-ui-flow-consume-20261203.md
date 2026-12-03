# M2-W → R80：E-0328 非 AI 剩余六族 152/153 native 纯消费写码窗（2026-12-03，M2-W 首发中断＋同日续作窗收口，对局线 R80）

## 目标

纯消费 `docs/evidence/e0328.md` 首批可落码契约 M1–M5，将非 AI 六族 152/153 native 全量入桥；
同时把 Storm!590 `StringHash` 抽入 `storm.rs` 单源并闭合 E-0221 余项（`Ordinal_590` 哈希核
转录）。首发窗完成了 Storm 哈希核（已随用户确认单独提交 `8e74fe6f`）后中断；同日续作窗
从工作区遗留态接手：归属分析→核对目标哈希→查库→补录循环（增补一）→收口写码→文档→提交。

## 证据 ID

- **E-0328**（`docs/evidence/e0328.md`）：§6 契约 M1–M5、§7 勘误 K-1..K-6、未决 U-M1..U-M7；
  消费注记一（本窗续作收口后追加）：增补一登记、U-M8..U-M18 编号表、K-4 撤回、U-M18 RNG
  核冲突定谳。
- **E-0328 增补一**（本窗补录循环产物，挂 E-0328 不占新 E-ID）：
  - `evidence/parsers/probe_e0328_supp1_static.py`（15/15）→
    `evidence/summaries/e0328-supp1-static-asm.txt`，SHA-256
    `f575bc11e911fba426530c5112fe164f6ee3c17d34989d91f5b3ee6c53ff5938`；
  - `evidence/parsers/probe_e0328_supp1_sse_crt_emu.py`（52/52）→
    `evidence/summaries/e0328-supp1-sse-crt-emu.txt`，SHA-256
    `546eecaa952cd3c37160bb7e2dee2062aa6852964f9a1e480b00432155934e71`。
  双锚常量 `E0328_SUPP1_{STATIC,EMU}_SUMMARY_SHA256` 入 `misc_ui_flow::mod`。
- **E-0221**（`docs/evidence/e0221.md`）：事实④ `Ordinal_590 = Storm!590 @ 0x1503aad0`；
  未决 3「哈希核位精确转录」已随 `8e74fe6f` 闭。
- 引用不重证：E-0211（注册表）、E-0278（Dialog/荒地写方在档面）、E-0292（销毁槽定谳）、
  E-0298（世界界）、E-0322（战役位图/粒子 RNG）、E-0327（几何/荒地格网/路径位）、
  E-0250/E-0247（S2R 真值十条）、E-0269（软浮点/acos）、E-0253（JassRng 转录——被增补一
  比对证伪其 GetRandomInt/Real 适配，见 U-M18）。

## 资源 / REA 依赖

- 首发窗双摘要（已核 SHA-256）：
  - `evidence/summaries/e0328-misc-ui-flow-static.txt` = `fc0e1514d574f8ebf26191c2b5ca532620ebf877fd7c261f665cc2f90ef98c28`（69/69）
  - `evidence/summaries/e0328-misc-ui-flow-emu.txt` = `de1d5af31cc93ceac0fb4b9e26f4fedde2d9edf62c31549a6bb37d26b666f3ed`（98/98）
- 续作窗零新 REA job：读盘反汇编用本机 capstone（`.local/m2w_dis.py`，可再生，未入仓）、
  真字节执行用仓库执行台 `evidence/parsers/uc_emu32.py`（unicorn 在 `.local/pylib`）。
  零 War3.exe 启动/attach，全程纯静态＋headless。
- 目标二进制哈希开工核对：Game.dll `e04d1716…d0c3a`、War3.exe `487622df…5e0f2`、
  Storm.dll `f8f519cf…e63eb`（与 EVIDENCE 台账一致）。

## 实现范围（独占文件面）

- 新增 `crates/war3/src/world_runtime/misc_ui_flow/`（七域）：`mod.rs`（聚合根＋153 名权威
  表 `E0328_NATIVES`＋四摘要锚＋族 SHA-1 锚）、`selection.rs`（M1 选择 10）、`dialog_text.rs`
  （M1 对话/文本/电影滤镜/过场 14）、`world_aux.rs`（M2 荒地/传送门/小地图/世界辅助 95 名中
  的世界域）、`math_str.rs`（M3 数学/串/转换）、`tech_upgrade.rs`（M4 科技 4）、`flow_save.rs`
  （M5 流程/存读档/版本/地图标志/作弊/预载/战役）。
- 新增 `crates/war3/src/script_runtime/misc_ui_flow_natives/`（七模块分发桥，M2-W 首发为单
  文件，续作窗拆目录）。
- 修改 `crates/war3/src/storm.rs`（Storm!590 单源，已随 `8e74fe6f` 提交）。
- 修改 `crates/war3/src/world_runtime.rs`、`crates/war3/src/script_runtime.rs`（模块注册）。
- 修改 `crates/war3/src/script_runtime/tick_exec.rs`（分派挂接＋桥辅助块：ctx 注入、replay/
  联机门、timed_texts、荒地逐格 `apply_blight_cells`、tech 计数、`rng_debug_index_word`、
  `MapHostState.version_supported`）。
- 修改 `crates/war3/tests/native_coverage_audit_e0211.rs`（E-0328 锁改判重写）。
- 新增 `crates/war3/tests/battle_misc_ui_flow_e0328.rs`（位级向量＋机械名表，30 测）与
  `crates/war3/tests/battle_misc_ui_flow_e0328_bridge.rs`（桥级行为，11 测）。

## 关键定谳（续作窗）

1. **增补一证伪与改正**：M2-W 首版把 `DisplayTextToPlayer` 时长与 `PreloadEnd` 毫秒按截断式
   软浮点建模；读盘反汇编证伪（两处均 SSE IEEE 就近；`PreloadEnd` 后接 CRT `0x6f7712e0`，
   其 32 位落盘语义＝`__ftoui3`：界内截断、越界取低 32 位回绕、inf/NaN→0）。真字节 52/52
   对拍后改实现：`auto_text_duration` SSE 通道、`crt_float_to_u32_bits`、
   `PreloadState` 并单一超时槽 `timeout_ms`（`[mgr+0x10]` 三写方同址）、ExecuteFunc 空名不
   登记；`CreateCorpse` 确证走软浮点乘（保留并封装 `corpse_facing_rad`）。
2. **K-4 撤回**：M2-W 窗内拟「S2R 8 位尾数」勘误系 IEEE 舍入伪影——§7 原文（9 位尾数）
   为准；S2R 16 向量位级闭合。
3. **结构化拒改判**：空参 141 ArmedOk／7 ArmedReject（产串三名＋宿主无盘三名＋
   VersionSupported 表 `.data` 未初始化段）／5 TableUnsupported（ForceEnum×2＋事件读取
   三名）；审计锁按改判重写（M2-W 首版「153 全 ArmedOk」作废）。
4. **U-M18 RNG 核冲突（阻塞级，不在本窗改）**：`GetRandomInt/GetRandomReal` 产品走
   `JassRng`（E-0253 转录），但 E-0328 RNG-1..3 step0 与 E-0322 Q6 两份独立真字节均匹配
   `render::particle2::StormRng`（seed 0→`0x16be8aa9` vs JassRng `0x3eea5665` 等）；偏差钉
   测试锁分歧位型，改核牵连全库回归归专门刀。

## 未决项

- §7 原有：U-M1（SelectionWar3 跨机同步）、U-M2（.w3z schema）、U-M3（PreloadGenEnd 磁盘
  根）、U-M4（Cheat 动态注册）、U-M5（SetCinematicScene 3D 肖像）、U-M6（SubString start<0
  安全门）、U-M7（ChooseRandomCreep 池源）。
- 续作窗新编号（见 e0328.md 消费注记一）：U-M8（Waygate 换算系数/原点还原体）、U-M9
  （ForceEnum 枚举体）、U-M10（45 流补料）、U-M11（事件读取三名匹配臂）、U-M12（荒地格
  映射——产品近似非原版判式，线索入增补一 S4）、U-M13（Asin 核）、U-M14（Pow 核）、
  U-M15（R2SW 舍入算术）、U-M16（S2R 缩放/S2I 溢出）、U-M17（叙述 VA 与机械表出入）、
  **U-M18（RNG 核冲突，阻塞）**。另沿留：ShowInterface 四态映射、GetWorldBounds 同一性、
  运行期串堆、PreloadGenEnd 尾行、战役档案存储。

## 验证结果

（续作窗收口，聚焦口径，全量未跑——全量归收班/验收级）

- `battle_misc_ui_flow_e0328` **30/30**、`battle_misc_ui_flow_e0328_bridge` **11/11**、
  `native_coverage_audit_e0211` **14/14**（E-0328 锁改判后全绿；R78 留下的技能/订单锁已在
  R79 提交统一更新，本窗只核不改）。桥级快照（--nocapture 实测）：
  `common.j` 1160｜**1120**｜40（ArmedOk=1068, ArmedReject=52）、`NATIVE_TABLE`
  1291｜**1251**｜40（ArmedOk=1199, ArmedReject=52）。
- 增补一探针：static **15/15**、emu **52/52**（判别向量 `0.029f→29`、`3.3f→3300`、
  TXT len=2/7/14 `…cccd`、CORPSE 90°→`0x3fc90fda`）。
- `cargo check --workspace --all-targets` EXIT=0；本窗文件零新增告警（余 115 条均其他窗
  既有）。单文件 `rustfmt --edition 2021` 全过。一次 LNK1104（链接器输出占用），按
  `--no-run` 重试配方收敛。
- 审计索引格式：`evidence_index_format` **6/6**（EVIDENCE 行按 ≤45/≤50 字纪律改写后绿）。
- 聚焦终验电池（触及＋同域 12 套件，一次 LNK1104 重试后收敛）：`battle_misc_ui_flow_e0328`
  30＋`_bridge` 11＋`native_coverage_audit_e0211` 14＋`evidence_index_format` 6＋
  `storm_registry_e0038` 5＋`jass_enum_rng_e0269` 7＋`battle_player_trig_geom_e0327` 55＋
  `battle_ai_e0330` 19＋`battle_unit_attrs_e0318` 8＋`menu_particles_e0326` 7＋
  `particles_e0235` 6＋`melee_closure_audit_e0269` 1 ＝ **169 passed / 0 failed**。
  `cargo check --workspace --all-targets` EXIT=0（单跑）。**聚焦口径，全量未跑**。
- **流程偏差自记**：M2-W 首发窗曾用一次 bash heredoc-python 就地补丁临时探针 Rust 文件
  （ASCII、编译验证）；违「Rust 源一律 Write/Edit 工具」纪律，特此记录，续作窗全程未再犯
  （临时探针 `zz_m2w_probe_tmp.rs` 已于收口删除）。

## 遗留与交接

- 六族收官后，`common.j` 生效面余 40 名 TableUnsupported（含 E-0328 五名显式未取证、
  地形水面 2 名等），归后续取证窗按「查库→投 job→登记」循环补。
- 下一刀建议：**U-M18 RNG 核冲突**（`GetRandomInt/GetRandomReal` 抽样流失真，阻塞级）——
  独立刀做 JassRng→StormRng 换核＋全库回归。
