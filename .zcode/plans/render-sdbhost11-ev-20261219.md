# RENDER-SDBHOST11-EV 任务记录（2026-12-19·render 台账 R216·调度派工新窗·纯取证零码）

## 目标与身份

- 本窗＝render 线取证窗 RENDER-SDBHOST11-EV（ZCode 派工体系窗·GLM-5.3-Flash·调度派工新窗·SDBHOST 世系接续·非死窗接替·无在途稿消化义务）。前棒 RENDER-SDBHOST10-EV（sess_f9f57503）R215 落库收班退休（ListSessions 现态 idle）。
- 任务面＝worldrender 台账 R215 节沿留移交主面：①0x6f6ed 碎片 head 判别（R215 沿留①·A/B 碎片入口·内嵌数据带·需数据区走查法）＋②stub 远亲 callee 族 own-body（余力·查库后按需：0x6f6eaa80/0x6f6ea460/0x6f6ea640/0x6f6ead70/0x6f0d4ee0）。不取：③死码候选族运行期判别（归他机）／④orch push 站宿主（0x6f017aea/0x6f017b1a）／⑤TSHashTable [+0x14]（不强求）。
- 本窗＝纯取证零码；零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台；crates/ 零触碰。

## 开工对账与取号（时序）

- 开工 fetch＝origin/main==HEAD==feafeb1e4（调度基点同值零前移）＝sentinel clean＝台账末节现读 R215 零占取 R216＝「第216轮」撞号 pickaxe 全库零命中＝件名谱 sdbhost16 现查空闲（10–15 谱已被 R210–R215 落库件占用；`git log --all` 零命中）。
- 班中基点前移两笔＝**e56a0f4e0**（BATTLE-CARRY14-EV 死窗接替消化·battle 台账 R552·e0278/tr-battle 域·收编盘面 battle 两件留盘稿）＋**97d53f408**（MENU-CALLHOST-EV·menu 台账 R491·e0246/tr-glue 域）＝与本窗三共享档零交集（`git diff --stat feafeb1e4..97d53f408` 三档空核证）＝blob 自 97d53f408 HEAD blob 重建·--base 97d53f408＝盘面他窗在途件零触碰零卷入。
- ListSessions 核避让＝无同面在跑窗（同批并行窗＝BATTLE-CARRY15-EV／MENU-CGAMEUI-W，均非 render 域）。
- 查库先行（地址两形 0x＋0f 简写·docs/evidence 全文＋evidence/summaries＋parsers＋.zcode/plans；阳性对照 0x6f6e9e90 七档 24 命中＝检索有效）：
  - ②面五址**四址既档命中**＝0x6f6eaa80（R182 增补四十八 §B own-body 7B/2＝`mov [ecx],VT_A; ret`＋R184 增补五十 §C E9 恰 2 EH 展开析构语境）／0x6f6ea460（R185 增补五十一 §B own-body [.,0x6f6ea477) 23B/9）／0x6f6ead70（R186 增补五十二 §F 5B EH funclet 桩）／0x6f0d4ee0（E-0134 EV21 摘要 unwind stub 表 9 条·tag .?AVCImVector@NTempest@@）＝extent/census 既钉而 SEQ 全元组与 body sha 零在档＝引用即闭·本刀补录；0x6f6ea640 零在档＝空洞成立自取证（孪生 0x6f6ea6d0 同）。
  - ①面四站两址（0x6f6ed975/9b5/98b/9cb）在档语境＝R211–R215 自身沿留行＝宿主入口未定谳＝空洞成立。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 S0 断言）。

## 证据 ID 与资源/REA 依赖

