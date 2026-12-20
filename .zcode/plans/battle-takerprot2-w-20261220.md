# BATTLE-TAKERPROT2-W 任务记录（2026-12-20）

## 目标

tr-battle 可写刀⑨「9d8c 接管者协议类族模型层」消费落码（battle 台账 R601 后顺延＝本刀取 R602）。**接替前身窗**：sess_9d481809 BATTLE-TAKERPROT-W（needs_attention·runtime_command_587 待批卡挂起＝追加⑦形态非卸出；两度受理令均未落库）。前身留盘码件三件按追加⑳配方「先实跑套件＋needle 逐条机械对拍」后收编，零钉值改动。

## 前身窗核态（开工第一步对账）

- ListSessions+ReadSession：sess_9d481809 status=needs_attention·executionId=runtime_command_587·updatedAt 06:25:38Z＝**待批卡挂起可复活形态**（追加⑦）。处置＝调度令指定接棒照常推进；不 InterruptSession、不代批；落库后 SendToSession 核转通知；收班简报列调度侧待办（该待批卡需用户处置；若放行其续跑，其开工对账按台账 R602 节「就此闭合」句核落库零触碰收班）。
- 其留盘件：任务记录 .zcode/plans/battle-takerprot-w-20261220.md ??（零触碰零代提交·只读参考）＋码件三件（taker_prot.rs ??／battle_takerprot_e0335.rs ??／game_input.rs M·本刀收编对象）＋.local/battle-takerprot-w-r601/（零触碰）。

## 证据 ID 与依赖

- 主消费：E-0335 增补「ABILACT-EV」（R592，docs/evidence/e0335.md:425 起）＋邻接 join「ABILACT-EV2」（R594——slot33 arg0＝+0x2c 状态槽载荷·slot33 全族无覆写·slot31/32 覆写恰三类）。
- 验收入口＝探针摘要 evidence/summaries/battle-abilact-ev.txt（sha256 `f2de11a3d2304607fa6dfc14c94ebec82a9247b11382178c578e479d2f08b195`·5201B 纯 LF·动前实测同值）＋探针 evidence/parsers/probe_battle_abilact_ev.py（sha256 `1f93bb1b3dd00fa25659c5e3aa8faca3ee365928c59fd90c990f1738279d7b71`·30303B）PIN：SETTER/SLOT33/CD50/BASE34/BASE35/WF34/WF35 全 SEQ＋BASE35_VT_NAMES 41 名单＋WF34/WF35_VTS。
- 在库复用（先查库命中·零重写）：`game_input/input_targets.rs`（takeover_set 纯核＋TAKEOVER_OFF_*＋写站——本刀 join 不重写）；`glue/hostface.rs` targets（SLOT33_BROADCAST/PASS_VALUE_HELPER/SLOT34_BUBBLE/SLOT35_BUBBLE/BROADCAST_TAKEOVER_GLOBAL）；`glue/evtchain.rs`（CD50_REF_SITES/RENDER_INVALIDATE/SLOT52_HIDE_VT/SLOT53_SHOW_VT）；`game_input/world_pick.rs`（0x6f36c240 清旧 hover 纯核——wf 停用尾 join 不重写）；`font/chain.rs`（0x7c/0x80 通知槽常量）。
- Game.dll sha256 e04d1716603c075e…0c3a 动前实跑一致（写码窗零触二进制）。

## 收编前置机械核（追加⑳配方·全过）

1. **实跑**：新套件 battle_takerprot_e0335 **10/10**（G0–G9 全绿·无 E0432 潜伏）。
2. **needle 逐条 containment 对摘要**：8 组行锚＋token 全命中 0 伪影（含全角/半角与箭头形逐字比对；摘要 sha/探针 sha 双钉全等）。
3. **名单恒等**：BASE35_VT_NAMES 探针/测试/模型三处 41 名逐条恒等（机械提取比对）。
4. **库符号在库**：测试引用的 input_targets/hostface/evtchain 符号 grep 全命中（E0432 类编译红潜伏排除）。

## 证据契约（前身窗已钉·本窗核验后沿用）

机械转录＝探针 PIN 全 SEQ 逐条；零手抄新值；期望值全部取自摘要与探针 PIN。六面：slot33 广播递归／释放原语 FUN_6f09cd50／slot34/35 基类双件协议序／41 vt 名单与行归属／wf 覆写对逐句（激活早退仅 bubble·停用早退直接 ret 不对称·门族谓词 `[wf+0x2f8]≠0 ∨ [wf+0x300]≠−1`）／拆除体通知槽形四联。两槽号域并存注记（本件 slot34/35＝CControl vt 行 +0x88/+0x8c·hostface 槽34/35＝GLUEMGR 表项上冒体）。

