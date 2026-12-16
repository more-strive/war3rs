# PREFS-ROWFRAME-EV（menu 台账 R437·零桥取证续棒刀）任务记录 2026-12-16

- **目标**：R436 沿留顺延第一未闭件＝R426 沿留②（FUN_6f29a520 this 上层三子问）＋次件③（数据核 vt 槽 {+0xd0,+0xd4,+0x1c} 三槽函数体级）。
- **开工对账**：fetch 后 HEAD=301ee600（origin/main 同点·班中他窗四笔 RENDER-MTX4/RENDER-TAIL4/BATTLE-PWIRE/AUDIO-R1BIND 域零触 menu 台账）＝台账末节现读 R436（本窗前刀 PREFS-ERRARCH-EV）顺延取号 R437 零撞号。
- **证据 ID 与依赖**：查库命中＝e0277.md 事实⑧（FUN_6f29a520 三 caller 宿主语境·2026-12-15 在档）/e0287.md 事实㉒＋增补 F L740（[pane+0x2e4]=CTeamSetup 容器实例）/E-0273 事实⑦（TeamSetup slot3 case0=thin）/R420 O1（核心 vtable 16 槽）/e0076（30 槽直读·槽 16/20/25=0x6fa75xxx 非代码）/R420 异类注记（0x6fa75168=CMapSetupWar3 COL）/R414（[CTeamSetup+0x170] 行帧数组域）/E-0177（帧显隐极性定案）/RENDER-TAIL4-EV R124（bd960 锚面族）。空洞取证＝FUN_6f2998f0 全体线性解码（既档零在档）＝零桥 capstone（zero_disasm_func.py 392 条）＋自产探针 probe_prefs_rowframe_ev.py。
- **实现范围**：
  1. **沿留②纯查库核转闭合**（R426 移交时查库漏引＝「收编窗漏沿留缺口」镜像教训〔MENU-W10b R138〕）：①0x6f2bd223∈FUN_6f2bcd60（屏11 GameChatroom 装载体）·+0x1f8=TeamSetup 实例域；②0x6f2c32d4∈FUN_6f2c3160（Play 面 662B）·[ebx+0x2e4]=CTeamSetup 容器实例；③0x6f296ce0=CTeamSetup slot3 跳表 case0 臂宿主 thin＝R426「thunk 虚表槽号」疑问消解（非虚表槽）。
  2. **沿留③销案＋勘误候选⑬登记**：FUN_6f2998f0 体界 [0x6f2998f0,0x6f299f3d) 1685B·esi 源链全谱定谳＝站 0x6f299aa4 `mov eax,[edi+0x170]`→0x6f299aaa esi 重写=行帧对象→四站 `mov eax,[esi]`=行帧 vftable（非 [数据核+0]）→三形态=行帧槽53 显示/槽52 隐藏/slot7 float（E-0177 极性对合）；标准支 0x6f299ee1 数据核恢复（R420 O3 无误）；+0xb4 子对象链→bd960（RENDER-TAIL4 R124 join）；字节普查 8b 06 恰 5=四真站+0x6f299bf1 假命中（call rel32 内嵌）。勘误候选⑬＝R425 T3「[数据核+0] 读」源链误判＋R426 定谳⑥「vt 槽 {0xd4,0xd0,0x1c}」槽位误归（登记不翻原文·归 R425/R426 域档裁定）；「[核+0]=vftable 指针域」主结论维持但读方谱回半开放；CSaveGame 虚表真界三互证=16 槽（+0x40 止·+0x40 起邻接 RTTI COL 区）。
- **账目**：docs/evidence/e0287.md（增补 W）＋menu 台账 R437 节＋tr-prefs.md 前沿行 R437＋探针/摘要两新件＋本任务记录。提交 a7f76885（BLOBFILE 自 301ee600·显式 --base·R436 尾形守卫断言全过）已推 origin/main。
- **验证结果**：探针 evidence/parsers/probe_prefs_rowframe_ev.py **40/40 PASS**·--write 双跑＋--check 复跑同哈希（summary_check_same: True）；自检红一轮 30 笔全自身钉值缺陷（B() 读长多取×6／disp8 误写 disp32 形×3／fsubr 真编码 d8ad 误写 dc9d×2／派生断言两笔胡写）逐笔真字节修正＝「自检红先核自己钉值」先例续证；落库后核验三档 blob＝258931/1466160/2958B 全 CR=0；纯取证零 crates（cargo 门不适用）＝EVIDENCE.md/TRACKS.md 索引 token 零触碰；全量未跑（多窗口令）；tr-prefs 陈旧工作树已 checkout 同步。
- **未决项（沿留移交 R438 起）**：①行帧 slot7 业务名（float 返回几何取值·E-0059 槽语义表扩展·按需）②R426 沿留④＝R425 沿留②③④（[核+0] 读方谱半开放／体 0x6f2872a0 全形／FUN_6f2822d0 eax 语义）③R426 沿留⑤＝R425 沿留⑥⑦⑧⑨④勘误候选⑬裁定（归 R425/R426 域档·随候选归档裁定窗）。
- **工作件**：.local/prefs-errarch-ev/（f2998f0.txt 解码 392 条/文本件/blob 件/构造脚本）不入仓。

## R438 续棒 2（PREFS-CAND13-ADJ-EV 勘误候选⑬归档裁定·2026-12-16）

- **目标**：R437 沿留④＝勘误候选⑬归档裁定（纯文档对账·第 2 次续棒上限刀）。
- **对账**：fetch 后本地 HEAD=1ddd4420（AUDIO-R1BIND2-EV）/origin/main=ee7b7932（Codex E-0323·crates 面）；ff 拉平被 BATTLE-R419-EV 在途 tr-battle.md M 挡（他窗件零触碰）＝改走「blob 从 ee7b7932 真身构造＋显式 --base ee7b7932＋push 被拒 fetch/rebase 重放」纪律路径；台账末节现读 R437 取号 R438 零撞号；候选⑬全库 grep 仅 R437 两件＋增补 W＝未被消费。
- **裁定**：候选⑬成立落档 e0287.md 增补 X（T3/U 原文零改动）：①支一＝T3 四站「[数据核+0] 读」销案（W3 真字节：esi 站 0x6f299aaa 重写=行帧·四站=行帧 vftable 读）＝[核+0] 读方谱=静态未见；②支二·主结论维持＝定谳⑥「vt 槽 {0xd4,0xd0,0x1c}」槽位误归（行帧槽53/52/slot7 三形态）＝「[核+0]=vftable 指针域」维持（ctor 写站 0x6f1bb127＋C++ 布局类型学）但读方支撑面归零＝域名降回「写站+类型学推断·读方静态未见」态；③沿留③销案确认＝三槽属行帧 CFrame 系。消费口径＝四站按行帧 vftable 解引读/[核+0] 按静态未见读/CSaveGame 虚表按 16 槽真界读。
- **验证**：纯文档对账刀＝无 cargo 面无探针；evidence_index_format 未跑（索引 token 归收班窗零触碰）；全量未跑（多窗口令）。
- **账目**：e0287.md 增补 X＋menu 台账 R438 节＋tr-prefs.md 前沿行 R438＋本任务记录追节（均 BLOBFILE 自 ee7b7932 真身·显式 --base ee7b7932）。
- **沿留移交（R439 起）**：R437 沿留①②③原样接转＝候选⑬裁定环闭合＝本刀落库即收班（第 2 次续棒上限）。
