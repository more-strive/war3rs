# 世界运行链取证班（E-0231）：地图装载核结束→世界初始化→时钟启动→首次世界更新

日期：2026-11-14。窗口性质：**纯取证窗**（查库→投 job→登记→调用图交付，零行为码）。

## 任务目标

查清并逐段打通「装载核结束→世界初始化→时钟启动→首次世界更新」的证据面，形成可追溯调用图（已证/未证/动态待验三态）。后续写码窗按图逐子步实现独立世界运行模块（模块划分由证据决定；不动 game_session 主干/脚本/对象数据/渲染）。

## 基线与目标身份

- 基：main 工作树（b0d881a1 后）。目标：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716…b09d0c3a`（开工实测对合）；War3.exe `487622df…7ee5e0f2`（对合）。
- 共享驱动 `D:/tools/rea-snapshots/rea-job.mjs` 活（他窗 e0211j 刚收），串行排队，不切目标不终止。

## 认领

**认领 E-0231（2026-11-14；建档前全库 grep `E-0231|e0231` 零占用）**：世界启动→时钟→首次更新子系统面（对局启动体尾部内层 callee + 引擎主环带体 + 帧泵驱动源 + 世界时钟锚）。

## 查库结论（命中引用，不重证）

- **启动链外圈（已证）**：E-0212 事实A（-loadfile/Skirmish 双源→FUN_6f2856d0 会话启动编排宿主→键 0x4009007e 条件送启动体 FUN_6f2848d0→双校验→FUN_6f1c5bb0 世界启动编排→FUN_6f76e960 世界初始化）；E-0229 §⑥⑦（Play 链十站/通道键族 0x40090072..81/CTestGameSetup switch）。
- **世界启动编排体全文（已证，raw 在库）**：`evidence/raw/out-20261112083545-e0212i-chainup-0a5k.json` 含 FUN_6f1c5bb0(5041B)/FUN_6f1c60a0/FUN_6f2850c0 伪码全文——E-0212 摘要只取了头段，本班消费全文补callee 语义面。同 raw 家族：FUN_6f76e960（e0212g）/FUN_6f2848d0（e0212j）/FUN_6f2856d0（e0212 tail3）。
- **引擎帧环（已证）**：E-0176 事实④（引擎主循环=FUN_6f05f710 564B，『Engine %x』线程名，EvtSched 调度器线程承载〔安装方 FUN_6f05e410=EvtSched.cpp@0x311 初始化，E-0226 字形带⑥〕；环内序=FUN_6f158940 等待→0x102 路径→FUN_6f05fca0→**FUN_6f0603b0 主泵**→[ctx+0x44&2] FUN_6f059b00 第二泵→四体→FUN_6f1577e0→[ctx+0x2c]==1 时 FUN_6f05fb10）；E-0164 事实②（主泵=TSTimerPriority 堆泵，GetTickCount 到期弹出出锁直调）；E-0216（合成编排 FUN_6f175550+层回调挂接+CLoading 逐帧 FUN_6f2bd430）；E-0206（FUN_6f05fb10=AUEvtContext 状态泵，逐帧行走站）。
- **世界时钟泵（已证，raw 在库，本班发现）**：`evidence/raw/out-20261112152312-e2219h-fill2-xzwk.json` 含 **FUN_6f30ff00（5637B 顶层帧泵）全文**——E-0219 只登记为「读侧分层」的一环，其**世界时间累加/tick 发射语义未被消费过**：
  - 开跑门 `[env+0x278]<4 → return`（会话状态机 ≥4 才走时）；
  - 帧增量 delta=param_1−[env+0x224c]（[env+0x2248]!=0 时 delta 清零=首帧门）；速度倍率 [env+0x22b0]←DAT_6f987f14[0..6]（gamespeed 表），分子分母 [env+0x22b4]/[env+0x22b8]；
  - **未暂停门 [env+0x22bc]==0** → `[env+0x2250] += 0x22b4*delta/0x22b8`（世界时间预算，cap 4000）；
  - **25ms 粒度**：`while 0x18<[env+0x2250]`：本机命令缓冲 [env+0x284] 补足（FUN_6f310f20）→扣 0x19/0x19→状态 4/5 时构造 **CNetEventGameTick**（vtable 直名、键 0x40090092）按速率表 DAT_6fb69460×因子（FUN_6f2877b0/7c0）以 **5ms 子步**循环经 **FUN_6f30ada0**（记录链派发器）发射，[env+0x1c70]+=5/0x22c0 环 250；空闲补 **CNetEventIdleTick(0x40090093)/CNetEventAsyncIdleTick(0x40090094)**；
  - 速率≠1 时 200ms GetTickCount 超时清零预算（防快进失控）。
  - 互证：E-0213 面三（+0x22bc 暂停旗标/+0x610/+0x278 域）、E-0219 事实①（FUN_6f30ade0→FUN_6f3098d0→FUN_6f310c80→FUN_6f3086a0 命令泵链）、E-0210（turn 计量）。
- **动态待验面（在档运行期）**：E-0206/E-0228/E-0230（断点=「CGameUI 构造完成→世界开始计时」之间；WM_ACTIVATEAPP→s13 武装必要非充分；世界启动门槛非确定三态模型）；E-0104（环形带只反映泵存活，判据证伪）。
- **暂停冻结（已证）**：E-0213 面二/四（FUN_6f27d450 `[gs+0x20]==0` 未暂停门+FUN_6f30e9a0 在局门+宿主停媒体/发冻结命令/CGameUI+0x25c）；与 FUN_6f30ff00 的 +0x22bc 门同域互补。

## 证据空洞（本班投 job 面）

1. FUN_6f1c5bb0 全文已读但其 **~40 个内层 callee 语义零覆盖**（伪码在库索引 2648 体中 MISS）：尾部时钟启动候选 FUN_6f1cd100/FUN_6f1c3200/FUN_6f266ae0/FUN_6f3599f0、JASS 双回调装配 FUN_6f7e3200(+FUN_6f2698b0/6f269860)、会话门 FUN_6f76e2d0/6f76e8d0/6f76e670/6f76f7c0、游戏对象 ctor FUN_6f026190、会话切换体 FUN_6f02fcf0、会话生命周期宿主 FUN_6f1c1f20（0x8026a 平移 tick 注册方）等。
2. 引擎主环带体 FUN_6f05fca0/6f05fd10/6f05b080/6f05fc10/6f05fcd0/6f05ee90/6f05dce0/6f05de80/6f060500 + 消息泵空闲链 FUN_6f155870/6f1552e0（FUN_6f30ff00 驱动源候选带）。
3. **FUN_6f30ff00 驱动源**（procedure_callers=[]〔E-0219 未决②〕→需 xrefs 找挂接点）；DAT_6fb684c8 空闲链全局写方；DAT_6fbe4238 游戏对象单例读写面。
4. 速率/速度表：DAT_6f987f14（7 档 gamespeed 表）字节、DAT_6fb69460 速率表语义、DAT_6fbe56e0（GameTick 事件 float）。

## REA 依赖

job-e0231a/b/c（evidence/jobs/，批量 batch_decompile+xrefs+callers）；raw/摘要入 evidence/；subject 钉 e04d1716。

## 交付（第一轮）

- `docs/evidence/e0231.md`：**可追溯调用图**（装载核→世界初始化→时钟启动→首次世界更新，逐边标 已证〔E-ID+raw 锚〕/未证〔本班 job 收口或沿留〕/动态待验〔运行期窗〕）。
- EVIDENCE 索引行 + TRACKS 挂号（TR-BATTLE 邻接或新行）。

## 未决预登记

- 世界模拟本体（CNetEventGameTick 键 0x40090092 的消费方=世界推进真身）按 job 结果决定是否本班收口或沿留。
- 运行期断点成因（世界计时为何未启动）归他机/用户（E-0206 适用范围），本班静态面不裁。

## 实现范围（本班）

零 src 改动。只写 docs/evidence/e0231.md + evidence/{jobs,raw,parsers,summaries} + EVIDENCE/TRACKS 两行 + 本台账。

## 验证结果

- **REA**：8 job（a-h）71 调用零 isError；raw 八件入 `evidence/raw/`（SHA-256 逐份记 e0231.md）；subject 全钉 e04d1716。
- **解析**：`evidence/parsers/e0231_parse.py` v2 双跑自检同哈希 `1f81678a…43b5cc`、零缺体（60 直收+2 复用）；摘要 `evidence/summaries/e0231-worldrun.txt` sha256 `340e3a56…f25e5c`。
- **守卫**：`cargo test -p war3 --test evidence_index_format`（隔离 target）→ **5 passed; 0 failed**（索引计数 226/列上限/ID 升序/链接在档全过）。
- **标准入口**：`powershell -File war3rs.ps1 test` 实际输出=止于 `baseline_corpus_audit_e0130` FAILED（散文件 33≠登记 36，语料目录漂移，既有白名单，归 E-0130 重登记循环；本班零触语料零 src 改动，与本面无关）；该红前序套件全绿。
- **提交**：`scripts/window_stage.py commit`（临时 index+CAS）；EVIDENCE.md 以「HEAD 基+本班两行」直造 blob（剥离他窗在途 E-0229 行改动）。

## 第一轮交付结论（详见 docs/evidence/e0231.md）

五问题静态面全部作答：交接边/调度者/世界时间/三层阻断/已证顺序；**沿留八项**（世界模拟本体=下一取证面首项；时间戳源体/安装原语实参/跨线程序等）。后续写码窗四条消费刀就绪：①env 时钟模型（独立世界运行模块首刀）②就绪门/开战提交状态机（会话挂点归集成窗）③JASS VM 会话双回调（归脚本窗）④主循环空闲回调挂点。

## 轮次 2（写码窗·刀1：世界时钟泵模型，2026-11-14）

- **目标**：第一子步=FUN_6f30ff00 可执行转录（世界时间预算/tick 派发）。证据=E-0231 事实D+增补段（消费期补录两 job：i 汇编定谳 ftol 操作数/子步递减、i2 常量钉值）。
- **证据 ID**：E-0231（唯一消费源；E-0213 面三/E-0219 事实① canon 经其引用）。
- **REA 依赖**：job-e0231i/i2（71+3 调用累计 74，零 isError）。
- **实现范围**：`crates/war3/src/worldclock.rs`（未入 lib.rs——objdb 窗在途，tests `#[path]` 双编译先例=objdata_e0229；零 crate 依赖，晋升=集成窗一行）+`tests/worldclock_e0231.rs` 12 测。零 game_session/脚本/对象数据/渲染触碰；会话挂点未接（advance 为显式输入驱动，非自主更新——不构成可玩/Live）。
- **发现**：暂停语义=累加门+缓冲枯竭间接冻结（两支路都建模）；负预算 unsigned cap→4000 怪癖；0x2258==0/≠0 两支增量分野（带符号直传 vs |Δ|×速度截断）。
- **未决项**：世界模拟本体（GameTick 消费方）=下一取证面；四宿主钩语义；驱动接线归集成窗。
- **验证结果**：worldclock_e0231 12/12（隔离 target D:/Temp/w3world-target）；cargo check -p war3 --all-targets 绿（余警告=基线族 mapload unused imports 等）；rustfmt 触及文件 clean；evidence_index_format 5/5。war3rs.ps1 test 全量未重跑（本刀零 lib 接线、独立测试目标，上轮同口径白名单红 e0130 在档）。

