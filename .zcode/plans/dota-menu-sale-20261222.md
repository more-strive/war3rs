# DotA 菜单购买 20261222
契约 E-0323 opening-a、E-0328 SELL、E-0335 Q4、E-0333 Q1、E-0256。菜单 1/7 槽逐步装配，投影拾取换选，格中心命中读取绑定，先测实际余额，再用地图价构造不足与达价边界，检查扣款、事件与实体。单位库存与物品库存分离，未证不补。

## 基线与职责
War3.exe 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2、Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 与 EVIDENCE 一致。DotA v6.83d.w3x f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c。使用 testdata 安装档和地图，未投 REA、未启动原版。E-0256 0x6f650cb0/0x6f65a140 产出落地、E-0263 事件核与 E-0328 地图触发器分开验。E-0323 evidence/summaries/e0323-opening-camera-a.txt 锚定酒馆。E-0333 资源显示不证明初始收入。未改生产行为。

## 覆盖
- 原 command_card::check_tavern_cards 已用真实相机投影、pick_script_unit_at 和 select_entity 换选，覆盖 12 座 112 格绑定、图标解码与格命中，止于提交前。dota_tavern_select_e0328 的近选测试使用测试投影。dota_cmdbar_interact_r650、dota_purchase_e0256_e0328 使用独立车道、预设售表或请求、设置余额，均不证明菜单正常购买。
- 新 bin/game_client/menu_sale.rs 从 PlayHandoff、WorldAssemblyStepper 起步，槽 1/7，清选后复用上述换选回归。通过投影坐标拾取，按 HUD 格中心取命中、读 selection_view 绑定、菜单 cmd_data 提示、world_entry::unit_cost_from_table 价格、game_hud::resources::player_state_read 余额，调用与窗口共用的 purchase_for_entity_gated。未驱动 OS 菜单点击、窗口事件路由、GPU 呈现。通用卡并行改动令初始绑定数为 6，旧回归假设 0，故本测显式清选，原独立场景用例需要归属窗复核。
- 双方 201 帧输入（0..10000ms，50ms 采样，默认 host 时钟）blocked=0，但 WorldInitialized，game_ms=0。不能把输入时间当游戏时间。两方金字段缺失、木 0，Hmbr 金 250 木 0，StockMax=1，热键无。未修改余额的提交拒码 8。需查开战链 0x1b 与 Live 门、地图计时器及金币写方，未证明因果，不伪造 Live 或补发金币。
- 受控 SetPlayerState 差一金拒绝，无产出扣款事件。达价成功扣至 0，SELL 三触发器分发，一个动作成功返回，世界快照句柄、类型、归属正确，scene.draw_instances 包含该实体。观测位置 (-7360,6464)，不作为原版真值。HUD 与世界仍选酒馆。余额耗尽后重提拒绝，无新增单位，不证明富余余额下防重。
- 待证或未通过：动态单位库存增删刷新、无库存拒绝、购买者范围与已有英雄限制、脚本模式限制、出生点与镜头、英雄自动选择及技能属性物品 HUD、真实悬停热键与禁用态。purchase.rs 的显式门测试不证明窗口供值，StockMax 不证明实时库存。未改通用命令、渲染器。

## 验证
WAR3_REQUIRE_DOTA_CORPUS=1，CARGO_PROFILE_TEST_DEBUG=0（默认构建 DLL LNK1104）。cargo test -p war3 --bin game_client dota_menu_sale_from_cursor 1/1，另 --test dota_cmdbar_interact_r650 9/9、--test dota_purchase_e0256_e0328 4/4。cargo check -p war3 --bin game_client 通过（DEV_DEBUG=0，12 warnings）。全量未跑（多窗口令）。共享树通用卡在途，cmd_tooltip.rs 的测试构造缺新增 ability_profile，补空表仅留共享树给归属窗，HEAD 无该字段，本提交不卷入。
