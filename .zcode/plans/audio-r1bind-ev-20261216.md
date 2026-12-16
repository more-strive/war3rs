# AUDIO-R1BIND-EV 任务记录（2026-12-16·audio 台账轮 61·纯取证零码）

## 目标
消费轮 60 沿留⑧「R1 单位挂接站＝原样大面另刀」＝e0281.md R1 残留面（L174-176）
主问闭合：CUnit vt+0x1ac（FUN_6f66c930，「132 调用」）内单位模型创建的具体调用
铺面取证——体界/调用站 census＋容器归函＋0x6f63eXXX 子初始化族全图＋挂接链定谳。
取证窗只铺这一个子系统面；大面允许分批（本刀＝普查骨架＋首批体级定谳，余量沿留）。

## 证据 ID / 资源依赖 / REA 依赖
- 基准目标：testdata/WarcraftIIIFrozenThrone/Game.dll sha256
  e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（开工首动核符；
  探针 S0 内置断言）。
- 既有证据（命中即引，零重证）：E-0281 事实A（raw
  evidence/raw/out-20261118141259-e0278c-openwrap-xrefs-r27t.json＝FUN_6f66c930
  Ghidra 全尸 17444 字符）；docs/evidence/e0336.md L127/L183/L301/L405；
  e0332.md L28/L142；e0340.md L31/L102/L334/L358；e0250.md L676/L881；
  e0318.md L256/L258；e0257.md L583；evidence/summaries/e0250g-agile-judgement.txt
  L132。
- REA job：零（零桥 capstone＋PE 直读全程；桥状态未动）。

## 实现范围（取证面；零行为代码）
新定谳八件＋附两钉，登记 docs/evidence/e0281.md 增补注记 2026-12-16
E0281-R1BIND-EV 节：
1. FUN_6f66c930 体界定谳＝[0x6f66c930,0x6f66d98c) 4180B；真尾 0x6f66d989
   ret 0x10；E8 恰 160 站/129 目标；E9 恰 1（体内分支）；vt call 42。勘误候选两件
   （归 e0336 域窗，不翻原文）：F6b-2「平 ret 0x6f66db17 caller 不清栈」与
   「3494B」均失字节支撑；「132 调用大体」升格。
2. 攻击型 switch 跳表数据 0x6f66d98c（六 dword 站址＋索引表 dispatch=value−1）。
3. 0x6f63e 族 14 体全图＝同构 196B SEH 攻击/能力子对象工厂（唯 getter 异；
   caller 双宿主 {FUN_6f653220,FUN_6f66c930}＋三体初始化器独占；零槽）＝R1
   「向量=0x6f63eXXX 子初始化族」定谳（非模型挂接）。
4. FUN_6f6355e0＝类别消息 0xd01a1 双通道投递体（40B；E8 caller 恰 41 站）。
5. [unit+0x38] 句柄挂接解除/安装对 FUN_6f635a60/FUN_6f632c80＋FUN_6f635b20
   [unit+0x2c] word 写体（caller 普查全清）。
6. 尾邻体 [0x6f66d9b0,0x6f66db18) 360B＝游戏常量懒缓存初始化体（新认体＝勘误
   候选真身；caller 恰 1＝FUN_6f66b840）。
7. FUN_6f634ef0＝放置+精灵装配体（552B；vt+0xd8 十一栈参序＝e0250 L881 勘误
   候选，归 e0250 域窗）。
8. FUN_6f6a0d80＝建精灵体（210B；挂接链终站 FUN_6f1850d0(desc+0x20)→
   [unit+0x28]）＝R1 主问链闭合：
   FUN_6f66c930@0x6f66ca86→FUN_6f634ef0@0x6f634f2a→FUN_6f6a0d80@0x6f6a0dad
   →FUN_6f1850d0(desc+0x20)→[unit+0x28]。
附：thunk 0x6f359880=jmp FUN_6f3a7880；Ordinal_504（strtok_s）thunk
0x6f12068e=jmp [0x6f94e6bc]（IAT 槽新钉）。

## 未决项 / 沿留移交（轮 62 起）
①FUN_6f6b5890/FUN_6f6bb630（0x6f6b 带两建精灵宿主）体级＝挂接域按需；
②FUN_6f1850d0 体级＋desc+0x20 填充源（FUN_6f65a140/FUN_6f65aea0 记录装载→
file 列→模型缓存链）＝挂接链深内业按需；③尾邻体三常量键业务名＝常量域按需；
④勘误候选三件归属窗处置（e0336 两件/e0250 一件）；⑤FUN_6f6355e0 41 宿主逐宿主
面＝能力/订单域按需；⑥vt+0x1ac 另四宿主 re-init 族＝消费按需；⑦轮 60 沿留
①–⑤⑦原样接转（WE/动画/OE 域）。

## 验证结果（实际输出；全量未跑〔多窗口令〕）
- 探针 evidence/parsers/probe_e0281_r1bind_ev.py：
  - `--write` 双跑：`checks: 102 total, 0 red`，两跑同输出 sha256
    `2f3264ece066ba4c0045cc49bd301bdf95d869d2ba0a6cfb49af2b286f309e10`（摘要
    evidence/summaries/e0281-r1bind-ev.txt 36 行纯 LF，两跑覆写同哈希）。
  - `--check` 双跑：`summary_hash_match=True`（同上哈希），`checks: 103 total,
    0 red`（含 summary_hash 检）。
- 自检红两轮 12 笔全自身钉值/窗口缺陷（线性窗跨界吞尾邻体站／`t=="ret"` 判词
  对不上尾随空格／站址↔容器址混淆三笔／vt+0xd8 seq 漏 mov/lea 交错／ret0x10
  窗跨界吞邻体两笔／s4/s8 窗跨界两笔／E9 站址误写容器址），逐笔真字节修正＝
  「自检红先核自己钉值」先例续证。
- 纯取证零 crates：cargo 门不适用；evidence_index_format 未跑（EVIDENCE.md/
  TRACKS.md 索引 token 零触碰）。

## 红线遵守
零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 OCR/图像、零 unicorn/
执行台、零 crates 触碰；共享档增量全部从落位前一刻 HEAD blob 构造（BLOBFILE·
显式 --base）；他窗在途件零触碰零卷入（BATTLE-PWIRE-W 四件 M／render 三件 M／
盘面未跟踪件）。

## 账目
- docs/evidence/e0281.md（增补注记 2026-12-16 E0281-R1BIND-EV 节；BLOBFILE·
  显式 --base；blob 纯 LF 313→327 行）
- .zcode/plans/audio-asset-ledger.md（轮 61 节；同口径；546→554 行）
- docs/tracks/tr-audio.md（前沿行 1:1 锚替换；11 行守恒）
- evidence/parsers/probe_e0281_r1bind_ev.py（新件 LF）
- evidence/summaries/e0281-r1bind-ev.txt（新件 LF·36 行）
- .zcode/plans/audio-r1bind-ev-20261216.md（本记录·新件 LF）
- 工作件留 .local/audio-r1bind-ev/（recon1–3 脚本/输出/blob 件/增量件）不入仓。
