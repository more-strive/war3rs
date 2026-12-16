# BATTLE-SETTER-EV（battle 台账 R437）任务记录（2026-12-17）

窗口身份：war3rs 仓库 `D:\code\GameCode\war3rs`·分支 main·battle 线纯取证窗（ZCode 派工体系窗·GLM-5.3-Flash）。任务书＝R434 后现读顺延·R432 节沿留⑤⑥为主·纯取证零码。

## 目标

- 消费 battle 台账 R435 沿留移交⑤「三 setter 与 FUN_6f377a50 下游（R429② 原样）」＋⑥「FUN_6f635190 参数面（R429③ 原样）」：做到体级／参数面转录＋caller 站复核即止。
- 取号：调度基点 HEAD=c62daeb4，任务书「R435 起」；开工现读台账末节＝R435（UIREAL2 已落库）→初取 R436；**班中 DOTA-SPECEFF3-W a1c285ed 先落库保号 R436 → 让号取 R437**。

## 开工对账

- fetch 后 HEAD 7da4c3d1（origin/main 同点；AUDIO-R68-EV 一笔先落，与本窗面零交集）。落笔前再 fetch＝a1c285ed（DOTA-TAVERN-W 6e9f5d57＋DOTA-SPECEFF3-W a1c285ed）。
- 前身窗 sess_75fdf061（BATTLE-UIREAL2-EV）ListSessions 现读 idle、updatedAt 停本地 12-17 04:50、R435 c62daeb4 在库＝已收班卸出，无复活撞车；盘面无其留盘未跟踪件。
- 盘面 `M docs/evidence/e0213.md`＝陈旧基（工作树缺 R429–R435 各节 75 行·BLOBFILE 未回写已知形·零本窗增量）→ 查库改用 `git grep HEAD` 树（工作树 grep 对 R429–R435 新增面全漏，首查即中）。
- 基准哈希核符：War3.exe `487622df…5e0f2`、Game.dll `e04d1716…0c3a`（testdata\WarcraftIIIFrozenThrone\）；本机零 War3.exe 进程。
- REA 桥自核：驱动未运行（冷）、队列 35 → 零桥 capstone 通道（python 3.12 自带 capstone 5.0.7），零 REA job。

## 证据 ID 与查库命中（零重证）

- E-0213（docs/evidence/e0213.md）：R429⑥-b 三 setter 观察钉与 UI 域带负结论；R435②③ 分派体门表／实参名 join／四查询类 caller 谱／FUN_6f356ac0 头部钉；R430–R433 查询类族体级与 ret 形；R407 定谳② FUN_6f635190 全形。
- E-0264（docs/evidence/e0264.md 增补八 D）：FUN_6f635190 全形与 slot28 隐藏支极性；`evidence/summaries/occup-order-ev-cargo.txt` gate1 47-caller 计数。
- 源码模块头注 join：`crates/war3/src/game_input/handler_stack.rs:28-50`（输入处理器切换体 FUN_6f356ac0 与 [CGameUI+0x1b4] handler 域、初始 handler＝[game+0x214]=CSelectMode）；`crates/war3/src/glue/gameui.rs:18-23`；`crates/war3/src/game_input/layout_anchors.rs:253`（[0x6fa4a5d8]＝0xd0142 哨兵）；`crates/war3/src/world_runtime/spell/order_table.rs`（348 条静态订单表机械解析）。
- `evidence/summaries/e0250h-walk-asm.txt`／`e0256-rtti.txt`／`docs/evidence/e0336.md:172`：CUnit vt +0xb4/+0xf4 槽值。
- 本刀增量全落 E-0213 增补（BATTLE-SETTER-EV R437 节）；零新 E-ID。

## 资源／REA 依赖

- Game.dll 真字节直读（零桥 capstone）；无 REA raw 新增；零运行期。
- 探针：`evidence/parsers/probe_battle_setter_ev.py`；摘要：`evidence/summaries/battle-setter-ev-r437.txt`。
- 工作件（不入仓）：`.local/battle-setter-ev/`（recon.py 侦察／ecxprov2.py 回溯／vtinfo.py RTTI／probe_template.py 模板／gen_probe.py 生成器）。

## 定谳摘要

