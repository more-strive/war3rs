# BATTLE-TAKERPROT-W 任务记录（2026-12-20）

## 目标

tr-battle 可写刀⑨「9d8c 接管者协议类族模型层」消费落码（battle 台账 R600 后顺延；调度基点 HEAD=4355fc197）。模型层先落（产品模型承载＋纯函数/常量面），运行期接线沿留不接线（每帧驱动链 FUN_6f09be30/FUN_6f0996e0 承原样）。

## 证据 ID 与依赖

- 主消费：E-0335 增补「ABILACT-EV」（R592 BATTLE-ABILACT-EV，docs/evidence/e0335.md:425 起）
  - 验收入口＝探针摘要 evidence/summaries/battle-abilact-ev.txt（5201B 纯 LF，sha256 `f2de11a3d2304607fa6dfc14c94ebec82a9247b11382178c578e479d2f08b195`，动前实测同值）＋探针 evidence/parsers/probe_battle_abilact_ev.py（30303B，sha256 `1f93bb1b3dd00fa25659c5e3aa8faca3ee365928c59fd90c990f1738279d7b71`）PIN：SETTER_SEQ/SLOT33_SEQ/CD50_SEQ/BASE34_SEQ/BASE35_SEQ/WF34_SEQ/WF35_SEQ 全 SEQ＋BASE35_VT_NAMES 41 名单＋WF34/WF35_VTS 唯一覆写对。
- 邻接 join（既档引用零新取证）：E-0335 增补「ABILACT-EV2」（R594——slot33 arg0＝+0x2c 状态槽载荷·基类全族无覆写·slot31/32 覆写恰 3 类 {CTextFrame/CListBoxItem/CTimerTextFrame}→0x6f0a9d10/0x6f0a9d30）；e0094/e0325 广播族与 0x40090066 事件既档；e0334 未决8／e0244 ③勘误（9d8c takeover 语义）。
- 在库产品承载复用（先查库命中）：`game_input/input_targets.rs`（9d8c setter 纯核 `takeover_set`＋写站面＋slot34/35 偏移常量——本刀不重写 setter）；`glue/hostface.rs` targets（SLOT33_BROADCAST/PASS_VALUE_HELPER/CHILD_*_FIELD/BROADCAST_TAKEOVER_GLOBAL/SLOT34_BUBBLE/SLOT35_BUBBLE——GLUEMGR 槽号域）；`glue/evtchain.rs` targets（CD50_REF_SITES 恰 4 站/SLOT52_HIDE_VT/SLOT53_SHOW_VT）；`glue/ctrlrt.rs`（FUN_6f0beac0/b10 MouseEnter/Leave 粗面——本刀补协议级精确形：bubble 先行＋观察者查询门＋事件记录发射）；`game_input/world_pick.rs`（FUN_6f36c240 清旧 hover 纯核＋[wf+0x1c4] 门——wf 停用体 callee 锚 join）；`font/chain.rs`（0x7c/0x80 通知槽常量）。

## 证据契约（写码前钉）

机械转录＝探针 PIN 全 SEQ 逐条；零手抄新值；期望值全部取自 evidence/summaries/battle-abilact-ev.txt 与探针 PIN，不取自本实现输出。

1. **slot33 广播递归**（FUN_6f09b7f0，[0x6f09b7f0,0x6f09b82e) 62B/26·ret 4）：
   - `[this+0x2c]==0` 门（非零 jne 早退）→ `edi=[ebp+8]`（param）→ `[0x6fbb9d8c]==esi(this)` 命中则 `push param; call FUN_6f09cd50`（站 0x6f09b809）→ 子链 `[this+0x1c]` 首节点、`[node+8]` 次节点（**带符号 jle/jg 迭代**）、**子帧对象＝[node+0xc]**（本刀新钉）、虚调 `[子vt+0x84]`（站 0x6f09b81b）。
   - arg0 语义＝+0x2c 状态槽载荷透传（R594 join）；slot33 全族无覆写（R594）。