## 实现范围

- 收编 `crates/war3/src/game_input/taker_prot.rs`（模型层六面，见上）。
- 收编声明于 `crates/war3/src/game_input.rs`（+6 行 mod 声明与头注）。
- 收编测试 `crates/war3/tests/battle_takerprot_e0335.rs`（摘要 sha 钉＋PIN 名单/SEQ 对拍＋纯核分支向量 10 测试）。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零新 REA job、零 unicorn/执行台。

## 未决项（沿留·不猜）

- wf 体 callee own-body（0x6f3c3370/0x6f3c36b0/0x6f368d60/0x6f36d1a0/0x6f3697c0/0x6f369810）＝R592 沿留⑤承原样。
- 0x6f0be2d0/0x6f0bf2f0 状态位助手、0x6f0566d0 观察者查询 own-body＝未逐句（只钉站锚与序）。
- 运行期接线（每帧驱动链 FUN_6f09be30/FUN_6f0996e0·family vt 实例解析·9d8c 写方值面）＝承原样不接线。
- slot33 带符号子链迭代与 [node+0xc] 的链内语义（TRef 包装节点布局域词）沿留。
- **前身窗待批卡**（runtime_command_587）＝调度侧待办，需用户处置。

## 验证口径与结果

多窗口令：定向套件＋同域回归＋cargo check -p war3 --lib；**全量未跑（多窗令）**。

实际输出（.local/takerprot2_r602/verify1.log）：
- `cargo check -p war3 --lib` EXIT 0。
- 新套件 `battle_takerprot_e0335`：**10 passed 0 failed**。
- 同域回归六套 **73 passed 0 failed**：battle_input_e0335 16·battle_input_e0335b 9·battle_input_e0335c 10·game_input_e0094_e0213 23·glue_evtchain_e0101 6·glue_hostface_e0094 9。
- rustfmt --check 三件（taker_prot.rs／battle_takerprot_e0335.rs／game_input.rs）**CLEAN**（前身码件即达标）。
- TMP/TEMP 指项目子目录（.local/takerprot2_r602/tmp）跑法（TEMP 根直写环境红规避）。

## 账目（落库同笔）

docs/tracks/tr-battle.md（前沿 R602 置顶插行＋可写刀⑨行已落码回写）＋docs/evidence/e0335.md（消费注记三·尾追加）＋docs/EVIDENCE.md（E-0335 行开发列瘦身「INPUT-W2/W3/W4 消费（注记二/四/五）」＝承载＝e0335.md L218/L230/L242 三节头在档机械核＋尾 token「TAKERPROT2 消费=9d8c 协议族模型层（注记三）」·CR 总数守恒）＋.zcode/plans/battle-parity-ledger.md（R602 节）＋码件三件＋本记录。

---

# 续棒节（R604·2026-12-20 同日续刀·姊妹窗 HOTKEYTRIG 占 R603 先落库＝让号取 R604）

## 目标（调度续棒令受理）

R602 节沿留移交现读消费续刀（写码身份）。沿留①核读裁定＝wf 体 callee own-body 六体中 0x6f36d1a0 着色链已消费在库（order_error.rs·e0213 R422 证据单源）；余五体 own-body 为取证 face（写码身份不开新取证，沿留承原样交调度取证窗分配）。本刀可写增量＝R594 ABILACT-EV2 已闭未消费面落码＝**slot33 arg0 全链模型补全**。

## 查库（先查后写）

- CD13/C9830 PIN（probe_battle_abilact2_ev.py）crates 零命中＝未消费实锤。
- slot31/32 覆写族＋字号源 FUN_6f09cea0 已消费在库（font/chain.rs 单源·e0334 消费注记）＝零重写。
- 0x6f36d1a0 着色表＋RGB 0x6f98dc24 已消费在库（game_input/order_error.rs）＝零重写。
- 单源 join：SLOT33_RECURSE_SITE（G2）/RELEASE_TAILJUMP/RELEASE_QUERY（G3）/SLOT33_GUARD_FIELD（G2）既有锚复用。

## 实现（taker_prot.rs 七/八/九节）

1. **+0x2c 状态重装体 FUN_6f09cd13 纯核**（CD13_SEQ 22 条转录）：旧值清门（≠0→0x6f04f1a0＋显式零写站）→arg0 装载门（≠0→0x6f04f200→[+0x2c]=eax·装载返回值显式承载）→尾段 [vt+0x84] 下行透传（站 0x6f09cd40）。
2. **释放链终端 0x6f0c9830 own-body 纯核**（C9830_SEQ 8 条）：固定信封 (0,−1,param)→call 0x6f0a3a10；邻锚 0x6f0ca010 getter（6B/2）＋0x6fbba11c 槽＋0x6f0a3a10（293B/97 extent 钉·own-body 沿留承原样）。
3. **slot33 调用方谱常量面**：raw 76＝真 66＋伪 10；CFrame 系恰 2 站双 join（谱[0]＝自递归站·谱[1]＝cd13 下行站）；余 64 真站跨类噪声域声明。

