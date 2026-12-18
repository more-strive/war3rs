# RENDER-SIFLD-EV 任务记录（render worldrender 台账 R192·2026-12-18 纯取证零码窗）

## 目标

消费 worldrender 台账 R190 节沿留移交②「SoundInfo 字段域三 callee own-body」（E-0300·R186 沿留②转来·R188 沿留①承转）：FUN_6f6e7db0／FUN_6f6e7d60／FUN_6f6c5b90 own-body（SoundInfo 条目字段域读方三体）零桥取证闭合。调度派工窗·原排 R191 被 RENDER-D1TAIL-EV（姊妹面沿留①）班中先落库 016c2f79 保号——本窗按台账现读让号改取 **R192**。

## 证据 ID 与资源依赖

- 本刀产出：**e0300.md 增补五十八**（E-0300 域·SoundInfo 条目字段域三 callee own-body）＋探针 `evidence/parsers/probe_render_sifld_ev.py`＋摘要 `evidence/summaries/render-sifld-ev.txt`。
- 查库先行（引用即闭零重证）：e0229（FUN_6f17bdf0 get-or-create HDBFIELD／FUN_6f17bc50 行柄收尾／FUN_6f17bff0 单元格 getter tag 三型）·e0340（6f17bdf0 HDBFIELD 域节点构造·域名池三域钉）·e0293（FUN_6f17bf30 float 读核）·EV20 summaries（FUN_6f17be80 query 形·entry+len/0x10 EDX/prologue）·R186 增补五十二 D1b（体 B 语境＋三既钉站 {0x6f6d7753/0x6f6d7779/0x6f6d77ab}＋14 串机器读表＋五键 HDBFIELD）·R191 增补五十七（D1TAIL 五体·定谳②③ be80 门/bdf0 建/bf30 float 读与本刀读法互证）·e0035/增补四十五 C3（Storm!503 序号既档同读）。
- 空洞判定：三体 own-body 全库零在档（R184→R190 沿留承转五轮无一节转录·git grep 三地址仅沿留措辞命中）＝空洞成立投本刀。
- 源数据＝盘面 Game.dll 真字节（基准哈希 e04d1716603c075e…b09d0c3a·S0 断言）。**零 REA job（零桥 capstone＋PE 直读）·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台·零 crates 触碰。**

## 实现范围（定谳面·增补五十八 A–E）

1. **FUN_6f6e7d60** float 域读原语 own-body：[0x6f6e7d60,0x6f6e7daa) 74B/32 双出口 ret 8＝FUN_6f17be80(条目,名) 按名查询零→fld 缺省直返｜FUN_6f17bdf0 get-or-create→FUN_6f17bf30(ecx=行值柄, edx=域柄) float 读→FUN_6f17bc50 收尾→返回读值＝**读不到/不可建→调用方缺省值直返**。
2. **FUN_6f6e7db0** 串域读原语 own-body：[0x6f6e7db0,0x6f6e7dfc) 76B/36 与①同构三段形（FUN_6f17bff0 单元格读核·e0229 tag 三型）＝version 缺省 push 0 机械坐实。
3. **FUN_6f6c5b90** SoundInfo 条目工厂 own-body：[0x6f6c5b90,0x6f6c5d84) 500B/145 SEH 单出口 ret 0x10＝三串校验 FUN_6f6e8210（23B/11 全形＝非空且首字符≠'_' SLK 占位过滤）→目录拼装（Storm!501/506/503 追'\'·0x64 界终止·arg3 二级 0x19）→切词环 Storm!504（序号新钉·定界 ' ,\r\t\n' 0x6f98a2fc＝FileNames 多名）→Storm!578 '%s%s' 拼路径→FUN_6f6de9d0 哈希查重→Storm!288（序号新钉）存在门→FUN_6f6dc320 槽分配（stride 0x32）→FUN_6f6dcae0 哈希登记→FUN_6f6dc280 finalize→FUN_6f6c3710 摘要应用→Storm!403 收尾。
4. **正名**：R186 沿留「setter」→**域读原语（缺省回退）**——caller 缺省压栈站 0x6f6d776d push 0／0x6f6d7799 movss [esp] 机械坐实（栈参2=缺省值非写入值·读值回写条目槽是 caller 环动作）。
5. **勘正两笔**（历史节原文不回改）：①R186「setter」措辞（上述）②R186 C「Storm!502 thunk 0x6f12063a」→IAT 机器读 Storm!503（增补四十五/e0035 既档同读）。
6. caller 三站五键序复验：工厂→version→Volume→Pitch→PitchVariance·键串机器读全符·[esi+0xcc]=Volume／[esi+0xd0]=Pitch 两槽实装。

