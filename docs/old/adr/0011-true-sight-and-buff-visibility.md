# ADR-0011：真视三链与 B 码 buff 的脚本可见性——数据定案与投影式查询

日期：2026-11-05 ｜ 状态：已接受（数据面 118/120 定案；哨卫 119、
B 码可见 127、AoE 施加与揭示 129[2b68b2a] 均已落库；**全链 e2e 验收
已过**——`UnitUseItem('dust')` 物品入口 → AoE Bdet → 揭示 → 脚本轮询
→ 驱散/240 tick 过期，`w3bridge/game/tests/dust.rs` 两件，真语料锚
area 1050/Dur 12/Bdet）

## 背景

DotA 的反隐（真视）是三条实现路径各不相同的链，社区资料长期以讹传讹
（「Atrv 挂载」说）。同时，脚本侧把 buff 整个实现为「哑技能的加减与
等级查询」：`GetUnitAbilityLevel`（真图 ×1264）与 `UnitRemoveAbility`
（×1487）里各有专冲 B 码的调用——显影尘轮询链 `MIO` 每 0.02s 查
`GetUnitAbilityLevel(u, 'Bdet')`（×5 处）、驱散 `UnitRemoveAbility(u,
'Bdet')`（×2 处）。而 war3rs 的 VM 技能册只看得见 `UnitAddAbility`
入册的技能，世界侧施法管线挂的 buff 对脚本恒 0——尘链会在 0.02s 内
自毁。本 ADR 收口这两件事的定案与选型。

## 数据定案（118 考古 + 120 语料锁，全探针实证）

**Atrv 证伪**：基表 AbilityData 804 行 / 图内隐藏表 4374 行 / w3a /
脚本四处零存在——社区臆传码，白名单永不立（115/117 刀「无挂载」实锤
补完为终案）。

三链真身（图内 AbilityData.slk 行号可查）：

| 链 | 载体 | 数据真值 | 引擎/脚本分工 |
|---|---|---|---|
| 哨卫 `oeye` | UnitAbilities abilList 直挂 **Adt1**（Detect 被动） | Rng 图内 **850**（基表 1100；120 刀语料锁）；targs `vuln,invu` 是不筛无敌位——**揭示隐形是 Detect/Adet 码族的引擎内建语义，不在 targs 位** | 全引擎：被动圈，不进命令流 |
| 尘 `dust` | ItemData abilList = **AItb** | 图内行 357：Area **1050** / Dur·HeroDur **12** / Cool 60 / Cost 5 / BuffID **Bdet**（基表 1000/20）；targs `air,enemies,ground,invulnerable,neutral,vulnerable` | 引擎施加 Bdet AoE；脚本 `M2O`（监听施法 id）→ `MOO`（枚举 1075=1050+25 敌英雄）→ `MIO`（0.02s 轮询 Bdet，管理 A2SJ/B0GR 显影壳的挂摘） |
| 宝石 | 图内无 gemt 物品行、无物品挂 Adt1 → **纯脚本 dummy cast** | 载体行 4158 alias **A2VW**（code=AItb）：Area **1** / Dur **1000** / BuffID Bdet——单人定位弹 | `FF4`（war3map.j:59143-59159）：`CreateUnit(e00E)` + `UnitAddAbility('A2VW')` + `IssueImmediateOrderById(852625)` 群上 Bdet |

**Bdet = 引擎「已显形」标记**：脚本经 `GetUnitAbilityLevel` /
`RemoveAbility` 双向管理（与 ADR-0009 决策 5 的 SyncStored 流量同源：
DotA stats 同步即走 gamecache）。数字 order id **852625** 在引擎二进制
表内、本机不可实证——宝石链的该半边挂真机探针项（与数字 ById 路由
同账）。

## 决策

1. **被动真视走数据直挂，不进命令流**（119 已落）：Adt1 的 Rng 经桥
   提取进 `w3sim::Def.true_sight`，`w3server` 迷雾以真视圈消费——
   Detect 是被动，引擎侧不存在「施放哨卫技能」的命令。
