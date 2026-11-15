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

## 轮次 6（运行时装配班：world_runtime/session_runtime 三模型晋升，2026-11-14；轮次 5=并行窗刀4 tick_runtime，编号互让）

- **目标**：用户直派任务书——把 worldstart/worldclock/netsession 从 tests `#[path]` 专用模型晋升为正式运行时组件：运行时持有三态、advance 接显式时间、状态机接入走时门、结构测试 WaitWorld→WorldInitialized→Playing/Paused；不改 menu_preview/GameHost（接线请求）。
- **证据 ID**：E-0231（唯一消费源；raw e0231i/j/k 汇编逐站复核别名关系+极性勘正；e0231a raw=FUN_6f30f6e0 体）。零新 REA job。
- **实现范围**：`src/session_runtime.rs`+`src/world_runtime.rs`（新）+`src/{worldstart,worldclock,netsession}.rs` 修正（见 e0231.md 消费注记：极性勘正/set_rate_tier/Result 失败面/档头勘正）+`src/lib.rs` 五模块注册+三旧套件改 lib 面+`tests/world_runtime_e0231.rs`（新 9 测）+登记四件。
- **撞面**：并行窗 tick_runtime（GameTick 消费链，自称刀4 未登记）互补不冲突；runtime_host 已入库 f095987c（`trait WorldRuntime`/`TickConsumer`/`TickOutcome` 接缝）——见下接线请求。锚表 `#[allow(dead_code)]` 保留（彼双编译域零警）。
- **验证结果**：world_runtime 9/9+worldclock 13/13（T11 重写+T13 新增）+worldstart 10/10+netsession 11/11+guard 5/5+check --all-targets 本班文件零警（余警=基线族六处）——全部在冻结 worktree（HEAD f095987c+本班文件单变量；主树被他窗在途 render/terrain_mesh 瞬态破编译挡，不代修）；全量 --no-fail-fast 红集=既有白名单族零新红（e0130 散文件漂移在档）。rustfmt 触及文件 clean。
- **未决项**：未决⑨ 速度分子/分母写方（#DE 位形=运行时拒绝面）；0x22bc 写方路径未接入；FUN_6f1c1cb0 拆除对记录/时钟的清理写；初始化与开跑站先后序；玩家表长。

## 接线请求（集成窗口执行——本班未动 menu_preview.rs/GameHost/tests/game_host）

1. **runtime_host 世界接缝实施体**（f095987c `trait WorldRuntime{tick(&HudSnapshot)->TickOutcome}`）：适配层建议=新小模块（或 runtime_host 内 impl）持有 `war3::world_runtime::WorldRuntime`+显式时间戳源（tick() 无时参——时间戳供给=适配层职责，勿从墙钟偷读：原版驱动=事实C 回调链 FUN_6f14cd40 未证）；映射=phase WaitWorld/WorldInitialized→`TickOutcome::Idle`、Playing→advance 后按事件有无 Advanced/Idle、`AdvanceBlocked`→`Blocked(reason)`；**不触碰 GameSession 相位机**（接缝纪律=恒 WaitWorld 落档——自建世界模型非合法 Live 观测源，E-0206/E-0104）；速度分子/分母须先取证写方（未决⑨）再接真实驱动，测试/预览态可显式 fixture 供给。
2. **GameSession 侧挂点**（集成窗口裁量）：`GameSession` 增 `world: Option<world_runtime::WorldRuntime>` 字段或宿主侧并行持有；`WaitWorld→Live` 仍走 live_state 观测门单一源（world_runtime 的 phase 投影是**世界编排面**，不并入 glue 相位机，两域分立已在 R7 测试钉死）。
3. **menu_preview**：LOADING-SKIP 边沿后世界态呈现如需 tick 面——经 runtime_host 接缝（上 1），不直连 world_runtime（bin 归属=游戏宿主班接线请求，plan-runtimehost 已注记指向更新）。
4. **别名桥合一裁定**（tick_runtime 刀4 接口请求第④项互指）：本班 `world_runtime::advance` 与刀4 `TickRuntime::drive` 各持一份 env↔记录同步桥（语义同源：env=表基址、slot0 记录=env+0x278/+0x284、turn 尾 5→6 回落）——两实现并存期互不调用；合一方向（单一持有者收编另一侧、或抽公共别名层）由集成窗口按 GameTick 消费方取证面（未决①）定形后裁定，本班不预设。

