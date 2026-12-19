# RENDER-Q2LEASE-EV 任务记录（render 台账 R244·纯取证零码·死窗接替·2026-12-20）

## 目标

消费 worldrender 台账 R243 节沿留移交四件＋副产品裁定一件（E-0291）：①0x6f7af0a0 lease_exec_big 提交执行体 own-body（租约域）②0x6f7b8390 owner_pre／0x6f7b87e0 task_lookup own-body（租约域）③lock 二层 0x6f158610/0x6f1586d0 全 SEQ＋0x6f1574a0 子对象 ctor own-body（锁域）④FUN_6f7a7590 元素析构体 own-body（租约域）⑧R241 注记十三③ pool_drain 叙述勘正候选裁定（归属窗·机械复核两说定谳）。⑤hit_cc（声域）⑥'.G'/'.I'（他机）⑦e0341.md:912（menu 域·班中已由 MENU-E0341-EV53 R517 闭合）⑨FuncInfo（MSVCR120）＝本窗零触碰。零桥 capstone＋PE 直读；零新 REA job。

## 证据 ID 与资源依赖

- 主档：docs/evidence/e0291.md（取证注记十五新增·本窗产出）
- 在库引用：R240 注记十二①（0x6f7a7590 十回调 own-body 全表＝④引用即闭）、R243 注记十四（七体形状登记/extent/kind/栈属主/E9 尾跳站＝①②③④⑧基线对合）、R241 注记十三③（⑧裁定对象）、e0223.md:604（drain 逐块摘链既档）、E-0300 增补八十四（init 表界）
- 资源：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a（动前实跑一致）
- REA 依赖：零（查库先行·七目标地址库内仅沿留行提及·无独立 own-body 在档＝空洞成立后零桥取证）

## 对账与世系

- 调度基点 a8248b8c8；开工 fetch HEAD==origin/main==a8248b8c8；台账末节现读第243轮；「第244轮」台账零命中＝取 R244；「取证注记十五」零命中；件名谱 q2lease 零占用。
- 前身窗 sess_59bafa5b（RENDER-Q2SUBMIT-EV·05:25 判死）现读：零落库零任务记录零工作目录，唯一残留 .local_q2sub_ledger_tail.txt（台账尾读 1023B·只读未触碰）＝零复活撞车，本面按沿留重开。
- **班中基点前移三笔** {ad9db78ac／126606e87＝MENU-E0341-EV53 menu R517·R243 沿留⑦裁定闭合（cs_init＝InitializeCriticalSection 转发体·非 cookie）＋3c7bdb91＝BATTLE-CTRLGROUP-W2 续棒 battle R582〔EVIDENCE.md E-0328 行级改动·与本窗 E-0291 行行级不相交〕}——四共享档 blob 自 3c7bdb91 HEAD 现读重建·显式 --base；盘面他窗在途件（battle 系 ev40/ev42、render sdbhost20 两 M、索引里他窗真实 staged rename router_arms＝零触碰不卷入）零触碰零卷入。

## 实现范围（纯取证零码·crates 零触碰）

1. **①lease_exec_big 0x6f7af0a0**＝758B/208 ret_true_pad own-body 全 SEQ：GS cookie 帧（0x13a0＋__chkstk 0x6f7712b0·尾校验 0x6f771125）＋[edi+0x14] 类型特判链＋[edi+0x20] 七码门→跳表 0x6f7af398 七臂逐臂站级（'game' 格式化臂/空支臂/位门 0x6f7b7410 臂/0x3e4 锁 0x400 写码臂/0x6f156110 臂/ctx 0x6fbef898 注册臂）＋caller E8 恰 4 站宿主全解（0x6f7adef0 栈属主·0x6f7ae980×2·0x6f7b9d50）。
2. **②owner_pre＋task_lookup**＝owner_pre 232B/68（0x3e4 锁域分态清理体·[esi+0x3fc] 五门→六清理 callee→0x414 对象 0x6f1645b0/45f0）＋task_lookup 153B/65（全局 ctx 0x6fbef820 链走查·0x6f152ac0 InterlockedDecrement 自实现原子门·esi=0x6fbef824＝R243 三槽首·lock_enter(索引1)→链环→0x6f7bbe70 注销→vt[0] 虚回调）＋caller 全解（0x6f7abd5c 两体共同上游宿主）。
3. **③lock 二层＋subobj ctor**＝enter_L2 165B/52（CAS/掩码门/事件表 SetEvent/自旋垫 41×nop/WaitForSingleObject 60000ms/转发对·重初始化 0x6f157f20 256 项×0x14B 表）＋exit_L2 52B/21（CAS 0x6f157b00/置旗转发体 0x6f1585b0）＋0x6f1574a0 53B/14（双清→表初始化→0x6fbe2094 单链头插→尾跳 CS Leave 桩）＝锁域辅助面 25 体形状登记＋census 对合（enter 252/exit 414·EnterCS 321/LeaveCS 377）＋IAT 名面六件。
4. **④勘正候选成立**＝0x6f7a7590 own-body 已于 R240 注记十二①在档（61B/22 ret_cc3 sha 35bbf74b…本窗复读互证·E9 恰 1 站 0x6f938623）＝R243 沿留④登记错误（funclet 尾跳靶误判空洞）·引用即闭·R243 节原文不回改。
5. **⑧裁定闭合**＝drain 0x6f04d0f0 81B/31 独立复读（＝R243 对合）：环结构机读＝迭代变量块链头·先摘链后 free·环内恰 1 call·零内层节点环·零逐节点 delete＝R241 注记十三③『挂起链＋逐节点 delete』叙述不成立·正确读法与 R243 及 e0223.md:604 一致·勘正候选成立·原文不回改。

