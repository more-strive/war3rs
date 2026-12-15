# CTARGET-TAIL-EV 任务记录（battle 台账 R398·2026-12-16）

## 目标

消费 battle 台账 R396 沿留移交（R397 起）第 ①③④ 件（纯取证零码）：
- ③ 0xa0010 UnitOrderBasic 发送体（0x6f69ffa0→FUN_6f699f10）caller 面与 ret 4 调用清理语义；
- ④ FUN_6f33d980（门体）/FUN_6f677e90（提交原语域）业务名；
- ① CGhostImage（'+wgh'）字段业务名全表（类布局专项）；
- 顺带② FUN_6f2735e0（1453B）全转录（容量允许时）。

## 开工对账

- git fetch 后 HEAD＝d53d6c90（TIMER-CLAMP-W R397 已推＝调度基点 81d5ae21 之后）；origin/main 同点。
- 台账真身末节现读 R397（盘面陈旧基末节 R380＝BLOBFILE 不回写工作树形态）→顺延取 **R398**。
- 近 36h git log 按 CTARGET-TAIL/CGhostImage/0xa0010/6f33d980 扫描零命中＝任务面未被消费。
- 前棒 sess_adf9e304（CTARGET-NAMES-EV）ListSessions＝idle 已收班零在途产出（R395/R396 已落库推送 7b33c0a4）；另两前棒 sess_6c4a5d5a（R394）/sess_fc12b57e（R393）亦 idle；无他窗挂本面。
- 基准哈希双符：Game.dll e04d1716…0c3a／War3.exe 487622df…5e0f2（sha256sum 实跑一致）。
- REA 桥 --status＝驱动未运行（队列 16 项含 status 探针文件）＝走零桥 capstone 通道（与前两棒同口径），零 REA job。

## 证据 ID 与资源依赖

- 消费在库：E-0210（0xa0010 码名）、E-0094①（CControl fire 三层）、E-0279（'hgw+'/'u3w+' 4CC、[ecx+0x2c] 模型、word[ecx+0x48]&0xff 槽号、FUN_6f33bcb0 ack 族 6 调用方）、E-0300（vt 0x6fa50c78 slot24 克隆链 [ +0x44]）、e0313（'+wgh' 域三站、三路分流、FUN_6f1fdaa0/FUN_6f1b9690 用途）、E-0340（CUnit vt+0x13c 死亡位取值器）、R119（CUnit +0x280 旗字）、WSIM-EV17④（CUnit 主表 118 槽）、e0260 dump（FUN_6f677e90 伪码四全局）、e0262 L160/L169（提交原语语境）、PAGEBIND-FIRE-EV M2（0x6f056af0 CControl 注册原语）、E-0245 §33/R397（FUN_6f02fbf0 is-a 门族）。
- 本刀新增：零桥真字节直读（探针 evidence/parsers/probe_ctarget_tail_ev.py·134 断言）＋摘要 evidence/summaries/ctarget-tail-ev-20261216.txt。
- 登记：docs/evidence/e0213.md 增补 CTARGET-TAIL-EV R398 段（BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）。

## 定谳摘要（全文见 e0213 增补段）

1. **③**：发送体 E8 恰 1 站 0x6f3ae52a∈FUN_6f3ae4e0（52B·ret 0x10）＝订单 flags 位组装薄包装；ret 4＝stdcall callee 自清 1 栈参（caller 尾无 add esp 字节实证）；发送核 FUN_6f699f10 恰 1 站＝专属。
2. **④**：FUN_6f33d980（67B）＝ack 语音全局节流门（[0x6fbe5efc] 哨兵→[0x6fbe5ef4] 桶链→KERNEL32!GetTickCount≤[节点+0x18]→门关·E8 恰 6 站全在 0x6f673xxx 带）；FUN_6f677e90（41B）＝点击会话节流状态复位原语（E8 恰 8 站）；FUN_6f66b440（6B）＝轮转计数自增原语；三后缀支 FUN_6f6736a0 Pissed／FUN_6f673710 Ready／FUN_6f673770 What＝FUN_6f33bcb0 后缀表全带对合；点击确认总装体尾段（句柄对哨兵缓存＋连续点击计数）；四全局写读方封闭普查（6/3/3/3 站）；FUN_6f67a720＝'lga+' AGILE 记录取值体。
3. **①**：ctor FUN_6f6bc900（209B）全形（基构造双 call→基 vt 0x6f950bd0→换装 0x6fa50c78 全引擎唯一安装站→字段带 +0xc..+0x60）；vt 全 26 槽逐值（+0x68 尾）；特征槽 slot7/13/17/22/24/25 逐一定谳（slot25=折叠清零带中段伪影死槽标注）；双借出体同构异型＝FUN_6f1fdaa0（CAgentPtr<CGhostImage>）vs FUN_6f1b9690（CAgentPtr<CUnit>）模板双实例。
4. **勘误候选（域归属混淆·登记不翻原文）**：R395 沿留③所列 vt+0xf0/+0x100/+0x13c/+0x190 与 [+0x60]/[+0x280]/[+0x20] 位面＝CUnit 域（非 CGhostImage）；唯 word[+0x48] bit10/bit8 确属 CGhostImage；判据＝CGhostImage vt 26 槽 +0x68 尾与 ctor 布局 +0x60 尾均无这些槽位。
5. **顺带②**：骨架级三钉复核绿；1453B 全转录沿留（容量受限）。

## 未决项（沿留移交 R399 起）

