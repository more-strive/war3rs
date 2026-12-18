# CMDBAR-GATE2-EV 任务记录（2026-12-18·battle 台账 R523·纯取证零码窗·R520 续棒第三刀）

## 目标
续棒令＝R520 沿留①⑦（调度令称「R521 沿留①③⑦」＝台账核勘正·三体清单与 R520 沿留①③⑦逐字对应）：
①FUN_6f3f6780 own-body；⑦FUN_6f3df660 own-body；③FUN_6f3f6920 体级。纯取证零码。

## 证据 ID 与资源/REA 依赖
- 主档 E-0333（EV10/EV11 本世系两刀＋消费注记二十四）。
- 既档 join＝E-0310 Q2（**FUN_6f3f6920 own-body 已在档**＝AbilityDataLevel Area 取值体 89B＝沿留③核转）、e0264 增补十七（②(d) 双形态门既档＋沿留① FUN_6f3df660 真零在档在册）、e0264 增补十三（站 0x6f5702fb byte join）、E-0169/E-0264 增补八（cookie/FUN_6f038ae0 既档）、R470 族（vt+0xb8/FUN_6f03b720 形）。
- REA 桥冷未投 job（零桥 capstone PE 直读）；Game.dll sha256 e04d1716…0c3a 探针 S0 断言一致。工作件留 .local/cmdbar-pkt-ev/。

## 开工对账与取号（含调度令勘正回执）
- 快照基点 66f4d155（R520）→fetch 后 origin/main=eef65c9c（R521 CMDBAR-CORE-W 已推）＋本地 HEAD=04078210（MOUSE-PAN-W R522 **本地未推笔·含 tr-battle/台账/e0213 共享档改动**）＝三档 blob 自本地 HEAD 真身构造＝零卷入·push 随带其未推提交（FRAME-SCROLL3 先例）＝台账真身末节现读 R522＝取 **R523** 零撞号。
- **令文勘正两笔**（照 memory「核转通知断言亦可陈旧＝逐项以自身 git 核验为准不符即勘正回执勿照办」）：①令称「R521 沿留①③⑦」＝实为 R520 沿留①③⑦（R521 沿留＝发射核运行期义面·非体级取证面）＝按令实体面执行；②令称「R520 沿留②③已被 R521 收口」＝与 R521 节不符（其消费 R518 沿留①）；R521 节沿留行漏列 R520 接转＝归属其窗不代修·本刀沿留行带顺延句补连贯。

## 实现范围（纯取证·三体）
- **①FUN_6f3f6780 own-body 首录**：〔0x6f3f6780,0x6f3f67ab) 43B/18 条双出口 bare ret＝[esi+0x54] 惰取槽（零→FUN_6f68edf0([esi+0x34],0) 建档写回＝新 callee own-body 沿留）→[ctx+0x2c] 有效门→返 ctx+0x18 子域指针／否则 0＝getter 对 DataA/DataB 的 DB 上下文柄供给体；caller 恰 18 站全表机器钉。
- **⑦FUN_6f3df660 own-body 首录**：〔0x6f3df660,0x6f3df6d5) 117B/47 条 ret 4＝乙形白名单门（对① id vt+0x308 匹配→vt+0x318 比对 .rdata 常量 **[0x6fa4a5d8]=0xd0142**（0xd0xxx 订单/能力 id 域）＋[esi+0x20]&0x80 位门分极／对③ 匹配→位门极性反转／对②④ vt+0x320/328 直配／全不中 0xdd）；caller 恰 3（0x6f3e0eef ∈ FUN_6f3e0e30 既档 join）；三体链环 6f3e0b60→6f3e0e30→6f3df660 级联（e8t 复验）。
- **③FUN_6f3f6920 核转**：E-0310 Q2 既档 byte join 全符（89B/37 条补读数/入口 10B/尾 ret 8＋CC×7）＋站 join 双验（0x6f4b9d79＋e0264 十三站 0x6f5702fb）＝零重证。
- **勘正副产品**：0x6f3df6ed 真宿主＝**FUN_6f3df6e0**〔0x6f3df6e0,0x6f3df789) 169B/64 条（第三簇能力发射编排体·入闸→vt+0x308→vt+0x3dc→host 惰取→vt+0xb8→解析→发射·own-body 全转录沿留）＝**R520 EV11「0x6f3df6ed ∈ FUN_6f3df660」宿主归属勘误**（当时未做 extent 区间包含核验·本节勘正·原文不回改）＋FUN_6f3df660 本体零回呼负证（机械断言）＋互环叙事勘正＝链环由 FUN_6f3df6e0 闭边。
- 无新可写刀（三体＝能力域内业·消费面在 CMDBAR 世系已闭）。

## 未决项（沿留移交 R524 起）
FUN_6f68edf0 own-body；FUN_6f3df6e0 own-body 全转录（尾段发射站 0x6f3df75d 后未逐）；0x6f3e07xx 前置邻体；getter 对 caller 域分布（0x6f4acfxx）；[0x6fa4a5d8]=0xd0142 业务义（订单 id 域窗）；vt 槽语义表（R520⑧原样）；R521 沿留原样（归其窗）；R520 沿留②④⑤⑥原样。

## 验证结果（实际输出）
- `python -I evidence/parsers/probe_e0333_gate2_r523.py` → **SUMMARY PASS=90 FAIL=0 TOTAL=90**（自检红一轮 1 笔＝pin 长度配比 8→7·R520 同型＝机器读数为准修正）。
- `--write` 双跑同哈希 sha256 **fdb74f0ddad7b694911a19c82a7327aaedf61418f81748d9a3e1c6ea675ab3a4**；`--check` same=True。
- 同域回归：probe_e0333_cmdbar_gate_r520.py／probe_cmdbar_pkt_ev_r518.py／probe_e0333_cmdbar_consumers_r470.py 三支 --check 全 same=True。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 账目
docs/evidence/e0333.md（增补 CMD-BAR-EV12 节·BLOBFILE 尾追加）＋.zcode/plans/battle-parity-ledger.md（R523 节）＋docs/tracks/tr-battle.md（前沿行 R523 置顶·R522 降前序）＋evidence/parsers/probe_e0333_gate2_r523.py＋evidence/summaries/cmdbar-gate2-r523.txt＋本记录。EVIDENCE.md/TRACKS.md 索引 token 零触碰。提交显式 --base 04078210·提交前重 fetch·push 随带 MOUSE-PAN-W 未推提交（先例无害）。
