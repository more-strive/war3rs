# 任务记录：P1-EV 纯取证窗（E-0327｜battle R62｜玩家＋触发器/条件/事件＋组/点/矩形/区域＋计时器/时间四族全链静态＋uc_emu32 真字节对拍）

## 1. 任务目标与范围

- **窗口性质**：TR-BATTLE 纯取证窗（`P1-EV`，零 `crates/` 行为码修改、零 REA job、零 War3.exe 启动/attach）。
- **编号与轮号**：预领 **`E-0327`**（开工 `git grep` 核对全库零占用；提交前再 `git fetch` 复核无撞号/撞轮号），对局台账轮号 **`R62`**（承接 `R61` G2-W）。
- **开工基线**：
  - `HEAD` = `fbb9a143f81aff5dfc6167cce709dd1a72ecebc2`（与任务书基线 ≥ `fbb9a143` 一致）。
  - `War3.exe` SHA-256 = `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（核对一致）。
  - `Game.dll` SHA-256 = `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（核对一致）。
  - 共享 index 哨兵：`python -I scripts/window_stage.py sentinel --fix` → `SENTINEL: clean (index == HEAD tree)`。
- **并行避让清单**（严禁触碰）：
  - 在途 `B10-EV`：`docs/evidence/e0213.md`、`e0247.md`、`e0308.md`、`e0309.md`、`e0310.md`、`.zcode/plans/battle-rejects-k1-ev-*`、`evidence/parsers/probe_e0310_e0309_e0308_e0247_closure*.py`、`evidence/summaries/e0310-e0309-e0308-e0247-closure.txt`。
  - 在途 `U2-W`：`docs/evidence/e0318.md`、`crates/war3/src/world_runtime/`、`crates/war3/src/script_runtime/`。
- **取证范围（五面 Q1–Q5）**：打通 `docs/matrix.md` §3.3 剩余主力四族（以 `native_coverage_audit_e0211.rs::family()` 与当前 `main` 桥实测为准）：
  - **Q1**：四族机械名表对齐、与 `Scripts\common.j` 对齐及入口 VA 有序名表 SHA-1 钉死。
  - **Q2**：玩家族余量（~22 名）全部未转录 native 的对象偏移、钳位/越界门与句柄解析规则（`IsMaskedToPlayer`/`IsLocationMaskedToPlayer` 引用 E-0323 核补完入口门）。
  - **Q3**：触发器/条件/事件族余量（~32 名）——触发器开关/复位/计数/事件上下文、条件/BoolExpr 清理、协程休眠与同步、全部未转录 `GetEvent*` 事件码门控与槽偏移。
  - **Q4**：组/点/矩形/区域族余量（~25 名）——`FirstOfGroup`/`GroupClear`、`MoveLocation`/`GetLocationZ`、`SetRect`/`MoveRectTo*`/`GetRectCenter*`、`Region*`/`IsPointInRegion`（与 E-0267 对齐）、以及 `family()` 落此族的 `SetBlightRect` 等。
  - **Q5**：计时器/时间族余量（8 名）——`ResumeTimer`/`TimerGetRemaining`/`TimerGetTimeout`（对接既有 `CTimer` 布局）、`UnitApplyTimedLife`/`UnitPauseTimedLife`（承接 E-0318 K-1）、`SetUnitTimeScale`/`SetUnitBlendTime`/`SetUnitFacingTimed`。

## 2. 既有证据依赖与查库边界（引用不重证）

- `E-0211`（1291 native 注册表与 `native_coverage_audit_e0211::family()`）、`E-0245`（联盟/槽/Rect/Force 容器）、`E-0263`/`E-0267`（触发器事件源与区域检测）、`E-0292`（`vt+0x5c` 销毁槽族）、`E-0318` K-1（`UnitApplyTimedLife` 归计时器桶）、`E-0323`（`IsMaskedToPlayer`/`IsLocationMaskedToPlayer` 共享 `FUN_6f1c3010` 核）。
- REA 依赖：零 REA job；全程采用零桥 Capstone 静态反汇编与 `evidence/parsers/uc_emu32.py`（Unicorn x86-32）执行 `Game.dll` 真字节对拍。

## 3. 计划产物与文件面

