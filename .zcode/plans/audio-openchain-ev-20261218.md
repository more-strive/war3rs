# 任务记录：AUDIO-OPENCHAIN-EV（audio 台账轮 83·静音带沿留两件取证窗·纯取证零码）

- **日期/窗型**：2026-12-18·调度派工 audio 线取证窗（GLM-5.3-Flash）·ZCode 派工体系窗。
- **目标**：消费 audio 台账轮 82 节沿留移交①②两件——①开跑站链相对带界（触发源未证＝E-0231 沿留）静态走查；②`FUN_6f339520(0)` own-body/站级取证＋产品侧对位（LoadingProgress 起点站）走查。登记面＝e0279.md 增补节（消费注记号＝档全局序现读取号）＋E-0231 相关节核转注记。
- **证据 ID 与依赖（查库先行·命中即引）**：
  - E-0238（`e0238-progress-chain.txt`）：FUN_6f1c5bb0 全伪码（FUN_6f339520 首调用站＋进度 0.01）＋0x6f2b3590 xrefs 44 站（其中 8 站∈FUN_6f1c7fe0 extent）＋extent [0x6f1c7fe0,0x6f1c83f6)。
  - E-0211 J3（raw `out-20261114052555-job-qn8o.json`）/R81 对账窗摘要（`audio-w12-silence-host.txt`）：带宿主站序＋保存站 0x6f1c802e/恢复站 0x6f1c83e0/展开函子 0x6f8bde40＋S2 带界裁决。
  - E-0279 增补⑯①（`e0279d_static.py` 1a:* 五钉）：保存体/恢复体/位读取原语/调用面/FUN_6f339520 own-body（`mov [0x6fb69498],ecx`＋E8 恰 3 站）——own-body/站级主体在档，本刀只补空洞。
  - E-0231 增补（e0231.md L653 跳表行＋L114 F3 转移站＋L116 勘正）：触发源链在档闭（0x1c GameReady→cb 0x6f310900→state 4 PLAYING；FUN_6f1cd500 旧读法撤销）。
  - E-0338 G3（e0338.md）：slot55 尾段 GameStart 发送站字节裁决（0x6f2bd99c 三钉·宿主 FUN_6f2bd430）＋FUN_6f310900 direct callers=[]。
  - E-0167 事实④/E-0313：FUN_6f352800＝CGameUI 惰性单例带（PDB 锚 CGameUI.cpp:0x373/375/377＋四指针槽惰建站 0x6f352a12）。
  - E-0129：callers(0x6f33b540) 表含 0x6f33d840（音频广播门 join）。
  - E-0279c/d 既档钉：c:clear/set-primitive（FUN_6f329770＝位字差集联动回调）。
