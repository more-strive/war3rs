# 任务记录：UNIT-CREATE-W 对局线消费裁决窗（2026-12-09）

写码窗（纯消费，零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
台账轮次：对局台账 **R207**（任务书示号 R208＝预号；开工 HEAD=`50d1b728` 时末节 R205；提交前重读台账末节核定＝
R206〔HEROMISC-W2 先落保号取 R206、其示号 R207 已弃〕，R207 全库零认领 ⇒ 按「先落保号、后到让号」实取 R207；见「号位史」）。

## 目标

裁决并消费对局台账 R199（UANIM-W7，`docs/evidence/e0336.md` 消费注记五）沿留两条（台账实文 L3734）：

- ② `CreateBlightedGoldmine` 产品侧 `'ngol'`/`'ugol'` 双体（原路由「归 E-0253 域消费窗」）；
- ③ `CreateCorpse` 经包装后立即转尸体（归死亡/造尸域）。

裁决纪律：每件先出证据契约与验收输入/预期再写码；证据不闭合＝裁决不落、登记注记；零猜测回退。

## 开工核对

- `git fetch`（代理路由 TLS 断开；`git -c http.proxy= -c https.proxy= ls-remote` 直连探通）：
  远端 `refs/heads/main`＝`50d1b728551b3d221c023ee991effc2b62674f1d`＝本地 HEAD＝任务书开窗 HEAD；工作树干净。
- 目标二进制：`War3.exe` sha256 `487622df…5e0f2`、`Game.dll` sha256 `e04d1716…0c3a` 双匹配。
- 沿留②③在 HEAD 台账 L3734 原文在档、未消费（`e0253.md`/`e0278.md`/`e0336.md` 无后续消费注记；
  产品 `units.rs` L657-672 仍为单体 `'ngol'` 臂、注记「产品侧 'ngol'/'ugol' 双体与能力链归 E-0253 域（沿留）」）。
- 必读：AGENTS.md／PROJECT.md／EVIDENCE.md／TRACKS.md／CONVENTIONS.md／COLLABORATION.md／INDEX-battle.md 已读。

## 证据 ID 与依赖（全部在库，零重复取证）

| 件 | 证据 | 在库位置 |
|---|---|---|
| ② 体字节 | E-0278 面⑦（`read_bytes 0x6f1dd900 288B`，evidence_id `ev_43e3db40…`） | `evidence/raw/out-20261118143247-e0278c-melee25c-60lq.json` 首条；LF 归一 sha256 `b22993ff2a39db33832e8b25f0c7990045ecd7813b4d770ee6bc46b30a1a0eec`；本窗核对 raw 288B ≡ Game.dll 同址字节（基准二进制只读比对，零桥零 job） |
| ② Ghidra 结构 | E-0253 §3（job a） | `evidence/summaries/ev-p2-melee71-bodies.txt` 行 23–63 |
| ② 站点/槽/类型 | E-0336 增补（UANIM-EV6）面② F2-1/F2-2 | `evidence/summaries/e0336e-uanim-ev6-static.txt` 行 136/137/140；sha256 `50ff93f7…ce6e` |
| ② 隐藏槽 | E-0318 V5（`ShowUnit` 隐藏支＝`vt+0x84` 无实参，`[+0x20]` bit0） | `docs/evidence/e0318.md` 行 196/218 |
| ② 中立被动槽 | E-0258 未决②定谳 `0x0f` | `crates/war3/src/world_runtime/harvest/possessed_mine.rs::PLAYER_NEUTRAL_PASSIVE` |
| ② 玩家解析门 | E-0251（`FUN_6f1d03d0` null→0） | `docs/evidence/e0251.md` |
| ② 包装/句柄 | E-0336 EV5 面④＋EV6 面②③（`FUN_6f630f20` 尾站、`FUN_6f2651d0(obj,0)`） | `docs/evidence/e0336.md` 行 270–276、378–401 |
| ② JASS 用法 | E-0253 §1 闭包 `BlightGoldMineForPlayerBJ` | `evidence/summaries/ev-p2-melee71-closure.txt` 行 4150–4170；sha256 `ca8f97ff…2039` |
| ② 未闭 | E-0278 未决④（能力记录 fourCC）；`FUN_6f4b88a0`/`FUN_6f46f440(ecx=u2)`/`FUN_6f4c7090` 三体 | `docs/evidence/e0278.md` 行 138–144、161；库内无 read_bytes/伪码 |
| ③ handler 伪码 | E-0264 面⑤（job g；evidence_id `ev_4c68d334…`） | `evidence/raw/out-20261117091141-e0264-g-corpse-render-61a6.json` [1]；LF sha256 `732f3e29…8648e` |
| ③ 死亡分发体伪码 | E-0247 锚名体（deathsource i；evidence_id `ev_49cf5aa6…`） | `evidence/raw/out-20261116165637-ev-p2-deathsource-i-verdict-bhd2.json` [0]；LF sha256 `3b54127f…0e9e` |
| ③ 消息映射/四站 | E-0336 事实⑤＋增补（UANIM-EV3/EV4）面② | `docs/evidence/e0336.md` 行 35–42、189–195；`e0336c-unitanim-ev3-static.txt` 行 24 |
| ③ 度→弧 | E-0328 增补一 CORPSE-01..11 | `docs/evidence/e0328.md` |

