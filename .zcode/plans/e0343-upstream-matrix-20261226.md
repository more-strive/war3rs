# E-0343 取证任务记录（R668，2026-12-26）：0x10 GameCreate／0x1b GameStart 上游输入两路矩阵

纯取证窗（任务书直派）。产品行为码与产品测试归写码窗；本窗零 crates 改动、零新 REA job、零原版程序启动/attach、零运行期探针、零视觉判读，只用库内既有 raw／解析器／运行期样本机械复读。证据增补落在 `docs/evidence/e0342.md` 增补 H（R668），索引行 `docs/EVIDENCE.md` E-0342 同步；轨道 `docs/tracks/tr-battle.md` R668 行与 `.zcode/plans/battle-parity-ledger.md` R668 节。

## 1. 目标

取证 `CNetEventGameCreate (0x10)` / `CNetEventGameStart (0x1b)` 及相关函数（`FUN_6f30ade0`、`6f3098d0`、`6f850810`、`6f84cb60`、`6f860100`、`6f30d7a0`、`0x4009007e` 通道）在「菜单 Play」与「原版 `-loadfile`」两路入口的上游输入、producer、描述符字段/两个参数、槽位、已解标记、状态迁移、异常/取消次序与第一次消费时点；交付可逐项验证的输入/站序表并标清固定注入可替换性。已闭合的 E-0342 `0x1c` 只作下游边界。

## 2. 身份与环境核对

- `testdata/WarcraftIIIFrozenThrone/War3.exe` SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；`Game.dll` SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（解析器开工核对 `match=True`）。
- 开工 HEAD `00be1bff7`（写码窗 `feat(war3): 接入 JASS 槽记录带投影（E-0342 FUN_6f282510 消费）`，该窗同时在 `docs/evidence/e0342.md` 追加「增补 G（写码窗）」，本窗增补按顺序改题为「增补 H（R668）」，不改动其增补 G 内容）。
- 本窗属纯静态窗，未执行原版程序与运行期探针；运行期数字全部引用既有 `evidence/experiments/e0342t-rt-record-queue-probe.jsonl.gz`。

## 3. 证据 ID 与依赖

- 主增补：`docs/evidence/e0342.md`「增补 H（R668，2026-12-26）：0x10 GameCreate／0x1b GameStart 上游输入两路矩阵」（事实 H1–H4、未决 H-1..H-5）。
- 索引：`docs/EVIDENCE.md` E-0342 行——标题改「本地对局开跑记录与走时门：0x10/0x1b/0x1c上游输入、GameTick、0x270写方」；开发列加 `增补H（R668）0x10/0x1b两路矩阵`；增补列加 `增补H（12-26）`。
- 引用（不重证）：E-0342 增补 B/C/D/E/F（`0x1c` 生产链、运行期单点捕获、EvtSched 槽 0x18/0x1c、`SetGameState` 合法表）；E-0338 G2/G3（槽 55 `0x4009007e` 通知、`6f30d7a0` 直调两路）；E-0341 EV10（0x1b 发送体）；E-0231 F3（状态写方表）；E-0219（0x10 typed schema/`6f83e290`）。
- 运行期样本：`evidence/experiments/e0342t-rt-record-queue-probe.jsonl.gz`（11 行；机械解码入摘要：`state 2@9.2514→0@9.3153→type 1(len=4,flag=1)@9.31734→1@9.36091→type 26@10.34979→type 27(len=4,flag=1)@10.34979→3@11.28853→type 31(len=4,flag=2)@14.43906→type 31(flag=1)@14.45643` 等；`reached4=true`，`seen_types` 无 type 16）。
- 机械解析器/摘要：`evidence/parsers/probe_e0343_upstream_matrix.py`（v1，42 地址 SPEC＋`6f30e540`/`6f30d640` asm 谓词扫描，含 raw sha256 清单）→ `evidence/summaries/e0343-upstream-matrix.txt`（30,381 B，sha256 `54433337dd19f259ad7e6423ff2d43d90db8aa03f18416be9c53ee4360551194`；全部谓词 True，`=False` 计数 0）。
- 只用已有 raw（未新增 raw、未投 REA job），引用文件含：`out-20261112083420-e0210-b-send-1myg.json`、`out-20261224095320-g-role-9ss9.json`、`out-20261224093227-d-stream-fill-iy1i.json`、`out-20261224093018-c-slots-if1j.json`、`out-20261113124901-e0209g-producers-followup-2pbm.json`、`out-20261112084510-e0214-g-recordstart-fala.json`、`out-20261116084011-e0231n-live-close-oakd.json`、`out-20261113124458-e0210g-hashgate-ycdt.json`、`out-20261111082041-e109e-msgdisp-xeub.json`、`out-20261212033902-ev22a-countdown-net-b29j.json`、`out-20261212034307-ev22b-display-face-pldu.json`、`out-20261212180725-ev29-b-5wu8.json`（仅 callers 供 `6f84cb60`/`6f84c1c0`）、`out-20261212090723-ev24-d-followups-4zdd.json`、`out-20261212130840-ev25-d-followups-dris.json`、`out-20261213083408-ev42-e-dispatch-callsites-khy9.json`、`out-20261226031739-e0342s-ready-producer-closure-bvth.json`、`out-20261225090355-job_e0342r_evtsched-owsx.json`、`out-20261110134412-e64a-overrides-nrdw.json`、`out-20261114052401-e0231h-pump-invokers-czo2.json`、`out-20261112152312-e2219h-fill2-xzwk.json`、`out-20261112012416-e0340h-atk-wstation-bodies-kdr9.json`、`out-20261212164638-ev28-b-k0xz.json`、`out-20261112090430-e0213o-winflag-hosts-ytan.json` 等（全表与逐文件 sha256 见摘要尾部「引用 raw 文件 sha256 清单」）。