## 未决项（沿留移交 R245 起·按需域窗）

①七臂 callee 深层六体（0x6f155f60/0x6f7ba260/0x6f7ba610/0x6f7b8880/0x6f156110/0x6f7b7410·租约域窗）②三上游宿主 own-body（0x6f7abd5c/0x6f7ae980/0x6f7b9d50·租约域窗）③CAS 慢原子 0x6f157a20/0x6f157b00＋修复原语五件 own-body 全 SEQ（锁域窗）④锁表 0x6fbe2098 布局全图＋读方谱（锁域窗）⑤分态清理六 callee own-body（租约域窗）⑥'.G'/'.I'（他机承原样）⑨FuncInfo（MSVCR120 承原样）。

## 验证结果（只认实际输出）

- 探针 evidence/parsers/probe_render_q2lease_ev.py **73/73 SELF-CHECK ALL PASS**（无参实跑）＝--write 双跑＋--check 复跑 **SAME sha256 9000cd23cee956aec01b6f5e565e2eb3e5b29169f5525ea0016683e6a01949ea**（摘要 render-q2lease-ev.txt 7614B 纯 LF；探针 sha256 43bf57df1600fc7167836dc59c21e9316449abe7dfb1a068f3b60aad880149f4 62475B）。
- 在库探针 probe_render_q2teardown_ev.py --check 复跑 **CHECK SAME sha256 672c4c9aca8b2190**（验收对拍）。
- PIN=builder（.local gen_probe.py＋probe_template.py·自 Game.dll 机械读数注入零手抄·站查询键模板字面量·值断言全 PIN 引用）＝生成期自检红约十笔全检查侧（u_ 站数未过滤五笔·[edi+0x28] 恰 4 站·push edi 恰 2 站·jtable 空支 max 靶逻辑笔·exit_L2 尾跳恰 2 站·capstone 小位移 [esi+8] 无 0x 前缀·import io 缺失——机器读数为准改检查侧零钉值改动）。
- 全量未跑〔多窗口令〕（纯取证零码刀·无 cargo 面）；EVIDENCE.md 触及→evidence_index_format 提交后实跑＝受保护 swap 跑法（他窗在途稿备份→swap 本窗 blob→cargo test --workspace --test evidence_index_format→finally 恢复→sha256 对拍 IDENTICAL 5d7f1019…＝在途稿零触碰）＝**cargo rc=0·6 passed 0 failed 0 ignored**（日志 .local/q2lease-ev-r244/eif_test.log）。

## 账目

docs/evidence/e0291.md（取证注记十五·BLOBFILE 自 126606e87 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/worldrender-parity-ledger.md（R244 节·同款）＋docs/tracks/tr-render.md（前沿 R244 置顶·动态锚第一条前沿行〔R243 行〕1:1 前插＋可写刀行追加租约任务域挂刀 token·未触区字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行两列尾各加 R244 token＋两列早段瘦身迁详情档〔承载=消费注记 R224／取证注记十一 R239 节头在档机械核·零丢失〕·整格 69/130≤100/160·CR 397 守恒·恰两格差断言）＋evidence/parsers/probe_render_q2lease_ev.py＋evidence/summaries/render-q2lease-ev.txt 两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）＝crates/ 零触碰＝工作件留 .local/q2lease-ev-r244/（recon1-8·census_preds·gen_probe·probe_template·build_blobs·stage）不入仓。

## 可写刀（同笔挂刀）

**租约任务域模型**（tr-render 可写刀行）：lease_exec_big 七臂纯函数＋task_lookup 链走查模型＋owner_pre 分态清理计划——证据节 e0291.md 取证注记十五·验收入口 evidence/parsers/probe_render_q2lease_ev.py --check 对拍同哈希；交独立写码窗消费。

## 勘误注记（提交消息历史不回改）

提交 9c40e296a 消息对账段『班中基点前移两笔 {ad9db78ac/126606e87 …}·四共享档 blob 自 126606e87 HEAD 现读重建』系陈旧叙述——消息文件定稿早于落位前最后一次基点检查；实际落位时基点又前移一笔（3c7bdb91＝BATTLE-CTRLGROUP-W2 续棒 battle R582·E-0328 行与本窗 E-0291 行行级不相交），四共享档 blob 实际自 **3c7bdb91 HEAD 现读重建·显式 --base 3c7bdb91e**（dry-run tree b23f1bc0 佐证）；本任务记录、e0291.md 取证注记十五对账段、台账 R244 节对账段三处在档文本均为准确的『前移三笔／3c7bdb91』版本·提交消息按历史不回改仅此注记。

## 收班

落库即收班不自任接续〔落库即补位制〕。调度检索锚：按提交哈希（本提交）或台账 R244 节「R243 沿留①②③就此闭合」句核落库。
