# PREFS-GSBFLAG-EV 任务记录（prefs·menu 台账 R425·2026-12-16·续棒纯取证零码）

## 目标
接续 menu 台账 R424（PREFS-FILL-EV 80bc2c74）沿留③＝R423 沿留② 余件：GS 带 +0x18 flag 域名定谳（读方半边·「band 读站 22 站逐站 GS 基判定未逐·需带基持有体定位法」）。FUN_6f280690 逐支大面按令不取。

## 证据 ID 与资源/REA 依赖
- 既档引用（零重证）：E-0287 增补 N4/N5（GS 方法集 18 函数＝ecx-thiscall 不动点＝本刀普查封闭集）、增补 R 定谳①–⑥（带取址体六 caller/REBUILD 站段/FUN_6f230010/FUN_6f286bd0/cap 链）、增补 O（O2 结构/O3 两判/O5 GS 镜像带/O6 活性门）、增补 S（R424 带首写站三体）、R403（三分单例/事实㉝）、R415（事件 vt）、R419（[GS+0xc]/方法集措辞）。
- 零 REA job：全程零桥 capstone；探针基建同款（锚点∪E8 目标口径）。
- 基准哈希：War3.exe 487622dfee…5e0f2／Game.dll e04d1716…0c3a（探针内置断言核符）。

## 本窗定谳（详证见 e0287.md 增补 T）
1. **带首 dword 纯读站恰 0＝只写镜像字段裁定（域名主证）**：方法集封闭集普查（18 体＋带域补充体 8）[x+0x18] 访问全表＝lea 带基生产恰 5 站＋清零写恰 2 站；对照 [x+0x1c] count 读恰 6/[x+0x20] base 读恰 13。「flag」域名无读方支撑·写值域 {0,count}（R424 勘误候选⑨⑩升格成立候选·归 R420 域档裁定）。
2. **FUN_6f2822d0＝带全清体新钉**（85B·E8 单呼 0x6f2814f6∈工厂体）：站 0x6f282300 mov dword [esi+0x18],0（真身 c7461800000000·c7 46 disp8 形）＝带首清零＝R423「写站静态零命中」漏站（字节形清单漏 c7/0 族）；带五字段全清；FUN_6f282b20 谓词薄壳（=FUN_6f2820b0 布尔化）。
3. **带基持有体 disp0 读销案**（取址体六站五体恰 6 站全销案）：FUN_6f2998f0 恰 4 站 mov eax,[esi]＝**[数据核+0] 读**（esi=站 0x6f29997c getter 链＝数据核 +0 读方新钉）＋0x6f299e75 行项 vftable 读；FUN_6f2872a0 恰 1 站记录块首读；带基读回链仅 [eax+8] base。
4. **「GS 带=NGS 带」三体直证（勘误候选⑫）**：体 0x6f2872a0/FUN_6f2917f0 中取址体 FUN_6f287280 的 ECX＝FUN_6f2821e0()＝[0x6fbe4fe0]；工厂 FUN_6f281460 存槽站 0x6f2814e4 mov dword [0x6fbe4fe0],esi（真身 8935e04fbe6f·新钉）→站 0x6f2814f6 清体调用＝宿主同槽。R419「GS」域＝R403「NGS」域同对象异名候选＝「GS 带」=「NGS 带」同一带＝四实例收敛回三实例候选（FUN_6f2998f0 this 链未定谳＝候选开放·登记不翻原文归 R403/R419/R420 域档裁定）。
5. **方法集宿主归名候选⑪**＝「GS 方法集」精化=[0x6fbe4fe0]（NGS）方法集；**站 0x6f2872cd cmp byte [eax+0x11],1（真身 80781101）＝[NGS+0x29] cap byte 读站＝R423 沿留⑤「GS 侧 cap 读方静态零命中」翻案站**（cap==1 判·体 0x6f2872a0 槽管理流程体）＝R423 沿留⑤闭合销案候选·R424 沿留⑤静态面闭合升格。

## 未决项（沿留移交 R426 起）
①FUN_6f2998f0 this 来源链（候选⑫收口钥匙·按需）②数据核 [核+0] 域名（按需）③体 0x6f2872a0 全形与 cap==1 业务语义（按需）④FUN_6f2822d0 count 比对 eax 语义（按需）⑤勘误候选⑧⑨⑩⑪⑫归档裁定⑥R424 沿留①②⑥原样接转⑦R424 沿留④＝R422 沿留③⑤⑥⑦⑧原样接转（方法集逐体随候选⑪·[GS+0x2c] 宿主同疑随候选⑪）⑧R423 沿留⑤本窗翻案闭合销案候选⑨余件原样接转。

## 实现范围
纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰。动档＝docs/evidence/e0287.md（增补 T·BLOBFILE 自 0bdd8cd8 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/menu-parity-ledger.md（R425 节·同口径）＋docs/tracks/tr-prefs.md（前沿行 R425 1:1 替换·11 行守恒·同口径）＋evidence/parsers/probe_prefs_gsbflag_ev.py＋evidence/summaries/prefs-gsbflag-ev.txt（两新件）＋本任务记录（新件 LF）。工作件留 .local/prefs-fill-ev/ 不入仓。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_prefs_gsbflag_ev.py：`--write` 双跑＋`--check` 复跑，**27/27 PASS**，三跑同哈希 sha256 `4eaadb7ccdde35bb6bf18e76c90128d8680fd75f8f050e8a58fa1d826916444d`；摘要 evidence/summaries/prefs-gsbflag-ev.txt 43 行纯 LF。
- 自检红三轮 13 笔全自身缺陷：钉值长度错四笔（6B/4B 串比对族）＋jne rel8 手拼（753b 非 75db）＋SIB/ModRM 手拼两笔（lea edi,[eax+esi*4] 真身 8d3cb0 非 8d3c70·存槽站真身 8935e04fbe6f 非 e04ffe6f＝0x6fbe4fe0 小端手滑）＋S1 分类缺陷（清零写误入读集）＋S1 期望漏站两站（0x6f281fe0/0x6f281178）＋clr2429 读长 7B＋zero_d0 五站非零改逐站销案。逐笔真字节提取/算法修正＝「自检红先核自己钉值」先例续证。
- 纯取证零 crates（cargo 门不适用）；evidence_index_format 未跑（索引 token 零触碰）；全量未跑〔多窗口令〕。

## 时序与对账注记
续棒令收到时 HEAD＝80bc2c74（本窗 R424 已落库）；fetch 后班中他窗两笔落库 f1a67e4f（render R116）/0bdd8cd8（render R117）＝与三共享档零交集；台账末节现读 R424 顺延取号 R425 零撞号；落库 blob 以 0bdd8cd8 HEAD 真身重建（显式 --base）。并行窗 AUDIO-TAIL2-EV/RENDER/BATTLE 复活窗全异台账零撞车（ListSessions 核）。他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入。
