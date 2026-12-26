# DOTA-GAME-READY-E0342S 续取证窗（2026-12-26 第三轮）

## 任务目标

按 P2 对局收口建议，逐项闭合 E-0342 增补 C 所列未决①–⑤：0x1c 入队者、`mgr+0x3c` 置 1 站、`heap1` melee/DotA 差异、`[player+0x270]=2` 业务名与 `6f1c9bb0` 0x278 域、`6f30b8c0/6f306fd0` 入队 payload 类型。纯取证窗（零 crates 改动）。

## 开工基线

- HEAD `4dfb9b501`；`git status` clean（开工时）。
- Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- 隔离副本 `.local/e0342d/inst_melee`（硬链接自 testdata；窗口离屏；只读原语）；探针源码留外部工作区 `.local/e0342e/`（不入仓）。

## REA 取证

| job | raw | 调用 | 状态 |
|---|---|---|---|
| `e0342s-ready-producer-closure.json` | `out-20261226031739-e0342s-ready-producer-closure-bvth.json` | 30 | 25 ok；5 叶子体（`6f030ae0/6f030b10/6f030d00/6f030d30/6f05b1e0`）`invalid_input`，零桥 capstone 补齐 |

- job sha256 `dbf678eb8e5467e6049c9fc471022d40d01d5b8dc54e578228c7848e924883f2`
- raw sha256 `3b6fa1c1b75b7871e16bd566efebcc9098424ba8fba0ef2eed20cab1609e229d`

解析：`evidence/parsers/probe_e0342s_open_items.py`（v1）→ `evidence/summaries/e0342s-open-items-closure.txt`（23,022 B，`--write`/`--check` 同哈希 `10587f0341e36c67de44bda279030b30dc37eac00ec2b7f00066893383aa816a`）。

## 运行期只读采样

melee 菜单 Play 到 PLAYING 后 8 样本（t≈15.40–15.94s，gbase=0x58060000，m38/m3c=0）：`heap1` c20=5（1-based 数组有效节点 4 枚）→ owner RTTI `.?AVCAgentTimerExtended@@`；产物 `evidence/experiments/e0342s-rt-heap1-melee.jsonl.gz`（sha `fe2842deff084588154ef5ad035d1744ab21f0ee728ed924271a27d71b23d66e`，3934 B）。

## 关键结论（详见 `docs/evidence/e0342.md` 增补 D）

1. **未决① 0x1c 入队者＝闭**：唯一 0x1c 生产链 `FUN_6f850780`（唯一 0x1c thunk）← `FUN_6f859e60`（全员装载检查，`[client+0x11c]` 链全 `[rec+0x80]&1`；callers `6f860d70`/`6f8620e0` NetClient 层）→ `6f84c9a0` → `6f850ab0`(slot 0x18) → `6f0578d0` → `6f05b2b0`（队列项 +0xc=slot/+0x10=payload）→ `6f05b1e0`/`6f05ae90` → `6f30b8c0` → `6f30b940(type=0x1c)`；非 `env+0x614` 流路。
2. **未决⑤ payload＝闭**：0x14B `{+0 tick(6f154d30), +4 type/arg, +8 data, +0xc len, +0x10 alloc}`；slot 0x18 +4=arg1（0x1c builder 唯一），slot 0x19 +4=ECX→`char+0x40`；两回调 `6f30b940(...,1)`，NONE tag 丢弃。
3. **未决② 门写站＝闭**：`6f030ae0/b10/d00/d30` 四叶体 `.text` 分支引用=0、全镜像 u32 引用=0（构建内死函数，不可达）；ctor 清 0 → `mgr+0x38/+0x3c` 恒 0 与运行期一致；`6f030ae0` 清 `mgr+0x44` 堆（增补 C2 笔误候选）。
4. **未决③ heap1＝闭**：melee 4 枚 `CAgentTimerExtended` 一次性定时器（due=timeout=2.935s、flags `0x30000×3/0x20000×1`、seq 3..6、同 owner 0x15021228），约 3 游戏秒后到期；DotA 0 枚 → 场景启动差异，非门/主时钟缺陷。
5. **未决④ 0x270/0x278＝闭**：`[player+0x270]=GetPlayerSlotState`（common.j：0/1/2=EMPTY/PLAYING/LEFT；AI 在 +0x268 控制器域）；`[player+0x278]`=玩家在 `CGameWar3+0xa0` 的 16B 分桶数组下标（`6f1bf6b0` 归桶/`6f1c9bb0` 摘桶/`6f1c3390` 读）；与 CNetSession 记录 `env+8+slot*0x304+0x270` 同偏移异宿主。

## 验证结果（定向；全量未跑〔多窗口令〕）

- `python -I evidence/parsers/probe_e0342s_open_items.py --write` → sha256 `10587f0341e36c67de44bda279030b30dc37eac00ec2b7f00066893383aa816a`，bytes=23022；`--check` → `CHECK OK`。
- `cargo test -p war3 --test evidence_index_format`：6 passed；0 failed。
- `python -I scripts/window_stage.py sentinel --fix` + `commit`：见提交。
- 运行期只读原语＋隔离副本＋窗口离屏（AGENTS.md 2026-11-13 15:58 用户令）；未访问安装源、零写内存/注入、零视觉判读。

## 沿留 / 未决

- 5 叶子体 REA `invalid_input`，本轮以零桥 capstone 补证；REA 工具修复后可按同址复核。
- 未做单点捕获 0x1c 的运行期额外确认（静态唯一链已闭合）。
- 后续写码窗按增补 D 契约表消费：本地开局 `local_ready`/`worldclock` 来源注记；`player_states` 投影暂只登记。

## 续：写码窗 W1（2026-12-26，聚焦 local_ready / worldclock 的 0x1c 来源注记与误配用例）

