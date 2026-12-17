# RENDER-MTX10-EV 任务记录（render 线取证窗·worldrender 台账·纯取证零码）

> 本窗＝ZCode 派工体系窗（非 Codex）·模型 GLM-5.3-Flash·会话 sess_327e647a·2026-12-17。
> **终态＝对账核转收班**：任务面与余量面在班中已被接棒窗全额消费（R136–R138 已落库），
> 本窗独立产出与已落库文本逐项对合零矛盾＝纯互证，零共享档写入，让号不占号。

## 目标（任务书原面）

消费第 135 轮（RENDER-MTX9-EV）沿留移交第①件（＝任务书所引第 133 轮沿留③）＝**轨挂载族 24 体逐体体级转录**（全图既档＝`docs/evidence/e0302.md` 事实 66）＋caller 站复核；余量再评估同域沿留（任务书余量件「0x6f7863a0 全形」开工对账确认**已被 R135 事实 71 消费**＝不重证，余量改取 R135 沿留②③）。纯取证零码：零 crates、零 REA job（桥冷走零桥 capstone 通道）、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 开工对账（2026-12-17 凌晨）

- fetch 后 HEAD＝origin/main＝`ec5ef1d2`（DOTA-TICK-W·game_client 域·与本窗文件面零交集）；任务书基点 `b1b210ac`＝其父提交在库可见。
- 前身窗 sess_6c22f028（任务书名 RENDER-MTX8-EV·自名 MTX9）＝ReadSession(summary) 直核＝**idle 已收班**（updatedAt 2026-12-16T17:07:07Z）未复活撞车；其 R134＝`f905d3c0`、R135＝`b1b210ac` 均在库。
- 盘面 `git status --porcelain`：render 域零留盘未跟踪件（M/D 件全属避雷清单②③＝Codex 在途与归属不明件，零触碰）。
- 台账末节现读＝第 135 轮（MTX9）⇒ 本窗取号 **第 136 轮**（任务书快照写「R135 起」，按「末节现读顺延取号」取 R136）。
- REA 桥态自核＝驱动未运行／Ghidra 桥冷／队列 31 ⇒ 零桥 capstone 通道零 REA job。
- 基准哈希：Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`／War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（探针 S0 双 sha 门逐跑断言）。

## 证据 ID／资源依赖

- E-0302（`docs/evidence/e0302.md`）：事实 64–66（R133 绑定器族与轨挂载全图）／事实 67–69（R134 resolve 族域表与共享挂载）／事实 70–72（R135 BIND 下游与浮点族同形）；L122（帧范围构造体 0x6f78a090 直呼站 11 处既档·含 0x6f786012）／L472（整数族 FUN_6f780a70 既档）。
- 在库 raw：`evidence/raw/out-20261210153630-e0323-cam-ev2-b6-yphl.json`（E-0323 cam-ev2·0x6f78a090 procedure_callers 11 函数＝本刀零桥普查的 Ghidra 通道互证）。
- 零新 E-ID 零新 raw 零 REA job；语料只读盘面 `testdata/WarcraftIIIFrozenThrone/Game.dll` 字节。

## 查库先行（命中即引零重证）

24 体地址全库扫描（docs／evidence／crates 共 9973 件·python os.walk 防参数超长假绿）：docs 侧仅 e0302.md L941（事实 66 全图行）与零星 join 行；evidence/raw 仅 EVTS 体 0x6f785fa0 作为 0x6f78a090 caller 表成员出现；探针侧 mtx7（call 目标身份钉）／mtx8（0x6f785ea0＝RIBB resolver 后下一函数序言钉）／mtx9（0x6f7860b0 邻接包装已钉）；crates/ 零命中 ⇒ **24 体无 own-body 转录＝体级空洞确认**（与 MTX12 查库结论「除 0x6f7860b0 外 23 体空洞」对合一致）。

## 班中独立取证（被判死期间完成·零落库）

零桥 capstone 侦察（recon1–4·工作件留 `.local/render-mtx10-ev/`）独立定谳（后经对账与 MTX12 已落库文本逐项对合）：

1. **24 体四形**＝21 标准薄壳（10 条/27B·ret 0xc·全模板签名 `55 8b ec ff 75 10 8b 45 08 05 <imm32> 50 ff 75 0c e8 <rel32> 5d c2 0c 00`·.text 恰 21 命中＝族封闭）＝`0x壳(ecx/edx 穿透·栈 {结果,轨,强制模式})→轨构造体(轨,&结果+目的场,强制模式)`；LITE 对挂 0x6f785ee0＝两条浮点族 #2 合写（&rec+0xa8→结果+0xe0／&rec+0xc4→结果+0xfc）；EVTS 0x6f785fa0＝整数族型 B 成员（(结果,轨) 形·[结果+0xd8]=gseq·reserve 0x6f78a060 粒度4＋键数·键步4·apply 0x6f789700·无 cmov）；RIBB 异形 0x6f786320＝2 参壳→整数族型 A #2 0x6f780af0。
2. **caller 站复核 24 站**＝E8 各恰 1·E9/imm32 零；**勘误候选①**＝前置门实为 `cmp [rec+场+4],0`＝[轨+4] 键数≠0（22 站全同·与构造体内部不建门同字段＝双重键数门），非 R133 事实 66「[record+场]!=0」；**勘误候选②**＝LITE 对挂门 [rec+0xac]∨[rec+0xc8] 或关系（jne/je 对偶）；EVTS 站无键数前置门（仅 +0x1c 绑定目标门·24 站唯一）。
3. **槽距八域闭合**＝`stride＝0xc4＋(尾挂1＋轨槽数)×0x1c＋尾域`（首槽 0xc4＝尾挂标量轨记录〔R135 事实 71〕·格 {0xe0+k×0x1c}）：HELP 0xc4／BONE·SEG5460 0xc8／ATCH 0xe4（+0xe0 父骨落首轨槽）／EVTS 0xdc／LITE·PREM 0x188／PRE2 0x1a8（尾 dword +0x1a4←[rec+0x200]）／RIBB 0x16c。
4. **整数族三成员两型**＝型 A 0x6f780a70/0x6f780af0（(轨,目的记录) 形·128B 内仅 4 字节异全落 3 个 call rel32＝归一化同构·[目的+0x18]=0 恒＝无插值场·t0=(gseq≠−1?首键:0)＝L472 字节闭合·尾调 0x6f78a090 同位 +0x72）；签名封闭型 A 头恰 2／型 B 头恰 1＝整数族全谱三成员；零初始化 16B 小体 32 份自 0x6f780b70。
5. **洞内第 25 壳** 0x6f786020（7 条/18B·ret 8·2 参直穿→整数族 #1）＝事实 66 全图外新发现·caller 0x6f7767f9∈FUN_6f776790（e0303 域）；农场区 [0x6f785e94,0x6f786340) 非 cc 闭集＝24 体∪第 25 壳∪R134 ID 登记体∪R135 父子挂接体＝26 段 cc 垫 148B。
6. 探针 `evidence/parsers/probe_render_mtx10_ev.py` **397/397 PASS**（S0 双 sha 门＋S1–S24 24 体全转录＋S25–S37 十三段机械核）`--write` 双跑＋`--check` 复跑同哈希 sha256 `e7ba454ab8c0b80f3d5727e2cfb66335a276018b8ae3025a485447b1e988ab8c`（--check 口径 398/398 含 summary_hash 检）；钉值由生成器 `.local/render-mtx10-ev/gen_probe.py` 自字节派生不手抄；自检红两轮 8 笔全自身检查期望缺陷（PIN={} 漏定义／pair rel32 偏移手误／intA2 ret 行址误写／EVTS resolver imul 偏移〔61B 形实 +0xa〕／S25 期望集含 #2／布局公式漏尾挂首槽／ATCH +0xe0 byte 写恰 2 误写 1／intA2 尾后零初始化农场停止条件缺）逐笔真字节修正。

## 班中变局与判死接棒链（对账实录）

- 本窗侦察与探针全绿后、构造共享档 blob 提交前，`build_blobs.py` 断言红＝**HEAD 已前移 `39c1861d`**（本机 main 被同目录并行窗操作快进）＝现读台账与 e0302 发现**接棒链已落库**：
  - 本窗 sess_327e647a 被调度判死（MTX12 承接行记「sess_327e647a（RENDER-MTX10-EV）status=unknown·零落库」）；
  - 调度派 RENDER-MTX11-EV（sess_ec22cf4f）＝卡在一条待批准执行上（needs_attention·任务面零落库）；
  - **RENDER-MTX12-EV 接棒落 R136（事实 73–76）＝与本窗任务面完全同面**（轨挂载族 24 体体级全转录＋caller 站复核＋洞内壳与整数族双副本＋结果槽步长闭合）；承接行明言两死窗留盘件「只读参考不接手·本刀钉值全部自字节重派生」；
  - RENDER-MTX12b-EV 同窗自任接续落 R137＝消费 R135 沿留②③（本窗余量面：数组助手 reserve 变体＋整数族键数组体带·步长源闭合）；
  - RENDER-MTX13-EV 落 R138＝消费 R131 沿留②⑧（0x6f775c90/0x6f776660）。
- ⇒ **本窗任务面＋余量面全部已被消费**（台账现役 R138）＝按 AGENTS.md「已被他窗消费就转对账核转窗」与项目记忆 [[war3rs-briefing-stale-scope-consumed-check]]（停轮窗被调度判死派接棒窗在同一工作目录吸收其在途稿属「已消费」形态）＝**转对账核转收班**。

## 对账互证结论（本窗独立钉值 vs 已落库 R136 文本）

逐项对合（读 `git show HEAD:docs/evidence/e0302.md` MTX12 增补节＋台账 R136/R137/R138 节）：

| 对合项 | 本窗独立定谳 | MTX12 R136 已落库 | 裁定 |
|---|---|---|---|
| 24 体四形与域表（dst←rec 场→成员） | 事实 73 荒稿 | 事实 73 | **全同**（逐行对合含 F3/F4/F5 成员谱） |
| 21 壳模板签名恰 21＝族封闭 | ✓ | ✓ | 全同 |
| caller 24 站 E8 恰 1/E9/imm32 零 | ✓ | ✓ | 全同 |
| 勘误候选①门＝[rec+场+4] 键数 | ✓ | 勘误候选① | 全同（措辞一致） |
| 勘误候选②对挂门或关系 | ✓ | 勘误候选② | 全同 |
| EVTS 站无键数前置门（仅 +0x1c 门） | ✓ | ✓（24 站唯一） | 全同 |
| 槽距八域闭合公式 | 0xc4+(尾挂1+槽数)×0x1c+尾域 | align4(0xc4+0x1c×(尾挂+槽数)+附加字节) | **数值全同·承载异**（byte 尾域显式 +4 vs align4(+1B)·八域 stride 值逐一相等） |
| 洞内第 25 壳 0x6f786020→整数族 #1·caller 6f7767f9∈FUN_6f776790 | ✓ | ✓＋e0303 L438/L446/L448 既档 join（层遍历「翻页追加→构造」·比我多语义层） | 一致·它更全 |
| 整数族双副本 4 字节异＝3 call rel32 | ✓ | ✓（基址差 0x80·头签名恰 2） | 全同 |
| 零初始化 16B 小体 32 份 | ✓ | ✓ | 全同 |
| 0x6f78a090 尾调 11 站 | ✓（e0323 raw 双通道互证） | ✓（事实⑥ 零漂移） | 全同 |

**裁定＝零矛盾·本窗无 MTX12 缺席的事实性发现**（仅探针实现独立＝397 vs 594 断言的工具冗余）＝纯互证；R136 沿留移交与 R137/R138 消费链亦与本窗余量评估一致。**登记面零增量**＝不动 e0302/台账/tr-render（不占 R136 号·不落重复事实）。

## 实现范围

纯对账核转：零行为代码·零共享档写入·零 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读。本窗留盘工作件 `.local/render-mtx10-ev/`（recon1–4／lookup／gen_probe.py／probe_template.py／增量草稿 supp_*.txt 与 frontier_r136.txt·**草稿未落库作废**）按死窗留盘件惯例保留；盘面可再生中间件 `evidence/parsers/probe_render_mtx10_ev.py` 与 `evidence/summaries/render-mtx10-ev.txt`（未跟踪·可由 gen_probe.py 一键再生同哈希）按「收尾清理可再生成中间文件」删除，避免与已入库的 mtx12 探针形成同面双工具歧义。

## 验证结果（实际输出）

- 探针（班中·已被核转裁定为互证工具不落库）：`python -I evidence/parsers/probe_render_mtx10_ev.py --write` 两跑均 `PASS 397/397`＋`summary written sha256 e7ba454ab8c0b80f3d5727e2cfb66335a276018b8ae3025a485447b1e988ab8c`；`--check`＝`PASS 398/398`。摘要哈希双跑同值＝确定性成立。
- 探针 S0 门＝Game.dll `e04d1716…0c3a`／War3.exe `487622df…5e0f2` 双 sha 断言逐跑绿。
- 对账核转＝读库比对（`git show HEAD:` 三档现读）＝上表逐项人工对合；零 cargo 面（纯取证零码）；**全量未跑（多窗口令）**。
- 提交面＝仅本任务记录单文件（window_stage commit·显式文件清单）。

## 未决项

- 本窗无新增未决。轨挂载族面的后续沿留以 R136 节移交清单为准（被调体带体级／24 体各轨业务名域窗件／整数族逐体钉值按需等·均已由 MTX12/12b/13 接棒链接管推进）。
- 环境注记（供调度参考）：本窗在侦察+探针全绿后被判死，同目录留盘稿（含已建任务记录初版）被接棒窗声明「只读参考」——接棒链处置正确；调度侧对长跑取证窗的判死时点与留盘件归属声明机制运转正常，无需改动。

## 收尾清单

- [x] 开工对账（fetch/前身窗现态/取号/桥态/哈希）
- [x] 查库先行（24 体全库扫描＝空洞确认）
- [x] 零桥侦察 recon1–4（四形全图＋第 25 壳＋两勘误候选＋槽距八域）
- [x] 探针 397/397 双跑同哈希＋--check
- [x] 对账互证（vs R136/R137/R138 已落库文本·零矛盾零缺口）
- [x] 让号处置（R136 号归 MTX12·本窗零共享档写入）
- [x] 可再生中间件清理（探针/摘要两未跟踪件删除·再生命令在档）
- [x] 任务记录提交＋项目记忆＋INDEX 指针行
