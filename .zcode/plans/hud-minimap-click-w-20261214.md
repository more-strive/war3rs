# HUD-MINIMAP-CLICK-W 小地图点击接线刀任务记录（2026-12-14，battle 台账 R345 预取；LF）

## 窗口性质与号位

- 性质：TR-BATTLE 纯消费写码窗（零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
- 号位：预取 **R345**。开工依据＝fetch 后 HEAD=63de261（HUD-PRESENT-EV2 R343 落库）；R344＝本会话前刀已落。落库前重读防撞。
- 承接：R340/R344 沿留「小地图点击接线」＝用户确认立刀。**范围收窄声明**＝小地图**屏上锚**（NormBox [+0x130/+0x138/+0x12c/+0x134] 运行期值域）与 **GroundInputs**（投影/相机复合矩阵）两供给面＝沿留显式输入（屏上锚未取证不猜；投影复合=渲染线 face）——本窗落组合层＋windowed 点击管线（供给缺席=结构化不派发如实），**可见生效待两供给收口**（如实告知用户）。

## 目标（三段组合＋管线；全显式输入）

1. `game_hud/minimap/click_route.rs` 新件＝点击→相机目标组合层：`click_world(u,v,m72c)`＝§Q2② M(+0x72c) 直算式转录（`wx=((v·m3+u·m0)+m6)`、`wy=((u·m1+v·m4)+m7)`）＋`minimap_pan_target(x_px,y_px,norm_box,m72c)`＝norm_u/norm_v→click_world（None=界外/退化箱）。
2. `world_entry.rs` 新公开 `camera_pan_to(x,y)`＝`camera.pan_to`（FUN_6f344420 PanCameraTo 产品面在档）链访问器。
3. `windowed.rs`：左键按下→pending 点击（ctx 空间 last_cursor）；帧内若 `minimap_norm_box`（显式输入域，None=沿留）在场→`minimap_pan_target`→`camera_pan_to`；帧末清 pending。

## 证据锚（全在库）

- E-0333 §Q2②（(u,v)→世界 M(+0x72c) 直算式＋钳制/拖拽事件填充）＋§Q2④（按下 vt+0x38→ClickEvent 0x10064→派发）＋C4/C5（点击体/相机移动体消费）＋base_matrix（composite/pan_to op 面）＋H9（bind_covers 已接 R344）＋CAM-PANO（pan_to 产品面 FUN_6f344420 3000 u/s）。

## 验证口径（多窗口令）

定向：cargo check lib＋bin 双门＋新套件（组合向量：恒等 m72c 偏移阵/NormBox 中心点击/界外 None）＋同域回归。全量未跑。

## 验证结果（收刀回填）

- lib check EXIT=0（6.78s；首投破编译一次＝click_route.rs Mat3 导入路径错〔minimap.rs 根型非 base_matrix 型〕当场修齐非他窗中间态）；新套件 `hud_minimap_click_r351` **3/3**；rustfmt 触及四件 CLEAN；行尾守恒（触及四件 i/lf w/lf；world_entry.rs rustfmt 归一后与 blob i/lf 同形＝diff 13 纯插入直通）。
- 首跑 T01d 期望代数式写错自纠（实算 1.0/0.75＝「自检红先核自己钉值」同型）。
- 提交（本节＋台账 R351 节 BLOBFILE 自 HEAD blob 基）；号位让号＝R345 被 ef738aa4 补录笔占、R346-R350 班中六笔依次落库＝顺延实取 R351；消费注记避号＝窗名形无序号（e0333 档内十六疑被 HUD-TIP-W 在途持）。

## 未决项（收刀回填）

- NormBox 屏上值域取证（ctor/布局写站窄取证面）＝点击可见生效前置；
- m72c 重建触发链产品承载＋windowed 事件管线接线（供给收口后归接线窗）；
- 小地图绘制面上屏＝渲染线消费窗；
- tip 域消费（HUD-TIP-W 在途转窗）；图标/冷却遮罩消费（R348 已闭）；
- R350 沿留 ROC/TFT 版本旗输入面（启动壳/MPQ 源域窗）照录。
