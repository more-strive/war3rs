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
- 零 REA job（全程零桥，体级字节+emu 完成）。

## 探针与交付（已落库）

- `evidence/parsers/probe_e0231_timerev2_static.py`（capstone 零桥，14/14）→
  `evidence/summaries/e0231-timerev2-static.txt`（73,119 B，sha256 d7177417…cb090a6910）
- `evidence/parsers/probe_e0231_timerev2_emu.py`（uc_emu32 真字节，19/19）→
  `evidence/summaries/e0231-timerev2-emu.txt`（5,512 B，sha256 19efa45b…bf74b38ce）
- 双跑同哈希＋`--check` 三跑逐字节一致。

## 九件定谳（全录见 e0231.md 增补（TIMER-EV2）节；此处只列钩子）

①唯一调用方=FUN_6f0325c0 微壳→宿主B 0x6f02efc0 常规档/宿主A 0x6f02eef0 分层档；[族+0x40]/[+0x44]
＝堆对象指针（FUN_6f031ce0 装载两枚 0x54 堆）；[堆+0x48] 值源静态写站零命中沿留。
②③弹出基=进入快照、空转支零 fire＝「fire 晚一步进」证否；handler 执行窗堆钟=精确 due（emu 钉）
＋收割=临时推进+恢复；周期重臂新 due=堆钟+timeout＝周期 due 链精确累加（emu 19.5）。
④node+0x1c=键 0x80204（emu 0x6f0430d0 真跑）；分层装填 due=堆钟+120 档位翻转点、node+8=120。
⑤0x6fb59828/30 恰 4 枚全 W 零 R（disp32 面零读方负结论带界）；FUN_6f043ad0 到期登记原语＋
0x6fb59820 事件数组基。
⑥slot4 elapsed=N×120+mod（emu 250.0）/slot6 remaining=(N−1)×120+(due−堆钟)+mod（emu 280.0）；
FUN_6f043260=堆内重插原语勘正；word[+0x16] 延展实站=0x6f043b70 fire 体。
⑦FloatMini 12 槽 vt：槽0=[+4]←*src 值写原语（emu 4.25）＋槽4 句柄清理/槽5 事件表查询＝带事件
句柄 float 容器。
⑧FUN_6f0529d0 全域 14 向量：常规=IEEE；三面非 IEEE＝+0+−0=−0 序不对称/0.1+0.2 截断少 1ulp/
FLT_MAX×2=NaN 0x7FFFFFFF；调用方 130 站/73 函数。
⑨0x6fbb82bc 168 站（写站恰 2）＋存读档带零直接接触＝引擎 LoadGame 族钟不入序列＝产品
last_refresh 暂态=产品自建观测面（登记面定谳）。

## 未决项／沿留

[堆+0x48] 值源维护链（间接寻址域）／[族+0x60] bit6 置站／FUN_6f034f90 data[0] 值域与 sift 链
1ulp（0x6f031fc0 余段 0x6f0320b7+）／slot3 fire 体 0x6f043b70 逐句（转录在档）／0x6f043cac 体级／
宿主A/B 上游（世界帧驱动侧下一层）／0x6fbb82d4 运行期写方／FloatMini 句柄域宿主链／LoadGame 恢复
真链（运行期域）／0x6f036d80 四微壳 setter vt 槽归属（零直调零表引用）。

## 验证结果

- 零桥探针双跑同哈希＋`--check` 三跑逐字节一致：static 14/14＋emu 19/19（sha256 见上）。
- `evidence_index_format` blob 覆写工作树实跑 **5/5 EXIT=0**（基 HEAD=4574cfc7）。
- 提交 dc76b0ef（9 文件，window_stage commit）；提交后核验＝EVIDENCE/TRACKS 行数与 CR 恰 1 守恒、
  台账节 R160–R165 全在零删除、他窗段落存在性全过（R164 节在案，核对模式分隔符误报一次已辨明）；
  push 1a81b67c..dc76b0ef fast-forward 成功。
- 纯取证窗全量未跑（多窗口令 2026-12-05，无测试面）。

## 号位史

- 开工 HEAD=fd80977b，台账末节 R159（JGAP-Q7-W）；班中 R160（BLIGHT-EV2）/R161（FHDRV-W）/R162（BOOLEXPR-W6）/R163（SAVELD-W2 0ebde286）/R164（HUD-EV6 4574cfc7）五窗相继先落保号，本窗多轮让号实取 R165（构造前重读 HEAD=4574cfc7 末节=164 核定；认领未落任何提交，让号干净）。
