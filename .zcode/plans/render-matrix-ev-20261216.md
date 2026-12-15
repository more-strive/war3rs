# RENDER-MATRIX-EV 任务记录（render·worldrender 台账轮 116·2026-12-16）

## 目标

消费 render 线沿留＝e0302.md 第 57 轮未决 1–3（tr-render 第 58 轮写码沿留旧面）；任务书顺延指令「1–3 已被消费则取 e0302 未决 12–14 或台账末节沿留下一未闭件」。纯取证零码、零 REA job（桥冷＝零桥 capstone 通道）、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates。

## 开工对账

- 调度基点 HEAD=269194a9；开工 fetch 后 HEAD 同点。前棒窗 RENDER-STUB3-EV（sess_525559f9）idle 已收班（06e8d626＋85e1c3fd 在库）＝零复活撞车。
- 查库先行定谳：第 57 轮未决 1–3 已被第 59 轮（事实⑭–㉓）/第 61 轮/第 62 轮增补整体消费（e0302.md「未决（第 62 轮现行；替换第 57 轮未决 1–4）」在档）＝按任务书顺延指令取 **e0302 未决 12–14 静态面**（未决 12 执行面按任务书排除条款不取）。
- REA 桥：`rea-job.mjs --status`＝驱动未运行（冷）＝零桥 capstone 通道；任务面本身零 job。
- 基准哈希双符实跑：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。

## 证据 ID 与资源/REA 依赖

- 在库命中即引（零重证）：e0302 第 59 轮事实⑯㉒㉓（c560 采样规则与写站）、第 62 轮事实㉗–㉚（上游实参序/相机宿主两路）、E-0279 增补⑥⑩（cdd0 事件域执行级＋回调安装族）、e0282 G/I 节（cdd0 世界对象域）、e0300 A1（FUN_6f770670 八步体）、E-0313 沿留（668e0 归型句）。
- 零桥在库伪码交叉参考（不以伪码立论）：e0302b/e0302d/e0276h/e0276i/e0295ak/e0295l/e0295n/e0295k/e0313f 等 raw 的 batch_decompile 项（normalized_result.items[].pseudocode）。

## 实现范围（最终形态＝对账核转＋增量）

- **主面消费裁定**：本窗独立完成未决 13（cdd0/c280/c2f0 三体级＋回调槽写方普查＋668e0 实参链）与未决 14 静态面（两精灵绘制体栈矩阵构造＋137170/f3b0/f7e0/f0a0 字节面）的零桥取证全流程；收班前现读台账末节发现 **R112（ANIMA-MATRIX-EV bf39126b）已消费未决 13 全部、R114（RENDER-TAIL2-EV 64506dd1）已执行级闭合未决 14**＝按「范围已被并行窗消费」先例转对账核转，本窗探针并存归档为独立验证件（probe_battle_tail_ev.py 先例）——三窗独立读数逐站对合全同（c280 32 条/cdd0 104 条/c2f0 43 条/137170 27 条同 extent 同站级；f3b0 恰 3 站/f7e0 恰 5 站/四体主副虚表 dword 逐值相同）。
- **竞速复盘（登记）**：R112 开工对账曾判本窗「任务书判死」（sess_ff434e05 unknown＋零落库）＝实况慢速长跑在途未死＝「判死须三证齐」配方再证。
- **五笔增量（R112/R114 未覆盖面）**：①带归属第三证＝相机带构造体 FUN_6f7850b0 全形（59 条；带 {+0x78 基,+0x7c 计数++}；写入字段全集 {+4,+0x70..0x7b,+0x7c,+0x98,+0xb4..0xbf,+0xc0} 与 cdd0 所读 {+0xac,+0xc4..+0xd8} 不相交）＋工厂 FUN_6f7855c0 同对象双带分开预分配（vt 0x6fa5d038·站 0x6f7857b3/0x6f78587e）＋实例拷贝体 FUN_6f784350 同构；②FUN_6f76f9b0 全形 55 条＝带渲染路只读相机（ea90 读轨 8/7→6f190160→6f7637e0→6f199dd0/6f19a2f0·零 CCamera 写站·caller=FUN_6f2d8110 两站）＝相机带运行期唯一采样写方 c560 的静态面收口补强；③回调安装 EDX 站级＝FUN_6f4d0ebf 站 0（xor）／FUN_6f33df0c 站 [ebp+0x1c]／FUN_6f0a3af3 站 [ebp+0x10]∈FUN_6f0a3a10 参数化安装体（[[ECX+0x178]] 解引用→FUN_6f186d30·E8 恰 17 上游站表）；④FUN_6f12f0a0＝[模型+0x64..0x93]←EDX 十二浮点 movdqu 形（站 0x6f12f0f3＋尾段两站）·E8 恰 10 站＋带渲染环 FUN_6f7637e0 条目双站钉（EDX=条目·步长 0x3c）；⑤精灵字段写方普查＝+0x88 位置 setter FUN_6f184910（9 条·E8 callers=0）＋区域 [0x6f181000,0x6f188000) mov 形 +0xc0/c4/c8 写站 0·SIMD 形恰 1 站＝setter 本体⇒uber +0xc0/+0x108 直接写方未穷尽登记（非负结论）＋cdd0 记录定位块 {+0xc4 起 0x18 字节·+0x14=+0xd8 哨兵}＝FUN_6f789eb0 ctx 对合（第 61 轮未决 10 记录侧旁证）。
- **号位**：R115 被 RENDER-TAIL-EV（被调面六体·R113 沿留①消费）班中先落＝按「先落库保号、后到让号」让号改取 **R116**；blob 基点＝e29f6e9d（落位前一刻现读 HEAD，显式 --base）。

