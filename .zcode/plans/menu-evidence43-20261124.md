# 任务记录：菜单背景序列选择与时间推进取证窗（2026-11-24/25，台账第 43 轮）

## 目标
回答第 42 轮两悬置：原版主菜单背景何时选哪条序列（Stand/Stand Alternate/…）、动画钟如何推进（t mod 序列长？跨段键经过与否）；参考图相位来源静态边界。纯取证零码。

## 证据
- 新 E-ID：**E-0302**（docs/evidence/e0302.md；索引行已挂）。
- 依赖在库：E-0276②/E-0282 G·I·N/E-0299⑤/E-0235 ak·al..ap/E-0295 注记六㉓/E-0297 运行期注记三；在库 raw 复读 e0299c/e0276l..p/e0282f/i/e235f/i。
- 本窗产物：job×11（evidence/jobs/job-e0302{a..k}-*.json）→raw×11（evidence/raw/out-20261124*-e0302*-*.json，sha256 见 e0302.md 账本表）；探针×2+解析器×1（evidence/parsers/e0302-*）；摘要 evidence/summaries/e0302-seqclock.txt（断言 48/48，双跑同 sha256 b824f3b8…cdb882）。

## 关键结论（四问）
1. 装载不选序列：CAnim ctor +0x58=0 → Stand；写方全集={ctor/赋值拷贝/SetSequence FUN_6f77b8e0}。
2. 钟源=呈现环每帧全局毫SMS DAT_6fbdabe4（Draw bit0x20000 支）或显式时刻 0x6fbe3d70（bit0x40000 支，游戏侧写）；非媒体时长。推进=FUN_6f77a1e0（dt=(now−last)×1.0×rate）→FUN_6f77ba30：循环=真模回绕 FUN_6f77be00；非循环=钳尾停活。跨段键结构性不经过。
3. Stand Alternate：加权随机机制在（rarity+rand()）但入口 FUN_6f12fa10 静态零引用（xrefs 空+绝对 dword 零出现）=1.27 不可达；菜单永不切换（C 臂 234s 零切换与静态面一致）。
4. 参考图 Stand Alternate 形态≠菜单正常播放可产生；复摄核实归 D 通道。

## 落码契约（消费归写码窗）
装载态=0；每帧 t+=(now−last)×rate（rate=1.0，帧钟 ms）；循环序列帧内 mod (end−start)（真模负数安全）；非循环钳尾；首帧 dt=0；采样按区间相对时间（区间外键不采样）。详见 e0302.md「落码契约」节。

## 未决项
①菜单 sprite [+0x28] 旗标实际值（0x20000/0x40000 支）运行期未证（不影响结论）；②候选槽表构造方（CAnimData+8 0xc 条目）未逐（挑选器不可达故低优先）；③FUN_6f7712e0 CRT 身份按字节形判读；④0x8c 记录 SEQS→运行期转换站未逐体（字段位域已钉）。

## 验证
- 断言 48/48；REA 双跑 11/11；探针双跑同哈希；subject digest 全发钉同值。
- 零 crates/ 触碰；全量门未重跑（零码改）；evidence_index_format 提交前回归。
- 提交：window_stage 临时 index（EVIDENCE.md 以 HEAD+增量 blob 提交——工作树含他窗 E-0294 行在途）。

## 环境与合规
- 基点 7ceaefb0=origin/main；War3.exe/Game.dll 哈希逐位符；零 War3.exe 启动/attach/探针；共享 REA 驱动 pid 26348 未切目标未终止。

## 卷入事故补记（2026-11-25 00:3x，收班核对检出）

- `4b9cc076` 的 docs/TRACKS.md 混入字体线窗在途 TR-FONT 三行（E-0294 消费宣称：可写刀/待取证/前沿——其 crates/font 代码、EVIDENCE E-0294 行、e0294.md 增补当时均未提交，现仍在工作树在途）。成因=本窗按工作树路径提交 TRACKS.md 时该窗恰在编辑（本窗开工核对时 TRACKS 干净，轮中被编辑）。
- 处置=按 COLLABORATION「对方已收口完整成品→干净退场」：不回滚、不 amend、不 reset（已推送，且对方窗可能已基于该 HEAD 作业）；其三行所述工作在其工作树已完成，待其窗自行提交代码+EVIDENCE+e0294.md 后 main 恢复一致。留此补记+对方 git log 自见。
- 本窗自查范围：EVIDENCE.md 走 HEAD 增量 blob（parent→mine diff 仅计数 300→301+E-0302 行，零卷入）；其余 30 文件=本窗清单精确匹配。