## 轮次 5（写码窗·刀4：世界 tick 消费链，2026-11-14）

- **目标**：第四子步=第一个真实可观察的 GameTick 消费链（交付边界=「tick 输入→状态变化」可审计链，非复制 worldclock 测试）。证据=E-0231 事实C/D/F+增补段（纯消费）+E-0213 面二/三（暂停旗标层/基址链）+E-0210 事实②④（命令泵链/缓冲门）+E-0229 §⑥⑦（通道键族语境）；零新 REA job。
- **实现范围**：`src/tick_runtime.rs`（WorldTickHost 宿主接口+TickRuntime〔WorldClock+SessionRecord 持有+同一性桥〕+journal 12 变体+drive 全序+八站包装+flip_pause_flag+JASS 挂点登记）+`src/world_events.rs`（ConsumerStatus{Closed/Pending/Unsupported}+consumers_for 四事件键+host_contracts+12 VA 锚）+`tests/tick_runtime_e0231.rs` 11 测；未入 lib.rs（装配班在途）。不触 GameSession/渲染/脚本模块（接口请求见下）。Pending 项（世界模拟本体/JASS tick 执行/空闲下游/存档观察者）无可执行钩；Unsupported（单位移动/寻路/战斗伤害/AI）不实现。
- **多窗撞面**：与运行时装配班（world_runtime/session_runtime 晋升，本台账并列段）同档互补——其 advance 与本刀 drive 的别名桥语义同源（env+0x278/+0x284=槽 0 记录域），合一裁定归集成窗；与渲染窗（terrain）零交叠（其 terrain_mesh.rs 瞬态编译错挡主树全量→冻结树配方 #327）。
- **接口请求（交集成窗）**：①lib.rs 注册 world_events+tick_runtime 两行（装配班已注册 netsession/worldclock/worldstart/world_runtime/session_runtime）；②WorldTickHost::hud_refresh → HudRuntime::update 每帧接线（原版 HUD=渲染分链独立，勿以本钩冒充原版驱动）；③runtime_host（f095987c）WorldRuntime/TickConsumer 零语义接缝适配：TickRuntime 可作 tick 底座（ts 源=宿主帧时钟；本刀不触会话相位机，纪律兼容）；④装配班 world_runtime.advance 与本刀 drive 别名桥合一。
- **发现**：①缓冲单域纪律——补给步若累加 record 副本而 turn 消耗只在 clock 副本直减，双副本漂移（信用重复计入，测试 grants 3≠5 暴露）；收口=补给只写 clock、drive 收口统一回落 record。②子计数环算术自查：51 子步 255−250=5（初算 205 错，测试红暴露）。③PAUSED 槽 1 回充臂净零回充，turn 环靠命令缓冲枯竭退出——宿主信用供给须有限否则环不退（原版形态如实转录）。
- **未决项（新登记）**：速度分子/分母 env+0x22b4/0x22b8 写方未证（走时前宿主须初始化，den=0 原版同为异常路径不兜底）；命令缓冲信用量语义=记录链到达节奏外域；IdleTick/AsyncIdleTick 下游消费方未取；世界模拟本体（未决①）仍缺。
- **验证结果**：tick_runtime_e0231 **11/11**+worldclock 回归 12/12+netsession 11/11+worldstart 10/10+evidence_index_format 5/5（隔离 target；冻结树 HEAD f095987c+本刀三文件单变量）；**共存验证**=换入装配班在途 worldclock/netsession 复跑 11/11；check --all-targets 本刀文件零警（测试双编译域 HEAD 未消费项 4 条 dead_code 以测试侧 mod 声明 #[allow(dead_code)] 吞，源文件彼时他窗在途不跨窗改）+rustfmt 三文件 clean；主树全量未跑（渲染窗在途挡 lib 编译；e0130 白名单红在档，口径同刀1-3）。

## 轮次 7（写码窗·刀5：世界入口链 world_entry，2026-11-15）

