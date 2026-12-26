# E-0344 取证任务记录：本地玩家链与装载完成位的来源（2026-12-26，纯取证窗 08）

## 目标

只追本地菜单 Play 与原版 `-loadfile` 两路中：NetProviderLOOP/NetClient 0x290 会话实例、玩家链 `[client+0x11c]` 构造/摘除、`rec+0xb4` 标识、`[client+0x148]` 本机记录及门、完成位 `[rec+0x80]&1` 写入及重复/失败/注销行为；以 `FUN_6f860d70`、`6f8620e0`、`6f859e60` 为锚，先从 E-0341 既有 raw 还原 `6f8620e0` 全体与调用语境，再补 LOOP 本地入口和写站；区分本机/其他参与者、玩家完成通知/全员完成/屏幕 Ready 三业务域；向 W4 的 `LocalReadyParticipant` 交两路矩阵口径与待证输入；R667 的 0x1c 载荷与运行期捕获直接引用；不修改在途 E-0343 解析器/产物并让开 E-0343 号位。

## 证据 ID / 轨道 / 索引

- 新建 `E-0344`（部分证据）：详情档 `docs/evidence/e0344.md`；索引 `docs/EVIDENCE.md` 新增 E-0344 行（索引计数 340→341；标题/开发列在字数限内），登记后跑 `evidence_index_format` 回归。
- 轨道 `docs/tracks/tr-battle.md`：范围行加 E-0344；顶部流水区新增 R669；待取证行追加 E-0344 状态 token（待证 P1–P6 见详情档）。
- 未触碰在途窗文件：`evidence/parsers/probe_e0343_upstream_matrix.py`、`evidence/summaries/e0343-upstream-matrix.txt`（只读其产物作相邻接口）；未占 E-0343。

## 资源 / REA 依赖

- 目标二进制（SHA-256 实测对合）：`testdata/WarcraftIIIFrozenThrone/Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`；`War3.exe` `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`。
- REA：共享 Game.dll 会话 + 共享 spool，`D:/tools/rea-snapshots/rea-job.mjs` 同窗批投 3 job（未切他窗会话、未启冷桥、未停共享进程；均成功）：
  - `evidence/jobs/e0344-local-player-chain.json`（41 批解 + 19 汇编 + 36 callers）→ `evidence/raw/out-20261226070425-e0344-local-player-chain-xosw.json`（sha256 `a648ce63…c12e3`）。
  - `evidence/jobs/e0344-local-player-chain-b.json`（20 批解 + 2 汇编 + 12 callers + 1 containing）→ `evidence/raw/out-20261226071431-e0344-local-player-chain-b-6xt0.json`（`50734fb0…03868`）。
  - `evidence/jobs/e0344-local-player-chain-c.json`（4 批解 + 4 汇编 + 5 callers）→ `evidence/raw/out-20261226072034-e0344-local-player-chain-c-ttk7.json`（`36022186…3919`）。
- 解析/摘要：`evidence/parsers/e0344_local_player_chain.py`（v1）→ `evidence/summaries/e0344-local-player-chain.txt`（23,551 B，sha256 `5cc4f94a88e558b2faf64701be4f6356c043430ca9acc28c44836c3bcf7c3d43`；`--write`/`--check` 双跑同哈希，谓词 `predicates_fail=0`、站点 `station_fail=0`）。
- 既有 raw 复用（零重证，按址从 `evidence/raw` 读取）：`6f8620e0`（ev26-b）、`6f859e60`/`6f85b2e0`/`6f85cde0`/`6f864630`（ev24-d 等）、`6f860d70`（ev36-b）、`6f2d8970`/`6f2850c0`/`6f281330`（e102b）、`6f287510`（e0212e）、`6f2cbe60`/`6f28?`（e102b）、`6f2856d0`（e109c）、`6f1c7530`（e102b）、`6f283430`（e0229b）、`6f30d7a0`（e0231k）、`6f845d60`/`6f845970` 等本窗新 raw。运行期佐证直接引用 E-0342 增补 B/C（`evidence/experiments/e0342b-rt-menuplay-summary.md`）；0x23/0x1c 线格式与 R667 捕获引 E-0325 ⑦/E-0341/E-0342 D1/R667。

## 复用接口 / 上游交接

