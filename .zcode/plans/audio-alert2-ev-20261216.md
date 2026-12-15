# AUDIO-ALERT2-EV 任务记录（2026-12-16，音频线轮 47·纯取证零码·零桥 capstone·死窗留盘件消化窗）

## 目标
消费 audio 台账轮 45（SHOREBAND-EV）沿留移交⑥＝FUN_6f36da30 警报标签站定位（E-0279⑫ 域按需）＝定位该体在 Game.dll 的宿主函数、调用语境与警报标签语义，逐站字节钉（轮 46 沿留⑤同名面原样接转＝AUDIO-WATER-SLK-EV 未取）。轮 47 沿留①「EV22② fmt 截写勘误候选归其档裁定」不取＝须动 e0134.md 而其属避雷清单 TERRAIN-WATER-TABLE2-W 在途域（工作树 M 形他窗在途），裁定件原样接转下一窗。①Storm 域件／②⑦运行期与跨域件／④World Editor 域件／⑤单位域按需件＝本窗不取。

## 前身窗处置（开工对账）
- git fetch 后 HEAD=bf39126b（班中 ANIMA-MATRIX-EV render R112 与 CALLEEBATCH-EV battle R401/R402 先落＝与本窗三共享档零交集）；调度基点 5f1a331f。
- 前身窗 AUDIO-ALERT-EV（sess_fe31cf7b·同一面两次续跑未落库判死）：ListSessions=needs_attention〔runtime command 挂起未拾取＝卸出态会话连队列消息都不消费形态〕＋ReadSession 消息链确认其取证已完成（探针三轮收敛 144/0、任务记录已写）＋git log 本面零落库＝判死确认、零复活撞车。
- 留盘三件（.zcode/plans/audio-alert-ev-20261216.md／evidence/parsers/probe_audio_alert_ev.py／evidence/summaries/audio-alert-ev.txt）按死窗留盘件配方消化＝探针 --check 复证 144/0（摘要 sha256 e06df3fdf4eb83d1bcb065f27d43e76e7890cb8d3f47ddb2c8f98b58b5234a9e 与其任务记录一致）后钉值与结论全量继承；留盘三件零触碰不提交；本窗独立归档探针＋摘要＋任务记录落库。
- 台账末节现读（HEAD blob）轮 46＝取号轮 47；同台账 TERRAIN-WATER-TABLE2-W 轮 47 名义在途＝落库前现读复核零撞号。

## 证据 ID 与依赖
- 消费/引用（查库先行命中即引，零重复取证）：E-0279（增补①②⑫ 域·本窗增补㉙归属档）、E-0134（增补 AUDIO-EV15 七宿主卡③）、e0129-audio（callers=36）、e0264（FUN_6f363d50 目标指示环）、e0318（FUN_6f364120 单位指示器）、e0250（FUN_6f76fab0 基面高）、e0235（FUN_6f771f7a sqrt）、e0257（fourCC 0x73707269 位形）、e0253（FUN_6f03b720）、e0213（增补 CTARGET-TAIL-EV R398：FUN_6f1b9690/FUN_6f037350）。
- 新增（本窗零桥·前身窗取证继承归档）：E-0279 增补㉙（e0279.md 尾追加）＋摘要 evidence/summaries/audio-alert2-ev.txt＋探针 evidence/parsers/probe_audio_alert2_ev.py。
- 无 REA job（零桥 capstone 全程）、无新 raw、无新 E-ID 号（增补㉙归属 E-0279）。

