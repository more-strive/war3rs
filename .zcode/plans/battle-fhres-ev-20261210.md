# battle-fhres-ev-20261210 — FHRES-EV 对局线纯取证窗（E-0313 残沿留四件清账；对局台账 R215）

## 目标

清账 docs/evidence/e0313.md 在档残沿留四件（R121 FXENV-EV3 交付、R126/R127 注记三/五、R212 历次移交未闭者）：

1. **①病态输入行为**：闪电生成核 FUN_6f87a410 的 ASL≤0／非有限 len／截断后 n<2 三类输入的引擎真实行为（体级字节＋uc_emu32 真字节执行台向量）；消费注记三口径「None 不写猜测分支」的引擎侧对照（产品 `lightning.rs` 语义对账面）。
2. **②FUN_6f87a9d0 回调对象体归属定性**：体级转录＋调用面普查（E8 全谱＋.rdata）定归属域（e0295 在档「条带体」两站基 A/B 恒等实参、e0254 槽21 wrapper caller 两站——本窗补体级与宿主域定谳）。
3. **③同族 RNG 槽语义归属逐槽清账**：BSS 专用 RNG 槽六件 0x6fbe3f74／0x6fbe3f94／0x6fbe4044（'SpRi'）／0x6fbe610c（含再播种站 0x6f339e8e seed=FUN_6f154d30()＝GetTickCount，e0221 在档）／0x6fbe6dc4／0x6fbf16a0——逐槽消费站普查定各槽语义归属。查库预判：0x6fbe4044＝媒体·动画选序（E-0306/e0332 在档）、0x6fbe610c＝音频 pitch（E-0324/E-0280 在档）、0x6fbf16a0＝闪电（EV3 B 在档）；0x6fbe3f74/0x6fbe3f94/0x6fbe6dc4 全库仅 e0313 自身＝空洞待普查。
4. **④E10 差报接收链下游 FUN_6f10e820**：体级＋下游发布链（e0240 在档 dump 级「差报分发→FUN_6f10d800 监听者」、e0314 生命链形状——本窗补体级与监听者机制）。

## 证据 ID 与资源/REA 依赖

- 归属档：E-0313（本窗全部增补落此档，零新 E-ID）。
- 查库引用（命中即引，不重复取证）：E-0306 §多命中选序体（0x6fbe4044 'SpRi' 播种与消费）、E-0332（单候选也抽向量）、E-0324 §SndDef_CalcPitch（0x6fbe610c pitch 域）、E-0280 AUDIO-EV2 emu（0x6fbe610c 真 RNG 种子 0x69707365）、E-0221（FUN_6f154d30＝GetTickCount IAT thunk）、E-0253/E-0322（RNG 核/init/钉值）、E-0295（FUN_6f87a9d0 基A/B 恒等实参两站＝EX26/EX28）、E-0254（槽21 wrapper callers 含 0x6f87abb7/b0d9 两站）、E-0333k（S8.5 procedure_callers 含 FUN_6f87a9d0）、E-0240（K 档 差报尾钩 6f10e820→6f10d800 监听者、0xd01e6 事件键）、E-0314（生命链 Set→6f03afb0→6f10e2c0→6f10e820→6f6337a0 形状）、e0328-um18-rng-static 摘要（rng_init 34 站全列）。
- REA 桥：冷（驱动未运行、队列 12＝探针计数；已报用户，按 EV5/EV6/PLAT-EV1 先例全程零桥不预热）。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…d0c3a（开工核符）；War3.exe 487622df…5e0f2（核符，本窗零启动）。
- 通道：零桥 capstone 纯字节读（复用 probe_e0308_hero_static.PeImage 装载机＋probe_e0313 系探针骨架）＋uc_emu32 真字节执行台（.local/pylib unicorn 2.1.4/capstone 5.0.9）。

## 实现范围（取证窗＝零 crates/ 触碰）

- 探针 `evidence/parsers/probe_e0313m_fhres_ev_static.py` → 摘要 `evidence/summaries/e0313m-fhres-ev-static.txt`（双跑同哈希）。
- 探针 `evidence/parsers/probe_e0313m_fhres_ev_emu.py` → 摘要 `evidence/summaries/e0313m-fhres-ev-emu.txt`（双跑同哈希）。
- `docs/evidence/e0313.md`：认领块登记（R215 保号）＋增补节（FHRES-EV）＋残沿留四件定谳/收窄。
- 共享档 BLOBFILE 自提交时 HEAD 字节构造：`docs/EVIDENCE.md` E-0313 行增补 token（CR 守恒 394）、`docs/TRACKS.md` TR-BATTLE 链头段（CR 守恒 261）、`.zcode/plans/battle-parity-ledger.md` R215 节（LF）。
- 任务记录本件。

## 未决项

- 开工时四件均未决；本窗按证据闭合度交付定谳或带界沿留，收班时在增补节末登记余留。
- FUN_6f87a9d0 若为渲染提交带（条带绘制），其上游驱动宿主（表驱动面 caller）按域归属可能归世界渲染窗——本窗只定谳归属域不越界消费。
- RNG 槽普查负结论带界：消费站普查以 .text imm32 全扫为准（与 EV3 B 同法），栈间接/表间接引用不在此界（沿用 EV3 B 口径如实登记）。

## 验证结果

- 静态探针 `probe_e0313m_fhres_ev_static.py`：**102/102 PASS**，摘要 26,837 B，双跑 `--write` 同哈希 `ff48de48…9480`（探针 sha256 `3c4b4890…67b6`）。
- emu 探针 `probe_e0313m_fhres_ev_emu.py`：**42/42 PASS**，摘要 4,912 B，双跑 `--write` 同哈希 `60835e0c…7d44`（探针 sha256 `950694c1…c596`）。
- `evidence_index_format`：5 passed / 0 failed，EXIT=0（工作树 blob 叠加态实跑，两轮；日志 `.local/fhres/eif.log`）。
- 全量未跑（多窗口令 2026-12-05；本窗零 crates/ 触及面，取证窗无 Rust 改动）。
- 共享档 BLOBFILE：开窗后班中 HEAD 漂移 4bd69c59→bed7d82a（SP4ROWS-EV R159／blob 修复 3953d21b／PKG-W R160 三笔先落）＝EVIDENCE/TRACKS 两 blob 自新 HEAD 重造（e0313/台账基双哈希核等未动）；四档 diff 实读＝纯增量（e0313 +71 行、EVIDENCE/TRACKS 各 1 行 token、台账 +11 行）；evidence_index_format 复跑绿。
- 提交号：待提交后回填。
