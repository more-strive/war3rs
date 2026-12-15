# 任务记录：CTARGET-TAIL-EV3 续棒＝R400 沿留①③④清账（battle 台账 R401）

- **日期/窗型**：2026-12-16；battle 线纯取证窗（调度续棒令）；模型 GLM-5.3-Flash；基点 HEAD=0a885f83（fetch 同点）。
- **目标**：消费 CTARGET-TAIL-EV2 R400 沿留移交①③④——①新 callee 业务名批量（七域）③0x1160 事件 id 常量语义④[0x6fbed398] 业务名。

## 证据 ID 与依赖（查库先行命中即引）

e0178（CControl slot 基体表）、e0264（效果域三名/位置原语）、e0279（CSpriteUber 序列化对）、e0265（音频链经过点）、e0210（枚举表注册形/写原语）、e0231（word/双 dword 读原语）、e0250（流读/16B 清/死清日志/TRef 语境/Position vt）、e0335（容量保障 join）、E-0211（FUN_6f043dd0 上报体/slot8 16B 模板/‘orp^’ 域沿留）、SHOREBAND-EV（BSS 越界读假值坑）、R398/R399/R400（借出链/恒 0 桩前置）。

## 定谳

1. **①七域批量**（详 e0213.md 增补 A 节）：Position/CControl 域七体（FUN_6f0385c0=恒 0 空桩·**e0211:1181 勘误候选**；FUN_6f03c180='orp^'+'sop`' 观测记录装配上报体）；效果域三体（e0264 在档字节复核）；枚举注册表访问器对（[0x6fbed144]/[0x6fbed148]·R400「弹道带」未证注记）；模型域三体（CSpriteUber 对+FUN_6f185a10=vt slot15 位置三元组 out 读原语）；重验族四体（FUN_6f6bcb00=状态机步进体·FUN_6f635bd0/6f635bb0=−4 哨兵门设值对·FUN_6f76f010=两跳包装）；realize 族五体（thunk 对/SEH 体/死清日志/TRef 段释放体）；set/get 原语族十体（写族 word/dword 五变体＋读族 word/dword/游标推进五变体）。
2. **③0x1160**＝'orp^' 观测域记录 dword2（id 槽）取值常量：CTriggerWar3 slot8 16B 模板双枚 {'orp^','gfl`',0x1160,2/1}（0x6f975400/0x6f9753f0 字节复核）；CGhostImage slot8 体 FUN_6f6bcd20 以 0x1160 作 FUN_6f03c180 非零门参（不入记录）。'orp^' 域语义沿留（e0211:183 同）。
3. **④[0x6fbed398]**＝InstanceGenerator<CGhostImage> 静态单例槽（.data BSS 零填充区·唯一写站 0x6f0176f6 写生成器 vt 0x6fa50c68·FUN_6f6bd0b0=5B 地址 getter·COL 0x6facaa90→TD 0x6fbb2784 RTTI 自证）＝**R400「静态=0x343833db」系 .data 越界读落 _RDATA 假值（SHOREBAND-EV 同款坑）勘正候选**。

## 验证（实际输出）

- `python -I evidence/parsers/probe_ctarget_tail_ev3.py --write`：**PASS=61 FAIL=0**；`--check`：PASS=61 FAIL=0，摘要双跑同哈希 `1703978c45ff9a49df9df7855c0a5e9133fea679c29c9b226b976df323271e13`。
- 首跑 24 红全自身钉值缺陷（长度多带／imm 地址偏移／hex 抄错与尾续）逐笔对照真字节修正；口算 rel32 零复发（计算走脚本纪律）。
- 纯取证零 crates＝cargo 门不适用；全量未跑〔多窗口令〕。

## 未决项（沿留移交 R402 起）

①FUN_6f6bcb00 三分支全转录＋效果应用体名（FUN_6f6a2090/6f3265c0）；②FUN_6f76f010 深层 callee（FUN_6f771060/6f7367c0）＋双注册表键空间/populate 体；③'orp^' 域语义＋[0x6fb59478] 值域；④FUN_6f271290/6f275d90 体级；⑤[0x6fbed398] 生成器 create 体 0x6f6bcf30 与 'hgw+' 创建链；⑥e0211:1181 勘误候选裁定（归其窗）。

## 账目

docs/evidence/e0213.md（增补 CTARGET-TAIL-EV3 R401·BLOBFILE）＋.zcode/plans/battle-parity-ledger.md（R401 节·BLOBFILE）＋docs/tracks/tr-battle.md（前沿行 R401·BLOBFILE）＋evidence/parsers/probe_ctarget_tail_ev3.py＋evidence/summaries/ctarget-tail-ev3-20261216.txt（两新件）＋本记录（新件 LF）＝工作件留 .local/ctarget-tail-ev3/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件零触碰零卷入。
## 追记（订正笔 R405·2026-12-16）

- 本记录原登记「battle 台账 R401」＝**撞号**（CALLEEBATCH-EV 先落库保 R401·5c9a8c64；本窗后到让号改 **R405**）。
- 本窗提交 445b3924 三共享档 blob 自 0a885f83 陈旧基构造且未传 commit --base＝**静默回滚他窗 R401–R404**（台账四节/前沿行三行/e0213 三节）＝已由订正笔 R405 自 4d06f707 blob 全额回填＋e0213 重复增补节撤除改对账核转注记（MEMORY war3rs-blobfile-stale-base-blindspot 坑实锤再证·af5f684b AUDIO-ALERT-EV 同款先例）。
- 本窗取证面（R400 沿留①③④）＝与 CALLEEBATCH-EV R401 同面重复＝其窗为死窗留盘件消化窗（本窗留盘 ctarget-tail-ev3 三件被其收编：探针 61/0 同哈希复跑·钉值结论复用·勘误裁定两条）＝对账核转零重复落库；probe_ctarget_tail_ev3.py 61/0＋摘要保持入仓为其独立验证件。
- 本记录标题/内容所引「R401」段＝按订正笔改读「R405」；沿留移交以 R402/R403/R404 节为准（本窗沿留清单作废归其档）。