1. 三 setter＝FUN_6f3b3a60（d=0x18）／FUN_6f3b3ac0（d=0x20）／FUN_6f3b3a90（d=0x28），同构 46B/18 条·ret 4：`[this+d]=源?[源+0xc]:−1；[this+d+4]=源?[源+0x10]:−1`（每体双槽）；E8 caller 各恰 1 站全在 FUN_6f377a50。
2. this＝`[CGameUI+0x210]`＝**CTargetMode 实例**：CGameUI 构造体 FUN_6f349fa0（CGameUI.cpp 行 0x205／尺寸 0x38）→构造器 FUN_6f34b7d0→vt 0x6f98be80 .?AVCTargetMode@@；构造初值 +0xc=0、+0x10=哨兵 0xd0142、+0x14=0、+0x18..+0x2c 六 dword −1、+0x30=0。同带 +0x214＝CSelectMode、+0x218＝CDragSelectMode、+0x21c＝CDragScrollMode、+0x224＝CSignalMode。
3. FUN_6f377a50（kind∈{2,4,6,0x100} 臂·311B/110 条·ret 0x14）＝查按钮→selector→四查询类→错误路径（第三栈参恒 push 0）或成功路径（{目标对象·订单 id·旗字}＋三对引用写入 CTargetMode 实例→FUN_6f356ac0(CGameUI,CTargetMode,1)）。
4. 下游：分发核 FUN_6f3a62a0 以 this=CTargetMode 实例读回记录（FindButton 实参／bit25／kind）；FUN_6f356ac0＝输入处理器切换体（298B/101 条·E8 恰 28 站）。
5. FUN_6f635190 参数面：单隐式参 ecx=this；E8 恰 47 站·E9/imm32 零；逐站 ecx 两级回溯表（站前 call 间隔全零）；this＝CUnit（vt 槽 45/61 体首站入口 this 直调）。

## 未决项（沿留移交 R438 起）

- R435 沿留①②③④⑤(键名)⑥(接转)⑦(路由器其余臂体级＋运行期他机件)原样接转。
- 本刀新面：(a) CTargetMode 记录业务面（`[x+0xc]/[x+0x10]` 对与 arg5 的业务名、+0x30/+0x34 余域读方、三对读方全谱）；(b) FUN_6f356ac0 子站语义；(c) FUN_6f635190 47 站宿主对象逐站业务名＋word[unit+0x2e] bit15 与 [CGameState+0x34]+0x24 bit0 业务名（运行期他机）；(d) 错误路径第三栈参 push 0 与三臂 [owner+0x260] 的差异语义。
- 勘正候选三件（登记不翻原文·归各域窗裁定）：R429⑥「[ebp+0xc]=arg2=光标信息对象」（入口为类型码·经 FUN_6f1d5720 槽复用＝arg1 记录对象）；R435④「[CGameUI+0x210] 帧／[+0x214] 帧」（实为 CTargetMode／CSelectMode 实例）；R429⑥「三 setter 单槽」（每体双槽）。

## 实现范围

- 纯取证零码：零 crates 触碰、零产品/测试改动；零 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台。
- 账目文件：`docs/evidence/e0213.md`（增补节）、`.zcode/plans/battle-parity-ledger.md`（R437 节）、`docs/tracks/tr-battle.md`（前沿行置顶）、探针与摘要两新件、本任务记录。EVIDENCE.md／TRACKS.md 零触碰。

## 验证结果

- 探针直跑：`总计：802 PASS / 0 FAIL`（退出码 0）。
- `--write` 双跑：`sha256 e7fe0ea1f0647c8067792f9bd4a85bb177501df6cd16c3bf45632b21f8ac6735` ×2；`--check`：`摘要同哈希 = True`（同值）。
- 自检红记录：首跑 21 FAIL＋二跑 1 FAIL 全在本窗手写钉值段（RTTI 名串自截 8 字符／FUN_6f34fc10 多 ret 体与 FUN_6f398520 尾跳薄壳的尾形／源码锚 token 漏下划线分组／无序言体的 SEH 判形／带前邻体尾字节切错），逐笔修正；生成器机械产出的 tile 段首跑即绿。另两处读法自查改判：宿主回扫的孤立 0xCC 伪边界（改最近填充边界法）、「槽 94 getter 调 FUN_6f635190」误读（实为后继无序言体 0x6f6347f0）。
- **全量未跑（多窗口令）**：纯取证零码刀没有 cargo 面。

---

# 续棒（同窗第二刀）：BATTLE-CLOSURE-EV（battle 台账 R438）

调度续棒令（原任务落库后接续 R437 沿留现读顺延第一未闭件）。

## 目标

- 消费 battle 台账 R437 沿留移交①「七闭包体级（FUN_6f680540/6f680830 入列·逐员核·按需）」；开工现读台账末节＝R437 → 取号 R438。

## 开工对账

