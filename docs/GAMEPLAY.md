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
  `Map.destructibles/doodads` ObjectTable 可读。
- **VM 物品域已有地面语义**（第三十二刀，item.rs）：物品句柄表
  （背包 = holder+slot 挂条目）、`CreateItem`/`SetItemPosition`/`GetItemX/Y`、
  卸下即落地；枚举留桩（`EnumItemsInRect`，EnumCtx 面）。
- **事件上下文槽已备**：`SpellCtx.target_destructable`（firing.rs）在；
  orderev `GetOrderTarget` widget 基型 v1 只解单位（orderev.rs 记余量）。
- **旧疑点已闭**（2026-11-07 核实，勿再立项）：写侧地形
  （SetTerrainType/SetBlight 走 backend 真实现）、玩家槽位（GetPlayerId
  身份对）、gamecache 31 native、昼夜钟+夜战雾收窄、XP 升级/三围成长。

## 二、差距表（四件 + 一长尾）

| # | 缺口 | 现状（缺哪段） | 对局伤害 | 优先级 |
|---|---|---|---|---|
| G1 | **可破坏物（树）全链** | 数据在、零实体化：VM 无 destructable 域、world 无实体、无下行渲染、widget 目标臂只解单位 | 吃树（Tango）不可用、先知发芽/伐木机链树失效——对线刚需 | ★★★ |
| G2 | **地面物品世界化** | VM 记账在；缺世界可见性/下行/拾取令/渲染 | 死亡掉落（圣剑/真视宝石）不可见不可拾——机制级 | ★★★ |
| G3 | **物品冷却引擎记账** | `UseItem` 无 CD 状态（proto supply.rs 记档）；cooldowns 下行不含物品格 | BKB/跳刀 CD 语义缺失、物品格无扫光 | ★★ |
| G4 | **信使** | 未始。单位族脚本可出（CreateUnit 即信使），缺客户端控制/物品转移/复活链 | 运装备流程断——第二局才痛 | ★ |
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

- **G0（本刀，零号 docs）**：本文件立项 + ROADMAP 增量 + PARALLEL 轨道⑪ 登记。
- **G1 破坏物数据面 + VM 域**（可与现役窗并行）：
  objdata 破坏物目录访问器（hp/名/模型列，DotA 树语料锚——先跑既有
  桩册/覆盖率报告定 destructable 族真图调用密度，按密度切 native 优先级）
  + w3jassvm 新 `interp/destruct.rs` 域（句柄表 + 1.26 生效版 native：
  Create/Z 形/KillDestructable/Get+SetLife/X/Y/查询/Invul 等）+ item.rs
  落地协同（widget 目标臂解锁 orderev/damage 两处）+ `interp.rs` 壳缝
  （铁律 4 错峰：动手前 `git diff`）。
  **文件面**：`w3objdata/src/**`、`w3jassvm/src/interp/{interp.rs,destruct.rs(新),orderev.rs,damage.rs}`
  ——与 ⑧ 地形窗 / ⑩ 子组窗零重叠；**不碰 w3sim**。
- **G2 破坏物世界实体化**（**阻塞：等队列窗 entity/world 拆分刀落库**——
  2026-11-07 HEAD entity.rs 888 / world.rs 822 双红 >800，不往红文件上叠加）：
  w3sim 破坏物实体（位置/生命/旗标）+ doo 放置种子进世界 + 哈希段 +
  KillDestructable 死亡迁移 + wpm 寻路占格联动 + 桥 `with_doodads` 注入。
- **G3 破坏物下行 + 渲染 + 交互**：静态地图件一次下行（语义档：树不走
  逐 tick 增量，变更走事件）+ 树 MDX 渲染（w3assets MDX 栈 impostor 复用，
  R3 同构）+ 物品以树为目标（Tango：ItemTarget 令族 + widget 臂）+ e2e。
- **G4 地面物品**：世界物品表（VM 记账 → 视图提取或 sim 实体，两档在刀内
  定案）+ 下行族 + 拾取令（右键/走触）+ 渲染（图标落地）+ e2e（圣剑掉落
  →拾取→再掉落）。
- **G5 物品 CD**：sim `UseItem` 冷却记账（画像数据源 amcs 同链？——物品 CD
  在 DotA 走脚本还是引擎待定案，**先真机/REA 定来源**）+ cooldowns 下行扩
  物品格 + HUD 物品格扫光（hud/cd.rs 物品臂解锁）。
- **G6 信使**：客户端信使控制（多选己方含信使已可选中——缺专 UI/快捷）+
  物品转移令（依赖 G4 世界物品）+ 信使复活/商店代买链。

依赖序：G0 → G1 → (G2 → G3) ∥ (G4) → G5；G6 依赖 G4。G2 与轨道⑦ 错峰
（w3sim 核心面）；G3 与 ⑧ 错峰（w3render/MDX 面）；G4 与 ⑩ 错峰（app 交互面）。

## 五、DoD（本轨总纲）

一名懂原版的玩家在 6.83d 真图对局中：**吃树回血生效且树消失**、发芽技能
能造树、**死亡掉落物品可见可拾取**（圣剑/宝石）、**BKB/跳刀 CD 在物品格
有扫光**、信使可买可用可运装备——以上全部走原版操作路径（点树/右键拾取/
格扫光），零本项目自创交互。每子刀带窗口冒烟或行为断言；假设档记源。