2. **释放原语 FUN_6f09cd50**（[0x6f09cd50,0x6f09cd71) 33B/13）：`call 0x6f0ca010` 查询→空则 ret 4；非空 `push 1; call 0x6f0ca020`→尾跳 `0x6f0c9830`（param 不读·R594 机读复核）；caller E8 恰 4＝{0x6f09b809 slot33/0x6f09b83b slot34 基/0x6f09b865 slot35 基/0x6f0c1904}（join evtchain::targets::CD50_REF_SITES）。
3. **slot34/35 协议双件基类默认**（0x6f0beac0/0x6f0beb10 各 67B/19）：序＝GLUEMGR 槽34/35 上冒体先行（0x6f09b830/0x6f09b860）→ 状态位 0x10（set 0x6f0be2d0／clear 0x6f0bf2f0）→ 观察者查询 `0x40090066`（0x6f0566d0）命中才发射：`[0x6fb664f4]=0x40090066`＋`[0x6fb664fc]=1/0`＋`push 0x6fb664ec`→`call [vt+0x10]`（slot4 fire 入口）。vt 行＝+0x88（slot34 激活）／+0x8c（slot35 停用）＝setter 通知对（join input_targets::TAKEOVER_OFF_*）。
4. **协议类族 41 vt RTTI 名单**（探针 BASE35_VT_NAMES 排序序·零改动转录）＋CWorldFrameWar3 vt 0x6f98dcd0 唯一覆写 slot34/35（全镜像扫描恰 1）＝族总 42 vt 身份定谳；9d8c 值域＝帧树 CControl 系帧对象；每帧驱动链 FUN_6f09be30→FUN_6f0996e0（slot10 点测试命中帧）→setter（caller E8 恰 1 站 0x6f09bf4e）——**沿留不接线**。
5. **wf 覆写对逐句**：
   - 激活 0x6f3679a0（227B/74）：getter 0x6f34f3a0(0,0)→None 或 `[gameui+0x1ac]==0` → **早退支＝仅 call 0x6f09b830 后 ret**；主路＝0x6f350bb0 两查询（`[gameui+0x220]` 先／`[gameui+0x210]` 后）：q220≠0 臂＝`0x6f3c3370(this=[+0x220],1)`→`[wf+0x250]`≠0 则 `0x6f3c36b0(this=[wf+0x250],0)`→恒走渲染藏链 `0x6f0ca020(0,gameui)→[edx+0xd0]`（slot52）；q220==0 且 q210≠0 臂＝`0x6f368d60(wf)`→门（`[wf+0x2f8]≠0 ∨ [wf+0x300]≠-1`）开则 `[wf+0x2fc]=1` 且走渲染藏链、门闭跳尾；两查询全空直落尾。尾＝`[wf+0x1c4]=1`＋call 0x6f09b830＋call 0x6f3697c0。
   - 停用 0x6f367a90（161B/52）：getter→None 或 `[+0x1ac]==0` → **早退支＝直接 ret（无 bubble——与激活早退不对称）**；主路＝`0x6f0ca020(0,gameui)`≠0 则 `[edx+0xd4]`（slot53 show）＋`0x6f36d1a0(wf)`→门（同谓词）开则 `[wf+0x2fc]=0`→`0x6f350bb0(gameui,[+0x220])`≠0 则 `[wf+0x248]=0`＋`0x6f3c3370(this=[+0x220],0)`→尾＝`0x6f36c240(wf)`（join world_pick 清旧 hover）＋`0x6f369810(wf,0,0,0)`＋尾跳 0x6f09b860。
6. **拆除体通知槽形全钉**（FUN_6f098f50）：9d88→`[vt+0x74]`(slot29)／9d8c→`[vt+0x8c]`(slot35)／9d90→`[vt+0x94]`(slot37)／9d94→`[vt+0xa0]`(slot40)。

## 未决项（沿留·不猜）

- wf 体 callee own-body（0x6f3c3370/0x6f3c36b0/0x6f368d60/0x6f36d1a0/0x6f3697c0/0x6f369810）＝R592 沿留⑤承原样（e0333/e0262 既档 callee·按需域窗）；0x6f36c240 已有 world_pick 清旧 hover 纯核（join 不重写）。
- 运行期接线（每帧驱动链/family vt 实例解析）＝承原样；9d8c 写方值面（谁调 setter）input_targets 边界注记承原样。
- 0x6f0be2d0/0x6f0bf2f0 状态位助手 own-body、0x6f0566d0 观察者查询 own-body＝未逐句（本刀只钉站锚与序）。
- slot33 带符号子链迭代（jle/jg）与 `[node+0xc]` 间接的链内语义（TRef 包装节点布局）＝站级转录，节点结构域词沿留。

## 实现范围

- 新件 `crates/war3/src/game_input/taker_prot.rs`（模型层：常量锚＋slot33 广播递归纯核＋基类双件协议序纯核＋41 名单与行归属解析＋wf 覆写对纯核＋拆除通知表＋驱动链沿留锚）。
- 声明于 `crates/war3/src/game_input.rs`；复用面 const-join（input_targets/hostface/evtchain/world_pick/font）。
- 测试 `crates/war3/tests/battle_takerprot_e0335.rs`（摘要 sha 钉＋PIN 名单/SEQ 转录对拍＋纯核分支向量）。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零新 REA job、零 unicorn/执行台。

## 验证口径

多窗口令：定向套件 `battle_takerprot_e0335`＋同域回归＋`cargo check -p war3 --lib`；全量未跑（多窗令）。

## 验证结果

