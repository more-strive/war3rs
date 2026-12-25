# DOTA-GAME-READY-E0342B 续取证窗（2026-12-25）

## 任务目标

在 D:\code\GameCode\war3rs 主目录，闭合原版 1.27.0.52240 从菜单 Play 和直接进图到 PLAYING、首个 GameTick、持续走时和脚本定时器回调的生产端契约；逐项核对任务书五项（启动/就绪/走时门、装载/脚本/拒绝分支、帧泵/回合信用/持续 GameTick、三键注册与定时器回调、本地槽状态）。纯取证窗：只写证据/解析器/摘要/任务记录/轨道与台账，零 crates 行为码改动。

## 开工基线

- HEAD `e4fb4e1e3a792bb01d2ab047e2f513c250e89eae`（origin/main 同值）；`git status` clean。
- SHA-256 实跑（Get-FileHash）：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`；DotA v6.83d `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c`（`testdata/` 与 `testdata/WarcraftIIIFrozenThrone/Maps/` 两份同值，全部对合）。
- 读 AGENTS.md、PROJECT.md、EVIDENCE.md、TRACKS.md、CONVENTIONS.md、ACCEPTANCE.md、COLLABORATION.md、evidence/README.md；TR-BATTLE/TR-GLUE 前沿与详情；E-0231/E-0338/E-0335/E-0342/E-0245/E-0213 等。

## 证据依赖（引用不重证）

E-0231（世界运行链/事实 F/G/H/I）、E-0338（装载链 G1-G4）、E-0335（0x4009007f 槽七站表/PANELDEEP）、E-0342（前存 9 job）、E-0245（槽状态/GetPlayerSlotState/[player+0x270]）、E-0287（CTestGameSetup slot3 六臂）、E-0291/E-0302（调用面）、E-0279（音频静音带）。在库旧 raw 跨库复读 6 件（A2/b/e/f/g/i）。

## 新增 REA 取证（共享 spool `D:/tools/rea-snapshots/rea-job.mjs`；4 job 全收）

| job | raw | 调用 | 状态 |
|---|---|---|---|
| `e0342j-local-path-loadfile-ready.json` | `out-20261225044840-job_e0342j_localpath-6n5j.json` | 21 | 20 ok + 1 `procedure_callers 0x6f2851a0` invalid_request（未定义区无过程体；零桥反汇编补齐） |
| `e0342k-sched-callbacks-state.json` | `out-20261225051246-job_e0342k_sched-u45d.json` | 21 | 全 ok |
| `e0342l-mode-switch-timer.json` | `out-20261225052018-job_e0342l_more-ig3i.json` | 17 | 16 ok + 1 `procedure_callers 0x6f30c8c0` invalid_request（未定义区；零桥反汇编补齐） |
| `e0342m-net-producers.json` | `out-20261225053858-job_e0342m_net-nbnk.json` | 20 | 全 ok |

raw sha256：j `3e0cb7d9…d991`、k `23c49d50…0805`、l `fc3f52b0…423e`、m `4582cef5…0327`；job sha256：j `4e26fe7c…cc5`、k `ecbbed83…2b5f`、l `9aef4802…738a`、m `bd4068a9…3a61`。两 invalid_request 已定位原因（地址在未定义代码区，Ghidra 无过程体），用本地 capstone 零桥反汇编读取：`0x6f2851a0`=cmp [ecx+0x10],0→jne→0x6f2851c0(return 1)；否则 push esi; lea esi,[ecx+0x15]; xor edx,edx; mov cl,[ecx+0x14]; push 0; call 6f30e020; mov edx,esi; mov cl,al; call 6f2832f0（返回 1）；`0x6f30c8c0`=时钟 thunk（call 6f049550 → TLS13 → env+0x10 → +8 → call 6f154d40 取时 → 压参 → call 6f30ff00），与 E-0231 事实 C 一致。失败输出不入库，不构成证据。

摘要：`evidence/summaries/e0342b-start-path-gates.txt`（95,912 B，sha256 `17c9c780af514211960cac2bd1cc125d53f5906ae5a0b792bf1e8d99b2de73d8`，`--write`/`--check` 双跑同哈希）；解析 `evidence/parsers/probe_e0342b_start_path_gates.py`（v1）。

## 运行期只读采样（隔离副本；AGENTS.md 2026-11-13 15:58 用户令）

对象：`.local/e0342b/inst`（War3.exe/Game.dll 哈希与 testdata 对合、去 version.dll+dz_w3_plugin.dll；主目录 testdata 未动）、`-window -opengl`、窗口当轮移 y=-30000 全程离屏；只读原语（Toolhelp/OpenProcess(VM_READ|QUERY)/ReadProcessMemory/PostMessage 键盘）；零注入/零写/零挂起；外部 taskkill 收进程；探针源码留 `.local/e0342b/`（不入仓）。
环境方法：TLS 索引全局 `[Game.dll+0xbb8628]`=32 → TEB32 `s32` → `[s32+13*4]` → `+0x10` → `+8` → env（与 E-0231 事实 C thunk 同链）；屏幕枚举 `CGlueMgr+0x180`；玩家对象表 `CGameWar3=[0x6fbe4238]+0x58` 16 槽。

四跑（菜单→单人→Skirmish→DotA v6.83d→Play→装载屏→SPACE 关屏）：run1（PLAYING 0.5s×20 采样）、run3（30-50ms 全程 352 样本）、run4（2ms 变化触发 50 事件）、run5（1ms 队头密采 24,219 样本）。
- `env+0x278`（slot0 记录）：Skirmish=1 → 装载屏（屏 1）=3 → 关屏瞬间（屏 17）=4（run4 t=13.792/run3 t=15.437/run5 t=15.2195）。
- `env+0x614` **全程 0**（24k+ 样本）；`env+0x610`=0；`tag=0x4c4f4f50`(POOL)。
- PLAYING 后：`0x1c70` ~1000ms/s 增；`0x2250` 1..24 巡；`0x2258`≈103；`0x225c` 94..110；`0x22a8`=2、`0x22b4`=1、`0x22b8`=1、`0x22bc`=0。
- 定时器管理器：`DAT_6fbb82bc` 非空；`[mgr+0x38]=[mgr+0x3c]=0` 门开；`[mgr+0x40]/[+0x44]` 非零；`DAT_6fbb81d4`=0；`DAT_6fbb82d4`=0x43958000(299.0f)。
- 队列：`[env+0xf40]` 头只捕 type 31(0x1f, len2/45) 与 26/27(0x1a/0x1b len4)；未捕 type 28(0x1c)。
- 玩家对象：CGameWar3+0x54=16；+0x58 16 槽玩家对象（+0x264 色 0..11；+0x268 控制器 0/5；+0x270 状态 0/1；+0x278 0/1）。

产物入库：`evidence/experiments/e0342b-rt-menuplay-summary.md`；`e0342b-rt-menuplay-playing-samples.json.gz`（sha `811fc1a9…2271`）、`e0342b-rt-menuplay-transition.jsonl.gz`（`2f23f1a7…63b89`）、`e0342b-rt-menuplay-dense.jsonl.gz`（`187e5e44…c917d`）、`e0342b-rt-menuplay-tight.jsonl.gz`（`af075cb8…ebdc`，run5 1ms 密采 24,219 条）。

## 逐项结论（对应任务书五项）

1. **启动/就绪/走时门**：静态闭 `0x40090081→6f2847f0→6f1c2330→6f1c1cd600`、`6f1c2a90`/`6f2c6d60` 三元汇合、`6f3551a0` 四站极性（6f284b10/6f284c60 注册、6f1c1f20/6f1c2a10 注销）、`6f2848d0` 成功尾注册 `0x4009007f→6f284c60`、失败尾 `6f30e9c0(slot)`。运行期：`env+0x614` 恒 0 → `FUN_6f30bac0` 解析体在本地不运行；0x10/0x1b/0x1c 在本地不是由流解析供给（队列只捕 0x1f/0x1a/0x1b 记录）。本地 3→4 触发现象已测（关屏瞬间），静态能写 4 的三站仅 6f310900/6f30b460/6f30d910；后两者条件不满足，指向 6f310900（0x1c 回调）但 1-2ms 未捕 0x1c 节点 → 保留为开放未决①（下一采证点见未决）。
2. **装载/脚本/拒绝分支**：静态两路台阶（6f281330 -loadfile / 6f2da110 菜单 Play）与 `6f1c60a0` 首站 `6f1ca1e0`、`6f282fc0` 0x200 存档/常规分流、`6f1c5bb0` 13 段均已列。运行期只测菜单 Play，-loadfile 未跑（新未决⑥）。
3. **帧泵/信用/持续 GameTick**：静态 `6f30ff00` 泵（`0x278<4→return 1`、`2248` 首帧门、`0x2250` 25ms/turn、`0x1c70+=5`、`0x22c0` 模 250、`0x1c6c` 1/0/3）、`6f310f20`（ade0(1)→bac0→ade0(1)）、`6f310f50`（0x1f 补，门 `[slot+0x2ec]==0∧[slot==0?1:0]*0x3fc+0xfd4==0`）、`6f310c80`（`284`/`225c`/`2258` 记录+回合冲刷）全链。运行期：`1c70`/`2250`/`2258`/`225c` 实测值与 0x1f 记录（len 2）相互印证；`0x22a8`=2 → 档位 {3,4,5}×倍率→5ms 子步。
4. **三键注册与定时器回调**：`6f3551a0` 四站极性 asm 定谳；`6f02efc0`/`6f02eef0` 门 `[mgr+0x38]==0`/`[+0x3c]==0` 运行期=0 门开；`6f0430d0` 读 mgr+0x40/+0x44；`6f036e70` 步进体 `[tim+0x4c]&1`/`[tim+0x48]<=now`/`[tim+0x40]`；`6f057a90`(ecx=5→6f30c8c0/0x18→6f30b8c0/0x19→6f306fd0) 与 `6f30e540`/`6f30d640` 安装/拆除站闭；`mgr+0x38/+0x3c` 写方与 `DAT_6fbb81d4` 推进沿留；实际脚本回调未在本轮运行期取证（定时器域由产品消费侧已有 dota_tick_e0231 覆盖）。
5. **本地槽状态**：写方全表（6f282510/6f1ca1e0/6f1c7fe0/6f2831b0/6f284b10/6f284c60/6f302160/6f1bf6b0/6f1c9bb0/6f311d30）；运行期 CGameWar3+0x54=16、+0x58 16 槽玩家对象实测值域；CNetSession 记录 `env+8+slot*0x304+0x270` 与玩家对象 `+0x270` 同偏移异宿主，记档防混。

## 写码契约表

详见 `docs/evidence/e0342.md` 增补 B「写码窗口契约表」14 行（原版站点→触发时点→重建接口→现有套件断言落点：chain_live_e0231/local_ready_tests.rs/melee_parity_e2e_b8/melee_stopmap_e0269/worldstart_e0231/worldclock_e0231/frame_driver_e0231/dota_tick_e0231/enter_cmdqueue_e0231 等）。

## 验证结果（定向；全量未跑〔多窗口令〕）

- `python -I evidence/parsers/probe_e0342b_start_path_gates.py --write` → `WROTE evidence/summaries/e0342b-start-path-gates.txt sha256=17c9c780af514211960cac2bd1cc125d53f5906ae5a0b792bf1e8d99b2de73d8 bytes=95912`；`--check` → `CHECK OK` 同哈希（双跑同哈希）。
- `cargo test -p war3 --test evidence_index_format`：6 passed；0 failed（TEMP/TMP 指向 `.local/e0342b/tmp`；PATH 前置 `/d/c-migrated/cargo/bin`）。
- `python -I scripts/window_stage.py sentinel --fix`：clean（开工/收班）。
- 4 job REA 调用 21/21/17/20，零 isError（两条 procedure_callers invalid_request 已注明并零桥补齐）。
- **全量未跑（多窗口令）**。

## 未决项

1. 本地 0x1c 真实入队者与 `6f310900` 触发站（`0x614` 流路已证非本地；1-2ms 队头未捕 0x1c）→ 下一采证点：SPACE 关屏瞬间 <100µs 队头轮询 / `6f30b8c0`/`6f306fd0` 调度 payload 定址。
2. `[DAT_6fbb82bc+0x38/+0x3c]` 直接写方（运行期两值=0 已测；静态只读站）。
3. `DAT_6fbb81d4` 与族 `[+0x48]` 推进方。
4. `[player+0x270]=2` 业务名 LEFT/AI 与 `6f1c9bb0` 0x278 域归属。
5. `6f306fd0`/`6f30b8c0` 间接承载（注册站已闭，payload 类型未定）。
6. `-loadfile` 直进运行期同表未采。
7. `env+0x58` 非玩家指针表误读边界（`6f1c3330` 宿主需按调用现场定；本班记档不改口）。

## 改动文件

- `docs/evidence/e0342.md`（增补 B）
- `docs/EVIDENCE.md`（E-0342 行增补列 token「＋E-0342B续取证」；6/6 索引格式测试绿）
- `docs/tracks/tr-battle.md`（前沿行 1:1 替换＋R663 流水行前插）
- `.zcode/plans/battle-parity-ledger.md`（R663 节追加）
- `.zcode/plans/dota-game-ready-e0342b-20261225.md`（本记录，新件）
- `evidence/parsers/probe_e0342b_start_path_gates.py`（新）
- `evidence/summaries/e0342b-start-path-gates.txt`（新）
- `evidence/jobs/e0342j-local-path-loadfile-ready.json`、`e0342k-sched-callbacks-state.json`、`e0342l-mode-switch-timer.json`、`e0342m-net-producers.json`（新）
- `evidence/raw/out-20261225044840-job_e0342j_localpath-6n5j.json`、`out-20261225051246-job_e0342k_sched-u45d.json`、`out-20261225052018-job_e0342l_more-ig3i.json`、`out-20261225053858-job_e0342m_net-nbnk.json`（新）
- `evidence/experiments/e0342b-rt-menuplay-summary.md`＋ 4 gz（新）

未提交他人文件；.local/e0342b/inst 属本任务可再生成中间目录，留待收尾清理或按需保留（1.2G）。
