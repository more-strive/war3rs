# DOTA-CINEGATE-EV13 任务记录（2026-12-18·battle 台账 R487·续棒取证窗＝R485 沿留④闭合＋⑤销案对账）

## 目标

续棒令（深夜拆小批·自判挑 1–2 件）：④FUN_6f1a2400 孪生与 FUN_6f1a2300 语义分野＋⑤Storm 堆族 thunk 序谱销案对账（③八站新宿主 ×5 逐句＝重转录沿留不自取）。**撞号让号注记：构造期班中 FRAME-SCROLL-EV 他窗先落库 R486（e0328 零交集）＝本刀改号 R487（先落库保号、后到让号）·e0328 盘面按 HEAD blob 幂等重建改号。**零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读。

## 查库（空洞判定）

- ④FUN_6f1a2400 own-body 分野面：全库仅 R485 叙述提及＝空洞成立。
- ⑤0x6f1205ce/0x6f120628：**e0053 事实⑧既档**（FF 25 桩 disp32＝IAT 槽绝对 VA·Ghidra 互证：0x6f1205ce＝Storm!#403 free／0x6f120628＝#401 alloc）＝**销案（引用不重证）**＝仅对账 join＋FF25 字节机读复验。

## 取证范围（探针两段）

1. **E1 孪生分野定谳**＝FUN_6f1a2400/FUN_6f1a2300 同极值 weight 扫描算法双实例各绑容器族（246B/93 ret 8 双体·体字节仅 5 处差＝grain call rel32/clamp imm8/primitive call rel32 三件套）：A（caller E8 恰 1 {0x6f1866d1∈FUN_6f186590}）＝clamp 2＋grain FUN_6f182820＋primitive FUN_6f183f40；B（caller E8 恰 1 {0x6f185783∈FUN_6f1856f0 285B/83 ret 8·push -1 SEH 形}）＝clamp 0x40＋grain FUN_6f182860＋primitive FUN_6f184010＝与 R483 primitive↔grain 族绑定对合＝**inline grow 块**（非包装体调用·站 0x6f1a23b4..0x6f1a23db/0x6f1a24b4..0x6f1a24db）＋尾写 [edi+4]；共同 callee FUN_6f150af0（双体同站 0x6f1a239a/0x6f1a249a·新钉 candidate 记录取值族）＝R485 沿留④闭合。
2. **E2 ⑤销案对账**＝e0053 事实⑧既档 join（HEAD blob 文件断言）＋FF25 thunk 字节机读（0x6f1205ce＝`ff 25 c8 e5 94 6f`→IAT 0x6f94e5c8／0x6f120628＝`ff 25 78 e6 94 6f`→IAT 0x6f94e678）＝引用不重证＝销案。

## 定谳

④孪生＝同算法双实例各绑容器族（A/B 三件套 clamp/grain/primitive 机器读数全钉＋caller 双站宿主）＝R485 沿留④闭合；⑤销案＝e0053 既档 join＋机读复验。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0328_cinegate_ev13.py`：**25 PASS / 0 FAIL**（首跑零红）。
- `--write` 双跑同哈希 sha256 `3c636fb20a1a9a0e5862d404e373ef2600e667fd18ba7c46624d73fdc727083d`（摘要 871B 纯 LF 5 行）；`--check` PASS 25 FAIL 0。
- 机器读数为准钉值零改动。纯取证零 crates（cargo 门不适用）；全量不适用。

## 对账与取号

- fetch 后 HEAD=ca32ff27（台账末节现读 **R485**）＝初取 R486；构造期班中 FRAME-SCROLL-EV 他窗先落库 R486（fdfa72aa·e0328 零交集）＝**改号 R487**＝现读台账末节 R486＝取 R487 零撞号。
- crates/ 零触碰；e0333/minimap 零触碰；render/storm 面零触碰；他窗在途件零触碰；共享档增量走 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。

## 账目

docs/evidence/e0328.md（增补十三节·盘面 w/lf 直追加）＋battle 台账 R487 节＋docs/tracks/tr-battle.md（前沿行 R487 置顶）＋evidence/parsers/probe_e0328_cinegate_ev13.py＋evidence/summaries/e0328-cinegate-ev13.txt＋本记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝工作件留 .local/dota-cinegate-ev13/ 不入仓。
