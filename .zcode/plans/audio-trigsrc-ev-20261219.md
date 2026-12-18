# AUDIO-TRIGSRC-EV 任务记录（audio 台账轮 85·对账勘正小面·纯取证零码）

- 开窗：2026-12-19，调度派工（audio 线对账勘正窗·GLM-5.3-Flash）；调度基点 HEAD=ff7c6420＝开工 fetch 同值（origin/main 同点）。仓库 D:\code\GameCode\war3rs 分支 main。
- 任务面：audio 台账轮 84 沿留⑥「站 5『触发源未证』注记陈旧候选＝归 e0231 域窗」——本窗即该域窗。读 e0231 核转注记（「触发源臂已闭」）与站 5 陈旧注记原文，查库复核触发源臂闭合证据链；成立则落勘正笔＋台账轮 85 收口。
- 开工对账：台账真身（HEAD blob 纯 LF·CR=0）末节现读轮 84＝取轮 85 零撞号；`AUDIO-TRIGSRC-EV` 全库零命中；任务面未被任何已落库提交消费（git log 核对）。盘面他窗在途件：battle-parity-ledger.md／e0278.md／tr-battle.md 三件 M（CARRY8 BLOBFILE 伪影候选）＋probe_render_sdbhost4_ev.py／render-sdbhost4-ev.txt 两 ?? 件（RENDER-SDBHOST4-EV 在飞）＝零触碰零卷入。

## 目标与裁定

- 站 5 注记原文（grep 定位逐字）：`crates/war3/src/bin/game_client/world_build.rs:891-892`（step_9 开跑站链注释）「// 5. 开跑站链（--open-gate 显式注入：F3 三站 NONE→JOINED→STATE_3→PLAYING；」＋「//    触发源未证=E-0231 新沿留——war3_game 同纪律）+ 缓冲种子。」
- 查库复核结论＝**机器读数复核成立**：该注记引用的「E-0231 新沿留」（回调 FUN_6f310900/6f310990/6f3107d0/6f310870 所属 CNetEvent 类名与触发源）两臂已在档闭；站 5 注记「触发源未证」措辞陈旧成立，落勘正笔。
- 处置：e0231.md 落勘正笔（历史节原文不回改）；注记翻面归写码注记窗（本刀纯取证零码·零触碰 crates）；台账轮 85 节收口；tr-audio 前沿行 1:1 替换。

## 证据 ID 与依赖

- 闭合链五源 join（查库先行·零 REA job 零重证）：
  - e0231.md 核转注记（2026-12-18 AUDIO-OPENCHAIN-EV audio 台账轮 83：触发源臂/类名臂在档闭）；
  - e0338.md G3：slot55 尾段 GameStart 发送站 0x6f2bd99c 三站字节裁决＝真发送＋FUN_6f310900 direct callers=[] 负结论（L87）；
  - e0231.md 增补跳表行（L653）：0x10 GameCreate→0x6f3107d0／0x15 GameJoin→0x6f310870／0x1b GameStart→0x6f310990／0x1c GameReady→0x6f2f7850/cb 0x6f310900（→state 4 PLAYING）四回调行全名；
  - e0279.md 消费注记二十①（L1110）：S1b 钉值逐项（跳表槽 [0x6f30acd0+0x6c] 块 0x6f30a428＝push cb 0x6f310900＋push 类键串 0x6f987550='CNetEventGameReady'＋call 宿主包装 0x6f2f7850＋jmp 复位 0x6f30aa8d·包装体类键站 mov [ebp-0x1c],0x4009007f@0x6f2f7880·FUN_6f310900 E8/E9 双零）；
  - 既有探针 `evidence/parsers/probe_audio_openchain_ev_r83.py` S1b 断言组。
- RTTI 旁证：e0199 51 类表 CNetEventGameReady＋e0002 全类表（L1526）。摘要旁证：evidence/summaries/audio-openchain-host.txt（L9-10）／e0338ev3-loadchain-ev3.txt（L43·0x1c→0x6f30a428）／e0231-worldstart-event.txt（L40·0x1c GameReady→0x6f2f7850→cb 0x6f310900）。
- FUN_6f310900／0x6f310900 两形全库检索命中闭合。Game.dll sha256 e04d1716…0c3a（探针内置核验·未另行读 PE——本刀零 PE 读取）。