- **目标**：用户直派任务书——检查并补齐「主菜单 → 地图装载 → 世界初始化 → GameTick」工程接缝，明确离可玩缺什么；只实现证据闭合接缝，单位移动/寻路/战斗/AI/JASS tick 保持 Pending。
- **证据 ID**：E-0231（唯一新增消费源：事实A/D/F/G/H/I+新沿留）+在库邻接 E-0212/E-0213/E-0210/E-0219/E-0229/E-0206（纯消费引用）。零新 REA job。
- **实现范围**：`src/world_entry.rs`（新）+`src/lib.rs`（一行注册）+`tests/world_entry_e0231.rs`（新 5 测）。不改 render/menu_preview/FDF/runtime_host/game_session 本体；world_entities 实体快照不入 tick（静态审计红线沿守）。
- **接缝面**：①begin_world（装载→初始化，前置=对局相位+未退出）；②F3 三站显式事件输入+暂停/恢复站（初始化→走时门开；触发源未证=显式注入不自治）；③frame(ts)=drive_tick 别名桥单一源（GameTick 5ms 子步）；④feed_input=InputCommandBus 三队列；⑤ChainPhase 两域派生只读投影；⑥playability() 不可玩审计（world_events 单一源+MISSING_INPUTS 六缺口）。
- **要点**：世界态 Playing 永不映射 Phase::Live（两域分立，测试钉死）；初始化与开跑站先后序未证=接缝不强制先后（独立透出，测试照证）；CNetData ctor 速度 1/1 初值（事实I①）施加进链构造（WorldClock CRT 零初值偏离修正）；退出链后帧/begin_world 结构化拒绝（runtime_host 宿主级镜像先例）。
- **多窗撞面**：开工后邻窗进场改菜单键盘导航族（menu_preview/glue::evtrt+screenmgr/cases/ctrlrt_kbdnav/preview_runtime/tests）——零文件交叠；本刀提交带 pathspec 外科收口。lib.rs 归属核对=仅本刀一行 mod。
- **验证结果**：world_entry_e0231 **5/5**；定向回归 game_session_live 8/8+worldclock 13/13+worldstart 10/10+tick_runtime 11/11+world_entities_doo 8/8+evidence_index_format 5/5（全部带邻窗在途改动共存跑）；`cargo check -p war3` 零警+`--all-targets` 本刀文件零警；rustfmt 两叶 clean（lib.rs 不可整叶 fmt=mod 递归扫他窗文件，只核 diff 归属）。
- **未决项（沿留）**：时间戳源 FUN_6f14cd40（未决②）/开跑站触发源（新沿留）/世界模拟本体（未决①）=MISSING_INPUTS 在册；命令缓冲信用供给=宿主外域。

## 轮次 8（写码窗·刀6：对局前置快照，2026-11-15）

- **目标**：用户直派任务书——把已经存在的地图数据、对象数据和世界入口接成可审计的本地对局前置链；只闭合输入链与静态快照，不实现单位行为，不把实体快照误报为可操作单位，保持 world_entry Pending/Unsupported 审计状态。
- **证据 ID**：E-0212（装载链/w3e 宽高引擎口径）+E-0213（默认镜头表/复位）+E-0229（doo 放置面/对象数据七槽/两段门）+E-0231（world_entry 接缝/段12 镜头复位）——纯消费零新 REA job。
- **实现范围**：装载链 doo 段（DooOutcome 三态+DooRead 转换+GameSession::doo）+world_entities/entity_store 晋升 lib（前缀改写+EntityStore Clone+id 构造审计面公开）+world_prelude 新模块（地图/尺寸〔w3e 单一源〕/镜头初值/实体/输入链五面+behavior_audit）+world_entry assemble_prelude 接缝+lib.rs 三模块注册+world_entry_e0231 增 3 测+两实体套件改 lib 面+game_session_e0212 shape 补臂。
- **多窗撞面**：邻窗 tick_consumers 刀在途（tick_runtime/world_events/tick_consumers.rs+lib.rs 一行）——冻结树 war3rs-fz-prelude（HEAD 0f67eb9b+本刀文件，lib.rs 外科剔除邻窗行）单变量验证；主树不碰其文件；提交 pathspec 外科+lib.rs hunk 归属核对。
- **验证结果**：world_entry_e0231 **8/8**+world_entities_e0229 **6/6**+world_entities_doo_e0229 **8/8**+world_runtime_e0231 **9/9**+`cargo check -p war3` 绿；回归 game_session_e0212 8/8+objdata 5/5+mapload 11/11+objdata_e0229 14/14+objdb 4/4+slk 8/8+worldclock 13/worldstart 10/netsession 11/tick_runtime 11+guard 5/5+lib 196/196；--all-targets 本刀文件零警（余警 16=非本刀基线）；rustfmt 十叶 clean。
- **未决项（沿留）**：镜头初值三未决（档位运行值/'sloc' 起点位=units.doo 未证/SetCameraBounds 施加序）；doo 缺档引擎失败面；实体快照消费归世界模拟本体取证面（E-0231 未决①）后续窗。

