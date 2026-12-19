# MENU-CALLHOST-EV 任务记录（2026-12-19·menu 台账 R491）

## 目标

menu 台账 R490 节沿留移交②主面＋①余力闭合（来源 docs/evidence/e0246.md 批 z 节沿留移交行＝d47f927bb 落库）：

1. ②caller 三站宿主 own-body 体级取证——FUN_6f389210／FUN_6f389230／FUN_6f3ae120：extent 真界复钉（prologue 回扫＋线性包含＋真尾核验）＋体 sha256＋SEQ 全元组转录，零桥 capstone＋PE 直读规程；
2. ①（余力按需）0x6f3a84e0 census 新见 callee（vt+4 元素析构虚调类域）。

沿留③（R487① 30+4 体 census 新见 callee 族·查库后按需）＝不自取（任务书避雷清单④），承原样。

## 开工对账

- 调度基点 HEAD=30edceb20；开工 fetch TLS 瞬态一次（代理路重放通），HEAD==origin/main 零前移。
- 班中基点前移三笔：17a9713ef（RENDER-SDBHOST10-EV 续棒三 render R215）／feafeb1e4（render 勘正笔）／e56a0f4e0（BATTLE-CARRY14-EV battle R552）——`git diff --name-only` 逐笔核与本窗三共享档（e0246.md／menu-parity 台账／tr-glue.md）零交集。
- 台账末节现读 R490（零撞号）→ 取 **R491**；批字母顺延 z→aa；tr-glue 第一前沿行现文＝menu R490 行（动态锚 1:1 前插）。
- 盘面他窗在途件（?? probe_battle_carry13b 两件＝battle 前身窗留盘稿／?? probe_render_sdbhost15＝render 窗在途件）零触碰零卷入；班中均由各自接棒窗落库（R215／R552）。
- 任务书面零被消费：R490 沿留②（三宿主 own-body）在 HEAD 全历史增补节检索零在档。

## 证据 ID 与资源/REA 依赖

- 既有引用（引用即闭零重证）：E-0209（摘要 e0209-hud-static.txt 槽值行 slot57=6f3ae120＝CLogDialog 身份 join；注册表项 LogDialog→工厂 0x6f3488a0；FUN_6f30e910『单人/多人模式判定』；FUN_6f0909c0 按名建帧）／E-0246 批 z（0x6f3ae960／0x6f3a84e0 own-body·批 v GAMMA slot58 体·事实④ containment）／批 s（0x6f38d3c0『限时文本提交体』E8 4 站）／批 r（0x6f34f3a0 CGameUI 单例惰建 getter）／E-0083（CChatMode ctor 0x6f37f7c0 身份）／e0223＋e0287（CGameWar3 vt[4]/[5]=0x6f1caa20/0x6f1c58b0 存/载对·字符串数组三元组）／e0340（FUN_6f1ca740『世界重置清理体』·0x6fb7b51c='.?AVRCString@@'）／e0176（0x6f3ae8f0『向量拷贝』）／e0061·e0211（0x6f050a40 RCString 析构核）／e0053 ⑧（0x6f1205ce Storm!free thunk）／R486（CGameUI vt[3]=0x6f3519c0）。
- 查库先行：三体地址两形（0x／0f 简写）检索 docs/evidence 全文＋evidence/summaries 同权＋evidence/raw＝own-body 三体零在档（空洞成立）；0x6f359b60／0x6f359b90／0x6f051080 own-body 亦零在档。
- REA job：零投（全走零桥 capstone＋PE 直读＋COL→TD 名走查）。
- 目标二进制：Game.dll sha256 e04d1716…0c3a 动前实跑一致（testdata\WarcraftIIIFrozenThrone\）。

## 实现范围（纯取证零码）

