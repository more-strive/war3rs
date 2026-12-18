# RENDER-TXTNORM-EV 任务记录（render worldrender 线·w44 第188轮·纯取证零码）

## 目标
worldrender 台账 R187 节沿留移交①③三体 own-body 取证闭合：①FUN_6f7023a0 own-body（'<' 属性解析体·文本规范器 FUN_6f704c00 的消费末梢·R186 沿留①转来）③FUN_6f6eb3a0/FUN_6f6ecaf0 孤儿对 own-body（零引用已钉·R186 沿留③转来）。取证窗零行为代码。

## 开工对账
- fetch 后 origin/main=8809fff7＝调度基点全等＝零消费；台账真身末节现读 R187（165 节）＝取 **R188** 零撞号；e0300 末节＝增补五十三＝本刀取 **增补五十四**。
- 班中基点前移一次：CMDBAR-GATE3-EV 并行窗落库 1908c8ea（battle 台账 R524/e0333/tr-battle·与本窗三共享档零交集·其两件未跟踪探针/摘要随之入库）＝blob 按纪律改从 1908c8ea HEAD 真身构造（零交集随带无害·形态⑰/⑱）＝其未推提交随本窗 push 一并带远。
- TXTNORM 重名窗零命中；.local 无本面死窗残留。

## 证据 ID 与查库
- 查库先行＝三体 own-body 全库零在档（FUN_6f7023a0/FUN_6f6eb3a0/FUN_6f6ecaf0 两形＋族搜）：e0300 增补五十二只钉 extent/条数/零引用三通道裁定与 FUN_6f704c00 站级流程（'<' 门「FUN_6f7023a0 解析（未转录 callee 站级）」）＝空洞成立。
- 语义面既档引用不重证＝e0300 增补五十二 D（FUN_6f704c00 文本规范体三臂跳表/44 项 byte 重映射/|c 剥色 |n 换行/'<' 门流程）＋F3（孤儿对既钉 extent 43B/18＋30B/8·零引用三通道·E9 桩双形）；增补四十三（Storm!506 thunk 0x6f1206e2/Storm!403 thunk 0x6f1205ce）；增补四十九 D3（清零体 FUN_6f6ecc00 同族）；R187 帧形（cookie 0x6fb6a774/security_check FUN_6f771125）。
- 资源依赖＝testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a 探针 S0 断言 PASS）；零 REA job（零桥 capstone PE 直读）；零 War3.exe 启动/attach；零运行期探针；零视觉判读。

## 实现范围（纯取证·定谳面＝e0300 增补五十四）
1. **FUN_6f7023a0 own-body 全形**＝[0x6f7023a0,0x6f70244b) 171B/73 条（cookie 0x6fb6a774 帧·三出口 ret·真尾 0x6f70244a·前垫 14/尾垫 5 int3·后邻体 FUN_6f702450 零关系不转录）＝fastcall (ecx=名文本恰 4 字符, edx=槽基址透传)·返回 float 走 FPU 栈：Storm!506 测长≠4→fldz 返 0.0f→==4：FUN_6f6c8d20（movsx 逐字符＝4CC 名→键值组合）→四单例 getter {0x6f706020/0x6f704510/0x6f7061b0/0x6f7004d0}→FUN_6f6d5790(键,1,0) 环查→命中 slot3 虚调 [obj+0xc](键,槽,-1) 返回直穿·环尽 fldz。caller＝E8 恰 1 站 0x6f704d5a∈FUN_6f704c00 体内（站宿主归属核验＝区间包含）＋E9/push/lit/rva 全零＝单站点独占 callee；站上下文机械对合增补五十二 D2（'+' cmp 0x2b sete→fstp [ebp-0x324]→'*' mulss 0x6f9517b8 ×100.0f→'+' cvtps2pd）。
2. **FUN_6f6eb3a0 own-body**＝43B/18 条 R186 既钉全等复验＝旗门 'delete' 带名重释放小包装（thiscall (ecx=容器,栈=旗 dword) ret 4·恒返 ecx·拆卸 FUN_6f6ea070→旗 bit0∧容器非零→Storm!403(容器,'delete',-1,0)）＝desc 0x6f950b70 串读='delete' 字面标签＝Storm!403 实参2 非 '.?AU' RTTI 名形新形态。
3. **FUN_6f6ecaf0 own-body**＝30B/8 条 R186 既钉全等复验＝拆卸+容器头 {[esi]/[esi+4]/[esi+8]} 三 dword 复位小包装（无旗门·清零体 FUN_6f6ecc00 同族）。
4. 零引用五通道复验＝孤儿对双体 e8/e9/push/lit/rva 全零（R186 三通道扩五通道维持）；FUN_6f6ea070 E8 站谱恰 4 既钉站表全符。
5. 裁定带账＝孤儿对两面 73B 并入死码带＝自 R187 四十面 6376B＝**四十二面 6449B**；FUN_6f7023a0＝活 callee 不裁死。