## 查库定谳

### ② `CreateBlightedGoldmine`（`FUN_6f1dd900`，`(Hplayer;IRRR)Hunit`）

在库 288B 全体解码（站址＝指令地址）：

```
6f1dd908 call FUN_6f1d03d0(player)      ; 解析门：null ⇒ eax=0 ⇒ 6f1dd913 pop edi; ret（返 0，零单位）
6f1dd918 mov edx,[ebp+0x14](&face) ; lea ecx,[ebp-4](&rad) ; push 0x6fb5943c
6f1dd924 call FUN_6f0527e0            ; rad = soft_mul(face_deg, 0x3c8efa35)（E-0336 EV6 面③）
6f1dd92c mov edx,'ngol' ; push &rad ; push [ebp+0x10](&y) ; mov ecx,0xf ; push [ebp+0xc](&x)
6f1dd93d call FUN_6f630f20            ; u1 = 包装(槽 0xf, 'ngol', x, y, rad)   ← E8 站①
6f1dd942 mov esi,eax ; test esi,esi ; je 6f1dd970(返 0)
6f1dd94c call [eax+0x84]              ; u1->vt[0x84]()＝隐藏（E-0318 V5 同槽）
6f1dd952 movzx ecx,byte [edi+0x30] ; push &rad ; push [ebp+0x10] ; mov edx,'ugol' ; push [ebp+0xc]
6f1dd965 call FUN_6f630f20            ; u2 = 包装(调用者槽, 'ugol', x, y, rad) ← E8 站②
6f1dd96a mov edi,eax ; test edi,edi ; jne 6f1dd978 / 否则落 6f1dd970 返 0
6f1dd978 push 1;1;0;0 ; call FUN_6f4b88a0      ; 键
6f1dd988 call FUN_6f46f440            ; ecx=u2，rec = 查能力记录（键,0,0,1,1）
6f1dd98f test eax,eax ; je 6f1dd999 ; push esi(u1) ; mov ecx,eax(rec) ; call FUN_6f4c7090
6f1dd999 mov ecx,[0x6fbe4238] ; call FUN_6f1c3200 ; push 0 ; push edi(u2) ; call FUN_6f2651d0 → 返回句柄
6f1dd9b4 cc×12（体界 0xb4 B）；体内 E8 恰 9、E9 0
```

- **双体语义定谳**：每次调用**并存两体**（非按条件二选一）——`'ngol'`＝中立被动（槽 0xf）隐藏基座，
  `'ugol'`＝调用者槽闹鬼金矿；**返回 `'ugol'` 句柄**。任务书括注「活金矿/废金矿两 id」读法不成立。
