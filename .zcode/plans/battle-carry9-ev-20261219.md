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
