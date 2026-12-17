# DOTA-CINEGATE-EV18 任务记录（2026-12-18 深夜续棒·battle 台账 R493）

## 目标

调度续棒令：R492 沿留自判挑②＝FUN_6f184750 两站宿主域 own-body（0x6f1800ae 邻域体/0x6f1837fa desc 族域体·深夜拆小批）；③84 站全景不取；①两大体缓启未取；④⑤⑥⑦未取。纯取证零码零 REA job（零桥 capstone＋PE 直读）。

## 开工对账

- fetch 后 HEAD=origin/main=62b6c983＝台账真身末节现读 R492＝取号 **R493** 零撞号；构造期班中 RENDER-SKIRT19-EV 他窗落库 c24035ac（render R175·battle 台账零触）＝blob 全部自现 HEAD 真身重构造·显式 --base c24035ac。
- 面路由遵守：e0333/minimap 与 render 各面零触碰；盘面陈旧基 M/未跟踪件全部零触碰。

## 证据 ID 与资源/REA 依赖

- 主体：docs/evidence/e0328.md（本刀增补十八节；R492 定谳③站清单、R491 增补十六 FUN_6f1816d0、R481 FUN_6f184260/FUN_6f1844b0、R479 沿留③两站点名、R476 FUN_6f186590 既档引用）。
- join（引用不重证）：FUN_6f04d4f0＝e0210 read dword 既档；FUN_6f1816d0＝R491 增补十六既档；FUN_6f184260 模环＝R481 定谳⑤④既档；FUN_6f1844b0＝R481 定谳⑤②既档。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a（探针 S0 门核符）。
- REA 桥：零 job（桥冷走零桥 capstone 通道）。

## 实现范围（定谳面）

1. **FUN_6f180060 extent 补钉＝wire 流批量 28B 记录数组读入容器**（[0x6f180060,0x6f1800e9) 137B/59 裸 ret·0x6f180059..5f＝int3 填充非体）＝FUN_6f17ffa0 4B 版兄弟＝wire 数组字段装载模板 4B/28B 双实例：哨兵 0xffff0→FUN_6f04d4f0 前置读 count→越界标记早退防御→FUN_6f184750 set-usage（站 0x6f1800ae 复验）→逐记录环 FUN_6f1816d0（R491 既档 join·站 0x6f1800ca）；caller E8 恰 1 {0x6f181727·宿主未档沿留}·E9 0·imm32 0。
2. **tag getter 微桩 FUN_6f1837b0 extent 补钉**（6B/2＝`mov eax,0x6fb817ec; ret`）＝R492 新 tag getter＝同区 0x6f1837a0（0x6fb817d0 getter·R483）字节对合＝0x6fb817 域 tag 族双 getter。
3. **FUN_6f1837e0 extent 补钉＝序列层表推进/扩展体**（[0x6f1837e0,0x6f183882) 162B/63 裸 ret·push esi 非标序言＝cc 边界法判界）＝序列状态 {层 idx byte/层内计数/帧游标/层容量/层表基}＝R476 desc 族层表布局同域：层满门→FUN_6f184750 扩层（站 0x6f1837fa 复验）→层表倒序深拷贝环（FUN_6f1844b0 join）→帧游标模环（FUN_6f184260 同款 join）＋层 idx byte 环回→返当前帧记录指针；caller E8 恰 3 {0x6f18555b/0x6f186628∈FUN_6f186590 域复验/0x6f1868aa}＝**R479 沿留③两站既档点名兑现**。

## 未决项（沿留移交·R494 起）

①八站新宿主余量 ×2 own-body 逐句（FUN_6f182ef0/FUN_6f1830d0 大体对另批）②FUN_6f180060 唯一站宿主体（0x6f181727 域）③FUN_6f1837e0 三站宿主域（R479 沿留③域承继）④FUN_6f029dd0/FUN_6f02a6e0 余站宿主域（28/56 站全景）⑤死码候选运行期间接调用面＝unknown 维持 ⑥e0270 勘正＝归域窗 ⑦R478 原样。

## 验证结果（实际输出）

- `python -I evidence/parsers/probe_e0328_cinegate_ev18.py --write`：首跑 **86 PASS / 1 FAIL**（手抄条数 66/144→机器读数 59/137 勘正＝recon 起点误含 7 条 int3 填充）→修正后 `--write` 双跑＋`--check` 复跑均 **87 PASS / 0 FAIL**。
- 摘要 evidence/summaries/e0328-cinegate-ev18.txt＝1865B 纯 LF，sha256 `53a78669332c553659c6977b10d8fa889cf3e0528283d174e70bb17ac87ee57c`。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 账目

- docs/evidence/e0328.md 增补十八节（盘面 w/lf 直追加·187745→193207B）
- .zcode/plans/battle-parity-ledger.md R493 节（BLOBFILE 自 HEAD blob c24035ac 真身纯 LF 构造·显式 --base·提交前重 fetch）
- docs/tracks/tr-battle.md 前沿行 R493 置顶·R492 降前序（BLOBFILE·动态锚 1:1 前插）
- evidence/parsers/probe_e0328_cinegate_ev18.py＋evidence/summaries/e0328-cinegate-ev18.txt 两新件
- EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；e0333/minimap/render/storm 面零触碰；他窗在途件零触碰零代修零卷入
- 工作件留 .local/dota-cinegate-ev14/ 不入仓

## 收班

R492 沿留②就此闭合。落库即收班不自任接续（深夜拆小批照旧；额度紧）。