## 轮次 8（写码窗·刀7：GameTick 消费链接通——三事件下游+命令队列环回+HUD 面，2026-11-15）

- **目标**：用户直派任务书——从 WorldEntry 门控继续推进 GameTick 消费链，只实现证据闭合的运行时行为；执行取证班三态表更新建议；E-0210 命令码载荷/失败门语义保持；E-0211 只消费已登记注册/分发链；不补单位移动/战斗/AI/完整 JASS 世界模拟；测试证明 Pending 不翻 Playing/可玩。
- **证据 ID**：E-0231（事实D/F/G/H+三态表建议+取证班移交）×E-0211（增补P M②/M⑤+摘要 e0211p-trigger2）×E-0210/E-0219/E-0213 面②（命令域/文法/暂停命令对语境）×E-0209/E-0177/E-0193（HUD 快照消费侧语境=game_hud 既有）。零新 REA job。
- **实现范围**：src/{tick_consumers,trigger_events}.rs 新+{world_events,tick_runtime,world_entry}.rs+script_runtime/{trigger_host,script_runtime}.rs+lib.rs 一行；tests/{tick_runtime_e0231 扩+6, entry_cmdqueue_e0231 新 4, trigger_events_e0211 新 5}；docs 四件联动。
- **要点**：三键 handler 注册站=显式动作（默认未注册零 journal 边=既有审计序不变）；IdleUi 全显式读数（CGameUI 在场/二跳/258/3c/38/[game+0x28] 六钩）；TimerDomainTap=计数-only（族对业务红线）；信用直供桥=链优先/链空回落宿主钩（装配兼容面）；观察者→暂停站链未证=fire 不自动驱动站（测试钉死）；trigger_events 无自主触发面（源侧 walker=未决①同体）。
- **多窗实录**：邻窗=对局前置快照面（world_prelude/entity_store/world_entities）——①本刀 world_entry.rs 编辑被其编辑器覆盖回退一次→原子重放脚本收复；②刀号撞车（其占刀6）→顺延刀7；③信用桥兼容形保其 FullHost 驱动路径（共存 8/8）；④共享文件（lib.rs/world_entry.rs/EVIDENCE.md）hunk 外科提交。
- **验证结果**：tick_runtime 17/17+entry_cmdqueue 4/4+trigger_events 5/5+worldclock 13/13+worldstart 10/10+netsession 11/11+world_runtime 9/9+jass_runtime 14/14+jass_trigger 5/5+world_entry 8/8（邻窗在途共存）；cargo check -p war3 零警；rustfmt 触及叶 clean。
- **未决项（沿留）**：观察者→暂停站链（CNetEvent 触发源）；定时器管理器域四族业务+TimerCreate 注册方（新子系统面候选）；IdleTick 二跳两体+FUN_6f36ffb0 体+累加器消费方；E-0211 P①..P④（TriggerEvaluate 产品面仍不实现）；U3 单机环回+批头键→发送者映射（e0219 u3）装配面沿守。

## 轮次 9（写码窗·刀8：正式运行时边界收口——链级持久源+消费者生命周期，2026-11-15；轮次编号勘误注：轮次 8 双占〔刀6/刀7〕，本段取 9）

