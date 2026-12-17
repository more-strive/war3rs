# DOTA-CINEGATE-EV11 任务记录（2026-12-18·battle 台账 R483·续棒取证窗＝R481 沿留①②闭合＝包装体族五体全形＋配对结构定谳）

## 目标

续棒令（深夜拆小批·自判挑 1–2 件）：①FUN_6f1842b0 第三同胞 own-body（64B/30 同形）＋②0x6f1846xx 第三包装对 own-body（FUN_6f1846b0/FUN_6f184700 resize 型）＋顺带 FUN_6f182820 pow2 族第四实例钉。**撞号让号注记：班中 MINIMAP-FLIP-EV2 他窗先落库 R482（e0328 零交集·仅 e0333/台账/tr-battle）＝本刀改号 R483（先落库保号、后到让号）·e0328 盘面按 HEAD blob 幂等重建改号。**零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读。

## 查库（空洞判定）

- 四目标（0x6f1842b0/0x6f1846b0/0x6f184700/FUN_6f182820 own-body）全库仅 R481 本窗叙述提及＝空洞成立。

## 取证范围（探针五段）

1. **E1 FUN_6f1842b0 own-body＝grow 型第三同胞** [0x6f1842b0,0x6f1842f0) 64B/30 ret 8＝add esi,[edi+4] 增量形→[edi] 容量门→对齐旗门→**≤2 钳位门**→call FUN_6f182820（grain 站 0x6f1842cd）→div 取整环→call FUN_6f183f40（realloc 体·站 0x6f1842e5）；E8/E9/imm32 三通道静态零引用＝**死码候选**＝R481 沿留①闭合。
2. **E2 FUN_6f1846b0 own-body＝resize 型包装体** [0x6f1846b0,0x6f1846f9) 73B/36 ret 4＝**cmp esi,[edi+4] 绝对用量门（非增量）**→[edi] 总容量门→≤2 钳位→call FUN_6f182820（站 0x6f1846ce）→div 取整环（ecx 累形）→call FUN_6f183f40（站 0x6f1846eb）→**包装体尾写 [edi+4]=esi 用量**＝grow/resize 两形态语义分野；三通道零引用＝死码候选。
3. **E3 FUN_6f184700 own-body＝resize 型 0x40 域版** [0x6f184700,0x6f184749) 73B/36 ret 4＝同形（≤0x40 钳位/call FUN_6f182860 站 0x6f18471e R481 复钉/call FUN_6f184010 站 0x6f18473b/尾写用量）；三通道零引用＝死码候选＝resize 对闭合＝R481 沿留②闭合。
4. **E4 FUN_6f182820 own-body＝pow2 族第四实例** [0x6f182820,0x6f182852) 50B/20 ret 4＝CMP 0x40 版（与 FUN_6f182860 同构＝模板双实例）；caller E8 恰 6 {0x6f180005/0x6f181fda/0x6f182d58/0x6f1842cd/0x6f1846ce/0x6f1a23bc}。
5. **E5 配对结构定谳**＝primitive↔grain 实例绑定三族：FUN_6f183f40↔FUN_6f182820（grow 0x6f1842b0＋resize 0x6f1846b0）／FUN_6f184010↔FUN_6f182860（grow 0x6f1842f0＋resize 0x6f184700）／FUN_6f1840e0↔FUN_6f1828a0≤9 版（仅 grow 0x6f184330·无 resize 对）＝包装体族五体全形。

## 定谳

包装体族五体全形闭合＋grow/resize 两形态（grow=usage+delta·用量写在原语；resize=绝对用量·尾写 [edi+4] 在包装体）＋pow2 族四实例（0x6f182820/0x6f182860=0x40 版模板双实例·0x6f1828a0=9 版·0x6f361a00=0x40 菜单版）＝R481 沿留①②闭合；全族五包装体均死码候选（三通道静态零引用）。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0328_cinegate_ev11.py`：**54 PASS / 0 FAIL**（改号后复跑直通）。
- `--write` 双跑同哈希 sha256 `c0474b714a8aaf93f9dc576c1a29ef1da1fe657f28aa3f0700a95e6c463a7a46`（摘要 1524B 纯 LF 8 行）；`--check` PASS 54 FAIL 0。
- 自检红一轮全自身面（E2 extent 机器读数 73B 勘误手写 71B·ret 4 三字节尾算；摘要叙述同轮同步）。机器读数为准钉值修正两笔（断言＋摘要行）。
- 纯取证零 crates（cargo 门不适用）；全量不适用。

## 对账与取号

- fetch 后 HEAD=1831d238（台账末节现读 **R481**）＝初取 R482；构造期班中 MINIMAP-FLIP-EV2 他窗先落库 R482（a6bf3de3·e0328 零交集）＝**改号 R483**（先落库保号、后到让号）＝现读台账末节 R482＝取 R483 零撞号。
- crates/ 零触碰；e0333/minimap 零触碰；render/storm 面零触碰；他窗在途件零触碰；共享档增量走 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。

## 账目

docs/evidence/e0328.md（增补十一节·HEAD blob 幂等重建改号·153368B）＋battle 台账 R483 节＋docs/tracks/tr-battle.md（前沿行 R483 置顶）＋evidence/parsers/probe_e0328_cinegate_ev11.py＋evidence/summaries/e0328-cinegate-ev11.txt＋本记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝工作件留 .local/dota-cinegate-ev11/ 不入仓。
