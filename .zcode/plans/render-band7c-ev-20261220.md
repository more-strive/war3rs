# 任务记录：RENDER-BAND7C-EV（render 台账 R280·续棒取证窗第 2 棒·零码）

- 窗口身份：war3rs 仓库 render 线取证窗续棒第 2 次（BAND7→BAND7B→BAND7C 同窗世系三棒），ZCode 派工体系窗（GLM-5.3-Flash），2026-12-20。
- 任务面：R278 节（本窗上笔）沿留移交①「0x6f1678c0 own-body 逐句」＋余力②「FUN_6f163ad0 own-body 逐句」＝e0291 增补取证注记六十八〔让号＝调度预期六十七被同批 RENDER-DWSLOT-EV（render R279·b2fbfef0f）班中先落库保号·㊱ 先例〕。纯取证零码。

## 目标与范围

- 主件①：0x6f1678c0（67B/29 ret_cc·R278 唯一真新钉）extent 复钉 join R278 NEW_REAL＋全 SEQ 29 条＋census 三通道＋机械解。
- 余力②：FUN_6f163ad0（E-0341 引用级→own-body extent 本刀新钉）＋全 SEQ 33 条＋census＋机械解。
- 不取：R278 沿留③「新 E8 站宿主归容」（本轮不自取留域窗）；沿留④ dw 槽表域＝DWSLOT 窗承原样；⑤消费面/运行期＝他机。

## 证据 ID 与资源/REA 依赖

- 消费：R278 注记六十六（probe_render_band7b_ev.py PIN ast＝NEW_REAL join 基准）＋R277 注记六十五（probe_render_band7_ev.py PIN ast＝e890/ec0 target_pin join 基准）。
- 查库命中（引用零重证）：E-0341 两域引用级（容器域「TSGrowableArray<16B> 槽分配：[+1]+1 容量门→FUN_6f15e890/FUN_6f164ec0 grow→返 count*0x10」＋DNS 域 E20/E21「结果节点分配」原语族·明示「细字段归新沿留」＝本刀②正合其沿留）；render-sdbhost21-ev.txt（1678c0 纯地址枚举表项·零角色描述＝零冲突）。
- 资源：Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 J0 复核）。零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 crates。

## 关键机读结论（详见注记六十七与摘要）

- **0x6f1678c0＝域驱动清空循环原语**（无帧 thiscall·[edi+8] count 逐圈重读·尾元素摘链搬移·对称摘链对·双清零·零出站叶子体）＝extent 67B/29 复钉 R278 NEW_REAL 逐字段恒等。**census E8 恰 16 站全域谱**（E9/dw 0）＝两站 {0x6f165135/0x6f1651f7}∈R278 110 extent＝与 R278 110 出站通道双向机读互证；余 14 站宿主归容＝R278 沿留③域窗承原样扩容（0x6f15a3ac 等 13 候选＋110 域）。
- **FUN_6f163ad0＝TSGrowableArray<16B> 槽分配体**（extent 69B/33 本刀新钉·E-0341 引用级空洞成立）：[esi+4]+1 容量门→[esi+0xc] 规范化旗缓存域（外部写方域＝细字段域窗）→call e890 规范化（R278 既档·sha live）→div 对齐上调→call ec0 增长体（R278 既档·sha live）＝e0341 callee 链逐位合→快速臂 eax=[esi+8]+count*0x10·[esi+4]=count+1＝返新槽址＝e0341「返 count*0x10」读法对合＝DNS 域与容器域双消费自洽。census E8 恰 2 站同宿主 0x6f160bee＝e0341 E20/E21 DNS 解析体两路（数字 IP 路/名字路）各一站叙事逐位合。

## 实现范围（账目）

