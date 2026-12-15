# 任务记录：PREFS-DATACORE-EV（prefs·menu 台账 R420·2026-12-16）

## 目标
消费 menu 台账 R419（GSFIELDS-EV）沿留移交第②件＝数据核 [+0x3f4] 字节阵列两判业务名/调用语境/语义（站址 0x6f299a87/0x6f299e5d，E-0287 增补 L 沿留④→M 沿留②→R419 沿留② 接转）；容量允许时顺带第⑥件 NONE→网络支极性业务语义。纯取证零码零 REA job（桥冷＝零桥 capstone 通道）。

## 开工对账
- 调度基点 269194a9＝git fetch 后 HEAD 同点（班中他窗零落库）；台账真身末节 R419 顺延取号 **R420**（工作树台账/tr-prefs M 形＝BLOBFILE 陈旧基先例，动档以 HEAD blob 重建）。
- 前窗 TEAMSETUP-BIND-W/GSFIELDS-EV（sess_ac6780f8）ListSessions＝idle 已收班卸出，0a885f83 在库，零复活撞车；同批 TIMER-CLAMP-W 续棒（battle）/AUDIO-ALERT-EV 续跑（audio）/RENDER-MATRIX-EV 新窗（render）与本窗零文件交集零撞号。
- 基准哈希核符：War3.exe 487622df…5e0f2／Game.dll e04d1716…0c3a（testdata\WarcraftIIIFrozenThrone\）。
- 查库先行命中即引：e0109 事实⑨（数据核=CSaveGame 家族）、e0287 增补 L 事实㊿（槽行可见性判两站）、增补 M 事实 M4（9B 带 team）/M7（序段门）/M8（网络槽门）、R403（FUN_6f282ad0=[GS+0x28] 位0=w3i 旗 0x40）。

## 证据 ID 与资源/REA 依赖
- 主面登记：docs/evidence/e0287.md **增补 O**（事实 O1–O6＋异类判读注记＋勘误候选⑦）；E-ID=E-0287 域内增补。
- 零 REA job（桥冷）；全部取证走零桥 capstone 直读 Game.dll 真字节＋RTTI COL/TD 直读。
- 探针 evidence/parsers/probe_prefs_datacore_ev.py（新件）；摘要 evidence/summaries/prefs-datacore-ev.txt（新件）。

## 定谳摘要（详见 e0287 增补 O）
1. 核心身份＝**CSaveGame**（vftable 0x6f965c60·COL 0x6fa75054→TD `.?AVCSaveGame@@`·e0109 事实⑨升格字节级）；懒建工厂 FUN_6f287160 全形（Ordinal_401(0x44c)→ctor→存槽 0x6f2871cc→slot15 注册体→返零销毁）；写槽恰 2 站/读槽 moffs 恰 2 站/getter E8 调用方恰 10 站。
2. **[核+0x3ec] 槽记录集结构 {+0x3ec flag, +0x3f0 记录数, +0x3f4 记录基址, +0x3fd 容量上限 byte}**＝slot15 尾段站 0x6f22ff80 `lea ecx,[edi+0x3ec]`→FUN_6f2834c0 校验体实锤；校验体不变式＝占位（byte+2==2）→玩家号 byte+0 与电脑旗 byte+3 恰一非零＋占位玩家号查重＋count≤max；倒走 end=base+count*9 步进 9。
3. **两判业务名＝槽行可见性门**（宿主 FUN_6f2998f0）：分组支（模式=FUN_6f282ad0=[GS+0x28] 位0）站 0x6f299a87/0x6f299a8d＝玩家号≠0→行可见；标准支站 0x6f299e57/0x6f299e5d＝槽状态==2→行可见；行号界=[核+0x3f0]；核空=全可见；记录 team=byte[[GS+0x20]+9·行+4]。电脑槽玩家号=0⇒分组视图仅显人玩家行/标准视图显全占位行。
4. 记录域表 {+0 玩家号/+2 槽状态(2=占用)/+3 电脑旗/+4 队伍/+7 电脑类型/+8 handicap 缺省 100}＝slot15 装载体旧 7B/新 8B 线格式→9B 转换（版本门 0x1770/0x11dc/0x178b/0x17aa/0x17ab）＋Ordinal_402（外部 thunk）注册键三；**[核+0x3f0]/[+0x3f4] 写站静态零命中＝填充通道沿留**。
5. GS 镜像带 GS+0x18 {+0x1c 记录数,+0x20 基址} 三实例同形；换队申请体 FUN_6f286670 同构（byte+2/+3 判→team byte+4→GS slot4 fire）。
6. NONE 极性闭合＝FUN_6f30e890＝本地玩家会话活性门：'NONE'（无会话管理器）→返 1→正常申请支；会话在而 [记录+0x278]≥3 或 [记录+0x28c]=0→返 0→FUN_6f286a10 清槽支（0xfe 型事件 vt 0x6f97548c）；「网络支/本地支」正名候选「正常申请支/清槽支」（登记不翻原文）。
7. 异类判读＝{+0x3f4 cap,+0x3f8 base} 字符串数组读法属 CGameWar3（COL 0x6fa7511c）非核心＝矛盾根源解除；e0287 现档零采用＝零勘误。

## 未决项（沿留移交 R421 起）
①[核+0x3f0]/[+0x3f4] 填充写方（Ordinal_402 外部模块通道/运行期他机）；②GS 带 +0x18 flag 域名与 +0x29 容量 byte 写方；③R419 沿留③–⑤原样（GS 方法集 18 函数逐体业务名按需/e0109② 勘误候选⑥裁定归其窗/[GS+0x2c] 恒 0 运行期裁决）；④R415 沿留③④⑤原样（字体旗 0x200·8 位名＋ChatroomHeaders 语料数值/FUN_6f280690 逐支〔E-0266 未决②〕/FUN_6f30e020/6f30c590 细面）；⑤R411 照录四件；⑥R418 两件；⑦[记录+0x28c] 旗细名（会话管理器域他窗）。

## 实现范围
纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰（归收班窗）；账目五件＝docs/evidence/e0287.md（增补 O·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base 269194a9）＋.zcode/plans/menu-parity-ledger.md（R420 节·同口径）＋docs/tracks/tr-prefs.md（前沿行 R420 1:1 替换·同口径）＋探针/摘要两新件＋本任务记录新件 LF。工作件留 .local/prefs-datacore-ev/ 不入仓。他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入。

## 验证结果（实际输出）
- 探针 --write：`WRITE ... PASS=133 FAIL=0`；--check：`CHECK same=True PASS=133 FAIL=0`；双跑同哈希 sha256 baf3120e476aa0740ec43360c1b663e2e86657d0cd145e2848b0f23e33984bfe。
- 自检红一轮 43 笔全自身钉值/写法缺陷（pin_form 空格归一漏配×35/add esi,edx 编码形 03f2 非 01d6/cmp bl,[eax] 反向形 3a18/键2 0x6fb84c04 误抄/哨兵渲染/S8 普查空格匹配 bug+modrm 站 ±1）逐笔对照真字节修正后绿。
- cargo 门不适用（纯取证零 crates）；evidence_index_format 未跑（索引表零触碰）；**全量未跑（多窗口令）**。
- 行尾守恒：三共享档 blob 纯 LF（python 计数复核 e0287 增量/台账增量/tr-prefs 整行替换均零 CR）；探针/摘要/任务记录纯 LF 新件。
