# RENDER-STORMBODY-EV 任务记录（render 台账 R298·取证窗续棒·2026-12-21）

- **目标**：R295 节沿留移交②兑现＝21 宿主 own-body 逐句深面＝extent/SEQ 1760 条 R295 PIN join 复验零漂移之上九面深谱（mnem census／门站读写形／call 上下文分解／写站谱／分支拓扑／argconst／strict-run 全谱／intra 交叉核／新靶登记）＋勘正段（R295「零臂 call 0x1501d770」表述勘正）。沿留③④⑤不自取。
- **证据 ID**：e0291 取证注记九十七（本窗落档）；join 基＝注记九十三（R295 探针 PIN·ast 提取零手抄）＋注记九十（R293 GATES 承档）。
- **资源/REA 依赖**：零新 REA job（零桥 capstone＋Storm.dll PE 直读）；Storm.dll sha256 f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb 动前实跑一致；Game.dll sha256 e04d1716…0c3a 一致；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台；零 crates。
- **实现范围**（全部落档不落码）：
  1. 主面①门站谱 54+cookie 3（f7c 19＝cmp0×17＋写0 b920+25＋写1 c820+125·off0 头形族 {b370/c820}；388 25＝cmp0×22＋reg 形×3；368 9＝cmp0×1＋写1×5＋写0×3；f74 1＝c820+34 push）＝门写站形谱机读。
  2. 主面②call 上下文分解 151 站（since 臂/run/post/ord 全字段·ord join PIN.SIXHEADS 机械核）＝0x1501d770×31 站臂谱 14 形＝臂长 1–4＝零臂恰 0＝勘正段成立。
  3. 主面③#461 六参形全谱 33 站（strict-run 25＝canonical 13 tag 谱 13 值＋变体形＋短臂 8）＝尾参谱 7 形＝全 tag 谱 15 值∪R295 四值＝18 值＝#501 头直调 3 站。
  4. 主面④写站 257（abs 93/ebp 76/reg 88）＋分支 176（je 103/jne 57/jmp 14/jbe 1/jb 1）＋argconst 谱逐件＋mnem census 21 谱。
  5. 主面⑤strict-run 全谱 35 run＋intra 边 11==CENCROSS host:True 11 双通道闭环＋CENCROSS 19 站＋未登记新靶 19 枚登记（沿留③登记面完成·体不展开）。
- **取号**：班中基点前移四笔（ca06247c3 EHFUNINF render R296＝注记九十四→67f3fa6db AUDIO-BCDD2 audio 轮 131＝注记九十五→ec0e6ada6 RENDER-Q2TEARDOWN-W 对账核转 R297→7a0a5d1fc3 AUDIO-NODEBND audio 轮 132＝注记九十六）＝让号四改取 R298＋注记九十七（四处零占用现读核）。
- **未决项**（沿留 R299 起）：①新靶 19 枚 own-body（沿留③登记面完成→域窗另刀展开）②tag 全谱 18 值指向体 own-body（沿留⑤扩员）③门检密度谱域段深读（沿留④承原样）④dw 槽 slot 归属（域词窗）⑤运行期通道他机。域词全部 UNPROVEN 不猜。
- **验证结果**（定向·全量未跑〔多窗口令〕）：探针 evidence/parsers/probe_render_stormbody_ev.py **2411/2411 SELF-CHECK ALL PASS**＝--write 双跑同哈希 sha256 ef121fc0061af4617df0c1a00a02a7606f389e75704cbcbad4a43e928ab1dd1a＋无参复跑 2411/2411 EXIT=0（摘要 evidence/summaries/render-stormbody-ev.txt 31900B 纯 LF·探针 sha256 94b322707f2f1b7a83e3e134a187914fbe3f321717f2acad2ecc8317d54d5182 182647B）。生成期检查侧红三笔（PIN 嵌入 json.dumps true 非法字面量改 repr／census 解包二元组／sixruns 总数 33 手算误改 35 机械实测）全检查侧修正＝机器读数零改动。触及 docs/EVIDENCE.md 加跑 evidence_index_format 隔离树实测 **6 passed 0 failed**（git -c core.autocrlf=false archive 7a0a5d1fc3 隔离树＋本窗 E-0291 blob overlay·独立 target；pristine 对照树同 6 passed＝HEAD 原行健康·首跑红系本窗 blob 行尾双剥自伤〔[:-2] 丢尾管＋eol 误拼〕隔离树闸门拦截未落库·修复后重跑绿）。
- **账目**：docs/evidence/e0291.md（取证注记九十七·BLOBFILE 自 HEAD blob（7a0a5d1fc3）纯 LF 尾追加·显式 --base·九十四/九十五/九十六节在基零触碰）＋.zcode/plans/worldrender-parity-ledger.md（第298轮节·同款·R295/R296/R297 节在基零触碰）＋docs/tracks/tr-render.md（前沿 R298 置顶·动态锚第一条前沿行〔R296 行〕1:1 前插·未触区字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝四段合并瘦身「STORMDEEP（R293）；DOMWORD（R294）；STORMGATE（R295）；EHFUNINF（R296）」→「STORMDEEP＋DOMWORD＋STORMGATE＋EHFUNINF（R293–296）」（承载＝注记九十/九十二/九十三/九十四节头在档机械核）＋尾加段「；STORMBODY（R298）」＝格 153→155≤160〔脚本实测回填〕·段全≤50·CR 守恒）＋evidence/parsers/probe_render_stormbody_ev.py＋evidence/summaries/render-stormbody-ev.txt 两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）＝crates 零触碰。
- **收尾复核**：提交后 git show --stat＋七件 worktree vs HEAD 哈希对拍＋git status 无本窗残留。