### 目标
按增补 D 契约表写码行：在 `local_ready`/`worldclock` 链上标注 0x1c 记录原版唯一上游＝NetClient 全员装载链（`6f859e60`→`6f850780`→EvtSched 槽 0x18→`6f30b8c0`→`6f30b940(0x1c)`，非 `env+0x614` 流），并补 0x1c/GameState 4 的误配用例；不改行为。

### 实现范围
- `crates/war3/src/worldclock.rs`：`STATE_PLAYING` 文档补 0x1c→PLAYING 来源契约与误配契约（E-0342 增补 D）。
- `crates/war3/src/netsession.rs`：模块头与 `on_event_playing` 文档补 0x1c 生产上游与误配边界。
- `crates/war3/src/netcmd/chain.rs`：`ChainStation::State4` 文档补生产上游/误配注记。
- `crates/war3/src/bin/game_client/world_build.rs`：`--open-gate` 注释补来源与“非 0x614 流/诊断 harness 输入”说明。
- `crates/war3/src/bin/game_client/local_ready_tests.rs`：诊断 0x1c 输入补来源注记；新增 `dota_local_ready_record_source_contract_and_mismatches`（boot 态 NONE 直投 0x1c kind=1 被转移表拒；STATE_3 下截断 3B→ParseError；kind=2 不写状态；kind=1 正配→PLAYING 且次帧走时门推进）。
- `crates/war3/tests/worldclock_e0231.rs`：新增 `t14_game_ready_gate_source_contract_and_state_mismatches`（状态 −∞/−1/0/1/2/3 门前早退；越界 7 无 GameTick/game_ms 不增；正配 4 → 20 GameTick/100ms）。

### 证据 ID / 依赖
E-0342 增补 D/R665（`docs/evidence/e0342.md`）；无新 REA/资源依赖；无未决新增。

### 验证结果（定向；全量未跑〔多窗口令〕）
- `cargo test -p war3 --test worldclock_e0231` → 14 passed; 0 failed（含 t14）。
- `cargo test -p war3 --bin game_client dota_local_ready_record_source_contract_and_mismatches -- --nocapture` → 1 passed; 0 failed（3.28s）。
- 未改行为代码，仅文档/注释与测试。

## 续：取证窗 W2/R666（2026-12-26，E-0342 剩余未决项：增补 B ③⑦＋增补 D ⑥）

### 目标
继续处理 E-0342 剩余项：增补 B 未决③（`DAT_6fbb81d4` 钟与族 `[+0x48]` 推进方）、未决⑦（`6f1c3330` 宿主）、增补 D 剩余⑥（五叶体 REA invalid_input、0x1c 运行期单点捕获）。

### 实现/证据范围
- REA job `e0342t-remaining`（30 调用：五叶体 read_bytes/inspect/resolve、四常量 read_bytes、6f02efc0/eef0/c790/6f053b90 汇编与 callers、6f1c3390/6f1c3330 汇编与 callers、宿主/调用点 inspect）＋ `e0342t-host`。
- 运行期只读高频探针两轮（外部 `.local/e0342e/rt_capture_1c.py` 记录队列 619,200 轮；`rt_ctx_capture.py` ctx 快照 301,114 轮/3,771 指针跟随）。
- 入库 `evidence/jobs/`、`evidence/raw/`、`evidence/experiments/`、解析器 `evidence/parsers/probe_e0342t_open_items.py` 与摘要 `evidence/summaries/e0342t-open-items-closure.txt`；更新 `docs/evidence/e0342.md` 增补 E、`docs/EVIDENCE.md` E-0342 行。

### 结论
- ③**闭（更正）**：四地址皆只读浮点常量（0.1/eps/0.0/299.0；299 由 CRT 静态初始化写入），无全局钟；`[+0x48]`=ctor 周期阈值，`[+0x40]` 按 caller delta 累加；`6f02efc0` 0.1s 定步、`6f02eef0` 299s 分块。
- ⑦**闭**：宿主=CGameWar3 全局 `[0x6fbe4238]`（`6f1e4175`→`6f1e417c`→`6f1c3390`→`6f1c3330`）。
- ⑥ 五叶体 REA 根因=Ghidra `not_in_procedure`（read_bytes 完整，capstone 字节复核）；0x1c 运行期单点捕获两轮未观测（type28/队列项 hits=0），记非阻塞沿留；静态唯一链闭合不变。
- 无生产行为码/crates 改动。

### 验证结果（定向；全量未跑〔多窗口令〕）
- `python -I evidence/parsers/probe_e0342t_open_items.py --write` / `--check`：同哈希 `11016999df8ffbf6874731026f846a14480d06d1fb431391b598095f553147ea`。
- `cargo test -p war3 --test evidence_index_format`：6 passed；0 failed。
- 运行期只读原语＋隔离副本 `.local/e0342d/inst_dota`＋窗口离屏；未访问安装源、零写内存/注入、零视觉判读。

## 续：取证窗 W3/R667（2026-12-26，E-0342 最后沿留：0x1c 运行期单点捕获补闭）

### 目标
补闭增补 D/E 剩余⑥ 的运行期单点捕获沿留（前两轮 19–21µs 头域轮询因同帧弹出窗口漏捕）。

### 方法与实现范围
- 外部只读探针 `.local/e0342e/rt_fast_1c.py`（不入仓）：单线程节流维护加载屏 SPACE/离屏；轮询 EvtSched ctx 头域 `ctx+0x1bc/+0x1c0` 发现事件池块后，直接轮询已知池块残块（块+0xc=slot、+0x10=tick、+0x14=type、+0x18=data、+0x1c=len、+0x20=alloc），绕开同帧弹出瞬时窗口。
- 入库 `evidence/experiments/e0342u-rt-fast-1c-run1.jsonl.gz`（1,497,632 轮/16.32s）、`e0342u-rt-fast-1c-run2.jsonl.gz`（562,690 轮/5.51s）；解析器/摘要 `evidence/parsers/probe_e0342u_runtime_capture.py`→`evidence/summaries/e0342u-runtime-capture-1c.txt`；更新 `docs/evidence/e0342.md` 增补 F、`docs/EVIDENCE.md` E-0342 行、tr-battle R667/前沿、台账 R667。