- `evidence/parsers/probe_e0327_player_trig_geom_timer_static.py`
- `evidence/parsers/probe_e0327_player_trig_geom_timer_emu.py`
- `evidence/summaries/e0327-player-trig-geom-timer-static.txt`
- `evidence/summaries/e0327-player-trig-geom-timer-emu.txt`
- `docs/evidence/e0327.md`（含首批可落码契约 **P1–P5**、勘正候选与未决清单）
- 共享文档增量更新（走 `HEAD + 增量` 构造 blob）：`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/matrix.md`、`.zcode/plans/battle-parity-ledger.md`

## 4. 进展与未决项

- **已完成（Q1–Q5 全链静态＋`uc_emu32` 真字节闭环）**：
  - Q1：机械复现 `native_coverage_audit_e0211.rs::family()` 与 `Scripts\common.j`（166,690 B，sha256 `9cb04da1…cde924`，1,160 native）对齐，87 `common.j` / 89 全表（玩家 22/24，仅注册表 2 名为 `GetPlayerStartLocationX/Y`；触发器/条件/事件 32；组/点/矩形/区域 25；计时器/时间 8），合并指纹 `ALL_89_VA_SHA1=7aff2e1f0b189f845ba44b7373e2b846af2b76db`、`ALL_87_VA_SHA1=7564f28d924ef1c865cc66e205c7a34c63a1a82a`。
  - Q2–Q5：全链二/三级 callee、软浮点常量表（BSS/rdata 16 项）、25 臂 `GetPlayerScore` 跳表、全部 `GetEvent*` 事件码门控（含 `GetEventDetectingPlayer` 原版 1.27 恒返 0 bug 与 `GetEventPlayerChatString*` 内部转发码 `0x80260`）、`Region*` 格量化与矩形 `max+1` 闭区间、`SetBlightRect` 128 格对齐＋`0x20` 位、`UnitApplyTimedLife` 7+1 族 4CC＋人口退还＋到期 `vt+0x124(0.0f)` 致死、`SetUnitFacingTimed` `0.1f` 门与 `0.03s` 步长全部完成静态与 `uc_emu32` 真字节对拍。
  - 交付：`docs/evidence/e0327.md`（含首批可落码契约 **P1–P5**、对 E-0245 两处勘正候选与残余未决 U1–U4），同步 `docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/matrix.md` §3.3、`.zcode/plans/battle-parity-ledger.md`（R62）。
- **残余未决项**（详见 `docs/evidence/e0327.md`）：
  - U1：`SetPlayerHandicap` 单位最大生命回调 `0x6f1da800 -> 0x6f64ca50` 血量比例细节；
  - U2：`GetPlayerScore` 臂 22 (`0x6f248bb0`) 与 `[player+0x2d0]` 统计源；
  - U3：`SetBlightRect` 荒地迷雾刷写 `0x6f473a70` 视觉过渡与不死建造联动；
  - U4：`TriggerSyncReady` `CNetCommand 0xa0063` 联机锁步包结构（按立项后置）。

## 5. 验证结果

- **静态探针（双跑同哈希）**：`python -I evidence/parsers/probe_e0327_player_trig_geom_timer_static.py --write && --check` → **`PASS=199 FAIL=0`**；`evidence/summaries/e0327-player-trig-geom-timer-static.txt`（22,302 B，317 行）`sha256=3d8d62a57b1b8d9eeccc56b69c672bdd3b0b5292f11fb4e8fe6d3bf8f0bc4ab0`。
- **真字节探针（双跑同哈希）**：`python -I evidence/parsers/probe_e0327_player_trig_geom_timer_emu.py --write && --check` → **`PASS=93 FAIL=0`**（A=31 ＋ B=24 ＋ C=19 ＋ D=18 ＋ ID=1）；`evidence/summaries/e0327-player-trig-geom-timer-emu.txt`（5,924 B，105 行）`sha256=5b7ccdea10ec7e9403d1d3841c7e4607b488a808266ffa6d136eb52d415b4512`。
- **索引格式守卫**：`cargo test --workspace --test evidence_index_format` → **5 passed / 0 failed**（`表结构`、`列内容_标题56状态枚举日期规范`、`行序_id升序且唯一`、`列内容_开发增补单段上限`、`链接_格式与详情档在档` 全绿）。
- **纪律核查**：零 `crates/` 行为码触碰、零 REA job、零 War3.exe 启动/attach、并行窗文件（`B10-EV`/`U2-W`/`E-0328`/`E-0329` 等）零触碰。
