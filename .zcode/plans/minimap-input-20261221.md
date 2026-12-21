# 小地图左键分流
目标：对局非模态时已绘制的小地图不得穿透到世界拾取。
证据契约：E-0333 §Q2②、R469 两锚与 6f3a2e5e 按下、6f3a4aa0 点击体（e0333a-minimap-emu），E-0244⑤ 6f0bd460 闭区间。War3.exe/Game.dll 哈希已对基线。依赖已有 war3mapMap 地形缓存。
验收：DotA 近卫和天灾 800×600、1920×1080，角点和内部消费，外侧不消费，无地形不拦截。未决：M(+0x72c) 重建槽实时来源、拖动及相机派发。

实现范围：game_client/frame_run.rs 共用 map_rect，复用 game_hud/minimap/normbox_supply::norm_box_from_scale、glue/mousehit::rect_contains。windowed.rs 复用 first_frame::cursor_to_ctx_px，命中后结束左键分流。无新 REA、无原版启动。
验证结果：强制 DotA 语料 game_client 15、cmdbar_sell_art_r532 3、game_hud_render_e0209 2、hud_minimap_click_r351 3、hud_minimap_normbox_supply_r469 8，合计 31 通过。cargo check game_client (render fontraster win32) 通过。未实机点按，全量未跑（多窗口令），未打包。