### 结论
- 两轮独立捕获 EvtSched 事件项 `slot=0x18(=24) type=0x1c(=28) len=4 alloc=0x100`：run1 t=16.17279（tick=97871093，链字段变化间 3 次重读仍 0x1c，同 tick 前序队列项 type=0x18），之后 Δ=0.1492s 观测 state4；run2 t=4.91928（tick=97907531，data_hex 原值 `00000128`，不用于语义外推），之后 Δ=0.0948s 观测 state4。
- 运行期证实投递路径/槽/类型与增补 D 静态唯一链一致（非 0x614 流）；增补 D 剩余⑥ 最后沿留补闭，E-0342 无剩余未决/沿留。无生产行为码/crates 改动。

### 验证结果（定向；全量未跑〔多窗口令〕）
- `python -I evidence/parsers/probe_e0342u_runtime_capture.py --write/--check`：同哈希 `a5427f7ff51bf811a39a15295a0efb86876f3f4906a961bf6455c9a2ef3c973a`。
- 运行期样本在隔离副本 `.local/e0342d/inst_dota`，窗口模式+全程离屏，只读原语零注入/零写/零挂起，收进程外部 taskkill；零视觉判读。

## 续：写码窗 W4（2026-12-26，消费 E-0342 增补 D/F：本地 GameReady 0x1c 产品边界）

### 目标
只消费已登记 E-0342（增补 D/F 与 E-0231/E-0338），推进 `FUN_6f859e60` 全员装载完成边沿的 `0x1c` 已闭合消费面；不投新 REA、不新增业务/调试子命令；正式产品路径缺真实供给时保留现有边界并记录缺口，不用常量/按帧延时/装载函数返回/直写 state 4 造绿。

