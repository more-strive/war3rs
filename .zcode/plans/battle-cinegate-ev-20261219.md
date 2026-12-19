# 任务记录：BATTLE-CINEGATE-EV（battle 台账 R558·纯取证零码）

## 目标

R557 沿留移交（BATTLE-CINEGATEPOL-W·R558 起按需域窗）五面闭合＝ShowInterface（FUN_6f356480）补间链站级取证：
①补间中态（1/2）完成站待核维持（Unchanged 门语义）②补间体四体 raw MISSING（U-H3）站名补录 ③显示支三帧 +0x90=1/vt+0x68 偏移未列＝计数承载补录 ④CinematicPanel [+0xac] 字段语义与 FUN_6f09ca50 写面取证 ⑥journal 站级差＝显示支 [+0x41c]/[+0x424] 两站与隐藏支 [+0x3ac]/[+0x3a8] 辅助体站补录。（⑤glue cine_state.rs 头注④勘正候选段＝menu 域窗件零代修，本窗不取。）

## 证据 ID 与资源/REA 依赖

- 源档：docs/evidence/e0246.md 消费注记·批 v（范围外候选④⑤）＋docs/evidence/e0328.md 增补四③（U-H3 清单·小地图恢复完成站待核）＋R557 裁定节＋台账 R557 节。
- 既档 join：E-0121 事实⑤（FUN_6f3222b0 六字段面／FUN_6f09ca50 identity）、E-0129 事实⑦（FUN_6f3225f0 UI 音状态机面）、E-0311（SetMultiboard 0x6f356bf0／SetLeaderboard 0x6f356900 业务名）、E-0313h（FUN_6f09ca50 头窗 dump＋FUN_6f09d2b0 站 0x6f09d2f7）、R470/R471（probe_e0328_cinegate_ev.py E5 补间四体＋两臂 diff 5 站）、E-0177 极性、E-0246 批 u SEQ_6f356480 262 条／批 w STUB_SEQ、E-0193（CinematicPanel 帧）。
- 本窗新证据：E-0328 增补三十七节（battle 台账 R558）；探针 evidence/parsers/probe_e0328_cinegate_ev31.py＋摘要 evidence/summaries/e0328-cinegate-ev31.txt。
- 零 REA job（零桥 capstone＋PE 直读）；Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 S0 断言）。

## 开工对账与取号

- 任务书基点 HEAD=34a411f89＝fetch 后 HEAD==origin/main 零前移＝台账末节现读 R557＝取 R558＝「第558轮」pickaxe 全库零命中。
- 班中基点前移两笔＝ad5562c0d（BATTLE-ATKW-EV R559·其开工对账写明「BATTLE-CINEGATE-EV 在跑预计取 R558」＝调度跳号留 R558＝本窗保号落库序在 R559 节后）＋9a39100b（MENU-CWIRE-EV menu R499）＝与本窗共享档交集（tr-battle/台账/EVIDENCE.md）＝blob 全部自班中现 HEAD（9a39100b）真身重建·显式 --base。
- 盘面他窗在途件零触碰零卷入：RENDER-BATCHQ-EV 两件（probe_render_batchq_ev.py/render-batchq-ev.txt ??）＋sdbhost20 两件幻影 M＋MENU-CSCREENS-W2 已落库退场。

## 查库先行

五面 own-body 全库零在档（0x6f3222b0/0x6f3225f0/0x6f09ca50/0x6f7c0480/0x6f33e070）＝空洞成立；identity/语义级 join 预核全在档（见上）。

## 实现范围（定谳面）

