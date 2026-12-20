# AUDIO-POOLDEEP-EV 任务记录（audio 台账轮 99·2026-12-20 池域取证窗）

## 目标
轮 98 沿留移交①「0x6f04d0f0 域谱逐带深读（池域窗·2339 宿主全表在轮 96 探针 PIN）」兑现：消费轮 96 既档 d0f0_spec 机读全表（2375 站→2339 宿主·51 带）与 d0f0_body（81B/31 ret_cc15），做体级逐句深读＋全站站形分型＋tag 实参普查＋逐带域归判。纯取证零码·零新 REA job（查库先行全程零空洞投 job）。

## 证据 ID 与资源/REA 依赖
- 既档引用（零重证）：E-0291 轮 95 注记二十四/二十五、轮 96 注记二十八（probe_audio_regchain2_ev.py·PIN d0f0_spec/d0f0_body）、轮 97 注记二十九/三十、轮 98 注记三十一（勘正三件）；e0223:604（池 drain 定谳）/e0223:387（SIMPLEFRAMENODE 冲洗 stub）/e0223:402（stub 农场）/e0223ev93 摘要（池家族收口·d1f0 cookie 收口·三池 bootstrap）；e0211（pool_get 0x6f1e4360＋lea ecx,[eax+4] 既档形）；e0310（Q5a/Q7a 清状态体）；e0281:417/e0278:1644/e0291:677（0x6f04d0e0 裸 ret 桩三档）；e0229（『断言薄体』读法）。
- 零新 REA job：全程零桥 capstone＋PE 直读（import 轮 96 探针复用 load_pe/walk/IDX8/IDX9）。

## 实现范围（取证面）
1. 体 31 条逐句转录＋勘正三件（cmovne 条件源＝test eax,eax 两门独立/tag 传 0 走缺省支/第三栈槽 [ebp+0x10] 体零读取）＋drain 循环四件定谳（摘链先于 call/Ordinal_403 第四参恒 0/尾清 {+0x10,+8}/池对象三域）。
2. 勘正④＝0x6f04d0e0 裸 ret（c3）桩＋e0223:402 列址落段勘正（{0x6fbb81b0/0x6fbba1d0/0x6fbba1bc} 全 .data＝BSS 池柄非 thunk 件址；「ECX 形转发到 drain」不成立＝空析构桩靶·e0281/e0278/e0291 三档 join）。
3. 2375 站站形分型（k 分布 {k=3:1125 直呼桩/k=5:1075 复合桩 1074＋变体/嵌体 174/形 D ECX 柄桩 1}）＋tag 实参普查（唯一 1177/每 tag 站数直方图 {2:1091·1:43·3:42·7:1}＝主模式每 RTTI 名池恰 2 drain 站/RTTI 名站 2340＝98.5%/非 RTTI tag 8 种全列/tag==0 缺省站 2）＋flavor 值谱（-2 ×2340 主值＋行号值 16 个各 1 站＝822..828 ModelCreate.cpp 七连＝源行号/站序实证）。
4. 逐带 51 行域归判（band_counts live 复算逐带全等轮 96；带→tag→域三级谱）。
5. 既档 join 七件（SIMPLEFRAMENODE/BRFD/KERNNODE/Jass.cpp/top1 十站 tag 谱九名对合/e0310 两桩归容/轮 96 四锚站形）。

## 未决项（沿留移交·轮 100 起）
①形 D 桩 0x6f16ea3d 上游间接通道（函数指针/尾跳普查）②flavor 行号语义源码级定谳 ③pool_get 0x6f1e43xx/0x6f2152xx 族体级逐池变体 ④tag==0 缺省站 2 站宿主域归判 ⑤轮 98 沿留②③④⑤承原样。

## 验证结果
- 探针 evidence/parsers/probe_audio_pooldeep_ev.py：首跑 77/97→自检锚值手误 20 红全自己钉值（S1 槽格式/S5 带断言宿主口径/S6 两桩归容与锚站数/top1 组谱）→现读实值改锚后 **98/98 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑三跑同哈希 sha256 `735dbcc775097d7955fef5857a49c6eae53d5e9987a189cfc344836e92ea156b`＝摘要 evidence/summaries/e0291-pooldeep-ev.txt（72 行·探针 sha256 `79ccceb77c7a61331ba6c43d4e3d58ff999b9d75e60f7181028f36937d40f039`）。
- flavor「逐站各异」初稿措辞与数据矛盾（唯一值 18·-2×2340 主值）＝现读值域改写机读措辞后重锁哈希（措辞必须对数据）。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates。
- docs/EVIDENCE.md 触及＝加跑 evidence_index_format（受保护 swap 跑法＝备份→swap→跑→恢复→sha256 对拍 IDENTICAL a9495d2e7fe1）＝**6 passed 0 failed**。
- 台账/tr-audio/EVIDENCE 四共享档 blob 自新基 8996b50f 现读重建（班中基点前移三笔：61073e85b render R255 核转/00b048ecb battle R597/8996b50f4 menu R527·全与本面零行为交集·audio 台账末节现读仍轮 98·「## 轮 99」零占用＝无需让号），构造断言全过（e0291/ledger 纯 LF 尾追加·tr-audio L10 1:1 替换行数守恒未触区逐行恒等·E-0291 行 CRLF 行级替换 CR 397 守恒恰一行差恰一格差 cell6 151→147≤160 段全≤50）。
- 全量未跑（多窗口令）；定向＝evidence_index_format 6/0。

## 班中记录
开工 fetch 代理路 TLS eof×2→直连通道成功（git -c http.proxy= fetch）；HEAD==origin/main==c531a614c 对账＝任务面零消费核转通过；sentinel clean；盘面他窗在途件（probe_render_sdbhost20_ev.py M/audio-hitcc-ev.txt M/render-sdbhost20-ev.txt M/.local_q2sub_ledger_tail.txt ??）零触碰零卷入；收班前重 fetch 基点前移三笔（render/battle/menu 线）＝blob 换新基 8996b50f 重建·落库显式 --base。

## 账目
docs/evidence/e0291.md（取证注记三十三·BLOBFILE 尾追加）＋.zcode/plans/audio-asset-ledger.md（轮 99 节·同款）＋docs/tracks/tr-audio.md（前沿行 1:1 锚替换）＋docs/EVIDENCE.md（E-0291 行增补列瘦身两枚本世系早段 token「；清链域（轮 96）」「；编译驱动 SEQ（轮 97）」＝承载＝注记二十八/三十节头在档机械核＋尾 token「；pooldeep 四勘正＋三谱（轮 99）」＝格 151→147≤160）＋evidence/parsers/probe_audio_pooldeep_ev.py＋evidence/summaries/e0291-pooldeep-ev.txt 两新件（等号形）＋本任务记录（工作树形）。收班前基点再前移一笔 aaf3b8ef3（RENDER-LOCKTAIL2-EV render R256·其节占「取证注记三十二」＝本窗 E-ID 注记号让号取三十三·E-0291 行其合并 render 锁面段与本窗 drop token 零交集）＝blob 再重建＋evidence_index_format 新基复跑。工作件留 .local/audio-pooldeep-ev-r99/（survey.py 预演/build_blobs.py/四 blob/append 文本/备份/tmp）不入仓。