## 4. 复用/查过的接口（零新增实现）

- 纯只读引用原版静态证据；未触碰 `crates/` 任何文件，故未跑 `cargo check -p war3`（无触及面）。
- 复用既有机械工具 `D:/tools/rea-snapshots/rea-job.mjs` 规则只做 raw 读取（未调用，未新投 job）。
- 核对已有产品侧固定注入点（只读，不作修改）：`crates/war3/src/bin/game_client/world_build.rs`（`ChainJoin{descriptor:[0u32; Descriptor], net_a:1, net_b:7}`、`push_command_record(0x10,[1u32],0,EVENT_FLAG_PARSED)`、`push_command_record(0x1b,[1u32],0,false)`）、`crates/war3/src/bin/game_client/local_ready.rs`（`game_ready_record()` 0x1c）、`crates/war3/src/netcmd/chain.rs`（`ChainStation::{Join,State3,State4}`、`from_replay_frame`）、`crates/war3/src/netsession.rs`（`transition_allowed`/`set_game_state`/`SessionRecord`）——与 E-0342 B1/C1/D3/W5 对账，未改动。

## 5. 两路矩阵摘要（详表见 e0342.md 增补 H 事实 H3，逐行可验证）

| # | 入口 | 原版地址（宿主/站） | 状态迁移 | 关键读数 |
|---|---|---|---|---|
| 1 | 菜单 Play & `-loadfile` | `FUN_6f30d7a0(0)`（FAKE 站；调用方 `6f2c3160` / `6f281330`） | 槽状态 `[env+0x278]` 0→2 | 门 state==0；写 `+0x288/+0x28c=1`、`ECX` 0x2e dword→`+0x13c`、`+0x2dc←6f306e60(1,EDX)=0x80`；`SetGameState(2)`；本地**不产生** 0x10 记录 |
| 2 | 网络/回放面（本地两路不产生） | `6f3098d0` case 0x10→`6f2f6f50`（类键 `0x40090073`）→`6f3107d0` | 0→1 | 段 A 门 state<1；typed `6f83e290`；`evt+0x14==1`→写 `+0x288/+0x28c=1`、`+0x13c`、`+0x2dc`；`SetGameState(1)`；残量→ParseError；kind≠1→`6f8401c0` 不写态 |
| 3 | 菜单 Play & `-loadfile` | 0x1b 记录：`6f860100`（cb2 op 0x0b，门 `[node+0x130]<6`）→`6f850810`→`6f84cb60`→`6f850ab0`（槽 0x18）→`6f0578d0`→`6f05b2b0`→`6f05ae90`→`6f30b8c0`→`6f30b940`→队→`6f30ade0`→`6f3098d0` case 0x1b→`6f2f7a40`（类键 `0x4009007e`）→`6f310990` | 1→3 | payload 4B kind=1；`SetGameState(3)` 仅从 1；`+0xbe4` SetRecordState 0→1；TempReplay 头 `0x17ab|(0x1c74?0x80000000:0)`；运行期 type 27(len=4,flag=1)@10.34979，state 3@11.28853 |
| 4 | 菜单 Play（装载屏槽 55；`-loadfile` 静态无直引） | `6f2bd430` 尾 `6f2bd99c`→`6f30eda0(0x4009007e)`→`6f311ae0` | 无直接 SetGameState 写站 | 载荷=`[env+0x610]`；与 0x1b **同键异通道**（不经 `6f3098d0`/记录队、无 4B kind 门）；接收 `6f2848d0`/`6f284f90`→`6f1c5bb0` |
| 5 | `-loadfile` 直进 | `6f287510→6f281330`（无 `6f2848d0`/`6f2bd430` 直引） | 0→2（FAKE）→运行期 0→1→3→4 | 描述符=请求填充体产物（`&DAT_6f950d90`）；3→4 由 EvtSched 槽 0x18/type 0x1c（E-0342 D1/F） |

## 6. 固定注入可替换性（对照 e0342.md 增补 H 事实 H4）