## 未决项

- e0302 未决 12 执行面（真档 KCTR/KTTR 采样值、宿主矩阵非恒等端到端、原版同相位像素对拍）＝任务书不取，原样沿留归他机/运行期。
- 新沿留（台账 R116 节移交）：①FUN_6f0a3a10 17 上游站逐站回调实参值②uber +0xc0/+0x108 直接写方（寄存器间接/他带）③FUN_6f784350 双带实例拷贝体全形④c280 附件带记录布局全图 +0..+0xc3；R114 沿留①–⑥ 与 R115 沿留原样接转。

## 验证结果

- 探针 `evidence/parsers/probe_render_matrix_ev.py`：**218/218 PASS**（`--write` 后 `--check`＝SAME-HASH）。
- 摘要 `evidence/summaries/render-matrix-ev.txt`：135 行纯 LF；sha256 `45e8d7bf77335f65e44401cf0fc5b9cb5b3ae1cba7b3a1b6fc45d8b580e22d1f`；探针件 sha256 `8437d06e4c3ed29f2868a3e2378f4f300560028326bb708b39f19df464e7a7cb`。
- 自检红 16 笔全自身钉值/写法缺陷，逐笔真字节修正：disasm 尾界探测 `+1`→`+3`（55 8B EC 三字节匹配穿体）、f0a0 矩阵写站 movdqu 形误设 dword 形、edx_at 窗口错位改容器锚定、imm32_refs 漏 .rdata、extent 手拼五笔（137170=27 条/f0a0=54 条/f7637e0=55 条/c1820=163 条/c1823=202 条）、e668 手工计数 12 条、flag54 地址 0x6f77cea5、pos38/3c movss 助记符、f9b0 尾址 0x6f76fa63。另 Git Bash heredoc 反斜杠吞坑两度（补丁脚本改 Write 落文件执行）。
- 行尾守恒：三共享档 blob 纯 LF（e0302 675→688 行／台账 1957→1966 行／tr-render 14 行守恒·前沿行 1:1 前插＋115 降前序·轮序 116→57 严格降序）；探针/摘要/任务记录纯 LF 新件。
- cargo 门不适用（纯取证零 crates）；evidence_index_format 未跑＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；**全量未跑（多窗口令）**。

## 账目（提交物清单）

- docs/evidence/e0302.md（对账核转＋增量节·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）
- .zcode/plans/worldrender-parity-ledger.md（R116 节·BLOBFILE 同口径）
- docs/tracks/tr-render.md（前沿行第 116 轮置顶·第 115 轮降前序·BLOBFILE 同口径）
- evidence/parsers/probe_render_matrix_ev.py＋evidence/summaries/render-matrix-ev.txt（新件）
- .zcode/plans/render-matrix-ev-20261216.md（本记录·新件 LF）
- 工作件留 .local/render-matrix-ev/ 不入仓；crates/ 零触碰；他窗在途件零触碰零代修零卷入。
