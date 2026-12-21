# 小地图点击坐标
目标与契约：E-0333 §Q2② R469，E-0244⑤。6f39a680（e0333a-minimap-static 6f39ace3）点击矩阵为 6e4 × (6c0 × 678)。6f0a19d0 闭区间命中后归一，窗口顶行对应 v=1。War3.exe、Game.dll 哈希匹配。依赖已有地图地形层。
验收：两阵营两尺寸左上 (0,1)、右下 (1,0)、中心和非对称点，界外/无图无值。显式平移缩放夹具验证乘序。未决：三输入槽的运行时来源，禁止猜测平移。

实现：frame_run::map_uv 复用 map_rect、glue::mousehit::rect_contains、dispatch::norm_u/norm_v，windowed 仅消费是否命中。base_matrix::click_matrix 复用 mat_mul，composite 共用前两步。未接实时矩阵，未启动原版。
验证：强制 DotA 语料 game_client 15、cmdbar_sell_art_r532 3、game_hud_render_e0209 2、hud_minimap_click_r351 4、hud_minimap_normbox_supply_r469 8、battle_hud_e0333b 12 共 44 通过；cargo check game_client (render fontraster win32) 通过。全量未跑（多窗口令），未打包。
