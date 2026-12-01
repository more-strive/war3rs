# Q1 窗任务记录：任务（Quest）／排行榜（Leaderboard）／多面板（Multiboard）系统取证（E-0311）

- **日期**：2026-12-01
- **窗口角色**：Q1 窗（纯取证，零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach）
- **开工基线**：`HEAD == origin/main == 92644a794a9f142e0c633234732f8d2780b54f9b`（他窗在途 `crates/war3/src/world_runtime/hero*` 与 `battle-hero-consume-20261201.md`，零交集不触碰）
- **目标二进制哈希核对**：
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（一致）
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（一致）
- **新登证据 ID**：**E-0311**（开工前全库 grep 零占用；S1 领 E-0310）
- **目标**：打通 `docs/matrix.md` §3.3 75 个空白 native（Quest 21 + Leaderboard 27 + Multiboard 27）的整块系统，衔接已在库 E-0084（`CQuest`/`CQuestItem`/`CQuestManager` RTTI）与 E-0209（`QuestDialog`/`Leaderboard`/`Multiboard` 对局 HUD 帧族及 `0x1a00c9/ca`、`0x1a0387..89` 事件），交付三套独立数据容器＋状态刷新契约（Q1–Q6）与 `uc_emu32` 真字节验收向量。

## 已有证据引用（查库先行，不重复取证）

- **E-0084**（`docs/evidence/e0084.md`、`evidence/summaries/e0083-dialog-family.txt`）：
  - `CQuest` TD=`0x6fb836ec` COL=`0x6fa76bf0` vt=`0x6f9703c0`（30 槽，ctor `0x6f200e00`，内嵌 `RCString`×3 @ `+0x34/+0x40/+0x4c`）
  - `CQuestItem` TD=`0x6fb836b0` COL=`0x6fa769ec` vt=`0x6f9702a8`（30 槽，ctor `0x6f200f20`，内嵌 `RCString` @ `+0x28`）
  - `CQuestManager` TD=`0x6fb83704` COL=`0x6fa76cf0` vt=`0x6f97044c`（30 槽，ctor `0x6f200fd0`）
  - `CQuestNode` TD=`0x6fb834e4`（无 COL）
  - 对应 `InstanceGenerator`/`TInstanceAllocator` 3 对（`0x6f9703b0`/`0x6f970298`/`0x6f97043c`）
- **E-0209**（`docs/evidence/e0209.md`、`evidence/summaries/e0209-hud-{static,cases,fdf}.txt`）：
  - `QuestDialog`（wrap `0x6f348110`, size `0x1B0`, ctor `0x6f3838e0`, vt `0x6f9936ac`, s3 `0x6f3a05a0` 含 `0x1a00c9/0x1a00ca/0x40060064`, s55 `0x6f396c90` 11 锚, `QuestDialog.fdf`）
  - `QuestListItem`（`CQuestListBoxItem`, vt `0x6f9930ac`, s3 `0x6f296600`）与 `QuestItemListItem`（`CQuestItemListBoxItem`, vt `0x6f9933b0`）
  - `Leaderboard` UI 帧（wrap `0x6f347d90`, size `0x198`, ctor `0x6f381e50`, vt `0x6f99293c`, s3 `0x6f09b470`, s55 `0x6f396aa0`, `LeaderBoard.fdf`）
  - `Multiboard` UI 帧（wrap `0x6f348e30`, size `0x1BC`, ctor `0x6f3bf210`, vt `0x6f99532c`, s3 `0x6f3c1270` 含 `0x1a0387/0x1a0388/0x1a0389`, s55 `0x6f3c08a0`, `MultiBoard.fdf`）
- **E-0211**（`crates/war3/src/jass/native_table.rs`）：全部 75 个目标 native 入口地址与签名
- **E-0251 / E-0292**：JASS 句柄解析门（`FUN_6f1d0dd0` 等）与 `CAgent::vt+0x5c` 销毁/请求槽族

## 计划研究问题

