# 轨道⑩：单人可玩（SOLO）

日期：2026-11-06 立项。目标：**一个真人从窗口进场，在真图 DotA 6.83d 上
从选人到终局打完一局**——「打开地图玩一把」的最小闭环。

与真人链的关系：真人链第 4 条（无补丁/无 AI 的十人完整操作记录）的验收
纪律不变；本轨是它面向单玩家的**产品化收敛**，不是新的验收基线。真人链
证据（187/190/193/198）仍然以十真人 TCP 局为准。

## 立项时的差距清单（2026-11-06）

引擎侧「整局可玩」已实证（装载→JASS→模拟→TCP 整局 GameOver→录像重放
对拍）。剩余缺口集中在窗口里「人坐下来从头玩到尾」的半边：

1. **单人组局形态**：serve 默认裸组装，9 个座位无人驱动 → 永不终局。
2. **酒馆点击选人 UI**：选人链引擎侧全通（185/195），ShopCatalog/
   PlayerUnits（191）数据已下行，缺窗口货架 UI。
3. **物品商店目录**：本地数据不可得（162 探针定案：全族 Sellitems=0、
   图内无 units.doo、脚本零注册）——商店在客户端显示为空。购买引擎链
   （153 金扣/库存/入包）已备，缺**卖品表数据源**（社群数据或真机探针）。
4. **聊天下行广播**：✅ 已被他窗认领（第二百一十四刀候选，进行中）。
5. **体验长尾**：计分板下行、技能 tooltip、合成/信使（3.4 余量）、
   幻象/变身/魔免效果族。

## S 系列刀表

| # | 内容 | 文件面 | 依赖/互斥 | 状态 |
|---|---|---|---|---|
| S1 | **单人组局刀**：`serve --map --solo`——裸组装 + 服务端 bot 驱动器（9 个内置客户端按 tenhumans 策略走真人 TCP 径驱动），人类座位（第 10 座）留给真人 | `w3cli/src/solo.rs`（新）、`w3cli/src/{cli,main}.rs`、`w3cli/tests/serve_map_solo.rs`（新） | 与 214（w3proto/w3server/w3render chat）零重叠 | ✅ 已落（eb09b66 = 第二百一十五刀；冒烟绿 28.37s + 整局绿 winner=0@16389/sent=2795/249.53s，验收链闭环） |
| S2 | **酒馆点击选人 UI**：窗口货架（ShopCatalog units 面 + PlayerUnits buyer）→ BuyItem 落令 | `w3render/src/app/*`（新 shop 面）、`w3cli` 转发 | 与 ③ w3render app 面错峰（214 占 app/chat.rs）；S1 的 live 选人窗是其前提 | ✅ **双半边齐**（2026-11-06）：UX 半边（选人期相机锚+购后英雄自推，S2·UX 窗，见占用表）+ 英雄名半边（第二百一十八刀：183 刀 Name= 侧表→桥自留快照→`ShopEntry.name` 下行→row_text 名先 ASCII/空回退 4CC——6.83d 酒馆英雄全量带名零缺席，e2e 锁）；余量：~~货架行图标~~（✅ 已落，第二百二十一刀：uico → Profile `Art=` → 探针 units 回退 → 行 ImageNode + 布局行距与命中数学同源收口；DotA 酒馆英雄 185/185 全量带图标）、物品名（S3 数据源） |
| S3 | **物品商店目录数据源**：~~162 定案的本地缺口——社群数据源或真机探针~~ → **定案反转（第二百二十二刀，探针三层破案）**：本地可推导——① 图无 w3u/w3t，自定义内容全走**图内导入改版底表**（`Units\*.slk`——级联 overlay 本就读它）② 六物品店（n00V/n00W/n002/n00X/n009/n0HE）静态 `Sellunits` = h0XX **dummy 货架**（酒馆同款机制；162 只查了 Sellitems 面=0 而漏了 units 面有货）③ 真物品 I0XX 码 + 价格 + 图标在脚本 `InitTrig_Recipe_Definitions` 平行数组**字面量**（dummy 金价与 UnitBalance 互证） | `w3objdata`（数据锚已锁：`tests/shop_stock_corpus.rs`——六店货架/酒馆 roster/价格三锁）、`w3bridge` 货架接线 | 外部依赖解除。实施刀两发现：SLK **行继承**未应用（h03M 价承接 h03L=1800，我方目录得 0）、基表 NeutralUnitFunc 未入 sales（ngme `Sellitems=phea,…` 直读实证而侧表缺席） | ✅ **已落（全链四刀闭环）**：定案反转 222（本地可推导）→ SLK 行继承 228（dummy 价格）→ 映射+两面取名 234（h011→I00A 120 对）→ **端到端验收 237（e2e s3_item_shops：10 家物品店有名率 100%、Boots 450 语义锚命中、试买零硬拒+世界侧卖出实体落地）**——物品店货架客户端可见可读可买，S3 闭；**238 补强：Profile 段级补缺 + SLK 行级补缺键**——图内裁剪 NeutralUnitFunc 遮蔽 base 的根因收口（Func 段级补缺 + sale 枚举集 base_fill_keys，数据本体不动）；ngme 生效版货单入 sales（War3Patch 级联 11 件真值锁）；生效集重锚四处（目录 2531/位分布 837/英雄族 231/ngme 11 件） |

