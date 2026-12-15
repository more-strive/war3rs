# PREFS-FILL-EV 任务记录（prefs·menu 台账 R424·2026-12-16·纯取证零码）

## 目标
消费 menu 台账 R423（PREFS-GSBAND-EV 6b35c159）沿留移交第①件＝数据核 [CSaveGame+0x3f0]/[+0x3f4] 填充写方取证（E-0287 增补 O 沿留①·写站定位）；容量允许时顺带第②件 GS 带 +0x18 flag（未取，见沿留）。[GS+0x2c] 恒 0 运行期裁决与 FUN_6f280690 逐支按任务书明令不取。

## 证据 ID 与资源/REA 依赖
- 本域既有（命中即引·零重证）：E-0287 增补 O（PREFS-DATACORE-EV R420·数据核身份/槽记录集结构/两判业务名/装载通道/GS 镜像带/NONE 极性）、增补 R（PREFS-GSBAND-EV R423 定谳①–⑥）、增补 P/Q；e0109（GS 方法集语境·FUN_6f284d80 槽表读取既档·slot4 join）；R403（NGS/GS 单例分立·GS+0x28 位域语境）；R415（fire 事件 vt 0x6f9754bc）；R420 O6（FUN_6f30e890 活性门）。
- 零 REA job：全程零桥 capstone（capstone 5.0.7）＋PE 直读；探针基建复用 evidence/parsers/probe_e0250e_cells.py 同款锚点/E8 口径。
- 基准哈希：War3.exe 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2／Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（sha256sum 实跑双符）。

## 本窗定谳（详证见 e0287.md 增补 S）
1. **填充主链（带基 disp8 形·R420「外部模块/运行期」通道翻案＝Game.dll 内静态链）**：slot15 尾段 0x6f22ff8e → FUN_6f2834c0（装载+校验薄壳·127B 纯读·ecx=核+0x3ec 带·edx=[ebp-0x114c] apply 缓冲）→ FUN_6f842fd0（应用驱动·u16 头+栈迭代器 {vt 0x6f95211c·哨兵 -1}·带基 edx 转发·E8 单呼）→ FUN_6f841960（逐记录应用体·**[带+4]=新 count 主写站 0x6f8419c9＝[核+0x3f0] 填充写站**·清零支三站·尾段 **0x6f8419ff＝[带+0x11]=[核+0x3fd] cap 写通道**）→ FUN_6f230010（带重建核·**[带+0]=new_count 站 0x6f23002c＋[带+8]=新 base 主写站 0x6f230033＝[核+0x3f4] 填充写站**·Ordinal_402 键 0x6fb8278c·min 拷贝·E8 恰 3 站）。
2. **转换与搬运**：slot15 staging 集 [ebp-0x1174]（FUN_6f2300b0 两站预分配）→FUN_6f2834b0（jmp thunk）→FUN_6f842cd0（序列化器 0x6fa67088·0x80 上界·`mov word [edi],ax` apply 缓冲头·memcpy 0x6f771a66）→apply 缓冲＝与驱动 u16 解析形对合。
3. **全图 disp32 写站普查**：[x+0x3ec] 21／[x+0x3f0] 21／[x+0x3f4] 15／**[x+0x3fd] 0**（cap byte 全图唯 disp8 [x+0x11] 形）；核侧写站唯 init/清零族 6 站（ctor 三＋FUN_6f1bab90 0x6f1bae07/11/1b 三·值全 0）＝填充真值 disp32 形全图零命中（R420 段位普查升全图）；异类族七族逐站分类（0x6f1c 懒建对＝[0x6fbe4238] 单例族非核等）。
4. **薄壳 caller 全谱**：FUN_6f2834c0 E8 恰 6 站（slot15 唯一带基·余五站全栈集装载）＝共享装载+校验原语（勘误候选⑧正名）。
5. **核带 accessor 面**：取址体形 0x6f1c3440（7B·E8 零站）；析构清理体 FUN_6f1bd940（[核+0x3f4] 释放键 0x6fb8278c＝核带释放通道·E8 恰 32 站首站 slot4 join）；FUN_6f1bab90 全域初始化体（E8 恰 2 站）；核带读方全谱 {0x6f299a87/0x6f299e57/0x6f1bd999}。
6. **GS 带第二装载通道 join**：FUN_6f284d80（E8 零站=虚表通道·栈集→薄壳→FUN_6f286bd0 拷带→散字段三写站第二实例·活性门/旗/懒建/slot4 fire join）＋FUN_6f1c2330 双站链（staging=this+0x33c→栈集→NGS getter→FUN_6f281ec0·**R423 沿留⑨站 0x6f1c2472 前文闭合销案**）＋FUN_6f286bd0 [带+0]=count 站 0x6f286bdd＝勘误候选⑨⑩（带首 dword 写值域 {0,count}「flag」读法连带·登记不翻原文归 R420 域档裁定）。