- **目标**：用户直派任务书——把 E-0231 已闭合的 worldclock/worldstart/netsession/tick_runtime/tick_consumers 接入正式运行时边界，保持不可玩审计红线；四优先项=重复状态源审计/三面收口（outbox 信用桥+HUD 两域+三事件键注册注销生命周期）/三项证据缺口明确（observer→pause、定时器四族、JASS tick）/只接证据边（Playing≠Live、fire 不自动推导暂停恢复）。
- **证据 ID**：E-0231（事实C/D/F/G/H/I+刀5-7 消费注记）×E-0213 面②（FUN_6f30eb20/6f30e3c0 暂停旗标层）×E-0210（fire 尾/门面语境）×E-0211 M②（TimerEvent 键 0x80204/分发站=JASS tick 落点语境）。零新 REA job（邻窗取证班已投 e0231v-x 四 job=本刀三新缺口取证面，归其窗口）。
- **实现范围**：src/{world_entry,tick_runtime}.rs+tests/{world_entry_e0231 +2, tick_runtime_e0231 +1, entry_cmdqueue_e0231 调用面改写}+docs 三件（e0231 认领/消费注记、EVIDENCE 行、TRACKS 行）+本台账段。
- **要点**：①别名桥双副本定谳（world=持久源/ticks clock+record=帧内草稿），撤 `ticks_mut()`（草稿直写下帧被冲=写丢失面）；②链级面 register/unregister_tick_handlers〔FUN_6f3551a0 per-caller 极性未证=恒显式〕+flip_pause_flag/pause_flag〔apply_pause_flag 直供形=极性按持久源，草稿滞后不反极性〕+set_script_hook+clear_tick_journal；③MISSING_INPUTS 6→9；④runtime_host 免新增接缝裁定（GameHost 与链=双宿主形状并存，接入成双组合根/双会话不造）；红线沿守（Playing≠Live/fire 与派发不自动驱动站与旗标/playability 恒假）。
- **验证结果**：entry_cmdqueue 4/4+tick_runtime 18/18+trigger_events 5/5+world_entry 10/10（主树 no-default-features 档——game_hud.rs/replay.rs 他窗在途破 render 档编译不代修）+回归 worldclock/worldstart/netsession/world_runtime/jass_trigger/jass_runtime 全绿；全量=冻结 worktree war3rs-fz-k8（HEAD 4a666147+本刀五文件单变量）cargo test --workspace --no-fail-fast（结果回填 e0231 消费注记）；rustfmt 五叶 clean。
- **未决项（沿留）**：定时器四族业务/观察者→站链触发源/JASS per-tick walker——等邻窗 e0231v-x job 登记；暂停旗标 UI 侧写方路径（E-0213 面二 FUN_6f30e9a0 门内）仍显式注入。

## 轮次 10（写码窗·刀9：观察者→暂停/恢复站链解禁——v..ad 事实L+ae 精化，2026-11-15）

- **目标**：执行 v..ad 三态表更新建议「观察者→暂停站红线证据已闭合可解禁——解禁实施归写码窗」；刀7 沿留①红线按新证据翻案（fire 0x01/0x02 经泵→观察者对→分发体→站体）。
- **证据 ID**：E-0231 事实L（raw x/ad）+e0231ad raw 全伪码直读（站体 0xff 门+实参 local_170==0 两定谳）+**ae 轮 3ed63523 刀中精化**（读数语义：6f30df40=观察槽发起者字节 [slot+0x2dd]、6f30e060=速率档门 tier≤2、六调用站/槽3 中跳折叠注记）+事实M（信用复位清零复核=零码改确认）。零新 REA job。
- **实现范围**：src/cmd_observer.rs（新）+src/{world_entry,tick_runtime,world_events,lib}.rs+tests/entry_cmdqueue_e0231.rs+docs 四件。
- **要点**：分发体纯决策形状（本地 0xff 支不调站/远程支双门/外层门/小地图标记/站实参）；收集器挂泵真观察者对（FUN_6f30ada0 产品面）；帧尾站体路由（一帧内偏移注记）；CGameUI 缺席=站不调位形钉死；ScriptHook 勘正零行为。
- **验证结果**：entry_cmdqueue 4/4（解禁重写：fire 0x01→PAUSING→PAUSED→fire 0x02 回 PLAYING+缺席位形）+cmd_observer 5 单测+tick_runtime 18/18+world_entry 10/10+trigger_events 5/5+回归 11 套件全绿；全量=冻结树 war3rs-fz-k9（HEAD 3ed63523+本刀文件）〔结果回填 e0231 消费注记〕；rustfmt 触及叶 clean。
- **未决项（沿留）**：接口对 vt+0x10 翻译跳与类名（沿留 1 维持）；GameSpeed 0xa0003 字节臂（槽3 分发器已证不在）；Save 观察者臂 FUN_6f251820 未接（在档值 (1,0xff,1,0,0) 参照）；族2/3/4 业务身份。

## 轮次 11（写码窗·刀10：Save 观察者臂消费——FUN_6f251820，2026-11-15）