### 证据与依赖（消费注记）
- E-0342 增补 D 事实 D1：`FUN_6f859e60(client)` 遍历 `[client+0x11c]` 玩家链（空链早退；任一 `[rec+0x80]&1==0` 早退）→全置位 `FUN_6f850780(1)`→`FUN_6f84c9a0(0x1c,&1)`（4B LE 参数 1）→EvtSched 槽 `0x18`→`6f30b8c0`→`6f30b940(type=0x1c)`→`6f312740(4)`（3→4）；随后 `FUN_6f85c620(client,7)` 置 `[client+0x130]=7`；callers=`6f860d70`（按 `[rec+0xb4]` 匹配包字节，置 bit0 后调用）/`6f8620e0`（尾调用），调用门=`[client+0x130]==6`。
- E-0342 增补 F 事实 F2：两轮运行期捕获 EvtSched 事件项 `slot=0x18/type=0x1c/len=4`，之后观测 state 4；`data_hex` 原值仅留读数不外推语义。
- E-0231：记录流 `0x1c`→开跑站、信用/调度合同、`--open-gate` 显式诊断纪律；E-0338：本地装载/LoadFile 面边界（不作为参与者就绪位）。
- 目标哈希核验：`testdata/WarcraftIIIFrozenThrone/War3.exe`=`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll`=`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（与任务给定一致）；`DotA v6.83d.w3x`=`f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c`（测试内核对）。
- 冻结摘要复核：`python -I evidence/parsers/probe_e0342u_runtime_capture.py --check`→`a5427f7ff51bf811a39a15295a0efb86876f3f4906a961bf6455c9a2ef3c973a` exit 0。
- 查过并复用：`WorldEntryChain::push_command_record`/`frame`/`drain_chain_events`、`netsession::on_event_playing`/`state` 转移表、`worldclock` 走时门与信用/调度合同、`ChainRecord` 4B 载荷解析、`local_ready_tests` 既有 `launch_world`/`FrameDriver`/`register_tick_handlers` 辅助。未改 `LoadSession`、`frame_driver`、`worldclock`、`netsession`。

### 产品站点对照表（0x1c 完成边沿条件 → 原版站 → 重建供给）
| 条件/输入 | 原版锚点 | 重建侧现有供给（核对结果） | 本窗结论 |
| --- | --- | --- | --- |
| 会话已处于 STATE_3 | `FUN_6f310900`/`6f312740(4)` 前置；0x1b GameStart 记录分发置 env+0x278 slot0=3 | `net_event_state3` 站体与 0x1b 路由在库（`world_entry/chain.rs`/`drive.rs`/`netsession.rs`）；产品正式入口（菜单 Play/`--map`）无真实 0x1b GameStart 记录源，仅 `--open-gate` 诊断常量或测试显式站点 | **缺**：前置 STATE_3 产品记录源；正式路径停 `WorldInitialized`/`NONE`；测试显式供给 |
| 参与集合非空 | `FUN_6f859e60` 遍历 `[client+0x11c]` 链，`iVar2==0` 早退 | 产品无本地 NetClient 实例/`[client+0x11c]` 玩家链构造；`glue::loadingpump` 的 `PlayerReady`/`LoadingBand` 是装载屏 UI/槽投影（范围外），`menuflow::lan_net` 是 LAN 会话模型（范围外） | **缺**：真实参与集合；消费接缝只收显式 `LocalReadyParticipant` 链，空链返回 `EmptyParticipants` 不入队 |
| 每个参与者真实装载完成 | 节点 `[rec+0x80]&1`（D1）；写方 `6f860d70` 包处理/`6f8620e0` | 无每参与者装载完成事件/写方；`LoadSession::run` 返回=本地单图装载结果（显式不作就绪位，避免「装载函数返回」造绿）；`LoadingScreenRt` 属槽投影（范围外） | **缺**：真实装载完成来源；接缝只收参与者 bit0 显式输入，部分完成返回 `Waiting` 不入队 |
| 触发只发生一次 | `6f859e60` 全置位→`6f850780(1)`→`6f85c620(client,7)` 置 `[client+0x130]=7`；callers 门 `==6` | 本窗 `world_entry::local_ready::LocalReadyEdge` 站台 6→7；`consume_local_ready_edge` 仅在全员且站台 6 时 `Queued` 一次，重复边沿返回 `AlreadyFired` 不再入队 | **已闭合**（可对拍消费面） |
| 0x1c 原版载荷与入队 | 4B LE 参数 1；EvtSched 槽 `0x18`→`6f30b8c0`→`6f30b940(0x1c)`→`6f312740(4)`（3→4） | `local_ready::game_ready_record()` 单一构造（0x1c/4B 参数 1/slot 0）；经既有 `push_command_record` 入队→`frame` 走查→`netsession` 转移表 3→4 | **已接**（载荷+入队+转移表；不直写 state 4） |

### 已接行为与保留输入
- 新增消费接缝 `crates/war3/src/world_entry/local_ready.rs`：`client_stage::{LOAD_READY_CHECK=6,ALL_LOADED_FIRED=7}`、`GAME_READY_FRAME=0x1c`、`GAME_READY_PARAM=1`、`game_ready_record()`、`LocalReadyParticipant{player_byte,loaded}`、`LocalReadyEdge::at_load_check_station/mark_loaded/stage_0130`、`LocalReadyEdgeOutcome`、`WorldEntryChain::consume_local_ready_edge`。序=站台 7→`AlreadyFired`；空链→`EmptyParticipants`；未全置位→`Waiting{ready,total}`；全员且站台 6→站台置 7、经既有 `push_command_record` 入队一条原版载荷并返 `Queued`。
- `world_build.rs`：`--open-gate` 正载荷改用 `game_ready_record()` 单一源（诊断行为不变）；正式 `GATE-CLOSED` 边界保留并注明供给缺口（无常量/延时/装载返回/直写 4 造绿）。
- `world_entry.rs`：登记 `pub mod local_ready;`，`MISSING_INPUTS` 开跑站触发源补记原版上游消费接缝与未接供给。
- `local_ready_tests.rs`：既有正配注入改走 `game_ready_record()`；新增 `dota_local_ready_edge_consumption_surface_and_mismatches`（等待/空参与集合/部分完成/全员完成/重复完成/错误 kind/短载荷/错误会话状态全边界）与 `local_ready_product_entries_blocked_three_maps`（三图×两入口阻塞实态）。
- 保留不改：正式路径无 `--open-gate` 仍停 `WorldInitialized`/`GAME_STATE_NONE`；`LocalReadyEdge` 不校验/不写会话状态，错态由既有 `netsession` 转移表拒绝；EvtSched 整体模型、回放流、LAN/Battle.net、槽投影、Timer 三键/`0x1f` 信用均不在本窗范围。

### 验收② 三图两入口真实状态（无 `--open-gate`、无测试手工投递）
| 地图 | 入口 | 真实停点（`local_ready_product_entries_blocked_three_maps` 实测） | 第一个缺失的产品输入 |
| --- | --- | --- | --- |
| Booty Bay `(2)BootyBay.w3m` | 菜单 Play（`PlayHandoff`） | phase=`WorldInitialized`，state=`GAME_STATE_NONE`，game_ms=0，game_ticks=0，routes=0，records=0（1s 帧窗稳定） | GameStart `0x1b` 记录源（到 STATE_3）；随后缺 NetClient 玩家链与每参与者 `[rec+0x80]&1` 写方 |
| Booty Bay | 直接地图（`--map`/`LoadFile` 口径） | 同上 | 同上 |
| Lost Temple `(4)LostTemple.w3m` | 菜单 Play | 同上 | 同上 |
| Lost Temple | 直接地图 | 同上 | 同上 |
| DotA v6.83d | 菜单 Play | 同上（既有 6000ms 帧窗亦保持 game_ms=0/state=NONE） | 同上 |
| DotA v6.83d | 直接地图 | 同上 | 同上 |

### 未决项 / 下一所需证据（留给取证窗）
1. 产品本地路径（菜单 Play/直接地图）真实 `0x1b` GameStart 记录/站点状态 0→1→2→3 的生产者与写入点（原版 NetClient 会话开局记录来源、本地 loop provider 对应站）。
2. 本地 NetClient 实例与 `[client+0x11c]` 玩家链构造（节点 `[rec+0xb4]`/`[client+0x148]` 关系、顺序、空链条件）。
3. 每参与者真实装载完成写方与时机：本地路径走 `FUN_6f860d70` 网络包（包类型/接收链/`rec==[client+0x148] && flags&0x10000` 特例）还是 `FUN_6f8620e0` 尾调用；`FUN_6f8620e0` 全文条件与调用源。
4. 若需按原版 EvtSched 槽 `0x18` 队列时序对拍，补槽投递/消费时序（本窗明确范围外，沿留）。
5. `LoadSession::run` 返回与 `LoadingScreenRt` PlayerReady 仅作本窗核对排除项，不升级为参与者就绪位。

### 验证结果（定向；全量未跑〔多窗口令〕）
- `cargo check -p war3 --bin game_client`：exit 0（Finished dev profile；既有 warnings 未新增）。
- `WAR3_REQUIRE_DOTA_CORPUS=1 cargo test -p war3 --bin game_client dota_local_ready`：3 passed；0 failed；0 ignored；11.78s；覆盖 `dota_local_ready_edge_consumption_surface_and_mismatches`（诊断输入：产品装配+显式 join/state3/参与者读数/handlers；输出 `DOTA-LOCAL-READY-EDGE origin=direct slot=1 state=GAME_STATE_PLAYING game_ms=135 game_ticks=27 closed_timer_taps=27`）、`record_source_contract_and_mismatches`、`dota_local_ready_and_clock_inputs`（诊断输入）。
- `WAR3_REQUIRE_DOTA_CORPUS=1 cargo test -p war3 --bin game_client local_ready_product_entries_blocked_three_maps -- --nocapture`：1 passed；0 failed；11.14s；六入口 `LOCAL-READY-PRODUCT-ENTRY ... phase=WorldInitialized state=GAME_STATE_NONE game_ms=0 game_ticks=0 routes=0 records=0 first_missing_input=GameStart0x1bRecordSource`（正式产品路径，无 open-gate/无手工投递）。
- `WAR3_REQUIRE_DOTA_CORPUS=1 cargo test -p war3 --test chain_live_e0231`：10 passed；0 failed；0.15s（库级/诊断记录流合同）。
- `WAR3_REQUIRE_DOTA_CORPUS=1 cargo test -p war3 --test worldclock_e0231`：14 passed；0 failed；0.00s（库级合同，含 `t14_game_ready_gate_source_contract_and_state_mismatches`）。
- `cargo test -p war3 --test melee_parity_e2e_b8`：4 passed；0 failed；0.56s（诊断链回归，显式记录注入）。
- `cargo test -p war3 --test melee_stopmap_e0269 stopmap_short_window`：1 passed；0 failed；1.05s（诊断链回归）。

## 续：写码窗 W5（2026-12-26，消费开局与退场的三键订阅契约）

### 目标
核对 `FUN_6f3551a0` 三键 0x40090092/93/94 的注册/注销原版事件与产品调用点；核对 `world_entry/script.rs`、`world_entry/phase.rs`、`tick_runtime.rs` 显式注册/注销与订阅状态；现有正式生命周期事件不能闭合 `0x4009007f` 一次性回调与两提交站映射时，保留精确缺口，完成可执行生命周期次序回归与证据注记；分别核对 `mgr+0x38/+0x3c` 零开极性与重建 bool 参数、E-0342 E1/E2 常量/累加器/周期阈值口径；不投新 REA job、不新增业务或调试子命令。

### 证据 ID / 资源与 REA 依赖
- E-0342 增补 B1（asm 极性：ECX=1 仅 `FUN_6f284b10`/`FUN_6f284c60` 在自注销 0x4009007f、`[edi+0x10]==0` 事件门、`FUN_6f2ee6b0(1)` 会话复位后；ECX=0 在 `FUN_6f1c1f20`/`FUN_6f1c2a10`）、事实 5（`0x4009007f` 为 CNetEventGameReady 通道/0x1c 类键）、增补 C/D3/E1-E2（`[mgr+0x38]==0`/`[mgr+0x3c]==0` 零开；0/0.1/299.0 常量、`+0x40` 累加器、`+0x48` 周期阈值）、契约表（`6f1c2330` 对应产品 `start_world_from_chain`、`6f2847f0` 对应 `begin_world/service_world_start_request`）。
- E-0231 事实 B/G（`0x1c` 记录链、三键事件下游与注册审批沿留）；E-0213 面②/③（`FUN_6f1c2a10` 离场触发链、`FUN_6f1c1f20`）；E-0291 caller 站（`0x6f1c1cd9∈6f1c1cb0`、`0x6f1c2412∈6f1c2330`）。
- 静态读取 `evidence/summaries/e0342b-start-path-gates.txt`、`docs/evidence/e0342.md`、`docs/evidence/e0231.md`、`docs/evidence/e0213.md`、`docs/evidence/e0291.md`；本窗零 REA job、零运行期、零视觉判读，资源/REA 依赖沿用已登记条目（基准哈希口径沿任务书：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）。

### 核对结论（原版 vs 产品）
- **原版注册（ECX=1）**：仅 `FUN_6f284b10`/`FUN_6f284c60`（`0x4009007f` 一次性通道 handler：本地 GameReady / 暂停·ESC 恢复 UI 站），执行序＝自注销 `0x4009007f`→`[edi+0x10]==0` 事件门→`FUN_6f2ee6b0(1)` 会话复位→`mov ecx,1; call 6f3551a0`。
- **原版注销（ECX=0）**：`FUN_6f1c1f20`（会话生命周期编排，caller=`FUN_6f1c2330` 开战提交内与 `FUN_6f1c1cb0` 拆除）＋`FUN_6f1c2a10`（终止提交）。
- **产品调用点**：`WorldEntryChain::register_tick_handlers`/`unregister_tick_handlers` 仍是显式动作；`local_ready::consume_local_ready_edge`/`world_build --open-gate` 只走记录流 0x1c→`netsession::on_event_playing`，不承载 `0x4009007f` 通道 handler；`begin_world`→`worldstart::world_start`（`FUN_6f1c5bb0`）的 `WorldStartHost::teardown_existing` 产品生产 host 未实现；`start_world_from_chain` 属 `0x1b` GameStart 请求面≠`FUN_6f2847f0` 就绪门提交；`GameSession::submit(ExitToMenu)` 不通知链。→ **映射不闭合，未自动接线**；未把 0x1c 到达/任一帧开始/暂停命令/世界初始化成功当注册。保留重复调用逐次落档语义（`HandlersRegistered`/`HandlersUnregistered{station_va:0x6f3551a0}` 每次一条，三键表单一源不叠加）。
- **门极性/常量**：原版零开 `[mgr+0x38]==0`/`[mgr+0x3c]==0`；产品 `timer_gate_38()`/`timer_batch_gate_3c()` bool=`读数为 0`谓词（`true`=开，`false`=关，默认关）。`0/0.1/299.0` 只读常量；`+0x40` 累加器、`+0x48` 周期阈值；`timer_refresh_048` 仅显式形状供给，不因 0x1c 开 `--timer-clock`、不造隐式墙钟。

### 实现范围
- 注记/契约更新：`crates/war3/src/world_entry/script.rs`、`crates/war3/src/world_entry/phase.rs`、`crates/war3/src/world_entry.rs`（模块头/MISSING_INPUTS `+0x48` 口径）、`crates/war3/src/tick_runtime.rs`、`crates/war3/src/tick_runtime/host.rs`（零开极性与 E1/E2 常量口径）。**零行为分支改动**。
- 新增回归：`crates/war3/tests/tick_runtime_e0231.rs` 两测（`three_key_subscription_lifecycle_order_and_repeat_calls`、`idle_async_consumers_independent_of_main_timer_gate_polarity`）＋`crates/war3/tests/frame_driver_e0231.rs` 一测（`three_key_subscription_chain_sites_pause_and_early_exits`）。覆盖：未注册 `EventDispatched` 照发 vs 注册 `HandlerChain`/下游实收区分；开战/终止提交注销、已证回调重挂、重复注册/注销逐次落档、门关/退出拒绝帧早退保持；0x1c 到达/暂停 Space 命令/世界初始化成功不自动注册；Idle/Async 与主定时器门独立（`gate_38` 仅拦 tap，`gate_3c` 独立拦 Async 批处理）。
- 证据/台账：`docs/evidence/e0231.md` 消费注记；本任务记录 W5；`docs/tracks/tr-battle.md` 前沿行。未改 `game_client/world_build.rs`、`local_ready_tests.rs`、`GameReady` 生产（本地开局窗归属）、0x1f 信用、JASS 槽记录投影。

### 未决项 / 移交（待本地开局窗按文件归属交接）
1. 宿主需供给 `0x4009007f` 一次性通道 handler 事件（非仅 0x1c 到达）：语义＝0x1c GameReady 记录经 0x4009007f 通道回调；在其自注销、事件门（`[edi+0x10]==0`）与会话复位后调用 `chain.register_tick_handlers()`。**时间参数**：无（`ts_ms` 不参与注册）；**合法调用时点**：该 0x1c 消费的帧/回调内、三键事件首次需下游消费前（优先同帧，按原版记录分发内执行）。
2. 宿主需在开战提交（`FUN_6f1c2330`）、终止提交（`FUN_6f1c2a10`）、拆除（`FUN_6f1c1cb0`/`WorldStartHost::teardown_existing`）正式生命周期事件处调用 `chain.unregister_tick_handlers()`。**时间参数**：无；**合法调用时点**：提交动作入口（早于世界启动/终止动作），允许重复调用。
3. 未覆盖分支：`0x4009007f` 事件及暂停·ESC 恢复 UI 站重挂；`6f1c2330`/`6f1c2a10`/`6f1c1cb0` 链级信号；逐键独立订阅（原版三键同一站三连、无逐键 API）；`ClientHost` 仅 `--timer-clock` 开 `timer_gate_38`、`timer_batch_gate_3c`/`0x258` 未接线默认关；链级 `FiniteHost` 未覆写 `cgameui_present`/`timer_gate_38`。

### 验证结果（定向；全量未跑〔多窗口令〕）
- `cargo check -p war3 --lib`：EXIT=0（Finished dev profile；既有 warnings 未新增）。
- `cargo test -p war3 --test tick_runtime_e0231`：35 passed；0 failed；0 ignored（含新增 2 测）。
- `cargo test -p war3 --test frame_driver_e0231`：10 passed；0 failed；0 ignored（含新增 1 测）。
- `cargo test -p war3 --test tick_runtime_e0231 --test frame_driver_e0231 --test jass_tick_exec_e0211_e0231`：tick_runtime 35/35、frame_driver 10/10 绿；`jass_tick_exec_e0211_e0231` 39 passed／1 failed（`unit_faces_and_unit_event_registration`：实得 `flags_20=2` vs 期望 `0`，既有基线红〔R661 已记 R525 创建期可选旗供给 `flags_20|=2`〕，与本窗触及面无关，不代修）。

## 续：写码窗 W6（2026-12-26，消费本地 0x1f 信用补给的记录合同）

### 目标
只消费已登记证据，核对 `FUN_6f310f20` 补给顺序、`FUN_6f310f50` 槽与缓冲条件、`FUN_6f310c80` 消费计量/断环边界，补记录侧信用合同的精确回归并修正 `netcmd/chain.rs` 已证实差异；区分记录数据 GameTick 与诊断 host 钩 GameTick；把正式 provider 所需缓冲/tick/槽/失败接口写入本记录。

### 证据 ID / 资源与 REA 依赖
- E-0342 事实 2/3、B5（`6f310f50` 门/provider 缓冲/0x1f 组装/`0x225c` 入账；`6f310c80` 计量；本地 0x1f type31 len2/45 运行期读）；E-0231 事实 D（turn 环/补给/信用；§消费注记 `consumed==0→mode 置 0`、`[0x2258]=(x*7+consumed)>>3`、`FUN_6f30b460(param_2,0)` 原文）；E-0219 定谳①②（帧/批次文法、真档 0x1f `6d 00` 截断样本）；`evidence/summaries/e0342-record-slots-gates.txt`、`e0219d16-payload-structure.txt`、raw `out-20261112152153-e2219f-host-26iq.json`（`6f310c80` 全文）、`out-20261112152312-e2219h-fill2-xzwk.json`（`6f310f20`/`6f310f50`）、`out-20261114140922-e0231o-handlers-d6rk.json`、`out-20261224093919-e-final-e4j0.json`（`6f30ceb0`）。
- 资源/REA 依赖：无新 REA job；基准哈希复核 `War3.exe=487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（Get-FileHash 一致）。
- 查过并复用：`netcmd::CommandRecordChain`/`ChainRecord`/`step_gated`/`command_chain_step`/`top_up_loop`、`replay::next_batch`/`SUBCODE_TIME_EVENT`/`SUBCODE_TIME_SLOT`、`turn_metering::fold_step`、`world_entry::{push_command_record,frame,ticks,command_chain,set_command_sender}`、`tick_runtime` ClockHost/WorldTickHost 补给环、`entry_cmdqueue_e0231` 既有 `mk_chain`/`open_gate`/`FullHost`。未改 `world_build.rs`/`client_host.rs`/`world_entry/drive.rs`/`local_ready_tests.rs`/`tick_runtime` 三键面。

