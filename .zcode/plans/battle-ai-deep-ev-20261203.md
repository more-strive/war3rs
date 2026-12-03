# AI2-EV 纯取证窗任务记录（对局线 · E-0330 增补一 · battle R72）

- **日期**：2026-12-03
- **轨道**：TR-BATTLE（对局线 · AI 脚本域深层战术面；开工已 Read `INDEX-battle.md`）
- **性质**：纯取证窗（**零 `crates/` 修改、零 REA job、零 `War3.exe` 启动/attach**；零桥 PE32 + Capstone + `evidence/parsers/uc_emu32.py` Unicorn 2.1.4 真字节执行台）
- **开工基线**：`7271d848`（任务书引用基 `5635c6cb` 为其祖先；均为 E-0330 R71 之后，本轮顺延 **battle R72**）；提交基 `ac887e31`（E-0325 增补二 LAN 窗先行落 main，本窗零触碰其文件）。工作树内并行窗在途文件（`docs/evidence/e0213.md` 残改、`battle-hero-item-tail-ev-20261203.md`、`battle-prod-order-ev-20261203.md`、`ui-audio-render-tail-ev-20261203.md` 及对应探针）零触碰；不占新 E-ID。
- **目标二进制核验**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（一致）
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（一致，ImageBase `0x6f000000`）

## 证据 ID 与资源/REA 依赖

- **归属**：仅增补 `docs/evidence/e0330.md`（增补一），不占新 E-ID；闭合 R71 沿留的 U-AI1/U-AI2/U-AI3 主链。
- **查库复用**：`E-0330`（R71 主档 Q1–Q5 与契约 AI1–AI5）、`E-0211` 未决⑥已闭合口径、`E-0250`（世界位置/寻路反馈边界）、`E-0256`（生产队列反馈边界）、`E-0310`（订单下发边界）。
- **REA 依赖**：零 REA job；全部零桥 Capstone 静态锚 + `uc_emu32` 真字节执行。

## 待闭合问题与完成面

1. **Q1｜U-AI1**：`0x6f8a06c0` 建筑落点搜索闸门、`0x6f890110` 扩张金矿评估、`0x6f88f940` `GetCreepCamp` 营地评分——主链闭合（闸门早退、重试事件、扩张无候选 `-1`、营地等级/空中/滞回与句柄出生），评分核内部沿留。
2. **Q2｜U-AI2**：`CAiCaptain` 战术与运输链——`CaptainGoHome 0x6f8a7570`、`CaptainAttack 0x6f8a6580`、`AttackMoveXY 0x6f8a4fa0`、`PurchaseZeppelin 0x6f8aa0a0`、`LoadZepWave 0x6f8a8910`（空组返 `-1`）、阶段半径 `0x6f8a7de0` 闭合；**回城点对 `+0xf8/+0x100` 与广播点对 `+0xfc/+0x104` 拆分**为新勘注。
3. **Q3｜U-AI3**：心跳分发 `0x6f89df90`（事件映射/default 返 0/门位逻辑）、`FillGuardPosts 0x6f89adf0`、`ReturnGuardPosts 0x6f89ef90`、`MergeUnits 0x6f891f20 → 0x6f89d930`、`StartGetEnemyBase 0x6f8a14d0`/`WaitGetEnemyBase 0x6f895be0`、`SuicidePlayer 0x6f8ac150` 闭合。

## 实现范围

纯取证窗，零 `crates/` 修改；新增两个探针与两份摘要，增补 `docs/evidence/e0330.md`，同步 `docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/battle-parity-ledger.md`（R72）与轨道记忆/索引。

## 未决项（沿留，不阻塞 AI2-W 消费窗）

1. `0x6f88f2f0` 选址评分核内部（阈值/权重/地形碰撞查询）。
2. `0x6f890110` 扩张评分逐项权重与 `+0x19c` 缓存刷新条件。
3. `0x6f897cc0` 敌基地候选节点 0xc 字节字段、`0x6f89f5f0` `'lga+'` 类过滤与遍历体。
4. `0x6f8a7de0` `thr >= 100` sqrt 路径（`0x6fbf1934/0x6fbb81dc`）未向量化。
5. `0x6f8a9eb0` ping 写入体、`0x6f8ac550` 自杀定时回调体。
6. `CAiCaptain` 逐帧战术主循环与 `0x6f89ad00`（case4）仅静态锚。

## 验证结果

- `python -I evidence/parsers/probe_e0330_ai_deep_static.py`：**PASS=59 / FAIL=0**；双跑输出 sha256 严格一致 `d1b4baf578902e5a34847644389680c161da13f99ff127f52816f71b603a2ce4`；锚点指纹 `SHA1=9d7e43d15adddaf5354fc15fab00e28c37acb3d3`。
- `python -I evidence/parsers/probe_e0330_ai_deep_emu.py`：**VECTORS=37 / PASS=37 / FAIL=0**；双跑输出 sha256 严格一致 `c3f359fc4badf31dad5c04f9b463bdee94d73d5e4676c27747aa020c557b46e7`。
- 探针脚本 sha256：static `ae27cbb7…4cff`、emu `6dbe985b…1af2c`。
- `cargo test --workspace --test evidence_index_format`：**5 passed; 0 failed; 0 ignored**（表结构/行序/标题与状态/开发增补单段上限/链接全绿）。
