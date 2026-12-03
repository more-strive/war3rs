# AI1-EV 纯取证窗任务记录（对局线 · E-0330 · battle R71 · 收官 `docs/matrix.md` §3.3 最后一块空白 native 族）

- **日期**：2026-12-03
- **轨道**：TR-BATTLE（对局线 · AI 脚本域 `common.ai` + AI 入口/难度族）
- **性质**：纯取证窗（**零 `crates/` 修改、零 REA job、零 `War3.exe` 启动/attach**；全程零桥 PE32 + Capstone + `evidence/parsers/uc_emu32.py` 真字节执行台）
- **开工基线**：`1d377623`（提交前同步至最新 `HEAD = 412e3f59`〔S3-EV R70〕，顺延 **battle R71**；工作树内并行窗改动 `crates/war3/src/menuflow/*` 与残改 `docs/evidence/e0213.md` 零触碰）
- **目标二进制核验**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（一致）
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（一致）
  - MPQ 生效 `Scripts\common.ai`（`War3Patch.mpq`，prio=8）：98,429 B，sha256 `29f51929ff3c09988a77748dbefea319b72b32bf4bb1a5f6997760a621454818`

## 证据 ID 与资源/REA 依赖

- **新领编号**：**E-0330**（`docs/evidence/e0330.md`，索引头 `327 → 328` 条，无撞号；**正式闭合 `E-0211` 未决⑥**）。
- **查库复用**：`E-0211`（1291 唯一名表与 `0x6f6f5d00` 占位块）、`E-0278` 面⑥（`StartMeleeAI` 初分）、`E-0130`（生效覆盖序 MPQ 链 `War3Patch.mpq → War3xLocal.mpq → War3x.mpq → war3.mpq`）。
- **REA 依赖**：零 REA job；全部采用零桥 Capstone + `evidence/parsers/uc_emu32.py`（Unicorn 2.1.4）。

## 目标与完成面（Q1–Q5 → 契约 AI1–AI5）

1. **Q1｜机械名表对齐与真运行期注册表**：复现 `native_coverage_audit_e0211.rs::family()`（AI 入口/难度 6 名 + AI 专属 124 名 = 130 名），证伪「AI natives 恒为空桩」疑虑——`JassRegisterNative (0x6f7e3710)` 全盘 2,582 处直调严格分为主块 `0x6f1e9a50`（1,167）、语法校验占位块 `0x6f6f5d00`（1,291 全绑 `0x6f70a0c0`）、**运行期真实 AI 注册块 `0x6f892dc0`（124 名 0 桩，由 `0x6f1c9465 → 0x6f892d80 → 0x6f892d90(7 RTTI 4CC) + 0x6f892dc0` 注册进共享全局 JASS native 表）**；对拍生效 `Scripts\common.ai`（123 `native` + 120 JASS 函数，唯一差为 `DebugBreak (0x6f88e5b0)`）；钉死 3 组 VA SHA-1 指纹。
2. **Q2｜启动链、VM 实例、6 线程调度器与 12 槽 LIFO 命令栈**：全尸解析 AI 入口 6 名与 `CAiPlayer`/`CAiThread` 生命周期——`StartMeleeAI ≡ StartCampaignAI`（`0x6f895040` 忽略 `is_melee` 栈参）、三文件编译 `{common.j, common.ai, script}`、二次启动忽略、6 线程槽（`+0x254`）与 `300,000` op 限额、`PauseCompAI` 无下限引用计数（`+0x1d8 != 0` 每 `1.0s` 重试）、12 槽 **LIFO** 命令栈（非 FIFO！满 12 丢弃）、难度位 `0x8000`/`0x10000` 及 10 枚发布版空桩。
3. **Q3｜经济、采集、建造/训练/升级与单位/城镇/费用查询**：全尸解析 32 名经济/城镇/生产/费用 native——`SetProduce` 三路短路、`SetUpgrade` **恒返 `0`**、`HarvestGold`/`HarvestWood` `peons<=0` 早退、`ClearHarvestAI` 位轮转、`GetUnitGoldCost`/`WoodCost` 英雄免费槽门、`GetUpgradeLevel`/`*Cost` 在研 `+1`、4 城 `CAiTownSpot` 与种族分流 `TownWithMine`。
4. **Q4｜攻防波、Captain、守卫点、英雄、单位查询与标志位表**：全尸解析其余 74 名 AI native——16 枚 `CAiPlayer+0x2d0` 标志位（默认 `0x80181`，`SetMeleeAI`/`SetCampaignAI` `0x4000` 反转）与 5 枚 `CAiCaptain+0x6c` 标志位、`AddWaveUnits` 5 组变形别名表、**`CaptainReadiness ≡ CaptainReadinessHP`（忽略 mana、含缺员 `×400` 惩罚）**、`IsTowered`（半径 `1200.0` `>=2`）、`UnitAlive`/`UnitInvis`/`GetHeroId`/`GetHeroLevelAI`。
5. **Q5｜`uc_emu32` 真字节验证与契约 AI1–AI5**：交付静态+真字节双探针与契约 AI1–AI5（清晰切分 headless AI VM/状态机与世界/寻路/战斗反馈边界）。

## 实现范围

纯取证窗，**零 `crates/` 修改**；仅产出探针、摘要、`docs/evidence/e0330.md` 与文档索引/台账更新。

## 未决项（留后续深层行为面，不阻塞首批消费窗 AI2-W）

- `U-AI1`：建造选址（`0x6f8a06c0`）、扩张点评估（`0x6f890110`）与野怪营地评分（`0x6f88f940`）几何核。
- `U-AI2`：`CAiCaptain` 逐帧战术推进与 `LoadZepWave`/`PurchaseZeppelin` 运输状态机。
- `U-AI3`：`CAiPlayer` 周期心跳、`StartGetEnemyBase` `0xd01c2` 扫描、`Fill/ReturnGuardPosts` 与 `Merge/ConvertUnits` 订单组装。

## 验证结果

- `python -I -X utf8 evidence/parsers/probe_e0330_ai_natives_static.py`：**PASS=35 / FAIL=0**；双跑输出 SHA-256 严格一致 `34d2b1bc1b8dc2b32a41206b1ef8f4e66680c00c7d794a63c566e2f92338f8d8`。
- `python -I -X utf8 evidence/parsers/probe_e0330_ai_natives_emu.py`：**VECTORS=78 / PASS=78 / FAIL=0**；双跑输出 SHA-256 严格一致 `eff7f702be92ff1e13c27b842a17287aedfc556399004525d870558afe239b5b`。
- `cargo test --workspace --test evidence_index_format`：**5 passed; 0 failed; 0 ignored**（0.01s；索引头 `328 条`、单段字数/状态枚举/ID 升序/链接全绿）。
