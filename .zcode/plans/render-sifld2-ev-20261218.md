# RENDER-SIFLD2-EV 任务记录（render worldrender 台账 R194·2026-12-18 纯取证零码续棒窗）

## 目标

消费 worldrender 台账 R192 节沿留移交②「工厂协作体六件 own-body」（E-0300·e0300.md 增补五十八节沿留②·本窗上刀站级已定性面转体级）：FUN_6f6de9d0／FUN_6f6dc320／FUN_6f6dcae0／FUN_6f6dc280／FUN_6f6c3710／FUN_6f6c0a80 六体 own-body 转录。调度续棒窗·原排 R193 被 RENDER-SLOTV3-EV（R191 沿留①·不同面）班中先落库 94ef6ff4 保号——本窗按台账现读让号改取 **R194**。

## 证据 ID 与资源依赖

- 本刀产出：**e0300.md 增补六十**（E-0300 域·工厂协作体六件 own-body＋0x104 条目记录完整布局图）＋探针 `evidence/parsers/probe_render_sifld2_ev.py`＋摘要 `evidence/summaries/render-sifld2-ev.txt`。
- 查库先行（引用即闭零重证）：e0302（「桶表管理五件套」域＝FUN_6f6d4f00 桶插入/FUN_6f6de9d0 链环同引擎族 join）·e0279:371（TSExplicitList 包装布局 {容量,计数,基,粒度}＋Storm!405 realloc thunk 0x6f12062e 既档）·e0039/e0134/e0221/e0279/e0283/e0302（Storm!507/509/590 解名家族既档序号同读）·storm590-hostsweep（caller AGREE 行语境）·R192 增补五十八（工厂语境＋六协作站站级定性）。空洞判定：六体 own-body 全库零在档。
- 源数据＝盘面 Game.dll 真字节（基准哈希 e04d1716…0c3a·S0 断言）。**零 REA job（零桥 capstone＋PE 直读）·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台·零 crates 触碰。**

## 实现范围（定谳面·增补六十 A–G）

1. **FUN_6f6de9d0** 容器哈希查重体：114B/50 三出口 ret 4＝Storm!590 哈希→桶索引→链环（[节点+0] 哈希∧Storm!509 串比对）→命中返节点/环尽返 0。
2. **FUN_6f6dc320** SoundDBFile 槽分配体：67B/32＝{容量,计数,基,粒度} 容器·扩容前奏→[基+计数*0x32]＝50B 文件名记录槽（零清零）。
3. **FUN_6f6dcae0** 容器哈希登记体：94B/38＝Storm!590→FUN_6f6d4f00 桶插入→旧值 Storm!403 释放（行 0xad7）→**Storm!507 串复制（thunk 0x6f120688·行 0xad8＝R192 未解 thunk 补钉）**→新值登记。
4. **FUN_6f6dc280** 条目记录槽分配体：149B/43＝同构扩容前奏→[基+计数*0x104]·基空返 0｜**七域内联清零**＝R192 站级「容量对齐 finalize」读法正名（新建条目对象）。
5. **FUN_6f6c3710** 摘要块搬运体：215B/61＝相对差基→0x32/0x64/0x19 三环＋[+0xb8]＋子数组 FUN_6f6e3480 重建（Storm!405 realloc）＋movdqu×3+movq 56B 尾块＝0x104 全形搬运。
6. **FUN_6f6c0a80** 局部对象七域清零 ctor：73B/9＝七域集与 dc280 内联清零**机器断言恒等**。
7. 语境闭环：工厂六协作站序复验（⑥→(①→②→③)*→④→⑤）＋**0x104 条目记录完整布局图** {+0/+4＋+8 名域 0x32＋+0x3a 目录域 0x64＋+0x9e 后缀域 0x19＋+0xb8＋+0xbc 子数组对象＋+0xcc..+0x104 56B 尾块}＋0x32 SoundDBFile 记录两级布局闭。
8. R192 站级读法精化三笔（历史节原文不回改）：dc280 正名／dcae0 尾段 Storm!507 补钉／c3710 全形搬运。观察沿留：[工厂局部+0xb8] 零写方＝来源未裁定。

## 未决项（沿留移交·第 195 轮起）

①FUN_6f6d4f00 own-body＋惰建/rehash/vt+4 节点分配形（e0302 桶表域窗）②FUN_6f6e3480 own-body（Storm!405 重建）③扩容对/粒度对 own-body ④{+0xb8 来源}/{+0xcc..+0xf8 尾块}写方（写方域窗）⑤三处同族姊妹体 ⑥⑦⑧R193/R192/R191/R190 余沿留承原样。

## 验证结果（实际输出）

- 探针 `python -I evidence/parsers/probe_render_sifld2_ev.py`：**TOTAL 16 PASS 16 FAIL 0**（S0＋S1 thunk 序号表＋D1a/b–D6a/b＋D6c 七域集恒等机器断言＋D7 工厂站序）＝SEQ 六段 273 条（50+32+38+43+61+9）capstone 机器解码零手抄。
- --write 双跑＋--check 复跑同哈希 sha256 `23248ca479e40ba80e3770a2bfed907572d1b0d47d1e975f8743825abf65bb2c`（摘要 21188B 纯 LF）。
- 自检红两笔全自身缺陷（caller 窗边界＋extract_zeros 尾 `]` 残留·机器读数为准修正）。
- 同域回归八支 --check 全 SAME：sifld 12902bfa…／d1tail ed030db7…／slotv3 dabad9f1…／txtnorm b06caade…／txtnorm2 40e1a8da…／txtnorm3 73543d5b…／dlghost 91edf4d8…／dtor f325376a…＝零污染。
- cargo 门不适用（纯取证零码）；**全量未跑〔多窗口令〕**。

## 对账与账目

- 基点 d4723596→班中 fetch 前移两笔：94ef6ff4（SLOTV3 落库 R193＝本窗让号）＋146d27e7（MENU-COCFIRE-EV 对账注记·零共享档交集＝形态⑰随带无害）。三共享档 blob 全部自 146d27e7 HEAD 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。
- 本刀落库件＝docs/evidence/e0300.md（增补六十·CRLF 尾追加）＋台账 R194 节＋docs/tracks/tr-render.md（第 194 轮前沿置顶·第 193 轮降前序）＋探针/摘要两新件＋本任务记录＝**R192 沿留②就此闭合·落库即收班不自任接续〔落库即补位制〕**。
- 调度检索锚：本刀按提交哈希（本提交）或台账 R194 节「R192 沿留②就此闭合」句核落库＝提交后收班。
