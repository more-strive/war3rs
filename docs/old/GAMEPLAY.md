# 轨道⑪：玩法完备（GAMEPLAY）

日期：2026-11-07 立项。配套：[ROADMAP.md](ROADMAP.md)（做什么）、[PARALLEL.md](PARALLEL.md)（占用表）。

**立项背景**：S6 三支柱（UI/操作/地形）是「像不像原版」的半边；本轨收的是
**「按 DotA 规则打一局」的机制必需件**——它们不在 SOLO S6 任何波次清单里
（2026-11-07 用户定案立项：三支柱之外的引擎侧玩法硬缺口，列档即开工）。
判据：缺了它，懂原版的玩家会在对局中撞上「这游戏不对」的硬墙，而不是「观感差」。

---

## 一、现状基线（已就绪面，2026-11-07 探针核实）

数据与记账面比预期厚，缺口集中在**实体化/下行/交互**三段：

- **放置数据全在**：[w3formats doo.rs](../crates/w3formats/src/doo.rs) `Doodad`
  条目（id/variation/x/y/z/angle/scale/flags〔0 隐形可穿越 / 1 可见可穿越 /
  2 普通〕/life 0-255 经典格式/item_table 关联物品表/drops 掉落集）+
  `SpecialDoodad` 斜坡件；w3map `Map.doodads: Option<DoodadFile>` 已聚合。
  （DotA 6.83d 归档缺的是 war3mapUnits.doo——单位放置；**树的放置不缺**。）
- **底表已进级联**：objdata `("DoodadData", Doodads\Doodads.slk)` 与
  DoodadMetaData 已注册合并；w3b（可破坏物修改表）/w3d（装饰物）经
  `Map.destructibles/doodads` ObjectTable 可读——w3b 合并投影已落
  （`destructible_catalog_with_mods`，G1b；w3d 侧无破坏物消费面不合并）。
- **VM 物品域已有地面语义**（第三十二刀，item.rs）：物品句柄表
  （背包 = holder+slot 挂条目）、`CreateItem`/`SetItemPosition`/`GetItemX/Y`、
  卸下即落地；枚举留桩（`EnumItemsInRect`，EnumCtx 面）。
- **事件上下文槽已备**：`SpellCtx.target_destructable`（firing.rs）在；
  orderev `OrderCtx.destructible` 已解树（349 刀——widget 基型单位臂优先、
  树臂兜底，物品臂仍 null）。
- **旧疑点已闭**（2026-11-07 核实，勿再立项）：写侧地形
  （SetTerrainType/SetBlight 走 backend 真实现）、玩家槽位（GetPlayerId
  身份对）、gamecache 31 native、昼夜钟+夜战雾收窄、XP 升级/三围成长。
- **G1 探针定案（2026-11-07 随刀）**：① `w3cli coverage` 2000 tick 桩册
  全量 282 次、**零破坏物族**——树的交互密度在引擎侧（物品以树为目标的
  令族/世界实体），非脚本 native 调用 → **VM 大域刀缩面**（句柄表最小面
  随 G2 设计定，不做 30 native 投机域）；② **表族勘误**：
  `Doodads\Doodads.slk`（469 行 65 列）是**装饰物**表；树/可破坏物底表 =
  `Units\DestructableData.slk`（247 行 55 列——HP/targType/file/armor 列
  全在；bhps∈DestructableMetaData 的 M2 记档即此表）；③ **doo 剖面**：
  5198 条 / 70 型，树族恰 **4 型**（ATtc/ATtr/NTtc/NTtw——树墙
  ATtr×2061 + NTtw×1551 主林），flags 实测 {2:4463, 3:734, 6:1}（doo.rs
  注释的 0/1/2 三态模型不全）、life 实测 {100:3871, 255:1327}——位义
  归 G2 定案（本刀只锁分布防解析漂移）。

## 二、差距表（四件 + 一长尾）

