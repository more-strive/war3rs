# JGAP-Q7-W 锦标赛走查 visitor 消费——GetTournamentScore 真臂落码（八问收官面）

日期：2026-12-07；基线：开工 HEAD=e094d30d（对局台账末节 R154）；分支 main；纯消费写码窗（零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）。

## 目标

消费 evidence/summaries/jgap-ev-static.txt §Q7（查库已闭，不重取）＋docs/evidence/e0278.md 增补（2026-11-18 e 批）未决②定谳节：锦标赛分走查 visitor FUN_6f24d610 体级公式落码——产品现拒面（presentation.rs『体未逐』）升级真臂；连带翻面 battle_boolexpr_e0211 三测试件拒面发生器替换＋audit 表翻面。

## 证据 ID 与依赖

| 证据 | 用途 |
| --- | --- |
| docs/evidence/e0278.md 面③（GetTournamentScore 0x6f1e5b40 asm 手解） | 入口链：player 解析门→FUN_6f24d5e0 核＝FUN_6f661060(visitor,&out,0x18,byte[player+0x30]槽,6,0x1f) 走查累加返和 |
| docs/evidence/e0278.md 增补（2026-11-18 e 批）未决②闭 | visitor 体级定谳：[unit+0x5c]&0x40000000 跳过门→累加 FUN_6f66a020()+FUN_6f671380()+max(0,[[unit+0x1f0]+0x8c])（race byte [+0x33]∈'A'..'Z 门）⇒ Σ 玩家单位分（双 stat+英雄分） |
| evidence/summaries/e0278e-parity-gaps.txt（raw §Score visitor 0x6f24d610 伪码全文） | visitor 逐语句：skip 门括全累加体；英雄段=race 门∧skip 门清∧[+0x1f0]≠0 三合取→[[unit+0x1f0]+0x8c]；max(0,·) 正值钳；累加序 max(0,h)+stat2+stat1；visitor 恒返 1 |
| evidence/summaries/jgap-ev-static.txt §Q7 | 查库已闭锚（不重取声明） |
| docs/evidence/e0308.md（E-0308 H1/H6） | [unit+0x1f0]＝'AHer' CAbilityHero 记录指针（FindAbility 快表 0x41486572 真字节）；HeroState.xp＝[CAbilityHero+0x8c]；产品承载 UnitRecord.hero: Option<HeroState>；[u+0x5c]&0x40000000＝幻象位；byte[u+0x33] 产品无字段先例 |
| docs/evidence/e0269f（在档经 units.rs IsUnitType case0 注记） | race byte 产品读法＝obj_id 首字母（unit_id 高字节 is_ascii_uppercase）；is_hero_unit_id 同谓词（world_runtime/hero.rs:38） |
| docs/evidence/e0250.md 沿留清单（:471） | FUN_6f661060＝SEH 通用对象枚举查询（跳表各臂沿留）——产品走查＝owner==slot 的世界单位集非 removed 行（records.rs:111-116 口径） |
| native.rs:90-96 | player 解析门产品近似（PLAYER_HANDLE_BASE+slot 域判别；域外=None ⇒ 解析失败返 0 同形） |
| players.rs GetPlayerStructureCount 臂 | int 返回型 player 门 None→0 先例 |

## 未决项（沿留，不猜）

- FUN_6f66a020/FUN_6f671380 两体**未入档**（查库仅 e0278.md 未决②行＋raw 调用站；E-0264/E-0318 交叉无）＝依赖接口**显式输入**沿留：逐单位注入域，缺行=0 贡献。语义候选（HP/双 stat）不落码。
- walker FUN_6f661060 跳表各臂（e0250 沿留⑳）——走查成员谓词全形（死亡/隐藏过滤）未逐；产品按 owner==slot∧非 removed 承载，偏窄如实登记。
- walker 实参 0x18/6/0x1f 的桶/域语义——未逐，产品不建模。
- race 门与 [+0x1f0]≠0 门在产品合流：UnitRecord.hero.is_some() ⟺ is_hero_unit_id（race 大写同谓词）——两门并集由单谓词承载（引擎两门独立性的第三态面＝非英雄带英雄记录＝产品不构形，如实注记）。
- GetTriggerUnit 发生器选型（连带翻面面）：fire 事件源槽缺席＝引擎缺席面未取证（E-0263 §5 结构化拒，不猜缺席返回值）——「深体未逐型」耐久候选（R138 教训口径）；在途三窗（HUD-W6/Q8B-EV2/UANIM-EV5）零触碰该面。

## 证据契约（写码前钉）

