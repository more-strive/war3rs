# AUDIO-OECAL2-EV 第 2 次续棒上限刀任务记录（2026-12-16·audio 台账轮 60·e0281 域轮 57 沿留④⑤）

## 目标

调度第 2 次续棒（上限·落库即收班）＝候选池轮 57 沿留④⑤六件体级：④FUN_6f6f1ff0/FUN_6f6f23b0 两动画助写邻体；⑤FUN_6f709c20（F21E0 arg1 域门）/FUN_6f7011a0（随机选择体）/FUN_6f6f3a10/FUN_6f6ebeb0（容器族）。纯取证零码·零桥 capstone＋PE 直读·零 REA job。开工对账：fetch HEAD=03959544·台账末节现读＝轮 59（本窗轮 59 刀）＝取号轮 60 零撞号；候选池查库零被消费（FUN_6f7011a0 仅 e0314 语义模型 join 零体级；FUN_6f6f3a10/FUN_6f6ebeb0 仅 e0300/e0229 提及）。

## 证据 ID

- 主档：docs/evidence/e0281.md 增补注记 2026-12-16 E0281-ANIMHLP-EV 节（定谳 A–H＋验证与沿留）。
- 探针：evidence/parsers/probe_e0281_animhlp_ev.py（153 checks·--write 双跑＋--check 复跑同哈希 sha256 e8b88ac22ef27320f59f0a37a36111776887cea426795ed910674165e2f01d1d）；摘要：evidence/summaries/e0281-animhlp-ev.txt（18 行纯 LF）。
- 命中即引用（零重证）：R57 定谳A/B；e0314 L43＋摘要 L246＋e0314_models.py L198（FUN_6f7011a0 语义模型）；e0300 L3241（FUN_6f6f3a10 扩容 join）；e0229 L479（FUN_6f6ebeb0 join）；e0294 L126（Storm!405/401/403 三 thunk）；e0053 L16；e0331 L307/L251（#501/#503/#506/#509 桩）；轮 59 定谳F（F1FF0 caller join）。

## 资源/REA 依赖

零 REA job、零新 raw、零新 E-ID；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。全部读数＝Game.dll 静态字节（capstone＋PE 直读），Game.dll sha 门＝探针 S0 内置断言过。

## 实现范围（定谳九件·详见 e0281 增补节）

- A：FUN_6f6f1ff0＝三段回退播放助写体（64 条 ret 8·F50 精确→F21E0 随机→名串首 ' '/'-' 截断再试·E8 恰 5 站·非虚）。
- B：FUN_6f6f23b0＝全局动画名注册表重建＋'Stand' 注册表播放（240 条·0x6fbedd9c 带 stride 0x68 {flag,名}·'alternate'/'Swim' 条件增删·十静态名·'Ready' 匹配保 flag→F1FF0 兜底·E8 恰 0＋无槽＝静态不可达候选三通道）。
- C：FUN_6f709c20＝arg1 注册表域门（95 条·双列表门 E8 恰 1＝0x6f6f22ae∈FUN_6f6f21e0＝轮 57「arg1 域门」体级闭合）。
- D：FUN_6f709ba0＝动画名匹配体（47 条·alternate/'alternateex'@0x6fa5025c 别名链）。
- E：FUN_6f7011a0＝加权随机选一体（115 条·SIMD 8 路段+标量余段·钳制旗≠0→Σ=max(Σ,0x64)＝e0314 模型未载新面·E8 恰 3·F21E0 语境 edx=0 站钉）＝e0314 语义模型体级 join 闭合。
- F：FUN_6f6f3a10＝容器容量扩缩体（61 条·Storm!#405/#401/#403 三 thunk·TD ObjectChance·E8 恰 15 含 e0300 join）。
- G：FUN_6f6ebeb0＝容量规整体（21 条·＜0x20 上取 2 幂／≥0x20 [ecx+0xc]=0x20·E8 恰 10）。
- H：FUN_6f819154＝jmp [0x6f94e61c] Storm 桩（序号未在档＝注记）＋**Storm!#405 IAT 槽=0x6f94e67c 本窗新钉**；附 FUN_6f705b70 头段（旗=0 规整臂/旗≠0 原样）。

## 未决项

无新增阻塞。沿留移交（轮 61 起）＝①FUN_6f705b70 全体级＝WE 域②FUN_6f6f20b0/FUN_6f6f19f0 体级＝动画域③FUN_6f751840/FUN_6f74e930 体级＝动画域④FUN_6f6f23b0 静态不可达候选的运行期通道（他机）＝动画域⑤FUN_6f819154 Storm 序号读入＝WE 域⑥轮 59 沿留①–⑤原样接转⑦轮 58 沿留①–④接转（OE/WE 域）⑧R1 单位挂接站＝原样大面另刀。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 无 cargo 门〕）

- 探针 153/153（--write 双跑＋--check 同哈希 e8b88ac2…f01d1d·摘要 18 行纯 LF）；S0 Game.dll sha 门过。
- 自检红一轮 6 笔全自身钉值/读法缺陷（ret imm16=3B 窗尾多吃 pad×2／jae rel32=6B 窗截断×1／movdqa 站 VA 错位×1／len 混用窗计数×1／Storm!#405 槽位误写真 0x6f94e67c 反向勘正×1）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- 行尾守恒：三共享档 blob 纯 LF（e0281 300→312 行／台账 539→546 行／tr-audio 11 行守恒 CR=0·BLOBFILE 自落位基点 HEAD blob·显式 --base）；探针/摘要/任务记录纯 LF 新件。
- evidence_index_format 未跑＝EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰零卷入。

## 账目

- docs/evidence/e0281.md（增补注记 E0281-ANIMHLP-EV 节·BLOBFILE）＋.zcode/plans/audio-asset-ledger.md（轮 60 节·BLOBFILE）＋docs/tracks/tr-audio.md（前沿行 1:1 锚替换·BLOBFILE）＋探针/摘要两新件＋本任务记录。
- 工作件留 .local/audio-oecal2-ev/（recon1–6/build_blobs/blob 件/sect 文本）不入仓。
- 提交经 scripts/window_stage.py（BLOBFILE 三件＋新件三件·显式 --base＝提交一刻现读 HEAD 必实传），禁 add -A/裸 commit。本刀为第 2 次续棒上限＝落库即收班不自任接续。