- JASS 侧印证：`BlightGoldMineForPlayerBJ` 注释原文「Create a Haunted Gold Mine to replace the Gold Mine」→
  `set newMine = CreateBlightedGoldmine(whichPlayer, mineX, mineY, bj_UNIT_FACING)` → `SetResourceAmount(newMine, mineGold)`。
- 本体**零 blight 写站**（9 个 E8 目标无一属 blight 域）——「blight 面」与本 native 无关。
- 产品实况：`units.rs` L661-672 单体 `'ngol'`（调用者槽）并返回其句柄——类型与返回体两处偏差
  （E-0278 消费注记 R2「='ngol' 工厂落 UnitRecord」＝只知站①时的落码）。
- **勘误候选（旧证原文不改）**：E-0253 §3「`FUN_6f0527e0(&DAT_6fb5943c)` 装载缺省朝向（f32 `0x3c8efa35`
  ≈0.01746 rad≈1.0°）」——该常量是度→弧乘数（E-0336 EV6 面③／E-0328 增补一），实参取自 `[ebp+0x14]`（native 的 face），
  非「缺省朝向」。

### ③ `CreateCorpse`（`FUN_6f1ddab0`，`(Hplayer;IRRR)Hunit`）

在库 Ghidra 伪码（ev_4c68d334）：解析门→`FUN_6f0527e0`→`u = FUN_6f630f20(…)`（站 0x6f1ddaeb）→null 返 0→
`FUN_6f676f60(0,0)`→投 `0xd015a`→`[u+0x5c]&0x200` 则投 `0xd0159`、再 `!(…&0x1000)` 则投 `0xd0158`→
`FUN_6f6607d0()`→`FUN_6f1c3200`→`FUN_6f2651d0(u,0)`。
`FUN_6f676f60(0,0)`（ev_49cf5aa6）：英雄门（`byte [+0x33]`∈'A'..'Z' ∧ `!(+0x5c&0x40000000)`）→`FUN_6f6773b0`；
`FUN_6f655ee0`→`FUN_6f66b660`→（param_1=0 不投 0xd015a）→投 `0xd0164`→（不投 0xd0156）→投 `0xd0178`→投 `0xd0144`→
`FUN_6f675070(0)`→`FUN_6f6607d0()`。
同一 raw 的初始化体伪码：`[unit+0x5c]` 的 `0x1000`/`0x200` 初值取自 init 块 `[block+0x19c]` bit0/bit1
（bit1 置 ⇒ `|=0x200`；bit0 清 ⇒ `|=0x1000`）——该块的 SLK 源列未登记。
门极性读法以伪码为准：E-0264 面⑤链式读法（`0xd0159` 在 flesh 位门下、`0xd0158` 再套 `!0x1000`）成立；
E-0336 EV6「`[+0x5c]&0x200` 门下 0xd0159/0xd0158」为压缩表述（`0xd0158` 另有嵌套门）。

## 证据契约与验收输入/预期（写码前定稿）

### ② 契约 C-GM-1..8（闭合面，可落）

| # | 契约 | 锚 |
|---|---|---|
| C-GM-1 | 玩家解析失败 ⇒ 返 0、零单位零动画请求 | 0x6f1dd908/0x6f1dd90f–917；E-0251 |
| C-GM-2 | 先建基座：槽 `0xf`、`'ngol'`、实参 (x, y, rad)；`rad = soft_mul(face, 0x3c8efa35)` | 0x6f1dd918–0x6f1dd941；E-0336 EV6 面③ |
| C-GM-3 | 基座为 0 ⇒ 返 0（第二体不建） | 0x6f1dd942–946 |
| C-GM-4 | 基座经包装 ⇒ 出生→站立＋尾站 `(4,0,0)`；随后 `vt[0x84]()` 隐藏 | 0x6f1dd93d（包装尾站 0x6f630f51）/0x6f1dd94c；E-0318 V5 |
| C-GM-5 | 再建闹鬼矿：槽 `byte[player+0x30]`、`'ugol'`、同一 (x, y, rad) 三栈参；为 0 ⇒ 返 0 | 0x6f1dd952–0x6f1dd96e |
| C-GM-6 | 闹鬼矿经包装 ⇒ 同 C-GM-4 的动画请求集（无隐藏） | 0x6f1dd965 |
| C-GM-7 | 能力键链 `FUN_6f4b88a0(0,0,1,1)`→`FUN_6f46f440(ecx=u2,…)`≠0→`FUN_6f4c7090(rec,u1)` | 0x6f1dd978–998 ——**不落**：键 fourCC＝E-0278 未决④、三体未逐；产品只登记同次创建的两体配对，不建能力记录 |
| C-GM-8 | 返回 `FUN_6f2651d0(FUN_6f1c3200([0x6fbe4238]), u2, 0)`＝闹鬼矿句柄（基座无 JASS 句柄） | 0x6f1dd999–0x6f1dd9b3 |

