# DOTA-CINEGATE-EV15 任务记录（2026-12-18 深夜续棒·battle 台账 R489）

## 目标

调度续棒令：R488 沿留自判挑②③两件组合（深夜拆小批·④扩容原语对 567B 体量留后批）：②`FUN_6f1856f0` own-body 逐句（285B/83 ret 8·B 实例宿主·R487 沿留③承继）＋③`FUN_6f1a21f0` 新宿主 own-body 逐句（265B/97 ret 8·R488 新归容宿主）。纯取证零码零 REA job（零桥 capstone＋PE 直读）。

## 开工对账

- fetch 后 HEAD=origin/main=a508aca8（零前移）＝台账真身末节现读 R488＝取号 **R489** 零撞号。
- 并行窗面路由遵守：e0333/minimap（FRAME-SCROLL2-EV 在办）与 render 各面零触碰。
- 盘面陈旧基 M（battle 台账/tr-battle 等共写档）＝他窗在途伪影零触碰；增量全部自 HEAD blob 构造（BLOBFILE·显式 --base a508aca8）。

## 证据 ID 与资源/REA 依赖

- 主体：docs/evidence/e0328.md（本刀增补十五节；R487 增补十三 FUN_6f1a2400 B 实例/FUN_6f150af0、R488 增补十四 FUN_6f150af0 own-body、R481 增补十 extent 族、R483 定谳⑤ 配对结构既档引用）。
- join（引用不重证）：docs/evidence/e0306.md（FUN_6f1a2f40 多命中选序体＋e0306 事实⑳旗位折算 bool）、docs/evidence/e0169.md（FUN_6f771125＝CRT __security_check_cookie）、R481 [0x6f950d8c] 1.0f 初值、e0134 FUN_6f719ab0 粒度缺省形对合、e0264/e0313（FUN_6f1856f0 调用面语境）。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a（探针 S0 门核符）。
- REA 桥：零 job（桥冷走零桥 capstone 通道）。

## 实现范围（定谳面）

1. **FUN_6f1856f0 own-body＝B 族候选采集+极值扫描+选序三路宿主**＝push -1 SEH 形＋cookie 守卫＋尾 FUN_6f771125；[esi+0x30] 柄零门→栈记录块三清→FUN_6f182ef0 采集主站（0x6f185769·ecx=[esi+0x30]+0x18·栈参含 flags&4）→bit4/5 门→FUN_6f1a2400 极值扫描（0x6f185783·push flags&0x10·站复验恰 1）→bit3 门→FUN_6f184010 保底扩容 1＋usage=1（站 0x6f1857b1∈R481 caller 恰 11 复验）→FUN_6f1a2f40 选序终站→尾 count>0x40 free 栈副本（B 族 inline 域 0x40 对合）。
2. **FUN_6f1a21f0 own-body＝极值 weight 阈值候选压实剔除体**＝count 零早退（输出走 [ebp+8] 栈参写回）；bool 方向参初值（R481 同款）；遍历一倒序环 stride 28B comiss 选择环＝极值 weight 内联展开（FUN_6f1a2300 内业同构·就地不调扫描体）→极值写回栈参；遍历二 ucomiss+lahf+test ah,0x44+jp 相等判别＝统计极值相等候选；不相等支＝FUN_6f150af0 末记录覆盖当前槽（swap-with-last）＋usage-1；inline grow 块（与 FUN_6f1a2300 结构同构·原语绑定不同）。
3. **第三容器族配对新钉**＝FUN_6f029dd0（57B/21 ret 4·grain 缺省体·pow2 工具族四实例 CMP 0x40 带 grain 回写·caller E8 恰 28）↔FUN_6f02a6e0（129B/52 ret 4·扩容原语·realloc 语义第三实例纯堆形·三 thunk 与 FUN_6f183f40 主路+回退完全同构·caller E8 恰 56）＝R483 配对结构第三实例。

## 未决项（沿留移交·R490 起）

①八站新宿主 ×5 own-body 逐句 ②FUN_6f184010/FUN_6f1840e0 扩容原语对 own-body 逐句（196B+371B 另批）③FUN_6f1842b0 第三同胞/0x6f1846xx 第三包装对 ④FUN_6f029dd0/FUN_6f02a6e0 余站宿主域（28/56 站全景）⑤包装体族死码候选六体运行期间接调用面＝unknown 维持 ⑥e0270 事实⑤勘正候选＝归 e0270 域窗 ⑦R478 沿留②③④原样。

## 验证结果（实际输出）

- `python -I evidence/parsers/probe_e0328_cinegate_ev15.py --write`：首跑 **107 PASS / 1 FAIL**（单红自身检查式＝capstone lahf 裸助记符渲染带尾空格＝裸 ret 同族坑四度；机器读数为准修正）→修正后 `--write` 双跑＋`--check` 复跑均 **108 PASS / 0 FAIL**。
- 摘要 evidence/summaries/e0328-cinegate-ev15.txt＝2054B 纯 LF，sha256 `0a540024af688638f2e479fdb7f9fae62081aab166b7bb6b676c4f6c982cc5c2`。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 账目

- docs/evidence/e0328.md 增补十五节（盘面 w/lf 直追加·167647→174876B）
- .zcode/plans/battle-parity-ledger.md R489 节（BLOBFILE 自 HEAD blob a508aca8 真身纯 LF 构造·显式 --base·提交前重 fetch）
- docs/tracks/tr-battle.md 前沿行 R489 置顶·R488 降前序（BLOBFILE·动态锚 1:1 前插）
- evidence/parsers/probe_e0328_cinegate_ev15.py＋evidence/summaries/e0328-cinegate-ev15.txt 两新件
- EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；e0333/minimap/render/storm 面零触碰；他窗在途件零触碰零代修零卷入
- 工作件留 .local/dota-cinegate-ev14/（recon 侦察件·增量构造件）不入仓

## 收班

R488 沿留②③就此闭合。落库即收班不自任接续（深夜拆小批照旧；额度紧）。