- `push_command_record(0x10,[1u32],slot0,EVENT_FLAG_PARSED)`：**可撤/降级为诊断**；本地两路等效是 FAKE 站直调（`6f30d7a0(0)`），运行期队列无 type 16；0x10 记录保留作网络/回放面用例。
- `ChainJoin{descriptor:[0;46],net_a:1,net_b:7}`：**部分**；仅 `net_a=1` 有据（`6f306e60(1,EDX)→0x80`），`net_b=7` 与描述符零填充无原值来源（H-5）。
- `push_command_record(0x1b,[1u32],slot0,false)`：**不可替换仍等来源**；运行期确有 type 27(len=4,flag=1)，但本地 producer 触发入包（H-2）与 `6f84cb60` 体（H-4）未闭。
- `local_ready::game_ready_record()`（0x1c）：源已定可替换（E-0342 D1/F/W4 已消费）。
- `register_tick_handlers()` 三键与 `0x4009007f` 通道：保留显式（`6f30e540`/`6f30d640` asm 谓词已复核；E-0342 B1/C1/D3/W5）。

## 7. 未决项（H-1..H-5）与下一步原版观察点

- **H-1** 本地 `2→0→1` 的 state=1 写方：运行期样本 type 1 记录回调为 0 不写态；静态写方仅 `6f3107d0`(0x10)/`6f310870`(0x15)；观察点=他机/获准运行期在 `6f3107d0`/`6f310870` 入口只读计数或 1–5µs 抓 `0xf40` 队头 type 16/21；若均无再查 `6f312740(1)` 表外写站。
- **H-2** 本地触发 `6f860100` 的入包来源（loopback/本地派发→cb2）：观察点=`6f860100`/`6f850810` 入口只读计数与 `[client+0x40]` 标识；静态补 LOOP provider→cb2 桥。
- **H-3** `-loadfile` 是否经装载屏 55 发 `0x4009007e` 通知：观察点=`-loadfile` 实跑只读抓 `6f2bd430` 入口/`[env+0x1f4]` 写或屏枚举时序。
- **H-4** 库内体级缺口：`FUN_6f84cb60`（0x1b builder）、`FUN_6f84c1c0`（builder 发送原语）仅有 callers 无体（`6f3098d0` 段 A `local_98 & 0x100` 置位源亦未定）：待取证窗投 REA job（`rea-job.mjs` 首项 `open_binary(Game.dll)`＋`snapshot_path=game127.snapshot`，核 Game.dll sha256 `e04d1716…0c3a`），确认两体是否走 `6f850ab0`(槽 0x18)。
- **H-5** 请求描述符字段原值：`6f30d7a0` 的 `ECX` 0x2e dword 与 `EDX` 网槽描述符（4 dword＋len＋name≤8）由请求填充体 `6f283540` 产出（`-loadfile` 请求体 `&DAT_6f950d90`），逐字段默认值未展开；下一步按 `6f283540` 及其调用方请求结构逐字段登记（关联 E-0229/E-0212 请求面）。

## 8. 验证命令与实际输出（多窗口令＝全量未跑）

- `python -I evidence/parsers/probe_e0343_upstream_matrix.py --write` → `WROTE bytes=30381 sha256=54433337dd19f259ad7e6423ff2d43d90db8aa03f18416be9c53ee4360551194`。
- `python -I evidence/parsers/probe_e0343_upstream_matrix.py --check` → `CHECK bytes=30381 sha256=54433337dd19f259ad7e6423ff2d43d90db8aa03f18416be9c53ee4360551194 old_sha256=54433337dd19f259ad7e6423ff2d43d90db8aa03f18416be9c53ee4360551194 same=True`（双跑同哈希；`grep -c "=False"` 计数 0）。
- `cargo test -p war3 --test evidence_index_format` → `test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s`（`docs/EVIDENCE.md` 行限长：标题 48 字、开发段 max 22 字、增补段 max 42 字、整格 83/86 字，均在上限内）。
- `cargo check -p war3`：**未跑**——本窗零 crates 改动、无触及面。
- **全量未跑（多窗口令 2026-12-05）**：未执行 `./war3rs.ps1 test`/`build` 与 `cargo test --workspace`。
- 本窗未启动原版程序、未做 attach、未运行期探针、未新投 REA job。
- 收尾按 `docs/ACCEPTANCE.md`：本窗为纯证据窗，无产品代码/套件改动，不新增 L1 裁决；`evidence_index_format` 6/6 属结构闸。

## 9. 产出清单

- `docs/evidence/e0342.md`：追加「增补 H（R668，2026-12-26）」全节（另将本窗草稿期标题 G→H 以避让写码窗已提交的增补 G（写码窗），未改其内容）。
- `docs/EVIDENCE.md`：E-0342 行标题/开发列/增补列更新（1 行）。
- `docs/tracks/tr-battle.md`：R668 轨道行。
- `.zcode/plans/battle-parity-ledger.md`：R668 节。
- `evidence/parsers/probe_e0343_upstream_matrix.py`、`evidence/summaries/e0343-upstream-matrix.txt`：机械解析器与摘要（双跑同哈希）。
- 本任务记录 `.zcode/plans/e0343-upstream-matrix-20261226.md`。
- 交接给本地开局产品窗：e0342.md 增补 H 事实 H3 两路矩阵＋事实 H4 固定注入对照，可逐行验证；写码窗后续按 H-1..H-5 取证/观察点补缺。