**验收输入/预期**（新套件 `battle_blight_goldmine_e0253_e0278`；期望全出自在库 raw 字节与摘要行，不取自实现输出）：

- V1 raw 身份：`out-20261118143247-e0278c-melee25c-60lq.json` LF 归一 sha256＝`b22993ff…`；
  `read_bytes 0x6f1dd900` 288B；盘上 Game.dll（sha256 匹配时）同址 0xb4 B 与 raw 逐字节相同。
- V2 字节门（raw 偏移）：+0x2c `ba6c6f676e`；+0x35 `b90f000000`；+0x3d E8→`0x6f630f20`；+0x46 `74 28`；
  +0x4c `ff9084000000`；+0x52 `0fb64f30`；+0x5d `ba6c6f6775`；+0x65 E8→`0x6f630f20`；+0x8f `74 08`；
  +0x99 E8→`0x6f1c3200`；+0xa9 E8→`0x6f2651d0`；[0,+0xb4) E8 恰 9、E9 0、+0xb4 起 `cc`×12。
- V3 摘要钉：`e0336e-uanim-ev6-static.txt` sha256＝`50ff93f7…`，行「[PASS] F2-2 …」原文在档；
  `ev-p2-melee71-closure.txt` sha256＝`ca8f97ff…`，「Create a Haunted Gold Mine to replace the Gold Mine.」在档。
- V4 产品（null 玩家）：返 0；`world_unit_count()==0`；`birth_stand_pending` 空。
- V5 产品（玩家槽 3，x=-128.0，y=256.0，face=270.0）：返 h≠0；恰两条单位行；
  h 行 `unit_id=='ugol'`、`owner==3`、(x,y,face)=(−128.0,256.0,270.0)、未隐藏、`haunted_mine_base==Some(base)`；
  base 行 `unit_id=='ngol'`、`owner==15`、同 (x,y,face)、已隐藏；`base<h`（分配序＝引擎创建序）；
  `birth_stand_pending` 键集＝{base,h}；native `GetUnitTypeId(h)=='ugol'`；世界账本 ScriptUnit 实体 2 条。
- V6 单源对拍：raw 字节解出的 `'ngol'`/`'ugol'`/槽 `0xf` ≡ `world_runtime::ai::{FOURCC_GOLD_MINE,FOURCC_HAUNTED_GOLD_MINE}`
  与 `world_runtime::harvest::PLAYER_NEUTRAL_PASSIVE`。

**旧钉值随证翻面**：`melee_e0278::goldmine_factory_and_target_order` 原断「返回行 `unit_id=='ngol'`（mov edx,'ngol' 字节钉值）」
——该钉只对站①（基座）成立，返回体是站② `'ugol'`；按 raw 字节改为返回行 `'ugol'`＋基座行 `'ngol'`（槽 15）。

### ③ 契约 C-CP-1..4（顶层闭合）与叶子空洞（不落）

