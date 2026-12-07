# battle-fxenv-ev5-20261207（FXENV-EV5 纯取证窗：E-0313 帧宿主沿留清账）

## 目标

对局线 FXENV-EV5：昼夜光照/帧宿主沿留清账——E-0313/E-0231 两档在册沿留一次铺满定谳，交付落码契约给后续纯消费写码窗。六面：①U-FH-2（帧宿主 FUN_6f368480 与泵主循环一帧内相对序）②U-FH-3（走时门关/暂停态帧宿主照跑）③U-13（模型槽 0/1 读侧触发体＝R131 登记的 1 job 级空洞）④U-14（FUN_6f133540 体）⑤U-15（帧头段精灵显式时钟域＋FUN_6f361d00 域语义＋脚本侧 +0x39c getter 族）⑥EV4 byte-pin 复核定谳（R136 登记 vt+8 半边过度概括候选）。

## 红线遵守

零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零 REA job（桥冷＝驱动未运行/Ghidra 桥冷，按纪律先报用户后全程零桥 capstone 通道，未预热）、不写行为代码、不跑阻塞型可执行程序。

## 证据 ID 与资源/REA 依赖（查库复用，零重复取证）

- E-0313 全节（E1–E6/E7–E13/增补 FXENV-EV2·EV3·EV4/SPLAT-EV/消费注记一–六）；本班增补（FXENV-EV5）为新节。
- E-0231：事实B/C/D（时钟泵调度链/FUN_6f30ff00 体级语义）、**事实E（引擎帧环帧内序——本班字节坐实）**、事实G（Idle/AsyncIdle 累加面）；**增补（TIMER-ELAPSED-EV，R144）**＝[0x6fbb82bc] 族管理器单例五字段（+0x40 当前时刻/+0x44 分层档/+0x48 每步刷新值源/+0x4c 暂停位/+0x50 序号计数）——本班 §9 DAT_6fbb82bc 引用按此对齐。
- E-0219 raw `out-20261112152312-e2219h-fill2-xzwk.json`：FUN_6f30ff00 5637B 全文伪码在库复读（IdleTick/AsyncIdleTick 发射块门控定谳源）。
- EV4 raw 五件（out-2026120706*/e0313f-lightdom*.json）：FUN_6f368480/6f361d00/6f368d60 全文伪码＋十体伪码＋callers 表（6f18e700/6f3431c0/6f18ea90/6f184f00）在库复读。
- E-0332 S5（显式时间槽 [0x6fbe3d70] 三写站/帧钟分立）、E-0336 事实①（vt+8 槽2 读法）、E-0164（EvtTimer 主泵三层/FUN_6f0603b0）、E-0176/E-0206（主环 FUN_6f05f710/AUEvtContext 族）、E-0254（FUN_6f346980 相机带）、E-0174（消息泵空闲链）。

## 本班产物（取证件）

- 探针 `evidence/parsers/probe_e0313e_fxenv_ev5_static.py`（sha256 `442a7312f44bcba0be793250b0443b5cdb9665b69e16b55f51db469e18eb4f17`，11 节）。
- 摘要 `evidence/summaries/e0313e-fxenv-ev5-static.txt`（**230/230**，双跑同哈希 `a5f109afe80786d20b6d8014d2c8a57279e284a590c341e68dec98ebf4aee8a8`）。

## 六面定谳摘要（全文见 e0313.md 增补（FXENV-EV5））