- fetch 后 HEAD a167ed52（origin/main 同点；RENDER-MTX12-EV／DOTA-TAVERN-W 第二刀／DOTA-SPECEFF3-W 核转先落，与本窗面零交集）；落笔前再 fetch＝c7894663（DOTA-SPECEFF3-W 续棒第四批文档一笔，零交集）。
- ListSessions：battle 线无活跃同面窗（sess_75fdf061／sess_997d3eb9 idle，sess_f53efeb0 unknown）。避让面零触碰：DotA 写码面、audio e0281、render e0302、Codex 在途 e0333／e0059／tick_exec。

## 查库对账（先查库后取证）

- 七「闭包」并非零档：五体在 E-0310 Q4 清账摘要 `evidence/summaries/e0310-e0309-e0308-e0247-closure.txt` §2 指针表＋体节已具名并全文汇编（`Unit_CanIssueImm@0x6f680540`／`CanIssuePt@620`／`CanIssueWidgetPt@6d0`／`CanIssueWidgetTgt@780`／`CanIssueTgt@830`），`docs/evidence/e0310.md:26-28·124-126·287-295` 语义在档，源码已落码（`spell/issue_core.rs:116-125`、`spell/orders.rs:9-15`、`unit_orders.rs:142-175`、`game_input/order_error.rs`）。
- R431–R437 各窗按「闭包」照录而未跨档 grep 函数号＝查库欠账形态 → 本刀正名登记（不翻原文）。
- 真缺口：未具名两体 `FUN_6f680900`／`FUN_6f6809d0`（全库零体级、源码零引用）＋族表。

## 定谳摘要

1. 七体＝CUnit 侧 CanIssue 包装族，逐员调 CAbility 虚槽 147..153 七连槽（vt+0x24c..0x264），尾常量 3；全无 SEH。族共性＝0xdd 初值 → 能力引用对链逐员（vt+0xa0() 返值与第三栈参比对 → 逐员虚调取最小错误码／零过三重门 0xdd／0xb9 → 全过即返 0）→ 链尽返最小错误码。
2. `FUN_6f680900`（206B/70 条·ret 0x10·槽 148）＝`Unit_CanIssueTgt` 换槽变体（互异 4 字节）；`FUN_6f6809d0`（173B/66 条·ret 0x14·槽 147）＝`Unit_CanIssuePt` 换槽变体（互异 5 字节）。
3. caller 谱复钉（与 R431②／R433② 同值·E9/imm32 零）：7／17／6／5／14／4／2；`FUN_6f680900` 单元域两站 0x6f69df2e∈FUN_6f69deb0、0x6f69e0de∈FUN_6f69e060（e0261:192 键 0x15／0x14 内层体），实参 `push &[rec+0xc]`、`push [rec+0x40]`、`push byte[evt+0x15]`、`push [evt+0x1c]`、ecx=unit。

## 未决项（沿留移交 R439 起）

- R437 沿留②–⑧原样接转。
- 本刀新面：(a) 能力虚槽 147..153 七槽的 CAbility 侧实现体族与业务名；(b) 未名两体的在档正名与「记录内 +0xc 地址」目标形（E-0261／E-0310 域窗裁定）；(c) `[0x6fbec278]` 旗的读方（运行期域）。

## 实现范围

- 纯取证零码：零 crates 触碰；零 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台。
- 账目文件：`docs/evidence/e0213.md`（增补节）、`.zcode/plans/battle-parity-ledger.md`（R438 节）、`docs/tracks/tr-battle.md`（前沿行置顶）、`evidence/parsers/probe_battle_closure_ev.py`、`evidence/summaries/battle-closure-ev-r438.txt`、本任务记录追记。EVIDENCE.md／TRACKS.md 零触碰。

## 验证结果

- 探针直跑：`总计：270 PASS / 0 FAIL`（退出码 0）。
- `--write` 双跑：`sha256 f9b4e9b0049f25746c0818dc36efbc869fdd23a52716393ecc39131e4871f283` ×2；`--check`：`摘要同哈希 = True`。
- 自检红零（探针本体首跑即绿；生成器两处拼装笔误在产出前修正）。
- **全量未跑（多窗口令）**：纯取证零码刀没有 cargo 面。

---

# 续棒 2（同窗第三刀·续棒上限）：BATTLE-AGG040-EV（battle 台账 R439）

调度续棒令（R438 落库后接续 R438 沿留现读顺延第一未闭件；本棒为续棒上限，落库即收班）。

## 目标

- 消费 battle 台账 R438 沿留移交②「FUN_6f276040 体级」（R437 沿留②原样）＋顺并④「薄壳 FUN_6f37ced0 体级」；开工现读台账末节＝R438 → 取号 R439。