- **面②**：三体 own-body 新钉＝FUN_6f389210 [0x6f389210,0x6f38922f) 0x1F/14（二域容器赋值算子·三通道全零＝死码候选）／FUN_6f389230 [0x6f389230,0x6f389257) 0x27/18（三域结构赋值算子·尾域拷贝站·三通道全零＝死码候选）／FUN_6f3ae120 [0x6f3ae120,0x6f3ae14b) 0x2B/18（CLogDialog vt[57]『文本拷出』虚方法·vt-only·与 slot58 方向相反的镜像对）；R490 containment 钉值复钉零漂移。
- **派发站与调用方链**：call [reg+0xe4] 恰 21 站／call [reg+0xe8] 恰 33 站普查；包装对 0x6f359b60／0x6f359b90 own-body 新钉（各 0x2C/18）；对象链定谳＝CGameUI vt[28] 0x6f352800 惰建 CChatMode→[+0x23c]，CChatMode ctor 0x6f37f7c0 按名取帧 'LogDialog'→[+0x10]＝CLogDialog；caller 两站＝CGameWar3 存档写 vt[4] 0x6f1caa20（slot57 拷出行数组→0x6f1b9270 序列化）／FUN_6f1ca740（slot58 推入→逐元素释放）。
- **模板孪生族**：210 形 66 员／230 形 35 员／120 形唯一。
- **面①（余力）**：0x6f3a84e0 vt+4 元素释放靶＝RCString vt[1] 0x6f051080 标量删除析构 own-body 新钉（0x2B/18·无缝入口）。
- 触及文件：docs/evidence/e0246.md（批 aa 节）／.zcode/plans/menu-parity-ledger.md（R491 节）／docs/tracks/tr-glue.md（前沿行）／evidence/parsers/probe_e246aa_callhost_ev.py／evidence/summaries/e246aa-callhost.txt／本任务记录。crates/ 零触碰。

## 未决项（沿留移交 R492 起·按需域窗）

①slot57/58 派发站普查余站宿主归属（+0xe4 余 20 站／+0xe8 余 32 站·同槽异类族）；②载入路回推通道（CGameWar3 vt[5] 0x6f1c58b0 读入 m3f0 后经 FUN_6f1ca740 唯一 caller 站 0x6f284ce2 宿主 own-body＝存档/会话域窗）；③文本结构尾域 +0xc 语义名（slot57 返回值·未定）；④210/230 形模板族 66/35 核 own-body 族；⑤承原样＝R490③（＝R487①）／R490④（＝R489①–⑤）／R490⑤（＝R486⑤⑥⑦）。称谓张力注记＝e0165『CGameState』／e0193『世界单例』（[0x6fbe4238]）与 e0287 CGameWar3 类域（归档不裁）。

## 验证结果

- probe_e246aa_callhost_ev.py：**82/82 PASS**；`--write` 双跑同 summary digest **d3730f07a06ceeb4b96aeef5d40c0425d7e0c38d434ae6c593b5b199ef5ee464**；`--check` 双跑 CHECK SAME；摘要 evidence/summaries/e246aa-callhost.txt 20341B 纯 LF·file sha256 e8b5a501bb51b8b61259ae73207700e17b3f145ab1256f5da1e4b6abfd9cb0f0；探针文件 sha256 0af00c8044d69bf5141a7efdbcd1ce29519a1687e513134460caa24b3cab88b3。
- SEQ 六段 14+18+18+18+18+18=104 条全元组对拍＋体 sha256 整流锚×6＋站集机读＋三通道普查＋孪生族 66/35 表＋派发站 21/33 表＋COL→TD 名走查×5＋对象链站。
- builder 机械产出零手抄（.local 工作件 gen_probe_aa.py／emit_probe_aa.py：站址、sha、普查期望值全机读注入）；自检红十余笔全在生成器/模板侧（手推期望值四处被机读否决〔前置垫数／条数／注册表三元组／census 值形〕·站选取两处首现误选改相对选取〔元素环 push 0／惰建带 push 0x14〕·元组形状／变量名／序言读长），零期望值缺陷——机器读数为准。
- cargo 门不适用（EVIDENCE.md／TRACKS.md 索引 token 零触碰）；**全量未跑（多窗口令）**。
- 红线自查：零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 OCR/图像、零 unicorn/执行台、零 REA job、零 crates 触碰、他窗在途件零触碰。
