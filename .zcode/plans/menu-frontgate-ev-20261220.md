# MENU-FRONTGATE-EV 任务记录（menu 台账 R531·取证窗）

- 日期：2026-12-20；身份：glue 线取证窗（轮询调度派出·GLM-5.3-Flash）；前身窗 sess_c36f7ebf 续棒链（R526/R527/R529）已收班满 2 次，本窗新开接替其 menu 取证面；调度基点 HEAD=172d50ef9。
- 纯取证零码：零 crates/、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零新 REA job（查库先行全过）。全量未跑（多窗口令）。

## 目标

R530 节沿留移交②兑现：R529 节沿留②③④静态可取件（优先桶三 0x6f571400/0x6f654890 前门二与共享体多 RTTI 两静态面；桶四运行期可达性＝他机不取），辅取 R527 节沿留②（SetScreen(1) 两站宿主体逐句）。

## 对账结论（开工第一步）

- 开工 fetch HEAD==origin/main==172d50ef9（MENU-FLAPMODEL-W 裁定 R530 顶）；台账末节现读 R530，取 R531（「## R531」零占用）；件名谱 frontgate/e0271j 零占用。
- **沿留②（0x6f571400 extent/体级）＝陈旧沿留·引用即闭**：e0264 增补十六(e)（RENDER-TAIL-EV render R116·L683「caller 容器五件全形」）已全形清账 [0x6f571400,0x6f5714db) 219B/96；R529 引「e0264:641 全库零在档」为增补十四代陈旧行。本窗机读逐位 join 零漂移。
- **沿留③（0x6f654890 前门二体级）＝陈旧沿留·引用即闭**：e0335 增补 INPUT-EV4 ⑤（R589·L403「订单门两前门 own-body＝e0169 沿留②闭」）已全形；本窗机读 {前门一 198B/70＋前门二 132B/52} 逐位 join 零漂移＋door2 唯一 E8 caller 0x6f65475f∈0x6f654740＝e0169:272 join。
- 真空洞（本窗执行）：共享体多 RTTI 装填机制／0x6f5ea240 返码消费域（e0264 增补十六沿留⑥）／FUN_6f2848d0 逐句。

## 证据 ID 与资源依赖

- 域：E-0271；详情档 docs/evidence/e0271.md 增补·FRONTGATE-EV 节（本窗新增）。
- 既档引用：e0264 增补十四/十五/十六（发射核/caller 容器五件）、e0335 增补 INPUT-EV4 ⑤（订单门两前门）、e0169:272/281（订单受理门/前门）、e0212 L41（2848d0 叙事）、e0229 L71/74-76/97-98（通道派发环）、e0063/E-0008（SetScreen 20 调用方/屏枚举）、e0147/e0177（0x104 缓冲族/+0x324 校验门）、R527 节（extent 钉值）、R595/R597（battle 侧 join）、R529 摘要 PIN（机读锚）。
- 源数据：testdata\WarcraftIIIFrozenThrone\Game.dll sha256 e04d1716…0c3a（动前实跑一致）；零桥 capstone 只读（Img/vtable walkback/COL→TD/extent cc 墙/e8 census——沿 probe_e0250e_cells/probe_e0271i 先例）。

## 实现范围（四面机读定谳）

1. 面一·共享体装填机制（R529 沿留④闭）：4 共享体 membership 全谱（cap 64 零截断）——0x6f56f980 slot47 双表（span57×2·delta 0x8a4）；0x6f56fb70 slot48 六表（span56-58·delta 谱 0x46c..0x8860）；0x6f6b00d0 slot54 双表（delta 0x8ff8）；0x6f635de0 slot54 六表（CWidget→CSelectable→CItem→CUnit 连片带 delta 0x1cc/0x1d4/0x418＋远置 0x58b8/0x1a878）。定谳＝同一体址同一槽号嵌入各族成员独立 vtable（各表自有 COL/TD）＝编译链接期同槽装填同址；物理布局连片带与远置并存＝「表邻接」机读读法为布局谱非物理连片假设。R529 桶一 11 slot 标注 11/11 机器证实零勘正。
2. 面二·0x6f571400 返码消费域（e0264 增补十六沿留⑥闭）：唯一 E8 caller 0x6f5ea38d∈FUN_6f5ea240（首录 [0x6f5ea240,0x6f5ea3e4) 420B/135·零 vtable·E8 callers 恰 5 站 5 宿主，其中 0x6f5e66e2∈0x6f5e6660＝R529 桶二 CAbilityMove vt 槽体 join）。消费形＝`call 0x6f571400; pop esi; test eax,eax; jne 0x6f5ea3cb` 双支分派：非零支（首发成功返 1）call 0x6f591310；零返支（重发成功∨双零失败同路）浮点参数构造。返码不对称语境消费机读闭合。
3. 面三·两前门（沿留③复核）：见对账；零行为新增，join 即闭。
4. 面四·SetScreen(1) 两站宿主（R527 沿留②闭）：FUN_6f2848d0 full SEQ 157 条机器 pin（561B·R527 钉值逐位 join）；SetScreen 站形 `lea ecx,[edx+1]→call 0x6f2e6520 @0x6f284a1b`；32 直调站全录＝e0212 16 名全 join＋失败面两处机器复现＋叙事外新见 7 目标 {0x6f281680/0x6f30f9a0×2/0x6f30da70/0x6f283400/0x6f1206dc/0x6f30e9c0/0x6f771125×2}；0x104/0x324 两宿主体内 mem-disp 零命中（语境在被调链既档 e0147/e0177·R527 L270 自注一致）；FUN_6f284f90 237B/77 R595 join 零漂移；SetScreen E8 恰 20＝E-0063 join。