1. **面④ FUN_6f09ca50 own-body 全形**：[0x6f09ca50,0x6f09ca98) 72B/31 条 ret 8；this=ecx=帧·arg1=alpha 字节·arg2=force；**Unchanged 门＝arg2==0 ∧ [this+0xac]==arg1 → no-op**；[+0xac]=alpha 写站 0x6f09ca6c→vt+0xa4 写后通知→子链递归（[+0x1c]/node+8/node+0xc）；caller E8=63。**[+0xac] 语义＝帧 alpha 字节（id30 桩 panel_gate 读同一字节）**；e0121『置 +0x2b 标志』勘正候选机证（体零 +0x2b 访问）。
2. **面② 补间方向对 own-body**：0x6f3222b0（上行·state0）/0x6f3225f0（下行·state1）各 115B/39 ret 0x10·同构对 diff 恰 4 站（三 jcc＋state imm）；门三件＋六字段存储＋FUN_6f7c0480 注册站；caller E8=32/40；e0129『630B』『callers=32 错挂』勘正候选机证。
3. **面① 完成站闭链**：CFadeTimer 类名定谳（COL→TD 走查·vt 0x6f9899c8 slot3）；tick 体 FUN_6f331f70 74B/26（vt-only·全镜像 dword 恰 1 @0x6f9899d4）；alpha 求值体 FUN_6f322430 163B/48（state0=255.0×p 上行／state1=255.0×(1−p) 下行·方向语义机证＝R557 X 形互反自洽）；收尾体 FUN_6f33e070 104B/37（alpha 恢复→清理→tag→全局 0x6fb69678+8=事件 id→回调尾跳 vt+0xc→CGameUI vt[3]→id30 桩）＝e0246 候选④『事件 id 0x1e 注册方/触发条件』闭合；复位族 FUN_6f31c250 115B/37；注册原语 FUN_6f7c0480 85B/27→FUN_6f057d50 timer 机（分发机归 timer 域沿留）；R471 清理形/两臂 diff 复钉；第二消费对＝buff 图标 alpha 渐隐孪生 0x6f3b5950/0x6f3b59a0（FadeBuffMinAlpha/FadeBuffMaxAlpha）。
4. **面③ 三帧计数承载**：vt+0x68 恰 6 站（三帧组 direct 形 [+0x3ec]@0x6f356683/[+0x3f0]@0x6f356698/[+0x3e4]@0x6f3566ad＋[+0x428]×3）／vt+0x64 恰 4 站；imm=1/0 机证。
5. **面⑥ journal 站级差**：体内恰 6 站补录（显示支 [+0x41c]/[+0x424]=(α0xff,force0)·[+0x400]=(α0,0)；隐藏支对偶）；辅助体站定谳＝显示支 SetMultiboard/SetLeaderboard 重挂（null 门·je 0x6f3568e8 共享尾）／隐藏支 vt+0xd0 直隐；取消块/minimap 旗对/根 alpha/四态写站字节锚。

## 未决项（登记·零猜测）

①CFadeTimer tick→vt slot3 分派机本体（FUN_6f057d50 桶循环）未逐句＝timer 域沿留；②tick 入参门 [arg1+8]==0 的 arg1 身份＝同沿留；③帧族 {+0x3ec,+0x3f0,+0x3e4,+0x428,+0x41c,+0x424}/+0x90/vt+0x68-64 对偶业务名＝域窗；④+0x374 异形通道类名（R471 两臂布局）；⑤buff 孪生对宿主对象（[esi+0x99c] 持有者）业务域＝buff 域窗；⑥补间 tag 族（0x1c/0x1d/0）观察者语义名＝域窗按需；⑤（任务书编号）R557 沿留⑤维持＝R557 裁定节即正身。

## 验证结果

- 探针 probe_e0328_cinegate_ev31.py **220 PASS / 0 FAIL**（S0 sha 门＋E1 31 条 SEQ＋E2 双 39 条 SEQ＋E3 五体 26/48/37/37/27 条 SEQ＋E4 站级登记面＋E5 五 provenance join）＝`--write` 双跑＋`--check` 复跑同哈希 **sha256 0170fd4674792fe50533d015c698a74427d850dd06457d986bb351c1938e2a7e**（摘要 3453B 纯 LF；探针 sha256 a96fa66760fdc956c9f4d521af7b5bb018836e16ad92e78f1107b517b60c8700·47714B）。
- 自检红七笔全自身面（f-string 双括号写入／seq_check 元组对齐／E1 索引偏移／写站 imm32 端序／vt+0x68 计数漏两补间支站／补间站前窗 movss-lea 次序／E3a 循环尾 k=-1 污染映射）＝机器读数为准钉值零改动＝摘要叙述值与机器读数对齐（载站 0x6f3564f7 勘正笔）。
- SEQ 块 builder 机械生成零手抄（gen_probe31.py·模板 Write 直写）；纯取证零 crates＝cargo 门不适用＝**全量未跑（多窗口令）**。
- 共享档账目：e0328.md 增补三十七（BLOBFILE 自 9a39100b HEAD blob 纯 LF 尾追加·CR 守恒断言内置·显式 --base）＋台账 R558 节（同款）＋docs/tracks/tr-battle.md（前沿 R558 置顶·动态锚第一条前沿行 1:1 前插·未触区字节恒等断言内置＋可写刀行追加⑥）＋docs/EVIDENCE.md（E-0328 行增补列尾加 token「补间链五面闭合（12-19 R558）」·混合行尾档逐字节行级替换·该行 CRLF 终止保留·CR 总数守恒 397 断言）。

## 收尾

- 提交：sentinel --fix 后 `python -I scripts/window_stage.py commit`（探针/摘要两新件 PATH=blobfile 等号形；四共享档 PATH=blobfile 等号形；任务记录工作树形）＋push。
- 可写刀挂接：tr-battle 可写刀行追加⑥「ShowInterface journal 显隐发射链产品模型层（取证已闭 R558·未落码）」。
- 沿留移交（R560 起·按需域窗）＝①timer 域 tick 分派机②+0x374 异形通道类名③帧族/+0x90/vt 对偶业务名④buff 孪生对宿主域⑤R557 沿留⑤维持＝**R557 沿留①②③④⑥就此闭合**＝落库即收班不自任接续〔落库即补位制〕。
