# DOTA-GAME-READY-E0342 取证窗（2026-12-24）

目标：查清本地对局从装载完成到首个 GameTick 及其推进；只改证据、解析工具与记录，不改行为码。
开工基准：HEAD `2891f014d`（origin/main 同值；开工 `git status` clean；`git fetch` 后 `924748199` 为 origin/main，本窗作业树 HEAD=2891f014d＝其祖先，共享文件零他窗在途）。

二进制校验（sha256sum 实跑）：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`；DotA v6.83d `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c`（全部对合）。

## 证据依赖（引用即引，不重证）

- E-0231 事实A/B/C/D/F/G/H、增补二十一（e0231n/n2/n3 记录流跳表）、DOTA-TICK 消费注记、核转注记。
- E-0338 G1/G2/G3（通道键族、GameStart 键站、装载核/槽55、事件发送）。
- E-0335 面板^ v 组（0x4009007f 键 7 站全表、284b10/284c60 一次性 handler、暂停/ESC 站）。
- E-0245 §2/§5/§D（GetPlayerSlotState/ForceEnumPlayers、[player+0x270] 消费）；E-0211 J3、E-0212、E-0319、E-0279。

## 新增 REA 取证（共享 spool `D:/tools/rea-snapshots/rea-job.mjs`；桥冷后 --warm 恢复，9 job 全收）

| job | raw | 调用数 | 状态 |
|---|---|---|---|
| e0342a2-a2-queue-producers | out-20261224085402-…-036a.json | 28 | 成功（首次 job-a 缺 open_binary 报 target_unavailable；按冷重启配方首项 open_binary(Game.dll)+snapshot_path=game127.snapshot 重投 a2 成功；失败输出不入库） |
| e0342b-b-queue-detail | out-20261224090956-…-af0p.json | 19 | 成功 |
| e0342c-c-slots | out-20261224093018-…-if1j.json | 16 | 成功 |
| e0342d-d-stream-fill | out-20261224093227-…-iy1i.json | 13 | 成功 |
| e0342e-e-final | out-20261224093919-…-e4j0.json | 13 | 成功 |
| e0342f-f-gates | out-20261224095054-…-22lq.json | 18 | 成功 |
| e0342g-g-role | out-20261224095320-…-9ss9.json | 16 | 成功 |
| e0342h-h-last | out-20261224100530-…-dg98.json | 18 | 成功 |
| e0342i-i-send1c | out-20261224101711-…-mgzd.json | 17 | 成功 |

另做离线字节/反汇编普查：`push 0x1c` 全 .text（capstone 5.0.7）；`+0x614/+0x628/+0x62c/+0xad0/+0xac8` disp32 全 .text。

## 登记（E-0342）

- `docs/EVIDENCE.md`：新增 E-0342 行，计数 339→340（按 ID 升序置 E-0341 后；会话内空测通过）。
- `docs/evidence/e0342.md`（新）：事实1–5 + 写码窗口回归输入/预期 + 未决①–⑥。
- `evidence/raw/`：9 件新 raw（sha256 见详情档表）；`evidence/jobs/`：9 件 job；`evidence/parsers/probe_e0342_record_slots_gates.py`；`evidence/summaries/e0342-record-slots-gates.txt`（--write/--check 双跑同哈希 `61aa1165…af8`）。
- `docs/tracks/tr-battle.md`：范围行前插 E-0342；R662 流水行前插 R661 前；前沿行 1:1 替换。`.zcode/plans/battle-parity-ledger.md`：追加 R662 节。

## 核心结论

1. 0x1c GameReady 记录分发链闭合：`FUN_6f30ade0` → `FUN_6f307980`→`FUN_6f3098d0`（case 0x1c 站 → `FUN_6f2f7850`，类键 0x4009007f、vftable CNetEventGameReady、cb `FUN_6f310900`）→`FUN_6f30ada0` 双接口；回调 `FUN_6f310900` kind==1 → `FUN_6f312740(4)` 走时门（状态 3 才合转移）。
2. 记录入队（接收侧）闭合：`FUN_6f30bac0` 门 `[env+0x614]∈{2,3}`，游标 `[env+0x628]/[env+0x62c]`，逐块 `[type u8][len u16][payload]`；0x1c → `FUN_6f2fdc90→FUN_6f30ba60→FUN_6f30b940`→`FUN_6f30b920/ce40/ceb0` 环形链入队；0x1e/0x1f 信用补 `[env+0x225c]`；`FUN_6f310f20` = `ade0(1)`→`bac0`→`ade0(1)`。
3. GameTick 注册/首触发：`FUN_6f3551a0` 注册/注销三键（callers `6f1c1f20`/`6f1c2a10`/`6f284b10`/`6f284c60`）；处理器 `6f34d430`→`6f02efc0` 门 `[DAT_6fbb82bc+0x38]==0`；`6f02eef0` 门 `[+0x3c]==0`；步进 `6f036e70` 等读 `[tim+0x4c]&1`/`[tim+0x48]`/`[tim+0x40]`；首 GameTick=`状态≥4 ∧ 预算[env+0x2250]≥0x19 ∧ FUN_6f310f20 返回 1`；三类时间口径（帧 param_1 / 游戏 `[env+0x1c70]` / 脚本定时器 `[族+0x48]` 与 `[tim+0x40]`）。
4. 槽 `[player+0x270]` 写方：`FUN_6f282510`（9B 记录→0/1/2）、`FUN_6f1ca1e0`（预置 4 槽=1）、`FUN_6f1c7fe0`（尾→2）、`FUN_6f284b10/6f284c60`（LEAVE→2）、`FUN_6f2831b0`（1→2）；读面 `0x6f1e3fe0`。
5. 0x4009007e（GameStart 通道键）与 0x4009007f（GameReady 记录类键）无因果；后者只作 `FUN_6f2f7850` 栈值，前者属 CTestGameSetup slot3 / 启动面板级联。
6. 未决：本地直进/菜单 Play 的 0x1c 记录最终写站（`[env+0x614]` 置 2/3 与流缓冲写方）未定位——产品默认停 `WorldInitialized` 结论维持；定时器门/族钟写方、0x270=2 业务名、`FUN_6f306fd0/6f30b8c0` 承载站沿留。

## 验证（定向；全量未跑〔多窗口令 2026-12-05〕）

- `python -I evidence/parsers/probe_e0342_record_slots_gates.py --write` → `WROTE evidence/summaries/e0342-record-slots-gates.txt sha256=61aa1165d7aefe8e1548bd3d7112c2c870ea5b7ffb6bdd4a2b315cff88587af8 bytes=19218`；`--check` → `CHECK OK` 同哈希（双跑同哈希）。
- `python -I scripts/window_stage.py sentinel --fix` 开工/收班均跑。
- 索引格式：证据索引行 7 列/标题 41≤56/状态枚举「部分证据」/开发列 25≤100/增补列 29≤160 自查（会话内按 `evidence_index_format.rs` 同规则机械核对；未跑全量）。
- 未跑 `cargo test`/全量（纯文档+证据窗，多窗口令）；未启动 War3.exe、未 attach、未做视觉判读、未建 worktree。

## 交接备注

- 写码窗可直接使用：E-0342 详情档「写码窗口可直接使用的回归输入与预期（仅已闭合段）」四条；消费站已闭合的 0x1c 记录流回归输入可直接补进 `chain_live_e0231`（本窗未改测试）。
- 未决①运行期观测建议：在他机/用户批准通道下，于 `FUN_6f30bac0` 入口（`0x6f30bac0`）读 `[env+0x614]`、`[env+0x628]`、`[env+0x62c]`、`[env+0xacc]`，在 `FUN_6f30b940(0x1c,…)` 断点观测 0x1c 入队者；或枚举 `FUN_6f30f600` 槽 `[slot×0x304+0x2f8]` 写者与 `FUN_6f30f8e0`（`[env+0x2270]`）等状态位写者，确认本地开跑时 `[env+0x614]` 从何值迁到 2/3。
- 产物保留：`evidence/{raw,jobs,summaries,parsers}/e0342*`、`docs/evidence/e0342.md`、本记录。
