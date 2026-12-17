# DOTA-CINEGATE-EV17 任务记录（2026-12-18 深夜续棒·battle 台账 R492）

## 目标

调度续棒令：R491 沿留自判挑②③两件组合（深夜拆小批·③宿主即② FUN_6f1840e0 第二 caller 站·同域聚合）：②`FUN_6f184010`/`FUN_6f1840e0` 扩容原语对 own-body 逐句（196B＋371B·本轮可启）＋③`0x6f18478c` 第三包装域站宿主体。纯取证零码零 REA job（零桥 capstone＋PE 直读）。①两大体（FUN_6f182ef0/FUN_6f1830d0）缓启未取；④84 站全景未取；⑤⑥⑦未取。

## 开工对账

- fetch 后 HEAD=origin/main=1d1f0ad6（零前移）＝台账真身末节现读 R491（本窗 R491 落）＝取号 **R492** 零撞号。
- 面路由遵守：e0333/minimap 与 render 各面零触碰。
- 盘面陈旧基 M/未跟踪件全部零触碰；e0328 盘面＝HEAD（SAME）直追加；台账/tr-battle BLOBFILE 自 HEAD blob 真身构造（显式 --base 1d1f0ad6）。

## 证据 ID 与资源/REA 依赖

- 主体：docs/evidence/e0328.md（本刀增补十七节；R481 定谳④ extent/caller、R483 定谳⑤ 配对结构与 FUN_6f184650 tag 0x6fb817d0、R488 定谳② FUN_6f183f40 realloc 裁定既档引用）。
- join（引用不重证）：FUN_6f1844b0＝R481 定谳⑤②子对象拷贝既档（e0328 HEAD blob）；FUN_6f183f40 own-body＝R488 增补十四既档；FUN_6f1828a0＝R480 复钉既档。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a（探针 S0 门核符）。
- REA 桥：零 job（桥冷走零桥 capstone 通道）。

## 实现范围（定谳面）

1. **FUN_6f184010 own-body＝FUN_6f183f40 精确同构孪生＝realloc set-capacity 模板 0x40 版**（196B/76 ret 4 复验）：三路 realloc 语义完全同构（alloc+copy+free／真重分配 FUN_6f12062e／失败回退）；**体字节恰 8 处差**（clamp imm8 ×2＋三对 call rel32 站址位移伪差·thunk 目标级同）＝set-capacity 模板双实例＝R487「realloc 体」裁定直接推广。
2. **FUN_6f1840e0 own-body＝28B 记录数组 set-capacity·深拷贝精化**（371B/130 ret 4 复验）：收缩删除环（stride 28B·rec+8>2→free rec+0x10 子指针·tag 0x6fb7a270）；inline→堆＝alloc 28*ebx（**tag 0x6fb817ec 新钉**·0x6fb817 域族对合）＋逐记录深拷贝（头 8B 浅拷＋rec+0x10 区 20B 三清＋FUN_6f1844b0 子对象拷贝 join＋旧子指针 free）；堆→堆真重分配主路（tag 0x6fb817ec）失败回退；≤1 inline 特路＝**R481「扩容原语 B」记法精化＝desc 族 28B 记录域专用深拷贝 set-capacity**；caller E8 恰 2 复验。
3. **宿主 FUN_6f184750 extent 补钉＝28B 记录域 set-usage 体**（213B/82 ret 4·resize-to-absolute·子对象生命周期管理）：grow 块（FUN_6f1828a0≤9 版→FUN_6f1840e0 站 0x6f18478c 复验＝**R483「仅 grow 0x6f184330」第三站补钉＝记法勘正候选（历史节原文不回改）**）；扩展三清环；收缩释放环；caller E8 恰 2 {0x6f1800ae/0x6f1837fa}·E9 0·imm32 0。

## 未决项（沿留移交·R493 起）

①八站新宿主余量 ×2 own-body 逐句（FUN_6f182ef0/FUN_6f1830d0 大体对另批）②FUN_6f184750 两站宿主域 own-body（0x6f1800ae 邻域体/0x6f1837fa desc 族域体）③FUN_6f029dd0/FUN_6f02a6e0 余站宿主域（28/56 站全景）④死码候选运行期间接调用面＝unknown 维持 ⑤e0270 事实⑤勘正候选＝归 e0270 域窗 ⑥R483 记法勘正候选＝本刀已登记闭合 ⑦R478 沿留②③④原样。

## 验证结果（实际输出）

- `python -I evidence/parsers/probe_e0328_cinegate_ev17.py --write`：**138 PASS / 0 FAIL**（首跑零红）＝`--write` 双跑＋`--check` 复跑同哈希。
- 摘要 evidence/summaries/e0328-cinegate-ev17.txt＝2070B 纯 LF，sha256 `59efd3eef3eb1f7e704557b88c6836aeb51f0c61d8b9ced8da6d54d92b777fa7`。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 账目

- docs/evidence/e0328.md 增补十七节（盘面 w/lf 直追加·181352→187745B）
- .zcode/plans/battle-parity-ledger.md R492 节（BLOBFILE 自 HEAD blob 1d1f0ad6 真身纯 LF 构造·显式 --base·提交前重 fetch）
- docs/tracks/tr-battle.md 前沿行 R492 置顶·R491 降前序（BLOBFILE·动态锚 1:1 前插）
- evidence/parsers/probe_e0328_cinegate_ev17.py＋evidence/summaries/e0328-cinegate-ev17.txt 两新件
- EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；e0333/minimap/render/storm 面零触碰；他窗在途件零触碰零代修零卷入
- 工作件留 .local/dota-cinegate-ev14/ 不入仓

## 收班

R491 沿留②③就此闭合。落库即收班不自任接续（深夜拆小批照旧；额度紧）。
