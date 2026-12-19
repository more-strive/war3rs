# 任务记录：RENDER-Q2BAND-EV（render 台账取 R231·被接棒窗消费·对账核转窗）

- 日期：2026-12-19　窗型：render 线取证窗（调度派工·GLM-5.3-Flash·ZCode 派工体系窗）
- 调度基点：3709dd571（开工 fetch 后 HEAD==origin/main==3709dd571 一致）
- 收班时 HEAD：6866789aa（=origin/main；本窗基点上班中被接棒窗 RENDER-Q2BAND-EV2 2658f8d9f＋509d70072 消费）
- 结论先行：**本窗任务面（R229 沿留两件）已全数被接棒窗 RENDER-Q2BAND-EV2 消费闭合落库（render 台账 R231 节＋e0291.md 取证注记五）。本窗转对账核转：独立复算互证笔落本记录（单件收班·不占轮号·CARRY17 7b37d0834 先例），零共享档触碰，盘面取证件移 .local 存档不入仓。**

## 1. 目标（任务书原面）

render 台账第 229 轮沿留两件静态面（E-0291 域）：
- ①0x6f9449b0 cc-run 域窗：abs 0x6fbc6bc0 引用恰 4 站谱内非对齐域读站全形（cc 界分块带下界切体纪律＋非标序言族候选集含 56 8b 71 18 形）。
- ②五登记体子对象带业务名（kind 谱 {460=k4·4c0=k2·540=k1·5c0=k0·790=k3}）：铺五体 own-body 全形与子对象带业务名域。

## 2. 证据 ID 与资源依赖

- 既档引用：E-0291（R229 取证注记三·沿留出处）、E-0300（五体伪码级语义 L2537-2541/L2573/L3338-3341·增补八十四 R218 拆卸体同构形·e0223 stub 农场全景）、E-0301（四收集步体级伪码全解）、E-0265（q1=6bb0 基·场景管线全景·1aa530）、E-0053 事实⑧（0x6f1205ce=Storm!#403 free 正本·FF25 桩 disp32 直接 IAT 槽绝对 VA）、e0165（23B 数组删除小体同构）、E-0303（q1 带构 L302）。
- 零 REA job（零桥 capstone＋PE 直读）；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
- Game.dll sha256 动前实跑一致＝e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（探针 S0 门）。

## 3. 本窗独立侦察完成度（接棒前）

- 侦察件：.local/render-q2band-ev-r231/（recon.py/recon2.py/recon3.py/recon4.py/recon5.py/recon_all.py/recon_out.json/recon_out231.json/gen_probe.py/probe_render_q2band_ev231.py/render-q2band-ev231.txt——全部不入仓）。
- 探针：probe_render_q2band_ev231.py（PIN=builder gen_probe.py 自 recon_out231.json 机械注入零手抄）**126/126 全绿**＝--write 双跑＋--check 复跑同哈希 sha256 摘要 ab164354ac549ff57c15ca52ca61327d1a929fcc61eee1370f8d51f5b51c0431（3560B 纯 LF）·探针 ef06b7c94be3eedf8f48753a2b952776ca8be1f0bf4ad107a268130eee7b4a19（40408B）。生成期自检红三型全检查侧（BAND pin int 渲染、R12 站址谱查窄、R16 域读站寄存器形假设）——机器读数为准改检查零钉值改动。
- **面①定谳（本窗独立得出）**：0x6f9449b0＝CTransparentObject 全局带 typed-free 拆卸 stub 25B/9 ret_cc7（mov eax,[0x6fbc6bc0]; test; je→ret; push 0; push -2; push tag; push eax; call 0x6f1205ce; ret）；tag 机读 .?AUCTransparentObject@@（0x6fb803c8）＝q2 带业务名、0x6fb803ac .?AUCOpaqueLayer@@＝q1 带（0x6fbc6bb0）业务名；0x6f1205ce＝ff25c8e5946f FF25 桩（E-0053 事实⑧）；拆卸桩带 11 块（主簇 7＋散块 2＋扩窗 2）＋邻形空析构 thunk 0x6f944920；拆卸链三源（登记桩 0x6f004890/a0/b0 12B/4·init 表 idx 277/275/276·惰性站 0x6f133f2a/f66·本站 E8/E9 全零 dw 恰 1=0x6f0048b1）。
- **面②定谳（本窗独立得出）**：五体 own-body SEQ 全形（82B/35 ret_cc14·127B/44 ret_cc1·124B/43 ret_cc4·457B/143 ret_cc7·127B/43 ret_cc1＝R229 逐位对合）；kind 源站谱复验；callee 集合 e0301 对合＋5c0 慢路 {0x6f137830,0x6f139f90} 新登记；af0 callers E8 恰 5 复验；子对象带域读站机读对合（460=[ebx+0xa8]×[ebx+0xac] 0x24 步·条目门 [esi+0x20]；4c0=[esi+0xe8]×[esi+0xec]·条目+0x38 值站；540=[esi+0xdc]×[esi+0xe0] 0x68 步；790=[esi+0xf4]×[esi+0xf8] 0x164 步；5c0=[+0xc]×[+0x10]；四体共享 [esi+0x98]）。

