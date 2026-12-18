# BATTLE-CARRY9-EV 任务记录（2026-12-19·battle 台账 R542·纯取证零码）

## 目标
R541 沿留移交①③④⑤闭合（前窗 CARRY8 ee3dd977 落库后的沿留行）：①[ai+0x6c] 宿主类归属（RTTI/COL→TD→名串走查定名）；③FUN_6f8a4b00/FUN_6f8a2c10/FUN_6f675d60/FUN_6f40ebd0 own-body 四体；④SEH handler 0x6f941e10/0x6f941ec8 own-body；⑤FUN_6f8aa730 own-body（真界已钉）。沿留②（0xd0006 订单 id 业务名）归订单域窗不自取；沿留⑥（R534④⑤⑥⑦⑧）承原样。

## 对账与取号
- fetch 后 origin/main == 本地 HEAD == ff7c6420（SEAM-DEV）起步；**班中前移 ff7c6420→67a5878e**（menu 域六笔·MENU-SCRIPT3-EV R483〔撞号让号 R482 被 MENU-CONFIRMARM-W 先落库保号 19d4ba55b〕等·与本窗三共享档零交集＝battle 台账/e0278/tr-battle 三 blob 哈希跨前移恒等 4cf4d20b/09fdf307/3ea74dfa＝形态⑰零交集直提·blob 自 67a5878e HEAD 构造随带无害）；fetch 两次 TLS 瞬断＝git 退出码换路重试配方在档。
- 台账末节现读 R541 零占＝取 R542。
- 前身窗 CARRY7（sess_519f1a45）核态＝idle·updatedAt 停滞逾 1.5h·无落库＝判死成立；盘面零其留盘件（?? 两件 probe_render_sdbhost4_ev.py/render-sdbhost4-ev.txt 属 RENDER-SDBHOST4 在飞窗·零触碰）。CARRY8（sess_9db05287）idle＝已收班。
- 盘面三件 M（battle 台账/e0278.md/tr-battle.md）判定＝CARRY8 BLOBFILE 伪影（worktree blob c5ccb48b/dd772b5e/44b6281c 均命中 ee3dd977 前的历史 blob·git diff 纯删除＝缺 R541 节/注记/前沿行）＝`git restore` 归位后开工（sentinel --fix 先行）。

## 查库先行（空洞判定）
七目标（FUN_/0x 两形·docs/evidence/ 全文＋evidence/summaries/ 全历史时代）命中全为站级/caller 级/容器级：6f8a2c10∈e0215-round2/e0256-prodline（caller 行）、6f675d60∈e0264:549（callee 级订单带语义）、6f8aa730∈e0250e-cells-scan:960-961（caller 站行）＋e0333-portrait-static:151（宿主名单行）、6f8a4b00/6f40ebd0/6f941e10/6f941ec8 仅 CARRY8 自身登记＝own-body 零在档＝空洞成立。

## 证据 ID 与资源依赖
- 既档 join：e0099（cookie fn 0x6f771125 钉）、e0330（Group C 语义标签 CAiCaptain(+0x6c)/CAiPlayer(+0x2d0)、Q4 旗表）、e0264:549、e0250e、e0333、e0278 CARRY8 注记（R541 定谳①②④⑤）、CARRY4（[0x6fbf1854]+0x2c CAgentPtr 链）、e0002（RTTI 全类表名级）、R535 定谳②（0x6f89fe30 CAiCaptain+0x6c bit0 setter）。
- 资源：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a 动前实跑一致；capstone 5.0.7；零 REA job（全零桥 capstone＋PE 直读）。

