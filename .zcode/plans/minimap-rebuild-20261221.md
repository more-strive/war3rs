# 小地图重建输入
目标：补齐点击矩阵上游布局写入。War3.exe/Game.dll 已核基线。E-0333 EV59 6f39a680 第5、6步，raw out-20261214095011-ev59-a-minimap-pipeline-gp2z.json normalized_result 5/6，6f39ab0d..6f39ac28。输入为两个 getter 返回宽高、视口尺寸、+16c/+168 原点、栈 -d4/-d8 平移和三个既有槽。仅更新有写指令的元素。
验收：横竖比 2:1、1:2 和方图，核对缩放居中、原点以及未写字段。未决：6f1a8330 基构造体、初始化及实时边界来源。无新 REA。

实现：game_hud/minimap/base_matrix::RebuildSlots::update_layout 复用 minimap::Mat3。已查 composite、normbox_supply::unit_domain_matrix，前者消费重建结果，后者仅按矩形缩放列，均不承担本段部分字段写入。仅库层，未接窗口。
验证：强制 DotA 语料 game_client 15、battle_hud_e0333b 12、cmdbar_sell_art_r532 3、game_hud_render_e0209 2、hud_minimap_click_r351 5、hud_minimap_normbox_supply_r469 8 共45通过。cargo check game_client (render fontraster win32)、rustfmt --check 通过。全量未跑（多窗口令），未打包。