## 4. 对账核转（本节核心）

班中 fetch（收班前）发现 HEAD 前移至 6866789aa：接棒窗 **RENDER-Q2BAND-EV2**（死窗接替窗）已把本窗同一任务面闭合落库：
- render 台账 **R231 节**（2658f8d9f·R230 沿留②③闭合）＋收班追续（509d70072）。
- docs/evidence/e0291.md **取证注记五**（节号顺延：R232/Q2PREC 窗先落库取证注记四·接棒窗保 R231 号）。
- docs/tracks/tr-render.md 前沿 R231 置顶＋EVIDENCE.md E-0291 行增补 token「带拆卸农场＋五登记体域闭（12-19 R231）」。

**接棒窗对前身的处置（其 R231 节对账段原文摘引）**：「sess_8ff24d11 现态 unknown/needs_attention（updatedAt 10:59 停滞·调度判死登记）＝其留盘 .local/render-q2band-ev-r231/（recon1-5/recon_all/recon_out.json/recon_out231.json·无探针无账目）＝源内嵌『勘正候选』类标签机械核零命中＝读数四族与本窗独立复算对合零漂移＝接棒互证笔（其读数仅作地图零采信）」——即：本窗（sess_8ff24d11）在 recon 长跑期被调度判死，接棒窗消费本窗留盘侦察件作地图（零采信·独立复算）完成落库。本窗实况＝recon 后继续完成探针 126/126 与摘要双跑同哈希，非死窗；按「范围已被并行窗消费」纪律不作二次落库，转核转。

### 4.1 独立复算互证对拍（本窗探针读数 vs R231 节落库读数·零漂移全对合）

| 读数 | 本窗（探针 PIN 机读） | R231 节（接棒窗落库） | 对合 |
|---|---|---|---|
| 0x6f9449b0 own-body | 25B/9 ret_cc7（iend 0x6f9449c9） | 25B/9 ret_cc7 | ✓ |
| 本站指令形 | mov eax,[0x6fbc6bc0];test;je;push 0;push -2;push tag;push eax;call 0x6f1205ce;ret | 同 | ✓ |
| q2 tag | 0x6fb803c8 .?AUCTransparentObject@@ | 同 | ✓ |
| q1 tag | 0x6fb803ac .?AUCOpaqueLayer@@（0x6f944990 同形） | 同 | ✓ |
| 0x6f1205ce | ff25c8e5946f（→IAT 槽 0x6f94e5c8） | 同＋file dword 0x80000193＝Storm!#403 按序号导入 | ✓（其超集） |
| 五体 META | 82B/35 ret_cc14·127B/44 ret_cc1·124B/43 ret_cc4·457B/143 ret_cc7·127B/43 ret_cc1 | 同（R229 逐位对合） | ✓ |
| kind 源站 | {0x6f137498 edx,4·0x6f13751e edx,2·0x6f13759a edx,1·0x6f137633 xor·0x6f1377ea edx,3} | 同 | ✓ |
| callee 集 | 460={af0,1aa530}·4c0={af0,1aa530,777cc0}·540={af0,1aa530,777d00}·790={af0,1aa530,777d80}·5c0={af0,1aa530,1387e0,137830,139f90} | 同 | ✓ |
| af0 census | E8 恰 5 {0x6f13749f/0x6f137524/0x6f1375a1/0x6f137637/0x6f1377f1}·E9/dw 全零 | 同 | ✓ |
| abs 0x6fbc6bc0 | dw 场址恰 4 {0x6f137b88/0x6f138212/0x6f139114/0x6f9449b1} | 同（insn 起点 0x6f137b86/0x6f138210/0x6f139112/0x6f9449b0） | ✓（坐标口径同站） |
| abs 0x6fbc6bb0 | dw 场址恰 3 {0x6f1376d7/0x6f1380b5/0x6f944991} | insn 起点 {0x6f1376d6/0x6f1380b3/0x6f944990} | ✓（同站·口径差 1/2） |
| q1 walker extent | [0x6f1380a0,0x6f138209) ret_cc7（361B） | 361B/117 ret_cc7 | ✓ |
| 登记桩 | 0x6f004890/a0/b0 12B/4·idx 277/275/276·E8/E9/dw 全零 | 同（连续三槽） | ✓ |
| 惰性站 | 0x6f133f2a push 0x6f944950／0x6f133f66 push 0x6f944930 | 同 | ✓ |
| 空析构 thunk | 0x6f944920 mov ecx,0x6fbc6a50; jmp 0x6f04d0e0 10B/2 | 同（thunk 绑定谱 920→6fbc6a50） | ✓ |
| 带基业务名 | q2=CTransparentObject 0x18 步／q1=COpaqueLayer 层记录带 | 同（其另钉 q1 0x14 步带构站级） | ✓（其超集） |

