# TIMER-EV2：R165 定时器域沿留九件清账（纯取证窗，2026-12-07）

## 目标

把 `docs/evidence/e0231.md`「消费注记（TIMER-W2，R154，提交 e094d30d）」沿留九件取证定谳，交付
落码契约给后续纯消费写码窗：

1. ①引擎 FUN_6f036e70 调用方与 +0x48 写方（dt/值源供给链上游——产品差分供给包装的引擎对位面）
2. ②族对弹出成员归属（若弹出基=cand 则空转支 fire 晚一个步进增量＝差异面裁决）
3. ③推进支 handler 执行窗读数差（引擎=[+0x40] 值源 vs 产品=步进核返回后尾值）
4. ④node+0x1c 到期值语义全形（FUN_6f043670 第2参溯源）
5. ⑤[0x6fb59828/30] 读方（GetExpiredTimer 非槽5 通道）
6. ⑥Extended 分层钟臂（word[+0x38]≠0）位级
7. ⑦FloatMini 类全形
8. ⑧FUN_6f0529d0 软定点加全域标定（R144 双向量浅证扩展）
9. ⑨恢复侧 last_refresh 暂态偏移（登记面定谳）

## 证据 ID 与依赖（查库先行、命中即引零重复取证）

- 主证据：E-0231 增补（TIMER-ELAPSED-EV，R143，f80d4155）＋消费注记（TIMER-W2，R154，e094d30d）
  ＋摘要 `evidence/summaries/e0231-timerelapsed-ev-static.txt`（sha256 c16eaabe…fffeee94，45/45）
  ＋`e0231-timerelapsed-ev-emu.txt`（sha256 c609a30e…f5f46f9，29/29）。
- 查库命中即引：E-0327 D1.1/D1.2/D1.3（e0327.md §⑤）；E-0211 增补Q Timer native 五体＋walker
  FUN_6f0370f0＋周期位重臂 FUN_6f036450（e0211.md L397-410）；E-0250 事实O 软浮点 ABI（mul
  FUN_6f0527e0/sub FUN_6f0528b0/rcp FUN_6f053ff0/FUN_6f053b90=int32→f32；add/div/sqrt 内表
  0x6f054340）＋事实P walker asm 钉 ABI（FUN_6f036fb0 运动域同构：+0x40/+0x48/+0x4c 同布局、
  同 ε、FUN_6f0351a0 弹＋FUN_6f035010 同步）＋事实T ε 钉 DAT_6fb59470=0x3556bf95（≈8e-7）；
  E-0330 fmod 核 FUN_6f053df0（R93）；E-0292（CTimerWar3 vt=0x6f971174）。
- 空洞（零桥 capstone/uc_emu32 探针取证）：FUN_6f035100/FUN_6f034f90/FUN_6f0370f0 全形、
  0x6f0430d0 尾订阅段、FUN_6f043260/FUN_6f0433f0、FloatMini vt 槽族、FUN_6f0529d0 全域、
  0x6fb59828/30 接触站、0x6fbb82bc 写站、FUN_6f036e70 调用方。
- 零 REA job 起手；桥冷则全程零桥（体级字节+emu 均可零桥完成）。

## 探针与交付

- `evidence/parsers/probe_e0231_timerev2_static.py`（capstone 零桥）→
  `evidence/summaries/e0231-timerev2-static.txt`
- `evidence/parsers/probe_e0231_timerev2_emu.py`（uc_emu32 真字节）→
  `evidence/summaries/e0231-timerev2-emu.txt`
- 双跑同哈希＋`--check` 逐字节一致。

## 未决项／沿留

（收班时填）

## 实现范围

（纯取证窗，零 crates/ 触碰——本节记录取证交付面）

## 验证结果

（收班时填）

## 号位史

- 开工 HEAD=fd80977b，台账末节 R159（JGAP-Q7-W）；班中 R160（BLIGHT-EV2）/R161（FHDRV-W）/R162（BOOLEXPR-W6）/R163（SAVELD-W2 0ebde286）/R164（HUD-EV6 4574cfc7）五窗相继先落保号，本窗多轮让号实取 R165（构造前重读 HEAD=4574cfc7 末节=164 核定；认领未落任何提交，让号干净）。
