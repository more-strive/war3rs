# AUDIO-OECAL2-EV 任务记录（2026-12-16·对账核转收班窗）

## 目标

任务书面：audio 台账轮 58 起·消费轮 57 沿留③＝e0281 R3 音效族域取证窗（FUN_6f6d6ab0 八 callee 体级全转录＋族 0..9 业务名定谳；纯取证零码·零 REA job·零桥 capstone）。本窗＝接棒窗（前身 AUDIO-OECAL-EV·sess_dbb6bd08；任务书判定其「取证完成但零落库即卸出」）。

## 开工对账（结论＝任务面已被前身窗全额消费落库推送）

- fetch 后本机 HEAD=84722c83，origin/main=8ddfbf57；本机 main 在 origin 之上另有两笔用户手开窗已完整落库提交（2eba7bed evidence(E-0323/E-0328)、84722c83 feat 对局选集/信息栏数据面）＝他窗已收口件非在途半成品，本窗零触碰；工作树 --porcelain 全树干净。
- 前身窗现态核：任务书「零落库即卸出」判定过时。四证闭合——①50f3a94e（AUDIO-OECAL-EV·2026-12-16 09:36:02 +0800）在库且 merge-base --is-ancestor 对 HEAD 与 origin/main 双 YES（已推送）；②台账（HEAD blob）末节＝轮 58 节「AUDIO-OECAL-EV R3 八 callee 体级＋族 0..9 业务名窗（消费轮 57 沿留③）」；③docs/tracks/tr-audio.md 前沿行最近一刀＝E0281-OECAL-EV 轮 58、无在做刀；④项目记忆 war3rs-audio-oecal-ev-r58-20261216.md（originSessionId=sess_dbb6bd08，已推 50f3a94e）。ListSessions 对 war3rs-c77917f49ec1234c 报「Target is outside the trusted scope」（会话通道不可读）＝以落库/推送/台账/记忆四证替代判定前身已收班，零复活撞车。
- 任务面交集逐项核（命中即引用即闭）：
  - 八 callee T1 八地址 FUN_6f6e6830/6f6d5c90/6f6c5630/6f6dbc50/6f6dbdc0/6f6cfb00/6f6cfb90/6f6dbd40＝轮 58 定谳D ①–⑧ 体级全转录逐地址命中（含 extent、站钉、Ordinal 引用、域键全谱）。
  - 族 0..9 业务名＝定谳E 命中（族 0/1/2 CUnitDB、族 3 CItemDB、族 4 CAbilityDB、族 5 CBuffDB、族 6 CUpgradeDB、族 7 CDestructableDB、族 8 CDoodadDB、族 9 CSpawnDB），并有订正笔两笔精化任务书 T1 措辞（0x4d0 实为族 0/1/2 三族；尾段 DOODBASE/DOODVAR 仅族 7/8·族 9 跳过）＝超出任务书面且登记不翻原文。
- 余项核：轮 59 起沿留①–④＝OE/WE 域、e0229/语料域窗按需；⑤ R1 单位挂接站＝另刀（本任务书勿取）；⑥轮 57 沿留①②④⑤⑥原样接转（0x6fb6a4d0 mgr 单例域按需/CBlightPuffs 三邻体类域按需〔本任务书勿取〕/动画域件〔本任务书勿取〕/动画容器域按需/R1 另刀）＝任务书范围内余项为零，无同域可独立闭合的下一件（皆域路由件或勿取件）。
- 处置：按「范围已被并行窗消费」先例（af5f684b AUDIO-ALERT-EV 对账核转收班同形）零行为改动收班；audio 台账零新节；EVIDENCE.md/TRACKS.md/tr-audio/e0281.md/共享档零触碰；crates/ 零触碰。
- 留盘件核：oecal 相关留盘件仅 gitignored `.local/audio-oecal-ev/` 工作件（前身提交信息自记「recon1–5 五波钉值脚本/blob 构造件」不入仓）＝无死窗未跟踪件需消化。

## 证据 ID（引用，不新增）

- docs/evidence/e0281.md 增补注记 2026-12-16 E0281-OECAL-EV 节（定谳 A–H＋订正笔一/二；消费轮 57 定谳F/G 与 e0229/轮 50/轮 55/e0134/EV10/e0279㉓ 等 join 面见该节）。
- evidence/parsers/probe_e0281_oecal_ev.py（351/351）；evidence/summaries/e0281-oecal-ev.txt（1100 行纯 LF）。
- 台账轮 57 沿留③/轮 58 节：.zcode/plans/audio-asset-ledger.md（HEAD blob 纯 LF）。

## 资源/REA 依赖

零 REA job、零新 raw、零新 E-ID；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。本窗全部读数来自 git 对象读回＋前身探针 --check 复跑（含其 S0 Game.dll sha 门）。

## 实现范围

零码、零共享档改动。唯一落盘件＝本任务记录（新件 LF）。audio 台账零新节（先例 af5f684b 同形：对账核转不添节，消费证据与定谳全在前身轮 58 节内）。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05；纯对账零 crates 无 cargo 门〕）

- `python -I evidence/parsers/probe_e0281_oecal_ev.py --check` 实跑＝`checks: 351 total, 0 red` EXIT=0（--check 退出 0 即与 50f3a94e 登记摘要哈希 b64085394c39a518076e2567630ac301ffdb7789c048e46b82a712e670077265 同哈希；S0 内置 Game.dll sha 门过＝基准哈希核符 e04d1716…0c3a）。
- 台账末节/tr-audio 前沿行/e0281.md 增补节三处读回核符（python git show 读 HEAD blob，utf-8 显式）。
- 50f3a94e 身份核：git cat-file -t＝commit；merge-base --is-ancestor 对 HEAD、origin/main 双过。
- evidence_index_format 未跑＝EVIDENCE.md/TRACKS.md 索引表零触碰。

## 未决项

无新增。轮 59 起沿留照录移交（台账轮 58 节沿留行原文为准）。

## 账目与推送注记

- 本窗落盘：.zcode/plans/audio-oecal2-ev-20261216.md（本件）。提交经 scripts/window_stage.py（显式 --base＝提交一刻现读 HEAD），禁 add -A/裸 commit。
- push 注记：本机 main 在 8ddfbf57 之上的用户手开窗两笔（2eba7bed/84722c83）随本窗 push 连带推送（共享主目录惯例·已完整落库件；push 被拒则 fetch 后按纪律重放）。