| # | 缺口 | 现状（缺哪段） | 对局伤害 | 优先级 |
|---|---|---|---|---|
| G1 | **可破坏物（树）全链** | ✅ **全链已落**（本表 2026-11-07 立项期文本已过时——刀表 G0-G3 兑现）：302 数据面〔doo 种子+模板目录〕→ 304 世界实体化〔独立 id 空间/伤害半杀〕→ 308 下行+渲染 → 322 半杀 widget 全家（G1b 修饰表随刀）。余量见刀表各段 | —（已收口） | 已收口 |
| G2 | **地面物品世界化** | ✅ **全链已落**：312 下行数据面〔GroundItems/ClientView〕→ 314 渲染+右键拾取〔金色图标+走触拾取零新机制〕→ 328 丢弃落地服务侧〔DropItem 令族〕→ 331 拖拽客户端。余量：真图标 BLP（美术链）、可见性真机定案 | —（已收口） | 已收口 |
| G3 | **物品冷却引擎记账** | ✅ 已落（刀表 G5=313：CD 源=物品首技能画像；293 扫光消费）+ **整链验证锁 ✅（cooldowns_items，2026-11-09：用后起表〔acdn 4s→80 tick 经 with_abilities 生产管道〕/CD 中复用不重置〔order_cast 冷却闸=BKB 语义〕/到期归零可复用/CD 挂技能码随物品移格〔SwapItemSlots 后剩余迁移——同技能双件共享 CD 是该假设档已知语义，per-instance 细分归 ADR-0015 真机/REA〕）** | —（已收口） | 已收口 |
| G4 | **信使** | ◐ **引擎半边 ✅（319：UnitAddType/UnitRemoveType natives〔classify 域〕+购买→信使→转移链 e2e——courier.rs）**；余=客户端专 UI/快捷（app 面排期） | UI 缺口（引擎链已通） | ★ |
| — | 长尾：合成 + 逐技能对局级验证 | 合成走图脚本平行数组（InitTrig_Recipe_Definitions），引擎购买/入包链已备，理论可跑但无对局级断言 | 真人局暴露 | 持续（不单独立项，随 e2e 长档收） |

## 三、语义假设档与证据通道（ADR-0015 三岔口）

| 假设档 | 现倾向 | 定案通道 |
|---|---|---|
| 树生命周期：吃树/摧毁后是否重生 | DotA 印象档：**不重生** | 真机核对（录像/实拍）；REA 次之 |
| 先知发芽（Sprout）树的寿命 | 技能数据驱动（属技能语义面），非本轨 | 归技能族刀 |
| 树生命值真值 | doo `life` 0-255 经典档 + DoodadData hp 列 | G1 语料锚（DotA 树类破坏物实值） |
| 树的可见性/迷雾 | 静态地形件**全可见**、不进迷雾台账 | 真机；迷雾窗先例可参照 |
| 树碰撞与寻路 | flags + wpm 路径格（树占格，摧毁开路） | G2 刀内 wpm 对拍实证 |
| 地面物品拾取规则（距离/归属竞争） | 接触拾取、先到先得 | 真机核对；w3g 0x1C 动作可佐证 |
| 素材（树/掉落物模型图标） | MPQ 直解 | 树 MDX（DoodadData 模型列）；掉落物用物品图标 |

**证据三岔口纪律同 ADR-0015**：数值/公式→REA 定点逆向、最终像素→实拍、
素材本体→MPQ 直解；OCR/量图类先分流。

## 四、刀表（G 系列；认领仍走 PARALLEL 占用表）

- **G0 ✅（57183f4 落库，零号 docs）**：本文件立项 + ROADMAP 增量 + PARALLEL 轨道⑪ 登记。
- **G1 破坏物数据面 ✅（第三百零二刀，2026-11-07 落库——300 系分刀4/小地图
  告警双窗撞号、301 拆分刀，按提交序顺延）**：
  objdata 新 `destructibles.rs`——`DestructibleCatalog` +
  `GameData::destructible_catalog()`（`Units\DestructableData.slk` 直读
  九列投影：HP 基值/targType 树族判据/file 模型/armor/walkable/selectable/
  selcircsize/numVar/Name 原文）+ lib.rs re-export；语料锁三件
  （tests/destructibles.rs：底表锚 ATtr 全列实值 + doo 放置剖面分布锁 +
  树族全集锁「恰 4 型」）。**探针反转记档**（§一）：VM native 大域因零
  脚本调用密度缩面，句柄表最小面随 G2 设计定。**G1b ✅（2026-11-08 落库）**：
  w3b 修改表覆盖合并（`destructible_catalog_with_mods`——merge_table 通用管道
  报告应用：标准段覆盖原册、自定义段父本克隆派生，列映射切元数据 4CC 链兑现
  记档；语料锁 orig=2/custom=8 全实值）。**表族再勘误**：旧记「D00B×227/
  D000×18 自定义破坏物走 w3b」系误记——D0xx 266 条真身是 w3d 装饰物修改表
  自定义（父本全装饰族，非破坏物）；真 w3b 自定义段是 **B0xx 八型脚本面
  破坏物**（doo 零放置纯脚本创建：Treant 伪装树×2 + Sprout 发芽树 + 9999HP
  路障×2 + 魔像/笼/陷阱）。