## 资源/REA 依赖
- Game.dll（testdata/WarcraftIIIFrozenThrone，sha256 e04d1716…0c3a 探针内断言）＋War3.exe 哈希门（487622df…5e0f2）。零桥 capstone 全程（probe_ui_audio_render_tail_static.py Image 复用）；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 实现范围（定谳要点·e0279.md 增补㉙ 六件）
1. 谱系六体界全形：A=FUN_6f36da30 [0x6f36da30,0x6f36e00d) 349 条 ret 0x10 无 SEH（警报族第三执行体）／B=FUN_6f36e010 225 条／D=FUN_6f36e2d0 分派体 137 条 SEH ret 8／C=FUN_6f36e480 338 条 SEH ret 0x10／S=FUN_6f36e8e0 邻近小体非本族／P=FUN_6f36e940 批处理总装 81 条 SEH ret 4；六体体摘要 sha256 全钉。
2. WayPoint 串 0x6f98de68＝"WayPoint\0RallyIndicatorDst\0RallyIndicatorSrc" 三连串＋串邻域 RallyZOffset/CmdRally/CRallyPoint/CAbilityRally＝**警报标签 WayPoint＝集结点指示族播报**；五站同址同串。
3. 五站门控语境（arg4 门 cmp [ebp+0x14],0 五门逐站字节钉）＋播音（FUN_6f33bc20 LOOKUP 五站同靶）＋尾调分型成对（A→FUN_6f363830／B→FUN_6f363d50 目标指示环（e0264）／C→FUN_6f364120 单位指示器（e0318））＝arg4 门同控两路。
4. 分派链 P→D→{C×2/B/A}＋'lag+' 0x2b61676c 门四件套＋**批处理静默语义（P 环 arg2 恒 0→执行体 arg4 恒 0→五站门静态全图恒关＝播音+尾调恒跳过·槽更新照走）**＋P 上游恰 3 站（FUN_6f2754b0 双臂过门 edi 记录/败 NULL＋FUN_6f34e780 挂起清理器 [esi+0x270] 旗门→取记录→清旗）。
5. 负结论三通道：六体 imm32 全文件 0／E9 尾跳 0／E8 白名单 A=1/B=1/D 真站 1+字节巧合 2/C=2/P 真站 3+字节巧合 1/S=6（他域）。
6. A 三点采样常量（[0x6f97b4a0] 首元 10.0f／[0x6f95fe88] 首元 7.0f／[0x6f950d8c]=1.0f sqrt 归一化）＋walkable 双面＋[ebx+0x598]/+0x59c 256 槽环形表（stride 0x1c）；S9 站-宿主归属机械断言 13 件（本窗增强）。

## 未决项（沿留·轮 48 起）
① 三执行体 this+0x598 槽表条目全布局深内业＋四协作体（FUN_6f361f90/6f360800/6f660f20/6f369750）＝对局交互域按需；② FUN_6f2754b0/6f34e780 深体与 [esi+0x3bc]/[esi+0x270] 域语义、FUN_6f273290 与 "Async set local leader…" 串域＝对局交互域按需；③ arg4=1 响铃面调用方＝静态图外＝运行期他机纪律；④ 8 字节双 CC 0x73707269/0x72616c6c 语义名＝按需；⑤ EV22② fmt 截写勘误候选归其档裁定（e0134 域＝TERRAIN-WATER-TABLE2-W 在途域零触碰不取·原样接转）；⑥ R46 沿留②–⑧原样接转（Storm!578 内业＝Storm 域／[0x6fbb81d4]＝跨域他机／CTextureListUndoable＋两体业务名＝World Editor 域／采样体深内业＝单位域按需／TR-HARNESS／E-0151 等）。

## 验证结果（实际输出）
- 前身探针 `python -I evidence/parsers/probe_audio_alert_ev.py --check`＝`checks: 144 total, 0 red`（摘要 sha256 e06df3fdf4eb83d1bcb065f27d43e76e7890cb8d3f47ddb2c8f98b58b5234a9e）＝钉值真字节复核通过。
- 本窗探针 `python -I evidence/parsers/probe_audio_alert2_ev.py --write`＝`WROTE evidence/summaries/audio-alert2-ev.txt (189 lines)`＋`checks: 157 total, 0 red`（前身 144 继承＋S9 增强 13）；双跑＋--check 三跑同哈希 sha256 `18d8bed40e2edc45ba132cde6182c17a912df21f8735593422ffc7b2f543936a`；摘要 189 行纯 LF（LF=189/CR=0）。
- 自检红＝blob 构造脚本断言 2 笔全自身缺陷（tag 名不配／LINE 7 尾断言漏右括号）逐笔修正＝「自检红先核自己钉值」先例续证；探针本体零红（钉值经前身窗三轮收敛后全绿继承）。
- 全量未跑（多窗口令 2026-12-05；纯取证零 crates 无 cargo 门）；evidence_index_format 未跑＝EVIDENCE.md/TRACKS.md 索引 token 零触碰。
- 行尾守恒：e0279.md blob＝LF 1064→1077＋孤立 CR 1 字节保留；台账 blob 纯 LF 447→455；tr-audio.md blob 纯 LF 11 行守恒；探针/摘要/任务记录纯 LF 新件。

## 共享文件改动
docs/evidence/e0279.md（增补㉙·BLOBFILE 自落位前 HEAD blob 纯 LF 尾追加·显式 --base）、.zcode/plans/audio-asset-ledger.md（轮 47 节·BLOBFILE 同口径）、docs/tracks/tr-audio.md（待取证行尾追加已闭段＋前沿行 1:1 替换·BLOBFILE 同口径）；新件 evidence/parsers/probe_audio_alert2_ev.py、evidence/summaries/audio-alert2-ev.txt、.zcode/plans/audio-alert2-ev-20261216.md。EVIDENCE.md/TRACKS.md 零触碰；crates/ 零触碰；前身留盘三件零触碰不提交；他窗在途件（盘面 M 与未跟踪）零触碰零代修零卷入。