## 验证（全量未跑〔多窗口令〕，读数 .local/takerprot2_r602/verify2.log）

- PIN 机械对拍 6 组（CD13/C9830/CA010/A3A10_EXT/A3A10_N/CFRAME_SITES）零漂移。
- rustfmt 两件 CLEAN。
- 套件 battle_takerprot_e0335 扩展 **12/12**＋同域回归六套 **73/0**＋cargo check -p war3 --lib EXIT 0（实际读数＝.local/takerprot2_r602/verify3.log·verify2 首跑 G11 手算红一笔 295→293 修正后 verify3 全绿）。

## 账目（R604 同笔）

tr-battle 前沿 R604 置顶插行＋e0335.md 消费注记六＋EVIDENCE E-0335 行开发列尾 token「TAKERPROT2 续棒消费=arg0 链补全（注记六）」（格 62→93≤100·段全≤45）＋台账 R604 节＋码件两件＋本记录续棒节。

## 沿留（R604 起·按需域窗）

wf 体 callee 余五体 own-body（取证 face 归取证窗）／0x6f0be2d0/0x6f0bf2f0/0x6f0566d0 own-body（站锚已钉）／0x6f04f1a0/0x6f04f200/0x6f0a3a10 own-body（R594 沿留④承原样）／运行期接线他机承原样。

---

# R604 沿留核读对账节（2026-12-20 第三度续棒令·零行为收班笔·CARRY17 形不加台账节不占轮号）

## 对账

开工 fetch HEAD==origin/main==5bc992c53（本窗 R604 顶·零新落库）；台账末节现读 R604。避让窗现态核（ListSessions）：GATE790 续棒 sess_4902e1aa idle（E-0291 域零交集）／FRONTGATE3 sess_dcd9a3ea unknown（menu R533 零交集）／HOTKEYTRIG 续棒 sess_731c1433 在跑（R603 沿留面·e0335 增补列异列）。

## R604 沿留移交四项核读＝零写码可消费增量（裁定与缺口清单）

- **①wf 体 callee 余五体 own-body**（0x6f3c3370/0x6f3c36b0/0x6f368d60/0x6f3697c0/0x6f369810）＝grep 全库仅语义级/调用方级在档（e0262:242/344/e0300:2816/e0333:1489 等），无 extent/SEQ own-body 证据＝**取证 face，须取证窗**。
- **②0x6f0be2d0/0x6f0bf2f0 状态位助手**＝grep 全库仅本窗 R602/R604 自身注记命中，零在档＝**取证 face**；**0x6f0566d0 观察者查询**＝own-body 证据在档（e246ab-armseq PIN：[0x6f0566d0,0x6f0566ee) 30B/13 SEQ·sha 41fc389c…）但其调用面已由 E-0094 写码收口 dispatch.rs 消费承载（mask_override_sequence 调用形）·本域模型已以显式输入步承载（BaseNotifyStep::ObserverQuery）＝再转录其体级属跨域重复（CONVENTIONS §4 有意不合并面）＝不取。
- **③0x6f04f1a0**＝语义级在档（e0017:14「通用引用计数释放成员·6f04f1e0 取自句柄+4 递减归零 vtable[+4] 销毁·全库约 260 直调」）无 extent/SEQ＝**取证 face**；0x6f04f200＝零在档＝取证 face；0x6f0a3a10＝extent 已钉（293B/97）own-body 逐句沿留（R594① 域窗）＝**取证 face**。
- **④运行期接线**（每帧驱动链·family vt 实例解析·9d8c 写方值面）＝他机承原样，静态写码不可开。

**裁定＝本窗写码身份无可做面**（AGENTS.md「没有可写范围时交付缺口清单，不猜测填补」）＝零行为收班，缺口清单（取证 face）交调度重派取证窗：A 组＝wf 体 callee 五体 own-body（域窗按需·e0333/e0262 callee 语境既档 join 可循）；B 组＝0x6f0be2d0/0x6f0bf2f0 own-body（ctrlrt 域）；C 组＝0x6f04f1a0/0x6f04f200 own-body（0x6f04f 大域）＋0x6f0a3a10 own-body 全 SEQ（渲染域终端）。

## 验证读数回填（R604 续棒节）

见上节回填＝verify3 全绿（12/12＋73/0＋双 EXIT 0）。本节零行为零共享档触碰（本记录单文件收班笔）。