## 实现范围（定谳摘记·全机器读数详见探针/摘要）
1. **①[ai+0x6c] 宿主类＝CCaptainAI**：负探针全图 `.?AVCAi*`/`.?AVCAiCaptain`/`.?AVCAiPlayer` 全零＝e0330 Group C 语义标签非 RTTI 名；AI 族七类 vtable−4→COL(sig0)→+12 TD→+8 名串机器走查全录（CCaptainAI vt 0x6fa6a834/COL 0x6fad04d4/TD 0x6fbb7e50/名串 .?AVCCaptainAI@@）；CCaptainAI slot86＝0x6f8a7510 首指令 `mov eax,[ecx+0x6c]` 旗查询 getter；FUN_6f8a4b00 [esi+0x6c] rmw 对站 0x6f8a4b4d/0x6f8a4b64（bit8=0x100 GroupTimedLife·CARRY8 (丁) 语义既档）＝ai 归 CCaptainAI。对照注记＝共享基实现站群 {0x6f89abea,0x6f89f07b,0x6f89f07e,0x6f89cf2d,0x6f89cf30}（CThreadAI/CGuardPost/CCompAI 同函数指针）＝非独占不碍归属；+0x2d0 虚槽七类全零（「CAiPlayer+0x2d0」C++ 类归属未定＝沿留残面）。
2. **③四体 own-body**：FUN_6f8a4b00 真体 [0x6f8a4b00,0x6f8a4c6b) 363B/125 条 sha 63b2bd0c…e7de7＝**R541「570B/206 条」折叠勘正**（真体后 cc×5 垫 0x6f8a4c6b..6f＋FUN_6f8a4c70 [0x6f8a4c70,0x6f8a4d3a) 202B/76 条新登记 sha bf54ad5e…8ad31·SEH push 0x6f941ef0·唯一 E8 入口站 0x6f8939c9·4580 的 E8 站目标＝4b00 本体不变）；FUN_6f8a2c10 262B/80 条复钉 sha 6ac05853…13eeb；FUN_6f675d60 293B/87 条复钉 sha d224ff97…06deba；FUN_6f40ebd0 [0x6f40ebd0,0x6f40ec28) 88B/42 条 extent 新钉 sha 64486c98…0d99e。
3. **④SEH cookie-thunk 三体**（同构 mov edx,[esp+8]→xor→call 0x6f771125〔e0099 钉〕→mov eax,<imm>→jmp 0x6f771234 共享真 handler·三体同尾）：0x6f941e10 37B/10 条 sha 1652625c…1fe57（imm 0x6fb54068·push 场 0x6f8a4586＝CARRY8 站 join）；0x6f941ec8 27B/7 条 sha 652077cc…2fd48（imm 0x6fb54354·push 场 0x6f8a4b06）；0x6f941ef0 27B/7 条新登记 sha f7fcf505…aa733（imm 0x6fb545a0·push 场 0x6f8a4c76）。
4. **⑤FUN_6f8aa730 own-body＋真界三函数勘正**：真体 [0x6f8aa730,0x6f8aa980) 592B/203 条 sha 4f21046d…f6d9（ret 4 @0x6f8aa97d·尾无缝邻体）＝**R541「1089B/384 条」折叠勘正**（三通道：0x6f8aa980 独立入口 E8 0x6f8939b6∈FUN_6f8938e0；0x6f8aaae0 双入口 {0x6f8a8fb3∈FUN_6f8a8e90,0x6f8ad337∈FUN_6f8ace50}；aad1/b71 两道 cc 分隔＋站宿主重归属 {863,950}∈aa730/{a30}∈aa980）；新登记 FUN_6f8aa980 [0x6f8aa980,0x6f8aaad1) 337B/126 条 sha f30727e8…05ebf（ret 4 @0x6f8aaa9d·SEH push 0x6f9424b0）＋FUN_6f8aaae0 [0x6f8aaae0,0x6f8aab71) 145B/40 条 sha ac9ebe63…737bc（ret 0x10 @0x6f8aab6e）。

