# 任务记录：HEROMISC-W 接入本地对局的英雄常量和地图覆盖（2026-12-09）

写码窗（纯消费，零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）。
台账轮次：对局台账 R205（开窗 HEAD=`b511928e`，末节 R204）。

## 目标

完成 P2 普通地图世界启动时的英雄配置供给：把既有 `world_runtime/hero/xp.rs`
的 `MiscGameHeroConstants::parse_misc_text`（安装档+地图覆盖解析）与
`HeroXpTables::from_constants`（XP 表构建）接到 `game_client` 正常地图启动。
执行域现状=`script_runtime/tick_exec.rs` `TickExecCore::new()` 分别建
`hero_constants`/`hero_xp_tables` 两个 Default 值——本窗不改默认值承载，新增
世界启动挂载站的供给安装接缝。

## 证据 ID 与依赖

- **E-0308 Q2/H2**（`evidence/summaries/e0308-hero-static.txt` §1/§2/§4/§4.1、
  `docs/evidence/e0308.md` Q2）：常量来源=生效 `Units\MiscGame.txt`
  （win=War3Patch.mpq，6145B，sha256 `2228cf86…45142b8ff`）；查询优先级
  ①地图覆盖 `war3mapMisc.txt`→②③安装表；`MiscInit_XPTables @ 0x6f02adb0`
  四表建表公式（V2 真字节逐位对拍钉值）；46 项生效键值表。
- **E-0337 MENU-E0337-EV2 ②**（`evidence/summaries/e0337ev2-residues-static.txt`
  A 段、`docs/evidence/e0337.md` 增补节）：挂载链真体=
  `FUN_6f68b6d0`（CCustomData.cpp:0x298，callers={FUN_6f1c5bb0, FUN_6f1c7fe0}
  ＝世界启动编排）→`FUN_6f02a5a0` 配置引导（开 `[0x6fb59308]`=
  Units\MiscGame.txt 基础配置→`FUN_6f021fb0` 单例→`FUN_6f022420` 域填充
  +4=war3map/+8=war3campaign→`FUN_6f02adb0` XP 表）→`FUN_6f0222d0`→
  `FUN_6f6d7d60` 挂载（基 slot2 getter="Misc.txt"→实开 war3mapMisc.txt(+4)/
  war3campaignMisc.txt(+8)；挂载失败=空文档形）。
- **E-0211 J3**（`docs/evidence/e0211.md` 增补J3 + 消费面节）：config@装载核
  （FUN_6f1e99f0@0x6f1c61fb）≠ main@世界启动（FUN_6f1ef710，唯一 caller=
  FUN_6f1c7fe0，e0063 调用点 0x28505b）两站两时点。
- **E-0229**（`docs/evidence/e0229.md` doo 覆盖序节）：覆盖序=世界启动体
  FUN_6f1c5bb0→六库编排器 FUN_6f68b6d0→…→（FUN_6f1c7fe0 体内）main——
  挂载∈[begin_world, main] 已证窗口。
- **E-0231**（事实A 十三段）：begin_world=FUN_6f1c5bb0 单一源。
- **E-0212**：地图档域/E-0098 嵌套挂载面（地图档链首）。
- 既有落码消费面：`world_runtime/hero/{xp,tables}.rs`（E-0308 增补二
  DomainTables 承载注记）、`script_runtime/hero_natives.rs`（20+1 臂，
  XP natives 读 `core.hero_xp_tables`）、`script_runtime/item_natives.rs`
  （domain_tables 访问器先例）。

## 时序定谳（产品接线依据）

引擎序（逐站已证）：装载核期 config → 世界启动 begin_world（FUN_6f1c5bb0
十三段）→ 挂载 FUN_6f68b6d0（含 war3mapMisc.txt 域填充+XP 表重建）→
FUN_6f1c7fe0 → main（e0063 调用点）。产品序=装载核期读档（store 活跃窗）→
`begin_world` 之后 `run_main` 之前安装（已证窗口 [begin_world, main]；
窗内相对序未逐站 pin＝沿留①）。

## 实现范围

1. **英雄执行域最窄接缝**（`crates/war3/src/script_runtime/hero_natives.rs`
   尾部 `impl TickExecCore`）：`install_hero_misc(constants)`——常量与 XP 表由
   同一份输入生成并一起安装；既有 `DomainTables`（物品/商店/专名/物品枚举/
   RNG 字）原位保留，只换常量标量域；`hero_misc_constants()` 读面。
2. **链级接缝**（`crates/war3/src/world_entry/script.rs`）：
   `install_hero_misc_constants(constants) -> Option<HeroXpTables>`（车道缺席
   =None 结构化拒，不静默）。
3. **供给读取**（`crates/war3/src/bin/game_client/script_bootstrap.rs`）：
   `HeroMiscTexts`（base/base_source/base_lossy/map_override/map_override_lossy）
   + `load_hero_misc_texts(store, root)`——基础档=EffectChain 生效链首命中，
   覆盖档=`ChainScriptStore::read_map_file`（地图档域专属）；INI 文本
   from_utf8_lossy（键值 ASCII 域，E-0308 46 键全 ASCII；lossy 旗=结构化记录）。
4. **入口接线**（`crates/war3/src/bin/game_client/main.rs`）：装载核期 stage
   读文本（AI 供给器接管 store 前）；世界启动站（begin_world 成功后、main 前）
   parse+install+结构化行 `HERO-MISC …`；`--map` 与菜单 Play 两路径共用同一站。