## 开工对账

- fetch 后 HEAD 16f8adc9（origin/main 同点；RENDER-MTX12b-EV、DOTA-TAVERN-W 第三刀先落，与本窗面零交集）；落笔前再 fetch＝42daf445（AUDIO-R69-EV 两笔，零交集）。
- ListSessions：DOTA-BUY-W、DOTA-SPECEFF4-W 在跑（DotA 写码面零触碰）；battle 取证线无同面窗。audio e0281／render e0302／Codex 在途域零触碰。

## 查库对账

- 两体在档仅观察级钉：R433②④（`FUN_6f276040` 头／SEH／初值／闭包站；`FUN_6f37ced0` 36B 与站 0x6f37cee2）、R435③（`FUN_6f276040` E8 恰 4 站）→ 体级为真缺口。
- 族底座在档：R430④／R431①②／R432／R433（聚合族体级、闭包谱、SEH 带）、R438①②（七闭包＝Unit_CanIssue 族·能力虚槽 147..153）、e0250 增补二十二（定位族薄壳读法）。

## 定谳摘要

1. `FUN_6f276040` [0x6f276040,0x6f2760cf) 143B/51 条·SEH 0x6f8cd548·ret 0xc：`[this+0x1f4]` 直读形聚合体，闭包 `Unit_CanIssueImm@0x6f680540`（能力虚槽 153，站 0x6f276094，三 push）；E8 caller 恰 4 站。
2. `FUN_6f37ced0` [0x6f37ced0,0x6f37cef4) 36B/13 条·ret 0x10：`cmp [ebp+0x14],0`（selector＝末栈参）→ 零支 `FUN_6f276040`／非零支 `FUN_6f276490`；E8／E9／imm32 三通道全零＝静态零引用体。
3. 族谱机械表：聚合体 14 体＝七闭包×{直读形, guard 形}（153:{040,490}／151:{0d0,530}／149:{170,5e0}／150:{210,690}／152:{2b0,740}／148:{350,7e0}／147:{3f0,880}；SEH 作用域址带 14 帧）；选择薄壳 7 体＝六孪生＋`FUN_6f3bef10` 混对 {350→槽 148, 880→槽 147}。

## 读法更正与勘正候选

- 宿主入口回扫：本窗 R437/R438 所记「最近填充边界法」在大函数内不可靠（call rel32 编码内 0xCC 字节伪边界；相邻函数无 CC 填充）。本刀生成器初稿对三站给出伪宿主，经与在档宿主对合拦下；改「最近 16 字节对齐 `55 8b ec` 序言回扫＋线性流对齐＋在档码域上界包含」。R438 探针 S6 六站的回扫值与在档一致，无需改判。
- 勘正候选（登记未翻）：R431① `FUN_6f276350` 体界 144B→146B（[0x6f276350,0x6f2763e2)）、`FUN_6f2763f0` 147B→149B（[0x6f2763f0,0x6f276485)）。

## 未决项（沿留移交 R440 起）

- R437 沿留③⑤⑥⑦⑧与 R438 新面三项原样接转。
- 本刀新面：(a) 选择薄壳七体的 caller 语境与 selector 源；(b) `FUN_6f37ced0` 与 `FUN_6f376e40` 两静态零引用体的运行期间接面（他机）；(c) R431 体界勘正候选裁定。

## 实现范围

- 纯取证零码：零 crates 触碰；零 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台。
- 账目文件：`docs/evidence/e0213.md`（增补节）、`.zcode/plans/battle-parity-ledger.md`（R439 节）、`docs/tracks/tr-battle.md`（前沿行置顶）、`evidence/parsers/probe_battle_agg040_ev.py`、`evidence/summaries/battle-agg040-ev-r439.txt`、本任务记录追记。EVIDENCE.md／TRACKS.md 零触碰。

## 验证结果

- 探针直跑：`总计：142 PASS / 0 FAIL`（退出码 0）。
- `--write` 双跑：`sha256 a770f0a4aff99086760a7996669aea2d61599746750360afc46b4d3609a37190` ×2；`--check`：`摘要同哈希 = True`。
- 自检红一轮 1 笔（「薄壳 je 落点＝零支 call 站」对 `FUN_6f3bef10` 不成立，属自身假设缺陷，改为「落于零支内」）；宿主回扫方法错一处，在生成期与在档对合时拦下，未入探针。
- **全量未跑（多窗口令）**：纯取证零码刀没有 cargo 面。