闭合：C-CP-1 包装站 0x6f1ddaeb＝同 `FUN_6f630f20`（尾站 `(4,0,0)`）；C-CP-2 度→弧 `0x6f1ddad5`；
C-CP-3 投递序（上节）；C-CP-4 句柄注册 `(u,0)`。
**不闭合（裁决不落的依据）**：K1 `0xd015a` 处理器 `FUN_6f67eac0` 无体；K2 `0xd0164` 处理器 `FUN_6f67edd0`
（伤害死亡全执行，含七步）在新建单位上的效果与其中动画请求面无登记；K3 `FUN_6f6607d0`/`FUN_6f675070(0)` 仅标签级；
K4 `[unit+0x5c]` bit `0x200`/`0x1000` 初值的 init 块 `[block+0x19c]` SLK 源列未登记（产品 `flags_5c` 缺省 0＝U-D1）；
K5 E-0264「`race byte(+0xcc)`」与 E-0247/伪码「`byte [+0x33]`」偏移相抵（勘误候选）。
⇒ 尸体终态动画（`0xd0159`→`(2,0,0)` 无 flesh／`0xd0158`→`(2,0,0)`）是否成立取决于 K4；若只接创建站而不建覆写，
产品尸体会停在站立态——比现状（零请求）更偏离，故本窗**零行为码**。

## 实现范围（仅 ② 落码；③ 零行为码）

1. **新子模块** `crates/war3/src/script_runtime/tick_exec/native/blight_goldmine.rs`（`units.rs` 已满 1000 行，
   按 PROJECT.md 新增代码落新子模块）：`TickExecCore::create_blighted_goldmine_6f1dd900` 逐站转录
   （玩家门→站① 基座→空则返 0→创建站→隐藏→站② 闹鬼矿→空则返 0→创建站→配对登记→返回闹鬼矿句柄）
   ＋9 站 E8 站表 `CALL_SITES_6F1DD900`＋站址/体界常量；类型与槽常量单源取
   `world_runtime::ai::{FOURCC_GOLD_MINE, FOURCC_HAUNTED_GOLD_MINE}` 与
   `world_runtime::harvest::PLAYER_NEUTRAL_PASSIVE`（套件以 raw 操作数字节对拍）。
2. `native.rs`：挂 `pub(crate) mod blight_goldmine;`（私有模块经 `pub use` 再导出会报 E0603，沿 `units` 取 `pub(crate)`）。
3. `native/units.rs`：`"CreateBlightedGoldmine"` 臂改委托（旧单体 `'ngol'` 臂退役），注释指向子模块。
4. `tick_exec.rs`：`pub use native::blight_goldmine::{…}` 再导出测试面常量（沿 `pub use native::units::{…}` 先例；
   按 rustfmt 路径序置于 `journal` 之后、`native::collections` 之前）。
5. `tick_exec/records.rs`：`UnitRecord.haunted_mine_base: Option<i32>`（仅闹鬼矿行有值＝基座单位键；
   `..UnitRecord::default()` 构造零波及，全库仅 `state.rs` 一处构造）。
6. 隐藏复用 `unit_attrs::appearance::show_unit(state, 基座, false)`（E-0318 V5 同槽单源）；创建站复用
   `mark_creation_station`（包装尾站单点）。
7. **测试**：新套件 `crates/war3/tests/battle_blight_goldmine_e0253_e0278.rs`（V1–V6）；`crates/war3/tests/melee_e0278.rs`
   `goldmine_factory_and_target_order` 旧钉值随证翻面（返回行 `'ngol'`→`'ugol'`＋基座行）＋头注同步。
8. **文档**：`docs/evidence/e0253.md` 认领块＋消费注记四；`docs/evidence/e0264.md` 认领块＋裁决注记；
   `docs/evidence/e0278.md`／`e0336.md` 指针节；`docs/EVIDENCE.md` 四行开发列 token；`docs/TRACKS.md` TR-BATTLE
   概览行链头段；对局台账本节；本任务记录。

**零触碰**：他窗在途件（菜单线 `font/markup.rs`、`font/misc_ui.rs`、`glue/{mod.rs,textarea.rs,textarea/}`、
`menuflow/{assemble.rs,lan.rs,runtime.rs,lan/chat_area.rs}`、`tests/menu_lan_e0325.rs`、`tests/menu_chat_hist_e0325.rs`、
`docs/EVIDENCE.md` 盘面、`docs/evidence/{e0300,e0325}.md`、`.zcode/plans/menu-*.md`、`worldrender-splat-height-ev2-*.md`）
与任务书点名面 `e0325/e0337/e0308/e0300/e0333.md` 一律不改；`docs/EVIDENCE.md` 只以 `PATH=BLOBFILE` 自提交时 HEAD 构造。