2. **B 码对脚本可见走投影式回退查询，不做册镜像**（127 已落）：
   `GetUnitAbilityLevel` 技能册 miss 后经
   `SimBackend::world_buff_level` 查**世界在身 buff**（技能册命中优先
   ——学习等级不被 buff 掩盖）；`UnitRemoveAbility` 经
   `world_remove_buff` 落 `World::remove_buff`（在身出列 + 派生态
   收口：stun 出列即解控 / 隐身源出表空则翻显 / 减速按剩余源重算
   最深系数与最长剩余；发 `gained=false` 生命周期事件；入哈希），
   返回值两侧命中取或。
   - **为什么不是桥侧册镜像**（施加时把 B 码写进 VM 技能册、过期时
     摘除）：buff 的施加/过期/刷新/哈希全在世界侧，镜像 = 第二份
     需要同步的记账，任何一处忘记摘除即永久泄漏给脚本；回退查询让
     **世界成为唯一事实源**，VM 册保持「学习技能」单一职责。代价是
     每次 miss 多一次 trait 调用——轮询频率（0.02s）下可忽略。
   - 默认钩空转（ADR-0004 先例）：无世界的后端保持独立 VM 行为。
   - 假设档：buff 等级恒 1（与施加面一致）；同码多施法者减速按最深
     重算（实体只存 buff 码不存施加者画像）。
3. **尘链引擎半（129[2b68b2a] 已落）**：`SpellProfile`/
   `AbilityProfileWire` 增 `area`（aare 桥注入，0 = 单体路径逐位不变；
   **area 入世界哈希**——旧录像检查点再失效）；cast.rs Effect 相位
   `apply_area` 以施法点为心（目标=目标位 / 点=点 / 无目标=施法者位）
   半径平方比较，逐个走既有 `buff::apply`——点施法/无目标施法自此
   不掉 buff（此前 AoE 技能整族空转）。过滤两面：targets 队伍位
   （**无队伍位 → 敌方**——AItb 词表 air,ground,neutral 无队位而引擎
   只揭敌方，与 DotA 脚本 MOO/D01 枚举同口径互证，假设档）+ 124 刀
   `class_allows` 分类闸同款。揭示：`Entity::is_revealed`
   （`BUFF_DETECTED='Bdet'` 码锚，放 entity.rs 而不入 `BuffKind`——
   门控分类，buff 域若收编效果分类原地换源）+ `w3server/view.rs`
   消费（**可见性 v1.4**：invisible+revealed 回普通视野口径，与真视圈
   并行）——尘粉落身的隐形英雄视野内现形。**团队面近似**：buff 无
   施加方记账，「已显形」按对全部敌队可见处理——两阵营局精确
   （DotA 无虞），>2 阵营记余量。玩家触发面（`UnitUseItem` 路由）65 刀
   已通，显影尘引擎侧至此全通。

## 后果

- 正：脚本壳（显影轮询 / 驱散 / 显影挂摘）零改动可跑；隐身（111）、
  真视（119）、buff 可见（127）、AoE 施加/揭示（129）四系统共用世界
  buff 单一事实源；Atrv 臆传在 ADR 层面终案，后续窗口不再重考。
- 负/余量：宝石数字 order id（852625）挂真机；揭示的团队面近似与
  「无队伍位 → 敌方」假设档；同码多施法者减速的最深重算近似
  （127 假设档）；~~`BuffKind`/`BUFF_DETECTED` 白名单为硬编码表，真分类
  键挂 AbilityBuffData 底表接线时原地换数据源（74 刀记档）~~——**换源
  路线已证伪关闭**（2026-11-05 探针：AbilityBuffData.slk 三层[War3Patch
  237 行/图内 840 行]列仅 alias/code/comments/isEffect/version/
  useInEditor/sort/race——名册元数据表，**无任何效果分类列**，isEffect
  是「特效 vs buff」布尔、sort 是 item/unit 编辑器归类；引擎的效果分类
  不在本地数据面。白名单硬编码即终案形态，新效果族按码锚逐个入册）。