- 复用既有反汇编/PE 静态阅读与 `evidence/raw` 读取方式；新增解析器遵循 `evidence/parsers/probe_e0343_upstream_matrix.py` 风格的 `--write`/`--check` 与谓词核对口径（未改其文件）。
- 向正式开局窗/W4 交（不落产品码）：
  - `LocalReadyParticipant` 字段口径：参与者=链`[sess+0x11c]` rec；`pid=[rec+0xb4]`；玩家号=`[rec+0x44]`；姓名 `+0xb5..`（len `+0xc5`）；完成位 `[rec+0x80]&1`（唯一写站 `6f860e30`，门 state==6＋本机门 `rec!=[sess+0x148] ∨ rec&0x10000`＋重复幂等）；本机发 0x23 门 `6f863cc0`（slot==`[env+0x610]`、`state==6`、`0x10000==0`）；全员判据 `6f859e60`（空链不产、全 bit0→`6f850780(1)`+`state:=7`）；摘除 `6f8620e0` 的注销时机。
  - 两路矩阵：菜单 Play 与 `-loadfile` 均汇合于 `FUN_6f283320`→`6f83fb50`→槽 25 `6f84edd0`→组件槽 2 `6f85b2e0` 建 0x290 会话；NetProviderLOOP 由 `6f30e610('LOOP',0)`→`6f840080`→`6f845d60/6f845970` 建；`6f845f00` 仅 connect gate。
  - 0x1c/0x10/0x1b 相邻接口引 E-0342 D1/H 与在途 E-0343，不在本窗重证；9B JASS 槽状态投影归槽位窗（E-0342 增补 G），不触碰。

## 实现范围（纯取证，零 crates 改动）

- 新增：`docs/evidence/e0344.md`、`evidence/parsers/e0344_local_player_chain.py`、`evidence/summaries/e0344-local-player-chain.txt`、`evidence/jobs/e0344-local-player-chain{-b,-c}.json`、`evidence/raw/out-20261226070425/071431/072034-…json`、本任务记录。
- 修改：`docs/EVIDENCE.md`（索引计数+新增 E-0344 行）、`docs/tracks/tr-battle.md`（范围/流水 R669/待取证 token）。
- `.local/e0344/` 仅中间稿（不入库）。

## 未决项（详情档 P1–P6）

1. P1 Router 侧首包/参与者广播站（NetRouter::PreGame 同进程路由发 op 0x02 报文者未取证；本地单参与者 pid 实值未实测，op 0x02 要求 pid!=0）。
2. P2 本机 rec `+0x3c` 流挂接 `6f860e50` 的调用面（REA callers 仅 `6f863640`；loop 本地触发顺序未逐字节证）。
3. P3 `-loadfile` 监听安装站（`6f1c7530` 仅 `.rdata 0x6f965dd8` 表引用，无 imm xref）与 `6f1c71c0` 分支（6f1c74ec 的 `&0x100` 旗标来源）。
4. P4 `Ordinal_401` 分配是否清零（决定 `[rec+0xb4]` 初值 0；两构造器不写 `+0xb4`）。
5. P5 运行期需他机采：`[sess+0x130]`/`[sess+0x11c]` 链/`[rec+0xb4]`/`[rec+0x80]`/`env+0x610` 对应读值（本机禁跑原版，按 AGENTS.md 用户令）。
6. P6 边界说明：0x1c 下游（`6f84c9a0→…→SetGameState(4)`）引 E-0342 D1/R667 不重证；E-0343 在上游矩阵与下游 0x1c 引用属相邻接口。

## 验证结果（实测输出）

- `python -I evidence/parsers/e0344_local_player_chain.py --write`
  - `WROTE D:\code\GameCode\war3rs\evidence\summaries\e0344-local-player-chain.txt`
  - `sha256=5cc4f94a88e558b2faf64701be4f6356c043430ca9acc28c44836c3bcf7c3d43`
  - `predicates_fail=0 station_fail=0`
- `python -I evidence/parsers/e0344_local_player_chain.py --check`
  - `check existing=5cc4f94a88e558b2faf64701be4f6356c043430ca9acc28c44836c3bcf7c3d43`
  - `check rerun   =5cc4f94a88e558b2faf64701be4f6356c043430ca9acc28c44836c3bcf7c3d43`
  - `CHECK OK same-hash`
- `cargo test -p war3 --test evidence_index_format`（改 `docs/EVIDENCE.md` 后实测）：`running 6 tests` → `test 表结构_连续无空行且行数与索引头计数一致 ... ok`、`列内容_开发增补整格上限 ... ok`、`行序_id升序且唯一 ... ok`、`列内容_标题56状态枚举日期规范 ... ok`、`列内容_开发增补单段上限 ... ok`、`链接_格式与详情档在档 ... ok` → `test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s`。
- **全量未跑（多窗口令）**；零 crates 行为代码改动，未触发 `cargo check` 面。