## 未决项（沿留移交 R425 起）
①FUN_6f841a30/6f841a90/6f841ab0 逐字节写原语逐体业务名（按需）②FUN_6f841960 越界支 0x6f841a13 与 0x10 上界产品语义（按需）③GS 带 flag 域名（随勘误候选⑨⑩裁定）④R422 沿留③⑤⑥⑦⑧原样接转 ⑤R423 沿留⑨余件原样接转 ⑥R424 新增＝0x6f1c3440 死码归属/FUN_6f1bd940 32 caller 逐宿主分类（大面另刀）/FUN_6f1bab90 两 caller 身份/异类七族归属表/FUN_6f286bd0 余四站归属（均按需）。

## 实现范围
纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰（归收班窗）。动档＝docs/evidence/e0287.md（增补 S·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/menu-parity-ledger.md（R424 节·同口径）＋docs/tracks/tr-prefs.md（前沿行 R424 1:1 替换·11 行守恒·同口径）＋evidence/parsers/probe_prefs_fill_ev.py＋evidence/summaries/prefs-fill-ev.txt（两新件）＋本任务记录（新件 LF）。工作件留 .local/prefs-fill-ev/ 不入仓。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_prefs_fill_ev.py：`--write` 双跑＋`--check` 复跑，**112/112 PASS**，三跑同哈希 sha256 `ef5fad7e43bcc9e2ff436cedfe8260fd7ad7ab76984608041d287efa7d3138e6`；摘要 evidence/summaries/prefs-fill-ev.txt 136 行纯 LF。
- 自检红两轮 8 笔全自身缺陷（钉值长度错三笔＋普查锚点集单位错一笔〔ANCHOR_VAS 文件偏移当 VA〕＋三向交集逻辑一笔＋侦察期手拼 SIB 表两笔提前纠正：lea esi,[eax+eax*8] 真身 8d34c0 非 8d3480、cmp [ebp+8],esi 真身 397508）逐笔真字节/算法修正＝「自检红先核自己钉值」先例续证。
- 纯取证零 crates（cargo 门不适用）；evidence_index_format 未跑（索引 token 零触碰）；全量未跑〔多窗口令〕。
- 三共享档 BLOBFILE 组装自 HEAD blob（af5f684b/aaad8c42 真身·逐档核 CR=0 与行数守恒：e0287 1113→1128 行／台账 4108→4120 行／tr-prefs 11 行守恒）。

## 时序与对账注记
开工 fetch HEAD 6b35c159＝调度基点同点；前棒窗 sess_e70e9e53（PREFS-FONTFLAG-EV→自名续棒 R422/R423）ListSessions=idle 已收班、续棒满 2 次＝零复活撞车；台账末节现读 R423 顺延取号 R424 零撞号。班中他窗两笔落库：af5f684b（AUDIO-ALERT-EV 对账核转·audio 线）、aaad8c42（TERRAIN-WATER-TABLE-W 对账核转·仅新增其任务记录）＝与三共享档零交集（git diff af5f684b aaad8c42 -- 三路径空）；落库 blob 以 aaad8c42 HEAD 真身重建（显式 --base aaad8c42）。他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入。