## 未决项（沿留移交 R543 起·按需域窗）
①0x6f771234 共享真 SEH handler own-body（三 thunk 同尾目标·零在档）；②0x6fb54068/0x6fb54354/0x6fb545a0 三 handler 数据域语义；③FUN_6f8aa980/FUN_6f8aaae0/FUN_6f8a4c70 caller 上游语义（入口站已钉）；④「CAiPlayer+0x2d0」旗域 C++ 类归属（AI 七类虚槽零·非虚槽面或他类）；⑤R541 沿留②（0xd0006 业务名·订单域窗）与沿留⑥（R534④⑤⑥⑦⑧）承原样。

## 验证结果
- probe_battle_carry9_ev.py：152/152 SELF-CHECK ALL PASS；--write 双跑＋复跑同哈希 **ae57a748282d9083636b76545095530f5dace0080f0541ad51042e26737cbff2**（摘要 5683B 纯 LF〔初版 5675B 标题修正前读数·订正笔改〕·battle-carry9-ev.txt）；SEQ 全元组逐条对拍（S2 125+S2b 76+S3 80+S4 87+S5 42+S6 10+S7 7+S7b 7+S8a 203+S8b 126+S8c 40＝803 条）＋体 sha256 锚＋rets/尾垫/next 序言/入口引用/站宿主包含断言。
- 探针文件 sha256 feac23e9…dfcb；期望表由生成器 .local/battle-carry9-ev/gen_probe.py 机器产出（零手抄·生成器不入仓）。
- 同域回归：probe_battle_carry8_ev.py --check SAME（摘要 5b253dd3…2582 恒等＝CARRY8 注册值零漂移）。
- cargo 门不适用（EVIDENCE.md/TRACKS.md 索引 token 零触碰＝evidence_index_format 不适用）；全量未跑（多窗口令）。

## 账目
docs/evidence/e0278.md（注记增补·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋台账 R542 节（同款 BLOBFILE）＋docs/tracks/tr-battle.md（前沿 R542 置顶·R541 降次位·动态锚「- 已取证（battle R541」1:1 前插）＋evidence/parsers/probe_battle_carry9_ev.py＋evidence/summaries/battle-carry9-ev.txt 两新件＋本任务记录＝crates/ 零触碰＝他窗在途件零触碰零卷入＝工作件（recon.py/recon_run.log/recon_out.txt/gen_probe.py）留 .local/battle-carry9-ev/ 不入仓＝零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。

---

# 续棒二（2026-12-19·battle 台账 R543·R542 沿留移交①–④闭合）

## 目标
R542 节沿留移交①②③④：①FUN_6f771234 共享真 SEH handler own-body；②0x6fb54068/0x6fb54354/0x6fb545a0 三 handler 数据域语义；③FUN_6f8aa980/FUN_6f8aaae0/FUN_6f8a4c70 caller 上游语义；④「CAiPlayer+0x2d0」旗域 C++ 类归属。沿留⑤（0xd0006 订单域/R534④–⑧）承原样不自取。

## 对账与取号
- 本地 HEAD 016fb508（RENDER-SDBHOST5-EV R206 在途未推·render 域·与本窗零交集）·origin/main 6f0bbb24；battle 域三档 worktree==HEAD 净；台账末节现读 R542 零占＝取 R543。避雷窗三 ?? （probe_e246t/probe_storm_cb287）零触碰。

## 查库先行
0x6f771234 既有命中＝e0134（jmp 站两处）/e0300（cookie filter 尾族）/e0302:1162（名级「__except_handler4 common」）＝own-body 零在档；6fb54068/43 54/45a0 仅本窗 R542 登记＝零在档；6f8938e0/6f8a8e90 仅 R542＝零在档；6f8ace50＝e0250:1653 布点回调臂/e0261:61 18 站谱（名级 join·own-body 零）；④R534④/R535④/R537 既档已闭环形→复钉型。Game.dll sha256 动前 MATCH。