- **新取证（零桥 capstone PE 直读·零 REA job）**：探针 `evidence/parsers/probe_audio_openchain_ev_r83.py`（S0 哈希门 e04d1716…＋S1a 带宿主体谱＋S1b 触发源链＋S2 own-body/站级＋S2b [0x6fb69498] 域＋S3 产品源码文本断言）——侦察脚本 `.local/audio-openchain-ev/recon.py`（不入仓）先读数后落钉。
- **定谳**（详 e0279.md 消费注记二十）：
  1. 带宿主 FUN_6f1c7fe0 E8 全谱恰 58 目标 ∩ 开跑站链/记录流/暂停恢复/时钟泵 9 体＝∅＋E9 零＝开跑站链相对静音带**带外**结构性闭；触发源链零新证机械复核（跳表槽 [0x6f30acd0+0x6c] 块 0x6f30a428＝push cb 0x6f310900＋push 类键串 0x6f987550 `CNetEventGameReady`＋call 0x6f2f7850＋包装体类键站 mov [ebp-0x1c],0x4009007f@0x6f2f7880；GameStart 发送站 0x6f2bd99c 三钉）；FUN_6f310900 E8/E9 双零。⇒ 消费注记十九②「相对带界未证」臂闭合＝产品带块界与引擎对位相合。
  2. FUN_6f339520＝[0x6fb69498] 单站写体：E8 恰三站 {0x6f1c5be8∈FUN_6f1c5bb0（xor ecx,ecx＝0·E-0231 raw 伪码 `FUN_6f339520(local_14)` 系 cookie 伪影勘正；紧邻进度 0.01 站 0x3c23d70a）·0x6f1c8026∈带宿主（xor ecx,ecx＝0·保存站前一站）·0x6f352a24∈FUN_6f352800 CGameUI 惰性带（mov ecx,1→call setter→call FUN_6f33d840 音频广播门）}＋E9/imm32 双零。
  3. [0x6fb69498] 域语义定谳＝**UI 装载忙位**（全 .text 恰 4 站＝写 1＋读 3 cmp-0 门·数据节零引用·文件后备初值 1）——勘正素材：e0279d_static「进度域置 0 的姊妹全局」与消费注记十八①「进度域」旧措辞≠E-0238 进度值域（DAT_6fbe5378/537c）；历史节原文不回改。
  4. 产品对位：SLICE_START=0.01（bits 0x3c23d70a 恒等）＋phase.rs handoff 块 pump＝世界装配起点片；带块轮 82 落码沿守；触发源闭合行＋FN_EVENT_PLAYING 在档；忙位面缺席登记（不造合成位字）。
- **实现范围**：纯取证零码——crates 零触碰；EVIDENCE.md/TRACKS.md 索引零触碰（evidence_index_format 不适用）。账目＝e0279.md 消费注记二十（BLOBFILE 自 7fed655a HEAD blob 原形〔单字面 CR 混合档〕尾追加·CR 守恒）＋e0231.md 核转注记（纯 LF 尾追加）＋tr-audio 三处（待取证行追加闭合＋可写刀追加④ 带界注记翻面刀〔交独立写码窗·注记级对齐零行为〕＋前沿行轮 83）＋本台账轮 83 节＋探针/摘要两新件＋本任务记录。
- **未决项/沿留（轮 84 起）**：①读方两体体级（FUN_6f315d10/FUN_6f3298c0 cmp-0 门宿主·表族 [0x6fbe5dd0/dd8]）＝UI 域按需；②产品忙位缺席面（不造·与 E-0151 接线窗合并考量）；③bit3 清掐样本/bit9 置重播＝既有未决维持；④E-0151 只登记不领维持；⑤menuflow 两 lib 测试运行补验＝归破编译修复窗；⑥R82 及更早沿留原样。
- **对账**：调度基点 HEAD 8809fff7＝开工 fetch 同值；班中前移三笔 1908c8ea（CMDBAR-GATE3-EV battle R524）/17d6e192（RENDER-TXTNORM-EV render R188）/7fed655a（MENU-BTNKEY-EV menu R466）＝他域窗与本窗 audio 面零交集零消费；台账末节现读轮 82＝取轮 83 零撞号；`AUDIO-OPENCHAIN-EV` 全库零命中；他窗在途 M 件（用户窗 render/battle 域 windowed/world_build/tick_exec/world_entry/battle 测试族＋?? pick.rs）零触碰零卷入零代修；S3 产品锚文本 HEAD blob 与盘面双命中核符。
- **验证结果（实际输出）**：`python -I evidence/parsers/probe_audio_openchain_ev_r83.py --write` ＝ checks: 38/38（首跑 1 红＝自身钉值 imm 场≠指令起点坑〔0x6f2f7883→0x6f2f7880·在档坑族〕修正即绿）＋第二跑 --write 同哈希＋`--check` 复跑 38/38；摘要 `evidence/summaries/audio-openchain-host.txt` 5193B 纯 LF（CR=0）sha256 `37f1e4b08004519d0a64be9251d6a2f2b3be0ef6cd54a080f0d5d115db70adc3`（双跑同哈希）。零 REA job、零新 raw、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。纯取证零 crates＝cargo 门不适用；全量未跑（多窗口令）。
