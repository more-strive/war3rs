# DOTA-CINEGATE-EV8 任务记录（2026-12-18·battle 台账 R479·续棒取证窗＝R478 沿留①②闭合）

## 目标

续棒令（深夜拆小批）：R478 沿留①FUN_6f184750 own-body＋②FUN_6f1828e0 销案复述两件组合。零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读。

## 查库（空洞/销案判定）

- ①FUN_6f184750 own-body 全库零在档（仅 R477 摘要调用面提及）＝空洞成立。
- ②FUN_6f1828e0＝**双覆盖销案面**：e0306 L184 体级逐指令既档（「单序列打分 FUN_6f1828e0(seq_rec@ECX, req_count, req_ids, &mask, &extra)：遍历已升序排序的 seq_ids（FUN_6f1a16d0 经 qsort＋比较器 FUN_6f1a1f70）……命中置位 mask |= 1u32<<(n-1-j)……未命中且非高位修饰词则 extra+=1」）＋**L279 产品 seqreq.rs score_sequence 落码承载**＝own-body 面档案＋产品双覆盖（销案·无补钉需求）。

## 取证范围（探针两段）

1. **E1 FUN_6f184750 own-body＝倍率扩容体** [0x6f184750,0x6f184825) 213B/82 条 ret 4·ecx=desc＝**[esi+4] 用量门**（用量≥新容量→jbe 早过＝无需扩容）→**[esi] 总容量门**→**call FUN_6f1828a0（倍率体·新 callee 沿留）→div ebx 倍率取整**＝倍率扩容形；caller＝E8 恰 2 {0x6f1800ae（desc 族另一宿主）/0x6f1837fa（R478 desc 体既档站）}＝desc 族双宿主共用扩容原语。
2. **E2 FUN_6f1828e0 销案复述**：extent [0x6f1828e0,0x6f182967) 135B 区间复钉＋e0306 L184 体级既档 join＋**产品 seqreq.rs 落码 join**（路径勘正＝现路径顶层 `crates/war3/src/seqreq.rs`——e0306 L279 旧路径 glue/seqreq.rs 已经 c4398323「R2 第二刀——删 seqreq 兼容别名」迁移＝自检红一轮修正）。

## 定谳

①倍率扩容体 own-body extent 补钉（caller 恰 2 desc 族双宿主）＝R478 沿留①闭合；②FUN_6f1828e0 销案（档案＋产品双覆盖）＝R478 沿留②闭合。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0328_cinegate_ev8.py`：**17 PASS / 0 FAIL**。
- `--write` 双跑同哈希 sha256 `e66fbad1ec99d10389d2e18eb8d626ae51bd3acc9a1f341c23905e5c21313980`（摘要 741B 纯 LF）；`--check` PASS 17 FAIL 0。
- 自检红一轮全自身面（seqreq.rs 路径——e0306 L279 旧路径 glue/seqreq.rs 已迁顶层 seqreq.rs＝c4398323 既档）。机器读数为准钉值零改动。
- 纯取证零 crates（cargo 门不适用）；全量不适用。

## 对账与取号

- fetch 后 HEAD=origin/main＝台账末节现读 **R478**＝本窗取 **R479** 零撞号。
- crates/ 零触碰；e0333.md 零触碰；他窗在途件零触碰；共享档增量走 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。

## 账目

docs/evidence/e0328.md（增补八节·盘面 w/lf 直追加）＋battle 台账 R479 节＋docs/tracks/tr-battle.md（前沿行 R479 置顶）＋evidence/parsers/probe_e0328_cinegate_ev8.py＋evidence/summaries/e0328-cinegate-ev8.txt＋本记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝工作件留 .local/dota-cinegate-ev8/ 不入仓。
