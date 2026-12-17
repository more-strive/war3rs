# AUDIO-TAIL74-EV 任务记录（2026-12-17·续棒自任接续）

## 目标
消费音频台账轮 73（AUDIO-TAIL73-EV）沿留①＝「0x6fbe4054/407c 逐站体级（释放体孤段 498a/4964 系·表清理 4140/41d0 深内业·naked 区 [431d,43a0) 余段）＝串/表域按需」（E-0281 域件·e0281.md 轮 73 节沿留现文为准）。纯取证零码；零 REA job（零桥 capstone＋PE 直读＋档 blob 直读）；EVIDENCE.md/TRACKS.md 索引 token 零触碰。

## 对账
- 开工 fetch 后 HEAD=b4f6cb3f（FONT-EV8b 先落·font 面零交集）；落位前重 fetch HEAD=origin/main=53305d89（班中 b88b9e52 DOTA-SPECEFF6-W 第七批＋53305d89 FONT-EV8c 先落·均与本窗文件面零交集·audio 台账末节未变）。
- 台账真身（HEAD blob·纯 LF）末节现读轮 73＝取号轮 74 零撞号；沿留①现文未消费＝本窗面。
- 盘面 M/?? 件全数＝他窗在途/BLOBFILE 伪影（spell 消费窗 M 面·e0294 件·tr-font M 面·dota_lane_probe_tmp.rs）＝零触碰零代修；共享档增量全部自 HEAD blob（53305d89）构造（BLOBFILE·显式 --base·免工作树合并）。

## 证据 ID 与查库
- 域件＝E-0281（e0281.md）。命中即引：事实㊲（释放体三站 census＋「与 T2 2060 同形推断」）＋事实㊱（槽表 vt+8＝4500/4530）＋事实㊳（表清理体对）＋事实㊶（naked 区两站）＋事实㊸㊹（轮 73 正名面）。空洞＝释放体带/摘除体/deleting 槽/微体带体级＝本窗铺面。零新 E-ID 零新 raw（增补节挂 e0281）。

## 实现/取证范围（定谳三事实·事实㊼–㊾，详见 e0281.md 增补注记 2026-12-17 AUDIO-TAIL74-EV 节）
- **㊼ 释放体带＋vt+8 槽带＋微体带 [4910,4b30) 全谱 19 体 extents 全钉**：4950/4980＝CB/CL 条目引用计数释放体（13 条＝dec [esi+0x18]→6980/6a00 摘除→[表]vt+0 节点释放＝**轮 72 ㊲「与 T2 2060 同形推断」证实**；E8 恰 3＝模型域孪生三站 {6f181255·6f18461a·6f18463d}/{6f181242·6f18483a·6f18485d}）；4910/4930＝表 teardown 体（8 条＝容器清理+三零）；4500/4530＝vt+8 deleting 槽体（18 条＝表清理→flag&1→#403 "delete"）；微体带 13 体（掩码/三零/双零/锚空态重装/锚重置/读值）＝全三通道零运行期入口。
- **㊽ 摘除体 6980/6a00＝节点双框摘除体正名**（各 46 条＝{+4,+8} 桶框对＋{+0xc,+0x10} 表框对 各一标准摘链回挂·零调用零释放＝T2 3700 摘除同位；E8 恰 2＝{495e∈释放体·4af9∈erase}/{498e·4b19}＝摘除双路）；4af0/4b10＝摘除+释放体（13 条＝RemoveAndRelease 路径）。
- **㊾ 表清理孪生闭包＋naked 区全清**：41d0 真界 [41d0,4260) 47 条 ret@425f＝4140 孪生（助记形逐位相等）；4140/41d0 E8 恰 1 {4506}/{4536}＝唯一 caller＝vt+8 deleting 槽＝表清理调用闭包；naked 区 [4294,43a0) extents 全钉（4260 21/42a0 21/42e0 22/4320 22/4360 7/4380 7）＋六段 pad 全 int3＝全区零未解体。

## 资源/REA 依赖
- Game.dll sha256 e04d1716…0c3a（探针 S0 断言）；零桥 capstone（Image 类）＋PE 直读；零 REA job；侦察件 .local/audio-tail73-ev/recon5.py（不入仓）。

## 未决项（沿留移交·轮 75 起）
①释放体 4950/4980 caller 宿主体级（模型域 0x6f1812xx/0x6f184xxx 六站归属）＝模型域按需；②静态 float 0x6fbe4018 读面＝按需；③T2 插体/工厂两段舞步与查体走链执行级对拍＝串/表域按需；④节点 dtor 其余 caller 宿主体级（0x6f1a1e60/0x6f1a2160/0x6f1a2140/0x6f1a1cf0 带）＝串/表域按需；⑤61c0/45e0/3ea0 PROPARRAY 域体级＝串/表域按需；⑥uc sim1 干净复跑（17/17）＝内存富余窗（R73 护栏两拒在案）；⑦轮 69/70 沿留原样接转（FUN_6f13c6f5 容器真界＝模型域／父类布局层间关系／FUN_6f133580 记录基节类归属＝枚举域／轮 61 勘误候选三件＝e0336·e0250 归属窗）；⑧孤体子图运行期判别＝运行期他机。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_audio_tail74_ev.py：首跑 **6 红**全自身钉值缺陷（4500/4530 漏计自空守卫 2 条〔16→18〕·4360/4380 E9 尾体 body_end 扫描器局限改 jmp 终界＋pad int3 双钉·4a90/4ab0 手数漏 4〔7→11〕·机器读数为准逐笔修正）；修正后 **137/137·0 red**；--write 双跑＋--check 复跑同哈希 sha256 `771fbf0c587e6099d9b7777c2ab23e473f2c21c9a5bb942fa49b3d50b5169374`（--check 口径 138 含 summary_hash 检·0 red）；摘要 evidence/summaries/audio-tail74-ev.txt 12 行纯 LF。
- 定向口径；全量未跑（多窗口令）。纯取证零 crates（cargo 门不适用）。

## 账目
- docs/evidence/e0281.md（增补注记 2026-12-17 AUDIO-TAIL74-EV 节·BLOBFILE 自 HEAD blob 53305d89 纯 LF 尾追加·显式 --base）
- .zcode/plans/audio-asset-ledger.md（轮 74 节·BLOBFILE 同口径）
- docs/tracks/tr-audio.md（前沿行 1:1 锚替换·LF blob 行数守恒 11 行·自 HEAD blob 构造）
- evidence/parsers/probe_audio_tail74_ev.py（新件）＋evidence/summaries/audio-tail74-ev.txt（新件）
- .zcode/plans/audio-tail74-ev-20261217.md（本记录·新件）
- EVIDENCE.md/TRACKS.md/crates/ 零触碰；他窗在途件零触碰零卷入；工作件留 .local/audio-tail73-ev/（recon5/build_blobs74）不入仓。
