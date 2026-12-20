# BATTLE-CUNITSET-EV 任务记录（battle 台账预期 R622·对账收班＝零行为·2026-12-20）

## 目标

调度令任务面＝「battle 台账 R620 节沿留移交④兑现＝CUnitSet 独立 ctor 全清单与布局取证（零桥 capstone＋PE 直读·零新 REA job·零 crates）」。调度基点 HEAD=37876ec96，模型 GLM-5.3-Flash，本窗＝ZCode 派工体系窗。

## 对账结论（开工第一步）

git fetch 后 HEAD==origin/main==7f6905db5（SLOT5REG 续跑令对账收班·零行为笔）。逐项核本任务面：**已被 R591 INPUT-EV5＋R593 SLOT5DEEP-EV 两轮消费闭合＝转写偏差第五例登记**（与 R621 SLOT5REG 窗第四例同谱·按 SLOT5DEEP R593 第三例配方逐字对合台账末节沿留移交清单真身）。

### 任务书面面 vs 真身对拍

- 任务书面面文案「R620 节沿留移交④兑现＝CUnitSet 独立 ctor 全清单与布局取证」。台账 R620 节沿留移交**④真身原文＝「分型 VA roster 类名级反查＝探针 PIN 侧」**（OVR340-W 写码窗的 census.rs 探针 PIN 承载面·域窗按需）——与 CUnitSet 无关。
- 面文案「CUnitSet 独立 ctor 全清单与布局」系更早沿留世系（R105④→R591 增补节④）整段转写：该面 **R591 INPUT-EV5（e0335.md 增补节，对局台账 R591）已闭**，其沿留④「CUnitSet 全布局读站域」又由 **R593 SLOT5DEEP-EV（同档增补节，台账 R593）闭合**。零重复取证。

## 证据 ID 与闭档世系（引用即闭·零重证）

- **E-0335 Q5**（e0335.md:34·R601 既档）：CUnitSet vt=0x6f970764（COL 0x6fa771b0，TD 0x6fb844d4，4 槽 {0x6f209240, 0x6f26fb60, 0x6f2748e0, 0x6f271890}）＝vtable/RTTI 名单机读面既档（RTTI .?AVCUnitSet@@=0x6fb844dc／.PAVCUnitSet@@=0x6fb887b0＝e0260/e0231 摘要机读行）。
- **E-0335 增补 INPUT-EV5（R591）④**（HEAD blob e0335.md:408 节头·:411 闭档句）：**④CUnitSet ctor 全清单与布局闭**＝vt 0x6f970764 全镜像 imm32 引用恰 15＝Q5「写站 15」机械 join（ctor 站 census imm32 通道）；**C7 vt 写站恰 4＝ctor 全清单**＝{独立裸 ctor FUN_6f201830 [0x6f201830,0x6f20185e) 46B/11（cc 墙环绕·布局 [+0]=vt／+4=0／+8=自环链头 `mov [eax],eax`／+0xc=−1 `not eax` 形／+0x10=0）＋CSelectionWar3 ctor FUN_6f26ed70 450B/89（Q5 既档 join）内嵌双实例（vt 写站 0x6f26ee57 `[esi+0x1c4]`／0x6f26eeaa `[esi+0x1e8]`）＋FUN_6f26f3f0 134B/44（vt 写站 0x6f26f419＝重初始化形·SEH scope+GS cookie+slot3 调用+链释放＝Q5「dtor」定性复核对合）}＝布局域＝独立 ctor 46B 全域＋内嵌两实例承 Q5。任务面「ctor 站 census 三通道」的 E8/E9 通道在 R593 槽体全 SEQ 内亦既档（slot0/slot2 E8 零＝纯虚负证、slot1 E8 恰 1、slot3 E8 恰 1 全 join）。
- **E-0335 增补 SLOT5DEEP-EV（R593）④**（:417 节头·:421 闭档句）：**④CUnitSet 全布局读站域闭**＝vt 四槽全 SEQ＋drain 两体全 SEQ＋**布局域机读定谳 {+0 vt｜+4 drain 基址槽（独立 ctor 零清）｜+8/+0xc 入侵式双链头对 {first 自环 &+8·last ~&+8 编码形}｜+0x10 元素计数（ctor 0/inc 0x6f26fee6/dec 0x6f274936/归零 0x6f27189b）}＋节点形 {+0/+4 编码 next/prev·+8 载荷 TRefCnt 句柄·节点体 0xcB 分配 tag 0x6fb88774}**＝任务面「布局 extent 级机械核」全项既档。
- 摘要件 HEAD 树在库：evidence/summaries/e0335-inputev5-ev.txt（G2 节＝本面）＋e0335-slot5deep-ev.txt（G7 节）＋两探针 probe_e0335_inputev5_ev.py/probe_e0335_slot5deep_ev.py（ls-tree 四 blob 全中）。

