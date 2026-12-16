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

## 续棒轮 62（2026-12-16·AUDIO-R1BIND2-EV·消费轮 61 沿留①②）
目标：R1 挂接域余面＝FUN_6f6b5890/FUN_6f6bb630 两建精灵宿主体级＋FUN_6f1850d0 体级＋desc+0x20 填充源。
定谳四件（详见 e0281.md E0281-R1BIND2-EV 节·事实⑨–⑫）：FUN_6f6b5890 弹道请求装配体（221B；FUN_6f6a0d80 建弹道精灵＋'+agl' 门 Agile 借出＋FUN_6f18ecb0(0x6f6b7cf0) 回调登记；caller 恰 3）；FUN_6f6bb630 弹道重铸体（468B ret 0x1c SEH；栈组 desc→FUN_6f6a0d80→FUN_6f184f00→FUN_6f6bc120；caller 恰 2）⇒FUN_6f6a0d80 三宿主全图闭（单位创建/弹道装配/弹道重铸）；FUN_6f1850d0 双池精灵工厂（218B；ECX 仅池分支键·非零池 0x6fbe3d88/TD 0x6f964830/vt 0x6f96485c/FUN_6f180800，零池 0x6fbe3d9c/TD 0x6f964948/vt 0x6f9648d4/FUN_6f180770＝e0149 CSpriteMini_ join；模型绑定=desc+0x2c/0x30 句柄对→FUN_6f050d00→FUN_6f33def0 链＝沿留；caller 33 站 26 容器）；块+0x20 源链闭＝FUN_6f638010 块 ctor [块+0x20]=1 缺省＋FUN_6f65aea0 写站谱零 +0x20（ebx 单次 +0xa0·站 0x6f65b221 实为块+0xc0）＋FUN_6f65a140 补写零⇒创建路恒走非零池·CSpriteMini_ 支不可达；块 ctor caller 恰 8（创建/morph/re-init/AI 四域）；块+0x1c 源=FUN_6f64c5f0（node+0x218）。
验证（实际输出）：探针 evidence/parsers/probe_e0281_r1bind2_ev.py --write 双跑＋--check 双跑同哈希 sha256 b200c3d7d94b764e49e3a54c543eaebb33b282d812dc9b7f4f78aafae15ec075（62/62；--check 口径 63 含 summary_hash 检；摘要 evidence/summaries/e0281-r1bind2-ev.txt 21 行纯 LF）；自检红一轮 1 笔（SEH handler push imm32 操作数址 0x6f6bb636 误钉 0x6f6bb635）真字节修正。全量未跑〔多窗口令·纯取证零 crates〕。
账目：e0281.md 增补 E0281-R1BIND2-EV 节（327→336 行）＋audio 台账轮 62 节（554→562）＋tr-audio 前沿行（11 行守恒）＋探针/摘要两新件＋本记录追节；BLOBFILE 显式 --base；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 crates。
沿留移交（轮 63 起）：①FUN_6f33def0 体级＋desc+0x2c/0x30 句柄对业务名＝挂接域②FUN_6f184f00 体级＝精灵域③FUN_6f6b5970/6f6b5a40 体级＝弹道域④FUN_6f6b7cf0 回调体⑤FUN_6f6b8a40 体级⑥块+0x20/0x1c 语义正名＝记录域按需⑦勘误候选三件＝归属窗⑧轮 61 沿留③⑤⑥与轮 60 沿留接转。

## 续棒轮 63（2026-12-16·AUDIO-R1BIND3-EV·续棒 2 上限·消费轮 62 沿留①·R1 挂接站域三刀全闭）
目标：FUN_6f33def0 体级＋desc+0x2c/0x30 句柄对业务名＝模型绑定真链精化。
定谳五件（详见 e0281.md E0281-R1BIND3-EV 节·事实⑬–⑰）：FUN_6f33def0 48B 转发壳（ret 0x18 六栈参·三站 6f186a90/6f186d30/6f3393e0·本体零 edx 消费＝edx 穿透·E8 恰 12 站含 attach 三体）；FUN_6f6a0d80 绑定尾垫栈形（五调用全不弹栈⇒六栈参恰平衡＋头门空串跳尾）；三原语（FUN_6f050d00 jmp thunk/FUN_6f0516f0 14B char* getter/FUN_6f051310 88B RCString intern 赋值）；FUN_6f3247b0 19B 无参键查表 getter＝键串 modelPath（0x6f98a92c 字节钉·FUN_6f327020 gameplay-var 表）；块+0x2c 业务名＝modelPath RCString（FUN_6f65aea0 站 0x6f65b0f6-ff intern 赋值·FUN_6f186a90 头 mov edi,edx＝edx 消费实证）⇒R1 挂接链末段闭合＝record→modelPath var→块+0x2c RCString→c_str→FUN_6f186a90(精灵, modelPath, AnimKind/Sub/Attach 标签) 内容安装→[unit+0x28] 精灵。
验证（实际输出）：探针 evidence/parsers/probe_e0281_r1bind3_ev.py --write 双跑＋--check 双跑同哈希 sha256 6e67e339d453a9c2a50afdc4921950105c3db7309816ab325e05c437f6d65fe6（51/51；--check 口径 52 含 summary_hash 检；摘要 evidence/summaries/e0281-r1bind3-ev.txt 19 行纯 LF）；自检红一轮 1 笔（mov esi,ecx 站址 0x6f33def7 误钉 0x6f33df04）真字节修正。全量未跑〔多窗口令·纯取证零 crates〕。
账目：e0281.md 增补 E0281-R1BIND3-EV 节＋audio 台账轮 63 节＋tr-audio 前沿行＋探针/摘要两新件＋本记录追节；BLOBFILE 显式 --base；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 crates。
沿留移交（轮 64 起）：①FUN_6f186a90 全体级＝精灵/模型态域②FUN_6f35a2f0 业务名＝语境域③FUN_6f051620/6f0510b0 intern 内层＝串域④FUN_6f3393e0→FUN_6f324c90 全形＝精灵域⑤轮 62 沿留②–⑥原样⑥勘误候选三件＝归属窗⑦轮 61 沿留③⑤⑥与轮 60 沿留接转。本刀为续棒 2 上限＝落库即收班。