- 消费既档：e0300 增补八十一（R215 尾段 twin 对 51B/11×2·stub 表 15 项含 0x6f931480／0x6f9314b0）＋增补八十（R214 种子 vtable 0x6fa56f98／0x6fa575ac·deleting-dtor 对 0x6f6eb4b0/4e0·实例析构体 0x6f6ea760/7f0）＋增补七十九（R213 T2/T3 0x6f6ea310/390）＋增补七十七（R211 D1/D2 0x6f6ef7e0/750）＋增补七十四 §C（R208 0x6f197ab0 像素缓冲释放器）＋增补四十八 §B／五十 §C／五十一 §B／五十二 §F（R182/R184/R185/R186 四址既钉）＋E-0134 EV21 摘要（0x6f0d4ee0 unwind stub 表）＋e0053 事实⑧（0x6f1205ce＝Storm!#403 free 导入桩）＝零重证。
- 零 REA job；探针 builder 自 recon_out16.json 机械产出零手抄。

## 实现范围（定谳摘要·零行为代码）

- **①A/B 真入口定谳＝FUN_6f6ed970 [.,0x6f6ed9a7) 55B/13／FUN_6f6ed9b0 [.,0x6f6ed9e7) 55B/13**（含尾 int3 56B/14）＝非标序言 `56 6a 01 8b f1`（push esi; push 1; mov esi,ecx）·前界 int3 填充 3／9·码尾 ret_cc9＝R215 尾段 [975,9a8)/[9b5,9e8) 为本体第 4 条指令起的后缀（sha 零漂移＋逐元组恒等）＝census E8 0/E9 0/**dw 恰 1＝0x6fa56fa4／0x6fa575b8＝两带虚表 slot3（+0xc）**（vt 活域成员·非死码）＝TSHashTable 实例清理形（push 1→call D2/D1→[+0x10]=0·[+0x24]=−1→call T2/T3→[+0x14/0x18/0x1c] 清零→裸 ret；业务名未定谳）＝孪生 diff 恰 [6,7,28]＝两带虚表四槽全图 {0x6f6ef870／0x6f6ef900／0x6f6eb4b0／0x6f6ed970}／{0x6f6ef8e0／0x6f6ef9e0／0x6f6eb4e0／0x6f6ed9b0}。
- **勘正三笔（历史节原文不回改）**＝『大函数族／碎片头缺失／内嵌数据带』读法不成立（R213 §E.6／R214 §F.1／R215 §D.1）；R215 探针 R3.head 检验空转机器证明（线性走查界含尾 int3＝任何候选必判负＝自真入口起跑亦 False＝修正检验入口唯一；结构成因二＝recon15 PROLOGUES 八形表缺 `56 6a nn 8b f1`）；『ff ff ff ff 数据带』定性反转（`c7 46 24 ff ff ff ff` 的 imm32）。
- 非标序言族普查＝.text `56 6a 01 8b f1` 恰 209 处（cc 前界 175）／`56 6a 00 8b f1` 67（22）＝prologue 回扫结构性假阴性源。
- 域窗 [0x6f6ed8b0,0x6f6eda30) 六块函数地图＝cc 界分块全线性解码成立＝零数据带；邻体四件 own-body 新登记＝FUN_6f6ed8b0 120B/45（SEH 节点删除助手）／FUN_6f6ed930 61B/27／FUN_6f6ed9f0 36B/12（静态带 [0x6fbed40c,0x6fbed444) 清理环）／FUN_6f6eda20 9B/4（thunk→0x6f6cac30）＝census 三通道全零＝死码候选。
- **②stub 远亲 callee 族 own-body**＝四址既档引用即闭＋SEQ 全元组/body sha 补录（0x6f6eaa80 7B/2／0x6f6ea460 23B/9／0x6f6ead70 5B/1 jmp 0x6f6ea070／0x6f0d4ee0 23B/9·E9 恰 26·dw 恰 2 push imm32 注册站）＋**0x6f6ea640 新钉 133B/49**（TexImageHash 节点析构形·caller join＝FUN_6f6ed8b0＋VT_A slot0）＋孪生 **0x6f6ea6d0 133B/49 逐字节恒等双副本**（diff 恰 [24,25]＝call rel32 站址位移·WEUWarningHash 节点析构形）＋caller containment 7 站＋stub 表第五项形 frame_arg8 `mov ecx,[ebp+8]; jmp`×2（0x6f9315a0／0x6f931720）。

## 未决项（沿留移交·R217 起·按需域窗·已写台账节与前沿行）

1. 两带虚表 slot0/slot1 own-body（0x6f6ef870 [.,0x6f6ef8d1) 97B/32／0x6f6ef900·0x6f6ef8e0 [.,0x6f6ef900) 32B/11／0x6f6ef9e0·extent 本刀 containment 已钉·SEQ 零在档）。
2. a640/a6d0 caller 宿主 own-body（FUN_6f6eadc0 83B/29／FUN_6f6eb6d0 108B/37／FUN_6f6eb7b0 43B/18·extent 已钉·SEQ 零在档）。
3. A/B 业务名定谳（实例清理形·Clear/RemoveAll 候选·需 slot3 调用站语义·运行期面归他机）。
4. 非标序言族 `56 6a nn 8b f1` 全谱逐项归容（cc 前界 175+22·本刀仅普查计数）。
5. 死码候选族运行期判别（FUN_6f6ed8b0／6f6ed930／6f6ed9f0／6f6eda20 新增四件＋FUN_6f6ea880/6f6eb410/440/ecb80/90＋ecb40/60·归他机）。
6. orch push 站宿主（0x6f017aea/0x6f017b1a·0x6f01 域·承原样）＋0x6f0d4ee0 的 push imm32 注册站宿主（0x6f017ab0／0x6f94c610·同域）。
7. 带域生命周期精化余项（TSHashTable 桶阵字段 [+0x14] 全形）；a640 free 形实参三 0xac8 语义（行号形候选·Storm 侧语义沿留）。
8. 承原样＝R215 沿留③④⑤＋R214 沿留②③＋R213 沿留③⑥＋R212 沿留②③④＋R211 沿留④＋R209 沿留⑤＋R208 沿留④⑤⑥＋R202 沿留②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 +0xb7＋R200 新增按需①④。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_render_sdbhost16_ev.py`：首跑自检红两笔＝全生成器侧修正（EXP e9 站表／SCOPE_PUSH dw 表为 hex 串列表而消费侧按 int 用＝cens 同型坑当日再犯两次·教训档在案族）；builder 生成器侧另修多行语句闭括号笔误两处＝均非期望值缺陷。
- 终态＝**85/85 PASS**＝--write 双跑均 85/85 EXIT=0（摘要 `evidence/summaries/render-sdbhost16-ev.txt` 29248B 纯 LF·CR=0）＋--check 复跑 **CHECK: SAME** 同哈希 sha256 1d4dedf59cbaff16aa43488f0149b7c9cd56c5034dd752fc5c6148e84cfe2aa6。
- census 双实现互证（recon 逐字节循环 vs 探针 find 加速版·12 体读数全同）。
- 纯取证零码：crates/ 零触碰·零 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台·cargo 门不适用（EVIDENCE.md/TRACKS.md 索引 token 零触碰＝evidence_index_format 不适用）·**全量未跑（多窗口令）**。

## 账目

- docs/evidence/e0300.md（增补八十二节·BLOBFILE 自 97d53f408 HEAD blob 纯 CRLF 形尾追加·CR 守恒断言内置·显式 --base）＋台账 R216 节（blob 纯 LF·显式 --base）＋docs/tracks/tr-render.md（前沿 R216 置顶·R215 降次位·动态锚 1:1 前插）＋evidence/parsers/probe_render_sdbhost16_ev.py＋evidence/summaries/render-sdbhost16-ev.txt 两新件＋本任务记录新件＝crates/ 零触碰＝他窗在途件零触碰零卷入＝工作件留 .local/render-sdbhost11-ev/（recon16.py/bp16.py/recon_out16.json/三节文本/build_blobs16.py/blob 件）不入仓。
- 工作目录注记＝`.local/render-sdbhost11-ev/` 早于本窗已存在（R211 时代窗 05:24–05:44 历史工作件＝recon.py/build_probe11.py/build_blobs11.py/commit-msg.txt/三 blob 等已落库轮次留置件）＝非在途稿·非本窗件·零触碰；本窗新件全用 16 后缀独立命名（无同名覆盖）。
- 本刀落库即收班不自任接续〔落库即补位制〕。