## 未决项（沿留移交·第 193 轮起）

①6f17 族四件 own-body {FUN_6f17be80/FUN_6f17bf30/FUN_6f17bff0/FUN_6f17c1a0}（e0229 域窗按需）②工厂协作体六件 own-body {FUN_6f6de9d0/FUN_6f6dc320/FUN_6f6dcae0/FUN_6f6dc280/FUN_6f6c3710/FUN_6f6c0a80}（本刀站级已定性·体级按需）③Storm!504/288/503 三原语 own-body（Storm 域窗）④0x6f120694/0x6f120682 两 thunk 序号登记 ⑤FUN_6f6d7600 体 B 14 字段环余十键槽写域 ⑥R191 节沿留①–④承原样 ⑦R190 沿留③–⑪承原样＋E-0229 FUN_6f6d5740 承原样。

## 验证结果（实际输出）

- 探针 `python -I evidence/parsers/probe_render_sifld_ev.py`：**TOTAL 11 PASS 11 FAIL 0**（S0 基线哈希＋S1 IAT 序号表七跳板 {501,503,578,504,506,403,288}＋D1a/b＋D2a/b＋D3a/b＋C1 caller 三站＋C2 键串＋K1 校验原语字节钉）＝SEQ 四段 285 条（32+36+145+52）capstone 机器解码零手抄·关键站钉值 60+ 笔断言。
- --write 双跑＋--check 复跑同哈希 sha256 `12902bfad2ac05bb1b7450cc43c295d0d3bc5836fa71dde73a57f1720420670f`（摘要 20977B 纯 LF）。
- 自检红一笔全自身窗起点缺陷（caller 窗 0x6f6d7740 非指令边界→0x6f6d7744 修正·机器读数为准）。
- 同域回归六支 --check 全 SAME：txtnorm b06caade…／txtnorm2 40e1a8da…／txtnorm3 73543d5b…／d1tail ed030db7…／dlghost 91edf4d8…／dtor f325376a…＝零污染。
- cargo 门不适用（纯取证零码·EVIDENCE.md/TRACKS.md 索引 token 零触碰）；**全量未跑〔多窗口令〕**。

## 对账与账目

- 基点 a9993ce5→班中 fetch 前移四笔（016c2f79 R191 D1TAIL／21a2e25a R528／9712122b R527／ae66d5dd R529）＝三共享档（e0300.md/台账/tr-render）blob 全部自 ae66d5dd HEAD 真身构造（BLOBFILE·显式 --base·提交前重 fetch）；D1TAIL 同档互列避雷兑现（其增补五十七·本窗增补五十八各自尾追加）。
- 本刀落库件＝docs/evidence/e0300.md（增补五十八·CRLF 尾追加）＋.zcode/plans/worldrender-parity-ledger.md（R192 节·LF）＋docs/tracks/tr-render.md（第 192 轮前沿置顶·第 191 轮降前序）＋探针/摘要两新件＋本任务记录＝**R190 沿留②就此闭合·落库即收班不自任接续〔落库即补位制〕**。
- 调度检索锚：本刀按提交哈希（本提交）或台账 R192 节「R190 沿留②就此闭合」句核落库＝提交后收班。