| S4 | **单人 UX 打磨**：英雄面板数值面、物品栏点击使用反馈、小地图点选 | `w3render/src/app/*`、`w3proto` 下行 | 与 ③ 错峰 | 🟨 **格点击半边已落**（第二百二十刀——行号勘误：原记 219 系抢号前旧稿，219 实归 R7 窗：HUD 技能/物品格左键=热键同径布防（arm_hud_key 键盘/鼠标同一路径）+ 双键吞不穿透世界——Bevy ComputedNode::contains_point 真布局命中；小地图点选已由 101 刀先行落地）；头像框真图已落（第二百二十五刀：rawcodes 旁路 × 221 单位图标面；正向档已闭环（第二百三十二刀：根因=demo 单发时序脆弱、修=幂等重发轨道、终验头像真图实拍——见 acceptance））；✅ **数值面已落（第二百三十刀）：三围下行 + HUD 行**——HeroPanel.stats (STR/AGI/INT 合成值，与派生链同源 hero::stats) 五 crate 链（jassvm 只读面→桥 HeroPanelRow 结构化→proto 编解码→serve 泵→HUD StatsText "S n A n I n" 暗金行）；HP/MP 已有 135。S4 三件自此**全部落地** |
| S5 | **验收重定义**：acceptance `human` 层的单人档口径（1 真人 + 9 bot 完整一局 + ledger 采录），与十真人档并存 | `scripts/acceptance.py`、docs | S1 落地后 | ✅ 已落（human 层两档解封：ten-full-match + solo-full-match 双 PASS；捎 tenhumans 阵营重钉 0 队——跨类一致，详见 acceptance.md 增量节） |

## S1 设计（v1 范围，2026-11-06 定案）

**架构选择：bots-as-clients（tenhumans 同构），不做装配期辅助链改造。**

- 裸组装（`scripted_match_raw`，不注入 `-ap`）——模式选择、选人全走
  真人聊天路径（173/176/185 链）。
- 服务端进程内起独立驱动线程（std 线程 + 自有 tokio current_thread
  runtime——156 intapi host 先例，对调用方上下文无要求）：连接 **9 个
  bot 客户端**（`bot0..bot8`，先于真人连入即占 0..8 座，w3net 先到先得
  语义），按 tenhumans 驱动策略发令——这些令走**同真人完全相同的
  TCP 受理闸**（所有权/迷雾/序列校验），不是 world 直写。
- **人类座位 = 第 10 座**：驱动器零介入——不代 `-random`、不发令
  （真人链纪律：辅助不冒充真人输入）。真人不 `-random` 则无英雄，
  与原版一致。
- bot 时序（tenhumans 实证窗）：连入 → 全员 `-ap` → tick ≥ 350
  （RI2 门）各 `-random` → 每 40 tick 一窗、座位对位
  `Order::AttackMove` 己英雄推敌方古树（死英雄如实跳过）。

**选型依据**（相对「装配期辅助链 minus 人类座位」）：

- 复用已实证策略（187 bridge 类 winner=0@14903〔221 勘误重锚，原锚 etoe 笔误期 15632〕；190 TCP 类稳定收敛），
  不碰 `w3bridge`/`w3sim`/`w3proto`/`w3server`（214 刀文件面零重叠，
  也不动 SimBackend 共享缝）；
- 真人从 tick 0 在场、选人窗真人参与——S2 酒馆 UI 的直接前提；
- 代价：bot 是推塔机不是对线机（无补刀/无技能/无撤退）——体验标注
  「能打完一局」，不标注「像真人局」。

**v1 假设档**（记源码）：座位先到先得（真人不连则第 10 座空置，局仍
可推进——DotA 选人窗超时后脚本照常出兵）；bot 复活英雄同 id 重驱
（hero_of_seat 活体扫描，不缓存）；驱动器对 `-ap` 全员冗余发送
（首发后 PF0 关窗，冗余无害）。

**座位竞速缓解**（第二百三十七刀，2026-11-06）：上档「先到先得」在
CLI 形态有竞速窗——驱动线程旧序「先等组装回执（~25s）再连 bots」，
监听却早已开启，真人此间连入会抢走 bot 座位（4308808 冒烟 E1 实证：
人类得座 0 → bots 错位落 1..9，驱动器按 seat 索引发令归属错位，
所有权闸正确拒错位令〔人类座位零冒充语义保持〕但 6/9 bot 失驱动）。
修复 = 驱动线程**先连后等**：`connect_bots` 的 100ms 重试兜住监听前
拒绝窗，bots 在 accept 开启瞬间落座 0..8，人类后连必得第 10 座；
竞速窗从 ~25s 收缩到 bots 重试周期（~100ms）。一体便捷面 `drive()`
随之拆除（防 footgun 复发），CLI 与测试统一走两段式。

## 验收（S1）

- e2e `w3cli/tests/serve_map_solo.rs`：
  - **冒烟（常驻）**：9 bot 驱动 + 1「人类」客户端（连入/-ap/-random/
    发令）→ 十英雄落座（bots 0..8 + 人类 9 座）→ 人类令零硬拒 →
    人类英雄无令静止（bot 英雄同窗位移）——「驱动器不冒充真人」的
    行为锁。
  - **整局（#[ignore]）**：同构跑到终局——winner + 台账 J×10/C/O 四族
    （190 契约同款）。
- 手动 UX 冒烟：`serve --map <图> --solo` + `watch` 窗口实拍（出画即可，
  视觉验收归 S2/S4）。
