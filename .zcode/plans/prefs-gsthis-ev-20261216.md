# PREFS-GSTHIS-EV 任务记录（prefs·menu 台账 R426·2026-12-16·续棒纯取证零码）

## 目标
接续 menu 台账 R425（PREFS-GSBFLAG-EV 5b94d35b）沿留①＝FUN_6f2998f0 this 来源链定谳（勘误候选⑫「GS 带=NGS 带」收口钥匙）；顺延次件＝数据核 [核+0] dword 域名。

## 证据 ID 与资源/REA 依赖
- 既档引用（零重证）：E-0287 增补 T（R425·带基持有体销案/候选⑪⑫）、增补 N4/N5（方法集）、增补 S（R424）、R414（[CTeamSetup+0x16c] 行界既档＝this 域族 join 锚）、R400（+0x1f0 族）、R420 O1（ctor vt 站 0x6f1bb127/O3 getter 站 0x6f29997c/O5 换队族）、R423 定谳③（REBUILD 三 caller）；FUN_6f2998f0 callers 谱全库零既档＝空洞铺面。
- 零 REA job：全程零桥 capstone。
- 基准哈希：双符核符（探针内置断言）。

## 本窗定谳（详证见 e0287.md 增补 U）
1. **FUN_6f2998f0＝单呼体**：E8 caller 全谱恰 1 站 0x6f29a5b7∈FUN_6f29a520。
2. **头部宿主辨析（候选⑫成立闭合主证）**：体头站 0x6f29991e mov edi,ecx（this）→站 0x6f299926 call FUN_6f2821e0→站 0x6f29992b mov ebx,eax（8bd8）＝**ebx=NGS（非 this·R425 侦察期旧读法订正）**＝体内带/旗/门访问宿主全 NGS＝**R403/R419/R420「GS」标签宿主＝[0x6fbe4fe0]（NGS）＝GS=NGS 同对象＝带实例定谳三（数据核 +0x3ec／NGS+0x18／栈装载集）＝R423「NGS+0x18 第四实例」翻案成立（即 R420「GS+0x18」本尊·归属名正名）**。
3. **this=CTeamSetup**：FUN_6f29a520 流水线体（getter→谓词→带基→count→站 0x6f29a565 cmp dword [edi+0x16c],ebx＝**R414 既档 CTeamSetup 行界 join**→行项容器重建→逐行建→call FUN_6f2998f0 行刷新）＝FUN_6f2998f0 的 this（edi）＝CTeamSetup（[edi+0xb4] 虚调 join）。
4. **FUN_6f29a520 caller 恰 3 站全 CTeamSetup 指针槽解引用**：{0x6f296ce0∈5B thunk（0x6f296cdd E8 零站＝虚表通道）/0x6f2bd223 mov ecx,[edi+0x1f8]/0x6f2c32d4 mov ecx,[ebx+0x2e4]}。
5. **R423 既档勘误**：体 0x6f2c3160 站序 0x6f2c32aa xor ecx,ecx→call FUN_6f281460（工厂懒建）→call FUN_6f2821e0→mov ecx,eax→站 0x6f2c32be call FUN_6f282b40＝**REBUILD 第三 caller 宿主＝NGS＝勘误 R423「ECX=edi∈Play 面」读法（arg1=0 不变）＝REBUILD 三 caller 全 NGS 补强**。
6. **[核+0]＝vftable 指针域（次件闭合）**：ctor 站 0x6f1bb127 mov dword [esi],0x6f965c60（真身 c706605c966f·写位 [核+0]）＋FUN_6f2998f0 四站 mov eax,[esi] 全 vt 虚调形态（vt+0xd4/vt+0xd0/vt+0x1c×2）＝R420 结构表 [核+0] 未命名域闭合。

## 未决项（沿留移交 R427 起）
①候选⑧⑨⑩⑪⑫归档裁定（各归其域档窗·⑫成立闭合待裁定落档）②FUN_6f29a520 this 上层（三 caller 持槽宿主类＝CTeamSetup 生命周期域·按需）③数据核 vt 槽 {+0xd0,+0xd4,+0x1c} 函数体级（按需）④R425 沿留②③④原样接转（[核+0] 本窗销案）⑤R425 沿留⑥⑦⑧⑨原样接转。

## 实现范围
纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰。动档＝docs/evidence/e0287.md（增补 U·BLOBFILE 自 b730477e HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/menu-parity-ledger.md（R426 节·同口径）＋docs/tracks/tr-prefs.md（前沿行 R426 1:1 替换·11 行守恒·同口径）＋evidence/parsers/probe_prefs_gsthis_ev.py＋evidence/summaries/prefs-gsthis-ev.txt（两新件）＋本任务记录（新件 LF）。工作件留 .local/prefs-fill-ev/ 不入仓。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_prefs_gsthis_ev.py：`--write` 双跑＋`--check` 复跑，**26/26 PASS**，三跑同哈希 sha256 `a9419ca369ec363fa8f26601493db1ca156a0a6cb820f2b430465f0eb252bf2c`；摘要 evidence/summaries/prefs-gsthis-ev.txt 44 行纯 LF。
- 自检红一轮 4 笔全自身钉值读长缺陷（bb n 与期望串长度不配族四度先例）逐笔真字节修正；侦察期提取脚本笔误一笔（0x6f299a565 九位 hex 手滑越界·真站 0x6f29a565）＋0x6f296cdd thunk 边界精化（无 CC 填充打包区·R423 已知情形）。
- 纯取证零 crates（cargo 门不适用）；evidence_index_format 未跑（索引 token 零触碰）；全量未跑〔多窗口令〕。

## 时序与对账注记
续棒令收到时调度快照 HEAD 25a7f208（audio AUDIO-TAIL2-EV 轮 57·异台账零交集）；fetch 后 HEAD＝25a7f208 同点；班中他窗落库 b730477e（异台账）＝零交集；台账末节现读 R425 顺延取号 R426 零撞号；落库 blob 以 b730477e HEAD 真身重建（显式 --base）。并行窗（render/battle/audio 各域）全异台账零撞车。他窗在途件零触碰零代修零卷入。