## 验证结果（实际输出）

- probe_e0271j_frontgate_ev.py：--write 双跑＋--check 复跑同哈希 sha256 a64ef923ee51d50d8eb7ccb4ca7062ba1f0e24fa0d58e4376e539241d7e086d7；**checks: 31 pass: 31 fail: 0 ALL PASS**（摘要 evidence/summaries/e0271j-frontgate-ev.txt 2636B 纯 LF）。PIN=builder .local/frontgate-ev-r531/{recon1→facts.json→gen_probe1} 机械注入零手抄；生成期自检红 2 笔全检查侧（main args 遮蔽/站窗 7≠11 行）＝机器读数零改动。
- evidence_index_format（EVIDENCE.md 触及）：**6 passed 0 failed**（.local/frontgate-ev-r531/eif_run.log，exit=0）。
- 聚焦口径，全量未跑（多窗口令）。

## 未决项（沿留移交 R532 起）

①0x6f591310/0x6f771125 新见 callee 体级；②0x6f5ea240 余四宿主 {0x6f5ddda0/0x6f8a8910/0x6f8aad10/0x6f8ad6e0} 身份域谱（0x6f5e6660 已 join）；③2848d0 新见非尾站六目标体级；④R529 沿留①桶四运行期可达性（他机承原样）；⑤R530 沿留①运行期 submit(2) 间接写通道（他机承原样）；⑥R530 沿留③ E-0271 未决① P3 网络域（承原样）；⑦R527 沿留③④⑤承原样。

## 账目

- docs/evidence/e0271.md（增补·FRONTGATE-EV·纯 CRLF 尾追加·CR 290→300 守恒断言）
- docs/tracks/tr-glue.md（前沿 R531 置顶·动态锚第一条前沿行〔R529 行〕1:1 前插·未触区字节恒等断言内置）
- docs/EVIDENCE.md（E-0271 行增补列瘦身五笔〔S55RT/DCSPEC/C1FIX/FLAPW/CHOST2＝承载节头在档机械核〕＋尾 token「；FRONTGATE（R531）」＝格 159→158≤160·段全≤50·CR 397 守恒断言·恰一行差）
- evidence/parsers/probe_e0271j_frontgate_ev.py＋evidence/summaries/e0271j-frontgate-ev.txt 两新件（PATH=blobfile 等号形）
- 本任务记录（工作树形）
- 工作件留 .local/frontgate-ev-r531/（recon1/facts.json/gen_probe1/build_docs/build_docs2/blob×4/日志）不入仓

## 盘面与并行窗

盘面他窗在途件零触碰零卷入：sdbhost20 两 M＋render-sdbhost20 M＋audio-hitcc M＋q2sub 残留（开工已在途）；班中新增 AUDIO-SILENCECAS-W（audio.rs M/music_cascade.rs/test/任务记录）与 RENDER-CX6B0-EV（cx6b0 探针/摘要）在途件同样零触碰。sentinel clean。

## 续跑令核转笔（2026-12-20 第二轮）

- 调度续跑令「本窗已停轮，任务面未见落库提交」受理对账＝**调度快照陈旧**（同 AUDIO-REGCHAIN2 d7958d1d7／S55RETRIG 4c27bf96d／FLAPMODEL 88d42a67e／PANELDEEP 51af2b34c 先例形）＝fetch 后 origin/main=6fffac293 包含本刀提交 6c43c630d（`git merge-base --is-ancestor` 实证 ANCESTOR_YES）＝本窗任务面（R530 节沿留移交②兑现＝R529 沿留②③④＋R527 沿留②）**已完整落库推远**。
- 核验读数七面＝①menu 台账末节现读 R531（本刀节顶）＋「## R531」节头在档＋检索句「R529 沿留②③④就此闭合」在档＝②台账 R531 节 origin/main blob 在档＝③probe/summary origin/main 哈希 SAME {probe d5fea37f4ad67084…／summary a64ef923ee51d50d…＝双跑同哈希记录值前缀}＝④e0271.md「增补·FRONTGATE-EV」节头在档＝⑤EVIDENCE.md E-0271 行「；FRONTGATE（R531）」token 恰 1＝⑥tr-glue 前沿「menu R531」行恰 1＝⑦本刀之后新落库两笔 {b995594f4 RENDER-CX6B0-EV render R258／6fffac293 AUDIO-SILENCECAS-W audio 轮 100}＝姊妹窗各自沿留消费面·虽均触 docs/EVIDENCE.md（各自 E-ID 行）但 E-0271 行 token 复验恰 1 未被回滚＝与本面零行为交集。
- 盘面残留＝他窗在途/余件（sdbhost20 两 M/audio-hitcc M/render-sdbhost20 M/q2sub 残留）零触碰零卷入＝本窗零残留＝crates/ 零触碰＝**任务面完整闭合·零可做零行为收班**。
- 沿留移交（R532 起）七件承台账 R531 节移交行原样（①0x6f591310/0x6f771125 新 callee 体级②0x6f5ea240 余四宿主身份域谱③2848d0 新见非尾站体级④⑤⑥运行期/网络域他机承原样⑦R527 沿留③④⑤承原样）。
- 全量未跑〔多窗口令〕＝本笔纯记录笔零行为零探针零 crates 零共享档＝账目＝本任务记录续笔（工作树形·唯一落库件·本窗独占）＝检索锚：本笔按提交哈希（本提交）或任务记录「续跑令核转笔」节核落库＝提交后收班