- **G2 破坏物世界实体化 ✅（第三百零四刀，2026-11-08 落库——301 拆分刀
  解除阻塞后按序认领）**：w3sim 新 world/destructs.rs——`Destructible`
  表（kind/variation/x/y/z/hp/alive，doo 种子序=索引=世界 id 确定性）+
  `seed_destructibles`/`kill_destructible` 死亡迁移 + 哈希折叠死亡 id
  有序集（3871 静态条目不逐 tick 喂）+ **寻路占格对称格写**（种子堵格/
  末遮挡迁出开格）；桥 `with_doodads`（302 目录直读供数）+ serve 组装
  接线；w3jassvm 新 destructables 域最小句柄面（KillDestructable +
  GetWidgetLife 破坏物臂——单位半边 fall-through 不吞 units 域既有实现）。
  **DotA 真语料对拍实证**（tests 锁）：wpm 不承载树格（767/3676=20.9% 树格
  在 wpm 堵面属地形重合）；在册放置 life 恒 100（255 峰 1327 条全属装饰物
  族/自定义破坏物不入种——缺行 1327 = 装饰物 1061 + D0xx 266〔G1b 勘误：
  D0xx 全属 w3d 装饰物派生，非破坏物——「缺行」实无破坏物缺口〕）；
  树族恰 3676（ATtr2061+NTtw1551+ATtc/NTtc64）HP 全 50 全遮挡；真语料
  serve/tavern/solo/dota e2e 树种子入世界全绿。**余量**：CreateDestructable
  族/伤害半杀链/widget 全家归 G3+〔**CreateDestructable 数据+核心+下行腿
  全落**（313 合并册 + 317 核心腿 + 下行腿：proto `DestructableDelta.born`
  排尾增列〔条目线格式同静态册〕+ server born 台账逐连接差分〔单 delta
  killed+born 合流、reset_outbox 双清、重连整表含出生树〕+ view born 插表
  ——出生即可见可吃；serve 合并册切换已随 315 邻刀收编入库）〕；
  **伤害半杀链已落**（树伤害窗：sim `damage_destructible`（hp 递减→≤0
  路由 kill_destructible 单源——死亡集/遮挡迁出/死亡增量自动随流）+
  SimBackend 默认 false 桩 + 桥委派 + VM `UnitDamageTarget` widget 臂解
  破坏物（units 表优先、destructables 次之、双无 false 不变；树无受伤
  /阈值事件面引擎同构不 fire）——三层测 sim 递减/死闸/堵格联动 + VM
  e2e CreateDestructable→伤害→读回→致死→死树拒；量化口径 hp i32 round
  假设档）。**普攻杀树全链 ✅（342 sim 腿第一段 + 347 第二段收口——上行链
  全通）**：`World::order_attack_destructible` 世界入口 + combat 全链
  （TargetRef{Unit,Tree} 化域/raw 直截走 damage_destructible 单源）+
  `w3proto::Order::AttackTree`（tag 17，9B 可排队族）apply 分发单源复用 +
  wire/playback/testkit 换算臂全通 + ingest 穷举臂；测试：attack_tree.rs
  六锁 + attack_tree_order.rs 三锁（apply 全链/拒绝码归一 NoSuchUnit/
  排队弹栈）+ wire 往返 + playback/testkit 同格锁。**客户端点树 ✅（第三百
  四十八刀——操作面闭环：引擎能砍树但玩家点不到树）**：w3render
  `Scene.destructibles` 可点层（ClientView 存活位投影、id 序、**不参与光栅
  化**——3D 窗的树仍由 terrain3d 画，2D 出图像素基线零变化）+
  `destructible_at` 命中（半体积〔`DESTRUCT_PICK_SIZE` 64wu 假设档〕+slop、
  同点取最上层=与 `pick` 同一遮挡序）+ `input::command`/`command_for` 右键
  树臂（优先级**敌单位 > 地面物品 > 树 > 移动**；点中友军时仍是「走过去」）
  + `marker_point` 落点涟漪 + app 面 `MarkerKind::Attack`/YesAttack 应答音两
  臂；多选全体受令、Shift 队列同路（AttackTree 属 9B 可排队族）。
  **orderev 破坏物目标事件 ✅（第三百四十九刀）**：sim `OrderEvent` 带
  `destructible` 世界 id（`kind=AttackTree`、target 留空）→ 桥泵 kind 6 →
  VM `OrderCtx.destructible`（注入/CreateDestructable 单点建反向句柄表
  `destruct_handle_of`）→ `GetOrderTargetDestructable` 答句柄、`GetOrderTarget`
  （widget 基型）单位臂优先/树臂兜底、`GetOrderTargetUnit` 对树答 null；对侧
  脚本 `IssueTargetOrder(u,"attack",tree)` 落到 `order_attack_destructible`
  （与客户端点树同一条 `Order::AttackTree` apply 令，事件同源）。**余量**：
  A+点树（现按 A 键布防语义走 attack-move 落点，树不是途中索敌目标——假设
  档待真机核对）、破坏物选中环/血量显示（原版点树有选择反馈）、
  `selcircsize` 真值（下行未带，现按兵级体积）、杀树事件 order id 口径
  （现按 attack 851983 记假设档——引擎是否另发独立 id 未逆向）、区域伤害
  集树（apply_point 收集面按 destructables 圈查另刀）、widget 全家余量面；
  life 百分比口径（在册恒 100 实证）REA/真机复核待 G3 前端到端核。