## 定谳摘记（全机器读数·详见探针/摘要）
1. **①FUN_6f771234＝6B ff25 IAT thunk＝MSVCR120.dll!__CxxFrameHandler3**（[0x6f771234,0x6f77123a)：ff 25 80 e4 94 6f＝jmp [0x6f94e480]；IAT 槽∈.rdata·Hint/Name RVA 0xb5584e·hint 372）＝**e0302:1162「__except_handler4 common」名级勘正候选**（原文不回改）＝census 全图 E8/E9→234 恰 **10532 站**（filter 尾族全谱·数据节 dword 零）；邻接 **0x6f771125＝__security_check_cookie 本体** [0x6f771125,0x6f77112f) 10B（cmp ecx,[0x6fb6a774]·jne→[0x6f77112f,0x6f771133) jmp 0x6f771c63 失败路·repz ret 成功路·e0099 cookie 钉逐字对合）＝e0302 thunk 全形「call 0x6f771125 cookie」机制坐实。
2. **②三 FuncInfo**（三 thunk mov eax,<imm> 实参＝__CxxFrameHandler3 调用约定自洽）：0x6fb54068↔FUN_6f8a4580（magic 0x19930522·maxState 2·pUnwindMap 0x6fb54058＝FuncInfo−0x10·unwind {−1, 0x6f941e00 funclet∈.text}）；0x6fb54354↔FUN_6f8a4b00（maxState 1·unwind {−1}）；0x6fb545a0↔FUN_6f8a4c70（maxState 1·unwind {−1}）；thunk imm 站 {0x6f941e2b/0x6f941ed9/0x6f941f01} 一一 join＝funclet 0x6f941e00 新钉（extent 沿留）。
3. **③caller 上游**（census：6f8aa980 E8 恰 1 {0x6f8939b6}·6f8a4c70 E8 恰 1 {0x6f8a44a9}·6f8aaae0 E8 恰 2 {0x6f8a8fb3,0x6f8ad337}）＝**勘正（R542 沿留宿主误判·机器证据）**：FUN_6f8938e0 [0x6f8938e0,0x6f89395c) 124B 不含站 0x6f8939b6＝真宿主 **FUN_6f893960 [0x6f893960,0x6f8939be) 94B**（非 55 序言起点 mov ecx,[0x6fbf1854] thread 门→0x6f044150×2→defense/attack-captain getter 0x6f89b4e0/0x6f89b3c0〔e0330:57/58 既档 join〕→call aa980(ecx=attack 结果)）＝lesson 173 站址邻域≠归属再例（回扫漏非标起点）；adjacent jmp-thunk wrapper [0x6f8939c0,0x6f8939c9)→0x6f8938e0＋SEH 体 [0x6f8939d0,0x6f893cbe) 750B；FUN_6f8aaae0 双站宿主＝FUN_6f8a8e90 [0x6f8a8e90,0x6f8a8fe2)（vt+0xb8 位置 getter→0x6f03b720→call）＋FUN_6f8ace50 [0x6f8ace50,0x6f8ad366)（e0250:1653/e0261:61 既档 join·同 0x6f03b720 形）＝共同语义＝位置对读取后 ecx 传参调用；FUN_6f8a4c70 ← FUN_6f8a4310 [0x6f8a4310,0x6f8a4572) 610B（4580 前邻体·call 0x6f8a51c0 门→call 4c70）＝三宿主 extent 级新钉（逐句沿留）。
4. **④「CAiPlayer+0x2d0」↔CCompAI 复钉闭合**：0x80181 全图 .text imm32 恰 1＝场 0x6f89cae9（station 0x6f89cae3 or [esi+0x2d0],0x80181·字段位=站+6 对合 R534④ 既钉）＋Init extent 复钉 [0x6f89ca20,0x6f89cba6) 390B/85 条（R534④ 恒等）＋站 0x6f89caa2 mov [esi+0x2d0],0＋ctor 站 0x6f896df1 mov [edi+0x2d0],0（R535④ 复钉）＋CCompAI RTTI 三重 {vt 0x6fa6a57c/COL 0x6fad012c/TD 0x6fbb7c38/.?AVCCompAI@@}＝**「CAiPlayer」↔CCompAI 机器闭合**＝AI 语义标签全景收口（CAiCaptain↔CCaptainAI R542①＋CAiPlayer↔CCompAI 本刀＝e0330 Group C 双旗域类属双闭）。

