# HUD-EV3 取证窗任务记录（2026-12-06；对局线；纯取证零行为码）

## 目标

给「对局 HUD 屏上发射」补证据前置：Q1 格式文本写站 FUN_6f0c1020 契约（必取）、Q2 资源条建帧体 FUN_6f397b60 建帧契约（必取）、Q3 tooltip 帧本体（必取）、Q4 小地图 FUN_6f0d2370 转录、Q5–Q9 取到哪算哪。零 REA job、零 War3.exe 启动/attach、零 `crates/` 行为码。任务书＝`.zcode/plans/parallel-development-prompts-20261205c.md`「预备任务书 › HUD-EV3」。

## 开工核对

- HEAD：开工 93328b11（任务书口径）→收班时 HEAD 前移至 e896d34f（SPLAT-EV 28d6a41b＋账目补丁 e896d34f——世界渲染线，与本窗文件面零交集；其预占 E-0337 未用，本窗零新 E-ID 不占号）。BOOLEXPR-3 写码窗在途（`crates/war3/src/script_runtime/**` 等盘面在途件，只读不碰）。台账末节开工时 R116，收班追加 R117（追加前重读末节＝R116 核定）。
- Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 复算 match（双探针逐跑断言）。
- `uc_emu32 --selftest` 10/10 开工先过。
- 查库先行：e0333.md 全文＋e0255/e0111/e0168/e0209/e0194/e0222＋六份 e0333 摘要与十二支既有探针（引用不重取；E-0255 增补C「0x6f993f28=模板 vt」旧读在本窗被字节级勘正，见下）。

## 证据 ID 与产出

- 本班零新 E-ID；增补落 E-0255（Q1）与 E-0333（Q2–Q8）文末「增补（HUD-EV3）」节。
- 探针：`evidence/parsers/probe_e0333d_hud_ev3_static.py`（**197/197**：27 整函数钉＋50 站位引证＋21 串钉＋28 浮点/种子＋虚表 10＋调用站普查 9＋ResourceBar.fdf 语料 15）＋`probe_e0333d_hud_ev3_emu.py`（**57/57**：FUN_6f0c1020 五向量 15 断言＋tooltip 行集链七向量 42 断言）。
- 摘要：`evidence/summaries/e0333d-hud-ev3-static.txt`（15964B）＋`e0333d-hud-ev3-emu.txt`（3722B）——`--write` 双跑同 sha256、`--check` 逐字节一致。
- 语料：ResourceBar.fdf（War3Patch 生效档 1584B sha `88a62703a9a8a023`）解出并逐字节钉（SIMPLEFRAME 顶层＋String 四声明继承 ResourceBarTextTemplate Font "MasterFont",0.01＋TextLength 8）。

## 各问结论（详见两增补节）