### 原版锚点 → 产品对照（本窗消费面）
| 原版锚点 | 原版事实（E-0342 B5 / E-0231 D / e2219f raw） | 产品既有 | 本窗 |
| --- | --- | --- | --- |
| `FUN_6f310f20` | 先 `FUN_6f30ade0(1)`（一步一记录），无记录再 `FUN_6f30bac0()`（子状态 2/3 流解析），返回 0=断环 | `step_gated` 一记录/步；空链 `Ok(None)`→`top_up_command_buffer=false`→turn 环退出；`bac0` 本地恒不触发 | 合同回归钉断环/续链恢复 |
| `FUN_6f310f50` | 门 `[env+local*0x304+0x2ec]==0 ∧ [env+(local==0?1:0)*0x3fc+0xfd4]==0`；读 `[env+0x1c78] vt+0x24` 缓冲，`[env+0x2244] < len` 组 0x1f（头=`FUN_6f30c560([env+slot*0x304+0x2dc])`＋长度差＋拷贝）→`6f30b940(0x1f,flag=2)`→`0x225c += len&0xffff` | 无本地 provider 生产方（`provider_pump` 由宿主透传）；`CommandRecordChain` 仅消费记录；`0x225c` 未接 | 留正式 provider 接口与断点（见下） |
| `FUN_6f310c80` 消费 | `FUN_6f3086a0=consumed`；`param_2=泵槽`；`[slot*0x304+0x284]+=consumed`；`[env+0x225c]-=consumed`；**consumed==0→param_3=0**；mode≠0→`0x2258=(x*7+consumed)>>3`；`[slot+0x2e0]` 减至 0→`FUN_6f30b460(param_2,0)`；`param_2==local_slot ∧ mode≠0`→回合收尾带 | `step_gated` 计量分槽/回合 `round_count`/槽0信用/预算归零/收尾带计数；**此前未按 consumed==0 置 mode=0，且 SaveComplete 推 local_slot、预算支不分槽** | 修正（`chain.rs`）：`mode_active = frame==0x1f && consumed>0` 门控折叠/收尾带/预算支；预算支与 SaveComplete 限已建模 slot 0 泵槽并推 `pump_slot` |
| 记录事项 | `consumed==0`（截断/空流/不可解析批）仍先 `param_2==0` 推 `round_count`，再 mode 置 0 | `round_bumped` 在零消费仍推 | 回归钉住（真档 `6d 00`） |

