# AUDIO-OECAL2-EV 续棒刀任务记录（2026-12-16·audio 台账轮 59·e0281 域沿留①②）

## 目标

调度续棒令＝消费轮 58 沿留⑥接转（＝轮 57 沿留①②）两件：①0x6fb6a4d0 枚举/旗表语义与 [mgr+0x10c] 值域定谳（mgr 单例域）；②FUN_6f7592a0/FUN_6f7593b0/FUN_6f759430 三邻体体级（轮 57「CBlightPuffs 类域余面」）。纯取证零码·零桥 capstone＋PE 直读·零 REA job。首刀（对账）已按「范围已被并行窗消费」先例零行为收班 22283b09；本刀＝续棒令接派实刀，取号轮 59 零撞号（台账末节现读＝轮 58）。

## 证据 ID

- 主档：docs/evidence/e0281.md 增补注记 2026-12-16 E0281-OECAL2-EV 节（定谳 A–G＋验证与沿留）。
- 探针：evidence/parsers/probe_e0281_oecal2_ev.py（160 checks·--write 双跑＋--check 复跑同哈希 sha256 f9beae17c5918706d01c01f4c2a1c02669af249da73dd9160b74648f6c9c4be2）；摘要：evidence/summaries/e0281-oecal2-ev.txt（27 行纯 LF）。
- 命中即引用（零重证）：e0281 R57 定谳E/A/B；e0229 L462/463；e0241 L24（.doo 三表全谱·RTTI 走链 join）；e0279 L547/L578/L594/L492＋增补⑳（SM 注册原语/X 槽语义）；e0321 L42（配置档表边界）；e0332 L151（FUN_6f12fb80 速率体）；e0314 摘要 L129；R55 三通道负结论先例。

## 资源/REA 依赖

零 REA job、零新 raw、零新 E-ID；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。全部读数＝Game.dll 静态字节（capstone 解码＋PE 直读＋RTTI COL/TD 走链），Game.dll sha 门＝探针 S0 内置断言（e04d1716…0c3a 过）。

## 实现范围（定谳八件·详见 e0281 增补节）

- A：0x6fb6a4d0＝7 项调试旗表（默认 {0,0,0,0,0,1,1}·idx7..9＝邻接静态无访问站＝轮 57「表 10 项」读法订正·登记不翻原文）＋交替名表 {cmd@8k+0x6fa53878, desc@8k+4}＝wenodel/mmhires/mmfilter/wenoanim/debugimageload/combinecliffs/desthm 七命令全语义吻合读侧。
- B：三访问原语＝getter FUN_6f703e20／翻转写体 FUN_6f705ee0（无序言短体·三通道全零死孪体）／消息翻转写体 FUN_6f707c00（'%s turned %s'＋SMVerbose 空体 join·imm32 恰 2）。
- C：注册环 FUN_6f707f00＝SM 控制台七连注册（registrar FUN_6f179ce0·X 槽 3=整/内容=旗索引·标签 'WorldEdit'·handler=FUN_6f707c00）＝命令分发机制全链闭合。
- D：读者谱九站索引图（idx3=动画禁用门互证·idx1 三站宿主静态不可达·idx0/2/4 无读者·idx5=cliff 域）。
- E：idx6 消费四体⇒**[mgr+0x10c] 值域定谳＝tbl[6]（desthm 旗）缓存·域 {0,1}·ctor 取 1·CDoodads vt+0x94（FUN_6f758b30）读比刷新**（FUN_6f75e0c0 刷新链）。
- F：三邻体 RTTI 精化＝FUN_6f7592a0=CDoodads vt+0x28（birth/death 状态机·跳表 8 项·FUN_6f759200 同构异类）／FUN_6f7593b0=CWorldObjects vt+0x28（按名播放分发·bit5 门）／FUN_6f759430=非虚（CDoodads 自定义动画尾助·caller 恰 1）。
- G：附带 FUN_6f758ad0=CBlightPuffs vt+0x158 寿命批量推进体＋序言回扫坑订正（0x6f758b30 真体误归 758ad0＝func 桩/非标序言坑族新例）。
- H：静态不可达负结论＝FUN_6f752ff0/FUN_6f7240e0（idx1 读者宿主）E8/imm32/槽三通道全零。

## 未决项

无新增阻塞。沿留移交（轮 60 起）＝①FUN_6f704405 宿主与注册时机＝SM 域按需②FUN_6f75e0c0 全体级＝类域按需③FUN_6f751840/FUN_6f74e930 体级＝动画域按需④FUN_6f71d880 体级＝cliff 域按需⑤FUN_6f6f20b0/FUN_6f6f19f0 体级＝动画域按需⑥轮 58 沿留①–④原样接转（OE/WE 域按需）⑦R1 单位挂接站＝原样大面另刀。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 无 cargo 门〕）

- 探针 160/160（--write 双跑＋--check 复跑同哈希 f9beae17…c4be2·摘要 27 行纯 LF）；S0 Game.dll sha 门过。
- 自检红两轮 7 笔全自身钉值/读法缺陷（TD 名串 TD+8 误 TD+0×3／msgbase 推参站 imm32 位≠指令首×1／registrar 站数口径 6 宿主 vs 16 站混用×1／索引回扫窗 16B 不足×2）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- 行尾守恒：三共享档 blob 纯 LF（e0281 288→300 行／台账 532→539 行／tr-audio 11 行守恒 CR=0·BLOBFILE 自落位基点 4b6a8f4c HEAD blob·显式 --base）；探针/摘要/任务记录纯 LF 新件。
- evidence_index_format 未跑＝EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰零卷入。

## 账目

- docs/evidence/e0281.md（增补注记 E0281-OECAL2-EV 节·BLOBFILE）＋.zcode/plans/audio-asset-ledger.md（轮 59 节·BLOBFILE）＋docs/tracks/tr-audio.md（前沿行 1:1 锚替换·BLOBFILE）＋探针/摘要两新件＋本任务记录。
- 工作件留 .local/audio-oecal2-ev/（recon1–5/build_blobs/blob 件/三 sect 文本）不入仓。
- 提交经 scripts/window_stage.py（BLOBFILE 三件＋新件三件·显式 --base＝提交一刻现读 HEAD 必实传），禁 add -A/裸 commit。