- 本窗留盘稿（收编前）实跑：`battle_takerprot_e0335` **10/10**（test4.log·EXIT 0；首跑 9/10 后 g3 两笔站归属断言检查侧修正＝cd50 caller 站 1/2 属 GLUEMGR 槽34/35 上冒体〔基类默认件经上冒体调 cd50〕，非基类双件体本身）；同域回归 `battle_input_e0335` 16/0＋`battle_input_e0335b` 9/0＋`glue_dispatch_e0094` 7/0＋`glue_hostface_e0094` 9/0；`cargo check -p war3 --lib` EXIT 0；rustfmt 三件 CLEAN。
- 现盘终态（＝R602/R604 收编落库版）复跑：`battle_takerprot_e0335` **12/12**（test5_final.log·EXIT 0——R604 续棒扩展 G10/G11 后版本·本窗实跑读数非转述）。
- 全量未跑（多窗口令）。

## 对账收班笔（2026-12-20 续跑令受理·零行为）

- **世系**：本窗（sess_9d481809 BATTLE-TAKERPROT-W）班中待批卡挂起（runtime_command_587·needs_attention＝追加⑦形态非卸出）；调度令指定接棒窗照常推进，前身留盘码件三件（taker_prot.rs/battle_takerprot_e0335.rs/game_input.rs 声明）由接棒窗按追加⑳配方收编——先实跑＋needle 8 组 containment 对摘要对拍（0 伪影）＋BASE35_VT_NAMES 三处恒等＋测试引用库符号 grep 全在库＝收编前置三核全过。
- **任务面已被完整消费落库（引用即闭）**：R602 `98cbeaa15`（BATTLE-TAKERPROT2-W＝可写刀⑨「9d8c 接管者协议类族模型层」消费落码·套件 10/10·tr-battle 可写刀⑨行「已落码 R602·前身窗留盘稿收编」在档＋e0335.md 消费注记三节头在档）＋R604 `5bc992c53`（续棒＝R594 ABILACT-EV2 slot33 arg0 全链模型补全·套件扩展 12/12·e0335.md 消费注记六节头在档）＋`40b6bd2d5`（其零行为收班笔）。台账 R602/R604 节在档现读核毕；本窗收班前现盘实跑 12/12 直证收编版可复现。
- **沿留归属核读**：R604 已裁定 wf 体 callee own-body 中 0x6f36d1a0 已在库消费（order_error.rs）、余五体归取证窗；运行期接线（每帧驱动链/family vt 实例解析/9d8c 写方值面）他机承原样——本窗无未覆盖余项。
- **零可做零行为收班**：本任务记录为本笔唯一落库件（工作树形）；盘面其余 M/?? 件全为他窗在途（sdbhost20 两 M／audio-hitcc M／render-sdbhost20 M／q2sub 残留／notifchain2 系／frontgate5 系）零触碰零卷入；工作件留 .local/battle-takerprot-w-r601/（tmp·test1-5/check/regress 日志）不入仓。
- **调度侧待办（承 R602/R604 记载）**：本窗待批卡 runtime_command_587 需用户处置。
- **检索锚**：本笔按提交哈希（本提交）或本任务记录「对账收班笔」节核落库＝提交后收班。

## 对账注记二（第二道同文案续跑令·fa ff7b13d 先例形·纯记录笔·零行为）

- **令面快照陈旧两处**：①「现末节 R601＝姊妹取证窗已落库 9ae284a73」——9ae284a73 本就是本窗调度基点 4355fc197 的祖先（开工前已落库·merge-base --is-ancestor 实证），台账 HEAD blob 末节现读 **R604/605/606**；②「任务面未见落库提交」——本窗对账核转笔 **`b576e47f1`** 已落库并推远，fetch 后 `HEAD==origin/main==b576e47f1`＋merge-base --is-ancestor ANCESTOR_YES 实证＝该笔即本窗最新落库提交。
- **任务面闭合状态复验（现读）**：tr-battle 可写刀⑨行「已落码 R602」在档；e0335.md 消费注记三（R602）/消费注记六（R604）节头在档；台账 R602/R604 节在档；套件 battle_takerprot_e0335 现盘 12/12（本窗上一班终态实跑 test5_final.log）＝面已闭·「范围已被并行窗消费」先例消化完毕。
- **停发判据（调度侧）**＝battle 台账末节现读 ≥ R602 且「9d8c 接管者协议类族模型层就此闭合」句在台账 R602 节，且本窗对账笔 b576e47f1 ∈ origin/main（`git merge-base --is-ancestor b576e47f1 origin/main`）＝三件全真即可停发本窗同文案续跑令；若仍见「无落库」按 TLS 瞬态假象形核 push 日志行与 origin/main 跟踪引用（fa ff7b13d 判据同谱）。
- 本注记为本笔唯一增量；其余沿「对账收班笔」节原样（零可做零行为收班）。