### 4.2 本窗增量读数（R231 节沿留未覆盖·登记供 R233 域窗引用·不入 evidence 谱）

1. **扩窗两块**（R231 沿留①「带向 7xx 延伸沿留」方向的具体读数）：0x6f944700 25B/9 读 [0x6fbc5488] tag '.I'；0x6f9447c0 25B/9 读 [0x6fbc6b3c] tag 0x6fb80048（串未读·新带基 0x6fbc6b3c 不在其槽/tag 谱）。
2. **散块两块**（其带盘点 [0x6f9448d0,0x6f9449e0) 窗外）：0x6f944a80 25B/9 读 [0x6fbda4f8] tag '.I'；0x6f944ad0 25B/9 读 [0x6fbda538] tag **'.?AUCHANNELINFO@@'**（其 tag 谱无 CHANNELINFO）。
3. **k0 第二 xor 站**：0x6f137647 xor edx,edx（其 C2 只钉 0x6f137633＝R229 EDX_PINS 口径）＝k0 体内快路/慢路两支各一 kind 清零站（本窗机读补钉·其读法销案笔已把附加键与 kind 两参分立，本站不与其结论冲突）。
4. 带表 11 块完整 start-abs-tag 三元组清单在本窗 recon_out231.json（.local 不入仓·R233 域窗可按本节读数直接复跑）。

### 4.3 未消费余项判定

- 任务面①②：全数闭合于 R231（含本窗未及的更深层：IAT 序号读数、附加键源站五站、caller 闭包五体 E8 各恰 1∈FUN_6f139190 259B/86、k0 繁路 q1 带生产方站级＋扩容 helper 对、惰性宿主 0x6f133f00 886B/224 全形、三迭代 helper extent、flush 复位站、e0301「第二参」读法销案站级双钉）。
- R231 沿留移交（R233 起·按需域窗）：①0x6f9448d0 前后带外延（7xx/a01/a71——本窗 4.2 增量①②恰为其 7xx/axx 段部分读数）②'.G' tag 语义③4870/48c0 池活构造源④三迭代 helper 体语义⑤q1 带消费 walker 0x6f1380a0 细体——**全部归 R233 域窗，本窗不自取**。
- 本窗任务书避雷清单各件零触碰（RENDER-Q2REC-W/BATTLE-CINEGATE-EV4/MENU-MAPLIST-EV/CINEWIRE-EV3 幻影 M/在飞件均未触碰——收班时盘面余件全为 battle CINEGATE 续棒窗在飞件与 sdbhost20 幻影 M）。

## 5. 实现范围

纯取证零码；crates 零触碰；零 REA job；零 War3.exe 启动/attach；零视觉判读；零 unicorn/执行台。落库面＝本任务记录单件（工作树形·对账核转笔）。evidence/parsers/probe_render_q2band_ev231.py 与 evidence/summaries/render-q2band-ev231.txt 两件**移入 .local/render-q2band-ev-r231/ 存档不入仓**（同面已由 q2band-ev2 谱闭合·避免谱内冗余·件可由 recon_out231.json＋gen_probe.py 再生成）。

## 6. 验证结果（只认实际输出）

- 本窗探针：`python -I evidence/parsers/probe_render_q2band_ev231.py --write` 双跑 EXIT=0（126/126·0 fail·摘要 3560B 纯 LF 同哈希）＋`--check` 复跑 EXIT=0 同哈希——**执行于本窗消费判定之前·读数已全数被 R231 独立复算对合互证**。
- 全量未跑（多窗口令）——纯文档单件收班无 cargo 面。
- evidence_index_format：本窗零 EVIDENCE.md 触碰·不适用（接棒窗已随其落库跑绿）。

## 7. 未决项

- 全部承 R231 沿留（R233 域窗五件·见 4.3）＋R232（Q2PREC）沿留归其窗。
- 本窗增量读数（4.2 四条）已在档（本记录）·供后续域窗按需引用，不另开 R 号。

## 8. 收班清单

- [x] 盘面本窗件归零（探针/摘要移 .local；git status 余件全他窗在飞零触碰）
- [x] 零共享档触碰（EVIDENCE.md/台账/tr-render/e0291.md 均不动）
- [x] 任务记录单件提交（本件）＋push
- [x] 调度检索锚：本窗为 sess_8ff24d11（被接棒窗 R231 节前身处置段登记·现复活核转收班）——后续调度勿再派 R231 面（已闭合）；R233 沿留五件归域窗派工。