### 实现范围
- `crates/war3/src/netcmd/chain.rs`（仅 `step_gated` 计量段）：① `consumed==0 → mode=0`（0x1f 折叠哈希/本机回合收尾带/预算支均不触发）；② 预算归零 SaveComplete 请求推 `pump_slot`（原 `param_2`），且预算支仅作用于已建模的 slot 0 草稿 `[env+0x2e0]`，非零泵槽不误扣 slot 0；同步注释。
- `crates/war3/tests/entry_cmdqueue_e0231.rs`：`FullHost` 增 `diag_credit: Option<i32>` 与 `command_chain_step` 覆写（默认 None＝记录链唯一信用源）；新增 4 测：
  1. `local_0x1f_payload_boundaries_and_zero_consumption_mode`：最短带命令载荷 4B `[42 01 00 01]`（consumed=1/信用1/回合收尾带）、3B 零流有效批 `[42 00 00]`（consumed=0→mode 置 0）、真档截断 `6d 00`＋声明长截断 `[42 05 00 01]`（静默容忍/无信用/不动折叠收尾）、缺席子码 `0x55` DefaultExit（计 1B 消费）、首步消费 8B（fold 首步=1）。
  2. `local_0x1f_budget_exhaustion_and_nonlocal_slot`：预算 3→1 部分、2→0 归零（SaveComplete 槽 [0]）、1→0 超冲不为负；本机槽3+泵旗标→泵槽3（信用只入槽3、不推回合计数、本机槽匹配收尾带触发、slot0 预算草稿不动）；本机槽1+泵旗标关→泵槽0（信用入 env+0x284、收尾带不触发）。
  3. `local_0x1f_record_credit_drives_turn_and_continuation`：记录车道端到端（`diag_credit=None`）：32B 记录→1 次补给/1 turn/3 GameTick/game_ms=15/缓冲7/预算0/round=1/credit=32/fold首步=4；下帧空链无钩→BufferDepleted、预算 25 保留、0 GameTick；再下帧迟到 43B 记录→缓冲7+43=50、预算25+25=50、2 turn/6 GameTick/game_ms=45/缓冲0/预算0/round=2/credit=75。GameTick 全部来自记录消费数据。
  4. `diagnostic_host_credit_lane_is_distinct_from_record_credit`：`diag_credit=Some(25)`（ClientHost 诊断形）：空链由宿主钩供 25→1 turn/3 GameTick，但 round=0/credit=0/fold=0（非记录计量）；链非空时先步记录 2B、链空后同帧回落诊断 25（topup journal `[(25,25),(2,2),(25,27)]`，round=1/credit=2）。

