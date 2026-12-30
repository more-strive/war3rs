# DotA v6.83d 酒馆购英雄后的地图登记

## 范围与依赖

- 菜单 Play 与直接载图的正式开局仍缺 E-0342 N / E-0344 P5 的原版入口配对样本。本轮推进独立的英雄登记断点，范围为 `IsUnitInRegion` JASS 分派以及直接消费它的验收。
- 基线 War3.exe SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，Game.dll SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，DotA 地图 SHA-256 `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c`。
- 查库命中 E-0318 Q5 的 native 入口，E-0314 的 `6f03b720` 世界位置读数，E-0327 C7 和 E-0231 WS16 的 `6f042830` 区域查询，E-0267 的区域格写入，以及 E-0328 的真实脚本断点。补录静态包装链后，写码只消费已登记结果。
- 按公共项目录复用 `script_runtime::tick_exec::TickExecCore::unit_position` 的现行位置和 `world_runtime::player_trig_geom::GeomRegionStore::is_point_in_region` 的区域格查询，地图原点沿用 `terrain_widget.terrain.domain()`。沿用现有 native 单位门以及原始测试用例的真实地图装载和发射助手。O-2 / O-5 无需新增模块拆分或跨层依赖。

## 写码前证据契约与验收

- 两个句柄均有效时，原版先取 CUnit 的当前世界坐标，取其中 x/y 调用与 `IsPointInRegion` 相同的区域格查询。任一解析失败返回假。已有区域网格对同一格返回成员关系，没有重做坐标量化或另存单位位置。
- 以有效区域和单位验证同格命中、移至邻格查空、句柄缺席返回假。以真实 DotA 主脚本验证发射适用的区域进入事件后 `QP1` 可越过查询，并分别核验 `K1` 登记与其后动作。真实购买链与显式动作夹具分别报告。
- 自动进入事件与自动选中依赖另外的产品接线和验收。本轮不以显式事件夹具判定可正常选英雄、输入命令或打完一局。

## 实现及实际验证

- `IsUnitInRegion` 使用 `TickExecCore::unit_position` 的现行坐标，交现有区域格查询。桥面回归验证同格命中、`SetUnitX` 移至邻格后不命中、区域或单位句柄缺失返回假。
- 用真实 DotA 主脚本执行购买域。`execute_purchase` 完成并发射出售事件时，`K1`、选表和镜头仍是购买前读数。测试以酒馆售出位置的英雄为源，向地图 `DN` 登记的区域显式发射进入事件。`QX1` 求值为真，`QP1` 越过区域谓词，`K1[购买者]` 保存该英雄，选表仅包含该英雄，镜头目标与英雄位置相同。另一套以显式创建单位和发射出售事件作前置，核对同一地图动作。原忽略的 K1 断言已并入这套常跑回归。
- `QP1` 尾段在 `GetUnitName 0x6f1e6340` 返回 `NativeUnsupported`。登记和选中发生在名称读取之前。后续须核对真实对象显示名来源和覆盖顺序，自动区域事件须从实际购买与位置更新路径联验。
- 定向测试通过 47 项，失败和忽略均为零。按套件为 `battle_player_trig_geom_e0327` 7、`battle_unit_attrs_e0318` 8、`dota_buy_hero_e0328` 7、`dota_purchase_e0256_e0328` 4、`dota_trig_callbacks_e0211` 5、`evidence_index_format` 6、`region_fire_e0267` 5、`game_client local_ready_product_entries_three_maps` 5。真图测试设置 `WAR3_REQUIRE_DOTA_CORPUS=1`。`cargo check -p war3 --lib --bin game_client` 通过，客户端有 12 条既有警告。全量未跑（多窗口令）。
- 三图入口回归确认 Booty Bay 两路走时，Lost Temple 和 DotA 两路仍维持 `WorldInitialized` / `GAME_STATE_NONE` / 零时钟。DotA 需取得入口配对的 0x10 载荷、9B 槽带及映射、玩家投影、首次有效装载完成和有效输入，见[开局任务记录](local-match-start-20261229.md)和[采集作业单](../../evidence/experiments/e0342-local-start-capture-procedure.md)。窗口输入命令和完整结算待用正常入口验收。