**入口 FUN_6f1e5b40（(Hplayer;)I）**：
1. player 解析门：null/域外 → 返 0（INTEGER 0）。
2. 走查：owner==slot 且 removed=false 的产品世界单位集逐员调 visitor。
3. visitor（ECX=unit, EDX=&out）逐员：
   - skip 门：`rec.flags_5c & 0x4000_0000 != 0` → 全贡献 0（括全累加体——raw 伪码 if 括号层级）；
   - 否则贡献 = stat_a + stat_b + max(0, hero_xp_if_hero)，其中：
     - stat_a/stat_b = tournament_unit_stats 显式注入域 [unit] 行（缺行=0）；
     - hero 段门 = race 大写 ∧ [+0x1f0]≠0 → 产品 = rec.hero.is_some()（is_hero_unit_id 同谓词承载）→ 值 = rec.hero.xp（[+0x8c] 产品锚）；
     - max(0,·) 正值钳（负值→0 贡献）。
4. 返 Σ（INTEGER）。
5. 走查序引擎未钉（整数和可交换）→ 产品 BTreeMap 句柄序（确定性）。

**验收输入/预期**（battle_tournament_score_e0278）：
- T1 和基形：slot1 两单位（'hfoo' stat=(3,5)；'Hpal' hero.xp=120 stat 缺行=0）→ 128。
- T2 英雄分负钳：hero.xp=−40 → 英雄贡献 0（max(0,·)）。
- T3 幻象位跳过括全：单位 flags_5c|=0x40000000 → 双 stat 与英雄分全不计。
- T4 hero 缺行 stat 缺行：非英雄无注入行 → 0 贡献。
- T5 player 门：null → 0；域外句柄 → 0。
- T6 owner 过滤：slot0 单位不入 slot1 的和；removed 行不入。
- T7 多单位可交换和：三单位注入乱序 Σ 与逐序一致（产品 BTreeMap 序确定性钉）。

**连带翻面**：
1. presentation.rs GetTournamentScore 拒臂 → 真臂。
2. melee_e0278.rs structured_rejections_carry_evidence：GetTournamentScore 锚退役（该测试全部锚已随消费刀走空——删测试＋头注登记，先例=R152 SetBlightLoc 退役法）。
3. battle_boolexpr_e0211 三件（walkform/domain/nested）：发生器 GetTournamentScore(null) → GetTriggerUnit()（零参、fire 事件源槽缺席结构化拒＝三调用站均无 fire 窗恒拒；断言「拒:GetTournamentScore」→「拒:GetTriggerUnit」；「首跳 Err、后继两跳 Ok」覆盖不变）；头注发生器选型史补第四棒。
4. native_coverage_audit_e0211：零编辑（动态分类 ArmedReject→ArmedOk 翻面自动呈现；族级锁 ArmedOk|ArmedReject 合并计不受影响；melee_closure_audit_e0269 有臂口径「具名臂含 null 门拒面」两侧均计 armed＝116 不变）。

## 实现范围

- crates/war3/src/script_runtime/tick_exec/native/presentation.rs（真臂）
- crates/war3/src/script_runtime/tick_exec.rs（域字段 tournament_unit_stats）
- crates/war3/src/script_runtime/tick_exec/state.rs（注入 API）
- crates/war3/tests/battle_tournament_score_e0278.rs（新套件）
- crates/war3/tests/battle_boolexpr_e0211/{walkform,domain,nested}.rs（发生器替换）
- crates/war3/tests/melee_e0278.rs（锚退役）

## 验证

聚焦口径：battle_tournament_score_e0278（新）＋battle_boolexpr_e0211（全套三件）＋native_coverage_audit_e0211＋jass_tick_exec_e0211_e0231＋melee_e0278＋melee_closure_audit_e0269＋cargo check -p war3 --all-targets＋rustfmt 触及件。全量未跑（多窗口令 2026-12-05）。

## 任务记录（实现后回填）

### 实现范围（实际落码）

- `crates/war3/src/script_runtime/tick_exec.rs`：域字段 `tournament_unit_stats: BTreeMap<i32,(i32,i32)>`（双 stat 显式输入域，缺行=0）＋ctor 初始化。
- `crates/war3/src/script_runtime/tick_exec/state.rs`：注入 API `tournament_unit_stat_register(unit, stat_a, stat_b)`。
- `crates/war3/src/script_runtime/tick_exec/native/presentation.rs`：GetTournamentScore 拒臂→真臂（player 门→owner∧非 removed 走查→visitor 逐员：幻象位跳过门括全→双 stat＋max(0,hero.xp)）。
- `crates/war3/tests/battle_tournament_score_e0278.rs`：新套件 3 测（锚行机械解析＋和基形/缺行/xp=0 边界＋幻象位括全/player 门/owner·removed 过滤）。
- `crates/war3/tests/battle_boolexpr_e0211/{walkform,domain,nested}.rs`：发生器第四棒 `GetTournamentScore(null)`→`GetTriggerUnit()`（断言「拒:GetTriggerUnit」同步；头注选型史补棒）。
- `crates/war3/tests/melee_e0278.rs`：`structured_rejections_carry_evidence` 摘除（最后一名锚 GetTournamentScore 退役；头注登记退役史全六名）。