① 点击确认总装体宿主起点与全形（异形序言区段·六 callee 业务名 FUN_6f35df10/FUN_6f359940/FUN_6f66e310/FUN_6f66ecd0/FUN_6f33b410/FUN_6f33b330）；② 0x6f043ff0 与 0x6f055c90 业务名；③ CGhostImage slot8/9/10/14/15/16/18/19/23 九槽体级；④ 0x6f98b2ec 次级接口全表＋[0x6fbed398] 业务名；⑤ FUN_6f2735e0 1453B 全转录；⑥ CUnit slot25（0x6f6688d0）与 slot60/64/100 三体业务名；⑦ R394 沿留③键码（运行期）·能力链余项·R393 ③④⑤⑥⑦ 照录。

## 实现范围

纯取证零码：探针＋摘要＋e0213 增补段＋台账 R398 节＋tr-battle 前沿行 R398＋任务记录。crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入；工作件（recon1..6.py 与账目拼接文本）留 .local/ctarget-tail-ev/ 不入仓。

## 验证结果（实际输出）

- 探针 `python -I evidence/parsers/probe_ctarget_tail_ev.py`：**PASS=134 FAIL=0**（首跑 115/18、二跑 128/6、三跑 134/0——24 笔红全自身钉值缺陷：长度差/站址差 1/slot17 rel 读位与尾跳手算差位/FUN_6f1fdaa0 站址多写一个 a/slot25 区读位/imm32 操作数位混淆，逐笔对照真字节修正＝「自检红先核自己钉值」先例续证）。
- `--write` 双跑同哈希：`5648cfc7e5efbc7469dba3ed48fab468cb14eb9df37a9740c0ba102f6a3122fd`；`--check` same=True。
- 纯取证零 crates＝cargo 门不适用；**全量未跑（多窗口令）**。

---

# CTARGET-TAIL-EV2 续棒追记（battle 台账 R400·2026-12-16）

## 目标（续棒注记顺延）

续棒注记所引 e0257 残面（写站 152 站去噪＋0xa9/0xaa 命名标签）**查库核销＝已闭**（e0340.md L1「契约闭合 2026-12-12 BATTLE-NATIVE-EV」＋L23「152/152 全解」＋0xa9/0xaa=E-0309 报错码族在档）＝按注记顺延取 R398 沿留未闭件 **③④⑤⑥**（CGhostImage/CUnit 域·与 TIMER-CLAMP-W 在跑 R399①② 零交集）。

## 开工对账

- 初读 HEAD＝9b08e994、battle 台账真身末节 R398→初取 R399；**班中他窗 CLICKCONFIRM-EV 先落库 battle 台账 R399（2b43e793·01:52·消费 R398 沿留①②）＝按「先落库保号、后到让号」改取 R400**（提交前现读 HEAD=2b43e793 台账真身真尾 R399＝本节实落 R400）；其「前门 0x6f66ea60＝bit16+byte0-bit7+bit27 三级精化门」与本窗 slot60 真身独立读数同体互证；0x6f043ff0=RefMini 迷你转储体/0x6f055c90=CObserver 构造原语＝其档在案。
- ListSessions＝本窗＋三前棒 idle，零他窗挂本面；基准哈希双符（探针 T0 断言）；BLOBFILE 三件自 9b08e994 HEAD blob 纯 LF·显式 --base。
- 查库先行大面 join＝E-0250 Position vt（0x6f98b2ec·L695/L840）／e0264 CUnit slot25/64/100 三件／ABILITY-HOST 句柄对解析 FUN_6f044150／e0213 R394⑦ FUN_6f1d3600／E-0211 rcp 0x6f053ff0。

## 定谳摘要（全文见 e0213 增补 CTARGET-TAIL-EV2 R400 段）

1. **③**九槽体级：slot8/9/10＝Position 三包装（0x1160 事件 id·返值+1）；slot14＝模型装配参数同步体（set 族 0x6f04e0xx）；slot15＝模型装载参数回读装载体（get 族 0x6f04d4xx·对偶）；slot16＝位置/效果应用体；slot18/19＝+0x20/24/28 set/get 对偶；slot23＝挂接对象双型重验体（**word+0x48 bit10=持有物品挂接旗**）→word[CGhostImage+0x48] 三域定谳。
2. **④**0x6f98b2ec＝E-0250 `Position` vt（8 槽 slot8=0 终止）＝[CGhostImage+0x30] 内嵌 Position 位置包装器；[0x6fbed398]=0x343833db 非指针数据。
3. **⑥**CUnit 四体：slot25=unit+0x58 getter（e0264 直证）／slot64=本地玩家可见性（e0264 g4）＝⑧臂 [h_vt+0x100] 定谳／slot100=脉冲恒高驱动（e0264）＝⑧臂 [h_vt+0x190] 定谳／slot60=5B 尾跳壳→真身 0x6f66ea60＝[unit+0x5c] 位旗三判谓词（bit16/arg/al 符号/bit27）。
4. **⑤**FUN_6f2735e0（1453B）全转录闭＝469 指令 23 call·三段同构 CAgentPtr<CUnit> 借出/释放块＝发送链公共步。

## 未决项（沿留移交 R400 起）

① R398 沿留①②照录（TIMER-CLAMP-W 在跑面勿撞）②新 callee 业务名批量（Position/CControl 域/效果域/弹道带/模型域/重验族/realize 族/set-get 原语族逐体）③0x1160 事件 id 常量语义④[0x6fbed398] 业务名⑤R398 沿留⑦照录。

## 验证结果（实际输出）

- 探针同文件扩段 S5–S8：**PASS=229 FAIL=0**（首跑 227/2——slot8 push 段与 slot23 清哨兵长度差；前置两轮 SyntaxError＝S5/S8 判读行内嵌单引号截断字符串）。
- `--write` 双跑同哈希 `05022545e634df28eb8051f0569886ab54894b42d6daced12fc07a5459cd059c`（753 行）；`--check` same=True。
- 纯取证零 crates＝cargo 门不适用；**全量未跑（多窗口令）**。
