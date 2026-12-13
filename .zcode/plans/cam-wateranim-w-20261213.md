# CAM-WATERANIM-W 任务记录（2026-12-13，水体帧动画接线窗，battle 台账 **R319**〔开工实读前沿 R318＝CAM-WATERWIRE-W 747180ef 本班顺延零撞号〕）

## 目标

R318 沿留③：水体帧动画接线——`FUN_6f715270` 步进数学（terrain_water_geom::step_water_anim 既有转录）逐帧施加＋`"%s%02d"` 逐帧纹理换装（FUN_6f743420 帧序列形）。零 REA job＝纯消费窗。

## 落码

1. `terrain_water_table.rs`：WaterSlkRow 增 revX/revY 列（CWaterDB 列 18/19）＋`water_anim_params()`（WaterLevelInfo 缩放形 X/Y×1/(cells×128)、z 道不缩放）。
2. `terrain_water_gpu.rs`：anim uniform（u/v/z 偏移 vec4——产品架构面=GPU uniform 承载，数学=step_water_anim 单源）＋逐帧 BindGroup（`"%s%02d"` 全帧换装）＋`step_anim(queue,dt)`＋`anim_state()` 读面。
3. `terrain.rs`：WaterFaceCpu 增 textures 全帧装载（45 帧 Water00..44.blp）＋anim 参数/初始态（FUN_6f743420 态初装 0/±1）＋锚行增 row/rate/tex_rate/rev 诊断。
4. `windowed.rs`：逐帧 step_anim（dt=显式帧间 ts 差秒——首帧/回绕跳过）。
5. `headless.rs`：固定步预迭代（25ms×frames——确定性锚面）＋SCENE-WATER-ANIM 锚行。

## 验证（定向；全量未跑〔多窗口令 2026-12-05〕）

- render_terrain_water_e0300 **11/11**（+1：water_anim_params 缩放形＋帧周期公式锚）；cargo check --lib/--bins EXIT=0；rustfmt --check CLEAN。
- **DotA 真档帧动画锚**：`SCENE-WATER ... tex=45of45 row=C.S rate=(8,8,1) tex_rate=12 rev=(1,1)`＋`SCENE-WATER-ANIM`＝frames=300（7.5s＝2×period 3.75s）→tex_idx=0、frames=310（7.75s）→**tex_idx=3**（周期公式逐位命中）＋WATER-PX 40686 维持。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 班中实录

1. 帧动画锚首查 300 帧（7.5s＝整周期）tex_idx=0＝假阴性面——310 帧偏相验证 3＝「自检红先核自己钉值」先例（锚点相位落在整周期）。
2. terrain.rs 混合行尾一笔（CRLF 串入 LF 文件）——即检即归一（EOL 守卫前置捕获面）。
3. windowed ts 域 i32（cadence 显式 ts 域）＋water_gpu 借用拆分（terrain_layer 不可变借用共存）。

## 沿留移交（R320 起）

1. 水行 id 的 w3i 源（R318 沿留①维持）。
2. 岸波帧动画接线（shore_sprite 已落码）＋水体 pass 深度交互＋多水层。
3. R317 沿留①③④原样（关系色域链/doo 时序声明面/Blight 变体＋R279 清单余项）。