### 正式 provider 接口（供开局宿主后续接入；本窗不接线）
- **缓冲**：`env+0x284`（=slot0 记录 `+0x284`）命令缓冲（ms 值，25/turn 消耗，补给加 consumed）；`env+0x225c` 信用冲销累计（入队 0x1e/0x1f 加记录体长 `&0xffff`，消费减 consumed；产品同字段=`worldclock.adapt_a_225c`，当前未接线）；`env+0x2244` provider 游标 + `[env+0x1c78]` vt+0x24 读缓冲（`cursor < len` 才组记录）。
- **tick**：`WorldClock::advance` 首部 `provider_pump`（走时门开前）→帧增量/速度→turn 环 `while budget>=25`：`buffer<25` 时循环 `top_up_command_buffer`（每成功步=`FUN_6f310f20` 返回 1，取 `local_credit` 加 buffer）；失败/链空断环，预算保留至后续帧。每 turn `RATE_TABLE[rate_idx]×state` 派发 5ms GameTick（仅状态 4/5）。
- **槽**：`pump_slot = record.pump_flag ? local_slot : 0`；`[pump_slot*0x304+0x284]` 分槽入账，仅 pump_slot==0 进命令缓冲并推 `round_count`；收尾带条件 `pump_slot==local_slot ∧ mode_active`；`local_slot` 原版源=`[env+0x610]`（本机合法槽）；记录 `+0x14` clamp `>0x3f→0x32`。需宿主供给 `local_slot_0610`、记录 `slot`/`pump_flag`、以及按槽 `[slot*0x304+0x2e0]` 预算（当前仅 SessionRecord slot0 草稿）与 `FUN_6f30b460(pump_slot,0)` 路由。
- **失败**：空链=`None`（枯竭/断环）；流/解码 `PumpError`=审计 `pump_errors+1` 并按枯竭 None（不中止帧）；截断批/零流=静默容忍 `Some(0)`（一步成功、无信用，环继续）；正式本地应把空链宿主钩保持 `None`（无 provider 流时 `FUN_6f30bac0` 本地返回 0 断环），`ClientHost`/测试 `diag_credit=Some(25)` 只作诊断并与记录信用分开标示。
- **缺口**：本机 `FUN_6f310f50` provider 生产链（门条件/`0x1c78` vt+0x24/`0x2244` 游标/`0x2dc` 头字节/`0x2ec`/`0xfd4` 字段）、`0x225c` 与 `worldclock.adapt_a_225c` 的入账/冲销接线、按槽预算域尚未实现。

