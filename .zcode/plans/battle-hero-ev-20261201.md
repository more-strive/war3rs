# H1 窗任务记录：对局线英雄系统（E-0308）纯静态全链取证

- 开窗日期：2026-12-01
- 窗口身份：H1（纯取证，零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach）
- 开工基准：HEAD = origin/main = `38e59e60118321c4fdc553c1075fb1d214ba9011`（工作树干净）；提交前对齐最新 HEAD = `a40cd9fdf8076696788d9ecd46f5d1e596be2815`（B8-W R43 落地，故本窗台账顺延为 **R44**）
- 目标二进制核对：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 = `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（吻合 E-0001）
  - `testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 = `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（吻合 E-0001）
- 证据号核定：**E-0308**（开工与提交前两次全库检索零占用）

## 目标

打通 `docs/matrix.md` §3.3 空白核心玩法面「英雄系统（Hero：经验／等级／三围属性／技能点／复活）」的静态全链，覆盖全部 21 个非 AI 英雄 native（入口已在 E-0211 / `crates/war3/src/jass/native_table.rs` 钉定），以零桥 capstone 反汇编 + `uc_emu32` 真字节执行台 + 本地四档 MPQ（`Units\MiscGame.txt` / `Units\MiscData.txt` / `Units\UnitBalance.slk` / `Units\UnitData.slk` / `Units\UnitAbilities.slk` / `Units\AbilityData.slk` / `Scripts\common.j`）解析，回答 Q1–Q5（每问明确「可落码分支／仍阻塞分支」，所有数值公式均经 `uc_emu32` 真字节对拍），交付首批可落码英雄系统契约（H1–H6）与双跑同哈希验收向量。

## 查库先行结果与证据依赖

- 已引用既有证据（不重复取证、不改原档）：
  - **E-0211**：全部 21 个非 AI 英雄 native 注册入口与签名；JASS 事件常量键域。
  - **E-0229**：`UnitBalance.slk`（`STR/STRplus/INT/INTplus/AGI/AGIplus/HP/manaN/mana0/level`）与 `UnitAbilities.slk`（`abilList/heroAbilList`）装载带。
  - **E-0250**：地图钳制 `FUN_6f02f150`、放置链邻位搜索核 `FUN_6f03baf0`、格架吸附 `FUN_6f211780`、位置写入 `FUN_6f03f020` 与截断软浮点 ABI（`0x6f0527e0`/`0x6f0529d0`/`0x6f0528b0`/`0x6f052af0`/`0x6f052f30`/`0x6f053b90`/`0x6f054060`）。
  - **E-0251**：JASS native null 门与 AGILE 句柄解析门。
  - **E-0257**：`FUN_6f46f440`（FindAbility 快表五槽，含 `0x41486572` = `'AHer'` → `[unit+0x1f0]`；注：`e0257.md` L572/L627 拼写 `'AHre'` 已在 `e0308.md` 记勘误候选，不改 `e0257.md`）。
  - **E-0263 / E-0247**：触发器事件发射核 `FUN_6f245080` 与事件键表。
  - **E-0278 面⑥**：`CachePlayerHeroData (0x6f1da970)` → `FUN_6f23e390` 重建 `[player+0x2e4..0x2ec]` 最佳英雄快照与 `FUN_6f23e570` 锦标赛分缓存。
- 生效资源来源（全部由 `War3Patch.mpq(8)` 在四档覆盖序中胜出）：
  - `Units\MiscGame.txt`（6145B，sha256 `2228cf869991178c62666df20c1138eb797a3a9d6a0c23783b5b9e845142b8ff`——英雄全部 46 项常量的真实归属档；`Units\MiscData.txt` 2248B 零英雄 XP/属性键）
  - `Units\UnitBalance.slk`（616820B，836 行 / 89 名英雄）、`Units\UnitData.slk`（309954B）、`Units\UnitAbilities.slk`（79235B）、`Units\AbilityData.slk`（828693B）、`Scripts\common.j`（166690B，12 枚英雄事件常量）

## 实现范围（纯取证，零 `crates/` 行为码）

- 新增正式取证产物：
  - `docs/evidence/e0308.md`（E-0308 详情档：21 名 native 总表、Q1–Q5 事实与可落码/阻塞分支、首批可落码契约 H1–H6、E-0257 勘误候选、未决 U-H1..U-H6、认领块）
  - `evidence/parsers/probe_e0308_hero_static.py`（静态反汇编＋结构＋MPQ 四档解析探针）
  - `evidence/parsers/probe_e0308_hero_emu.py`（`uc_emu32` 真字节执行台 V1–V6 对拍探针）
  - `evidence/summaries/e0308-hero-static.txt`
  - `evidence/summaries/e0308-hero-emu.txt`
- 共享文档增量（均基于最新 HEAD 构造纯 LF 增量 blob 提交，不卷入他窗改动）：
  - `docs/EVIDENCE.md`（索引计数 `306→307` + 末尾新加 `E-0308` 一行）
  - `docs/TRACKS.md`（仅 TR-BATTLE 范围行追加 `/0308(...)` 与前沿行补英雄线一句）
  - `docs/matrix.md`（仅 §3.3 英雄行更新证据号、状态与未决）
  - `.zcode/plans/battle-parity-ledger.md`（文末追加 `R44` 节）

## 未决项（同步登记于 `docs/evidence/e0308.md`）

1. **U-H1**：称谓分配器 `FUN_6f26c800` 与 `Propernames` Profile 读体 `FUN_6f325590`。
2. **U-H2**：战斗击杀死亡分经验宿主（`HeroExpRange=1200` / `GlobalExperience` / `MaxLevelHeroesDrainExp` / `BuildingKillsGiveExp` / `SummonedKillFactor`）。
3. **U-H3**：`TWN1..TWN9` 多英雄主城经验倍率读出体 `FUN_6f327450`/`FUN_6f327400`（仅战斗击杀通道启用，JASS native 不触发）。
4. **U-H4**：祭坛/酒馆排队复活状态机（计时/扣费/退款/`0x6f3dac10`）及英雄死亡入待复活槽 `[player+0x2b0/+0x2b4]` 的上游调用站（对接 E-0247）。
5. **U-H5**：物品/光环技能 `CAbility vt+0x2d4` 绿字加成源与回血/回蓝修饰器 `0x6f4007b0`/`0x6f404e60` 在逐帧回复泵中的结算周期。
6. **U-H6**：待桥复核项（若后续 REA 桥预热，可按需补录核心体 Ghidra 伪码与全库 xrefs）。

## 验证结果（聚焦口径：零行为码不跑全量）

- `python -I evidence/parsers/probe_e0308_hero_static.py --write` 双跑：
  - Run 1 & Run 2 均 **PASS=123/123, FAIL=0**；
  - `evidence/summaries/e0308-hero-static.txt` 双跑同 sha256：`be3e89358bd1a7eca3f7421f975758b2ef4950766ecc72b7df77c6dea9f520a7`（14316B）。
- `python -I evidence/parsers/probe_e0308_hero_emu.py --write` 双跑：
  - 内含 `uc_emu32.selftest` **10/10 PASS** + 向量自检 **PASS=62/62, FAIL=0**（全部 6 组 V1–V6 均于 Game.dll 真实 x86-32 字节执行，衍生属性经 E-0250 截断软浮点位级模型 0 ULP 精确对拍）；
  - `evidence/summaries/e0308-hero-emu.txt` 双跑同 sha256：`5120a075dadc52f6eabad41507f1bc0efc2284f78984db381d7b6c7d624719ca`（4751B）。
- `cargo test --workspace --test evidence_index_format`（日志 `.local/h1_hero/evidence_index_format.log`）：
  - **EXIT=0，5 passed; 0 failed; 0 ignored**（0.47s）。
- 聚焦口径，全量 `./war3rs.ps1 test`/`build` 未跑（纯取证窗零行为码改动）。
