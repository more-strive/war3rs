# H2-W 写码窗任务记录：对局线英雄域 E-0308 H1–H6 消费（2026-12-01）

- **窗口身份**：H2-W（纯消费写码窗；零 REA job、零 War3.exe 启动/attach）
- **开工基线**：`HEAD == origin/main == 92644a794a9f142e0c633234732f8d2780b54f9b`（工作树干净）
- **目标二进制**：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（与 E-0001 / E-0308 吻合）
- **消费证据 ID**：E-0308（`docs/evidence/e0308.md` 首批可落码契约 H1–H6），引用 E-0211（21 非 AI 英雄 native 注册表）、E-0229（对象库 SLK 字段）、E-0250（软浮点原语与放置链 `FUN_6f03baf0`）、E-0257（`FindAbility` `'AHer'`）、E-0263/E-0247（触发器事件键 `0x80200` 基址）、E-0278（`CachePlayerHeroData`）。
- **资源/摘要依赖**：
  - `evidence/summaries/e0308-hero-emu.txt`（V1–V6 真字节执行台验收向量，sha256 `5120a075dadc52f6eabad41507f1bc0efc2284f78984db381d7b6c7d624719ca`）
  - `evidence/summaries/e0308-hero-static.txt`（静态反汇编与 MPQ 常量摘要，sha256 `be3e89358bd1a7eca3f7421f975758b2ef4950766ecc72b7df77c6dea9f520a7`）
  - `testdata/WarcraftIIIFrozenThrone/War3Patch.mpq` → `Units\MiscGame.txt`（sha256 `2228cf869991178c62666df20c1138eb797a3a9d6a0c23783b5b9e845142b8ff`）

## 实现范围（只认 E-0308 H1–H6）

1. `crates/war3/src/world_runtime/hero.rs` + 子模块 `hero/{xp,attrs,skills,revive}.rs`：
   - **H1**：`is_hero_unit_id`、`PrimaryAttr`、`HeroAbilitySlot`、`HeroState`（挂 `UnitRecord::hero: Option<HeroState>`；幻象 `flags_5c & 0x4000_0000 != 0` 在全部 18 个 `Hunit` native 入口拒）。
   - **H2**：`MiscGameHeroConstants` & `HeroXpTables`（解析 `Units\MiscGame.txt` 并支持 `war3mapMisc.txt` 覆盖，软浮点截断建表）；`AddHeroXP`、`GetHeroXP`、`SetHeroXP`、`SuspendHeroXP`、`GetHeroLevel`、`SetHeroLevel`（含 Lv1 0 XP 传 `target=1` 升 Lv2 200 XP 怪癖）、`UnitStripHeroLevel`（4 步降级与技能回收）。
   - **H3**：`GetHeroStr/Agi/Int(includeBonuses)`（预留 `vt+0x2d4` 绿字扣回钩子）、`SetHeroStr/Agi/Int(val, permanent)`（`SetHeroAgi` 忽略 `permanent`；`Str/Int` 映射 `mode=2/1` 且活体 HP≥1.0）、8 项衍生软浮点增量刷新（含 Str 加血乘 `player_handicap`）。
   - **H4**：`GetHeroSkillPoints`、`SelectHeroSkill`（5 槽含 `'AUfa'→'AUfu'` 别名、`req = reqLevel + (levelSkip ?: HeroAbilityLevelSkip) * curLv`、上限与前置门、能力添加/升级钩子、扣点、双事件 `0x8022a`/`0x8024f`）。
   - **H5/H6**：`ReviveHero`/`ReviveHeroLoc`（5 门控含 `FoodCeiling`、待复活槽移出、接 E-0250 放置链邻位搜索回调接口、满血+`mana0`、清死亡旗、顺序发 `0x8022c/0x80251` 与 `0x8022e/0x80253`；祭坛排队/特效/音效标显式边界不猜）；`CachePlayerHeroData`（`score=(lv*100000+xp)*10+S+I+A`，同分按 `[unit+0xc]` 升序维护单调最优快照）；`SetReservedLocalHeroButtons` headless 计数记录。
2. `crates/war3/src/script_runtime/hero_natives.rs` + `tick_exec.rs` 路由：
   - 接入 20 个已证英雄 native；`GetHeroProperName` 因 U-H1 称谓读取体未闭保留显式 `TableUnsupported` 不猜。
3. 验收测试：`crates/war3/tests/battle_hero_e0308.rs`（全量机械对拍 V1–V6 + 真档 `MiscGame.txt` 解析 + JASS 桥 e2e）。

## 未决项（沿留 E-0308 U-H1..U-H6，不猜测填补）

- `U-H1`：`GetHeroProperName` 称谓分配器与 `Propernames` Profile 串读未闭 → 桥侧保留显式 `Unsupported`。
- `U-H2`/`U-H3`：击杀死亡分经验宿主与 `TWN1..TWN9` 升级数据表读出体未闭。
- `U-H4`：祭坛/酒馆排队复活状态机与英雄死亡入待复活槽上游站未闭 → `ReviveHero` 保留显式边界。
- `U-H5`：物品/光环技能 `vt+0x2d4` 写入面与回血/回蓝修饰器逐帧周期（E-0309 已闭合部分物品面，本刀通过绿字扣回钩子解耦）。

## 验证结果

- **聚焦口径（全量未跑）**：
  - `cargo test --workspace --test battle_hero_e0308`：**7 passed / 0 failed / 0 ignored**（覆盖 `e0308-hero-emu.txt` V1–V6 全部真字节向量、`War3Patch.mpq\Units\MiscGame.txt` 真档解析与 `war3mapMisc.txt` 覆盖、3 英雄×2 等级 8 项衍生 0 ULP、20 个已证英雄 native JASS 桥 e2e）
  - `cargo test --workspace --test native_coverage_audit_e0211`：**2 passed / 0 failed / 0 ignored**（英雄族 `21 | 20 | 1`，`ArmedOk=220 ArmedReject=33 TableUnsupported=1038 NotInTable=0 Panic=0`，唯一未落臂=`GetHeroProperName` 对应 U-H1）
  - `cargo test --workspace --test melee_closure_audit_e0269`：**1 passed / 0 failed / 0 ignored**
  - `cargo test --workspace --test melee_parity_e2e_b8`：**4 passed / 0 failed / 0 ignored**
  - `cargo test --workspace --test attack_chain_e0257_e0247`：**47 passed / 0 failed / 0 ignored**
  - `cargo test --workspace --test evidence_index_format`：**5 passed / 0 failed / 0 ignored**
  - `cargo check --workspace --all-targets`：**exit 0**，本窗新增文件零告警
  - 单文件 `rustfmt --edition 2021`：已对全部新增 Rust 源文件与测试文件执行