### 未决观察点 / 跨窗移交
1. **已证实差异（越本窗第一阶段文件认领）**：`FUN_6f310c80` 折叠式原版=`[env+0x2258]=(prev*7+consumed)>>3`（e2219f raw、E-0231 §消费注记、E-0342 B5 三处一致；EMA 7/8+1/8），产品 `netcmd/pump_statics.rs::turn_metering::fold_step` 为 `prev*7+(consumed>>3)`，且 `netcmd_pump_slots_e0210.rs:347-354`、`replay_playback_e0214.rs:593-596` 旧期望编码错误式。本窗未改（认领仅 `chain.rs`/`entry_cmdqueue_e0231.rs`），新测只钉 prev=0 首步（两式同值）与 consumed==0 不步进；移交后续窗修 `fold_step` 单一源并同步两旧测试与 `chain.rs` 调用。
2. **`0x225c` 冲销未接线**：`CommandRecordChain` 无入队长度加账与消费减账；需正式 provider/宿主把 `0x1e/0x1f` 长度入 `worldclock.adapt_a_225c` 并在消费步扣 consumed。
3. **本地 0x1f provider 生产面缺**：`FUN_6f310f50` 的 `[env+0x1c78] vt+0x24` 缓冲/游标/门/头字节与 `0x2e0` 按槽预算未建模；记录体长度 2 样本与该 provider payload 布局的批次映射仅知「头字节+长度差+拷贝」，未逐字节闭合。
4. **工作负载名注记**：`worldclock.rs` 字段 `adapt_a_225c` 注释仅称「自适应输入 A」，按 E-0231/E-0342 实为 `0x225c` 信用冲销累计；留待接线窗统一注记。
5. `FUN_6f30ade0` 对 0x1e/0x1f 的校验和（`0x227c` 混入）未在 `chain.rs` 步进模型承载，沿留。

### 验证结果（定向；全量未跑〔多窗口令〕）
- `cargo check -p war3 --lib`：exit 0（Finished dev profile 40.84s；既有 warnings 未新增）。
- `cargo test -p war3 --test entry_cmdqueue_e0231 --test chain_live_e0231 --test worldclock_e0231`：entry_cmdqueue 9 passed/0 failed（新增 4 测全绿；GameTick 来源标注：`local_0x1f_record_credit_drives_turn_and_continuation` 与 `diagnostic_host_credit_lane_is_distinct_from_record_credit` 首帧=显式 `diag_credit` 钩；记录车道测所有 turn/GameTick 由 0x1f 记录 consumed 信用驱动），chain_live 10 passed/0 failed（其 `record_stream...` 末段信用为 FullHost 诊断 `Some(25)`），worldclock 14 passed/0 failed。
- 同域回归：`cargo test -p war3 --test input_cmdqueue_e0174_e0210_e0219 --test netcmd_pump_slots_e0210 --test save_complete_loop_e0231_e0213`：18 passed / 6 passed / 3 passed，全 0 failed。
- 未改 `world_build.rs`/`client_host.rs`/`world_entry/drive.rs`/`local_ready_tests.rs`/`tick_runtime`。