- **目标**：刀9 沿留点名的下刀候选——Save 观察者臂（0xa0006→存档暂停站+UI 回退+计时域发射）。
- **证据 ID**：E-0231 事实L+e0231ad raw 全伪码（发射实参 cmd+0x18/回退 0xff 不调站两定谳）+ae（可存档门公式/发射对）+**af..ai 9db04cf9 刀中二连**（观察者对身份=CNetObserver 内嵌双 CObserver 桶分发；0x80268=GameState 固定键）。零新 REA job。
- **实现范围**：src/{cmd_observer,world_entry,tick_runtime,world_events}.rs+tests/{entry_cmdqueue,tick_runtime}_e0231.rs+docs 四件。
- **要点**：Save 臂纯决策+帧尾执行（save_pause 站+timer_03e8 真写+四形状段）；push_command_record/set_command_sender 供给面（事实H 三路通用化）；收集器并 0x06；红线沿守（0x80303 消费方未建模=形状零行为）。
- **验证结果**：entry_cmdqueue 5/5+cmd_observer 7 单测+tick_runtime 18/18+world_entry 10/10+trigger 5/5+回归 9 套件+lib 212 全绿；全量=冻结树 war3rs-fz-k10〔结果回填 e0231 消费注记〕。
- **未决项（沿留）**：新沿留 1′=FUN_6f056340 桶分发体+注册全集（GameSpeed 0xa0003 臂在此闭）；0x80303 消费方；五形状锚体未逐译；站回退不细分注记。

## 轮次 12（写码窗·刀11：定时器管理器域形状模型——事实J 消费，2026-11-15）

- **目标**：消费 v..ad 事实J 全段（四族结构下钻第一批）——TimerDomainTap 计数面升级为 TimerDomain 形状模型（零业务）。
- **证据 ID**：E-0231 事实J（节点/族对象布局、弹出体四变体、fire 四变体、重臂/自由链）+事实K 执行边界（JASS 骑 GameTick）。零新 REA job。
- **实现范围**：src/{tick_consumers,tick_runtime,world_entry,world_events}.rs+tests/tick_runtime_e0231.rs+docs 四件。
- **要点**：族1 回调=分发站**调用形状**（trigger 评估不实现红线）；注册面未开=模型输入；读数钩默认=空转零 fire；使能门拦截不落 journal 边；TimerStart natives 面=下刀候选。
- **验证结果**：tick_runtime 21/21（新 2）+lib 212+entry 5+world_entry 10+trigger 5+回归 13 套件全绿；全量=冻结树 war3rs-fz-k11〔结果回填 e0231〕。
- **未决项（沿留）**：注册面（TimerCreate 带+TimerStart 双通道 natives——事实K+E-0211 Q=下刀候选）；族2/3/4 业务身份；+0x4c/+0x48 域归属体。

## 刀12（2026-11-15 写码窗·E-0231 Timer native 注册/读回面）

- **目标**：消费事实K 五体（CreateTimer/TimerStart/GetExpiredTimer/TimerGetElapsed/DestroyTimer）——刀11 沿留点名的注册面下刀候选（JASS native 表接线面）。
- **证据 ID**：E-0231 事实K（摘要 §2+raw v 在库）+E-0211 Q/native 表既有行。零新 REA job。
- **实现范围**：src/{tick_consumers,world_entry,world_events}.rs+tests/tick_runtime_e0231.rs+docs 四件。
- **要点**：TimerStart 四步决策（惰建门/回调登记/引擎排程/自订阅 0x80204=与 TriggerRegisterTimerEvent 同键传递对合）；注册产物=族1 DispatchStation 节点喂 TimerDomain（bit16 在队未证沿刀11 不落码）；GetExpiredTimer 双路（重注册类型 0 与 CreateTimer 类型 1 对偶/会话参槽 5 解析门）；Elapsed 计算体 FUN_6f2148d0 未逐=透传；native 表五行 VA 互锁锚测；VM 调用面红线沿守（trigger 评估/动作环不实现）。
- **验证结果**：tick_runtime 25/25（新 5）+lib 212+entry_cmdqueue 5+world_entry 10+trigger_events 5；全套唯一红=game_host_chain 在册已知（非本刀）。
- **未决项（沿留）**：FUN_6f2148d0/6f20d9a0/6f1f5650 三体未逐；分发站 ctx 槽5 压栈位形=读回供给面（输入承载）；族2/3/4 业务身份；+0x4c/+0x48 域归属体。