- evidence/parsers/probe_render_band7c_ev.py（新·26,529B·sha256 5436c9ac045297abdf6e71bbc7f62d8565b0cf01fbda06675d73c302b816879e·无 NUL·py_compile 过）＋evidence/summaries/render-band7c-ev.txt（新·4,935B 纯 LF·sha256 4a959bd99c68f4e86d9715104604d9c3108830b2f212696e9c090ee8f0135686）。
- docs/evidence/e0291.md：取证注记六十八（BLOBFILE 尾追加·显式 --base）。
- .zcode/plans/worldrender-parity-ledger.md：第280轮节。
- docs/tracks/tr-render.md：前沿 R280 行置顶（动态锚第一条前沿行〔R278 行〕1:1 前插·未触区字节恒等断言内置）。
- docs/EVIDENCE.md：E-0291 行增补列＝合并瘦身一笔「OSTCPHOST＋BAND7＋BAND7B（R276–278）；NOTIFTAIL（轮 119/120）；DWSLOT（R279）」→「OSTCPHOST＋BAND7＋BAND7B＋DWSLOT＋BAND7C（R276–280）；NOTIFTAIL（轮 119/120）」（五 token 连续全落库段并段＝R276–280 逐轮全落库诚实 range·DWSLOT 跨窗并入·NOTIFTAIL audio 轮 token 移段后域不动·承载＝worldrender 台账 R276–279 节头＋本注记节头＋audio 轮 119/120 台账机械核·格 159→160≤160·段全≤50·CR 总数守恒 397·恰一行差恰一格差断言）。
- 号位：R280（台账末节现读 R278→班中 DWSLOT 落 R279＝避让维持 R280）；注记六十八（调度预期六十七＝班中 DWSLOT b2fbfef0f 先落库保号＝让号改取六十八·六十八零占用 build 现读核）。
- 工作件（不入仓）：.local/render-band7c-ev-r280/（recon3.py→facts3.json→gen_probe3→blob/×4）。

## 验证结果

- 探针：**26/26 SELF-CHECK ALL PASS**·--write 双跑＋--check 复跑同哈希 sha256 4a959bd99c68f4e86d9715104604d9c3108830b2f212696e9c090ee8f0135686。
- evidence_index_format：隔离树实测＝**6 passed 0 failed**（隔离树＝git archive HEAD 4a14eba04＋本窗四 blob overlay·独立 target/tmp·跑前跑后 docs 四档 sha256 对拍 IDENTICAL）。
- 全量未跑（多窗口令）。

## 生成期检查侧红

**零笔**（净写 gen_probe3：两件零 IAT 通道＝探针无 import_slots＝NUL 源根除；gen 自检〔emitted 无 NUL＋py_compile〕承 2b 配方一次过）。

## 对账与班中基点

续棒令签发基点现读 7f6905db5；班中基点前移四笔 {0c7a2b843（BATTLE-CUNITSET-EV 对账收班笔＝零交集）→b2fbfef0f（RENDER-DWSLOT-EV render R279＝e0291 注记六十七〔占本刀调度预期号＝让号改取六十八〕＋E-0291 行三 token 并段＋DWSLOT token＋tr-render R279 前沿行＋台账 R279 节＝同档异节/异行零触碰·其面＝dw 表域与本面零重叠）→04929ac3c（DWSLOT 收班勘注笔＝零交集）→4a14eba04（AUDIO-NOTIFTAIL-W 续棒 audio 轮 120＝E-0291 行 NOTIFTAIL token 轮 119/120＝同档异行零触碰）}＝blob 自落位前一刻 HEAD blob（4a14eba04）现读重建·显式 --base（blob 三度重构造：初版基 7f6905db5→0c7a2b843→4a14eba04＋让号一笔）。台账末节现读 R279＝取 R280；注记现读至六十七（DWSLOT 占）＝取六十八；tr-render 动态锚＝R279 DWSLOT 行；件名谱 band7c 零占用；盘面他窗在途件（sdbhost20/audio-hitcc M·q2sub 残留）零触碰零卷入＝期间盘面 EVIDENCE.md 曾有他窗在途 M＝本刀 blob 自 HEAD blob 构造不读盘面＝零冲突。

## 未决项与沿留移交（R281 起·按需域窗）

①1678c0 十四新站宿主归容（＝R278 沿留③域窗承原样扩容）；②0x6f160bee 宿主 own-body（E-0341 E20/E21 DNS 解析体·另刀）；③163ad0 [esi+0xc] 规范化旗缓存域写方＝e0341「细字段」域窗；④163ad0 消费面/运行期＝他机承原样；⑤R278/R277/R272 沿留余项承原样。**R278 沿留移交①就此闭合（主件①＋余力②落档不落码）。**