## 续棒第三轮核转记录（MENU-FRONTGATE2-EV·menu 台账 R532＝R531 节沿留移交①兑现）

- 调度续棒令受理（取证窗身份·同窗续棒）：任务面＝R531 节沿留移交①＝0x6f591310/0x6f771125 新见 callee 体级（沿留③六目标＝死窗 PANELDEEP 域留勿取·④⑤⑥运行期/P3 不取·避让名单四窗零交集）。开工 fetch HEAD==origin/main==8b09ebdaa＝台账末节现读 R531 取 R532（「## R532」零占用）＝件名谱 frontgate2/e0271k 零占用。
- 查库分流：0x6f771125＝e0134 L167 ④跨域销面既档（__security_check_cookie·cmp ecx,[0x6fb6a774]·jne 0x6f771c63·repz ret·cookie 写站 0x6f772600·E8 端 17320）＝引用即闭＋机读 join 复核；0x6f591310 唯一出处＝R531 自落沿留＝空洞成立本窗首录。
- 机读定谳＝①FUN_6f591310 首录 [0x6f591310,0x6f591348) 56B/18 尾 ret 8·零直调·零 vtable＝双子对象 {+0x124/+0x12c} vt[0] 双参调×2＋or [esi+0x20],0x80000 旗写（世界启动旗族值 join e0212/e0231·语义归属不发明）＝E8 callers 恰 4 站 3 宿主 {0x6f5e4330＝CAbilityCargoDrop vt slot63 槽体 298B/92 RTTI 机读/0x6f5e8700 非虚 569B/196×2/0x6f5ea240＝R531 面二消费宿主 join}；②0x6f771125 站级四条逐位 join＋机读精确形（jne 7502 短跳 0x6f77112f→jmp 0x6f771c63 中转·既档语义无损·非勘正）＋E8 端恰 17320＝既档计数 join＋cookie 0x6fb6a774＝R531 disps 站源 join（2848d0 序言三连＋尾站 xor ecx,ebp /GS 形）＝边界注记＝0x6f771134 起相邻体打包区无 cc 墙·字节级 extent 不闭合（站级/计数级已闭）。
- 验证＝probe_e0271k_frontgate2_ev.py 14/14 ALL PASS＝--write 双跑＋--check 复跑同哈希 sha256 883d0dcb531a06d1a7c4bf020c3e0c49998a33e3f26c8c1709c4210d4bd69024（摘要 e0271k-frontgate2-ev.txt 1756B 纯 LF）＝PIN=builder .local/frontgate2-ev-r532/{recon2→facts.json→gen_probe2} 机械注入零手抄＝生成期自检红 3 笔全检查侧（py() 括号/bash 转义引号/fn_extent seq 键）＝机器读数零改动。
- 账目＝docs/evidence/e0271.md（增补·FRONTGATE2-EV·纯 CRLF 尾追加·CR 300→308 守恒断言·账目文本 CR 预测 310→308 等长字节修正三处）＋docs/tracks/tr-glue.md（前沿 R532 置顶·动态锚 R531 行 1:1 前插）＋docs/EVIDENCE.md（E-0271 行增补列瘦身四笔 CHOST1/C1F/S55R/FLAPMOD＝承载节头在档机械核＋尾 token「；FG2（R532）」＝格 158→159≤160·CR 397 守恒·恰一行差）＋menu 台账 R532 节＋evidence/parsers/probe_e0271k_frontgate2_ev.py＋evidence/summaries/e0271k-frontgate2-ev.txt 两新件（PATH=blobfile 等号形）＋本记录续笔（工作树形）＝工作件留 .local/frontgate2-ev-r532/ 不入仓。
- 未决项（沿留移交 R533 起）＝①0x6f5e4330/0x6f5e8700 体级逐句（身份快照已钉）②0x6f591310 子对象 vt[0] 目标体与 0x80000 旗消费方③2848d0 非尾站六目标（死窗 PANELDEEP 域留·勿取）④–⑦运行期/P3/R527 沿留③④⑤承原样。全量未跑〔多窗口令〕＝**R531 节沿留移交①就此闭合**·本刀落库即收班不自任接续〔落库即补位制〕＝检索锚：台账 R532 节「R531 节沿留移交①就此闭合」句。
