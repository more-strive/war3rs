# RENDER-STORMTARG-EV 任务记录（render 台账 R299·取证窗续棒·2026-12-21）

- **目标**：R298 节沿留移交①兑现＝未登记新靶 19 枚 own-body 逐句展开（extent 首钉＋全 SEQ＋census 三通道＋出站 call 表＋Storm 导出表 ord 身份机读）＋余力②tag 全谱 18 值指向体登记级。沿留③④⑤不自取。
- **证据 ID**：e0291 取证注记九十九（本窗落档）；join 基＝R298 探针 PIN NEWT ast 提取＋R295 BODIES extent 既档＋e0310 0x1502b560 既档 extent＋e0033 既档序号表＝骨架引用即闭零重证。
- **资源/REA 依赖**：零新 REA job（零桥 capstone＋Storm.dll PE 直读）；Storm.dll sha256 f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb 动前实跑一致；Game.dll sha256 e04d1716…0c3a 一致；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台；零 crates。
- **实现范围**（全部落档不落码）：
  1. 主面①19 靶 extent 首钉＋全 SEQ 1446 条逐件 live==PIN（0x1502b560＝e0310 既档 extent [b560,b67f) 287B 零漂移 join 非首钉）＋克隆族恰 0 负证。
  2. 主面②Storm 导出表 ord 身份机读（Base=101/NumFuncs=814/Named=54/EAT 460）＝5 靶序号 {#467/#465/#423/#506/#399}＋14 靶内部函数＋e0033 既档表 406 条零错配零缺映射身份 join 闭。
  3. 主面③census 逐件（#465 E8=290/E9=5＝.text 最高入度面/0x1503eee8 E8=271/0x1503ebd4 E8=101/#506 E8=64/0x1503f200 E8=62）＋出站 92 站＝intra19 18 条（b4f0 off331 自递归）＋targ→host 3＝R298 CENCROSS 三站归容回收（c147→b090/c16e→b370/a68c→a350 双通道 hit）＋targ→six 6（b3b0→#461×3/b9f0→#403×2/c120→#401）＋二阶新靶 29 枚 38 站登记＝CENCROSS 残余 2 站承原样。
  4. 主面④门站谱 6 站（0x1502a510×3＋0x1502b3b0×3＝SMem 核体引门·门写站恰 0 纯检形）＋mnem census 逐件。
  5. 余力②tag 18 值指向体登记级＝全部 .rdata C 字符串指针·asciiz 18 串互异全 SMem 前缀（SMemAlloc…SMemHeapSize 18 串机读）＝R295 四值∪R298 全谱 15 值既档对合（串字面量机读·语义域词不猜·登记级不展开）。
- **取号**：班中基点前移两笔（7bc9c9546 BATTLE-VTDOM battle R640→f3ad6f5300 AUDIO-NODELST audio 轮 133＝注记九十八〔同机本地未推叠顶〕）＝注记九十八被 NODELST 先落保号＝改取注记九十九（R299/注记九十九零占用现读核）。
- **未决项**（沿留 R300 起）：①二阶新靶 29 枚 own-body（登记面完成→域窗另刀）②CENCROSS 残余 2 站（0x150085a5/0x15039b27＝0x15008/0x15039 域容器体）own-body③tag SMem* 串语义域词＝域词窗④门检密度谱承原样⑤运行期他机。域词全部 UNPROVEN 不猜。
- **验证结果**（定向·全量未跑〔多窗口令〕）：探针 evidence/parsers/probe_render_stormtarg_ev.py **1834/1834 SELF-CHECK ALL PASS**＝--write 双跑同哈希 sha256 6c4e920462fc5ce2b5860ebf8d968da26e5707e09d04b31aaf09e6b506f63024＋无参复跑 1834/1834 EXIT=0（摘要 evidence/summaries/render-stormtarg-ev.txt 11327B 纯 LF·探针 sha256 e4464ace5ec7f87a16015cf86b49a0d5f36bf03c3877a94e214536fa3f6c08fd 118206B）。生成期检查侧红三笔（SIXSPAN 键已带 # 致 ##461 双前缀／strip_none 剥 tag=None 键与 live 端不等／S6 累积列表循环内重置）全检查侧修正＝机器读数零改动。触及 docs/EVIDENCE.md 加跑 evidence_index_format 隔离树实测 6 passed 0 failed（git -c core.autocrlf=false archive 基点隔离树＋本窗 E-0291 blob overlay·独立 target；pristine 对照同绿）。
- **账目**：docs/evidence/e0291.md（取证注记九十九·BLOBFILE 自 HEAD blob（f3ad6f5300）纯 LF 尾追加·显式 --base·九十七/九十八节在基零触碰）＋.zcode/plans/worldrender-parity-ledger.md（第299轮节·同款·R298 节在基零触碰）＋docs/tracks/tr-render.md（前沿 R299 置顶·动态锚第一条前沿行〔R298 行〕1:1 前插·未触区字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行＝R298 遗留分隔符缺陷修复「（轮 118–120）| 2026-11-19」补空格（管道数不变·本窗 R298 行编辑世系自修）＋增补列迁档瘦身「A0HOST＋CALLER8＋CHDFIELD＋BCDD2＋NODEBND（126–132）」整段迁详情档（承载＝注记七十九/八十一/九十一/九十五/九十六节头在档机械核）＋尾加段「；STORMTARG（R299）」＝格 160→129≤160〔脚本实测回填〕·段全≤50·CR 守恒·恰一行差断言）＋evidence/parsers/probe_render_stormtarg_ev.py＋evidence/summaries/render-stormtarg-ev.txt 两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）＝crates 零触碰。
- **收尾复核**：提交后 git show --stat＋七件 worktree vs HEAD 哈希对拍＋git status 无本窗残留。
