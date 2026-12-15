# PREFS-LOCKBIT-EV 锁位 0x40 业务级 UI 门与屏 5 装载体容器类属取证窗（menu 台账 R410 起·纯取证零码）

> 任务记录（AGENTS.md「所有开发窗口在任务记录中写：目标、证据 ID、资源/REA 依赖、未决项、实现范围、验证结果」）。
> 本窗＝ZCode 派工体系窗，prefs 线（TR-PREFS，挂 menu 台账），模型 GLM-5.4。纯取证零行为码，零 cargo 面。

## 目标

消费 tr-prefs.md 前沿行沿留与 menu 台账 R409 沿留里的两件（E-0287 域）：

- ① 锁位 0x40 的业务级 UI 门——找出置位与清位的交互入口（按钮/菜单处理体、事件键），逐句定到站位，与已登记三重机制（写面 `FUN_6f286260` 粘滞保留／下行 `FUN_6f282510` XOR 保位／CPlayerSlot race setter）对合；静态查不到的如实登记。
- ② 屏 5 装载体 `FUN_6f2bfcd0` 的另三容器对象类属（事实㉔只定了 `[pane+0x2e4]`＝CTeamSetup 容器实例）。

不取：CPlayerSlot 十帧 pagebind 绑定面；`FUN_6f280690` 11603B 逐支（E-0266 未决②）。

## 开工对账（2026-12-15）