## 验证结果
- 探针 `evidence/parsers/probe_render_txtnorm_ev.py` **13/13 PASS**（S0＋D1/D2＋D3/D4/D5/D6）＝--write 双跑＋--check 复跑同哈希 sha256 `b06caade10a3e836f3ba3ce130fe4acd9a50151b7624eda4eb0b38d7eb90c5b0`（摘要 9658B 纯 LF）＝SEQ 表三段 99 条 capstone 机器解码生成（零手抄·关键站钉值 15 笔断言防漂移）。
- 自检红一笔全自身钉值缺陷（D4 0x6f6ecafe 误钉 [esi] 实为 [esi+4]·漏 0x6f6ecaf8 首 store）＝机器读数为准修正零改动。
- 同域回归＝dlghost/dtor/skirt26/skirt27 四支 --check 全 SAME（91edf4d8…/f325376a…/4f1cdea1…/67c92315…＝零污染）。
- 纯取证零码＝cargo 门不适用（本刀不改 EVIDENCE.md/TRACKS.md 索引 token＝evidence_index_format 不适用）；全量未跑（多窗口令）。

## 登记面
`docs/evidence/e0300.md` 增补五十四节（BLOBFILE 自 1908c8ea HEAD blob 纯 CRLF 形尾追加·显式 --base）＋台账 R188 节（blob 纯 LF）＋`docs/tracks/tr-render.md`（前沿行第 188 轮置顶·第 187 轮降前序·动态锚 1:1 前插）＋探针/摘要两新件＋本任务记录新件。crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件零触碰零代修零卷入。工作件（build_blobs.py/probe2.py）留 `.local/render-txtnorm-ev/` 不入仓。

## 未决项（沿留移交·第 189 轮起）
①FUN_6f6e7db0/FUN_6f6e7d60/FUN_6f6c5b90 own-body（R186 沿留②·SoundInfo 条目字段域·按需）②七写壳宿主活性引用通道（R186 沿留④）③FUN_6f6ff420 own-body（R184 沿留①·大体转录按需）④FUN_6f6fe6d0 27 宿主/FUN_6f7020d0 37 宿主体级语义（各域窗按需）⑤FUN_6f7023a0 callee 谱 7 体 own-body（本刀新增·按需＝{FUN_6f6c8d20 4CC 名→键值组合/FUN_6f6d5790 注册表环查/四单例 getter/slot3 虚槽宿主类}）⑥旗 dword 写方＝Storm.dll!501 落值内业（Storm 域窗·盘外）⑦FUN_6f6ecba0 slot0 虚析构环业务语义⑧[0x6fbed9ec]/[0x6fbed44c] BSS 槽运行期语义＝运行期窗⑨Storm!264＝Storm 域窗⑩FUN_6f0e3830＝增补九 I1 待桥维持⑪增补九 I 其余项原样。＝**R187 沿留①③就此闭合**。

## 可写刀面（取证闭合·可独立实现面）
本刀三体均为静态死码/独占 callee 解析语义面，无独立可落码 UI 行为面；FUN_6f704c00 文本规范体（增补五十二 D）＋FUN_6f7023a0（本刀 A 节）合成「FDF/WESTRING 文本转义＋'<' 属性替换」完整语义链——若后续写码窗做文本渲染规范化（|c 剥色/|n 换行/'<name[,flag][%][+]>' 属性替换），消费面＝增补五十二 D＋增补五十四 A，验收入口＝两节 SEQ 表＋探针 --check。