- **Q1（E-0255 增补）**：FUN_6f0c1020 全体 64 条逐句（首字节清旧缓冲→+0xa4/+0xa8 清零→NULL/空串短路→TextLength 界拷（SStrCopy #501，NUL 截断——emu 修正静态预读「读越界续段」）→超长 free+intern 重排→适配路拷 len+1→+0xa0 释放→6f0bd630(0) 重排队）；**接收者＝CSimpleRender（vt 0x6f95ce00）**；**四 HUD 文本帧＝ResourceBar.fdf `String` 语句**——E-0255 增补C「0x6f993f28=模板 vt、零 FDF 帧名」勘正为按名解析（该址是串 "ResourceBarGoldText"）；与 CTextFrame FUN_6f0aa130 SetViewText 分工＝String 语句 vs Frame "TEXT" 两族。emu §1 五向量。
- **Q2（E-0333 增补）**：建帧契约全录——ctor `[bar+0x160]`=0x10B 处理器（FUN_6f383d10）；四盖 `[bar+0x134..0x140]`（0x130B CResourceCover，几何 0.01875/0.071875，锚 slot2↔`[bar+0x124+4i]` 文本帧 id2，FUN_6f3b4720 四站 (5,6,[bar+0x160])）；四文本帧 `[bar+0x124..0x130]`＝String 帧名按名解析；FPS `[bar+0x148]`/mem `[bar+0x14c]`（0xc4B，色 0xc0ffff40，锚 y=−0.0625，x=−0.4169999957084656/−0.36125001311302185）；`[bar+0x144]`=0 布防旗清零（armed 写方沿留）。
- **Q3（E-0333 增补）**：tooltip 帧本体全录——惰取 `[CGameUI+0x1cc]`（0x188B，ctor FUN_6f384d50，**定位＝固定锚 slot8↔[CGameUI+0x428] slot8 y=0.1625**，构建体无锚写）；CToolTipWar3 vt 0x6f98f364/基 0x6f98f2e4；三渲染 +0x128/+0x12c/+0x180（ToolTipName 白/ToolTipDesc 灰 0xff919090/ToolTipDesc 白）＋四成本渲染 +0x130+4i（ToolTipCost 金 0xfffed312）＋四图标 +0x140+4i（名表 0x6f98e2a0=ToolTipMana/Gold/Lumber/SupplyIcon）＋背景 [tip+0xcc]（ToolTipBorder/ToolTipBackground）；**行集链 FUN_6f3b3f40→6f3b3de0→vt+0x6c=6f3bc700 逐句**（行1 NULL 全跳；vt+0x78 清行3 旗；成本 k→渲染[k−1]+旗[+0x164+4k]；vt+0x6c 终局布局＝**动态配对定谳**：旗 +1 槽偏移×跳过路径游标驻留⇒图标 i 严格同渲染 i，显示正确——静态「槽位错位」疑虑被 emu 推翻）；宽/高重算式＋[tip+0x178]=1；显隐门（+0x90/+0x94）＋处理器 FUN_6f3a7400（偏好 0x2a/观察者门/进入→构建/离开→隐藏）emu 四例。**emu §2 七向量（42 断言）**。
- **Q4（E-0333 增补）**：FUN_6f0d2370 全录 308 条（与 e0333a 在档钉同条数）——门=|h−1.0|<2^-23；近路七单位立方方向种子（v6=v5 复写）；远路 t1/t2=∓b/(a±1.0) 两方锥八顶点；变换 ctx（6f0d0a80/6f1ab770/6f1ad1e0/6f1ad3f0）与 FUN_6f1abb40 逐式沿留。
- **Q5/Q6（未动）**：Draw 调用序执行台、地形图/单位点/遮罩管线、事件 u,v 产生方与派发者——沿留维持。
- **Q7（E-0333 增补）**：肖像条刷新门五连判（`[+0x260]≠0` 首 gate→wrapper→解析→'lga+'→[obj+0x20]）＋懒建（CPortraitButton.cpp:0x1b1，0xc4B）＋缓存对 +0x248/24c、+0x250/254＋宽限 0.078125 置空＋HP/MP 色渐变常数族（0.6/0.5/255/2/0.3/0.8 位型全钉）。
- **Q8（E-0333 增补）**：`[肖像+0x260]`＝装载期当前 wrapper 指针；写站恰一站 0x6f3afd4d∈FUN_6f3afd10（装载编排体：清肖像→外观路径→装载链→FUN_6f3afc70→**[+0x260]=wrapper**→模型帧→0x50068 事件）；SetUnit 忙门＝装载中；清零写方沿留。变体查询 FUN_6f57b710＝2 条常量体 `mov eax,0x41556e50; ret`（标签）；真解析＝FUN_6f46f440(标签)。
- **Q9（未动）**：E-0209 沿留③④与 INFO/WOOD 语料对读——时间盒未及，沿留维持。

## 未决（移交）

增补节「未决」八条：①u,v 产生方与派发者；②Draw 执行台与三段管线；③小地图变换 ctx 与 FUN_6f1abb40 逐式；④FUN_6f46f440(0x41556e50) 逐式；⑤[+0x260] 清零写方；⑥[bar+0x144] armed 写方；⑦E-0209 沿留③④等旧项维持；⑧tooltip 成本实参调用方语义。下一窗入口＝写码窗「HUD 屏上发射」（本窗交付三类契约：帧建序/字段偏移/文本写站，全部带地址＋字节站出处）。