- `git fetch` 通；HEAD＝origin/main＝`6c842224`（PREFS-SEMNAME-W R409＝调度基点，零更新）。
- 基准哈希：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`／Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（certutil 安全形态，双符一致）。
- 任务面查重：近 48 小时 `git log --grep` LOCKBIT／锁位／6f2bfcd0 仅命中 6c842224（R409 自身）与 fcd96bf9（SLOT-LOAD-EV，非本面）；e0287.md 末节＝消费注记五（R409）；tr-prefs 前沿行沿留四项原样＝**未被消费，转正式取证**。
- 盘面 `git status --porcelain`＝任务书所列 15 件他窗在途（13 M＋2 未跟踪），本窗的 e0287.md 与 tr-prefs.md 不在列＝零触碰他窗件。
- 台账末节开工现读 R409 → 顺延预取 R410；**落库前复核＝R410 已被 SLOT-DISPATCH-EV（d4d96d55）先落库 → 本窗让号取 R411**（见「班中盘面变化」）。

## 证据 ID 与查库先行（引用不重证）

- E-0109（9B 槽表布局 `+6` race／四施加包装 keybodies／GS vtable 名册 `e0109-netglue-family.txt`）。
- E-0211 增补W 消费注记＋`evidence/summaries/e0211w-cfgpath-callees.txt` 事实面 B、`e0211-natives.txt` L118–119：`SetPlayerRacePreference`＝0x6f1f62a0（`+0x25c=(old^new)&0x40^new`）、`SetPlayerRaceSelectable`＝0x6f1f62d0（真 `|=0x40`／假 `&=0xffffffbf`）、**bit6＝`RACE_PREF_USER_SELECTABLE` 64（common.j 常量）**。
- E-0327 ②：`IsPlayerRacePrefSet` 0x6f1e8190 恒屏蔽 bit6。
- E-0329 ⑤：`FUN_6f282960` CPlayerSlot 五控件使能矩阵，Race 行含 `race_selectable=((rec[6]>>6)&1)!=0`（产品 `glue/slot_perm.rs` 已按此名消费）。
- E-0277：CPlayerSlot slot3 case1 种族选择臂→`FUN_6f286b80`→S6 门→`FUN_6f286260`（在线写）／`FUN_6f286910`（本地写）双路（同批 SLOT-DISPATCH-EV 的面，本窗不进体，只引用）。
- E-0169 增补（R394）：名→工厂注册表形（.data 12B 记录 `{名串 VA, 工厂 VA, 0xffffffff}`）。
- E-0317／E-0331：屏 5 槽 55 四容器帧名归属（MapListBox／TeamSetup／MapInfoPane／AdvancedOptionsPane）。
- E-0287 增补 F 事实㉓–㉖、增补 G 事实㉟（+0x25c 写站名册）、消费注记五。
- 语料：`war3.mpq` 族链 `Scripts\common.j`（War3Patch.mpq 首命中）。

## 资源／REA 依赖

- 零 REA job（桥状态开工未探活即走零桥 capstone 通道：任务书明示「桥冷走零桥」，本窗全程零桥、不碰共享桥）。
- 零 War3.exe 启动／attach／运行期探针；零视觉判读；零 unicorn／执行台。
- 语料：`testdata/WarcraftIIIFrozenThrone/{Game.dll,war3.mpq,War3x.mpq,War3Patch.mpq,…}`、`testdata/DotA v6.83d.w3x`。

## 实现范围

- 纯取证：探针 `evidence/parsers/probe_prefs_lockbit_ev.py`＋摘要 `evidence/summaries/prefs-lockbit-ev.txt`。
- 证据详情档 `docs/evidence/e0287.md` 增补节；menu 台账本窗节；`docs/tracks/tr-prefs.md` 前沿行。
- 不写行为代码；EVIDENCE.md／TRACKS.md 索引 token 零触碰。

## 定谳摘要（证据细目见 e0287.md 增补 K 事实㊻–㊽）

- **事实㊻（极性勘正候选）**：bit6=0x40＝common.j `RACE_PREF_USER_SELECTABLE`（可自选），非「锁位」；native `SetPlayerRacePreference`（0x6f1f62a0·XOR 保位）／`SetPlayerRaceSelectable`（0x6f1f62d0·独占写）／`IsPlayerRacePrefSet`（0x6f1e8190·屏位）字节钉与 E-0211 增补W／E-0327 ② 全对合。
- **事实㊼（锁位写方）**：大厅不存在置/清 0x40 的按钮或菜单交互——写包装 `FUN_6f286260` 粘滞保位且值域门拒 0x40（E8 恰 3 站）；REBUILD 三形；玩家对象 +0x25c 玩家域写站 12＝活 8＋死码 4；CPlayerSlot +0x188 仅 ctor 缺省＋setter；UI 门读侧＝`FUN_6f282960` Race 臂（E-0329 ⑤）字节钉。位源＝REBUILD 缺省 0x60／slot15 流装载／局内 JASS config。
- **事实㊽（四容器类属）**：+0x2e0 `MapListBox`→CMapList／+0x2e4 `TeamSetup`→CTeamSetup／+0x2ec `MapInfoPane`→CMapInfoPane／+0x2f8 `AdvancedOptionsPane`→CAdvancedOptionsPane（名键→.data 注册表→工厂→ctor→vftable→RTTI→alloc 源路径标签三重定名）。
- **勘正候选三件（登记不翻原文）**：①e0287 事实㉖／E-0109 事实⑪「bit6=锁定」极性；②增补 G 事实㉟ 把已判死码的 `FUN_6f1f27d0` 列为活写方、并把 XOR 保位的 6f1f62a0 归入 or/and 对；③事实㉓「0x6f979f80 工厂全局」实为名键串 `PlayerSlot`。
- **消费入口（写码窗·零行为）**：`crates/war3/src/glue/netglue.rs:426` 字段表串「bit6=锁定（FUN_6f286260）」与「4 不死/8 灵」两处注记对齐。

## 未决项（沿留移交 R412 起）

1. slot15 `FUN_6f249400` 流装载的上游（w3i 玩家记录→流的逐字段映射＝+0x25c 的地图源头；带内无 `call [vt+0x3c]` 直调站）＝地图域按需。
2. `FUN_6f1cc390` 掩码门 `FUN_6f039860` 的适用槽集（世界启动强制 Human 支语义）＝对局线按需。
3. `FUN_6f27e430(0xfe,…)` 发送体与 `FUN_6f281d40(idx,race)` 映射体＝网络面按需。
4. w3i 玩家 race 字段 c（1..4）→RACE_PREF 位码的换算写方（三样本 bit6 置位数 0）。
5. tr-prefs 原沿留照录：CPlayerSlot 十帧 pagebind 绑定面未逐句／`FUN_6f280690` 11603B 逐支（E-0266 未决②）。
6. 三件勘正候选的落注（原文不翻，归消费窗按「登记不翻原文」先例处理）。

## 班中盘面变化

- 开工 HEAD 6c842224 → 落库基点 1e776f1c：班中他窗三提交落库（SLOT-DISPATCH-EV d4d96d55／TERRAIN308-EV 33eb2053／TARGETMODE-EV 1e776f1c）；**menu 台账 R410 被 SLOT-DISPATCH-EV 先落库＝本窗让号取 R411**（e0287 增补 K 节内号位、台账节号、沿留移交号、tr-prefs 前沿行号四处同步）。
- 盘面他窗在途件零触碰：M 十三件（audio/battle/worldrender 三台账、e0109/e0134/e0169/e0223/e0317/e0321/e0333、tr-audio/tr-battle/tr-storm）＋OCCUP-ORDER-EV 在途未跟踪件（任务记录／探针／摘要）。

## 验证结果

- 探针 `python -I evidence/parsers/probe_prefs_lockbit_ev.py --write`×2 → `PASS 80 FAIL 0`、sha256 `b35eb770ed0ba6110fd65c7572ec8cbd0c2f490d61d43796d6b63d746556026c`（两跑同值）；`--check` → `CHECK PASS`（rc=0）；摘要 `evidence/summaries/prefs-lockbit-ev.txt` 138 行。
- 自检红两轮 14＋2 笔全为自身钉值缺陷（见 e0287 增补 K 验证条），逐笔以真字节修正后绿；另有一笔预判翻正（初判增补 G「6f1f27d0」为地址笔误，读字节后确认为真 or/and 对）。
- 全量未跑（多窗口令 2026-12-05）；纯取证零 crates 触面，cargo 门不适用。
- 零 REA job（全程零桥 capstone，未探活共享桥）；零 War3.exe 启动／attach／运行期探针；零视觉判读；零 unicorn／执行台。
