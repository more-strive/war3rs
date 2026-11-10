# 官方图泛化差距报告（T1 引擎侧最小支持）

日期：2026-11-09 ｜ 状态：**参考资料，不排期**
关联：[PARALLEL.md](PARALLEL.md) 轨道⑩、[ARCHITECTURE.md](../ARCHITECTURE.md) §7、
[ADR-0013](adr/0013-player-layout.md)

> **立项定案（2026-11-09）**：主线仍为 DotA 6.83d 一比一，本报告仅用于
> 记录官方图泛化的差距与已探明方案，**不进入当前排期**。T1-a 方案曾实现
> 并验证（DotA 逐位同形、17 项 serve 测试全绿），随后按主线决定回退代码，
> 只保留本报告；未来若重启泛图线，从 T1-a 重新落刀即可。
>
> 口径：本报告只讨论「引擎侧能否通用地装载官方图并对局」，**不等于**
> 「其他地图可玩」——「可玩」仍按 2026-11-07 定案（UI/地形/操作对原版
> 一比一，见 AGENTS.md）。T1 通过只代表组装链、槽位、脚本与基础胜负
> 不再被 DotA 专用假设卡死。

## 一、结论摘要

- 官方图语料不在 `testdata/WarcraftIIIFrozenThrone/Maps`（该目录为空），
  而在 `War3x.mpq`（108 条地图条目）与 `war3.mpq`（88 条）内；MPQ 通用
  解析与 JASS 解析对抽样官方图成立。
- `w3cli serve` 的组装链目前被 **DotA 槽位缺省**卡死：非 DotA 图在
  `world_player_layout` 里继承 `DOTA_OWNERS` 的 `Some(seat)`，与 w3i 在册
  人类撞座后 `PlayerLayout::new` 直接拒组（LostTemple 实证：
  「多个原生玩家指向同一网络座位」）。**T1-a 已修**（owner 空基，队号缺省
  保留，DotA 逐位同形）。
- 即便组装通过，仍有四类语义缺口：引擎侧出生点兜底与 doo 对账（T1-b，
  官方近战图多数由脚本自铺）、近战原生函数桩不足（T1-c）、胜负判定只有
  DotA 远古规则（T1-d）、双势力 2v2 未做端到端验收（T1-e）。
- 战役 `.w3n`、FFA/多势力、地图专用脚本兼容属于 T2/T3，不在本报告承诺内。

## 二、探针方法与范围

只读探针，未改仓库代码；语料来自本机
`testdata/WarcraftIIIFrozenThrone/{War3x.mpq,war3.mpq}`。

| 探针 | 样本 | 结果 |
|---|---|---|
| 通用解析（17 段 w3map） | 6 张官方图 | 载入 9–11/17 段，0 损坏，JASS 主脚本解析通过 |
| w3i 势力形态 | 10 张官方图 | 9 张单势力且 `allied=false`（含 1v1）；仅 `(4)Borderlands.w3m` 双势力 `allied=true` |
| DotA 6.83d w3i | 1 张 | 10 人类（#1-5/#7-11）、2 势力（`0xfffff07f`/`0x0f80`），两势力均 `allied=false` |
| serve 组装 | LostTemple 等 | 槽位推导阶段 panic（重复网络座位） |
| 原生函数缺口 | 近战/战役脚本 | 近战稳定约 51 个未实现名；战役另增约 84 个（含 `TriggerSleepAction`/`PauseUnit`） |

## 三、已具备（可复用）

- MPQ v1 纯 Rust 读取、嵌套 MPQ 读取、w3formats 全段解析、w3map 可选段
  容错、w3objdata SLK 级联/覆盖、JASS AST 解释器与原生注册表。
- w3i 玩家/势力已解析进 `MapInfo`：`PlayerInfo { id, kind, start_x,
  start_y, ally_low_flag, ally_high_flag, ... }`、`ForceInfo
  { players_bitmask, flags, ... }`。
- 世界侧/网络侧槽位已同源（`human_slots`）：人类按 id 升序占 0..N 座，
  队号按势力首现序；`match_layout` 与 `world_player_layout` 共用枚举，
  避免两侧漂移。
- `war3mapUnits.doo` 已由 `w3map` 载入为 `map.units`（可选段），只是
  serve 未消费；VM 已有出生点表（`DefineStartLocation` /
  `SetPlayerStartLocation` / `GetStartLocationX/Y/Loc`）。

## 四、差距清单

### P0：非 DotA 图无法组局

| 编号 | 差距 | 证据 | 处置 |
|---|---|---|---|
| P0-1 | `world_player_layout` 以 `DOTA_OWNERS` 为基，w3i 缺席槽残留座位号，与在册人类撞座 | LostTemple 组装 panic；1v1 图 native 2/3/4… 残留 `Some(1)/Some(2)/…` | **T1-a 已修**：owner 空基；`DOTA_TEAMS` 缺省保留（DotA 逐位同形、既有测试不动） |

### P1：组装通过但语义不对

