# 任务记录：SLOT-COLOR-EV 槽色域初始槽位推导取证窗（menu 台账 R402·R392 沿留②消费·纯取证零码·零 REA job 桥冷零桥）

日期：2026-12-15　模型：GLM-5.3-Flash　窗口身份：war3rs 主目录（main）取证窗

## 目标

消费 menu 台账 R392 沿留②（用户 QA 窗 STARTGATE-W 移交）＝「槽色域 pnum vs pnum−1 候选（DotA 近卫首槽蓝 vs 原版红）」裁定＝E-0287 消费注记三未决④「R132 `parse_map_lobby_meta` 初始槽位推导无体级证据（工程承载）」的**色域子项**取证；附带 R397 沿留③派色体 `FUN_6f281aa0` 体级顺带清账；R392 沿留③⑤照录核。

## 开工核与前窗现态

- 任务书引用基：menu 台账 R392 节（615a33c0·用户 QA STARTGATE-W）沿留移交②③⑤原文现读在案。
- 前窗 sess_ef97aecf ReadSession＝trusted scope 外不可达；本地会话列表（含 archived）无 STARTGATE。按死窗配方改落库验证：R392/R395/R397 三轮已在 git log（615a33c0/351268f0/716b1e28）＝已收班，接棒零冲突。
- git fetch 后 HEAD＝b461df07（LIST-ANCHOR-W4 修复笔）。盘面 M 六件（battle/worldrender 台账·e0223/e0317/e0333/tr-battle）＝他窗在途残留，零触碰零卷入。
- 基准哈希核验（certutil 引号参数形）：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 双符。

## 证据 ID 与查库

- 查库命中引用（不重证）：E-0109（9B 布局/`+0x74` 反查表/`FUN_6f286030`/ctor 24×0xc）、E-0165 事实①②③（`FUN_6f76e060` 五参/17 站普查/`FUN_6f1c3330`＝`*(game+0x58+i*4)`）、E-0223（`FUN_6f1ca1e0` 第二段 `[player+0x264]=i` 槽序号写站）、E-0250（`FUN_6f1ca1e0` 1265B CGameWar3 重置初始化体·players[12..15] 中立槽·FUN_6f282510 apply 1086B）、E-0287 增补 E 事实㉒（`FUN_6f282b40` REBUILD 活跃支 getter 表）、E-0212d15（`FUN_6f708620` w3i 域序转录）、e0321 消费注记六（R397 换队链·沿留③原文）。
- 空洞（本窗零桥补齐）：REBUILD 序言/尾段补读、值源五 getter 体级、活跃玩家收集器、色真源 +0x264 写法复读、反查表精确基、派色体体级。

## 语料/REA 依赖

- 语料：`testdata/DotA v6.83d.w3x`、`testdata/WarcraftIIIFrozenThrone`（war3.mpq `(8)Battleground.w3m`／War3x.mpq `(4)LostTemple.w3x`）——探针 `evidence/parsers/probe_slotcolor_w3i_pnum.py` 内存提取不落盘。
- REA：零 job（桥冷＝零桥 capstone 通道，先例 `evidence/parsers/zero_disasm_func.py`）；E8/E9 普查与字节扫描为本窗自写一次性片段（留盘 `.local/slotcolor-ev/` 思路、不入仓）。

## 定谳（详见 docs/evidence/e0287.md 增补 F）

1. **语料事实㉘**：`.w3i` 玩家号 fields_a[0]＝0 基（DotA v6.83d＝{1..5,7..11}·势力掩码 Sentinel=0xFFFFF07F／Scourge=0xF80；LostTemple={0..3}；Battleground={0..7}）＝pnum−1 候选 1 基前提反证。
2. **引擎事实㉙**：初始槽色真源链＝`FUN_6f282b40` 序言站 0x6f282b53→`FUN_6f282d40`（活跃玩家收集 state∈{0,1}＋观察者 5·容量门 [CGameState+0x44]）→GS+0x44 中继（压缩序）→`FUN_6f281b60`＝[GS+0x44+idx*4]→`FUN_6f1c3330`→槽对象 +0x264＝`FUN_6f1ca1e0` `[player+0x264]=i` 写站（E-0223 join）＝**0 基玩家号域＝w3i fields_a[0] 同域**。
3. **裁定**：槽色＝pnum（0 基玩家号），**pnum−1 否决**；DotA 近卫首槽蓝＝玩家 1→色 1、原版首槽红＝玩家 0→色 0 双案例一式对合；产品 `color: pnum.min(11)` 色值域定谳正确（零行为改动）。
4. **事实㉚**：`FUN_6f286d70`＝`[GS+0x74+color*4]=idx`；`FUN_6f286d50` 死代码（双通道负结论）；team＝[+0x278]（FUN_6f1c3390·E-0165「属主」读法并列）、race＝[+0x25c] &0xBF|bit6、handicap＝[+0x29c] float。
5. **事实㉛（R397 沿留③清账）**：`FUN_6f281aa0`＝首空闲色查找器（E8 恰 2 站＝观战回玩家臂＋占槽非自定义支）＝引擎观战回玩家色≠产品「保留目标槽自有色」＝差异登记（消费窗定夺）。
6. R392③（S6 网络槽门 FUN_6f30e890 产品面登记不承载）与 R392⑤（注记四沿留② CMenu 近屏底翻折体）照录核＝登记维持零改。

## 未决项（沿留移交 R403 起）

①CGameState 槽对象域的 w3i 装载写方（+0x264/+0x278/+0x25c/+0x29c 逐域站·FUN_6f1ca1e0 第一段哈希 [0x6fbb82bc] 装载链）＝初始槽位推导体上游余面；②GS+0x28 byte 位0/位1 写站（R397 沿留① 同域）；③[CGameWar3+0x54] 玩家计数装载站（16/24 界注）；④标准图 Open 槽行显示色（REBUILD 缺省支 0xc 后 UI 行显示域）；⑤会话建立请求链槽表传播段；＋R392 沿留①④原样照录（报障①确切点击序列／三支→串绑定转录读法）。

## 实现范围

纯取证零行为码：探针一件入仓＋摘要一件＋四共享档增量（e0287 增补 F／e0321 消费注记七／menu 台账 R402 节／tr-glue 前沿行 R402）＋本任务记录。反汇编工作件 15 件留盘 `.local/slotcolor-ev/` 不入仓。

## 验证结果

- 探针 `probe_slotcolor_w3i_pnum.py`：`--write` 后 `--check` **PASS**，内容 sha256 `0f70058bb7fd96ef8b2231f79085b4928c7330512e7d1770e0a14d61f1e26dfc` 双跑一致（摘要文件 sha256 `48d363bf…37ef`）。
- 基准哈希：War3.exe/Game.dll certutil 实跑双符（见上）。
- 纯取证零 crates（cargo 门不适用）；全量未跑〔多窗口令〕。
- 取证过程自纠：中段一轮字节扫描因节循环变量覆写致搜索窗错位＝「+0x44 直写零命中」等读数无效，已以元组快照模式重扫并得正解（0x6f282b53 站）；FUN_6f286d50 死代码判法扫描窗本就正确（双通道维持成立）。