## 号位史

- 开窗 HEAD=`50d1b728`，台账末节 R205；任务书示号 R208（按 R206/R207 两窗先落预估）。
- 班中 `619841c3`（HEROMISC-W2）落 **R206**——其节文自记「任务书示号 R207＝预号；开工实读末节 R205、全库零
  R206/R207 字样，先落保号」。即同批任务书示号＝预号、实号＝落库时首个空号。
- 本窗提交前重读：末节 R206、R207 全库零认领（仅出现于 HEROMISC-W2 自己的示号）⇒ 实取 **R207**；
  blob 构造脚本运行时读 HEAD 台账末节＋1，提交前再跑一次，若末节已前移则自动让号顺延并重写引用。

## 未决项（登记，不猜）

- **U1**（E-0278 未决④细化）`FUN_6f4b88a0(0,0,1,1)` 键构造体／`FUN_6f46f440(ecx=闹鬼矿, 键,0,0,1,1)` 查体／
  `FUN_6f4c7090(ecx=记录, 基座)` 挂接体——库内零 read_bytes／伪码；闹鬼矿↔基座挂接成立与否、闹鬼矿侧资源量读写面
  （`SetResourceAmount(newMine, …)` 的落点）未证。归能力域取证窗。
- **U2** 隐藏基座无 JASS 句柄在产品侧的表现：枚举族对隐藏基座的可见性（E-0253 未决③枚举核 `FUN_6f211410/FUN_6f2110e0`）未消费。
- **U3**（③ 缺口清单，归死亡/造尸域取证窗）`FUN_6f1ddab0` 全体字节；`FUN_6f67eac0`（0xd015a）／`FUN_6f67edd0`（0xd0164）／
  `FUN_6f6607d0`／`FUN_6f675070` 四体（含 `vt[0x8c]`/`vt[0x90]` 请求面负观察）；init 块 `[block+0x19c]` 的 SLK 源列链
  （`[unit+0x5c]` bit `0x200`/`0x1000` 初值）；英雄门偏移裁定。
- **U4** `UnitRecord.face` 度域原值 vs 引擎弧度——`create_unit_world` 全域约定（E-0250 C1「产品=度域原值」），非本刀面。
- **勘误候选（原文不改，归归属窗）**：K-A E-0253 §3/§11「`FUN_6f0527e0(&DAT_6fb5943c)` 装载缺省朝向 0.01746 rad」——
  `0x3c8efa35` 是度→弧乘数、实参取自 `[ebp+0x14]`；K-B E-0278 消费注记（R2）「='ngol' 工厂落 UnitRecord」只对站①成立；
  K-C E-0264 面⑤「race byte(+0xcc)」vs E-0247 锚名体与伪码「`byte [+0x33]`」；K-D E-0336 EV6 面②「`[+0x5c]&0x200`
  门下 0xd0159/0xd0158」为压缩表述（`0xd0158` 另有嵌套门）。

## 验证结果（主目录共享 target 定向实跑；只写命令实际输出；全量未跑＝多窗口令 2026-12-05）

- `cargo test --workspace --test battle_blight_goldmine_e0253_e0278` → `test result: ok. 3 passed; 0 failed; 0 ignored` EXIT=0。
  首跑两红均为测试件自身缺陷（raw 为缩进排版 JSON 需去空白后切串；rel32 解码漏加站内偏移），修测试件后绿；
  Game.dll 同址字节门实跑、零 `SKIP_ENV`。