| 编号 | 差距 | 证据 | 处置 |
|---|---|---|---|
| P1-1 | 出生点在「脚本不自铺」的图上缺省 | 官方近战图在 `config` 里自调 `DefineStartLocation`（Harrow 0/1、Borderlands 0..3，坐标与 w3i 一致）；`start_x/start_y` 已解析，但无引擎侧兜底灌入 | T1-b（仅兜底，非近战图必需） |
| P1-2 | 预置单位依赖脚本 `CreateAllUnits`，引擎侧不消费 doo | Harrow `main` 调 `CreateAllUnits`（脚本内 49 处 `CreateUnit`）；`map.units` 仅在 `w3cli map dump` 消费 | T1-b（校验归属/中立/物品表；不重复生成） |
| P1-3 | 近战原生函数桩缺失/恒零 | 约 51 名（资源、种族、玩家出生点、玩家事件、确定性数学、商店槽等） | T1-c |
| P1-4 | 胜负只有「远古死亡」 | `w3sim/src/world/vitals.rs:21`：仅 `Kind::Ancient` 死亡置 `winner = 1 - team` | T1-d |
| P1-5 | 队号按势力下标而非同盟语义 | 单势力 `allied=false` 的 1v1 会被当同队；DotA w3i 的 `allied=false` 与实局同盟不符 | T1-d（DotA profile 例外） |
| P1-6 | 双势力 2v2 无端到端验收 | Borderlands 是抽样中唯一 `allied=true` 双势力图 | T1-e |

### P2：能力边界（本报告不承诺）

- FFA / 三势力以上：`Match` 的 `last_seen` 恒两份、`human_slots` 二组
  上限，属架构边界。
- 超过 12 名人类：`w3net::SLOT_COUNT = 12` 传输池容量。
- 战役 `.w3n`：外层 MPQ 可读、内嵌 `.w3m` 可提取，但无自动嵌套装载，
  也未合并 `war3campaign.w3u` 等战役对象表。
- 地图专用脚本语义：T1 只保近战通用原生；自定义图按 T3 逐图评估。

## 五、T1 工作拆解与验收

### T1-a 世界侧槽布局去 DotA 缺省座位污染（方案已验证，代码已回退）

- 方案：`crates/w3cli/src/serve.rs::world_player_layout` owners 改空基，
  `DOTA_TEAMS` 缺省保留；w3i 在册人类覆写。
- 行为保持：DotA 6.83d 的 `world_player_layout == dota_player_layout()`
  仍由合成锚与真图语料锁双重钉住；12 人合成图的非 w3i 槽缺省亦不变。
- 回归验证（当时全绿，代码已按主线决定回退）：1v1 稀疏 w3i 不继承
  DotA 座位；2v2 双势力四人类座位 0..3、队号 0/1；
  `cargo test -p w3cli --lib serve::tests` 17/17。
- 重启条件：主线允许泛图线时，重提本刀（改动仅 13 行 + 2 项测试）。

### T1-b 出生点与预置单位兜底

- 现状（2026-11-09 补探）：官方近战图把出生点与预置单位写进脚本——`config`
  调 `DefineStartLocation(0..N-1, x, y)`、`main` 调 `CreateAllUnits()`；
  现行 serve 的 `config`/`main` 调用序已覆盖这条链，**不做重复播种**。
- 兜底面：对不调 `DefineStartLocation` 的图，从 `PlayerInfo.start_x/
  start_y` 灌 VM 出生点表（索引按玩家 id 序连续，绑定同序号）；
  脚本内定义仍以脚本为准（先引擎后脚本，脚本覆写）。
- doo 仅作交叉校验：预置单位归属/中立/物品表与脚本产物对账，不二次 spawn。
- 验收：Harrow/Borderlands 的脚本产物数量与归属正确；DotA 行为不变
  （DotA 无 `war3mapUnits.doo`，链空转）。

### T1-c 近战原生包

- 以 `w3cli coverage` 的未实现清单为准，先补约 51 个稳定近战名：
  资源、种族、玩家出生点、玩家事件触发、确定性数学、商店槽。
- 每个原生必须有真语义，禁止「返回零值冒充实现」；无法定案的走
  ADR-0015 REA 定点逆向或语料锁，不凭假设落刀。
- 验收：近战图脚本零「未实现」告警；抽样图跑过初始化段不 panic。

### T1-d 通用胜负与势力语义

- 通用判定：一方无存活单位/建筑即败（具体口径需按官方近战规则定案），
  终局信号进 `world.vitals`/协议，不绑 DotA 远古。
- 将「远古死亡 → `winner = 1 - team`」降为 DotA profile 特例；DotA 行为
  逐位保持（现有测试锁）。
- 势力语义：`allied=false` 的势力内玩家不应当同队；1v1 可映射两队，
  三队以上如实拒（架构边界），DotA profile 继续用硬编码队号。
- 验收：1v1 官方图分出胜负；Borderlands 2v2 队号正确；DotA 回归不变。

### T1-e Borderlands 2v2 端到端验收

- 组装 → 双势力槽位 → 出生点/预置单位 → 基础脚本初始化 → 终局信号，
  全链 smoke；作为 T1 的出口验收图（抽样中唯一 `allied=true` 双势力）。
- 验收：固定 tick 数内无 panic、无未实现原生告警；哈希/回放确定；
  不要求「可玩」UI/地形/操作一比一。

## 六、复现命令

```bash
# 通用解析/地图信息（语料在 MPQ 内，需先定位条目）
cargo run -p w3cli -- map info <提取后的 .w3m/.w3x>

# 槽位与 serve 组装（当前 HEAD 在重复座位阶段仍会拒组；应用 T1-a 方案后可越过）
cargo run -p w3cli -- serve <提取后的 .w3m/.w3x>

# 原生覆盖
cargo run -p w3cli -- coverage <提取后的 .w3m/.w3x>

# 本刀门禁
cargo test -p w3cli --lib serve::tests
cargo fmt -p w3cli -- --check
```

## 七、边界与后续

- 本报告不改变「可玩」口径；T1 完成只记为「引擎侧官方图泛化闭环」。
- 每刀落库前按 PARALLEL.md 铁律认领/释放；共享缝（w3jassvm interp、
  w3objdata lib.rs、根 Cargo.toml、ROADMAP）按铁律 4 错峰。
- 与在途窗口的文件面隔离：本线只碰 `w3cli/src/serve*` 与本文档。