### 验证结果（聚焦口径，全量未跑——多窗口令 2026-12-05）

- **环境**：隔离树 `.local/jgap-q7/tree`＝git archive HEAD=e094d30d＋本窗八件叠加、独立 target、testdata Junction。主目录基线被两因弃用：①他窗在途件 `battle_fx_env_e0313d.rs`（M 态，format string :1254 破编译）挡 `--all-targets`——零触碰不代修（R142/R152 先例）；②班中 R155（Q8B-EV2）/R156（HUD-W6）相继落库（HUD-W6 落库后主目录在途面收敛，本窗验证数仍以隔离树为准）。
- **cargo check -p war3 --all-targets**：EXIT=0（首轮 1m27s；fmt 后回填复验 13.77s）。148 warnings 全为既有面（headless/菜单等），本窗八触及件零警告。
- **触及六套件 132 测 0 红 EXIT=0**（fmt 后回填复跑同数）：battle_boolexpr_e0211 80/0（发生器换棒后全套）＋battle_tournament_score_e0278 3/0（新）＋jass_tick_exec_e0211_e0231 23/0＋native_coverage_audit_e0211 15/0＋melee_e0278 10/0（退役一测后 11→10）＋melee_closure_audit_e0269 1/0（armed 116 不变——具名臂两侧口径均计 armed）。
- **audit 翻面读数**：ArmedOk 1186→**1187**／ArmedReject 105→**104**（R145 班在档形 1186/105；本窗翻面 +1/−1 如实；`--nocapture` 实读）。
- **rustfmt**：八触及件 --edition 2021 幂等（复跑八件哈希和不变）；行尾原生保持——CRLF 六件（tick_exec.rs/state.rs/domain.rs/nested.rs/walkform.rs/melee_e0278.rs）、LF 两件（presentation.rs/新套件）。
- 首跑一红无（新套件首轮即绿；`ub` unused 警告当轮修 `_ub`）。

### 未决项（沿留）

- FUN_6f66a020/FUN_6f671380 两体未入档＝依赖接口显式输入（语义不猜）——取证窗候选面。
- walker FUN_6f661060 跳表各臂＋成员谓词全形（死亡/隐藏过滤）＝e0250 沿留⑳延伸。
- 负英雄分钳 0（max(0,·)）按伪码转录；负 xp 状态经 JASS 桥不可达（SetHeroXP 负 diff no-op）＝行为面按可达态验收。
- race 门与 [+0x1f0] 门独立性第三态面（非英雄带英雄记录）＝产品不构形（is_hero_unit_id 同谓词合流）。
- GetTriggerUnit 发生器缺席面（引擎 ctx 缺席读数）＝E-0263 §5 沿留。

### 账目落点

- **落库与竞速事故实录**：本窗主提交 `b1c497e9`（八代码件＋任务记录，四共享文档按当时 HEAD=2cc46520 blob 构造）落库后，同刻 FXENV-U13-W（3760c061）与 UANIM-EV5（470295b5，后自修复复提交 f8a70517 号位改 R158）两窗亦自陈旧基 2cc46520 各建 blob 认 R157 相继落库——两窗陈旧基 blob 整档替换抹除本窗 EVIDENCE token/TRACKS 行/台账节三件（e0278 注记三幸存、八代码件全数幸存）。
- **重放让号（对局台账 R159）**：台账号位在档序 R157=FXENV-U13-W/R158=UANIM-EV5，本窗按重放配方自 HEAD=f8a70517 重建四共享文档增量（e0278 注记三号位勘正 R157→R159 两处＋撞号注记；EVIDENCE token 重挂；TRACKS R159 行头插；台账 R159 节），BLOBFILE 锚唯一预验、历史 CRLF 行字节级保留。
- 号位史总叙：开工（HEAD=e094d30d 末节 R154）拟认 R155→让号（R155=Q8B-EV2/R156=HUD-W6 落库）→拟取 R157 落库（b1c497e9）→三窗撞号 R157 且增量被抹→重放让号实取 **R159**（追加前重读 HEAD=f8a70517 末节=158 核定）。