## 沿留移交（R544 起·按需域窗）
①funclet 0x6f941e00 own-body（extent 沿留·0x6f941e10 前邻）②三宿主 own-body 逐句（FUN_6f893960/FUN_6f8a4310/FUN_6f8a8e90/FUN_6f8ace50·extent 已钉）③0xd0006 订单域/R534④–⑧承原样＝R542 沿留①②③④就此闭合。

## 验证结果
probe_battle_carry9b_ev.py：**10630/10630 SELF-CHECK ALL PASS**（首跑零自检红）；--write 双跑＋复跑同哈希 **e47f854258d9d126ba2c28c5420e47882bd2b59bf0b735d9a1da58780bb39e3e**（摘要 3261B 纯 LF·battle-carry9b-ev.txt）；探针文件 sha256 ac0e62fe…308d9；S1 census 10532 站逐站 rel32 重算断言。同域回归：probe_battle_carry9_ev.py 152/152 PASS＋probe_battle_carry8_ev.py --check SAME。cargo 门不适用；全量未跑（多窗口令）。

## 账目
docs/evidence/e0278.md（注记增补·BLOBFILE）＋台账 R543 节＋docs/tracks/tr-battle.md（前沿 R543 置顶）＋probe/summary 两新件＋本记录续笔＝crates/ 零触碰＝他窗在途件零触碰＝工作件（gen_probe_b.py）留 .local/battle-carry9-ev/ 不入仓＝零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 REA job 零 unicorn/执行台。

---

# 续棒三（2026-12-19·battle 台账 R544·R543 沿留移交①②闭合·本会话末棒 2/2）

## 目标
R543 沿留移交①②：①funclet 0x6f941e00 own-body（extent 沿留→体级）；②三宿主 own-body 逐句（FUN_6f893960/FUN_6f8a4310/FUN_6f8a8e90/FUN_6f8ace50）。沿留③承原样不自取。

## 对账与取号
- fetch 后 origin/main == HEAD == d65e3bd4（AUDIO-TESTINV-W 轮 89）；battle 域三档 worktree==HEAD 净；台账末节现读 R543 零占＝取 R544。

## 查库先行（单名假阴性防坑兑现）
- 0x6f941e00：全库零命中（除本窗 R543 登记）＝真空洞。
- FUN_6f893960：**e0330 A078 名级 join＝RemoveSiege()V**（reg=0x6f8933d3）＋e0330-drive-emu:69「空上下文安全 no-op」＝own-body 零在档。
- FUN_6f8a4310：e0256:96 caller 行级（0x6f1c3330 callers 谱）＝own-body 零。
- **FUN_6f8ace50：e0340:552 own-body 语义全形在档（WSIM-EV22 窗·1292B/2 块非连续读数）＝已消费＝引用即闭非空洞**（R543 查库时 e0340 命中未开档核级＝教训笔·本刀对账修正笔勘正 R543 沿留②「四宿主」→「三宿主＋ace50 既档」）。
- Game.dll sha256 动前 MATCH。