- `cargo test --workspace --test melee_e0278` → `ok. 10 passed; 0 failed`。
- 同域回归（一条命令 23 个 `--test`）：`attack_chain_e0257_e0247` 47／`battle_blight_core_e0278` 45／
  `battle_blight_goldmine_e0253_e0278` 3／`battle_misc_ui_flow_e0328` 35／`battle_misc_ui_flow_e0328_bridge` 14／
  `battle_prod_attack_gather_r75` 4／`battle_unit_anim_e0332` 19／`battle_unit_anim_e0336b` 16／`battle_unit_anim_e0336c` 8／
  `battle_unit_anim_e0336d` 8／`battle_unit_anim_events_e0336` 24／`battle_unit_anim_integrate_e0332` 12／
  `battle_unit_attrs_e0318` 7／`economy_harvest_e0256_e0258` 17／`game_hud_e0209` 8／`melee_closure_audit_e0269` 1／
  `melee_e0278` 10／`melee_world_units_e0253` 3／`native_coverage_audit_e0211` 15／`units_doo_e0241` 12／
  `world_entry_script_e0231` 8／`world_formation_melee_e0253` 4／`world_read_units_e0253` 5
  ＝ **23 套件 325 passed; 0 failed; 0 ignored** EXIT=0（日志 `.local/unit-create-w/test_domain.log`；仅 war3 一件 Compiling）。
- 变异自证（`.local/unit-create-w/mutation_check*.py`，源码逐字节复原）：A 撤基座隐藏 ⇒ `is_unit_hidden(base)` 断言红；
  B 撤配对 ⇒ 配对断言红；C 回退旧单体 ⇒ 新套件「返回体＝'ugol'」与 `melee_e0278`「mov edx,'ugol' 字节钉值」同时红。
- `cargo check -p war3 --lib` EXIT=0；`cargo check -p war3 --all-targets` EXIT=0（168 条告警行全在他窗在途件与既有面，本窗七件零告警）。
- `rustfmt --edition 2021 --check`：`tick_exec.rs`／`native.rs`／`native/units.rs`／`native/blight_goldmine.rs`／`records.rs`／
  新套件／`melee_e0278.rs` 七件零差异（CRLF 检出形件未直接跑 rustfmt 改写——rustfmt 对带 `mod` 声明的文件会递归处理子模块）。
- `evidence_index_format`：隔离树（`git -c core.autocrlf=false archive HEAD`＋叠加本窗 `EVIDENCE.md.blob`，独立 target）
  实跑 **5 passed; 0 failed** EXIT=0（冷构建 1m58s、96 Compiling；日志 `.local/unit-create-w/index_fmt.log`）。
- LNK1104 零次；fontraster 门内零触及。

## 收班

- 提交：`821af5c139083d6437bbb8d24730b4ad8d616471`（父＝`2d851152`），`window_stage.py commit` 临时 index 通道，
  files changed=15 回读核对一致（10 工作树件＋5 BLOBFILE 共享档件）；EVIDENCE blob CR 394/LF 394 双守恒、
  行数 395 两版一致；台账 R207 节就位（纯 LF、尾插 12 行）；TRACKS 恰 1 行（TR-BATTLE 概览行）。
- 推送：`git -c http.proxy= -c https.proxy= push origin main`（直连，代理路由 TLS 断开按记忆配方）＝
  `2d851152..821af5c1`，推后直连 `ls-remote` 核对远端＝`821af5c1`。
- 提交后核验抽检全 PASS：EVIDENCE 四行 token 在、E-0337 他窗行原样、TRACKS 菜单台账行原样、台账 R206 节保留。
  两处中间 FAIL 均为本窗核验脚本口径错（EVIDENCE 行数写成 395；台账标题全角括号被按 ASCII `(` 搜索），提交内容零问题。
- **盘面保持件（如实登记）**：`docs/evidence/e0278.md`／`e0336.md` 两件 BLOBFILE 的盘面经 SKIP-WORKTREE-SYNC
  判「已偏离基点」未回写——盘面＝CRLF 检出形旧版（不含本窗增量），HEAD blob＝LF＋增量。与台账 stale 盘面 M
  同类（既有裁决保持件）；后续窗口按纪律自 `git show HEAD:` 出发构造 blob 即不受影响。
- 清理：隔离树 `.local/unit-create-w/{tree,target}` 已删（可再生）；诊断脚本、日志、blob 构造输入留
  `.local/unit-create-w/`（2.3 MB）作记录。