1. **⑥ 十体 byte-pin 定谳**：vt+4 五体＝预置→ctx→cbfn→vt+0xc 提交→清门（三段契约成立）；**vt+8 四体（0x6f187610/650/6e0/720）＝预置→ctx→cbfn→清门→无提交**——R136 勘误候选半对半错：「无提交」成立、「无 tmp 预置」证伪（`mov eax/movss [esi+0x1c]`→[ebp-4] 在册；REA lightdom5 伪码优化掉了未消费预置）；E-0336 事实①字节全证。槽 0 特型：vt+4 5b0 空回调臂＝addss 快照[0]+旗参→提交→不清门；vt+8 770＝cbfn（写 tmp 后弃置）→addss→清门→提交（累加形例外）。
2. **⑤ U-15 闭**：动画帧钟全局 0x6fb6a7a0（FUN_6f77a3a0/6f77a430 读写体）＝帧宿主帧头/帧尾「保存旧值→置二值开关→恢复旧值」对（守卫对象 [ebp-0x80]）；**FUN_6f30e320＝二值流逝开关**（PLAYING∧(本机槽==0∨未暂停)→1.0 否则 0.0）；游戏毫秒 FUN_6f30d610＝[env+0x1c70]（六指令全体）→显式时间槽 [0x6fbe3d70] 每帧一写（E-0332 未决4 静态半闭：暂停态精灵动画冻结）；FUN_6f361d00＝地面界框（缓存键末点、出参 {min_y−200,min_x−200,max_x+200,max_y+200}、唯一调用方 0x6f368633）；四轮段＝trunc(钳位习语(bounds−[[0x6fbb82bc]+0x70/0x6c 交替]))→[+0x1e4..0x1f0]（钳位习语位型分支转录核 8 样本过）；脚本侧 +0x39c getter 族勘误候选（FUN_6f34fe30＝他类数组查找体）。
3. **④ U-14 闭**：FUN_6f133540（0x40 B）＝[obj+0x94]bit4 门→界 [+0x10c]→映射 [+0x110][i]（−1 哨兵）→宿主表 [+0x104][映射]→尾跳 FUN_6f04f200（11 站字节钉）。
4. **③ U-13 推进**：FUN_6f18ea90 直调恰 22、FUN_6f18e700 直调恰 1（双通道一致）、FUN_6f18ec20 包装恰 33（清单全档）；FUN_6f368d60＝帧宿主站④模型槽 1 位置广播（ecx=[CGameUI+0x2f8] 门、edx=1 字节钉）非装载链；线性扫 per-site edx 表两轮互斥不采信——kind 0/1 权威表与装载完成链体级判读＝待桥 job 沿留（空洞收窄为清单已知）。
5. **② U-FH-3 部分定谳**：泵源侧＝开跑门 [env+0x278]<4 提前 return（零 Idle/AsyncIdle→[+0x238]/[+0x23c] 恒 0＝产品口径源侧证实）；**IdleTick 载荷＝本派发内 GameTick 子步累计（仅状态 4/5，暂停态不发）**（事实D 未分精度点新钉）；AsyncIdleTick 载荷＝墙钟 delta（4/5/6 态都发）；帧宿主侧＝主支门 FUN_6f0a2300 [this+0x108]==0→ret 0，门关帧帧头/帧尾段照跑（跳过支共走帧尾）、主支跳过帧 [+0x238] 不清零。
6. **① U-FH-2 部分定谳＋登记**：CGameUI vt 表首＝0x6f98dcd0（槽 11＝+0x2c＝FUN_6f368480；**EV2 B「vt=0x6f98dcfc」＝槽地址勘误候选**）；帧宿主 E8 调用方＝0＋全镜像 dword 引用恰 1（vt 槽）＋vt 值 imm32 引用＝0（双通道）＝只可虚表派发；主环带序字节坐实（事实E）；时钟链＝FUN_6f30e540 三站安装（id 5→0x6f30c8c0(1.0f)/0x18→0x6f30b8c0(1.0f)/0x19→0x6f306fd0(0)）＋FUN_6f30d640 注销孪生＋FUN_6f057a90 布防原语（锁桶 id&7）＋调度泵 FUN_6f05d5d0（唯一 E8 调用方 0x6f05e0de）；**事实E「世界时钟泵不在引擎环带体内」勘误候选**＝时钟 thunk 经 AUEvtContext 调度登记（同族锁桶），泵带归属待 0x6f05e0de 容器定谳；帧宿主派发容器未收敛＝**待桥 job**（procedure_references/xrefs FUN_6f368480＋容器反编译；同批带 FUN_6f05d5d0 容器与 U-13 权威 edx 表）。

## 未决项（移交）

1. U-FH-2 派发容器（vt 槽 11 唯一可达路径已证，容器归属待桥 job）。
2. 时钟泵带归属（FUN_6f05d5d0→0x6f05e0de 容器带，同 job 批）。
3. U-13 kind 0/1 权威 edx 表＋装载完成链体级判读（同 job 批）。
4. FUN_6f0a2300 主支门 [+0x108] 写方未逐。
5. DAT_6fbb82bc→+0x6c/+0x70 域写方未逐（族管理器身份已由 R144 增补（TIMER-ELAPSED-EV）定谳，+0x6c/+0x70 两字段未在其五字段清单内）。
6. CGameUI 直挂 +0x39c getter 未定位（FUN_6f34fe30＝他类数组查找体勘误候选；FUN_6f34d020/6f3553e0 体未逐）。
7. 钳位习语引擎行为向量＝待 uc 台（转录核已过）；帧宿主 vt 槽 11 调用实参（p1/p2/p3）语义随派发容器待桥。

## 实现范围

纯取证窗：零行为代码；新增探针＋摘要两件；账目四件（e0313.md 增补节直列追加＋EVIDENCE/TRACKS/台账 BLOBFILE）。并行窗在途面（INPUT-W3 game_input/**、E0211-EV3 计划档）零触碰。

## 验证结果

- 探针自检 230/230 PASS（`python -I evidence/parsers/probe_e0313e_fxenv_ev5_static.py`，EXIT=0）；`--write` 双跑同哈希（a5f109af…，第二跑复验一致）。
- 二进制核对：War3.exe `487622df…`／Game.dll `e04d1716…` 开工 certutil 基准一致（sha256sum 实跑）。
- evidence_index_format：提交前以 blob 置入工作树实跑（见下）；全量未跑（多窗口令 2026-12-05）。
- 桥状态登记：开工判活＝驱动未运行/Ghidra 桥冷/队列 1（按纪律报用户未预热；全程零桥完成六面中五面定谳＋一面收窄）。

## 账目

- `docs/evidence/e0313.md` 增补（FXENV-EV5）节（工作树直列追加，纯 LF）。
- `docs/EVIDENCE.md` E-0313 行增补 token（BLOBFILE 自 HEAD=977436f3 字节构造）。
- `docs/TRACKS.md` TR-BATTLE 概要行 R147 段（BLOBFILE 同法）。
- `.zcode/plans/battle-parity-ledger.md` R147 节（BLOBFILE 同法，台账纯 LF）。
- 本任务记录（工作树直列）。
