# DOTA-GAME-READY-E0342C 续取证窗（2026-12-25 第二轮）

## 任务目标

在 D:\code\GameCode\war3rs 主目录，闭合原版 1.27.0.52240 本地对局从菜单 Play（DotA v6.83d / 原生 melee 图）和 `-loadfile` 直进到 PLAYING、持续走时与脚本定时器的生产端契约：EvtSched 时钟回调安装/泵/事件槽、`mgr+0x38/+0x3c` 与 `mgr+0x40/+0x44` 堆、`DAT_6fbb81d4` 值源、族 `+0x48` 首到期/重臂/回调序；三路运行期同表。纯取证窗（零 crates 改动）。

## 开工基线

- HEAD `fa0c88d20`（`git fetch` 后 origin/main 同值）；`git status` clean。
- Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（raw subject 复核）。
- 隔离副本 `.local/e0342d/inst_dota`、`inst_melee`（硬链接自 testdata；移除 version.dll/dz_w3_plugin.dll；`Maps/FrozenThrone/(8)Battleground.w3m` sha256 `6955c5d2…b0d`；profile `Tester` 由 UI 建在副本 `Save/Profile1`）。

## REA 取证

| job | raw | 调用 | 状态 |
|---|---|---|---|
| `e0342r-evtsched-producers.json` | `out-20261225090355-job_e0342r_evtsched-owsx.json` | 21 | 20 ok + 1 `0x6f30c8c0` invalid_request（未定义区，零桥 capstone 补齐） |

raw sha256 `98e522567689ec7e12607228b2a2222090906b97e7fbf00da800cf1eb7a41d4a`；job sha256 `a6f6442663ed606ed523c42882e22ddf162e0f0d96d2c3173313db57acc96fc2`。

解析：`evidence/parsers/probe_e0342c_evtsched_runtime.py`（v1）→ `evidence/summaries/e0342c-evtsched-runtime.txt`（19,959 B，`--write`/`--check` 同哈希 `98280996e0943e7bb902b4393a57616b919ac318db6aa5ad91bfccfd8ac71ae6`）。

## 运行期只读采样（见 `docs/evidence/e0342.md` 增补 C）

三路：DotA 菜单 Play、melee 菜单 Play、`-loadfile Maps\FrozenThrone\(8)Battleground.w3m`；另有定时器堆节点 50 样本。产物：
- `evidence/experiments/e0342c-rt-menuplay-dota.jsonl.gz` sha256 `d8dadca5683404885e34ec40f6825d12aa794ec48c474f4f12378878bf992aeb`
- `evidence/experiments/e0342c-rt-menuplay-melee.jsonl.gz` sha256 `29bd2e9b5e581eda0eeb6d3c07c5713cb83dfcc84447324346ac9825a7e413a1`
- `evidence/experiments/e0342c-rt-loadfile-melee.jsonl.gz` sha256 `cdf44ff6380bc90f6882d97a2d1c1fd9504b268e18a5ff442f078cbcd40af746`
- `evidence/experiments/e0342c-rt-timernodes.jsonl.gz` sha256 `8401bce3be0540dbddd4e8253200ac9e1a2663e0cd1544c1d74a2b53db4c8841`

运行期探针源码留外部工作区 `.local/e0342d/`（`probe.py`、`run_rt.py`、`threshold.py`）。

## 关键结论

1. **EvtSched 时钟回调**：`6f30e540` 三连 `FUN_6f057a90(id,thunk,period)`（5→0x6f30c8c0 1.0f、0x18→0x6f30b8c0 1.0f、0x19→0x6f306fd0 0）；`6f30d640` 三连 `6f058060` 拆除；`6f05d5d0` 泵唯一容器 `6f05df90`→`6f057210`→`6f027fb0`；`6f05ae90` 事件槽派发 21 站（0..0x1c）。
2. **时钟源**：`0x6f30c8c0` thunk → `6f154d40`（`[0x6fbdabec]` 非 0 走 QPC×`[0x6fbdabf0]`，否则 GetTickCount）→`6f30ff00`。
3. **管理器门/堆**：`mgr+0x38` 写方 `6f030b10`(清)/`6f030d30`(置)；`mgr+0x3c` 清 `6f030ae0`；`mgr+0x40/+0x44` 两枚 0x54 堆（`6f02c790` ctor：+0x40=0.0f/+0x48=300.0f/+0x4c bit12/+0x44 纪元计数/+0x50 序号）；`6f031ce0` 初装。
4. **三路运行期同表**：均 `env+0x278` 0→1→3→4、`env+0x614/0x610=0`、`tag=POOL`、`mgr+0x38/0x3c=0`、`DAT_6fbb81d4=0`；PLAYING 后 `1c70` ≈1000 游戏 ms/s、`2250` 0..32、`225c` 0..125、`2258` 12..111；`heap0.t40` 同步增长、`s48=300.0`、`seq50` 0→4663；定时器节点 due/timeout/flags/seq 实测，同节点 due 递增（周期重臂）。
5. **未决**：三路均未捕 type 28(0x1c)；`mgr+0x3c` 独立置 1 站未定；`heap1 count=5`（仅 melee）；`[player+0x270]=2` 业务名。

## 验证结果（定向；全量未跑〔多窗口令〕）

- `python -I evidence/parsers/probe_e0342c_evtsched_runtime.py --write` → sha256 `98280996e0943e7bb902b4393a57616b919ac318db6aa5ad91bfccfd8ac71ae6`，bytes=19959；`--check` → `CHECK OK` 同哈希。
- `cargo test -p war3 --test evidence_index_format`：6 passed；0 failed（见下）。
- `python -I scripts/window_stage.py sentinel --fix`：clean。
- 全量未跑（多窗口令）。

## 改动文件

- `docs/evidence/e0342.md`（增补 C）
- `docs/EVIDENCE.md`（E-0342 行增补列 token「＋E-0342B/C续取证」合并段）
- `docs/tracks/tr-battle.md`（R664 流水行前插＋前沿行 1:1 替换）
- `.zcode/plans/battle-parity-ledger.md`（R664 节）
- `.zcode/plans/dota-game-ready-e0342c-20261225.md`（本记录）
- `evidence/parsers/probe_e0342c_evtsched_runtime.py`
- `evidence/summaries/e0342c-evtsched-runtime.txt`
- `evidence/jobs/e0342r-evtsched-producers.json`、`evidence/raw/out-20261225090355-job_e0342r_evtsched-owsx.json`
- `evidence/experiments/e0342c-rt-{menuplay-dota,menuplay-melee,loadfile-melee,timernodes}.jsonl.gz`