## 实现范围

- 落账目件四件：docs/evidence/e0231.md（勘正笔节·BLOBFILE 自 ff7c6420 HEAD blob 纯 LF 尾追加·显式 --base）；.zcode/plans/audio-asset-ledger.md（轮 85 节·BLOBFILE 同款）；docs/tracks/tr-audio.md（前沿行轮 85 1:1 锚替换·行数守恒 12 行）；本任务记录新件。
- 勘正笔内容：原称谓逐字＋勘正依据（两臂闭合链）＋原宿主正名（FUN_6f2bd430＝CLoading 槽55 装载进度回调体〔E-0338 G3 称谓〕＝「装载屏逐帧体」〔E-0279 消费注记二十称谓〕·两称谓同体·类名面 join＝CLoading〔e0017 控件名表域〕）＋裁定与归属（翻面归写码注记窗·同措辞族余件范围外登记）。
- 零码零 crates 触碰；零新探针零新 raw 零新 E-ID；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台。

## 验证结果

- 机器读数复核＝既有探针 `probe_audio_openchain_ev_r83.py --check` 复跑 **38/38** EXIT=0（基线哈希 37f1e4b0…db70adc3 在档·本窗复跑全绿零漂移）。
- cargo 门不适用：EVIDENCE.md/TRACKS.md 索引 token 零触碰＝evidence_index_format 不适用；纯取证零 crates。**全量未跑（多窗口令）**。
- blob 构建核验：三 blob 均 CR=0、UTF-8 合法、尾终止符完整；tr-audio 行数守恒（12 行）；台账 +7 行；e0231 +7 行（空行＋节头＋空行＋四 bullet）。

## 未决项与移交（轮 86 起）

- ①同措辞族注记翻面（world_build.rs 站 5＋war3_game.rs:495＋main.rs:86＋session_runtime.rs:16＋netsession.rs:8＋world_entry.rs:23 模块档头＋frame_driver.rs:38·197·213）＝写码注记窗按 e0231 勘正笔消费（本刀已裁定不代修）；②读方两体体级（FUN_6f315d10/FUN_6f3298c0）＝UI 域按需登记不展开（承轮 84 ①）；③产品忙位缺席面（不造·与 E-0151 接线窗合并考量）；④bit3 清掐样本/bit9 置重播＝既有未决维持；⑤E-0151 只登记不领维持；⑥menuflow 两 lib 测试补验＝归破编译修复窗。
- **轮 84 沿留⑥就此闭合·本刀落库即收班不自任接续〔落库即补位制〕**。
- 工作件（增量文本/构建脚本/blob）留 .local/audio-trigsrc-ev/ 不入仓。

## 收班回填（提交后追记）

- 主刀提交＝**e5aa5b6e58c8**（4 files·+55/-1·读回核验过：tr-audio 前沿行轮 85 在档·e0231 勘正笔节在档·台账轮 85 节在档）。
- **班中基点前移实况**：blob 首建自 ff7c6420，提交前重 fetch 发现 HEAD 前移至 **837f1bd8**（RENDER-SDBHOST4-EV render R205 落库·其 ?? 两件收编入库）＝与本窗三共享档 diff --stat 零交集逐笔自核＝blob 自 837f1bd8 HEAD 重建（三 blob sha256 与首建恒等 e14a7939…/172c1319…/ff654e08…＝内容零差）·commit 实际 --base=837f1bd8。主刀提交消息与上文「BLOBFILE 自 ff7c6420 HEAD blob」句系首建基点快照措辞＝实际落位基点为 837f1bd8（blob 字节恒等·勘正候选在此登记·历史节不回改）。
- fetch 通道班中遇 TLS 瞬态（unexpected eof）＝refs 已更新（origin/main==HEAD==837f1bd8）·按代理/直连瞬态先例未阻塞流程；push 时再遇即重试循环。
- 同窗让号/撞号：零（audio 台账轮 85 与 render R205 异台账异号）。
