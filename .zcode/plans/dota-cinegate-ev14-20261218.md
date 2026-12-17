# DOTA-CINEGATE-EV14 任务记录（2026-12-18 深夜·battle 台账 R488）

## 目标

R487 沿留自判挑②④两件组合（深夜拆小批）：②`FUN_6f150af0` own-body（candidate 记录取值族·双极值扫描体共同 callee）＋④`FUN_6f183f40`「realloc 体」角色名与 #401 alloc 语义裁定。纯取证零码零 REA job（零桥 capstone＋PE 直读）。本窗＝沿留①「重转录另窗」身份，但①五宿主体量过大，本刀只取②④两件，①留后续批次。

## 开工对账

- 前身窗 sess_92834825（CINEGATE 世系·标题陈旧为「DOTA-DEATHFLAG-W」）：ListSessions+ReadSession 核态＝idle·末次活动 2026-12-17T17:27:23Z（＝01:27+0800）＝R487 落库（b7bbf10b 01:26:44+0800）后 39 秒，产出已落库已推——零中途落库需接棒吸收。防复活撞车：本窗取号前现读台账真身末节 R487。
- fetch 后 HEAD=origin/main=04cf9ddd＝调度基点（零前移）。台账真身（HEAD blob）末节现读 R487＝取号 **R488** 零撞号。
- 并行窗 RENDER-SKIRT18-EV（sess_214310e0）在册＝render 台账/tr-render 零触碰；battle 台账两窗共写风险＝本窗 BLOBFILE 显式 --base＋提交前重 fetch 兜底。
- 盘面归属不明件零触碰：工作树 M（陈旧基·BLOBFILE 不回写工作树伪影，含 battle 台账/tr-battle 两件本窗共写档——增量全部自 HEAD blob 构造）、未跟踪件 `main`、`.zcode/plans/cmdbar-applier-ev-r474-20261217.md`＋`evidence/parsers/probe_cmdbar_applier_r474.py`＋`evidence/summaries/cmdbar-applier-r474.txt` 三件（他窗/死窗残留·零认领）、`.local/dota-cinegate-ev*` 系列死窗留盘件（零触碰）。

## 证据 ID 与资源/REA 依赖

- 主体：docs/evidence/e0328.md（本刀增补十四节；EV13 增补十三 FUN_6f150af0 新钉、EV10 增补十 FUN_6f183f40 extent＋摘要形、EV6 定谳④ FUN_6f182ce0 新钉既档引用）。
- join（引用不重证）：evidence/summaries/battle-reserve-ev.txt（R466 FUN_6f12062e＝Storm 重分配）、docs/evidence/e0053.md（事实⑧ 0x6f1205ce=Storm!#403 free／0x6f120628=#401 alloc）。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a（探针 S0 门核符）。
- REA 桥：零 job（桥冷走零桥 capstone 通道）。

## 实现范围（定谳面）

1. **FUN_6f150af0 own-body＝末记录指针取值原语（top/back）**＝[0x6f150af0,0x6f150b04) 20B/9 条双出口裸 ret＝ecx={count=[+4],array=[+8]}：count==0→NULL／&array[count-1]（4B 元素）。caller E8 恰 6·E9 恰 0·imm32 恰 0，四站宿主归容（FUN_6f182ce0 526B/195 ret 0x10·FUN_6f182ef0 465B/173 ret 0x10·FUN_6f1830d0 440B/166 ret 0x10·FUN_6f1a21f0 新宿主 extent 补钉 265B/97 ret 8）；twin 站消费形同构＝取末记录首 dword＝「candidate 记录取值族」精化为末记录 top 取值。
2. **FUN_6f183f40 own-body 逐句裁定＝「realloc 体」称谓成立**（R487 注记窄读精化·历史节原文不回改）＝196B/76 条 ret 4 三路 realloc 语义容器 set-capacity（四域 {capacity/usage/array/inline=[esi+0xc]}·保留 min(旧用量,新计数) 4B 元素）：堆→堆主路＝Storm 重分配 FUN_6f12062e（R466 既档）失败回退 #401 alloc＋拷贝＋#403 free 同路；≤2 收缩 inline 路。R481/R487「堆原语实为 #401 alloc＝分配非重分配」＝窄读（漏 FUN_6f12062e 主路站）。

## 未决项（沿留移交·R489 起）

①八站新宿主 ×5 own-body 逐句（FUN_6f182ef0/FUN_6f1830d0 extent 本刀复验；余三体 extent 未档）②FUN_6f1856f0 own-body 逐句（285B/83 ret 8·B 实例宿主·R487 沿留③承继）③FUN_6f1a21f0 新宿主 own-body（265B/97 ret 8）④FUN_6f184010/FUN_6f1840e0 扩容原语对 own-body 逐句 ⑤包装体族死码候选六体运行期间接调用面＝unknown 维持（零桥不可决）⑥e0270 事实⑤勘正候选＝归 e0270 域窗裁定 ⑦R478 沿留②③④原样。

## 验证结果（实际输出）

- `python -I evidence/parsers/probe_e0328_cinegate_ev14.py --write`：首跑 **74 PASS / 3 FAIL**（三红全自身检查式＝capstone 裸 ret 渲染带尾空格·EV7 同款坑三度；机器读数为准修正期望值）→修正后 `--write` 双跑＋`--check` 复跑均 **77 PASS / 0 FAIL**。
- 摘要 evidence/summaries/e0328-cinegate-ev14.txt＝1536B 纯 LF，sha256 `fd4eff01ea6380ecf387f6c6523467bb4dce535ae3b0d2ea23746f2268c5a4ae`。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 账目

- docs/evidence/e0328.md 增补十四节（盘面 w/lf 直追加·161968→167647B）
- .zcode/plans/battle-parity-ledger.md R488 节（BLOBFILE 自 HEAD blob 04cf9ddd 真身纯 LF 构造·显式 --base·提交前重 fetch）
- docs/tracks/tr-battle.md 前沿行 R488 置顶·R487 降前序（BLOBFILE·动态锚 1:1 前插）
- evidence/parsers/probe_e0328_cinegate_ev14.py＋evidence/summaries/e0328-cinegate-ev14.txt 两新件
- EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；e0333/minimap/render/storm 面零触碰；他窗在途件零触碰零代修零卷入
- 工作件留 .local/dota-cinegate-ev14/（recon 侦察件·增量构造件）不入仓

## 收班

R487 沿留②④就此闭合。落库即收班不自任接续（深夜拆小批照旧；额度紧）。