## 定谳摘记（全机器读数·详见探针/摘要）
1. **①funclet 0x6f941e00 [0x6f941e00,0x6f941e08) 8B/2 条**＝`lea ecx,[ebp-0x48]; jmp 0x6f59fb20`＝FUN_6f8a4580 EH unwind[1] 析构 funclet（census：E8/E9 恰 0＋全节 dword 恰 1＝**0x6fb5405c＝unwind[1] 槽机器 join**〔R543 定谳② FuncInfo 读数〕）；邻接 funclet 0x6f941e08 [..,0x6f941e10) 8B/2 条（jmp 0x6f59e620·兄弟析构形·池带无垫直落）；0x6f941e10 起＝R542 S6 cookie-thunk 既档 join。走查勘正：naive 走查过冲 2667B（EH 池带 jmp 尾体链式吞并＝真界勘正既档族新例）。
2. **②FUN_6f893960 own-body [0x6f893960,0x6f8939be) 94B/35 条**＝**RemoveSiege()V**（ret c3 @39bd·尾 cc×2·int3 ZERO）＝census E8/E9 恰 0＋dword 恰 1＝0x6f8933cf＝reg 场（站 0x6f8933d3−4＝e0330 A078 逐字 join）＝纯注册绑定形（FUN_6f890a90 同形）；calls {0x6f044150×2·0x6f89b4e0 defense·0x6f89b3c0 attack·0x6f8aa980}＝thread 门→双 captain→RemoveSiege 语义。
3. **②FUN_6f8a4310 own-body [0x6f8a4310,0x6f8a4572) 610B/194 条**＝rets {0x6f8a4479/4529/4536/456f} 各 ret 4·尾 cc×14＋次体＝FUN_6f8a4580 序言（既档 join）；call 站谱 26 站（0x6f8a44a9→FUN_6f8a4c70＝R543 站坐实·0x6f89b4c0×4·0x6f89bf80×2·0x6f8a9960×2〔e0261 既档域〕·0x6f1c3330〔e0256/e0261 既档〕·8a7200/8a93e0/8a9920/8a51c0/8a5c40/8a48b0/8abe30/8abff0/8a9510 AI 带·0x6f8a9fa0/1c5010/66ea60/206680/8a8390/3648a0/03b720）。
4. **②FUN_6f8a8e90 own-body [0x6f8a8e90,0x6f8a8fe2) 338B/124 条**＝ret 8 @0x6f8a8fdf·尾 cc×14；calls {044150×2·**6675d0×2 'uref' 借出链**·02fbf0×2 类型门·038ae0×2 枚举器·03b720 位置·8aaae0}＝双槽空判→'uref' 借出→位置→aaae0（e0340 6f8ace50 同族形对照）。
5. **FUN_6f8ace50 对账修正笔**＝extent [0x6f8ace50,0x6f8ad366) 1302B sha256 0b1b6c83…536166 零漂移复钉＋e0340:552 在档 join＝两读数并存（连续 1302B 机器读数为准／e0340 1292B/2 块·原文不回改）。

## 沿留移交（R545 起·按需域窗）
①EH 池带余体（兄弟 funclet 已录·0x6f59fb20/0x6f59e620 析构 callee own-body 零在档）②FUN_6f8a4310 的 26 callee own-body 族（e0330/e0256/e0261 名级域）③承原样（R542② 0xd0006 订单域窗/R534③–⑤）＝**R543 沿留①②就此闭合**。

## 验证结果
probe_battle_carry9c_ev.py：**84/84 SELF-CHECK ALL PASS**；--write 双跑＋复跑同哈希 **f119650335a63f7dae22b0b76b24f3cd2625edcc7aeb4df0e9e3f529a191fa6f**（摘要 2572B 纯 LF·battle-carry9c-ev.txt）；探针文件 sha256 916d734b…16563；SEQ 五段 357 条全元组对拍。同域回归三支：probe_battle_carry9_ev.py 152/152＋probe_battle_carry9b_ev.py 10630/10630＋probe_battle_carry8_ev.py --check SAME。cargo 门不适用；全量未跑（多窗口令）。

## 账目
docs/evidence/e0278.md（注记增补·BLOBFILE）＋台账 R544 节＋docs/tracks/tr-battle.md（前沿 R544 置顶）＋probe/summary 两新件＋本记录续笔＝crates/ 零触碰＝他窗在途件零触碰＝工作件（gen_probe_c.py）留 .local/battle-carry9-ev/ 不入仓＝零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 REA job 零 unicorn/执行台＝本会话续棒 2/2 满＝落库即收班〔调度换新窗〕。