## 机械核符六件（全 PASS）

1. 任务面闭档世系三件在 HEAD blob（7f6905db5）：「CUnitSet ctor 全清单与布局闭」@411、「全布局读站域」@411/415/417/421、「节点载荷域业务名」@424——git show HEAD:docs/evidence/e0335.md（677 行）现读。
2. R620④ 真身对拍：台账 R620 节沿留移交④＝「分型 VA roster 类名级反查＝探针 PIN 侧」≠任务书面面文案（转写偏差第五例实锤）。
3. e0335.md 两增补节头在 HEAD blob（INPUT-EV5@408／SLOT5DEEP-EV@417）。
4. 两摘要＋两探针在 HEAD 树（git ls-tree 四件全中）。
5. R593 沿留④原文「CUnitSet 节点载荷域业务名（tag 0x6fb88774 分配域·选集域窗）」在档@424＝明确归**选集域窗**（本窗避雷④「归某域窗的件不自取」）；R620④ 真身「探针 PIN 侧·域窗按需」＋本窗零 crates 红线＝亦不自取。
6. 占用号现读：台账末节 R621（「## R622」零占用·但 R621 节沿留指针「（R622 起·按需域窗）」**已预占 R622 号**＝R613/R617 先例形·下一落节窗按预占纪律避让取 R623）；tr-battle 前沿行 R621 置顶（R622 零字样）；e0335 battle 域「取证注记十三」未占用（档内零「注记十三」字样·git log --all 21 命中全为 audio e0291 域消费注记十三＝他域他号）＝本窗零取证**零落号·十三号位空置**；Game.dll sha256 e04d1716…0c3a 动前实跑一致；`python -I scripts/window_stage.py sentinel --fix`＝SENTINEL: clean。

## 零可做余量裁定

- 任务面四件（ctor 全清单／vtable·RTTI 名单机读／ctor 站 census 三通道／布局 extent 级机械核）逐项命中既档闭面＝引用即闭，零重复取证。
- 剩余沿留全部「归某域窗」或非取证面：R593④ 节点载荷域业务名＝选集域窗；R620④ 真身＝探针 PIN 侧反查（crates 承载面·域窗按需）；R621 沿留①–⑤（二级 callee 27 枚/四大体逐句/88 callee 余量/域词窗/R607·R601 承原样）＝按需域窗。均按避雷④不自取。
- 结论＝**零行为对账收班**（先例 7f6905db5 同形）：本笔仅任务记录一件（工作树形·零共享档触碰·零行为·不落台账节不落注记号不落 EVIDENCE 行）。

## 资源/REA 依赖

零新 REA job（纯查库对账）；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台；零 crates；零共享档触碰。工作件 .local/cunitset-ev-r622/（e0335_head.md HEAD blob dump·tail_check）不入仓。

## 未决项（沿留移交·归域窗，本窗不展开）

- CUnitSet 节点载荷域业务名（tag 0x6fb88774 分配域）＝选集域窗（R593 沿留④承原样）。
- R620④ 分型 VA roster 类名级反查＝探针 PIN 侧域窗按需。
- R621 沿留①–⑤承原样（见台账 R621 节「沿留移交（R622 起·按需域窗）」清单）。
- **台账号注记**：R622 已被 R621 节沿留指针预占；下一实际落节窗按 R613/R617 避让先例取 R623 起（本窗零行为不消费）。

## 实现范围

零行为。仅本任务记录一件（工作树形）。

## 验证结果

纯对账零码刀：无 cargo 面（零 crates 触及）；机械核符六件全 PASS（见上）；全量未跑（多窗口令·本刀无套件可跑）。提交后 `git show --stat` 核清单＝仅任务记录一件。

## 调度检索锚

本刀按提交哈希（本提交）或本档「对账收班」节核落库；再派本任务面（CUnitSet 独立 ctor 全清单与布局）＝假阳性（R591/R593 已闭）；R622 面假阳性同理。转写偏差第五例与 R621 第四例同谱（令面系旧节沿留整段转写）。