## 坑实录（本窗自纠）

1. **调试期 site hook 改变执行流**：uc_emu32 的 site hook「跳过被替换的指令段」——挂 0x6f3bc770 循环头做观察时替换了 `cmp` 指令，制造了「g1 缓冲被腐蚀」假象（正式探针零 site hook；调试钩已全部清除）。
2. **`_emit_data` 游标不推进**：初版高度桩数据槽全部落在同一地址且随后撞进代码区——修为独立数据区＋独立游标后 V1 全绿。
3. **wsprintf 是 CDECL**：Storm #578 thunk 桩首版按 stdcall 弹 4 参（argc=4）——ESP 超前 16 字节，后续被调方 callee-save push 撞进 [ebp−0x24] 栈缓冲（把调用方 ESI＝渲染指针写进 buf32），制造「strcopy 源内容=指针字节」假象；写监视钩证明 lineset 全程零仿真写命中缓冲后才定位到桩层。修为 `return (0, buf)`（只撤返回地址）后 V2 全绿。**教训：Storm 序数不都是 stdcall——CRT 转发类（wsprintf/memcpy）按 CDECL argc=0。**
4. 静态「写方/shower 槽位错位」张力（成本 k→旗 +0x164+4k 而 shower 旗游标 +0x164 起）：静态两读看似差一槽，emu 单步（eax/esi 游标逐迭代）定谳＝跳过路径 `je 0x6f3bc7b1` 不推进 esi——武装旗按序消耗 (icon,render) 对，**显示配对正确**。读 asm 得出的「错位」结论在 emu 面前撤回——立规「负结论两通道」再添一例。

## 验证

- 双探针裸跑＋`--write` 双跑同 sha256＋`--check` 逐字节一致（static 197/197、emu 57/57）。
- `cargo test -p war3 --test evidence_index_format`：隔离树跑（git archive HEAD e896d34f＋本窗 blob/文件叠置、独立 CARGO_TARGET_DIR、testdata Junction），结果见「收班」节回填。主树未跑（BOOLEXPR-3 在途 `crates/` 改动，多窗口令＋任务书「主目录编不过改隔离树」条款）。
- **全量未跑（多窗口令 2026-12-05）**——本窗零 `crates/` 触碰。
- 零 REA job、零 War3.exe 启动/attach。

## 收班（提交后动作回填区）

- 提交号：主提交 **996be9e1**（ecad 前缀 996be9e1ecad0d0d0939aaf65c7abdb58cc8f9a1），files changed=**10** 回读核对：e0255/e0333 增补节（+10/+38 行）／EVIDENCE 两行增补 token（PATH=BLOBFILE，4±）／TRACKS 三处（PATH=BLOBFILE，6±）／台账 R117 节（+3）／任务记录（+54）／双探针（697+492 行）／双摘要（66+215 行）；零卷入他窗件（BOOLEXPR-3 的 `crates/script_runtime/**` 在途件与 MENU-EV3 的 e0262/e0310/native_ledger 均未入）。
- evidence_index_format：**隔离树（git archive e896d34f＋本窗 10 件叠置、独立 CARGO_TARGET_DIR、testdata junction）5 passed / 0 failed**；主树未跑（BOOLEXPR-3 在途 `crates/` 改动）。
- BLOBFILE 盘面回齐：EVIDENCE.md/TRACKS.md disk==blob True/True（SKIP-WORKTREE-SYNC 无残留）。
- 隔离树清理： Junction 未建（archive 自带 testdata 真目录，经验证可读后直接使用）；收班后整树 rm（可再生）。
- 双探针/双摘要最终态：static 197/197、emu 57/57，`--write` 双跑同 sha256、`--check` 一致（提交前复核）。
- TRACKS 行写法账目补丁（编排窗核账指出）：R117 段原误以自创记号 ☢ 置于 P2 之前——补丁 **101859f6**（101859f65e83）按 e896d34f 版同行惯例改形「P2  ⓪ R117 …（整句不变）；⓪ R116 …」，去 ☢（改后全文 0 次）、其余一字不动；索引行与前沿句行不动；PATH=BLOBFILE 一笔。