## 轮次 3（写码窗·刀2：世界初始化序模型，2026-11-14）

- **目标**：第二子步=FUN_6f1c5bb0 十三段+尾四体可执行转录（世界初始化编排）。证据=E-0231 事实A（体全文 E-0212 raw i+内层 46 体 e0231a raw），零新 REA job。
- **实现范围**：src/worldstart.rs+tests/worldstart_e0231.rs 10 测（同刀1 tests #[path] 双编译配方，未入 lib.rs）。零 game_session/脚本/对象数据/渲染触碰。
- **要点**：双轨观测（call(va) 全序+具名交互钩）；合取不可短路（FUN_6f02fcf0/F_6f7e3200 无条件调用后 AND）；返回口径=local_888 终门注记；尾四体内联转录（'lga+' 遍历/监听器脏旗/镜头清零/事件 0x80300）。
- **勘正**：刀1「余警告=基线族」不实（worldclock 16 条 dead_code 被 check tail 截断漏看）——本刀两模块 allow(dead_code) 修正+清零复验；tail 截断不可作验收读法。
- **验证结果**：worldstart_e0231 10/10+worldclock_e0231 回归 12/12+guard 5/5（隔离 target）；check --all-targets 本班两套件零警告；rustfmt clean。
- **未决项**：交互钩真值面接线归集成窗；FUN_6f1c3230 体级未消费（jass_arg 钩承载）。

## 轮次 4（写码窗·刀3：CNetSession 游戏状态机+时钟泵升级，2026-11-14）

- **目标**：第三子步=走时门写方（CNetSession::SetGameState 状态机+九转移站）。证据=E-0231 事实F（补录 job j/k 定谳：FUN_6f312740 PDB 直名+转移表+状态名表+11 caller 全归站；勘正事实B 的 FUN_6f1cd500 误记+E-0213 +0x278 语义勘误候选）。
- **实现范围**：src/netsession.rs+tests/netsession_e0231.rs 11 测（新）；src/worldclock.rs+tests 升级（PDB 状态名/PAUSED 转移入模/两钩定性勘正）；未入 lib.rs（同前配方）。
- **验证结果**：netsession 11/11+worldclock 回归 12/12+worldstart 回归 10/10+guard 5/5（隔离 target）；三套件零警告；rustfmt clean。
- **未决项**：回调四站 CNetEvent 类名与触发源；FUN_6f30c230/6f3121c0/6f306e60 体；状态 3 业务名。