- **G3 破坏物下行 + 渲染 + 交互 ◐（下行腿 ✅ 第三百零八刀 + 交互令族腿 ✅
  第三百一十一刀 + **渲染腿 ✅ 第三百一十刀**（2026-11-08——三腿全通））**：「静态地图件一次下行（语义档：树不走
  逐 tick 增量，变更走事件）」已通——proto tag15/16 静态册+死亡增量
  （`Destructables`/`DestructableDelta`，ClientView `destructibles`
  整表覆盖+死亡翻位——w3render/w3game 经 ClientView 免改获得数据面）+
  w3sim 读面（destructibles/destruct_dead 投影）+ w3server 会话供给
  （首见整表按当前存活位、kill 台账差分变更才发、重连 `reset_outbox`
  清台账整表重建、空世界抑制、观察位同收——session/tests/destructs
  四锁）+ proto 往返/位型/0-1 纪律/上限拒收锁。随刀拆分：RejectCode 迁
  server/reject.rs（proto server.rs 顶 800 上限）。**交互令族腿**（吃树
  v1，311 刀）：proto tag11 `UseItemOnDestructable`（可排队族第六支）+
  w3sim 旁路请求（树半边闸在世界 apply 侧——id 界内∧存活）+ wire 四处
  换算臂 + 桥 authority 槽位闸 + VM `engine_use_item_on_destructable`
  （主动闸→杀树 backend 单源→扣充能→回血——**渐回真值定案（渐回真值
  窗，语料通道免 REA）**：DotA 6.83d war3map.j XEO 逐函数锁——`SetUnitState(
  LIFE,+115/16)`×1s×16 tick=**115 血/16 秒渐回**〔旧「即时 175」假设档
  系治疗药膏〔10s/175〕混淆源，翻案〕；吃树=图内自定义能力 Aeat〔A2VG
  给队友〕，打断=仅死亡/变态〔IC1〕伤害不打断、重吃=计数器重置；
  A0PV/B07L 纯脚本计时器零引擎治疗面〕——实现=sim heal_over_time 状态
  〔320 sim tick×115/320 二进制精确〕+SimBackend 钩+VM 替换，死亡摘除
  （despawn+清理拍双径）——死亡增量自动随流）。
  **余量**：树 MDX 渲染腿（w3assets MDX 栈 impostor 复用——渲染腿窗
  在途）、CreateDestructable 下行腿（born 增列+server born 台账）、
  渐回真值定案（真机/REA）、真图脚本侧钩子面〔**0 充能移除已落**
  （充能耗尽窗：consume_charge_at 扣到 0 即 alive=false 离包——get/
  槽位/背包全过滤族如实消失；311「1→0 保留」假设档翻案；jassvm 单测
  + eattree 三口吃满全链 e2e 双锁；SetItemCharges(0) 脚本面不触发移
  除记假设档）；伤害半杀链已落——见 G1 行〕。