## 验收输入与预期

- **安装真档**：EffectChain 读 `Units\MiscGame.txt`＝6145B、sha256
  `2228cf869991d6ec5133e6115c3457903c2f0da9f0d70acc3d2518fe91e5f5bf`（E-0308
  §4 钉值）；parse 表＝V2 钉值 `[200,500,900,1400,2000,2700,3500,4400,5400,5400]`
  等逐位一致。
- **两个普通地图样本（无覆盖）**：war3.mpq 档内 `(2)BootyBay.w3m` 与
  `(2)PlunderIsle.w3m` 提取件——`war3mapMisc.txt` 在档性负事实；供给安装后
  表＝缺省表。
- **单键覆盖（合成地图档域）**：合成 HM3W+MPQ 地图（mpq_sector_table_
  truncation.rs 既有合成归档先例同源）内嵌 `war3mapMisc.txt` 仅
  `NeedHeroXP=150` 单键——need 表 `[150,450,850,1350,1950,…]`，Grant 表不变，
  未覆盖字段 `StrHitPointBonus=25.0` 继承。
- **native 差值（正常脚本主链）**：合成脚本 main 经 CreateUnit('Hamg')+
  SetHeroLevel(u,3)+GetHeroXP 存全局，装缺省常量读 500、装单键覆盖读 450
  （`SetHeroLevel` 内核 `GetLevelNeedXP` 钳制取 need[1]）。
- **重开/换图不渗漏**：装覆盖→同链重装第二覆盖（GrantHeroXP=50 单键）＝整表
  重建（旧键失效）；新建链装无覆盖＝缺省表。
- **缺档/损坏档**：base 缺失（生效链读失败）→缺省常量承载（引擎空文档形）；
  覆盖档二进制垃圾（lossy 后无 `[Misc]` 节有效键）→零覆盖效果；链未装车道
  时 install=None。

## 验证计划（定向）

- 新套件 `crates/war3/tests/battle_hero_misc_e0308.rs`。
- `cargo test -p war3 --test battle_hero_e0308 --test world_entry_script_e0231`
- `cargo test -p war3 --features render --test game_client_script --test game_client_ai_g12_e0330`
- `cargo check -p war3 --features render --bin game_client`
- 更新索引时 `cargo test -p war3 --test evidence_index_format`
- 全量未跑（多窗口令 2026-12-05）。

## 未决项（沿留登记）

1. 挂载在 [begin_world, main] 窗内的精序（FUN_6f1c5bb0 内段位 vs
   FUN_6f1c7fe0 内 main 前段位）未逐站 pin——产品安在窗边界内已证时点。
2. 战役域 `war3campaignMisc.txt`（E-0337-EV2 +8）未消费——范围限普通地图，
   战役覆盖归战役面。
3. 产品读档时点=装载核期（store 活跃窗）vs 引擎开档=挂载体内（世界启动）——
   数据面等价（进程内静态档），时序沿留注记。
4. `war3mapMisc.txt` 若存在于安装 MPQ 的引擎可见性面未证——产品只读地图档域
   （语料无此形态）。
5. `HeroExpRange`/`GlobalExperience` 等 U-H2 沿留键不在 parse 面（照旧）。
6. INI 文本非 UTF-8 走 from_utf8_lossy（键值 ASCII 域机械等价；引擎 INI 读体
   为字节扫描不需 UTF-8）——解释面注记。

## 验证结果

- `cargo test -p war3 --test battle_hero_misc_e0308`：**5 passed; 0 failed**
  （m1 安装真档身份+两普通地图无覆盖；m2 单键覆盖递推表+继承；m3 正常脚本
  主链 native 差值 500→450；m4 重装整表重建+不渗漏+DomainTables 保留；m5
  缺档/损坏档/非法容器面。`--nocapture` 复跑零 SKIP_ENV=语料在档实跑）。
- `cargo test -p war3 --test battle_hero_e0308 --test world_entry_script_e0231`：
  **14 passed; 0 failed** ＋ **8 passed; 0 failed**。
- `cargo test -p war3 --features render --test game_client_script --test
  game_client_ai_g12_e0330`：**11 passed; 0 failed** ＋ **7 passed; 0 failed**
  （AI 供给器回归含 bin 级 Plunder Isle 子进程全链）。
- bin 级结构化行实拍（Plunder Isle 无头启动）：`HERO-MISC-BASE
  source=War3Patch.mpq bytes=6145 lossy=false` → `HERO-MISC-OVERRIDE absent`
  → `WORLD-STARTED` → `HERO-MISC installed base=War3Patch.mpq override=absent
  max_hero_level=10 max_unit_level=20 need[0]=200 grant_hero[0]=100
  grant_normal[0]=25 (world-start mount station, [begin_world, main] proven
  window)` → `SCRIPT-MAIN ok code=1`——站序=读档（装载核期）→begin_world→
  安装→main（已证窗口）。
- `cargo check -p war3 --features render --bin game_client`：EXIT=0 零错误
  （触及件零新警告；lib check 同 EXIT=0）。
- 触及件单文件 rustfmt 幂等（hero_natives/world_entry script/main/
  script_bootstrap/新套件；script_bootstrap.rs CRLF 检出形保持 CRLF）。
- 全量未跑（多窗口令 2026-12-05）。
- 证据勘误候选：e0308.md 头部行内 MiscGame.txt sha256 与探针摘要 §4 不一致
  （m1 以语料实算钉摘要值全绿）——已登记 e0308.md 消费注记三，归属窗核定。