- **Q1**：任务系统（`CQuest` / `CQuestItem` / `CQuestManager`）RTTI、sizeof、字段偏移、位标志、子项链表、`FlashQuestDialogButton` / `ForceQuestDialogUpdate` 触发链与创建→改态→销毁真字节向量。
- **Q2**：排行榜（`CLeaderboard`）对象布局、增删查改、颜色/样式、玩家→行查找、三种排序（Value/Player/Label）键与升降序/稳定性规则、`PlayerSetLeaderboard` 绑定槽与显示/隐藏状态，真字节对拍。
- **Q3**：多面板（`CMultiboard` / `CMultiboardItem`）行列网格存储、扩缩容旧格保留/释放、`GetItem`/`ReleaseItem` 引用计数、单项与批量 `SetItem(s)*`、最小化/显示/全局压制切换及与 E-0209 `0x1a0387..89` 对接，真字节对拍。
- **Q4**：75 个 native 全表逐一归档（纯数据读写已闭 / 依赖 UI 帧渲染留边界 / 空桩或 null 门行为）与首批可落码契约 Q1–Q6。

## 资源与工具依赖

- 零桥 Capstone 反汇编（`evidence/parsers/zero_disasm_cs.py` / `zero_disasm_func.py`）
- Unicorn x86-32 真字节执行对拍（`evidence/parsers/uc_emu32.py`，已过 `--selftest` 10/10）
- 零 REA job、零 War3.exe 启动/attach

## 实现范围

- 纯取证：新建 `evidence/parsers/probe_e0311_quest_board_static.py`、`evidence/parsers/probe_e0311_quest_board_emu.py`（及对应摘要 `evidence/summaries/e0311-*.txt`）、新建 `docs/evidence/e0311.md`，增量更新 `docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/matrix.md` §3.3、`.zcode/plans/battle-parity-ledger.md`。
- 零 `crates/` 行为代码触碰。

## 未决项（推进中更新）

- **U-Q1**：`CQuestManager+0x34/+0x38` 第二链表（`QuestItemNode`）写入站点（21 个 Quest native 无一写入）。
- **U-Q2**：`CMultiboardWar3+0x30/+0x34` 两个辅助指针写入站点（疑似存读档缓存，不阻塞运行期容器）。
- **U-Q3**：`CLeaderboard::slot55` (`0x6f396aa0`) 与 `CQuestDialog` 内部列表帧像素布局细节（归 HUD 渲染线）。
- **U-Q4**：同盟共享资源多面板 `0x1a0389` 周期事件的定时器发包源与 `0x6fbe6e58/5c/88` 缓存生命周期。
- **U-Q5**：`MSVCR120.dll!qsort` 非稳定快排在相等键上的具体置换次序（本窗 `uc_emu32` 执行台以确定性排序驱动 6 个真实字节比较器验证排序键与方向）。

## 验证结果（聚焦口径：纯取证零行为码，全量未跑）

- 静态探针双跑同哈希：`python -I evidence/parsers/probe_e0311_quest_board_static.py --write` → **142/142 PASS, FAIL=0**，sha256=`7098c44aff7b6527582619b39cadfb5872cecd5bf7de1ba945fd7933271cd9c9`（探针 sha256=`9e183c9e…f86ce5`）。
- 真字节执行台探针双跑同哈希：`python -I evidence/parsers/probe_e0311_quest_board_emu.py --write` → **96/96 PASS, FAIL=0**，sha256=`f0dee6248cf02a2523895aa1b082a2c56eab1a45415e5e1e7bbf80dff8de927f`（探针 sha256=`f30b2aa5…e14f955d`）。
- 索引格式回归门：`cargo test --workspace --test evidence_index_format` → **5 passed; 0 failed; 0 ignored**（退出码 0）。
- 零 `crates/` 行为代码改动、零 REA job、零 War3.exe 启动/attach；台账顺延为 **battle R48**（对账基 `40e65e2b`）。