- **G4 地面物品**：世界物品表（VM 记账 → 视图提取或 sim 实体，两档在刀内
  定案）+ 下行族 + 拾取令（右键/走触）+ 渲染（图标落地）+ e2e（圣剑掉落
  →拾取→再掉落）。
- **G5 物品 CD ✅ 第三百一十三刀（2026-11-08）**：CD 源=物品首技能画像
  （假设档：引擎物品 CD 挂物品技能 UseItem 即启动——特例项真机/REA 归
  后续）+ cooldowns 下行扩物品格（tag14 items 字段，服务端 join 好的槽
  序表）+ HUD 物品格扫光（CooldownItemMask/Text 挂 6 格）。余量：Tango
  吃树路径 CD（311 直杀径无 CD 语义上无关）、槽双件同 4CC 共享、特例项
  REA/真机定案。
- **G6 信使 ◐（探针毕 2026-11-08，零代码零号 docs 探针——落刀面已清点；
  依赖 G4 ✅ 已满足）**：勘察（war3map.j 文本面 × 酒馆 ShopCatalog 语料锁
  交叉）：信使 4CC='h014'（商店货架卖的自定义单位——**非脚本 CreateUnit
  出生**；购买走 BuyItem→单位货架分流→engine_buy_unit 建于商店位，
  175/180 链已通）。脚本信使面（scripted serve 真图触发器全跑）：C1O
  0.5s 周期（距家 800 授/撤 'Avul' 泉无敌——TriggerRegisterTimerEvent
  VM sched/triggers 域在）；信使三技 A29M/A29N/A2XM（死亡时禁用）；
  -courier 命令 Courier_Add/Remove 翻 UNIT_TYPE_PEON；死亡播报 CIO/C2O
  （"Courier"+id）；禁插眼 PZI。投递=玩家施放信使技→脚本 UnitAddItem
  (187)/UnitRemoveItem(33)/UnitItemInSlot(207) 重度转移面——VM item 域
  natives 已备，真图跑通即验证。**落刀面清点**：① UnitAddType/
  UnitRemoveType natives 补（VM grep 零命中——唯一引擎缺口）② 购买→
  交付 e2e（h014 购买→授技→施法→入包断言）③ 客户端专 UI/快捷（原版
  信使键——假设档真机核对）④ 探针件 D:/tools/g6-probe（仓外，不入库）。
  **落档注（2026-11-09 文档清偿刀）**：①②已落见下方「第一刀 ✅」段
  〔319〕；余=③客户端专 UI/快捷（app 面排期）。上方清点文本系勘察期
  原文留档。
  **第一刀 ✅（第三百一十九刀，2026-11-08）**：① natives 已补（classify
  域——**只翻逗号表位八类**，专设五类 HERO/DEAD/STRUCTURE/FLYING/
  GROUND 谓词读出生/生命周期布尔、位域翻面会撒谎如实 false 记档）+
  ② 购买→信使建→PEON 翻面 + 投递转移链 e2e（bridge courier.rs 双测：
  h014 购买→engine_buy_unit 建于商店位→269 捕获→翻面往返；
  UnitAddItemById 携物→UnitRemoveItem 卸下→UnitAddItem 换主→槽 0
  到货信使空——真图投递脚本同径 natives）。**真图购买 e2e ✅（第三百
  二十二刀，2026-11-08，w3cli/tests/serve_map_courier.rs——运行时普查
  面）**：真图组装（进场链）→ 脚本 init 上架运行 → hero 对候选实体
  暴力 BuyItem 'h014'（诚实闸拒非上架者）→ 世界出现 h014 信使归买主
  ——**静态追踪发散记档**：war3map.j 的 FP0=UI 目录表、ZS=60 物品表
  均不含 h014，上架面运行时才见真（脚本动态 stocking 在我们 VM 真实
  运行的运行时证据）。**余量**：③ 专 UI/快捷、投递施法全链（C1O 授
  'Avul' 跑通已过、玩家施放信使技→转移的真图断言——依赖施法触发面）、
  复活链。
  **复活链勘察定案 ✅（数据腿落刀=2026-11-09，第三百二十七刀；
  sim 腿待认领）**：复活真身 = **AOre（Reincarnation 重生）引擎技能
  行为**，脚本零复活动作。证据链：① 信使本命技 `A29M` 在图内导入版
  AbilityData.slk（**listfile 被图作者删减**——mpq list 只见 14 件而
  块表 1298 项，`mpq extract` 按名哈希可取）行 `code='AOre'`、
  `DataA1=140`——与真图脚本 BRO 倒数基准 `BUO=140` 互证；升级档
  `A2XL` DataA1=180 ↔ BRO `RXI` 升级判定 180 互证。② 壳链两态：
  A29N/A2XM（code=Aspb spellbook）DataA1 内含其档重生技
  （A29N→[A29M] 基础 / A2XM→[A2XL] 升级）——信使升级换形态时
  UnitMakeAbilityPermanent 保壳常驻。③ 脚本侧全解（war3map.j）：
  CIO（TriggerRegisterDeathEvent）死亡播报+全队赏金 175/150+
  尸体挡路 BTO（SetTerrainPathable 临时开走位）；BRO（1s 周期，
  GetTriggerEvalCount 当秒表）纯 leaderboard 倒数 UI+BQO==2 时
  SetUnitPosition 挪尸至泉——**复活不在脚本，等引擎 AOre 到期重生**。
  件（数据腿）：objdata `abilities/reincarnation.rs`
  `reincarnation_delay(level)`（code==AOre 族门+DataA 槽读）+
  `tests/reincarn_corpus.rs` 五锚（140/180/壳链/族门 None/基表牛头
  7s 两态）+分布档（图局 AOre 族恰 5：A01Y/A1AZ/A29M/A2NG/A2XL）。
  **sim 腿 ✅（2026-11-09，第三百三十四刀）**：世界死亡快照账
  （清理拍一律入账、容量 64 挤最旧——裁决权在桥，「世界零技能知识」
  纪律）+ 重生台账（timers 拍递减归零复活——**EntityId 复用**〔「复活
  id 不变」既有纪律〕，实体按 id 序插回；满血满魔+战斗态/姿态/buff/
  变身复位，ability_cds 保留〔死亡不重置冷却，假设档〕）+ **挪尸钩**
  （set_script_position 死者回退臂改写快照坐标——DotA BRO 倒数剩 2s
  SetUnitPosition 挪尸至泉的引擎承接，复活落位=尸位语义）+ 桥裁决
  （step 泵序第三拍、sync_world_deaths **前**〔映射清理前册可查〕：
  handle_of_world→ability_book→AOre 表〔直挂表+壳透查表，with_abilities
  构建〕→start/drop 两态）。测试：w3sim world/tests/reincarn.rs 四锁
  （快照/复活 id 不变/挪尸/恰点计时）+ bridge reincarn/tests.rs（册直挂
  140s×20=2800 tick 台账+快进复活+负档即释）——99+2/160 全绿。
  **边界记档**：脚本 KillUnit/despawn 路径不入快照（脚本显式移除非
  战斗死亡——重生只挂战斗击杀，假设档）；多级重生技（A01Y 类）按级
  1 档精化记余量。
  **真图复活 e2e ✅（2026-11-09，第三百三十六刀，w3cli
  serve_map_courier.rs 增测）**：买信使（21 候选店）→世界一击致死→
  泵内裁决实况=**台账 None**→2800 拍后不出表（负档断言）——**基础
  信使 h014 定案=无重生语义（重买制）**。挂载链静态+运行时双穷尽：
  h014 abilList=[A04R]（code='Asph'，**基表无 Asph 行**——指向不存在
  基行的空壳占位技，图内 SLK 全列仅 Cool1=1/Dur0.01）；w3a 无 A04R
  段；脚本购买/COO/升级链（X2O/X4O/WMO 换肤族）均无
  UnitAddAbility(A29M)；BRO 的 140/180s leaderboard 倒数系纯 UI。
  **升级信使档（e01H abilList 含 A2XM 壳→A2XL=180s）数据面就绪**
  （335 壳透查表覆盖）。**壳透查消费链 e2e ✅（2026-11-09，第三百
  四十刀，bridge reincarn/tests.rs 增测）**：合成局 e01H 形态
  （catalog.abilities 直挂 A2XM 壳码=出生 abilList 入册不展开的既有
  语义）→死亡裁决走 reincarnation_books 透查表命中 A2XL=180s→
  3600 tick→复活（id 复用满血）——出生入册/壳透查/台账/复活四环
  端到端。**升级入口脚本勘察记档（随刀）**：NAO（全玩家
  SPELL_EFFECT 大分发）→X1O（A0OT 分支）→XIO（0.05s 单发）→WMO
  （原信使 UnitAddAbility 皮肤技 S30X 段+6 格物品暂存→WCO 归还）；
  WBO 分发的 W8O/WAO（A0OF/A0Q4 施法）=CreateUnit 换肤支；X4O=
  升级卷轴物品支（U8I 找卷轴→RemoveItem→X2O）——**玩家侧升级断言**
  （买升级→施放→册换）归后续刀。**S00x 皮肤技段定案（2026-11-09，
  第三百四十一刀）**：图内 S00x 段 36 技全为**纯壳族**——Acha
  （Channel 万能壳，引擎零行为）20/AUin（物品栏变体）6/AOae 10
  （语料锁钉死）——升级链（WMO 挂 S 段技）的**引擎语义=零行为**
  （纯面板/视觉），升级的实际数值效果=壳 DataA2/3 属性被动组
  （339 锚）+重生档换 180（340 壳链）。玩家侧升级入口技（A0OT
  持有者/升级按钮技）未定案——挂 REA 定点逆向/真机（ADR-0015
  三岔口）。
  **投递技勘察反转（2026-11-09，第三百三十九刀记档）**：G6 行原
  「投递=玩家施放信使技→脚本 UnitAddItem/RemoveItem 转移」假设档
  **推翻**——壳 DataA2/3 的 A0WT/WV/WS/WX 四技是**属性被动族**
  （AIat 攻击 +80/+100、AUav 护甲 +0.8/+1.0——升级信使面板数值件；
  基础/升级两档壳共享同组），真图脚本对四 id **零引用**；
  Aeth=基表本名近乎空行（alias+checkDep，Profile 缺席）。**投递技
  真身未定案**——疑引擎内建行为（原版 melee 信使 Transfer Items），
  挂 REA 定点逆向/真机（ADR-0015 三岔口）。件：objdata
  spellbook_extras 平行表（DataA2/3 合并序，spellbooks 主体
  483 计数锁/335 壳透查零破坏）+ 壳全列表与基族锚语料锁。

依赖序：G0 → G1 → (G2 → G3) ∥ (G4) → G5；G6 依赖 G4。G2 与轨道⑦ 错峰
（w3sim 核心面）；G3 与 ⑧ 错峰（w3render/MDX 面）；G4 与 ⑩ 错峰（app 交互面）。

## 五、DoD（本轨总纲）

一名懂原版的玩家在 6.83d 真图对局中：**吃树回血生效且树消失**、发芽技能
能造树、**死亡掉落物品可见可拾取**（圣剑/宝石）、**BKB/跳刀 CD 在物品格
有扫光**、信使可买可用可运装备——以上全部走原版操作路径（点树/右键拾取/
格扫光），零本项目自创交互。每子刀带窗口冒烟或行为断言；假设档记源。
